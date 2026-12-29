//! Architecture, rocks, crystals, lotus, wizard and cat. Everything is built from code.
use crate::mesh::*;
use crate::noise::*;
use std::f32::consts::{PI, TAU};

const G0: [f32; 2] = [0.0, 0.0];
const LIT: [f32; 2] = [1.0, 0.0];

fn wall() -> C3 { hex(0xf0e8d6) }
fn stone() -> C3 { hex(0xd9cdb4) }
fn roof() -> C3 { hex(0xb9674a) }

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
    m.mat = STONES;
    m.lathe(&[(r * 1.18, -14.0, s, 0.), (r * 1.1, 0.0, s, 0.), (r, h * 0.12, w, 0.), (r * 0.94, h * 0.84, w, 0.), (r * 1.2, h * 0.9, s, 0.), (r * 1.24, h * 0.99, s, 0.), (r * 1.24, h, s, 0.)], 14, 0.0, 1);
    m.mat = PLAIN;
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

/// Radii, base and height of the castle's tiers; also what one bumps into.
pub const KEEP: [(f32, f32, f32); 4] = [(70.0, -20.0, 32.0), (38.0, 0.0, 52.0), (24.0, 50.0, 42.0), (12.5, 90.0, 78.0)];
/// Pale gothic castle: walled terrace, ring of halls, three slender tiers and the great spire.
pub fn castle() -> Mesh {
    use crate::places::{hall, ivory, needle, window as light};
    let mut m = Mesh::default();
    let mut rng = Rng::new(71);
    let slate = hex(0x5f7c8c);
    let (s, w) = (hex(0xdcd2be), ivory());
    // terrace wall with small towers
    let (r, y, h) = KEEP[0];
    m.lathe(&[(r * 1.05, y - 20.0, s, 0.), (r, y, s, 0.), (r * 0.985, y + h - 2.0, w, 0.), (r * 1.015, y + h - 1.6, s, 0.), (r * 1.015, y + h, s, 0.), (r * 0.98, y + h, s, 0.), (r * 0.98, y + h - 1.5, s, 0.), (0.0, y + h - 1.4, s, 0.)], 60, 0.0, 1);
    for k in 0..12 { let a = k as f32 / 12.0 * TAU; m.add(&tower(3.3, 26.0 + 8.0 * rng.f(), 15.0, slate), Xf::yaw([a.cos() * r, y + 6.0, a.sin() * r], a, [1.; 3])); }
    // halls like the petals of a flower
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU + 0.2;
        let q = hall(11.0, 26.0, 21.0 + 6.0 * (k % 3) as f32, 14.0, slate);
        m.add(&q, Xf::yaw([a.cos() * 46.0, 9.0, a.sin() * 46.0], PI * 0.5 - a, [1.; 3]));
        let b = a + PI / 9.0;
        m.add(&tower(3.0 + rng.f(), 34.0 + 26.0 * rng.f(), 20.0, slate), Xf::yaw([b.cos() * 52.0, 9.0, b.sin() * 52.0], b, [1.; 3]));
    }
    for (t, (r, y, h)) in KEEP[1..].iter().enumerate() {
        let (r, y, h) = (*r, *y, *h);
        m.lathe(&[(r * 1.05, y, s, 0.), (r, y + 3.0, w, 0.), (r * 0.94, y + h * 0.90, w, 0.), (r * 1.03, y + h * 0.93, s, 0.), (r * 1.03, y + h, s, 0.), (r * 0.6, y + h, s, 0.)], 32, 0.0, 1);
        let n = [10, 8, 6][t];
        for k in 0..n {
            let a = k as f32 / n as f32 * TAU + t as f32 * 0.31;
            let (d, u) = ([a.cos(), 0., a.sin()], [a.sin(), 0., -a.cos()]);
            // tall lights, buttress with a pinnacle, slim tower
            let b = a + PI / n as f32;
            for q in 0..[2, 2, 3][t] { light(&mut m, [d[0] * r * 0.975, y + h * (0.12 + [0.40, 0.40, 0.27][t] * q as f32), d[2] * r * 0.975], u, r * 0.17 + 0.6, h * [0.30, 0.30, 0.21][t]); }
            let mut p = Mesh::default();
            p.cube([0., 0., 0.], [r * 0.10 + 0.9, h * 0.96, r * 0.12 + 1.2], s);
            m.add(&p, Xf::yaw([b.cos() * r, y, b.sin() * r], PI * 0.5 - b, [1.; 3]));
            if (k + t) % 2 == 0 || t == 2 { needle(&mut m, [b.cos() * r, y + h * 0.95, b.sin() * r], 1.0 + r * 0.02, h * 0.42, w); }
            else { let th = h * rng.range(0.55, 0.95); m.add(&tower(r * 0.07 + 1.5, th, th * 0.55, slate), Xf::yaw([b.cos() * r * 1.02, y + h * 0.72, b.sin() * r * 1.02], b, [1.; 3])); }
        }
    }
    // the great spire, stepped, among four lesser ones
    let top = KEEP[3].1 + KEEP[3].2;
    m.lathe(&[(10.4, top - 2.0, w, 0.), (9.4, top + 16.0, w, 0.), (10.6, top + 17.5, s, 0.), (10.6, top + 19.0, s, 0.), (8.6, top + 18.5, slate, 0.), (5.2, top + 36.0, slate, 0.), (2.2, top + 60.0, slate, 0.), (0.05, top + 84.0, slate, 0.)], 12, 0.0, 1);
    m.lathe(&[(0.5, top + 78.0, hex(0xd9b45a), 0.), (0.15, top + 92.0, hex(0xd9b45a), 0.)], 6, 0.0, 1);
    for k in 0..6 { let a = k as f32 / 6.0 * TAU; light(&mut m, [a.cos() * 9.7, top + 2.0, a.sin() * 9.7], [a.sin(), 0., -a.cos()], 2.4, 12.0); }
    for k in 0..4 { let a = k as f32 * PI * 0.5 + 0.6; m.add(&tower(2.4, 34.0 + 9.0 * (k % 2) as f32, 24.0, slate), Xf::at([a.cos() * 12.0, top - 22.0, a.sin() * 12.0])); }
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
        if k % 2 == 0 && k > 0 && k < n {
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

fn column(m: &mut Mesh, o: V3, h: f32, r: f32) {
    let s = hex(0xb4967f);
    let mut c = Mesh::default();
    c.with(RELIEF).cube([0., -4.0, 0.], [r * 3.1, 4.8, r * 3.1], s);
    // moulded base, fluted shaft, ringed capital
    c.lathe(&[(r * 1.45, 0.8, s, 0.), (r * 1.5, 1.15, s, 0.), (r * 1.4, 1.5, s, 0.), (r * 1.15, 1.6, s, 0.), (r * 1.28, 1.9, s, 0.), (r * 1.1, 2.2, s, 0.)], 16, 0.0, 3);
    c.mat = RELIEF;
    let b = c.pos.len();
    c.lathe(&[(r * 1.06, 1.7, s, 0.), (r * 1.0, h * 0.35, s, 0.), (r * 0.95, h * 0.74, s, 0.)], 28, 0.0, 3);
    for k in b..c.pos.len() { if (k - b) % 29 % 2 == 1 { c.pos[k][0] *= 0.90; c.pos[k][2] *= 0.90; for q in 0..3 { c.col[k][q] *= 0.72; } } }
    // panels of scrollwork between the ribs, leaves on the capital
    c.with(RELIEF).lathe(&[(r * 1.12, h * 0.695, s, 0.), (r * 1.18, h * 0.715, s, 0.), (r * 1.02, h * 0.735, mul(s, 0.8), 0.), (r * 1.08, h * 0.78, s, 0.), (r * 1.35, h * 0.85, mul(s, 0.85), 0.), (r * 1.3, h * 0.86, s, 0.), (r * 1.72, h * 0.925, s, 0.)], 16, 0.05, 3);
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
    m.with(STONES).cube([0., -9.0, 0.], [46.0, 9.4, 38.0], s);
    m.with(CARPET).cube([0., 0.4, 0.], [16.0, 0.10, 32.0], hex(0xa8323a));
    m.mat = RELIEF;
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
    // carved benches, books, painted urns, ivy
    for x in [-12.9f32, 12.9] {
        m.with(RELIEF).cube([x, 0.4, -15.0], [7.4, 1.5, 2.0], mul(hex(0xb4967f), 0.9));
        m.with(PLAIN).cube([x, 1.9, -15.0], [8.0, 0.28, 2.5], hex(0xc4a88e));
        let mut u = Mesh::default();
        let (w, b) = (hex(0xe6e4dc), hex(0x3a5a8c));
        u.lathe(&[(0.42, 0., b, 0.), (0.50, 0.12, w, 0.), (0.72, 0.5, w, 0.), (0.78, 0.55, b, 0.), (0.95, 0.95, b, 0.), (0.97, 1.05, w, 0.), (0.98, 1.15, w, 0.), (0.95, 1.25, b, 0.), (0.75, 1.65, b, 0.), (0.70, 1.7, w, 0.), (0.46, 1.95, w, 0.), (0.44, 2.15, b, 0.), (0.62, 2.35, w, 0.), (0.5, 2.3, mul(b, 0.4), 0.), (0., 2.2, mul(b, 0.3), 0.)], 24, 0.0, 1);
        for q in 0..14 { let a = q as f32 / 14.0 * TAU; u.blob([a.cos() * 0.96, 1.1 + 0.12 * (q % 2) as f32, a.sin() * 0.96], [0.07, 0.11, 0.07], 6, if q % 2 == 0 { b } else { w }, 0.1, q); }
        m.add(&u, Xf::at([x * 1.12, 2.18, -15.0]));
        for (q, (w, h, c)) in [(0.9f32, 0.14f32, 0x8a4a3a), (0.8, 0.12, 0xc9a45a), (0.7, 0.15, 0x3f5a6a)].into_iter().enumerate() { m.cube([x * 0.86, 2.18 + 0.14 * q as f32, -15.0], [w, h, 0.62], hex(c)); }
        for (n, z) in [-15.0f32, 15.0].into_iter().enumerate() { let e = x.signum(); for q in 0..3 { let o = 0.9 * q as f32; crate::places::ivy(&mut m, &[[e * (17.1 + o), 14.5, z + 1.6], [e * (17.0 + o), 10.0 - o, z + 1.9], [e * (17.4 + o), 6.0 - o, z + 1.8]], 0.7, 190, (n * 3 + q) as u32 + 200); crate::places::ivy(&mut m, &[[e * (17.1 + o), 14.5, z - 1.6], [e * (17.0 + o), 10.0 - o, z - 1.9], [e * (17.4 + o), 6.0 - o, z - 1.8]], 0.7, 190, (n * 3 + q) as u32 + 230); } }
        for q in 0..4 { crate::places::ivy(&mut m, &[[x - 2.6 + 1.3 * q as f32, 2.3, -14.6], [x - 2.4 + 1.3 * q as f32, 2.5, -15.6], [x - 2.5 + 1.3 * q as f32, 1.5, -16.4]], 0.28, 60, q as u32 + 260); }
    }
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
    for k in 0..17 {
        let a = rng.f() * TAU;
        let big = k < 3;
        let tilt = if k == 0 { 0.10 } else if big { rng.range(0.16, 0.34) } else { rng.range(0.35, 1.05) };
        let h = if k == 0 { 13.0 } else if big { rng.range(6.5, 9.5) } else { rng.range(1.8, 5.2) };
        let r = h * rng.range(0.105, 0.14);
        let mut c = Mesh::default();
        let (root, low, body, tip) = (hex(0xffc4a4), hex(0xf0a2c4), hex(0xb492e4), hex(0xead6ff));
        c.lathe(&[(r * 0.74, -1.0, root, 0.), (r * 0.90, h * 0.16, lerp(root, low, 0.6), 0.), (r, h * 0.42, lerp(low, body, 0.6), 0.), (r * 1.02, h * 0.78, body, 0.), (0.02, h, tip, 0.)], 6, 0.10, seed + k);
        // the tip leans to one side, as grown
        let n = c.pos.len();
        for p in &mut c.pos[n - 7..] { p[0] += r * 0.35; }
        let mut c = c.facet();
        // every face its own flat tone
        let mut g = Rng::new(seed * 40 + k);
        for f in 0..c.idx.len() / 6 { let q = g.range(0.80, 1.16); for i in f * 6..f * 6 + 6 { let v = c.idx[i] as usize; for x in 0..3 { c.col[v][x] *= q; } } }
        for (u, p) in c.uv2.iter_mut().zip(&c.pos) { u[0] = mix(1.9, 0.75, smooth(0.0, 0.55, p[1] / h)); }
        let o = if big { r * 1.5 } else { 1.0 + rng.f() * 1.3 };
        m.add(&c, Xf::along([a.cos() * o, 0., a.sin() * o], [a.cos() * tilt, 1.0, a.sin() * tilt], [1.; 3]));
    }
    m
}

/// Open flower on its stalk: four rings of cupped, pointed petals around a lit heart.
pub fn lotus(far: bool) -> Mesh {
    let mut m = Mesh::default();
    let (inner, outer) = (hex(0xffdf9a), hex(0xf08fa8));
    for (ring, n, tilt, len) in if far { vec![(0, 5, 0.40f32, 0.80f32), (2, 7, 0.95, 1.05)] } else { vec![(0, 6, 0.28f32, 0.72f32), (1, 8, 0.60, 0.92), (2, 9, 0.95, 1.05), (3, 10, 1.28, 1.05)] } {
        for k in 0..n {
            let a = (k as f32 + ring as f32 * 0.5) / n as f32 * TAU;
            let (out, side) = ([a.cos(), 0., a.sin()], [-a.sin(), 0., a.cos()]);
            let at = |t: f32| { let q = tilt * (1.15 - 0.45 * t); add([out[0] * 0.10, 0.42 - 0.05 * ring as f32, out[2] * 0.10], add(mul(out, q.sin() * len * t), [0., q.cos() * len * t, 0.])) };
            let nn = norm(add(mul(out, 0.45), [0., 0.85, 0.]));
            let f = ring as f32 / 3.0;
            let b = m.pos.len() as u32;
            if far {
                // one kite per petal, wider to fill the gaps
                m.v(at(0.0), nn, [0.; 2], [1.5, 0.], lerp(inner, outer, 0.4));
                for w in [0.30f32, -0.30] { m.v(add(at(0.5), mul(side, w)), nn, [0.; 2], [0.85, 0.], lerp(inner, outer, 0.75)); }
                m.v(at(1.0), nn, [0.; 2], [0.35, 0.], outer);
                m.idx.extend([b, b + 1, b + 2, b + 1, b + 3, b + 2, b, b + 2, b + 1, b + 1, b + 2, b + 3]);
                continue;
            }
            for (t, w, g) in [(0.0f32, 0.07f32, 1.5f32), (0.36, 0.205, 0.95), (0.70, 0.185, 0.55)] {
                let c = lerp(lerp(inner, outer, 0.25 + 0.5 * f), outer, t);
                m.v(add(at(t), mul(side, w)), nn, [1., t], [g, 0.], c);
                m.v(sub(at(t), mul(side, w)), nn, [0., t], [g, 0.], c);
            }
            m.v(at(1.0), nn, [0.5, 1.], [0.30, 0.], mul(outer, 1.08));
            for q in 0..2u32 { let i = b + q * 2; m.idx.extend([i, i + 1, i + 2, i + 1, i + 3, i + 2, i, i + 2, i + 1, i + 1, i + 2, i + 3]); }
            m.idx.extend([b + 4, b + 5, b + 6, b + 4, b + 6, b + 5]);
        }
    }
    if far { return m; }
    m.blob([0., 0.52, 0.], [0.13, 0.10, 0.13], 8, hex(0xffd070), 0., 1);
    let n = m.uv2.len();
    for u in &mut m.uv2[n - 54..] { u[0] = 1.7; }
    m.tube(&[([0., -1.6, 0.], 0.05), ([0., 0.45, 0.], 0.06)], 5, hex(0x3b6b4a), 0., 1);
    m
}
/// Round leaf with a notch, ribs, and a turned-up rim one can see from the side.
pub fn lilypad(far: bool) -> Mesh {
    let mut m = Mesh::default();
    let c = hex(0x2a5a63);
    let i = m.v([0., 0.0, 0.], [0., 1., 0.], [0.5, 0.5], G0, mul(c, 0.75));
    if far {
        for k in 0..=9u32 { let a = 0.14 + k as f32 / 9.0 * (TAU - 0.28); m.v([a.cos(), 0.08, a.sin()], [0., 1., 0.], G0, G0, c); if k > 0 { m.tri(i, i + k + 1, i + k); } }
        return m;
    }
    for k in 0..=20u32 {
        let a = 0.14 + k as f32 / 20.0 * (TAU - 0.28);
        let e = if k == 0 || k == 20 { 0.86 } else { 1.0 };
        let w = 0.03 * (a * 3.0).sin();
        let t = if k % 2 == 0 { 0.92 } else { 1.08 };
        m.v([a.cos() * 0.88 * e, 0.03 + w, a.sin() * 0.88 * e], [0., 1., 0.], G0, G0, mul(c, t));
        m.v([a.cos() * e, 0.15 + w, a.sin() * e], norm([-a.cos(), 1.1, -a.sin()]), G0, G0, mul(c, 1.45));
        m.v([a.cos() * 0.90 * e, -0.06, a.sin() * 0.90 * e], norm([a.cos(), 0.1, a.sin()]), G0, G0, mul(c, 0.55));
        if k > 0 { let b = i + 1 + (k - 1) * 3; m.tri(i, b + 3, b); m.tri(b, b + 3, b + 1); m.tri(b + 1, b + 3, b + 4); m.tri(b + 1, b + 4, b + 2); m.tri(b + 2, b + 4, b + 5); }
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
    // drums of a colossal hall that once stood here
    for (k, (x, z, r, h)) in [(-24.0f32, -12.0f32, 3.6f32, 58.0f32), (24.0, -12.0, 3.6, 64.0), (-22.0, -36.0, 3.9, 74.0), (22.0, -36.0, 3.9, 70.0), (-36.0, -24.0, 4.2, 82.0), (36.0, -22.0, 4.2, 66.0)].into_iter().enumerate() {
        let mut c = Mesh::default();
        c.with(STONES);
        for q in 0..(h / 6.5) as usize { let y = q as f32 * 6.5; let e = 1.0 + 0.03 * ((q * 7 + k) % 3) as f32; c.lathe(&[(r * 0.96 * e, y, mul(s, 0.7), 0.), (r * e, y + 0.35, s, 0.), (r * e, y + 6.1, s, 0.), (r * 0.96 * e, y + 6.5, mul(s, 0.7), 0.)], 20, 0.02, k as u32 + q as u32); }
        c.lathe(&[(r * 1.5, -20.0, s, 0.), (r * 1.5, 1.6, s, 0.), (r * 1.25, 2.4, s, 0.), (r, 3.2, s, 0.)], 20, 0.0, 1);
        m.add(&c, Xf::at([x, -2.0, z]));
    }
    for c in &mut m.col { let l = c[0] * 0.35 + c[1] * 0.5 + c[2] * 0.15; let a = c[3]; *c = [l * 0.95, l * 0.88, l * 1.12, a]; }
    let b = m.col.len();
    for k in 0..26 {
        let (x, z) = (rng.s() * 13.0, -(k % 5) as f32 * 9.5 + 2.0 + rng.s() * 1.2);
        if k % 5 == 2 { continue; }
        let y = (-z * 0.62 / 1.15).max(0.0) - 1.5 + 27.0 + ((14.0 * 14.0 - x * x).max(0.0)).sqrt() * 0.9;
        let l = rng.range(4.0, 13.0);
        crate::places::ivy(&mut m, &[[x, y, z], [x + 0.2, y - l * 0.5, z + 0.2], [x, y - l, z]], 0.35, (l * 12.0) as usize, k as u32 + 300);
    }
    for c in &mut m.col[b..] { *c = [c[0] * 0.55 + 0.02, c[1] * 0.42, c[2] * 0.9 + 0.05, c[3]]; }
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
