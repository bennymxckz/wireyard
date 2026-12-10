//! Compares what the game did with what the simulator predicts.

use std::fmt::{self, Write};

use crate::trace::{Timeline, Trace};

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Match,
    /// Same values in the same order, but a change came too early or late.
    Timing {
        worst: f64,
    },
    Values,
    NotRecorded,
}

#[derive(Debug, Clone)]
pub struct Row {
    pub signal: String,
    pub game: Option<Timeline>,
    pub sim: Option<Timeline>,
    pub verdict: Verdict,
}

pub fn compare(game: &Trace, sim: &Trace, signals: &[String], tolerance: f64) -> Vec<Row> {
    signals
        .iter()
        .map(|signal| {
            let (game, sim) = (game.timeline(signal), sim.timeline(signal));
            let verdict = match (&game, &sim) {
                (Some(g), Some(s)) => judge(g, s, tolerance),
                _ => Verdict::NotRecorded,
            };
            Row {
                signal: signal.clone(),
                game,
                sim,
                verdict,
            }
        })
        .collect()
}

fn judge(game: &Timeline, sim: &Timeline, tolerance: f64) -> Verdict {
    let values = |t: &Timeline| {
        std::iter::once(t.start)
            .chain(t.changes.iter().map(|&(_, v)| v))
            .collect::<Vec<_>>()
    };
    if values(game) != values(sim) {
        return Verdict::Values;
    }
    let worst = game
        .changes
        .iter()
        .zip(&sim.changes)
        .map(|(g, s)| (g.0 - s.0).abs())
        .fold(0.0, f64::max);
    if worst > tolerance {
        Verdict::Timing { worst }
    } else {
        Verdict::Match
    }
}

impl fmt::Display for Row {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let verdict = match self.verdict {
            Verdict::Match => "match".to_owned(),
            Verdict::Timing { worst } => format!("timing (off by {worst:.3} s)"),
            Verdict::Values => "values differ".to_owned(),
            Verdict::NotRecorded => "not recorded".to_owned(),
        };
        writeln!(f, "{}: {verdict}", self.signal)?;
        for (label, timeline) in [("game", &self.game), ("sim ", &self.sim)] {
            write!(f, "  {label} ")?;
            match timeline {
                None => writeln!(f, "-")?,
                Some(t) => writeln!(f, "{}", describe(t))?,
            }
        }
        Ok(())
    }
}

fn describe(timeline: &Timeline) -> String {
    let mut out = format!("{}", timeline.start);
    for (t, value) in &timeline.changes {
        let _ = write!(out, ", {value} at {t:.3}");
    }
    let pulses = timeline.pulses();
    if !pulses.is_empty() {
        let pulses: Vec<String> = pulses.iter().map(|p| format!("{p:.3} s")).collect();
        let _ = write!(out, " (pulses: {})", pulses.join(", "));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timeline(start: i64, changes: &[(f64, i64)]) -> Timeline {
        Timeline {
            start,
            changes: changes.to_vec(),
        }
    }

    #[test]
    fn matches_within_tolerance() {
        let game = timeline(0, &[(0.52, 1), (3.55, 0)]);
        let sim = timeline(0, &[(0.6, 1), (3.6, 0)]);
        assert_eq!(judge(&game, &sim, 0.15), Verdict::Match);
    }

    #[test]
    fn reports_late_changes() {
        let game = timeline(0, &[(1.5, 1)]);
        let sim = timeline(0, &[(0.6, 1)]);
        assert!(matches!(
            judge(&game, &sim, 0.15),
            Verdict::Timing { worst } if (worst - 0.9).abs() < 1e-9
        ));
    }

    #[test]
    fn reports_different_values() {
        let game = timeline(0, &[(0.5, 10), (1.0, 0)]);
        let sim = timeline(0, &[(0.5, 10)]);
        assert_eq!(judge(&game, &sim, 0.15), Verdict::Values);
    }
}
