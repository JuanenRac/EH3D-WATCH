// =============================================================================
// EH3D-WATCH - src/cli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The command line: the screen of the watch as text, against EH3D-SERVER or its simulator. Exit codes: 0 done, 1 a failure of the work (no link, a refusal, a hold that is off or
//! not confirmed), 2 a wrong use or a setting that cannot be used.

use crate::config::{Config, DEFAULT_TEXT};
use crate::error::WatchError;
use crate::lang::{Lang, Msg};
use crate::server::{self, Server};
use crate::sim::{Scenario, Simulator};
use crate::transport::Transport;
use crate::watch::Watch;
use std::io::{BufRead, Read, Write};
use std::path::PathBuf;

/// The help text.
pub const USAGE: &str = "eh3d-watch: the state of the machines, a soft hold of a job and a pause of every job

  eh3d-watch status [--scenario NAME] [--lang CODE] [--config FILE]
  eh3d-watch hold MACHINE [--yes] [--scenario NAME] [--lang CODE] [--config FILE]
  eh3d-watch stop-all [--yes] [--scenario NAME] [--lang CODE] [--config FILE]
  eh3d-watch login NAME [--lang CODE] --config FILE
  eh3d-watch logout [--lang CODE] --config FILE
  eh3d-watch discover --config FILE
  eh3d-watch scenarios
  eh3d-watch settings

status shows a line for each machine. hold asks the server to hold (pause) the job of a machine; it is off unless the settings switch it on
(soft_hold_enabled = 1) and asks for --yes unless the settings say otherwise. It is not an emergency stop and never replaces the stop of the machine.
stop-all is \"pause all\": it asks the server to pause the job of every machine; it is off unless the settings switch it on (software_stop_enabled = 1) and always asks for --yes.
It never cancels a job and never asks for a stop. It is not an emergency stop and never replaces the stop button of the machine. A machine the server cannot pause is sent nothing
and is shown as such. It ends with 1 unless every machine is paused or has no job.
Unless the settings say transport = server, everything runs against the simulator of the server and nothing is connected to. With the server: HTTPS only, to a
certificate pinned by its fingerprint. login registers nothing: an administrator registers the watch as a station of the application watch and puts its key in the
settings; login reads the password of NAME from the first line of the standard input (it is shown as it is typed) and keeps only the session.
Languages: en, es, de, fr, it, ja, zh, pt.";

struct Options {
    scenario: Option<String>,
    lang: Option<String>,
    config: Option<PathBuf>,
    yes: bool,
    rest: Vec<String>,
}

fn options(args: &[String]) -> Result<Options, WatchError> {
    let mut o = Options {
        scenario: None,
        lang: None,
        config: None,
        yes: false,
        rest: Vec::new(),
    };
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .cloned()
                .ok_or_else(|| WatchError::Usage(format!("{name} needs a value")))
        };
        match arg.as_str() {
            "--scenario" => o.scenario = Some(value("--scenario")?),
            "--lang" => o.lang = Some(value("--lang")?),
            "--config" => o.config = Some(PathBuf::from(value("--config")?)),
            "--yes" => o.yes = true,
            flag if flag.starts_with("--") => {
                return Err(WatchError::Usage(format!("{flag}: unknown option")));
            }
            _ => o.rest.push(arg.clone()),
        }
    }
    Ok(o)
}

type AnyWatch = Watch<Box<dyn Transport>>;

fn config_of(o: &Options) -> Result<Config, WatchError> {
    match &o.config {
        Some(path) => Config::load(path),
        None => Ok(Config::default()),
    }
}

fn lang_of(o: &Options) -> Result<Lang, WatchError> {
    match &o.lang {
        Some(code) => Lang::from_code(code)
            .ok_or_else(|| WatchError::Usage(format!("{code}: not one of the eight languages"))),
        None => Ok(Lang::En),
    }
}

/// `renew` makes the kept session last again; a pause does not wait for that.
fn setup(o: &Options, renew: bool) -> Result<AnyWatch, WatchError> {
    let config = config_of(o)?;
    let lang = lang_of(o)?;
    if config.transport == "server" {
        if o.scenario.is_some() {
            return Err(WatchError::Usage(
                "--scenario is of the simulator only".to_string(),
            ));
        }
        let mut server = Server::open(&config)?;
        if renew {
            server.renew();
        }
        return Ok(Watch::new(Box::new(server), config, lang));
    }
    let name = o
        .scenario
        .clone()
        .unwrap_or_else(|| config.scenario.clone());
    let scenario = Scenario::from_name(&name)
        .ok_or_else(|| WatchError::Usage(format!("{name}: no such scenario (see scenarios)")))?;
    Ok(Watch::new(Box::new(Simulator::new(scenario)), config, lang))
}

/// The link of the commands that only make sense with a server.
fn server_of(o: &Options) -> Result<Server, WatchError> {
    let config = config_of(o)?;
    if config.transport != "server" {
        return Err(WatchError::Usage(
            "this command needs transport = server in the settings".to_string(),
        ));
    }
    Server::open(&config)
}

/// The first line of the input, without its end; at most 1024 bytes.
fn password_of(input: &mut dyn BufRead) -> Result<String, WatchError> {
    let mut line = String::new();
    input
        .take(1024)
        .read_line(&mut line)
        .map_err(|_| WatchError::Usage("the password cannot be read".to_string()))?;
    let password = line.trim_end_matches(['\r', '\n']).to_string();
    if password.is_empty() {
        return Err(WatchError::Usage(
            "no password on the standard input".to_string(),
        ));
    }
    Ok(password)
}

fn fail(watch: Option<&AnyWatch>, error: &WatchError, err: &mut dyn Write) -> i32 {
    if let Some(w) = watch {
        let _ = writeln!(err, "{}", w.error_text(error));
    }
    let _ = writeln!(err, "{error}");
    error.exit_code()
}

fn run_inner(
    args: &[String],
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<i32, WatchError> {
    let Some(command) = args.first() else {
        let _ = writeln!(err, "{USAGE}");
        return Ok(2);
    };
    let rest = &args[1..];
    match command.as_str() {
        "help" | "--help" | "-h" => {
            let _ = writeln!(out, "{USAGE}");
            Ok(0)
        }
        "scenarios" | "settings" if !rest.is_empty() => {
            Err(WatchError::Usage(format!("{command} takes no argument")))
        }
        "scenarios" => {
            for s in Scenario::ALL {
                let _ = writeln!(out, "{}", s.name());
            }
            Ok(0)
        }
        "settings" => {
            let _ = write!(out, "{DEFAULT_TEXT}");
            Ok(0)
        }
        "status" => {
            let o = options(rest)?;
            if !o.rest.is_empty() || o.yes {
                return Err(WatchError::Usage("status takes no argument".to_string()));
            }
            let mut watch = setup(&o, true)?;
            match watch.refresh() {
                Ok(fleet) => {
                    for line in watch.screen(&fleet) {
                        let _ = writeln!(out, "{line}");
                    }
                    Ok(0)
                }
                Err(e) => Ok(fail(Some(&watch), &e, err)),
            }
        }
        "hold" => {
            let o = options(rest)?;
            let [machine] = o.rest.as_slice() else {
                return Err(WatchError::Usage(
                    "hold needs the identifier of one machine".to_string(),
                ));
            };
            let mut watch = setup(&o, false)?;
            let fleet = match watch.refresh() {
                Ok(f) => f,
                Err(e) => return Ok(fail(Some(&watch), &e, err)),
            };
            match watch.hold(&fleet, machine, o.yes) {
                Ok(outcome) => {
                    let _ = writeln!(out, "{}", watch.hold_text(&outcome));
                    Ok(0)
                }
                Err(e) => {
                    let code = fail(Some(&watch), &e, err);
                    if let Some(text) = watch.hold_unsure_text(&e) {
                        let _ = writeln!(err, "{text}");
                    }
                    Ok(code)
                }
            }
        }
        "stop-all" => {
            let o = options(rest)?;
            if !o.rest.is_empty() {
                return Err(WatchError::Usage("stop-all takes no argument".to_string()));
            }
            let mut watch = setup(&o, false)?;
            match watch.stop_all(o.yes) {
                Ok(report) => {
                    for line in watch.stop_screen(&report) {
                        let _ = writeln!(out, "{line}");
                    }
                    Ok(i32::from(report.needs_attention()))
                }
                Err(e) => {
                    let code = fail(Some(&watch), &e, err);
                    if let Some(text) = watch.stop_unsure_text(&e) {
                        let _ = writeln!(err, "{text}");
                    }
                    Ok(code)
                }
            }
        }
        "login" => {
            let o = options(rest)?;
            let [name] = o.rest.as_slice() else {
                return Err(WatchError::Usage("login needs one name".to_string()));
            };
            let lang = lang_of(&o)?;
            let mut server = server_of(&o)?;
            let password = password_of(input)?;
            match server.login(name, &password) {
                Ok(()) => {
                    let _ = writeln!(out, "{}", Msg::LoggedIn.text(lang));
                    Ok(0)
                }
                Err(e) => Ok(fail(None, &e, err)),
            }
        }
        "logout" => {
            let o = options(rest)?;
            if !o.rest.is_empty() || o.yes {
                return Err(WatchError::Usage("logout takes no argument".to_string()));
            }
            let lang = lang_of(&o)?;
            match server_of(&o)?.logout() {
                Ok(()) => {
                    let _ = writeln!(out, "{}", Msg::LoggedOut.text(lang));
                    Ok(0)
                }
                Err(e) => {
                    let _ = writeln!(err, "{}", Msg::LogoutUntold.text(lang));
                    Ok(fail(None, &e, err))
                }
            }
        }
        "discover" => {
            let o = options(rest)?;
            if !o.rest.is_empty() || o.yes {
                return Err(WatchError::Usage("discover takes no argument".to_string()));
            }
            for found in server::search(&config_of(&o)?)? {
                let _ = writeln!(out, "{found}");
            }
            Ok(0)
        }
        other => Err(WatchError::Usage(format!(
            "{other}: unknown command (see help)"
        ))),
    }
}

/// Runs the command line and returns the exit code.
pub fn run(args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    run_with_input(args, &mut std::io::stdin().lock(), out, err)
}

/// The same as [`run`], with the input a password is read from.
pub fn run_with_input(
    args: &[String],
    input: &mut dyn BufRead,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    match run_inner(args, input, out, err) {
        Ok(code) => code,
        Err(e) => fail(None, &e, err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn go(args: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(&args, &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    }

    #[test]
    fn the_help_and_the_lists_are_printed() {
        let (code, out, _) = go(&["help"]);
        assert_eq!(code, 0);
        assert!(out.contains("not an emergency stop"));
        let (code, out, _) = go(&["scenarios"]);
        assert_eq!(code, 0);
        assert_eq!(out.lines().count(), Scenario::ALL.len());
        let (code, out, _) = go(&["settings"]);
        assert_eq!(code, 0);
        assert!(out.contains("soft_hold_enabled = 0"));
        let (code, _, err) = go(&[]);
        assert_eq!(code, 2);
        assert!(err.contains("eh3d-watch status"));
    }

    #[test]
    fn the_status_is_a_line_for_each_machine() {
        let (code, out, err) = go(&["status"]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with("SIMULATOR"));
        assert!(out.contains("Bench router: busy 42%"));
        let (_, out, _) = go(&["status", "--lang", "es", "--scenario", "waiting"]);
        assert!(out.contains("SIMULADOR"));
    }

    #[test]
    fn a_failure_of_the_link_or_the_server_ends_with_1_and_says_it_in_the_language() {
        let (code, _, err) = go(&["status", "--scenario", "offline"]);
        assert_eq!(code, 1);
        assert!(err.contains("No link to the server.") && err.contains("EH3D-WATCH-003"));
        let (code, _, err) = go(&["status", "--scenario", "no_login", "--lang", "pt"]);
        assert_eq!(code, 1);
        assert!(err.contains("O servidor recusou.") && err.contains("401"));
        let (code, _, err) = go(&["status", "--scenario", "garbage"]);
        assert_eq!(code, 1);
        assert!(err.contains("EH3D-WATCH-002"));
    }

    #[test]
    fn a_wrong_use_ends_with_2() {
        for args in [
            vec!["nothing"],
            vec!["status", "--scenario", "nope"],
            vec!["status", "--lang", "xx"],
            vec!["status", "--lang"],
            vec!["status", "--bogus"],
            vec!["status", "extra"],
            vec!["status", "--yes"],
            vec!["scenarios", "extra"],
            vec!["settings", "--bogus"],
            vec!["hold"],
            vec!["hold", "a", "b"],
            vec!["status", "--config", "/nowhere/watch.cfg"],
        ] {
            let (code, out, err) = go(&args);
            assert_eq!(code, 2, "{args:?}: {err}");
            assert_eq!(out, "", "{args:?}");
            assert!(err.contains("EH3D-WATCH-"), "{args:?}: {err}");
        }
    }

    fn settings(name: &str, text: &str) -> String {
        let dir = std::env::temp_dir().join(format!("eh3d_watch_cli_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn the_hold_is_refused_by_default_and_needs_the_settings_and_the_confirmation() {
        let (code, out, err) = go(&["hold", "bench-router", "--yes"]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("EH3D-WATCH-010") && err.contains("off in the settings"));
        let on = settings("on.cfg", "[hold]\nsoft_hold_enabled = 1\n");
        let (code, _, err) = go(&["hold", "bench-router", "--config", &on]);
        assert_eq!(code, 1);
        assert!(err.contains("EH3D-WATCH-011"));
        let (code, out, err) = go(&["hold", "bench-router", "--yes", "--config", &on]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.contains("not an emergency stop"));
        let (code, _, err) = go(&["hold", "nope", "--yes", "--config", &on]);
        assert_eq!(code, 1);
        assert!(err.contains("EH3D-WATCH-012"));
    }

    #[test]
    fn a_hold_the_server_refuses_ends_with_1_and_never_says_it_was_asked() {
        let on = settings(
            "refuse.cfg",
            "[hold]\nsoft_hold_enabled = 1\nconfirm_required = 0\n",
        );
        for (scenario, status) in [("viewer", "403"), ("conflict", "409")] {
            let (code, out, err) = go(&[
                "hold",
                "bench-router",
                "--scenario",
                scenario,
                "--config",
                &on,
            ]);
            assert_eq!(code, 1, "{scenario}");
            assert_eq!(out, "");
            assert!(err.contains(status), "{err}");
        }
        let (code, out, _) = go(&[
            "hold",
            "bench-router",
            "--scenario",
            "held",
            "--config",
            &on,
        ]);
        assert_eq!(code, 0);
        assert!(out.contains("already held"));
        let (code, out, _) = go(&[
            "hold",
            "bench-router",
            "--scenario",
            "idle",
            "--config",
            &on,
        ]);
        assert_eq!(code, 0);
        assert!(out.contains("Nothing to hold"));
    }

    #[test]
    fn the_stop_is_refused_by_default_and_needs_the_settings_and_the_confirmation() {
        let (code, out, err) = go(&["stop-all", "--yes"]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("EH3D-WATCH-013"));
        let on = settings("stop.cfg", "[stop]\nsoftware_stop_enabled = 1\n");
        let (code, out, err) = go(&["stop-all", "--config", &on]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("EH3D-WATCH-014") && err.contains("not an emergency stop"));
        let (code, out, err) = go(&["stop-all", "--yes", "--scenario", "held", "--config", &on]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.contains("not an emergency stop") && out.contains("already paused"));
        let (code, _, _) = go(&["stop-all", "extra", "--config", &on]);
        assert_eq!(code, 2);
    }

    #[test]
    fn a_stop_that_is_not_confirmed_by_every_machine_or_fails_ends_with_1() {
        let on = settings("stop2.cfg", "[stop]\nsoftware_stop_enabled = 1\n");
        for (scenario, needle) in [("busy", "pause asked"), ("stop_partial", "cannot pause")] {
            let (code, out, _) =
                go(&["stop-all", "--yes", "--scenario", scenario, "--config", &on]);
            assert_eq!(code, 1, "{scenario}");
            assert!(out.contains(needle), "{out}");
        }
        for scenario in ["offline", "no_login", "garbage"] {
            let (code, out, err) =
                go(&["stop-all", "--yes", "--scenario", scenario, "--config", &on]);
            assert_eq!((code, out.as_str()), (1, ""), "{scenario}");
            assert!(err.contains("may not have arrived"), "{err}");
        }
    }

    #[test]
    fn a_settings_file_changes_the_scenario_and_the_width() {
        let cfg = settings(
            "scenario.cfg",
            "[server]\nscenario = idle\n[display]\nline_chars = 20\n",
        );
        let (code, out, _) = go(&["status", "--config", &cfg]);
        assert_eq!(code, 0);
        assert!(out.lines().all(|l| l.chars().count() <= 20), "{out}");
        assert!(out.contains("idle"));
        let real = settings("real.cfg", "[server]\ntransport = server\n");
        let (code, _, err) = go(&["status", "--config", &real]);
        assert_eq!(code, 2);
        assert!(err.contains("https://"), "{err}");
        let (code, _, _) = go(&["login", "ana"]);
        assert_eq!(code, 2);
    }
}
