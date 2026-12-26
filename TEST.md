# Test: NMOS IS-05

## Automated test

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

Run this command in the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca)):

```sh
node tools/module-test.mjs NMOS-IS-05.WBSps.ca
```

The command uses [test/module-test.json](test/module-test.json). It checks these items:

| Check | What it checks |
|---|---|
| `cargo test -p wbs-is05` | The crate builds; the unit tests of the second line of a row and the example in `rust/src/lib.rs` pass |
| The XTM, headless, on NMOS → DISCOVERY | The IS-05 tab has its modules, with N705 at the top right |
| `GET /api/is05` (only when the Tap answers) | The keys `senders`, `receivers`, `open`, `apis` |

## Test by hand

1. Open NMOS → NMOS IS-05. Make sure that the IS-05 APIS module shows the count of senders and receivers, and the
   Connection APIs of the rows shown.
2. Make sure that a sender of this Tap that sends glows, and that its second line shows `→ <address>:<port>`.
3. Make sure that a receiver that takes a flow glows, and that its second line shows `← <the sender's name>`.
4. Click a sender. Make sure that IS-05 CONNECTION shows ACTIVE, STAGED and TRANSPORT FILE (the SDP). Click it again and
   make sure that it closes.
5. Make sure that BACK / NEXT step through the pages when there are more than 8 rows.

Last test by hand: not recorded in this repo.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```
