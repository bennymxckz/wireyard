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
                (Some(g), Some(s)) if signal.ends_with(":charge") => judge_charge(g, s, tolerance),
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

/// A battery counts seconds from when it was placed, so its charge steps at other
/// moments than the simulator's. It matches when it takes the same steps, or when
/// it is never further off than the tolerance allows. The last moments don't count,
/// since the recording may end just before a step.
fn judge_charge(game: &Timeline, sim: &Timeline, tolerance: f64) -> Verdict {
    if same_steps(game, sim, tolerance) {
        return Verdict::Match;
    }
    let times = || game.changes.iter().chain(&sim.changes).map(|&(t, _)| t);
    let end = times().fold(0.0, f64::max) - tolerance;
    let matches = times().filter(|&t| t <= end).all(|t| {
        let (low, high) = game.range(t - tolerance, t + tolerance);
        (low..=high).contains(&sim.range(t, t).0)
    });
    if matches {
        Verdict::Match
    } else {
        Verdict::Values
    }
}

/// Whether one timeline is the other with a step more or less at either end.
fn same_steps(game: &Timeline, sim: &Timeline, tolerance: f64) -> bool {
    let steps = |t: &Timeline| -> Vec<(f64, i64)> {
        std::iter::once((0.0, t.start))
            .chain(t.changes.iter().copied())
            .collect()
    };
    let (game, sim) = (steps(game), steps(sim));
    (0..=1).any(|skip| {
        [(&game[..], &sim[..]), (&sim[..], &game[..])]
            .into_iter()
            .any(|(ahead, behind)| {
                let behind = behind.get(skip..).unwrap_or_default();
                let pairs = ahead.iter().zip(behind);
                ahead.len().abs_diff(behind.len()) <= 1
                    && pairs
                        .enumerate()
                        .all(|(i, (a, b))| a.1 == b.1 && (i == 0 || (a.0 - b.0).abs() <= tolerance))
            })
    })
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
    fn charge_may_step_at_other_moments() {
        let steps = |first: f64, step: i64| {
            let changes: Vec<_> = (1..6).map(|n| (first + n as f64, 60 - n * step)).collect();
            timeline(60, &changes)
        };
        let game = steps(0.4, 10);
        assert_eq!(judge_charge(&game, &steps(0.9, 10), 1.0), Verdict::Match);
        assert_eq!(judge_charge(&game, &steps(0.9, 5), 1.0), Verdict::Values);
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
