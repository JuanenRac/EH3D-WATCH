// =============================================================================
// EH3D-WATCH - src/server.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! The real link to EH3D-SERVER, over the network the watch is on, with the client every program of the suite uses (`eh3d-serverclient` of EH3D-COMMON).
//!
//! * HTTPS only, and only to a certificate whose fingerprint is pinned in the settings; nothing is written to any other.
//! * The watch is a station: an administrator registers it on the server (application `watch`) and its key goes with the login of the person. A key of a station registered as
//!   another application is refused. The password is sent once and kept nowhere; only the token of the session is kept.
//! * A request that failed on the network is tried again by the client (a `POST` only when nothing was sent). With `server_mdns = on`, a server that cannot be connected to
//!   is looked for on the local network and used only after it proves the pinned certificate.

use crate::config::Config;
use crate::error::WatchError;
use crate::pin;
use crate::transport::{Response, Transport};
use eh3d_serverclient::mdns::MdnsResolver;
use eh3d_serverclient::{
    Client, ClientError, Discover, FileStore, Secret, Settings, TokenStore, TransportError,
};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The application the watch logs in as, and the one its station has to be registered with.
pub const APP: &str = "watch";

const SEARCH_TIME: Duration = Duration::from_secs(3);
const MAX_CANDIDATES: usize = 4;

/// One store for the clients the link makes, so that a server found again keeps the same session. The session is kept under the pinned certificate, not under the
/// address: the address changes when the server moves, and only a server that proves that certificate is sent anything. With another fingerprint in the settings
/// it is another server and the session is not read.
#[derive(Clone)]
struct SharedStore {
    kept: Arc<Mutex<Box<dyn TokenStore>>>,
    /// What the session is kept under: the pinned fingerprints.
    home: String,
}

impl TokenStore for SharedStore {
    fn load(&self, _server: &str) -> Option<Secret> {
        self.kept.lock().ok().and_then(|s| s.load(&self.home))
    }

    fn save(&self, _server: &str, token: &Secret) -> Result<(), String> {
        match self.kept.lock() {
            Ok(store) => store.save(&self.home, token),
            Err(_) => Err("the session cannot be kept".to_string()),
        }
    }

    fn clear(&self, _server: &str) {
        if let Ok(store) = self.kept.lock() {
            store.clear(&self.home);
        }
    }
}

/// The link to one server.
pub struct Server {
    settings: Settings,
    store: SharedStore,
    client: Client,
    finder: Option<Box<dyn Discover>>,
}

fn make_client(settings: &Settings, store: &SharedStore) -> Client {
    Client::connect(settings.clone()).with_store(Box::new(store.clone()))
}

/// Where the session is kept: `session_file` of the settings, else `eh3d-watch/session` in the folder of settings of the user.
pub fn session_path(config: &Config) -> Result<PathBuf, WatchError> {
    if !config.session_file.is_empty() {
        return Ok(PathBuf::from(&config.session_file));
    }
    let var = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = if cfg!(windows) {
        var("APPDATA")
    } else {
        var("XDG_CONFIG_HOME").or_else(|| var("HOME").map(|h| h.join(".config")))
    };
    base.map(|b| b.join("eh3d-watch").join("session"))
        .ok_or_else(|| {
            WatchError::Config(
                "no folder to keep the session in: set session_file in the settings".to_string(),
            )
        })
}

/// The address to try for `found` on the network. An `https://` address is what the server announces for its HTTPS proxy and is taken as it is; a
/// plain `host:port` (an older server, which announced its plain port) takes the port of the address in the settings, because the watch only talks
/// HTTPS.
fn moved(configured: &str, found: &str) -> Option<String> {
    let safe = |host: &str| {
        !host.is_empty()
            && host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'))
    };
    if let Some(announced) = found.strip_prefix("https://") {
        let (host, port) = announced.rsplit_once(':')?;
        return (safe(host) && port.parse::<u16>().is_ok_and(|p| p > 0)).then(|| found.to_string());
    }
    let rest = configured.get(8..)?.trim_end_matches('/');
    let after_host = match rest.rfind(']') {
        Some(at) => &rest[at + 1..],
        None => rest,
    };
    let port = after_host.rsplit_once(':').map_or("443", |(_, port)| port);
    let (host, _) = found.rsplit_once(':')?;
    safe(host).then(|| format!("https://{host}:{port}"))
}

fn failure(error: ClientError) -> WatchError {
    match error {
        ClientError::Unreachable { error, .. } => WatchError::Link(error.to_string()),
        ClientError::Config(why) => WatchError::Config(why),
        ClientError::BadReply(why) => WatchError::Input(why),
        other => WatchError::Server {
            status: other.status().unwrap_or(0),
            code: plain_code(other.code()),
        },
    }
}

fn plain_code(code: Option<&str>) -> String {
    let code: String = code
        .unwrap_or("")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(32)
        .collect();
    if code.is_empty() {
        "unknown".to_string()
    } else {
        code
    }
}

fn not_connected<T>(result: &Result<T, ClientError>) -> bool {
    matches!(
        result,
        Err(ClientError::Unreachable {
            error: TransportError::Connect(_),
            ..
        })
    )
}

impl Server {
    /// The link the settings ask for, keeping the session in `store`. The address has to be `https://` and a fingerprint has to be pinned.
    pub fn new(config: &Config, store: Box<dyn TokenStore>) -> Result<Server, WatchError> {
        let mut settings = config.server.clone();
        if !settings
            .server_address
            .get(..8)
            .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
        {
            return Err(WatchError::Config(
                "server_address has to be an https:// address".to_string(),
            ));
        }
        if settings.server_tls_pin.is_empty() {
            return Err(WatchError::Config(
                "server_tls_pin is empty: the certificate of the server has to be pinned"
                    .to_string(),
            ));
        }
        // the pinning has no setting of the watch that turns it off
        settings.server_tls_pinning = true;
        settings.server_max_answer_mib = (config.max_body_bytes as u64).div_ceil(1_048_576).max(1);
        let store = SharedStore {
            kept: Arc::new(Mutex::new(store)),
            home: format!("pin:{}", settings.server_tls_pin.join(",")),
        };
        let client = make_client(&settings, &store);
        let finder: Option<Box<dyn Discover>> = if settings.server_mdns {
            Some(Box::new(MdnsResolver::default()))
        } else {
            None
        };
        Ok(Server {
            settings,
            store,
            client,
            finder,
        })
    }

    /// The link with the session kept in the file of [`session_path`].
    pub fn open(config: &Config) -> Result<Server, WatchError> {
        let path = session_path(config)?;
        Server::new(config, Box::new(FileStore::new(path)))
    }

    /// Another way to look for the server than mDNS. It is asked only when `server_mdns` is on.
    pub fn with_finder(mut self, finder: Box<dyn Discover>) -> Server {
        self.finder = Some(finder);
        self
    }

    /// Whether a session is kept.
    pub fn has_session(&self) -> bool {
        self.client.has_token()
    }

    /// Looks for the server on the network and takes the first that proves the pinned certificate. Nothing of the person or of the station is sent to find out.
    fn relocate(&mut self) -> bool {
        if !self.settings.server_mdns {
            return false;
        }
        let Some(finder) = &self.finder else {
            return false;
        };
        for found in finder.find(SEARCH_TIME).iter().take(MAX_CANDIDATES) {
            let Some(address) = moved(&self.settings.server_address, found) else {
                continue;
            };
            let mut settings = self.settings.clone();
            settings.server_address = address;
            let mut client = make_client(&settings, &self.store);
            if client.health().is_ok() {
                self.settings = settings;
                self.client = client;
                return true;
            }
        }
        false
    }

    /// Logs the person in at this station. The password is sent once and kept nowhere.
    pub fn login(&mut self, name: &str, password: &str) -> Result<(), WatchError> {
        if self.settings.server_station_key.is_empty() {
            return Err(WatchError::Config(
                "server_station_key is empty: register the watch as a station on the server"
                    .to_string(),
            ));
        }
        let mut result = self.client.login(name, password, APP);
        if not_connected(&result) && self.relocate() {
            result = self.client.login(name, password, APP);
        }
        let session = result.map_err(failure)?;
        if session.app != APP {
            // the server gives a login the application of its station: this key belongs to another kind of station
            let _ = self.client.logout();
            return Err(WatchError::Config(
                "the key is of a station that is not registered as the application watch"
                    .to_string(),
            ));
        }
        match self.client.store_warning() {
            Some(why) => Err(WatchError::Config(format!(
                "logged in, but the session could not be kept: {why}"
            ))),
            None => Ok(()),
        }
    }

    /// Makes the kept session last again, when there is one. A session the server no longer knows is forgotten; a link that is down changes nothing.
    pub fn renew(&mut self) {
        if !self.client.has_token() {
            return;
        }
        let result = self.client.refresh();
        if not_connected(&result) && self.relocate() {
            let _ = self.client.refresh();
        }
    }

    /// Ends the session. The watch forgets it whatever the server says.
    pub fn logout(&mut self) -> Result<(), WatchError> {
        self.client.logout().map_err(failure)
    }

    fn call(
        &mut self,
        method: &str,
        path: &str,
        body: Option<&str>,
    ) -> Result<Response, WatchError> {
        if !self.client.has_token() {
            return Err(WatchError::NotLoggedIn);
        }
        let mut result = self.client.request(method, path, body);
        // a connection that could not be made sent nothing, so the request can be made once on the server found again
        if not_connected(&result) && self.relocate() {
            result = self.client.request(method, path, body);
        }
        match result {
            Ok(reply) => Ok(Response {
                status: reply.status,
                body: reply.body,
            }),
            Err(error) => match error.status() {
                Some(status) => Ok(Response {
                    status,
                    body: serde_json::json!({ "error": plain_code(error.code()) }).to_string(),
                }),
                None => Err(failure(error)),
            },
        }
    }
}

impl Transport for Server {
    fn get(&mut self, path: &str) -> Result<Response, WatchError> {
        self.call("GET", path, None)
    }

    fn post(&mut self, path: &str) -> Result<Response, WatchError> {
        self.call("POST", path, None)
    }

    fn post_json(&mut self, path: &str, body: &str) -> Result<Response, WatchError> {
        self.call("POST", path, Some(body))
    }
}

/// The servers that announce themselves on the local network, as `host:port` or `https://host:port`. Nothing is asked unless `server_mdns` is on, and what is found is only shown.
pub fn search(config: &Config) -> Result<Vec<String>, WatchError> {
    if !config.server.server_mdns {
        return Err(WatchError::Config(
            "server_mdns is off: set it to on to look for the server on the network".to_string(),
        ));
    }
    Ok(MdnsResolver::default().find(SEARCH_TIME))
}

/// The addresses of servers that prove `pin_text`, for the set-up of a watch: the host that the text of pairing names, if it names one, and what
/// announces itself on the local network. Each is asked for a TLS handshake that sends no request; one that does not prove the pin is left out.
pub fn find_pinned(
    pin_text: &str,
    finder: &dyn Discover,
    timeout: Duration,
) -> Result<Vec<String>, WatchError> {
    let (named, wanted) = pin::read(pin_text)?;
    let mut candidates: Vec<String> = named.map(|n| format!("https://{n}")).into_iter().collect();
    candidates.extend(
        finder
            .find(SEARCH_TIME)
            .iter()
            .take(MAX_CANDIDATES)
            // a server that announces a plain port is tried on the port of HTTPS
            .filter_map(|found| moved("https://server", found)),
    );
    let mut proven: Vec<String> = Vec::new();
    for address in candidates {
        // the key or the fingerprint says which server it is, whatever name the text of pairing had
        if !proven.contains(&address) && pin::proves(&address, &wanted, timeout).is_ok() {
            proven.push(address);
        }
    }
    Ok(proven)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_server_found_keeps_the_port_of_the_settings() {
        for (configured, found, wanted) in [
            (
                "https://cm5.local",
                "192.0.2.7:18200",
                Some("https://192.0.2.7:443"),
            ),
            (
                "https://cm5.local:8443/",
                "192.0.2.7:18200",
                Some("https://192.0.2.7:8443"),
            ),
            (
                "https://[fd00::1]",
                "[fd00::2]:18200",
                Some("https://[fd00::2]:443"),
            ),
            (
                "https://cm5.local:8443",
                "https://192.0.2.7:443",
                Some("https://192.0.2.7:443"),
            ),
            (
                "https://cm5.local",
                "https://[fd00::2]:9443",
                Some("https://[fd00::2]:9443"),
            ),
            ("https://cm5.local", "https://a b:443", None),
            ("https://cm5.local", "https://a/b:443", None),
            ("https://cm5.local", "https://h:0", None),
            ("https://cm5.local", "a b:18200", None),
            ("https://cm5.local", "nothing", None),
        ] {
            assert_eq!(moved(configured, found).as_deref(), wanted, "{found}");
        }
    }
}
