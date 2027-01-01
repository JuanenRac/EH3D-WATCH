// =============================================================================
// EH3D-WATCH - src/watch.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The app: read the state of the machines and, when it is allowed and confirmed, ask the server to hold a job (its `pause`) or to pause the jobs of every machine. Neither is an
//! emergency stop. After a hold the watch only says that it was asked; after "pause all" it says, machine by machine, what the server answered.

use crate::config::Config;
use crate::error::WatchError;
use crate::fleet::{safe_id, Ask, Fleet, Machine, Other, State};
use crate::lang::{Lang, Msg};
use crate::stop::{self, Halted, Outcome, StopReport, WorkMachine};
use crate::transport::{Response, Transport};

/// The path of the state of every machine.
pub const FLEET_PATH: &str = "/api/v1/fleet";

/// The path of the machines of the work queue.
pub const WORK_MACHINES_PATH: &str = "/api/v1/work/machines";

/// The path of the printers the server watches.
pub const PRINTERS_PATH: &str = "/api/v1/printers";

/// The path of the pick-and-place nodes the server watches.
pub const NODES_PATH: &str = "/api/v1/pnp/nodes";

/// The body of the pause of the print of a Bambu printer.
pub const BAMBU_PAUSE_BODY: &str = r#"{"action":"pause","confirm":true}"#;

/// What the hold ended in when the server did not refuse it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hold {
    /// The server was asked to hold this job and said yes.
    Asked(String),
    /// The machine has no job.
    NothingToHold,
    /// The job was held already; nothing was sent.
    AlreadyHeld,
    /// The job waits for the operator at the machine: the server was asked to hold it and said yes, and somebody still has to go to the machine.
    WaitsOperator,
    /// The machine has another job than the one the person was looking at; nothing was sent.
    JobChanged,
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

    /// Asks the server for the state of the machines: the fleet, and after it the machines of the work queue, the printers and the nodes. A list after the fleet that
    /// cannot be read does not hold the others back; it is told.
    pub fn refresh(&mut self) -> Result<Fleet, WatchError> {
        let mut fleet = self.fleet_only()?;
        self.add_others(&mut fleet);
        Ok(fleet)
    }

    fn fleet_only(&mut self) -> Result<Fleet, WatchError> {
        let response = self.transport.get(FLEET_PATH)?;
        if !(200..300).contains(&response.status) {
            return Err(refusal(&response));
        }
        Fleet::parse(&response.body, self.config.max_body_bytes)
    }

    fn add_others(&mut self, fleet: &mut Fleet) {
        let max = self.config.max_body_bytes;
        match self
            .read(WORK_MACHINES_PATH)
            .and_then(|body| stop::work_machines(&body, max))
        {
            Ok(machines) => {
                for machine in machines {
                    let state = match machine.state.as_deref() {
                        Some(word) => State::from_word(word),
                        None if machine.job == Ok(None) => State::Idle,
                        None => State::Busy,
                    };
                    fleet.others.push(Other {
                        name: machine.name,
                        state: Some(state),
                    });
                }
            }
            Err(_) => fleet.unread = true,
        }
        for (path, key) in [(PRINTERS_PATH, "printers"), (NODES_PATH, "nodes")] {
            match self.watched(path, key) {
                Ok(names) => fleet
                    .others
                    .extend(names.into_iter().map(|name| Other { name, state: None })),
                Err(_) => fleet.unread = true,
            }
        }
    }

    fn source(&self) -> Msg {
        if self.transport.simulated() {
            Msg::Simulator
        } else {
            Msg::RealServer
        }
    }

    /// What a machine is doing, in the language of the person.
    pub fn state_text(&self, machine: &Machine) -> String {
        if let Some(ask) = machine.job.as_ref().and_then(|j| j.asks) {
            let what = match ask {
                Ask::ToolChange(_) => Msg::AskTool,
                Ask::SpindleStart => Msg::AskSpindle,
                Ask::Resume => Msg::AskResume,
                Ask::SwitchOn => Msg::AskSwitchOn,
                Ask::Plunge => Msg::AskPlunge,
                Ask::Other => Msg::AskOther,
            };
            let tool = match ask {
                Ask::ToolChange(Some(tool)) => format!(" {tool}"),
                _ => String::new(),
            };
            return format!(
                "{}: {}{tool}",
                Msg::StateWaiting.text(self.lang),
                what.text(self.lang)
            );
        }
        let base = self.word_of(&machine.state).to_string();
        match &machine.job {
            Some(job) if job.held => format!("{base}, {}", Msg::Held.text(self.lang)),
            Some(job) => format!("{base} {:.0}%", job.percent),
            None => base,
        }
    }

    fn word_of(&self, state: &State) -> &'static str {
        match state {
            State::Idle => Msg::StateIdle.text(self.lang),
            State::Busy => Msg::StateBusy.text(self.lang),
            State::Waiting => Msg::StateWaiting.text(self.lang),
            State::Other(_) => Msg::StateOther.text(self.lang),
        }
    }

    /// The sentence of a list that could not be read.
    pub fn unread_text(&self) -> &'static str {
        Msg::StopUnread.text(self.lang)
    }

    /// What a machine of the other lists is doing; a printer or node the server only watches says nothing of it.
    pub fn other_text(&self, other: &Other) -> &'static str {
        other
            .state
            .as_ref()
            .map_or(Msg::StateOther.text(self.lang), |state| self.word_of(state))
    }

    /// The sentence for a machine whose job waits for the operator: the question is answered at the machine, never from the watch. `None` when it does not wait.
    pub fn waits_text(&self, machine: &Machine) -> Option<&'static str> {
        machine
            .job
            .as_ref()
            .and_then(|j| j.asks)
            .map(|_| Msg::WaitsGoThere.text(self.lang))
    }

    /// The lines of the screen: a line for the simulator, then one for each machine (cut to the width of the screen), then how many were left out.
    pub fn screen(&self, fleet: &Fleet) -> Vec<String> {
        let width = self.config.line_chars;
        let mut lines = vec![cut(self.source().text(self.lang), width)];
        let total = fleet.machines.len() + fleet.others.len();
        if total == 0 && !fleet.unread {
            lines.push(cut(Msg::NoMachines.text(self.lang), width));
            return lines;
        }
        let fleet_lines = fleet
            .machines
            .iter()
            .map(|m| format!("{}: {}", m.name, self.state_text(m)));
        let other_lines = fleet
            .others
            .iter()
            .map(|o| format!("{}: {}", o.name, self.other_text(o)));
        for line in fleet_lines
            .chain(other_lines)
            .take(self.config.max_machines)
        {
            lines.push(cut(&line, width));
        }
        let left = total.saturating_sub(self.config.max_machines);
        if left > 0 {
            lines.push(cut(
                &format!("+{left} {}", Msg::More.text(self.lang)),
                width,
            ));
        }
        // the notices are not cut
        if fleet.unread {
            lines.push(Msg::StopUnread.text(self.lang).to_string());
        }
        // it counts the machines that the screen left out too
        if let Some(notice) = fleet.machines.iter().find_map(|m| self.waits_text(m)) {
            lines.push(notice.to_string());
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
        self.hold_seen(fleet, machine_id, "", confirmed)
    }

    /// The same as [`Watch::hold`] for a person who saw the job `seen_job`: when the machine has another one by now, nothing is sent. Empty when no job was seen.
    pub fn hold_seen(
        &mut self,
        fleet: &Fleet,
        machine_id: &str,
        seen_job: &str,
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
        // a job that waits for the operator moves on as soon as somebody answers at the machine, so it is sent the pause too
        if !seen_job.is_empty() && job.id != seen_job {
            return Ok(Hold::JobChanged);
        }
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
            Ok(if job.asks.is_some() {
                Hold::WaitsOperator
            } else {
                Hold::Asked(job.id.clone())
            })
        } else {
            Err(refusal(&response))
        }
    }

    /// "Pause all": asks the server to pause the job of every machine, one by one, with the pause it offers for that machine. It never cancels a job and never asks for a stop.
    /// Nothing is sent when it is off in the settings (the default) or when `confirmed` is false: the confirmation has no setting that removes it. A list that cannot be read
    /// does not hold the others back; when neither list of machines with jobs can be read it is an error and nothing was paused.
    pub fn stop_all(&mut self, confirmed: bool) -> Result<StopReport, WatchError> {
        if !self.config.software_stop_enabled {
            return Err(WatchError::StopDisabled);
        }
        if !confirmed {
            return Err(WatchError::StopNotConfirmed);
        }
        let fleet = self.fleet_only();
        let max = self.config.max_body_bytes;
        let work = self
            .read(WORK_MACHINES_PATH)
            .and_then(|body| stop::work_machines(&body, max));
        if let (Err(e), Err(_)) = (&fleet, &work) {
            return Err(e.clone());
        }
        let mut report = StopReport {
            unread: fleet.is_err() || work.is_err(),
            ..StopReport::default()
        };
        for machine in fleet.map(|f| f.machines).unwrap_or_default() {
            match &machine.job {
                // the fleet also lists the machines of the server that have no job; they are told as such
                None => report.add(machine.name, Outcome::NoJob),
                Some(job) if job.held => report.add(machine.name, Outcome::AlreadyPaused),
                Some(job) => {
                    let answer = self
                        .transport
                        .post(&format!("/api/v1/jobs/{}/pause", job.id));
                    let outcome = match self.paused_as(answer, None) {
                        // taken, but the job still waits for an answer at the machine
                        Outcome::Paused | Outcome::Asked if job.asks.is_some() => {
                            Outcome::WaitsOperator
                        }
                        outcome => outcome,
                    };
                    report.add(machine.name, outcome);
                }
            }
        }
        for machine in work.unwrap_or_default() {
            let outcome = self.pause_work(&machine);
            report.add(machine.name, outcome);
        }
        for (path, key) in [(PRINTERS_PATH, "printers"), (NODES_PATH, "nodes")] {
            match self.watched(path, key) {
                Ok(names) => {
                    for name in names {
                        report.add(name, Outcome::NoPause);
                    }
                }
                Err(_) => report.unread = true,
            }
        }
        Ok(report)
    }

    fn read(&mut self, path: &str) -> Result<String, WatchError> {
        let response = self.transport.get(path)?;
        if !(200..300).contains(&response.status) {
            return Err(refusal(&response));
        }
        Ok(response.body)
    }

    /// The machines the server only watches. A part of the server that is switched off (501, `..._off`) has none.
    fn watched(&mut self, path: &str, key: &str) -> Result<Vec<String>, WatchError> {
        let response = self.transport.get(path)?;
        if response.status == 501 && error_code(&response.body).ends_with("_off") {
            return Ok(Vec::new());
        }
        if !(200..300).contains(&response.status) {
            return Err(refusal(&response));
        }
        stop::watched(&response.body, key, self.config.max_body_bytes)
    }

    fn pause_work(&mut self, machine: &WorkMachine) -> Outcome {
        if machine.kind == "bambu" {
            // its prints are not jobs of the queue: the server takes an order for the printer, only when its settings allow it
            return match &machine.id {
                Some(id) if machine.print_control => {
                    let answer = self.transport.post_json(
                        &format!("/api/v1/work/machines/{id}/bambu/print"),
                        BAMBU_PAUSE_BODY,
                    );
                    self.paused_as(answer, None)
                }
                _ => Outcome::NoPause,
            };
        }
        match &machine.job {
            Ok(None) => Outcome::NoJob,
            Ok(Some(job)) if machine.pauses => {
                let answer = self
                    .transport
                    .post(&format!("/api/v1/work/jobs/{job}/pause"));
                self.paused_as(answer, Some(job))
            }
            _ => Outcome::NoPause,
        }
    }

    /// What the answer to a pause means. `work_job` is the job of the queue, to ask whether it was paused already when the server says it is not in a state to pause.
    fn paused_as(
        &mut self,
        answer: Result<Response, WatchError>,
        work_job: Option<&str>,
    ) -> Outcome {
        let max = self.config.max_body_bytes;
        let Ok(response) = answer else {
            return Outcome::NotReached;
        };
        match response.status {
            200..=299 if stop::says_paused(&response.body, max) => Outcome::Paused,
            200..=299 => Outcome::Asked,
            409 => {
                let paused = work_job.is_some_and(|job| {
                    self.read(&format!("/api/v1/work/jobs/{job}"))
                        .is_ok_and(|body| stop::says_paused(&body, max))
                });
                if paused {
                    Outcome::AlreadyPaused
                } else {
                    Outcome::Refused
                }
            }
            501 => Outcome::Refused,
            500.. => Outcome::NotReached,
            _ => Outcome::Refused,
        }
    }

    /// The lines of the screen after "pause all". The machines that need a look come first, each line starts with the outcome (so that a narrow screen cuts the name and never the
    /// outcome), and the sentences about the pause itself are never cut.
    pub fn stop_screen(&self, report: &StopReport) -> Vec<String> {
        let width = self.config.line_chars;
        let mut lines = vec![
            cut(self.source().text(self.lang), width),
            Msg::StopSent.text(self.lang).to_string(),
        ];
        if report.machines.is_empty() {
            lines.push(cut(Msg::NoMachines.text(self.lang), width));
        }
        let mut machines: Vec<&Halted> = report.machines.iter().collect();
        machines.sort_by_key(|m| !m.outcome.needs_attention());
        for machine in machines.iter().take(self.config.max_machines) {
            let word = match machine.outcome {
                Outcome::WaitsOperator => Msg::StateWaiting,
                Outcome::Paused => Msg::OutPaused,
                Outcome::AlreadyPaused => Msg::OutAlready,
                Outcome::Asked => Msg::OutAsked,
                Outcome::NoJob => Msg::OutIdle,
                Outcome::NoPause => Msg::OutNoPause,
                Outcome::Refused => Msg::OutRefused,
                Outcome::NotReached => Msg::OutNotReached,
            };
            lines.push(cut(
                &format!("{}: {}", word.text(self.lang), machine.name),
                width,
            ));
        }
        let left = machines.len().saturating_sub(self.config.max_machines);
        if left > 0 {
            lines.push(cut(
                &format!("+{left} {}", Msg::More.text(self.lang)),
                width,
            ));
        }
        let any = |wanted: &[Outcome]| machines.iter().any(|m| wanted.contains(&m.outcome));
        let mut say = |msg: Msg| lines.push(msg.text(self.lang).to_string());
        if report.unread {
            say(Msg::StopUnread);
        }
        if any(&[Outcome::WaitsOperator]) {
            say(Msg::StopWaits);
        }
        if any(&[Outcome::NoPause]) {
            say(Msg::StopNothingSent);
        }
        if any(&[Outcome::Paused, Outcome::AlreadyPaused, Outcome::Asked]) {
            say(Msg::StopStillOn);
        }
        if report.needs_attention() {
            say(Msg::StopCheck);
        }
        lines
    }

    /// What to add when a pause of everything was tried, and there is no report of it: the person has to act on the machine.
    pub fn stop_unsure_text(&self, error: &WatchError) -> Option<&'static str> {
        match error {
            WatchError::Link(_)
            | WatchError::Input(_)
            | WatchError::Server { .. }
            | WatchError::NotLoggedIn => Some(Msg::StopUnsure.text(self.lang)),
            _ => None,
        }
    }

    /// The same for the pause of one machine: the link failed, or the answer is a 5xx that does not say whether the server ran it (a proxy in front answers 502 or
    /// 504). A 501 says it did not.
    pub fn hold_unsure_text(&self, error: &WatchError) -> Option<&'static str> {
        match error {
            WatchError::Link(_) => self.stop_unsure_text(error),
            WatchError::Server { status, .. } if *status >= 500 && *status != 501 => {
                self.stop_unsure_text(error)
            }
            _ => None,
        }
    }

    /// The sentence that tells a person how a hold ended.
    pub fn hold_text(&self, outcome: &Hold) -> &'static str {
        match outcome {
            Hold::Asked(_) => Msg::HoldAsked.text(self.lang),
            Hold::NothingToHold => Msg::HoldNothing.text(self.lang),
            Hold::AlreadyHeld => Msg::HoldAlready.text(self.lang),
            Hold::WaitsOperator => Msg::HoldAskedWaiting.text(self.lang),
            Hold::JobChanged => Msg::HoldChanged.text(self.lang),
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
            WatchError::StopDisabled => Msg::StopDisabled.text(self.lang),
            WatchError::StopNotConfirmed => Msg::StopNotConfirmed.text(self.lang),
            WatchError::NotLoggedIn => Msg::ErrorNoLogin.text(self.lang),
            WatchError::Config(_) | WatchError::Usage(_) => Msg::ErrorRefused.text(self.lang),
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
        assert_eq!(lines.len(), 5);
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
        assert!(lines[2].starts_with("+3 "));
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
    fn a_job_that_waits_for_the_operator_is_told_and_gets_the_pause() {
        let config = Config {
            soft_hold_enabled: true,
            software_stop_enabled: true,
            confirm_required: false,
            line_chars: 80,
            ..Config::default()
        };
        let mut w = Watch::new(Simulator::new(Scenario::Waiting), config.clone(), Lang::En);
        let fleet = w.refresh().unwrap();
        let lines = w.screen(&fleet);
        assert_eq!(lines[1], "Bench router: waits for you: change the tool 2");
        assert!(lines.last().unwrap().contains("go to the machine"));
        let told = w.hold(&fleet, MACHINE_ID, true).unwrap();
        assert_eq!(posts(w.transport()), ["/api/v1/jobs/job-1/pause"]);
        let text = w.hold_text(&told);
        assert!(text.contains("go to the machine"), "{text}");
        assert!(text.contains("not an emergency stop"), "{text}");
        let mut w = Watch::new(Simulator::new(Scenario::Waiting), config, Lang::En);
        let report = w.stop_all(true).unwrap();
        assert!(posts(w.transport()).contains(&"/api/v1/jobs/job-1/pause"));
        assert_eq!(report.machines[0].outcome, Outcome::WaitsOperator);
        assert!(report.needs_attention());
        let screen = w.stop_screen(&report);
        assert_eq!(screen[2], "waits for you: Bench router");
        assert!(screen.iter().any(|l| l.contains("go to the machine")));
        assert!(screen.iter().all(|l| !l.contains("was sent nothing")));
    }

    #[test]
    fn a_waiting_job_whose_pause_is_refused_is_told_as_refused() {
        let config = Config {
            software_stop_enabled: true,
            line_chars: 80,
            ..Config::default()
        };
        let server = Fixed(vec![
            (
                FLEET_PATH,
                200,
                r#"{"machines":[{"id":"d","name":"Drill","state":"waiting","job":{"id":"j","pause":{"kind":"resume"}}}]}"#,
            ),
            (WORK_MACHINES_PATH, 200, r#"{"machines":[]}"#),
            ("/api/v1/jobs/j/pause", 409, r#"{"error":"not_in_state"}"#),
            (PRINTERS_PATH, 200, r#"{"printers":[]}"#),
            (NODES_PATH, 200, r#"{"nodes":[]}"#),
        ]);
        let mut w = Watch::new(server, config, Lang::En);
        let report = w.stop_all(true).unwrap();
        assert_eq!(outcomes(&report), [("Drill", Outcome::Refused)]);
    }

    #[test]
    fn the_screen_shows_the_machines_of_the_work_queue_and_the_watched_ones() {
        let config = Config {
            line_chars: 80,
            ..Config::default()
        };
        let server = Fixed(vec![
            (FLEET_PATH, 200, r#"{"machines":[]}"#),
            (
                WORK_MACHINES_PATH,
                200,
                r#"{"machines":[{"id":"c","name":"CNC","plugin":"cnc","state":"busy","job":"j","capabilities":{"pause":"all"}},{"id":"l","name":"Laser","plugin":"laser","job":null,"capabilities":{"pause":"all"}}]}"#,
            ),
            (
                PRINTERS_PATH,
                200,
                r#"{"printers":[{"id":"p","name":"Printer","enabled":true}]}"#,
            ),
            (NODES_PATH, 501, r#"{"error":"pnp_nodes_off"}"#),
        ]);
        let mut w = Watch::new(server, config, Lang::En);
        let fleet = w.refresh().unwrap();
        let lines = w.screen(&fleet);
        assert!(lines.iter().any(|l| l == "CNC: busy"), "{lines:?}");
        assert!(lines.iter().any(|l| l == "Laser: idle"), "{lines:?}");
        assert!(
            lines.iter().any(|l| l == "Printer: unknown state"),
            "{lines:?}"
        );
        assert!(lines.iter().all(|l| l != "No machines"), "{lines:?}");
    }

    #[test]
    fn a_list_that_cannot_be_read_is_told_on_the_screen() {
        let config = Config {
            line_chars: 80,
            ..Config::default()
        };
        let server = Fixed(vec![(FLEET_PATH, 200, r#"{"machines":[]}"#)]);
        let mut w = Watch::new(server, config, Lang::En);
        let fleet = w.refresh().unwrap();
        let lines = w.screen(&fleet);
        assert!(
            lines.iter().any(|l| l.contains("could not be read")),
            "{lines:?}"
        );
        assert!(lines.iter().all(|l| l != "No machines"), "{lines:?}");
    }

    fn stopping(scenario: Scenario) -> Watch<Simulator> {
        let config = Config {
            software_stop_enabled: true,
            ..Config::default()
        };
        Watch::new(Simulator::new(scenario), config, Lang::En)
    }

    #[test]
    fn the_stop_is_off_by_default_and_nothing_is_sent() {
        let mut w = watch(Scenario::Busy, true, false);
        assert_eq!(w.stop_all(true), Err(WatchError::StopDisabled));
        assert!(w.transport().requests.is_empty());
    }

    #[test]
    fn the_stop_always_needs_a_confirmation() {
        // the setting that drops the confirmation of a hold does not drop this one
        let config = Config {
            software_stop_enabled: true,
            confirm_required: false,
            ..Config::default()
        };
        let mut w = Watch::new(Simulator::new(Scenario::Busy), config, Lang::En);
        assert_eq!(w.stop_all(false), Err(WatchError::StopNotConfirmed));
        assert!(w.transport().requests.is_empty());
    }

    fn posts(sim: &Simulator) -> Vec<&str> {
        sim.requests
            .iter()
            .filter(|(m, _)| m == "POST")
            .map(|(_, p)| p.as_str())
            .collect()
    }

    fn outcomes(report: &StopReport) -> Vec<(&str, Outcome)> {
        report
            .machines
            .iter()
            .map(|m| (m.name.as_str(), m.outcome))
            .collect()
    }

    #[test]
    fn pause_all_asks_only_for_pauses_and_reads_each_machine() {
        let mut w = stopping(Scenario::Busy);
        let report = w.stop_all(true).unwrap();
        assert_eq!(
            posts(w.transport()),
            [
                "/api/v1/jobs/job-1/pause",
                "/api/v1/work/jobs/work-cnc/pause"
            ]
        );
        assert_eq!(
            outcomes(&report),
            [
                ("Bench router", Outcome::Asked),
                ("Bench printer", Outcome::NoJob),
                ("Bench CNC", Outcome::Paused),
                ("Bench laser", Outcome::NoJob),
            ]
        );
        let lines = w.stop_screen(&report);
        assert!(lines[1].contains("not an emergency stop"));
        assert_eq!(lines[2], "pause asked: Bench ro~");
        assert!(lines.iter().any(|l| l == "paused: Bench CNC"));
        assert!(lines.iter().any(|l| l.contains("heaters")));
    }

    #[test]
    fn no_scenario_ever_asks_for_a_stop_or_a_cancel() {
        for scenario in Scenario::ALL {
            let mut w = stopping(scenario);
            let _ = w.stop_all(true);
            for (_, path) in &w.transport().requests {
                for word in ["stop", "emergency", "cancel"] {
                    assert!(!path.contains(word), "{scenario:?}: {path}");
                }
            }
        }
    }

    #[test]
    fn what_is_not_confirmed_comes_first_and_is_never_called_stopped() {
        let mut w = stopping(Scenario::StopPartial);
        let report = w.stop_all(true).unwrap();
        assert_eq!(
            outcomes(&report),
            [
                ("Bench router", Outcome::NotReached),
                ("Bench printer", Outcome::NoJob),
                ("Bench CNC", Outcome::Paused),
                ("Bench laser", Outcome::Refused),
                ("Shop Bambu", Outcome::NoPause),
                ("Shop printer", Outcome::NoPause),
                ("Head node", Outcome::NoPause),
            ]
        );
        // nothing at all was sent to the machines with no pause
        assert_eq!(posts(w.transport()).len(), 3);
        let lines = w.stop_screen(&report);
        assert_eq!(lines[2], "not reached: Bench ro~");
        assert_eq!(lines[3], "refused: Bench laser");
        assert_eq!(lines[4], "cannot pause: Shop Ba~");
        assert!(lines.iter().any(|l| l.contains("were sent nothing")));
        assert!(lines.last().unwrap().contains("buttons"));
        // with one line only, the one that is kept is a machine that needs a look
        let config = Config {
            software_stop_enabled: true,
            max_machines: 1,
            ..Config::default()
        };
        let w = Watch::new(Simulator::new(Scenario::StopPartial), config, Lang::En);
        let lines = w.stop_screen(&report);
        assert!(lines[2].starts_with("not reached"));
        assert!(lines[3].starts_with("+6 "));
    }

    #[test]
    fn a_job_that_is_paused_already_is_told_as_such() {
        let mut w = stopping(Scenario::Held);
        let report = w.stop_all(true).unwrap();
        assert_eq!(report.machines[0].outcome, Outcome::AlreadyPaused);
        assert_eq!(report.machines[2].outcome, Outcome::AlreadyPaused);
        assert!(!report.needs_attention());
        assert_eq!(posts(w.transport()), ["/api/v1/work/jobs/work-cnc/pause"]);
    }

    #[test]
    fn a_bambu_print_is_paused_only_when_the_server_takes_the_order() {
        let mut w = stopping(Scenario::Bambu);
        let report = w.stop_all(true).unwrap();
        assert!(outcomes(&report).contains(&("Shop Bambu", Outcome::Asked)));
        assert!(posts(w.transport()).contains(&"/api/v1/work/machines/shop-bambu/bambu/print"));
        assert_eq!(w.transport().bodies, [BAMBU_PAUSE_BODY]);
    }

    #[test]
    fn a_viewer_is_refused_and_told_so() {
        let mut w = stopping(Scenario::Viewer);
        let report = w.stop_all(true).unwrap();
        assert_eq!(report.machines[0].outcome, Outcome::Refused);
        assert_eq!(report.machines[2].outcome, Outcome::Refused);
        assert!(report.needs_attention());
    }

    #[test]
    fn a_failed_pause_of_everything_says_that_it_may_not_have_arrived() {
        for scenario in [Scenario::Offline, Scenario::NoLogin, Scenario::Garbage] {
            let mut w = stopping(scenario);
            let why = w.stop_all(true).unwrap_err();
            let text = w.stop_unsure_text(&why).unwrap();
            assert!(text.contains("may not have arrived"), "{scenario:?}");
            assert!(posts(w.transport()).is_empty());
        }
        let w = stopping(Scenario::Busy);
        assert_eq!(w.stop_unsure_text(&WatchError::StopDisabled), None);
    }

    /// A server that gives one answer for each path, and 404 for the rest.
    struct Fixed(Vec<(&'static str, u16, &'static str)>);

    impl Fixed {
        fn answer(&self, path: &str) -> Result<Response, WatchError> {
            let found = self.0.iter().find(|a| a.0 == path);
            Ok(Response {
                status: found.map_or(404, |a| a.1),
                body: found.map_or("{}", |a| a.2).to_string(),
            })
        }
    }

    impl Transport for Fixed {
        fn get(&mut self, path: &str) -> Result<Response, WatchError> {
            self.answer(path)
        }
        fn post(&mut self, path: &str) -> Result<Response, WatchError> {
            self.answer(path)
        }
        fn post_json(&mut self, path: &str, _body: &str) -> Result<Response, WatchError> {
            self.answer(path)
        }
    }

    #[test]
    fn a_list_that_cannot_be_read_does_not_hold_the_others_back_and_is_told() {
        let config = Config {
            software_stop_enabled: true,
            line_chars: 80,
            ..Config::default()
        };
        let server = Fixed(vec![
            (
                WORK_MACHINES_PATH,
                200,
                r#"{"machines":[{"id":"c","name":"CNC","plugin":"cnc","job":"j","capabilities":{"pause":"all"}},{"id":"o","name":"Odd","plugin":"laser","job":"../x","capabilities":{"pause":"all"}}]}"#,
            ),
            ("/api/v1/work/jobs/j/pause", 500, "{}"),
            (PRINTERS_PATH, 501, r#"{"error":"printers_off"}"#),
            (NODES_PATH, 501, r#"{"error":"pnp_nodes_off"}"#),
        ]);
        let mut w = Watch::new(server, config, Lang::En);
        let report = w.stop_all(true).unwrap();
        assert!(report.unread);
        assert_eq!(
            outcomes(&report),
            [("CNC", Outcome::NotReached), ("Odd", Outcome::NoPause)]
        );
        assert!(w
            .stop_screen(&report)
            .iter()
            .any(|l| l.contains("could not be read")));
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
