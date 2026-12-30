//! Procedural paint textures. All tile unless noted. RGBA8.
use crate::noise::*;
use rayon::prelude::*;
use std::f32::consts::TAU;

pub struct Tex { pub w: usize, pub h: usize, pub px: Vec<u8> }

/// Overlapping brush dabs: R = tone of the dab, G = second random, B = ink edge, A = fine grain.
/// `aspect` > 1 gives long strokes, 1 gives leaf-like dabs.
pub fn strokes(n: usize, count: usize, size: f32, aspect: f32, seed: u32) -> Tex {
    let mut px = vec![128u8; n * n * 4];
    let mut rng = Rng::new(seed);
    for k in 0..count {
        let t = 1.0 - 0.55 * k as f32 / count as f32;
        let (cx, cy) = (rng.f() * n as f32, rng.f() * n as f32);
        let (rl, rw) = (size * t * rng.range(0.7, 1.3) * aspect.sqrt(), size * t * rng.range(0.7, 1.2) / aspect.sqrt());
        let a = if aspect > 1.5 { rng.s() * 0.35 } else { rng.f() * TAU };
        let (s, c) = a.sin_cos();
        let (tone, second) = (rng.f(), rng.f());
        let sd = rng.u();
        let r = rl.max(rw).ceil() as i32 + 2;
        for j in -r..=r {
            for i in -r..=r {
                let (u, v) = ((i as f32 * c + j as f32 * s) / rl, (-i as f32 * s + j as f32 * c) / rw);
                let w = 1.0 + 0.34 * grad(u * 2.6 + 11.0, v * 2.6, sd, 0);
                let pinch = 1.0 - 0.35 * u * u;
                let d = (u * u + (v / pinch).powi(2)).sqrt() / w;
                if d < 1.0 {
                    let x = (cx as i32 + i).rem_euclid(n as i32) as usize;
                    let y = (cy as i32 + j).rem_euclid(n as i32) as usize;
                    let o = (y * n + x) * 4;
                    px[o] = ((tone + 0.10 * (v)).clamp(0.0, 1.0) * 255.0) as u8;
                    px[o + 1] = (second * 255.0) as u8;
                    let edge = if (1.0 - d) * rw < 1.6 && v > 0.1 { 255 } else { 0 };
                    px[o + 2] = edge;
                }
            }
        }
    }
    px.par_chunks_mut(4).enumerate().for_each(|(k, p)| {
        let (x, y) = ((k % n) as f32 / n as f32, (k / n) as f32 / n as f32);
        p[3] = ((0.5 + fbm_tile(x * 24.0, y * 24.0, 3, seed + 5, 24)).clamp(0.0, 1.0) * 255.0) as u8;
    });
    Tex { w: n, h: n, px }
}

/// R low fbm, G billow, B worley edge, A streaky fbm
pub fn noise_tex(n: usize) -> Tex {
    let px = (0..n * n)
        .into_par_iter()
        .flat_map_iter(|k| {
            let (x, y) = ((k % n) as f32 / n as f32, (k / n) as f32 / n as f32);
            let a = 0.5 + 0.75 * fbm_tile(x * 5.0, y * 5.0, 6, 301, 5);
            let mut b = 0.0;
            for (f, w) in [(6, 0.55), (13, 0.28), (27, 0.17)] {
                b += w * (1.0 - worley(x * f as f32, y * f as f32, 302 + f as u32, f).0);
            }
            let warp = 0.35 * fbm_tile(x * 10.0, y * 10.0, 3, 305, 10);
            let (d1, d2, _) = worley(x * 12.0 + warp, y * 12.0 + warp, 303, 12);
            let c = (d2 - d1).min(1.0);
            let d = 0.5 + 0.8 * fbm_tile2(x * 3.0, y * 24.0, 4, 304);
            [a, b, c, d].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)
        })
        .collect();
    Tex { w: n, h: n, px }
}

/// Leaf clump card. RGB = per-leaf tone, vein ink, random. A = coverage.
/// kind 0 = round leaves, 1 = needles
pub fn leaf_card(n: usize, kind: u32, seed: u32) -> Tex {
    if kind == 0 { return crate::reg_floresta::leaf_spray(n, seed); }
    // 2: the round leaves of v0.3.0, still worn by the old forest
    let kind = if kind == 2 { 0 } else { kind };
    let mut px = vec![0u8; n * n * 4];
    let mut rng = Rng::new(seed);
    let count = if kind == 0 { 330 } else { 300 };
    let ph = rng.f() * TAU;
    let nf = n as f32;
    for k in 0..count {
        let t = 1.0 - k as f32 / count as f32;
        let a = rng.f() * TAU;
        // broad leaves fill a ragged blot, rim first and heart last; needles leave the middle to the twig
        let rad = if kind == 0 { nf * 0.40 * t.sqrt() * (0.80 + 0.16 * (3.0 * a + ph).sin() + 0.12 * (5.0 * a + 2.0 * ph).sin()) } else { nf * 0.42 * (0.25 + 0.75 * t).sqrt() * rng.range(0.55, 1.0) };
        let (cx, cy) = (nf * 0.5 + a.cos() * rad, nf * 0.5 + a.sin() * rad);
        let dir = if kind == 0 { a + rng.s() * 1.0 } else { a + rng.s() * 0.35 };
        let len = nf * if kind == 0 { rng.range(0.040, 0.078) } else { rng.range(0.055, 0.095) };
        let wid = len * if kind == 0 { rng.range(0.5, 0.75) } else { 0.22 };
        let (s, c) = dir.sin_cos();
        // light gathers in patches, like a loaded brush set down a few times
        let tone = if kind == 0 { (0.5 + 1.5 * grad(cx / nf * 5.0, cy / nf * 5.0, seed, 1 << 20) + rng.s() * 0.28).clamp(0.0, 1.0) } else { rng.f() };
        let r = len.ceil() as i32 + 1;
        for j in -r..=r {
            for i in -r..=r {
                let (x, y) = (cx as i32 + i, cy as i32 + j);
                if x < 1 || y < 1 || x >= n as i32 - 1 || y >= n as i32 - 1 { continue; }
                let u = (i as f32 * c + j as f32 * s) / len;
                let v = (-i as f32 * s + j as f32 * c) / wid;
                let half = (1.0 - u * u).max(0.0).powf(0.75) * (1.0 - 0.25 * u);
                if v.abs() < half {
                    let o = ((y * n as i32 + x) * 4) as usize;
                    px[o] = ((tone * 0.8 + 0.2 * (v * 0.5 + 0.5)) * 255.0) as u8;
                    px[o + 1] = 0;
                    px[o + 2] = (rng.f() * 255.0) as u8;
                    px[o + 3] = 255;
                }
            }
        }
    }
    // bleed colour outward so mipmaps have no dark fringe
    for p in px.chunks_mut(4) { if p[3] == 0 { p[0] = 120; } }
    Tex { w: n, h: n, px }
}

/// 2x2 atlas of cumulus puffs. RG = normal xy, B = tone noise, A = coverage.
pub fn cloud_puffs(n: usize) -> Tex {
    let half = n / 2;
    let mut px = vec![0u8; n * n * 4];
    for cell in 0..4u32 {
        let mut rng = Rng::new(900 + cell);
        let mut bl: Vec<(f32, f32, f32, f32)> = vec![(0.0, 0.05, 0.56, 0.0)];
        for _ in 0..16 {
            let a = rng.f() * TAU;
            let r = rng.range(0.16, 0.32);
            let d = rng.range(0.30, 0.56);
            bl.push((a.cos() * d, a.sin() * d * 0.85, r, rng.range(0.0, 0.25)));
        }
        for _ in 0..42 {
            let a = rng.f() * TAU;
            let d = rng.range(0.45, 0.76);
            bl.push((a.cos() * d, a.sin() * d * 0.88, rng.range(0.05, 0.14), rng.range(0.0, 0.2)));
        }
        let rows: Vec<Vec<u8>> = (0..half)
            .into_par_iter()
            .map(|j| {
                (0..half)
                    .flat_map(|i| {
                        let (x0, y0) = (i as f32 / half as f32 * 2.0 - 1.0, 1.0 - j as f32 / half as f32 * 2.0);
                        let x = x0 + 0.05 * fbm(x0 * 6.0, y0 * 6.0, 4, 911 + cell);
                        let y = y0 + 0.05 * fbm(x0 * 6.0, y0 * 6.0, 4, 921 + cell);
                        let (mut z, mut n2, mut soft) = (-1.0f32, (0.0, 0.0), 0.0f32);
                        for &(cx, cy, r, cz) in &bl {
                            let (dx, dy) = (x - cx, y - cy);
                            let d2 = dx * dx + dy * dy;
                            if d2 < r * r {
                                let h = (r * r - d2).sqrt() + cz;
                                // small tufts only ruffle the light of the billow they sit on
                                if h > z { z = h; let k = smooth(0.06, 0.24, r); n2 = (mix(cx * 1.1, dx / r, k), mix(cy * 1.1, dy / r, k)); }
                                soft = soft.max((r - d2.sqrt()) / 0.085);
                            }
                        }
                        // blend with a whole-puff normal so lumps read as one form
                        let nx = n2.0 * 0.62 + x0 * 0.42;
                        let ny = n2.1 * 0.62 + y0 * 0.42;
                        let t = 0.5 + 0.9 * fbm(x0 * 5.0, y0 * 5.0, 4, 931 + cell);
                        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
                        [q(nx * 0.5 + 0.5), q(ny * 0.5 + 0.5), q(t), if x0.abs() < 0.97 && y0.abs() < 0.97 { q(soft) } else { 0 }]
                    })
                    .collect()
            })
            .collect();
        let (ox, oy) = ((cell as usize % 2) * half, (cell as usize / 2) * half);
        for (j, r) in rows.iter().enumerate() {
            let o = ((oy + j) * n + ox) * 4;
            px[o..o + half * 4].copy_from_slice(r);
        }
    }
    Tex { w: n, h: n, px }
}
