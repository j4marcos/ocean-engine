//! Village of the valley, church, fields.
//! Shared parts come from kit.rs. New models of this region live here.
use crate::kit::{self, face, iron, stone, timber, wood, Roof, Vert, G0};
use crate::scatter::{Batch, Layout, Set, TreeAt};
use crate::walk::Bx;
use crate::{mesh::*, noise::*, world::*};
use std::f32::consts::{PI, TAU};

pub mod campo;
pub mod casas;
pub mod igreja;
mod interior;
pub mod lugar;
pub mod piquenique;

/// Models shown by the studio under the name `vila/NAME:LOD`. Second mesh: foliage for the leaf shader, may be empty.
pub fn model(name: &str, lod: u8) -> Option<(Mesh, Mesh)> {
    let m = match name {
        "poco" => well(lod),
        "fonte" => fountain(lod),
        "carroca" => cart(0, lod),
        "carroca1" => cart(1, lod),
        "barraca0" => stall(0, lod),
        "barraca1" => stall(1, lod),
        "barraca2" => stall(2, lod),
        "igreja" => igreja::church(lod),
        "sebe" => campo::hedge(0, lod),
        "muro0" => campo::drywall(0, lod),
        "muro1" => campo::drywall(1, lod),
        "cerca0" => campo::fence(0, lod),
        "cerca1" => campo::fence(1, lod),
        "meda" => campo::stack(lod),
        "moinho" => campo::mill(lod),
        "velas" => campo::sails(),
        "piquenique" => piquenique::spread(lod),
        "fogueira" => piquenique::fire(lod),
        _ => return None,
    };
    Some((m, Mesh::default()))
}

/// Everything of this region that stands about in numbers. Called once the towns are laid out.
pub fn sets(w: &World, l: &mut Layout) {
    let at = |b: &Batch| b.at.iter().map(|q| q.0).collect::<Vec<_>>();
    let three = |f: &dyn Fn(u8) -> Mesh, a: f32, b: f32, c: f32| vec![(f(0), a), (f(1), b), (f(2), c)];
    let (home, town): (Vec<Xf>, Vec<Xf>) = at(&l.wells).into_iter().partition(|x| dist(VILLAGE, x.o[0], x.o[2]) < 300.0);
    l.wells.at.retain(|q| dist(VILLAGE, q.0.o[0], q.0.o[2]) >= 300.0);
    l.sets.push(Set { name: "fontes", lod: three(&fountain, 34.0, 110.0, 520.0), at: town, chunk: 512.0, shadow: true, ..Default::default() });
    l.sets.push(Set { name: "pocos", lod: three(&well, 30.0, 90.0, 320.0), at: home, chunk: 512.0, shadow: true, boxes: vec![Bx::span([-1.05, -0.5, -1.05], [1.05, 0.98, 1.05])], ..Default::default() });
    for k in 0..3 { l.sets.push(Set { name: "barracas", lod: three(&|q| stall(k, q), 22.0, 70.0, 260.0), at: at(&l.stalls[k as usize]), chunk: 160.0, shadow: true, ..Default::default() }); }
    let carts = at(&l.carts);
    for k in 0..2 { l.sets.push(Set { name: "carrocas", lod: three(&|q| cart(k, q), 24.0, 80.0, 240.0), at: carts.iter().skip(k as usize).step_by(2).copied().collect(), chunk: 160.0, shadow: true, ..Default::default() }); }
    let c = w.net.church;
    l.sets.push(Set { name: "igreja", lod: three(&igreja::church, 60.0, 260.0, 1e6), at: vec![Xf::yaw(c.0, c.1, [1.; 3])], chunk: 512.0, shadow: true, tune: vec![("moss", 0.12)], ..Default::default() });
    campo::lay(w, l);
    piquenique::lay(w, l);
}

// ------------------------------------------------------------------ small parts, open to every region

const UP: V3 = [0., 1., 0.];
fn frame(o: V3, yaw: f32) -> Xf { Xf::yaw(o, yaw, [1.; 3]) }
/// Ring of dressed stones: outer radius r, `deep` towards the middle.
pub fn stone_ring(m: &mut Mesh, c: V3, r: f32, deep: f32, h: f32, n: usize, turn: f32, col: C3, lod: u8, seed: u32) {
    let was = m.mat;
    m.mat = ROCK;
    for k in 0..n {
        let a = (k as f32 + turn) / n as f32 * TAU;
        let j = hashf(k as i32, seed as i32, 501);
        let w = TAU * (r - deep * 0.35) / n as f32;
        let hh = h * (0.95 + 0.08 * j);
        kit::block(m, frame(add(c, [a.sin() * (r - deep * 0.5), 0., a.cos() * (r - deep * 0.5)]), a), [w - 0.012, hh, deep * (0.96 + 0.08 * j)], 0.045, 0.010, mul(col, 0.86 + 0.24 * j), lod, seed * 60 + k as u32);
    }
    m.mat = was;
}
/// Round lumps lying in a mound: fruit, roots, loaves. `r` half size of the mound, `s` size of one.
pub fn heap(m: &mut Mesh, c: V3, r: [f32; 2], s: V3, n: usize, col: C3, seed: u32) {
    let mut g = Rng::new(seed * 19 + 3);
    let was = m.mat;
    m.mat = PLAIN;
    for k in 0..n {
        let (a, q) = (k as f32 * 2.4, ((k as f32 + 0.5) / n as f32).sqrt());
        let p = [a.cos() * q * r[0] * 0.86, (1.0 - q * q) * s[1] * 1.7 + s[1] * 0.6, a.sin() * q * r[1] * 0.86];
        let j = g.range(0.86, 1.12);
        m.blob(add(c, p), [s[0] * j, s[1] * j, s[2] * j], 5, mul(col, g.range(0.72, 1.12)), 0.14, seed + k as u32);
    }
    m.mat = was;
}
/// Wicker basket. Rows of withies wind round upright stakes; `rows` 0 gives the plain far version.
pub fn basket(m: &mut Mesh, x: Xf, r: f32, h: f32, rows: usize, col: C3) {
    let mut q = Mesh::default();
    q.mat = PLAIN;
    let shape = |t: f32| r * (0.74 + 0.30 * (t * 1.35).sin());
    if rows == 0 {
        q.lathe(&[(shape(0.0), 0., mul(col, 0.6), 0.), (shape(0.5), h * 0.5, col, 0.), (shape(1.0), h, mul(col, 1.1), 0.), (shape(1.0) * 0.9, h * 0.96, mul(col, 0.5), 0.), (0., h * 0.7, mul(col, 0.35), 0.)], 10, 0., 1);
        m.add(&q, x);
        return;
    }
    let stakes = (r * 44.0).clamp(8.0, 24.0) as usize;
    let seg = stakes * 2;
    // each withy passes in front of one stake and behind the next, the row above the other way round
    for k in 0..rows {
        let b = q.pos.len() as u32;
        let (t0, t1) = (k as f32 / rows as f32, (k + 1) as f32 / rows as f32);
        for (t, out, sh) in [(t0, 0.0f32, 0.52f32), ((t0 + t1) * 0.5, 1.0, 1.06), (t1, 0.0, 0.70)] {
            for s in 0..=seg {
                let a = s as f32 / seg as f32 * TAU;
                let wv = if (s + k) % 2 == 0 { 1.0 } else { -0.2 };
                let rr = shape(t) + out * 0.016 * wv + 0.004;
                let c = mul(col, sh * (0.86 + 0.16 * wv) * (0.88 + 0.24 * hashf(s as i32 / 5, k as i32, 502)));
                q.v([a.sin() * rr, h * t, a.cos() * rr], norm([a.sin(), (0.5 - (t - t0) / (t1 - t0)) * -1.1, a.cos()]), [0.; 2], G0, c);
            }
        }
        let w = seg as u32 + 1;
        for j in 0..2 { for s in 0..seg as u32 { let a = b + j * w + s; face(&mut q, a, a + 1, a + w); face(&mut q, a + 1, a + w + 1, a + w); } }
    }
    // plaited rim, dark inside
    let top = shape(1.0);
    for e in 0..if rows > 6 { 2 } else { 1 } {
        let p: Vec<(V3, f32)> = (0..=seg).map(|s| { let a = s as f32 / seg as f32 * TAU; let v = (a * stakes as f32 * 0.5 + e as f32 * PI).sin(); ([a.sin() * (top + 0.012 * v), h + 0.012 + 0.014 * (a * stakes as f32 * 0.5 + e as f32 * PI).cos(), a.cos() * (top + 0.012 * v)], 0.019) }).collect();
        q.tube(&p, 4, mul(col, 1.0 + 0.12 * e as f32), 0., 1);
    }
    q.lathe(&[(top * 0.97, h, mul(col, 0.45), 0.), (shape(0.4) * 0.95, h * 0.45, mul(col, 0.30), 0.), (0., h * 0.4, mul(col, 0.22), 0.)], seg / 2, 0., 1);
    m.add(&q, x);
}
/// Spoked wheel standing in the YZ plane, hub at `c`, iron tyre.
pub fn wheel(m: &mut Mesh, c: V3, r: f32, spokes: usize, lod: u8, seed: u32) {
    let w = mul(wood(), 0.95);
    let seg = [spokes * 3, 14, 9][lod as usize];
    let side = [6, 4, 3][lod as usize];
    let ring = |r: f32, t: f32| -> Vec<(V3, f32)> { (0..=seg).map(|k| { let a = k as f32 / seg as f32 * TAU; (add(c, [0., a.sin() * r, a.cos() * r]), t) }).collect() };
    // felloes: a square rim whose joints show as darker ticks
    let was = m.mat;
    m.mat = BEAM;
    let b = m.pos.len() as u32;
    let prof = [(-0.04f32, r - 0.10), (-0.04, r - 0.012), (0.04, r - 0.012), (0.04, r - 0.10), (-0.04, r - 0.10)];
    for k in 0..=seg {
        let a = k as f32 / seg as f32 * TAU;
        for (j, (x, q)) in prof.iter().enumerate() {
            let n = match j { 0 | 3 | 4 => [x.signum() * 0.8, -a.sin() * 0.6, -a.cos() * 0.6], _ => [x.signum() * 0.7, a.sin() * 0.7, a.cos() * 0.7] };
            m.v(add(c, [*x, a.sin() * q, a.cos() * q]), norm(n), [j as f32 * 0.25, a * r / kit::BEAM_M], G0, mul(w, if k % 6 == 0 { 0.72 } else { 1.0 }));
        }
    }
    for k in 0..seg as u32 { for j in 0..4 { let i = b + k * 5 + j; face(m, i, i + 1, i + 5); face(m, i + 1, i + 6, i + 5); } }
    m.mat = PLAIN;
    if lod < 2 { let i = iron(); let b = m.pos.len() as u32; for k in 0..=seg { let a = k as f32 / seg as f32 * TAU; for x in [-0.034f32, 0.034] { m.v(add(c, [x, a.sin() * (r + 0.004), a.cos() * (r + 0.004)]), [0., a.sin(), a.cos()], [0.; 2], G0, mul(i, 1.0 + 0.5 * hashf(k as i32, 3, seed))); } } for k in 0..seg as u32 { let i = b + k * 2; face(m, i, i + 1, i + 2); face(m, i + 1, i + 3, i + 2); } } else { m.tube(&ring(r - 0.03, 0.045), 3, w, 0., 1); }
    m.mat = BEAM;
    for k in 0..spokes {
        let a = (k as f32 + 0.5) / spokes as f32 * TAU;
        let d = [0., a.sin(), a.cos()];
        kit::limb(m, &[(add(c, mul(d, 0.10)), 0.034), (add(c, mul(d, r * 0.55)), 0.024), (add(c, mul(d, r - 0.09)), 0.028)], side.min(5), mul(w, 0.9 + 0.2 * hashf(k as i32, 1, seed)), 0., BEAM, 1.2, seed);
    }
    let hub = |x: f32, q: f32| (add(c, [x, 0., 0.]), q);
    kit::limb(m, &[hub(-0.17, 0.02), hub(-0.165, 0.075), hub(-0.06, 0.115), hub(0.06, 0.115), hub(0.165, 0.075), hub(0.17, 0.02)], [12, 7, 5][lod as usize], mul(w, 0.85), 0., BEAM, 1.2, seed);
    if lod == 0 { for x in [-0.10f32, 0.10] { m.with(PLAIN).tube(&[hub(x - 0.018, 0.112), hub(x + 0.018, 0.112)], 12, mul(iron(), 1.1), 0., 1); } }
    m.mat = was;
}
/// Closed curved body: normals taken from the surface, pointing away from `mid`.
pub fn shell(m: &mut Mesh, nu: usize, nv: usize, col: impl Fn(f32, f32) -> C3, f: impl Fn(f32, f32) -> V3, mid: V3) {
    let e = 0.01;
    kit::sheet(m, nu, nv, |u, v| {
        let p = f(u, v);
        let mut n = cross(sub(f((u + e).min(1.0), v), f((u - e).max(0.0), v)), sub(f(u, v + e), f(u, v - e)));
        let o = sub(p, mid);
        if dot(n, n) < 1e-12 { n = o; }
        n = norm(n);
        if dot(n, o) < 0.0 { n = mul(n, -1.0); }
        Vert { p, n, uv: [u, v], c: col(u, v) }
    });
}
/// Bristling tuft of straw or grass, `s` metres tall.
fn wisp(m: &mut Mesh, c: V3, d: V3, s: f32, col: C3, seed: u32) { for k in 0..2 { kit::tuft(m, add(c, mul(d, s * 0.35)), norm(cross(d, [k as f32 - 0.5, 0.2, 0.5 - k as f32 * 0.6])), norm(add(d, [0., 0.6, 0.])), s, hashf(seed as i32, k, 503) * 0.6 - 0.3, col, BLADE); } }

// ------------------------------------------------------------------ street furniture

/// Draw-well of field stone: worn kerb, windlass under a small tiled roof.
pub fn well(lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let s = stone();
    let t = timber();
    if lod < 2 {
        let n = [13, 9][lod as usize];
        for c in 0..3 { stone_ring(&mut m, [0., -0.12 + 0.32 * c as f32, 0.], 1.02, 0.34, 0.31, n, 0.5 * c as f32, mul(s, 0.84 + 0.07 * c as f32), lod, 11 + c); }
        stone_ring(&mut m, [0., 0.83, 0.], 1.10, 0.46, 0.15, n - 2, 0.2, mul(s, 1.05), lod, 15);
    } else { m.with(RUBBLE).lathe(&[(1.02, -0.1, mul(s, 0.8), 0.), (1.02, 0.84, s, 0.), (1.10, 0.86, s, 0.), (1.10, 0.98, mul(s, 1.05), 0.), (0.66, 0.98, s, 0.), (0.64, 0.4, mul(s, 0.3), 0.)], 9, 0., 1); }
    // the shaft falls into the dark; water far down
    let seg = [18, 10, 6][lod as usize];
    m.with(PLAIN).lathe(&[(0.68, 0.90, mul(s, 0.55), 0.), (0.70, 0.45, mul(s, 0.16), 0.), (0.70, 0.12, hex(0x10181c), 0.), (0.0, 0.11, hex(0x14262c), 0.)], seg, 0., 1);
    if lod == 0 {
        // flagstones worn by feet and wet by buckets
        for k in 0..13 { let a = k as f32 / 13.0 * TAU + 0.1; let r = 1.62 + 0.16 * hashf(k, 2, 505); let j = hashf(k, 1, 505); m.mat = ROCK; kit::block(&mut m, frame([a.sin() * r, -0.10, a.cos() * r], a + 0.2 * (j - 0.5)), [0.70 + 0.10 * j, 0.13 + 0.03 * j, 0.78 + 0.2 * (j - 0.5)], 0.05, 0.03, mul(s, 0.70 + 0.22 * j), 0, 700 + k as u32); }
    }
    for x in [-1.0f32, 1.0] {
        kit::post(&mut m, [x * 0.86, 0.80, 0.], [x * 0.86, 2.62, 0.], 0.20, 0.20, t, lod.min(1), 21 + (x > 0.0) as u32);
        if lod < 2 { for z in [-1.0f32, 1.0] { kit::post(&mut m, [x * 0.86, 1.95, 0.], [x * 0.86, 2.52, z * 0.52], 0.12, 0.12, t, lod, 25); } }
        if lod == 0 { for z in [-1.0f32, 1.0] { kit::post(&mut m, [x * 0.86, 0.98, z * 0.36], [x * 0.86, 1.5, z * 0.06], 0.12, 0.12, mul(t, 0.9), 0, 27); } }
    }
    for z in [-0.55f32, 0.55] { kit::post(&mut m, [-1.18, 2.52, z], [1.18, 2.52, z], 0.14, 0.14, t, lod.min(1), 30); }
    // windlass: drum, rope, bent crank
    let w = mul(wood(), 1.1);
    kit::limb(&mut m, &[([-0.84, 1.62, 0.], 0.05), ([-0.60, 1.62, 0.], 0.05), ([-0.58, 1.62, 0.], 0.13), ([0.58, 1.62, 0.], 0.13), ([0.60, 1.62, 0.], 0.05), ([0.98, 1.62, 0.], 0.05)], [12, 7, 4][lod as usize], w, 0., BEAM, 1.0, 3);
    if lod < 2 {
        let rope = hex(0x9c8560);
        if lod == 0 { for k in 0..9 { let x = -0.20 + 0.045 * k as f32; let p: Vec<(V3, f32)> = (0..=10).map(|q| { let a = q as f32 / 10.0 * TAU; ([x + 0.0045 * q as f32, 1.62 + a.sin() * 0.145, a.cos() * 0.145], 0.021) }).collect(); m.with(PLAIN).tube(&p, 4, mul(rope, 0.85 + 0.25 * hashf(k, 5, 505)), 0., 1); } }
        m.with(PLAIN).tube(&[([0.02, 1.62, 0.15], 0.018), ([0.02, 1.22, 0.15], 0.018)], 5, rope, 0., 1);
        let i = iron();
        m.tube(&[([0.98, 1.62, 0.], 0.026), ([1.12, 1.62, 0.], 0.026), ([1.14, 1.42, 0.10], 0.024), ([1.16, 1.30, 0.16], 0.024), ([1.38, 1.30, 0.16], 0.022)], 6, i, 0., 1);
        m.tube(&[([1.20, 1.30, 0.16], 0.036), ([1.38, 1.30, 0.16], 0.036)], 8, w, 0., 1);
        bucket(&mut m, [0.02, 0.92, 0.15], 0.9, true, lod);
        if lod == 0 { bucket(&mut m, [1.28, 0.03, 0.72], 1.0, false, 0); kit::creeper(&mut m, &[[-0.9, 0.05, 0.62], [-0.86, 0.6, 0.66], [-0.7, 0.96, 0.62]], norm([-0.8, 0.1, 0.6]), 0.34, 16, 4); }
    }
    let mut r = Roof::new(1.02, 0.74, 2.56, 0.92, CLAY, kit::clay());
    (r.oz, r.ov, r.sag, r.kick, r.thick) = (0.22, 0.20, 0.05, 0.5, 0.08);
    let mut q = Mesh::default();
    r.build(&mut q, lod.max(1), 5);
    if lod == 0 { for z in [0.66f32, -0.66] { for e in [-1.0f32, 1.0] { kit::post(&mut q, [e * 1.08, 2.56, z], [0., 3.40, z], 0.10, 0.09, t, 1, 33); } kit::post(&mut q, [-0.52, 2.98, z], [0.52, 2.98, z], 0.08, 0.09, t, 1, 34); kit::post(&mut q, [0., 2.56, z], [0., 3.38, z], 0.09, 0.08, t, 1, 35); } }
    m.add(&q, Xf::at([0.; 3]));
    m
}
/// Coopered pail with an iron bail.
pub fn bucket(m: &mut Mesh, c: V3, s: f32, full: bool, lod: u8) {
    let w = mul(wood(), 1.15);
    let mut q = Mesh::default();
    let n = [12, 7, 5][lod as usize];
    let inside = if full { hex(0x35606a) } else { mul(w, 0.35) };
    kit::round(&mut q, &[(0.125, 0., mul(w, 0.7)), (0.165, 0.32, w), (0.150, 0.325, mul(w, 1.15)), (0.142, 0.28, mul(w, 0.5)), (0.0, if full { 0.27 } else { 0.06 }, inside)], n, BEAM, 1.0, 1);
    if lod == 0 {
        for (y, r) in [(0.06f32, 0.136f32), (0.24, 0.158)] { q.with(PLAIN).lathe(&[(r, y - 0.018, iron(), 0.), (r + 0.007, y, mul(iron(), 1.2), 0.), (r, y + 0.018, iron(), 0.)], n, 0., 1); }
        let p: Vec<(V3, f32)> = (0..=8).map(|k| { let a = k as f32 / 8.0 * PI; ([a.cos() * 0.165, 0.30 + a.sin() * 0.20, 0.], 0.008) }).collect();
        q.with(PLAIN).tube(&p, 4, iron(), 0., 1);
    }
    m.add(&q, Xf::at(c).scaled(s));
}

/// Public fountain: eight-sided basin with carved panels, a clustered shaft, bowl and pinnacle; four iron spouts.
pub fn fountain(lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let s = stone();
    let oct = |k: usize, r: f32| { let a = (k as f32 + 0.5) * TAU / 8.0; [a.sin() * r, 0.0f32, a.cos() * r] };
    let side = |k: usize| { let a = (k + 1) as f32 * TAU / 8.0; [a.sin(), 0.0f32, a.cos()] };
    let up = |p: V3, y: f32| [p[0], y, p[2]];
    let quad = |m: &mut Mesh, q: [V3; 4], n: V3, c: [f32; 2]| { let i = m.pos.len() as u32; for (k, p) in q.into_iter().enumerate() { m.v(p, n, [0.; 2], G0, mul(s, c[k / 2])); } face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3); };
    // step, wall with a moulded foot and coping, inner face
    for k in 0..8 {
        let (n, j) = (side(k), k + 1);
        let hoop = |r: f32, y: f32| (up(oct(k, r), y), up(oct(j, r), y));
        let run: &[(f32, f32, f32, f32, f32, u8)] = if lod == 2 { &[(2.45, -0.5, 2.45, 0.86, 0.9, STONES), (2.45, 0.86, 2.05, 0.86, 1.08, ROCK), (2.05, 0.86, 2.05, 0.3, 0.5, PLAIN)] } else {
            &[(3.0, -0.5, 3.0, 0.16, 0.8, STONES), (3.0, 0.16, 2.5, 0.18, 1.0, ROCK), (2.52, 0.18, 2.52, 0.28, 0.85, ROCK), (2.52, 0.28, 2.38, 0.36, 1.05, ROCK), (2.38, 0.36, 2.36, 0.74, 0.88, STONES), (2.36, 0.74, 2.56, 0.82, 0.62, ROCK), (2.56, 0.82, 2.56, 0.92, 1.0, ROCK), (2.56, 0.92, 2.50, 0.96, 1.12, ROCK), (2.50, 0.96, 2.08, 0.96, 1.10, ROCK), (2.08, 0.96, 2.06, 0.30, 0.55, STONES)]
        };
        for &(r0, y0, r1, y1, c, mat) in run {
            let ((a, b), (d, e)) = (hoop(r0, y0), hoop(r1, y1));
            let (dr, dy) = (r1 - r0, y1 - y0);
            let l = dr.hypot(dy);
            m.mat = mat;
            quad(&mut m, [a, b, e, d], norm(add(mul(n, dy / l), [0., -dr / l, 0.])), [c * if y0 < 0.0 { 0.78 } else { 0.95 }, c]);
        }
        if lod == 0 {
            // blind tracery on every face, a colonnette on every corner
            let mid = mul(add(oct(k, 2.37), oct(j, 2.37)), 0.5);
            let u = norm(sub(oct(j, 1.0), oct(k, 1.0)));
            let ap = 2.37 * (PI / 8.0).cos();
            let base = add([0.; 3], mul(n, ap + 0.01));
            for e in [-0.62f32, 0.0, 0.62] {
                let p: Vec<V3> = (0..=6).map(|q| { let x = q as f32 / 3.0 - 1.0; add(add(base, mul(u, e + x * 0.26)), [0., 0.52 + 0.20 * kit::ogive(x), 0.]) }).collect();
                let mut full = vec![add(p[0], [0., -0.13, 0.])]; full.extend(&p); full.push(add(p[6], [0., -0.13, 0.]));
                kit::mould(&mut m, &full, n, 0.05, 0.035, mul(s, 1.02), true, 3);
            }
            let _ = mid;
            let c = oct(k, 2.42);
            m.mat = ROCK;
            m.tube(&[(up(c, 0.30), 0.085), (up(c, 0.38), 0.06), (up(c, 0.68), 0.06), (up(c, 0.76), 0.10)], 8, mul(s, 1.03), 0., 1);
        }
    }
    let water = hex(0x4a8f98);
    let disc = |m: &mut Mesh, r: f32, y: f32| { let i = m.with(PLAIN).v([0., y, 0.], UP, [0.; 2], G0, mul(water, 1.2)); for k in 0..=8 { let p = up(oct(k % 8, r), y); m.v(p, UP, [0.; 2], G0, mul(water, 0.7)); } for k in 1..=8 { face(m, i, i + k, i + k + 1); } };
    disc(&mut m, 2.08, 0.70);
    // shaft: a core with four attached columns
    let seg = [16, 9, 6][lod as usize];
    let c = |f: f32| mul(s, f);
    m.with(ROCK).lathe(&[(0.62, 0.3, c(0.6), 0.), (0.62, 0.74, c(0.75), 0.), (0.50, 0.86, c(1.05), 0.), (0.30, 0.95, c(0.9), 0.), (0.27, 1.80, c(0.95), 0.), (0.34, 1.90, c(1.02), 0.), (0.36, 2.0, c(0.8), 0.), (0.70, 2.10, c(0.72), 0.), (1.06, 2.28, c(0.86), 0.), (1.16, 2.40, c(1.02), 0.), (1.16, 2.47, c(1.12), 0.), (1.02, 2.48, c(1.08), 0.), (0.94, 2.36, c(0.5), 0.)], seg, 0., 1);
    m.with(PLAIN).lathe(&[(1.0, 2.42, mul(water, 0.8), 0.), (0.2, 2.44, water, 0.)], seg, 0., 1);
    if lod < 2 { for k in 0..4 { let a = k as f32 * TAU / 4.0 + PI / 4.0; let (x, z) = (a.sin() * 0.31, a.cos() * 0.31); m.with(ROCK).tube(&[([x, 0.94, z], 0.13), ([x, 1.02, z], 0.08), ([x, 1.74, z], 0.08), ([x, 1.84, z], 0.13), ([x, 1.92, z], 0.13)], [8, 5][lod as usize], c(1.0), 0., 1); } }
    // pinnacle
    m.with(ROCK).lathe(&[(0.30, 2.3, c(0.8), 0.), (0.24, 2.6, c(0.95), 0.), (0.22, 3.05, c(1.0), 0.), (0.32, 3.12, c(0.75), 0.), (0.32, 3.2, c(1.1), 0.), (0.20, 3.24, c(1.0), 0.), (0.03, 4.15, c(0.95), 0.)], if lod == 0 { 8 } else { 6 }, 0., 1);
    if lod == 0 {
        for k in 0..4 { let a = k as f32 * TAU / 4.0; let d = [a.sin(), 0., a.cos()]; for q in 0..4 { let t = q as f32 / 4.0; m.with(ROCK).blob(add(mul(d, 0.20 * (1.0 - t) + 0.03), [0., 3.32 + 0.72 * t, 0.]), [0.05 * (1.1 - t * 0.5); 3], 6, c(1.0), 0.1, q); } kit::window(&mut m, add(mul(d, 0.225), [0., 2.62, 0.]), [a.cos(), 0., -a.sin()], 0.16, 0.24, 0.10, false, 1, 1); }
        m.blob([0., 4.16, 0.], [0.07; 3], 8, c(1.05), 0., 1);
    }
    // spouts and thin falling water
    for k in 0..4 {
        let a = k as f32 * TAU / 4.0;
        let d = [a.sin(), 0., a.cos()];
        let p = |r: f32, y: f32| add(mul(d, r), [0., y, 0.]);
        if lod < 2 { m.with(PLAIN).tube(&[(p(1.05, 2.36), 0.05), (p(1.28, 2.37), 0.045), (p(1.36, 2.33), 0.03)], 6, mul(iron(), 1.1), 0., 1); }
        m.with(PLAIN).tube(&[(p(1.34, 2.33), 0.026), (p(1.47, 2.10), 0.030), (p(1.56, 1.60), 0.036), (p(1.62, 0.95), 0.05), (p(1.63, 0.70), 0.10)], [6, 4, 3][lod as usize], hex(0xb4d3d6), 0.25, k);
    }
    m
}

/// Two-wheeled farm cart, shafts to +Z. 0 hay, 1 sacks and barrels.
pub fn cart(load: u32, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let w = mul(wood(), 1.05);
    let t = timber();
    let l1 = lod.min(1);
    for x in [-0.80f32, 0.80] { wheel(&mut m, [x, 0.64, -0.1], 0.66, 10, lod, 3 + (x > 0.0) as u32); }
    kit::limb(&mut m, &[([-0.80, 0.64, -0.1], 0.055), ([0.80, 0.64, -0.1], 0.055)], 6, t, 0., BEAM, 1.0, 1);
    // chassis runs on into the shafts
    for x in [-0.44f32, 0.44] {
        kit::post(&mut m, [x, 0.80, -1.25], [x, 0.82, 1.2], 0.11, 0.13, w, l1, 7);
        kit::limb(&mut m, &[([x, 0.82, 1.1], 0.058), ([x * 0.92, 0.74, 1.9], 0.050), ([x * 0.84, 0.50, 2.75], 0.040), ([x * 0.84, 0.47, 2.95], 0.012)], [7, 4, 3][lod as usize], w, 0.05, BEAM, 1.0, 8);
    }
    for z in [-1.15f32, -0.1, 1.08] { kit::post(&mut m, [-0.66, 0.90, z], [0.66, 0.90, z], 0.10, 0.10, t, l1, 9); }
    m.mat = BEAM;
    if lod == 0 { for k in 0..7 { let j = hashf(k, 3, 510); kit::block(&mut m, Xf::at([-0.57 + 0.19 * k as f32, 0.945, -0.02 + 0.03 * (j - 0.5)]), [0.18, 0.04, 2.36 + 0.05 * j], 0.01, 0.004, mul(w, 0.80 + 0.35 * j), 0, 40 + k as u32); } } else { m.with(PLANKS).cube([0., 0.945, 0.], [1.32, 0.04, 2.36], w); }
    // sides: leaning stakes, two planks, a top rail
    for s in [-1.0f32, 1.0] {
        for (k, z) in [-1.08f32, -0.36, 0.36, 1.04].into_iter().enumerate() { if lod < 2 { kit::post(&mut m, [s * 0.66, 0.86, z], [s * 0.80, 1.56, z], 0.07, 0.07, t, l1, 12 + k as u32); } }
        for (k, (y, h)) in [(1.0f32, 0.17f32), (1.20, 0.16), (1.44, 0.09)].into_iter().enumerate() {
            let x = 0.66 + (y - 0.86) * 0.2;
            kit::post(&mut m, [s * (x + 0.02), y + h * 0.5, -1.2], [s * (x + 0.02), y + h * 0.5 + 0.02 * hashf(k as i32, 7, 510), 1.16], h, 0.035, mul(w, 0.85 + 0.2 * hashf(k as i32, s as i32, 510)), l1, 20 + k as u32);
        }
    }
    for z in [-1.18f32] { for (y, h) in [(1.0f32, 0.17f32), (1.2, 0.16)] { let x = 0.66 + (y - 0.86) * 0.2; kit::post(&mut m, [-x, y + h * 0.5, z], [x, y + h * 0.5, z], 0.035, h, mul(w, 0.92), l1, 30); } }
    if lod == 0 {
        // iron straps and pins
        for s in [-1.0f32, 1.0] { for z in [-1.08f32, 1.04] { m.with(PLAIN).tube(&[([s * 0.73, 0.94, z], 0.022), ([s * 0.86, 1.46, z], 0.020)], 4, iron(), 0., 1); } }
        kit::post(&mut m, [0.0, 0.82, 1.15], [0.05, 0.02, 1.45], 0.07, 0.07, w, 0, 33);
    }
    if load % 2 == 0 {
        // hay heaped above the rails, combed downwards, stray stalks round the edge
        let st = hex(0xa88f4e);
        let (nu, nv) = [(22, 12), (8, 5), (5, 3)][lod as usize];
        let f = |u: f32, v: f32| { let a = u * TAU; let q = (v * PI * 0.5).cos(); let lump = 1.0 + 0.22 * grad(a.cos() * 1.8 + 4.0, a.sin() * 1.8 + v * 2.0, 9, 0) + 0.05 * (a * 7.0 + v * 9.0).sin() + 0.05 * (v * 19.0).sin(); let e = |t: f32| t.signum() * t.abs().powf(0.62); [e(a.cos()) * 0.88 * q.powf(0.7) * lump, 1.0 + 1.0 * (v * PI * 0.5).sin() * lump, e(a.sin()) * 1.28 * q.powf(0.7) * lump] };
        m.mat = STRAW;
        let eps = 0.02;
        kit::sheet(&mut m, nu, nv, |u, v| { let d = |a: V3, b: V3| sub(b, a); let mut n = norm(cross(d(f(u - eps, v), f(u + eps, v)), d(f(u, (v - eps).max(0.)), f(u, (v + eps).min(0.985))))); let p = f(u, v.min(0.995)); if dot(n, sub(p, [0., 1.0, 0.])) < 0.0 { n = mul(n, -1.0); } Vert { p, n, uv: [u * 2.0, 1.2 - v * 0.8], c: mul(st, 0.62 + 0.46 * v) } });
        for k in 0..[70, 9, 0][lod as usize] { let j = |q| hashf(k, q, 511); let (u, v) = (j(1), 0.04 + 0.90 * j(2)); let p = f(u, v); let d = norm(add(sub(p, [0., 1.1, 0.]), [0., 0.35, 0.])); wisp(&mut m, sub(p, mul(d, 0.10)), d, 0.24 + 0.24 * j(3), mul(st, 0.45 + 0.35 * j(4)), k as u32); }
        if lod == 0 { kit::limb(&mut m, &[([0.25, 1.5, 0.1], 0.017), ([0.55, 2.45, -0.45], 0.017)], 5, w, 0., BEAM, 1.0, 1); for x in [-0.07f32, 0.0, 0.07] { m.with(PLAIN).tube(&[([0.25 + x * 0.4, 1.58, 0.06], 0.008), ([0.20 + x, 1.35, 0.18], 0.007)], 3, iron(), 0., 1); } }
    } else {
        for (k, (x, z, a)) in [(-0.32f32, -0.72f32, 0.2f32), (0.30, -0.78, 1.0), (-0.30, -0.10, 2.0), (0.34, -0.18, 0.4), (0.02, -0.45, 1.6)].into_iter().enumerate() { sack(&mut m, frame([x, if k == 4 { 1.42 } else { 0.98 }, z], a), 0.92, lod, k as u32); }
        if lod < 2 { let mut b = vec![]; crate::town::barrel(&mut m, &mut b, [-0.30, 0.98, 0.72], 0.72); let x = Xf::at([0.34, 0.98, 0.68]); basket(&mut m, x, 0.27, 0.30, if lod == 0 { 6 } else { 0 }, hex(0x8a6a3e)); if lod == 0 { heap(&mut m, [0.34, 1.24, 0.68], [0.24, 0.24], [0.06; 3], 14, hex(0x8f3a2c), 5); } }
    }
    m
}
/// Sack of grain, slumped, tied at the neck.
pub fn sack(m: &mut Mesh, x: Xf, s: f32, lod: u8, seed: u32) {
    let c = [hex(0x9c8660), hex(0x8b7552), hex(0xa8936c)][seed as usize % 3];
    let (nu, nv) = [(14, 9), (8, 5), (5, 3)][lod as usize];
    let mut q = Mesh::default();
    q.mat = CLOTH;
    let prof = [(0.20f32, 0.0f32), (0.29, 0.05), (0.31, 0.18), (0.28, 0.36), (0.20, 0.50), (0.075, 0.57), (0.062, 0.60), (0.11, 0.67), (0.12, 0.70), (0.0, 0.66)];
    let at = |v: f32| { let k = v * 9.0; let i = (k as usize).min(8); let t = k - i as f32; (mix(prof[i].0, prof[i + 1].0, t), mix(prof[i].1, prof[i + 1].1, t)) };
    let f = |u: f32, v: f32| { let a = u * TAU; let (r, y) = at(v); let fold = 1.0 + 0.10 * smooth(0.35, 0.62, v) * (a * 7.0 + seed as f32).sin() + 0.09 * grad(a.cos() * 1.5 + 3.0, a.sin() * 1.5 + v, seed + 5, 0) * 2.0; [a.cos() * r * fold * 1.08 + 0.05 * smooth(0.5, 1.0, v), y - 0.03 * (1.0 - v) * (a * 2.0).cos().abs(), a.sin() * r * fold * 0.88] };
    kit::sheet(&mut q, nu, nv, |u, v| { let e = 0.02; let mut n = norm(cross(sub(f(u + e, v), f(u - e, v)), sub(f(u, (v + e).min(1.0)), f(u, (v - e).max(0.0))))); let a = u * TAU; if v > 0.93 { n = UP; } else if dot(n, [a.cos(), 0.15, a.sin()]) < 0.0 { n = mul(n, -1.0); } Vert { p: f(u, v), n, uv: [u * 2.0, v * 0.8], c: mul(c, 0.66 + 0.44 * smooth(0.0, 0.45, v)) } });
    if lod == 0 { let p: Vec<(V3, f32)> = (0..=10).map(|k| { let a = k as f32 / 10.0 * TAU; ([a.cos() * 0.072 + 0.028, 0.585, a.sin() * 0.066], 0.013) }).collect(); q.with(PLAIN).tube(&p, 4, hex(0x5f4a30), 0., 1); }
    m.add(&q, x.scaled(s));
}

/// Market stall: jointed frame, faded striped cloth, goods in baskets and trays. 0 fruit and roots, 1 bread and cheese, 2 pottery and cloth.
pub fn stall(kind: u32, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let w = mul(wood(), 1.0);
    let t = timber();
    let l1 = lod.min(1);
    let kind = kind % 3;
    let (hw, zb, zf) = (1.45f32, -0.78f32, 0.78f32);
    for x in [-hw, hw] {
        kit::post(&mut m, [x, 0., zb], [x, 2.60, zb], 0.12, 0.12, t, l1, 3);
        kit::post(&mut m, [x, 0., zf], [x, 2.02, zf], 0.12, 0.12, t, l1, 4);
        kit::post(&mut m, [x, 2.52, zb - 0.06], [x, 1.96, zf + 0.10], 0.09, 0.10, w, l1, 5);
        if lod == 0 { kit::post(&mut m, [x, 1.55, zf], [x, 2.06, zf - 0.40], 0.07, 0.07, w, 0, 6); kit::post(&mut m, [x, 1.55, zf], [x - x.signum() * 0.44, 1.96, zf], 0.07, 0.07, w, 0, 7); }
        kit::post(&mut m, [x, 0.42, zb], [x, 0.42, zf], 0.07, 0.09, w, l1, 8);
    }
    for (y, z) in [(2.50f32, zb), (1.95, zf)] { kit::post(&mut m, [-hw - 0.14, y, z], [hw + 0.14, y, z], 0.10, 0.10, w, l1, 9); }
    // counter, with a cloth or boards down the front
    m.mat = BEAM;
    if lod == 0 { for k in 0..4 { let j = hashf(k, kind as i32, 512); kit::block(&mut m, Xf::at([0.02 * (j - 0.5), 0.88, zf - 0.13 - 0.29 * k as f32]), [2.86 + 0.05 * j, 0.05, 0.28], 0.012, 0.005, mul(w, 0.92 + 0.25 * j), 0, 50 + k as u32); } } else { m.with(PLANKS).cube([0., 0.88, 0.22], [2.86, 0.05, 1.14], w); }
    kit::post(&mut m, [-hw, 0.83, zf - 0.06], [hw, 0.83, zf - 0.06], 0.08, 0.11, t, l1, 10);
    let old = [[hex(0x7d3a32), hex(0xc6b390)], [hex(0x47615f), hex(0xc4b492)], [hex(0x8c6b34), hex(0xc2b08c)]][kind as usize];
    // the drop cloth hangs in folds over the front edge
    m.mat = CLOTH;
    let n = [26, 9, 4][lod as usize];
    let drop = |x: f32, v: f32| { let f = (x * 34.0).sin() * 0.6 + (x * 57.0 + 1.0).sin() * 0.4; [mix(-1.40, 1.40, x), 0.945 - v * (0.52 + 0.07 * (x * 9.0).sin()), zf + 0.02 + 0.035 * v.powf(0.5) + 0.032 * f * v] };
    for o in [1.0f32, -1.0] { if o < 0.0 && lod > 0 { continue; } kit::skin(&mut m, n, [3, 2, 1][lod as usize], |u, v| [u * 1.9, v * 0.5], [0., 0., o], |u, v| mul(old[1 - (v > 0.80) as usize], (0.92 + 0.14 * (u * 34.0).cos()) * (1.0 - 0.22 * v) * if o < 0.0 { 0.5 } else { 1.0 }), |u, v| { let p = drop(u, v); [p[0], p[1], p[2] - if o < 0.0 { 0.01 } else { 0. }] }); }
    kit::awning(&mut m, [-hw - 0.22, 2.80, zb - 0.16], [1., 0., 0.], hw * 2.0 + 0.44, 2.12, 0.62, old, lod);
    if lod == 2 { let (a, b) = [(hex(0x7a4a2c), hex(0x5f6b34)), (hex(0xa07a44), hex(0xb79a58)), (hex(0x8a5540), hex(0x4f5f68))][kind as usize]; m.with(PLAIN).cube([-0.65, 0.93, 0.2], [1.2, 0.2, 0.8], a); m.cube([0.65, 0.93, 0.2], [1.2, 0.2, 0.8], b); return m; }
    let y = 0.93;
    let rows = if lod == 0 { 4 } else { 0 };
    let wick = hex(0x8a6a40);
    let q = |n: usize| if lod == 0 { n } else { n / 3 };
    // shallow tray tilted towards the buyer
    let tray = |m: &mut Mesh, x: f32, z: f32, ww: f32, d: f32| { let f = Xf { x: [1., 0., 0.], y: [0., 0.97, 0.24], z: [0., -0.24, 0.97], o: [x, y + 0.10, z] }; let mut b = Mesh::default(); b.mat = BEAM; for (c, s) in [([0., 0., 0.], [ww, 0.03, d]), ([-ww * 0.5, 0., 0.], [0.03, 0.12, d]), ([ww * 0.5, 0., 0.], [0.03, 0.12, d]), ([0., 0., d * 0.5], [ww, 0.12, 0.03]), ([0., 0., -d * 0.5], [ww, 0.12, 0.03])] { kit::block(&mut b, Xf::at(c), s, 0.006, 0.003, mul(w, 1.15), 1, 3); } m.add(&b, f); };
    match kind {
        0 => {
            for (k, (x, col, s)) in [(-1.08f32, hex(0x8c2f26), 0.052f32), (-0.36, hex(0xa8742c), 0.056), (0.36, hex(0x5c7a34), 0.054), (1.08, hex(0x6b3f5c), 0.040)].into_iter().enumerate() { tray(&mut m, x, 0.42, 0.66, 0.60); heap(&mut m, [x, y + 0.13, 0.42], [0.30, 0.27], [s; 3], q(15), col, 60 + k as u32); }
            for (k, (x, col)) in [(-0.95f32, hex(0x9a5a2a)), (-0.3, hex(0x7d8a4e)), (0.45, hex(0xb0a078)), (1.05, hex(0x6b7a3a))].into_iter().enumerate() { basket(&mut m, Xf::at([x, y, -0.10]), 0.24, 0.24, rows, mul(wick, 0.85 + 0.1 * k as f32)); heap(&mut m, [x, y + 0.19, -0.10], [0.21, 0.21], if k == 0 { [0.035, 0.035, 0.09] } else { [0.062, 0.055, 0.062] }, q(9), col, 70 + k as u32); }
            if lod == 0 { for (x, s) in [(-0.62f32, 1u32), (0.75, 2)] { kit::posy(&mut m, [x, y + 0.32, -0.10], [0.12, 0.10, 0.12], 7, None, 0, s); } }
        }
        1 => {
            for (k, x) in [-1.0f32, -0.28].into_iter().enumerate() { basket(&mut m, Xf::at([x, y, 0.36]), 0.30, 0.18, rows, wick); if k == 0 { for q in 0..5 { loaf(&mut m, Xf::yaw([x - 0.17 + 0.085 * q as f32, y + 0.17 + 0.03 * (q % 2) as f32, 0.34], 0.25 + 0.1 * q as f32, [0.62; 3]), lod); } } else { heap(&mut m, [x, y + 0.15, 0.36], [0.24, 0.24], [0.085, 0.06, 0.085], q(13), hex(0x9c6530), 81); } }
            let ch = hex(0xb8954a);
            for (x, z, r, h) in [(0.62f32, 0.42f32, 0.21f32, 0.15f32), (0.62, 0.42, 0.0, 0.0), (1.10, 0.30, 0.17, 0.12), (1.10, 0.30, 0.0, 0.0)] { if r > 0.0 { cheese(&mut m, [x, y, z], r, h, ch, lod); } }
            cheese(&mut m, [0.64, y + 0.155, 0.41], 0.16, 0.12, mul(ch, 0.82), lod);
            if lod == 0 { for (k, x) in [-0.9f32, -0.55, -0.2, 0.2, 0.55, 0.95].into_iter().enumerate() { let p = [x, 2.46, zb + 0.1]; m.with(PLAIN).tube(&[(p, 0.008), (add(p, [0., -0.22, 0.]), 0.008)], 3, hex(0xb09a68), 0., 1); let c = [hex(0x6e2f26), hex(0x7d4a34)][k % 2]; m.tube(&[(add(p, [0., -0.18, 0.]), 0.012), (add(p, [0., -0.30, 0.]), 0.055 + 0.02 * (k % 2) as f32), (add(p, [0.01, -0.52, 0.]), 0.07), (add(p, [0., -0.62, 0.]), 0.02)], 7, c, 0.15, k as u32); } }
            m.with(CLOTH); kit::skin(&mut m, 6, 4, |u, v| [u * 0.4, v * 0.4], UP, |_, v| mul(hex(0xb7a888), 0.8 + 0.2 * v), |u, v| [0.30 + 0.62 * u, y + 0.008 + 0.012 * (u * 17.0 + v * 5.0).sin().abs(), 0.10 + 0.62 * v]);
        }
        _ => {
            let glaze = [hex(0x8a4f36), hex(0x4e6670), hex(0x9a8258), hex(0x5f4a3c)];
            for k in 0..9 { let x = -1.22 + 0.21 * k as f32 + 0.03 * hashf(k, 1, 513); jar(&mut m, [x, y, 0.42 - 0.24 * (k % 2) as f32], 0.85 + 0.45 * hashf(k, 2, 513), glaze[k as usize % 4], lod, k as u32); }
            // bolts of cloth, stacked
            for k in 0..6 { let c = [hex(0x5f2f34), hex(0x3f5660), hex(0x7a6638), hex(0x54603c), hex(0x9a8a68), hex(0x4a3f58)][k]; let (i, j) = (k % 3, k / 3); let o = [0.92, y + 0.085 + 0.155 * j as f32, 0.55 - 0.18 * i as f32 - 0.08 * j as f32]; kit::limb(&mut m, &[(add(o, [-0.34, 0., 0.]), 0.03), (add(o, [-0.335, 0., 0.]), 0.085), (add(o, [0.33, 0., 0.]), 0.085), (add(o, [0.335, 0., 0.]), 0.03)], if lod == 0 { 10 } else { 5 }, mul(c, 1.1), 0.05, CLOTH, 0.8, k as u32); }
            if lod == 0 { kit::laundry(&mut m, [-hw, 2.38, zb + 0.10], [hw, 2.38, zb + 0.10], 4, 0, 5); }
        }
    }
    if lod == 0 { basket(&mut m, Xf::at([-1.05, 0., 1.12]), 0.27, 0.34, 7, wick); heap(&mut m, [-1.05, 0.28, 1.12], [0.24, 0.24], [0.07; 3], 14, [hex(0x9a4a2c), hex(0x9c6530), hex(0x7d8a4e)][kind as usize], 90); sack(&mut m, frame([1.12, 0., 1.10], 0.6), 1.0, 0, kind); }
    m
}
/// Long loaf, slashed crust; along Z.
pub fn loaf(m: &mut Mesh, x: Xf, lod: u8) {
    let mut q = Mesh::default();
    let c = hex(0xa9682e);
    let (nu, nv) = if lod == 0 { (34, 12) } else { (6, 6) };
    let f = |u: f32, v: f32| { let (z, a) = ((u * 2.0 - 1.0), v * TAU); let r = (1.0 - z.abs().powf(3.4)).max(0.0).sqrt(); let up = a.sin(); let cut = slash(z, a); [a.cos() * 0.115 * r, 0.02 + 0.075 * (1.0 + up.max(-0.55) * 1.05) * r.max(0.15) + 0.010 * cut * r, z * 0.38] };
    shell(&mut q, nu, nv, |u, v| { let (z, a) = (u * 2.0 - 1.0, v * TAU); let s = slash(z, a); let base = mul(c, 0.62 + 0.42 * a.sin().max(-0.2)); lerp(base, hex(0xe2bd7c), (s * 0.9).clamp(0.0, 0.9)) }, f, [0., 0.08, 0.]);
    m.add(&q, x);
}
/// 1 inside one of the diagonal cuts across the crust.
fn slash(z: f32, a: f32) -> f32 { let up = a.sin(); if up < 0.25 || z.abs() > 0.78 { return 0.0; } let t = (z * 3.2 + a.cos() * 0.75 + 0.5).rem_euclid(1.0); smooth(0.34, 0.44, t) * (1.0 - smooth(0.50, 0.60, t)) * smooth(0.25, 0.55, up) }
/// Round cheese with a bulging rind.
fn cheese(m: &mut Mesh, c: V3, r: f32, h: f32, col: C3, lod: u8) { let mut q = Mesh::default(); q.with(PLAIN).lathe(&[(r * 0.93, 0., mul(col, 0.6), 0.), (r, h * 0.25, mul(col, 0.85), 0.), (r, h * 0.75, col, 0.), (r * 0.93, h, mul(col, 1.12), 0.), (0., h * 1.02, mul(col, 1.05), 0.)], if lod == 0 { 18 } else { 8 }, 0.03, 2); m.add(&q, Xf::at(c)); }
/// Glazed jar or jug, `s` 1 is 0.3 m tall.
pub fn jar(m: &mut Mesh, c: V3, s: f32, col: C3, lod: u8, seed: u32) {
    let mut q = Mesh::default();
    let clay = hex(0x8d5a40);
    let fat = 0.09 + 0.04 * hashf(seed as i32, 4, 514);
    // glaze runs down from the neck and stops short of the foot
    q.with(PLAIN).lathe(&[(0.055, 0., mul(clay, 0.7), 0.), (fat * 0.85, 0.05, clay, 0.), (fat, 0.12, col, 0.), (fat * 0.92, 0.19, mul(col, 1.1), 0.), (0.045, 0.25, col, 0.), (0.055, 0.30, mul(col, 1.15), 0.), (0.042, 0.295, mul(col, 0.4), 0.), (0., 0.24, mul(col, 0.25), 0.)], if lod == 0 { 10 } else { 6 }, 0.03, seed);
    if lod == 0 && seed % 2 == 0 { q.tube(&[([0.05, 0.27, 0.], 0.013), ([0.11, 0.25, 0.], 0.013), ([fat + 0.03, 0.18, 0.], 0.013), ([fat * 0.95, 0.13, 0.], 0.013)], 5, col, 0., 1); }
    m.add(&q, frame(c, seed as f32 * 1.3).scaled(s));
}
