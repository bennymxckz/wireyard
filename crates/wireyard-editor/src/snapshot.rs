//! Running the circuit, and what the editor shows of it.

use std::collections::BTreeMap;

use serde::Serialize;
use wireyard_core::sim::{Cut, Warning};
use wireyard_core::{Catalog, Port};

use crate::{CircuitData, Open};

/// Settling gives up after this many ticks (100 s in game).
const SETTLE_LIMIT: u64 = 1_000;

/// Every port value after the latest tick.
#[derive(Debug, Serialize)]
pub struct Snapshot {
    ticks: u64,
    settled: bool,
    parts: BTreeMap<String, PartState>,
    warnings: Vec<Warning>,
    /// Whether each check holds, or `None` if it can't be tested.
    checks: Vec<Option<bool>>,
}

#[derive(Debug, Serialize)]
struct PartState {
    on: Option<bool>,
    inputs: BTreeMap<String, u32>,
    outputs: BTreeMap<String, u32>,
    cuts: BTreeMap<String, Cut>,
    /// Battery charge in rW·min.
    charge: Option<f64>,
    count: Option<u32>,
    fuel: Option<u32>,
}

impl From<&Open> for Snapshot {
    fn from(open: &Open) -> Snapshot {
        let sim = &open.sim;
        let mut parts = BTreeMap::new();
        for (id, part) in open.circuit.parts() {
            let Some(spec) = Catalog::vanilla().get(&part.kind) else {
                continue;
            };
            let mut state = PartState {
                on: sim.is_on(id),
                inputs: BTreeMap::new(),
                outputs: BTreeMap::new(),
                cuts: BTreeMap::new(),
                charge: sim.charge(id),
                count: sim.count(id),
                fuel: sim.fuel(id),
            };
            for name in &spec.inputs {
                let port = Port::new(id, name.as_str());
                state
                    .inputs
                    .insert(name.clone(), sim.input(&port).unwrap_or(0));
                if let Some(cut) = sim.cut(&port) {
                    state.cuts.insert(name.clone(), cut);
                }
            }
            for name in &spec.outputs {
                let port = Port::new(id, name.as_str());
                state
                    .outputs
                    .insert(name.clone(), sim.output(&port).unwrap_or(0));
            }
            parts.insert(id.to_owned(), state);
        }
        Snapshot {
            ticks: sim.ticks(),
            settled: sim.is_settled(),
            parts,
            warnings: sim.warnings(),
            checks: open.checks.iter().map(|c| sim.check(c)).collect(),
        }
    }
}

/// Replaces the open circuit with the editor's. Power carries over from the
/// previous version, so only the parts affected by the edit change, unless this
/// is a `fresh` circuit that was just opened. `revision` is the last AI edit the
/// circuit includes. If the editor hasn't caught up with the latest one, nothing
/// is replaced; it loads again once it has.
pub fn load(
    open: &mut Open,
    data: CircuitData,
    revision: u64,
    fresh: bool,
) -> Result<Snapshot, Vec<String>> {
    if revision >= open.revision {
        let checks = data.checks().map_err(|e| vec![e.to_string()])?;
        let circuit = data.build().map_err(|e| vec![e.to_string()])?;
        let replaced = if fresh {
            open.restart(circuit, checks)
        } else {
            open.replace(circuit, checks)
        };
        replaced.map_err(|errors| errors.iter().map(ToString::to_string).collect::<Vec<_>>())?;
    }
    Ok(Snapshot::from(&*open))
}

pub fn step(open: &mut Open, ticks: u32) -> Snapshot {
    for _ in 0..ticks {
        open.sim.tick();
    }
    Snapshot::from(&*open)
}

pub fn settle(open: &mut Open) -> Snapshot {
    // A circuit that never settles still gets a snapshot; `settled` says which.
    let _ = open.sim.settle(SETTLE_LIMIT);
    Snapshot::from(&*open)
}

/// Presses a button. A press while it's still down from the last one does nothing.
pub fn press(open: &mut Open, part: &str) -> Snapshot {
    open.sim.press(part);
    Snapshot::from(&*open)
}

/// Flips a switch, as a player does in game.
pub fn flip(open: &mut Open, part: &str) -> Snapshot {
    open.sim.flip(part);
    Snapshot::from(&*open)
}

#[cfg(test)]
mod tests {
    use wireyard_core::Circuit;

    use super::*;

    fn data(json: &str) -> CircuitData {
        serde_json::from_str(json).unwrap()
    }

    fn empty() -> Open {
        Open::new(Circuit::new(), Vec::new()).unwrap()
    }

    fn snapshot(open: &Open) -> serde_json::Value {
        serde_json::to_value(Snapshot::from(open)).unwrap()
    }

    #[test]
    fn snapshot_reports_ports_after_settling() {
        let mut open = empty();
        load(
            &mut open,
            data(
                r#"{
                    "parts": [
                        { "id": "sun", "kind": "solar_panel", "params": { "output": 12 } },
                        { "id": "lamp", "kind": "ceiling_light" }
                    ],
                    "wires": [{ "from": "sun.out", "to": "lamp.in" }]
                }"#,
            ),
            0,
            false,
        )
        .unwrap();
        open.sim.settle(100).unwrap();

        let snapshot = snapshot(&open);
        assert_eq!(snapshot["settled"], true);
        assert_eq!(snapshot["parts"]["sun"]["outputs"]["out"], 12);
        assert_eq!(snapshot["parts"]["lamp"]["inputs"]["in"], 12);
        assert_eq!(snapshot["parts"]["lamp"]["outputs"]["out"], 10);
        assert_eq!(snapshot["parts"]["lamp"]["on"], true);
    }

    #[test]
    fn snapshot_lists_warnings() {
        let mut open = empty();
        load(
            &mut open,
            data(
                r#"{
                    "parts": [
                        { "id": "sun", "kind": "solar_panel", "params": { "output": 1 } },
                        { "id": "lamp", "kind": "ceiling_light" }
                    ],
                    "wires": [{ "from": "sun.out", "to": "lamp.in" }]
                }"#,
            ),
            0,
            false,
        )
        .unwrap();
        open.sim.settle(100).unwrap();

        let snapshot = snapshot(&open);
        assert_eq!(
            snapshot["warnings"],
            serde_json::json!([
                { "part": "lamp", "kind": "underpowered", "gets": 1, "needs": 2 }
            ])
        );
    }

    #[test]
    fn reloading_keeps_power_on_unchanged_parts() {
        let lamp = r#"{
            "parts": [
                { "id": "sun", "kind": "solar_panel" },
                { "id": "lamp", "kind": "ceiling_light" }
            ],
            "wires": [{ "from": "sun.out", "to": "lamp.in" }]
        }"#;
        let mut open = empty();
        load(&mut open, data(lamp), 0, false).unwrap();
        open.sim.settle(100).unwrap();

        let with_splitter = lamp.replace(
            r#"{ "id": "lamp""#,
            r#"{ "id": "split", "kind": "splitter" }, { "id": "lamp""#,
        );
        load(&mut open, data(&with_splitter), 0, false).unwrap();
        let snapshot = snapshot(&open);
        assert_eq!(snapshot["parts"]["lamp"]["inputs"]["in"], 20);
        assert_eq!(snapshot["parts"]["lamp"]["on"], true);
    }

    #[test]
    fn opening_a_circuit_starts_it_from_scratch() {
        let lamp = r#"{
            "parts": [
                { "id": "gen", "kind": "test_generator" },
                { "id": "switch", "kind": "switch" }
            ],
            "wires": [{ "from": "gen.out1", "to": "switch.in" }]
        }"#;
        let mut open = empty();
        load(&mut open, data(lamp), 0, true).unwrap();
        flip(&mut open, "switch");
        settle(&mut open);
        assert_eq!(open.sim.is_on("switch"), Some(true));

        load(&mut open, data(lamp), 0, true).unwrap();
        assert_eq!(open.sim.is_on("switch"), Some(false));
        assert_eq!(open.sim.ticks(), 0);
    }

    #[test]
    fn invalid_circuits_report_every_problem() {
        let errors = load(
            &mut empty(),
            data(
                r#"{
                    "parts": [
                        { "id": "wind", "kind": "wind_turbine" },
                        { "id": "x", "kind": "flux_capacitor" }
                    ],
                    "wires": []
                }"#,
            ),
            0,
            false,
        )
        .unwrap_err();
        assert_eq!(errors.len(), 2, "{errors:?}");
    }

    #[test]
    fn bad_wires_are_rejected() {
        let errors = load(
            &mut empty(),
            data(r#"{ "parts": [{ "id": "a", "kind": "splitter" }], "wires": [{ "from": "a", "to": "b.in" }] }"#),
            0,
            false,
        )
        .unwrap_err();
        assert_eq!(errors, ["`a` is not a port; write it as `part.port`"]);
    }

    #[test]
    fn an_editor_that_is_behind_doesnt_undo_an_ai_edit() {
        let mut open = empty();
        open.revision = 1;
        let lamp = r#"{ "parts": [{ "id": "lamp", "kind": "ceiling_light" }], "wires": [] }"#;
        load(&mut open, data(lamp), 0, false).unwrap();
        assert_eq!(open.circuit.parts().count(), 0);
        load(&mut open, data(lamp), 1, false).unwrap();
        assert_eq!(open.circuit.parts().count(), 1);
        assert_eq!(open.revision, 1);
    }
}
