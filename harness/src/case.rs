//! A test case: a circuit, what to do to it and when, and how long to watch.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use wireyard_core::catalog::{Behavior, PartSpec};
use wireyard_core::{Catalog, CircuitFile, Port};

use crate::Result;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub name: String,
    /// The `.wyc` file, relative to the case file.
    pub circuit: PathBuf,
    /// Seconds to record after the circuit has settled.
    pub duration: f64,
    /// How far apart, in seconds, a change may be and still match.
    #[serde(default = "default_tolerance")]
    pub tolerance: f64,
    /// Signals that can't be compared, and why.
    #[serde(default)]
    pub ignore: BTreeMap<String, String>,
    #[serde(default)]
    pub actions: Vec<Action>,
}

fn default_tolerance() -> f64 {
    0.15
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Action {
    /// Seconds after recording starts.
    pub at: f64,
    pub part: String,
    pub action: ActionKind,
    /// The switch position for `switch`, the power for `output`.
    #[serde(default)]
    pub value: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Press,
    Switch,
    Output,
    /// Starts (1) or stops (0) a detector or pressure pad detecting.
    Detect,
}

/// What the plugin builds, in the shape it reads.
#[derive(Debug, Serialize)]
pub struct Script {
    /// Keeps circuits that run at the same time apart.
    pub lane: usize,
    pub entities: Vec<Entity>,
    pub wires: Vec<Wire>,
    pub actions: Vec<Action>,
    pub settle: f64,
    pub duration: f64,
}

#[derive(Debug, Serialize)]
pub struct Entity {
    pub id: String,
    pub prefab: &'static str,
    /// Port names by slot index.
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub charge: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// How strongly a press shakes a seismic sensor.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub level: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passthrough: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub players: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fuel: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frequency: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub door: Option<&'static str>,
    /// Turned on as soon as it gets power.
    pub running: bool,
    /// Has items to move.
    pub moving: bool,
    pub ringing: bool,
    /// What a biofuel generator holds: 1 for unstirred food, 2 for stirred.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub food: Option<i64>,
    /// What the part is attached to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent: Option<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct Wire {
    pub from: String,
    pub output: usize,
    pub to: String,
    pub input: usize,
}

/// Seconds the server waits after building, so the circuit settles before
/// recording starts.
pub const SETTLE: f64 = 2.0;

/// The door a door controller is given.
const DOOR: &str = "door.hinged.wood";

/// The box a storage adaptor is put on.
const BOX: &str = "box.wooden.large";

/// The prefab spawned for a part type, matched against the end of its path.
/// Check a new entry with `wireyard.slots <prefab>` on the server.
fn prefab(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "test_generator" => "generator.small",
        "button" => "button",
        "switch" => "switch",
        "smart_switch" => "smartswitch",
        "splitter" => "splitter",
        "branch" => "electrical.branch.deployed",
        "root_combiner" => "electrical.combiner.deployed",
        "blocker" => "electrical.blocker.deployed",
        "simple_light" => "simplelight",
        "ceiling_light" => "ceilinglight.deployed",
        "door_controller" => "doorcontroller.deployed",
        "small_battery" => "smallrechargablebattery.deployed",
        "medium_battery" => "medium.rechargable.battery.deployed",
        "large_battery" => "large.rechargable.battery.deployed",
        "and_switch" => "andswitch.entity",
        "or_switch" => "orswitch.entity",
        "xor_switch" => "xorswitch.entity",
        "memory_cell" => "electrical.memorycell.deployed",
        "fridge" => "fridge.deployed",
        "mini_fridge" => "minifridge.deployed",
        "vending_machine" => "vendingmachine.deployed",
        "storage_adaptor" => "storageadaptor.deployed",
        "wall_cabinet" => "electric.wallcabinet.deployed",
        "weapon_rack" => "weaponracklight",
        "water_pump" => "water.pump.deployed",
        "fluid_switch" => "fluidswitch",
        "auto_turret" => "autoturret_deployed",
        "sam_site" => "sam_site_turret_deployed",
        "rand_switch" => "electrical.random.switch.deployed",
        "seismic_sensor" => "electric.seismicsensor.deployed",
        "timer" => "assets/prefabs/deployable/playerioents/timers/timer.prefab",
        "counter" => "counter",
        "laser_detector" => "laserdetector",
        "hbhf_sensor" => "hbhfsensor.deployed",
        "pressure_pad" => "pressurepad.deployed",
        "storage_monitor" => "storagemonitor.deployed",
        "reactive_target" => "reactivetarget_deployed",
        "digital_clock" => "electric.digitalclock.deployed",
        "small_generator" => "small_fuel_generator.deployed",
        "rf_broadcaster" => "rfbroadcaster",
        "rf_receiver" => "rfreceiver",
        "bulb_string_lights" => "electric.bulbstringlights.deployed",
        "tripod_spot_light" => "electric.spotlight.tripod.deployed",
        "twitch_neon_sign" => "neonsigntr.deployed",
        "laser_light" => "laserlight.deployed",
        "sound_light" => "soundlight.deployed",
        "boom_box" => "boombox.deployed",
        "connected_speaker" => "connectedspeaker.deployed",
        "telephone" => "telephone.deployed",
        "microphone_stand" => "microphonestandio.entity",
        "tesla_coil" => "teslacoil.deployed",
        "hopper" => "hopper.deployed",
        "strobe_light" => "strobelight",
        "snow_machine" => "snowmachine",
        "fogger" => "fogmachine",
        "cable_tunnel" => "cabletunnel",
        "table_lamp" => "electric.tablelamp.deployed",
        "fluorescent_light" => "electric.fluorescentlight.deployed",
        "ceiling_fluorescent" => "electric.fluorescentlight.ceiling.deployed",
        "water_wheel" => "electric.waterwheel",
        "solar_panel" => "solarpanel.large.deployed",
        "wind_turbine" => "electric.windmill.small",
        "flasher_light" => "electric.flasherlight.deployed",
        "siren_light" => "electric.sirenlight.deployed",
        "industrial_light" => "industrial.wall.lamp.deployed",
        "neon_sign_small" => "sign.neon.125x125",
        "neon_sign_medium" => "sign.neon.125x215",
        "neon_sign_medium_animated" => "sign.neon.125x215.animated",
        "neon_sign_large" => "sign.neon.xl",
        "neon_sign_large_animated" => "sign.neon.xl.animated",
        "chandelier" => "electric.chandelier.deployed",
        "deluxe_christmas_lights" => "xmas.advanced.lights.deployed",
        "fairy_lights" => "electric.fairylights.deployed",
        "spot_light" => "electric.spotlight.deployed",
        "search_light" => "searchlight.deployed",
        "igniter" => "igniter.deployed",
        "electric_heater" => "electrical.heater",
        "electric_furnace" => "electricfurnace.deployed",
        "cctv_camera" => "cctv_deployed",
        "ptz_cctv_camera" => "ptz_cctv_deployed",
        "computer_station" => "computerstation.deployed",
        "audio_alarm" => "audioalarm",
        "smart_alarm" => "smartalarm",
        "elevator" => "elevator",
        "modular_car_lift" => "electrical.modularcarlift.deployed",
        "powered_water_purifier" => "poweredwaterpurifier.deployed",
        "industrial_conveyor" => "industrialconveyor.deployed",
        "industrial_crafter" => "industrialcrafter.deployed",
        "jukebox" => "jukebox.deployed",
        "disco_ball" => "discoball.deployed",
        "disco_floor" => "discofloor.deployed",
        "spooky_speaker" => "spookyspeaker",
        "light_up_frame" => "lightupframe.large",
        "shutter_frame" => "scrapframe.large",
        "ice_sculpture" => "sculpture.ice.deployed",
        "biofuel_generator" => "biofuel_generator.deployed",
        "paintable_reactive_target" => "paintable_reactive_target.deployed",
        _ => return None,
    })
}

/// The prefab that holds a part's wires, where that isn't the one players place.
fn wired_prefab(kind: &str) -> Option<&'static str> {
    match kind {
        "electric_furnace" => Some("electricfurnace.io"),
        "computer_station" => Some("computerstation.ioent"),
        "light_up_frame" => Some("lightupframe.ioent.large"),
        "shutter_frame" => Some("scrapframe.ioent.large"),
        "ice_sculpture" => Some("sculpture.ice.io"),
        _ => prefab(kind),
    }
}

/// What the game says about a part.
#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct PartFacts {
    pub consumption: u32,
    pub inputs: Vec<Slot>,
    pub outputs: Vec<Slot>,
}

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Slot {
    pub name: String,
    /// What it carries: `Electric`, `Fluidic` or `Industrial`.
    pub kind: String,
}

/// Where a part in the catalog isn't what the game says it is.
pub fn differences(kind: &str, spec: &PartSpec, game: &PartFacts) -> Vec<String> {
    let mut differences = Vec::new();
    // A source has nothing to use power from.
    if !spec.inputs.is_empty() && spec.consumption != game.consumption {
        differences.push(format!(
            "{kind} uses {} in game, not {}",
            game.consumption, spec.consumption
        ));
    }
    let (inputs, outputs) = slots(kind, &spec.inputs, &spec.outputs);
    for (ours, theirs) in [(inputs, &game.inputs), (outputs, &game.outputs)] {
        let modelled = ours.iter().map(|port| !port.is_empty());
        if !modelled.eq(theirs.iter().map(|slot| slot.kind == "Electric")) {
            differences.push(format!("{kind} has {theirs:?} in game, not {ours:?}"));
        }
    }
    differences
}

/// The command that asks the plugin for a part's facts.
pub fn facts_command(kind: &str) -> Result<String> {
    let prefab = wired_prefab(kind).ok_or_else(|| format!("no prefab for `{kind}` yet"))?;
    Ok(format!("wireyard.slots {prefab}"))
}

/// Port names by slot, for prefabs whose slots aren't in catalog order. An
/// empty name is a slot Wireyard doesn't model, such as a fluid or industrial
/// one. Ports left out have no slot in game.
fn slots(kind: &str, inputs: &[String], outputs: &[String]) -> (Vec<String>, Vec<String>) {
    let names = |names: &[&str]| names.iter().map(|&n| n.to_owned()).collect();
    match kind {
        "storage_adaptor" => (names(&["", "in"]), names(&["", "out"])),
        "water_pump" => (inputs.to_vec(), names(&[""])),
        "fluid_switch" => (names(&["", "toggle", "in"]), names(&[""])),
        "powered_water_purifier" => (names(&["", "in"]), outputs.to_vec()),
        "elevator" => (names(&["call1", "call2", "in"]), outputs.to_vec()),
        "industrial_conveyor" => (
            names(&["", "in", "on", "off"]),
            names(&["", "out", "fail", "pass"]),
        ),
        "industrial_crafter" => (
            names(&["", "in", "toggle", "", "on", "off"]),
            names(&["", ""]),
        ),
        "hopper" => (names(&["in", ""]), names(&[""])),
        _ => (inputs.to_vec(), outputs.to_vec()),
    }
}

impl Case {
    pub fn load(path: &Path) -> Result<(Case, CircuitFile)> {
        let case: Case = toml::from_str(&std::fs::read_to_string(path)?)?;
        let dir = path.parent().unwrap_or(Path::new("."));
        let file = CircuitFile::from_toml(&std::fs::read_to_string(dir.join(&case.circuit))?)?;
        for action in &case.actions {
            if file.circuit.part(&action.part).is_none() {
                return Err(format!("action on `{}`, which is not a part", action.part).into());
            }
        }
        Ok((case, file))
    }

    pub fn script(&self, file: &CircuitFile, catalog: &Catalog, lane: usize) -> Result<Script> {
        let mut entities = Vec::new();
        for (id, part) in file.circuit.parts() {
            let spec = catalog
                .get(&part.kind)
                .ok_or_else(|| format!("`{id}` has unknown type `{}`", part.kind))?;
            let prefab =
                prefab(&part.kind).ok_or_else(|| format!("no prefab for `{}` yet", part.kind))?;
            let param = |name: &str| {
                spec.params
                    .get(name)
                    .and_then(|p| part.params.get(name).copied().or(p.default))
            };
            let (inputs, outputs) = slots(&part.kind, &spec.inputs, &spec.outputs);
            entities.push(Entity {
                id: id.to_owned(),
                prefab,
                inputs,
                outputs,
                output: param("output"),
                amount: param("amount"),
                charge: param("charge"),
                on: param("on").map(|on| on == 1),
                level: param("level"),
                length: param("length"),
                target: param("target"),
                passthrough: param("passthrough"),
                players: param("players"),
                fuel: param("fuel"),
                frequency: param("frequency"),
                door: matches!(spec.behavior, Behavior::Door).then_some(DOOR),
                running: param("running") == Some(1),
                moving: param("moving") == Some(1),
                ringing: param("ringing") == Some(1),
                food: param("food"),
                parent: (part.kind == "storage_adaptor").then_some(BOX),
            });
        }

        let entity = |id: &str| entities.iter().find(|e| e.id == id);
        let slot = |port: &Port, input: bool| {
            let names = entity(&port.part).map(|e| if input { &e.inputs } else { &e.outputs });
            names
                .and_then(|names| names.iter().position(|n| *n == port.port))
                .ok_or_else(|| format!("{port} has no slot in game"))
        };
        let mut wires = Vec::new();
        for wire in file.circuit.wires() {
            wires.push(Wire {
                from: wire.from.part.clone(),
                output: slot(&wire.from, false)?,
                to: wire.to.part.clone(),
                input: slot(&wire.to, true)?,
            });
        }

        Ok(Script {
            lane,
            entities,
            wires,
            actions: self.actions.clone(),
            settle: SETTLE,
            duration: self.duration,
        })
    }
}

/// The signals worth comparing: every output, each part's on state under the
/// name the plugin records it by, and each battery's charge in rW·s.
pub fn signals(file: &CircuitFile, catalog: &Catalog) -> Vec<String> {
    let mut signals = Vec::new();
    for (id, part) in file.circuit.parts() {
        let Some(spec) = catalog.get(&part.kind) else {
            continue;
        };
        for output in &spec.outputs {
            signals.push(format!("{id}.{output}"));
        }
        let state = match spec.behavior {
            Behavior::Consumer
            | Behavior::SamSite
            | Behavior::AnimatedSign
            | Behavior::Telephone => Some("powered"),
            Behavior::Door => Some("open"),
            Behavior::BiofuelGenerator => Some("cooking"),
            Behavior::Switch
            | Behavior::Appliance
            | Behavior::Conveyor
            | Behavior::FluidSwitch
            | Behavior::AutoTurret
            | Behavior::Rand
            | Behavior::Seismic
            | Behavior::Timer
            | Behavior::StorageMonitor
            | Behavior::ReactiveTarget
            | Behavior::FuelGenerator
            | Behavior::Receiver
            | Behavior::Toggled => Some("on"),
            _ => None,
        };
        if let Some(state) = state {
            signals.push(format!("{id}:{state}"));
        }
        if matches!(spec.behavior, Behavior::Battery) {
            signals.push(format!("{id}:charge"));
        }
    }
    signals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_uses_catalog_slot_order() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/door-controller.toml");
        let (case, file) = Case::load(&path).unwrap();
        let script = case.script(&file, Catalog::vanilla(), 0).unwrap();

        let door = &script.entities[0];
        assert_eq!(door.prefab, "doorcontroller.deployed");
        assert_eq!(door.door, Some(DOOR));
        assert_eq!(door.inputs, ["in", "open", "close"]);
        let switch = &script.entities[2];
        assert_eq!(switch.on, Some(false));

        let wire = &script.wires[1];
        assert_eq!((wire.from.as_str(), wire.output), ("sw", 0));
        assert_eq!((wire.to.as_str(), wire.input), ("door", 0));
        assert_eq!(script.actions.len(), 2);
    }

    #[test]
    fn every_case_builds_a_script() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases");
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "toml") {
                let (case, file) = Case::load(&path).unwrap();
                if let Err(e) = case.script(&file, Catalog::vanilla(), 0) {
                    panic!("{}: {e}", path.display());
                }
            }
        }
    }

    #[test]
    fn rejects_actions_on_missing_parts() {
        let dir = std::env::temp_dir().join("wireyard-harness-case-test");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/button-pulse.wyc"),
            dir.join("button-pulse.wyc"),
        )
        .unwrap();
        let path = dir.join("case.toml");
        std::fs::write(
            &path,
            "name = \"x\"\ncircuit = \"button-pulse.wyc\"\nduration = 1.0\n\
             actions = [{ at = 0.0, part = \"nope\", action = \"press\" }]\n",
        )
        .unwrap();
        assert!(Case::load(&path).is_err());
    }
}
