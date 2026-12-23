//! Checks that circuits from every release still open. The files in `released`
//! were written by those versions, each with its share code, so they never
//! change.

use std::collections::BTreeSet;

use wireyard_core::{Catalog, CircuitFile, Simulation, share};

const RELEASED: [(&str, &str); 2] = [
    (
        include_str!("released/0.4.wyc"),
        include_str!("released/0.4.txt"),
    ),
    (
        include_str!("released/0.5.wyc"),
        include_str!("released/0.5.txt"),
    ),
];

#[test]
fn circuits_from_every_release_open() {
    for (text, code) in RELEASED {
        let text = text.replace("\r\n", "\n");
        let mut file = CircuitFile::from_toml(&text).unwrap();
        assert_eq!(file.to_toml(), text);
        assert_eq!(share::decode(code).as_ref(), Ok(&file));

        file.drop_removed_ports(Catalog::vanilla());
        if let Err(problems) = Simulation::new(&file.circuit, Catalog::vanilla()) {
            panic!("{:?}: {problems:?}", file.name);
        }
    }
}

/// Without this, a part could be released, and then renamed, without anything
/// here noticing.
#[test]
fn everything_in_the_rules_is_in_a_released_circuit() {
    let mut used = BTreeSet::new();
    for (text, _) in RELEASED {
        let circuit = CircuitFile::from_toml(text).unwrap().circuit;
        for (_, part) in circuit.parts() {
            used.insert(part.kind.clone());
            used.extend(part.params.keys().map(|p| format!("{}.{p}", part.kind)));
        }
        for port in circuit.wires().iter().flat_map(|w| [&w.from, &w.to]) {
            let kind = &circuit.part(&port.part).unwrap().kind;
            used.insert(format!("{kind}.{}", port.port));
        }
    }
    for (kind, spec) in Catalog::vanilla().iter() {
        let ports = spec.inputs.iter().chain(&spec.outputs);
        let names = ports.chain(spec.params.keys());
        for name in names.map(|n| format!("{kind}.{n}")).chain([kind.into()]) {
            assert!(
                used.contains(&name),
                "{name} is new: add it to a circuit in tests/released named after the next version"
            );
        }
    }
}
