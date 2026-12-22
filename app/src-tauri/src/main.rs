#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod document;
mod live;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use tauri::State;
use wireyard_core::Catalog;
use wireyard_core::catalog::{BatterySpec, Behavior, Category, Confidence, ParamSpec};

use document::{CircuitData, Document};
use live::{Live, Snapshot};

/// The circuit open in the editor, once one has loaded.
type Session = Mutex<Option<Live>>;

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
/// version, so only the parts affected by the edit change.
#[tauri::command]
fn load(circuit: CircuitData, live: State<'_, Session>) -> Result<Snapshot, Vec<String>> {
    let mut live = live
        .lock()
        .map_err(|_| vec!["simulation state is poisoned".to_owned()])?;
    let next = Live::new(circuit, Catalog::vanilla(), live.as_ref())?;
    let snapshot = next.snapshot();
    *live = Some(next);
    Ok(snapshot)
}

#[tauri::command]
fn step(ticks: u32, live: State<'_, Session>) -> Option<Snapshot> {
    let mut live = live.lock().ok()?;
    let live = live.as_mut()?;
    for _ in 0..ticks {
        live.sim.tick();
    }
    Some(live.snapshot())
}

#[tauri::command]
fn settle(live: State<'_, Session>) -> Option<Snapshot> {
    let mut live = live.lock().ok()?;
    let live = live.as_mut()?;
    // A circuit that never settles still gets a snapshot; `settled` says which.
    let _ = live.sim.settle(SETTLE_LIMIT);
    Some(live.snapshot())
}

/// Presses a button. A press while it's still down from the last one does nothing.
#[tauri::command]
fn press(part: String, live: State<'_, Session>) -> Option<Snapshot> {
    let mut live = live.lock().ok()?;
    let live = live.as_mut()?;
    live.sim.press(&part);
    Some(live.snapshot())
}

/// Flips a switch, as a player does in game.
#[tauri::command]
fn flip(part: String, live: State<'_, Session>) -> Option<Snapshot> {
    let mut live = live.lock().ok()?;
    let live = live.as_mut()?;
    live.sim.flip(&part);
    Some(live.snapshot())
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

#[tauri::command]
fn open_circuit(path: PathBuf) -> Result<Document, String> {
    document::open(&path)
}

#[tauri::command]
fn save_circuit(path: PathBuf, document: Document) -> Result<(), String> {
    document::save(&path, document, Catalog::vanilla().ruleset())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Session::new(None))
        .invoke_handler(tauri::generate_handler![
            catalog,
            load,
            step,
            settle,
            press,
            flip,
            arrange,
            open_circuit,
            save_circuit
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Wireyard");
}
