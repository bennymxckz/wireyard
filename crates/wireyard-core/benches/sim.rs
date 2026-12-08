//! Generated circuits of about 10,000 parts, the size the performance targets
//! are set for.

#![allow(clippy::unwrap_used)]

use divan::Bencher;
use wireyard_core::{Catalog, Circuit, Port, Simulation};

fn main() {
    divan::main();
}

fn wire(circuit: &mut Circuit, from: &str, to: &str) {
    let (a, b) = (from.parse::<Port>(), to.parse::<Port>());
    circuit.connect(a.unwrap(), b.unwrap()).unwrap();
}

/// A generator feeding 5,000 branches in a row, each lighting one lamp.
fn chain() -> Circuit {
    let mut circuit = Circuit::new();
    circuit
        .add_part("gen", "test_generator")
        .unwrap()
        .set_param("output", 1_000_000);
    let mut feed = "gen.out1".to_owned();
    for i in 0..5_000 {
        circuit.add_part(format!("br{i}"), "branch").unwrap();
        circuit
            .add_part(format!("lamp{i}"), "ceiling_light")
            .unwrap();
        wire(&mut circuit, &feed, &format!("br{i}.in"));
        wire(
            &mut circuit,
            &format!("br{i}.branch"),
            &format!("lamp{i}.in"),
        );
        feed = format!("br{i}.out");
    }
    circuit
}

/// Eight levels of splitters, 6,561 lamps on the last level.
fn splitter_tree() -> Circuit {
    let mut circuit = Circuit::new();
    circuit
        .add_part("gen", "test_generator")
        .unwrap()
        .set_param("output", 1_000_000);
    let mut level = vec!["gen.out1".to_owned()];
    for depth in 0..8 {
        let mut next = Vec::new();
        for (i, feed) in level.iter().enumerate() {
            let id = format!("s{depth}_{i}");
            circuit.add_part(&id, "splitter").unwrap();
            wire(&mut circuit, feed, &format!("{id}.in"));
            next.extend((1..=3).map(|o| format!("{id}.out{o}")));
        }
        level = next;
    }
    for (i, feed) in level.iter().enumerate() {
        circuit
            .add_part(format!("lamp{i}"), "ceiling_light")
            .unwrap();
        wire(&mut circuit, feed, &format!("lamp{i}.in"));
    }
    circuit
}

/// 2,500 solar panels each charging a battery that runs a heater through a switch.
fn battery_bank() -> Circuit {
    let mut circuit = Circuit::new();
    for i in 0..2_500 {
        circuit
            .add_part(format!("sun{i}"), "test_generator")
            .unwrap();
        circuit
            .add_part(format!("bat{i}"), "large_battery")
            .unwrap()
            .set_param("charge", 1_000);
        circuit
            .add_part(format!("sw{i}"), "switch")
            .unwrap()
            .set_param("on", 1);
        circuit
            .add_part(format!("heat{i}"), "electric_heater")
            .unwrap();
        wire(&mut circuit, &format!("sun{i}.out1"), &format!("bat{i}.in"));
        wire(&mut circuit, &format!("bat{i}.out"), &format!("sw{i}.in"));
        wire(&mut circuit, &format!("sw{i}.out"), &format!("heat{i}.in"));
    }
    circuit
}

fn circuit(name: &str) -> Circuit {
    match name {
        "chain" => chain(),
        "splitter_tree" => splitter_tree(),
        "battery_bank" => battery_bank(),
        _ => unreachable!(),
    }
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
