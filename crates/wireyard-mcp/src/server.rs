//! The server an AI tool talks to over stdio.
//!
//! It works on text and files by itself, and passes the tools for the open
//! circuit on to the app.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::tool::ToolCallContext;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, ErrorData, Implementation, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
};
use rmcp::schemars::{self, JsonSchema};
use rmcp::service::RequestContext;
use rmcp::{Json, RoleServer, ServerHandler, ServiceExt, tool, tool_router};
use serde::{Deserialize, Serialize};
use wireyard_core::{Catalog, layout};

use crate::catalog::{self, DescribePart, ListParts, PartDetail, PartList};
use crate::live::{self, Bridge};
use crate::model::{self, Action, Run, State};
use crate::projects::Projects;

#[derive(Debug, Clone)]
pub struct Wireyard {
    projects: Arc<Projects>,
    app: Bridge,
    tool_router: ToolRouter<Self>,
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
pub struct FileList {
    /// The projects folder, which paths are relative to.
    pub folder: String,
    pub files: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ReadFile {
    /// Path of a `.wyc` file, relative to the projects folder.
    pub path: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct FileContents {
    pub path: String,
    /// The circuit as `.wyc` TOML.
    pub circuit: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SaveFile {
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
    /// Circuit files are read and written only inside `folder`. `endpoint` is
    /// the file the app writes when live mode is turned on.
    pub fn new(folder: &Path, endpoint: PathBuf) -> io::Result<Wireyard> {
        Ok(Wireyard {
            projects: Arc::new(Projects::new(folder)?),
            app: Bridge::new(endpoint),
            tool_router: Self::tool_router(),
        })
    }

    /// Serves one AI tool over stdio until it hangs up.
    pub fn run(self) -> Result<(), String> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| e.to_string())?;
        runtime.block_on(async {
            let service = self
                .serve(rmcp::transport::stdio())
                .await
                .map_err(|e| e.to_string())?;
            service.waiting().await.map(drop).map_err(|e| e.to_string())
        })
    }

    fn tools(&self) -> Vec<Tool> {
        let mut tools = self.tool_router.list_all();
        tools.extend(live::definitions());
        tools
    }

    #[tool(description = "List the parts a circuit can use, with their ports and power use.")]
    fn list_parts(&self, Parameters(args): Parameters<ListParts>) -> Json<PartList> {
        Json(catalog::list(&args))
    }

    #[tool(
        description = "Describe one part in full: its params, battery numbers, how sure the rules are, and notes on how it behaves in game."
    )]
    fn describe_part(
        &self,
        Parameters(args): Parameters<DescribePart>,
    ) -> Result<Json<PartDetail>, String> {
        catalog::describe(&args).map(Json)
    }

    #[tool(
        description = "Check a circuit you give as text and power it up. Returns every problem if it is invalid, otherwise the power on every port once it settles, with warnings about likely mistakes and the result of each of its checks."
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
        description = "Run a circuit you give as text over time, pressing buttons and changing settings at given times, and report every change. Time moves in 0.1 s ticks, as in game."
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
    fn list_files(&self) -> Json<FileList> {
        Json(FileList {
            folder: self.projects.root().display().to_string(),
            files: self.projects.list(),
        })
    }

    #[tool(
        description = "Read a .wyc circuit file from the projects folder. This doesn't open it in the app."
    )]
    fn read_file(
        &self,
        Parameters(args): Parameters<ReadFile>,
    ) -> Result<Json<FileContents>, String> {
        let file = self.projects.resolve(&args.path)?;
        let circuit = fs::read_to_string(&file).map_err(|e| format!("{}: {e}", args.path))?;
        Ok(Json(FileContents {
            path: args.path,
            circuit,
        }))
    }

    #[tool(
        description = "Check a circuit you give as text and save it as a .wyc file in the projects folder, where the user can open it in the app. Parts without a position are laid out so power reads left to right; leave `[layout]` out unless keeping positions the user chose."
    )]
    fn save_file(&self, Parameters(args): Parameters<SaveFile>) -> Result<Json<Saved>, String> {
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

impl ServerHandler for Wireyard {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(
                Implementation::new("wireyard", env!("CARGO_PKG_VERSION")).with_title("Wireyard"),
            )
            .with_instructions(instructions(Catalog::vanilla().ruleset()))
    }

    async fn list_tools(
        &self,
        _: Option<PaginatedRequestParams>,
        _: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(self.tools()))
    }

    async fn call_tool(
        &self,
        params: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        if self.tool_router.has_route(&params.name) {
            let call = ToolCallContext::new(self, params, context);
            return self.tool_router.call(call).await;
        }
        self.app.call(params).await.map(Into::into)
    }
}

fn instructions(ruleset: &str) -> String {
    format!(
        r#"Wireyard simulates the electricity system of the game Rust, tick by tick, using rules checked against the game.

There are two ways to work:

- On the circuit open in the Wireyard app, while the user watches. Use this when they mean the circuit on their screen, or want to see you build. Start with get_circuit, change it with edit_circuit, grouping changes that belong together, then use run and get_state to see that it works. This needs the MCP server turned on in the app's settings. The user saves the circuit there.
- On circuits as text, without the app. check_circuit validates a design and shows where it settles, simulate tests it over time, and list_files, read_file and save_file work on the projects folder.

Use list_parts and describe_part to find parts and their ports either way.

Every port is written `part.port`; each output takes one wire and each input takes one wire. Power is in rW, battery charge in rW·min, and time in seconds. A part only switches on when its input reaches its consumption.

As text, a circuit is TOML in the `.wyc` format:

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

Checks say what should stay true, and are tested whenever the circuit runs. As text they are a list above `[parts]`: `checks = ["light on", "bat charging", "br.out >= 10"]`. `bat charging` passes while the battery stores more (80% of what comes in) than it gives out; breaking even fails, and a full battery is judged as if it had room."#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The circuit shown in the instructions.
    fn example() -> String {
        instructions(Catalog::vanilla().ruleset())
            .lines()
            .filter_map(|line| line.strip_prefix("    "))
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn the_example_in_the_instructions_is_a_valid_circuit() {
        let file = model::parse(&example(), Catalog::vanilla()).unwrap();
        let state = model::settle(&file, Catalog::vanilla()).unwrap();
        assert_eq!(state.parts["light"].on, Some(true));
    }

    #[test]
    fn has_every_tool_once() {
        let folder = std::env::temp_dir();
        let server = Wireyard::new(&folder, folder.join("live.json")).unwrap();
        let tools = server.tools();
        let mut names: Vec<&str> = tools.iter().map(|tool| tool.name.as_ref()).collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "arrange",
                "check_circuit",
                "describe_part",
                "edit_circuit",
                "flip",
                "get_circuit",
                "get_state",
                "list_files",
                "list_parts",
                "press",
                "read_file",
                "run",
                "save_file",
                "simulate",
            ]
        );
    }

    #[test]
    fn saves_and_reads_files_without_the_app() {
        let folder = std::env::temp_dir().join(format!("wireyard-files-{}", std::process::id()));
        let server = Wireyard::new(&folder, folder.join("live.json")).unwrap();
        let save = |overwrite| {
            server.save_file(Parameters(SaveFile {
                path: "lights/porch.wyc".to_owned(),
                circuit: example(),
                overwrite,
                tidy: false,
            }))
        };
        assert!(save(false).is_ok());
        assert!(save(false).is_err());
        assert!(save(true).is_ok());
        assert_eq!(server.list_files().0.files, ["lights/porch.wyc"]);
        let path = "lights/porch.wyc".to_owned();
        let read = server.read_file(Parameters(ReadFile { path })).unwrap();
        fs::remove_dir_all(folder).unwrap();
        assert!(read.0.circuit.contains("[layout]"));
    }
}
