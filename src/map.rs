//! The city as data: loading, ground heights, surface raster, and the explosion.
use crate::{gfx::*, gl::*, m::*, mesh::{mat::*, *}};
use std::collections::BinaryHeap;
/// north-west corner and size in metres, from Grótta to Seljahverfi (the same in tools/bake.py and, as a #define, in the shaders)
pub const X0: f32 = -5228.; pub const Z0: f32 = -3230.; pub const WX: usize = 12288; pub const WZ: usize = 9216;
/// heights every 4 m; tiles of 256 m; cells of 64 m
pub const HX: usize = WX / 4; pub const HZ: usize = WZ / 4; pub const TX: usize = WX / 256; pub const TZ: usize = WZ / 256; pub const TS: usize = 256;
pub const NX: usize = WX / 64; pub const NZ: usize = WZ / 64; pub const BC: f32 = 64.;
/// a bomb: where, radius of the hole, how far the ground is burnt, how far it breaks houses (as a scale), strength
pub struct Nuke { pub c: V2, pub rr: f32, pub burn: f32, pub reach: f32, pub k: f32 }
/// What lies on the ground in one tile, 1 m a pixel: distance to carriageway, to path, class, rubble (255 inside a house); rubble height and
/// building number every 2 m. Made when first asked for, dropped when far behind (`forget`).
pub struct Gt { pub g: Vec<u8>, rub: Vec<u8>, bi: Vec<u16> }
const RN: usize = 130;
pub const LA0: f64 = 64.14; pub const LO0: f64 = -21.927;
/// latitude/longitude to world metres (same projection as tools/bake.py)
pub fn ll(la: f64, lo: f64) -> V2 { let p = LA0.to_radians(); let mz = 111132.92 - 559.82 * (2. * p).cos() + 1.175 * (4. * p).cos(); let mx = 111412.84 * p.cos() - 93.5 * (3. * p).cos(); v2(((lo - LO0) * mx) as f32, (-(la - LA0) * mz) as f32) }
/// the north shore, from Harpa eastwards, is a sea wall of boulders
pub fn armour(x: f32, z: f32) -> bool { x > -190. && x < 2190. && z < -640. && z > -1950. }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)] #[repr(u8)]
pub enum Kind { #[default] House, Apart, Garage, Commercial, Retail, Service, Office, School, Uni, Roof, Hangar, Hotel, Church, Hospital, Public, Industrial, Shed, Construction, Kinder, Museum, Theatre, Sports }
#[derive(Clone, Debug, Default)]
pub struct Bld { pub fac: Option<(u32, u8)>, pub r: Vec<V2>, pub kind: Kind, pub lev: u8, pub h: f32, pub col: [u8; 3], pub roof: u8, pub year: u16, pub name: String, pub adr: String, pub id: u64, pub c: V2, pub rad: f32, pub y0: f32, pub ylow: f32, pub dmg: f32, pub dir: V2, pub seed: u32, pub area: f32, pub land: u8, pub flat: bool, pub burnt: bool, pub keep: bool, pub semi: bool, pub shop: Vec<u32>, pub ang: f32, /* what shells have taken out since: where, how wide */ pub hits: Vec<(V3, f32)> }
pub struct Road { pub k: u8, pub w: f32, pub fl: u8, pub lanes: u8, pub name: String, pub p: Vec<V2> }
pub struct Area { pub k: u8, pub name: String, pub p: Vec<V2> }
pub struct Bar { pub k: u8, pub h: f32, pub p: Vec<V2> }
#[derive(Clone)] pub struct Pt { pub k: u8, pub p: V2, pub name: String }
pub struct Pond { pub m: Mesh, b: Mb, pub col: [f32; 4] }
pub struct Map {
    pub b: Vec<Bld>, pub lands: Vec<usize>, pub roads: Vec<Road>, pub areas: Vec<Area>, pub bars: Vec<Bar>, pub pts: Vec<Pt>, pub far: Vec<[f32; 6]>, pub h: Vec<f32>, pub shore: Vec<u8>, pub canopy: Vec<u8>, gt: Vec<std::cell::OnceCell<Box<Gt>>>, at: Vec<Vec<u16>>, st: Vec<Vec<(u16, u16)>>, bt: Vec<Vec<u16>>, pub nukes: Vec<Nuke>, pub fh: Vec<f32>, pub eh: Vec<f32>, pub ponds: Vec<Pond>, /// how high the sea stands
    pub tide: f32, wl: std::collections::HashMap<u32, f32>, wet: Vec<bool>, pub power: Vec<f32>, pub bgrid: Vec<Vec<u16>>, pub ptg: Vec<Vec<u32>>, pub rgrid: Vec<Vec<(u16, u16)>>,
}
struct Rd<'a>(&'a [u8], usize);
impl Rd<'_> { fn u8(&mut self) -> u8 { self.1 += 1; self.0[self.1 - 1] } fn u16(&mut self) -> u16 { self.u8() as u16 | (self.u8() as u16) << 8 } fn i16(&mut self) -> f32 { self.u16() as i16 as f32 } fn u32(&mut self) -> u32 { self.u16() as u32 | (self.u16() as u32) << 16 } fn pts(&mut self) -> Vec<V2> { let n = self.u8(); let (mut x, mut y) = (0, 0); (0..n).map(|_| { x += self.vi(); y += self.vi(); v2(x as f32 / 10., y as f32 / 10.) }).collect() } fn vi(&mut self) -> i32 { let (mut v, mut k) = (0u32, 0); loop { let b = self.u8() as u32; v |= (b & 127) << k; k += 7; if b < 128 { break } } (v >> 1) as i32 ^ -((v & 1) as i32) } }
fn planes(d: &[u8], w: usize, h: usize) -> Vec<u16> { let n = w * h; let mut o = vec![0u16; n]; let mut first = 0i32; for y in 0..h { let mut a = 0; for x in 0..w { let i = y * w + x; let z = d[i] as u32 | (d[n + i] as u32) << 8; let v = (z >> 1) as i32 ^ -((z & 1) as i32); if x == 0 { first += v; a = first } else { a += v } o[i] = a as u16 } } o }
#[inline] pub fn cell(p: V2) -> Option<usize> { let (i, j) = (((p.x - X0) / BC).floor(), ((p.y - Z0) / BC).floor()); if i < 0. || j < 0. || i >= NX as f32 || j >= NZ as f32 { None } else { Some(j as usize * NX + i as usize) } }
#[inline] fn tile_at(x: f32, z: f32) -> usize { (((z - Z0) / 256.).clamp(0., TZ as f32 - 1.)) as usize * TX + (((x - X0) / 256.).clamp(0., TX as f32 - 1.)) as usize }
/// tiles touched by a box
fn tiles_in(a: V2, b: V2, mut f: impl FnMut(usize)) { let t = |v: f32, o: f32, n: usize| ((v - o) / 256.).floor().clamp(-1., n as f32) as i32; for j in t(a.y, Z0, TZ).max(0)..=t(b.y, Z0, TZ).min(TZ as i32 - 1) { for i in t(a.x, X0, TX).max(0)..=t(b.x, X0, TX).min(TX as i32 - 1) { f(j as usize * TX + i as usize) } } }
impl Bld { /// whether the ground is taken away inside it; the house must then have a floor everywhere
    pub fn cut(&self) -> bool { !(self.flat || self.kind == Kind::Roof || matches!(self.land, 27 | 28 | 255)) } }
impl Map {
    pub fn load(city: &[u8], ground: &[u8], far: &[u8]) -> Map {
        let isl: std::collections::HashMap<&str, &str> = include_str!("../text/skilti_kort.tsv").lines().filter_map(|l| l.split_once('\t')).collect(); // foreign names on the map get Icelandic signs
        let mut r = Rd(city, 0); let n = r.u32() as usize; let st: Vec<String> = std::str::from_utf8(&city[4..4 + n]).unwrap_or("").split('\n').map(|s| isl.get(s).unwrap_or(&s).to_string()).collect(); r.1 = 4 + n;
        let kinds = [Kind::House, Kind::Apart, Kind::Garage, Kind::Commercial, Kind::Retail, Kind::Service, Kind::Office, Kind::School, Kind::Uni, Kind::Roof, Kind::Hangar, Kind::Hotel, Kind::Church, Kind::Hospital, Kind::Public, Kind::Industrial, Kind::Shed, Kind::Construction, Kind::Kinder, Kind::Museum, Kind::Theatre, Kind::Sports];
        let b = (0..r.u32()).map(|_| { let kind = kinds[r.u8() as usize]; let lev = r.u8(); let h = r.u16() as f32 / 10.; r.u8(); let col = [r.u8(), r.u8(), r.u8()]; let roof = r.u8(); let semi = roof & 16 != 0; let roof = roof & 15; let year = r.u16(); let name = st[r.u16() as usize].clone(); let adr = st[r.u16() as usize].clone(); let id = r.u32() as u64 | (r.u32() as u64) << 32; let p = r.pts();
            let mut a = v2(1e9, 1e9); let mut z = v2(-1e9, -1e9); for q in &p { a = v2(a.x.min(q.x), a.y.min(q.y)); z = v2(z.x.max(q.x), z.y.max(q.y)) } let c = (a + z) / 2.; let rad = p.iter().map(|q| q.dist(c)).fold(0., f32::max);
            let mut best = (0., 0.); for i in 0..p.len() { let d = p[(i + 1) % p.len()] - p[i]; if d.len() > best.0 { best = (d.len(), d.y.atan2(d.x)) } }
            Bld { kind, lev, h, col, roof, semi, year, name, adr, id, c, rad, area: poly_area(&p).abs(), seed: hash(id as u32 ^ (id >> 32) as u32), r: p, ang: best.1, ..Default::default() } }).collect();
        let roads = (0..r.u32()).map(|_| { let k = r.u8(); let w = r.u8() as f32 / 5.; let fl = r.u8(); let lanes = r.u8(); let name = st[r.u16() as usize].clone(); Road { k, w, fl, lanes, name, p: r.pts() } }).collect();
        let areas = (0..r.u32()).map(|_| { let k = r.u8(); let name = st[r.u16() as usize].clone(); Area { k, name, p: r.pts() } }).collect();
        let bars = (0..r.u32()).map(|_| { let k = r.u8(); let h = r.u8() as f32 / 10.; Bar { k, h, p: r.pts() } }).collect();
        let pts = (0..r.u32()).map(|_| { let k = r.u8(); let p = v2(r.vi() as f32 / 10., r.vi() as f32 / 10.); Pt { k, p, name: st[r.u16() as usize].clone() } }).collect();
        let fars = (0..r.u32()).map(|_| { let (x, z) = (r.i16() * 2., r.i16() * 2.); [x, z, r.u8() as f32, r.u8() as f32, r.u8() as f32 / 255. * PI, r.u8() as f32 / 3.] }).collect();
        let k = 1024 * 1024; let gk = HX * HZ; let h = planes(ground, HX, HZ).iter().map(|v| *v as f32 / 50. - 20.).collect();
        let fh = planes(far, 1024, 1024).iter().map(|v| *v as f32 / 8. - 20.).collect(); let eh = planes(&far[2 * k..], 1024, 512).iter().map(|v| *v as f32 / 16. - 20.).collect();
        let mut m = Map { lands: vec![], b, roads, areas, bars, pts, far: fars, h, shore: ground[2 * gk..3 * gk].to_vec(), canopy: ground[3 * gk..4 * gk].to_vec(), gt: (0..TX * TZ).map(|_| Default::default()).collect(), at: vec![vec![]; TX * TZ], st: vec![vec![]; TX * TZ], bt: vec![vec![]; TX * TZ], nukes: vec![Nuke { c: ll(64.128661, -21.937447), rr: 92., burn: 520., reach: 1900., k: 1.18 }, Nuke { c: ll(64.123944, -21.833889), rr: 36., burn: 210., reach: 420., k: 1.05 }], fh, eh, ponds: vec![], tide: 0., wl: Default::default(), wet: vec![false; TX * TZ], power: vec![], bgrid: vec![vec![]; NX * NZ], ptg: vec![vec![]; NX * NZ], rgrid: vec![vec![]; NX * NZ] };
        for (i, (h, s)) in m.h.iter_mut().zip(&m.shore).enumerate() { let d = (*s as f32 - 128.) / 4.; if d > 0.2 { *h = h.max(((d - 0.2) * 0.8).min(1.5)) } if d > 0. && armour(X0 + (i % HX) as f32 * 4., Z0 + (i / HX) as f32 * 4.) { *h = h.max((d * 0.44).min(3.1)) } } // piers and quays stand clear of the water
        { let (n, w) = (&m.nukes, &mut m.b); w.retain(|b| n.iter().all(|k| b.c.dist(k.c) > k.rr * 1.35)) } // nothing is left standing on the brink
        for b in &mut m.b { if let Some(k) = match b.name.as_str() { "BSÍ" => Some(Kind::Public), "Meðferðarkjarni" => Some(Kind::Hospital), "Kjarvalsstaðir" => Some(Kind::Museum), _ => None } { b.kind = k } if b.c.dist(v2(658., 238.)) < 12. { b.kind = Kind::Museum; b.name = "Kjarvalsstaðir".into() } }
        let t0 = now(); m.causeway(); m.buckets(); m.dig(); let t1 = now(); m.crater(); m.pts.push(Pt { k: 8, p: v2(-24.6, -262.7), name: "Leifur Eiríksson".into() }); let t2 = now(); m.explode(); let t3 = now(); crate::land::mark(&mut m); m.index(); log!("map: {} buildings, {} roads; dig {:.0} crater {:.0} blast {:.0} rest {:.0} ms", m.b.len(), m.roads.len(), t1 - t0, t2 - t1, t3 - t2, now() - t3); m
    }
    fn bil(&self, x: f32, z: f32) -> f32 { let (u, v) = (((x - X0) / 4. - 0.5).clamp(0., HX as f32 - 1.01), ((z - Z0) / 4. - 0.5).clamp(0., HZ as f32 - 1.01)); let (i, j) = (u as usize, v as usize); let (a, b) = (u - i as f32, v - j as f32); let h = &self.h; let k = j * HX + i; lerp(lerp(h[k], h[k + 1], a), lerp(h[k + HX], h[k + HX + 1], a), b) }
    /// bare earth without rubble
    pub fn earth(&self, x: f32, z: f32) -> f32 { self.bil(x, z) }
    /// the tile's picture, made now if nobody has needed it before
    #[inline] pub fn gt(&self, t: usize) -> &Gt { self.gt[t].get_or_init(|| Box::new(self.raster(t))) }
    pub fn has(&self, t: usize) -> bool { self.gt[t].get().is_some() }
    /// drop the pictures of tiles further away than r
    pub fn forget(&mut self, p: V2, r: f32) { for t in 0..TX * TZ { if self.gt[t].get().is_some() { let c = v2(X0 + (t % TX) as f32 * 256. + 128., Z0 + (t / TX) as f32 * 256. + 128.) - p; if c.x.abs().max(c.y.abs()) > r { self.gt[t].take(); } } } }
    pub fn rubble_at(&self, x: f32, z: f32) -> f32 { let t = tile_at(x, z); let q = &self.gt(t).rub; let (u, v) = (((x - X0 - (t % TX) as f32 * 256.) / 2. + 0.5).clamp(0., RN as f32 - 1.01), ((z - Z0 - (t / TX) as f32 * 256.) / 2. + 0.5).clamp(0., RN as f32 - 1.01)); let (i, j) = (u as usize, v as usize); let (a, b) = (u - i as f32, v - j as f32); let k = j * RN + i; let g = |k: usize| q[k] as f32; lerp(lerp(g(k), g(k + 1), a), lerp(g(k + RN), g(k + RN + 1), a), b) / 64. }
    pub fn height(&self, x: f32, z: f32) -> f32 { let r = self.rubble_at(x, z); self.bil(x, z) + r + if r > 0.03 { (noise2(x * 0.9, z * 0.9) * 0.16 + noise2(x * 2.3, z * 2.3) * 0.07) * sat(r * 3.) } else { 0. } }
    /// ground, or the floor of a hand-made building
    pub fn stand(&self, x: f32, z: f32) -> f32 { if let Some(i) = self.bld_at(v2(x, z)) { let b = &self.b[i]; if b.land != 0 && b.land != 255 { return b.y0 } } self.height(x, z) }
    pub fn normal(&self, x: f32, z: f32) -> V3 { let e = 0.6; v3(self.height(x - e, z) - self.height(x + e, z), 2. * e, self.height(x, z - e) - self.height(x, z + e)).norm() }
    /// building whose footprint holds this point
    pub fn bld_at(&self, p: V2) -> Option<usize> { let i = ((p.x - X0) / 2.) as i32; let j = ((p.y - Z0) / 2.) as i32; for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] { let (x, y) = (i + a, j + b); if x < 0 || y < 0 || x >= WX as i32 / 2 || y >= WZ as i32 / 2 { continue } let (x, y) = (x as usize, y as usize); let k = self.gt(y / 128 * TX + x / 128).bi[y % 128 * 128 + x % 128]; if k != 0xffff && poly_in(&self.b[k as usize].r, p) { return Some(k as usize) } } None }
    #[inline] fn px(&self, x: f32, z: f32, c: usize) -> u8 { let i = ((x - X0) as i32).clamp(0, WX as i32 - 1) as usize; let j = ((z - Z0) as i32).clamp(0, WZ as i32 - 1) as usize; self.gt(j / TS * TX + i / TS).g[(j % TS * TS + i % TS) * 4 + c] }
    /// signed distance to the nearest carriageway edge (negative on the road), clamped to +-8 m
    pub fn road(&self, x: f32, z: f32) -> f32 { (self.px(x, z, 0) as f32 / 255. - 0.5) * 16. }
    pub fn path(&self, x: f32, z: f32) -> f32 { (self.px(x, z, 1) as f32 / 255. - 0.5) * 16. }
    /// the material one treads on: the same choice, from the same noise, that the ground shader makes
    pub fn tread(&self, x: f32, z: f32) -> u8 {
        let n = |k: f32| vt(x * k, z * k); let (n1, n2, n3) = (n(0.13), n(0.9), n(4.)); let (road, path) = (self.road(x, z), self.path(x, z)); if self.rubble_at(x, z) > 0.15 { return RUBBLE }
        let (a, b, w) = if road < 0. { (ASPH, GRAVEL, sstep(0.68, 0.82, n2 * 0.55 + n1 * 0.5)) } else if path < 0.12 && road > 2.6 { (ASPH, GRAVEL, sstep(0.68, 0.82, n2 * 0.55 + n1 * 0.5)) } else if path < 0.12 { (CONC, DIRT, sstep(0.62, 0.78, n2 * 0.6 + n3 * 0.25 + n1 * 0.25)) } else { match self.class(x, z) { 4 | 13 | 16 => (ASPH, GRAVEL, sstep(0.62, 0.8, n2 * 0.7 + n1 * 0.4)), 15 => (CONC, DIRT, sstep(0.62, 0.86, n2 * 0.45 + n1 * 0.35 + n3 * 0.3)), 9 => (ROCK, GRASS, sstep(0.5, 0.7, n1)), 12 | 7 => (DIRT, GRAVEL, n2 * 0.5), 14 | 3 => (GRAVEL, DIRT, sstep(0.45, 0.75, n1 * 0.6 + n2 * 0.5)), 5 | 6 | 11 => (DIRT, GRASS, sstep(0.3, 0.6, n2 * 0.6 + n1 * 0.4)), 17 => (DIRT, DIRT, 0.), _ => (GRASS, DIRT, sstep(0.62, 0.9, n1 * 0.6 + n2 * 0.5)) } }; if w > 0.5 { b } else { a } }
    /// inside a standing house, where the ground is cut away
    pub fn inside(&self, x: f32, z: f32) -> bool { self.px(x, z, 3) == 255 }
    pub fn class(&self, x: f32, z: f32) -> u8 { self.px(x, z, 2) }
    pub fn canopy(&self, x: f32, z: f32) -> f32 { let i = ((x - X0) / 4.).clamp(0., HX as f32 - 1.) as usize; let j = ((z - Z0) / 4.).clamp(0., HZ as f32 - 1.) as usize; self.canopy[j * HX + i] as f32 / 10. }
    pub fn shore(&self, x: f32, z: f32) -> f32 { let i = ((x - X0) / 4.).clamp(0., HX as f32 - 1.) as usize; let j = ((z - Z0) / 4.).clamp(0., HZ as f32 - 1.) as usize; (self.shore[j * HX + i] as f32 - 128.) / 4. }
    pub fn water(&self, x: f32, z: f32) -> Option<f32> { let y = self.bil(x, z); if self.wet[tile_at(x, z)] { let k = ((z - Z0) / 4.).clamp(0., HZ as f32 - 1.) as usize * HX + ((x - X0) / 4.).clamp(0., HX as f32 - 1.) as usize; if let Some(l) = self.wl.get(&(k as u32)) { if y < *l { return Some(*l) } } } if y < self.tide { Some(self.tide) } else { None } }
    /// what may touch each tile
    fn buckets(&mut self) {
        let bb = |p: &[V2]| { let (mut a, mut b) = (v2(1e9, 1e9), v2(-1e9, -1e9)); for q in p { a = v2(a.x.min(q.x), a.y.min(q.y)); b = v2(b.x.max(q.x), b.y.max(q.y)) } (a, b) };
        for (i, q) in self.areas.iter().enumerate() { if q.p.len() > 2 && q.k != 0 { let (a, b) = bb(&q.p); let at = &mut self.at; tiles_in(a, b, |t| at[t].push(i as u16)) } }
        for (i, r) in self.roads.iter().enumerate() { let e = r.w / 2. + 12.; for k in 0..r.p.len() - 1 { let (a, b) = bb(&r.p[k..k + 2]); let st = &mut self.st; tiles_in(a - v2(e, e), b + v2(e, e), |t| st[t].push((i as u16, k as u16))) } }
        for (i, q) in self.b.iter().enumerate() { let e = q.rad + 16.; let bt = &mut self.bt; tiles_in(q.c - v2(e, e), q.c + v2(e, e), |t| bt[t].push(i as u16)) }
    }
    /// class of the ground from the map alone
    fn class0(&self, p: V2) -> u8 { self.at[tile_at(p.x, p.y)].iter().rev().find(|i| poly_in(&self.areas[**i as usize].p, p)).map_or(1, |i| self.areas[*i as usize].k) }
    /// land use and streets into a picture of n x n pixels of s metres, whose corner is o
    fn paint(&self, t: usize, o: V2, n: usize, s: f32) -> Vec<u8> {
        let mut g = vec![0u8; n * n * 4]; for q in g.chunks_mut(4) { q[0] = 255; q[1] = 255; q[2] = 1 } let nf = n as f32; let mut xs = vec![];
        for a in &self.at[t] { let a = &self.areas[*a as usize]; let p = &a.p; let (mut y0, mut y1) = (f32::MAX, f32::MIN); for q in p { y0 = y0.min(q.y); y1 = y1.max(q.y) } let j0 = ((y0 - o.y) / s).floor().max(0.) as usize; let j1 = ((y1 - o.y) / s).ceil().clamp(0., nf) as usize;
            for j in j0..j1 { let y = o.y + (j as f32 + 0.5) * s; xs.clear(); let mut a_ = p[p.len() - 1]; for &b in p { if (a_.y > y) != (b.y > y) { xs.push(a_.x + (y - a_.y) / (b.y - a_.y) * (b.x - a_.x)) } a_ = b } xs.sort_by(f32::total_cmp); for w in xs.chunks_exact(2) { let (u, v) = (((w[0] - o.x) / s + 0.5).clamp(0., nf) as usize, ((w[1] - o.x) / s + 0.5).clamp(0., nf) as usize); for i in u..v { g[(j * n + i) * 4 + 2] = a.k } } } }
        for &(r, k) in &self.st[t] { let r = &self.roads[r as usize]; let ch = if r.k <= 4 || r.k >= 10 { 0 } else { 1 }; let hw = r.w / 2.; let mg = if ch == 0 { 8. } else { 5. }; let (a, b) = (r.p[k as usize], r.p[k as usize + 1]); let e = hw + mg; let kerb = ch == 0 && r.k <= 3 && r.fl & 1 == 0;
            let c = |v: f32, o: f32| ((v - o) / s).clamp(0., nf) as usize; let (i0, i1, j0, j1) = (c(a.x.min(b.x) - e, o.x), c(a.x.max(b.x) + e + s, o.x), c(a.y.min(b.y) - e, o.y), c(a.y.max(b.y) + e + s, o.y)); let d = b - a; let il = 1. / d.len2().max(1e-6);
            for j in j0..j1 { for i in i0..i1 { let p = v2(o.x + (i as f32 + 0.5) * s, o.y + (j as f32 + 0.5) * s) - a; let t = (p.dot(d) * il).clamp(0., 1.); let q2 = (p - d * t).len2(); if q2 > e * e { continue } let q = q2.sqrt() - hw; let v = ((q / 16. + 0.5).max(0.) * 255.) as u8; let k = (j * n + i) * 4 + ch; if v < g[k] { g[k] = v } if kerb { let v = (((q - 1.9) / 16. + 0.5).clamp(0., 1.) * 255.) as u8; if v < g[k + 1] { g[k + 1] = v } } } } }
        // what the sea covers twice a day: wet stones and sand
        if (0..=(nf * s / 4.) as usize).any(|j| (0..=(nf * s / 4.) as usize).any(|i| self.bil(o.x + i as f32 * 4., o.y + j as f32 * 4.) < 0.3)) { for j in 0..n { for i in 0..n { let (x, z) = (o.x + (i as f32 + 0.5) * s, o.y + (j as f32 + 0.5) * s); if self.bil(x, z) < 0.27 + 0.12 * noise2(x * 0.3, z * 0.3) { let q = &mut g[(j * n + i) * 4..]; q[1] = 255; q[0] = 255; q[2] = if noise2(x * 0.06, z * 0.06) > 0.1 { 9 } else { 12 } } } } }
        for w in &self.nukes { let mid = o + v2(nf * s, nf * s) / 2.; if mid.dist(w.c) > w.burn + 80. + nf * s { continue } let k = w.burn / 520.;
            for j in 0..n { for i in 0..n { let p = o + v2(i as f32, j as f32) * s; let d = p.dist(w.c) + (noise2(p.x * 0.05, p.y * 0.05) * 60. + noise2(p.x * 0.4, p.y * 0.4) * 9.) * k; if d >= w.burn { continue } let q = &mut g[(j * n + i) * 4..(j * n + i) * 4 + 3]; if d < w.rr * 1.9 { q[0] = 255; q[1] = 255; q[2] = 17 } else if q[2] != 7 { if q[2] != 4 && q[2] != 13 { q[2] = 17 } if h01(hash2((p.x - X0) as i32, (p.y - Z0) as i32)) < sstep(w.burn, w.burn * 0.3, d) * 0.7 { q[1] = 255 } } } } }
        g
    }
    /// everything about one tile of ground
    fn raster(&self, t: usize) -> Gt {
        let o = v2(X0 + (t % TX) as f32 * 256., Z0 + (t / TX) as f32 * 256.); let mut g = self.paint(t, o, TS, 1.);
        if armour(o.x + 256., o.y) || armour(o.x + 0.5, o.y) || armour(o.x + 256., o.y + 256.) { for j in 0..TS { for i in 0..TS { let (x, z) = (o.x + i as f32 + 0.5, o.y + j as f32 + 0.5); if !armour(x, z) { continue } let d = self.shore(x, z); let q = &mut g[(j * TS + i) * 4..]; if d > -6. && d < 7.6 && q[0] > 137 && q[1] > 130 { q[2] = 9 } } } }
        let mut acc = vec![0f32; RN * RN]; let mut bi = vec![0xffffu16; 128 * 128];
        let rd = |p: V2| { let (i, j) = ((p.x - o.x).floor(), (p.y - o.y).floor()); if i >= 0. && j >= 0. && i < 256. && j < 256. { (g[(j as usize * TS + i as usize) * 4] as f32 / 255. - 0.5) * 16. } else { let mut m = 8f32; for &(r, k) in &self.st[t] { let r = &self.roads[r as usize]; if r.k <= 4 || r.k >= 10 { m = m.min(seg_dist(r.p[k as usize], r.p[k as usize + 1], p).0 - r.w / 2.) } } m } };
        for &n in &self.bt[t] { let b = &self.b[n as usize]; let e = 2. + if b.dmg > 0.3 { b.h * 0.55 * b.dmg } else { 0. }; let e = e.min(13.); let hh = (b.h * 0.15 * b.dmg * b.dmg).min(2.3); let c = |v: f32, o: f32| ((v - o) / 2. + 1.).clamp(0., RN as f32) as usize; let bare = b.dmg < 0.3 || b.keep || b.land != 0;
            for j in c(b.c.y - b.rad - e, o.y)..c(b.c.y + b.rad + e + 2., o.y) { for i in c(b.c.x - b.rad - e, o.x)..c(b.c.x + b.rad + e + 2., o.x) { let p = o + v2(i as f32 * 2. - 1., j as f32 * 2. - 1.); let ins = poly_in(&b.r, p); if ins && (1..129).contains(&i) && (1..129).contains(&j) { bi[(j - 1) * 128 + i - 1] = n } if bare { continue } let k = j * RN + i; let d = poly_dist(&b.r, p); if ins { if b.flat { let q = (hh * 0.9 * (0.55 + 0.6 * noise2(p.x * 0.16, p.y * 0.16)) * sat(d * 0.3 + 0.35)).max(0.); acc[k] = acc[k].max(q) } continue } if d > e { continue }
                let lee = 0.5 - 0.5 * (p - b.c).norm().dot(b.dir); let n = noise2(p.x * 0.11 + 7., p.y * 0.11) * 0.5 + 0.5; let q = hh * (1. - d / e).powf(1.3) * (0.25 + 0.9 * lee) * sat(n * 1.9 - 0.45); let q = q * (0.22 + 0.78 * sstep(-2.2, 1.5, rd(p))); acc[k] = acc[k].max(q) } } }
        let rub: Vec<u8> = acc.iter().map(|a| (a * 64.).min(255.) as u8).collect();
        for j in 0..TS { for i in 0..TS { g[(j * TS + i) * 4 + 3] = (rub[(j / 2 + 1) * RN + i / 2 + 1] as f32 * 1.6).min(225.) as u8 } }
        for &n in &self.bt[t] { let b = &self.b[n as usize]; if !b.cut() { continue } let c = |v: f32, o: f32| (v - o).clamp(0., 256.) as usize; for j in c(b.c.y - b.rad, o.y)..c(b.c.y + b.rad + 1., o.y) { for i in c(b.c.x - b.rad, o.x)..c(b.c.x + b.rad + 1., o.x) { let p = o + v2(i as f32 + 0.5, j as f32 + 0.5); if poly_in(&b.r, p) && poly_dist(&b.r, p) > 0.95 { g[(j * TS + i) * 4 + 3] = 255 } } } }
        Gt { g, rub, bi }
    }
    /// distance to the nearest hole, in its own radii
    pub fn hole(&self, p: V2) -> f32 { self.nukes.iter().map(|w| w.c.dist(p) / w.rr).fold(1e9, f32::min) }
    /// the bomb that hit hardest here
    pub fn bomb(&self, p: V2) -> &Nuke { self.nukes.iter().min_by(|a, b| (a.c.dist(p) / a.reach).total_cmp(&(b.c.dist(p) / b.reach))).unwrap() }
    /// high water kl. 0-5 and 12-17, when nobody walks to Grótta
    pub fn flood(h: f32) -> f32 { lerp(-1.05, 0.25, sstep(-0.35, 0.3, ((h - 2.5) / 12. * TAU).cos())) }
    /// forty lamps on the sea bed beside the way out to Grótta, in a row like the windows of one floor
    pub fn sill(i: f32) -> V2 { v2(-4450., -2686.) + v2(-0.847, -0.532) * ((i - 19.5) * 4.1) }
    /// the stones out to Grótta: dry at low tide, under water twice a day
    fn causeway(&mut self) { let l = [(-4300., -2522.), (-4316., -2536.), (-4350., -2569.), (-4409., -2614.), (-4480., -2659.), (-4549., -2702.), (-4562., -2714.)].map(|p| v2(p.0, p.1)); for j in 100..260 { for i in 140..260 { let p = v2(X0 + (i as f32 + 0.5) * 4., Z0 + (j as f32 + 0.5) * 4.); let d = l.windows(2).map(|w| seg_dist(w[0], w[1], p).0).fold(1e9, f32::min); if d > 90. { continue } let k = j * HX + i; let y = -0.80 + 0.12 * noise2(p.x * 0.07, p.y * 0.07) - (d - 5.).max(0.) * 0.06; let e = seg_dist(Self::sill(0.), Self::sill(39.), p).0; let y = if e < 14. { y.max(-0.98 - (e - 4.).max(0.) * 0.06) } else { y }; self.h[k] = self.h[k].max(y) } } }
    /// Lakes and rivers: a bed under the water, a bank round it. A river follows the ground, a lake is level.
    fn dig(&mut self) {
        let bb = |p: &[V2]| { let (mut a, mut b) = (v2(1e9, 1e9), v2(-1e9, -1e9)); for q in p { a = v2(a.x.min(q.x), a.y.min(q.y)); b = v2(b.x.max(q.x), b.y.max(q.y)) } (a, b) }; let boxes: Vec<(V2, V2)> = self.areas.iter().map(|a| bb(&a.p)).collect();
        for ai in 0..self.areas.len() { let a = &self.areas[ai]; if a.k != 7 || poly_area(&a.p).abs() < 60. || self.shore(a.p[0].x, a.p[0].y) < 2. { continue } let (lo, hi) = boxes[ai]; let c = |v: f32, o: f32, n: usize| ((v - o) / 4.).clamp(3., n as f32 - 4.) as usize; let (i0, j0) = (c(lo.x, X0, HX) - 2, c(lo.y, Z0, HZ) - 2); let (w, h) = (c(hi.x, X0, HX) + 3 - i0, c(hi.y, Z0, HZ) + 3 - j0);
            let isl: Vec<usize> = (ai + 1..self.areas.len()).filter(|j| self.areas[*j].k != 7 && boxes[*j].0.x > lo.x && boxes[*j].0.y > lo.y && boxes[*j].1.x < hi.x && boxes[*j].1.y < hi.y).collect(); let mut ins = vec![false; w * h];
            for j in 0..h { let y = Z0 + ((j0 + j) as f32 + 0.5) * 4.; let mut xs = vec![]; let mut q = a.p[a.p.len() - 1]; for &p in &a.p { if (q.y > y) != (p.y > y) { xs.push(q.x + (y - q.y) / (p.y - q.y) * (p.x - q.x)) } q = p } xs.sort_by(f32::total_cmp); for s in xs.chunks_exact(2) { for i in 0..w { let x = X0 + ((i0 + i) as f32 + 0.5) * 4.; if x > s[0] && x < s[1] && !isl.iter().any(|k| poly_in(&self.areas[*k].p, v2(x, y))) { ins[j * w + i] = true } } } }
            let mut ys: Vec<f32> = a.p.iter().map(|p| self.bil(p.x, p.y)).collect(); ys.sort_by(f32::total_cmp); let n = ys.len(); let river = ys[n * 4 / 5] - ys[n / 5] > 1.6; let y = ys[n / 5] - 0.12; let mut lv = vec![y; w * h];
            if river { for k in 0..w * h { lv[k] = self.h[(j0 + k / w) * HX + i0 + k % w] - 0.1 } for step in 0..5 { let o = lv.clone(); for j in 2..h - 2 { for i in 2..w - 2 { if !ins[j * w + i] { continue } let (mut m, mut s, mut c) = (1e9f32, 0., 0.); for b in j - 2..=j + 2 { for a in i - 2..=i + 2 { if ins[b * w + a] { m = m.min(o[b * w + a]); s += o[b * w + a]; c += 1. } } } lv[j * w + i] = if step == 0 { m } else { s / c } } } } }
            let mut cells = std::collections::HashMap::new(); for j in 1..h - 1 { for i in 1..w - 1 { let k = j * w + i; let g = (j0 + j) * HX + i0 + i; if ins[k] { let edge = (0..9).any(|q| !ins[(j + q / 3 - 1) * w + i + q % 3 - 1]); self.h[g] = lv[k] - if edge { 0.35 } else { 1.0 }; cells.insert(g, lv[k]); } else { let (mut s, mut c) = (0., 0.); for q in 0..9 { let m = (j + q / 3 - 1) * w + i + q % 3 - 1; if ins[m] { s += lv[m]; c += 1. } } if c > 0. { let l = s / c; self.h[g] = self.h[g].max(l + 0.24); cells.insert(g, l); } } } }
            self.pool(&cells, [0.045, 0.06, 0.035, 0.75]) }
    }
    /// a sheet of water over height points with their levels
    fn pool(&mut self, l: &std::collections::HashMap<usize, f32>, col: [f32; 4]) { let mut b = Mb::new(); let mut id = std::collections::HashMap::new(); let mut ks: Vec<usize> = l.keys().copied().collect(); ks.sort(); let p = |k: usize, y: f32| v3(X0 + ((k % HX) as f32 + 0.5) * 4., y, Z0 + ((k / HX) as f32 + 0.5) * 4.);
        for &k in &ks { let q = [k, k + 1, k + 1 + HX, k + HX]; if q.iter().all(|k| l.contains_key(k)) { let v = q.map(|k| *id.entry(k).or_insert_with(|| { b.vert(p(k, l[&k]), UP, v2(0., 0.)); b.v.len() as u32 - 1 })); b.i.extend([v[0], v[3], v[2], v[0], v[2], v[1]]) } self.wl.insert(k as u32, l[&k]); self.wet[(k / HX / 64) * TX + k % HX / 64] = true }
        if !b.i.is_empty() { self.ponds.push(Pond { m: Mesh::default(), b, col }) } }
    fn crater(&mut self) {
        for n in 0..self.nukes.len() { let (c, rr) = (self.nukes[n].c, self.nukes[n].rr); let base = self.bil(c.x, c.y); let q = rr / 92.; let (deep, rim) = (17. * q.powf(0.8), 5.5 * q.powf(0.8));
            let i0 = |v: f32, o: f32| ((v - o) / 4.) as usize; for j in i0(c.y - rr * 3.3, Z0)..i0(c.y + rr * 3.3, Z0) { for i in i0(c.x - rr * 3.3, X0)..i0(c.x + rr * 3.3, X0) { let p = v2(X0 + (i as f32 + 0.5) * 4., Z0 + (j as f32 + 0.5) * 4.); let v = p - c; let d = v.len() * (1. + 0.09 * noise2(v.y.atan2(v.x) * 2.2, 3.) + 0.04 * noise2(p.x * 0.05, p.y * 0.05)); if d > rr * 3. { continue } let t = d / rr; let k = j * HX + i;
                let bowl = if t < 1. { let b = base - deep * (1. - t * t) + rim * t.powi(4); lerp(b, self.h[k] + rim, t.powi(6)) } else { self.h[k] + rim * (-(t - 1.) * 2.6).exp() }; let r = (noise2(p.x * 0.09, p.y * 0.09) * 1.1 + noise2(p.x * 0.23, p.y * 0.23) * 0.5) * q.sqrt(); self.h[k] = bowl + r * sstep(2.6, 0.8, t) } }
let y = base - deep * 0.44; let mut l = std::collections::HashMap::new(); for j in i0(c.y - rr, Z0)..i0(c.y + rr, Z0) { for i in i0(c.x - rr, X0)..i0(c.x + rr, X0) { if v2(X0 + (i as f32 + 0.5) * 4., Z0 + (j as f32 + 0.5) * 4.).dist(c) < rr * 0.92 { l.insert(j * HX + i, y); } } } self.pool(&l, if n == 0 { [0.03, 0.085, 0.045, 0.9] } else { [0.07, 0.10, 0.02, 0.9] }); }
    }
    /// The blast: a pressure front walks outward over a 16 m grid, bending round and losing strength behind hills and buildings.
    fn explode(&mut self) {
        const N: usize = WX / 16; const M: usize = WZ / 16; let mut mass = vec![0f32; N * M]; let mut top = vec![0f32; N * M]; self.power = vec![0.; N * M];
        for b in &self.b { let i = ((b.c.x - X0) / 16.) as usize; let j = ((b.c.y - Z0) / 16.) as usize; if i < N && j < M { mass[j * N + i] += b.area / 256. * (b.h / 9.).min(2.5) } }
        for j in 0..M { for i in 0..N { top[j * N + i] = self.bil(X0 + i as f32 * 16. + 8., Z0 + j as f32 * 16. + 8.) } }
        for w in &self.nukes { let mut len = vec![f32::MAX; N * M]; let mut los = vec![1f32; N * M]; let mut from = vec![(v2(0., 0.), 0f32); N * M];
        #[derive(PartialEq)] struct Q(f32, usize); impl Eq for Q {} impl PartialOrd for Q { fn partial_cmp(&self, o: &Q) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } } impl Ord for Q { fn cmp(&self, o: &Q) -> std::cmp::Ordering { o.0.total_cmp(&self.0) } }
        let (ci, cj) = (((w.c.x - X0) / 16.) as usize, ((w.c.y - Z0) / 16.) as usize); let s = cj * N + ci; let mut h = BinaryHeap::new(); len[s] = 0.; from[s] = (w.c, top[s] + 30.); h.push(Q(0., s));
        while let Some(Q(d, k)) = h.pop() { if d > len[k] + 0.01 || d > w.reach * 5. { continue } let (i, j) = (k % N, k / N);
            for (a, b) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] { let (x, y) = (i as i32 + a, j as i32 + b); if x < 0 || y < 0 || x >= N as i32 || y >= M as i32 { continue } let q = y as usize * N + x as usize; let l = 16. * ((a * a + b * b) as f32).sqrt(); let r = v2(X0 + x as f32 * 16. + 8., Z0 + y as f32 * 16. + 8.).dist(w.c);
                let near = sstep(w.reach * 0.58, w.reach * 0.18, r); let hz = from[k].1; let shadow = sat((hz - 14. - top[q]) / 30.); // height of the ridge the wave has passed, minus here
                let cost = l * (1. + mass[q] * 0.35 * (1. - near) + shadow * 0.9); if d + cost < len[q] { len[q] = d + cost; los[q] = los[k] * (1. - 0.035 * mass[q].min(2.) * (1. - near)) * (1. - 0.012 * shadow); from[q] = (from[k].0, (hz - l * 0.035).max(top[q])); h.push(Q(d + cost, q)) } } }
        for k in 0..N * M { if len[k] < 1e9 { let q = w.k * (-(len[k] / w.reach).powf(1.15)).exp() * los[k].powf(0.55); self.power[k] = self.power[k].max(q) } } }
        for v in &mut self.power { *v += 0.14 }
        for i in 0..self.b.len() { let c = self.b[i].c; let p = self.power_at(c); let e = 24.; let gr = v2(self.power_at(c + v2(e, 0.)) - self.power_at(c - v2(e, 0.)), self.power_at(c + v2(0., e)) - self.power_at(c - v2(0., e))); let dir = ((self.bomb(c).c - c).norm() + gr.norm() * 0.6).norm(); let b = &mut self.b[i]; let r = Rng::new(b.seed); 
            let tough = match b.kind { Kind::Garage | Kind::Shed => -0.1, Kind::Hangar | Kind::Industrial | Kind::Roof => -0.12, Kind::Church | Kind::Hospital | Kind::Public | Kind::Uni => 0.1, _ => 0. } + if b.year > 1935 { 0.04 } else if b.year > 0 { -0.05 } else { 0. };
            let q = r.f() + r.f() - 1.; b.dmg = (p - tough + q * 0.34).clamp(0.05, 1.); if r.p(0.07) { b.dmg = (b.dmg + 0.35).min(1.) } if p < 0.62 { b.dmg = b.dmg.min(0.62) } b.dir = dir; b.flat = b.dmg > 0.93 && p > 0.62; b.burnt = r.p(0.10 + p * 0.38); }
        // floor level: the upper side of a sloping plot decides
        for i in 0..self.b.len() { let b = &self.b[i]; let mut ys = vec![]; for k in 0..b.r.len() { let (p, q) = (b.r[k], b.r[(k + 1) % b.r.len()]); let n = (p.dist(q) / 4.).ceil() as i32; for t in 0..n { let s = p.lerp(q, t as f32 / n as f32); ys.push(self.bil(s.x, s.y)) } } ys.sort_by(f32::total_cmp); let y0 = ys[(ys.len() * 7 / 10).min(ys.len() - 1)] + 0.22; let yl = ys[0]; let b = &mut self.b[i]; let y0 = if b.semi && !b.flat && b.land == 0 { y0 + 0.86 } else { y0 }; b.y0 = y0; b.ylow = yl }
    }
    /// press the ground under a building down to its floor: the height data has roofs in it here and there
    pub fn level(&mut self, bi: usize, y: f32) { let b = &self.b[bi]; let e = 7.; let i0 = ((b.c.x - b.rad - e - X0) / 4.).max(0.) as usize; let i1 = (((b.c.x + b.rad + e - X0) / 4.) as usize).min(HX - 1); let j0 = ((b.c.y - b.rad - e - Z0) / 4.).max(0.) as usize; let j1 = (((b.c.y + b.rad + e - Z0) / 4.) as usize).min(HZ - 1); let r = b.r.clone(); for j in j0..=j1 { for i in i0..=i1 { let p = v2(X0 + (i as f32 + 0.5) * 4., Z0 + (j as f32 + 0.5) * 4.); let d = if poly_in(&r, p) { 0. } else { poly_dist(&r, p) }; if d > e { continue } let k = j * HX + i; let t = y - 0.12; if self.h[k] > t { self.h[k] = lerp(t, self.h[k], sstep(1.5, e, d)) } } } }
    /// close to a hand-made building, where nothing should have been planted
    pub fn near_land(&self, p: V2) -> bool { self.lands.iter().any(|i| { let b = &self.b[*i]; b.c.dist(p) < b.rad + 5. && (poly_in(&b.r, p) || poly_dist(&b.r, p) < 5.) }) }
    pub fn power_at(&self, p: V2) -> f32 { let (u, v) = (((p.x - X0) / 16. - 0.5).clamp(0., (WX / 16) as f32 - 1.1), ((p.y - Z0) / 16. - 0.5).clamp(0., (WZ / 16) as f32 - 1.1)); let (i, j) = (u as usize, v as usize); let (a, b) = (u - i as f32, v - j as f32); let w = &self.power; const N: usize = WX / 16; let k = j * N + i; lerp(lerp(w[k], w[k + 1], a), lerp(w[k + N], w[k + N + 1], a), b) }
    fn index(&mut self) {
        for (i, b) in self.b.iter().enumerate() { if let Some(c) = cell(b.c) { self.bgrid[c].push(i as u16) } } for (i, p) in self.pts.iter().enumerate() { if let Some(c) = cell(p.p) { self.ptg[c].push(i as u32) } }
        for (i, r) in self.roads.iter().enumerate() { for k in 0..r.p.len() - 1 { if let Some(c) = cell((r.p[k] + r.p[k + 1]) / 2.) { self.rgrid[c].push((i as u16, k as u16)) } } }
        // shops and offices belong to the building they stand in (or the nearest front)
        for i in 0..self.pts.len() { let p = &self.pts[i]; if !(10..=42).contains(&p.k) { continue } let q = p.p; let hit = self.bt[tile_at(q.x, q.y)].iter().rev().map(|b| *b as usize).find(|b| self.b[*b].c.dist(q) <= self.b[*b].rad && poly_in(&self.b[*b].r, q)).or_else(|| self.near_bld(q, 9.)); if let Some(b) = hit { self.b[b].shop.push(i as u32) } }
    }
    pub fn near_bld(&self, p: V2, r: f32) -> Option<usize> { let mut o = None; let mut m = r; for b in self.around(p, 90.) { let d = poly_dist(&self.b[b].r, p); if d < m { m = d; o = Some(b) } } o }
    /// buildings with their centre within r
    pub fn around(&self, p: V2, r: f32) -> Vec<usize> { let mut o = vec![]; let (i0, i1) = (((p.x - r - X0) / BC).floor().max(0.) as usize, ((p.x + r - X0) / BC).floor().clamp(0., NX as f32 - 1.) as usize); let (j0, j1) = (((p.y - r - Z0) / BC).floor().max(0.) as usize, ((p.y + r - Z0) / BC).floor().clamp(0., NZ as f32 - 1.) as usize); for j in j0..=j1 { for i in i0..=i1 { for &b in &self.bgrid[j * NX + i] { if self.b[b as usize].c.dist(p) < r { o.push(b as usize) } } } } o }
    /// nearest road centre line: point, direction, half width, road index
    pub fn near_road(&self, p: V2, maxk: u8) -> Option<(V2, V2, f32, usize)> { let mut best = 70.; let mut o = None; for dj in -1..=1i32 { for di in -1..=1i32 { let q = p + v2(di as f32 * BC, dj as f32 * BC); if let Some(c) = cell(q) { for &(r, s) in &self.rgrid[c] { let rd = &self.roads[r as usize]; if rd.k > maxk { continue } let (a, b) = (rd.p[s as usize], rd.p[s as usize + 1]); let (d, t) = seg_dist(a, b, p); if d < best { best = d; o = Some((a.lerp(b, t), (b - a).norm(), rd.w / 2., r as usize)) } } } } } o }
    // ---- terrain meshes
    pub fn chunk(&self, cx: usize, cz: usize) -> Mb { // 64 m square at 1 m
        let mut b = Mb::new(); b.m(0x808080, 0); let (x0, z0) = (X0 + cx as f32 * BC, Z0 + cz as f32 * BC); let n = 65; let mut hs = vec![0f32; 67 * 67]; for j in 0..67 { for i in 0..67 { hs[j * 67 + i] = self.height(x0 + i as f32 - 1., z0 + j as f32 - 1.) } }
        for j in 0..n { for i in 0..n { let k = (j + 1) * 67 + i + 1; let nn = v3(hs[k - 1] - hs[k + 1], 2., hs[k - 67] - hs[k + 67]); b.vert(v3(x0 + i as f32, hs[k], z0 + j as f32), nn, v2(0., 0.)); } }
        for j in 0..64u32 { for i in 0..64u32 { let a = j * 65 + i; b.i.extend([a, a + 65, a + 66, a, a + 66, a + 1]) } }
        for s in 0..4 { for i in 0..64u32 { let f = |i: u32| match s { 0 => i, 1 => 64 * 65 + i, 2 => i * 65, _ => i * 65 + 64 }; let (p, q) = (f(i), f(i + 1)); let k = b.v.len() as u32; for w in [p, q] { let mut v = b.v[w as usize]; v.p[1] -= 1.2; b.v.push(v) } b.i.extend([p, q, k, q, k + 1, k]) } } b
    }
    /// Square of 32 x 32 steps, index order in 4 x 4 blocks so that parts can be left out: a tile at 8 m, or (k = 4) 1024 m of far country at 32 m. The last indices are a skirt.
    pub fn tile(&self, x0: f32, z0: f32, k: f32) -> Mb {
        let mut b = Mb::new(); b.m(0x808080, 0); let st = 8. * k; for j in 0..33 { for i in 0..33 { let (x, z) = (x0 + i as f32 * st, z0 + j as f32 * st); let e = if k > 1. { 14. } else { 5. }; let n = v3(self.bil(x - e, z) - self.bil(x + e, z), 2. * e, self.bil(x, z - e) - self.bil(x, z + e)); let y = self.bil(x, z) + if k > 1. { -0.35 } else { self.rubble_at(x, z) * 0.8 - 0.05 }; b.vert(v3(x, y, z), n, v2(0., 0.)); } }
        for cj in 0..4u32 { for ci in 0..4u32 { for j in 0..8u32 { for i in 0..8u32 { let a = (cj * 8 + j) * 33 + ci * 8 + i; b.i.extend([a, a + 33, a + 34, a, a + 34, a + 1]) } } } }
        for s in 0..4 { for i in 0..32u32 { let f = |i: u32| match s { 0 => i, 1 => 32 * 33 + i, 2 => i * 33, _ => i * 33 + 32 }; let (p, q) = (f(i), f(i + 1)); let c = b.v.len() as u32; for w in [p, q] { let mut v = b.v[w as usize]; v.p[1] -= 2.5 * k; b.v.push(v) } b.i.extend([p, q, c, q, c + 1, c]) } } b
    }
    /// a tile's picture into its place in the near texture (8 x 8 tiles, wrapping round)
    pub fn show(&self, g: &Gfx, t: usize) { let q = self.gt(t); unsafe { g_tex_bind(15, TEX2D, g.ground); g_tex_sub(TEX2D, 0, (t % TX % 8 * TS) as i32, (t / TX % 8 * TS) as i32, 0, TS as i32, TS as i32, RGBA, U8, q.g.as_ptr(), q.g.len()); g_mip(TEX2D) } }
    pub fn upload(&mut self, g: &mut Gfx) { for p in &mut self.ponds { p.m = upload(&std::mem::take(&mut p.b)) } unsafe {
        let mk = |w: usize, h: usize, l: i32, wrap: i32| { let t = g_tex(); g_tex_bind(15, TEX2D, t); g_tex_store(TEX2D, l, RGBA8, w as i32, h as i32, 1); for (k, v) in [(0x2801, LINMIP), (0x2800, LINEAR), (0x2802, wrap), (0x2803, wrap)] { g_tex_par(TEX2D, k, v) } t };
        g.ground = mk(TS * 8, TS * 8, 9, REPEAT); g.wide = mk(HX, HZ, 12, CLAMP);
        for t in 0..TX * TZ { let p = self.paint(t, v2(X0 + (t % TX) as f32 * 256., Z0 + (t / TX) as f32 * 256.), 64, 4.); g_tex_sub(TEX2D, 0, (t % TX * 64) as i32, (t / TX * 64) as i32, 0, 64, 64, RGBA, U8, p.as_ptr(), p.len()) } g_mip(TEX2D);
        let ft = |d: &[f32], w: i32, h: i32| { let t = g_tex(); g_tex_bind(15, TEX2D, t); g_tex_store(TEX2D, 1, R32F, w, h, 1); g_tex_sub(TEX2D, 0, 0, 0, 0, w, h, RED, F32, d.as_ptr() as *const u8, d.len()); for (k, v) in [(0x2801, LINEAR), (0x2800, LINEAR), (0x2802, CLAMP), (0x2803, CLAMP)] { g_tex_par(TEX2D, k, v) } t };
        g.height = ft(&self.h, HX as i32, HZ as i32); g.esja = ft(&self.fh, 1024, 1024); g.esja2 = ft(&self.eh, 1024, 512);
        // distant land: coarse blocks, leaving out the city itself and the finer Esja patch
        let (fx, fz) = (-20480f32, -24000f32); let step = 3; let mut cur = Mb::new(); let fhv = |i: usize, j: usize| self.fh[j.min(1023) * 1024 + i.min(1023)];
        let n = 1023 / step; for bj in 0..4 { for bi in 0..4 { cur.v.clear(); cur.i.clear(); let q = n / 4; for j in bj * q..(bj + 1) * q { for i in bi * q..(bi + 1) * q { let (x, z) = (fx + ((i * step) as f32 + 0.5) * 40., fz + ((j * step) as f32 + 0.5) * 40.); let s = step as f32 * 40.; if x > X0 - 60. && x + s < X0 + WX as f32 + 60. && z > Z0 - 60. && z + s < Z0 + WZ as f32 + 60. || x > -7000. && x + s < 13480. && z > -18500. && z + s < -8260. { continue } let h = [fhv(i * step, j * step), fhv(i * step + step, j * step), fhv(i * step + step, j * step + step), fhv(i * step, j * step + step)]; if h.iter().all(|v| *v < -3.) { continue }
            let k = cur.v.len() as u32; for (a, (u, v)) in [(0., 0.), (s, 0.), (s, s), (0., s)].iter().enumerate() { let (px, pz) = (x + u, z + v); let inn = px > X0 && px < X0 + WX as f32 && pz > Z0 && pz < Z0 + WZ as f32; let y = if inn { self.bil(px, pz).min(h[a]) - 2.5 } else { h[a] }; cur.vert(v3(px, y, pz), UP, v2(0., 0.)); } cur.i.extend([k, k + 3, k + 2, k, k + 2, k + 1]) } } if !cur.i.is_empty() { g.farm.push(upload(&cur)) } } }
        let mut e = Mb::new(); for j in 0..256 { for i in 0..512 { let y = self.eh[j * 2 * 1024 + i * 2]; e.vert(v3(-7000. + (i as f32 * 2. + 0.5) * 20., y, -18500. + (j as f32 * 2. + 0.5) * 20.), UP, v2(0., 0.)); } } for j in 0..255u32 { for i in 0..511u32 { let a = j * 512 + i; if (0..4).all(|k| e.v[(a + (k & 1) + (k >> 1) * 512) as usize].p[1] < -3.) { continue } e.i.extend([a, a + 512, a + 513, a, a + 513, a + 1]) } } g.fare = upload(&e);
    } }
}
#[cfg(test)] mod test {
    use super::*; use crate::bld;
    /// no house may have a hole in its lowest floor: the ground is cut away there and one would see into nothing
    /// behind every inner door there is a place to stand
    #[test] fn doors_lead_somewhere() {
        let m = Map::load(&unz("city"), &unz("ground"), &unz("far")); let (mut n, mut bad) = (0, vec![]); for i in (0..m.b.len()).step_by(7) { if !m.b[i].cut() || m.b[i].land != 0 { continue } let pl = bld::plan(&m, i);
            for w in pl.walls.iter().filter(|w| w.k == bld::Pk::Int) { for o in w.ops.iter().filter(|o| o.t == bld::Ot::Door) { n += 1; for s in [-1., 1.] { let q = w.p((o.u0 + o.u1) / 2., 0.) + w.n * (s * 0.62); let l = pl.local(q.xz()); if !poly_in(&pl.poly, l) || !pl.rooms.iter().any(|r| r.st == w.st && l.x > r.a.x && l.x < r.b.x && l.y > r.a.y && l.y < r.b.y) || pl.walls.iter().any(|v| { let d = (q - v.o).dot(v.n); let u = (q - v.o).dot(v.du); d.abs() < 0.22 && v.st == w.st && u > -0.1 && u < v.us[v.us.len() - 1] + 0.1 && !v.ops.iter().any(|o| matches!(o.t, bld::Ot::Door | bld::Ot::Arch) && u > o.u0 && u < o.u1) }) { bad.push(format!("{i} {} {} st {} {:.0} {:.0}", m.b[i].name, m.b[i].adr, w.st, q.x, q.z)); break } } } } }
        println!("doors {n}, blocked {}: {:?}", bad.len(), &bad[..bad.len().min(12)]); assert!(bad.len() * 200 < n, "{} of {n}", bad.len()) }
    #[test] fn no_holes() {
        let m = Map::load(&unz("city"), &unz("ground"), &unz("far")); let mut bad = vec![]; let mut n = 0;
        for (i, b) in m.b.iter().enumerate() { if !b.cut() || b.land == 0 && i % 29 != 0 { continue } n += 1; let pl = bld::plan(&m, i);
            for lod in 0..if b.land == 0 { 1 } else { 3 } { let g = bld::build(&m, i, &pl, lod); let (w, h) = ((b.rad * 2.) as usize + 2, (b.rad * 2.) as usize + 2); let o = b.c - v2(b.rad, b.rad); let mut ok = vec![false; w * h];
                for t in g.m.i.chunks_exact(3) { let [p, q, r] = [t[0], t[1], t[2]].map(|k| { let v = g.m.v[k as usize].p; v3(v[0], v[1], v[2]) }); if p.y.min(q.y).min(r.y) > b.y0 + 0.3 { continue } let (a, c, e) = (p.xz() - o, q.xz() - o, r.xz() - o); let f = |a: V2, b: V2, p: V2| (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x); if f(a, c, e).abs() < 1e-4 { continue }
                    let k = |v: f32, n: usize| v.clamp(0., n as f32 - 1.) as usize; for y in k(a.y.min(c.y).min(e.y) - 1., h)..=k(a.y.max(c.y).max(e.y), h) { for x in k(a.x.min(c.x).min(e.x) - 1., w)..=k(a.x.max(c.x).max(e.x), w) { let s = v2(x as f32 + 0.5, y as f32 + 0.5); let (u, v, z) = (f(a, c, s), f(c, e, s), f(e, a, s)); if u >= -1e-3 && v >= -1e-3 && z >= -1e-3 || u <= 1e-3 && v <= 1e-3 && z <= 1e-3 { ok[y * w + x] = true } } } }
                let mut k = 0; let mut at = v2(0., 0.); for y in 0..h { for x in 0..w { let p = o + v2(x as f32 + 0.5, y as f32 + 0.5); if !ok[y * w + x] && poly_in(&b.r, p) && poly_dist(&b.r, p) > 1. { k += 1; at = p } } } if k > 0 { bad.push(format!("{i} {} land {} lod {lod}: {k} m2 open, one at {:.0} {:.0}", b.name, b.land, at.x, at.y)) } } }
        assert!(bad.is_empty(), "{n} looked at, {} bad\n{}", bad.len(), bad.join("\n"));
    }
    fn unz(n: &str) -> Vec<u8> { let o = std::process::Command::new("gzip").args(["-dc", &format!("data/{n}.bin")]).output().unwrap(); assert!(o.status.success()); o.stdout }
}
