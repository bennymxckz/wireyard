//! Circuits as the editor sends them, and saving and opening them as `.wyc` files.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use wireyard_core::check::InvalidCheck;
use wireyard_core::circuit::CircuitError;
use wireyard_core::{Check, Circuit, CircuitFile, Port};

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

pub fn open(path: &Path) -> Result<Document, String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let file = CircuitFile::from_toml(&text).map_err(|e| e.to_string())?;
    Ok(Document {
        circuit: CircuitData::from(&file),
        name: file.name,
        layout: file.layout,
    })
}

/// Writes to a temporary file first so a failed save never leaves half a circuit.
pub fn save(path: &Path, document: Document, rules: &str) -> Result<(), String> {
    if path.extension().is_none_or(|ext| ext != "wyc") {
        return Err("circuits are saved as .wyc files".to_owned());
    }
    let file = CircuitFile {
        name: document.name,
        rules: rules.to_owned(),
        checks: document.circuit.checks().map_err(|e| e.to_string())?,
        circuit: document.circuit.build().map_err(|e| e.to_string())?,
        layout: document.layout,
    };
    let temp = path.with_extension("wyc.tmp");
    fs::write(&temp, file.to_toml()).map_err(|e| e.to_string())?;
    fs::rename(&temp, path).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document() -> Document {
        serde_json::from_value(serde_json::json!({
            "name": "Lights",
            "circuit": {
                "parts": [
                    { "id": "gen", "kind": "test_generator" },
                    { "id": "lamp", "kind": "ceiling_light" }
                ],
                "wires": [{ "from": "gen.out1", "to": "lamp.in" }],
                "checks": ["lamp on"]
            },
            "layout": { "gen": [0, 0], "lamp": [220, 0] }
        }))
        .unwrap()
    }

    #[test]
    fn saves_and_opens_a_circuit() {
        let dir = std::env::temp_dir().join(format!("wireyard-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("lights.wyc");

        save(&path, document(), "vanilla-2026-12").unwrap();
        let opened = open(&path).unwrap();
        fs::remove_dir_all(&dir).unwrap();

        assert_eq!(
            serde_json::to_value(opened).unwrap(),
            serde_json::to_value(document()).unwrap()
        );
    }

    #[test]
    fn only_saves_wyc_files() {
        let path = std::env::temp_dir().join("wireyard-notes.txt");
        assert!(save(&path, document(), "vanilla-2026-12").is_err());
        assert!(!path.exists());
    }
}
