// Thin bridge between the browser and the game (Rust, WebAssembly). No game logic here.
import { log as D } from './dagbok.js';
const cv = document.getElementById('c'), load = document.getElementById('load'), Q = new URLSearchParams(location.search);
const gl = cv.getContext('webgl2', { antialias: false, alpha: false, depth: false, stencil: false, powerPreference: 'high-performance', preserveDrawingBuffer: Q.has('shot') });
const say = t => { load.firstElementChild.textContent = t };
if (!gl) { say('Vafrinn styður ekki WebGL 2. Prófaðu nýlegan Chrome eða Firefox.'); throw 'no webgl2' }
for (const e of ['EXT_color_buffer_float', 'OES_texture_float_linear', 'EXT_texture_filter_anisotropic', 'KHR_parallel_shader_compile']) gl.getExtension(e);
const aniso = gl.getExtension('EXT_texture_filter_anisotropic');
let X, mem8, memf; const td = new TextDecoder, te = new TextEncoder;
const u8 = () => mem8.buffer.byteLength ? mem8 : (mem8 = new Uint8Array(X.memory.buffer)), f32 = () => memf.buffer.byteLength ? memf : (memf = new Float32Array(X.memory.buffer));
const str = (p, n) => td.decode(u8().subarray(p, p + n));
const table = () => { const a = [null], free = []; return { add(o) { const i = free.length ? free.pop() : a.length; a[i] = o; return i }, get: i => a[i], all: () => a.filter(x => x), del(i) { const o = a[i]; a[i] = null; if (i) free.push(i); return o } } };
const PR = table(), BU = table(), VA = table(), TX = table(), FB = table(), RB = table(), UL = []; let vao = null;
const FONTS = ['600 $px "Barlow Condensed"', '$px VT323', '$px "Permanent Marker"', '700 $px "Barlow Condensed"', '$px "Caveat"', '$px "Alfa Slab One"'];
// how long the graphics card works on a picture, for the play log: every ten seconds five pictures are timed, the whole of them or one part in turn (0 all, 1 shadows, 2 the world, 3 hands, shade and screen)
const TQ = gl.getExtension('EXT_disjoint_timer_query_webgl2'), PART = ['', ' shadows', ' world', ' rest']; let tq = null, ton = 0, tnext = 0, tleft = 0, tgot = [], tpart = 3;
const gpuOn = () => { tq = gl.createQuery(); gl.beginQuery(TQ.TIME_ELAPSED_EXT, tq); ton = 1 }, gpuOff = () => { if (ton) { gl.endQuery(TQ.TIME_ELAPSED_EXT); ton = 0 } };
const gpuA = t => { if (!TQ || !D.on) return; if (tq) { if (!gl.getQueryParameter(tq, gl.QUERY_RESULT_AVAILABLE)) return; if (!gl.getParameter(TQ.GPU_DISJOINT_EXT)) tgot.push(gl.getQueryParameter(tq, gl.QUERY_RESULT) / 1e6); gl.deleteQuery(tq); tq = null; if (!--tleft && tgot.length) { tgot.sort((a, b) => a - b); D.note(`gpu${PART[tpart]} ${tgot[tgot.length >> 1].toFixed(1)} ms, worst ${tgot[tgot.length - 1].toFixed(1)}, ${cv.width}x${cv.height}`); tgot = [] } } if (t > tnext) { tnext = t + 10000; tleft = 5; tpart = (tpart + 1) % 4 } if (tleft > 0 && !tpart) gpuOn() };
const gpuP = k => { if (!TQ || !D.on || !tpart) return; if (k == tpart && tleft > 0 && !tq) gpuOn(); else if (k == tpart + 1) gpuOff() };
const gc = document.createElement('canvas'), g2 = gc.getContext('2d', { willReadFrequently: true });
// ---- sound: buffers come from Rust, the browser only mixes them. No filter ever moves: a sound that gets duller crosses over to
// a copy of itself behind a fixed filter. A guard listens to the sum and builds everything again should it ever break.
let AC, master, verb, ears, bus = [], voices = table(), bufs = {}, gone = 0;
const num = (x, d = 0) => Number.isFinite(x) ? x : d, now = () => AC.currentTime;
// a parameter that glides: the line it is on is remembered here, so the browser never holds more than two events
const glide = (p, v) => ({ p, a: v, b: v, t0: 0, t1: 0, at(t) { return t >= this.t1 ? this.b : this.a + (this.b - this.a) * Math.max(0, (t - this.t0) / (this.t1 - this.t0)) }, to(v, d) { const t = now(); v = num(v); if (Math.abs(v - this.b) <= Math.abs(this.b) * .03 + 1e-5 || t < this.t0 + .08 && v !== 0) return; const c = this.at(t); this.a = c; this.b = v; this.t0 = t; this.t1 = t + d; p.cancelScheduledValues(0); p.setValueAtTime(c, t); p.linearRampToValueAtTime(v, t + d) } });
const gain = v => { const g = AC.createGain(); g.gain.value = v; g.channelCount = 2; g.channelCountMode = 'explicit'; return g };
const dull = hz => { const f = AC.createBiquadFilter(); f.type = 'lowpass'; f.Q.value = .4; f.frequency.value = Math.min(Math.max(num(hz, 9000), 60), AC.sampleRate * .42); return f };
function rig() {
  const comp = AC.createDynamicsCompressor(); comp.threshold.value = -10; comp.knee.value = 8; comp.ratio.value = 6; comp.attack.value = .004; comp.release.value = .18; comp.connect(AC.destination);
  master = gain(Q.has('mute') ? 0 : .85); master.connect(comp); ears = AC.createAnalyser(); ears.fftSize = 256; master.connect(ears);
  verb = AC.createConvolver(); const wet = gain(0); verb.connect(wet); wet.connect(master); verb.wet = glide(wet.gain, 0);
  const n = AC.sampleRate * 1.6 | 0, ir = AC.createBuffer(2, n, AC.sampleRate); for (let c = 0; c < 2; c++) { const d = ir.getChannelData(c); let l = 0; for (let i = 0; i < n; i++) { const t = i / n; l += ((Math.random() * 2 - 1) - l) * (.75 - .6 * t); d[i] = l * Math.exp(-6 * t) * (i < 400 ? i / 400 : 1) } } verb.buffer = ir;
  for (let i = 0; i < 5; i++) { const v = num(BG[i], 1), g = gain(v); g.connect(master); if (i == 0) g.connect(verb); bus[i] = { g, v: glide(g.gain, v) } }
}
function start(v) { // builds the little chain of one sound; loops get two ways through, bright and dull
  const s = AC.createBufferSource(), g = gain(v.gain); s.buffer = bufs[v.id]; s.playbackRate.value = v.rate; s.loop = v.loop; if (s.buffer.lap) [s.loopStart, s.loopEnd] = s.buffer.lap; v.s = s; v.g = g; v.gl = glide(g.gain, v.gain); v.rl = glide(s.playbackRate, v.rate); v.n = [s, g];
  if (v.loop) { const k = bright(v.lp), a = gain(k), b = gain(1 - k), f = dull(650); s.connect(a); a.connect(g); s.connect(f); f.connect(b); b.connect(g); v.ka = glide(a.gain, k); v.kb = glide(b.gain, 1 - k); v.n.push(a, b, f) }
  else if (v.lp < 15000) { const f = dull(v.lp); s.connect(f); f.connect(g); v.n.push(f) } else s.connect(g);
  if (v.pos) { const p = AC.createPanner(); p.panningModel = 'equalpower'; p.distanceModel = 'inverse'; p.refDistance = 3; p.rolloffFactor = 1.1; p.positionX.value = v.pos[0]; p.positionY.value = v.pos[1]; p.positionZ.value = v.pos[2]; g.connect(p); p.connect(bus[v.bs].g); v.n.push(p) } else g.connect(bus[v.bs].g);
  s.onended = () => { if (v.s !== s) return; for (const n of v.n) n.disconnect(); if (voices.get(v.i) === v) voices.del(v.i); v.end = 1; if (!v.loop && v.bs != 2) shots-- }; s.start()
}
const bright = lp => Math.min(1, Math.max(0, (num(lp, 9000) - 650) / 8000)); let shots = 0;
function audio() {
  if (AC) return; AC = new AudioContext({ latencyHint: 'interactive' }); rig(); for (const k in pend) env.a_mk(k, pend[k]); pend = {};
  const w = new Float32Array(256); setInterval(() => {
    if (document.hidden) return; if (AC.state != 'running') { AC.resume().catch(() => { }); return } ears.getFloatTimeDomainData(w); if (w.every(Number.isFinite)) { gone = 0; return } if (++gone > 5) return;
    console.warn('sound broke, building it again'); const old = AC, live = voices.all(); AC = new AudioContext({ latencyHint: 'interactive' }); old.close(); rig(); shots = 0; for (const v of live) { v.s.onended = null; if (v.loop && !v.stop) start(v); else voices.del(v.i) }
  }, 700)
}
let pend = {}, cap = 120; const BG = {};
const env = {
  js_log: (p, n) => { const s = str(p, n); if (D.tap) D.tap.push(s); else console.log(s) }, js_note: (p, n) => { if (D.on && n) D.note(str(p, n)); return +D.on }, js_now: () => performance.now(), js_wall: () => Date.now(),
  js_store: (k, kn, p, n) => { try { localStorage.setItem('rvk.' + str(k, kn), str(p, n)) } catch { } },
  js_load: (k, kn, p, cap) => { let s = null; try { s = localStorage.getItem('rvk.' + str(k, kn)) } catch { } if (s === null) return -1; const b = te.encode(s); if (b.length > cap) return -2; u8().set(b, p); return b.length },
  js_ui: (w, a) => { if (w == 0) say(`Hleð borgina … ${a}%`); if (w == 1) { load.remove(); setTimeout(() => D.ask(), 300) } if (w == 5) D.set(!D.on); if (w == 2 && document.pointerLockElement) document.exitPointerLock(); if (w == 3) lock(); if (w == 4) cap = a; if (w == 6) gpuP(a) },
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
  // music made ahead of time (tools/song): fetched once the game has made all its other sounds
  a_song: async (id, k, from, len) => { try { const r = await fetch(['./music/reid.mp3', './music/bardagi.mp3', './music/vals.mp3', './music/nott.mp3', './music/krain.mp3', './music/gata.mp3', './music/bossa.mp3'][k]); if (!r.ok) throw r.status; const d = await r.arrayBuffer(); while (!AC) await new Promise(f => setTimeout(f, 200)); const b = await AC.decodeAudioData(d); if (len) b.lap = [from, from + len]; bufs[id] = b } catch (e) { console.warn('song', k, e) } },
  a_mk: (id, { d, rate, ch }) => { const n = d.length / ch | 0, b = AC.createBuffer(ch, n, rate); for (let c = 0; c < ch; c++) { const o = b.getChannelData(c); for (let i = 0; i < n; i++) o[i] = Math.max(-1, Math.min(1, num(d[i * ch + c]))) } bufs[id] = b },
  a_play: (id, g, rate, x, y, z, pos, loop, lp, bs) => {
    if (!AC || !bufs[id] || AC.state != 'running') return 0; if (!loop && bs != 2) { if (shots > 40) return 0; shots++ }
    const v = { id, gain: num(g), rate: Math.max(.1, num(rate, 1)), pos: pos ? [num(x), num(y), num(z)] : null, loop: !!loop, lp, bs }; v.i = voices.add(v); start(v); return v.i
  },
  a_set: (i, g, rate, x, y, z, lp) => { const v = voices.get(i); if (!v || v.stop) return; v.gain = num(g); v.lp = lp; v.gl.to(v.gain, .15); if (v.s.playbackRate && Math.abs(num(rate, 1) - v.rate) > .004) { v.rate = Math.max(.1, num(rate, 1)); v.s.playbackRate.setTargetAtTime(v.rate, now(), .08) } if (v.ka) { const k = bright(lp); v.ka.to(k, .2); v.kb.to(1 - k, .2) } },
  a_stop: (i, fade) => { const v = voices.get(i); if (!v || v.stop) return; v.stop = 1; v.gl.to(0, fade + .02); v.s.stop(now() + fade + .06) },
  a_ear: (x, y, z, fx, fy, fz) => { if (!AC || !Number.isFinite(x + y + z + fx + fy + fz)) return; const l = AC.listener; if (l.positionX) { l.positionX.value = x; l.positionY.value = y; l.positionZ.value = z; l.forwardX.value = fx; l.forwardY.value = fy; l.forwardZ.value = fz } else { l.setPosition(x, y, z); l.setOrientation(fx, fy, fz, 0, 1, 0) } },
  a_bus: (b, g) => { BG[b] = g; if (AC && bus[b]) bus[b].v.to(g, .15) }, a_verb: w => { if (AC) verb.wet.to(w, .4) },
};
// ---- input
const FFX = /Firefox/.test(navigator.userAgent); let asked = 0; // raw mouse where the browser knows it
const grab = () => { if (document.pointerLockElement == cv || performance.now() - asked < 300) return; asked = performance.now(); const p = FFX ? cv.requestPointerLock?.() : cv.requestPointerLock?.({ unadjustedMovement: true }); p?.catch?.(e => { if (!FFX && e.name == 'NotSupportedError') cv.requestPointerLock()?.catch?.(() => { }) }) };
const lock = () => { const d = document; if (d.fullscreenElement || Q.has('win') || !d.documentElement.requestFullscreen) return grab(); d.documentElement.requestFullscreen({ navigationUI: 'hide' }).then(() => { navigator.keyboard?.lock?.().catch(() => { }); grab() }).catch(grab) };
const go = () => {
  // a click that only fetches the screen and the mouse does nothing in the game
  addEventListener('mousedown', e => { if (D.open) return; audio(); AC.resume(); const had = document.pointerLockElement == cv || !cv.requestPointerLock; lock(); if (had) X.mouse(e.button, 1) }); addEventListener('mouseup', e => X.mouse(e.button, 0)); addEventListener('mousemove', e => { if (document.pointerLockElement == cv) X.motion(e.movementX, e.movementY) });
  addEventListener('wheel', e => { if (D.open) return; X.wheel(Math.sign(e.deltaY)); e.preventDefault() }, { passive: false }); addEventListener('contextmenu', e => e.preventDefault());
  const K = {}; const key = (e, d) => { if (e.repeat) { e.preventDefault(); return } if (/^F(5|11|12)$/.test(e.code)) return; e.preventDefault(); const b = te.encode(e.code); u8().set(b, X.scratch()); X.key(b.length, d) }; D.go({ X, cv, lock: () => { audio(); AC.resume(); lock() } });
  addEventListener('keydown', e => { if (D.open) return; audio(); if (e.code == 'KeyN' && !e.repeat && !e.ctrlKey && !e.metaKey) { e.preventDefault(); return D.comment() } key(e, 1) }); addEventListener('keyup', e => { if (!D.open) key(e, 0) }); addEventListener('blur', () => X.blur()); document.addEventListener('pointerlockchange', () => X.locked(document.pointerLockElement == cv ? 1 : 0)); document.addEventListener('visibilitychange', () => { if (AC) document.hidden ? AC.suspend() : AC.resume() })
};
const saved = () => { try { return (localStorage.getItem('rvk.stillingar') || '').split(' ') } catch { return [] } };
const size = () => { const s = +(Q.get('scale') || 1), w = Math.max(320, innerWidth * devicePixelRatio * s | 0), h = Math.max(200, innerHeight * devicePixelRatio * s | 0); if (cv.width != w || cv.height != h) { cv.width = w; cv.height = h } };
const get = async (u, gz) => { const r = await fetch(u); if (!r.ok) throw u + ' ' + r.status; return new Uint8Array(await (gz ? new Response(r.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer() : r.arrayBuffer())) };
(async () => {
  try {
    say('Sæki borgina …'); const [wasm, ...data] = await Promise.all([get('rvk.wasm'), get('data/city.bin', 1), get('data/ground.bin', 1), get('data/far.bin', 1), ...FONTS.map(f => document.fonts.load(f.replace('$px', '32px'), 'Þðæö').catch(() => 0))]);
    const { instance } = await WebAssembly.instantiate(wasm, { env }); X = instance.exports; mem8 = new Uint8Array(X.memory.buffer); memf = new Float32Array(X.memory.buffer); window.X = X;
    data.slice(0, 3).forEach((d, i) => { const p = X.alloc(d.length); u8().set(d, p); X.data(i, p, d.length) });
    window.cmd = s => { const b = te.encode(s); const p = X.alloc(b.length); u8().set(b, p); X.cmd(p, b.length) };
    size(); X.init(cv.width, cv.height, +(Q.get('q') ?? saved()[3] ?? 2)); if (Q.has('do')) cmd(Q.get('do'));
    go(); let last = performance.now(); let hz = 8; const F = t => { requestAnimationFrame(F); const d = t - was; was = t; if (d > 1 && d < 40) hz += (d - hz) * .02; /* a screen quicker than the cap gets every second or third picture, evenly */ const n = cap ? Math.max(1, Math.round(1000 / hz / cap)) : 1; if (++tick % n) return; if (D.paused) { last = t; return } size(); gpuA(t); X.frame(Math.min(.1, Math.max(.0005, (t - last) / 1000)), cv.width, cv.height); gpuOff(); last = t }; let was = 0, tick = 0; window.step = (dt, n = 1) => { size(); for (let i = 0; i < n; i++) X.frame(dt, cv.width, cv.height) }; if (Q.has('manual')) window.ready = 1; else requestAnimationFrame(F)
  } catch (e) { console.error(e, e?.stack); say('Eitthvað brotnaði við hleðslu: ' + e) }
})();
