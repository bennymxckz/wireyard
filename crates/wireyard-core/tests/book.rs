//! Every circuit in the book must load and settle, so the docs can't drift
//! from the engine.

use std::fs;
use std::path::Path;

use wireyard_core::{Catalog, CircuitFile, Simulation};

fn circuits(markdown: &str) -> Vec<&str> {
    markdown
        .split("```toml\n")
        .skip(1)
        .filter_map(|block| block.split_once("```").map(|(code, _)| code))
        .filter(|code| code.starts_with("format = "))
        .collect()
}

#[test]
fn book_circuits_run() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../book/src");
    let mut checked = 0;
    for entry in fs::read_dir(src).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "md") {
            continue;
        }
        let markdown = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        for code in circuits(&markdown) {
            let file =
                CircuitFile::from_toml(code).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let mut sim = Simulation::new(&file.circuit, Catalog::vanilla())
                .unwrap_or_else(|e| panic!("{}: {e:?}", path.display()));
            sim.settle(1_000).unwrap();
            checked += 1;
        }
    }
    assert!(checked > 0, "no circuits found in the book");
}

#[test]
fn power_example_matches_its_description() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../book/src/power.md");
    let markdown = fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    let file = CircuitFile::from_toml(circuits(&markdown)[0]).unwrap();
    let mut sim = Simulation::new(&file.circuit, Catalog::vanilla()).unwrap();
    sim.settle(1_000).unwrap();

    let input = |port: &str| sim.input(&port.parse().unwrap()).unwrap();
    assert_eq!(input("furnace.in"), 3);
    assert_eq!(input("light.in"), 17);
    assert_eq!(input("heater.in"), 15);
    assert_eq!(sim.is_on("furnace"), Some(true));
    assert_eq!(sim.is_on("heater"), Some(true));
}
