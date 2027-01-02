//! Houses that only the village and its farms have. Low, broad, built of field stone, lime and old timber.
//! They take the numbers after the town families (see `town::KINDS`).
use super::*;
use crate::kit::{plaster, straw};
use crate::town::{self, House, Hole, Shell, DH, DW, FLOOR};

pub const FIRST: usize = 8;
pub const N: usize = 6;
/// width, depth, eave height, roof height of the body
pub const DIM: [(f32, f32, f32, f32); N] = [(9.4, 6.8, 2.9, 4.1), (10.6, 9.0, 5.4, 4.2), (8.0, 7.2, 5.6, 3.9), (13.6, 6.6, 2.75, 4.2), (8.4, 11.0, 3.6, 5.2), (6.8, 8.2, 3.0, 5.0)];
pub const DOOR: [f32; N] = [-0.7, -1.5, -1.2, 2.2, 0.0, 0.9];
/// Has a furnished room behind the open door.
pub fn open(i: usize) -> bool { matches!(i, 0 | 2 | 5) }
/// Ridge runs along the street.
pub fn across(i: usize) -> bool { matches!(i, 0 | 2 | 3) }
/// How far porches, stairs and wings reach past the body: left, right, front, back.
pub const REACH: [[f32; 4]; N] = [[0.6, 1.1, 2.4, 0.4], [0.4, 0.5, 0.5, 0.4], [0.5, 1.6, 1.4, 0.4], [0.5, 0.6, 1.0, 0.4], [0.4, 0.4, 1.0, 0.4], [2.7, 0.5, 0.7, 0.4]];

fn tile(i: usize) -> C3 { [hex(0xa9634a), hex(0xb0684a), hex(0x9c5a42), hex(0xb27050), hex(0x9a6048), hex(0xa85f3f)][i] }
fn lime() -> C3 { hex(0xe2d6bb) }

/// Roof whose ridge lies along X, over a body centred at (cx, cz). `also` adds dormers: front slope is side -1, z runs along +X.
fn roof_x(m: &mut Mesh, cx: f32, cz: f32, half_w: f32, half_d: f32, h: f32, rh: f32, hip: [f32; 2], sag: f32, mat: (u8, C3), wall: (u8, C3), lod: u8, seed: u32, also: impl Fn(&Roof, &mut Mesh)) {
    let mut r = Roof::new(half_d, half_w, h, rh, mat.0, mat.1);
    (r.hip, r.sag, r.kick, r.oz) = (hip, sag, 0.42, 0.42);
    let mut q = Mesh::default();
    r.build(&mut q, lod, seed);
    ends(&mut q, &r, wall, lod, seed);
    also(&r, &mut q);
    m.add(&q, Xf::yaw([cx, 0., cz], PI * 0.5, [1.; 3]));
}
/// Same with the ridge along Z.
fn roof_z(m: &mut Mesh, cx: f32, cz: f32, half_w: f32, half_d: f32, h: f32, rh: f32, hip: [f32; 2], sag: f32, mat: (u8, C3), wall: (u8, C3), lod: u8, seed: u32, also: impl Fn(&Roof, &mut Mesh)) {
    let mut r = Roof::new(half_w, half_d, h, rh, mat.0, mat.1);
    (r.hip, r.sag, r.kick, r.oz) = (hip, sag, 0.42, 0.42);
    if mat.0 == STRAW { r.thick = 0.34; r.ov = 0.25; r.belly = 0.08; r.kick = 0.12; }
    let mut q = Mesh::default();
    r.build(&mut q, lod, seed);
    ends(&mut q, &r, wall, lod, seed);
    also(&r, &mut q);
    m.add(&q, Xf::at([cx, 0., cz]));
}
fn ends(q: &mut Mesh, r: &Roof, wall: (u8, C3), lod: u8, _seed: u32) {
    for (e, f) in [(0usize, 1.0f32), (1, -1.0)] {
        let top = if r.hip[e] > 0.0 { r.y(r.hip[e], f * r.z) - 0.1 } else { r.h + r.rh - 0.02 };
        q.mat = wall.0;
        kit::gable(q, f * r.z, r.h - 0.02, top, |y| r.half(y, f * r.z), wall.1, lod);
    }
}
/// Lean-to roof along a wall: hangs from `a`, runs `len` along u, reaches out and falls. Tiles above, boards and rafters below.
pub fn lean(m: &mut Mesh, a: V3, u: V3, len: f32, reach: f32, drop: f32, mat: (u8, C3), lod: u8, seed: u32) {
    let n = cross(u, UP);
    let was = m.mat;
    let sag = |x: f32, t: f32| -0.05 * (x * PI).sin() * t + 0.012 * (x * 23.0 + seed as f32).sin() * t;
    let f = |x: f32, t: f32, l: f32| add(add(a, mul(u, x * len)), add(mul(n, t * reach), [0., -drop * t + sag(x, t) + l, 0.]));
    let slope = reach.hypot(drop);
    let nu = [8, 3, 1][lod as usize];
    m.mat = mat.0;
    let up = norm(add(mul(n, drop / slope), [0., reach / slope, 0.]));
    kit::skin(m, nu, [4, 2, 1][lod as usize], |x, t| [x * len / kit::TILE_M + 0.3, t * slope / kit::TILE_M + 0.17], up, |x, t| mul(mat.1, 0.98 - 0.16 * t + 0.04 * (x * 9.0).sin()), |x, t| f(x, t, 0.11));
    kit::sheet(m, nu, 1, |x, t| Vert { p: f(x, 1.0, 0.11 * t), n, uv: [x * len / kit::TILE_M, t * 0.05], c: mul(mat.1, 0.62) });
    for (x, s) in [(0.0f32, -1.0f32), (1.0, 1.0)] { kit::sheet(m, 2, 1, |t, l| Vert { p: f(x, t, 0.11 * l), n: mul(u, s), uv: [l * 0.05, t * slope / kit::TILE_M], c: mul(mat.1, 0.7) }); }
    m.mat = PLANKS;
    kit::skin(m, nu.min(3), 1, |x, t| [x, t], mul(up, -1.0), |_, _| mul(wood(), 0.45), |x, t| f(x, t, 0.0));
    if lod == 0 {
        let k = (len / 0.62) as usize;
        for q in 0..=k { let x = mix(0.02, 0.98, q as f32 / k as f32); kit::post(m, f(x, 0.0, -0.05), f(x, 1.03, -0.05), 0.08, 0.10, mul(timber(), 0.9), 1, seed + q as u32); }
        // a ragged edge of single tiles
        m.mat = mat.0;
        let k = (len / 0.40) as usize;
        for q in 0..k {
            let j = hashf(q as i32, seed as i32, 520);
            let (x0, x1) = (q as f32 / k as f32, (q as f32 + 0.96) / k as f32);
            let o = 1.0 + (0.03 + 0.05 * j) / reach;
            let c = mul(mat.1, 0.70 + 0.45 * j);
            let i = m.pos.len() as u32;
            for (x, t, l, s) in [(x0, 0.93, 0.13, 1.0f32), ((x0 + x1) * 0.5, 0.93, 0.165, 1.0), (x1, 0.93, 0.13, 1.0), (x0, o, 0.125, 1.1), ((x0 + x1) * 0.5, o + 0.01, 0.17, 1.12), (x1, o, 0.125, 1.1)] { m.v(f(x, t, l), up, [j * 3.0 + (x - x0) * k as f32 * 0.12, 0.42 - 0.12 * (t > 0.95) as i32 as f32], G0, mul(c, s)); }
            for q in 0..2 { face(m, i + q, i + q + 1, i + q + 3); face(m, i + q + 1, i + q + 4, i + q + 3); }
            let i = m.pos.len() as u32;
            for (x, l) in [(x0, 0.125), ((x0 + x1) * 0.5, 0.17), (x1, 0.125), (x0, 0.07), ((x0 + x1) * 0.5, 0.10), (x1, 0.07)] { m.v(f(x, o, l), n, [0.; 2], G0, mul(c, 0.55)); }
            for q in 0..2 { face(m, i + q, i + q + 1, i + q + 3); face(m, i + q + 1, i + q + 4, i + q + 3); }
        }
    }
    m.mat = was;
}
/// Porch: lean-to on timber posts that stand on pad stones, a beam and braces between them.
fn porch(m: &mut Mesh, x0: f32, x1: f32, z: f32, top: f32, reach: f32, drop: f32, posts: usize, roof: (u8, C3), lod: u8, seed: u32) {
    lean(m, [x0, top, z], [1., 0., 0.], x1 - x0, reach, drop, roof, lod, seed);
    let (zp, yb) = (z + reach - 0.28, top - drop * (reach - 0.28) / reach - 0.10);
    let t = timber();
    kit::post(m, [x0 + 0.05, yb - 0.09, zp], [x1 - 0.05, yb - 0.11, zp], 0.17, 0.18, t, lod.min(1), seed + 40);
    for k in 0..posts {
        let x = mix(x0 + 0.30, x1 - 0.30, k as f32 / (posts - 1) as f32);
        if lod < 2 { m.mat = ROCK; kit::block(m, Xf::at([x, -0.35, zp]), [0.42, 0.62, 0.42], 0.06, 0.02, mul(stone(), 0.95), lod, seed + 41 + k as u32); }
        kit::post(m, [x, 0.0, zp], [x, yb - 0.12, zp], 0.18, 0.18, t, lod.min(1), seed + 44 + k as u32);
        if lod == 0 { for e in [-1.0f32, 1.0] { if (e < 0.0 && k == 0) || (e > 0.0 && k + 1 == posts) { continue; } brace(m, [x, yb - 0.85, zp], [x + e * 0.62, yb - 0.17, zp], 0.10, t, seed + 50 + k as u32); } }
    }
}
/// Stone chimney breast climbing a gable: `p` its foot on the wall, n outwards.
fn stack(m: &mut Mesh, p: V3, n: V3, w: f32, deep: f32, shoulder: f32, top: f32, col: C3, lod: u8, seed: u32) {
    let was = m.mat;
    let u = cross(UP, n);
    let steps = [(1.0f32, 1.0f32, -0.4f32), (1.0, 1.0, shoulder), (0.56, 0.78, shoulder + 0.75), (0.52, 0.76, top)];
    let at = |k: usize, x: f32, d: f32| { let (a, b, y) = steps[k]; add(p, add(mul(u, x * a * w * 0.5), add(mul(n, (d * b - 0.12) * deep), [0., y, 0.]))) };
    for k in 0..3 {
        m.mat = if k == 1 { ROCK } else { STONES };
        for (a, b, nn) in [((-1.0f32, 1.0f32), (1.0f32, 1.0f32), n), ((1.0, 1.0), (1.0, 0.0), u), ((-1.0, 0.0), (-1.0, 1.0), mul(u, -1.0))] {
            let nn = if k == 1 { norm(add(nn, [0., 0.6, 0.])) } else { nn };
            let i = m.pos.len() as u32;
            for (r, c) in [(k, if k == 0 { 0.72 } else { 0.95 }), (k + 1, if k == 2 { 0.82 } else { 1.0 })] { for q in [a, b] { m.v(at(r, q.0, q.1), nn, [0.; 2], G0, mul(col, c)); } }
            face(m, i, i + 1, i + 2); face(m, i + 1, i + 3, i + 2);
        }
    }
    // back and cap
    let c = mul(add(at(3, 0., 1.0), at(3, 0., 0.0)), 0.5);
    m.mat = ROCK;
    if lod < 2 { kit::block(m, Xf { x: u, y: UP, z: n, o: c }, [w * 0.66, 0.16, deep * 0.98], 0.05, 0.012, mul(stone(), 0.95), lod, seed); kit::block(m, Xf { x: u, y: UP, z: n, o: add(c, [0., 0.42, 0.]) }, [w * 0.60, 0.10, deep * 0.92], 0.04, 0.012, mul(stone(), 0.85), lod.max(1), seed + 1); for e in [-1.0f32, 1.0] { m.with(STONES).cube(add(c, mul(u, e * w * 0.22)), [0.20, 0.44, 0.20], mul(stone(), 0.85)); } m.with(PLAIN).cube(c, [w * 0.40 * u[0].abs() + deep * 0.6 * n[0].abs(), 0.40, w * 0.40 * u[2].abs() + deep * 0.6 * n[2].abs()], hex(0x1c1816)); } else { let i = m.pos.len() as u32; for (x, d) in [(-1.0f32, 0.0f32), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)] { m.v(at(3, x, d), UP, [0.; 2], G0, mul(col, 0.5)); } face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3); }
    let i = m.pos.len() as u32;
    m.mat = STONES;
    for k in [2usize, 3] { for x in [1.0f32, -1.0] { m.v(at(k, x, 0.0), mul(n, -1.0), [0.; 2], G0, mul(col, 0.8)); } }
    face(m, i, i + 1, i + 2); face(m, i + 1, i + 3, i + 2);
    m.mat = was;
}
/// Boarded door on iron straps, shut. `w` wide, two leaves when broad.
fn gate(m: &mut Mesh, c: V3, w: f32, h: f32, lod: u8, seed: u32) {
    let t = mul(wood(), 0.9);
    let was = m.mat;
    let leaves = if w > 1.8 { 2 } else { 1 };
    for k in 0..leaves {
        let ww = w / leaves as f32;
        let x = c[0] - w * 0.5 + ww * (k as f32 + 0.5);
        if lod > 0 { m.with(PLANKS); let i = m.pos.len() as u32; for (a, y) in [(-0.5f32, 0.0f32), (0.5, 0.0), (0.5, h), (-0.5, h)] { m.v([x + a * ww, c[1] + y, c[2] + 0.05], [0., 0., 1.], [0.; 2], G0, t); } face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3); continue; }
        let n = (ww / 0.20).round() as usize;
        m.mat = BEAM;
        for q in 0..n { let j = hashf(q as i32, seed as i32 + k, 521); kit::block(m, Xf::at([x - ww * 0.5 + ww * (q as f32 + 0.5) / n as f32, c[1] + 0.05 + 0.02 * j, c[2] + 0.02]), [ww / n as f32 - 0.008, h - 0.06, 0.07], 0.012, 0.004, mul(t, 0.82 + 0.36 * j), 1, seed * 3 + q as u32); }
        for y in [0.22f32, 0.76] { let e = if k == 0 { -1.0f32 } else { 1.0 }; m.with(PLAIN).tube(&[([x + e * ww * 0.48, c[1] + h * y, c[2] + 0.075], 0.036), ([x - e * ww * 0.20, c[1] + h * y, c[2] + 0.075], 0.026), ([x - e * ww * 0.34, c[1] + h * y + 0.015, c[2] + 0.075], 0.004)], 5, iron(), 0., 1); }
        if leaves == 1 || k == 1 { let p: Vec<(V3, f32)> = (0..=8).map(|q| { let a = q as f32 / 8.0 * TAU; ([x + if leaves == 1 { ww * 0.36 } else { -ww * 0.36 } + a.sin() * 0.055, c[1] + h * 0.46 + a.cos() * 0.055, c[2] + 0.085], 0.010) }).collect(); m.tube(&p, 4, mul(iron(), 1.2), 0., 1); }
    }
    m.mat = was;
}
/// Vine: a twisted stem and leaves massed along a path. LODs 0 and 1 keep the same mass.
fn vine(m: &mut Mesh, path: &[V3], out: V3, r: f32, n: usize, lod: u8, seed: u32) {
    if lod == 0 { let s: Vec<(V3, f32)> = path.iter().enumerate().map(|(k, p)| (add(*p, mul(out, 0.04 + 0.05 * hashf(k as i32, seed as i32, 522))), 0.045 * (1.0 - 0.75 * k as f32 / path.len() as f32))).collect(); kit::limb(m, &s, 6, hex(0x54402f), 0.15, BARK, 0.6, seed); }
    kit::creeper(m, path, out, r * [1.0, 1.35, 2.0][lod as usize], [n, n / 4, (n / 14).max(2)][lod as usize], seed);
}
/// Hollyhocks and herbs against a wall.
fn border(m: &mut Mesh, x0: f32, x1: f32, z: f32, lod: u8, seed: u32) {
    let n = ((x1 - x0) / 0.55) as usize;
    let bl = [hex(0xa84a4e), hex(0xd8c9a0), hex(0x8f6a9a), hex(0xc27a5a)];
    for k in 0..n { let j = hashf(k as i32, seed as i32, 523); let x = mix(x0, x1, (k as f32 + 0.3 + 0.4 * j) / n as f32); if lod == 2 && k % 3 > 0 { continue; } kit::posy(m, [x, 0.08, z + 0.1 * j], [0.34, 0.30 + 0.35 * j, 0.28], if j > 0.6 { 12 } else { 9 }, (j > 0.35).then(|| bl[(j * 77.0) as usize % 4]), lod, seed + k as u32); }
}

struct Wall { a: V3, u: V3, l: f32, h: f32, look: (u8, C3), wins: Vec<f32>, sill: f32, ww: f32, wh: f32, shut: bool, main: bool }
fn wall(a: V3, u: V3, l: f32, h: f32, look: (u8, C3), wins: &[f32]) -> Wall { Wall { a, u, l, h, look, wins: wins.to_vec(), sill: 1.05, ww: 1.1, wh: 1.2, shut: false, main: false } }
const R: V3 = [1., 0., 0.];
const L: V3 = [-1., 0., 0.];
const F: V3 = [0., 0., 1.];
const B: V3 = [0., 0., -1.];

/// Four walls of a body between (x0, z0) and (x1, z1): front, right, left, back; window middles measured along each.
fn body(x0: f32, x1: f32, z0: f32, z1: f32, y: f32, h: f32, look: (u8, C3), wins: [&[f32]; 4]) -> Vec<Wall> {
    let mut v = vec![wall([x0, y, z1], R, x1 - x0, h, look, wins[0]), wall([x1, y, z1], B, z1 - z0, h, look, wins[1]), wall([x0, y, z0], F, z1 - z0, h, look, wins[2]), wall([x1, y, z0], L, x1 - x0, h, look, wins[3])];
    v[0].main = true;
    v
}
/// Ground floor walls that the open houses cut real holes into.
fn ground(i: usize) -> Vec<Wall> {
    let (w, d, h, _) = DIM[i];
    let (x, z) = (w * 0.5, d * 0.5);
    let rock = (STONES, mul(stone(), 1.02));
    match i {
        0 => { let mut v = body(-x, x, -z, z, 0., h, rock, [&[1.6, 7.6], &[2.0], &[], &[]]); v[0].shut = true; v }
        1 => {
            let mut v = body(-x, x, -z, 1.7, 0., 3.0, rock, [&[1.6], &[2.2], &[1.8, 4.6], &[]]);
            let mut q = body(0.8, 5.2, 0.0, 3.9, 0., 2.85, rock, [&[2.2], &[1.6], &[], &[]]);
            q.truncate(3);
            v.extend(q);
            v
        }
        2 => body(-x, x, -z, z, 0., 2.95, rock, [&[5.9], &[], &[2.0, 5.2], &[]]),
        3 => { let mut v = body(-x, x, -z, z, 0., h, (PLASTER, lime()), [&[6.3, 11.6], &[3.3], &[], &[]]); v[0].shut = true; v[0].ww = 1.0; v[0].wh = 1.0; v }
        4 => body(-x, x, -z, z, 0., 1.25, rock, [&[], &[], &[], &[]]),
        _ => { let mut v = body(-x, x, -z, z, 0., h, rock, [&[1.6], &[2.4, 5.6], &[], &[]]); v[0].shut = true; v }
    }
}

/// All that is seen from outside, except the ground floor walls of the near version of an open house.
fn outside(i: usize, lod: u8) -> Mesh {
    let (w, d, h, rh) = DIM[i];
    let (x, z) = (w * 0.5, d * 0.5);
    let sd = 1200 + i as u32 * 100;
    let dx = DOOR[i];
    let mut m = Mesh::default();
    let clay = (CLAY, tile(i));
    let rock = (STONES, mul(stone(), 1.0));
    let white = (PLASTER, lime());
    let t = timber();
    let l1 = lod.max(1);
    // foundation
    if i == 1 { m.with(STONES).cube([0., -5.0, -1.4], [w + 0.28, 5.0 + FLOOR * 0.7, 6.4], mul(stone(), 0.78)); m.cube([3.0, -5.0, 1.95], [4.65, 5.0 + FLOOR * 0.7, 4.2], mul(stone(), 0.78)); }
    else { m.with(STONES).cube([0., -5.0, 0.], [w + 0.28, 5.0 + FLOOR * 0.7, d + 0.28], mul(stone(), 0.78)); }
    // walls and windows of closed or distant ground floors
    for (n, q) in ground(i).iter().enumerate() {
        let hole = lod == 0 && open(i);
        if !hole { m.mat = q.look.0; kit::panel(&mut m, q.a, q.u, q.l, q.h, q.look.1, 0.26, 0.20, lod); for (k, c) in q.wins.iter().enumerate() { kit::window(&mut m, add(add(q.a, mul(q.u, *c)), [0., q.sill, 0.]), q.u, q.ww, q.wh, 0., q.shut, if q.main || n < 2 { lod } else { l1 }, sd + (n * 7 + k) as u32); } }
    }
    let zd = if i == 1 { 1.7 } else { z };
    if i != 4 {
        kit::doorway(&mut m, [dx, 0., zd], DW, DH, if i == 5 || i == 2 { 0.42 } else { 0.0 }, i == 2 || i == 5, lod, sd);
        if lod < 2 { m.mat = ROCK; kit::block(&mut m, Xf::at([dx, -1.0, zd + 0.5]), [1.9, 1.0 + FLOOR * 0.6, 1.0], 0.08, 0.03, mul(stone(), 1.02), lod, sd + 1); }
        if !open(i) || lod > 0 { gate(&mut m, [dx, FLOOR * 0.5, zd], DW, DH - 0.06, lod, sd + 2); }
    }
    match i {
        0 => {
            roof_x(&mut m, 0., 0., x, z, h, rh, [0.0, 0.0], 0.20, clay, rock, lod, sd, |r, q| if lod < 2 || true { r.dormer(q, -1.0, 2.6, 1.5, 0.95, 0.66, lod, sd + 4) });
            porch(&mut m, -x + 0.15, 1.35, z + 0.02, 2.66, 2.15, 0.52, 3, clay, lod, sd + 5);
            stack(&mut m, [x, 0., -0.3], R, 2.0, 0.85, 2.7, h + rh + 0.9, mul(stone(), 0.98), lod, sd + 7);
            for sx in [1.0f32, -1.0] { kit::quoins(&mut m, [sx * x, 0., z], sx, 1.0, h - 0.1, mul(stone(), 1.05), lod, sd + 8 + (sx > 0.0) as u32); kit::quoins(&mut m, [sx * x, 0., -z], sx, -1.0, h - 0.1, stone(), l1, sd + 11); }
            // vine up the corner post, over the edge of the porch
            let zp = z + 1.95;
            vine(&mut m, &[[-x + 0.42, 0., zp + 0.1], [-x + 0.36, 1.1, zp + 0.1], [-x + 0.5, 2.05, zp + 0.12], [-x + 1.9, 2.32, zp + 0.18], [-x + 3.4, 2.28, zp + 0.2]], F, 0.46, 60, lod, sd + 12);
            vine(&mut m, &[[-x, 0., z - 1.2], [-x, 1.6, z - 1.5], [-x - 0.02, 3.2, z - 2.2], [-x - 0.03, 4.4, z - 2.6]], L, 0.8, 46, lod, sd + 13);
            if lod < 2 { border(&mut m, 2.6, x - 0.2, z + 0.42, lod, sd + 14); }
            if lod == 0 { kit::plinth(&mut m, [1.4, 0., z], R, x - 1.4, 0.42, mul(stone(), 0.9), 0, sd + 15); }
            for f in [-1.0f32, 1.0] { kit::window(&mut m, [f * x, h + rh * 0.16, 0.], [0., 0., -f], 0.7, 0.85, 0.0, false, l1, sd + 16); }
        }
        1 => {
            let zc = (1.7 - z) * 0.5;
            let hd = (1.7 + z) * 0.5;
            roof_x(&mut m, 0., zc, x, hd, 3.0, 4.3, [0.0, 0.34], 0.20, clay, rock, lod, sd, |r, q| { r.dormer(q, -1.0, -3.2, 1.35, 0.95, 0.64, lod, sd + 4); });
            // the wing: a timber floor jettied over its stone foot
            let (a, b, zf) = (0.55f32, 5.45f32, 4.45f32);
            let l = b - a;
            m.with(PLANKS).quad([a, 2.85, 0.2], [b, 2.85, 0.2], [b, 2.85, zf], [a, 2.85, zf], mul(wood(), 0.42), G0);
            for (k, (o, u, len, wins)) in [([a, 2.85, zf], R, l, vec![l * 0.28, l * 0.72]), ([b, 2.85, zf], B, zf + 1.0, vec![1.7]), ([a, 2.85, -0.4], F, zf + 0.4, vec![3.4])].into_iter().enumerate() {
                m.mat = PLASTER;
                kit::panel(&mut m, o, u, len, 2.55, plaster(), 0.0, 0.28, lod);
                kit::framing(&mut m, o, u, len, 2.55, &wins, 0.95, if k == 0 { 2 } else { 1 }, if k == 0 { lod } else { l1 }, sd + 20 + k as u32);
                for c in &wins { kit::window(&mut m, add(add(o, mul(u, *c)), [0., 0.92, 0.]), u, 0.95, 1.2, 0., false, if k == 0 { lod } else { l1 }, sd + 24 + k as u32); }
            }
            if lod == 0 { for k in 0..5 { kit::corbel(&mut m, [mix(1.0, 5.0, k as f32 / 4.0), 2.85, 3.9], F, 0.22, 0.60, 0.46, ROCK, stone()); } }
            roof_z(&mut m, (a + b) * 0.5, (zf - 1.6) * 0.5, l * 0.5, (zf + 1.6) * 0.5, h, rh, [0.0; 2], 0.12, clay, (PLASTER, plaster()), lod, sd + 1, |r, q| {
                if lod < 2 { let (y1, zz) = (h + rh * 0.48, r.z); let c = r.half(y1, zz); kit::beam(q, [-c, y1, zz], [c, y1, zz], F, 0.18, 0.08, t, lod, sd + 30); kit::beam(q, [0., y1, zz], [0., h + rh - 0.3, zz], F, 0.17, 0.07, t, lod, sd + 31); for e in [-1.0f32, 1.0] { kit::beam(q, [e * c * 1.5, h + 0.1, zz], [e * c * 0.5, y1, zz], F, 0.16, 0.06, t, lod, sd + 32); } }
                kit::window(q, [0., h + rh * 0.11, r.z], R, 0.8, 0.95, 0.0, false, lod, sd + 33);
            });
            kit::chimney(&mut m, -2.0, zc - 0.5, 5.6, 8.9, 1.05, STONES, mul(stone(), 0.95), lod, sd + 40);
            for (cx, cz, sx, sz) in [(-x, 1.7f32, -1.0f32, 1.0f32), (5.2, 3.9, 1.0, 1.0), (0.8, 3.9, -1.0, 1.0)] { kit::quoins(&mut m, [cx, 0., cz], sx, sz, 2.75, mul(stone(), 1.05), lod, sd + 41 + (cx * 3.0) as i32 as u32 % 50); }
            // little roof over the door in the nook
            if lod < 2 { lean(&mut m, [-2.75, 2.92, 1.72], R, 2.5, 1.0, 0.42, clay, lod, sd + 44); for q in [-2.55f32, -0.42] { brace(&mut m, [q, 1.95, 1.74], [q, 2.50, 2.5], 0.12, t, sd + 45); } }
            vine(&mut m, &[[-x + 0.5, 0., 1.72], [-x + 0.9, 1.4, 1.72], [-x + 0.7, 2.7, 1.8], [-x + 1.6, 3.1, 2.1]], F, 0.72, 40, lod, sd + 46);
            if lod < 2 { border(&mut m, 1.0, 5.0, 4.15, lod, sd + 47); }
            if lod == 0 { kit::plinth(&mut m, [-x, 0., 1.7], R, x - 2.6, 0.42, mul(stone(), 0.9), 0, sd + 48); kit::plinth(&mut m, [0.8, 0., 3.9], R, 4.4, 0.42, mul(stone(), 0.9), 0, sd + 49); woodpile(&mut m, [-3.9, 0., 2.25], 1.7, 0.9, sd); }
        }
        2 => {
            // plaster floor under a deep eave, gallery and outer stair
            for (k, q) in body(-x, x, -z, z, 2.95, h - 2.95, white, [&[2.4, 5.7], &[1.2], &[2.0, 5.2], &[]]).iter().enumerate() {
                m.mat = PLASTER;
                kit::panel(&mut m, q.a, q.u, q.l, q.h, q.look.1, 0.05, 0.30, lod);
                kit::framing(&mut m, q.a, q.u, q.l, q.h, &q.wins, 0.95, if k == 0 { 1 } else { 0 }, if k == 0 { lod } else { l1 }, sd + 20 + k as u32);
                for (n, c) in q.wins.iter().enumerate() { if k == 0 && n == 0 { kit::doorway(&mut m, [q.a[0] + *c, 2.98, z], 1.0, 2.05, 0.0, false, lod, sd + 26); if lod < 2 { gate(&mut m, [q.a[0] + *c, 2.98, z], 1.0, 2.0, lod, sd + 27); } continue; } kit::window(&mut m, add(add(q.a, mul(q.u, *c)), [0., 0.92, 0.]), q.u, 0.95, 1.2, 0., k == 0, if k == 0 { lod } else { l1 }, sd + 28 + k as u32); }
            }
            roof_x(&mut m, 0., 0., x, z, h, rh, [0.30, 0.0], 0.18, clay, white, lod, sd, |_, _| {});
            // the front slope runs on over the gallery
            lean(&mut m, [-x - 0.35, h - 0.02, z + 0.35], R, w + 1.9, 1.25, 0.42, clay, lod, sd + 5);
            kit::gallery(&mut m, -x + 0.05, x + 1.35, 2.98, z, 1.25, lod, sd + 30);
            // stair up the right side
            let n = 14;
            m.mat = ROCK;
            for k in 0..n { let y = 2.90 * (k + 1) as f32 / n as f32; let zz = -2.9 + 6.0 * (k as f32 + 0.5) / n as f32; if lod == 2 { if k == n - 1 { let c = mul(stone(), 0.9); m.mat = STONES; m.quad([x + 1.25, -0.6, -3.0], [x + 1.25, -0.6, 3.1], [x + 1.25, 2.9, 3.1], [x + 1.25, 0.2, -3.0], c, G0); m.quad([x, 0.2, -3.0], [x, 2.9, 3.1], [x + 1.25, 2.9, 3.1], [x + 1.25, 0.2, -3.0], c, G0); } continue; } kit::block(&mut m, Xf::at([x + 0.62, if lod == 0 { y - 0.22 } else { -0.6 }, zz]), [1.30, if lod == 0 { 0.22 } else { y + 0.6 }, 0.47], 0.045, 0.012, mul(stone(), 0.92 + 0.14 * hashf(k, 3, 524)), lod, sd + 60 + k as u32); }
            if lod == 0 { m.mat = STONES; for k in 0..n { let y = 2.90 * k as f32 / n as f32; let zz = -2.9 + 6.0 * (k as f32 + 0.5) / n as f32; m.cube([x + 0.60, -0.8, zz], [1.18, y + 0.8, 0.43], mul(stone(), 0.82)); } }
            if lod < 2 { for k in 0..4 { let q = k as f32 / 3.0; let (y, zz) = (0.25 + 2.65 * q, -2.6 + 5.4 * q); kit::post(&mut m, [x + 1.18, y, zz], [x + 1.18, y + 0.95, zz], 0.09, 0.09, wood(), lod, sd + 80 + k as u32); } kit::post(&mut m, [x + 1.18, 1.16, -2.7], [x + 1.18, 3.86, 2.95], 0.08, 0.10, wood(), l1, sd + 85); }
            kit::chimney(&mut m, -1.4, -1.2, h + 1.6, h + rh + 0.9, 1.0, STONES, mul(stone(), 0.95), lod, sd + 40);
            for sx in [1.0f32, -1.0] { kit::quoins(&mut m, [sx * x, 0., z], sx, 1.0, 2.8, mul(stone(), 1.05), lod, sd + 41 + (sx > 0.0) as u32); }
            if lod == 0 { kit::laundry(&mut m, [-0.5, 4.85, z + 1.12], [x + 0.9, 4.88, z + 1.12], 5, 0, sd + 3); for (a, b) in [(-x, dx - 1.0), (dx + 1.0, x)] { kit::plinth(&mut m, [a, 0., z], R, b - a, 0.42, mul(stone(), 0.9), 0, sd + 48); } kit::bare(&mut m, [x - 0.9, 3.5, z], R, 0.7, 0.6, 0, sd + 9); }
            vine(&mut m, &[[-x + 0.4, 0., z + 0.05], [-x + 0.2, 1.4, z + 0.1], [-x + 0.3, 2.7, z + 0.9], [-x + 0.3, 4.0, z + 1.3]], F, 0.62, 46, lod, sd + 46);
        }
        3 => {
            roof_x(&mut m, 0., 0., x, z, h, rh, [0.42, 0.42], 0.24, clay, white, lod, sd, |r, q| { for (n, a) in [-0.6f32, 4.0].into_iter().enumerate() { r.dormer(q, -1.0, a, 1.3, 0.80, 0.68, lod, sd + 4 + n as u32); } });
            // the byre end is boarded over its stone footing
            m.with(PLANKS);
            kit::panel(&mut m, [-x - 0.03, 0.75, z + 0.03], R, 5.0, h - 0.75, mul(wood(), 1.25), 0.0, 0.25, lod);
            kit::panel(&mut m, [-x - 0.03, 0.75, -z], F, d + 0.03, h - 0.75, mul(wood(), 1.2), 0.0, 0.25, lod);
            for q in [-x, -x + 1.35, -x + 3.75, -x + 4.97] { kit::beam(&mut m, [q, 0.0, z + 0.04], [q, h, z + 0.04], F, 0.24, 0.10, t, lod, sd + 20); }
            kit::beam(&mut m, [-x - 0.05, 0.78, z + 0.04], [-x + 1.35, 0.78, z + 0.04], F, 0.18, 0.12, t, lod, sd + 21); kit::beam(&mut m, [-x + 3.75, 0.78, z + 0.04], [-x + 5.0, 0.78, z + 0.04], F, 0.18, 0.12, t, lod, sd + 22);
            gate(&mut m, [-x + 2.55, 0.05, z + 0.05], 2.2, 2.35, lod, sd + 23);
            kit::beam(&mut m, [-x + 1.2, 2.48, z + 0.05], [-x + 3.9, 2.48, z + 0.05], F, 0.24, 0.16, t, lod, sd + 24);
            if lod == 0 { kit::plinth(&mut m, [-x, 0., z + 0.03], R, 1.3, 0.75, mul(stone(), 0.9), 0, sd + 25); kit::plinth(&mut m, [-x + 5.1, 0., z], R, 2.7, 0.55, mul(stone(), 0.92), 0, sd + 26); kit::plinth(&mut m, [dx + 1.0, 0., z], R, x - dx - 1.0, 0.55, mul(stone(), 0.92), 0, sd + 27); kit::plinth(&mut m, [x, 0., z], B, d, 0.55, mul(stone(), 0.9), 0, sd + 28); kit::bare(&mut m, [x, 0.95, -0.4], B, 1.0, 0.7, 0, sd + 29); }
            kit::chimney(&mut m, 1.0, -0.4, h + 2.6, h + rh + 1.0, 1.1, STONES, mul(stone(), 0.95), lod, sd + 40);
            if lod < 2 { lean(&mut m, [dx - 1.3, 2.62, z + 0.05], R, 2.6, 1.15, 0.40, clay, lod, sd + 44); for q in [dx - 1.08, dx + 1.08] { brace(&mut m, [q, 1.55, z + 0.05], [q, 2.18, z + 0.95], 0.12, t, sd + 45); } border(&mut m, 3.6, x - 0.1, z + 0.45, lod, sd + 47); }
            vine(&mut m, &[[x - 0.5, 0., z + 0.02], [x - 0.8, 1.3, z + 0.03], [x - 0.4, 2.4, z + 0.2], [x - 1.6, 2.65, z + 0.55]], F, 0.6, 40, lod, sd + 46);
        }
        4 => {
            // thatched barn: stone foot, weathered boards between posts, tall doors under a hoist beam
            for (k, q) in body(-x, x, -z, z, 1.2, h - 1.2, (PLANKS, mul(wood(), 1.35)), [&[], &[], &[], &[]]).iter().enumerate() {
                m.mat = PLANKS;
                kit::panel(&mut m, q.a, q.u, q.l, q.h, q.look.1, 0.0, 0.3, lod);
                let n = if k == 0 || k == 3 { 2 } else { 4 };
                for j in 0..=n { let p = add(q.a, mul(q.u, mix(0.14, q.l - 0.14, j as f32 / n as f32))); if n == 2 && j == 1 { continue; } kit::beam(&mut m, p, add(p, [0., q.h, 0.]), cross(q.u, UP), 0.26, 0.10, t, if k < 2 { lod } else { l1 }, sd + (k * 9 + j) as u32); }
                kit::beam(&mut m, add(q.a, [0., 0.05, 0.]), add(add(q.a, mul(q.u, q.l)), [0., 0.05, 0.]), cross(q.u, UP), 0.22, 0.12, t, if k < 2 { lod } else { l1 }, sd + k as u32);
            }
            roof_z(&mut m, 0., 0., x, z, h, rh, [0.30, 0.42], 0.22, (STRAW, straw()), (PLANKS, mul(wood(), 1.25)), lod, sd, |r, q| {
                let zz = r.z;
                if lod < 2 { let y1 = h + 1.5; let c = r.half(y1, zz); kit::beam(q, [-c, y1, zz], [c, y1, zz], F, 0.22, 0.09, t, lod, sd + 30); kit::beam(q, [-x + 0.1, h, zz], [x - 0.1, h, zz], F, 0.26, 0.12, t, lod, sd + 31); for e in [-1.0f32, 1.0] { kit::beam(q, [e * 3.2, h + 0.1, zz], [e * 1.1, y1, zz], F, 0.18, 0.07, t, lod, sd + 32); } }
                m_hatch(q, [0., h + 1.62, zz], lod, sd);
            });
            gate(&mut m, [0., 0.05, z + 0.06], 3.3, 3.25, lod, sd + 23);
            for e in [-1.0f32, 1.0] { kit::beam(&mut m, [e * 1.78, 0., z + 0.05], [e * 1.78, 3.4, z + 0.05], F, 0.28, 0.16, t, lod, sd + 24); }
            kit::beam(&mut m, [-1.95, 3.40, z + 0.05], [1.95, 3.40, z + 0.05], F, 0.30, 0.20, t, lod, sd + 25);
            if lod < 2 { kit::post(&mut m, [0., h + 2.95, z - 0.4], [0., h + 3.0, z + 1.3], 0.2, 0.22, t, lod, sd + 26); }
            if lod == 0 { m.with(PLAIN).tube(&[([0., h + 2.85, z + 1.15], 0.014), ([0.02, h + 0.9, z + 1.15], 0.014)], 4, hex(0x9c8560), 0., 1); m.blob([0.02, h + 0.82, z + 1.15], [0.06, 0.10, 0.04], 6, iron(), 0., 1); for (a, b) in [(-x, -1.95f32), (1.95, x)] { kit::plinth(&mut m, [a, 0., z], R, b - a, 1.0, mul(stone(), 0.9), 0, sd + 27 + (a > 0.0) as u32); } for k in 0..16 { let j = |q| hashf(k, q, 525); wisp(&mut m, [-3.6 + 2.6 * j(1), 0.0, z + 0.35 + 0.8 * j(2)], norm([j(3) - 0.5, 1.0, j(4) - 0.3]), 0.4 + 0.3 * j(5), mul(hex(0xa88f4e), 0.5 + 0.3 * j(6)), k as u32); } }
        }
        _ => {
            // gable to the street, jettied a hand's breadth; the roof sweeps down over a shed on the left
            roof_z(&mut m, 0., 0.15, x, z + 0.15, h, rh, [0.0, 0.36], 0.17, clay, white, lod, sd, |r, q| {
                let zz = r.z;
                let y1 = h + rh * 0.46;
                let c = r.half(y1, zz);
                kit::beam(q, [-x - 0.05, h + 0.02, zz], [x + 0.05, h + 0.02, zz], F, 0.28, 0.14, t, lod, sd + 29);
                kit::beam(q, [-c, y1, zz], [c, y1, zz], F, 0.18, 0.08, t, lod, sd + 30);
                if lod < 2 { kit::beam(q, [0., y1, zz], [0., h + rh - 0.3, zz], F, 0.17, 0.07, t, lod, sd + 31); for e in [-1.0f32, 1.0] { kit::beam(q, [e * 0.72, h + 0.1, zz], [e * 0.72, y1, zz], F, 0.16, 0.07, t, lod, sd + 32); kit::beam(q, [e * 2.7, h + 0.1, zz], [e * 1.7, y1, zz], F, 0.16, 0.06, t, lod, sd + 34); } }
                kit::window(q, [0., h + rh * 0.13, zz], R, 0.95, 1.05, 0.0, lod < 2, lod, sd + 33);
                r.dormer(q, 1.0, -0.6, 1.35, 0.95, 0.62, lod, sd + 35);
            });
            if lod == 0 { for k in 0..5 { kit::corbel(&mut m, [mix(-x + 0.3, x - 0.3, k as f32 / 4.0), h - 0.02, z], F, 0.24, 0.36, 0.42, ROCK, stone()); } }
            let zs = 5.6;
            lean(&mut m, [-x + 0.1, h - 0.12, -z + 0.3], F, zs, 2.55, 0.95, clay, lod, sd + 5);
            let xs = -x - 2.15;
            m.mat = PLANKS;
            for (o, u, l) in [([xs, 0., -z + 0.4], F, zs - 0.2), ([xs, 0., -z + 0.2 + zs], R, 2.15), ([-x, 0., -z + 0.4], L, 2.15)] { kit::panel(&mut m, o, u, l, 2.05, mul(wood(), 1.3), 0.25, 0.2, lod); }
            if lod < 2 { for q in [0.4f32, 2.1, 3.9, 5.7] { kit::beam(&mut m, [xs, 0., -z + q], [xs, 2.0, -z + q], L, 0.2, 0.1, t, l1, sd + 36); } gate(&mut m, [xs + 1.05, 0.02, -z + 0.2 + zs], 1.0, 1.9, lod, sd + 37); }
            kit::chimney(&mut m, 1.3, -1.6, h + 2.4, h + rh + 0.9, 1.0, STONES, mul(stone(), 0.95), lod, sd + 40);
            for sx in [1.0f32, -1.0] { kit::quoins(&mut m, [sx * x, 0., z], sx, 1.0, h - 0.15, mul(stone(), 1.05), lod, sd + 41 + (sx > 0.0) as u32); }
            if lod == 0 { for (a, b) in [(-x, dx - 1.0), (dx + 1.0, x)] { kit::plinth(&mut m, [a, 0., z], R, b - a, 0.42, mul(stone(), 0.9), 0, sd + 48); } woodpile(&mut m, [-x - 1.0, 0., z - 1.9], 1.7, 1.1, sd); }
            vine(&mut m, &[[x - 0.35, 0., z + 0.02], [x - 0.6, 1.5, z + 0.03], [x - 0.3, 2.8, z + 0.3], [x - 0.9, 3.9, z + 0.45]], F, 0.62, 46, lod, sd + 46);
        }
    }
    if lod < 2 && i != 4 { m.with(PLAIN); post_lantern(&mut m, [dx + if i == 1 { -1.05 } else { 1.05 }, 2.02, zd], lod); }
    m
}
/// Loft hatch with its door ajar and hay behind.
fn m_hatch(q: &mut Mesh, p: V3, lod: u8, sd: u32) {
    let was = q.mat;
    q.mat = PLAIN;
    let i = q.pos.len() as u32;
    for (x, y) in [(-0.7f32, 0.0f32), (0.7, 0.0), (0.7, 1.3), (-0.7, 1.3)] { q.v(add(p, [x, y, 0.03]), F, [0.; 2], G0, hex(0x2a2018)); }
    face(q, i, i + 1, i + 2); face(q, i, i + 2, i + 3);
    if lod == 0 { for e in [-1.0f32, 1.0] { kit::beam(q, add(p, [e * 0.78, -0.05, 0.]), add(p, [e * 0.78, 1.4, 0.]), F, 0.16, 0.10, timber(), 0, sd + 50); } kit::beam(q, add(p, [-0.9, 1.36, 0.]), add(p, [0.9, 1.36, 0.]), F, 0.16, 0.12, timber(), 0, sd + 51); for k in 0..9 { let j = |a| hashf(k, a, 526); wisp(q, add(p, [-0.5 + 1.0 * j(1), 0.0, 0.0]), norm([j(2) - 0.5, 0.4 - j(3), 0.9]), 0.42, mul(hex(0xa88f4e), 0.7 + 0.3 * j(4)), k as u32); } }
    q.mat = was;
}
/// Lantern on a forged bracket.
fn post_lantern(m: &mut Mesh, p: V3, lod: u8) {
    if lod == 0 { m.tube(&[(add(p, [0., 0.62, 0.]), 0.018), (add(p, [0., 0.66, 0.26]), 0.016), (add(p, [0., 0.55, 0.40]), 0.014)], 5, iron(), 0., 1); }
    town::lantern_box(m, add(p, [0., 0.02, 0.38]));
}

/// Surface and colour that most of a roof shows.
pub fn roof(i: usize) -> (u8, C3) {
    let m = outside(i, 2);
    let mut most = (0.0f32, CLAY, [0.0f32; 3]);
    for k in [CLAY, SLATE, STRAW] {
        let (mut all, mut c) = (0.0f32, [0.0f32; 3]);
        for t in m.idx.chunks(3).map(|t| [t[0] as usize, t[1] as usize, t[2] as usize]).filter(|t| ((1.0 - m.col[t[0]][3]) * 25.0).round() as u8 == k) {
            let n = cross(sub(m.pos[t[1]], m.pos[t[0]]), sub(m.pos[t[2]], m.pos[t[0]]));
            let a = dot(n, n).sqrt();
            all += a;
            for q in 0..3 { c[q] += a * t.iter().map(|i| m.col[*i][q]).sum::<f32>() / 3.0; }
        }
        if all > most.0 { most = (all, k, mul(c, 1.0 / all)); }
    }
    (most.1, most.2)
}
/// A whole house: shells at three distances, room, collision.
pub fn house(i: usize) -> House {
    let (w, d, h, rh) = DIM[i];
    let (x, z) = (w * 0.5, d * 0.5);
    let dx = DOOR[i];
    let sd = 1200 + i as u32 * 100;
    let mut m = outside(i, 0);
    let mut room = Mesh::default();
    let mut bx: Vec<Bx> = vec![];
    let boxed = |c: V3, s: V3| Bx::span([c[0] - s[0] * 0.5, c[1], c[2] - s[2] * 0.5], [c[0] + s[0] * 0.5, c[1] + s[1], c[2] + s[2] * 0.5]);
    match i {
        0 => for q in [-x + 0.45, (-x + 1.5) * 0.5, 1.05] { bx.push(boxed([q, 0., z + 1.89], [0.24, 2.0, 0.24])); },
        2 => {
            for k in 0..14 { let y = 2.90 * (k + 1) as f32 / 14.0; bx.push(Bx::span([x, -1.0, -2.9 + 6.0 * k as f32 / 14.0], [x + 1.25, y, -2.9 + 6.0 * (k + 1) as f32 / 14.0])); }
            bx.push(Bx::span([-x, 2.78, z], [x + 1.35, 2.98, z + 1.25])); bx.push(Bx::span([x, 2.78, 3.1], [x + 1.35, 2.98, z + 0.1]));
            bx.push(Bx::span([-x, 2.98, z + 1.14], [x + 1.35, 3.95, z + 1.25])); bx.push(Bx::span([x + 1.25, 2.98, 2.9], [x + 1.35, 3.95, z + 1.25])); bx.push(Bx::span([-x, 2.98, z], [-x + 0.1, 3.95, z + 1.25]));
            for k in 0..6 { let t = k as f32 / 6.0; bx.push(Bx::span([x + 1.14, 2.9 * t, -2.9 + 6.0 * t], [x + 1.25, 2.9 * t + 1.25, -1.9 + 6.0 * t])); }
        }
        5 => bx.push(Bx::span([-x - 2.2, -1.0, -z + 0.3], [-x, 2.4, -z + 5.9])),
        _ => {}
    }
    bx.push(Bx::span([dx - 0.95, -2.0, z], [dx + 0.95, FLOOR * 0.6, z + 1.0]));
    let far = outside(i, 1);
    let dot = outside(i, 2);
    let mut lamps = [[0., 1., 0., 1.]; 2];
    if !open(i) {
        if i == 1 { bx.push(Bx::span([-x, -3., -z], [x, 3.0, 1.7])); bx.push(Bx::span([0.8, -3., 0.], [5.2, h, 3.9])); bx.push(Bx::span([dx - 0.95, -2.0, 1.7], [dx + 0.95, FLOOR * 0.6, 2.7])); } else { bx.push(Bx::span([-x, -3.0, -z], [x, h, z])); }
        for k in 0..3 { let t = (k as f32 + 1.0) / 4.0; if across(i) { bx.push(Bx::span([-x, h, -z * (1.0 - t)], [x, h + rh * t, z * (1.0 - t)])); } else { bx.push(Bx::span([-x * (1.0 - t), h, -z], [x * (1.0 - t), h + rh * t, z])); } }
        room.tri_flat([0.; 3], [0.; 3], [0.; 3], [0.; 3]);
    } else {
        let tall = h > 4.0;
        let ceil = if tall { 2.95 } else { h };
        let walls = ground(i);
        {
            let mut s = Shell { look: walls[0].look, seed: sd, shut: false, out: &mut m, inn: &mut room, bx: &mut bx };
            for (n, q) in walls.iter().enumerate() {
                let mut holes: Vec<Hole> = q.wins.iter().map(|c| (c - q.ww * 0.5, c + q.ww * 0.5, q.sill, q.sill + q.wh)).collect();
                if n == 0 { holes.push((dx + x - DW * 0.5, dx + x + DW * 0.5, 0.0, DH)); }
                s.shut = q.shut;
                s.wall(q.a, q.u, q.l, q.h, &holes, ceil);
            }
        }
        // the door swings inwards
        let mut leaf = Mesh::default();
        gate(&mut leaf, [DW * 0.5, 0.0, 0.0], DW - 0.05, DH - 0.14, 0, sd + 2);
        leaf.with(PLANKS).cube([DW * 0.5, 0.05, -0.02], [DW - 0.05, DH - 0.20, 0.04], mul(wood(), 0.8));
        m.add(&leaf, Xf::yaw([dx - DW * 0.5 + 0.04, FLOOR * 0.6, z - town::WALL], 1.62, [1.; 3]));
        lamps = interior::fit(i, &mut room, &mut bx, across(i));
    }
    // by the walls: a bench, a tub, stores
    match i {
        0 => { town::bench(&mut m, &mut bx, [-3.1, 0., z + 0.45], 0.0); town::barrel(&mut m, &mut bx, [1.0, 0., z + 0.45], 0.9); bucket(&mut m, [1.75, 0., z + 0.55], 1.0, false, 0); }
        1 => { town::barrel(&mut m, &mut bx, [0.25, 0., 2.2], 0.95); basket(&mut m, Xf::at([-0.45, 0., 2.95]), 0.25, 0.30, 5, hex(0x8a6a3e)); }
        2 => { town::bench(&mut m, &mut bx, [1.9, 0., z + 0.45], 0.0); sack(&mut m, frame([0.6, 0., z + 0.45], 0.4), 0.95, 0, 1); town::barrel(&mut m, &mut bx, [3.4, 0., z + 0.5], 0.9); }
        3 => { town::bench(&mut m, &mut bx, [0.2, 0., z + 0.45], 0.0); bucket(&mut m, [-0.9, 0., z + 0.4], 1.1, true, 0); }
        4 => { town::barrel(&mut m, &mut bx, [2.8, 0., z + 0.55], 1.0); wheel(&mut m, [0., 0., 0.], 0.0, 0, 2, 0); let mut q = Mesh::default(); wheel(&mut q, [0.; 3], 0.62, 10, 0, 4); m.add(&q, Xf { x: norm([0.0, 0.26, 1.0]), y: norm([0., 1., -0.26]), z: [-1., 0., 0.], o: [3.55, 0.60, z + 0.26] }); }
        _ => { town::barrel(&mut m, &mut bx, [-0.6, 0., z + 0.5], 0.9); town::pot(&mut m, [2.35, 0., z + 0.55], 1.0, 4); }
    }
    House { dot, far, near: m, room, boxes: bx, lamps }
}

/// Split logs stacked against a wall that faces +Z.
fn woodpile(m: &mut Mesh, c: V3, w: f32, h: f32, seed: u32) {
    let (nx, ny) = ((w / 0.17) as i32, (h / 0.15) as i32);
    for j in 0..ny { for i in 0..nx - j % 2 { let q = hashf(i, j, 527 + seed); let p = add(c, [-w * 0.5 + 0.17 * (i as f32 + 0.5 + 0.5 * (j % 2) as f32), 0.08 + 0.145 * j as f32, 0.0]); let r = 0.070 + 0.018 * q; let bark = mul(hex(0x5a4332), 0.8 + 0.4 * q); m.with(BARK).tube(&[(p, r), (add(p, [0., 0., 0.42 + 0.10 * q]), r)], 6, bark, 0.12, (i * 9 + j) as u32); m.with(PLAIN).tube(&[(add(p, [0., 0., 0.42 + 0.10 * q]), r * 0.93), (add(p, [0., 0., 0.43 + 0.10 * q]), r * 0.55), (add(p, [0., 0., 0.43 + 0.10 * q]), 0.004)], 6, mul(hex(0xb08a5c), 0.8 + 0.35 * q), 0.1, (i * 9 + j) as u32); } }
}
/// Curved bracket, hewn from a grown bend.
pub fn brace(m: &mut Mesh, a: V3, b: V3, w: f32, col: C3, seed: u32) {
    let c = add(mul(add(a, b), 0.5), mul([a[0] - b[0], b[1] - a[1], a[2] - b[2]], 0.13));
    for (p, q) in [(a, c), (c, b)] { kit::post(m, p, q, w, w * 0.9, col, 1, seed); }
}
