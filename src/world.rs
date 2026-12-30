//! Keeps the right level of detail around the camera, a few milliseconds of work at a time.
use crate::{bld::*, gfx::*, gl, m::*, map::*, mesh::*, phys::*};
use std::collections::HashMap;
/// many buildings in one mesh, each with its own index range so that single ones can be left out
#[derive(Default)] pub struct Batch { pub m: Mesh, pub g: Mesh, pub r: Vec<(u16, i32, i32)>, pub gr: Vec<(u16, i32, i32)> }
pub struct Full { pub plan: Plan, pub m: Mesh, pub g: Mesh, pub inst: Vec<(u16, Inst)>, pub c: V3, pub r: f32 }
pub struct World { pub map: Map, pub phys: Phys, tiles: Vec<Mesh>, chunks: HashMap<usize, Mesh>, far: HashMap<usize, Batch>, mid: HashMap<usize, Batch>, pub full: HashMap<usize, Full>, pub busy: usize, pub ms: f32, jobs: Vec<(f32, u8, usize)>, last: V3, tick: u32, part: Option<(usize, usize, Mb, Mb, Vec<(u16, i32, i32)>, Vec<(u16, i32, i32)>)> }
const R0: f32 = 46.; const R1: f32 = 330.;
fn ranges(r: &[(u16, i32, i32)], skip: &dyn Fn(u16) -> bool, mut f: impl FnMut(i32, i32)) { let mut a = 0; let mut n = 0; for &(b, s, k) in r { if skip(b) || k == 0 { continue } if n > 0 && a + n == s { n += k } else { if n > 0 { f(a, n) } a = s; n = k } } if n > 0 { f(a, n) } }
impl World {
    pub fn new(map: Map) -> World { let mut tiles = vec![]; for z in 0..16 { for x in 0..16 { tiles.push(upload(&map.tile(x, z))) } } World { map, phys: Phys::default(), tiles, chunks: HashMap::new(), far: HashMap::new(), mid: HashMap::new(), full: HashMap::new(), busy: 0, ms: 0., jobs: vec![], last: v3(1e9, 0., 0.), tick: 0, part: None } }
    fn cellc(c: usize) -> V2 { v2(X0 + (c % NB) as f32 * BC + BC / 2., Z0 + (c / NB) as f32 * BC + BC / 2.) }
    fn bdist(b: &Bld, p: V2) -> f32 { if poly_in(&b.r, p) { 0. } else { poly_dist(&b.r, p) } }
    pub fn far_tile(&self, t: usize) -> Mb { let mut b = Mb::new(); b.sky = 1.; let _ = t; b }
    fn plan_jobs(&mut self, p: V3) {
        let q = p.xz(); self.jobs.clear(); let near = |c: V2, h: f32| { let d = v2(((c.x - q.x).abs() - h).max(0.), ((c.y - q.y).abs() - h).max(0.)); d.len() };
        for c in 0..NB * NB { let d = near(Self::cellc(c), BC / 2.); if d < 110. && !self.chunks.contains_key(&c) { self.jobs.push((d * 0.8, 0, c)) } if d < R1 && !self.bgrid(c).is_empty() && !self.mid.contains_key(&c) { self.jobs.push((d + 25., 1, c)) } }
        for t in 0..256 { if !self.far.contains_key(&t) { let c = v2(X0 + (t % 16) as f32 * 256. + 128., Z0 + (t / 16) as f32 * 256. + 128.); self.jobs.push((near(c, 128.) + 60., 2, t)) } }
        for b in self.map.around(q, R0 + 75.) { let d = Self::bdist(&self.map.b[b], q); if d < R0 && !self.full.contains_key(&b) && !self.map.b[b].flat { self.jobs.push((d * 0.7, 3, b)) } }
        self.jobs.sort_by(|a, b| b.0.total_cmp(&a.0));
        // forget what is far behind
        let mut dead: Vec<usize> = self.chunks.keys().copied().filter(|c| near(Self::cellc(*c), BC / 2.) > 150.).collect(); for c in dead.drain(..) { if let Some(mut m) = self.chunks.remove(&c) { m.free() } }
        let dead: Vec<usize> = self.mid.keys().copied().filter(|c| near(Self::cellc(*c), BC / 2.) > R1 + 70.).collect(); for c in dead { if let Some(mut m) = self.mid.remove(&c) { m.m.free(); m.g.free() } }
        let dead: Vec<usize> = self.full.keys().copied().filter(|b| Self::bdist(&self.map.b[*b], q) > R0 + 16.).collect(); for b in dead { self.drop_full(b) }
    }
    pub fn drop_full(&mut self, b: usize) { if let Some(mut m) = self.full.remove(&b) { m.m.free(); m.g.free(); self.phys.del(b as u64) } }
    fn bgrid(&self, c: usize) -> &Vec<u16> { &self.map.bgrid[c] }
    /// work through the queue until the budget is used up; returns jobs left
    pub fn stream(&mut self, p: V3, budget: f32) -> usize {
        let t0 = gl::now(); self.tick += 1; if p.dist(self.last) > 5. || self.tick % 90 == 0 || budget > 100. { self.last = p; self.plan_jobs(p) }
        loop { if self.part.is_some() { self.mid_step() } else { let Some((_, k, i)) = self.jobs.pop() else { break }; match k {
                0 => { let m = upload(&self.map.chunk(i % NB, i / NB)); self.chunks.insert(i, m); }
                1 => { self.part = Some((i, 0, Mb::new(), Mb::new(), vec![], vec![])); }
                2 => { let mut b = Mb::new(); let mut r = vec![]; for z in 0..4 { for x in 0..4 { let c = (i / 16 * 4 + z) * NB + i % 16 * 4 + x; for &k in &self.map.bgrid[c] { let s = b.i.len() as i32; massing(&self.map, k as usize, &mut b); r.push((k, s, b.i.len() as i32 - s)) } } } self.far.insert(i, Batch { m: upload(&b), r, ..Default::default() }); }
                _ => { if self.full.contains_key(&i) { continue } let plan = plan(&self.map, i); let g = build(&self.map, i, &plan, 0); self.phys.put(i as u64, ColSet::new(g.cols)); let m = upload(&g.m); let gl_ = upload(&g.glass); self.full.insert(i, Full { plan, c: m.c, r: m.r, m, g: gl_, inst: vec![] }); } } }
            if (gl::now() - t0) as f32 > budget { break } }
        self.ms = (gl::now() - t0) as f32; self.busy = self.jobs.len() + self.part.is_some() as usize; self.busy
    }
    fn mid_step(&mut self) { let Some((c, k, mut m, mut g, mut r, mut gr)) = self.part.take() else { return }; let l = &self.map.bgrid[c]; if k >= l.len() { self.mid.insert(c, Batch { m: upload(&m), g: upload(&g), r, gr }); return }
        let b = l[k] as usize; let (s, s2) = (m.i.len() as i32, g.i.len() as i32); if self.map.b[b].flat { massing(&self.map, b, &mut m) } else { let ge = match self.full.get(&b) { Some(f) => build(&self.map, b, &f.plan, 1), None => { let p = plan(&self.map, b); build(&self.map, b, &p, 1) } }; m.add(&ge.m, ID); g.add(&ge.glass, ID) } r.push((b as u16, s, m.i.len() as i32 - s)); gr.push((b as u16, s2, g.i.len() as i32 - s2)); self.part = Some((c, k + 1, m, g, r, gr)) }
    pub fn draw(&mut self, g: &mut Gfx) {
        let pl = g.vpm().planes(); for z in 0..16 { for x in 0..16 { let t = z * 16 + x; let m = self.tiles[t]; if !sphere_in(&pl, m.c, m.r) { continue } let mut run = (0, 0); for cz in 0..4 { for cx in 0..4 { let c = (z * 4 + cz) * NB + x * 4 + cx; let k = ((cz * 4 + cx) * 384) as i32; if let Some(ch) = self.chunks.get(&c) { if sphere_in(&pl, ch.c, ch.r) { g.terr.push((*ch, 0, ch.n)) } } else { if run.1 > 0 && run.0 + run.1 == k { run.1 += 384 } else { if run.1 > 0 { g.terr.push((m, run.0, run.1)) } run = (k, 384) } } } } if run.1 > 0 { g.terr.push((m, run.0, run.1)) } } }
        let full = &self.full; let mid = &self.mid; let map = &self.map; let inmid = |b: u16| cell(map.b[b as usize].c).is_some_and(|c| mid.contains_key(&c)) || full.contains_key(&(b as usize));
        for b in self.far.values() { if b.m.n > 0 { ranges(&b.r, &inmid, |a, n| g.st.push((b.m, a, n))) } }
        for b in mid.values() { let isf = |k: u16| full.contains_key(&(k as usize)); if b.m.n > 0 { ranges(&b.r, &isf, |a, n| g.st.push((b.m, a, n))) } if b.g.n > 0 { ranges(&b.gr, &isf, |a, n| g.glass.push((b.g, a, n))) } }
        for f in full.values() { g.st.push((f.m, 0, f.m.n)); if f.g.n > 0 { g.glass.push((f.g, 0, f.g.n)) } for (m, i) in &f.inst { g.add(*m, *i) } }
        g.waters.push(Water { y: 0., rect: [0., 0., 0., 0.], col: [0.02, 0.06, 0.075, 1.] }); for p in &self.map.ponds { let c = (p.a + p.b) / 2.; g.waters.push(Water { y: p.y, rect: [c.x, c.y, (p.b.x - p.a.x).max(p.b.y - p.a.y) / 2., 0.], col: p.col }) }
    }
}
