/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (1@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * NMOS IS-05, a tab of the Discovery bay (user, 2026-12-09: "there should also be an NMOS-04 and 05 rack... each needs
 * a listing of all things found discovered"). The TAP reads (GET /api/is05, this repo's rust/): every sender and
 * receiver the IS-04 rack found, through its device's Connection API.
 *
 *   IS-05       the Connection APIs among the rows shown
 *   SENDERS     each sender, lit while it sends (master_enable): where to (→ 239.69.x.x:5004), OFF, or no IS-05
 *   RECEIVERS   each receiver, lit while it takes something: from whom (← the sender's name, or the address), OFF
 *   CONNECTION  the one opened: its active and staged parameters, a sender's transport file (SDP)
 *
 * Read only: nothing is PATCHed. The node picked on the IS-04 tab is not carried here (all of them show).
 */

import { ShownTimer } from '../../src/modules/visible-loop';
import { registerApiHover, type ApiTarget } from '../../src/app/api-hover';
import { esc, nmosModule, nmosRow, nmosFields, setFoot } from '../../NMOS-IS-04.WBSps.ca/web';

const DAEMON = 'http://localhost:8467';
const POLL_MS = 3000;

/** A transport_params leg's addresses, short. */
const legs = (tp: any[]): Record<string, unknown> => Object.fromEntries((tp ?? []).flatMap((leg, i) =>
  Object.entries(leg ?? {}).filter(([, v]) => v !== null && v !== '' && v !== 'auto').map(([k, v]) => [`${tp.length > 1 ? `${i + 1} · ` : ''}${k}`, v])));

export class Is05View {
  private d: any = null;
  private online: boolean | null = null;
  private page: Record<string, number> = { senders: 0, receivers: 0 };
  private open = '';
  private key = '';

  constructor(private el: HTMLElement) {}

  build(): this {
    this.el.innerHTML = `
      <section class="dv-m498 nmos-tools" data-rack-break="page" data-rack-group="NMOS IS-05" aria-label="NMOS IS-05">
        <div class="dv-m498-top"><span>WBS</span><i class="dv-screw"></i><span>IS-05</span></div><div class="wbs-mod-does">CONNECTION</div>
        <div class="nmos-mode" data-is05-mode></div>
        <div class="dv-m498-body" data-is05-apis></div>
        <i class="dv-screw dv-screw-bottom"></i>
      </section>
      <div class="dv-rack nmos-rack" data-is05-list="senders"></div>
      <div class="dv-rack nmos-rack" data-is05-list="receivers"></div>
      <section class="dv-m498 nmos-detail" data-rack-units="2" style="--rack-units:2" aria-label="The connection opened">
        <div class="dv-m498-top"><span>WBS</span><i class="dv-screw"></i><span>IS-05</span></div><div class="wbs-mod-does" data-is05-title>CONNECTION</div>
        <div class="nmos-props" data-is05-props></div>
        <i class="dv-screw dv-screw-bottom"></i>
      </section>`;
    this.el.addEventListener('click', (e) => this.click(e));
    registerApiHover((el) => this.apiOf(el));
    this.poll();
    const timer = new ShownTimer(POLL_MS, () => this.poll());
    this.el.querySelectorAll('.nmos-tools, .nmos-detail').forEach((m) => timer.watch(m));
    return this;
  }

  private poll(): void {
    const q = new URLSearchParams({ senders: String(this.page.senders), receivers: String(this.page.receivers) });
    if (this.open) q.set('open', this.open);
    fetch(`${DAEMON}/api/is05?${q}`, { cache: 'no-store' })
      .then((r) => (r.ok ? r.json() : Promise.reject(r.status)))
      .then((d) => { this.online = true; this.d = d; this.render(); })
      .catch(() => { this.online = false; this.d = null; this.render(); });
  }

  private click(e: Event): void {
    const t = e.target as HTMLElement;
    const pg = t.closest<HTMLElement>('[data-nmos-page]');
    if (pg) { const k = pg.dataset.nmosPage!; this.page[k] = Math.max(0, (this.page[k] ?? 0) + +pg.dataset.step!); this.key = ''; this.poll(); return; }
    const row = t.closest<HTMLElement>('[data-is05-open]')?.dataset.is05Open;
    if (row) { this.open = this.open === row ? '' : row; this.key = ''; this.poll(); }
  }

  private render(): void {
    const mode = this.el.querySelector<HTMLElement>('[data-is05-mode]')!;
    if (this.online === false) {
      mode.textContent = 'NO TAP';
      this.el.querySelectorAll<HTMLElement>('[data-is05-list]').forEach((l) => { l.innerHTML = ''; });
      return;
    }
    const d = this.d;
    if (!d) return;
    const key = JSON.stringify([d, this.open]);
    if (key === this.key) return;
    this.key = key;
    const tot = (k: string) => d[k]?.total ?? 0;
    mode.textContent = `${tot('senders')} SENDERS · ${tot('receivers')} RECEIVERS`;
    this.el.querySelector('[data-is05-apis]')!.innerHTML = (d.apis ?? []).map((a: any) =>
      `<div class="nmos-api" title="${esc(a.href)}">${esc(String(a.href).replace(/^https?:\/\//, '').replace(/\/x-nmos\/connection\/.*$/, ''))}</div>`).join('') || '<div class="dv-empty">No Connection API among these</div>';

    for (const k of ['senders', 'receivers']) {
      const v = d[k] ?? { rows: [], total: 0, page: 0, pages: 1 };
      this.page[k] = v.page ?? 0;
      const rows = (v.rows ?? []).map((r: any) => {
        const sub = !r.is05 ? 'no IS-05' : r.error ? 'no answer' : r.line || '…';
        return nmosRow(`data-is05-open="${k}/${esc(r.id)}"`, r.label, sub, r.on === true, this.open === `${k}/${r.id}`, `${r.id}${r.conn ? `\n${r.conn}` : ''}${r.error ? `\n${r.error}` : ''}`);
      });
      this.el.querySelector(`[data-is05-list="${k}"]`)!.innerHTML = nmosModule('IS-05', k.toUpperCase(), rows, 'None found', { kind: k, page: v.page ?? 0, pages: v.pages ?? 1, total: v.total ?? 0 });
    }

    const title = this.el.querySelector<HTMLElement>('[data-is05-title]')!;
    const props = this.el.querySelector<HTMLElement>('[data-is05-props]')!;
    const o = d.open;
    if (!o) {
      setFoot(title, 'CONNECTION');
      props.innerHTML = '<div class="nmos-hint">Click a sender or receiver: what it does now, what is staged, its SDP</div>';
      return;
    }
    setFoot(title, o.label);
    const sec = (name: string, p: any) => p && typeof p === 'object'
      ? `<div class="nmos-sec">${name}</div>${nmosFields({ master_enable: p.master_enable, ...(p.sender_id !== undefined ? { sender_id: p.sender_id } : {}), ...(p.receiver_id !== undefined ? { receiver_id: p.receiver_id } : {}), ...legs(p.transport_params), ...(p.activation?.mode ? { activation: p.activation.mode } : {}) })}` : '';
    props.innerHTML = `<div class="nmos-head">${esc(o.label)}</div>`
      + (o.conn ? '' : '<div class="nmos-hint">Its device offers no IS-05 Connection API</div>')
      + (o.error ? `<div class="dv-err">${esc(o.error)}</div>` : '')
      + sec('ACTIVE', o.active) + sec('STAGED', o.staged)
      + (o.sdp ? `<div class="nmos-sec">TRANSPORT FILE</div><div class="nmos-sdp">${esc(o.sdp)}</div>` : '');
  }

  private apiOf(el: Element): ApiTarget | null {
    if (!this.el.contains(el)) return null;
    const h = el as HTMLElement, dd = h.dataset;
    if (!dd.is05Open) return null;
    return { module: 'IS-05 NMOS', does: "Every NMOS sender and receiver found, with its IS-05 Connection API's active and staged parameters",
      control: h.querySelector('.dv-name')?.textContent ?? '', value: dd.is05Open, method: 'GET', path: `/api/is05?open=${dd.is05Open}`, read: '/api/is05 → open' };
  }
}
