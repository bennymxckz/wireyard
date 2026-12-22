//! Live mode: lets an AI tool work on the open circuit while the user watches.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex, PoisonError};

use tauri::{AppHandle, Emitter, State};
use wireyard_mcp::Wireyard;
use wireyard_mcp::live::{Published, Server, Session};

/// The running server, if live mode is on.
#[derive(Debug, Default)]
pub struct LiveMode(Mutex<Option<Published>>);

/// The app's data folder, as in `tauri.conf.json`.
const IDENTIFIER: &str = "io.github.bennymxckz.wireyard";

/// Where the server's port and token are written for `wireyard --mcp` to find.
fn endpoint() -> Option<PathBuf> {
    Some(dirs::data_local_dir()?.join(IDENTIFIER).join("live.json"))
}

#[tauri::command]
pub fn start_live(
    app: AppHandle,
    session: State<'_, Session>,
    live: State<'_, LiveMode>,
) -> Result<(), String> {
    let mut live = live.0.lock().unwrap_or_else(PoisonError::into_inner);
    *live = None;
    session.lock().revision = 0;
    let notify = Arc::new(move |event| {
        // Only fails while the window is closing.
        let _ = app.emit("live", event);
    });
    let path = endpoint().ok_or("there is no folder for app data")?;
    let server = Server::start(session.inner().clone(), notify).map_err(|e| e.to_string())?;
    *live = Some(Published::new(server, path).map_err(|e| e.to_string())?);
    Ok(())
}

#[tauri::command]
pub fn stop_live(session: State<'_, Session>, live: State<'_, LiveMode>) {
    *live.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
    session.lock().revision = 0;
}

/// The program an AI tool should start, with `--mcp`.
#[tauri::command]
pub fn live_program() -> Result<PathBuf, String> {
    // An AppImage runs from a temporary folder, but says where it really is.
    match std::env::var_os("APPIMAGE") {
        Some(path) => Ok(path.into()),
        None => std::env::current_exe().map_err(|e| e.to_string()),
    }
}

/// Runs as an MCP server over stdio instead of opening the editor.
pub fn serve(args: impl Iterator<Item = String>) -> ExitCode {
    let result = || {
        let folder = folder(args)?;
        let endpoint = endpoint().ok_or("there is no folder for app data")?;
        let server =
            Wireyard::new(&folder, endpoint).map_err(|e| format!("{}: {e}", folder.display()))?;
        server.run()
    };
    match result() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// The folder circuit files are kept in: `Wireyard` in the user's documents,
/// or the one given with `--dir`.
fn folder(mut args: impl Iterator<Item = String>) -> Result<PathBuf, String> {
    match (args.next().as_deref(), args.next(), args.next()) {
        (None, _, _) => dirs::document_dir()
            .or_else(dirs::home_dir)
            .map(|documents| documents.join("Wireyard"))
            .ok_or_else(|| "there is no documents folder; give one with --dir".to_owned()),
        (Some("--dir"), Some(folder), None) => Ok(folder.into()),
        _ => Err("usage: wireyard --mcp [--dir <folder>]".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_apps_own_data_folder() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(config["identifier"], IDENTIFIER);
    }

    #[test]
    fn takes_a_folder_for_circuit_files() {
        let folder = |args: &[&str]| folder(args.iter().map(|arg| (*arg).to_owned()));
        assert_eq!(folder(&["--dir", "circuits"]), Ok("circuits".into()));
        assert!(folder(&["--dir"]).is_err());
        assert!(folder(&["circuits"]).is_err());
    }
}
