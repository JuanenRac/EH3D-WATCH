// =============================================================================
// EH3D-WATCH - src/app.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! What the application on the watch asks of the watch logic: one request in JSON, one answer in JSON ([`handle`]). The application keeps what it is given (the set-up of the
//! server and the session, both sealed by the watch) and gives it back with each request; nothing is written to a file here. The requests are `check`, `login`, `status`,
//! `find`, `hold`, `stop_all` and `logout`. None of them starts, resumes, moves, heats or fires anything: the only orders are pauses.

use crate::config::Config;
use crate::error::WatchError;
use crate::lang::{Lang, Msg};
use crate::pin::{self, Pin};
use crate::server::{self, Server};
use crate::watch::Watch;
use eh3d_serverclient::mdns::MdnsResolver;
use eh3d_serverclient::{Secret, Settings, TokenStore};
use serde::Deserialize;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The longest request that is read, in bytes.
pub const MAX_REQUEST_BYTES: usize = 16_384;

/// The width of a line of the answers: the screen of the watch wraps the text itself.
const LINE_CHARS: usize = 120;

/// One request of the application.
#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
struct Request {
    op: String,
    lang: String,
    address: String,
    pin: String,
    station_key: String,
    token: String,
    name: String,
    password: String,
    machine: String,
    /// The job of that machine the person was looking at.
    job: String,
    confirmed: bool,
    soft_hold: bool,
    pause_all: bool,
    renew: bool,
}

/// The session, kept in memory only for the length of one request. The application keeps it together with the set-up that gave it and drops it when the set-up
/// changes, so the server the client names is not asked here.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Option<String>>>);

impl Kept {
    fn text(&self) -> String {
        self.0
            .lock()
            .ok()
            .and_then(|t| t.clone())
            .unwrap_or_default()
    }
}

impl TokenStore for Kept {
    fn load(&self, _server: &str) -> Option<Secret> {
        let text = self.text();
        (!text.is_empty()).then(|| Secret::new(text))
    }

    fn save(&self, _server: &str, token: &Secret) -> Result<(), String> {
        let mut kept = self
            .0
            .lock()
            .map_err(|_| "the session cannot be kept".to_string())?;
        *kept = Some(token.expose().to_string());
        Ok(())
    }

    fn clear(&self, _server: &str) {
        if let Ok(mut kept) = self.0.lock() {
            *kept = None;
        }
    }
}

/// What kind of failure it is, so that the application can say what to do about it.
fn kind(error: &WatchError) -> &'static str {
    match error {
        WatchError::Link(why) if why.contains("not a pinned one") => "pin",
        WatchError::Link(_) => "link",
        WatchError::NotLoggedIn => "session",
        WatchError::Server { status: 401, code } if code == "bad_credentials" => "credentials",
        WatchError::Server { status: 401, .. } => "session",
        WatchError::Config(why) if why.contains("application watch") => "station",
        WatchError::Config(_) => "setup",
        _ => "other",
    }
}

fn settings(request: &Request) -> Result<Config, WatchError> {
    let mut server: Settings = Config::default().server;
    let set = |server: &mut Settings, key: &str, value: &str| {
        server
            .set(key, value)
            .map(|_| ())
            .map_err(|e| WatchError::Config(e.to_string()))
    };
    set(&mut server, "server_address", &request.address)?;
    set(&mut server, "server_station_key", &request.station_key)?;
    let pin = match pin::parse(&request.pin, &request.address)? {
        Pin::Certificate(text) => text,
        Pin::Key(key) => pin::certificate_for_key(
            &request.address,
            &key,
            Duration::from_secs(server.server_timeout_s),
        )?,
    };
    set(&mut server, "server_tls_pin", &pin)?;
    if request.station_key.trim().is_empty() {
        return Err(WatchError::Config(
            "server_station_key is empty".to_string(),
        ));
    }
    Ok(Config {
        line_chars: LINE_CHARS,
        transport: "server".to_string(),
        soft_hold_enabled: request.soft_hold,
        // the confirmation is not a choice of the application
        confirm_required: true,
        software_stop_enabled: request.pause_all,
        server,
        ..Config::default()
    })
}

/// The set-up alone, checked without talking to the server: the address, the form of the pin and the key.
fn check(request: &Request) -> Result<(), WatchError> {
    let mut server = Settings::default();
    let bad = |e: eh3d_serverclient::SettingError| WatchError::Config(e.to_string());
    server
        .set("server_address", &request.address)
        .map_err(bad)?;
    server
        .set("server_station_key", &request.station_key)
        .map_err(bad)?;
    pin::parse(&request.pin, &request.address)?;
    if pin::host_of(&request.address).is_none() || request.station_key.trim().is_empty() {
        return Err(WatchError::Config(
            "an https:// address and the key of the station are needed".to_string(),
        ));
    }
    Ok(())
}

fn run(request: &Request, lang: Lang, kept: &Kept) -> Result<Value, WatchError> {
    if request.op == "check" {
        check(request)?;
        return Ok(json!({}));
    }
    if request.op == "find" {
        let timeout = Duration::from_secs(Config::default().server.server_timeout_s);
        let servers = server::find_pinned(&request.pin, &MdnsResolver::default(), timeout)?;
        // the address that is chosen may not be the name the text of pairing had: the key alone is what is kept with it
        return Ok(json!({ "servers": servers, "pin": pin::without_name(&request.pin) }));
    }
    if !matches!(
        request.op.as_str(),
        "login" | "status" | "hold" | "stop_all" | "logout"
    ) {
        return Err(WatchError::Usage("unknown request".to_string()));
    }
    let config = settings(request)?;
    let mut server = Server::new(&config, Box::new(kept.clone()))?;
    match request.op.as_str() {
        "login" => {
            server.login(&request.name, &request.password)?;
            return Ok(json!({}));
        }
        "logout" => {
            let result = server.logout();
            // the watch forgets the session whatever the server says
            kept.clear("");
            result?;
            return Ok(json!({}));
        }
        _ => {}
    }
    if request.renew {
        server.renew();
    }
    let mut watch = Watch::new(server, config.clone(), lang);
    match request.op.as_str() {
        "status" => {
            let fleet = watch.refresh()?;
            let machines: Vec<Value> = fleet
                .machines
                .iter()
                .map(|m| {
                    json!({
                        "id": m.id,
                        "job": m.job.as_ref().map_or("", |j| j.id.as_str()),
                        "name": m.name,
                        "state": watch.state_text(m),
                        "can_hold": config.soft_hold_enabled && m.job.as_ref().is_some_and(|j| !j.held),
                        "waits": watch.waits_text(m),
                    })
                })
                .chain(fleet.others.iter().map(|o| {
                    json!({
                        "id": "",
                        "name": o.name,
                        "state": watch.other_text(o),
                        "can_hold": false,
                        "waits": null,
                    })
                }))
                .take(config.max_machines)
                .collect();
            let left = fleet.machines.len() + fleet.others.len() - machines.len();
            let note = if fleet.unread {
                watch.unread_text()
            } else {
                ""
            };
            Ok(json!({ "machines": machines, "left": left, "note": note }))
        }
        "hold" => {
            let fleet = watch.refresh()?;
            let held =
                watch.hold_seen(&fleet, &request.machine, &request.job, request.confirmed)?;
            Ok(json!({ "lines": [watch.hold_text(&held)] }))
        }
        _ => {
            // without a report it is a failure, never an answer like the others; `sentence` adds that the pause may not have arrived
            let report = watch.stop_all(request.confirmed)?;
            Ok(json!({ "lines": watch.stop_screen(&report) }))
        }
    }
}

fn sentence(error: &WatchError, op: &str, lang: Lang) -> String {
    // the sentences of the errors do not depend on the server or on the settings
    let watch = Watch::new(
        crate::sim::Simulator::new(crate::sim::Scenario::Idle),
        Config::default(),
        lang,
    );
    let mut text = watch.error_text(error).to_string();
    // an order that failed before there was a report: the person has to act on the machine
    let unsure = match op {
        "stop_all" => watch.stop_unsure_text(error),
        "hold" => watch.hold_unsure_text(error),
        _ => None,
    };
    if let Some(unsure) = unsure {
        text = format!("{text} {unsure}");
    }
    text
}

/// Answers one request. The answer always has `ok`, `token` (the session to keep: empty when there is none) and, when it failed, `error` with `kind`, `code` and `message`.
pub fn handle(text: &str) -> String {
    let request: Request = match serde_json::from_str(text) {
        Ok(request) if text.len() <= MAX_REQUEST_BYTES => request,
        _ => {
            // the language is still taken from a request that is not understood, when it can be read
            let lang = serde_json::from_str::<Value>(text)
                .ok()
                .and_then(|v| {
                    v.get("lang")
                        .and_then(Value::as_str)
                        .and_then(Lang::from_code)
                })
                .unwrap_or(Lang::En);
            return json!({"ok": false, "token": "", "error": {"kind": "other", "code": "EH3D-WATCH-020", "message": Msg::ErrorRequest.text(lang)}})
                .to_string();
        }
    };
    let lang = Lang::from_code(&request.lang).unwrap_or(Lang::En);
    let kept = Kept::default();
    if !request.token.is_empty() {
        // a store in memory does not fail
        let _ = kept.save("", &Secret::new(request.token.as_str()));
    }
    let result = run(&request, lang, &kept);
    let mut answer = match result {
        Ok(value) => {
            let mut answer = value;
            answer["ok"] = Value::Bool(true);
            answer
        }
        Err(error) => json!({
            "ok": false,
            "error": { "kind": kind(&error), "code": error.code(), "message": sentence(&error, &request.op, lang) },
        }),
    };
    answer["token"] = Value::String(kept.text());
    answer.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(request: Value) -> Value {
        serde_json::from_str(&handle(&request.to_string())).unwrap()
    }

    fn setup(op: &str) -> Value {
        json!({"op": op, "address": "https://127.0.0.1:9", "pin": "ab".repeat(32), "station_key": "eh3dst_x"})
    }

    #[test]
    fn a_set_up_is_checked_without_talking_to_anybody() {
        assert_eq!(ask(setup("check"))["ok"], true);
        for (key, value) in [
            ("address", "http://cm5.local"),
            ("address", ""),
            ("pin", "abc"),
            ("pin", ""),
            ("station_key", ""),
        ] {
            let mut request = setup("check");
            request[key] = json!(value);
            let answer = ask(request);
            assert_eq!(answer["ok"], false, "{key} {value}");
            assert_eq!(answer["error"]["kind"], "setup", "{key} {value}");
        }
    }

    #[test]
    fn a_request_that_is_not_understood_is_refused() {
        for text in [
            "",
            "[]",
            "not json",
            r#"{"op":"status","surprise":1}"#,
            &"x".repeat(20_000),
        ] {
            let answer: Value = serde_json::from_str(&handle(text)).unwrap();
            assert_eq!(answer["ok"], false);
        }
        assert_eq!(ask(setup("move"))["ok"], false);
        assert_eq!(ask(setup("start"))["ok"], false);
    }

    #[test]
    fn a_request_that_is_not_understood_is_told_in_the_language_asked() {
        let answer = ask(json!({"op": "status", "lang": "es", "surprise": 1}));
        assert_eq!(
            answer["error"]["message"], "No se entiende la petición.",
            "{answer}"
        );
    }

    #[test]
    fn a_search_without_a_usable_pin_looks_for_nothing() {
        for pin in ["", "abc", "eh3d-pin:abc"] {
            let answer = ask(json!({"op": "find", "pin": pin}));
            assert_eq!(answer["ok"], false, "{pin}");
            assert_eq!(answer["error"]["kind"], "setup", "{pin}");
        }
    }

    #[test]
    fn without_a_session_the_answer_says_to_log_in() {
        let answer = ask(setup("status"));
        assert_eq!(answer["error"]["kind"], "session");
        assert_eq!(answer["token"], "");
    }

    #[test]
    fn an_order_that_could_not_leave_says_to_use_the_stop_button() {
        let mut request = setup("stop_all");
        request["pin"] = json!("eh3d-pin:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=");
        request["token"] = json!("t");
        let answer = ask(request);
        assert_eq!(answer["error"]["kind"], "link", "{answer}");
        assert!(answer["error"]["message"]
            .as_str()
            .unwrap()
            .contains("stop button"));
        assert_eq!(answer["token"], "t");
    }

    #[test]
    fn a_pause_of_everything_that_reached_nobody_is_not_answered_as_done() {
        let mut request = setup("stop_all");
        request["token"] = json!("t");
        request["pause_all"] = json!(true);
        request["confirmed"] = json!(true);
        let answer = ask(request);
        assert_eq!(answer["ok"], false, "{answer}");
        assert_eq!(answer["error"]["kind"], "link", "{answer}");
        assert!(answer["error"]["message"]
            .as_str()
            .unwrap()
            .contains("stop button"));
    }

    #[test]
    fn a_pause_the_server_may_have_run_says_so() {
        let answered = |status| WatchError::Server {
            status,
            code: "unknown".to_string(),
        };
        for status in [500, 502, 504] {
            let text = sentence(&answered(status), "hold", Lang::En);
            assert!(text.contains("stop button"), "{status}: {text}");
        }
        for status in [403, 409, 501] {
            let text = sentence(&answered(status), "hold", Lang::En);
            assert!(!text.contains("stop button"), "{status}: {text}");
        }
    }

    #[test]
    fn the_error_is_told_in_the_language_of_the_watch() {
        let mut request = setup("status");
        request["lang"] = json!("es-ES");
        assert!(ask(request)["error"]["message"]
            .as_str()
            .unwrap()
            .starts_with("Sin sesión"));
    }
}
