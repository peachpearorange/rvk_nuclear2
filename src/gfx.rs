//! Renderer: WebGL2 forward pass with cascaded shadows, SSAO, bloom, text atlas and 2D drawing.
use crate::{gl::*, m::*, mesh::*};
use std::collections::HashMap;
#[derive(Clone, Copy, Default, Debug)] pub struct Mesh { pub vao: i32, vb: i32, ib: i32, pub n: i32, pub c: V3, pub r: f32 }
#[repr(C)] #[derive(Clone, Copy, Debug)] pub struct Inst { pub r: [f32; 12], pub t: [f32; 4] }
impl Inst { pub fn new(t: &T, tint: [f32; 3], sky: f32) -> Inst { Inst { r: t.rows(), t: [tint[0] / 2., tint[1] / 2., tint[2] / 2., sky] } } pub fn pos(&self) -> V3 { v3(self.r[3], self.r[7], self.r[11]) } }
#[derive(Default, Clone)] pub struct Model { pub lod: Vec<Mesh>, pub r: f32, pub far: f32 }
#[derive(Clone)] pub struct Skin { pub parts: Vec<Mesh>, pub bones: Vec<T>, pub hd: [f32; 16], pub tex: Option<[i32; 3]>, pub tint: [f32; 3], pub sky: f32, pub c: V3, pub glow: f32, pub shadow: bool, pub view: bool }
#[repr(C)] #[derive(Clone, Copy, Default)] pub struct Part { pub p: [f32; 4], pub c: [f32; 4], pub k: [f32; 4], pub d: [f32; 4] }
#[repr(C)] #[derive(Clone, Copy)] pub struct Uv { p: [f32; 2], u: [f32; 2], c: [u8; 4], k: [u8; 4] }
#[derive(Clone, Copy)] struct Glyph { u: [f32; 4], o: [f32; 2], s: [f32; 2], adv: f32 }
pub struct Fonts { tex: i32, x: i32, y: i32, row: i32, g: HashMap<(u8, u8, char), Glyph>, dirty: bool }
/// Everything about the light of the moment.
#[derive(Clone, Debug)] pub struct Env { pub sun: V3, pub sunc: V3, pub day: f32, pub zen: V3, pub hor: V3, pub gnd: V3, pub fog: f32, pub wet: f32, pub snow: f32, pub cloud: f32, pub wind: V3, pub night: f32, pub inside: V3, pub aurora: f32, pub cloudpos: V2, pub moon: V3, pub moonk: f32, pub snowline: f32 }
#[derive(Clone, Copy, Debug)] pub struct Light { pub p: V3, pub r: f32, pub c: V3 }
#[derive(Default)] pub struct Prog { id: i32, u: HashMap<&'static str, i32>, seen: u32 }
#[derive(Clone, Copy, PartialEq)] pub enum Pass { Main, Shadow(usize) }
pub struct Post { pub expo: f32, pub blur: f32, pub hurt: f32, pub fade: f32, pub rad: f32, pub desat: f32, pub vig: f32, pub drunk: f32, pub tint: V3 }
impl Default for Post { fn default() -> Post { Post { expo: 1., blur: 0., hurt: 0., fade: 0., rad: 0., desat: 0., vig: 0., drunk: 0., tint: v3(1., 1., 1.) } } }
pub struct Water { pub y: f32, pub rect: [f32; 4], pub col: [f32; 4], pub m: Option<Mesh> } // rect: x, z, scale (0 = sea)
pub struct Gfx {
    pub w: i32, pub h: i32, pub q: i32, ms: i32, f: [f32; 84 * 4], frame: u32, pub models: Vec<Model>, pub fonts: Fonts,
    lit: Prog, ter: Prog, skn: Prog, dep: Prog, dsk: Prog, sky: Prog, far: Prog, wat: Prog, ssao: Prog, blur: Prog, post: Prog, part: Prog, ui: Prog, copy: Prog,
    ta: i32, tn: i32, tno: i32, tvn: i32, ts: i32, shn: i32, sfb: [i32; 3], shm: [M4; 3], sht: [u32; 3], shsun: V3, shc: [V3; 3], shcs: [V3; 3], pub ground: i32, pub wide: i32, pub height: i32, pub esja: i32, pub esja2: i32, pub st_map: Vec<(Mesh, i32, i32)>, pub hair: i32, pub white: i32,
    fms: i32, rc: i32, rd: i32, fres: i32, tc: i32, td: i32, fao: [i32; 4], tao: [i32; 4], /* 0 blurred, 1 raw, 2 and 3 gathered over time, by turns */ aoc: (T, f32, u32), fbl: Vec<i32>, tbl: Vec<(i32, i32, i32)>, pub scr: i32, fscrm: i32, fscr: i32, rscr: i32, pub scr2: i32, fscr2: i32,
    ivb: i32, pvao: i32, pvb: i32, uvao: i32, uvb: i32, evao: i32, sea: Mesh, pond: Mesh, pub farm: Vec<Mesh>, pub fare: Mesh,
    pub env: Env, pub cam: T, pub fov: f32, vp: M4, pub lights: Vec<Light>, pub torch: f32,
    // submitted each frame
    pub st: Vec<(Mesh, i32, i32)>, pub terr: Vec<(Mesh, i32, i32)>, pub terw: Vec<(Mesh, i32, i32)>, pub inst: Vec<Vec<Inst>>, pub skins: Vec<Skin>, pub gsk: Vec<Skin>, pub glass: Vec<(Mesh, i32, i32)>, pub parts: Vec<Part>, pub waters: Vec<Water>, pub view: Vec<(u16, Inst)>, pub glow: Vec<(u16, Inst)>, pub uiv: Vec<Uv>, pub scrv: Vec<Uv>, /* over the hologram */ pub scro: Vec<Uv>, pub to_scr: bool, pub over: bool, pub p: Post,
    pub holo: Option<Holo>, pub tris: u32, pub draws: u32, pub showsea: bool, pub scr_on: bool, pub skip: bool, pub said: Option<Vec<(String, u32)>>, pub tick: u32, pub dbg: f32,
}
pub enum Holo { Item { model: u16, t: T, rect: [f32; 4] }, Map { cam: T, fov: f32, rect: [f32; 4] } }
const COM: &str = include_str!("sh/common.glsl");
fn prog(v: &str, f: &str, def: &str) -> Prog {
    let d: String = def.split_whitespace().map(|x| format!("#define {x}\n")).collect(); let (a, b) = COM.split_once('\n').unwrap();
    let v = format!("{a}\n{d}{b}\n{v}"); let f = format!("{a}\n{d}{b}\n{f}"); Prog { id: unsafe { g_prog(v.as_ptr(), v.len(), f.as_ptr(), f.len()) }, u: HashMap::new(), seen: 0 }
}
impl Prog {
    fn l(&mut self, n: &'static str) -> i32 { let id = self.id; *self.u.entry(n).or_insert_with(|| unsafe { g_uloc(id, n.as_ptr(), n.len()) }) }
    fn on(&mut self, f: &[f32], fr: u32, units: &[(&'static str, i32)]) { unsafe { g_use(self.id); if self.seen != fr { if self.seen == 0 { g_ready(self.id); for (n, u) in units { let l = self.l(n); g_u1i(l, *u) } } self.seen = fr; let l = self.l("F"); g_u4fv(l, f.as_ptr(), f.len() / 4) } } }
    fn v4(&mut self, n: &'static str, v: [f32; 4]) { let l = self.l(n); unsafe { g_u4f(l, v[0], v[1], v[2], v[3]) } }
}
const UNITS: [(&str, i32); 13] = [("tA", 0), ("tN", 1), ("tS", 2), ("tG", 3), ("tC", 13), ("tT", 4), ("tH", 5), ("tHR", 6), ("tHE", 7), ("tHA", 8), ("tScr", 9), ("tNo", 10), ("tVn", 12)];
unsafe fn tex2(fmt: i32, w: i32, h: i32, lv: i32, min: i32, mag: i32, wrap: i32) -> i32 { let t = g_tex(); g_tex_bind(15, TEX2D, t); g_tex_store(TEX2D, lv, fmt, w, h, 1); g_tex_par(TEX2D, 0x2801, min); g_tex_par(TEX2D, 0x2800, mag); g_tex_par(TEX2D, 0x2802, wrap); g_tex_par(TEX2D, 0x2803, wrap); t }
pub fn bytes<X>(v: &[X]) -> &[u8] { unsafe { std::slice::from_raw_parts(v.as_ptr() as *const u8, std::mem::size_of_val(v)) } }
/// RGBA texture with mipmaps
pub fn texture(d: &[u8], w: i32, h: i32, wrap: bool) -> i32 { unsafe { let lv = 32 - (w.max(h) as u32).leading_zeros() as i32; let t = tex2(RGBA8, w, h, lv, LINMIP, LINEAR, if wrap { REPEAT } else { CLAMP }); g_tex_sub(TEX2D, 0, 0, 0, 0, w, h, RGBA, U8, d.as_ptr(), d.len()); g_mip(TEX2D); g_tex_par(TEX2D, 0x84FE, 4); t } }
pub fn tex_del(t: i32) { unsafe { g_tex_del(t) } }
pub fn upload(m: &Mb) -> Mesh { if m.i.is_empty() { return Mesh::default() } let (a, b) = m.bounds(); let c = (a + b) / 2.; let r = m.v.iter().map(|v| (a3(v.p) - c).len2()).fold(0., f32::max).sqrt(); unsafe {
    let me = Mesh { vao: g_vao(), vb: g_buf(), ib: g_buf(), n: m.i.len() as i32, c, r }; g_vao_bind(me.vao); g_buf_data(VBO, me.vb, bytes(&m.v).as_ptr(), bytes(&m.v).len(), 0); g_buf_data(IBO, me.ib, bytes(&m.i).as_ptr(), bytes(&m.i).len(), 0);
    let s = 28; g_attr(0, 3, F32, 0, s, 0, 0); g_attr(1, 4, 0x1400, 1, s, 12, 0); g_attr(2, 4, U8, 1, s, 16, 0); g_attr(3, 2, 0x1402, 0, s, 20, 0); g_attr(4, 4, U8, 1, s, 24, 0); g_vao_bind(0); me } }
impl Mesh { pub fn free(&mut self) { if self.vao != 0 { unsafe { g_vao_del(self.vao); g_buf_del(self.vb); g_buf_del(self.ib) } *self = Mesh::default() } } }
impl Gfx {
    pub fn new(w: i32, h: i32, q: i32) -> Gfx { unsafe {
        let lit = include_str!("sh/lit.frag"); let litv = include_str!("sh/lit.vert"); let quad = include_str!("sh/quad.vert"); let dep = include_str!("sh/depth.frag");
        let ms = if q >= 1 { 4 } else { 1 }; let a2c = if ms > 1 { " MSAA_A2C" } else { "" };
        let tsz = [256, 512, 1024][q.clamp(0, 2) as usize]; let shn = [1024, 2048, 2048][q.clamp(0, 2) as usize];
        let mk = |fmt| { let t = g_tex(); g_tex_bind(15, TEX2DA, t); let lv = 32 - (tsz as u32).leading_zeros() as i32; g_tex_store(TEX2DA, lv, fmt, tsz, tsz, 32); g_tex_par(TEX2DA, 0x2801, LINMIP); g_tex_par(TEX2DA, 0x2800, LINEAR); g_tex_par(TEX2DA, 0x2802, REPEAT); g_tex_par(TEX2DA, 0x2803, REPEAT); g_tex_par(TEX2DA, 0x84FE, if q > 0 { 4 } else { 2 }); t };
        let (ta, tn) = (mk(RGBA8), mk(RGBA8)); let mut tp = prog(quad, include_str!("sh/tex.frag"), ""); let evao = g_vao(); g_vao_bind(evao); let fb = g_fbo(); g_fbo_bind(FB, fb); g_view(0, 0, tsz, tsz); g_off(DEPTH_TEST); g_off(BLEND); g_off(CULL);
        let mut f = [0f32; 84 * 4]; tp.on(&f, 1, &[]); let (ll, lp) = (tp.l("uL"), tp.l("uPx")); g_u1f(lp, 1. / tsz as f32);
        for i in 0..32 { g_fbo_layer(COLOR0, ta, 0, i); g_fbo_layer(COLOR0 + 1, tn, 0, i); g_drawbufs(2); g_u1i(ll, i); g_draw_arr(TRI, 0, 3) }
        for t in [ta, tn] { g_tex_bind(15, TEX2DA, t); g_mip(TEX2DA) }
        let tno = tex2(RGBA8, 256, 256, 9, LINMIP, LINEAR, REPEAT); let fb = g_fbo(); g_fbo_bind(FB, fb); g_fbo_tex(COLOR0, TEX2D, tno, 0); g_drawbufs(1); g_view(0, 0, 256, 256); let mut np = prog(quad, include_str!("sh/noise.frag"), ""); np.on(&f, 1, &[]); g_draw_arr(TRI, 0, 3); g_tex_bind(15, TEX2D, tno); g_mip(TEX2D);
        let tvn = tex2(R8, 256, 256, 1, LINEAR, LINEAR, REPEAT); let d = dots(); g_tex_sub(TEX2D, 0, 0, 0, 0, 256, 256, RED, U8, d.as_ptr(), d.len());
        let ts = g_tex(); g_tex_bind(15, TEX2DA, ts); g_tex_store(TEX2DA, 1, DEPTH24, shn, shn, 3); for (k, v) in [(0x2801, LINEAR), (0x2800, LINEAR), (0x2802, CLAMP), (0x2803, CLAMP), (0x884C, 0x884E), (0x884D, LEQUAL)] { g_tex_par(TEX2DA, k, v) }
        let sfb = [0, 1, 2].map(|i| { let b = g_fbo(); g_fbo_bind(FB, b); g_fbo_layer(DEPTH_ATT, ts, 0, i); g_drawbufs(0); b });
        let fonts = Fonts { tex: tex2(R8, 2048, 2048, 6, LINMIP, LINEAR, CLAMP), x: 0, y: 0, row: 0, g: HashMap::new(), dirty: false };
        let scr = tex2(RGBA8, 1280, 720, 5, LINMIP, LINEAR, CLAMP); g_tex_par(TEX2D, 0x84FE, 8); let scr2 = tex2(RGBA8, 1280, 720, 1, LINEAR, LINEAR, CLAMP); let fscr = g_fbo(); g_fbo_bind(FB, fscr); g_fbo_tex(COLOR0, TEX2D, scr2, 0); let rscr = g_rbo(1, DEPTH24, 1280, 720); g_fbo_rbo(DEPTH_ATT, rscr); let fscrm = g_fbo(); g_fbo_bind(FB, fscrm); let q = g_rbo(4, RGBA8, 1280, 720); g_fbo_rbo(COLOR0, q); let q = g_rbo(4, DEPTH24, 1280, 720); g_fbo_rbo(DEPTH_ATT, q); let fscrm = if g_fbo_ok() == 0 { fscr } else { fscrm }; let fscr2 = g_fbo(); g_fbo_bind(FB, fscr2); g_fbo_tex(COLOR0, TEX2D, scr, 0);
        let white = texture(&[255; 4], 1, 1, true);
        let pvao = g_vao(); let pvb = g_buf(); let uvao = g_vao(); let uvb = g_buf(); g_vao_bind(uvao); g_buf_data(VBO, uvb, std::ptr::null(), 24, 1); g_attr(0, 2, F32, 0, 24, 0, 0); g_attr(1, 2, F32, 0, 24, 8, 0); g_attr(2, 4, U8, 1, 24, 16, 0); g_attr(3, 4, U8, 1, 24, 20, 0);
        g_vao_bind(pvao); g_buf_data(VBO, pvb, std::ptr::null(), 64, 1); for i in 0..4 { g_attr(i, 4, F32, 0, 64, i * 16, 1) }
        // sea surface: rings of growing cells around the player
        let mut b = Mb::new(); let xs: Vec<f32> = { let mut v = vec![0.]; let mut x = 0.; let mut s = 6.; while x < 26000. { x += s; if x > 90. { s *= 1.22 } v.push(x) } let mut n: Vec<f32> = v[1..].iter().rev().map(|x| -x).collect(); n.extend(v); n };
        let k = xs.len() as u32; for z in &xs { for x in &xs { b.vert(v3(*x, 0., *z), UP, v2(0., 0.)); } } for j in 0..k - 1 { for i in 0..k - 1 { let a = j * k + i; b.i.extend([a, a + k, a + k + 1, a, a + k + 1, a + 1]) } }
        f[0] = 0.;
        let mut g = Gfx { w: 0, h: 0, q, ms, f, frame: 2, models: vec![], fonts, lit: prog(litv, lit, a2c), ter: prog(litv, lit, "TERRAIN"), skn: prog(litv, lit, &format!("SKIN{a2c}")), dep: prog(litv, dep, "DEPTHONLY"), dsk: prog(litv, dep, "DEPTHONLY SKIN"), sky: prog(quad, include_str!("sh/sky.frag"), ""), far: prog(include_str!("sh/far.vert"), include_str!("sh/far.frag"), ""), wat: prog(include_str!("sh/water.vert"), include_str!("sh/water.frag"), ""), ssao: prog(quad, include_str!("sh/ssao.frag"), ""), blur: prog(quad, include_str!("sh/blur.frag"), ""), post: prog(quad, include_str!("sh/post.frag"), ""), part: prog(include_str!("sh/part.vert"), include_str!("sh/part.frag"), ""), ui: prog(include_str!("sh/ui.vert"), include_str!("sh/ui.frag"), ""), copy: prog(quad, include_str!("sh/copy.frag"), ""),
            ta, tn, tno, tvn, ts, shn, sfb, shm: [M4([0.; 16]); 3], sht: [0; 3], shsun: UP, shc: [O; 3], shcs: [UP; 3], ground: 0, wide: 0, height: 0, esja: 0, esja2: 0, st_map: vec![], hair: texture(&crate::face::hair_texture(512), 512, 512, false), white, fms: 0, rc: 0, rd: 0, fres: 0, tc: 0, td: 0, fao: [0; 4], tao: [0; 4], aoc: (ID, 0., 0), fbl: vec![], tbl: vec![], scr, fscr, fscrm, rscr, scr2, fscr2, ivb: g_buf(), pvao, pvb, uvao, uvb, evao, sea: upload(&b), pond: { let mut b = Mb::new(); b.quad(v3(-1., 0., 1.), v3(1., 0., 1.), v3(1., 0., -1.), v3(-1., 0., -1.)); upload(&b) }, farm: vec![], fare: Mesh::default(),
            env: Env { sun: v3(0.4, 0.5, 0.3).norm(), sunc: v3(2.6, 2.5, 2.3), day: 1., zen: v3(0.12, 0.25, 0.5), hor: v3(0.5, 0.6, 0.7), gnd: v3(0.1, 0.1, 0.1), fog: 0.0006, wet: 0., snow: 0., cloud: 0.4, wind: v3(0.7, 0.7, 0.3), night: 0., inside: v3(0.01, 0.01, 0.012), aurora: 0., cloudpos: v2(0., 0.), moon: UP, moonk: 0., snowline: 0.5 },
            cam: ID, fov: 1.2, vp: M4([0.; 16]), lights: vec![], torch: 0., st: vec![], terr: vec![], terw: vec![], inst: vec![], skins: vec![], gsk: vec![], glass: vec![], parts: vec![], waters: vec![], view: vec![], glow: vec![], uiv: vec![], scrv: vec![], scro: vec![], to_scr: false, over: false, p: Post::default(), holo: None, tris: 0, draws: 0, showsea: true, scr_on: false, skip: false, said: None, tick: 0, dbg: 0. };
        g.resize(w, h); g } }
    pub fn resize(&mut self, w: i32, h: i32) { if (w, h) == (self.w, self.h) { return } self.w = w; self.h = h; unsafe {
        for t in [self.tc, self.td, self.tao[0], self.tao[1], self.tao[2], self.tao[3]] { if t != 0 { g_tex_del(t) } } for t in &self.tbl { g_tex_del(t.0) } for r in [self.rc, self.rd] { if r != 0 { g_rbo_del(r) } }
        self.tc = tex2(R11G11B10, w, h, 1, LINEAR, LINEAR, CLAMP); self.td = tex2(DEPTH24, w, h, 1, NEAREST, NEAREST, CLAMP); if self.fres == 0 { self.fres = g_fbo(); self.fms = g_fbo(); self.fao = [g_fbo(), g_fbo(), g_fbo(), g_fbo()] }
        g_fbo_bind(FB, self.fres); g_fbo_tex(COLOR0, TEX2D, self.tc, 0); g_fbo_tex(DEPTH_ATT, TEX2D, self.td, 0); if g_fbo_ok() == 0 { log("framebuffer incomplete") }
        if self.ms > 1 { self.rc = g_rbo(self.ms, R11G11B10, w, h); self.rd = g_rbo(self.ms, DEPTH24, w, h); g_fbo_bind(FB, self.fms); g_fbo_rbo(COLOR0, self.rc); g_fbo_rbo(DEPTH_ATT, self.rd); if g_fbo_ok() == 0 { log("msaa framebuffer incomplete") } }
        for i in 0..4 { self.tao[i] = tex2(RGBA8, w / 2, h / 2, 1, LINEAR, LINEAR, CLAMP); g_fbo_bind(FB, self.fao[i]); g_fbo_tex(COLOR0, TEX2D, self.tao[i], 0) }
        self.tbl.clear(); let (mut a, mut b) = (w / 2, h / 2); for i in 0..6 { a = (a / 2).max(2); b = (b / 2).max(2); let t = tex2(R11G11B10, a, b, 1, LINEAR, LINEAR, CLAMP); if self.fbl.len() <= i { self.fbl.push(g_fbo()) } g_fbo_bind(FB, self.fbl[i]); g_fbo_tex(COLOR0, TEX2D, t, 0); self.tbl.push((t, a, b)) }
    } }
    pub fn vpm(&self) -> M4 { M4::persp(self.fov, self.w as f32 / self.h as f32, 0.14, 60000.) * M4::view(&self.cam) }
    fn set(&mut self, i: usize, v: V3, w: f32) { self.f[i * 4..i * 4 + 4].copy_from_slice(&[v.x, v.y, v.z, w]) }
    pub fn add(&mut self, m: u16, i: Inst) { let m = m as usize; if self.inst.len() <= m { self.inst.resize_with(m + 1, Vec::new) } self.inst[m].push(i) }
    unsafe fn plain(&self) { for i in 5..9 { g_attr_off(i) } g_attr4(5, 1., 0., 0., 0.); g_attr4(6, 0., 1., 0., 0.); g_attr4(7, 0., 0., 1., 0.); g_attr4(8, 0.5, 0.5, 0.5, 1.) }
    unsafe fn geo(&mut self, pass: Pass, pl: &[[f32; 4]; 6], t: f32) {
        let f = self.f; let fr = self.frame; let shadow = pass != Pass::Main; let units: &[(&'static str, i32)] = &UNITS;
        // terrain
        let ct = pl; let big = pass == Pass::Shadow(2);
        let sm = if let Pass::Shadow(i) = pass { Some(self.shm[i]) } else { None };
        if let Some(sm) = sm { self.dep.on(&f, fr, units); let l = self.dep.l("uSh"); g_um4(l, sm.0.as_ptr()) } else { self.lit.on(&f, fr, units); self.lit.v4("uO", [0.; 4]) }
        if !shadow { let o = self.cam.o; let k = |m: &Mesh| m.c.dist(o) - m.r; self.st.sort_by(|a, b| k(&a.0).total_cmp(&k(&b.0))) }
        for &(m, a, n) in &self.st { if !sphere_in(ct, m.c, m.r) { continue } g_vao_bind(m.vao); self.plain(); g_draw(TRI, n, a * 4); self.tris += n as u32 / 3; self.draws += 1 }
        // instances, one batch per model and level of detail
        let mut data: Vec<Inst> = vec![]; let mut bt: Vec<(Mesh, usize, usize)> = vec![]; let cam = self.cam.o; let smin = match pass { Pass::Shadow(0) => 0.02, Pass::Shadow(1) => 0.12, Pass::Shadow(_) => 0.5, _ => 0. };
        for (mi, l) in self.inst.iter().enumerate() { if l.is_empty() { continue } let md = &self.models[mi]; if md.r < smin || md.lod.is_empty() { continue } let nl = md.lod.len();
            for lv in 0..nl { let s = data.len(); for i in l { let p = i.pos(); let k = (i.r[0] * i.r[0] + i.r[4] * i.r[4] + i.r[8] * i.r[8]).sqrt(); let r = md.r * k.max(i.r[1].hypot(i.r[5]).hypot(i.r[9])); let l = (p - cam).len(); if md.far > 0. && l > md.far * k { continue } let d = l * t / r; /* what stands in a dark room throws no shadow in the sun that anyone sees from afar; and far away little things are lost in the gloom */ if match pass { Pass::Shadow(0) => false, Pass::Shadow(1) => i.t[3] < 0.55 && l > r + 14. || d > 60., Pass::Shadow(_) => i.t[3] < 0.55, _ => i.t[3] < 0.4 && d > 55. } { continue } let want = if big { nl - 1 } else if nl == 1 || d < 14. { 0 } else if nl == 2 || d < 40. { 1 } else { 2 }; if want == lv && sphere_in(ct, p, r) { data.push(*i) } } if data.len() > s { bt.push((md.lod[lv], s, data.len() - s)) } } }
        if !data.is_empty() { g_buf_data(VBO, self.ivb, bytes(&data).as_ptr(), bytes(&data).len(), 1); for (m, s, n) in bt { if m.vao == 0 { continue } g_vao_bind(m.vao); g_buf_bind(VBO, self.ivb); for k in 0..4 { g_attr(5 + k, 4, F32, 0, 64, s as i32 * 64 + k * 16, 1) } g_draw_inst(TRI, m.n, 0, n as i32); self.tris += (m.n * n as i32 / 3) as u32; self.draws += 1 } }
        // people and creatures
        let sk = std::mem::take(&mut self.skins); let p = if let Some(sm) = sm { self.dsk.on(&f, fr, units); let l = self.dsk.l("uSh"); g_um4(l, sm.0.as_ptr()); &mut self.dsk } else { self.skn.on(&f, fr, units); &mut self.skn };
        for s in &sk { if s.view && shadow || shadow && !s.shadow || !s.view && !sphere_in(ct, s.c, 1.8) { continue } if s.view || s.glow < 0. && !shadow { continue } skin_draw(p, s, shadow, self.white, &mut self.tris) } self.skins = sk;
        // the ground comes last: most of it is hidden by then, and hidden ground costs nothing
        if !shadow { self.ter.on(&f, fr, units); self.ter.v4("uO", [0.; 4]); for (k, l) in [std::mem::take(&mut self.terr), std::mem::take(&mut self.terw)].into_iter().enumerate() { if k == 1 { self.ter.v4("uO", [1., 0., 0., 0.]) } for (m, a, n) in l { g_vao_bind(m.vao); self.plain(); g_draw(TRI, n, a * 4); self.tris += n as u32 / 3; self.draws += 1 } } }
    }
    pub fn render(&mut self, time: f32) { if self.skip { self.gsk.clear(); self.uiv.clear(); self.scrv.clear(); self.scro.clear(); self.parts.clear(); self.glass.clear(); self.waters.clear(); self.view.clear(); self.glow.clear(); self.holo = None; for l in &mut self.inst { l.clear() } self.st.clear(); self.terr.clear(); self.terw.clear(); self.skins.clear(); self.lights.clear(); self.vp = self.vpm(); return } unsafe {
        self.frame += 1; self.tris = 0; self.draws = 0; let e = self.env.clone(); let asp = self.w as f32 / self.h as f32; self.vp = self.vpm(); let cam = self.cam; let tanf = (self.fov / 2.).tan();
        if self.fonts.dirty { g_tex_bind(4, TEX2D, self.fonts.tex); g_mip(TEX2D); self.fonts.dirty = false }
        self.set(0, cam.o, time); self.set(1, e.sun, e.day); self.set(2, e.sunc, 0.); self.set(3, e.zen, 0.); self.set(4, e.hor, 0.); self.set(5, e.gnd, 0.); self.f[24..28].copy_from_slice(&[e.fog, e.wet, e.snow, e.cloud]); self.set(7, e.wind, 0.); self.set(8, e.inside, e.night);
        self.set(9, cam.o + cam.x * -0.16 - cam.y * 0.12, self.torch); self.set(10, cam.z, self.dbg);
        if self.shsun.dot(e.sun) < 1. - 3e-7 || self.sht[0] == 0 { self.shsun = e.sun } let ssun = self.shsun; let sp = [10., 42., 220.]; self.set(11, v3(sp[0], sp[1], sp[2]), 0.);
        let mut redo = [false; 3]; for i in 0..3 { let age = self.frame - self.sht[i]; /* the wide maps wait until someone could tell: by age, or when the eye has moved far enough */ if self.sht[i] == 0 || i == 0 || age >= [1, 3, 12][i] || age > 1 && self.shc[i].dist(cam.o) > [0., 1.2, 8.][i] || self.shc[i].dist(cam.o) > [0., 4., 20.][i] || self.shcs[i].dot(ssun) < 0.99999 { self.shcs[i] = ssun; self.shc[i] = cam.o; redo[i] = true; self.sht[i] = self.frame;
            let r = sp[i] * 1.06; let l = T::look(O, -ssun); let c = cam.o; let tx = 2. * r / self.shn as f32; let (a, b) = ((c.dot(l.x) / tx).round() * tx, (c.dot(l.y) / tx).round() * tx); let c = l.x * a + l.y * b + l.z * c.dot(l.z); let bk = [60., 120., 260.][i];
            self.shm[i] = M4::ortho(r, r, 0., bk * 2.) * M4::view(&T { o: c - l.z * bk, ..l }) } let k = 12 + i * 4; let m = self.shm[i].0; self.f[k * 4..k * 4 + 16].copy_from_slice(&m) }
        self.lights.sort_by(|a, b| { let k = |l: &Light| (l.p.dist(cam.o) - l.r * 0.5) / (l.c.len() + 0.3).sqrt(); k(a).total_cmp(&k(b)) }); for i in 0..12 { let l = self.lights.get(i).copied().unwrap_or(Light { p: O, r: 0., c: O }); self.set(24 + i * 2, l.p, l.r); self.set(25 + i * 2, l.c, 0.) }
        let vp = self.vp.0; self.f[48 * 4..52 * 4].copy_from_slice(&vp); self.set(52, -cam.x * tanf * asp, 0.); self.set(53, cam.y * tanf, 0.); self.set(54, cam.z, 0.); self.set(55, v3(e.aurora, e.cloudpos.x, e.cloudpos.y), 0.); self.set(56, e.moon, e.moonk); self.set(57, v3(e.snowline, 0., 0.), 0.);
        for (u, tg, t) in [(0, TEX2DA, self.ta), (1, TEX2DA, self.tn), (3, TEX2D, self.ground), (13, TEX2D, self.wide), (4, TEX2D, self.fonts.tex), (8, TEX2D, self.hair), (10, TEX2D, self.tno), (12, TEX2D, self.tvn)] { g_tex_bind(u, tg, t) }
        self.screen(time, tanf);
        let f = self.f;
        // shadows
        unsafe { crate::gl::js_ui(6, 1) }
        g_on(DEPTH_TEST); g_on(CULL); g_cull(BACK); g_off(BLEND); g_tex_bind(2, TEX2DA, 0); g_depth(LEQUAL, 1); g_on(POFF); g_poff(1.6, 3.); g_view(0, 0, self.shn, self.shn);
        for i in 0..3 { if !redo[i] { continue } g_fbo_bind(FB, self.sfb[i]); g_clear(0x100, 0., 0., 0., 0.); if e.sunc.len() < 0.004 { continue } let mut pl = self.shm[i].planes(); pl[4] = [0., 0., 0., 1e9]; /* nothing is too near the sun to cast */ g_off(CULL); self.geo(Pass::Shadow(i), &pl, 1.); }
        g_off(POFF); g_tex_bind(2, TEX2DA, self.ts);
        // main
        unsafe { crate::gl::js_ui(6, 2) }
        let main = if self.ms > 1 { self.fms } else { self.fres }; g_fbo_bind(FB, main); g_view(0, 0, self.w, self.h); g_clear(0x4100, 0., 0., 0., 1.); g_on(CULL); if self.ms > 1 { g_on(A2C) } g_tex_bind(9, TEX2D, self.scr); g_off(CULL);
        let pl = self.vp.planes(); self.geo(Pass::Main, &pl, tanf);
        if !self.farm.is_empty() { self.far.on(&f, self.frame, &[("tE", 11), ("tNo", 10)]); g_tex_bind(11, TEX2D, self.esja); self.far.v4("uE", [-20480., -24000., 40960., 40960.]); for m in &self.farm { g_vao_bind(m.vao); g_draw(TRI, m.n, 0); self.tris += m.n as u32 / 3 } if self.fare.n > 0 { g_tex_bind(11, TEX2D, self.esja2); self.far.v4("uE", [-7000., -18500., 20480., 10240.]); g_vao_bind(self.fare.vao); g_draw(TRI, self.fare.n, 0); self.tris += self.fare.n as u32 / 3 } }
        g_off(A2C); g_vao_bind(self.evao); self.sky.on(&f, self.frame, &[("tNo", 10)]); g_depth(LEQUAL, 0); g_draw_arr(TRI, 0, 3);
        g_on(BLEND); g_blend(SRC_A, INV_SRC_A); self.wat.on(&f, self.frame, &[("tNo", 10), ("tH", 5)]); g_tex_bind(5, TEX2D, self.height);
        for w in std::mem::take(&mut self.waters) { self.wat.v4("uW", [w.rect[0], w.y, w.rect[1], w.rect[2]]); self.wat.v4("uC", w.col); let m = if let Some(m) = w.m { m } else if w.rect[2] > 0. { self.pond } else { self.sea }; g_vao_bind(m.vao); g_draw(TRI, m.n, 0); self.tris += m.n as u32 / 3 }
        self.lit.on(&f, self.frame, &UNITS); self.lit.v4("uO", [0.; 4]); for (m, a, n) in std::mem::take(&mut self.glass) { if !sphere_in(&pl, m.c, m.r) { continue } g_vao_bind(m.vao); self.plain(); g_draw(TRI, n, a * 4); self.draws += 1 }
        if !self.gsk.is_empty() { let fr = self.frame; self.skn.on(&f, fr, &UNITS); g_on(CULL); for s in std::mem::take(&mut self.gsk) { if sphere_in(&pl, s.c, 1.) { for f in [0x404, BACK] { g_cull(f); skin_draw(&mut self.skn, &s, false, self.white, &mut self.tris) } } } g_cull(BACK); g_off(CULL); self.lit.on(&f, fr, &UNITS); self.lit.v4("uO", [0.; 4]) }
        let gw = std::mem::take(&mut self.glow); if !gw.is_empty() { self.lit.v4("uO", [0., 1., 0., 0.]); g_depth(LEQUAL, 1); self.one(&gw); g_depth(LEQUAL, 0) }
        if !self.parts.is_empty() { let mut ps = std::mem::take(&mut self.parts); ps.sort_by(|a, b| b.p[..3].iter().zip(cam.o.a()).map(|(x, y)| (x - y) * (x - y)).sum::<f32>().total_cmp(&a.p[..3].iter().zip(cam.o.a()).map(|(x, y)| (x - y) * (x - y)).sum::<f32>())); g_blend(ONE, INV_SRC_A); self.part.on(&f, self.frame, &[("tNo", 10)]); g_vao_bind(self.pvao); g_buf_data(VBO, self.pvb, bytes(&ps).as_ptr(), bytes(&ps).len(), 1); g_draw_arr_inst(ps.len() as i32) }
        g_off(BLEND); g_depth(LEQUAL, 1);
        unsafe { crate::gl::js_ui(6, 3) }
        // the player's hands, gun and handheld, squeezed into the nearest slice of depth
        if !self.view.is_empty() || self.skins.iter().any(|s| s.view) {
            let co = self.cam.o; let mut vm = M4::persp(0.95, asp, 0.02, 12.) * M4::view(&T { o: O, ..self.cam }); /* drawn relative to the eye: far from the origin floats are too coarse */ for c in 0..4 { vm.0[c * 4 + 2] = (vm.0[c * 4 + 2] + vm.0[c * 4 + 3]) * 0.02 - vm.0[c * 4 + 3] } let mut g = f; g[48 * 4..52 * 4].copy_from_slice(&vm.0); g[58 * 4..58 * 4 + 3].copy_from_slice(&co.a()); let fr = self.frame | 0x4000_0000; if self.ms > 1 { g_on(A2C) }
            self.lit.on(&g, fr, &UNITS); self.lit.v4("uO", [0.; 4]); let mut v = std::mem::take(&mut self.view); for i in &mut v { i.1.r[3] -= co.x; i.1.r[7] -= co.y; i.1.r[11] -= co.z } self.one(&v); self.skn.on(&g, fr, &UNITS); let mut sk = std::mem::take(&mut self.skins); for s in sk.iter_mut().filter(|s| s.view) { for b in &mut s.bones { b.o = b.o - co } skin_draw(&mut self.skn, s, false, self.white, &mut self.tris) } self.skins = sk; g_off(A2C) }
        g_off(DEPTH_TEST); g_off(CULL);
        if self.ms > 1 { g_fbo_bind(FB_READ, self.fms); g_fbo_bind(FB_DRAW, self.fres); g_blit(self.w, self.h, self.w, self.h, 0x4100, NEAREST) }
        // ambient occlusion
        g_vao_bind(self.evao); g_view(0, 0, self.w / 2, self.h / 2); g_fbo_bind(FB, self.fao[1]); self.ssao.on(&f, self.frame, &[("tD", 12)]); g_tex_bind(12, TEX2D, self.td); self.ssao.v4("uP", [0.14, 60000., tanf * asp, tanf]); self.ssao.v4("uT", [(self.frame % 8) as f32, 0., 0., 0.]); g_draw_arr(TRI, 0, 3);
        g_fbo_bind(FB, self.fao[0]); self.blur.on(&f, self.frame, &[("tI", 13), ("tH", 14)]); let um = self.blur.l("uMode"); g_u1i(um, 0); g_tex_bind(13, TEX2D, self.tao[1]); g_draw_arr(TRI, 0, 3);
        // shade gathered over time: where each point was in the last picture, so that it does not flicker as one moves
        let (pc, pt, pf) = self.aoc; let old = pf + 1 == self.frame && pc.o.dist(cam.o) < 1.5 && pc.z.dot(cam.z) > 0.8; let now = 2 + (self.frame & 1) as usize; let d = cam.o - pc.o; let row = |a: V3, s: f32| [-cam.x.dot(a) * s, cam.y.dot(a) * s, -cam.z.dot(a) * s, d.dot(a) * s];
        g_u1i(um, 3); g_fbo_bind(FB, self.fao[now]); g_tex_bind(13, TEX2D, self.tao[0]); g_tex_bind(14, TEX2D, self.tao[5 - now]); self.blur.v4("uD", [tanf * asp, tanf, if old { 1. } else { 0. }, 0.]); self.blur.v4("uR0", row(pc.x, -1. / (pt * asp))); self.blur.v4("uR1", row(pc.y, 1. / pt)); self.blur.v4("uR2", row(pc.z, 1.)); g_draw_arr(TRI, 0, 3); self.aoc = (cam, tanf, self.frame);
        // bloom
        g_u1i(um, 1); let mut src = self.tc; for i in 0..6 { self.blur.v4("uD", [if i == 0 { 1.0 } else { 0. }, if i == 0 { 1. } else { 0. }, 0., 0.]); g_fbo_bind(FB, self.fbl[i]); g_view(0, 0, self.tbl[i].1, self.tbl[i].2); g_tex_bind(13, TEX2D, src); g_draw_arr(TRI, 0, 3); src = self.tbl[i].0 }
        g_u1i(um, 2); g_on(BLEND); g_blend(ONE, ONE); for i in (0..5).rev() { g_fbo_bind(FB, self.fbl[i]); g_view(0, 0, self.tbl[i].1, self.tbl[i].2); g_tex_bind(13, TEX2D, self.tbl[i + 1].0); g_draw_arr(TRI, 0, 3) } g_off(BLEND);
        g_fbo_bind(FB, 0); g_view(0, 0, self.w, self.h); self.post.on(&f, self.frame, &[("tC", 12), ("tAO", 13), ("tB", 14)]); g_tex_bind(12, TEX2D, self.tc); g_tex_bind(13, TEX2D, self.tao[now]); g_tex_bind(14, TEX2D, self.tbl[0].0);
        let p = &self.p; let (a, b, c) = ([p.expo, p.blur, p.hurt, p.fade], [p.rad, p.desat, p.vig, p.drunk], [p.tint.x, p.tint.y, p.tint.z, 0.]); self.post.v4("uA", a); self.post.v4("uB", b); self.post.v4("uC2", c); g_draw_arr(TRI, 0, 3);
        let u = std::mem::take(&mut self.uiv); self.draw_ui(&u, self.w as f32, self.h as f32, -1.);
        unsafe { crate::gl::js_ui(6, 4) }
        for l in &mut self.inst { l.clear() } self.st.clear(); self.terr.clear(); self.terw.clear(); self.skins.clear(); self.lights.clear(); g_vao_bind(0);
    } }
    unsafe fn one(&mut self, v: &[(u16, Inst)]) { if v.is_empty() { return } let d: Vec<Inst> = v.iter().map(|x| x.1).collect(); g_buf_data(VBO, self.ivb, bytes(&d).as_ptr(), bytes(&d).len(), 1); for (i, (m, _)) in v.iter().enumerate() { let me = self.models[*m as usize].lod.first().copied().unwrap_or_default(); if me.vao == 0 { continue } g_vao_bind(me.vao); g_buf_bind(VBO, self.ivb); for k in 0..4 { g_attr(5 + k, 4, F32, 0, 64, i as i32 * 64 + k * 16, 1) } g_draw_inst(TRI, me.n, 0, 1); self.draws += 1 } }
    /// draws the handheld / CRT picture into its own texture
    unsafe fn screen(&mut self, _time: f32, _t: f32) {
        if self.scrv.is_empty() && self.holo.is_none() { self.scr_on = false; return } self.scr_on = true;
        g_fbo_bind(FB, self.fscrm); g_view(0, 0, 1280, 720); g_on(DEPTH_TEST); g_depth(LEQUAL, 1); g_clear(0x4100, 0.012, 0.03, 0.024, 1.); g_off(DEPTH_TEST); let u = std::mem::take(&mut self.scrv); self.draw_ui(&u, 1280., 720., 1.);
        if let Some(h) = self.holo.take() { g_on(DEPTH_TEST); g_off(CULL); let mut f = self.f; f[6 * 4] = 0.; let fr = self.frame | 0x2000_0000;
            let (rect, cam, fov, far) = match &h { Holo::Item { rect, .. } => (*rect, ID, 0.5, 20.), Holo::Map { cam, fov, rect, .. } => (*rect, *cam, *fov, 20000.) };
            g_view(rect[0] as i32, 720 - (rect[1] + rect[3]) as i32, rect[2] as i32, rect[3] as i32); let vp = M4::persp(fov, rect[2] / rect[3], if far > 100. { (cam.o.y * 0.2).clamp(20., 300.) } else { 0.05 }, far) * M4::view(&cam); f[48 * 4..52 * 4].copy_from_slice(&vp.0); f[0] = cam.o.x; f[1] = cam.o.y; f[2] = cam.o.z; f[9 * 4 + 3] = 0.;
            f[52 * 4..52 * 4 + 3].copy_from_slice(&(-cam.x).a()); f[53 * 4..53 * 4 + 3].copy_from_slice(&cam.y.a());
            g_on(BLEND); g_blend(ONE, INV_SRC_A); self.lit.on(&f, fr, &UNITS); g_tex_bind(9, TEX2D, 0); self.lit.v4("uO", [0., 0., if far > 100. { 2. } else { 1. }, 0.]);
            match h { Holo::Item { model, t, .. } => self.one(&[(model, Inst::new(&t, [1.; 3], 1.))]), Holo::Map { .. } => { g_cull(BACK); g_tex_bind(13, TEX2D, self.wide); let pl = vp.planes(); for &(m, a, n) in &self.st_map { if sphere_in(&pl, m.c, m.r) { g_vao_bind(m.vao); self.plain(); if a > 0 { g_on(CULL) } else { g_off(CULL) } self.lit.v4("uO", [0., 0., 2. + a as f32, 0.]); g_draw(TRI, n, 0); if a > 0 { /* the insides of walls too, a hair behind, so that two walls in one plane never quarrel */ g_cull(FRONT); g_on(POFF); g_poff(2., 8.); g_draw(TRI, n, 0); g_off(POFF); g_cull(BACK) } } } g_off(CULL); } } g_off(BLEND) }
        g_off(DEPTH_TEST); if !self.scro.is_empty() { let u = std::mem::take(&mut self.scro); g_view(0, 0, 1280, 720); self.draw_ui(&u, 1280., 720., 1.) }
        g_off(DEPTH_TEST); if self.fscrm != self.fscr { g_fbo_bind(FB_READ, self.fscrm); g_fbo_bind(FB_DRAW, self.fscr); g_blit(1280, 720, 1280, 720, 0x4000, NEAREST) } g_vao_bind(self.evao); g_fbo_bind(FB, self.fscr2); g_view(0, 0, 1280, 720); let f = self.f; self.copy.on(&f, self.frame, &[("tI", 13)]); g_tex_bind(9, TEX2D, 0); g_tex_bind(13, TEX2D, self.scr2); self.copy.v4("uD", [1., 360., 0., 0.]); g_draw_arr(TRI, 0, 3); g_tex_bind(9, TEX2D, self.scr); g_mip(TEX2D);
    }
    unsafe fn draw_ui(&mut self, u: &[Uv], w: f32, h: f32, flip: f32) { if u.is_empty() { return } let f = self.f; g_vao_bind(self.uvao); g_buf_data(VBO, self.uvb, bytes(u).as_ptr(), bytes(u).len(), 1); self.ui.on(&f, self.frame, &[("tT", 4), ("tX", 14)]); self.ui.v4("uS", [w, h, -flip.abs(), 0.]); if self.fonts.dirty { g_tex_bind(4, TEX2D, self.fonts.tex); g_mip(TEX2D); self.fonts.dirty = false } g_tex_bind(4, TEX2D, self.fonts.tex); g_on(BLEND); g_blend(ONE, INV_SRC_A); g_draw_arr(TRI, 0, u.len() as i32); g_off(BLEND); self.draws += 1 }
    // ---- 2D
    fn push(&mut self, p: [[f32; 2]; 4], u: [[f32; 2]; 4], c: [u8; 4], k: [u8; 4]) { let l = if self.over { &mut self.scro } else if self.to_scr { &mut self.scrv } else { &mut self.uiv }; for i in [0, 1, 2, 0, 2, 3] { l.push(Uv { p: p[i], u: u[i], c, k }) } }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32, a: f32) { let [r, g, b] = rgb(c); self.push([[x, y], [x + w, y], [x + w, y + h], [x, y + h]], [[0.; 2]; 4], [r, g, b, (a * 255.) as u8], [0; 4]) }
    pub fn frame_(&mut self, x: f32, y: f32, w: f32, h: f32, t: f32, c: u32, a: f32) { self.rect(x, y, w, t, c, a); self.rect(x, y + h - t, w, t, c, a); self.rect(x, y + t, t, h - 2. * t, c, a); self.rect(x + w - t, y + t, t, h - 2. * t, c, a) }
    /// filled circle or ring (inner 0..1)
    pub fn disc(&mut self, x: f32, y: f32, r: f32, inner: f32, c: u32, a: f32) { let [q, g, b] = rgb(c); self.push([[x - r, y - r], [x + r, y - r], [x + r, y + r], [x - r, y + r]], [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]], [q, g, b, (a * 255.) as u8], [2, (inner * 255.) as u8, 0, 0]) }
    pub fn line(&mut self, a: V2, b: V2, t: f32, c: u32, al: f32) { let n = (b - a).norm().perp() * (t / 2.); let [q, g, bb] = rgb(c); self.push([[a.x + n.x, a.y + n.y], [b.x + n.x, b.y + n.y], [b.x - n.x, b.y - n.y], [a.x - n.x, a.y - n.y]], [[0.; 2]; 4], [q, g, bb, (al * 255.) as u8], [0; 4]) }
    pub fn poly(&mut self, p: [V2; 4], c: u32, al: f32) { let [q, g, b] = rgb(c); self.push(p.map(|p| [p.x, p.y]), [[0.; 2]; 4], [q, g, b, (al * 255.) as u8], [0; 4]) }
    fn glyph(&mut self, font: u8, sz: f32, c: char) -> (Glyph, f32) {
        let b = if sz > 50. { 1 } else { 0 }; let px = [40, 104][b as usize]; if let Some(g) = self.fonts.g.get(&(font, b, c)) { return (*g, sz / px as f32) }
        let mut bm = vec![0u8; (px * px * 4) as usize]; let mut m = [0f32; 5]; unsafe { js_glyph(font as i32, c as u32, px, bm.as_mut_ptr(), m.as_mut_ptr()) }; let (w, h) = (m[3] as i32, m[4] as i32); let f = &mut self.fonts; let pad = 3;
        if f.x + w + pad * 2 > 2048 { f.x = 0; f.y += f.row; f.row = 0 } if f.y + h + pad * 2 > 2048 { f.g.clear(); f.x = 0; f.y = 0; f.row = 0 }
        let (x, y) = (f.x + pad, f.y + pad); if w > 0 && h > 0 { unsafe { g_tex_bind(4, TEX2D, f.tex); g_tex_sub(TEX2D, 0, x, y, 0, w, h, RED, U8, bm.as_ptr(), (w * h) as usize) } f.dirty = true; f.x += w + pad * 2; f.row = f.row.max(h + pad * 2) }
        let g = Glyph { u: [x as f32 / 2048., y as f32 / 2048., (x + w) as f32 / 2048., (y + h) as f32 / 2048.], o: [m[1], m[2]], s: [w as f32, h as f32], adv: m[0] }; f.g.insert((font, b, c), g); (g, sz / px as f32)
    }
    pub fn width(&mut self, font: u8, sz: f32, s: &str) -> f32 { s.chars().map(|c| { let (g, k) = self.glyph(font, sz, c); g.adv * k }).sum() }
    /// text with its baseline at y; returns the end x
    pub fn text(&mut self, font: u8, sz: f32, x: f32, y: f32, s: &str, c: u32, a: f32) -> f32 { let tk = self.tick; if a > 0.2 && let Some(l) = &mut self.said { if let Some(q) = l.iter_mut().find(|q| q.0 == s) { q.1 = tk } else { l.push((s.to_string(), tk)) } } let [r, g, b] = rgb(c); let mut x = x; for ch in s.chars() { let (q, k) = self.glyph(font, sz, ch); if q.s[0] > 1. { let (x0, y0) = (x + q.o[0] * k, y + q.o[1] * k); let (x1, y1) = (x0 + q.s[0] * k, y0 + q.s[1] * k); let u = q.u; self.push([[x0, y0], [x1, y0], [x1, y1], [x0, y1]], [[u[0], u[1]], [u[2], u[1]], [u[2], u[3]], [u[0], u[3]]], [r, g, b, (a * 255.) as u8], [1, 0, 0, 0]) } x += q.adv * k } x }
    pub fn textc(&mut self, font: u8, sz: f32, x: f32, y: f32, s: &str, c: u32, a: f32) { let w = self.width(font, sz, s); self.text(font, sz, x - w / 2., y, s, c, a); }
    pub fn wrap(&mut self, font: u8, sz: f32, w: f32, s: &str) -> Vec<String> { let mut o = vec![]; for para in s.split('\n') { let mut l = String::new(); let mut lw = 0.; for word in para.split(' ') { let ww = self.width(font, sz, word); let sp = self.width(font, sz, " "); if !l.is_empty() && lw + sp + ww > w { o.push(std::mem::take(&mut l)); lw = 0. } if !l.is_empty() { l.push(' '); lw += sp } l += word; lw += ww } o.push(l) } o }
    /// text as geometry for signs and wall writing: centred on the origin of `b`, facing +z
    pub fn text3(&mut self, b: &mut Mb, font: u8, h: f32, s: &str) -> f32 { let sz = 90.; let w = self.width(font, sz, s); let k = h / sz; let mut x = -w / 2.; for ch in s.chars() { let (q, z) = self.glyph(font, sz, ch); if q.s[0] > 1. { let (x0, y0) = ((x + q.o[0] * z) * k, -(q.o[1] * z) * k - h * 0.35); let (x1, y1) = (x0 + q.s[0] * z * k, y0 - q.s[1] * z * k); let u = q.u; b.quad_uv([v3(x0, y1, 0.), v3(x1, y1, 0.), v3(x1, y0, 0.), v3(x0, y0, 0.)], [v2(u[0], u[3]), v2(u[2], u[3]), v2(u[2], u[1]), v2(u[0], u[1])]) } x += q.adv * z } w * k }
    pub fn project(&self, p: V3) -> Option<V2> { let q = self.vp.p(p); if q[3] <= 0.05 { None } else { Some(v2((q[0] / q[3] * 0.5 + 0.5) * self.w as f32, (0.5 - q[1] / q[3] * 0.5) * self.h as f32)) } }
}
unsafe fn g_draw_arr_inst(n: i32) { g_draw_inst(-5, 4, 0, n) }
unsafe fn skin_draw(p: &mut Prog, s: &Skin, shadow: bool, white: i32, tris: &mut u32) {
    let mut b = [0f32; 108 * 4]; for (i, t) in s.bones.iter().take(36).enumerate() { b[i * 12..i * 12 + 12].copy_from_slice(&t.rows()) } let l = p.l("B"); g_u4fv(l, b.as_ptr(), s.bones.len().min(36) * 3); let l = p.l("HD"); g_u4fv(l, s.hd.as_ptr(), 4);
    if !shadow { p.v4("uO", [0., s.glow, 0., if s.tex.is_some() { 1. } else { 0. }]); let t = s.tex.unwrap_or([white; 3]); for i in 0..3 { g_tex_bind(5 + i as i32, TEX2D, t[i]) } }
    for m in &s.parts { if m.vao == 0 { continue } g_vao_bind(m.vao); for i in 5..9 { g_attr_off(i) } g_attr4(5, 1., 0., 0., 0.); g_attr4(6, 0., 1., 0., 0.); g_attr4(7, 0., 0., 1., 0.); g_attr4(8, s.tint[0] / 2., s.tint[1] / 2., s.tint[2] / 2., s.sky); g_draw(TRI, m.n, 0); *tris += m.n as u32 / 3 }
}
