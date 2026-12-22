//! Runs a case through Wireyard's simulator and records it like the plugin does.

use std::collections::BTreeMap;

use wireyard_core::{Catalog, Circuit, CircuitFile, Port, Simulation};

use crate::Result;
use crate::case::{ActionKind, Case, SETTLE};
use crate::trace::{Event, Sample, Trace};

const TICK: f64 = 0.1;

/// Each tick's results are stamped with the time the tick starts, so a part
/// whose input changes at `t` shows its new output at `t`, as in game.
pub fn simulate(case: &Case, file: &CircuitFile, catalog: &Catalog) -> Result<Trace> {
    let signals = crate::case::signals(file, catalog);
    let mut circuit = file.circuit.clone();
    let mut sim = build(&circuit, catalog)?;
    for _ in 0..(SETTLE / TICK).round() as u64 {
        sim.tick();
    }

    let mut actions = case.actions.clone();
    actions.sort_by(|a, b| a.at.total_cmp(&b.at));
    let mut actions = actions.into_iter().peekable();

    let mut trace = Trace {
        status: "done".into(),
        ..Trace::default()
    };
    let mut last = BTreeMap::new();
    record(&sim, &signals, 0.0, 0, &mut last, &mut trace);
    let ticks = (case.duration / TICK).round() as u64;
    for tick in 0..ticks {
        let t = tick as f64 * TICK;
        while let Some(action) = actions.next_if(|a| a.at <= t + TICK / 2.0) {
            match action.action {
                ActionKind::Press => {
                    sim.press(&action.part);
                }
                ActionKind::Switch if sim.fuel(&action.part).is_some() => {
                    if sim.is_on(&action.part) != Some(action.value != 0) {
                        sim.flip(&action.part);
                    }
                }
                ActionKind::Switch => {
                    edit(
                        &mut sim,
                        &mut circuit,
                        catalog,
                        &action.part,
                        "on",
                        action.value,
                    )?;
                }
                ActionKind::Detect => {
                    if sim.is_on(&action.part) != Some(action.value != 0) {
                        sim.flip(&action.part);
                    }
                }
                ActionKind::Output => {
                    let value = action.value;
                    edit(
                        &mut sim,
                        &mut circuit,
                        catalog,
                        &action.part,
                        "output",
                        value,
                    )?;
                }
            }
            trace.events.push(Event {
                t,
                frame: tick,
                part: action.part,
                action: format!("{:?}", action.action).to_lowercase(),
                value: action.value,
            });
        }
        sim.tick();
        record(&sim, &signals, t, tick, &mut last, &mut trace);
    }
    Ok(trace)
}

fn build(circuit: &Circuit, catalog: &Catalog) -> Result<Simulation> {
    Simulation::new(circuit, catalog).map_err(|problems| {
        let problems: Vec<String> = problems.iter().map(ToString::to_string).collect();
        problems.join("; ").into()
    })
}

/// Changes a setting the way the editor does: rebuild, keeping the old state.
fn edit(
    sim: &mut Simulation,
    circuit: &mut Circuit,
    catalog: &Catalog,
    part: &str,
    param: &str,
    value: i64,
) -> Result<()> {
    circuit
        .part_mut(part)
        .ok_or_else(|| format!("no part `{part}`"))?
        .set_param(param, value);
    let mut next = build(circuit, catalog)?;
    next.carry_over(sim);
    *sim = next;
    Ok(())
}

fn record(
    sim: &Simulation,
    signals: &[String],
    t: f64,
    frame: u64,
    last: &mut BTreeMap<String, i64>,
    trace: &mut Trace,
) {
    let mut values = BTreeMap::new();
    for signal in signals {
        let value = if let Some(part) = signal.strip_suffix(":charge") {
            sim.charge(part)
                .map(|rw_min| (rw_min * 60.0).round() as i64)
        } else if let Some((part, _)) = signal.split_once(':') {
            sim.is_on(part).map(i64::from)
        } else {
            signal
                .parse::<Port>()
                .ok()
                .and_then(|port| sim.output(&port))
                .map(i64::from)
        };
        if let Some(value) = value {
            if last.insert(signal.clone(), value) != Some(value) {
                values.insert(signal.clone(), value);
            }
        }
    }
    if !values.is_empty() || trace.samples.is_empty() {
        trace.samples.push(Sample { t, frame, values });
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    fn run(case: &str) -> Trace {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("cases")
            .join(case);
        let (case, file) = Case::load(&path).unwrap();
        simulate(&case, &file, Catalog::vanilla()).unwrap()
    }

    #[test]
    fn door_opens_and_closes_with_the_switch() {
        let trace = run("door-controller.toml");
        let open = trace.timeline("door:open").unwrap();
        assert_eq!(open.start, 0);
        assert_eq!(open.changes.len(), 2);
        let [(opened, 1), (closed, 0)] = open.changes[..] else {
            panic!("{open:?}");
        };
        assert!((opened - 0.5).abs() < 1e-9, "{opened}");
        assert!((closed - 3.5).abs() < 1e-9, "{closed}");
    }

    #[test]
    fn button_pulses_for_its_duration() {
        let trace = run("button-pulse.toml");
        let pulses = trace.timeline("btn.out").unwrap().pulses();
        assert_eq!(pulses.len(), 1);
        assert!((pulses[0] - 0.5).abs() < 1e-9, "{pulses:?}");
    }
}
