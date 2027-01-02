//! Phones: what stands on the walls of a house (timbers, panes, doors, ivy) is half of its triangles and hardly a pixel
//! wide from across the street. It is drawn once, seen straight on from each of the four sides, and the simpler
//! versions of the house wear that picture on plain walls.
use crate::canvas;
use crate::mesh::*;
use crate::noise::smooth;
use crate::textures::Tex;
use crate::town::{across, bulk, house, outside, DIM};
use rayon::prelude::*;

const CELL: [usize; 2] = [64, 128];
const COLS: usize = canvas::N / CELL[0];
const ROWS: usize = canvas::N / CELL[1];
/// Samples along each side of a pixel.
const FINE: usize = 4;
/// Walls reach this far down a slope.
const FOOT: f32 = -3.0;
/// As in prop.gdshader.
const LAYER: [i32; 23] = [-1, 0, 3, 5, 6, -1, -1, -1, 0, 1, 2, 4, 8, 10, 11, 12, 13, 14, 15, 9, 7, 5, 16];
const SPAN: [f32; 23] = [0.0, 2.6, 2.0, 2.8, 5.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.4, 2.0, 0.0, 0.0];

fn kind(m: &Mesh, i: usize) -> u8 { ((1.0 - m.col[i][3]) * 25.0).round() as u8 }

/// One side of a house: the way it looks, its right hand, how far out it stands, middle and half of its width, height.
struct Side { n: V3, u: V3, out: f32, mid: f32, half: f32, top: f32, cell: usize }
impl Side {
    fn of(k: usize, side: usize) -> Side {
        let (low, up, _, h, rh, _) = bulk(k);
        let (mid, deep) = ((up[1] - low[1]) * 0.5, (up[1] + low[1]) * 0.5);
        let (n, u, out, mid, half) = match side {
            0 => ([0., 0., 1.], [1., 0., 0.], up[1], 0.0, up[0]),
            1 => ([0., 0., -1.], [-1., 0., 0.], low[1], 0.0, up[0]),
            2 => ([1., 0., 0.], [0., 0., -1.], up[0], -mid, deep),
            _ => ([-1., 0., 0.], [0., 0., 1.], up[0], mid, deep),
        };
        Side { n, u, out, mid, half: half * 1.05, top: h + rh + 0.2, cell: k * 4 + side }
    }
    /// Place in the picture, 0 to 1.
    fn at(&self, p: V3) -> [f32; 2] { [0.5 + 0.5 * (dot(p, self.u) - self.mid) / self.half, (self.top - p[1]) / (self.top - FOOT)] }
    fn mat(&self) -> u8 { FACADE + (self.cell / (COLS * ROWS)) as u8 }
    fn uv(&self, p: V3) -> [f32; 2] {
        let (q, c) = (self.at(p), self.cell % (COLS * ROWS));
        [((c % COLS) as f32 + q[0]) / COLS as f32, ((c / COLS) as f32 + q[1]) / ROWS as f32]
    }
    /// A flat piece of wall that wears the picture. Corners run round it, as in `Mesh::quad`.
    fn wall(&self, m: &mut Mesh, p: &[V3]) {
        m.mat = self.mat();
        let i = m.pos.len() as u32;
        for p in p { m.v(*p, self.n, self.uv(*p), [1.0, 0.0], [0.5; 3]); }
        for j in 1..p.len() as u32 - 1 { m.tri(i, i + j, i + j + 1); }
    }
}

/// Walls round a floor plan that reaches from `back` to `front`.
fn ring(m: &mut Mesh, s: &[Side; 4], x: f32, back: f32, front: f32, y0: f32, y1: f32) {
    let (b, f) = (-back, front);
    for (s, a, c) in [(&s[0], [-x, f], [x, f]), (&s[1], [x, b], [-x, b]), (&s[2], [x, f], [x, b]), (&s[3], [-x, b], [-x, f])] {
        s.wall(m, &[[a[0], y0, a[1]], [c[0], y0, c[1]], [c[0], y1, c[1]], [a[0], y1, a[1]]]);
    }
}
fn sides(k: usize) -> [Side; 4] { std::array::from_fn(|q| Side::of(k, q)) }

/// The house from a street's length: roof, chimney and whatever stands off the walls as they are, the rest a picture.
pub fn block(k: usize) -> Mesh {
    let (src, s) = (outside(k, 2), sides(k));
    let (low, up, g, h, _, _) = bulk(k);
    let mut m = Mesh::default();
    for t in src.idx.chunks(3) {
        let p = [0, 1, 2].map(|q| src.pos[t[q] as usize]);
        let c = mul(add(add(p[0], p[1]), p[2]), 1.0 / 3.0);
        let kind = kind(&src, t[0] as usize);
        let n = src.nrm[t[0] as usize];
        if (kind == PLASTER || kind == PLANKS) && n[2].abs() > 0.99 && p.iter().all(|p| p[1] > h - 0.1 && (if n[2] > 0.0 { p[2] - up[1] } else { p[2] + low[1] }).abs() < 0.03) {
            // tri() turns the order round
            s[(n[2] < 0.0) as usize].wall(&mut m, &[p[0], p[2], p[1]]);
            continue;
        }
        let off = (c[0].abs() - up[0]).max(c[2] - up[1]).max(-c[2] - low[1]);
        let stays = match kind { CLAY | SLATE | STRAW | CLOTH | RUBBLE => true, IVY..=BLADE | GLASS => false, _ => off > 0.35 && c[1] > 1.0 || off < -0.4 && c[1] > h };
        if stays { for i in t { let i = *i as usize; let j = m.pos.len() as u32; m.pos.push(src.pos[i]); m.nrm.push(src.nrm[i]); m.uv.push(src.uv[i]); m.uv2.push(src.uv2[i]); m.col.push(src.col[i]); m.idx.push(j); } }
    }
    if h - g < 0.1 { ring(&mut m, &s, up[0], low[1], up[1], FOOT, h); return m; }
    ring(&mut m, &s, low[0], low[1], low[1], FOOT, g);
    ring(&mut m, &s, up[0], low[1], up[1], g, h);
    if up[1] - low[1] > 0.3 { m.with(PLANKS).quad([-up[0], g, low[1]], [up[0], g, low[1]], [up[0], g, up[1]], [-up[0], g, up[1]], mul(crate::kit::wood(), 0.42), [0.0; 2]); }
    m
}

/// The house from across the town: a box with two gables, two slopes and a chimney.
pub fn speck(k: usize) -> Mesh {
    let (low, up, _, h, rh, roof) = bulk(k);
    let s = sides(k);
    let mut m = Mesh::default();
    ring(&mut m, &s, up[0], low[1], up[1], FOOT, h);
    // `turn`: the ridge runs along the street
    let turn = across(k);
    let p = |x: f32, y: f32, z: f32| if turn { [z, y, -x] } else { [x, y, z] };
    let (wide, back, front, gables) = if turn { (up[1], -up[0], up[0], [2, 3]) } else { (up[0], -low[1], up[1], [0, 1]) };
    s[gables[0]].wall(&mut m, &[p(-wide, h, front), p(wide, h, front), p(0., h + rh, front)]);
    s[gables[1]].wall(&mut m, &[p(wide, h, back), p(-wide, h, back), p(0., h + rh, back)]);
    m.mat = roof.0;
    let (e, y0, y1, a, b) = (wide * 1.14, h - rh * 0.10, h + rh + 0.15, back - 0.5, front + 0.5);
    let n = m.uv.len();
    m.quad(p(e, y0, b), p(e, y0, a), p(0., y1, a), p(0., y1, b), roof.1, [0.0; 2]);
    m.quad(p(-e, y0, a), p(-e, y0, b), p(0., y1, b), p(0., y1, a), roof.1, [0.0; 2]);
    for t in &mut m.uv[n..] { *t = [t[0] * (b - a) / 4.0, t[1] * e.hypot(y1 - y0) / 4.0]; }
    let (x, z, w, y) = (-up[0] * 0.55, -low[1] * 0.35, 0.5, h + rh + 0.9);
    m.mat = STONES;
    let c = mul(crate::kit::stone(), 0.9);
    let q = [[x - w, z + w], [x + w, z + w], [x + w, z - w], [x - w, z - w]];
    for i in 0..4 { let (a, b) = (q[i], q[(i + 1) % 4]); m.quad([a[0], h + rh * 0.3, a[1]], [b[0], h + rh * 0.3, b[1]], [b[0], y, b[1]], [a[0], y, a[1]], c, [0.0; 2]); }
    m.quad([q[0][0], y, q[0][1]], [q[1][0], y, q[1][1]], [q[2][0], y, q[2][1]], [q[3][0], y, q[3][1]], mul(c, 0.5), [0.0; 2]);
    m
}

/// The picture of one side: colour, and relief with glass marked as none at all.
fn draw(far: &Mesh, s: &Side) -> Vec<[f32; 4]> {
    let paint = canvas::shared();
    let (w, h) = (CELL[0] * FINE, CELL[1] * FINE);
    let (mut z, mut px) = (vec![-1e9f32; w * h], vec![[0.0f32; 5]; w * h]);
    for t in far.idx.chunks(3) {
        let i = [0, 1, 2].map(|q| t[q] as usize);
        let p = i.map(|i| far.pos[i]);
        let (n, kind) = (far.nrm[i[0]], kind(far, i[0]) as usize);
        let c = mul(add(add(p[0], p[1]), p[2]), 1.0 / 3.0);
        let off = dot(c, s.n) - s.out;
        if dot(n, s.n) < 0.25 || !(-1.3..0.9).contains(&off) || matches!(kind as u8, CLAY | SLATE | STRAW | CLOTH | RUBBLE) { continue; }
        let q = p.map(|p| { let q = s.at(p); [q[0] * w as f32, q[1] * h as f32] });
        let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (q[1][1] - q[0][1]);
        if area.abs() < 1e-4 { continue; }
        let span = |a: usize, top: usize| (q.iter().map(|q| q[a]).fold(1e9, f32::min).max(0.0) as usize, (q.iter().map(|q| q[a]).fold(-1e9, f32::max).max(0.0) as usize + 1).min(top));
        let ((x0, x1), (y0, y1)) = (span(0, w), span(1, h));
        for y in y0..y1 { for x in x0..x1 {
            let (a, b) = (x as f32 + 0.5, y as f32 + 0.5);
            let k1 = ((a - q[0][0]) * (q[2][1] - q[0][1]) - (q[2][0] - q[0][0]) * (b - q[0][1])) / area;
            let k2 = ((q[1][0] - q[0][0]) * (b - q[0][1]) - (a - q[0][0]) * (q[1][1] - q[0][1])) / area;
            let k = [1.0 - k1 - k2, k1, k2];
            if k.iter().any(|k| *k < 0.0) { continue; }
            let of = |f: &dyn Fn(usize) -> f32| k[0] * f(i[0]) + k[1] * f(i[1]) + k[2] * f(i[2]);
            let d = of(&|i| dot(far.pos[i], s.n));
            if d <= z[y * w + x] { continue; }
            let mut c: C3 = std::array::from_fn(|a| of(&|i| far.col[i][a]));
            let mut relief = 0.5;
            if LAYER[kind] >= 0 {
                let (at, a) = ([0, 1, 2].map(|a| of(&|i| far.pos[i][a])), n.map(f32::abs));
                let uv = if SPAN[kind] > 0.0 { (if a[1] > 0.75 { [at[0], at[2]] } else if a[0] > a[2] { [at[2], -at[1]] } else { [at[0], -at[1]] }).map(|v| v / SPAN[kind]) } else { [0, 1].map(|a| of(&|i| far.uv[i][a])) };
                let t = &paint[LAYER[kind] as usize];
                let o = ((uv[1].rem_euclid(1.0) * t.h as f32) as usize % t.h * t.w + (uv[0].rem_euclid(1.0) * t.w as f32) as usize % t.w) * 4;
                let v = [0, 1, 2, 3].map(|a| t.px[o + a] as f32 / 255.0);
                if (IVY..=BLADE).contains(&(kind as u8)) { if v[3] < 0.3 { continue; } } else { relief = v[3]; }
                for a in 0..3 { c[a] *= v[a] * 2.0; }
            }
            if kind as u8 == BEAM { let l = dot(c, [0.3, 0.55, 0.15]); let k = smooth(0.1, 0.9, dot(n, [0.35, 0.55, 0.75])) * 0.55; for (a, g) in [1.16, 1.14, 1.10].into_iter().enumerate() { c[a] += (l * g - c[a]) * k; } }
            // the shader darkens the whole wall by its age: what does not age is made up for
            if !matches!(kind as u8, STONES | PLASTER | ROCK | BRICK | CARVED) { for (a, g) in [0.886, 0.892, 0.904].into_iter().enumerate() { c[a] /= g; } }
            z[y * w + x] = d;
            px[y * w + x] = [c[0], c[1], c[2], relief, (of(&|i| far.uv2[i][0]) > 0.0) as u8 as f32];
        } }
    }
    let mut out: Vec<Option<[f32; 4]>> = (0..CELL[0] * CELL[1]).map(|i| {
        let (mut sum, mut n) = ([0.0f32; 5], 0.0f32);
        for q in 0..FINE * FINE { let o = (i / CELL[0] * FINE + q / FINE) * w + i % CELL[0] * FINE + q % FINE; if z[o] > -1e8 { for a in 0..5 { sum[a] += px[o][a]; } n += 1.0; } }
        (n > 0.0).then(|| { let v = sum.map(|v| v / n); [v[0], v[1], v[2], if v[4] > 0.5 { 0.0 } else { v[3].clamp(0.45, 1.0) }] })
    }).collect();
    // what no wall covers takes the colour beside it, so that nothing foreign bleeds in at the edges
    let some: Vec<[f32; 4]> = out.iter().flatten().copied().collect();
    let mean: [f32; 4] = std::array::from_fn(|a| some.iter().map(|v| v[a]).sum::<f32>() / some.len().max(1) as f32);
    for row in out.chunks_mut(CELL[0]) {
        let known: Vec<usize> = (0..row.len()).filter(|x| row[*x].is_some()).collect();
        for x in 0..row.len() { if row[x].is_none() { row[x] = Some(known.iter().min_by_key(|k| k.abs_diff(x)).map_or([mean[0], mean[1], mean[2], 0.5], |k| { let v = row[*k].unwrap(); [v[0], v[1], v[2], v[3].max(0.45)] })); } }
    }
    out.into_iter().flatten().collect()
}

/// The pictures of all houses, as further layers of the painted materials.
pub fn shared() -> &'static [Tex] {
    static ALL: std::sync::OnceLock<Vec<Tex>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let cells: Vec<Vec<[f32; 4]>> = (0..DIM.len()).into_par_iter().flat_map_iter(|k| { let far = house(k).far; sides(k).map(|s| draw(&far, &s)) }).collect();
        cells.chunks(COLS * ROWS).map(|some| {
            let mut px = vec![128u8; canvas::N * canvas::N * 4];
            for (c, cell) in some.iter().enumerate() {
                for (i, v) in cell.iter().enumerate() {
                    let o = ((c / COLS * CELL[1] + i / CELL[0]) * canvas::N + c % COLS * CELL[0] + i % CELL[0]) * 4;
                    px[o..o + 4].copy_from_slice(&v.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8));
                }
            }
            Tex { w: canvas::N, h: canvas::N, px }
        }).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::KINDS;
    /// Every house keeps its outline, loses most of its triangles and has a picture of its own.
    #[test]
    fn plain_walls_carry_the_house() {
        let t = |m: &Mesh| m.idx.len() / 3;
        let span = |m: &Mesh, a: usize| m.pos.iter().filter(|p| p[1] > 1.0).fold((1e9f32, -1e9f32), |s, p| (s.0.min(p[a]), s.1.max(p[a])));
        for k in 0..DIM.len() {
            let (was, far) = (if k < KINDS { outside(k, 2) } else { house(k).dot }, speck(k));
            let now = if k < KINDS { block(k) } else { far.clone() };
            println!("casa {k}: {} -> {}, {} ao longe", t(&was), t(&now), t(&far));
            assert!(t(&now) < t(&was) && t(&far) <= 26);
            if k < KINDS { for a in 0..3 { let (w, n) = (span(&was, a), span(&now, a)); assert!(a == 1 || (w.0 - n.0).abs() < 0.9 && (w.1 - n.1).abs() < 0.9, "casa {k} eixo {a}: {w:?} {n:?}"); assert!((w.1 - n.1).abs() < 0.9); } }
            assert!(now.uv.iter().zip(&now.col).filter(|(_, c)| c[3] < alpha(FACADE) + 0.02).all(|(t, _)| (0.0..=1.0).contains(&t[0]) && (0.0..=1.0).contains(&t[1])));
        }
        assert!(FACADE as usize + shared().len() <= 25);
        for (i, t) in shared().iter().enumerate() {
            if let Ok(d) = std::env::var("FACHADAS") { std::fs::write(format!("{d}/fachada{i}.rgba"), &t.px).unwrap(); }
        }
    }
}
