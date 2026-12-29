//! Grass in three rings: single blades at the feet, brush strokes farther out, broad dabs to the horizon.
//! A ring is one mesh (a square tile) instanced only where the camera looks. See grass.gdshader.
use crate::mesh::*;
use crate::noise::*;
use std::f32::consts::{PI, TAU};

/// tile side, fade in from/to, fade out from/to, height scale
pub struct Ring { pub tile: f32, pub fade: [f32; 4], pub size: f32 }
pub const RINGS: [Ring; 3] = [
    Ring { tile: 7.0, fade: [-2.0, -1.0, 14.0, 25.0], size: 0.46 },
    Ring { tile: 22.0, fade: [9.0, 21.0, 80.0, 118.0], size: 0.52 },
    Ring { tile: 84.0, fade: [66.0, 110.0, 300.0, 420.0], size: 0.72 },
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
            for q in 0..np {
                let a0 = q as f32 / np as f32 * TAU;
                let dir = |a: f32, r: f32| add(top, add(mul(x, a.cos() * r), mul(z, a.sin() * r)));
                let (p0, p1, p2) = (v(&mut m, dir(a0 - PI / np as f32, r * 0.55), 2.0, 1.0, 1.0), v(&mut m, dir(a0, r), 2.0, 1.0, 1.0), v(&mut m, dir(a0 + PI / np as f32, r * 0.55), 2.0, 1.0, 1.0));
                m.idx.extend([mid, p0, p1, mid, p1, p2]);
            }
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

/// Tiles of a ring worth drawing: 12 floats each, quarter turns so neighbours differ.
pub fn select(ring: usize, w: &crate::world::World, view: &crate::sight::View, horizon: &crate::sight::Horizon, buf: &mut Vec<f32>) {
    let (eye, planes) = (view.eye, &view.planes);
    let r = &RINGS[ring];
    let (t, reach) = (r.tile, r.fade[3]);
    let c = |v: f32| (v / t).floor() as i32;
    buf.clear();
    for j in c(eye[2] - reach)..=c(eye[2] + reach) { for i in c(eye[0] - reach)..=c(eye[0] + reach) {
        let (x, z) = (i as f32 * t, j as f32 * t);
        let (mx, mz) = (x + t * 0.5, z + t * 0.5);
        let d = (mx - eye[0]).hypot(mz - eye[2]);
        let rad = t * 0.7072;
        if d - rad > reach { continue; }
        let (mut lo, mut hi) = (1e9f32, -1e9f32);
        for (a, b) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0), (0.5, 0.5)] { let y = w.height(x + a * t, z + b * t); lo = lo.min(y); hi = hi.max(y); }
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
        buf.extend([k, 0.0, s, mx - (k + s) * h, 0.0, 1.0, 0.0, 0.0, -s, 0.0, k, mz - (k - s) * h]);
    } }
}
