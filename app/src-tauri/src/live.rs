//! The circuit open in the editor and its running simulation.

use std::collections::BTreeMap;

use serde::Serialize;
use wireyard_core::sim::{Cut, Warning};
use wireyard_core::{Catalog, Check, Circuit, Port, Simulation};

use crate::document::CircuitData;

#[derive(Debug)]
pub struct Live {
    circuit: Circuit,
    checks: Vec<Check>,
    catalog: &'static Catalog,
    pub sim: Simulation,
}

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

impl Live {
    /// Builds the circuit, starting from the state of `previous` if given.
    pub fn new(
        data: CircuitData,
        catalog: &'static Catalog,
        previous: Option<&Live>,
    ) -> Result<Live, Vec<String>> {
        let checks = data.checks().map_err(|e| vec![e.to_string()])?;
        let circuit = data.build().map_err(|e| vec![e.to_string()])?;
        let mut sim = Simulation::new(&circuit, catalog)
            .map_err(|errors| errors.iter().map(ToString::to_string).collect::<Vec<_>>())?;
        if let Some(previous) = previous {
            sim.carry_over(&previous.sim);
        }
        Ok(Live {
            circuit,
            checks,
            catalog,
            sim,
        })
    }

    pub fn snapshot(&self) -> Snapshot {
        let mut parts = BTreeMap::new();
        for (id, part) in self.circuit.parts() {
            let Some(spec) = self.catalog.get(&part.kind) else {
                continue;
            };
            let mut state = PartState {
                on: self.sim.is_on(id),
                inputs: BTreeMap::new(),
                outputs: BTreeMap::new(),
                cuts: BTreeMap::new(),
                charge: self.sim.charge(id),
                count: self.sim.count(id),
                fuel: self.sim.fuel(id),
            };
            for name in &spec.inputs {
                let port = Port::new(id, name.as_str());
                state
                    .inputs
                    .insert(name.clone(), self.sim.input(&port).unwrap_or(0));
                if let Some(cut) = self.sim.cut(&port) {
                    state.cuts.insert(name.clone(), cut);
                }
            }
            for name in &spec.outputs {
                let port = Port::new(id, name.as_str());
                state
                    .outputs
                    .insert(name.clone(), self.sim.output(&port).unwrap_or(0));
            }
            parts.insert(id.to_owned(), state);
        }
        Snapshot {
            ticks: self.sim.ticks(),
            settled: self.sim.is_settled(),
            parts,
            warnings: self.sim.warnings(),
            checks: self.checks.iter().map(|c| self.sim.check(c)).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(json: &str) -> CircuitData {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn snapshot_reports_ports_after_settling() {
        let mut live = Live::new(
            data(
                r#"{
                    "parts": [
                        { "id": "sun", "kind": "solar_panel", "params": { "output": 12 } },
                        { "id": "lamp", "kind": "ceiling_light" }
                    ],
                    "wires": [{ "from": "sun.out", "to": "lamp.in" }]
                }"#,
            ),
            Catalog::vanilla(),
            None,
        )
        .unwrap();
        live.sim.settle(100).unwrap();

        let snapshot = serde_json::to_value(live.snapshot()).unwrap();
        assert_eq!(snapshot["settled"], true);
        assert_eq!(snapshot["parts"]["sun"]["outputs"]["out"], 12);
        assert_eq!(snapshot["parts"]["lamp"]["inputs"]["in"], 12);
        assert_eq!(snapshot["parts"]["lamp"]["outputs"]["out"], 10);
        assert_eq!(snapshot["parts"]["lamp"]["on"], true);
    }

    #[test]
    fn snapshot_lists_warnings() {
        let mut live = Live::new(
            data(
                r#"{
                    "parts": [
                        { "id": "sun", "kind": "solar_panel", "params": { "output": 1 } },
                        { "id": "lamp", "kind": "ceiling_light" }
                    ],
                    "wires": [{ "from": "sun.out", "to": "lamp.in" }]
                }"#,
            ),
            Catalog::vanilla(),
            None,
        )
        .unwrap();
        live.sim.settle(100).unwrap();

        let snapshot = serde_json::to_value(live.snapshot()).unwrap();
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
        let mut first = Live::new(data(lamp), Catalog::vanilla(), None).unwrap();
        first.sim.settle(100).unwrap();

        let with_splitter = lamp.replace(
            r#"{ "id": "lamp""#,
            r#"{ "id": "split", "kind": "splitter" }, { "id": "lamp""#,
        );
        let second = Live::new(data(&with_splitter), Catalog::vanilla(), Some(&first)).unwrap();
        let snapshot = serde_json::to_value(second.snapshot()).unwrap();
        assert_eq!(snapshot["parts"]["lamp"]["inputs"]["in"], 20);
        assert_eq!(snapshot["parts"]["lamp"]["on"], true);
    }

    #[test]
    fn invalid_circuits_report_every_problem() {
        let errors = Live::new(
            data(
                r#"{
                    "parts": [
                        { "id": "wind", "kind": "wind_turbine" },
                        { "id": "x", "kind": "flux_capacitor" }
                    ],
                    "wires": []
                }"#,
            ),
            Catalog::vanilla(),
            None,
        )
        .unwrap_err();
        assert_eq!(errors.len(), 2, "{errors:?}");
    }

    #[test]
    fn bad_wires_are_rejected() {
        let errors = Live::new(
            data(r#"{ "parts": [{ "id": "a", "kind": "splitter" }], "wires": [{ "from": "a", "to": "b.in" }] }"#),
            Catalog::vanilla(),
            None,
        )
        .unwrap_err();
        assert_eq!(errors, ["`a` is not a port; write it as `part.port`"]);
    }
}
