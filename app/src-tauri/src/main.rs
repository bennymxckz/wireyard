#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod document;
mod live_mode;
mod snapshot;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use serde::Serialize;
use tauri::webview::PageLoadEvent;
use tauri::{Manager, RunEvent, State};
use wireyard_core::catalog::{BatterySpec, Behavior, Category, Confidence, ParamSpec};
use wireyard_core::{Catalog, Circuit, Port};
use wireyard_mcp::live::{Open, Session};

use document::{CircuitData, Document};
use live_mode::LiveMode;
use snapshot::Snapshot;

/// Settling gives up after this many ticks (100 s in game).
const SETTLE_LIMIT: u64 = 1_000;

#[derive(Debug, Serialize)]
struct CatalogInfo {
    ruleset: String,
    parts: Vec<PartInfo>,
}

#[derive(Debug, Serialize)]
struct PartInfo {
    kind: String,
    name: String,
    category: Category,
    inputs: Vec<String>,
    outputs: Vec<String>,
    consumption: u32,
    params: BTreeMap<String, ParamSpec>,
    battery: Option<BatterySpec>,
    /// What a player can do to the part by hand, if anything.
    control: Option<Control>,
    confidence: Confidence,
    source: Option<String>,
    notes: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum Control {
    Button,
    Switch,
    Shake,
    Detect,
    Stand,
    Change,
    Hit,
    Ring,
    Target,
}

#[tauri::command]
fn catalog() -> CatalogInfo {
    let catalog = Catalog::vanilla();
    CatalogInfo {
        ruleset: catalog.ruleset().to_owned(),
        parts: catalog
            .iter()
            .map(|(kind, spec)| PartInfo {
                kind: kind.to_owned(),
                name: spec.name.clone(),
                category: spec.category,
                inputs: spec.inputs.clone(),
                outputs: spec.outputs.clone(),
                consumption: spec.consumption,
                params: spec.params.clone(),
                battery: spec.battery,
                control: match spec.behavior {
                    Behavior::Button => Some(Control::Button),
                    Behavior::Switch | Behavior::FuelGenerator => Some(Control::Switch),
                    Behavior::Seismic => Some(Control::Shake),
                    Behavior::Detector => Some(Control::Detect),
                    Behavior::PressurePad => Some(Control::Stand),
                    Behavior::StorageMonitor => Some(Control::Change),
                    Behavior::ReactiveTarget => Some(Control::Hit),
                    Behavior::Clock => Some(Control::Ring),
                    Behavior::AutoTurret | Behavior::SamSite => Some(Control::Target),
                    _ => None,
                },
                confidence: spec.confidence,
                source: spec.source.clone(),
                notes: spec.notes.clone(),
            })
            .collect(),
    }
}

/// Replaces the circuit being simulated. Power carries over from the previous
/// version, so only the parts affected by the edit change. `revision` is the
/// last AI edit the circuit includes.
#[tauri::command]
fn load(
    circuit: CircuitData,
    revision: u64,
    session: State<'_, Session>,
) -> Result<Snapshot, Vec<String>> {
    let mut open = session.lock();
    snapshot::load(&mut open, circuit, revision)?;
    Ok(Snapshot::from(&*open))
}

#[tauri::command]
fn step(ticks: u32, session: State<'_, Session>) -> Snapshot {
    let mut open = session.lock();
    for _ in 0..ticks {
        open.sim.tick();
    }
    Snapshot::from(&*open)
}

#[tauri::command]
fn settle(session: State<'_, Session>) -> Snapshot {
    let mut open = session.lock();
    // A circuit that never settles still gets a snapshot; `settled` says which.
    let _ = open.sim.settle(SETTLE_LIMIT);
    Snapshot::from(&*open)
}

/// Presses a button. A press while it's still down from the last one does nothing.
#[tauri::command]
fn press(part: String, session: State<'_, Session>) -> Snapshot {
    let mut open = session.lock();
    open.sim.press(&part);
    Snapshot::from(&*open)
}

/// Flips a switch, as a player does in game.
#[tauri::command]
fn flip(part: String, session: State<'_, Session>) -> Snapshot {
    let mut open = session.lock();
    open.sim.flip(&part);
    Snapshot::from(&*open)
}

/// Lays out parts so power reads left to right, spacing them by their size as
/// drawn. With `all`, every part moves; otherwise only parts missing from
/// `positions` are placed.
#[tauri::command]
fn arrange(
    circuit: CircuitData,
    mut positions: BTreeMap<String, [i32; 2]>,
    sizes: BTreeMap<String, [i32; 2]>,
    all: bool,
) -> Result<BTreeMap<String, [i32; 2]>, String> {
    let circuit = circuit.build().map_err(|e| e.to_string())?;
    wireyard_core::layout::arrange(&circuit, Catalog::vanilla(), &mut positions, &sizes, all);
    Ok(positions)
}

#[derive(Debug, Serialize)]
struct GuideStep {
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
    name: String,
}

/// The steps to build a circuit in game, with its parts `size` pixels square on
/// the map.
#[tauri::command]
fn guide(circuit: CircuitData, size: i32) -> Result<Vec<GuideStep>, String> {
    let circuit = circuit.build().map_err(|e| e.to_string())?;
    let catalog = Catalog::vanilla();
    let port = |port: &Port| {
        let spec = circuit.part(&port.part).and_then(|p| catalog.get(&p.kind));
        GuidePort {
            part: port.part.clone(),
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

#[tauri::command]
fn open_circuit(path: PathBuf) -> Result<Document, String> {
    document::open(&path)
}

#[tauri::command]
fn save_circuit(path: PathBuf, document: Document) -> Result<(), String> {
    document::save(&path, document, Catalog::vanilla().ruleset())
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--mcp") {
        return live_mode::serve(args);
    }
    let open = Open::new(Circuit::new(), Vec::new()).expect("an empty circuit is valid");
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(Session::new(open))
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
            guide,
            open_circuit,
            save_circuit,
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
