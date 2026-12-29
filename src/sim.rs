// =============================================================================
// EH3D-WATCH - src/sim.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The simulator of the server: the answers of the lists of machines (`GET /api/v1/fleet`, `/api/v1/work/machines`, `/api/v1/printers`, `/api/v1/pnp/nodes`), of a job of the
//! queue and of the pauses, with the failures a watch meets (no link, no login, a viewer that may not pause, a job that cannot be held, an answer that is not JSON, a pause of
//! everything that not every machine takes). It has no stop and no cancel to offer. It makes no connection and moves no machine; it is what the watch talks to
//! unless the settings ask for the server.

use crate::error::WatchError;
use crate::transport::{Response, Transport};
use serde_json::{json, Value};

/// The situations the simulator can play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scenario {
    /// Every machine idle.
    Idle,
    /// One machine runs a job.
    Busy,
    /// One machine waits for the operator.
    Waiting,
    /// One machine runs a job that is already held.
    Held,
    /// The link is down.
    Offline,
    /// The server does not know the login.
    NoLogin,
    /// The login is a viewer: it may look but not hold a job.
    Viewer,
    /// The job cannot be held at that moment.
    Conflict,
    /// The answer of the fleet is not JSON.
    Garbage,
    /// Jobs run; a pause of everything is not taken by every machine, and some have no pause at all.
    StopPartial,
    /// A Bambu printer whose print order the server takes.
    Bambu,
}

impl Scenario {
    /// Every scenario, in the order they are listed.
    pub const ALL: [Scenario; 11] = [
        Scenario::Idle,
        Scenario::Busy,
        Scenario::Waiting,
        Scenario::Held,
        Scenario::Offline,
        Scenario::NoLogin,
        Scenario::Viewer,
        Scenario::Conflict,
        Scenario::Garbage,
        Scenario::StopPartial,
        Scenario::Bambu,
    ];

    /// The name used on the command line and in the settings.
    pub fn name(self) -> &'static str {
        match self {
            Scenario::Idle => "idle",
            Scenario::Busy => "busy",
            Scenario::Waiting => "waiting",
            Scenario::Held => "held",
            Scenario::Offline => "offline",
            Scenario::NoLogin => "no_login",
            Scenario::Viewer => "viewer",
            Scenario::Conflict => "conflict",
            Scenario::Garbage => "garbage",
            Scenario::StopPartial => "stop_partial",
            Scenario::Bambu => "bambu",
        }
    }

    /// The scenario with this name.
    pub fn from_name(name: &str) -> Option<Scenario> {
        Scenario::ALL.into_iter().find(|s| s.name() == name)
    }
}

/// The identifier of the job that the simulator runs.
pub const JOB_ID: &str = "job-1";
/// The identifier of the machine that has it.
pub const MACHINE_ID: &str = "bench-router";
/// The identifier of the job of the work queue on the simulated CNC.
pub const WORK_JOB_ID: &str = "work-cnc";

/// The simulator. It remembers every request, so a test can say what was asked and what never was.
#[derive(Debug, Clone)]
pub struct Simulator {
    scenario: Scenario,
    held: bool,
    cnc_held: bool,
    /// Every request made, as `(method, path)`.
    pub requests: Vec<(String, String)>,
    /// The body of every request that had one.
    pub bodies: Vec<String>,
}

fn reply(status: u16, body: &Value) -> Result<Response, WatchError> {
    Ok(Response {
        status,
        body: body.to_string(),
    })
}

impl Simulator {
    /// A simulator that plays `scenario`.
    pub fn new(scenario: Scenario) -> Simulator {
        Simulator {
            scenario,
            held: scenario == Scenario::Held,
            cnc_held: scenario == Scenario::Held,
            requests: Vec::new(),
            bodies: Vec::new(),
        }
    }

    fn fleet(&self) -> Value {
        let (state, job) = match self.scenario {
            Scenario::Idle => ("idle", Value::Null),
            Scenario::Waiting => (
                "waiting",
                json!({"id": JOB_ID, "percent": 60.0, "items_done": 24, "items_total": 40, "pause": {"kind": "tool_change", "tool": 2, "question": "q1"}}),
            ),
            _ => (
                "busy",
                json!({
                    "id": JOB_ID,
                    "percent": 42.0,
                    "items_done": 17,
                    "items_total": 40,
                    "pause": if self.held { json!({"reason": "operator"}) } else { Value::Null },
                }),
            ),
        };
        json!({
            "stations": [{"id": "bench", "machines": [MACHINE_ID, "bench-printer"]}],
            "machines": [
                {"id": MACHINE_ID, "name": "Bench router", "station": "bench", "connection": "connected", "state": state, "job": job, "ready": 0},
                {"id": "bench-printer", "name": "Bench printer", "station": "bench", "connection": "connected", "state": "idle", "job": null, "ready": 1}
            ],
            "summary": {"machines": 2},
        })
    }

    fn work_machines(&self) -> Value {
        let job = if self.scenario == Scenario::Idle {
            Value::Null
        } else {
            json!(WORK_JOB_ID)
        };
        let laser_job = if self.scenario == Scenario::StopPartial {
            json!("work-laser")
        } else {
            Value::Null
        };
        let mut machines = vec![
            json!({"id": MACHINE_ID, "name": "Bench router", "plugin": "bungard", "job": null, "capabilities": {"pause": "all"}}),
            json!({"id": "bench-cnc", "name": "Bench CNC", "plugin": "cnc", "job": job, "capabilities": {"pause": "all"}}),
            json!({"id": "bench-laser", "name": "Bench laser", "plugin": "laser", "job": laser_job, "capabilities": {"pause": "all"}}),
        ];
        if matches!(self.scenario, Scenario::StopPartial | Scenario::Bambu) {
            let open = if self.scenario == Scenario::Bambu {
                json!(["print_control"])
            } else {
                json!([])
            };
            machines.push(json!({"id": "shop-bambu", "name": "Shop Bambu", "plugin": "bambu", "job": null, "capabilities": {"pause": "none"}, "detail": {"open_groups": open}}));
        }
        json!({ "machines": machines })
    }

    fn cnc_job(&self) -> Value {
        json!({"id": WORK_JOB_ID, "state": if self.cnc_held { "paused" } else { "running" }})
    }

    fn common(&self) -> Option<Result<Response, WatchError>> {
        match self.scenario {
            Scenario::Offline => Some(Err(WatchError::Link(
                "the simulated link is down".to_string(),
            ))),
            Scenario::NoLogin => Some(reply(
                401,
                &json!({"error": "unauthorized", "detail": "no valid login"}),
            )),
            _ => None,
        }
    }
}

impl Transport for Simulator {
    fn simulated(&self) -> bool {
        true
    }

    fn get(&mut self, path: &str) -> Result<Response, WatchError> {
        self.requests.push(("GET".to_string(), path.to_string()));
        if let Some(answer) = self.common() {
            return answer;
        }
        if self.scenario == Scenario::Garbage {
            return Ok(Response {
                status: 200,
                body: "<html>not the server</html>".to_string(),
            });
        }
        let partial = self.scenario == Scenario::StopPartial;
        match path {
            "/api/v1/fleet" => reply(200, &self.fleet()),
            "/api/v1/work/machines" => reply(200, &self.work_machines()),
            "/api/v1/work/jobs/work-cnc" => reply(200, &self.cnc_job()),
            "/api/v1/work/jobs/work-laser" => {
                reply(200, &json!({"id": "work-laser", "state": "running"}))
            }
            "/api/v1/printers" if partial => reply(
                200,
                &json!({"printers": [{"id": "shop-printer", "name": "Shop printer", "enabled": true}]}),
            ),
            "/api/v1/printers" => reply(200, &json!({"printers": []})),
            "/api/v1/pnp/nodes" if partial => reply(
                200,
                &json!({"nodes": [{"id": "head-node", "name": "Head node", "enabled": true}]}),
            ),
            "/api/v1/pnp/nodes" => reply(501, &json!({"error": "pnp_nodes_off"})),
            _ => reply(404, &json!({"error": "not_found"})),
        }
    }

    fn post(&mut self, path: &str) -> Result<Response, WatchError> {
        self.requests.push(("POST".to_string(), path.to_string()));
        if let Some(answer) = self.common() {
            return answer;
        }
        if self.scenario == Scenario::Viewer {
            return reply(403, &json!({"error": "forbidden"}));
        }
        let cnc = format!("/api/v1/work/jobs/{WORK_JOB_ID}/pause");
        if path == cnc {
            if self.cnc_held || self.scenario == Scenario::Idle {
                return reply(409, &json!({"error": "not_in_state"}));
            }
            self.cnc_held = true;
            return reply(200, &self.cnc_job());
        }
        if path == "/api/v1/work/jobs/work-laser/pause" {
            return reply(409, &json!({"error": "not_in_state"}));
        }
        if path != format!("/api/v1/jobs/{JOB_ID}/pause") {
            return reply(404, &json!({"error": "not_found"}));
        }
        match self.scenario {
            Scenario::StopPartial => {
                Err(WatchError::Link("the simulated link dropped".to_string()))
            }
            Scenario::Conflict | Scenario::Held | Scenario::Idle => {
                reply(409, &json!({"error": "not_in_state"}))
            }
            _ => {
                self.held = true;
                reply(200, &json!({"ok": true}))
            }
        }
    }

    fn post_json(&mut self, path: &str, body: &str) -> Result<Response, WatchError> {
        self.requests.push(("POST".to_string(), path.to_string()));
        self.bodies.push(body.to_string());
        if let Some(answer) = self.common() {
            return answer;
        }
        if self.scenario == Scenario::Bambu
            && path == "/api/v1/work/machines/shop-bambu/bambu/print"
        {
            return reply(200, &json!({"sent": true, "evidence": "simulator"}));
        }
        reply(404, &json!({"error": "not_found"}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scenario_has_a_name_that_finds_it_again() {
        let mut names: Vec<&str> = Scenario::ALL.iter().map(|s| s.name()).collect();
        for s in Scenario::ALL {
            assert_eq!(Scenario::from_name(s.name()), Some(s));
        }
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), Scenario::ALL.len());
        assert_eq!(Scenario::from_name("Busy"), None);
        assert_eq!(Scenario::from_name(""), None);
    }

    #[test]
    fn the_simulator_answers_the_fleet_and_only_the_fleet() {
        let mut sim = Simulator::new(Scenario::Busy);
        let ok = sim.get("/api/v1/fleet").unwrap();
        assert_eq!(ok.status, 200);
        assert!(ok.body.contains(MACHINE_ID));
        assert_eq!(sim.get("/api/v1/machines").unwrap().status, 404);
        assert_eq!(sim.get("/api/v1/fleet/").unwrap().status, 404);
        assert_eq!(sim.requests.len(), 3);
    }

    #[test]
    fn a_hold_is_seen_in_the_next_fleet() {
        let mut sim = Simulator::new(Scenario::Busy);
        assert!(!sim.get("/api/v1/fleet").unwrap().body.contains("operator"));
        assert_eq!(
            sim.post(&format!("/api/v1/jobs/{JOB_ID}/pause"))
                .unwrap()
                .status,
            200
        );
        assert!(sim.get("/api/v1/fleet").unwrap().body.contains("operator"));
    }

    #[test]
    fn the_failures_are_the_ones_the_server_gives() {
        let pause = format!("/api/v1/jobs/{JOB_ID}/pause");
        let status = |s: Scenario| Simulator::new(s).post(&pause).map(|r| r.status);
        assert_eq!(status(Scenario::Viewer), Ok(403));
        assert_eq!(status(Scenario::Conflict), Ok(409));
        assert_eq!(status(Scenario::Held), Ok(409));
        assert_eq!(status(Scenario::NoLogin), Ok(401));
        assert!(matches!(
            status(Scenario::Offline),
            Err(WatchError::Link(_))
        ));
        assert_eq!(
            Simulator::new(Scenario::Busy)
                .post("/api/v1/jobs/other/pause")
                .unwrap()
                .status,
            404
        );
        let mut garbage = Simulator::new(Scenario::Garbage);
        assert!(!garbage.get("/api/v1/fleet").unwrap().body.starts_with('{'));
    }
}
