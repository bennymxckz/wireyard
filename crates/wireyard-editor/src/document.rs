//! Circuits as the editor sends them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use wireyard_core::check::InvalidCheck;
use wireyard_core::circuit::CircuitError;
use wireyard_core::{Catalog, Check, Circuit, CircuitFile, Port, share};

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

/// A document as it was opened.
#[derive(Debug, Serialize)]
pub struct Opened {
    #[serde(flatten)]
    document: Document,
    /// Wires and checks left out because their ports are no longer in the rules.
    dropped: Vec<String>,
}

/// Opens the text of a `.wyc` file.
pub fn open_file(text: &str) -> Result<Opened, String> {
    open(CircuitFile::from_toml(text).map_err(|e| e.to_string())?)
}

/// Opens a share code.
pub fn open_code(code: &str) -> Result<Opened, String> {
    open(share::decode(code).map_err(|e| e.to_string())?)
}

fn open(mut file: CircuitFile) -> Result<Opened, String> {
    let catalog = Catalog::vanilla();
    let dropped = file.drop_removed_ports(catalog);
    file.circuit.validate(catalog).map_err(|problems| {
        let problems: Vec<_> = problems.iter().take(5).map(ToString::to_string).collect();
        format!(
            "{}\n\nIt may need a newer version of Wireyard.",
            problems.join("\n")
        )
    })?;
    Ok(Opened {
        document: file.into(),
        dropped,
    })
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

#[cfg(test)]
mod tests {
    use super::*;

    const CIRCUIT: &str = r#"
        format = 1
        rules = "vanilla-2026-12"
        wires = ["gen.out1 -> igniter.in", "igniter.out -> lamp.in"]
        checks = ["lamp on", "igniter.out >= 8"]

        [parts]
        gen = { type = "test_generator" }
        igniter = { type = "igniter" }
        lamp = { type = "simple_light" }
    "#;

    #[test]
    fn leaves_out_wires_and_checks_on_ports_that_were_removed() {
        let opened = open_file(CIRCUIT).unwrap();
        assert_eq!(
            opened.dropped,
            ["igniter.out >= 8", "igniter.out -> lamp.in"]
        );
        assert_eq!(opened.document.circuit.wires.len(), 1);
        assert_eq!(opened.document.circuit.checks, ["lamp on"]);
    }

    #[test]
    fn refuses_parts_and_ports_it_does_not_know() {
        for (known, unknown) in [("simple_light", "laser_wall"), ("gen.out1", "gen.out9")] {
            let error = open_file(&CIRCUIT.replace(known, unknown)).unwrap_err();
            assert!(error.contains(unknown), "{error}");
        }
    }
}
