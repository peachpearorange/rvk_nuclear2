// The play log: what the game notes down goes to our own server if the player has said yes, and a comment goes when the player writes one.
// Everything waits in localStorage until the server has taken it. tools/dagbok.py reads what has come in.
const TO = 'https://v2202610434077535942.quicksrv.de/rvk/dagbok', ASK = 'https://github.com/peachpearorange/rvk_nuclear2/issues', Q = new URLSearchParams(location.search), ROOM = 1e6;
const get = k => { try { return localStorage.getItem('rvk.' + k) } catch { return null } }, put = (k, v) => { try { localStorage.setItem('rvk.' + k, v); return true } catch { return false } };
const sid = [...crypto.getRandomValues(new Uint8Array(8))].map(b => b.toString(16).padStart(2, '0')).join(''), t0 = performance.now(), test = Q.has('manual') && !Q.has('dagbok');
const secs = () => Math.round((performance.now() - t0) / 100) / 10;
let buf = [], size = 0, n = 0, queue = [], busy = false, wait = 0, G, box;
try { queue = JSON.parse(get('bid') || '[]') } catch { }
const keep = () => { let s = JSON.stringify(queue); while (s.length > ROOM && queue.length > 1) { const i = queue.findIndex(q => !q.c); queue.splice(Math.max(i, 0), 1); s = JSON.stringify(queue) } put('bid', queue.length ? s : '[]') }; // the oldest part of the log goes first, comments last
const pack = () => { if (!buf.length) return; queue.push({ v: 1, s: sid, n: n++, at: Date.now(), e: buf }); buf = []; size = 0; keep() };
const post = (q, keepalive) => fetch(TO, { method: 'POST', headers: { 'content-type': 'text/plain' }, body: JSON.stringify(q), keepalive, credentials: 'omit', referrerPolicy: 'no-referrer' });
async function send() {
  if (busy || test || performance.now() < wait) return; busy = true;
  try { while (queue.length) { const q = queue[0], r = await post(q); if (!r.ok && r.status != 400 && r.status != 413) throw r.status; queue = queue.filter(x => x !== q); keep() } } catch { wait = performance.now() + 60000 } // 400 and 413: it will never be taken
  busy = false
}
const el = (tag, css, text, up) => { const e = document.createElement(tag); e.style.cssText = css; if (text) e.textContent = text; up?.append(e); return e };
const tx = k => { log.tap = []; window.cmd('texti dagb_' + k); const s = log.tap.join(''); log.tap = null; return s };
const panel = () => { const back = el('div', 'position:fixed;inset:0;display:grid;place-items:center;background:#0008;z-index:9;cursor:default', '', document.body); return [back, el('div', 'box-sizing:border-box;width:min(660px,92vw);max-height:94vh;overflow:auto;padding:26px 30px;background:#101719;color:#c9dade;border:2px solid #5f7a80;border-radius:10px;font:600 21px/1.35 "Barlow Condensed",sans-serif', '', back)] };
const BTN = 'font:600 23px "Barlow Condensed",sans-serif;padding:9px 26px;margin:18px 14px 0 0;border:2px solid #7dff9a;border-radius:7px;background:#17302a;color:#dff;cursor:pointer';
export const log = {
  on: !test && get('dagbok') == '1' || Q.has('dagbok'), tap: null, open: false, paused: false,
  note(s) { const e = [secs(), s.slice(0, 600)]; buf.push(e); size += s.length + 10; if (size > 30000) { pack(); send() } },
  set(v) { put('dagbok', v ? '1' : '0'); log.on = v; if (v) log.hello(); else { buf = []; size = 0; queue = queue.filter(q => q.c); keep() } },
  hello() { log.note(`hello ${new Date().toISOString()} screen ${innerWidth}x${innerHeight}@${devicePixelRatio} set ${get('stillingar') || '-'} ${Q}`) },
  /// asked once in each browser
  ask() {
    if (test || log.on || get('dagbok') !== null) return; const [back, p] = panel(); log.open = true;
    el('div', 'font-size:30px;color:#7dff9a;margin-bottom:10px', tx('titill'), p); el('div', '', tx('texti'), p); const w = el('div', 'margin-top:10px;font-size:18px;color:#8fa5ab', tx('spurn') + ' ', p), a = el('a', 'color:#9fd0ff', ASK.slice(8), w); a.href = ASK; a.target = '_blank'; a.rel = 'noopener';
    for (const v of [true, false]) el('button', BTN, tx(v ? 'ja' : 'nei'), p).onclick = () => { back.remove(); log.open = false; log.set(v); G?.lock() }
  },
  /// the game stands still while the player writes
  comment() {
    if (log.open || !G) return; const c = document.createElement('canvas'), w = Math.min(1280, G.cv.width), h = Math.round(w * G.cv.height / G.cv.width); c.width = w; c.height = h;
    G.X.frame(.0005, G.cv.width, G.cv.height); c.getContext('2d').drawImage(G.cv, 0, 0, w, h); const pic = c.toDataURL('image/jpeg', .72); log.tap = []; window.cmd('stada'); const st = log.tap.join('\n'); log.tap = null;
    G.X.blur(); log.open = log.paused = true; const back = el('div', 'position:fixed;left:0;right:0;bottom:0;z-index:9;box-sizing:border-box;padding:14px max(24px,12vw) 12px;background:#000c;color:#fff;font:600 24px/1.3 "Barlow Condensed",sans-serif', '', document.body), a = el('textarea', 'display:block;box-sizing:border-box;width:100%;max-height:60vh;padding:0;background:none;color:inherit;border:0;font:inherit;resize:none;outline:none;overflow-y:auto', '', back); a.rows = 1; a.placeholder = tx('vis'); a.maxLength = 4000;
    const fit = () => { a.style.height = 'auto'; a.style.height = a.scrollHeight + 'px' }; a.oninput = fit; fit();
    const foot = el('div', 'font-size:16px;color:#9fb0b5;margin-top:6px', tx('med') + ' ' + tx('lykl'), back); a.focus();
    const shut = () => { back.remove(); log.open = log.paused = false; G.X.blur(); G.lock() };
    a.onkeydown = e => {
      e.stopPropagation(); if (e.key == 'Escape') { e.preventDefault(); shut() } if (e.key != 'Enter' || e.shiftKey || e.isComposing) return; e.preventDefault(); const t = a.value.trim(); if (!t) return shut();
      queue.push({ v: 1, s: sid, n: n++, at: Date.now(), t: secs(), c: t, st: st.slice(0, 12000), pic }); keep(); if (log.on) log.note('comment ' + t.slice(0, 200)); wait = 0; send(); a.disabled = true; foot.textContent = tx('takk'); foot.style.color = '#7dff9a'; setTimeout(shut, 900)
    }; a.onkeyup = e => e.stopPropagation()
  },
  go(g) {
    G = g; if (log.on) log.hello(); setInterval(() => { pack(); send() }, 20000); send(); addEventListener('error', e => log.on && log.note('ERROR ' + e.message + ' ' + (e.error?.stack || '').slice(0, 400)));
    // leaving: what is not sent now waits for the next visit, and the server does not mind getting it twice
    addEventListener('pagehide', () => { if (log.on) log.note('bye'); pack(); if (!test) for (const q of queue.filter(q => !q.c).slice(-1)) if (JSON.stringify(q).length < 60000) post(q, true).catch(() => { }) })
  }
};
