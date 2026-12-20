// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin of NMOS (Networked Media Open Specifications) IS-05: GET /api/is05.
//!
//! Why it is a separate file: the Tap host knows a module only through its Plugin. lib.rs re-exports plug(), and the
//! host calls it.

use wbs_plugin::{json_reply, Plugin, RouteResult};

/// The IS-05 plugin. Why: the Tap host calls its route and its start.
struct Is05;

impl Plugin for Is05 {
    wbs_plugin::endpoints!();
    /// Gives the plugin's name. Why: the host lists the plugin by it.
    fn name(&self) -> &'static str {
        "is05"
    }
    /// Starts the worker. Why: the host starts each plugin one time.
    fn start(&self) {
        crate::start();
    }
    /// Answers GET /api/is05. Why: the IS-05 face polls it.
    fn get(&self, path: &str, query: &str) -> Option<RouteResult> {
        (path == "/api/is05").then(|| Ok(json_reply(&crate::status(query))))
    }
}

/// Registers the IS-05 plugin with the host. Why: the host calls it when it starts, to add the route.
pub fn plug() {
    wbs_plugin::register(&Is05);
}
