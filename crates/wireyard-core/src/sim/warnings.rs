//! Problems in a running circuit that are likely mistakes in its design.

use std::fmt;

use serde::Serialize;

use super::{Cut, Logic, SimPart, Simulation, powered};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Warning {
    pub part: String,
    #[serde(flatten)]
    pub problem: Problem,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Problem {
    /// The wire into `input` does nothing.
    Cut { input: String, reason: Cut },
    /// The part gets power, but not enough to run.
    Underpowered { gets: u32, needs: u32 },
    /// A branch gets less than it is set to send to its `branch` output, so
    /// `out` gets nothing.
    Overloaded { gets: u32, amount: u32 },
    /// No power reaches the part, and nothing that turns on and off explains it.
    Unpowered,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let part = &self.part;
        match &self.problem {
            Problem::Cut { input, reason } => write!(f, "{part}.{input} is cut: {reason}"),
            Problem::Underpowered { gets, needs } => {
                write!(f, "{part} gets {gets} rW but needs {needs} rW")
            }
            Problem::Overloaded { gets, amount } => {
                write!(f, "{part} is set to {amount} rW but only gets {gets} rW")
            }
            Problem::Unpowered => write!(f, "no power reaches {part}"),
        }
    }
}

impl Simulation {
    /// Problems in the circuit as it stands, most serious first.
    ///
    /// A part left without power by a switch, gate or sensor that is off, or by
    /// a problem with a part before it, isn't reported.
    pub fn warnings(&self) -> Vec<Warning> {
        let explained = self.explained();
        let mut ids: Vec<(&String, usize)> = self.index.iter().map(|(id, &i)| (id, i)).collect();
        ids.sort_unstable();

        let mut found = Vec::new();
        for (id, i) in ids {
            let part = &self.parts[i];
            let mut add = |problem| {
                found.push(Warning {
                    part: id.clone(),
                    problem,
                });
            };
            for (input, cut) in part.input_names.iter().zip(&part.cuts) {
                if let &Some(reason) = cut {
                    add(Problem::Cut {
                        input: input.clone(),
                        reason,
                    });
                }
            }
            let Some(&gets) = part.inputs.first() else {
                continue;
            };
            if let Logic::Branch { amount } = part.logic {
                if gets > 0 && gets < amount {
                    add(Problem::Overloaded { gets, amount });
                }
            }
            if let Some(needs) = part.consumption() {
                if gets > 0 && gets < needs {
                    add(Problem::Underpowered { gets, needs });
                } else if gets == 0 && !explained[i] && part.cuts[0].is_none() {
                    add(Problem::Unpowered);
                }
            }
        }
        found.sort_by_key(|w| match w.problem {
            Problem::Cut { .. } => 0,
            Problem::Underpowered { .. } => 1,
            Problem::Overloaded { .. } => 2,
            Problem::Unpowered => 3,
        });
        found
    }

    /// Whether each part is downstream of something that holds power back.
    fn explained(&self) -> Vec<bool> {
        let mut explained = vec![false; self.parts.len()];
        let mut stack: Vec<usize> = (0..self.parts.len())
            .filter(|&i| self.parts[i].holds_power_back())
            .collect();
        while let Some(i) = stack.pop() {
            let part = &self.parts[i];
            for (target, &value) in part.targets.iter().zip(&part.outputs) {
                let &Some((to, input)) = target else {
                    continue;
                };
                if value == 0 && !self.parts[to].controls[input] && !explained[to] {
                    explained[to] = true;
                    stack.push(to);
                }
            }
        }
        explained
    }
}

impl SimPart {
    /// Power the part needs to run, if it needs any.
    fn consumption(&self) -> Option<u32> {
        match self.logic {
            Logic::Consumer { consumption, .. }
            | Logic::Appliance { consumption, .. }
            | Logic::AnimatedSign { consumption, .. }
            | Logic::Biofuel { consumption, .. }
            | Logic::Door { consumption, .. }
            | Logic::Detector { consumption, .. }
            | Logic::StorageMonitor { consumption, .. }
            | Logic::Clock { consumption, .. }
            | Logic::Receiver { consumption, .. } => Some(consumption),
            Logic::Conveyor(c) => Some(c.consumption),
            Logic::Turret(t) => Some(t.consumption),
            Logic::Seismic(s) => Some(s.consumption),
            Logic::Target(_) => Some(1),
            _ => None,
        }
        .filter(|&consumption| consumption > 0)
    }

    /// Whether the part can give nothing even though the circuit is sound:
    /// because of the state it is in, or because of a problem of its own.
    fn holds_power_back(&self) -> bool {
        match self.logic {
            Logic::Consumer { consumption, .. } | Logic::Door { consumption, .. } => {
                !powered(self.inputs[0], consumption)
            }
            Logic::Branch { amount } => self.inputs[0] > 0 && self.inputs[0] < amount,
            Logic::Source { .. }
            | Logic::Splitter
            | Logic::Combiner
            | Logic::Tunnel { .. }
            | Logic::Battery(_) => false,
            _ => true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Catalog, CircuitFile};

    fn warnings(wires: &str, parts: &str) -> Vec<(String, Problem)> {
        let source = format!("format = 1\nrules = \"test\"\nwires = [{wires}]\n[parts]\n{parts}");
        let file = CircuitFile::from_toml(&source).unwrap();
        let mut sim = Simulation::new(&file.circuit, Catalog::vanilla()).unwrap();
        sim.settle(100).unwrap();
        sim.warnings()
            .into_iter()
            .map(|w| (w.part, w.problem))
            .collect()
    }

    #[test]
    fn a_working_circuit_has_no_warnings() {
        let found = warnings(
            r#""sun.out -> lamp.in""#,
            r#"sun = { type = "solar_panel" }
               lamp = { type = "ceiling_light" }"#,
        );
        assert_eq!(found, []);
    }

    #[test]
    fn reports_a_part_with_too_little_power_but_not_the_ones_after_it() {
        let found = warnings(
            r#""sun.out -> a.in", "a.out -> b.in""#,
            r#"sun = { type = "solar_panel", output = 1 }
               a = { type = "ceiling_light" }
               b = { type = "ceiling_light" }"#,
        );
        let short = Problem::Underpowered { gets: 1, needs: 2 };
        assert_eq!(found, [("a".to_owned(), short)]);
    }

    #[test]
    fn reports_an_unwired_consumer() {
        let found = warnings("", r#"lamp = { type = "ceiling_light" }"#);
        assert_eq!(found, [("lamp".to_owned(), Problem::Unpowered)]);
    }

    #[test]
    fn a_switch_that_is_off_explains_a_lack_of_power() {
        let found = warnings(
            r#""sun.out -> sw.in", "sw.out -> split.in", "split.out1 -> lamp.in""#,
            r#"sun = { type = "solar_panel" }
               sw = { type = "switch", on = 0 }
               split = { type = "splitter" }
               lamp = { type = "ceiling_light" }"#,
        );
        assert_eq!(found, []);
    }

    #[test]
    fn reports_a_branch_set_above_its_input_but_not_what_that_starves() {
        let found = warnings(
            r#""sun.out -> br.in", "br.branch -> lamp.in", "br.out -> other.in""#,
            r#"sun = { type = "solar_panel", output = 5 }
               br = { type = "branch", amount = 8 }
               lamp = { type = "ceiling_light" }
               other = { type = "ceiling_light" }"#,
        );
        let over = Problem::Overloaded { gets: 5, amount: 8 };
        assert_eq!(found, [("br".to_owned(), over)]);
    }

    #[test]
    fn reports_a_short_loop_on_the_input_it_cuts() {
        let found = warnings(
            r#""sun.out -> or.a", "or.out -> sw.in", "sw.out -> or.b""#,
            r#"sun = { type = "solar_panel" }
               or = { type = "or_switch" }
               sw = { type = "switch", on = 1 }"#,
        );
        let cut = Problem::Cut {
            input: "b".to_owned(),
            reason: Cut::Loop,
        };
        assert_eq!(found, [("or".to_owned(), cut)]);
    }
}
