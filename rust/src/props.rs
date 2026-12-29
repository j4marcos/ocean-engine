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

pub fn house(kind: usize) -> Mesh {
    let mut m = Mesh::default();
    let (w, d, h, rh) = [(7.0, 9.0, 5.2, 4.2), (8.5, 12.0, 7.6, 5.2), (6.0, 7.0, 9.4, 4.8)][kind % 3];
    m.cube([0., -3.0, 0.], [w, h + 3.0, d], wall());
    m.cube([0., -3.0, 0.], [w + 0.4, 3.7, d + 0.4], stone());
    let (x, z, o) = (w * 0.5, d * 0.5, 0.7);
    let r = roof();
    // gable ends
    for s in [1.0f32, -1.0] {
        let (a, b, c) = ([-x * s, h, z * s], [x * s, h, z * s], [0., h + rh, z * s]);
        m.tri_flat(a, b, c, wall());
    }
    // roof slabs with thickness
    for s in [1.0f32, -1.0] {
        let e = [s * (x + o), h - o * rh / x, 0.0];
        let (a, b, c, dd) = ([e[0], e[1], z + o], [e[0], e[1], -z - o], [0., h + rh, -z - o], [0., h + rh, z + o]);
        let n = norm([s * rh, x, 0.]);
        let t = mul(n, 0.38);
        if s > 0.0 { m.quad(add(a, t), add(b, t), add(c, t), add(dd, t), r, G0); m.quad(a, add(a, t), add(dd, t), dd, mul(r, 0.7), G0); m.quad(b, add(b, t), add(a, t), a, mul(r, 0.7), G0); }
        else { m.quad(add(b, t), add(a, t), add(dd, t), add(c, t), r, G0); m.quad(dd, add(dd, t), add(a, t), a, mul(r, 0.7), G0); m.quad(a, add(a, t), add(b, t), b, mul(r, 0.7), G0); }
    }
    for s in [1.0f32, -1.0] {
        m.cube([0., h * 0.52, s * z], [w + 0.1, 0.32, 0.22], timber());
        m.cube([x * 0.98 * s, 0.6, z], [0.35, h - 0.6, 0.3], timber());
        m.cube([x * 0.98 * s, 0.6, -z], [0.35, h - 0.6, 0.3], timber());
        for k in [-0.26, 0.26] {
            window(&mut m, [k * w * s, h * 0.76, z * s], [s, 0., 0.], 1.0, 1.4);
            window(&mut m, [k * w * s, h * 0.3, z * s], [s, 0., 0.], 1.0, 1.3);
            window(&mut m, [x * s, h * 0.72, k * d], [0., 0., -s], 1.0, 1.4);
        }
    }
    m.cube([x * 0.5, h + rh * 0.2, -d * 0.22], [1.0, rh * 1.05, 1.0], stone());
    m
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
            let hs = house(k % 3);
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
    m.add(&house(1), Xf::yaw([13.0, 0., 4.0], 0.5, [1.; 3]));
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
    m.cube([0., -9.0, 0.], [46.0, 9.4, 38.0], s);
    m.cube([0., -10.0, 0.], [50.0, 9.6, 42.0], mul(s, 0.9));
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
    m.blob([0.; 3], [1.0, 0.8, 0.9], 9, hex(0xb9ab92), 0.75, 400 + seed);
    let mut m = m.facet();
    for c in &mut m.col { c[3] = 1.0; }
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

/// Three curved blades. uv.y = height along the blade, uv2.y = sway.
pub fn grass_tuft() -> Mesh {
    let mut m = Mesh::default();
    let mut rng = Rng::new(17);
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU + rng.s() * 0.5;
        let (o, dir, side) = ([a.cos() * 0.16, 0., a.sin() * 0.16], [a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
        let (h, w, lean) = (rng.range(0.6, 1.0), 0.055, rng.range(0.15, 0.45));
        let p = |t: f32| add(o, add(mul(dir, lean * t * t), [0., h * t, 0.]));
        let i = m.pos.len() as u32;
        for (t, ww) in [(0.0f32, 1.0f32), (0.55, 0.8)] {
            for s in [-1.0f32, 1.0] { m.v(add(p(t), mul(side, s * w * ww)), [0., 1., 0.], [s * 0.5 + 0.5, t], [0., t], [1.; 3]); }
        }
        m.v(p(1.0), [0., 1., 0.], [0.5, 1.], [0., 1.], [1.; 3]);
        m.idx.extend([i, i + 1, i + 2, i + 1, i + 3, i + 2, i + 2, i + 3, i + 4]);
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

/// Wizard riding a gnarled staff. Forward is -Z, origin at the seat. Roughly 2 m tall.
pub fn wizard() -> Mesh {
    let mut m = Mesh::default();
    let (robe, robe_d, hat, band) = (hex(0x2f6fa8), hex(0x24527f), hex(0x9c8b70), hex(0x6a4632));
    let (hair, skin, wood) = (hex(0xf0ece0), hex(0xe6b48e), hex(0x6e4a30));
    // staff
    let st: Vec<(V3, f32)> = (0..=12).map(|k| { let u = k as f32 / 12.0; ([0.05 * (u * 14.0).sin(), -0.16 + 0.07 * (u * 9.0).sin() + 0.25 * (1.0 - u).powi(4), -2.0 + 3.7 * u], 0.055 + 0.035 * (1.0 - u).powi(3)) }).collect();
    m.tube(&st, 7, wood, 0.5, 4);
    m.blob([0.03, 0.13, -2.05], [0.14, 0.13, 0.17], 7, wood, 0.7, 5);
    // robe body leaning forward, skirt streaming back
    let lean = norm([0., 0.86, -0.5]);
    let mut b = Mesh::default();
    b.lathe(&[(0.40, -0.12, robe_d, 0.05), (0.41, 0.1, robe, 0.), (0.35, 0.42, robe, 0.), (0.33, 0.7, robe, 0.), (0.25, 0.92, robe, 0.), (0.1, 1.02, robe, 0.)], 16, 0.12, 6);
    m.add(&b, Xf::along([0.; 3], lean, [1., 1., 0.85]));
    let mut sk = Mesh::default();
    sk.lathe(&[(0.36, -0.15, robe, 0.), (0.41, 0.2, robe, 0.08), (0.42, 0.55, robe, 0.25), (0.44, 0.95, robe, 0.6), (0.47, 1.3, robe_d, 0.9), (0.475, 1.36, hex(0xc9a65a), 0.95)], 24, 0.55, 7);
    let mut under = sk.clone();
    for c in &mut under.col { *c = [robe_d[0] * 0.7, robe_d[1] * 0.7, robe_d[2] * 0.7, 1.0]; }
    for n in &mut under.nrm { *n = mul(*n, -1.0); }
    for t in under.idx.chunks_mut(3) { t.swap(1, 2); }
    let sx = Xf::along([0., 0.03, 0.05], [0., -0.30, 1.], [1., 1., 0.62]);
    m.add(&sk, sx);
    m.add(&under, sx);
    // cape: a thin sheet from the shoulders, streaming back
    for face in [1.0f32, -1.0] {
        let b = m.pos.len() as u32;
        for j in 0..=9 { for i in 0..=8 {
            let (u, v) = (i as f32 / 8.0 * 2.0 - 1.0, j as f32 / 9.0);
            let w = 0.27 + 0.42 * v;
            let fold = 0.05 * (u * 9.0).sin() * v;
            let jag = if j == 9 { 0.10 * (i % 2) as f32 } else { 0.0 };
            let c = if j == 9 { hex(0xc9a65a) } else if face > 0.0 { hex(0x274a78) } else { hex(0x8c3f36) };
            m.v([u * w, 0.92 - 0.30 * v - 0.16 * u * u + fold, -0.30 + 2.1 * v - jag + 0.012 * face], [0.25 * u + 0.4 * (u * 9.0).cos() * v, face, 0.25], [i as f32 / 8.0, v], [0., v.powf(1.4) * 1.3], c);
        } }
        for j in 0..9u32 { for i in 0..8u32 {
            let a = b + j * 9 + i;
            if face > 0.0 { m.tri(a, a + 9, a + 1); m.tri(a + 1, a + 9, a + 10); } else { m.tri(a, a + 1, a + 9); m.tri(a + 1, a + 10, a + 9); }
        } }
    }
    // boots
    for s in [-1.0f32, 1.0] {
        m.tube(&[([0.2 * s, -0.05, 0.3], 0.13), ([0.22 * s, -0.42, 0.95], 0.11), ([0.22 * s, -0.55, 1.45], 0.105), ([0.22 * s, -0.56, 1.62], 0.09)], 8, hex(0x7a4c30), 0.1, 8);
        m.blob([0.22 * s, -0.68, 1.66], [0.1, 0.2, 0.1], 8, hex(0x6a3f28), 0.1, 9);
        // sleeves and hands to the staff
        m.tube(&[([0.27 * s, 0.68, -0.38], 0.13), ([0.36 * s, 0.42, -0.62], 0.16), ([0.17 * s, 0.12, -0.9], 0.2)], 9, robe, 0.12, 10);
        m.blob([0.08 * s, -0.02, -0.98 - 0.1 * s], [0.085, 0.085, 0.1], 7, skin, 0.1, 11);
    }
    // head
    let hc = [0., 1.05, -0.62];
    m.blob(hc, [0.2, 0.24, 0.21], 12, skin, 0.05, 12);
    m.blob(add(hc, [0., -0.03, -0.22]), [0.05, 0.06, 0.08], 6, hex(0xdc9a78), 0., 13);
    // hair and beard: tapered locks, cloth-weighted toward the tips
    let mut rng = Rng::new(31);
    let mut lock = |m: &mut Mesh, a: V3, b: V3, r: f32| {
        let mid = add(lerp(a, b, 0.5), [rng.s() * 0.06, 0.07, 0.02]);
        let s = m.uv2.len();
        m.tube(&[(a, r * 0.8), (lerp(a, mid, 0.6), r), (mid, r), (lerp(mid, b, 0.6), r * 0.7), (b, 0.008)], 6, mul(hair, rng.range(0.9, 1.04)), 0.2, 3);
        let n = m.uv2.len();
        for k in s..n { m.uv2[k][1] = (((k - s) / 7) as f32 / 4.0).powi(2) * 0.55; }
    };
    for k in 0..13 {
        let a = (k as f32 / 12.0 - 0.5) * 3.3;
        lock(&mut m, add(hc, [a.sin() * 0.17, 0.02, a.cos() * 0.13]), add(hc, [a.sin() * 0.30, -0.36 - 0.14 * (k % 3) as f32, 0.50 + 0.22 * a.cos()]), 0.125);
    }
    for k in 0..9 {
        let a = (k as f32 / 8.0 - 0.5) * 2.0;
        lock(&mut m, add(hc, [a.sin() * 0.16, -0.1, -a.cos() * 0.17]), add(hc, [a.sin() * 0.2, -0.62 + 0.1 * a.abs(), 0.02 - 0.06 * a.cos()]), 0.08);
    }
    // hat: wide wavy brim, crooked cone
    let mut h = Mesh::default();
    let mut brim = vec![];
    for (r, y) in [(0.17, 0.05), (0.32, 0.0), (0.5, -0.035), (0.58, -0.02)] { brim.push((r, y, hat, 0.0)); }
    h.lathe(&brim, 22, 0.0, 1);
    for (p, u) in h.pos.iter_mut().zip(&mut h.uv2) { let a = p[2].atan2(p[0]); p[1] += 0.055 * (a * 3.0).sin() * ((p[0] * p[0] + p[2] * p[2]).sqrt() / 0.5).powi(2); u[1] = 0.0; }
    for t in h.idx.chunks_mut(3) { t.swap(1, 2); }
    for n in &mut h.nrm { if n[1] < 0.0 { *n = mul(*n, -1.0); } }
    let mut low = h.clone();
    for c in &mut low.col { for q in 0..3 { c[q] *= 0.55; } }
    for n in &mut low.nrm { *n = mul(*n, -1.0); }
    for p in &mut low.pos { p[1] -= 0.012; }
    for t in low.idx.chunks_mut(3) { t.swap(1, 2); }
    h.add(&low, Xf::at([0.; 3]));
    h.tube(&[([0., -0.02, 0.], 0.235), ([0., 0.1, 0.], 0.225), ([0., 0.20, 0.015], 0.198), ([0., 0.25, 0.03], 0.186), ([0.01, 0.33, 0.055], 0.148), ([0.03, 0.40, 0.11], 0.135), ([0.04, 0.48, 0.16], 0.098), ([0.03, 0.53, 0.23], 0.09), ([0.02, 0.56, 0.31], 0.062), ([0.0, 0.54, 0.40], 0.045), ([-0.02, 0.47, 0.49], 0.01)], 22, hat, 0.30, 14);
    h.tube(&[([0., -0.01, 0.], 0.272), ([0., 0.05, 0.], 0.274), ([0., 0.1, 0.005], 0.262)], 14, band, 0.04, 14);
    m.add(&h, Xf::along(add(hc, [0., 0.13, 0.03]), [0., 0.97, 0.12], [1.12; 3]));
    // backpack and bedroll
    let mut bp = Mesh::default();
    bp.blob([0., 0.2, 0.], [0.24, 0.27, 0.17], 10, hex(0x6b412a), 0.12, 15);
    bp.blob([0., 0.36, 0.05], [0.25, 0.13, 0.17], 10, hex(0x553220), 0.1, 16);
    bp.tube(&[([-0.32, 0.5, 0.0], 0.09), ([0.32, 0.5, 0.0], 0.09)], 8, hex(0xb08a58), 0.1, 17);
    m.add(&bp, Xf::along([0.44, 0.05, 0.30], lean, [0.75; 3]));
    m
}

/// White cat sitting behind the wizard.
pub fn cat() -> Mesh {
    let mut m = Mesh::default();
    let c = hex(0xf7f1e6);
    m.blob([0., 0.2, 0.05], [0.16, 0.23, 0.2], 10, c, 0.06, 20);
    m.blob([0., 0.12, 0.16], [0.18, 0.14, 0.17], 10, c, 0.06, 21);
    m.blob([0., 0.5, -0.06], [0.13, 0.12, 0.13], 10, c, 0.04, 22);
    for s in [-1.0f32, 1.0] {
        m.tube(&[([0.075 * s, 0.57, -0.05], 0.05), ([0.095 * s, 0.70, -0.05], 0.004)], 5, c, 0., 1);
        m.tube(&[([0.06 * s, 0.2, -0.1], 0.05), ([0.06 * s, -0.04, -0.14], 0.045)], 6, c, 0., 1);
    }
    let s = m.uv2.len();
    m.tube(&[([0., 0.06, 0.3], 0.05), ([0.05, 0.03, 0.5], 0.05), ([0.14, 0.08, 0.72], 0.048), ([0.16, 0.2, 0.88], 0.045), ([0.1, 0.32, 0.92], 0.02)], 7, c, 0., 1);
    let n = m.uv2.len();
    for k in s..n { m.uv2[k][1] = ((k - s) / 8) as f32 / 4.0 * 0.5; }
    m
}

pub fn lantern() -> Mesh {
    let mut m = Mesh::default();
    let i = hex(0x2c2a30);
    m.tube(&[([0., 0., 0.], 0.012), ([0., -0.22, 0.], 0.012)], 4, i, 0., 1);
    m.lathe(&[(0.09, -0.52, i, 0.), (0.09, -0.47, i, 0.), (0.03, -0.46, i, 0.)], 8, 0., 1);
    m.lathe(&[(0.1, -0.27, i, 0.), (0.03, -0.2, i, 0.)], 8, 0., 1);
    let s = m.uv2.len();
    m.lathe(&[(0.065, -0.47, hex(0xffc870), 0.), (0.075, -0.37, hex(0xffe0a0), 0.), (0.065, -0.27, hex(0xffc870), 0.)], 8, 0., 1);
    for k in s..m.uv2.len() { m.uv2[k][0] = 4.0; }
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
