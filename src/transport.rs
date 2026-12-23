// =============================================================================
// EH3D-WATCH - src/transport.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The way the watch talks to the server, as a trait: the program only reads lists and asks for pauses. Behind it is the server ([`crate::server`]) or its simulator ([`crate::sim`]).

use crate::error::WatchError;

/// An answer of the server: the HTTP status and the text of the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Response {
    /// The HTTP status.
    pub status: u16,
    /// The body, as text.
    pub body: String,
}

/// The requests the watch makes. A failure of the link is an `Err`; a refusal of the server is an `Ok` with its status.
pub trait Transport {
    /// Whether the answers come from a simulator and not from a server.
    fn simulated(&self) -> bool {
        false
    }
    /// `GET path`, with the login of the watch.
    fn get(&mut self, path: &str) -> Result<Response, WatchError>;
    /// `POST path` with no body, with the login of the watch.
    fn post(&mut self, path: &str) -> Result<Response, WatchError>;
    /// `POST path` with a JSON body, with the login of the watch (the print order of a Bambu printer wants one).
    fn post_json(&mut self, path: &str, body: &str) -> Result<Response, WatchError>;
}

impl<T: Transport + ?Sized> Transport for Box<T> {
    fn simulated(&self) -> bool {
        (**self).simulated()
    }
    fn get(&mut self, path: &str) -> Result<Response, WatchError> {
        (**self).get(path)
    }
    fn post(&mut self, path: &str) -> Result<Response, WatchError> {
        (**self).post(path)
    }
    fn post_json(&mut self, path: &str, body: &str) -> Result<Response, WatchError> {
        (**self).post_json(path, body)
    }
}
