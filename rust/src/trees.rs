//! Tree species, hero trees, and the software rasteriser that bakes far impostors.
use crate::mesh::*;
use crate::noise::*;
use crate::textures::Tex;
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

/// Bark/wood and leaf cards are separate surfaces.
#[derive(Default, Clone)]
pub struct Tree { pub wood: Mesh, pub leaf: Mesh, pub needles: bool }

pub const SPECIES: usize = 5; // oak, spruce, cypress, wind-bent pine, bush
/// Height used to frame the impostor cell.
pub const FRAME: [f32; SPECIES] = [15.0, 19.0, 15.0, 13.0, 4.0];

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
        m.card(p, f, ln, size * rng.range(0.8, 1.25), rng.f() * TAU, mul(col, v), 0.4 + 0.6 * (p[1] / 14.0).clamp(0.0, 1.0));
    }
}

fn limb(m: &mut Mesh, a: V3, b: V3, r0: f32, r1: f32, bend: f32, seg: usize, col: C3, rng: &mut Rng) -> Vec<V3> {
    let l = dot(sub(b, a), sub(b, a)).sqrt();
    let off = [rng.s() * bend * l, rng.s() * bend * l * 0.5, rng.s() * bend * l];
    let pts: Vec<(V3, f32)> = (0..=seg)
        .map(|k| {
            let t = k as f32 / seg as f32;
            let p = add(lerp(a, b, t), mul(off, (t * PI).sin()));
            (p, mix(r0, r1, t.powf(0.8)))
        })
        .collect();
    m.tube(&pts, 7, col, 0.35, rng.u());
    pts.iter().map(|p| p.0).collect()
}

/// A tree and its middle distance version, which keeps the third of the cards ranked first. The shader
/// grows those and shrinks the rest on approach, so one turns into the other without a jump.
pub fn species(kind: usize) -> [Tree; 2] { pair(grow(kind)) }
pub fn pair(mut t: Tree) -> [Tree; 2] {
    let n = t.leaf.ctr.len() / 4;
    let rank = |k: usize| (k as f32 * 0.618034).fract();
    for k in 0..n * 4 { t.leaf.col[k][3] = rank(k / 4); }
    let mut far = Tree { wood: t.wood.clone(), leaf: Mesh::default(), needles: t.needles };
    for k in (0..n).filter(|k| rank(*k) < 0.33) {
        let b = far.leaf.pos.len() as u32;
        for v in k * 4..k * 4 + 4 {
            let l = &t.leaf;
            far.leaf.v(l.pos[v], l.nrm[v], l.uv[v], l.uv2[v], [0.; 3]);
            *far.leaf.col.last_mut().unwrap() = l.col[v];
            far.leaf.ctr.push(l.ctr[v]);
        }
        far.leaf.tri(b, b + 1, b + 2);
        far.leaf.tri(b, b + 2, b + 3);
    }
    [t, far]
}
fn grow(kind: usize) -> Tree {
    let mut t = Tree::default();
    let mut rng = Rng::new(kind as u32 * 13 + 5);
    let sz = 1.0f32;
    let n = |k: f32| k as usize;
    let bark = hex(0x6b5340);
    match kind {
        0 => {
            let g = hex(0x6c963f);
            limb(&mut t.wood, [0., -0.8, 0.], [0.3, 6.0, 0.2], 0.78, 0.44, 0.06, 5, bark, &mut rng);
            let blobs = [([0.2, 10.6, 0.], 3.3), ([2.9, 8.2, 0.8], 2.6), ([-2.8, 8.4, 0.6], 2.7), ([0.5, 8.0, 3.0], 2.6), ([-0.6, 8.3, -2.9], 2.7), ([2.0, 10.0, -1.9], 2.2), ([-1.8, 10.3, 1.9], 2.2)];
            for (c, r) in blobs {
                limb(&mut t.wood, [0.2, 4.6, 0.1], sub(c, [0., r * 0.4, 0.]), 0.26, 0.07, 0.15, 3, bark, &mut rng);
                canopy(&mut t.leaf, c, [r, r * 0.8, r], [0., 8.0, 0.], n(30.0), 2.5 * sz, g, &mut rng);
            }
        }
        1 => {
            t.needles = true;
            let g = hex(0x467a55);
            limb(&mut t.wood, [0., -0.8, 0.], [0., 17.0, 0.], 0.42, 0.05, 0.01, 4, bark, &mut rng);
            for k in 0..9 {
                let u = k as f32 / 8.0;
                // skirts start above a tall hat: one can walk beneath
                let y = 4.3 + 12.3 * u;
                let r = 3.7 * (1.0 - u).powf(0.85) + 0.35;
                let cnt = n(6.0 + 16.0 * (1.0 - u)).max(3);
                for i in 0..cnt {
                    let a = (i as f32 + rng.f() * 0.7) / cnt as f32 * TAU + k as f32;
                    let rr = r * rng.range(0.55, 0.95);
                    let p = [a.cos() * rr, y - rr * 0.32 + rng.s() * 0.4, a.sin() * rr];
                    let ln = norm([a.cos(), 0.55 + rng.s() * 0.25, a.sin()]);
                    let f = norm([a.cos() * 0.6, 0.9, a.sin() * 0.6]);
                    t.leaf.card(p, f, ln, (1.5 + r * 0.55) * sz, rng.f() * TAU, mul(g, rng.range(0.85, 1.1) * (0.6 + 0.5 * u)), 0.2 + 0.5 * u);
                }
            }
        }
        2 => {
            let g = hex(0x44703f);
            limb(&mut t.wood, [0., -0.8, 0.], [0., 9.0, 0.], 0.3, 0.1, 0.02, 3, bark, &mut rng);
            for k in 0..6 {
                let u = k as f32 / 5.0;
                let r = 1.55 * (1.0 - (u * 1.5 - 0.45).powi(2)).max(0.12).sqrt();
                canopy(&mut t.leaf, [0., 3.7 + 9.3 * u, 0.], [r, 1.7, r], [0., 2.6 + 9.0 * u, 0.], n(20.0), 1.8 * sz, g, &mut rng);
            }
        }
        3 => {
            let g = hex(0x5a8240);
            let p = limb(&mut t.wood, [0., -0.8, 0.], [2.4, 7.6, 0.6], 0.55, 0.28, 0.2, 7, bark, &mut rng);
            for (c, r) in [([3.0, 9.4, 0.8], 3.2), ([0.2, 8.4, 2.6], 2.3), ([5.6, 8.5, -0.6], 2.5), ([1.2, 9.0, -2.6], 2.4), ([-1.8, 7.3, -0.4], 1.9)] {
                limb(&mut t.wood, p[4], sub(c, [0., 0.4, 0.]), 0.22, 0.06, 0.2, 3, bark, &mut rng);
                canopy(&mut t.leaf, c, [r, r * 0.42, r], [1.6, 7.4, 0.], n(32.0), 2.2 * sz, g, &mut rng);
            }
        }
        _ => {
            let g = hex(0x688f42);
            for (c, r) in [([0., 0.9, 0.], 1.4), ([1.2, 0.7, 0.4], 1.0), ([-1.0, 0.7, -0.5], 1.1)] {
                canopy(&mut t.leaf, c, [r, r * 0.8, r], [0., 0.2, 0.], n(16.0), 1.4 * sz, g, &mut rng);
            }
        }
    }
    t
}

/// The ancient tree of the mirror lake: about 62 m tall, very wide crown.
pub fn ancient() -> Tree {
    let mut t = Tree::default();
    let mut rng = Rng::new(808);
    let bark = hex(0x7a5236);
    let g = hex(0x55803a);
    let pts: Vec<(V3, f32)> = (0..=12).map(|k| {
        let u = k as f32 / 12.0;
        ([1.8 * (u * 3.0).sin(), -3.0 + 26.0 * u, 0.8 * (u * 2.0).sin()], 3.3 + 7.5 * (1.0 - u).powf(5.0) - 0.6 * u)
    }).collect();
    t.wood.tube(&pts, 22, bark, 0.42, 5);
    for k in 0..11 {
        let a = k as f32 / 11.0 * TAU + rng.s() * 0.2;
        let foot = [a.cos() * 15.0, -1.2, a.sin() * 15.0];
        limb(&mut t.wood, [a.cos() * 2.6, 5.0, a.sin() * 2.6], foot, 1.5, 0.35, 0.12, 7, bark, &mut rng);
    }
    // clumps spread over a broad dome, each fed by its own limb
    let top = pts[11].0;
    let mut mains = vec![];
    for k in 0..9 {
        let a = k as f32 / 9.0 * TAU + rng.s() * 0.18;
        let end = [top[0] + a.cos() * 19.0, rng.range(28.0, 36.0), top[2] + a.sin() * 19.0];
        mains.push(limb(&mut t.wood, lerp(pts[9].0, top, rng.f()), end, 2.0, 0.75, 0.14, 8, bark, &mut rng));
    }
    mains.push(limb(&mut t.wood, top, [1.0, 42.0, 1.0], 1.9, 0.6, 0.1, 6, bark, &mut rng));
    let n = 84;
    for k in 0..n {
        let u = (k as f32 + 0.5) / n as f32;
        let a = k as f32 * 2.39996;
        let rr = u.sqrt();
        let wob = 1.0 + 0.10 * (a * 3.0).sin();
        let c = [a.cos() * 39.0 * rr * wob, 25.0 + 25.0 * (1.0 - rr * rr).powf(0.6) + rng.s() * 2.5 - if k % 3 == 0 { 7.0 * (1.0 - rr) } else { 0.0 }, a.sin() * 39.0 * rr * wob];
        let near = mains.iter().flat_map(|m| m[4..].iter()).min_by(|p, q| dot(sub(**p, c), sub(**p, c)).total_cmp(&dot(sub(**q, c), sub(**q, c)))).copied().unwrap();
        limb(&mut t.wood, near, sub(c, [0., 0.8, 0.]), 0.5, 0.09, 0.14, 4, bark, &mut rng);
        let r = rng.range(3.4, 5.6);
        canopy(&mut t.leaf, c, [r, r * 0.55, r], [0., 20.0, 0.], 54, 2.5, g, &mut rng);
    }
    t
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
pub fn arch_tree(seed: u32) -> Tree {
    let mut t = Tree::default();
    let mut rng = Rng::new(3000 + seed);
    let bark = hex(0x4a4034);
    let g = hex(0x4b8a45);
    let (pts, rise) = arch_path(seed, &mut rng);
    t.wood.tube(&pts, 14, bark, 0.5, seed);
    for k in [5usize, 8, 11, 14, 17, 19] {
        let p = pts[k].0;
        let e = add(p, [rng.s() * 13.0, rng.range(6.0, 13.0), rng.s() * 15.0]);
        let path = limb(&mut t.wood, p, e, 0.85, 0.2, 0.25, 7, bark, &mut rng);
        for q in [4usize, 6, 7] {
            let c = add(path[q], [rng.s() * 3.0, rng.range(0.0, 2.5), rng.s() * 3.0]);
            let r = rng.range(3.2, 5.2);
            canopy(&mut t.leaf, c, [r, r * 0.5, r], [0., rise * 0.6, 0.], 52, 1.9, g, &mut rng);
        }
    }
    t
}

pub const CELLPX: usize = if cfg!(feature = "nothreads") { 128 } else { 256 };
pub const YAWS: usize = 8;
pub const ELEV: [f32; 3] = [0.0, 0.625, 1.25];

/// Bakes yaw (columns) by species x elevation (rows).
/// First texture: rgb = view-space normal, a = coverage. Second: rgb = linear albedo * 1.4, a = card tone.
pub fn bake_impostors(leaf: &Tex, needle: &Tex) -> (Tex, Tex) {
    let (w, h) = (YAWS * CELLPX, SPECIES * ELEV.len() * CELLPX);
    let trees: Vec<Tree> = (0..SPECIES).map(|s| grow(s)).collect();
    let cells: Vec<(usize, usize, Vec<[u8; 8]>)> = (0..SPECIES * YAWS * ELEV.len())
        .into_par_iter()
        .map(|c| {
            let (col, row) = (c % YAWS, c / YAWS);
            let sp = row / ELEV.len();
            let t = &trees[sp];
            (col, row, raster(t, if t.needles { needle } else { leaf }, FRAME[sp], col as f32 / YAWS as f32 * TAU, ELEV[row % ELEV.len()]))
        })
        .collect();
    let (mut a, mut b) = (vec![0u8; w * h * 4], vec![0u8; w * h * 4]);
    for (col, row, px) in cells {
        for (k, p) in px.iter().enumerate() {
            let o = ((row * CELLPX + k / CELLPX) * w + col * CELLPX + k % CELLPX) * 4;
            a[o..o + 4].copy_from_slice(&p[0..4]);
            b[o..o + 4].copy_from_slice(&p[4..8]);
        }
    }
    (Tex { w, h, px: a }, Tex { w, h, px: b })
}

fn raster(t: &Tree, tex: &Tex, frame: f32, yaw: f32, el: f32) -> Vec<[u8; 8]> {
    let n = CELLPX;
    let mut z = vec![-1e9f32; n * n];
    let mut out = vec![[128u8, 128, 255, 0, 60, 90, 50, 128]; n * n];
    let (sy, cy) = yaw.sin_cos();
    let (se, ce) = el.sin_cos();
    // rotate by yaw, then pitch the camera down by el around the frame centre
    let mid = frame * 0.5;
    let rot = |p: V3| {
        let (x, zz) = (p[0] * cy - p[2] * sy, p[0] * sy + p[2] * cy);
        [x, p[1] * ce - zz * se, p[1] * se + zz * ce]
    };
    let half = frame * 0.56;
    for (m, leafy) in [(&t.wood, false), (&t.leaf, true)] {
        for tri in m.idx.chunks(3) {
            let k = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            let v = k.map(|i| rot(sub(m.pos[i], [0., mid, 0.])));
            let s = v.map(|p| [(p[0] / half * 0.5 + 0.5) * n as f32, (0.5 - p[1] / half * 0.5) * n as f32]);
            let area = (s[1][0] - s[0][0]) * (s[2][1] - s[0][1]) - (s[1][1] - s[0][1]) * (s[2][0] - s[0][0]);
            if area.abs() < 1e-4 { continue; }
            let mm = |i: usize| (s.iter().map(|p| p[i]).fold(1e9f32, f32::min).max(0.0) as usize, (s.iter().map(|p| p[i]).fold(-1e9f32, f32::max).ceil().max(0.0) as usize).min(n - 1));
            let ((x0, x1), (y0, y1)) = (mm(0), mm(1));
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let p = [x as f32 + 0.5, y as f32 + 0.5];
                    let e = |a: [f32; 2], b: [f32; 2]| ((b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])) / area;
                    let (w0, w1, w2) = (e(s[1], s[2]), e(s[2], s[0]), e(s[0], s[1]));
                    if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 { continue; }
                    let depth = v[0][2] * w0 + v[1][2] * w1 + v[2][2] * w2;
                    let o = y * n + x;
                    if depth <= z[o] { continue; }
                    let mut tone = 128;
                    if leafy {
                        let u = m.uv[k[0]][0] * w0 + m.uv[k[1]][0] * w1 + m.uv[k[2]][0] * w2;
                        let vv = m.uv[k[0]][1] * w0 + m.uv[k[1]][1] * w1 + m.uv[k[2]][1] * w2;
                        let q = ((vv * tex.h as f32) as usize).min(tex.h - 1) * tex.w + ((u * tex.w as f32) as usize).min(tex.w - 1);
                        if tex.px[q * 4 + 3] < 128 { continue; }
                        tone = tex.px[q * 4];
                    }
                    z[o] = depth;
                    let nn = norm(rot(add(add(mul(m.nrm[k[0]], w0), mul(m.nrm[k[1]], w1)), mul(m.nrm[k[2]], w2))));
                    let c = m.col[k[0]];
                    let f = |v: f32| ((v * 0.5 + 0.5) * 255.0) as u8;
                    let g = |v: f32| ((v * 1.4).clamp(0.0, 1.0) * 255.0) as u8;
                    out[o] = [f(nn[0]), f(nn[1]), f(nn[2]), 255, g(c[0]), g(c[1]), g(c[2]), tone];
                }
            }
        }
    }
    out
}
