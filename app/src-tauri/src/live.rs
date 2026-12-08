//! The circuit open in the editor and its running simulation.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use wireyard_core::circuit::CircuitError;
use wireyard_core::sim::Cut;
use wireyard_core::{Catalog, Circuit, Port, Simulation};

/// A circuit as the editor sends it.
#[derive(Debug, Deserialize)]
pub struct CircuitData {
    parts: Vec<PartData>,
    wires: Vec<WireData>,
}

#[derive(Debug, Deserialize)]
struct PartData {
    id: String,
    kind: String,
    #[serde(default)]
    params: BTreeMap<String, i64>,
}

/// Ports written as `part.port`.
#[derive(Debug, Deserialize)]
struct WireData {
    from: String,
    to: String,
}

#[derive(Debug)]
pub struct Live {
    circuit: Circuit,
    catalog: &'static Catalog,
    pub sim: Simulation,
}

/// Every port value after the latest tick.
#[derive(Debug, Serialize)]
pub struct Snapshot {
    ticks: u64,
    settled: bool,
    parts: BTreeMap<String, PartState>,
}

#[derive(Debug, Serialize)]
struct PartState {
    on: Option<bool>,
    inputs: BTreeMap<String, u32>,
    outputs: BTreeMap<String, u32>,
    cuts: BTreeMap<String, Cut>,
}

impl Live {
    pub fn new(data: CircuitData, catalog: &'static Catalog) -> Result<Live, Vec<String>> {
        let error = |e: CircuitError| vec![e.to_string()];
        let mut circuit = Circuit::new();
        for part in data.parts {
            circuit.add_part(part.id, part.kind).map_err(error)?.params = part.params;
        }
        for wire in data.wires {
            let from = wire.from.parse::<Port>().map_err(error)?;
            let to = wire.to.parse::<Port>().map_err(error)?;
            circuit.connect(from, to).map_err(error)?;
        }
        let sim = Simulation::new(&circuit, catalog)
            .map_err(|errors| errors.iter().map(ToString::to_string).collect::<Vec<_>>())?;
        Ok(Live {
            circuit,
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
        )
        .unwrap_err();
        assert_eq!(errors.len(), 2, "{errors:?}");
    }

    #[test]
    fn bad_wires_are_rejected() {
        let errors = Live::new(
            data(r#"{ "parts": [{ "id": "a", "kind": "splitter" }], "wires": [{ "from": "a", "to": "b.in" }] }"#),
            Catalog::vanilla(),
        )
        .unwrap_err();
        assert_eq!(errors, ["`a` is not a port; write it as `part.port`"]);
    }
}
