//! The galleon: hull, decks, cabin and standing rigging. Metres, waterline at y = 0, bow toward -Z.
use crate::kit::*;
use crate::mesh::*;
use crate::noise::*;
use crate::reg_litoral as sea;
use crate::town::{barrel, crate_};
use crate::walk::Bx;
use std::f32::consts::{PI, TAU};

const G0: [f32; 2] = [0.0, 0.0];
pub const BOW: f32 = -16.0;
pub const STERN: f32 = 15.5;
const KEEL: f32 = -2.5;
/// Heights of the three decks, and where the raised ones begin.
pub const MAIN: f32 = 2.2;
pub const FORE: f32 = 3.5;
pub const QUARTER: f32 = 4.75;
const FORE_Z: f32 = -9.4;
const QUARTER_Z: f32 = 7.0;
/// Wheel, and the spot where the helmsman stands.
pub const WHEEL: V3 = [0.0, QUARTER, 9.0];
pub const HELM: V3 = [0.0, QUARTER, 9.85];
pub const CAPSTAN: V3 = [0.0, FORE, -11.6];
/// z, height, foot
pub const MASTS: [(f32, f32, f32); 3] = [(-7.5, 22.0, MAIN), (1.5, 27.0, MAIN), (12.9, 17.5, QUARTER)];
/// Lamps that light the cabin: place, reach.
pub const LAMPS: [[f32; 4]; 2] = [[-0.95, 3.95, 9.6, 3.9], [-2.2, 3.2, 13.8, 2.4]];
/// Real lights of the night: stern lantern, cabin door, cabin. Place, range, energy.
pub const GLOW: [(V3, f32, f32); 3] = [([0.0, 8.7, 17.6], 16.0, 1.6), ([0.0, 4.2, 5.6], 9.0, 1.1), ([-0.95, 3.9, 9.6], 7.0, 0.8)];
/// Platforms of the fore and main tops: height, radius.
pub const TOPS: [(f32, f32); 2] = [(12.1, 0.95), (14.4, 1.15)];
/// Where the starboard anchor hangs; the other mirrors it.
pub const CATHEAD: V3 = [4.15, FORE + 1.32, -13.55];

fn tar() -> C3 { hex(0x332c2a) }
fn weed() -> C3 { hex(0x56643a) }
fn oak() -> C3 { hex(0x6e4a34) }
fn wale_wood() -> C3 { hex(0x4a3226) }
fn rail_wood() -> C3 { hex(0x8f6b49) }
fn deck_wood() -> C3 { hex(0xab9274) }
fn band() -> C3 { hex(0x344a4b) }
fn gold() -> C3 { hex(0xb98f45) }
fn iron() -> C3 { hex(0x454342) }
fn rope() -> C3 { hex(0x2e2722) }
fn hemp() -> C3 { hex(0xa98c62) }

/// Old gilding on everything added since vertex `b`: bright on ridges that face the sky, brown in the hollows, rubbed to the wood here and there.
fn gild(m: &mut Mesh, b: usize) {
    for k in b..m.pos.len() {
        let (p, n) = (m.pos[k], m.nrm[k]);
        let w = grad(p[0] * 2.3 + p[1] * 1.9, p[2] * 2.3 - p[1] * 1.7, 433, 0);
        let u = 0.42 + 0.42 * n[1] + 0.9 * w + 0.10 * n[2];
        let mut c = lerp(hex(0x5a3c20), hex(0xb98f45), smooth(0.12, 0.55, u));
        c = lerp(c, hex(0xe6c47c), 0.75 * smooth(0.66, 0.95, u));
        c = lerp(c, hex(0x6e4a34), 0.35 * smooth(0.22, 0.34, -w));
        let a = m.col[k][3];
        m.col[k] = [c[0], c[1], c[2], a];
    }
}
/// The same three values for brass that hands keep polished.
fn burnish(m: &mut Mesh, b: usize) {
    for k in b..m.pos.len() {
        let (p, n) = (m.pos[k], m.nrm[k]);
        let u = 0.45 + 0.45 * n[1] + 0.12 * n[2] + 0.4 * grad(p[0] * 7.0 + p[1] * 5.0, p[2] * 7.0 - p[1] * 4.0, 434, 0);
        let c = lerp(lerp(hex(0x5c4120), hex(0xb08544), smooth(0.05, 0.50, u)), hex(0xf0d390), 0.8 * smooth(0.62, 0.92, u));
        let a = m.col[k][3];
        m.col[k] = [c[0], c[1], c[2], a];
    }
}
/// Parts that share a finish.
fn with(m: &mut Mesh, finish: fn(&mut Mesh, usize), f: impl FnOnce(&mut Mesh)) { let b = m.pos.len(); f(m); finish(m, b); }

fn along(z: f32) -> f32 { ((z - BOW) / (STERN - BOW)).clamp(0.0, 1.0) }
/// Half breadth at a station and height.
pub fn half(z: f32, y: f32) -> f32 {
    let t = along(z);
    let h = ((y - KEEL) / 8.5).clamp(0.0, 1.0);
    let bow = ((t / 0.42).min(1.0) * PI * 0.5).sin().powf(mix(1.05, 0.50, smooth(0.1, 0.8, h)));
    let aft = 1.0 - mix(0.80, 0.20, smooth(0.20, 0.55, h)) * smooth(0.60, 1.0, t).powf(1.3);
    let floor = ((y - KEEL + 0.1) / 3.3).clamp(0.0, 1.0).powf(0.55);
    4.6 * bow * aft * floor * (1.0 - 0.15 * smooth(1.0, 6.0, y))
}
/// Point of the outer skin; the stem rakes forward, the stern aft.
pub fn skin_at(s: f32, z: f32, y: f32) -> V3 {
    let t = along(z);
    let up = smooth(KEEL, 5.0, y);
    [s * half(z, y), y, z - (1.0 - t).powi(6) * (2.6 * up - 0.9 * (1.0 - up)) + t.powi(9) * 0.16 * (y - MAIN)]
}
/// Line of the main rail.
fn sheer(z: f32) -> f32 { 3.3 + if z < 0.0 { 1.35 } else { 1.25 } * (z / 16.0).powi(2) }
/// Where the raised sides sweep up from the waist.
const HANCE: [f32; 2] = [-7.7, 4.9];
/// Top of the planked side.
pub fn side_top(z: f32) -> f32 {
    if z < HANCE[0] { let up = 4.42 + 1.08 * ((FORE_Z - z).max(0.0) / 6.6).powf(1.5); mix(sheer(z), up, ((HANCE[0] - z) / (HANCE[0] - FORE_Z)).min(1.0).powi(2)) }
    else if z > HANCE[1] { let up = 5.58 + 0.42 * ((z - QUARTER_Z).max(0.0) / 8.5); mix(sheer(z), up, ((z - HANCE[1]) / (QUARTER_Z - HANCE[1])).min(1.0).powi(2)) }
    else { sheer(z) }
}
/// Top of the open rail that stands on the side of the quarterdeck.
pub fn rail(z: f32) -> f32 { if z > QUARTER_Z { 5.72 + 1.58 * ((z - QUARTER_Z) / 8.5).powf(1.45) } else { side_top(z) } }
/// Carved top edge of the stern over the half breadth, 0 middle .. 1 corner.
fn crown(u: f32) -> f32 { let u = u.abs(); 7.32 + 1.08 * (1.0 - smooth(0.10, 0.86, u)) + 0.10 * smooth(0.84, 1.0, u) }
/// Direction out of the skin.
fn out_at(s: f32, z: f32, y: f32) -> V3 {
    let (a, b) = (skin_at(s, (z - 0.2).max(BOW), y), skin_at(s, (z + 0.2).min(STERN), y));
    let u = sub(skin_at(s, z, y + 0.2), skin_at(s, z, y - 0.2));
    let n = norm(cross(sub(b, a), u));
    if n[0] * s < 0.0 { mul(n, -1.0) } else { n }
}

/// Rows of planks between two lines of the side, each row butted from planks of its own tone.
/// `inn` metres inside the skin; inside faces look inboard. `col` = colour at z, height, row.
fn strakes(m: &mut Mesh, s: f32, z: [f32; 2], lo: impl Fn(f32) -> f32, hi: impl Fn(f32) -> f32, rows: usize, inn: f32, col: impl Fn(f32, f32, usize) -> C3, seed: i32) {
    let was = m.mat;
    m.mat = BEAM;
    let n = ((z[1] - z[0]) / 0.88).ceil().max(1.0) as usize;
    let f = if inn > 0.0 { -1.0 } else { 1.0 };
    let at = |zz: f32, v: f32| { let y = mix(lo(zz), hi(zz), v); let mut p = skin_at(s, zz, y); p[0] = s * (p[0].abs() - inn).max(0.0); p };
    for r in 0..rows {
        // deep under water one wide row does for six
        let deep = rows == 19;
        if deep && (1..6).contains(&r) { continue; }
        let (v0, v1) = (r as f32 / rows as f32, if deep && r == 0 { 6.0 } else { r as f32 + 1.0 } / rows as f32);
        let mut i0 = 0;
        let mut q = 0;
        while i0 < n {
            let h = |k: u32| hashf(r as i32 * 31 + q, seed, k);
            let mut i1 = (i0 + if i0 == 0 { 2 + (h(900) * 4.0) as usize } else { 4 + (h(900) * 3.0) as usize }).min(n);
            if n - i1 < 2 { i1 = n; }
            let k = 0.80 + 0.36 * h(901);
            let warm = h(903) - 0.5;
            let tone = [k * (1.0 + 0.10 * warm), k, k * (1.0 - 0.14 * warm)];
            let b = m.pos.len() as u32;
            for i in i0..=i1 {
                let zz = mix(z[0], z[1], i as f32 / n as f32);
                let (a, c) = (at(zz, v0), at(zz, v1));
                let (q0, q1) = (at((zz - 0.3).max(z[0]), v0), at((zz + 0.3).min(z[1]), v0));
                let mut nn = norm(cross(sub(q1, q0), sub(c, a)));
                if nn[0] * s * f < 0.0 { nn = mul(nn, -1.0); }
                let end = if (i == i0 && i0 > 0) || (i == i1 && i1 < n) { 0.80 } else { 1.0 };
                for (j, p) in [a, lerp(a, c, 0.80), c].into_iter().enumerate() {
                    // lower edge of each strake stands proud and catches light, the seam is dark
                    let c = mul(col(zz, p[1], r), [1.10, 1.0, 0.48][j] * end);
                    let nn = norm(add(nn, [0., [-0.25, 0.10, 0.3][j], 0.]));
                    m.v(p, nn, [[0.08, 0.80, 0.98][j], zz / BEAM_M + h(902) * 5.0], G0, [c[0] * tone[0], c[1] * tone[1], c[2] * tone[2]]);
                }
            }
            for i in 0..(i1 - i0) as u32 { for j in 0..2u32 { let a = b + i * 3 + j; face(m, a, a + 1, a + 3); face(m, a + 1, a + 4, a + 3); } }
            i0 = i1;
            q += 1;
        }
    }
    m.mat = was;
}
/// Moulding that follows the side at the height `y(z)`, square to the skin everywhere, round the bow too.
fn wale(m: &mut Mesh, far: bool, s: f32, z: [f32; 2], y: impl Fn(f32) -> f32, w: f32, t: f32, col: C3, seed: u32) {
    let was = m.mat;
    m.mat = BEAM;
    let mut at = vec![z[0]];
    while let Some(&q) = at.last() { let d = if q > -8.0 && q < 9.0 { 1.35 } else { 0.62 } * if far { 2.0 } else { 1.0 }; if q + d * 1.4 > z[1] { break; } at.push(q + d); }
    at.push(z[1]);
    let n = at.len() - 1;
    let b = m.pos.len() as u32;
    const S: [(f32, f32, f32, f32); 6] = [(-0.5, -0.2, -1.0, 0.55), (-0.5, 0.7, -0.7, 0.62), (-0.34, 1.0, -0.2, 0.86), (0.34, 1.0, 0.3, 1.05), (0.5, 0.7, 0.9, 1.35), (0.5, -0.2, 1.2, 1.1)];
    for zz in at {
        let yy = y(zz);
        let (p, o) = (skin_at(s, zz, yy), out_at(s, zz, yy));
        let k = 0.90 + 0.2 * hashf((zz / 4.3).floor() as i32, seed as i32, 906);
        for (j, (a, d, nn, c)) in S.into_iter().enumerate() { m.v(add(add(p, [0., a * w, 0.]), mul(o, d * t)), norm(add(o, [0., nn, 0.])), [0.04 + 0.92 * j as f32 / 5.0, zz / BEAM_M + seed as f32 * 0.37], G0, mul(col, c * k)); }
    }
    for i in 0..n as u32 { for j in 0..5u32 { let a = b + i * 6 + j; face(m, a, a + 1, a + 6); face(m, a + 1, a + 7, a + 6); } }
    m.mat = was;
}
/// Top rail: a flat cap over the thickness of the side.
fn cap(m: &mut Mesh, far: bool, s: f32, z: [f32; 2], seed: u32) {
    let n = ((z[1] - z[0]) / if far { 1.4 } else { 0.45 }).ceil().max(2.0) as usize;
    let p: Vec<V3> = (0..=n).map(|i| { let zz = mix(z[0], z[1], i as f32 / n as f32); let q = skin_at(s, zz, side_top(zz)); [s * (q[0].abs() - 0.08).max(0.0), q[1] - 0.02, q[2]] }).collect();
    bent(m, &p, [0., 1., 0.], 0.38, 0.11, rail_wood(), 0, seed);
    bent(m, &p, [0., -1., 0.], 0.36, 0.03, wale_wood(), 0, seed);
}
/// Laid deck at one height: narrow planks fore and aft with staggered butts and dark caulking, cut to the shape of the hull.
/// `glow` brightens a spot of the floor (cabin only).
fn laid(m: &mut Mesh, y: f32, z: [f32; 2], up: f32, col: C3, inn: f32, step: f32, glow: impl Fn(f32, f32) -> f32) {
    let was = m.mat;
    m.mat = BEAM;
    let n = ((z[1] - z[0]) / step).ceil() as usize;
    let long = (4.6 / step) as usize;
    const W: f32 = 0.24;
    for k in -19..19i32 {
        let (x0, x1) = (k as f32 * W, (k + 1) as f32 * W);
        let mut i0 = 0;
        let mut q = 0;
        while i0 < n {
            let h = |e: u32| hashf(k * 17 + q, (y * 10.0) as i32, e);
            let mut i1 = (i0 + if i0 == 0 { 1 + (h(900) * long as f32) as usize } else { long - (h(900) * 0.2 * long as f32) as usize }).min(n);
            if (n - i1) * 4 < long { i1 = n; }
            let sh = 0.84 + 0.26 * h(903);
            let warm = h(905) - 0.5;
            let b = m.pos.len() as u32;
            for i in i0..=i1 {
                let zz = mix(z[0], z[1], i as f32 / n as f32);
                let w = (half(zz, y) - inn).max(0.0);
                let zp = skin_at(1.0, zz, y)[2];
                // trodden pale in the middle, dark by the sides
                let mid = (x0 + x1) * 0.5;
                let worn = 1.06 - 0.34 * smooth(w - 1.5, w - 0.1, mid.abs()) + 0.05 * grad(mid * 0.7, zz * 0.5, 907, 0);
                let end = if (i == i0 && i0 > 0) || (i == i1 && i1 < n) { 0.62 } else { 1.0 };
                for (x, u, e) in [(x0, 0.02, 0.40), (x0 + 0.022, 0.12, 1.0), (x1 - 0.022, 0.88, 1.0), (x1, 0.98, 0.40)] {
                    let c = mul(col, sh * worn * end * e);
                    let g = glow(x, zp);
                    let c = lerp([c[0] * (1.0 + 0.06 * warm), c[1], c[2] * (1.0 - 0.10 * warm)], mul(hex(0x7fb0dc), 0.62 * e), (g * 0.6).min(1.0));
                    m.v([x.clamp(-w, w), y, zp], [0., up, 0.], [u, zz / BEAM_M + h(904) * 6.0], [g, 0.0], c);
                }
            }
            for i in 0..(i1 - i0) as u32 { for j in 0..3u32 {
                let a = b + i * 4 + j;
                if m.pos[a as usize][0] == m.pos[a as usize + 1][0] && m.pos[a as usize + 4][0] == m.pos[a as usize + 5][0] { continue; }
                face(m, a, a + 1, a + 4); face(m, a + 1, a + 5, a + 4);
            } }
            i0 = i1;
            q += 1;
        }
    }
    m.mat = was;
}
/// Boards across the ship, following its breadth, with an opening between `door` = (half width, height).
fn bulkhead(m: &mut Mesh, z: f32, y0: f32, y1: f32, facing: f32, door: Option<(f32, f32)>, inn: f32, col: C3) {
    let was = m.mat;
    m.mat = BEAM;
    let n = 26;
    for k in 0..n {
        let w = half(z, (y0 + y1) * 0.5) - inn;
        let (x0, x1) = (mix(-w, w, k as f32 / n as f32), mix(-w, w, (k + 1) as f32 / n as f32));
        let mid = (x0 + x1) * 0.5;
        let foot = match door { Some((dw, dh)) if mid.abs() < dw => y0 + dh, _ => y0 };
        let c = mul(col, 0.85 + 0.25 * hashf(k, (z * 10.0) as i32, 905));
        let b = m.pos.len() as u32;
        for y in [foot, y1] { let q = half(z, y) - inn; for (x, u) in [(x0, 0.04), (x1, 0.96)] { m.v([if k == 0 && u < 0.5 { -q } else if k == n - 1 && u > 0.5 { q } else { x.clamp(-q, q) }, y, z], [0., 0., facing], [u, y / BEAM_M + k as f32 * 0.37], G0, mul(c, if y == y0 { 0.8 } else { 1.0 })); } }
        face(m, b, b + 1, b + 2); face(m, b + 1, b + 3, b + 2);
    }
    m.mat = was;
}
/// Turned balusters under a hand rail.
fn balustrade(m: &mut Mesh, a: V3, b: V3, h: f32) {
    let d = sub(b, a);
    let l = dot(d, d).sqrt();
    let n = (l / 0.30).round().max(1.0) as usize;
    let c = rail_wood();
    for k in 0..=n {
        let p = lerp(a, b, k as f32 / n as f32);
        if k == 0 || k == n { post(m, p, add(p, [0., h + 0.12, 0.]), 0.15, 0.15, c, 0, k as u32); continue; }
        limb(m, &[(p, 0.035), (add(p, [0., h * 0.25, 0.]), 0.058), (add(p, [0., h * 0.55, 0.]), 0.030), (add(p, [0., h, 0.]), 0.040)], 6, mul(c, 1.15), 0.0, BEAM, 1.0, 1);
    }
    let up = [0., h, 0.];
    beam(m, add(a, up), add(b, up), [0., 1., 0.], 0.17, 0.08, mul(c, 0.8), 0, 3);
    beam(m, add(a, up), add(b, up), [0., -1., 0.], 0.17, 0.03, mul(c, 0.7), 0, 3);
}
fn cord(m: &mut Mesh, a: V3, b: V3, r: f32, sag: f32, n: usize, col: C3) {
    let p: Vec<(V3, f32)> = (0..=n).map(|k| { let t = k as f32 / n as f32; let mut q = lerp(a, b, t); q[1] -= sag * 4.0 * t * (1.0 - t); (q, r) }).collect();
    let b = m.pos.len();
    m.with(PLAIN).tube(&p, if r < 0.015 { 3 } else { 4 }, col, 0.0, 1);
    strand(m, b, r);
}
/// Marks a rope since vertex `b` for the shader (see PAINT): UV2.y = its radius, kept at least a pixel wide far away;
/// thin ones carry -(0..1) instead, the order in which they drop out between 55 and 115 m.
pub fn strand(m: &mut Mesh, b: usize, r: f32) {
    let q = m.pos[b];
    let k = if r < 0.0165 { -(0.03 + 0.94 * hashf((q[1] * 31.0) as i32, ((q[0] + q[2]) * 37.0) as i32, 941)) } else { r };
    for u in &mut m.uv2[b..] { u[1] = k; }
}
/// Tarred rope of the standing rigging.
fn line(m: &mut Mesh, a: V3, b: V3, r: f32, sag: f32) { cord(m, a, b, r, sag, if sag > 0.0 { 6 } else { 1 }, rope()) }
/// Two deadeyes and their lanyard, holding a shroud down to a point on the side. Returns where the shroud begins.
fn deadeyes(m: &mut Mesh, low: V3, head: V3) -> V3 {
    let up = add(low, mul(norm(sub(head, low)), 0.62));
    for p in [low, up] { let x = |d: f32| [p[0] + d, p[1], p[2]]; limb(m, &[(x(-0.06), 0.0), (x(-0.035), 0.11), (x(0.035), 0.11), (x(0.06), 0.0)], 10, hex(0x3b2c22), 0.0, PLAIN, 1.0, 1); }
    for e in [-0.05f32, 0.0, 0.05] { cord(m, add(low, [0., 0.03, e]), add(up, [0., -0.03, e]), 0.012, 0.0, 1, hemp()); }
    up
}
/// Rope hung in a hank from a pin.
fn hank(m: &mut Mesh, p: V3, s: f32, seed: i32) {
    let l = 0.42 + 0.22 * hashf(seed, 3, 908);
    let q: Vec<(V3, f32)> = (0..=8).map(|i| { let a = i as f32 / 8.0 * TAU; ([p[0] - s * 0.05, p[1] - l * 0.5 * (1.0 - a.cos()), p[2] + a.sin() * 0.095], 0.030 + 0.010 * (1.0 - a.cos())) }).collect();
    let b = m.pos.len();
    m.with(PLAIN).tube(&q, 4, hemp(), 0.0, 1);
    for (k, c) in m.col[b..].iter_mut().enumerate() { let t = [1.1, 0.72, 0.95, 0.66][k % 5 % 4]; for v in &mut c[..3] { *v *= t; } }
}
/// Volute in a plane: starts at `c` + r toward `u`, winds inward by way of `v`.
fn volute(m: &mut Mesh, c: V3, u: V3, v: V3, r: f32, turns: f32, thick: f32) {
    let n = (turns * 10.0) as usize;
    let p: Vec<(V3, f32)> = (0..=n).map(|k| { let t = k as f32 / n as f32; let a = t * turns * TAU; let q = r * (1.0 - 0.86 * t.powf(0.8)); (add(c, add(mul(u, a.cos() * q), mul(v, a.sin() * q))), thick * (1.0 - 0.45 * t)) }).collect();
    limb(m, &p, 5, gold(), 0.0, PLAIN, 1.0, 1);
    m.with(PLAIN).blob(c, [thick * 1.25; 3], 6, gold(), 0.0, 1);
}
/// Pointed window in a timber frame: the mason's window of the towns, cut by a joiner.
fn casement(m: &mut Mesh, c: V3, u: V3, w: f32, h: f32, arch: f32, seed: u32) {
    let b = m.col.len();
    window(m, c, u, w, h, arch, false, 0, seed);
    let r = rail_wood();
    for k in b..m.col.len() { if (m.col[k][3] - alpha(ROCK)).abs() < 0.01 { let g = (m.col[k][1] / stone()[1]).min(1.2); m.col[k] = [r[0] * g, r[1] * g, r[2] * g, alpha(BEAM)]; } }
}
/// Pointed oval feather or carved leaf from `a` to `b`, `w` wide, facing `n`: a raised rib and a gilt rim.
fn feather(m: &mut Mesh, a: V3, b: V3, n: V3, w: f32, col: C3) {
    let d = sub(b, a);
    let side = norm(cross(d, n));
    let n = norm(cross(side, d));
    let n = if dot(n, n) < 0.5 { [0., 1., 0.] } else { n };
    let was = m.mat;
    m.mat = PLAIN;
    const K: usize = 3;
    {
        let f = 1.0f32;
        let i = m.pos.len() as u32;
        for k in 0..=K {
            let t = k as f32 / K as f32;
            let ww = w * 0.5 * (t * 2.75 + 0.35).sin().max(0.02);
            let c = add(add(a, mul(d, t)), mul(n, 0.10 * w * (t * PI).sin()));
            for (e, h) in [(-1.0f32, 0.0f32), (0.0, 1.0), (1.0, 0.0)] {
                let shade = if e == 0.0 { 1.15 } else { 0.72 + 0.5 * t };
                m.v(add(c, add(mul(side, e * ww), mul(n, h * 0.14 * w * f.max(0.0)))), mul(norm(add(n, mul(side, e * 0.7))), f), [0.; 2], G0, mul(col, shade));
            }
        }
        for k in 0..K as u32 { for e in 0..2u32 { let a = i + k * 3 + e; face(m, a, a + 1, a + 3); face(m, a + 1, a + 4, a + 3); } }
    }
    m.mat = was;
}
/// A feather seen from both sides.
fn quill(m: &mut Mesh, a: V3, b: V3, n: V3, w: f32, col: C3) { feather(m, a, b, n, w, col); feather(m, a, b, mul(n, -1.0), w, mul(col, 0.6)); }
/// Gun on its truck, muzzle toward +X.
fn gun(m: &mut Mesh, x: Xf) {
    let mut q = Mesh::default();
    let i = iron();
    let g = |x: f32| [x, 0.62, 0.];
    limb(&mut q, &[(g(-0.95), 0.0), (g(-0.95), 0.07), (g(-0.86), 0.05), (g(-0.80), 0.17), (g(-0.72), 0.19), (g(-0.2), 0.165), (g(-0.18), 0.185), (g(-0.12), 0.16), (g(0.75), 0.115), (g(0.80), 0.15), (g(0.92), 0.14), (g(0.92), 0.075), (g(0.80), 0.07)], 12, i, 0.0, PLAIN, 1.0, 1);
    q.mat = BEAM;
    for s in [-1.0f32, 1.0] { block(&mut q, Xf::at([-0.30, 0.16, s * 0.21]), [1.15, 0.36, 0.09], 0.03, 0.005, oak(), 0, 5); }
    block(&mut q, Xf::at([-0.30, 0.14, 0.]), [1.1, 0.10, 0.36], 0.02, 0.004, mul(oak(), 0.8), 0, 6);
    for a in [-0.70f32, 0.12] { for s in [-1.0f32, 1.0] { limb(&mut q, &[([a, 0.15, s * 0.24], 0.0), ([a, 0.15, s * 0.25], 0.15), ([a, 0.15, s * 0.34], 0.15), ([a, 0.15, s * 0.35], 0.0)], 10, mul(oak(), 0.7), 0.0, PLAIN, 1.0, 1); } }
    m.add(&q, x);
}
fn coil(m: &mut Mesh, c: V3, r: f32) {
    // two layers of turns of real rope, the end left lying on the deck
    let t = 0.036;
    let n = 31;
    let p: Vec<(V3, f32)> = (0..=n).map(|k| {
        let u = k as f32 / n as f32 * 3.65;
        let (a, up) = (u * TAU, smooth(1.9, 2.1, u));
        let q = r * if u < 2.0 { mix(1.0, 0.62, u / 2.0) } else { mix(0.66, 0.94, (u - 2.0) / 1.65) };
        (add(c, [a.cos() * q, t + 1.7 * t * up, a.sin() * q]), t)
    }).collect();
    let b = m.pos.len();
    limb(m, &p, 4, hex(0xa98a5c), 0.0, PLAIN, 1.0, 1);
    // strands wind round it: light and dark by turns
    for k in b..m.pos.len() { let i = k - b; let d = if (i / 5 + i % 5) % 2 == 0 { 1.12 } else { 0.66 }; for v in &mut m.col[k][..3] { *v *= d; } }
}

/// Everything rigid seen from outside.
pub fn body() -> Mesh {
    let mut m = Mesh::default();
    for s in [-1.0f32, 1.0] { side(&mut m, s); gallery(&mut m, s); }
    decks(&mut m);
    beak(&mut m);
    stern(&mut m);
    waist(&mut m);
    masts(&mut m);
    m
}

/// Guns of the open deck, one pair at each place.
const GUNS: [f32; 2] = [-3.9, 2.4];
const STAIRS_X: f32 = 2.75;
/// One side of the hull with its bulwark, guns, rails and steps.
/// Planking, wales and rail of one side. From afar the same planks under simpler mouldings, so that no colour changes with the distance.
fn planks(m: &mut Mesh, s: f32, far: bool) {
    let q = if s > 0.0 { 50 } else { 0 };
    let low = |v: f32| move |z: f32| mix(KEEL, sheer(z), v);
    // tar, a broken line of weed, walnut; petrol between the upper wales; rust under the anchor
    let paint = |z: f32, y: f32, r: usize| {
        let mut c = if y < 0.02 { tar() } else if (14..=16).contains(&r) { band() } else { lerp(mul(oak(), 0.66), mul(oak(), 1.04), smooth(0.4, 3.2, y)) };
        if y > -0.25 && y < 0.55 { c = lerp(c, weed(), 0.85 * smooth(-0.15, 0.25, grad(z * 0.9, y * 0.5, 911, 0) + 0.30 - 1.6 * (y - 0.12).abs())); }
        if y < 3.6 && y > 0.3 && z < -10.0 { c = lerp(c, hex(0x7a4a30), 0.55 * (1.0 - smooth(0.05, 0.55, (z + 13.0).abs())) * smooth(0.3, 2.0, y)); }
        // drip lines below ports and channels
        lerp(c, mul(c, 0.62), 0.7 * smooth(0.10, 0.34, grad(z * 2.6, 3.0, 912, 0)) * (1.0 - smooth(1.2, 2.9, y)))
    };
    strakes(m, s, [BOW, STERN], |_| KEEL, sheer, 19, 0.0, paint, 11 + q);
    let upper = |_: f32, _: f32, _: usize| mul(oak(), 1.12);
    strakes(m, s, [BOW, HANCE[0]], sheer, side_top, 4, 0.0, upper, 12 + q);
    strakes(m, s, [HANCE[1], STERN], sheer, side_top, 7, 0.0, |_, _, r| if (2..=4).contains(&r) { band() } else { mul(oak(), 1.12) }, 13 + q);
    // inboard faces of the bulwarks
    let inner = |_: f32, y: f32, r: usize| mul(oak(), if r == 0 { 0.8 } else { 1.18 + 0.05 * (y - 3.0) });
    strakes(m, s, [FORE_Z, QUARTER_Z], |_| MAIN, side_top, 5, 0.17, inner, 14 + q);
    strakes(m, s, [BOW + 0.4, FORE_Z], |_| FORE, side_top, 5, 0.17, inner, 15 + q);
    strakes(m, s, [QUARTER_Z, STERN], |_| QUARTER, side_top, 4, 0.17, inner, 16 + q);
    // heavy wales, lighter mouldings round the painted band
    for (v, w, t, c) in [(0.455f32, 0.34f32, 0.17f32, wale_wood()), (0.525, 0.20, 0.12, mul(wale_wood(), 1.1)), (0.700, 0.30, 0.16, wale_wood()), (0.905, 0.14, 0.11, rail_wood())] { wale(m, far, s, [BOW, STERN], low(v), w, t, c, 21 + q as u32 + (v * 40.0) as u32); }
    for v in [0.27f32, 0.73] { wale(m, far, s, [QUARTER_Z - 0.35, STERN], move |z| mix(sheer(z), side_top(z), v), 0.12, 0.10, rail_wood(), 27); }
    wale(m, far, s, [BOW, FORE_Z], |z| mix(sheer(z), side_top(z), 0.45), 0.12, 0.10, rail_wood(), 29);
    for z in [[BOW, FORE_Z], [FORE_Z, QUARTER_Z], [QUARTER_Z, STERN]] { cap(m, far, s, z, 31 + q as u32); }
}
fn side(m: &mut Mesh, s: f32) {
    planks(m, s, false);
    let q = if s > 0.0 { 50 } else { 0 };
    // the raised sides end in a carved scroll
    with(m, gild, |m| for (z, d, r) in [(HANCE[1] + 1.55, -1.0f32, 0.30f32), (HANCE[0] - 1.25, 1.0, 0.22)] {
        let y = side_top(z) - 0.34;
        let p = add(skin_at(s, z, y), [s * 0.05, 0., 0.]);
        volute(m, p, [0., 1., 0.], [0., 0., d], r, 2.1, 0.055);
        feather(m, add(p, [s * 0.02, -r * 0.9, -d * 0.1]), add(p, [s * 0.10, -r * 0.6 - 0.75, -d * 0.40]), [s, 0.1, 0.], 0.24, gold());
    });
    // ribs, pin rail with its pins and hanks
    for k in 0..8 { let z = -8.2 + 2.05 * k as f32; let w = half(z, 2.8) - 0.22; post(m, [s * w, MAIN, z], [s * (half(z, sheer(z)) - 0.20), sheer(z), z], 0.17, 0.15, mul(oak(), 0.8), 0, 40 + k as u32); }
    for (z0, z1) in [(-2.7f32, 0.0f32), (2.95, 4.6), (-7.0, -4.9)] {
        let at = |z: f32| [s * (half(z, MAIN + 0.75) - 0.32), MAIN + 0.74, z];
        beam(m, at(z0), at(z1), [0., 1., 0.], 0.15, 0.07, rail_wood(), 0, 44);
        beam(m, at(z0), at(z1), [0., -1., 0.], 0.15, 0.02, wale_wood(), 0, 44);
        let n = ((z1 - z0) / 0.34) as usize;
        for k in 0..n {
            let p = at(z0 + 0.2 + 0.34 * k as f32);
            limb(m, &[(add(p, [0., -0.16, 0.]), 0.012), (add(p, [0., 0.06, 0.]), 0.016), (add(p, [0., 0.13, 0.]), 0.028), (add(p, [0., 0.24, 0.]), 0.018), (add(p, [0., 0.25, 0.]), 0.0)], 6, rail_wood(), 0.0, PLAIN, 1.0, 1);
            if hashf(k as i32, (z0 * 10.0) as i32 + q, 913) > 0.35 { hank(m, add(p, [0., 0.10, 0.]), s, k as i32 + q); }
        }
    }
    // gun ports: framed walnut lids on long iron hinges
    for k in 0..5u32 {
        let z = -6.4 + 2.9 * k as f32;
        let p = skin_at(s, z, 1.42);
        let o = out_at(s, z, 1.42);
        let u = norm(cross([0., 1., 0.], o));
        let x = Xf { x: u, y: cross(o, u), z: o, o: add(p, add(mul(o, 0.03), [0., -0.36, 0.])) };
        m.mat = BEAM;
        block(m, x, [0.88, 0.80, 0.10], 0.03, 0.004, wale_wood(), 0, 60 + k);
        block(m, Xf { o: x.p([0., 0.08, 0.05]), ..x }, [0.68, 0.62, 0.10], 0.04, 0.004, mul(oak(), 0.95), 0, 61 + k);
        for e in [-0.2f32, 0.2] { sea::bar(m, &[x.p([e, 0.24, 0.10]), x.p([e, 0.86, 0.09])], |_| o, 0.07, 0.03, iron(), 0); }
        sea::bar(m, &(0..=8).map(|k| { let a = k as f32 / 8.0 * TAU; x.p([a.sin() * 0.07, 0.24 + a.cos() * 0.07, 0.14]) }).collect::<Vec<_>>(), |_| o, 0.022, 0.022, iron(), 1);
    }
    for z in GUNS {
        let gx = half(z, 2.8) - 0.62;
        gun(m, Xf::yaw([s * gx, MAIN, z], if s > 0.0 { 0.0 } else { PI }, [1.; 3]));
        let p = skin_at(s, z, MAIN + 0.62);
        with(m, gild, |m| limb(m, &[([p[0] - s * 0.02, p[1], z], 0.0), ([p[0] + s * 0.02, p[1], z], 0.24), ([p[0] + s * 0.07, p[1], z], 0.22), ([p[0] + s * 0.07, p[1], z], 0.15), ([p[0] + s * 0.04, p[1], z], 0.14), ([p[0] + s * 0.04, p[1], z], 0.0)], 14, gold(), 0.0, PLAIN, 1.0, 1));
        // breech rope: from ring to ring round the back of the gun
        let r: Vec<(V3, f32)> = (0..=12).map(|k| { let t = k as f32 / 6.0 - 1.0; ([s * (gx - 0.98 + 1.38 * t.abs().powf(1.8)), MAIN + 0.66 - 0.28 * (1.0 - (2.0 * t.abs() - 1.0).powi(2)), z + 0.72 * t.abs().powf(0.6) * t.signum()], 0.024) }).collect();
        m.with(PLAIN).tube(&r, 5, hemp(), 0.0, 1);
    }
    // steps up to the raised decks
    let tread = mul(deck_wood(), 0.95);
    for k in 0..8 { let r = (QUARTER - MAIN) / 8.0; m.mat = BEAM; block(m, Xf::yaw([s * STAIRS_X, MAIN + r * (k + 1) as f32 - 0.07, 4.48 + 0.36 * k as f32], PI * 0.5, [1.; 3]), [0.38, 0.07, 1.1], 0.015, 0.004, tread, 0, 70 + k as u32); }
    for k in 0..4 { let r = (FORE - MAIN) / 4.0; m.mat = BEAM; block(m, Xf::yaw([s * 2.35, MAIN + r * (k + 1) as f32 - 0.07, -8.16 - 0.34 * k as f32], PI * 0.5, [1.; 3]), [0.36, 0.07, 1.0], 0.015, 0.004, tread, 0, 80 + k as u32); }
    for e in [-0.58f32, 0.58] { for (o, t) in [(1.0f32, 0.05f32), (-1.0, 0.03)] {
        beam(m, [s * STAIRS_X + e, MAIN + 0.12, 4.2], [s * STAIRS_X + e, QUARTER - 0.05, 7.05], [o * e.signum(), 0., 0.], 0.30, t, oak(), 0, 90);
        beam(m, [s * 2.35 + e * 0.92, MAIN + 0.1, -7.9], [s * 2.35 + e * 0.92, FORE - 0.05, -9.4], [o * e.signum(), 0., 0.], 0.28, t, oak(), 0, 91);
    } }
    // hand rail of the steps on turned posts
    let ix = STAIRS_X - 0.62;
    let (a, b) = ([s * ix, MAIN + 1.02, 4.15], [s * ix, QUARTER + 0.98, 7.0]);
    post(m, [a[0], MAIN, a[2]], add(a, [0., 0.10, 0.]), 0.15, 0.15, rail_wood(), 0, 92);
    m.with(PLAIN).blob(add(a, [0., 0.17, 0.]), [0.085; 3], 10, rail_wood(), 0.0, 1);
    for k in 1..7 { let t = k as f32 / 7.0; let (p, f) = (lerp(a, b, t), lerp([a[0], MAIN + 0.2, a[2]], [b[0], QUARTER, b[2]], t)); baluster(m, f, p[1] - f[1]); }
    beam(m, a, b, [0., 1., 0.], 0.13, 0.08, rail_wood(), 0, 93);
    balustrade(m, [0.0, QUARTER, QUARTER_Z + 0.12], [s * ix, QUARTER, QUARTER_Z + 0.12], 0.90);
    balustrade(m, [0.0, FORE, FORE_Z - 0.12], [s * 1.75, FORE, FORE_Z - 0.12], 0.80);
    // open rail climbing to the stern on stout posts
    let foot = |z: f32| { let q = skin_at(s, z, side_top(z)); [s * (q[0].abs() - 0.08), q[1] + 0.05, q[2]] };
    let top = |z: f32| { let q = skin_at(s, z, rail(z)); [s * (q[0].abs() - 0.08), q[1], q[2]] };
    let n = 6;
    let zat = |k: f32| mix(QUARTER_Z + 0.9, STERN - 0.12, k / n as f32);
    for k in 0..=n {
        let z = zat(k as f32);
        post(m, foot(z), top(z), 0.20, 0.17, rail_wood(), 0, 94 + k as u32);
        if k == n { break; }
        for q in 1..4 { let zz = zat(k as f32 + q as f32 / 4.0); let (f, t) = (foot(zz), top(zz)); if t[1] - f[1] > 0.32 { baluster(m, f, t[1] - f[1]); } }
    }
    let p: Vec<V3> = (0..=14).map(|k| top(mix(QUARTER_Z - 0.1, STERN + 0.05, k as f32 / 14.0))).collect();
    bent(m, &p, [0., 1., 0.], 0.30, 0.12, rail_wood(), 0, 95);
    bent(m, &p, [0., -1., 0.], 0.28, 0.04, wale_wood(), 0, 95);
    // cathead with its carved end, stoppers of the anchor cable, hawse hole
    post(m, [s * 2.0, FORE + 1.27, -13.0], [s * 4.35, FORE + 1.49, -13.6], 0.28, 0.28, wale_wood(), 0, 93);
    with(m, gild, |m| crate::reg_magia::star(m, [s * 4.37, FORE + 1.49, -13.605], norm([s, 0.08, -0.25]), 0.11, 0.05, gold()));
    for k in 0..3 { let x = s * (4.02 + 0.075 * k as f32); limb(m, &(0..=8).map(|a| { let a = a as f32 / 8.0 * TAU; ([x, FORE + 1.46 + a.cos() * 0.17, -13.52 + a.sin() * 0.17], 0.026) }).collect::<Vec<_>>(), 5, hemp(), 0.0, PLAIN, 1.0, 1); }
    let x = Xf::along(skin_at(s, -14.6, 3.1), out_at(s, -14.6, 3.1), [1.; 3]);
    limb(m, &(0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; (x.p([a.cos() * 0.20, 0.05, a.sin() * 0.20]), 0.065) }).collect::<Vec<_>>(), 7, iron(), 0.0, PLAIN, 1.0, 1);
}
fn baluster(m: &mut Mesh, p: V3, h: f32) { limb(m, &[(p, 0.034), (add(p, [0., h * 0.22, 0.]), 0.052), (add(p, [0., h * 0.34, 0.]), 0.056), (add(p, [0., h * 0.60, 0.]), 0.028), (add(p, [0., h, 0.]), 0.040)], 6, mul(rail_wood(), 1.05), 0.0, BEAM, 1.0, 1); }

/// Bay with windows on each quarter: a wall that swells out of the side, slate above, a carved drop below.
fn gallery(m: &mut Mesh, s: f32) {
    // plan: place along the side, metres out
    const P: [(f32, f32); 7] = [(12.45, -0.05), (12.62, 0.40), (12.95, 0.66), (13.9, 0.72), (15.35, 0.72), (15.62, 0.50), (15.62, -0.60)];
    let at = |z: f32, d: f32, y: f32| { let a = skin_at(s, z.min(STERN), y.clamp(0.9, 3.4)); [a[0] + s * d, y, z + 0.16 * (y - MAIN).max(-1.0)] };
    // height, share of the plan, colour, surface
    let (b, r, w) = (oak(), rail_wood(), wale_wood());
    let rows: [(f32, f32, C3, u8); 14] = [(1.05, 0.0, w, BEAM), (1.35, 0.30, w, BEAM), (1.95, 0.72, b, BEAM), (2.30, 1.0, b, BEAM), (2.30, 1.14, r, BEAM), (2.46, 1.14, r, BEAM), (2.46, 1.0, b, BEAM), (4.62, 1.0, b, BEAM), (4.62, 1.18, r, BEAM), (4.80, 1.22, r, BEAM), (4.80, 1.22, slate(), SLATE), (5.10, 0.84, slate(), SLATE), (5.42, 0.42, slate(), SLATE), (5.72, 0.0, slate(), SLATE)];
    let was = m.mat;
    for w in rows.windows(2) {
        let (a, b) = (w[0], w[1]);
        if a.3 != b.3 { continue; }
        m.mat = a.3;
        let mut run = 0.0;
        for k in 0..P.len() - 1 {
            let f = |i: usize, r: &(f32, f32, C3, u8)| at(mix(14.0, P[i].0, 0.55 + 0.45 * r.1.min(1.1)), P[i].1 * r.1 - 0.02, r.0);
            let q = [f(k, &a), f(k + 1, &a), f(k + 1, &b), f(k, &b)];
            let l = (P[k + 1].0 - P[k].0).hypot(P[k + 1].1 - P[k].1);
            let n = if b.0 == a.0 { [0., if b.1 > a.1 { -1.0 } else { 1.0 }, 0.] } else {
                let e = norm(sub(f(k + 1, &rows[7]), f(k, &rows[7])));
                let up = sub(mul(add(q[2], q[3]), 0.5), mul(add(q[0], q[1]), 0.5));
                let n = norm(cross(e, up));
                if dot(n, [s * 0.6, 0.0, ((P[k].0 + P[k + 1].0) * 0.5 - 14.0) * 0.4]) < 0.0 { mul(n, -1.0) } else { n }
            };
            let i = m.pos.len() as u32;
            for (j, p) in q.into_iter().enumerate() {
                let (u, v) = (run + if j == 1 || j == 2 { l } else { 0.0 }, p[1]);
                let uv = if a.3 == SLATE { [u / TILE_M, -v * 1.4 / TILE_M] } else { [v / 0.26, u / BEAM_M] };
                let ao = if j > 1 && b.0 == 4.62 { 0.55 } else { 1.0 };
                m.v(p, n, uv, G0, mul(if j < 2 { a.2 } else { b.2 }, ao));
            }
            face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3);
            run += l;
        }
    }
    m.mat = was;
    let wall = |z: f32, y: f32| at(z, 0.70, y);
    let u = mul(norm(sub(wall(13.5, 3.), wall(14.8, 3.))), s);
    let n = cross(u, [0., 1., 0.]);
    for z in [13.58f32, 14.72] { casement(m, add(wall(z, 2.92), mul(n, 0.02)), u, 0.66, 0.98, 0.24, 11); }
    for z in [12.98f32, 14.15, 15.32] { pilaster(m, add(wall(z, 2.46), mul(n, 0.02)), u, 2.16, 0.15, if s > 0.0 { 1 } else { 2 }); }
    // drop under the bay, ball and spike on the roof
    with(m, gild, |m| {
        let b = at(14.0, 0.10, 0.0);
        limb(m, &[([b[0], 1.42, b[2]], 0.13), ([b[0], 1.20, b[2]], 0.20), ([b[0], 1.02, b[2]], 0.13), ([b[0], 0.90, b[2]], 0.16), ([b[0], 0.66, b[2]], 0.05), ([b[0], 0.60, b[2]], 0.0)], 10, gold(), 0.0, PLAIN, 1.0, 1);
        for z in [13.0f32, 13.7, 14.4, 15.1] { feather(m, at(z, 0.62, 2.22), at(mix(14.0, z, 0.75), 0.20, 1.40), norm([s, -0.5, 0.]), 0.34, gold()); }
        let t = at(14.0, 0.02, 5.62);
        limb(m, &[(t, 0.10), (add(t, [0., 0.10, 0.]), 0.05), (add(t, [0., 0.20, 0.]), 0.10), (add(t, [0., 0.30, 0.]), 0.04), (add(t, [0., 0.62, 0.]), 0.0)], 9, gold(), 0.0, PLAIN, 1.0, 1);
    });
}
/// Carved half-column against a wall: base, shaft with a sunk panel, leaf capital.
fn pilaster(m: &mut Mesh, foot: V3, u: V3, h: f32, w: f32, seed: u32) {
    let n = cross(u, [0., 1., 0.]);
    let x = |y: f32| Xf { x: u, y: [0., 1., 0.], z: n, o: add(foot, [0., y, 0.]) };
    m.mat = BEAM;
    block(m, x(0.0), [w * 1.35, 0.20, 0.20], 0.02, 0.003, rail_wood(), 0, seed);
    block(m, x(0.20), [w, h - 0.42, 0.13], 0.03, 0.003, mul(rail_wood(), 0.92), 0, seed + 1);
    block(m, x(h - 0.10), [w * 1.5, 0.10, 0.24], 0.02, 0.003, rail_wood(), 0, seed + 2);
    with(m, gild, |m| {
        let o = |a: f32, y: f32, d: f32| add(add(foot, mul(u, a)), add([0., y, 0.], mul(n, d)));
        for (a, l) in [(-0.045f32, 0.22f32), (0.045, 0.22), (0.0, 0.28)] { feather(m, o(a, h - 0.42, 0.07), o(a * 2.2, h - 0.42 + l * 1.15, 0.16), n, 0.11, gold()); }
        feather(m, o(0.0, h * 0.62, 0.075), o(0.0, h * 0.24, 0.085), n, w * 0.6, gold());
    });
}

/// The ship's face: counter, five windows between carved posts, the moon on its painted panel, the crown, three lanterns.
fn stern(m: &mut Mesh) {
    let back = |y: f32| skin_at(1.0, STERN, y)[2];
    let wide = |y: f32| half(STERN, y);
    m.mat = BEAM;
    // boards, darker under every ledge
    let rows = 26;
    for r in 0..rows {
        let (y0, y1) = (mix(KEEL, 6.3, r as f32 / rows as f32), mix(KEEL, 6.3, (r + 1) as f32 / rows as f32));
        let ym = (y0 + y1) * 0.5;
        let c = if y0 < 0.02 { tar() } else if (4.75..6.0).contains(&ym) { band() } else { mul(oak(), 1.05) };
        let under = |y: f32| [2.22f32, 4.60, 6.10].iter().map(|l| if y <= *l { 1.0 - 0.45 * (1.0 - smooth(0.0, 0.55, l - y)) } else { 1.0 }).fold(1.0, f32::min);
        let cut = [-1.0, mix(-0.75, -0.2, hashf(r, 1, 914)), mix(0.1, 0.7, hashf(r, 2, 914)), 1.0];
        for q in 0..3 {
            let k = 0.82 + 0.32 * hashf(r, q, 907);
            let b = m.pos.len() as u32;
            for (y, v, e) in [(y0, 0.05, 1.08f32), (mix(y0, y1, 0.8), 0.80, 1.0), (y1, 0.95, 0.5)] { for t in 0..=3 { let u = mix(cut[q as usize], cut[q as usize + 1], t as f32 / 3.0); let p = [u * wide(y), y, back(y)]; m.v(p, [0., -0.12, 1.], [v, p[0] / BEAM_M + r as f32 * 0.31 + q as f32], G0, mul(c, e * k * under(y))); } }
            for j in 0..2u32 { for t in 0..3u32 { let a = b + j * 4 + t; face(m, a, a + 1, a + 4); face(m, a + 1, a + 5, a + 4); } }
        }
    }
    // crown: a carved board that rises to the middle, closed on both faces
    let (w0, w1) = (wide(6.3) + 0.02, wide(7.3) + 0.10);
    for f in [1.0f32, -1.0] {
        let z = if f > 0.0 { 0.0 } else { -0.16 };
        let y0 = if f > 0.0 { 6.28 } else { QUARTER };
        let tone = if f > 0.0 { 1.0 } else { 1.1 };
        skin(m, 36, 7, |u, v| [v * 4.0, u * 6.2 / BEAM_M], [0., 0., f], |_, v| mul(oak(), tone * (0.86 + 0.25 * hashf((v * 6.99) as i32, f as i32, 915)) * mix(1.0, 0.8, v * v)), |u, v| { let u = u * 2.0 - 1.0; let y = mix(y0, crown(u), v); [u * mix(w0, w1, smooth(6.3, 7.3, y)), y, back(y) + z] });
    }
    let edge: Vec<V3> = (0..=32).map(|k| { let u = k as f32 / 16.0 - 1.0; let y = crown(u); [u * w1, y, back(y) - 0.07] }).collect();
    bent(m, &edge, [0., 1., 0.], 0.44, 0.13, rail_wood(), 0, 99);
    bent(m, &edge, [0., -1., 0.], 0.34, 0.05, wale_wood(), 0, 99);
    for (y, w, t, c) in [(0.75f32, 0.26f32, 0.14f32, wale_wood()), (2.30, 0.28, 0.44, wale_wood()), (2.48, 0.10, 0.52, rail_wood()), (4.60, 0.20, 0.26, wale_wood()), (4.74, 0.09, 0.34, rail_wood()), (6.10, 0.18, 0.24, wale_wood()), (6.23, 0.08, 0.31, rail_wood())] {
        let h = wide(y) + 0.10;
        let p: Vec<V3> = (0..=10).map(|k| { let u = k as f32 / 5.0 - 1.0; [u * h, y + 0.08 * (1.0 - u * u), back(y)] }).collect();
        bent(m, &p, [0., 0., 1.], w, t, c, 0, 98);
    }
    // brackets that carry the gallery ledge
    for k in [0, 1, 2, 4, 5, 6] {
        let x = (k as f32 - 3.0) * 1.0;
        let p: Vec<V3> = [(2.16f32, 0.40f32), (1.92, 0.34), (1.66, 0.16), (1.42, 0.05)].iter().map(|(y, d)| [x * (0.90 + 0.04 * y), *y, back(*y) + d]).collect();
        for e in [-1.0f32, 1.0] { bent(m, &p, [e, 0., 0.], 0.18, 0.085, wale_wood(), 0, 97); }
        bent(m, &p, [0., -0.35, 1.], 0.17, 0.05, rail_wood(), 0, 96);
    }
    // lower storey: windows and carved posts
    let b = m.pos.len();
    for k in -2..=2i32 { casement(m, [k as f32 * PANE, 2.98, back(3.5) + 0.02], [1., 0., 0.], 0.74, 0.98, 0.30, 7 + k.unsigned_abs()); }
    for k in 0..6 { pilaster(m, [(k as f32 - 2.5) * PANE, 2.56, back(3.5) + 0.03], [1., 0., 0.], 2.02, 0.17, 3 + k as u32); }
    // they lean aft with the boards behind them
    for p in &mut m.pos[b..] { p[2] += 0.16 * (p[1] - 3.5); }
    // upper storey: a great moon, and on either side one branch that rolls away from it in carved waves
    with(m, gild, |m| {
        let z = back(5.4) + 0.05;
        let c = 5.40f32;
        limb(m, &(0..=30).map(|k| { let u = k as f32 / 30.0; let a = mix(-2.45, 2.45, u); ([a.sin() * 0.74, c + 0.02 - a.cos() * 0.53, z + 0.04], 0.012 + 0.185 * (u * PI).sin().max(0.0).powf(1.2)) }).collect::<Vec<_>>(), 10, gold(), 0.0, PLAIN, 1.0, 1);
        crate::reg_magia::star(m, [0., c + 0.17, z], [0., 0., 1.], 0.27, 0.11, gold());
        for s in [-1.0f32, 1.0] {
            let stem = |t: f32| [s * mix(0.98, 3.02, t), 5.38 + 0.24 * (t * TAU).sin(), z + 0.02];
            limb(m, &(0..=20).map(|k| { let t = k as f32 / 20.0; (stem(t), 0.075 * (1.0 - 0.45 * t)) }).collect::<Vec<_>>(), 7, gold(), 0.0, PLAIN, 1.0, 1);
            // each scroll leaves the branch where it turns, along the way the branch runs
            for (t, up, r) in [(0.25f32, 1.0f32, 0.25f32), (0.75, -1.0, 0.22)] { volute(m, add(stem(t), [0., -up * r, 0.]), [0., up, 0.], [s, 0., 0.], r, 1.9, 0.055); }
            volute(m, add(stem(0.0), [s * 0.03, -0.15, 0.]), [0., 1., 0.], [-s, 0., 0.], 0.15, 1.5, 0.055);
            for (t, d, l) in [(0.10f32, [0.55f32, 0.85f32], 0.34f32), (0.42, [0.75, 0.66], 0.36), (0.52, [0.35, -0.93], 0.34), (0.60, [-0.25, -0.97], 0.26), (0.88, [0.40, 0.90], 0.34), (1.0, [0.95, 0.10], 0.26)] { let a = stem(t); feather(m, a, add(a, [s * d[0] * l, d[1] * l, 0.05]), [0., 0., 1.], 0.21, gold()); }
        }
        // crown: scrolls that fall from the peak to the corners, a shell in the middle
        let zc = |y: f32| back(y) + 0.04;
        for s in [-1.0f32, 1.0] {
            volute(m, [s * 2.62, 6.90, zc(6.9)], [-s * 0.3, 0.95, 0.], [s * 0.95, 0.3, 0.], 0.34, 2.1, 0.065);
            volute(m, [s * 0.92, 7.42, zc(7.4)], [s * 0.4, 0.9, 0.], [-s * 0.9, 0.4, 0.], 0.27, 1.9, 0.055);
            limb(m, &(0..=8).map(|k| { let t = k as f32 / 8.0; let y = mix(7.68, 7.20, t) - 0.12 * (t * PI).sin(); ([s * mix(1.02, 2.52, t), y, zc(y) + 0.05], 0.085 + 0.02 * (t * PI).sin()) }).collect::<Vec<_>>(), 7, gold(), 0.0, PLAIN, 1.0, 1);
            for t in [0.2f32, 0.45, 0.7] { let x = s * mix(1.02, 2.52, t); let y = mix(7.62, 7.15, t) - 0.12; feather(m, [x, y + 0.02, zc(y) + 0.06], [x + s * 0.16, y - 0.40, zc(y - 0.4) + 0.05], [0., 0., 1.], 0.20, gold()); }
        }
        for k in 0..9 { let a = (k as f32 - 4.0) * 0.33; feather(m, [a.sin() * 0.06, 7.10, zc(7.1) + 0.04], [a.sin() * 0.62, 7.10 + a.cos() * 0.92, zc(7.9) + 0.09], [0., 0., 1.], 0.24, gold()); }
        volute(m, [0.0, 7.04, zc(7.0) + 0.05], [1., 0., 0.], [0., 1., 0.], 0.16, 1.5, 0.06);
        for (x, y, r) in [(-w1 + 0.05, crown(1.0), 0.15f32), (w1 - 0.05, crown(1.0), 0.15), (0.0, crown(0.0), 0.12)] { let o = [x, y + 0.10, back(y) - 0.05]; limb(m, &[(o, r * 0.9), (add(o, [0., r * 0.5, 0.]), r * 0.5), (add(o, [0., r * 1.5, 0.]), r), (add(o, [0., r * 2.3, 0.]), r * 0.6), (add(o, [0., r * 3.2, 0.]), 0.0)], 10, gold(), 0.0, PLAIN, 1.0, 1); }
    });
    // three lanterns on wrought arms
    for (x, y, s) in [(-2.45f32, 8.55f32, 1.35f32), (0.0, 9.45, 1.9), (2.45, 8.55, 1.35)] {
        let y0 = crown(x / w1) - if x == 0.0 { 0.04 } else { 0.7 };
        let z = back(y0) + 0.02;
        let out = if x == 0.0 { 1.05 } else { 0.85 };
        // up, over and down to the ring
        let arm: Vec<V3> = (0..=14).map(|k| { let a = k as f32 / 14.0 * 2.6; let up = if a < PI * 0.5 { a.sin().max(0.0).powf(0.8) } else { 1.0 }; [x, y0 + (y + 0.22 - y0) * up - if a > PI * 0.5 { 0.22 * (a - PI * 0.5) / 1.03 } else { 0.0 }, z + out * (1.0 - a.cos()) / 1.857] }).collect();
        sea::bar(m, &arm, |_| [1., 0., 0.], 0.065, 0.065, iron(), 0);
        let c = [x, y0 + 0.75, z + 0.20];
        if x != 0.0 { sea::bar(m, &(0..=16).map(|k| { let t = k as f32 / 16.0; let a = t * 8.5; let r = 0.20 * (1.0 - 0.8 * t); add(c, [0., a.cos() * r, a.sin() * r]) }).collect::<Vec<_>>(), |_| [1., 0., 0.], 0.035, 0.035, iron(), 0); }
        crate::reg_magia::lantern(m, [x, y - 0.03, z + out], s, 0);
    }
}
/// Distance between the stern windows, inside and out.
const PANE: f32 = 1.14;

/// Beak: cutwater, grated platform between sweeping rails, and the swan that wears the moon.
fn beak(m: &mut Mesh) {
    let stem: Vec<V3> = (0..=10).map(|k| skin_at(0.0, BOW, mix(KEEL, 5.6, k as f32 / 10.0))).collect();
    let p: Vec<V3> = stem.iter().map(|p| [0.0, p[1], p[2] + 0.12]).collect();
    for s in [-1.0f32, 1.0] { bent(m, &p, [s, 0., 0.], 0.62, 0.18, wale_wood(), 0, 97); }
    let p: Vec<V3> = stem.iter().map(|p| [0.0, p[1], p[2] - 0.05]).collect();
    bent(m, &p, [0., 0., -1.], 0.38, 0.22, wale_wood(), 0, 98);
    // knee of the head: a slab of timbers that grows out of the stem and carries the figure
    let foot = |t: f32| [mix(-14.9, -21.0, t.powf(1.2)), mix(-1.5, 3.75, (1.0 - (t * PI * 0.5).cos()).powf(0.72))];
    let head = |t: f32| [mix(-18.2, -21.15, t), 3.35 + 0.75 * t * t];
    for s in [-1.0f32, 1.0] { m.mat = BEAM; skin(m, 18, 5, |u, v| [v * 4.9, u * 2.6], [s, 0., 0.], |u, v| { let y = mix(foot(u)[1], head(u)[1], v); if y < 0.05 { tar() } else { mul(lerp(oak(), wale_wood(), if (v * 5.0) as i32 % 2 == 0 { 0.4 } else { 0.9 }), 0.85 + 0.3 * u) } }, |u, v| { let (a, b) = (foot(u), head(u)); [s * mix(0.17, 0.11, u), mix(a[1], b[1], v), mix(a[0], b[0], v)] }); }
    bent(m, &(0..=14).map(|k| { let p = foot(k as f32 / 14.0); [0., p[1], p[0]] }).collect::<Vec<_>>(), [0., -0.6, -0.8], 0.36, 0.14, wale_wood(), 0, 96);
    // platform
    let deck = |t: f32| [mix(1.15, 0.30, t.powf(0.8)), mix(3.82, 4.10, t * t), mix(-17.7, -20.9, t)];
    m.mat = BEAM;
    for k in 0..15 { let q = deck((k as f32 + 0.5) / 15.0); block(m, Xf::at([0., q[1] - 0.05, q[2]]), [q[0] * 2.0, 0.07, 0.085], 0.01, 0.002, deck_wood(), 0, 200 + k); }
    for x in [-0.7f32, -0.25, 0.25, 0.7] { let p: Vec<V3> = (0..=6).map(|k| { let q = deck(k as f32 / 6.0); [x * q[0], q[1] - 0.09, q[2]] }).collect(); bent(m, &p, [0., 1., 0.], 0.09, 0.06, mul(oak(), 1.1), 0, 201); }
    for s in [-1.0f32, 1.0] {
        let p: Vec<V3> = (0..=8).map(|k| { let q = deck(k as f32 / 8.0); [s * q[0], q[1] - 0.04, q[2]] }).collect();
        bent(m, &p, [s, 0., 0.], 0.20, 0.10, wale_wood(), 0, 202);
        // three head rails sweep from the bow down and up again to the swan's breast
        let sweep = |a: V3, b: V3, dip: f32| move |t: f32| { let mut p = lerp(a, b, t); p[1] -= dip * (t * PI).sin() * (1.0 - 0.45 * t); p[0] = mix(a[0], b[0], t.powf(0.72)); p };
        let (h0, h1, h2) = (skin_at(s, -14.4, 5.15), skin_at(s, -14.9, 4.35), skin_at(s, -15.3, 3.35));
        let top = sweep(h0, [s * 0.30, 5.05, -21.1], 0.62);
        let mid = sweep(h1, [s * 0.30, 4.45, -21.1], 0.42);
        let low = sweep(h2, [s * 0.20, 3.85, -21.0], 0.38);
        for (f, w, t, c) in [(&top, 0.17f32, 0.13f32, rail_wood()), (&mid, 0.13, 0.10, rail_wood()), (&low, 0.17, 0.12, wale_wood())] {
            let p: Vec<V3> = (0..=16).map(|k| f(k as f32 / 16.0)).collect();
            bent(m, &p, [s, 0.1, -0.35], w, t, c, 0, 203);
            bent(m, &p, [-s, 0.1, 0.35], w, 0.05, c, 0, 203);
        }
        for k in 1..7 { let t = 0.22 + 0.105 * k as f32; post(m, low(t), add(top(t), [0., 0.05, 0.]), 0.13, 0.12, oak(), 0, 210 + k); }
        with(m, gild, |m| {
            volute(m, add(h0, [s * 0.13, -0.25, 0.04]), [0., 1., 0.], [0., 0., -1.], 0.26, 2.0, 0.05);
            volute(m, add(h2, [s * 0.12, -0.21, 0.04]), [0., 1., 0.], [0., 0., -1.], 0.22, 2.0, 0.045);
        });
        wing(m, s, 8);
    }
    swan(m, 40, 24);
}
/// One folded wing, laid along the head rails: six long feathers that overlap like shingles under a scaled shoulder.
fn wing(m: &mut Mesh, s: f32, n: usize) {
    let was = m.mat;
    m.mat = BEAM;
    let pale = lerp(rail_wood(), hex(0xcdbb98), 0.40);
    // clear of the top rail everywhere, round the breast at the shoulder
    let x = |z: f32| { let t = ((z + 14.4) / -6.7).clamp(0.0, 1.0); mix(1.95, 0.30, t.powf(0.72)) + 0.13 + 0.17 * smooth(-19.6, -20.9, z) };
    // feathers from the lowest and shortest, inside, to the uppermost and longest, outside
    for k in 0..6 {
        let f = k as f32 / 5.0;
        let (a, b) = ([mix(4.02, 4.86, f), -20.95], [mix(4.02, 5.16, f), mix(-19.05, -17.0, f)]);
        let i = m.pos.len() as u32;
        for q in 0..=n {
            let t = q as f32 / n as f32;
            let z = mix(a[1], b[1], t);
            let y = mix(a[0], b[0], t) - 0.26 * (t * PI).sin() * mix(0.4, 1.0, f);
            // full almost to the end, then a blunt point
            let w = 0.215 * mix(0.75, 1.0, smooth(0.0, 0.3, t)) * (1.0 - smooth(0.78, 1.0, t)).max(0.04).sqrt();
            let o = x(z) + 0.020 * k as f32;
            let c = mul(pale, mix(0.96, 1.06, hashf(k, 7, 961)) * mix(1.0, 0.80, t * t));
            for (j, (e, d, g)) in [(-1.0f32, 0.004f32, 0.22f32), (-0.72, 0.034, 0.92), (0.0, 0.050, 1.18), (0.16, 0.032, 0.66), (0.9, 0.006, 0.80)].into_iter().enumerate() {
                m.v([s * (o + d), y + e * w, z], norm([s, [-0.7, -0.45, 0.1, 0.3, 0.45][j], -0.12]), [0.1 + 0.2 * j as f32, z / BEAM_M + f], G0, mul(c, g));
            }
        }
        for q in 0..n as u32 { for j in 0..4u32 { let a = i + q * 5 + j; face(m, a, a + 1, a + 5); face(m, a + 1, a + 6, a + 5); } }
        // plain back, seen from the deck
        let i = m.pos.len() as u32;
        for q in 0..=2 { let t = q as f32 / 2.0; let z = mix(a[1], b[1], t); let y = mix(a[0], b[0], t) - 0.26 * (t * PI).sin() * mix(0.4, 1.0, f); let w = [0.17, 0.215, 0.03][q]; for e in [-1.0f32, 1.0] { m.v([s * (x(z) + 0.02 * k as f32), y + e * w, z], [-s, 0.1, 0.], [0.5 + 0.4 * e, z / BEAM_M], G0, mul(pale, 0.7)); } }
        for q in 0..2u32 { let a = i + q * 2; face(m, a, a + 1, a + 2); face(m, a + 1, a + 3, a + 2); }
    }
    // shoulder: rows of small round feathers cut into one swelling shield
    let i = m.pos.len() as u32;
    let (nu, nv) = (n + 3, n);
    for q in 0..=nu { for j in 0..=nv {
        let (u, v) = (q as f32 / nu as f32, j as f32 / nv as f32 * 2.0 - 1.0);
        let z = mix(-21.25, -19.35, u);
        let h = 0.60 * (1.0 - (2.0 * u - 0.72).max(0.0).powi(2) / 1.64).max(0.0).sqrt() * smooth(-0.12, 0.30, u);
        let y = 4.42 + 0.10 * u + v * h;
        let row = (u * 4.0 + 0.45 * v * v).fract();
        let bulge = (1.0 - v * v).max(0.0).sqrt() * smooth(1.0, 0.70, u);
        let scale = ((v * 3.0 + (u * 4.0 + 0.45 * v * v).floor() * 0.5) * PI).sin().abs();
        m.v([s * (x(z) + 0.05 + 0.15 * bulge - 0.02 * row - 0.62 * (1.0 - smooth(0.0, 0.30, u))), y, z], norm([s, 0.7 * v, mix(-0.5, 0.25, u)]), [v * 1.3, z / BEAM_M], G0, mul(pale, mix(1.14, 0.48, row * row * row) * mix(0.66, 1.06, scale)));
    } }
    let w = nv as u32 + 1;
    for q in 0..nu as u32 { for j in 0..nv as u32 { let a = i + q * w + j; face(m, a, a + 1, a + w); face(m, a + 1, a + w + 1, a + w); } }
    m.mat = was;
}
/// Swan of the bow: a full breast that grows out of the stem, neck in an S, grooves for feathers, a moon on her breast.
fn swan(m: &mut Mesh, nu: usize, nv: usize) {
    // height, z, half breadth, half depth
    const N: [[f32; 4]; 12] = [[2.75, -19.75, 0.13, 0.42], [3.35, -20.45, 0.30, 0.62], [3.95, -20.98, 0.47, 0.70], [4.50, -21.28, 0.54, 0.68], [5.02, -21.36, 0.48, 0.56], [5.48, -21.20, 0.37, 0.42], [5.90, -20.96, 0.29, 0.32], [6.36, -20.84, 0.225, 0.25], [6.78, -20.95, 0.190, 0.225], [7.04, -21.26, 0.175, 0.200], [7.02, -21.66, 0.150, 0.165], [6.86, -21.98, 0.090, 0.105]];
    let at = |t: f32| -> [f32; 4] {
        let x = t.clamp(0.0, 1.0) * 11.0;
        let i = (x as usize).min(10);
        let f = x - i as f32;
        let g = |j: i32| N[(i as i32 + j).clamp(0, 11) as usize];
        let (a, b, c, d) = (g(-1), g(0), g(1), g(2));
        std::array::from_fn(|k| 0.5 * (2.0 * b[k] + (c[k] - a[k]) * f + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * f * f + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * f * f * f))
    };
    // a = 0 at the front of the breast; crown of the head when the neck bows over
    let p = |t: f32, a: f32| -> V3 {
        let (q, b, d) = (at(t), at(t + 0.01), at(t - 0.01));
        let ax = norm([0., b[0] - d[0], b[1] - d[1]]);
        let front = norm([0., ax[2], -ax[1]]);
        // keel of the breast is a little sharper than its back
        add([0., q[0], q[1]], add([a.sin() * q[2], 0., 0.], mul(front, a.cos() * q[3])))
    };
    // carved plumage: long grooves down neck and breast that wander and close toward the head
    let groove = |t: f32, a: f32| { let k = (a * 7.0 + 1.1 * (t * 19.0).sin() * (a * 0.5).sin()).sin().abs(); (1.0 - smooth(0.0, 0.40, k)) * smooth(0.04, 0.16, t) * (1.0 - smooth(0.66, 0.80, t)) };
    let was = m.mat;
    m.mat = BEAM;
    let b = m.pos.len() as u32;
    let e = 0.012;
    for i in 0..=nu { for j in 0..=nv {
        let (t, a) = (i as f32 / nu as f32, j as f32 / nv as f32 * TAU);
        let c = at(t);
        let g = groove(t, a);
        let q = p(t, a);
        let n = norm(cross(sub(p(t, a + e), p(t, a - e)), sub(p((t + e).min(1.0), a), p((t - e).max(0.0), a))));
        let n = if dot(n, sub(q, [0., c[0], c[1]])) < 0.0 { mul(n, -1.0) } else { n };
        let q = sub(q, mul(n, 0.035 * g));
        // pale old paint on breast and head, bare wood below and at the back
        let c = lerp(oak(), lerp(rail_wood(), hex(0xcdbb98), 0.55), smooth(0.02, 0.22, t) * mix(0.45, 1.0, 0.5 + 0.5 * a.cos()));
        m.v(q, n, [j as f32 / nv as f32 * 3.0, t * 2.2], G0, mul(c, 1.08 - 0.52 * g));
    } }
    let w = nv as u32 + 1;
    for i in 0..nu as u32 { for j in 0..nv as u32 { let a = b + i * w + j; face(m, a, a + 1, a + w); face(m, a + 1, a + w + 1, a + w); } }
    m.mat = was;
    // long bill with the knob at its root, black bridle up to a narrow eye under a heavy brow
    let dark = hex(0x2c211e);
    limb(m, &[([0., 6.93, -21.86], 0.120), ([0., 6.84, -22.04], 0.096), ([0., 6.75, -22.22], 0.074), ([0., 6.67, -22.38], 0.062), ([0., 6.60, -22.47], 0.0)], 9, hex(0x3d271e), 0.0, PLAIN, 1.0, 1);
    m.with(PLAIN).blob([0., 6.955, -21.96], [0.050, 0.068, 0.085], 8, dark, 0.0, 1);
    for s in [-1.0f32, 1.0] {
        limb(m, &[([s * 0.066, 6.90, -21.98], 0.050), ([s * 0.104, 6.965, -21.84], 0.034), ([s * 0.132, 7.03, -21.72], 0.0)], 6, dark, 0.0, PLAIN, 1.0, 1);
        m.with(PLAIN).blob([s * 0.146, 7.065, -21.62], [0.022, 0.024, 0.044], 8, hex(0x120d0c), 0.0, 1);
        limb(m, &[([s * 0.066, 7.05, -21.90], 0.0), ([s * 0.108, 7.095, -21.77], 0.026), ([s * 0.128, 7.122, -21.62], 0.032), ([s * 0.140, 7.125, -21.46], 0.022), ([s * 0.135, 7.12, -21.30], 0.0)], 6, lerp(rail_wood(), hex(0xcdbb98), 0.35), 0.0, BEAM, 1.0, 1);
    }
    // place on the breast for a height and a way aside
    let on = |x: f32, y: f32| { let mut t = 0.2; for _ in 0..12 { t += (y - p(t, 0.0)[1]) * 0.10; } let q = at(t); let a = (x / q[2]).clamp(-0.95, 0.95).asin(); p(t, a) };
    with(m, gild, |m| {
        let moon: Vec<(V3, f32)> = (0..=22).map(|k| { let u = k as f32 / 22.0; let a = mix(-2.35, 2.35, u); let q = on(a.sin() * 0.33, 4.62 - a.cos() * 0.33); (add(q, [0., 0., -0.01]), 0.012 + 0.075 * (u * PI).sin()) }).collect();
        limb(m, &moon, 7, gold(), 0.0, PLAIN, 1.0, 1);
        crate::reg_magia::star(m, add(on(0.0, 4.72), [0., 0., -0.02]), [0., 0.12, -1.], 0.15, 0.06, gold());
        let c = at(0.66);
        limb(m, &(0..=16).map(|k| { let a = k as f32 / 16.0 * TAU; (add(p(0.66, a), mul(norm(sub(p(0.66, a), [0., c[0], c[1]])), 0.012)), 0.036) }).collect::<Vec<_>>(), 6, gold(), 0.0, PLAIN, 1.0, 1);
    });
}

/// Planking of the decks and the walls between them.
fn decks(m: &mut Mesh) {
    for (y, z) in [(MAIN, [FORE_Z - 0.2, QUARTER_Z + 0.1]), (FORE, [BOW + 0.1, FORE_Z]), (QUARTER, [QUARTER_Z, STERN])] { laid(m, y, z, 1.0, deck_wood(), 0.12, 1.25, |_, _| 0.0); }
    bulkhead(m, FORE_Z, MAIN, FORE, 1.0, None, 0.1, mul(oak(), 1.1));
    bulkhead(m, QUARTER_Z, MAIN, QUARTER, -1.0, Some((0.62, 1.98)), 0.1, mul(oak(), 1.1));
    for (z, y, f) in [(FORE_Z, FORE, 1.0f32), (QUARTER_Z, QUARTER, -1.0)] { let w = half(z, y) - 0.1; for (dy, h, t, c) in [(-0.10f32, 0.22f32, 0.14f32, wale_wood()), (-0.25, 0.08, 0.18, rail_wood())] { beam(m, [-w, y + dy, z], [w, y + dy, z], [0., 0., f], h, t, c, 0, 95); } }
    // carved posts and curved brackets carry the beam of the quarterdeck
    for x in [-1.94f32, -0.82, 0.82, 1.94] {
        pilaster(m, [x, MAIN, QUARTER_Z - 0.10], [-1., 0., 0.], QUARTER - MAIN - 0.22, 0.17, 30);
        let p: Vec<V3> = [(1.86f32, 0.08f32), (2.06, 0.13), (2.22, 0.26), (2.30, 0.42)].iter().map(|(y, d)| [x, MAIN + y, QUARTER_Z - 0.06 - d]).collect();
        for e in [-1.0f32, 1.0] { bent(m, &p, [e, 0., 0.], 0.13, 0.055, rail_wood(), 0, 31); }
    }
    { let mut d = Mesh::default(); doorway(&mut d, [0.; 3], 1.16, 1.92, 0.06, false, 0, 9); m.add(&d, Xf::yaw([0., MAIN, QUARTER_Z - 0.02], PI, [1.; 3])); }
    for s in [-1.0f32, 1.0] {
        casement(m, [s * 1.39, MAIN + 0.92, QUARTER_Z - 0.02], [-1., 0., 0.], 0.60, 0.72, 0.22, 7);
        sea::bar(m, &[[s * 0.84, MAIN + 2.18, QUARTER_Z - 0.10], [s * 0.84, MAIN + 2.30, QUARTER_Z - 0.36], [s * 0.84, MAIN + 2.22, QUARTER_Z - 0.44]], |_| [1., 0., 0.], 0.03, 0.03, iron(), 0);
        crate::reg_magia::lantern(m, [s * 0.84, MAIN + 2.20, QUARTER_Z - 0.44], 0.62, 0);
    }
}

/// Middle of the grating between main mast and cabin.
const HATCH: f32 = 3.85;
/// Fore and aft end of the ship's boat on her chocks.
const BOAT: (f32, f32) = (-5.7, -0.75);
/// Everything that stands on the open decks.
fn waist(m: &mut Mesh) {
    m.mat = BEAM;
    for k in 0..4 { let v = [([0.0f32, -0.75f32], 2.2f32), ([0.0, 0.75], 2.2), ([-1.05, 0.0], 1.4), ([1.05, 0.0], 1.4)][k]; block(m, Xf::yaw([v.0[0], MAIN, HATCH + v.0[1]], if k < 2 { 0.0 } else { PI * 0.5 }, [1.; 3]), [v.1, 0.2, 0.14], 0.02, 0.003, wale_wood(), 0, 100); }
    m.mat = PLAIN;
    m.cube([0., MAIN + 0.01, HATCH], [2.0, 0.06, 1.4], hex(0x1c1614));
    m.mat = BEAM;
    for k in 0..9 { block(m, Xf::at([-0.92 + 0.23 * k as f32, MAIN + 0.08, HATCH]), [0.08, 0.09, 1.4], 0.01, 0.0, rail_wood(), 1, 101); }
    for k in 0..6 { block(m, Xf::at([0., MAIN + 0.10, HATCH - 0.60 + 0.24 * k as f32]), [2.0, 0.09, 0.08], 0.01, 0.0, mul(rail_wood(), 0.9), 1, 102); }
    boat(m);
    // cargo in two lashed groups
    let mut spare = vec![];
    for (c, s) in cargo_barrels() { barrel(m, &mut spare, c, s); }
    for (c, s, a) in cargo_crates() { crate_(m, &mut spare, c, s, a); }
    // canvas thrown over the crates, tied down
    m.mat = CLOTH;
    let sail = |u: f32, v: f32| {
        let (x, z) = (mix(1.96, 3.86, u), mix(-1.50, 0.56, v));
        let e = (1.0 - (2.0 * u - 1.0).powi(6)) * (1.0 - (2.0 * v - 1.0).powi(6));
        let up = mix(0.75, 0.95, smooth(2.55, 2.85, x)) - 0.12 * smooth(-0.40, -0.10, z) + 0.03 * (x * 5.0 + z * 7.0).sin();
        let hem = 0.22 + 0.12 * (u * 15.0 + v * 9.0).sin();
        [x, MAIN + mix(up * hem, up, smooth(0.0, 0.42, e)), z]
    };
    skin(m, 16, 14, |u, v| [u * 0.9, v * 0.7], [0., 1., 0.], |u, v| mul(hex(0x8f8468), 0.80 + 0.25 * hashf((u * 5.0) as i32, (v * 3.0) as i32, 916)), sail);
    for v in [0.3f32, 0.7] { let p: Vec<(V3, f32)> = (0..=16).map(|k| (add(sail(k as f32 / 16.0, v), [0., 0.025, 0.]), 0.018)).collect(); m.with(PLAIN).tube(&p, 4, hemp(), 0.0, 1); }
    for y in [0.32f32, 0.62] { let p: Vec<(V3, f32)> = (0..=24).map(|k| { let (s, c) = (k as f32 / 24.0 * TAU).sin_cos(); ([-3.12 + c.signum() * c.abs().powf(0.7) * 0.70, MAIN + y, 0.62 + s.signum() * s.abs().powf(0.8) * 0.90], 0.018) }).collect(); m.with(PLAIN).tube(&p, 4, hemp(), 0.0, 1); }
    for (c, r) in [([2.6, MAIN, -5.9], 0.34f32), ([-2.9, QUARTER, 14.2], 0.30), ([2.4, QUARTER, 14.4], 0.26), ([1.9, FORE, -13.0], 0.30), ([-3.3, MAIN, -5.6], 0.28)] { coil(m, c, r); }
    // bitts round the main mast
    let mz = MASTS[1].0 + 0.55;
    for s in [-1.0f32, 1.0] { post(m, [s * 0.72, MAIN, mz], [s * 0.72, MAIN + 0.98, mz], 0.17, 0.17, rail_wood(), 0, 104); }
    for (o, t, c) in [(1.0f32, 0.09f32, rail_wood()), (-1.0, 0.03, wale_wood())] { beam(m, [-0.95, MAIN + 0.78, mz], [0.95, MAIN + 0.78, mz], [0., o, 0.], 0.16, t, c, 0, 105); }
    for k in 0..5 { let p = [-0.44 + 0.22 * k as f32, MAIN + 0.80, mz]; limb(m, &[(add(p, [0., -0.14, 0.]), 0.014), (add(p, [0., 0.10, 0.]), 0.022), (add(p, [0., 0.22, 0.]), 0.016), (add(p, [0., 0.23, 0.]), 0.0)], 6, rail_wood(), 0.0, PLAIN, 1.0, 1); if k % 2 == 0 { hank(m, add(p, [0.0, 0.06, 0.05]), 0.0, k); } }
    // belfry on the forecastle rail, with bell and bow lantern
    let bz = FORE_Z - 0.12;
    for s in [-1.0f32, 1.0] { post(m, [s * 0.42, FORE + 0.75, bz], [s * 0.38, FORE + 2.05, bz], 0.13, 0.13, rail_wood(), 0, 106); }
    let p: Vec<V3> = (0..=8).map(|k| { let u = k as f32 / 4.0 - 1.0; [u * 0.62, FORE + 1.95 + 0.20 * (1.0 - u * u), bz] }).collect();
    bent(m, &p, [0., 1., 0.], 0.30, 0.09, rail_wood(), 0, 107);
    bent(m, &p, [0., -1., 0.], 0.24, 0.05, wale_wood(), 0, 107);
    with(m, burnish, |m| sea::turned(m, [0., FORE + 1.40, bz], &[(0.20, 0.0), (0.205, 0.02), (0.165, 0.09), (0.13, 0.24), (0.11, 0.32), (0.06, 0.37), (0.03, 0.40), (0.03, 0.66)], 16, gold(), PLAIN));
    cord(m, [0., FORE + 1.42, bz], [0.03, FORE + 1.02, bz + 0.05], 0.014, 0.0, 1, hemp());
    sea::bar(m, &[[0., FORE + 2.20, bz - 0.05], [0., FORE + 2.72, bz - 0.12], [0., FORE + 2.80, bz - 0.38], [0., FORE + 2.72, bz - 0.52]], |_| [1., 0., 0.], 0.04, 0.04, iron(), 0);
    crate::reg_magia::lantern(m, [0., FORE + 2.70, bz - 0.52], 0.8, 0);
    // capstan
    let c = CAPSTAN;
    sea::turned(m, c, &[(0.52, 0.0), (0.52, 0.12), (0.30, 0.16), (0.26, 0.55), (0.34, 0.78), (0.46, 0.80), (0.46, 1.02), (0.40, 1.06), (0.0, 1.08)], 18, mul(oak(), 1.1), BEAM);
    for k in 0..6 {
        let a = k as f32 / 6.0 * TAU;
        let d = [a.cos(), 0., a.sin()];
        limb(m, &[(add(c, add(mul(d, 0.3), [0., 0.91, 0.])), 0.045), (add(c, add(mul(d, 1.45), [0., 0.91, 0.])), 0.035)], 7, rail_wood(), 0.0, BEAM, 1.0, 1);
        let q = add(c, [(a + 0.5).cos() * 0.29, 0.0, (a + 0.5).sin() * 0.29]);
        post(m, add(q, [0., 0.14, 0.]), add(q, [0., 0.76, 0.]), 0.09, 0.09, wale_wood(), 0, k);
    }
    limb(m, &(0..=40).map(|k| { let a = k as f32 / 13.0 * TAU; ([c[0] + a.cos() * 0.31, c[1] + 0.26 + 0.007 * k as f32, c[2] + a.sin() * 0.31], 0.040) }).collect::<Vec<_>>(), 5, hemp(), 0.0, PLAIN, 1.0, 1);
    // pedestal of the wheel, binnacle with its compass
    let wz = WHEEL[2];
    for s in [-1.0f32, 1.0] { let z = wz - 0.05 + s * 0.24; post(m, [0., QUARTER, z], [0., QUARTER + 1.22, z], 0.24, 0.12, rail_wood(), 0, 110); m.mat = BEAM; block(m, Xf::at([0., QUARTER, z]), [0.42, 0.16, 0.20], 0.02, 0.003, wale_wood(), 0, 112); }
    m.mat = BEAM;
    for (y, s, c) in [(0.0f32, [0.62, 0.10, 0.48], wale_wood()), (0.10, [0.54, 0.80, 0.40], oak()), (0.90, [0.66, 0.06, 0.52], rail_wood())] { block(m, Xf::at([0., QUARTER + y, wz - 1.05]), s, 0.02, 0.004, c, 0, 113); }
    let o = [0., QUARTER + 0.96, wz - 1.05];
    with(m, burnish, |m| sea::turned(m, o, &[(0.23, 0.0), (0.24, 0.05), (0.215, 0.075), (0.195, 0.07), (0.19, 0.05)], 20, gold(), PLAIN));
    sea::turned(m, o, &[(0.192, 0.05), (0.0, 0.051)], 20, hex(0xd9cba6), PLAIN);
    crate::reg_magia::star(m, add(o, [0., 0.054, 0.]), [0., 1., 0.], 0.13, 0.006, hex(0x6a3a2c));
}
/// The ship's boat between the masts: clinker planks, thwarts, oars lashed inside.
fn boat(m: &mut Mesh) {
    let (z0, z1) = BOAT;
    let y0 = MAIN + 0.30;
    let at = |s: f32, t: f32, v: f32, inn: f32| {
        let e = (2.0 * t - 1.0).abs();
        let fine = (1.0 - e.powf(2.6)).max(0.0).powf(0.62);
        let w = (0.80 * fine.max(smooth(0.80, 1.0, t) * 0.62) * v.powf(0.42) - inn).max(0.0);
        [s * w, y0 + v * (0.68 + 0.30 * e.powi(4) + 0.10 * e * e) + 0.20 * (1.0 - v) * e.powi(5) + inn * 0.8 * (1.0 - v), mix(z0, z1, t) - 0.18 * v * (1.0 - t).powi(5)]
    };
    for s in [-1.0f32, 1.0] {
        m.mat = BEAM;
        for r in 0..6 {
            let (a, b) = (r as f32 / 6.0, (r + 1) as f32 / 6.0);
            let c = mul(if r == 5 { band() } else { rail_wood() }, 0.88 + 0.22 * hashf(r, 4, 917));
            skin(m, 18, 1, |t, v| [0.1 + 0.85 * v, t * 1.9 + r as f32 * 0.3], [s, -0.3, 0.], |_, v| mul(c, mix(1.05, 0.6, v)), |t, v| { let mut p = at(s, t, mix(a, b, v).max(0.004), 0.0); p[0] += s * 0.018 * (1.0 - v); p });
        }
        skin(m, 18, 3, |t, v| [v * 3.0, t * 1.9], [-s, 0.5, 0.], |_, v| mul(rail_wood(), 0.55 + 0.45 * v), |t, v| at(s, t, v.max(0.004), 0.05));
        let p: Vec<V3> = (0..=18).map(|k| at(s, k as f32 / 18.0, 1.0, 0.02)).collect();
        bent(m, &p, [0., 1., 0.], 0.13, 0.06, mul(rail_wood(), 1.1), 0, 120);
        for k in 0..6 { let t = 0.16 + 0.13 * k as f32; let p: Vec<V3> = (0..=4).map(|q| at(s, t, 0.03 + 0.92 * q as f32 / 4.0, 0.05)).collect(); bent(m, &p, [-s, 0.5, 0.], 0.07, 0.035, oak(), 0, 121); }
        let x = s * 0.28;
        limb(m, &[([x, y0 + 0.60, z0 + 0.7], 0.035), ([x + s * 0.06, y0 + 0.63, z1 - 0.9], 0.028)], 7, mul(rail_wood(), 1.15), 0.0, BEAM, 1.0, 1);
    }
    let b = m.pos.len() as u32;
    m.mat = BEAM;
    for v in 0..=6 { for s in [-1.0f32, 1.0] { let p = at(s, 1.0, (v as f32 / 6.0).max(0.004), 0.0); m.v(p, [0., 0., 1.], [v as f32 * 0.9, p[0]], G0, mul(rail_wood(), 0.8 + 0.05 * v as f32)); } }
    for v in 0..6u32 { let a = b + v * 2; face(m, a, a + 1, a + 2); face(m, a + 1, a + 3, a + 2); }
    for t in [0.28f32, 0.50, 0.72] { let (a, b) = (at(-1.0, t, 0.72, 0.05), at(1.0, t, 0.72, 0.05)); beam(m, a, b, [0., 1., 0.], 0.24, 0.05, rail_wood(), 0, 122); beam(m, a, b, [0., -1., 0.], 0.24, 0.02, oak(), 0, 122); }
    let keel: Vec<V3> = (0..=14).map(|k| { let p = at(1.0, k as f32 / 14.0, 0.004, 0.0); [0., p[1], p[2]] }).collect();
    for e in [-1.0f32, 1.0] { bent(m, &keel, [e, 0., 0.], 0.14, 0.04, oak(), 0, 123); }
    let bow: Vec<V3> = (0..=6).map(|k| { let p = at(1.0, 0.0, k as f32 / 6.0 * 1.06, 0.0); [0., p[1], p[2] - 0.02] }).collect();
    bent(m, &bow, [0., 0., -1.], 0.09, 0.08, oak(), 0, 124);
    // chocks and lashings
    for t in [0.24f32, 0.74] {
        let z = mix(z0, z1, t);
        m.mat = BEAM;
        block(m, Xf::at([0., MAIN, z]), [1.5, 0.30, 0.20], 0.03, 0.004, wale_wood(), 0, 125);
        let g = |s: f32| add(at(s, t, 1.0, 0.0), [0., 0.08, 0.05]);
        for s in [-1.0f32, 1.0] { m.mat = BEAM; block(m, Xf { x: [0.8, s * 0.6, 0.], y: [-s * 0.6, 0.8, 0.], z: [0., 0., 1.], o: [s * 0.62, MAIN + 0.24, z] }, [0.30, 0.16, 0.20], 0.03, 0.004, wale_wood(), 0, 126); cord(m, g(s), [s * 1.02, MAIN + 0.02, z + 0.05], 0.018, 0.0, 1, hemp()); }
        cord(m, g(-1.0), g(1.0), 0.018, 0.0, 1, hemp());
    }
}
fn cargo_barrels() -> [(V3, f32); 6] { [([-3.35, MAIN, 0.2], 1.0), ([-3.35, MAIN, 1.05], 1.0), ([-2.65, MAIN, 0.6], 1.0), ([3.3, MAIN, 1.0], 1.0), ([1.62, MAIN, 6.4], 0.9), ([-1.2, FORE, -10.3], 0.8)] }
fn cargo_crates() -> [(V3, f32, f32); 4] { [([3.30, MAIN, -0.85], 0.80, 0.1), ([3.32, MAIN, 0.02], 0.66, 0.3), ([2.48, MAIN, -0.62], 0.62, -0.2), ([-1.62, MAIN, 6.4], 0.7, 0.05)] }

const STAYS: [(V3, V3, f32); 6] = [([0.0, 21.0, -7.5], [0., 10.4, -24.0], 0.028), ([0., 16.2, -7.8], [0., 7.15, -19.0], 0.028), ([0., 25.6, 1.4], [0., 20.4, -7.4], 0.026), ([0., 13.8, 1.2], [0., 4.2, -8.8], 0.032), ([0., 16.4, 12.8], [0., 15.3, 1.8], 0.024), ([0., 8.9, -21.7], [0., 2.4, -18.6], 0.026)];
/// Masts, tops, bowsprit, shrouds with ratlines, stays.
/// The bobstay comes down in two legs, one on each side of the swan, to eyes on the bow.
fn bobstay(m: &mut Mesh, sag: f32) {
    for s in [-1.0f32, 1.0] {
        let q = skin_at(s, -15.15, 3.15);
        line(m, [s * 0.10, 10.3, -23.9], add(q, [s * 0.10, 0.06, -0.10]), 0.026, sag);
        limb(m, &[(add(q, [s * -0.05, 0., 0.]), 0.075), (add(q, [s * 0.09, 0.03, -0.06]), 0.06), (add(q, [s * 0.13, 0.08, -0.12]), 0.035)], 6, iron(), 0.0, PLAIN, 1.0, 1);
    }
}
fn masts(m: &mut Mesh) {
    let w = hex(0x8a6546);
    for (k, (z, h, y0)) in MASTS.into_iter().enumerate() {
        let r = [0.34f32, 0.40, 0.25][k];
        let at = |y: f32| r * mix(1.06, 0.34, ((y - y0) / (h - y0)).clamp(0.0, 1.0).powf(1.5));
        let mut p: Vec<(V3, f32)> = (0..=10).map(|q| { let y = mix(y0 - 0.2, h, q as f32 / 10.0); ([0., y, z], at(y)) }).collect();
        p.push(([0., h + 0.02, z], 0.0));
        limb(m, &p, 14, w, 0.015, BEAM, 1.0, k as u32);
        for q in 0..5 { let y = mix(y0 + 1.6, h * 0.92, q as f32 / 4.0); let rr = at(y); limb(m, &[([0., y - 0.09, z], rr), ([0., y - 0.07, z], rr + 0.035), ([0., y + 0.07, z], rr + 0.035), ([0., y + 0.09, z], rr)], 12, iron(), 0.0, PLAIN, 1.0, 1); }
        // boot at the deck
        sea::turned(m, [0., if k == 2 { QUARTER } else { y0 }, z], &[(r + 0.20, 0.0), (r + 0.19, 0.10), (r + 0.06, 0.24), (r * 0.9, 0.26)], 16, wale_wood(), BEAM);
        with(m, gild, |m| m.with(PLAIN).blob([0., h + 0.10, z], [0.17, 0.13, 0.17], 12, gold(), 0.0, 1));
        if k == 2 {
            for s in [-1.0f32, 1.0] { for (q, zz) in [13.2f32, 13.8, 14.4].into_iter().enumerate() {
                let low = [s * (half(zz, rail(zz)) + 0.14), side_top(zz) - 0.25, zz + 0.5];
                let head = [s * 0.14, 14.8, z + 0.04 * q as f32];
                let a = deadeyes(m, low, head);
                line(m, a, head, 0.025, 0.0);
                m.mat = BEAM;
                if q == 1 { block(m, Xf::at([low[0] - s * 0.10, low[1] - 0.10, low[2]]), [0.34, 0.08, 1.7], 0.02, 0.003, wale_wood(), 0, 121); }
            } }
            continue;
        }
        let (t, br) = TOPS[k];
        // the top: planked platform on brackets, low rail of turned posts
        sea::turned(m, [0., t, z], &[(at(t), -0.62), (br * 0.55, -0.22), (br * 0.92, -0.02), (br, 0.0), (br, 0.10), (br * 0.94, 0.12), (0.2, 0.12)], 24, mul(oak(), 1.05), BEAM);
        for q in 0..8 { let a = (q as f32 + 0.5) / 8.0 * TAU; let d = [a.cos(), 0., a.sin()]; post(m, add([0., t - 0.72, z], mul(d, at(t))), add([0., t - 0.04, z], mul(d, br * 0.9)), 0.08, 0.10, wale_wood(), 0, q); }
        for q in 0..14 { let a = q as f32 / 14.0 * TAU; baluster(m, [a.cos() * br * 0.93, t + 0.10, z + a.sin() * br * 0.93], 0.82); }
        limb(m, &(0..=28).map(|q| { let a = q as f32 / 28.0 * TAU; ([a.cos() * br * 0.95, t + 0.94, z + a.sin() * br * 0.95], 0.052) }).collect::<Vec<_>>(), 5, rail_wood(), 0.0, BEAM, 1.0, 1);
        for s in [-1.0f32, 1.0] {
            // lower shrouds from the channel on the side to the mast under the top
            const N: usize = 6;
            const GAP: f32 = 0.52;
            let y = sheer(z) - 0.10;
            let low = |q: usize| { let zz = z + 0.35 + GAP * q as f32; [s * (skin_at(1.0, zz, y)[0] + 0.42), y + 0.10, zz] };
            let head = |q: usize| [s * (at(t) + 0.03), t - 0.45 - 0.05 * q as f32, z + 0.10 + 0.03 * q as f32];
            let foot: Vec<V3> = (0..N).map(|q| deadeyes(m, low(q), head(q))).collect();
            for q in 0..N { line(m, foot[q], head(q), 0.022, 0.0); line(m, low(q), skin_at(s, low(q)[2], y - 1.15), 0.024, 0.0); }
            let (a, b) = (low(0), low(N - 1));
            m.mat = BEAM;
            block(m, Xf::yaw([(a[0] + b[0]) * 0.5 - s * 0.21, y - 0.05, (a[2] + b[2]) * 0.5], (b[0] - a[0]).atan2(b[2] - a[2]), [1.; 3]), [0.56, 0.10, GAP * N as f32 + 0.25], 0.02, 0.003, wale_wood(), 0, 120);
            let n = ((t - y - 1.4) / 0.40) as usize;
            for r in 0..n { let u = r as f32 / n as f32 * 0.93; cord(m, lerp(foot[0], head(0), u), lerp(foot[N - 1], head(N - 1), u), 0.012, 0.03, 3, rope()); }
            // topmast shrouds from the rim of the top to the head
            let peak = [20.2f32, 24.6][k];
            let f2 = |q: usize| { let a = 0.12 + 0.36 * q as f32; [s * a.cos() * (br + 0.02), t + 0.05, z + a.sin() * (br + 0.02)] };
            let h2 = |q: usize| [s * (at(peak) + 0.02), peak - 0.04 * q as f32, z + 0.04 * q as f32];
            for q in 0..4 { line(m, f2(q), h2(q), 0.017, 0.0); line(m, f2(q), [s * at(t - 1.3), t - 1.3, z + 0.05 * q as f32], 0.018, 0.0); }
            let n = ((peak - t) / 0.42) as usize;
            for r in 2..n - 1 { let u = r as f32 / n as f32; cord(m, lerp(f2(0), h2(0), u), lerp(f2(3), h2(3), u), 0.011, 0.02, 2, rope()); }
        }
    }
    // bowsprit, lashed to the stem, and the stays that hold it all together
    let tip = [0.0f32, 10.4, -24.0];
    let on = |z: f32| 10.4 - (z + 24.0) * 0.652;
    let mut p: Vec<(V3, f32)> = (0..=10).map(|k| { let t = k as f32 / 10.0; let z = mix(-13.3, -24.0, t); ([0., on(z), z], mix(0.33, 0.10, t.powf(1.4))) }).collect();
    p.push((add(tip, [0., 0.02, -0.02]), 0.0));
    limb(m, &p, 12, w, 0.02, BEAM, 1.0, 4);
    for q in 0..7 { let z = -18.42 + 0.070 * q as f32; let y = on(z); limb(m, &(0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; ([a.sin() * mix(0.17, 0.33, 0.5 + 0.5 * a.cos()), y - 0.40 + a.cos() * 0.70, z + 0.12 * a.cos()], 0.036) }).collect::<Vec<_>>(), 4, hemp(), 0.0, PLAIN, 1.0, 1); }
    for (a, b, r) in STAYS { line(m, a, b, r, 0.06); }
    bobstay(m, 0.06);
    for s in [-1.0f32, 1.0] { for (h, z0, z1) in [(24.8f32, 1.5f32, 6.0f32), (20.4, -7.5, -3.3)] { let y = sheer(z1); let head = [s * 0.12, h, z0 + 0.1]; let a = deadeyes(m, [s * (half(z1, y) + 0.22), y - 0.05, z1], head); line(m, a, head, 0.024, 0.0); } }
}

/// The captain's cabin under the quarterdeck, lit by its own lamps. A wizard's: charts, brass, books.
pub fn cabin() -> Mesh {
    let mut m = Mesh::default();
    let m = &mut m;
    let (z0, z1) = (QUARTER_Z + 0.03, STERN - 0.12);
    let ceil = QUARTER - 0.17;
    let (dark, wall) = (hex(0x3b2e27), hex(0x4f3d32));
    let red = hex(0x6d3029);
    // daylight of the five windows lies on the floor
    let glow = |x: f32, z: f32| {
        let v = (z - 12.45) / 1.75;
        if !(0.0..=1.0).contains(&v) { return 0.0; }
        let x = x + (z1 - z) * 0.22;
        let k = (x / PANE).round().clamp(-2.0, 2.0);
        let d = (x - k * PANE).abs();
        let w = 0.33 * smooth(0.0, 0.25, v).sqrt();
        if d < w && d > 0.03 && (v - 0.42).abs() > 0.03 { 0.85 } else { 0.0 }
    };
    laid(m, MAIN + 0.004, [z0, z1], 1.0, hex(0x70594a), 0.18, 0.40, glow);
    laid(m, ceil, [z0, z1], -1.0, hex(0x4a3b33), 0.18, 0.9, |_, _| 0.0);
    for s in [-1.0f32, 1.0] {
        strakes(m, s, [z0, z1], |_| MAIN, |_| ceil, 8, 0.24, |_, y, _| if y < MAIN + 0.9 { dark } else { wall }, 77);
        let at = |z: f32, y: f32, d: f32| [s * (half(z, y) - 0.24 - d), y, z];
        for (y, w, t) in [(MAIN + 0.95, 0.11f32, 0.07f32), (MAIN + 0.12, 0.20, 0.05), (ceil - 0.10, 0.16, 0.10)] { let p: Vec<V3> = (0..=6).map(|k| at(mix(z0, z1, k as f32 / 6.0), y, 0.0)).collect(); bent(m, &p, [-s, 0., 0.], w, t, rail_wood(), 0, 5); }
        for k in 0..6 { let z = z0 + 0.6 + 1.5 * k as f32; let p = [at(z, MAIN, 0.0), at(z, 3.4, 0.0), at(z, ceil - 0.35, 0.02), at(z, ceil, 0.42)]; bent(m, &p, [-s, 0., 0.], 0.17, 0.10, dark, 0, 6); }
    }
    bulkhead(m, z0, MAIN, ceil, 1.0, Some((0.62, 1.98)), 0.2, wall);
    stern_wall(m, z1, ceil, wall);
    for k in 0..7 { let z = z0 + 0.5 + 1.15 * k as f32; let w = half(z, 4.4) - 0.24; beam(m, [-w, ceil, z], [w, ceil, z], [0., -1., 0.], 0.20, 0.17, hex(0x4a3226), 0, k); }
    // the mizzen stands on a carved beam in the deck above
    let mz = MASTS[2].0;
    let w = half(mz, 4.4) - 0.24;
    let p: Vec<V3> = (0..=8).map(|k| { let u = k as f32 / 4.0 - 1.0; [u * w, ceil - 0.02 - 0.10 * (u * u), mz] }).collect();
    bent(m, &p, [0., -1., 0.], 0.44, 0.26, dark, 0, 2);
    for e in [-1.0f32, 1.0] { bent(m, &p.iter().map(|q| add(*q, [0., -0.11, e * 0.225])).collect::<Vec<_>>(), [0., 0., e], 0.07, 0.04, rail_wood(), 0, 3); }
    for s in [-1.0f32, 1.0] { let q: Vec<V3> = [(1.0f32, 0.95f32), (0.985, 0.62), (0.93, 0.36), (0.80, 0.24)].iter().map(|(u, d)| [s * (half(mz, ceil - d) - 0.24) * u, ceil - d, mz]).collect(); bent(m, &q, [-s, -0.5, 0.], 0.20, 0.10, dark, 0, 4); }
    with(m, gild, |m| { crate::reg_magia::star(m, [0., ceil - 0.17, mz - 0.235], [0., 0., -1.], 0.10, 0.03, gold()); for s in [-1.0f32, 1.0] { volute(m, [s * 0.36, ceil - 0.17, mz - 0.235], [-s, 0., 0.], [0., -1., 0.], 0.075, 1.6, 0.016); } });
    // window seat with cushions, curtains drawn aside, a valance of the same cloth
    m.mat = BEAM;
    block(m, Xf::at([0., MAIN, z1 - 0.32]), [5.2, 0.42, 0.60], 0.02, 0.004, dark, 0, 8);
    for k in 0..5 { block(m, Xf::at([-2.08 + 1.04 * k as f32, MAIN + 0.06, z1 - 0.63]), [0.92, 0.30, 0.03], 0.01, 0.002, wall, 0, 9); }
    m.mat = CLOTH;
    for k in 0..4 { block(m, Xf::at([-1.95 + 1.3 * k as f32, MAIN + 0.42, z1 - 0.32]), [1.26, 0.13, 0.56], 0.055, 0.012, mul(red, 0.9 + 0.12 * (k % 2) as f32), 0, 9 + k); }
    for (x, w, a) in [(-1.6f32, 0.42f32, 0.3f32), (-1.15, 0.36, -0.2), (1.75, 0.44, 0.15)] { let c = if w > 0.4 { hex(0x2f4654) } else { hex(0x9a8258) }; block(m, Xf { x: [a.cos(), a.sin(), 0.], y: [-a.sin() * 0.95, a.cos() * 0.95, 0.31], z: [0., -0.31, 0.95], o: [x, MAIN + 0.55, z1 - 0.24] }, [w, w * 0.85, 0.15], 0.07, 0.01, c, 0, 14); }
    let drape = |m: &mut Mesh, x0: f32, x1: f32, y0: f32, y1: f32, z: f32, tie: f32| { let was = m.mat; m.mat = CLOTH; { skin(m, 26, 10, |u, v| [u, v], [0., 0., -1.], |u, v| mul(red, (0.72 + 0.42 * (0.5 + 0.5 * (u * 34.0).cos())) * mix(1.0, 0.85, v)), |u, v| { let pull = tie * (-(v - 0.62f32).powi(2) * 16.0).exp(); let c = if x0.abs() > x1.abs() { x0 } else { x1 }; [mix(mix(x0, x1, u), c, pull), mix(y1, y0, v), z + 0.045 * (u * 34.0).sin() * (1.0 - 0.5 * pull)] }); } m.mat = was; };
    for s in [-1.0f32, 1.0] { drape(m, s * 3.02, s * 2.42, MAIN + 0.5, ceil - 0.06, z1 - 0.12, 0.55); }
    drape(m, -2.95, 2.95, ceil - 0.30, ceil - 0.02, z1 - 0.16, 0.0);
    rug(m, [0., MAIN + 0.012, 10.35], 2.05);
    desk(m, [0., MAIN, 9.95]);
    sea::chair(m, Xf::yaw([0.12, MAIN, 11.32], PI + 0.18, [1.; 3]), 0);
    for s in [-1.0f32, 1.0] { let mut b = Mesh::default(); sea::bookcase(&mut b, 0, if s > 0.0 { 3 } else { 8 }); for y in [1.40f32, 1.80, 2.18, 2.51] { sea::bar(&mut b, &[[-0.88, y, 0.13], [0.88, y, 0.13]], |_| [0., 0., 1.], 0.014, 0.014, sea::brass(), 1); } m.add(&b, Xf { x: [0., 0., -s * 0.84], y: [0., 0.80, 0.], z: [-s * 0.84, 0., 0.], o: [s * (half(9.3, 3.0) - 0.50), MAIN, 9.3] }); }
    // berth to starboard behind a drawn curtain
    let bx = half(12.6, 2.6) - 0.85;
    m.mat = BEAM;
    block(m, Xf::at([bx, MAIN, 12.55]), [1.1, 0.42, 2.15], 0.03, 0.004, wall, 0, 20);
    for k in 0..2 { block(m, Xf::at([bx - 0.555, MAIN + 0.07, 12.02 + 1.06 * k as f32]), [0.03, 0.27, 0.96], 0.01, 0.002, rail_wood(), 0, 23); }
    for z in [11.45f32, 13.65] { block(m, Xf::at([bx, MAIN, z]), [1.16, if z < 12.0 { 0.75 } else { 1.15 }, 0.08], 0.02, 0.004, dark, 0, 21); }
    m.mat = CLOTH;
    block(m, Xf::at([bx, MAIN + 0.42, 12.55]), [0.98, 0.17, 2.05], 0.07, 0.01, hex(0xcfc3aa), 0, 22);
    block(m, Xf::at([bx, MAIN + 0.47, 12.2]), [1.06, 0.16, 1.40], 0.07, 0.018, red, 0, 23);
    block(m, Xf::at([bx, MAIN + 0.50, 12.80]), [1.07, 0.15, 0.26], 0.06, 0.012, hex(0xcfc3aa), 0, 24);
    m.blob([bx, MAIN + 0.68, 13.3], [0.36, 0.12, 0.22], 14, hex(0xe6dcc6), 0.06, 2);
    // sea chest to port, iron bound
    let cx = -(half(12.4, 2.6) - 0.70);
    m.mat = BEAM;
    block(m, Xf::at([cx, MAIN, 12.4]), [0.66, 0.44, 1.1], 0.03, 0.004, hex(0x6a4630), 0, 24);
    limb(m, &[([cx, MAIN + 0.44, 11.86], 0.0), ([cx, MAIN + 0.44, 11.86], 0.32), ([cx, MAIN + 0.44, 12.94], 0.32), ([cx, MAIN + 0.44, 12.94], 0.0)], 18, hex(0x744d34), 0.0, BEAM, 1.0, 2);
    for z in [11.95f32, 12.4, 12.85] { sea::bar(m, &(0..=12).map(|k| { let a = k as f32 / 12.0 * PI; [cx + a.cos() * 0.335, MAIN + 0.44 + a.sin() * 0.335, z] }).collect::<Vec<_>>(), |_| [0., 0., 1.], 0.05, 0.02, iron(), 0); }
    // chart nailed above it, bottles and instruments on a shelf
    let hang = |z: f32, y: f32, d: f32| [-(half(z, y) - 0.25 - d), y, z];
    { let mut c = Mesh::default(); sea::chart(&mut c, 1.25, 0.85, 1);
        // coasts, courses and a wind rose in ink
        let ink = hex(0x5a3d26);
        c.mat = PLAIN;
        for (x, z, r, q) in [(-0.34f32, 0.06f32, 0.17f32, 1i32), (0.10, -0.14, 0.12, 2), (0.36, 0.17, 0.09, 3), (-0.05, 0.24, 0.05, 4)] {
            for (k, col) in [(1.0f32, ink), (0.88, hex(0xb08d58))] {
                let y = 0.026 + 0.004 * (1.0 - k) * 8.0;
                let o = c.v([x, y, z], [0., 1., 0.], [0.; 2], G0, col);
                let p: Vec<u32> = (0..22).map(|j| { let a = j as f32 / 22.0 * TAU; let w = r * k * (0.72 + 0.5 * hashf(j / 2, q, 931) + 0.2 * (a * 2.0 + q as f32).sin()); c.v([x + a.sin() * w * 1.25, y, z + a.cos() * w], [0., 1., 0.], [0.; 2], G0, col) }).collect();
                for j in 0..22 { face(&mut c, o, p[j], p[(j + 1) % 22]); }
            }
        }
        for (a, b) in [([-0.12f32, 0.12f32], [0.24f32, 0.02f32]), ([0.02, 0.02], [0.30, -0.28]), ([-0.52, -0.26], [0.02, -0.28])] { sea::bar(&mut c, &[[a[0], 0.028, a[1]], [b[0], 0.028, b[1]]], |_| [0., 1., 0.], 0.007, 0.004, hex(0x7a2f28), 1); }
        crate::reg_magia::star(&mut c, [0.46, 0.03, -0.26], [0., 1., 0.], 0.10, 0.006, hex(0x7a2f28)); m.add(&c, Xf { x: [0., 0., -1.], y: [0.99, -0.10, 0.], z: [-0.10, -0.99, 0.], o: hang(11.38, 3.75, 0.06) }); }
    m.mat = BEAM;
    let sh = hang(14.0, 3.45, 0.13);
    block(m, Xf::at(sh), [0.28, 0.05, 1.25], 0.01, 0.002, rail_wood(), 0, 25);
    let mut g = Rng::new(91);
    for k in 0..5 { sea::trinket(m, add(sh, [0.0, 0.05, -0.48 + 0.24 * k as f32]), [0, 4, 0, 1, 3][k], &mut g); }
    // perch for whoever flies in at night
    let p = [-1.75f32, MAIN, 11.6];
    with(m, burnish, |m| { sea::turned(m, p, &[(0.20, 0.0), (0.21, 0.03), (0.06, 0.07), (0.022, 0.12), (0.020, 1.30), (0.035, 1.33), (0.0, 1.36)], 12, gold(), PLAIN); sea::bar(m, &(0..=16).map(|k| { let a = k as f32 / 16.0 * TAU; add(p, [a.sin() * 0.22, 1.56 - a.cos() * 0.22, 0.]) }).collect::<Vec<_>>(), |_| [0., 0., 1.], 0.02, 0.02, gold(), 0); });
    limb(m, &[(add(p, [-0.20, 1.44, 0.]), 0.028), (add(p, [0.20, 1.44, 0.]), 0.028)], 7, rail_wood(), 0.0, BEAM, 1.0, 1);
    crate::reg_magia::lantern(m, [LAMPS[0][0], ceil - 0.10, LAMPS[0][2]], 0.58, 0);
    sea::candle(m, [cx, MAIN + 0.76, 12.4], 0.18);
    sea::candle(m, [-2.35, MAIN + 0.55, z1 - 0.3], 0.14);
    std::mem::take(m)
}
/// Wall with five real openings: the panes outside face the sea, so from here one looks straight through them.
fn stern_wall(m: &mut Mesh, z: f32, ceil: f32, col: C3) {
    let (hw, sill, h, arch) = (0.36f32, 2.98f32, 0.98f32, 0.28f32);
    let mut xs: Vec<(f32, Option<f32>)> = vec![];
    let w = half(z, 3.6) - 0.2;
    xs.push((-w, None));
    for k in -2..=2i32 { for q in 0..=10 { let t = q as f32 / 5.0 - 1.0; xs.push((k as f32 * PANE + t * hw, Some(sill + h + arch * crate::kit::ogive(t)))); } }
    xs.push((w, None));
    let was = m.mat;
    m.mat = BEAM;
    let mut sheet4 = |p: [V3; 4], n: V3, c: C3| { let i = m.pos.len() as u32; for q in p { m.v(q, n, [(q[1] + q[2] * 0.7) * 1.7, q[0] / BEAM_M], G0, c); } face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3); };
    let n = [0., 0., -1.];
    let deep = z + 0.34;
    for e in xs.windows(2) {
        let ((xa, a), (xb, b)) = (e[0], e[1]);
        match (a, b) {
            (Some(a), Some(b)) if xb - xa < 0.2 => {
                sheet4([[xa, MAIN, z], [xb, MAIN, z], [xb, sill, z], [xa, sill, z]], n, mul(col, 0.8));
                sheet4([[xa, a, z], [xb, b, z], [xb, ceil, z], [xa, ceil, z]], n, mul(col, 0.9));
                sheet4([[xa, sill, z], [xb, sill, z], [xb, sill, deep], [xa, sill, deep]], [0., 1., 0.], mul(rail_wood(), 1.2));
                sheet4([[xa, a, z], [xb, b, z], [xb, b, deep], [xa, a, deep]], [0., -1., 0.], mul(col, 0.7));
            }
            _ => {
                // the outer panels follow the sides of the ship
                let side = |x: f32, own: Option<f32>, y: f32| if own.is_some() { x } else { x.signum() * (half(z, y) - 0.2) };
                for r in 0..8 { let (y0, y1) = (mix(MAIN, ceil, r as f32 / 8.0), mix(MAIN, ceil, (r + 1) as f32 / 8.0)); if a.is_some() && b.is_some() && r > 0 { break; } let (y0, y1) = if a.is_some() && b.is_some() { (MAIN, ceil) } else { (y0, y1) }; sheet4([[side(xa, a, y0), y0, z], [side(xb, b, y0), y0, z], [side(xb, b, y1), y1, z], [side(xa, a, y1), y1, z]], n, mul(col, 0.85)); }
                if a.is_some() { sheet4([[xa, sill, z], [xa, sill + h, z], [xa, sill + h, deep], [xa, sill, deep]], [-1., 0., 0.], mul(rail_wood(), 0.9)); }
                if b.is_some() { sheet4([[xb, sill, z], [xb, sill + h, z], [xb, sill + h, deep], [xb, sill, deep]], [1., 0., 0.], mul(rail_wood(), 0.9)); }
            }
        }
    }
    m.mat = was;
    for k in -2..=2i32 {
        let x = k as f32 * PANE;
        let mut p = vec![[x - hw - 0.05, sill - 0.05, z]];
        for q in 0..=10 { let t = q as f32 / 5.0 - 1.0; p.push([x + t * (hw + 0.05), sill + h + (arch + 0.05) * crate::kit::ogive(t), z]); }
        p.push([x + hw + 0.05, sill - 0.05, z]);
        bent(m, &p, n, 0.11, 0.07, rail_wood(), 0, 40);
        let zz = z + 0.20;
        let lead = hex(0x2c2826);
        sea::bar(m, &[[x, sill, zz], [x, sill + h + arch, zz]], |_| n, 0.045, 0.05, rail_wood(), 1);
        sea::bar(m, &[[x - hw, sill + h * 0.62, zz], [x + hw, sill + h * 0.62, zz]], |_| n, 0.035, 0.04, rail_wood(), 1);
        for q in 1..4 { let t = q as f32 / 4.0; for s in [-1.0f32, 1.0] { sea::bar(m, &[[x + s * hw * t, sill, zz], [x + s * hw * t, sill + h + arch * crate::kit::ogive(t), zz]], |_| n, 0.010, 0.012, lead, 1); } }
        for q in 1..6 { let y = sill + h * q as f32 / 5.0 * 1.02; sea::bar(m, &[[x - hw, y, zz], [x + hw, y, zz]], |_| n, 0.010, 0.012, lead, 1); }
    }
}
/// Round rug: petrol field, cream star and rings, oxblood border with darts and a fringe.
fn rug(m: &mut Mesh, c: V3, r: f32) {
    let was = m.mat;
    m.mat = CLOTH;
    let (field, cream, red, ochre) = (hex(0x2f4654), hex(0xc9b48c), hex(0x7a2e2a), hex(0x9a7440));
    let mut put = |t: f32, a: f32, h: f32, col: C3| { let (x, z) = (a.sin() * t * r, a.cos() * t * r); m.v([c[0] + x, c[1] + h, c[2] + z], [0., 1., 0.], [x * 0.7, z * 0.7], G0, mul(col, 0.90 + 0.30 * grad(x * 1.3, z * 1.3, 921, 0))) };
    let mut tri = vec![];
    let n = 64;
    for (t0, t1, col) in [(0.0f32, 0.50f32, field), (0.50, 0.72, mul(field, 0.78)), (0.72, 0.75, ochre), (0.75, 0.91, red), (0.91, 0.94, cream), (0.94, 1.0, mul(red, 0.75))] { for k in 0..n {
        let (a, b) = (k as f32 / n as f32 * TAU, (k + 1) as f32 / n as f32 * TAU);
        let q = [put(t0, a, 0.0, col), put(t1, a, 0.0, col), put(t1, b, 0.0, col), put(t0, b, 0.0, col)];
        tri.push([q[0], q[1], q[2]]);
        if t0 > 0.0 { tri.push([q[0], q[2], q[3]]); }
    } }
    // pointed shapes: tips at t1, foot at t0, half as wide as `w`
    for (count, t0, t1, w, h, col) in [(8, 0.0f32, 0.46f32, 0.20f32, 0.004f32, cream), (8, 0.0, 0.30, 0.16, 0.006, red), (24, 0.52, 0.70, 0.075, 0.003, ochre), (32, 0.76, 0.90, 0.055, 0.003, cream)] { for k in 0..count {
        let a = k as f32 / count as f32 * TAU;
        let long = if count == 8 && k % 2 == 1 { 0.78 } else { 1.0 };
        let mid = mix(t0, t1, 0.42);
        let side = w * 0.5 / mid;
        let q = [put(t0, a, h, col), put(mid * long, a - side, h, col), put(t1 * long, a, h, col), put(mid * long, a + side, h, mul(col, 0.8))];
        tri.push([q[0], q[1], q[2]]); tri.push([q[0], q[2], q[3]]);
    } }
    for k in 0..n * 2 { let a = (k as f32 + 0.5) / (n * 2) as f32 * TAU; let q = [put(0.995, a - 0.013, 0.001, cream), put(0.995, a + 0.013, 0.001, cream), put(1.045, a, 0.0, cream)]; tri.push(q); }
    for t in tri { face(m, t[0], t[1], t[2]); }
    m.mat = was;
}
/// Broad desk; the captain sits aft of it and faces the door.
fn desk(m: &mut Mesh, o: V3) {
    let mut d = Mesh::default();
    let q = &mut d;
    let (c, k) = (hex(0x6e4a34), hex(0x8f6b49));
    q.mat = BEAM;
    for s in [-1.0f32, 1.0] {
        block(q, Xf::at([s * 0.68, 0.08, 0.]), [0.50, 0.62, 0.80], 0.02, 0.003, c, 0, 1);
        block(q, Xf::at([s * 0.68, 0.0, 0.]), [0.56, 0.09, 0.86], 0.02, 0.003, mul(c, 0.7), 0, 2);
        for r in 0..3 { block(q, Xf::at([s * 0.68, 0.13 + 0.19 * r as f32, 0.40]), [0.42, 0.165, 0.03], 0.01, 0.002, k, 0, 3 + r); }
        for z in [-0.40f32] { block(q, Xf::at([s * 0.68, 0.14, z]), [0.40, 0.50, 0.03], 0.02, 0.002, k, 0, 7); }
    }
    block(q, Xf::at([0., 0.20, -0.30]), [0.90, 0.48, 0.05], 0.01, 0.003, c, 0, 8);
    block(q, Xf::at([0., 0.70, 0.]), [1.96, 0.035, 0.98], 0.012, 0.002, mul(c, 0.8), 0, 9);
    for r in 0..4 { block(q, Xf::at([0., 0.735, -0.375 + 0.25 * r as f32]), [2.04, 0.05, 0.248], 0.014, 0.003, mul(k, [1.05, 0.95, 1.0, 0.92][r]), 0, 10 + r as u32); }
    with(q, burnish, |q| for s in [-1.0f32, 1.0] { for r in 0..3 { q.with(PLAIN).blob([s * 0.68, 0.21 + 0.19 * r as f32, 0.43], [0.022, 0.018, 0.02], 7, gold(), 0.0, 1); } });
    with(q, gild, |q| for s in [-1.0f32, 1.0] { volute(q, [s * 0.68, 0.40, -0.43], [0., 1., 0.], [s, 0., 0.], 0.13, 1.8, 0.018); feather(q, [s * 0.10, 0.44, -0.335], [s * 0.36, 0.52, -0.34], [0., 0., -1.], 0.10, gold()); });
    // open chart held down by brass, dividers across it, books, ink, a glass
    let y = 0.785;
    { let mut p = Mesh::default(); sea::chart(&mut p, 1.24, 0.80, 0); q.add(&p, Xf::yaw([-0.08, y, 0.02], PI + 0.06, [1., 0.55, 1.])); }
    with(q, burnish, |q| {
        for (x, z) in [(-0.62f32, 0.34f32), (0.46, -0.32), (0.44, 0.36)] { sea::turned(q, [x, y + 0.012, z], &[(0.035, 0.0), (0.038, 0.012), (0.012, 0.03), (0.016, 0.045), (0.0, 0.05)], 10, gold(), PLAIN); }
        for s in [-1.0f32, 1.0] { limb(q, &[([0.02 + s * 0.06, y + 0.016, 0.16], 0.003), ([0.05, y + 0.025, -0.04], 0.007), ([0.05, y + 0.030, -0.055], 0.011), ([0.05, y + 0.030, -0.07], 0.0)], 5, gold(), 0.0, PLAIN, 1.0, 1); }
        limb(q, &[([-0.55, y + 0.05, -0.36], 0.0), ([-0.55, y + 0.05, -0.36], 0.028), ([-0.36, y + 0.05, -0.38], 0.028), ([-0.36, y + 0.05, -0.38], 0.035), ([-0.15, y + 0.05, -0.40], 0.036), ([-0.14, y + 0.05, -0.40], 0.044), ([0.08, y + 0.05, -0.42], 0.046), ([0.08, y + 0.05, -0.42], 0.0)], 12, gold(), 0.0, PLAIN, 1.0, 1);
    });
    let mut g = Rng::new(17);
    for (x, z, h, a, w) in [(0.78f32, 0.22f32, 0.0f32, 0.2f32, 0.24f32), (0.79, 0.21, 0.052, -0.15, 0.21), (0.77, 0.23, 0.10, 0.5, 0.19)] { crate::reg_magia::book(q, [x, y + h, z], a, w, w * 1.35, 0.048, [hex(0x5a2a26), hex(0x2f4a48), hex(0x6a4a2a)][(h * 20.0) as usize % 3]); }
    sea::trinket(q, [0.80, y, -0.26], 4, &mut g);
    sea::trinket(q, [-0.86, y, -0.22], 1, &mut g);
    sea::candle(q, [-0.84, y, 0.18], 0.17);
    sea::turned(q, [-0.70, y, 0.05], &[(0.04, 0.0), (0.045, 0.02), (0.03, 0.06), (0.018, 0.065), (0.0, 0.05)], 9, hex(0x2f3a48), PLAIN);
    quill(q, [-0.70, y + 0.05, 0.05], [-0.60, y + 0.30, 0.10], [0., 0., -1.], 0.05, hex(0xe8e2d2));
    m.add(&d, Xf::at(o));
}

/// Steering wheel, axle along Z through the origin.
pub fn wheel() -> Mesh {
    let mut m = Mesh::default();
    let c = rail_wood();
    let ring = |r: f32, t: f32| -> Vec<(V3, f32)> { (0..=56).map(|k| { let a = k as f32 / 56.0 * TAU; ([a.cos() * r, a.sin() * r, 0.], t) }).collect() };
    limb(&mut m, &ring(0.60, 0.050), 12, c, 0.0, BEAM, 0.8, 1);
    let b = m.pos.len();
    limb(&mut m, &ring(0.548, 0.016), 5, gold(), 0.0, PLAIN, 0.8, 1);
    limb(&mut m, &[([0., 0., -0.30], 0.0), ([0., 0., -0.30], 0.06), ([0., 0., -0.10], 0.06), ([0., 0., -0.09], 0.13), ([0., 0., -0.05], 0.155), ([0., 0., 0.05], 0.155), ([0., 0., 0.09], 0.13), ([0., 0., 0.10], 0.07), ([0., 0., 0.14], 0.05), ([0., 0., 0.15], 0.0)], 20, gold(), 0.0, PLAIN, 1.0, 1);
    burnish(&mut m, b);
    // the king spoke is wrapped in cord: upright when the rudder is straight
    limb(&mut m, &(0..=48).map(|k| { let a = k as f32 / 8.0 * TAU; ([a.cos() * 0.036, 0.70 + 0.0028 * k as f32, a.sin() * 0.036], 0.011) }).collect::<Vec<_>>(), 5, hemp(), 0.0, PLAIN, 1.0, 1);
    for k in 0..8 { let a = k as f32 / 8.0 * TAU; let p = |r: f32| [a.cos() * r, a.sin() * r, 0.]; limb(&mut m, &[(p(0.1), 0.032), (p(0.3), 0.044), (p(0.56), 0.028), (p(0.66), 0.024), (p(0.76), 0.038), (p(0.86), 0.022), (p(0.87), 0.0)], 10, mul(c, 1.1), 0.0, BEAM, 0.8, k); }
    m
}
/// Rudder, hinge along Y through the origin.
pub fn rudder() -> Mesh {
    let mut m = Mesh::default();
    m.mat = BEAM;
    for k in 0..3 { block(&mut m, Xf::at([0., KEEL + 0.1, 0.22 + 0.42 * k as f32]), [0.20, 4.6 - 0.8 * k as f32, 0.42], 0.03, 0.004, mul(tar(), 1.2 - 0.1 * k as f32), 0, k); }
    m.mat = PLAIN;
    for y in [-1.6f32, -0.2, 1.2] { m.cube([0., y, 0.42], [0.26, 0.12, 0.95], hex(0x2b2826)); }
    m
}
/// Anchor hanging by its ring from the origin.
pub fn anchor() -> Mesh {
    let mut m = Mesh::default();
    let i = iron();
    limb(&mut m, &(0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; ([a.sin() * 0.16, -0.16 + a.cos() * 0.16, 0.], 0.035) }).collect::<Vec<_>>(), 6, i, 0.0, PLAIN, 1.0, 1);
    limb(&mut m, &[([0., -0.30, 0.], 0.065), ([0., -1.72, 0.], 0.095)], 8, i, 0.0, PLAIN, 1.0, 1);
    let arms: Vec<(V3, f32)> = (0..=14).map(|k| { let a = mix(-1.2, 1.2, k as f32 / 14.0); ([0., -1.04 - a.cos() * 0.74, a.sin() * 0.76], 0.09 - 0.035 * (a / 1.2).abs()) }).collect();
    limb(&mut m, &arms, 8, i, 0.0, PLAIN, 1.0, 1);
    for s in [-1.0f32, 1.0] { let (a, b, c) = ([0., -1.02, s * 0.78], [0.19, -1.52, s * 0.50], [-0.19, -1.52, s * 0.50]); m.tri_flat(a, b, c, i); m.tri_flat(a, c, b, i); }
    // edges worn bright by sand and cable
    for k in 0..m.pos.len() { let (p, n) = (m.pos[k], m.nrm[k]); let e = smooth(0.35, 0.9, n[1].max(n[2].abs() * 0.8 * (p[1] < -0.9) as i32 as f32)); let a = m.col[k][3]; let c = lerp(i, hex(0xa9aba6), 0.75 * e); m.col[k] = [c[0], c[1], c[2], a]; }
    // stock of pale ash, hooped with iron
    let ash = hex(0xc2a57c);
    limb(&mut m, &[([0., -0.48, -0.80], 0.0), ([0., -0.48, -0.80], 0.065), ([0., -0.48, 0.], 0.125), ([0., -0.48, 0.80], 0.065), ([0., -0.48, 0.80], 0.0)], 8, ash, 0.0, BEAM, 1.0, 1);
    for z in [-0.42f32, -0.16, 0.16, 0.42] { let q = 0.128 - 0.075 * z.abs(); limb(&mut m, &[([0., -0.48, z - 0.03], q), ([0., -0.48, z + 0.03], q)], 8, i, 0.0, PLAIN, 1.0, 1); }
    m
}

/// One metre of anchor cable hanging from the origin; stretched as the anchor goes down.
pub fn cable() -> Mesh {
    let mut m = Mesh::default();
    limb(&mut m, &[([0., 0., 0.], 0.045), ([0., -1.0, 0.], 0.045)], 7, hemp(), 0.0, PLAIN, 1.0, 1);
    m
}

/// Far away: the same lines and colours, none of the small things.
pub fn far() -> Mesh {
    let mut m = Mesh::default();
    let m = &mut m;
    let (w, r) = (wale_wood(), rail_wood());
    for s in [-1.0f32, 1.0] {
        planks(m, s, true);
        let open: Vec<V3> = (0..=8).map(|k| { let z = mix(QUARTER_Z, STERN, k as f32 / 8.0); let q = skin_at(s, z, rail(z)); [s * (q[0].abs() - 0.08), q[1], q[2]] }).collect();
        bent(m, &open, [s, 0.4, 0.], 0.20, 0.12, r, 1, 32);
        bent(m, &open, [-s, 0.4, 0.], 0.20, 0.12, r, 1, 32);
        for k in 0..=6 { let z = mix(QUARTER_Z + 0.9, STERN - 0.12, k as f32 / 6.0); let (a, b) = (skin_at(s, z, side_top(z)), skin_at(s, z, rail(z))); post(m, [a[0] - s * 0.08, a[1], a[2]], [b[0] - s * 0.08, b[1], b[2]], 0.18, 0.16, r, 1, 1); }
        gallery(m, s);
        // the way up to the quarterdeck
        beam(m, [s * STAIRS_X, MAIN + 0.1, QUARTER_Z - 2.3], [s * STAIRS_X, QUARTER, QUARTER_Z - 0.05], [0., 0.75, -0.65], 0.95, 0.08, mul(deck_wood(), 0.85), 1, 5);
        for z in [13.2f32, 13.8, 14.4] { line(m, [s * (half(z, rail(z)) + 0.1), side_top(z), z + 0.5], [s * 0.14, 14.8, 12.95], 0.03, 0.0); sparse(m, if z == 13.8 { 0.75 } else { 0.0 }); }
        for (k, (z, ..)) in MASTS.into_iter().take(2).enumerate() {
            let (t, br) = TOPS[k];
            for q in 0..6 { let zz = z + 0.35 + 0.52 * q as f32; let y = sheer(z); line(m, [s * (skin_at(1.0, zz, y)[0] + 0.42), y, zz], [s * 0.3, t - 0.5, z + 0.1], 0.022, 0.0); sparse(m, [0.0, 0.75, 1.10, 0.0, 0.75, 0.0][q]); }
            for q in 0..3 { let a = 0.12 + 0.54 * q as f32; line(m, [s * a.cos() * br, t, z + a.sin() * br], [s * 0.15, [20.2f32, 24.6][k], z], 0.018, 0.0); sparse(m, [0.0, 0.70, 0.0][q]); }
        }
        // beak
        m.mat = BEAM;
        skin(m, 6, 1, |u, v| [v, u], [s, 0., 0.], |_, v| if v < 0.4 { tar() } else { w }, |u, v| { let a = [mix(-14.9, -21.0, u.powf(1.2)), mix(-1.5, 3.75, (1.0 - (u * PI * 0.5).cos()).powf(0.72))]; let b = [mix(-18.2, -21.15, u), 3.35 + 0.75 * u * u]; [s * 0.14, mix(a[1], b[1], v), mix(a[0], b[0], v)] });
        for (y, z, e) in [(5.15f32, -14.4f32, 5.05f32), (4.35, -14.9, 4.45)] { let a = skin_at(s, z, y); let p: Vec<V3> = (0..=6).map(|k| { let t = k as f32 / 6.0; [mix(a[0], s * 0.34, t.powf(0.72)), mix(a[1], e, t) - 0.5 * (t * PI).sin(), mix(a[2], -21.1, t)] }).collect(); bent(m, &p, [s, 0.1, -0.35], 0.17, 0.12, r, 1, 3); bent(m, &p, [-s, 0.1, 0.35], 0.17, 0.12, r, 1, 3); }
        wing(m, s, 3);
        beam(m, [s * 2.0, FORE + 1.3, -13.0], [s * 4.35, FORE + 1.5, -13.6], [0., 1., 0.], 0.28, 0.14, w, 1, 3);
        line(m, [s * 0.12, 24.8, 1.6], [s * (half(6.0, sheer(6.0)) + 0.2), sheer(6.0), 6.0], 0.024, 0.0);
        line(m, [s * 0.12, 20.4, -7.4], [s * (half(-3.3, 3.4) + 0.2), sheer(-3.3), -3.3], 0.024, 0.0);
    }
    swan(m, 14, 8);
    for (y, z0, z1) in [(MAIN, FORE_Z - 0.2, QUARTER_Z + 0.1), (FORE, BOW + 0.1, FORE_Z), (QUARTER, QUARTER_Z, STERN)] { m.mat = BEAM; skin(m, 14, 2, |u, v| [v * 24.0, u * (z1 - z0) / BEAM_M], [0., 1., 0.], |_, _| mul(deck_wood(), 0.92), |u, v| { let z = mix(z0, z1, u); [(v * 2.0 - 1.0) * (half(z, y) - 0.21).max(0.0), y, z] }); }
    bulkhead(m, FORE_Z, MAIN, FORE, 1.0, None, 0.1, oak());
    bulkhead(m, QUARTER_Z, MAIN, QUARTER, -1.0, None, 0.1, oak());
    // stern
    let back = |y: f32| skin_at(1.0, STERN, y)[2];
    m.mat = BEAM;
    for (y0, y1, c) in [(KEEL, 0.02, tar()), (0.02, 2.3, oak()), (2.3, 4.6, mul(oak(), 1.05)), (4.6, 4.8, r), (4.8, 6.1, band()), (6.1, 6.3, r)] { skin(m, 4, 2, |u, v| [v * 4.0, u * 3.0], [0., -0.1, 1.], |_, _| c, |u, v| { let y = mix(y0, y1, v); [(u * 2.0 - 1.0) * half(STERN, y), y, back(y)] }); }
    let (w0, w1) = (half(STERN, 6.3), half(STERN, 7.3) + 0.10);
    for f in [1.0f32, -1.0] { let (z, y0) = if f > 0.0 { (0.0, 6.28) } else { (-0.16, QUARTER) }; skin(m, 16, 2, |u, v| [v * 4.0, u * 2.6], [0., 0., f], |_, _| oak(), |u, v| { let u = u * 2.0 - 1.0; let y = mix(y0, crown(u), v); [u * mix(w0, w1, smooth(6.3, 7.3, y)), y, back(y) + z] }); }
    let edge: Vec<V3> = (0..=16).map(|k| { let u = k as f32 / 8.0 - 1.0; let y = crown(u); [u * w1, y, back(y) - 0.07] }).collect();
    bent(m, &edge, [0., 1., 0.], 0.44, 0.13, r, 1, 99);
    bent(m, &edge, [0., 0.1, 1.], 0.16, 0.18, r, 1, 99);
    let b = m.pos.len();
    for k in -2..=2i32 { let q = m.col.len(); window(m, [k as f32 * PANE, 2.98, back(3.5) + 0.04], [1., 0., 0.], 0.74, 0.98, 0.30, false, 1, 7); woody(m, q); }
    for p in &mut m.pos[b..] { p[2] += 0.16 * (p[1] - 3.5); }
    with(m, gild, |m| {
        let z = back(5.4) + 0.05;
        limb(m, &(0..=12).map(|k| { let u = k as f32 / 12.0; let a = mix(-2.45, 2.45, u); ([a.sin() * 0.74, 5.42 - a.cos() * 0.53, z], 0.012 + 0.185 * (u * PI).sin()) }).collect::<Vec<_>>(), 5, gold(), 0.0, PLAIN, 1.0, 1);
        for s in [-1.0f32, 1.0] { limb(m, &(0..=10).map(|k| { let t = k as f32 / 10.0; ([s * mix(0.98, 3.02, t), 5.38 + 0.24 * (t * TAU).sin(), z], 0.10) }).collect::<Vec<_>>(), 4, gold(), 0.0, PLAIN, 1.0, 1); }
        feather(m, [0., 7.10, back(7.1) + 0.08], [0., 8.0, back(8.0) + 0.12], [0., 0., 1.], 0.9, gold());
    });
    for (x, y, s) in [(-2.45f32, 8.55f32, 1.35f32), (0.0, 9.45, 1.9), (2.45, 8.55, 1.35)] { let y0 = crown(x / w1) - 0.1; let z = back(y0) + if x == 0.0 { 1.07 } else { 0.87 }; sea::bar(m, &[[x, y0, z - 0.95], [x, y + 0.2, z - 0.6], [x, y + 0.2, z]], |_| [1., 0., 0.], 0.07, 0.07, iron(), 1); crate::reg_magia::lantern(m, [x, y - 0.03, z], s, 1); }
    // masts
    let pole = hex(0x8a6546);
    for (k, (z, h, y0)) in MASTS.into_iter().enumerate() {
        let r = [0.34f32, 0.40, 0.25][k];
        limb(m, &(0..=5).map(|q| { let t = q as f32 / 5.0; ([0., mix(y0, h, t), z], r * mix(1.06, 0.34, t.powf(1.5))) }).collect::<Vec<_>>(), 7, pole, 0.0, BEAM, 1.0, 1);
        if k < 2 { let (t, br) = TOPS[k]; sea::turned(m, [0., t, z], &[(r * 0.6, -0.62), (br * 0.92, -0.02), (br, 0.10), (0.2, 0.12)], 10, oak(), BEAM); sea::turned(m, [0., t + 0.86, z], &[(br, 0.0), (br, 0.14)], 10, rail_wood(), BEAM); sea::turned(m, [0., t + 0.86, z], &[(br * 0.92, 0.14), (br * 0.92, 0.0)], 10, rail_wood(), BEAM); for q in 0..6 { let a = q as f32 / 6.0 * TAU; post(m, [a.cos() * br * 0.93, t, z + a.sin() * br * 0.93], [a.cos() * br * 0.93, t + 0.9, z + a.sin() * br * 0.93], 0.08, 0.08, rail_wood(), 1, 1); } }
    }
    let tip = [0.0f32, 10.4, -24.0];
    limb(m, &[([0., 3.42, -13.3], 0.33), ([0., 7.0, -18.8], 0.27), (tip, 0.10)], 7, pole, 0.0, BEAM, 1.0, 1);
    for (a, b, r) in STAYS { line(m, a, b, r, 0.0); }
    bobstay(m, 0.0);
    m.with(BEAM);
    block(m, Xf::at([0., MAIN + 0.3, (BOAT.0 + BOAT.1) * 0.5]), [1.4, 0.7, BOAT.1 - BOAT.0], 0.25, 0.0, rail_wood(), 1, 2);
    block(m, Xf::at([2.9, MAIN, -0.45]), [1.7, 0.85, 1.7], 0.2, 0.0, hex(0x8f8468), 1, 2);
    std::mem::take(m)
}
/// Lets the last rope drop out at `k` x 200 m, so that a fan of shrouds far away stays a few lines and never closes. 0 = stays.
fn sparse(m: &mut Mesh, k: f32) { if k > 0.5 { let r = m.uv2[m.uv2.len() - 1][1]; for u in m.uv2.iter_mut().rev().take_while(|u| u[1] == r).take(8) { u[1] = k; } } }
/// Stone frames of a town window become timber.
fn woody(m: &mut Mesh, b: usize) { let r = rail_wood(); for k in b..m.col.len() { if m.uv2[k][0] < 0.05 && m.col[k][0] > 0.25 { let a = m.col[k][3]; m.col[k] = [r[0], r[1], r[2], a]; } } }

/// How the ship's timber is painted: changes to prop.gdshader after those of `moving_prop` in mod.rs.
pub const PAINT: &[(&str, &str)] = &[
    // ropes never get thinner than a pixel, or drop out one after another (see `strand`)
    ("\twn = normalize(MODEL_NORMAL_MATRIX * NORMAL);", "\tif (UV2.y != 0.0) {
\t\tfloat away = distance(wp, g_eye);
\t\t// a rope goes all at once, never one end before the other
\t\tfloat whole = distance(MODEL_MATRIX[3].xyz, g_eye);
\t\tfloat px = PROJECTION_MATRIX[3][3] > 0.5 ? 0.0 : 2.0 * away / (abs(PROJECTION_MATRIX[1][1]) * VIEWPORT_SIZE.y);
\t\tfloat r_ = UV2.y > 0.5 ? 0.022 : max(UV2.y, 0.012);
		VERTEX += NORMAL * clamp(px - r_, 0.0, 0.15);
\t\tif (UV2.y < 0.0 && smoothstep(55.0, 115.0, whole) > -UV2.y) VERTEX = vec3(0.0);
		if (UV2.y > 0.5 && whole > UV2.y * 200.0) VERTEX = vec3(0.0);
\t}
\twn = normalize(MODEL_NORMAL_MATRIX * NORMAL);"),
    // strokes follow each timber from end to end and stop at its joints; the open decks keep theirs
    ("vec4 b = brush_lod(g_brush, uv,", "bool wood = int((1.0 - COLOR.a) * 25.0 + 0.5) == 11 && (room || ln.y < 0.75);
\tif (wood) uv = vec2(v_uv.x * 0.30, v_uv.y * 2.4);
\tvec4 b = brush_lod(g_brush, uv,"),
    ("uv + lp.y", "wood ? uv * vec2(1.0, 0.6) + 0.37 : uv + lp.y"),
    ("v_tone = LAYER[m] >= 0.0 ? mix(b.r, relief, 0.65) : b.r;", "v_tone = LAYER[m] >= 0.0 ? mix(b.r, relief, 0.65) : b.r;\n\tif (wood) v_tone = mix(0.5, v_tone, 0.40);
	if (UV2.y != 0.0 && !room) {
		// a rope thinner than a pixel is drawn a pixel wide and paler, one tone all along
		float thin = smoothstep(45.0, 210.0, dist);
		ALBEDO = mix(ALBEDO, vec3(0.20, 0.23, 0.26), 0.85 * thin);
		if (dist > 45.0) { NORMAL = normalize((VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz); v_tone = 0.5; }
	}"),
    // cabin: cool light of the sea by the windows, small warm pools round the lamps
    ("float k = ka + kb + (b.r - 0.5) * 0.10;", "float k = ka + kb + (b.r - 0.5) * (wood ? 0.03 : 0.06);"),
    ("EMISSION = alb * (vec3(0.30, 0.20, 0.16) + vec3(1.30, 0.74, 0.36) * w) + UV2.x * COLOR.rgb;", "float sea_ = smoothstep(10.2, 15.4, lp.z) * (0.75 - 0.35 * ln.z) * (1.0 - 0.85 * g_night);
\t\tEMISSION = alb * (vec3(0.25, 0.23, 0.25) + vec3(0.12, 0.34, 0.56) * sea_ + vec3(1.18, 0.78, 0.46) * w) + (UV2.x > 1.0 ? 1.15 : UV2.x * (1.0 - g_night)) * COLOR.rgb;"),
    // under a high sun the shade fills with sky and with light thrown up by the sea
    ("vec3 t = toon(dot(NORMAL, LIGHT), v_tone, v_vis * at);", "vec3 t = toon(dot(NORMAL, LIGHT), v_tone, v_vis * at);
\t\tif (ROUGHNESS > 0.5) {
\t\t\tfloat noon = smoothstep(0.25, 0.60, g_sun_dir.y) * (1.0 - g_night);
\t\t\tfloat sh = noon * (1.0 - clamp(dot(t, vec3(0.4)) / dot(g_sun_col, vec3(0.4)), 0.0, 1.0));
\t\t\tt *= 1.0 + 0.45 * sh;
\t\t\tt += sh * (vec3(0.026, 0.024, 0.037) + vec3(0.002, 0.014, 0.020) * smoothstep(4.5, 0.0, lp.y)) / max(ALBEDO, vec3(0.02));
\t\t}"),
];

/// What feet, broom and camera run into.
pub fn boxes() -> Vec<Bx> {
    let mut b = vec![];
    let mut put = |a: V3, c: V3| b.push(Bx::span(a, c));
    let n = 32;
    for k in 0..n {
        let (z0, z1) = (mix(BOW, STERN, k as f32 / n as f32), mix(BOW, STERN, (k + 1) as f32 / n as f32));
        let z = (z0 + z1) * 0.5;
        let (deck, low) = if z < FORE_Z { (FORE, -1.5) } else if z > QUARTER_Z { (QUARTER, QUARTER - 0.2) } else { (MAIN, -1.5) };
        let w = half(z, deck);
        put([-w, low, z0], [w, deck, z1]);
        if z > QUARTER_Z { let w = half(z, MAIN); put([-w, -1.5, z0], [w, MAIN, z1]); }
        for s in [-1.0f32, 1.0] {
            // the side leans: one box below, one for the rail
            let (lo, hi) = (half(z, MAIN + 0.4) - 0.2, half(z, side_top(z)) - 0.2);
            put([s * lo, -1.5, z0], [s * (lo + 0.5), if z > QUARTER_Z { QUARTER } else { side_top(z) }, z1]);
            if z > QUARTER_Z { put([s * hi, QUARTER - 0.2, z0], [s * (hi + 0.5), rail(z), z1]); }
        }
    }
    put([-1.3, FORE, BOW - 0.6], [1.3, FORE + 1.5, BOW + 0.8]);
    // heel of the bowsprit, beak, stern with its crown, quarter galleries
    put([-0.35, FORE, -15.4], [0.35, FORE + 1.6, -13.3]);
    put([-0.9, 0.6, -21.4], [0.9, 4.1, -17.6]);
    put([-0.4, 4.1, -22.0], [0.4, 7.2, -20.9]);
    put([-3.6, -1.5, STERN - 0.15], [3.6, 7.4, STERN + 0.7]);
    put([-1.5, 7.3, STERN + 0.4], [1.5, 8.4, STERN + 1.0]);
    for s in [-1.0f32, 1.0] { let w = half(14.0, 3.4); put([s * (w - 0.3), 1.2, 12.5], [s * (w + 0.75), 5.4, 15.9]); }
    // front of the cabin with its door
    for s in [-1.0f32, 1.0] { put([s * 0.60, MAIN, QUARTER_Z - 0.08], [s * 4.4, QUARTER, QUARTER_Z + 0.08]); put([0.0, QUARTER, QUARTER_Z + 0.02], [s * 2.15, QUARTER + 1.0, QUARTER_Z + 0.22]); put([0.0, FORE, FORE_Z - 0.22], [s * 1.8, FORE + 0.95, FORE_Z - 0.02]); }
    put([-0.62, MAIN + 2.0, QUARTER_Z - 0.08], [0.62, QUARTER, QUARTER_Z + 0.08]);
    for s in [-1.0f32, 1.0] {
        for k in 0..8 { let r = (QUARTER - MAIN) / 8.0; put([s * 2.2, MAIN, 4.30 + 0.36 * k as f32], [s * 3.3, MAIN + r * (k + 1) as f32, 7.05]); }
        for k in 0..4 { let r = (FORE - MAIN) / 4.0; put([s * 1.85, MAIN, -7.98 - 0.34 * k as f32], [s * 2.85, MAIN + r * (k + 1) as f32, FORE_Z]); }
        for z in GUNS { let w = half(z, 2.8); put([s * (w - 1.6), MAIN, z - 0.36], [s * w, MAIN + 0.85, z + 0.36]); }
    }
    for (z, h, y) in MASTS { let r = if h < 16.0 { 0.24 } else { 0.38 }; put([-r, y, z - r], [r, h, z + r]); }
    for (k, (t, r)) in TOPS.into_iter().enumerate() { let z = MASTS[k].0; put([-r, t - 0.2, z - r], [r, t + 0.1, z + r]); for s in [-1.0f32, 1.0] { put([s * r, t, z - r], [s * (r + 0.12), t + 0.95, z + r]); put([-r, t, z + s * r], [r, t + 0.95, z + s * (r + 0.12)]); } }
    for (c, s) in cargo_barrels() { put([c[0] - 0.33 * s, c[1], c[2] - 0.33 * s], [c[0] + 0.33 * s, c[1] + 0.9 * s, c[2] + 0.33 * s]); }
    for (c, s, _) in cargo_crates() { put([c[0] - s * 0.5, c[1], c[2] - s * 0.5], [c[0] + s * 0.5, c[1] + s, c[2] + s * 0.5]); }
    put([-1.13, MAIN, HATCH - 0.82], [1.13, MAIN + 0.2, HATCH + 0.82]);
    put([-0.78, MAIN, BOAT.0], [0.78, MAIN + 1.1, BOAT.1]);
    put([-0.85, MAIN, MASTS[1].0 + 0.45], [0.85, MAIN + 1.0, MASTS[1].0 + 0.65]);
    put([CAPSTAN[0] - 0.45, FORE, CAPSTAN[2] - 0.45], [CAPSTAN[0] + 0.45, FORE + 1.1, CAPSTAN[2] + 0.45]);
    put([-0.35, QUARTER, WHEEL[2] - 1.3], [0.35, QUARTER + 1.3, WHEEL[2] + 0.25]);
    // cabin furniture
    put([-1.0, MAIN, 9.4], [1.0, MAIN + 0.9, 10.5]);
    for s in [-1.0f32, 1.0] { let w = half(9.3, 3.0); put([s * (w - 0.8), MAIN, 8.45], [s * w, MAIN + 2.2, 10.15]); }
    let bx = half(12.6, 2.6) - 0.85;
    put([bx - 0.55, MAIN, 11.4], [bx + 0.55, MAIN + 0.6, 13.7]);
    let cx = -(half(12.4, 2.6) - 0.70);
    put([cx - 0.33, MAIN, 11.85], [cx + 0.33, MAIN + 0.76, 12.95]);
    put([-2.6, MAIN, STERN - 0.72], [2.6, MAIN + 0.54, STERN]);
    b
}
/// Inside the captain's cabin?
pub fn indoors(p: V3) -> bool { p[2] > QUARTER_Z - 0.05 && p[2] < STERN && p[1] > MAIN - 0.4 && p[1] < QUARTER - 0.35 && p[0].abs() < half(p[2], 3.0) }

#[cfg(test)]
mod tests {
    use super::*;
    /// Triangles by section: `cargo test --release weigh -- --nocapture`
    #[test]
    fn weigh() {
        let n = |f: &dyn Fn(&mut Mesh)| { let mut m = Mesh::default(); f(&mut m); m.idx.len() / 3 };
        println!("side {} gallery {} decks {} beak {} stern {} waist {} masts {} cabin {}", n(&|m| side(m, 1.0)), n(&|m| gallery(m, 1.0)), n(&decks), n(&beak), n(&stern), n(&waist), n(&masts), cabin().idx.len() / 3);
        println!("far {}", far().idx.len() / 3);
        for m in [body(), cabin(), far()] { assert!(m.pos.iter().chain(&m.nrm).all(|p| p.iter().all(|x| x.is_finite()))); }
        let b = |s| { let mut m = Mesh::default(); sea::bookcase(&mut m, 0, s); m.idx.len() / 3 };
        println!("bookcase {} {}", b(3), b(8));
    }
}
