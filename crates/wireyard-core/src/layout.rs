//! Places a circuit's parts so power reads left to right.
//!
//! A part's column is one past its furthest upstream part. Its first output
//! carries on along the same row, and each other output drops to the first free
//! row below, so a chain of branches reads as one line with its loads hanging
//! off it. Wires that close a loop are left out when placing parts.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::catalog::Catalog;
use crate::circuit::Circuit;

/// Space left between parts that already have a place and new parts laid out
/// below them.
const NEW_PARTS_GAP: i32 = 240;

/// Editor pixels between columns and between rows.
const COLUMN_GAP: i32 = 48;
const ROW_GAP: i32 = 24;
/// The size assumed for a part the caller gives no size for: the editor's
/// default node, whose height grows with its rows of ports.
const NODE_WIDTH: i32 = 172;
const NODE_BASE: i32 = 110;
const PORT_ROW: i32 = 22;

/// Editor positions for every part, keyed by part id, assuming the editor's
/// default node size.
pub fn layout(circuit: &Circuit, catalog: &Catalog) -> BTreeMap<String, [i32; 2]> {
    layout_sized(circuit, catalog, &BTreeMap::new())
}

/// Like [`layout`], with the width and height of each part as drawn. Columns
/// and rows are as wide and tall as their largest part.
pub fn layout_sized(
    circuit: &Circuit,
    catalog: &Catalog,
    sizes: &BTreeMap<String, [i32; 2]>,
) -> BTreeMap<String, [i32; 2]> {
    let graph = Graph::new(circuit, catalog, sizes);
    let columns = graph.columns();
    let cells = graph.rows(&columns);

    let mut widths: BTreeMap<usize, i32> = BTreeMap::new();
    let mut heights: BTreeMap<usize, i32> = BTreeMap::new();
    for (&part, &(column, row)) in &cells {
        let [width, height] = graph.sizes[part];
        let w = widths.entry(column).or_insert(0);
        *w = (*w).max(width);
        let h = heights.entry(row).or_insert(0);
        *h = (*h).max(height);
    }
    let starts = |spans: &BTreeMap<usize, i32>, gap: i32| {
        let mut at = 0;
        let mut starts = HashMap::new();
        for (&index, &span) in spans {
            starts.insert(index, at);
            at += span + gap;
        }
        starts
    };
    let lefts = starts(&widths, COLUMN_GAP);
    let tops = starts(&heights, ROW_GAP);

    cells
        .into_iter()
        .map(|(part, (column, row))| (graph.ids[part].clone(), [lefts[&column], tops[&row]]))
        .collect()
}

/// Gives every part in `circuit` a position. With `all`, or when nothing has a
/// position yet, every part is laid out. Otherwise parts keep their positions
/// and the rest are laid out below them.
pub fn arrange(
    circuit: &Circuit,
    catalog: &Catalog,
    positions: &mut BTreeMap<String, [i32; 2]>,
    sizes: &BTreeMap<String, [i32; 2]>,
    all: bool,
) {
    positions.retain(|id, _| circuit.part(id).is_some());
    let laid_out = layout_sized(circuit, catalog, sizes);
    if all || positions.is_empty() {
        *positions = laid_out;
        return;
    }
    let below = positions.values().map(|&[_, y]| y).max().unwrap_or(0) + NEW_PARTS_GAP;
    for (id, [x, y]) in laid_out {
        positions.entry(id).or_insert([x, y + below]);
    }
}

struct Graph {
    ids: Vec<String>,
    sizes: Vec<[i32; 2]>,
    /// For each part, the part fed by each output, in port order.
    outputs: Vec<Vec<Option<usize>>>,
    fed: Vec<bool>,
}

impl Graph {
    fn new(circuit: &Circuit, catalog: &Catalog, sizes: &BTreeMap<String, [i32; 2]>) -> Graph {
        let ids: Vec<String> = circuit.parts().map(|(id, _)| id.to_owned()).collect();
        let index: HashMap<&str, usize> = ids
            .iter()
            .enumerate()
            .map(|(i, id)| (id.as_str(), i))
            .collect();
        let mut drawn = Vec::new();
        let mut outputs = Vec::new();
        for (id, part) in circuit.parts() {
            let (inputs, ports) = catalog.get(&part.kind).map_or((0, Vec::new()), |spec| {
                (spec.inputs.len(), spec.outputs.clone())
            });
            let rows = i32::try_from(inputs.max(ports.len())).unwrap_or(0);
            drawn.push(
                sizes
                    .get(id)
                    .copied()
                    .unwrap_or([NODE_WIDTH, NODE_BASE + rows * PORT_ROW]),
            );
            outputs.push(ports);
        }
        let mut targets: Vec<Vec<Option<usize>>> = outputs
            .iter()
            .map(|ports| vec![None; ports.len()])
            .collect();
        let mut fed = vec![false; ids.len()];
        for wire in circuit.wires() {
            let (Some(&from), Some(&to)) = (
                index.get(wire.from.part.as_str()),
                index.get(wire.to.part.as_str()),
            ) else {
                continue;
            };
            if let Some(port) = outputs[from].iter().position(|p| *p == wire.from.port) {
                targets[from][port] = Some(to);
                fed[to] = true;
            }
        }
        Graph {
            ids,
            sizes: drawn,
            outputs: targets,
            fed,
        }
    }

    fn targets(&self, part: usize) -> impl Iterator<Item = usize> + '_ {
        self.outputs[part].iter().flatten().copied()
    }

    /// Parts to start from: unfed parts first, then one part of each loop that
    /// nothing feeds from outside.
    fn starts(&self) -> Vec<usize> {
        let mut starts: Vec<usize> = (0..self.ids.len()).filter(|&i| !self.fed[i]).collect();
        let mut seen = vec![false; self.ids.len()];
        for &start in &starts {
            self.reach(start, &mut seen);
        }
        for i in 0..self.ids.len() {
            if !seen[i] {
                starts.push(i);
                self.reach(i, &mut seen);
            }
        }
        starts
    }

    fn reach(&self, from: usize, seen: &mut [bool]) {
        let mut stack = vec![from];
        while let Some(part) = stack.pop() {
            if !std::mem::replace(&mut seen[part], true) {
                stack.extend(self.targets(part));
            }
        }
    }

    /// Wires that lead back to a part upstream of them, found by walking
    /// depth first from each start.
    fn loops(&self) -> HashSet<(usize, usize)> {
        #[derive(Clone, Copy, PartialEq)]
        enum Mark {
            New,
            Open,
            Done,
        }
        let mut marks = vec![Mark::New; self.ids.len()];
        let mut loops = HashSet::new();
        for start in self.starts() {
            if marks[start] != Mark::New {
                continue;
            }
            marks[start] = Mark::Open;
            let mut stack = vec![(start, 0)];
            while let Some((part, next)) = stack.last_mut() {
                let part = *part;
                let Some(target) = self.outputs[part].get(*next).copied() else {
                    marks[part] = Mark::Done;
                    stack.pop();
                    continue;
                };
                *next += 1;
                let Some(target) = target else {
                    continue;
                };
                match marks[target] {
                    Mark::Open => {
                        loops.insert((part, target));
                    }
                    Mark::New => {
                        marks[target] = Mark::Open;
                        stack.push((target, 0));
                    }
                    Mark::Done => {}
                }
            }
        }
        loops
    }

    /// Each part's column: one past the furthest part feeding it.
    fn columns(&self) -> Vec<usize> {
        let loops = self.loops();
        let mut waiting = vec![0usize; self.ids.len()];
        for part in 0..self.ids.len() {
            for target in self.targets(part) {
                if !loops.contains(&(part, target)) {
                    waiting[target] += 1;
                }
            }
        }
        let mut columns = vec![0; self.ids.len()];
        let mut ready: Vec<usize> = (0..self.ids.len()).filter(|&i| waiting[i] == 0).collect();
        while let Some(part) = ready.pop() {
            for target in self.targets(part) {
                if loops.contains(&(part, target)) {
                    continue;
                }
                columns[target] = columns[target].max(columns[part] + 1);
                waiting[target] -= 1;
                if waiting[target] == 0 {
                    ready.push(target);
                }
            }
        }
        columns
    }

    /// Each part's column and row. Every part hangs from the first part that
    /// reaches it, walking outputs in port order.
    fn rows(&self, columns: &[usize]) -> BTreeMap<usize, (usize, usize)> {
        let mut children = vec![Vec::new(); self.ids.len()];
        let mut placed = vec![false; self.ids.len()];
        let mut roots = Vec::new();
        for start in self.starts() {
            if std::mem::replace(&mut placed[start], true) {
                continue;
            }
            roots.push(start);
            let mut stack = vec![start];
            while let Some(part) = stack.pop() {
                let mut found = Vec::new();
                for target in self.targets(part) {
                    if !std::mem::replace(&mut placed[target], true) {
                        found.push(target);
                    }
                }
                stack.extend(found.iter().rev());
                children[part] = found;
            }
        }

        let mut cells = BTreeMap::new();
        let mut taken = HashSet::new();
        let mut bottom = 0;
        for root in roots {
            let shape = shape(root, &children, columns);
            // A start that feeds parts already placed is tucked in beside them;
            // a separate circuit goes below everything so far.
            let joins = self.targets(root).any(|t| cells.contains_key(&t));
            let first = if joins || cells.is_empty() {
                0
            } else {
                bottom + 1
            };
            let offset = free_offset(&shape, &taken, first);
            for (part, column, row) in shape {
                taken.insert((column, row + offset));
                bottom = bottom.max(row + offset);
                cells.insert(part, (column, row + offset));
            }
        }
        cells
    }
}

/// The parts hanging from `part`, with their columns and rows relative to it.
fn shape(part: usize, children: &[Vec<usize>], columns: &[usize]) -> Vec<(usize, usize, usize)> {
    let mut cells = vec![(part, columns[part], 0)];
    let mut taken: HashSet<(usize, usize)> = HashSet::from([(columns[part], 0)]);
    for (i, &child) in children[part].iter().enumerate() {
        let sub = shape(child, children, columns);
        let offset = free_offset(&sub, &taken, usize::from(i > 0));
        for (part, column, row) in sub {
            taken.insert((column, row + offset));
            cells.push((part, column, row + offset));
        }
    }
    cells
}

/// The first row offset, from `first` down, where `shape` overlaps nothing taken.
fn free_offset(
    shape: &[(usize, usize, usize)],
    taken: &HashSet<(usize, usize)>,
    first: usize,
) -> usize {
    (first..)
        .find(|offset| {
            shape
                .iter()
                .all(|&(_, column, row)| !taken.contains(&(column, row + offset)))
        })
        .unwrap_or(first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CircuitFile;

    fn positions(source: &str) -> BTreeMap<String, [i32; 2]> {
        let file = CircuitFile::from_toml(source).unwrap();
        layout(&file.circuit, Catalog::vanilla())
    }

    fn cell(positions: &BTreeMap<String, [i32; 2]>, id: &str) -> (i32, i32) {
        let [x, y] = positions[id];
        (x / (NODE_WIDTH + COLUMN_GAP), y)
    }

    #[test]
    fn a_branch_chain_is_one_row_with_its_loads_below() {
        let p = positions(
            r#"
format = 1
rules = "vanilla-2026-12"
wires = [
    "sun.out -> b1.in",
    "b1.branch -> lamp1.in",
    "b1.out -> b2.in",
    "b2.branch -> lamp2.in",
    "b2.out -> lamp3.in",
]

[parts]
sun = { type = "solar_panel" }
b1 = { type = "branch", amount = 1 }
b2 = { type = "branch", amount = 1 }
lamp1 = { type = "simple_light" }
lamp2 = { type = "simple_light" }
lamp3 = { type = "simple_light" }
"#,
        );
        let trunk = cell(&p, "sun").1;
        assert_eq!(cell(&p, "sun"), (0, trunk));
        assert_eq!(cell(&p, "b1"), (1, trunk));
        assert_eq!(cell(&p, "b2"), (2, trunk));
        assert_eq!(cell(&p, "lamp3"), (3, trunk));
        let below = cell(&p, "lamp1").1;
        assert!(below > trunk);
        assert_eq!(cell(&p, "lamp1"), (2, below));
        assert_eq!(cell(&p, "lamp2"), (3, below));
    }

    #[test]
    fn a_combiner_sits_past_its_furthest_input() {
        let p = positions(
            r#"
format = 1
rules = "vanilla-2026-12"
wires = [
    "a.out -> br.in",
    "br.out -> rc.in1",
    "b.out -> rc.in2",
    "rc.out -> lamp.in",
]

[parts]
a = { type = "solar_panel" }
b = { type = "solar_panel" }
br = { type = "branch", amount = 1 }
rc = { type = "root_combiner" }
lamp = { type = "simple_light" }
"#,
        );
        assert_eq!(cell(&p, "rc").0, 2);
        assert_eq!(cell(&p, "lamp").0, 3);
        assert_eq!(cell(&p, "a").0, 0);
        assert_eq!(cell(&p, "b").0, 0);
        assert_ne!(p["a"], p["b"]);
    }

    #[test]
    fn arranging_keeps_existing_positions_and_places_new_parts_below() {
        let file = CircuitFile::from_toml(
            r#"
format = 1
rules = "vanilla-2026-12"
wires = ["sun.out -> lamp.in"]

[parts]
sun = { type = "solar_panel" }
lamp = { type = "simple_light" }
"#,
        )
        .unwrap();
        let mut positions = BTreeMap::from([
            ("lamp".to_owned(), [-300, 500]),
            ("gone".to_owned(), [0, 0]),
        ]);
        arrange(
            &file.circuit,
            Catalog::vanilla(),
            &mut positions,
            &BTreeMap::new(),
            false,
        );
        assert_eq!(positions.len(), 2);
        assert_eq!(positions["lamp"], [-300, 500]);
        assert!(positions["sun"][1] > 500);

        arrange(
            &file.circuit,
            Catalog::vanilla(),
            &mut positions,
            &BTreeMap::new(),
            true,
        );
        assert_eq!(positions, layout(&file.circuit, Catalog::vanilla()));
    }

    #[test]
    fn columns_and_rows_fit_the_parts_drawn_in_them() {
        let file = CircuitFile::from_toml(
            r#"
format = 1
rules = "vanilla-2026-12"
wires = ["sun.out -> br.in", "br.branch -> a.in", "br.out -> b.in"]

[parts]
sun = { type = "solar_panel" }
br = { type = "branch", amount = 1 }
a = { type = "simple_light" }
b = { type = "simple_light" }
"#,
        )
        .unwrap();
        let sizes = BTreeMap::from([
            ("sun".to_owned(), [300, 80]),
            ("br".to_owned(), [236, 200]),
            ("a".to_owned(), [236, 90]),
            ("b".to_owned(), [236, 90]),
        ]);
        let p = layout_sized(&file.circuit, Catalog::vanilla(), &sizes);
        assert_eq!(p["sun"], [0, 0]);
        assert_eq!(p["br"], [300 + COLUMN_GAP, 0]);
        assert_eq!(p["b"], [300 + 236 + 2 * COLUMN_GAP, 0]);
        assert_eq!(p["a"], [300 + 236 + 2 * COLUMN_GAP, 200 + ROW_GAP]);
    }

    #[test]
    fn loops_and_separate_circuits_get_a_place() {
        let p = positions(
            r#"
format = 1
rules = "vanilla-2026-12"
wires = [
    "s1.out1 -> s2.in",
    "s2.out1 -> s1.in",
    "sun.out -> lamp.in",
]

[parts]
s1 = { type = "splitter" }
s2 = { type = "splitter" }
sun = { type = "solar_panel" }
lamp = { type = "simple_light" }
"#,
        );
        assert_eq!(p.len(), 4);
        let unique: HashSet<[i32; 2]> = p.values().copied().collect();
        assert_eq!(unique.len(), 4);
        assert!(p["s1"][1] > p["sun"][1]);
    }
}
