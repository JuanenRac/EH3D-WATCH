// =============================================================================
// EH3D-WATCH - src/stop.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! "Pause all": a soft stop made of the pauses the server offers, one request for each job. It never asks for a stop of every machine, an emergency stop or the cancel of a job
//! (on a laser the cancel is an emergency stop that latches the machine). This file reads the lists of the server, with limits, and says how each machine ended. A machine
//! counts as standing still only when the server says its job is paused or that it has none. It is not an emergency stop.

use crate::error::WatchError;
use crate::fleet::{safe_id, MAX_ID_CHARS};
use serde_json::Value;

/// The most entries of a list that is read.
pub const MAX_ENTRIES: usize = 4096;

/// The kinds of station that only read files and make reports: they move nothing, so there is nothing of theirs to pause.
const STATIONS: [&str; 5] = ["cad", "cam", "gerber", "pcb", "vision"];

/// The kind whose jobs are the ones of the fleet, paused from there.
const FLEET_KIND: &str = "bungard";

/// How "pause all" ended for one machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// The job waits for the operator at the machine: the server took the pause, and somebody still has to go to the machine.
    WaitsOperator,
    /// The server says the job is paused.
    Paused,
    /// The job was paused already.
    AlreadyPaused,
    /// The server took the pause and has not said that the machine holds.
    Asked,
    /// The server has no job on it: nothing was sent.
    NoJob,
    /// The server offers no pause for this machine: nothing was sent.
    NoPause,
    /// The server refused the pause.
    Refused,
    /// The pause could not be delivered.
    NotReached,
}

impl Outcome {
    /// Whether a person has to look at the machine: every outcome but `paused`, `already paused` and `no job`.
    pub fn needs_attention(self) -> bool {
        !matches!(
            self,
            Outcome::Paused | Outcome::AlreadyPaused | Outcome::NoJob
        )
    }
}

/// What became of one machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Halted {
    /// The name for a person (the identifier when there is no name).
    pub name: String,
    /// How it ended.
    pub outcome: Outcome,
}

/// The result of "pause all".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StopReport {
    /// The machines, in the order they were asked.
    pub machines: Vec<Halted>,
    /// Whether some list of machines could not be read, so that a machine may be missing from `machines`.
    pub unread: bool,
}

impl StopReport {
    /// Adds a machine.
    pub fn add(&mut self, name: impl Into<String>, outcome: Outcome) {
        self.machines.push(Halted {
            name: name.into(),
            outcome,
        });
    }

    /// Whether a person has to look: a machine that is not standing for sure, or a list that could not be read.
    pub fn needs_attention(&self) -> bool {
        self.unread || self.machines.iter().any(|m| m.outcome.needs_attention())
    }
}

/// One machine of `GET /api/v1/work/machines` that may have something to pause.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkMachine {
    /// The identifier, when it is safe to put in an address.
    pub id: Option<String>,
    /// The name for a person.
    pub name: String,
    /// The kind (`cnc`, `laser`, `printer3d`, `pnp`, `bambu`, ...).
    pub kind: String,
    /// The word the server says for what it is doing, when it says one.
    pub state: Option<String>,
    /// The active job: `Ok(None)` when there is none, `Err` when its identifier cannot be put in an address.
    pub job: Result<Option<String>, ()>,
    /// Whether the kind says it can pause a job of the queue.
    pub pauses: bool,
    /// Whether the server takes a print order (pause) for this Bambu printer now.
    pub print_control: bool,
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

fn name_of(item: &Value) -> String {
    shown(item.get("name"))
        .or_else(|| shown(item.get("id")))
        .unwrap_or_else(|| "?".to_string())
}

fn list(body: &str, key: &str, max_body_bytes: usize) -> Result<Vec<Value>, WatchError> {
    if body.len() > max_body_bytes {
        return Err(input(format!(
            "the answer is larger than {max_body_bytes} bytes"
        )));
    }
    let mut value: Value =
        serde_json::from_str(body).map_err(|e| input(format!("not JSON: {e}")))?;
    let Some(Value::Array(entries)) = value.get_mut(key).map(Value::take) else {
        return Err(input(format!("the answer has no list of {key}")));
    };
    if entries.len() > MAX_ENTRIES {
        return Err(input(format!("more than {MAX_ENTRIES} {key}")));
    }
    Ok(entries)
}

/// Reads `GET /api/v1/work/machines`. The stations that move nothing and the machines of the fleet are left out.
pub fn work_machines(body: &str, max_body_bytes: usize) -> Result<Vec<WorkMachine>, WatchError> {
    let mut out = Vec::new();
    for item in list(body, "machines", max_body_bytes)? {
        let kind = item
            .get("plugin")
            .and_then(Value::as_str)
            .ok_or_else(|| input("a machine has no kind"))?;
        if kind == FLEET_KIND || STATIONS.contains(&kind) {
            continue;
        }
        let job = match item.get("job") {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(id)) if safe_id(id) => Ok(Some(id.clone())),
            Some(_) => Err(()),
        };
        let print_control = item
            .pointer("/detail/open_groups")
            .and_then(Value::as_array)
            .is_some_and(|groups| groups.iter().any(|g| g == "print_control"));
        out.push(WorkMachine {
            id: item
                .get("id")
                .and_then(Value::as_str)
                .filter(|id| safe_id(id))
                .map(str::to_string),
            name: name_of(&item),
            kind: kind.to_string(),
            state: shown(item.get("state")),
            job,
            pauses: item
                .pointer("/capabilities/pause")
                .and_then(Value::as_str)
                .is_some_and(|p| p != "none"),
            print_control,
        });
    }
    Ok(out)
}

/// Reads `GET /api/v1/printers` or `GET /api/v1/pnp/nodes`: the names of the entries that are on and that the server can only watch. An entry of a machine of a plugin
/// (`"origin": "machine"`) is left out: it is in the list of the work machines.
pub fn watched(body: &str, key: &str, max_body_bytes: usize) -> Result<Vec<String>, WatchError> {
    Ok(list(body, key, max_body_bytes)?
        .iter()
        .filter(|p| p.get("enabled") != Some(&Value::Bool(false)))
        .filter(|p| p.get("origin").and_then(Value::as_str) != Some("machine"))
        .map(name_of)
        .collect())
}

/// Whether a job, as the server shows it, is paused.
pub fn says_paused(body: &str, max_body_bytes: usize) -> bool {
    body.len() <= max_body_bytes
        && serde_json::from_str::<Value>(body)
            .is_ok_and(|v| v.get("state").and_then(Value::as_str) == Some("paused"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIG: usize = 262_144;

    #[test]
    fn only_paused_and_no_job_need_no_look() {
        for (outcome, look) in [
            (Outcome::Paused, false),
            (Outcome::AlreadyPaused, false),
            (Outcome::NoJob, false),
            (Outcome::WaitsOperator, true),
            (Outcome::Asked, true),
            (Outcome::NoPause, true),
            (Outcome::Refused, true),
            (Outcome::NotReached, true),
        ] {
            let mut report = StopReport::default();
            report.add("m", outcome);
            assert_eq!(report.needs_attention(), look, "{outcome:?}");
        }
        let unread = StopReport {
            unread: true,
            ..StopReport::default()
        };
        assert!(unread.needs_attention());
    }

    #[test]
    fn the_work_machines_are_read_without_the_stations_and_the_fleet() {
        let body = r#"{"machines":[
            {"id":"b","plugin":"bungard","job":"j"},
            {"id":"g","plugin":"gerber","job":"j"},
            {"id":"c","name":"CNC","plugin":"cnc","job":"j-1","capabilities":{"pause":"all"}},
            {"id":"p","plugin":"bambu","job":null,"capabilities":{"pause":"none"},"detail":{"open_groups":["print_control"]}},
            {"id":"../x","name":"Odd","plugin":"laser","job":"../y","capabilities":{"pause":"all"}}]}"#;
        let found = work_machines(body, BIG).unwrap();
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].job, Ok(Some("j-1".into())));
        assert!(found[0].pauses && !found[0].print_control);
        assert!(!found[1].pauses && found[1].print_control);
        assert_eq!(found[1].name, "p");
        assert_eq!((found[2].id.clone(), found[2].job.clone()), (None, Err(())));
    }

    #[test]
    fn a_printer_of_the_list_that_is_on_is_watched_only() {
        let body = r#"{"printers":[{"id":"a","name":"A\u0007","enabled":true},{"id":"b","enabled":false},{"id":"c","origin":"machine","enabled":true}]}"#;
        assert_eq!(watched(body, "printers", BIG).unwrap(), ["A"]);
    }

    #[test]
    fn a_damaged_list_is_an_error() {
        for body in [
            "",
            "<html>",
            "{}",
            r#"{"machines":{}}"#,
            r#"{"machines":[{"id":"m"}]}"#,
        ] {
            let why = work_machines(body, BIG).unwrap_err();
            assert!(matches!(why, WatchError::Input(_)), "{body}: {why}");
        }
        let ok = r#"{"nodes":[]}"#;
        assert!(watched(ok, "nodes", ok.len()).is_ok());
        assert!(watched(ok, "nodes", ok.len() - 1).is_err());
        let many = vec!["{}"; MAX_ENTRIES + 1].join(",");
        assert!(watched(&format!(r#"{{"nodes":[{many}]}}"#), "nodes", BIG).is_err());
    }

    #[test]
    fn a_job_is_paused_only_when_the_server_says_the_word() {
        assert!(says_paused(r#"{"state":"paused"}"#, BIG));
        for body in [r#"{"state":"running"}"#, r#"{"ok":true}"#, "paused", ""] {
            assert!(!says_paused(body, BIG), "{body}");
        }
    }
}
