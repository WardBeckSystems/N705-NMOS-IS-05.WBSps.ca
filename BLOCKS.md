# Block diagrams: NMOS-IS-05.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## N705 NMOS IS-05 APIs, Lists and Connection

Read from: [rust/src/plugin.rs](rust/src/plugin.rs), [rust/src/lib.rs](rust/src/lib.rs), [rust/src/reader.rs](rust/src/reader.rs)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| GET /api/is05 | input | Pages of senders and receivers, picked node and the opened one | – |
| IS-04 ROWS | processor | Asks GET /api/is04 for senders and receivers and their IS-05 control address (sr-ctrl) | – |
| WANTED ROWS | store | Only rows on screen; dropped 10 s after the last ask | – |
| CONNECTION READER | processor | Wakes each 250 ms, reads a row again after 3 s: active, and for the opened one staged and SDP; 2 s connect, 4 s reply; never PATCHes | – |
| LAST READINGS | store | Active, staged, transport file and error of each wanted row | – |
| ROW TEXT | processor | OFF, destination, source or ON from the first transport leg | – |
| REPLY JSON | output | Senders, receivers, the opened connection and the APIs shown | – |
