// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The reader of IS-05 Connection APIs: the rows that the face wants, and the worker that reads only those.
//!
//! The flow is the wants. Each GET /api/is05 names the rows on screen (lib.rs status()). The worker reads only those
//! rows, each again after 3 seconds, while a GET asked for it in the last 10 seconds. Thus nothing is read while the tab is off
//! screen. The reader only reads: it never sends a PATCH.
//!
//! Why it is a separate file: this file reads the network. lib.rs makes the reply from what this file read. lib.rs
//! calls start() and state().

use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// The time after which the worker reads a row's IS-05 state again. Why: the face shows a live state.
const FRESH: Duration = Duration::from_secs(3);
/// The worker does not read a row that no GET asked for in this time. Why: no read while the tab is off screen.
const WANTED_FOR: Duration = Duration::from_secs(10);

/// What the worker read for one row: active, staged, the SDP (Session Description Protocol), the error, and when.
///
/// Why: lib.rs status() puts it into the rows of the reply.
#[derive(Clone, Default)]
pub(crate) struct Got {
    pub(crate) active: Value,
    pub(crate) staged: Value,
    pub(crate) sdp: Option<String>,
    pub(crate) error: Option<String>,
    at: Option<Instant>,
}

/// The rows that the face wants, and what the worker read for them.
///
/// Why: status() and the worker share this state through one mutex.
#[derive(Default)]
pub(crate) struct State {
    /// "senders/<id>" → (the Connection API (Application Programming Interface), the time of the last want, whole: also staged and the SDP)
    pub(crate) wants: HashMap<String, (String, Instant, bool)>,
    pub(crate) got: HashMap<String, Got>,
}

/// Locks the one state. Why: status() and the worker use the same state; a poisoned lock is used as it is.
pub(crate) fn state() -> MutexGuard<'static, State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(Default::default).lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Starts the worker thread. Why: lib.rs start() calls it when the Tap starts the plugin.
pub fn start() {
    std::thread::Builder::new().name("is05-read".into()).spawn(worker).ok();
}

/// The most bytes of one reply. Why: the address of an API comes from the network, and each row on screen keeps its
/// replies. The active state of a sender has about one kilobyte.
const LARGEST_REPLY: u64 = 256 * 1024;

/// Makes the HTTP (HyperText Transfer Protocol) agent of the worker (2 seconds to connect, 4 seconds for a reply). Why: a
/// dead API must not stop the worker. It follows no redirect: a device on the network must not send the Tap to another host.
fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(2)).timeout(Duration::from_secs(4)).redirects(0).build()
}

/// Gets one URL (Uniform Resource Locator) as text, at most LARGEST_REPLY. Why: get_json() and the SDP use it.
fn get_text(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    let response = agent.get(url).call().map_err(|error| error.to_string())?;
    if response.status() >= 300 {
        return Err(format!("{url}: status code {}", response.status()));
    }
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(response.into_reader(), LARGEST_REPLY + 1), &mut bytes).map_err(|error| error.to_string())?;
    if bytes.len() as u64 > LARGEST_REPLY {
        return Err(format!("{url}: the reply is larger than {LARGEST_REPLY} bytes"));
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// Gets one URL as JSON (JavaScript Object Notation). Why: read() gets the active and the staged parameters with it.
fn get_json(agent: &ureq::Agent, url: &str) -> Result<Value, String> {
    serde_json::from_str(&get_text(agent, url)?).map_err(|error| error.to_string())
}

/// Reads one row's `single/<kind>/<id>/active`. When `whole` is true, it also reads `staged` and a sender's
/// `transportfile`.
///
/// Why: the list needs only the active state. The opened row also shows the staged parameters and the SDP.
fn read(agent: &ureq::Agent, key: &str, connection_api: &str, whole: bool) -> Got {
    let base = format!("{}/single/{key}", connection_api.trim_end_matches('/'));
    let mut got = Got { at: Some(Instant::now()), ..Default::default() };
    match get_json(agent, &format!("{base}/active")) {
        Ok(active) => got.active = active,
        Err(error) => got.error = Some(error),
    }
    if whole && got.error.is_none() {
        got.staged = get_json(agent, &format!("{base}/staged")).unwrap_or(Value::Null);
        if key.starts_with("senders/") {
            got.sdp = get_text(agent, &format!("{base}/transportfile")).ok();
        }
    }
    got
}

/// The worker thread: each 250 milliseconds, it drops old wants, and reads each wanted row that is older than 3
/// seconds.
///
/// Why: the reply of GET /api/is05 must not wait for the network. It gives what the worker last read.
fn worker() {
    let agent = agent();
    while !wbs_common::is_shutting_down() {
        std::thread::sleep(Duration::from_millis(250));
        let todo: Vec<(String, String, bool)> = {
            let mut shared = state();
            shared.wants.retain(|_, (_, at, _)| at.elapsed() < WANTED_FOR);
            let wants: Vec<(String, String, bool)> = shared.wants.iter().map(|(key, (connection_api, _, whole))| (key.clone(), connection_api.clone(), *whole)).collect();
            let keep: Vec<String> = wants.iter().map(|want| want.0.clone()).collect();
            shared.got.retain(|key, _| keep.contains(key));
            wants.into_iter().filter(|(key, _, whole)| shared.got.get(key).and_then(|got| got.at).is_none_or(|read_at| read_at.elapsed() >= FRESH) || (*whole && shared.got.get(key).is_some_and(|got| got.staged.is_null() && got.error.is_none()))).collect()
        };
        for (key, connection_api, whole) in todo {
            let got = read(&agent, &key, &connection_api, whole);
            state().got.insert(key, got);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};

    /// A reply that is too large and a redirect are errors; a small reply is read.
    #[test]
    fn a_large_reply_and_a_redirect_are_refused() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut request = [0u8; 1024];
                let length = stream.read(&mut request).unwrap_or(0);
                let request = String::from_utf8_lossy(&request[..length]).into_owned();
                let answer = if request.starts_with("GET /elsewhere") {
                    "HTTP/1.1 302 Found\r\nLocation: /small\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string()
                } else {
                    let count = if request.starts_with("GET /large") { LARGEST_REPLY as usize } else { 1 };
                    format!("HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n\"{}\"", "a".repeat(count))
                };
                let _ = stream.write_all(answer.as_bytes());
            }
        });
        let agent = agent();
        assert_eq!(get_json(&agent, &format!("{base}/small")), Ok(Value::from("a")));
        assert!(get_json(&agent, &format!("{base}/large")).unwrap_err().contains("larger than"));
        assert!(get_json(&agent, &format!("{base}/elsewhere")).unwrap_err().contains("302"));
    }
}
