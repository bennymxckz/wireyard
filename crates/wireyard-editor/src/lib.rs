//! What the editor sends and shows. The desktop app and the web version both
//! use this, so they behave the same.

pub mod catalog;
pub mod document;
pub mod examples;
pub mod guide;
mod layout;
mod open;
pub mod snapshot;

pub use catalog::{CatalogInfo, catalog};
pub use document::{CircuitData, Document, Opened, open_code, open_file};
pub use examples::{Example, examples};
pub use guide::{GuideStep, guide};
pub use layout::{arrange, make_room};
pub use open::Open;
pub use snapshot::{Snapshot, flip, load, press, settle, step};
