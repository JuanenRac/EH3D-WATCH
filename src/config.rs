// =============================================================================
// EH3D-WATCH - src/config.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings: every value that can be tuned lives in `watch.default.cfg`, with the safe value as the default. A settings file has the same form and only needs the keys it
//! changes; a key that is not known, a value out of its range or a line that is not `key = value` is refused with the line, never guessed.

use crate::error::WatchError;
use eh3d_serverclient::Settings;
use std::collections::BTreeMap;

/// The text of the file of the default settings, kept equal to `Config::default()` by a test.
pub const DEFAULT_TEXT: &str = include_str!("../watch.default.cfg");

/// The largest settings file that is read, in bytes.
pub const MAX_CONFIG_BYTES: u64 = 65_536;

/// The settings of the watch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The most characters of a line of the screen (a watch is small).
    pub line_chars: usize,
    /// The most machines that are shown; the rest are counted.
    pub max_machines: usize,
    /// The largest answer of the server that is read, in bytes.
    pub max_body_bytes: usize,
    /// Whether the soft hold of a job may be asked at all. Off by default.
    pub soft_hold_enabled: bool,
    /// Whether the soft hold needs a confirmation of the person. On by default.
    pub confirm_required: bool,
    /// Whether "pause all" (the soft stop of every job) may be asked at all. Off by default; when on it always needs a confirmation.
    pub software_stop_enabled: bool,
    /// Where the answers come from: `simulator` (the default) or `server`.
    pub transport: String,
    /// The link to the server, with the keys every program of the suite uses (`server_address`, `server_station_key`, `server_tls_pin`...).
    pub server: Settings,
    /// Where the session is kept; empty is the folder of settings of the user.
    pub session_file: String,
    /// The scenario of the simulator when none is chosen.
    pub scenario: String,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            line_chars: 22,
            max_machines: 32,
            max_body_bytes: 262_144,
            soft_hold_enabled: false,
            confirm_required: true,
            software_stop_enabled: false,
            transport: "simulator".to_string(),
            server: Settings {
                // shorter than the other programs: a person waits with the arm up
                server_timeout_s: 5,
                server_retries: 1,
                ..Settings::default()
            },
            session_file: String::new(),
            scenario: "busy".to_string(),
        }
    }
}

fn bad(line: usize, why: impl AsRef<str>) -> WatchError {
    WatchError::Config(format!("line {line}: {}", why.as_ref()))
}

fn number(
    line: usize,
    key: &str,
    value: &str,
    low: usize,
    high: usize,
) -> Result<usize, WatchError> {
    let n: usize = value
        .parse()
        .map_err(|_| bad(line, format!("{key} is not a whole number: {value}")))?;
    if n < low || n > high {
        return Err(bad(line, format!("{key} must be from {low} to {high}")));
    }
    Ok(n)
}

fn flag(line: usize, key: &str, value: &str) -> Result<bool, WatchError> {
    match value {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(bad(line, format!("{key} is 0 or 1"))),
    }
}

impl Config {
    /// Reads settings from text, starting from the defaults. Text after ` #` is a comment.
    pub fn parse(text: &str) -> Result<Config, WatchError> {
        let mut config = Config::default();
        let mut section = String::new();
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            let content = match raw.find(" #") {
                Some(at) => &raw[..at],
                None => raw,
            }
            .trim();
            if content.is_empty() || content.starts_with('#') {
                continue;
            }
            if let Some(name) = content.strip_prefix('[').and_then(|c| c.strip_suffix(']')) {
                section = name.trim().to_string();
                continue;
            }
            let (key, value) = content
                .split_once('=')
                .ok_or_else(|| bad(line, "not a line of the form key = value"))?;
            let (key, value) = (key.trim(), value.trim());
            let full = format!("{section}.{key}");
            if let Some(first) = seen.insert(full.clone(), line) {
                return Err(bad(line, format!("{full} is already set on line {first}")));
            }
            match full.as_str() {
                "display.line_chars" => config.line_chars = number(line, key, value, 8, 80)?,
                "display.max_machines" => config.max_machines = number(line, key, value, 1, 256)?,
                "input.max_body_bytes" => {
                    config.max_body_bytes = number(line, key, value, 1_024, 4_194_304)?;
                }
                "hold.soft_hold_enabled" => config.soft_hold_enabled = flag(line, key, value)?,
                "hold.confirm_required" => config.confirm_required = flag(line, key, value)?,
                "stop.software_stop_enabled" => {
                    config.software_stop_enabled = flag(line, key, value)?;
                }
                "server.transport" => {
                    if value != "simulator" && value != "server" {
                        return Err(bad(line, "transport is simulator or server"));
                    }
                    config.transport = value.to_string();
                }
                "server.server_address"
                | "server.server_station_key"
                | "server.server_tls_pin"
                | "server.server_timeout_s"
                | "server.server_retries"
                | "server.server_mdns" => {
                    if key == "server_address"
                        && !value.is_empty()
                        && !value
                            .get(..8)
                            .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
                    {
                        return Err(bad(line, "server_address has to be an https:// address"));
                    }
                    config
                        .server
                        .set(key, value)
                        .map_err(|e| bad(line, e.to_string()))?;
                }
                "server.session_file" => config.session_file = value.to_string(),
                "server.scenario" => {
                    if value.is_empty()
                        || value.len() > 32
                        || !value.chars().all(|c| c.is_ascii_lowercase() || c == '_')
                    {
                        return Err(bad(line, "scenario is a short name in lower case"));
                    }
                    config.scenario = value.to_string();
                }
                _ => return Err(bad(line, format!("{full} is not a setting"))),
            }
        }
        Ok(config)
    }

    /// Reads a settings file; one larger than [`MAX_CONFIG_BYTES`] is refused without reading it.
    pub fn load(path: &std::path::Path) -> Result<Config, WatchError> {
        let size = std::fs::metadata(path)
            .map_err(|e| WatchError::Config(format!("{}: {e}", path.display())))?
            .len();
        if size > MAX_CONFIG_BYTES {
            return Err(WatchError::Config(format!(
                "{}: larger than {MAX_CONFIG_BYTES} bytes",
                path.display()
            )));
        }
        let text = std::fs::read_to_string(path)
            .map_err(|e| WatchError::Config(format!("{}: {e}", path.display())))?;
        let config = Config::parse(&text)?;
        // the key of the station is a secret: on a system with owners and modes, a file that others can read is refused
        #[cfg(unix)]
        if !config.server.server_station_key.is_empty() {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(path)
                .map_err(|e| WatchError::Config(format!("{}: {e}", path.display())))?
                .permissions()
                .mode();
            if mode & 0o077 != 0 {
                return Err(WatchError::Config(format!(
                    "{}: it holds the key of the station and others can read it (chmod 600)",
                    path.display()
                )));
            }
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_of_the_default_settings_is_the_default() {
        assert_eq!(Config::parse(DEFAULT_TEXT).unwrap(), Config::default());
    }

    #[test]
    fn the_hold_is_off_and_confirmed_by_default() {
        let c = Config::default();
        assert!(!c.soft_hold_enabled);
        assert!(c.confirm_required);
        assert!(!c.software_stop_enabled);
        assert_eq!(c.transport, "simulator");
    }

    #[test]
    fn a_file_only_needs_the_keys_it_changes() {
        let c = Config::parse("[hold]\nsoft_hold_enabled = 1 # on\n\n[display]\nline_chars = 30\n")
            .unwrap();
        assert!(c.soft_hold_enabled);
        assert_eq!(c.line_chars, 30);
        assert_eq!(c.max_machines, Config::default().max_machines);
    }

    #[test]
    fn the_edges_of_every_number_are_checked_on_both_sides() {
        let n = |key: &str, section: &str, v: usize| {
            Config::parse(&format!("[{section}]\n{key} = {v}\n"))
        };
        assert!(n("line_chars", "display", 7).is_err());
        assert!(n("line_chars", "display", 8).is_ok());
        assert!(n("line_chars", "display", 80).is_ok());
        assert!(n("line_chars", "display", 81).is_err());
        assert!(n("max_machines", "display", 0).is_err());
        assert!(n("max_machines", "display", 1).is_ok());
        assert!(n("max_machines", "display", 256).is_ok());
        assert!(n("max_machines", "display", 257).is_err());
        assert!(n("max_body_bytes", "input", 1_023).is_err());
        assert!(n("max_body_bytes", "input", 1_024).is_ok());
        assert!(n("max_body_bytes", "input", 4_194_304).is_ok());
        assert!(n("max_body_bytes", "input", 4_194_305).is_err());
    }

    #[test]
    fn what_is_not_understood_is_refused_with_its_line() {
        for (text, needle) in [
            ("[hold]\nsoft_hold_enabled = 2\n", "0 or 1"),
            ("[hold]\nsoft_hold_enabled\n", "key = value"),
            ("[hold]\nnothing = 1\n", "not a setting"),
            ("[display]\nline_chars = x\n", "whole number"),
            (
                "[display]\nline_chars = 9\nline_chars = 10\n",
                "already set",
            ),
            ("[server]\nscenario = Busy\n", "lower case"),
            ("[server]\nscenario =\n", "lower case"),
        ] {
            let why = Config::parse(text).unwrap_err().to_string();
            assert!(why.contains(needle), "{text}: {why}");
            assert!(why.contains("line "), "{why}");
        }
    }

    #[test]
    fn the_server_is_used_only_when_asked_and_only_over_https() {
        assert_eq!(Config::default().transport, "simulator");
        let c = Config::parse(
            "[server]\ntransport = server\nserver_address = https://cm5.local\nserver_station_key = eh3dst_abc\n",
        )
        .unwrap();
        assert_eq!(c.transport, "server");
        assert!(!format!("{c:?}").contains("eh3dst_abc"));
        for text in [
            "[server]\ntransport = https\n",
            "[server]\nserver_address = http://cm5.local:18200\n",
            "[server]\nserver_address = cm5.local\n",
            "[server]\nserver_tls_pinning = off\n",
            "[server]\nserver_plain_any_host = on\n",
            "[server]\nserver_token = abc\n",
            "[server]\nserver_station_key = abc\n",
            "[server]\nserver_tls_pin = 12\n",
        ] {
            assert!(Config::parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn a_file_over_the_limit_or_missing_is_refused() {
        let dir = std::env::temp_dir().join(format!("eh3d_watch_cfg_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let big = dir.join("big.cfg");
        std::fs::write(&big, vec![b'#'; MAX_CONFIG_BYTES as usize + 1]).unwrap();
        assert!(Config::load(&big)
            .unwrap_err()
            .to_string()
            .contains("larger"));
        assert!(Config::load(&dir.join("nothing.cfg")).is_err());
        let ok = dir.join("ok.cfg");
        std::fs::write(&ok, "[display]\nline_chars = 12\n").unwrap();
        assert_eq!(Config::load(&ok).unwrap().line_chars, 12);
    }
}
