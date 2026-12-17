# N705 NMOS IS-05 · WBSps.ca

This module lists each sender and receiver that the Ward-Beck Audio Tap finds, with the state of its AMWA **NMOS
IS-05** (Device Connection Management) Connection API.

- The XTM shows it as a tab of the **Discovery** bay (MOIP → DISCOVERY → IS-05).
- The Ward-Beck Audio Tap runs it (`/api/is05`, crate `wbs-is05`).
- The user asked for it (user, 2026-12-09: "there should also be an NMOS-04 and 05 rack... each needs a listing of
  all things found discovered").

## What it shows

- Each sender and receiver that the [NMOS IS-04](https://github.com/WardBeckSystems/NMOS-IS-04.WBSps.ca) bucket found.
  The Tap reads them through `GET /api/is04` (the plugin API, not a crate dependency).
- For each one whose device offers a Connection API (`urn:x-nmos:control:sr-ctrl/…`), what it does now, from
  `single/<kind>/<id>/active`:
  - It glows while `master_enable` is true.
  - A sender shows where it sends (`→ 239.69.x.x:5004`, or an IS-07 MQTT topic or WebSocket URI).
  - A receiver shows what it takes (`← the sender's name`, or the address).
  - Else it shows OFF, or "no IS-05".
- The opened one also shows its **staged** parameters and a sender's **transport file** (SDP).
- Lazy: each GET names the rows on screen. A worker reads only those rows (each again after 3 s, while a GET asked for
  it in the last 10 s).
- It only reads: it never sends a PATCH.

## Controls

| Module | Control | What it does |
|---|---|---|
| IS-05 APIS | – | The count of senders and receivers, and the Connection APIs of the rows shown |
| IS-05 SENDERS, IS-05 RECEIVERS | Row | Opens the sender or receiver in IS-05 CONNECTION. A second click closes it |
| IS-05 SENDERS, IS-05 RECEIVERS | BACK / NEXT | Steps through the pages of 8 rows |
| IS-05 CONNECTION | – | The ACTIVE and STAGED parameters, and a sender's TRANSPORT FILE |

Each module has the model number **N705**. The foot of a module tells what it is.

## How to use

Open **MOIP → DISCOVERY → IS-05**, with the Tap running. Pick a sender or a receiver: IS-05 CONNECTION shows what it does
now and what is staged. The steps of each module are in [module.json](module.json).

## Reuse it

- **As a crate:** `wbs-is05`. `plug()` gives a Tap host the route below. `status(query)` gives the same JSON in Rust. It
  takes its senders and receivers from `GET /api/is04`, so the host needs the `wbs-is04` plugin too. An example that the
  tests run is in [rust/src/lib.rs](rust/src/lib.rs).
- **As a client:** any program can read `GET /api/is05` on the Tap. The Tap reads the devices only while something asks.

## API (on the Tap, `localhost:8467`)

    GET /api/is05?senders=<page>&receivers=<page>&node=<id>&open=<senders|receivers>/<id>
        {senders: {total, page, pages, rows: [{id, label, conn, is05, on, line, active, error}]}, receivers: {…}, open, apis}

## Files

| File | Job |
|---|---|
| `rust/src/lib.rs` | The crate root: the reply of `GET /api/is05` |
| `rust/src/reader.rs` | The wants (the rows on screen) and the worker that reads their Connection APIs |
| `rust/src/plugin.rs` | The plugin for the Tap host: the route and the start |
| `rust/build.rs` | Writes the plugin's endpoint catalogue |
| `web/index.ts` | The face: the IS-05 view (`Is05View`) |
| `module.json` | The cards of the modules: what each one is, its core code and its steps |
| `test/module-test.json` | The checks for `tools/module-test.mjs` (see [TEST.md](TEST.md)) |

The face imports the NMOS list module parts through the XTM shell (`src/modules/nmos.ts`), not from
NMOS-IS-04.WBSps.ca. Its styles are NMOS IS-04's `web/is04.css`.

## Mounted

- Tap: `modules/NMOS-IS-05.WBSps.ca` (a crate in the workspace, `wbs_is05::plug()` in `host/src/main.rs`).
- XTM: `NMOS-IS-05.WBSps.ca/` (`Is05View` in `src/views/discovery-view.ts`).

## Licence

Licensed under the Apache License 2.0 (see LICENSE and NOTICE). © 2016 Tony Kuzub, contributor and maintainer
(i@like.audio). Ward-Beck Systems is a trademark.
