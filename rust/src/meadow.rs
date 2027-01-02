//! Grass in three rings: single blades at the feet, brush strokes farther out, broad dabs to the horizon.
//! A ring is one mesh (a square tile) instanced only where the camera looks. See grass.gdshader.
use crate::engine::PHONE;
use crate::mesh::*;
use crate::noise::*;
use std::f32::consts::{PI, TAU};

/// tile side, fade in from/to, fade out from/to, height scale
pub struct Ring { pub tile: f32, pub fade: [f32; 4], pub size: f32 }
pub const RINGS: [Ring; 3] = [
    Ring { tile: 7.0, fade: if PHONE { [-2.0, -1.0, 8.0, 15.0] } else { [-2.0, -1.0, 14.0, 25.0] }, size: 0.46 },
    Ring { tile: 11.0, fade: if PHONE { [5.0, 13.0, 42.0, 64.0] } else { [9.0, 21.0, 80.0, 118.0] }, size: 0.52 },
    Ring { tile: 42.0, fade: [66.0, 110.0, 300.0, 420.0], size: 0.72 },
];

pub fn tile(ring: usize, lean: bool) -> Mesh {
    let t = RINGS[ring].tile;
    let per = [62.0f32, 9.0, 0.80][ring] * if lean { 0.4 } else { 1.0 };
    let n = (t * t * per).sqrt() as i32;
    let mut m = Mesh::default();
    let mut g = Rng::new(700 + ring as u32);
    for j in 0..n { for i in 0..n {
        // jittered grid: even cover, no visible rows
        let mut root = [(i as f32 + g.f()) / n as f32 * t, (j as f32 + g.f()) / n as f32 * t];
        let mut c = [g.f(), g.f(), g.f()];
        if ring < 2 {
            // blades gather into tufts that share a tone and a chance to exist
            let s = [0.42f32, 1.1][ring];
            let (ci, cj) = ((root[0] / s).floor(), (root[1] / s).floor());
            let q = |k: i32| hash(ci as i32, cj as i32, 900 + k as u32) as f32 / u32::MAX as f32;
            let mid = [(ci + 0.2 + 0.6 * q(0)) * s, (cj + 0.2 + 0.6 * q(1)) * s];
            for a in 0..2 { root[a] += (mid[a] - root[a]) * 0.42; }
            c[2] = c[2] * 0.4 + q(2) * 0.6;
            c[0] = c[0] * 0.5 + q(3) * 0.5;
        }
        let yaw = g.f() * TAU;
        let (d, s) = ([yaw.sin(), 0.0, yaw.cos()], [yaw.cos(), 0.0, -yaw.sin()]);
        let flower = g.f() < [0.022, 0.034, 0.0][ring];
        let lean_by = g.range(0.12, 0.55);
        let h = g.range(0.65, 1.15);
        let w = [g.range(0.026, 0.050), g.range(0.09, 0.17), g.range(0.42, 0.80)][ring];
        let v = |m: &mut Mesh, p: V3, a: f32, y: f32, kind: f32| { let k = m.v(p, [0., 1., 0.], root, [a, y], c); m.col[k as usize][3] = kind; k };
        let at = |y: f32, x: f32| add(add(mul(d, lean_by * y * y * h), mul(s, x)), [0.0, h * y * (1.0 - 0.18 * lean_by * y), 0.0]);
        if flower {
            let h = 0.95;
            let top = add(mul(d, lean_by * 0.4), [0., h, 0.]);
            let sw = if ring == 0 { 0.012 } else { 0.03 };
            let (a, b, e) = (v(&mut m, mul(s, -sw), -1.0, 0.0, 1.0), v(&mut m, mul(s, sw), 1.0, 0.0, 1.0), v(&mut m, top, 0.0, 0.95, 1.0));
            m.idx.extend([a, b, e]);
            // a star of petals tilted to the viewer
            let r = if ring == 0 { 0.15 } else { 0.30 };
            let up = norm(add([0., 0.75, 0.], mul(d, 0.65)));
            let x = norm(cross(up, s));
            let z = cross(x, up);
            let mid = v(&mut m, add(top, mul(up, 0.02)), 2.0, 1.0, 1.0);
            let np = 5;
            let rim = m.pos.len() as u32;
            for q in 0..np * 2 {
                let (a, r) = ((q as f32 - 1.0) / np as f32 * PI, if q % 2 == 0 { r * 0.55 } else { r });
                v(&mut m, add(top, add(mul(x, a.cos() * r), mul(z, a.sin() * r))), 2.0, 1.0, 1.0);
            }
            for q in 0..np * 2 { m.idx.extend([mid, rim + q, rim + (q + 1) % (np * 2)]); }
            let c0 = add(top, mul(up, 0.035));
            let q: Vec<u32> = (0..3).map(|k| { let a = k as f32 * TAU / 3.0; v(&mut m, add(c0, add(mul(x, a.cos() * r * 0.36), mul(z, a.sin() * r * 0.36))), 3.0, 1.0, 1.0) }).collect();
            m.idx.extend(q);
        } else if ring == 0 {
            let k = [v(&mut m, at(0.0, -w), -1.0, 0.0, 0.0), v(&mut m, at(0.0, w), 1.0, 0.0, 0.0), v(&mut m, at(0.55, -w * 0.75), -1.0, 0.55, 0.0), v(&mut m, at(0.55, w * 0.75), 1.0, 0.55, 0.0), v(&mut m, at(1.0, 0.0), 0.0, 1.0, 0.0)];
            m.idx.extend([k[0], k[1], k[2], k[1], k[3], k[2], k[2], k[3], k[4]]);
        } else {
            let k = [v(&mut m, at(0.0, -w), -1.0, 0.0, 0.0), v(&mut m, at(0.0, w), 1.0, 0.0, 0.0), v(&mut m, at(1.0, w * g.s() * 0.6), 0.0, 1.0, 0.0)];
            m.idx.extend(k);
        }
    } }
    m
}

/// Every blade carries a chance (green of its colour) and only grows where the ground's `room` is above it.
/// A tile is drawn in shares by that chance, so poor ground does not pay for blades that never show.
pub const SHARES: [f32; 5] = [-1.0, 0.2, 0.4, 0.65, 2.0];

/// The blades of one share, as a mesh of its own.
pub fn share(m: &Mesh, k: usize) -> Mesh {
    let mut o = Mesh::default();
    let mut to = vec![u32::MAX; m.pos.len()];
    for t in m.idx.chunks(3) {
        let c = m.col[t[0] as usize][1];
        if c <= SHARES[k] || c > SHARES[k + 1] { continue; }
        for i in t {
            let i = *i as usize;
            if to[i] == u32::MAX { to[i] = o.v(m.pos[i], m.nrm[i], m.uv[i], m.uv2[i], [m.col[i][0], m.col[i][1], m.col[i][2]]); o.col[to[i] as usize][3] = m.col[i][3]; }
            o.idx.push(to[i]);
        }
    }
    o
}

/// Lowest and highest ground of each tile, and how much grows on it at best. Asked once per tile.
#[derive(Default)]
pub struct Soil { noise: Vec<[f32; 2]>, n: usize, known: std::collections::HashMap<(u8, i32, i32), [f32; 3]> }
impl Soil {
    pub fn new(t: &crate::textures::Tex) -> Soil { Soil { noise: t.px.chunks(4).map(|p| [p[0] as f32 / 255.0, p[1] as f32 / 255.0]).collect(), n: t.w, known: Default::default() } }
    /// `room` and `keep` of grass.gdshader without the parts that only take away (streets, waves).
    fn room(&self, w: &crate::world::World, x: f32, z: f32) -> f32 {
        let y = w.height(x, z);
        if y < 1.4 || y > 600.0 { return 0.0; }
        let sp = w.splat_at(x, z);
        let up = 1.0 / (1.0 + w.slope(x, z).powi(2)).sqrt();
        let u = |v: f32| ((v / 37.0).rem_euclid(1.0) * self.n as f32) as usize % self.n;
        let q = self.noise[u(z) * self.n + u(x)];
        let old = 1.0 - smooth(420.0, 640.0, (x + 900.0).hypot(z + 1900.0));
        let r = (1.0 - smooth(0.22, 0.50, sp[2])) * (1.0 - smooth(0.12, 0.24, 1.0 - up)) * (1.0 - smooth(0.35, 0.5, sp[0]) * mix(0.80, 0.45, old) * smooth(0.35, 0.6, q[1] + 0.1));
        r * (1.0 - 0.75 * smooth(0.3, 0.6, sp[1])) * mix(0.60, 1.0, smooth(0.30, 0.52, q[1] * 0.5 + q[0] * 0.5))
    }
    fn tile(&mut self, w: &crate::world::World, ring: usize, i: i32, j: i32, t: f32) -> [f32; 3] {
        if let Some(b) = self.known.get(&(ring as u8, i, j)) { return *b; }
        if self.known.len() > 30000 { self.known.clear(); }
        let n = [4, 5, 8][ring];
        let (mut lo, mut hi, mut best) = (1e9f32, -1e9f32, 0.0f32);
        for k in 0..(n + 1) * (n + 1) {
            let (x, z) = ((i as f32 + (k % (n + 1)) as f32 / n as f32) * t, (j as f32 + (k / (n + 1)) as f32 / n as f32) * t);
            let y = w.height(x, z);
            lo = lo.min(y); hi = hi.max(y); best = best.max(self.room(w, x, z));
        }
        // the grid can miss a rich spot by a little
        let b = [lo, hi, if best > 0.0 { best + 0.08 } else { 0.0 }];
        self.known.insert((ring as u8, i, j), b);
        b
    }
}

/// Tiles of a ring worth drawing, by share: 12 floats each, quarter turns so neighbours differ.
pub fn select(ring: usize, w: &crate::world::World, view: &crate::sight::View, horizon: &crate::sight::Horizon, soil: &mut Soil, bufs: &mut [Vec<f32>; 4]) {
    let (eye, planes) = (view.eye, &view.planes);
    let r = &RINGS[ring];
    let (t, reach) = (r.tile, r.fade[3]);
    let c = |v: f32| (v / t).floor() as i32;
    for b in bufs.iter_mut() { b.clear(); }
    for j in c(eye[2] - reach)..=c(eye[2] + reach) { for i in c(eye[0] - reach)..=c(eye[0] + reach) {
        let (x, z) = (i as f32 * t, j as f32 * t);
        let (mx, mz) = (x + t * 0.5, z + t * 0.5);
        let d = (mx - eye[0]).hypot(mz - eye[2]);
        let rad = t * 0.7072;
        if d - rad > reach { continue; }
        // out to the side or behind: cheap test before anything is looked up
        if planes.iter().any(|(n, k)| n[0] * mx + n[2] * mz - rad + (n[1] * -80.0).min(n[1] * 700.0) > *k) { continue; }
        let [lo, hi, best] = soil.tile(w, ring, i, j, t);
        if best <= 0.0 { continue; }
        let slack = t * 0.12;
        if hi + slack < 1.4 || lo - slack > 600.0 { continue; }
        // same measure as the shader: height over the ground counts as distance
        let up = (eye[1] - hi - slack - 25.0).max(0.0);
        if (d - rad).max(0.0).hypot(up) > reach || (d + rad).hypot((eye[1] - lo + slack - 25.0).max(0.0)) < r.fade[0] * 0.8 { continue; }
        let (a, b) = ([x - 1.0, lo - slack, z - 1.0], [x + t + 1.0, hi + slack + 1.5, z + t + 1.0]);
        if planes.iter().any(|(nn, dd)| { let p = [0, 1, 2].map(|k: usize| if nn[k] > 0.0 { a[k] } else { b[k] }); dot(*nn, p) > *dd }) { continue; }
        if horizon.hides(mx, mz, rad, hi + slack + 1.5) { continue; }
        let (s, k) = [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0f32)][hash(i, j, 77) as usize % 4];
        let h = t * 0.5;
        for (q, buf) in bufs.iter_mut().enumerate() { if best > SHARES[q] { buf.extend([k, 0.0, s, mx - (k + s) * h, 0.0, 1.0, 0.0, 0.0, -s, 0.0, k, mz - (k - s) * h]); } }
    } }
}
