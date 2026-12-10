//! Runs a test case on a Rust dedicated server with the Wireyard Harness plugin
//! and compares what happened with Wireyard's simulator.

mod case;
mod compare;
mod model;
mod rcon;
mod trace;

use std::path::PathBuf;
use std::process::ExitCode;
use std::thread::sleep;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use wireyard_core::Catalog;

use crate::case::Case;
use crate::compare::Verdict;
use crate::rcon::Rcon;
use crate::trace::Trace;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "\
usage: wireyard-harness <case.toml> [options]

Without --server or --trace, prints what the simulator predicts.

options:
  --server <host:port>  run the case on this server's WebRCON; the password
                        is read from WIREYARD_RCON_PASSWORD
  --trace <file>        compare with a trace saved earlier instead
  --save <file>         save the game's trace to this file
  --tolerance <secs>    how far apart a change may be and still match (0.15)
  --script              print the script sent to the plugin and exit";

#[derive(Debug, Default)]
struct Options {
    case: PathBuf,
    server: Option<String>,
    trace: Option<PathBuf>,
    save: Option<PathBuf>,
    tolerance: f64,
    script: bool,
}

fn main() -> ExitCode {
    let options = match parse(std::env::args().skip(1)) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("{e}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&options) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<Options> {
    let mut options = Options {
        tolerance: 0.15,
        ..Options::default()
    };
    let mut case = None;
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or(format!("{arg} needs a value"));
        match arg.as_str() {
            "--server" => options.server = Some(value()?),
            "--trace" => options.trace = Some(value()?.into()),
            "--save" => options.save = Some(value()?.into()),
            "--tolerance" => options.tolerance = value()?.parse()?,
            "--script" => options.script = true,
            _ if arg.starts_with('-') => return Err(format!("unknown option {arg}").into()),
            _ => case = Some(PathBuf::from(arg)),
        }
    }
    options.case = case.ok_or("no case given")?;
    Ok(options)
}

/// Returns whether every signal matched.
fn run(options: &Options) -> Result<bool> {
    let catalog = Catalog::vanilla();
    let (case, file) = Case::load(&options.case)?;
    let script = case.script(&file, catalog)?;
    if options.script {
        println!("{}", serde_json::to_string_pretty(&script)?);
        return Ok(true);
    }

    let signals = case::signals(&file, catalog);
    let predicted = model::simulate(&case, &file, catalog)?;
    let game: Trace = match (&options.trace, &options.server) {
        (Some(path), _) => serde_json::from_str(&std::fs::read_to_string(path)?)?,
        (None, Some(server)) => {
            let password = std::env::var("WIREYARD_RCON_PASSWORD")
                .map_err(|_| "set WIREYARD_RCON_PASSWORD to the server's rcon.password")?;
            let mut rcon = Rcon::connect(server, &password)?;
            let trace = run_on_server(&mut rcon, &serde_json::to_string(&script)?, &case)?;
            if let Some(path) = &options.save {
                std::fs::write(path, serde_json::to_string_pretty(&trace)?)?;
            }
            trace
        }
        (None, None) => {
            print_prediction(&case, &predicted, &signals);
            return Ok(true);
        }
    };
    if let Some(error) = &game.error {
        return Err(format!("the server couldn't run the case: {error}").into());
    }

    println!("{}", case.name);
    if let (Some(rt), Some(fps)) = (game.responsetime, game.target_frame_rate) {
        println!("server: responsetime {rt} s, target frame rate {fps}");
    }
    for event in &game.events {
        println!("{} {} at {:.3}", event.action, event.part, event.t);
    }
    println!();
    let rows = compare::compare(&game, &predicted, &signals, options.tolerance);
    for row in &rows {
        println!("{row}");
    }
    Ok(rows.iter().all(|row| row.verdict == Verdict::Match))
}

fn print_prediction(case: &Case, trace: &Trace, signals: &[String]) {
    println!("{} (simulator only)\n", case.name);
    for signal in signals {
        if let Some(timeline) = trace.timeline(signal) {
            let changes: Vec<String> = timeline
                .changes
                .iter()
                .map(|(t, v)| format!("{v} at {t:.1}"))
                .collect();
            println!("{signal}: {} {}", timeline.start, changes.join(", "));
        }
    }
}

#[derive(Deserialize)]
struct Started {
    run: Option<u32>,
    error: Option<String>,
}

fn run_on_server(rcon: &mut Rcon, script: &str, case: &Case) -> Result<Trace> {
    let reply = rcon.command(&format!("wireyard.run {}", STANDARD.encode(script)))?;
    let started: Started = serde_json::from_str(&reply).map_err(|_| {
        format!("unexpected reply to wireyard.run (is the plugin loaded?): {reply}")
    })?;
    let run = match (started.run, started.error) {
        (_, Some(error)) => return Err(error.into()),
        (Some(run), None) => run,
        (None, None) => return Err(format!("unexpected reply to wireyard.run: {reply}").into()),
    };

    let expected = Duration::from_secs_f64(case::SETTLE + case.duration);
    let deadline = Instant::now() + expected + Duration::from_secs(30);
    sleep(expected);
    loop {
        let reply = rcon.command(&format!("wireyard.result {run}"))?;
        let trace: Trace = serde_json::from_str(&reply)?;
        if trace.status != "running" {
            return Ok(trace);
        }
        if Instant::now() > deadline {
            return Err("the run didn't finish in time".into());
        }
        sleep(Duration::from_millis(500));
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn args(s: &str) -> impl Iterator<Item = String> {
        s.split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>()
            .into_iter()
    }

    #[test]
    fn parses_options() {
        let options = parse(args("case.toml --server 127.0.0.1:28016 --tolerance 0.2")).unwrap();
        assert_eq!(options.case, Path::new("case.toml"));
        assert_eq!(options.server.as_deref(), Some("127.0.0.1:28016"));
        assert!((options.tolerance - 0.2).abs() < f64::EPSILON);
        assert!(parse(args("--server")).is_err());
        assert!(parse(args("case.toml --bogus")).is_err());
    }
}
