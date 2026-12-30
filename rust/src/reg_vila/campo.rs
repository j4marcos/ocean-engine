//! The land round the village: hedges, dry walls and fences on the borders the ground already paints; stacks, orchard, mill.
use super::*;
use std::collections::HashMap;

/// Half width of the farmed country that gets borders, from the village.
const REACH: f32 = 1500.0;
const PIECE: f32 = 4.0;

fn warp(x: f32, z: f32) -> P2 {
    let (u, v) = ((x / 900.0).rem_euclid(1.0), (z / 900.0).rem_euclid(1.0));
    let r = (0.5 + 0.75 * fbm_tile(u * 5.0, v * 5.0, 6, 301, 5)).clamp(0.0, 1.0);
    let a = (0.5 + 0.8 * fbm_tile2(u * 3.0, v * 24.0, 4, 304)).clamp(0.0, 1.0);
    ((r - 0.5) * 110.0, (a - 0.5) * 110.0)
}
fn h1(x: f32, y: f32) -> f32 { let v = (x * 127.1 + y * 311.7).sin() * 43758.547; v - v.floor() }
fn seed(i: i32, j: i32) -> P2 { let (x, y) = (i as f32, j as f32); let v = (x * 269.5 + y * 183.3).sin() * 43758.547; (x + 0.15 + 0.7 * h1(x, y), y + 0.15 + 0.7 * (v - v.floor())) }
/// Which field a point lies in, and how far in it is (0 on the border). Mirrors `fields()` in common.gdshaderinc.
pub fn field(x: f32, z: f32) -> ((i32, i32), f32) {
    let w = warp(x, z);
    let q = ((x + w.0) / 120.0, (z + w.1) / 78.0);
    let (ci, cj) = (q.0.floor() as i32, q.1.floor() as i32);
    let (mut d1, mut d2, mut id) = (9.0f32, 9.0f32, (0, 0));
    for j in -1..=1 { for i in -1..=1 {
        let k = (ci + i, cj + j);
        let s = seed(k.0, k.1);
        let (a, b) = ((s.0 - q.0).abs(), (s.1 - q.1).abs());
        let d = a.max(b) * 0.6 + 0.4 * a.hypot(b);
        if d < d1 { d2 = d1; d1 = d; id = k; } else if d < d2 { d2 = d; }
    } }
    (id, d2 - d1)
}
/// The crop of a field as the ground paints it: 0..1, see the thresholds in `fields()`.
pub fn crop(id: (i32, i32)) -> f32 { h1(id.0 as f32 + 3.0, id.1 as f32 + 3.0) }

/// Borders of the fields as chains of points `PIECE` apart, with the pair of fields they part.
fn borders(open: &dyn Fn(f32, f32) -> bool) -> Vec<(u32, Vec<P2>)> {
    let step = 6.0f32;
    let n = (REACH * 2.0 / step) as i32;
    let at = |i: i32, j: i32| (VILLAGE.0 - REACH + i as f32 * step, VILLAGE.1 - REACH + j as f32 * step);
    let mut rows: Vec<Vec<Option<(i32, i32)>>> = vec![];
    for j in 0..=n { rows.push((0..=n).map(|i| { let p = at(i, j); open(p.0, p.1).then(|| field(p.0, p.1).0) }).collect()); }
    let mut pts: HashMap<[i32; 4], Vec<P2>> = HashMap::new();
    for j in 0..n { for i in 0..n { for (di, dj) in [(1, 0), (0, 1)] {
        let (Some(a), Some(b)) = (rows[j as usize][i as usize], rows[(j + dj) as usize][(i + di) as usize]) else { continue };
        if a == b { continue; }
        let (mut p, mut q) = (at(i, j), at(i + di, j + dj));
        for _ in 0..5 { let c = ((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5); if field(c.0, c.1).0 == a { p = c } else { q = c } }
        pts.entry(if a < b { [a.0, a.1, b.0, b.1] } else { [b.0, b.1, a.0, a.1] }).or_default().push(p);
    } } }
    let mut keys: Vec<_> = pts.keys().copied().collect();
    keys.sort();
    let mut out = vec![];
    for k in keys {
        let v = &pts[&k];
        if v.len() < 4 { continue; }
        // a border is nearly straight: order its points along the line joining the farthest two
        let far = |o: P2| v.iter().copied().max_by(|a, b| dist(o, a.0, a.1).total_cmp(&dist(o, b.0, b.1))).unwrap();
        let a = far(v[0]);
        let b = far(a);
        let l = dist(a, b.0, b.1);
        if l < 9.0 { continue; }
        let d = ((b.0 - a.0) / l, (b.1 - a.1) / l);
        let mut s: Vec<(f32, f32)> = v.iter().map(|p| ((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1, (p.1 - a.1) * d.0 - (p.0 - a.0) * d.1)).collect();
        s.sort_by(|p, q| p.0.total_cmp(&q.0));
        let m = (l / PIECE).round().max(2.0) as usize;
        let side = |t: f32| { let (mut w, mut o) = (0.0, 0.0); for q in &s { let g = (-((q.0 - t) / 4.5).powi(2)).exp(); w += g; o += g * q.1; } o / w.max(1e-6) };
        let line = (0..=m).map(|q| { let t = l * q as f32 / m as f32; let o = side(t); (a.0 + d.0 * t - d.1 * o, a.1 + d.1 * t + d.0 * o) }).collect();
        out.push((hash(k[0] * 71 + k[1], k[2] * 71 + k[3], 551), line));
    }
    out
}

/// Clipped but shaggy hedge, 4 m along X.
pub fn hedge(kind: u32, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let (nu, nv) = [(14, 9), (5, 5), (3, 4)][lod as usize];
    let g = hex(0x3f6129);
    let s = kind + 3;
    let f = |u: f32, v: f32| { let x = (u - 0.5) * 4.3; let a = v * PI; let bump = 1.0 + 0.30 * grad(x * 0.9 + 7.0, a * 1.3 + s as f32, s, 0) + 0.16 * grad(x * 2.7, a * 3.0, s + 1, 0); let e = |t: f32| t.signum() * t.abs().powf(0.75); { let t = 1.0 - 0.45 * (2.0 * u - 1.0).abs().powi(10); [x * 1.06, 1.30 * e(a.sin()).max(0.0) * bump * t - 0.15, 0.62 * e(a.cos()) * bump * t] } };
    m.mat = PLAIN;
    shell(&mut m, nu, nv, |u, v| { let y = (v * PI).sin(); mul(g, (0.34 + 0.46 * y) * (0.85 + 0.3 * hashf((u * 14.0) as i32, (v * 9.0) as i32, 552 + s))) }, f, [0., 0.4, 0.]);
    if lod < 2 { for k in 0..[62, 12][lod as usize] { let j = |q| hashf(k, q, 553 + s); let (u, v) = (0.03 + 0.94 * j(1), 0.10 + 0.80 * j(2)); let p = f(u, v); let d = norm([0.4 * (j(3) - 0.5), (v * PI).sin() + 0.2, (v * PI).cos()]); kit::tuft(&mut m, p, d, norm(add(d, [0., 0.4, 0.])), [0.62, 1.1][lod as usize] * (0.8 + 0.5 * j(4)), j(5) * TAU, mul(g, 0.75 + 0.75 * j(6) * (v * PI).sin()), SPRIG); } }
    m
}
/// Dry-stone wall, 4 m along X: leaning faces, through-stones, coping set on edge, one gap where stones fell.
pub fn drywall(kind: u32, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let s = mul(stone(), 0.96);
    let top = |x: f32| 0.84 + 0.07 * (x * 1.9 + kind as f32 * 2.0).sin() - if kind == 1 { 0.34 * (-(x - 0.6f32).powi(2) * 3.0).exp() } else { 0.0 };
    let n = [10usize, 4, 1][lod as usize];
    let inset = if lod == 0 { 0.07 } else { 0.0 };
    m.mat = if lod == 0 { PLAIN } else { STONES };
    for e in [1.0f32, -1.0] { let b = m.pos.len() as u32; for k in 0..=n { let x = (k as f32 / n as f32 - 0.5) * 4.04; for (y, z, c) in [(-0.5f32, 0.36f32, 0.62f32), (0.15, 0.32, 0.80), (top(x), 0.21, 1.0)] { m.v([x, y, e * (z - inset)], norm([0., 0.16, e]), [0.; 2], G0, mul(s, c * if lod == 0 { 0.34 } else { 0.95 })); } } for k in 0..n as u32 { for j in 0..2 { let i = b + k * 3 + j; face(&mut m, i, i + 1, i + 3); face(&mut m, i + 1, i + 4, i + 3); } } }
    if lod > 0 { m.mat = ROCK; let b = m.pos.len() as u32; for k in 0..=n { let x = (k as f32 / n as f32 - 0.5) * 4.04; let y = top(x) + 0.12; m.v([x, y - 0.06, 0.25], [0., 0.6, 0.8], [0.; 2], G0, s); m.v([x, y, 0.], UP, [0.; 2], G0, mul(s, 1.1)); m.v([x, y - 0.06, -0.25], [0., 0.6, -0.8], [0.; 2], G0, s); } for k in 0..n as u32 { for j in 0..2 { let i = b + k * 3 + j; face(&mut m, i, i + 1, i + 3); face(&mut m, i + 1, i + 4, i + 3); } } return m; }
    m.mat = ROCK;
    let mut x = -2.0;
    let mut k = 0;
    while x < 1.95 { let j = |q| hashf(k, q, 554 + kind); let w = 0.17 + 0.16 * j(1); let y = top(x + w * 0.5) - 0.05; if !(kind == 1 && (x - 0.6).abs() < 0.5) { kit::block(&mut m, Xf { x: norm([1., 0.25 * (j(2) - 0.5), 0.1 * (j(3) - 0.5)]), y: norm([-0.25 * (j(2) - 0.5), 1., 0.]), z: [0., 0., 1.], o: [x + w * 0.5, y, 0.02 * (j(4) - 0.5)] }, [w - 0.01, 0.20 + 0.10 * j(5), 0.46], 0.05, 0.03, mul(s, 0.82 + 0.36 * j(6)), 1, k as u32); } x += w; k += 1; }
    // courses of field stone, no two alike, thinner towards the top
    let mut y = -0.12;
    for r in 0..5 {
        let h = 0.235 - 0.018 * r as f32;
        let mut x = -2.02 + 0.13 * (r % 2) as f32;
        let mut k = r * 40;
        while x < 1.98 { let j = |q| hashf(k, q, 556 + kind); let w = 0.20 + 0.30 * j(1); let c = x + w * 0.5; if y + h * 0.6 < top(c) { kit::block(&mut m, Xf::yaw([c, y + 0.02 * (j(2) - 0.5), 0.03 * (j(3) - 0.5)], 0.10 * (j(4) - 0.5), [1.; 3]), [w - 0.015, h * (0.88 + 0.16 * j(5)), 0.66 - 0.05 * r as f32 + 0.05 * j(6)], 0.045, 0.028, mul(s, (0.70 + 0.44 * j(7)) * (0.84 + 0.05 * r as f32)), 1, k as u32); } x += w; k += 1; }
        y += h;
    }
    if kind == 1 { for k in 0..5 { let j = |q| hashf(k, q, 558); kit::block(&mut m, Xf::yaw([0.2 + 1.0 * j(1), -0.06, 0.55 + 0.35 * j(2)], j(3) * 3.0, [1.; 3]), [0.24 + 0.14 * j(4), 0.17, 0.22], 0.05, 0.03, mul(s, 0.8 + 0.3 * j(5)), 1, k as u32); } }
    m
}
/// Riven oak posts and two rails, silvered, 4 m along X.
pub fn fence(kind: u32, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let c = hex(0x7d7062);
    if lod == 2 { for y in [0.42f32, 0.88] { m.with(PLANKS).cube([0., y - 0.05, 0.], [4.0, 0.11, 0.06], c); } return m; }
    let l = [0u8, 1][lod as usize];
    for k in 0..2 { let j = |q| hashf(k, q, 560 + kind); let x = -1.98 + 2.0 * k as f32; let t = 0.08 * (j(1) - 0.5); kit::post(&mut m, [x, -0.4, 0.], [x + t, 1.10 + 0.08 * j(2), 0.05 * (j(3) - 0.5)], 0.13, 0.11, mul(c, 0.78 + 0.25 * j(4)), l, 30 + k as u32); }
    for k in 0..4 { let j = |q| hashf(k, q, 562 + kind); let (i, r) = ((k % 2) as f32, k / 2); let y = [0.44f32, 0.88][r as usize]; let (x0, x1) = (-2.08 + 2.0 * i, 0.08 + 2.0 * i); if kind == 1 && k == 3 { kit::post(&mut m, [x0, y, 0.05], [x1 - 0.1, 0.06, 0.24], 0.055, 0.12, mul(c, 0.95), l, 40); continue; } kit::post(&mut m, [x0, y + 0.05 * (j(1) - 0.5), 0.035], [x1, y + 0.05 * (j(2) - 0.5), 0.035], 0.055, 0.12, mul(c, 0.88 + 0.30 * j(3)), l, 40 + k as u32); }
    if lod == 0 { for k in 0..5 { let j = |q| hashf(k, q, 564 + kind); let d = norm([j(3) - 0.5, 1.4, j(4) - 0.5]); kit::tuft(&mut m, [-1.98 + 2.0 * (k % 2) as f32 + 0.25 * (j(1) - 0.5), 0.14, 0.2 * (j(2) - 0.5)], norm([j(5) - 0.5, 0.2, 0.6]), d, 0.42, 0.0, hex(0x7f8a3a), BLADE); } }
    m
}
/// Haystack thatched round a pole, one side cut into.
pub fn stack(lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let st = hex(0x9c8448);
    let (nu, nv) = [(26, 15), (10, 7), (6, 4)][lod as usize];
    let f = |u: f32, v: f32| { let a = u * TAU; let prof = if v < 0.35 { mix(1.45, 1.85, v / 0.35) } else { 1.85 * (1.0 - ((v - 0.35) / 0.65).powf(1.45)).max(0.0) + 0.09 }; let lump = 1.0 + 0.16 * grad(a.cos() * 1.6 + 5.0, a.sin() * 1.6 + v * 2.4, 9, 0) + 0.018 * (a * 17.0 + v * 9.0).sin(); let bite = 0.16 * smooth(0.55, 0.92, (a - 0.8).cos()) * (1.0 - smooth(0.30, 0.42, v)); [a.cos() * prof * lump * (1.0 - bite), v * 3.5, a.sin() * prof * lump * (1.0 - bite)] };
    m.mat = STRAW;
    kit::sheet(&mut m, nu, nv, |u, v| { let e = 0.015; let p = f(u, v); let mut n = norm(cross(sub(f(u, (v + e).min(1.0)), f(u, (v - e).max(0.0))), sub(f(u + e, v), f(u - e, v)))); if dot(n, [p[0], 0.3, p[2]]) < 0.0 { n = mul(n, -1.0); } Vert { p, n, uv: [u * 5.0, -v * 1.6], c: mul(st, 0.58 + 0.50 * v + 0.10 * hashf((u * 26.0) as i32, (v * 15.0) as i32, 566)) } });
    for k in 0..[46, 8, 0][lod as usize] { let j = |q| hashf(k, q, 567); let (u, v) = (j(1), 0.02 + 0.9 * j(2)); let p = f(u, v); let d = norm([p[0], 0.4 - 1.4 * (1.0 - v) * 0.4, p[2]]); wisp(&mut m, sub(p, mul(d, 0.08)), d, 0.34 + 0.25 * j(3), mul(st, 0.55 + 0.45 * j(4)), k as u32); }
    if lod < 2 { kit::limb(&mut m, &[([0., 3.2, 0.], 0.05), ([0.05, 4.25, 0.02], 0.035)], 5, wood(), 0.1, BEAM, 1.0, 1); }
    m
}
/// Tower mill: battered stone, boarded cap; its axle points to +Z at MILL_AXLE. The sails are apart, they turn.
pub const MILL_AXLE: V3 = [0., 10.1, 3.05];
pub fn mill(lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let seg = [24usize, 12, 8][lod as usize];
    let s = stone();
    m.with(RUBBLE).lathe(&[(3.95, -3.0, mul(s, 0.7), 0.), (3.75, 0.3, mul(s, 0.84), 0.), (3.45, 2.6, s, 0.)], seg, 0., 1);
    m.with(PLASTER).lathe(&[(3.47, 2.6, mul(kit::plaster(), 0.86), 0.), (3.05, 6.0, kit::plaster(), 0.), (2.72, 8.7, mul(kit::plaster(), 0.95), 0.), (2.70, 9.0, mul(kit::plaster(), 0.7), 0.)], seg, 0., 1);
    if lod < 2 { for (k, (a, y)) in [(0.5f32, 2.7f32), (2.2, 4.2), (3.9, 3.0), (5.2, 5.4)].into_iter().enumerate() { let r = 3.44 - (y - 2.6) * 0.118; let n = [a.sin(), 0., a.cos()]; kit::bare(&mut m, add(mul(n, r + 0.02), [0., y, 0.]), cross(UP, n), 1.1, 0.9, lod, k as u32); } }
    // cap: a small boat-shaped roof of tiles turned to the wind
    m.with(BEAM).lathe(&[(2.72, 8.95, timber(), 0.), (3.02, 9.0, timber(), 0.), (3.02, 9.25, mul(timber(), 1.1), 0.), (2.6, 9.3, timber(), 0.)], seg, 0., 1);
    let c = kit::clay();
    let nv = [8usize, 4, 2][lod as usize];
    m.mat = CLAY;
    kit::sheet(&mut m, seg, nv, |u, v| { let a = u * TAU; let r = 3.30 * (1.0 - v).powf(0.86) + 0.05 + 0.22 * (1.0 - v).powi(6); Vert { p: [a.cos() * r, 9.12 + 3.9 * v, -a.sin() * r], n: norm([a.cos(), 0.72, -a.sin()]), uv: [u * 13.0, -v * 3.1], c: mul(c, 0.72 + 0.30 * v + 0.12 * hashf((u * 24.0) as i32 % 24, (v * 8.0) as i32, 577)) } });
    kit::finial(&mut m, [0., 12.9, 0.], 1.1);
    let mut r = Roof::new(0.95, 1.1, 9.95, 1.0, CLAY, mul(c, 0.92));
    (r.sag, r.kick, r.oz, r.ov) = (0.0, 0.2, 0.22, 0.16);
    let mut q = Mesh::default();
    r.build(&mut q, lod.max(1), 6);
    q.mat = PLANKS;
    kit::gable(&mut q, 1.05, 9.93, 10.93, |y| r.half(y, 1.05), mul(wood(), 1.1), lod);
    q.cube([0., 9.2, 0.], [1.8, 0.8, 2.1], mul(wood(), 1.05));
    m.add(&q, Xf::at([0., 0., 1.85]));
    kit::limb(&mut m, &[([0., 10.15, 1.5], 0.20), ([0., 10.1, 3.35], 0.17)], [9, 5, 4][lod as usize], timber(), 0., BEAM, 1.0, 1);
    kit::doorway(&mut m, [0.0, 0.0, 3.80], 1.2, 2.2, 0.35, true, lod, 9);
    m.mat = PLANKS;
    m.cube([0., 0., 3.50], [1.5, 2.25, 0.62], mul(wood(), 0.8));
    for (a, y) in [(0.0f32, 5.1f32), (1.9, 3.6), (4.3, 3.6), (3.1, 6.2)] { let r = 3.36 - (y - 2.6) * 0.118; let n = [a.sin(), 0., a.cos()]; kit::window(&mut m, add(mul(n, r + 0.05), [0., y, 0.]), [a.cos(), 0., -a.sin()], 0.7, 0.95, 0., false, lod, 12); }
    if lod < 2 {
        // tail pole to turn the cap, steps, a millstone against the wall
        for e in [-1.0f32, 1.0] { kit::post(&mut m, [e * 1.5, 9.4, -2.6], [e * 0.15, 1.2, -6.4], 0.13, 0.13, timber(), lod, 14); }
        kit::post(&mut m, [0., 9.6, -2.7], [0., 0.7, -6.8], 0.18, 0.18, timber(), lod, 15);
        m.mat = ROCK; kit::block(&mut m, Xf::at([0., -0.6, 4.2]), [1.9, 0.75, 1.0], 0.06, 0.03, s, lod, 16);
        let mut w = Mesh::default(); w.with(ROCK).lathe(&[(0.12, 0.0, mul(s, 0.6), 0.), (0.12, 0.17, mul(s, 0.6), 0.), (0.60, 0.17, s, 0.), (0.62, 0.12, s, 0.), (0.62, 0.0, mul(s, 0.8), 0.)], [18, 9][lod as usize], 0., 1); m.add(&w, Xf { x: [0.8, 0., -0.6], y: norm([0.56, 0.28, 0.76]), z: norm([-0.2, 0.95, -0.2]), o: [2.35, 0.55, 2.95] });
        kit::creeper(&mut m, &[[-3.0, 0., 2.0], [-2.9, 2.2, 1.9], [-2.6, 4.4, 1.9]], norm([-0.83, 0., 0.55]), 0.9, [44, 11][lod as usize], 18);
    }
    m
}
/// Four sails round the origin in the XY plane: tapered stocks, lattice, cloth reefed unevenly.
pub fn sails() -> Mesh {
    let mut m = Mesh::default();
    let c = hex(0x6b5a48);
    for k in 0..4 {
        let mut q = Mesh::default();
        kit::post(&mut q, [0., -0.3, 0.], [0., 7.2, 0.], 0.20, 0.18, c, 1, 3);
        for x in [0.42f32, 0.88, 1.34] { kit::post(&mut q, [x, 1.35, -0.12 * x], [x, 7.05, -0.03 * x], 0.05, 0.05, mul(c, 1.15), 1, 5); }
        for j in 0..12 { let y = 1.35 + 5.7 * j as f32 / 11.0; let tw = mix(0.32, 0.06, j as f32 / 11.0); kit::post(&mut q, [-0.12, y, 0.02], [1.40, y, -tw * 1.2], 0.05, 0.04, c, 1, 6); }
        let (y0, y1) = ([1.5f32, 2.6, 1.5, 1.9][k], 6.9);
        q.mat = CLOTH;
        for o in [1.0f32, -1.0] { kit::skin(&mut q, 4, 6, |u, v| [u, v * 3.0], [0., 0., o], |u, v| mul(hex(0xc9b999), 0.86 + 0.12 * (v * 19.0 + u * 5.0).sin()), |u, v| { let y = mix(y0, y1, v); let tw = mix(0.32, 0.06, (y - 1.35) / 5.7); [mix(0.10, 1.32, u), y, 0.05 - tw * 1.2 * u + 0.09 * (u * PI).sin() * (v * PI).sin()] }); }
        let a = k as f32 * PI * 0.5;
        m.add(&q, Xf { x: [a.cos(), -a.sin(), 0.], y: [a.sin(), a.cos(), 0.], z: [0., 0., 1.], o: [0., 0., 0.02 * (k % 2) as f32] });
    }
    m.blob([0., 0., 0.12], [0.26, 0.26, 0.16], 8, iron(), 0., 1);
    m
}

/// Everything above, set out over the land.
pub fn lay(w: &World, l: &mut Layout) {
    let church = (w.net.church.0[0], w.net.church.0[2]);
    let mill_at = mill_site(w);
    let near_house = |x: f32, z: f32, g: f32| w.plots.iter().any(|p| (p.p[0] - x).abs() < 16.0 && (p.p[2] - z).abs() < 16.0 && crate::town::covers(p, x, z, g));
    let farmed = |x: f32, z: f32| w.splat_at(x, z)[1] > 0.34;
    let clear = |x: f32, z: f32, g: f32| w.net.edge(x, z) > g && river_dist(x, z) > 26.0 && w.height(x, z) > 3.0 && dist(VILLAGE, x, z) > 236.0 && dist(church, x, z) > 27.0 && dist(mill_at, x, z) > 10.0;
    let mut sets: [Vec<Xf>; 6] = Default::default();
    for (id, line) in borders(&farmed) {
        let n = line.len() - 1;
        // hedge 45 %, wall 30 %, fence 15 %, the rest an open balk
        let v = id % 100;
        let kind = if v < 45 { 0 } else if v < 75 { 2 } else if v < 90 { 4 } else { continue };
        let gate = 1 + (id / 100) as usize % n.max(2);
        for k in 0..n {
            let (a, b) = (line[k], line[k + 1]);
            let c = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
            if k == gate || !clear(a.0, a.1, 1.6) || !clear(b.0, b.1, 1.6) || !farmed(c.0, c.1) || near_house(c.0, c.1, 3.5) || w.slope(c.0, c.1) > 0.7 { continue; }
            let (ya, yb) = (w.height(a.0, a.1), w.height(b.0, b.1));
            let q = hash(id as i32, k as i32, 570);
            let (dx, dy, dz) = ((b.0 - a.0) / PIECE, (yb - ya) / PIECE, (b.1 - a.1) / PIECE);
            let ln = dx.hypot(dz).max(1e-3);
            let f = if q & 4 > 0 { -1.0 } else { 1.0 };
            sets[kind + (q % 5 == 0) as usize].push(Xf { x: [dx * f, dy * f, dz * f], y: [0., 0.92 + 0.16 * (q >> 8 & 255) as f32 / 255.0, 0.], z: [-dz / ln * f, 0., dx / ln * f], o: [c.0, (ya + yb) * 0.5 - 0.02, c.1] });
        }
    }
    let solid = |h: f32, d: f32| vec![Bx::span([-2.0, -1.0, -d], [2.0, h, d])];
    for (k, at) in sets.into_iter().enumerate() {
        let v = (k % 2) as u32;
        let (name, mk, bx): (&'static str, fn(u32, u8) -> Mesh, _) = match k / 2 { 0 => ("sebes", hedge, solid(1.2, 0.5)), 1 => ("muros", drywall, solid(0.95, 0.3)), _ => ("cercas", fence, solid(1.05, 0.12)) };
        l.sets.push(Set { name, lod: vec![(mk(v, 0), 26.0), (mk(v, 1), 110.0), (mk(v, 2), [620.0, 480.0, 260.0][k / 2])], at, boxes: bx, chunk: 180.0, shadow: k < 4, tune: if k / 2 == 1 { vec![("moss", 0.22)] } else { vec![] } });
    }
    // stacks in the stubble, orchards near the village
    let mut stacks = vec![];
    let span = 14;
    let (ci, cj) = ((VILLAGE.0 / 120.0) as i32, (VILLAGE.1 / 78.0) as i32);
    for j in cj - span..=cj + span { for i in ci - span..=ci + span {
        let s = seed(i, j);
        let (tx, tz) = (s.0 * 120.0, s.1 * 78.0);
        let (mut x, mut z) = (tx, tz);
        for _ in 0..4 { let q = warp(x, z); (x, z) = (tx - q.0, tz - q.1); }
        let (c, r) = (crop((i, j)), dist(VILLAGE, x, z));
        let q = hashf(i, j, 571);
        let ok = |x: f32, z: f32, g: f32| farmed(x, z) && clear(x, z, g) && !near_house(x, z, g) && w.slope(x, z) < 0.45 && field(x, z) == ((i, j), field(x, z).1) && field(x, z).1 > 0.09;
        if c > 0.62 && c <= 0.82 && q < 0.6 && r < 1400.0 {
            for k in 0..3 + (q * 7.0) as i32 { let (a, b) = (x + (hashf(i * 31 + k, j, 572) - 0.5) * 80.0, z + (hashf(i * 31 + k, j, 573) - 0.5) * 50.0); if ok(a, b, 4.0) && stacks.iter().all(|t: &Xf| dist((t.o[0], t.o[2]), a, b) > 7.0) { let e = 0.75 + 0.4 * hashf(k, i + j * 9, 574); stacks.push(Xf::yaw([a, w.height(a, b) - 0.08, b], q * 40.0 + k as f32, [e; 3])); } }
        } else if q > 0.72 && r < 620.0 {
            let turn = q * 9.0;
            for a in -6..=6 { for b in -5..=5 { let (u, v) = (a as f32 * 6.6, b as f32 * 6.6); let (px, pz) = (x + u * turn.cos() - v * turn.sin(), z + u * turn.sin() + v * turn.cos()); let e = hashf(a + i * 40, b + j * 40, 575); if e > 0.10 && ok(px, pz, 3.0) { l.trees.push(TreeAt { p: [px, w.height(px, pz) - 0.15, pz], s: 0.36 + 0.10 * e, yaw: e * 40.0, kind: 0 }); } } }
        }
    } }
    // trees do not stand in walls or stacks
    l.trees.retain(|t| dist(mill_at, t.p[0], t.p[2]) > 13.0 && !stacks.iter().any(|s| (s.o[0] - t.p[0]).abs() < 3.5 && (s.o[2] - t.p[2]).abs() < 3.5));
    l.sets.push(Set { name: "medas", lod: vec![(stack(0), 34.0), (stack(1), 130.0), (stack(2), 900.0)], at: stacks, boxes: vec![Bx::span([-1.4, -0.5, -1.4], [1.4, 2.0, 1.4])], chunk: 300.0, shadow: true, ..Default::default() });
    let yaw = (1700.0 - mill_at.0).atan2(1020.0 - mill_at.1);
    let o = [mill_at.0, w.height(mill_at.0, mill_at.1) - 0.15, mill_at.1];
    let x = Xf::yaw(o, yaw, [1.; 3]);
    l.sets.push(Set { name: "moinho", lod: vec![(mill(0), 46.0), (mill(1), 190.0), (mill(2), 1e6)], at: vec![x], boxes: vec![Bx::span([-2.6, -3., -2.6], [2.6, 10.5, 2.6]), Bx::span([-3.4, -3., -1.6], [3.4, 5., 1.6]), Bx::span([-1.6, -3., -3.4], [1.6, 5., 3.7])], chunk: 512.0, shadow: true, tune: vec![("moss", 0.12)] });
    l.sails.push((x.p(MILL_AXLE), yaw));
}
/// An airy spot on the side the valley is seen from.
fn mill_site(w: &World) -> P2 {
    let church = w.net.church.0;
    let mut best = (-1e9, (VILLAGE.0 + 330.0, VILLAGE.1));
    for k in 0..700 {
        let (a, r) = (k as f32 * 2.4, 262.0 + 0.36 * k as f32);
        let (x, z) = (VILLAGE.0 + a.cos() * r, VILLAGE.1 + a.sin() * r);
        let y = w.height(x, z);
        if a.cos() < 0.1 || river_dist(x, z) < 50.0 || y < 5.0 || w.slope(x, z) > 0.30 || w.net.edge(x, z) < 12.0 || dist((church[0], church[2]), x, z) < 160.0 || w.plots.iter().any(|p| dist((p.p[0], p.p[2]), x, z) < 24.0) { continue; }
        let s = y - 0.02 * r;
        if s > best.0 { best = (s, (x, z)); }
    }
    best.1
}
