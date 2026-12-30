//! Set pieces taken from the paintings: gatehouse and tunnel, terrace with the rocking chair, ivy-grown wooden
//! balcony, lantern room, country church, rowing boat, picnic. Each is one mesh plus its walkable boxes.
use crate::mesh::*;
use crate::noise::*;
use crate::props::tower;
use crate::roads::{Tunnel, ROOF};
use crate::town::{barrel, bench, crate_, pot};
use crate::walk::Bx;
use std::f32::consts::{PI, TAU};

const G0: [f32; 2] = [0.0, 0.0];
const LIT: [f32; 2] = [1.0, 0.0];
/// colder and lighter than `pale`, for the castle
pub fn ivory() -> C3 { hex(0xf4f0e6) }
pub fn pale() -> C3 { hex(0xeadfc8) }
fn stone() -> C3 { hex(0xc9b99c) }
fn wood() -> C3 { hex(0x7d5233) }
fn iron() -> C3 { hex(0x3a4a50) }
pub fn slate() -> C3 { hex(0x5a7480) }

#[derive(Default)]
pub struct Piece { pub mesh: Mesh, pub boxes: Vec<Bx> }
impl Piece {
    fn cube(&mut self, c: V3, s: V3, col: C3) { self.mesh.cube(c, s, col); self.solid(c, s); }
    fn solid(&mut self, c: V3, s: V3) { self.boxes.push(Bx::span([c[0] - s[0] * 0.5, c[1], c[2] - s[2] * 0.5], [c[0] + s[0] * 0.5, c[1] + s[1], c[2] + s[2] * 0.5])); }
}

/// Climbing leaves along a path: `r` how far they spread, `n` how many.
pub fn ivy(m: &mut Mesh, path: &[V3], r: f32, n: usize, seed: u32) {
    let mut g = Rng::new(seed * 77 + 5);
    let was = m.mat;
    m.mat = PLAIN;
    let stem: Vec<(V3, f32)> = path.iter().map(|p| (*p, 0.018)).collect();
    m.tube(&stem, 4, hex(0x5a4228), 0.3, seed);
    for _ in 0..n * 3 / 2 {
        let u = g.f() * (path.len() - 1) as f32;
        let k = (u as usize).min(path.len() - 2);
        let off = [g.s() * r, g.s() * r * 0.8, g.s() * r];
        let c = add(lerp(path[k], path[k + 1], u.fract()), off);
        let d = norm([off[0] + g.s() * 0.2, 0.15 + g.s() * 0.35, off[2] + g.s() * 0.2]);
        let a = norm(cross(d, [0.2, 1.0, 0.1]));
        let b = cross(d, a);
        let s = g.range(0.05, 0.10);
        let t = g.f();
        let col = mul(lerp(hex(0x2c5a26), hex(0x8fae3a), t * t), g.range(0.8, 1.15));
        let p = |x: f32, y: f32| add(c, add(mul(a, x * s), mul(b, y * s)));
        let i = m.v(p(0., -1.), d, [0.; 2], G0, mul(col, 0.7));
        m.v(p(0.9, -0.1), d, [0.; 2], G0, col); m.v(p(0., 1.2), d, [0.; 2], G0, mul(col, 1.2)); m.v(p(-0.9, -0.1), d, [0.; 2], G0, col);
        m.idx.extend([i, i + 1, i + 2, i, i + 2, i + 3, i, i + 2, i + 1, i, i + 3, i + 2]);
    }
    m.mat = was;
}
pub fn window(m: &mut Mesh, c: V3, u: V3, w: f32, h: f32) {
    // pointed gothic light in a stone frame
    let n = cross(u, [0., 1., 0.]);
    let p = |x: f32, y: f32, d: f32| add(add(c, mul(u, x)), add([0., y, 0.], mul(n, d)));
    let was = m.mat;
    for (k, col, d, l) in [(1.25f32, mul(stone(), 0.85), 0.05, G0), (1.0, hex(0x33475c), 0.10, LIT)] {
        let (a, b) = (w * 0.5 * k, h * if k > 1.0 { 1.06 } else { 1.0 });
        m.with(PLAIN).quad(p(-a, 0., d), p(a, 0., d), p(a, b * 0.72, d), p(-a, b * 0.72, d), col, l);
        let i = m.v(p(-a, b * 0.72, d), n, [0.; 2], l, col);
        m.v(p(a, b * 0.72, d), n, [0.; 2], l, col); m.v(p(a * 0.62, b * 0.90, d), n, [0.; 2], l, col); m.v(p(0., b, d), n, [0.; 2], l, col); m.v(p(-a * 0.62, b * 0.90, d), n, [0.; 2], l, col);
        m.tri(i, i + 1, i + 2); m.tri(i, i + 2, i + 3); m.tri(i, i + 3, i + 4);
    }
    m.quad(p(-0.04 * w, 0., 0.13), p(0.04 * w, 0., 0.13), p(0.04 * w, h * 0.95, 0.13), p(-0.04 * w, h * 0.95, 0.13), stone(), G0);
    m.mat = was;
}
pub fn needle(m: &mut Mesh, o: V3, r: f32, h: f32, c: C3) {
    let mut q = Mesh::default();
    q.lathe(&[(r, 0., c, 0.), (r * 0.9, h * 0.45, c, 0.), (r * 1.35, h * 0.48, c, 0.), (r * 1.2, h * 0.54, c, 0.), (0.02, h, mul(c, 0.8), 0.)], 6, 0.0, 1);
    m.add(&q, Xf::at(o));
}
/// Long gabled hall with buttresses, tall lights and pinnacles; ridge along Z.
pub fn hall(w: f32, d: f32, h: f32, rh: f32, roof: C3) -> Mesh {
    let mut m = Mesh::default();
    let (x, z) = (w * 0.5, d * 0.5);
    m.cube([0., -12., 0.], [w, h + 12., d], ivory());
    m.cube([0., -12., 0.], [w * 1.08, 14., d * 1.05], stone());
    m.cube([0., h - 0.6, 0.], [w * 1.06, 0.8, d * 1.03], stone());
    for s in [1.0f32, -1.0] {
        m.tri_flat([-x * s, h, z * s], [x * s, h, z * s], [0., h + rh, z * s], pale());
        let q = [[s * (x + 0.5), h - 0.3, z + 0.4], [s * (x + 0.5), h - 0.3, -z - 0.4], [0., h + rh + 0.4, -z - 0.4], [0., h + rh + 0.4, z + 0.4]];
        if s > 0.0 { m.quad(q[0], q[1], q[2], q[3], roof, G0) } else { m.quad(q[1], q[0], q[3], q[2], roof, G0) }
        window(&mut m, [0., h * 0.25, z * s], [s, 0., 0.], w * 0.30, h * 0.85);
        let n = (d / 4.5).max(1.0) as usize;
        for k in 0..n { let q = (k as f32 + 0.5) / n as f32 * d - z; window(&mut m, [x * s, h * 0.28, q], [0., 0., -s], d / n as f32 * 0.42, h * 0.60); }
        for k in 0..=n {
            let q = k as f32 / n as f32 * d - z;
            m.cube([s * (x + 0.45), -12., q], [1.1, h * 0.86 + 12., 0.9], stone());
            needle(&mut m, [s * (x + 0.45), h * 0.86, q], 0.5, h * 0.42, pale());
        }
    }
    m
}
fn merlons(m: &mut Mesh, a: V3, b: V3, t: f32, c: C3) {
    let d = sub(b, a);
    let l = dot(d, d).sqrt();
    let n = (l / 1.7) as usize;
    let yaw = d[0].atan2(d[2]);
    let mut q = Mesh::default();
    q.mat = m.mat;
    q.cube([0.; 3], [t, 1.0, 0.95], c);
    for k in 0..n { m.add(&q, Xf::yaw(lerp(a, b, (k as f32 + 0.5) / n as f32), yaw, [1.; 3])); }
}
/// Wall in the XY plane with an arched passage of half width `a`, springing at `s`, crown at `s + a`.
fn arched(m: &mut Mesh, half: f32, top: impl Fn(f32) -> f32, a: f32, s: f32, z0: f32, z1: f32, c: C3) {
    let n = 14;
    let xs: Vec<f32> = (0..=5).map(|k| -half + (half - a) * k as f32 / 5.0).chain((1..n).map(|k| -a * (k as f32 / n as f32 * PI).cos())).chain((0..=5).map(|k| a + (half - a) * k as f32 / 5.0)).collect();
    let low = |x: f32| if x.abs() >= a - 1e-3 { -8.0 } else { s + (a * a - x * x).max(0.0).sqrt() };
    for w in xs.windows(2) {
        let (p, q) = (w[0], w[1]);
        let mid = (p + q) * 0.5;
        let (bp, bq) = if mid.abs() > a { (-8.0, -8.0) } else { (low(p).max(s), low(q).max(s)) };
        m.quad([p, bp, z1], [q, bq, z1], [q, top(q), z1], [p, top(p), z1], c, G0);
        m.quad([q, bq, z0], [p, bp, z0], [p, top(p), z0], [q, top(q), z0], c, G0);
        m.quad([p, top(p), z1], [q, top(q), z1], [q, top(q), z0], [p, top(p), z0], mul(c, 1.05), G0);
        // inside of the vault
        if mid.abs() < a { m.quad([q, bq, z1], [p, bp, z1], [p, bp, z0], [q, bq, z0], mul(c, 0.8), G0); }
    }
    for x in [-a, a] { let k = x.signum(); let q = [[x, -2., z0], [x, -2., z1], [x, s, z1], [x, s, z0]]; if k < 0.0 { m.quad(q[1], q[0], q[3], q[2], mul(c, 0.85), G0) } else { m.quad(q[0], q[1], q[2], q[3], mul(c, 0.85), G0) } }
    // voussoirs
    for (z, f) in [(z1, 1.0f32), (z0, -1.0)] { for k in 0..13 {
        let t = (k as f32 + 0.5) / 13.0 * PI;
        let mut q = Mesh::default();
        q.cube([0., 0., 0.], [a * 0.22, 0.75, 0.25], mul(c, if k % 2 == 0 { 1.12 } else { 0.95 }));
        let d = [-t.cos(), t.sin(), 0.0];
        m.add(&q, Xf { x: [t.sin(), t.cos(), 0.], y: d, z: [0., 0., 1.], o: [d[0] * a, s + d[1] * a, z + 0.02 * f] });
    } }
}

/// Two round towers and an arch over the road. Road along Z, opening 9.6 m.
pub fn gatehouse(roof: C3) -> Piece {
    let mut p = Piece::default();
    let c = pale();
    p.mesh.mat = STONES;
    arched(&mut p.mesh, 7.0, |_| 12.5, 4.6, 4.2, -3.0, 3.0, c);
    for z in [-2.8f32, 2.8] { merlons(&mut p.mesh, [-6.5, 12.5, z], [6.5, 12.5, z], 0.5, c); }
    p.mesh.mat = PLAIN;
    for s in [-1.0f32, 1.0] {
        p.mesh.add(&tower(3.5, 17.0, 10.0, roof), Xf::at([s * 8.4, 0., 0.]));
        p.solid([s * 8.6, -6., 0.], [8.0, 30.0, 7.4]);
        // banner
        let m = &mut p.mesh;
        for (z, f) in [(3.75f32, 1.0f32), (-3.75, -1.0)] {
            let q = [[s * 8.4 - 0.8 * f, 5.0, z], [s * 8.4 + 0.8 * f, 5.0, z], [s * 8.4 + 0.8 * f, 10.5, z], [s * 8.4 - 0.8 * f, 10.5, z]];
            m.with(PLAIN).quad(q[0], q[1], q[2], q[3], hex(0x2f5f9c), G0);
            m.tri_flat([s * 8.4 - 0.8 * f, 5.0, z], [s * 8.4, 3.9, z], [s * 8.4 + 0.8 * f, 5.0, z], hex(0x2f5f9c));
            m.quad([s * 8.4 - 0.25 * f, 7.0, z + 0.03 * f], [s * 8.4 + 0.25 * f, 7.0, z + 0.03 * f], [s * 8.4 + 0.25 * f, 9.2, z + 0.03 * f], [s * 8.4 - 0.25 * f, 9.2, z + 0.03 * f], hex(0xe0b85a), G0);
        }
    }
    for k in 0..3 { window(&mut p.mesh, [-3.0 + 3.0 * k as f32, 9.6, 3.0], [1., 0., 0.], 1.0, 2.2); window(&mut p.mesh, [3.0 - 3.0 * k as f32, 9.6, -3.0], [-1., 0., 0.], 1.0, 2.2); }
    p.solid([0., 8.4, 0.], [14.0, 5.0, 6.0]);
    p
}

pub const BORE: f32 = 4.3;
/// Vault, portals and lamps; origin at the mouth, road along +Z.
pub fn tunnel(t: &Tunnel) -> Piece {
    let mut p = Piece::default();
    let l = t.len;
    let c = mul(stone(), 0.95);
    let f = t.frame();
    let s = 2.8;
    let m = &mut p.mesh;
    m.mat = STONES;
    let n = 16;
    let arc = |k: usize| { let a = k as f32 / n as f32 * PI; [-BORE * a.cos(), s + BORE * a.sin()] };
    let cuts = (l / 8.0) as usize;
    for i in 0..cuts {
        let (z0, z1) = (l * i as f32 / cuts as f32, l * (i + 1) as f32 / cuts as f32);
        for k in 0..n { let (a, b) = (arc(k), arc(k + 1)); m.quad([b[0], b[1], z1], [a[0], a[1], z1], [a[0], a[1], z0], [b[0], b[1], z0], mul(c, 0.9), G0); }
        for x in [-1.0f32, 1.0] { let q = [[x * BORE, -1.5, z0], [x * BORE, -1.5, z1], [x * BORE, s, z1], [x * BORE, s, z0]]; if x < 0.0 { m.quad(q[1], q[0], q[3], q[2], c, G0) } else { m.quad(q[0], q[1], q[2], q[3], c, G0) } }
        // ribs of dressed stone, a lantern on every second one
        for k in 0..n { let (a, b) = (arc(k), arc(k + 1)); let g = |q: [f32; 2], r: f32, z: f32| [q[0] * r, s + (q[1] - s) * r, z]; let zr = z0 + 0.9; m.quad(g(b, 0.94, zr), g(a, 0.94, zr), g(a, 0.94, z0), g(b, 0.94, z0), mul(c, 1.15), G0); m.quad(g(a, 0.94, zr), g(b, 0.94, zr), g(b, 1., zr), g(a, 1., zr), c, G0); m.quad(g(b, 0.94, z0), g(a, 0.94, z0), g(a, 1., z0), g(b, 1., z0), c, G0); }
        for x in [-1.0f32, 1.0] { m.cube([x * (BORE - 0.13), -0.5, z0 + 0.45], [0.27, s + 0.5, 0.9], mul(c, 1.1)); }
        if i % 2 == 0 { let x = if i % 4 == 0 { BORE - 0.45 } else { 0.45 - BORE }; m.with(PLAIN).cube([x, 2.5, z0 + 0.45], [0.3, 0.06, 0.3], iron()); let b = m.uv2.len(); m.cube([x, 2.56, z0 + 0.45], [0.2, 0.34, 0.2], hex(0xffd890)); for u in &mut m.uv2[b..] { u[0] = 1.8; } m.cube([x, 2.90, z0 + 0.45], [0.32, 0.12, 0.32], iron()); m.mat = STONES; }
    }
    // mouths: rough masonry that follows the hill, with a cornice and ivy
    for (z0, z1, end) in [(-0.8f32, 0.5f32, 0.4f32), (l - 0.5, l + 0.8, l - 0.4)] {
        let top = |x: f32| { let q = f.p([x, 0., end]); t.over(q[0], q[2]).unwrap_or(f.o[1] + 6.0) - f.o[1] + 0.9 + 0.35 * (x * 1.9).sin() };
        arched(m, 17.0, &top, BORE, s, z0, z1, c);
        let face = if z0 < 0.0 { z0 - 0.1 } else { z1 + 0.1 };
        let f1 = if z0 < 0.0 { -1.0 } else { 1.0 };
        crate::reg_cidade::archivolt(m, BORE, s, BORE, |x| (1.0 - x * x).max(0.0).sqrt(), face - f1 * 0.1, f1, 4, 0, 5);
        for x in [-1.0f32, 1.0] { crate::kit::buttress(m, [x * 7.6, -3.0, face - f1 * 0.2], [0., 0., f1], 1.9, 2.2, 14.0, mul(c, 1.1), 0); }
        m.mat = ROCK;
        m.cube([0., 9.0, face], [13.4, 0.5, 0.9], mul(c, 1.15));
        m.mat = STONES;
        for k in 0..6 {
            let x = [-11.0f32, -8.2, -4.4, 4.0, 8.8, 12.4][k];
            let y = top(x);
            let drop = [5.5f32, 7.0, 1.6, 2.4, 6.0, 4.6][k];
            ivy(m, &[[x, y, face], [x + 0.4, y - drop * 0.4, face], [x - 0.2, y - drop * 0.7, face], [x + 0.3, y - drop, face]], 0.75, 170, k as u32 + (z0 > 0.0) as u32 * 9);
        }
    }
    // paved floor, side walls, haunches of the vault
    p.mesh.with(STONES).quad([BORE, -0.03, -0.8], [-BORE, -0.03, -0.8], [-BORE, -0.03, l + 0.8], [BORE, -0.03, l + 0.8], mul(c, 0.8), G0);
    p.solid([0., -2.03, l * 0.5], [BORE * 2.0, 2.0, l + 1.6]);
    for x in [-1.0f32, 1.0] {
        p.solid([x * (BORE + 1.7), -4., l * 0.5], [3.4, 11.5, l + 1.6]);
        p.solid([x * (BORE - 0.5), s + 2.2, l * 0.5], [1.4, 4.0, l]);
        p.solid([x * (BORE - 1.6), s + 3.5, l * 0.5], [1.4, 3.0, l]);
        // the masonry either side of the mouths
        for z in [-0.15, l + 0.15] { for k in 0..5 {
            let v = BORE + 1.3 + 2.55 * k as f32;
            let q = f.p([x * v, 0., z.clamp(0.4, l - 0.4)]);
            let top = t.over(q[0], q[2]).unwrap_or(f.o[1] + 6.0) - f.o[1] + 0.5;
            if top > 0.5 { p.solid([x * v, -4., z], [2.6, top + 4.0, 1.6]); }
        } }
    }
    p.solid([0., s + BORE - 0.1, l * 0.5], [BORE * 2.0, 1.9, l + 1.6]);
    p
}
/// The hill as it stood before the cutting; drawn with the terrain's own paint. World coordinates.
pub fn cap(t: &Tunnel) -> Mesh {
    let mut m = Mesh::default();
    let f = t.frame();
    let (nu, nv) = (t.rows(), (ROOF * 2.0 / 2.0) as usize + 1);
    for i in 0..nu { for j in 0..nv {
        let q = f.p([j as f32 * 2.0 - ROOF, 0., i as f32 * 2.0]);
        // tucked under the hillside at both long edges
        let e = (j.min(nv - 1 - j) as f32 / 2.0).min(1.0);
        m.v([q[0], t.roof[i * nv + j] + 0.12 - 0.9 * (1.0 - e), q[2]], [0., 1., 0.], [0.; 2], G0, [1.; 3]);
    } }
    for i in 0..nu as u32 - 1 { for j in 0..nv as u32 - 1 { let a = i * nv as u32 + j; let w = nv as u32; m.tri(a, a + w, a + 1); m.tri(a + 1, a + w, a + w + 1); } }
    m.resmooth();
    // whichever way the winding came out, the hill faces the sky
    if m.nrm.iter().map(|n| n[1]).sum::<f32>() < 0.0 { for n in &mut m.nrm { *n = mul(*n, -1.0); } for t in m.idx.chunks_mut(3) { t.swap(1, 2); } }
    m
}

/// Humpbacked stone bridge for a country road, bank `a` to bank `b`; built in world axes around `a`.
pub fn span(a: V3, b: V3) -> Piece {
    let mut p = Piece::default();
    let d = sub(b, a);
    let l = d[0].hypot(d[2]);
    let c = stone();
    let n = (l / 1.2).ceil() as usize;
    let hump = 1.2 + l * 0.05;
    let y = |t: f32| d[1] * t + hump * (1.0 - (2.0 * t - 1.0).powi(2)).powf(0.8);
    let arches = (l / 15.0).ceil().max(1.0);
    let under = |t: f32| { let q = (t * arches).fract() * 2.0 - 1.0; let r = l / arches * 0.5; (y(t) - 0.8).min(-a[1] - 1.5 + (r * 0.72).min(y(0.5) + a[1] + 0.9) * (1.0 - (q * 1.12).powi(2)).max(0.0).sqrt()) };
    let m = &mut p.mesh;
    m.mat = STONES;
    for k in 0..n {
        let (t0, t1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let (z0, z1, y0, y1) = (t0 * l, t1 * l, y(t0), y(t1));
        m.quad([-2.4, y0, z0], [-2.4, y1, z1], [2.4, y1, z1], [2.4, y0, z0], mul(c, 0.95), G0);
        for s in [-1.0f32, 1.0] {
            let (i, o) = (s * 2.1, s * 2.6);
            let (u0, u1) = (under(t0), under(t1));
            let q = [[o, u0, z0], [o, u1, z1], [o, y1 + 0.85, z1], [o, y0 + 0.85, z0]];
            if s < 0.0 { m.quad(q[0], q[1], q[2], q[3], c, G0) } else { m.quad(q[1], q[0], q[3], q[2], c, G0) }
            let q = [[i, y0, z0], [i, y1, z1], [i, y1 + 0.85, z1], [i, y0 + 0.85, z0]];
            if s > 0.0 { m.quad(q[0], q[1], q[2], q[3], c, G0) } else { m.quad(q[1], q[0], q[3], q[2], c, G0) }
            let (e, f) = (i.min(o) - 0.08, i.max(o) + 0.08);
            m.quad([e, y0 + 0.88, z0], [e, y1 + 0.88, z1], [f, y1 + 0.88, z1], [f, y0 + 0.88, z0], mul(c, 1.15), G0);
        }
        m.quad([2.6, under(t0), z0], [2.6, under(t1), z1], [-2.6, under(t1), z1], [-2.6, under(t0), z0], mul(c, 0.7), G0);
        p.boxes.push(Bx::span([-2.6, y0.max(y1) - 1.4, z0], [2.6, (y0 + y1) * 0.5, z1]));
        for s in [-1.0f32, 1.0] { p.boxes.push(Bx::span([s * 2.1, y0.min(y1) - 0.5, z0], [s * 2.6, y0.max(y1) + 1.0, z1])); }
    }
    for s in [-1.0f32, 1.0] { for z in [0.0, l] { p.mesh.cube([s * 2.4, y(z / l) - 2.0, z], [0.9, 3.2, 0.9], mul(c, 1.1)); } ivy(&mut p.mesh, &[[s * 2.75, y(0.2) + 0.8, l * 0.2], [s * 2.75, y(0.22) - 0.2, l * 0.22], [s * 2.75, y(0.24) - 1.0, l * 0.25]], 0.5, 90, 3); }
    p
}

fn rocking_chair(m: &mut Mesh, o: Xf) {
    let mut q = Mesh::default();
    q.mat = PLANKS;
    let w = hex(0x6e4229);
    for s in [-1.0f32, 1.0] {
        let x = s * 0.34;
        let r: Vec<(V3, f32)> = (0..=10).map(|k| { let a = (k as f32 / 10.0 - 0.5) * 1.25; ([x, 0.03 + 0.95 * (1.0 - a.cos()), 0.95 * a.sin() * 1.05 - 0.06], 0.032) }).collect();
        q.tube(&r, 6, w, 0., 1);
        q.tube(&[([x, 0.10, 0.30], 0.032), ([x, 0.46, 0.31], 0.034), ([x, 0.74, 0.33], 0.03)], 6, w, 0., 1);
        q.tube(&[([x, 0.09, -0.30], 0.032), ([x, 0.48, -0.27], 0.036), ([x * 1.02, 0.95, -0.40], 0.034), ([x * 1.02, 1.42, -0.56], 0.03), ([x * 1.02, 1.50, -0.59], 0.045), ([x * 1.02, 1.54, -0.60], 0.01)], 6, w, 0., 1);
        q.cube([x, 0.74, 0.02], [0.10, 0.045, 0.78], w);
        for (y, z) in [(0.22f32, 0.0f32), (0.34, 0.0)] { q.cube([x, y, z], [0.03, 0.035, 0.6], w); }
    }
    for k in 0..7 { q.cube([0., 0.455, -0.26 + 0.09 * k as f32], [0.66, 0.035, 0.075], mul(w, if k % 2 == 0 { 1.1 } else { 0.95 })); }
    for y in [0.24f32, 0.36] { q.cube([0., y, 0.31], [0.66, 0.035, 0.03], w); }
    let back = |x: f32, t: f32| [x, 0.58 + 0.82 * t, -0.29 - 0.28 * t];
    for k in 0..6 { let x = -0.25 + 0.1 * k as f32; q.tube(&[(back(x, 0.0), 0.017), (back(x, 0.55), 0.020), (back(x, 1.0), 0.017)], 5, w, 0., 1); }
    for t in [0.0f32, 1.0] { let c = back(0., t); q.cube([0., c[1] - 0.05, c[2]], [0.68, 0.11, 0.04], w); }
    m.add(&q, o);
}

/// Flagged terrace on the overlook: low curved wall, rocking chair, pots, and the ivy tower. Faces +Z.
pub fn terrace() -> Piece {
    let mut p = Piece::default();
    let c = hex(0xcdbb98);
    let mut g = Rng::new(17);
    // flags fitted round the disc, grass in the joints
    p.mesh.mat = PLAIN;
    p.mesh.lathe(&[(14.2, -6.0, mul(c, 0.8), 0.), (14.0, 0.02, mul(c, 0.8), 0.), (0.0, 0.03, hex(0x6f7f3c), 0.)], 40, 0., 1);
    for j in 0..9 { let r0 = j as f32 * 1.52; let n = if j == 0 { 1 } else { (r0 * 3.3) as usize }; for k in 0..n {
        let a = |q: f32| (k as f32 + q + 0.37 * (j % 2) as f32) / n as f32 * TAU;
        let (i, o) = (r0 + 0.06, r0 + 1.46);
        let gap = 0.05 / (r0 + 0.6);
        let h = 0.05 + 0.05 * g.f();
        let col = mul(lerp(c, hex(0xa8946e), g.f()), g.range(0.88, 1.12));
        let q = |r: f32, t: f32, y: f32| { let b = a(t) + if t < 0.5 { gap } else { -gap }; [b.sin() * r, y, b.cos() * r] };
        if j == 0 { let mut d = Mesh::default(); d.lathe(&[(1.4, -0.1, col, 0.), (1.38, h, col, 0.), (0., h, col, 0.)], 9, 0.1, 3); p.mesh.add(&d, Xf::at([0.; 3])); continue; }
        p.mesh.quad(q(o, 0., h), q(o, 1., h), q(i, 1., h), q(i, 0., h), col, G0);
        p.mesh.quad(q(o, 0., -0.1), q(o, 1., -0.1), q(o, 1., h), q(o, 0., h), mul(col, 0.8), G0);
        p.mesh.quad(q(i, 1., -0.1), q(i, 0., -0.1), q(i, 0., h), q(i, 1., h), mul(col, 0.7), G0);
    } }
    p.boxes.push(Bx::span([-10., -3., -10.], [10., 0.08, 10.]));
    for a in 0..4 { let (s, k) = (a as f32 * PI * 0.5).sin_cos(); p.boxes.push(Bx::span([s * 10. - 5.8 * k.abs() - 1.5 * s.abs(), -3., k * 10. - 5.8 * s.abs() - 1.5 * k.abs()], [s * 11.6 + 5.8 * k.abs() + 1.5 * s.abs(), 0.08, k * 11.6 + 5.8 * s.abs() + 1.5 * k.abs()])); }
    // the low wall along the drop
    p.mesh.mat = STONES;
    for k in 0..26 {
        let (a0, a1) = (-1.25 + 2.5 * k as f32 / 26.0, -1.25 + 2.5 * (k + 1) as f32 / 26.0);
        let m = (a0 + a1) * 0.5;
        let h = 0.42 + 0.10 * g.f();
        let mut q = Mesh::default();
        q.with(STONES).cube([0., -0.3, 0.], [1.36, h + 0.3, 0.75], mul(c, g.range(0.85, 1.08)));
        q.with(PLAIN).cube([0., h, 0.], [1.40, 0.14, 0.90], mul(c, g.range(1.0, 1.16)));
        let o = [m.sin() * 13.5, 0., m.cos() * 13.5];
        p.mesh.add(&q, Xf::yaw(o, m, [1.; 3]));
        p.boxes.push(Bx::span([o[0] - 0.6, -0.5, o[2] - 0.6], [o[0] + 0.6, h + 0.14, o[2] + 0.6]));
    }
    rocking_chair(&mut p.mesh, Xf::yaw([1.6, 0.09, 2.6], -0.5, [1.12; 3]));
    p.solid([1.6, 0., 2.6], [0.8, 0.9, 1.1]);
    // tea table
    p.mesh.with(PLANKS).tube(&[([0.35, 0.62, 3.1], 0.34), ([0.35, 0.66, 3.1], 0.35), ([0.35, 0.665, 3.1], 0.01)], 16, wood(), 0., 1);
    p.mesh.tube(&[([0.35, 0.08, 3.1], 0.13), ([0.35, 0.2, 3.1], 0.04), ([0.35, 0.62, 3.1], 0.05)], 8, wood(), 0., 1);
    p.mesh.with(PLAIN).blob([0.28, 0.77, 3.05], [0.11, 0.10, 0.11], 12, hex(0x4f7f96), 0.02, 1);
    p.mesh.blob([0.52, 0.71, 3.2], [0.045, 0.045, 0.045], 8, hex(0xe8dcc0), 0., 1);
    for (k, (x, z, s)) in [(4.7f32, 3.0f32, 2.0f32), (5.6, 1.7, 2.4), (4.3, 1.5, 1.6), (6.3, 3.3, 1.7), (-6.6, 4.4, 2.0), (-7.4, 3.0, 1.5)].into_iter().enumerate() { pot(&mut p.mesh, [x, 0.08, z], s, k as u32 * 2 + 1); p.solid([x, 0., z], [0.5 * s, 0.5 * s, 0.5 * s]); }
    // round tower with a doorway, grown over with ivy
    let (tx, tz, r) = (8.6f32, -4.2f32, 3.4f32);
    let mut t = tower(r, 15.0, 7.5, hex(0x9a5a45));
    for c in &mut t.col { if c[0] > 0.6 { c[3] = alpha(STONES); } }
    p.mesh.add(&t, Xf::at([tx, 0., tz]));
    for k in 0..14 {
        let a = 2.2 + k as f32 * 0.42;
        let q = |a: f32, y: f32| [tx + a.cos() * (r + 0.12), y, tz + a.sin() * (r + 0.12)];
        let h = g.range(4.0, 13.0);
        ivy(&mut p.mesh, &[q(a, 0.), q(a + 0.10, h * 0.35), q(a - 0.08, h * 0.7), q(a + 0.05, h)], 0.55, 260, k + 40);
    }
    let a = 2.5f32;
    let mut d = Mesh::default();
    d.with(PLANKS).cube([0., 0., 0.], [1.3, 2.3, 0.3], hex(0x5e3f2a));
    d.with(STONES).cube([0., 2.3, 0.], [1.9, 0.35, 0.5], c);
    for x in [-0.8f32, 0.8] { d.cube([x, 0., 0.], [0.3, 2.3, 0.5], c); }
    p.mesh.add(&d, Xf::yaw([tx + a.cos() * (r + 0.25), 0., tz + a.sin() * (r + 0.25)], PI * 0.5 - a, [1.; 3]));
    p.solid([tx, 0., tz], [6.4, 16., 6.4]);
    bench(&mut p.mesh, &mut p.boxes, [-7.5, 0.08, -4.0], 0.0);
    p
}

/// Timber balcony in the treetops, open towards +Z, wound with ivy.
pub fn gazebo() -> Piece {
    let mut p = Piece::default();
    let w = hex(0x7a4a2e);
    let (x, z) = (4.2f32, 3.4f32);
    p.mesh.mat = PLANKS;
    p.cube([0., -0.22, 0.], [x * 2.0 + 0.8, 0.22, z * 2.0 + 0.8], mul(w, 1.15));
    for sx in [-1.0f32, 0.0, 1.0] { for sz in [-1.0f32, 1.0] { p.mesh.tube(&[([sx * x, -14.0, sz * z], 0.22), ([sx * x, -0.2, sz * z], 0.20)], 8, mul(w, 0.8), 0.1, 2); } }
    let posts = [[-x, z], [-x * 0.36, -z], [x, z], [-x, -z], [x, -z], [x * 0.36, -z], [-x, 0.], [x, 0.0f32]];
    for (k, q) in posts.iter().enumerate() {
        p.cube([q[0], 0., q[1]], [0.26, 3.9, 0.26], w);
        ivy(&mut p.mesh, &[[q[0], 0., q[1]], [q[0] + 0.12, 1.2, q[1] - 0.1], [q[0] - 0.1, 2.3, q[1] + 0.1], [q[0], 4.0, q[1]]], 0.32, 330, k as u32 + 60);
    }
    let m = &mut p.mesh;
    m.mat = PLANKS;
    for s in [-1.0f32, 1.0] {
        m.cube([0., 3.9, s * z], [x * 2.0 + 1.0, 0.3, 0.28], w);
        m.cube([s * x, 3.9, 0.], [0.28, 0.3, z * 2.0 + 1.0], w);
        for q in [[-x, z], [x, z], [-x, -z], [x, -z]] { m.tube(&[([q[0], 3.1, q[1]], 0.07), ([q[0] - q[0].signum() * 0.8, 3.9, q[1]], 0.07)], 5, w, 0., 1); m.tube(&[([q[0], 3.1, q[1]], 0.07), ([q[0], 3.9, q[1] - q[1].signum() * 0.8], 0.07)], 5, w, 0., 1); }
        // shingled roof, two slopes
        let q = [[s * (x + 1.0), 4.0, z + 1.0], [s * (x + 1.0), 4.0, -z - 1.0], [0., 6.3, -z - 1.0], [0., 6.3, z + 1.0]];
        m.mat = TILES;
        if s > 0.0 { m.quad(q[0], q[1], q[2], q[3], hex(0x8a5638), G0) } else { m.quad(q[1], q[0], q[3], q[2], hex(0x8a5638), G0) }
        m.mat = PLANKS;
        if s > 0.0 { m.quad(sub(q[1], [0., 0.1, 0.]), sub(q[0], [0., 0.1, 0.]), sub(q[3], [0., 0.1, 0.]), sub(q[2], [0., 0.1, 0.]), mul(w, 0.7), G0) } else { m.quad(sub(q[0], [0., 0.1, 0.]), sub(q[1], [0., 0.1, 0.]), sub(q[2], [0., 0.1, 0.]), sub(q[3], [0., 0.1, 0.]), mul(w, 0.7), G0) }
        for k in 0..6 { let zz = -z + z * 2.0 * k as f32 / 5.0; m.tube(&[([s * (x + 0.9), 3.98, zz], 0.08), ([0., 6.15, zz], 0.08)], 5, w, 0., 1); }
    }
    // rails: the view side is open in the middle
    for (a, b) in [([-x, z], [-1.3f32, z]), ([1.3, z], [x, z]), ([-x, -z], [-x, z]), ([x, -z], [x, z])] {
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let at = |t: f32, y: f32| [mix(a[0], b[0], t), y, mix(a[1], b[1], t)];
        for y in [0.35f32, 0.98] { p.mesh.tube(&[(at(0., y), 0.06), (at(1., y), 0.06)], 6, w, 0., 1); }
        let n = (l / 0.45) as usize;
        for k in 1..n { let t = k as f32 / n as f32; p.mesh.tube(&[(at(t, 0.), 0.035), (at(t, 0.98), 0.035)], 5, w, 0., 1); }
        p.boxes.push(Bx::span([a[0].min(b[0]) - 0.1, 0., a[1].min(b[1]) - 0.1], [a[0].max(b[0]) + 0.1, 1.05, a[1].max(b[1]) + 0.1]));
    }
    // hanging curtains of ivy along the eaves
    let mut g = Rng::new(8);
    for k in 0..16 { let xx = -x - 0.7 + (x * 2.0 + 1.4) * k as f32 / 15.0; if xx.abs() < 1.6 { continue; } let l = g.range(0.4, 1.7); ivy(&mut p.mesh, &[[xx, 4.05, z + 0.8], [xx + 0.1, 4.05 - l * 0.5, z + 0.75], [xx, 4.05 - l, z + 0.8]], 0.28, 110, k + 80); }
    for k in 0..10 { let zz = -z + z * 2.0 * k as f32 / 9.0; for s in [-1.0f32, 1.0] { let l = g.range(0.4, 1.5); ivy(&mut p.mesh, &[[s * (x + 0.8), 4.1, zz], [s * (x + 0.8), 4.1 - l * 0.5, zz], [s * (x + 0.75), 4.1 - l, zz]], 0.3, 100, k + 120); } }
    bench(&mut p.mesh, &mut p.boxes, [-2.6, 0., -2.6], 0.0);
    pot(&mut p.mesh, [3.5, 0., 2.6], 1.4, 2); pot(&mut p.mesh, [3.4, 0., -2.6], 1.7, 3); pot(&mut p.mesh, [-3.5, 0., 2.7], 1.2, 4);
    p.mesh.with(WEAVE).cube([0.3, 0., 0.9], [2.4, 0.03, 1.8], hex(0x8c3c34));
    p.mesh.with(PLAIN).blob([1.0, 0.16, 0.6], [0.34, 0.14, 0.26], 12, hex(0xb8743c), 0.05, 1);
    // stair to the hillside behind
    for k in 0..8 { let k = k as f32; p.cube([0., -0.24 * (k + 1.0) - 0.1, -z - 0.6 - 0.36 * k], [2.0, 0.1, 0.42], w); }
    p
}

/// Village church: nave, square tower with a spire. Door towards +Z.
pub fn church() -> Piece {
    let mut p = Piece::default();
    let roof = hex(0xa85a40);
    let mut h = hall(9.0, 18.0, 7.5, 6.5, roof);
    for c in &mut h.col { if (c[0] - pale()[0]).abs() < 0.01 { c[3] = alpha(PLASTER); } }
    p.mesh.add(&h, Xf::at([0., 0., -5.0]));
    p.solid([0., -3., -5.0], [10.4, 13.0, 18.5]);
    let m = &mut p.mesh;
    m.with(STONES).cube([0., -6., 6.8], [6.4, 26.0, 6.4], pale());
    for y in [6.5f32, 13.0, 19.6] { m.cube([0., y, 6.8], [7.0, 0.5, 7.0], stone()); }
    m.mat = PLAIN;
    for (u, o) in [([1.0f32, 0., 0.], [0., 0., 10.0]), ([-1., 0., 0.], [0., 0., 3.6]), ([0., 0., -1.0f32], [3.2, 0., 6.8]), ([0., 0., 1.], [-3.2, 0., 6.8])] { for q in [-1.0f32, 1.0] { window(m, add(add(o, mul(u, q)), [0., 14.6, 0.]), u, 1.1, 3.6); } window(m, add(o, [0., 8.4, 0.]), u, 1.0, 2.8); }
    for sx in [-1.0f32, 1.0] { for sz in [-1.0f32, 1.0] { needle(m, [sx * 3.0, 20.0, 6.8 + sz * 3.0], 0.42, 3.6, pale()); } }
    let mut s = Mesh::default();
    s.with(TILES).lathe(&[(4.3, 20.0, slate(), 0.), (2.0, 25.5, slate(), 0.), (0.9, 31.0, slate(), 0.), (0.04, 37.0, slate(), 0.)], 8, 0., 1);
    m.add(&s.facet(), Xf::at([0., 0., 6.8]));
    m.with(PLAIN).cube([0., 37.0, 6.8], [0.12, 2.0, 0.12], hex(0xd9b45a)); m.cube([0., 38.0, 6.8], [0.9, 0.12, 0.12], hex(0xd9b45a));
    m.with(PLANKS).cube([0., 0., 10.0], [2.0, 3.2, 0.2], hex(0x5e3f2a));
    m.with(STONES).cube([0., -1., 10.8], [3.6, 1.12, 1.8], stone());
    for x in [-1.25f32, 1.25] { m.cube([x, 0., 10.1], [0.45, 3.5, 0.5], stone()); }
    m.cube([0., 3.3, 10.1], [3.2, 0.5, 0.6], stone());
    p.solid([0., -3., 6.8], [6.8, 24.0, 6.8]);
    p.solid([0., -1., 10.8], [3.6, 1.12, 1.8]);
    // yard wall and yews
    for k in 0..18 { let a = 0.42 + k as f32 / 18.0 * (TAU - 0.55); let o = [a.sin() * 15.5, 0., a.cos() * 15.5]; let mut q = Mesh::default(); q.with(STONES).cube([0., -1.5, 0.], [5.1, 2.4, 0.55], stone()); p.mesh.add(&q, Xf::yaw(o, a, [1.; 3])); }
    p
}

/// Rowing boat with a high carved prow, lantern and paddle; bow towards -Z.
pub fn boat() -> Piece {
    let mut p = Piece::default();
    let m = &mut p.mesh;
    m.mat = PLANKS;
    let c = hex(0x4a3428);
    let n = 14;
    let sec = |k: usize| { let t = k as f32 / n as f32; let u = t * 2.0 - 1.0; let w = 0.78 * (1.0 - u.abs().powf(2.6)).max(0.0).powf(0.7) + 0.02; (3.1 * u, w, 0.42 + 0.55 * u.abs().powf(2.4) + if u < 0.0 { 0.28 * (-u).powi(4) } else { 0.0 }) };
    for k in 0..n {
        let ((z0, w0, h0), (z1, w1, h1)) = (sec(k), sec(k + 1));
        for s in [-1.0f32, 1.0] { for (f, g, y0, y1) in [(0.0f32, 0.62f32, -0.22f32, -0.10f32), (0.62, 0.90, -0.10, 0.18), (0.90, 1.0, 0.18, 1.0)] {
            let y = |v: f32, h: f32| if v > 0.9 { h } else { v };
            let a = [[s * w0 * f, y(y0, h0), z0], [s * w1 * f, y(y0, h1), z1], [s * w1 * g, y(y1, h1), z1], [s * w0 * g, y(y1, h0), z0]];
            let b = |q: V3| [q[0] * 0.93, q[1] + 0.02, q[2] * 0.98];
            if s < 0.0 { m.quad(a[0], a[1], a[2], a[3], c, G0); m.quad(b(a[1]), b(a[0]), b(a[3]), b(a[2]), mul(c, 1.25), G0); } else { m.quad(a[1], a[0], a[3], a[2], c, G0); m.quad(b(a[0]), b(a[1]), b(a[2]), b(a[3]), mul(c, 1.25), G0); }
        } m.tube(&[([s * w0, h0, z0], 0.045), ([s * w1, h1, z1], 0.045)], 6, mul(c, 1.3), 0., 1); }
    }
    for z in [-1.3f32, 0.3, 1.6] { m.cube([0., 0.22, z], [1.25, 0.06, 0.34], mul(c, 1.4)); }
    // curled prow and stern post
    m.tube(&[([0., 0.1, -3.0], 0.09), ([0., 0.9, -3.15], 0.09), ([0., 1.45, -3.35], 0.075), ([0., 1.72, -3.25], 0.06), ([0., 1.66, -3.08], 0.045)], 8, c, 0.1, 3);
    m.tube(&[([0., 0.1, 3.0], 0.08), ([0., 0.95, 3.12], 0.08), ([0., 1.15, 3.2], 0.05)], 8, c, 0.1, 3);
    // lantern on a crook
    m.tube(&[([0., 0.7, -2.6], 0.045), ([0., 1.9, -2.5], 0.04), ([0., 2.35, -2.2], 0.035), ([0., 2.3, -1.85], 0.03)], 7, mul(c, 1.3), 0.15, 5);
    m.mat = PLAIN;
    let i = hex(0x2c2a30);
    for (y, s) in [(1.62f32, 0.30f32), (2.06, 0.34), (2.13, 0.18)] { m.cube([0., y, -1.85], [s, 0.07, s], i); }
    for (x, z) in [(-0.12f32, -0.12f32), (0.12, -0.12), (-0.12, 0.12), (0.12, 0.12)] { m.cube([x, 1.66, -1.85 + z], [0.025, 0.42, 0.025], i); }
    let b = m.uv2.len();
    m.cube([0., 1.69, -1.85], [0.19, 0.36, 0.19], hex(0xffd890));
    for u in &mut m.uv2[b..] { u[0] = 9.0; }
    // paddle, pack and blanket
    m.with(PLANKS).tube(&[([0.45, 0.55, 0.4], 0.028), ([1.35, 0.2, 1.7], 0.028), ([1.42, 0.17, 1.8], 0.075), ([1.7, 0.02, 2.2], 0.09), ([1.75, 0.0, 2.27], 0.02)], 6, mul(c, 1.5), 0., 1);
    m.with(PLAIN).blob([-0.1, 0.42, 1.9], [0.32, 0.26, 0.24], 10, hex(0x5a4a52), 0.12, 2);
    m.with(WEAVE).blob([0., 0.32, 1.2], [0.42, 0.10, 0.3], 10, hex(0x3f5f86), 0.12, 2);
    p.boxes.push(Bx::span([-0.7, -0.4, -2.4], [0.7, 0.05, 2.4]));
    for s in [-1.0f32, 1.0] { p.boxes.push(Bx::span([s * 0.66, -0.4, -2.2], [s * 0.8, 0.45, 2.2])); }
    p
}

/// Blanket, basket, kettle over a small fire.
pub fn picnic() -> Piece {
    let mut p = Piece::default();
    let m = &mut p.mesh;
    m.with(WEAVE).cube([0., 0.02, 0.], [2.6, 0.03, 2.0], hex(0xb8483c));
    m.with(PLAIN).cube([0., 0.015, 0.], [2.75, 0.025, 2.15], hex(0xe8d8b0));
    let b = hex(0xb08448);
    let mut q = Mesh::default();
    q.with(WEAVE).lathe(&[(0.24, 0., b, 0.), (0.30, 0.24, b, 0.), (0.31, 0.27, mul(b, 1.2), 0.), (0.27, 0.25, b, 0.), (0., 0.2, mul(b, 0.5), 0.)], 16, 0., 1);
    let h: Vec<(V3, f32)> = (0..=10).map(|k| { let a = k as f32 / 10.0 * PI; ([a.cos() * 0.30, 0.25 + a.sin() * 0.28, 0.], 0.02) }).collect();
    q.with(PLAIN).tube(&h, 6, b, 0., 1);
    for k in 0..6 { let a = k as f32 * 1.05; q.blob([a.cos() * 0.13, 0.28, a.sin() * 0.13], [0.07; 3], 8, [hex(0xc8382e), hex(0xd88a3a), hex(0x7a9a3a)][k % 3], 0.05, k as u32); }
    m.add(&q, Xf::at([0.7, 0.05, 0.4]));
    m.blob([-0.2, 0.12, 0.2], [0.20, 0.09, 0.11], 10, hex(0xc98a45), 0.12, 2);
    m.blob([-0.6, 0.11, -0.3], [0.12, 0.10, 0.12], 10, hex(0xf0cf6a), 0.05, 3);
    for (x, z) in [(0.1f32, -0.5f32), (-0.7, 0.5)] { m.blob([x, 0.09, z], [0.06, 0.055, 0.06], 8, hex(0xe8dcc0), 0., 1); }
    // fire with a kettle on a tripod
    let f = [-2.1f32, 0., -0.6];
    for k in 0..9 { let a = k as f32 * 0.7; m.blob(add(f, [a.cos() * 0.42, 0.04, a.sin() * 0.42]), [0.13, 0.09, 0.11], 7, hex(0x8a8378), 0.3, k); }
    for k in 0..3 { let a = k as f32 * 2.1 + 0.4; m.tube(&[(add(f, [a.cos() * 0.6, 0., a.sin() * 0.6]), 0.025), (add(f, [0., 1.15, 0.]), 0.02)], 5, wood(), 0.1, k); m.tube(&[(add(f, [a.cos() * 0.3, 0.05, a.sin() * 0.3]), 0.05), (add(f, [-a.cos() * 0.15, 0.12, -a.sin() * 0.15]), 0.045)], 5, hex(0x4a2f20), 0.2, k); }
    m.tube(&[(add(f, [0., 1.1, 0.]), 0.008), (add(f, [0., 0.72, 0.]), 0.008)], 4, iron(), 0., 1);
    m.blob(add(f, [0., 0.56, 0.]), [0.15, 0.13, 0.15], 12, hex(0x4a5058), 0.02, 1);
    m.tube(&[(add(f, [0.12, 0.56, 0.]), 0.03), (add(f, [0.25, 0.68, 0.]), 0.018)], 6, hex(0x4a5058), 0., 1);
    let b = m.uv2.len();
    for k in 0..5 { let a = k as f32 * 1.26; m.tube(&[(add(f, [a.cos() * 0.10, 0.08, a.sin() * 0.10]), 0.07), (add(f, [a.cos() * 0.06, 0.24, a.sin() * 0.06]), 0.045), (add(f, [0., 0.36 + 0.03 * k as f32, 0.]), 0.004)], 6, if k % 2 == 0 { hex(0xff9a38) } else { hex(0xffd060) }, 0.2, k); }
    for u in &mut m.uv2[b..] { u[0] = 2.0; }
    p.solid(f, [0.8, 0.5, 0.8]);
    p
}

/// Lighthouse with a room behind iron-framed lights at its top: desk, map, shelves, and a gallery outside.
pub fn lighthouse() -> Piece {
    let mut p = Piece::default();
    let (w, t) = (pale(), hex(0x3c6470));
    let y = 37.0f32;
    let r = 5.6f32;
    let m = &mut p.mesh;
    m.with(STONES).lathe(&[(9.0, -8.0, stone(), 0.), (8.2, 2.0, stone(), 0.), (7.0, 4.0, w, 0.)], 24, 0.0, 1);
    m.with(PLASTER).lathe(&[(6.9, 4.0, w, 0.), (5.9, 18.0, w, 0.), (5.2, 33.0, w, 0.)], 24, 0.0, 1);
    m.with(PLAIN).lathe(&[(6.35, 14.0, t, 0.), (6.05, 19.0, t, 0.)], 24, 0.0, 1);
    m.with(PLANKS).lathe(&[(5.2, 33.0, wood(), 0.), (7.9, y - 0.5, wood(), 0.), (8.0, y - 0.3, wood(), 0.), (8.0, y, mul(wood(), 1.2), 0.), (0.0, y + 0.01, hex(0x6f7f80), 0.)], 32, 0.0, 1);
    for k in 0..4 { let a = k as f32 * PI * 0.5 + 0.4; for q in 0..3 { let yy = 8.0 + 8.0 * q as f32; let rr = 6.75 - (yy - 4.0) * 0.062; window(m, [a.cos() * rr, yy, a.sin() * rr], [a.sin(), 0., -a.cos()], 1.1, 2.4); } }
    // iron ribs that lean and meet in the dome, two rings, spandrels
    let ribs = 16;
    let door = 0.35f32; // angle of the opening on the gallery
    let at = |a: f32, r: f32, yy: f32| [a.sin() * r, yy, a.cos() * r];
    for k in 0..ribs {
        let a = k as f32 / ribs as f32 * TAU;
        m.with(PLAIN).tube(&[(at(a, r, y), 0.12), (at(a, r, y + 4.2), 0.10), (at(a, r * 0.80, y + 5.7), 0.09), (at(a, r * 0.40, y + 6.7), 0.08), (at(a, 0.1, y + 7.1), 0.08)], 6, iron(), 0., 1);
        let b = (k as f32 + 1.0) / ribs as f32 * TAU;
        for (yy, rr, th) in [(y + 2.3, r, 0.05f32), (y + 4.2, r, 0.11), (y + 5.7, r * 0.80, 0.06)] { m.tube(&[(at(a, rr, yy), th), (at((a + b) * 0.5, rr * 1.005, yy), th), (at(b, rr, yy), th)], 5, iron(), 0., 1); }
        let way = { let d = ((a + b) * 0.5 - door + PI).rem_euclid(TAU) - PI; d.abs() < 0.25 };
        if !way {
            m.tube(&[(at(a, r, y + 0.9), 0.05), (at(b, r, y + 0.9), 0.05)], 5, iron(), 0., 1);
            // rounded corners of the panes
            m.tube(&[(at(a, r, y + 3.6), 0.05), (at(a + (b - a) * 0.25, r, y + 4.1), 0.05)], 4, iron(), 0., 1);
            m.tube(&[(at(b, r, y + 3.6), 0.05), (at(b - (b - a) * 0.25, r, y + 4.1), 0.05)], 4, iron(), 0., 1);
            let c = at((a + b) * 0.5, r, y);
            p.boxes.push(Bx::span([c[0] - 0.75, y - 1.0, c[2] - 0.75], [c[0] + 0.75, y + 1.0, c[2] + 0.75]));
        }
        // roof of dull green copper between the upper ribs
        for (r0, y0, r1, y1) in [(r * 0.82, y + 5.75, r * 0.42, y + 6.78), (r * 0.42, y + 6.78, 0.1, y + 7.2)] { let q = [at(a, r0, y0), at(b, r0, y0), at(b, r1, y1), at(a, r1, y1)]; m.quad(q[0], q[1], q[2], q[3], t, G0); m.quad(q[1], q[0], q[3], q[2], mul(t, 0.6), G0); }
    }
    m.lathe(&[(0.5, y + 7.0, t, 0.), (0.4, y + 7.8, t, 0.), (0.7, y + 8.0, t, 0.), (0.05, y + 10.5, t, 0.)], 10, 0., 1);
    // gallery rail
    for k in 0..56 { let (a, b) = (k as f32 / 56.0 * TAU, (k + 1) as f32 / 56.0 * TAU); m.tube(&[(at(a, 7.7, y), 0.03), (at(a, 7.7, y + 1.05), 0.03)], 4, iron(), 0., 1); for yy in [0.12f32, 1.05] { m.tube(&[(at(a, 7.7, y + yy), 0.045), (at(b, 7.7, y + yy), 0.045)], 5, iron(), 0., 1); } if k % 2 == 0 { let c = at(a, 7.8, y); p.boxes.push(Bx::span([c[0] - 0.4, y - 0.5, c[2] - 0.4], [c[0] + 0.4, y + 1.05, c[2] + 0.4])); } }
    p.boxes.push(Bx::span([-5.6, y - 2.0, -5.6], [5.6, y + 0.01, 5.6]));
    for s in [-1.0f32, 1.0] { p.boxes.push(Bx::span([s * 5.6, y - 2.0, -5.4], [s * 7.6, y + 0.01, 5.4])); p.boxes.push(Bx::span([-5.4, y - 2.0, s * 5.6], [5.4, y + 0.01, s * 7.6])); }
    // boards over the floor, radial
    let mut g = Rng::new(3);
    for k in 0..40 { let (a, b) = (k as f32 / 40.0 * TAU, (k + 1) as f32 / 40.0 * TAU); m.with(PLANKS).quad(at(a, 7.9, y + 0.03), at(b, 7.9, y + 0.03), at(b, 1.2, y + 0.03), at(a, 1.2, y + 0.03), mul(hex(0x8a8a78), g.range(0.8, 1.15)), G0); }
    // workshop shelves along the landward side
    let c = hex(0x6e4a30);
    for k in 0..4 {
        let a = PI + (k as f32 - 1.5) * 0.42;
        let mut q = Mesh::default();
        q.with(PLANKS).cube([0., 0., 0.35], [2.05, 2.7, 0.05], mul(c, 0.7));
        for x in [-1.0f32, 1.0] { q.cube([x, 0., 0.1], [0.07, 2.7, 0.55], c); }
        q.cube([0., 0.82, -0.12], [2.05, 0.07, 0.95], mul(c, 1.2));
        for yy in [1.25f32, 1.68, 2.11, 2.62] { q.cube([0., yy, 0.12], [2.05, 0.05, 0.5], c); }
        q.mat = PLAIN;
        for j in 0..26 { let col = [hex(0x8a3a34), hex(0x2f5a6e), hex(0xb58a42), hex(0xd8c49a), hex(0x4f6a3c), hex(0x5a4a40)][g.u() as usize % 6]; let yy = [0.89f32, 1.30, 1.73, 2.16][j % 4]; q.cube([g.s() * 0.9, yy, 0.05 + 0.1 * g.f()], [g.range(0.05, 0.22), g.range(0.08, 0.32), 0.2], col); }
        for j in 0..3 { q.tube(&[([g.s() * 0.6, 0.92, -0.35 + 0.1 * j as f32], 0.03), ([g.s() * 0.6, 0.92, -0.25], 0.03)], 6, hex(0xe9dab2), 0., 1); }
        let o = at(a, 4.65, y + 0.03);
        m.add(&q, Xf::yaw(o, a, [1.; 3]));
        p.boxes.push(Bx::span([o[0] - 0.8, y, o[2] - 0.6], [o[0] + 0.8, y + 2.6, o[2] + 0.6]));
    }
    // desk with the great map leaning on its stand, chair
    let o = Xf::yaw(at(0.9, 2.7, y + 0.03), 0.9, [1.; 3]);
    let mut q = Mesh::default();
    q.with(PLANKS).cube([0., 0.74, 0.], [2.2, 0.08, 1.1], mul(c, 1.25));
    for x in [-0.95f32, 0.95] { for z in [-0.42f32, 0.42] { q.cube([x, 0., z], [0.1, 0.74, 0.1], c); } q.cube([x, 0.3, 0.], [0.08, 0.08, 0.9], c); }
    let tilt = Xf { x: [1., 0., 0.], y: [0., 0.62, -0.78], z: [0., 0.78, 0.62], o: [0., 0.84, -0.32] };
    let mut map = Mesh::default();
    map.with(PLANKS).cube([0., 0., 0.55], [1.7, 0.04, 1.25], hex(0x9a6e45));
    map.with(PLAIN).cube([0., 0.04, 0.55], [1.55, 0.012, 1.12], hex(0xe6cf92));
    for j in 0..11 { map.cube([-0.6 + 0.12 * j as f32, 0.052, 0.55 + 0.1 * (j as f32 * 1.7).sin()], [0.012, 0.004, 0.35 + 0.5 * ((j * 7 % 5) as f32 / 5.0)], hex(0x9a7a4a)); map.cube([0.2 * (j as f32 * 2.1).sin(), 0.052, 0.12 + 0.085 * j as f32], [0.5 + 0.7 * ((j * 3 % 4) as f32 / 4.0), 0.004, 0.012], hex(0xb0864a)); }
    q.add(&map, tilt);
    for (x, a) in [(-0.8f32, 0.2f32), (0.85, 0.9)] { q.with(PLAIN).tube(&[([x, 0.87, -0.3], 0.03), ([x + 0.25 * a.cos(), 0.87, -0.3 - 0.25 * a.sin()], 0.03)], 6, hex(0xe9dab2), 0., 1); }
    m.add(&q, o);
    crate_(m, &mut p.boxes, at(2.6, 3.4, y + 0.03), 0.6, 0.4);
    barrel(m, &mut p.boxes, at(3.95, 3.2, y + 0.03), 0.8);
    let d = o.o;
    p.boxes.push(Bx::span([d[0] - 0.8, y, d[2] - 0.8], [d[0] + 0.8, y + 0.85, d[2] + 0.8]));
    let mut q = Mesh::default();
    let k = hex(0x6a3f28);
    q.with(PLANKS).cube([0., 0.44, 0.], [0.5, 0.05, 0.48], k);
    for (x, z) in [(-0.2f32, 0.2f32), (0.2, 0.2), (-0.2, -0.2), (0.2, -0.2)] { q.cube([x, 0., z], [0.05, if z < 0.0 { 1.1 } else { 0.44 }, 0.05], k); }
    for yy in [0.65f32, 0.85, 1.02] { q.cube([0., yy, -0.2], [0.42, 0.08, 0.03], k); }
    m.add(&q, Xf::yaw(at(0.9, 1.5, y + 0.03), 0.9, [1.; 3]));
    // the light itself hangs under the dome
    m.with(PLAIN).tube(&[([0., y + 7.0, 0.], 0.03), ([0., y + 5.0, 0.], 0.03)], 4, iron(), 0., 1);
    let b = m.uv2.len();
    m.blob([0., y + 4.7, 0.], [0.42, 0.5, 0.42], 14, hex(0xffe0a0), 0., 1);
    for u in &mut m.uv2[b..] { u[0] = 2.4; }
    p
}
