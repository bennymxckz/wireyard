//! Changing a circuit in several steps at once, where either every step
//! applies or none do.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::catalog::Catalog;
use crate::check::{Check, InvalidCheck};
use crate::circuit::{Circuit, CircuitError, Port};

/// One step. Ports are written `part.port`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[cfg_attr(feature = "schemars", derive(schemars::JsonSchema))]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Edit {
    Add {
        /// A new id, without dots or spaces.
        id: String,
        #[serde(rename = "type")]
        kind: String,
        /// Params left out use their defaults.
        #[serde(default)]
        params: BTreeMap<String, i64>,
    },
    /// Removes a part with its wires and the checks on it.
    Remove {
        part: String,
    },
    /// Wires an output to an input.
    Connect {
        from: String,
        to: String,
    },
    /// Removes the wire leaving an output.
    Disconnect {
        from: String,
    },
    Set {
        part: String,
        param: String,
        value: i64,
    },
    AddCheck {
        check: String,
    },
    RemoveCheck {
        check: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EditError {
    /// Steps are numbered from 1.
    #[error("step {step}: {reason}")]
    Step { step: usize, reason: StepError },
    /// Every step applied, but the ruleset doesn't allow the result.
    #[error("{}", .0.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n"))]
    Invalid(Vec<CircuitError>),
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StepError {
    #[error(transparent)]
    Circuit(#[from] CircuitError),
    #[error(transparent)]
    InvalidCheck(#[from] InvalidCheck),
    #[error("no wire leaves {0}")]
    NoWire(Port),
    #[error("there is no check `{0}`")]
    NoCheck(Check),
}

/// Applies `edits` in order and returns the changed circuit and checks.
pub fn apply(
    circuit: &Circuit,
    checks: &[Check],
    edits: &[Edit],
    catalog: &Catalog,
) -> Result<(Circuit, Vec<Check>), EditError> {
    let mut circuit = circuit.clone();
    let mut checks = checks.to_vec();
    for (i, edit) in edits.iter().enumerate() {
        step(&mut circuit, &mut checks, edit).map_err(|reason| EditError::Step {
            step: i + 1,
            reason,
        })?;
    }
    circuit.validate(catalog).map_err(EditError::Invalid)?;
    Ok((circuit, checks))
}

fn step(circuit: &mut Circuit, checks: &mut Vec<Check>, edit: &Edit) -> Result<(), StepError> {
    let unknown = |part: &str| CircuitError::UnknownPart(part.to_owned());
    match edit {
        Edit::Add { id, kind, params } => {
            circuit.add_part(id, kind)?.params = params.clone();
        }
        Edit::Remove { part } => {
            circuit.remove_part(part).ok_or_else(|| unknown(part))?;
            checks.retain(|check| check.part() != part);
        }
        Edit::Connect { from, to } => circuit.connect(from.parse()?, to.parse()?)?,
        Edit::Disconnect { from } => {
            let from = from.parse()?;
            if circuit.disconnect(&from).is_none() {
                return Err(StepError::NoWire(from));
            }
        }
        Edit::Set { part, param, value } => {
            circuit
                .part_mut(part)
                .ok_or_else(|| unknown(part))?
                .set_param(param, *value);
        }
        Edit::AddCheck { check } => {
            let check: Check = check.parse()?;
            if circuit.part(check.part()).is_none() {
                return Err(unknown(check.part()).into());
            }
            if !checks.contains(&check) {
                checks.push(check);
            }
        }
        Edit::RemoveCheck { check } => {
            let check = check.parse()?;
            let Some(i) = checks.iter().position(|c| *c == check) else {
                return Err(StepError::NoCheck(check));
            };
            checks.remove(i);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn add(id: &str, kind: &str) -> Edit {
        Edit::Add {
            id: id.into(),
            kind: kind.into(),
            params: BTreeMap::new(),
        }
    }

    fn connect(from: &str, to: &str) -> Edit {
        Edit::Connect {
            from: from.into(),
            to: to.into(),
        }
    }

    fn lamp() -> (Circuit, Vec<Check>) {
        let edits = [
            add("sun", "solar_panel"),
            add("lamp", "ceiling_light"),
            connect("sun.out", "lamp.in"),
            Edit::AddCheck {
                check: "lamp on".into(),
            },
        ];
        apply(&Circuit::new(), &[], &edits, Catalog::vanilla()).unwrap()
    }

    fn error(edits: &[Edit]) -> String {
        let (circuit, checks) = lamp();
        apply(&circuit, &checks, edits, Catalog::vanilla())
            .unwrap_err()
            .to_string()
    }

    #[test]
    fn builds_a_circuit_from_nothing() {
        let (circuit, checks) = lamp();
        assert_eq!(circuit.parts().count(), 2);
        assert_eq!(circuit.wires().len(), 1);
        assert_eq!(checks.len(), 1);
    }

    #[test]
    fn puts_a_part_into_a_wire() {
        let (circuit, checks) = lamp();
        let edits = [
            Edit::Disconnect {
                from: "sun.out".into(),
            },
            add("sw", "switch"),
            Edit::Set {
                part: "sw".into(),
                param: "on".into(),
                value: 1,
            },
            connect("sun.out", "sw.in"),
            connect("sw.out", "lamp.in"),
        ];
        let (circuit, _) = apply(&circuit, &checks, &edits, Catalog::vanilla()).unwrap();
        let wires: Vec<String> = circuit.wires().iter().map(ToString::to_string).collect();
        assert_eq!(wires, ["sun.out -> sw.in", "sw.out -> lamp.in"]);
        assert_eq!(circuit.part("sw").unwrap().params["on"], 1);
    }

    #[test]
    fn removing_a_part_removes_its_checks() {
        let (circuit, checks) = lamp();
        let remove = Edit::Remove {
            part: "lamp".into(),
        };
        let (circuit, checks) = apply(&circuit, &checks, &[remove], Catalog::vanilla()).unwrap();
        assert!(circuit.wires().is_empty());
        assert!(checks.is_empty());
    }

    #[test]
    fn says_which_step_failed() {
        assert_eq!(
            error(&[add("sw", "switch"), connect("sun.out", "sw.in")]),
            "step 2: sun.out already has a wire; use a splitter or branch to feed more parts"
        );
        assert_eq!(
            error(&[Edit::Disconnect {
                from: "lamp.out".into()
            }]),
            "step 1: no wire leaves lamp.out"
        );
        assert_eq!(
            error(&[Edit::RemoveCheck {
                check: "lamp off".into()
            }]),
            "step 1: there is no check `lamp off`"
        );
        assert_eq!(
            error(&[Edit::AddCheck {
                check: "bat charging".into()
            }]),
            "step 1: there is no part called `bat`"
        );
    }

    #[test]
    fn refuses_a_result_the_rules_dont_allow() {
        assert_eq!(
            error(&[add("wind", "wind_turbine"), add("x", "flux_capacitor")]),
            "`wind` needs `output` to be set\n`x` has unknown type `flux_capacitor`"
        );
    }
}
