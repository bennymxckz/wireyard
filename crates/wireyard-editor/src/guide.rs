//! The steps to build a circuit in game, as the build guide shows them.

use serde::Serialize;
use wireyard_core::{Catalog, Port};

use crate::document::CircuitData;

#[derive(Debug, Serialize)]
pub struct GuideStep {
    part: String,
    column: usize,
    y: i32,
    wires: Vec<GuideWire>,
}

#[derive(Debug, Serialize)]
struct GuideWire {
    from: GuidePort,
    to: GuidePort,
}

/// A port, with its name as shown in game.
#[derive(Debug, Serialize)]
struct GuidePort {
    part: String,
    port: String,
    name: String,
}

/// The steps to build a circuit in game, with its parts `size` pixels square on
/// the map.
pub fn guide(circuit: CircuitData, size: i32) -> Result<Vec<GuideStep>, String> {
    let circuit = circuit.build().map_err(|e| e.to_string())?;
    let catalog = Catalog::vanilla();
    let port = |port: &Port| {
        let spec = circuit.part(&port.part).and_then(|p| catalog.get(&p.kind));
        GuidePort {
            part: port.part.clone(),
            port: port.port.clone(),
            name: spec.map_or(&*port.port, |s| s.label(&port.port)).to_owned(),
        }
    };
    let steps = wireyard_core::guide::steps(&circuit, catalog, size);
    Ok(steps
        .into_iter()
        .map(|step| GuideStep {
            wires: step
                .wires
                .iter()
                .map(|wire| GuideWire {
                    from: port(&wire.from),
                    to: port(&wire.to),
                })
                .collect(),
            part: step.part,
            column: step.column,
            y: step.y,
        })
        .collect())
}
