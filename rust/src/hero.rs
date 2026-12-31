//! The old wizard: mesh, skeleton posed by code, and cloth (robe, cloak, beard, hair) solved as a mass-spring net.
//! Everything is expressed relative to the feet, in world axes. Forward is -Z in the bind pose, right is +X.
use crate::mesh::*;
use crate::noise::*;
use godot::prelude::*;
use std::f32::consts::{PI, TAU};

pub const BONES: usize = 16;
const PELVIS: usize = 0;
const CHEST: usize = 1;
const HEAD: usize = 2;
const ARM_R: usize = 3;
const ARM_L: usize = 5;
const LEG_R: usize = 7;
const LEG_L: usize = 9;
const STAFF: usize = 11;
const BROOM: usize = 12;
const LAMP: usize = 13;
const TIP: usize = 14;
/// Joints in the bind pose.
const JOINT: [V3; BONES] = [
    [0., 0.98, 0.], [0., 1.18, 0.], [0., 1.50, 0.], [0.19, 1.42, 0.], [0.21, 1.13, 0.], [-0.19, 1.42, 0.], [-0.21, 1.13, 0.],
    [0.10, 0.95, 0.], [0.10, 0.52, 0.], [-0.10, 0.95, 0.], [-0.10, 0.52, 0.], [0.; 3], [0., 0.10, 0.], [0.17, 1.60, 0.], [0.0, 1.977, 0.145], [0.; 3],
];
const UPPER: f32 = 0.29;
const FORE: f32 = 0.27;
const THIGH: f32 = 0.43;
const SHIN: f32 = 0.43;

/// Cloth nets: columns, rows, wraps around, first control point.
struct Net { nu: usize, nv: usize, wrap: bool, at: usize }
const NETS: [Net; 4] = [
    Net { nu: 14, nv: 7, wrap: true, at: 0 },     // robe skirt
    Net { nu: 9, nv: 8, wrap: false, at: 98 },    // cloak
    Net { nu: 5, nv: 5, wrap: false, at: 170 },   // beard
    Net { nu: 7, nv: 5, wrap: false, at: 195 },   // hair
];
pub const POINTS: usize = 230;

fn vg(a: V3) -> Vector3 { Vector3::new(a[0], a[1], a[2]) }

// ---------------------------------------------------------------- mesh

fn blue() -> C3 { hex(0x2d63a6) }
fn blue_d() -> C3 { hex(0x214a80) }
fn gold() -> C3 { hex(0xd9ac4e) }
fn leather() -> C3 { hex(0x7b4a2c) }
fn white() -> C3 { hex(0xf4f0e6) }
fn skin() -> C3 { hex(0xe9b690) }

/// Adds a part and binds it. `w` gives (bone a, bone b, weight of b) from the bind position.
fn bind(m: &mut Mesh, part: &Mesh, w: impl Fn(V3) -> (usize, usize, f32)) {
    let s = m.pos.len();
    m.add(part, Xf::at([0.; 3]));
    for k in s..m.pos.len() {
        let (a, b, t) = w(m.pos[k]);
        m.uv2[k] = [(a + 16 * b) as f32, t.clamp(0.0, 1.0)];
    }
}
fn part(f: impl FnOnce(&mut Mesh)) -> Mesh { let mut m = Mesh::default(); f(&mut m); m }
fn squash(m: &mut Mesh, c: V3, s: V3) { for p in &mut m.pos { for k in 0..3 { p[k] = c[k] + (p[k] - c[k]) * s[k]; } } }

/// Sheet over a net, both faces. `col` picks the paint from (u, v, inside).
fn sheet(m: &mut Mesh, net: usize, nu: usize, nv: usize, col: impl Fn(f32, f32, bool) -> C3) {
    for side in [1.0f32, -1.0] {
        let b = m.pos.len() as u32;
        for j in 0..=nv { for i in 0..=nu {
            let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
            m.v([0., 0., 0.006 * side], [0., 0., side], [u, v], [1000.0 + net as f32, side], col(u, v, side < 0.0));
        } }
        let w = nu as u32 + 1;
        for j in 0..nv as u32 { for i in 0..nu as u32 {
            let a = b + j * w + i;
            if side > 0.0 { m.tri(a, a + 1, a + w); m.tri(a + 1, a + w + 1, a + w); } else { m.tri(a, a + w, a + 1); m.tri(a + 1, a + w, a + w + 1); }
        } }
    }
}
/// Tapered lock of hair that follows a net from v0 to v1 at column u.
fn lock(m: &mut Mesh, net: usize, u: f32, v0: f32, v1: f32, r: f32, drift: f32, lift: f32, c: C3) {
    let (seg, rows) = (6usize, 8usize);
    let b = m.pos.len() as u32;
    for j in 0..=rows {
        let t = j as f32 / rows as f32;
        let rr = r * (0.35 + 1.5 * t.powf(0.6)) * (1.0 - t.powf(2.2)).max(0.0).sqrt() + 0.001;
        for i in 0..=seg {
            let a = (i % seg) as f32 / seg as f32 * TAU;
            m.v([a.cos() * rr, 0., a.sin() * rr * 0.7 + lift * (1.0 - t * 0.4)], [a.cos(), 0., a.sin()], [(u + drift * t * t).clamp(0.0, 1.0), v0 + (v1 - v0) * t], [1000.0 + net as f32, 0.0], mul(c, 0.84 + 0.16 * a.sin().max(-0.4) + 0.05 * t));
        }
    }
    let w = seg as u32 + 1;
    for j in 0..rows as u32 { for i in 0..seg as u32 { let a = b + j * w + i; m.tri(a, a + w, a + 1); m.tri(a + 1, a + w, a + w + 1); } }
}

pub fn wizard() -> Mesh {
    let mut m = Mesh::default();
    // torso
    let mut t = part(|m| m.lathe(&[(0.215, 0.90, blue_d(), 0.), (0.205, 0.98, blue(), 0.), (0.195, 1.06, blue(), 0.), (0.215, 1.18, blue(), 0.), (0.235, 1.30, blue(), 0.), (0.225, 1.39, blue(), 0.), (0.15, 1.46, blue(), 0.), (0.085, 1.50, blue_d(), 0.), (0.07, 1.54, skin(), 0.)], 22, 0.04, 6));
    squash(&mut t, [0.; 3], [1.0, 1.0, 0.80]);
    bind(&mut m, &t, |p| (PELVIS, CHEST, (p[1] - 1.02) / 0.16));
    // front seam and collar in gold thread
    bind(&mut m, &part(|m| { m.tube(&[([0.0, 1.46, -0.125], 0.010), ([0.0, 1.30, -0.188], 0.010), ([0.0, 1.10, -0.162], 0.010)], 5, gold(), 0., 1); m.lathe(&[(0.10, 1.475, gold(), 0.), (0.118, 1.487, gold(), 0.), (0.095, 1.50, gold(), 0.)], 16, 0., 1); }), |p| (PELVIS, CHEST, (p[1] - 1.02) / 0.16));
    // belt, buckle, pouches, flask
    let mut b = part(|m| m.lathe(&[(0.212, 0.985, leather(), 0.), (0.226, 0.995, leather(), 0.), (0.226, 1.045, leather(), 0.), (0.212, 1.055, leather(), 0.)], 22, 0., 6));
    squash(&mut b, [0.; 3], [1.0, 1.0, 0.82]);
    b.add(&part(|m| { m.cube([0., 0.975, -0.19], [0.075, 0.085, 0.018], gold()); m.cube([0., 0.99, -0.20], [0.045, 0.055, 0.012], leather()); }), Xf::at([0.; 3]));
    for (a, s) in [(0.75f32, 1.0f32), (2.35, 1.15), (-0.8, 0.85)] {
        let c = [a.sin() * 0.235, 0.94, -a.cos() * 0.195];
        b.add(&part(|m| { m.blob([0., 0., 0.], [0.058, 0.068, 0.036], 10, mul(leather(), 1.15), 0.1, 3); m.blob([0., 0.035, -0.008], [0.062, 0.036, 0.040], 10, leather(), 0.05, 4); m.blob([0., 0.012, -0.046], [0.010; 3], 6, gold(), 0., 1); }), Xf::yaw(c, -a, [s; 3]));
    }
    b.add(&part(|m| m.lathe(&[(0.024, 0., hex(0x54b8a8), 0.), (0.032, 0.03, hex(0x54b8a8), 0.), (0.026, 0.062, hex(0x54b8a8), 0.), (0.011, 0.078, hex(0x9ae0d0), 0.), (0.012, 0.098, hex(0xb08a5a), 0.), (0.0, 0.10, hex(0xb08a5a), 0.)], 9, 0., 1)), Xf::at([0.235, 0.88, -0.04]));
    // satchel at the left hip
    b.add(&part(|m| { m.blob([0., 0., 0.], [0.052, 0.115, 0.135], 12, mul(leather(), 1.25), 0.10, 7); m.blob([-0.012, 0.045, 0.], [0.052, 0.085, 0.142], 12, leather(), 0.06, 8); m.cube([-0.062, -0.02, -0.012], [0.012, 0.06, 0.024], gold()); }), Xf::at([-0.285, 0.86, 0.03]));
    bind(&mut m, &b, |_| (PELVIS, PELVIS, 0.0));
    // strap of the satchel across the chest
    let strap: Vec<(V3, f32)> = (0..=10).map(|k| { let u = k as f32 / 10.0; let a = -1.45 + 2.7 * u; ([a.sin() * 0.238, 0.98 + 0.47 * u, -a.cos() * 0.196 - 0.004], 0.015) }).collect();
    bind(&mut m, &part(|m| m.tube(&strap, 5, leather(), 0., 1)), |p| (PELVIS, CHEST, (p[1] - 1.02) / 0.16));
    // backpack over the cloak, with bedroll, rope and a hanging pot
    let pack = part(|m| {
        m.blob([0., 1.20, 0.36], [0.165, 0.185, 0.115], 14, mul(leather(), 1.05), 0.10, 15);
        m.blob([0., 1.315, 0.365], [0.175, 0.085, 0.13], 14, mul(leather(), 0.75), 0.06, 16);
        m.blob([0., 1.13, 0.455], [0.10, 0.075, 0.05], 10, mul(leather(), 1.2), 0.08, 17);
        for x in [-0.075f32, 0.075] { m.tube(&[([x, 1.38, 0.41], 0.012), ([x, 1.30, 0.492], 0.012), ([x, 1.21, 0.490], 0.012)], 5, hex(0x4a2c1a), 0., 1); m.cube([x, 1.20, 0.487], [0.03, 0.03, 0.02], gold()); }
        m.tube(&[([-0.242, 1.435, 0.35], 0.004), ([-0.24, 1.435, 0.35], 0.070), ([-0.23, 1.435, 0.35], 0.076), ([0.23, 1.435, 0.35], 0.076), ([0.24, 1.435, 0.35], 0.070), ([0.242, 1.435, 0.35], 0.005)], 12, hex(0xb8935c), 0.05, 17);
        for x in [-0.14f32, 0.14] { m.tube(&[([x - 0.014, 1.435, 0.35], 0.081), ([x + 0.014, 1.435, 0.35], 0.081)], 12, hex(0x5a3a22), 0., 1); }
        for s in [-1.0f32, 1.0] { m.tube(&[([0.12 * s, 1.40, 0.25], 0.017), ([0.135 * s, 1.475, 0.04], 0.018), ([0.15 * s, 1.40, -0.155], 0.018), ([0.165 * s, 1.24, -0.165], 0.017), ([0.21 * s, 1.12, 0.0], 0.015), ([0.13 * s, 1.08, 0.28], 0.015)], 6, mul(leather(), 0.8), 0., 1); }
        let i = hex(0x6a6870);
        let mut p = Mesh::default();
        p.lathe(&[(0.02, -0.055, i, 0.), (0.055, -0.045, i, 0.), (0.06, 0.03, i, 0.), (0.052, 0.03, i, 0.), (0.0, -0.03, mul(i, 0.4), 0.)], 10, 0., 1);
        m.add(&p, Xf::at([0.205, 1.12, 0.36]));
    });
    bind(&mut m, &pack, |_| (CHEST, CHEST, 0.0));
    // arms: wide sleeves with a turned cuff
    for (s, arm) in [(1.0f32, ARM_R), (-1.0, ARM_L)] {
        let sl = part(|m| {
            m.tube(&[([0.13 * s, 1.43, 0.], 0.085), ([0.19 * s, 1.415, 0.], 0.098), ([0.203 * s, 1.30, 0.], 0.090), ([0.21 * s, 1.18, 0.], 0.088), ([0.212 * s, 1.12, 0.], 0.092), ([0.215 * s, 1.03, 0.012], 0.104), ([0.218 * s, 0.94, 0.028], 0.122)], 14, blue(), 0.10, 10);
            m.tube(&[([0.218 * s, 0.945, 0.028], 0.127), ([0.2185 * s, 0.915, 0.031], 0.129)], 14, gold(), 0.04, 10);
            m.tube(&[([0.2185 * s, 0.917, 0.031], 0.121), ([0.217 * s, 1.0, 0.018], 0.09)], 14, blue_d(), 0.0, 10);
            m.tube(&[([0.215 * s, 1.0, 0.], 0.042), ([0.219 * s, 0.87, 0.], 0.032)], 8, hex(0xd8cdb4), 0., 1);
        });
        bind(&mut m, &sl, |p| (arm, arm + 1, (1.19 - p[1]) / 0.12));
        let h = part(|m| {
            m.blob([0.22 * s, 0.845, -0.002], [0.030, 0.045, 0.040], 9, skin(), 0.05, 11);
            // fingers closed around a shaft
            for q in 0..4 { let z = -0.030 + 0.019 * q as f32; m.tube(&[([0.222 * s, 0.825, z], 0.0105), ([0.205 * s, 0.796, z], 0.0105), ([0.183 * s, 0.795, z], 0.0100), ([0.176 * s, 0.815, z], 0.0085)], 6, mul(skin(), 1.02), 0., 1); }
            m.tube(&[([0.215 * s, 0.855, -0.036], 0.0125), ([0.195 * s, 0.832, -0.042], 0.011), ([0.180 * s, 0.822, -0.020], 0.009)], 6, skin(), 0., 1);
        });
        bind(&mut m, &h, |_| (arm + 1, arm + 1, 0.0));
    }
    // legs: trousers and tall boots
    for (s, leg) in [(1.0f32, LEG_R), (-1.0, LEG_L)] {
        let x = 0.10 * s;
        let boot = mul(leather(), 0.9);
        let l = part(|m| {
            m.tube(&[([x, 0.97, 0.], 0.095), ([x, 0.75, 0.], 0.085), ([x, 0.55, 0.], 0.070), ([x, 0.42, 0.005], 0.068)], 10, hex(0x5a5046), 0.05, 2);
            m.tube(&[([x, 0.46, 0.005], 0.060), ([x, 0.455, 0.005], 0.086), ([x, 0.40, 0.005], 0.088), ([x, 0.395, 0.005], 0.078), ([x, 0.25, 0.01], 0.070), ([x, 0.13, 0.01], 0.058), ([x, 0.06, 0.005], 0.062)], 12, boot, 0.04, 8);
            for y in [0.30f32, 0.16] { m.tube(&[([x, y - 0.012, 0.01], 0.075 - (0.30 - y) * 0.06), ([x, y + 0.012, 0.01], 0.076 - (0.30 - y) * 0.06)], 12, mul(boot, 0.6), 0., 1); m.cube([x + 0.066 * s, y - 0.015, 0.01], [0.018, 0.03, 0.03], gold()); }
        });
        bind(&mut m, &l, |p| (leg, leg + 1, (0.58 - p[1]) / 0.12));
        let f = part(|m| {
            m.blob([x, 0.060, -0.055], [0.055, 0.055, 0.135], 12, boot, 0.05, 9);
            m.blob([x, 0.075, 0.015], [0.056, 0.065, 0.065], 10, boot, 0.04, 9);
            m.cube([x, 0.0, -0.05], [0.10, 0.022, 0.25], hex(0x3a2416));
        });
        bind(&mut m, &f, |_| (leg + 1, leg + 1, 0.0));
    }
    head(&mut m);
    // nets
    let trim = |v: f32, inside: bool, a: C3| if v > 0.93 && v < 0.985 && !inside { gold() } else if inside { mul(a, 0.55) } else { mul(a, 1.0 - 0.18 * v) };
    sheet(&mut m, 0, 56, 14, |_, v, i| trim(v, i, mul(blue(), 0.92)));
    sheet(&mut m, 1, 36, 18, |u, v, i| if i { hex(0x9a7a48) } else if u < 0.02 || u > 0.98 { gold() } else { trim(v, i, hex(0x27588f)) });
    let mut g = Rng::new(31);
    for k in 0..17 { let u = k as f32 / 16.0; let mid = 1.0 - (u * 2.0 - 1.0).abs(); lock(&mut m, 2, u, 0.0, 0.52 + 0.46 * mid * g.range(0.8, 1.0), 0.030 + 0.012 * mid, g.s() * 0.10, 0.010 + 0.022 * mid, mul(white(), g.range(0.93, 1.04))); }
    for k in 0..7 { let u = 0.2 + 0.6 * k as f32 / 6.0; lock(&mut m, 2, u, 0.05, 0.66 + 0.2 * g.f(), 0.030, g.s() * 0.12, 0.045, mul(white(), g.range(0.96, 1.05))); }
    for k in 0..19 { let u = k as f32 / 18.0; lock(&mut m, 3, u, 0.0, g.range(0.74, 1.0), 0.036, g.s() * 0.10, 0.004, mul(white(), g.range(0.90, 1.03))); }
    for k in 0..9 { let u = 0.08 + 0.84 * k as f32 / 8.0; lock(&mut m, 3, u, 0.0, g.range(0.55, 0.85), 0.036, g.s() * 0.14, 0.026, mul(white(), g.range(0.96, 1.05))); }
    staff(&mut m);
    m
}

fn head(m: &mut Mesh) {
    let c = [0., 1.645, 0.];
    let h = part(|m| {
        m.blob(c, [0.104, 0.130, 0.112], 18, skin(), 0.03, 12);
        // cheeks, nose, ears
        for s in [-1.0f32, 1.0] { m.blob([0.050 * s, 1.615, -0.082], [0.036, 0.028, 0.028], 9, hex(0xe8a488), 0., 1); m.blob([0.105 * s, 1.64, 0.008], [0.016, 0.034, 0.022], 8, hex(0xdfa07e), 0., 1); }
        m.tube(&[([0., 1.668, -0.106], 0.012), ([0., 1.642, -0.126], 0.016), ([0., 1.618, -0.140], 0.021), ([0., 1.604, -0.130], 0.012)], 8, hex(0xe4a484), 0.05, 13);
        for s in [-1.0f32, 1.0] {
            // eyes under heavy brows, round spectacles
            m.blob([0.040 * s, 1.655, -0.101], [0.017, 0.012, 0.010], 9, hex(0xf6f2ea), 0., 1);
            m.blob([0.039 * s, 1.654, -0.110], [0.008, 0.009, 0.004], 8, hex(0x2a4a6a), 0., 1);
            m.tube(&[([0.012 * s, 1.676, -0.114], 0.009), ([0.042 * s, 1.684, -0.115], 0.012), ([0.074 * s, 1.676, -0.095], 0.010), ([0.092 * s, 1.662, -0.076], 0.002)], 6, white(), 0.3, 3);
            let ring: Vec<(V3, f32)> = (0..=20).map(|k| { let a = k as f32 / 20.0 * TAU; ([0.044 * s + a.cos() * 0.034, 1.650 + a.sin() * 0.034, -0.128 + 0.010 * (a.cos() * s).max(0.0)], 0.0035) }).collect();
            m.tube(&ring, 5, gold(), 0., 1);
            m.tube(&[([0.077 * s, 1.655, -0.119], 0.003), ([0.106 * s, 1.655, -0.03], 0.003), ([0.108 * s, 1.645, 0.02], 0.003)], 4, gold(), 0., 1);
            // moustache
            m.tube(&[([0.006 * s, 1.598, -0.134], 0.013), ([0.036 * s, 1.588, -0.130], 0.017), ([0.070 * s, 1.560, -0.108], 0.013), ([0.090 * s, 1.520, -0.095], 0.002)], 7, white(), 0.15, 5);
            m.tube(&[([0.100 * s, 1.67, -0.035], 0.018), ([0.108 * s, 1.60, -0.045], 0.024), ([0.092 * s, 1.53, -0.060], 0.022)], 7, white(), 0.2, 5);
        }
        m.tube(&[([-0.011, 1.655, -0.131], 0.003), ([0., 1.661, -0.134], 0.003), ([0.011, 1.655, -0.131], 0.003)], 4, gold(), 0., 1);
        // hair covers the skull; no scalp ever shows under the brim
        m.blob([0., 1.630, 0.020], [0.112, 0.092, 0.112], 16, white(), 0.06, 5);
        m.blob([0., 1.545, -0.070], [0.070, 0.050, 0.058], 10, white(), 0.15, 5);
    });
    bind(m, &h, |_| (HEAD, HEAD, 0.0));
    // hat: broad soft brim and a tall cone that folds over
    let (hat, dark) = (hex(0x2f5f9c), hex(0x1f4270));
    // pulled down to the brows and tipped back a little
    let wear = |mut q: Mesh| { let (s, c) = 0.15f32.sin_cos(); let t = |p: V3| [p[0], p[1] * c - p[2] * s, p[1] * s + p[2] * c]; for p in &mut q.pos { *p = add(t(sub(*p, [0., 1.745, 0.])), [0., 1.69, 0.]); } for n in &mut q.nrm { *n = t(*n); } q };
    let brim = wear(part(|m| {
        for (side, col) in [(1.0f32, hat), (-1.0, dark)] {
            let b = m.pos.len() as u32;
            let (seg, rings) = (40u32, 6u32);
            for j in 0..=rings { for i in 0..=seg {
                let a = (i % seg) as f32 / seg as f32 * TAU;
                let t = j as f32 / rings as f32;
                let r = 0.110 + (0.285 + 0.018 * (a * 2.0 + 0.7).sin() + 0.012 * (a * 5.0).sin()) * t;
                let y = 0.006 * side - 0.055 * t * t + t * t * (0.040 * (a * 2.0 + 0.6).cos() + 0.016 * (a * 5.0 + 1.0).sin()) + 0.02 * (t - 0.85).max(0.0) * 6.0 + t * t * 0.075 * (-a.sin()).max(0.0).powi(2);
                m.v([a.cos() * r, 1.752 + y, a.sin() * r * 1.06], norm([a.cos() * 0.25 * t, side, a.sin() * 0.25 * t]), [i as f32 / seg as f32, t], G0, if t > 0.99 { mul(col, 0.8) } else { col });
            } }
            for j in 0..rings { for i in 0..seg { let a = b + j * (seg + 1) + i; let w = seg + 1; if side > 0.0 { m.tri(a, a + 1, a + w); m.tri(a + 1, a + w + 1, a + w); } else { m.tri(a, a + w, a + 1); m.tri(a + 1, a + w, a + w + 1); } } }
        }
    }));
    const G0: [f32; 2] = [0.0, 0.0];
    bind(m, &brim, |_| (HEAD, HEAD, 0.0));
    let cone = wear(part(|m| m.tube(&[([0., 1.735, 0.], 0.142), ([0., 1.79, 0.002], 0.132), ([0., 1.85, 0.010], 0.112), ([0.004, 1.885, 0.018], 0.108), ([0.006, 1.94, 0.034], 0.088), ([0.010, 1.975, 0.048], 0.085), ([0.012, 2.03, 0.075], 0.064), ([0.010, 2.065, 0.105], 0.060), ([0.004, 2.09, 0.150], 0.044), ([-0.006, 2.09, 0.195], 0.036), ([-0.018, 2.06, 0.240], 0.021), ([-0.026, 2.015, 0.268], 0.004)], 22, hat, 0.14, 14)));
    bind(m, &cone, |p| (HEAD, TIP, (p[1] + p[2] * 0.8 - 1.95) / 0.14));
    let band = wear(part(|m| { m.tube(&[([0., 1.747, 0.], 0.146), ([0., 1.775, 0.001], 0.144), ([0., 1.792, 0.002], 0.137)], 22, leather(), 0.03, 14); m.cube([0.03, 1.75, -0.152], [0.055, 0.045, 0.014], gold()); m.cube([0.03, 1.759, -0.158], [0.030, 0.026, 0.010], leather());
        // a feather, souvenir of some road
        m.tube(&[([0.12, 1.77, 0.03], 0.004), ([0.165, 1.86, 0.075], 0.020), ([0.185, 1.95, 0.13], 0.017), ([0.185, 2.01, 0.18], 0.002)], 6, hex(0xe8e2d0), 0.1, 2); }));
    bind(m, &band, |_| (HEAD, HEAD, 0.0));
}

/// Staff in its own frame: butt at the origin, shaft up +Y, crook at the top.
fn staff(m: &mut Mesh) {
    let w = hex(0x744a2c);
    let s = part(|m| {
        let pts: Vec<(V3, f32)> = (0..=16).map(|k| { let u = k as f32 / 16.0; ([0.016 * (u * 11.0).sin(), 1.60 * u, 0.014 * (u * 8.0 + 1.0).sin()], 0.021 + 0.007 * (u * 23.0).sin().abs() + 0.010 * u * u) }).collect();
        m.tube(&pts, 9, w, 0.35, 4);
        // crook: the root curls over and holds the lantern
        m.tube(&[([-0.016, 1.58, 0.007], 0.034), ([-0.035, 1.67, 0.005], 0.037), ([-0.02, 1.76, 0.0], 0.034), ([0.045, 1.825, 0.0], 0.030), ([0.12, 1.815, 0.0], 0.026), ([0.165, 1.755, 0.0], 0.021), ([0.158, 1.70, 0.0], 0.013), ([0.13, 1.69, 0.0], 0.004)], 9, w, 0.35, 5);
        m.tube(&[([-0.03, 1.70, 0.], 0.020), ([-0.085, 1.755, 0.012], 0.014), ([-0.10, 1.81, 0.016], 0.003)], 7, w, 0.3, 6);
        for y in [1.02f32, 1.06, 1.10] { m.tube(&[([0.006, y - 0.012, -0.003], 0.031), ([0.006, y + 0.012, -0.003], 0.031)], 9, leather(), 0., 1); }
    });
    bind(m, &s, |_| (STAFF, STAFF, 0.0));
    // broom head, grown by scaling its bone
    let b = part(|m| {
        let mut g = Rng::new(77);
        for k in 0..46 {
            let a = k as f32 * 2.39996;
            let q = ((k as f32 + 0.5) / 46.0).sqrt();
            let c = mul(lerp(hex(0xb98a45), hex(0xe6c070), g.f()), g.range(0.85, 1.1));
            let l = g.range(0.42, 0.62) - 0.10 * q;
            m.tube(&[([a.cos() * 0.022 * q, 0.13, a.sin() * 0.022 * q], 0.006), ([a.cos() * 0.055 * q, 0.02, a.sin() * 0.055 * q], 0.011), ([a.cos() * 0.105 * q, -0.17, a.sin() * 0.105 * q], 0.013), ([a.cos() * (0.085 + g.f() * 0.03) * q, -l, a.sin() * (0.085 + g.f() * 0.03) * q], 0.002)], 5, c, 0.2, k);
        }
        for y in [0.10f32, 0.05, 0.0] { m.tube(&[([0., y - 0.012, 0.], 0.042 + (0.10 - y) * 0.25), ([0., y + 0.012, 0.], 0.040 + (0.10 - y) * 0.25)], 10, hex(0x8f3f34), 0., 1); }
    });
    bind(m, &b, |_| (BROOM, BROOM, 0.0));
    let l = part(|m| {
        let i = hex(0x3a3336);
        let o = [0.17, 1.60, 0.];
        let at = |y: f32, r: f32| ([0., y, 0.], r);
        let mut q = Mesh::default();
        let ring: Vec<(V3, f32)> = (0..=10).map(|k| { let a = k as f32 / 10.0 * TAU; ([a.cos() * 0.022, 0.06 + a.sin() * 0.022, 0.], 0.004) }).collect();
        q.tube(&ring, 5, i, 0., 1);
        q.tube(&[at(0.04, 0.012), at(0.02, 0.022), at(-0.01, 0.060), at(-0.02, 0.066), at(-0.026, 0.05)], 8, i, 0., 1);
        q.tube(&[at(-0.185, 0.048), at(-0.19, 0.066), at(-0.21, 0.068), at(-0.222, 0.03), at(-0.224, 0.001)], 8, i, 0., 1);
        for k in 0..6 { let a = k as f32 / 6.0 * TAU; q.tube(&[([a.cos() * 0.056, -0.02, a.sin() * 0.056], 0.005), ([a.cos() * 0.060, -0.19, a.sin() * 0.060], 0.005)], 4, i, 0., 1); }
        let s = q.pos.len();
        q.tube(&[at(-0.024, 0.030), at(-0.05, 0.048), at(-0.105, 0.052), at(-0.16, 0.048), at(-0.186, 0.030)], 10, hex(0xffd890), 0., 1);
        m.add(&q, Xf::at(o));
        // marks the glass: the shader lights it
        for c in &mut m.col[s..] { c[3] = 0.0; }
    });
    bind(m, &l, |_| (LAMP, LAMP, 0.0));
}

// ---------------------------------------------------------------- pose

/// What the flight controller knows about the body.
#[derive(Clone, Copy, Default)]
pub struct Motion {
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// ground speed on foot, m/s
    pub walk: f32,
    /// 0 on foot, 1 riding
    pub ride: f32,
    /// 0 steady .. 1 full gallop through the air
    pub rush: f32,
    /// 0 bare staff, 1 lantern grown
    pub lamp: f32,
    /// where he looks, relative to the body
    pub look: Vector2,
    /// change of velocity, for everything that dangles
    pub accel: Vector3,
    pub wind: Vector3,
    /// ground below the feet, relative to them
    pub floor: f32,
    /// ground under the right and the left foot, relative to the feet's own height
    pub steps: [f32; 2],
    pub time: f32,
}

pub struct Rig {
    phase: f32,
    pos: Vec<Vector3>,
    old: Vec<Vector3>,
    /// rest place of every point in the frame of its anchor bone
    rest: Vec<(usize, Vector3)>,
    links: Vec<(u16, u16, f32, f32)>,
    swing: Vector2,
    swing_v: Vector2,
    left: f32,
    /// eased ground under each foot, and where the feet came down last
    lift: [f32; 2],
    pub soles: [Vector3; 2],
    pub bones: [Transform3D; BONES],
    pub lamp_at: Vector3,
    pub broom_at: Vector3,
    fresh: bool,
}

fn two_bone(a: Vector3, t: Vector3, l1: f32, l2: f32, pole: Vector3) -> (Vector3, Vector3) {
    let d = t - a;
    let l = d.length().clamp(0.05, l1 + l2 - 0.002);
    let dir = d.normalized_or_zero();
    let k = ((l1 * l1 + l * l - l2 * l2) / (2.0 * l)).clamp(-l1, l1);
    let h = (l1 * l1 - k * k).max(0.0).sqrt();
    let side = (pole - dir * pole.dot(dir)).normalized_or_zero();
    (a + dir * k + side * h, a + dir * l)
}
/// Rotation that sends the bind direction -Y to `d`, keeping `x` as close to the limb's own right as it can.
fn aim(d: Vector3, right: Vector3) -> Basis {
    let y = -d.normalized();
    let x = (right - y * right.dot(y)).normalized();
    Basis::from_cols(x, y, x.cross(y))
}
fn mix3(a: Vector3, b: Vector3, t: f32) -> Vector3 { a + (b - a) * t }

impl Rig {
    pub fn new() -> Rig {
        let mut r = Rig { phase: 0.0, pos: vec![Vector3::ZERO; POINTS], old: vec![Vector3::ZERO; POINTS], rest: vec![], links: vec![], swing: Vector2::ZERO, swing_v: Vector2::ZERO, left: 0.0, lift: [0.0; 2], soles: [Vector3::ZERO; 2], bones: [Transform3D::IDENTITY; BONES], lamp_at: Vector3::ZERO, broom_at: Vector3::ZERO, fresh: true };
        for (k, n) in NETS.iter().enumerate() {
            for j in 0..n.nv { for i in 0..n.nu {
                let v = j as f32 / (n.nv - 1) as f32;
                let u = if n.wrap { i as f32 / n.nu as f32 } else { i as f32 / (n.nu - 1) as f32 };
                let (bone, p) = match k {
                    // column 0 at the front, running to his right... all nets wind so that the outside is out
                    0 => { let a = u * TAU; let q = mix(0.222, 0.40, v.powf(0.85)); (PELVIS, [a.sin() * q, mix(1.03, 0.10, v), -a.cos() * q * mix(0.84, 0.96, v)]) }
                    1 => { let a = PI + (u - 0.5) * 2.0 * mix(1.95, 1.75, v); let q = mix(0.205, 0.46, v.powf(0.8)); (CHEST, [a.sin() * q, mix(1.465, 0.20, v), -a.cos() * q * mix(0.80, 0.95, v)]) }
                    2 => { let a = (u - 0.5) * 2.1; let q = mix(0.092, 0.17, v.min(0.6)); (HEAD, [a.sin() * q, mix(1.555, 1.02 + 0.16 * (a * 0.9).powi(2), v), -a.cos() * q - 0.02 - 0.06 * v]) }
                    _ => { let a = PI + (u - 0.5) * 3.7; let q = mix(0.108, 0.19, v); (HEAD, [a.sin() * q, mix(1.648, 1.20, v), -a.cos() * q + 0.03 * v]) }
                };
                r.rest.push((bone, vg(p) - vg(JOINT[bone])));
                r.pos[n.at + j * n.nu + i] = vg(p);
                let id = |i: usize, j: usize| (n.at + j * n.nu + i) as u16;
                if j > 0 { r.links.push((id(i, j - 1), id(i, j), 0.0, 1.0)); }
                if j > 1 { r.links.push((id(i, j - 2), id(i, j), 0.0, 0.25)); }
                let nx = if i + 1 < n.nu { Some(i + 1) } else if n.wrap { Some(0) } else { None };
                if let Some(q) = nx { if j > 0 { r.links.push((id(i, j), id(q, j), 0.0, 0.7)); } }
            } }
        }
        let p = r.pos.clone();
        for l in &mut r.links { l.2 = (p[l.0 as usize] - p[l.1 as usize]).length(); }
        r
    }

    /// Advances the pose. Returns bone rows (3 vec4 each) and cloth points for the shader.
    pub fn step(&mut self, m: &Motion, dt: f32) {
        let t = m.time;
        let root = Basis::from_axis_angle(Vector3::UP, m.yaw);
        let ride = m.ride * m.ride * (3.0 - 2.0 * m.ride);
        // ---- walk cycle: feet travel back while planted, forward while lifted
        let go = (m.walk / 1.2).min(1.0);
        let stride = 0.50 + 0.17 * m.walk.min(5.0);
        self.phase = (self.phase + m.walk * dt / stride * PI).rem_euclid(TAU);
        let ph = self.phase;
        let foot = |ph: f32, s: f32| {
            let c = ph.rem_euclid(TAU);
            let (z, y) = if c < PI { (mix(-0.5, 0.5, c / PI), 0.0) } else { let q = (c - PI) / PI; (mix(0.5, -0.5, q * q * (3.0 - 2.0 * q)), (q * PI).sin()) };
            Vector3::new(0.095 * s, 0.0 + y * (0.10 + 0.03 * m.walk) * go, z * stride * go * 0.92)
        };
        for k in 0..2 { self.lift[k] += (m.steps[k] * (1.0 - m.ride) - self.lift[k]) * (1.0 - (-16.0 * dt).exp()); }
        // standing across a step, the body sinks toward the lower foot
        let sink = self.lift[0].min(self.lift[1]).min(0.0) * 0.8;
        let run = ((m.walk - 2.6) / 2.4).clamp(0.0, 1.0);
        let bob = -0.018 * go * (2.0 * ph).cos() - 0.03 * go - 0.03 * run + sink;
        let breathe = (t * 1.7).sin() * 0.006;
        let hip_w = Vector3::new(0.016 * ph.sin() * go + 0.012 * (t * 0.45).sin() * (1.0 - go), 0.95 + bob, 0.0);
        let body_w = Basis::from_axis_angle(Vector3::UP, 0.10 * go * ph.cos()) * Basis::from_axis_angle(Vector3::RIGHT, -0.05 - 0.05 * go - 0.16 * run);
        // ---- side-saddle on the broom: hips across the shaft, eyes on the road
        let sway = (t * 1.3).sin();
        let hip_r = Vector3::new(0.02, 0.80 + 0.03 * sway, 0.10);
        let turn = -1.08 + 0.25 * m.rush;
        let body_r = Basis::from_axis_angle(Vector3::RIGHT, -0.10 - 0.42 * m.rush) * Basis::from_axis_angle(Vector3::BACK, 0.04 * sway) * Basis::from_axis_angle(Vector3::UP, turn);
        // riding tilts everything around the seat
        let seat = Vector3::new(0.0, 0.85, 0.0);
        let tilt = Basis::from_axis_angle(Vector3::RIGHT, m.pitch * ride) * Basis::from_axis_angle(Vector3::BACK, m.roll * ride);
        let world = |p: Vector3| root * (seat + tilt * (p - seat));
        let hipl = mix3(hip_w, hip_r, ride);
        let bl = blend(body_w, body_r, ride);
        let hip = world(hipl);
        let b0 = root * tilt * bl;
        let bend = Basis::from_axis_angle(Vector3::RIGHT, 0.04 + breathe * 2.0 - 0.10 * ride) * Basis::from_axis_angle(Vector3::UP, -0.16 * go * ph.cos() * (1.0 - ride) + 0.42 * ride);
        let b1 = b0 * bend;
        let chest = hip + b0 * Vector3::new(0.0, JOINT[CHEST][1] - JOINT[PELVIS][1], 0.0);
        let j = |k: usize, from: usize| vg(JOINT[k]) - vg(JOINT[from]);
        let neck = chest + b1 * j(HEAD, CHEST);
        // the head turns toward the view, however the body sits
        let face = root * tilt * Basis::from_axis_angle(Vector3::UP, m.look.x.clamp(-1.0, 1.0) * (1.0 - 0.5 * ride) + 0.12 * (t * 0.37).sin() * (1.0 - go) * (1.0 - ride) - 0.12 * ride) * Basis::from_axis_angle(Vector3::RIGHT, m.look.y.clamp(-0.5, 0.5) * 0.6 + 0.05 * run);
        let b2 = blend(b1, face, 0.88);
        let mut b = [Transform3D::IDENTITY; BONES];
        let set = |b: &mut [Transform3D; BONES], k: usize, at: Vector3, bs: Basis| b[k] = Transform3D::new(bs, at - bs * vg(JOINT[k]));
        set(&mut b, PELVIS, hip, b0);
        set(&mut b, CHEST, chest, b1);
        set(&mut b, HEAD, neck, b2);
        // ---- staff: planted ahead with every second step; or the seat itself
        let beat = (ph + 2.2).rem_euclid(TAU);
        let (sz, sy) = if beat < PI { (mix(-0.5, 0.5, beat / PI), 0.0) } else { let q = (beat - PI) / PI; (mix(0.5, -0.5, q), (q * PI).sin() * 0.10) };
        let tip = Vector3::new(0.37, sy * go, -0.16 + sz * stride * go * 0.80);
        let lean = Basis::from_axis_angle(Vector3::RIGHT, -0.05 - 0.30 * sz * go) * Basis::from_axis_angle(Vector3::BACK, 0.05);
        let sb_w = lean * Basis::from_axis_angle(Vector3::UP, 1.45);
        let sb_r = Basis::from_axis_angle(Vector3::RIGHT, -PI * 0.5 + 0.10) * Basis::from_axis_angle(Vector3::UP, 0.0);
        // spins once on its way under him
        let sl = blend(sb_w, sb_r, ride) * Basis::from_axis_angle(Vector3::UP, ride * (1.0 - ride) * 9.0);
        let so = mix3(tip, Vector3::new(0.0, 0.665, 0.98), ride) + Vector3::new(0.0, 0.35, -0.35) * (ride * (1.0 - ride) * 2.0);
        let staff = Transform3D::new(root * tilt * sl, world(so));
        b[STAFF] = staff;
        let grow = |k: f32| { let k = k.clamp(0.0, 1.0); (k * k * (3.0 - 2.0 * k) * (1.0 + 0.6 * (k * PI).sin() * (1.0 - k))).max(0.001) };
        let bk = grow(ride * 1.5 - 0.5);
        let bj = vg(JOINT[BROOM]);
        b[BROOM] = staff * Transform3D::new(Basis::from_scale(Vector3::splat(bk)), bj - bj * bk);
        self.broom_at = staff * Vector3::new(0.0, -0.35, 0.0);
        // ---- lantern: a damped pendulum hanging from the crook
        let hook = staff * Vector3::new(0.160, 1.70, 0.0);
        let f = Vector2::new(m.accel.x - m.wind.x * 0.35, m.accel.z - m.wind.z * 0.35).limit_length(Some(16.0)) * -1.0;
        self.swing_v += (f * 1.6 - self.swing * 40.0 - self.swing_v * 2.6) * dt;
        self.swing = (self.swing + self.swing_v * dt).limit_length(Some(0.9));
        let lk = grow(m.lamp);
        let lb = Basis::from_axis_angle(Vector3::BACK, self.swing.x) * Basis::from_axis_angle(Vector3::RIGHT, -self.swing.y) * root * Basis::from_scale(Vector3::splat(lk * 1.15));
        b[LAMP] = Transform3D::new(lb, hook - lb * Vector3::new(0.17, 1.66, 0.0));
        self.lamp_at = hook + lb * Vector3::new(0.0, -0.16, 0.0);
        // ---- arms
        let right = b1.col_a();
        for (s, arm) in [(1.0f32, ARM_R), (-1.0, ARM_L)] {
            let sh = chest + b1 * j(arm, CHEST);
            let on_staff = |y: f32| staff * Vector3::new(0.0, y, 0.0);
            let hand = if s > 0.0 {
                // right hand keeps the staff; riding, it rests behind him on the shaft
                mix3(on_staff(1.06 + 0.05 * sz * go), on_staff(0.60), ride)
            } else {
                let sw = -ph.cos() * go;
                let free = world(Vector3::new(-0.25, 0.865 + 0.05 * sw.abs() + bob, 0.05 - 0.24 * sw - 0.05 * go - 0.08 * run));
                mix3(free, on_staff(1.38), ride)
            };
            let pole = b1 * Vector3::new(0.22 * s, -0.6, 0.8);
            // the wrist stops short of the shaft: the palm reaches it
            let dir = (hand - sh).normalized();
            let (el, wr) = two_bone(sh, hand - dir * 0.055, UPPER, FORE, pole);
            set(&mut b, arm, sh, aim(el - sh, right));
            set(&mut b, arm + 1, el, aim(wr - el, right));
        }
        // ---- legs
        for (s, leg) in [(1.0f32, LEG_R), (-1.0, LEG_L)] {
            let hj = hip + b0 * j(leg, PELVIS);
            let kick = (t * 1.1 + s).sin();
            let ground = foot(if s > 0.0 { ph } else { ph + PI }, s);
            let q = (s < 0.0) as usize;
            self.soles[q] = root * ground;
            let a_w = world(ground + Vector3::new(0.0, 0.09 + m.floor + self.lift[q], 0.0));
            // both legs over the same side, ankles nearly crossed, trailing in the wind
            let a_r = hip + b0 * Vector3::new(0.055 * s - 0.03, -0.50 - 0.06 * s + 0.02 * kick, -0.34 + 0.05 * s + 0.05 * kick) + root * Vector3::new(0.0, 0.05, 0.22) * m.rush;
            let an = mix3(a_w, a_r, ride);
            let pole = mix3(root * Vector3::new(0.05 * s, 0.0, -1.0), b0 * Vector3::new(0.0, 0.7, -1.0), ride);
            let (kn, an) = two_bone(hj, an, THIGH, SHIN, pole);
            let rt = b0.col_a();
            set(&mut b, leg, hj, aim(kn - hj, rt));
            set(&mut b, leg + 1, kn, aim(an - kn, rt));
        }
        // hat tip trails and nods
        let hj = b[HEAD] * vg(JOINT[TIP]);
        let nod = Vector2::new(-self.swing.y * 0.55 - 0.10 * m.rush, self.swing.x * 0.5) + Vector2::new((t * 2.1).sin(), (t * 1.6).cos()) * (0.03 + 0.05 * m.rush);
        set(&mut b, TIP, hj, Basis::from_axis_angle(Vector3::RIGHT, nod.x.clamp(-0.7, 0.7)) * Basis::from_axis_angle(Vector3::BACK, nod.y.clamp(-0.6, 0.6)) * b2);
        self.bones = b;
        self.cloth(m, dt);
    }

    fn cloth(&mut self, m: &Motion, dt: f32) {
        let b = self.bones;
        let goal: Vec<Vector3> = self.rest.iter().map(|(k, p)| b[*k] * (*p + vg(JOINT[*k]))).collect();
        if self.fresh || dt > 0.2 { self.pos.copy_from_slice(&goal); self.old.copy_from_slice(&goal); self.fresh = false; }
        // fixed steps keep the fabric identical at any frame rate
        const H: f32 = 1.0 / 100.0;
        self.left = (self.left + dt).min(H * 4.0);
        let cap = |p: usize, q: usize, r: f32| (b[p] * vg(JOINT[p]), b[q] * vg(JOINT[q]), r);
        let foot = |leg: usize| (b[leg + 1] * vg(JOINT[leg + 1]), b[leg + 1] * Vector3::new(JOINT[leg][0], 0.08, -0.02), 0.095f32);
        let caps = [cap(PELVIS, CHEST, 0.185), cap(CHEST, HEAD, 0.165), cap(LEG_R, LEG_R + 1, mix(0.105, 0.135, m.ride)), cap(LEG_L, LEG_L + 1, mix(0.105, 0.135, m.ride)), foot(LEG_R), foot(LEG_L)];
        while self.left >= H {
            self.left -= H;
            let ac = m.accel.limit_length(Some(22.0));
            for (k, n) in NETS.iter().enumerate() {
                let heavy = [1.0f32, 0.8, 1.15, 0.9][k];
                for q in 0..n.nu * n.nv {
                    let id = n.at + q;
                    let row = q / n.nu;
                    if row == 0 { self.old[id] = goal[id]; self.pos[id] = goal[id]; continue; }
                    let p = self.pos[id];
                    let v = (p - self.old[id]) * 0.955;
                    // air: a stream that curls as it runs down the cloth
                    let fl = (m.time * 7.0 + p.y * 5.0 + q as f32 * 0.9).sin() * 0.20 + (m.time * 12.7 + p.x * 9.0).sin() * 0.10;
                    let w = m.wind;
                    let air = w * (0.75 + fl) + Vector3::new(-w.z, w.length() * 0.35, w.x) * fl * 0.55;
                    let mut a = Vector3::new(0.0, -9.8 * heavy, 0.0) + air * 1.55 - ac * 0.55;
                    // body of the fabric: pulled toward its cut, firmly at the top, hardly at the hem
                    let keep = [30.0f32, 14.0, 34.0, 30.0][k] * (1.0 - row as f32 / n.nv as f32).powi(2) + [3.0f32, 1.5, 7.0, 4.0][k];
                    a += (goal[id] - p) * keep;
                    self.old[id] = p;
                    self.pos[id] = p + v + a * H * H;
                }
            }
            for _ in 0..4 {
                for &(i, j, l, k) in &self.links {
                    let (i, j) = (i as usize, j as usize);
                    let d = self.pos[j] - self.pos[i];
                    let len = d.length().max(1e-4);
                    let c = d * ((len - l) / len * 0.5 * k);
                    let pin = |q: usize| NETS.iter().any(|n| q >= n.at && q < n.at + n.nu);
                    match (pin(i), pin(j)) { (true, true) => {} (true, _) => self.pos[j] -= c * 2.0, (_, true) => self.pos[i] += c * 2.0, _ => { self.pos[i] += c; self.pos[j] -= c; } }
                }
                for (k, n) in NETS.iter().enumerate() {
                    let grow = [0.012f32, 0.045, 0.02, 0.03][k];
                    for q in n.nu..n.nu * n.nv {
                        let p = &mut self.pos[n.at + q];
                        for (c, (a, e, r)) in caps.iter().enumerate() {
                            if k > 1 && c > 1 { continue; }
                            let d = *e - *a;
                            let t = ((*p - *a).dot(d) / d.length_squared().max(1e-5)).clamp(0.0, 1.0);
                            let o = *p - (*a + d * t);
                            let l = o.length();
                            if l < r + grow && l > 1e-4 { *p += o * ((r + grow - l) / l); }
                        }
                        p.y = p.y.max(m.floor + 0.03);
                    }
                }
            }
        }
    }
    pub fn rows(&self) -> PackedVector4Array {
        self.bones.iter().flat_map(|b| { let (x, y, z) = (b.basis.rows[0], b.basis.rows[1], b.basis.rows[2]); [Vector4::new(x.x, x.y, x.z, b.origin.x), Vector4::new(y.x, y.y, y.z, b.origin.y), Vector4::new(z.x, z.y, z.z, b.origin.z)] }).collect()
    }
    pub fn points(&self) -> PackedVector4Array { self.pos.iter().map(|p| Vector4::new(p.x, p.y, p.z, 0.0)).collect() }
    pub fn at(&self, joint: usize) -> Vector3 { self.bones[joint] * vg(JOINT[joint]) }
    /// Middle of the head, from the feet.
    pub fn head(&self) -> Vector3 { self.bones[HEAD] * Vector3::new(0.0, 1.72, 0.0) }
    pub fn reset(&mut self) { self.fresh = true; }
}

// ---------------------------------------------------------------- the cat

/// Spirit cat. Bones: 0 body, 1 head, 2..5 legs, 6..9 tail. Forward is -Z.
pub const CAT_JOINT: [V3; 10] = [[0., 0.22, 0.], [0., 0.29, -0.17], [0.05, 0.19, -0.13], [-0.05, 0.19, -0.13], [0.055, 0.20, 0.13], [-0.055, 0.20, 0.13], [0., 0.26, 0.19], [0., 0.32, 0.28], [0., 0.42, 0.33], [0., 0.53, 0.33]];
pub fn cat() -> Mesh {
    let mut m = Mesh::default();
    let c = hex(0xd8f4ff);
    let body = part(|m| m.tube(&[([0., 0.24, -0.235], 0.03), ([0., 0.235, -0.20], 0.062), ([0., 0.225, -0.13], 0.078), ([0., 0.215, -0.02], 0.074), ([0., 0.22, 0.09], 0.080), ([0., 0.225, 0.16], 0.068), ([0., 0.235, 0.205], 0.03)], 14, c, 0.05, 1));
    bind(&mut m, &body, |_| (0, 0, 0.0));
    let head = part(|m| {
        m.tube(&[([0., 0.25, -0.17], 0.052), ([0., 0.31, -0.23], 0.050)], 10, c, 0., 1);
        m.blob([0., 0.345, -0.265], [0.062, 0.055, 0.058], 14, c, 0.03, 2);
        m.blob([0., 0.328, -0.315], [0.030, 0.022, 0.022], 9, c, 0., 1);
        for s in [-1.0f32, 1.0] {
            m.tube(&[([0.036 * s, 0.375, -0.262], 0.026), ([0.046 * s, 0.415, -0.258], 0.015), ([0.050 * s, 0.442, -0.256], 0.001)], 7, c, 0., 1);
            m.blob([0.026 * s, 0.350, -0.318], [0.010, 0.011, 0.006], 8, hex(0xffd070), 0., 1);
        }
    });
    bind(&mut m, &head, |_| (1, 1, 0.0));
    for k in 0..4 {
        let j = CAT_JOINT[2 + k];
        let l = part(|m| { m.tube(&[([j[0], 0.21, j[2]], 0.036), ([j[0], 0.13, j[2] + 0.012], 0.022), ([j[0], 0.03, j[2]], 0.016), ([j[0], 0.015, j[2] - 0.005], 0.019)], 8, c, 0., 1); m.blob([j[0], 0.014, j[2] - 0.018], [0.019, 0.014, 0.028], 8, c, 0., 1); });
        bind(&mut m, &l, |_| (2 + k, 2 + k, 0.0));
    }
    let tl = part(|m| m.tube(&[([0., 0.245, 0.18], 0.026), ([0., 0.28, 0.235], 0.024), ([0., 0.32, 0.28], 0.024), ([0., 0.37, 0.315], 0.024), ([0., 0.42, 0.33], 0.024), ([0., 0.48, 0.335], 0.023), ([0., 0.54, 0.325], 0.021), ([0., 0.60, 0.30], 0.016), ([0., 0.63, 0.28], 0.002)], 9, c, 0., 1));
    bind(&mut m, &tl, |p| if p[1] < 0.32 { (6, 7, (p[1] - 0.27) / 0.05) } else if p[1] < 0.42 { (7, 8, (p[1] - 0.36) / 0.06) } else { (8, 9, (p[1] - 0.47) / 0.07) });
    m
}
/// Bone rows of the cat walking with stride phase `ph`.
pub fn cat_pose(ph: f32, t: f32) -> PackedVector4Array {
    let r = |v: Vector3, a: f32| Basis::from_axis_angle(v, a);
    let mut b = [Transform3D::IDENTITY; BONES];
    let about = |parent: Transform3D, k: usize, bs: Basis| parent * Transform3D::new(bs, vg(CAT_JOINT[k]) - bs * vg(CAT_JOINT[k]));
    b[0] = Transform3D::new(r(Vector3::UP, 0.06 * ph.sin()), Vector3::new(0.0, 0.008 * (ph * 2.0).sin(), 0.0));
    b[1] = about(b[0], 1, r(Vector3::UP, 0.30 * (t * 0.6).sin()) * r(Vector3::RIGHT, 0.10 * (t * 0.9).sin()));
    for (k, o) in [(2usize, 0.0f32), (3, PI), (4, PI * 1.25), (5, PI * 0.25)] { b[k] = about(b[0], k, r(Vector3::RIGHT, 0.48 * (ph + o).sin())); }
    let mut p = b[0];
    for k in 6..10 { let s = (k - 6) as f32; p = about(p, k, r(Vector3::BACK, 0.22 * (t * 1.9 - s * 0.8).sin()) * r(Vector3::RIGHT, 0.10 * (t * 1.3 - s).cos())); b[k] = p; }
    b.iter().flat_map(|b| { let q = b.basis.rows; [Vector4::new(q[0].x, q[0].y, q[0].z, b.origin.x), Vector4::new(q[1].x, q[1].y, q[1].z, b.origin.y), Vector4::new(q[2].x, q[2].y, q[2].z, b.origin.z)] }).collect()
}

/// Turn part of the way from one rotation to another. Pure Rust, so the rig also runs outside the engine.
fn blend(a: Basis, b: Basis, t: f32) -> Basis {
    let (p, q) = (a.get_quaternion(), b.get_quaternion());
    let s = if p.x * q.x + p.y * q.y + p.z * q.z + p.w * q.w < 0.0 { -t } else { t };
    let k = 1.0 - t;
    let r = [p.x * k + q.x * s, p.y * k + q.y * s, p.z * k + q.z * s, p.w * k + q.w * s];
    let l = r.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
    Basis::from_quaternion(Quaternion::new(r[0] / l, r[1] / l, r[2] / l, r[3] / l))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Walk, mount, gallop, brake: cloth must stay finite, attached and unstretched.
    #[test]
    fn cloth_holds_together() {
        let mut r = Rig::new();
        let mut m = Motion { ..Default::default() };
        let mut worst = 0.0f32;
        for k in 0..1800 {
            let t = k as f32 / 120.0;
            m.time = t;
            m.walk = if t < 4.0 { 2.0 } else { 0.0 };
            m.ride = ((t - 4.0) / 0.7).clamp(0.0, 1.0);
            // speed is never a step in the game: full rush takes a third of a second at best
            m.rush = ((t - 6.0) / 0.33).clamp(0.0, 1.0) * ((11.33 - t) / 0.33).clamp(0.0, 1.0);
            m.yaw = t * 0.8;
            m.accel = if t > 5.0 && t < 6.0 { Vector3::new(0.0, 0.0, -60.0) } else { Vector3::ZERO };
            m.wind = Vector3::new(0.0, 0.0, 3.0 + 14.0 * m.rush);
            r.step(&m, 1.0 / 120.0);
            assert!(r.pos.iter().all(|p| p.is_finite()));
            for l in r.links.iter().filter(|l| l.3 == 1.0) { worst = worst.max((r.pos[l.0 as usize] - r.pos[l.1 as usize]).length() / l.2); }
        }
        println!("longest link {worst:.2} of rest");
        assert!(worst < 1.8, "stretched {worst}");
    }
}
