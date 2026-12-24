// =============================================================================
// EH3D-WATCH - src/lib.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! EH3D-WATCH: the minimal wrist companion of the EH3D workshop. It shows the state of the machines, as the server reports it, can ask the server to hold (pause) a job and can ask
//! it to pause the job of every machine.
//!
//! By default it runs against a simulator of the server; with `transport = server` it talks to EH3D-SERVER over HTTPS ([`server`]). Neither a watch nor a machine was tried. The hold and "pause all" are off unless the settings switch them on
//! and ask for a confirmation. "Pause all" is made of pauses, not an emergency stop: this is not a safety system and it does not replace the button of the machine.
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod app;
pub mod cli;
pub mod config;
pub mod error;
pub mod fleet;
pub mod lang;
pub mod pin;
pub mod server;
pub mod sim;
pub mod stop;
pub mod transport;
pub mod watch;

pub use error::WatchError;
