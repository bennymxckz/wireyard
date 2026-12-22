//! The tools for the open circuit.

use std::collections::BTreeMap;
use std::fmt;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig, Tool};
use rmcp::schemars::{self, JsonSchema};
use rmcp::{Json, ServerHandler, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};
use wireyard_core::Catalog;
use wireyard_core::edit::{self, Edit};

use super::{Event, Notify, Session};
use crate::catalog::{self, DescribePart, ListParts, PartDetail, PartList};
use crate::model::{self, CheckResult, MAX_PARTS, PartState, Run};

const MAX_EDITS: usize = 2_000;

#[derive(Clone)]
pub struct Tools {
    session: Session,
    notify: Notify,
    tool_router: ToolRouter<Self>,
}

impl fmt::Debug for Tools {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Tools").finish_non_exhaustive()
    }
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct OpenFile {
    /// The circuit as `.wyc` TOML.
    pub circuit: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct EditCircuit {
    /// The changes, in order. If one fails, none are made.
    pub edits: Vec<Edit>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Edited {
    /// What changed, as the user sees it.
    pub summary: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetState {
    /// Ids of the parts to report. All of them if left out.
    pub parts: Option<Vec<String>>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct LiveState {
    /// Seconds of game time since the circuit was opened.
    pub seconds: f64,
    /// False while anything is still changing.
    pub settled: bool,
    /// Likely mistakes in the whole circuit, most serious first.
    pub warnings: Vec<String>,
    /// Whether each of the circuit's checks holds.
    pub checks: Vec<CheckResult>,
    pub parts: BTreeMap<String, PartState>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct UsePart {
    pub part: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RunCircuit {
    /// Seconds of game time to run for (at most 600).
    pub seconds: f64,
    /// Parts or `part.port` outputs to report changes for. All of them if left out.
    pub watch: Option<Vec<String>>,
}

#[tool_router]
impl Tools {
    pub fn new(session: Session, notify: Notify) -> Tools {
        Tools {
            session,
            notify,
            tool_router: Self::tool_router(),
        }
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

    #[tool(description = "Read the circuit open in the editor.")]
    fn get_circuit(&self) -> Json<OpenFile> {
        Json(OpenFile {
            circuit: self.session.lock().file().to_toml(),
        })
    }

    #[tool(
        description = "Change the circuit open in the editor. The user sees the changes as they are made and can undo each call in one step. New parts are placed for you."
    )]
    fn edit_circuit(
        &self,
        Parameters(args): Parameters<EditCircuit>,
    ) -> Result<Json<Edited>, String> {
        if args.edits.is_empty() {
            return Err("`edits` is empty".to_owned());
        }
        if args.edits.len() > MAX_EDITS {
            return Err(format!("at most {MAX_EDITS} edits are allowed in one call"));
        }
        let summary = summarise(&args.edits);
        let mut open = self.session.lock();
        let (circuit, checks) =
            edit::apply(&open.circuit, &open.checks, &args.edits, Catalog::vanilla())
                .map_err(|e| e.to_string())?;
        if circuit.parts().count() > MAX_PARTS {
            return Err(format!(
                "the circuit would have more than {MAX_PARTS} parts"
            ));
        }
        open.replace(circuit, checks).map_err(model::join)?;
        open.revision += 1;
        // Sent before the lock is released, so the editor gets edits in order.
        (self.notify)(Event::Edited {
            edits: args.edits,
            summary: summary.clone(),
            revision: open.revision,
        });
        Ok(Json(Edited { summary }))
    }

    #[tool(
        description = "Read the running circuit: power on every port, battery charge, warnings and checks."
    )]
    fn get_state(&self, Parameters(args): Parameters<GetState>) -> Result<Json<LiveState>, String> {
        let open = self.session.lock();
        let mut parts = model::snapshot(&open.sim, &open.circuit, Catalog::vanilla());
        if let Some(wanted) = args.parts {
            if let Some(id) = wanted.iter().find(|id| !parts.contains_key(*id)) {
                return Err(no_part(id));
            }
            parts.retain(|id, _| wanted.contains(id));
        }
        Ok(Json(LiveState {
            seconds: open.sim.ticks() as f64 / model::TICKS_PER_SECOND,
            settled: open.sim.is_settled(),
            warnings: model::warnings(&open.sim),
            checks: model::checks(&open.sim, &open.checks),
            parts,
        }))
    }

    #[tool(
        description = "Press a button, shake a seismic sensor, set off an alarm clock, change what a storage monitor watches, or knock down a reactive target."
    )]
    fn press(&self, Parameters(args): Parameters<UsePart>) -> Result<String, String> {
        let mut open = self.session.lock();
        if open.circuit.part(&args.part).is_none() {
            return Err(no_part(&args.part));
        }
        if !open.sim.press(&args.part) {
            return Err(format!(
                "`{}` can't be pressed: it isn't that kind of part, has no power, or is still pressed",
                args.part
            ));
        }
        (self.notify)(Event::Stepped);
        Ok(format!("pressed {}", args.part))
    }

    #[tool(
        description = "Flip a switch, start or stop a generator, or make a detector or pressure pad start or stop detecting."
    )]
    fn flip(&self, Parameters(args): Parameters<UsePart>) -> Result<String, String> {
        let mut open = self.session.lock();
        if open.circuit.part(&args.part).is_none() {
            return Err(no_part(&args.part));
        }
        if !open.sim.flip(&args.part) {
            return Err(format!("`{}` has nothing to flip", args.part));
        }
        (self.notify)(Event::Stepped);
        Ok(format!("flipped {}", args.part))
    }

    #[tool(
        description = "Run the open circuit forward and report every change. The circuit also runs by itself while the user has it playing."
    )]
    fn run(&self, Parameters(args): Parameters<RunCircuit>) -> Result<Json<Run>, String> {
        let mut open = self.session.lock();
        let file = open.file();
        let run = model::run(
            &file,
            &mut open.sim,
            Catalog::vanilla(),
            args.seconds,
            &[],
            args.watch.as_deref(),
        )?;
        (self.notify)(Event::Stepped);
        Ok(Json(run))
    }

    #[tool(
        description = "Lay out every part again, moving ones the user placed. Only do this when asked, or for a circuit you built from nothing."
    )]
    fn arrange(&self) -> String {
        (self.notify)(Event::Arrange);
        "arranged".to_owned()
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Tools {
    fn get_info(&self) -> ServerConfig {
        info()
    }
}

pub fn info() -> ServerConfig {
    ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
        .with_server_info(
            Implementation::new("wireyard-live", env!("CARGO_PKG_VERSION"))
                .with_title("Wireyard (live)"),
        )
        .with_instructions(INSTRUCTIONS)
}

pub fn definitions() -> Vec<Tool> {
    Tools::tool_router().list_all()
}

const INSTRUCTIONS: &str = r#"Works on the circuit open in the Wireyard editor, which simulates the electricity system of the game Rust. The user watches the canvas while you work.

Every port is written `part.port`; each output takes one wire and each input takes one wire. Power is in rW, battery charge in rW·min, and time in seconds. A part only switches on when its input reaches its consumption.

Start with get_circuit, and use list_parts and describe_part to find parts and their ports. Change the circuit with edit_circuit, grouping changes that belong together, then use run and get_state to see that it works. Checks such as `lamp on`, `bat charging` or `br.out >= 10` say what should stay true. The user saves the file."#;

fn no_part(id: &str) -> String {
    format!("there is no part called `{id}`")
}

/// What `edits` do, for the user: "added 2 parts, connected 1 wire".
fn summarise(edits: &[Edit]) -> String {
    let mut counts: Vec<((&str, &str), usize)> = Vec::new();
    for edit in edits {
        let action = match edit {
            Edit::Add { .. } => ("added", "part"),
            Edit::Remove { .. } => ("removed", "part"),
            Edit::Connect { .. } => ("connected", "wire"),
            Edit::Disconnect { .. } => ("disconnected", "wire"),
            Edit::Set { .. } => ("changed", "setting"),
            Edit::AddCheck { .. } => ("added", "check"),
            Edit::RemoveCheck { .. } => ("removed", "check"),
        };
        match counts.iter_mut().find(|(a, _)| *a == action) {
            Some((_, n)) => *n += 1,
            None => counts.push((action, 1)),
        }
    }
    let done: Vec<String> = counts
        .into_iter()
        .map(|((verb, noun), n)| format!("{verb} {n} {noun}{}", if n == 1 { "" } else { "s" }))
        .collect();
    done.join(", ")
}
