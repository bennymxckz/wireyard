//! The MCP tools.

use std::collections::BTreeMap;
use std::fs;
use std::sync::Arc;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::schemars::{self, JsonSchema};
use rmcp::{Json, ServerHandler, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};
use wireyard_core::catalog::PartSpec;
use wireyard_core::{Catalog, layout};

use crate::model::{self, Action, Run, State};
use crate::projects::Projects;

#[derive(Debug, Clone)]
pub struct Wireyard {
    projects: Arc<Projects>,
    tool_router: ToolRouter<Self>,
}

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

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CheckCircuit {
    /// The circuit as `.wyc` TOML.
    pub circuit: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct Simulate {
    /// The circuit as `.wyc` TOML.
    pub circuit: String,
    /// How long to run after the circuit settles, in seconds (at most 600).
    pub seconds: f64,
    #[serde(default)]
    pub actions: Vec<Action>,
    /// Parts or `part.port` outputs to report changes for. All of them if left out.
    pub watch: Option<Vec<String>>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct CircuitList {
    /// The projects folder, which paths are relative to.
    pub folder: String,
    pub circuits: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct OpenCircuit {
    /// Path of a `.wyc` file, relative to the projects folder.
    pub path: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Opened {
    pub path: String,
    /// The circuit as `.wyc` TOML.
    pub circuit: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SaveCircuit {
    /// Path of a `.wyc` file, relative to the projects folder. Missing folders
    /// are created.
    pub path: String,
    /// The circuit as `.wyc` TOML. It is checked before it is written.
    pub circuit: String,
    /// Replace the file if it already exists.
    #[serde(default)]
    pub overwrite: bool,
    /// Lay out every part again, ignoring any `[layout]` in the circuit.
    /// Parts without a position are always laid out.
    #[serde(default)]
    pub tidy: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Saved {
    pub path: String,
    pub parts: usize,
    pub wires: usize,
}

#[tool_router]
impl Wireyard {
    pub fn new(projects: Projects) -> Wireyard {
        Wireyard {
            projects: Arc::new(projects),
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "List the parts a circuit can use, with their ports and power use.")]
    fn list_parts(&self, Parameters(args): Parameters<ListParts>) -> Json<PartList> {
        let catalog = Catalog::vanilla();
        let parts = catalog
            .iter()
            .filter(|(_, spec)| {
                args.category
                    .as_deref()
                    .is_none_or(|c| c == name(&spec.category))
            })
            .map(|(kind, spec)| summary(kind, spec))
            .collect();
        Json(PartList {
            ruleset: catalog.ruleset().to_owned(),
            parts,
        })
    }

    #[tool(
        description = "Describe one part in full: its params, battery numbers, how sure the rules are, and notes on how it behaves in game."
    )]
    fn describe_part(
        &self,
        Parameters(args): Parameters<DescribePart>,
    ) -> Result<Json<PartDetail>, String> {
        let spec = Catalog::vanilla()
            .get(&args.kind)
            .ok_or_else(|| format!("there is no part type `{}`", args.kind))?;
        Ok(Json(PartDetail {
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
        }))
    }

    #[tool(
        description = "Check a circuit and power it up. Returns every problem if it is invalid, otherwise the power on every port once it settles, with warnings about likely mistakes and the result of each of its checks."
    )]
    fn check_circuit(
        &self,
        Parameters(args): Parameters<CheckCircuit>,
    ) -> Result<Json<State>, String> {
        let catalog = Catalog::vanilla();
        let file = model::parse(&args.circuit, catalog)?;
        model::settle(&file, catalog).map(Json)
    }

    #[tool(
        description = "Run a circuit over time, pressing buttons and changing settings at given times, and report every change. Time moves in 0.1 s ticks, as in game."
    )]
    fn simulate(&self, Parameters(args): Parameters<Simulate>) -> Result<Json<Run>, String> {
        let catalog = Catalog::vanilla();
        let file = model::parse(&args.circuit, catalog)?;
        model::simulate(
            &file,
            catalog,
            args.seconds,
            &args.actions,
            args.watch.as_deref(),
        )
        .map(Json)
    }

    #[tool(description = "List the .wyc circuit files in the projects folder.")]
    fn list_circuits(&self) -> Json<CircuitList> {
        Json(CircuitList {
            folder: self.projects.shown().display().to_string(),
            circuits: self.projects.list(),
        })
    }

    #[tool(description = "Read a .wyc circuit file from the projects folder.")]
    fn open_circuit(
        &self,
        Parameters(args): Parameters<OpenCircuit>,
    ) -> Result<Json<Opened>, String> {
        let file = self.projects.resolve(&args.path)?;
        let circuit = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", args.path))?;
        Ok(Json(Opened {
            path: args.path,
            circuit,
        }))
    }

    #[tool(
        description = "Check a circuit and save it as a .wyc file in the projects folder, where the desktop app can open it. Parts without a position are laid out so power reads left to right; leave `[layout]` out unless keeping positions the user chose."
    )]
    fn save_circuit(
        &self,
        Parameters(args): Parameters<SaveCircuit>,
    ) -> Result<Json<Saved>, String> {
        let file = self.projects.resolve(&args.path)?;
        let mut parsed = model::parse(&args.circuit, Catalog::vanilla())?;
        if file.exists() && !args.overwrite {
            return Err(format!(
                "{} already exists; set `overwrite` to replace it",
                args.path
            ));
        }
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", args.path))?;
        }
        layout::arrange(
            &parsed.circuit,
            Catalog::vanilla(),
            &mut parsed.layout,
            &BTreeMap::new(),
            args.tidy,
        );
        fs::write(&file, parsed.to_toml()).map_err(|e| format!("{}: {e}", args.path))?;
        Ok(Json(Saved {
            path: args.path,
            parts: parsed.circuit.parts().count(),
            wires: parsed.circuit.wires().len(),
        }))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Wireyard {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(
                Implementation::new("wireyard", env!("CARGO_PKG_VERSION")).with_title("Wireyard"),
            )
            .with_instructions(instructions(Catalog::vanilla().ruleset()))
    }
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

fn instructions(ruleset: &str) -> String {
    format!(
        r#"Wireyard simulates the electricity system of the game Rust, tick by tick, using rules checked against the game.

Circuits are TOML in the `.wyc` format. Every port is written `part.port`; each output takes one wire and each input takes one wire.

    format = 1
    rules = "{ruleset}"
    name = "Porch light"
    wires = [
        "sun.out -> br.in",
        "br.branch -> light.in",
        "br.out -> bat.in",
    ]

    [parts]
    sun = {{ type = "solar_panel" }}
    br = {{ type = "branch", amount = 1 }}
    light = {{ type = "simple_light" }}
    bat = {{ type = "small_battery", charge = 0 }}

An optional `checks` list says what should be true, and is tested whenever the circuit runs: `checks = ["light on", "bat charging", "br.out >= 10"]`. It goes above `[parts]`.

Power is in rW, battery charge in rW·min, and time in seconds. A part only switches on when its input reaches its consumption.

Use list_parts and describe_part to find parts and their ports, check_circuit to validate a design and see where it settles, and simulate to test it over time. save_circuit writes it to the projects folder, where the user can open it in the Wireyard desktop app."#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_in_the_instructions_is_a_valid_circuit() {
        let text = instructions(Catalog::vanilla().ruleset());
        let example: String = text
            .lines()
            .filter_map(|line| line.strip_prefix("    "))
            .collect::<Vec<_>>()
            .join("\n");
        let file = model::parse(&example, Catalog::vanilla()).unwrap();
        let state = model::settle(&file, Catalog::vanilla()).unwrap();
        assert_eq!(state.parts["light"].on, Some(true));
    }
}
