//! Architecture, rocks, crystals, lotus, wizard and cat. Everything is built from code.
use crate::mesh::*;
use crate::noise::*;
use std::f32::consts::{PI, TAU};

const G0: [f32; 2] = [0.0, 0.0];
const LIT: [f32; 2] = [1.0, 0.0];

fn wall() -> C3 { hex(0xeee2c8) }
fn stone() -> C3 { hex(0xd9cdb4) }
fn roof() -> C3 { hex(0xb9674a) }
fn timber() -> C3 { hex(0x6a4a34) }

fn window(m: &mut Mesh, c: V3, right: V3, w: f32, h: f32) {
    let up = [0., h * 0.5, 0.];
    let r = mul(right, w * 0.5);
    let n = norm(cross(right, [0., 1., 0.]));
    let c = add(c, mul(n, 0.07));
    m.quad(sub(sub(c, r), up), sub(add(c, r), up), add(add(c, r), up), add(sub(c, r), up), hex(0x3b4a5c), LIT);
}


/// Round tower with cone spire. Used for the castle and for city accents.
pub fn tower(r: f32, h: f32, spire: f32, slate: C3) -> Mesh {
    let mut m = Mesh::default();
    let s = stone();
    let w = wall();
    m.lathe(&[(r * 1.18, -14.0, s, 0.), (r * 1.1, 0.0, s, 0.), (r, h * 0.12, w, 0.), (r * 0.94, h * 0.84, w, 0.), (r * 1.2, h * 0.9, s, 0.), (r * 1.24, h * 0.99, s, 0.), (r * 1.24, h, s, 0.)], 14, 0.0, 1);
    m.lathe(&[(r * 1.42, h * 0.985, slate, 0.), (r * 0.8, h + spire * 0.32, slate, 0.), (r * 0.34, h + spire * 0.7, slate, 0.), (0.02, h + spire, slate, 0.)], 14, 0.0, 1);
    m.lathe(&[(r * 0.05, h + spire * 0.96, hex(0xd9b45a), 0.), (r * 0.03, h + spire * 1.18, hex(0xd9b45a), 0.)], 5, 0.0, 1);
    let rows = (h / (r * 2.2)).max(1.0) as usize;
    for k in 0..rows {
        let y = h * (0.2 + 0.62 * k as f32 / rows as f32);
        for q in 0..5 {
            let a = q as f32 / 5.0 * TAU + k as f32 * 0.5;
            let rr = r * (1.0 - 0.06 * y / h) * 1.0;
            window(&mut m, [a.cos() * rr, y, a.sin() * rr], [a.sin(), 0., -a.cos()], r * 0.2 + 0.25, r * 0.42 + 0.5);
        }
    }
    m
}

pub fn castle() -> Mesh {
    let mut m = Mesh::default();
    let mut rng = Rng::new(71);
    let slate = hex(0x9a5a45);
    let blue = hex(0x5d7488);
    // stepped keep
    for (r, y, h, n, tr) in [(74.0, 0.0, 26.0, 11, 7.5), (52.0, 20.0, 36.0, 9, 6.5), (32.0, 50.0, 42.0, 7, 5.6), (17.0, 86.0, 40.0, 5, 4.2)] {
        let s = stone();
        let w = wall();
        m.lathe(&[(r * 1.08, y - 22.0, s, 0.), (r, y + 2.0, s, 0.), (r * 0.965, y + h * 0.9, w, 0.), (r * 1.02, y + h * 0.92, s, 0.), (r * 1.02, y + h, s, 0.), (r * 0.5, y + h, s, 0.)], n * 4, 0.0, 1);
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU + y * 0.03;
            let th = h * rng.range(1.15, 1.75);
            let t = tower(tr * rng.range(0.8, 1.15), th, tr * rng.range(3.2, 4.6), if k % 3 == 1 { blue } else { slate });
            m.add(&t, Xf::yaw([a.cos() * r, y, a.sin() * r], a, [1.; 3]));
            // buttress halls between towers
            let b = a + PI / n as f32;
            let hs = crate::town::house(k % 3).far;
            m.add(&hs, Xf::yaw([b.cos() * r * 0.98, y + h * 0.5, b.sin() * r * 0.98], -b + PI * 0.5, [1.5, 1.7, 1.2]));
            for q in 0..3 {
                window(&mut m, [b.cos() * r * 0.985, y + h * (0.25 + 0.2 * q as f32), b.sin() * r * 0.985], [b.sin(), 0., -b.cos()], 1.6, 3.4);
            }
        }
    }
    m.add(&tower(9.5, 92.0, 58.0, slate), Xf::at([0., 104.0, 0.]));
    for (a, h) in [(0.4f32, 60.0), (2.4, 74.0), (4.5, 50.0)] {
        m.add(&tower(4.4, h, 30.0, blue), Xf::at([a.cos() * 13.0, 118.0, a.sin() * 13.0]));
    }
    m
}

/// Stone bridge along +Z from 0 to len, deck at y=0.
pub fn bridge(len: f32, depth: f32) -> Mesh {
    let mut m = Mesh::default();
    let s = stone();
    m.cube([0., -3.0, len * 0.5], [11.0, 3.0, len], s);
    for x in [-5.2, 5.2] { m.cube([x, 0., len * 0.5], [0.8, 1.5, len], mul(s, 0.92)); }
    let n = (len / 46.0).round() as usize;
    let sp = len / n as f32;
    for k in 0..=n {
        let z = k as f32 * sp;
        m.cube([0., -depth, z], [9.0, depth - 2.0, 6.5], mul(s, 0.95));
        if k % 2 == 0 {
            m.add(&tower(2.1, 7.0, 6.0, roof()), Xf::at([-5.6, 0., z]));
            m.add(&tower(2.1, 7.0, 6.0, roof()), Xf::at([5.6, 0., z]));
        }
        if k == n { continue; }
        // arch: filled spandrels
        let seg = 10;
        for q in 0..seg {
            let f = |q: usize| { let t = q as f32 / seg as f32 * 2.0 - 1.0; (z + sp * 0.5 + t * (sp * 0.5 - 3.2), -3.0 - (sp * 0.5) * (1.0 - (1.0 - t * t).max(0.0).sqrt())) };
            let ((z0, y0), (z1, y1)) = (f(q), f(q + 1));
            for sx in [4.4f32, -4.4] {
                let (a, b, c, d) = ([sx, y0, z0], [sx, y1, z1], [sx, -2.9, z1], [sx, -2.9, z0]);
                if sx > 0.0 { m.quad(b, a, d, c, s, G0) } else { m.quad(a, b, c, d, s, G0) }
            }
            m.quad([-4.4, y0, z0], [-4.4, y1, z1], [4.4, y1, z1], [4.4, y0, z0], mul(s, 0.8), G0);
        }
    }
    m
}

pub fn lighthouse() -> Mesh {
    let mut m = Mesh::default();
    let (w, t) = (wall(), hex(0x3c6470));
    m.lathe(&[(9.0, -8.0, stone(), 0.), (8.0, 2.0, stone(), 0.), (6.6, 4.0, w, 0.), (4.9, 34.0, w, 0.), (6.4, 36.0, timber(), 0.), (6.4, 37.2, timber(), 0.), (3.6, 37.3, timber(), 0.)], 16, 0.0, 1);
    m.lathe(&[(3.5, 37.2, t, 0.), (3.5, 43.0, t, 0.)], 10, 0.0, 1);
    for k in m.uv2.len() - 22..m.uv2.len() { m.uv2[k] = [2.5, 0.]; }
    m.lathe(&[(4.8, 42.8, roof(), 0.), (2.6, 46.0, roof(), 0.), (0.05, 51.0, roof(), 0.)], 10, 0.0, 1);
    for k in 0..10 { let a = k as f32 / 10.0 * TAU; m.tube(&[([a.cos() * 3.6, 37.0, a.sin() * 3.6], 0.14), ([a.cos() * 3.6, 43.0, a.sin() * 3.6], 0.14)], 4, timber(), 0.0, 1); }
    m
}

fn column(m: &mut Mesh, o: V3, h: f32, r: f32) {
    let s = hex(0xc0a68c);
    let mut c = Mesh::default();
    c.cube([0., -4.0, 0.], [r * 3.1, 4.8, r * 3.1], s);
    // moulded base, fluted shaft, ringed capital
    c.lathe(&[(r * 1.45, 0.8, s, 0.), (r * 1.5, 1.15, s, 0.), (r * 1.4, 1.5, s, 0.), (r * 1.15, 1.6, s, 0.), (r * 1.28, 1.9, s, 0.), (r * 1.1, 2.2, s, 0.)], 16, 0.0, 3);
    let b = c.pos.len();
    c.lathe(&[(r * 1.06, 1.7, s, 0.), (r * 1.0, h * 0.35, s, 0.), (r * 0.95, h * 0.74, s, 0.)], 28, 0.0, 3);
    for k in b..c.pos.len() { if (k - b) % 29 % 2 == 1 { c.pos[k][0] *= 0.90; c.pos[k][2] *= 0.90; for q in 0..3 { c.col[k][q] *= 0.72; } } }
    c.lathe(&[(r * 1.12, h * 0.695, s, 0.), (r * 1.18, h * 0.715, s, 0.), (r * 1.02, h * 0.735, mul(s, 0.8), 0.), (r * 1.08, h * 0.78, s, 0.), (r * 1.35, h * 0.85, mul(s, 0.85), 0.), (r * 1.3, h * 0.86, s, 0.), (r * 1.72, h * 0.925, s, 0.)], 16, 0.05, 3);
    c.cube([0., h * 0.92, 0.], [r * 3.6, h * 0.08, r * 3.6], s);
    m.add(&c, Xf::at(o));
}
fn arch(m: &mut Mesh, a: V3, b: V3, thick: f32) {
    let s = hex(0xb59a82);
    let d = sub(b, a);
    let l = dot(d, d).sqrt();
    let (u, side) = (norm(d), norm(cross(d, [0., 1., 0.])));
    let sd = mul(side, thick * 0.5);
    let c = lerp(a, b, 0.5);
    let n = 14;
    let p = |k: usize, r: f32| { let t = k as f32 / n as f32 * PI; add(c, add(mul(u, -t.cos() * r), [0., t.sin() * r * 1.05, 0.])) };
    let (r0, r1) = (l * 0.5 - thick * 0.45, l * 0.5 + thick * 0.75);
    for k in 0..n {
        let (i0, i1, o0, o1) = (p(k, r0), p(k + 1, r0), p(k, r1), p(k + 1, r1));
        m.quad(add(i0, sd), add(i1, sd), add(o1, sd), add(o0, sd), s, G0);
        m.quad(sub(i1, sd), sub(i0, sd), sub(o0, sd), sub(o1, sd), s, G0);
        m.quad(add(o0, sd), add(o1, sd), sub(o1, sd), sub(o0, sd), s, G0);
        m.quad(sub(i0, sd), sub(i1, sd), add(i1, sd), add(i0, sd), mul(s, 0.8), G0);
    }
}
/// Open temple facing -Z with a red carpet, as in the princess painting.
pub fn temple() -> Mesh {
    let mut m = Mesh::default();
    let s = hex(0xcdb79c);
    for k in 0..5 { let k = k as f32; m.with(STONES).cube([0., -10.0, 0.], [48.0 + 2.0 * k, 10.0 - 0.4 * k, 40.0 + 2.0 * k], mul(s, 0.97 - 0.02 * k)); }
    m.mat = PLAIN;
    m.cube([0., -9.0, 0.], [46.0, 9.4, 38.0], s);
    m.cube([0., 0.4, 0.], [15.0, 0.12, 33.0], hex(0xa8323a));
    m.cube([0., 0.42, 0.], [12.6, 0.14, 30.6], hex(0xc4574a));
    let (h, r) = (15.0, 1.7);
    let xs = [-19.0, -6.6, 6.6, 19.0];
    for z in [-15.0f32, 15.0] {
        for x in xs { column(&mut m, [x, 0., z], h, r); }
        for k in 0..3 { arch(&mut m, [xs[k], h, z], [xs[k + 1], h, z], 3.4); }
    }
    for x in [-19.0f32, 19.0] {
        column(&mut m, [x, 0., 0.], h, r);
        arch(&mut m, [x, h, -15.0], [x, h, 0.0], 3.4);
        arch(&mut m, [x, h, 0.0], [x, h, 15.0], 3.4);
    }
    for x in [-14.0f32, 14.0] { m.cube([x, 0., -16.0], [7.0, 2.2, 3.0], mul(s, 0.8)); }
    m
}

pub fn rock(seed: u32) -> Mesh {
    let mut m = Mesh::default();
    m.blob([0.; 3], [1.0, 0.8, 0.9], 16, hex(0xb9ab92), 0.75, 400 + seed);
    // chipped planes with soft edges, as laid down with a flat brush
    for p in &mut m.pos { for a in 0..5 { let b = a as f32 * 1.26 + seed as f32; let n = norm([b.cos(), 0.25 + 0.5 * ((a % 2) as f32), b.sin()]); let d = dot(*p, n) - 0.66; if d > 0.0 { *p = sub(*p, mul(n, d * 0.8)); } } }
    m.resmooth();
    m
}

pub fn crystal(seed: u32) -> Mesh {
    let mut m = Mesh::default();
    let mut rng = Rng::new(600 + seed);
    for k in 0..11 {
        let a = rng.f() * TAU;
        let tilt = if k == 0 { 0.12 } else { rng.range(0.25, 0.85) };
        let h = if k == 0 { 13.0 } else { rng.range(3.0, 8.5) };
        let r = h * rng.range(0.10, 0.15);
        let mut c = Mesh::default();
        let (lo, hi) = (hex(0xffb9a8), hex(0xa07ae0));
        c.lathe(&[(r * 0.8, -1.0, lo, 0.), (r, h * 0.3, lerp(lo, hi, 0.5), 0.), (r * 0.95, h * 0.82, hi, 0.), (0.02, h, hex(0xe6c8ff), 0.)], 6, 0.12, seed + k);
        let mut c = c.facet();
        for u in &mut c.uv2 { u[0] = 1.0; }
        m.add(&c, Xf::along([a.cos() * r * 1.6, 0., a.sin() * r * 1.6], [a.cos() * tilt, 1.0, a.sin() * tilt], [1.; 3]));
    }
    m
}

pub fn lotus() -> Mesh {
    let mut m = Mesh::default();
    let (inner, outer) = (hex(0xffdca0), hex(0xf08fb0));
    for (ring, n, tilt, len) in [(0, 6, 0.35f32, 0.8f32), (1, 8, 0.75, 1.0), (2, 9, 1.15, 1.05)] {
        for k in 0..n {
            let a = (k as f32 + ring as f32 * 0.5) / n as f32 * TAU;
            let out = [a.cos(), 0., a.sin()];
            let side = [-a.sin(), 0., a.cos()];
            let b = [out[0] * 0.08, 0.42, out[2] * 0.08];
            let mid = add(b, add(mul(out, tilt.sin() * len * 0.6), [0., tilt.cos() * len * 0.45, 0.]));
            let tip = add(b, add(mul(out, tilt.sin() * len * 0.9), [0., tilt.cos() * len * 0.95 + 0.1, 0.]));
            let n2 = norm(add(mul(out, 0.5), [0., 0.8, 0.]));
            let w = 0.23;
            let i = m.v(b, n2, [0.5, 1.], [1.4, 0.], inner);
            m.v(add(mid, mul(side, w)), n2, [1., 0.5], [0.7, 0.], lerp(inner, outer, 0.6));
            m.v(sub(mid, mul(side, w)), n2, [0., 0.5], [0.7, 0.], lerp(inner, outer, 0.6));
            m.v(tip, n2, [0.5, 0.], [0.3, 0.], outer);
            m.idx.extend([i, i + 1, i + 2, i + 1, i + 3, i + 2]);
        }
    }
    m.tube(&[([0., -0.8, 0.], 0.05), ([0., 0.45, 0.], 0.06)], 4, hex(0x3b6b4a), 0., 1);
    m
}
pub fn lilypad() -> Mesh {
    let mut m = Mesh::default();
    let c = hex(0x3f7a56);
    let i = m.v([0., 0.02, 0.], [0., 1., 0.], [0.5, 0.5], G0, mul(c, 0.8));
    for k in 0..=14 {
        let a = 0.2 + k as f32 / 14.0 * (TAU - 0.4);
        m.v([a.cos(), 0.05 + 0.05 * (a * 3.0).sin(), a.sin()], [0., 1., 0.], [0., 0.], G0, c);
        if k > 0 { m.tri(i, i + k + 1, i + k); }
    }
    m
}


/// Gliding bird, wings flap in the shader through uv2.y.
pub fn bird() -> Mesh {
    let mut m = Mesh::default();
    let c = hex(0xf4f1e8);
    m.blob([0.; 3], [0.13, 0.12, 0.5], 6, c, 0., 1);
    for s in [-1.0f32, 1.0] {
        let i = m.v([0., 0.05, -0.2], [0., 1., 0.], G0, [0., 0.], c);
        m.v([0., 0.05, 0.22], [0., 1., 0.], G0, [0., 0.], c);
        m.v([s * 0.75, 0.05, -0.18], [0., 1., 0.], G0, [0., 0.5], c);
        m.v([s * 0.75, 0.05, 0.12], [0., 1., 0.], G0, [0., 0.5], c);
        m.v([s * 1.5, 0.05, 0.12], [0., 1., 0.], G0, [0., 1.0], hex(0x5a6270));
        m.idx.extend([i, i + 1, i + 2, i + 1, i + 3, i + 2, i + 2, i + 3, i + 4]);
    }
    m
}


/// Falling water sheet following a path; uv.y runs down the fall.
pub fn ribbon(path: &[V3], side: V3, w0: f32, w1: f32) -> Mesh {
    let mut m = Mesh::default();
    let n = path.len();
    for (k, p) in path.iter().enumerate() {
        let t = k as f32 / (n - 1) as f32;
        let w = mix(w0, w1, t);
        let d = norm(sub(path[(k + 1).min(n - 1)], path[k.saturating_sub(1)]));
        let nn = norm(cross(d, side));
        for q in 0..=6 {
            let s = q as f32 / 6.0 * 2.0 - 1.0;
            let bow = (1.0 - s * s) * w * 0.12;
            m.v(add(add(*p, mul(side, s * w * 0.5)), mul(nn, bow)), nn, [q as f32 / 6.0, t], [w, 0.], [1.; 3]);
        }
        if k > 0 {
            let b = (k as u32 - 1) * 7;
            for q in 0..6 { m.idx.extend([b + q, b + q + 1, b + q + 7, b + q + 1, b + q + 8, b + q + 7]); }
        }
    }
    m
}

/// Arching fern fronds. uv2.y = sway, like grass.
pub fn fern() -> Mesh {
    let mut m = Mesh::default();
    let mut rng = Rng::new(57);
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU + rng.s() * 0.3;
        let (d, side) = ([a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
        let (len, rise) = (rng.range(0.9, 1.4), rng.range(0.55, 0.95));
        let n = 7;
        let b = m.pos.len() as u32;
        for j in 0..=n {
            let t = j as f32 / n as f32;
            let c = add(mul(d, len * t), [0., rise * (t * PI * 0.72).sin(), 0.]);
            // toothed edge
            let w = 0.23 * (t * PI).sin().powf(0.7) * if j % 2 == 0 { 0.55 } else { 1.0 } * (1.0 - 0.3 * t);
            let nn = norm([d[0] * 0.35, 0.9, d[2] * 0.35]);
            let g = lerp(hex(0x2f6a34), hex(0x86b546), t);
            m.v(add(c, mul(side, w)), nn, [0., t], [0., t * 0.6], g);
            m.v(sub(c, mul(side, w)), nn, [1., t], [0., t * 0.6], g);
            if j > 0 { let q = b + (j as u32 - 1) * 2; m.idx.extend([q, q + 1, q + 2, q + 1, q + 3, q + 2, q, q + 2, q + 1, q + 1, q + 2, q + 3]); }
        }
    }
    m
}

/// Broken colonnade and stair for the crystal bowl. Climbs along -Z.
pub fn ruin() -> Mesh {
    let mut m = Mesh::default();
    let mut rng = Rng::new(63);
    let s = hex(0x9a8f9c);
    for k in 0..34 {
        let t = k as f32;
        m.cube([rng.s() * 0.25, t * 0.62 - 3.0, -t * 1.15], [15.0 + rng.s() * 0.8, 3.6, 1.35], mul(s, rng.range(0.82, 1.05)));
    }
    for k in 0..5 {
        for x in [-12.5f32, 12.5] {
            let z = -(k as f32) * 9.5 + 2.0;
            let y = (-z * 0.62 / 1.15).max(0.0) - 1.5;
            m.cube([x, y - 7.0, z], [6.5, 7.6, 6.5], mul(s, 0.85));
            let h = if (k + (x > 0.0) as usize) % 3 == 1 { 13.0 } else { 27.0 };
            column(&mut m, [x, y, z], h, 1.9);
        }
        if k % 2 == 0 { let z = -(k as f32) * 9.5 + 2.0; let y = (-z * 0.62 / 1.15).max(0.0) - 1.5; if k != 2 { arch(&mut m, [-12.5, y + 27.0, z], [12.5, y + 27.0, z], 3.2); } }
    }
    for c in &mut m.col { let l = c[0] * 0.35 + c[1] * 0.5 + c[2] * 0.15; *c = [l * 0.95, l * 0.88, l * 1.12, 1.0]; }
    m
}

/// Small two-masted ship, about 26 m long, bow toward -Z.
pub fn ship() -> Mesh {
    let mut m = Mesh::default();
    let (w, sail) = (hex(0x7a5236), hex(0xf4ead2));
    let n = 10;
    let sec = |k: usize| { let t = k as f32 / n as f32; let hw = 3.4 * (t * 1.25 + 0.03).min(1.0).powf(0.55) * (1.0 - 0.18 * t); let sheer = 2.6 + 2.2 * (2.0 * t - 1.0).powi(2); (t, hw, sheer) };
    for k in 0..n {
        let ((a, ha, sa), (b, hb, sb)) = (sec(k), sec(k + 1));
        let (za, zb) = (-13.0 + 26.0 * a, -13.0 + 26.0 * b);
        for s in [1.0f32, -1.0] {
            let q = [[s * ha, sa, za], [s * hb, sb, zb], [s * hb * 0.45, -1.6, zb], [s * ha * 0.45, -1.6, za]];
            if s > 0.0 { m.quad(q[3], q[2], q[1], q[0], w, G0) } else { m.quad(q[2], q[3], q[0], q[1], w, G0) }
        }
        m.quad([-ha, sa - 0.8, za], [-hb, sb - 0.8, zb], [hb, sb - 0.8, zb], [ha, sa - 0.8, za], hex(0xa8794f), G0);
    }
    let (_, h, y) = sec(n);
    m.quad([-h * 0.45, -1.6, 13.0], [h * 0.45, -1.6, 13.0], [h, y, 13.0], [-h, y, 13.0], w, G0);
    for (z, ht, sw) in [(-4.5f32, 19.0f32, 9.5f32), (4.5, 22.0, 11.0)] {
        m.tube(&[([0., 0., z], 0.35), ([0., ht, z], 0.15)], 6, w, 0., 1);
        for r in 0..2 {
            let (y0, y1) = (ht * (0.22 + 0.36 * r as f32), ht * (0.55 + 0.36 * r as f32));
            let sw = sw * (1.0 - 0.25 * r as f32);
            let b = m.pos.len() as u32;
            for j in 0..=4 { for i in 0..=6 {
                let (u, v) = (i as f32 / 3.0 - 1.0, j as f32 / 4.0);
                let bow = 1.9 * (1.0 - u * u) * (v * PI).sin().max(0.25);
                m.v([u * sw * 0.5 * (1.0 - 0.12 * v), mix(y0, y1, v), z - bow], [u * 0.4, 0.15, 1.0], [i as f32, j as f32], G0, sail);
            } }
            for j in 0..4u32 { for i in 0..6u32 { let a = b + j * 7 + i; m.idx.extend([a, a + 1, a + 7, a + 1, a + 8, a + 7, a, a + 7, a + 1, a + 1, a + 7, a + 8]); } }
        }
    }
    m
}

// ---- undergrowth

/// Broad leaves on arching stalks; `bloom` crowns them with flowers.
pub fn herb(seed: u32, col: u32, bloom: Option<u32>, r: f32, n: usize, tall: f32) -> Mesh {
    let mut m = Mesh::default();
    let mut g = Rng::new(900 + seed);
    for k in 0..n {
        let a = k as f32 * 2.39996 + g.s() * 0.3;
        let (d, side) = ([a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
        let (len, rise) = (r * g.range(0.6, 1.1), tall * g.range(0.6, 1.1));
        let nn = norm([d[0] * 0.4, 0.9, d[2] * 0.4]);
        let c0 = mul(hex(col), g.range(0.75, 1.2));
        let b = m.pos.len() as u32;
        for j in 0..=4 {
            let t = j as f32 / 4.0;
            let c = add(mul(d, len * t), [0., rise * (t * 2.1).sin(), 0.]);
            let w = r * 0.21 * (t * PI).sin().max(0.0).powf(0.8);
            let cc = mul(c0, 0.55 + 0.65 * t);
            m.v(add(c, mul(side, w)), nn, [0., t], [0., t * 0.8], cc);
            m.v(sub(c, mul(side, w)), nn, [1., t], [0., t * 0.8], mul(cc, 0.86));
            if j > 0 { let q = b + (j as u32 - 1) * 2; m.idx.extend([q, q + 1, q + 2, q + 1, q + 3, q + 2, q, q + 2, q + 1, q + 1, q + 2, q + 3]); }
        }
        if let Some(f) = bloom { if k % 2 == 0 {
            let h = tall * g.range(1.1, 1.7);
            let top = add(mul(d, len * 0.35), [0., h, 0.]);
            let s = m.uv2.len();
            m.tube(&[(mul(d, 0.02), 0.012), (top, 0.007)], 4, mul(hex(col), 0.8), 0., 1);
            for q in 0..5 { let y = 1.0 - q as f32 * 0.10; m.blob(add(mul(top, y), mul(side, 0.045 * if q % 2 == 0 { 1.0 } else { -1.0 })), [0.045, 0.055, 0.045], 6, mul(hex(f), g.range(0.8, 1.2)), 0.2, q); }
            for u in s..m.uv2.len() { m.uv2[u][1] = (m.pos[u][1] / h).max(0.0) * 0.8; }
        } }
    }
    m
}
pub fn mushrooms(seed: u32) -> Mesh {
    let mut m = Mesh::default();
    let mut g = Rng::new(40 + seed);
    let cap = [hex(0xc8402c), hex(0xc89458), hex(0x5fb8b0)][seed as usize % 3];
    for k in 0..7 {
        let (a, r) = (g.f() * TAU, 0.34 * g.f().sqrt());
        let s = g.range(0.5, 1.25) * if k == 0 { 1.4 } else { 1.0 };
        let mut q = Mesh::default();
        let st = hex(0xeadfc4);
        q.lathe(&[(0.034, -0.05, st, 0.), (0.026, 0.10, st, 0.), (0.024, 0.17, st, 0.), (0.09, 0.165, mul(st, 0.7), 0.), (0.105, 0.17, cap, 0.), (0.095, 0.205, cap, 0.), (0.055, 0.245, mul(cap, 1.15), 0.), (0.0, 0.258, mul(cap, 1.2), 0.)], 12, 0.08, seed + k);
        if seed % 3 == 0 { for d in 0..6 { let b = d as f32 * 1.1; let rr = if d == 0 { 0.0 } else { 0.065 }; q.blob([b.cos() * rr, 0.247 - rr * 0.35, b.sin() * rr], [0.014, 0.008, 0.014], 6, hex(0xf6efdc), 0., 1); } }
        if seed % 3 == 2 { for u in &mut q.uv2 { u[0] = 0.5; } }
        m.add(&q, Xf::along([a.cos() * r, 0., a.sin() * r], [a.cos() * 0.18, 1.0, a.sin() * 0.18], [s; 3]));
    }
    m
}
/// Fallen trunk along X with broken branches; moss comes from the material.
pub fn log() -> Mesh {
    let mut m = Mesh::default();
    let b = hex(0x5d4632);
    m.tube(&[([-2.6, 0.22, 0.1], 0.02), ([-2.6, 0.22, 0.1], 0.30), ([-1.2, 0.26, 0.0], 0.33), ([0.4, 0.27, 0.08], 0.31), ([1.8, 0.24, -0.05], 0.27), ([2.7, 0.22, 0.0], 0.23), ([2.7, 0.22, 0.0], 0.02)], 12, b, 0.35, 5);
    for (x, dx, dz, h) in [(-0.8f32, 0.3f32, 0.6f32, 0.7f32), (0.9, 0.5, -0.5, 0.6), (1.9, 0.3, 0.4, 0.5)] { m.tube(&[([x, 0.3, 0.0], 0.09), ([x + dx * 0.6, 0.3 + h * 0.6, dz * 0.6], 0.055), ([x + dx, 0.3 + h, dz], 0.012)], 7, b, 0.3, 6); }
    m
}
pub fn stump() -> Mesh {
    let mut m = Mesh::default();
    let b = hex(0x62492f);
    m.lathe(&[(0.62, -0.2, b, 0.), (0.46, 0.12, b, 0.), (0.40, 0.42, b, 0.), (0.41, 0.52, b, 0.), (0.36, 0.53, hex(0xb08c5c), 0.), (0.0, 0.50, hex(0xc9a874), 0.)], 14, 0.35, 8);
    for k in 0..5 { let a = k as f32 * 1.27; m.tube(&[([a.cos() * 0.35, 0.16, a.sin() * 0.35], 0.13), ([a.cos() * 0.8, -0.04, a.sin() * 0.8], 0.07), ([a.cos() * 1.15, -0.12, a.sin() * 1.15], 0.02)], 7, b, 0.3, k); }
    m
}
/// Koi-like fish, 0.5 m, head toward -Z. uv2.y = distance from the head, for the swimming wave.
pub fn fish() -> Mesh {
    let mut m = Mesh::default();
    let (a, b) = (hex(0xf4e8d8), hex(0xe8683a));
    m.tube(&[([0., 0., -0.26], 0.004), ([0., 0., -0.23], 0.035), ([0., 0., -0.14], 0.062), ([0., 0., -0.02], 0.066), ([0., 0., 0.10], 0.044), ([0., 0., 0.19], 0.018), ([0., 0., 0.21], 0.012)], 10, a, 0., 1);
    for k in 0..m.pos.len() { let p = m.pos[k]; m.pos[k][0] *= 0.72; let t = grad(p[2] * 9.0, p[0] * 9.0 + p[1] * 4.0, 12, 0); if p[1] > -0.01 && t > -0.08 { m.col[k] = [b[0], b[1], b[2], 1.0]; } }
    let fin = |m: &mut Mesh, p: [V3; 3]| { m.tri_flat(p[0], p[1], p[2], mul(b, 1.1)); m.tri_flat(p[2], p[1], p[0], mul(b, 1.1)); };
    fin(&mut m, [[0., 0., 0.19], [0., 0.10, 0.34], [0., 0.01, 0.28]]);
    fin(&mut m, [[0., 0., 0.19], [0., 0.01, 0.28], [0., -0.09, 0.33]]);
    fin(&mut m, [[0., 0.055, -0.06], [0., 0.115, 0.03], [0., 0.045, 0.09]]);
    for s in [-1.0f32, 1.0] { fin(&mut m, [[0.04 * s, -0.02, -0.12], [0.13 * s, -0.05, -0.03], [0.04 * s, -0.03, -0.06]]); }
    for k in 0..m.pos.len() { m.uv2[k] = [0.0, m.pos[k][2] + 0.26]; }
    m
}
