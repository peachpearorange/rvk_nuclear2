// The game for a player without a screen: words out, the real keys in. Time stands still between commands.
//   node tools/agent.js serve DIR [PORT]     starts a new game and keeps it (journal and pictures go in DIR)
//   node tools/agent.js "go m12; press E"    sends commands to it and prints what is then seen
const http = require('http'), fs = require('fs'), path = require('path');
const HELP = `Commands, several at once with ; between them:
  look                  what is on screen and around you (also printed after every call)
  shot NAME             saves a picture as DIR/NAME.png and prints its path
  go ID [METRES]        walk to something from the list (m12, t3k9, c4, d0 or X,Z), stopping METRES away (default 1.6), round obstacles; add "run" to sprint
  face ID               turn towards it, so that it is under the crosshair
  turn DEG, pitch DEG   turn right (minus: left), look up (minus: down)
  walk S, run S, back S, left S, right S     hold that key for S seconds
  press KEY [N]         tap a key: E Q R C F G V T M J I Tab Space Escape Enter 1..9 W A S D Up Down
  hold KEY S            hold a key for S seconds
  click [N], rclick     left mouse N times (strike or fire), right mouse
  aim S                 hold right mouse for S seconds and fire once at the end
  wheel N               scroll N steps down (minus: up)
  wait S                let S seconds pass`;
const port = +(process.env.PORT || 8377);
if (process.argv[2] !== 'serve') { const c = process.argv.slice(2).join(' '); if (!c || c === 'help') { console.log(HELP); process.exit() } const q = http.request({ port, method: 'POST' }, r => { let s = ''; r.on('data', d => s += d); r.on('end', () => console.log(s)) }); q.on('error', e => { console.log('no game is running: ' + e.message); process.exit(1) }); q.end(c); return }
(async () => { const { chromium } = require('playwright'); const D = path.resolve(process.argv[3]); fs.mkdirSync(D, { recursive: true }); const root = path.join(__dirname, '../site'), types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };
  const site = http.createServer((q, r) => { const f = path.join(root, q.url.split('?')[0].replace(/\/$/, '/index.html')); fs.readFile(f, (e, d) => { r.writeHead(e ? 404 : 200, { 'content-type': types[path.extname(f)] || 'application/octet-stream' }); r.end(d) }) }).listen(0);
  const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] }); const p = await b.newPage({ viewport: { width: 1280, height: 720 } }); let out = []; b.on('disconnected', () => process.exit()); process.on('SIGTERM', () => { b.close().finally(() => process.exit()) });
  p.on('console', m => { const t = m.text(); if (!/GPU stall|GL Driver/.test(t)) { out.push(t); if (/PANIC/.test(t)) fs.appendFileSync(D + '/journal.txt', t + '\n') } }); p.on('pageerror', e => out.push('ERROR ' + e.message));
  await p.goto(`http://localhost:${site.address().port}/?manual&win&mute&q=2`); await p.waitForFunction('window.ready', null, { timeout: 90000 });
  const ev = s => p.evaluate(s), cmd = async s => { out = []; await ev(`cmd(${JSON.stringify(s)})`); await p.waitForTimeout(3); return out.join('\n') }, step = (n, dt = 1 / 30) => ev(`step(${dt},${n})`);
  const key = (k, d) => ev(`(()=>{const b=new TextEncoder().encode(${JSON.stringify(k)});new Uint8Array(X.memory.buffer).set(b,X.scratch());X.key(b.length,${d})})()`), sec = s => step(Math.max(1, Math.round(Math.min(s, 120) * 30)));
  const code = k => /^[a-z]$/i.test(k) ? 'Key' + k.toUpperCase() : /^\d$/.test(k) ? 'Digit' + k : { up: 'ArrowUp', down: 'ArrowDown', left: 'ArrowLeft', right: 'ArrowRight', space: 'Space', tab: 'Tab', esc: 'Escape', escape: 'Escape', enter: 'Enter', shift: 'ShiftLeft', ctrl: 'ControlLeft' }[k.toLowerCase()] || k;
  const hold = async (ks, s) => { for (const k of ks) await key(k, 1); await sec(s); for (const k of ks) await key(k, 0) };
  const go = async (id, m, run) => { let last = 1e9, still = 0, r = ''; if (run) await key('ShiftLeft', 1); await key('KeyW', 1); for (let i = 0; i < 400; i++) { const t = (await cmd(`steer ${id} 1`)).match(/steer (\S+)/); if (!t || t[1] === 'none') { r = 'it is no longer there'; break } const d = +t[1]; if (d < m) { r = 'arrived'; break } if (i % 5 == 0) { still = d > last - .25 ? still + 1 : 0; last = d; if (still > 1 && still < 6) { await key('Space', 1); await step(2); await key('Space', 0) } if (still > 7) { r = `stuck ${d.toFixed(1)} m away`; break } } await step(7); if (i % 3 == 2) { const w = await cmd('mode'); if (!/mode Play/.test(w)) { r = 'something stopped you'; break } } } await key('KeyW', 0); if (run) await key('ShiftLeft', 0); await cmd(`steer ${id} 0`); await step(3); return `go ${id}: ${r || 'still on the way (long walk, repeat to go on)'}` };
  const one = async c => { const a = c.trim().split(/\s+/), n = +a[1] || 0; switch (a[0]) {
    case '': case 'look': return; case 'help': return HELP; case 'shot': { const f = `${D}/${(a[1] || 'shot').replace(/[^\w-]/g, '')}.png`; await cmd('skip 0'); await step(3, 1 / 60); const d = await ev("(()=>{step(1/60,1);return document.getElementById('c').toDataURL('image/png')})()"); fs.writeFileSync(f, Buffer.from(d.split(',')[1], 'base64')); await cmd('skip 1'); return 'picture: ' + f }
    case 'go': return go(a[1], isNaN(+a[2]) ? 1.6 : +a[2], a.includes('run')); case 'face': { const r = await cmd(`steer ${a[1]} 0`); await step(4); return /none/.test(r) ? 'no such thing in sight' : undefined }
    case 'turn': await cmd(`turnby ${n} 0`); await step(3); return; case 'pitch': await cmd(`turnby 0 ${n}`); await step(3); return;
    case 'walk': return hold(['KeyW'], n || 1); case 'run': return hold(['ShiftLeft', 'KeyW'], n || 1); case 'back': return hold(['KeyS'], n || 1); case 'left': return hold(['KeyA'], n || 1); case 'right': return hold(['KeyD'], n || 1);
    case 'press': for (let i = 0; i < Math.min(+a[2] || 1, 30); i++) { await key(code(a[1]), 1); await step(2); await key(code(a[1]), 0); await step(4) } await step(12); return; case 'hold': return hold([code(a[1])], +a[2] || 1);
    case 'click': for (let i = 0; i < Math.min(n || 1, 20); i++) { await ev('X.mouse(0,1)'); await step(3); await ev('X.mouse(0,0)'); await step(16) } return; case 'rclick': await ev('X.mouse(2,1)'); await step(6); await ev('X.mouse(2,0)'); await step(4); return;
    case 'aim': await ev('X.mouse(2,1)'); await sec(n || .6); await ev('X.mouse(0,1)'); await step(3); await ev('X.mouse(0,0)'); await ev('X.mouse(2,0)'); await step(8); return; case 'wheel': for (let i = 0; i < Math.abs(n); i++) { await ev(`X.wheel(${Math.sign(n)})`); await step(3) } return; case 'wait': return sec(n || 1);
    default: return `unknown command "${a[0]}"; try help` } };
  await cmd('skip 1'); await cmd('see'); await step(60); let busy = Promise.resolve(); fs.writeFileSync(D + '/journal.txt', '');
  http.createServer((q, r) => { let s = ''; q.on('data', d => s += d); q.on('end', () => { busy = busy.then(async () => { const o = []; try { for (const c of s.split(/[;\n]/)) { const x = await one(c); if (x) o.push(x) } await step(1); o.push(await cmd('see')) } catch (e) { o.push('ERROR ' + e.message) } const t = o.join('\n'); fs.appendFileSync(D + '/journal.txt', `\n> ${s}\n${t}\n`); r.end(t) }) }) }).listen(port, '127.0.0.1', () => console.log('ready'));
})();
