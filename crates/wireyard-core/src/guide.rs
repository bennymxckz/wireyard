//! Splits a circuit into steps for building it in game.

use std::collections::{BTreeSet, HashMap};

use crate::catalog::Catalog;
use crate::circuit::{Circuit, Wire};
use crate::layout::{Ports, Size, layout_separately};

/// A part to place, and the wires to run once it's there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Step {
    pub part: String,
    /// Where the part goes on a map of the circuit: its column, counted from
    /// the left, and how many pixels down it is.
    pub column: usize,
    pub y: i32,
    pub wires: Vec<Wire>,
}

/// The steps to build `circuit`, following power from left to right. Separate
/// circuits come one after another, and a wire is run as soon as both of its
/// parts are placed. Parts on the map are `size` pixels square.
pub fn steps(circuit: &Circuit, catalog: &Catalog, size: i32) -> Vec<Step> {
    let square = Size {
        width: size,
        height: size,
        port: size / 2,
    };
    let sizes = circuit
        .parts()
        .map(|(id, _)| (id.to_owned(), square))
        .collect();
    let mut circuits = layout_separately(circuit, catalog, &sizes, Ports::Middle);
    for parts in &mut circuits {
        parts.sort_by_key(|(_, position)| *position);
    }
    let columns: BTreeSet<i32> = circuits.iter().flatten().map(|(_, [x, _])| *x).collect();

    let mut steps: Vec<Step> = circuits
        .into_iter()
        .flatten()
        .map(|(part, [x, y])| Step {
            part,
            column: columns.range(..x).count(),
            y,
            wires: Vec::new(),
        })
        .collect();
    let order: HashMap<String, usize> = steps
        .iter()
        .enumerate()
        .map(|(i, step)| (step.part.clone(), i))
        .collect();
    for wire in circuit.wires() {
        let last = order[&wire.from.part].max(order[&wire.to.part]);
        steps[last].wires.push(wire.clone());
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CircuitFile;

    fn guide(wires: &[&str], parts: &str) -> Vec<(String, usize, Vec<String>)> {
        let source = format!("format = 1\nrules = \"test\"\nwires = {wires:?}\n[parts]\n{parts}");
        let file = CircuitFile::from_toml(&source).unwrap();
        steps(&file.circuit, Catalog::vanilla(), 44)
            .into_iter()
            .map(|step| {
                let wires = step.wires.iter();
                let wires = wires.map(|w| format!("{} -> {}", w.from, w.to)).collect();
                (step.part, step.column, wires)
            })
            .collect()
    }

    fn step(part: &str, column: usize, wires: &[&str]) -> (String, usize, Vec<String>) {
        let wires = wires.iter().map(|w| w.to_string()).collect();
        (part.to_owned(), column, wires)
    }

    #[test]
    fn follows_power_and_wires_each_part_as_it_is_placed() {
        assert_eq!(
            guide(
                &[
                    "br.branch -> lamp.in",
                    "sun.out -> br.in",
                    "br.out -> bat.in"
                ],
                "bat = { type = \"small_battery\" }\n\
                 br = { type = \"branch\" }\n\
                 lamp = { type = \"simple_light\" }\n\
                 sun = { type = \"solar_panel\" }",
            ),
            [
                step("sun", 0, &[]),
                step("br", 1, &["sun.out -> br.in"]),
                step("bat", 2, &["br.out -> bat.in"]),
                step("lamp", 2, &["br.branch -> lamp.in"]),
            ]
        );
    }

    #[test]
    fn a_wire_that_closes_a_loop_waits_for_the_later_part() {
        assert_eq!(
            guide(
                &[
                    "sun.out -> cell.in",
                    "cell.out -> timer.in",
                    "timer.out -> cell.reset"
                ],
                "cell = { type = \"memory_cell\" }\n\
                 sun = { type = \"solar_panel\" }\n\
                 timer = { type = \"timer\" }",
            ),
            [
                step("sun", 0, &[]),
                step("cell", 1, &["sun.out -> cell.in"]),
                step(
                    "timer",
                    2,
                    &["cell.out -> timer.in", "timer.out -> cell.reset"]
                ),
            ]
        );
    }

    #[test]
    fn finishes_one_circuit_before_starting_another() {
        assert_eq!(
            guide(
                &["a_sun.out -> a_lamp.in", "b_sun.out -> b_lamp.in"],
                "a_lamp = { type = \"simple_light\" }\n\
                 a_sun = { type = \"solar_panel\" }\n\
                 b_lamp = { type = \"simple_light\" }\n\
                 b_sun = { type = \"solar_panel\" }",
            ),
            [
                step("a_sun", 0, &[]),
                step("a_lamp", 1, &["a_sun.out -> a_lamp.in"]),
                step("b_sun", 0, &[]),
                step("b_lamp", 1, &["b_sun.out -> b_lamp.in"]),
            ]
        );
    }
}
