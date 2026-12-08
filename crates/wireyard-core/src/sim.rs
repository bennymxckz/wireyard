//! The tick-based simulator.
//!
//! The game doesn't solve a circuit all at once: when a part's input changes it
//! recalculates and pushes its outputs to whatever it's wired to, and each part
//! responds at most once every 0.1 s. [`Simulation`] models that as ticks. On
//! each tick, every part whose inputs changed on the previous tick recalculates,
//! so power moves one part further along a chain per tick, as it does in game.
//!
//! Some inputs are dead whatever is wired to them; see [`Cut`].

use std::collections::HashMap;

use crate::catalog::{Behavior, Catalog};
use crate::circuit::{Circuit, CircuitError, Port};

#[derive(Debug, Clone)]
pub struct Simulation {
    parts: Vec<SimPart>,
    index: HashMap<String, usize>,
    /// Parts to recalculate on the next tick, and whether each part is queued.
    queue: Vec<usize>,
    queued: Vec<bool>,
    ticks: u64,
}

#[derive(Debug, Clone)]
struct SimPart {
    logic: Logic,
    input_names: Vec<String>,
    output_names: Vec<String>,
    inputs: Vec<u32>,
    /// Inputs as of the part's last update, to spot power arriving.
    previous: Vec<u32>,
    outputs: Vec<u32>,
    /// Where each output is wired: (part index, input index).
    targets: Vec<Option<(usize, usize)>>,
    /// Inputs the game zeroes, and why.
    cuts: Vec<Option<Cut>>,
    on: bool,
}

#[derive(Debug, Clone, Copy)]
enum Logic {
    Source { output: u32 },
    Splitter,
    Branch { amount: u32 },
    Combiner,
    Consumer { consumption: u32 },
    Switch { start: bool, on: bool },
    Blocker,
    Gate(Gate),
    MemoryCell { set: bool },
}

#[derive(Debug, Clone, Copy)]
enum Gate {
    And,
    Or,
    Xor,
}

/// Why an input stays at 0 whatever is wired to it. The wire still counts as
/// connected, so a splitter feeding it still gives it a share.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cut {
    /// The wire closes a loop of 8 parts or fewer, which short-circuits. When
    /// wires are placed in order, this is the one placed last.
    Loop,
    /// A root combiner input fed from the combiner's own output.
    SelfFeed,
    /// A root combiner input with more than 16 parts upstream, counting the source.
    TooDeep,
}

const LOOP_LIMIT: usize = 8;
const COMBINER_DEPTH: usize = 16;

/// A wire between two parts by index: `from` feeds input `input` of `to`.
#[derive(Debug, Clone, Copy)]
struct Link {
    from: usize,
    to: usize,
    input: usize,
}

/// Returned by [`Simulation::settle`] when the circuit is still changing after
/// the tick limit, e.g. because it oscillates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("circuit still changing after {ticks} ticks")]
pub struct NotSettled {
    pub ticks: u64,
}

impl Simulation {
    pub fn new(circuit: &Circuit, catalog: &Catalog) -> Result<Simulation, Vec<CircuitError>> {
        circuit.validate(catalog)?;

        let mut index = HashMap::new();
        let mut parts = Vec::new();
        for (id, part) in circuit.parts() {
            let spec = catalog.get(&part.kind).expect("validated part type");
            let param = |name: &str| {
                let value = part.params.get(name).copied().or(spec.params[name].default);
                power(value.expect("validated required param"))
            };
            let logic = match spec.behavior {
                Behavior::Source => Logic::Source {
                    output: param("output"),
                },
                Behavior::Splitter => Logic::Splitter,
                Behavior::Branch => Logic::Branch {
                    amount: param("amount"),
                },
                Behavior::Combiner => Logic::Combiner,
                Behavior::Consumer => Logic::Consumer {
                    consumption: spec.consumption,
                },
                Behavior::Switch => {
                    let start = param("on") > 0;
                    Logic::Switch { start, on: start }
                }
                Behavior::Blocker => Logic::Blocker,
                Behavior::And => Logic::Gate(Gate::And),
                Behavior::Or => Logic::Gate(Gate::Or),
                Behavior::Xor => Logic::Gate(Gate::Xor),
                Behavior::MemoryCell => Logic::MemoryCell { set: false },
            };
            index.insert(id.to_owned(), parts.len());
            parts.push(SimPart {
                logic,
                input_names: spec.inputs.clone(),
                output_names: spec.outputs.clone(),
                inputs: vec![0; spec.inputs.len()],
                previous: vec![0; spec.inputs.len()],
                outputs: vec![0; spec.outputs.len()],
                targets: vec![None; spec.outputs.len()],
                cuts: vec![None; spec.inputs.len()],
                on: false,
            });
        }

        let mut sim = Simulation {
            queue: (0..parts.len()).collect(),
            queued: vec![true; parts.len()],
            parts,
            index,
            ticks: 0,
        };
        let mut links = Vec::new();
        for wire in circuit.wires() {
            let (from, output) = sim.locate_output(&wire.from).expect("validated wire");
            let (to, input) = sim.locate_input(&wire.to).expect("validated wire");
            sim.parts[from].targets[output] = Some((to, input));
            links.push(Link { from, to, input });
        }
        sim.cut_short_loops(&links);
        sim.cut_combiner_inputs(&links);
        Ok(sim)
    }

    fn cut_short_loops(&mut self, links: &[Link]) {
        let mut downstream = vec![Vec::new(); self.parts.len()];
        for link in links {
            if reaches(&downstream, link.to, link.from, LOOP_LIMIT - 1) {
                self.parts[link.to].cuts[link.input] = Some(Cut::Loop);
            } else {
                downstream[link.from].push(link.to);
            }
        }
    }

    fn cut_combiner_inputs(&mut self, links: &[Link]) {
        let mut upstream = vec![Vec::new(); self.parts.len()];
        for link in links {
            if self.parts[link.to].cuts[link.input].is_none() {
                upstream[link.to].push(link.from);
            }
        }
        for link in links {
            let part = &mut self.parts[link.to];
            if !matches!(part.logic, Logic::Combiner) || part.cuts[link.input].is_some() {
                continue;
            }
            if reaches(&upstream, link.from, link.to, usize::MAX) {
                part.cuts[link.input] = Some(Cut::SelfFeed);
            } else if !within_depth(&upstream, link.from, COMBINER_DEPTH) {
                part.cuts[link.input] = Some(Cut::TooDeep);
            }
        }
    }

    /// Starts from the state of `previous`, a simulation of an earlier version of
    /// the same circuit, so an edit doesn't reset power everywhere.
    ///
    /// Parts that kept their id and type keep their outputs, and every input
    /// takes the value now wired into it. Every part still recalculates on the
    /// next tick, so changes spread from the edit one part per tick.
    pub fn carry_over(&mut self, previous: &Simulation) {
        for (id, &i) in &self.index {
            let Some(&j) = previous.index.get(id) else {
                continue;
            };
            let (part, old) = (&mut self.parts[i], &previous.parts[j]);
            if part.same_kind(old) {
                part.outputs.clone_from(&old.outputs);
                part.previous.clone_from(&old.previous);
                part.on = old.on;
                part.logic = part.logic.carried_over(old.logic);
            }
        }
        for from in 0..self.parts.len() {
            for output in 0..self.parts[from].outputs.len() {
                if let Some((to, input)) = self.parts[from].targets[output] {
                    if self.parts[to].cuts[input].is_none() {
                        self.parts[to].inputs[input] = self.parts[from].outputs[output];
                    }
                }
            }
        }
        self.ticks = previous.ticks;
    }

    /// Advances the simulation by one tick (0.1 s in game).
    pub fn tick(&mut self) {
        let mut current = std::mem::take(&mut self.queue);
        current.sort_unstable();

        // Writes are applied after every part has updated, so a change travels
        // exactly one wire per tick regardless of the order parts are processed in.
        let mut writes = Vec::new();
        for &i in &current {
            self.queued[i] = false;
            let part = &mut self.parts[i];
            let before = part.outputs.clone();
            part.update();
            for (output, (&old, &new)) in before.iter().zip(&part.outputs).enumerate() {
                if old != new {
                    if let Some((to, input)) = part.targets[output] {
                        writes.push((to, input, new));
                    }
                }
            }
        }
        for (to, input, value) in writes {
            if self.parts[to].cuts[input].is_none() && self.parts[to].inputs[input] != value {
                self.parts[to].inputs[input] = value;
                if !self.queued[to] {
                    self.queued[to] = true;
                    self.queue.push(to);
                }
            }
        }
        self.ticks += 1;
    }

    /// Ticks until nothing changes and returns how many ticks that took.
    pub fn settle(&mut self, max_ticks: u64) -> Result<u64, NotSettled> {
        let start = self.ticks;
        while !self.is_settled() {
            if self.ticks - start >= max_ticks {
                return Err(NotSettled { ticks: max_ticks });
            }
            self.tick();
        }
        Ok(self.ticks - start)
    }

    pub fn is_settled(&self) -> bool {
        self.queue.is_empty()
    }

    /// Ticks run so far.
    pub fn ticks(&self) -> u64 {
        self.ticks
    }

    /// Power on an output port, in rW.
    pub fn output(&self, port: &Port) -> Option<u32> {
        let (part, output) = self.locate_output(port)?;
        Some(self.parts[part].outputs[output])
    }

    /// Power arriving at an input port, in rW.
    pub fn input(&self, port: &Port) -> Option<u32> {
        let (part, input) = self.locate_input(port)?;
        Some(self.parts[part].inputs[input])
    }

    /// Why an input is held at 0, if it is.
    pub fn cut(&self, input: &Port) -> Option<Cut> {
        let (part, input) = self.locate_input(input)?;
        self.parts[part].cuts[input]
    }

    /// Whether a part is working: a consumer with enough power, a source
    /// producing any, a switch or memory cell that is on or set, or a gate
    /// giving an output. `None` for parts where on and off don't apply.
    pub fn is_on(&self, part: &str) -> Option<bool> {
        let part = &self.parts[*self.index.get(part)?];
        match part.logic {
            Logic::Splitter | Logic::Branch { .. } | Logic::Combiner | Logic::Blocker => None,
            _ => Some(part.on),
        }
    }

    fn locate_output(&self, port: &Port) -> Option<(usize, usize)> {
        let part = *self.index.get(&port.part)?;
        let output = self.parts[part]
            .output_names
            .iter()
            .position(|n| *n == port.port)?;
        Some((part, output))
    }

    fn locate_input(&self, port: &Port) -> Option<(usize, usize)> {
        let part = *self.index.get(&port.part)?;
        let input = self.parts[part]
            .input_names
            .iter()
            .position(|n| *n == port.port)?;
        Some((part, input))
    }
}

impl Logic {
    /// The state to keep from `old`, the same part in the previous version of
    /// the circuit. A switch keeps its position unless its starting position was
    /// changed, and a memory cell keeps what it remembers.
    fn carried_over(self, old: Logic) -> Logic {
        match (self, old) {
            (Logic::Switch { start, .. }, Logic::Switch { start: was, on }) if start == was => {
                Logic::Switch { start, on }
            }
            (Logic::MemoryCell { .. }, Logic::MemoryCell { set }) => Logic::MemoryCell { set },
            _ => self,
        }
    }
}

impl SimPart {
    fn same_kind(&self, other: &SimPart) -> bool {
        std::mem::discriminant(&self.logic) == std::mem::discriminant(&other.logic)
            && self.input_names == other.input_names
            && self.output_names == other.output_names
    }

    /// Whether power arrived at input `index` since the last update.
    fn rose(&self, index: usize) -> bool {
        self.previous[index] == 0 && self.inputs[index] > 0
    }

    fn update(&mut self) {
        self.logic = match self.logic {
            Logic::Switch { start, mut on } => {
                if self.rose(1) {
                    on = true;
                }
                if self.rose(2) {
                    on = false;
                }
                Logic::Switch { start, on }
            }
            Logic::MemoryCell { mut set } => {
                if self.rose(1) {
                    set = true;
                }
                if self.rose(2) {
                    set = false;
                }
                if self.rose(3) {
                    set = !set;
                }
                Logic::MemoryCell { set }
            }
            logic => logic,
        };
        self.previous.clone_from(&self.inputs);

        match self.logic {
            Logic::Source { output } => {
                self.outputs.fill(output);
                self.on = output > 0;
            }
            Logic::Splitter => {
                let wired: Vec<usize> = (0..self.outputs.len())
                    .filter(|&o| self.targets[o].is_some())
                    .collect();
                self.outputs.fill(0);
                // At most three outputs, so the count always fits.
                let count = u32::try_from(wired.len()).unwrap_or(u32::MAX);
                let input = self.inputs[0];
                if let (Some(share), Some(remainder)) =
                    (input.checked_div(count), input.checked_rem(count))
                {
                    for (rank, &o) in (0..).zip(&wired) {
                        self.outputs[o] = share + u32::from(rank < remainder);
                    }
                }
            }
            Logic::Branch { amount } => {
                let input = self.inputs[0];
                if self.targets[1].is_some() {
                    self.outputs[0] = input.saturating_sub(amount);
                    self.outputs[1] = input.min(amount);
                } else {
                    self.outputs[0] = input;
                    self.outputs[1] = 0;
                }
            }
            Logic::Combiner => {
                self.outputs[0] = self.inputs[0].saturating_add(self.inputs[1]);
            }
            Logic::Consumer { consumption } => {
                let input = self.inputs[0];
                self.on = input > 0 && input >= consumption;
                if let Some(out) = self.outputs.first_mut() {
                    *out = if self.on { input - consumption } else { 0 };
                }
            }
            Logic::Switch { on, .. } => {
                self.on = on;
                self.outputs[0] = if on { self.inputs[0] } else { 0 };
            }
            Logic::Blocker => {
                self.outputs[0] = if self.inputs[1] > 0 {
                    0
                } else {
                    self.inputs[0]
                };
            }
            Logic::Gate(gate) => {
                let [a, b] = [self.inputs[0], self.inputs[1]];
                let open = match gate {
                    Gate::And => a > 0 && b > 0,
                    Gate::Or => true,
                    Gate::Xor => (a > 0) != (b > 0),
                };
                self.outputs[0] = if open { a.max(b) } else { 0 };
                self.on = self.outputs[0] > 0;
            }
            Logic::MemoryCell { set } => {
                self.on = set;
                let input = self.inputs[0];
                self.outputs[0] = if set { input } else { 0 };
                self.outputs[1] = if set { 0 } else { input };
            }
        }
    }
}

/// Whether `graph` has a path from `start` to `target` of at most `max_hops` edges.
fn reaches(graph: &[Vec<usize>], start: usize, target: usize, max_hops: usize) -> bool {
    let mut seen = vec![false; graph.len()];
    seen[start] = true;
    let mut frontier = vec![start];
    for _ in 0..max_hops {
        let mut next = Vec::new();
        for &node in &frontier {
            for &n in &graph[node] {
                if n == target {
                    return true;
                }
                if !seen[n] {
                    seen[n] = true;
                    next.push(n);
                }
            }
        }
        if next.is_empty() {
            return false;
        }
        frontier = next;
    }
    false
}

/// Whether every path up `upstream` from `start` has at most `limit` parts,
/// counting `start`.
fn within_depth(upstream: &[Vec<usize>], start: usize, limit: usize) -> bool {
    // The most parts still allowed when each node was last checked and passed.
    let mut checked = vec![0; upstream.len()];
    let mut stack = vec![(start, limit)];
    while let Some((node, allowed)) = stack.pop() {
        if allowed == 0 {
            return false;
        }
        if checked[node] >= allowed {
            continue;
        }
        checked[node] = allowed;
        stack.extend(upstream[node].iter().map(|&up| (up, allowed - 1)));
    }
    true
}

/// Converts a validated param to a power value, clamping it into range.
fn power(value: i64) -> u32 {
    u32::try_from(value.max(0)).unwrap_or(u32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a circuit from `id = kind` parts and `a.out -> b.in` wires.
    fn circuit(parts: &[(&str, &str)], wires: &[&str]) -> Circuit {
        let mut circuit = Circuit::new();
        for (id, kind) in parts {
            circuit.add_part(*id, *kind).unwrap();
        }
        for wire in wires {
            let (from, to) = wire.split_once("->").unwrap();
            circuit
                .connect(from.parse().unwrap(), to.parse().unwrap())
                .unwrap();
        }
        circuit
    }

    fn settled(circuit: &Circuit) -> Simulation {
        let mut sim = Simulation::new(circuit, Catalog::vanilla()).unwrap();
        sim.settle(1_000).unwrap();
        sim
    }

    fn out(sim: &Simulation, port: &str) -> u32 {
        sim.output(&port.parse().unwrap()).unwrap()
    }

    #[test]
    fn splitter_gives_remainder_to_first_outputs() {
        let sim = settled(&circuit(
            &[
                ("gen", "test_generator"),
                ("s", "splitter"),
                ("a", "simple_light"),
                ("b", "simple_light"),
                ("c", "simple_light"),
            ],
            &[
                "gen.out1 -> s.in",
                "s.out1 -> a.in",
                "s.out2 -> b.in",
                "s.out3 -> c.in",
            ],
        ));
        assert_eq!(
            [
                out(&sim, "s.out1"),
                out(&sim, "s.out2"),
                out(&sim, "s.out3")
            ],
            [34, 33, 33]
        );
    }

    #[test]
    fn splitter_only_shares_with_wired_outputs() {
        let sim = settled(&circuit(
            &[
                ("gen", "test_generator"),
                ("s", "splitter"),
                ("a", "simple_light"),
                ("c", "simple_light"),
            ],
            &["gen.out1 -> s.in", "s.out1 -> a.in", "s.out3 -> c.in"],
        ));
        assert_eq!(
            [
                out(&sim, "s.out1"),
                out(&sim, "s.out2"),
                out(&sim, "s.out3")
            ],
            [50, 0, 50]
        );
    }

    #[test]
    fn branch_sends_its_amount_to_the_branch_output() {
        let mut c = circuit(
            &[
                ("gen", "test_generator"),
                ("br", "branch"),
                ("a", "simple_light"),
                ("b", "simple_light"),
            ],
            &["gen.out1 -> br.in", "br.branch -> a.in", "br.out -> b.in"],
        );
        c.part_mut("br").unwrap().set_param("amount", 20);
        let sim = settled(&c);
        assert_eq!([out(&sim, "br.out"), out(&sim, "br.branch")], [80, 20]);
    }

    #[test]
    fn branch_without_a_branch_wire_passes_everything() {
        let sim = settled(&circuit(
            &[
                ("gen", "test_generator"),
                ("br", "branch"),
                ("b", "simple_light"),
            ],
            &["gen.out1 -> br.in", "br.out -> b.in"],
        ));
        assert_eq!([out(&sim, "br.out"), out(&sim, "br.branch")], [100, 0]);
    }

    #[test]
    fn branch_gives_everything_to_the_branch_when_input_is_short() {
        let mut c = circuit(
            &[
                ("sun", "solar_panel"),
                ("br", "branch"),
                ("a", "simple_light"),
                ("b", "simple_light"),
            ],
            &["sun.out -> br.in", "br.branch -> a.in", "br.out -> b.in"],
        );
        c.part_mut("br").unwrap().set_param("amount", 30);
        let sim = settled(&c);
        assert_eq!([out(&sim, "br.out"), out(&sim, "br.branch")], [0, 20]);
    }

    #[test]
    fn root_combiner_adds_its_inputs() {
        let sim = settled(&circuit(
            &[
                ("a", "test_generator"),
                ("b", "solar_panel"),
                ("rc", "root_combiner"),
                ("x", "simple_light"),
            ],
            &["a.out1 -> rc.in1", "b.out -> rc.in2", "rc.out -> x.in"],
        ));
        assert_eq!(out(&sim, "rc.out"), 120);
    }

    #[test]
    fn consumers_in_a_chain_are_served_in_order() {
        // 20 rW feeds a chain of ceiling lights at 2 rW each: ten work, the eleventh doesn't.
        let mut c = circuit(&[("sun", "solar_panel")], &[]);
        let mut previous = Port::new("sun", "out");
        for i in 0..11 {
            let id = format!("light{i}");
            c.add_part(id.clone(), "ceiling_light").unwrap();
            c.connect(previous, Port::new(id.clone(), "in")).unwrap();
            previous = Port::new(id, "out");
        }
        let sim = settled(&c);
        assert_eq!(sim.is_on("light9"), Some(true));
        assert_eq!(sim.is_on("light10"), Some(false));
    }

    #[test]
    fn underpowered_consumer_passes_nothing_on() {
        let mut c = circuit(
            &[
                ("wind", "wind_turbine"),
                ("search", "search_light"),
                ("lamp", "simple_light"),
            ],
            &["wind.out -> search.in", "search.out -> lamp.in"],
        );
        c.part_mut("wind").unwrap().set_param("output", 5);
        let sim = settled(&c);
        assert_eq!(sim.is_on("search"), Some(false));
        assert_eq!(sim.input(&"lamp.in".parse().unwrap()), Some(0));
    }

    #[test]
    fn power_moves_one_part_per_tick() {
        let c = circuit(
            &[
                ("sun", "solar_panel"),
                ("a", "simple_light"),
                ("b", "simple_light"),
                ("c", "simple_light"),
            ],
            &["sun.out -> a.in", "a.out -> b.in", "b.out -> c.in"],
        );
        let mut sim = Simulation::new(&c, Catalog::vanilla()).unwrap();
        let lit = |sim: &Simulation| ["a", "b", "c"].map(|id| sim.is_on(id) == Some(true));

        sim.tick();
        assert_eq!(lit(&sim), [false, false, false]);
        sim.tick();
        assert_eq!(lit(&sim), [true, false, false]);
        sim.tick();
        assert_eq!(lit(&sim), [true, true, false]);
        assert_eq!(sim.settle(10), Ok(1));
        assert_eq!(lit(&sim), [true, true, true]);
    }

    #[test]
    fn settle_gives_up_after_the_limit() {
        let c = circuit(
            &[
                ("sun", "solar_panel"),
                ("a", "simple_light"),
                ("b", "simple_light"),
            ],
            &["sun.out -> a.in", "a.out -> b.in"],
        );
        let mut sim = Simulation::new(&c, Catalog::vanilla()).unwrap();
        assert_eq!(sim.settle(1), Err(NotSettled { ticks: 1 }));
    }

    #[test]
    fn short_loop_cuts_the_wire_that_closes_it() {
        let sim = settled(&circuit(
            &[
                ("gen", "test_generator"),
                ("rc", "root_combiner"),
                ("a", "simple_light"),
                ("b", "simple_light"),
            ],
            &[
                "gen.out1 -> rc.in1",
                "rc.out -> a.in",
                "a.out -> b.in",
                "b.out -> rc.in2",
            ],
        ));
        assert_eq!(sim.cut(&"rc.in2".parse().unwrap()), Some(Cut::Loop));
        assert_eq!(sim.cut(&"a.in".parse().unwrap()), None);
        assert_eq!(out(&sim, "rc.out"), 100);
    }

    /// A test generator feeding `rc.in1` through `n` branches.
    fn branch_chain(n: usize) -> Circuit {
        let mut c = circuit(&[("gen", "test_generator"), ("rc", "root_combiner")], &[]);
        let mut previous = Port::new("gen", "out1");
        for i in 0..n {
            let id = format!("br{i}");
            c.add_part(id.clone(), "branch").unwrap();
            c.connect(previous, Port::new(id.clone(), "in")).unwrap();
            previous = Port::new(id, "out");
        }
        c.connect(previous, Port::new("rc", "in1")).unwrap();
        c
    }

    #[test]
    fn combiner_fed_by_its_own_output_through_a_long_loop() {
        let mut c = branch_chain(0);
        let mut previous = Port::new("rc", "out");
        for i in 0..9 {
            let id = format!("br{i}");
            c.add_part(id.clone(), "branch").unwrap();
            c.connect(previous, Port::new(id.clone(), "in")).unwrap();
            previous = Port::new(id, "out");
        }
        c.connect(previous, Port::new("rc", "in2")).unwrap();
        let sim = settled(&c);
        assert_eq!(sim.cut(&"rc.in2".parse().unwrap()), Some(Cut::SelfFeed));
        assert_eq!(out(&sim, "rc.out"), 100);
    }

    #[test]
    fn combiner_accepts_sixteen_parts_upstream() {
        let sim = settled(&branch_chain(15));
        assert_eq!(sim.cut(&"rc.in1".parse().unwrap()), None);
        assert_eq!(out(&sim, "rc.out"), 100);
    }

    #[test]
    fn combiner_cuts_an_input_with_seventeen_parts_upstream() {
        let sim = settled(&branch_chain(16));
        assert_eq!(sim.cut(&"rc.in1".parse().unwrap()), Some(Cut::TooDeep));
        assert_eq!(out(&sim, "rc.out"), 0);
    }

    #[test]
    fn carry_over_keeps_power_on_unchanged_parts() {
        let mut c = circuit(
            &[("sun", "solar_panel"), ("a", "simple_light")],
            &["sun.out -> a.in"],
        );
        let before = settled(&c);

        c.add_part("b", "simple_light").unwrap();
        let mut after = Simulation::new(&c, Catalog::vanilla()).unwrap();
        after.carry_over(&before);
        assert_eq!(after.ticks(), before.ticks());
        assert_eq!(out(&after, "a.out"), 19);
        assert_eq!(after.is_on("a"), Some(true));

        after.tick();
        assert_eq!(out(&after, "a.out"), 19, "unchanged parts don't drop out");
    }

    #[test]
    fn carry_over_follows_the_new_wiring() {
        let mut c = circuit(
            &[
                ("sun", "solar_panel"),
                ("a", "simple_light"),
                ("b", "simple_light"),
            ],
            &["sun.out -> a.in"],
        );
        let before = settled(&c);

        c.disconnect(&"sun.out".parse().unwrap());
        c.connect("sun.out".parse().unwrap(), "b.in".parse().unwrap())
            .unwrap();
        let mut after = Simulation::new(&c, Catalog::vanilla()).unwrap();
        after.carry_over(&before);
        assert_eq!(after.input(&"a.in".parse().unwrap()), Some(0));
        assert_eq!(after.input(&"b.in".parse().unwrap()), Some(20));

        after.settle(10).unwrap();
        assert_eq!(after.is_on("a"), Some(false));
        assert_eq!(after.is_on("b"), Some(true));
    }

    #[test]
    fn invalid_circuits_are_rejected() {
        let c = circuit(&[("wind", "wind_turbine")], &[]);
        assert!(Simulation::new(&c, Catalog::vanilla()).is_err());
    }

    /// Settles `c` starting from the state of `before`, as the editor does after an edit.
    fn resettled(c: &Circuit, before: &Simulation) -> Simulation {
        let mut sim = Simulation::new(c, Catalog::vanilla()).unwrap();
        sim.carry_over(before);
        sim.settle(1_000).unwrap();
        sim
    }

    fn generator(c: &mut Circuit, id: &str, output: i64) {
        c.add_part(id, "test_generator")
            .unwrap()
            .set_param("output", output);
    }

    #[test]
    fn switch_passes_power_only_when_on() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("sw", "switch")],
            &["gen.out1 -> sw.in"],
        );
        assert_eq!(out(&settled(&c), "sw.out"), 0);
        c.part_mut("sw").unwrap().set_param("on", 1);
        let sim = settled(&c);
        assert_eq!(out(&sim, "sw.out"), 100);
        assert_eq!(sim.is_on("sw"), Some(true));
    }

    #[test]
    fn switch_flips_when_its_control_inputs_get_power() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("sw", "switch")],
            &["gen.out1 -> sw.in", "gen.out2 -> sw.on"],
        );
        let on = settled(&c);
        assert_eq!(out(&on, "sw.out"), 100);

        // The switch stays on after the signal goes, until `off` gets power.
        c.disconnect(&"gen.out2".parse().unwrap());
        let still_on = resettled(&c, &on);
        assert_eq!(out(&still_on, "sw.out"), 100);

        c.connect("gen.out3".parse().unwrap(), "sw.off".parse().unwrap())
            .unwrap();
        assert_eq!(out(&resettled(&c, &still_on), "sw.out"), 0);
    }

    #[test]
    fn changing_the_starting_position_moves_the_switch() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("sw", "switch")],
            &["gen.out1 -> sw.in"],
        );
        let off = settled(&c);
        c.part_mut("sw").unwrap().set_param("on", 1);
        assert_eq!(out(&resettled(&c, &off), "sw.out"), 100);
    }

    #[test]
    fn blocker_stops_power_while_blocked() {
        let mut c = circuit(&[("blk", "blocker")], &[]);
        generator(&mut c, "gen", 30);
        c.connect("gen.out1".parse().unwrap(), "blk.in".parse().unwrap())
            .unwrap();
        let open = settled(&c);
        assert_eq!(out(&open, "blk.out"), 30);
        c.connect("gen.out2".parse().unwrap(), "blk.block".parse().unwrap())
            .unwrap();
        assert_eq!(out(&resettled(&c, &open), "blk.out"), 0);
    }

    #[test]
    fn gates_output_the_larger_input() {
        // (kind, a, b, expected output)
        let cases = [
            ("and_switch", 10, 25, 25),
            ("and_switch", 10, 0, 0),
            ("or_switch", 10, 25, 25),
            ("or_switch", 0, 7, 7),
            ("or_switch", 0, 0, 0),
            ("xor_switch", 10, 0, 10),
            ("xor_switch", 0, 7, 7),
            ("xor_switch", 10, 25, 0),
        ];
        for (kind, a, b, expected) in cases {
            let mut c = circuit(&[("gate", kind)], &[]);
            generator(&mut c, "a", a);
            generator(&mut c, "b", b);
            c.connect("a.out1".parse().unwrap(), "gate.a".parse().unwrap())
                .unwrap();
            c.connect("b.out1".parse().unwrap(), "gate.b".parse().unwrap())
                .unwrap();
            assert_eq!(
                out(&settled(&c), "gate.out"),
                expected,
                "{kind} with {a} and {b}"
            );
        }
    }

    #[test]
    fn memory_cell_remembers_set_and_reset() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("mem", "memory_cell")],
            &["gen.out1 -> mem.in"],
        );
        let reset = settled(&c);
        assert_eq!([out(&reset, "mem.out"), out(&reset, "mem.inv")], [0, 100]);

        c.connect("gen.out2".parse().unwrap(), "mem.set".parse().unwrap())
            .unwrap();
        let set = resettled(&c, &reset);
        assert_eq!([out(&set, "mem.out"), out(&set, "mem.inv")], [100, 0]);

        c.disconnect(&"gen.out2".parse().unwrap());
        let kept = resettled(&c, &set);
        assert_eq!(
            out(&kept, "mem.out"),
            100,
            "it remembers after the signal goes"
        );

        c.connect("gen.out3".parse().unwrap(), "mem.toggle".parse().unwrap())
            .unwrap();
        let toggled = resettled(&c, &kept);
        assert_eq!(
            [out(&toggled, "mem.out"), out(&toggled, "mem.inv")],
            [0, 100]
        );
    }
}
