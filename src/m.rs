//! Small maths library: vectors, matrices, random numbers and noise.
use std::ops::*;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 { pub x: f32, pub y: f32 }
pub const fn v3(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
pub const fn v2(x: f32, y: f32) -> V2 { V2 { x, y } }
pub const UP: V3 = v3(0., 1., 0.);
pub const O: V3 = v3(0., 0., 0.);
pub const PI: f32 = std::f32::consts::PI;
pub const TAU: f32 = PI * 2.;
macro_rules! ops { ($t:ident, $($f:ident)*) => {
    impl Add for $t { type Output = $t; #[inline] fn add(self, o: $t) -> $t { $t { $($f: self.$f + o.$f),* } } }
    impl Sub for $t { type Output = $t; #[inline] fn sub(self, o: $t) -> $t { $t { $($f: self.$f - o.$f),* } } }
    impl Mul<f32> for $t { type Output = $t; #[inline] fn mul(self, o: f32) -> $t { $t { $($f: self.$f * o),* } } }
    impl Div<f32> for $t { type Output = $t; #[inline] fn div(self, o: f32) -> $t { self * (1. / o) } }
    impl Neg for $t { type Output = $t; #[inline] fn neg(self) -> $t { $t { $($f: -self.$f),* } } }
    impl AddAssign for $t { #[inline] fn add_assign(&mut self, o: $t) { *self = *self + o } }
    impl SubAssign for $t { #[inline] fn sub_assign(&mut self, o: $t) { *self = *self - o } }
    impl MulAssign<f32> for $t { #[inline] fn mul_assign(&mut self, o: f32) { *self = *self * o } }
    impl $t {
        #[inline] pub fn dot(self, o: $t) -> f32 { 0. $(+ self.$f * o.$f)* }
        #[inline] pub fn len2(self) -> f32 { self.dot(self) }
        #[inline] pub fn len(self) -> f32 { self.len2().sqrt() }
        #[inline] pub fn norm(self) -> $t { let l = self.len(); if l > 1e-9 { self / l } else { self } }
        #[inline] pub fn dist(self, o: $t) -> f32 { (self - o).len() }
        #[inline] pub fn lerp(self, o: $t, t: f32) -> $t { self + (o - self) * t }
    }
} }
ops!(V3, x y z); ops!(V2, x y);
impl V3 {
    #[inline] pub fn cross(self, o: V3) -> V3 { v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    #[inline] pub fn xz(self) -> V2 { v2(self.x, self.z) }
    #[inline] pub fn flat(self) -> V3 { v3(self.x, 0., self.z) }
    #[inline] pub fn mul(self, o: V3) -> V3 { v3(self.x * o.x, self.y * o.y, self.z * o.z) }
    pub fn a(self) -> [f32; 3] { [self.x, self.y, self.z] }
    pub fn min(self, o: V3) -> V3 { v3(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z)) }
    pub fn max(self, o: V3) -> V3 { v3(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z)) }
    pub fn y(self, y: f32) -> V3 { v3(self.x, y, self.z) }
}
impl V2 {
    #[inline] pub fn cross(self, o: V2) -> f32 { self.x * o.y - self.y * o.x }
    #[inline] pub fn perp(self) -> V2 { v2(-self.y, self.x) }
    #[inline] pub fn y(self, y: f32) -> V3 { v3(self.x, y, self.y) }
}
pub fn a3(a: [f32; 3]) -> V3 { v3(a[0], a[1], a[2]) }
/// Affine transform: three axis columns and an origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct T { pub x: V3, pub y: V3, pub z: V3, pub o: V3 }
pub const ID: T = T { x: v3(1., 0., 0.), y: UP, z: v3(0., 0., 1.), o: O };
impl Default for T { fn default() -> T { ID } }
impl T {
    pub fn at(o: V3) -> T { T { o, ..ID } }
    pub fn yaw(a: f32) -> T { let (s, c) = a.sin_cos(); T { x: v3(c, 0., -s), y: UP, z: v3(s, 0., c), o: O } }
    pub fn rx(a: f32) -> T { let (s, c) = a.sin_cos(); T { x: v3(1., 0., 0.), y: v3(0., c, s), z: v3(0., -s, c), o: O } }
    pub fn rz(a: f32) -> T { let (s, c) = a.sin_cos(); T { x: v3(c, s, 0.), y: v3(-s, c, 0.), z: v3(0., 0., 1.), o: O } }
    pub fn new(o: V3, yaw: f32) -> T { T { o, ..T::yaw(yaw) } }
    pub fn ypr(o: V3, yaw: f32, pitch: f32, roll: f32) -> T { T { o, ..T::yaw(yaw) * T::rx(pitch) * T::rz(roll) } }
    pub fn scale(s: V3) -> T { T { x: v3(s.x, 0., 0.), y: v3(0., s.y, 0.), z: v3(0., 0., s.z), o: O } }
    pub fn sc(s: f32) -> T { T::scale(v3(s, s, s)) }
    #[inline] pub fn d(&self, v: V3) -> V3 { self.x * v.x + self.y * v.y + self.z * v.z }
    #[inline] pub fn p(&self, v: V3) -> V3 { self.d(v) + self.o }
    /// inverse for orthonormal transforms
    #[inline] pub fn ip(&self, v: V3) -> V3 { self.id(v - self.o) }
    #[inline] pub fn id(&self, v: V3) -> V3 { v3(self.x.dot(v), self.y.dot(v), self.z.dot(v)) }
    pub fn inv(&self) -> T { let r = T { x: v3(self.x.x, self.y.x, self.z.x), y: v3(self.x.y, self.y.y, self.z.y), z: v3(self.x.z, self.y.z, self.z.z), o: O }; T { o: -r.d(self.o), ..r } }
    /// rotation taking +Y to d
    pub fn along(o: V3, d: V3) -> T { let y = d.norm(); let r = if y.y.abs() > 0.95 { v3(1., 0., 0.) } else { UP }; let x = r.cross(y).norm(); T { x, y, z: x.cross(y), o } }
    /// rotation taking +Z to d, Y kept near up
    pub fn look(o: V3, d: V3) -> T { let z = d.norm(); let x = if z.y.abs() > 0.999 { v3(1., 0., 0.) } else { UP.cross(z).norm() }; T { x, y: z.cross(x), z, o } }
    pub fn lerp(&self, b: &T, t: f32) -> T { let z = self.z.lerp(b.z, t).norm(); let x = self.y.lerp(b.y, t).cross(z).norm(); T { x, y: z.cross(x), z, o: self.o.lerp(b.o, t) } }
    pub fn rows(&self) -> [f32; 12] { [self.x.x, self.y.x, self.z.x, self.o.x, self.x.y, self.y.y, self.z.y, self.o.y, self.x.z, self.y.z, self.z.z, self.o.z] }
}
impl Mul for T { type Output = T; #[inline] fn mul(self, b: T) -> T { T { x: self.d(b.x), y: self.d(b.y), z: self.d(b.z), o: self.p(b.o) } } }
/// 4x4 matrix, column major.
#[derive(Clone, Copy, Debug)]
pub struct M4(pub [f32; 16]);
impl M4 {
    pub fn view(cam: &T) -> M4 { // camera looks along +z of cam, x is right-hand => negate
        let (r, u, f, o) = (-cam.x, cam.y, cam.z, cam.o);
        M4([r.x, u.x, -f.x, 0., r.y, u.y, -f.y, 0., r.z, u.z, -f.z, 0., -r.dot(o), -u.dot(o), f.dot(o), 1.])
    }
    pub fn persp(fovy: f32, asp: f32, n: f32, f: f32) -> M4 { let t = 1. / (fovy / 2.).tan(); let mut m = [0.; 16]; m[0] = t / asp; m[5] = t; m[10] = (f + n) / (n - f); m[11] = -1.; m[14] = 2. * f * n / (n - f); M4(m) }
    pub fn ortho(w: f32, h: f32, n: f32, f: f32) -> M4 { let mut m = [0.; 16]; m[0] = 1. / w; m[5] = 1. / h; m[10] = -2. / (f - n); m[14] = -(f + n) / (f - n); m[15] = 1.; M4(m) }
    pub fn p(&self, v: V3) -> [f32; 4] { let m = &self.0; [0, 1, 2, 3].map(|i| m[i] * v.x + m[4 + i] * v.y + m[8 + i] * v.z + m[12 + i]) }
    pub fn planes(&self) -> [[f32; 4]; 6] {
        let m = &self.0; let r = |i: usize| [m[i], m[4 + i], m[8 + i], m[12 + i]]; let w = r(3);
        let mut o = [[0.; 4]; 6];
        for i in 0..3 { let a = r(i); for k in 0..4 { o[i * 2][k] = w[k] + a[k]; o[i * 2 + 1][k] = w[k] - a[k]; } }
        for p in o.iter_mut() { let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt(); for k in 0..4 { p[k] /= l } } o
    }
}
impl Mul for M4 { type Output = M4; fn mul(self, b: M4) -> M4 { let mut o = [0.; 16]; for c in 0..4 { for r in 0..4 { for k in 0..4 { o[c * 4 + r] += self.0[k * 4 + r] * b.0[c * 4 + k] } } } M4(o) } }
pub fn sphere_in(pl: &[[f32; 4]; 6], c: V3, r: f32) -> bool { pl.iter().all(|p| p[0] * c.x + p[1] * c.y + p[2] * c.z + p[3] > -r) }

#[inline] pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
#[inline] pub fn sat(x: f32) -> f32 { x.clamp(0., 1.) }
#[inline] pub fn sstep(a: f32, b: f32, x: f32) -> f32 { let t = sat((x - a) / (b - a)); t * t * (3. - 2. * t) }
/// frame-rate independent approach
#[inline] pub fn damp(a: f32, b: f32, k: f32, dt: f32) -> f32 { b + (a - b) * (-k * dt).exp() }
pub fn ang(mut a: f32) -> f32 { a %= TAU; if a > PI { a - TAU } else if a < -PI { a + TAU } else { a } }

#[inline] pub fn hash(mut x: u32) -> u32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb352d); x ^= x >> 15; x = x.wrapping_mul(0x846ca68b); x ^ (x >> 16) }
#[inline] pub fn hash2(a: i32, b: i32) -> u32 { hash((a as u32).wrapping_mul(0x9e3779b1) ^ hash(b as u32)) }
#[inline] pub fn hash3(a: i32, b: i32, c: i32) -> u32 { hash2(hash2(a, b) as i32, c) }
#[inline] pub fn h01(h: u32) -> f32 { (h >> 8) as f32 / 16777216. }
/// random numbers; the state sits in a cell so that several draws fit in one expression
#[derive(Clone, Debug)]
pub struct Rng(pub std::cell::Cell<u32>);
impl Rng {
    pub fn new(s: u32) -> Rng { Rng(std::cell::Cell::new(hash(s ^ 0x5bd1e995) | 1)) }
    #[inline] pub fn u(&self) -> u32 { let v = self.0.get().wrapping_add(0x9e3779b9); self.0.set(v); hash(v) }
    #[inline] pub fn f(&self) -> f32 { h01(self.u()) }
    #[inline] pub fn r(&self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    #[inline] pub fn s(&self, a: f32) -> f32 { self.r(-a, a) }
    #[inline] pub fn n(&self, n: usize) -> usize { if n == 0 { 0 } else { self.u() as usize % n } }
    #[inline] pub fn p(&self, p: f32) -> bool { self.f() < p }
    pub fn pick<'a, X>(&self, a: &'a [X]) -> &'a X { &a[self.n(a.len())] }
    pub fn dir(&self) -> V3 { let z = self.s(1.); let a = self.f() * TAU; let r = (1. - z * z).sqrt(); v3(r * a.cos(), z, r * a.sin()) }
}
/// smooth value noise in -1..1
pub fn noise3(p: V3) -> f32 {
    let (fx, fy, fz) = (p.x.floor(), p.y.floor(), p.z.floor()); let (ix, iy, iz) = (fx as i32, fy as i32, fz as i32);
    let s = |t: f32| t * t * (3. - 2. * t); let (u, v, w) = (s(p.x - fx), s(p.y - fy), s(p.z - fz));
    let c = |a, b, d| h01(hash3(ix + a, iy + b, iz + d));
    lerp(lerp(lerp(c(0, 0, 0), c(1, 0, 0), u), lerp(c(0, 1, 0), c(1, 1, 0), u), v), lerp(lerp(c(0, 0, 1), c(1, 0, 1), u), lerp(c(0, 1, 1), c(1, 1, 1), u), v), w) * 2. - 1.
}
pub fn noise2(x: f32, y: f32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor()); let (ix, iy) = (fx as i32, fy as i32); let s = |t: f32| t * t * (3. - 2. * t); let (u, v) = (s(x - fx), s(y - fy));
    let c = |a, b| h01(hash2(ix + a, iy + b));
    lerp(lerp(c(0, 0), c(1, 0), u), lerp(c(0, 1), c(1, 1), u), v) * 2. - 1.
}
pub fn fbm2(x: f32, y: f32, o: u32) -> f32 { let (mut a, mut s, mut f) = (0.5, 0., 1.); for i in 0..o { s += a * noise2(x * f + i as f32 * 17.3, y * f); a *= 0.5; f *= 2.03 } s }

pub fn poly_in(r: &[V2], p: V2) -> bool {
    let mut c = false; let mut j = r.len() - 1;
    for i in 0..r.len() { let (a, b) = (r[j], r[i]); if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x { c = !c } j = i } c
}
pub fn seg_dist(a: V2, b: V2, p: V2) -> (f32, f32) { let d = b - a; let t = sat((p - a).dot(d) / d.len2().max(1e-9)); ((a + d * t - p).len(), t) }
pub fn poly_dist(r: &[V2], p: V2) -> f32 { let mut m = f32::MAX; let mut j = r.len() - 1; for i in 0..r.len() { m = m.min(seg_dist(r[j], r[i], p).0); j = i } m }
/// signed area, positive for the orientation used by the building outlines
pub fn poly_area(r: &[V2]) -> f32 { let mut s = 0.; let mut j = r.len() - 1; for i in 0..r.len() { s += r[j].cross(r[i]); j = i } s / 2. }
pub fn ear_clip(p: &[V2]) -> Vec<[usize; 3]> {
    let mut ix: Vec<usize> = (0..p.len()).collect(); let mut o = vec![]; if p.len() < 3 { return o } if poly_area(p) < 0. { ix.reverse() }
    let mut guard = 0;
    while ix.len() > 3 && guard < 2000 {
        let n = ix.len(); let mut cut = None;
        for i in 0..n {
            let (a, b, c) = (p[ix[(i + n - 1) % n]], p[ix[i]], p[ix[(i + 1) % n]]); if (b - a).cross(c - b) <= 1e-7 { continue }
            if ix.iter().all(|&k| { let q = p[k]; q == a || q == b || q == c || !((b - a).cross(q - a) >= 0. && (c - b).cross(q - b) >= 0. && (a - c).cross(q - c) >= 0.) }) { cut = Some(i); break }
        }
        let i = cut.unwrap_or(0); if cut.is_some() { o.push([ix[(i + n - 1) % n], ix[i], ix[(i + 1) % n]]) } ix.remove(i); guard += 1;
    }
    if ix.len() == 3 { o.push([ix[0], ix[1], ix[2]]) } o
}
/// clip a polygon by a convex rectangle in its own frame
pub fn clip_rect(p: &[V2], x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<V2> {
    let mut v = p.to_vec();
    for k in 0..4 {
        let f = |q: V2| match k { 0 => q.x - x0, 1 => x1 - q.x, 2 => q.y - y0, _ => y1 - q.y }; let mut o = Vec::with_capacity(v.len() + 2);
        for i in 0..v.len() { let (a, b) = (v[i], v[(i + 1) % v.len()]); let (fa, fb) = (f(a), f(b)); if fa >= 0. { o.push(a) } if (fa >= 0.) != (fb >= 0.) { o.push(a.lerp(b, fa / (fa - fb))) } }
        v = o; if v.len() < 3 { return vec![] }
    } v
}
/// where a spring that never overshoots is after `dt`: (distance left, speed)
pub fn ease(x: f32, v: f32, w: f32, dt: f32) -> (f32, f32) { let k = v + w * x; let e = (-w * dt).exp(); ((x + k * dt) * e, (v - w * k * dt) * e) }
/// the random dots the shaders read (`tVn`), and their smooth noise worked out here, so that code and picture agree
pub fn dots() -> &'static [u8] { static mut D: Vec<u8> = vec![]; unsafe { let d = &mut *std::ptr::addr_of_mut!(D); if d.is_empty() { let r = Rng::new(77); *d = (0..65536).map(|_| (r.f() * 255.99) as u8).collect() } d } }
pub fn vt(x: f32, y: f32) -> f32 { let d = dots(); let (i, j) = (x.floor(), y.floor()); let s = |f: f32| f * f * (3. - 2. * f); let (u, v) = (s(x - i), s(y - j)); let g = |a: i32, b: i32| d[((j as i32 + b) & 255) as usize * 256 + ((i as i32 + a) & 255) as usize] as f32 / 255.; lerp(lerp(g(0, 0), g(1, 0), u), lerp(g(0, 1), g(1, 1), u), v) }
