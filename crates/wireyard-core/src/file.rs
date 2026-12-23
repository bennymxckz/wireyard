//! The `.wyc` circuit file.
//!
//! A circuit is saved as TOML that reads well in a diff and is easy for people
//! and AI tools to write by hand:
//!
//! ```toml
//! format = 1
//! rules = "vanilla-2026-12"
//! name = "Auto furnace"
//! wires = [
//!     "sun.out -> br.in",
//!     "br.branch -> furnace.in",
//! ]
//! checks = ["furnace on"]
//!
//! [parts]
//! sun = { type = "solar_panel" }
//! br = { type = "branch", amount = 3 }
//! furnace = { type = "electric_furnace" }
//!
//! [layout]
//! sun = [40, 40]
//! ```

use std::collections::BTreeMap;
use std::fmt::Write;

use serde::Deserialize;

use crate::catalog::Catalog;
use crate::check::{Check, InvalidCheck};
use crate::circuit::{Circuit, CircuitError, Port};

/// The format version this crate writes. Files with a newer one are refused
/// rather than misread. Anything an older version would refuse, like a new key,
/// needs a new number, but only in the files that use it.
pub const FORMAT: i64 = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CircuitFile {
    pub name: Option<String>,
    /// The ruleset the circuit was built under, e.g. `vanilla-2026-12`.
    pub rules: String,
    pub circuit: Circuit,
    /// What should be true of the circuit as it runs.
    pub checks: Vec<Check>,
    /// Editor positions by part id. Parts without one are placed by the editor.
    pub layout: BTreeMap<String, [i32; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    #[serde(rename = "format")]
    _format: i64,
    rules: String,
    name: Option<String>,
    #[serde(default)]
    wires: Vec<String>,
    #[serde(default)]
    checks: Vec<String>,
    #[serde(default)]
    parts: BTreeMap<String, RawPart>,
    #[serde(default)]
    layout: BTreeMap<String, [i32; 2]>,
}

#[derive(Deserialize)]
struct RawPart {
    #[serde(rename = "type")]
    kind: String,
    #[serde(flatten)]
    params: BTreeMap<String, i64>,
}

impl CircuitFile {
    pub fn from_toml(source: &str) -> Result<CircuitFile, FileError> {
        let table: toml::Table = toml::from_str(source)?;
        match table.get("format").and_then(toml::Value::as_integer) {
            Some(FORMAT) => {}
            Some(format) => return Err(FileError::UnsupportedFormat(format)),
            None => return Err(FileError::MissingFormat),
        }
        let raw: Raw = table.try_into()?;

        let mut circuit = Circuit::new();
        for (id, part) in raw.parts {
            let added = circuit.add_part(id, part.kind)?;
            for (name, value) in part.params {
                added.set_param(name, value);
            }
        }
        for wire in &raw.wires {
            let (from, to) = wire
                .split_once("->")
                .ok_or_else(|| FileError::InvalidWire(wire.clone()))?;
            let parse = |s: &str| {
                s.parse::<Port>()
                    .map_err(|_| FileError::InvalidWire(wire.clone()))
            };
            circuit.connect(parse(from)?, parse(to)?)?;
        }
        let checks: Vec<Check> = raw
            .checks
            .iter()
            .map(|check| check.parse())
            .collect::<Result<_, _>>()?;
        if let Some(check) = checks.iter().find(|c| circuit.part(c.part()).is_none()) {
            return Err(FileError::UnknownCheckPart(check.part().to_owned()));
        }
        if let Some(id) = raw.layout.keys().find(|id| circuit.part(id).is_none()) {
            return Err(FileError::UnknownLayoutPart(id.clone()));
        }

        Ok(CircuitFile {
            name: raw.name,
            rules: raw.rules,
            circuit,
            checks,
            layout: raw.layout,
        })
    }

    pub fn to_toml(&self) -> String {
        let mut out = format!("format = {FORMAT}\nrules = {}\n", quote(&self.rules));
        if let Some(name) = &self.name {
            let _ = writeln!(out, "name = {}", quote(name));
        }
        let wires = self.circuit.wires();
        if !wires.is_empty() {
            out.push_str("wires = [\n");
            for wire in wires {
                let _ = writeln!(out, "    {},", quote(&wire.to_string()));
            }
            out.push_str("]\n");
        }
        if !self.checks.is_empty() {
            out.push_str("checks = [\n");
            for check in &self.checks {
                let _ = writeln!(out, "    {},", quote(&check.to_string()));
            }
            out.push_str("]\n");
        }

        out.push_str("\n[parts]\n");
        for (id, part) in self.circuit.parts() {
            let _ = write!(out, "{} = {{ type = {}", key(id), quote(&part.kind));
            for (name, value) in &part.params {
                let _ = write!(out, ", {} = {value}", key(name));
            }
            out.push_str(" }\n");
        }

        if !self.layout.is_empty() {
            out.push_str("\n[layout]\n");
            for (id, [x, y]) in &self.layout {
                let _ = writeln!(out, "{} = [{x}, {y}]", key(id));
            }
        }
        out
    }
}

impl CircuitFile {
    /// Takes out the wires and checks on ports that the rules no longer have.
    /// Returns what it took out, as written in the file.
    pub fn drop_removed_ports(&mut self, catalog: &Catalog) -> Vec<String> {
        let removed = |circuit: &Circuit, port: &Port| {
            circuit
                .part(&port.part)
                .and_then(|part| catalog.get(&part.kind))
                .is_some_and(|spec| spec.removed.contains(&port.port))
        };
        let mut dropped = Vec::new();
        self.checks.retain(|check| match check {
            Check::Power { port, .. } if removed(&self.circuit, port) => {
                dropped.push(check.to_string());
                false
            }
            _ => true,
        });
        let wires: Vec<_> = self
            .circuit
            .wires()
            .iter()
            .filter(|wire| removed(&self.circuit, &wire.from) || removed(&self.circuit, &wire.to))
            .cloned()
            .collect();
        for wire in wires {
            self.circuit.disconnect(&wire.from);
            dropped.push(wire.to_string());
        }
        dropped
    }
}

fn quote(s: &str) -> String {
    toml::Value::String(s.to_owned()).to_string()
}

fn key(s: &str) -> String {
    let bare = !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if bare { s.to_owned() } else { quote(s) }
}

#[derive(Debug, thiserror::Error)]
pub enum FileError {
    #[error(transparent)]
    Parse(#[from] toml::de::Error),
    #[error("the file has no `format` number")]
    MissingFormat,
    #[error("the file uses format {0}, which may need a newer version of Wireyard")]
    UnsupportedFormat(i64),
    #[error("`{0}` is not a wire; write it as `part.port -> part.port`")]
    InvalidWire(String),
    #[error(transparent)]
    InvalidCheck(#[from] InvalidCheck),
    #[error("there is a check for `{0}`, which is not a part")]
    UnknownCheckPart(String),
    #[error("the layout has a position for `{0}`, which is not a part")]
    UnknownLayoutPart(String),
    #[error(transparent)]
    Circuit(#[from] CircuitError),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Catalog;

    const FURNACE: &str = r#"format = 1
rules = "vanilla-2026-12"
name = "Auto furnace"
wires = [
    "sun.out -> br.in",
    "br.branch -> furnace.in",
]
checks = [
    "furnace on",
    "br.out >= 10",
]

[parts]
br = { type = "branch", amount = 3 }
furnace = { type = "electric_furnace" }
sun = { type = "solar_panel" }

[layout]
br = [200, 40]
sun = [40, 40]
"#;

    #[test]
    fn reads_a_circuit() {
        let file = CircuitFile::from_toml(FURNACE).unwrap();
        assert_eq!(file.name.as_deref(), Some("Auto furnace"));
        assert_eq!(file.rules, "vanilla-2026-12");
        assert_eq!(file.circuit.part("br").unwrap().params["amount"], 3);
        assert_eq!(file.circuit.wires().len(), 2);
        assert_eq!(file.layout["sun"], [40, 40]);
        assert_eq!(file.circuit.validate(Catalog::vanilla()), Ok(()));
    }

    #[test]
    fn writes_what_it_reads() {
        let file = CircuitFile::from_toml(FURNACE).unwrap();
        assert_eq!(file.to_toml(), FURNACE);
    }

    #[test]
    fn quotes_names_that_need_it() {
        let mut circuit = Circuit::new();
        circuit.add_part("lamp#1", "ceiling_light").unwrap();
        let file = CircuitFile {
            name: Some("Say \"hi\"".into()),
            rules: "vanilla-2026-12".into(),
            circuit,
            checks: vec!["lamp#1 on".parse().unwrap()],
            layout: BTreeMap::from([("lamp#1".into(), [-11, 0])]),
        };
        assert_eq!(CircuitFile::from_toml(&file.to_toml()).unwrap(), file);
    }

    #[test]
    fn an_empty_circuit_round_trips() {
        let file = CircuitFile {
            name: None,
            rules: "vanilla-2026-12".into(),
            circuit: Circuit::new(),
            checks: Vec::new(),
            layout: BTreeMap::new(),
        };
        assert_eq!(CircuitFile::from_toml(&file.to_toml()).unwrap(), file);
    }

    #[test]
    fn refuses_newer_and_missing_formats() {
        let newer = FURNACE.replace("format = 1", "format = 2");
        assert!(matches!(
            CircuitFile::from_toml(&newer),
            Err(FileError::UnsupportedFormat(2))
        ));
        let missing = FURNACE.replace("format = 1\n", "");
        assert!(matches!(
            CircuitFile::from_toml(&missing),
            Err(FileError::MissingFormat)
        ));
    }

    #[test]
    fn reports_bad_wires_and_layout() {
        let wire = FURNACE.replace("br.branch -> furnace.in", "br.branch furnace.in");
        assert!(matches!(
            CircuitFile::from_toml(&wire),
            Err(FileError::InvalidWire(_))
        ));
        let taken = FURNACE.replace("br.branch -> furnace.in", "br.branch -> br.in");
        assert!(matches!(
            CircuitFile::from_toml(&taken),
            Err(FileError::Circuit(_))
        ));
        let layout = FURNACE.replace("sun = [40, 40]", "moon = [40, 40]");
        assert!(matches!(
            CircuitFile::from_toml(&layout),
            Err(FileError::UnknownLayoutPart(id)) if id == "moon"
        ));
    }

    #[test]
    fn reports_bad_checks() {
        let check = FURNACE.replace("furnace on", "furnace lit");
        assert!(matches!(
            CircuitFile::from_toml(&check),
            Err(FileError::InvalidCheck(_))
        ));
        let part = FURNACE.replace("furnace on", "oven on");
        assert!(matches!(
            CircuitFile::from_toml(&part),
            Err(FileError::UnknownCheckPart(id)) if id == "oven"
        ));
    }

    #[test]
    fn rejects_unknown_keys() {
        let extra = FURNACE.replace("name = ", "colour = \"red\"\nname = ");
        assert!(matches!(
            CircuitFile::from_toml(&extra),
            Err(FileError::Parse(_))
        ));
    }
}
