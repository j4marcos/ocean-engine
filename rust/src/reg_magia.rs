//! Temple, gazebo, crystal vale, ruin, lotus lagoon.
//! Shared parts come from kit.rs. New models of this region live here.
use crate::{kit::*, mesh::*, noise::*};
use std::f32::consts::{PI, TAU};

// ------------------------------------------------------------------ shared parts of the old people's stonework

/// Strips of the `CARVED` layer along u: vine scroll, plait, egg and dart, plain worn stone.
pub const STRIPS: [(f32, f32); 4] = [(0.0, 0.5), (0.5, 0.72), (0.72, 0.86), (0.865, 0.995)];
pub const VINE: usize = 0;
pub const PLAIT: usize = 1;
pub const EGGS: usize = 2;
pub const SMOOTH: usize = 3;
/// How much v goes by per metre when strip `k` is laid `w` metres wide without stretching.
pub fn carve_v(k: usize, w: f32) -> f32 { (STRIPS[k].1 - STRIPS[k].0) / w }
/// Creamy stone of the old people, a little warmer than the town's.
pub fn old_stone() -> C3 { hex(0xd2c3a6) }
/// Place on the plain worn strip for a spot `u`, `v` metres along a free-form surface: goes back and forth across it.
fn worn(u: f32, v: f32) -> [f32; 2] { let s = STRIPS[SMOOTH]; let t = (u * 0.8).rem_euclid(2.0); [mix(s.0, s.1, if t > 1.0 { 2.0 - t } else { t }), v * 0.22] }
/// Gives everything added since vertex `b` the paint of worn stone, wrapped round the upright axis.
fn wear(m: &mut Mesh, b: usize, r: f32) { for i in b..m.pos.len() { let p = m.pos[i]; m.uv[i] = worn(p[2].atan2(p[0]).abs() * r, p[1] + 0.3 * p[0]); m.col[i][3] = alpha(CARVED); } }
fn cool(c: C3, k: f32) -> C3 { [c[0] * k, c[1] * mix(1.0, k, 0.90), c[2] * mix(1.0, k, 0.66)] }

/// Four corners, wound to face `n`; uv given corner by corner.
fn plate(m: &mut Mesh, p: [V3; 4], n: V3, uv: [[f32; 2]; 4], c: [C3; 4]) {
    let i = m.pos.len() as u32;
    for k in 0..4 { m.v(p[k], n, uv[k], G0, c[k]); }
    face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3);
}
/// Ring of moulding round a shaft: rounded band of strip `k` between y0 and y1.
fn ring(m: &mut Mesh, r: f32, out: f32, y0: f32, y1: f32, k: usize, col: C3, seg: usize, lod: u8) {
    let was = m.mat;
    m.mat = CARVED;
    let rows = [4usize, 2, 1][lod as usize];
    let vv = (r * TAU * carve_v(k, y1 - y0)).round().max(1.0);
    let (a, b) = STRIPS[k];
    sheet(m, seg, rows, |s, t| {
        let an = s * TAU;
        let q = (t * PI).sin().powf(0.45);
        let rr = r + out * q;
        let ny = -(t * PI).cos() * 0.8;
        Vert { p: [an.cos() * rr, mix(y0, y1, t), an.sin() * rr], n: norm([an.cos(), ny, an.sin()]), uv: [mix(a, b, t), s * vv], c: cool(col, 0.72 + 0.32 * t) }
    });
    m.mat = was;
}
/// Leaf that climbs from `p` along `up` and curls over at the top.
pub fn acanthus(m: &mut Mesh, p: V3, out: V3, tall: f32, wide: f32, lean: f32, curl: f32, col: C3, lod: u8) {
    let side = norm(cross([0., 1., 0.], out));
    let (nu, nv) = [(6usize, 14usize), (2, 6), (1, 2)][lod as usize];
    // walk along the rib, turning outwards
    let n = 24;
    let mut rib = vec![(0.0f32, 0.0f32, 0.0f32)];
    let (mut x, mut y) = (0.0f32, 0.0f32);
    for k in 0..n {
        let t = (k as f32 + 0.5) / n as f32;
        let a = lean + curl * smooth(0.50, 1.0, t);
        x += a.sin() * tall * 1.22 / n as f32;
        y += a.cos() * tall * 1.22 / n as f32;
        rib.push((x, y, a));
    }
    let at = |t: f32| { let f = t.clamp(0.0, 1.0) * n as f32; let i = (f as usize).min(n - 1); let g = f - i as f32; let (a, b) = (rib[i], rib[i + 1]); (mix(a.0, b.0, g), mix(a.1, b.1, g), mix(a.2, b.2, g)) };
    // three pairs of lobes, each hooked over the next
    let notch = |t: f32| if lod > 0 || t > 0.95 { 0.94 } else { let q = (t * 3.0).fract(); 0.70 + 0.34 * smooth(0.0, 0.42, q) * (1.0 - 0.25 * smooth(0.75, 1.0, q)) };
    let f = |s: f32, t: f32, lift: f32| {
        let (x, y, a) = at(t);
        let q = s * 2.0 - 1.0;
        let lobe = notch(t);
        let w = wide * 0.5 * (0.62 + 0.45 * (t * PI).sin()) * (1.0 - smooth(0.80, 1.0, t) * 0.55) * lobe;
        // edges stand forward of the rib, the rib itself is a raised cord
        let z = wide * (0.17 * q * q + 0.05 * (1.0 - q.abs() * 3.0).max(0.0)) + lift;
        add(add(p, add(mul(side, q * w), [0., y, 0.])), add(mul(out, x + z * a.cos()), [0., -z * a.sin(), 0.]))
    };
    let was = m.mat;
    m.mat = PLAIN;
    let paint = |s: f32, t: f32| { let q = (s * 2.0 - 1.0).abs(); cool(col, (0.50 + 0.60 * smooth(0.05, 0.85, t)) * if q < 0.2 { 1.12 } else if q > 0.8 { if lod == 0 && notch(t) < 0.80 { 0.62 } else { 1.04 } } else { 0.74 }) };
    skin(m, nu, nv, |s, t| [s, t], add(out, [0., 0.35, 0.]), paint, |s, t| f(s, t, 0.0));
    if lod == 0 { skin(m, 2, 5, |s, t| [s, t], [0., -1., 0.], |_, _| cool(col, 0.46), |s, t| f(s, mix(0.58, 1.0, t), -wide * 0.09)); }
    m.mat = was;
}
/// Sculpted capital: bell, two rows of acanthus, scrolls under the corners, hollow-sided slab on top.
/// Sits at `o` on a shaft of radius `r`; its top is at `h`. The slab is 3.3 r wide.
pub fn capital(m: &mut Mesh, o: V3, r: f32, h: f32, col: C3, lod: u8, seed: u32) {
    let mut c = Mesh::default();
    let seg = [20, 12, 8][lod as usize];
    let slab = h * 0.21;
    let b = h - slab;
    let bell = |t: f32| r * (0.97 + 0.12 * t + 0.42 * smooth(0.55, 1.0, t).powi(2));
    c.mat = ROCK;
    let prof: Vec<(f32, f32, C3)> = [0.0f32, 0.35, 0.65, 0.85, 1.0].iter().map(|t| (bell(*t), t * b, cool(col, 0.52 + 0.10 * t))).collect();
    round(&mut c, &prof, seg, ROCK, STONE_M, seed);
    wear(&mut c, 0, r);
    if lod < 2 {
        ring(&mut c, r * 0.98, r * 0.12, -h * 0.015, h * 0.06, SMOOTH, col, seg, lod);
        for (row, (y, tall, n)) in [(0.05f32, 0.43f32, 8usize), (0.08, 0.72, 8)].into_iter().enumerate() {
            for k in 0..n {
                let j = hashf(seed as i32, (row * 20 + k) as i32, 401);
                // here and there one has broken off
                if j > 0.95 { continue; }
                let a = (k as f32 + row as f32 * 0.5) / n as f32 * TAU;
                let d = [a.cos(), 0., a.sin()];
                let rr = r * (1.0 + 0.03 * (1 - row) as f32) + if row == 0 { r * 0.07 } else { 0.0 };
                acanthus(&mut c, add(mul(d, rr), [0., y * h, 0.]), d, tall * h * (0.95 + 0.08 * j), r * if row == 0 { 0.80 } else { 0.80 }, if row == 0 { 0.10 } else { 0.13 }, 2.3, mul(col, 0.94 + 0.10 * j), lod);
            }
        }
        // paired scrolls carry the corners
        for k in 0..4 {
            let a = PI * 0.25 + k as f32 * PI * 0.5;
            for e in [-1.0f32, 1.0] {
                let d = [(a + e * 0.05).cos(), 0., (a + e * 0.05).sin()];
                let s = [-a.sin() * e, 0., a.cos() * e];
                let n = if lod == 0 { 26 } else { 9 };
                let pts: Vec<(V3, f32)> = (0..=n).map(|q| {
                    let t = q as f32 / n as f32;
                    let (x, y) = if t < 0.4 { let u = t / 0.4; (r * mix(1.02, 1.62, u * u), h * mix(0.42, 0.77, u)) } else { let u = (t - 0.4) / 0.6; let g = PI * 0.5 - u * 7.2; let q = h * mix(0.12, 0.02, u); (r * 1.62 + g.cos() * q, h * 0.77 - h * 0.12 + g.sin() * q) };
                    (add(add(mul(d, x), mul(s, r * mix(0.30, 0.05, (t * 2.0).min(1.0)))), [0., y, 0.]), r * mix(0.12, 0.06, t))
                }).collect();
                c.mat = PLAIN;
                let b = c.col.len();
                c.tube(&pts, if lod == 0 { 8 } else { 4 }, mul(col, 1.02), 0.0, 1);
                for i in b..c.col.len() { let k = 0.66 + 0.42 * (c.nrm[i][1] * 0.5 + 0.5); for q in 0..3 { c.col[i][q] *= k; } }
            }
        }
    }
    // slab with hollow sides and cut corners
    let hw = r * 1.62;
    let edge = |s: f32, f: f32| { let q = s * 2.0 - 1.0; hw * f * (1.0 - 0.13 * (1.0 - q * q)) };
    let nu = [6, 3, 1][lod as usize];
    for k in 0..4 {
        let a = k as f32 * PI * 0.5;
        let (d, s) = ([a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
        let v = carve_v(EGGS, slab * 0.62);
        for (y0, y1, f0, f1, strip) in [(b, b + slab * 0.62, 0.90f32, 0.98f32, EGGS), (b + slab * 0.62, h, 1.03, 1.03, SMOOTH)] {
            c.mat = CARVED;
            sheet(&mut c, nu, 1, |p, t| { let q = p * 2.0 - 1.0; let f = mix(f0, f1, t); Vert { p: add(add(mul(d, edge(p, f)), mul(s, q * hw * f * 0.97)), [0., mix(y0, y1, t), 0.]), n: norm(add(d, add(mul(s, q * 0.25), [0., if strip == EGGS { -0.35 } else { 0.1 }, 0.]))), uv: [mix(STRIPS[strip].0, STRIPS[strip].1, t), p * hw * 2.0 * v], c: cool(col, if strip == EGGS { 0.86 } else { 1.05 }) } });
        }
        // the cut corner itself
        c.mat = ROCK;
        for (y0, y1, f0, f1, k) in [(b, b + slab * 0.62, 0.90f32, 0.98f32, 0.8f32), (b + slab * 0.62, h, 1.03, 1.03, 1.05)] {
            let q = |f: f32, e: usize, y: f32| { let (u, w) = if e == 0 { (d, s) } else { (s, d) }; add(add(mul(u, hw * f), mul(w, hw * f * 0.97)), [0., y, 0.]) };
            plate(&mut c, [q(f0, 0, y0), q(f0, 1, y0), q(f1, 1, y1), q(f1, 0, y1)], norm(add(d, s)), [[0.; 2]; 4], [cool(col, k); 4]);
        }
        // top and the underside of the lip
        for (y, f, up, k) in [(h, 1.03f32, 1.0f32, 1.06f32), (b + slab * 0.62, 1.03, -1.0, 0.5), (b, 0.90, -1.0, 0.45)] {
            if lod > 0 && up < 0.0 && f < 1.0 { continue; }
            let i = c.v([0., y, 0.], [0., up, 0.], [0.; 2], G0, cool(col, k));
            for q in 0..=nu { let p = q as f32 / nu as f32; c.v(add(add(mul(d, edge(p, f)), mul(s, (p * 2.0 - 1.0) * hw * f * 0.97)), [0., y, 0.]), [0., up, 0.], [0.; 2], G0, cool(col, k)); }
            c.v(add(add(mul(s, hw * f), mul(d, hw * f * 0.97)), [0., y, 0.]), [0., up, 0.], [0.; 2], G0, cool(col, k));
            for q in 0..=nu as u32 { face(&mut c, i, i + 1 + q, i + 2 + q); }
        }
    }
    m.add(&c, Xf::at(o));
}
/// Column of the old people: stepped foot, eight-sided shaft with three carved registers between worn plain ones,
/// sculpted capital. `h` is the full height, `r` the radius of the shaft; the foot and the slab are 3.3 r wide.
pub fn column(m: &mut Mesh, o: V3, h: f32, r: f32, col: C3, lod: u8, seed: u32) {
    let mut c = Mesh::default();
    let seg = [24, 12, 8][lod as usize];
    c.mat = ROCK;
    block(&mut c, Xf::at([0., 0., 0.]), [r * 3.3, r * 0.42, r * 3.3], r * 0.07, 0.02, cool(col, 0.80), lod, seed * 9 + 1);
    let foot = r * 1.12;
    let f = r * 0.42;
    let prof: Vec<(f32, f32, C3)> = [(1.52f32, 0.0f32, 0.62f32), (1.58, 0.10, 0.80), (1.56, 0.22, 0.95), (1.46, 0.30, 1.0), (1.30, 0.34, 0.66), (1.24, 0.42, 0.62), (1.30, 0.50, 0.90), (1.36, 0.58, 1.0), (1.30, 0.66, 1.02), (1.10, 0.70, 0.75)].iter().enumerate().filter(|(k, _)| lod < 2 || k % 3 == 0).map(|(_, p)| (p.0 * r, f + p.1 * r, cool(col, p.2 * 0.87))).collect();
    round(&mut c, &prof, seg, ROCK, STONE_M, seed);
    let cap = r * 1.95;
    let (y0, y1) = (foot, h - cap);
    let taper = |y: f32| r * (1.0 - 0.09 * smooth(0.0, 1.0, (y - y0) / (y1 - y0)));
    {
        // plain, carved, plain, carved ... shares of the shaft
        let share: &[f32] = &[0.13, 0.20, 0.09, 0.20, 0.09, 0.20, 0.09];
        let mut y = y0;
        for (k, s) in share.iter().enumerate() {
            let yy = y + s * (y1 - y0);
            let carved = k % 2 == 1;
            for e in 0..8 {
                let j = hashf(seed as i32 * 3 + e, k as i32, 402);
                let a = e as f32 * PI * 0.25;
                let (d, t) = ([a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
                let tone = mul(col, 0.92 + 0.14 * j);
                let strip = if carved && lod < 2 { VINE } else { SMOOTH };
                c.mat = CARVED;
                let hw = |y: f32| taper(y) * 0.93 * 0.4142;
                let inset = if carved && lod < 2 { 0.955 } else { 1.0 };
                let vm = carve_v(strip, hw(y) * 2.0 * 0.8);
                sheet(&mut c, if lod == 0 { 2 } else { 1 }, 1, |p, q| {
                    let yh = mix(y, yy, q);
                    let x = p * 2.0 - 1.0;
                    Vert { p: add(add(mul(d, taper(yh) * 0.93 * inset), mul(t, x * hw(yh))), [0., yh, 0.]), n: norm(add(d, mul(t, x * 0.12))), uv: [mix(STRIPS[strip].0, STRIPS[strip].1, p), (yh - y) * vm + j * 5.0], c: cool(tone, if !carved { 0.98 } else if lod < 2 { 0.94 } else { 0.70 }) }
                });
                // far off the shaft is its three dark bands
                if lod > 1 { continue; }
                // slender shaft on every edge
                let a = a + PI * 0.125;
                let g = [a.cos(), 0., a.sin()];
                let gs = [-a.sin(), 0., a.cos()];
                let rr = r * if carved { 0.105 } else { 0.085 };
                c.mat = CARVED;
                sheet(&mut c, if lod == 0 { 4 } else { 2 }, 1, |p, q| { let yh = mix(y, yy, q); let b = (p - 0.5) * 3.4; let n = add(mul(g, b.cos()), mul(gs, b.sin())); Vert { p: add(add(mul(g, taper(yh) * 0.945), mul(n, rr)), [0., yh, 0.]), n, uv: [mix(STRIPS[SMOOTH].0, STRIPS[SMOOTH].1, p), yh * 0.45 + j * 3.0], c: cool(tone, 0.80 + 0.28 * b.cos()) } });
            }
            if lod < 2 && k + 1 < share.len() { let w = r * 0.20; ring(&mut c, taper(yy) * 0.97, r * 0.13, yy - w * 0.5, yy + w * 0.5, if k % 2 == 0 { PLAIT } else { EGGS }, col, seg, lod); }
            y = yy;
        }
    }
    capital(&mut c, [0., y1, 0.], r * 0.92, cap, col, if h > 20.0 { lod.max(1) } else { lod }, seed);
    m.add(&c, Xf::at(o));
}
/// Pointed arch between two springing points: `orders` stepped rings, the outer ones wider, on both faces.
/// `rise` above the springing, `thick` through the wall, `ring` radial depth of each order.
pub fn arch(m: &mut Mesh, a: V3, b: V3, rise: f32, thick: f32, ringw: f32, orders: usize, col: C3, lod: u8, seed: u32) {
    let u = norm([b[0] - a[0], 0., b[2] - a[2]]);
    let z = cross(u, [0., 1., 0.]);
    let half = { let d = sub(b, a); (d[0] * d[0] + d[2] * d[2]).sqrt() * 0.5 };
    let c = lerp(a, b, 0.5);
    let n = [22usize, 12, 6][lod as usize];
    // curve of the innermost edge, and the direction away from the opening
    let pt = |t: f32| { let x = (t * 2.0 - 1.0).clamp(-1.0, 1.0); [x * half, rise * ogive(x)] };
    // evenly spaced along the curve, not along the span
    let knots: Vec<f32> = { let q = 200; let mut l = vec![0.0f32]; for i in 0..q { let (p, r) = (pt(i as f32 / q as f32), pt((i + 1) as f32 / q as f32)); l.push(l[i] + (r[0] - p[0]).hypot(r[1] - p[1])); } let tot = l[q]; (0..=n).map(|k| { let w = tot * k as f32 / n as f32; let i = l.iter().position(|v| *v >= w - 1e-4).unwrap_or(q).max(1); (i as f32 - 1.0 + (w - l[i - 1]) / (l[i] - l[i - 1]).max(1e-6)) / q as f32 }).collect() };
    let nrm = |t: f32| { let (p, r) = (pt((t - 0.01).max(0.0)), pt((t + 0.01).min(1.0))); let d = [r[0] - p[0], r[1] - p[1]]; let l = d[0].hypot(d[1]); if (t - 0.5).abs() < 0.012 { [0.0, 1.0] } else { [-d[1] / l, d[0] / l] } };
    let len = half * 2.0 * 1.2;
    let at = |t: f32, rho: f32, s: f32| { let (p, q) = (pt(t), nrm(t)); add(c, add(add(mul(u, p[0] + q[0] * rho), [0., p[1] + q[1] * rho, 0.]), mul(z, s))) };
    let dir = |t: f32, dr: f32, ds: f32| { let q = nrm(t); norm(add(add(mul(u, q[0] * dr), [0., q[1] * dr, 0.]), mul(z, ds))) };
    let was = m.mat;
    let deep = |k: usize| thick * 0.5 * mix(0.56, 1.0, if orders > 1 { k as f32 / (orders - 1) as f32 } else { 1.0 });
    for i in 0..n {
        let (t0, t1) = (knots[i], knots[i + 1]);
        let j = hashf(seed as i32, i as i32, 403);
        // each voussoir has its own tone and sits a hair in or out
        let tone = mul(col, 0.90 + 0.18 * j);
        let slip = if lod == 0 { (j - 0.5) * 0.035 } else { 0.0 };
        let band = |m: &mut Mesh, r0: f32, s0: f32, r1: f32, s1: f32, dr: f32, ds: f32, k: usize, mat: u8, sh: [f32; 2]| {
            let w = (r1 - r0).hypot(s1 - s0);
            let v = carve_v(k, w) * len;
            m.mat = mat;
            let (x0, x1) = STRIPS[k];
            plate(m, [at(t0, r0 + slip, s0), at(t1, r0 + slip, s0), at(t1, r1 + slip, s1), at(t0, r1 + slip, s1)], dir((t0 + t1) * 0.5, dr, ds), [[x0, t0 * v], [x0, t1 * v], [x1, t1 * v], [x1, t0 * v]], [cool(tone, sh[0]), cool(tone, sh[0]), cool(tone, sh[1]), cool(tone, sh[1])]);
        };
        // soffit
        let d0 = deep(0);
        band(m, 0.0, -d0, 0.0, d0, -1.0, 0.0, VINE, CARVED, [0.66, 0.66]);
        for k in 0..orders {
            let (r0, r1) = (ringw * k as f32, ringw * (k + 1) as f32);
            let d = deep(k);
            for e in [-1.0f32, 1.0] {
                let roll = ringw * 0.24;
                // rounded edge, then the carved face
                if lod < 2 {
                    band(m, r0 + roll * 0.05, e * d, r0 + roll * 0.30, e * (d + roll * 0.55), -0.75, e * 0.65, SMOOTH, CARVED, [0.70, 0.95]);
                    band(m, r0 + roll * 0.30, e * (d + roll * 0.55), r0 + roll, e * (d + roll * 0.55), 0.0, e, SMOOTH, CARVED, [0.98, 1.08]);
                    band(m, r0 + roll, e * (d + roll * 0.55), r0 + roll * 1.1, e * d, 0.8, e * 0.4, SMOOTH, CARVED, [0.75, 0.55]);
                }
                let strip = [EGGS, VINE, PLAIT, SMOOTH][k % 4];
                let r = if lod < 2 { r0 + roll * 1.1 } else { r0 };
                band(m, r, e * d, r1, e * d, 0.0, e, strip, CARVED, [0.80, 1.0]);
                if k + 1 < orders { band(m, r1, e * d, r1, e * deep(k + 1), -1.0, 0.0, SMOOTH, CARVED, [0.50, 0.66]); }
            }
        }
        let (rr, d) = (ringw * orders as f32, deep(orders - 1));
        band(m, rr, -d, rr, d, 1.0, 0.0, SMOOTH, CARVED, [1.02, 1.02]);
    }
    // keystone with the star of the old people
    if lod < 2 {
        let top = ringw * orders as f32;
        for e in [-1.0f32, 1.0] {
            m.mat = ROCK;
            let o = add(c, add([0., rise + ringw * 0.35, 0.], mul(z, e * thick * 0.5)));
            block(m, Xf { x: mul(u, 1.0), y: [0., 1., 0.], z: mul(z, 1.0), o }, [ringw * 1.45, top - ringw * 0.10, ringw * 0.42], ringw * 0.09, 0.01, mul(col, 1.04), lod, seed + 71);
            star(m, add(o, add([0., top * 0.5, 0.], mul(z, e * ringw * 0.21))), mul(z, e), ringw * 0.52, ringw * 0.11, mul(col, 1.02));
        }
    }
    m.mat = was;
}
/// The worn eight-pointed star, cut in relief: `n` away from the wall, radius `r`, `d` high.
pub fn star(m: &mut Mesh, c: V3, n: V3, r: f32, d: f32, col: C3) {
    let up = if n[1].abs() > 0.9 { [0., 0., 1.] } else { [0., 1., 0.] };
    let x = norm(cross(up, n));
    let y = cross(n, x);
    let was = m.mat;
    m.mat = ROCK;
    let p = |k: usize| { let a = k as f32 / 16.0 * TAU; let q = if k == 6 || k == 12 { 0.80 } else { 1.0 } * (if k % 2 == 0 { if k % 4 == 0 { r } else { r * 0.80 } } else { r * 0.42 }); add(c, add(mul(x, a.sin() * q), mul(y, a.cos() * q))) };
    let mid = add(c, mul(n, d));
    for k in 0..16 {
        let (a, b) = (p(k), p(k + 1));
        let mut nn = norm(cross(sub(b, a), sub(mid, a)));
        if dot(nn, n) < 0.0 { nn = mul(nn, -1.0); }
        let i = m.pos.len() as u32;
        for (q, s) in [(a, 0.72f32), (b, 0.72), (mid, 1.12)] { m.v(q, nn, [0.; 2], G0, cool(col, s)); }
        face(m, i, i + 1, i + 2);
    }
    // sunk ring around it
    m.mat = CARVED;
    let seg = 32;
    for k in 0..seg {
        let q = |k: usize, f: f32, h: f32| { let a = k as f32 / seg as f32 * TAU; add(c, add(add(mul(x, a.sin() * r * f), mul(y, a.cos() * r * f)), mul(n, h * d))) };
        let v = |k: usize| k as f32 / 32.0 * 3.0;
        let s = STRIPS[PLAIT];
        plate(m, [q(k, 1.06, 0.1), q(k + 1, 1.06, 0.1), q(k + 1, 1.36, 0.1), q(k, 1.36, 0.1)], n, [[s.0, v(k)], [s.0, v(k + 1)], [s.1, v(k + 1)], [s.1, v(k)]], [mul(col, 0.95); 4]);
    }
    m.mat = was;
}

/// Breaks a column off at `cut`: ragged top, everything above gone.
fn snap(c: &Mesh, r: f32, cut: f32, col: C3, seed: u32) -> Mesh {
    let lip = |x: f32, z: f32| { let a = z.atan2(x); cut + r * (0.45 * (a + seed as f32).sin() + 0.28 * (a * 3.0 + seed as f32 * 2.0).sin() + 0.12 * (a * 7.0).sin()) };
    let mut m = Mesh::default();
    for t in c.idx.chunks(3) {
        if t.iter().all(|i| { let p = c.pos[*i as usize]; p[1] > lip(p[0], p[2]) }) { continue; }
        for i in t {
            let i = *i as usize;
            let mut p = c.pos[i];
            p[1] = p[1].min(lip(p[0], p[2]));
            m.pos.push(p); m.nrm.push(c.nrm[i]); m.uv.push(c.uv[i]); m.uv2.push(c.uv2[i]); m.col.push(c.col[i]);
            m.idx.push(m.pos.len() as u32 - 1);
        }
    }
    // broken face, hollow in the middle
    m.mat = ROCK;
    let n = 16u32;
    let i = m.v([r * 0.1, cut - r * 0.35, 0.], [0., 1., 0.], [0.; 2], G0, cool(col, 0.62));
    for k in 0..=n { let a = k as f32 / n as f32 * TAU; let (x, z) = (a.cos() * r * 0.97, a.sin() * r * 0.97); m.v([x, lip(x, z), z], norm([-a.cos() * 0.4, 1.0, -a.sin() * 0.4]), [0.; 2], G0, cool(col, 1.02)); if k > 0 { face(&mut m, i, i + k, i + k + 1); } }
    m
}
/// Tall hooded guardian leaning on a sword, carved from one block. `keep` share of the height that still stands.
pub fn guardian(m: &mut Mesh, x: Xf, h: f32, keep: f32, col: C3, lod: u8, seed: u32) {
    let mut c = Mesh::default();
    c.mat = CARVED;
    let (nu, nv) = [(36usize, 20usize), (18, 10), (9, 5)][lod as usize];
    // half width, half depth, how far forward, along the height
    let knots: [(f32, f32, f32, f32); 11] = [(0.0, 0.205, 0.175, 0.0), (0.10, 0.190, 0.160, 0.0), (0.35, 0.155, 0.125, 0.0), (0.56, 0.140, 0.105, 0.0), (0.70, 0.165, 0.105, 0.0), (0.785, 0.172, 0.095, 0.004), (0.825, 0.120, 0.080, 0.012), (0.850, 0.074, 0.072, 0.022), (0.900, 0.072, 0.080, 0.030), (0.955, 0.056, 0.066, 0.022), (1.0, 0.006, 0.012, -0.010)];
    let sec = |t: f32| { let k = (0..10).find(|k| t <= knots[k + 1].0).unwrap_or(9); let (a, b) = (knots[k], knots[k + 1]); let u = smooth(0.0, 1.0, (t - a.0) / (b.0 - a.0)); (mix(a.1, b.1, u), mix(a.2, b.2, u), mix(a.3, b.3, u)) };
    let f = |u: f32, v: f32| {
        let a = u * TAU;
        let (w, d, o) = sec(v);
        // folds hang from the shoulders and deepen towards the hem
        let deep = 0.13 * (1.0 - smooth(0.45, 0.78, v)) + 0.02;
        let k = 1.0 + deep * ((a * 9.0 + 1.3 * (v * 4.0 + seed as f32).sin()).sin() * 0.7 + (a * 4.0 + 2.0).sin() * 0.4);
        [a.sin() * w * k * h, v * h, (a.cos() * d * k + o) * h]
    };
    let e = 0.012;
    sheet(&mut c, nu, nv, |u, v| {
        let v = v * keep;
        let (p, q) = (sub(f(u + e, v), f(u - e, v)), sub(f(u, (v + e).min(1.0)), f(u, (v - e).max(0.0))));
        let mut n = norm(cross(p, q));
        let a = u * TAU;
        if dot(n, [a.sin(), 0.2, a.cos()]) < 0.0 { n = mul(n, -1.0); }
        let fold = (a * 9.0 + 1.3 * (v * 4.0 + seed as f32).sin()).sin();
        Vert { p: f(u, v), n, uv: worn((u - 0.5).abs() * h * 1.1, v * h), c: cool(col, 0.80 + 0.20 * fold * (1.0 - smooth(0.5, 0.8, v)) + 0.16 * v) }
    });
    let q = |x: f32, y: f32, z: f32| [x * h, y * h, z * h];
    if keep > 0.95 {
        // deep shade under the hood, inside a heavy pointed rim
        c.mat = PLAIN;
        let n = 16;
        let rim = |k: i32, f: f32, z: f32| { let a = k as f32 / n as f32 * TAU; let y = a.cos(); q(a.sin() * 0.042 * f * (1.0 - 0.35 * y.max(0.0)), 0.886 + (if y > 0.0 { 0.062 } else { 0.046 }) * y * f, z + 0.010 * (1.0 - y * y) - 0.030 * y.max(0.0)) };
        let i = c.v(q(0., 0.888, 0.121), [0., 0., 1.], [0.; 2], G0, cool(col, 0.05));
        for k in 0..=n { c.v(rim(k, 1.0, 0.116), [0., -0.2, 1.], [0.; 2], G0, cool(col, 0.13)); if k > 0 { face(&mut c, i, i + k as u32, i + k as u32 + 1); } }
        if lod < 2 { let b = c.pos.len(); let p: Vec<(V3, f32)> = (0..=n).map(|k| (rim(k, 1.16, 0.110), 0.0150 * h)).collect(); c.tube(&p, if lod == 0 { 7 } else { 4 }, cool(col, 0.98), 0.0, 1); wear(&mut c, b, h * 0.2); }
    }
    if keep > 0.70 {
        // sleeves meet over the hilt
        let b0 = c.pos.len();
        for s in [-1.0f32, 1.0] { limb(&mut c, &[(q(s * 0.140, 0.765, 0.0), 0.050 * h), (q(s * 0.172, 0.66, 0.055), 0.055 * h), (q(s * 0.120, 0.585, 0.130), 0.058 * h), (q(s * 0.040, 0.570, 0.170), 0.046 * h)], if lod == 0 { 9 } else { 5 }, cool(col, 0.92), 0.10, ROCK, STONE_M, seed); }
        wear(&mut c, b0, h * 0.2);
        c.blob(q(0., 0.572, 0.178), [0.044 * h, 0.030 * h, 0.030 * h], if lod == 0 { 10 } else { 5 }, cool(col, 1.04), 0.15, seed);
    }
    if keep > 0.5 {
        c.mat = ROCK;
        block(&mut c, Xf::at(q(0., 0.0, 0.185)), [0.052 * h, 0.50 * h, 0.018 * h], 0.012 * h, 0.0, cool(col, 0.98), lod, seed + 2);
        block(&mut c, Xf::at(q(0., 0.50, 0.185)), [0.200 * h, 0.024 * h, 0.030 * h], 0.007 * h, 0.0, cool(col, 1.04), lod, seed + 3);
        if lod < 2 { star(&mut c, q(0., 0.512, 0.203), [0., 0., 1.], 0.022 * h, 0.006 * h, col); }
    }
    if keep <= 0.95 {
        let (w, d, o) = sec(keep);
        let i = c.v([0., (keep - 0.02) * h, o * h], [0., 1., 0.], [0.; 2], G0, cool(col, 0.7));
        for k in 0..=12u32 { let a = k as f32 / 12.0 * TAU; c.v([a.sin() * w * h, (keep + 0.012 * (a * 3.0).sin()) * h, (a.cos() * d + o) * h], [0., 1., 0.1], [0.; 2], G0, cool(col, 1.05)); if k > 0 { face(&mut c, i, i + k, i + k + 1); } }
    }
    m.add(&c, x);
}
/// Garden urn, lathe-turned and carved. `r` widest radius.
pub fn urn(m: &mut Mesh, o: V3, r: f32, col: C3, lod: u8) {
    let mut c = Mesh::default();
    let seg = [20, 10, 6][lod as usize];
    let p: &[(f32, f32, f32)] = &[(0.52, 0.0, 0.70), (0.55, 0.10, 0.95), (0.40, 0.16, 0.75), (0.30, 0.34, 0.60), (0.42, 0.46, 0.80), (0.74, 0.68, 0.88), (0.95, 1.00, 0.96), (1.0, 1.28, 1.0), (0.96, 1.52, 1.02), (0.78, 1.74, 0.92), (0.60, 1.86, 0.70), (0.62, 1.98, 0.85), (0.80, 2.10, 1.05), (0.82, 2.16, 1.10), (0.66, 2.14, 0.7), (0.5, 1.98, 0.35), (0.0, 1.94, 0.25)];
    let prof: Vec<(f32, f32, C3)> = p.iter().enumerate().filter(|(k, _)| lod == 0 || k % 2 == 0).map(|(_, q)| (q.0 * r, q.1 * r, cool(col, q.2))).collect();
    round(&mut c, &prof, seg, ROCK, STONE_M, 1);
    wear(&mut c, 0, r);
    if lod < 2 { ring(&mut c, r * 0.985, r * 0.045, r * 1.12, r * 1.50, PLAIT, col, seg, lod); ring(&mut c, r * 0.56, r * 0.04, r * 1.84, r * 1.98, EGGS, col, seg, 1); }
    m.add(&c, Xf::at(o));
}
/// Root or old vine: crawls through `pts`, thinning to a point.
pub fn root(m: &mut Mesh, pts: &[V3], r: f32, col: C3, lod: u8, seed: u32) {
    let n = pts.len() - 1;
    let k = [4usize, 2, 1][lod as usize];
    let at = |i: i32| pts[i.clamp(0, n as i32) as usize];
    let mut p = vec![];
    for i in 0..n * k + 1 {
        let t = i as f32 / k as f32;
        let (j, f) = (t.floor() as i32, t.fract());
        let (a, b, c, d) = (at(j - 1), at(j), at(j + 1), at(j + 2));
        let e = |q: usize| 0.5 * (2.0 * b[q] + (c[q] - a[q]) * f + (2.0 * a[q] - 5.0 * b[q] + 4.0 * c[q] - d[q]) * f * f + (3.0 * b[q] - a[q] - 3.0 * c[q] + d[q]) * f * f * f);
        let u = i as f32 / (n * k) as f32;
        let j = hashf(i as i32, seed as i32, 405) - 0.5;
        p.push(([e(0), e(1) + r * 0.25 * j, e(2)], r * (1.0 - u).powf(0.7).max(0.03) * (1.0 + 0.22 * j)));
    }
    limb(m, &p, [8, 5, 3][lod as usize], col, 0.25, BARK, 1.6, seed);
}
/// Curtain of hanging creepers: cords with leaves in threes, thinner towards the ends.
pub fn hanging(m: &mut Mesh, a: V3, b: V3, n: usize, long: (f32, f32), col: [C3; 2], seed: u32) {
    let mut g = Rng::new(seed * 19 + 3);
    let run = norm(sub(b, a));
    let out = norm(cross(run, [0., 1., 0.]));
    for _ in 0..n {
        let o = add(lerp(a, b, g.f()), mul(out, g.s() * 0.35));
        let l = mix(long.0, long.1, g.f() * g.f());
        let sw = [g.s() * 0.25, 0., g.s() * 0.25];
        let at = |t: f32| add(o, add(mul(sw, (t * 2.6).sin()), [0., -l * t, 0.]));
        m.with(PLAIN).tube(&[(at(0.0), 0.035), (at(0.5), 0.022), (at(1.0), 0.004)], 3, mul(col[0], 0.6), 0.0, 1);
        let k = (l / 0.40) as usize;
        for q in 0..k {
            let t = (q as f32 + g.f() * 0.6) / k as f32;
            let s = mix(1.15, 0.40, t) * g.range(0.75, 1.1);
            let d = norm(add(mul(out, if g.f() < 0.5 { 1.0 } else { -1.0 }), add(mul(run, g.s() * 0.9), [0., 0.2, 0.])));
            tuft(m, at(t), d, norm(add(d, [0., 0.5, 0.])), s, g.s() * 0.5, mul(lerp(col[0], col[1], g.f().powi(2)), g.range(0.8, 1.15)), IVY);
        }
    }
}

// ------------------------------------------------------------------ crystals

/// Six-sided crystal growing along +Y from the origin, `h` tall and `r` thick: uneven faces, bevelled edges,
/// slanting fractures, pale veins, light welling up from the root.
fn prism(m: &mut Mesh, h: f32, r: f32, lod: u8, g: &mut Rng) {
    let n = if lod == 0 { 6 } else { 5 };
    let (root, low, body, high) = (hex(0xffd2b0), hex(0xe795bd), hex(0x8f76cc), hex(0xc9b2f0));
    let shade = |t: f32| if t < 0.30 { lerp(root, low, smooth(0.0, 0.30, t)) } else if t < 0.62 { lerp(low, body, smooth(0.30, 0.62, t)) } else { lerp(body, high, smooth(0.62, 1.0, t)) };
    let glow = |t: f32| mix(2.0, 0.62, smooth(0.0, 0.55, t)) + 0.25 * smooth(0.75, 1.0, t);
    let turn = g.f() * TAU;
    // corners: angle, radius, height of the shoulder where the point begins
    let cs: Vec<(f32, f32, f32)> = (0..n).map(|k| (turn + (k as f32 + g.s() * 0.16) / n as f32 * TAU, r * g.range(0.84, 1.10), g.range(0.68, 0.86))).collect();
    let lean = g.f() * TAU;
    let apex = [lean.cos() * r * 0.42, h, lean.sin() * r * 0.42];
    let side = |k: usize, t: f32| { let c = cs[k % n]; let q = c.1 * mix(0.80, 1.0, smooth(0.0, 0.45, t)); [c.0.cos() * q, t * h, c.0.sin() * q] };
    m.mat = PLAIN;
    let poly = |m: &mut Mesh, p: &[V3], nn: V3, tone: f32, lift: f32| {
        let i = m.pos.len() as u32;
        for q in p { let t = (q[1] / h).clamp(0.0, 1.0); m.v(add(*q, mul(nn, lift)), nn, [0.; 2], [glow(t) * tone.min(1.15), 0.], mul(shade(t), tone)); }
        for q in 1..p.len() as u32 - 1 { face(m, i, i + q, i + q + 1); }
    };
    let sun = g.f() * TAU;
    for k in 0..n {
        let (a, b) = (cs[k], cs[(k + 1) % n]);
        let mid = (side(k, 0.5), side(k + 1, 0.5));
        let nn = norm([mid.0[0] + mid.1[0], 0., mid.0[2] + mid.1[2]]);
        // three groups of value round the stone, as a painter would place them
        let tone = [0.66f32, 0.90, 1.12][(((nn[2].atan2(nn[0]) - sun).cos() * 1.5 + 1.5) as usize).min(2)] * g.range(0.94, 1.06);
        let e = if lod == 0 { 0.075 } else { 0.0 };
        let on = |t: f32, u: f32| lerp(side(k, t), side(k + 1, t), mix(e, 1.0 - e, u));
        let (ta, tb) = (mix(a.2, b.2, e), mix(b.2, a.2, e));
        if lod == 0 {
            // two slanting fractures cut the face into planes of their own tone
            let c1 = (g.range(0.12, 0.34), g.range(0.12, 0.34));
            let c2 = (g.range(0.40, 0.62), g.range(0.40, 0.62));
            let w = 0.010;
            for (lo, hi, q) in [((-0.06, -0.06), c1, 1.0f32), ((c1.0 + w, c1.1 + w), c2, g.range(0.80, 1.16)), ((c2.0 + w, c2.1 + w), (ta, tb), g.range(0.88, 1.10))] { poly(m, &[on(lo.0, 0.), on(lo.1, 1.), on(hi.1, 1.), on(hi.0, 0.)], nn, tone * q, 0.0); }
            for (c, k) in [(c1, 1.16), (c2, 1.34)] { poly(m, &[on(c.0, 0.), on(c.1, 1.), on(c.1 + w, 1.), on(c.0 + w, 0.)], nn, k, 0.0); }
            // vein: a sliver of light inside
            if g.f() < 0.65 { let (u, t, l) = (g.range(0.2, 0.75), g.range(0.10, 0.40), g.range(0.18, 0.34)); poly(m, &[on(t, u), on(t + l * 0.4, u + 0.10), on(t + l, u + 0.04), on(t + l * 0.5, u - 0.03)], nn, 1.30, r * 0.03); }
        } else { poly(m, &[on(-0.06, 0.), on(-0.06, 1.), on(tb, 1.), on(ta, 0.)], nn, tone, 0.0); }
        // facet of the point
        let (p, q) = (on(ta, 0.), on(tb, 1.));
        let mut fn_ = norm(cross(sub(q, p), sub(apex, p)));
        if fn_[1] < 0.0 { fn_ = mul(fn_, -1.0); }
        let tip = |u: f32| lerp(apex, lerp(p, q, u), 0.05);
        if lod == 0 { poly(m, &[p, q, tip(1.0), tip(0.0)], fn_, tone * 1.16, 0.0); } else { poly(m, &[p, q, apex], fn_, tone * 1.16, 0.0); }
        if lod == 0 {
            // worn, bright arris between this face and the next
            let next = |t: f32| lerp(side(k + 1, t), side(k + 2, t), e);
            let c = cs[(k + 2) % n];
            let tn = mix(b.2, c.2, e);
            let en = norm([side(k + 1, 0.5)[0], 0.1, side(k + 1, 0.5)[2]]);
            poly(m, &[on(-0.06, 1.), next(-0.06), next(0.5), on(0.5, 1.)], en, 1.24, 0.0);
            poly(m, &[on(0.5, 1.), next(0.5), next(tn), on(tb, 1.)], en, 1.24, 0.0);
            poly(m, &[on(tb, 1.), next(tn), apex], norm(add(en, [0., 0.8, 0.])), 1.34, 0.0);
        }
    }
}
/// Fan of 5 to 9 great points round one that leads, over a crust of small ones. The leader is 10 m tall.
pub fn cluster(seed: u32, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let mut g = Rng::new(610 + seed * 7);
    let n = [7, 5, 9, 6][seed as usize % 4];
    let put = |m: &mut Mesh, o: V3, d: V3, h: f32, r: f32, lod: u8, s: u32| { let mut c = Mesh::default(); prism(&mut c, h, r, lod, &mut Rng::new(seed * 90 + s)); m.add(&c, Xf::along(o, d, [1.; 3])); };
    let first = g.range(0.06, 0.20) * if g.f() < 0.5 { 1.0 } else { -1.0 };
    for k in 0..n {
        // spread like fingers, shorter and thinner towards the sides
        let side = if k % 2 == 0 { 1.0f32 } else { -1.0 };
        let q = ((k + 1) / 2) as f32 / (n / 2) as f32;
        let a = if k == 0 { first } else { first + side * (0.22 + 0.80 * q.powf(0.9)) + g.s() * 0.07 };
        let h = if k == 0 { 10.0 } else { 10.0 * mix(0.74, 0.26, q) * g.range(0.85, 1.12) };
        let r = h * if k == 0 { 0.118 } else { g.range(0.125, 0.165) };
        let z = g.s() * 0.28;
        put(&mut m, [a.sin() * 1.1, -0.5, z * 2.2], norm([a.sin(), a.cos(), z]), h, r, lod, k as u32);
    }
    let crust = if lod == 0 { 16 } else { 5 };
    for k in 0..crust {
        let a = k as f32 / crust as f32 * TAU + g.f() * 0.5;
        let d = g.range(0.9, 2.0);
        let h = g.range(0.7, 2.1);
        put(&mut m, [a.cos() * d * 1.2, -0.25, a.sin() * d * 0.8], norm([a.cos() * g.range(0.4, 1.0), 1.0, a.sin() * g.range(0.4, 1.0)]), h, h * g.range(0.13, 0.19), 1, 40 + k as u32);
    }
    m
}
/// Broken rock the crystals push out of.
pub fn matrix_rock(seed: u32, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    m.mat = ROCK;
    let mut g = Rng::new(830 + seed);
    let c = hex(0x6a6072);
    for k in 0..if lod == 0 { 7 } else { 3 } {
        let a = k as f32 * 2.4 + g.f() * 0.6;
        let d = if k == 0 { 0.0 } else { g.range(1.5, 2.7) };
        let s = if k == 0 { [2.7, 1.0, 1.9] } else { let q = g.range(0.55, 1.15); [q * 1.4, q, q * 1.1] };
        let mut b = Mesh::default();
        b.mat = ROCK;
        b.blob([0.; 3], s, if lod == 0 { 14 } else { 7 }, c, 0.75, seed * 20 + k as u32);
        for p in &mut b.pos { for q in 0..5 { let t = q as f32 * 1.31 + seed as f32 + k as f32; let n = norm([t.cos(), 0.15 + 0.6 * (q % 2) as f32, t.sin()]); let e = dot(*p, n) - 0.70 * (s[0] * n[0].abs() + s[1] * n[1].abs() + s[2] * n[2].abs()) * 0.8; if e > 0.0 { *p = sub(*p, mul(n, e * 0.85)); } } }
        b.resmooth();
        for i in 0..b.pos.len() { let k = 0.55 + 0.55 * smooth(-0.3, 0.9, b.pos[i][1] / s[1]); let t = cool(c, k); for q in 0..3 { b.col[i][q] = t[q]; } }
        m.add(&b, Xf::yaw([a.cos() * d * 1.15, -0.15, a.sin() * d * 0.85], g.f() * TAU, [1.; 3]));
    }
    m
}

// ------------------------------------------------------------------ the stair of the crystal vale

pub struct Vale {
    pub near: Mesh, pub far: Mesh, pub boxes: Vec<crate::walk::Bx>,
    /// kind, place (local), yaw, size
    pub crystals: Vec<(usize, V3, f32, f32)>,
}
const RUN: f32 = 0.575;
const RISE: f32 = 0.31;
pub const TREADS: usize = 68;
/// Great stair between columns that vanish overhead; climbs along -Z from the origin. `ground` gives the
/// height of the land in the same frame.
pub fn vale(ground: &dyn Fn(f32, f32) -> f32) -> Vale {
    let bx = |c: V3, s: V3| crate::walk::Bx::span([c[0] - s[0] * 0.5, c[1], c[2] - s[2] * 0.5], [c[0] + s[0] * 0.5, c[1] + s[1], c[2] + s[2] * 0.5]);
    let mut boxes = vec![];
    for k in 0..34 { let t = k as f32; boxes.push(bx([0., t * 0.62 - 3.0, -t * 1.15 - 0.3], [15.0, 3.6, 0.6])); boxes.push(bx([0., t * 0.62 - 3.31, -t * 1.15 + 0.3], [15.0, 3.6, 0.6])); }
    let s = hex(0x7a7288);
    let line = |z: f32| ((-z + 0.6) * RISE / RUN).clamp(0.0, TREADS as f32 * RISE);
    let (top, back) = (TREADS as f32 * RISE - 0.02, -(TREADS as f32) * RUN + 0.6);
    let build = |lod: u8| -> Mesh {
        let mut m = Mesh::default();
        let mut g = Rng::new(63);
        // treads: hollowed where feet went, chipped at the edges
        let nu = [14usize, 4, 1][lod as usize];
        for k in 0..TREADS {
            let (y, z) = ((k + 1) as f32 * RISE - 0.02, 0.6 - k as f32 * RUN);
            let j = |q: i32| hashf(k as i32, q, 411);
            let (x0, x1) = (-7.6 + 0.35 * j(1), 7.6 - 0.35 * j(2));
            let sink = |x: f32| 0.055 * (-(x - 0.8 * (k as f32 * 0.13).sin()).powi(2) / 7.0).exp() + 0.05 * smooth(0.80, 0.97, hashf((x * 2.0) as i32, k as i32, 412));
            let tone = 0.86 + 0.22 * j(3);
            m.mat = ROCK;
            for (a, b) in [((RISE, 0.0f32), (0.05f32, 0.0f32)), ((0.05, 0.0), (0.0, -0.09)), ((0.0, -0.09), (0.0, -RUN - 0.04))] {
                let flat = a.0 == b.0;
                sheet(&mut m, nu, 1, |u, v| {
                    let x = mix(x0, x1, u);
                    let q = lerp([a.0, a.1, 0.], [b.0, b.1, 0.], v);
                    let d = sink(x) * (1.0 - smooth(0.10, 0.45, -q[1]) * 0.6);
                    let wear = (-(x * x) / 14.0).exp();
                    let c = cool(s, tone * if flat { mix(1.02, 1.24, wear) * if v > 0.5 { 0.66 } else { 1.0 } } else if a.0 > 0.1 { mix(0.40, 0.62, v) } else { mix(1.0, 1.28, wear) });
                    Vert { p: [x, y - q[0] - if q[0] < 0.2 { d } else { 0.0 }, z + q[1] - d * 0.6], n: if flat { norm([0., 1., 0.12]) } else if a.0 > 0.1 { [0., 0., 1.] } else { norm([0., 0.9, 0.7]) }, uv: [0.; 2], c }
                });
                if lod > 1 && !flat { continue; }
            }
        }
        // flanks with blind arches, and a coping of long stones, some of them gone
        for e in [-1.0f32, 1.0] {
            let n = 17;
            m.mat = STONES;
            for k in 0..n {
                let (z0, z1) = (mix(1.0, back, k as f32 / n as f32), mix(1.0, back, (k + 1) as f32 / n as f32));
                let (g0, g1) = (ground(e * 8.4, z0).min(0.0) - 1.0, ground(e * 8.4, z1).min(0.0) - 1.0);
                let p = |z: f32, y: f32| [e * 8.5, y, z];
                let i = m.pos.len() as u32;
                for (q, c) in [(p(z0, g0), 0.42f32), (p(z1, g1), 0.42), (p(z1, line(z1) + 0.2), 0.86), (p(z0, line(z0) + 0.2), 0.86)] { m.v(q, [e, 0., 0.], [0.; 2], G0, cool(s, c)); }
                face(&mut m, i, i + 1, i + 2); face(&mut m, i, i + 2, i + 3);
            }
            for k in 0..15 {
                let z = 0.2 - k as f32 * 2.66;
                let lost = hashf(k, (e > 0.0) as i32, 413) > 0.80;
                let l = add([0.; 3], [0., (2.66f32) * RISE / RUN, -2.66]);
                let ln = dot(l, l).sqrt();
                let o = [e * 8.05, line(z - 1.33) - 0.35, z - 1.33];
                m.mat = ROCK;
                if !lost {
                    let x = Xf { x: [1., 0., 0.], y: norm(cross(mul(l, 1.0 / ln), [1., 0., 0.])), z: mul(l, -1.0 / ln), o };
                    let x = if x.y[1] < 0.0 { Xf { y: mul(x.y, -1.0), ..x } } else { x };
                    block(&mut m, x, [1.15, 1.25 + 0.12 * g.s(), ln - 0.05], 0.14, 0.03, cool(s, 0.96 + 0.10 * g.s()), lod.min(1), 700 + k as u32);
                } else if lod == 0 { for q in 0..4 { let c = [e * (8.4 + 1.2 * g.f()), 0., z - 0.6 * q as f32]; block(&mut m, Xf::yaw([c[0], line(c[2]) * 0.0 + ground(c[0] + e, c[2]) - 0.1, c[2]], g.f() * 3.0, [1.; 3]), [g.range(0.5, 1.1), g.range(0.3, 0.6), g.range(0.5, 0.9)], 0.1, 0.05, cool(s, 0.8), 0, q + 800 + k as u32 * 5); } }
            }
        }
        // landing with a portal that leads into the light
        m.mat = ROCK;
        block(&mut m, Xf::at([0., top - 1.4, back - 5.4]), [17.4, 1.4, 11.0], 0.12, 0.02, cool(s, 0.96), lod.min(1), 5);
        m.mat = STONES;
        let gy = ground(0.0, back - 5.0).min(0.0) - 2.0;
        m.cube([0., gy, back - 5.4], [16.8, top - 1.4 - gy, 10.4], cool(s, 0.62));
        for e in [-1.0f32, 1.0] { column(&mut m, [e * 6.0, top, back - 8.6], 9.5, 1.05, mul(s, 1.08), lod, 31 + (e > 0.0) as u32); }
        arch(&mut m, [-6.0, top + 9.5, back - 8.6], [6.0, top + 9.5, back - 8.6], 7.4, 2.6, 0.72, 3, mul(s, 1.10), lod, 33);
        // columns beside the stair: some whole and joined by arches, some snapped
        let mut c0 = Mesh::default();
        for (k, z, y, h, broke) in COLS {
            for (q, e) in [-1.0f32, 1.0].into_iter().enumerate() {
                let x = e * 12.6;
                let gy = ground(x, z).max(-3.0);
                let y = if y > 0.0 { line(z) * 0.55 } else { gy - 0.4 };
                let cut = broke[q];
                if y > gy { m.mat = STONES; m.cube([x, gy - 2.0, z], [6.6, y - gy + 2.0, 6.6], cool(s, 0.66)); }
                c0.pos.clear(); c0.nrm.clear(); c0.uv.clear(); c0.uv2.clear(); c0.col.clear(); c0.idx.clear();
                let t = mul(s, 0.92 + 0.12 * hashf(k, q as i32, 414));
                column(&mut c0, [0.; 3], h, 1.9, t, if (1..5).contains(&k) { lod.max(1) } else { lod }, 40 + k as u32 * 2 + q as u32);
                let one = if cut < 1.0 { snap(&c0, 1.72, h * cut, t, k as u32 * 3 + q as u32) } else { std::mem::take(&mut c0) };
                m.add(&one, Xf::yaw([x, y, z], 0.03 * k as f32, [1.; 3]));
                // the fallen drum lies beside it
                if cut < 1.0 && lod == 0 { let mut d = Mesh::default(); round(&mut d, &[(0.0, 0.0, cool(t, 0.9)), (1.62, 0.02, cool(t, 0.95)), (1.72, 0.16, t), (1.72, 2.5, t), (1.60, 2.66, cool(t, 0.95)), (0.0, 2.7, cool(t, 0.9))], 16, ROCK, STONE_M, 3); let dx = x + e * 6.4; let dz = z - 1.5; m.add(&d, Xf::along([dx, ground(dx, dz) + 1.25, dz], [0.5, 0.05, e * 0.8], [1.; 3])); }
            }
            if broke[0] >= 1.0 && broke[1] >= 1.0 { let y = if y > 0.0 { line(z) * 0.55 } else { ground(-12.6, z).max(-3.0) - 0.4 }; arch(&mut m, [-12.6, y + h, z], [12.6, y + h, z], 15.0, 3.0, 0.95, 3, mul(s, 0.94), lod, 60 + k as u32); }
        }
        // pillars of a hall so tall that its roof was never seen from the floor
        for (k, (x, z, r, h)) in GIANTS.into_iter().enumerate() {
            let gy = ground(x, z);
            column(&mut m, [x, gy - 1.2, z], h, r, mul(s, 0.90 + 0.05 * (k % 3) as f32), lod.max(1), 80 + k as u32);
        }
        // guardians at the foot, one of them broken
        for (x, z, keep, yaw) in [(-10.4f32, 8.4f32, 1.0f32, 0.16f32), (10.4, 8.4, 0.60, -0.16)] {
            let gy = ground(x, z) - 0.25;
            m.mat = ROCK;
            block(&mut m, Xf::yaw([x, gy, z], yaw, [1.; 3]), [3.3, 1.5, 3.1], 0.12, 0.02, cool(s, 0.92), lod.min(1), 90);
            block(&mut m, Xf::yaw([x, gy + 1.5, z], yaw, [1.; 3]), [2.8, 0.28, 2.6], 0.08, 0.02, cool(s, 1.05), lod.min(1), 91);
            star(&mut m, add([x, gy + 0.8, z], [yaw.sin() * 1.57, 0., yaw.cos() * 1.57]), [yaw.sin(), 0., yaw.cos()], 0.5, 0.08, mul(s, 1.05));
            guardian(&mut m, Xf::yaw([x, gy + 1.78, z], yaw, [1.; 3]), 6.2, keep, mul(s, 1.04), lod, 7);
            if keep < 0.9 {
                // the rest of it, face down in the dust
                let mut t = Mesh::default();
                guardian(&mut t, Xf::at([0.; 3]), 6.2, 1.0, mul(s, 0.98), lod, 9);
                let t = { let mut u = Mesh::default(); for q in t.idx.chunks(3) { if q.iter().any(|i| t.pos[*i as usize][1] < 6.2 * 0.63) { continue; } for i in q { let i = *i as usize; u.pos.push(t.pos[i]); u.nrm.push(t.nrm[i]); u.uv.push(t.uv[i]); u.uv2.push(t.uv2[i]); u.col.push(t.col[i]); u.idx.push(u.pos.len() as u32 - 1); } } u };
                let (a, b) = (x - 3.4, z + 3.6);
                let f = norm([-0.75, 0.10, 0.55]);
                m.add(&t, Xf::along([a - f[0] * 5.0, ground(a, b) + 0.42 - f[1] * 5.0, b - f[2] * 5.0], f, [1.; 3]));
            }
        }
        // the hall sinks into the dark overhead
        for (p, c) in m.pos.iter().zip(&mut m.col) { let f = 1.0 - 0.62 * smooth(13.0, 46.0, p[1] - line(p[2]) * 0.6); c[0] *= f; c[1] *= mix(1.0, f, 0.94); c[2] *= mix(1.0, f, 0.70); }
        // what is left of the paving that led to the stair: broken slabs, thinning out to the sides
        if lod == 0 {
            let q = |i: i32, j: i32| { let (x, z) = (-19.8 + i as f32 * 1.65, 1.6 + j as f32 * 1.75); [x + 0.55 * (hashf(i, j, 451) * 2.0 - 1.0), z + 0.55 * (hashf(i, j, 452) * 2.0 - 1.0)] };
            m.mat = ROCK;
            for j in 0..29 { for i in 0..24 {
                let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| q(i, j));
                let o = [(c[0][0] + c[2][0]) * 0.5, (c[0][1] + c[2][1]) * 0.5];
                let way = (o[0] - 1.6 * (o[1] * 0.09).sin()).abs();
                if hashf(i, j, 453) < 0.06 + 0.92 * smooth(6.5, 18.0, way) { continue; }
                let t = cool(s, (0.80 + 0.34 * hashf(i, j, 454)) * mix(1.10, 0.86, smooth(1.0, 9.0, way)));
                let lift = 0.07 + 0.10 * hashf(i, j, 455);
                let tilt = [hashf(i, j, 456) - 0.5, hashf(i, j, 457) - 0.5];
                let at = |k: usize, f: f32, y: f32| { let (dx, dz) = ((c[k][0] - o[0]) * f, (c[k][1] - o[1]) * f); [o[0] + dx, ground(o[0] + dx, o[1] + dz) + y + 0.05 * (tilt[0] * dx + tilt[1] * dz), o[1] + dz] };
                let b = m.pos.len() as u32;
                for k in 0..4 { m.v(at(k, 0.86, lift), [0., 1., 0.], [0.; 2], G0, t); }
                for k in 0..4 { let d = [c[k][0] - o[0], 0., c[k][1] - o[1]]; m.v(at(k, 0.94, lift - 0.05), norm(add(norm(d), [0., 0.7, 0.])), [0.; 2], G0, mul(t, 1.18)); }
                for k in 0..4 { let d = [c[k][0] - o[0], 0., c[k][1] - o[1]]; m.v(at(k, 0.96, -0.25), norm(d), [0.; 2], G0, mul(t, 0.42)); }
                face(&mut m, b, b + 1, b + 2); face(&mut m, b, b + 2, b + 3);
                for r in 0..2u32 { for k in 0..4u32 { let n = (k + 1) % 4; let (p, w) = (b + r * 4 + k, b + r * 4 + n); face(&mut m, p, w, w + 4); face(&mut m, p, w + 4, p + 4); } }
            } }
            // dark ferns in the corners
            for k in 0..46 {
                let (x, z) = if k < 18 { ([-1.0f32, 1.0][k % 2] * g.range(9.0, 11.5), g.range(-2.0, 12.0)) } else { (g.s() * 21.0, g.range(12.0, 50.0)) };
                if x.abs() < 5.5 { continue; }
                let y = ground(x, z);
                let h = g.range(0.6, 1.25);
                for q in 0..5 { let a = q as f32 * 1.26 + g.f(); let d = [a.cos(), 0.25, a.sin()]; tuft(&mut m, [x + a.cos() * h * 0.22, y + h * 0.36, z + a.sin() * h * 0.22], norm(d), norm([a.cos() * 0.5, 1.0, a.sin() * 0.5]), h, 0.0, mul(lerp(hex(0x22344a), hex(0x3f5f6e), g.f()), g.range(0.8, 1.2)), if k % 3 == 0 { SPRIG } else { BLADE }); }
            }
        }
        if lod == 0 {
            // roots that found the joints
            let bark = hex(0x4a4048);
            for (p, r) in [
                (vec![[-11.0f32, 9.0, -9.0f32], [-9.6, 6.2, -7.0], [-8.4, 4.6, -5.6], [-7.0, 3.1, -4.2], [-5.2, 1.9, -2.6], [-3.9, 0.9, -0.6], [-3.4, 0.1, 1.6], [-2.6, 0.05, 3.8]], 0.34f32),
                (vec![[-9.4, 6.0, -7.2], [-8.7, 3.4, -4.4], [-8.9, 1.2, -1.6], [-9.0, 0.2, 1.8], [-8.0, 0.0, 4.6], [-6.4, 0.0, 6.2]], 0.24),
                (vec![[11.0, 15.0, -20.0], [9.4, 12.6, -18.4], [8.3, 11.0, -17.4], [6.9, 9.5, -16.4], [5.6, 8.6, -14.6], [5.2, 7.2, -12.0], [5.9, 5.6, -9.0]], 0.30),
                (vec![[12.9, 7.0, 2.4], [11.3, 3.6, 4.0], [9.4, 1.2, 5.0], [7.0, 0.15, 6.6], [5.6, 0.0, 9.4], [3.4, 0.0, 11.0]], 0.26),
                (vec![[-13.4, 8.0, 14.0], [-11.7, 3.4, 15.4], [-10.4, 0.9, 17.0], [-8.4, 0.05, 18.4], [-6.0, 0.0, 21.0]], 0.28),
            ] {
                // each point rests on whatever is under it
                let n = p.len();
                let q: Vec<V3> = p.iter().enumerate().map(|(i, v)| { let lies = i as f32 / n as f32 > 0.45; let on = if v[0].abs() < 7.6 && v[2] < 0.6 { line(v[2]) } else { ground(v[0], v[2]) }; if lies { [v[0], on + r * 0.35, v[2]] } else { [v[0], v[1].max(on), v[2]] } }).collect();
                root(&mut m, &q, r * 1.7, bark, 0, n as u32 + (r * 100.0) as u32);
                // two thinner strands leave it on the way down
                for e in 0..2 { let k = 2 + e; let d = if e == 0 { 1.0f32 } else { -1.0 }; let b: Vec<V3> = q[k..].iter().enumerate().map(|(i, v)| { let i = i as f32; let (x, z) = (v[0] + d * 0.75 * i * (1.0 - 0.06 * i), v[2] + d * 0.55 * i); let lies = k + i as usize > n / 2; [x, if lies { (if x.abs() < 7.6 && z < 0.6 { line(z) } else { ground(x, z) }) + r * 0.2 } else { v[1] }, z] }).collect(); if b.len() > 2 { root(&mut m, &b, r * 0.95, bark, 1, 77 + e as u32); } }
            }
        }
        if lod < 2 {
            let v = [hex(0x232b3c), hex(0x4a5674)];
            let f = |n: usize| if lod == 0 { n } else { n / 2 };
            for (k, z, y, h, broke) in COLS {
                if broke[0] < 1.0 || broke[1] < 1.0 { continue; }
                let y = if y > 0.0 { line(z) * 0.55 } else { ground(-12.6, z) - 0.4 } + h;
                for q in 0..6 { let t = |u: f32| { let x = u * 2.0 - 1.0; [x * 12.0, y + 15.0 * ogive(x) - 0.3, z + if q % 2 == 0 { 1.6 } else { -1.6 }] }; let (a, b) = (q as f32 / 6.0, (q + 1) as f32 / 6.0); hanging(&mut m, t(a), t(b), f(7), (3.0, 15.0), v, 300 + k as u32 * 10 + q); }
            }
            for (k, (x, z, r, _)) in GIANTS.into_iter().enumerate() { let e = -x.signum(); hanging(&mut m, [x + e * r, ground(x, z) + 26.0, z - r * 1.4], [x + e * r * 0.6, ground(x, z) + 30.0, z + r * 1.4], f(8), (6.0, 18.0), v, 360 + k as u32); }
            hanging(&mut m, [-5.0, top + 13.6, back - 7.1], [5.0, top + 13.6, back - 7.1], f(12), (1.5, 6.0), v, 380);
        }
        m
    };
    for (_, z, y, h, broke) in COLS { for (q, e) in [-1.0f32, 1.0].into_iter().enumerate() { let x = e * 12.6; let gy = ground(x, z); let y = if y > 0.0 { line(z) * 0.55 } else { gy - 0.4 }; boxes.push(bx([x, gy - 3.0, z], [6.2, y - gy + 3.8, 6.2])); boxes.push(bx([x, y, z], [4.4, h * broke[q].min(1.0), 4.4])); } }
    for (x, z, r, h) in GIANTS { boxes.push(bx([x, ground(x, z) - 4.0, z], [r * 2.3, h, r * 2.3])); }
    for x in [-10.4f32, 10.4] { boxes.push(bx([x, ground(x, 8.4) - 2.0, 8.4], [3.3, 5.5, 3.1])); }
    for x in [-8.05f32, 8.05] { for k in 0..15 { let z = 0.2 - k as f32 * 2.66; if hashf(k, (x > 0.0) as i32, 413) > 0.80 { continue; } boxes.push(bx([x, line(z - 1.33) - 3.0, z - 1.33], [1.15, 4.3, 2.66])); } }
    boxes.push(bx([0., top - 2.4, back - 5.4], [17.4, 2.4, 11.0]));
    for x in [-6.0f32, 6.0] { boxes.push(bx([x, top, back - 8.6], [3.2, 9.5, 3.2])); }
    // set by hand so that they frame the way in
    let crystals = [
        (0usize, -0.6f32, 40.5f32, 0.3f32, 0.62f32), (3, 3.6, 36.0, 1.9, 0.95), (1, -17.6, 40.0, 1.2, 0.60), (2, -14.6, 24.0, 0.0, 0.62), (3, -7.6, 21.0, 0.5, 0.42), (1, 7.4, 26.0, -0.4, 0.66), (0, 9.4, 17.5, 0.8, 0.70),
        (2, -10.6, 2.6, 0.2, 0.42), (3, 10.6, 3.0, -0.3, 0.46), (1, -9.0, 13.6, 2.2, 0.40), (3, 17.5, 33.5, 1.0, 1.05), (0, -23.0, 22.0, 0.4, 1.10), (2, 20.0, 10.0, 2.6, 1.20), (1, -21.5, 4.0, 0.9, 1.35), (3, -5.6, 33.0, 2.0, 0.20), (2, 6.6, 13.0, 1.0, 0.24), (1, -6.4, 9.6, 0.3, 0.22), (0, 13.4, -2.0, 1.2, 0.80), (2, -15.2, -5.0, 0.6, 0.90), (3, 27.0, 22.0, 0.3, 1.5), (0, -31.0, 34.0, 2.0, 1.5),
    ].into_iter().map(|(k, x, z, a, s)| (k, [x, ground(x, z), z], a, s)).collect();
    Vale { near: build(0), far: build(1), boxes, crystals }
}
/// step along the stair, z, 1 = stands on the flank, height, share still standing (left, right)
const COLS: [(i32, f32, f32, f32, [f32; 2]); 7] = [(0, 2.0, 0.0, 27.0, [1.0, 1.0]), (1, -7.5, 1.0, 26.0, [1.0, 0.42]), (2, -17.0, 1.0, 26.0, [0.55, 1.0]), (3, -26.5, 1.0, 26.0, [1.0, 1.0]), (4, -36.0, 1.0, 24.0, [1.0, 0.7]), (5, 15.0, 0.0, 27.0, [1.0, 0.30]), (6, 29.0, 0.0, 27.0, [0.52, 1.0])];
const GIANTS: [(f32, f32, f32, f32); 7] = [(-24.0, -12.0, 3.6, 66.0), (24.0, -12.0, 3.6, 72.0), (-22.0, -36.0, 3.9, 78.0), (22.0, -36.0, 3.9, 76.0), (-36.0, -24.0, 4.2, 88.0), (36.0, -22.0, 4.2, 74.0), (-29.0, 12.0, 3.8, 70.0)];

// ------------------------------------------------------------------ temple

const TX: [f32; 4] = [-19.0, -6.6, 6.6, 19.0];
/// One of the back columns fell long ago.
const FALLEN: (f32, f32) = (19.0, 15.0);
/// Run of worn step stones along `u` from `a`: riser, nosing and tread.
fn curb(m: &mut Mesh, a: V3, u: V3, len: f32, h: f32, deep: f32, col: C3, lod: u8, seed: u32) {
    let n = cross(u, [0., 1., 0.]);
    let k = if lod == 0 { (len / 2.6).round() as usize } else { 1 };
    m.mat = ROCK;
    for i in 0..k {
        let (x0, x1) = (len * i as f32 / k as f32, len * (i + 1) as f32 / k as f32);
        let j = |q: i32| hashf(seed as i32 * 31 + i as i32, q, 421);
        let c = mul(col, 0.88 + 0.20 * j(0));
        let sink = if lod == 0 { 0.03 * j(1) } else { 0.0 };
        let p = |x: f32, y: f32, d: f32| add(add(a, mul(u, x)), add([0., y, 0.], mul(n, d)));
        let g = if lod == 0 { 0.012 } else { 0.0 };
        let (x0, x1) = (x0 + g, x1 - g);
        let b = 0.055 + 0.05 * j(2);
        let uv = [[0.0f32; 2]; 4];
        plate(m, [p(x0, 0., 0.), p(x1, 0., 0.), p(x1, h - b - sink, 0.), p(x0, h - b - sink, 0.)], n, uv, [cool(c, 0.55), cool(c, 0.55), cool(c, 0.88), cool(c, 0.88)]);
        plate(m, [p(x0, h - b - sink, 0.), p(x1, h - b - sink, 0.), p(x1, h - sink, -b), p(x0, h - sink, -b)], norm(add(n, [0., 1., 0.])), uv, [cool(c, 1.14); 4]);
        plate(m, [p(x0, h - sink, -b), p(x1, h - sink, -b), p(x1, h, -deep), p(x0, h, -deep)], [0., 1., 0.], uv, [cool(c, 1.05), cool(c, 1.05), cool(c, 0.70), cool(c, 0.70)]);
    }
}
/// Stone pinnacle with leaves up its edges.
pub fn pinnacle(m: &mut Mesh, o: V3, w: f32, h: f32, col: C3, lod: u8, seed: u32) {
    let was = m.mat;
    m.mat = ROCK;
    block(m, Xf::at(o), [w, h * 0.30, w], w * 0.06, 0.01, col, lod.min(1), seed);
    block(m, Xf::at(add(o, [0., h * 0.30, 0.])), [w * 1.22, h * 0.045, w * 1.22], w * 0.05, 0.01, mul(col, 1.05), lod.min(1), seed + 1);
    let y0 = o[1] + h * 0.345;
    let top = [o[0], o[1] + h, o[2]];
    for k in 0..4 {
        let a = k as f32 * PI * 0.5 + PI * 0.25;
        let b = a + PI * 0.5;
        let p = |a: f32| [o[0] + a.cos() * w * 0.66, y0, o[2] + a.sin() * w * 0.66];
        let d = [(a + PI * 0.25).cos(), 0.22, (a + PI * 0.25).sin()];
        let i = m.v(p(a), norm(d), [0.; 2], G0, cool(col, 0.80));
        m.v(p(b), norm(d), [0.; 2], G0, cool(col, 0.80)); m.v(top, norm(d), [0.; 2], G0, cool(col, 1.05));
        face(m, i, i + 1, i + 2);
        if lod == 0 { for q in 1..5 { let t = q as f32 / 5.6; let c = lerp(p(a), top, t); let out = [a.cos(), 0., a.sin()]; acanthus(m, c, out, h * 0.075 * (1.1 - t * 0.5), w * 0.24 * (1.1 - t * 0.5), 0.5, 2.0, col, 1); } }
    }
    if lod < 2 { m.with(ROCK).blob([top[0], top[1] + 0.05 * h, top[2]], [w * 0.17, h * 0.05, w * 0.17], if lod == 0 { 8 } else { 5 }, mul(col, 1.05), 0.2, seed); }
    m.mat = was;
}
/// Wall over an arch, from its back up to `y1`, with a cornice; `ruin` 0..1 lets the top crumble.
fn spandrel(m: &mut Mesh, a: V3, b: V3, rise: f32, out: f32, y1: f32, t: f32, ruin: f32, col: C3, lod: u8, seed: u32) {
    let u = norm(sub(b, a));
    let z = cross(u, [0., 1., 0.]);
    let len = { let d = sub(b, a); dot(d, d).sqrt() };
    let half = len * 0.5;
    let n = [20usize, 10, 6][lod as usize];
    // reaches into the piers on both sides
    let run = |k: usize| mix(-0.45, len + 0.45, k as f32 / n as f32);
    let low = |x: f32| { let q = (x / half - 1.0).abs(); if q > 1.0 { 0.0 } else { rise * ogive(q) + out * 0.85 } };
    let high = |x: f32| { let e = hashf((x / len * 7.0) as i32, seed as i32, 431); y1 - a[1] - ruin * ((0.35 + 0.65 * (x / len * PI).sin().abs()) * (y1 - a[1] - rise - out - 0.3) + 1.6 * e) };
    m.mat = STONES;
    for e in [-1.0f32, 1.0] {
        let i = m.pos.len() as u32;
        for k in 0..=n { let x = run(k); for (y, c) in [(low(x).min(high(x)), 0.66f32), (high(x), 0.98)] { m.v(add(add(a, mul(u, x)), add([0., y, 0.], mul(z, e * t * 0.5))), mul(z, e), [0.; 2], G0, cool(col, c)); } }
        for k in 0..n as u32 { let j = i + k * 2; face(m, j, j + 1, j + 2); face(m, j + 1, j + 3, j + 2); }
    }
    m.mat = ROCK;
    let i = m.pos.len() as u32;
    for k in 0..=n { let x = run(k); for e in [-1.0f32, 1.0] { m.v(add(add(a, mul(u, x)), add([0., high(x), 0.], mul(z, e * t * 0.5))), [0., 1., 0.], [0.; 2], G0, cool(col, 1.04)); } }
    for k in 0..n as u32 { let j = i + k * 2; face(m, j, j + 1, j + 2); face(m, j + 1, j + 3, j + 2); }
    if ruin > 0.0 { return; }
    // cornice: egg and dart under a dripping ledge
    let l = y1 - a[1];
    for e in [-1.0f32, 1.0] {
        let q = |x: f32, y: f32, d: f32| add(add(a, mul(u, x)), add([0., l + y, 0.], mul(z, e * (t * 0.5 + d))));
        for (y0, d0, yy, d1, k, sh) in [(-0.75f32, 0.02f32, -0.20f32, 0.34f32, EGGS, 0.82f32), (-0.20, 0.44, 0.12, 0.44, SMOOTH, 1.04), (-0.20, 0.34, -0.20, 0.44, SMOOTH, 0.45), (0.12, 0.44, 0.30, 0.0, SMOOTH, 1.10)] {
            m.mat = CARVED;
            let s = STRIPS[k];
            let v = carve_v(k, 0.62) * len;
            let nn = if k == EGGS { norm(add(mul(z, e), [0., -0.5, 0.])) } else if y0 == yy { [0., -1., 0.] } else if d1 == 0.0 { norm(add(mul(z, e * 0.4), [0., 1., 0.])) } else { mul(z, e) };
            plate(m, [q(-0.45, y0, d0), q(len + 0.45, y0, d0), q(len + 0.45, yy, d1), q(-0.45, yy, d1)], nn, [[s.0, 0.], [s.0, v], [s.1, v], [s.1, 0.]], [cool(col, sh); 4]);
        }
    }
}
/// Open temple facing -Z, red carpet down the middle. Same floor plan as its collision boxes in scatter.rs.
pub fn temple(lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let s = old_stone();
    let mut g = Rng::new(77);
    // platform: five steps all round
    for k in 0..5 {
        let f = k as f32;
        let (hx, hz, y) = (24.0 + f, 20.0 + f, -0.4 * f);
        let low = if k == 4 { 8.4 } else { 0.4 };
        for (q, (a, u, l)) in [([-hx, y - 0.4, hz], [1.0f32, 0., 0.], hx * 2.0), ([hx, y - 0.4, -hz], [-1., 0., 0.], hx * 2.0), ([hx, y - 0.4, hz], [0., 0., -1.0f32], hz * 2.0), ([-hx, y - 0.4, -hz], [0., 0., 1.], hz * 2.0)].into_iter().enumerate() {
            curb(&mut m, a, u, l, 0.4, 1.02, s, lod, k * 4 + q as u32);
            if k == 4 { m.mat = STONES; panel(&mut m, sub(a, [0., low, 0.]), u, l, low, mul(s, 0.8), 0.0, 0.0, 2); }
        }
    }
    for (q, (a, u, l)) in [([-23.0f32, 0., 19.0f32], [1.0f32, 0., 0.], 46.0f32), ([23.0, 0., -19.0], [-1., 0., 0.], 46.0), ([23.0, 0., 19.0], [0., 0., -1.0f32], 38.0), ([-23.0, 0., -19.0], [0., 0., 1.], 38.0)].into_iter().enumerate() { curb(&mut m, a, u, l, 0.4, 1.0, s, lod, 40 + q as u32); }
    // paving: big slabs, sunk and turned a little by the years
    if lod == 0 {
        m.mat = ROCK;
        m.quad([-22.6, 0.37, 18.6], [22.6, 0.37, 18.6], [22.6, 0.37, -18.6], [-22.6, 0.37, -18.6], cool(s, 0.40), G0);
        let (nx, nz) = (17, 14);
        for j in 0..nz { for i in 0..nx {
            let (w, d) = (44.0 / nx as f32, 36.0 / nz as f32);
            let (x, z) = (-22.0 + w * (i as f32 + 0.5), -18.0 + d * (j as f32 + 0.5));
            if x.abs() < 6.6 && z.abs() < 14.6 { continue; }
            let c = cool(mul(s, 0.88 + 0.20 * g.f()), 0.98);
            let t = |sx: f32, sz: f32, g: &mut Rng| [x + sx * (w * 0.5 - 0.035), 0.385 + 0.022 * g.f(), z + sz * (d * 0.5 - 0.035)];
            let v = [t(-1., 1., &mut g), t(1., 1., &mut g), t(1., -1., &mut g), t(-1., -1., &mut g)];
            m.mat = CARVED;
            let q = g.f() * 3.0;
            let st = STRIPS[SMOOTH];
            plate(&mut m, v, [0., 1., 0.], [[st.0, q], [st.1, q], [st.1, q + 0.13], [st.0, q + 0.13]], [c; 4]);
        } }
    } else { m.mat = STONES; m.quad([-22.2, 0.4, 18.2], [22.2, 0.4, 18.2], [22.2, 0.4, -18.2], [-22.2, 0.4, -18.2], cool(s, 0.94), G0); }
    // carved border beside the carpet
    if lod == 0 { for e in [-1.0f32, 1.0] { let st = STRIPS[PLAIT]; m.mat = CARVED; let v = 32.0 * carve_v(PLAIT, 0.8); plate(&mut m, [[e * 8.15, 0.412, 16.], [e * 8.95, 0.412, 16.], [e * 8.95, 0.412, -16.], [e * 8.15, 0.412, -16.]], [0., 1., 0.], [[st.0, 0.], [st.1, 0.], [st.1, v], [st.0, v]], [cool(s, 0.96); 4]); } }
    // the carpet is heavy: it ripples and its edge has thickness
    let red = hex(0x8c2a2e);
    m.mat = CARPET;
    let rug = |x: f32, z: f32| 0.435 + if lod == 0 { 0.022 * (x * 1.7 + (z * 0.9).sin() * 1.4).sin() * smooth(3.0, 8.0, x.abs()) + 0.03 * smooth(14.0, 16.0, z.abs()) * (x * 1.1).sin().abs() } else { 0.02 };
    let (nu, nv) = if lod == 0 { (16, 24) } else { (1, 1) };
    sheet(&mut m, nu, nv, |u, v| { let (x, z) = (mix(-8.0, 8.0, u), mix(-16.0, 16.0, v)); Vert { p: [x, rug(x, z), z], n: [0., 1., 0.], uv: [0.; 2], c: red } });
    if lod == 0 {
        for e in [-1.0f32, 1.0] { sheet(&mut m, 24, 1, |u, v| { let z = mix(-16.0, 16.0, u); Vert { p: [e * 8.0, mix(0.40, rug(8.0, z), v), z], n: [e, 0.2, 0.], uv: [0.; 2], c: mul(red, 0.6) } }); }
        // fringe
        m.mat = PLAIN;
        for e in [-1.0f32, 1.0] { for k in 0..64 { let x = -7.9 + k as f32 * 15.8 / 63.0; let j = g.s() * 0.05; let i = m.pos.len() as u32; let c = mul(hex(0xc8a878), g.range(0.75, 1.05)); for (dx, dz, y) in [(-0.09f32, 0.0f32, rug(x, 16.0)), (0.09, 0.0, rug(x, 16.0)), (0.05 + j, 0.34, 0.415), (-0.05 + j, 0.34, 0.415)] { m.v([x + dx, y, e * (16.0 + dz)], [0., 1., 0.], [0.; 2], G0, c); } face(&mut m, i, i + 1, i + 2); face(&mut m, i, i + 2, i + 3); } }
    }
    // colonnade
    let (h, r, y0) = (14.65f32, 1.7f32, 0.35f32);
    let top = 25.4;
    let far = if lod == 0 { 1 } else { 2 };
    let spot: Vec<(f32, f32)> = TX.iter().flat_map(|x| [(*x, -15.0f32), (*x, 15.0)]).chain([(-19.0, 0.0), (19.0, 0.0)]).collect();
    for (k, (x, z)) in spot.iter().enumerate() {
        let t = mul(s, 0.92 + 0.12 * hashf(k as i32, 1, 441));
        let near = if lod > 0 { 2 } else if *z < 0.0 && x.abs() < 10.0 { 0 } else { 1 };
        let mut c = Mesh::default();
        // full carving where one stands, a lighter head on the others
        column(&mut c, [0.; 3], h, r, t, near, 60 + k as u32);
        if (*x, *z) == FALLEN {
            m.add(&snap(&c, r * 0.95, h * 0.46, t, 5), Xf::at([*x, y0, *z]));
            if lod == 0 { for q in 0..3 { let mut d = Mesh::default(); round(&mut d, &[(0.0, 0.0, cool(t, 0.8)), (1.5, 0.02, cool(t, 0.9)), (1.6, 0.16, t), (1.6, 2.1, t), (1.5, 2.26, cool(t, 0.9)), (0.0, 2.3, cool(t, 0.8))], 18, ROCK, STONE_M, 3); wear(&mut d, 0, 1.6); for y in [0.22f32, 1.78] { ring(&mut d, 1.58, 0.10, y, y + 0.32, PLAIT, t, 18, 1); } m.add(&d, Xf::along([14.2 - q as f32 * 2.7, 1.72 + 0.08 * q as f32, 12.6 - q as f32 * 0.8], [-1.0, 0.03, -0.25 - 0.12 * q as f32], [1.; 3])); } }
            continue;
        }
        m.add(&c, Xf::at([*x, y0, *z]));
        // carved block the arches spring from, running up into a pinnacle
        let front = *z < 0.0;
        let up = if front { top + 0.3 } else { 21.0 + 2.0 * hashf(k as i32, 4, 442) };
        m.mat = ROCK;
        block(&mut m, Xf::at([*x, 15.0, *z]), [3.0, 0.8, 3.6], 0.12, 0.015, mul(t, 1.02), near.min(1), k as u32);
        block(&mut m, Xf::at([*x, 15.8, *z]), [2.4, up - 15.8, 3.3], 0.14, 0.02, mul(t, 0.96), near.min(1), k as u32 + 20);
        if near < 2 {
            for e in [-1.0f32, 1.0] {
                let st = STRIPS[VINE];
                let v = 4.6 * carve_v(VINE, 1.7);
                m.mat = CARVED;
                for (n, u, d) in [([0., 0., e], [1.0f32, 0., 0.], 1.665f32), ([e, 0., 0.], [0., 0., 1.0f32], 1.215)] { let p = |x1: f32, y: f32| add([*x, y, *z], add(mul(n, d), mul(u, x1))); plate(&mut m, [p(-0.85, 16.5), p(0.85, 16.5), p(0.85, 21.1), p(-0.85, 21.1)], n, [[st.0, 0.3], [st.1, 0.3], [st.1, 0.3 + v], [st.0, 0.3 + v]], [cool(t, 0.92); 4]); }
            }
        }
        if front { pinnacle(&mut m, [*x, up, *z], 1.7, 6.6, t, lod.min(2), k as u32); }
    }
    let rise = 7.4;
    let bay = |m: &mut Mesh, a: V3, b: V3, l: u8, ruin: f32, q: u32| {
        let u = norm(sub(b, a));
        let (a, b) = (add(a, mul(u, 1.45)), sub(b, mul(u, 1.45)));
        let t = mul(s, 0.95 + 0.08 * hashf(q as i32, 2, 443));
        arch(m, a, b, rise, 3.2, 0.60, 3, t, l, 100 + q);
        spandrel(m, a, b, rise, 1.8, top, 2.3, ruin, mul(t, 0.95), l, 100 + q);
    };
    for k in 0..3 { bay(&mut m, [TX[k], 15.0, -15.0], [TX[k + 1], 15.0, -15.0], if k == 1 && lod == 0 { 0 } else { far }, 0.0, k as u32); }
    for k in 0..2 { bay(&mut m, [TX[k], 15.0, 15.0], [TX[k + 1], 15.0, 15.0], far, 0.75 + 0.25 * k as f32, 4 + k as u32); }
    bay(&mut m, [-19.0, 15.0, 15.0], [-19.0, 15.0, 0.0], far, 0.9, 7); bay(&mut m, [-19.0, 15.0, 0.0], [-19.0, 15.0, -15.0], far, 0.4, 8);
    bay(&mut m, [19.0, 15.0, 0.0], [19.0, 15.0, -15.0], far, 0.6, 9);
    // carved benches between the outer columns, with urns, flowers and books
    for x in [-12.9f32, 12.9] {
        let (w, z) = (7.4, -15.0);
        m.mat = ROCK;
        block(&mut m, Xf::at([x, 0.38, z]), [w + 0.5, 0.26, 2.4], 0.05, 0.01, cool(s, 0.9), lod.min(1), 7);
        block(&mut m, Xf::at([x, 0.62, z]), [w, 1.16, 2.0], 0.04, 0.0, cool(s, 0.74), lod.min(1), 8);
        block(&mut m, Xf::at([x, 1.78, z]), [w + 0.6, 0.40, 2.55], 0.07, 0.012, cool(s, 1.04), lod.min(1), 9);
        if lod > 0 { continue; }
        for e in [-1.0f32, 1.0] {
            m.mat = CARVED;
            let st = STRIPS[VINE];
            for q in 0..3 {
                let (a, b) = (x - w * 0.5 + 0.25 + 2.35 * q as f32, x - w * 0.5 + 0.25 + 2.35 * q as f32 + 2.15);
                let v = 2.15 * carve_v(VINE, 1.05);
                let v0 = 0.37 * q as f32;
                plate(&mut m, [[a, 0.68, z + e * 1.012], [b, 0.68, z + e * 1.012], [b, 1.73, z + e * 1.012], [a, 1.73, z + e * 1.012]], [0., 0., e], [[st.0, v0], [st.0, v0 + v], [st.1, v0 + v], [st.1, v0]], [cool(s, 0.94); 4]);
            }
            for q in 0..4 { m.mat = ROCK; block(&mut m, Xf::at([x - w * 0.5 + 0.17 + 2.353 * q as f32, 0.64, z + e * 1.0]), [0.22, 1.12, 0.14], 0.03, 0.005, cool(s, 1.02), 0, q); }
        }
        // painted jar on the outer end
        let b = m.pos.len();
        urn(&mut m, [x * 1.12, 2.17, z], 0.92, hex(0xd9d5c8), 0);
        for i in b..m.pos.len() { let y = m.pos[i][1] - 2.17; if !(0.62..1.62).contains(&y) || (1.02..1.40).contains(&y) { let l = m.col[i][0]; let c = mul(hex(0x35557f), 0.4 + 0.9 * l); m.col[i] = [c[0], c[1], c[2], m.col[i][3]]; } }
        posy(&mut m, [x * 1.12, 4.25, z], [0.7, 0.55, 0.7], 16, Some(hex(0xc98a98)), 0, 3);
        for (q, (w, h, c)) in [(0.86f32, 0.15f32, 0x6e3a30u32), (0.80, 0.12, 0x9a7a48), (0.70, 0.16, 0x33485a)].into_iter().enumerate() { book(&mut m, [x * 0.86, 2.18 + [0.0, 0.15, 0.27][q], z + 0.1 * q as f32], 0.25 * q as f32 - 0.2, w, 0.60, h, hex(c)); }
        // trough of pale flowers towards the middle
        m.mat = ROCK;
        block(&mut m, Xf::at([x - x.signum() * 1.4, 2.17, z]), [2.3, 0.44, 0.95], 0.06, 0.015, cool(s, 0.95), 0, 12);
        for q in 0..3 { posy(&mut m, [x - x.signum() * 1.4 - 0.7 + 0.7 * q as f32, 2.66, z], [0.5, 0.42, 0.42], 11, Some(hex(0xe9dfc8)), 0, 30 + q); }
    }
    if lod == 0 {
        // the reader's things on the carpet
        for (q, (w, h, c, a)) in [(0.62f32, 0.12f32, 0x5d3b2eu32, 0.15f32), (0.56, 0.10, 0x8d7c58, -0.10)].into_iter().enumerate() { book(&mut m, [0.45, 0.45 + 0.12 * q as f32, -5.9], a, w, 0.44, h, hex(c)); }
        // ivy: up the outer columns, over the arches, down the benches
        for (k, (p, out, r, n)) in [
            (vec![[20.6f32, 0.5, -16.0f32], [20.7, 5.0, -15.8], [20.5, 10.0, -16.2], [20.4, 15.0, -16.4]], [0.75f32, 0., -0.65f32], 1.0f32, 60usize),
            (vec![[8.3, 9.0, -15.9], [8.5, 12.5, -16.1], [8.9, 15.5, -16.4], [10.5, 19.0, -16.7], [12.6, 22.6, -16.7]], [0.35, 0., -0.94], 0.85, 54),
            (vec![[8.4, 9.6, -14.3], [8.7, 13.0, -13.9], [9.2, 16.2, -13.5], [10.8, 19.6, -13.3]], [0.4, 0., 0.9], 0.75, 46),
            (vec![[-17.3, 0.5, -14.0], [-17.3, 4.0, -13.8], [-17.4, 8.0, -13.9], [-17.6, 13.5, -13.7]], [0.70, 0., 0.7], 0.9, 60),
            (vec![[-19.0, 0.6, -1.9], [-18.6, 6.0, -1.9], [-19.3, 12.0, -1.8]], [0.1, 0., -1.0], 0.8, 30),
            (vec![[19.0, 0.5, 13.2], [19.3, 3.0, 13.3], [18.8, 6.8, 13.3]], [0., 0.1, -1.0], 1.0, 34),
            (vec![[-15.8, 2.4, -13.9], [-14.6, 1.7, -13.9], [-13.8, 0.9, -13.9]], [0., 0., 1.0], 0.40, 22),
            (vec![[15.9, 2.4, -13.9], [15.0, 1.7, -13.9], [14.6, 0.9, -13.9]], [0., 0., 1.0], 0.40, 22),
        ].into_iter().enumerate() {
            root(&mut m, &p, 0.09, hex(0x4e3d2c), 1, k as u32);
            creeper(&mut m, &p, norm(out), r, n, k as u32 + 500);
        }
        let v = [hex(0x2f5430), hex(0x7d8f3c)];
        hanging(&mut m, [9.0, 17.6, -13.4], [16.4, 17.6, -13.4], 9, (0.8, 3.6), v, 520);
        hanging(&mut m, [-16.5, 17.0, -13.4], [-10.0, 21.0, -13.4], 7, (0.8, 3.0), v, 521);
        // grass and moss between the slabs
        for _ in 0..26 { let a = g.f() * TAU; let (x, z) = (a.cos() * 21.0, a.sin() * 17.4); tuft(&mut m, [x, 0.58, z], [g.s(), 0.15, g.s()], [0., 1., 0.], 0.55, 0.0, mul(hex(0x6d7f3a), g.range(0.7, 1.1)), BLADE); }
    }
    m
}
/// Closed book lying flat: boards, spine and a block of pages. `o` middle of its underside.
pub fn book(m: &mut Mesh, o: V3, yaw: f32, w: f32, d: f32, h: f32, col: C3) {
    let was = m.mat;
    let mut b = Mesh::default();
    b.mat = PLAIN;
    b.cube([0.0, h * 0.12, 0.0], [w * 0.95, h * 0.76, d * 0.94], hex(0xd8c8a0));
    b.mat = CLOTH;
    for y in [0.0, h * 0.88] { b.cube([0., y, 0.], [w, h * 0.12, d], col); }
    b.cube([-w * 0.5, 0.0, 0.], [h * 0.14, h, d], mul(col, 0.85));
    b.mat = PLAIN;
    for z in [-0.3f32, 0.3] { b.cube([-w * 0.5 - h * 0.03, h * 0.02, z * d], [h * 0.14, h * 0.96, d * 0.05], hex(0xa88848)); }
    b.cube([0., h * 1.0, 0.], [w * 0.34, h * 0.012, d * 0.34], hex(0xa88848));
    m.add(&b, Xf::yaw(o, yaw, [1.; 3]));
    m.mat = was;
}

// ------------------------------------------------------------------ overlook

/// Sawn board: `a` middle of its near end on the visible face, `d` along it, `n` out of the visible face.
pub fn plank(m: &mut Mesh, a: V3, d: V3, n: V3, len: f32, w: f32, t: f32, col: C3, seed: u32) {
    let was = m.mat;
    m.mat = BEAM;
    let s = mul(cross(d, n), w * 0.5);
    let (b, dn) = (add(a, mul(d, len)), mul(n, -t));
    let v0 = hashf(seed as i32, 5, 461) * 3.0;
    let v1 = v0 + len / BEAM_M;
    let c = mul(col, 0.86 + 0.26 * hashf(seed as i32, 6, 461));
    plate(m, [sub(a, s), add(a, s), add(b, s), sub(b, s)], n, [[0.04, v0], [0.96, v0], [0.96, v1], [0.04, v1]], [c; 4]);
    for e in [-1.0f32, 1.0] { let q = mul(s, e); plate(m, [add(a, q), add(b, q), add(add(b, q), dn), add(add(a, q), dn)], mul(norm(s), e), [[0.02, v0], [0.02, v1], [0.10, v1], [0.10, v0]], [mul(c, 0.72), mul(c, 0.72), mul(c, 0.5), mul(c, 0.5)]); }
    for (p, e) in [(a, -1.0f32), (b, 1.0)] { plate(m, [sub(p, s), add(p, s), add(add(p, s), dn), add(sub(p, s), dn)], mul(d, e), [[0.2, 0.], [0.8, 0.], [0.8, 0.02], [0.2, 0.02]], [mul(c, 0.92); 4]); }
    m.mat = was;
}
/// Curved brace seen from both sides, in the plane of `u` and up.
fn knee(m: &mut Mesh, foot: V3, u: V3, reach: f32, rise: f32, w: f32, t: f32, col: C3, lod: u8, seed: u32) {
    let k = if lod == 0 { 4 } else { 1 };
    let p: Vec<V3> = (0..=k).map(|i| { let a = i as f32 / k as f32; add(foot, add(mul(u, reach * a.powf(1.35)), [0., rise * a.powf(0.80), 0.])) }).collect();
    let n = cross(u, [0., 1., 0.]);
    for e in [-1.0f32, 1.0] { bent(m, &p, mul(n, e), w, t * 0.5, col, lod, seed); }
}
/// Iron lantern with a ribbed cage and an amber heart, hung by its ring at `o`. `s` = 1 is 0.7 m tall.
pub fn lantern(m: &mut Mesh, o: V3, s: f32, lod: u8) {
    let i = iron();
    let mut c = Mesh::default();
    let seg = if lod == 0 { 10 } else { 5 };
    c.mat = PLAIN;
    let l = |v: f32| mul(i, v);
    c.lathe(&[(0.0, -0.66, l(0.6), 0.), (0.06, -0.65, l(0.7), 0.), (0.09, -0.61, l(0.9), 0.), (0.155, -0.57, l(1.0), 0.), (0.165, -0.54, l(1.3), 0.), (0.13, -0.52, l(1.1), 0.), (0.0, -0.52, l(0.7), 0.)], seg, 0.0, 1);
    c.lathe(&[(0.0, -0.20, l(0.6), 0.), (0.14, -0.20, l(0.8), 0.), (0.185, -0.185, l(1.2), 0.), (0.15, -0.14, l(1.0), 0.), (0.075, -0.09, l(1.1), 0.), (0.055, -0.05, l(1.0), 0.), (0.0, -0.03, l(1.3), 0.)], seg, 0.0, 1);
    if lod == 0 {
        for k in 0..6 { let a = k as f32 / 6.0 * TAU; let q = |r: f32, y: f32| [a.cos() * r, y, a.sin() * r]; c.tube(&[(q(0.135, -0.53), 0.010), (q(0.160, -0.42), 0.010), (q(0.160, -0.30), 0.010), (q(0.135, -0.19), 0.010)], 4, l(1.0), 0., 1); }
        let p: Vec<(V3, f32)> = (0..=8).map(|k| { let a = k as f32 / 8.0 * TAU; ([a.sin() * 0.045, 0.01 - a.cos() * 0.045, 0.], 0.009) }).collect();
        c.tube(&p, 4, l(1.1), 0., 1);
    }
    let b = c.uv2.len();
    c.lathe(&[(0.09, -0.52, hex(0xffb35a), 0.), (0.118, -0.42, hex(0xffd68a), 0.), (0.118, -0.30, hex(0xffd68a), 0.), (0.09, -0.20, hex(0xffab50), 0.)], seg, 0.0, 1);
    for u in &mut c.uv2[b..] { u[0] = 9.0; }
    m.add(&c, Xf::at(o).scaled(s));
}
/// Wooden box or trough with plants spilling over its lip.
pub fn planter(m: &mut Mesh, o: V3, yaw: f32, w: f32, bloom: Option<C3>, lod: u8, seed: u32) {
    let mut c = Mesh::default();
    let t = mul(wood(), 0.92);
    c.mat = BEAM;
    for e in [-1.0f32, 1.0] {
        for r in 0..2 { block(&mut c, Xf::at([0., 0.04 + 0.19 * r as f32, e * 0.19]), [w, 0.18, 0.05], 0.015, 0.006, mul(t, 0.9 + 0.1 * r as f32), lod.min(1), seed + r); }
        block(&mut c, Xf::at([e * (w * 0.5 - 0.03), 0.04, 0.]), [0.05, 0.37, 0.36], 0.015, 0.004, mul(t, 0.85), lod.min(1), seed + 4);
        for z in [-0.2f32, 0.2] { block(&mut c, Xf::at([e * (w * 0.5 - 0.03), 0.0, z]), [0.09, 0.46, 0.09], 0.02, 0.004, mul(t, 1.06), lod.min(1), seed + 5); }
    }
    c.mat = PLAIN;
    c.quad([-w * 0.48, 0.34, 0.18], [w * 0.48, 0.34, 0.18], [w * 0.48, 0.34, -0.18], [-w * 0.48, 0.34, -0.18], hex(0x33261c), G0);
    let k = (w / 0.42).round().max(1.0) as usize;
    for q in 0..k { let x = ((q as f32 + 0.5) / k as f32 - 0.5) * w * 0.9; posy(&mut c, [x, 0.42, 0.02], [0.30, 0.34, 0.26], 12, if q % 3 != 1 { bloom } else { None }, lod, seed + q as u32); }
    if lod == 0 { creeper(&mut c, &[[-w * 0.45, 0.36, 0.22], [0., 0.30, 0.25], [w * 0.45, 0.34, 0.22]], [0., 0., 1.], 0.16, k * 4, seed); }
    m.add(&c, Xf::yaw(o, yaw, [1.; 3]));
}
const GX: f32 = 4.2;
const GZ: f32 = 3.4;
/// Timber overlook in the treetops, open towards +Z, wound with ivy.
pub fn gazebo(lod: u8) -> crate::places::Piece {
    use crate::walk::Bx;
    let mut p = crate::places::Piece::default();
    let solid = |b: &mut Vec<Bx>, c: V3, s: V3| b.push(Bx::span([c[0] - s[0] * 0.5, c[1], c[2] - s[2] * 0.5], [c[0] + s[0] * 0.5, c[1] + s[1], c[2] + s[2] * 0.5]));
    let (x, z) = (GX, GZ);
    let w = mul(wood(), 1.05);
    let up = [0.0f32, 1., 0.];
    let near = lod == 0;
    let m = &mut p.mesh;
    let b = &mut p.boxes;
    // deck: boards towards the view on joists, inside a heavy frame
    solid(b, [0., -0.22, 0.], [x * 2.0 + 0.8, 0.22, z * 2.0 + 0.8]);
    let n = if near { 28 } else { 1 };
    let ww = (x * 2.0 + 0.7) / n as f32;
    for k in 0..n { let xx = -x - 0.35 + ww * (k as f32 + 0.5); let j = hashf(k as i32, 2, 471); plank(m, [xx, -0.004 - 0.012 * j, -z - 0.42 - 0.03 * j], [0., 0., 1.], up, z * 2.0 + 0.90 + 0.10 * j, ww - if near { 0.018 } else { 0.0 }, 0.05, mul(w, 1.02), k as u32); }
    m.mat = PLAIN;
    m.quad([-x, -0.06, z], [x, -0.06, z], [x, -0.06, -z], [-x, -0.06, -z], mul(w, 0.22), G0);
    m.quad([-x, -0.10, -z], [x, -0.10, -z], [x, -0.10, z], [-x, -0.10, z], mul(w, 0.35), G0);
    for e in [-1.0f32, 1.0] {
        post(m, [-x - 0.55, -0.22, e * (z + 0.22)], [x + 0.55, -0.22, e * (z + 0.22)], 0.30, 0.22, mul(w, 0.88), lod.min(1), 5);
        post(m, [e * (x + 0.22), -0.22, -z - 0.5], [e * (x + 0.22), -0.22, z + 0.5], 0.30, 0.22, mul(w, 0.88), lod.min(1), 6);
    }
    for k in 0..5 { let zz = -z + z * 0.5 * k as f32; post(m, [-x, -0.24, zz], [x, -0.24, zz], 0.16, 0.24, mul(w, 0.55), 1, 9 + k); }
    // trunks that carry it, tied by crossed braces
    for sx in [-1.0f32, 0.0, 1.0] { for sz in [-1.0f32, 1.0] {
        limb(m, &[([sx * x * 1.02, -14.0, sz * z * 1.05], 0.30), ([sx * x + 0.05, -7.0, sz * z], 0.25), ([sx * x, -0.3, sz * z], 0.23)], if near { 10 } else { 5 }, mul(w, 0.72), 0.10, BARK, 1.4, 2);
        if sx < 0.5 { let (a, c) = ([sx * x, -4.6, sz * z], [(sx + 1.0) * x, -0.6, sz * z]); post(m, a, c, 0.16, 0.18, mul(w, 0.7), 1, 11); if near { post(m, [a[0], c[1], a[2] + 0.12], [c[0], a[1], c[2] + 0.12], 0.16, 0.18, mul(w, 0.66), 1, 12); } }
    } }
    // posts: stone shoe, square shaft, carved head, curved braces to the plate
    let posts = [[-x, z], [-x * 0.36, -z], [x, z], [-x, -z], [x, -z], [x * 0.36, -z], [-x, 0.], [x, 0.0f32]];
    for (k, q) in posts.iter().enumerate() {
        let k = k as u32;
        solid(b, [q[0], 0., q[1]], [0.30, 3.9, 0.30]);
        post(m, [q[0], 0.0, q[1]], [q[0], 3.92, q[1]], 0.30, 0.30, w, lod, 20 + k);
        m.mat = BEAM;
        block(m, Xf::at([q[0], 0.0, q[1]]), [0.44, 0.20, 0.44], 0.045, 0.006, mul(w, 0.85), lod, 30 + k);
        if near {
            block(m, Xf::at([q[0], 0.20, q[1]]), [0.38, 0.07, 0.38], 0.025, 0.004, mul(w, 1.05), 0, 31 + k);
            for (y, s) in [(2.86f32, 0.37f32), (3.60, 0.40), (3.72, 0.52)] { block(m, Xf::at([q[0], y, q[1]]), [s, 0.09 + 0.10 * (y > 3.7) as u8 as f32, s], 0.025, 0.004, mul(w, 1.06), 0, 32 + k); }
        }
        // braces only where there is a beam to meet
        if q[1].abs() > 0.1 { for e in [-1.0f32, 1.0] { if (q[0] + e).abs() < x { knee(m, [q[0] + e * 0.12, 2.90, q[1]], [e, 0., 0.], 0.95, 0.98, 0.17, 0.15, mul(w, 0.92), lod, 40 + k); } } }
        if q[0].abs() > x - 0.1 { for e in [-1.0f32, 1.0] { if (q[1] + e).abs() < z { knee(m, [q[0], 2.90, q[1] + e * 0.12], [0., 0., e], 0.95, 0.98, 0.17, 0.15, mul(w, 0.92), lod, 50 + k); } } }
    }
    for e in [-1.0f32, 1.0] {
        post(m, [-x - 0.75, 4.05, e * z], [x + 0.75, 4.05, e * z], 0.30, 0.28, mul(w, 0.98), lod.min(1), 61);
        post(m, [e * x, 4.05, -z - 0.75], [e * x, 4.05, z + 0.75], 0.30, 0.28, mul(w, 0.98), lod.min(1), 62);
    }
    // roof of split shakes on rafters
    let mut roof = Roof::new(x, z, 4.18, 2.55, SLATE, hex(0x7b6350));
    roof.ov = 0.24; roof.oz = 1.05; roof.sag = 0.10;
    roof.build(m, lod, 9);
    for k in 0..if near { 7 } else { 0 } { let zz = -z - 0.6 + (z * 2.0 + 1.2) * k as f32 / 6.0; for s in [-1.0f32, 1.0] { let q = |f: f32| [s * x * f, roof.y(f, zz) - 0.08, zz]; post(m, q(1.20), q(0.02), 0.13, 0.17, mul(w, 0.80), 1, 70 + k); } }
    // open trusses in both gables
    for e in [-1.0f32, 1.0] {
        let zz = e * z;
        post(m, [0., 4.10, zz], [0., 6.55, zz], 0.24, 0.24, w, lod.min(1), 80);
        for s in [-1.0f32, 1.0] { knee(m, [s * 2.4, 4.16, zz], [-s, 0., 0.], 2.3, 1.5, 0.18, 0.16, mul(w, 0.9), lod, 81); }
        if near { m.mat = BEAM; block(m, Xf::at([0., 4.86, zz]), [0.66, 0.66, 0.30], 0.05, 0.0, mul(w, 1.05), 0, 82); let c = m.col.len(); for f in [-1.0f32, 1.0] { star(m, [0., 5.19, zz + f * 0.153], [0., 0., f], 0.21, 0.05, mul(w, 1.25)); } for q in &mut m.col[c..] { q[3] = alpha(PLAIN); } }
    }
    // breastwork: sawn boards between two rails, open in the middle of the view side
    for (q, (a, c)) in [([-x, z], [-1.3f32, z]), ([1.3, z], [x, z]), ([-x, -z], [-x, z]), ([x, -z], [x, z])].into_iter().enumerate() {
        let l = (c[0] - a[0]).hypot(c[1] - a[1]);
        let d = [(c[0] - a[0]) / l, 0., (c[1] - a[1]) / l];
        let at = |t: f32, y: f32| [mix(a[0], c[0], t), y, mix(a[1], c[1], t)];
        post(m, at(0., 1.02), at(1., 1.02), 0.22, 0.10, mul(w, 1.08), lod.min(1), 90 + q as u32);
        for y in [0.90f32, 0.16] { post(m, at(0., y), at(1., y), 0.09, 0.12, mul(w, 0.92), 1, 91 + q as u32); }
        let out = cross(d, up);
        let k = (l / 0.215) as usize;
        if near { for i in 0..k { let t = (i as f32 + 0.5) / k as f32; if hashf(i as i32, q as i32, 472) > 0.96 { continue; } plank(m, add(at(t, 0.18), mul(out, 0.02)), up, out, 0.70, if i % 2 == 0 { 0.17 } else { 0.125 }, 0.035, mul(w, 0.94), (q * 50 + i) as u32); } }
        else { m.mat = PLANKS; for f in [-1.0f32, 1.0] { let i = m.pos.len() as u32; for (t, y) in [(0.0f32, 0.18f32), (1.0, 0.18), (1.0, 0.88), (0.0, 0.88)] { m.v(at(t, y), mul(out, f), [0.; 2], G0, mul(w, 0.85)); } face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3); } }
        // newel at the open ends
        if q < 2 { let e = if q == 0 { c } else { a }; post(m, [e[0], 0., e[1]], [e[0], 1.18, e[1]], 0.20, 0.20, w, lod.min(1), 95); m.mat = BEAM; block(m, Xf::at([e[0], 1.18, e[1]]), [0.28, 0.12, 0.28], 0.05, 0.0, mul(w, 1.08), lod.min(1), 96); }
        b.push(Bx::span([a[0].min(c[0]) - 0.1, 0., a[1].min(c[1]) - 0.1], [a[0].max(c[0]) + 0.1, 1.05, a[1].max(c[1]) + 0.1]));
    }
    // stair to the hillside behind
    for k in 0..8 { let k = k as f32; let c = [0., -0.24 * (k + 1.0) - 0.1, -z - 0.6 - 0.36 * k]; solid(b, c, [2.0, 0.1, 0.42]); plank(m, [-1.05, c[1] + 0.1, c[2]], [1., 0., 0.], up, 2.1, 0.40, 0.07, w, 100 + k as u32); }
    for e in [-1.0f32, 1.0] { post(m, [e * 0.98, -0.30, -z - 0.35], [e * 0.98, -2.25, -z - 3.30], 0.10, 0.30, mul(w, 0.72), 1, 110); }
    // seat along the back
    solid(b, [-2.6, 0., -2.6], [1.7, 0.5, 0.42]);
    plank(m, [-3.5, 0.48, -2.6], [1., 0., 0.], up, 1.8, 0.44, 0.07, mul(w, 1.1), 120);
    for q in [-3.3f32, -1.9] { post(m, [q, 0., -2.6], [q, 0.42, -2.6], 0.12, 0.34, mul(w, 0.8), 1, 121); }
    if near {
        lantern(m, [2.5, 3.86, z], 0.75, 0);
        planter(m, [-2.75, 0., z - 0.36], 0.0, 2.2, Some(hex(0xb9788c)), 0, 7);
        planter(m, [x - 0.36, 0., -1.75], PI * 0.5, 2.0, Some(hex(0xd9cba0)), 0, 8);
        m.mat = WEAVE;
        m.cube([0.3, 0., 0.9], [2.4, 0.03, 1.8], hex(0x6e3230));
        for k in 0..14 { let u = k as f32 / 13.0; m.with(PLAIN).cube([-0.9 + 2.4 * u, 0.0, 1.85], [0.05, 0.02, 0.14], hex(0xa98a62)); }
        m.mat = CLOTH;
        m.blob([1.0, 0.15, 0.6], [0.36, 0.13, 0.28], 14, hex(0x8f5f3a), 0.08, 1);
        book(m, [0.1, 0.03, 0.55], 0.5, 0.34, 0.25, 0.07, hex(0x3d4c4a));
    }
    // ivy: thick on the two posts beside the view, thinner elsewhere, trailing from the eaves
    let mut g = Rng::new(8);
    if lod < 2 {
        let f = |n: usize| if near { n } else { (n / 5).max(2) };
        for (k, q) in posts.iter().enumerate() {
            let full = q[0] > x - 0.1 && q[1] > -0.1;
            for (e, d) in [[1.0f32, 0., 0.], [-1., 0., 0.], [0., 0., 1.0f32], [0., 0., -1.]].into_iter().enumerate() {
                if !full && e % 2 == k % 2 { continue; }
                let o = |y: f32, s: f32| add([q[0], y, q[1]], add(mul(d, 0.17), mul(cross(d, up), s)));
                let path = [o(0.05, 0.05), o(1.2, -0.10), o(2.4, 0.10), o(3.4, -0.06), o(4.25, 0.12)];
                if near && e < 2 { let st: Vec<V3> = path.iter().rev().copied().collect(); root(m, &st, 0.05, hex(0x4e3b2a), 1, k as u32 + 3); }
                creeper(m, &path, d, if full { 0.42 } else { 0.24 }, f(if full { 44 } else { 14 }), (k * 4 + e) as u32 + 60);
            }
        }
        let v = [hex(0x2d5130), hex(0x8a9a3e)];
        // along the plates, then down in tongues
        for s in [-1.0f32, 1.0] { creeper(m, &[[s * (x + 0.2), 4.05, -z], [s * (x + 0.25), 4.10, 0.], [s * (x + 0.2), 4.05, z + 0.4]], [s, 0.2, 0.], 0.36, f(34), 130 + (s > 0.0) as u32); }
        for s in [-1.0f32, 1.0] { creeper(m, &[[s * (x + 0.4), 4.05, z + 0.2], [s * 2.9, 4.12, z + 0.22], [s * 1.9, 4.16, z + 0.22]], [0., 0.1, 1.], 0.32, f(22), 134 + (s > 0.0) as u32); }
        if near {
            for s in [-1.0f32, 1.0] { hanging(m, [s * (x + 0.75), 4.10, -z], [s * (x + 0.75), 4.10, z + 0.6], 11, (0.5, 1.9), v, 140 + (s > 0.0) as u32); hanging(m, [s * (x + 0.6), 4.15, z + 0.9], [s * 2.2, 4.4, z + 0.9], 6, (0.4, 1.7), v, 142 + (s > 0.0) as u32); }
            // it creeps over the roof as well
            for s in [-1.0f32, 1.0] { let q = |t: f32, zz: f32| [s * x * t, roof.y(t, zz) + 0.17, zz]; creeper(m, &[q(1.2, 2.6 + g.f()), q(0.95, 2.0), q(0.7, 2.6), q(0.45, 1.8)], norm([s * 0.5, 1., 0.]), 0.5, 26, 150 + (s > 0.0) as u32); }
        }
    }
    p
}

// ------------------------------------------------------------------ lagoon

/// Clinker-built boat with a high carved prow, lantern and paddle; bow towards -Z. Thwart top at 0.29 m.
pub fn boat(lod: u8) -> crate::places::Piece {
    use crate::walk::Bx;
    let mut p = crate::places::Piece::default();
    let m = &mut p.mesh;
    let c = hex(0x4b3830);
    let near = lod == 0;
    let half = |u: f32| 0.82 * (1.0 - u.abs().powf(2.5)).max(0.0).powf(0.72);
    let keel = |u: f32| -0.24 + 0.30 * u.abs().powi(5);
    let sheer = |u: f32| 0.46 + 0.50 * u.abs().powf(2.3) + if u < 0.0 { 0.62 * (-u).powi(5) } else { 0.10 * u.powi(4) };
    let at = |u: f32, s: f32, out: f32| { let (w, k, h) = (half(u), keel(u), sheer(u)); [(w + 0.018 + out) * s.powf(0.52), k + (h - k) * s.powf(1.45), 3.0 * u - 0.10 * (-u).max(0.0).powi(3) * s] };
    let nu = if near { 20 } else { 8 };
    let ns = if near { 7 } else { 2 };
    m.mat = BEAM;
    for e in [-1.0f32, 1.0] {
        let flip = |v: V3| [v[0] * e, v[1], v[2]];
        for k in 0..ns {
            let (s0, s1) = (k as f32 / ns as f32, (k + 1) as f32 / ns as f32);
            let t = mul(c, (0.74 + 0.36 * s1) * (0.92 + 0.16 * hashf(k as i32, (e > 0.0) as i32, 481)));
            let uv = |a: f32, b: f32| [b * 0.9 + 0.05, a * 2.6 + k as f32 * 0.37];
            // each strake laps over the one below
            skin(m, nu, 1, uv, [e, -0.2, 0.], |_, b| mul(t, 0.92 + 0.22 * b), |a, b| flip(at(a * 2.0 - 1.0, mix(s0, s1, b), if near { mix(0.024, 0.0, b) } else { 0.0 })));
            if near && k > 0 { skin(m, nu, 1, uv, [e * 0.3, -1., 0.], |_, _| mul(t, 0.40), |a, b| flip(at(a * 2.0 - 1.0, s0, mix(0.0, 0.024, b)))); }
        }
        // inside
        skin(m, nu / 2, if near { 4 } else { 1 }, |a, b| [b, a * 2.6], [-e, 0.4, 0.], |_, b| mul(c, 0.55 + 0.62 * b), |a, b| { let v = at(a * 1.96 - 0.98, b, -0.05); flip([v[0].max(0.0), v[1] + 0.015, v[2]]) });
        // rail
        let r: Vec<(V3, f32)> = (0..=nu).map(|k| { let u = k as f32 / nu as f32 * 2.0 - 1.0; let v = at(u, 1.0, -0.005); (flip([v[0], v[1] + 0.01, v[2]]), 0.042) }).collect();
        limb(m, &r, if near { 7 } else { 4 }, mul(c, 1.30), 0.05, BEAM, BEAM_M, 4);
        if near { for k in 0..8 { let u = -0.78 + 1.56 * k as f32 / 7.0; let q: Vec<V3> = (0..=5).map(|i| { let v = at(u, 0.04 + 0.94 * i as f32 / 5.0, -0.055); flip([v[0].max(0.0), v[1] + 0.02, v[2]]) }).collect(); bent(m, &q, [-e, 0.25, 0.], 0.075, 0.045, mul(c, 0.95), 0, 20 + k); } }
    }
    // floor boards and thwarts
    for k in 0..if near { 5 } else { 1 } { let x = if near { -0.36 + 0.18 * k as f32 } else { 0.0 }; plank(m, [x, 0.0, -1.9 + 0.1 * (k % 2) as f32], [0., 0., 1.], [0., 1., 0.], 3.9 - 0.2 * (k % 2) as f32, if near { 0.165 } else { 0.86 }, 0.03, mul(c, 1.12), 30 + k); }
    for (k, z) in [-1.3f32, 0.3, 1.6].into_iter().enumerate() {
        let w = half(z / 3.0) - 0.03;
        plank(m, [-w, 0.29, z], [1., 0., 0.], [0., 1., 0.], w * 2.0, 0.32, 0.055, mul(c, 1.42), 40 + k as u32);
        if near { for e in [-1.0f32, 1.0] { knee(m, [e * (w - 0.02), 0.60, z], [-e, 0., 0.], 0.26, -0.30, 0.10, 0.07, mul(c, 1.1), 1, 44); } }
    }
    // stem: rises, swells, and rolls into a scroll that looks back over the boat
    let sweep = |p: &[(V3, f32)], flat: f32, m: &mut Mesh, col: C3, seg: usize| { let b = m.pos.len(); limb(m, p, seg, col, 0.0, BEAM, 1.2, 3); for v in &mut m.pos[b..] { v[0] *= flat; } };
    let mut stem: Vec<(V3, f32)> = vec![([0., -0.30, -2.55], 0.05), ([0., -0.10, -2.88], 0.10), ([0., 0.45, -3.06], 0.115), ([0., 1.0, -3.17], 0.12), ([0., 1.45, -3.33], 0.115), ([0., 1.80, -3.52], 0.125)];
    let n = if near { 14 } else { 5 };
    for k in 1..=n { let t = k as f32 / n as f32; let a = 2.75 - t * 7.6; let r = mix(0.29, 0.055, t.powf(0.8)); stem.push(([0., 2.02 + a.sin() * r, -3.38 + a.cos() * r * 1.05], mix(0.112, 0.035, t))); }
    sweep(&stem, 0.72, m, mul(c, 1.05), if near { 9 } else { 5 });
    sweep(&[([0., -0.24, 2.6], 0.05), ([0., 0.0, 2.90], 0.09), ([0., 0.6, 3.03], 0.095), ([0., 1.12, 3.16], 0.085), ([0., 1.34, 3.30], 0.07), ([0., 1.40, 3.44], 0.03)], 0.75, m, mul(c, 1.05), if near { 8 } else { 4 });
    if near {
        // leaves cut into the stem, the old star, and a lashing of rope
        for (y, z, a) in [(0.62f32, -3.16f32, 0.05f32), (1.02, -3.24, 0.12), (1.40, -3.38, 0.22)] { let b = m.pos.len(); acanthus(m, [0., y, z], [0., 0., -1.], 0.42, 0.20, a, 1.4, mul(c, 1.25), 0); for v in &mut m.pos[b..] { v[2] += 0.02; } }
        for e in [-1.0f32, 1.0] { let b = m.col.len(); star(m, [e * 0.092, 2.02, -3.37], [e, 0., 0.], 0.115, 0.035, mul(c, 1.7)); for q in &mut m.col[b..] { q[3] = alpha(PLAIN); } }
        let rope = hex(0x9a8563);
        for k in 0..5 { let y = 1.16 + 0.045 * k as f32; let p: Vec<(V3, f32)> = (0..=10).map(|i| { let a = i as f32 / 10.0 * TAU; ([a.cos() * 0.115, y + 0.012 * a.sin(), -3.225 - 0.38 * (y - 1.16) + a.sin() * 0.145], 0.021) }).collect(); m.with(PLAIN).tube(&p, 5, mul(rope, 0.85 + 0.05 * k as f32), 0., 1); }
        root(m, &[[0.10, 1.18, -3.18], [0.16, 0.95, -3.14], [0.13, 0.70, -3.16], [0.16, 0.52, -3.12]], 0.024, rope, 1, 3);
        // coil on the fore boards
        for k in 0..4 { let r = 0.21 - 0.012 * (k % 2) as f32; let p: Vec<(V3, f32)> = (0..=14).map(|i| { let a = i as f32 / 14.0 * TAU; ([a.cos() * r + 0.02, 0.035 + 0.045 * k as f32, a.sin() * r - 2.0], 0.026) }).collect(); m.with(PLAIN).tube(&p, 5, mul(rope, 0.8 + 0.08 * k as f32), 0., 1); }
    }
    // lantern on a crook lashed to the fore thwart
    root(m, &[[0., 0.05, -2.42], [0.02, 1.0, -2.56], [0., 1.85, -2.60], [0., 2.42, -2.42], [0., 2.52, -2.08], [0., 2.38, -1.86]], 0.062, mul(c, 1.35), lod, 5);
    lantern(m, [0., 2.33, -1.85], 0.95, lod);
    // paddle over the side: shaft, then a leaf-shaped blade
    let (a, b) = ([0.42f32, 0.60, 0.35], [1.46f32, 0.17, 1.86]);
    let d = norm(sub(b, a));
    limb(m, &[(sub(a, mul(d, 0.35)), 0.034), (sub(a, mul(d, 0.28)), 0.026), (a, 0.026), (b, 0.026)], if near { 7 } else { 4 }, mul(c, 1.5), 0.0, BEAM, 1.0, 1);
    let side = norm(cross(d, [0.3, 1., 0.]));
    let nn = cross(side, d);
    m.mat = BEAM;
    for e in [-1.0f32, 1.0] { skin(m, 2, if near { 6 } else { 2 }, |u, v| [u, v * 0.4], mul(nn, e), |u, v| mul(c, 1.25 + 0.35 * (1.0 - (u * 2.0 - 1.0).abs()) + 0.1 * v), |u, v| { let q = u * 2.0 - 1.0; let w = 0.125 * (0.22 + 0.78 * smooth(0.0, 0.42, v)) * (1.0 - v.powi(5)).max(0.0).sqrt(); add(add(b, mul(d, v * 0.78 - 0.08)), add(mul(side, q * w), mul(nn, e * 0.018 * (1.0 - q * q)))) }); }
    if near {
        // pack, rolled blanket and a tied bundle by the stern
        m.mat = CLOTH;
        m.blob([-0.12, 0.27, 2.02], [0.30, 0.26, 0.22], 14, hex(0x4a3b3e), 0.14, 2);
        m.blob([0.26, 0.17, 2.14], [0.19, 0.16, 0.18], 12, hex(0x5f5340), 0.18, 5);
        limb(m, &[([-0.44, 0.56, 1.96], 0.02), ([-0.43, 0.56, 1.96], 0.105), ([0.20, 0.55, 1.98], 0.105), ([0.21, 0.55, 1.98], 0.02)], 10, hex(0x43566e), 0.05, CLOTH, 0.8, 2);
        for x in [-0.30f32, 0.06] { let p: Vec<(V3, f32)> = (0..=8).map(|i| { let a = i as f32 / 8.0 * TAU; ([x, 0.555 + a.cos() * 0.112, 1.97 + a.sin() * 0.112], 0.013) }).collect(); m.with(PLAIN).tube(&p, 4, hex(0x33261f), 0., 1); }
    }
    p.boxes.push(Bx::span([-0.7, -0.4, -2.4], [0.7, 0.05, 2.4]));
    for s in [-1.0f32, 1.0] { p.boxes.push(Bx::span([s * 0.66, -0.4, -2.2], [s * 0.8, 0.45, 2.2])); }
    p
}
/// Lotus on its stalk: cupped petals, warm at the heart and rose at the tips, round a ring of stamens.
pub fn lotus(far: bool) -> Mesh {
    let mut m = Mesh::default();
    let (heart, mid, tip) = (hex(0xffe2a4), hex(0xf0a4ae), hex(0xd95f8c));
    let hue = |t: f32| if t < 0.45 { lerp(heart, mid, smooth(0.05, 0.45, t)) } else { lerp(mid, tip, smooth(0.45, 1.0, t)) };
    let glow = |t: f32| mix(1.55, 0.36, smooth(0.0, 0.75, t));
    let rings: &[(usize, f32, f32, f32)] = if far { &[(5, 0.32, 0.78, 0.34), (8, 0.92, 1.04, 0.34)] } else { &[(5, 0.12, 0.62, 0.19), (7, 0.44, 0.86, 0.235), (8, 0.80, 1.02, 0.265), (8, 1.16, 1.06, 0.27)] };
    for (r, &(n, tilt, len, wide)) in rings.iter().enumerate() {
        for k in 0..n {
            let j = hashf(k as i32, r as i32, 491);
            let a = (k as f32 + 0.5 * (r % 2) as f32 + 0.16 * (j - 0.5)) / n as f32 * TAU;
            let (out, side) = ([a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
            let (len, tilt) = (len * (0.93 + 0.14 * j), tilt + 0.10 * (j - 0.5));
            // leaves the heart flat, then cups upwards
            let rib = |t: f32| { let (mut x, mut y) = (0.07f32, 0.44 - 0.035 * r as f32); let q = 8; for i in 0..q { let u = (i as f32 + 0.5) / q as f32 * t; let f = tilt + 0.32 - 0.80 * u; x += f.sin() * len * t / q as f32; y += f.cos() * len * t / q as f32; } (x, y) };
            let at = |s: f32, t: f32| { let q = s * 2.0 - 1.0; let (x, y) = rib(t); let w = wide * (0.30 + 0.70 * smooth(0.0, 0.50, t)) * (1.0 - smooth(0.52, 1.0, t).powf(1.5)); let lift = 0.26 * q * q * w; add(add(mul(out, x - lift * tilt.cos()), mul(side, q * w)), [0., y + lift * tilt.sin(), 0.]) };
            if far {
                let nn = norm(add(mul(out, 0.45), [0., 0.85, 0.]));
                let b = m.pos.len() as u32;
                for (s, t) in [(0.5f32, 0.0f32), (0.0, 0.5), (1.0, 0.5), (0.5, 1.0)] { m.v(at(s, t), nn, [0.; 2], [glow(t), 0.], hue(t)); }
                m.idx.extend([b, b + 1, b + 2, b + 1, b + 3, b + 2, b, b + 2, b + 1, b + 1, b + 2, b + 3]);
                continue;
            }
            let (nu, nv) = (2usize, 3usize);
            for (face_in, dark) in [(1.0f32, 1.0f32), (-1.0, 0.84)] {
                let b = m.pos.len();
                let dir = add(mul(out, -tilt.cos() * face_in), [0., (tilt.sin() + 0.25) * face_in, 0.]);
                skin(&mut m, nu, nv, |s, t| [s, t], dir, |s, t| mul(hue(t), dark * if (s - 0.5).abs() < 0.1 { 1.06 } else { 0.90 }), at);
                for i in b..m.pos.len() { let t = ((i - b) / (nu + 1)) as f32 / nv as f32; m.uv2[i][0] = glow(t) * if face_in > 0.0 { 1.0 } else { 0.62 }; }
            }
        }
    }
    if far { return m; }
    let b = m.uv2.len();
    m.lathe(&[(0.03, 0.36, hex(0xe8b24e), 0.), (0.085, 0.50, hex(0xf6c860), 0.), (0.10, 0.56, hex(0xffe08a), 0.), (0.0, 0.575, hex(0xffe9a8), 0.)], 7, 0., 1);
    for k in 0..14 { let a = k as f32 / 14.0 * TAU; let r = 0.17 + 0.035 * (k % 3) as f32; let p = |r: f32, y: f32, d: f32| [(a + d).cos() * r, y, (a + d).sin() * r]; let i = m.v(p(0.08, 0.42, -0.10), [0., 1., 0.], [0.; 2], G0, hex(0xffd060)); m.v(p(0.08, 0.42, 0.10), [0., 1., 0.], [0.; 2], G0, hex(0xffd060)); m.v(p(r, 0.70 - 0.05 * (k % 2) as f32, 0.0), [0., 1., 0.], [0.; 2], G0, hex(0xfff0b0)); m.idx.extend([i, i + 1, i + 2, i, i + 2, i + 1]); }
    for u in &mut m.uv2[b..] { u[0] = 1.69; }
    m.tube(&[([0.05, -1.6, 0.03], 0.045), ([0.03, -0.4, 0.], 0.045), ([0., 0.43, 0.], 0.06)], 5, hex(0x35604a), 0., 1);
    m
}
/// Lotus leaf: notched, veined, its rim turned up in waves so that it reads from the side.
pub fn lilypad(far: bool) -> Mesh {
    let mut m = Mesh::default();
    let c = hex(0x27545c);
    let n = if far { 10u32 } else { 26 };
    let i = m.v([0., 0.015, 0.], [0., 1., 0.], [0.5, 0.5], G0, mul(c, 1.25));
    let rows: &[(f32, f32, f32, f32)] = if far { &[(1.0, 0.07, 1.10, 0.35)] } else { &[(0.50, 0.012, 0.92, 0.05), (0.86, 0.035, 0.98, 0.35), (1.0, 0.17, 1.55, 0.95)] };
    let w = rows.len() as u32 + if far { 0 } else { 1 };
    for k in 0..=n {
        let a = 0.13 + k as f32 / n as f32 * (TAU - 0.26);
        let e = if k == 0 || k == n { 0.86 } else { 1.0 };
        let wave = (a * 3.0 + 0.6).sin() * 0.6 + (a * 7.0).sin() * 0.4;
        // every other ray is a vein
        let v = if k % 2 == 0 { 1.18 } else { 0.86 };
        for (q, (r, y, k, tilt)) in rows.iter().enumerate() {
            let lift = y * if q == rows.len() - 1 { 0.75 + 0.75 * wave.max(-0.8) } else { 1.0 } + 0.02 * wave * r;
            let rr = r * e * (1.0 - 0.04 * wave * r);
            m.v([a.cos() * rr, lift, a.sin() * rr], norm([-a.cos() * tilt, 1.0, -a.sin() * tilt]), G0, G0, mul(c, k * mix(v, 1.0, r * r * 0.7)));
        }
        if !far { m.v([a.cos() * 0.92 * e, -0.06, a.sin() * 0.92 * e], norm([a.cos(), -0.1, a.sin()]), G0, G0, mul(c, 0.50)); }
        if k > 0 {
            let b = i + 1 + (k - 1) * w;
            m.tri(i, b + w, b);
            for q in 0..w - 1 { m.tri(b + q, b + w + q, b + q + 1); m.tri(b + q + 1, b + w + q, b + w + q + 1); }
        }
    }
    m
}

/// Models shown by the studio under the name `magia/NAME:LOD`. Second mesh: foliage for the leaf shader, may be empty.
pub fn model(name: &str, lod: u8) -> Option<(Mesh, Mesh)> {
    let mut m = Mesh::default();
    let o = [0.0f32; 3];
    match name {
        "coluna" => column(&mut m, o, 15.0, 1.7, old_stone(), lod, 3),
        "capitel" => capital(&mut m, [0., 0.02, 0.], 0.5, 1.05, old_stone(), lod, 3),
        "arco" => arch(&mut m, [-6., 0., 0.], [6., 0., 0.], 8.0, 3.2, 0.8, 3, old_stone(), lod, 5),
        "estrela" => star(&mut m, [0., 1.5, 0.], [0., 0., 1.], 1.0, 0.18, old_stone()),
        "cristal0" | "cristal1" | "cristal2" | "cristal3" => m = cluster(name.as_bytes()[7] as u32 - 48, lod),
        "matriz0" | "matriz1" | "matriz2" | "matriz3" => m = matrix_rock(name.as_bytes()[6] as u32 - 48, lod),
        "guardiao" => guardian(&mut m, Xf::at(o), 6.2, 1.0, hex(0x877f90), lod, 7),
        "templo" => m = temple(lod),
        "mirante" => m = gazebo(lod).mesh,
        "barco" => m = boat(lod).mesh,
        "lotus" => m = lotus(lod > 0),
        "folha" => m = lilypad(lod > 0),
        "lampiao" => lantern(&mut m, [0., 0.7, 0.], 1.0, lod),
        "jardineira" => planter(&mut m, o, 0.0, 2.2, Some(hex(0xb9788c)), lod, 7),
        "pinaculo" => pinnacle(&mut m, o, 1.0, 4.0, old_stone(), lod, 3),
        "vaso" => urn(&mut m, o, 0.6, old_stone(), lod),
        "vale" => { let v = vale(&|_, _| 0.0); m = if lod == 0 { v.near } else { v.far }; }
        _ => return None,
    }
    Some((m, Mesh::default()))
}
