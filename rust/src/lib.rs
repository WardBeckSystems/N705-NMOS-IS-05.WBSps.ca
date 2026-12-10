// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! NMOS IS-05, a rack of the Discovery bay (user, 2026-12-09: "there should also be an NMOS-04 and 05 rack... each needs
//! a listing of all things found discovered"): every sender and receiver the IS-04 rack found (GET /api/is04, through
//! the plugin API) whose device offers an IS-05 Connection API (`urn:x-nmos:control:sr-ctrl/…`), with what it is doing
//! now: its active parameters (master_enable, where it sends or what it takes), and for the one opened its staged ones
//! and a sender's transport file (SDP).
//!
//! GET /api/is05?senders=<page>&receivers=<page>&node=<id>&open=<senders|receivers>/<id>
//!
//! Lazy (the flow is the wants): a GET names the rows on screen; a worker reads only those (each again after 3 s, while
//! asked in the last 10 s). Nothing is read with the tab off screen. Read only: nothing is ever PATCHed.

pub mod plugin;
pub use plugin::plug;

use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// A row's IS-05 state, read again after this
const FRESH: Duration = Duration::from_secs(3);
/// A row not asked for this long is not read
const WANTED_FOR: Duration = Duration::from_secs(10);

#[derive(Clone, Default)]
struct Got {
    active: Value,
    staged: Value,
    sdp: Option<String>,
    error: Option<String>,
    at: Option<Instant>,
}

#[derive(Default)]
struct State {
    /// "senders/<id>" → (the Connection API, wanted at, whole: staged and SDP too)
    wants: HashMap<String, (String, Instant, bool)>,
    got: HashMap<String, Got>,
}

fn state() -> MutexGuard<'static, State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

pub fn start() {
    std::thread::Builder::new().name("is05-read".into()).spawn(worker).ok();
}

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(2)).timeout(Duration::from_secs(4)).build()
}

fn get_json(a: &ureq::Agent, url: &str) -> Result<Value, String> {
    let t = a.get(url).call().map_err(|e| e.to_string())?.into_string().map_err(|e| e.to_string())?;
    serde_json::from_str(&t).map_err(|e| e.to_string())
}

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

/// A query value, %-encoded.
fn enc(v: &str) -> String {
    v.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// The page of `kind` from the IS-04 rack (GET /api/is04?kind=…).
fn is04(kind: &str, query: &str) -> Value {
    let mut q = format!("kind={kind}");
    for k in [kind, "node", "open", "rows"] {
        if let Some(v) = wbs_plugin::reply::qs_first(query, k) {
            q.push_str(&format!("&{k}={}", enc(&v)));
        }
    }
    match wbs_plugin::route_get("/api/is04", &q) {
        Some(Ok(wbs_plugin::Reply::Json(_, b))) => serde_json::from_slice(&b).unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

/// An address and port from a transport_params leg.
fn addr(tp: &Value, ip: &str, port: &str) -> Option<String> {
    let i = tp[ip].as_str().filter(|s| !s.is_empty() && *s != "auto")?;
    Some(match tp[port].as_u64() {
        Some(p) => format!("{i}:{p}"),
        None => i.to_string(),
    })
}

/// A row's second line from its active parameters.
fn line(kind: &str, active: &Value, labels: &HashMap<String, String>) -> String {
    if active.is_null() {
        return String::new();
    }
    if active["master_enable"].as_bool() != Some(true) {
        return "OFF".into();
    }
    let tp = &active["transport_params"][0];
    // IS-07 over MQTT or WebSocket: its topic, or where to connect
    let event = || tp["broker_topic"].as_str().or(tp["connection_uri"].as_str()).filter(|s| !s.is_empty() && *s != "auto").map(str::to_string);
    if kind == "senders" {
        return addr(tp, "destination_ip", "destination_port").or_else(event).map(|d| format!("→ {d}")).unwrap_or_else(|| "ON".into());
    }
    if let Some(l) = active["sender_id"].as_str().and_then(|id| labels.get(id)) {
        return format!("← {l}");
    }
    addr(tp, "multicast_ip", "destination_port").or_else(|| addr(tp, "interface_ip", "destination_port")).or_else(event).map(|d| format!("← {d}")).unwrap_or_else(|| "ON".into())
}

/// GET /api/is05
pub fn status(query: &str) -> Value {
    let open = wbs_plugin::reply::qs_first(query, "open").filter(|o| o.contains('/'));
    let mut kinds = Map::new();
    let mut apis: HashMap<String, usize> = HashMap::new();
    let mut labels: HashMap<String, String> = HashMap::new();
    let mut pages: Vec<(&str, Value)> = Vec::new();
    for kind in ["senders", "receivers"] {
        let mut d = is04(kind, query);
        let rows = d["kinds"][kind]["rows"].as_array().cloned().unwrap_or_default();
        for r in &rows {
            if kind == "senders" {
                labels.insert(r["id"].as_str().unwrap_or("").into(), r["label"].as_str().unwrap_or("").into());
            }
            if let Some(c) = r["conn"].as_str().filter(|c| !c.is_empty()) {
                *apis.entry(c.to_string()).or_default() += 1;
            }
        }
        let page = d["kinds"][kind].take();
        pages.push((kind, page));
        if open.as_deref().is_some_and(|o| o.starts_with(&format!("{kind}/"))) && !d["open"].is_null() {
            kinds.insert(format!("open_{kind}"), d["open"].take());
        }
    }
    let now = Instant::now();
    let mut s = state();
    for (kind, mut page) in pages {
        if let Some(rows) = page["rows"].as_array_mut() {
            for r in rows.iter_mut() {
                let key = format!("{kind}/{}", r["id"].as_str().unwrap_or(""));
                let conn = r["conn"].as_str().unwrap_or("").to_string();
                if conn.is_empty() {
                    r["is05"] = json!(false);
                    continue;
                }
                let whole = open.as_deref() == Some(key.as_str());
                let w = s.wants.entry(key.clone()).or_insert((conn, now, whole));
                w.1 = now;
                w.2 |= whole;
                r["is05"] = json!(true);
                if let Some(g) = s.got.get(&key) {
                    r["active"] = g.active.clone();
                    r["line"] = json!(line(kind, &g.active, &labels));
                    r["on"] = json!(g.active["master_enable"].as_bool() == Some(true));
                    r["error"] = json!(g.error);
                }
            }
        }
        kinds.insert(kind.into(), page);
    }
    // the opened one, whole
    let opened = open.as_deref().and_then(|o| {
        let kind = o.split('/').next()?;
        let mut v = kinds.remove(&format!("open_{kind}"))?;
        let key = o.to_string();
        if let Some(c) = v["conn"].as_str().filter(|c| !c.is_empty()) {
            let w = s.wants.entry(key.clone()).or_insert((c.to_string(), now, true));
            w.1 = now;
            w.2 = true;
        }
        if let Some(g) = s.got.get(&key) {
            v["active"] = g.active.clone();
            v["staged"] = g.staged.clone();
            v["sdp"] = json!(g.sdp);
            v["error"] = json!(g.error);
        }
        Some(v)
    });
    let mut apis: Vec<Value> = apis.into_iter().map(|(href, n)| json!({ "href": href, "shown": n })).collect();
    apis.sort_by_key(|a| a["href"].as_str().unwrap_or("").to_string());
    json!({ "senders": kinds.remove("senders"), "receivers": kinds.remove("receivers"), "open": opened, "apis": apis })
}
