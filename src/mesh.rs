//! Mesh builder. All models in the game are written with these few primitives.
use crate::m::*;
#[repr(C)] #[derive(Clone, Copy, Debug, Default)]
pub struct Vx { pub p: [f32; 3], pub n: [i8; 4], pub c: [u8; 4], pub uv: [i16; 2], pub b: [u8; 4] }
/// Texture layers (0..32) and special surfaces (40..)
#[allow(non_upper_case_globals)] pub mod mat {
    pub const CONC: u8 = 0; pub const PLASTER: u8 = 1; pub const CORR: u8 = 2; pub const ASPH: u8 = 3; pub const GRASS: u8 = 4; pub const DIRT: u8 = 5; pub const GRAVEL: u8 = 6; pub const WOOD: u8 = 7; pub const RUST: u8 = 8; pub const METAL: u8 = 9; pub const BRICK: u8 = 10; pub const CARPET: u8 = 11; pub const LINO: u8 = 12; pub const WALLP: u8 = 13; pub const CLOTH: u8 = 14; pub const LEATHER: u8 = 15; pub const ROCK: u8 = 16; pub const BARK: u8 = 17; pub const PAPER: u8 = 18; pub const PLASTIC: u8 = 19; pub const SKIN: u8 = 20; pub const FLESH: u8 = 21; pub const RUBBLE: u8 = 22; pub const BROKEN: u8 = 23; pub const TILE: u8 = 24; pub const FUR: u8 = 25; pub const CHITIN: u8 = 26; pub const TAR: u8 = 27; pub const LEAF: u8 = 28; pub const GCARD: u8 = 29; pub const NEEDLE: u8 = 30; pub const GRIME: u8 = 31;
    pub const STEIN: u8 = 33; pub const EMIT: u8 = 40; pub const TEXT: u8 = 41; pub const SCREEN: u8 = 42; pub const GLASS: u8 = 43; pub const HEAD: u8 = 44; pub const HAIR: u8 = 45; pub const EYE: u8 = 46; pub const CHROME: u8 = 47; pub const HOLO: u8 = 48; pub const PLAIN: u8 = 49; pub const TEXTGLOW: u8 = 50;
}
pub const N3: u32 = 0x808080;
#[derive(Clone, Default)]
pub struct Mb { pub v: Vec<Vx>, pub i: Vec<u32>, pub t: T, pub c: [u8; 4], pub sky: f32, pub b: [u8; 4] }
pub fn rgb(c: u32) -> [u8; 3] { [(c >> 16) as u8, (c >> 8) as u8, c as u8] }
pub fn shade(c: u32, k: f32) -> u32 { let [r, g, b] = rgb(c).map(|x| (x as f32 * k).clamp(0., 255.) as u32); r << 16 | g << 8 | b }
pub fn mixc(a: u32, b: u32, t: f32) -> u32 { let (a, b) = (rgb(a), rgb(b)); let f = |i: usize| lerp(a[i] as f32, b[i] as f32, t) as u32; f(0) << 16 | f(1) << 8 | f(2) }
impl Mb {
    pub fn new() -> Mb { Mb { c: [128, 128, 128, 0], sky: 1., ..Default::default() } }
    /// set colour (0x808080 = the texture as it is) and material
    pub fn m(&mut self, col: u32, mat: u8) { let [r, g, b] = rgb(col); self.c = [r, g, b, mat] }
    pub fn at(&mut self, t: T) -> &mut Mb { self.t = t; self }
    pub fn with(&mut self, t: T, f: impl FnOnce(&mut Mb)) { let o = self.t; self.t = o * t; f(self); self.t = o; }
    pub fn vert(&mut self, p: V3, n: V3, uv: V2) -> u32 {
        let n = self.t.d(n).norm() * 127.; let s = if self.c[3] >= 41 && self.c[3] != mat::CHROME && self.c[3] != mat::PLAIN && self.c[3] != mat::GLASS { 32767. } else { 128. };
        self.v.push(Vx { p: self.t.p(p).a(), n: [n.x as i8, n.y as i8, n.z as i8, (self.sky * 127.) as i8], c: self.c, uv: [(uv.x * s) as i16, (uv.y * s) as i16], b: self.b }); self.v.len() as u32 - 1
    }
    pub fn tri(&mut self, a: u32, b: u32, c: u32) { self.i.extend([a, b, c]) }
    /// texture coordinates are stored in 16 bits: keep them near zero, moved by a whole number of repeats
    fn near<const N: usize>(uv: [V2; N]) -> [V2; N] { let o = v2((uv[0].x / 120.).floor() * 120., (uv[0].y / 120.).floor() * 120.); uv.map(|q| q - o) }
    pub fn quad_uv(&mut self, p: [V3; 4], uv: [V2; 4]) { let uv = if self.c[3] < 41 { Self::near(uv) } else { uv }; let n = (p[2] - p[0]).cross(p[3] - p[1]); let a = self.vert(p[0], n, uv[0]); for k in 1..4 { self.vert(p[k], n, uv[k]); } self.i.extend([a, a + 1, a + 2, a, a + 2, a + 3]) }
    /// counter-clockwise quad, texture mapped in metres
    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3) {
        let n = (c - a).cross(d - b).norm(); let (tx, ty) = if n.y.abs() > 0.9 { (v3(1., 0., 0.), v3(0., 0., 1.)) } else { let t = UP.cross(n).norm(); (t, n.cross(t)) };
        self.quad_uv([a, b, c, d], [a, b, c, d].map(|p| v2(p.dot(tx), -p.dot(ty))))
    }
    pub fn quad2(&mut self, a: V3, b: V3, c: V3, d: V3) { self.quad(a, b, c, d); self.quad(d, c, b, a) }
    pub fn tri3(&mut self, a: V3, b: V3, c: V3) {
        let n = (b - a).cross(c - a).norm(); let (tx, ty) = if n.y.abs() > 0.9 { (v3(1., 0., 0.), v3(0., 0., 1.)) } else { let t = UP.cross(n).norm(); (t, n.cross(t)) };
        let uv = Self::near([a, b, c].map(|p| v2(p.dot(tx), -p.dot(ty)))); let i = self.vert(a, n, uv[0]); self.vert(b, n, uv[1]); self.vert(c, n, uv[2]); self.tri(i, i + 1, i + 2)
    }
    /// box from min to max corner; `skip` bits leave out -x +x -y +y -z +z
    pub fn boxs(&mut self, a: V3, b: V3, skip: u8) {
        let p = |x: u8, y: u8, z: u8| v3(if x == 0 { a.x } else { b.x }, if y == 0 { a.y } else { b.y }, if z == 0 { a.z } else { b.z });
        if skip & 1 == 0 { self.quad(p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)) } if skip & 2 == 0 { self.quad(p(1, 0, 1), p(1, 0, 0), p(1, 1, 0), p(1, 1, 1)) }
        if skip & 4 == 0 { self.quad(p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)) } if skip & 8 == 0 { self.quad(p(0, 1, 1), p(1, 1, 1), p(1, 1, 0), p(0, 1, 0)) }
        if skip & 16 == 0 { self.quad(p(1, 0, 0), p(0, 0, 0), p(0, 1, 0), p(1, 1, 0)) } if skip & 32 == 0 { self.quad(p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)) }
    }
    pub fn bx(&mut self, a: V3, b: V3) { self.boxs(a, b, 0) }
    /// box by centre and full size
    pub fn cb(&mut self, c: V3, s: V3) { self.boxs(c - s / 2., c + s / 2., 0) }
    /// box with chamfered edges, soft looking: c centre, s size, r chamfer
    pub fn rbox(&mut self, c: V3, s: V3, r: f32) {
        let h = s / 2.; let r = r.min(h.x).min(h.y).min(h.z); let n = self.v.len() as u32; let k = h - v3(r, r, r);
        // 24 vertices: each corner three times, once per axis, with smooth normals
        for i in 0..8 { let g = v3(if i & 1 == 0 { -1. } else { 1. }, if i & 2 == 0 { -1. } else { 1. }, if i & 4 == 0 { -1. } else { 1. });
            for a in 0..3 { let e = [v3(1., 0., 0.), UP, v3(0., 0., 1.)][a]; let p = c + k.mul(g) + e.mul(g) * r; let nn = e.mul(g) * 1.6 + g * 0.35; let uv = match a { 0 => v2(p.z, -p.y), 1 => v2(p.x, p.z), _ => v2(p.x, -p.y) }; self.vert(p, nn, uv); } }
        let id = |x: u32, y: u32, z: u32, a: u32| n + (x + y * 2 + z * 4) * 3 + a;
        let ix = &mut self.i; fn q(i: &mut Vec<u32>, a: u32, b: u32, c: u32, d: u32, flip: bool) { if flip { i.extend([a, c, b, a, d, c]) } else { i.extend([a, b, c, a, c, d]) } }
        for s in 0..2u32 { let f = s == 0; q(ix, id(s, 0, 0, 0), id(s, 1, 0, 0), id(s, 1, 1, 0), id(s, 0, 1, 0), f); q(ix, id(0, s, 0, 1), id(0, s, 1, 1), id(1, s, 1, 1), id(1, s, 0, 1), f); q(ix, id(0, 0, s, 2), id(1, 0, s, 2), id(1, 1, s, 2), id(0, 1, s, 2), f) }
        for s in 0..2u32 { for t in 0..2u32 { let f = s == t; q(ix, id(s, t, 0, 0), id(s, t, 0, 1), id(s, t, 1, 1), id(s, t, 1, 0), !f); q(ix, id(s, 0, t, 0), id(s, 0, t, 2), id(s, 1, t, 2), id(s, 1, t, 0), f); q(ix, id(0, s, t, 1), id(0, s, t, 2), id(1, s, t, 2), id(1, s, t, 1), !f);
            for u in 0..2u32 { let (a, b, c) = (id(s, t, u, 0), id(s, t, u, 1), id(s, t, u, 2)); if (s + t + u) % 2 == 1 { ix.extend([a, b, c]) } else { ix.extend([a, c, b]) } } } }
    }
    /// tapered cylinder from a to b
    pub fn cyl(&mut self, a: V3, b: V3, r0: f32, r1: f32, n: u32) { self.tube(&[(a, r0), (b, r1)], n, true) }
    /// round tube through points with radii
    pub fn tube(&mut self, p: &[(V3, f32)], n: u32, caps: bool) {
        let mut fr = T::along(p[0].0, p[1].0 - p[0].0); let st = self.v.len() as u32; let mut l = 0.; let rm = p.iter().fold(0f32, |a, q| a.max(q.1)); let ur = (rm * TAU * 1.).max(0.05);
        for k in 0..p.len() {
            let d = if k == 0 { p[1].0 - p[0].0 } else if k + 1 == p.len() { p[k].0 - p[k - 1].0 } else { p[k + 1].0 - p[k - 1].0 }.norm(); if k > 0 { l += p[k].0.dist(p[k - 1].0) }
            let x = (fr.x - d * fr.x.dot(d)).norm(); fr = T { x, y: d, z: x.cross(d), o: p[k].0 };
            let sl = if k + 1 < p.len() { (p[k].1 - p[k + 1].1) / p[k].0.dist(p[k + 1].0).max(1e-4) } else { (p[k - 1].1 - p[k].1) / p[k].0.dist(p[k - 1].0).max(1e-4) };
            for i in 0..=n { let a = i as f32 / n as f32 * TAU; let e = fr.x * a.cos() - fr.z * a.sin(); self.vert(p[k].0 + e * p[k].1, e + d * sl, v2(i as f32 / n as f32 * ur, -l)); }
        }
        for k in 0..p.len() as u32 - 1 { for i in 0..n { let a = st + k * (n + 1) + i; let b = a + n + 1; self.i.extend([a, b + 1, b, a, a + 1, b + 1]) } }
        if caps { for (k, s) in [(0, -1.), (p.len() - 1, 1.)] { if p[k].1 < 0.002 { continue } let d = if k == 0 { p[1].0 - p[0].0 } else { p[k].0 - p[k - 1].0 }.norm() * s; let f = T::along(p[k].0, d); let c = self.vert(p[k].0, d, v2(0., 0.)); for i in 0..=n { let a = i as f32 / n as f32 * TAU; let e = f.x * a.cos() - f.z * a.sin(); self.vert(p[k].0 + e * p[k].1, d, v2(a.cos(), a.sin()) * p[k].1); } for i in 0..n { self.tri(c, c + 1 + i, c + 2 + i) } } }
    }
    /// surface of revolution about y: (radius, height) from bottom to top
    pub fn lathe(&mut self, c: V3, p: &[(f32, f32)], n: u32) {
        let st = self.v.len() as u32; let mut l = 0.;
        for k in 0..p.len() { if k > 0 { l += v2(p[k].0 - p[k - 1].0, p[k].1 - p[k - 1].1).len() } let (a, b) = (p[k.saturating_sub(1)], p[(k + 1).min(p.len() - 1)]); let nn = v2(b.1 - a.1, a.0 - b.0).norm();
            for i in 0..=n { let t = i as f32 / n as f32 * TAU; let (s, co) = t.sin_cos(); self.vert(c + v3(co * p[k].0, p[k].1, -s * p[k].0), v3(co * nn.x, nn.y, -s * nn.x), v2(t * p[k].0.max(0.05), -l)); } }
        for k in 0..p.len() as u32 - 1 { for i in 0..n { let a = st + k * (n + 1) + i; let b = a + n + 1; self.i.extend([a, b + 1, b, a, a + 1, b + 1]) } }
    }
    /// ellipsoid, optionally lumpy
    pub fn ball(&mut self, c: V3, r: V3, n: u32, lump: f32, seed: f32) {
        let st = self.v.len() as u32; let h = n / 2 + 1;
        for j in 0..=h { let ph = j as f32 / h as f32 * PI; for i in 0..=n { let t = i as f32 / n as f32 * TAU; let d = v3(ph.sin() * t.cos(), -ph.cos(), -ph.sin() * t.sin()); let k = 1. + if lump > 0. { noise3(d * 1.7 + v3(seed, seed * 1.3, 0.)) * lump + noise3(d * 4.1 + v3(seed, 0., 9.)) * lump * 0.4 } else { 0. }; self.vert(c + d.mul(r) * k, v3(d.x / r.x, d.y / r.y, d.z / r.z), v2(t * (r.x + r.z) * 0.5, -ph * r.y)); } }
        for j in 0..h { for i in 0..n { let a = st + j * (n + 1) + i; let b = a + n + 1; self.i.extend([a, b + 1, b, a, a + 1, b + 1]) } }
        if lump > 0. { self.renorm(st) }
    }
    /// recompute smooth normals from vertex `st`, welding equal positions
    pub fn renorm(&mut self, st: u32) {
        use std::collections::HashMap; let mut acc: HashMap<[i32; 3], V3> = HashMap::new(); let key = |p: [f32; 3]| p.map(|x| (x * 2000.).round() as i32);
        for t in self.i.chunks(3) { if t[0] < st { continue } let [a, b, c] = [0, 1, 2].map(|k| a3(self.v[t[k] as usize].p)); let n = (b - a).cross(c - a); for p in [a, b, c] { let e = acc.entry(key(p.a())).or_default(); *e += n } }
        for v in &mut self.v[st as usize..] { if let Some(n) = acc.get(&key(v.p)) { let n = n.norm() * 127.; v.n[0] = n.x as i8; v.n[1] = n.y as i8; v.n[2] = n.z as i8 } }
    }
    /// flat-shaded broken lump (concrete chunk, stone)
    pub fn chunk(&mut self, c: V3, s: V3, seed: u32, jag: f32) {
        let r = Rng::new(seed); let mut p = [O; 8]; for (i, q) in p.iter_mut().enumerate() { *q = c + v3(if i & 1 == 0 { -1. } else { 1. } * (1. - r.f() * jag), if i & 2 == 0 { -1. } else { 1. } * (1. - r.f() * jag), if i & 4 == 0 { -1. } else { 1. } * (1. - r.f() * jag)).mul(s) / 2. }
        for f in [[0, 4, 6, 2], [5, 1, 3, 7], [0, 1, 5, 4], [6, 7, 3, 2], [1, 0, 2, 3], [4, 5, 7, 6]] { let [a, b, c, d] = f.map(|i| p[i]); self.tri3(a, b, c); self.tri3(a, c, d) }
    }
    /// extruded polygon (counter-clockwise from above in x,-z sense is handled), y0..y1
    pub fn prism(&mut self, r: &[V2], y0: f32, y1: f32) {
        let mut r = r.to_vec(); if poly_area(&r) < 0. { r.reverse() } let n = r.len();
        for i in 0..n { let (a, b) = (r[i], r[(i + 1) % n]); self.quad(b.y(y0), a.y(y0), a.y(y1), b.y(y1)) }
        for [a, b, c] in ear_clip(&r) { self.tri3(r[a].y(y1), r[c].y(y1), r[b].y(y1)); self.tri3(r[a].y(y0), r[b].y(y0), r[c].y(y0)) }
    }
    pub fn add(&mut self, o: &Mb, t: T) { let n = self.v.len() as u32; let t = self.t * t; for v in &o.v { let p = t.p(a3(v.p)); let k = t.d(v3(v.n[0] as f32, v.n[1] as f32, v.n[2] as f32)).norm() * 127.; self.v.push(Vx { p: p.a(), n: [k.x as i8, k.y as i8, k.z as i8, (v.n[3] as f32 * self.sky) as i8], ..*v }) } self.i.extend(o.i.iter().map(|i| i + n)) }
    pub fn radius(&self) -> f32 { self.v.iter().map(|v| a3(v.p).len2()).fold(0., f32::max).sqrt() }
    pub fn bounds(&self) -> (V3, V3) { let mut a = v3(1e9, 1e9, 1e9); let mut b = -a; for v in &self.v { a = a.min(a3(v.p)); b = b.max(a3(v.p)) } (a, b) }
}
