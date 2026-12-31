//! Sails and spars that move, flags, and the foam the hull leaves behind.
//! Cloth is posed by sail.gdshader: UV2 = place on the sail, normal = way it fills, CUSTOM0 = way back to its yard.
use super::hull::{half, skin_at, MASTS};
use crate::kit::limb;
use crate::mesh::*;
use crate::noise::*;

fn canvas() -> C3 { hex(0xe4d6b8) }
fn spar() -> C3 { hex(0x7f5a3a) }

/// Four corners: head from a to b, foot from d to c. A triangle has a = b.
fn cloth(m: &mut Mesh, a: V3, b: V3, c: V3, d: V3, fill: V3, hollow: f32) {
    let (nu, nv) = (18u32, 16u32);
    let base = m.pos.len() as u32;
    m.mat = CLOTH;
    for j in 0..=nv { for i in 0..=nu {
        let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
        let head = lerp(a, b, u);
        let mut foot = lerp(d, c, u);
        foot[1] += hollow * 4.0 * u * (1.0 - u);
        let p = lerp(head, foot, v);
        let w = { let q = sub(lerp(b, c, v), lerp(a, d, v)); dot(q, q).sqrt() };
        let h = { let q = sub(foot, head); dot(q, q).sqrt() };
        m.v(p, fill, [(u - 0.5) * w / 2.0, v * h / 2.0], [u, v], canvas());
        m.ctr.push(sub(head, p));
    } }
    for j in 0..nv { for i in 0..nu { let q = base + j * (nu + 1) + i; m.idx.extend([q, q + 1, q + nu + 1, q + 1, q + nu + 2, q + nu + 1]); } }
}
/// yard height, half width at the head, half width at the foot, height of the foot
const SQUARE: [[(f32, f32, f32, f32); 2]; 2] = [[(10.9, 5.6, 5.9, 5.9), (17.3, 3.9, 5.2, 11.5)], [(12.9, 6.9, 7.2, 6.2), (20.6, 4.7, 6.4, 13.5)]];
/// Yards of a mast around its own axis, and the sail that hangs under each.
pub fn yards(k: usize) -> Mesh {
    let mut m = Mesh::default();
    for (y, w, ..) in SQUARE[k] {
        let z = -0.52;
        let l = w + 0.55;
        limb(&mut m, &[([-l, y, z], 0.0), ([-l, y, z], 0.07), ([-l * 0.5, y, z], 0.13), ([0., y, z], 0.17), ([l * 0.5, y, z], 0.13), ([l, y, z], 0.07), ([l, y, z], 0.0)], 9, spar(), 0.0, BEAM, 1.0, 2);
        for s in [-1.0f32, 1.0] { m.with(PLAIN).tube(&[([s * l * 0.96, y, z], 0.02), ([0., y + w * 0.42, -0.1], 0.02)], 4, hex(0x4a3b2c), 0.0, 1); }
        for q in 0..9 { let x = (q as f32 / 4.0 - 1.0) * w; limb(&mut m, &[([x - 0.05, y, z], 0.14), ([x + 0.05, y, z], 0.14)], 7, hex(0xb59a6c), 0.0, PLAIN, 1.0, 1); }
    }
    m
}
pub fn square(k: usize, q: usize) -> Mesh {
    let mut m = Mesh::default();
    let (y, w, f, low) = SQUARE[k][q];
    let z = -0.70;
    cloth(&mut m, [-w, y - 0.10, z], [w, y - 0.10, z], [f, low, z], [-f, low, z], [0., 0., -1.], 0.7);
    m
}
/// Lateen of the mizzen: spar and cloth around the mast's axis.
pub fn lateen() -> (Mesh, Mesh) {
    let (a, b) = ([0.30f32, 7.4, -4.6], [0.30f32, 16.8, 3.9]);
    let mut m = Mesh::default();
    limb(&mut m, &[(a, 0.0), (a, 0.07), (lerp(a, b, 0.4), 0.13), (b, 0.05), (b, 0.0)], 8, spar(), 0.0, BEAM, 1.0, 3);
    m.with(PLAIN).tube(&[([0.3, 7.7, 5.6], 0.018), ([0.0, 6.4, 3.0], 0.018)], 4, hex(0x4a3b2c), 0.0, 1);
    let mut s = Mesh::default();
    let up = |t: f32| add(lerp(a, b, t), [0.05, -0.12, 0.0]);
    cloth(&mut s, up(0.03), up(0.97), [0.35, 7.7, 5.6], up(0.03), [1., 0., 0.], 0.0);
    (m, s)
}
/// Three-cornered sails between foremast and bowsprit.
pub fn jib(k: usize) -> Mesh {
    let mut m = Mesh::default();
    let (tack, head, clew) = [([0.0f32, 8.4, -24.4], [0.0f32, 18.6, -9.2], [0.0f32, 6.9, -13.2]), ([0.0, 6.6, -19.6], [0.0, 14.6, -8.3], [0.0, 5.8, -9.9])][k];
    cloth(&mut m, tack, head, clew, tack, [1., 0., 0.], 0.0);
    m
}
/// Long swallow-tailed pennant, hoisted at the origin and streaming toward -Z.
pub fn pennant(l: f32, h: f32, col: C3) -> Mesh {
    let mut m = Mesh::default();
    m.mat = CLOTH;
    let (nu, nv) = (22u32, 4u32);
    for j in 0..=nv { for i in 0..=nu {
        let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
        let tail = 1.0 - 0.32 * (1.0 - (v * 2.0 - 1.0).abs());
        let w = h * (1.0 - 0.45 * u);
        m.v([0., -h * 0.5 + (0.5 - v) * w, -l * u * mix(1.0, tail, u * u)], [1., 0., 0.], [u * l / 2.0, v * h / 2.0], [u, v], col);
        m.ctr.push([0.; 3]);
    } }
    for j in 0..nv { for i in 0..nu { let q = j * (nu + 1) + i; m.idx.extend([q, q + 1, q + nu + 1, q + 1, q + nu + 2, q + nu + 1]); } }
    m
}
pub fn mast_z(k: usize) -> f32 { MASTS[k].0 }

/// Ring of water round the hull. UV2: x = metres out from the planks, y = place from bow 0 to stern 1.
pub fn skirt() -> Mesh {
    let mut m = Mesh::default();
    let n = 40u32;
    for s in [-1.0f32, 1.0] {
        let b = m.pos.len() as u32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let z = mix(-16.2, 15.9, t);
            let p = skin_at(s, z, 0.2);
            for r in [0.0f32, 0.5, 1.2, 2.2, 3.6] { m.v([s * (half(z, 0.2) - 0.25 + r), 0., p[2] - (1.0 - t).powi(5) * r * 0.9], [0., 1., 0.], [0.; 2], [r, t], [1.; 3]); }
        }
        for i in 0..n { for j in 0..4u32 { let q = b + i * 5 + j; m.idx.extend([q, q + 1, q + 5, q + 1, q + 6, q + 5]); } }
    }
    m
}
pub const TRAIL: usize = 60;
/// Strip whose cross rows are moved to the points of the trail. UV2: x = slot from the newest, y = side -1..1.
pub fn ribbon() -> Mesh {
    let mut m = Mesh::default();
    let w = 12u32;
    for i in 0..TRAIL as u32 { for j in 0..=w { m.v([0.; 3], [0., 1., 0.], [0.; 2], [i as f32, j as f32 / w as f32 * 2.0 - 1.0], [1.; 3]); } }
    for i in 0..TRAIL as u32 - 1 { for j in 0..w { let q = i * (w + 1) + j; m.idx.extend([q, q + 1, q + w + 1, q + 1, q + w + 2, q + w + 1]); } }
    m
}
