//! Old forest, ancient tree, framing trees, undergrowth.
//! Wood is a `Bole`: a run of points whose section swells, splits into plates and carries knots; moss, roots and
//! lichen are laid on the same surface. Leaves come in masses of three values.
#[allow(unused_imports)]
use crate::{kit, mesh::*, noise::*};
use crate::textures::Tex;
use crate::trees::Tree;
use std::f32::consts::{PI, TAU};

pub type Run = Vec<(V3, f32)>;
fn len(a: V3) -> f32 { dot(a, a).sqrt() }

pub fn bark() -> C3 { hex(0x6b5540) }
pub fn bark_old() -> C3 { hex(0x665843) }
fn moss_dark() -> C3 { hex(0x24542a) }
fn moss_mid() -> C3 { hex(0x5c8a2c) }
fn moss_lime() -> C3 { hex(0xa8c83a) }

// ------------------------------------------------------------------ runs

/// Smooth run through a few points, `n` steps between each pair.
pub fn spline(c: &[(V3, f32)], n: usize) -> Run {
    let at = |i: i32| c[i.clamp(0, c.len() as i32 - 1) as usize];
    let mut out = vec![];
    for i in 0..c.len() as i32 - 1 {
        let q = [at(i - 1), at(i), at(i + 1), at(i + 2)];
        for k in 0..n {
            let t = k as f32 / n as f32;
            let (t2, t3) = (t * t, t * t * t);
            let w = [-0.5 * t3 + t2 - 0.5 * t, 1.5 * t3 - 2.5 * t2 + 1.0, -1.5 * t3 + 2.0 * t2 + 0.5 * t, 0.5 * t3 - 0.5 * t2];
            let (mut p, mut r) = ([0.0; 3], 0.0);
            for e in 0..4 { p = add(p, mul(q[e].0, w[e])); r += q[e].1 * w[e]; }
            out.push((p, r.max(q[1].1.min(q[2].1) * 0.9)));
        }
    }
    out.push(at(c.len() as i32 - 1));
    out
}
/// S-curved bough from `a` to `b`, thick at its shoulder, thinning to `r1`. `sway` is the swing in parts of its length.
pub fn reach(a: V3, b: V3, r0: f32, r1: f32, sway: f32, n: usize, rng: &mut Rng) -> Run {
    let d = sub(b, a);
    let l = len(d);
    let u = norm(cross(d, [0.13, 1.0, 0.07]));
    let v = norm(cross(u, d));
    let (p1, p2, s) = (rng.f() * TAU, rng.f() * TAU, if rng.f() < 0.5 { 1.0 } else { -1.0 });
    (0..=n).map(|k| {
        let t = k as f32 / n as f32;
        let pin = (t * PI).sin().max(0.0).powf(0.8);
        let x = s * (t * TAU * 0.95).sin() * 0.75 + 0.35 * (t * 11.0 + p1).sin();
        let y = 0.55 * (t * TAU * 0.8 + p2).sin() + 0.28 * (t * 9.0 + p2).cos();
        let p = add(lerp(a, b, t), add(mul(u, x * pin * sway * l), mul(v, y * pin * sway * l)));
        (p, mix(r0, r1, t.powf(0.75)) * (1.0 + 0.35 * (1.0 - t).powi(6)))
    }).collect()
}

// ------------------------------------------------------------------ wood

pub struct Bole { pts: Run, side: Vec<V3>, up: Vec<V3>, dir: Vec<V3>, at: Vec<f32>, knots: Vec<(f32, f32, f32)>, plates: i32, seed: u32, ridge: f32, wide: f32 }
impl Bole {
    /// `ridge`: how deep the bark is split, 0..1. `knots`: how many scars of lost branches.
    pub fn new(pts: Run, ridge: f32, knots: usize, seed: u32) -> Bole {
        let n = pts.len();
        let mut s = norm([1.0, 0.03, 0.12]);
        let (mut side, mut up, mut dir, mut at) = (vec![], vec![], vec![], vec![]);
        let mut l = 0.0;
        for k in 0..n {
            if k > 0 { l += len(sub(pts[k].0, pts[k - 1].0)); }
            let d = norm(sub(pts[(k + 1).min(n - 1)].0, pts[k.saturating_sub(1)].0));
            let z = norm(cross(s, d));
            s = norm(cross(d, z));
            side.push(s); up.push(z); dir.push(d); at.push(l);
        }
        let wide = pts[n / 5].1.max(pts[n / 2].1);
        let mut g = Rng::new(seed * 5 + 1);
        let knots = (0..knots).map(|_| (l * g.range(0.10, 0.85), g.f() * TAU, g.range(0.35, 0.6))).collect();
        Bole { plates: (TAU * wide / 0.85).round().clamp(4.0, 9.0) as i32, pts, side, up, dir, at, knots, seed, ridge, wide }
    }
    /// Swelling of the section at ring k, angle a: factor of the radius, and how deep in a cleft (0..1).
    fn skin(&self, k: usize, a: f32) -> (f32, f32) {
        let (r, l) = (self.pts[k].1, self.at[k]);
        let t = a / TAU;
        let (p, w) = (self.plates, self.wide);
        // plates twist slowly around the trunk
        let x = t * p as f32 + l / (w * 9.0) + 0.5 * grad(t * 2.0, l / (w * 3.0), self.seed + 5, 2);
        let rib = grad(x, l / (w * 3.4), self.seed, p) + 0.45 * grad(x * 2.0 + 3.0, l / (w * 1.5), self.seed + 1, p * 2);
        let cleft = 1.0 - smooth(0.0, 0.30, rib.abs());
        let low = grad(t * 3.0, l / (w * 3.0) + 9.0, self.seed + 3, 3) + 0.5 * grad(t * 2.0, l / (w * 1.6), self.seed + 4, 2);
        let lip = smooth(0.26, 0.34, rib) * (1.0 - smooth(0.42, 0.56, rib));
        let mut f = 1.0 + 0.24 * low + self.ridge * (0.07 - 0.20 * cleft + 0.09 * smooth(0.1, 0.5, rib.abs()));
        let mut c = cleft - 0.75 * lip;
        for (kl, ka, ks) in &self.knots {
            let da = ((a - ka + PI).rem_euclid(TAU) - PI) * r;
            let q = (da * da + (l - kl).powi(2)).sqrt() / (ks * w);
            f += 0.30 * (-(q - 0.55).powi(2) * 7.0).exp() - 0.12 * (-q * q * 9.0).exp();
            c = c.max((-q * q * 8.0).exp());
        }
        (f, c)
    }
    fn dir_at(&self, k: usize, a: f32) -> V3 { add(mul(self.side[k], a.cos()), mul(self.up[k], a.sin())) }
    fn on(&self, k: usize, a: f32, lift: f32) -> V3 { add(self.pts[k].0, mul(self.dir_at(k, a), self.pts[k].1 * self.skin(k, a).0 + lift)) }

    /// Bark. `metres`: length of one repeat of the painted layer.
    pub fn wood(&self, m: &mut Mesh, seg: usize, col: C3, metres: f32) {
        let n = self.pts.len();
        let around = (self.wide * TAU / metres).round().max(1.0);
        let (mut pos, mut c, mut uv) = (vec![], vec![], vec![]);
        for k in 0..n { for s in 0..=seg {
            let a = (s % seg) as f32 / seg as f32 * TAU;
            pos.push(self.on(k, a, 0.0));
            let (_, cleft) = self.skin(k, a);
            let d = self.dir_at(k, a);
            let v = 1.10 - 0.66 * cleft * self.ridge.min(1.0) + 0.10 * d[1];
            // undersides keep the cold of the shade
            let cold = 0.5 - 0.5 * d[1];
            c.push([col[0] * v * (1.0 - 0.18 * cold), col[1] * v * (1.0 - 0.07 * cold), col[2] * v * (1.0 + 0.06 * cold)]);
            uv.push([s as f32 / seg as f32 * around, self.at[k] / metres]);
        } }
        let was = m.mat;
        m.mat = BARK;
        grid(m, seg, n - 1, true, &pos, &c, &uv, |i| self.pts[i / (seg + 1)].0, |_| 0.0);
        m.mat = was;
    }
    /// Cushions of moss along the upper side. `lush` widens the cover, `thick` in metres.
    pub fn moss(&self, m: &mut Mesh, nu: usize, lush: f32, thick: f32) {
        let n = self.pts.len();
        let end = self.at[n - 1];
        let (mut pos, mut c, mut uv) = (vec![], vec![], vec![]);
        for k in 0..n {
            let d = self.dir[k];
            let r = self.pts[k].1;
            // on upright wood it keeps to the shaded side
            let level = 1.0 - d[1].abs();
            let want = norm(add(mul([0., 1., 0.], level + 0.05), mul([-0.35, 0.0, -0.94], 0.35 * (1.0 - level))));
            let mid = dot(want, self.up[k]).atan2(dot(want, self.side[k]));
            let l = self.at[k];
            let edge = smooth(0.0, 0.05, l / end) * (1.0 - smooth(0.90, 1.0, l / end));
            for i in 0..=nu {
                let q = i as f32 / nu as f32 * 2.0 - 1.0;
                let ragged = 0.55 * grad(l / 0.9, q.signum() * 7.0 + 3.0, self.seed + 21, 0) + 0.45 * grad(l / 0.35, q.signum() * 5.0, self.seed + 22, 0);
                let w = ((0.50 + 0.85 * level) * lush + 0.40 * ragged * lush.min(1.0)).clamp(0.05, 2.2) * edge;
                let a = mid + q * w;
                let (d1, _, id) = worley(l / 0.75 + 50.0, a * r / 0.75 + 50.0, self.seed + 23, 0);
                let puff = (1.0 - d1 * d1 * 1.3).max(0.0);
                let body = (1.0 - q * q).max(0.0).powf(0.45);
                let t = thick * body * (0.25 + 0.95 * puff * (0.7 + 0.5 * id)) - (1.0 - body) * 0.10 * r.min(1.0);
                pos.push(self.on(k, a, t * edge.max(0.05)));
                let v = self.dir_at(k, a)[1] * 0.34 + puff * 0.40 + 0.22 * body - 0.12 + 0.34 * (id - 0.5);
                c.push(mul(if v < 0.5 { lerp(moss_dark(), moss_mid(), smooth(0.05, 0.5, v)) } else { lerp(moss_mid(), moss_lime(), smooth(0.5, 0.95, v)) }, 0.92 + 0.16 * id));
                uv.push([l / 1.5, (a - mid).abs() * r / 1.5]);
            }
        }
        let was = m.mat;
        m.mat = STRAW;
        grid(m, nu, n - 1, false, &pos, &c, &uv, |i| self.pts[i / (nu + 1)].0, |_| 0.0);
        m.mat = was;
    }
    /// Old man's beard: tapering strands under the wood, in bunches.
    pub fn lichen(&self, m: &mut Mesh, bunches: usize, long: f32) {
        let mut g = Rng::new(self.seed + 61);
        for _ in 0..bunches {
            let k = (self.pts.len() as f32 * g.range(0.22, 0.96)) as usize;
            if self.dir[k][1].abs() > 0.75 { continue; }
            let (p, r) = self.pts[k];
            let big = g.range(0.5, 1.0) * long;
            for _ in 0..7 + g.u() % 5 {
                let o = add(p, add(mul(self.dir[k], g.s() * 0.45 * big), [g.s() * r * 0.35, -r * 0.8, g.s() * r * 0.35]));
                strand(m, o, big * g.range(0.45, 1.0), 0.025 + 0.030 * big * g.f(), g.f() * PI, g.u());
            }
        }
    }
    /// Every `n`-th ring only: the same surface for far away.
    pub fn thin(mut self, n: usize) -> Bole {
        let last = self.pts.len() - 1;
        let keep = |k: usize| k % n == 0 && k + n / 2 < last || k == last;
        fn cut<T: Copy>(v: &mut Vec<T>, keep: &dyn Fn(usize) -> bool) { let mut k = 0; v.retain(|_| { k += 1; keep(k - 1) }); }
        cut(&mut self.pts, &keep); cut(&mut self.side, &keep); cut(&mut self.up, &keep); cut(&mut self.dir, &keep); cut(&mut self.at, &keep);
        self
    }
    pub fn point(&self, t: f32) -> (V3, f32) { self.pts[((self.pts.len() - 1) as f32 * t) as usize] }
}
fn strand(m: &mut Mesh, o: V3, l: f32, w: f32, yaw: f32, seed: u32) {
    let (s, c) = yaw.sin_cos();
    let u = [c, 0., s];
    let tint = lerp(hex(0x6f8a62), hex(0xb9c99a), hashf(seed as i32, 3, 9));
    for f in [1.0f32, -1.0] {
        let b = m.pos.len() as u32;
        for j in 0..=3 {
            let t = j as f32 / 3.0;
            let p = add(o, [0.10 * l * (t * 4.0 + seed as f32).sin() * t, -l * t, 0.10 * l * (t * 3.0 + yaw * 5.0).cos() * t]);
            let hw = w * [0.7, 1.0, 0.65, 0.05][j as usize];
            let nn = norm([-s * f, -0.25, c * f]);
            let cc = mul(tint, 0.62 + 0.45 * t);
            m.v(sub(p, mul(u, hw)), nn, [0., t], [0., t * 0.7], cc);
            m.v(add(p, mul(u, hw)), nn, [1., t], [0., t * 0.7], cc);
            if j > 0 { let q = b + (j as u32 - 1) * 2; kit::face(m, q, q + 1, q + 2); kit::face(m, q + 1, q + 3, q + 2); }
        }
    }
}
/// Sheet over (nu+1) x (nv+1) points with smooth normals pointing away from `core`.
fn grid(m: &mut Mesh, nu: usize, nv: usize, closed: bool, pos: &[V3], col: &[C3], uv: &[[f32; 2]], core: impl Fn(usize) -> V3, sway: impl Fn(usize) -> f32) {
    let w = nu + 1;
    let b = m.pos.len() as u32;
    let mut flip = 0.0;
    let nrm: Vec<V3> = (0..pos.len()).map(|i| {
        let (s, k) = (i % w, i / w);
        let (s0, s1) = if closed { ((s % nu + nu - 1) % nu, (s % nu + 1) % nu) } else { (s.saturating_sub(1), (s + 1).min(nu)) };
        let du = sub(pos[k * w + s1], pos[k * w + s0]);
        let dv = sub(pos[(k + 1).min(nv) * w + s], pos[k.saturating_sub(1) * w + s]);
        let n = norm(cross(du, dv));
        let o = dot(n, norm(sub(pos[i], core(i))));
        flip += o;
        if o < 0.0 { mul(n, -1.0) } else { n }
    }).collect();
    for i in 0..pos.len() { m.v(pos[i], nrm[i], uv[i], [0., sway(i)], col[i]); }
    for k in 0..nv as u32 { for s in 0..nu as u32 {
        let a = b + k * w as u32 + s;
        let e = w as u32;
        // du x dv looks outwards when `flip` is positive
        if flip > 0.0 { m.tri(a, a + 1, a + e); m.tri(a + 1, a + e + 1, a + e); } else { m.tri(a, a + e, a + 1); m.tri(a + 1, a + e, a + e + 1); }
    } }
}
/// Roots that leave the foot of a trunk like fingers, arch once and dive into the ground.
/// `r`: radius of the trunk, `far`: how far they run, `drop`: depth under the origin where they end.
pub fn roots(foot: V3, r: f32, n: usize, far: f32, high: f32, drop: f32, seed: u32) -> Vec<Run> {
    let mut g = Rng::new(seed + 700);
    (0..n).map(|k| {
        let a = (k as f32 + 0.35 * g.s()) / n as f32 * TAU + seed as f32;
        let (d, s) = ([a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
        let f = far * g.range(0.7, 1.15);
        let bend = g.s() * 0.32 * f;
        let h = high * g.range(0.75, 1.2);
        let p = |x: f32, y: f32, z: f32| add(foot, add(mul(d, x), add(mul(s, z), [0., y, 0.])));
        spline(&[
            (p(r * 0.50, h, 0.), r * 0.40), (p(r * 0.98, h * 0.36, bend * 0.05), r * 0.38), (p(r + f * 0.28, 0.04 * r, bend * 0.50), r * 0.27),
            (p(r + f * 0.62, -0.05 * r, bend * 0.95), r * 0.16), (p(r + f, -drop, bend * 0.55), r * 0.05),
        ], 4)
    }).collect()
}

// ------------------------------------------------------------------ leaves

/// Corners of the eight-sided card that hugs the painted spray, in card uv. Index 0 broad leaves, 1 needles.
fn hull(kind: usize) -> &'static [[f32; 2]; 8] {
    static H: std::sync::OnceLock<[[[f32; 2]; 8]; 2]> = std::sync::OnceLock::new();
    &H.get_or_init(|| [0, 1].map(|k| fit(&crate::textures::leaf_card(512, k as u32, 3 + k as u32))))[kind]
}
fn fit(t: &Tex) -> [[f32; 2]; 8] {
    let mut far = [0.0f32; 8];
    for y in 0..t.h { for x in 0..t.w { if t.px[(y * t.w + x) * 4 + 3] > 0 {
        let p = [(x as f32 + 0.5) / t.w as f32 - 0.5, (y as f32 + 0.5) / t.h as f32 - 0.5];
        for (k, f) in far.iter_mut().enumerate() { let a = k as f32 * TAU / 8.0; *f = f.max(p[0] * a.cos() + p[1] * a.sin()); }
    } } }
    std::array::from_fn(|k| {
        let (a, b) = (k as f32 * TAU / 8.0, (k + 1) as f32 * TAU / 8.0);
        let (d0, d1) = (far[k] + 0.004, far[(k + 1) % 8] + 0.004);
        let det = (b - a).sin();
        [0.5 + (d0 * b.sin() - d1 * a.sin()) / det, 0.5 + (d1 * a.cos() - d0 * b.cos()) / det]
    })
}
/// Corners per card in every tree mesh.
pub const RIM: usize = 8;
/// Spray of leaves centred at c, facing n, lit from `ln`.
#[allow(clippy::too_many_arguments)]
pub fn spray(m: &mut Mesh, kind: usize, c: V3, n: V3, ln: V3, size: f32, roll: f32, col: C3, sway: f32) {
    let x = Xf::along([0.; 3], n, [1.; 3]);
    let (s, k) = roll.sin_cos();
    let u = mul(add(mul(x.x, k), mul(x.z, s)), size);
    let v = mul(add(mul(x.x, -s), mul(x.z, k)), size);
    let b = m.pos.len() as u32;
    // bent like a leaf in the hand, so that no card is ever seen as a line
    for (i, q) in hull(kind).iter().enumerate() {
        let lift = size * [0.10, -0.03, -0.12, -0.03][i % 4];
        m.v(add(add(c, mul(x.y, lift)), add(mul(u, q[0] - 0.5), mul(v, 0.5 - q[1]))), ln, *q, [0., sway], col);
    }
    for q in 1..RIM as u32 - 1 { m.tri(b, b + q, b + q + 1); }
    m.ctr.extend([c; RIM]);
}
/// One mass of foliage: a lumpy shell, thin underneath, in three values, with loose sprigs at its rim.
/// `crown`: middle of the whole tree, `n`: sprays, `size`: side of a spray, `tones`: light, middle, dark.
#[allow(clippy::too_many_arguments)]
pub fn mass(m: &mut Mesh, kind: usize, c: V3, r: V3, crown: V3, n: usize, size: f32, tones: &[C3; 3], sway: f32, g: &mut Rng) {
    for k in 0..n {
        // even cover of the shell; few underneath
        let y = 1.0 - 1.72 * (k as f32 + g.f()) / n as f32;
        let a = k as f32 * 2.39996 + g.s() * 0.35;
        let q = (1.0 - y * y).max(0.0).sqrt();
        let d = [q * a.cos(), y, q * a.sin()];
        let loose = k % 9 == 4;
        let lump = 0.86 + 0.20 * (a * 3.0 + c[0]).sin() * q + g.s() * 0.10;
        let e = if loose { 1.02 } else { lump * 0.88 };
        let p = add(c, [d[0] * r[0] * e, d[1] * r[1] * e, d[2] * r[2] * e]);
        let big = norm(sub(p, crown));
        let ln = norm(add(add(mul(d, 0.95), mul(big, 0.45)), [g.s() * 0.09, 0.10 + g.s() * 0.09, g.s() * 0.09]));
        let f = norm(add(mul(d, 0.62), [g.s() * 0.9, g.s() * 0.6, g.s() * 0.9]));
        // three values: crown of the mass, its flank, its belly
        let v = 0.62 * d[1] + 0.30 * big[1] + 0.13 * (a * 2.0 + c[0] * 3.0).sin() * q;
        let t = if v > 0.42 { tones[0] } else if v > -0.05 { tones[1] } else { tones[2] };
        spray(m, kind, p, f, ln, size * if loose { g.range(0.55, 0.75) } else { g.range(0.85, 1.2) }, g.f() * TAU, mul(t, g.range(0.95, 1.05)), sway);
    }
}
/// Light, middle and dark of one leaf colour: warmer up, colder down.
pub fn tones(c: C3) -> [C3; 3] { [[c[0] * 1.26, c[1] * 1.14, c[2] * 0.86], c, [c[0] * 0.42, c[1] * 0.58, c[2] * 0.86]] }

/// The painted spray itself. RGB = tone, unused, random; A = cover. Bunches of leaves over one another, each light on top.
pub fn leaf_spray(n: usize, seed: u32) -> Tex {
    let mut px = vec![0u8; n * n * 4];
    let mut g = Rng::new(seed);
    let nf = n as f32;
    // bunches: a ring, a second one, the heart last
    let mut bunch: Vec<(f32, f32, f32)> = (0..9).map(|k| { let a = (k as f32 + 0.3 * g.s()) / 9.0 * TAU; let r = g.range(0.24, 0.325); (a.cos() * r, a.sin() * r, g.range(0.09, 0.125)) }).collect();
    bunch.extend((0..5).map(|k| { let a = (k as f32 + 0.3 * g.s()) / 5.0 * TAU + 0.4; (a.cos() * 0.16, a.sin() * 0.16, g.range(0.12, 0.15)) }));
    bunch.push((0.01, -0.02, 0.15));
    let leaf = |cx: f32, cy: f32, dir: f32, len: f32, tone: f32, px: &mut Vec<u8>, rnd: u8| {
        let (s, c) = dir.sin_cos();
        let r = (len * nf).ceil() as i32 + 1;
        let (ox, oy) = ((0.5 + cx) * nf, (0.5 + cy) * nf);
        for j in -r..=r { for i in -r..=r {
            let (x, y) = (ox as i32 + i, oy as i32 + j);
            if x < 1 || y < 1 || x >= n as i32 - 1 || y >= n as i32 - 1 { continue; }
            let (u, v) = ((i as f32 * c + j as f32 * s) / (len * nf), (-i as f32 * s + j as f32 * c) / (len * nf));
            // oval, broadest near the stalk, drawn to a soft point
            let half = 0.60 * (1.0 - u * u).max(0.0).powf(0.7) * (1.0 - 0.38 * u);
            if v.abs() >= half { continue; }
            let o = ((y * n as i32 + x) * 4) as usize;
            // a dark lower edge parts each leaf from the next
            let t = tone + if v > 0.0 { -0.06 } else { 0.06 } - 0.30 * smooth(0.55, 0.95, v / half);
            px[o..o + 4].copy_from_slice(&[(t.clamp(0.0, 1.0) * 255.0) as u8, 0, rnd, 255]);
        } }
    };
    for (b, (bx, by, br)) in bunch.iter().enumerate() {
        for k in 0..44 {
            let t = 1.0 - k as f32 / 44.0;
            let a = k as f32 * 2.39996 + b as f32;
            let r = br * (0.15 + 0.92 * t.sqrt());
            let (x, y) = (bx + a.cos() * r, by + a.sin() * r * 0.92);
            // light on the upper left of each bunch, shade tucked below
            let tone = 0.50 - 0.42 * (a.sin() * r / br) - 0.16 * (a.cos() * r / br) + 0.27 * g.s() + 0.05 * (b as f32 / 7.0 - 1.0);
            let q = g.u() as u8;
            leaf(x, y, a + g.s() * 0.5, g.range(0.034, 0.050), tone, &mut px, q);
        }
    }
    // a few that let go
    for _ in 0..12 { let a = g.f() * TAU; let r = g.range(0.40, 0.43); let q = g.u() as u8; leaf(a.cos() * r, a.sin() * r, g.f() * TAU, g.range(0.032, 0.044), 0.6, &mut px, q); }
    for p in px.chunks_mut(4) { if p[3] == 0 { p[0] = 120; } }
    Tex { w: n, h: n, px }
}

// ------------------------------------------------------------------ old forest

/// Runs of an arch's two trunks, the bough that crosses included. Collision uses the same.
pub fn arch_boles(seed: u32) -> Vec<Run> {
    let mut g = Rng::new(3000 + seed);
    let half = g.range(16.0, 21.0);
    let rise = g.range(14.5, 18.0);
    let w = |g: &mut Rng, a: f32| g.s() * a;
    // the old one: leans in, buckles, throws its bough across the way and lets it sag to a knee before the tip
    let a = spline(&[
        ([-half, -3.5, 0.0], 3.0), ([-half + 0.2, 1.0, 0.2], 2.75), ([-half + 0.8, 2.8, 0.5], 2.15), ([-half + 1.6, 5.2, 0.9 + w(&mut g, 0.6)], 1.95), ([-half + 1.2, 8.6, 0.2], 1.75),
        ([-half + 4.6, 12.2, -0.8 + w(&mut g, 0.8)], 1.62), ([-half + 10.0, rise * 0.95, -0.4], 1.42), ([-half * 0.12, rise + 0.5, 1.0 + w(&mut g, 0.8)], 1.18),
        ([half * 0.24, rise * 0.86, 1.3], 0.98), ([half * 0.42, rise * 0.72, 0.4 + w(&mut g, 0.8)], 0.80), ([half * 0.62, rise * 0.80, -0.8], 0.52), ([half * 0.86, rise * 0.98, -1.6], 0.20), ([half * 1.02, rise * 1.02, -2.2], 0.04),
    ], 6);
    // the younger: rises from the other bank and answers above
    let b = spline(&[
        ([half, -3.5, 0.8], 2.2), ([half - 0.1, 1.0, 0.7], 1.95), ([half + 0.4, 2.6, 0.2], 1.48), ([half + 1.0, 5.0, -0.4 + w(&mut g, 0.6)], 1.32), ([half + 0.4, 9.0, -1.8], 1.12),
        ([half - 2.6, 13.4, -2.2 + w(&mut g, 0.8)], 0.96), ([half - 3.0, 18.0, -1.2], 0.72), ([half - 7.0, 22.0, -0.4], 0.44), ([half - 11.0, 24.0, 0.8], 0.10),
    ], 6);
    vec![a, b]
}

/// Mossy giants that vault over the paths. lod 0 near, 1 far; the leaves are the same in both.
pub fn arch(seed: u32, lod: u8) -> Tree {
    let mut t = Tree::default();
    let mut g = Rng::new(4000 + seed);
    let near = lod == 0;
    let col = bark_old();
    let pal = tones(hex(0x4f8a3c));
    let lime = tones(hex(0x9cc43a));
    let runs = arch_boles(seed);
    // fewer rings far away, on the same course
    let form = |r: Run, ridge: f32, knots: usize, s: u32, n: usize| { let b = Bole::new(r, ridge, knots, s); if near { b } else { b.thin(n) } };
    let boles: Vec<Bole> = runs.iter().enumerate().map(|(k, r)| form(r.clone(), 1.0, 5, seed * 10 + k as u32, 4)).collect();
    for (k, b) in boles.iter().enumerate() {
        b.wood(&mut t.wood, if near { [22, 18][k] } else { 9 }, col, 2.6);
        b.moss(&mut t.wood, if near { 10 } else { 4 }, 1.25, 0.42);
        if near { b.lichen(&mut t.wood, 11, 2.3); }
        let foot = [runs[k][6].0[0], 1.0, runs[k][6].0[2]];
        for (q, r) in roots(foot, [2.3, 1.6][k], [7, 6][k], [6.0, 4.6][k], 2.2, 1.6, seed * 3 + k as u32).into_iter().enumerate() {
            let r = form(r, 0.7, 0, seed * 50 + q as u32, 4);
            r.wood(&mut t.wood, if near { 10 } else { 5 }, mul(col, 0.92), 2.6);
            if near && q % 2 == 0 { r.moss(&mut t.wood, 6, 0.9, 0.16); }
        }
    }
    // boughs that carry the crowns
    let crown = [0.0, 13.0, 0.0];
    let mut plan: Vec<(usize, f32, V3, f32)> = vec![];
    for (b, u, up, out) in [(0usize, 0.36f32, 9.5f32, -7.0f32), (0, 0.47, 9.0, 1.0), (0, 0.56, 10.0, 6.0), (0, 0.66, 8.5, -2.0), (1, 0.50, 6.0, 7.5), (1, 0.66, 8.0, 3.0), (1, 0.84, 5.0, -4.0)] {
        let z = if plan.len() % 2 == 0 { 1.0 } else { -1.0 };
        plan.push((b, u, [out + g.s() * 2.0, up + g.s() * 1.5, z * g.range(4.0, 9.0)], g.range(3.4, 4.6)));
    }
    for (k, (b, u, d, r)) in plan.iter().enumerate() {
        let (p, w) = boles[*b].point(*u);
        let e = add(p, *d);
        let run = reach(p, e, (w * 0.46).min(0.62), 0.12, 0.13, 9, &mut g);
        let q = form(run.clone(), 0.7, 1, seed * 90 + k as u32, 3);
        q.wood(&mut t.wood, if near { 9 } else { 5 }, mul(col, 0.95), 2.0);
        if near { q.moss(&mut t.wood, 5, 0.75, 0.15); }
        // twigs to three neighbouring masses
        for (j, at) in [5usize, 7, 9].into_iter().enumerate() {
            let a = k as f32 * 1.3 + j as f32 * 2.2;
            let c = add(run[at].0, [a.cos() * r * 0.95, 0.8 + g.s() * 0.9 + j as f32 * 0.6, a.sin() * r * 0.95]);
            let s = r * [0.78, 0.9, 1.0][j];
            let tw = reach(run[at].0, sub(c, [0., s * 0.2, 0.]), 0.15, 0.03, 0.16, 5, &mut g);
            form(tw, 0.3, 0, k as u32, 3).wood(&mut t.wood, if near { 6 } else { 3 }, mul(col, 0.9), 1.5);
            mass(&mut t.leaf, 0, c, [s, s * 0.62, s], crown, 36, 1.65, &pal, 0.9, &mut g);
        }
    }
    // twigs with a handful of leaves inside the vault, where the light comes through
    for k in 0..7 {
        let (p, w) = boles[k % 2].point([0.62, 0.34, 0.74, 0.52, 0.86, 0.72, 0.95][k]);
        let a = g.f() * TAU;
        let e = add(p, [a.cos() * 3.2, g.range(-2.6, 0.6), a.sin() * 3.0]);
        let run = reach(p, e, (w * 0.22).clamp(0.05, 0.17), 0.02, 0.2, 7, &mut g);
        form(run.clone(), 0.3, 0, k as u32, 3).wood(&mut t.wood, if near { 6 } else { 3 }, mul(col, 0.9), 1.5);
        for at in [4usize, 6, 7] { mass(&mut t.leaf, 0, add(run[at].0, [g.s() * 0.5, -0.15, g.s() * 0.5]), [0.9, 0.5, 0.9], crown, 8, 0.95, &lime, 0.9, &mut g); }
    }
    t
}

// ------------------------------------------------------------------ the ancient tree

/// Tree of the mirror lake: broad dome of ten masses with sky between them, on a trunk that five people cannot span.
pub fn ancient() -> Tree {
    let mut t = Tree::default();
    let mut g = Rng::new(808);
    let col = hex(0x705640);
    let pal = tones(hex(0x4c7a38));
    let trunk = spline(&[([0., -3.5, 0.], 6.2), ([0., -0.5, 0.], 4.9), ([0.1, 2.0, 0.], 3.9), ([0.3, 5.0, 0.2], 3.3), ([0.1, 9.0, -0.1], 3.0), ([-0.3, 13.0, 0.2], 2.95), ([0., 16.5, 0.], 2.7), ([0.2, 19.5, 0.1], 1.9), ([0.3, 23.0, 0.2], 1.3), ([-1.2, 28.0, 0.8], 0.9), ([0.4, 33.0, -0.4], 0.45)], 4);
    let b = Bole::new(trunk, 1.0, 7, 81);
    b.wood(&mut t.wood, 36, col, 4.0);
    for (k, r) in roots([0., 0.3, 0.], 3.9, 11, 12.0, 5.0, 2.6, 17).into_iter().enumerate() {
        let r = Bole::new(r, 0.8, 0, 300 + k as u32);
        r.wood(&mut t.wood, 13, mul(col, 0.94), 4.0);
        if k % 3 == 0 { r.moss(&mut t.wood, 6, 0.8, 0.22); }
    }
    // six great limbs, forking
    let mut arms: Vec<Run> = vec![];
    for k in 0..6 {
        let a = (k as f32 + 0.5) / 6.0 * TAU + g.s() * 0.16;
        let y0 = 13.5 + 3.0 * (k % 3) as f32 * 0.5;
        let from = [a.cos() * 1.5, y0, a.sin() * 1.5];
        let end = [a.cos() * 20.0, g.range(25.5, 28.5), a.sin() * 20.0];
        let run = reach(from, end, 1.75, 0.5, 0.13, 14, &mut g);
        Bole::new(run.clone(), 0.9, 2, 400 + k as u32).wood(&mut t.wood, 14, col, 3.4);
        // the fork climbs inward to the upper crown
        let p = run[6].0;
        let e = [(a + 0.45).cos() * 13.0, g.range(33.0, 36.0), (a + 0.45).sin() * 13.0];
        let up = reach(p, e, 0.95, 0.25, 0.15, 10, &mut g);
        Bole::new(up.clone(), 0.8, 1, 420 + k as u32).wood(&mut t.wood, 11, col, 3.0);
        // and one droops towards the water
        let e = [(a - 0.42).cos() * 29.0, g.range(17.0, 19.5), (a - 0.42).sin() * 29.0];
        let down = reach(run[9].0, e, 0.62, 0.12, 0.13, 10, &mut g);
        Bole::new(down.clone(), 0.7, 1, 440 + k as u32).wood(&mut t.wood, 9, col, 2.6);
        arms.push(run[5..].to_vec()); arms.push(up); arms.push(down[3..].to_vec());
    }
    arms.push(b.pts[34..].to_vec());
    let mut lobes: Vec<(V3, V3, usize)> = vec![([0.5, 38.5, 0.], [12.5, 7.5, 12.5], 9)];
    for k in 0..3 { let a = k as f32 / 3.0 * TAU + 0.9; lobes.push(([a.cos() * 15.5, 33.5 + g.s(), a.sin() * 15.5], [10.0, 6.2, 10.0], 8)); }
    for k in 0..6 { let a = (k as f32 + 0.5) / 6.0 * TAU + g.s() * 0.10; lobes.push(([a.cos() * 26.0, 27.0 + g.s() * 1.6, a.sin() * 26.0], [g.range(8.8, 10.4), 5.6, g.range(8.8, 10.4)], 8)); }
    // skirts that hang below the dome
    for k in 0..6 { let a = (k as f32 + 0.5) / 6.0 * TAU - 0.42; lobes.push(([a.cos() * 30.0, 18.8 + g.s() * 1.2, a.sin() * 30.0], [5.6, 2.8, 5.6], 4)); }
    for (c, r, n) in lobes {
        for q in 0..n {
            // lumps over the mass, none in its belly
            let y = 1.0 - 1.35 * (q as f32 + 0.5) / n as f32;
            let a = q as f32 * 2.39996 + c[0];
            let k = (1.0 - y * y).max(0.0).sqrt();
            let p = add(c, [k * a.cos() * r[0] * 0.66, y * r[1] * 0.62, k * a.sin() * r[2] * 0.66]);
            let s = r[0] * g.range(0.36, 0.47);
            let near = arms.iter().flatten().min_by(|u, v| len(sub(u.0, p)).total_cmp(&len(sub(v.0, p)))).unwrap().0;
            let w = 0.10 + 0.012 * len(sub(near, p));
            let tw = reach(near, sub(p, [0., s * 0.25, 0.]), w * 1.7, 0.06, 0.15, 6, &mut g);
            Bole::new(tw, 0.4, 0, q as u32).wood(&mut t.wood, 6, col, 2.4);
            mass(&mut t.leaf, 0, p, [s, s * 0.68, s], [0., 20.0, 0.], 38, 2.0, &pal, 1.0, &mut g);
        }
    }
    t
}

// ------------------------------------------------------------------ trees that frame a view

/// Course of the trunk of a framing tree; collision uses the same.
pub fn cliff_run(kind: u32) -> Run {
    if kind == 0 {
        spline(&[([-1.3, -1.2, 0.], 0.85), ([-0.1, 0.35, 0.], 0.66), ([1.5, 1.15, 0.2], 0.52), ([2.9, 1.30, 0.1], 0.47), ([4.0, 2.1, -0.2], 0.43), ([4.25, 3.4, -0.1], 0.38), ([3.4, 4.5, 0.2], 0.32), ([2.9, 5.7, 0.1], 0.25), ([3.6, 6.9, -0.2], 0.17), ([4.0, 8.0, 0.], 0.07)], 6)
    } else {
        spline(&[([-0.2, -1.2, 0.], 0.80), ([0.05, 0.4, 0.], 0.56), ([0.6, 1.9, 0.1], 0.42), ([1.8, 3.2, -0.1], 0.36), ([2.6, 4.4, 0.2], 0.29), ([3.1, 5.8, 0.], 0.18), ([3.0, 7.2, 0.1], 0.06)], 6)
    }
}
/// Where framing trees stand: kind, foot, the way they lean, scale. Two are set for the reference views,
/// the rest grow by themselves on brinks all over the map. Other regions may push their own into `Layout::frames`.
pub fn frames(w: &crate::world::World, lane: &crate::tour::Lane) -> Vec<(u32, V3, f32, f32)> {
    use crate::world::*;
    let mut out = vec![];
    // seen from a point of the map facing `yaw`: so far ahead, so far to the right, leaning to the right
    for (kind, x, z, yaw, ahead, right, s) in [(0u32, -1560.0f32, 1510.0f32, -118.0f32, 3.6f32, -8.2f32, 0.78f32), (1, 1700.0, 1020.0, -115.6, 6.0, -13.0, 1.0)] {
        let a = yaw.to_radians();
        let (f, r) = ([a.sin(), a.cos()], [-a.cos(), a.sin()]);
        let (px, pz) = (x + f[0] * ahead + r[0] * right, z + f[1] * ahead + r[1] * right);
        out.push((kind, [px, w.height(px, pz), pz], (-r[1]).atan2(r[0]), s));
    }
    for k in 0..26000i32 {
        let (x, z) = ((hashf(k, 1, 771) - 0.5) * 9600.0, (hashf(k, 2, 771) - 0.5) * 9600.0);
        let y = w.height(x, z);
        if y < 14.0 || y > 420.0 || w.slope(x, z) > 0.55 { continue; }
        if dist(CITY, x, z) < 700.0 || dist(TEMPLE, x, z) < 90.0 || dist(CRYSTAL, x, z) < 260.0 || dist(OLD_FOREST, x, z) < 420.0 || dist(VILLAGE, x, z) < 260.0 || dist(LAKE, x, z) < 200.0 { continue; }
        if lane.dist(x, z) < 12.0 || w.net.edge(x, z) < 5.0 || w.net.tunnel.over(x, z).is_some() { continue; }
        if [w.net.terrace, w.net.gazebo, w.net.church].iter().any(|s| dist((s.0[0], s.0[2]), x, z) < 45.0) || [(-1560.0, 1510.0), (1700.0, 1020.0), (-3160.0, -2040.0), (LIGHTHOUSE.0, LIGHTHOUSE.1)].iter().any(|p| dist(*p, x, z) < 45.0) { continue; }
        // the way the ground falls off, if it does
        let Some((a, fall)) = (0..12).map(|q| { let a = q as f32 / 12.0 * TAU; (a, y - w.height(x + a.cos() * 13.0, z + a.sin() * 13.0)) }).max_by(|p, q| p.1.total_cmp(&q.1)) else { continue };
        if fall < 11.0 { continue; }
        if out.iter().any(|(_, p, _, _): &(u32, V3, f32, f32)| dist((p[0], p[2]), x, z) < 60.0) { continue; }
        out.push(((k % 5 < 2) as u32, [x, y, z], -a, 0.85 + 0.6 * hashf(k, 3, 771)));
    }
    out
}
/// `kind` 0: pine twisted by the wind, grown out over an edge; 1: oak on a ledge. They lean along +X.
/// Root them at the brink; 9 m tall, reaching 7 m out. For any region: see `Layout::frames`.
pub fn cliff_tree(kind: u32, lod: u8) -> Tree {
    let mut t = Tree::default();
    let mut g = Rng::new(560 + kind);
    let near = lod == 0;
    let form = |r: Run, ridge: f32, knots: usize, s: u32, n: usize| { let b = Bole::new(r, ridge, knots, s); if near { b } else { b.thin(n) } };
    let col = [hex(0x74583f), hex(0x5f4d3c)][kind as usize % 2];
    let run = cliff_run(kind);
    let (pads, pal, flat, foot): (Vec<(V3, f32)>, [C3; 3], f32, f32) = if kind == 0 {
        (vec![([4.8, 8.7, 0.2], 2.1), ([1.5, 7.4, 0.5], 1.6), ([6.3, 7.0, 0.7], 1.6), ([3.0, 9.4, -1.0], 1.5), ([3.5, 7.7, 1.9], 1.3), ([5.2, 6.2, -1.6], 1.3), ([0.3, 6.2, -0.7], 1.1)], tones(hex(0x4f7440)), 0.34, 0.5)
    } else {
        (vec![([3.3, 7.9, 0.], 2.4), ([5.6, 6.6, 0.8], 2.0), ([1.0, 6.9, -0.9], 1.9), ([3.0, 6.9, 2.0], 1.8), ([4.2, 6.2, -2.0], 1.8), ([7.1, 5.6, -0.3], 1.3), ([-0.6, 5.6, 0.7], 1.2)], tones(hex(0x31593c)), 0.62, 0.45)
    };
    let b = form(run.clone(), 0.95, 4, 60 + kind, 3);
    b.wood(&mut t.wood, if near { 18 } else { 8 }, col, 1.6);
    b.moss(&mut t.wood, if near { 8 } else { 4 }, 0.95, 0.13);
    if near { b.lichen(&mut t.wood, 4, 0.8); }
    for (k, r) in roots([-0.2, 0.05, 0.], foot * 1.15, 6, 1.9, 0.8, 0.9, 40 + kind).into_iter().enumerate() {
        let r = form(r, 0.7, 0, 610 + k as u32, 4);
        r.wood(&mut t.wood, if near { 9 } else { 5 }, mul(col, 0.92), 1.4);
        if near && k % 2 == 1 { r.moss(&mut t.wood, 5, 0.9, 0.07); }
    }
    let n = run.len();
    for (k, (c, r)) in pads.into_iter().enumerate() {
        // each pad hangs on the closest stretch of the upper trunk
        let j = (n / 2..n - 2).min_by(|u, v| len(sub(run[*u].0, sub(c, [0., 1.0, 0.]))).total_cmp(&len(sub(run[*v].0, sub(c, [0., 1.0, 0.]))))).unwrap();
        let bough = reach(run[j].0, sub(c, [0., r * flat * 0.5, 0.]), run[j].1 * 0.62, 0.05, 0.20, 9, &mut g);
        form(bough.clone(), 0.6, 1, 640 + k as u32, 3).wood(&mut t.wood, if near { 8 } else { 4 }, col, 1.2);
        for q in 0..4 {
            let a = q as f32 * 1.57 + k as f32;
            let e = add(c, [a.cos() * r * 0.75, -r * flat * 0.3, a.sin() * r * 0.75]);
            let tw = reach(bough[6].0, e, 0.05, 0.012, 0.18, 5, &mut g);
            if near { Bole::new(tw, 0.0, 0, q as u32).wood(&mut t.wood, 5, mul(col, 0.9), 1.0); }
        }
        mass(&mut t.leaf, 0, c, [r, r * flat, r], [2.5, 5.0, 0.], (r * 36.0) as usize, 0.78, &pal, 0.55, &mut g);
        // sprigs that let go of the mass and break its edge
        mass(&mut t.leaf, 0, c, [r * 1.12, r * (flat + 0.14), r * 1.12], [2.5, 5.0, 0.], (r * 9.0) as usize, 0.42, &pal, 0.7, &mut g);
    }
    t
}

// ------------------------------------------------------------------ common trees

/// The five kinds that fill the woods: oak, spruce, cypress, wind-bent pine, bush. lod 1 thins the wood only.
pub fn common(kind: usize, lod: u8) -> Tree {
    let mut t = Tree::default();
    let mut g = Rng::new(kind as u32 * 13 + 5);
    let near = lod == 0;
    let form = |r: Run, ridge: f32, knots: usize, s: u32, n: usize| { let b = Bole::new(r, ridge, knots, s); if near { b } else { b.thin(n) } };
    let foot = |t: &mut Tree, r: f32, n: usize, far: f32, col: C3, s: u32| for (k, q) in roots([0., 0.15, 0.], r, n, far, 0.8, 0.7, s).into_iter().enumerate() {
        form(q, 0.6, 0, s + k as u32, 5).wood(&mut t.wood, if near { 7 } else { 4 }, mul(col, 0.92), 1.4);
    };
    match kind {
        0 => {
            let col = bark();
            let run = spline(&[([0., -0.9, 0.], 0.86), ([0.05, 0.4, 0.], 0.64), ([0.35, 2.2, 0.15], 0.48), ([0.05, 4.3, -0.1], 0.42), ([0.45, 6.6, 0.2], 0.27), ([-0.1, 9.2, 0.], 0.08)], 4);
            form(run.clone(), 0.9, 3, 5, 3).wood(&mut t.wood, if near { 13 } else { 7 }, col, 1.8);
            foot(&mut t, 0.62, 5, 1.5, col, 11);
            let pal = tones(hex(0x5c8d38));
            for (k, (c, r)) in [([0.3, 11.0, -0.2], 2.9), ([4.0, 8.9, 0.9], 2.7), ([-3.9, 6.3, 0.9], 1.8), ([1.2, 7.5, 3.5], 2.2), ([-0.9, 9.0, -3.2], 2.4), ([4.4, 6.0, -1.9], 1.8), ([-2.6, 9.9, 1.6], 2.0)].into_iter().enumerate() {
                let j = [18, 13, 12, 11, 14, 10, 15][k];
                let q = reach(run[j].0, sub(c, [0., r * 0.35, 0.]), run[j].1 * 0.62, 0.05, 0.15, 7, &mut g);
                form(q, 0.5, 0, 20 + k as u32, 3).wood(&mut t.wood, if near { 7 } else { 4 }, col, 1.4);
                mass(&mut t.leaf, 0, c, [r, r * 0.74, r], [0., 7.6, 0.], 42, 1.5, &pal, 0.75, &mut g);
            }
        }
        1 => {
            t.needles = true;
            let col = hex(0x5e4a3c);
            form(spline(&[([0., -0.9, 0.], 0.58), ([0., 0.3, 0.], 0.44), ([0.06, 5.0, 0.04], 0.33), ([-0.05, 11.0, 0.], 0.18), ([0., 17.6, 0.], 0.02)], 4), 0.7, 2, 6, 3).wood(&mut t.wood, if near { 10 } else { 5 }, col, 1.6);
            foot(&mut t, 0.44, 5, 1.0, col, 31);
            // dead lower boughs
            if near { for k in 0..9 { let a = k as f32 * 2.4; let y = 1.9 + 0.33 * k as f32; let l = g.range(0.6, 1.5); Bole::new(reach([0., y, 0.], [a.cos() * l, y - 0.12 - 0.2 * g.f(), a.sin() * l], 0.055, 0.008, 0.12, 4, &mut g), 0.0, 0, 1).wood(&mut t.wood, 4, mul(col, 0.8), 1.0); } }
            let pal = tones(hex(0x3f6f4d));
            for k in 0..9 {
                let u = k as f32 / 8.0;
                // skirts start above a tall hat: one can walk beneath
                let y = 4.3 + 12.3 * u;
                let r = (3.7 * (1.0 - u).powf(0.85) + 0.35) * (1.0 + 0.10 * (k as f32 * 2.7).sin());
                let cnt = (6.0 + 16.0 * (1.0 - u)) as usize;
                for i in 0..cnt.max(3) {
                    let a = (i as f32 + g.f() * 0.7) / cnt.max(3) as f32 * TAU + k as f32;
                    // some boughs reach out, others hide behind them in the dark
                    let q = if i % 3 == 1 { g.range(0.45, 0.62) } else { g.range(0.80, 1.0) };
                    let rr = r * q;
                    let p = [a.cos() * rr, y - rr * 0.36 + g.s() * 0.35 + if q < 0.7 { -0.35 } else { 0.0 }, a.sin() * rr];
                    let ln = norm([a.cos(), 0.55 + g.s() * 0.2, a.sin()]);
                    let f = norm([a.cos() * 0.6, 0.9, a.sin() * 0.6]);
                    let c = if q < 0.7 { pal[2] } else if u > 0.55 || i % 3 == 0 { pal[0] } else { pal[1] };
                    spray(&mut t.leaf, 1, p, f, ln, 1.5 + r * 0.55, g.f() * TAU, mul(c, g.range(0.93, 1.07) * (0.72 + 0.38 * u)), 0.2 + 0.5 * u);
                }
            }
        }
        2 => {
            let col = hex(0x66503c);
            form(spline(&[([0., -0.9, 0.], 0.42), ([0., 0.3, 0.], 0.33), ([0.05, 3.0, 0.], 0.26), ([0., 9.0, 0.], 0.08)], 4), 0.8, 1, 7, 3).wood(&mut t.wood, if near { 9 } else { 5 }, col, 1.2);
            foot(&mut t, 0.32, 5, 0.8, col, 51);
            let pal = tones(hex(0x3d6638));
            for k in 0..6 {
                let u = k as f32 / 5.0;
                let r = 1.55 * (1.0 - (u * 1.5 - 0.45).powi(2)).max(0.12).sqrt();
                mass(&mut t.leaf, 0, [0.18 * (k as f32 * 2.1).sin(), 3.7 + 9.3 * u, 0.18 * (k as f32 * 2.1).cos()], [r, 1.75, r], [0., 2.6 + 8.2 * u, 0.], 26, 1.2, &pal, 0.3 + 0.4 * u, &mut g);
            }
        }
        3 => {
            let col = hex(0x705640);
            let run = spline(&[([-0.2, -0.9, 0.], 0.70), ([0., 0.3, 0.], 0.52), ([0.9, 1.9, 0.2], 0.41), ([2.0, 3.5, -0.2], 0.36), ([1.9, 5.3, 0.1], 0.30), ([2.8, 7.2, 0.3], 0.21), ([3.2, 8.9, 0.6], 0.07)], 4);
            form(run.clone(), 0.9, 3, 8, 3).wood(&mut t.wood, if near { 12 } else { 7 }, col, 1.5);
            foot(&mut t, 0.5, 5, 1.5, col, 71);
            let pal = tones(hex(0x4f783a));
            for (k, (c, r)) in [([3.3, 9.9, 0.8], 2.9), ([0.4, 8.3, 2.4], 2.1), ([5.7, 8.4, -0.6], 2.3), ([1.3, 9.0, -2.5], 2.2), ([-1.5, 7.0, -0.4], 1.8)].into_iter().enumerate() {
                let q = reach(run[[21, 17, 19, 18, 16][k]].0, sub(c, [0., 0.35, 0.]), 0.17, 0.04, 0.19, 7, &mut g);
                form(q, 0.5, 0, 80 + k as u32, 3).wood(&mut t.wood, if near { 7 } else { 4 }, col, 1.2);
                mass(&mut t.leaf, 0, c, [r, r * 0.38, r], [1.6, 6.4, 0.], 42, 1.35, &pal, 0.7, &mut g);
            }
        }
        _ => {
            let pal = tones(hex(0x58843a));
            for (c, r) in [([0., 0.9, 0.], 1.4), ([1.25, 0.65, 0.4], 0.95), ([-1.0, 0.75, -0.5], 1.1)] {
                mass(&mut t.leaf, 0, c, [r, r * 0.82, r], [0., 0.0, 0.], 17, 1.2, &pal, 0.4, &mut g);
            }
        }
    }
    t
}

// ------------------------------------------------------------------ undergrowth: solid geometry, no cut-out pixels

/// Leaf blade folded along its rib, seen from both sides. `c`: middle of the leaf at t in 0..1, `half`: width there.
fn blade(m: &mut Mesh, n: usize, c: impl Fn(f32) -> V3, side: V3, half: impl Fn(f32) -> f32, col: impl Fn(f32) -> C3, fold: f32) {
    let b = m.pos.len() as u32;
    for j in 0..=n {
        let t = j as f32 / n as f32;
        let p = c(t);
        let d = norm(sub(c((t + 0.02).min(1.0)), c((t - 0.02).max(0.0))));
        let mut up = norm(cross(side, d));
        if up[1] < 0.0 { up = mul(up, -1.0); }
        let w = half(t);
        let cc = col(t);
        for (e, k) in [(-1.0f32, 0.90), (0.0, 1.10), (1.0, 1.0)] {
            m.v(add(p, add(mul(side, e * w), mul(up, e.abs() * w * fold))), norm(add(add(up, [0., 0.5, 0.]), mul(side, -e * fold))), [e, t], [0., t * 0.7], mul(cc, k));
        }
        if j > 0 { let q = b + (j as u32 - 1) * 3; for e in 0..2 { kit::face(m, q + e, q + e + 1, q + e + 3); kit::face(m, q + e + 1, q + e + 4, q + e + 3); } }
    }
}
/// Bare stalk: a strip two triangles per step.
fn stalk(m: &mut Mesh, n: usize, c: impl Fn(f32) -> V3, side: V3, w: f32, col: C3) {
    let b = m.pos.len() as u32;
    for j in 0..=n {
        let t = j as f32 / n as f32;
        for e in [-1.0f32, 1.0] { m.v(add(c(t), mul(side, e * w * (1.15 - 0.5 * t))), [side[2] * 0.6, 0.8, -side[0] * 0.6], [e, t], [0., t * 0.6], col); }
        if j > 0 { let q = b + (j as u32 - 1) * 2; kit::face(m, q, q + 1, q + 2); kit::face(m, q + 1, q + 3, q + 2); }
    }
}
/// Fern: arching fronds with paired leaflets, and two still curled.
pub fn fern() -> Mesh {
    let mut m = Mesh::default();
    let mut g = Rng::new(57);
    for k in 0..9 {
        let a = k as f32 * 2.39996 + g.s() * 0.2;
        let (d, s) = ([a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
        let (l, h) = (g.range(0.75, 1.25), g.range(0.45, 0.85));
        let lean = g.s() * 0.18;
        let at = |t: f32| add(mul(d, l * t), add(mul(s, lean * t * t), [0., h * (t * PI * 0.70).sin() * 1.1, 0.]));
        let young = k % 4 == 1;
        let (lo, hi) = if young { (hex(0x3f7a35), hex(0xa3c24a)) } else { (hex(0x2c6535), hex(0x7dae42)) };
        stalk(&mut m, 4, at, s, 0.011, hex(0x5b6a34));
        for j in 1..11 {
            let t = 0.10 + 0.083 * j as f32;
            let p = at(t);
            let q = norm(sub(at(t + 0.03), at(t - 0.03)));
            let w = 0.30 * (t * PI).sin().max(0.0).powf(0.65) * (1.05 - 0.45 * t);
            for e in [-1.0f32, 1.0] {
                // leaflets point forward and droop at the tip
                let o = norm(add(add(mul(s, e), mul(q, 0.42)), [0., -0.10, 0.]));
                let c = lerp(lo, hi, (t * 0.8 + 0.25 * g.f()).min(1.0));
                let nn = norm(add([0., 1.0, 0.], add(mul(d, 0.35), mul(s, e * 0.25))));
                let hw = 0.036 + 0.11 * w;
                let pts = [p, add(add(p, mul(o, w * 0.42)), mul(q, hw)), add(add(p, mul(o, w)), [0., -0.14 * w, 0.]), sub(add(p, mul(o, w * 0.38)), mul(q, hw))];
                let b = m.pos.len() as u32;
                for (i, v) in pts.iter().enumerate() { m.v(*v, nn, [0., t], [0., t * 0.6], mul(c, [0.80, 1.0, 1.12, 0.92][i])); }
                kit::face(&mut m, b, b + 1, b + 2); kit::face(&mut m, b, b + 2, b + 3);
            }
        }
    }
    m
}
/// Broad leaves on arching stalks; `bloom` crowns them with flowers of five petals.
pub fn herb(seed: u32, col: u32, bloom: Option<u32>, r: f32, n: usize, tall: f32) -> Mesh {
    let mut m = Mesh::default();
    let mut g = Rng::new(900 + seed);
    for k in 0..n {
        let a = k as f32 * 2.39996 + g.s() * 0.3;
        let (d, s) = ([a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
        let (l, h) = (r * g.range(0.6, 1.1), tall * g.range(0.55, 1.1));
        let c0 = lerp(mul(hex(col), 0.75), mul(hex(col), 1.15), g.f());
        // stalk for the first third, then the leaf
        blade(&mut m, 5, |t| add(mul(d, l * t), [0., h * (t * 2.2).sin(), 0.]), s, |t| if t < 0.3 { 0.008 } else { r * 0.24 * (((t - 0.3) / 0.7) * PI).sin().max(0.0).powf(0.65) * (1.25 - 0.55 * t) }, |t| mul(c0, 0.50 + 0.68 * t), 0.30);
        if let Some(f) = bloom { if k % 2 == 0 {
            let top = add(mul(d, l * 0.35), [0., tall * g.range(1.1, 1.7), 0.]);
            stalk(&mut m, 3, |t| add(mul(top, t), mul(d, 0.05 * (t * PI).sin())), s, 0.006, mul(hex(col), 0.8));
            for q in 0..3 {
                let o = add(mul(top, 1.0 - 0.13 * q as f32), mul(s, 0.04 * (q as f32 - 1.0)));
                let sz = 0.052 * g.range(0.8, 1.15);
                for e in 0..5 {
                    let b = e as f32 / 5.0 * TAU + q as f32;
                    let (x, y) = ([b.cos(), 0.42, b.sin()], [-b.sin(), 0., b.cos()]);
let nn = norm(add([0., 0.9, 0.], mul(x, 0.4)));
                    let i = m.v(o, nn, [0.; 2], [0., 0.7], hex(0xe8c860));
                    m.v(add(o, add(mul(x, sz * 0.7), mul(y, sz * 0.38))), nn, [0.; 2], [0., 0.7], hex(f));
                    m.v(add(o, mul(x, sz)), nn, [0.; 2], [0., 0.7], mul(hex(f), 1.1));
                    m.v(add(o, add(mul(x, sz * 0.7), mul(y, -sz * 0.38))), nn, [0.; 2], [0., 0.7], mul(hex(f), 0.9));
                    kit::face(&mut m, i, i + 1, i + 2); kit::face(&mut m, i, i + 2, i + 3);
                }
            }
        } }
    }
    m
}
/// Small fungi in a troop: 0 ochre bells, 1 brown caps, 2 pale ones with a faint cyan glow.
pub fn mushrooms(seed: u32) -> Mesh {
    let mut m = Mesh::default();
    let mut g = Rng::new(40 + seed);
    let kind = seed as usize % 3;
    let cap = [hex(0xc79a5a), hex(0x8a5f42), hex(0x9fc9bd)][kind];
    for k in 0..if kind == 2 { 9 } else { 7 } {
        let (a, r) = (g.f() * TAU, 0.30 * g.f().sqrt());
        let s = g.range(0.45, 1.15) * if k == 0 { 1.35 } else { 1.0 };
        let st = hex(0xd8ccb0);
        let bell = [1.0, 0.45, 1.5][kind];
        let w = [0.062, 0.088, 0.045][kind];
        let mut q = Mesh::default();
        let c = mul(cap, g.range(0.85, 1.1));
        q.lathe(&[(0.020, -0.05, mul(st, 0.6), 0.), (0.011, 0.17, st, 0.), (w * 0.9, 0.160, mul(st, 0.42), 0.), (w, 0.158, mul(c, 0.75), 0.), (w * 0.86, 0.165 + 0.032 * bell, c, 0.), (w * 0.48, 0.165 + 0.062 * bell, mul(c, 1.10), 0.), (0.0, 0.165 + 0.072 * bell, mul(c, 1.18), 0.)], 7, 0.10, seed + k);
        if kind == 2 { for u in &mut q.uv2 { u[0] = 0.30; } }
        m.add(&q, Xf::along([a.cos() * r, 0., a.sin() * r], [a.cos() * 0.28, 1.0, a.sin() * 0.28], [s; 3]));
    }
    m
}
/// Shelf fungus on wood, facing `d`.
fn shelf(m: &mut Mesh, p: V3, d: V3, s: f32) {
    let side = norm(cross([0., 1., 0.], d));
    let b = m.pos.len() as u32;
    for (y, k, c, n) in [(0.0f32, 1.0f32, hex(0xb98d5c), 1.0f32), (-0.22, 0.72, hex(0xe0cfa6), -1.0)] {
        m.v(add(p, [0., y * s, 0.]), [0., n, 0.], [0.; 2], [0.; 2], mul(c, 0.7));
        for q in 0..=6 { let a = (q as f32 / 6.0 - 0.5) * PI; m.v(add(p, add(mul(d, a.cos() * s * k), add(mul(side, a.sin() * s * k), [0., y * s * 0.3, 0.]))), norm(add([0., n, 0.], mul(d, 0.6))), [0.; 2], [0.; 2], mul(c, 1.05)); }
    }
    for q in 0..6 { kit::face(m, b, b + 1 + q, b + 2 + q); kit::face(m, b + 8, b + 9 + q, b + 10 + q); }
}
/// Fallen trunk along X, hollow at one end, with broken boughs, moss and shelf fungi.
pub fn log() -> Mesh {
    let mut m = Mesh::default();
    let run = spline(&[([-2.7, 0.24, 0.1], 0.34), ([-1.2, 0.28, 0.0], 0.33), ([0.4, 0.28, 0.10], 0.30), ([1.8, 0.24, -0.05], 0.26), ([2.8, 0.18, 0.0], 0.20)], 4);
    let b = Bole::new(run.clone(), 1.0, 3, 905);
    b.wood(&mut m, 14, hex(0x5d4a38), 1.3);
    b.moss(&mut m, 8, 1.15, 0.09);
    for (k, f) in [(0usize, -1.0f32), (run.len() - 1, 1.0)] {
        // splintered end: a dark heart behind a pale rim
        let (p, r) = run[k];
        let i = m.v(add(p, [f * -0.35, 0., 0.]), [f, 0., 0.], [0.; 2], [0.; 2], hex(0x1d1714));
        for s in 0..=12 { let a = s as f32 / 12.0 * TAU; let q = r * 0.97; m.v(add(p, [f * 0.10 * hashf(s % 12, k as i32, 5), a.sin() * q, a.cos() * q]), [f, 0., 0.], [0.; 2], [0.; 2], hex(0xa58a62)); }
        for s in 0..12 { kit::face(&mut m, i, i + 1 + s, i + 2 + s); }
    }
    let mut g = Rng::new(7);
    for (x, dx, dz, h) in [(-0.8f32, 0.3f32, 0.6f32, 0.7f32), (0.9, 0.5, -0.5, 0.6), (1.9, 0.3, 0.4, 0.5)] { Bole::new(reach([x, 0.3, 0.0], [x + dx, 0.3 + h, dz], 0.10, 0.012, 0.16, 5, &mut g), 0.4, 0, 3).wood(&mut m, 7, hex(0x5d4a38), 0.9); }
    for (x, y, s) in [(-1.6f32, 0.36f32, 0.13f32), (-1.45, 0.22, 0.10), (-1.2, 0.33, 0.09), (0.7, 0.30, 0.12), (0.92, 0.38, 0.08)] { shelf(&mut m, [x, y, 0.24], [0.1, 0., 1.0], s); }
    m
}
/// Broken stump with a torn rim and roots that still hold.
pub fn stump() -> Mesh {
    let mut m = Mesh::default();
    let col = hex(0x62503c);
    let run = spline(&[([0., -0.3, 0.], 0.66), ([0., 0.12, 0.], 0.48), ([0.03, 0.45, 0.], 0.40), ([0.05, 0.85, 0.02], 0.38)], 4);
    let b = Bole::new(run, 1.0, 1, 915);
    let at = m.pos.len();
    b.wood(&mut m, 16, col, 1.2);
    let top = m.pos.len() - 17;
    let lift = |s: usize| 0.26 * (grad((s % 16) as f32 / 16.0 * 5.0, 3.0, 12, 5) + 0.25).max(-0.25);
    for s in 0..17 { m.pos[top + s][1] += lift(s); }
    let _ = at;
    let i = m.v([0.05, 0.42, 0.02], [0., 1., 0.], [0.; 2], [0.; 2], hex(0x2a2018));
    for s in 0..17 { let p = m.pos[top + s]; let q = lerp(p, [0.05, p[1], 0.02], 0.10); m.v(q, norm([-(p[0] - 0.05), 0.5, -(p[2] - 0.02)]), [0.; 2], [0.; 2], hex(0xa98c60)); }
    for s in 0..16 { kit::face(&mut m, i, i + 1 + s, i + 2 + s); }
    // year rings, worn into the slope of the hollow
    for (k, t) in [0.22f32, 0.40, 0.58, 0.76].into_iter().enumerate() {
        let b = m.pos.len() as u32;
        for s in 0..17 { for e in [0.0f32, 0.055] {
            let (o, r) = (m.pos[i as usize], m.pos[i as usize + 1 + s]);
            m.v(add(lerp(o, r, t + e), [0., 0.006, 0.]), [0., 1., 0.], [0.; 2], [0.; 2], hex(if k % 2 == 0 { 0x5a4630 } else { 0x6e5638 }));
        } }
        for s in 0..16u32 { let q = b + s * 2; kit::face(&mut m, q, q + 1, q + 2); kit::face(&mut m, q + 1, q + 3, q + 2); }
    }
    for k in 0..5 {
        let a = k as f32 * 1.35 + 0.4;
        let (o, sd) = ([0.05 + a.cos() * 0.31, 0.72, 0.02 + a.sin() * 0.31], [-a.sin() * 0.045, 0., a.cos() * 0.045]);
        let n = [-a.cos(), 0.4, -a.sin()];
        let b = m.v(sub(o, sd), n, [0.; 2], [0.; 2], hex(0x8a6e48));
        m.v(add(o, sd), n, [0.; 2], [0.; 2], hex(0x755c3c));
        m.v(add(o, [a.cos() * 0.03, 0.26 + 0.14 * hashf(k, 1, 917), a.sin() * 0.03]), n, [0.; 2], [0.; 2], hex(0xb49a6c));
        kit::face(&mut m, b, b + 1, b + 2);
    }
    for (k, r) in roots([0., 0.05, 0.], 0.46, 6, 0.95, 0.42, 0.35, 3).into_iter().enumerate() { let r = Bole::new(r, 0.6, 0, 920 + k as u32); r.wood(&mut m, 7, mul(col, 0.92), 1.0); if k % 2 == 0 { r.moss(&mut m, 4, 0.9, 0.05); } }
    shelf(&mut m, [0.30, 0.42, 0.22], [0.8, 0., 0.6], 0.11);
    m
}
/// Stone asleep under moss, about 1 m across.
pub fn mound(seed: u32) -> Mesh {
    let mut m = Mesh::default();
    let (nu, nv) = (22usize, 8usize);
    let mut pos = vec![]; let mut col = vec![]; let mut uv = vec![];
    let out = |a: f32, v: f32, lift: f32| {
        let e = 0.5 * PI * v;
        let r = 1.0 + 0.34 * grad(a.cos() * 1.3 + 4.0, a.sin() * 1.3 + 7.0, seed, 0) + 0.16 * grad(a.cos() * 3.0 + 2.0, a.sin() * 3.0 + v * 2.0, seed + 1, 0);
        [a.cos() * e.cos() * r * (1.0 + lift), 0.58 * e.sin() * r * (1.0 + lift) - 0.10, a.sin() * e.cos() * r * 0.82 * (1.0 + lift)]
    };
    m.mat = ROCK;
    for j in 0..=nv { for i in 0..=nu { let a = (i % nu) as f32 / nu as f32 * TAU; let v = -0.25 + 1.24 * j as f32 / nv as f32; pos.push(out(a, v, 0.0)); col.push(mul(hex(0x8d8a7c), 0.62 + 0.45 * v.max(0.0))); uv.push([a, v]); } }
    grid(&mut m, nu, nv, true, &pos, &col, &uv, |_| [0., -0.2, 0.], |_| 0.0);
    m.mat = STRAW;
    pos.clear(); col.clear(); uv.clear();
    for j in 0..=nv { for i in 0..=nu {
        let a = (i % nu) as f32 / nu as f32 * TAU;
        let rim = 0.30 + 0.30 * grad(a.cos() * 2.0 + 1.0, a.sin() * 2.0 + 5.0, seed + 4, 0);
        let v = mix(rim, 1.0, j as f32 / nv as f32);
        let e = (0.5 * PI * v).cos();
        let (d1, _, id) = worley(a.cos() * e * 2.4 + 30.0, a.sin() * e * 2.4 + 30.0, seed + 5, 0);
        let puff = (1.0 - d1 * d1 * 1.3).max(0.0);
        pos.push(out(a, v, if j == 0 { -0.03 } else { 0.03 + 0.045 * puff }));
        let q = 0.05 + 0.72 * smooth(0.15, 1.0, v) + 0.16 * puff + 0.10 * (id - 0.5);
        col.push(if q < 0.5 { lerp(moss_dark(), moss_mid(), smooth(0.05, 0.5, q)) } else { lerp(moss_mid(), moss_lime(), smooth(0.5, 0.95, q)) });
        uv.push([a.cos() * e * 0.7, a.sin() * e * 0.7]);
    } }
    grid(&mut m, nu, nv, true, &pos, &col, &uv, |_| [0., -0.2, 0.], |_| 0.0);
    // round light: the lumps are painted, not faceted
    for k in m.pos.len() - pos.len()..m.pos.len() { let p = m.pos[k]; m.nrm[k] = norm(add(m.nrm[k], mul(norm([p[0], p[1] * 2.2 + 0.3, p[2]]), 2.2))); }
    // the hem hangs in tufts and gives way to grass
    for i in 0..30 {
        let a = i as f32 / 30.0 * TAU + 0.1 * hashf(i, 1, seed + 6);
        let rim = 0.30 + 0.30 * grad(a.cos() * 2.0 + 1.0, a.sin() * 2.0 + 5.0, seed + 4, 0);
        let (p, q) = (out(a, rim + 0.10, 0.045), out(a, rim - 0.12 - 0.20 * hashf(i, 2, seed + 6), 0.07));
        let sd = [-a.sin(), 0., a.cos()];
        let w = 0.075 + 0.05 * hashf(i, 3, seed + 6);
        let n = norm([a.cos(), 0.9, a.sin()]);
        let c = lerp(moss_dark(), moss_mid(), 0.25 + 0.5 * hashf(i, 4, seed + 6));
        let b = m.v(add(p, mul(sd, -w)), n, [0.; 2], [0.; 2], c);
        m.v(add(p, mul(sd, w)), n, [0.2, 0.], [0.; 2], c);
        m.v(q, n, [0.1, 0.3], [0.; 2], mul(c, 0.75));
        kit::face(&mut m, b, b + 1, b + 2);
    }
    m
}
/// Worn paving slab of the old way, about 1 m, its rim eaten by moss. Lies in the ground, 5 cm proud.
pub fn slab(seed: u32) -> Mesh {
    let mut m = Mesh::default();
    let nu = 14usize;
    let edge = |i: usize| { let a = (i % nu) as f32 / nu as f32 * TAU; (a, (0.62 + 0.16 * grad(a.cos() * 1.6 + 3.0, a.sin() * 1.6, seed, 0) + 0.10 * grad(a.cos() * 4.0, a.sin() * 4.0 + 8.0, seed, 0)) * (1.0 + 0.10 * (4.0 * a).cos().abs())) };
    let (mut pos, mut col, mut uv) = (vec![], vec![], vec![]);
    // foot, shoulder, worn top, middle
    for (k, y, c) in [(1.05f32, -0.16f32, hex(0x3f5a34)), (1.02, 0.005, hex(0x55703a)), (0.94, 0.045, hex(0x9a9680)), (0.55, 0.052, hex(0xb9b096)), (0.0, 0.045, hex(0xc6bb9e))] { for i in 0..=nu {
        let (a, e) = edge(i);
        pos.push([a.cos() * e * k * 1.15, y + 0.012 * (a * 2.0 + seed as f32).sin() * k, a.sin() * e * k * 0.85]);
        col.push(mul(c, 0.92 + 0.16 * hashf((i % nu) as i32, (k * 10.0) as i32, seed)));
        uv.push([a, k]);
    } }
    m.mat = ROCK;
    grid(&mut m, nu, 4, true, &pos, &col, &uv, |_| [0., -0.6, 0.], |_| 0.0);
    m
}
/// Leaning waymark of the old people: a hewn stone with the worn eight-pointed star, half swallowed by moss and a root.
pub fn waymark() -> Mesh {
    let mut m = Mesh::default();
    let st = hex(0x8c9180);
    m.mat = ROCK;
    kit::block(&mut m, Xf::at([0., -0.4, 0.]), [1.30, 0.75, 0.80], 0.09, 0.05, mul(st, 0.72), 0, 3);
    // shaft, tapering, with a pointed head
    let (nu, nv) = (16usize, 7usize);
    let half = |v: f32| if v < 0.72 { 1.0 - 0.14 * v / 0.72 } else { 0.86 * (1.0 - ((v - 0.72) / 0.28).powf(1.7)).max(0.0).powf(0.8) };
    let (mut pos, mut col, mut uv) = (vec![], vec![], vec![]);
    for j in 0..=nv { for i in 0..=nu {
        let v = j as f32 / nv as f32;
        let a = (i % nu) as f32 / nu as f32 * TAU;
        let q = |x: f32| x.signum() * x.abs().powf(0.35);
        let chip = 1.0 + 0.05 * grad(a.cos() * 2.0 + v * 4.0, a.sin() * 2.0 + v * 6.0, 77, 0);
        pos.push([q(a.cos()) * 0.42 * half(v) * chip, 0.30 + 2.15 * v, q(a.sin()) * 0.17 * (0.45 + 0.55 * half(v)) * chip]);
        col.push(mul(st, 0.66 + 0.42 * v));
        uv.push([a, v]);
    } }
    grid(&mut m, nu, nv, true, &pos, &col, &uv, |i| [0., 0.30 + 2.15 * (i / (nu + 1)) as f32 / nv as f32 - 0.02, 0.], |_| 0.0);
    // eight-pointed star cut deep into the face: four long points, four short, one chipped
    m.mat = PLAIN;
    for (grow, z, cut) in [(1.14f32, 0.183f32, true), (1.0, 0.188, false)] {
        let c = [0.0, 1.50, z];
        for k in 0..8 {
            let a = k as f32 / 8.0 * TAU;
            let l = if k == 2 { 0.20 } else if k % 2 == 0 { 0.36 } else { 0.20 } * grow;
            let p = |a: f32, r: f32| add(c, [a.sin() * r, a.cos() * r, 0.0]);
            // each arm has a lit and a dark slope, the light coming from the upper left
            for e in [-1.0f32, 1.0] {
                let lit = (a + e * PI * 0.5 - 0.7).cos();
                let col = if cut { mul(st, 0.20) } else { mul(st, if lit > 0.0 { 0.40 } else { 0.92 }) };
                let n = [0.0, 0.2, 1.0];
                let i = m.v(c, n, [0.; 2], [0.; 2], mul(col, 0.8));
                m.v(p(a, l), n, [0.; 2], [0.; 2], col);
                m.v(p(a + e * PI / 8.0, 0.085 * grow), n, [0.; 2], [0.; 2], col);
                kit::face(&mut m, i, i + 1, i + 2);
            }
        }
    }
    let run = spline(&[([1.3, -0.3, 0.5], 0.05), ([0.75, 0.12, 0.42], 0.10), ([0.2, 0.42, 0.44], 0.12), ([-0.45, 0.30, 0.40], 0.11), ([-1.1, -0.05, 0.1], 0.08), ([-1.7, -0.35, -0.1], 0.03)], 4);
    let b = Bole::new(run, 0.7, 1, 31);
    b.wood(&mut m, 9, bark_old(), 1.0);
    b.moss(&mut m, 5, 1.0, 0.04);
    let top = Bole::new(vec![([-0.40, 1.95, 0.0], 0.10), ([-0.25, 2.24, 0.0], 0.13), ([-0.02, 2.40, 0.0], 0.13), ([0.22, 2.26, 0.0], 0.12), ([0.38, 1.98, 0.0], 0.08)], 0.0, 0, 33);
    top.moss(&mut m, 6, 1.5, 0.05);
    m
}
/// Two firs on the left of picture 01_prado: foot, size.
pub const MEADOW_FIRS: [(f32, f32, f32); 2] = [(-951.4, 1530.4, 0.90), (-956.7, 1529.6, 1.20)];
/// What is left of the old way through the forest: slabs, mossy stones on its verges, waymarks.
pub fn old_way(w: &crate::world::World) -> [Vec<Xf>; 4] {
    use crate::world::*;
    let path = crate::tour::plan();
    let mut out: [Vec<Xf>; 4] = Default::default();
    let normal = |x: f32, z: f32| norm([w.height(x - 0.5, z) - w.height(x + 0.5, z), 1.0, w.height(x, z - 0.5) - w.height(x, z + 0.5)]);
    let tilt = |x: f32, z: f32, y: f32, yaw: f32, s: V3| {
        let n = normal(x, z);
        let f = [yaw.sin(), 0., yaw.cos()];
        let r = norm(cross(n, f));
        Xf { x: mul(r, s[0]), y: mul(n, s[1]), z: mul(cross(r, n), s[2]), o: [x, w.height(x, z) + y, z] }
    };
    let mut marks = 0;
    for (k, (p, _, _)) in path.iter().enumerate() {
        let far = dist(OLD_FOREST, p[0], p[1]);
        if far > 400.0 || w.slope(p[0], p[1]) > 0.7 || w.height(p[0], p[1]) < 3.0 { continue; }
        let q = path[(k + 1) % path.len()].0;
        let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
        let l = dx.hypot(dz).max(0.1);
        let (f, s) = ([dx / l, dz / l], [-dz / l, dx / l]);
        for i in 0..11i32 {
            let h = |e: u32| hashf(k as i32 * 16 + i, 5, 810 + e);
            // the way comes and goes: long gaps where the forest took it
            if h(0) > 0.50 + 1.1 * (fbm(p[0] / 26.0, p[1] / 26.0, 2, 811) + 0.18) { continue; }
            let (a, o) = ((i / 3) as f32 * 1.25 + h(1) * 0.5, ((i % 3) as f32 - 1.0) * 1.15 + (h(2) - 0.5) * 0.5);
            let (x, z) = (p[0] + f[0] * a + s[0] * o, p[1] + f[1] * a + s[1] * o);
            let k = 0.62 + 0.42 * h(3);
            out[(h(4) * 2.0) as usize].push(tilt(x, z, -0.01 - 0.03 * h(5), dx.atan2(dz) + PI * 0.5 + (h(6) - 0.5) * 0.5, [k * 1.1, 1.0, k]));
        }
        for i in 0..2i32 {
            let h = |e: u32| hashf(k as i32 * 16 + i, 9, 830 + e);
            if h(0) > 0.75 { continue; }
            let o = (3.0 + 2.6 * h(1)) * if i == 0 { 1.0 } else { -1.0 };
            let (x, z) = (p[0] + s[0] * o + f[0] * 3.0 * h(2), p[1] + s[1] * o + f[1] * 3.0 * h(2));
            let k = 0.55 + 1.15 * h(3) * h(3);
            out[2].push(tilt(x, z, -0.05 * k, h(4) * TAU, [k * 1.25, k * (0.7 + 0.4 * h(5)), k]));
        }
        if k % 23 == 4 && marks < 5 {
            marks += 1;
            let (x, z) = (p[0] + s[0] * 5.2, p[1] + s[1] * 5.2);
            let mut x = Xf::yaw([x, w.height(x, z), z], (-s[0]).atan2(-s[1]) + 0.35, [1.; 3]);
            // it has leant for centuries
            x.y = norm([0.06, 1.0, 0.09]);
            out[3].push(x);
        }
    }
    out
}
/// Knee-high sapling: a thin crooked stem and a dozen leaves.
pub fn sapling() -> Mesh {
    let mut m = Mesh::default();
    let mut g = Rng::new(77);
    let run = reach([0., -0.1, 0.], [0.18, 1.25, 0.1], 0.022, 0.006, 0.10, 6, &mut g);
    Bole::new(run.clone(), 0.0, 0, 1).wood(&mut m, 5, hex(0x5d4a38), 0.8);
    for k in m.uv2.iter_mut().zip(m.pos.iter()) { k.0[1] = k.1[1].max(0.0) * 0.5; }
    for k in 0..16 {
        let (p, a) = (run[2 + k % 5].0, k as f32 * 2.39996);
        let (d, s) = ([a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
        let l = g.range(0.22, 0.38);
        let i = m.uv2.len();
        let c = lerp(hex(0x3f7a35), hex(0x9cc04a), g.f());
        blade(&mut m, 4, |t| add(p, add(mul(d, l * t), [0., 0.10 * (t * 2.4).sin() - 0.10 * t * t, 0.])), s, |t| 0.065 * (t * PI).sin().max(0.0).powf(0.7), |t| mul(c, 0.7 + 0.4 * t), 0.25);
        for u in &mut m.uv2[i..] { u[1] = u[1] * 0.4 + p[1] * 0.5; }
    }
    m
}

/// Models shown by the studio under the name `floresta/NAME:LOD`. Second mesh: foliage for the leaf shader, may be empty.
pub fn model(name: &str, lod: u8) -> Option<(Mesh, Mesh)> {
    let one = |m: Mesh| Some((m, Mesh::default()));
    let two = |t: Tree| Some((t.wood, t.leaf));
    match name {
        "ancia" => two(ancient()),
        "pinheiro" => two(cliff_tree(0, lod)), "carvalho" => two(cliff_tree(1, lod)),
        "t0" => two(common(0, lod)), "t1" => two(common(1, lod)), "t2" => two(common(2, lod)), "t3" => two(common(3, lod)), "t4" => two(common(4, lod)),
        "samambaia" => one(fern()), "erva" => one(herb(1, 0x4f8a3c, None, 0.55, 11, 0.34)), "flor" => one(herb(3, 0x6f9a48, Some(0xf4ead0), 0.34, 9, 0.30)),
        "cogumelo0" => one(mushrooms(0)), "cogumelo1" => one(mushrooms(1)), "cogumelo2" => one(mushrooms(2)),
        "tronco" => one(log()), "toco" => one(stump()), "monte" => one(mound(1)), "muda" => one(sapling()), "laje" => one(slab(1)), "marco" => one(waymark()),
        "arco1" => two(arch(1, lod)), "arco2" => two(arch(2, lod)), "arco3" => two(arch(3, lod)),
        _ => None,
    }
}
