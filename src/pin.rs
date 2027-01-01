// =============================================================================
// EH3D-WATCH - src/pin.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! What a person writes to pin the certificate of the server, in one of two forms:
//!
//! * the SHA-256 fingerprint of the certificate (64 hexadecimal digits, colons allowed, several separated by commas), the form of `server_tls_pin`;
//! * the text of the QR code of pairing, `eh3d-pin:<base64>` or `eh3d-pin:<host>:<base64>`: the SHA-256 of the public key of a certificate the server shows.
//!
//! The link to the server only compares fingerprints of certificates, so a pinned key is first turned into the fingerprint of the certificate that the server shows with it: a TLS
//! handshake that sends no request. The key has to be that of the certificate itself, or of an authority in the chain that really signed it (and then the dates are checked too).

use crate::error::WatchError;
use eh3d_serverclient::settings::normalize_pin;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{verify_tls12_signature, verify_tls13_signature, WebPkiSupportedAlgorithms};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{
    ClientConfig, ClientConnection, DigitallySignedStruct, Error as TlsError, SignatureScheme,
};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The start of the text of the QR code of pairing.
pub const QR_PREFIX: &str = "eh3d-pin:";

/// A pin as the person wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pin {
    /// Fingerprints of certificates, in the form of the setting `server_tls_pin`.
    Certificate(String),
    /// The SHA-256 of a public key, in base64.
    Key(String),
}

/// The host of an `https://host[:port]` address, without brackets.
pub fn host_of(address: &str) -> Option<String> {
    let authority = authority_of(address)?;
    let host = match authority.strip_prefix('[') {
        Some(v6) => v6.split(']').next()?,
        None => authority.rsplit_once(':')?.0,
    };
    (!host.is_empty()).then(|| host.to_string())
}

/// `host:port` of an `https://` address, with 443 when it gives no port.
fn authority_of(address: &str) -> Option<String> {
    let address = address.trim();
    if !address
        .get(..8)
        .is_some_and(|s| s.eq_ignore_ascii_case("https://"))
    {
        return None;
    }
    let rest = address[8..].trim_end_matches('/');
    let plain = !rest.is_empty()
        && !rest
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || matches!(c, '/' | '@' | '?' | '#'));
    if !plain {
        return None;
    }
    let has_port = match rest.strip_prefix('[') {
        Some(v6) => v6.contains("]:"),
        None => rest.contains(':'),
    };
    Some(if has_port {
        rest.to_string()
    } else {
        format!("{rest}:443")
    })
}

/// A SHA-256 in base64: 43 characters of the alphabet and one `=`.
fn is_key_pin(text: &str) -> bool {
    text.len() == 44
        && text.ends_with('=')
        && text[..43]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/')
}

fn bad_pin(why: &str) -> WatchError {
    WatchError::Config(format!("fingerprint: {why}"))
}

/// Reads what the person wrote, before an address is known: the pin, and the host that a text of pairing names (with its brackets), if it names one.
pub fn read(text: &str) -> Result<(Option<String>, Pin), WatchError> {
    let text = text.trim();
    let is_qr = text
        .get(..QR_PREFIX.len())
        .is_some_and(|s| s.eq_ignore_ascii_case(QR_PREFIX));
    if !is_qr {
        let all: Option<Vec<String>> = text.split(',').map(normalize_pin).collect();
        return match all {
            Some(pins) if pins.len() <= 4 => Ok((None, Pin::Certificate(pins.join(",")))),
            _ => Err(bad_pin("write 64 hexadecimal digits or the eh3d-pin text")),
        };
    }
    let rest = &text[QR_PREFIX.len()..];
    if is_key_pin(rest) {
        return Ok((None, Pin::Key(rest.to_string())));
    }
    let (named, key) = rest.rsplit_once(':').ok_or_else(|| bad_pin("not a pin"))?;
    if !is_key_pin(key) {
        return Err(bad_pin("not a pin"));
    }
    Ok((Some(named.to_string()), Pin::Key(key.to_string())))
}

/// The text of pairing without the host it names, for an address found by another name: the key is what says which server it is. Any other text is given back
/// as it is.
pub fn without_name(text: &str) -> String {
    match read(text) {
        Ok((Some(_), Pin::Key(key))) => format!("{QR_PREFIX}{key}"),
        _ => text.trim().to_string(),
    }
}

/// Connects to the first of `targets` that answers; `timeout` is for all of them together, shared among the ones still to be tried.
fn connect_any(targets: &[SocketAddr], timeout: Duration) -> std::io::Result<TcpStream> {
    let until = Instant::now() + timeout;
    let mut last = std::io::Error::new(std::io::ErrorKind::NotFound, "no address");
    for (at, target) in targets.iter().enumerate() {
        let left = u32::try_from(targets.len() - at).unwrap_or(u32::MAX);
        let share = until.saturating_duration_since(Instant::now()) / left;
        if share.is_zero() {
            break;
        }
        match TcpStream::connect_timeout(target, share) {
            Ok(socket) => return Ok(socket),
            Err(e) => last = e,
        }
    }
    Err(last)
}

/// Reads what the person wrote for the server at `address`. A text of pairing that names another host is refused.
pub fn parse(text: &str, address: &str) -> Result<Pin, WatchError> {
    let (named, pin) = read(text)?;
    if let Some(named) = named {
        let named = named.trim_start_matches('[').trim_end_matches(']');
        if !host_of(address).is_some_and(|host| host.eq_ignore_ascii_case(named)) {
            return Err(bad_pin("the pin is for another server"));
        }
    }
    Ok(pin)
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let mut n = 0u32;
        for i in 0..3 {
            n = (n << 8) | u32::from(chunk.get(i).copied().unwrap_or(0));
        }
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[(n >> (18 - 6 * i)) as usize & 63]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The base64 SHA-256 of the public key (SubjectPublicKeyInfo) of a certificate.
pub fn key_pin_of(certificate: &CertificateDer<'_>) -> Option<String> {
    let parsed = webpki::EndEntityCert::try_from(certificate).ok()?;
    let digest = ring::digest::digest(
        &ring::digest::SHA256,
        parsed.subject_public_key_info().as_ref(),
    );
    Some(base64(digest.as_ref()))
}

#[derive(Debug)]
struct PinVerifier {
    pin: Pin,
    algorithms: WebPkiSupportedAlgorithms,
}

impl PinVerifier {
    /// Whether the certificate of the server has a pinned fingerprint, or the pinned key, or was really signed by an authority of the chain that has that key.
    fn holds(&self, leaf: &CertificateDer<'_>, rest: &[CertificateDer<'_>], now: UnixTime) -> bool {
        let key = match &self.pin {
            Pin::Certificate(all) => {
                let shown = eh3d_serverclient::tls::fingerprint(leaf.as_ref());
                return all.split(',').any(|one| one == shown);
            }
            Pin::Key(key) => key,
        };
        if key_pin_of(leaf).is_some_and(|k| &k == key) {
            return true;
        }
        let Ok(end) = webpki::EndEntityCert::try_from(leaf) else {
            return false;
        };
        rest.iter()
            .filter(|c| key_pin_of(c).is_some_and(|k| &k == key))
            .any(|authority| {
                let Ok(anchor) = webpki::anchor_from_trusted_cert(authority) else {
                    return false;
                };
                let anchors = [anchor];
                end.verify_for_usage(
                    self.algorithms.all,
                    &anchors,
                    rest,
                    now,
                    webpki::KeyUsage::server_auth(),
                    None,
                    None,
                )
                .is_ok()
            })
    }
}

impl ServerCertVerifier for PinVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, TlsError> {
        if self.holds(end_entity, intermediates, now) {
            Ok(ServerCertVerified::assertion())
        } else {
            Err(TlsError::General(
                "the certificate of the server is not a pinned one".into(),
            ))
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        verify_tls12_signature(message, cert, dss, &self.algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        verify_tls13_signature(message, cert, dss, &self.algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}

/// The fingerprint of the certificate that the server at `address` shows with the pinned key `key`. Only the handshake is made: nothing is sent to the server.
pub fn certificate_for_key(
    address: &str,
    key: &str,
    timeout: Duration,
) -> Result<String, WatchError> {
    proves(address, &Pin::Key(key.to_string()), timeout)
}

/// The fingerprint of the certificate of the server at `address`, only when it proves `pin`. Only the handshake is made: nothing is sent to the server.
pub fn proves(address: &str, pin: &Pin, timeout: Duration) -> Result<String, WatchError> {
    let bad = |why: String| WatchError::Config(why);
    let link = |why: String| WatchError::Link(why);
    let authority =
        authority_of(address).ok_or_else(|| bad("the address has to be https://".to_string()))?;
    let host = host_of(address).ok_or_else(|| bad("the address has no host".to_string()))?;
    let name = match host.parse::<IpAddr>() {
        Ok(ip) => ServerName::IpAddress(ip.into()),
        Err(_) => ServerName::try_from(host).map_err(|_| bad("not a name".to_string()))?,
    };
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let verifier = Arc::new(PinVerifier {
        pin: pin.clone(),
        algorithms: provider.signature_verification_algorithms,
    });
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| link(e.to_string()))?
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth();
    // a name can have several addresses, and the first one may not answer
    let targets: Vec<SocketAddr> = authority
        .to_socket_addrs()
        .map_err(|e| link(e.to_string()))?
        .collect();
    let mut socket = connect_any(&targets, timeout).map_err(|e| link(e.to_string()))?;
    socket
        .set_read_timeout(Some(timeout))
        .and_then(|()| socket.set_write_timeout(Some(timeout)))
        .map_err(|e| link(e.to_string()))?;
    let mut connection =
        ClientConnection::new(Arc::new(config), name).map_err(|e| link(e.to_string()))?;
    while connection.is_handshaking() {
        connection
            .complete_io(&mut socket)
            .map_err(|e| link(format!("the TLS handshake failed: {e}")))?;
    }
    connection
        .peer_certificates()
        .and_then(<[CertificateDer<'_>]>::first)
        .map(|leaf| eh3d_serverclient::tls::fingerprint(leaf.as_ref()))
        .ok_or_else(|| link("the server showed no certificate".to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

    #[test]
    fn the_next_address_of_a_name_is_tried_when_the_first_does_not_answer() {
        let closed = {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            listener.local_addr().unwrap()
        };
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let open = listener.local_addr().unwrap();
        let socket = connect_any(&[closed, open], Duration::from_secs(10)).unwrap();
        assert_eq!(socket.peer_addr().unwrap(), open);
        assert!(connect_any(&[], Duration::from_secs(1)).is_err());
    }

    #[test]
    fn a_fingerprint_written_by_hand_is_read_with_or_without_colons() {
        let hex = "ab".repeat(32);
        let colons = vec!["AB"; 32].join(":");
        for text in [hex.clone(), format!("  {colons} ")] {
            assert_eq!(
                parse(&text, "https://cm5.local").unwrap(),
                Pin::Certificate(hex.clone())
            );
        }
        for bad in ["", "ab", "zz", &"a".repeat(63)] {
            assert!(parse(bad, "https://cm5.local").is_err(), "{bad}");
        }
        let five = [hex.as_str(); 5].join(",");
        assert!(parse(&five, "https://cm5.local").is_err());
    }

    #[test]
    fn the_text_of_pairing_is_read_and_has_to_be_for_that_server() {
        let address = "https://cm5.local:8443";
        for text in [
            format!("eh3d-pin:{KEY}"),
            format!("eh3d-pin:CM5.local:{KEY}"),
        ] {
            assert_eq!(parse(&text, address).unwrap(), Pin::Key(KEY.to_string()));
        }
        assert_eq!(
            parse(
                &format!("eh3d-pin:[fd00::1]:{KEY}"),
                "https://[fd00::1]:8443"
            )
            .unwrap(),
            Pin::Key(KEY.to_string())
        );
        for bad in [
            format!("eh3d-pin:other.local:{KEY}"),
            "eh3d-pin:".to_string(),
            "eh3d-pin:abc".to_string(),
            format!("eh3d-pin:{}", &KEY[1..]),
        ] {
            assert!(parse(&bad, address).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_a_plain_https_address_has_a_host() {
        assert_eq!(host_of("https://cm5.local").as_deref(), Some("cm5.local"));
        assert_eq!(
            host_of("HTTPS://192.0.2.7:8443/").as_deref(),
            Some("192.0.2.7")
        );
        for bad in [
            "http://cm5.local",
            "cm5.local",
            "https://",
            "https://a@b",
            "https://a b",
            "https://a/x",
        ] {
            assert_eq!(host_of(bad), None, "{bad}");
        }
    }

    #[test]
    fn base64_is_the_usual_one() {
        for (input, wanted) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(input.as_bytes()), wanted);
        }
    }
}
