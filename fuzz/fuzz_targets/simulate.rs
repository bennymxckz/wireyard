#![no_main]

use libfuzzer_sys::fuzz_target;
use wireyard_core::{Catalog, CircuitFile, Simulation};

fuzz_target!(|source: &str| {
    let Ok(file) = CircuitFile::from_toml(source) else {
        return;
    };
    if let Ok(mut sim) = Simulation::new(&file.circuit, Catalog::vanilla()) {
        for _ in 0..200 {
            sim.tick();
        }
    }
});
