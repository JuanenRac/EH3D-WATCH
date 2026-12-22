// =============================================================================
// EH3D-WATCH - src/lib.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! EH3D-WATCH: the minimal wrist companion of the EH3D workshop. It shows the state of the machines, as the server reports it, and can ask the server to hold (pause) a job.
//!
//! It only runs against a simulator of the server: no real server, machine or watch is involved in this version. The hold is off unless the settings switch it on, asks for a
//! confirmation, sends only the `pause` of the job and never an emergency stop; it is not a safety system and does not replace the stop of the machine.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod cli;
pub mod config;
pub mod error;
pub mod fleet;
pub mod lang;
pub mod sim;
pub mod transport;
pub mod watch;

pub use error::WatchError;
