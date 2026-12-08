#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use wireyard_core::Catalog;
use wireyard_core::catalog::Category;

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
            })
            .collect(),
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![catalog])
        .run(tauri::generate_context!())
        .expect("failed to start Wireyard");
}
