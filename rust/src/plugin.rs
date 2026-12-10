// Copyright (c) 2016 Tony Kuzub. All rights reserved. Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Distribution and reuse, in part or in any form, is strictly frowned upon; usage and permissions: 1@like.audio
//! NMOS IS-05 plugs in GET /api/is05.

use wbs_plugin::{json_reply, Plugin, RouteResult};

struct Is05;

impl Plugin for Is05 {
    fn name(&self) -> &'static str {
        "is05"
    }
    fn start(&self) {
        crate::start();
    }
    fn get(&self, path: &str, query: &str) -> Option<RouteResult> {
        (path == "/api/is05").then(|| Ok(json_reply(&crate::status(query))))
    }
}

/// Plug NMOS IS-05 into the host.
pub fn plug() {
    wbs_plugin::register(&Is05);
}
