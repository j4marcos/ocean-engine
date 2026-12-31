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
pub const MASTS: [(f32, f32, f32); 3] = [(-7.5, 22.0, MAIN), (1.5, 27.0, MAIN), (12.9, 15.5, MAIN)];
/// Lamps that light the cabin: place, reach.
pub const LAMPS: [[f32; 4]; 2] = [[0.0, 4.0, 10.2, 6.5], [-2.2, 3.2, 13.8, 4.0]];
pub const STERN_LIGHT: V3 = [0.0, 6.9, 15.9];

fn tar() -> C3 { hex(0x3a302b) }
fn oak() -> C3 { hex(0x7a5638) }
fn deck_wood() -> C3 { hex(0xa07d56) }
fn band() -> C3 { hex(0x37525a) }
fn gold() -> C3 { hex(0xb8904a) }
fn rope() -> C3 { hex(0x4a3b2c) }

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
/// Line of the main rail, and the top of the whole side.
fn sheer(z: f32) -> f32 { 3.3 + 0.95 * (z / 16.0).powi(2) }
fn side_top(z: f32) -> f32 { if z < FORE_Z { sheer(z) + 0.75 } else if z > QUARTER_Z { 5.85 + 0.25 * smooth(QUARTER_Z, STERN, z) } else { sheer(z) } }

/// Rows of planks between two lines of the side. `inn` metres inside the skin; inside faces look inboard.
fn strakes(m: &mut Mesh, s: f32, z: [f32; 2], lo: impl Fn(f32) -> f32, hi: impl Fn(f32) -> f32, rows: usize, inn: f32, col: impl Fn(f32, usize) -> C3, seed: i32) {
    let was = m.mat;
    m.mat = BEAM;
    let n = ((z[1] - z[0]) / 0.8).ceil().max(1.0) as usize;
    let f = if inn > 0.0 { -1.0 } else { 1.0 };
    let at = |zz: f32, v: f32| { let y = mix(lo(zz), hi(zz), v); let mut p = skin_at(s, zz, y); p[0] = s * (p[0].abs() - inn).max(0.0); p };
    for r in 0..rows {
        let (v0, v1) = (r as f32 / rows as f32, (r + 1) as f32 / rows as f32);
        let k = 0.86 + 0.26 * hashf(r as i32, seed, 901);
        let b = m.pos.len() as u32;
        for i in 0..=n {
            let zz = mix(z[0], z[1], i as f32 / n as f32);
            let (a, c) = (at(zz, v0), at(zz, v1));
            let (q0, q1) = (at((zz - 0.3).max(z[0]), v0), at((zz + 0.3).min(z[1]), v0));
            let mut nn = norm(cross(sub(q1, q0), sub(c, a)));
            if nn[0] * s * f < 0.0 { nn = mul(nn, -1.0); }
            for (j, p) in [a, lerp(a, c, 0.82), c].into_iter().enumerate() {
                // lower edge of each strake stands proud and catches light, the seam is dark
                let shade = [1.08, 1.0, 0.62][j] * k;
                let nn = norm(add(nn, [0., [-0.25, 0.10, 0.3][j], 0.]));
                m.v(p, nn, [[0.08, 0.80, 0.98][j], zz / BEAM_M + hashf(r as i32, seed, 902) * 5.0], G0, mul(col(p[1], r), shade));
            }
        }
        for i in 0..n as u32 { for j in 0..2u32 { let a = b + i * 3 + j; face(m, a, a + 1, a + 3); face(m, a + 1, a + 4, a + 3); } }
    }
    m.mat = was;
}
/// Moulding that follows the side at the height `y(z)`.
fn wale(m: &mut Mesh, s: f32, z: [f32; 2], y: impl Fn(f32) -> f32, w: f32, t: f32, col: C3, seed: u32) {
    let n = ((z[1] - z[0]) / 1.1).ceil().max(2.0) as usize;
    let p: Vec<V3> = (0..=n).map(|i| { let zz = mix(z[0], z[1], i as f32 / n as f32); skin_at(s, zz, y(zz)) }).collect();
    bent(m, &p, [s, 0.05, 0.], w, t, col, 0, seed);
}
/// Top rail: a flat cap over the thickness of the side.
fn cap(m: &mut Mesh, s: f32, z: [f32; 2], seed: u32) {
    let n = ((z[1] - z[0]) / 1.1).ceil().max(2.0) as usize;
    let p: Vec<V3> = (0..=n).map(|i| { let zz = mix(z[0], z[1], i as f32 / n as f32); let q = skin_at(s, zz, side_top(zz)); [s * (q[0].abs() - 0.08).max(0.0), q[1] - 0.02, q[2]] }).collect();
    bent(m, &p, [0., 1., 0.], 0.36, 0.10, mul(oak(), 0.82), 0, seed);
}
/// Laid deck at one height: narrow planks fore and aft, cut to the shape of the hull.
fn laid(m: &mut Mesh, y: f32, z: [f32; 2], up: f32, col: C3, inn: f32) {
    let was = m.mat;
    m.mat = BEAM;
    let n = ((z[1] - z[0]) / 0.9).ceil() as usize;
    const W: f32 = 0.27;
    for k in -17..17i32 {
        let (x0, x1) = (k as f32 * W, (k + 1) as f32 * W);
        let sh = 0.86 + 0.24 * hashf(k, (y * 10.0) as i32, 903);
        let b = m.pos.len() as u32;
        for i in 0..=n {
            let zz = mix(z[0], z[1], i as f32 / n as f32);
            let w = (half(zz, y) - inn).max(0.0);
            let zp = skin_at(1.0, zz, y)[2];
            for (x, u) in [(x0, 0.03), (x1, 0.97)] { m.v([x.clamp(-w, w), y, zp], [0., up, 0.], [u, zz / BEAM_M + hashf(k, 7, 904) * 6.0], G0, mul(col, sh)); }
        }
        for i in 0..n as u32 { let a = b + i * 2; if [a, a + 1, a + 2, a + 3].iter().all(|q| m.pos[*q as usize][0].abs() >= 0.0) { face(m, a, a + 1, a + 2); face(m, a + 1, a + 3, a + 2); } }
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
        for y in [foot, y1] { let q = half(z, y) - inn; for (x, u) in [(x0, 0.04), (x1, 0.96)] { m.v([x.clamp(-q, q), y, z], [0., 0., facing], [u, y / BEAM_M + k as f32 * 0.37], G0, mul(c, if y == y0 { 0.8 } else { 1.0 })); } }
        face(m, b, b + 1, b + 2); face(m, b + 1, b + 3, b + 2);
    }
    m.mat = was;
}
/// Turned balusters under a hand rail.
fn balustrade(m: &mut Mesh, a: V3, b: V3, h: f32) {
    let d = sub(b, a);
    let l = dot(d, d).sqrt();
    let n = (l / 0.30).round().max(1.0) as usize;
    let c = oak();
    for k in 0..=n {
        let p = lerp(a, b, k as f32 / n as f32);
        if k == 0 || k == n { post(m, p, add(p, [0., h + 0.12, 0.]), 0.15, 0.15, c, 0, k as u32); continue; }
        limb(m, &[(p, 0.035), (add(p, [0., h * 0.25, 0.]), 0.058), (add(p, [0., h * 0.55, 0.]), 0.030), (add(p, [0., h, 0.]), 0.040)], 6, mul(c, 1.15), 0.0, BEAM, 1.0, 1);
    }
    let up = [0., h, 0.];
    beam(m, add(a, up), add(b, up), [0., 1., 0.], 0.17, 0.08, mul(c, 0.8), 0, 3);
    beam(m, add(a, up), add(b, up), [0., -1., 0.], 0.17, 0.03, mul(c, 0.7), 0, 3);
}
fn line(m: &mut Mesh, a: V3, b: V3, r: f32, sag: f32) {
    let n = if sag > 0.0 { 6 } else { 1 };
    let p: Vec<(V3, f32)> = (0..=n).map(|k| { let t = k as f32 / n as f32; let mut q = lerp(a, b, t); q[1] -= sag * 4.0 * t * (1.0 - t); (q, r) }).collect();
    m.with(PLAIN).tube(&p, 4, rope(), 0.0, 1);
}
/// Gun on its truck, muzzle toward +X.
fn gun(m: &mut Mesh, x: Xf) {
    let mut q = Mesh::default();
    let i = hex(0x34363a);
    let g = |x: f32| [x, 0.62, 0.];
    limb(&mut q, &[(g(-0.95), 0.0), (g(-0.95), 0.07), (g(-0.86), 0.05), (g(-0.80), 0.17), (g(-0.72), 0.19), (g(-0.2), 0.165), (g(-0.18), 0.185), (g(-0.12), 0.16), (g(0.75), 0.115), (g(0.80), 0.15), (g(0.92), 0.14), (g(0.92), 0.075), (g(0.80), 0.07)], 12, i, 0.0, PLAIN, 1.0, 1);
    q.mat = BEAM;
    for s in [-1.0f32, 1.0] { block(&mut q, Xf::at([-0.30, 0.16, s * 0.21]), [1.15, 0.36, 0.09], 0.03, 0.005, oak(), 0, 5); }
    block(&mut q, Xf::at([-0.30, 0.14, 0.]), [1.1, 0.10, 0.36], 0.02, 0.004, mul(oak(), 0.8), 0, 6);
    for a in [-0.70f32, 0.12] { for s in [-1.0f32, 1.0] { limb(&mut q, &[([a, 0.15, s * 0.24], 0.0), ([a, 0.15, s * 0.25], 0.15), ([a, 0.15, s * 0.34], 0.15), ([a, 0.15, s * 0.35], 0.0)], 10, mul(oak(), 0.7), 0.0, PLAIN, 1.0, 1); } }
    m.add(&q, x);
}
fn coil(m: &mut Mesh, c: V3, r: f32) {
    let p: Vec<(V3, f32)> = (0..=44).map(|k| { let a = k as f32 / 11.0 * TAU; let q = r - 0.05 * (k as f32 / 11.0); ([c[0] + a.cos() * q, c[1] + 0.03 + 0.012 * k as f32 / 4.0, c[2] + a.sin() * q], 0.028) }).collect();
    m.with(PLAIN).tube(&p, 4, hex(0x9a7f55), 0.0, 1);
}

/// Everything rigid seen from outside.
pub fn body() -> Mesh {
    let mut m = Mesh::default();
    let m = &mut m;
    let stairs_x = 2.75;
    for (e, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let q = e as i32 * 50;
        // sides: tarred below the water, oak above, one painted band between the wales
        strakes(m, s, [BOW, STERN], |_| KEEL, sheer, 19, 0.0, |y, r| if y < 0.25 { tar() } else if r == 14 || r == 15 { band() } else { lerp(mul(oak(), 0.62), oak(), smooth(0.3, 3.4, y)) }, 11 + q);
        strakes(m, s, [BOW, FORE_Z], sheer, side_top, 3, 0.0, |_, _| mul(oak(), 1.05), 12 + q);
        strakes(m, s, [QUARTER_Z, STERN], sheer, side_top, 8, 0.0, |_, r| if (2..=5).contains(&r) { band() } else { mul(oak(), 1.05) }, 13 + q);
        // inboard faces of the bulwarks
        strakes(m, s, [FORE_Z, QUARTER_Z], |_| MAIN, sheer, 4, 0.17, |_, _| mul(oak(), 1.2), 14 + q);
        strakes(m, s, [BOW + 0.4, FORE_Z], |_| FORE, side_top, 4, 0.17, |_, _| mul(oak(), 1.2), 15 + q);
        strakes(m, s, [QUARTER_Z, STERN], |_| QUARTER, side_top, 4, 0.17, |_, _| mul(oak(), 1.2), 16 + q);
        for (y, w, t, c) in [(0.42f32, 0.30f32, 0.13f32, mul(oak(), 0.6)), (0.665, 0.24, 0.12, mul(oak(), 0.72)), (0.79, 0.13, 0.10, gold()), (0.905, 0.13, 0.10, gold())] { wale(m, s, [BOW, STERN], |z| mix(KEEL, sheer(z), y), w, t, c, 21 + q as u32); }
        wale(m, s, [QUARTER_Z, STERN], |z| mix(sheer(z), side_top(z), 0.25), 0.11, 0.09, gold(), 27);
        wale(m, s, [QUARTER_Z, STERN], |z| mix(sheer(z), side_top(z), 0.75), 0.11, 0.09, gold(), 28);
        for z in [[BOW, FORE_Z], [FORE_Z, QUARTER_Z], [QUARTER_Z, STERN]] { cap(m, s, z, 31 + q as u32); }
        // upright timbers inside the waist
        for k in 0..8 { let z = -8.2 + 2.05 * k as f32; let w = half(z, 2.8) - 0.22; post(m, [s * w, MAIN, z], [s * (half(z, sheer(z)) - 0.20), sheer(z), z], 0.16, 0.14, mul(oak(), 0.9), 0, 40 + k as u32); }
        // ends of the raised sides
        for (z, y0) in [(FORE_Z, sheer(FORE_Z)), (QUARTER_Z, sheer(QUARTER_Z))] { let y1 = side_top(z + if z < 0.0 { -0.01 } else { 0.01 }); post(m, [s * (half(z, y0) - 0.08), y0 - 0.2, z], [s * (half(z, y1) - 0.08), y1 + 0.05, z], 0.30, 0.24, oak(), 0, 50); }
        // closed gun ports in the band's shadow, and the guns of the waist above them
        for k in 0..5 {
            let z = -6.4 + 2.9 * k as f32;
            let p = skin_at(s, z, 1.42);
            let a = (half(z + 0.4, 1.42) - half(z - 0.4, 1.42)).atan2(0.8) * s;
            let x = Xf::yaw([p[0] + s * 0.03, 1.10, z], a, [1.; 3]);
            m.mat = BEAM;
            block(m, x, [0.12, 0.78, 0.86], 0.03, 0.004, mul(oak(), 0.55), 0, 60 + k);
            block(m, Xf { o: x.p([s * 0.05, 0.09, 0.]), ..x }, [0.12, 0.60, 0.66], 0.04, 0.004, hex(0x7a3a2c), 0, 61 + k);
            m.mat = PLAIN;
            for zz in [-0.2f32, 0.2] { m.add(&{ let mut b = Mesh::default(); b.cube([s * 0.115, 0.45, zz], [0.03, 0.30, 0.06], hex(0x2c2a2a)); b }, x); }
        }
        for z in [-3.9f32, 5.0 - 1.4] {
            gun(m, Xf::yaw([s * (half(z, 2.8) - 0.62), MAIN, z], if s > 0.0 { 0.0 } else { PI }, [1.; 3]));
            let p = skin_at(s, z, MAIN + 0.62);
            limb(m, &[([p[0] - s * 0.02, p[1], z], 0.0), ([p[0] + s * 0.02, p[1], z], 0.24), ([p[0] + s * 0.07, p[1], z], 0.22), ([p[0] + s * 0.07, p[1], z], 0.15), ([p[0] + s * 0.04, p[1], z], 0.14), ([p[0] + s * 0.04, p[1], z], 0.0)], 12, gold(), 0.0, PLAIN, 1.0, 1);
        }
        // steps up to the raised decks
        for k in 0..8 { let r = (QUARTER - MAIN) / 8.0; m.mat = BEAM; block(m, Xf::yaw([s * stairs_x, MAIN + r * (k + 1) as f32 - 0.07, 4.48 + 0.36 * k as f32], PI * 0.5, [1.; 3]), [0.38, 0.07, 1.1], 0.015, 0.004, mul(deck_wood(), 0.95), 0, 70 + k as u32); }
        for k in 0..4 { let r = (FORE - MAIN) / 4.0; m.mat = BEAM; block(m, Xf::yaw([s * 2.35, MAIN + r * (k + 1) as f32 - 0.07, -8.16 - 0.34 * k as f32], PI * 0.5, [1.; 3]), [0.36, 0.07, 1.0], 0.015, 0.004, mul(deck_wood(), 0.95), 0, 80 + k as u32); }
        for e in [-0.58f32, 0.58] {
            beam(m, [s * stairs_x + e, MAIN + 0.12, 4.2], [s * stairs_x + e, QUARTER - 0.05, 7.05], [e.signum(), 0., 0.], 0.30, 0.05, oak(), 0, 90);
            beam(m, [s * stairs_x + e, MAIN + 0.12, 4.2], [s * stairs_x + e, QUARTER - 0.05, 7.05], [-e.signum(), 0., 0.], 0.30, 0.03, oak(), 0, 90);
            beam(m, [s * 2.35 + e * 0.92, MAIN + 0.1, -7.9], [s * 2.35 + e * 0.92, FORE - 0.05, -9.4], [e.signum(), 0., 0.], 0.28, 0.05, oak(), 0, 91);
            beam(m, [s * 2.35 + e * 0.92, MAIN + 0.1, -7.9], [s * 2.35 + e * 0.92, FORE - 0.05, -9.4], [-e.signum(), 0., 0.], 0.28, 0.03, oak(), 0, 91);
        }
        let inner = stairs_x - 0.62;
        line(m, [s * inner, MAIN + 1.0, 4.2], [s * inner, QUARTER + 0.95, 7.0], 0.028, 0.06);
        post(m, [s * inner, MAIN, 4.15], [s * inner, MAIN + 1.08, 4.15], 0.12, 0.12, oak(), 0, 92);
        balustrade(m, [0.0, QUARTER, QUARTER_Z + 0.12], [s * inner, QUARTER, QUARTER_Z + 0.12], 0.90);
        balustrade(m, [0.0, FORE, FORE_Z - 0.12], [s * 1.75, FORE, FORE_Z - 0.12], 0.80);
        // cathead: the beam the anchor hangs from
        post(m, [s * 2.0, FORE + 0.95, -13.0], [s * 4.3, FORE + 1.15, -13.6], 0.26, 0.26, oak(), 0, 93);
    }
    laid(m, MAIN, [FORE_Z - 0.2, QUARTER_Z + 0.1], 1.0, deck_wood(), 0.12);
    laid(m, FORE, [BOW + 0.1, FORE_Z], 1.0, deck_wood(), 0.12);
    laid(m, QUARTER, [QUARTER_Z, STERN], 1.0, deck_wood(), 0.12);
    bulkhead(m, FORE_Z, MAIN, FORE, 1.0, None, 0.1, oak());
    bulkhead(m, QUARTER_Z, MAIN, QUARTER, -1.0, Some((0.62, 1.98)), 0.1, oak());
    for (z, y, f) in [(FORE_Z, FORE, 1.0f32), (QUARTER_Z, QUARTER, -1.0)] { let w = half(z, y) - 0.1; for (dy, h, t) in [(-0.10f32, 0.20f32, 0.10f32), (-0.27, 0.07, 0.14)] { beam(m, [-w, y + dy, z], [w, y + dy, z], [0., 0., f], h, t, if h < 0.1 { gold() } else { mul(oak(), 0.8) }, 0, 95); } }
    { let mut d = Mesh::default(); doorway(&mut d, [0.; 3], 1.16, 1.92, 0.06, false, 0, 9); m.add(&d, Xf::yaw([0., MAIN, QUARTER_Z - 0.02], PI, [1.; 3])); }
    for s in [-1.0f32, 1.0] { let mut w = Mesh::default(); window(&mut w, [0.; 3], [1., 0., 0.], 0.62, 0.85, 0.0, false, 0, 7); m.add(&w, Xf::yaw([s * 1.42, MAIN + 0.95, QUARTER_Z - 0.01], PI, [1.; 3])); crate::reg_magia::lantern(m, [s * 0.92, MAIN + 2.25, QUARTER_Z - 0.28], 0.6, 0); }

    // stem post, knee and the figure under the bowsprit: a crescent moon on a swan's neck
    let stem: Vec<V3> = (0..=8).map(|k| skin_at(0.0, BOW, mix(KEEL, 5.1, k as f32 / 8.0))).collect();
    for s in [-1.0f32, 1.0] { let p: Vec<V3> = stem.iter().map(|p| [0.0, p[1], p[2] + 0.12]).collect(); bent(m, &p, [s, 0., 0.], 0.62, 0.17, mul(oak(), 0.7), 0, 97); }
    let p: Vec<V3> = stem.iter().map(|p| [0.0, p[1], p[2] - 0.05]).collect();
    bent(m, &p, [0., 0., -1.], 0.36, 0.22, mul(oak(), 0.75), 0, 98);
    limb(m, &[([0., 2.3, -17.4], 0.24), ([0., 3.0, -18.5], 0.21), ([0., 3.9, -19.35], 0.17), ([0., 4.75, -19.65], 0.13), ([0., 5.3, -19.5], 0.10)], 9, mul(oak(), 0.85), 0.05, BEAM, 1.2, 3);
    limb(m, &(0..=16).map(|k| { let u = k as f32 / 16.0; let a = mix(-2.35, 2.35, u); ([0., 6.0 + a.cos() * -0.62, -19.72 + a.sin() * 0.62], 0.015 + 0.15 * (u * PI).sin()) }).collect::<Vec<_>>(), 8, gold(), 0.0, PLAIN, 1.0, 1);
    for s in [-1.0f32, 1.0] { for (y0, y1, r) in [(3.5f32, 2.9f32, 0.09f32), (4.6, 3.75, 0.07)] { limb(m, &[(skin_at(s, -14.6, y0), r), (add(lerp(skin_at(s, -15.8, y0), [0., y1, -18.6], 0.4), [s * 0.12, -0.15, 0.]), r), ([s * 0.12, y1, -18.6], r * 0.8)], 7, gold(), 0.0, PLAIN, 1.0, 1); } }

    // stern: boards, two rows of mouldings, five lit windows, a moon between scrolls, three lanterns
    m.mat = BEAM;
    let rows = 22;
    for r in 0..rows {
        let (y0, y1) = (mix(KEEL, 6.1, r as f32 / rows as f32), mix(KEEL, 6.1, (r + 1) as f32 / rows as f32));
        let c = if y0 < 0.25 { tar() } else if (4.55..5.45).contains(&y0) { band() } else { mul(oak(), 0.95) };
        let b = m.pos.len() as u32;
        for (y, u, k) in [(y0, 0.05, 1.0f32), (y1, 0.95, 0.72)] { for s in [-1.0f32, 1.0] { let p = skin_at(s, STERN, y); m.v(p, [0., -0.12, 1.], [u, p[0] / BEAM_M + r as f32 * 0.31], G0, mul(c, k * (0.88 + 0.22 * hashf(r, 5, 907)))); } }
        face(m, b, b + 1, b + 2); face(m, b + 1, b + 3, b + 2);
    }
    let back = |y: f32| skin_at(1.0, STERN, y)[2];
    for (y, w, t, c) in [(2.35f32, 0.26f32, 0.30f32, mul(oak(), 0.8)), (2.55, 0.10, 0.36, gold()), (4.42, 0.12, 0.26, gold()), (5.55, 0.12, 0.20, gold()), (6.12, 0.30, 0.24, mul(oak(), 0.8))] {
        let h = half(STERN, y) + 0.12;
        let p: Vec<V3> = (0..=6).map(|k| { let u = k as f32 / 3.0 - 1.0; [u * h, y + 0.10 * (1.0 - u * u), back(y)] }).collect();
        bent(m, &p, [0., 0., 1.], w, t, c, 0, 99);
    }
    for k in -2..=2i32 { window(m, [k as f32 * 1.12, 2.88 + 0.06 * (2 - k.abs()) as f32, back(3.4)], [1., 0., 0.], 0.74, 1.02, 0.24, false, 0, 7 + k.unsigned_abs()); }
    let mo = back(5.0) + 0.06;
    limb(m, &(0..=14).map(|k| { let u = k as f32 / 14.0; let a = mix(-2.2, 2.2, u); ([a.sin() * 0.40, 5.03 - a.cos() * 0.40, mo], 0.012 + 0.10 * (u * PI).sin()) }).collect::<Vec<_>>(), 8, gold(), 0.0, PLAIN, 1.0, 1);
    for s in [-1.0f32, 1.0] { limb(m, &(0..=22).map(|k| { let u = k as f32 / 22.0; let a = u * 9.0; let r = 0.36 * (1.0 - u) + 0.04; ([s * (2.0 - a.cos() * r - u * 0.25), 4.98 + a.sin() * r, mo], 0.045 * (1.0 - u * 0.5)) }).collect::<Vec<_>>(), 6, gold(), 0.0, PLAIN, 1.0, 1); }
    for (x, y, s) in [(-2.3f32, 6.9f32, 1.15f32), (0.0, 7.55, 1.6), (2.3, 6.9, 1.15)] {
        let z = back(6.0);
        limb(m, &[([x, 6.1, z], 0.05), ([x, y - 0.2, z + 0.1], 0.04), ([x, y + 0.16, z + 0.28], 0.035), ([x, y + 0.05, z + 0.48], 0.03)], 6, gold(), 0.0, PLAIN, 1.0, 1);
        crate::reg_magia::lantern(m, [x, y, z + 0.48], s, 0);
    }

    // waist: grating over the hold, boat on chocks, cargo
    m.mat = BEAM;
    for k in 0..4 { let v = [([0.0f32, -0.85f32], 2.3f32), ([0.0, 0.85], 2.3), ([-1.1, 0.0], 1.6), ([1.1, 0.0], 1.6)][k]; block(m, Xf::yaw([v.0[0], MAIN, -3.2 + v.0[1]], if k < 2 { 0.0 } else { PI * 0.5 }, [1.; 3]), [v.1, 0.2, 0.14], 0.02, 0.003, oak(), 0, 100); }
    m.mat = PLAIN;
    m.cube([0., MAIN + 0.01, -3.2], [2.1, 0.06, 1.6], hex(0x16110e));
    m.mat = BEAM;
    for k in 0..9 { block(m, Xf::at([-0.96 + 0.24 * k as f32, MAIN + 0.08, -3.2]), [0.08, 0.09, 1.6], 0.01, 0.0, mul(oak(), 1.1), 1, 101); }
    for k in 0..7 { block(m, Xf::at([0., MAIN + 0.10, -3.92 + 0.24 * k as f32]), [2.1, 0.09, 0.08], 0.01, 0.0, mul(oak(), 1.0), 1, 102); }
    let mut spare = vec![];
    for (c, s) in cargo_barrels() { barrel(m, &mut spare, c, s); }
    for (c, s, a) in cargo_crates() { crate_(m, &mut spare, c, s, a); }
    coil(m, [2.6, MAIN, -5.9], 0.34);
    coil(m, [-2.9, QUARTER, 14.2], 0.30);
    coil(m, [1.5, FORE, -13.2], 0.30);
    // capstan
    let c = CAPSTAN;
    sea::turned(m, c, &[(0.52, 0.0), (0.52, 0.12), (0.30, 0.16), (0.26, 0.55), (0.34, 0.78), (0.46, 0.80), (0.46, 1.02), (0.40, 1.06), (0.0, 1.08)], 14, oak(), BEAM);
    for k in 0..6 { let a = k as f32 / 6.0 * TAU; let d = [a.cos(), 0., a.sin()]; limb(m, &[(add(c, add(mul(d, 0.3), [0., 0.91, 0.])), 0.045), (add(c, add(mul(d, 1.45), [0., 0.91, 0.])), 0.035)], 6, mul(oak(), 1.3), 0.0, BEAM, 1.0, 1); }
    // pedestal of the wheel, binnacle
    m.mat = BEAM;
    for s in [-1.0f32, 1.0] { post(m, [0., QUARTER, WHEEL[2] - 0.05 + s * 0.24], [0., QUARTER + 1.22, WHEEL[2] - 0.05 + s * 0.24], 0.22, 0.12, oak(), 0, 110); }
    m.mat = BEAM;
    block(m, Xf::at([0., QUARTER, WHEEL[2] - 1.05]), [0.62, 0.95, 0.46], 0.04, 0.004, mul(oak(), 0.9), 0, 111);
    sea::turned(m, [0., QUARTER + 0.95, WHEEL[2] - 1.05], &[(0.24, 0.0), (0.25, 0.06), (0.20, 0.12), (0.17, 0.10), (0.0, 0.09)], 14, sea::brass(), PLAIN);
    masts(m);
    std::mem::take(m)
}
fn cargo_barrels() -> [(V3, f32); 6] { [([-3.35, MAIN, 0.2], 1.0), ([-3.35, MAIN, 1.05], 1.0), ([-2.65, MAIN, 0.6], 1.0), ([3.3, MAIN, 1.0], 1.0), ([1.55, MAIN, 6.4], 0.9), ([-1.2, FORE, -10.3], 0.8)] }
fn cargo_crates() -> [(V3, f32, f32); 4] { [([3.25, MAIN, -0.7], 0.85, 0.1), ([3.25, MAIN + 0.85, -0.65], 0.55, 0.4), ([2.45, MAIN, -0.55], 0.6, -0.2), ([-1.55, MAIN, 6.4], 0.7, 0.05)] }

/// Masts, tops, bowsprit, shrouds with ratlines, stays.
fn masts(m: &mut Mesh) {
    let w = hex(0x8a6340);
    for (k, (z, h, y0)) in MASTS.into_iter().enumerate() {
        let r = [0.33f32, 0.38, 0.24][k];
        limb(m, &[([0., y0 - 0.2, z], r * 1.08), ([0., mix(y0, h, 0.35), z], r), ([0., mix(y0, h, 0.7), z], r * 0.78), ([0., h, z], r * 0.42), ([0., h + 0.02, z], 0.0)], 12, w, 0.02, BEAM, 1.0, k as u32);
        for q in 0..5 { let y = mix(y0 + 0.9, h * 0.62, q as f32 / 4.0); let rr = r * mix(1.07, 0.88, q as f32 / 4.0); limb(m, &[([0., y - 0.09, z], rr), ([0., y - 0.07, z], rr + 0.035), ([0., y + 0.07, z], rr + 0.035), ([0., y + 0.09, z], rr)], 12, hex(0x35322f), 0.0, PLAIN, 1.0, 1); }
        m.with(PLAIN).blob([0., h + 0.08, z], [0.16, 0.12, 0.16], 10, gold(), 0.0, 1);
        if k == 2 { continue; }
        // the top: a round basket
        let t = [18.6f32, 21.9][k];
        let br = [0.95f32, 1.15][k];
        sea::turned(m, [0., t, z], &[(0.24, -0.45), (br * 0.8, 0.0), (br, 0.02), (br, 0.10), (0.2, 0.10)], 14, mul(oak(), 0.9), BEAM);
        for q in 0..12 { let a = q as f32 / 12.0 * TAU; let d = [a.cos(), 0., a.sin()]; post(m, add([0., t + 0.08, z], mul(d, br * 0.94)), add([0., t + 0.92, z], mul(d, br * 1.04)), 0.10, 0.05, oak(), 0, q); }
        limb(m, &(0..=16).map(|q| { let a = q as f32 / 16.0 * TAU; ([a.cos() * br * 1.04, t + 0.94, z + a.sin() * br * 1.04], 0.05) }).collect::<Vec<_>>(), 6, oak(), 0.0, BEAM, 1.0, 1);
        // shrouds
        for s in [-1.0f32, 1.0] {
            let y = sheer(z) + 0.05;
            let foot = |q: usize| { let zz = z + 0.5 + 0.62 * q as f32; let x = half(zz, y) + 0.22; [s * x, y - 0.25, zz] };
            let head = |q: usize| [s * 0.32, t - 0.35, z + 0.05 * q as f32];
            const N: usize = 5;
            for q in 0..N {
                line(m, foot(q), head(q), 0.026, 0.0);
                m.with(PLAIN).blob(add(foot(q), [0., 0.18, 0.]), [0.09, 0.12, 0.09], 6, hex(0x3b2c22), 0.0, 1);
                line(m, foot(q), skin_at(s, foot(q)[2], y - 1.1), 0.03, 0.0);
            }
            let mid = foot(2);
            m.mat = BEAM;
            block(m, Xf::at([mid[0] - s * 0.12, mid[1] - 0.10, mid[2]]), [0.42, 0.09, 3.0], 0.02, 0.003, oak(), 0, 120);
            let n = ((t - y) / 0.42) as usize;
            for r in 2..n - 1 { let u = r as f32 / n as f32; line(m, lerp(foot(0), head(0), u), lerp(foot(N - 1), head(N - 1), u), 0.014, 0.02); }
        }
    }
    // bowsprit and the stays that hold it all together
    let tip = [0.0f32, 8.4, -25.0];
    limb(m, &[([0., 4.35, -14.6], 0.30), ([0., 6.0, -19.2], 0.25), ([0., 7.4, -22.6], 0.17), (tip, 0.09), (add(tip, [0., 0.02, -0.02]), 0.0)], 10, w, 0.02, BEAM, 1.0, 4);
    for (a, b) in [([0., 21.0, -7.5], tip), ([0., 26.0, 1.5], [0., 18.0, -7.5]), ([0., 21.4, 1.5], [0., 6.0, -7.4]), ([0., 15.2, 12.9], [0., 13.2, 1.6]), (tip, [0., 2.6, -17.6]), ([0., 26.2, 1.5], [0., 15.3, 12.9])] { line(m, a, b, 0.024, 0.12); }
    for s in [-1.0f32, 1.0] { line(m, [0., 15.0, 12.9], [s * half(15.0, 5.9), 5.9, 15.0], 0.022, 0.0); line(m, [0., 15.0, 12.9], [s * half(13.4, 5.9), 5.9, 13.4], 0.022, 0.0); line(m, [0., 25.6, 1.5], [s * half(6.8, 3.4), 3.4, 6.8], 0.022, 0.0); }
}

/// The captain's cabin under the quarterdeck, lit by its own lamps.
pub fn cabin() -> Mesh {
    let mut m = Mesh::default();
    let m = &mut m;
    let (z0, z1) = (QUARTER_Z + 0.03, STERN - 0.12);
    laid(m, MAIN + 0.004, [z0, z1], 1.0, hex(0x7d5a3c), 0.18);
    let ceil = QUARTER - 0.17;
    laid(m, ceil, [z0, z1], -1.0, hex(0x6b4c34), 0.18);
    for s in [-1.0f32, 1.0] { strakes(m, s, [z0, z1], |_| MAIN, |_| ceil, 8, 0.24, |y, _| if y < MAIN + 0.9 { hex(0x5d4231) } else { hex(0x8a6a4a) }, 77); let p: Vec<V3> = (0..=6).map(|k| { let z = mix(z0, z1, k as f32 / 6.0); [s * (half(z, MAIN + 0.95) - 0.24), MAIN + 0.95, z] }).collect(); bent(m, &p, [-s, 0., 0.], 0.10, 0.06, gold(), 0, 5); }
    bulkhead(m, z0, MAIN, ceil, 1.0, Some((0.62, 1.98)), 0.2, hex(0x6f5038));
    bulkhead(m, z1, MAIN, ceil, -1.0, None, 0.2, hex(0x6f5038));
    for k in 0..7 { let z = z0 + 0.5 + 1.15 * k as f32; let w = half(z, 4.4) - 0.24; beam(m, [-w, ceil, z], [w, ceil, z], [0., -1., 0.], 0.18, 0.16, hex(0x553c2b), 0, k); }
    for k in -2..=2i32 { let mut w = Mesh::default(); window(&mut w, [0.; 3], [1., 0., 0.], 0.72, 1.0, 0.2, false, 0, 3); for (q, u) in w.uv2.iter_mut().enumerate() { if u[0] > 0.0 { w.col[q] = [0.42, 0.62, 0.72, w.col[q][3]]; u[0] = 0.55; } } m.add(&w, Xf::yaw([k as f32 * 1.10, MAIN + 0.72, z1 - 0.01], PI, [1.; 3])); }
    // window seat with cushions
    m.mat = BEAM;
    block(m, Xf::at([0., MAIN, z1 - 0.32]), [5.2, 0.42, 0.60], 0.02, 0.004, hex(0x654833), 0, 8);
    m.mat = CLOTH;
    for k in 0..4 { block(m, Xf::at([-1.95 + 1.3 * k as f32, MAIN + 0.42, z1 - 0.32]), [1.24, 0.12, 0.54], 0.05, 0.01, hex(0x7c2f2c), 0, 9 + k); }
    // chart table, chair, rug
    m.mat = WEAVE;
    m.cube([0., MAIN + 0.006, 10.4], [3.6, 0.02, 3.4], hex(0x6e2a2a));
    m.cube([0., MAIN + 0.008, 10.4], [3.0, 0.025, 2.8], hex(0x2f4654));
    sea::chart_table(m, Xf::yaw([0., MAIN, 9.95], PI, [0.95; 3]), 0);
    sea::chair(m, Xf::yaw([0.1, MAIN, 11.35], PI, [1.; 3]), 0);
    for (s, z) in [(-1.0f32, 9.3f32), (1.0, 9.3)] { let mut b = Mesh::default(); sea::bookcase(&mut b, 0, if s > 0.0 { 3 } else { 8 }); m.add(&b, Xf { x: [0., 0., -s * 0.84], y: [0., 0.80, 0.], z: [-s * 0.84, 0., 0.], o: [s * (half(z, 3.0) - 0.50), MAIN, z] }); }
    // bed to starboard, chest to port
    let bx = half(12.6, 2.6) - 0.85;
    m.mat = BEAM;
    block(m, Xf::at([bx, MAIN, 12.55]), [1.1, 0.42, 2.15], 0.03, 0.004, hex(0x6b4a33), 0, 20);
    for z in [11.45f32, 13.65] { block(m, Xf::at([bx, MAIN, z]), [1.16, if z < 12.0 { 0.75 } else { 1.15 }, 0.08], 0.02, 0.004, hex(0x5d4030), 0, 21); }
    m.mat = CLOTH;
    block(m, Xf::at([bx, MAIN + 0.42, 12.55]), [0.98, 0.17, 2.05], 0.07, 0.01, hex(0xd8ccb2), 0, 22);
    block(m, Xf::at([bx, MAIN + 0.47, 12.2]), [1.04, 0.15, 1.35], 0.07, 0.015, hex(0x35505c), 0, 23);
    m.blob([bx, MAIN + 0.66, 13.3], [0.36, 0.11, 0.22], 12, hex(0xe6dcc6), 0.06, 2);
    let cx = -(half(12.4, 2.6) - 0.70);
    m.mat = BEAM;
    block(m, Xf::at([cx, MAIN, 12.4]), [0.66, 0.44, 1.1], 0.03, 0.004, hex(0x6a4630), 0, 24);
    limb(m, &[([cx, MAIN + 0.44, 11.86], 0.32), ([cx, MAIN + 0.44, 12.94], 0.32)], 14, hex(0x744d34), 0.0, BEAM, 1.0, 2);
    m.mat = PLAIN;
    for z in [12.05f32, 12.75] { limb(m, &(0..=8).map(|k| { let a = k as f32 / 8.0 * PI; ([cx + a.cos() * 0.335, MAIN + 0.44 + a.sin() * 0.335, z], 0.022) }).collect::<Vec<_>>(), 5, gold(), 0.0, PLAIN, 1.0, 1); }
    crate::reg_magia::lantern(m, [LAMPS[0][0], ceil - 0.12, LAMPS[0][2]], 0.85, 0);
    sea::candle(m, [cx, MAIN + 0.76, 12.4], 0.18);
    sea::candle(m, [-1.9, MAIN + 0.54, z1 - 0.3], 0.14);
    std::mem::take(m)
}

/// Steering wheel, axle along Z through the origin.
pub fn wheel() -> Mesh {
    let mut m = Mesh::default();
    let c = hex(0x7d5232);
    let ring = |r: f32, t: f32| -> Vec<(V3, f32)> { (0..=24).map(|k| { let a = k as f32 / 24.0 * TAU; ([a.cos() * r, a.sin() * r, 0.], t) }).collect() };
    limb(&mut m, &ring(0.60, 0.052), 8, c, 0.0, BEAM, 0.8, 1);
    limb(&mut m, &ring(0.545, 0.018), 6, sea::brass(), 0.0, PLAIN, 0.8, 1);
    limb(&mut m, &[([0., 0., -0.30], 0.0), ([0., 0., -0.30], 0.06), ([0., 0., -0.10], 0.06), ([0., 0., -0.09], 0.15), ([0., 0., 0.09], 0.15), ([0., 0., 0.10], 0.07), ([0., 0., 0.14], 0.0)], 12, sea::brass(), 0.0, PLAIN, 1.0, 1);
    for k in 0..8 { let a = k as f32 / 8.0 * TAU; let p = |r: f32| [a.cos() * r, a.sin() * r, 0.]; limb(&mut m, &[(p(0.1), 0.032), (p(0.3), 0.044), (p(0.56), 0.028), (p(0.66), 0.024), (p(0.76), 0.038), (p(0.86), 0.022), (p(0.87), 0.0)], 7, mul(c, 1.1), 0.0, BEAM, 0.8, k); }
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
    let i = hex(0x3a3b3d);
    limb(&mut m, &(0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; ([a.sin() * 0.2, -0.2 + a.cos() * 0.2, 0.], 0.04) }).collect::<Vec<_>>(), 6, i, 0.0, PLAIN, 1.0, 1);
    limb(&mut m, &[([0., -0.4, 0.], 0.07), ([0., -2.3, 0.], 0.11)], 8, i, 0.0, PLAIN, 1.0, 1);
    limb(&mut m, &[([0., -0.62, -0.85], 0.06), ([0., -0.62, 0.], 0.13), ([0., -0.62, 0.85], 0.06)], 8, oak(), 0.0, BEAM, 1.0, 1);
    limb(&mut m, &(0..=12).map(|k| { let a = mix(-1.15, 1.15, k as f32 / 12.0); ([a.sin() * 0.95, -1.42 - a.cos() * 0.95, 0.], 0.10 - 0.04 * (a / 1.15).abs()) }).collect::<Vec<_>>(), 8, i, 0.0, PLAIN, 1.0, 1);
    for s in [-1.0f32, 1.0] { m.tri_flat([s * 0.95, -1.55, 0.], [s * 0.55, -1.78, 0.22], [s * 0.55, -1.78, -0.22], i); m.tri_flat([s * 0.95, -1.55, 0.], [s * 0.55, -1.78, -0.22], [s * 0.55, -1.78, 0.22], i); }
    limb(&mut m, &[([0., 0., 0.], 0.03), ([0., 14.0, 0.], 0.03)], 4, rope(), 0.0, PLAIN, 1.0, 1);
    m
}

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
            if z > QUARTER_Z { put([s * hi, QUARTER - 0.2, z0], [s * (hi + 0.5), side_top(z), z1]); }
        }
    }
    put([-1.3, FORE, BOW - 0.6], [1.3, FORE + 1.5, BOW + 0.8]);
    put([-4.0, -1.5, STERN - 0.15], [4.0, 6.2, STERN + 0.4]);
    // front of the cabin with its door
    for s in [-1.0f32, 1.0] { put([s * 0.60, MAIN, QUARTER_Z - 0.08], [s * 4.4, QUARTER, QUARTER_Z + 0.08]); put([0.0, QUARTER, QUARTER_Z + 0.02], [s * 2.15, QUARTER + 1.0, QUARTER_Z + 0.22]); put([0.0, FORE, FORE_Z - 0.22], [s * 1.8, FORE + 0.95, FORE_Z - 0.02]); }
    put([-0.62, MAIN + 2.0, QUARTER_Z - 0.08], [0.62, QUARTER, QUARTER_Z + 0.08]);
    for s in [-1.0f32, 1.0] {
        for k in 0..8 { let r = (QUARTER - MAIN) / 8.0; put([s * 2.2, MAIN, 4.30 + 0.36 * k as f32], [s * 3.3, MAIN + r * (k + 1) as f32, 7.05]); }
        for k in 0..4 { let r = (FORE - MAIN) / 4.0; put([s * 1.85, MAIN, -7.98 - 0.34 * k as f32], [s * 2.85, MAIN + r * (k + 1) as f32, FORE_Z]); }
        for z in [-3.9f32, 3.6] { let w = half(z, 2.8); put([s * (w - 1.6), MAIN, z - 0.36], [s * w, MAIN + 0.85, z + 0.36]); }
    }
    for (z, h, y) in MASTS { let r = if h < 16.0 { 0.24 } else { 0.38 }; put([-r, y, z - r], [r, h, z + r]); }
    for (k, t) in [(0usize, 18.6f32), (1, 21.9)] { let z = MASTS[k].0; let r = [0.95f32, 1.15][k]; put([-r, t - 0.2, z - r], [r, t + 0.1, z + r]); for s in [-1.0f32, 1.0] { put([s * r, t, z - r], [s * (r + 0.12), t + 0.95, z + r]); put([-r, t, z + s * r], [r, t + 0.95, z + s * (r + 0.12)]); } }
    for (c, s) in cargo_barrels() { put([c[0] - 0.33 * s, c[1], c[2] - 0.33 * s], [c[0] + 0.33 * s, c[1] + 0.9 * s, c[2] + 0.33 * s]); }
    for (c, s, _) in cargo_crates() { put([c[0] - s * 0.5, c[1], c[2] - s * 0.5], [c[0] + s * 0.5, c[1] + s, c[2] + s * 0.5]); }
    put([-1.2, MAIN, -4.1], [1.2, MAIN + 0.2, -2.3]);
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
