# NMOS IS-05 · WBSps.ca

The Ward-Beck Audio Tap's AMWA **NMOS IS-05** (Device Connection Management) listing, as a module. It holds the face (`web/`, a tab of the XTM Discovery bay) and the Tap plugin (`rust/`, crate `wbs-is05`).

- Lists every sender and receiver the [NMOS IS-04](https://github.com/WardBeckSystems/NMOS-IS-04.WBSps.ca) rack found, read through `GET /api/is04` (the plugin API, not a crate dependency).
- For each whose device offers a Connection API (`urn:x-nmos:control:sr-ctrl/…`), shows what it does now from `single/<kind>/<id>/active`:
  - lit while `master_enable` is true;
  - a sender shows where it sends (`→ 239.69.x.x:5004`, or an IS-07 MQTT topic / WebSocket URI);
  - a receiver shows what it takes (`← the sender's name`, or the address);
  - otherwise OFF, or "no IS-05".
- The one opened also shows its **staged** parameters and a sender's **transport file** (SDP).
- Lazy: a GET names the rows on screen, and a worker reads only those (again after 3 s, while asked in the last 10 s).
- Read only: nothing is ever PATCHed.

## API (on the Tap, `localhost:8467`)

    GET /api/is05?senders=<page>&receivers=<page>&node=<id>&open=<senders|receivers>/<id>
        {senders: {total, page, pages, rows: [{id, label, conn, is05, on, line, active, error}]}, receivers: {…}, open, apis}

## Mounted

- Tap: `modules/NMOS-IS-05.WBSps.ca` (crate in the workspace, `wbs_is05::plug()` in `host/src/main.rs`).
- XTM: `NMOS-IS-05.WBSps.ca/` (`Is05View` in `src/views/discovery-view.ts`; its styles are NMOS IS-04's `web/is04.css`).

© 2016 Tony Kuzub. Ward-Beck Systems is a trademark. Licensed under the Apache License 2.0; maintainer: i@like.audio.
