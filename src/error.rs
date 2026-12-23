// =============================================================================
// EH3D-WATCH - src/error.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The errors of the watch, each with a stable code that is never reused.

use std::fmt;

/// What can go wrong. The code of each variant is stable: a person or a script may read it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WatchError {
    /// A setting that cannot be used (`EH3D-WATCH-001`).
    Config(String),
    /// An answer of the server that cannot be used (`EH3D-WATCH-002`).
    Input(String),
    /// The link to the server is down (`EH3D-WATCH-003`).
    Link(String),
    /// The server answered with a refusal: its status and its error code (`EH3D-WATCH-004`).
    Server {
        /// The HTTP status.
        status: u16,
        /// The `error` code of the answer, or `unknown`.
        code: String,
    },
    /// Only the simulator can be used (`EH3D-WATCH-005`).
    OnlySimulator(String),
    /// The soft hold is switched off in the settings (`EH3D-WATCH-010`).
    HoldDisabled,
    /// The soft hold needs the person to confirm it (`EH3D-WATCH-011`).
    NotConfirmed,
    /// The machine is not in the answer of the server (`EH3D-WATCH-012`).
    UnknownMachine(String),
    /// "Pause all" (the soft stop of every job) is switched off in the settings (`EH3D-WATCH-013`).
    StopDisabled,
    /// "Pause all" needs the person to confirm it (`EH3D-WATCH-014`).
    StopNotConfirmed,
    /// A wrong use of the command line (`EH3D-WATCH-020`).
    Usage(String),
}

impl WatchError {
    /// The stable code.
    pub fn code(&self) -> &'static str {
        match self {
            WatchError::Config(_) => "EH3D-WATCH-001",
            WatchError::Input(_) => "EH3D-WATCH-002",
            WatchError::Link(_) => "EH3D-WATCH-003",
            WatchError::Server { .. } => "EH3D-WATCH-004",
            WatchError::OnlySimulator(_) => "EH3D-WATCH-005",
            WatchError::HoldDisabled => "EH3D-WATCH-010",
            WatchError::NotConfirmed => "EH3D-WATCH-011",
            WatchError::UnknownMachine(_) => "EH3D-WATCH-012",
            WatchError::StopDisabled => "EH3D-WATCH-013",
            WatchError::StopNotConfirmed => "EH3D-WATCH-014",
            WatchError::Usage(_) => "EH3D-WATCH-020",
        }
    }

    /// The exit code of the command line: 2 for a wrong use or an input that cannot be used, 1 for anything else that failed.
    pub fn exit_code(&self) -> i32 {
        match self {
            WatchError::Usage(_) | WatchError::Config(_) | WatchError::OnlySimulator(_) => 2,
            _ => 1,
        }
    }
}

impl fmt::Display for WatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.code())?;
        match self {
            WatchError::Config(why)
            | WatchError::Input(why)
            | WatchError::Link(why)
            | WatchError::Usage(why) => write!(f, "{why}"),
            WatchError::Server { status, code } => {
                write!(f, "the server answered {status} ({code})")
            }
            WatchError::OnlySimulator(what) => write!(
                f,
                "{what}: only the simulator of the server can be used in this version"
            ),
            WatchError::HoldDisabled => write!(
                f,
                "the soft hold is off; set soft_hold_enabled = 1 in the settings to allow it"
            ),
            WatchError::NotConfirmed => {
                write!(f, "the soft hold needs a confirmation (--yes)")
            }
            WatchError::UnknownMachine(id) => write!(f, "{id}: no such machine in the answer"),
            WatchError::StopDisabled => write!(
                f,
                "pause all is off; set software_stop_enabled = 1 in the settings to allow it"
            ),
            WatchError::StopNotConfirmed => {
                write!(f, "pause all needs a confirmation (--yes)")
            }
        }
    }
}

impl std::error::Error for WatchError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_has_its_own_code_and_says_it() {
        let all = [
            WatchError::Config("a".into()),
            WatchError::Input("a".into()),
            WatchError::Link("a".into()),
            WatchError::Server {
                status: 409,
                code: "x".into(),
            },
            WatchError::OnlySimulator("a".into()),
            WatchError::HoldDisabled,
            WatchError::NotConfirmed,
            WatchError::UnknownMachine("a".into()),
            WatchError::StopDisabled,
            WatchError::StopNotConfirmed,
            WatchError::Usage("a".into()),
        ];
        let mut codes: Vec<&str> = all.iter().map(WatchError::code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), all.len());
        for e in &all {
            assert!(e.to_string().starts_with(e.code()), "{e}");
        }
    }

    #[test]
    fn a_wrong_use_ends_with_2_and_a_failure_with_1() {
        assert_eq!(WatchError::Usage("x".into()).exit_code(), 2);
        assert_eq!(WatchError::Config("x".into()).exit_code(), 2);
        assert_eq!(WatchError::OnlySimulator("x".into()).exit_code(), 2);
        assert_eq!(WatchError::HoldDisabled.exit_code(), 1);
        assert_eq!(WatchError::NotConfirmed.exit_code(), 1);
        assert_eq!(WatchError::Link("x".into()).exit_code(), 1);
    }
}
