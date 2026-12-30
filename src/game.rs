//! The game itself: input, the frame, and everything that ties the parts together.
use crate::{gfx::*, gl::*, m::*, map::*, weather::*, world::*};
use std::collections::HashSet;
pub struct Game { pub g: Gfx, pub w: World, pub sky: Weather, pub keys: HashSet<String>, pub t: f32, pub hour: f32, pub day: f32, pub yaw: f32, pub pitch: f32, pub pos: V3, pub fly: bool }
impl Game {
    pub fn new(c: &[u8], gr: &[u8], f: &[u8], w: i32, h: i32, q: i32) -> Game { let t0 = now(); let mut g = Gfx::new(w, h, q); log!("gfx {:.0} ms", now() - t0); let map = Map::load(c, gr, f); log!("map {:.0} ms", now() - t0); map.upload(&mut g); let sz = models(&mut g); log!("models {:.0} ms", now() - t0); let w = World::new(map, sz); log!("world {:.0} ms", now() - t0); unsafe { js_ui(1, 0) }
        Game { g, w, sky: Weather::new(7), keys: HashSet::new(), t: 0., hour: 13., day: 0., yaw: 0., pitch: 0., pos: v3(0., 40., 0.), fly: true } }
    pub fn cmd(&mut self, s: &str) { let a: Vec<&str> = s.split_whitespace().collect(); let f = |i: usize| a.get(i).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.); match a.first().copied().unwrap_or("") {
        "cam" => { let p = if f(1).abs() < 90. && f(1) > 60. { ll(a[1].parse().unwrap_or(0.), a[2].parse().unwrap_or(0.)) } else { v2(f(1), f(2)) }; let y = self.w.map.height(p.x, p.y); self.pos = p.y(y + f(3)); self.yaw = PI - f(4).to_radians(); self.pitch = f(5).to_radians() }
        "hour" => self.hour = f(1), "sky" => { self.sky.set(f(1) as usize, true); self.sky.fixed = true } "load" => { let t = now(); let mut n = 0; while self.w.stream(&mut self.g, self.pos, 200.) > 0 && n < 1500 { n += 1 } log!("loaded {:.0} ms, {} full", now() - t, self.w.full.len()) }
        "info" => log!("tris {} draws {} busy {} stream {:.1}", self.g.tris, self.g.draws, self.w.busy, self.w.ms), "bld" => { let p = self.pos.xz(); let mut l = self.w.map.around(p, 90.); l.sort_by(|a, b| self.w.map.b[*a].c.dist(p).total_cmp(&self.w.map.b[*b].c.dist(p))); for b in l.iter().take(8) { let b = &self.w.map.b[*b]; log!("{:?} {} {} {:.0},{:.0} h{:.0} d{:.2}", b.kind, b.name, b.adr, b.c.x, b.c.y, b.h, b.dmg) } }
        _ => log!("?? {s}") } }
    pub fn key(&mut self, k: &str, d: bool) { if d { self.keys.insert(k.to_string()); } else { self.keys.remove(k); } }
    pub fn mouse(&mut self, _b: i32, _d: bool) {} pub fn wheel(&mut self, _d: f32) {} pub fn lock(&mut self, _v: bool) {}
    pub fn motion(&mut self, x: f32, y: f32) { self.yaw -= x * 0.0022; self.pitch = (self.pitch - y * 0.0022).clamp(-1.5, 1.5) }
    pub fn frame(&mut self, dt: f32, w: i32, h: i32) {
        self.t += dt; self.g.resize(w, h); let c = T::ypr(self.pos, self.yaw, -self.pitch, 0.); let k = |s: &str| self.keys.contains(s) as i32 as f32; let sp = 8. + 60. * k("ShiftLeft"); self.pos += (c.z * (k("KeyW") - k("KeyS")) + c.x * (k("KeyA") - k("KeyD"))) * (sp * dt); let c = T { o: self.pos, ..c };
        self.sky.step(dt, self.t); self.g.env = self.sky.env(self.hour, self.day); self.g.cam = c; self.g.fov = 1.15; self.w.stream(&mut self.g, self.pos, 2.5); self.w.draw(&mut self.g); self.g.render(self.t);
    }
}
