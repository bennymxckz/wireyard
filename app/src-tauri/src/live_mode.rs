//! Live mode: lets an AI tool work on the open circuit while the user watches.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::{Arc, Mutex, PoisonError};

use tauri::{AppHandle, Emitter, State};
use wireyard_mcp::live::{Bridge, Published, Server, Session};

/// The running server, if live mode is on.
#[derive(Debug, Default)]
pub struct LiveMode(Mutex<Option<Published>>);

/// The app's data folder, as in `tauri.conf.json`.
const IDENTIFIER: &str = "io.github.bennymxckz.wireyard";

/// Where the server's port and token are written for the bridge to find.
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

/// The program an AI tool should start, with `--mcp`, to reach live mode.
#[tauri::command]
pub fn live_program() -> Result<PathBuf, String> {
    // An AppImage runs from a temporary folder, but says where it really is.
    match std::env::var_os("APPIMAGE") {
        Some(path) => Ok(path.into()),
        None => std::env::current_exe().map_err(|e| e.to_string()),
    }
}

/// Runs as the bridge instead of opening the editor.
pub fn bridge() -> ExitCode {
    let result = match endpoint() {
        Some(path) => Bridge::new(path).run(),
        None => Err("there is no folder for app data".to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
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
}
