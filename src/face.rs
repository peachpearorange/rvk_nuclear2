//! RVK procedural portrait. Construction distances are millimetres until emission.
use std::f32::consts::{PI, TAU};
pub type V = [f32; 3];
type R = [f32; 4];
const STILL: R = [0.; 4];
pub fn add(a: V, b: V) -> V { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mul(a: V, b: f32) -> V { [a[0] * b, a[1] * b, a[2] * b] }
pub fn dot(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0]]
}

pub fn unit(a: V) -> V { mul(a, 1. / dot(a, a).max(1e-25).sqrt()) }
pub fn sat(x: f32) -> f32 { x.clamp(0., 1.) }
pub fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn lerp(a: V, b: V, t: f32) -> V { add(a, mul(sub(b, a), t)) }
fn sm(a: f32, b: f32, x: f32) -> f32 {
    let t = sat((x - a) / (b - a));
    t * t * (3. - 2. * t)
}

fn sq(x: f32) -> f32 { x * x }
fn g(x: f32) -> f32 { sq((1. - 0.36 * x * x).max(0.)) }
fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}

struct Dice(u32);
impl Dice {
    fn u(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e3779b9);
        hash(self.0) as f32 / 4294967296.
    }
    fn r(&mut self) -> f32 { self.u() * 2. - 1. }
    fn n(&mut self) -> f32 {
        ((self.r() + self.r() + self.r()) * 0.49).clamp(-1., 1.)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Face {
    pub skull_width: f32,
    pub height: f32,
    pub depth: f32,
    pub forehead_slope: f32,
    pub brow_ridge: f32,
    pub eye_size: f32,
    pub eye_spacing: f32,
    pub eye_depth: f32,
    pub eye_tilt: f32,
    pub hooding: f32,
    pub nose_length: f32,
    pub nose_width: f32,
    pub bridge: f32,
    pub tip: f32,
    pub hump: f32,
    pub nostrils: f32,
    pub cheekbone: f32,
    pub cheek_fullness: f32,
    pub jaw_width: f32,
    pub jaw_angle: f32,
    pub chin_height: f32,
    pub chin_projection: f32,
    pub cleft: f32,
    pub mouth_width: f32,
    pub upper_lip: f32,
    pub lower_lip: f32,
    pub philtrum: f32,
    pub ear_size: f32,
    pub ear_flare: f32,
    pub neck_thickness: f32,
    pub asymmetry: f32,
    pub age: f32,
    pub weight: f32,
    pub sex: f32,
    pub skin_tone: f32,
    pub redness: f32,
    pub freckles: f32,
    pub dirt: f32,
    pub scars: f32,
    pub burn: f32,
    pub stubble: f32,
    pub makeup: f32,
    pub hair_style: u8,
    pub hair_colour: f32,
    pub grey: f32,
    pub red: f32,
    pub beard_style: u8,
    pub brow_thickness: f32,
    pub eye_colour: f32,
    pub seed: u32,
}

impl Face {
    /// Deterministic adult population. Age runs from young adult (0) to elderly (1).
    pub fn random(seed: u32, female: bool, age: f32) -> Self {
        let mut d = Dice(seed);
        let age = sat(age);
        let sex = female as u8 as f32;
        let m = 1. - 2. * sex;
        let tone =
            if d.u() < 0.17 {
                0.35 + 0.65 * d.u()
            } else { 0.05 + 0.31 * d.u() };
        let wide = d.n();
        let fat = d.n();
        let nose = d.n();
        let lip = d.n() + tone * 0.42;
        let hair_style =
            if female {
                [3, 4, 5, 5, 6, 6, 7, 8, 9, 13, 14,
                            15][(d.u() * 12.) as usize % 12]
            } else if d.u() < age * 0.27 {
                if d.r() > 0. { 0 } else { 12 }
            } else {
                [1, 1, 2, 2, 3, 3, 4, 4, 5, 6, 9, 10, 11, 13,
                            14][(d.u() * 15.) as usize % 15]
            };
        let beard_style =
            if female {
                0
            } else {
                [0, 0, 0, 1, 1, 2, 3, 4, 4, 5][(d.u() * 10.) as usize % 10]
            };
        Self {
            seed,
            age,
            sex,
            weight: fat,
            skull_width: wide,
            height: d.n() - wide * 0.3,
            depth: d.n(),
            forehead_slope: d.n() + m * 0.2,
            brow_ridge: d.n() + m * 0.32,
            eye_size: d.n() - m * 0.19,
            eye_spacing: d.n() + wide * 0.3,
            eye_depth: d.n() + m * 0.2,
            eye_tilt: d.n(),
            hooding: d.n() + age * 0.6,
            nose_length: nose + age * 0.28,
            nose_width: d.n() + tone * 0.5 + m * 0.15,
            bridge: d.n() + nose * 0.3 - tone * 0.35,
            tip: d.n() - age * 0.3,
            hump: d.n() + nose * 0.18,
            nostrils: d.n(),
            cheekbone: d.n(),
            cheek_fullness: d.n() + fat * 0.62,
            jaw_width: d.n() + wide * 0.4 + m * 0.36,
            jaw_angle: d.n(),
            chin_height: d.n() + m * 0.16,
            chin_projection: d.n() + m * 0.14,
            cleft: d.r(),
            mouth_width: d.n(),
            upper_lip: lip + d.n() * 0.5 - m * 0.2 - age * 0.4,
            lower_lip: lip + d.n() * 0.45 - m * 0.16 - age * 0.26,
            philtrum: d.n(),
            ear_size: d.n() + age * 0.46,
            ear_flare: d.n(),
            neck_thickness: d.n() + fat * 0.5 + m * 0.45,
            asymmetry: d.r(),
            skin_tone: tone,
            redness: d.u(),
            freckles: sq(d.u()),
            dirt: sq(d.u()) * 0.7,
            scars: if d.u() < 0.23 { d.u() } else { 0. },
            burn: if d.u() < 0.06 { d.u() } else { 0. },
            beard_style,
            stubble: if beard_style == 1 {
                0.95
            } else if female { 0. } else { d.u() * 0.5 },
            makeup: sex * sq(d.u()),
            hair_style,
            hair_colour: sat(d.u() * 0.95 + tone * 0.48),
            red: if d.u() < 0.09 { 0.5 + 0.5 * d.u() } else { 0. },
            grey: sat((age - 0.44) * 2. + d.n() * 0.36),
            brow_thickness: d.n() + m * 0.32,
            eye_colour: sat(d.u() + tone * 0.44 - 0.12),
        }
    }
}

#[derive(Clone, Copy)]
pub struct FV {
    pub p: V,
    pub n: V,
    pub uv: [f32; 2],
    pub rig: R,
}

#[derive(Default)]
pub struct Part {
    pub v: Vec<FV>,
    pub i: Vec<u32>,
}

#[derive(Default)]
pub struct Head {
    pub skin: Part,
    pub eyes: Part,
    pub mouth: Part,
    pub hair: Part,
    pub eye_l: V,
    pub eye_r: V,
    pub jaw_pivot: V,
}

impl Part {
    fn vert(&mut self, p: V, uv: [f32; 2], rig: R) -> u32 {
        let i = self.v.len() as u32;
        self.v.push(FV { p: mul(p, 0.001), uv, n: [0.; 3], rig });
        i
    }
    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32, flip: bool) {
        if flip {
            self.i.extend([a, d, b, b, d, c])
        } else { self.i.extend([a, b, d, b, c, d]) }
    }
    fn normals(&mut self) {
        for t in self.i.chunks_exact(3) {
            let [a, b, c] =
                [self.v[t[0] as usize].p, self.v[t[1] as usize].p,
                        self.v[t[2] as usize].p];
            let n = unit(cross(sub(b, a), sub(c, a)));
            for &i in t { let v = &mut self.v[i as usize]; v.n = add(v.n, n) }
        }
        for v in &mut self.v { v.n = unit(v.n) }
    }
}

/// All three controls run from 0 to 1. Input positions and pivot are in metres.
pub fn pose(mut p: V, r: R, h: &Head, jaw: f32, blink: f32, smile: f32) -> V {
    let (s, c) = (0.255 * jaw * r[0]).sin_cos();
    let q = sub(p, h.jaw_pivot);
    p[1] +=
        (c - 1.) * q[1] - s * q[2] + blink * (0.003 * r[2] - 0.012 * r[1]) +
            0.0065 * smile * r[3];
    p[2] +=
        s * q[1] + (c - 1.) * q[2] + blink * (0.0058 - 0.0019 * blink) * r[1]
            - 0.003 * smile * r[3];
    p[0] += 0.004 * smile * r[3] * (p[0] * 110.).clamp(-1., 1.);
    p
}

fn uv(x: f32, y: f32) -> [f32; 2] { [0.5 + x / 320., (y + 140.) / 320.] }
// ordinate, transverse radius, front, coronal centre, back
const PROFILE: &[[f32; 5]] =
    &[[-130., 59., 44., -6., -67.], [-100., 52., 41., -8., -63.],
                [-75., 49., 40., -8., -61.], [-63., 48., 44., -8., -60.],
                [-59., 49., 61., -6., -61.], [-55., 52., 76., -3., -62.],
                [-51., 54., 85., 0., -64.], [-45., 56., 89., 2., -67.],
                [-38., 57., 89., 2., -69.], [-31., 59., 87., 2., -72.],
                [-26., 60., 86., 2., -75.], [-20., 61., 90., 2., -79.],
                [-12., 62., 92., 2., -84.], [-6., 63., 92., 2., -88.],
                [1., 64., 93., 2., -92.], [10., 66., 92., 1., -96.],
                [24., 68., 88., 0., -101.], [38., 69., 85., 0., -106.],
                [48., 69., 82., 0., -108.], [55., 68., 81., 0., -109.],
                [62., 67., 83., 0., -109.], [70., 67., 89., 0., -109.],
                [77., 68., 90., 0., -108.], [88., 70., 88., 0., -106.],
                [105., 71., 85., 0., -102.], [120., 70., 79., -2., -96.],
                [135., 64., 69., -4., -86.], [148., 54., 55., -6., -73.],
                [158., 42., 39., -8., -58.], [165., 29., 23., -9., -43.],
                [169., 14., 6., -10., -26.], [170., 0., -10., -10., -10.]];
fn profile(y: f32) -> R {
    let i = PROFILE.partition_point(|p| p[0] < y).clamp(1, PROFILE.len() - 1);
    let (a, b) = (PROFILE[i - 1], PROFILE[i]);
    let t = sat((y - a[0]) / (b[0] - a[0]));
    std::array::from_fn(|k| mix(a[k + 1], b[k + 1], t))
}

fn eye(f: &Face, s: f32) -> V {
    [s * (31.3 + 3.6 * f.eye_spacing), 55. + 1.27 * s * f.asymmetry,
            70.8 - 2.9 * f.eye_depth]
}

fn er(f: &Face) -> f32 { 12.2 + 0.8 * f.eye_size }
fn scale(f: &Face, p: V) -> V {
    let k = 1.025 - 0.052 * f.sex;
    [p[0] * k * (1. + 0.092 * f.skull_width),
            p[1] *
                mix(1., k * (1. + 0.069 * f.height), sm(-130., -40., p[1])),
            p[2] * k * (1. + 0.074 * f.depth)]
}

fn jaw_weight(x: f32, y: f32) -> f32 {
    sm(-6., -30., y) * sm(104., 44., x) * sm(-90., -47., y)
}

fn smile_weight(x: f32, y: f32) -> f32 {
    sat(g((x - 23.) / 15.) * g((y + 12.) / 16.) +
            0.38 * g((x - 37.) / 21.) * g((y - 11.) / 26.))
}

// (u,v) are canonical chart coordinates. Keep the chart fixed as the landmarks move.
fn base(f: &Face, s: f32, u: f32, v: f32) -> V {
    let [mut w, front, mid, back] = profile(v);
    let neck = sm(-48., -66., v);
    let j = g((v + 32.) / 51.);
    w +=
        (6.6 * f.jaw_width + 3.6 * f.weight + 2.) * j +
                    neck * (7.6 * f.neck_thickness + 2.6 * f.weight + 1.6) +
                g((v - 8.) / 38.) * (3.2 * f.weight + 1.7 * f.cheek_fullness)
            + g((v - 35.) / 22.) * 2. * f.cheekbone;
    let a =
        if u <= 56. {
            (u / 70.).asin()
        } else if u <= 110. {
            0.9272952 + (u - 56.) * 0.6435011 / 54.
        } else { PI * 0.5 + (u - 110.) * PI / 100. };
    let (sin, cos) = a.sin_cos();
    let mut x = if u == 160. { 0. } else { w * sin };
    let mut y = v;
    let mut z =
        if u <= 110. { mix(mid, front, cos) } else { mix(mid, back, -cos) };
    let side = sm(13., 97., u);
    y +=
        side * (30. + 8. * f.jaw_angle) * g((v + 52.) / 54.) +
            sm(106., 154., u) * 19. * g((v + 47.) / 57.);
    y -= (f.chin_height * 5.5 - 3.5) * g((v + 49.) / 28.) * sm(80., 16., u);
    let es = g((u - 31.) / 18.5) * g((v - 55.) / 15.);
    let ng = g(u / 19.) * g((v - 14.) / 34.);
    let mg = sm(42., 22., u) * g((v + 12.) / 18.);
    x +=
        3.6 * f.eye_spacing * es + 0.18 * f.nose_width * u * ng +
            0.16 * f.mouth_width * u * mg;
    y +=
        1.27 * s * f.asymmetry * es - 6. * f.nose_length * ng -
            (2.8 * f.philtrum + 1.9 * f.nose_length) * mg;
    y += s * f.asymmetry * 1.6 * sm(0., 24., u) * mg;
    // Leave space between the upper lip and the columella on long noses.
    y += g((v - 1.) / 8.) * g(u / 20.) * 2.7 * f.nose_length.max(0.);
    let fwd = sm(108., 58., u) * sm(169., 152., v);
    z +=
        fwd *
            (5. * f.chin_projection * g((v + 42.) / 12.) -
                            2.8 * f.cleft.max(0.) * g(u / 3.) * g((v + 44.) / 6.) -
                        7. * f.forehead_slope * g((v - 126.) / 38.) +
                    3. * f.brow_ridge * g((v - 71.) / 9.) * g((u - 22.) / 26.));
    z +=
        sin * sin * cos.max(0.) *
                    (13. + 9. * g((v - 35.) / 32.) + 11. * g((v - 85.) / 26.)) *
                sm(-62., -14., v) * sm(150., 108., v);
    z +=
        (-2.8 - 2.7 * f.eye_depth) * es +
            (2. + 3.05 * f.cheekbone) * g((u - 40.) / 20.) *
                g((v - 32.) / 18.);
    z +=
        (1. + 4.15 * f.cheek_fullness + 1.4 * f.sex) * g((u - 40.) / 19.) *
            g((v - 6.) / 24.);
    z -=
        g((u - 29. + (v + 11.) * 0.43) / 3.3) * g((v + 5.) / 18.) *
            (1. + 3. * f.age + f.weight);
    z -= g((u - 6.) / 8.) * g((v + 25.) / 4.) * 1.5;
    z += g((u - 4.) / 2.5) * g(v / 7.) * 1.44 - g(u / 3.) * g(v / 6.) * 0.9;
    z +=
        neck * (4. * f.weight + 4. * f.neck_thickness) * cos.max(0.) +
                g(u / 8.) * g((v + 84.) / 10.) * (5. - 4. * f.sex) +
            g((u - 32. - (v + 92.) * 0.49) / 8.) * sm(-53., -73., v) * 3.;
    let width = 10.6 + 2.5 * f.bridge;
    z +=
        g(u / width) * g((v - 41.) / 21.) *
            (8.7 + 2.6 * f.bridge + 3.1 * f.hump);
    if (1. ..=38.).contains(&v) {
        let h =
            |t: f32|
                {
                    let data =
                        &[(1., 0.), (4., 2.8), (7., 10.8), (10., 17.9), (12., 20.9),
                                    (14., 22.3), (16., 22.65), (18., 22.1), (21., 20.2),
                                    (24., 17.1), (31., 8.), (38., 0.)];
    let i = data.partition_point(|p| p.0 < t).clamp(1, data.len() - 1);
                    let (a, b) = (data[i - 1], data[i]);
                    mix(a.1, b.1, (t - a.0) / (b.0 - a.0))
                };
        let tip = g((v - 15.) / 10.7);
        let r = 10.3 + 1.87 * tip + 1.52 * f.nose_width;
        let ridge = g(u / r) * (1. - 0.29 * g((v - 7.) / 5.) * sm(2., 6., u));
        z +=
            h(v) * ridge * (0.92 + 0.13 * f.bridge) +
                tip * ridge * 1.85 * f.tip;
        z +=
            g((u - 13.9) / (5.35 + 0.84 * f.nostrils)) * g((v - 10.2) / 7.6) *
                (10.7 + 1.64 * f.nostrils);
        // Separate the bulb from the alae. The narrow furrow fades out at the radix.
        z -=
            g((u - 9.6) / 4.3) * g((v - 14.) / 6.5) * (3.1 + 1.38 * f.bridge);
        z -= g((u - 19.) / 2.5) * g((v - 11.) / 7.3) * 1.3;
        y +=
            (1.98 * f.tip * tip - 2.25 * g((v - 7.) / 5.)) * ridge +
                0.9 * g((u - 8.) / 4.) * g((v - 7.) / 5.);
        if (v == 7. || v == 10.) && (5. ..=12.).contains(&u) {
            let t = (u - 8.5) / 3.5;
            let h = if v == 7. { -1. } else { 1. };
            let k = 1. + 0.17 * f.nostrils;
            x += (0.9 + f.nostrils * 0.68) * t;
            let r = (1. - 0.94 * t * t).sqrt();
            let ny =
                7.92 - 5.6 * f.nose_length * ng - 0.5 * t + 1.26 * f.tip -
                    0.41 * f.nostrils;
            y = ny + h * 1.34 * r * k;
            z =
                102.25 + 1.4 * f.bridge + 0.88 * f.tip + h * 3.13 * r * k -
                    1.47 * t;
        }
    }
    if v == -130. { y = v }
    x = s * x + f.asymmetry * (1.9 * ng + 2.6 * g((v + 43.) / 14.) * fwd);
    [x, y, z]
}

fn emit(p: &mut Part, f: &Face, q: V, x: f32, y: f32, r: R) -> u32 {
    p.vert(scale(f, q), uv(x, y), r)
}

fn margins(f: &Face, s: f32, t: f32, up: bool) -> (V, f32) {
    let [cx, cy, cz] = eye(f, s);
    let a = (1. - t * t).max(0.).powf(0.69);
    let dy =
        if up {
            (3.74 + f.eye_size * 0.98 - f.hooding * 0.76) * (1. - 0.16 * t)
        } else { -3.64 - 0.6 * f.eye_size - 0.6 * f.age };
    let dx = t * (13.94 + 1.21 * f.eye_size);
    let y = t * (0.89 + f.eye_tilt * 1.37) + a * dy;
    let z =
        (sq(er(f) + 0.64) - sq(dx) -
                            sq(y)).max(0.).sqrt().max(11.9 - t * t * 8. - t * 3.);
    ([cx + s * dx, cy + y, cz + z],
        a * (dy + 2.18) / if up { 12. } else { -3. })
}

// Insert strips running from the free lid or lip margin to the fixed cage.
// The two half-strips share corners but have independent blink and jaw weights.
fn features(p: &mut Part, mouth: &mut Part, f: &Face, s: f32, us: &[f32],
    lid: bool, lod: u8) {
    let lo = if lid { 14. } else { 0. };
    let hi = if lid { 52. } else { 34. };
    let mut xs: Vec<_> =
        us.iter().copied().filter(|&x| x >= lo && x <= hi).collect();
    if lid { xs.insert(0, lo) }
    xs.push(hi);
    let n = xs.len() - 1;
    for up in [false, true] {
        let sign = if up { 1. } else { -1. };
        let rows: &[usize] =
            match lod {
                0 if lid => &[7, 0, 1, 2, 3, 4, 5, 6],
                0 => &[0, 1, 2, 3, 4, 5, 6],
                1 => &[0, 2, 4, 6],
                _ => &[0, 6],
            };

        for (k, &row) in rows.iter().enumerate() {
            for (i, &u) in xs.iter().enumerate() {
                let t = i as f32 / n as f32;
                let end = i == n || (lid && i == 0);
                let v =
                    if lid {
                        if end { 55. } else if up { 70. } else { 38. }
                    } else if end { -12. } else if up { 1. } else { -26. };
                let outer = base(f, s, u, v);
                let (mut q, mut ux, mut vy, mut rig);
                if lid {
                    let t = 2. * t - 1.;
                    let a = (1. - t * t).max(0.).sqrt();
                    let (edge, blink) = margins(f, s, t, up);
                    let e = eye(f, s);
                    let inside = row == 7;
                    let row = if inside { 0 } else { row };
                    let b = [0., 0.048, 0.16, 0.37, 0.49, 0.67, 1.][row];
                    q = lerp(edge, outer, b);
                    q[1] +=
                        a * sign * [0., 0.2, 0.46, 0.64, -0.05, 0., 0.][row];
                    let d = sq(er(f)) - sq(q[0] - e[0]) - sq(q[1] - e[1]);
                    let skin =
                        if up {
                            [0., 1.25, 1.63, 0.84, -1.8, 1.53, 0.][row]
                        } else {
                            [0., 0.94, 1.15, 0.3, -0.36 - 0.63 * f.age, -0.33, 0.][row]
                        };
                    q[2] += skin * a;
                    if row < 6 && d > 0. {
                        q[2] =
                            q[2].max(e[2] + d.sqrt() +
                                    [0., 1., 1.53, 1.22, 0.88, 2.1, 0.][row] * a);
                    }
                    ux = mix(32. + 14. * t, u, b);
                    vy = mix(55. + sign * 4.4, v, b);
                    rig = STILL;
                    rig[if up { 1 } else { 2 }] =
                        sat(blink) * [1., 1., 0.95, 0.64, 0.28, 0.04, 0.][row];
                    if lod == 2 && row == 0 { q[2] += 1.7 * a; }
                    if lod > 0 && row == 0 && t.abs() < 0.99 { q[2] += 0.55; }
                    rig[3] = if up { 0. } else { 0.19 * a };
                    if !up && row == 5 {
                        q[2] = mix(q[2], outer[2] - 0.64 - 0.56 * f.age, 0.6 * a);
                    }
                    if inside {
                        q[0] -= s * t * 2.7;
                        q[1] -= sign * (0.32 + 0.36 * t.abs());
                        q[2] -= 1.1 - 1.7 * g((t + 0.88) / 0.12);
                        vy = 55. + sign * 2.65;
                    }
                } else {
                    let a = 1. - t * t;
                    let w = 24.6 + 3.86 * f.mouth_width;
                    let seam =
                        -12. - (2.8 * f.philtrum + 1.9 * f.nose_length) +
                                    1.6 * s * f.asymmetry * t + 0.68 * g((t - 0.32) / 0.23) +
                            (0.6 + 1.85 * f.jaw_angle - 1.9 * f.age) * t * t;
                    let margin =
                        if up {
                            (5.1 + 2.1 * f.upper_lip +
                                            (0.95 + f.philtrum) * g((t - 0.29) / 0.2) -
                                        0.7 * g(t / 0.18)) * a
                        } else { (7.25 + 2.9 * f.lower_lip) * a };
    let depth = 97.5 + 1.45 * f.upper_lip - 9.6 * t * t - 1.6 * t;
                    let b = [0., 0., 0.035, 0.075, 0.17, 0.52, 1.][row];
                    let h = [-0.036, 0.16, 0.58, 0.96, 1.09, 1.04, 1.][row];
                    let dz =
                        if up {
                            [-3.4, 0.4, 1.55, 0.75, 0.2, -2.5, 0.][row]
                        } else { [-3.4, 0.1, 1.44, 0.21, -1.3, -4.5, 0.][row] };
                    q =
                        lerp([s * t * w + f.asymmetry * (1. - t),
                                    seam + sign * margin * h, depth + a * dz - 0.8 * (1. - a)],
                            outer, b);
                    if up {
                        q[2] +=
                            (0.72 * g((t - 0.195) / 0.105) - 0.61 * g(t / 0.125)) *
                                g((row as f32 - 5.) / 1.1);
                    }
                    ux = mix(24. * t, u, b);
                    vy =
                        mix(-12. + sign * [0., 1.7, 3.8, 5.8, 6.9, 7.6, 8.][row], v,
                            b);
                    let jaw = if up { 0. } else { 1. };
                    rig =
                        [mix(mix(jaw, 0.38, t.powi(4)), jaw_weight(u, v), b), 0.,
                                0.,
                                mix(0.13 + 0.87 * sm(0.26, 1., t), smile_weight(u, v), b)];
                }
                if row == 6 {
                    q = outer;
                    ux = u;
                    vy = v;
                    rig = [jaw_weight(u, v), 0., 0., smile_weight(u, v)]
                }
                if !lid && row == 0 {
                    for j in 0..=2 {
                        let r = j as f32 * 0.5;
                        let pos =
                            lerp(q,
                                [s * t * 22., -16. + sign * 16. * (1. - t * t), 60.], r);
    let id = mouth.vert(scale(f, pos), [0.19 * (1. - r), 0.], rig);
                        if j > 0 && i > 0 {
                            mouth.quad(id - 4, id - 1, id, id - 3, (s < 0.) ^ (!up))
                        }
                    }
                }
                let id = emit(p, f, q, s * ux, vy, rig);
                if k > 0 && i > 0 {
                    let a = id - n as u32 - 2;
                    p.quad(a, a + 1, id, id - 1, (s < 0.) ^ (!up))
                }
            }
        }

    }
}

fn ear(p: &mut Part, f: &Face, s: f32, lod: u8) {
    let n = if lod == 0 { 24 } else { 8 };
    let rings: &[(f32, f32)] =
        if lod == 0 {
            &[(0., -9.), (0.85, -6.), (1., 0.), (0.94, 4.), (0.8, 5.),
                        (0.71, 0.), (0.56, 2.7), (0.4, 0.), (0.22, -3.), (0., -5.)]
        } else { &[(0., -8.), (1., 1.), (0.65, 4.), (0., -3.)] };
    for (j, &(r, d)) in rings.iter().enumerate() {
        for i in 0..n {
            let (a, b) = (TAU * i as f32 / n as f32).sin_cos();
            let k = 1. + 0.16 * f.ear_size;
            let y = a * r * 31. * k;
    let x = b * r * 17. * k * (1. + 0.18 * a) + 1.2 * g((y - 13.) / 9.);
            let fork = g((x + 2. + 0.41 * y) / 3.3) * g((y - 10.) / 10.);
            let tragus = g((x + 9.) / 4.5) * g((y + 3.) / 5.);
            let lobe = g((y + 23.) / 6.) * g((x + 3.) / 8.);
            let depth =
                d +
                    if j > 2 {
                        5.8 * tragus + 3.1 * fork + 3.6 * lobe -
                            2.1 * g((x + 4.) / 4.) * g((y + 1.) / 5.)
                    } else { 0. };
            let q =
                [s *
                            (70. + x * (0.52 + 0.21 * f.ear_flare) + y * 0.17 +
                                    depth * 0.87), 41. + y,
                        -1. - x * 0.83 - y * 0.22 + depth * 0.54];
            let id = emit(p, f, q, s * (126. + x), 42. + y, STILL);
            let m = if i == 0 { id + n - 1 } else { id - 1 };
            if j > 0 { p.quad(m - n, id - n, id, m, s < 0.) }
        }
    }
}

// Each half extends from the facial midline to the seam at the occiput.
fn shell(p: &mut Part, mouth: &mut Part, f: &Face, s: f32, lod: u8) {
    let us: &[f32] =
        match lod {
            0 =>
                &[0., 2.8, 5., 7., 9.5, 12., 14., 16.5, 19., 22., 26., 30.,
                            34., 38., 42., 46., 49., 52., 56., 63., 71., 80., 90., 100.,
                            110., 118., 126., 134., 142., 150., 156., 160.],
            1 =>
                &[0., 5., 9., 14., 19., 26., 34., 42., 52., 63., 80., 100.,
                            120., 140., 160.],
            _ => &[0., 14., 34., 52., 106., 160.],
        };
    let vs: &[f32] =
        match lod {
            0 =>
                &[-130., -109., -92., -82., -75., -67., -63., -59., -55.,
                            -51., -45., -39., -35., -31., -26., -12., 1., 4., 7., 10.,
                            12., 14., 16., 18., 21., 24., 28., 31., 35., 38., 55., 70.,
                            74., 78., 84., 91., 100., 110., 120., 128., 135., 142.,
                            148., 154., 158., 162., 165., 168., 169., 170.],
            1 =>
                &[-130., -84., -59., -47., -26., -12., 1., 8., 15., 25., 38.,
                            55., 70., 92., 120., 145., 162., 170.],
            _ =>
                &[-130., -68., -46., -26., -12., 1., 15., 38., 55., 70., 116.,
                            153., 170.],
        };
    let grid = p.v.len();
    let mut holes = Vec::new();
    for (j, &v) in vs.iter().enumerate() {
        for (i, &u) in us.iter().enumerate() {
            let q = base(f, s, u, v);
            let id =
                emit(p, f, q, s * u, v,
                    [jaw_weight(u, v), 0., 0., smile_weight(u, v)]);
            if i * j == 0 { continue }
            if (u <= 34. && v > -26. && v <= 1.) ||
                    (u > 14. && u <= 52. && v > 38. && v <= 70.) {
                continue
            }
            let a = id - us.len() as u32 - 1;
            if lod == 0 && u > 5. && u <= 12. && v == 10. {
                holes.push([a, a + 1, id, id - 1]);
                continue
            }
            p.quad(a, a + 1, id, id - 1, s < 0.);
        }
    }
    if lod == 0 {
        // Fair the transition from the malar plane into the masseter, keeping the
        // boundary loops fixed where lids, nostrils and vermilion are inserted.
        let stride = us.len();
        for _ in 0..2 {
            let points: Vec<_> = p.v[grid..].iter().map(|v| v.p).collect();
            for j in 1..vs.len() - 1 {
                for i in 1..us.len() - 1 {
                    let x = us[i];
                    let y = vs[j];
                    let k = j * stride + i;
                    let mut weight = sm(36., 57., x) * sm(130., 70., y) * 0.46;
                    if y >= 38. && y <= 70. && x <= 52. { weight = 0. }
                    if x > 21. && y > 2. && y < 38. { weight = 0.42 }
                    let hor =
                        lerp(points[k - 1], points[k + 1],
                            (x - us[i - 1]) / (us[i + 1] - us[i - 1]));
                    let ver =
                        lerp(points[k - stride], points[k + stride],
                            (y - vs[j - 1]) / (vs[j + 1] - vs[j - 1]));
                    p.v[grid + k].p =
                        lerp(points[k], lerp(hor, ver, 0.5), weight);
                }
            }
        }
    }
    features(p, mouth, f, s, us, true, lod);
    features(p, mouth, f, s, us, false, lod);
    if lod < 2 { ear(p, f, s, lod) }
    for (j, h) in holes.iter().enumerate() {
        for k in 0..4 {
            if (k == 1 && j < holes.len() - 1) || (k == 3 && j > 0) {
                continue
            }
            let a = h[k];
            let b = h[(k + 1) % 4];
            let inner =
                |p: &mut Part, i: u32, delta: V|
                    {
                        let v = p.v[i as usize];
                        p.vert(add(mul(v.p, 1000.), delta), uv(s * 9., 8.5), STILL)
                    };
            let u = inner(p, a, [0., 0.68, -0.84]);
            let v = inner(p, b, [0., 0.68, -0.84]);
            p.quad(a, b, v, u, s < 0.);
            let c = inner(p, b, [0., 6., -7.]);
            let d = inner(p, a, [0., 6., -7.]);
            p.quad(u, v, c, d, s < 0.);
            let center = add(scale(f, base(f, s, 8.5, 8.5)), [0., 9., -10.]);
            let e = p.vert(center, uv(s * 8.5, 8.5), STILL);
            p.i.extend(if s > 0. { [d, c, e] } else { [c, d, e] });
        }
    }
}

fn globe(p: &mut Part, f: &Face, s: f32, lod: u8) {
    let e = eye(f, s);
    let r = er(f);
    let n = [32, 16, 12][lod as usize];
    for j in 0..=n / 2 {
        let theta = TAU * j as f32 / n as f32;
        let (a, b) = if j == n / 2 { (0., -1.) } else { theta.sin_cos() };
        for i in 0..=n {
            let (y, x) = (TAU * i as f32 / n as f32).sin_cos();
            let q =
                add(e,
                    [r * x * a, r * y * a, r * b + 0.59 * g(theta / 0.38)]);
    let id = p.vert(scale(f, q), [i as f32 / n as f32, theta / PI], STILL);
            if i * j > 0 { p.quad(id - n - 2, id - 1, id, id - n - 1, false) }
        }
    }
}

fn oral(p: &mut Part, f: &Face) {
    let offset = -1.6 * f.philtrum - 1.6 * f.nose_length;
    // The pharynx and upper surface of the tongue.
    for tongue in [false, true] {
        for i in 0..=20 {
            let t = i as f32 / 10. - 1.;
            for j in 0..=6 {
                let a = j as f32 / 6.;
                let (q, r, c) =
                    if tongue {
                        ([18. * t, -26. + 7. * a - 3. * t * t,
                                    86. - 26. * a - 6. * t * t], 0.84, 1.)
                    } else {
                        ([(24. + 3. * a) * t, -34. + 38. * a, 58.5 - 3. * t * t],
                            1. - a, 0.)
                    };
                let id = p.vert(scale(f, q), [c, a], [r, 0., 0., 0.]);
                if i * j > 0 { p.quad(id - 8, id - 1, id, id - 7, false) }
            }
        }
    }
    for upper in [true, false] {
        for s in [-1., 1.] {
            let mut x0 = 0.;
            for (j, width) in [8.2, 6.6, 5.5, 4.4].into_iter().enumerate() {
                let w = width * if upper { 1. } else { 0.93 };
                for i in 0..=5 {
                    let t = i as f32 / 5.;
                    let x = x0 + w * t;
                    let tip =
                        if upper {
                            -16.9 + 0.36 * j as f32
                        } else { -17.25 - 0.14 * j as f32 };
                    for (k, (y, z)) in
                        [(0., -1.45), (0.52, 0.), (4.5, 0.14),
                                        (9., -1.2)].into_iter().enumerate() {
                        let b = sq(2. * t - 1.);
                        let y =
                            tip + offset +
                                (if upper { 1. } else { -1. }) * (y + b * 0.52);
                        let q =
                            [s * x, y,
                                    87.6 + z - 0.028 * x * x - 1.12 * b -
                                        if upper { 0. } else { 2.3 }];
                        let id =
                            p.vert(scale(f, q), [0.5, 0.12 + 0.65 * b],
                                [if upper { 0. } else { 1. }, 0., 0., 0.]);
                        if k * i > 0 {
                            p.quad(id - 5, id - 1, id, id - 4, (s < 0.) ^ (!upper))
                        }
                    }
                }
                x0 += w;
            }
        }
    }
}

/// Build the bind pose. Values above 2 use the far mesh.
pub fn build(f: &Face, lod: u8) -> Head {
    let lod = lod.min(2);
    let mut h = Head::default();
    let reserve =
        |p: &mut Part, n: usize|
            { p.v.reserve_exact(n); p.i.reserve_exact(6 * n) };
    reserve(&mut h.skin, [5200, 1100, 280][lod as usize]);
    reserve(&mut h.eyes, [1150, 320, 196][lod as usize]);
    reserve(&mut h.mouth, 920);
    let more =
        if f.beard_style >= 3 {
            6260
        } else if f.beard_style == 2 { 1200 } else { 0 };
    let cap =
        if f.hair_style == 0 {
            0
        } else if matches!(f.hair_style,5..=10|14|15) {
            27900
        } else { 16600 };
    reserve(&mut h.hair, (cap + more + 970) / [1, 3, 7][lod as usize]);
    for s in [-1., 1.] {
        shell(&mut h.skin, &mut h.mouth, f, s, lod);
        globe(&mut h.eyes, f, s, lod)
    }
    h.skin.normals();
    // Merge normals across the chart boundaries without merging their UVs or rig.
    let mut weld = Vec::with_capacity(1500);
    for (i, v) in h.skin.v.iter().enumerate() {
        if (v.uv[0] - 0.5).abs() < 0.171 || v.uv[1] > 0.965 {
            weld.push((v.p.map(|x| (x * 100000.).round() as i32), i))
        }
    }
    weld.sort_unstable();
    for group in weld.chunk_by(|a, b| a.0 == b.0) {
        if group.len() < 2 { continue }
        let normal =
            unit(group.iter().fold([0.; 3],
                    |n, &(_, i)| add(n, h.skin.v[i].n)));
        for &(_, i) in group { h.skin.v[i].n = normal }
    }
    h.eyes.normals();
    oral(&mut h.mouth, f);
    h.mouth.normals();
    for v in &mut h.skin.v {
        if (v.uv[0] - 0.5).abs() < 0.00001 || v.uv[0] == 0. || v.uv[0] == 1. {
            v.n[0] = 0.;
            v.n = unit(v.n)
        }
    }
    for p in [&mut h.skin, &mut h.eyes, &mut h.mouth] {
        let mut len = 0;
        for k in (0..p.i.len()).step_by(3) {
            let a = p.v[p.i[k] as usize].p;
            let b = p.v[p.i[k + 1] as usize].p;
            let c = p.v[p.i[k + 2] as usize].p;
            let n = cross(sub(b, a), sub(c, a));
            if dot(n, n) > 1e-22 { p.i.copy_within(k..k + 3, len); len += 3; }
        }
        p.i.truncate(len);
        for v in &mut p.v { if dot(v.n, v.n) < 0.2 { v.n = unit(v.p) } }
    }
    h.eye_l = mul(scale(f, eye(f, 1.)), 0.001);
    h.eye_r = mul(scale(f, eye(f, -1.)), 0.001);
    h.jaw_pivot = [0., 0.028, 0.005];
    groom(&mut h, f, lod);
    h
}

const BANDS: [(f32, f32); 6] =
    [(0., 0.1), (0.1, 0.4), (0.4, 0.6), (0.6, 0.75), (0.75, 0.9), (0.9, 1.)];
// The callback gives the centre, half-width vector, shading normal and rig.
fn strip(p: &mut Part, f: &Face, kind: usize, steps: usize,
    mut path: impl FnMut(f32) -> (V, V, V, R)) {
    let (x, y) = BANDS[kind];
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let (q, w, n, r) = path(t);
        for s in [-1., 1.] {
            let id =
                p.vert(scale(f, add(q, mul(w, s))),
                    [mix(x, y, 0.5 + 0.48 * s), t], r);
            p.v[id as usize].n = unit(n);
            if i > 0 && s > 0. {
                let a = p.v[(id - 3) as usize].p;
                let nw =
                    cross(sub(p.v[(id - 2) as usize].p, a),
                        sub(p.v[(id - 1) as usize].p, a));
                p.quad(id - 3, id - 2, id, id - 1, dot(n, nw) < 0.)
            }
        }
    }
}

fn beard(p: &mut Part, f: &Face, lod: u8, d: &mut Dice) {
    let st = f.beard_style;
    if st == 1 && lod == 0 {
        // A few grazing tufts follow the jaw silhouette over the stippled pigment.
        for s in [-1., 1.] {
            for _ in 0..90 {
                let u = 20. + d.u() * 58.;
                let v = -54. + d.u() * 24.;
                let q = base(f, s, u, v);
                let n = unit([s * u / 73., -sm(-40., -59., v), 1. - u / 95.]);
                strip(p, f, 5, 1,
                    |b|
                        (add(q, add(mul(n, b * 1.52), [0., -b, 0.])),
                            [s * n[2] * 1.3, 0., -1.3 * n[0].abs()], n,
                            [jaw_weight(u, v), 0., 0., smile_weight(u, v)]));
            }
        }
    }
    if st < 2 { return }
    for s in [-1., 1.] {
        for _ in 0..[75, 24, 7][lod as usize] {
            let t = d.u();
            let x = mix(1.7, 22., t);
            let y = mix(0., -7.5, t * t) + d.r() * 1.87;
            let q =
                [s * x, y - 1.6 * f.philtrum - 2. * f.nose_length,
                        94.3 - 3.6 * t * t];
            let extent = 5. + d.u() * 3.5;
            strip(p, f, 1, 3,
                |b|
                    {
                        let pos =
                            add(q,
                                [s * (3. + 7. * t) * b, -b * extent,
                                        b * (8.4 - 6. * t) - 2.5 * b * b]);
                        (pos, [2.8, 0.8 * s, 0.], [s * t * 0.35, 0., 1.],
                            [0.02, 0., 0., 0.55 * t])
                    })
        }
        if st == 2 { continue }
        let long = st == 5;
        for _ in 0..[242, 80, 17][lod as usize] {
            let u = d.u() * if st == 3 { 24. + d.r() * 4. } else { 87. };
            let top =
                -22. + (if st == 3 { 0. } else { 42. * sm(21., 83., u) }) -
                    5. * g((u - 13.) / 8.);
            let v = mix(-55., top, d.u());
            let mut root = base(f, s, u, v);
            let n = unit([s * u / 73., -sm(-40., -59., v), 1. - u / 95.]);
            root = add(root, mul(n, 0.1 + d.u() * 2.9));
            let w = [s * n[2] * 5.6, 0., -s * n[0].abs() * 5.6];
            let len =
                (0.72 + 0.57 * d.u()) *
                    if long { 19. + 38. * sm(74., 6., u) } else { 13. };
            let curl = 2.8 * d.r();
            let jaw = jaw_weight(u, v);
            strip(p, f, if d.u() > 0.86 { 2 } else { 1 },
                if long { 4 } else { 3 },
                |t|
                    {
                        let q =
                            add(add(root,
                                    mul(n, (5. + len * 0.21) * (t * PI * 0.8).sin())),
                                [curl * (t * 6.).sin() - s * len * t * t * 0.28, -len * t,
                                        0.]);
                        (q, w, n, [jaw, 0., 0., smile_weight(u, v)])
                    })
        }
    }
}

fn groom(h: &mut Head, f: &Face, lod: u8) {
    let p = &mut h.hair;
    let mut rng = Dice(f.seed);
    scalp(p, f, lod, &mut rng);
    beard(p, f, lod, &mut Dice(f.seed ^ 0xb006));
    rng = Dice(f.seed ^ 0x2aae);

    for s in [-1., 1.] {
        let brow =
            |t: f32|
                {
                    let x = 13. + 43. * t;
                    let y =
                        68.3 + 4.25 * g((t - 0.59) / 0.38) - 2. * t +
                                1.6 * s * f.asymmetry + f.eye_tilt * 2. * t;
                    let mut q = base(f, s, x, y.max(70.));
                    q[1] = y;
                    q[2] += 0.85;
                    q
                };
        for i in 0..if lod == 0 { 43 } else { 13 } {
            let t = i as f32 / if lod == 0 { 43. } else { 13. };
            let len = 0.073 + 0.1 * t;
            let w = (2.26 + 0.82 * f.brow_thickness) * (1. - 0.66 * t * t);
            let j = rng.r() * w * 0.84;
            strip(p, f, 3, 2,
                |a|
                    {
                        let mut q = brow(t * 0.89 + len * a);
                        q[1] += j + (a - 0.5) * (4. - t * 5.);
                        (q, [0., w, 0.], [s * t * 0.6, 0.2, 1.], STILL)
                    })
        }
        if lod == 0 {
            for up in [false, true] {
                for i in 0..33 {
                    let t = ((i as f32 + 0.55 * rng.r()) / 33.) * 1.72 - 0.74;
                    let (q, b) = margins(f, s, t, up);
                    let len =
                        (if up { 3.5 + 2.35 * f.sex } else { 1.85 }) *
                            (0.8 + rng.r() * 0.38);
                    let mut r = STILL;
                    r[if up { 1 } else { 2 }] = sat(b);
                    if !up { r[3] = 0.19 * (1. - t * t).sqrt() }
                    strip(p, f, 4, 2,
                        |a|
                            {
                                let pos =
                                    add(q,
                                        [s * a * len * (t * 0.48 + 0.24),
                                                if up {
                                                    0.4 + a * a * len * 0.66
                                                } else { -0.18 - a * len * 0.81 }, 0.46 + len * a]);
                                (pos, [if up { 0.8 } else { 0.35 }, 0., 0.],
                                    [s * t, 0., 1.], r)
                            })
                }
            }
        }
    }
}

// Parameterise the scalp in azimuth and arc from crown to hairline.
fn scalp_u(a: f32) -> (f32, f32) {
    let a = (a + PI).rem_euclid(TAU) - PI;
    let t = a.abs();
    (a.signum(),
        if t < 0.9272952 {
            70. * t.sin()
        } else if t < PI / 2. {
            56. + (t - 0.9272952) * 54. / 0.6435011
        } else { 110. + (t - PI / 2.) * 100. / PI })
}

fn hairline(f: &Face, a: f32) -> f32 {
    let t = ((a + PI).rem_euclid(TAU) - PI).abs();
    let mut y =
        119. - 5. * g(t / 0.28) +
                            (8. * f.age + 4.) * (1. - f.sex) * g((t - 0.61) / 0.38) -
                        33. * sm(0.62, 1.08, t) - 39. * sm(1.03, 1.28, t) +
                20. * sm(1.28, 1.53, t) - 53. * sm(1.6, 2.1, t);
    if f.hair_style == 12 { y += (165. - y) * sm(1.55, 0.94, t) }
    if f.hair_style == 11 {
        y += (169.9 - y) * sm(0.19, 0.29, t) * sm(3., 2.85, t)
    }
    y + 1.6 * (a * 8.).sin() + 0.87 * (a * 23.).sin()
}

fn scalp_point(f: &Face, a: f32, y: f32, lift: f32) -> (V, V) {
    let (s, u) = scalp_u(a);
    let mut q = base(f, s, u, y.min(170.));
    let n =
        unit([q[0] / 71., ((y - 82.) / 85.).max(-0.15), (q[2] + 9.) / 96.]);
    q = add(q, mul(n, lift));
    (q, n)
}

// Closed locks use parallel rings with an opaque core and wisps along the surface.
fn lock(p: &mut Part, f: &Face, steps: usize, radius: f32, axis: V,
    path: impl Fn(f32) -> V) {
    let sides = 7u32;
    let frames: Vec<_> =
        (0..=steps).map(|j|
                    {
                        let t = j as f32 / steps as f32;
                        let dir = unit(sub(path(t + 0.001), path(t - 0.001)));
                        let x = unit(cross(dir, axis));
                        let y = cross(dir, x);
                        let r =
                            radius *
                                (0.08 +
                                        0.92 * sm(1., if radius < 9. { 0.91 } else { 0.78 }, t));
                        (path(t), dir, x, y, r)
                    }).collect();
    let frame =
        |t: f32, a: f32|
            {
                let (center, dir, x, y, r) =
                    frames[(t * steps as f32).round() as usize];
                let n = add(mul(x, a.cos()), mul(y, a.sin()));
                (add(center, mul(n, r)), n, unit(cross(dir, n)))
            };
    for j in 0..=steps {
        for i in 0..=sides {
            let t = j as f32 / steps as f32;
            let u = i as f32 / sides as f32;
            let (q, n, _) = frame(t, u * TAU);
            let id = p.vert(scale(f, q), [0.006 + u * 0.085, t], STILL);
            p.v[id as usize].n = n;
            if j > 0 && i > 0 {
                p.quad(id - sides - 2, id - sides - 1, id, id - 1, false)
            }
        }
    }
    for i in 0..if steps < 8 { 0 } else { 3 } {
        strip(p, f, 2, steps,
            |t|
                {
                    let (q, n, w) = frame(t, i as f32 * TAU / 3. + t * 1.1);
                    (add(q, mul(n, 1.8)), mul(w, radius * 0.68), n, STILL)
                })
    }
}

fn scalp(p: &mut Part, f: &Face, lod: u8, d: &mut Dice) {
    let st = f.hair_style;
    if st == 0 { return }
    let count = [52, 32, 18][lod as usize];
    let rows = [12, 8, 5][lod as usize];
    let volume =
        match st { 1 | 11 | 12 => 1.6, 2 => 3., 4 | 13 => 10., _ => 5., };
    let az = |i: usize| TAU * (i as f32 / count as f32 - 0.5);
    for j in 0..=rows {
        for i in 0..=count {
            let a = az(i);
            let t = j as f32 / rows as f32;
            let y = mix(hairline(f, a), 170., 1. - sq(1. - t));
            let (q, n) = scalp_point(f, a, y, 1.55 + volume * sm(0., 0.4, t));
            let id =
                p.vert(scale(f, q),
                    [if i % 2 == 0 { 0.009 } else { 0.091 }, 1. - t], STILL);
            p.v[id as usize].n = n;
            if i * j > 0 {
                p.quad(id - count as u32 - 2, id - count as u32 - 1, id,
                    id - 1, false)
            }
        }
    }
    // Layered locks emerging from the cap
    let density = [1, 2, 4][lod as usize];
    if st == 6 {
        for i in 0..45 / density {
            let w = TAU * (i * density) as f32 / 45.;
            let len = 149. + d.r() * 30.;
            strip(p, f, 1, 9 / density + 1,
                |t|
                    {
                        let radius = 11. + 18. * (PI * t).sin();
                        let q =
                            [w.cos() * radius + 11. * (t * 4.).sin(),
                                    107. + 31. * (t * PI).sin() - len * t,
                                    -91. - 74. * sm(0., 0.74, t) + radius * w.sin() +
                                        21. * t * t];
                        (q, [w.sin() * 8., 0., -w.cos() * 8.],
                            [w.cos(), 0., w.sin()], STILL)
                    })
        }
    } else if st == 7 {
        for i in (0..13).step_by(density) {
            let a = i as f32 * TAU / 13.;
            lock(p, f, 10 / density + 1, 10., [0., 1., 0.],
                |t|
                    {
                        let r = 29. * (t * PI).sin();
                        let b = a + 2.6 * t;
                        [r * b.sin(), 123. + r * b.cos(), -77. - 52. * t]
                    })
        }
    } else if st == 9 {
        for s in [-1., 1.] {
            for i in (0..11).step_by(density) {
                let a = TAU * i as f32 / 11.;
                lock(p, f, 9 / density + 1, 8., [0., 1., 0.],
                    |t|
                        {
                            let r = 23. * (t * PI).sin();
                            let b = a + 3. * t;
                            [s * (41. + 29. * t) + r * b.sin(),
                                    145. + 22. * t + r * b.cos(), -39. - 40. * t]
                        })
            }
        }
    } else if st == 8 {
        for i in 0..3 {
            let phase = TAU * i as f32 / 3.;
            lock(p, f, 44 / density, 10., [0., 0., 1.],
                |t|
                    {
                        let a = t * 24. + phase;
                        [13. * a.cos(), 67. - 185. * t,
                                -88. - 18. * (t * PI).sin() + 7. * (2. * a).sin()]
                    })
        }
    } else if st == 10 {
        for i in (0..31).step_by(density) {
            let a = 0.76 + (TAU - 1.52) * i as f32 / 30.;
            let (sn, cs) = a.sin_cos();
            let y = 116. + d.r() * 23.;
            let (q, _) = scalp_point(f, a, y, -6.);
            let bottom = -62. + d.r() * 42.;
            let bend = d.r() * 18.;
            lock(p, f, 10 / density + 1, 6. + 2. * d.r(), [0., 0., 1.],
                |t|
                    {
                        let mut q = lerp(q, [sn * 95., bottom, cs * 113. - 12.], t);
                        q[0] += bend * t * t + sn * 15. * (PI * t).sin();
                        q[2] += cs * 18. * (t * PI).sin();
                        q
                    })
        }
    } else if st == 11 {
        for _ in 0..190 / density {
            let a = d.r() * 1.64 - 0.32;
            let (sn, cs) = a.sin_cos();
            let x = d.r() * 12.;
            let q = [x, 80. + 89. * cs, 93. * sn - 10.];
            let len = 33. + d.r() * 13.;
            strip(p, f, 1, 4,
                |b|
                    {
                        let pos =
                            add(q,
                                [x * (-0.61) * b, len * cs * b, (sn * len - 13.) * b]);
                        (pos, [4., -5. * sn, 5. * cs], [x / 6., cs, sn], STILL)
                    })
        }
    }
    if lod == 0 && st != 11 {
        for i in 0..208 {
            let a = d.r() * 1.41;
            let y = hairline(f, a);
            let (q, n) = scalp_point(f, a, y - 2.6 * d.u(), 0.81);
            let side = [a.cos(), 0., -a.sin()];
            let dir =
                unit(add(cross(n, side),
                        mul(side,
                            d.r() * 0.43 + if st == 3 { 0.94 } else { 0.19 })));
            let len = 6. + 10. * d.u();
            strip(p, f, if i % 3 == 0 { 1 } else { 2 }, 3,
                |t|
                    {
                        let root = add(q, mul(dir, len * t));
                        (add(root, mul(n, t * 5.)), mul(side, 2.1), n, STILL)
                    })
        }
    }
    let cards = [945, 222, 48][lod as usize];
    for i in 0..cards {
        let a = d.r() * PI;
        let (sn, cs) = a.sin_cos();
        let y0 = hairline(f, a);
        let t = if i % 6 == 0 { d.u() * 0.13 } else { 1. - d.u().sqrt() };
        let y = mix(y0, 169.7, 1. - sq(1. - t));
        let (q, n) = scalp_point(f, a, y, volume * sm(0., 0.21, t) + 1.4);
        let side = [cs, 0., -sn];
        let along = unit(cross(side, n));
        let part = if q[0] < -26. { -1. } else { 1. };
        let wind =
            match st {
                1 => 0.2,
                2 => 0.3,
                3 => part * 2.35,
                4 => d.r() * 1.7,
                5 | 8 | 15 => a.signum() * cs.max(0.) * 0.86,
                6 | 7 | 9 => sn * 1.6,
                13 => 0.95,
                _ => 0.35 * sn,
            };
        let jitter = d.r();
        let dir =
            unit(add(mul(along,
                        if t < 0.12 && cs > 0.5 && matches!(st,3|6|7|9|13) {
                            -0.86
                        } else { 1. }), mul(side, wind + 0.24 * jitter)));
        let len =
            (0.71 + 0.61 * d.u()) *
                match st {
                    1 => 13.,
                    2 => 20.,
                    4 => 36.,
                    11 => 7.,
                    12 => 17.,
                    _ => 32.,
                };
        let height =
            (0.58 + d.u() * 0.7) *
                match st {
                    1 => 1.9,
                    2 => 4.,
                    4 => 16.,
                    11 => 3.,
                    12 => 4.,
                    13 => 17.,
                    _ => 6.,
                };
        let width = if lod == 0 { 3.1 + d.u() * 5.2 } else { 10. };
        let w = unit(cross(n, dir));
        let fly = i % 5 == 1;
        strip(p, f, if fly { 2 } else { 1 }, if lod == 0 { 5 } else { 2 },
            |b|
                {
                    let pos =
                        add(q,
                            add(mul(dir, len * b),
                                mul(n,
                                    -0.35 + height * (b * 2.35 - b * b * 1.62) -
                                        sq(len * b) / 180.)));
                    (pos, mul(w, width * (1. - 0.62 * b)),
                        add(n, mul(dir, 0.28 * b)), STILL)
                })
    }
    if matches!(st,5|14|15) {
        for i in 0..[245, 96, 32][lod as usize] {
            let a = d.r() * (PI - 0.74);
            let a = if a < 0. { a - 0.74 } else { a + 0.74 };
            let (sn, cs) = a.sin_cos();
            let y = 110. + 46. * d.u();
            let (q, n) = scalp_point(f, a, y, 4.);
            let r = 1. + 0.26 * d.u();
            let long = match st { 14 => 102., 15 => 152., _ => 231., };
            let bottom = 110. - long + 27. * d.r();
            let curl = d.r();
            let phase = TAU * d.u();
            let width = 7. + 5. * d.u();
            strip(p, f, if i % 6 == 0 { 2 } else { 1 },
                if lod == 0 { if st == 15 { 19 } else { 11 } } else { 5 },
                |t|
                    {
                        let wave =
                            (phase + t * 8.).sin() * 10. * t +
                                if st == 15 { (t * 13. + a * 2.).sin() * 12. } else { 0. };
                        let mut pos =
                            lerp(q, [sn * 80. * r, bottom, cs * 100. * r - 13.], t);
                        pos =
                            add(pos,
                                mul([sn, 0., cs],
                                    (22. * (PI * t).sin() + wave) * sm(0., 0.3, t)));
                        pos[0] += curl * 16. * t;
                        (pos, [cs * width, 0., -sn * width],
                            lerp(n, [sn, 0., cs], t), STILL)
                    })
        }
    }
}

/// sRGB root tint before modulation by the monochrome strand atlas.
pub fn hair_color(f: &Face) -> V {
    lerp(lerp(lerp([0.56, 0.41, 0.25], [0.105, 0.078, 0.065], f.hair_colour.sqrt()), [0.52, 0.20, 0.08], f.red), [0.60, 0.585, 0.565], f.grey)
}

pub fn hair_texture(size: usize) -> Vec<u8> {
    tex(size,
        |u, t|
            {
                let k = BANDS.partition_point(|&(_, end)| end < u).min(5);
                let (l, r) = BANDS[k];
                let a = (u - l) / (r - l);
    let bend = (a - 0.5) * (1. + t * t * 0.32) + 0.045 * (t * 6.).sin();
                let x = (bend + 0.5) * [50., 46., 26., 14., 6., 10.][k];
                let fiber = noise(x, t * 1.6, 71);
                let m = noise(x * 0.25, t * 2., 13);
                if k == 0 {
                    let c = 0.62 + 0.24 * fiber + 0.12 * m;
                    return [c, c, c, 1.]
                }
                let c =
                    ([0.64, 0.80, 0.86, 0.60, 0.20, 0.63][k] + [0., 0.32, 0.32, 0.28, 0.06, 0.32][k] * fiber +
                                        0.18 * m - 0.1 + 0.12 * t).clamp(0.06, 1.);
                let alpha =
                    sat((fiber + 0.45 * m + [0., 0.61, 0.04, 0.28, 0.18, 0.1][k]
                                            - t * t * 0.6) * 2.) * sm(0.52, 0.25, bend.abs()) *
                        sm(1., 0.64, t);
                [c, c, c, alpha]
            })
}

fn noise(x: f32, y: f32, seed: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let u = sm(0., 1., x - i);
    let v = sm(0., 1., y - j);
    let h =
        |a: i32, b: i32|
            hash((a as u32).wrapping_mul(1597334677) ^
                                    (b as u32).wrapping_mul(3812015801) ^ seed) as f32 *
                    (2. / 4294967296.) - 1.;
    let (i, j) = (i as i32, j as i32);
    mix(mix(h(i, j), h(i + 1, j), u), mix(h(i, j + 1), h(i + 1, j + 1), u), v)
}

fn tex(n: usize, f: impl FnMut(f32, f32) -> R) -> Vec<u8> { texr(n, 0, n, f) }
fn texr(n: usize, r0: usize, r1: usize, mut f: impl FnMut(f32, f32) -> R) -> Vec<u8> {
    let mut a = Vec::with_capacity(n * (r1 - r0) * 4);
    for j in r0..r1 {
        for i in 0..n {
    let c = f((i as f32 + 0.5) / n as f32, (j as f32 + 0.5) / n as f32);
            a.extend(c.map(|v| (255. * v + 0.5) as u8))
        }
    }
    a
}

// Periodic lattice shared by all octaves of a single paint pass.
fn lattice(seed: u32) -> impl Fn(f32, f32) -> f32 {
    let seed = hash(seed);
    let table: Vec<f32> =
        (0..16384u32).map(|i|
                    hash(i ^ seed) as f32 * (2. / 4294967296.) - 1.).collect();
    move |x, y|
        {
            let x = x + 512.;
            let y = y + 512.;
            let (i, j) = (x as usize, y as usize);
            let u = x - i as f32;
            let v = y - j as f32;
            let u = u * u * (3. - 2. * u);
            let v = v * v * (3. - 2. * v);
            let row =
                |j: usize|
                    {
                        let a = (j & 127) * 128;
                        mix(table[a + (i & 127)], table[a + ((i + 1) & 127)], u)
                    };
            mix(row(j), row(j + 1), v)
        }
}

fn zones(x: f32, y: f32) -> R {
    let lip = sm(25., 20., x) * sm(7., 5.3, (y + 12.).abs());
    let socket = g((x - 32.) / 19.) * g((y - 55.) / 13.);
    let hole = g((x - 8.5) / 4.) * g((y - 8.5) / 1.7);
    let crease = sm(26., 22., x) * g((y + 12.) / 1.35);
    [lip, socket, hole, crease]
}

fn folds(f: &Face, x: f32, y: f32) -> f32 {
    let old = f.age * f.age;
    let a = x.abs();
    let mut d = 0.;
    if y > 72. && y < 120. {
        let shift = f.asymmetry * 5.;
        let t =
            y + (0.0028 + 0.0016 * f.brow_ridge) * x * x +
                    0.65 * (x * 0.19 + shift).sin() + shift;
        d +=
            sm(55., 20., a) * old *
                (g((t - 89.) / 1.26) +
                            (0.7 + 0.4 * f.asymmetry) * g((t - 96.) / 1.1) +
                        0.55 * g((t - 102.) / 0.85));
        d +=
            g((a - 3. - 0.16 * (y - 72.)) / 1.28) * g((y - 77.) / 10.) *
                (0.06 + 0.66 * old);
    }
    if y > 21. && y < 70. {
        let t = a - 32.;
        let bag = y - 43. - 0.014 * t * t;
        d +=
            (0.18 + 0.76 * old) * g(t / 16.) *
                (g(bag / 2.1) + old * g((bag + 3.4) / 1.2));
        d +=
            g(t / 15.) * g((y - 63.7 + 0.007 * t * t) / 1.15) *
                (0.6 + f.hooding * 0.23);
        let z = y - 54.;
        if a > 45. {
            let r = a - 47.;
            d +=
                old * g((r - 7.) / 7.8) *
                    (g((z - 0.18 * r) / 0.88) + g((z + 0.32 * r) / 0.96) +
                            g((z + 0.71 * r) / 1.1));
        }
    }
    if y < 20. && y > -41. {
        let z = a - 28. + (y + 11.) * 0.41 + 0.011 * sq(y + 4.);
        d += g(z / 1.58) * g((y + 3.) / 17.) * (0.19 + 0.84 * old);
        d +=
            old * 0.78 * g((a - 25. + (y + 14.) * 0.19) / 1.35) *
                g((y + 22.) / 12.);
        d += g((y + 23.) / 1.5) * g(a / 13.) * 0.23;
    }
    d
}

fn marks(f: &Face, x: f32, y: f32, m: f32) -> (f32, f32) {
    let side = if f.seed % 2 == 0 { 1. } else { -1. };
    let scar =
        f.scars * g((x * side - 36. - (y - 47.) * 0.35 + 0.55 * m) / 2.) *
            g((y - 47.) / 25.);
    let burn =
        f.burn *
            sm(0.25, 0.65,
                g((x * side + 49.) / 28.) * g((y - 32.) / 37.) + 0.27 * m);
    (scar, burn)
}

fn whiskers(f: &Face, x: f32, y: f32) -> f32 {
    let top = -22. + 42. * sm(21., 83., x) - 5. * g((x - 13.) / 8.);
    let edge =
        sm(top + 7., top - 6., y) * sm(-67., -50., y) * sm(91., 65., x);
    let moustache = g((y + 3. + 0.009 * x * x) / 5.) * sm(30., 16., x);
    match f.beard_style {
        2 => moustache,
        3 => edge * sm(33., 21., x) + moustache,
        4 | 5 => edge + moustache,
        _ => f.stubble * (edge + moustache),
    }
}

/// sRGB albedo, linear perceptual roughness. The first row is v=0.
pub fn paint_skin(f: &Face, size: usize) -> Vec<u8> { skin_rows(f, size, 0, size) }
/// some rows of it, so that the work can be spread over frames
pub fn skin_rows(f: &Face, size: usize, r0: usize, r1: usize) -> Vec<u8> {
    let field = lattice(f.seed);
    let base = lerp([0.89, 0.683, 0.56], [0.335, 0.182, 0.124], f.skin_tone);
    texr(size, r0, r1,
        |u, v|
            {
                let xx = (u - 0.5) * 320.;
                let x = xx.abs();
                let y = v * 320. - 140.;
                let [lip, socket, hole, seam] = zones(x, y);
                let fade = sm(158., 151., x) * sm(170., 156., y);
                let n = field(xx * 0.13, y * 0.13) * fade;
                let m = field(xx * 0.41, y * 0.41) * fade;
                let p = field(xx * 1.6, y * 1.6) * fade;
                let cheek = g((x - 39.) / 24.) * g((y - 24.) / 21.);
                let flush =
                    cheek + g(x / 17.) * g((y - 14.) / 17.) +
                        g((x - 126.) / 22.) * g((y - 42.) / 36.);
                let mut c =
                    add(base,
                        mul([0.058, -0.042, -0.039],
                            (0.30 + 0.40 * f.redness) * (1. - 0.55 * f.skin_tone) * flush +
                                n * 0.22));
                c =
                    add(c,
                        mul([0.04, 0.041, 0.018],
                            g((y - 101.) / 22.) * g(x / 54.)));
                let plain = mul(c, 1. + 0.024 * n + 0.021 * m + 0.035 * p);
    let region = sm(93., 70., x) * sm(124., 112., y) * sm(-78., -56., y);
                if region <= 0. {
                    return [plain[0], plain[1], plain[2], 0.54]
                }
                let wet =
                    sm(16., 19., x) * sm(48., 45., x) *
                        sm(4.7, 3., (y - 55.).abs());
                c = lerp(c, [0.81, 0.37, 0.33], wet);
                let liner = g((x - 32.) / 16.) * g((y - 59.7) / 0.86);
                let brow =
                    sm(11., 18., x) * sm(58., 45., x) *
                        g((y - 71. - 4. * g((x - 39.) / 16.)) / 3.5);
                c =
                    mul(c, 1. - 0.36 * brow - (0.43 + 0.27 * f.makeup) * liner);
                let beard = whiskers(f, x, y);
                let strand = sm(0.22, 0.89, p);
                c =
                    lerp(c, [0.19, 0.166, 0.16],
                        sat(beard * (0.34 + 0.4 * strand)));
                let (scar, burn) = marks(f, xx, y, m);
                c = lerp(c, [0.59, 0.27, 0.218], burn * (0.72 + 0.24 * n));
                c = lerp(c, [0.95, 0.71, 0.59], scar);
                let stains = sm(0.23, 0.8, n + 0.31 * m + 0.22 * p) * f.dirt;
                let spots =
                    sm(0.48, 0.82, m + 0.29 * p) * f.freckles *
                        (0.27 + 0.81 * flush);
                let mole =
                    g((xx - ((f.seed % 91) as f32 - 45.)) / 1.25) *
                        g((y - ((hash(f.seed) % 59) as f32 - 26.)) / 1.21);
                let vein =
                    g((x - 55. + 0.21 * (y - 69.) + 2.6 * n + 0.4 * m) / 1.22) *
                        g((y - 71.) / 27.);
                c = lerp(c, [0.34, 0.45, 0.47], 0.18 * vein);
                let bag =
                    g((x - 30.) / 16.) *
                        g((y - 44. - 0.018 * sq(x - 30.)) / 5.);
                c =
                    lerp(c, mul([0.46, 0.29, 0.27], 1. - 0.5 * f.skin_tone),
                        bag * (0.05 + 0.19 * f.age));
                let wear = folds(f, xx, y + 0.38 * m);
                c =
                    mul(c,
                        1. - 0.17 * stains - 0.26 * spots - 0.46 * mole -
                            0.13 * wear);
                c =
                    mul(c,
                        1. - 0.14 * socket + 0.026 * n + 0.025 * m + 0.045 * p -
                            0.17 * f.freckles * sm(0.5, 0.83, p) * (0.35 + flush));
                c =
                    lerp(c,
                        mul([0.71 + 0.03 * f.makeup, 0.40 - 0.11 * f.makeup,
                                    0.35 - 0.06 * f.makeup], 1. - 0.58 * f.skin_tone),
                        lip * (0.67 + 0.17 * f.makeup + 0.09 * p));
                c = mul(c, 1. - 0.69 * seam - 0.71 * hole);
                let c = lerp(plain, c, region);
                [c[0], c[1], c[2],
                        mix(0.54,
                            0.52 + 0.32 * hole - 0.22 * wet - 0.094 * lip - 0.08 * flush
                                + m * 0.04, region)]
            })
}

/// Linear RGBA data. Slopes come from centred differences in the unwrapped chart.
pub fn paint_relief(f: &Face, size: usize) -> Vec<u8> { relief_rows(f, size, 0, size) }
pub fn relief_rows(f: &Face, size: usize, r0: usize, r1: usize) -> Vec<u8> {
    let (lo, hi) = (r0.saturating_sub(1), (r1 + 1).min(size));
    let field = lattice(f.seed);
    let mut heights = vec![0.; size * (hi - lo)];
    let mut k = 0;
    let mut data =
        texr(size, lo, hi,
            |u, v|
                {
                    let x = (u - 0.5) * 320.;
                    let y = v * 320. - 140.;
                    let a = x.abs();
                    let [lip, socket, hole, seam] = zones(a, y);
                    let m = field(x * 0.41, y * 0.41);
                    let p = field(x * 1.6, y * 1.6);
                    let (scar, burn) = marks(f, x, y, m);
    let d = if a < 77. { folds(f, x, y + 0.38 * m) } else { 0. };
    let striae = if lip > 0. { lip * field(x * 0.9, y * 0.14) } else { 0. };
                    heights[k] =
                        (p * 0.043 + m * 0.025 - 0.16 * d - 0.14 * scar +
                                                    burn * m * 0.29 + 0.12 * striae - 0.26 * seam - 0.13 * hole)
                                * sm(158., 151., a) * sm(170., 155., y);
                    k += 1;
                    let blood =
                        0.36 + 0.39 * lip + 0.24 * socket +
                                0.4 * g((a - 126.) / 20.) * g((y - 42.) / 36.) +
                            0.37 * g(a / 20.) * g((y - 11.) / 15.);
                    [0., 0.,
                            1. - 0.14 * socket - 0.56 * hole - 0.61 * seam - 0.18 * d,
                            blood]
                });
    for i in 0..heights.len() {
        let grad =
            |step: usize|
                {
                    let diff =
                        heights[(i + step).min(heights.len() - 1)] -
                            heights[i.saturating_sub(step)];
                    (128.5 + diff * size as f32 * 0.2) as u8
                };
        data[i * 4] = grad(1);
        data[i * 4 + 1] = grad(size);
    }
    data[(r0 - lo) * size * 4..(r1 - lo) * size * 4].to_vec()
}

/// Polar map. Azimuth in u, angle from the forward axis divided by pi in v.
pub fn paint_eye(f: &Face, size: usize) -> Vec<u8> {
    let c = lerp([0.263, 0.408, 0.462], [0.33, 0.17, 0.076], f.eye_colour);
    tex(size,
        |u, v|
            {
                let r = v * PI / 0.519;
                let a =
                    noise(u * 152., r * 3., f.seed) +
                        0.4 * noise(u * 61., r * 5., f.seed);
                let a =
                    mix(a,
                        noise(0., r * 3., f.seed) + 0.4 * noise(0., r * 5., f.seed),
                        sm(0.989, 1., u));
                let iris =
                    mul(lerp(c, [0.49, 0.33, 0.16],
                            0.47 * g((r - 0.48) / 0.12)),
                        (1.05 + 0.37 * a) * (1. - 0.6 * sm(0.78, 1., r)));
    let vessel = noise(u * 85. + r * 1.8, r * 2.7, f.seed ^ 45).abs();
                let sclera =
                    lerp([0.72, 0.688, 0.653], [0.68, 0.31, 0.29],
                        sm(1.2, 2.4, r) *
                            (0.18 +
                                    0.31 * sm(0.13, 0., vessel) * sm(0., 0.035, u) *
                                        sm(1., 0.965, u)));
                let c =
                    lerp(lerp([0.031, 0.022, 0.019], iris, sm(0.355, 0.404, r)),
                        sclera, sm(0.99, 1.06, r));
                [c[0], c[1], c[2], 1.]
            })
}
