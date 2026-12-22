// =============================================================================
// EH3D-WATCH - src/watch.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The app: read the state of the machines and, when it is allowed and confirmed, ask the server to hold a job. The hold is the `pause` of the job and nothing else: the watch never
//! sends the stop of a machine or an emergency stop, and it never says that a machine has stopped, only that the server was asked.

use crate::config::Config;
use crate::error::WatchError;
use crate::fleet::{safe_id, Fleet, Machine, State};
use crate::lang::{Lang, Msg};
use crate::transport::{Response, Transport};

/// The path of the state of every machine.
pub const FLEET_PATH: &str = "/api/v1/fleet";

/// What the hold ended in when the server did not refuse it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hold {
    /// The server was asked to hold this job and said yes.
    Asked(String),
    /// The machine has no job.
    NothingToHold,
    /// The job was held already; nothing was sent.
    AlreadyHeld,
}

/// The watch: a way to talk to the server, the settings and the language.
pub struct Watch<T: Transport> {
    transport: T,
    config: Config,
    lang: Lang,
}

/// The `error` code of a refusal, kept short and plain so that it can be shown.
fn error_code(body: &str) -> String {
    serde_json::from_str::<serde_json::Value>(body)
        .ok()
        .and_then(|v| v.get("error").and_then(|e| e.as_str().map(str::to_string)))
        .map(|code| {
            code.chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
                .take(32)
                .collect::<String>()
        })
        .filter(|code| !code.is_empty())
        .unwrap_or_else(|| "unknown".to_string())
}

fn refusal(response: &Response) -> WatchError {
    WatchError::Server {
        status: response.status,
        code: error_code(&response.body),
    }
}

fn cut(text: &str, chars: usize) -> String {
    if text.chars().count() <= chars {
        return text.to_string();
    }
    let mut kept: String = text.chars().take(chars.saturating_sub(1)).collect();
    kept.push('~');
    kept
}

impl<T: Transport> Watch<T> {
    /// A watch that talks through `transport`.
    pub fn new(transport: T, config: Config, lang: Lang) -> Watch<T> {
        Watch {
            transport,
            config,
            lang,
        }
    }

    /// The transport, to look at what was asked.
    pub fn transport(&self) -> &T {
        &self.transport
    }

    /// Asks the server for the state of the machines.
    pub fn refresh(&mut self) -> Result<Fleet, WatchError> {
        let response = self.transport.get(FLEET_PATH)?;
        if !(200..300).contains(&response.status) {
            return Err(refusal(&response));
        }
        Fleet::parse(&response.body, self.config.max_body_bytes)
    }

    fn state_text(&self, machine: &Machine) -> String {
        let base = match &machine.state {
            State::Idle => Msg::StateIdle.text(self.lang).to_string(),
            State::Busy => Msg::StateBusy.text(self.lang).to_string(),
            State::Waiting => Msg::StateWaiting.text(self.lang).to_string(),
            State::Other(_) => Msg::StateOther.text(self.lang).to_string(),
        };
        match &machine.job {
            Some(job) if job.held => format!("{base}, {}", Msg::Held.text(self.lang)),
            Some(job) => format!("{base} {:.0}%", job.percent),
            None => base,
        }
    }

    /// The lines of the screen: a line for the simulator, then one for each machine (cut to the width of the screen), then how many were left out.
    pub fn screen(&self, fleet: &Fleet) -> Vec<String> {
        let width = self.config.line_chars;
        let mut lines = vec![cut(Msg::Simulator.text(self.lang), width)];
        if fleet.machines.is_empty() {
            lines.push(cut(Msg::NoMachines.text(self.lang), width));
            return lines;
        }
        for machine in fleet.machines.iter().take(self.config.max_machines) {
            lines.push(cut(
                &format!("{}: {}", machine.name, self.state_text(machine)),
                width,
            ));
        }
        let left = fleet
            .machines
            .len()
            .saturating_sub(self.config.max_machines);
        if left > 0 {
            lines.push(cut(
                &format!("+{left} {}", Msg::More.text(self.lang)),
                width,
            ));
        }
        lines
    }

    /// Asks the server to hold the job of a machine. Nothing is sent when the hold is off in the settings (the default) or when the settings ask for a confirmation and `confirmed`
    /// is false; the order of those two checks is the order of the refusals. `fleet` is what the person was looking at: a machine that is not in it is refused, and the job that is
    /// held is the one that machine has, never one typed by hand.
    pub fn hold(
        &mut self,
        fleet: &Fleet,
        machine_id: &str,
        confirmed: bool,
    ) -> Result<Hold, WatchError> {
        if !self.config.soft_hold_enabled {
            return Err(WatchError::HoldDisabled);
        }
        if self.config.confirm_required && !confirmed {
            return Err(WatchError::NotConfirmed);
        }
        let machine = fleet
            .machine(machine_id)
            .ok_or_else(|| WatchError::UnknownMachine(machine_id.chars().take(64).collect()))?;
        let Some(job) = &machine.job else {
            return Ok(Hold::NothingToHold);
        };
        if job.held {
            return Ok(Hold::AlreadyHeld);
        }
        if !safe_id(&job.id) {
            return Err(WatchError::Input(
                "the id of the job is not safe".to_string(),
            ));
        }
        let response = self
            .transport
            .post(&format!("/api/v1/jobs/{}/pause", job.id))?;
        if (200..300).contains(&response.status) {
            Ok(Hold::Asked(job.id.clone()))
        } else {
            Err(refusal(&response))
        }
    }

    /// The sentence that tells a person how a hold ended.
    pub fn hold_text(&self, outcome: &Hold) -> &'static str {
        match outcome {
            Hold::Asked(_) => Msg::HoldAsked.text(self.lang),
            Hold::NothingToHold => Msg::HoldNothing.text(self.lang),
            Hold::AlreadyHeld => Msg::HoldAlready.text(self.lang),
        }
    }

    /// The sentence that tells a person why something failed.
    pub fn error_text(&self, error: &WatchError) -> &'static str {
        match error {
            WatchError::Link(_) => Msg::ErrorLink.text(self.lang),
            WatchError::Input(_) => Msg::ErrorUnreadable.text(self.lang),
            WatchError::Server { .. } => Msg::ErrorRefused.text(self.lang),
            WatchError::HoldDisabled => Msg::HoldDisabled.text(self.lang),
            WatchError::NotConfirmed => Msg::HoldNotConfirmed.text(self.lang),
            WatchError::UnknownMachine(_) => Msg::ErrorUnknownMachine.text(self.lang),
            WatchError::Config(_) | WatchError::OnlySimulator(_) | WatchError::Usage(_) => {
                Msg::ErrorRefused.text(self.lang)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Scenario, Simulator, MACHINE_ID};

    fn watch(scenario: Scenario, enabled: bool, confirm: bool) -> Watch<Simulator> {
        let config = Config {
            soft_hold_enabled: enabled,
            confirm_required: confirm,
            ..Config::default()
        };
        Watch::new(Simulator::new(scenario), config, Lang::En)
    }

    #[test]
    fn the_screen_shows_each_machine_in_one_short_line() {
        let mut w = watch(Scenario::Busy, false, true);
        let fleet = w.refresh().unwrap();
        let lines = w.screen(&fleet);
        assert_eq!(lines.len(), 3);
        assert!(lines[0].starts_with("SIMULATOR"));
        assert_eq!(lines[1], "Bench router: busy 42%");
        assert!(lines[2].contains("idle"));
        assert!(lines.iter().all(|l| l.chars().count() <= 22));
    }

    #[test]
    fn a_narrower_screen_cuts_the_line_and_marks_the_cut() {
        let config = Config {
            line_chars: 15,
            ..Config::default()
        };
        let mut w = Watch::new(Simulator::new(Scenario::Busy), config, Lang::En);
        let fleet = w.refresh().unwrap();
        let lines = w.screen(&fleet);
        assert_eq!(lines[1], "Bench router: ~");
        assert!(lines.iter().all(|l| l.chars().count() <= 15));
    }

    #[test]
    fn the_states_are_told_in_the_language_chosen() {
        for (scenario, needle) in [
            (Scenario::Waiting, "waits for you"),
            (Scenario::Held, "held"),
            (Scenario::Idle, "idle"),
        ] {
            let config = Config {
                line_chars: 80,
                ..Config::default()
            };
            let mut w = Watch::new(Simulator::new(scenario), config, Lang::En);
            let fleet = w.refresh().unwrap();
            assert!(w.screen(&fleet)[1].contains(needle), "{scenario:?}");
        }
        let config = Config {
            line_chars: 80,
            ..Config::default()
        };
        let mut es = Watch::new(Simulator::new(Scenario::Held), config, Lang::Es);
        let fleet = es.refresh().unwrap();
        assert!(es.screen(&fleet)[1].contains("en pausa"));
    }

    #[test]
    fn more_machines_than_the_screen_shows_are_counted() {
        let config = Config {
            max_machines: 1,
            ..Config::default()
        };
        let mut w = Watch::new(Simulator::new(Scenario::Busy), config, Lang::En);
        let fleet = w.refresh().unwrap();
        let lines = w.screen(&fleet);
        assert_eq!(lines.len(), 3);
        assert!(lines[2].starts_with("+1 "));
    }

    #[test]
    fn an_empty_fleet_says_so() {
        let w = watch(Scenario::Busy, false, true);
        let lines = w.screen(&Fleet::default());
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[1], "No machines");
    }

    #[test]
    fn the_failures_of_the_link_and_the_server_are_told_apart() {
        let mut w = watch(Scenario::Offline, true, false);
        let why = w.refresh().unwrap_err();
        assert!(matches!(why, WatchError::Link(_)));
        assert_eq!(w.error_text(&why), "No link to the server.");
        let mut w = watch(Scenario::NoLogin, true, false);
        let why = w.refresh().unwrap_err();
        assert_eq!(
            why,
            WatchError::Server {
                status: 401,
                code: "unauthorized".into()
            }
        );
        let mut w = watch(Scenario::Garbage, true, false);
        let why = w.refresh().unwrap_err();
        assert!(matches!(why, WatchError::Input(_)));
        assert_eq!(
            w.error_text(&why),
            "The answer of the server cannot be read."
        );
    }

    #[test]
    fn the_hold_is_off_by_default_and_nothing_is_sent() {
        let mut w = watch(Scenario::Busy, false, false);
        let fleet = w.refresh().unwrap();
        assert_eq!(
            w.hold(&fleet, MACHINE_ID, true),
            Err(WatchError::HoldDisabled)
        );
        assert!(w.transport().requests.iter().all(|(m, _)| m == "GET"));
    }

    #[test]
    fn the_hold_needs_a_confirmation_when_the_settings_ask_for_it() {
        let mut w = watch(Scenario::Busy, true, true);
        let fleet = w.refresh().unwrap();
        assert_eq!(
            w.hold(&fleet, MACHINE_ID, false),
            Err(WatchError::NotConfirmed)
        );
        assert!(w.transport().requests.iter().all(|(m, _)| m == "GET"));
        assert!(matches!(
            w.hold(&fleet, MACHINE_ID, true),
            Ok(Hold::Asked(_))
        ));
    }

    #[test]
    fn a_hold_sends_the_pause_of_the_job_of_that_machine_and_nothing_else() {
        let mut w = watch(Scenario::Busy, true, false);
        let fleet = w.refresh().unwrap();
        let outcome = w.hold(&fleet, MACHINE_ID, false).unwrap();
        assert_eq!(outcome, Hold::Asked("job-1".into()));
        let posts: Vec<&String> = w
            .transport()
            .requests
            .iter()
            .filter(|(m, _)| m == "POST")
            .map(|(_, p)| p)
            .collect();
        assert_eq!(posts, ["/api/v1/jobs/job-1/pause"]);
        assert!(w
            .transport()
            .requests
            .iter()
            .all(|(_, p)| !p.contains("stop") && !p.contains("emergency")));
        assert!(w.hold_text(&outcome).contains("not an emergency stop"));
        // the next look shows the job held
        let again = w.refresh().unwrap();
        assert!(
            again
                .machine(MACHINE_ID)
                .unwrap()
                .job
                .as_ref()
                .unwrap()
                .held
        );
    }

    #[test]
    fn a_machine_with_no_job_or_a_held_job_sends_nothing() {
        let mut w = watch(Scenario::Idle, true, false);
        let fleet = w.refresh().unwrap();
        assert_eq!(w.hold(&fleet, MACHINE_ID, false), Ok(Hold::NothingToHold));
        let mut w = watch(Scenario::Held, true, false);
        let fleet = w.refresh().unwrap();
        assert_eq!(w.hold(&fleet, MACHINE_ID, false), Ok(Hold::AlreadyHeld));
        assert!(w.transport().requests.iter().all(|(m, _)| m == "GET"));
    }

    #[test]
    fn a_machine_that_is_not_in_the_answer_is_refused_and_nothing_is_sent() {
        let mut w = watch(Scenario::Busy, true, false);
        let fleet = w.refresh().unwrap();
        for id in ["nope", "../jobs/x", ""] {
            assert!(matches!(
                w.hold(&fleet, id, true),
                Err(WatchError::UnknownMachine(_))
            ));
        }
        assert!(w.transport().requests.iter().all(|(m, _)| m == "GET"));
    }

    #[test]
    fn what_the_server_refuses_is_shown_as_a_refusal_and_never_as_a_hold() {
        for (scenario, status, code) in [
            (Scenario::Viewer, 403, "forbidden"),
            (Scenario::Conflict, 409, "not_in_state"),
        ] {
            let mut w = watch(scenario, true, false);
            let fleet = w.refresh().unwrap();
            let why = w.hold(&fleet, MACHINE_ID, false).unwrap_err();
            assert_eq!(
                why,
                WatchError::Server {
                    status,
                    code: code.into()
                }
            );
            assert_eq!(w.error_text(&why), "The server refused it.");
        }
    }

    #[test]
    fn the_code_of_a_refusal_is_short_and_plain() {
        assert_eq!(error_code(r#"{"error":"not_in_state"}"#), "not_in_state");
        assert_eq!(error_code(r#"{"error":"a b\n<x>"}"#), "abx");
        assert_eq!(error_code(r#"{"error":""}"#), "unknown");
        assert_eq!(error_code("not json"), "unknown");
        assert_eq!(
            error_code(&format!(r#"{{"error":"{}"}}"#, "a".repeat(100))).len(),
            32
        );
    }

    #[test]
    fn a_line_is_cut_to_the_width_and_never_in_the_middle_of_a_character() {
        assert_eq!(cut("abcdef", 6), "abcdef");
        assert_eq!(cut("abcdefg", 6), "abcde~");
        assert_eq!(cut("機械機械機械", 4), "機械機~");
        assert_eq!(cut("", 8), "");
    }
}
