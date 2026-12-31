// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! NMOS (Networked Media Open Specifications) IS-05: a rack of the Discovery bay. It lists each sender and receiver
//! with its Connection API (Application Programming Interface) state.
//!
//! Why: the user asked for it (user, 2026-12-09: "there should also be an NMOS-04 and 05 rack... each needs a
//! listing of all things found discovered").
//!
//! The rack lists each sender and receiver that the IS-04 rack found (GET /api/is04, through the plugin API) whose
//! device offers an IS-05 Connection API (`urn:x-nmos:control:sr-ctrl/…`). It shows what each one does now: its
//! active parameters (master_enable, where it sends or what it takes). For the opened one, it also shows the staged
//! parameters and a sender's SDP (Session Description Protocol) transport file.
//!
//! GET /api/is05?senders=<page>&receivers=<page>&node=<id>&open=<senders|receivers>/<id>
//!
//! Files:
//! - lib.rs (this file): the reply of GET /api/is05.
//! - reader.rs: the wants and the worker that reads the Connection APIs (lazy: only the rows on screen). It only
//!   reads; it never sends a PATCH.
//! - plugin.rs: the plugin that connects the crate to the Tap host.
//!
//! Example: the JSON (JavaScript Object Notation) of GET /api/is05 in Rust. The senders and receivers come from the `wbs-is04` plugin: the host
//! registers both plugins, and `start()` starts the reader of the Connection APIs.
//!
//! ```
//! // The same query as GET /api/is05?senders=0&receivers=0: the first page of each list.
//! let reply = wbs_is05::status("senders=0&receivers=0");
//! println!("{} senders, {} receivers", reply["senders"]["total"], reply["receivers"]["total"]);
//! for api in reply["apis"].as_array().unwrap() {
//!     println!("{} ({} lines)", api["href"], api["shown"]);
//! }
//! assert!(reply["open"].is_null()); // no `open=senders/<id>` in the query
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
fn percent_encode(value: &str) -> String {
    value.bytes().map(|byte| if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) { (byte as char).to_string() } else { format!("%{byte:02X}") }).collect()
}

/// Gives the page of `kind` from the IS-04 rack (GET /api/is04?kind=…, through the plugin API).
///
/// Why: IS-04 finds the senders and receivers and their Connection APIs. This crate does not depend on wbs-is04.
fn is04(kind: &str, query: &str) -> Value {
    let mut is04_query = format!("kind={kind}");
    for key in [kind, "node", "open", "rows"] {
        if let Some(value) = wbs_plugin::reply::query_value(query, key) {
            is04_query.push_str(&format!("&{key}={}", percent_encode(&value)));
        }
    }
    match wbs_plugin::route_get("/api/is04", &is04_query) {
        Some(Ok(wbs_plugin::Reply::Json(_, body))) => serde_json::from_slice(&body).unwrap_or(Value::Null),
        _ => Value::Null,
    }
}

/// Gives "address:port" (or the address) from a transport_params leg, or None for an empty or "auto" address.
///
/// Why: line() shows where a sender sends and what a receiver takes.
fn address(leg: &Value, ip: &str, port: &str) -> Option<String> {
    let ip_address = leg[ip].as_str().filter(|text| !text.is_empty() && *text != "auto")?;
    Some(match leg[port].as_u64() {
        Some(port_number) => format!("{ip_address}:{port_number}"),
        None => ip_address.to_string(),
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
    let leg = &active["transport_params"][0];
    // IS-07 over MQTT (Message Queuing Telemetry Transport) or WebSocket: the topic, or the URI (Uniform Resource
    // Identifier) to connect to.
    let event = || leg["broker_topic"].as_str().or(leg["connection_uri"].as_str()).filter(|text| !text.is_empty() && *text != "auto").map(str::to_string);
    if kind == "senders" {
        return address(leg, "destination_ip", "destination_port").or_else(event).map(|destination| format!("→ {destination}")).unwrap_or_else(|| "ON".into());
    }
    if let Some(label) = active["sender_id"].as_str().and_then(|id| labels.get(id)) {
        return format!("← {label}");
    }
    address(leg, "multicast_ip", "destination_port").or_else(|| address(leg, "interface_ip", "destination_port")).or_else(event).map(|source| format!("← {source}")).unwrap_or_else(|| "ON".into())
}

/// GET /api/is05: the pages of senders and receivers with their IS-05 state, the opened one, and the APIs shown.
///
/// Why: the IS-05 face polls it. Each call also names the rows on screen as wants, so that the worker reads them.
pub fn status(query: &str) -> Value {
    let open = wbs_plugin::reply::query_value(query, "open").filter(|opened| opened.contains('/'));
    let mut kinds = Map::new();
    let mut apis: HashMap<String, usize> = HashMap::new();
    let mut labels: HashMap<String, String> = HashMap::new();
    let mut pages: Vec<(&str, Value)> = Vec::new();
    for kind in ["senders", "receivers"] {
        let mut is04_reply = is04(kind, query);
        let rows = is04_reply["kinds"][kind]["rows"].as_array().cloned().unwrap_or_default();
        for row in &rows {
            if kind == "senders" {
                labels.insert(row["id"].as_str().unwrap_or("").into(), row["label"].as_str().unwrap_or("").into());
            }
            if let Some(connection_api) = row["conn"].as_str().filter(|connection_api| !connection_api.is_empty()) {
                *apis.entry(connection_api.to_string()).or_default() += 1;
            }
        }
        let page = is04_reply["kinds"][kind].take();
        pages.push((kind, page));
        if open.as_deref().is_some_and(|opened| opened.starts_with(&format!("{kind}/"))) && !is04_reply["open"].is_null() {
            kinds.insert(format!("open_{kind}"), is04_reply["open"].take());
        }
    }
    let now = Instant::now();
    let mut shared = state();
    for (kind, mut page) in pages {
        if let Some(rows) = page["rows"].as_array_mut() {
            for row in rows.iter_mut() {
                let key = format!("{kind}/{}", row["id"].as_str().unwrap_or(""));
                let connection_api = row["conn"].as_str().unwrap_or("").to_string();
                if connection_api.is_empty() {
                    row["is05"] = json!(false);
                    continue;
                }
                let whole = open.as_deref() == Some(key.as_str());
                let want = shared.wants.entry(key.clone()).or_insert((connection_api, now, whole));
                want.1 = now;
                want.2 |= whole;
                row["is05"] = json!(true);
                if let Some(got) = shared.got.get(&key) {
                    row["active"] = got.active.clone();
                    row["line"] = json!(line(kind, &got.active, &labels));
                    row["on"] = json!(got.active["master_enable"].as_bool() == Some(true));
                    row["error"] = json!(got.error);
                }
            }
        }
        kinds.insert(kind.into(), page);
    }
    // The opened one, whole.
    let opened = open.as_deref().and_then(|opened_key| {
        let kind = opened_key.split('/').next()?;
        let mut opened_row = kinds.remove(&format!("open_{kind}"))?;
        let key = opened_key.to_string();
        if let Some(connection_api) = opened_row["conn"].as_str().filter(|connection_api| !connection_api.is_empty()) {
            let want = shared.wants.entry(key.clone()).or_insert((connection_api.to_string(), now, true));
            want.1 = now;
            want.2 = true;
        }
        if let Some(got) = shared.got.get(&key) {
            opened_row["active"] = got.active.clone();
            opened_row["staged"] = got.staged.clone();
            opened_row["sdp"] = json!(got.sdp);
            opened_row["error"] = json!(got.error);
        }
        Some(opened_row)
    });
    let mut apis: Vec<Value> = apis.into_iter().map(|(href, shown)| json!({ "href": href, "shown": shown })).collect();
    apis.sort_by_key(|api| api["href"].as_str().unwrap_or("").to_string());
    json!({ "senders": kinds.remove("senders"), "receivers": kinds.remove("receivers"), "open": opened, "apis": apis })
}

#[cfg(test)]
mod tests {
    use super::line;
    use serde_json::{json, Value};
    use std::collections::HashMap;

    /// A sender's second line says where it sends: an address and port, or the topic of an event sender.
    #[test]
    fn line_of_a_sender() {
        let labels = HashMap::new();
        let shown = |active: Value| line("senders", &active, &labels);
        assert_eq!(shown(Value::Null), "");
        assert_eq!(shown(json!({ "master_enable": false })), "OFF");
        assert_eq!(shown(json!({ "master_enable": true, "transport_params": [{ "destination_ip": "auto" }] })), "ON");
        assert_eq!(shown(json!({ "master_enable": true, "transport_params": [{ "destination_ip": "multicast-group", "destination_port": 5004 }] })), "→ multicast-group:5004");
        assert_eq!(shown(json!({ "master_enable": true, "transport_params": [{ "broker_topic": "x-nmos/events" }] })), "→ x-nmos/events");
    }

    /// A receiver's second line names the sender it takes; without a known sender it gives the address.
    #[test]
    fn line_of_a_receiver() {
        let labels = HashMap::from([("sender-one".to_string(), "Studio microphone".to_string())]);
        let shown = |active: Value| line("receivers", &active, &labels);
        assert_eq!(shown(json!({ "master_enable": true, "sender_id": "sender-one" })), "← Studio microphone");
        assert_eq!(
            shown(json!({ "master_enable": true, "sender_id": "unknown", "transport_params": [{ "multicast_ip": null, "interface_ip": "interface-address", "destination_port": 5004 }] })),
            "← interface-address:5004"
        );
        assert_eq!(shown(json!({ "master_enable": true })), "ON");
    }
}
