//! Painted surfaces: every layer starts as a simple drawing of the material and is then painted over with
//! real brush strokes, big ones first, small ones only where the drawing asks for them.
//! Colour is a multiplier around 0.5 (= unchanged), so one layer serves many hues. Alpha is relief, or the
//! cut-out of a leaf card. All layers tile, except glass and the cards.
use crate::noise::*;
use crate::textures::Tex;
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

pub const N: usize = 512;
/// Order of the layers; mirrored by `LAYER` in prop.gdshader.
pub const LAYERS: usize = 17;

/// One spot of the drawing: colour, relief, direction of the brush, and how much detail it deserves.
#[derive(Clone, Copy)]
struct Px { c: [f32; 3], h: f32, dir: f32, key: f32 }

/// value -1 (deep, cool) .. 0 .. 1 (light, warm), as a colour multiplier
fn tone(v: f32) -> [f32; 3] {
    let v = v.clamp(-1.0, 1.0);
    if v < 0.0 { let k = -v; [1.0 - 0.62 * k, 1.0 - 0.54 * k, 1.0 - 0.38 * k] } else { [1.0 + 0.36 * v, 1.0 + 0.29 * v, 1.0 + 0.13 * v] }
}
fn tint(a: [f32; 3], b: [f32; 3]) -> [f32; 3] { [a[0] * b[0], a[1] * b[1], a[2] * b[2]] }
fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] { [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)] }
fn r1(c: i32, r: i32, s: u32) -> f32 { hashf(c, r, s) }

/// Wrapped box blur, three times: close to a gaussian.
fn blur(src: &[[f32; 4]], n: usize, r: usize) -> Vec<[f32; 4]> {
    if r == 0 { return src.to_vec(); }
    let mut a = src.to_vec();
    let mut b = a.clone();
    let k = 1.0 / (2 * r + 1) as f32;
    for _ in 0..2 {
        for (step, line) in [(1usize, n), (n, 1usize)] {
            for l in 0..n {
                let at = |i: usize| l * line + (i % n) * step;
                let mut s = [0.0f32; 4];
                for i in 0..2 * r + 1 { let v = a[at(n - r + i)]; for q in 0..4 { s[q] += v[q]; } }
                for i in 0..n {
                    b[at(i)] = s.map(|v| v * k);
                    let (o, w) = (a[at(i + n - r)], a[at(i + r + 1)]);
                    for q in 0..4 { s[q] += w[q] - o[q]; }
                }
            }
            std::mem::swap(&mut a, &mut b);
        }
    }
    a
}

/// Lays one stroke: a flat brush with uneven bristles, dry at the end.
fn stroke(px: &mut [[f32; 4]], n: usize, x: f32, y: f32, dir: f32, len: f32, wid: f32, c: [f32; 4], seed: u32) {
    let (s, k) = dir.sin_cos();
    let r = (len + wid).ceil() as i32 + 1;
    let bend = (hashf(seed as i32, 3, 9) - 0.5) * 0.5;
    for j in -r..=r { for i in -r..=r {
        let (i0, j0) = (i as f32, j as f32);
        let u = (i0 * k + j0 * s) / len;
        if u.abs() > 1.15 { continue; }
        let v = (-i0 * s + j0 * k) / wid + bend * u * u;
        if v.abs() > 1.0 { continue; }
        let bristle = hashf((v * 3.5).floor() as i32, 5, seed);
        // small brushes are pointed, big ones flat and ragged
        let end = 1.0 - mix(0.45, 0.22, smooth(3.0, 9.0, wid)) * v * v - 0.26 * bristle * smooth(4.0, 10.0, wid);
        if u.abs() > end || v.abs() > 1.0 - 0.25 * u * u { continue; }
        let q = &mut px[((y as i32 + j).rem_euclid(n as i32) as usize) * n + (x as i32 + i).rem_euclid(n as i32) as usize];
        // paint gathers on one side of the stroke
        let ridge = 1.0 + 0.045 * v + 0.03 * (bristle - 0.5);
        let a = 0.90 * (1.0 - smooth(0.55, 1.1, u) * 0.35);
        for e in 0..4 { q[e] = mix(q[e], c[e] * if e < 3 { ridge } else { 1.0 }, a); }
    } }
}

/// Paints a drawing. `rough` is how far a spot may be off before a smaller brush corrects it.
fn paint(n: usize, seed: u32, sizes: &[f32], long: f32, rough: f32, draw: impl Fn(f32, f32) -> Px + Sync) -> Vec<[f32; 4]> {
    let ideal: Vec<Px> = (0..n * n).into_par_iter().map(|k| draw(((k % n) as f32 + 0.5) / n as f32, ((k / n) as f32 + 0.5) / n as f32)).collect();
    let want: Vec<[f32; 4]> = ideal.iter().map(|p| [p.c[0], p.c[1], p.c[2], p.h]).collect();
    let mut px = blur(&want, n, n / 16);
    let mut g = Rng::new(seed);
    for (pass, r) in sizes.iter().enumerate() {
        let guide = blur(&want, n, (r * 0.35) as usize);
        let cells = (n as f32 / (r * 0.95)).ceil() as usize;
        let mut spots: Vec<(f32, usize)> = vec![];
        for cy in 0..cells { for cx in 0..cells {
            // worst spot of a few tries inside the cell
            let mut best = (-1.0f32, 0usize);
            for _ in 0..5 {
                let (x, y) = (((cx as f32 + g.f()) / cells as f32 * n as f32) as usize % n, ((cy as f32 + g.f()) / cells as f32 * n as f32) as usize % n);
                let o = y * n + x;
                let e = (0..3).map(|q| (guide[o][q] - px[o][q]).abs()).sum::<f32>() * (0.35 + 0.65 * ideal[o].key);
                if e > best.0 { best = (e, o); }
            }
            if pass == 0 || best.0 > rough { spots.push((g.f(), best.1)); }
        } }
        spots.sort_by(|a, b| a.0.total_cmp(&b.0));
        // where the drawing has a border the brush runs along it, elsewhere it follows the material
        let lum = |o: usize| guide[o][0] * 0.3 + guide[o][1] * 0.5 + guide[o][2] * 0.2;
        let e = (*r * 0.5).max(1.0) as usize;
        for (_, o) in spots {
            let (x, y) = (o % n, o / n);
            let gx = lum(y * n + (x + e) % n) - lum(y * n + (x + n - e) % n);
            let gy = lum((y + e) % n * n + x) - lum((y + n - e) % n * n + x);
            let edge = smooth(0.05, 0.16, gx.hypot(gy));
            let mut along = gy.atan2(gx) + PI * 0.5 - ideal[o].dir;
            along -= (along / PI).round() * PI;
            let dir = ideal[o].dir + along * edge;
            let c = guide[o];
            let v = 1.0 + g.s() * 0.035;
            let warm = g.s() * 0.02;
            let c = [c[0] * (v + warm), c[1] * v, c[2] * (v - warm), c[3]];
            let len = r * long * g.range(0.7, 1.25);
            stroke(&mut px, n, x as f32, y as f32, dir + g.s() * mix(0.16, 0.05, edge), len, r * g.range(0.55, 0.85), c, g.u());
        }
    }
    px
}
fn pack(px: Vec<[f32; 4]>, n: usize) -> Tex {
    Tex { w: n, h: n, px: px.iter().flat_map(|p| [p[0] * 0.5, p[1] * 0.5, p[2] * 0.5, p[3]].map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8)).collect() }
}
/// Where detail is told in full: groups with calm between them.
fn groups(u: f32, v: f32, f: i32, seed: u32) -> f32 { smooth(-0.10, 0.22, fbm_tile(u * f as f32, v * f as f32, 2, seed, f)) }

/// Overlapping tiles, `nx` by `ny`; `round` 1 gives beaver tails, 0 squared slates. v runs down the slope.
fn tiles(seed: u32, nx: i32, ny: i32, round: f32) -> Tex {
    let draw = |u: f32, v: f32| {
        let g = groups(u, v, 3, seed + 40);
        let (x, y) = (u * nx as f32, v * ny as f32);
        let lip = |k: i32| {
            // lower edge of the tile of row k above this spot
            let xx = x + 0.5 * (k.rem_euclid(2)) as f32 + 0.10 * (r1(0, k.rem_euclid(ny), seed) - 0.5);
            let c = (xx.floor() as i32).rem_euclid(nx);
            let f = xx - xx.floor();
            let j = r1(c, k.rem_euclid(ny), seed + 1) - 0.5;
            let t = (2.0 * f - 1.0 + 0.25 * j).abs();
            let e = k as f32 + 1.12 + 0.22 * j - mix(0.10 * t.powi(6), 0.42 * t * t, round);
            (e, c, f, t)
        };
        let k0 = y.floor() as i32;
        let mut above = -9.0f32;
        for k in k0 - 1..=k0 + 1 {
            let (e, c, f, t) = lip(k);
            if y > e { above = e; continue; }
            let id = r1(c, k.rem_euclid(ny), seed + 2);
            let odd = if id > 0.90 { 0.36 } else if id < 0.16 { -0.50 } else { (id - 0.5) * 0.42 };
            let cast = 1.0 - smooth(0.02, 0.34, y - above);
            let edge = 1.0 - smooth(0.03, 0.15, e - y);
            let seam = smooth(0.80, 1.0, t);
            let mut val = odd * (0.45 + 0.55 * g) - cast * (0.30 + 0.60 * g) + edge * 0.62 * g * (1.0 - seam) - seam * (0.18 + 0.40 * g) + (0.5 - f) * 0.16;
            val += 0.16 * fbm_tile(u * 2.0, v * 2.0, 2, seed + 9, 2);
            // chipped lips and lichen
            let li = smooth(0.12, 0.26, fbm_tile(u * 5.0, v * 5.0, 3, seed + 31, 5));
            val -= 0.5 * smooth(0.10, 0.30, fbm_tile(u * 18.0, v * 18.0, 2, seed + 32, 18)) * edge;
            let mut c3 = lerp3(tone(val), tint(tone(val * 0.6 + 0.10), [0.80, 1.06, 0.92]), li * 0.75);
            // hue slips from tile to tile
            let hue = r1(c, k.rem_euclid(ny), seed + 3) - 0.5;
            c3 = tint(c3, [1.0 + 0.14 * hue, 1.0, 1.0 - 0.16 * hue]);
            return Px { c: c3, h: 0.45 + 0.35 * edge - 0.4 * cast - 0.2 * seam, dir: PI * 0.5 + (f - 0.5) * 0.7, key: 0.25 + 0.75 * g };
        }
        Px { c: [0.5; 3], h: 0.1, dir: 0.0, key: 0.2 }
    };
    pack(paint(N, seed, &[22.0, 10.0, 5.0, 2.6], 1.7, 0.09, draw), N)
}
fn planks(seed: u32, boards: i32) -> Tex {
    let draw = |u: f32, v: f32| {
        let x = u * boards as f32 + 0.10 * fbm_tile(u * 2.0, v * 2.0, 1, seed + 4, 2);
        let c = (x.floor() as i32).rem_euclid(boards);
        let f = x - x.floor();
        let id = r1(c, 1, seed);
        let g = groups(u, v, 2, seed + 41);
        // a board ends somewhere along its run
        let cut = (v - r1(c, 2, seed)).rem_euclid(1.0);
        let end = 1.0 - smooth(0.0, 0.012, cut.min(1.0 - cut));
        let grain = fbm_tile(u * boards as f32 * 3.0, v * 2.0 + 0.0, 2, seed + 5 + c as u32, boards * 3);
        let ring = ((f * 5.0 + 1.6 * fbm_tile(u * boards as f32, v * 3.0, 2, seed + 7, 3.max(boards)) + id * 9.0) * PI).sin();
        let seam = 1.0 - smooth(0.0, 0.085, f.min(1.0 - f));
        let lit = smooth(0.09, 0.14, f) * (1.0 - smooth(0.14, 0.26, f));
        let val = (id - 0.5) * 0.55 + 0.75 * grain - 0.24 * smooth(0.55, 0.95, ring) * g - seam * 0.95 + lit * 0.42 * g - end * 0.8 + 0.12 * smooth(0.0, 0.2, cut) * 0.5;
        Px { c: tint(tone(val), [1.0 + 0.06 * (id - 0.5), 1.0, 1.0 - 0.08 * (id - 0.5)]), h: 0.55 - 0.5 * seam + 0.25 * grain, dir: PI * 0.5 + 0.25 * grain, key: 0.4 + 0.6 * g.max(seam) }
    };
    pack(paint(N, seed, &[20.0, 9.0, 4.5, 2.6], 3.6, 0.11, draw), N)
}
/// One balk of timber across u, grain along v, edges worn light.
fn beam(seed: u32) -> Tex {
    let draw = |u: f32, v: f32| {
        let g = groups(u, v, 2, seed + 42);
        let w = u + 0.035 * fbm_tile(u * 2.0, v * 3.0, 2, seed, 1.max(2));
        let grain = fbm_tile(u * 9.0, v * 2.0, 2, seed + 2, 9);
        let e = w.min(1.0 - w);
        let worn = (1.0 - smooth(0.02, 0.12, e)) * smooth(-0.15, 0.15, fbm_tile(u * 2.0, v * 5.0, 2, seed + 3, 5));
        let crack = (1.0 - smooth(0.012, 0.05, fbm_tile(u * 5.0, v * 1.0, 2, seed + 6, 5).abs())) * smooth(0.02, 0.22, fbm_tile(u * 3.0, v * 3.0, 2, seed + 8, 3));
        let val = 0.95 * grain + worn * 0.95 - crack * 0.80 + 0.30 * smooth(0.10, 0.16, grain) * g - 0.05;
        Px { c: tone(val), h: 0.5 + 0.4 * worn - 0.4 * crack, dir: PI * 0.5 + 0.3 * grain, key: 0.35 + 0.65 * g.max(worn).max(crack) }
    };
    pack(paint(N, seed, &[24.0, 11.0, 5.5, 3.0], 4.2, 0.10, draw), N)
}
/// Rubble in rough courses, rounded and uneven. `calm` buries part of it under old mortar.
fn stones(seed: u32, rows: i32, wide: f32, calm: f32) -> Tex {
    let heights: Vec<f32> = { let mut g = Rng::new(seed); let h: Vec<f32> = (0..rows).map(|_| g.range(0.7, 1.3)).collect(); let s: f32 = h.iter().sum(); let mut a = 0.0; let mut o = vec![0.0]; for q in h { a += q / s; o.push(a); } o };
    let draw = |u: f32, v: f32| {
        let (wu, wv) = (u + 0.016 * fbm_tile(u * 5.0, v * 5.0, 2, seed + 11, 5) * 1.6, v + 0.016 * fbm_tile(u * 5.0, v * 5.0, 2, seed + 12, 5) * 1.4);
        let y = wv.rem_euclid(1.0);
        let k = (0..rows as usize).find(|k| y < heights[k + 1]).unwrap_or(rows as usize - 1);
        let (y0, y1) = (heights[k], heights[k + 1]);
        let n = (1.0 / ((y1 - y0) * wide)).round().max(2.0) as i32;
        let shift = r1(k as i32, 7, seed);
        let x = (wu + shift).rem_euclid(1.0) * n as f32;
        let c = x.floor() as i32;
        // joints wander sideways
        let j = |c: i32| (r1(c.rem_euclid(n), k as i32, seed + 5) - 0.5) * 0.42;
        let (mut a, mut b, mut id) = (c as f32 + j(c), c as f32 + 1.0 + j(c + 1), c);
        if x < a { b = a; a = c as f32 - 1.0 + j(c - 1); id = c - 1; } else if x > b { a = b; b = c as f32 + 2.0 + j(c + 2); id = c + 1; }
        let id = id.rem_euclid(n);
        let (hw, hh) = ((b - a) / n as f32 * 0.5, (y1 - y0) * 0.5);
        let (px, py) = ((x - (a + b) * 0.5) / n as f32, y - (y0 + y1) * 0.5);
        // distance to a rounded box
        let r = hw.min(hh) * (0.16 + 0.22 * r1(id, k as i32, seed + 8));
        let gap = 0.0075;
        let (qx, qy) = (px.abs() - hw + r + gap, py.abs() - hh + r + gap);
        let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
        let g = mix(groups(u, v, 3, seed + 43), 1.0, 1.0 - calm);
        let t = r1(id, k as i32, seed + 6);
        let inside = 1.0 - smooth(-0.004, 0.003, d);
        let rim = smooth(-0.013, -0.004, d) * inside;
        // chipped arrises, hairline cracks, pitting
        let chip = smooth(-0.022, -0.006, d + 0.030 * fbm_tile(u * 14.0, v * 14.0, 2, seed + 18, 14)) * inside * smooth(0.05, 0.22, fbm_tile(u * 9.0, v * 9.0, 2, seed + 19, 9));
        let crack = (1.0 - smooth(0.006, 0.030, fbm_tile(u * 6.0, v * 6.0, 3, seed + 20, 6).abs())) * smooth(0.60, 0.85, t) * inside;
        let pit = smooth(0.22, 0.34, fbm_tile(u * 24.0, v * 24.0, 2, seed + 21, 24)) * inside;
        let (nx, ny) = (px / hw, py / hh);
        // light from above left on every rounded stone
        let light = (-ny * 0.75 - nx * 0.45).clamp(-1.0, 1.0);
        let face = (t - 0.5) * 0.58 + rim * light * 0.62 + 0.06 * light + 0.42 * fbm_tile(u * 6.0, v * 6.0, 3, seed + 14, 6) - 0.42 * chip - 0.62 * crack - 0.26 * pit - 0.05;
        let mortar = -0.80 + 0.25 * fbm_tile(u * 8.0, v * 8.0, 2, seed + 15, 8);
        let val = mix(mix(face, mortar, 1.0 - inside), 0.10 + 0.18 * fbm_tile(u * 4.0, v * 4.0, 2, seed + 16, 4) + 0.35 * mix(mortar, face, inside), (1.0 - g) * 0.45);
        let hue = r1(id, k as i32, seed + 7) - 0.5;
        Px { c: tint(tone(val), [1.0 + 0.10 * hue, 1.0 + 0.02 * hue, 1.0 - 0.14 * hue]), h: 0.30 + 0.45 * inside * (0.6 + 0.4 * light), dir: if rim > 0.4 { ny.atan2(nx) + PI * 0.5 } else { 0.25 + 1.1 * (t - 0.5) }, key: 0.25 + 0.75 * g }
    };
    pack(paint(N, seed, &[22.0, 10.0, 5.0, 2.6], 1.7, 0.09, draw), N)
}
fn plaster(seed: u32) -> Tex {
    let draw = |u: f32, v: f32| {
        let a = fbm_tile(u * 3.0, v * 3.0, 3, seed, 3);
        let b = fbm_tile(u * 7.0, v * 4.0, 2, seed + 3, 7.min(28));
        // three quiet values, hard borders between them
        let mut val = 0.02 + 0.24 * smooth(0.10, 0.14, a) - 0.24 * smooth(0.13, 0.17, -a) + 0.10 * b;
        let streak = smooth(0.18, 0.40, fbm_tile(u * 16.0, v * 2.0, 2, seed + 5, 16));
        val -= streak * 0.26;
        // a few cracks
        let k = fbm_tile(u * 4.0, v * 4.0, 3, seed + 8, 4).abs();
        let crack = (1.0 - smooth(0.004, 0.014, k)) * smooth(0.0, 0.14, fbm_tile(u * 2.0, v * 2.0, 2, seed + 9, 2));
        val -= crack * 0.55;
        // coat fallen off: a lit lip and the darker wall below
        let hole = fbm_tile(u * 3.0, v * 3.0, 3, seed + 21, 3) - 0.40;
        let bare = smooth(0.0, 0.012, hole);
        let lip = smooth(-0.03, -0.004, hole) * (1.0 - bare);
        let c = lerp3(tone(val + lip * 0.3), { let (x, y) = (u * 9.0 + 0.5 * ((v * 18.0).floor() as i32 % 2) as f32, v * 18.0); let (fx, fy) = (x - x.floor(), y - y.floor()); let j = 1.0 - smooth(0.05, 0.16, fx.min(1.0 - fx).min((fy.min(1.0 - fy)) * 0.55)); tint(tone(-0.42 + 0.5 * (r1((x.floor() as i32).rem_euclid(9), y.floor() as i32, seed) - 0.5) - 0.45 * j), [1.06, 0.88, 0.76]) }, bare);
        Px { c, h: 0.5 + 0.35 * a - 0.4 * bare, dir: 1.05 + 1.3 * a, key: 0.25 + 0.75 * (crack + bare + lip).min(1.0) }
    };
    pack(paint(N, seed, &[34.0, 17.0, 8.0, 3.6], 2.1, 0.10, draw), N)
}
fn bark(seed: u32) -> Tex {
    let draw = |u: f32, v: f32| {
        let w = u + 0.05 * fbm_tile(u * 2.0, v * 3.0, 2, seed + 1, 1.max(2)) + 0.03 * (v * TAU * 2.0).sin() * 0.6;
        let rib = fbm_tile(w * 7.0, v * 2.0, 3, seed + 2, 7);
        let ridge = 1.0 - (rib * 3.4).abs().min(1.0);
        let g = groups(u, v, 2, seed + 44);
        let plate = smooth(0.0, 0.25, rib);
        let val = 0.36 * plate - 0.95 * smooth(0.62, 0.95, ridge) * (0.45 + 0.55 * g) + 0.45 * smooth(0.30, 0.55, ridge) * (1.0 - smooth(0.55, 0.68, ridge)) * g + 0.18 * fbm_tile(u * 3.0, v * 3.0, 2, seed + 6, 3);
        Px { c: tone(val), h: 0.6 - 0.55 * ridge * ridge + 0.2 * plate, dir: PI * 0.5 + 0.9 * fbm_tile(w * 3.0, v * 2.0, 2, seed + 3, 3), key: 0.3 + 0.7 * g }
    };
    pack(paint(N, seed, &[24.0, 11.0, 5.5, 3.0], 3.2, 0.11, draw), N)
}
/// Broken stone: planes in three values, laid with a flat brush, and a few dark clefts.
fn rock(seed: u32) -> Tex {
    let draw = |u: f32, v: f32| {
        // broad planes of colour, faint tilted beds, and only two or three long cracks that fade out
        let (a, b) = (0.34 * fbm_tile(u * 3.0, v * 3.0, 3, seed + 1, 3), 0.34 * fbm_tile(u * 3.0, v * 3.0, 3, seed + 2, 3));
        let (_, _, id) = worley(u * 3.0 + a, v * 3.0 + b, seed, 3);
        let (_, _, id2) = worley(u * 8.0 + a * 2.0, v * 8.0 + b * 2.0, seed + 5, 8);
        let g = groups(u, v, 2, seed + 45);
        let step = ((id * 3.0).floor() - 1.0) * 0.20;
        let bed = fbm_tile(u * 2.0, v * 8.0 + u * 2.0, 3, seed + 7, 2);
        let way = fbm_tile(u * 2.0, v * 2.0, 4, seed + 11, 2);
        let here = smooth(0.02, 0.22, fbm_tile(u * 2.0, v * 2.0, 2, seed + 12, 2));
        let cleft = (1.0 - smooth(0.004, 0.022, way.abs())) * here;
        let lip = smooth(0.018, 0.030, way) * (1.0 - smooth(0.04, 0.075, way)) * here;
        let val = step + (id2 - 0.5) * 0.20 * g + 0.30 * bed - cleft * 0.80 + lip * 0.30;
        Px { c: tone(val), h: 0.5 + step * 0.6 + 0.2 * bed - 0.4 * cleft, dir: id * 2.4 - 0.6, key: 0.3 + 0.7 * g.max(cleft) }
    };
    pack(paint(N, seed, &[30.0, 14.0, 7.0, 3.5], 2.2, 0.10, draw), N)
}
/// A whole window: lead lozenges, sky sliding over them, shade under the lintel.
fn glass(seed: u32) -> Tex {
    let draw = |u: f32, v: f32| {
        let (a, b) = ((u * 4.0 + v * 6.0) * 0.5 * 1.0, (u * 4.0 - v * 6.0) * 0.5);
        let (fa, fb) = (a - a.floor(), b - b.floor());
        let lead = 1.0 - smooth(0.05, 0.10, fa.min(1.0 - fa).min(fb).min(1.0 - fb));
        let id = r1(a.floor() as i32, b.floor() as i32, seed);
        let sky = smooth(0.0, 0.05, (u * 0.8 + (1.0 - v) * 0.9 - 0.75 + 0.12 * (id - 0.5)).abs() - 0.0);
        let glint = 1.0 - sky.min(1.0);
        let up = 1.0 - smooth(0.0, 0.22, v);
        let val = (id - 0.5) * 0.55 + glint * 0.0 + 0.55 * smooth(0.55, 0.62, u + (1.0 - v) * 0.8 - 0.3 + 0.2 * (id - 0.5)) * smooth(1.05, 0.95, u + (1.0 - v) * 0.8) - up * 0.55;
        let c = lerp3(tint(tone(val), [0.92, 1.0, 1.06]), [0.34, 0.32, 0.34], lead * 0.9);
        Px { c, h: 0.4, dir: 0.9, key: 0.9 }
    };
    pack(paint(N, seed, &[20.0, 9.0, 4.0], 1.5, 0.08, draw), N)
}
/// Broad folds and dry-brushed weave.
fn cloth(seed: u32) -> Tex {
    let draw = |u: f32, v: f32| {
        let f = fbm_tile(u * 4.0, v * 1.0, 3, seed, 4);
        let val = 0.7 * f + 0.30 * fbm_tile(u * 8.0, v * 6.0, 2, seed + 4, 8) - 0.30 * smooth(0.10, 0.14, -f) + 0.26 * smooth(0.10, 0.14, f);
        Px { c: tone(val), h: 0.5 + 0.5 * f, dir: PI * 0.5 + 0.5 * f, key: 0.5 }
    };
    pack(paint(N, seed, &[30.0, 14.0, 7.0, 4.0], 3.0, 0.09, draw), N)
}
fn straw(seed: u32) -> Tex {
    let draw = |u: f32, v: f32| {
        // bundles in courses, combed downwards
        let y = v * 4.0 + 0.75 * fbm_tile(u * 5.0, v * 5.0, 3, seed + 3, 5);
        let f = y - y.floor();
        let fine = fbm_tile(u * 26.0, v * 3.0, 2, seed + 1, 26);
        let g = groups(u, v, 3, seed + 46);
        let val = 0.55 * fine * (0.5 + 0.5 * g) - (1.0 - smooth(0.0, 0.26, f)) * 0.62 * (0.25 + 0.75 * g) + 0.30 * smooth(0.72, 0.95, f) * g - 0.45 * smooth(0.10, 0.28, fbm_tile(u * 4.0, v * 4.0, 3, seed + 9, 4)) + 0.18 * fbm_tile(u * 3.0, v * 3.0, 2, seed + 7, 3);
        Px { c: tone(val), h: 0.3 + 0.5 * f, dir: PI * 0.5 + 0.35 * fine, key: 0.35 + 0.65 * g }
    };
    pack(paint(N, seed, &[20.0, 9.0, 4.5, 2.8], 3.4, 0.10, draw), N)
}

/// A spray of leaves or flowers: each leaf is one loaded stroke, light on top of dark. Alpha cuts it out.
/// kind 0 ivy, 1 round leaves, 2 blossoms, 3 long blades
fn spray(seed: u32, kind: u32) -> Tex {
    let n = N;
    let mut px = vec![0u8; n * n * 4];
    let mut g = Rng::new(seed);
    let nf = n as f32;
    let count = [120, 170, 34, 64][kind as usize];
    for k in 0..count {
        let t = k as f32 / count as f32;
        let a = g.f() * TAU;
        let rad = nf * 0.40 * g.f().sqrt() * (0.86 + 0.14 * (3.0 * a + seed as f32).sin());
        let (cx, cy) = (nf * 0.5 + a.cos() * rad, nf * 0.5 + a.sin() * rad);
        let len = nf * match kind { 0 => g.range(0.050, 0.078), 1 => g.range(0.034, 0.058), 2 => g.range(0.030, 0.052), _ => g.range(0.10, 0.17) };
        // leaves hang: tips look down and outward
        let dir = match kind { 0 => PI * 0.5 + g.s() * 0.7, 3 => a, _ => g.f() * TAU };
        let (s, c) = dir.sin_cos();
        // later leaves lie on top and catch the light
        let val = -0.75 + 1.35 * t + g.s() * 0.22 + 0.35 * (0.5 - cy / nf);
        let col = tone(val);
        let hue = g.s() * 0.10;
        let r = (len * 1.3) as i32 + 1;
        for j in -r..=r { for i in -r..=r {
            let (x, y) = (cx as i32 + i, cy as i32 + j);
            if x < 2 || y < 2 || x >= n as i32 - 2 || y >= n as i32 - 2 { continue; }
            let (u, v) = ((i as f32 * c + j as f32 * s) / len, (-i as f32 * s + j as f32 * c) / len);
            let q = u.hypot(v);
            let an = v.atan2(u);
            let (inside, vein) = match kind {
                // three soft lobes, no sharp corners
                0 => { let e = 0.62 + 0.26 * (an * 3.0).cos() + 0.10 * an.cos() + 0.03 * (an * 7.0).sin(); (q < e, v.abs() < 0.035 && u > -0.4 && u < 0.6) }
                1 => { let e = 0.62 * (1.0 - u * u).max(0.0).powf(0.6); (v.abs() < e, v.abs() < 0.04 && u.abs() < 0.7) }
                2 => { let e = 0.70 + 0.24 * (an * 5.0).cos().abs(); (q < e, q < 0.22) }
                _ => { let e = 0.13 * (1.0 - u * u).max(0.0).powf(0.7); (v.abs() < e, v.abs() < 0.018) }
            };
            if !inside { continue; }
            // half the leaf turns from the light
            let half = if v > 0.02 { 0.90 } else { 1.10 };
            let m = if kind == 2 && vein { [1.15, 0.95, 0.35] } else { let k = half * if vein { 1.16 } else { 1.0 }; [col[0] * k * (1.0 + hue), col[1] * k, col[2] * k * (1.0 - hue)] };
            let o = (y as usize * n + x as usize) * 4;
            for e in 0..3 { px[o + e] = (m[e] * 0.5 * 255.0).clamp(0.0, 255.0) as u8; }
            px[o + 3] = 255;
        } }
    }
    // colour runs out under the empty part so that far mipmaps keep the hue
    let (mut sum, mut cnt) = ([0u64; 3], 0u64);
    for p in px.chunks(4) { if p[3] > 0 { for e in 0..3 { sum[e] += p[e] as u64; } cnt += 1; } }
    for p in px.chunks_mut(4) { if p[3] == 0 { for e in 0..3 { p[e] = (sum[e] / cnt.max(1)) as u8; } } }
    Tex { w: n, h: n, px }
}

/// Carved stone as a trim sheet: four strips side by side, each repeating along v (see `reg_magia::STRIPS`).
/// 0..0.50 vine scroll in a frame, 0.50..0.72 plait, 0.72..0.86 egg and dart, 0.86..1 plain worn stone.
fn carving(seed: u32) -> Tex {
    let n = N;
    let nf = n as f32;
    let mut h = vec![0.0f32; n * n];
    // tapering round-backed stroke, wraps along v
    let mut cut = |a: [f32; 2], b: [f32; 2], w0: f32, w1: f32, top: f32, rib: f32| {
        let w = w0.max(w1) + 1.5 / nf;
        let (lo, hi) = ([a[0].min(b[0]) - w, a[1].min(b[1]) - w], [a[0].max(b[0]) + w, a[1].max(b[1]) + w]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).max(1e-9);
        for y in (lo[1] * nf) as i32 - 1..=(hi[1] * nf) as i32 + 1 { for x in ((lo[0] * nf) as i32).max(0)..=((hi[0] * nf) as i32).min(n as i32 - 1) {
            let p = [(x as f32 + 0.5) / nf - a[0], (y as f32 + 0.5) / nf - a[1]];
            let t = ((p[0] * d[0] + p[1] * d[1]) / l).clamp(0.0, 1.0);
            let q = (p[0] - d[0] * t).hypot(p[1] - d[1] * t) / mix(w0, w1, t).max(1e-4);
            if q < 1.0 {
                let v = top * (1.0 - q * q).sqrt() * (1.0 - rib * (1.0 - smooth(0.10, 0.34, q)));
                let o = &mut h[y.rem_euclid(n as i32) as usize * n + x as usize];
                *o = o.max(v);
            }
        } }
    };
    let mut line = |p: &[[f32; 2]], w0: f32, w1: f32, top: f32, rib: f32| { let k = p.len() - 1; for i in 0..k { cut(p[i], p[i + 1], mix(w0, w1, i as f32 / k as f32), mix(w0, w1, (i + 1) as f32 / k as f32), top, rib); } };
    // stem and its scrolls
    let stem = |v: f32| [0.25 + 0.135 * (v * TAU * 2.0).sin(), v];
    line(&(0..=64).map(|k| stem(k as f32 / 64.0)).collect::<Vec<_>>(), 0.0135, 0.0135, 0.80, 0.35);
    for i in 0..4 {
        let s = if i % 2 == 0 { 1.0f32 } else { -1.0 };
        let c = [0.25 - s * 0.055, 0.125 + 0.25 * i as f32];
        let at = |t: f32| { let a = -1.15 - 8.6 * t; let r = mix(0.128, 0.026, t.powf(0.8)); [c[0] + s * a.cos() * r, c[1] + a.sin() * r] };
        line(&(0..=40).map(|k| at(k as f32 / 40.0)).collect::<Vec<_>>(), 0.013, 0.007, 0.85, 0.35);
        // flower in the eye of the scroll
        for q in 0..6 { let a = q as f32 / 6.0 * TAU + 0.3; line(&[c, [c[0] + a.cos() * 0.027, c[1] + a.sin() * 0.027]], 0.011, 0.007, 1.0, 0.4); }
        line(&[c, [c[0] + 0.001, c[1]]], 0.008, 0.008, 1.15, 0.0);
        // acanthus lobes thrown off the outer side
        for q in 0..9 {
            let t = 0.02 + q as f32 * 0.066;
            let (p, e) = (at(t), at(t + 0.02));
            let d = [e[0] - p[0], e[1] - p[1]];
            let l = d[0].hypot(d[1]).max(1e-6);
            let d = [d[0] / l, d[1] / l];
            let o = [p[0] - c[0], p[1] - c[1]];
            let ol = o[0].hypot(o[1]).max(1e-6);
            let o = [o[0] / ol, o[1] / ol];
            let len = 0.052 * (1.0 - 0.45 * t) * if q % 2 == 0 { 1.0 } else { 0.7 };
            let mid = [p[0] + (o[0] * 0.6 + d[0] * 0.5) * len * 0.6, p[1] + (o[1] * 0.6 + d[1] * 0.5) * len * 0.6];
            let tip = [p[0] + (o[0] * 0.55 + d[0] * 1.0) * len, p[1] + (o[1] * 0.55 + d[1] * 1.0) * len];
            line(&[p, mid, tip], 0.0135, 0.003, 0.70, 0.45);
        }
        // leaf that fills the corner behind the stem
        let v0 = c[1];
        let b = stem(v0);
        for q in -2..=2 { let a = q as f32 * 0.42; line(&[b, [b[0] + s * a.cos() * 0.045, b[1] + a.sin() * 0.075]], 0.013, 0.003, 0.62, 0.45); }
    }
    // three-strand plait
    for y in 0..n { for x in (0.50 * nf) as usize..(0.72 * nf) as usize {
        let (u, v) = ((x as f32 + 0.5) / nf - 0.61, (y as f32 + 0.5) / nf);
        for k in 0..3 {
            let a = v * TAU * 4.0 + k as f32 * TAU / 3.0;
            let slope = 0.056 * a.cos() * TAU * 4.0;
            let q = (u - 0.056 * a.sin()).abs() / (1.0 + slope * slope).sqrt() / 0.021;
            if q < 1.0 {
                let e = (1.0 - q * q).sqrt() * (1.0 - 0.45 * (1.0 - smooth(0.06, 0.22, (q - 0.45).abs()))) * (0.62 + 0.38 * (2.0 * a).sin());
                h[y * n + x] = h[y * n + x].max(e);
            }
        }
        if u.abs() < 0.006 { let f = (v * 12.0).fract() - 0.5; let q = (u / 0.010).hypot(f * 1.6); if q < 1.0 { h[y * n + x] = h[y * n + x].max(0.4 * (1.0 - q)); } }
    } }
    // egg and dart
    for y in 0..n { for x in (0.72 * nf) as usize..(0.86 * nf) as usize {
        let (u, v) = ((x as f32 + 0.5) / nf - 0.79, (y as f32 + 0.5) / nf);
        let d = ((v * 8.0).fract() - 0.5) / 8.0;
        let q = ((u + 0.006) / 0.040).hypot(d / 0.031);
        let e = if q < 1.0 { 1.05 * (1.0 - q * q * 0.8).sqrt() } else if q > 1.22 && q < 1.62 { 0.72 * (1.0 - ((q - 1.42) / 0.20).powi(2)).max(0.0).sqrt() } else { 0.0 };
        let t = d.abs() - 0.0625;
        let dart = 0.7 * (1.0 - (t.abs() / (0.004 + 0.007 * smooth(-0.05, 0.045, u))).min(1.0));
        h[y * n + x] = h[y * n + x].max(e).max(dart);
    } }
    // frames between the strips, and the plain one
    for y in 0..n { for x in 0..n {
        let u = (x as f32 + 0.5) / nf;
        for (a, b, t) in [(0.004f32, 0.030f32, 1.0f32), (0.034, 0.046, 0.7), (0.454, 0.466, 0.7), (0.470, 0.496, 1.0), (0.503, 0.520, 0.9), (0.700, 0.717, 0.9), (0.722, 0.736, 0.9), (0.844, 0.857, 0.9)] {
            let q = ((u - (a + b) * 0.5) / (b - a) * 2.0).abs();
            if q < 1.0 { h[y * n + x] = h[y * n + x].max(t * (1.0 - q * q * q * q * 0.6)); }
        }
        if u > 0.862 { h[y * n + x] = 0.92; }
    } }
    // the weather took part of it
    for y in 0..n { for x in 0..n {
        let (u, v) = ((x as f32 + 0.5) / nf, (y as f32 + 0.5) / nf);
        let gone = smooth(0.12, 0.34, fbm_tile(u * 4.0, v * 4.0, 3, seed + 1, 4));
        let chip = smooth(0.20, 0.32, fbm_tile(u * 15.0, v * 15.0, 2, seed + 2, 15));
        let o = &mut h[y * n + x];
        *o = mix(*o, 0.30 + 0.25 * *o, gone * 0.75) - 0.32 * chip * *o;
    } }
    let soft = blur(&h.iter().map(|v| [*v; 4]).collect::<Vec<_>>(), n, 7);
    let near = blur(&h.iter().map(|v| [*v; 4]).collect::<Vec<_>>(), n, 1);
    let at = |x: usize, y: usize| near[(y % n) * n + x % n][0];
    let draw = |u: f32, v: f32| {
        let (x, y) = ((u * nf) as usize % n, (v * nf) as usize % n);
        let k = y * n + x;
        let (gx, gy) = (at(x + n - 2, y) - at(x + 2, y), at(x, y + n - 2) - at(x, y + 2));
        let lit = (-(gx * 0.45 + gy * 0.75) * 1.1).clamp(-0.6, 0.6);
        let hole = (soft[k][0] - near[k][0]).max(0.0);
        let val = -0.62 + 0.80 * near[k][0] - 1.1 * hole + lit * 0.75 + 0.22 * fbm_tile(u * 5.0, v * 5.0, 3, seed + 5, 5);
        Px { c: tint(tone(val), [1.0 + 0.05 * near[k][0], 1.0, 1.03 - 0.06 * near[k][0]]), h: 0.15 + 0.7 * near[k][0], dir: gy.atan2(gx) + PI * 0.5, key: 0.9 }
    };
    pack(paint(N, seed, &[14.0, 6.0, 3.0, 1.9], 1.9, 0.07, draw), N)
}

/// Painted once per run, by whoever asks first.
pub fn shared() -> &'static [Tex] {
    static ALL: std::sync::OnceLock<Vec<Tex>> = std::sync::OnceLock::new();
    ALL.get_or_init(layers)
}
/// All layers in shader order.
pub fn layers() -> Vec<Tex> {
    let f: Vec<fn() -> Tex> = vec![
        || tiles(5100, 10, 8, 1.0), || tiles(5200, 9, 10, 0.0), || straw(5300), || planks(5400, 8),
        || beam(5500), || stones(5600, 7, 1.75, 0.8), || plaster(5700), || stones(5800, 16, 2.6, 0.5),
        || bark(5900), || rock(6000), || glass(6100), || cloth(6200),
        || spray(6300, 0), || spray(6400, 1), || spray(6500, 2), || spray(6600, 3),
        || carving(6700),
    ];
    f.into_par_iter().map(|f| f()).collect()
}
