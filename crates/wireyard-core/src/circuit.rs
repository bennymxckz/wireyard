//! The circuit being simulated: parts, their settings, and the wires between them.
//!
//! A [`Circuit`] is plain data. Structural rules that hold in every ruleset (one
//! wire per port, no wiring a part to itself) are enforced as it's edited;
//! anything that depends on the rules, such as port names and param ranges, is
//! checked by [`Circuit::validate`].

use std::collections::BTreeMap;
use std::fmt;
use std::str::FromStr;

use crate::catalog::Catalog;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Circuit {
    parts: BTreeMap<String, Part>,
    wires: Vec<Wire>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Part {
    /// Part type, a key in the catalog (`"splitter"`).
    pub kind: String,
    /// Params set on this part. Anything missing uses the catalog default.
    pub params: BTreeMap<String, i64>,
}

/// One end of a wire: a named port on a part, written `part.port`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Port {
    pub part: String,
    pub port: String,
}

/// A wire from an output port to an input port.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Wire {
    pub from: Port,
    pub to: Port,
}

impl Circuit {
    pub fn new() -> Circuit {
        Circuit::default()
    }

    pub fn add_part(
        &mut self,
        id: impl Into<String>,
        kind: impl Into<String>,
    ) -> Result<&mut Part, CircuitError> {
        let id = id.into();
        if id.is_empty()
            || id.contains(|c: char| c == '.' || c.is_whitespace())
            || id.contains("->")
        {
            return Err(CircuitError::InvalidId(id));
        }
        if self.parts.contains_key(&id) {
            return Err(CircuitError::DuplicatePart(id));
        }
        let part = Part {
            kind: kind.into(),
            params: BTreeMap::new(),
        };
        Ok(self.parts.entry(id).or_insert(part))
    }

    /// Removes a part and every wire attached to it.
    pub fn remove_part(&mut self, id: &str) -> Option<Part> {
        let part = self.parts.remove(id)?;
        self.wires.retain(|w| w.from.part != id && w.to.part != id);
        Some(part)
    }

    pub fn part(&self, id: &str) -> Option<&Part> {
        self.parts.get(id)
    }

    pub fn part_mut(&mut self, id: &str) -> Option<&mut Part> {
        self.parts.get_mut(id)
    }

    /// Parts in id order.
    pub fn parts(&self) -> impl Iterator<Item = (&str, &Part)> {
        self.parts.iter().map(|(id, part)| (id.as_str(), part))
    }

    pub fn wires(&self) -> &[Wire] {
        &self.wires
    }

    /// Wires `from` (an output) to `to` (an input).
    pub fn connect(&mut self, from: Port, to: Port) -> Result<(), CircuitError> {
        for port in [&from, &to] {
            if !self.parts.contains_key(&port.part) {
                return Err(CircuitError::UnknownPart(port.part.clone()));
            }
        }
        if from.part == to.part {
            return Err(CircuitError::SelfWire(from.part));
        }
        if self.wire_from(&from).is_some() {
            return Err(CircuitError::OutputInUse(from));
        }
        if self.wire_to(&to).is_some() {
            return Err(CircuitError::InputInUse(to));
        }
        self.wires.push(Wire { from, to });
        Ok(())
    }

    /// Removes the wire leaving `from`, if there is one.
    pub fn disconnect(&mut self, from: &Port) -> Option<Wire> {
        let index = self.wires.iter().position(|w| &w.from == from)?;
        Some(self.wires.remove(index))
    }

    pub fn wire_from(&self, output: &Port) -> Option<&Wire> {
        self.wires.iter().find(|w| &w.from == output)
    }

    pub fn wire_to(&self, input: &Port) -> Option<&Wire> {
        self.wires.iter().find(|w| &w.to == input)
    }

    /// Checks the circuit against a ruleset and returns every problem found.
    pub fn validate(&self, catalog: &Catalog) -> Result<(), Vec<CircuitError>> {
        let mut problems = Vec::new();
        for (id, part) in &self.parts {
            let Some(spec) = catalog.get(&part.kind) else {
                problems.push(CircuitError::UnknownKind {
                    part: id.clone(),
                    kind: part.kind.clone(),
                });
                continue;
            };
            for (name, &value) in &part.params {
                match spec.params.get(name) {
                    None => problems.push(CircuitError::UnknownParam {
                        part: id.clone(),
                        param: name.clone(),
                    }),
                    Some(param) => {
                        if let Err(reason) = param.check(value) {
                            problems.push(CircuitError::ParamOutOfRange {
                                part: id.clone(),
                                param: name.clone(),
                                reason,
                            });
                        }
                    }
                }
            }
            for (name, param) in &spec.params {
                if param.default.is_none() && !part.params.contains_key(name) {
                    problems.push(CircuitError::MissingParam {
                        part: id.clone(),
                        param: name.clone(),
                    });
                }
            }
        }
        for wire in &self.wires {
            let spec = |port: &Port| {
                self.parts
                    .get(&port.part)
                    .and_then(|p| catalog.get(&p.kind))
            };
            if spec(&wire.from).is_some_and(|s| !s.has_output(&wire.from.port)) {
                problems.push(CircuitError::UnknownOutput(wire.from.clone()));
            }
            if spec(&wire.to).is_some_and(|s| !s.has_input(&wire.to.port)) {
                problems.push(CircuitError::UnknownInput(wire.to.clone()));
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems)
        }
    }
}

impl Part {
    pub fn set_param(&mut self, name: impl Into<String>, value: i64) -> &mut Part {
        self.params.insert(name.into(), value);
        self
    }
}

impl Port {
    pub fn new(part: impl Into<String>, port: impl Into<String>) -> Port {
        Port {
            part: part.into(),
            port: port.into(),
        }
    }
}

impl fmt::Display for Port {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.part, self.port)
    }
}

impl FromStr for Port {
    type Err = CircuitError;

    fn from_str(s: &str) -> Result<Port, CircuitError> {
        match s.trim().split_once('.') {
            Some((part, port)) if !part.is_empty() && !port.is_empty() => Ok(Port::new(part, port)),
            _ => Err(CircuitError::InvalidPort(s.to_owned())),
        }
    }
}

impl fmt::Display for Wire {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} -> {}", self.from, self.to)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CircuitError {
    #[error("`{0}` is not a valid part id (it can't be empty or contain dots, spaces or `->`)")]
    InvalidId(String),
    #[error("`{0}` is not a port; write it as `part.port`")]
    InvalidPort(String),
    #[error("there is already a part called `{0}`")]
    DuplicatePart(String),
    #[error("there is no part called `{0}`")]
    UnknownPart(String),
    #[error("`{0}` can't be wired to itself")]
    SelfWire(String),
    #[error("{0} already has a wire; use a splitter or branch to feed more parts")]
    OutputInUse(Port),
    #[error("{0} already has a wire; use a root combiner to merge power")]
    InputInUse(Port),
    #[error("`{part}` has unknown type `{kind}`")]
    UnknownKind { part: String, kind: String },
    #[error("{0} is not an output")]
    UnknownOutput(Port),
    #[error("{0} is not an input")]
    UnknownInput(Port),
    #[error("`{part}` has no param `{param}`")]
    UnknownParam { part: String, param: String },
    #[error("`{part}` needs `{param}` to be set")]
    MissingParam { part: String, param: String },
    #[error("`{part}.{param}`: {reason}")]
    ParamOutOfRange {
        part: String,
        param: String,
        reason: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port(s: &str) -> Port {
        s.parse().unwrap()
    }

    fn lights() -> Circuit {
        let mut circuit = Circuit::new();
        circuit.add_part("gen", "test_generator").unwrap();
        circuit.add_part("split", "splitter").unwrap();
        circuit.add_part("lamp", "ceiling_light").unwrap();
        circuit.connect(port("gen.out1"), port("split.in")).unwrap();
        circuit
            .connect(port("split.out1"), port("lamp.in"))
            .unwrap();
        circuit
    }

    #[test]
    fn valid_circuit_passes() {
        assert_eq!(lights().validate(Catalog::vanilla()), Ok(()));
    }

    #[test]
    fn parses_and_prints_ports() {
        assert_eq!(port("split.out2"), Port::new("split", "out2"));
        assert_eq!(Port::new("split", "out2").to_string(), "split.out2");
        assert!("split".parse::<Port>().is_err());
        assert!(".out".parse::<Port>().is_err());
    }

    #[test]
    fn rejects_duplicate_and_invalid_ids() {
        let mut circuit = lights();
        assert_eq!(
            circuit.add_part("gen", "splitter").err(),
            Some(CircuitError::DuplicatePart("gen".into()))
        );
        for id in ["", "a.b", "a b", "a\tb", "a->b"] {
            assert_eq!(
                circuit.add_part(id, "splitter").err(),
                Some(CircuitError::InvalidId(id.into()))
            );
        }
    }

    #[test]
    fn one_wire_per_output() {
        let mut circuit = lights();
        circuit.add_part("lamp2", "ceiling_light").unwrap();
        assert_eq!(
            circuit.connect(port("split.out1"), port("lamp2.in")),
            Err(CircuitError::OutputInUse(port("split.out1")))
        );
    }

    #[test]
    fn one_wire_per_input() {
        let mut circuit = lights();
        assert_eq!(
            circuit.connect(port("split.out2"), port("lamp.in")),
            Err(CircuitError::InputInUse(port("lamp.in")))
        );
    }

    #[test]
    fn rejects_wiring_a_part_to_itself() {
        let mut circuit = lights();
        assert_eq!(
            circuit.connect(port("lamp.out"), port("lamp.in")),
            Err(CircuitError::SelfWire("lamp".into()))
        );
    }

    #[test]
    fn removing_a_part_removes_its_wires() {
        let mut circuit = lights();
        circuit.remove_part("split");
        assert!(circuit.wires().is_empty());
    }

    #[test]
    fn disconnect_frees_the_output() {
        let mut circuit = lights();
        assert!(circuit.disconnect(&port("split.out1")).is_some());
        assert!(circuit.connect(port("split.out1"), port("lamp.in")).is_ok());
    }

    #[test]
    fn validate_reports_every_problem() {
        let mut circuit = lights();
        circuit.add_part("wind", "wind_turbine").unwrap();
        circuit.add_part("mystery", "flux_capacitor").unwrap();
        circuit.part_mut("split").unwrap().set_param("amount", 5);
        circuit
            .add_part("br", "branch")
            .unwrap()
            .set_param("amount", 0);
        circuit
            .connect(port("lamp.power"), port("br.input"))
            .unwrap();

        let problems = circuit.validate(Catalog::vanilla()).unwrap_err();
        assert_eq!(
            problems,
            [
                CircuitError::ParamOutOfRange {
                    part: "br".into(),
                    param: "amount".into(),
                    reason: "0 is below the minimum of 1".into(),
                },
                CircuitError::UnknownKind {
                    part: "mystery".into(),
                    kind: "flux_capacitor".into()
                },
                CircuitError::UnknownParam {
                    part: "split".into(),
                    param: "amount".into()
                },
                CircuitError::MissingParam {
                    part: "wind".into(),
                    param: "output".into()
                },
                CircuitError::UnknownOutput(port("lamp.power")),
                CircuitError::UnknownInput(port("br.input")),
            ]
        );
    }
}
