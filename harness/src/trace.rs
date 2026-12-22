//! A recording of a run: which values changed, and when.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::Result;

/// The plugin writes this, and [`crate::model`] writes the same shape so the
/// two can be compared.
#[derive(Debug, Default, Clone, Deserialize, Serialize)]
pub struct Trace {
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The server's `ioentity.responsetime`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub responsetime: Option<f64>,
    #[serde(
        default,
        rename = "targetFrameRate",
        skip_serializing_if = "Option::is_none"
    )]
    pub target_frame_rate: Option<i64>,
    /// The version of the game, as the server prints it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<String>,
    /// The first sample holds every value; later ones only what changed.
    #[serde(default)]
    pub samples: Vec<Sample>,
    #[serde(default)]
    pub events: Vec<Event>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Sample {
    /// Seconds since recording started.
    pub t: f64,
    pub frame: u64,
    pub values: BTreeMap<String, i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Event {
    pub t: f64,
    pub frame: u64,
    pub part: String,
    pub action: String,
    pub value: i64,
}

/// A signal's value when recording started and each change after that.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Timeline {
    pub start: i64,
    pub changes: Vec<(f64, i64)>,
}

impl Trace {
    pub fn load(path: &Path) -> Result<Trace> {
        let json = std::fs::read_to_string(path)
            .map_err(|e| format!("no recording at {}: {e}", path.display()))?;
        Ok(serde_json::from_str(&json)?)
    }

    /// Writes one sample to a line, so that a new recording has a readable diff.
    pub fn to_json(&self) -> Result<String> {
        let json = serde_json::to_string(self)?;
        Ok(json.replace("{\"t\":", "\n{\"t\":") + "\n")
    }

    pub fn timeline(&self, signal: &str) -> Option<Timeline> {
        let mut timeline: Option<Timeline> = None;
        for (i, sample) in self.samples.iter().enumerate() {
            let Some(&value) = sample.values.get(signal) else {
                continue;
            };
            match &mut timeline {
                None if i == 0 => {
                    timeline = Some(Timeline {
                        start: value,
                        changes: Vec::new(),
                    });
                }
                None => {
                    timeline = Some(Timeline {
                        start: 0,
                        changes: vec![(sample.t, value)],
                    });
                }
                Some(timeline) => timeline.changes.push((sample.t, value)),
            }
        }
        timeline
    }
}

impl Timeline {
    /// The lowest and highest value between two moments.
    pub fn range(&self, from: f64, to: f64) -> (i64, i64) {
        let mut value = self.start;
        for &(_, v) in self.changes.iter().take_while(|(t, _)| *t <= from) {
            value = v;
        }
        let inside = self.changes.iter().filter(|(t, _)| *t > from && *t <= to);
        inside.fold((value, value), |(low, high), &(_, v)| {
            (low.min(v), high.max(v))
        })
    }

    /// How long each stretch of power above 0 lasted, in seconds. A stretch
    /// still going when recording stopped isn't counted.
    pub fn pulses(&self) -> Vec<f64> {
        let mut pulses = Vec::new();
        let mut rose = (self.start > 0).then_some(f64::NAN);
        for &(t, value) in &self.changes {
            match (rose, value > 0) {
                (None, true) => rose = Some(t),
                (Some(start), false) => {
                    if !start.is_nan() {
                        pulses.push(t - start);
                    }
                    rose = None;
                }
                _ => {}
            }
        }
        pulses
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(t: f64, values: &[(&str, i64)]) -> Sample {
        Sample {
            t,
            frame: 0,
            values: values.iter().map(|&(k, v)| (k.to_owned(), v)).collect(),
        }
    }

    #[test]
    fn builds_a_timeline_from_deltas() {
        let trace = Trace {
            samples: vec![
                sample(0.0, &[("a.out", 0), ("b.out", 5)]),
                sample(0.5, &[("a.out", 10)]),
                sample(0.75, &[("a.out", 0), ("b.out", 0)]),
            ],
            ..Trace::default()
        };
        assert_eq!(
            trace.timeline("a.out"),
            Some(Timeline {
                start: 0,
                changes: vec![(0.5, 10), (0.75, 0)]
            })
        );
        assert_eq!(trace.timeline("c.out"), None);
    }

    #[test]
    fn measures_pulses() {
        let timeline = Timeline {
            start: 3,
            changes: vec![(0.2, 0), (1.0, 2), (1.5, 0), (2.0, 4)],
        };
        assert_eq!(timeline.pulses(), [0.5]);
    }
}
