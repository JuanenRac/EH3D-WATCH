// =============================================================================
// EH3D-WATCH - src/stop.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The answer of `POST /api/v1/stop-all` of the server, read with limits: how the software stop of each machine ended. A machine counts as standing only when the server says
//! `stopped` or `idle`; any other word, one of a newer server included, asks for a person to look at the machine. It is not an emergency stop.

use crate::error::WatchError;
use crate::fleet::MAX_ID_CHARS;
use serde_json::Value;

/// How the stop of one machine ended, as the server says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Something read back says that it stands.
    Stopped,
    /// The server had no job on it and sent nothing.
    Idle,
    /// The order went out and nothing confirmed it.
    Asked,
    /// The order could not be delivered.
    NotReached,
    /// The server has no way, or is not allowed, to stop it.
    Refused,
    /// The stop failed in the server.
    Failed,
    /// No answer in time.
    NoAnswer,
    /// A word that this version does not know.
    Unknown,
}

impl Outcome {
    fn from_word(word: &str) -> Outcome {
        match word {
            "stopped" => Outcome::Stopped,
            "idle" => Outcome::Idle,
            "asked" => Outcome::Asked,
            "not_reached" => Outcome::NotReached,
            "refused" => Outcome::Refused,
            "error" => Outcome::Failed,
            "no_answer" => Outcome::NoAnswer,
            _ => Outcome::Unknown,
        }
    }

    /// Whether a person has to look at the machine: every outcome but `stopped` and `idle`.
    pub fn needs_attention(self) -> bool {
        !matches!(self, Outcome::Stopped | Outcome::Idle)
    }
}

/// The stop of one machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Halted {
    /// The name for a person (the identifier when there is no name).
    pub name: String,
    /// How it ended.
    pub outcome: Outcome,
}

/// The stop of every machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StopReport {
    /// The machines, in the order of the answer.
    pub machines: Vec<Halted>,
    /// Whether the server, or any outcome of the list, asks for a person to look.
    pub needs_attention: bool,
}

fn input(why: impl Into<String>) -> WatchError {
    WatchError::Input(why.into())
}

fn shown(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(|s| {
            s.chars()
                .filter(|c| !c.is_control())
                .take(MAX_ID_CHARS)
                .collect::<String>()
        })
        .filter(|s| !s.trim().is_empty())
}

impl StopReport {
    /// Reads the answer of the stop: at most `max_body_bytes` of text, a list `machines` of at most 4096 entries, each with its `outcome`.
    pub fn parse(body: &str, max_body_bytes: usize) -> Result<StopReport, WatchError> {
        if body.len() > max_body_bytes {
            return Err(input(format!(
                "the answer is larger than {max_body_bytes} bytes"
            )));
        }
        let value: Value =
            serde_json::from_str(body).map_err(|e| input(format!("not JSON: {e}")))?;
        let list = value
            .get("machines")
            .and_then(Value::as_array)
            .ok_or_else(|| input("the answer has no list of machines"))?;
        if list.len() > 4096 {
            return Err(input("more than 4096 machines"));
        }
        let mut machines = Vec::with_capacity(list.len());
        for item in list {
            let outcome = item
                .get("outcome")
                .and_then(Value::as_str)
                .ok_or_else(|| input("a machine has no outcome"))?;
            machines.push(Halted {
                name: shown(item.get("name"))
                    .or_else(|| shown(item.get("id")))
                    .unwrap_or_else(|| "?".to_string()),
                outcome: Outcome::from_word(outcome),
            });
        }
        let needs_attention = value.get("needs_attention").and_then(Value::as_bool) == Some(true)
            || machines.iter().any(|m| m.outcome.needs_attention());
        Ok(StopReport {
            machines,
            needs_attention,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIG: usize = 262_144;

    #[test]
    fn every_word_of_the_server_is_read_and_only_two_need_no_look() {
        for (word, outcome) in [
            ("stopped", Outcome::Stopped),
            ("idle", Outcome::Idle),
            ("asked", Outcome::Asked),
            ("not_reached", Outcome::NotReached),
            ("refused", Outcome::Refused),
            ("error", Outcome::Failed),
            ("no_answer", Outcome::NoAnswer),
            ("melted", Outcome::Unknown),
        ] {
            let body = format!(
                r#"{{"needs_attention":false,"machines":[{{"id":"m","outcome":"{word}"}}]}}"#
            );
            let report = StopReport::parse(&body, BIG).unwrap();
            assert_eq!(report.machines[0].outcome, outcome, "{word}");
            assert_eq!(report.machines[0].name, "m");
            assert_eq!(
                report.needs_attention,
                !matches!(word, "stopped" | "idle"),
                "{word}"
            );
        }
    }

    #[test]
    fn the_flag_of_the_server_is_never_lowered() {
        let body = r#"{"needs_attention":true,"machines":[{"id":"m","outcome":"stopped"}]}"#;
        assert!(StopReport::parse(body, BIG).unwrap().needs_attention);
    }

    #[test]
    fn a_damaged_report_is_an_error_and_never_a_stop() {
        for body in [
            "",
            "<html>",
            "{}",
            r#"{"machines":{}}"#,
            r#"{"machines":[{"id":"m"}]}"#,
            r#"{"machines":[{"id":"m","outcome":1}]}"#,
        ] {
            let why = StopReport::parse(body, BIG).unwrap_err();
            assert!(matches!(why, WatchError::Input(_)), "{body}: {why}");
        }
        let ok = r#"{"machines":[]}"#;
        assert!(StopReport::parse(ok, ok.len()).is_ok());
        assert!(StopReport::parse(ok, ok.len() - 1).is_err());
        let many = vec![r#"{"outcome":"idle"}"#; 4097].join(",");
        assert!(StopReport::parse(&format!(r#"{{"machines":[{many}]}}"#), 4_194_304).is_err());
    }

    #[test]
    fn a_name_loses_its_control_characters_and_has_a_stand_in() {
        let body =
            "{\"machines\":[{\"name\":\"A\\u0007B\",\"outcome\":\"idle\"},{\"outcome\":\"idle\"}]}";
        let report = StopReport::parse(body, BIG).unwrap();
        assert_eq!(report.machines[0].name, "AB");
        assert_eq!(report.machines[1].name, "?");
    }
}
