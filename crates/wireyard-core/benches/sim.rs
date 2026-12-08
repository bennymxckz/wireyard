//! Wall-clock benchmarks for local profiling.

#![allow(clippy::unwrap_used)]

mod circuits;

use circuits::circuit;
use divan::Bencher;
use wireyard_core::{Catalog, Simulation};

fn main() {
    divan::main();
}

#[divan::bench(args = ["chain", "splitter_tree", "battery_bank"])]
fn load(bencher: Bencher, name: &str) {
    let circuit = circuit(name);
    bencher.bench(|| Simulation::new(&circuit, Catalog::vanilla()).unwrap());
}

#[divan::bench(args = ["chain", "splitter_tree", "battery_bank"])]
fn settle(bencher: Bencher, name: &str) {
    let sim = Simulation::new(&circuit(name), Catalog::vanilla()).unwrap();
    bencher
        .with_inputs(|| sim.clone())
        .bench_local_values(|mut sim| sim.settle(10_000).unwrap());
}

/// One second of game time once the circuit has settled. Batteries keep
/// charging and draining, so the bank never goes quiet.
#[divan::bench(args = ["splitter_tree", "battery_bank"])]
fn run_one_second(bencher: Bencher, name: &str) {
    let mut sim = Simulation::new(&circuit(name), Catalog::vanilla()).unwrap();
    let _ = sim.settle(10_000);
    bencher
        .with_inputs(|| sim.clone())
        .bench_local_values(|mut sim| {
            for _ in 0..10 {
                sim.tick();
            }
            sim
        });
}
