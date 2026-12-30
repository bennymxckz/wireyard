//! The parts as the editor lists them.

use std::collections::BTreeMap;

use serde::Serialize;
use wireyard_core::Catalog;
use wireyard_core::catalog::{BatterySpec, Behavior, Category, Confidence, ParamSpec};

#[derive(Debug, Serialize)]
pub struct CatalogInfo {
    ruleset: String,
    parts: Vec<PartInfo>,
}

#[derive(Debug, Serialize)]
pub struct PartInfo {
    kind: String,
    name: String,
    category: Category,
    unlisted: bool,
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
pub enum Control {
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

pub fn catalog() -> CatalogInfo {
    let catalog = Catalog::vanilla();
    CatalogInfo {
        ruleset: catalog.ruleset().to_owned(),
        parts: catalog
            .iter()
            .map(|(kind, spec)| PartInfo {
                kind: kind.to_owned(),
                name: spec.name.clone(),
                category: spec.category,
                unlisted: spec.unlisted,
                inputs: spec.inputs.clone(),
                outputs: spec.outputs.clone(),
                consumption: spec.consumption,
                params: spec.params.clone(),
                battery: spec.battery,
                control: match spec.behavior {
                    Behavior::Button => Some(Control::Button),
                    Behavior::Switch
                    | Behavior::FuelGenerator
                    | Behavior::Appliance
                    | Behavior::Conveyor
                    | Behavior::FluidSwitch => Some(Control::Switch),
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
