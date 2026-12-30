//! Tree species, hero trees, and the software rasteriser that bakes far impostors.
use crate::mesh::*;
use crate::reg_floresta::common;
use crate::textures::Tex;
use rayon::prelude::*;
use std::f32::consts::TAU;

/// Bark/wood and leaf cards are separate surfaces.
#[derive(Default, Clone)]
pub struct Tree { pub wood: Mesh, pub leaf: Mesh, pub needles: bool }

pub const SPECIES: usize = 5; // oak, spruce, cypress, wind-bent pine, bush
/// Height used to frame the impostor cell.
pub const FRAME: [f32; SPECIES] = [15.0, 19.0, 15.0, 13.0, 4.0];

/// A tree and its middle distance version, which keeps the third of the cards ranked first. The shader
/// grows those and shrinks the rest on approach, so one turns into the other without a jump.
pub fn species(kind: usize) -> [Tree; 2] {
    let mut p = pair(common(kind, 0));
    p[1].wood = common(kind, 1).wood;
    p
}
pub fn pair(mut t: Tree) -> [Tree; 2] {
    use crate::reg_floresta::RIM;
    let n = t.leaf.ctr.len() / RIM;
    let rank = |k: usize| (k as f32 * 0.618034).fract();
    for k in 0..n * RIM { t.leaf.col[k][3] = rank(k / RIM); }
    let mut far = Tree { wood: t.wood.clone(), leaf: Mesh::default(), needles: t.needles };
    for k in (0..n).filter(|k| rank(*k) < 0.33) {
        let b = far.leaf.pos.len() as u32;
        for v in k * RIM..(k + 1) * RIM {
            let l = &t.leaf;
            far.leaf.v(l.pos[v], l.nrm[v], l.uv[v], l.uv2[v], [0.; 3]);
            *far.leaf.col.last_mut().unwrap() = l.col[v];
            far.leaf.ctr.push(l.ctr[v]);
        }
        for q in 1..RIM as u32 - 1 { far.leaf.tri(b, b + q, b + q + 1); }
    }
    [t, far]
}
pub const CELLPX: usize = if cfg!(feature = "nothreads") { 128 } else { 256 };
pub const YAWS: usize = 8;
pub const ELEV: [f32; 3] = [0.0, 0.625, 1.25];

/// Bakes yaw (columns) by species x elevation (rows).
/// First texture: rgb = view-space normal, a = coverage. Second: rgb = linear albedo * 1.4, a = card tone.
pub fn bake_impostors(leaf: &Tex, needle: &Tex) -> (Tex, Tex) {
    let (w, h) = (YAWS * CELLPX, SPECIES * ELEV.len() * CELLPX);
    let trees: Vec<Tree> = (0..SPECIES).map(|s| common(s, 0)).collect();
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
