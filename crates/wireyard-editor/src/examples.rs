//! The circuits that come with Wireyard.

use serde::Serialize;
use wireyard_core::CircuitFile;

use crate::{CircuitData, Document, GuideStep, Open, Snapshot, guide, settle};

/// Each example's file, and what the circuit does.
const EXAMPLES: [(&str, &str); 7] = [
    (
        include_str!("../circuits/turret-and-light.wyc"),
        "A solar panel charges a battery, which runs a light and an auto turret. The branch \
         gives the light just what it needs.",
    ),
    (
        include_str!("../circuits/turret-backup.wyc"),
        "Two auto turrets that keep running from a battery when it gets dark. The siren light \
         comes on when either one has a target.",
    ),
    (
        include_str!("../circuits/airlock.wyc"),
        "One switch for two doors. Turning it on opens the inner door and shuts the outer one, \
         and turning it off does the opposite.",
    ),
    (
        include_str!("../circuits/battery-bank.wyc"),
        "Two batteries that charge side by side. A root combiner joins them, so together they \
         give 100 rW.",
    ),
    (
        include_str!("../circuits/raid-alarm.wyc"),
        "An explosion nearby sets off a smart alarm, which sends a notification to your phone, \
         and a siren light.",
    ),
    (
        include_str!("../circuits/night-lights.wyc"),
        "The lights stay off while the solar panel has sun, and run from the battery when it \
         gets dark.",
    ),
    (
        include_str!("../circuits/furnace-room.wyc"),
        "Four electric furnaces on one switch. The battery keeps them going for a while if the \
         water wheel stops.",
    ),
];

#[derive(Debug, Serialize)]
pub struct Example {
    #[serde(flatten)]
    document: Document,
    about: &'static str,
    /// For drawing a map of the circuit.
    steps: Vec<GuideStep>,
    /// The circuit once it has settled.
    snapshot: Snapshot,
}

/// Every example, with its parts `size` pixels square on the map.
pub fn examples(size: i32) -> Result<Vec<Example>, String> {
    EXAMPLES
        .iter()
        .map(|&(text, about)| {
            let file = CircuitFile::from_toml(text).map_err(|e| e.to_string())?;
            let mut open = open(&file)?;
            Ok(Example {
                about,
                steps: guide(CircuitData::from(&file), size)?,
                snapshot: settle(&mut open),
                document: file.into(),
            })
        })
        .collect()
}

fn open(file: &CircuitFile) -> Result<Open, String> {
    Open::new(file.circuit.clone(), file.checks.clone()).map_err(|problems| {
        let problems: Vec<_> = problems.iter().map(ToString::to_string).collect();
        problems.join("\n")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example(name: &str) -> CircuitFile {
        EXAMPLES
            .iter()
            .map(|(text, _)| CircuitFile::from_toml(text).unwrap())
            .find(|file| file.name.as_deref() == Some(name))
            .unwrap()
    }

    /// Settles a circuit, with `param` of `part` changed if given.
    fn run(name: &str, change: Option<(&str, &str, i64)>) -> Open {
        let mut file = example(name);
        if let Some((part, param, value)) = change {
            let part = file.circuit.part_mut(part).unwrap();
            part.params.insert(param.to_owned(), value);
        }
        let mut open = open(&file).unwrap();
        settle(&mut open);
        open
    }

    fn on(open: &Open, part: &str) -> bool {
        open.sim.is_on(part).unwrap()
    }

    #[test]
    fn examples_run_without_problems() {
        for example in examples(44).unwrap() {
            let example = serde_json::to_value(example).unwrap();
            let snapshot = &example["snapshot"];
            assert_eq!(snapshot["settled"], true, "{}", example["name"]);
            assert_eq!(snapshot["warnings"], serde_json::json!([]));
            for check in snapshot["checks"].as_array().unwrap() {
                assert_eq!(check, true, "{}", example["name"]);
            }
            let parts = example["circuit"]["parts"].as_array().unwrap().len();
            assert_eq!(example["layout"].as_object().unwrap().len(), parts);
            assert_eq!(example["steps"].as_array().unwrap().len(), parts);
        }
    }

    #[test]
    fn turret_backup_keeps_running_and_shows_a_target() {
        let mut file = example("Turret backup");
        for panel in ["solar_panel", "solar_panel2"] {
            let panel = file.circuit.part_mut(panel).unwrap();
            panel.params.insert("output".to_owned(), 0);
        }
        let mut dark = open(&file).unwrap();
        settle(&mut dark);
        assert!(on(&dark, "auto_turret") && on(&dark, "auto_turret2"));
        assert!(!on(&dark, "siren_light"));

        for turret in ["auto_turret", "auto_turret2"] {
            let spotted = run("Turret backup", Some((turret, "target", 1)));
            assert!(on(&spotted, "siren_light"));
        }
    }

    /// The walkthrough in the app says what happens for each of these.
    #[test]
    fn turret_and_light_do_what_the_walkthrough_says() {
        let dark = run("Turret and light", Some(("solar_panel", "output", 0)));
        assert!(on(&dark, "ceiling_light") && on(&dark, "auto_turret"));

        let starved = run("Turret and light", Some(("branch", "amount", 10)));
        assert!(on(&starved, "ceiling_light") && !on(&starved, "auto_turret"));
        assert_eq!(
            starved.sim.input(&"auto_turret.in".parse().unwrap()),
            Some(5)
        );
    }

    #[test]
    fn airlock_opens_one_door_at_a_time() {
        let mut airlock = run("Airlock", None);
        assert!(on(&airlock, "door_controller"));
        assert!(!on(&airlock, "door_controller2"));
        airlock.sim.flip("switch");
        settle(&mut airlock);
        assert!(!on(&airlock, "door_controller"));
        assert!(on(&airlock, "door_controller2"));
    }

    #[test]
    fn battery_bank_gives_100_rw() {
        let bank = run("Battery bank", None);
        let input = bank.sim.input(&"branch2.in".parse().unwrap());
        assert_eq!(input, Some(100));
    }

    #[test]
    fn raid_alarm_goes_off_when_shaken() {
        let mut raid = run("Raid alarm", None);
        assert!(!on(&raid, "smart_alarm") && !on(&raid, "siren_light"));
        raid.sim.press("seismic_sensor");
        for _ in 0..10 {
            raid.sim.tick();
        }
        assert!(on(&raid, "smart_alarm") && on(&raid, "siren_light"));
    }

    #[test]
    fn night_lights_come_on_in_the_dark() {
        let lights = ["ceiling_light", "ceiling_light2", "table_lamp"];
        let day = run("Night lights", None);
        assert!(lights.iter().all(|light| !on(&day, light)));
        let night = run("Night lights", Some(("solar_panel", "output", 0)));
        assert!(lights.iter().all(|light| on(&night, light)));
    }

    #[test]
    fn furnace_room_runs_from_the_battery() {
        let stopped = run("Furnace room", Some(("water_wheel", "output", 0)));
        for furnace in ["", "2", "3", "4"] {
            assert!(on(&stopped, &format!("electric_furnace{furnace}")));
        }
    }
}
