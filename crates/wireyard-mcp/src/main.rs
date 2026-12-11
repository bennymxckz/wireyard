//! An MCP server, over stdio, that lets AI tools design and simulate circuits.
//!
//! ```text
//! wireyard-mcp [--dir <projects folder>]
//! ```
//!
//! Circuit files are read and written only inside the projects folder, which
//! defaults to the current directory.

mod model;
mod projects;
mod server;

use std::path::PathBuf;
use std::process::ExitCode;

use rmcp::ServiceExt;
use rmcp::transport::stdio;

use crate::projects::Projects;
use crate::server::Wireyard;

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let dir = match folder(std::env::args().skip(1)) {
        Ok(dir) => dir,
        Err(message) => {
            eprintln!("{message}\nusage: wireyard-mcp [--dir <projects folder>]");
            return ExitCode::FAILURE;
        }
    };
    let projects = match Projects::new(&dir) {
        Ok(projects) => projects,
        Err(e) => {
            eprintln!("{}: {e}", dir.display());
            return ExitCode::FAILURE;
        }
    };
    let served = match Wireyard::new(projects).serve(stdio()).await {
        Ok(service) => service.waiting().await.map(drop).map_err(|e| e.to_string()),
        Err(e) => Err(e.to_string()),
    };
    match served {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn folder(mut args: impl Iterator<Item = String>) -> Result<PathBuf, String> {
    match (args.next().as_deref(), args.next(), args.next()) {
        (None, _, _) => Ok(PathBuf::from(".")),
        (Some("--dir"), Some(dir), None) => Ok(PathBuf::from(dir)),
        (Some(arg), _, _) => Err(format!("unexpected argument `{arg}`")),
    }
}
