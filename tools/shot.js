// node tools/shot.js OUT "commands;separated" [more pairs]  — renders single frames with software GL. env: Q, W, H, STEPS
const { chromium } = require('playwright'), http = require('http'), fs = require('fs'), path = require('path');
(async () => {
  const root = path.join(__dirname, '../site'), types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };
  const srv = http.createServer((q, r) => { const f = path.join(root, q.url.split('?')[0].replace(/\/$/, '/index.html')); fs.readFile(f, (e, d) => { r.writeHead(e ? 404 : 200, { 'content-type': types[path.extname(f)] || 'application/octet-stream' }); r.end(d) }) }).listen(0);
  const b = await chromium.launch({ args: ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--ignore-gpu-blocklist'] }); const W = +(process.env.W || 1280), H = +(process.env.H || 720);
  const p = await b.newPage({ viewport: { width: W, height: H } }); p.on('console', m => { const t = m.text(); if (!/GPU stall|GL Driver/.test(t)) console.log(t) }); p.on('pageerror', e => console.log('ERR', e.message));
  const t0 = Date.now(); await p.goto(`http://localhost:${srv.address().port}/?manual&win&mute&shot&q=${process.env.Q || 0}`); await p.waitForFunction('window.ready', null, { timeout: 100000 }); console.log('ready', Date.now() - t0);
  const a = process.argv.slice(2); for (let i = 0; i + 1 < a.length; i += 2) { const d = await p.evaluate(([c, n]) => { cmd(c); step(.02, n); return document.getElementById('c').toDataURL('image/jpeg', .9) }, [a[i + 1], +(process.env.STEPS || 2)]); if (a[i] != '-') fs.writeFileSync(a[i], Buffer.from(d.split(',')[1], 'base64')); console.log(a[i], Date.now() - t0) }
  await b.close(); srv.close()
})();
