#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod files;
mod live_mode;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::MutexGuard;

use tauri::webview::PageLoadEvent;
use tauri::{Manager, RunEvent, State};
use wireyard_core::layout::Size;
use wireyard_core::{Circuit, share};
use wireyard_editor::{
    CatalogInfo, CircuitData, Document, Example, GuideStep, Open, Opened, Snapshot,
};
use wireyard_mcp::live::Session;

use live_mode::LiveMode;

/// The example being looked at, which runs apart from the open circuit.
struct Viewed(Session);

fn running<'a>(example: bool, open: &'a Session, viewed: &'a Viewed) -> MutexGuard<'a, Open> {
    if example { &viewed.0 } else { open }.lock()
}

#[tauri::command]
fn catalog() -> CatalogInfo {
    wireyard_editor::catalog()
}

#[tauri::command]
fn load(
    circuit: CircuitData,
    revision: u64,
    fresh: bool,
    example: bool,
    session: State<'_, Session>,
    viewed: State<'_, Viewed>,
) -> Result<Snapshot, Vec<String>> {
    let mut open = running(example, &session, &viewed);
    wireyard_editor::load(&mut open, circuit, revision, fresh)
}

#[tauri::command]
fn step(
    ticks: u32,
    example: bool,
    session: State<'_, Session>,
    viewed: State<'_, Viewed>,
) -> Snapshot {
    wireyard_editor::step(&mut running(example, &session, &viewed), ticks)
}

#[tauri::command]
fn settle(example: bool, session: State<'_, Session>, viewed: State<'_, Viewed>) -> Snapshot {
    wireyard_editor::settle(&mut running(example, &session, &viewed))
}

#[tauri::command]
fn press(
    part: String,
    example: bool,
    session: State<'_, Session>,
    viewed: State<'_, Viewed>,
) -> Snapshot {
    wireyard_editor::press(&mut running(example, &session, &viewed), &part)
}

#[tauri::command]
fn flip(
    part: String,
    example: bool,
    session: State<'_, Session>,
    viewed: State<'_, Viewed>,
) -> Snapshot {
    wireyard_editor::flip(&mut running(example, &session, &viewed), &part)
}

#[tauri::command]
fn arrange(
    circuit: CircuitData,
    positions: BTreeMap<String, [i32; 2]>,
    sizes: BTreeMap<String, Size>,
    all: bool,
) -> Result<BTreeMap<String, [i32; 2]>, String> {
    wireyard_editor::arrange(circuit, positions, &sizes, all)
}

#[tauri::command]
fn make_room(
    circuit: CircuitData,
    positions: BTreeMap<String, [i32; 2]>,
    before: BTreeMap<String, Size>,
    after: BTreeMap<String, Size>,
) -> Result<BTreeMap<String, [i32; 2]>, String> {
    wireyard_editor::make_room(circuit, positions, &before, &after)
}

#[tauri::command]
fn guide(circuit: CircuitData, size: i32) -> Result<Vec<GuideStep>, String> {
    wireyard_editor::guide(circuit, size)
}

#[tauri::command]
fn examples(size: i32) -> Result<Vec<Example>, String> {
    wireyard_editor::examples(size)
}

#[tauri::command]
fn open_circuit(path: PathBuf) -> Result<Opened, String> {
    files::open(&path)
}

#[tauri::command]
fn save_circuit(path: PathBuf, document: Document) -> Result<(), String> {
    files::save(&path, document)
}

#[tauri::command]
fn share_circuit(document: Document) -> Result<String, String> {
    Ok(share::encode(&document.into_file()?))
}

#[tauri::command]
fn open_code(code: &str) -> Result<Opened, String> {
    wireyard_editor::open_code(code)
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--mcp") {
        return live_mode::serve(args);
    }
    let empty = || {
        let open = Open::new(Circuit::new(), Vec::new()).expect("an empty circuit is valid");
        Session::new(open)
    };
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(empty())
        .manage(Viewed(empty()))
        .manage(LiveMode::default())
        .on_page_load(|webview, payload| {
            // Reloading the page empties the canvas and forgets that live mode was on.
            if let PageLoadEvent::Started = payload.event() {
                live_mode::stop_live(webview.state(), webview.state());
            }
        })
        .invoke_handler(tauri::generate_handler![
            catalog,
            load,
            step,
            settle,
            press,
            flip,
            arrange,
            make_room,
            guide,
            examples,
            open_circuit,
            save_circuit,
            share_circuit,
            open_code,
            live_mode::start_live,
            live_mode::stop_live,
            live_mode::live_program
        ])
        .build(tauri::generate_context!())
        .expect("failed to start Wireyard")
        .run(|app, event| {
            // The process ends without dropping its state.
            if let RunEvent::Exit = event {
                live_mode::stop_live(app.state(), app.state());
            }
        });
    ExitCode::SUCCESS
}
