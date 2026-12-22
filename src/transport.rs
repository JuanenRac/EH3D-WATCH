// =============================================================================
// EH3D-WATCH - src/transport.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The way the watch talks to the server, as a trait: the program only knows two requests, and in this version the only thing behind them is the simulator of the server.

use crate::error::WatchError;

/// An answer of the server: the HTTP status and the text of the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// The HTTP status.
    pub status: u16,
    /// The body, as text.
    pub body: String,
}

/// The two requests the watch makes. A failure of the link is an `Err`; a refusal of the server is an `Ok` with its status.
pub trait Transport {
    /// `GET path`, with the login of the watch.
    fn get(&mut self, path: &str) -> Result<Response, WatchError>;
    /// `POST path` with no body, with the login of the watch.
    fn post(&mut self, path: &str) -> Result<Response, WatchError>;
}
