# N705 NMOS IS-05 · WBSps.ca

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### N705 NMOS IS-05 APIs, Lists and Connection

```mermaid
flowchart LR
    N705__request(["GET /api/is05"])
    N705__rows["IS-04 ROWS"]
    N705__wants[("WANTED ROWS")]
    N705__reader["CONNECTION READER"]
    N705__got[("LAST READINGS")]
    N705__line["ROW TEXT"]
    N705__reply(["REPLY JSON"])
    N705__request --> N705__rows
    N705__rows --> N705__line
    N705__got --> N705__line
    N705__line --> N705__reply
    N705__reader --> N705__got
    N705__rows -.-> N705__wants
    N705__wants -.-> N705__reader
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **N705 NMOS IS-05 APIs** | THE CONNECTION APIS OF THE LINES SHOWN | [#discovery-3](https://xtm.wbsps.ca/#discovery-3) | new module | [wbs-is05](https://github.com/WardBeckSystems/N705-NMOS-IS-05.WBSps.ca/tree/main/rust/src) |
| **N705 NMOS IS-05 Lists** | WHAT EACH ONE SENDS OR TAKES NOW | [#discovery-3](https://xtm.wbsps.ca/#discovery-3) | new module | [wbs-is05](https://github.com/WardBeckSystems/N705-NMOS-IS-05.WBSps.ca/tree/main/rust/src) |
| **N705 NMOS IS-05 Connection** | THE STATE OF ONE CONNECTION | [#discovery-3](https://xtm.wbsps.ca/#discovery-3) | new module | [wbs-is05](https://github.com/WardBeckSystems/N705-NMOS-IS-05.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

This module lists each sender and receiver that the Ward-Beck Audio Tap finds, with the state of its AMWA **NMOS
IS-05** (Device Connection Management) Connection API.

- The XTM shows it as a tab of the **Discovery** bay (NMOS → NMOS IS-05).
- The Ward-Beck Audio Tap runs it (`/api/is05`, crate `wbs-is05`).
- The user asked for it (user, 2026-12-09: "there should also be an NMOS-04 and 05 rack... each needs a listing of
  all things found discovered").

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the N705 NMOS IS-05 APIs" height="420">
<img src="docs/front-n705-is-05-senders.png" alt="The front of the N705 NMOS IS-05 Lists" height="420">
<img src="docs/front-n705-nmos-is-05-connection.png" alt="The front of the N705 NMOS IS-05 Connection" height="420">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: DISCOVERY in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number N705 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#discovery-3](https://xtm.wbsps.ca/#discovery-3).

**N705 NMOS IS-05 APIs**

1. WATCH the count of SENDERS and RECEIVERS.
2. PUSH NEXT on IS-05 SENDERS.
3. WATCH the addresses of the devices on screen.

**N705 NMOS IS-05 Lists**

1. PUSH NEXT to see more lines.
2. WATCH the key. Lit means it is on.
3. PICK a line.
4. WATCH its state show in IS-05 CONNECTION.

**N705 NMOS IS-05 Connection**

1. PICK a line in IS-05 SENDERS.
2. WATCH ACTIVE. It does this now.
3. WATCH STAGED. This is what comes next.
4. WATCH TRANSPORT FILE. This is its SDP.
<!-- /made:use -->

Open **NMOS → NMOS IS-05**, with the Tap running. Pick a sender or a receiver: IS-05 CONNECTION shows what it does
now and what is staged. The steps of each module are in [module.json](module.json).

## Controls

| Module | Control | What it does |
|---|---|---|
| IS-05 APIS | – | The count of senders and receivers, and the Connection APIs of the rows shown |
| IS-05 SENDERS, IS-05 RECEIVERS | Row | Opens the sender or receiver in IS-05 CONNECTION. A second click closes it |
| IS-05 SENDERS, IS-05 RECEIVERS | BACK / NEXT | Steps through the pages of 8 rows |
| IS-05 CONNECTION | – | The ACTIVE and STAGED parameters, and a sender's TRANSPORT FILE |

Each module has the model number **N705**. The foot of a module tells what it is.

## Ins and outs

<!-- made:io -->
In: data only, no audio; out: nothing.

It runs in the page of the XTM: no engine in the Audio Tap, so no MXL flow of its own.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. The answers below are from a Tap with no settings, cut where "…" stands. Send a body with `curl -s localhost:8467/<route> -d '<body>'`.

**`GET /api/is05`**

```json
{
  "senders": { "total": 0, "page": 0, "pages": 1, "rows": [] },
  "receivers": { "total": 0, "page": 0, "pages": 1, "rows": [] },
  "open": null,
  "apis": []
}
```
<!-- /made:api -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-is05`](https://github.com/WardBeckSystems/N705-NMOS-IS-05.WBSps.ca/tree/main/rust/src)

| Public item | What it does |
|---|---|
| `fn plug()` (`plugin`) | Registers the IS-05 plugin with the host. |
| `fn start()` | Starts the worker thread. |
| `fn status(query: &str) -> Value` | GET /api/is05: the pages of senders and receivers with their IS-05 state, the opened one, and the APIs shown. |

### Face

| Export | File | What it is |
|---|---|---|
| `class Is05View` | [web/index.ts](web/index.ts) | The IS-05 view: the IS-05 module, the SENDERS and RECEIVERS modules, and the CONNECTION module. |

`data-*` handles (the code looks for them): `data-is05-apis`, `data-is05-list`, `data-is05-mode`, `data-is05-open`, `data-is05-props`, `data-nmos-page`, `data-step`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-rack-break`, `data-rack-group`, `data-rack-units`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
The crate `wbs-is05` is a member of the workspace of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), where this repo is `modules/NMOS-IS-05.WBSps.ca`. It builds there, not alone. Another crate of the workspace uses it with:

```toml
[dependencies]
wbs-is05 = { path = "../../NMOS-IS-05.WBSps.ca/rust" }
```

The example [rust/src/lib.rs](rust/src/lib.rs):

```rust
// The same query as GET /api/is05?senders=0&receivers=0: the first page of each list.
let reply = wbs_is05::status("senders=0&receivers=0");
println!("{} senders, {} receivers", reply["senders"]["total"], reply["receivers"]["total"]);
for api in reply["apis"].as_array().unwrap() {
    println!("{} ({} lines)", api["href"], api["shown"]);
}
assert!(reply["open"].is_null()); // no `open=senders/<id>` in the query
```

Build and test:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
cargo test -p wbs-is05

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a Tap plugin**: `wbs-is05` plugs into the Audio Tap. Put it in the dependencies of `host/`; the host finds its `plug()`. Leave it out, and the Tap runs without it.
- **As a face**: the XTM mounts this repo as `NMOS-IS-05.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/discovery-view.ts`):

  ```ts
  import { Is05View } from '../../NMOS-IS-05.WBSps.ca/web';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- **As a crate:** `wbs-is05`. `plug()` gives a Tap host the route below. `status(query)` gives the same JSON in Rust. It
  takes its senders and receivers from `GET /api/is04`, so the host needs the `wbs-is04` plugin too. An example that the
  tests run is in [rust/src/lib.rs](rust/src/lib.rs).
- **As a client:** any program can read `GET /api/is05` on the Tap. The Tap reads the devices only while something asks.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs NMOS-IS-05.WBSps.ca
```
<!-- /made:test -->

## What it shows

- Each sender and receiver that the [NMOS IS-04](https://github.com/WardBeckSystems/N9012-NMOS-IS-04.WBSps.ca) bucket found.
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

## API (on the Tap, `localhost:8467`)

    GET /api/is05?senders=<page>&receivers=<page>&node=<id>&open=<senders|receivers>/<id>
        {senders: {total, page, pages, rows: [{id, label, conn, is05, on, line, active, error}]}, receivers: {…},
         open: null | {label, conn, active, staged, sdp, error, …}, apis: [{href, shown}]}

| Query | Meaning |
|---|---|
| `senders`, `receivers` | The page of each list, from 0 |
| `node` | Only the senders and receivers of this NMOS node |
| `open` | `senders/<id>` or `receivers/<id>`: also gives `staged` and, for a sender, the SDP (Session Description Protocol) |
| `rows` | The rows on a page (default 8, max. 200) |

The module has no `POST` route. The first answer can have no `active` value: the Tap reads it after the request.

```sh
curl -s 'localhost:8467/api/is05?senders=0&receivers=0'
```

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

## MIDI 2.0

The profile is a draft: [midi/README.md](midi/README.md) and [midi/profile.json](midi/profile.json). MIDI means Musical
Instrument Digital Interface. The module has no parameter, so the profile lists no device.

## Install

This module is part of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap). You do not
install it alone.

1. Install the Tap. On Linux:

   ```sh
   curl -LO https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap/releases/latest/download/ward-beck-audio-tap-linux.tar.gz
   tar xzf ward-beck-audio-tap-linux.tar.gz
   cd ward-beck-audio-tap-linux
   bash install.sh
   ```

2. Or build the Tap from source:

   ```sh
   git clone --recursive https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
   linux/run.sh       # build and run
   linux/install.sh   # install your build as a user service
   ```

3. Make sure that the Tap answers: `curl -s localhost:8467/api/is05`.
4. Open <https://xtm.wbsps.ca>. The face is part of the XTM.

The Linux build is the proven build. The Windows and macOS builds are developer previews.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```

## Licence

Licensed under the Apache License 2.0 (see LICENSE and NOTICE). © 2016 Tony Kuzub, contributor and maintainer
(i@like.audio). Ward-Beck Systems is a trademark.
