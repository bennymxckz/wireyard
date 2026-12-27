//! Live mode: an MCP server inside the desktop app, for the circuit open in
//! the editor.

mod bridge;
mod http;
mod tools;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use wireyard_core::edit::Edit;
pub use wireyard_editor::Open;

pub use self::bridge::{Bridge, Published};
pub use self::http::{Gate, Server};
pub use self::tools::{Tools, definitions};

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
    /// The layout should be tidied, keeping one the user made.
    Arrange,
}

pub type Notify = Arc<dyn Fn(Event) + Send + Sync>;
