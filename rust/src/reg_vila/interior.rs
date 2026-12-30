//! Rooms of the village houses: one fire, worn wood, things in use. Everything is placed for a person 1.75 m tall.
use super::*;
use crate::kit::plaster;
use crate::town::{self, candle, glow, mug, plate, FLOOR, WALL};

fn old() -> C3 { mul(wood(), 1.12) }
fn span(c: V3, s: V3) -> Bx { Bx::span([c[0] - s[0] * 0.5, c[1], c[2] - s[2] * 0.5], [c[0] + s[0] * 0.5, c[1] + s[1], c[2] + s[2] * 0.5]) }
/// Places a piece built around the origin, turned by quarter turns so that its box stays square to the walls.
fn set(m: &mut Mesh, b: &mut Vec<Bx>, q: &Mesh, c: V3, turn: i32, size: V3) {
    m.add(q, frame(c, turn as f32 * PI * 0.5));
    let s = if turn % 2 == 0 { size } else { [size[2], size[1], size[0]] };
    if s[1] > 0.0 { b.push(span(c, s)); }
}
/// Boards side by side along X, each a little different.
fn boards(q: &mut Mesh, y: f32, w: f32, d: f32, t: f32, n: usize, col: C3, seed: u32) {
    q.mat = BEAM;
    for k in 0..n { let j = hashf(k as i32, seed as i32, 530); kit::block(q, Xf::at([0.02 * (j - 0.5), y - t, d * ((k as f32 + 0.5) / n as f32 - 0.5)]), [w * (0.985 + 0.03 * j), t, d / n as f32 - 0.006], 0.012, 0.004, mul(col, 0.84 + 0.30 * j), 1, seed + k as u32); }
}
/// Trestle table, top rubbed pale by use.
fn trestle(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, turn: i32, w: f32, d: f32, seed: u32) {
    let mut q = Mesh::default();
    boards(&mut q, 0.76, w, d, 0.055, 3, mul(old(), 1.15), seed);
    for x in [-w * 0.5 + 0.28, w * 0.5 - 0.28] {
        for z in [-1.0f32, 1.0] { kit::post(&mut q, [x, 0.0, z * d * 0.42], [x, 0.70, z * d * 0.16], 0.075, 0.075, mul(old(), 0.85), 1, seed + 4); }
        kit::post(&mut q, [x, 0.67, -d * 0.40], [x, 0.67, d * 0.40], 0.09, 0.07, mul(old(), 0.8), 1, seed + 5);
    }
    kit::post(&mut q, [-w * 0.5 + 0.2, 0.26, 0.], [w * 0.5 - 0.2, 0.26, 0.], 0.06, 0.09, mul(old(), 0.85), 1, seed + 6);
    set(m, b, &q, c, turn, [w, 0.76, d]);
}
fn form(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, turn: i32, w: f32, seed: u32) {
    let mut q = Mesh::default();
    boards(&mut q, 0.45, w, 0.30, 0.05, 1, old(), seed);
    for x in [-w * 0.5 + 0.18, w * 0.5 - 0.18] { for z in [-1.0f32, 1.0] { kit::post(&mut q, [x * 1.04, 0., z * 0.13], [x, 0.41, z * 0.07], 0.05, 0.05, mul(old(), 0.85), 1, seed + 2); } }
    set(m, b, &q, c, turn, [w, 0.45, 0.30]);
}
fn stool(m: &mut Mesh, c: V3, seed: u32) {
    let mut q = Mesh::default();
    kit::round(&mut q, &[(0.02, 0.40, mul(old(), 0.6)), (0.17, 0.40, mul(old(), 0.7)), (0.18, 0.44, old()), (0.16, 0.46, mul(old(), 1.2)), (0.0, 0.445, mul(old(), 1.25))], 10, BEAM, 0.8, seed);
    for k in 0..3 { let a = k as f32 * 2.1 + seed as f32; kit::limb(&mut q, &[([a.cos() * 0.20, 0., a.sin() * 0.20], 0.022), ([a.cos() * 0.10, 0.41, a.sin() * 0.10], 0.026)], 5, mul(old(), 0.85), 0., BEAM, 0.8, seed); }
    m.add(&q, Xf::at(c));
}
/// Hearth against a wall, opening towards +Z before it is turned: stone jambs, oak lintel, plastered hood that narrows to the ceiling.
fn hearth(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, turn: i32, top: f32, pot: bool, seed: u32) {
    let mut q = Mesh::default();
    let s = stone();
    let (hw, deep) = (0.98f32, 0.78f32);
    q.mat = ROCK;
    for e in [-1.0f32, 1.0] { let mut y = 0.0; for k in 0..4 { let j = hashf(k, seed as i32 + e as i32, 531); let h = 0.29 + 0.05 * j; kit::block(&mut q, Xf::at([e * (hw - 0.16), y, deep * 0.5 - 0.03 * j]), [0.36 - 0.05 * j, h, deep], 0.04, 0.012, mul(s, 0.72 + 0.25 * j), 0, seed + k as u32); y += h; } }
    // hearthstone, back blackened by smoke
    kit::block(&mut q, Xf::at([0., 0., 0.62]), [2.0, 0.07, 1.25], 0.03, 0.01, mul(s, 0.72), 0, seed + 9);
    for k in 0..8 { let (i, j) = (k % 4, k / 4); let h = hashf(k, 5, 531); kit::block(&mut q, Xf::at([-0.55 + 0.37 * i as f32, 0.06 + 0.62 * j as f32, 0.05]), [0.37, 0.62, 0.12], 0.03, 0.01, mul(hex(0x2c2624), 0.7 + 0.6 * h), 1, seed + 20 + k as u32); }
    q.mat = BEAM;
    kit::block(&mut q, Xf::at([0., 1.30, deep * 0.5 + 0.02]), [2.16, 0.22, deep + 0.10], 0.03, 0.012, mul(timber(), 0.9), 0, seed + 30);
    kit::block(&mut q, Xf::at([0., 1.52, deep * 0.5 + 0.05]), [2.26, 0.06, deep + 0.20], 0.015, 0.006, old(), 0, seed + 31);
    q.mat = PLASTER;
    let hood = |t: f32| (mix(1.0, 0.52, smooth(0.0, 0.85, t)), mix(deep, 0.45, smooth(0.0, 0.85, t)), mix(1.58, top, t));
    for (a, bb, n) in [([-1.0f32, 1.0f32], [1.0f32, 1.0f32], [0.0f32, 0.0, 1.0f32]), ([1.0, 1.0], [1.0, 0.0], [1., 0., 0.]), ([-1.0, 0.0], [-1.0, 1.0], [-1., 0., 0.])] {
        kit::skin(&mut q, 3, 5, |u, v| [u, v], add(n, [0., 0.25, 0.]), |_, v| lerp(mul(plaster(), 0.95), hex(0x6a5a4c), 0.65 * (1.0 - smooth(0.0, 0.5, v)) + 0.15), |u, v| { let (w, d, y) = hood(v); [mix(a[0], bb[0], u) * w, y, mix(a[1], bb[1], u) * d] });
    }
    // logs on iron dogs, ash, flames
    for e in [-0.34f32, 0.34] { q.with(PLAIN).tube(&[([e, 0.07, 0.62], 0.018), ([e, 0.34, 0.60], 0.018), ([e, 0.37, 0.60], 0.032), ([e, 0.40, 0.60], 0.004)], 5, iron(), 0., 1); q.tube(&[([e, 0.17, 0.60], 0.014), ([e, 0.17, 0.18], 0.014)], 4, iron(), 0., 1); }
    q.blob([0., 0.07, 0.38], [0.46, 0.05, 0.24], 9, hex(0x6e6660), 0.25, seed);
    for (k, (y, z, a)) in [(0.23f32, 0.46f32, 0.05f32), (0.22, 0.28, -0.06), (0.35, 0.37, 0.16)].into_iter().enumerate() { kit::limb(&mut q, &[([-0.46, y - a * 0.4, z], 0.065), ([0.0, y, z + 0.02], 0.07), ([0.46, y + a * 0.4, z - 0.02], 0.06)], 7, hex(0x3f2d22), 0.18, BARK, 0.5, seed + k as u32); }
    glow(&mut q, 2.0, |q| { q.mat = PLAIN; for k in 0..9 { let j = |a| hashf(k, a, 532); let (x, z) = (-0.32 + 0.64 * k as f32 / 8.0, 0.36 + 0.10 * (j(1) - 0.5)); let h = 0.18 + 0.26 * (1.0 - (x / 0.36).powi(2)) * (0.6 + 0.6 * j(2)); q.tube(&[([x, 0.22, z], 0.050), ([x + 0.03 * (j(3) - 0.5), 0.26 + h * 0.4, z + 0.02], 0.052), ([x + 0.08 * (j(4) - 0.5), 0.28 + h * 0.8, z], 0.026), ([x + 0.10 * (j(5) - 0.5), 0.30 + h, z], 0.002)], 6, if k % 3 == 1 { hex(0xffd070) } else { hex(0xf08a30) }, 0.15, k as u32); } });
    if pot {
        let i = mul(iron(), 0.9);
        q.with(PLAIN).tube(&[([0.72, 1.16, 0.42], 0.018), ([0.05, 1.16, 0.42], 0.016), ([0.05, 1.10, 0.42], 0.012)], 5, i, 0., 1);
        let p: Vec<(V3, f32)> = (0..=8).map(|k| { let a = k as f32 / 8.0 * PI; ([0.05 + a.cos() * 0.19, 0.86 + a.sin() * 0.22, 0.42], 0.010) }).collect();
        q.tube(&p, 4, i, 0., 1);
        let mut k = Mesh::default();
        k.lathe(&[(0.04, 0., i, 0.), (0.17, 0.05, i, 0.), (0.23, 0.17, mul(i, 1.2), 0.), (0.18, 0.28, i, 0.), (0.21, 0.31, mul(i, 1.4), 0.), (0.17, 0.28, i, 0.), (0., 0.27, hex(0x7a5a34), 0.)], 14, 0., 1);
        q.add(&k, Xf::at([0.05, 0.57, 0.42]));
    }
    // on the shelf over the fire
    for (k, x) in [-0.92f32, -0.70, 0.88].into_iter().enumerate() { jar(&mut q, [x, 1.58, 0.72], 0.62 + 0.1 * k as f32, [hex(0x8a4f36), hex(0x4e6670), hex(0x9a8258)][k], 0, seed + k as u32); }
    candle(&mut q, [0.62, 1.58, 0.76]);
    set(m, b, &q, c, turn, [0.; 3]);
    let f = frame([0.; 3], turn as f32 * PI * 0.5);
    let o = add(c, f.p([0., 0., deep * 0.5]));
    b.push(span(o, if turn % 2 == 0 { [2.0, top - c[1], deep] } else { [deep, top - c[1], 2.0] }));
}
/// Box bed: board ends, straw sack, linen sheet turned over a wool blanket that hangs on one side. Head at -Z.
fn bed(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, turn: i32, col: C3, seed: u32) {
    let mut q = Mesh::default();
    let t = mul(old(), 0.92);
    for (z, h) in [(-1.0f32, 1.02f32), (1.0, 0.66)] { for x in [-0.54f32, 0.54] { kit::post(&mut q, [x, 0., z], [x, h + 0.08, z], 0.09, 0.09, mul(t, 0.9), 1, seed); } q.mat = BEAM; for k in 0..2 { kit::block(&mut q, Xf::at([0., h * (0.40 + 0.29 * k as f32), z]), [1.02, h * 0.28, 0.05], 0.012, 0.004, mul(t, 1.0 + 0.15 * k as f32), 1, seed + 2 + k as u32); } }
    for x in [-0.53f32, 0.53] { q.mat = BEAM; kit::block(&mut q, Xf::at([x, 0.22, 0.]), [0.05, 0.18, 1.95], 0.012, 0.004, t, 1, seed + 5); }
    // mattress, sagging in the middle
    let top = |x: f32, z: f32| 0.50 + 0.05 * (1.0 - (x / 0.5).powi(4)).max(0.0) - 0.035 * (1.0 - (z * z)).max(0.0) + 0.012 * (x * 13.0 + z * 6.0).sin() * (z * 9.0).cos();
    let linen = hex(0xcdbf9f);
    q.mat = CLOTH;
    let lay = |q: &mut Mesh, z0: f32, z1: f32, lift: f32, hang: f32, cc: C3, n: usize| {
        kit::skin(q, 12, n, |u, v| [u * 1.6, v * (z1 - z0) * 1.2], UP, |u, v| mul(cc, 0.84 + 0.10 * (u * 9.0 + v * 4.0).sin() + 0.12 * (v * 7.0).cos()), |u, v| { let z = mix(z0, z1, v); let s = (u - 0.5) * 2.0; let x = (s * 1.3).clamp(-1.0, 1.0) * 0.56; let over = ((s.abs() - 0.77) / 0.23).max(0.0); let fold = 0.018 * (z * 21.0 + s).sin() * over; [x + s.signum() * (over * 0.02 + fold), top(x.clamp(-0.5, 0.5), z) + lift - over * if s > 0.0 { hang } else { hang * 0.75 } * (0.92 + 0.08 * (z * 5.0).sin()), z] });
    };
    lay(&mut q, -0.95, 0.95, 0.0, 0.16, linen, 10);
    q.mat = WEAVE;
    lay(&mut q, -0.30, 0.97, 0.035, 0.30, col, 9);
    q.mat = CLOTH;
    lay(&mut q, -0.48, -0.26, 0.055, 0.31, mul(linen, 1.1), 2);
    shell(&mut q, 12, 8, |u, v| mul(mul(linen, 1.12), 0.85 + 0.15 * (u * TAU).sin() + 0.05 * (v * 20.0).cos()), |u, v| { let a = u * TAU; let r = (v * PI).sin().max(0.0).powf(0.45); let x = 0.38 * (1.0 - 2.0 * v); [x, 0.60 + a.sin() * 0.095 * r, -0.72 + a.cos() * 0.18 * r] }, [0., 0.60, -0.72]);
    set(m, b, &q, c, turn, [1.16, 0.62, 2.06]);
}
/// Dresser: cupboard below, open shelves with crockery above. Back at -Z.
fn dresser(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, turn: i32, w: f32, load: u32, seed: u32) {
    let mut q = Mesh::default();
    let t = mul(old(), 0.95);
    q.with(PLANKS).cube([0., 0.08, 0.23], [w - 0.06, 0.74, 0.40], mul(t, 0.85));
    for k in 0..2 { let x = (k as f32 - 0.5) * w * 0.48; q.mat = BEAM; kit::block(&mut q, Xf::at([x, 0.13, 0.44]), [w * 0.44, 0.62, 0.035], 0.02, 0.004, mul(t, 1.02 + 0.10 * k as f32), 0, seed + k); q.with(PLAIN).blob([x - (k as f32 - 0.5) * w * 0.36, 0.46, 0.475], [0.022; 3], 6, iron(), 0., 1); for y in [0.22f32, 0.62] { q.cube([x + (k as f32 - 0.5) * w * 0.34, y, 0.462], [w * 0.13, 0.03, 0.012], iron()); } }
    let mut top = Mesh::default();
    boards(&mut top, 0.87, w, 0.50, 0.045, 1, mul(t, 1.15), seed + 3);
    q.add(&top, Xf::at([0., 0., 0.25]));
    for x in [-w * 0.5 + 0.04, w * 0.5 - 0.04] { q.mat = BEAM; kit::block(&mut q, Xf::at([x, 0.86, 0.14]), [0.05, 1.12, 0.27], 0.01, 0.004, t, 1, seed + 6); }
    q.with(PLANKS).cube([0., 0.86, 0.015], [w - 0.04, 1.10, 0.02], mul(t, 0.55));
    for y in [1.24f32, 1.60, 1.96] { q.mat = BEAM; kit::block(&mut q, Xf::at([0., y, 0.15]), [w - 0.04, 0.035, 0.27], 0.008, 0.003, mul(t, 1.05), 1, seed + 7); }
    for (r, y) in [0.875f32, 1.275, 1.635].into_iter().enumerate() {
        let n = (w / 0.24) as usize;
        for k in 0..n {
            let j = hashf(k as i32, (seed + r as u32) as i32, 533);
            let p = [w * ((k as f32 + 0.5) / n as f32 - 0.5) * 0.88, y, 0.17];
            if j < 0.12 { continue; }
            match (load + r as u32 + (j * 9.0) as u32) % 4 {
                0 => jar(&mut q, p, 0.7 + 0.3 * j, [hex(0x8a4f36), hex(0x4e6670), hex(0x9a8258), hex(0x5f4a3c)][k % 4], 0, seed + k as u32),
                1 => { // plates leaning on the back
                    let cc = [hex(0xb8a582), hex(0x7d8a86)][k % 2];
                    let mut d = Mesh::default();
                    d.with(PLAIN).lathe(&[(0.05, 0., cc, 0.), (0.12, 0.018, cc, 0.), (0.125, 0.026, mul(cc, 1.1), 0.), (0.08, 0.014, mul(cc, 0.9), 0.), (0., 0.010, cc, 0.)], 12, 0., 1);
                    q.add(&d, Xf { x: [1., 0., 0.], y: [0., 0.24, 0.97], z: [0., -0.97, 0.24], o: add(p, [0., 0.125, -0.09]) });
                }
                2 => { let cc = hex(0x9a7a50); q.with(PLAIN); let mut d = Mesh::default(); d.lathe(&[(0.05, 0., mul(cc, 0.7), 0.), (0.10, 0.05, cc, 0.), (0.105, 0.075, mul(cc, 1.1), 0.), (0.09, 0.06, mul(cc, 0.7), 0.), (0., 0.03, mul(cc, 0.6), 0.)], 10, 0., 1); q.add(&d, Xf::at(p)); }
                _ => basket(&mut q, Xf::at(p), 0.105, 0.11, 0, hex(0x8a6a40)),
            }
        }
    }
    set(m, b, &q, c, turn, [0.; 3]);
    let o = add(c, frame([0.; 3], turn as f32 * PI * 0.5).p([0., 0., 0.25]));
    b.push(span(o, if turn % 2 == 0 { [w, 2.0, 0.5] } else { [0.5, 2.0, w] }));
}
/// Upright loom with a strip of cloth half woven.
fn loom(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, turn: i32, seed: u32) {
    let mut q = Mesh::default();
    let t = old();
    for x in [-0.80f32, 0.80] { kit::post(&mut q, [x, 0., 0.28], [x, 1.95, -0.10], 0.11, 0.09, t, 1, seed); kit::post(&mut q, [x, 0., -0.38], [x, 1.70, -0.06], 0.09, 0.08, mul(t, 0.9), 1, seed + 1); }
    for (y, z, r) in [(1.84f32, -0.04f32, 0.062f32), (0.62, 0.26, 0.07)] { kit::limb(&mut q, &[([-0.95, y, z], r), ([0.95, y, z], r)], 9, mul(t, 1.1), 0., BEAM, 0.8, seed + 2); }
    kit::post(&mut q, [-0.8, 0.22, 0.24], [0.8, 0.22, 0.24], 0.08, 0.06, mul(t, 0.9), 1, seed + 3);
    let at = |x: f32, t: f32| [x, mix(0.64, 1.86, t), mix(0.335, 0.03, t)];
    let n = norm([0., 0.25, 1.0]);
    let cc = [hex(0x6e3a34), hex(0xb39a68), hex(0x3f5a62)];
    for o in [1.0f32, -1.0] { q.mat = WEAVE; kit::skin(&mut q, 1, 9, |u, v| [u * 1.3, v * 0.9], mul(n, o), |_, v| mul(cc[[0usize, 0, 1, 2, 1, 0, 0, 1, 2, 2][(v * 9.0) as usize % 10]], 0.95), |u, v| at(mix(-0.62, 0.62, u), v * 0.45)); }
    q.mat = PLAIN;
    for k in 0..26 { let x = mix(-0.61, 0.61, k as f32 / 25.0); q.tube(&[(at(x, 0.45), 0.0035), (at(x, 1.0), 0.0035)], 3, hex(0xc4b490), 0., 1); }
    let (a, bb) = (at(-0.70, 0.56), at(0.70, 0.56));
    kit::post(&mut q, a, bb, 0.05, 0.07, mul(t, 1.1), 1, seed + 4);
    set(m, b, &q, c, turn, [1.9, 1.9, 0.8]);
}
/// Spinning wheel with a distaff of wool.
fn spinner(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, turn: i32, seed: u32) {
    let mut q = Mesh::default();
    let t = mul(old(), 0.95);
    q.mat = BEAM;
    kit::block(&mut q, Xf { x: [1., 0., 0.], y: norm([0., 1., 0.18]), z: norm([0., -0.18, 1.]), o: [0., 0.40, 0.] }, [0.17, 0.055, 0.95], 0.012, 0.004, t, 1, seed);
    for (x, z) in [(-0.16f32, -0.42f32), (0.16, -0.42), (0.0, 0.42)] { kit::limb(&mut q, &[([x, 0., z], 0.018), ([x * 0.4, 0.42 - z * 0.18, z * 0.8], 0.022)], 5, t, 0., BEAM, 0.8, seed); }
    for x in [-0.09f32, 0.09] { kit::post(&mut q, [x, 0.42, 0.18], [x, 0.78, 0.18], 0.035, 0.035, t, 1, seed + 1); }
    let ring: Vec<(V3, f32)> = (0..=22).map(|k| { let a = k as f32 / 22.0 * TAU; ([0., 0.80 + a.sin() * 0.36, 0.18 + a.cos() * 0.36], 0.020) }).collect();
    kit::limb(&mut q, &ring, 5, mul(t, 1.1), 0., BEAM, 0.8, seed);
    for k in 0..10 { let a = k as f32 / 10.0 * TAU; q.with(PLAIN).tube(&[([0., 0.80, 0.18], 0.012), ([0., 0.80 + a.sin() * 0.35, 0.18 + a.cos() * 0.35], 0.009)], 4, t, 0., 1); }
    kit::limb(&mut q, &[([0., 0.45, -0.34], 0.014), ([0.02, 1.10, -0.40], 0.012)], 5, t, 0., BEAM, 0.8, seed);
    shell(&mut q, 9, 7, |u, v| mul(hex(0xcfc3a8), 0.8 + 0.2 * (u * 31.0 + v * 11.0).sin()), |u, v| { let a = u * TAU; let r = (v * PI).sin() * 0.085 * (1.0 + 0.12 * (a * 3.0 + v * 7.0).sin()); [0.02 + a.cos() * r, 0.88 + 0.30 * v, -0.40 + a.sin() * r] }, [0.02, 1.03, -0.40]);
    set(m, b, &q, c, turn, [0.5, 0.9, 1.0]);
}
fn churn(m: &mut Mesh, b: &mut Vec<Bx>, c: V3) {
    let w = mul(old(), 1.1);
    let mut q = Mesh::default();
    kit::round(&mut q, &[(0.20, 0., mul(w, 0.7)), (0.15, 0.62, w), (0.165, 0.63, mul(w, 1.1)), (0.165, 0.66, w), (0.03, 0.67, mul(w, 0.8))], 12, BEAM, 1.0, 1);
    for (y, r) in [(0.10f32, 0.195f32), (0.48, 0.165)] { q.with(PLAIN).lathe(&[(r, y - 0.02, iron(), 0.), (r + 0.008, y, mul(iron(), 1.2), 0.), (r, y + 0.02, iron(), 0.)], 12, 0., 1); }
    q.tube(&[([0., 0.6, 0.], 0.014), ([0.01, 1.12, 0.], 0.016)], 5, w, 0., 1);
    set(m, b, &q, c, 0, [0.4, 0.7, 0.4]);
}
/// Meal in progress.
fn supper(m: &mut Mesh, c: V3, seed: u32) {
    plate(m, add(c, [-0.42, 0., 0.16]), 3 + seed); mug(m, add(c, [-0.18, 0., 0.22])); mug(m, add(c, [0.52, 0., -0.18]));
    loaf(m, Xf::yaw(add(c, [0.12, 0.005, 0.12]), 1.2, [0.62; 3]), 0);
    cheese(m, add(c, [0.40, 0., 0.16]), 0.10, 0.07, hex(0xb8954a), 0);
    jar(m, add(c, [-0.05, 0., -0.20]), 0.85, hex(0x4e6670), 0, 2 + seed * 2);
    candle(m, add(c, [0.22, 0., -0.12]));
}
/// Floor, loft and furniture of open house `i`. Returns the two lamps.
pub fn fit(i: usize, m: &mut Mesh, b: &mut Vec<Bx>, across: bool) -> [[f32; 4]; 2] {
    let (w, d, h, rh) = casas::DIM[i];
    let (x, z) = (w * 0.5, d * 0.5);
    let (ix, iz) = (x - WALL, z - WALL);
    let dx = casas::DOOR[i];
    let f = FLOOR;
    m.with(PLANKS).cube([0., f - 0.14, 0.], [ix * 2.0 + 0.1, 0.14, iz * 2.0 + 0.1], hex(0x8a6a4a));
    m.cube([dx, f - 0.14, z - WALL * 0.5], [town::DW, 0.14, WALL + 0.1], hex(0x77583e));
    b.push(Bx::span([-x, -3.0, -z], [x, f, z]));
    let tall = h > 4.0;
    let top = if tall { 2.95 } else { h };
    if tall {
        m.quad([-ix, 2.95, iz], [-ix, 2.95, -iz], [ix, 2.95, -iz], [ix, 2.95, iz], hex(0x7a5c42), G0);
        let mut q = -iz + 0.6;
        let mut k = 0;
        while q < iz { kit::post(m, [-ix, 2.82, q], [ix, 2.82, q], 0.20, 0.24, timber(), 1, k); q += 1.15; k += 1; }
        b.push(Bx::span([-x, 2.72, -z], [x, h, z]));
    } else {
        // open to the roof: tie beams, rafters, whitened gables; built along Z, turned when the ridge runs along X
        let (a, l) = if across { (iz, ix) } else { (ix, iz) };
        let mut q = Mesh::default();
        let n = ((2.0 * l) / 1.75).round() as usize;
        for k in 0..n {
            let s = -l + 2.0 * l * (k as f32 + 0.5) / n as f32;
            kit::post(&mut q, [-a, h - 0.02, s], [a, h - 0.02, s], 0.20, 0.22, timber(), 1, k as u32);
            for e in [-1.0f32, 1.0] { kit::post(&mut q, [e * a, h + 0.05, s], [0., h + rh - 0.42, s], 0.13, 0.13, mul(timber(), 0.9), 1, 9 + k as u32); }
            kit::post(&mut q, [-a * 0.48, h + rh * 0.50, s], [a * 0.48, h + rh * 0.50, s], 0.12, 0.12, mul(timber(), 0.9), 1, 20 + k as u32);
        }
        // whitened gables, cut to the curve of the roof
        let mut r = kit::Roof::new(if across { z } else { x }, if across { x } else { z }, h, rh, PLAIN, [1.; 3]);
        (r.sag, r.kick) = (0.18, 0.42);
        for e in [-1.0f32, 1.0] { q.mat = PLASTER; let i = q.pos.len() as u32; for k in 0..=8 { let y = mix(h - 0.06, h + rh + 0.02, k as f32 / 8.0); let w = r.half(y, l * e) + 0.03; for s in [-1.0f32, 1.0] { q.v([s * w, y, l * e], [0., 0., -e], [0.; 2], G0, mul(plaster(), 0.82)); } } for k in 0..8 { let j = i + k * 2; face(&mut q, j, j + 1, j + 2); face(&mut q, j + 1, j + 3, j + 2); } }
        m.add(&q, frame([0.; 3], if across { PI * 0.5 } else { 0.0 }));
        for k in 0..6 { let s = -l + 2.0 * l * ((k / 2) as f32 + 0.5) / n as f32; let u = -a * 0.45 + a * 0.55 * (k % 2) as f32; let p = if across { [s, h - 0.14, u - 0.8] } else { [u, h - 0.14, s] }; town::bunch(m, p, k as u32); }
    }
    for ex in [-1.0f32, 1.0] { for ez in [-1.0f32, 1.0] { kit::post(m, [ex * (ix - 0.05), f, ez * (iz - 0.05)], [ex * (ix - 0.05), top, ez * (iz - 0.05)], 0.46, 0.46, mul(plaster(), 0.8), 1, 77); } }
    let y = f + 0.76;
    match i {
        0 => {
            hearth(m, b, [ix, f, -0.3], 3, top, true, 900);
            trestle(m, b, [1.95, f, 1.35], 0, 1.7, 0.80, 910);
            form(m, b, [1.95, f, 2.05], 0, 1.5, 915); stool(m, [1.5, f, 0.62], 1); stool(m, [2.3, f, 0.58], 2);
            supper(m, [1.95, y, 1.35], 0);
            bed(m, b, [-ix + 0.72, f, -iz + 1.12], 0, hex(0x6a4038), 920);
            dresser(m, b, [0.7, f, -iz], 0, 1.7, 0, 930);
            spinner(m, b, [-3.0, f, 1.35], 1, 940); stool(m, [-2.4, f, 1.9], 3);
            town::chest(m, b, [-2.2, f, -iz + 0.35]);
            town::firewood(m, b, [ix - 0.45, f, -2.35]);
            sack(m, frame([ix - 0.4, f, iz - 0.4], 0.5), 0.9, 0, 0); basket(m, Xf::at([-ix + 0.4, f, 2.6]), 0.26, 0.28, 6, hex(0x8a6a3e)); heap(m, [-ix + 0.4, f + 0.20, 2.6], [0.24, 0.24], [0.07, 0.06, 0.07], 11, hex(0xc9bda2), 3);
            [[ix - 0.75, 0.85, -0.3, 6.0], [1.95, 1.35, 1.25, 3.4]]
        }
        2 => {
            hearth(m, b, [-1.4, f, -iz], 0, top, true, 900);
            loom(m, b, [2.35, f, 0.9], 3, 910); stool(m, [1.55, f, 0.95], 1);
            trestle(m, b, [1.7, f, -iz + 0.55], 0, 2.2, 0.78, 920);
            for (k, c) in [hex(0x6e3a34), hex(0x3f5a62), hex(0x8a7440), hex(0x55603c)].into_iter().enumerate() { let o = [0.95 + 0.32 * (k % 3) as f32, y + 0.08 + 0.14 * (k / 3) as f32, -iz + 0.5]; kit::limb(m, &[(add(o, [0., 0., -0.27]), 0.02), (add(o, [0., 0., -0.265]), 0.075), (add(o, [0., 0., 0.265]), 0.075), (add(o, [0., 0., 0.27]), 0.02)], 9, c, 0.04, WEAVE, 0.6, k as u32); }
            candle(m, [2.2, y, -iz + 0.5]); mug(m, [2.5, y, -iz + 0.7]);
            dresser(m, b, [-ix, f, 0.2], 1, 1.1, 2, 930);
            for (k, z0) in [2.6f32, 2.15].into_iter().enumerate() { basket(m, Xf::at([ix - 0.4, f, z0 + 0.25]), 0.22, 0.30, 5, hex(0x8a6a3e)); heap(m, [ix - 0.4, f + 0.24, z0 + 0.25], [0.2, 0.2], [0.075; 3], 9, [hex(0xc4b79c), hex(0x7a4238)][k], 5 + k as u32); }
            town::barrel(m, b, [-ix + 0.45, f, iz - 0.5], 0.85);
            town::firewood(m, b, [-3.0, f, -iz + 0.5]);
            [[-1.4, 0.85, -iz + 0.8, 6.0], [2.2, 1.3, -iz + 0.6, 3.6]]
        }
        _ => {
            hearth(m, b, [1.3, f, -iz], 0, top, true, 900);
            trestle(m, b, [-1.65, f, 0.9], 1, 1.7, 0.80, 910);
            form(m, b, [-2.35, f, 0.9], 1, 1.5, 915); stool(m, [-0.95, f, 1.4], 1); stool(m, [-0.92, f, 0.5], 2);
            supper(m, [-1.65, y, 0.9], 1);
            bed(m, b, [-ix + 0.70, f, -iz + 1.12], 0, hex(0x44584c), 920);
            dresser(m, b, [ix, f, 0.15], 3, 1.2, 1, 930);
            churn(m, b, [ix - 0.4, f, 2.6]);
            town::chest(m, b, [-1.1, f, -iz + 0.35]);
            sack(m, frame([-ix + 0.4, f, iz - 0.4], 0.4), 0.95, 0, 0); sack(m, frame([-ix + 0.95, f, iz - 0.36], 1.4), 0.85, 0, 1);
            town::firewood(m, b, [ix - 0.45, f, -iz + 0.5]);
            [[1.3, 0.85, -iz + 0.8, 6.0], [-1.65, 1.35, 0.9, 3.4]]
        }
    }
}
