//! Those who shine: people who stayed and took so much radiation that they stopped dying. `Mob::lys` = how bright, seconds into gathering a burst, seconds until the next may come, how swollen (0 starved and pale .. 1 swollen with bright sacs; the more swollen, the more radiation, the tougher and slower).
use crate::{audio::Snd, beast::{self, Sp}, cloth::*, combat::*, player::*, face::Head, game::*, m::*, mesh::{mat::*, *}, mob::*};
/// bare bodies come in six steps of swelling and four kinds of torn clothes, so that few are ever made
pub const STEPS: f32 = 5.;
fn lump(p: V3, s: f32) -> f32 { noise3(p * 9. + v3(s, 0., s)) * 0.65 + noise3(p * 21. + v3(0., s, 2.)) * 0.35 }
/// push the skin from vertex `st` in and out along its normal
fn press(b: &mut Mb, st: usize, f: impl Fn(V3, V3) -> f32) { for v in &mut b.v[st..] { let (p, n) = (a3(v.p), v3(v.n[0] as f32, v.n[1] as f32, v.n[2] as f32).norm()); v.p = (p + n * f(p, n)).a() } b.renorm(st as u32) }
fn g(x: f32) -> f32 { (-x * x).exp() }
/// what hunger leaves standing out on a chest: ribs, collarbones, breastbone, shoulder blades, spine; the belly falls in
fn bones(p: V3, n: V3) -> f32 {
    let (x, y) = (p.x.abs(), p.y); let front = sat(n.z * 1.6 + 0.35); let back = sat(-n.z * 1.6 + 0.2); let cage = sstep(1.06, 1.14, y + x * 0.30) * sstep(1.40, 1.33, y); let a = y + x * 0.42 * front - x * 0.25 * back;
    let rib = (a * TAU / 0.031).sin() * 0.0068 * cage * (1. - g((x - 0.) / 0.022) * front); let arch = g((y - 1.115 - 0.055 * (1. - sat(x / 0.11)) + x * 0.25) / 0.016) * 0.007 * front;
    let clav = g((y - 1.408 - x * 0.12) / 0.011) * sstep(0.015, 0.04, x) * front * 0.0095 - g((y - 1.432 - x * 0.1) / 0.014) * sstep(0.03, 0.06, x) * front * 0.011; let belly = -g((y - 1.045) / 0.075) * front * (0.036 - x * 0.1).max(0.) * 1.15;
    let hip = g((y - 0.965) / 0.024) * g((x - 0.115) / 0.035) * 0.013 * front; let spine = g(x / 0.014) * back * (0.005 + 0.005 * (y * TAU / 0.036).sin()); let blade = g((x - 0.085 + (y - 1.30) * 0.25) / 0.030) * g((y - 1.30) / 0.055) * back * 0.013; rib + arch + clav + belly + hip + spine + blade
}
pub fn body(f: f32, kind: u32, hi: bool) -> Mb {
    let mut mb = Mb::new(); let b = &mut mb; let kind = if f > 0.7 { 0 } else { kind }; let sd = 3.7 + kind as f32 * 5.1 + f * 9.; let thin = 1. - sat(f * 2.2); let fat = sstep(0.35, 1., f);
    let skin = mix3(0xd2caa6, 0xb4b8a0, f); let dark = mix3(0x8a8068, 0x2c2a22, sat(f * 2.5) * (1. - fat * 0.5)); let n = if hi { 40 } else { 16 };
    let to: Vec<R> = torso(0.1).iter().map(|q| { let y = q.c.y; let w = g((y - 1.12) / 0.17); let k = 1. - thin * lerp(0.10, 0.24, g((y - 1.05) / 0.10)); let neck = sstep(1.43, 1.475, y); R { x: q.x * lerp(k, 1., neck * 0.3) * (1. + fat * 0.16 * (1. - neck)) + fat * w * 0.05, f: q.f * k + fat * (w * 0.115 + g((y - 1.33) / 0.07) * 0.02), b: q.b * k + fat * (w * 0.02 + g((y - 1.36) / 0.07) * 0.055), ..*q } }).collect();
    let rough = |p: V3| lump(p, sd) * lerp(0.0035, 0.018, fat);
    b.m(skin, SKIN); let st = b.v.len(); loft(b, &cut(&to, 0.80, 1.475, if hi { 80 } else { 18 }, 0.), n, 0., 0., 1); press(b, st, |p, n| { let t = sstep(1.462, 1.43, p.y); (if hi { bones(p, n) * lerp(thin.max(0.35), 0., fat) } else { 0. } + rough(p)) * t });
    for x in [-1f32, 1.] { for q in 0..2 { let (x0, x1) = ([0.030, 0.014][q] * x, [0.052, 0.040][q] * x); let st = b.v.len(); for j in 0..=6 { let t = j as f32 / 6.; let c = v3(lerp(x0, x1, t), lerp(1.415, 1.485, t), lerp(0.058 - q as f32 * 0.004, 0.030, t) - thin * 0.006); bone(b, 2, 3, t * 0.7); for i in 0..=6 { let a = i as f32 / 6. * TAU; let d = v3(a.cos(), 0., a.sin()); b.vert(c + d * 0.0062, d, V2::default()); } } for k in 0..6u32 { for i in 0..6u32 { let a = st as u32 + k * 7 + i; let c = a + 7; b.i.extend([a, c, c + 1, a, c + 1, a + 1]) } } } } // sinews of the neck
    let limb_ = |b: &mut Mb, l: &[R], y0: f32, y1: f32, joint: f32, caps: u8, far: f32| { let v: Vec<R> = cut(l, y0, y1, if hi { 26 } else { 9 }, 0.).iter().map(|q| { let j = g((q.c.y - joint) / 0.035); let k = lerp(lerp(0.66, 0.90, j), 1., 1. - thin) * (1. + fat * 0.26); R { x: q.x * k, f: q.f * k + j * 0.004 * thin, b: q.b * k, ..*q } }).collect(); let (s0, st) = (b.v.len(), b.v.len()); loft(b, &v, if hi { 16 } else { 9 }, 0., 0., caps); let cx = v[v.len() / 2].c.x; press(b, st, |p, n| { let a = n.x.atan2(n.z); ((a * 3. + p.y * 16.).sin() * 0.0052 * thin.max(0.4) * (1. - fat) + rough(p)) * sstep(0., 0.02, (p.y - y0).min(if caps & 2 != 0 { y1 - p.y } else { 1. }).max(0.)) + if (p.x - cx).abs() > 9. { 1. } else { 0. } }); for v in &mut b.v[s0..] { let t = sstep(far, far - 0.28, v.p[1]); tone(&mut v.c, dark, t) } };
    for s in [1f32, -1.] {
        let a = arm(s, 0.1); b.m(skin, SKIN); limb_(b, &a, 0.875, 1.426, 1.125, 2, 1.16); let l = leg(s, 0.1); limb_(b, &l, 0.075, 0.93, 0.49, 0, 0.62);
        let st = b.v.len(); hand(b, s, skin, SKIN, hi, lerp(-0.0012, 0.004, fat)); for v in &mut b.v[st..] { let d = 0.885 - v.p[1]; if d > 0. { v.p[1] -= d * 0.24 * (1. - fat * 0.6) } tone(&mut v.c, dark, 1.) } b.m(skin, SKIN); let st = b.v.len(); boot(b, s, skin, SKIN, 0., skin); for v in &mut b.v[st..] { v.c[3] = SKIN; tone(&mut v.c, dark, 1.); if v.p[1] < 0.07 { v.p[0] = lerp(0.09 * s, v.p[0], 0.86); v.p[2] = lerp(-0.02, v.p[2], 0.84) } } if hi { for i in 0..5 { let u = i as f32; b.m(dark, SKIN); let o = if s > 0. { 17 } else { 20 }; bone(b, o, o, 0.); b.ball(v3((0.072 + u * 0.0145) * s, 0.016, 0.158 - u * u * 0.0032), v3(0.0095 - u * 0.0008, 0.010, 0.024), 8, 0.1, u) } }
        // what is left of the clothes
        let (cl, leg_) = [(0x3a2c26, 0.60), (0x2c3644, 0.16), (0x35302a, 0.22), (0x2e3a34, 0.40)][kind as usize % 4]; b.m(cl, CLOTH); rags(b, |b| { let v: Vec<R> = cut(&l, leg_, 0.93, if hi { 24 } else { 8 }, 0.).iter().map(|q| { let k = lerp(0.86, 1., 1. - thin) * (1. + fat * 0.26); R { x: q.x * k, f: q.f * k, b: q.b * k, ..*q }.grow(0.010) }).collect(); loft(b, &v, if hi { 20 } else { 10 }, if hi { 0.006 } else { 0. }, s * 3., 0) }, |p| lump(p, sd) + sat((p.y - leg_) / 0.10) * 1.2 - 0.62 + sstep(0.8, 0.9, p.y));
        if kind > 0 { let y0 = [0., 1.27, 0.99, 1.16][kind as usize % 4] + s * 0.05; rags(b, |b| { let v: Vec<R> = cut(&a, y0, 1.43, if hi { 18 } else { 7 }, 0.).iter().map(|q| R { x: q.x * lerp(0.84, 1., 1. - thin), f: q.f * lerp(0.84, 1., 1. - thin), b: q.b * lerp(0.84, 1., 1. - thin), ..*q }.grow(0.009)).collect(); loft(b, &v, if hi { 18 } else { 9 }, if hi { 0.006 } else { 0. }, s * 7., 2) }, |p| lump(p, sd + 2.) + sat((p.y - y0) / 0.10) * 1.1 - 0.50) }
    }
    let cl = [0x3a2c26, 0x2c3644, 0x35302a, 0x2e3a34][kind as usize % 4]; b.m(cl, CLOTH); let (m, top) = (if hi { 36 } else { 14 }, if kind == 0 { 0.955 } else { 1.43 }); rags(b, |b| loft(b, &cut(&to, 0.80, top, if hi { 34 } else { 10 }, 0.009), m, if hi { 0.006 } else { 0. }, 5., 1), |p| if p.y < 0.94 { 1. } else if kind == 0 { lump(p, sd) + 0.6 } else { lump(p, sd + 4.) + 0.30 - g((p.x - 0.05) / 0.07) * 0.75 * sat(p.z * 20.) * sstep(0.98, 1.1, p.y) });
    b.m(0x241a14, LEATHER); loft(b, &[at(&to, 0.935).grow(0.011), at(&to, 0.938).grow(0.016), at(&to, 0.962).grow(0.016), at(&to, 0.965).grow(0.011)], m, 0., 0., 0);
    // sacs: first a few on shoulders and neck, then heaps of them
    let mut r = Rng::new(77 + (f * 50.) as u32); let k = sstep(0.30, 1., f); let sac = |b: &mut Mb, c: V3, z: f32, bo: u8, sd: f32| { bone(b, bo, bo, 0.); b.m(0xf4ff20, SKIN); b.ball(c, v3(z, z * 0.92, z), if hi { 14 } else { 8 }, 0.22, sd) };
    if k > 0. { let big = lerp(0.016, 0.052, k); let heap = |b: &mut Mb, r: &mut Rng, n: f32, y: (f32, f32), a: (f32, f32), z: f32| for _ in 0..(n * k) as i32 { let y = r.r(y.0, y.1); let (p, d) = at(&to, y).p(r.r(a.0, a.1)); let z = z * big * r.r(0.35, 1.1); let s = r.f() * 40.; sac(b, p - d * z * 0.25, z, if y < 1.02 { 0 } else if y < 1.2 { 1 } else { 2 }, s) };
        heap(b, &mut r, 40., (1.02, 1.44), (-3.1, 3.1), 0.32); heap(b, &mut r, 20., (1.31, 1.44), (-0.5, 0.9), 1.); heap(b, &mut r, 9., (1.34, 1.44), (2.4, 3.9), 0.9); heap(b, &mut r, 13., (1.0, 1.2), (0.7, 2.3), 1.15); heap(b, &mut r, 15., (1.15, 1.42), (-2.6, -0.5), 1.1); heap(b, &mut r, 5., (1.02, 1.2), (-0.3, 0.5), 0.8);
        for (l, n, y, bo, z) in [(arm(1., 0.1), 6., (1.2, 1.38), 5u8, 0.75), (arm(-1., 0.1), 3., (1.0, 1.1), 11, 0.5), (arm(-1., 0.1), 4., (1.22, 1.38), 10, 0.7), (leg(1., 0.1), 7., (0.56, 0.78), 15, 0.95), (leg(-1., 0.1), 3., (0.24, 0.42), 19, 0.6)] { for _ in 0..(n * k) as i32 { let (p, d) = at(&l, r.r(y.0, y.1)).grow(fat * 0.012).p(r.r(0., 3.4)); let z = z * big * r.r(0.4, 1.1); let s = r.f() * 40.; sac(b, p - d * z * 0.25, z, bo, s) } } }
    b.b = [0; 4]; mb
}
fn mix3(a: u32, b: u32, t: f32) -> u32 { let (a, b) = (rgb(a), rgb(b)); let q = |i: usize| lerp(a[i] as f32, b[i] as f32, t) as u32; q(0) << 16 | q(1) << 8 | q(2) }
fn tone(c: &mut [u8; 4], to: u32, t: f32) { let o = rgb(to); for i in 0..3 { c[i] = lerp(c[i] as f32, o[i] as f32, t) as u8 } }
/// cloth with pieces gone: triangles where `keep` is below zero are left out
fn rags(b: &mut Mb, f: impl FnOnce(&mut Mb), keep: impl Fn(V3) -> f32) { let i = b.i.len(); f(b); let t = b.i.split_off(i); for t in t.chunks(3) { let c = t.iter().fold(O, |a, k| a + a3(b.v[*k as usize].p)) / 3.; if keep(c) > 0. { b.i.extend(t) } } }
/// the nose rots away first: what stood out is pressed flat and two dark holes are left; gives back where its tip was, for `hole`
pub fn noseless(h: &mut Head) -> [f32; 3] {
    let ey = h.eye_l[1]; let tip = h.skin.v.iter().filter(|v| v.p[0].abs() < 0.008 && v.p[1] < ey - 0.018 && v.p[1] > ey - 0.056).fold([0f32; 3], |a, v| if v.p[2] > a[2] { v.p } else { a }); if tip[2] == 0. { return tip }
    for v in &mut h.skin.v { let (x, y) = (v.p[0], v.p[1] - tip[1]); let w = g(x / 0.021) * sstep(-0.018, -0.006, y) * sstep(0.040, 0.020, y); let zr = tip[2] - 0.021 + y.max(0.) * 0.16; if v.p[2] > zr { v.p[2] = lerp(v.p[2], zr, sat(w * 1.25)) } v.p[2] -= hole(x, y) * 0.011; let e = g((x.abs() - h.eye_l[0].abs()) / 0.019) * g((v.p[1] - ey) / 0.015); v.p[2] -= e * 0.0015; let ch = g((x.abs() - 0.046) / 0.016) * g((y + 0.016) / 0.022); v.p[2] -= ch * 0.006; v.p[0] -= x.signum() * ch * 0.003 }
    let mut n = vec![[0f32; 3]; h.skin.v.len()]; let key = |p: [f32; 3]| p.map(|x| (x * 8000.).round() as i32); let mut first = std::collections::HashMap::new(); let id: Vec<usize> = h.skin.v.iter().enumerate().map(|(i, v)| *first.entry(key(v.p)).or_insert(i)).collect();
    for t in h.skin.i.chunks(3) { let [a, b, c] = [0, 1, 2].map(|k| a3(h.skin.v[t[k] as usize].p)); let q = (b - a).cross(c - a); for k in t { let e = &mut n[id[*k as usize]]; e[0] += q.x; e[1] += q.y; e[2] += q.z } }
    for (i, v) in h.skin.v.iter_mut().enumerate() { let y = v.p[1] - tip[1]; if v.p[0].abs() < 0.07 && y.abs() < 0.07 && v.p[2] > tip[2] - 0.07 { let q = a3(n[id[i]]); if q.len() > 0. { let q = q.norm(); if q.dot(a3(v.n)) > -0.3 { v.n = q.a() } } } }
    tip
}
/// how deep in one of the two holes, 0..1
pub fn hole(x: f32, y: f32) -> f32 { let y = y - 0.007; g((x.abs() - 0.0052 + y.max(0.) * 0.22) / 0.0044) * g(y / if y > 0. { 0.013 } else { 0.007 }) }
impl Mob {
    pub fn lysa(id: u32, pos: V3, yaw: f32, seed: u32, f: f32) -> Mob {
        let r = Rng::new(seed ^ 0x51); let d = beast::def(Sp::Lysa); let f = sat(f); let st = (f * STEPS).round(); let mut m = Mob::folk(id, Fac::Ohad, pos, yaw, 700 + seed % 3 + st as u32 * 3);
        m.k = Sp::Lysa; m.fac = Fac::Wild; m.name = d.name.into(); m.fit = format!("lysa{}", st as u32 * 10 + seed / 3 % 4); m.fem = 0.; m.fat = 0.; m.wep = None; m.hat = ""; m.hp = d.hp * lerp(0.75, 1.75, f) * r.r(0.9, 1.1); m.mhp = m.hp; m.arm = d.arm * lerp(0.5, 2., f); m.t = r.f() * 90.; m.voice *= lerp(1., 0.68, f); m.tint = [1.; 3]; m.lys = [0.45, 0., 0., f]; m.leash = 30.; m.sc = lerp(0.98, 1.07, f);
        if let Some(q) = &mut m.face { q.hair_style = 0; q.beard_style = 0; q.weight = lerp(-1.8, 1.2, f); q.cheek_fullness = lerp(-2., 0.6, f); q.cheekbone = 1.5; q.eye_depth = 2.; q.burn = 1.3; q.scars = 1.; q.dirt = 0.6; q.age = 0.95; q.brow_thickness = -2.; q.upper_lip = -2.; q.lower_lip = -1.8; q.asymmetry = 1.3; q.makeup = 0. } m
    }
}
impl Game {
    /// brightness, the burst when badly hurt, mending each other, and the sacs that go when a swollen one dies
    pub fn lysar(&mut self, dt: f32) {
        for i in 0..self.mobs.len() {
            let m = &mut self.mobs[i]; if !m.lit() || m.near > 70. { continue } let (near, up, f) = (m.near, !m.dead(), m.lys[3]); m.wild = damp(m.wild, if !up || m.lys[1] > 0. { 0. } else if m.st == St::Fight { lerp(1., 0.7, f) } else { 0. }, 5., dt); if up && m.st != St::Sleep && near < 40. && self.r.p(dt * if m.st == St::Fight { 1.6 } else { 0.35 }) { /* a jerk through the whole body */ m.flinch = v3(self.r.s(0.35), self.r.s(0.7), self.r.s(0.45)) } let low = m.hp < m.mhp * 0.5;
            let w = if !up { 0.12 } else if m.lys[1] > 0. { 1. + m.lys[1] * 1.8 } else if m.st == St::Fight { 1. } else { 0.75 }; m.lys[0] = damp(m.lys[0], w * (0.88 + 0.12 * noise2(m.t * 1.3, m.seed)), if up { 3. } else { 0.25 }, dt);
            if !up { m.lys[1] = 0.; if m.lys[2] >= 0. { m.lys[2] = -1.; if f > 0.6 && near < 40. { self.surge(i, 0.55, false) } } continue } m.lys[2] = (m.lys[2] - dt).max(0.);
            if m.lys[1] == 0. && m.st == St::Fight && low && m.lys[2] <= 0. && near < 10. { m.lys[1] = 0.01; m.path.clear(); m.swing = 0.; let (p, v) = (m.head(), m.voice); self.snd(Snd::Moan, Some(p), 1.3, v * 1.5) }
            let m = &mut self.mobs[i]; if m.lys[1] > 0. { m.lys[1] += dt; if m.lys[1] > 1.3 { m.lys[1] = 0.; m.lys[2] = 16.; self.surge(i, 1., true) } } else if near < 12. && m.st != St::Fight && self.r.p(dt * 0.07) { let (p, v) = (m.head(), m.voice); self.snd(Snd::Moan, Some(p), 0.35, v) }
        }
    }
    fn surge(&mut self, i: usize, pow: f32, mend: bool) {
        let (c, f) = (self.mobs[i].chest(), self.mobs[i].lys[3]); let far = lerp(6.5, 11., f); let col = v3(0.70, 1., 0.35); if mend { for m in &mut self.mobs { if m.lit() && !m.dead() && m.pos.dist(c) < far + 2. { m.hp = (m.hp + m.mhp * 0.35).min(m.mhp) } } }
        self.fx.flash(c, col * (9. * pow), far + 5., 0.5); let mut r = self.r.clone(); self.fx.sparks(&mut r, c, UP * 0.2, 40, col * 1.4); self.fx.puff(&mut r, c, UP * 0.1, v3(0.18, 0.34, 0.10), 16, 2.6); self.r = r; self.snd(Snd::Zap, Some(c), 1.2 * pow, 0.55); self.snd(Snd::Whoosh, Some(c), 1.1, 0.5);
        let d = self.p.eye().dist(c); let see = self.w.phys.sees(&self.w.map, c, self.p.eye()); if d < far && self.p.dead == 0. && !self.god { let k = pow * (1. - d / far) * if see { 1. } else { 0.3 }; self.p.rad = (self.p.rad + lerp(80., 260., f) * k * (1. - self.p.radres())).min(1000.); if see { self.hurt_me(lerp(10., 26., f) * k, TORSO, Some(c), false) } self.shake = self.shake.max(0.5 * k) }
    }
}
