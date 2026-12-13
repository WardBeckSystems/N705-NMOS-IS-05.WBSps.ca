// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The reader of IS-05 Connection APIs: the rows that the face wants, and the worker that reads only those.
//!
//! The flow is the wants. Each GET /api/is05 names the rows on screen (lib.rs status()). The worker reads only those
//! rows, each again after 3 s, while a GET asked for it in the last 10 s. Thus nothing is read while the tab is off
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

/// What the worker read for one row: active, staged, the SDP, the error, and when.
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
    /// "senders/<id>" → (the Connection API, the time of the last want, whole: also staged and the SDP)
    pub(crate) wants: HashMap<String, (String, Instant, bool)>,
    pub(crate) got: HashMap<String, Got>,
}

/// Locks the one state. Why: status() and the worker use the same state; a poisoned lock is used as it is.
pub(crate) fn state() -> MutexGuard<'static, State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// Starts the worker thread. Why: lib.rs start() calls it when the Tap starts the plugin.
pub fn start() {
    std::thread::Builder::new().name("is05-read".into()).spawn(worker).ok();
}

/// Makes the HTTP agent of the worker (2 s to connect, 4 s for a reply). Why: a dead API must not stop the worker.
fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(2)).timeout(Duration::from_secs(4)).build()
}

/// Gets one URL as JSON. Why: read() gets the active and the staged parameters with it.
fn get_json(a: &ureq::Agent, url: &str) -> Result<Value, String> {
    let t = a.get(url).call().map_err(|e| e.to_string())?.into_string().map_err(|e| e.to_string())?;
    serde_json::from_str(&t).map_err(|e| e.to_string())
}

/// Reads one row's `single/<kind>/<id>/active`. When `whole` is true, it also reads `staged` and a sender's
/// `transportfile`.
///
/// Why: the list needs only the active state. The opened row also shows the staged parameters and the SDP.
fn read(a: &ureq::Agent, key: &str, conn: &str, whole: bool) -> Got {
    let base = format!("{}/single/{key}", conn.trim_end_matches('/'));
    let mut g = Got { at: Some(Instant::now()), ..Default::default() };
    match get_json(a, &format!("{base}/active")) {
        Ok(v) => g.active = v,
        Err(e) => g.error = Some(e),
    }
    if whole && g.error.is_none() {
        g.staged = get_json(a, &format!("{base}/staged")).unwrap_or(Value::Null);
        if key.starts_with("senders/") {
            g.sdp = a.get(&format!("{base}/transportfile")).call().ok().and_then(|r| r.into_string().ok());
        }
    }
    g
}

/// The worker thread: each 250 ms, it drops old wants, and reads each wanted row that is older than 3 s.
///
/// Why: the reply of GET /api/is05 must not wait for the network. It gives what the worker last read.
fn worker() {
    let a = agent();
    while !wbs_common::is_shutting_down() {
        std::thread::sleep(Duration::from_millis(250));
        let todo: Vec<(String, String, bool)> = {
            let mut s = state();
            s.wants.retain(|_, (_, at, _)| at.elapsed() < WANTED_FOR);
            let wants: Vec<(String, String, bool)> = s.wants.iter().map(|(k, (c, _, w))| (k.clone(), c.clone(), *w)).collect();
            let keep: Vec<String> = wants.iter().map(|w| w.0.clone()).collect();
            s.got.retain(|k, _| keep.contains(k));
            wants.into_iter().filter(|(k, _, w)| s.got.get(k).and_then(|g| g.at).is_none_or(|t| t.elapsed() >= FRESH) || (*w && s.got.get(k).is_some_and(|g| g.staged.is_null() && g.error.is_none()))).collect()
        };
        for (key, conn, whole) in todo {
            let g = read(&a, &key, &conn, whole);
            state().got.insert(key, g);
        }
    }
}
