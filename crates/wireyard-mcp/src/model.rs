//! Runs circuits through the simulator and reports what they do.

use std::collections::BTreeMap;

use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};
use wireyard_core::{Catalog, Check, Circuit, CircuitFile, Port, Simulation};

pub const MAX_CIRCUIT_BYTES: usize = 256 * 1024;
pub const MAX_PARTS: usize = 2_000;
pub const MAX_SECONDS: f64 = 600.0;
pub const MAX_ACTIONS: usize = 1_000;
pub const MAX_CHANGES: usize = 20_000;
/// Ticks a circuit gets to stop changing before it counts as oscillating.
const SETTLE_TICKS: u64 = 1_000;
pub const TICKS_PER_SECOND: f64 = 10.0;

/// Reads a `.wyc` circuit and checks it against the catalog.
pub fn parse(source: &str, catalog: &Catalog) -> Result<CircuitFile, String> {
    if source.len() > MAX_CIRCUIT_BYTES {
        return Err(format!(
            "the circuit is over {} KiB",
            MAX_CIRCUIT_BYTES / 1024
        ));
    }
    let file = CircuitFile::from_toml(source).map_err(|e| e.to_string())?;
    if file.circuit.parts().count() > MAX_PARTS {
        return Err(format!("the circuit has more than {MAX_PARTS} parts"));
    }
    file.circuit.validate(catalog).map_err(join)?;
    Ok(file)
}

pub fn join(problems: Vec<wireyard_core::circuit::CircuitError>) -> String {
    let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
    problems.join("\n")
}

fn build(circuit: &Circuit, catalog: &Catalog) -> Result<Simulation, String> {
    Simulation::new(circuit, catalog).map_err(join)
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct State {
    /// False if the circuit was still changing after 100 s, e.g. because it
    /// oscillates.
    pub settled: bool,
    /// Seconds it took to stop changing.
    pub seconds: f64,
    /// Likely mistakes, most serious first. A part that is only off because of
    /// a switch, gate or sensor isn't one.
    pub warnings: Vec<String>,
    /// Whether each of the circuit's `checks` holds.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<CheckResult>,
    pub parts: BTreeMap<String, PartState>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CheckResult {
    pub check: String,
    /// Missing if it can't be tested, because the part or port doesn't exist or
    /// never has that state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passes: Option<bool>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct PartState {
    #[serde(rename = "type")]
    pub kind: String,
    /// Whether the part is working. Missing for splitters, branches, combiners
    /// and blockers, where on and off don't apply.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// Power arriving at each input, in rW.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub inputs: BTreeMap<String, u32>,
    /// Power on each output, in rW.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub outputs: BTreeMap<String, u32>,
    /// Why an input is held at 0 whatever is wired to it.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub cuts: BTreeMap<String, String>,
    /// Charge held by a battery, in rW·min.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charge: Option<f64>,
}

/// Powers the circuit up from nothing and reports where it settles.
pub fn settle(file: &CircuitFile, catalog: &Catalog) -> Result<State, String> {
    let mut sim = build(&file.circuit, catalog)?;
    let settled = sim.settle(SETTLE_TICKS).is_ok();
    Ok(State {
        settled,
        seconds: sim.ticks() as f64 / TICKS_PER_SECOND,
        warnings: warnings(&sim),
        checks: checks(&sim, &file.checks),
        parts: snapshot(&sim, &file.circuit, catalog),
    })
}

/// Every port and state as it stands.
pub fn snapshot(
    sim: &Simulation,
    circuit: &Circuit,
    catalog: &Catalog,
) -> BTreeMap<String, PartState> {
    let mut parts = BTreeMap::new();
    for (id, part) in circuit.parts() {
        let Some(spec) = catalog.get(&part.kind) else {
            continue;
        };
        let port = |name: &String| Port::new(id, name.as_str());
        let state = PartState {
            kind: part.kind.clone(),
            on: sim.is_on(id),
            inputs: spec
                .inputs
                .iter()
                .filter_map(|name| Some((name.clone(), sim.input(&port(name))?)))
                .collect(),
            outputs: spec
                .outputs
                .iter()
                .filter_map(|name| Some((name.clone(), sim.output(&port(name))?)))
                .collect(),
            cuts: spec
                .inputs
                .iter()
                .filter_map(|name| Some((name.clone(), sim.cut(&port(name))?.to_string())))
                .collect(),
            charge: sim.charge(id),
        };
        parts.insert(id.to_owned(), state);
    }
    parts
}

pub fn warnings(sim: &Simulation) -> Vec<String> {
    sim.warnings().iter().map(ToString::to_string).collect()
}

pub fn checks(sim: &Simulation, checks: &[Check]) -> Vec<CheckResult> {
    checks
        .iter()
        .map(|check| CheckResult {
            check: check.to_string(),
            passes: sim.check(check),
        })
        .collect()
}

#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct Action {
    /// Seconds from the start. The circuit has already settled at 0.
    pub at: f64,
    pub part: String,
    /// `press` presses a button. `set` changes one of the part's params, as a
    /// player would in game: `on` (0 or 1) flips a switch, `output` sets a test
    /// generator's power.
    pub action: ActionKind,
    /// The param to change, for `set`.
    pub param: Option<String>,
    /// The new value, for `set`.
    pub value: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Press,
    Set,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Run {
    /// Every change to a watched value in time order, starting with each
    /// value at 0 s. A signal is `part.port` for an output, or the part id for
    /// whether it is on (1) or off (0).
    pub changes: Vec<Change>,
    /// True if the run made more than 20,000 changes and the rest were left out.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub truncated: bool,
    /// Actions that did nothing, such as pressing a button that is still pressed.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ignored: Vec<String>,
    /// Likely mistakes at the end of the run, most serious first.
    pub warnings: Vec<String>,
    /// Whether each of the circuit's `checks` holds at the end of the run.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub checks: Vec<CheckResult>,
    /// Where every part ended up.
    pub end: BTreeMap<String, PartState>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Change {
    /// Seconds from the start.
    pub t: f64,
    pub signal: String,
    pub value: u32,
}

/// Settles the circuit, then runs it for `seconds` while applying `actions`.
/// `watch` limits the changes reported to these parts or ports.
pub fn simulate(
    file: &CircuitFile,
    catalog: &Catalog,
    seconds: f64,
    actions: &[Action],
    watch: Option<&[String]>,
) -> Result<Run, String> {
    let mut sim = build(&file.circuit, catalog)?;
    let _ = sim.settle(SETTLE_TICKS);
    run(file, &mut sim, catalog, seconds, actions, watch)
}

/// Runs a simulation of `file` on from where it is. Times in the result count
/// from the start of this run.
pub fn run(
    file: &CircuitFile,
    sim: &mut Simulation,
    catalog: &Catalog,
    seconds: f64,
    actions: &[Action],
    watch: Option<&[String]>,
) -> Result<Run, String> {
    if !(0.0..=MAX_SECONDS).contains(&seconds) {
        return Err(format!("`seconds` must be between 0 and {MAX_SECONDS}"));
    }
    if actions.len() > MAX_ACTIONS {
        return Err(format!("at most {MAX_ACTIONS} actions are allowed"));
    }
    let mut circuit = file.circuit.clone();
    for action in actions {
        if circuit.part(&action.part).is_none() {
            return Err(format!("there is no part called `{}`", action.part));
        }
        if action.action == ActionKind::Set && (action.param.is_none() || action.value.is_none()) {
            return Err(format!(
                "`set` on `{}` needs a `param` and a `value`",
                action.part
            ));
        }
    }
    let signals = signals(&circuit, catalog, watch)?;

    let mut actions = actions.to_vec();
    actions.sort_by(|a, b| a.at.total_cmp(&b.at));
    let mut actions = actions.into_iter().peekable();

    let mut run = Run {
        changes: Vec::new(),
        truncated: false,
        ignored: Vec::new(),
        warnings: Vec::new(),
        checks: Vec::new(),
        end: BTreeMap::new(),
    };
    let mut last = vec![None; signals.len()];
    record(sim, &signals, 0.0, &mut last, &mut run);
    let ticks = (seconds * TICKS_PER_SECOND).round() as u64;
    for tick in 0..ticks {
        // Each tick's results are stamped with the time the tick starts, so a
        // part whose input changes at `t` shows its new output at `t`, as in game.
        let t = tick as f64 / TICKS_PER_SECOND;
        while let Some(action) = actions.next_if(|a| a.at <= t + 0.5 / TICKS_PER_SECOND) {
            apply(sim, &mut circuit, catalog, &action, t, &mut run.ignored)?;
        }
        sim.tick();
        record(sim, &signals, t, &mut last, &mut run);
    }
    for action in actions {
        run.ignored.push(format!(
            "{} at {} s: after the end of the run",
            action.part, action.at
        ));
    }
    run.warnings = warnings(sim);
    run.checks = checks(sim, &file.checks);
    run.end = snapshot(sim, &circuit, catalog);
    Ok(run)
}

fn apply(
    sim: &mut Simulation,
    circuit: &mut Circuit,
    catalog: &Catalog,
    action: &Action,
    t: f64,
    ignored: &mut Vec<String>,
) -> Result<(), String> {
    match (action.action, &action.param, action.value) {
        (ActionKind::Press, _, _) => {
            if !sim.press(&action.part) {
                ignored.push(format!(
                    "pressing {} at {t} s: not a button, or still pressed",
                    action.part
                ));
            }
        }
        (ActionKind::Set, Some(param), Some(value)) => {
            // Rebuild, keeping the old state, the way the editor applies an edit.
            if let Some(part) = circuit.part_mut(&action.part) {
                part.set_param(param.as_str(), value);
            }
            let mut next = build(circuit, catalog)
                .map_err(|e| format!("setting {}.{param} at {t} s: {e}", action.part))?;
            next.carry_over(sim);
            *sim = next;
        }
        (ActionKind::Set, _, _) => {}
    }
    Ok(())
}

/// A value that can change during a run.
struct Signal {
    name: String,
    /// The output it is read from. Without one, it is whether the part is on.
    port: Option<Port>,
}

/// Picks the signals to report: every output and on/off state, or only those
/// of the parts and ports in `watch`.
fn signals(
    circuit: &Circuit,
    catalog: &Catalog,
    watch: Option<&[String]>,
) -> Result<Vec<Signal>, String> {
    let mut all = Vec::new();
    for (id, part) in circuit.parts() {
        let Some(spec) = catalog.get(&part.kind) else {
            continue;
        };
        all.push(Signal {
            name: id.to_owned(),
            port: None,
        });
        all.extend(spec.outputs.iter().map(|output| {
            let port = Port::new(id, output.as_str());
            Signal {
                name: port.to_string(),
                port: Some(port),
            }
        }));
    }
    let Some(watch) = watch else {
        return Ok(all);
    };
    if let Some(name) = watch
        .iter()
        .find(|w| !all.iter().any(|s| watches(w, &s.name)))
    {
        return Err(format!(
            "`{name}` is not a part or an output in this circuit"
        ));
    }
    Ok(all
        .into_iter()
        .filter(|s| watch.iter().any(|w| watches(w, &s.name)))
        .collect())
}

/// Whether watching a part or port covers `signal`. Watching a part covers
/// its on/off state and all its outputs.
fn watches(watched: &str, signal: &str) -> bool {
    signal == watched
        || signal
            .split_once('.')
            .is_some_and(|(part, _)| part == watched)
}

fn record(sim: &Simulation, signals: &[Signal], t: f64, last: &mut [Option<u32>], run: &mut Run) {
    for (signal, last) in signals.iter().zip(last) {
        let value = match &signal.port {
            Some(port) => sim.output(port),
            None => sim.is_on(&signal.name).map(u32::from),
        };
        let Some(value) = value else {
            continue;
        };
        if last.replace(value) == Some(value) {
            continue;
        }
        if run.changes.len() >= MAX_CHANGES {
            run.truncated = true;
            return;
        }
        run.changes.push(Change {
            t,
            signal: signal.name.clone(),
            value,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOOR: &str = r#"
format = 1
rules = "vanilla-2026-12"
wires = ["gen.out1 -> sw.in", "sw.out -> door.in"]

[parts]
gen = { type = "test_generator", output = 10 }
sw = { type = "switch" }
door = { type = "door_controller" }
"#;

    fn door() -> CircuitFile {
        parse(DOOR, Catalog::vanilla()).unwrap()
    }

    fn set(at: f64, part: &str, param: &str, value: i64) -> Action {
        Action {
            at,
            part: part.into(),
            action: ActionKind::Set,
            param: Some(param.into()),
            value: Some(value),
        }
    }

    #[test]
    fn reports_where_a_circuit_settles() {
        let state = settle(&door(), Catalog::vanilla()).unwrap();
        assert!(state.settled);
        assert_eq!(state.parts["gen"].outputs["out1"], 10);
        assert_eq!(state.parts["sw"].on, Some(false));
        assert_eq!(state.parts["door"].on, Some(false));
    }

    #[test]
    fn records_changes_as_actions_are_applied() {
        let actions = [set(0.5, "sw", "on", 1), set(2.0, "sw", "on", 0)];
        let watch = ["door".to_owned()];
        let run = simulate(&door(), Catalog::vanilla(), 3.0, &actions, Some(&watch)).unwrap();
        let door: Vec<(&str, f64, u32)> = run
            .changes
            .iter()
            .map(|c| (c.signal.as_str(), c.t, c.value))
            .collect();
        assert_eq!(
            door,
            [
                ("door", 0.0, 0),
                ("door.out", 0.0, 0),
                ("door", 0.5, 1),
                ("door.out", 0.5, 9),
                ("door", 2.0, 0),
                ("door.out", 2.0, 0),
            ]
        );
        assert_eq!(run.end["door"].on, Some(false));
    }

    #[test]
    fn notes_presses_that_do_nothing() {
        let press = Action {
            at: 1.0,
            part: "sw".into(),
            action: ActionKind::Press,
            param: None,
            value: None,
        };
        let run = simulate(&door(), Catalog::vanilla(), 2.0, &[press], None).unwrap();
        assert_eq!(run.ignored.len(), 1);
    }

    #[test]
    fn reports_warnings_and_checks() {
        let source = r#"
format = 1
rules = "vanilla-2026-12"
wires = ["gen.out1 -> lamp.in"]
checks = ["lamp off", "gen.out1 >= 2"]

[parts]
gen = { type = "test_generator", output = 1 }
lamp = { type = "ceiling_light" }
"#;
        let file = parse(source, Catalog::vanilla()).unwrap();
        let state = settle(&file, Catalog::vanilla()).unwrap();
        assert_eq!(state.warnings, ["lamp gets 1 rW but needs 2 rW"]);
        let passes: Vec<_> = state.checks.iter().map(|c| c.passes).collect();
        assert_eq!(passes, [Some(true), Some(false)]);

        let run = simulate(&file, Catalog::vanilla(), 1.0, &[], None).unwrap();
        assert_eq!(run.warnings, state.warnings);
        assert_eq!(run.checks.len(), 2);
    }

    #[test]
    fn refuses_unknown_watch_names_and_long_runs() {
        let watch = ["lamp".to_owned()];
        assert!(simulate(&door(), Catalog::vanilla(), 1.0, &[], Some(&watch)).is_err());
        assert!(simulate(&door(), Catalog::vanilla(), MAX_SECONDS + 1.0, &[], None).is_err());
    }

    #[test]
    fn lists_every_problem_in_a_bad_circuit() {
        let bad = DOOR
            .replace("switch", "lever")
            .replace("output = 10", "output = -1");
        let problems = parse(&bad, Catalog::vanilla()).unwrap_err();
        assert_eq!(problems.lines().count(), 2, "{problems}");
    }
}
