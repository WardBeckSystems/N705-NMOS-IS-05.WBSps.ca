/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of NMOS (Networked Media Open Specifications) IS-05: a tab of the Discovery bay. It shows each sender and
 * receiver with its Connection API (Application Programming Interface) state.
 *
 * Why: the user asked for it (user, 2026-12-09: "there should also be an NMOS-04 and 05 rack... each needs a listing
 * of all things found discovered"). The Tap reads the state (GET /api/is05, rust/ in this repository): each sender and
 * receiver that the IS-04 rack found, through its device's Connection API.
 *
 * The modules:
 * - APIS: the count, and the Connection APIs of the rows shown.
 * - SENDERS: each sender. It glows while it sends (master_enable). The second line shows where it sends
 *   (→ 239.69.x.x:5004), OFF, or no IS-05.
 * - RECEIVERS: each receiver. It glows while it takes a flow. The second line shows from where (← the sender's name, or
 *   the address), or OFF.
 * - CONNECTION: the opened one: its active and staged parameters, and a sender's SDP (Session Description Protocol)
 *   transport file.
 *
 * The face only reads: it never sends a PATCH. The node picked on the IS-04 tab does not apply here (all nodes show).
 *
 * Used by: the XTM (Ward-Beck XTM console) src/views/discovery-view.ts (Is05View).
 */

import { ShownTimer } from '../../src/modules/visible-loop';
import { registerApiHover, type ApiTarget } from '../../src/app/api-hover';
import { noteNmosNames, rowTaken, wantedRow } from '../../src/app/find-names';
import { nmosModule, nmosRow, nmosFields } from '../../src/modules/nmos';
import { escapeMarkup } from '../../src/core/escape-markup';
import { tapBase } from '../../src/core/tap-base';

/** The Tap's address. Why: the face reads /api/is05 on the local Tap. */
const DAEMON = tapBase();
/** The time between two polls of /api/is05, in milliseconds. Why: the poll runs only while a module of the view shows. */
const POLL_MILLISECONDS = 3000;
/** The model number at the top right of each module (user, 2026-12-17). Why: one number; the foot names each module. */
const MODEL = 'N705';

/**
 * Gives the fields of the transport_params legs, without empty and "auto" values. With two legs, each name starts with
 * the leg's number.
 *
 * Why: CONNECTION shows only the addresses that are set.
 */
const legs = (transportParameters: any[]): Record<string, unknown> => Object.fromEntries((transportParameters ?? []).flatMap((leg, legIndex) =>
  Object.entries(leg ?? {}).filter(([, value]) => value !== null && value !== '' && value !== 'auto').map(([field, value]) => [`${transportParameters.length > 1 ? `${legIndex + 1} · ` : ''}${field}`, value])));

/**
 * The IS-05 view: the IS-05 module, the SENDERS and RECEIVERS modules, and the CONNECTION module.
 *
 * Why: the Discovery bay shows this view in its IS-05 tab. The view polls the Tap only while one of its modules
 * shows ("lazy off screen").
 */
export class Is05View {
  private reply: any = null;
  private online: boolean | null = null;
  private page: Record<string, number> = { senders: 0, receivers: 0 };
  private open = '';
  private key = '';

  /** Keeps the host element. Why: build() draws the view into it. */
  constructor(private host: HTMLElement) {}

  /** Draws the view, connects the clicks and starts the poll. Why: discovery-view.ts calls it once. */
  build(): this {
    this.host.innerHTML = `
      <section class="dv-m498 nmos-tools" data-rack-break="page" data-rack-group="NMOS IS-05" aria-label="NMOS IS-05">
        <div class="dv-m498-top"><span>WBS</span><i class="dv-screw"></i><span>${MODEL}</span></div><div class="wbs-mod-does">IS-05 APIS</div>
        <div class="nmos-mode" data-is05-mode></div>
        <div class="dv-m498-body" data-is05-apis></div>
        <i class="dv-screw dv-screw-bottom"></i>
      </section>
      <div class="dv-rack nmos-rack" data-is05-list="senders"></div>
      <div class="dv-rack nmos-rack" data-is05-list="receivers"></div>
      <section class="dv-m498 nmos-detail" data-rack-units="2" style="--rack-units:2" aria-label="The connection opened">
        <div class="dv-m498-top"><span>WBS</span><i class="dv-screw"></i><span>${MODEL}</span></div><div class="wbs-mod-does">IS-05 CONNECTION</div>
        <div class="nmos-props" data-is05-props></div>
        <i class="dv-screw dv-screw-bottom"></i>
      </section>`;
    this.host.addEventListener('click', (clickEvent) => this.click(clickEvent));
    registerApiHover((element) => this.apiOf(element));
    const timer = new ShownTimer(POLL_MILLISECONDS, () => this.poll());
    this.host.querySelectorAll('.nmos-tools, .nmos-detail').forEach((module) => timer.watch(module));
    // FIND picked a sender or receiver (XTM#324): it opens at once when this view is drawn already.
    window.addEventListener('xtm-find-row', () => { if (wantedRow('is05')) this.poll(); });
    return this;
  }

  /** Reads GET /api/is05 (pages and the opened row) and draws the view again. Why: the face shows the Tap's state. */
  private poll(): void {
    const wanted = wantedRow('is05');
    if (wanted) { rowTaken('is05'); this.open = wanted; this.key = ''; }
    const parameters = new URLSearchParams({ senders: String(this.page.senders), receivers: String(this.page.receivers) });
    if (this.open) parameters.set('open', this.open);
    fetch(`${DAEMON}/api/is05?${parameters}`, { cache: 'no-store' })
      .then((response) => (response.ok ? response.json() : Promise.reject(response.status)))
      .then((reply) => { this.online = true; this.reply = reply; noteNmosNames(reply); this.render(); })
      .catch(() => { this.online = false; this.reply = null; noteNmosNames(null); this.render(); });
  }

  /** Handles BACK / NEXT and a click on a row (open, or close when open). Why: one listener serves each new draw. */
  private click(clickEvent: Event): void {
    const target = clickEvent.target as HTMLElement;
    const pageButton = target.closest<HTMLElement>('[data-nmos-page]');
    if (pageButton) { const kind = pageButton.dataset.nmosPage!; this.page[kind] = Math.max(0, (this.page[kind] ?? 0) + +pageButton.dataset.step!); this.key = ''; this.poll(); return; }
    const row = target.closest<HTMLElement>('[data-is05-open]')?.dataset.is05Open;
    if (row) { this.open = this.open === row ? '' : row; this.key = ''; this.poll(); }
  }

  /**
   * Draws the count, the APIs, the lists and the CONNECTION module from the last poll.
   *
   * Why: the face shows the Tap's state. When nothing changed since the last draw, the function draws nothing.
   */
  private render(): void {
    const mode = this.host.querySelector<HTMLElement>('[data-is05-mode]')!;
    if (this.online === false) {
      mode.textContent = 'NO TAP';
      this.host.querySelectorAll<HTMLElement>('[data-is05-list]').forEach((list) => { list.innerHTML = ''; });
      return;
    }
    const reply = this.reply;
    if (!reply) return;
    const key = JSON.stringify([reply, this.open]);
    if (key === this.key) return;
    this.key = key;
    const totalOf = (kind: string) => reply[kind]?.total ?? 0;
    mode.textContent = `${totalOf('senders')} SENDERS · ${totalOf('receivers')} RECEIVERS`;
    this.host.querySelector('[data-is05-apis]')!.innerHTML = (reply.apis ?? []).map((api: any) =>
      `<div class="nmos-api" title="${escapeMarkup(api.href)}">${escapeMarkup(String(api.href).replace(/^https?:\/\//, '').replace(/\/x-nmos\/connection\/.*$/, ''))}</div>`).join('') || '<div class="dv-empty">No Connection API among these</div>';

    for (const kind of ['senders', 'receivers']) {
      const list = reply[kind] ?? { rows: [], total: 0, page: 0, pages: 1 };
      this.page[kind] = list.page ?? 0;
      const rows = (list.rows ?? []).map((row: any) => {
        const sub = !row.is05 ? 'no IS-05' : row.error ? 'no answer' : row.line || '…';
        return nmosRow(`data-is05-open="${kind}/${escapeMarkup(row.id)}"`, row.label, sub, row.on === true, this.open === `${kind}/${row.id}`, `${row.id}${row.conn ? `\n${row.conn}` : ''}${row.error ? `\n${row.error}` : ''}`);
      });
      this.host.querySelector(`[data-is05-list="${kind}"]`)!.innerHTML = nmosModule(MODEL, `IS-05 ${kind.toUpperCase()}`, rows, 'None found', { kind, page: list.page ?? 0, pages: list.pages ?? 1, total: list.total ?? 0 });
    }

    const fields = this.host.querySelector<HTMLElement>('[data-is05-props]')!;
    const opened = reply.open;
    if (!opened) {
      fields.innerHTML = '<div class="nmos-hint">Click a sender or receiver: what it does now, what is staged, its SDP</div>';
      return;
    }
    const section = (name: string, parameters: any) => parameters && typeof parameters === 'object'
      ? `<div class="nmos-sec">${name}</div>${nmosFields({ master_enable: parameters.master_enable, ...(parameters.sender_id !== undefined ? { sender_id: parameters.sender_id } : {}), ...(parameters.receiver_id !== undefined ? { receiver_id: parameters.receiver_id } : {}), ...legs(parameters.transport_params), ...(parameters.activation?.mode ? { activation: parameters.activation.mode } : {}) })}` : '';
    fields.innerHTML = `<div class="nmos-head">${escapeMarkup(opened.label)}</div>`
      + (opened.conn ? '' : '<div class="nmos-hint">Its device offers no IS-05 Connection API</div>')
      + (opened.error ? `<div class="dv-err">${escapeMarkup(opened.error)}</div>` : '')
      + section('ACTIVE', opened.active) + section('STAGED', opened.staged)
      + (opened.sdp ? `<div class="nmos-sec">TRANSPORT FILE</div><div class="nmos-sdp">${escapeMarkup(opened.sdp)}</div>` : '');
  }

  /** Gives the Tap API of a row, for the API hover card. Why: the card shows which GET each row uses. */
  private apiOf(element: Element): ApiTarget | null {
    if (!this.host.contains(element)) return null;
    const control = element as HTMLElement, data = control.dataset;
    if (!data.is05Open) return null;
    return { module: 'N705 NMOS IS-05', does: "Every NMOS sender and receiver found, with its IS-05 Connection API's active and staged parameters",
      control: control.querySelector('.dv-name')?.textContent ?? '', value: data.is05Open, method: 'GET', path: `/api/is05?open=${data.is05Open}`,
 read: '/api/is05 → open' };
  }
}
