//! Keeps the right level of detail around the camera, a few milliseconds of work at a time.
use crate::{bld::*, fit::*, gfx::*, gl, item, itemmod, m::*, map::*, mesh::*, phys::*, props::{self}, street};
use std::collections::HashMap;
/// things that belong together: the contents of a house, a street block, a settlement
#[derive(Default)] pub struct Grp { pub f: Fit, pub m: Mesh, pub c: V3, pub r: f32, pub far: f32 }
pub const BIG: u64 = 1 << 20; pub const SMALL: u64 = 2 << 20; pub const SITE: u64 = 3 << 20;
impl Grp { pub fn new(f: Fit, b: &Mb, far: f32) -> Grp { let m = upload(b); let mut lo = v3(1e9, 1e9, 1e9); let mut hi = -lo; for t in &f.th { lo = lo.min(t.t.o); hi = hi.max(t.t.o) } if m.n > 0 { lo = lo.min(m.c - v3(m.r, m.r, m.r)); hi = hi.max(m.c + v3(m.r, m.r, m.r)) } Grp { c: (lo + hi) / 2., r: (hi - lo).len() / 2. + 3., m, f, far } } }
/// build every reusable model once
pub fn models(g: &mut Gfx) -> Sizes { let mut sz = vec![]; for (n, f, far, _) in props::DEFS { let _ = n; let mut b = Mb::new(); f(&mut b); let (a, z) = if b.v.is_empty() { (O, O) } else { b.bounds() }; sz.push((a, z)); g.models.push(Model { r: b.radius(), lod: vec![upload(&b)], far: *far }) } for i in &item::db().it { let b = itemmod::item(i); let (a, z) = if b.v.is_empty() { (O, O) } else { b.bounds() }; sz.push((a, z)); g.models.push(Model { r: b.radius(), lod: vec![upload(&b)], far: 26. }) } Sizes(sz) }
/// many buildings in one mesh, each with its own index range so that single ones can be left out
#[derive(Default)] pub struct Batch { pub m: Mesh, pub g: Mesh, pub r: Vec<(u16, i32, i32)>, pub gr: Vec<(u16, i32, i32)> }
pub struct Full { pub plan: Plan, pub m: Mesh, pub g: Mesh, pub c: V3, pub r: f32 }
pub struct World { pub map: Map, pub phys: Phys, wide: Vec<Mesh>, near: HashMap<usize, Mesh>, pub cape: HashMap<usize, Batch>, chunks: HashMap<usize, Mesh>, far: HashMap<usize, Batch>, mid: HashMap<usize, Batch>, pub stumps: std::collections::HashSet<usize>, pub full: HashMap<usize, Full>, pub grp: HashMap<u64, Grp>, pub sz: Sizes, pub taken: Vec<(V2, f32)>, pub sig: HashMap<u64, u8>, pub doors: HashMap<u64, f32>, pub busy: usize, pub ms: f32, jobs: Vec<(f32, u8, usize)>, last: V3, tick: u32, part: Option<(usize, usize, Mb, Mb, Vec<(u16, i32, i32)>, Vec<(u16, i32, i32)>)> }
const R0: f32 = 46.; const R1: f32 = 330.;
fn ranges(r: &[(u16, i32, i32)], skip: &dyn Fn(u16) -> bool, mut f: impl FnMut(i32, i32)) { let mut a = 0; let mut n = 0; for &(b, s, k) in r { if skip(b) || k == 0 { continue } if n > 0 && a + n == s { n += k } else { if n > 0 { f(a, n) } a = s; n = k } } if n > 0 { f(a, n) } }
impl World {
    pub fn new(map: Map, sz: Sizes) -> World { let mut wide = vec![]; for z in 0..TZ / 4 { for x in 0..TX / 4 { wide.push(upload(&map.tile(X0 + x as f32 * 1024., Z0 + z as f32 * 1024., 4.))) } } World { map, phys: Phys::default(), wide, near: HashMap::new(), cape: HashMap::new(), chunks: HashMap::new(), far: HashMap::new(), mid: HashMap::new(), full: HashMap::new(), stumps: Default::default(), grp: HashMap::new(), sz, taken: vec![], sig: HashMap::new(), doors: HashMap::new(), busy: 0, ms: 0., jobs: vec![], last: v3(1e9, 0., 0.), tick: 0, part: None } }
    fn cellc(c: usize) -> V2 { v2(X0 + (c % NX) as f32 * BC + BC / 2., Z0 + (c / NX) as f32 * BC + BC / 2.) }
    fn bdist(b: &Bld, p: V2) -> f32 { if poly_in(&b.r, p) { 0. } else { poly_dist(&b.r, p) } }
    /// tiles from the one the player is in, across or down, whichever is more
    fn hops(t: usize, q: V2) -> i32 { let (i, j) = (((q.x - X0) / 256.).floor() as i32, ((q.y - Z0) / 256.).floor() as i32); ((t % TX) as i32 - i).abs().max(((t / TX) as i32 - j).abs()) }
    fn plan_jobs(&mut self, p: V3) {
        let q = p.xz(); self.jobs.clear();  let near = |c: V2, h: f32| { let d = v2(((c.x - q.x).abs() - h).max(0.), ((c.y - q.y).abs() - h).max(0.)); d.len() };
        let (ci, cj) = (((q.x - X0) / BC) as i32, ((q.y - Z0) / BC) as i32); for j in (cj - 6).max(0)..=(cj + 6).min(NZ as i32 - 1) { for i in (ci - 6).max(0)..=(ci + 6).min(NX as i32 - 1) { let c = j as usize * NX + i as usize; let d = near(Self::cellc(c), BC / 2.); if d < 110. && !self.chunks.contains_key(&c) { self.jobs.push((d * 0.8, 0, c)) } if d < 300. && !self.grp.contains_key(&(BIG | c as u64)) { self.jobs.push((d + 12., 4, c)) } if d < 44. && !self.grp.contains_key(&(SMALL | c as u64)) { self.jobs.push((d + 4., 5, c)) } if d < R1 && !self.bgrid(c).is_empty() && !self.mid.contains_key(&c) { self.jobs.push((d + 25., 1, c)) } } }
        let tc = |t: usize| v2(X0 + (t % TX) as f32 * 256. + 128., Z0 + (t / TX) as f32 * 256. + 128.); for t in 0..TX * TZ { let d = near(tc(t), 128.); if d < 1100. && !self.far.contains_key(&t) { self.jobs.push((d + 60., 2, t)) } if Self::hops(t, q) <= 3 && !self.near.contains_key(&t) { self.jobs.push((d * 0.8 - 1., 6, t)) } else if Self::hops(t, q) == 4 && !self.map.has(t) { self.jobs.push((d + 100., 8, t)) } }
        for t in 0..self.wide.len() { if !self.cape.contains_key(&t) { let c = v2(X0 + (t % (TX / 4)) as f32 * 1024. + 512., Z0 + (t / (TX / 4)) as f32 * 1024. + 512.); self.jobs.push((near(c, 512.) + 300., 7, t)) } }
        for b in self.map.around(q, R0 + 75.) { let d = Self::bdist(&self.map.b[b], q); if d < R0 && !self.full.contains_key(&b) && !self.stumps.contains(&b) { self.jobs.push((d * 0.7, 3, b)) } }
        self.jobs.sort_by(|a, b| b.0.total_cmp(&a.0));
        // forget what is far behind
        self.map.forget(q, 1700.); let dead: Vec<usize> = self.far.keys().copied().filter(|t| near(tc(*t), 128.) > 1300.).collect(); for t in dead { if let Some(mut m) = self.far.remove(&t) { m.m.free() } } let dead: Vec<usize> = self.near.keys().copied().filter(|t| Self::hops(*t, q) > 4).collect(); for t in dead { if let Some(mut m) = self.near.remove(&t) { m.free() } }
        let mut dead: Vec<usize> = self.chunks.keys().copied().filter(|c| near(Self::cellc(*c), BC / 2.) > 150.).collect(); for c in dead.drain(..) { if let Some(mut m) = self.chunks.remove(&c) { m.free() } }
        let dead: Vec<usize> = self.mid.keys().copied().filter(|c| near(Self::cellc(*c), BC / 2.) > R1 + 70.).collect(); for c in dead { if let Some(mut m) = self.mid.remove(&c) { m.m.free(); m.g.free() } }
        let dead: Vec<u64> = self.grp.keys().copied().filter(|k| { let d = near(Self::cellc((*k & 0xfffff) as usize), BC / 2.); *k & !0xfffff == BIG && d > 360. || *k & !0xfffff == SMALL && d > 70. }).collect(); for k in dead { self.drop_grp(k) }
        let dead: Vec<usize> = self.full.keys().copied().filter(|b| Self::bdist(&self.map.b[*b], q) > R0 + 16.).collect(); for b in dead { self.drop_full(b) }
        let (map, phys) = (&self.map, &mut self.phys); self.stumps.retain(|b| { let near = Self::bdist(&map.b[*b], q) <= R0 + 16.; if !near { phys.del(*b as u64) } near });
    }
    pub fn drop_full(&mut self, b: usize) { if let Some(mut m) = self.full.remove(&b) { m.m.free(); m.g.free(); self.phys.del(b as u64); self.drop_grp(b as u64) } }
    pub fn drop_grp(&mut self, k: u64) { if let Some(mut g) = self.grp.remove(&k) { g.m.free(); if k >= BIG { self.phys.del(k) } } }
    /// give things the state they were left in
    pub fn put_grp(&mut self, k: u64, mut g: Grp) { for t in &mut g.f.th { if let Some(s) = self.sig.get(&t.id) { t.st = *s } } self.grp.insert(k, g); }
    /// everything the hologram map is drawn from
    pub fn map_set(&self) -> Vec<(Mesh, i32, i32)> { self.wide.iter().map(|m| (*m, 0, m.n)).chain(self.cape.values().filter(|b| b.m.n > 0).map(|b| (b.m, 1, b.m.n))).collect() }
    fn bgrid(&self, c: usize) -> &Vec<u16> { &self.map.bgrid[c] }
    /// work through the queue until the budget is used up; returns jobs left
    pub fn stream(&mut self, g: &mut Gfx, p: V3, budget: f32) -> usize {
        let t0 = gl::now(); self.tick += 1; if p.dist(self.last) > 5. || self.tick % 90 == 0 || budget > 100. { self.last = p; self.plan_jobs(p) }
        loop { if self.part.is_some() { self.mid_step() } else { let Some((_, k, i)) = self.jobs.pop() else { break }; match k {
                0 => { let m = upload(&self.map.chunk(i % NX, i / NX)); self.chunks.insert(i, m); }
                1 => { self.part = Some((i, 0, Mb::new(), Mb::new(), vec![], vec![])); }
                2 => { let mut b = Mb::new(); let mut r = vec![]; for z in 0..4 { for x in 0..4 { let c = (i / TX * 4 + z) * NX + i % TX * 4 + x; for &k in &self.map.bgrid[c] { let s = b.i.len() as i32; massing(&self.map, k as usize, &mut b, false); r.push((k, s, b.i.len() as i32 - s)) } } } self.far.insert(i, Batch { m: upload(&b), r, ..Default::default() }); }
                6 => { if Self::hops(i, p.xz()) > 4 { continue } // whoever holds the same place in the near texture has to go
                    let same: Vec<usize> = self.near.keys().copied().filter(|t| t % TX % 8 == i % TX % 8 && t / TX % 8 == i / TX % 8).collect(); for t in same { if let Some(mut m) = self.near.remove(&t) { m.free() } } let m = upload(&self.map.tile(X0 + (i % TX) as f32 * 256., Z0 + (i / TX) as f32 * 256., 1.)); self.map.show(g, i); self.near.insert(i, m); }
                7 => { let mut b = Mb::new(); let mut r = vec![]; let w = TX / 4; for z in 0..16 { for x in 0..16 { let c = (i / w * 16 + z) * NX + i % w * 16 + x; for &k in &self.map.bgrid[c] { let s = b.i.len() as i32; massing(&self.map, k as usize, &mut b, true); r.push((k, s, b.i.len() as i32 - s)) } } } self.cape.insert(i, Batch { m: upload(&b), r, ..Default::default() }); }
                8 => { self.map.gt(i); }
                4 => { let (mut f, b) = street::big(&self.map, g, &self.sz, i, &self.taken); let k = BIG | i as u64; self.phys.put(k, ColSet::new(std::mem::take(&mut f.cols))); self.put_grp(k, Grp::new(f, &b, 330.)); }
                5 => { let f = street::small(&self.map, &self.sz, i); self.put_grp(SMALL | i as u64, Grp::new(f, &Mb::new(), 90.)); }
                _ => { if self.full.contains_key(&i) { continue } if self.map.b[i].flat && self.map.b[i].land == 0 { self.phys.put(i as u64, ColSet::new(stump(&self.map, i, 0).cols)); self.stumps.insert(i); continue } let plan = plan(&self.map, i); let mut g = if self.map.b[i].land != 0 { let (mut g, mut f) = crate::land::build(&self.map, i, 0, Some(&self.sz)); g.cols.append(&mut f.cols); if !f.th.is_empty() { self.put_grp(i as u64, Grp::new(f, &Mb::new(), 34.)) } g } else { build(&self.map, i, &plan, 0) }; if self.map.b[i].land == 0 { let mut f = furnish(&plan, &self.map.b[i], &self.sz); g.cols.append(&mut f.cols); self.put_grp(i as u64, Grp::new(f, &Mb::new(), 34.)); } self.phys.put(i as u64, ColSet::new(g.cols)); let m = upload(&g.m); let gl_ = upload(&g.glass); self.full.insert(i, Full { plan, c: m.c, r: m.r, m, g: gl_ }); } } }
            if (gl::now() - t0) as f32 > budget { break } }
        self.ms = (gl::now() - t0) as f32; self.busy = self.jobs.len() + self.part.is_some() as usize; self.busy
    }
    fn mid_step(&mut self) { let Some((c, k, mut m, mut g, mut r, mut gr)) = self.part.take() else { return }; let l = &self.map.bgrid[c]; if k >= l.len() { self.mid.insert(c, Batch { m: upload(&m), g: upload(&g), r, gr }); return }
        let b = l[k] as usize; let (s, s2) = (m.i.len() as i32, g.i.len() as i32); if self.map.b[b].flat && self.map.b[b].land == 0 { m.add(&stump(&self.map, b, 0).m, ID) } else { let ge = match self.full.get(&b) { Some(f) => build(&self.map, b, &f.plan, 1), None => { let p = plan(&self.map, b); build(&self.map, b, &p, 1) } }; m.add(&ge.m, ID); g.add(&ge.glass, ID) } r.push((b as u16, s, m.i.len() as i32 - s)); gr.push((b as u16, s2, g.i.len() as i32 - s2)); self.part = Some((c, k + 1, m, g, r, gr)) }
    pub fn draw(&mut self, g: &mut Gfx) {
        let pl = g.vpm().planes(); let w = TX / 4; for (b, wide) in self.wide.iter().enumerate() { if !sphere_in(&pl, wide.c, wide.r) { continue } g.terw.push((*wide, 16 * 384, wide.n - 16 * 384)); let mut wr = (0, 0); for tz in 0..4 { for tx in 0..4 { let t = (b / w * 4 + tz) * TX + b % w * 4 + tx; let k = ((tz * 4 + tx) * 384) as i32;
            let Some(&m) = self.near.get(&t) else { if wr.1 > 0 && wr.0 + wr.1 == k { wr.1 += 384 } else { if wr.1 > 0 { g.terw.push((*wide, wr.0, wr.1)) } wr = (k, 384) } continue }; if !sphere_in(&pl, m.c, m.r) { continue } g.terr.push((m, 16 * 384, m.n - 16 * 384));
            let mut run = (0, 0); for cz in 0..4 { for cx in 0..4 { let c = (t / TX * 4 + cz) * NX + t % TX * 4 + cx; let k = ((cz * 4 + cx) * 384) as i32; if let Some(ch) = self.chunks.get(&c) { if sphere_in(&pl, ch.c, ch.r) { g.terr.push((*ch, 0, ch.n)) } } else { if run.1 > 0 && run.0 + run.1 == k { run.1 += 384 } else { if run.1 > 0 { g.terr.push((m, run.0, run.1)) } run = (k, 384) } } } } if run.1 > 0 { g.terr.push((m, run.0, run.1)) } } } if wr.1 > 0 { g.terw.push((*wide, wr.0, wr.1)) } }
        let full = &self.full; let mid = &self.mid; let map = &self.map; let inmid = |b: u16| cell(map.b[b as usize].c).is_some_and(|c| mid.contains_key(&c)) || full.contains_key(&(b as usize));
        let far = &self.far; let infar = |b: u16| inmid(b) || { let c = map.b[b as usize].c; cell(c).is_some_and(|k| far.contains_key(&(k / NX / 4 * TX + k % NX / 4))) }; for b in self.cape.values() { if b.m.n > 0 && sphere_in(&pl, b.m.c, b.m.r) { ranges(&b.r, &infar, |a, n| g.st.push((b.m, a, n))) } }
        for b in self.far.values() { if b.m.n > 0 { ranges(&b.r, &inmid, |a, n| g.st.push((b.m, a, n))) } }
        for b in mid.values() { let isf = |k: u16| full.contains_key(&(k as usize)); if b.m.n > 0 { ranges(&b.r, &isf, |a, n| g.st.push((b.m, a, n))) } if b.g.n > 0 { ranges(&b.gr, &isf, |a, n| g.glass.push((b.g, a, n))) } }
        for f in full.values() { g.st.push((f.m, 0, f.m.n)); if f.g.n > 0 { g.glass.push((f.g, 0, f.g.n)) } }
        let cam = g.cam.o; for q in self.grp.values() { let d = q.c.dist(cam) - q.r; if d > q.far || !sphere_in(&pl, q.c, q.r + 6.) && d > 40. { continue } if q.m.n > 0 { g.st.push((q.m, 0, q.m.n)) } for t in &q.f.th { if t.st == 2 { continue } let f = g.models[t.m as usize].far; if (t.t.o - cam).len2() > f * f * 1.7 { continue } if let Use::Door { .. } = t.u { let a = self.doors.get(&t.id).copied().unwrap_or(t.st as f32); if a > 0.001 { let s = t.t.x.len(); let i = T { x: t.t.x / s, ..t.t } * T::yaw(-a * 1.75); g.add(t.m, Inst::new(&T { x: i.x * s, ..i }, t.tint, t.sky)); continue } } g.add(t.m, t.inst()) } }
        g.waters.push(Water { y: self.map.tide, rect: [0., 0., 0., 0.], col: [0.02, 0.06, 0.075, 1.], m: None }); for p in &self.map.ponds { if sphere_in(&pl, p.m.c, p.m.r) && p.m.c.dist(cam) < 3000. + p.m.r { g.waters.push(Water { y: 0., rect: [0., 0., 1., 0.], col: p.col, m: Some(p.m) }) } }
    }
}
