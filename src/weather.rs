//! Clock, sun, moon and weather. Everything is a smooth blend between a few named skies.
use crate::{gfx::*, m::*};
#[derive(Clone, Copy, Debug)] pub struct W { pub cloud: f32, pub fog: f32, pub rain: f32, pub snow: f32, pub wind: f32, pub rad: f32 }
const fn w(cloud: f32, fog: f32, rain: f32, snow: f32, wind: f32, rad: f32) -> W { W { cloud, fog, rain, snow, wind, rad } }
/// heiðskírt, skýjað með köflum, alskýjað, súld, rigning, þoka, hvassviðri, slydda, geislabylur
pub const SKIES: [(W, f32); 9] = [(w(0.26, 0.00012, 0., 0., 2., 0.), 3.), (w(0.50, 0.00014, 0., 0., 4., 0.), 8.), (w(0.86, 0.00028, 0., 0., 4., 0.), 5.), (w(0.95, 0.0011, 0.25, 0., 3., 0.), 2.5), (w(1., 0.0008, 0.8, 0., 7., 0.), 2.), (w(0.9, 0.0085, 0.02, 0., 0.7, 0.), 1.2), (w(0.7, 0.0004, 0., 0., 15., 0.), 1.5), (w(1., 0.0016, 0.35, 0.6, 9., 0.), 0.7), (w(0.97, 0.0026, 0.1, 0., 13., 1.), 0.5)];
pub struct Weather { pub cur: W, pub next: usize, pub left: f32, pub wet: f32, pub lay: f32, pub cloudpos: V2, pub dir: f32, pub gust: f32, pub flash: f32, pub r: Rng, pub fixed: bool }
impl Weather {
    pub fn new(seed: u32) -> Weather { Weather { cur: SKIES[1].0, next: 1, left: 300., wet: 0., lay: 0., cloudpos: v2(0., 0.), dir: 0.8, gust: 0., flash: 0., r: Rng::new(seed), fixed: false } }
    pub fn set(&mut self, i: usize, now: bool) { self.next = i.min(8); self.left = 400.; if now { self.cur = SKIES[self.next].0; self.wet = sat(self.cur.rain * 1.3); self.lay = self.cur.snow } }
    pub fn step(&mut self, dt: f32, t: f32) {
        self.left -= dt; if self.left < 0. && !self.fixed { let tot: f32 = SKIES.iter().map(|s| s.1).sum(); let mut x = self.r.f() * tot; for (i, s) in SKIES.iter().enumerate() { x -= s.1; if x < 0. { self.next = i; break } } self.left = self.r.r(250., 620.) }
        let k = 1. - (-dt / 28.).exp(); let n = SKIES[self.next].0; let c = &mut self.cur; for (a, b) in [(&mut c.cloud, n.cloud), (&mut c.rain, n.rain), (&mut c.snow, n.snow), (&mut c.wind, n.wind), (&mut c.rad, n.rad)] { *a += (b - *a) * k } c.fog = (c.fog.ln() + (n.fog.ln() - c.fog.ln()) * k).exp();
        self.wet += (sat(c.rain * 1.4) - self.wet) * (1. - (-dt / if c.rain > 0.1 { 30. } else { 110. }).exp()); self.lay += (sat(c.snow * 1.3) - self.lay) * (1. - (-dt / 60.).exp());
        self.dir += (noise2(t * 0.01, 3.) * 0.2) * dt * 0.1; self.gust = c.wind * (0.65 + 0.5 * noise2(t * 0.23, 0.) + 0.3 * noise2(t * 0.71, 9.)); let d = v2(self.dir.cos(), self.dir.sin()); self.cloudpos += d * (dt * (0.6 + c.wind * 0.16) * 0.004);
        self.flash = (self.flash - dt * 5.).max(0.); if c.rad > 0.5 && self.r.p(dt * 0.07) { self.flash = 1. }
    }
    pub fn wind(&self) -> V3 { v3(self.dir.cos(), 0., self.dir.sin()) * self.gust }
    /// hour 0..24, day = days since 17 August
    pub fn env(&self, hour: f32, day: f32) -> Env {
        let lat = 64.14f32.to_radians(); let n = 229. + day; let dec = (23.44f32.to_radians()) * ((n - 81.) / 365.25 * TAU).sin(); let ha = (hour - 13.5) / 24. * TAU;
        let body = |dec: f32, ha: f32| { let y = lat.sin() * dec.sin() + lat.cos() * dec.cos() * ha.cos(); let x = -dec.cos() * ha.sin(); let s = lat.sin() * dec.cos() * ha.cos() - lat.cos() * dec.sin(); v3(x, y, s).norm() };
        let sun = body(dec, ha); let moon = body(-dec * 0.6 + 0.15, ha - 2.6 - day * 0.21); let c = self.cur.cloud; let el = sun.y; let day_ = sstep(-0.10, 0.12, el); let low = sstep(0.32, 0.02, el);
        let clear = sstep(0.93, 0.35, c); let up = sstep(-0.035, 0.05, el); let sunk = v3(1., lerp(0.955, 0.56, low), lerp(0.88, 0.26, low)) * (3.05 * up * lerp(1., 0.62, low) * clear);
        let zc = v3(0.105, 0.23, 0.52) * lerp(0.72, 0.42, low); let hc = v3(0.43, 0.60, 0.85).lerp(v3(0.98, 0.62, 0.42), low * 0.75) * lerp(0.72, 0.48, low); let g = lerp(0.54, 0.34, sat(self.cur.rain)); let zo = v3(0.66, 0.76, 0.90) * (g * 1.5); let ho = v3(0.80, 0.90, 1.0) * (g * 1.45); let k = sstep(0.25, 0.92, c);
        let nz = v3(0.0075, 0.0125, 0.027); let nh = v3(0.013, 0.021, 0.036); let mut zen = nz.lerp(zc.lerp(zo, k), day_); let mut hor = nh.lerp(hc.lerp(ho, k), day_);
        if self.cur.rad > 0.01 { let q = v3(0.62, 0.86, 0.38); let r = self.cur.rad; zen = zen.lerp(zen.mul(q) * 1.15, r); hor = hor.lerp(hor.mul(q) * 1.2, r) } if self.flash > 0. { let f = v3(0.8, 1., 0.6) * (self.flash * 1.6); zen += f; hor += f }
        let mk = sstep(-0.02, 0.12, moon.y) * (1. - day_) * clear; let gnd = (hor + sunk * (0.10 * el.max(0.))).mul(v3(0.24, 0.24, 0.225));
        let (sd, sc) = if up > 0.001 || moon.y < 0. { (if el > 0.03 { sun } else { v3(sun.x, 0.03, sun.z).norm() }, sunk) } else { (moon, v3(0.12, 0.17, 0.27) * mk) };
        Env { sun: sd, sunc: sc, day: day_, zen, hor, gnd, fog: self.cur.fog, wet: self.wet, snow: self.lay, cloud: c, wind: self.wind(), night: 1. - day_, inside: v3(0.011, 0.012, 0.014) * (0.4 + 0.6 * day_), aurora: (1. - day_) * clear * sstep(0.1, 0.5, noise2(day * 3.1, 1.) + 0.45), cloudpos: self.cloudpos, moon, moonk: mk, snowline: sat(self.lay * 0.4 + day * 0.004) }
    }
}
