//! Circuits as the editor sends them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use wireyard_core::check::InvalidCheck;
use wireyard_core::circuit::CircuitError;
use wireyard_core::{Catalog, Check, Circuit, CircuitFile, Port};

#[derive(Debug, Deserialize, Serialize)]
pub struct CircuitData {
    parts: Vec<PartData>,
    wires: Vec<WireData>,
    #[serde(default)]
    checks: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
struct PartData {
    id: String,
    kind: String,
    #[serde(default)]
    params: BTreeMap<String, i64>,
}

/// Ports written as `part.port`.
#[derive(Debug, Deserialize, Serialize)]
struct WireData {
    from: String,
    to: String,
}

impl CircuitData {
    pub fn checks(&self) -> Result<Vec<Check>, InvalidCheck> {
        self.checks.iter().map(|check| check.parse()).collect()
    }

    pub fn build(self) -> Result<Circuit, CircuitError> {
        let mut circuit = Circuit::new();
        for part in self.parts {
            circuit.add_part(part.id, part.kind)?.params = part.params;
        }
        for wire in self.wires {
            circuit.connect(wire.from.parse::<Port>()?, wire.to.parse::<Port>()?)?;
        }
        Ok(circuit)
    }
}

impl From<&CircuitFile> for CircuitData {
    fn from(file: &CircuitFile) -> CircuitData {
        let circuit = &file.circuit;
        CircuitData {
            parts: circuit
                .parts()
                .map(|(id, part)| PartData {
                    id: id.to_owned(),
                    kind: part.kind.clone(),
                    params: part.params.clone(),
                })
                .collect(),
            wires: circuit
                .wires()
                .iter()
                .map(|wire| WireData {
                    from: wire.from.to_string(),
                    to: wire.to.to_string(),
                })
                .collect(),
            checks: file.checks.iter().map(ToString::to_string).collect(),
        }
    }
}

/// A circuit with its name and editor positions: everything a file holds.
#[derive(Debug, Deserialize, Serialize)]
pub struct Document {
    name: Option<String>,
    circuit: CircuitData,
    layout: BTreeMap<String, [i32; 2]>,
}

impl From<CircuitFile> for Document {
    fn from(file: CircuitFile) -> Document {
        Document {
            circuit: CircuitData::from(&file),
            name: file.name,
            layout: file.layout,
        }
    }
}

impl Document {
    pub fn into_file(self) -> Result<CircuitFile, String> {
        Ok(CircuitFile {
            name: self.name,
            rules: Catalog::vanilla().ruleset().to_owned(),
            checks: self.circuit.checks().map_err(|e| e.to_string())?,
            circuit: self.circuit.build().map_err(|e| e.to_string())?,
            layout: self.layout,
        })
    }
}
