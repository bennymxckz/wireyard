//! What an AI tool can look up about parts.

use std::collections::BTreeMap;

use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};
use wireyard_core::Catalog;
use wireyard_core::catalog::PartSpec;

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListParts {
    /// Only parts in this category: `source`, `distribution`, `logic` or `consumer`.
    pub category: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct PartList {
    /// The ruleset to write in a circuit's `rules` field.
    pub ruleset: String,
    pub parts: Vec<PartSummary>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct PartSummary {
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    pub category: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    /// rW the part uses, and needs at its input to switch on.
    pub consumption: u32,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DescribePart {
    /// The part type, e.g. `branch`.
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct PartDetail {
    #[serde(flatten)]
    pub summary: PartSummary,
    /// Inputs that only carry a control signal, so power there never drains a battery.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub controls: Vec<String>,
    /// Settings a circuit can give the part, with their defaults and limits.
    /// One without a default must be set.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub params: BTreeMap<String, Param>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub battery: Option<Battery>,
    /// `verified` (checked in game), `sourced` (from patch notes or a good
    /// reference) or `unverified`.
    pub confidence: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Param {
    pub default: Option<i64>,
    pub min: Option<i64>,
    pub max: Option<i64>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Battery {
    /// rW given out while it holds charge.
    pub output: u32,
    /// Charge held when full, in rW·min.
    pub capacity: u32,
}

pub fn list(args: &ListParts) -> PartList {
    let catalog = Catalog::vanilla();
    let parts = catalog
        .iter()
        .filter(|(_, spec)| !spec.unlisted)
        .filter(|(_, spec)| {
            args.category
                .as_deref()
                .is_none_or(|c| c == name(&spec.category))
        })
        .map(|(kind, spec)| summary(kind, spec))
        .collect();
    PartList {
        ruleset: catalog.ruleset().to_owned(),
        parts,
    }
}

pub fn describe(args: &DescribePart) -> Result<PartDetail, String> {
    let spec = Catalog::vanilla()
        .get(&args.kind)
        .ok_or_else(|| format!("there is no part type `{}`", args.kind))?;
    Ok(PartDetail {
        summary: summary(&args.kind, spec),
        controls: spec.controls.clone(),
        params: spec
            .params
            .iter()
            .map(|(name, p)| {
                let param = Param {
                    default: p.default,
                    min: p.min,
                    max: p.max,
                };
                (name.clone(), param)
            })
            .collect(),
        battery: spec.battery.map(|b| Battery {
            output: b.output,
            capacity: b.capacity,
        }),
        confidence: name(&spec.confidence),
        source: spec.source.clone(),
        notes: spec.notes.clone(),
    })
}

fn summary(kind: &str, spec: &PartSpec) -> PartSummary {
    PartSummary {
        kind: kind.to_owned(),
        name: spec.name.clone(),
        category: name(&spec.category),
        inputs: spec.inputs.clone(),
        outputs: spec.outputs.clone(),
        consumption: spec.consumption,
    }
}

/// The snake_case name serde gives a unit enum variant.
fn name<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_lists_parts_that_players_can_get() {
        let list = list(&ListParts { category: None });
        assert!(list.parts.iter().any(|p| p.kind == "splitter"));
        assert!(!list.parts.iter().any(|p| p.kind == "cable_tunnel"));
    }
}
