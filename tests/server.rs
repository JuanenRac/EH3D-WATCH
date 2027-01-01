// =============================================================================
// EH3D-WATCH - tests/server.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The link to the server against a server of the tests: HTTPS on this computer with a certificate made for the test, answering the routes the watch uses in the form
//! EH3D-SERVER gives them. It is not EH3D-SERVER: it shows what the watch sends and how it reads what comes back.

use eh3d_watch::app;
use eh3d_watch::cli::run_with_input;
use eh3d_watch::config::Config;
use eh3d_watch::lang::Lang;
use eh3d_watch::server::Server;
use eh3d_watch::watch::Watch;
use eh3d_watch::WatchError;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;

const KEY: &str = "eh3dst_watch_test_key";
const TOKEN: &str = "session-of-the-test";

#[derive(Default)]
struct State {
    /// `METHOD path` of every request that arrived.
    seen: Vec<String>,
    /// The body of every request that had one.
    bodies: Vec<String>,
    /// The application of the station of the key.
    station_app: String,
    /// The server no longer knows the session.
    forgot: bool,
    /// How many connections are cut before the handshake.
    cut: usize,
    /// The job of the fleet waits for a tool change.
    waiting: bool,
}

struct TestServer {
    port: u16,
    pin: String,
    state: Arc<Mutex<State>>,
}

impl TestServer {
    fn seen(&self) -> Vec<String> {
        self.state.lock().unwrap().seen.clone()
    }
}

fn answer(state: &mut State, line: &str, head: &str, body: &str) -> (u16, String) {
    let logged = head.contains(&format!("Authorization: Bearer {TOKEN}")) && !state.forgot;
    if line == "GET /api/v1/health" {
        return (200, r#"{"name":"EH3D-SERVER","status":"ok"}"#.to_string());
    }
    if line == "POST /api/v1/auth/login" {
        if !body.contains(KEY) || !body.contains("\"password\":\"right\"") {
            return (401, r#"{"error":"bad_credentials"}"#.to_string());
        }
        let app = &state.station_app;
        return (
            200,
            format!(
                r#"{{"token":"{TOKEN}","name":"ana","role":"operator","app":"{app}","station":true,"session_id":"s1","expires_s":3600}}"#
            ),
        );
    }
    if !logged {
        return (401, r#"{"error":"unauthorized"}"#.to_string());
    }
    let ok = |text: &str| (200, text.to_string());
    match line {
        "POST /api/v1/auth/refresh" => ok(r#"{"expires_s":3600}"#),
        "POST /api/v1/auth/logout" => ok(r#"{"ok":true}"#),
        "GET /api/v1/fleet" if state.waiting => ok(
            r#"{"machines":[{"id":"drill","name":"Drill","state":"waiting","job":{"id":"j1","percent":30,"pause":{"kind":"tool_change","tool":4,"question":"q1"}}}]}"#,
        ),
        "GET /api/v1/fleet" => ok(
            r#"{"machines":[{"id":"drill","name":"Drill","state":"busy","job":{"id":"j1","percent":30,"pause":null}}]}"#,
        ),
        "GET /api/v1/work/machines" => ok(
            r#"{"machines":[{"id":"cnc","name":"CNC","plugin":"cnc","job":"w1","capabilities":{"pause":"all"}}]}"#,
        ),
        "POST /api/v1/jobs/j1/pause" => ok(r#"{"ok":true}"#),
        "POST /api/v1/work/jobs/w1/pause" => ok(r#"{"id":"w1","state":"paused"}"#),
        "GET /api/v1/printers" => ok(r#"{"printers":[]}"#),
        "GET /api/v1/pnp/nodes" => (501, r#"{"error":"pnp_nodes_off"}"#.to_string()),
        _ => (404, r#"{"error":"not_found"}"#.to_string()),
    }
}

fn serve(mut socket: TcpStream, tls: Arc<ServerConfig>, state: &Mutex<State>) {
    {
        let mut s = state.lock().unwrap();
        if s.cut > 0 {
            s.cut -= 1;
            return;
        }
    }
    let Ok(mut conn) = ServerConnection::new(tls) else {
        return;
    };
    if conn.complete_io(&mut socket).is_err() {
        return;
    }
    let mut stream = StreamOwned::new(conn, socket);
    let mut got = Vec::new();
    let mut buffer = [0u8; 4096];
    loop {
        if let Some(at) = got.windows(4).position(|w| w == b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&got[..at]).into_owned();
            let length = head
                .lines()
                .find_map(|l| {
                    let (name, value) = l.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().ok())?
                })
                .unwrap_or(0);
            if got.len() >= at + 4 + length {
                let body = String::from_utf8_lossy(&got[at + 4..]).into_owned();
                let mut words = head.split_whitespace();
                let line = format!(
                    "{} {}",
                    words.next().unwrap_or(""),
                    words.next().unwrap_or("")
                );
                let (status, text) = {
                    let mut s = state.lock().unwrap();
                    s.seen.push(line.clone());
                    if !body.is_empty() {
                        s.bodies.push(body.clone());
                    }
                    answer(&mut s, &line, &head, &body)
                };
                let reply = format!(
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
                    text.len()
                );
                let _ = stream.write_all(reply.as_bytes());
                let _ = stream.flush();
                stream.conn.send_close_notify();
                let _ = stream.conn.complete_io(&mut stream.sock);
                return;
            }
        }
        match stream.read(&mut buffer) {
            Ok(0) | Err(_) => return,
            Ok(n) => got.extend_from_slice(&buffer[..n]),
        }
    }
}

fn start() -> TestServer {
    let made = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(made.key_pair.serialize_der()));
    start_with(vec![made.cert.der().clone()], key)
}

/// A server that shows `chain`, the certificate of `key` first.
fn start_with(chain: Vec<CertificateDer<'static>>, key: PrivateKeyDer<'static>) -> TestServer {
    let pin = eh3d_serverclient::tls::fingerprint(chain[0].as_ref());
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let tls = Arc::new(
        ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(chain, key)
            .unwrap(),
    );
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let state = Arc::new(Mutex::new(State {
        station_app: "watch".to_string(),
        ..State::default()
    }));
    let shared = state.clone();
    thread::spawn(move || {
        for socket in listener.incoming().flatten() {
            serve(socket, tls.clone(), &shared);
        }
    });
    TestServer { port, pin, state }
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("eh3d_watch_srv_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn text(address: &str, pin: &str, session: &std::path::Path, extra: &str) -> String {
    format!(
        "[server]\ntransport = server\nserver_address = {address}\nserver_tls_pin = {pin}\nserver_station_key = {KEY}\nsession_file = {}\n{extra}",
        session.display()
    )
}

fn config(server: &TestServer, name: &str, extra: &str) -> Config {
    let session = folder(name).join("session");
    Config::parse(&text(
        &format!("https://127.0.0.1:{}", server.port),
        &server.pin,
        &session,
        extra,
    ))
    .unwrap()
}

fn watch(config: &Config) -> Watch<Server> {
    Watch::new(Server::open(config).unwrap(), config.clone(), Lang::En)
}

fn logged_in(config: &Config) {
    Server::open(config).unwrap().login("ana", "right").unwrap();
}

#[test]
fn the_watch_talks_to_a_real_server() {
    let server = start();
    let config = config(&server, "talk", "");
    logged_in(&config);
    {
        let state = server.state.lock().unwrap();
        assert!(state.bodies[0].contains("\"app\":\"watch\""));
        assert!(state.bodies[0].contains(KEY));
    }
    // only the token is kept, never the password or the key
    let kept = std::fs::read_to_string(&config.session_file).unwrap();
    assert_eq!(kept, format!("pin:{}\n{TOKEN}\n", server.pin));
    let mut w = watch(&config);
    let fleet = w.refresh().unwrap();
    let lines = w.screen(&fleet);
    assert_eq!(lines[0], "REAL SERVER");
    assert_eq!(lines[1], "Drill: busy 30%");
}

#[test]
fn a_certificate_that_is_not_pinned_gets_nothing() {
    let server = start();
    let other = start();
    let session = folder("pin").join("session");
    let config = Config::parse(&text(
        &format!("https://127.0.0.1:{}", server.port),
        &other.pin,
        &session,
        "",
    ))
    .unwrap();
    let why = Server::open(&config)
        .unwrap()
        .login("ana", "right")
        .unwrap_err();
    assert!(matches!(why, WatchError::Link(_)), "{why}");
    assert!(server.seen().is_empty());
    assert!(!session.exists());
}

#[test]
fn without_a_session_nothing_is_sent() {
    let server = start();
    let config = config(&server, "nosession", "[stop]\nsoftware_stop_enabled = 1\n");
    let mut w = watch(&config);
    assert_eq!(w.refresh().unwrap_err(), WatchError::NotLoggedIn);
    let why = w.stop_all(true).unwrap_err();
    assert_eq!(why, WatchError::NotLoggedIn);
    assert!(w.stop_unsure_text(&why).is_some());
    assert!(server.seen().is_empty());
}

#[test]
fn a_wrong_password_and_a_station_of_another_application_are_refused() {
    let server = start();
    let config = config(&server, "refused", "");
    let why = Server::open(&config)
        .unwrap()
        .login("ana", "wrong")
        .unwrap_err();
    assert!(
        matches!(why, WatchError::Server { status: 401, .. }),
        "{why}"
    );
    server.state.lock().unwrap().station_app = "studio".to_string();
    let why = Server::open(&config)
        .unwrap()
        .login("ana", "right")
        .unwrap_err();
    assert!(matches!(why, WatchError::Config(_)), "{why}");
    assert!(!Server::open(&config).unwrap().has_session());
    assert!(server
        .seen()
        .contains(&"POST /api/v1/auth/logout".to_string()));
}

#[test]
fn pause_all_asks_the_server_for_pauses_only() {
    let server = start();
    let config = config(&server, "stop", "[stop]\nsoftware_stop_enabled = 1\n");
    logged_in(&config);
    let mut w = watch(&config);
    let report = w.stop_all(true).unwrap();
    assert!(!report.unread);
    let posts: Vec<String> = server
        .seen()
        .into_iter()
        .filter(|l| l.starts_with("POST") && !l.contains("/auth/"))
        .collect();
    assert_eq!(
        posts,
        [
            "POST /api/v1/jobs/j1/pause",
            "POST /api/v1/work/jobs/w1/pause"
        ]
    );
    assert!(w.stop_screen(&report).iter().any(|l| l == "paused: CNC"));
}

#[test]
fn a_link_that_drops_is_tried_again_and_a_session_the_server_forgot_is_dropped() {
    let server = start();
    let config = config(&server, "again", "");
    logged_in(&config);
    let mut w = watch(&config);
    server.state.lock().unwrap().cut = 1;
    assert!(w.refresh().is_ok());
    server.state.lock().unwrap().forgot = true;
    let why = w.refresh().unwrap_err();
    assert!(
        matches!(why, WatchError::Server { status: 401, .. }),
        "{why}"
    );
    assert!(!std::path::Path::new(&config.session_file).exists());
    assert_eq!(w.refresh().unwrap_err(), WatchError::NotLoggedIn);
}

struct Fixed(Vec<String>);

impl eh3d_serverclient::Discover for Fixed {
    fn find(&self, _within: std::time::Duration) -> Vec<String> {
        self.0.clone()
    }
}

#[test]
fn the_session_kept_for_one_server_is_not_sent_to_another() {
    let first = start();
    let second = start();
    let session = folder("two-servers").join("session");
    let at = |server: &TestServer| {
        Config::parse(&text(
            &format!("https://127.0.0.1:{}", server.port),
            &server.pin,
            &session,
            "",
        ))
        .unwrap()
    };
    logged_in(&at(&first));
    let why = watch(&at(&second)).refresh().unwrap_err();
    assert_eq!(why, WatchError::NotLoggedIn);
    assert!(
        !second.seen().iter().any(|l| l.contains("/fleet")),
        "{:?}",
        second.seen()
    );
    assert!(watch(&at(&first)).refresh().is_ok());
}

#[test]
fn a_server_that_moved_is_found_and_has_to_prove_the_pinned_certificate() {
    let server = start();
    let session = folder("moved").join("session");
    let at = |host: &str, pin: &str, extra: &str| {
        Config::parse(&text(
            &format!("https://{host}:{}", server.port),
            pin,
            &session,
            extra,
        ))
        .unwrap()
    };
    logged_in(&at("127.0.0.1", &server.pin, ""));
    let link = |config: &Config| {
        let found = Fixed(vec!["127.0.0.1:18200".to_string()]);
        Watch::new(
            Server::open(config).unwrap().with_finder(Box::new(found)),
            config.clone(),
            Lang::En,
        )
    };
    // off: nothing is looked for
    let gone = at("gone.invalid", &server.pin, "");
    assert!(matches!(
        link(&gone).refresh().unwrap_err(),
        WatchError::Link(_)
    ));
    let gone = at("gone.invalid", &server.pin, "server_mdns = on\n");
    assert!(link(&gone).refresh().is_ok());
    // a server with another certificate is not taken
    let before = server.seen().len();
    let other = start();
    // with a session of its own, so the link is tried and the server found is not the one of the pin
    std::fs::write(&session, format!("pin:{}\n{TOKEN}\n", other.pin)).unwrap();
    let strange = at("gone.invalid", &other.pin, "server_mdns = on\n");
    assert!(matches!(
        link(&strange).refresh().unwrap_err(),
        WatchError::Link(_)
    ));
    assert_eq!(server.seen().len(), before);
}

#[test]
fn the_command_line_logs_in_shows_the_server_and_logs_out() {
    let server = start();
    let dir = folder("cli");
    let cfg = dir.join("watch.cfg");
    std::fs::write(
        &cfg,
        text(
            &format!("https://127.0.0.1:{}", server.port),
            &server.pin,
            &dir.join("session"),
            "",
        ),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&cfg, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    let cfg = cfg.to_string_lossy().into_owned();
    let go = |args: &[&str], input: &str| {
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run_with_input(&args, &mut input.as_bytes(), &mut out, &mut err);
        (
            code,
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
        )
    };
    let (code, _, err) = go(&["status", "--config", &cfg], "");
    assert_eq!(code, 1);
    assert!(err.contains("EH3D-WATCH-006"), "{err}");
    let (code, _, _) = go(&["login", "ana", "--config", &cfg], "");
    assert_eq!(code, 2);
    let (code, out, err) = go(&["login", "ana", "--config", &cfg], "right\n");
    assert_eq!((code, out.as_str()), (0, "logged in\n"), "{err}");
    let (code, out, err) = go(&["status", "--config", &cfg], "");
    assert_eq!(code, 0, "{err}");
    assert!(out.starts_with("REAL SERVER"), "{out}");
    let (code, _, _) = go(&["status", "--scenario", "busy", "--config", &cfg], "");
    assert_eq!(code, 2);
    let (code, out, _) = go(&["logout", "--config", &cfg], "");
    assert_eq!((code, out.as_str()), (0, "logged out\n"));
    assert!(!dir.join("session").exists());
}

/// An authority made for the test and a certificate for this computer that it signed.
fn authority_and_leaf() -> (
    CertificateDer<'static>,
    CertificateDer<'static>,
    PrivateKeyDer<'static>,
) {
    let authority_key = rcgen::KeyPair::generate().unwrap();
    let mut params = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
    params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    let authority = params.self_signed(&authority_key).unwrap();
    let leaf_key = rcgen::KeyPair::generate().unwrap();
    let leaf = rcgen::CertificateParams::new(vec!["localhost".to_string()])
        .unwrap()
        .signed_by(&leaf_key, &authority, &authority_key)
        .unwrap();
    let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(leaf_key.serialize_der()));
    (authority.der().clone(), leaf.der().clone(), key)
}

fn request(server: &TestServer, pin: &str, op: &str, more: Value) -> Value {
    let mut request = json!({
        "op": op,
        "address": format!("https://127.0.0.1:{}", server.port),
        "pin": pin,
        "station_key": KEY,
    });
    for (key, value) in more.as_object().unwrap() {
        request[key.as_str()] = value.clone();
    }
    serde_json::from_str(&app::handle(&request.to_string())).unwrap()
}

fn app_login(server: &TestServer, pin: &str) -> String {
    let answer = request(
        server,
        pin,
        "login",
        json!({"name": "ana", "password": "right"}),
    );
    assert_eq!(answer["ok"], true, "{answer}");
    answer["token"].as_str().unwrap().to_string()
}

#[test]
fn the_application_logs_in_looks_holds_pauses_and_logs_out() {
    let server = start();
    let pin = server.pin.clone();
    let token = app_login(&server, &pin);
    assert_eq!(token, TOKEN);
    let answer = request(
        &server,
        &pin,
        "status",
        json!({"token": token, "soft_hold": true, "renew": true}),
    );
    assert_eq!(answer["machines"][0]["state"], "busy 30%", "{answer}");
    assert_eq!(answer["machines"][0]["can_hold"], true);
    let off = request(&server, &pin, "status", json!({"token": token}));
    assert_eq!(off["machines"][0]["can_hold"], false);
    let held = request(
        &server,
        &pin,
        "hold",
        json!({"token": token, "soft_hold": true, "confirmed": true, "machine": "drill"}),
    );
    assert_eq!(held["ok"], true, "{held}");
    let all = request(
        &server,
        &pin,
        "stop_all",
        json!({"token": token, "pause_all": true, "confirmed": true}),
    );
    assert!(all["lines"]
        .as_array()
        .unwrap()
        .contains(&json!("paused: CNC")));
    let out = request(&server, &pin, "logout", json!({"token": token}));
    assert_eq!(
        (out["ok"].clone(), out["token"].clone()),
        (json!(true), json!(""))
    );
}

#[test]
fn the_application_sends_no_order_that_is_off_or_not_confirmed() {
    let server = start();
    let pin = server.pin.clone();
    let token = app_login(&server, &pin);
    for (op, more) in [
        ("hold", json!({"confirmed": true, "machine": "drill"})),
        ("hold", json!({"soft_hold": true, "machine": "drill"})),
        ("stop_all", json!({"confirmed": true})),
        ("stop_all", json!({"pause_all": true})),
    ] {
        let mut more = more;
        more["token"] = json!(token);
        let answer = request(&server, &pin, op, more);
        assert_eq!(answer["ok"], false, "{op} {answer}");
    }
    assert!(!server.seen().iter().any(|l| l.ends_with("/pause")));
}

#[test]
fn the_pinned_public_key_of_the_certificate_is_taken_and_no_other() {
    let made = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(made.key_pair.serialize_der()));
    let key_pin = eh3d_watch::pin::key_pin_of(made.cert.der()).unwrap();
    let server = start_with(vec![made.cert.der().clone()], key);
    app_login(&server, &format!("eh3d-pin:{key_pin}"));
    let other = start();
    let answer = request(
        &other,
        &format!("eh3d-pin:{key_pin}"),
        "login",
        json!({"name": "ana", "password": "right"}),
    );
    assert_eq!(answer["ok"], false, "{answer}");
    assert!(other.seen().is_empty());
}

#[test]
fn a_pinned_authority_takes_only_a_certificate_it_signed() {
    let (authority, leaf, key) = authority_and_leaf();
    let key_pin = eh3d_watch::pin::key_pin_of(&authority).unwrap();
    let server = start_with(vec![leaf, authority.clone()], key);
    app_login(&server, &format!("eh3d-pin:127.0.0.1:{key_pin}"));
    // the same authority shown beside a certificate it did not sign proves nothing
    let made = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(made.key_pair.serialize_der()));
    let impostor = start_with(vec![made.cert.der().clone(), authority], key);
    let answer = request(
        &impostor,
        &format!("eh3d-pin:{key_pin}"),
        "login",
        json!({"name": "ana", "password": "right"}),
    );
    assert_eq!(answer["ok"], false, "{answer}");
    assert!(impostor.seen().is_empty());
}

#[test]
fn a_server_found_by_number_is_offered_for_a_pairing_text_with_a_name() {
    let made = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
    let key = PrivateKeyDer::from(PrivatePkcs8KeyDer::from(made.key_pair.serialize_der()));
    let key_pin = eh3d_watch::pin::key_pin_of(made.cert.der()).unwrap();
    let server = start_with(vec![made.cert.der().clone()], key);
    let announced = format!("https://127.0.0.1:{}", server.port);
    let found = Fixed(vec![announced.clone()]);
    let text = format!("eh3d-pin:other.invalid:{key_pin}");
    let timeout = std::time::Duration::from_secs(5);
    let proven = eh3d_watch::server::find_pinned(&text, &found, timeout).unwrap();
    assert_eq!(proven, [announced]);
    // and what is kept with that address is accepted for it
    app_login(&server, &eh3d_watch::pin::without_name(&text));
}

#[test]
fn a_hold_for_a_job_that_is_no_longer_there_sends_nothing() {
    let server = start();
    let pin = server.pin.clone();
    let token = app_login(&server, &pin);
    let answer = request(
        &server,
        &pin,
        "status",
        json!({"token": token, "soft_hold": true}),
    );
    assert_eq!(answer["machines"][0]["job"], "j1", "{answer}");
    let held = request(
        &server,
        &pin,
        "hold",
        json!({"token": token, "soft_hold": true, "confirmed": true, "machine": "drill", "job": "j0"}),
    );
    assert_eq!(held["ok"], true, "{held}");
    assert!(
        held["lines"][0].as_str().unwrap().contains("another job"),
        "{held}"
    );
    assert!(!server.seen().iter().any(|l| l.ends_with("/pause")));
}

#[test]
fn a_search_offers_only_the_servers_that_prove_the_pin() {
    let server = start();
    let other = start();
    let announced = |s: &TestServer| format!("https://127.0.0.1:{}", s.port);
    let found = Fixed(vec![announced(&other), announced(&server)]);
    let timeout = std::time::Duration::from_secs(5);
    let proven = eh3d_watch::server::find_pinned(&server.pin, &found, timeout).unwrap();
    assert_eq!(proven, [announced(&server)]);
    // nothing of the person or of the station is sent to find out
    assert!(server.seen().is_empty());
    assert!(other.seen().is_empty());
    let none = eh3d_watch::server::find_pinned(&"ab".repeat(32), &found, timeout).unwrap();
    assert!(none.is_empty());
}

#[test]
fn the_application_tells_a_job_that_waits_and_sends_it_the_pause() {
    let server = start();
    let pin = server.pin.clone();
    let token = app_login(&server, &pin);
    server.state.lock().unwrap().waiting = true;
    let answer = request(
        &server,
        &pin,
        "status",
        json!({"token": token, "soft_hold": true}),
    );
    let drill = &answer["machines"][0];
    assert_eq!(
        drill["state"], "waits for you: change the tool 4",
        "{answer}"
    );
    assert_eq!(drill["can_hold"], true);
    assert!(drill["waits"]
        .as_str()
        .unwrap()
        .contains("go to the machine"));
    let held = request(
        &server,
        &pin,
        "hold",
        json!({"token": token, "soft_hold": true, "confirmed": true, "machine": "drill"}),
    );
    assert_eq!(held["ok"], true, "{held}");
    assert!(server
        .seen()
        .contains(&"POST /api/v1/jobs/j1/pause".to_string()));
}
