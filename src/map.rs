//! The city as data: loading, ground heights, surface raster, and the explosion.
use crate::{gfx::*, gl::*, m::*, mesh::{mat::*, *}};
use std::collections::BinaryHeap;
pub const X0: f32 = -1900.; pub const Z0: f32 = -1950.; pub const SZ: usize = 4096;
pub const LA0: f64 = 64.14; pub const LO0: f64 = -21.927;
/// latitude/longitude to world metres (same projection as tools/bake.py)
pub fn ll(la: f64, lo: f64) -> V2 { let p = LA0.to_radians(); let mz = 111132.92 - 559.82 * (2. * p).cos() + 1.175 * (4. * p).cos(); let mx = 111412.84 * p.cos() - 93.5 * (3. * p).cos(); v2(((lo - LO0) * mx) as f32, (-(la - LA0) * mz) as f32) }
/// the north shore, from Harpa eastwards, is a sea wall of boulders
pub fn armour(x: f32, z: f32) -> bool { x > -190. && z < -640. }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)] #[repr(u8)]
pub enum Kind { #[default] House, Apart, Garage, Commercial, Retail, Service, Office, School, Uni, Roof, Hangar, Hotel, Church, Hospital, Public, Industrial, Shed, Construction, Kinder, Museum, Theatre, Sports }
#[derive(Clone, Debug, Default)]
pub struct Bld { pub fac: Option<(u32, u8)>, pub r: Vec<V2>, pub kind: Kind, pub lev: u8, pub h: f32, pub col: [u8; 3], pub roof: u8, pub year: u16, pub name: String, pub adr: String, pub id: u64, pub c: V2, pub rad: f32, pub y0: f32, pub ylow: f32, pub dmg: f32, pub dir: V2, pub seed: u32, pub area: f32, pub land: u8, pub flat: bool, pub burnt: bool, pub keep: bool, pub shop: Vec<u32>, pub ang: f32 }
pub struct Road { pub k: u8, pub w: f32, pub fl: u8, pub lanes: u8, pub name: String, pub p: Vec<V2> }
pub struct Area { pub k: u8, pub name: String, pub p: Vec<V2> }
pub struct Bar { pub k: u8, pub h: f32, pub p: Vec<V2> }
#[derive(Clone)] pub struct Pt { pub k: u8, pub p: V2, pub name: String }
pub struct Pond { pub y: f32, pub a: V2, pub b: V2, pub col: [f32; 4] }
pub struct Map {
    pub b: Vec<Bld>, pub lands: Vec<usize>, pub roads: Vec<Road>, pub areas: Vec<Area>, pub bars: Vec<Bar>, pub pts: Vec<Pt>, pub far: Vec<[f32; 6]>, pub h: Vec<f32>, pub shore: Vec<u8>, pub canopy: Vec<u8>, pub rub: Vec<u8>, pub g: Vec<u8>, pub bi: Vec<u16>, pub fh: Vec<f32>, pub eh: Vec<f32>, pub ponds: Vec<Pond>, pub gz: V2, pub power: Vec<f32>, pub bgrid: Vec<Vec<u16>>, pub ptg: Vec<Vec<u32>>, pub rgrid: Vec<Vec<(u16, u16)>>,
}
struct Rd<'a>(&'a [u8], usize);
impl Rd<'_> { fn u8(&mut self) -> u8 { self.1 += 1; self.0[self.1 - 1] } fn u16(&mut self) -> u16 { self.u8() as u16 | (self.u8() as u16) << 8 } fn i16(&mut self) -> f32 { self.u16() as i16 as f32 } fn u32(&mut self) -> u32 { self.u16() as u32 | (self.u16() as u32) << 16 } fn pts(&mut self) -> Vec<V2> { let n = self.u8(); (0..n).map(|_| v2(self.i16() / 10., self.i16() / 10.)).collect() } }
fn planes(d: &[u8], w: usize, h: usize) -> Vec<u16> { let n = w * h; let mut o = vec![0u16; n]; let mut first = 0i32; for y in 0..h { let mut a = 0; for x in 0..w { let i = y * w + x; let z = d[i] as u32 | (d[n + i] as u32) << 8; let v = (z >> 1) as i32 ^ -((z & 1) as i32); if x == 0 { first += v; a = first } else { a += v } o[i] = a as u16 } } o }
pub const BC: f32 = 64.; pub const NB: usize = 64;
#[inline] pub fn cell(p: V2) -> Option<usize> { let (i, j) = (((p.x - X0) / BC).floor(), ((p.y - Z0) / BC).floor()); if i < 0. || j < 0. || i >= NB as f32 || j >= NB as f32 { None } else { Some(j as usize * NB + i as usize) } }
impl Map {
    pub fn load(city: &[u8], ground: &[u8], far: &[u8]) -> Map {
        let isl: std::collections::HashMap<&str, &str> = include_str!("../text/skilti_kort.tsv").lines().filter_map(|l| l.split_once('\t')).collect(); // foreign names on the map get Icelandic signs
        let mut r = Rd(city, 0); let n = r.u32() as usize; let st: Vec<String> = std::str::from_utf8(&city[4..4 + n]).unwrap_or("").split('\n').map(|s| isl.get(s).unwrap_or(&s).to_string()).collect(); r.1 = 4 + n;
        let kinds = [Kind::House, Kind::Apart, Kind::Garage, Kind::Commercial, Kind::Retail, Kind::Service, Kind::Office, Kind::School, Kind::Uni, Kind::Roof, Kind::Hangar, Kind::Hotel, Kind::Church, Kind::Hospital, Kind::Public, Kind::Industrial, Kind::Shed, Kind::Construction, Kind::Kinder, Kind::Museum, Kind::Theatre, Kind::Sports];
        let b = (0..r.u32()).map(|_| { let kind = kinds[r.u8() as usize]; let lev = r.u8(); let h = r.u16() as f32 / 10.; r.u8(); let col = [r.u8(), r.u8(), r.u8()]; let roof = r.u8(); let year = r.u16(); let name = st[r.u16() as usize].clone(); let adr = st[r.u16() as usize].clone(); let id = r.u32() as u64 | (r.u32() as u64) << 32; let p = r.pts();
            let mut a = v2(1e9, 1e9); let mut z = v2(-1e9, -1e9); for q in &p { a = v2(a.x.min(q.x), a.y.min(q.y)); z = v2(z.x.max(q.x), z.y.max(q.y)) } let c = (a + z) / 2.; let rad = p.iter().map(|q| q.dist(c)).fold(0., f32::max);
            let mut best = (0., 0.); for i in 0..p.len() { let d = p[(i + 1) % p.len()] - p[i]; if d.len() > best.0 { best = (d.len(), d.y.atan2(d.x)) } }
            Bld { kind, lev, h, col, roof, year, name, adr, id, c, rad, area: poly_area(&p).abs(), seed: hash(id as u32 ^ (id >> 32) as u32), r: p, ang: best.1, ..Default::default() } }).collect();
        let roads = (0..r.u32()).map(|_| { let k = r.u8(); let w = r.u8() as f32 / 5.; let fl = r.u8(); let lanes = r.u8(); let name = st[r.u16() as usize].clone(); Road { k, w, fl, lanes, name, p: r.pts() } }).collect();
        let areas = (0..r.u32()).map(|_| { let k = r.u8(); let name = st[r.u16() as usize].clone(); Area { k, name, p: r.pts() } }).collect();
        let bars = (0..r.u32()).map(|_| { let k = r.u8(); let h = r.u8() as f32 / 10.; Bar { k, h, p: r.pts() } }).collect();
        let pts = (0..r.u32()).map(|_| { let k = r.u8(); let p = v2(r.i16() / 10., r.i16() / 10.); Pt { k, p, name: st[r.u16() as usize].clone() } }).collect();
        let fars = (0..r.u32()).map(|_| { let (x, z) = (r.i16() * 2., r.i16() * 2.); [x, z, r.u8() as f32, r.u8() as f32, r.u8() as f32 / 255. * PI, r.u8() as f32 / 3.] }).collect();
        let k = 1024 * 1024; let h = planes(ground, 1024, 1024).iter().map(|v| *v as f32 / 50. - 20.).collect();
        let fh = planes(far, 1024, 1024).iter().map(|v| *v as f32 / 8. - 20.).collect(); let eh = planes(&far[2 * k..], 1024, 512).iter().map(|v| *v as f32 / 16. - 20.).collect();
        let mut m = Map { lands: vec![], b, roads, areas, bars, pts, far: fars, h, shore: ground[2 * k..3 * k].to_vec(), canopy: ground[3 * k..4 * k].to_vec(), rub: vec![0; 2048 * 2048], g: vec![0; SZ * SZ * 4], bi: vec![0xffff; 2048 * 2048], fh, eh, ponds: vec![], gz: ll(64.128661, -21.937447), power: vec![], bgrid: vec![vec![]; NB * NB], ptg: vec![vec![]; NB * NB], rgrid: vec![vec![]; NB * NB] };
        for (i, (h, s)) in m.h.iter_mut().zip(&m.shore).enumerate() { let d = (*s as f32 - 128.) / 4.; if d > 0.2 { *h = h.max(((d - 0.2) * 0.8).min(1.5)) } if d > 0. && armour(X0 + (i % 1024) as f32 * 4., Z0 + (i / 1024) as f32 * 4.) { *h = h.max((d * 0.44).min(3.1)) } } // piers and quays stand clear of the water
        for b in &mut m.b { if let Some(k) = match b.name.as_str() { "BSÍ" => Some(Kind::Public), "Meðferðarkjarni" => Some(Kind::Hospital), "Kjarvalsstaðir" => Some(Kind::Museum), _ => None } { b.kind = k } if b.c.dist(v2(658., 238.)) < 12. { b.kind = Kind::Museum; b.name = "Kjarvalsstaðir".into() } }
        m.surfaces(); for j in 0..((-640. - Z0) as usize) { for i in ((-190. - X0) as usize)..SZ { let (x, z) = (X0 + i as f32 + 0.5, Z0 + j as f32 + 0.5); let d = m.shore(x, z); if d > -6. && d < 7.6 && m.road(x, z) > 0.6 && m.path(x, z) > 0.2 { m.g[(j * SZ + i) * 4 + 2] = 9 } } } m.crater(); m.pts.push(Pt { k: 8, p: v2(-24.6, -262.7), name: "Leifur Eiríksson".into() }); m.explode(); crate::land::mark(&mut m); m.rubble(); m.index(); m
    }
    fn bil(&self, x: f32, z: f32) -> f32 { let (u, v) = (((x - X0) / 4. - 0.5).clamp(0., 1022.99), ((z - Z0) / 4. - 0.5).clamp(0., 1022.99)); let (i, j) = (u as usize, v as usize); let (a, b) = (u - i as f32, v - j as f32); let h = &self.h; let k = j * 1024 + i; lerp(lerp(h[k], h[k + 1], a), lerp(h[k + 1024], h[k + 1025], a), b) }
    /// bare earth without rubble
    pub fn earth(&self, x: f32, z: f32) -> f32 { self.bil(x, z) }
    pub fn rubble_at(&self, x: f32, z: f32) -> f32 { let (u, v) = (((x - X0) / 2. - 0.5).clamp(0., 2046.99), ((z - Z0) / 2. - 0.5).clamp(0., 2046.99)); let (i, j) = (u as usize, v as usize); let (a, b) = (u - i as f32, v - j as f32); let k = j * 2048 + i; let g = |k: usize| self.rub[k] as f32; lerp(lerp(g(k), g(k + 1), a), lerp(g(k + 2048), g(k + 2049), a), b) / 64. }
    pub fn height(&self, x: f32, z: f32) -> f32 { let r = self.rubble_at(x, z); self.bil(x, z) + r + if r > 0.03 { (noise2(x * 0.9, z * 0.9) * 0.16 + noise2(x * 2.3, z * 2.3) * 0.07) * sat(r * 3.) } else { 0. } }
    /// ground, or the floor of a hand-made building
    pub fn stand(&self, x: f32, z: f32) -> f32 { if let Some(i) = self.bld_at(v2(x, z)) { let b = &self.b[i]; if b.land != 0 && b.land != 255 { return b.y0 } } self.height(x, z) }
    pub fn normal(&self, x: f32, z: f32) -> V3 { let e = 0.6; v3(self.height(x - e, z) - self.height(x + e, z), 2. * e, self.height(x, z - e) - self.height(x, z + e)).norm() }
    /// building whose footprint holds this point
    pub fn bld_at(&self, p: V2) -> Option<usize> { let i = ((p.x - X0) / 2.) as i32; let j = ((p.y - Z0) / 2.) as i32; for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] { let (x, y) = (i + a, j + b); if x < 0 || y < 0 || x >= 2048 || y >= 2048 { continue } let k = self.bi[y as usize * 2048 + x as usize]; if k != 0xffff && poly_in(&self.b[k as usize].r, p) { return Some(k as usize) } } None }
    #[inline] pub fn gi(&self, x: f32, z: f32) -> usize { (((z - Z0) as i32).clamp(0, SZ as i32 - 1) as usize * SZ + ((x - X0) as i32).clamp(0, SZ as i32 - 1) as usize) * 4 }
    /// signed distance to the nearest carriageway edge (negative on the road), clamped to +-8 m
    pub fn road(&self, x: f32, z: f32) -> f32 { (self.g[self.gi(x, z)] as f32 / 255. - 0.5) * 16. }
    pub fn path(&self, x: f32, z: f32) -> f32 { (self.g[self.gi(x, z) + 1] as f32 / 255. - 0.5) * 16. }
    /// the material one treads on: the same choice, from the same noise, that the ground shader makes
    pub fn tread(&self, x: f32, z: f32) -> u8 {
        let n = |k: f32| vt(x * k, z * k); let (n1, n2, n3) = (n(0.13), n(0.9), n(4.)); let (road, path) = (self.road(x, z), self.path(x, z)); if self.rubble_at(x, z) > 0.15 { return RUBBLE }
        let (a, b, w) = if road < 0. { (ASPH, GRAVEL, sstep(0.68, 0.82, n2 * 0.55 + n1 * 0.5)) } else if path < 0.12 { (CONC, DIRT, sstep(0.62, 0.78, n2 * 0.6 + n3 * 0.25 + n1 * 0.25)) } else { match self.class(x, z) { 4 | 13 | 16 => (ASPH, GRAVEL, sstep(0.62, 0.8, n2 * 0.7 + n1 * 0.4)), 15 => (CONC, DIRT, sstep(0.62, 0.86, n2 * 0.45 + n1 * 0.35 + n3 * 0.3)), 9 => (ROCK, GRASS, sstep(0.5, 0.7, n1)), 12 | 7 => (DIRT, GRAVEL, n2 * 0.5), 14 | 3 => (GRAVEL, DIRT, sstep(0.45, 0.75, n1 * 0.6 + n2 * 0.5)), 5 | 6 | 11 => (DIRT, GRASS, sstep(0.3, 0.6, n2 * 0.6 + n1 * 0.4)), 17 => (DIRT, DIRT, 0.), _ => (GRASS, DIRT, sstep(0.45, 0.75, n1 * 0.6 + n2 * 0.5)) } }; if w > 0.5 { b } else { a } }
    pub fn class(&self, x: f32, z: f32) -> u8 { self.g[self.gi(x, z) + 2] }
    pub fn canopy(&self, x: f32, z: f32) -> f32 { let i = ((x - X0) / 4.).clamp(0., 1023.) as usize; let j = ((z - Z0) / 4.).clamp(0., 1023.) as usize; self.canopy[j * 1024 + i] as f32 / 10. }
    pub fn shore(&self, x: f32, z: f32) -> f32 { let i = ((x - X0) / 4.).clamp(0., 1023.) as usize; let j = ((z - Z0) / 4.).clamp(0., 1023.) as usize; (self.shore[j * 1024 + i] as f32 - 128.) / 4. }
    pub fn water(&self, x: f32, z: f32) -> Option<f32> { let y = self.bil(x, z); for p in &self.ponds { if x > p.a.x && x < p.b.x && z > p.a.y && z < p.b.y && y < p.y { return Some(p.y) } } if y < 0. { Some(0.) } else { None } }
    fn surfaces(&mut self) {
        for q in self.g.chunks_mut(4) { q[0] = 255; q[1] = 255; q[2] = 1 }
        let fill = |g: &mut Vec<u8>, p: &[V2], k: u8| { let (mut y0, mut y1) = (f32::MAX, f32::MIN); for q in p { y0 = y0.min(q.y); y1 = y1.max(q.y) } let j0 = ((y0 - Z0).floor().max(0.)) as usize; let j1 = ((y1 - Z0).ceil().min(SZ as f32 - 1.)).max(0.) as usize; let mut xs = vec![]; for j in j0..=j1.max(j0).min(SZ - 1) { let y = Z0 + j as f32 + 0.5; xs.clear(); let mut a = p[p.len() - 1]; for &b in p { if (a.y > y) != (b.y > y) { xs.push(a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x)) } a = b } xs.sort_by(f32::total_cmp); for s in xs.chunks(2) { if s.len() < 2 { continue } let (a, b) = ((s[0] - X0 + 0.5).max(0.) as usize, (s[1] - X0 + 0.5).clamp(0., SZ as f32) as usize); for i in a..b { g[(j * SZ + i) * 4 + 2] = k } } } };
        let mut g = std::mem::take(&mut self.g); for a in &self.areas { if a.p.len() > 2 && a.k != 0 { fill(&mut g, &a.p, a.k) } }
        for r in &self.roads { let ch = if r.k <= 4 || r.k >= 10 { 0 } else { 1 }; let hw = r.w / 2.; let mg = if ch == 0 { 8. } else { 5. };
            for s in r.p.windows(2) { let (a, b) = (s[0], s[1]); let e = hw + mg; let i0 = ((a.x.min(b.x) - e - X0).max(0.)) as usize; let i1 = ((a.x.max(b.x) + e - X0).clamp(0., SZ as f32 - 1.)) as usize; let j0 = ((a.y.min(b.y) - e - Z0).max(0.)) as usize; let j1 = ((a.y.max(b.y) + e - Z0).clamp(0., SZ as f32 - 1.)) as usize; let d = b - a; let il = 1. / d.len2().max(1e-6);
                for j in j0..=j1 { for i in i0..=i1 { let p = v2(X0 + i as f32 + 0.5, Z0 + j as f32 + 0.5) - a; let t = (p.dot(d) * il).clamp(0., 1.); let q = (p - d * t).len() - hw; if q < mg { let v = ((q / 16. + 0.5) * 255.) as u8; let k = (j * SZ + i) * 4 + ch; if v < g[k] { g[k] = v } if ch == 0 && r.k <= 3 && r.fl & 1 == 0 { let v = (((q - 2.1) / 16. + 0.5).clamp(0., 1.) * 255.) as u8; if v < g[k + 1] { g[k + 1] = v } } } } } } }
        self.g = g;
        // ponds: dig the bed below the water line
        for a in &self.areas { if a.k == 7 && poly_area(&a.p).abs() > 60. { let (mut lo, mut hi) = (v2(1e9, 1e9), v2(-1e9, -1e9)); for p in &a.p { lo = v2(lo.x.min(p.x), lo.y.min(p.y)); hi = v2(hi.x.max(p.x), hi.y.max(p.y)) } if lo.x < X0 || hi.x > X0 + 4096. || lo.y < Z0 { continue } let mut ys: Vec<f32> = a.p.iter().map(|p| self.bil(p.x, p.y)).collect(); ys.sort_by(f32::total_cmp); let y = ys[ys.len() / 5] - 0.12; if self.shore(a.p[0].x, a.p[0].y) < 2. { continue }
            self.ponds.push(Pond { y, a: lo, b: hi, col: [0.045, 0.06, 0.035, 0.75] });
            let (mid, hf) = ((lo + hi) / 2., (hi.x - lo.x).max(hi.y - lo.y) / 2. + 4.); let (la, lb) = (mid - v2(hf, hf), mid + v2(hf, hf)); // the drawn sheet is a square: the ground round it has to stand above the water
            for j in ((la.y - Z0) / 4.).max(0.) as usize..=((lb.y - Z0) / 4.).max(0.) as usize + 1 { for i in ((la.x - X0) / 4.).max(0.) as usize..=((lb.x - X0) / 4.).clamp(0., 1022.) as usize + 1 { let p = v2(X0 + (i as f32 + 0.5) * 4., Z0 + (j as f32 + 0.5) * 4.); let d = poly_dist(&a.p, p); let k = j * 1024 + i; if k < self.h.len() { if poly_in(&a.p, p) && self.class(p.x, p.y) == 7 { self.h[k] = y - 0.25 - (d * 0.16).min(1.1) } else if (d < 5. || self.h[k] > y - 2.5) && self.class(p.x, p.y) != 7 && self.shore(p.x, p.y) > 0. { self.h[k] = self.h[k].max(y + 0.24) } } } } } }
    }
    fn crater(&mut self) {
        let c = self.gz; let rr = 92.; let base = self.bil(c.x, c.y);
        for j in 0..1024 { for i in 0..1024 { let p = v2(X0 + (i as f32 + 0.5) * 4., Z0 + (j as f32 + 0.5) * 4.); let v = p - c; let d = v.len() * (1. + 0.09 * noise2(v.y.atan2(v.x) * 2.2, 3.) + 0.04 * noise2(p.x * 0.05, p.y * 0.05)); if d > rr * 3. { continue } let t = d / rr; let k = j * 1024 + i;
            let bowl = if t < 1. { base - 17. * (1. - t * t) + 5.5 * t.powi(4) } else { self.h[k] + 5.5 * (-(t - 1.) * 2.6).exp() }; let r = noise2(p.x * 0.09, p.y * 0.09) * 1.1 + noise2(p.x * 0.23, p.y * 0.23) * 0.5; self.h[k] = if t < 1. { lerp(bowl, self.h[k].max(bowl), sstep(0.96, 1., t) * 0.) } else { bowl } + r * sstep(2.6, 0.8, t) } }
        for j in 0..SZ { for i in 0..SZ { let p = v2(X0 + i as f32, Z0 + j as f32); let d = p.dist(c) + noise2(p.x * 0.05, p.y * 0.05) * 60. + noise2(p.x * 0.4, p.y * 0.4) * 9.; if d < 520. { let k = (j * SZ + i) * 4; if d < 175. { self.g[k] = 255; self.g[k + 1] = 255; self.g[k + 2] = 17 } else if self.g[k + 2] != 7 { if self.g[k + 2] != 4 && self.g[k + 2] != 13 { self.g[k + 2] = 17 } if h01(hash2(i as i32, j as i32)) < sstep(520., 160., d) * 0.7 { self.g[k + 1] = 255 } } } } }
        self.ponds.push(Pond { y: base - 7.5, a: c - v2(rr, rr), b: c + v2(rr, rr), col: [0.03, 0.085, 0.045, 0.9] });
    }
    /// The blast: a pressure front walks outward over a 16 m grid, bending round and losing strength behind hills and buildings.
    fn explode(&mut self) {
        const N: usize = 256; let mut mass = vec![0f32; N * N]; let mut top = vec![0f32; N * N];
        for b in &self.b { let i = ((b.c.x - X0) / 16.) as usize; let j = ((b.c.y - Z0) / 16.) as usize; if i < N && j < N { mass[j * N + i] += b.area / 256. * (b.h / 9.).min(2.5) } }
        for j in 0..N { for i in 0..N { top[j * N + i] = self.bil(X0 + i as f32 * 16. + 8., Z0 + j as f32 * 16. + 8.) } }
        let mut pw = vec![0f32; N * N]; let mut len = vec![f32::MAX; N * N]; let mut los = vec![1f32; N * N]; let mut from = vec![(v2(0., 0.), 0f32); N * N];
        #[derive(PartialEq)] struct Q(f32, usize); impl Eq for Q {} impl PartialOrd for Q { fn partial_cmp(&self, o: &Q) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } } impl Ord for Q { fn cmp(&self, o: &Q) -> std::cmp::Ordering { o.0.total_cmp(&self.0) } }
        let (ci, cj) = (((self.gz.x - X0) / 16.) as usize, ((self.gz.y - Z0) / 16.) as usize); let s = cj * N + ci; let mut h = BinaryHeap::new(); len[s] = 0.; from[s] = (self.gz, top[s] + 30.); h.push(Q(0., s));
        while let Some(Q(d, k)) = h.pop() { if d > len[k] + 0.01 { continue } let (i, j) = (k % N, k / N);
            for (a, b) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] { let (x, y) = (i as i32 + a, j as i32 + b); if x < 0 || y < 0 || x >= N as i32 || y >= N as i32 { continue } let q = y as usize * N + x as usize; let l = 16. * ((a * a + b * b) as f32).sqrt(); let r = v2(X0 + x as f32 * 16. + 8., Z0 + y as f32 * 16. + 8.).dist(self.gz);
                let near = sstep(1100., 350., r); let hz = from[k].1; let shadow = sat((hz - 14. - top[q]) / 30.); // height of the ridge the wave has passed, minus here
                let cost = l * (1. + mass[q] * 0.35 * (1. - near) + shadow * 0.9); if d + cost < len[q] { len[q] = d + cost; los[q] = los[k] * (1. - 0.035 * mass[q].min(2.) * (1. - near)) * (1. - 0.012 * shadow); from[q] = (from[k].0, (hz - l * 0.035).max(top[q])); h.push(Q(d + cost, q)) } } }
        for k in 0..N * N { let r = len[k]; pw[k] = (1.18 * (-(r / 1900.).powf(1.15)).exp() + 0.16) * los[k].powf(0.55) }
        self.power = pw;
        for i in 0..self.b.len() { let c = self.b[i].c; let p = self.power_at(c); let e = 24.; let gr = v2(self.power_at(c + v2(e, 0.)) - self.power_at(c - v2(e, 0.)), self.power_at(c + v2(0., e)) - self.power_at(c - v2(0., e))); let b = &mut self.b[i]; let r = Rng::new(b.seed); let dir = ((self.gz - c).norm() + gr.norm() * 0.6).norm();
            let tough = match b.kind { Kind::Garage | Kind::Shed => -0.1, Kind::Hangar | Kind::Industrial | Kind::Roof => -0.12, Kind::Church | Kind::Hospital | Kind::Public | Kind::Uni => 0.1, _ => 0. } + if b.year > 1935 { 0.04 } else if b.year > 0 { -0.05 } else { 0. };
            let q = r.f() + r.f() - 1.; b.dmg = (p - tough + q * 0.34).clamp(0.05, 1.); if r.p(0.07) { b.dmg = (b.dmg + 0.35).min(1.) } b.dir = dir; b.flat = b.dmg > 0.93 && p > 0.62; b.burnt = r.p(0.10 + p * 0.38); }
        // floor level: the upper side of a sloping plot decides
        for i in 0..self.b.len() { let b = &self.b[i]; let mut ys = vec![]; for k in 0..b.r.len() { let (p, q) = (b.r[k], b.r[(k + 1) % b.r.len()]); let n = (p.dist(q) / 4.).ceil() as i32; for t in 0..n { let s = p.lerp(q, t as f32 / n as f32); ys.push(self.bil(s.x, s.y)) } } ys.sort_by(f32::total_cmp); let y0 = ys[(ys.len() * 7 / 10).min(ys.len() - 1)] + 0.22; let yl = ys[0]; let b = &mut self.b[i]; b.y0 = y0; b.ylow = yl }
    }
    /// press the ground under a building down to its floor: the height data has roofs in it here and there
    pub fn level(&mut self, bi: usize, y: f32) { let b = &self.b[bi]; let e = 7.; let i0 = ((b.c.x - b.rad - e - X0) / 4.).max(0.) as usize; let i1 = (((b.c.x + b.rad + e - X0) / 4.) as usize).min(1023); let j0 = ((b.c.y - b.rad - e - Z0) / 4.).max(0.) as usize; let j1 = (((b.c.y + b.rad + e - Z0) / 4.) as usize).min(1023); let r = b.r.clone(); for j in j0..=j1 { for i in i0..=i1 { let p = v2(X0 + (i as f32 + 0.5) * 4., Z0 + (j as f32 + 0.5) * 4.); let d = if poly_in(&r, p) { 0. } else { poly_dist(&r, p) }; if d > e { continue } let k = j * 1024 + i; let t = y - 0.12; if self.h[k] > t { self.h[k] = lerp(t, self.h[k], sstep(1.5, e, d)) } } } }
    /// close to a hand-made building, where nothing should have been planted
    pub fn near_land(&self, p: V2) -> bool { self.lands.iter().any(|i| { let b = &self.b[*i]; b.c.dist(p) < b.rad + 5. && (poly_in(&b.r, p) || poly_dist(&b.r, p) < 5.) }) }
    pub fn power_at(&self, p: V2) -> f32 { let (u, v) = (((p.x - X0) / 16. - 0.5).clamp(0., 254.9), ((p.y - Z0) / 16. - 0.5).clamp(0., 254.9)); let (i, j) = (u as usize, v as usize); let (a, b) = (u - i as f32, v - j as f32); let w = &self.power; let k = j * 256 + i; lerp(lerp(w[k], w[k + 1], a), lerp(w[k + 256], w[k + 257], a), b) }
    pub fn rubble(&mut self) {
        let mut acc = vec![0f32; 2048 * 2048]; let g = std::mem::take(&mut self.g);
        for (bi, b) in self.b.iter().enumerate() { let e = 2. + if b.dmg > 0.3 { b.h * 0.55 * b.dmg } else { 0. }; let e = e.min(13.); let hh = (b.h * 0.15 * b.dmg * b.dmg).min(2.3);
            let i0 = ((b.c.x - b.rad - e - X0) / 2.).max(0.) as usize; let i1 = (((b.c.x + b.rad + e - X0) / 2.).max(0.) as usize).min(2047); let j0 = ((b.c.y - b.rad - e - Z0) / 2.).max(0.) as usize; let j1 = (((b.c.y + b.rad + e - Z0) / 2.).max(0.) as usize).min(2047);
            for j in j0..=j1 { for i in i0..=i1 { let p = v2(X0 + i as f32 * 2. + 1., Z0 + j as f32 * 2. + 1.); let ins = poly_in(&b.r, p); if ins { self.bi[j * 2048 + i] = bi as u16 } if b.dmg < 0.3 || b.keep || b.land != 0 { continue } let d = poly_dist(&b.r, p); if ins { if b.flat { let q = (hh * 0.9 * (0.55 + 0.6 * noise2(p.x * 0.16, p.y * 0.16)) * sat(d * 0.3 + 0.35)).max(0.); let k = j * 2048 + i; acc[k] = acc[k].max(q) } continue } if d > e { continue }
                let lee = 0.5 - 0.5 * (p - b.c).norm().dot(b.dir); let n = noise2(p.x * 0.11 + 7., p.y * 0.11) * 0.5 + 0.5; let q = hh * (1. - d / e).powf(1.3) * (0.25 + 0.9 * lee) * sat(n * 1.9 - 0.45); let rd = (g[self.gi_(p)] as f32 / 255. - 0.5) * 16.; let q = q * (0.22 + 0.78 * sstep(-2.2, 1.5, rd)); let k = j * 2048 + i; acc[k] = acc[k].max(q) } } }
        for k in 0..acc.len() { self.rub[k] = (acc[k] * 64.).min(255.) as u8 } self.g = g;
        for j in 0..SZ { for i in 0..SZ { let r = self.rub[(j / 2).min(2047) * 2048 + (i / 2).min(2047)]; self.g[(j * SZ + i) * 4 + 3] = (r as f32 * 1.6).min(225.) as u8 } }
        for bi in 0..self.b.len() { let b = &self.b[bi]; if b.flat || b.kind == Kind::Roof || b.land == 255 { continue } let r = b.r.clone(); let (c, rad) = (b.c, b.rad); for j in ((c.y - rad - Z0).max(0.)) as usize..((c.y + rad - Z0 + 1.).clamp(0., SZ as f32)) as usize { for i in ((c.x - rad - X0).max(0.)) as usize..((c.x + rad - X0 + 1.).clamp(0., SZ as f32)) as usize { let p = v2(X0 + i as f32 + 0.5, Z0 + j as f32 + 0.5); if poly_in(&r, p) && poly_dist(&r, p) > 0.95 { self.g[(j * SZ + i) * 4 + 3] = 255 } } } }
    }
    fn gi_(&self, p: V2) -> usize { (((p.y - Z0) as i32).clamp(0, SZ as i32 - 1) as usize * SZ + ((p.x - X0) as i32).clamp(0, SZ as i32 - 1) as usize) * 4 }
    fn index(&mut self) {
        for (i, b) in self.b.iter().enumerate() { if let Some(c) = cell(b.c) { self.bgrid[c].push(i as u16) } } for (i, p) in self.pts.iter().enumerate() { if let Some(c) = cell(p.p) { self.ptg[c].push(i as u32) } }
        for (i, r) in self.roads.iter().enumerate() { for k in 0..r.p.len() - 1 { if let Some(c) = cell((r.p[k] + r.p[k + 1]) / 2.) { self.rgrid[c].push((i as u16, k as u16)) } } }
        // shops and offices belong to the building they stand in (or the nearest front)
        for i in 0..self.pts.len() { let p = &self.pts[i]; if !(10..=42).contains(&p.k) { continue } let q = p.p; let hit = self.bld_at(q).or_else(|| self.near_bld(q, 9.)); if let Some(b) = hit { self.b[b].shop.push(i as u32) } }
    }
    pub fn near_bld(&self, p: V2, r: f32) -> Option<usize> { let mut o = None; let mut m = r; for b in self.around(p, 90.) { let d = poly_dist(&self.b[b].r, p); if d < m { m = d; o = Some(b) } } o }
    /// buildings with their centre within r
    pub fn around(&self, p: V2, r: f32) -> Vec<usize> { let mut o = vec![]; let (i0, i1) = (((p.x - r - X0) / BC).floor().max(0.) as usize, ((p.x + r - X0) / BC).floor().clamp(0., NB as f32 - 1.) as usize); let (j0, j1) = (((p.y - r - Z0) / BC).floor().max(0.) as usize, ((p.y + r - Z0) / BC).floor().clamp(0., NB as f32 - 1.) as usize); for j in j0..=j1 { for i in i0..=i1 { for &b in &self.bgrid[j * NB + i] { if self.b[b as usize].c.dist(p) < r { o.push(b as usize) } } } } o }
    /// nearest road centre line: point, direction, half width, road index
    pub fn near_road(&self, p: V2, maxk: u8) -> Option<(V2, V2, f32, usize)> { let mut best = 70.; let mut o = None; for dj in -1..=1i32 { for di in -1..=1i32 { let q = p + v2(di as f32 * BC, dj as f32 * BC); if let Some(c) = cell(q) { for &(r, s) in &self.rgrid[c] { let rd = &self.roads[r as usize]; if rd.k > maxk { continue } let (a, b) = (rd.p[s as usize], rd.p[s as usize + 1]); let (d, t) = seg_dist(a, b, p); if d < best { best = d; o = Some((a.lerp(b, t), (b - a).norm(), rd.w / 2., r as usize)) } } } } } o }
    // ---- terrain meshes
    pub fn chunk(&self, cx: usize, cz: usize) -> Mb { // 64 m square at 1 m
        let mut b = Mb::new(); b.m(0x808080, 0); let (x0, z0) = (X0 + cx as f32 * BC, Z0 + cz as f32 * BC); let n = 65; let mut hs = vec![0f32; 67 * 67]; for j in 0..67 { for i in 0..67 { hs[j * 67 + i] = self.height(x0 + i as f32 - 1., z0 + j as f32 - 1.) } }
        for j in 0..n { for i in 0..n { let k = (j + 1) * 67 + i + 1; let nn = v3(hs[k - 1] - hs[k + 1], 2., hs[k - 67] - hs[k + 67]); b.vert(v3(x0 + i as f32, hs[k], z0 + j as f32), nn, v2(0., 0.)); } }
        for j in 0..64u32 { for i in 0..64u32 { let a = j * 65 + i; b.i.extend([a, a + 65, a + 66, a, a + 66, a + 1]) } }
        for s in 0..4 { for i in 0..64u32 { let f = |i: u32| match s { 0 => i, 1 => 64 * 65 + i, 2 => i * 65, _ => i * 65 + 64 }; let (p, q) = (f(i), f(i + 1)); let k = b.v.len() as u32; for w in [p, q] { let mut v = b.v[w as usize]; v.p[1] -= 1.2; b.v.push(v) } b.i.extend([p, q, k, q, k + 1, k]) } } b
    }
    pub fn tile(&self, tx: usize, tz: usize) -> Mb { // 256 m square at 8 m, index order in 4x4 blocks matching chunks
        let mut b = Mb::new(); b.m(0x808080, 0); let (x0, z0) = (X0 + tx as f32 * 256., Z0 + tz as f32 * 256.); for j in 0..33 { for i in 0..33 { let (x, z) = (x0 + i as f32 * 8., z0 + j as f32 * 8.); let e = 5.; let n = v3(self.bil(x - e, z) - self.bil(x + e, z), 2. * e, self.bil(x, z - e) - self.bil(x, z + e)); b.vert(v3(x, self.bil(x, z) + self.rubble_at(x, z) * 0.8 - 0.05, z), n, v2(0., 0.)); } }
        for cj in 0..4u32 { for ci in 0..4u32 { for j in 0..8u32 { for i in 0..8u32 { let a = (cj * 8 + j) * 33 + ci * 8 + i; b.i.extend([a, a + 33, a + 34, a, a + 34, a + 1]) } } } } b
    }
    pub fn upload(&self, g: &mut Gfx) { unsafe {
        g.ground = g_tex(); g_tex_bind(15, TEX2D, g.ground); g_tex_store(TEX2D, 13, RGBA8, SZ as i32, SZ as i32, 1); g_tex_sub(TEX2D, 0, 0, 0, 0, SZ as i32, SZ as i32, RGBA, U8, self.g.as_ptr(), self.g.len()); for (k, v) in [(0x2801, LINMIP), (0x2800, LINEAR), (0x2802, CLAMP), (0x2803, CLAMP)] { g_tex_par(TEX2D, k, v) } g_mip(TEX2D);
        let ft = |d: &[f32], w: i32, h: i32| { let t = g_tex(); g_tex_bind(15, TEX2D, t); g_tex_store(TEX2D, 1, R32F, w, h, 1); g_tex_sub(TEX2D, 0, 0, 0, 0, w, h, RED, F32, d.as_ptr() as *const u8, d.len()); for (k, v) in [(0x2801, LINEAR), (0x2800, LINEAR), (0x2802, CLAMP), (0x2803, CLAMP)] { g_tex_par(TEX2D, k, v) } t };
        g.height = ft(&self.h, 1024, 1024); g.esja = ft(&self.fh, 1024, 1024); g.esja2 = ft(&self.eh, 1024, 512);
        // distant land: coarse blocks, leaving out the city itself and the finer Esja patch
        let (fx, fz) = (-20480f32, -24000f32); let step = 3; let mut cur = Mb::new(); let fhv = |i: usize, j: usize| self.fh[j.min(1023) * 1024 + i.min(1023)];
        let n = 1023 / step; for bj in 0..4 { for bi in 0..4 { cur.v.clear(); cur.i.clear(); let q = n / 4; for j in bj * q..(bj + 1) * q { for i in bi * q..(bi + 1) * q { let (x, z) = (fx + ((i * step) as f32 + 0.5) * 40., fz + ((j * step) as f32 + 0.5) * 40.); let s = step as f32 * 40.; if x > X0 - 60. && x + s < X0 + 4096. + 60. && z > Z0 - 60. && z + s < Z0 + 4096. + 60. || x > -7000. && x + s < 13480. && z > -18500. && z + s < -8260. { continue } let h = [fhv(i * step, j * step), fhv(i * step + step, j * step), fhv(i * step + step, j * step + step), fhv(i * step, j * step + step)]; if h.iter().all(|v| *v < -3.) { continue }
            let k = cur.v.len() as u32; for (a, (u, v)) in [(0., 0.), (s, 0.), (s, s), (0., s)].iter().enumerate() { let (px, pz) = (x + u, z + v); let inn = px > X0 && px < X0 + 4096. && pz > Z0 && pz < Z0 + 4096.; let y = if inn { self.bil(px, pz).min(h[a]) - 2.5 } else { h[a] }; cur.vert(v3(px, y, pz), UP, v2(0., 0.)); } cur.i.extend([k, k + 3, k + 2, k, k + 2, k + 1]) } } if !cur.i.is_empty() { g.farm.push(upload(&cur)) } } }
        let mut e = Mb::new(); for j in 0..256 { for i in 0..512 { let y = self.eh[j * 2 * 1024 + i * 2]; e.vert(v3(-7000. + (i as f32 * 2. + 0.5) * 20., y, -18500. + (j as f32 * 2. + 0.5) * 20.), UP, v2(0., 0.)); } } for j in 0..255u32 { for i in 0..511u32 { let a = j * 512 + i; if (0..4).all(|k| e.v[(a + (k & 1) + (k >> 1) * 512) as usize].p[1] < -3.) { continue } e.i.extend([a, a + 512, a + 513, a, a + 513, a + 1]) } } g.fare = upload(&e);
    } }
}
