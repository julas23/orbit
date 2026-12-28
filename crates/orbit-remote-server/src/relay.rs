//! From outside the network, through one TCP port: a proxy on this computer
//! (haproxy, `examples/remote/`) takes the TLS and hands the page and its
//! WebSocket on to here, and a TURN server beside it (coturn) carries the
//! picture and the input, which stay encrypted end to end (DTLS).
//!
//! `/etc/orbit/remote-relay.json`, `{"secret": "…"}`, is coturn's
//! `static-auth-secret`: from it each paired client gets a password of its
//! own, good for a few minutes. Without the file there is no relay.

use std::{
    net::IpAddr,
    time::{SystemTime, UNIX_EPOCH},
};

use base64::{Engine, prelude::BASE64_STANDARD};
use serde_json::{Value, json};
use sha1::{Digest, Sha1};

const FILE: &str = "/etc/orbit/remote-relay.json";
/// Seconds to begin a session with it; one begun goes on.
const GOOD_FOR: u64 = 600;

fn hmac_sha1(key: &[u8], text: &[u8]) -> [u8; 20] {
    let mut block = [0u8; 64];
    if key.len() > 64 {
        block[..20].copy_from_slice(&Sha1::digest(key));
    } else {
        block[..key.len()].copy_from_slice(key);
    }
    let inner = Sha1::new()
        .chain_update(block.map(|b| b ^ 0x36))
        .chain_update(text)
        .finalize();
    Sha1::new()
        .chain_update(block.map(|b| b ^ 0x5c))
        .chain_update(inner)
        .finalize()
        .into()
}

/// What a client needs to use the relay, for the answer to its pairing.
pub fn pass() -> Option<Value> {
    let text = std::fs::read_to_string(FILE).ok()?;
    let secret = serde_json::from_str::<Value>(&text).ok()?["secret"]
        .as_str()?
        .to_owned();
    let until = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() + GOOD_FOR;
    let username = until.to_string();
    let credential = BASE64_STANDARD.encode(hmac_sha1(secret.as_bytes(), username.as_bytes()));
    Some(json!({ "username": username, "credential": credential }))
}

/// Who is really there: `peer`, or behind the proxy on this computer the
/// address it saw (the last one: those before are the client's word).
pub fn seen(peer: IpAddr, forwarded: Option<&str>) -> IpAddr {
    match forwarded {
        Some(f) if peer.is_loopback() => f.rsplit(',').next().and_then(|a| a.trim().parse().ok()).unwrap_or(peer),
        _ => peer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_as_rfc_2202() {
        let hex = |b: [u8; 20]| b.iter().map(|b| format!("{b:02x}")).collect::<String>();
        assert_eq!(
            hex(hmac_sha1(b"Jefe", b"what do ya want for nothing?")),
            "effcdf6ae5eb2fa2d27416d5f184df9c259a7c79"
        );
        assert_eq!(
            hex(hmac_sha1(
                &[0xaa; 80],
                b"Test Using Larger Than Block-Size Key - Hash Key First"
            )),
            "aa4ae5e15272d00e95705637ce8a3b55ed402112"
        );
    }

    #[test]
    fn believes_only_the_proxy_here() {
        let (home, lan): (IpAddr, IpAddr) = ("127.0.0.1".parse().unwrap(), "10.0.0.9".parse().unwrap());
        assert_eq!(seen(home, Some("1.1.1.1, 203.0.113.7")).to_string(), "203.0.113.7");
        assert_eq!(seen(lan, Some("203.0.113.7")), lan);
        assert_eq!(seen(home, None), home);
    }
}
