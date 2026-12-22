//! Runs test cases on a Rust dedicated server with the Wireyard Harness plugin,
//! records what happened and compares it with Wireyard's simulator.

mod case;
mod compare;
mod model;
mod rcon;
mod trace;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread::sleep;
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::Deserialize;
use wireyard_core::{Catalog, CircuitFile};

use crate::case::{Case, PartFacts};
use crate::compare::{Row, Verdict};
use crate::rcon::Rcon;
use crate::trace::Trace;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "\
usage: wireyard-harness <case.toml>... [options]

Compares the simulator with the recordings of these cases in harness/recordings.

options:
  --server <host:port>  run the cases on this server's WebRCON instead, all at
                        once; the password is read from WIREYARD_RCON_PASSWORD
  --save                keep what the server did as the new recordings
  --predict             print what the simulator does and exit";

#[derive(Debug, Default)]
struct Options {
    cases: Vec<PathBuf>,
    server: Option<String>,
    save: bool,
    predict: bool,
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
    let mut options = Options::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--server" => options.server = Some(args.next().ok_or("--server needs a value")?),
            "--save" => options.save = true,
            "--predict" => options.predict = true,
            _ if arg.starts_with('-') => return Err(format!("unknown option {arg}").into()),
            _ => options.cases.push(arg.into()),
        }
    }
    if options.cases.is_empty() {
        return Err("no case given".into());
    }
    Ok(options)
}

/// Returns whether every signal of every case matched.
fn run(options: &Options) -> Result<bool> {
    let catalog = Catalog::vanilla();
    let cases = options
        .cases
        .iter()
        .map(|path| Case::load(path))
        .collect::<Result<Vec<_>>>()?;
    if options.predict {
        for (case, file) in &cases {
            let predicted = model::simulate(case, file, catalog)?;
            print_prediction(case, &predicted, &case::signals(file, catalog));
        }
        return Ok(true);
    }

    let (parts, traces) = match &options.server {
        Some(server) => {
            let password = std::env::var("WIREYARD_RCON_PASSWORD")
                .map_err(|_| "set WIREYARD_RCON_PASSWORD to the server's rcon.password")?;
            let mut rcon = Rcon::connect(server, &password)?;
            let parts = ask_parts(&mut rcon, catalog)?;
            (parts, record(&mut rcon, &cases, catalog)?)
        }
        None => {
            let traces = options
                .cases
                .iter()
                .map(|path| Trace::load(&recording(path)));
            (load_parts()?, traces.collect::<Result<Vec<_>>>()?)
        }
    };
    if options.save {
        std::fs::write(parts_file(), serde_json::to_string_pretty(&parts)? + "\n")?;
    }
    let mut matched = true;
    for (kind, spec) in catalog.iter() {
        for difference in case::differences(kind, spec, &parts[kind]) {
            println!("{difference}");
            matched = false;
        }
    }
    for ((path, (case, file)), trace) in options.cases.iter().zip(&cases).zip(&traces) {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        if let Some(error) = &trace.error {
            println!("{name}: the server couldn't run it: {error}\n");
            matched = false;
            continue;
        }
        if options.save {
            std::fs::write(recording(path), trace.to_json()?)?;
        }
        let rows = check(case, file, catalog, trace)?;
        let differ: Vec<_> = rows
            .iter()
            .filter(|row| row.verdict != Verdict::Match)
            .collect();
        println!(
            "{name}: {} of {} match",
            rows.len() - differ.len(),
            rows.len()
        );
        for row in &differ {
            println!("{row}");
        }
        matched &= differ.is_empty();
    }
    Ok(matched)
}

/// Where the recording of a case is kept.
fn recording(case: &Path) -> PathBuf {
    let recordings = case.parent().unwrap_or(case).with_file_name("recordings");
    recordings
        .join(case.file_stem().unwrap_or_default())
        .with_extension("json")
}

type Parts = BTreeMap<String, PartFacts>;

fn parts_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("recordings/parts.json")
}

fn load_parts() -> Result<Parts> {
    Ok(serde_json::from_str(&std::fs::read_to_string(
        parts_file(),
    )?)?)
}

fn ask_parts(rcon: &mut Rcon, catalog: &Catalog) -> Result<Parts> {
    let mut parts = Parts::new();
    for (kind, _) in catalog.iter() {
        let reply = rcon.command(&case::facts_command(kind)?)?;
        let facts = serde_json::from_str(&reply).map_err(|_| format!("{kind}: {reply}"))?;
        parts.insert(kind.to_owned(), facts);
    }
    Ok(parts)
}

/// Compares every signal of a case with what the game did.
fn check(case: &Case, file: &CircuitFile, catalog: &Catalog, game: &Trace) -> Result<Vec<Row>> {
    let predicted = model::simulate(case, file, catalog)?;
    let mut signals = case::signals(file, catalog);
    signals.retain(|signal| !case.ignore.contains_key(signal));
    Ok(compare::compare(game, &predicted, &signals, case.tolerance))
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

/// Starts every case on the server, each in its own lane, and waits for them all.
fn record(rcon: &mut Rcon, cases: &[(Case, CircuitFile)], catalog: &Catalog) -> Result<Vec<Trace>> {
    let mut runs = Vec::new();
    for (lane, (case, file)) in cases.iter().enumerate() {
        let script = serde_json::to_string(&case.script(file, catalog, lane)?)?;
        let reply = rcon.command(&format!("wireyard.run {}", STANDARD.encode(script)))?;
        runs.push(serde_json::from_str::<Started>(&reply).map_err(|_| {
            format!("unexpected reply to wireyard.run (is the plugin loaded?): {reply}")
        })?);
    }

    let longest = cases.iter().map(|(case, _)| case.duration);
    let expected = Duration::from_secs_f64(case::SETTLE + longest.fold(0.0, f64::max));
    let deadline = Instant::now() + expected + Duration::from_secs(30);
    let mut traces = Vec::new();
    for started in runs {
        traces.push(match started {
            Started { error, run: None } => Trace {
                error: error.or_else(|| Some("no run was started".into())),
                ..Trace::default()
            },
            Started { run: Some(run), .. } => wait(rcon, run, deadline)?,
        });
    }
    Ok(traces)
}

fn wait(rcon: &mut Rcon, run: u32, deadline: Instant) -> Result<Trace> {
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
    use std::collections::BTreeSet;

    use wireyard_core::catalog::Confidence;

    use super::*;

    fn args(s: &str) -> impl Iterator<Item = String> {
        s.split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>()
            .into_iter()
    }

    fn cases() -> Vec<PathBuf> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases");
        let files = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path());
        files
            .filter(|path| path.extension().is_some_and(|e| e == "toml"))
            .collect()
    }

    #[test]
    fn every_part_is_like_the_one_in_game() {
        let game = load_parts().unwrap();
        let differences: Vec<_> = Catalog::vanilla()
            .iter()
            .flat_map(|(kind, spec)| case::differences(kind, spec, &game[kind]))
            .collect();
        assert!(differences.is_empty(), "{}", differences.join("\n"));
    }

    #[test]
    fn every_verified_part_is_in_a_case() {
        let files = cases().into_iter().map(|path| Case::load(&path).unwrap().1);
        let tested: BTreeSet<String> = files
            .flat_map(|file| {
                let kinds = file.circuit.parts().map(|(_, part)| part.kind.clone());
                kinds.collect::<Vec<_>>()
            })
            .collect();
        for (kind, spec) in Catalog::vanilla().iter() {
            let verified = spec.confidence == Confidence::Verified;
            assert!(!verified || tested.contains(kind), "{kind} has no case");
        }
    }

    #[test]
    fn the_simulator_does_what_the_game_did() {
        let mut wrong = String::new();
        for path in cases() {
            let (case, file) = Case::load(&path).unwrap();
            let game = Trace::load(&recording(&path)).unwrap();
            for row in check(&case, &file, Catalog::vanilla(), &game).unwrap() {
                if row.verdict != Verdict::Match {
                    wrong += &format!("{}: {row}\n", case.name);
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong}");
    }

    #[test]
    fn parses_options() {
        let options = parse(args("a.toml b.toml --server 127.0.0.1:28016 --save")).unwrap();
        assert_eq!(options.cases, [Path::new("a.toml"), Path::new("b.toml")]);
        assert_eq!(options.server.as_deref(), Some("127.0.0.1:28016"));
        assert!(options.save);
        assert!(parse(args("a.toml --server")).is_err());
        assert!(parse(args("a.toml --bogus")).is_err());
        assert!(parse(args("--save")).is_err());
    }
}
