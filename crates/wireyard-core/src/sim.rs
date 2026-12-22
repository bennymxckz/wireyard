//! The tick-based simulator.
//!
//! The game doesn't solve a circuit all at once: when a part's input changes it
//! recalculates and pushes its outputs to whatever it's wired to, which do the
//! same in turn. A change crosses a whole chain within one server frame, but
//! each part updates at most once every 0.1 s: a part that updated less than
//! 0.1 s ago holds a new change until its 0.1 s is up.
//!
//! [`Simulation`] models that in ticks of 0.1 s. On each tick, a change spreads
//! straight through every part that hasn't updated yet that tick. A part that
//! already has takes the change on the next tick. Each part updates at most
//! once per tick, so loops can't spin forever within one.
//!
//! Some inputs are dead whatever is wired to them; see [`Cut`].

mod warnings;

use std::collections::HashMap;
use std::fmt;

use crate::catalog::{Behavior, Catalog};
use crate::check::{Check, State};
use crate::circuit::{Circuit, CircuitError, Port};

pub use warnings::{Problem, Warning};

#[derive(Debug, Clone)]
pub struct Simulation {
    parts: Vec<SimPart>,
    index: HashMap<String, usize>,
    /// Parts to recalculate on the next tick, and whether each part is queued.
    queue: Vec<usize>,
    queued: Vec<bool>,
    /// The tick each part last updated on, to hold it to one update per tick.
    updated: Vec<u64>,
    batteries: Vec<usize>,
    generators: Vec<usize>,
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
    /// Inputs that only carry a control signal.
    controls: Vec<bool>,
    /// Inputs the game zeroes, and why.
    cuts: Vec<Option<Cut>>,
    on: bool,
}

#[derive(Debug, Clone, Copy)]
enum Logic {
    Source {
        output: u32,
    },
    Splitter,
    Branch {
        amount: u32,
    },
    Combiner,
    Consumer {
        consumption: u32,
        /// What it drains from a battery, which for parts like the conveyor is
        /// nothing until they work.
        usage: u32,
        /// Whether `out` passes on what is left.
        passes: bool,
    },
    Appliance {
        consumption: u32,
        start: bool,
        on: bool,
    },
    Conveyor(Conveyor),
    AnimatedSign {
        consumption: u32,
        /// The value of the input that changed last.
        energy: u32,
    },
    Switch {
        start: bool,
        on: bool,
    },
    Blocker,
    Gate(Gate),
    MemoryCell {
        set: bool,
    },
    Button(Button),
    Door {
        consumption: u32,
        open: bool,
    },
    Battery(Battery),
    Turret(Turret),
    Rand {
        on: bool,
        rng: u64,
    },
    Seismic(Seismic),
    Timer {
        length: u32,
        left: Option<u32>,
    },
    Counter {
        count: u32,
        target: u32,
        passthrough: bool,
    },
    Detector {
        consumption: u32,
        cap: Option<u32>,
        detecting: bool,
    },
    PressurePad {
        pressed: bool,
        burst: u32,
    },
    StorageMonitor {
        consumption: u32,
        left: u32,
    },
    Clock {
        consumption: u32,
        left: u32,
    },
    Target(Target),
    Generator(Generator),
    Toggled {
        on: bool,
    },
    FluidSwitch {
        start: bool,
        on: bool,
    },
    Biofuel {
        consumption: u32,
        food: u32,
    },
    Tunnel {
        consumption: u32,
    },
    Broadcaster {
        consumption: u32,
        frequency: u32,
        broadcasting: bool,
    },
    Receiver {
        frequency: u32,
        consumption: u32,
        signal: bool,
    },
}

#[derive(Debug, Clone, Copy)]
struct Conveyor {
    consumption: u32,
    start: bool,
    on: bool,
    /// Whether it finds items to move.
    moving: bool,
    /// Ticks until it first checks what it can move.
    wait: u32,
}

/// Fuel use is counted in tenths of a second of running.
#[derive(Debug, Clone, Copy)]
struct Generator {
    output: u32,
    start: (bool, u32),
    running: bool,
    fuel: u32,
    burned: u32,
    /// Ticks until it next burns fuel.
    next: u32,
}

/// Times are in ticks.
#[derive(Debug, Clone, Copy)]
struct Target {
    up: bool,
    knocked: bool,
    /// Knocked down by a press, to take effect on the next update.
    hit: bool,
    /// Ticks since it last went up or down, counted up to `TARGET_SETTLE`.
    since: u32,
    /// Ticks until it tries to stand back up after being knocked down.
    reset_in: Option<u32>,
}

#[derive(Debug, Clone, Copy)]
struct Turret {
    consumption: u32,
    sam: bool,
    target: bool,
    ammo: u32,
    /// Ticks left of the startup, while starting up.
    boot: Option<u32>,
    online: bool,
}

#[derive(Debug, Clone, Copy)]
struct Seismic {
    consumption: u32,
    level: u32,
    vibration: u32,
    /// Ticks left before the vibration wears off.
    hold: u32,
}

/// Times are in ticks.
#[derive(Debug, Clone, Copy)]
struct Button {
    /// How long a press sends a signal for.
    pulse: u32,
    /// What's left of the current pulse.
    left: u32,
    /// How much longer the button stays pressed and ignores presses.
    held: u32,
}

/// Charge is kept in thousandths of a rW·s so it stays an integer.
#[derive(Debug, Clone, Copy)]
struct Battery {
    output: u32,
    capacity: u64,
    start: u64,
    charge: u64,
    /// Ticks left before an emptied battery tries again.
    cooldown: u32,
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
    /// A root combiner input with more than 15 parts upstream, counting the source.
    TooDeep,
}

impl fmt::Display for Cut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Cut::Loop => "the wire closes a loop of 8 parts or fewer, which short-circuits",
            Cut::SelfFeed => "a root combiner input fed from the combiner's own output",
            Cut::TooDeep => "a root combiner input with more than 15 parts upstream",
        })
    }
}

const TICKS_PER_SECOND: u64 = 10;
/// Thousandths of a rW·s in a rW·min.
const MILLI_PER_RW_MIN: u64 = 60_000;
/// A battery below 5 rW·s counts as empty.
const BATTERY_EMPTY: u64 = 5_000;
/// An emptied battery gives nothing for 2 s before trying again.
const BATTERY_COOLDOWN: u32 = 20;
/// Charging keeps 80% of what comes in, and takes at most 4× the battery's output.
const CHARGE_KEPT_PER_MILLE: u64 = 800;
const CHARGE_RATE_FACTOR: u32 = 4;

const MS_PER_TICK: u32 = 100;
/// The least a button sends while pulsing, even with nothing wired to `in`.
const BUTTON_SIGNAL: u32 = 2;
/// Ticks a button stays pressed after a press, ignoring further presses.
const BUTTON_HELD: u32 = 10;

/// Ticks from a turret getting power to coming online.
const TURRET_BOOT: u32 = 20;
/// An auto turret reports low ammo at this many rounds or fewer, a SAM site
/// below this many.
const TURRET_LOW_AMMO: u32 = 50;
const SAM_LOW_AMMO: u32 = 5;
/// Ticks a seismic sensor holds a vibration after the last one.
const SEISMIC_HOLD: u32 = 30;

/// Ticks a pressure pad sends at least `PAD_SIGNAL` for after being stepped on.
const PAD_BURST: u32 = 5;
const PAD_SIGNAL: u32 = 1;
/// Ticks a storage monitor gives power for after its container changes.
const MONITOR_PULSE: u32 = 5;
/// A fuel generator burns a unit of fuel per this many tenths of a second, and
/// burns fuel every `GENERATOR_FUEL_TICK` ticks while running.
const GENERATOR_FUEL: u32 = 144;
const GENERATOR_FUEL_TICK: u32 = 30;

/// Ticks a digital clock rings for.
const CLOCK_RING: u32 = 50;

/// Ticks between a conveyor's checks for items to move.
const CONVEYOR_CYCLE: u32 = 50;

/// What `food` a biofuel generator holds, if any.
const FOOD_UNSTIRRED: u32 = 1;
const FOOD_STIRRED: u32 = 2;
/// A reactive target can only go up or down again once more than this many
/// ticks have passed since it last did, or more than `TARGET_QUICK_TOGGLE`
/// (0.25 s) while `reset` has power.
const TARGET_SETTLE: u32 = 10;
const TARGET_QUICK_TOGGLE: u32 = 2;
/// Ticks a knocked-down target waits before standing up, or
/// `TARGET_QUICK_TOGGLE` while `reset` has power.
const TARGET_RESET: u32 = 60;
/// Ticks a knocked-down target gives `TARGET_SIGNAL` for without power.
const TARGET_BURST: u32 = 5;
const TARGET_SIGNAL: u32 = 1;

/// The highest a counter counts to.
const COUNTER_MAX: u32 = 999;

/// Marks a part that hasn't updated yet.
const NEVER: u64 = u64::MAX;

const LOOP_LIMIT: usize = 8;
const COMBINER_DEPTH: usize = 15;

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
                    usage: if spec.params.contains_key("running") && param("running") == 0 {
                        0
                    } else {
                        spec.battery_usage.unwrap_or(spec.consumption)
                    },
                    passes: true,
                },
                Behavior::Telephone => Logic::Consumer {
                    consumption: spec.consumption,
                    usage: spec.consumption,
                    passes: param("ringing") > 0,
                },
                Behavior::Appliance => {
                    let start = param("running") > 0;
                    Logic::Appliance {
                        consumption: spec.consumption,
                        start,
                        on: start,
                    }
                }
                Behavior::Conveyor => {
                    let start = param("running") > 0;
                    Logic::Conveyor(Conveyor {
                        consumption: spec.consumption,
                        start,
                        on: start,
                        moving: param("moving") > 0,
                        wait: CONVEYOR_CYCLE + 1,
                    })
                }
                Behavior::AnimatedSign => Logic::AnimatedSign {
                    consumption: spec.consumption,
                    energy: 0,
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
                Behavior::Button => Logic::Button(Button {
                    pulse: param("duration").div_ceil(MS_PER_TICK),
                    left: 0,
                    held: 0,
                }),
                Behavior::Door => Logic::Door {
                    consumption: spec.consumption,
                    open: false,
                },
                Behavior::AutoTurret | Behavior::SamSite => Logic::Turret(Turret {
                    consumption: spec.consumption,
                    sam: matches!(spec.behavior, Behavior::SamSite),
                    target: param("target") > 0,
                    ammo: param("ammo"),
                    boot: None,
                    online: false,
                }),
                Behavior::Rand => Logic::Rand {
                    on: false,
                    rng: seed(id),
                },
                Behavior::Seismic => Logic::Seismic(Seismic {
                    consumption: spec.consumption,
                    level: param("level"),
                    vibration: 0,
                    hold: 0,
                }),
                Behavior::Timer => Logic::Timer {
                    length: param("length") * TICKS_PER_SECOND as u32,
                    left: None,
                },
                Behavior::Counter => Logic::Counter {
                    count: 0,
                    target: param("target"),
                    passthrough: param("passthrough") > 0,
                },
                Behavior::Detector => Logic::Detector {
                    consumption: spec.consumption,
                    cap: spec
                        .params
                        .contains_key("players")
                        .then(|| param("players")),
                    detecting: false,
                },
                Behavior::PressurePad => Logic::PressurePad {
                    pressed: false,
                    burst: 0,
                },
                Behavior::StorageMonitor => Logic::StorageMonitor {
                    consumption: spec.consumption,
                    left: 0,
                },
                Behavior::Toggled => Logic::Toggled { on: false },
                Behavior::BiofuelGenerator => Logic::Biofuel {
                    consumption: spec.consumption,
                    food: param("food"),
                },
                Behavior::FluidSwitch => {
                    let start = param("on") > 0;
                    Logic::FluidSwitch { start, on: start }
                }
                Behavior::Tunnel => Logic::Tunnel {
                    consumption: spec.consumption,
                },
                Behavior::Broadcaster => Logic::Broadcaster {
                    consumption: spec.consumption,
                    frequency: param("frequency"),
                    broadcasting: false,
                },
                Behavior::Receiver => Logic::Receiver {
                    frequency: param("frequency"),
                    consumption: spec.consumption,
                    signal: false,
                },
                Behavior::FuelGenerator => {
                    let start = (param("on") > 0, param("fuel"));
                    let mut generator = Generator {
                        output: param("output"),
                        start,
                        running: false,
                        fuel: start.1,
                        burned: 0,
                        next: 0,
                    };
                    if start.0 {
                        generator.turn_on();
                        // As if started on the first tick, which counts one off.
                        generator.next += 1;
                    }
                    Logic::Generator(generator)
                }
                Behavior::Clock => Logic::Clock {
                    consumption: spec.consumption,
                    left: 0,
                },
                Behavior::ReactiveTarget => Logic::Target(Target {
                    up: true,
                    knocked: false,
                    hit: false,
                    since: TARGET_SETTLE + 1,
                    reset_in: None,
                }),
                Behavior::Battery => {
                    let spec = spec.battery.expect("validated battery");
                    let start = u64::from(param("charge")) * MILLI_PER_RW_MIN;
                    let capacity = u64::from(spec.capacity) * MILLI_PER_RW_MIN;
                    Logic::Battery(Battery {
                        output: spec.output,
                        capacity,
                        start: start.min(capacity),
                        charge: start.min(capacity),
                        cooldown: 0,
                    })
                }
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
                controls: spec
                    .inputs
                    .iter()
                    .map(|i| spec.controls.contains(i))
                    .collect(),
                cuts: vec![None; spec.inputs.len()],
                on: false,
            });
        }

        let mut sim = Simulation {
            queue: (0..parts.len()).collect(),
            queued: vec![true; parts.len()],
            updated: vec![NEVER; parts.len()],
            batteries: (0..parts.len())
                .filter(|&i| matches!(parts[i].logic, Logic::Battery(_)))
                .collect(),
            generators: (0..parts.len())
                .filter(|&i| matches!(parts[i].logic, Logic::Generator(_)))
                .collect(),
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

    /// Batteries break loops, since their output doesn't follow their input.
    fn cut_short_loops(&mut self, links: &[Link]) {
        let mut downstream = vec![Vec::new(); self.parts.len()];
        for link in links {
            if reaches(&downstream, link.to, link.from, LOOP_LIMIT - 1) {
                self.parts[link.to].cuts[link.input] = Some(Cut::Loop);
            } else if !self.parts[link.from].is_battery() {
                downstream[link.from].push(link.to);
            }
        }
    }

    fn cut_combiner_inputs(&mut self, links: &[Link]) {
        // Counting upstream parts stops at batteries, like it does at sources.
        let mut upstream = vec![Vec::new(); self.parts.len()];
        for link in links {
            if self.parts[link.to].cuts[link.input].is_none() && !self.parts[link.to].is_battery() {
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
    /// takes the value now wired into it. Every part recalculates on the next
    /// tick, and the changes from the edit spread from there. Since edits land
    /// between ticks, no part is held back by an update before the edit.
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
        let frequencies: Vec<u32> = self
            .parts
            .iter()
            .filter_map(|p| match p.logic {
                Logic::Receiver { frequency, .. } => Some(frequency),
                _ => None,
            })
            .collect();
        for frequency in frequencies {
            for i in self.retune(frequency) {
                self.enqueue(i);
            }
        }
        self.ticks = previous.ticks;
    }

    /// Advances the simulation by one tick (0.1 s in game).
    ///
    /// The parts queued for this tick update, and every change passes straight
    /// on through each part that hasn't updated yet this tick, depth first. A
    /// part that already has takes the change on the next tick.
    pub fn tick(&mut self) {
        self.run_batteries();
        self.run_generators();
        let mut stack = std::mem::take(&mut self.queue);
        for &i in &stack {
            self.queued[i] = false;
        }
        // Parts are taken from the end, so the queued ones go in index order.
        stack.sort_unstable_by(|a, b| b.cmp(a));

        while let Some(i) = stack.pop() {
            if self.updated[i] == self.ticks {
                continue;
            }
            let part = &mut self.parts[i];
            let before = part.outputs.clone();
            let was_broadcasting = part.broadcast();
            // An update that sees nothing new doesn't count, so recalculating
            // every part after an edit doesn't hold any of them back.
            let mut changed = part.busy() || part.inputs != part.previous;
            part.update();
            changed |= part.outputs != before;
            let busy = part.busy();
            let retuned = part
                .broadcast()
                .filter(|&now| Some(now) != was_broadcasting);
            if busy {
                self.enqueue(i);
            }
            if let Some((frequency, _)) = retuned {
                changed = true;
                for to in self.retune(frequency) {
                    if self.updated[to] == self.ticks {
                        self.enqueue(to);
                    } else {
                        stack.push(to);
                    }
                }
            }
            if !changed {
                continue;
            }
            self.updated[i] = self.ticks;
            // Pushed last to first, so the first output's parts go first.
            for output in (0..before.len()).rev() {
                let value = self.parts[i].outputs[output];
                let Some((to, input)) = self.parts[i].targets[output] else {
                    continue;
                };
                let target = &mut self.parts[to];
                if value == before[output]
                    || target.cuts[input].is_some()
                    || target.inputs[input] == value
                {
                    continue;
                }
                target.inputs[input] = value;
                if self.updated[to] == self.ticks {
                    self.enqueue(to);
                } else {
                    stack.push(to);
                }
            }
        }
        self.ticks += 1;
    }

    /// Gives every receiver on `frequency` the signal from its broadcasters,
    /// and returns the receivers whose signal changed.
    fn retune(&mut self, frequency: u32) -> Vec<usize> {
        let signal = self
            .parts
            .iter()
            .any(|p| p.broadcast() == Some((frequency, true)));
        let mut changed = Vec::new();
        for (i, part) in self.parts.iter_mut().enumerate() {
            if let Logic::Receiver {
                frequency: f,
                signal: s,
                ..
            } = &mut part.logic
            {
                if *f == frequency && *s != signal {
                    *s = signal;
                    changed.push(i);
                }
            }
        }
        changed
    }

    fn enqueue(&mut self, part: usize) {
        if !self.queued[part] {
            self.queued[part] = true;
            self.queue.push(part);
        }
    }

    /// Counts down emptied batteries and, once a second, charges and drains
    /// every battery. A battery whose output should change is queued.
    fn run_batteries(&mut self) {
        let second = self.ticks % TICKS_PER_SECOND == 0;
        // Every battery's rates are read before any charge changes, so the
        // result doesn't depend on the order batteries are processed in.
        let rates: Vec<(u64, u64)> = if second {
            self.batteries
                .iter()
                .map(|&i| self.charge_rates(i))
                .collect()
        } else {
            Vec::new()
        };
        for k in 0..self.batteries.len() {
            let i = self.batteries[k];
            let part = &mut self.parts[i];
            let Logic::Battery(battery) = &mut part.logic else {
                continue;
            };
            battery.cooldown = battery.cooldown.saturating_sub(1);
            if let Some(&(stored, drained)) = rates.get(k) {
                // A full battery takes nothing in, so one that is also in use
                // dips below full and charges again the next second.
                let gained = if battery.charge < battery.capacity {
                    stored
                } else {
                    0
                };
                battery.charge = (battery.charge + gained)
                    .saturating_sub(drained)
                    .min(battery.capacity);
                if part.outputs[0] > 0 && battery.charge < BATTERY_EMPTY {
                    battery.cooldown = BATTERY_COOLDOWN;
                }
            }
            if battery.output_now(part.targets.iter().any(Option::is_some)) != part.outputs[0]
                || battery.full_signal() != part.outputs[1]
            {
                self.enqueue(i);
            }
        }
    }

    /// Burns fuel in running generators, and stops any that have run out.
    fn run_generators(&mut self) {
        for k in 0..self.generators.len() {
            let i = self.generators[k];
            let Logic::Generator(generator) = &mut self.parts[i].logic else {
                continue;
            };
            if !generator.running {
                continue;
            }
            generator.next -= 1;
            if generator.next == 0 {
                if generator.fuel == 0 {
                    generator.running = false;
                    self.enqueue(i);
                } else {
                    generator.burn(GENERATOR_FUEL_TICK * 10 / TICKS_PER_SECOND as u32);
                    generator.next = GENERATOR_FUEL_TICK;
                }
            }
        }
    }

    /// What the battery stores each second while it has room, and what it gives
    /// out, in thousandths of a rW·s.
    fn charge_rates(&self, battery: usize) -> (u64, u64) {
        let part = &self.parts[battery];
        let Logic::Battery(b) = part.logic else {
            return (0, 0);
        };
        let taken = part.inputs[0].min(b.max_input());
        let usage = if part.outputs[0] > 0 {
            self.active_usage(battery)
        } else {
            0
        };
        (
            u64::from(taken) * CHARGE_KEPT_PER_MILLE,
            u64::from(usage) * 1_000,
        )
    }

    /// The battery's Active Usage: what the powered parts downstream use, up to
    /// its output. Control inputs and gate inputs that aren't winning add nothing.
    /// A battery downstream counts as what it takes in, along with everything it
    /// powers in turn, unless it is full.
    fn active_usage(&self, battery: usize) -> u32 {
        let mut usage = 0u32;
        let mut seen = vec![false; self.parts.len()];
        let outputs = &self.parts[battery].targets;
        let mut stack: Vec<(usize, usize)> = outputs.iter().flatten().copied().collect();
        while let Some((i, input)) = stack.pop() {
            let part = &self.parts[i];
            if seen[i] || part.controls[input] || part.cuts[input].is_some() {
                continue;
            }
            match part.logic {
                Logic::Consumer { usage: used, .. } if part.on => {
                    usage = usage.saturating_add(used);
                }
                // An unpowered part passes nothing on, so nothing past it draws from here.
                Logic::Consumer { .. } => continue,
                Logic::Appliance { consumption, .. } if part.on => {
                    usage = usage.saturating_add(consumption);
                }
                Logic::Appliance { .. } => continue,
                Logic::Conveyor(c) if powered(part.inputs[0], c.consumption) => {
                    if part.on {
                        usage = usage.saturating_add(c.consumption);
                    }
                }
                Logic::Conveyor(_) => continue,
                Logic::Biofuel { consumption, .. } => {
                    if part.on {
                        usage = usage.saturating_add(consumption);
                    }
                }
                // A frame input drains as much as the main one.
                Logic::AnimatedSign { consumption, .. }
                    if powered(part.inputs[input], consumption) =>
                {
                    usage = usage.saturating_add(consumption);
                }
                Logic::AnimatedSign { .. } => continue,
                Logic::Door { consumption, .. } if powered(part.inputs[0], consumption) => {
                    usage = usage.saturating_add(consumption);
                }
                Logic::Door { .. } => continue,
                Logic::Turret(t) if powered(part.inputs[0], t.consumption) => {
                    usage = usage.saturating_add(t.consumption);
                }
                Logic::Turret(_) => continue,
                Logic::Seismic(s) => {
                    if powered(part.inputs[0], s.consumption) {
                        usage = usage.saturating_add(s.consumption);
                    }
                    continue;
                }
                Logic::Rand { on: false, .. } | Logic::Timer { left: None, .. } => continue,
                Logic::Detector { consumption, .. }
                | Logic::StorageMonitor { consumption, .. }
                | Logic::Clock { consumption, .. }
                    if powered(part.inputs[0], consumption) =>
                {
                    usage = usage.saturating_add(consumption);
                }
                Logic::Detector { .. } | Logic::StorageMonitor { .. } | Logic::Clock { .. } => {
                    continue;
                }
                Logic::Target(t) if powered(part.inputs[0], 1) => {
                    usage = usage.saturating_add(1);
                    if t.up {
                        continue;
                    }
                }
                Logic::Target(_) => continue,
                Logic::Broadcaster { consumption, .. }
                | Logic::Receiver { consumption, .. }
                | Logic::Tunnel { consumption } => {
                    if powered(part.inputs[input], consumption) {
                        usage = usage.saturating_add(consumption);
                    }
                }
                Logic::Counter {
                    count,
                    target,
                    passthrough,
                } if !passthrough && count < target => continue,
                Logic::Battery(b) => {
                    if b.charge >= b.capacity {
                        continue;
                    }
                    usage = usage.saturating_add(part.inputs[0].min(b.max_input()));
                }
                Logic::Gate(_) => {
                    let winning = usize::from(part.inputs[1] > part.inputs[0]);
                    if input != winning || part.outputs[0] == 0 {
                        continue;
                    }
                }
                _ => {}
            }
            seen[i] = true;
            stack.extend(part.targets.iter().flatten().copied());
        }
        let Logic::Battery(b) = self.parts[battery].logic else {
            return 0;
        };
        usage.min(b.output)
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

    /// How much fuel a fuel generator has left.
    pub fn fuel(&self, part: &str) -> Option<u32> {
        match self.parts[*self.index.get(part)?].logic {
            Logic::Generator(g) => Some(g.fuel),
            _ => None,
        }
    }

    /// A counter's count.
    pub fn count(&self, part: &str) -> Option<u32> {
        match self.parts[*self.index.get(part)?].logic {
            Logic::Counter { count, .. } => Some(count),
            _ => None,
        }
    }

    /// Charge held by a battery, in rW·min.
    pub fn charge(&self, part: &str) -> Option<f64> {
        match self.parts[*self.index.get(part)?].logic {
            Logic::Battery(b) => Some(b.charge as f64 / MILLI_PER_RW_MIN as f64),
            _ => None,
        }
    }

    /// Why an input is held at 0, if it is.
    pub fn cut(&self, input: &Port) -> Option<Cut> {
        let (part, input) = self.locate_input(input)?;
        self.parts[part].cuts[input]
    }

    /// Whether a part is working: a consumer with enough power, a source
    /// producing any, a switch or memory cell that is on or set, a button
    /// sending its pulse, a door controller whose door is open, or a gate
    /// giving an output. `None` for parts where on and off don't apply.
    pub fn is_on(&self, part: &str) -> Option<bool> {
        let part = &self.parts[*self.index.get(part)?];
        match part.logic {
            Logic::Splitter
            | Logic::Branch { .. }
            | Logic::Combiner
            | Logic::Blocker
            | Logic::Tunnel { .. } => None,
            _ => Some(part.on),
        }
    }

    /// Whether `check` holds at the moment. `None` if it can't be tested,
    /// because the part or port doesn't exist or never has that state.
    pub fn check(&self, check: &Check) -> Option<bool> {
        match check {
            Check::State { part, state } => match state {
                State::On => self.is_on(part),
                State::Off => self.is_on(part).map(|on| !on),
                State::Charging => {
                    let part = *self.index.get(part)?;
                    self.parts[part].is_battery().then(|| {
                        let (stored, drained) = self.charge_rates(part);
                        stored > drained
                    })
                }
            },
            Check::Power {
                port,
                comparison,
                value,
            } => {
                let power = self.output(port).or_else(|| self.input(port))?;
                Some(comparison.holds(power, *value))
            }
        }
    }

    /// Presses a button, shakes a seismic sensor, changes what is in a storage
    /// monitor's container, or knocks down a reactive target. Returns false,
    /// and does nothing, if `part` is none of those, is a button still
    /// pressed from the last press, is an unpowered storage monitor, or is a
    /// target that is already down.
    pub fn press(&mut self, part: &str) -> bool {
        let Some(&i) = self.index.get(part) else {
            return false;
        };
        let input = self.parts[i].inputs.first().copied().unwrap_or(0);
        match &mut self.parts[i].logic {
            Logic::Button(button) => {
                if button.left > 0 || button.held > 0 {
                    return false;
                }
                button.left = button.pulse;
                button.held = BUTTON_HELD;
            }
            Logic::StorageMonitor { consumption, left } => {
                if !powered(input, *consumption) {
                    return false;
                }
                // This tick's update already counts one off.
                *left = MONITOR_PULSE + 1;
            }
            Logic::Clock { consumption, left } => {
                if !powered(input, *consumption) {
                    return false;
                }
                *left = CLOCK_RING + 1;
            }
            Logic::Target(target) => {
                if !target.up || target.hit {
                    return false;
                }
                target.hit = true;
            }
            Logic::Seismic(seismic) => {
                seismic.vibration = seismic.vibration.max(seismic.level);
                // This tick's update already counts one off.
                seismic.hold = SEISMIC_HOLD + 1;
            }
            _ => return false,
        }
        self.enqueue(i);
        true
    }

    /// Flips a switch or turns a machine on or off, as a player does in game,
    /// or starts or stops a detector or pressure pad detecting. Returns false,
    /// and does nothing, if `part` is none of those or is a machine without
    /// power.
    pub fn flip(&mut self, part: &str) -> bool {
        let Some(&i) = self.index.get(part) else {
            return false;
        };
        let input = self.parts[i].inputs.first().copied().unwrap_or(0);
        match &mut self.parts[i].logic {
            Logic::Switch { on, .. }
            | Logic::FluidSwitch { on, .. }
            | Logic::Detector { detecting: on, .. } => *on = !*on,
            Logic::Appliance {
                consumption, on, ..
            }
            | Logic::Conveyor(Conveyor {
                consumption, on, ..
            }) => {
                if !powered(input, *consumption) {
                    return false;
                }
                *on = !*on;
            }
            Logic::Generator(generator) => {
                if generator.running {
                    generator.running = false;
                } else {
                    generator.turn_on();
                }
            }
            Logic::PressurePad { pressed, burst } => {
                *pressed = !*pressed;
                // This tick's update already counts one off.
                *burst = if *pressed { PAD_BURST + 1 } else { 0 };
            }
            _ => return false,
        }
        self.enqueue(i);
        true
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
            (Logic::FluidSwitch { start, .. }, Logic::FluidSwitch { start: was, on })
                if start == was =>
            {
                Logic::FluidSwitch { start, on }
            }
            (
                Logic::Appliance {
                    consumption, start, ..
                },
                Logic::Appliance { start: was, on, .. },
            ) if start == was => Logic::Appliance {
                consumption,
                start,
                on,
            },
            (Logic::Conveyor(new), Logic::Conveyor(old)) if new.start == old.start => {
                Logic::Conveyor(Conveyor {
                    moving: new.moving,
                    ..old
                })
            }
            (Logic::AnimatedSign { .. }, old @ Logic::AnimatedSign { .. }) => old,
            (Logic::MemoryCell { .. }, Logic::MemoryCell { set }) => Logic::MemoryCell { set },
            (Logic::Button(new), Logic::Button(old)) => Logic::Button(Button {
                left: old.left.min(new.pulse),
                held: old.held,
                ..new
            }),
            (Logic::Door { consumption, .. }, Logic::Door { open, .. }) => {
                Logic::Door { consumption, open }
            }
            (Logic::Turret(new), Logic::Turret(old)) => Logic::Turret(Turret {
                boot: old.boot,
                online: old.online,
                ..new
            }),
            (Logic::Rand { .. }, Logic::Rand { on, rng }) => Logic::Rand { on, rng },
            (Logic::Timer { length, .. }, Logic::Timer { left, .. }) => Logic::Timer {
                length,
                left: left.map(|left| left.min(length)),
            },
            (
                Logic::Detector {
                    consumption, cap, ..
                },
                Logic::Detector { detecting, .. },
            ) => Logic::Detector {
                consumption,
                cap,
                detecting,
            },
            (Logic::PressurePad { .. }, old @ Logic::PressurePad { .. })
            | (Logic::Target(_), old @ Logic::Target(_)) => old,
            (Logic::StorageMonitor { consumption, .. }, Logic::StorageMonitor { left, .. }) => {
                Logic::StorageMonitor { consumption, left }
            }
            (Logic::Toggled { .. }, old @ Logic::Toggled { .. }) => old,
            (Logic::Generator(new), Logic::Generator(old)) if new.start == old.start => {
                Logic::Generator(Generator {
                    output: new.output,
                    ..old
                })
            }
            (Logic::Clock { consumption, .. }, Logic::Clock { left, .. }) => {
                Logic::Clock { consumption, left }
            }
            (
                Logic::Counter {
                    target,
                    passthrough,
                    ..
                },
                Logic::Counter { count, .. },
            ) => Logic::Counter {
                count,
                target,
                passthrough,
            },
            (Logic::Seismic(new), Logic::Seismic(old)) => Logic::Seismic(Seismic {
                vibration: old.vibration,
                hold: old.hold,
                ..new
            }),
            (Logic::Battery(new), Logic::Battery(old)) if new.start == old.start => {
                Logic::Battery(Battery {
                    charge: old.charge.min(new.capacity),
                    cooldown: old.cooldown,
                    ..new
                })
            }
            _ => self,
        }
    }
}

impl Generator {
    /// Starts it, burning a second's worth of fuel, if it has any.
    fn turn_on(&mut self) {
        if self.running || self.fuel == 0 {
            return;
        }
        self.running = true;
        self.next = GENERATOR_FUEL_TICK;
        self.burn(10);
    }

    fn burn(&mut self, tenths: u32) {
        self.burned += tenths;
        let used = (self.burned / GENERATOR_FUEL).min(self.fuel);
        self.fuel -= used;
        self.burned %= GENERATOR_FUEL;
    }
}

impl Battery {
    fn max_input(&self) -> u32 {
        self.output * CHARGE_RATE_FACTOR
    }

    /// The game compares charge and capacity in whole rW·min, rounded.
    fn full_signal(&self) -> u32 {
        u32::from(self.charge + MILLI_PER_RW_MIN / 2 >= self.capacity)
    }

    fn output_now(&self, connected: bool) -> u32 {
        if connected && self.cooldown == 0 && self.charge >= BATTERY_EMPTY {
            self.output
        } else {
            0
        }
    }
}

impl Conveyor {
    fn running(&self, input: u32) -> bool {
        self.on && powered(input, self.consumption)
    }
}

impl SimPart {
    /// A broadcaster's frequency and whether it is broadcasting.
    fn broadcast(&self) -> Option<(u32, bool)> {
        match self.logic {
            Logic::Broadcaster {
                frequency,
                broadcasting,
                ..
            } => Some((frequency, broadcasting)),
            _ => None,
        }
    }

    fn is_battery(&self) -> bool {
        matches!(self.logic, Logic::Battery(_))
    }

    fn same_kind(&self, other: &SimPart) -> bool {
        std::mem::discriminant(&self.logic) == std::mem::discriminant(&other.logic)
            && self.input_names == other.input_names
            && self.output_names == other.output_names
    }

    /// Whether the part will change on the next tick without any new input.
    fn busy(&self) -> bool {
        match self.logic {
            Logic::Button(b) => b.held > 0 || self.on,
            Logic::Turret(t) => t.boot.is_some(),
            Logic::Seismic(s) => s.hold > 0,
            Logic::Conveyor(c) => c.wait > 0 && c.running(self.inputs[0]),
            Logic::Timer { left, .. } => left.is_some(),
            Logic::PressurePad { burst, .. } => burst > 0,
            Logic::StorageMonitor { left, .. } | Logic::Clock { left, .. } => left > 0,
            Logic::Target(t) => t.hit || t.since <= TARGET_SETTLE || t.reset_in.is_some(),
            _ => false,
        }
    }

    /// Whether power arrived at input `index` since the last update.
    fn rose(&self, index: usize) -> bool {
        self.previous[index] == 0 && self.inputs[index] > 0
    }

    /// Whether input `index` changed to a value above 0 since the last update.
    fn changed_to_power(&self, index: usize) -> bool {
        self.inputs[index] > 0 && self.inputs[index] != self.previous[index]
    }

    /// Whether a part that was `on` still is, after what arrived at its
    /// `toggle`, `on` and `off` inputs. It may have only some of them.
    fn switched(&self, toggle: &str, mut on: bool) -> bool {
        let input = |name| self.input_names.iter().position(|n| n == name);
        if let Some(i) = input(toggle).filter(|&i| self.inputs[i] != self.previous[i]) {
            on = self.inputs[i] > 0;
        }
        if input("on").is_some_and(|i| self.changed_to_power(i)) {
            on = true;
        }
        if input("off").is_some_and(|i| self.changed_to_power(i)) {
            on = false;
        }
        on
    }

    fn update(&mut self) {
        self.logic = match self.logic {
            Logic::Appliance {
                consumption,
                start,
                on,
            } => {
                let was = powered(self.previous[0], consumption);
                let is = powered(self.inputs[0], consumption);
                Logic::Appliance {
                    consumption,
                    start,
                    on: match (was, is) {
                        (true, true) => self.switched("toggle", on),
                        (true, false) => false,
                        (false, _) => on,
                    },
                }
            }
            Logic::Conveyor(mut conveyor) => {
                if powered(self.previous[0], conveyor.consumption)
                    && powered(self.inputs[0], conveyor.consumption)
                {
                    conveyor.on = self.switched("toggle", conveyor.on);
                }
                conveyor.wait = if conveyor.running(self.inputs[0]) {
                    conveyor.wait.saturating_sub(1)
                } else {
                    CONVEYOR_CYCLE + 1
                };
                Logic::Conveyor(conveyor)
            }
            Logic::AnimatedSign {
                consumption,
                mut energy,
            } => {
                for (&now, &was) in self.inputs.iter().zip(&self.previous) {
                    if now != was {
                        energy = now;
                    }
                }
                Logic::AnimatedSign {
                    consumption,
                    energy,
                }
            }
            Logic::FluidSwitch { start, on } => Logic::FluidSwitch {
                start,
                on: self.switched("toggle", on),
            },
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
                if self.rose(2) && self.inputs[1] == 0 {
                    set = false;
                }
                if self.rose(3) {
                    set = !set;
                }
                Logic::MemoryCell { set }
            }
            Logic::Door {
                consumption,
                mut open,
            } => {
                let was = powered(self.previous[0], consumption);
                let is = powered(self.inputs[0], consumption);
                if is && !was {
                    open = self.inputs[2] == 0;
                } else if was && !is {
                    open = open && self.inputs[1] > 0;
                } else if is {
                    if self.changed_to_power(1) {
                        open = true;
                    }
                    if self.changed_to_power(2) {
                        open = false;
                    }
                }
                Logic::Door { consumption, open }
            }
            Logic::Turret(mut turret) => {
                let is_powered = powered(self.inputs[0], turret.consumption);
                if turret.sam {
                    turret.online = is_powered;
                } else if is_powered {
                    match turret.boot {
                        _ if turret.online => {}
                        None => turret.boot = Some(TURRET_BOOT),
                        Some(left) if left <= 1 => {
                            turret.boot = None;
                            turret.online = true;
                        }
                        Some(left) => turret.boot = Some(left - 1),
                    }
                } else {
                    turret.boot = None;
                    turret.online = false;
                }
                Logic::Turret(turret)
            }
            Logic::Rand { mut on, mut rng } => {
                if self.changed_to_power(1) {
                    on = next_random(&mut rng) & 1 == 1;
                }
                if self.changed_to_power(2) {
                    on = false;
                }
                Logic::Rand { on, rng }
            }
            Logic::Seismic(mut seismic) => {
                if powered(self.inputs[0], seismic.consumption) {
                    if seismic.hold > 0 {
                        seismic.hold -= 1;
                        if seismic.hold == 0 {
                            seismic.vibration = 0;
                        }
                    }
                } else {
                    seismic.vibration = 0;
                    seismic.hold = 0;
                }
                Logic::Seismic(seismic)
            }
            Logic::Timer { length, mut left } => {
                if self.inputs[0] == 0 {
                    left = None;
                } else if let Some(n) = left {
                    left = n.checked_sub(1).filter(|&n| n > 0);
                } else if self.changed_to_power(1) && length > 0 {
                    left = Some(length);
                }
                Logic::Timer { length, left }
            }
            Logic::PressurePad { pressed, burst } => Logic::PressurePad {
                pressed,
                burst: burst.saturating_sub(1),
            },
            Logic::StorageMonitor { consumption, left } => Logic::StorageMonitor {
                consumption,
                left: if powered(self.inputs[0], consumption) {
                    left.saturating_sub(1)
                } else {
                    0
                },
            },
            Logic::Toggled { on } => Logic::Toggled {
                on: self.switched("in", on),
            },
            Logic::Broadcaster {
                consumption,
                frequency,
                ..
            } => Logic::Broadcaster {
                consumption,
                frequency,
                broadcasting: self.inputs[0] > 0,
            },
            Logic::Generator(mut generator) => {
                if self.changed_to_power(0) {
                    generator.turn_on();
                }
                if self.changed_to_power(1) {
                    generator.running = false;
                }
                Logic::Generator(generator)
            }
            Logic::Clock { consumption, left } => Logic::Clock {
                consumption,
                left: if powered(self.inputs[0], consumption) {
                    left.saturating_sub(1)
                } else {
                    0
                },
            },
            Logic::Target(mut target) => {
                let quick = self.inputs[1] > 0;
                let wait = if quick {
                    TARGET_QUICK_TOGGLE
                } else {
                    TARGET_SETTLE
                };
                let settled = target.since > wait;
                let can_reset = self.inputs[1] > self.inputs[2] || self.inputs[2] == 0;
                let can_lower = self.inputs[2] > self.inputs[1] || self.inputs[1] == 0;
                let mut stand = self.changed_to_power(1);
                if let Some(n) = target.reset_in {
                    target.reset_in = n.checked_sub(1).filter(|&n| n > 0);
                    stand |= target.reset_in.is_none();
                }
                if target.hit {
                    target = Target {
                        up: false,
                        knocked: true,
                        hit: false,
                        since: 0,
                        reset_in: Some(if quick {
                            TARGET_QUICK_TOGGLE + 1
                        } else {
                            TARGET_RESET
                        }),
                    };
                } else if stand && !target.up && settled && can_reset {
                    target = Target {
                        up: true,
                        knocked: false,
                        hit: false,
                        since: 0,
                        reset_in: None,
                    };
                } else if self.changed_to_power(2) && target.up && settled && can_lower {
                    target.up = false;
                    target.since = 0;
                } else {
                    target.since = (target.since + 1).min(TARGET_SETTLE + 1);
                }
                Logic::Target(target)
            }
            Logic::Counter {
                mut count,
                target,
                passthrough,
            } => {
                if !passthrough {
                    if self.changed_to_power(1) {
                        count = (count + 1).min(COUNTER_MAX);
                    }
                    if self.changed_to_power(2) {
                        count = count.saturating_sub(1);
                    }
                    if self.changed_to_power(3) {
                        count = 0;
                    }
                }
                Logic::Counter {
                    count,
                    target,
                    passthrough,
                }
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
                self.outputs[0] = input.saturating_sub(amount);
                self.outputs[1] = input.min(amount);
            }
            Logic::Combiner => {
                self.outputs[0] = self.inputs[0].saturating_add(self.inputs[1]);
            }
            Logic::Consumer {
                consumption,
                passes,
                ..
            } => {
                let input = self.inputs[0];
                self.on = powered(input, consumption);
                if let Some(out) = self.outputs.first_mut() {
                    *out = if self.on && passes {
                        input - consumption
                    } else {
                        0
                    };
                }
            }
            Logic::Appliance {
                consumption, on, ..
            } => {
                let input = self.inputs[0];
                self.on = on && powered(input, consumption);
                if let Some(out) = self.outputs.first_mut() {
                    *out = if self.on { input - consumption } else { 0 };
                }
            }
            Logic::Conveyor(conveyor) => {
                self.on = conveyor.running(self.inputs[0]);
                let checked = self.on && conveyor.wait == 0;
                self.outputs[0] = self.inputs[0].saturating_sub(conveyor.consumption);
                self.outputs[1] = u32::from(checked && !conveyor.moving);
                self.outputs[2] = u32::from(checked && conveyor.moving);
            }
            Logic::AnimatedSign {
                consumption,
                energy,
            } => {
                self.on = powered(self.inputs[0], consumption);
                self.outputs[0] = energy.saturating_sub(consumption);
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
            Logic::Battery(battery) => {
                self.outputs[0] = battery.output_now(self.targets.iter().any(Option::is_some));
                self.outputs[1] = battery.full_signal();
                self.on = self.outputs[0] > 0;
            }
            Logic::MemoryCell { set } => {
                self.on = set;
                let input = self.inputs[0];
                self.outputs[0] = if set { input } else { 0 };
                self.outputs[1] = if set { 0 } else { input };
            }
            Logic::Button(mut button) => {
                self.on = button.left > 0;
                self.outputs[0] = if self.on {
                    self.inputs[0].max(BUTTON_SIGNAL)
                } else {
                    0
                };
                button.left = button.left.saturating_sub(1);
                button.held = button.held.saturating_sub(1);
                self.logic = Logic::Button(button);
            }
            Logic::Turret(turret) => {
                self.on = turret.online;
                let signal = self.inputs[0].saturating_sub(turret.consumption).min(1);
                let low = if turret.sam {
                    turret.ammo > 0 && turret.ammo < SAM_LOW_AMMO
                } else {
                    turret.ammo <= TURRET_LOW_AMMO
                };
                let states = [turret.online && turret.target, low, turret.ammo == 0];
                for (out, state) in self.outputs.iter_mut().zip(states) {
                    *out = if state { signal } else { 0 };
                }
                if let Some(out) = self.outputs.get_mut(3) {
                    *out = self.inputs[0].saturating_sub(turret.consumption);
                }
            }
            Logic::Detector {
                consumption,
                cap,
                detecting,
            } => {
                self.on = detecting;
                let input = self.inputs[0];
                self.outputs[0] = if detecting && powered(input, consumption) {
                    cap.map_or(input, |cap| (input - consumption).min(cap))
                } else {
                    0
                };
            }
            Logic::PressurePad { pressed, burst } => {
                self.on = pressed;
                let input = self.inputs[0];
                self.outputs[0] = match (pressed, burst > 0) {
                    (true, true) => input.max(PAD_SIGNAL),
                    (true, false) => input,
                    (false, _) => 0,
                };
            }
            Logic::StorageMonitor { consumption, left } => {
                self.on = left > 0;
                let rest = self.inputs[0].saturating_sub(consumption);
                self.outputs[0] = if self.on { rest.min(1) } else { 0 };
                self.outputs[1] = rest - self.outputs[0];
            }
            Logic::Broadcaster { broadcasting, .. } => self.on = broadcasting,
            Logic::Toggled { on } | Logic::FluidSwitch { on, .. } => self.on = on,
            Logic::Tunnel { .. } => self.outputs.clone_from(&self.inputs),
            Logic::Receiver {
                consumption,
                signal,
                ..
            } => {
                self.on = signal;
                self.outputs[0] = if signal {
                    self.inputs[0].saturating_sub(consumption)
                } else {
                    0
                };
            }
            Logic::Biofuel { consumption, food } => {
                let powered = powered(self.inputs[0], consumption);
                self.on = powered && food == FOOD_STIRRED;
                self.outputs[0] = u32::from(powered && food == FOOD_UNSTIRRED);
            }
            Logic::Generator(generator) => {
                self.on = generator.running;
                self.outputs[0] = if generator.running {
                    generator.output
                } else {
                    0
                };
            }
            Logic::Clock { consumption, left } => {
                self.on = left > 0;
                let rest = self.inputs[0].saturating_sub(consumption);
                self.outputs[0] = if self.on { rest } else { 0 };
            }
            Logic::Target(target) => {
                self.on = target.up;
                self.outputs[0] = if target.up {
                    0
                } else if powered(self.inputs[0], 1) {
                    self.inputs[0] - 1
                } else if target.knocked && target.since < TARGET_BURST {
                    TARGET_SIGNAL
                } else {
                    0
                };
            }
            Logic::Timer { left, .. } => {
                self.on = left.is_some();
                self.outputs[0] = if self.on { self.inputs[0] } else { 0 };
            }
            Logic::Counter {
                count,
                target,
                passthrough,
            } => {
                self.on = passthrough || count >= target;
                self.outputs[0] = if self.on { self.inputs[0] } else { 0 };
            }
            Logic::Rand { on, .. } => {
                self.on = on;
                self.outputs[0] = if on { self.inputs[0] } else { 0 };
            }
            Logic::Seismic(seismic) => {
                self.on = seismic.vibration > 0;
                self.outputs[0] = if powered(self.inputs[0], seismic.consumption) {
                    seismic.vibration
                } else {
                    0
                };
            }
            Logic::Door { consumption, open } => {
                self.on = open;
                let input = self.inputs[0];
                self.outputs[0] = if powered(input, consumption) {
                    input - consumption
                } else {
                    0
                };
            }
        }
    }
}

/// A starting point for a RAND switch's rolls that depends only on the part's
/// id, so the same circuit rolls the same way every run.
fn seed(id: &str) -> u64 {
    let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    hash | 1
}

/// Xorshift: plenty for a coin flip.
fn next_random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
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

/// Whether `input` is enough to run a part that uses `consumption` rW.
fn powered(input: u32, consumption: u32) -> bool {
    input > 0 && input >= consumption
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
    fn branch_without_a_branch_wire_still_takes_its_amount() {
        let sim = settled(&circuit(
            &[
                ("gen", "test_generator"),
                ("br", "branch"),
                ("b", "simple_light"),
            ],
            &["gen.out1 -> br.in", "br.out -> b.in"],
        ));
        assert_eq!([out(&sim, "br.out"), out(&sim, "br.branch")], [98, 2]);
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
    fn power_crosses_a_chain_in_one_tick() {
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
        sim.tick();
        assert_eq!(
            ["a", "b", "c"].map(|id| sim.is_on(id)),
            [Some(true); 3],
            "the source comes after the lights, but they don't wait for it"
        );
        assert!(sim.is_settled());
    }

    #[test]
    fn a_part_takes_one_change_per_tick() {
        // The splitter reaches `rc.in1` first; the change through the light
        // arrives after the combiner has updated, so it waits a tick.
        let c = circuit(
            &[
                ("gen", "test_generator"),
                ("s", "splitter"),
                ("light", "simple_light"),
                ("rc", "root_combiner"),
            ],
            &[
                "gen.out1 -> s.in",
                "s.out1 -> rc.in1",
                "s.out2 -> light.in",
                "light.out -> rc.in2",
            ],
        );
        let mut sim = Simulation::new(&c, Catalog::vanilla()).unwrap();
        sim.tick();
        assert_eq!(sim.input(&"rc.in2".parse().unwrap()), Some(49));
        assert_eq!(out(&sim, "rc.out"), 50);
        sim.tick();
        assert_eq!(out(&sim, "rc.out"), 99);
        assert!(sim.is_settled());
    }

    /// Edits `part`'s param the way the editor does, then runs one tick.
    fn edit_and_tick(c: &mut Circuit, sim: &mut Simulation, part: &str, param: &str, value: i64) {
        c.part_mut(part).unwrap().set_param(param, value);
        let mut next = Simulation::new(c, Catalog::vanilla()).unwrap();
        next.carry_over(sim);
        next.tick();
        *sim = next;
    }

    /// Measured on a local server: a switch feeding six branches and a light
    /// reached the light within one server frame, off and on again 0.1 s apart.
    #[test]
    fn switching_reaches_the_end_of_a_chain_on_the_same_tick() {
        let mut c = Circuit::new();
        generator(&mut c, "gen", 20);
        c.add_part("sw", "switch").unwrap().set_param("on", 1);
        c.add_part("lamp", "simple_light").unwrap();
        c.connect("gen.out1".parse().unwrap(), "sw.in".parse().unwrap())
            .unwrap();
        let mut feed: Port = "sw.out".parse().unwrap();
        for i in 1..=6 {
            let id = format!("b{i}");
            c.add_part(id.clone(), "branch")
                .unwrap()
                .set_param("amount", 1);
            c.connect(feed, Port::new(id.clone(), "in")).unwrap();
            feed = Port::new(id, "out");
        }
        c.connect(feed, "lamp.in".parse().unwrap()).unwrap();
        let mut sim = settled(&c);
        assert_eq!(sim.is_on("lamp"), Some(true));

        edit_and_tick(&mut c, &mut sim, "sw", "on", 0);
        assert_eq!(sim.is_on("lamp"), Some(false));
        assert_eq!(out(&sim, "b6.out"), 0);
        edit_and_tick(&mut c, &mut sim, "sw", "on", 1);
        assert_eq!(sim.is_on("lamp"), Some(true));
        assert!(sim.is_settled());
    }

    /// A blocker that blocks itself through a loop too long to be cut.
    fn blinker() -> Circuit {
        let mut c = circuit(
            &[("gen", "test_generator"), ("blk", "blocker")],
            &["gen.out1 -> blk.in"],
        );
        let mut feed: Port = "blk.out".parse().unwrap();
        for i in 0..LOOP_LIMIT {
            let id = format!("br{i}");
            c.add_part(id.clone(), "branch").unwrap();
            c.connect(feed, Port::new(id.clone(), "in")).unwrap();
            feed = Port::new(id, "out");
        }
        c.connect(feed, "blk.block".parse().unwrap()).unwrap();
        c
    }

    #[test]
    fn a_long_loop_goes_round_once_per_tick() {
        let mut sim = Simulation::new(&blinker(), Catalog::vanilla()).unwrap();
        assert_eq!(sim.cut(&"blk.block".parse().unwrap()), None);
        let mut blocked = Vec::new();
        for _ in 0..4 {
            sim.tick();
            blocked.push(sim.input(&"blk.block".parse().unwrap()).unwrap() > 0);
            assert_eq!(out(&sim, "br7.out") > 0, *blocked.last().unwrap());
        }
        assert_eq!(blocked, [true, false, true, false]);
    }

    #[test]
    fn settle_gives_up_after_the_limit() {
        let mut sim = Simulation::new(&blinker(), Catalog::vanilla()).unwrap();
        assert_eq!(sim.settle(100), Err(NotSettled { ticks: 100 }));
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
    fn combiner_accepts_fifteen_parts_upstream() {
        let sim = settled(&branch_chain(14));
        assert_eq!(sim.cut(&"rc.in1".parse().unwrap()), None);
        // Each branch takes off its default 2 rW.
        assert_eq!(out(&sim, "rc.out"), 72);
    }

    #[test]
    fn combiner_cuts_an_input_with_sixteen_parts_upstream() {
        let sim = settled(&branch_chain(15));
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
    fn flipping_a_switch_toggles_it_and_survives_an_edit() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("sw", "smart_switch")],
            &["gen.out1 -> sw.in"],
        );
        let mut sim = settled(&c);
        assert!(sim.flip("sw"));
        sim.settle(1_000).unwrap();
        assert_eq!(out(&sim, "sw.out"), 100);

        c.add_part("lamp", "simple_light").unwrap();
        c.connect("sw.out".parse().unwrap(), "lamp.in".parse().unwrap())
            .unwrap();
        let mut sim = resettled(&c, &sim);
        assert_eq!(sim.is_on("lamp"), Some(true));

        assert!(sim.flip("sw"));
        sim.settle(1_000).unwrap();
        assert_eq!(out(&sim, "sw.out"), 0);
        assert!(!sim.flip("gen"));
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

    #[test]
    fn memory_cell_ignores_reset_while_set_has_power() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("mem", "memory_cell")],
            &["gen.out1 -> mem.in", "gen.out2 -> mem.set"],
        );
        let set = settled(&c);
        c.connect("gen.out3".parse().unwrap(), "mem.reset".parse().unwrap())
            .unwrap();
        let after = resettled(&c, &set);
        assert_eq!([out(&after, "mem.out"), out(&after, "mem.inv")], [100, 0]);
    }

    fn door(sim: &Simulation, id: &str) -> bool {
        sim.is_on(id).unwrap()
    }

    #[test]
    fn door_controller_passes_on_what_it_does_not_use() {
        let mut c = circuit(&[("door", "door_controller")], &[]);
        generator(&mut c, "gen", 5);
        c.connect("gen.out1".parse().unwrap(), "door.in".parse().unwrap())
            .unwrap();
        assert_eq!(out(&settled(&c), "door.out"), 4);
    }

    #[test]
    fn door_moves_when_a_signal_arrives() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("door", "door_controller")],
            &["gen.out1 -> door.in", "gen.out2 -> door.close"],
        );
        let closed = settled(&c);
        assert!(!door(&closed, "door"));

        c.disconnect(&"gen.out2".parse().unwrap());
        c.connect("gen.out2".parse().unwrap(), "door.open".parse().unwrap())
            .unwrap();
        let open = resettled(&c, &closed);
        assert!(door(&open, "door"));

        c.disconnect(&"gen.out2".parse().unwrap());
        assert!(
            door(&resettled(&c, &open), "door"),
            "losing the signal leaves the door where it is"
        );
    }

    #[test]
    fn door_ignores_signals_without_power() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("door", "door_controller")],
            &["gen.out1 -> door.in"],
        );
        let open = settled(&c);
        assert!(door(&open, "door"), "power arriving opens the door");

        c.disconnect(&"gen.out1".parse().unwrap());
        let closed = resettled(&c, &open);
        assert!(!door(&closed, "door"), "losing power closes it");

        c.connect("gen.out2".parse().unwrap(), "door.open".parse().unwrap())
            .unwrap();
        assert!(!door(&resettled(&c, &closed), "door"));
    }

    #[test]
    fn door_stays_shut_when_power_arrives_with_close_powered() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("door", "door_controller")],
            &["gen.out2 -> door.close"],
        );
        let unpowered = settled(&c);
        c.connect("gen.out1".parse().unwrap(), "door.in".parse().unwrap())
            .unwrap();
        assert!(!door(&resettled(&c, &unpowered), "door"));
    }

    #[test]
    fn smart_switch_opens_and_closes_three_doors() {
        let mut c = Circuit::new();
        generator(&mut c, "gen", 20);
        c.add_part("feed", "branch").unwrap().set_param("amount", 3);
        c.add_part("switch", "smart_switch").unwrap();
        for id in ["door1", "door2", "door3"] {
            c.add_part(id, "door_controller").unwrap();
        }
        for wire in [
            "gen.out1 -> feed.in",
            "feed.branch -> switch.in",
            "switch.out -> door1.in",
            "door1.out -> door2.in",
            "door2.out -> door3.in",
        ] {
            let (from, to) = wire.split_once(" -> ").unwrap();
            c.connect(from.parse().unwrap(), to.parse().unwrap())
                .unwrap();
        }
        let doors = |sim: &Simulation| ["door1", "door2", "door3"].map(|d| door(sim, d));

        let off = settled(&c);
        assert_eq!(doors(&off), [false; 3]);
        assert_eq!(out(&off, "feed.out"), 17, "spare power");

        c.part_mut("switch").unwrap().set_param("on", 1);
        let on = resettled(&c, &off);
        assert_eq!(doors(&on), [true; 3]);
        assert_eq!(out(&on, "door3.out"), 0);

        c.part_mut("switch").unwrap().set_param("on", 0);
        assert_eq!(doors(&resettled(&c, &on)), [false; 3]);
    }

    /// What `port` gives on each of the next `ticks` ticks.
    fn trace(sim: &mut Simulation, port: &str, ticks: usize) -> Vec<u32> {
        (0..ticks)
            .map(|_| {
                sim.tick();
                out(sim, port)
            })
            .collect()
    }

    #[test]
    fn button_sends_2_rw_without_power() {
        let mut sim = settled(&circuit(&[("button", "button")], &[]));
        assert!(sim.press("button"));
        assert_eq!(trace(&mut sim, "button.out", 6), [2, 2, 2, 2, 2, 0]);
        assert_eq!(sim.is_on("button"), Some(false));
    }

    #[test]
    fn button_passes_more_power_through() {
        let mut c = circuit(&[("button", "button")], &[]);
        generator(&mut c, "gen", 10);
        c.connect("gen.out1".parse().unwrap(), "button.in".parse().unwrap())
            .unwrap();
        let mut sim = settled(&c);
        assert_eq!(out(&sim, "button.out"), 0);
        sim.press("button");
        assert_eq!(trace(&mut sim, "button.out", 6), [10, 10, 10, 10, 10, 0]);
    }

    #[test]
    fn button_duration_rounds_up_to_whole_ticks() {
        let mut c = Circuit::new();
        c.add_part("button", "button")
            .unwrap()
            .set_param("duration", 210);
        let mut sim = settled(&c);
        sim.press("button");
        assert_eq!(trace(&mut sim, "button.out", 4), [2, 2, 2, 0]);
    }

    #[test]
    fn button_ignores_presses_while_held() {
        let mut sim = settled(&circuit(
            &[("button", "button"), ("light", "simple_light")],
            &[],
        ));
        assert!(sim.press("button"));
        trace(&mut sim, "button.out", 9);
        assert!(!sim.press("button"));
        sim.tick();
        assert!(sim.press("button"));
        assert!(!sim.press("light"));
        assert!(!sim.press("missing"));
    }

    #[test]
    fn button_settles_once_released() {
        let mut sim = settled(&circuit(&[("button", "button")], &[]));
        sim.press("button");
        assert_eq!(sim.settle(100), Ok(10));
    }

    fn battery(c: &mut Circuit, id: &str, kind: &str, charge: i64) {
        c.add_part(id, kind).unwrap().set_param("charge", charge);
    }

    fn run(sim: &mut Simulation, ticks: u64) {
        for _ in 0..ticks {
            sim.tick();
        }
    }

    /// Charge in rW·s, to keep the numbers in tests whole.
    fn charge_seconds(sim: &Simulation, part: &str) -> f64 {
        (sim.charge(part).unwrap() * 60.0 * 1000.0).round() / 1000.0
    }

    #[test]
    fn a_charged_battery_gives_its_full_output() {
        let mut c = circuit(&[("lamp", "ceiling_light")], &[]);
        battery(&mut c, "bat", "medium_battery", 100);
        c.connect("bat.out".parse().unwrap(), "lamp.in".parse().unwrap())
            .unwrap();
        let sim = settled(&c);
        assert_eq!(out(&sim, "bat.out"), 50);
        assert_eq!(out(&sim, "lamp.out"), 48);
    }

    #[test]
    fn an_empty_battery_gives_nothing() {
        let mut c = Circuit::new();
        battery(&mut c, "bat", "small_battery", 0);
        let sim = settled(&c);
        assert_eq!([out(&sim, "bat.out"), out(&sim, "bat.full")], [0, 0]);
    }

    #[test]
    fn a_full_battery_signals_on_its_full_output() {
        let mut c = Circuit::new();
        battery(&mut c, "bat", "small_battery", 400);
        let sim = settled(&c);
        assert_eq!(out(&sim, "bat.full"), 1);
    }

    #[test]
    fn a_battery_with_nothing_connected_gives_nothing() {
        let mut c = Circuit::new();
        battery(&mut c, "bat", "small_battery", 400);
        assert_eq!(out(&settled(&c), "bat.out"), 0);
    }

    #[test]
    fn charging_keeps_80_percent_of_the_input() {
        let mut c = circuit(&[("sun", "solar_panel")], &[]);
        battery(&mut c, "bat", "small_battery", 0);
        c.connect("sun.out".parse().unwrap(), "bat.in".parse().unwrap())
            .unwrap();
        let mut sim = Simulation::new(&c, Catalog::vanilla()).unwrap();
        // Power arrives on tick 0, just after that second's charge, so it first charges on tick 10.
        run(&mut sim, 11);
        assert_eq!(charge_seconds(&sim, "bat"), 16.0);
    }

    #[test]
    fn charging_takes_at_most_four_times_the_output() {
        let mut c = circuit(&[("gen", "test_generator")], &[]);
        battery(&mut c, "bat", "small_battery", 0);
        c.connect("gen.out1".parse().unwrap(), "bat.in".parse().unwrap())
            .unwrap();
        let mut sim = Simulation::new(&c, Catalog::vanilla()).unwrap();
        run(&mut sim, 11);
        assert_eq!(charge_seconds(&sim, "bat"), 48.0, "80% of 60");
    }

    #[test]
    fn drain_is_what_powered_parts_downstream_use() {
        let mut c = circuit(
            &[
                ("bat", "small_battery"),
                ("split", "splitter"),
                ("lamp", "ceiling_light"),
                ("heater", "electric_heater"),
                ("blk", "blocker"),
            ],
            &[
                "bat.out -> split.in",
                "split.out1 -> lamp.in",
                "split.out2 -> heater.in",
                "split.out3 -> blk.block",
            ],
        );
        c.part_mut("bat").unwrap().set_param("charge", 1);
        let mut sim = settled(&c);
        let before = charge_seconds(&sim, "bat");
        let lamp = 2.0;
        let heater = 3.0;
        // The blocker's `block` input is a control input and adds nothing.
        run(&mut sim, TICKS_PER_SECOND);
        assert_eq!(before - charge_seconds(&sim, "bat"), lamp + heater);
    }

    #[test]
    fn unpowered_parts_add_no_drain() {
        let mut c = circuit(
            &[
                ("bat", "small_battery"),
                ("sw", "switch"),
                ("lamp", "ceiling_light"),
            ],
            &["bat.out -> sw.in", "sw.out -> lamp.in"],
        );
        c.part_mut("bat").unwrap().set_param("charge", 1);
        let mut sim = settled(&c);
        let before = charge_seconds(&sim, "bat");
        run(&mut sim, TICKS_PER_SECOND);
        assert_eq!(sim.is_on("lamp"), Some(false));
        assert_eq!(charge_seconds(&sim, "bat"), before);
    }

    #[test]
    fn a_battery_that_runs_empty_switches_off() {
        let mut c = circuit(
            &[("bat", "small_battery"), ("heater", "electric_heater")],
            &["bat.out -> heater.in"],
        );
        c.part_mut("bat").unwrap().set_param("charge", 1);
        let mut sim = settled(&c);
        // 60 rW·s at 3 rW lasts 19 seconds before dropping below 5 rW·s.
        run(&mut sim, 20 * TICKS_PER_SECOND);
        sim.settle(10).unwrap();
        assert_eq!(out(&sim, "bat.out"), 0);
        assert_eq!(sim.is_on("heater"), Some(false));
    }

    #[test]
    fn batteries_break_loops() {
        let mut c = circuit(
            &[("bat", "small_battery"), ("lamp", "ceiling_light")],
            &["bat.out -> lamp.in", "lamp.out -> bat.in"],
        );
        c.part_mut("bat").unwrap().set_param("charge", 10);
        let sim = settled(&c);
        assert_eq!(sim.cut(&"bat.in".parse().unwrap()), None);
        assert_eq!(sim.cut(&"lamp.in".parse().unwrap()), None);
    }

    #[test]
    fn a_full_battery_in_use_draws_from_the_one_feeding_it() {
        let mut c = circuit(&[("lamp", "simple_light")], &[]);
        battery(&mut c, "feed", "small_battery", 400);
        battery(&mut c, "store", "small_battery", 400);
        for wire in ["feed.out -> store.in", "store.out -> lamp.in"] {
            let (from, to) = wire.split_once(" -> ").unwrap();
            c.connect(from.parse().unwrap(), to.parse().unwrap())
                .unwrap();
        }
        let mut sim = Simulation::new(&c, Catalog::vanilla()).unwrap();
        run(&mut sim, 101);
        let drained = 400.0 * 60.0 - charge_seconds(&sim, "feed");
        assert_eq!(drained, 75.0, "15 rW·s every other second");
    }

    /// Sets a test generator's output, keeping everything else as it was.
    fn set_output(c: &mut Circuit, sim: &mut Simulation, generator: &str, output: i64) {
        c.part_mut(generator).unwrap().set_param("output", output);
        let mut next = Simulation::new(c, Catalog::vanilla()).unwrap();
        next.carry_over(sim);
        *sim = next;
        run(sim, 1);
    }

    #[test]
    fn a_boom_box_plays_while_toggled_and_stops_when_it_loses_power() {
        let mut c = circuit(
            &[
                ("gen", "test_generator"),
                ("play", "test_generator"),
                ("boom", "boom_box"),
                ("speaker", "connected_speaker"),
            ],
            &[
                "gen.out1 -> boom.in",
                "play.out1 -> boom.toggle",
                "boom.out -> speaker.in",
            ],
        );
        for (part, param, value) in [
            ("gen", "output", 20),
            ("play", "output", 0),
            ("boom", "running", 0),
        ] {
            c.part_mut(part).unwrap().set_param(param, value);
        }
        let mut sim = settled(&c);
        let outputs = |sim: &Simulation| [out(sim, "boom.out"), out(sim, "speaker.out")];
        assert_eq!(outputs(&sim), [0, 0]);
        set_output(&mut c, &mut sim, "play", 5);
        assert_eq!(outputs(&sim), [10, 9]);
        set_output(&mut c, &mut sim, "gen", 9);
        assert_eq!(outputs(&sim), [0, 0]);
        set_output(&mut c, &mut sim, "gen", 20);
        assert_eq!(outputs(&sim), [0, 0], "it stays stopped");
        assert!(sim.flip("boom"));
        run(&mut sim, 1);
        assert_eq!(outputs(&sim), [10, 9]);
        set_output(&mut c, &mut sim, "play", 0);
        assert_eq!(outputs(&sim), [0, 0]);
    }

    #[test]
    fn a_conveyor_checks_its_filter_5_s_after_it_starts() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("con", "industrial_conveyor")],
            &["gen.out1 -> con.in"],
        );
        c.part_mut("gen").unwrap().set_param("output", 20);
        let mut sim = Simulation::new(&c, Catalog::vanilla()).unwrap();
        let outputs = |sim: &Simulation| ["con.out", "con.fail", "con.pass"].map(|p| out(sim, p));
        run(&mut sim, 50);
        assert_eq!(outputs(&sim), [19, 0, 0]);
        run(&mut sim, 1);
        assert_eq!(outputs(&sim), [19, 1, 0]);
        c.part_mut("con").unwrap().set_param("moving", 1);
        set_output(&mut c, &mut sim, "gen", 20);
        assert_eq!(outputs(&sim), [19, 0, 1]);
        set_output(&mut c, &mut sim, "gen", 0);
        assert_eq!(outputs(&sim), [0, 0, 0]);
        set_output(&mut c, &mut sim, "gen", 20);
        run(&mut sim, 50);
        assert_eq!(outputs(&sim), [19, 0, 1], "it carries on by itself");
        assert!(sim.flip("con"));
        run(&mut sim, 1);
        assert_eq!(outputs(&sim), [19, 0, 0]);
    }

    #[test]
    fn a_machine_without_power_cant_be_turned_on() {
        let c = circuit(&[("crafter", "industrial_crafter")], &[]);
        let mut sim = settled(&c);
        assert!(!sim.flip("crafter"));
        assert_eq!(sim.is_on("crafter"), Some(false));
    }

    #[test]
    fn an_animated_sign_passes_on_the_input_that_changed_last() {
        let mut c = circuit(
            &[
                ("gen", "test_generator"),
                ("frame", "test_generator"),
                ("sign", "neon_sign_medium_animated"),
            ],
            &["gen.out1 -> sign.in", "frame.out1 -> sign.frame2"],
        );
        c.part_mut("gen").unwrap().set_param("output", 20);
        c.part_mut("frame").unwrap().set_param("output", 0);
        let mut sim = settled(&c);
        assert_eq!(out(&sim, "sign.out"), 15);
        set_output(&mut c, &mut sim, "frame", 30);
        assert_eq!(out(&sim, "sign.out"), 25);
        set_output(&mut c, &mut sim, "frame", 0);
        assert_eq!(out(&sim, "sign.out"), 0);
        assert_eq!(sim.is_on("sign"), Some(true));
        set_output(&mut c, &mut sim, "gen", 10);
        assert_eq!(out(&sim, "sign.out"), 5);
    }

    #[test]
    fn a_telephone_passes_power_on_while_it_rings() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("phone", "telephone")],
            &["gen.out1 -> phone.in"],
        );
        c.part_mut("gen").unwrap().set_param("output", 20);
        assert_eq!(out(&settled(&c), "phone.out"), 0);
        c.part_mut("phone").unwrap().set_param("ringing", 1);
        assert_eq!(out(&settled(&c), "phone.out"), 19);
    }

    #[test]
    fn a_biofuel_generator_signals_when_it_needs_stirring() {
        let mut c = circuit(
            &[("gen", "test_generator"), ("bio", "biofuel_generator")],
            &["gen.out1 -> bio.in"],
        );
        c.part_mut("gen").unwrap().set_param("output", 5);
        for (food, on, stir) in [(0, false, 0), (1, false, 1), (2, true, 0)] {
            c.part_mut("bio").unwrap().set_param("food", food);
            let sim = settled(&c);
            assert_eq!((sim.is_on("bio"), out(&sim, "bio.stir")), (Some(on), stir));
        }
        for (food, usage) in [(0, 0.0), (1, 0.0), (2, 5.0)] {
            let parts = [("bio", "biofuel_generator")];
            let wires = ["bat.out -> bio.in"];
            assert_eq!(drained(&parts, &wires, &[("bio", "food", food)]), usage);
        }
    }

    #[test]
    fn a_spooky_speaker_is_switched_without_using_power() {
        let mut c = circuit(
            &[
                ("on", "test_generator"),
                ("off", "test_generator"),
                ("speaker", "spooky_speaker"),
            ],
            &["on.out1 -> speaker.on", "off.out1 -> speaker.off"],
        );
        c.part_mut("on").unwrap().set_param("output", 5);
        c.part_mut("off").unwrap().set_param("output", 0);
        let mut sim = settled(&c);
        assert_eq!(sim.is_on("speaker"), Some(true));
        set_output(&mut c, &mut sim, "off", 5);
        assert_eq!(sim.is_on("speaker"), Some(false));
    }

    #[test]
    fn a_fluid_switch_follows_its_toggle_input() {
        let mut c = circuit(
            &[("toggle", "test_generator"), ("valve", "fluid_switch")],
            &["toggle.out1 -> valve.toggle"],
        );
        c.part_mut("toggle").unwrap().set_param("output", 0);
        let mut sim = settled(&c);
        assert_eq!(sim.is_on("valve"), Some(false));
        set_output(&mut c, &mut sim, "toggle", 1);
        assert_eq!(sim.is_on("valve"), Some(true));
        assert!(sim.flip("valve"));
        run(&mut sim, 1);
        assert_eq!(sim.is_on("valve"), Some(false));
        set_output(&mut c, &mut sim, "toggle", 2);
        assert_eq!(sim.is_on("valve"), Some(true));
        set_output(&mut c, &mut sim, "toggle", 0);
        assert_eq!(sim.is_on("valve"), Some(false));
    }

    /// What a medium battery called `bat` loses each second.
    fn drained(parts: &[(&str, &str)], wires: &[&str], set: &[(&str, &str, i64)]) -> f64 {
        let mut c = circuit(parts, &[]);
        battery(&mut c, "bat", "medium_battery", 100);
        for wire in wires {
            let (from, to) = wire.split_once(" -> ").unwrap();
            c.connect(from.parse().unwrap(), to.parse().unwrap())
                .unwrap();
        }
        for (part, param, value) in set {
            c.part_mut(part).unwrap().set_param(*param, *value);
        }
        let mut sim = Simulation::new(&c, Catalog::vanilla()).unwrap();
        run(&mut sim, 20);
        let before = charge_seconds(&sim, "bat");
        run(&mut sim, 10);
        before - charge_seconds(&sim, "bat")
    }

    #[test]
    fn some_machines_only_drain_a_battery_while_they_run() {
        for (kind, usage) in [
            ("industrial_conveyor", 1.0),
            ("industrial_crafter", 1.0),
            ("boom_box", 10.0),
            ("computer_station", 5.0),
        ] {
            let parts = [("m", kind)];
            let wires = ["bat.out -> m.in"];
            assert_eq!(drained(&parts, &wires, &[]), usage, "{kind}");
            assert_eq!(drained(&parts, &wires, &[("m", "running", 0)]), 0.0);
        }
    }

    #[test]
    fn a_battery_sees_other_parts_use_what_the_game_counts() {
        for (kind, input, usage) in [
            ("electric_furnace", "in", 3.0),
            ("storage_adaptor", "in", 0.0),
            ("rf_broadcaster", "in", 1.0),
            ("rf_receiver", "in", 1.0),
            ("cable_tunnel", "in1", 1.0),
        ] {
            let wire = format!("bat.out -> p.{input}");
            assert_eq!(drained(&[("p", kind)], &[&wire], &[]), usage, "{kind}");
        }
        let turret = [("t", "auto_turret")];
        let empty = [("t", "ammo", 0)];
        assert_eq!(drained(&turret, &["bat.out -> t.in"], &empty), 10.0);
    }

    #[test]
    fn a_battery_sees_a_charging_one_use_its_input_and_what_it_powers() {
        let parts = [
            ("br", "branch"),
            ("store", "small_battery"),
            ("lamp", "ceiling_light"),
        ];
        let wires = [
            "bat.out -> br.in",
            "br.branch -> store.in",
            "store.out -> lamp.in",
        ];
        let set = [("br", "amount", 20), ("store", "charge", 10)];
        assert_eq!(drained(&parts, &wires, &set), 22.0);
    }

    #[test]
    fn a_battery_powers_what_is_on_its_full_output() {
        let mut c = circuit(&[("lamp", "simple_light")], &[]);
        battery(&mut c, "bat", "small_battery", 400);
        c.connect("bat.full".parse().unwrap(), "lamp.in".parse().unwrap())
            .unwrap();
        let mut sim = Simulation::new(&c, Catalog::vanilla()).unwrap();
        run(&mut sim, 301);
        assert_eq!(
            out(&sim, "bat.full"),
            1,
            "399.5 rW·min still rounds to full"
        );
        run(&mut sim, 10);
        assert_eq!(out(&sim, "bat.full"), 0);
    }

    #[test]
    fn a_battery_keeps_its_charge_across_edits() {
        let mut c = circuit(&[("gen", "test_generator")], &[]);
        battery(&mut c, "bat", "small_battery", 0);
        c.connect("gen.out1".parse().unwrap(), "bat.in".parse().unwrap())
            .unwrap();
        let mut before = Simulation::new(&c, Catalog::vanilla()).unwrap();
        run(&mut before, 11);

        c.add_part("lamp", "ceiling_light").unwrap();
        let mut after = Simulation::new(&c, Catalog::vanilla()).unwrap();
        after.carry_over(&before);
        assert_eq!(charge_seconds(&after, "bat"), 48.0);
    }

    fn turret(kind: &str, power: i64, target: i64, ammo: i64) -> Circuit {
        let mut c = Circuit::new();
        generator(&mut c, "gen", power);
        let t = c.add_part("t", kind).unwrap();
        t.set_param("target", target);
        t.set_param("ammo", ammo);
        c.connect("gen.out1".parse().unwrap(), "t.in".parse().unwrap())
            .unwrap();
        c
    }

    #[test]
    fn turret_comes_online_2_s_after_power() {
        let mut sim =
            Simulation::new(&turret("auto_turret", 11, 1, 100), Catalog::vanilla()).unwrap();
        let target = trace(&mut sim, "t.target", 22);
        assert_eq!(target.iter().position(|&v| v > 0), Some(20));
        assert_eq!(sim.is_on("t"), Some(true));
    }

    #[test]
    fn turret_signals_need_more_than_its_consumption() {
        let sim = settled(&turret("auto_turret", 10, 1, 0));
        assert_eq!(sim.is_on("t"), Some(true));
        assert_eq!(out(&sim, "t.target"), 0);
        assert_eq!(out(&sim, "t.no_ammo"), 0);

        let sim = settled(&turret("auto_turret", 30, 1, 0));
        assert_eq!(out(&sim, "t.target"), 1);
        assert_eq!(out(&sim, "t.low_ammo"), 1);
        assert_eq!(out(&sim, "t.no_ammo"), 1);
    }

    #[test]
    fn turret_low_ammo_thresholds() {
        let sim = settled(&turret("auto_turret", 11, 0, 50));
        assert_eq!(out(&sim, "t.target"), 0);
        assert_eq!(out(&sim, "t.low_ammo"), 1);
        assert_eq!(out(&sim, "t.no_ammo"), 0);
        let sim = settled(&turret("auto_turret", 11, 0, 51));
        assert_eq!(out(&sim, "t.low_ammo"), 0);

        let sim = settled(&turret("sam_site", 26, 0, 4));
        assert_eq!(out(&sim, "t.low_ammo"), 1);
        let sim = settled(&turret("sam_site", 26, 0, 0));
        assert_eq!(out(&sim, "t.low_ammo"), 0);
        assert_eq!(out(&sim, "t.no_ammo"), 1);
    }

    #[test]
    fn sam_site_needs_no_startup() {
        let mut sim = Simulation::new(&turret("sam_site", 26, 0, 0), Catalog::vanilla()).unwrap();
        sim.tick();
        assert_eq!(sim.is_on("t"), Some(true));
        assert_eq!(out(&sim, "t.no_ammo"), 1);
    }

    #[test]
    fn sam_site_passes_on_what_it_does_not_use() {
        let sim = settled(&turret("sam_site", 40, 0, 100));
        assert_eq!(out(&sim, "t.out"), 15);
        let sim = settled(&turret("sam_site", 20, 0, 100));
        assert_eq!(out(&sim, "t.out"), 0);
    }

    #[test]
    fn turret_goes_offline_at_once_without_power() {
        let c = turret("auto_turret", 11, 1, 100);
        let before = settled(&c);
        let mut c = c;
        c.part_mut("gen").unwrap().set_param("output", 5);
        let mut after = Simulation::new(&c, Catalog::vanilla()).unwrap();
        after.carry_over(&before);
        after.tick();
        assert_eq!(after.is_on("t"), Some(false));
        assert_eq!(out(&after, "t.target"), 0);
    }

    #[test]
    fn rand_rolls_both_ways_and_resets() {
        let mut ons = 0;
        for n in 0..20 {
            let id = format!("r{n}");
            let mut c = circuit(&[("b", "button"), (&id, "rand_switch")], &[]);
            generator(&mut c, "gen", 10);
            c.connect(
                "gen.out1".parse().unwrap(),
                format!("{id}.in").parse().unwrap(),
            )
            .unwrap();
            c.connect(
                "b.out".parse().unwrap(),
                format!("{id}.roll").parse().unwrap(),
            )
            .unwrap();
            let mut sim = settled(&c);
            assert_eq!(out(&sim, &format!("{id}.out")), 0);
            sim.press("b");
            sim.settle(100).unwrap();
            let on = out(&sim, &format!("{id}.out"));
            assert!(on == 0 || on == 10);
            ons += usize::from(on == 10);
        }
        assert!(ons > 0 && ons < 20, "{ons} of 20 rolled on");
    }

    #[test]
    fn rand_reset_turns_it_off() {
        let mut c = circuit(
            &[("b", "button"), ("r", "rand_switch")],
            &["b.out -> r.reset"],
        );
        generator(&mut c, "gen", 10);
        c.connect("gen.out1".parse().unwrap(), "r.in".parse().unwrap())
            .unwrap();
        let mut sim = settled(&c);
        let Logic::Rand { on, .. } = &mut sim.parts[sim.index["r"]].logic else {
            unreachable!()
        };
        *on = true;
        sim.enqueue(sim.index["r"]);
        sim.tick();
        assert_eq!(out(&sim, "r.out"), 10);
        sim.press("b");
        sim.tick();
        assert_eq!(out(&sim, "r.out"), 0);
    }

    #[test]
    fn seismic_holds_a_vibration_for_3_s() {
        let mut c = Circuit::new();
        generator(&mut c, "gen", 5);
        c.add_part("s", "seismic_sensor")
            .unwrap()
            .set_param("level", 3);
        c.connect("gen.out1".parse().unwrap(), "s.in".parse().unwrap())
            .unwrap();
        let mut sim = settled(&c);
        assert_eq!(out(&sim, "s.out"), 0);
        assert!(sim.press("s"));
        let levels = trace(&mut sim, "s.out", 32);
        assert_eq!(levels.iter().filter(|&&v| v == 3).count(), 30);
        assert_eq!(levels[30..], [0, 0]);
    }

    #[test]
    fn seismic_needs_power() {
        let mut sim = settled(&circuit(&[("s", "seismic_sensor")], &[]));
        sim.press("s");
        assert_eq!(trace(&mut sim, "s.out", 3), [0, 0, 0]);
    }

    #[test]
    fn timer_runs_for_its_length() {
        let mut c = circuit(&[("b", "button")], &[]);
        c.add_part("t", "timer").unwrap().set_param("length", 2);
        generator(&mut c, "gen", 10);
        c.connect("gen.out1".parse().unwrap(), "t.in".parse().unwrap())
            .unwrap();
        c.connect("b.out".parse().unwrap(), "t.trigger".parse().unwrap())
            .unwrap();
        let mut sim = settled(&c);
        assert_eq!(out(&sim, "t.out"), 0);
        sim.press("b");
        let levels = trace(&mut sim, "t.out", 22);
        assert_eq!(levels.iter().filter(|&&v| v == 10).count(), 20);
        assert_eq!(levels[20..], [0, 0]);
    }

    #[test]
    fn timer_needs_power() {
        let mut c = circuit(&[("b", "button"), ("t", "timer")], &["b.out -> t.trigger"]);
        let mut sim = settled(&c);
        sim.press("b");
        sim.settle(100).unwrap();
        assert_eq!(sim.is_on("t"), Some(false));

        generator(&mut c, "gen", 10);
        c.connect("gen.out1".parse().unwrap(), "t.in".parse().unwrap())
            .unwrap();
        assert_eq!(out(&settled(&c), "t.out"), 0);
    }

    #[test]
    fn counter_counts_to_its_target() {
        let mut c = circuit(
            &[("up", "button"), ("down", "button"), ("clear", "button")],
            &[],
        );
        c.add_part("n", "counter").unwrap().set_param("target", 2);
        generator(&mut c, "gen", 7);
        for wire in [
            "gen.out1 -> n.in",
            "up.out -> n.increment",
            "down.out -> n.decrement",
            "clear.out -> n.reset",
        ] {
            let (from, to) = wire.split_once(" -> ").unwrap();
            c.connect(from.parse().unwrap(), to.parse().unwrap())
                .unwrap();
        }
        let mut sim = settled(&c);
        let press = |sim: &mut Simulation, button: &str| {
            sim.press(button);
            sim.settle(100).unwrap();
        };
        press(&mut sim, "up");
        assert_eq!((sim.count("n"), out(&sim, "n.out")), (Some(1), 0));
        press(&mut sim, "up");
        assert_eq!((sim.count("n"), out(&sim, "n.out")), (Some(2), 7));
        press(&mut sim, "down");
        assert_eq!((sim.count("n"), out(&sim, "n.out")), (Some(1), 0));
        press(&mut sim, "clear");
        assert_eq!(sim.count("n"), Some(0));
        press(&mut sim, "down");
        assert_eq!(sim.count("n"), Some(0));
    }

    fn powered_part(kind: &str, power: i64) -> Circuit {
        let mut c = Circuit::new();
        generator(&mut c, "gen", power);
        c.add_part("p", kind).unwrap();
        c.connect("gen.out1".parse().unwrap(), "p.in".parse().unwrap())
            .unwrap();
        c
    }

    #[test]
    fn detectors_pass_power_while_detecting() {
        let mut sim = settled(&powered_part("laser_detector", 10));
        assert_eq!(out(&sim, "p.out"), 0);
        assert!(sim.flip("p"));
        sim.settle(10).unwrap();
        assert_eq!(out(&sim, "p.out"), 10);

        let mut c = powered_part("hbhf_sensor", 10);
        c.part_mut("p").unwrap().set_param("players", 3);
        let mut sim = settled(&c);
        sim.flip("p");
        sim.settle(10).unwrap();
        assert_eq!(out(&sim, "p.out"), 3);
    }

    #[test]
    fn pressure_pad_bursts_then_passes_power() {
        let mut sim = settled(&circuit(&[("p", "pressure_pad")], &[]));
        sim.flip("p");
        assert_eq!(trace(&mut sim, "p.out", 7), [1, 1, 1, 1, 1, 0, 0]);

        let mut sim = settled(&powered_part("pressure_pad", 6));
        sim.flip("p");
        assert_eq!(trace(&mut sim, "p.out", 7), [6; 7]);
        sim.flip("p");
        sim.tick();
        assert_eq!(out(&sim, "p.out"), 0);
    }

    #[test]
    fn storage_monitor_pulses_when_its_container_changes() {
        let mut sim = settled(&powered_part("storage_monitor", 5));
        assert_eq!(out(&sim, "p.passthrough"), 4);
        assert!(sim.press("p"));
        assert_eq!(trace(&mut sim, "p.out", 7), [1, 1, 1, 1, 1, 0, 0]);
        assert_eq!(out(&sim, "p.passthrough"), 4);
        sim.press("p");
        sim.tick();
        assert_eq!(out(&sim, "p.passthrough"), 3);
        assert!(!settled(&circuit(&[("p", "storage_monitor")], &[])).press("p"));
    }

    #[test]
    fn reactive_target_knocked_down_bursts_and_stands_up() {
        let mut sim = settled(&circuit(&[("p", "reactive_target")], &[]));
        assert!(sim.press("p"));
        assert!(!sim.press("p"));
        let levels = trace(&mut sim, "p.out", 62);
        assert_eq!(levels[..6], [1, 1, 1, 1, 1, 0]);
        assert_eq!(sim.is_on("p"), Some(true));
    }

    #[test]
    fn reactive_target_lowered_by_input_passes_power() {
        let mut c = powered_part("reactive_target", 5);
        c.add_part("b", "button").unwrap();
        c.connect("b.out".parse().unwrap(), "p.lower".parse().unwrap())
            .unwrap();
        let mut sim = settled(&c);
        assert_eq!(out(&sim, "p.out"), 0);
        sim.press("b");
        sim.tick();
        assert_eq!(out(&sim, "p.out"), 4);
        assert_eq!(sim.is_on("p"), Some(false));
    }

    #[test]
    fn digital_clock_rings_for_5_s() {
        let mut sim = settled(&powered_part("digital_clock", 4));
        assert!(sim.press("p"));
        let levels = trace(&mut sim, "p.out", 52);
        assert_eq!(levels.iter().filter(|&&v| v == 3).count(), 50);
        assert_eq!(levels[50..], [0, 0]);
    }

    fn small_generator(fuel: i64) -> Circuit {
        let mut c = Circuit::new();
        c.add_part("g", "small_generator")
            .unwrap()
            .set_param("fuel", fuel);
        c
    }

    #[test]
    fn small_generator_runs_until_its_fuel_is_gone() {
        let mut sim = Simulation::new(&small_generator(1), Catalog::vanilla()).unwrap();
        let levels = trace(&mut sim, "g.out", 200);
        let stop = levels.iter().position(|&v| v == 0).unwrap();
        assert!(levels[..stop].iter().all(|&v| v == 40));
        assert_eq!(stop, 180);
        assert_eq!(sim.fuel("g"), Some(0));
        assert!(sim.is_settled());
    }

    #[test]
    fn small_generator_needs_fuel_to_start() {
        let mut sim = settled(&small_generator(0));
        assert_eq!(out(&sim, "g.out"), 0);
        sim.flip("g");
        sim.settle(10).unwrap();
        assert_eq!(out(&sim, "g.out"), 0);
    }

    #[test]
    fn small_generator_start_and_stop_inputs() {
        let mut c = small_generator(10);
        c.part_mut("g").unwrap().set_param("on", 0);
        c.add_part("go", "button").unwrap();
        c.add_part("halt", "button").unwrap();
        c.connect("go.out".parse().unwrap(), "g.start".parse().unwrap())
            .unwrap();
        c.connect("halt.out".parse().unwrap(), "g.stop".parse().unwrap())
            .unwrap();
        let mut sim = settled(&c);
        assert_eq!(out(&sim, "g.out"), 0);
        sim.press("go");
        sim.settle(30).unwrap();
        assert_eq!(out(&sim, "g.out"), 40);
        sim.press("halt");
        sim.settle(30).unwrap();
        assert_eq!(out(&sim, "g.out"), 0);
    }

    fn radio(frequencies: (i64, i64)) -> Circuit {
        let mut c = circuit(&[("b", "button")], &[]);
        generator(&mut c, "gen", 10);
        c.add_part("tx", "rf_broadcaster")
            .unwrap()
            .set_param("frequency", frequencies.0);
        c.add_part("rx", "rf_receiver")
            .unwrap()
            .set_param("frequency", frequencies.1);
        for wire in ["b.out -> tx.in", "gen.out1 -> rx.in"] {
            let (from, to) = wire.split_once(" -> ").unwrap();
            c.connect(from.parse().unwrap(), to.parse().unwrap())
                .unwrap();
        }
        c
    }

    #[test]
    fn receiver_passes_power_while_its_frequency_is_broadcast() {
        let mut sim = settled(&radio((1234, 1234)));
        assert_eq!(out(&sim, "rx.out"), 0);
        sim.press("b");
        sim.tick();
        assert_eq!(out(&sim, "rx.out"), 9);
        sim.settle(100).unwrap();
        assert_eq!(out(&sim, "rx.out"), 0);
    }

    #[test]
    fn receiver_ignores_other_frequencies() {
        let mut sim = settled(&radio((1, 2)));
        sim.press("b");
        sim.tick();
        assert_eq!(out(&sim, "rx.out"), 0);
    }

    #[test]
    fn toggled_parts_follow_in_on_and_off() {
        let mut c = circuit(
            &[("go", "button"), ("halt", "button"), ("s", "strobe_light")],
            &[],
        );
        for wire in ["go.out -> s.on", "halt.out -> s.off"] {
            let (from, to) = wire.split_once(" -> ").unwrap();
            c.connect(from.parse().unwrap(), to.parse().unwrap())
                .unwrap();
        }
        let mut sim = settled(&c);
        assert_eq!(sim.is_on("s"), Some(false));
        sim.press("go");
        sim.settle(30).unwrap();
        assert_eq!(sim.is_on("s"), Some(true));
        sim.press("halt");
        sim.settle(30).unwrap();
        assert_eq!(sim.is_on("s"), Some(false));

        let sim = settled(&powered_part_at("strobe_light", 1, "in"));
        assert_eq!(sim.is_on("p"), Some(true));
    }

    #[test]
    fn cable_tunnel_passes_each_wire_through() {
        let sim = settled(&powered_part_at("cable_tunnel", 7, "in3"));
        assert_eq!(
            ["out1", "out2", "out3", "out4"].map(|o| out(&sim, &format!("p.{o}"))),
            [0, 0, 7, 0]
        );
    }

    fn powered_part_at(kind: &str, power: i64, input: &str) -> Circuit {
        let mut c = Circuit::new();
        generator(&mut c, "gen", power);
        c.add_part("p", kind).unwrap();
        c.connect(
            "gen.out1".parse().unwrap(),
            format!("p.{input}").parse().unwrap(),
        )
        .unwrap();
        c
    }

    #[test]
    fn checks_follow_the_circuit() {
        let source = r#"
            format = 1
            rules = "test"
            wires = ["sun.out -> sw.in", "sw.out -> bat.in", "bat.out -> lamp.in"]
            checks = [
                "sw on",
                "lamp off",
                "bat charging",
                "sw.out = 20",
                "lamp.in > 0",
                "lamp charging",
                "lamp.set = 1",
            ]
            [parts]
            sun = { type = "solar_panel", output = 20 }
            sw = { type = "switch", on = 1 }
            bat = { type = "small_battery", charge = 0 }
            lamp = { type = "ceiling_light" }
        "#;
        let file = crate::CircuitFile::from_toml(source).unwrap();
        let mut sim = Simulation::new(&file.circuit, Catalog::vanilla()).unwrap();
        let results = |sim: &Simulation| -> Vec<Option<bool>> {
            file.checks.iter().map(|c| sim.check(c)).collect()
        };

        sim.settle(100).unwrap();
        let yes = Some(true);
        let no = Some(false);
        assert_eq!(results(&sim), [yes, yes, yes, yes, no, None, None]);

        sim.flip("sw");
        sim.settle(100).unwrap();
        assert_eq!(results(&sim), [no, yes, no, no, no, None, None]);
    }

    /// A medium battery storing 32 of the 40 rW it gets, with 30 rW of lights
    /// and `extra` on it.
    fn battery_under_load(charge: i64, extra: &[&str]) -> Simulation {
        let mut c = Circuit::new();
        generator(&mut c, "gen", 40);
        battery(&mut c, "bat", "medium_battery", charge);
        c.connect("gen.out1".parse().unwrap(), "bat.in".parse().unwrap())
            .unwrap();
        let mut from = "bat".to_owned();
        for (i, kind) in ["search_light"; 3].iter().chain(extra).enumerate() {
            let id = format!("light{i}");
            c.add_part(&id, *kind).unwrap();
            c.connect(Port::new(from, "out"), Port::new(&id, "in"))
                .unwrap();
            from = id;
        }
        settled(&c)
    }

    #[test]
    fn charging_means_storing_more_than_is_used() {
        let charging = "bat charging".parse().unwrap();
        for (extra, passes, change) in [
            (&[][..], true, 2.0),
            (&["ceiling_light"], false, 0.0),
            (&["ceiling_light", "ceiling_light"], false, -2.0),
        ] {
            let mut sim = battery_under_load(100, extra);
            let before = charge_seconds(&sim, "bat");
            assert_eq!(sim.check(&charging), Some(passes), "{change} rW");
            run(&mut sim, TICKS_PER_SECOND);
            assert_eq!(charge_seconds(&sim, "bat") - before, change);
        }
    }

    #[test]
    fn charging_judges_a_full_battery_as_if_it_had_room() {
        let charging = "bat charging".parse().unwrap();
        for (extra, passes) in [(&[][..], true), (&["ceiling_light"; 2], false)] {
            let mut sim = battery_under_load(9_000, extra);
            for _ in 0..3 * TICKS_PER_SECOND {
                assert_eq!(sim.check(&charging), Some(passes));
                sim.tick();
            }
        }
    }
}
