//! Places a circuit's parts so power reads left to right.
//!
//! Each part goes in a column past everything that feeds it, as close to what
//! it feeds as that allows. Wires crossing several columns pass through a point
//! in each, so the order of parts in every column can be chosen to cut down
//! crossings. Parts are then lined up so chains, such as power along a row of
//! branches, read as straight lines, and moved to shorten the wires left.
//!
//! Wires that close a loop are left out when choosing columns. Where it can, a
//! loop is broken at a control input, such as a memory cell's reset, on the wire
//! that comes back from furthest along.

mod room;

use std::cmp::Ordering;
use std::collections::BTreeMap;

use serde::Deserialize;

use crate::catalog::Catalog;
use crate::circuit::Circuit;

pub use room::make_room;

/// Space left between parts that already have a place and new parts laid out
/// below them.
const NEW_PARTS_GAP: i32 = 240;

/// Editor pixels between columns, between parts in a column, between wires
/// passing through a column, and between separate circuits.
const COLUMN_GAP: i32 = 96;
const ROW_GAP: i32 = 40;
const WIRE_GAP: i32 = 16;
const CIRCUIT_GAP: i32 = 80;
/// The size assumed for a part the caller gives no size for: the editor's
/// default node, whose height grows with its rows of ports.
const NODE_WIDTH: i32 = 172;
const NODE_BASE: i32 = 110;
const NODE_PORT: i32 = 118;
/// Ports are drawn in rows of this height.
const PORT_ROW: i32 = 24;

/// At most how many times columns are reordered, and parts moved to shorten
/// their wires.
const ORDER_PASSES: usize = 24;
const REFINE_PASSES: usize = 20;

/// How much harder a wire pulls its ends level when it carries on a line, and
/// when it is passing through columns, which keeps long wires straight.
const MAIN_WEIGHT: f64 = 4.0;
const THROUGH_WEIGHT: f64 = 8.0;

/// A part as drawn in the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Size {
    pub width: i32,
    pub height: i32,
    /// How far down the first port is. The others are in rows below it.
    pub port: i32,
}

/// Editor positions for every part, keyed by part id, assuming the editor's
/// default node size.
pub fn layout(circuit: &Circuit, catalog: &Catalog) -> BTreeMap<String, [i32; 2]> {
    layout_sized(circuit, catalog, &BTreeMap::new())
}

/// Like [`layout`], with the size of each part as drawn. Columns
/// are as wide as their widest part, and parts are spaced by their height.
/// Separate circuits are laid out one below another.
pub fn layout_sized(
    circuit: &Circuit,
    catalog: &Catalog,
    sizes: &BTreeMap<String, Size>,
) -> BTreeMap<String, [i32; 2]> {
    layout_separately(circuit, catalog, sizes, Ports::Rows)
        .into_iter()
        .flatten()
        .collect()
}

/// Where wires meet the side of a part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ports {
    /// In a row for each port, as the editor draws them.
    Rows,
    /// All in the same place.
    Middle,
}

/// Like [`layout_sized`], but keeps the parts of separate circuits apart.
pub(crate) fn layout_separately(
    circuit: &Circuit,
    catalog: &Catalog,
    sizes: &BTreeMap<String, Size>,
    ports: Ports,
) -> Vec<Vec<(String, [i32; 2])>> {
    let mut circuits = Vec::new();
    let mut top = 0;
    for graph in Graph::new(circuit, catalog, sizes, ports).split() {
        let placed = graph.place();
        let mut bottom = 0;
        let mut positions = Vec::new();
        for (part, [x, y]) in graph.parts.iter().zip(placed) {
            bottom = bottom.max(y + part.size.height);
            positions.push((part.id.clone(), [x, y + top]));
        }
        top += bottom + CIRCUIT_GAP;
        circuits.push(positions);
    }
    circuits
}

/// Gives every part in `circuit` a position. With `all`, or when nothing has a
/// position yet, every part is laid out. Otherwise parts keep their positions
/// and the rest are laid out below them.
pub fn arrange(
    circuit: &Circuit,
    catalog: &Catalog,
    positions: &mut BTreeMap<String, [i32; 2]>,
    sizes: &BTreeMap<String, Size>,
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

struct Part {
    id: String,
    size: Size,
    ports: Ports,
}

impl Part {
    /// How far below the part's top edge the port in `row` sits.
    fn port(&self, row: usize) -> f64 {
        let row_height = match self.ports {
            Ports::Rows => f64::from(PORT_ROW),
            // Slightly apart, so wires leaving a part still have an order.
            Ports::Middle => 0.1,
        };
        f64::from(self.size.port) + row as f64 * row_height
    }
}

#[derive(Clone, Copy)]
struct Wire {
    from: usize,
    output: usize,
    to: usize,
    input: usize,
    /// Whether the wire ends at an input that only carries a control signal.
    control: bool,
}

struct Graph {
    parts: Vec<Part>,
    wires: Vec<Wire>,
}

impl Graph {
    fn new(
        circuit: &Circuit,
        catalog: &Catalog,
        sizes: &BTreeMap<String, Size>,
        ports: Ports,
    ) -> Graph {
        let mut parts = Vec::new();
        let mut index = BTreeMap::new();
        for (id, part) in circuit.parts() {
            let spec = catalog.get(&part.kind);
            let rows = spec.map_or(0, |spec| spec.inputs.len().max(spec.outputs.len()));
            let height = NODE_BASE + i32::try_from(rows).unwrap_or(0) * PORT_ROW;
            index.insert(id, parts.len());
            parts.push(Part {
                id: id.to_owned(),
                size: sizes.get(id).copied().unwrap_or(Size {
                    width: NODE_WIDTH,
                    height,
                    port: NODE_PORT,
                }),
                ports,
            });
        }
        let mut wires = Vec::new();
        for wire in circuit.wires() {
            let (Some(&from), Some(&to)) = (
                index.get(wire.from.part.as_str()),
                index.get(wire.to.part.as_str()),
            ) else {
                continue;
            };
            let (Some(from_spec), Some(to_spec)) = (
                circuit
                    .part(&wire.from.part)
                    .and_then(|p| catalog.get(&p.kind)),
                circuit
                    .part(&wire.to.part)
                    .and_then(|p| catalog.get(&p.kind)),
            ) else {
                continue;
            };
            let (Some(output), Some(input)) = (
                from_spec.outputs.iter().position(|p| *p == wire.from.port),
                to_spec.inputs.iter().position(|p| *p == wire.to.port),
            ) else {
                continue;
            };
            wires.push(Wire {
                from,
                output,
                to,
                input,
                control: to_spec.controls.contains(&wire.to.port),
            });
        }
        Graph { parts, wires }
    }

    /// The separate circuits within this one, in the order of their first part.
    fn split(self) -> Vec<Graph> {
        let mut root: Vec<usize> = (0..self.parts.len()).collect();
        fn find(root: &mut [usize], mut part: usize) -> usize {
            while root[part] != part {
                root[part] = root[root[part]];
                part = root[part];
            }
            part
        }
        for wire in &self.wires {
            let (a, b) = (find(&mut root, wire.from), find(&mut root, wire.to));
            root[a.max(b)] = a.min(b);
        }
        let mut graphs: Vec<Graph> = Vec::new();
        let mut which = BTreeMap::new();
        let mut local = vec![0; self.parts.len()];
        for (i, part) in self.parts.into_iter().enumerate() {
            let group = *which.entry(find(&mut root, i)).or_insert_with(|| {
                graphs.push(Graph {
                    parts: Vec::new(),
                    wires: Vec::new(),
                });
                graphs.len() - 1
            });
            local[i] = graphs[group].parts.len();
            graphs[group].parts.push(part);
        }
        for wire in self.wires {
            let group = which[&find(&mut root, wire.from)];
            graphs[group].wires.push(Wire {
                from: local[wire.from],
                to: local[wire.to],
                ..wire
            });
        }
        graphs
    }

    fn place(&self) -> Vec<[i32; 2]> {
        let kept = self.loop_free();
        let columns = self.columns(&kept);
        let mut layers = Layers::new(self, &kept, &columns);
        layers.order();
        layers.align();
        layers.positions(self)
    }

    /// Which wires to keep so that no kept wires form a loop. Wires into power
    /// inputs are walked first, depth first from parts nothing powers; control
    /// wires are added after, unless they would close a loop.
    fn loop_free(&self) -> Vec<bool> {
        #[derive(Clone, Copy, PartialEq)]
        enum Mark {
            New,
            Open,
            Done,
        }
        let n = self.parts.len();
        let mut outputs = vec![Vec::new(); n];
        let mut fed = vec![false; n];
        for (i, wire) in self.wires.iter().enumerate() {
            if !wire.control {
                outputs[wire.from].push(i);
                fed[wire.to] = true;
            }
        }
        for wires in &mut outputs {
            wires.sort_by_key(|&i| self.wires[i].output);
        }

        let mut kept = vec![false; self.wires.len()];
        let mut marks = vec![Mark::New; n];
        let starts = (0..n).filter(|&i| !fed[i]).chain(0..n);
        for start in starts {
            if marks[start] != Mark::New {
                continue;
            }
            marks[start] = Mark::Open;
            let mut stack = vec![(start, 0)];
            while let Some((part, next)) = stack.last_mut() {
                let part = *part;
                let Some(&wire) = outputs[part].get(*next) else {
                    marks[part] = Mark::Done;
                    stack.pop();
                    continue;
                };
                *next += 1;
                let to = self.wires[wire].to;
                match marks[to] {
                    Mark::Open => {}
                    Mark::New => {
                        kept[wire] = true;
                        marks[to] = Mark::Open;
                        stack.push((to, 0));
                    }
                    Mark::Done => kept[wire] = true,
                }
            }
        }

        let mut targets = vec![Vec::new(); n];
        for (i, wire) in self.wires.iter().enumerate() {
            if kept[i] {
                targets[wire.from].push(wire.to);
            }
        }
        // Control wires from parts nearest the start go in first, so a loop
        // is closed by the wire coming back from furthest along it.
        let depth = depths(&targets);
        let mut controls: Vec<usize> = (0..self.wires.len())
            .filter(|&i| self.wires[i].control)
            .collect();
        controls.sort_by_key(|&i| depth[self.wires[i].from]);
        for i in controls {
            let wire = self.wires[i];
            if !reaches(&targets, wire.to, wire.from) {
                kept[i] = true;
                targets[wire.from].push(wire.to);
            }
        }
        kept
    }

    /// Each part's column. Parts start one past the furthest part feeding them,
    /// then move towards whichever side they have more wires on, which keeps
    /// wires short. Columns left empty are dropped.
    fn columns(&self, kept: &[bool]) -> Vec<usize> {
        let n = self.parts.len();
        let mut inputs = vec![Vec::new(); n];
        let mut outputs = vec![Vec::new(); n];
        for (wire, _) in self.wires.iter().zip(kept).filter(|(_, k)| **k) {
            inputs[wire.to].push(wire.from);
            outputs[wire.from].push(wire.to);
        }
        let mut waiting: Vec<usize> = inputs.iter().map(Vec::len).collect();
        let mut ready: Vec<usize> = (0..n).filter(|&i| waiting[i] == 0).collect();
        let mut order = Vec::new();
        let mut columns = vec![0; n];
        while let Some(part) = ready.pop() {
            order.push(part);
            for &to in &outputs[part] {
                columns[to] = columns[to].max(columns[part] + 1);
                waiting[to] -= 1;
                if waiting[to] == 0 {
                    ready.push(to);
                }
            }
        }
        loop {
            let mut moved = false;
            for &part in order.iter().rev() {
                let column = match inputs[part].len().cmp(&outputs[part].len()) {
                    Ordering::Less => outputs[part].iter().map(|&p| columns[p] - 1).min(),
                    Ordering::Greater => inputs[part].iter().map(|&p| columns[p] + 1).max(),
                    Ordering::Equal => None,
                };
                if let Some(column) = column.filter(|&c| c != columns[part]) {
                    columns[part] = column;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
        let mut used = columns.clone();
        used.sort_unstable();
        used.dedup();
        columns
            .iter()
            .map(|c| used.binary_search(c).unwrap_or(0))
            .collect()
    }
}

/// How many parts lie on the longest path to each part along `targets`, which
/// must not loop.
fn depths(targets: &[Vec<usize>]) -> Vec<usize> {
    let mut waiting = vec![0; targets.len()];
    for &to in targets.iter().flatten() {
        waiting[to] += 1;
    }
    let mut ready: Vec<usize> = (0..targets.len()).filter(|&i| waiting[i] == 0).collect();
    let mut depth = vec![0; targets.len()];
    while let Some(part) = ready.pop() {
        for &to in &targets[part] {
            depth[to] = depth[to].max(depth[part] + 1);
            waiting[to] -= 1;
            if waiting[to] == 0 {
                ready.push(to);
            }
        }
    }
    depth
}

/// Whether `to` can be reached from `from` along `targets`.
fn reaches(targets: &[Vec<usize>], from: usize, to: usize) -> bool {
    let mut seen = vec![false; targets.len()];
    let mut stack = vec![from];
    while let Some(part) = stack.pop() {
        if part == to {
            return true;
        }
        if !std::mem::replace(&mut seen[part], true) {
            stack.extend(&targets[part]);
        }
    }
    false
}

/// A point in a column: a part, or a wire passing through.
struct Node {
    part: Option<usize>,
    column: usize,
    height: f64,
}

/// A wire, or the piece of one between two neighbouring columns, with how far
/// below the top of each end it attaches and how hard it pulls them level.
#[derive(Clone, Copy)]
struct Link {
    from: usize,
    from_y: f64,
    to: usize,
    to_y: f64,
    weight: f64,
}

struct Layers {
    nodes: Vec<Node>,
    columns: Vec<Vec<usize>>,
    /// Pieces of kept wires, each from one column to the next.
    links: Vec<Link>,
    /// Pieces leaving each column, by index into `links`.
    leaving: Vec<Vec<usize>>,
    rank: Vec<usize>,
    y: Vec<f64>,
}

impl Layers {
    fn new(graph: &Graph, kept: &[bool], columns: &[usize]) -> Layers {
        let mut nodes: Vec<Node> = graph
            .parts
            .iter()
            .zip(columns)
            .enumerate()
            .map(|(i, (part, &column))| Node {
                part: Some(i),
                column,
                height: f64::from(part.size.height),
            })
            .collect();
        let mut links = Vec::new();
        for (wire, _) in graph.wires.iter().zip(kept).filter(|(_, kept)| **kept) {
            let from_y = graph.parts[wire.from].port(wire.output);
            let to_y = graph.parts[wire.to].port(wire.input);
            // A wire from a part's first output to another's first input
            // carries on its line, like power along a chain of branches.
            let main = if wire.output == 0 && wire.input == 0 {
                MAIN_WEIGHT
            } else {
                1.0
            };
            let mut chain = vec![(wire.from, from_y)];
            for column in columns[wire.from] + 1..columns[wire.to] {
                chain.push((nodes.len(), 0.0));
                nodes.push(Node {
                    part: None,
                    column,
                    height: 0.0,
                });
            }
            chain.push((wire.to, to_y));
            for pair in chain.windows(2) {
                let [(from, from_y), (to, to_y)] = [pair[0], pair[1]];
                let points = [from, to]
                    .iter()
                    .filter(|&&n| nodes[n].part.is_none())
                    .count();
                let weight = match points {
                    0 => main,
                    1 => main.max(2.0),
                    _ => THROUGH_WEIGHT,
                };
                links.push(Link {
                    from,
                    from_y,
                    to,
                    to_y,
                    weight,
                });
            }
        }
        let count = columns.iter().max().map_or(0, |c| c + 1);
        let mut leaving = vec![Vec::new(); count];
        for (i, link) in links.iter().enumerate() {
            leaving[nodes[link.from].column].push(i);
        }
        Layers {
            leaving,
            columns: vec![Vec::new(); count],
            rank: vec![0; nodes.len()],
            y: vec![0.0; nodes.len()],
            nodes,
            links,
        }
    }

    /// Where along a node, from 0 at its top to 1 at its bottom, `y` is.
    fn share(&self, node: usize, y: f64) -> f64 {
        if self.nodes[node].height > 0.0 {
            y / self.nodes[node].height
        } else {
            0.5
        }
    }

    fn start_key(&self, link: &Link) -> f64 {
        self.rank[link.from] as f64 + self.share(link.from, link.from_y)
    }

    fn end_key(&self, link: &Link) -> f64 {
        self.rank[link.to] as f64 + self.share(link.to, link.to_y)
    }

    fn set_ranks(&mut self) {
        for column in &self.columns {
            for (rank, &node) in column.iter().enumerate() {
                self.rank[node] = rank;
            }
        }
    }

    /// Orders each column. Parts start in the order a walk along their outputs
    /// reaches them, then each column is sorted by the average place of what
    /// it connects to in the column before, or after, keeping the order with
    /// the fewest crossings.
    fn order(&mut self) {
        let mut outputs = vec![Vec::new(); self.nodes.len()];
        for link in &self.links {
            outputs[link.from].push((link.from_y, link.to));
        }
        let mut seen = vec![false; self.nodes.len()];
        let mut starts: Vec<usize> = (0..self.nodes.len()).collect();
        starts.sort_by_key(|&n| (self.nodes[n].column, n));
        for start in starts {
            let mut stack = vec![start];
            while let Some(node) = stack.pop() {
                if std::mem::replace(&mut seen[node], true) {
                    continue;
                }
                self.columns[self.nodes[node].column].push(node);
                let mut next = outputs[node].clone();
                next.sort_by(|a, b| b.0.total_cmp(&a.0));
                stack.extend(next.into_iter().map(|(_, to)| to));
            }
        }
        self.set_ranks();
        self.transpose();

        let mut best = self.columns.clone();
        let mut fewest = self.crossings();
        for pass in 0..ORDER_PASSES {
            if fewest == 0 {
                break;
            }
            let count = self.columns.len();
            if pass % 2 == 0 {
                for column in 1..count {
                    self.sort(column, true);
                }
            } else {
                for column in (0..count.saturating_sub(1)).rev() {
                    self.sort(column, false);
                }
            }
            self.transpose();
            let crossings = self.crossings();
            if crossings < fewest {
                fewest = crossings;
                best = self.columns.clone();
            }
        }
        self.columns = best;
        self.set_ranks();
    }

    /// Sorts a column by where its nodes connect to in the column before it,
    /// or after it.
    fn sort(&mut self, column: usize, before: bool) {
        let mut sums: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
        for link in &self.links {
            let (node, key) = if before {
                (link.to, self.start_key(link))
            } else {
                (link.from, self.end_key(link))
            };
            if self.nodes[node].column == column {
                let sum = sums.entry(node).or_insert((0.0, 0.0));
                sum.0 += key;
                sum.1 += 1.0;
            }
        }
        let mut keyed: Vec<(f64, usize)> = self.columns[column]
            .iter()
            .map(|&node| {
                let key = sums
                    .get(&node)
                    .map_or(self.rank[node] as f64 + 0.5, |&(sum, count)| sum / count);
                (key, node)
            })
            .collect();
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.columns[column] = keyed.into_iter().map(|(_, node)| node).collect();
        for (rank, &node) in self.columns[column].iter().enumerate() {
            self.rank[node] = rank;
        }
    }

    fn crossings(&self) -> usize {
        (0..self.columns.len())
            .map(|c| self.crossings_after(c))
            .sum()
    }

    /// Crossings between wires leaving `column` for the next one.
    fn crossings_after(&self, column: usize) -> usize {
        let pieces: Vec<(f64, f64)> = self.leaving[column]
            .iter()
            .map(|&i| (self.start_key(&self.links[i]), self.end_key(&self.links[i])))
            .collect();
        let mut count = 0;
        for (i, a) in pieces.iter().enumerate() {
            for b in &pieces[i + 1..] {
                if (a.0 - b.0) * (a.1 - b.1) < 0.0 {
                    count += 1;
                }
            }
        }
        count
    }

    /// Crossings on both sides of `column`.
    fn crossings_around(&self, column: usize) -> usize {
        let before = column.checked_sub(1).map_or(0, |c| self.crossings_after(c));
        before + self.crossings_after(column)
    }

    /// Swaps neighbours in each column while that removes crossings.
    fn transpose(&mut self) {
        let mut improved = true;
        while improved {
            improved = false;
            for column in 0..self.columns.len() {
                for i in 1..self.columns[column].len() {
                    let before = self.crossings_around(column);
                    self.swap(column, i);
                    if self.crossings_around(column) < before {
                        improved = true;
                    } else {
                        self.swap(column, i);
                    }
                }
            }
        }
    }

    fn swap(&mut self, column: usize, i: usize) {
        self.columns[column].swap(i - 1, i);
        self.rank[self.columns[column][i - 1]] = i - 1;
        self.rank[self.columns[column][i]] = i;
    }

    /// Gap kept below `node` when `next` sits under it in the same column.
    fn gap(&self, node: usize, next: usize) -> f64 {
        let gap = if self.nodes[node].part.is_some() && self.nodes[next].part.is_some() {
            ROW_GAP
        } else {
            WIRE_GAP
        };
        self.nodes[node].height + f64::from(gap)
    }

    /// Sets each node's height. Two placements line nodes up with their
    /// neighbours, one walking the columns from the left and one from the
    /// right, and every node takes the middle of its two heights. Then wires
    /// are shortened where there is room.
    fn align(&mut self) {
        let (left, right) = (self.align_one(false), self.align_one(true));
        self.y = left
            .iter()
            .zip(&right)
            .map(|(a, b)| (a + b) / 2.0)
            .collect();
        for column in &self.columns {
            for pair in column.windows(2) {
                let least = self.y[pair[0]] + self.gap(pair[0], pair[1]);
                if self.y[pair[1]] < least {
                    self.y[pair[1]] = least;
                }
            }
        }
        self.refine();
    }

    /// Moves each node, within the room its neighbours leave, to the weighted
    /// median of where its wires would run level, which shortens them.
    fn refine(&mut self) {
        let mut pulls = vec![Vec::new(); self.nodes.len()];
        for link in &self.links {
            pulls[link.to].push((link.from, link.from_y - link.to_y, link.weight));
            pulls[link.from].push((link.to, link.to_y - link.from_y, link.weight));
        }
        for pass in 0..REFINE_PASSES {
            let mut moved = false;
            for c in 0..self.columns.len() {
                let column = if pass % 2 == 0 {
                    c
                } else {
                    self.columns.len() - 1 - c
                };
                let nodes = self.columns[column].clone();
                for (i, &node) in nodes.iter().enumerate() {
                    let wanted: Vec<(f64, f64)> = pulls[node]
                        .iter()
                        .map(|&(other, shift, weight)| (self.y[other] + shift, weight))
                        .collect();
                    let Some((low, high)) = median(wanted) else {
                        continue;
                    };
                    let here = self.y[node];
                    let target = here.clamp(low, high);
                    let top = i.checked_sub(1).map_or(f64::NEG_INFINITY, |j| {
                        self.y[nodes[j]] + self.gap(nodes[j], node)
                    });
                    let bottom = nodes
                        .get(i + 1)
                        .map_or(f64::INFINITY, |&next| self.y[next] - self.gap(node, next));
                    let y = target.clamp(top, bottom.max(top));
                    if (y - here).abs() > 0.5 {
                        self.y[node] = y;
                        moved = true;
                    }
                }
            }
            if !moved {
                break;
            }
        }
    }

    /// One placement that lines each node up with a neighbour in the column
    /// before it, walking columns left to right or right to left, then packs
    /// the lines as high as they fit.
    fn align_one(&self, right: bool) -> Vec<f64> {
        let n = self.nodes.len();
        // Neighbours in the column visited before, with the height of the
        // wire's end on the neighbour and on the node, and its weight.
        let mut neighbours = vec![Vec::new(); n];
        let mut strongest = vec![0.0f64; n];
        for link in &self.links {
            let (node, other) = if right {
                (link.from, (link.to, link.to_y, link.from_y, link.weight))
            } else {
                (link.to, (link.from, link.from_y, link.to_y, link.weight))
            };
            neighbours[node].push(other);
            strongest[other.0] = strongest[other.0].max(link.weight);
        }
        let mut root: Vec<usize> = (0..n).collect();
        let mut offset = vec![0.0; n];
        let mut joined = vec![false; n];
        let mut columns: Vec<&Vec<usize>> = self.columns.iter().collect();
        if right {
            columns.reverse();
        }
        for column in &columns {
            // Lines may not cross, so each node joins one below the last joined.
            let mut lowest = None;
            for &node in column.iter() {
                let mut options = neighbours[node].clone();
                options.sort_by_key(|o| self.rank[o.0]);
                // Take the strongest wire, if it is the strongest at the other
                // end too, or else one of the middle wires.
                let best = options.iter().map(|o| o.3).fold(0.0, f64::max);
                let count = options.len();
                let picks = options.iter().enumerate().filter(|(i, o)| {
                    o.3 >= best
                        && o.3 >= strongest[o.0]
                        && (o.3 > 1.0 || *i == (count - 1) / 2 || *i == count / 2)
                });
                for (_, &(other, other_y, own_y, _)) in picks {
                    if !joined[other] && lowest.is_none_or(|l| self.rank[other] > l) {
                        joined[other] = true;
                        lowest = Some(self.rank[other]);
                        root[node] = root[other];
                        offset[node] = offset[other] + other_y - own_y;
                        break;
                    }
                }
            }
        }

        let mut below = vec![Vec::new(); n];
        let mut above = vec![0usize; n];
        for column in &columns {
            for pair in column.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let gap = offset[a] + self.gap(a, b) - offset[b];
                below[root[a]].push((root[b], gap));
                above[root[b]] += 1;
            }
        }
        let mut y = vec![0.0f64; n];
        let mut ready: Vec<usize> = (0..n).filter(|&i| root[i] == i && above[i] == 0).collect();
        while let Some(line) = ready.pop() {
            for &(next, gap) in &below[line] {
                y[next] = y[next].max(y[line] + gap);
                above[next] -= 1;
                if above[next] == 0 {
                    ready.push(next);
                }
            }
        }
        let y: Vec<f64> = (0..n).map(|node| y[root[node]] + offset[node]).collect();
        let top = y.iter().copied().fold(f64::INFINITY, f64::min);
        y.into_iter().map(|y| y - top).collect()
    }

    fn positions(&self, graph: &Graph) -> Vec<[i32; 2]> {
        let mut widths = vec![0; self.columns.len()];
        for node in &self.nodes {
            if let Some(part) = node.part {
                widths[node.column] = widths[node.column].max(graph.parts[part].size.width);
            }
        }
        let mut lefts = Vec::with_capacity(widths.len());
        let mut x = 0;
        for width in widths {
            lefts.push(x);
            x += width + COLUMN_GAP;
        }
        let top = (0..graph.parts.len())
            .map(|part| self.y[part])
            .fold(f64::INFINITY, f64::min);
        (0..graph.parts.len())
            .map(|part| {
                let y = (self.y[part] - top).round();
                [lefts[self.nodes[part].column], y as i32]
            })
            .collect()
    }
}

/// The range of heights, weighted, that half the weight lies on either side
/// of. Anywhere in it is as close as can be to all of them together.
fn median(mut wanted: Vec<(f64, f64)>) -> Option<(f64, f64)> {
    wanted.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = wanted.iter().map(|w| w.1).sum::<f64>() / 2.0;
    let first_past = |mut seen: f64, wanted: &(f64, f64)| {
        seen += wanted.1;
        if seen >= half {
            Err(wanted.0)
        } else {
            Ok(seen)
        }
    };
    let low = wanted.iter().try_fold(0.0, first_past).err()?;
    let high = wanted.iter().rev().try_fold(0.0, first_past).err()?;
    Some((low.min(high), low.max(high)))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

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
        assert_eq!(cell(&p, "lamp1").0, 2);
        assert_eq!(cell(&p, "lamp2").0, 3);
        assert!(cell(&p, "lamp1").1 > trunk);
        assert!(cell(&p, "lamp2").1 > trunk);
    }

    #[test]
    fn a_combiner_sits_past_its_furthest_input_and_feeds_sit_next_to_it() {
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
        assert_eq!(cell(&p, "b").0, 1);
    }

    #[test]
    fn a_loop_is_broken_at_a_control_input() {
        let p = positions(
            r#"
format = 1
rules = "vanilla-2026-12"
wires = [
    "gen.out -> br.in",
    "br.out -> or.b",
    "or.out -> cell.reset",
    "br.branch -> cell.in",
    "cell.out -> or.a",
]

[parts]
gen = { type = "test_generator" }
br = { type = "branch", amount = 1 }
cell = { type = "memory_cell" }
or = { type = "or_switch" }
"#,
        );
        assert!(cell(&p, "cell").0 < cell(&p, "or").0);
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
        let size = |width, height, port| Size {
            width,
            height,
            port,
        };
        let sizes = BTreeMap::from([
            ("sun".to_owned(), size(300, 80, 64)),
            ("br".to_owned(), size(236, 200, 100)),
            ("a".to_owned(), size(236, 90, 50)),
            ("b".to_owned(), size(236, 90, 50)),
        ]);
        let p = layout_sized(&file.circuit, Catalog::vanilla(), &sizes);
        assert_eq!(p["sun"][0], 0);
        assert_eq!(p["br"][0], 300 + COLUMN_GAP);
        assert_eq!(p["b"][0], 300 + 236 + 2 * COLUMN_GAP);
        assert_eq!(p["a"][0], p["b"][0]);
        assert_eq!(p["sun"][1] + 64, p["br"][1] + 100);
        assert!(p["a"][1] >= p["b"][1] + 90 + ROW_GAP);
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
