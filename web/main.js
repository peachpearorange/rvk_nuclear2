// Thin bridge between the browser and the game (Rust, WebAssembly). No game logic here.
const cv = document.getElementById('c'), load = document.getElementById('load'), Q = new URLSearchParams(location.search);
const gl = cv.getContext('webgl2', { antialias: false, alpha: false, depth: false, stencil: false, powerPreference: 'high-performance', preserveDrawingBuffer: Q.has('shot') });
const say = t => { load.firstElementChild.textContent = t };
if (!gl) { say('Vafrinn styður ekki WebGL 2. Prófaðu nýlegan Chrome eða Firefox.'); throw 'no webgl2' }
for (const e of ['EXT_color_buffer_float', 'OES_texture_float_linear', 'EXT_texture_filter_anisotropic', 'KHR_parallel_shader_compile']) gl.getExtension(e);
const aniso = gl.getExtension('EXT_texture_filter_anisotropic');
let X, mem8, memf; const td = new TextDecoder, te = new TextEncoder;
const u8 = () => mem8.buffer.byteLength ? mem8 : (mem8 = new Uint8Array(X.memory.buffer)), f32 = () => memf.buffer.byteLength ? memf : (memf = new Float32Array(X.memory.buffer));
const str = (p, n) => td.decode(u8().subarray(p, p + n));
const table = () => { const a = [null], free = []; return { add(o) { const i = free.length ? free.pop() : a.length; a[i] = o; return i }, get: i => a[i], del(i) { const o = a[i]; a[i] = null; if (i) free.push(i); return o } } };
const PR = table(), BU = table(), VA = table(), TX = table(), FB = table(), RB = table(), UL = []; let vao = null;
const FONTS = ['600 $px "Barlow Condensed"', '$px VT323', '$px "Permanent Marker"', '700 $px "Barlow Condensed"', '$px "Caveat"', '$px "Alfa Slab One"'];
const gc = document.createElement('canvas'), g2 = gc.getContext('2d', { willReadFrequently: true });
// ---- sound: buffers come from Rust, the browser only mixes them
let AC, master, verb, dry, bus = [], voices = table(), bufs = {}, ear = [0, 0, 0];
function audio() {
  if (AC) return; AC = new AudioContext({ latencyHint: 'interactive' }); const comp = AC.createDynamicsCompressor(); comp.threshold.value = -14; comp.ratio.value = 3.5; comp.connect(AC.destination);
  master = AC.createGain(); master.gain.value = Q.has('mute') ? 0 : .9; master.connect(comp); verb = AC.createConvolver(); const wet = AC.createGain(); wet.gain.value = 0; verb.connect(wet); wet.connect(master); verb.wet = wet;
  const n = AC.sampleRate * 1.6 | 0, ir = AC.createBuffer(2, n, AC.sampleRate); for (let c = 0; c < 2; c++) { const d = ir.getChannelData(c); let l = 0; for (let i = 0; i < n; i++) { const t = i / n; l += ((Math.random() * 2 - 1) - l) * (.75 - .6 * t); d[i] = l * Math.exp(-6 * t) * (i < 400 ? i / 400 : 1) } } verb.buffer = ir;
  for (let i = 0; i < 5; i++) { const g = AC.createGain(), f = AC.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = 20000; f.connect(g); g.connect(master); if (i == 0) g.connect(verb); bus[i] = { g, f, gain: 1 } }
  for (const k in pend) env.a_mk(k, pend[k]); pend = {};
}
let pend = {};
const env = {
  js_log: (p, n) => console.log(str(p, n)), js_now: () => performance.now(), js_wall: () => Date.now(),
  js_store: (k, kn, p, n) => { try { localStorage.setItem('rvk.' + str(k, kn), str(p, n)) } catch { } },
  js_load: (k, kn, p, cap) => { let s = null; try { s = localStorage.getItem('rvk.' + str(k, kn)) } catch { } if (s === null) return -1; const b = te.encode(s); if (b.length > cap) return -2; u8().set(b, p); return b.length },
  js_ui: (w, a) => { if (w == 0) say(`Hleð borgina … ${a}%`); if (w == 1) load.remove(); if (w == 2 && document.pointerLockElement) document.exitPointerLock(); if (w == 3) lock() },
  js_glyph: (font, ch, px, out, met) => {
    const c = String.fromCodePoint(ch), s = px * 2; if (gc.width < s) { gc.width = gc.height = s } g2.font = FONTS[font].replace('$', px); g2.clearRect(0, 0, s, s); g2.fillStyle = '#fff'; g2.textBaseline = 'alphabetic';
    const m = g2.measureText(c), l = Math.ceil(m.actualBoundingBoxLeft) + 1, a = Math.ceil(m.actualBoundingBoxAscent) + 1, w = Math.min(s, l + Math.ceil(m.actualBoundingBoxRight) + 1), h = Math.min(s, a + Math.ceil(m.actualBoundingBoxDescent) + 1);
    const F = f32(); met >>= 2; F[met] = m.width; F[met + 1] = -l; F[met + 2] = -a; F[met + 3] = w; F[met + 4] = h; if (w < 1 || h < 1) return 0;
    g2.fillText(c, l, a); const d = g2.getImageData(0, 0, w, h).data, o = u8(); for (let i = 0; i < w * h; i++) o[out + i] = d[i * 4 + 3]; return 1
  },
  g_prog: (v, vn, f, fn) => { const p = gl.createProgram(); p.src = []; for (const [t, a, n] of [[gl.VERTEX_SHADER, v, vn], [gl.FRAGMENT_SHADER, f, fn]]) { const s = gl.createShader(t), src = str(a, n); gl.shaderSource(s, src); gl.compileShader(s); gl.attachShader(p, s); p.src.push([s, src]) } gl.linkProgram(p); return PR.add(p) },
  g_ready: p => { p = PR.get(p); if (p.ok) return 1; if (!gl.getProgramParameter(p, gl.LINK_STATUS)) { for (const [s, src] of p.src) { const l = gl.getShaderInfoLog(s); if (l) { const n = +(l.match(/0:(\d+)/) || [0, 1])[1]; console.error('SHADER ' + l + src.split('\n').slice(Math.max(0, n - 3), n + 2).join('\n')) } } console.error('LINK ' + gl.getProgramInfoLog(p)); return 0 } p.src = null; p.ok = 1; return 1 },
  g_use: p => gl.useProgram(PR.get(p)), g_uloc: (p, n, l) => { const u = gl.getUniformLocation(PR.get(p), str(n, l)); return u ? UL.push(u) : 0 },
  g_u1i: (l, v) => l && gl.uniform1i(UL[l - 1], v), g_u1f: (l, v) => l && gl.uniform1f(UL[l - 1], v), g_u4f: (l, a, b, c, d) => l && gl.uniform4f(UL[l - 1], a, b, c, d), g_u4fv: (l, p, n) => l && gl.uniform4fv(UL[l - 1], f32(), p >> 2, n * 4), g_um4: (l, p) => l && gl.uniformMatrix4fv(UL[l - 1], false, f32(), p >> 2, 16),
  g_buf: () => BU.add(gl.createBuffer()), g_buf_bind: (t, b) => gl.bindBuffer(t, BU.get(b)), g_buf_data: (t, b, p, n, d) => { gl.bindBuffer(t, BU.get(b)); p ? gl.bufferData(t, u8(), d ? gl.STREAM_DRAW : gl.STATIC_DRAW, p, n) : gl.bufferData(t, n, d ? gl.STREAM_DRAW : gl.STATIC_DRAW) }, g_buf_sub: (t, b, o, p, n) => { gl.bindBuffer(t, BU.get(b)); gl.bufferSubData(t, o, u8(), p, n) }, g_buf_del: b => gl.deleteBuffer(BU.del(b)),
  g_vao: () => VA.add(gl.createVertexArray()), g_vao_bind: v => { gl.bindVertexArray(vao = VA.get(v)) }, // a mesh taken down this very frame is skipped
  g_vao_del: v => gl.deleteVertexArray(VA.del(v)), g_attr: (i, n, ty, norm, st, off, div) => { gl.enableVertexAttribArray(i); gl.vertexAttribPointer(i, n, ty, !!norm, st, off); gl.vertexAttribDivisor(i, div) }, g_attr_off: i => gl.disableVertexAttribArray(i), g_attr4: (i, a, b, c, d) => gl.vertexAttrib4f(i, a, b, c, d),
  g_tex: () => TX.add(gl.createTexture()), g_tex_del: t => gl.deleteTexture(TX.del(t)), g_tex_bind: (u, tg, t) => { gl.activeTexture(gl.TEXTURE0 + u); gl.bindTexture(tg, TX.get(t)) }, g_tex_store: (tg, l, f, w, h, d) => tg == gl.TEXTURE_2D ? gl.texStorage2D(tg, l, f, w, h) : gl.texStorage3D(tg, l, f, w, h, d),
  g_tex_sub: (tg, l, x, y, z, w, h, f, ty, p, n) => { gl.pixelStorei(gl.UNPACK_ALIGNMENT, 1); const v = ty == gl.FLOAT ? f32().subarray(p >> 2, (p >> 2) + n) : u8().subarray(p, p + n); tg == gl.TEXTURE_2D ? gl.texSubImage2D(tg, l, x, y, w, h, f, ty, v) : gl.texSubImage3D(tg, l, x, y, z, w, h, 1, f, ty, v) },
  g_tex_par: (tg, k, v) => k == 0x84FE ? aniso && gl.texParameterf(tg, k, v) : gl.texParameteri(tg, k, v), g_mip: t => gl.generateMipmap(t),
  g_fbo: () => FB.add(gl.createFramebuffer()), g_fbo_bind: (t, f) => gl.bindFramebuffer(t, FB.get(f)), g_fbo_tex: (a, tg, t, l) => gl.framebufferTexture2D(gl.FRAMEBUFFER, a, tg, TX.get(t), l), g_fbo_layer: (a, t, l, la) => gl.framebufferTextureLayer(gl.FRAMEBUFFER, a, TX.get(t), l, la), g_rbo: (s, f, w, h) => { const r = gl.createRenderbuffer(); gl.bindRenderbuffer(gl.RENDERBUFFER, r); s > 1 ? gl.renderbufferStorageMultisample(gl.RENDERBUFFER, s, f, w, h) : gl.renderbufferStorage(gl.RENDERBUFFER, f, w, h); return RB.add(r) }, g_rbo_del: r => gl.deleteRenderbuffer(RB.del(r)), g_fbo_rbo: (a, r) => gl.framebufferRenderbuffer(gl.FRAMEBUFFER, a, gl.RENDERBUFFER, RB.get(r)), g_blit: (w, h, a, b, m, f) => gl.blitFramebuffer(0, 0, w, h, 0, 0, a, b, m, f), g_drawbufs: n => gl.drawBuffers(n ? [...Array(n)].map((_, i) => gl.COLOR_ATTACHMENT0 + i) : [gl.NONE]), g_fbo_ok: () => gl.checkFramebufferStatus(gl.FRAMEBUFFER) == gl.FRAMEBUFFER_COMPLETE ? 1 : 0,
  g_draw: (m, n, o) => vao && gl.drawElements(m, n, gl.UNSIGNED_INT, o), g_draw_inst: (m, n, o, c) => !vao && m >= 0 ? 0 : m < 0 ? gl.drawArraysInstanced(-m, 0, n, c) : gl.drawElementsInstanced(m, n, gl.UNSIGNED_INT, o, c), g_draw_arr: (m, f, n) => gl.drawArrays(m, f, n),
  g_on: c => gl.enable(c), g_off: c => gl.disable(c), g_blend: (s, d) => gl.blendFuncSeparate(s, d, gl.ONE, gl.ONE_MINUS_SRC_ALPHA), g_depth: (f, w) => { gl.depthFunc(f); gl.depthMask(!!w) }, g_cull: m => gl.cullFace(m), g_view: (x, y, w, h) => gl.viewport(x, y, w, h), g_clear: (m, r, g, b, a) => { gl.clearColor(r, g, b, a); gl.clear(m) }, g_color: m => gl.colorMask(!!m, !!m, !!m, !!m), g_poff: (a, b) => gl.polygonOffset(a, b), g_scis: (x, y, w, h) => gl.scissor(x, y, w, h),
  a_buf: (id, p, n, rate, ch) => { const d = f32().slice(p >> 2, (p >> 2) + n), o = { d, rate, ch }; AC ? env.a_mk(id, o) : pend[id] = o },
  a_mk: (id, { d, rate, ch }) => { const n = d.length / ch | 0, b = AC.createBuffer(ch, n, rate); for (let c = 0; c < ch; c++) { const o = b.getChannelData(c); for (let i = 0; i < n; i++) o[i] = d[i * ch + c] } bufs[id] = b },
  a_play: (id, gain, rate, x, y, z, pos, loop, lp, bs) => {
    if (!AC || !bufs[id] || AC.state != 'running') return 0; const s = AC.createBufferSource(), g = AC.createGain(); s.buffer = bufs[id]; s.playbackRate.value = rate; s.loop = !!loop; g.gain.value = gain; let last = s; const v = { s, g };
    if (lp < 19000 || loop) { const f = AC.createBiquadFilter(); f.type = 'lowpass'; f.frequency.value = lp; f.Q.value = .4; last.connect(f); last = f; v.f = f } last.connect(g);
    if (pos) { const p = AC.createPanner(); p.panningModel = 'equalpower'; p.distanceModel = 'inverse'; p.refDistance = 3; p.rolloffFactor = 1.1; p.positionX.value = x; p.positionY.value = y; p.positionZ.value = z; g.connect(p); p.connect(bus[bs].f); v.p = p } else g.connect(bus[bs].f);
    const i = voices.add(v); s.onended = () => { if (voices.get(i) === v) voices.del(i) }; s.start(); return i
  },
  a_set: (i, gain, rate, x, y, z, lp) => { const v = voices.get(i); if (!v) return; const t = AC.currentTime; v.g.gain.setTargetAtTime(gain, t, .06); v.s.playbackRate.setTargetAtTime(rate, t, .06); if (v.f) v.f.frequency.setTargetAtTime(lp, t, .08); if (v.p) { v.p.positionX.value = x; v.p.positionY.value = y; v.p.positionZ.value = z } },
  a_stop: (i, fade) => { const v = voices.get(i); if (!v) return; const t = AC.currentTime; v.g.gain.setTargetAtTime(0, t, fade / 3 + .005); v.s.stop(t + fade + .05) },
  a_ear: (x, y, z, fx, fy, fz) => { if (!AC) return; const l = AC.listener; if (l.positionX) { l.positionX.value = x; l.positionY.value = y; l.positionZ.value = z; l.forwardX.value = fx; l.forwardY.value = fy; l.forwardZ.value = fz } else { l.setPosition(x, y, z); l.setOrientation(fx, fy, fz, 0, 1, 0) } },
  a_bus: (b, g, lp) => { if (AC && bus[b]) { const t = AC.currentTime; bus[b].g.gain.setTargetAtTime(g, t, .1); bus[b].f.frequency.setTargetAtTime(lp, t, .1) } }, a_verb: w => { if (AC) verb.wet.gain.setTargetAtTime(w, AC.currentTime, .3) },
};
// ---- input
const lock = () => { if (!document.fullscreenElement && !Q.has('win')) document.documentElement.requestFullscreen?.({ navigationUI: 'hide' }).then(() => navigator.keyboard?.lock?.().catch(() => { })).catch(() => { }); if (document.pointerLockElement != cv) { const p = cv.requestPointerLock?.({ unadjustedMovement: true }); p?.catch?.(() => cv.requestPointerLock()?.catch?.(() => { })) } };
const go = () => {
  addEventListener('mousedown', e => { audio(); AC.resume(); lock(); X.mouse(e.button, 1) }); addEventListener('mouseup', e => X.mouse(e.button, 0)); addEventListener('mousemove', e => { if (document.pointerLockElement == cv) X.motion(e.movementX, e.movementY) });
  addEventListener('wheel', e => { X.wheel(Math.sign(e.deltaY)); e.preventDefault() }, { passive: false }); addEventListener('contextmenu', e => e.preventDefault());
  const K = {}; const key = (e, d) => { if (e.repeat) { e.preventDefault(); return } if (/^F(5|11|12)$/.test(e.code)) return; e.preventDefault(); const b = te.encode(e.code); u8().set(b, X.scratch()); X.key(b.length, d) };
  addEventListener('keydown', e => key(e, 1)); addEventListener('keyup', e => key(e, 0)); addEventListener('blur', () => X.blur()); document.addEventListener('pointerlockchange', () => X.locked(document.pointerLockElement == cv ? 1 : 0)); document.addEventListener('visibilitychange', () => { if (AC) document.hidden ? AC.suspend() : AC.resume() })
};
const size = () => { const s = +(Q.get('scale') || 1), w = Math.max(320, innerWidth * devicePixelRatio * s | 0), h = Math.max(200, innerHeight * devicePixelRatio * s | 0); if (cv.width != w || cv.height != h) { cv.width = w; cv.height = h } };
const get = async (u, gz) => { const r = await fetch(u); if (!r.ok) throw u + ' ' + r.status; return new Uint8Array(await (gz ? new Response(r.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer() : r.arrayBuffer())) };
(async () => {
  try {
    say('Sæki borgina …'); const [wasm, ...data] = await Promise.all([get('rvk.wasm'), get('data/city.bin', 1), get('data/ground.bin', 1), get('data/far.bin', 1), ...FONTS.map(f => document.fonts.load(f.replace('$px', '32px'), 'Þðæö').catch(() => 0))]);
    const { instance } = await WebAssembly.instantiate(wasm, { env }); X = instance.exports; mem8 = new Uint8Array(X.memory.buffer); memf = new Float32Array(X.memory.buffer); window.X = X;
    data.slice(0, 3).forEach((d, i) => { const p = X.alloc(d.length); u8().set(d, p); X.data(i, p, d.length) });
    window.cmd = s => { const b = te.encode(s); const p = X.alloc(b.length); u8().set(b, p); X.cmd(p, b.length) };
    size(); X.init(cv.width, cv.height, +(Q.get('q') || 2)); if (Q.has('do')) cmd(Q.get('do'));
    go(); let last = performance.now(); const F = t => { size(); X.frame(Math.min(.1, Math.max(.0005, (t - last) / 1000)), cv.width, cv.height); last = t; requestAnimationFrame(F) }; window.step = (dt, n = 1) => { size(); for (let i = 0; i < n; i++) X.frame(dt, cv.width, cv.height) }; if (Q.has('manual')) window.ready = 1; else requestAnimationFrame(F)
  } catch (e) { console.error(e, e?.stack); say('Eitthvað brotnaði við hleðslu: ' + e) }
})();
