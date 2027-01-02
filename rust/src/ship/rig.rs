//! Sails and spars that move, flags, and the foam the hull leaves behind.
//! Cloth is posed by sail.gdshader: UV2 = place on the sail, normal = way it fills, CUSTOM0 = way back to its yard.
use super::hull::{half, skin_at, strand, MASTS};
use crate::kit::limb;
use crate::mesh::*;
use crate::noise::*;

fn canvas() -> C3 { hex(0xe8dcc2) }
fn spar() -> C3 { hex(0x8a6546) }
fn hemp() -> C3 { hex(0xa98c62) }

/// Four corners: head from a to b, foot from d to c. A triangle has a = b. `home` = where a spot goes when the sail is taken in.
fn cloth(m: &mut Mesh, (nu, nv): (u32, u32), a: V3, b: V3, c: V3, d: V3, fill: V3, hollow: f32, home: impl Fn(f32, V3) -> V3) {
    let (nu, nv) = if crate::engine::PHONE { (nu / 2, nv / 2) } else { (nu, nv) };
    let base = m.pos.len() as u32;
    m.mat = CLOTH;
    for j in 0..=nv { for i in 0..=nu {
        let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
        let head = lerp(a, b, u);
        let mut foot = lerp(d, c, u);
        foot[1] += hollow * (1.0 - (2.0 * u - 1.0).abs().powf(2.4));
        let p = lerp(head, foot, v);
        let w = { let q = sub(lerp(b, c, v), lerp(a, d, v)); dot(q, q).sqrt() };
        let h = { let q = sub(foot, head); dot(q, q).sqrt() };
        m.v(p, fill, [(u - 0.5) * w / 2.0, v * h / 2.0], [u, v], canvas());
        m.ctr.push(sub(home(u, head), p));
    } }
    for j in 0..nv { for i in 0..nu { let q = base + j * (nu + 1) + i; m.idx.extend([q, q + 1, q + nu + 1, q + 1, q + nu + 2, q + nu + 1]); } }
}
/// Running rope from `a` on the moving spar or cloth to `b`, a spot of the ship that stays put (both seen from the mast, yard square).
/// sail.gdshader poses it: UV2 = (2, share fixed to the ship), CUSTOM0 = b, UV = way `a` moves when the sail is taken in.
fn sheet(m: &mut Mesh, a: V3, b: V3, sag: f32, up: [f32; 2]) {
    let base = m.pos.len();
    let n = 10;
    let p: Vec<(V3, f32)> = (0..=n).map(|k| { let t = k as f32 / n as f32; let mut q = lerp(a, b, t); q[1] -= sag * 4.0 * t * (1.0 - t); (q, 0.017) }).collect();
    m.with(PLAIN).tube(&p, 4, hemp(), 0.0, 1);
    for k in base..m.pos.len() { let t = ((k - base) / 5) as f32 / n as f32; m.uv[k] = up; m.uv2[k] = [2.0, t]; m.ctr.push(b); }
}
/// yard height, half width at the head, half width at the foot, height of the corners, rise of the foot's middle
const SQUARE: [[(f32, f32, f32, f32, f32); 2]; 2] = [[(11.4, 5.9, 6.2, 6.6, 0.8), (18.6, 4.1, 5.6, 12.7, 0.8)], [(13.6, 7.1, 7.5, 7.2, 1.2), (22.6, 4.9, 6.6, 15.0, 1.0)]];
/// Width, height and belly of the square sails [fore, main][lower, upper], of the lateen and of the jibs.
pub const SPAN: [[(f32, f32, f32); 2]; 2] = [[(12.1, 4.8, 1.7), (9.7, 5.9, 1.9)], [(14.6, 6.4, 2.2), (11.5, 7.6, 2.4)]];
pub const LATEEN: (f32, f32, f32) = (11.2, 4.9, 1.0);
pub const JIB: [(f32, f32, f32); 2] = [(15.0, 6.5, 1.3), (10.0, 4.6, 0.9)];
/// Length, height and hoist of the pennants, one per mast.
pub const PENNANT: [(f32, f32, f32); 3] = [(4.5, 1.0, 21.8), (7.0, 1.35, 26.8), (3.0, 0.75, 17.3)];
/// Yards of a mast around its own axis, and the sail that hangs under each.
pub fn yards(k: usize) -> Mesh {
    let mut m = Mesh::default();
    let mast = [0.30f32, 0.34][k];
    for (q, (y, w, ..)) in SQUARE[k].into_iter().enumerate() {
        let z = -0.62;
        let l = w + 0.65;
        let r = [0.19f32, 0.15][q];
        limb(&mut m, &(0..=12).map(|i| { let t = i as f32 / 6.0 - 1.0; ([t * l, y, z], r * (1.0 - 0.58 * t.abs().powf(1.7))) }).collect::<Vec<_>>(), 10, spar(), 0.0, BEAM, 1.0, 2);
        for s in [-1.0f32, 1.0] {
            m.with(PLAIN).blob([s * l, y, z], [0.10, r * 0.55, r * 0.55], 8, hex(0x4a5258), 0.0, 1);
            // lifts hold the yard level, the footrope hangs below it
            { let b = m.pos.len(); m.with(PLAIN).tube(&[([s * l * 0.95, y + 0.05, z], 0.015), ([s * 0.12, y + w * 0.36, -0.20], 0.015)], 3, hemp(), 0.0, 1); strand(&mut m, b, 0.018); }
            { let b = m.pos.len(); m.with(PLAIN).tube(&(0..=8).map(|i| { let t = i as f32 / 8.0; ([s * mix(0.3, l * 0.94, t), y - 0.12 - 0.62 * (t * 3.1416).sin().max(0.0).powf(0.6), z + 0.16], 0.013) }).collect::<Vec<_>>(), 3, hemp(), 0.0, 1); strand(&mut m, b, 0.013); }
            for i in 1..4 { let t = i as f32 / 4.0; let x = s * mix(0.3, l * 0.94, t); let b = m.pos.len(); m.with(PLAIN).tube(&[([x, y, z + 0.08], 0.010), ([x, y - 0.12 - 0.62 * (t * 3.1416).sin().max(0.0).powf(0.6), z + 0.16], 0.010)], 3, hemp(), 0.0, 1); strand(&mut m, b, 0.010); }
            m.with(PLAIN).blob([s * l * 0.93, y - 0.16, z], [0.05, 0.11, 0.08], 7, hex(0x5a4030), 0.0, 1);
        }
        // iron parrel and rope wound round mast and yard
        for i in 0..5 { let x = (i as f32 - 2.0) * 0.075; limb(&mut m, &(0..=12).map(|a| { let a = a as f32 / 12.0 * std::f32::consts::TAU; ([x, y + a.cos() * (r + 0.03), z + a.sin() * (r + 0.03)], 0.030) }).collect::<Vec<_>>(), 5, hemp(), 0.0, PLAIN, 1.0, 1); }
        for s in [-1.0f32, 1.0] { m.with(PLAIN).tube(&[([s * 0.10, y + 0.06, z], 0.035), ([s * (mast + 0.03), y + 0.02, -0.12], 0.035), ([s * mast * 0.8, y, mast * 0.75], 0.035), ([0.0, y, mast + 0.02], 0.035)], 5, hemp(), 0.0, 1); }
        // robands: the cloth is tied on, not glued
        let n = (w * 2.0 / 0.62) as usize;
        for i in 0..=n { let t = i as f32 / n as f32 * 2.0 - 1.0; let rr = r * (1.0 - 0.58 * (t * w / l).abs().powf(1.7)) + 0.012; limb(&mut m, &[([t * w * 0.99 - 0.03, y - 0.01, z], rr), ([t * w * 0.99 + 0.03, y - 0.01, z], rr)], 5, hemp(), 0.0, PLAIN, 1.0, 1); }
    }
    m
}
/// Where braces and sheets are made fast, from the mast: [mast][lower, upper] = (brace end, sheet end).
fn holds(k: usize, q: usize) -> (V3, V3) {
    let side = |z: f32, y: f32| [half(z, y) - 0.05, y, z - MASTS[k].0];
    match (k, q) {
        (0, 0) => (side(-0.6, 3.35), side(-4.9, 3.40)),
        (0, _) => ([0.32, 13.2, MASTS[1].0 - MASTS[0].0 - 0.3], [0.0; 3]),
        (1, 0) => (side(9.4, 5.75), side(4.9, 3.45)),
        _ => ([0.18, 14.6, MASTS[2].0 - MASTS[1].0 - 0.2], [0.0; 3]),
    }
}
pub fn square(k: usize, q: usize) -> Mesh {
    let mut m = Mesh::default();
    let (y, w, f, low, rise) = SQUARE[k][q];
    let z = -0.78;
    cloth(&mut m, (44, 18), [-w, y - 0.12, z], [w, y - 0.12, z], [f, low, z], [-f, low, z], [0., 0., -1.], rise, |_, h| h);
    let (brace, foot) = holds(k, q);
    let flip = |p: V3, s: f32| [p[0] * s, p[1], p[2]];
    for s in [-1.0f32, 1.0] {
        sheet(&mut m, [s * (w + 0.60), y, -0.62], flip(brace, s), 0.35, [0.; 2]);
        let up = [s * (w - f), y - low - 0.35];
        // a course is sheeted to the side, a topsail to the end of the yard below
        if q == 0 { sheet(&mut m, [s * f, low, z], flip(foot, s), 0.10, up); } else {
            let (y0, w0, ..) = SQUARE[k][0];
            sheet(&mut m, [s * f, low, z], [s * (w0 + 0.45), y0 + 0.1, -0.62], 0.0, up);
            let n = m.uv2.len() - 55;
            for u in &mut m.uv2[n..] { u[0] = 3.0; }
        }
    }
    m
}
/// Lateen of the mizzen: spar and cloth around the mast's axis.
pub fn lateen() -> (Mesh, Mesh) {
    let (a, b) = ([0.32f32, 10.3, -4.2], [0.32f32, 18.7, 3.2]);
    let mut m = Mesh::default();
    limb(&mut m, &(0..=10).map(|i| { let t = i as f32 / 10.0; (lerp(a, b, t), 0.05 + 0.10 * (t * 2.9 + 0.12).sin().max(0.0)) }).collect::<Vec<_>>(), 9, spar(), 0.0, BEAM, 1.0, 3);
    for i in 0..4 { let p = lerp(a, b, 0.50 + 0.014 * i as f32); m.with(PLAIN).tube(&(0..=10).map(|q| { let t = q as f32 / 10.0 * std::f32::consts::TAU; ([0.14 + t.cos() * 0.36, p[1] + 0.05 * t.sin(), p[2] + t.sin() * 0.26], 0.026) }).collect::<Vec<_>>(), 5, hemp(), 0.0, 1); }
    for i in 0..=14 { let p = lerp(a, b, 0.04 + 0.92 * i as f32 / 14.0); let d = mul(sub(b, a), 0.0022); limb(&mut m, &[(sub(p, d), 0.165), (add(p, d), 0.165)], 7, hemp(), 0.0, PLAIN, 1.0, 1); }
    let mut s = Mesh::default();
    let up = |t: f32| add(lerp(a, b, t), [0.04, -0.14, 0.0]);
    let c = [0.36, 10.5, 2.3];
    cloth(&mut s, (28, 14), up(0.03), up(0.97), c, up(0.03), [1., 0., 0.], 0.0, |_, h| h);
    sheet(&mut s, c, [0.0, 7.4, 2.95], 0.05, [0.0, 3.4]);
    (m, s)
}
/// Three-cornered sails between foremast and bowsprit; taken in, they lie along the bowsprit.
pub fn jib(k: usize) -> Mesh {
    let mut m = Mesh::default();
    let ((lo, hi), clew, spar) = [(([0.0f32, 10.4, -24.0], [0.0f32, 21.0, -7.5]), [0.0f32, 8.6, -13.4], ([0.0f32, 10.35, -23.3], [0.0f32, 7.35, -18.6])), (([0.0, 7.15, -19.0], [0.0, 16.2, -7.8]), [0.0, 8.1, -12.5], ([0.0, 7.0, -18.0], [0.0, 4.9, -14.7]))][k];
    let (tack, head) = (lerp(lo, hi, 0.05), lerp(lo, hi, [0.86, 0.74][k]));
    cloth(&mut m, (28, 14), tack, head, clew, tack, [1., 0., 0.], 0.0, move |u, _| lerp(spar.0, spar.1, u));
    // the outer jib is sheeted outside the rail abreast of its corner, the inner one to the foremast: the forecastle stays clear
    for s in [-1.0f32, 1.0] { let to = [[s * (half(-13.9, 4.3) + 0.12), 4.5, -13.9], [s * 0.30, 7.9, -7.75]][k]; sheet(&mut m, clew, to, 0.10, [spar.1[2] - clew[2], spar.1[1] - clew[1]]); let n = m.uv2.len() - 55; for u in &mut m.uv2[n..] { u[0] = 4.0; } }
    m
}
/// Long swallow-tailed pennant, hoisted at the origin and streaming toward -Z.
pub fn pennant(l: f32, h: f32, col: C3) -> Mesh {
    let mut m = Mesh::default();
    m.mat = CLOTH;
    let (nu, nv) = (28u32, 4u32);
    for j in 0..=nv { for i in 0..=nu {
        let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
        let e = (v * 2.0 - 1.0).abs();
        let w = h * (1.0 - 0.62 * u);
        // the last third is split into two tails
        let cut = 1.0 - 0.38 * (1.0 - e).powf(0.8);
        m.v([0., -h * 0.5 + (0.5 - v) * w, -l * u * mix(1.0, cut, smooth(0.35, 1.0, u))], [1., 0., 0.], [u * l / 2.0, v * h / 2.0], [u, v], col);
        m.ctr.push([0.; 3]);
    } }
    for j in 0..nv { for i in 0..nu { let q = j * (nu + 1) + i; m.idx.extend([q, q + 1, q + nu + 1, q + 1, q + nu + 2, q + nu + 1]); } }
    m
}
pub fn mast_z(k: usize) -> f32 { MASTS[k].0 }

/// Ring of water round the hull. UV2: x = metres out from the planks, y = place from bow 0 to stern 1. Normal = way out.
pub fn skirt() -> Mesh {
    let mut m = Mesh::default();
    let n = if crate::engine::PHONE { 36u32 } else { 72 };
    const R: [f32; 11] = [0.0, 0.22, 0.45, 0.72, 1.05, 1.45, 1.9, 2.4, 3.0, 3.8, 5.0];
    for s in [-1.0f32, 1.0] {
        let b = m.pos.len() as u32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            // the first rows run from the cutwater, ahead of the planks, back to them
            let z = mix(-16.0, 15.5, ((t - 0.045) / 0.955).max(0.0).powf(1.25));
            let mut p = skin_at(s, z, 0.1);
            if t < 0.045 { p[2] = mix(-17.15, p[2], t / 0.045); }
            p[0] = s * p[0].abs().max(0.40 * smooth(0.0, 0.05, t) + 0.10);
            let (a, c) = (skin_at(s, (z - 0.3).max(-16.0), 0.1), skin_at(s, (z + 0.3).min(15.5), 0.1));
            let o = norm([(c[2] - a[2]) * s, 0.0, -(c[0] - a[0]) * s]);
            let o = norm(add(o, [0.0, 0.0, -0.7 * (1.0 - t).powi(9)]));
            for r in R { m.v([p[0] - s * 0.25 + o[0] * r, 0., p[2] + o[2] * r], o, [0.; 2], [r, t], [1.; 3]); }
        }
        let w = R.len() as u32;
        for i in 0..n { for j in 0..w - 1 { let q = b + i * w + j; m.idx.extend([q, q + 1, q + w, q + 1, q + w + 1, q + w]); } }
        // drops thrown clear of the wave: small quads the shader sends flying. UV = corner, UV2 = own number, 2 + place along the ring
        for k in 0..56u32 {
            let h = |q: u32| crate::noise::hashf(k as i32, s as i32, q);
            let t = 0.03 + 0.24 * h(1);
            let z = mix(-16.0, 15.5, ((t - 0.045) / 0.955).max(0.0).powf(1.25));
            let p = skin_at(s, z, 0.1);
            let q = m.pos.len() as u32;
            for c in [[-1.0f32, -1.0f32], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] { m.v([s * p[0].abs().max(0.15), 0., z], norm([s, 0., -0.45]), c, [h(2), 2.0 + t], [1.; 3]); }
            m.idx.extend([q, q + 1, q + 2, q, q + 2, q + 3]);
        }
    }
    m
}
pub const TRAIL: usize = 60;
/// Strip whose cross rows are moved to the points of the trail. UV2: x = slot from the newest, y = side -1..1.
pub fn ribbon() -> Mesh {
    let mut m = Mesh::default();
    let w = if crate::engine::PHONE { 6u32 } else { 12 };
    for i in 0..TRAIL as u32 { for j in 0..=w { m.v([0.; 3], [0., 1., 0.], [0.; 2], [i as f32, j as f32 / w as f32 * 2.0 - 1.0], [1.; 3]); } }
    for i in 0..TRAIL as u32 - 1 { for j in 0..w { let q = i * (w + 1) + j; m.idx.extend([q, q + 1, q + w + 1, q + 1, q + w + 2, q + w + 1]); } }
    m
}
