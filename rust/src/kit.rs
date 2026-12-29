//! Carpenter's and mason's kit: beams with worn edges, uneven stones, sagging roofs, windows, foliage.
//! Everything takes a level of detail: 0 seen from the doorstep, 1 across the square, 2 across the valley.
//! Shapes are the same at every level, only the small parts drop out, so versions can cross-fade.
use crate::mesh::*;
use crate::noise::*;
use std::f32::consts::{PI, TAU};

pub const G0: [f32; 2] = [0.0, 0.0];
pub const LIT: [f32; 2] = [1.0, 0.0];
/// metres covered by one layer of roof tiles, timber and masonry
pub const TILE_M: f32 = 2.6;
pub const BEAM_M: f32 = 2.4;
pub const STONE_M: f32 = 2.8;

pub fn plaster() -> C3 { hex(0xdccba8) }
pub fn stone() -> C3 { hex(0xbfb299) }
pub fn clay() -> C3 { hex(0xa45f44) }
pub fn slate() -> C3 { hex(0x4e646e) }
pub fn straw() -> C3 { hex(0x8f7b52) }
pub fn timber() -> C3 { hex(0x5d4d41) }
pub fn wood() -> C3 { hex(0x6d5140) }
pub fn iron() -> C3 { hex(0x38393f) }
pub fn leaf() -> C3 { hex(0x5d8436) }

/// Triangle wound to agree with its own normals.
pub fn face(m: &mut Mesh, a: u32, b: u32, c: u32) {
    let [p, q, r] = [a, b, c].map(|k| m.pos[k as usize]);
    let n = cross(sub(q, p), sub(r, p));
    let s = add(add(m.nrm[a as usize], m.nrm[b as usize]), m.nrm[c as usize]);
    if dot(n, s) >= 0.0 { m.tri(a, b, c) } else { m.tri(a, c, b) }
}
pub struct Vert { pub p: V3, pub n: V3, pub uv: [f32; 2], pub c: C3 }
/// Curved sheet of nu by nv cells.
pub fn sheet(m: &mut Mesh, nu: usize, nv: usize, f: impl Fn(f32, f32) -> Vert) {
    let b = m.pos.len() as u32;
    for j in 0..=nv { for i in 0..=nu { let v = f(i as f32 / nu as f32, j as f32 / nv as f32); m.v(v.p, v.n, v.uv, G0, v.c); } }
    let w = nu as u32 + 1;
    for j in 0..nv as u32 { for i in 0..nu as u32 { let a = b + j * w + i; face(m, a, a + 1, a + w); face(m, a + 1, a + w + 1, a + w); } }
}
/// Same, with normals taken from the surface itself; `out` tells which side is out.
pub fn skin(m: &mut Mesh, nu: usize, nv: usize, uv: impl Fn(f32, f32) -> [f32; 2], out: V3, col: impl Fn(f32, f32) -> C3, f: impl Fn(f32, f32) -> V3) {
    let e = 0.02;
    sheet(m, nu, nv, |u, v| {
        let d = |a: V3, b: V3| sub(b, a);
        let du = d(f((u - e).max(0.0), v), f((u + e).min(1.0), v));
        let dv = d(f(u, (v - e).max(0.0)), f(u, (v + e).min(1.0)));
        let mut n = norm(cross(du, dv));
        if dot(n, out) < 0.0 { n = mul(n, -1.0); }
        Vert { p: f(u, v), n, uv: uv(u, v), c: col(u, v) }
    });
}
/// Flat panel with a painter's gradient: dark and cool at the foot and under whatever hangs over it.
pub fn panel(m: &mut Mesh, a: V3, u: V3, w: f32, h: f32, col: C3, foot: f32, head: f32, lod: u8) {
    let n = cross(u, [0., 1., 0.]);
    let shade = |y: f32| { let f = foot * (1.0 - smooth(0.0, 0.9, y)) + head * smooth(h - 0.8, h, y); [1.0 - f, 1.0 - f * 0.88, 1.0 - f * 0.62] };
    let ys: Vec<f32> = if lod > 1 || h < 1.2 { vec![0.0, h] } else { vec![0.0, 0.55, h - 0.5, h] };
    let b = m.pos.len() as u32;
    for y in &ys { for x in [0.0, w] { let s = shade(*y); let p = add(add(a, mul(u, x)), [0., *y, 0.]); m.v(p, n, [x / STONE_M, -p[1] / STONE_M], G0, [col[0] * s[0], col[1] * s[1], col[2] * s[2]]); } }
    for k in 0..ys.len() as u32 - 1 { let i = b + k * 2; face(m, i, i + 1, i + 2); face(m, i + 1, i + 3, i + 2); }
}
/// Triangle of a gable, following the roof line `half(y)` up from the eave.
pub fn gable(m: &mut Mesh, z: f32, y0: f32, y1: f32, half: impl Fn(f32) -> f32, col: C3, lod: u8) {
    let n = [0., 0., z.signum()];
    let rows = [6, 3, 1][lod as usize];
    let b = m.pos.len() as u32;
    for k in 0..=rows { let y = mix(y0, y1, k as f32 / rows as f32); let x = half(y).max(0.0); let s = 1.0 - 0.22 * smooth(0.3, 1.0, k as f32 / rows as f32); for q in [-x, x] { m.v([q, y, z], n, [q / STONE_M, -y / STONE_M], G0, [col[0] * s, col[1] * mix(1.0, s, 0.9), col[2] * mix(1.0, s, 0.65)]); } }
    for k in 0..rows as u32 { let i = b + k * 2; face(m, i, i + 1, i + 2); face(m, i + 1, i + 3, i + 2); }
}

/// Place where the coat of plaster fell off and the brick shows: a broken lip round an uneven hole.
/// `c` its middle on the wall. For feet of walls, corners and under sills; leave gables clean.
pub fn bare(m: &mut Mesh, c: V3, u: V3, w: f32, h: f32, lod: u8, seed: u32) {
    if lod > 1 { return; }
    let n = cross(u, [0., 1., 0.]);
    let was = m.mat;
    let k = [13usize, 7][lod as usize];
    let off = [0.010, 0.025][lod as usize];
    let rim: Vec<[f32; 2]> = (0..k).map(|i| { let a = (i as f32 + 0.5 * hashf(i as i32, seed as i32, 31)) / k as f32 * TAU; let r = 0.62 + 0.38 * hashf(i as i32, seed as i32, 32); [a.cos() * r * w * 0.5, a.sin() * r * h * 0.5] }).collect();
    let at = |q: [f32; 2], g: f32, d: f32| add(c, add(mul(u, q[0] * g), add([0., q[1] * g, 0.], mul(n, d))));
    m.mat = BRICK;
    let i = m.pos.len() as u32;
    let red = hex(0x94705c);
    m.v(at([0.; 2], 0., off), n, [0.; 2], G0, red);
    for q in &rim { m.v(at(*q, 1.0, off), n, [0.; 2], G0, mul(red, if q[1] > 0.0 { 0.55 } else { 0.85 })); }
    for q in 0..k as u32 { face(m, i, i + 1 + q, i + 1 + (q + 1) % k as u32); }
    if lod == 0 {
        m.mat = PLASTER;
        let i = m.pos.len() as u32;
        for q in &rim { let up = if q[1] > 0.0 { 0.80 } else { 1.12 }; m.v(at(*q, 0.98, off), n, [0.; 2], G0, mul(plaster(), up * 0.8)); m.v(at(*q, 1.04, 0.024), n, [0.; 2], G0, mul(plaster(), up)); m.v(at(*q, 1.18, 0.002), n, [0.; 2], G0, mul(plaster(), 0.94)); }
        for q in 0..k as u32 { let (a, b) = (i + q * 3, i + (q + 1) % k as u32 * 3); for e in 0..2 { face(m, a + e, a + e + 1, b + e); face(m, a + e + 1, b + e + 1, b + e); } }
    }
    m.mat = was;
}
/// Beam lying on a wall: `out` points away from it. Edges are rounded, the run bows a little.
pub fn beam(m: &mut Mesh, a: V3, b: V3, out: V3, w: f32, t: f32, col: C3, lod: u8, seed: u32) { bent(m, &[a, b], out, w, t, col, lod, seed) }
/// Beam through several points.
pub fn bent(m: &mut Mesh, pts: &[V3], out: V3, w: f32, t: f32, col: C3, lod: u8, seed: u32) {
    let r = |k: u32| hashf(seed as i32, k as i32, 77) - 0.5;
    let col = mul(col, 1.0 + 0.22 * r(1));
    let was = m.mat;
    m.mat = BEAM;
    let len: f32 = pts.windows(2).map(|p| { let d = sub(p[1], p[0]); dot(d, d).sqrt() }).sum();
    let n = if pts.len() > 2 { pts.len() - 1 } else if lod == 0 && len > 3.2 { 2 } else { 1 };
    let at = |t: f32| { let x = t * (pts.len() - 1) as f32; let i = (x as usize).min(pts.len() - 2); lerp(pts[i], pts[i + 1], x - i as f32) };
    // cross-section: across, out, normal
    let s: &[(f32, f32, f32)] = if lod == 0 { &[(-0.5, -0.1, -1.0), (-0.5, 0.62, -0.75), (-0.32, 1.0, -0.22), (0.32, 1.0, 0.22), (0.5, 0.62, 0.75), (0.5, -0.1, 1.0)] } else { &[(-0.5, 0.8, -0.3), (0.5, 0.8, 0.3)] };
    let b0 = m.pos.len() as u32;
    for k in 0..=n {
        let u = k as f32 / n as f32;
        let d = norm(sub(at((u + 0.02).min(1.0)), at((u - 0.02).max(0.0))));
        let side = norm(cross(d, out));
        let bow = (u * PI).sin() * r(2) * 0.05 * len.min(3.0) * if n > 1 { 0.6 } else { 0.0 };
        let ww = w * (1.0 + 0.16 * r(3 + k as u32));
        for (j, (x, o, nn)) in s.iter().enumerate() {
            let p = add(at(u), add(mul(side, x * ww + bow), mul(out, o * t)));
            let nrm = norm(add(mul(side, *nn), mul(out, 1.0 - nn.abs() * 0.9)));
            m.v(p, nrm, [0.04 + 0.92 * j as f32 / (s.len() - 1) as f32, u * len / BEAM_M + r(9) * 3.0], G0, if j == 0 || j == s.len() - 1 && lod == 0 { mul(col, 0.7) } else { col });
        }
    }
    let q = s.len() as u32;
    for k in 0..n as u32 { for j in 0..q - 1 { let a = b0 + k * q + j; face(m, a, a + 1, a + q); face(m, a + 1, a + q + 1, a + q); } }
    m.mat = was;
}
/// Free-standing timber with rounded corners and closed ends.
pub fn post(m: &mut Mesh, a: V3, b: V3, w: f32, d: f32, col: C3, lod: u8, seed: u32) {
    if lod > 1 { return; }
    let r = |k: u32| hashf(seed as i32, k as i32, 78) - 0.5;
    let col = mul(col, 1.0 + 0.22 * r(1));
    let dir = norm(sub(b, a));
    let up = if dir[1].abs() > 0.9 { [0., 0., 1.] } else { [0., 1., 0.] };
    let (x, z) = { let x = norm(cross(up, dir)); (x, cross(dir, x)) };
    let len = { let q = sub(b, a); dot(q, q).sqrt() };
    let (n, s): (usize, usize) = if lod == 0 { (if len > 1.0 { 2 } else { 1 }, 8) } else { (1, 4) };
    let was = m.mat;
    m.mat = BEAM;
    let ring = |j: usize| -> (f32, f32) {
        if s == 4 { return [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)][j % 4]; }
        [(-0.5, -0.3), (-0.3, -0.5), (0.3, -0.5), (0.5, -0.3), (0.5, 0.3), (0.3, 0.5), (-0.3, 0.5), (-0.5, 0.3)][j % 8]
    };
    let b0 = m.pos.len() as u32;
    for k in 0..=n {
        let u = k as f32 / n as f32;
        let g = 1.0 + 0.12 * r(4 + k as u32);
        let c = add(lerp(a, b, u), add(mul(x, r(20) * 0.04 * (u * PI).sin() * len), mul(z, r(21) * 0.04 * (u * PI).sin() * len)));
        for j in 0..=s { let (p, q) = ring(j); let nn = norm(add(mul(x, p / 0.5), mul(z, q / 0.5))); m.v(add(c, add(mul(x, p * w * g), mul(z, q * d * g))), nn, [j as f32 / s as f32 * 2.0, u * len / BEAM_M + r(9) * 3.0], G0, col); }
    }
    let q = s as u32 + 1;
    for k in 0..n as u32 { for j in 0..q - 1 { let a = b0 + k * q + j; face(m, a, a + 1, a + q); face(m, a + 1, a + q + 1, a + q); } }
    if lod == 0 { for (k, e) in [(0u32, -1.0f32), (n as u32, 1.0)] {
        let nn = mul(dir, e);
        let c = m.v(if e > 0.0 { b } else { a }, nn, [0.5, 0.1], G0, mul(col, 1.25));
        for j in 0..q { let p = m.pos[(b0 + k * q + j) as usize]; m.v(p, nn, [0.3 + 0.4 * (j as f32 / q as f32), 0.0], G0, mul(col, 1.1)); }
        for j in 0..q - 1 { face(m, c, c + 1 + j, c + 2 + j); }
    } }
    m.mat = was;
}
/// Box with softened edges; `jig` makes it uneven. Base centre at the origin of `x`, size `s`.
pub fn block(m: &mut Mesh, x: Xf, s: V3, bevel: f32, jig: f32, col: C3, lod: u8, seed: u32) {
    let col = mul(col, 1.0 + 0.10 * (hashf(seed as i32, 3, 80) - 0.5) * (jig * 20.0).min(1.0));
    if lod > 0 { let mut q = Mesh::default(); q.mat = m.mat; q.cube([0.; 3], s, col); m.add(&q, x); return; }
    let b = bevel.min(s[0] * 0.42).min(s[1] * 0.42).min(s[2] * 0.42);
    let h = mul(s, 0.5);
    let base = m.pos.len() as u32;
    let long = if s[1] >= s[0] && s[1] >= s[2] { 1 } else if s[0] >= s[2] { 0 } else { 2 };
    // three vertices per corner, one for each face it belongs to
    for c in 0..8u32 {
        let sg = [0, 1, 2].map(|k: u32| if c >> k & 1 == 1 { 1.0f32 } else { -1.0 });
        let j = [0, 1, 2].map(|k: i32| (hashf(seed as i32 * 8 + c as i32, k, 79) - 0.5) * 2.0 * jig);
        for ax in 0..3usize {
            let mut p = [0.0f32; 3];
            let mut n = [0.0f32; 3];
            for k in 0..3 { p[k] = sg[k] * (h[k] - if k == ax { 0.0 } else { b }) + j[k]; n[k] = sg[k] * if k == ax { 1.0 } else { 0.28 }; }
            p[1] += h[1];
            // along the grain on timber, metres elsewhere
            let o: Vec<usize> = (0..3).filter(|k| *k != ax).collect();
            let (a, l) = if o[0] == long { (o[1], o[0]) } else { (o[0], o[1]) };
            m.v(x.p(p), x.n(n), [sg[a] * 0.46 + 0.5, p[l] / BEAM_M + seed as f32 * 0.37], G0, col);
        }
    }
    let id = |c: u32, ax: u32| base + c * 3 + ax;
    for ax in 0..3u32 {
        let (u, v) = ((ax + 1) % 3, (ax + 2) % 3);
        for s in 0..2u32 {
            let c = |a: u32, b: u32| s << ax | a << u | b << v;
            let q = [id(c(0, 0), ax), id(c(1, 0), ax), id(c(1, 1), ax), id(c(0, 1), ax)];
            face(m, q[0], q[1], q[2]); face(m, q[0], q[2], q[3]);
        }
        // edges that run along `ax`
        for a in 0..2u32 { for b in 0..2u32 {
            let (lo, hi) = (a << u | b << v, 1 << ax | a << u | b << v);
            face(m, id(lo, u), id(hi, u), id(hi, v)); face(m, id(lo, u), id(hi, v), id(lo, v));
        } }
    }
    for c in 0..8u32 { face(m, id(c, 0), id(c, 1), id(c, 2)); }
}
/// Dressed stones up a corner, long and short by turns.
pub fn quoins(m: &mut Mesh, c: V3, sx: f32, sz: f32, h: f32, col: C3, lod: u8, seed: u32) {
    if lod > 1 { return; }
    let was = m.mat;
    let n = (h / if lod == 0 { 0.44 } else { 0.9 }).round().max(1.0) as usize;
    let s = h / n as f32;
    for k in 0..n {
        let (a, b) = if k % 2 == 0 { (0.62, 0.36) } else { (0.36, 0.62) };
        let j = hashf(seed as i32, k as i32, 81);
        m.mat = ROCK;
        block(m, Xf::at([c[0] - sx * (a * 0.5 - 0.06), c[1] + s * k as f32 + 0.01, c[2] - sz * (b * 0.5 - 0.06)]), [a, s - 0.025, b], 0.06, 0.014, mul(col, 0.92 + 0.2 * j), lod, seed * 50 + k as u32);
    }
    m.mat = was;
}
/// Course of rough stones along a wall foot.
pub fn plinth(m: &mut Mesh, a: V3, u: V3, len: f32, h: f32, col: C3, lod: u8, seed: u32) {
    let n = cross(u, [0., 1., 0.]);
    let was = m.mat;
    if lod > 0 { m.mat = STONES; if lod == 1 { panel(m, add(a, mul(n, 0.14)), u, len, h, mul(col, 0.9), 0.25, 0.0, 2); m.mat = was; } return; }
    m.mat = ROCK;
    let mut g = Rng::new(seed * 7 + 3);
    let mut t = 0.0;
    let mut k = 0;
    while t < len {
        let w = g.range(0.45, 1.0).min(len - t);
        if len - t - w < 0.3 { t = len - w; }
        let hh = h * g.range(0.75, 1.15);
        let o = add(add(a, mul(u, t + w * 0.5)), mul(n, -0.02));
        let x = Xf { x: u, y: [0., 1., 0.], z: n, o };
        block(m, x, [w - 0.03, hh, 0.36 + 0.10 * g.f()], 0.08, 0.02, mul(col, g.range(0.82, 1.04)), 0, seed * 90 + k);
        t += w; k += 1;
        if t >= len - 0.01 { break; }
    }
    m.mat = was;
}

// ------------------------------------------------------------------ roofs

/// Gabled roof, ridge along Z, over walls of half size (x, z).
#[derive(Clone, Copy)]
pub struct Roof {
    pub x: f32, pub z: f32, pub h: f32, pub rh: f32,
    /// overhang past the side walls (share of x) and past the gables (metres)
    pub ov: f32, pub oz: f32,
    /// how far the ridge droops between its raised ends, how much the slopes swell, how flat the eave kicks out
    pub sag: f32, pub belly: f32, pub kick: f32,
    /// share of the slope, from the ridge down, that is cut back into a hip at the front and at the back
    pub hip: [f32; 2],
    pub wave: f32,
    pub thick: f32,
    pub mat: u8, pub col: C3,
}
impl Roof {
    pub fn new(x: f32, z: f32, h: f32, rh: f32, mat: u8, col: C3) -> Roof { Roof { x, z, h, rh, ov: 0.18, oz: 0.55, sag: 0.14, belly: 0.03, kick: 0.35, hip: [0.0; 2], wave: 0.0, thick: 0.15, mat, col } }
    /// Height over the ridge line's distance `s` (0 ridge, 1 wall, 1 + ov eave) at depth z.
    pub fn y(&self, s: f32, z: f32) -> f32 {
        let s = s.abs();
        let k = z / (self.z + self.oz);
        let base = if s < 1.0 { self.rh * (1.0 - s) + self.belly * (s * PI).sin() } else { -self.rh * (s - 1.0) * self.kick };
        self.h + base + self.sag * (k * k * (1.0 - s * 0.7).max(0.2) - 0.35) + 0.10 + self.wave * (z * 1.9 + 0.6).sin() * smooth(0.25, 1.1, s)
    }
    fn end(&self, s: f32, e: usize) -> f32 {
        let hs = self.hip[e];
        (self.z + self.oz) - if hs > 0.0 && s < hs { (1.0 - s / hs) * self.x * hs * 0.62 } else { 0.0 }
    }
    /// Half width of the gable wall at height y.
    pub fn half(&self, y: f32, z: f32) -> f32 {
        let (mut a, mut b) = (0.0f32, 1.0f32);
        for _ in 0..14 { let m = (a + b) * 0.5; if self.y(m, z) - self.thick * 0.4 > y { a = m } else { b = m } }
        a * self.x
    }
    pub fn p(&self, side: f32, u: f32, v: f32, lift: f32) -> V3 {
        let s = (1.0 + self.ov) * (1.0 - u);
        let z = mix(-self.end(s, 1), self.end(s, 0), v);
        [side * s * self.x, self.y(s, z) + lift, z]
    }
    pub fn build(&self, m: &mut Mesh, lod: u8, seed: u32) {
        let was = m.mat;
        let (nu, nv) = [(8usize, 12usize), (4, 5), (2, 2)][lod as usize];
        let slope = (self.x * self.x + self.rh * self.rh).sqrt() * (1.0 + self.ov);
        let depth = (self.z + self.oz) * 2.0;
        let t = self.thick;
        // sun-bleached toward the ridge, damp and cool by the eaves
        let paint = |u: f32, v: f32| { let k = 0.88 + 0.16 * u + 0.05 * (v * 7.0 + seed as f32).sin(); [self.col[0] * k, self.col[1] * mix(1.0, k, 0.9), self.col[2] * mix(1.0, k, 0.6)] };
        // a row of the net always follows the foot of the hip
        let big = self.hip[0].max(self.hip[1]);
        let knot = |n: usize| { let cut = 1.0 - big / (1.0 + self.ov); let r = ((cut * n as f32).round().clamp(1.0, (n as f32 - 1.0).max(1.0))) / n as f32; move |u: f32| if big <= 0.0 || n < 2 { u } else if u < r { u / r * cut } else { cut + (u - r) / (1.0 - r) * (1.0 - cut) } };
        for s in [1.0f32, -1.0] {
            m.mat = self.mat;
            let k = knot(nu);
            let uv = |u: f32, v: f32| [v * depth / TILE_M * s + 0.31 * s, (1.0 - u) * slope / TILE_M];
            skin(m, nu, nv, uv, [s * 0.5, 1.0, 0.0], paint, |u, v| self.p(s, k(u), v, t));
            // boards underneath
            m.mat = PLANKS;
            let dark = mul(wood(), 0.55);
            let half = (nu / 2).max(2);
            let k = knot(half);
            skin(m, half, (nv / 3).max(1), uv, [-s * 0.5, -1.0, 0.0], |_, _| dark, |u, v| self.p(s, k(u), v, if lod < 2 { 0.0 } else { -0.05 }));
            // edge of the eave
            m.mat = self.mat;
            let e = mul(self.col, 0.62);
            sheet(m, nv, 1, |a, b| Vert { p: self.p(s, 0.0, a, t * b), n: [s, -0.1, 0.], uv: [a * depth / TILE_M, 0.02 + b * 0.05], c: e });
        }
        // gable edges: thick straw rolls over, tiles sit on a carved board
        for (e, f) in [(0usize, 1.0f32), (1, -1.0)] {
            let v = if e == 0 { 1.0 } else { 0.0 };
            let cut = if self.hip[e] > 0.0 { 1.0 - self.hip[e] / (1.0 + self.ov) } else { 1.0 };
            for s in [1.0f32, -1.0] {
                m.mat = self.mat;
                sheet(m, nu, 1, |a, b| Vert { p: self.p(s, a * cut, v, t * b), n: [0., 0.1, f], uv: [0.02 + b * 0.06, (1.0 - a) * slope / TILE_M], c: mul(self.col, 0.75) });
                if lod == 0 && self.mat != STRAW {
                    let pts: Vec<V3> = (0..=5).map(|k| add(self.p(s, k as f32 / 5.0 * cut, v, -0.10), [0., 0., f * 0.01])).collect();
                    bent(m, &pts, [0., 0., f], 0.24, 0.07, mul(timber(), 0.95), 0, seed + e as u32 * 3 + s as i32 as u32);
                } else if lod == 1 { let q = |a: f32, l: f32| add(self.p(s, a * cut, v, l), [0., 0., f * 0.03]); for k in 0..3 { let (a, b) = (k as f32 / 3.0, (k + 1) as f32 / 3.0); m.mat = PLAIN; let i = m.pos.len() as u32; for p in [q(a, -0.2), q(b, -0.2), q(b, 0.05), q(a, 0.05)] { m.v(p, [0., 0., f], [0.; 2], G0, mul(timber(), 0.95)); } face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3); } }
            }
            if self.hip[e] > 0.0 {
                m.mat = self.mat;
                let sh = self.hip[e];
                let at = |a: f32, u: f32, l: f32| { let s = sh * (1.0 - u); let z = f * self.end(s, e); let x = (a * 2.0 - 1.0) * s; [x * self.x, mix(self.y(s, z), self.y(sh, z), 0.0) + l, z] };
                skin(m, [6, 3, 1][lod as usize], [4, 2, 1][lod as usize], |a, u| [(a - 0.5) * (1.0 - u) * self.x * 2.0 * sh / TILE_M, (1.0 - u) * slope * sh / TILE_M], [0., 0.6, f], |_, _| mul(self.col, 0.96), |a, u| at(a, u, t));
                sheet(m, 4, 1, |a, b| Vert { p: at(a, 0.0, t * (b * 1.6 - 0.6)), n: [0., -0.2, f], uv: [a * 2.0, 0.03 + 0.05 * b], c: mul(self.col, 0.6) });
            }
        }
        if lod == 0 && self.mat != STRAW {
            self.trim(m, seed);
            for (e, f) in [(0usize, 1.0f32), (1, -1.0)] {
                let cut = if self.hip[e] > 0.0 { 1.0 - self.hip[e] / (1.0 + self.ov) } else { 1.0 };
                m.mat = BEAM;
                if e == 0 { for s in [1.0f32, -1.0] {
                    // pierced edge: a row of pointed cusps
                    let n = (slope * cut / 0.34) as usize;
                    for k in 0..n {
                        let q = |t: f32, l: f32| add(self.p(s, (k as f32 + t) / n as f32 * cut, 1.0, l), [0., 0., f * 0.05]);
                        let i = m.pos.len() as u32;
                        for (p, c) in [(q(0.0, -0.20), 0.9f32), (q(1.0, -0.20), 0.9), (q(0.86, -0.34), 0.8), (q(0.5, -0.44), 0.7), (q(0.14, -0.34), 0.8)] { m.v(p, [0., 0., f], [0.3, k as f32 * 0.1], G0, mul(timber(), c)); }
                        for t in 1..4 { face(m, i, i + t, i + t + 1); }
                    }
                } }
                finial(m, [0., self.y(0.0, f * self.end(0.0, e)) + t, f * (self.end(0.0, e) - 0.05)], if self.mat == SLATE { 1.0 } else { 0.7 });
            }
        }
        self.ridge(m, lod, seed);
        m.mat = was;
    }
    /// Loose ends: a ragged row of tiles at the eave, and groups that have lifted.
    fn trim(&self, m: &mut Mesh, seed: u32) {
        m.mat = self.mat;
        let mut g = Rng::new(seed * 13 + 1);
        let depth = (self.z + self.oz) * 2.0;
        let one = |m: &mut Mesh, s: f32, u: f32, v: f32, w: f32, lift: f32, out: f32, g: &mut Rng| {
            let l = 0.055;
            let col = mul(self.col, g.range(0.62, 1.10));
            let id = g.f() * 3.0;
            let b = m.pos.len() as u32;
            for (k, (du, o)) in [(l, 0.0f32), (0.0, 1.0)].into_iter().enumerate() { for q in 0..3 {
                let a = q as f32 - 1.0;
                let mut p = self.p(s, (u + du).min(1.0), (v + a * w * 0.5 / depth).clamp(0.0, 1.0), self.thick + 0.012 + lift * o + 0.035 * (1.0 - a * a));
                p[0] += s * out * o * if q == 1 { 1.0 } else { 0.72 };
                m.v(p, norm([s * 0.5, 0.85, a * 0.45]), [id + 0.05 + 0.1 * (q as f32 * 0.5), 0.40 - 0.10 * k as f32], G0, if k == 1 { mul(col, 1.10) } else { col });
            } }
            for q in 0..2 { let i = b + q; face(m, i, i + 1, i + 3); face(m, i + 1, i + 4, i + 3); }
            // its thickness, in shade
            for q in 0..3 { let p = m.pos[(b + 3 + q) as usize]; m.v(p, [s, -0.4, 0.], [0.; 2], G0, mul(col, 0.7)); }
            for q in 0..3 { let p = m.pos[(b + 3 + q) as usize]; m.v([p[0] - s * 0.015, p[1] - 0.055, p[2]], [s, -0.4, 0.], [0.; 2], G0, mul(col, 0.55)); }
            for q in 0..2 { let i = b + 6 + q; face(m, i, i + 1, i + 3); face(m, i + 1, i + 4, i + 3); }
            for (q, f) in [(0u32, -1.0f32), (2, 1.0)] {
                let (p, r) = (m.pos[(b + q) as usize], m.pos[(b + 3 + q) as usize]);
                let i = m.pos.len() as u32;
                for (k, w) in [p, r, [r[0] - s * 0.015, r[1] - 0.075, r[2]]].into_iter().enumerate() { m.v(w, [0., 0., f], [0.; 2], G0, mul(col, 0.7 - 0.05 * k as f32)); }
                face(m, i, i + 1, i + 2);
            }
        };
        if self.mat == SLATE {
            // wrought cresting along the ridge
            let (a, b) = (0.6 - self.end(0.0, 1), self.end(0.0, 0) - 0.6);
            let n = ((b - a) / 0.42) as usize;
            for k in 0..=n { let z = mix(a, b, k as f32 / n as f32); let y = self.y(0.0, z) + self.thick; m.with(PLAIN).tube(&[([0., y, z], 0.018), ([0., y + 0.17, z], 0.03), ([0., y + 0.36, z], 0.003)], 4, iron(), 0., 1); }
            m.mat = self.mat;
        }
        for s in [1.0f32, -1.0] {
            let n = (depth / 0.42) as usize;
            for k in 0..n { let v = (k as f32 + 0.5) / n as f32; let (l, o) = (g.range(-0.01, 0.03), g.range(0.03, 0.10)); one(m, s, 0.0, v, 0.41, l, o, &mut g); }
            // groups of five to nine
            for _ in 0..2 { let (cu, cv) = (g.range(0.15, 0.85), g.range(0.12, 0.88)); for _ in 0..6 { let u = (cu + g.s() * 0.09).clamp(0.02, 0.92); let row = (u * 24.0).round() / 24.0; let v = (cv + g.s() * 0.07).clamp(0.03, 0.97); let l = g.range(0.02, 0.05); one(m, s, row, v, 0.27, l, 0.02, &mut g); } }
        }
    }
    fn ridge(&self, m: &mut Mesh, lod: u8, seed: u32) {
        let (a, b) = (-self.end(0.0, 1), self.end(0.0, 0));
        let r = if self.mat == STRAW { 0.26 } else { 0.15 };
        let n = if lod == 0 { ((b - a) / 0.62) as usize } else { [0, 3, 1][lod as usize] };
        m.mat = self.mat;
        for k in 0..n {
            let (z0, z1) = (mix(a, b, k as f32 / n as f32), mix(a, b, (k + 1) as f32 / n as f32));
            let j = if lod == 0 { hashf(k as i32, seed as i32, 82) } else { 0.5 };
            let col = mul(self.col, 0.80 + 0.22 * j);
            let seg = [4, 2, 2][lod as usize];
            let y = |z: f32| self.y(0.0, z) + self.thick - 0.05;
            sheet(m, seg, 1, |u, v| {
                let t = (u * 2.0 - 1.0) * 2.0;
                let z = mix(z0, z1 + 0.04, v);
                let rr = r * (1.0 + if lod == 0 { 0.16 * v } else { 0.08 });
                Vert { p: [t.sin() * rr, y(z) + t.cos() * rr * 0.9 + 0.02 * (j - 0.5), z], n: [t.sin(), t.cos(), 0.12], uv: [0.05 + u * 0.1 + j, 0.36 - 0.1 * v], c: if v > 0.5 { mul(col, 1.08) } else { col } }
            });
            // closed ends, or the sky shows through the hollow
            let e = m.pos.len() as u32 - 2 * (seg as u32 + 1);
            for (row, f) in [(0u32, -1.0f32), (1, 1.0)] {
                if lod > 0 && (row == 0 && k > 0 || row == 1 && k + 1 < n) { continue; }
                let i = m.pos.len() as u32;
                for q in 0..=seg as u32 { let p = m.pos[(e + row * (seg as u32 + 1) + q) as usize]; m.v(p, [0., 0., f], [0.1, 0.3], G0, mul(col, 0.7)); }
                for q in 1..seg as u32 { face(m, i, i + q, i + q + 1); }
            }
        }
        // thatch ends in a sheaf, bound with withies and turned up a little
        if self.mat == STRAW && lod < 2 {
            for (z, f) in [(a, -1.0f32), (b, 1.0)] {
                let y = self.y(0.0, z) + self.thick - 0.05;
                let at = |d: f32, up: f32, r: f32| ([0., y + up, z + f * d], r);
                let seg = [9, 5][lod as usize];
                m.mat = STRAW;
                m.tube(&[at(-0.40, -0.02, 0.22), at(-0.05, 0.0, 0.27), at(0.10, 0.02, 0.20), at(0.20, 0.05, 0.185), at(0.38, 0.12, 0.215), at(0.56, 0.21, 0.15), at(0.66, 0.27, 0.02)], seg, mul(self.col, 0.92), 0.12, seed + 3);
                if lod == 0 { m.mat = BARK; for d in [0.11f32, 0.17] { m.tube(&[at(d - 0.025, 0.03, 0.19), at(d, 0.035, 0.225), at(d + 0.025, 0.04, 0.19)], 9, mul(wood(), 0.7), 0.1, seed + 4); } }
                m.mat = self.mat;
            }
        }
    }
    /// Small gabled window riding on a slope. `s` side, `f` how far down its face stands (share of x).
    pub fn dormer(&self, m: &mut Mesh, s: f32, z: f32, w: f32, tall: f32, f: f32, lod: u8, seed: u32) {
        let fx = f * self.x;
        let y0 = self.y(f, z) + self.thick * 0.5;
        let (h, rh) = (tall, w * 0.72);
        let u = [0., 0., -s];
        let nn = [s, 0., 0.];
        let half = w * 0.5;
        // where a line at this height meets the slope behind
        let back = |y: f32| { let (mut a, mut b) = (0.0f32, f); for _ in 0..12 { let q = (a + b) * 0.5; if self.y(q, z) + self.thick > y { a = q } else { b = q } } a * self.x };
        let was = m.mat;
        m.mat = PLASTER;
        panel(m, [s * fx, y0 - 0.25, z + s * half], u, w, h + 0.25, plaster(), 0.2, 0.25, 2);
        let i = m.pos.len() as u32;
        for (p, q) in [(half, h), (-half, h), (0.0, h + rh)] { m.v([s * fx, y0 + q, z + p], nn, [0.; 2], G0, mul(plaster(), 0.9)); }
        face(m, i, i + 1, i + 2);
        for e in [1.0f32, -1.0] {
            let i = m.pos.len() as u32;
            let x1 = back(y0 + h);
            for p in [[s * fx, y0 - 0.25, z + e * half], [s * fx, y0 + h, z + e * half], [s * x1, y0 + h, z + e * half], [s * x1, y0 + h - 0.1, z + e * half]] { m.v(p, [0., 0., e], [p[0] / STONE_M, -p[1] / STONE_M], G0, mul(plaster(), 0.8)); }
            face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3);
            // its own little roof, kicked out at the foot
            m.mat = self.mat;
            let fore = fx + 0.32;
            let top = y0 + h + rh + 0.10;
            let at = |a: f32, b: f32, l: f32| { let q = (1.0 - a) * (half + 0.24); let y = top - rh * (q / half).min(1.0) - rh * (q / half - 1.0).max(0.0) * 0.5 + 0.05 * (a * PI).sin() + l; let yr = y.max(y0); [s * mix(fore, back(yr) - 0.15, b), y - 0.05 * b, z + e * q] };
            let nu = [4, 2, 1][lod as usize];
            skin(m, nu, [2, 1, 1][lod as usize], |a, b| [b * 0.8, (1.0 - a) * 0.6], [0., 1., e * 0.6], |a, _| mul(self.col, 0.9 + 0.15 * a), |a, b| at(a, b, 0.10));
            if lod < 2 { sheet(m, nu, 1, |a, b| Vert { p: at(a, 0.0, 0.10 * b), n: [s, 0., 0.], uv: [0.02, a], c: mul(self.col, 0.7) }); }
            if lod == 0 { skin(m, 1, 1, |a, b| [a, b], [0., -1., 0.], |_, _| mul(wood(), 0.55), |a, b| at(a, b * 0.4, 0.0)); let p: Vec<V3> = (0..=3).map(|k| add(at(k as f32 / 3.0, 0.0, -0.03), [s * 0.01, 0., 0.])).collect(); bent(m, &p, nn, 0.12, 0.05, timber(), 0, seed + 5); }
            m.mat = PLASTER;
        }
        m.mat = was;
        window(m, [s * fx, y0 + 0.10, z], u, w * 0.56, h * 0.86, 0.0, false, lod, seed);
        if lod == 0 { for e in [1.0f32, -1.0] { beam(m, [s * fx, y0 - 0.15, z + e * (half - 0.05)], [s * fx, y0 + h, z + e * (half - 0.05)], nn, 0.13, 0.07, timber(), 0, seed + 9); } beam(m, [s * fx, y0 + h, z - half], [s * fx, y0 + h, z + half], nn, 0.13, 0.08, timber(), 0, seed + 11); }
    }
}
/// Crooked stack with a corbelled cap and pots.
pub fn chimney(m: &mut Mesh, x: f32, z: f32, y0: f32, y1: f32, w: f32, mat: u8, col: C3, lod: u8, seed: u32) {
    let was = m.mat;
    let r = |k: i32| hashf(seed as i32, k, 83) - 0.5;
    let n = [4usize, 2, 1][lod as usize];
    let c = |t: f32| [x + r(1) * 0.16 * (t * 2.2).sin(), mix(y0, y1, t), z + r(2) * 0.14 * (t * 3.0).sin()];
    let hw = |t: f32| w * 0.5 * (1.12 - 0.20 * t + if t < 0.02 { 0.10 } else { 0.0 });
    m.mat = mat;
    for (a, b, nn) in [(1.0f32, 1.0f32, [0., 0., 1.0f32]), (-1.0, -1.0, [0., 0., -1.0]), (1.0, -1.0, [1.0, 0., 0.]), (-1.0, 1.0, [-1.0, 0., 0.])] {
        sheet(m, 1, n, |u, v| {
            let (o, h) = (c(v), hw(v));
            let k = u * 2.0 - 1.0;
            let p = if nn[0] == 0.0 { [o[0] + k * h * a, o[1], o[2] + nn[2] * h] } else { [o[0] + nn[0] * h, o[1], o[2] + k * h * b] };
            Vert { p, n: norm(add(nn, if nn[0] == 0.0 { [k * a * 0.35, 0., 0.] } else { [0., 0., k * b * 0.35] })), uv: [u, v], c: mul(col, 0.86 + 0.16 * v) }
        });
    }
    if lod > 1 { m.mat = was; return; }
    let o = c(1.0);
    m.mat = ROCK;
    block(m, Xf::yaw(sub(o, [0., 0.02, 0.]), r(4) * 0.12, [1.; 3]), [w * 1.22, 0.16, w * 1.22], 0.05, 0.015, mul(stone(), 0.9), lod, seed);
    if lod == 0 {
        block(m, Xf::yaw(sub(o, [0., 0.28, 0.]), r(4) * 0.12, [1.; 3]), [w * 1.12, 0.12, w * 1.12], 0.04, 0.012, mul(stone(), 0.8), 0, seed + 1);
        m.mat = PLAIN;
        for (k, d) in [-0.24f32, 0.24].into_iter().enumerate() { let t = mul(clay(), 0.85 + 0.2 * k as f32); let mut q = Mesh::default(); q.lathe(&[(0.11, 0.0, t, 0.), (0.13, 0.06, t, 0.), (0.10, 0.30, t, 0.), (0.135, 0.40, t, 0.), (0.12, 0.43, t, 0.), (0.07, 0.40, mul(t, 0.25), 0.)], 9, 0.0, 1); m.add(&q, Xf::at([o[0] + d * w, o[1] + 0.12, o[2]]).scaled(0.9 + 0.3 * r(6 + k as i32))); }
    }
    m.mat = was;
}

// ------------------------------------------------------------------ openings

/// Pointed arch over -1..1, struck from the two springing points.
pub fn ogive(x: f32) -> f32 { let q = 1.0 + x.abs().min(1.0); ((4.0 - q * q).max(0.0) / 3.0).sqrt() }
/// Moulding along a path: like `bent`, in dressed stone when `rock`.
pub fn mould(m: &mut Mesh, p: &[V3], n: V3, w: f32, t: f32, col: C3, rock: bool, seed: u32) {
    let s = m.col.len();
    bent(m, p, n, w, t, col, 0, seed);
    if rock { for c in &mut m.col[s..] { c[3] = alpha(ROCK); } }
}
/// Window on a closed wall. `c` middle of the sill line, `arch` rise of its pointed head, `shut` with shutters.
/// A pointed one has a stone frame, a mullion and tracery; a square one a timber frame.
pub fn window(m: &mut Mesh, c: V3, u: V3, w: f32, h: f32, arch: f32, shut: bool, lod: u8, seed: u32) {
    let n = cross(u, [0., 1., 0.]);
    let at = |x: f32, y: f32, d: f32| add(add(c, mul(u, x)), add([0., y, 0.], mul(n, d)));
    let was = m.mat;
    let hw = w * 0.5;
    let rock = arch > 0.0;
    let k = if rock { [8usize, 4, 2][lod as usize] } else { 1 };
    let top = |t: f32| h + arch * ogive(2.0 * t - 1.0);
    let frame = if rock { mul(stone(), 1.02) } else { timber() };
    if lod == 1 {
        m.mat = PLAIN;
        let i = m.pos.len() as u32;
        let hi = h + if rock { 0.0 } else { 0.1 };
        let v = [(-hw - 0.13, -0.14), (hw + 0.13, -0.14), (hw + 0.13, hi), (0.0, if rock { h + arch + 0.16 } else { hi }), (-hw - 0.13, hi)];
        for (x, y) in v { m.v(at(x, y, 0.02), n, [0.; 2], G0, if rock { mul(frame, 0.92) } else { frame }); }
        for q in 1..if rock { 4 } else { 3 } { if rock || q == 1 { face(m, i, i + q, i + q + 1); } else { face(m, i, i + 2, i + 4); } }
    }
    m.mat = GLASS;
    let i = m.pos.len() as u32;
    // lead panes in deep shade under the head
    for q in 0..=k { let t = q as f32 / k as f32; for y in [0.0, top(t)] { m.v(at((t - 0.5) * w, y, 0.035), n, [t, 1.0 - y / (h + arch)], LIT, if y > 0.0 { hex(0x2f414c) } else { hex(0x4d6470) }); } }
    for q in 0..k as u32 { let a = i + q * 2; face(m, a, a + 1, a + 2); face(m, a + 1, a + 3, a + 2); }
    if lod == 0 {
        let t = mul(frame, 1.05);
        if rock {
            // one moulding all round, deep enough to throw a shadow on the glass
            let mut p = vec![at(-hw - 0.05, -0.05, 0.)];
            for q in 0..=8 { let t = q as f32 / 8.0; p.push(at((t - 0.5) * (w + 0.10), h + (arch + 0.06) * ogive(2.0 * t - 1.0), 0.)); }
            p.push(at(hw + 0.05, -0.05, 0.));
            mould(m, &p, n, 0.17, 0.19, t, true, seed + 2);
            // tracery: two lancets and an eye above them
            let z = mul(t, 0.92);
            mould(m, &[at(0., 0., 0.03), at(0., h * 0.86, 0.03)], n, 0.07, 0.07, z, true, seed + 5);
            for e in [-1.0f32, 1.0] { let p: Vec<V3> = (0..=4).map(|q| { let x = q as f32 / 2.0 - 1.0; at(e * hw * 0.5 + x * hw * 0.5, h * 0.84 + hw * 0.62 * ogive(x), 0.03) }).collect(); mould(m, &p, n, 0.055, 0.06, z, true, seed + 6); }
            let r = (hw * 0.30).min(arch * 0.4);
            let o = (h * 0.84 + hw * 0.55 + r).min(h + arch - r - 0.02);
            let p: Vec<V3> = (0..=8).map(|q| { let a = q as f32 / 8.0 * TAU; at(a.sin() * r, o + a.cos() * r, 0.03) }).collect();
            mould(m, &p, n, 0.05, 0.06, z, true, seed + 7);
        } else {
            for s in [-1.0f32, 1.0] { beam(m, at(s * (hw + 0.03), -0.05, 0.), at(s * (hw + 0.03), h, 0.), n, 0.12, 0.12, t, 0, seed + 2); }
            beam(m, at(-hw - 0.12, h + 0.05, 0.), at(hw + 0.12, h + 0.05, 0.), n, 0.16, 0.16, t, 0, seed + 4);
            beam(m, at(0., 0., 0.03), at(0., h, 0.03), n, 0.06, 0.05, t, 0, seed + 5);
            beam(m, at(-hw, h * 0.66, 0.03), at(hw, h * 0.66, 0.03), n, 0.05, 0.05, t, 0, seed + 6);
        }
        m.mat = if rock { ROCK } else { BEAM };
        block(m, Xf { x: u, y: [0., 1., 0.], z: n, o: at(0., -0.16, 0.08) }, [w + 0.38, 0.12, 0.24], 0.03, 0.006, mul(t, 1.04), 0, seed + 6);
    }
    if shut && lod < 2 { leaves_of(m, &at, hw, h, lod, seed); }
    m.mat = was;
}
/// Carved bracket: hangs from `p` at the wall, reaches `deep` out along n.
pub fn corbel(m: &mut Mesh, p: V3, n: V3, w: f32, deep: f32, h: f32, mat: u8, col: C3) {
    let was = m.mat;
    m.mat = mat;
    let u = cross([0., 1., 0.], n);
    let prof = [(0.0f32, -1.0f32), (0.16, -0.97), (0.30, -0.80), (0.34, -0.60), (0.50, -0.52), (0.72, -0.44), (0.86, -0.28), (0.88, -0.16), (1.0, -0.14), (1.0, 0.0)];
    let at = |x: f32, k: usize| add(p, add(mul(u, x * w * 0.5), add(mul(n, prof[k].0 * deep), [0., prof[k].1 * h, 0.])));
    let i = m.pos.len() as u32;
    for k in 0..prof.len() {
        let (a, b) = (prof[k.max(1) - 1], prof[(k + 1).min(prof.len() - 1)]);
        let nn = norm(add(mul(n, (b.1 - a.1) * h), [0., -(b.0 - a.0) * deep, 0.]));
        for x in [-1.0f32, 1.0] { m.v(at(x, k), nn, [0.3 + x * 0.2, k as f32 * 0.08], G0, mul(col, 0.70 + 0.38 * k as f32 / 9.0)); }
    }
    for k in 0..prof.len() as u32 - 1 { let j = i + k * 2; face(m, j, j + 1, j + 2); face(m, j + 1, j + 3, j + 2); }
    for x in [-1.0f32, 1.0] {
        let i = m.v(add(p, mul(u, x * w * 0.5)), mul(u, x), [0.; 2], G0, mul(col, 0.8));
        for k in 0..prof.len() { m.v(at(x, k), mul(u, x), [0.; 2], G0, mul(col, 0.62 + 0.3 * k as f32 / 9.0)); }
        for k in 1..prof.len() as u32 { face(m, i, i + k, i + k + 1); }
    }
    m.mat = was;
}
/// Stepped buttress leaning on a wall: `p` at its foot, n away from the wall.
pub fn buttress(m: &mut Mesh, p: V3, n: V3, w: f32, deep: f32, h: f32, col: C3, lod: u8) {
    let was = m.mat;
    let u = cross([0., 1., 0.], n);
    let steps = [(1.0f32, 0.0f32, 0.46f32), (0.68, 0.46, 0.80), (0.38, 0.80, 1.0)];
    for (k, (d, a, b)) in steps.into_iter().enumerate() {
        let next = steps.get(k + 1).map_or(0.0, |s| s.0);
        let ww = w * (1.0 - 0.07 * k as f32) * 0.5;
        let q = |x: f32, dd: f32, y: f32| add(p, add(mul(u, x * ww), add(mul(n, dd * deep), [0., y, 0.])));
        let slope = ((d - next) * deep * 1.25).min((b - a) * h * 0.6);
        let (y0, y1) = (a * h, b * h - slope);
        m.mat = STONES;
        let f = |m: &mut Mesh, v: [V3; 4], nn: V3, c: C3| { let i = m.pos.len() as u32; for p in v { m.v(p, nn, [0.; 2], G0, c); } face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3); };
        f(m, [q(-1., d, y0), q(1., d, y0), q(1., d, y1), q(-1., d, y1)], n, mul(col, 0.92));
        for x in [-1.0f32, 1.0] { f(m, [q(x, 0., y0), q(x, d, y0), q(x, d, y1), q(x, 0., y1)], mul(u, x), mul(col, 0.80)); f(m, [q(x, 0., y1), q(x, d, y1), q(x, next, y1 + slope), q(x, 0., y1 + slope)], mul(u, x), mul(col, 0.80)); }
        // weathering: a slab that sheds the rain, with a lip
        m.mat = ROCK;
        let e = if lod == 0 { 0.07 } else { 0.0 };
        let l = |x: f32, dd: f32, y: f32| add(q(x, dd, y), mul(u, x * e * 0.6));
        f(m, [l(-1., d + e / deep, y1 - e), l(1., d + e / deep, y1 - e), l(1., next, y1 + slope + 0.03), l(-1., next, y1 + slope + 0.03)], norm(add(n, [0., 0.8, 0.])), mul(col, 1.08));
        if e > 0.0 { f(m, [l(-1., d + e / deep, y1 - e - 0.09), l(1., d + e / deep, y1 - e - 0.09), l(1., d + e / deep, y1 - e), l(-1., d + e / deep, y1 - e)], n, mul(col, 0.85)); }
    }
    m.mat = was;
}
/// Forged spike with a collar and curled leaves, on a ridge or a gable.
pub fn finial(m: &mut Mesh, p: V3, s: f32) {
    let i = iron();
    let was = m.mat;
    let q = |x: f32, y: f32| add(p, [x * s, y * s, 0.]);
    m.with(PLAIN).tube(&[(q(0., -0.1), 0.045 * s), (q(0., 0.35), 0.03 * s), (q(0., 0.42), 0.075 * s), (q(0., 0.50), 0.03 * s), (q(0., 1.15), 0.003)], 6, i, 0., 1);
    for e in [-1.0f32, 1.0] { m.tube(&[(q(0., 0.46), 0.02 * s), (q(e * 0.16, 0.60), 0.02 * s), (q(e * 0.24, 0.76), 0.016 * s), (q(e * 0.17, 0.86), 0.014 * s), (q(e * 0.10, 0.78), 0.004 * s)], 4, i, 0., 1); }
    m.mat = was;
}
/// Pair of shutters folded back against the wall, never quite straight.
pub fn leaves_of(m: &mut Mesh, at: &dyn Fn(f32, f32, f32) -> V3, hw: f32, h: f32, lod: u8, seed: u32) {
    let col = [hex(0x3d5650), hex(0x46586a), hex(0x5e4034), hex(0x4a5238)][(seed / 100) as usize % 4];
    let was = m.mat;
    for s in [-1.0f32, 1.0] {
        let w = hw * 0.95;
        let o = at(s * (hw + 0.12 + w * 0.5), 0.0, 0.05);
        let (r, n) = (norm(sub(at(1.0, 0., 0.), at(0.0, 0., 0.))), norm(sub(at(0., 0., 1.0), at(0., 0., 0.0))));
        // hung on the inner edge, the free one stands off
        let z = norm(add(n, mul(r, -s * (0.10 + 0.10 * hashf(seed as i32, s as i32, 84)))));
        let x = cross([0., 1., 0.], z);
        m.mat = PLANKS;
        block(m, Xf { x, y: [0., 1., 0.], z, o }, [w, h, 0.045], 0.012, 0.006, col, 1, seed + 21);
        if lod == 0 { m.mat = PLAIN; for y in [0.16f32, 0.80] { block(m, Xf { x, y: [0., 1., 0.], z, o: add(add(o, [0., h * y, 0.]), mul(z, 0.028)) }, [w * 0.92, 0.07, 0.03], 0.01, 0.004, mul(col, 0.8), 1, seed); } }
    }
    m.mat = was;
}
/// Stone or timber surround of a doorway of width w; `arch` 0 gives a lintel.
pub fn doorway(m: &mut Mesh, c: V3, w: f32, h: f32, arch: f32, masonry: bool, lod: u8, seed: u32) {
    if lod > 1 { return; }
    let hw = w * 0.5;
    let was = m.mat;
    if masonry {
        m.mat = ROCK;
        let col = mul(stone(), 1.02);
        let n = if lod == 0 { 5 } else { 2 };
        for s in [-1.0f32, 1.0] { for k in 0..n { let t = h / n as f32; let ww = if k % 2 == 0 { 0.36 } else { 0.27 }; block(m, Xf::at([c[0] + s * (hw + ww * 0.5), c[1] + t * k as f32, c[2] + 0.03]), [ww, t - 0.02, 0.34], 0.05, 0.012, mul(col, 0.9 + 0.2 * hashf(k, seed as i32, 85)), lod, seed * 40 + k as u32); } }
        let k = if lod == 0 { 9 } else { 4 };
        if lod == 0 {
            // drip mould on carved stops
            let p: Vec<V3> = (0..=8).map(|q| { let t = q as f32 / 8.0; [c[0] + (t - 0.5) * (w + 0.86), c[1] + h + 0.12 + (arch + 0.30) * ogive(2.0 * t - 1.0), c[2] + 0.12] }).collect();
            mould(m, &p, [0., 0., 1.], 0.10, 0.16, mul(stone(), 1.08), true, seed + 8);
            for e in [0usize, 8] { corbel(m, add(p[e], [0., 0.02, 0.]), [0., 0., 1.], 0.17, 0.17, 0.24, ROCK, stone()); }
        }
        // dark panel in the head
        m.mat = PLANKS;
        let i = m.v([c[0], c[1] + h - 0.02, c[2] + 0.05], [0., 0., 1.], [0.; 2], G0, mul(timber(), 0.8));
        for q in 0..=6 { let t = q as f32 / 6.0; m.v([c[0] + (t - 0.5) * (w + 0.2), c[1] + h - 0.02 + (arch + 0.1) * ogive(2.0 * t - 1.0), c[2] + 0.05], [0., 0., 1.], [0.; 2], G0, mul(timber(), 0.7)); }
        for q in 1..7 { face(m, i, i + q, i + q + 1); }
        m.mat = ROCK;
        for q in 0..k {
            let (t0, t1) = (q as f32 / k as f32, (q + 1) as f32 / k as f32);
            let p = |t: f32| [c[0] + (t - 0.5) * (w + 0.36), c[1] + h + 0.10 + arch * ogive(2.0 * t - 1.0), c[2] + 0.04];
            let (a, b) = (p(t0), p(t1));
            let d = norm(sub(b, a));
            let l = { let e = sub(b, a); dot(e, e).sqrt() };
            let up = cross([0., 0., 1.], d);
            block(m, Xf { x: d, y: up, z: [0., 0., 1.], o: sub(lerp(a, b, 0.5), mul(up, 0.17)) }, [l - 0.015, if q == k / 2 { 0.42 } else { 0.34 }, 0.36], 0.045, 0.010, mul(col, 0.92 + 0.18 * hashf(q, seed as i32, 86)), lod, seed * 41 + q as u32);
        }
    } else {
        let t = mul(timber(), 1.0);
        for s in [-1.0f32, 1.0] { beam(m, [c[0] + s * (hw + 0.09), c[1], c[2]], [c[0] + s * (hw + 0.09), c[1] + h + 0.06, c[2]], [0., 0., 1.], 0.22, 0.12, t, lod, seed + 1 + (s > 0.0) as u32); }
        let p: Vec<V3> = (0..=4).map(|q| { let t = q as f32 / 4.0; [c[0] + (t - 0.5) * (w + 0.62), c[1] + h + 0.12 + arch * (1.0 - (2.0 * t - 1.0).powi(2)), c[2]] }).collect();
        bent(m, &p, [0., 0., 1.], 0.26, 0.16, t, lod, seed + 3);
    }
    m.mat = was;
}

// ------------------------------------------------------------------ dressings

/// Card seen from both sides, turned to face `d`, its light taken from `ln`.
pub fn tuft(m: &mut Mesh, c: V3, d: V3, ln: V3, s: f32, roll: f32, col: C3, mat: u8) {
    let was = m.mat;
    m.mat = mat;
    let x = Xf::along([0.; 3], d, [1.; 3]);
    let (sn, cs) = roll.sin_cos();
    let u = mul(add(mul(x.x, cs), mul(x.z, sn)), s * 0.5);
    let v = mul(add(mul(x.x, -sn), mul(x.z, cs)), s * 0.5);
    let i = m.v(sub(sub(c, u), v), ln, [0., 1.], [0., 0.2], mul(col, 0.86));
    m.v(add(c, sub(u, v)), ln, [1., 1.], [0., 0.2], mul(col, 0.86));
    m.v(add(c, add(u, v)), ln, [1., 0.], [0., 0.4], mul(col, 1.10));
    m.v(add(c, sub(v, u)), ln, [0., 0.], [0., 0.4], mul(col, 1.10));
    m.idx.extend([i, i + 1, i + 2, i, i + 2, i + 3, i, i + 2, i + 1, i, i + 3, i + 2]);
    m.mat = was;
}
/// Ivy hanging on a surface: soft sprays along a path, `out` away from the wall.
pub fn creeper(m: &mut Mesh, path: &[V3], out: V3, r: f32, n: usize, seed: u32) {
    let mut g = Rng::new(seed * 77 + 5);
    let side = norm(cross(out, [0.01, 1., 0.02]));
    for k in 0..n {
        let u = (k as f32 + g.f()) / n as f32 * (path.len() - 1) as f32;
        let i = (u as usize).min(path.len() - 2);
        // full in the middle, thin at both ends
        let t = u / (path.len() - 1) as f32;
        let w = r * (0.45 + 0.55 * (t * PI).sin());
        let (a, b) = (g.s(), g.s());
        let c = add(lerp(path[i], path[i + 1], u - i as f32), add(mul(side, a * w), add([0., b * w * 0.6, 0.], mul(out, 0.05 + 0.13 * g.f() * (1.0 - a.abs())))));
        let d = norm(add(out, add(mul(side, a * 0.55 + g.s() * 0.25), [0., 0.25 + 0.3 * g.s(), 0.])));
        let ln = norm(add(mul(out, 0.8), add(mul(side, a * 0.8), [0., 0.35 + 0.4 * b, 0.])));
        let q = g.f();
        tuft(m, c, d, ln, w * g.range(0.75, 1.1) + 0.22, g.s() * 0.5, mul(lerp(hex(0x24482f), hex(0x5f7a34), q * q), g.range(0.88, 1.12)), IVY);
    }
}
/// Potted or boxed plants: a mound of leaves and some blossoms.
pub fn posy(m: &mut Mesh, c: V3, r: V3, n: usize, bloom: Option<C3>, lod: u8, seed: u32) {
    let mut g = Rng::new(seed * 31 + 7);
    let n = [n, n / 3, 1][lod as usize].max(1);
    for k in 0..n {
        let a = k as f32 * 2.4 + g.f();
        let el = g.range(0.0, 1.2);
        let d = [a.cos() * el.cos(), el.sin(), a.sin() * el.cos()];
        let p = add(c, [d[0] * r[0] * 0.75, d[1] * r[1] * 0.8, d[2] * r[2] * 0.75]);
        let s = r[1].max(r[2]) * [1.25, 1.9, 2.4][lod as usize] * g.range(0.85, 1.15);
        tuft(m, p, norm(add(d, [g.s() * 0.4, 0.3, g.s() * 0.4])), norm(add(d, [0., 0.5, 0.])), s, g.f() * TAU, mul(leaf(), g.range(0.72, 1.12)), SPRIG);
        if let Some(b) = bloom { if k % 2 == 0 || lod > 0 { tuft(m, add(p, mul(d, r[1] * 0.22)), norm(add(d, [g.s() * 0.3, 0.4, g.s() * 0.3])), norm(add(d, [0., 0.6, 0.])), s * 0.95, g.f() * TAU, mul(b, g.range(0.9, 1.1)), BLOOM); } }
    }
}
/// Striped cloth on a pole, sagging between its rafters. Hangs from `a`, runs `len` along u, reaches `reach` out.
pub fn awning(m: &mut Mesh, a: V3, u: V3, len: f32, reach: f32, drop: f32, cols: [C3; 2], lod: u8) {
    let n = cross(u, [0., 1., 0.]);
    let was = m.mat;
    m.mat = CLOTH;
    let bays = (len / 1.5).round().max(1.0);
    let f = |x: f32, t: f32, l: f32| { let sag = 0.10 * (x * bays * PI).sin().abs() * (0.4 + t) + 0.12 * (t * PI).sin(); add(add(a, mul(u, x * len)), add(mul(n, t * reach), [0., -drop * t - sag + l, 0.])) };
    // years of sun have bleached it, most of all where it leaves the wall
    let fade = |c: C3, q: f32| { let g = (c[0] + c[1] + c[2]) / 3.0; let k = 0.40 * (1.0 - smooth(0.0, 0.8, q)); lerp(c, [g * 1.55 + 0.02, g * 1.42 + 0.02, g * 1.22 + 0.015], k) };
    let stripes = ((len / 0.45).round() as usize).max(2);
    for k in 0..stripes {
        let c = cols[k % 2];
        let (x0, x1) = (k as f32 / stripes as f32, (k + 1) as f32 / stripes as f32);
        let w = [3, 1, 1][lod as usize];
        for (l, up, cc) in [(0.02f32, 1.0f32, c), (0.0, -1.0, mul(c, 0.62))] {
            skin(m, 1, w, |p, q| [(x0 + p * (x1 - x0)) * len / 2.0, q * 0.7], add([0., up, 0.], mul(n, up * 0.4)), |_, q| fade(cc, q), |p, q| f(x0 + p * (x1 - x0), q, l));
        }
        if lod < 2 {
            // scalloped hem
            let (p0, p1) = (f(x0, 1.0, 0.02), f(x1, 1.0, 0.02));
            for up in [1.0f32, -1.0] { let i = m.pos.len() as u32; let nn = mul(n, up); for q in 0..=4 { let t = q as f32 / 4.0; let p = lerp(p0, p1, t); m.v(p, nn, [t * 0.2, 0.], G0, c); m.v(sub(p, [0., 0.09 + 0.04 * (t * PI).sin(), 0.]), nn, [t * 0.2, 0.1], G0, mul(c, 0.88)); } for q in 0..4 { let j = i + q * 2; face(m, j, j + 1, j + 2); face(m, j + 1, j + 3, j + 2); } }
        }
    }
    m.mat = was;
}
/// Washing on a line between two points.
pub fn laundry(m: &mut Mesh, a: V3, b: V3, n: usize, lod: u8, seed: u32) {
    if lod > 1 { return; }
    let mut g = Rng::new(seed + 900);
    let was = m.mat;
    let p = |t: f32| { let q = lerp(a, b, t); [q[0], q[1] - 0.35 * (t * PI).sin(), q[2]] };
    m.mat = PLAIN;
    if lod == 0 { let pts: Vec<(V3, f32)> = (0..=8).map(|k| (p(k as f32 / 8.0), 0.012)).collect(); m.tube(&pts, 3, hex(0xcab890), 0.0, 1); }
    m.mat = CLOTH;
    let d = norm(sub(b, a));
    let out = cross(d, [0., 1., 0.]);
    for k in 0..n {
        let t = (k as f32 + 0.5 + g.s() * 0.15) / n as f32;
        let (w, h) = (g.range(0.40, 0.75), g.range(0.5, 1.0));
        let c = [hex(0xc9bda2), hex(0x7a3f38), hex(0x4f6474), hex(0xa58a5a), hex(0xd2c8b0), hex(0x5d6a4c)][g.u() as usize % 6];
        let o = p(t);
        let ph = g.f() * 6.0;
        for up in [1.0f32, -1.0] {
            skin(m, 4, [3, 1][lod as usize], |x, y| [x * 0.4 + ph, y * 0.5], mul(out, up), |_, y| mul(c, (1.0 - 0.16 * y) * if up < 0.0 { 0.8 } else { 1.0 }), |x, y| add(o, add(mul(d, (x - 0.5) * w * (1.0 - 0.08 * y)), add([0., -y * h, 0.], mul(out, 0.008 * up + 0.07 * y * (x * 9.0 + ph).sin())))));
        }
    }
    m.mat = was;
}
/// Round, tapering run through points, with painted bark or grain along it.
pub fn limb(m: &mut Mesh, pts: &[(V3, f32)], seg: usize, col: C3, wob: f32, mat: u8, metres: f32, seed: u32) {
    let was = m.mat;
    m.mat = mat;
    let b = m.pos.len();
    m.tube(pts, seg, col, wob, seed);
    let mut len = 0.0;
    let around = (pts[0].1.max(pts[pts.len() / 2].1) * TAU / metres).round().max(1.0);
    for k in 0..pts.len() {
        if k > 0 { let d = sub(pts[k].0, pts[k - 1].0); len += dot(d, d).sqrt(); }
        for s in 0..=seg { m.uv[b + k * (seg + 1) + s] = [s as f32 / seg as f32 * around, len / metres]; }
    }
    m.mat = was;
}
/// Lathe whose masonry follows the round.
pub fn round(m: &mut Mesh, prof: &[(f32, f32, C3)], seg: usize, mat: u8, metres: f32, seed: u32) {
    let was = m.mat;
    m.mat = mat;
    let b = m.pos.len();
    let p: Vec<(f32, f32, C3, f32)> = prof.iter().map(|q| (q.0, q.1, q.2, 0.0)).collect();
    m.lathe(&p, seg, 0.0, seed);
    let r = prof.iter().map(|q| q.0).fold(0.0, f32::max);
    let around = (r * TAU / metres).round().max(1.0);
    let mut len = 0.0;
    for k in 0..prof.len() {
        if k > 0 { len += (prof[k].0 - prof[k - 1].0).hypot(prof[k].1 - prof[k - 1].1); }
        for s in 0..=seg { m.uv[b + k * (seg + 1) + s] = [s as f32 / seg as f32 * around, -len / metres]; }
    }
    m.mat = was;
}
/// Hanging board with a painted emblem. `u` along the wall; hangs out from it.
pub fn sign(m: &mut Mesh, c: V3, n: V3, emblem: u32, lod: u8) {
    if lod > 1 { return; }
    let was = m.mat;
    let e = add(c, mul(n, 1.05));
    limb(m, &[(c, 0.03), (add(lerp(c, e, 0.5), [0., 0.07, 0.]), 0.026), (e, 0.022)], if lod == 0 { 6 } else { 3 }, iron(), 0.0, PLAIN, 1.0, 1);
    if lod == 0 { limb(m, &[(sub(c, [0., 0.42, 0.]), 0.022), (add(lerp(c, e, 0.35), [0., -0.24, 0.]), 0.020), (lerp(c, e, 0.72), 0.018)], 5, iron(), 0.0, PLAIN, 1.0, 1); }
    let o = add(lerp(c, e, 0.62), [0., -0.88, 0.]);
    let side = cross([0., 1., 0.], n);
    m.mat = PLANKS;
    block(m, Xf { x: n, y: [0., 1., 0.], z: side, o }, [0.72, 0.72, 0.07], 0.03, 0.01, hex(0x8c5c3a), lod, emblem);
    m.mat = PLAIN;
    let gold = hex(0xe8bc58);
    for s in [1.0f32, -1.0] {
        let x = Xf { x: mul(n, s), y: [0., 1., 0.], z: mul(side, s), o: add(add(o, [0., 0.36, 0.]), mul(side, 0.045 * s)) };
        let mut q = Mesh::default();
        match emblem % 5 {
            0 => { q.cube([-0.04, -0.18, 0.], [0.26, 0.32, 0.02], gold); q.cube([0.14, -0.10, 0.], [0.06, 0.18, 0.02], gold); q.blob([-0.04, 0.17, 0.], [0.17, 0.08, 0.02], 8, hex(0xf6ecd8), 0.2, 2); }
            1 => { q.lathe(&[(0.0, 0.0, gold, 0.), (0.21, 0.005, gold, 0.), (0.21, 0.02, gold, 0.), (0.0, 0.025, gold, 0.)], 14, 0., 1); for p in &mut q.pos { *p = [p[0], p[2], p[1]]; } for p in &mut q.nrm { *p = [p[0], p[2], p[1]]; } for t in q.idx.chunks_mut(3) { t.swap(1, 2); } q.cube([0., -0.17, 0.02], [0.03, 0.34, 0.02], hex(0x7a3a30)); q.cube([0., -0.015, 0.02], [0.34, 0.03, 0.02], hex(0x7a3a30)); }
            2 => { q.blob([0., -0.08, 0.], [0.16, 0.14, 0.03], 10, hex(0x5fc0b0), 0.0, 1); q.cube([0., 0.03, 0.], [0.07, 0.18, 0.03], hex(0x9ae0d0)); }
            3 => { q.blob([0., 0.0, 0.], [0.20, 0.11, 0.03], 10, hex(0xd89850), 0.1, 1); for k in 0..3 { q.cube([-0.09 + 0.09 * k as f32, 0.02, 0.02], [0.02, 0.08, 0.02], hex(0x8a5028)); } }
            _ => { for k in 0..5 { let a = k as f32 * TAU / 5.0; q.blob([a.sin() * 0.11, a.cos() * 0.11, 0.], [0.07, 0.07, 0.02], 7, hex(0xe06a78), 0.0, 1); } q.blob([0., 0., 0.02], [0.06, 0.06, 0.02], 7, gold, 0.0, 1); }
        }
        m.add(&q, x);
        if lod > 0 { break; }
    }
    m.mat = was;
}

// ------------------------------------------------------------------ larger pieces

/// Frame of a floor on one face: `a` its lower left corner, `wins` window middles along `u`.
pub fn framing(m: &mut Mesh, a: V3, u: V3, l: f32, h: f32, wins: &[f32], ww: f32, kind: u8, lod: u8, seed: u32) {
    let n = cross(u, [0., 1., 0.]);
    let at = |x: f32, y: f32| add(add(a, mul(u, x)), [0., y, 0.]);
    let t = timber();
    let mut s = seed * 40;
    let mut b = |m: &mut Mesh, p: V3, q: V3, w: f32, d: f32| { s += 1; beam(m, p, q, n, w, d, t, lod, s) };
    b(m, at(-0.04, 0.11), at(l + 0.04, 0.11), 0.28, 0.13);
    // the head beam stays dark: rain and sun never reach under the eave
    beam(m, at(-0.02, h - 0.10), at(l + 0.02, h - 0.10), n, 0.22, 0.10, mul(t, 0.62), lod, seed * 40 + 39);
    if kind == 0 || lod > 1 && h < 1.0 { return; }
    for x in [0.10, l - 0.10] { b(m, at(x, 0.2), at(x, h - 0.2), 0.24, 0.09); }
    if lod > 1 && wins.len() < 1 { return; }
    if wins.is_empty() { b(m, at(l * 0.5, 0.2), at(l * 0.5, h - 0.2), 0.2, 0.08); }
    b(m, at(0.2, 0.86), at(l - 0.2, 0.86), 0.16, 0.07);
    for x in wins { if lod > 1 { continue; } for e in [-1.0f32, 1.0] { let q = x + e * (ww * 0.5 + 0.14); b(m, at(q, 0.2), at(q, h - 0.2), 0.16, 0.08); } }
    // the bays beside the windows
    let mut edge = vec![0.2];
    for x in wins { edge.push(x - ww * 0.5 - 0.2); edge.push(x + ww * 0.5 + 0.2); }
    edge.push(l - 0.2);
    let bays = edge.len() / 2;
    for (i, c) in edge.chunks(2).enumerate() {
        let (p, q) = (c[0], c[1]);
        if q - p < 0.45 { continue; }
        let first = i * 2 < bays;
        let (lo, hi) = if first { (p, q) } else { (q, p) };
        s += 1;
        let hi = lo + (hi - lo).clamp(-1.2, 1.2);
        // braces bend like the trunks they were cut from
        let mid = add(lerp(at(lo, h - 0.25), at(hi, 0.95), 0.5), add(mul(u, (lo - hi) * 0.14), [0., -0.10, 0.]));
        if lod == 0 { bent(m, &[at(lo, 0.95 + (h - 1.2) * 0.05), mid, at(hi, h - 0.25)], n, 0.17, 0.06, t, 0, s); } else { beam(m, at(lo, 0.95), at(hi, h - 0.25), n, 0.17, 0.06, t, 1, s); }
    }
    if kind == 2 { for x in wins { for e in [-1.0f32, 1.0] { s += 1; beam(m, at(x - e * ww * 0.5, 0.24), at(x + e * ww * 0.5, 0.80), n, 0.12, 0.05, t, lod, s); } } }
}
/// Round tower hung on a corner, with its own pointed hat.
pub fn turret(m: &mut Mesh, o: V3, r: f32, y0: f32, y1: f32, hat: f32, roof: (u8, C3), lod: u8) {
    let seg = [16, 9, 6][lod as usize];
    let mut t = Mesh::default();
    let st = mul(stone(), 0.9);
    let pl = plaster();
    round(&mut t, &[(0.12, y0 - 1.5, mul(st, 0.7), ), (r * 0.55, y0 - 0.9, mul(st, 0.8)), (r * 0.98, y0 - 0.15, st), (r * 1.06, y0, st), (r * 1.06, y0 + 0.14, st)], seg, RUBBLE, STONE_M, 1);
    round(&mut t, &[(r, y0 + 0.14, mul(pl, 0.82)), (r, y0 + 0.9, pl), (r, y1 - 0.5, pl), (r, y1, mul(pl, 0.72))], seg, PLASTER, STONE_M, 1);
    let c = roof.1;
    let prof: &[(f32, f32)] = if lod < 2 { &[(1.36, -0.22), (1.12, 0.10), (0.78, 0.30), (0.44, 0.58), (0.17, 0.86), (0.02, 1.04)] } else { &[(1.36, -0.05), (0.6, 0.42), (0.02, 1.04)] };
    let pr: Vec<_> = prof.iter().enumerate().map(|(k, (a, b))| (a * r, y1 + if k == 0 { -0.22 } else { b * hat }, mul(c, 0.84 + 0.05 * k as f32))).collect();
    round(&mut t, &pr, seg, roof.0, TILE_M, 1);
    round(&mut t, &[(r * 0.9, y1 - 0.02, mul(wood(), 0.4)), (r * 1.36, y1 - 0.24, mul(wood(), 0.5))], seg, PLAIN, 1.0, 1);
    if lod == 0 {
        // leaning finial, and a belt of timber
        t.with(PLAIN).tube(&[([0., y1 + hat * 0.98, 0.], 0.05), ([0.05, y1 + hat * 1.10, 0.], 0.035), ([0.02, y1 + hat * 1.2, 0.], 0.004)], 6, iron(), 0., 1);
        t.blob([0.05, y1 + hat * 1.08, 0.], [0.10; 3], 8, hex(0xd0a24a), 0., 1);
        for y in [y0 + 0.95, y1 - 0.28] { t.with(BEAM).lathe(&[(r, y - 0.09, timber(), 0.), (r + 0.06, y - 0.06, timber(), 0.), (r + 0.06, y + 0.06, timber(), 0.), (r, y + 0.09, timber(), 0.)], seg, 0., 1); }
    }
    let hh = (y1 - y0 - 1.6).clamp(0.9, 1.4);
    for q in 0..3 { let a = 0.1 + q as f32 * 0.85; window(&mut t, [a.cos() * r, y0 + 1.05, a.sin() * r], [a.sin(), 0., -a.cos()], 0.62, hh - 0.25, 0.42, false, lod, q); }
    m.add(&t, Xf::at(o));
}
/// Wooden gallery along the front, on brackets, with washing over the rail.
pub fn gallery(m: &mut Mesh, x0: f32, x1: f32, y: f32, z: f32, deep: f32, lod: u8, seed: u32) {
    let c = mul(wood(), 1.05);
    let (mid, w) = ((x0 + x1) * 0.5, x1 - x0);
    m.with(BEAM);
    block(m, Xf::at([mid, y - 0.12, z + deep * 0.5]), [w + 0.1, 0.13, deep + 0.1], 0.03, 0.008, mul(c, 0.9), lod, seed);
    if lod > 1 { beam(m, [x0, y + 0.55, z + deep], [x1, y + 0.55, z + deep], [0., 0., 1.], 0.9, 0.02, mul(c, 0.7), 2, seed); return; }
    let n = (w / 1.7).round().max(1.0) as usize;
    for k in 0..=n {
        let x = mix(x0 + 0.08, x1 - 0.08, k as f32 / n as f32);
        post(m, [x, y, z + deep - 0.06], [x + 0.02, y + 2.15, z + deep - 0.03], 0.14, 0.14, c, lod, seed + k as u32);
        if lod == 0 { post(m, [x, y - 0.95, z], [x, y - 0.12, z + deep * 0.8], 0.12, 0.14, mul(c, 0.8), 1, seed + 9 + k as u32); }
    }
    for h in [0.92f32, 0.16] { post(m, [x0, y + h, z + deep - 0.05], [x1, y + h - 0.03, z + deep - 0.05], 0.09, 0.10, c, lod, seed + 20); }
    for x in [x0 + 0.06, x1 - 0.06] { post(m, [x, y + 0.92, z], [x, y + 0.92, z + deep], 0.09, 0.09, c, 1, seed + 21); }
    post(m, [x0 - 0.1, y + 2.18, z + deep - 0.05], [x1 + 0.1, y + 2.16, z + deep - 0.05], 0.15, 0.16, c, lod, seed + 22);
    if lod == 0 {
        // flat, sawn balusters
        let b = (w / 0.24) as usize;
        for k in 1..b { let x = mix(x0, x1, k as f32 / b as f32); m.with(PLANKS).cube([x, y + 0.16, z + deep - 0.05], [0.11 + 0.03 * (k % 2) as f32, 0.74, 0.035], mul(c, 0.86 + 0.14 * hashf(k as i32, 1, seed))); }
    }
}

