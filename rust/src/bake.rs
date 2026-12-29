//! Baked world: heights, masks and painted textures in one file, for builds that cannot spend
//! half a minute generating them (the browser version has a single thread).
use crate::textures::Tex;
use crate::world::{World, RES};

/// Lowest storable height and the height step: 16 bits then span more than 3 km.
const LOW: f32 = -80.0;
const STEP: f32 = 1.0 / 20.0;

/// Residual of a plane predicted from its left, upper and upper-left neighbours. Compresses far better.
fn residual(v: &[u16], n: usize) -> Vec<u16> {
    let at = |i: usize, j: usize| if i == 0 || j == 0 { 0 } else { v[(j - 1) * n + i - 1] };
    (0..v.len()).map(|k| { let (i, j) = (k % n, k / n); v[k].wrapping_sub(at(i, j + 1)).wrapping_sub(at(i + 1, j)).wrapping_add(at(i, j)) }).collect()
}
fn restore(r: &mut [u16], n: usize) {
    for k in 0..r.len() {
        let (i, j) = (k % n, k / n);
        // same neighbours and same zero border as in `residual`
        let a = if i == 0 { 0 } else { r[k - 1] };
        let b = if j == 0 || i + 1 == 0 { 0 } else { r[k - n] };
        let c = if i == 0 || j == 0 { 0 } else { r[k - n - 1] };
        r[k] = r[k].wrapping_add(a).wrapping_add(b).wrapping_sub(c);
    }
}
fn put(out: &mut Vec<u8>, v: &[u16], n: usize) {
    // zigzag keeps small negatives small; splitting high and low bytes groups the zeros
    let z: Vec<u16> = residual(v, n).iter().map(|r| { let s = *r as i16; ((s << 1) ^ (s >> 15)) as u16 }).collect();
    out.extend(z.iter().map(|v| *v as u8));
    out.extend(z.iter().map(|v| (*v >> 8) as u8));
}
fn get(b: &mut &[u8], len: usize, n: usize) -> Vec<u16> {
    let (lo, rest) = b.split_at(len);
    let (hi, rest) = rest.split_at(len);
    *b = rest;
    let mut v: Vec<u16> = lo.iter().zip(hi).map(|(l, h)| { let z = *l as u16 | (*h as u16) << 8; (z >> 1) ^ (z & 1).wrapping_neg() }).collect();
    restore(&mut v, n);
    v
}

pub fn encode(w: &World, tex: &[Tex]) -> Vec<u8> {
    let mut out = vec![];
    let h: Vec<u16> = w.h.iter().map(|v| ((v - LOW) / STEP).round().clamp(0.0, 65535.0) as u16).collect();
    put(&mut out, &h, RES);
    for c in 0..4 { put(&mut out, &w.splat.iter().map(|s| s[c] as u16).collect::<Vec<_>>(), RES); }
    out.extend((w.plots.len() as u32).to_le_bytes());
    for p in &w.plots { for v in [p.p[0], p.p[1], p.p[2], p.yaw] { out.extend(v.to_le_bytes()); } out.push(p.kind); }
    let net = w.net.encode();
    out.extend((net.len() as u32).to_le_bytes());
    for v in net { out.extend(v.to_le_bytes()); }
    out.push(tex.len() as u8);
    for t in tex {
        out.extend((t.w as u32).to_le_bytes());
        out.extend((t.h as u32).to_le_bytes());
        for c in 0..4 { put(&mut out, &t.px.iter().skip(c).step_by(4).map(|v| *v as u16).collect::<Vec<_>>(), t.w); }
    }
    out
}

pub fn decode(mut b: &[u8]) -> (World, Vec<Tex>) {
    let b = &mut b;
    let h = get(b, RES * RES, RES).iter().map(|v| *v as f32 * STEP + LOW).collect();
    let mut splat = vec![[0u8; 4]; RES * RES];
    for c in 0..4 { for (s, v) in splat.iter_mut().zip(get(b, RES * RES, RES)) { s[c] = v as u8; } }
    let n = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
    let plots = b[4..4 + n * 17].chunks(17).map(|c| {
        let f = |k: usize| f32::from_le_bytes([c[k * 4], c[k * 4 + 1], c[k * 4 + 2], c[k * 4 + 3]]);
        crate::town::Plot { p: [f(0), f(1), f(2)], yaw: f(3), kind: c[16] }
    }).collect();
    *b = &b[4 + n * 17..];
    let n = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
    let net = crate::roads::Net::decode(&b[4..4 + n * 4].chunks(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect::<Vec<_>>());
    *b = &b[4 + n * 4..];
    let n = b[0];
    *b = &b[1..];
    let tex = (0..n).map(|_| {
        let q = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
        let (w, h) = (q(b), q(&b[4..]));
        *b = &b[8..];
        let mut px = vec![0u8; w * h * 4];
        for c in 0..4 { for (k, v) in get(b, w * h, w).into_iter().enumerate() { px[k * 4 + c] = v as u8; } }
        Tex { w, h, px }
    }).collect();
    (World::from_baked(h, splat, plots, net), tex)
}

#[cfg(test)]
mod tests {
    #[test]
    fn baked_world_matches() {
        let w = crate::world::test_world();
        let t = crate::textures::leaf_card(128, 0, 3);
        let px = t.px.clone();
        let (v, tex) = super::decode(&super::encode(w, &[t]));
        assert!(w.h.iter().zip(&v.h).all(|(a, b)| (a - b).abs() < 0.026), "heights {:?}", w.h.iter().fold((1e9f32, -1e9f32), |m, v| (m.0.min(*v), m.1.max(*v))));
        assert!(w.splat == v.splat, "masks");
        assert!(tex[0].px == px, "textures");
        let off = w.normal.iter().zip(&v.normal).filter(|(a, b)| (0..3).any(|k| a[k].abs_diff(b[k]) > 3)).count();
        assert!(off < w.normal.len() / 1000, "{off} normals differ");
    }
}
