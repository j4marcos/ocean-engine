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
pub fn old_stone() -> C3 { hex(0xc6b497) }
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
    let (nu, nv) = [(4usize, 9usize), (2, 4), (1, 2)][lod as usize];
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
    let notch = |t: f32| if lod > 0 || t > 0.95 { 0.94 } else { [0.66f32, 1.02, 1.0][((t * 9.0).round() as usize) % 3] };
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
    let paint = |s: f32, t: f32| { let q = (s * 2.0 - 1.0).abs(); cool(col, (0.50 + 0.60 * smooth(0.05, 0.85, t)) * if q < 0.2 { 1.12 } else if q > 0.8 { if notch(t) < 0.7 { 0.60 } else { 1.04 } } else { 0.74 }) };
    skin(m, nu, nv, |s, t| [s, t], add(out, [0., 0.35, 0.]), paint, |s, t| f(s, t, 0.0));
    if lod == 0 { skin(m, 2, 3, |s, t| [s, t], [0., -1., 0.], |_, _| cool(col, 0.46), |s, t| f(s, mix(0.58, 1.0, t), -wide * 0.05)); }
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
                let n = if lod == 0 { 14 } else { 6 };
                let pts: Vec<(V3, f32)> = (0..=n).map(|q| {
                    let t = q as f32 / n as f32;
                    let (x, y) = if t < 0.4 { let u = t / 0.4; (r * mix(1.02, 1.62, u * u), h * mix(0.42, 0.77, u)) } else { let u = (t - 0.4) / 0.6; let g = PI * 0.5 - u * 7.2; let q = h * mix(0.12, 0.02, u); (r * 1.62 + g.cos() * q, h * 0.77 - h * 0.12 + g.sin() * q) };
                    (add(add(mul(d, x), mul(s, r * mix(0.30, 0.05, (t * 2.0).min(1.0)))), [0., y, 0.]), r * mix(0.12, 0.06, t))
                }).collect();
                c.mat = PLAIN;
                let b = c.col.len();
                c.tube(&pts, if lod == 0 { 6 } else { 4 }, mul(col, 1.02), 0.0, 1);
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
    block(&mut c, Xf::at([0., 0., 0.]), [r * 3.3, r * 0.42, r * 3.3], r * 0.07, 0.02, cool(col, 0.92), lod, seed * 9 + 1);
    let foot = r * 1.12;
    let f = r * 0.42;
    let prof: Vec<(f32, f32, C3)> = [(1.52f32, 0.0f32, 0.62f32), (1.58, 0.10, 0.80), (1.56, 0.22, 0.95), (1.46, 0.30, 1.0), (1.30, 0.34, 0.66), (1.24, 0.42, 0.62), (1.30, 0.50, 0.90), (1.36, 0.58, 1.0), (1.30, 0.66, 1.02), (1.10, 0.70, 0.75)].iter().enumerate().filter(|(k, _)| lod < 2 || k % 3 == 0).map(|(_, p)| (p.0 * r, f + p.1 * r, cool(col, p.2))).collect();
    round(&mut c, &prof, seg, ROCK, STONE_M, seed);
    let cap = r * 1.95;
    let (y0, y1) = (foot, h - cap);
    let taper = |y: f32| r * (1.0 - 0.09 * smooth(0.0, 1.0, (y - y0) / (y1 - y0)));
    {
        // plain, carved, plain, carved ... shares of the shaft
        let share: &[f32] = if lod > 1 { &[1.0] } else { &[0.13, 0.20, 0.09, 0.20, 0.09, 0.20, 0.09] };
        let mut y = y0;
        for (k, s) in share.iter().enumerate() {
            let yy = y + s * (y1 - y0);
            let carved = k % 2 == 1 || lod > 1;
            for e in 0..8 {
                let j = hashf(seed as i32 * 3 + e, k as i32, 402);
                let a = e as f32 * PI * 0.25;
                let (d, t) = ([a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
                let tone = mul(col, 0.92 + 0.14 * j);
                let strip = if carved { VINE } else { SMOOTH };
                c.mat = CARVED;
                let hw = |y: f32| taper(y) * 0.93 * 0.4142;
                let inset = if carved { 0.955 } else { 1.0 };
                let vm = carve_v(strip, hw(y) * 2.0 * 0.8);
                sheet(&mut c, if lod == 0 { 2 } else { 1 }, 1, |p, q| {
                    let yh = mix(y, yy, q);
                    let x = p * 2.0 - 1.0;
                    Vert { p: add(add(mul(d, taper(yh) * 0.93 * inset), mul(t, x * hw(yh))), [0., yh, 0.]), n: norm(add(d, mul(t, x * 0.12))), uv: [mix(STRIPS[strip].0, STRIPS[strip].1, p), (yh - y) * vm + j * 5.0], c: cool(tone, if carved { 0.94 } else { 0.98 }) }
                });
                // slender shaft on every edge
                let a = a + PI * 0.125;
                let g = [a.cos(), 0., a.sin()];
                let gs = [-a.sin(), 0., a.cos()];
                let rr = r * if carved { 0.105 } else { 0.085 };
                c.mat = CARVED;
                sheet(&mut c, if lod == 0 { 4 } else { 2 }, 1, |p, q| { let yh = mix(y, yy, q); let b = (p - 0.5) * 3.4; let n = add(mul(g, b.cos()), mul(gs, b.sin())); Vert { p: add(add(mul(g, taper(yh) * 0.945), mul(n, rr)), [0., yh, 0.]), n, uv: [mix(STRIPS[SMOOTH].0, STRIPS[SMOOTH].1, p), yh * 0.45 + j * 3.0], c: cool(tone, 0.80 + 0.28 * b.cos()) } });
            }
            if k + 1 < share.len() { let w = r * 0.20; ring(&mut c, taper(yy) * 0.97, r * 0.13, yy - w * 0.5, yy + w * 0.5, if k % 2 == 0 { PLAIT } else { EGGS }, col, seg, lod); }
            y = yy;
        }
    }
    capital(&mut c, [0., y1, 0.], r * 0.92, cap, col, lod, seed);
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
        let mut band = |m: &mut Mesh, r0: f32, s0: f32, r1: f32, s1: f32, dr: f32, ds: f32, k: usize, mat: u8, sh: [f32; 2]| {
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
    let p = |k: usize| { let a = k as f32 / 16.0 * TAU; let q = if k % 2 == 0 { if k % 4 == 0 { r } else { r * 0.80 } } else { r * 0.42 }; add(c, add(mul(x, a.sin() * q), mul(y, a.cos() * q))) };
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
    let seg = 16;
    for k in 0..seg {
        let q = |k: usize, f: f32, h: f32| { let a = k as f32 / seg as f32 * TAU; add(c, add(add(mul(x, a.sin() * r * f), mul(y, a.cos() * r * f)), mul(n, h * d))) };
        let v = |k: usize| k as f32 / 16.0 * 3.0;
        let s = STRIPS[PLAIT];
        plate(m, [q(k, 1.06, 0.1), q(k + 1, 1.06, 0.1), q(k + 1, 1.36, 0.1), q(k, 1.36, 0.1)], n, [[s.0, v(k)], [s.0, v(k + 1)], [s.1, v(k + 1)], [s.1, v(k)]], [mul(col, 0.95); 4]);
    }
    m.mat = was;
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
        _ => return None,
    }
    Some((m, Mesh::default()))
}
