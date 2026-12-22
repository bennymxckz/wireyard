//! The MCP server that lets AI tools design and simulate circuits, both in
//! files and in the desktop app.

mod catalog;
pub mod live;
mod model;
mod projects;
mod server;

pub use self::server::Wireyard;
