//! Live mode: an MCP server inside the desktop app, for the circuit open in
//! the editor.

mod bridge;
mod http;
mod tools;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use wireyard_core::circuit::CircuitError;
use wireyard_core::edit::Edit;
use wireyard_core::{Catalog, Check, Circuit, CircuitFile, Simulation};

pub use self::bridge::{Bridge, Published};
pub use self::http::{Gate, Server};
pub use self::tools::{Tools, definitions};

/// The circuit open in the editor and its running simulation.
#[derive(Debug)]
pub struct Open {
    pub circuit: Circuit,
    pub checks: Vec<Check>,
    pub sim: Simulation,
    /// Counts the edits made by AI tools. The editor says which one it has
    /// caught up with, so it can't undo a newer one by accident.
    pub revision: u64,
}

impl Open {
    pub fn new(circuit: Circuit, checks: Vec<Check>) -> Result<Open, Vec<CircuitError>> {
        let sim = Simulation::new(&circuit, Catalog::vanilla())?;
        Ok(Open {
            circuit,
            checks,
            sim,
            revision: 0,
        })
    }

    /// Swaps in a changed circuit. Power carries over, so only the parts
    /// affected by the change notice.
    pub fn replace(
        &mut self,
        circuit: Circuit,
        checks: Vec<Check>,
    ) -> Result<(), Vec<CircuitError>> {
        let mut next = Open::new(circuit, checks)?;
        next.sim.carry_over(&self.sim);
        next.revision = self.revision;
        *self = next;
        Ok(())
    }

    /// The circuit as a file, without the editor's layout.
    pub fn file(&self) -> CircuitFile {
        CircuitFile {
            name: None,
            rules: Catalog::vanilla().ruleset().to_owned(),
            circuit: self.circuit.clone(),
            checks: self.checks.clone(),
            layout: Default::default(),
        }
    }
}

/// Shared by the editor and the server, so both work on the same circuit.
#[derive(Debug, Clone)]
pub struct Session(Arc<Mutex<Open>>);

impl Session {
    pub fn new(open: Open) -> Session {
        Session(Arc::new(Mutex::new(open)))
    }

    /// Everything that changes an [`Open`] swaps in a finished value, so one
    /// left behind by a panic is still whole.
    pub fn lock(&self) -> MutexGuard<'_, Open> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What the editor needs to know about, sent as it happens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// An AI tool made its first request.
    Connected,
    /// The circuit changed. The editor makes the same changes to its canvas.
    Edited {
        edits: Vec<Edit>,
        summary: String,
        revision: u64,
    },
    /// The simulation moved on, or a part was used by hand.
    Stepped,
    /// Every part should be laid out again.
    Arrange,
}

pub type Notify = Arc<dyn Fn(Event) + Send + Sync>;
