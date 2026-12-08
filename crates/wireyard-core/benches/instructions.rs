//! Instruction counts under Callgrind, which stay stable on shared CI runners.
//! CI fails a pull request that makes any of these more than 10% slower.

#![allow(clippy::unwrap_used)]

mod circuits;

use std::hint::black_box;

use circuits::circuit;
use gungraun::prelude::*;
use wireyard_core::{Catalog, Circuit, Simulation};

fn loaded(name: &str) -> Simulation {
    Simulation::new(&circuit(name), Catalog::vanilla()).unwrap()
}

fn settled(name: &str) -> Simulation {
    let mut sim = loaded(name);
    let _ = sim.settle(10_000);
    sim
}

#[library_benchmark]
#[benches::circuits(args = ["chain", "splitter_tree", "battery_bank"], setup = circuit)]
fn load(circuit: Circuit) -> Simulation {
    Simulation::new(black_box(&circuit), Catalog::vanilla()).unwrap()
}

#[library_benchmark]
#[benches::circuits(args = ["chain", "splitter_tree", "battery_bank"], setup = loaded)]
fn settle(mut sim: Simulation) -> Simulation {
    black_box(sim.settle(10_000).unwrap());
    sim
}

#[library_benchmark]
#[benches::circuits(args = ["battery_bank"], setup = settled)]
fn run_one_second(mut sim: Simulation) -> Simulation {
    for _ in 0..10 {
        sim.tick();
    }
    sim
}

library_benchmark_group!(name = engine, benchmarks = [load, settle, run_one_second]);

fn main() {
    main!(library_benchmark_groups = engine);
}
