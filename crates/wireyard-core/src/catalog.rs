//! Part definitions loaded from rules data.
//!
//! The engine implements one behaviour per kind of part (a splitter, a consumer,
//! and so on); the numbers each part uses come from the TOML ruleset in
//! `rules/vanilla.toml`.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

static VANILLA: LazyLock<Catalog> = LazyLock::new(|| {
    Catalog::from_toml(include_str!("../rules/vanilla.toml"))
        .expect("bundled vanilla rules are valid")
});

/// Every part a ruleset knows about, keyed by part type (`"splitter"`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    ruleset: String,
    parts: BTreeMap<String, PartSpec>,
}

impl Catalog {
    /// The rules of the unmodded game, bundled with the crate.
    pub fn vanilla() -> &'static Catalog {
        &VANILLA
    }

    pub fn from_toml(source: &str) -> Result<Catalog, CatalogError> {
        let catalog: Catalog = toml::from_str(source)?;
        for (key, part) in &catalog.parts {
            part.validate()
                .map_err(|reason| CatalogError::InvalidPart {
                    part: key.clone(),
                    reason,
                })?;
        }
        Ok(catalog)
    }

    /// Identifier of this ruleset, e.g. `vanilla-2026-12`. Circuits record it so
    /// they can be re-checked when the rules change.
    pub fn ruleset(&self) -> &str {
        &self.ruleset
    }

    pub fn get(&self, part_type: &str) -> Option<&PartSpec> {
        self.parts.get(part_type)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &PartSpec)> {
        self.parts.iter().map(|(key, part)| (key.as_str(), part))
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartSpec {
    /// Name as shown in game.
    pub name: String,
    pub category: Category,
    pub behavior: Behavior,
    #[serde(default)]
    pub inputs: Vec<String>,
    /// Inputs that only carry a control signal. Power arriving here never counts
    /// towards a battery's drain.
    #[serde(default)]
    pub controls: Vec<String>,
    #[serde(default)]
    pub outputs: Vec<String>,
    /// Ports it had in earlier versions of the rules, which older circuits may
    /// have wired.
    #[serde(default)]
    pub removed: Vec<String>,
    #[serde(default)]
    labels: BTreeMap<String, String>,
    /// Power the part uses to run, in rW. It also needs at least this much input
    /// to switch on.
    #[serde(default)]
    pub consumption: u32,
    /// Whether to leave it out of lists of parts, as players can't get it in
    /// game. Circuits that already have it still work.
    #[serde(default)]
    pub unlisted: bool,
    /// What the part adds to a battery's Active Usage, where that isn't its
    /// consumption.
    pub battery_usage: Option<u32>,
    #[serde(default)]
    pub params: BTreeMap<String, ParamSpec>,
    /// Output and capacity, for batteries.
    pub battery: Option<BatterySpec>,
    pub confidence: Confidence,
    pub source: Option<String>,
    pub notes: Option<String>,
}

impl PartSpec {
    pub fn has_input(&self, port: &str) -> bool {
        self.inputs.iter().any(|p| p == port)
    }

    pub fn has_output(&self, port: &str) -> bool {
        self.outputs.iter().any(|p| p == port)
    }

    /// The name of a port as shown in game.
    pub fn label<'a>(&'a self, port: &'a str) -> &'a str {
        match (self.labels.get(port), port) {
            (Some(label), _) => label,
            (None, "in") => "Power In",
            (None, "out") => "Power Out",
            (None, _) => port,
        }
    }

    fn validate(&self) -> Result<(), String> {
        for port in self.inputs.iter().chain(&self.outputs) {
            let count = self
                .inputs
                .iter()
                .chain(&self.outputs)
                .filter(|p| *p == port)
                .count();
            if count > 1 {
                return Err(format!("port `{port}` is listed more than once"));
            }
        }
        if let Some(port) = self
            .removed
            .iter()
            .find(|p| self.has_input(p) || self.has_output(p))
        {
            return Err(format!("removed port `{port}` is still listed"));
        }
        if let Some(control) = self.controls.iter().find(|c| !self.has_input(c)) {
            return Err(format!("control `{control}` is not one of the inputs"));
        }
        if let Some(port) = self
            .labels
            .keys()
            .find(|p| !self.has_input(p) && !self.has_output(p))
        {
            return Err(format!("label for `{port}`, which is not a port"));
        }
        for (name, param) in &self.params {
            param
                .validate()
                .map_err(|reason| format!("param `{name}`: {reason}"))?;
        }
        self.validate_shape()
    }

    /// Checks the ports and params the behaviour relies on.
    fn validate_shape(&self) -> Result<(), String> {
        let ports = |inputs: &[&str], outputs: &[&str]| {
            if self.inputs == inputs && self.outputs == outputs {
                Ok(())
            } else {
                Err(format!(
                    "{:?} needs inputs {inputs:?} and outputs {outputs:?}",
                    self.behavior
                ))
            }
        };
        let param = |name: &str| {
            if self.params.contains_key(name) {
                Ok(())
            } else {
                Err(format!("{:?} needs a `{name}` param", self.behavior))
            }
        };
        match self.behavior {
            Behavior::Source => {
                if !self.inputs.is_empty() || self.outputs.is_empty() {
                    return Err("source needs outputs and no inputs".into());
                }
                param("output")
            }
            Behavior::Splitter => ports(&["in"], &["out1", "out2", "out3"]),
            Behavior::Branch => {
                ports(&["in"], &["out", "branch"])?;
                param("amount")
            }
            Behavior::Combiner => ports(&["in1", "in2"], &["out"]),
            Behavior::Consumer => {
                let controls = self.inputs.iter().skip(1);
                if self.inputs.first().is_none_or(|i| i != "in")
                    || !controls.into_iter().all(|i| self.controls.contains(i))
                    || !(self.outputs.is_empty() || self.outputs == ["out"])
                {
                    return Err(
                        "consumer needs input `in`, only controls after it, and at most output `out`"
                            .into(),
                    );
                }
                Ok(())
            }
            Behavior::Appliance => {
                let switches = ["toggle", "on", "off"];
                if self.inputs.first().is_none_or(|i| i != "in")
                    || !self.inputs[1..]
                        .iter()
                        .all(|i| switches.contains(&i.as_str()))
                    || !(self.outputs.is_empty() || self.outputs == ["out"])
                {
                    return Err(
                        "appliance needs input `in`, only switches after it, and at most output `out`"
                            .into(),
                    );
                }
                param("running")
            }
            Behavior::Conveyor => {
                ports(&["in", "on", "off"], &["out", "fail", "pass"])?;
                param("running")?;
                param("moving")
            }
            Behavior::AnimatedSign => {
                if self.inputs.first().is_none_or(|i| i != "in") || self.outputs != ["out"] {
                    return Err("animated sign needs input `in` and output `out`".into());
                }
                Ok(())
            }
            Behavior::Telephone => {
                ports(&["in"], &["out"])?;
                param("ringing")
            }
            Behavior::Switch => {
                ports(&["in", "on", "off"], &["out"])?;
                param("on")
            }
            Behavior::Blocker => ports(&["in", "block"], &["out"]),
            Behavior::And | Behavior::Or | Behavior::Xor => ports(&["a", "b"], &["out"]),
            Behavior::MemoryCell => ports(&["in", "set", "reset", "toggle"], &["out", "inv"]),
            Behavior::Button => {
                ports(&["in"], &["out"])?;
                param("duration")
            }
            Behavior::Door => ports(&["in", "open", "close"], &["out"]),
            Behavior::AutoTurret => {
                ports(&["in"], &["target", "low_ammo", "no_ammo"])?;
                param("target")?;
                param("ammo")
            }
            Behavior::SamSite => {
                ports(&["in", "mode"], &["target", "low_ammo", "no_ammo", "out"])?;
                param("target")?;
                param("ammo")
            }
            Behavior::Rand => ports(&["in", "roll", "reset"], &["out"]),
            Behavior::Seismic => {
                ports(&["in"], &["out"])?;
                param("level")
            }
            Behavior::Timer => {
                ports(&["in", "trigger"], &["out"])?;
                param("length")
            }
            Behavior::Detector | Behavior::PressurePad | Behavior::Clock => {
                ports(&["in"], &["out"])
            }
            Behavior::StorageMonitor => ports(&["in"], &["out", "passthrough"]),
            Behavior::ReactiveTarget => ports(&["in", "reset", "lower"], &["out"]),
            Behavior::Toggled => {
                ports(&["in", "on", "off"], &[]).or_else(|_| ports(&["on", "off"], &[]))
            }
            Behavior::BiofuelGenerator => {
                ports(&["in"], &["stir"])?;
                param("food")
            }
            Behavior::FluidSwitch => {
                ports(&["in", "toggle"], &[])?;
                param("on")
            }
            Behavior::Tunnel => ports(
                &["in1", "in2", "in3", "in4"],
                &["out1", "out2", "out3", "out4"],
            ),
            Behavior::Broadcaster => {
                ports(&["in"], &[])?;
                param("frequency")
            }
            Behavior::Receiver => {
                ports(&["in"], &["out"])?;
                param("frequency")
            }
            Behavior::FuelGenerator => {
                ports(&["start", "stop"], &["out"])?;
                param("output")?;
                param("fuel")?;
                param("on")
            }
            Behavior::Counter => {
                ports(&["in", "increment", "decrement", "reset"], &["out"])?;
                param("target")?;
                param("passthrough")
            }
            Behavior::Battery => {
                ports(&["in"], &["out", "full"])?;
                if self.battery.is_none() {
                    return Err("battery needs a `battery` table".into());
                }
                param("charge")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Source,
    Distribution,
    Logic,
    Consumer,
}

/// How a part turns its inputs into outputs. Each variant is implemented by the
/// simulator; the catalog only supplies its numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Behavior {
    /// Every output gives `output` rW, whatever the load.
    Source,
    /// Splits its input evenly across the connected outputs.
    Splitter,
    /// Sends up to `amount` rW to `branch` and the rest to `out`.
    Branch,
    /// Adds its two inputs.
    Combiner,
    /// Uses `consumption` rW and passes the rest to `out`, if it has one.
    Consumer,
    /// Uses `consumption` rW and works while turned on, passing the rest to
    /// `out`, if it has one. Power arriving at `on` or `off` switches it, and
    /// `toggle` turns it on when it gets power and off when it loses it.
    /// Losing power turns it off. `running` is whether it starts out working.
    Appliance,
    /// Uses `consumption` rW and passes the rest to `out`. `on` and `off`
    /// switch it, and it stays switched when it loses power. After running
    /// for 5 s, `pass` gives 1 rW if it is `moving` items, and `fail` if not.
    Conveyor,
    /// Uses `consumption` rW. The other inputs pick a frame. `out` gives what
    /// is left of the input that changed last, whichever it is.
    AnimatedSign,
    /// Uses `consumption` rW and passes the rest to `out` while `ringing`.
    Telephone,
    /// Lets fluid through while on, without using power. `toggle` turns it on
    /// when it gets power and off when it loses it, and `on` is how it starts.
    /// `in` powers its pump.
    FluidSwitch,
    /// Passes `in` to `out` while switched on. `on` sets the starting position;
    /// power arriving at the `on` and `off` inputs flips it.
    Switch,
    /// Passes `in` to `out` unless `block` has power.
    Blocker,
    /// Outputs the larger input while both have power.
    And,
    /// Outputs the larger input.
    Or,
    /// Outputs whichever input has power while exactly one does.
    Xor,
    /// Remembers whether it was last set or reset, and sends `in` to `out` when
    /// set or to `inv` when reset. `toggle` flips it, and `reset` does nothing
    /// while `set` has power.
    MemoryCell,
    /// Sends `in` to `out`, or 2 rW if `in` has less, for `duration` ms after
    /// a press. Presses within 1 s of the last one are ignored.
    Button,
    /// Uses `consumption` rW like a consumer and opens or closes a door. While
    /// powered, `open` or `close` changing to a value above 0 moves the door.
    Door,
    /// Stores power from `in` and gives its full output while it holds charge.
    /// `full` gives 1 rW while it is fully charged. `charge` is how full it
    /// starts, in rW·min.
    Battery,
    /// Uses `consumption` rW and comes online 2 s after it gets enough. Each
    /// output gives 1 rW while it holds and the input is above `consumption`:
    /// `target` while online with a target, `low_ammo` at 50 rounds or fewer,
    /// and `no_ammo` with none.
    AutoTurret,
    /// Like the auto turret, but with no startup, `low_ammo` only below 5
    /// rounds and not when empty, and `out` passing on what is left of `in`
    /// after its consumption. `mode` switches what it targets and carries no
    /// power.
    SamSite,
    /// Sends `in` to `out` while on. Power arriving at `roll` turns it on or
    /// off at even odds, and at `reset` turns it off.
    Rand,
    /// Uses `consumption` rW. While powered, a vibration sends `level` rW to
    /// `out` until 3 s after the last one.
    Seismic,
    /// While `in` has power, power arriving at `trigger` sends `in` to `out`
    /// for `length` seconds. Losing power stops it.
    Timer,
    /// Counts up when power arrives at `increment`, down at `decrement`, and
    /// back to 0 at `reset`, between 0 and 999. Sends `in` to `out` once the
    /// count reaches `target`, or always with `passthrough` set.
    Counter,
    /// While it detects something and has `consumption` rW, passes `in` on,
    /// or 1 rW per player up to what is left after `consumption` if it has a
    /// `players` param.
    Detector,
    /// While stood on, sends `in` to `out`, and at least 1 rW for the first
    /// 0.5 s.
    PressurePad,
    /// Uses `consumption` rW. When the container changes, `out` gives 1 rW
    /// for 0.5 s, taken from what `passthrough` passes on.
    StorageMonitor,
    /// Uses `consumption` rW. When an alarm goes off, it rings for 5 s and
    /// passes the rest on while it does.
    Clock,
    /// Gives `output` rW while running and burns a unit of fuel every 14.4 s.
    /// Power arriving at `start` starts it if it has fuel, and at `stop`
    /// stops it. It starts running if `on` is set.
    FuelGenerator,
    /// Broadcasts on `frequency` while `in` has power.
    Broadcaster,
    /// Uses `consumption` rW and passes on the rest while something
    /// broadcasts on its `frequency`.
    Receiver,
    /// Turns on and off without using power: on while `in` has power, if it
    /// has one, and when power arrives at `on`; off when `in` loses it, and
    /// when power arrives at `off`.
    Toggled,
    /// Uses `consumption` rW and gives 1 rW on `stir` while its food needs
    /// stirring, as set by `food`. It only drains a battery once stirred.
    BiofuelGenerator,
    /// Four separate wires through a wall: each `outN` carries what `inN` gets.
    Tunnel,
    /// Uses `consumption` rW and passes on the rest while lowered. Knocked
    /// down, it gives 1 rW for 0.5 s even without power, and stands back up
    /// after 6 s. Power arriving at `reset` stands it up, at `lower` lowers it.
    ReactiveTarget,
}

/// What a battery can give and hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BatterySpec {
    /// rW given out whenever the battery holds charge.
    pub output: u32,
    /// Charge held when full, in rW·min.
    pub capacity: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// Checked in game.
    Verified,
    /// From patch notes, the official wiki or a well-maintained reference.
    Sourced,
    /// Sources disagree, or only one secondary source exists.
    Unverified,
}

/// An integer setting on a part, such as a branch's amount. A param without a
/// default must be set by every circuit that uses the part.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ParamSpec {
    pub default: Option<i64>,
    pub min: Option<i64>,
    pub max: Option<i64>,
    /// One choice for each value from `min` to `max`, when the value picks one
    /// of a few options.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Choice>,
    /// What to do when building the part in game, with `{}` for the value. Only
    /// for params a player sets; the rest stand for what happens in game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instruction: Option<String>,
}

/// A named value of a param.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub name: String,
    /// What the choice stands for in game.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub example: Option<String>,
}

impl ParamSpec {
    /// Checks `value` against the allowed range.
    pub fn check(&self, value: i64) -> Result<(), String> {
        match (self.min, self.max) {
            (Some(min), _) if value < min => Err(format!("{value} is below the minimum of {min}")),
            (_, Some(max)) if value > max => Err(format!("{value} is above the maximum of {max}")),
            _ => Ok(()),
        }
    }

    fn validate(&self) -> Result<(), String> {
        if let (Some(min), Some(max)) = (self.min, self.max) {
            if min > max {
                return Err(format!("minimum {min} is above maximum {max}"));
            }
        }
        if !self.choices.is_empty() {
            let (Some(min), Some(max)) = (self.min, self.max) else {
                return Err("choices need a minimum and maximum".into());
            };
            if self.choices.len() as i64 != max - min + 1 {
                return Err(format!(
                    "{} choices for the {} values from {min} to {max}",
                    self.choices.len(),
                    max - min + 1
                ));
            }
        }
        match self.default {
            Some(default) => self
                .check(default)
                .map_err(|reason| format!("default {reason}")),
            None => Ok(()),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("invalid rules file: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("part `{part}`: {reason}")]
    InvalidPart { part: String, reason: String },
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(body: &str) -> Result<Catalog, CatalogError> {
        Catalog::from_toml(&format!(
            "ruleset = \"test\"\n[parts.thing]\nname = \"Thing\"\nconfidence = \"sourced\"\n{body}"
        ))
    }

    #[test]
    fn vanilla_rules_load() {
        let catalog = Catalog::vanilla();
        assert_eq!(catalog.ruleset(), "vanilla-2026-12");
        assert!(catalog.iter().count() > 40);
    }

    #[test]
    fn distribution_parts_use_no_power() {
        for key in ["splitter", "branch", "root_combiner"] {
            let part = Catalog::vanilla().get(key).expect(key);
            assert_eq!(part.consumption, 0, "{key}");
        }
    }

    #[test]
    fn ceiling_light_needs_two() {
        assert_eq!(
            Catalog::vanilla()
                .get("ceiling_light")
                .map(|p| p.consumption),
            Some(2)
        );
    }

    #[test]
    fn wind_turbine_output_must_be_set() {
        let wind = Catalog::vanilla()
            .get("wind_turbine")
            .expect("wind_turbine");
        assert_eq!(wind.params["output"].default, None);
    }

    #[test]
    fn rejects_unknown_fields() {
        let err =
            part("category = \"consumer\"\nbehavior = \"consumer\"\ninputs = [\"in\"]\nwatts = 3");
        assert!(matches!(err, Err(CatalogError::Parse(_))));
    }

    #[test]
    fn rejects_control_that_is_not_an_input() {
        let err = part(
            "category = \"consumer\"\nbehavior = \"consumer\"\ninputs = [\"in\"]\ncontrols = [\"toggle\"]",
        )
        .unwrap_err();
        assert!(err.to_string().contains("control `toggle`"), "{err}");
    }

    #[test]
    fn rejects_default_outside_range() {
        let err = part(
            "category = \"source\"\nbehavior = \"source\"\noutputs = [\"out\"]\nparams.output = { default = 30, max = 20 }",
        )
        .unwrap_err();
        assert!(err.to_string().contains("above the maximum"), "{err}");
    }

    #[test]
    fn rejects_branch_without_branch_output() {
        let err = part(
            "category = \"distribution\"\nbehavior = \"branch\"\ninputs = [\"in\"]\noutputs = [\"out\"]\nparams.amount = { default = 2 }",
        )
        .unwrap_err();
        assert!(err.to_string().contains("needs inputs"), "{err}");
    }

    #[test]
    fn param_check_reports_range() {
        let spec = ParamSpec {
            default: None,
            min: Some(1),
            max: Some(10),
            choices: Vec::new(),
            instruction: None,
        };
        assert!(spec.check(0).is_err());
        assert!(spec.check(5).is_ok());
        assert!(spec.check(11).is_err());
    }

    #[test]
    fn param_choices_cover_the_range() {
        let spec = |names: &[&str]| ParamSpec {
            default: None,
            min: Some(1),
            max: Some(3),
            choices: names
                .iter()
                .map(|name| Choice {
                    name: name.to_string(),
                    example: None,
                })
                .collect(),
            instruction: None,
        };
        assert!(spec(&["Light", "Medium", "Heavy"]).validate().is_ok());
        assert!(spec(&["Light", "Heavy"]).validate().is_err());
    }

    #[test]
    fn every_port_has_a_name_from_the_game() {
        for (kind, part) in Catalog::vanilla().iter() {
            for ports in [&part.inputs, &part.outputs] {
                let mut labels: Vec<_> = ports.iter().map(|p| part.label(p)).collect();
                assert!(
                    labels.iter().all(|l| l.starts_with(char::is_uppercase)),
                    "{kind}: {labels:?}"
                );
                labels.sort_unstable();
                labels.dedup();
                assert_eq!(labels.len(), ports.len(), "{kind}: {labels:?}");
            }
        }
    }
}
