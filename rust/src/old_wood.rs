//! The arching giants of the old forest as they stood in v0.3.0.
use crate::mesh::*;
use crate::noise::*;
use crate::reg_floresta::RIM;
use crate::trees::Tree;
use std::f32::consts::{PI, TAU};

/// Leaf card with the eight corners every tree mesh has now; the painted blot lies inside the circle.
#[allow(clippy::too_many_arguments)]
fn card(m: &mut Mesh, c: V3, n: V3, ln: V3, size: f32, roll: f32, col: C3, sway: f32) {
    let x = Xf::along([0.; 3], n, [1.; 3]);
    let (s, k) = roll.sin_cos();
    let (u, v) = (mul(add(mul(x.x, k), mul(x.z, s)), size), mul(add(mul(x.x, -s), mul(x.z, k)), size));
    let b = m.pos.len() as u32;
    for q in 0..RIM { let a = (q as f32 + 0.5) * TAU / RIM as f32; let (p, r) = (0.5 * a.cos() / (PI / 8.0).cos(), 0.5 * a.sin() / (PI / 8.0).cos()); m.v(add(c, add(mul(u, p), mul(v, r))), ln, [0.5 + p, 0.5 - r], [0., sway], col); }
    for q in 1..RIM as u32 - 1 { m.tri(b, b + q, b + q + 1); }
    m.ctr.extend([c; RIM]);
}
fn canopy(m: &mut Mesh, c: V3, r: V3, center: V3, n: usize, size: f32, col: C3, rng: &mut Rng) {
    for _ in 0..n {
        let y = rng.s();
        let a = rng.f() * TAU;
        let k = (1.0 - y * y).sqrt();
        let d = [k * a.cos(), y, k * a.sin()];
        let p = add(c, [d[0] * r[0], d[1] * r[1], d[2] * r[2]]);
        let big = norm(sub(p, center));
        let ln = norm(add(add(mul(d, 0.75), mul(big, 0.7)), [rng.s() * 0.22, rng.s() * 0.22 + 0.05, rng.s() * 0.22]));
        let f = norm(add(d, [rng.s() * 0.7, rng.s() * 0.7, rng.s() * 0.7]));
        // deeper cards are darker: baked occlusion
        let ao = (0.62 + 0.38 * big[1] + 0.22 * dot(d, big)).clamp(0.35, 1.1);
        let v = rng.range(0.92, 1.08) * ao;
        card(m, p, f, ln, size * rng.range(0.8, 1.25), rng.f() * TAU, mul(col, v), 0.4 + 0.6 * (p[1] / 14.0).clamp(0.0, 1.0));
    }
}

fn limb(m: &mut Mesh, a: V3, b: V3, r0: f32, r1: f32, bend: f32, seg: usize, sides: usize, col: C3, rng: &mut Rng) -> Vec<V3> {
    let l = dot(sub(b, a), sub(b, a)).sqrt();
    let off = [rng.s() * bend * l, rng.s() * bend * l * 0.5, rng.s() * bend * l];
    let pts: Vec<(V3, f32)> = (0..=seg)
        .map(|k| {
            let t = k as f32 / seg as f32;
            let p = add(lerp(a, b, t), mul(off, (t * PI).sin()));
            (p, mix(r0, r1, t.powf(0.8)))
        })
        .collect();
    m.tube(&pts, sides, col, 0.35, rng.u());
    pts.iter().map(|p| p.0).collect()
}

/// Course and girth of an arch's trunk, also used for collision.
pub fn arch_path(seed: u32, rng: &mut Rng) -> (Vec<(V3, f32)>, f32) {
    let span = rng.range(30.0, 46.0);
    let rise = rng.range(17.0, 25.0);
    ((0..=22).map(|k| {
        let u = k as f32 / 22.0;
        let wig = 2.6 * (u * 9.0 + seed as f32).sin();
        ([(u - 0.5) * span, -4.0 + (rise + 4.0) * (u * PI).sin().max(0.0).powf(0.62) + wig * 0.6 * (u * PI).sin(), wig * (u * PI).sin() * 1.6], 2.9 * (1.0 - u).powf(1.4) + 1.15 + 1.4 * (1.0 - 9.0 * u).max(0.0))
    }).collect(), rise)
}
pub fn arch_rng(seed: u32) -> Rng { Rng::new(3000 + seed) }

/// Mossy arching giants for the old forest. Moss comes from the shader (up-facing bark).
/// `slim`: fewer sides, for the distance.
pub fn arch_tree(seed: u32, slim: bool) -> Tree {
    let mut t = Tree::default();
    let mut rng = Rng::new(3000 + seed);
    let bark = hex(0x4a4034);
    let g = hex(0x4b8a45);
    let (pts, rise) = arch_path(seed, &mut rng);
    t.wood.tube(&pts, if slim { 6 } else if crate::engine::PHONE { 9 } else { 14 }, bark, 0.5, seed);
    for k in [5usize, 8, 11, 14, 17, 19] {
        let p = pts[k].0;
        let e = add(p, [rng.s() * 13.0, rng.range(6.0, 13.0), rng.s() * 15.0]);
        let path = limb(&mut t.wood, p, e, 0.85, 0.2, 0.25, 7, if slim { 4 } else { 7 }, bark, &mut rng);
        for q in [4usize, 6, 7] {
            let c = add(path[q], [rng.s() * 3.0, rng.range(0.0, 2.5), rng.s() * 3.0]);
            let r = rng.range(3.2, 5.2);
            canopy(&mut t.leaf, c, [r, r * 0.5, r], [0., rise * 0.6, 0.], 52, 1.9, g, &mut rng);
        }
    }
    t
}

