// =============================================================================
// EH3D-WATCH - src/fleet.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The answer of `GET /api/v1/fleet` of the server, read with limits: what the watch shows of each machine. Anything that does not fit is an error with its reason, never a guess.

use crate::error::WatchError;
use serde_json::Value;

/// The longest identifier of a machine or a job that is accepted.
pub const MAX_ID_CHARS: usize = 64;

/// What a machine is doing, as the server says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// Nothing is running.
    Idle,
    /// A job is running.
    Busy,
    /// A job waits for the operator.
    Waiting,
    /// A word of a newer server that this version does not know.
    Other(String),
}

/// What a job that waits for the operator asks for. It is only told: nothing is answered from the watch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ask {
    /// Change the tool, to the one with this number when the server says it.
    ToolChange(Option<u8>),
    /// Start the spindle.
    SpindleStart,
    /// Say that the job goes on.
    Resume,
    /// Say yes to the spindle or the laser switching on again.
    SwitchOn,
    /// Say yes to the tool going down into the work.
    Plunge,
    /// Something this version does not know.
    Other,
}

/// The job that is active on a machine.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    /// The identifier of the job, safe to put in an address.
    pub id: String,
    /// How far it is, from 0 to 100.
    pub percent: f64,
    /// Whether the job is held (a `pause` that is not null or false and is not a question for the operator).
    pub held: bool,
    /// What the operator is asked at the machine, when the job waits for that.
    pub asks: Option<Ask>,
}

/// One machine of the workshop.
#[derive(Debug, Clone, PartialEq)]
pub struct Machine {
    /// The identifier, safe to put in an address.
    pub id: String,
    /// The name for a person.
    pub name: String,
    /// What it is doing.
    pub state: State,
    /// Its active job, if any.
    pub job: Option<Job>,
}

/// A machine that is not in the fleet: one of the work queue, or a printer or a node the server only watches. It is only told: no order is offered for it alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Other {
    /// The name for a person.
    pub name: String,
    /// What it is doing, when the server says it.
    pub state: Option<State>,
}

/// The machines of the workshop.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Fleet {
    /// The machines, in the order of the answer.
    pub machines: Vec<Machine>,
    /// The machines of the other lists of the server. [`Fleet::parse`] reads only the fleet and leaves it empty.
    pub others: Vec<Other>,
    /// Whether one of the other lists could not be read, so that a machine may be missing.
    pub unread: bool,
}

impl State {
    /// The state a word of the server says.
    pub fn from_word(word: &str) -> State {
        match word {
            "idle" => State::Idle,
            "busy" => State::Busy,
            "waiting" => State::Waiting,
            other => State::Other(other.chars().filter(|c| !c.is_control()).take(16).collect()),
        }
    }
}

/// Whether `id` can be put in the path of an address: letters, digits, `-`, `_` and `.` only, not empty, not longer than [`MAX_ID_CHARS`] and not made of dots.
pub fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && id.chars().count() <= MAX_ID_CHARS
        && id.chars().any(|c| c != '.')
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn input(why: impl Into<String>) -> WatchError {
    WatchError::Input(why.into())
}

/// What the `pause` of a job asks the operator. `waiting` is whether the machine is said to wait; a pause of the kind `hold` is the
/// operator's own, so it is a held job and no question.
fn asks_of(pause: Option<&Value>, waiting: bool) -> Option<Ask> {
    let flag = |key: &str| pause.and_then(|p| p.get(key)) == Some(&Value::Bool(true));
    match pause.and_then(|p| text(p, "kind")) {
        Some("hold") => None,
        Some("tool_change") => Some(Ask::ToolChange(
            pause
                .and_then(|p| p.get("tool"))
                .and_then(Value::as_u64)
                .and_then(|t| u8::try_from(t).ok()),
        )),
        Some("spindle_start") => Some(Ask::SpindleStart),
        Some("resume") if flag("power_on") => Some(Ask::SwitchOn),
        Some("resume") if flag("plunge") => Some(Ask::Plunge),
        Some("resume") => Some(Ask::Resume),
        _ => waiting.then_some(Ask::Other),
    }
}

fn job_of(machine_id: &str, value: &Value, waiting: bool) -> Result<Option<Job>, WatchError> {
    if value.is_null() {
        return Ok(None);
    }
    if !value.is_object() {
        return Err(input(format!("{machine_id}: job is not an object")));
    }
    let id = text(value, "id").ok_or_else(|| input(format!("{machine_id}: the job has no id")))?;
    if !safe_id(id) {
        return Err(input(format!(
            "{machine_id}: the id of the job is not safe"
        )));
    }
    let percent = match value.get("percent") {
        None | Some(Value::Null) => 0.0,
        Some(p) => p
            .as_f64()
            .filter(|p| p.is_finite() && (0.0..=100.0).contains(p))
            .ok_or_else(|| {
                input(format!(
                    "{machine_id}: percent is not a number from 0 to 100"
                ))
            })?,
    };
    let asks = asks_of(value.get("pause"), waiting);
    let held = asks.is_none()
        && !matches!(
            value.get("pause"),
            None | Some(Value::Null | Value::Bool(false))
        );
    Ok(Some(Job {
        id: id.to_string(),
        percent,
        held,
        asks,
    }))
}

impl Fleet {
    /// Reads the answer of the fleet: at most `max_body_bytes` of text, a list `machines` of at most 4096 entries, every identifier safe and no machine twice.
    pub fn parse(body: &str, max_body_bytes: usize) -> Result<Fleet, WatchError> {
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
        let mut machines: Vec<Machine> = Vec::with_capacity(list.len());
        for item in list {
            let id = text(item, "id").ok_or_else(|| input("a machine has no id"))?;
            if !safe_id(id) {
                return Err(input("the id of a machine is not safe"));
            }
            if machines.iter().any(|m| m.id == id) {
                return Err(input(format!("{id}: the machine is listed twice")));
            }
            let name = text(item, "name")
                .filter(|n| !n.trim().is_empty())
                .unwrap_or(id)
                .chars()
                .filter(|c| !c.is_control())
                .take(MAX_ID_CHARS)
                .collect();
            let Some(word) = text(item, "state") else {
                return Err(input(format!("{id}: the machine has no state")));
            };
            let state = State::from_word(word);
            let job = job_of(
                id,
                item.get("job").unwrap_or(&Value::Null),
                state == State::Waiting,
            )?;
            machines.push(Machine {
                id: id.to_string(),
                name,
                state,
                job,
            });
        }
        Ok(Fleet {
            machines,
            ..Fleet::default()
        })
    }

    /// The machine with this identifier.
    pub fn machine(&self, id: &str) -> Option<&Machine> {
        self.machines.iter().find(|m| m.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIG: usize = 262_144;

    #[test]
    fn a_fleet_is_read_with_its_machines_and_jobs() {
        let body = r#"{"machines":[
            {"id":"m1","name":"Router","state":"busy","job":{"id":"j-1","percent":42.5,"pause":null}},
            {"id":"m2","name":"","state":"idle","job":null},
            {"id":"m3","state":"waiting"}],"summary":{"idle":1}}"#;
        let fleet = Fleet::parse(body, BIG).unwrap();
        assert_eq!(fleet.machines.len(), 3);
        let m1 = fleet.machine("m1").unwrap();
        assert_eq!(m1.state, State::Busy);
        assert_eq!(m1.job.as_ref().unwrap().percent, 42.5);
        assert!(!m1.job.as_ref().unwrap().held);
        assert_eq!(fleet.machine("m2").unwrap().name, "m2");
        assert_eq!(fleet.machine("m3").unwrap().state, State::Waiting);
        assert!(fleet.machine("m4").is_none());
    }

    #[test]
    fn a_pause_that_is_not_null_or_false_means_held() {
        for (pause, held) in [
            ("null", false),
            ("false", false),
            ("true", true),
            (r#"{"reason":"operator"}"#, true),
            ("0", true),
        ] {
            let body = format!(
                r#"{{"machines":[{{"id":"m","state":"busy","job":{{"id":"j","pause":{pause}}}}}]}}"#
            );
            let fleet = Fleet::parse(&body, BIG).unwrap();
            assert_eq!(
                fleet.machines[0].job.as_ref().unwrap().held,
                held,
                "{pause}"
            );
        }
    }

    #[test]
    fn a_question_for_the_operator_is_told_apart_from_a_held_job() {
        let job = |state: &str, pause: &str| {
            let body = format!(
                r#"{{"machines":[{{"id":"m","state":"{state}","job":{{"id":"j","pause":{pause}}}}}]}}"#
            );
            let fleet = Fleet::parse(&body, BIG).unwrap();
            let job = fleet.machines[0].job.clone().unwrap();
            (job.asks, job.held)
        };
        for (pause, asks) in [
            (
                r#"{"kind":"tool_change","tool":3}"#,
                Ask::ToolChange(Some(3)),
            ),
            (
                r#"{"kind":"tool_change","tool":999}"#,
                Ask::ToolChange(None),
            ),
            (r#"{"kind":"spindle_start","tool":null}"#, Ask::SpindleStart),
            (r#"{"kind":"resume"}"#, Ask::Resume),
            (r#"{"kind":"resume","power_on":true}"#, Ask::SwitchOn),
            (r#"{"kind":"resume","plunge":true}"#, Ask::Plunge),
            (r#"{"kind":"something_new"}"#, Ask::Other),
            ("null", Ask::Other),
        ] {
            assert_eq!(job("waiting", pause), (Some(asks), false), "{pause}");
        }
        // the operator's own pause is a held job, not a question
        assert_eq!(job("waiting", r#"{"kind":"hold"}"#), (None, true));
        assert_eq!(job("busy", "null"), (None, false));
    }

    #[test]
    fn an_identifier_that_could_leave_an_address_is_refused() {
        let long = "x".repeat(65);
        for bad in [
            "",
            "a/b",
            "..",
            ".",
            "a b",
            "a?b",
            "a#b",
            "a%2f",
            "é",
            long.as_str(),
        ] {
            assert!(!safe_id(bad), "{bad:?}");
            let body = format!(
                r#"{{"machines":[{{"id":{},"state":"idle"}}]}}"#,
                serde_json::to_string(bad).unwrap()
            );
            assert!(Fleet::parse(&body, BIG).is_err(), "{bad:?}");
            let job = format!(
                r#"{{"machines":[{{"id":"m","state":"busy","job":{{"id":{}}}}}]}}"#,
                serde_json::to_string(bad).unwrap()
            );
            assert!(Fleet::parse(&job, BIG).is_err(), "{bad:?}");
        }
        assert!(safe_id("m-1_a.b"));
        assert!(safe_id(&"x".repeat(64)));
    }

    #[test]
    fn damaged_answers_are_errors_and_never_a_guess() {
        for body in [
            "",
            "not json",
            "[]",
            "{}",
            r#"{"machines":{}}"#,
            r#"{"machines":[{"state":"idle"}]}"#,
            r#"{"machines":[{"id":"m"}]}"#,
            r#"{"machines":[{"id":"m","state":"idle"},{"id":"m","state":"idle"}]}"#,
            r#"{"machines":[{"id":"m","state":"busy","job":5}]}"#,
            r#"{"machines":[{"id":"m","state":"busy","job":{}}]}"#,
            r#"{"machines":[{"id":"m","state":"busy","job":{"id":"j","percent":101}}]}"#,
            r#"{"machines":[{"id":"m","state":"busy","job":{"id":"j","percent":-1}}]}"#,
            r#"{"machines":[{"id":"m","state":"busy","job":{"id":"j","percent":"half"}}]}"#,
        ] {
            let why = Fleet::parse(body, BIG).unwrap_err();
            assert!(matches!(why, WatchError::Input(_)), "{body}: {why}");
        }
    }

    #[test]
    fn the_limits_hold_to_the_byte_and_to_the_entry() {
        let body = r#"{"machines":[]}"#;
        assert!(Fleet::parse(body, body.len()).is_ok());
        assert!(Fleet::parse(body, body.len() - 1).is_err());
        let many = |n: usize| {
            let items: Vec<String> = (0..n)
                .map(|i| format!(r#"{{"id":"m{i}","state":"idle"}}"#))
                .collect();
            format!(r#"{{"machines":[{}]}}"#, items.join(","))
        };
        assert_eq!(
            Fleet::parse(&many(4096), 4_194_304).unwrap().machines.len(),
            4096
        );
        assert!(Fleet::parse(&many(4097), 4_194_304).is_err());
    }

    #[test]
    fn a_word_of_a_newer_server_is_kept_and_control_characters_are_dropped() {
        let body =
            "{\"machines\":[{\"id\":\"m\",\"name\":\"A\\u0007B\",\"state\":\"calibrating\\n\"}]}";
        let fleet = Fleet::parse(body, BIG).unwrap();
        assert_eq!(fleet.machines[0].name, "AB");
        assert_eq!(fleet.machines[0].state, State::Other("calibrating".into()));
    }

    #[test]
    fn no_input_makes_the_reader_panic_across_a_seeded_campaign() {
        // a small deterministic generator: the same cuts every time
        let mut seed: u64 = 0x2545_F491_4F6C_DD1D;
        let base = r#"{"machines":[{"id":"m1","name":"Router","state":"busy","job":{"id":"j1","percent":10,"pause":null}}]}"#;
        for _ in 0..300 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let cut = (seed as usize) % base.len();
            let mut bytes = base.as_bytes().to_vec();
            bytes.truncate(cut);
            if seed.is_multiple_of(3) && !bytes.is_empty() {
                let at = (seed as usize >> 8) % bytes.len();
                bytes[at] = b'{';
            }
            let text = String::from_utf8_lossy(&bytes).into_owned();
            let _ = Fleet::parse(&text, BIG);
        }
    }
}
