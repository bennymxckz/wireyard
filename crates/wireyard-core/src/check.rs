//! What a circuit should do, written next to it and tested as it runs.
//!
//! A check is either a part's state (`lamp on`, `bat charging`) or the power at
//! a port (`br.out >= 10`).

use std::fmt;
use std::str::FromStr;

use crate::circuit::Port;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Check {
    State {
        part: String,
        state: State,
    },
    Power {
        port: Port,
        comparison: Comparison,
        value: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    On,
    Off,
    /// A battery storing more than it gives out, or that would be if it weren't full.
    Charging,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Comparison {
    Equal,
    Less,
    AtMost,
    More,
    AtLeast,
}

impl Check {
    /// The part the check is about.
    pub fn part(&self) -> &str {
        match self {
            Check::State { part, .. } => part,
            Check::Power { port, .. } => &port.part,
        }
    }
}

impl Comparison {
    pub fn holds(self, left: u32, right: u32) -> bool {
        match self {
            Comparison::Equal => left == right,
            Comparison::Less => left < right,
            Comparison::AtMost => left <= right,
            Comparison::More => left > right,
            Comparison::AtLeast => left >= right,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a check; write it like `lamp on`, `bat charging` or `br.out >= 10`")]
pub struct InvalidCheck(pub String);

impl FromStr for Check {
    type Err = InvalidCheck;

    fn from_str(s: &str) -> Result<Check, InvalidCheck> {
        let invalid = || InvalidCheck(s.to_owned());
        let words: Vec<&str> = s.split_whitespace().collect();
        match words[..] {
            [part, state] if !part.contains('.') => Ok(Check::State {
                part: part.to_owned(),
                state: match state {
                    "on" => State::On,
                    "off" => State::Off,
                    "charging" => State::Charging,
                    _ => return Err(invalid()),
                },
            }),
            [port, comparison, value] => Ok(Check::Power {
                port: port.parse().map_err(|_| invalid())?,
                comparison: match comparison {
                    "=" => Comparison::Equal,
                    "<" => Comparison::Less,
                    "<=" => Comparison::AtMost,
                    ">" => Comparison::More,
                    ">=" => Comparison::AtLeast,
                    _ => return Err(invalid()),
                },
                value: value.parse().map_err(|_| invalid())?,
            }),
            _ => Err(invalid()),
        }
    }
}

impl fmt::Display for Check {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Check::State { part, state } => {
                let state = match state {
                    State::On => "on",
                    State::Off => "off",
                    State::Charging => "charging",
                };
                write!(f, "{part} {state}")
            }
            Check::Power {
                port,
                comparison,
                value,
            } => {
                let comparison = match comparison {
                    Comparison::Equal => "=",
                    Comparison::Less => "<",
                    Comparison::AtMost => "<=",
                    Comparison::More => ">",
                    Comparison::AtLeast => ">=",
                };
                write!(f, "{port} {comparison} {value}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_what_it_reads() {
        for check in [
            "lamp on",
            "lamp off",
            "bat charging",
            "br.out = 10",
            "br.out < 10",
            "br.out <= 10",
            "br.out > 10",
            "br.out >= 10",
        ] {
            assert_eq!(check.parse::<Check>().unwrap().to_string(), check);
        }
    }

    #[test]
    fn refuses_anything_else() {
        for check in [
            "",
            "lamp",
            "lamp lit",
            "lamp.in on",
            "br >= 10",
            "br.out == 10",
            "br.out = -1",
            "br.out = ten",
            "br.out = 10 rW",
        ] {
            assert!(check.parse::<Check>().is_err(), "{check}");
        }
    }
}
