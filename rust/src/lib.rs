// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! NMOS IS-05: a rack of the Discovery bay. It lists each sender and receiver with its Connection API's state.
//!
//! Why: the user asked for it (user, 2026-12-09: "there should also be an NMOS-04 and 05 rack... each needs a
//! listing of all things found discovered").
//!
//! The rack lists each sender and receiver that the IS-04 rack found (GET /api/is04, through the plugin API) whose
//! device offers an IS-05 Connection API (`urn:x-nmos:control:sr-ctrl/…`). It shows what each one does now: its
//! active parameters (master_enable, where it sends or what it takes). For the opened one, it also shows the staged
//! parameters and a sender's transport file (SDP).
//!
//! GET /api/is05?senders=<page>&receivers=<page>&node=<id>&open=<senders|receivers>/<id>
//!
//! Files:
//! - lib.rs (this file): the reply of GET /api/is05.
//! - reader.rs: the wants and the worker that reads the Connection APIs (lazy: only the rows on screen). It only
//!   reads; it never sends a PATCH.
//! - plugin.rs: the plugin that connects the crate to the Tap host.
//!
//! Example: the JSON of GET /api/is05 in Rust. The senders and receivers come from the `wbs-is04` plugin: the host
//! registers both plugins, and `start()` starts the reader of the Connection APIs.
//!
//! ```
//! // The same query as GET /api/is05?senders=0&receivers=0: the first page of each list.
//! let d = wbs_is05::status("senders=0&receivers=0");
//! println!("{} senders, {} receivers", d["senders"]["total"], d["receivers"]["total"]);
//! for api in d["apis"].as_array().unwrap() {
//!     println!("{} ({} lines)", api["href"], api["shown"]);
//! }
//! assert!(d["open"].is_null()); // no `open=senders/<id>` in the query
//! ```

pub mod plugin;
mod reader;
pub use plugin::plug;
pub use reader::start;

use reader::state;
use serde_json::{json, Map, Value};
use std::collections::HashMap;
use std::time::Instant;

/// Gives a query value, %-encoded. Why: is04() passes the face's query values on to /api/is04.
fn enc(v: &str) -> String {
    v.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Gives the page of `kind` from the IS-04 rack (GET /api/is04?kind=…, through the plugin API).
///
/// Why: IS-04 finds the senders and receivers and their Connection APIs. This crate does not depend on wbs-is04.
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

/// Gives "address:port" (or the address) from a transport_params leg, or None for an empty or "auto" address.
///
/// Why: line() shows where a sender sends and what a receiver takes.
fn addr(tp: &Value, ip: &str, port: &str) -> Option<String> {
    let i = tp[ip].as_str().filter(|s| !s.is_empty() && *s != "auto")?;
    Some(match tp[port].as_u64() {
        Some(p) => format!("{i}:{p}"),
        None => i.to_string(),
    })
}

/// Gives a row's second line from its active parameters: OFF, → where it sends, ← what it takes, or ON.
///
/// Why: the row shows what the sender or receiver does now.
fn line(kind: &str, active: &Value, labels: &HashMap<String, String>) -> String {
    if active.is_null() {
        return String::new();
    }
    if active["master_enable"].as_bool() != Some(true) {
        return "OFF".into();
    }
    let tp = &active["transport_params"][0];
    // IS-07 over MQTT or WebSocket: the topic, or the URI to connect to.
    let event = || tp["broker_topic"].as_str().or(tp["connection_uri"].as_str()).filter(|s| !s.is_empty() && *s != "auto").map(str::to_string);
    if kind == "senders" {
        return addr(tp, "destination_ip", "destination_port").or_else(event).map(|d| format!("→ {d}")).unwrap_or_else(|| "ON".into());
    }
    if let Some(l) = active["sender_id"].as_str().and_then(|id| labels.get(id)) {
        return format!("← {l}");
    }
    addr(tp, "multicast_ip", "destination_port").or_else(|| addr(tp, "interface_ip", "destination_port")).or_else(event).map(|d| format!("← {d}")).unwrap_or_else(|| "ON".into())
}

/// GET /api/is05: the pages of senders and receivers with their IS-05 state, the opened one, and the APIs shown.
///
/// Why: the IS-05 face polls it. Each call also names the rows on screen as wants, so that the worker reads them.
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
    // The opened one, whole.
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
