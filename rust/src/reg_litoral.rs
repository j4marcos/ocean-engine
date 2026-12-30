//! Lighthouse, terrace, harbour, ships, coastal rocks.
//! Shared parts come from kit.rs. New models of this region live here.
use crate::kit::{block, face, limb, G0};
use crate::scatter::{Layout, Set};
use crate::walk::Bx;
use crate::world::*;
use crate::{mesh::*, noise::*};
use std::f32::consts::{PI, TAU};

/// Models shown by the studio under the name `litoral/NAME:LOD`. Second mesh: foliage for the leaf shader, may be empty.
pub fn model(name: &str, lod: u8) -> Option<(Mesh, Mesh)> {
    let n = |p: &str| name.strip_prefix(p).and_then(|k| k.parse::<u32>().ok());
    let m = if let Some(k) = n("pedra") { boulder(k, lod) }
        else if let Some(k) = n("laje") { slab(k, lod) }
        else if let Some(k) = n("penhasco") { cliff(k, lod) }
        else if let Some(k) = n("pilar") { stack(k, lod) }
        else { match name { "farol" => { let mut m = lighthouse(lod); m.add(&study(lod.min(1)), Xf::at([0.; 3])); m } "terraco" => terrace(lod), "sala" => { let mut m = lighthouse(lod); m.add(&study(lod), Xf::at([0.; 3])); for p in &mut m.pos { p[1] -= LAMP_FLOOR; } m } _ => return None } };
    Some((m, Mesh::default()))
}

// ------------------------------------------------------------------ rock

/// sun-bleached top, face, crack
pub fn rock_light() -> C3 { hex(0xd9cbae) }
pub fn rock_face() -> C3 { hex(0x8f9293) }
pub fn rock_deep() -> C3 { hex(0x34505a) }

/// One block of living rock: a convex body cut by planes. `f` holds (outward normal, distance from `c`).
pub struct Stone { pub c: V3, pub f: Vec<(V3, f32)>, pub bevel: f32 }
impl Stone {
    /// Box of half size `h`, turned by `yaw`, its bed tipped by `tip` (x, z slopes); `cuts` corners and edges are knocked off.
    pub fn new(c: V3, h: V3, yaw: f32, tip: [f32; 2], cuts: usize, seed: u32) -> Stone {
        let mut g = Rng::new(seed.wrapping_mul(7919) + 11);
        let x = Xf::yaw([0.; 3], yaw, [1.; 3]);
        let up = norm([tip[0], 1.0, tip[1]]);
        let mut f = vec![];
        for (ax, s) in [(0usize, 1.0f32), (0, -1.0), (2, 1.0), (2, -1.0)] {
            let mut n = [0.0; 3];
            n[ax] = s;
            n[2 - ax] = g.s() * 0.20;
            n[1] = g.s() * 0.10 + 0.07;
            f.push((norm(x.d(n)), h[ax]));
        }
        f.push((up, h[1]));
        f.push((mul(up, -1.0), h[1]));
        let small = h[0].min(h[1]).min(h[2]);
        for _ in 0..cuts {
            // corners mostly, seldom a whole edge
            let sg = [if g.f() < 0.5 { 1.0f32 } else { -1.0 }, if g.f() < 0.72 { 1.0 } else { -1.0 }, if g.f() < 0.5 { 1.0 } else { -1.0 }];
            let mut n = [sg[0] * g.range(0.35, 1.0), sg[1] * g.range(0.25, 1.0), sg[2] * g.range(0.35, 1.0)];
            if g.f() < 0.4 { n[if g.f() < 0.5 { 0 } else { 2 }] *= 0.12; }
            let n = norm(n);
            let reach = n[0].abs() * h[0] + n[1].abs() * h[1] + n[2].abs() * h[2];
            f.push((norm(x.d(n)), reach - small * g.range(0.18, 0.62)));
        }
        Stone { c, f, bevel: small * 0.10 }
    }
    /// How far outside this block a point lies; negative inside.
    pub fn out(&self, p: V3) -> f32 { let q = sub(p, self.c); self.f.iter().map(|(n, d)| dot(*n, q) - d).fold(-1e9, f32::max) }
    /// Corners and faces (loops of corner numbers) of the bare block.
    fn hull(&self) -> (Vec<V3>, Vec<(usize, Vec<u32>)>) {
        let mut v: Vec<V3> = vec![];
        let mut faces = vec![];
        let weld = self.bevel * 0.8;
        for (i, (n, d)) in self.f.iter().enumerate() {
            let x = Xf::along(mul(*n, *d), *n, [1.; 3]);
            const R: f32 = 400.0;
            let mut poly: Vec<V3> = [(-R, -R), (R, -R), (R, R), (-R, R)].iter().map(|q| x.p([q.0, 0.0, q.1])).collect();
            for (j, (m, e)) in self.f.iter().enumerate() {
                if i == j { continue; }
                let mut out = vec![];
                for k in 0..poly.len() {
                    let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                    let (da, db) = (dot(a, *m) - e, dot(b, *m) - e);
                    if da <= 0.0 { out.push(a); }
                    if (da < 0.0) != (db < 0.0) && (da - db).abs() > 1e-9 { out.push(lerp(a, b, da / (da - db))); }
                }
                poly = out;
                if poly.len() < 3 { break; }
            }
            if poly.len() < 3 { continue; }
            let mut l: Vec<u32> = vec![];
            for p in poly {
                let k = v.iter().position(|q| { let d = sub(*q, p); dot(d, d) < weld * weld }).unwrap_or_else(|| { v.push(p); v.len() - 1 }) as u32;
                if l.last() != Some(&k) && l.first() != Some(&k) { l.push(k); }
            }
            if l.len() > 2 { faces.push((i, l)); }
        }
        (v, faces)
    }
}
/// Smooth wandering of the surface, a few centimetres.
fn wander(p: V3, f: f32, a: f32, s: u32) -> V3 {
    let g = |k: u32| grad((p[0] + p[1] * 0.73) * f + 11.3, (p[2] - p[1] * 0.61) * f + 5.1, s + k, 0);
    [g(1) * a, g(2) * a, g(3) * a]
}
/// Draws a heap of blocks as one rock. Where blocks meet, the paint falls into shadow; buried faces are left out.
/// `foot`: height at which the ground (or the sea) swallows it.
pub fn stones(m: &mut Mesh, list: &[Stone], foot: f32, lod: u8, seed: u32) {
    let was = m.mat;
    m.mat = ROCK;
    let big = list.iter().map(|s| s.bevel).fold(0.0, f32::max);
    let shade = big.max(0.05);
    for (id, s) in list.iter().enumerate() {
        // far away the crumbs go
        if lod == 2 && s.bevel < big * 0.35 { continue; }
        let (v, faces) = s.hull();
        let tint = 0.90 + 0.20 * hashf(id as i32, seed as i32, 501);
        let paint = |p: V3, n: V3, edge: f32| -> C3 {
            let mut near = 1e9f32;
            for (k, o) in list.iter().enumerate() { if k != id { near = near.min(o.out(p)); } }
            let top = smooth(0.35, 0.85, n[1]);
            let mut c = lerp(rock_face(), rock_light(), top);
            c = lerp(c, rock_deep(), smooth(-0.1, -0.7, n[1]) * 0.75);
            // worn edges catch the light, only where the sky sees them
            c = mul(c, tint * (1.0 + 0.10 * edge * smooth(-0.2, 0.4, n[1])));
            // cracks between blocks, and the foot
            let ao = 1.0 - smooth(0.0, shade * 5.0, near + shade * 0.6);
            let low = 1.0 - smooth(0.0, shade * 9.0, p[1] - foot);
            let k = (ao * 0.85).max(low * 0.38);
            let c = lerp(c, rock_deep(), k);
            mul(c, 1.0 - 0.42 * ao)
        };
        let amp = s.bevel * 0.55;
        let fr = 0.10 / s.bevel.max(0.004);
        // the slow swing is kept at every distance, the fine one only near
        let at = |p: V3| { let w = add(p, s.c); let q = add(w, wander(w, fr * 0.32, amp * 2.2, seed * 31 + 9)); if lod == 0 { add(q, wander(w, fr, amp, seed * 31)) } else { q } };
        let hidden = |p: &[V3]| p.iter().all(|p| p[1] < foot - 0.02) || list.iter().enumerate().any(|(k, o)| k != id && p.iter().all(|p| o.out(*p) < -s.bevel * 2.4));
        let uv = [0.; 2];
        if lod == 2 {
            for (fi, l) in &faces {
                let n = s.f[*fi].0;
                let p: Vec<V3> = l.iter().map(|k| at(v[*k as usize])).collect();
                if hidden(&p) { continue; }
                let mid = mul(p.iter().fold([0.; 3], |a, b| add(a, *b)), 1.0 / p.len() as f32);
                let b = m.pos.len() as u32;
                for q in &p { let nn = norm(add(n, mul(norm(sub(*q, s.c)), 0.35))); m.v(*q, nn, uv, G0, paint(lerp(*q, mid, 0.25), n, 0.4)); }
                for k in 1..p.len() as u32 - 1 { face(m, b, b + k, b + k + 1); }
            }
            continue;
        }
        // face corners pulled in from the edges
        let inset: Vec<Vec<V3>> = faces.iter().map(|(_, l)| (0..l.len()).map(|k| {
            let (a, p, b) = (v[l[(k + l.len() - 1) % l.len()] as usize], v[l[k] as usize], v[l[(k + 1) % l.len()] as usize]);
            let (e, f) = (sub(a, p), sub(b, p));
            let (le, lf) = (dot(e, e).sqrt(), dot(f, f).sqrt());
            let w = s.bevel * (0.75 + 0.9 * hashf(l[k] as i32, seed as i32 + id as i32, 502));
            add(p, add(mul(e, (w / le).min(0.36)), mul(f, (w / lf).min(0.36))))
        }).collect()).collect();
        let step = if lod > 0 { 1e9 } else if s.bevel < big * 0.5 { s.bevel * 24.0 } else { s.bevel * 15.0 };
        let cut = |a: u32, b: u32| { let d = sub(v[a as usize], v[b as usize]); ((dot(d, d).sqrt() / step).ceil() as usize).clamp(1, 9) };
        // face -> its rim with extra points; the same points are met again by the bevels
        for (q, (fi, l)) in faces.iter().enumerate() {
            let n = s.f[*fi].0;
            let mut rim: Vec<V3> = vec![];
            for k in 0..l.len() { let c = cut(l[k], l[(k + 1) % l.len()]); for t in 0..c { rim.push(at(lerp(inset[q][k], inset[q][(k + 1) % l.len()], t as f32 / c as f32))); } }
            if !hidden(&rim) {
                let mid = mul(rim.iter().fold([0.; 3], |a, b| add(a, *b)), 1.0 / rim.len() as f32);
                let b = m.pos.len() as u32;
                let r = rim.len() as u32;
                for p in &rim { let nn = norm(add(n, mul(norm(sub(*p, s.c)), 0.10))); let c = paint(*p, n, 0.5); m.v(*p, nn, uv, G0, c); }
                if lod == 0 {
                    // a ring inside, so that shade stays near the cracks and the plane is not dead flat
                    for (k, p) in rim.iter().enumerate() { let w = 0.42 + 0.16 * hashf(k as i32, id as i32 * 9 + q as i32, 503); let p = add(lerp(*p, mid, w), mul(n, -s.bevel * 0.45 * hashf(k as i32, id as i32 * 9 + q as i32, 504))); let c = paint(p, n, 0.0); let t = wander(p, fr * 1.3, 0.12, seed * 31 + 7); m.v(p, norm(add(n, t)), uv, G0, c); }
                    m.v(mid, n, uv, G0, paint(mid, n, 0.0));
                    for k in 0..r { let j = (k + 1) % r; face(m, b + k, b + j, b + r + k); face(m, b + j, b + r + j, b + r + k); face(m, b + r + k, b + r + j, b + 2 * r); }
                } else { for k in 1..r - 1 { face(m, b, b + k, b + k + 1); } }
            }
            // bevels, each edge once
            for k in 0..l.len() {
                let (a, b) = (l[k], l[(k + 1) % l.len()]);
                if a > b { continue; }
                let Some((q2, (f2, l2))) = faces.iter().enumerate().find(|(z, (_, l))| *z != q && l.contains(&a) && l.contains(&b)) else { continue };
                let n2 = s.f[*f2].0;
                let i2 = |c: u32| inset[q2][l2.iter().position(|e| *e == c).unwrap()];
                let c = cut(a, b);
                let i = m.pos.len() as u32;
                let row: Vec<[V3; 2]> = (0..=c).map(|t| { let t = t as f32 / c as f32; [at(lerp(inset[q][k], inset[q][(k + 1) % l.len()], t)), at(lerp(i2(a), i2(b), t))] }).collect();
                if row.iter().all(|r| hidden(r)) { continue; }
                for r in &row { let e = norm(add(n, n2)); m.v(r[0], norm(add(n, mul(e, 0.35))), uv, G0, paint(r[0], n, 0.5)); if lod == 0 { let p = add(lerp(r[0], r[1], 0.5), mul(e, s.bevel * 0.16)); m.v(p, e, uv, G0, paint(p, e, 1.0)); } m.v(r[1], norm(add(n2, mul(e, 0.35))), uv, G0, paint(r[1], n2, 0.5)); }
                let w = if lod == 0 { 3 } else { 2 };
                for t in 0..c as u32 { for z in 0..w - 1 { let o = i + t * w + z; face(m, o, o + 1, o + w); face(m, o + 1, o + w + 1, o + w); } }
            }
        }
        // corners
        for c in 0..v.len() as u32 {
            let round: Vec<(V3, V3)> = faces.iter().enumerate().filter_map(|(q, (fi, l))| l.iter().position(|e| *e == c).map(|k| (inset[q][k], s.f[*fi].0))).collect();
            if round.len() < 3 { continue; }
            let e = norm(round.iter().fold([0.; 3], |a, b| add(a, b.1)));
            let x = Xf::along([0.; 3], e, [1.; 3]);
            let mid = mul(round.iter().fold([0.; 3], |a, b| add(a, b.0)), 1.0 / round.len() as f32);
            let mut round = round;
            let ang = |p: V3| { let d = sub(p, mid); dot(d, x.z).atan2(dot(d, x.x)) };
            round.sort_by(|a, b| ang(a.0).total_cmp(&ang(b.0)));
            // the middle row of each bevel ends here too
            let mut pts: Vec<(V3, V3)> = vec![];
            for k in 0..round.len() {
                let (a, b) = (round[k], round[(k + 1) % round.len()]);
                pts.push((at(a.0), norm(add(a.1, mul(e, 0.5)))));
                if lod == 0 { let h = norm(add(a.1, b.1)); pts.push((add(lerp(at(a.0), at(b.0), 0.5), mul(h, s.bevel * 0.16)), norm(add(h, mul(e, 0.5))))); }
            }
            if hidden(&pts.iter().map(|p| p.0).collect::<Vec<_>>()) { continue; }
            let i = m.pos.len() as u32;
            let q = add(at(mid), mul(e, s.bevel * 0.2));
            m.v(q, e, uv, G0, paint(q, e, 1.0));
            for (p, n) in &pts { m.v(*p, *n, uv, G0, paint(*p, e, 0.6)); }
            let r = pts.len() as u32;
            // one winding for the whole cap
            let turn: f32 = (0..pts.len()).map(|k| dot(cross(sub(pts[k].0, q), sub(pts[(k + 1) % pts.len()].0, q)), e)).sum();
            for k in 0..r { let (a, b) = (i + 1 + k, i + 1 + (k + 1) % r); if turn > 0.0 { m.tri(i, a, b) } else { m.tri(i, b, a) } }
        }
    }
    m.mat = was;
}

/// Walkable tops of a heap of blocks, in columns of `cell` metres.
pub fn tops(list: &[Stone], cell: f32) -> Vec<Bx> {
    let mut out = vec![];
    let r = list.iter().flat_map(|s| s.hull().0.into_iter().map(move |p| add(p, s.c))).fold(([1e9f32; 2], [-1e9f32; 2]), |a, p| ([a.0[0].min(p[0]), a.0[1].min(p[2])], [a.1[0].max(p[0]), a.1[1].max(p[2])]));
    let n = [0, 1].map(|k: usize| ((r.1[k] - r.0[k]) / cell).ceil() as i32);
    for j in 0..n[1] { for i in 0..n[0] {
        let (x, z) = (r.0[0] + (i as f32 + 0.5) * cell, r.0[1] + (j as f32 + 0.5) * cell);
        let y = list.iter().filter_map(|s| {
            let (mut lo, mut hi) = (-1e9f32, 1e9f32);
            for (m, d) in &s.f { let q = d - m[0] * (x - s.c[0]) - m[2] * (z - s.c[2]); if m[1] > 1e-4 { hi = hi.min(q / m[1]) } else if m[1] < -1e-4 { lo = lo.max(q / m[1]) } else if q < 0.0 { return None; } }
            (hi > lo).then_some(hi + s.c[1])
        }).fold(-1e9f32, f32::max);
        if y > -1e8 { out.push(Bx::span([x - cell * 0.5, y - 1.6, z - cell * 0.5], [x + cell * 0.5, y, z + cell * 0.5])); }
    } }
    out
}

/// Loose stone, about 1 m in radius, origin near its middle: sinks into any ground.
pub fn boulder(seed: u32, lod: u8) -> Mesh {
    let k = seed as f32;
    let list = match seed % 3 {
        0 => vec![Stone::new([0., 0., 0.], [0.86, 0.62, 0.74], 0.3, [0.16, -0.08], 9, 901)],
        1 => vec![Stone::new([-0.12, -0.05, 0.], [0.70, 0.66, 0.70], 1.1, [-0.22, 0.12], 9, 911), Stone::new([0.62, -0.32, 0.30], [0.42, 0.34, 0.40], 0.4, [0.3, 0.1], 6, 912)],
        _ => vec![Stone::new([0., -0.12, 0.], [1.0, 0.46, 0.72], 0.1 + k * 0.0, [0.05, 0.16], 8, 921), Stone::new([-0.22, 0.30, -0.08], [0.62, 0.22, 0.52], 0.5, [0.08, 0.13], 6, 922)],
    };
    let mut m = Mesh::default();
    stones(&mut m, &list, -0.55, lod, 40 + seed);
    m
}
/// Broken bed of rock to walk on, 5 to 8 m wide, top 0.4 m over the origin; tips forward (+Z).
pub fn slab(seed: u32, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    stones(&mut m, &bed(seed), -0.95, lod, 60 + seed);
    m
}
pub fn bed(seed: u32) -> Vec<Stone> {
    let mut g = Rng::new(seed * 131 + 7);
    let mut list = vec![];
    let (nx, nz, tip) = [(3, 2, [0.03f32, 0.10f32]), (2, 3, [-0.08, 0.05]), (4, 2, [0.10, 0.03])][seed as usize % 3];
    let yaw = [0.15f32, -0.35, 0.5][seed as usize % 3];
    let f = Xf::yaw([0.; 3], yaw, [1.; 3]);
    for j in 0..nz { for i in 0..nx {
        let (u, v) = (i as f32 - (nx - 1) as f32 * 0.5, j as f32 - (nz - 1) as f32 * 0.5);
        let shift = if j % 2 == 1 { 0.7 } else { 0.0 };
        let h = [g.range(0.86, 1.12), g.range(0.34, 0.50), g.range(0.90, 1.15)];
        let p = f.p([(u + shift * 0.5) * 2.02 + g.s() * 0.12, 0.0, v * 2.08 + g.s() * 0.12]);
        // beds drop by a step here and there
        let y = -h[1] + 0.42 + g.s() * 0.09 - 0.20 * (j as f32) * [1.0, 0.4, 0.8][seed as usize % 3] - tip[0] * p[0] - tip[1] * p[2];
        list.push(Stone::new([p[0], y, p[2]], h, yaw + g.s() * 0.16, [tip[0] + g.s() * 0.035, tip[1] + g.s() * 0.035], 6, seed * 40 + (j * nx + i) as u32 + 200));
    } }
    // crumbs along the lower edge, a plate left lying on top
    for k in 0..6 { let a = g.f() * TAU; let r = g.range(2.2, 3.1); let s = g.range(0.16, 0.34); list.push(Stone::new([a.sin() * r * nx as f32 / 2.6, 0.02 - 0.1 * g.f(), a.cos() * r * nz as f32 / 2.2], [s * 1.3, s * 0.8, s], a, [g.s() * 0.3, g.s() * 0.3], 5, seed * 40 + k + 230)); }
    list.push(Stone::new(add(f.p([-0.9, 0.0, -1.1]), [0., 0.52, 0.]), [0.72, 0.11, 0.55], yaw + 0.4, [tip[0] + 0.05, tip[1]], 6, seed * 40 + 239));
    list
}
/// Crags and stacks are drawn this much smaller than they stand, so that the painted rock grows with them:
/// place them with this scale (or 0.7 to 1.4 times it).
pub const CRAG: f32 = 2.6;
/// All beds of the coast dip the same way, about 12 degrees.
const DIP: [f32; 2] = [0.20, 0.05];
/// One mass of layered rock around (x, z), half size (w, d), from `y0` to `top`: thick smooth beds with thin crumbling ones
/// between them, set back or jutting out. `jut` > 1 makes the upper bed overhang.
fn mass(list: &mut Vec<Stone>, x: f32, z: f32, w: f32, d: f32, y0: f32, top: f32, yaw: f32, jut: f32, seed: u32) {
    let h = |k: i32| hashf(seed as i32, k, 506);
    let high = top - y0;
    // share of the height, size against the footprint
    let beds: &[(f32, f32)] = if high > 9.0 { &[(0.30, 1.10), (0.045, 0.96), (0.33, 0.98), (0.05, 0.84), (0.19, 1.0), (0.085, 0.72)] } else if high > 5.5 { &[(0.46, 1.06), (0.07, 0.90), (0.34, 1.0), (0.13, 0.76)] } else { &[(0.72, 1.0), (0.28, 0.82)] };
    let mut y = y0;
    for (q, (part, size)) in beds.iter().enumerate() {
        let q = q as i32;
        let t = part * high;
        let up = (y + t * 0.5 - y0) / high;
        let k = size * (1.0 - 0.22 * up) * if q as usize == beds.len().saturating_sub(2) { jut } else { 1.0 } * (0.96 + 0.08 * h(q * 9 + 1));
        let (cx, cz) = (x + (h(q * 9 + 2) - 0.5) * w * 0.14, z + (h(q * 9 + 3) - 0.5) * d * 0.10 + if jut > 1.0 && q as usize + 2 == beds.len() { d * 0.16 } else { 0.0 });
        let hy = t * 0.5 + 0.05;
        let turn = yaw + (h(q * 9 + 4) - 0.5) * 0.22;
        let cuts = if t > 1.6 { 6 } else { 4 };
        let id = seed * 16 + q as u32 * 2;
        if t > 1.6 && w > 1.9 && h(q * 9 + 5) < 0.62 {
            // an upright joint parts the bed: the smaller side stands back
            let a = 0.30 + 0.12 * h(q * 9 + 6);
            let s = if h(q * 9 + 7) < 0.5 { 1.0 } else { -1.0 };
            let (c, n) = (turn.cos(), turn.sin());
            let off = |u: f32, v: f32| [cx + u * c + v * n, y + hy, cz - u * n + v * c];
            let mut big = Stone::new(off(-s * w * k * a, 0.0), [w * k * (1.0 - a), hy, d * k], turn, DIP, cuts, id);
            let mut small = Stone::new(off(s * w * k * (1.0 - a), -d * k * 0.14), [w * k * a, hy * 0.97, d * k * 0.88], turn + 0.05, DIP, cuts, id + 1);
            big.bevel = big.bevel.min(0.16); small.bevel = small.bevel.min(0.16);
            list.push(big); list.push(small);
        } else { let mut b = Stone::new([cx, y + hy, cz], [w * k, hy, d * k], turn, DIP, cuts, id); b.bevel = b.bevel.min(0.16); list.push(b); }
        y += t;
    }
}
/// Grass and heather that hold on where a bed leaves a ledge. `list` in the same metres as `m`.
fn ledge_grass(m: &mut Mesh, list: &[Stone], from: f32, n: usize, seed: u32) {
    let mut g = Rng::new(seed * 77 + 3);
    let t: Vec<[f32; 3]> = tops(list, 0.55).iter().map(|b| [(b.lo[0] + b.hi[0]) * 0.5, b.hi[1], (b.lo[2] + b.hi[2]) * 0.5]).filter(|p| p[1] > from).collect();
    if t.is_empty() { return; }
    for _ in 0..n {
        let p = t[g.u() as usize % t.len()];
        let s = g.range(0.45, 0.95);
        let c = lerp(hex(0x4f6b2e), hex(0xa79a4a), g.f());
        for _ in 0..2 { let q = [p[0] + g.s() * 0.3, p[1] + s * 0.30, p[2] + g.s() * 0.3]; crate::kit::tuft(m, q, norm([g.s(), 0.3, g.s()]), [0., 1., 0.], s, 0.0, c, BLADE); }
    }
}
/// Green film where soil gathers, ochre lichen up high; the same at every distance.
fn grown(m: &mut Mesh, high: f32, k: f32) {
    for q in 0..m.pos.len() {
        let (p, n) = (m.pos[q], m.nrm[q]);
        let c = [m.col[q][0], m.col[q][1], m.col[q][2]];
        let patch = grad(p[0] * 0.55 + 3.0, p[2] * 0.55 + p[1] * 0.2, 87, 0);
        let c = lerp(c, hex(0x66753f), k * smooth(0.55, 0.9, n[1]) * smooth(-0.12, 0.12, patch));
        let c = lerp(c, hex(0xb08d4e), 0.45 * smooth(0.55, 0.9, p[1] / high) * smooth(0.10, 0.30, grad(p[0] * 0.9, p[1] * 0.9 + p[2], 86, 0)));
        for e in 0..3 { m.col[q][e] = c[e]; }
    }
}
fn cliff_beds(seed: u32) -> Vec<Stone> {
    let mut g = Rng::new(seed * 57 + 3);
    let mut list = vec![];
    // x, z, half width, half depth, top, turn, overhang: one lord, two vassals, a few at the foot
    let cols: &[(f32, f32, f32, f32, f32, f32, f32)] = match seed % 3 {
        0 => &[(-0.6, -1.4, 3.4, 2.6, 12.6, 0.10, 1.16), (4.0, -1.0, 2.2, 2.3, 7.6, -0.18, 1.0), (-4.7, -0.7, 1.9, 2.2, 5.0, 0.3, 1.1), (1.7, 1.7, 1.5, 1.1, 2.6, 0.2, 1.0), (-2.4, 2.1, 1.2, 0.9, 1.3, -0.3, 1.0)],
        1 => &[(0.8, -1.2, 2.7, 2.4, 15.0, -0.12, 1.10), (-2.7, -0.4, 1.9, 2.0, 9.4, 0.2, 1.18), (3.9, 0.2, 1.5, 1.7, 5.4, -0.3, 1.0), (0.3, 1.9, 1.4, 1.0, 2.8, 0.1, 1.0)],
        _ => &[(-2.4, -1.4, 4.0, 2.4, 8.8, 0.06, 1.14), (3.4, -1.1, 2.6, 2.3, 6.4, -0.14, 1.08), (6.6, -0.2, 1.5, 1.8, 3.0, 0.3, 1.0), (0.8, 1.7, 1.8, 1.1, 2.2, -0.1, 1.0), (-5.6, 1.1, 1.5, 1.2, 1.8, 0.4, 1.0)],
    };
    for (q, (x, z, w, d, top, yaw, jut)) in cols.iter().enumerate() { mass(&mut list, *x, *z, *w, *d, -4.0, *top, *yaw, *jut, seed * 10 + q as u32 + 1); }
    for k in 0..7 { let s = g.range(0.30, 0.95); list.push(Stone::new([g.s() * 6.0, 0.05, 2.7 + g.f() * 1.8], [s * 1.3, s * 0.7, s], g.f() * 3.0, [DIP[0] + g.s() * 0.3, g.s() * 0.3], 7, seed * 700 + 680 + k)); }
    list
}
/// Crag 9 to 15 m high at scale `CRAG`; stands alone or leans on a slope behind it (-Z). Origin at the foot, 4 m go under.
pub fn cliff(seed: u32, lod: u8) -> Mesh {
    let list = cliff_beds(seed);
    let mut m = Mesh::default();
    stones(&mut m, &list, -4.0, lod, 80 + seed);
    grown(&mut m, 13.0, 0.85);
    if lod == 0 { ledge_grass(&mut m, &list, 1.0, 34, seed); }
    for p in &mut m.pos { *p = mul(*p, 1.0 / CRAG); }
    m
}
/// Sea stack at scale `CRAG`; origin on the water line, 3 m of it below. Weed and wet stone at the foot, pale crown.
/// 0 leaning tower with a heavy head, 1 pair with a gap, 2 low skerry
pub fn stack(seed: u32, lod: u8) -> Mesh {
    let mut list = vec![];
    let cols: &[(f32, f32, f32, f32, f32, f32, f32)] = match seed % 3 {
        0 => &[(0.0, 0.0, 2.2, 2.0, 12.0, 0.2, 1.22), (2.4, 0.7, 1.5, 1.4, 4.4, -0.2, 1.0), (-2.3, -0.3, 1.5, 1.5, 2.4, 0.4, 1.0), (0.4, 2.2, 1.5, 0.9, 1.1, 0.0, 1.0)],
        1 => &[(-1.7, 0.0, 1.8, 1.9, 8.4, 0.1, 1.16), (2.1, 0.5, 1.6, 1.6, 5.0, -0.2, 1.12), (0.2, 1.7, 1.8, 1.0, 1.6, 0.2, 1.0), (-4.1, 0.6, 1.4, 1.4, 1.5, 0.5, 1.0)],
        _ => &[(0.0, 0.0, 3.0, 2.0, 2.3, 0.1, 1.0), (3.4, 0.7, 1.9, 1.6, 1.1, -0.3, 1.0), (-3.3, -0.3, 1.9, 1.7, 1.5, 0.3, 1.0)],
    };
    for (q, (x, z, w, d, top, yaw, jut)) in cols.iter().enumerate() { mass(&mut list, *x, *z, *w, *d, -3.0, *top, *yaw, *jut, seed * 10 + q as u32 + 101); }
    let mut m = Mesh::default();
    stones(&mut m, &list, -3.0, lod, 120 + seed);
    grown(&mut m, 11.0, if seed % 3 == 2 { 0.0 } else { 0.6 });
    for (p, c) in m.pos.iter().zip(&mut m.col) {
        let y = p[1] + 0.35 * grad(p[0] * 0.8, p[2] * 0.8, 88, 0);
        let wet = 1.0 - smooth(0.55, 1.25, y);
        let weed = hex(0x2f4a36);
        let q = lerp([c[0], c[1], c[2]], [weed[0] * (0.4 + c[0]), weed[1] * (0.4 + c[1]), weed[2] * (0.4 + c[2])], wet * 0.92);
        let q = mul(q, 1.0 + 0.10 * smooth(1.7, 5.0, y));
        for k in 0..3 { c[k] = q[k]; }
    }
    if lod == 0 { ledge_grass(&mut m, &list, 3.5, if seed % 3 == 2 { 0 } else { 16 }, seed + 20); }
    for p in &mut m.pos { *p = mul(*p, 1.0 / CRAG); }
    m
}

// ------------------------------------------------------------------ where rocks lie

/// Loose stones, beds and crags over the whole land; stacks in the shallows. `l.rocks` keeps the loose stones,
/// other regions add theirs to it.
pub fn rocks(w: &World, l: &mut Layout, lane: &crate::tour::Lane) {
    let mut set: [Vec<Vec<Xf>>; 3] = [vec![vec![]; 3], vec![vec![]; 3], vec![vec![]; 3]];
    for k in 0..90_000i32 {
        let h = |s: u32| hashf(k, s as i32, 71);
        let (x, z) = ((h(1) - 0.5) * 10600.0, (h(2) - 0.5) * 10600.0);
        let y = w.height(x, z);
        if y < -7.0 || (y > 60.0 && y < 100.0 && dist(CITY, x, z) < 700.0) { continue; }
        let sl = w.slope(x, z);
        let shore = y < 3.0;
        let want = if y < -2.0 { 0.030 } else if shore { 0.16 } else if sl > 0.45 && sl < 1.4 { 0.30 } else if y > 100.0 { 0.05 } else { 0.006 };
        if h(3) > want || dist(CITY, x, z) < 640.0 && y > 100.0 || dist(VILLAGE, x, z) < 240.0 || dist(TEMPLE, x, z) < 50.0 || dist(LOTUS, x, z) < 420.0 || dist(LAKE, x, z) < 420.0 && y < 3.0 || w.splat_at(x, z)[1] > 0.4 && !shore { continue; }
        if lane.dist(x, z) < 6.0 || w.net.edge(x, z) < 4.0 || w.net.tunnel.over(x, z).is_some() { continue; }
        let big = h(4).powi(4);
        let v = k as usize % 3;
        let turn = h(5) * TAU;
        // downhill
        let g = [w.height(x - 4.0, z) - w.height(x + 4.0, z), w.height(x, z - 4.0) - w.height(x, z + 4.0)];
        let down = g[0].atan2(g[1]) + (h(6) - 0.5) * 0.5;
        let clear = lane.dist(x, z).min(w.net.edge(x, z));
        if y < -2.0 {
            // the sea keeps to its own level: the foot of a stack is hidden by water, not by sand
            let s = 0.45 + 0.9 * h(7) * h(7);
            if lane.dist(x, z) > 30.0 && dist(LIGHTHOUSE, x, z) > 60.0 { set[2][if y < -3.5 { v } else { 2 }].push(Xf::yaw([x, 0.0, z], turn, [CRAG * s; 3])); }
        } else if sl > 0.5 && y > 5.0 && h(8) < 0.42 && clear > 16.0 {
            let s = 0.35 + 0.55 * h(7) + 0.6 * big;
            // set back into the slope so that only its face stands out
            let d = [g[0], g[1]].map(|q| q / g[0].hypot(g[1]).max(1e-3));
            let (px, pz) = (x - d[0] * 1.5 * s, z - d[1] * 1.5 * s);
            set[1][v].push(Xf::yaw([px, w.height(px, pz) - 3.4 * s, pz], down, [CRAG * s * (0.9 + 0.3 * h(9)), CRAG * s * (0.75 + 0.5 * h(10)), CRAG * s]));
        } else if !shore && sl < 0.32 && h(8) < 0.35 {
            set[0][v].push(Xf::yaw([x, y - 0.30, z], down, [1.0; 3]));
        } else {
            let s = (0.55 + 5.0 * big) * if sl > 0.4 { 1.0 } else { 0.7 };
            l.rocks[v].at.push((Xf::yaw([x, y - s * 0.12, z], turn, [s * (0.8 + 0.5 * h(9)), s * (0.7 + 0.6 * h(10)), s]), [0.; 4]));
        }
    }
    // foreground rocks on the overlook crest
    let mut rng = Rng::new(4711);
    for k in 0..46 {
        let a = rng.f() * TAU;
        let r = 14.0 + 80.0 * rng.f();
        let (x, z) = (OVERLOOK.0 + a.cos() * r, OVERLOOK.1 + a.sin() * r);
        let s = rng.range(0.4, 1.7);
        if w.net.edge(x, z) < 3.0 { continue; }
        if k % 4 == 0 && w.slope(x, z) < 0.35 { set[0][k / 4 % 3].push(Xf::yaw([x, w.height(x, z) - 0.25, z], a, [1.; 3])); continue; }
        l.rocks[k % 3].at.push((Xf::yaw([x, w.height(x, z) - s * 0.1, z], a * 3.0, [s * 1.2, s * 0.8, s]), [0.; 4]));
    }
    let [beds, crags, stacks] = set;
    for x in crags.iter().flatten().chain(stacks.iter().flatten()) { let s = x.y[1] / CRAG; l.crags.push((x.o, 3.4 * x.z[0].hypot(x.z[2]) / CRAG, 11.0 * s)); }
    let three = |f: &dyn Fn(u8) -> Mesh, a: f32, b: f32, c: f32| vec![(f(0), a), (f(1), b), (f(2), c)];
    for (k, at) in beds.into_iter().enumerate() { l.sets.push(Set { name: "lajes", lod: three(&|q| slab(k as u32, q), 26.0, 85.0, 420.0), at, boxes: tops(&bed(k as u32), 0.8), chunk: 96.0, shadow: true, tune: vec![("moss", 0.10)] }); }
    for (k, at) in crags.into_iter().enumerate() { l.sets.push(Set { name: "penhascos", lod: three(&|q| cliff(k as u32, q), 48.0, 170.0, 2600.0), at, chunk: 128.0, shadow: true, tune: vec![("moss", 0.22)], ..Default::default() }); }
    for (k, at) in stacks.into_iter().enumerate() { l.sets.push(Set { name: "pilares", lod: three(&|q| stack(k as u32, q), 48.0, 170.0, 3600.0), at, chunk: 128.0, shadow: true, ..Default::default() }); }
}
/// Called once every region has laid its stones in `l.rocks`.
pub fn sets(_w: &World, l: &mut Layout) {
    for k in 0..3u32 {
        let at: Vec<Xf> = l.rocks[k as usize].at.iter().map(|q| q.0).collect();
        for x in &at { let r = x.x[0].hypot(x.x[2]).max(x.z[0].hypot(x.z[2])); if r > 2.4 { l.crags.push((x.o, r * 0.85, 0.6 * x.y[1])); } }
        l.sets.push(Set { name: "pedras", lod: vec![(boulder(k, 0), 24.0), (boulder(k, 1), 80.0), (boulder(k, 2), 520.0)], at, chunk: 64.0, shadow: true, tune: vec![("moss", 0.22)], ..Default::default() });
    }
    let _ = PI;
}

// ------------------------------------------------------------------ smiths, joiners

pub fn brass() -> C3 { hex(0xb58a45) }
fn sea_iron() -> C3 { hex(0x3d474c) }
/// dressed stone washed by salt
pub fn salt() -> C3 { hex(0xd8ccb4) }
fn rust(p: V3, c: C3, k: f32) -> C3 { lerp(c, hex(0x6a4431), k * smooth(-0.02, 0.32, grad(p[0] * 2.1 + p[1] * 1.7, p[2] * 2.1 - p[1] * 1.1, 611, 0))) }
fn len(a: V3) -> f32 { dot(a, a).sqrt() }
fn put(m: &mut Mesh, x: Xf, f: impl FnOnce(&mut Mesh)) { let mut q = Mesh::default(); f(&mut q); m.add(&q, x); }
/// Forged bar of rectangular section through points; `out` gives the direction of its depth `d` at a point.
pub fn bar(m: &mut Mesh, pts: &[V3], out: impl Fn(V3) -> V3, w: f32, d: f32, col: C3, lod: u8) {
    let was = m.mat;
    m.mat = PLAIN;
    let r: &[(f32, f32)] = if lod == 0 { &[(-0.5, -0.32), (-0.32, -0.5), (0.32, -0.5), (0.5, -0.32), (0.5, 0.32), (0.32, 0.5), (-0.32, 0.5), (-0.5, 0.32)] } else { &[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] };
    let n = r.len() as u32;
    let b = m.pos.len() as u32;
    for (k, p) in pts.iter().enumerate() {
        let t = norm(sub(pts[(k + 1).min(pts.len() - 1)], pts[k.saturating_sub(1)]));
        let x = norm(cross(out(*p), t));
        let z = cross(t, x);
        for q in 0..=n as usize { let (u, v) = r[q % n as usize]; let nn = norm(add(mul(x, u), mul(z, v))); let c = rust(add(*p, mul(x, u * 0.3)), col, 0.75); m.v(add(*p, add(mul(x, u * w), mul(z, v * d))), nn, [0.; 2], G0, c); }
    }
    for k in 0..pts.len() as u32 - 1 { for q in 0..n { let a = b + k * (n + 1) + q; face(m, a, a + 1, a + n + 1); face(m, a + 1, a + n + 2, a + n + 1); } }
    m.mat = was;
}
/// Part of a turned surface from angle a0 to a1; `inside` shows the hollow face. uv in layers of `metres`.
pub fn turn(m: &mut Mesh, prof: &[(f32, f32, C3)], a0: f32, a1: f32, seg: usize, inside: bool, mat: u8, metres: f32) {
    let was = m.mat;
    m.mat = mat;
    let f = if inside { -1.0 } else { 1.0 };
    let r0 = prof.iter().map(|p| p.0).fold(0.0, f32::max);
    let around = if (a1 - a0 - TAU).abs() < 1e-3 { (r0 * TAU / metres).round().max(1.0) } else { r0 * (a1 - a0) / metres };
    let mut l = 0.0;
    let b = m.pos.len() as u32;
    for k in 0..prof.len() {
        let (p, q) = (prof[k.saturating_sub(1)], prof[(k + 1).min(prof.len() - 1)]);
        if k > 0 { l += (prof[k].0 - prof[k - 1].0).hypot(prof[k].1 - prof[k - 1].1); }
        for s in 0..=seg { let u = s as f32 / seg as f32; let a = mix(a0, a1, u); let (sn, cs) = a.sin_cos(); let (dr, dy) = (q.0 - p.0, q.1 - p.1); m.v([sn * prof[k].0, prof[k].1, cs * prof[k].0], mul(norm([sn * dy, -dr, cs * dy]), f), [u * around, -l / metres], G0, prof[k].2); }
    }
    let w = seg as u32 + 1;
    for k in 0..prof.len() as u32 - 1 { for s in 0..seg as u32 { let a = b + k * w + s; face(m, a, a + 1, a + w); face(m, a + 1, a + w + 1, a + w); } }
    m.mat = was;
}
/// Turned leg, urn, candlestick: smooth profile around the vertical through `o`.
pub fn turned(m: &mut Mesh, o: V3, prof: &[(f32, f32)], seg: usize, col: C3, mat: u8) {
    let p: Vec<(f32, f32, C3)> = prof.iter().map(|q| (q.0, q.1, col)).collect();
    put(m, Xf::at(o), |q| turn(q, &p, 0.0, TAU, seg, false, mat, 2.4));
}
fn ring(r: f32, y: f32, a0: f32, a1: f32, n: usize) -> Vec<V3> { (0..=n).map(|k| { let a = mix(a0, a1, k as f32 / n as f32); [a.sin() * r, y, a.cos() * r] }).collect() }
/// Wrought balustrade along points (at floor height): slim bars with a knot, an S scroll between posts, a round rail on top.
pub fn railing(m: &mut Mesh, pts: &[V3], h: f32, scroll: bool, lod: u8) {
    let col = sea_iron();
    let copper = hex(0x7d5540);
    let up = |p: V3, y: f32| add(p, [0., y, 0.]);
    let top: Vec<(V3, f32)> = pts.iter().map(|p| (up(*p, h), 0.024)).collect();
    limb(m, &top, [6, 4, 3][lod as usize], copper, 0.0, PLAIN, 1.0, 1);
    let low: Vec<(V3, f32)> = pts.iter().map(|p| (up(*p, 0.10), 0.014)).collect();
    if lod < 2 { limb(m, &low, 4, col, 0.0, PLAIN, 1.0, 1); }
    if lod == 2 { for p in pts.iter().step_by(2) { limb(m, &[(*p, 0.03), (up(*p, h), 0.03)], 3, col, 0.0, PLAIN, 1.0, 1); } return; }
    for w in pts.windows(2) {
        let d = sub(w[1], w[0]);
        let l = len(d);
        let t = mul(d, 1.0 / l);
        limb(m, &[(up(w[0], -0.02), 0.022), (up(w[0], h), 0.018)], 5, col, 0.0, PLAIN, 1.0, 1);
        if lod == 1 { limb(m, &[(up(lerp(w[0], w[1], 0.5), 0.1), 0.014), (up(lerp(w[0], w[1], 0.5), h), 0.014)], 3, col, 0.0, PLAIN, 1.0, 1); continue; }
        if scroll {
            // two mirrored S curves that meet in the middle
            for s in [-1.0f32, 1.0] {
                let q = |x: f32, y: f32| (up(add(lerp(w[0], w[1], 0.5), mul(t, s * x * l)), y * h), 0.0095);
                limb(m, &[q(0.02, 0.12), q(0.24, 0.16), q(0.38, 0.30), q(0.31, 0.46), q(0.14, 0.55), q(0.06, 0.70), q(0.16, 0.87), q(0.33, 0.84), q(0.33, 0.71)], 3, col, 0.0, PLAIN, 1.0, 1);
            }
        } else {
            let n = (l / 0.145).round().max(1.0) as usize;
            for k in 1..n { let p = lerp(w[0], w[1], k as f32 / n as f32); limb(m, &[(up(p, 0.1), 0.009), (up(p, h * 0.62), 0.009), (up(p, h * 0.66), 0.019), (up(p, h * 0.70), 0.009), (up(p, h), 0.009)], 4, rust(p, col, 1.0), 0.0, PLAIN, 1.0, 1); }
        }
    }
}
/// Row of books from x0 to x1 on a shelf (front toward +Z at z): bundles of a few that belong together, some leaning, gaps filled by stacks and things.
pub fn books(m: &mut Mesh, x0: f32, x1: f32, y: f32, z: f32, room: f32, g: &mut Rng) {
    let dyes = [0x7a4236, 0x4a5a5c, 0x8f6c3e, 0x5a6048, 0x65493a, 0xa58c62, 0x4c4a4c, 0x74503e];
    let was = m.mat;
    let mut x = x0;
    let page = hex(0xcdbb94);
    let one = |m: &mut Mesh, f: Xf, w: f32, h: f32, d: f32, c: C3| {
        // rounded spine, two boards, paper on top
        m.mat = CLOTH;
        let p = |a: f32, b: f32, e: f32| f.p([a * w, b * h, e * d]);
        let i = m.pos.len() as u32;
        for (a, e, n) in [(-0.5f32, 0.0f32, [-0.8f32, 0., 0.6f32]), (0.0, 0.06, [0., 0., 1.]), (0.5, 0.0, [0.8, 0., 0.6])] { for b in [0.0f32, 0.80, 0.86, 1.0] { let band = b == 0.86; m.v(p(a, b, e), f.n(n), [a * w * 2.0, b * h * 1.0], G0, if band { mul(c, 1.35) } else if b == 0.0 { mul(c, 0.6) } else { c }); } }
        for a in 0..2u32 { for b in 0..3u32 { let q = i + a * 4 + b; face(m, q, q + 1, q + 4); face(m, q + 1, q + 5, q + 4); } }
        for s in [-0.5f32, 0.5] { let i = m.pos.len() as u32; for (b, e) in [(0.0, 0.0), (1.0, 0.0), (1.0, -1.0), (0.0, -1.0f32)] { m.v(p(s, b, e), f.n([s, 0., 0.]), [e * d, b * h], G0, mul(c, 0.8)); } face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3); }
        m.mat = PLAIN;
        let i = m.pos.len() as u32;
        for (a, e) in [(-0.5, 0.0), (0.5, 0.0), (0.5, -1.0), (-0.5, -1.0f32)] { m.v(p(a, 0.985, e), f.n([0., 1., 0.]), [0.; 2], G0, page); }
        face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3);
    };
    while x < x1 - 0.06 {
        let kind = g.f();
        if kind < 0.66 {
            let n = 4 + g.u() as usize % 6;
            let (h0, c0) = (room * g.range(0.62, 0.86), dyes[g.u() as usize % 8]);
            for k in 0..n {
                let w = g.range(0.032, 0.066);
                if x + w > x1 { break; }
                let h = h0 * g.range(0.90, 1.08).min(room * 0.92 / h0);
                let c = mul(hex(if g.f() < 0.7 { c0 } else { dyes[g.u() as usize % 8] }), g.range(0.85, 1.2));
                let lean = if k + 1 == n && g.f() < 0.6 { -0.16 } else { g.s() * 0.012 };
                let (s, q) = f32::sin_cos(lean);
                let zz = z - g.f() * 0.03;
                one(m, Xf { x: [q, s, 0.], y: [-s, q, 0.], z: [0., 0., 1.], o: [x + w * 0.5, y, zz] }, w, h, h * 0.72, c);
                x += w + 0.002 + lean.abs() * h * 0.5;
            }
            x += g.range(0.01, 0.05);
        } else if kind < 0.84 {
            // lying in a pile
            let w = g.range(0.22, 0.30).min(x1 - x);
            let mut yy = y;
            for _ in 0..2 + g.u() % 3 { let h = g.range(0.035, 0.07); if yy + h > y + room * 0.9 { break; } let c = mul(hex(dyes[g.u() as usize % 8]), g.range(0.85, 1.15)); one(m, Xf { x: [0., 1., 0.], y: [-1., 0., g.s() * 0.08], z: [0., 0., 1.], o: [x + w, yy + h * 0.5, z - 0.02 * g.f()] }, h, w * g.range(0.85, 1.0), 0.17, c); yy += h; }
            x += w + 0.03;
        } else {
            trinket(m, [x + 0.11, y, z - 0.12], g.u() % 5, g);
            x += 0.25;
        }
    }
    m.mat = was;
}
/// Small things of a study, 10 to 25 cm.
pub fn trinket(m: &mut Mesh, o: V3, kind: u32, g: &mut Rng) {
    let was = m.mat;
    match kind {
        // stoppered jar
        0 => { let c = [hex(0x4d6d64), hex(0x7a4a36), hex(0x9a8a62)][g.u() as usize % 3]; turned(m, o, &[(0.045, 0.0), (0.065, 0.02), (0.072, 0.09), (0.055, 0.14), (0.032, 0.16), (0.036, 0.175), (0.028, 0.18), (0.026, 0.20), (0.0, 0.205)], 9, c, PLAIN); }
        // hourglass
        1 => { for s in [0.0f32, 0.17] { turned(m, add(o, [0., s, 0.]), &[(0.055, 0.0), (0.06, 0.008), (0.055, 0.02), (0.0, 0.022)], 8, brass(), PLAIN); } turned(m, add(o, [0., 0.02, 0.]), &[(0.04, 0.0), (0.044, 0.03), (0.010, 0.072), (0.044, 0.12), (0.04, 0.15)], 8, hex(0xa9bfb4), PLAIN); for k in 0..3 { let a = k as f32 * TAU / 3.0; let p = add(o, [a.sin() * 0.05, 0.0, a.cos() * 0.05]); limb(m, &[(p, 0.005), (add(p, [0., 0.18, 0.]), 0.005)], 3, brass(), 0.0, PLAIN, 1.0, 1); } }
        // carved box
        2 => { m.mat = BEAM; block(m, Xf::yaw(o, g.s() * 0.4, [1.; 3]), [0.20, 0.11, 0.14], 0.012, 0.002, hex(0x7a5236), 0, g.u() % 99); m.mat = PLAIN; block(m, Xf::yaw(add(o, [0., 0.05, 0.072]), 0.0, [1.; 3]), [0.03, 0.035, 0.01], 0.003, 0.0, brass(), 1, 1); }
        // rolled charts standing in a pot
        3 => { turned(m, o, &[(0.06, 0.0), (0.075, 0.05), (0.068, 0.12), (0.07, 0.13), (0.0, 0.12)], 9, hex(0x6b4a38), PLAIN); for k in 0..4 { let a = k as f32 * 1.7; let p = add(o, [a.sin() * 0.03, 0.04, a.cos() * 0.03]); limb(m, &[(p, 0.016), (add(p, [a.sin() * 0.05, g.range(0.18, 0.26), a.cos() * 0.05]), 0.016)], 6, hex(0xd2be90), 0.0, PLAIN, 1.0, 1); } }
        // little sky sphere
        _ => { turned(m, o, &[(0.05, 0.0), (0.045, 0.012), (0.012, 0.03), (0.010, 0.07)], 8, brass(), PLAIN); for q in 0..3 { let t = Xf::along(add(o, [0., 0.145, 0.]), [[0., 1., 0.], [1., 0.3, 0.2], [0.2, 0.5, 1.]][q], [1.; 3]); let p: Vec<(V3, f32)> = (0..=12).map(|k| { let a = k as f32 / 12.0 * TAU; (t.p([a.sin() * 0.075, 0., a.cos() * 0.075]), 0.005) }).collect(); limb(m, &p, 4, brass(), 0.0, PLAIN, 1.0, 1); } m.mat = PLAIN; m.blob(add(o, [0., 0.145, 0.]), [0.026; 3], 7, hex(0x4d6f7a), 0.0, 1); }
    }
    m.mat = was;
}
/// Tall bookcase, 1.9 m wide and 2.75 m high, front toward +Z, back at z = -0.24: cupboards, a deep counter, four shelves, cornice.
pub fn bookcase(m: &mut Mesh, lod: u8, seed: u32) {
    let c = hex(0x8a6444);
    let mut g = Rng::new(seed * 37 + 5);
    let w = 1.9f32;
    let was = m.mat;
    m.mat = PLANKS;
    let i = m.pos.len() as u32;
    for (x, y, k) in [(-w * 0.5, 0.0, 0.5), (w * 0.5, 0.0, 0.5), (w * 0.5, 2.7, 0.42), (-w * 0.5, 2.7, 0.42f32)] { m.v([x, y, -0.22], [0., 0., 1.], [0.; 2], G0, mul(c, k)); }
    face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3);
    m.mat = BEAM;
    let b = |m: &mut Mesh, o: V3, s: V3, k: f32, q: u32| block(m, Xf::at(o), s, 0.012, 0.004, mul(c, k), lod.min(1), seed * 60 + q);
    for s in [-1.0f32, 1.0] { b(m, [s * (w * 0.5 - 0.035), 0.0, -0.03], [0.07, 2.72, 0.40], 1.0, 1 + (s > 0.0) as u32); }
    b(m, [0., 0.82, 0.08], [w + 0.04, 0.06, 0.66], 1.25, 3);
    b(m, [0., 0.0, 0.06], [w - 0.14, 0.80, 0.50], 0.72, 4);
    for (k, y) in [1.30f32, 1.70, 2.08, 2.42].into_iter().enumerate() { b(m, [0., y, -0.05], [w - 0.13, 0.035, 0.34], 1.12, 5 + k as u32); }
    b(m, [0., 2.70, 0.0], [w + 0.10, 0.10, 0.50], 0.95, 10);
    if lod > 0 { m.mat = was; return; }
    b(m, [0., 2.80, 0.02], [w + 0.18, 0.05, 0.58], 1.05, 11);
    // cupboard doors with strap hinges
    for s in [-1.0f32, 1.0] {
        m.mat = PLANKS;
        block(m, Xf::at([s * 0.44, 0.08, 0.315]), [0.80, 0.66, 0.03], 0.01, 0.002, mul(c, 1.02), 0, seed * 60 + 20 + (s > 0.0) as u32);
        m.mat = PLAIN;
        for y in [0.20f32, 0.60] { bar(m, &[[s * 0.83, y, 0.335], [s * 0.60, y, 0.335], [s * 0.50, y + 0.03, 0.335]], |_| [0., 0., 1.], 0.03, 0.012, sea_iron(), 1); }
        turned(m, [s * 0.10, 0.44, 0.34], &[(0.018, -0.01), (0.02, 0.01), (0.0, 0.02)], 6, brass(), PLAIN);
    }
    // pointed arch of thin wood over the shelves
    m.mat = BEAM;
    let p: Vec<V3> = (0..=8).map(|k| { let t = k as f32 / 4.0 - 1.0; [t * (w * 0.5 - 0.08), 2.42 + 0.26 * crate::kit::ogive(t), 0.13] }).collect();
    crate::kit::bent(m, &p, [0., 0., 1.], 0.06, 0.035, mul(c, 1.1), 0, seed);
    let hw = w * 0.5 - 0.09;
    for (y, h) in [(0.90f32, 0.36f32), (1.335, 0.33), (1.735, 0.31), (2.115, 0.27), (2.455, 0.20)] { if y == 0.90 { continue; } books(m, -hw, hw, y, 0.07, h, &mut g); }
    // counter: a few books at the back, papers, candle
    books(m, -hw, -hw + 0.7, 0.88, 0.0, 0.34, &mut g);
    for k in 0..4 { m.mat = PLAIN; let t = g.s() * 0.8; block(m, Xf::yaw([0.05 + 0.2 * k as f32, 0.88 + 0.004 * k as f32, 0.18 + 0.06 * g.s()], t, [1.; 3]), [0.21, 0.004, 0.29], 0.001, 0.0, mul(hex(0xd9c79c), g.range(0.85, 1.05)), 1, 1); }
    trinket(m, [0.72, 0.88, 0.05], seed % 5, &mut g);
    trinket(m, [0.40, 0.88, -0.05], (seed + 2) % 5, &mut g);
    m.mat = was;
}
/// Wax candle in a brass dish with a flame that never goes out.
pub fn candle(m: &mut Mesh, o: V3, h: f32) {
    turned(m, o, &[(0.0, 0.0), (0.07, 0.0), (0.08, 0.02), (0.03, 0.022), (0.03, 0.05), (0.0, 0.05)], 10, brass(), PLAIN);
    turned(m, add(o, [0., 0.04, 0.]), &[(0.024, 0.0), (0.022, h), (0.012, h + 0.004), (0.0, h - 0.004)], 7, hex(0xe6d7b0), PLAIN);
    let b = m.uv2.len();
    turned(m, add(o, [0., 0.05 + h, 0.]), &[(0.0, 0.0), (0.011, 0.018), (0.008, 0.035), (0.0, 0.062)], 6, hex(0xffc878), PLAIN);
    for u in &mut m.uv2[b..] { u[0] = 2.2; }
}
/// Joined chair, seat at 0.46 m, front toward +Z.
pub fn chair(m: &mut Mesh, x: Xf, lod: u8) {
    let c = hex(0x7d5238);
    let post = |m: &mut Mesh, a: V3, b: V3, w: f32, d: f32, s: u32| crate::kit::post(m, a, b, w, d, c, lod, s);
    put(m, x, |q| {
        for s in [-1.0f32, 1.0] {
            post(q, [s * 0.23, 0.0, 0.22], [s * 0.21, 0.44, 0.20], 0.05, 0.05, 31);
            post(q, [s * 0.21, 0.0, -0.26], [s * 0.20, 0.46, -0.20], 0.05, 0.05, 32);
            post(q, [s * 0.20, 0.44, -0.20], [s * 0.21, 1.10, -0.33], 0.05, 0.04, 33);
            post(q, [s * 0.22, 0.17, 0.21], [s * 0.21, 0.17, -0.23], 0.03, 0.03, 34);
            post(q, [s * 0.215, 0.40, 0.19], [s * 0.205, 0.40, -0.20], 0.03, 0.06, 35);
        }
        post(q, [-0.22, 0.24, 0.215], [0.22, 0.24, 0.215], 0.03, 0.035, 36);
        post(q, [-0.21, 0.40, 0.20], [0.21, 0.40, 0.20], 0.06, 0.03, 37);
        q.mat = BEAM;
        block(q, Xf::at([0., 0.43, 0.0]), [0.50, 0.035, 0.48], 0.014, 0.004, mul(c, 1.15), lod, 38);
        for (y, z, h) in [(0.66f32, -0.245f32, 0.07f32), (0.82, -0.275, 0.07), (0.98, -0.305, 0.13)] { let p: Vec<V3> = (0..=4).map(|k| { let t = k as f32 / 2.0 - 1.0; [t * 0.20, y + 0.02 * (1.0 - t * t), z - 0.03 * (1.0 - t * t)] }).collect(); crate::kit::bent(q, &p, [0., 0.15, 1.], h, 0.02, mul(c, 1.08), lod, 39); crate::kit::bent(q, &p, [0., -0.15, -1.], h, 0.02, mul(c, 0.9), lod, 40); }
    });
}
/// Parchment chart 1.5 x 1.1 m in the XZ plane, facing +Y, drawn in ink: coast, soundings, rose of eight points.
pub fn chart(m: &mut Mesh, w: f32, h: f32, lod: u8) {
    let (nu, nv) = if lod == 0 { (64, 46) } else { (12, 8) };
    let was = m.mat;
    m.mat = PLAIN;
    let ink = hex(0x6b4a2c);
    let col = |u: f32, v: f32| {
        let land = fbm(u * 2.6 + 3.0, v * 2.0 + 1.0, 4, 621) + 0.55 * ((u - 0.30).abs().max((v - 0.55).abs()) - 0.34);
        let mut c = lerp(hex(0xe3cf9a), hex(0xd0b47a), 0.5 + 0.9 * fbm(u * 5.0, v * 5.0, 3, 622));
        if land < 0.0 { c = lerp(c, hex(0xb79a63), 0.45); }
        let shore = 1.0 - smooth(0.006, 0.024, land.abs());
        c = lerp(c, ink, shore * 0.85);
        // ripples off the coast, ridges inland
        if land > 0.03 && land < 0.13 { c = lerp(c, ink, 0.28 * smooth(0.5, 0.9, (land * 130.0).sin())); }
        if land < -0.10 { c = lerp(c, ink, 0.45 * smooth(0.12, 0.2, grad(u * 34.0, v * 17.0, 623, 0))); }
        let (x, y) = ((u - 0.80) * w, (v - 0.74) * h);
        let (r, a) = (x.hypot(y), y.atan2(x));
        let ray = (a * 4.0).cos().abs();
        if r < 0.155 { let s = 0.145 * (0.32 + 0.68 * ray.powi(5)); if r < s { c = lerp(c, hex(0x7a2f28), 0.8); } if (r - 0.15).abs() < 0.012 { c = lerp(c, ink, 0.8); } }
        let e = (u.min(1.0 - u) * w).min(v.min(1.0 - v) * h);
        if (e - 0.045).abs() < 0.010 { c = lerp(c, ink, 0.7); }
        // stains and thumbed rim
        mul(c, 1.0 - 0.22 * (1.0 - smooth(0.0, 0.05, e)) - 0.10 * smooth(0.2, 0.3, fbm(u * 3.0, v * 3.0, 2, 624)))
    };
    let curl = |u: f32, v: f32| { let q = |t: f32| (t.abs() * 2.0 - 0.72).max(0.0).powi(2); 0.55 * q(u - 0.5) * (0.4 + v) + 0.35 * q(v - 0.5) * u };
    for s in [1.0f32, -1.0] { let k = if s > 0.0 { 1 } else { 6 }; crate::kit::skin(m, nu / k, nv / k, |_, _| [0.; 2], [0., s, 0.], |u, v| if s > 0.0 { col(u, v) } else { hex(0xb79f6e) }, |u, v| [(u - 0.5) * w, 0.008 + curl(u, v), (0.5 - v) * h]); }
    m.mat = was;
}
/// Working table with a sloping board and the great chart on it; the sitter is on the -Z side.
pub fn chart_table(m: &mut Mesh, x: Xf, lod: u8) {
    let c = hex(0x7a5538);
    put(m, x, |q| {
        q.mat = BEAM;
        for k in 0..4 { block(q, Xf::at([0., 0.70, -0.405 + 0.27 * k as f32]), [2.15, 0.06, 0.262], 0.016, 0.005, mul(c, [1.1, 0.98, 1.05, 0.94][k]), lod, 50 + k as u32); }
        for s in [-1.0f32, 1.0] {
            // splayed trestles with a curved brace
            for z in [-1.0f32, 1.0] { crate::kit::post(q, [s * 0.90, 0.0, z * 0.46], [s * 0.82, 0.70, z * 0.34], 0.085, 0.075, mul(c, 0.8), lod, 54); }
            crate::kit::post(q, [s * 0.88, 0.16, -0.42], [s * 0.88, 0.16, 0.42], 0.06, 0.09, mul(c, 0.8), lod, 55);
            if lod == 0 { let p: Vec<V3> = (0..=5).map(|k| { let t = k as f32 / 5.0; [s * (0.84 - 0.42 * t), 0.34 + 0.34 * t.sqrt(), 0.0] }).collect(); crate::kit::bent(q, &p, [0., 0., 1.], 0.06, 0.05, mul(c, 0.85), 0, 56); crate::kit::bent(q, &p, [0., 0., -1.], 0.06, 0.05, mul(c, 0.85), 0, 57); }
        }
        crate::kit::post(q, [-0.86, 0.17, 0.0], [0.86, 0.17, 0.0], 0.07, 0.10, mul(c, 0.8), lod, 58);
        if lod == 0 { q.mat = BEAM; block(q, Xf::at([-0.35, 0.56, -0.48]), [0.62, 0.13, 0.05], 0.01, 0.003, mul(c, 0.9), 0, 59); turned(q, [-0.35, 0.60, -0.51], &[(0.02, 0.0), (0.022, 0.02), (0.0, 0.03)], 7, brass(), PLAIN); }
        // the board
        let t = Xf { x: [1., 0., 0.], y: [0., 0.70, -0.714], z: [0., 0.714, 0.70], o: [0.05, 0.80, -0.34] };
        put(q, t, |b| {
            b.mat = BEAM;
            for k in 0..5 { block(b, Xf::at([0., 0., 0.10 + 0.235 * k as f32]), [1.66, 0.035, 0.230], 0.008, 0.002, mul(hex(0x8f6a45), 0.92 + 0.05 * (k % 3) as f32), lod, 60 + k as u32); }
            block(b, Xf::at([0., 0.035, -0.01]), [1.66, 0.04, 0.045], 0.01, 0.002, c, lod, 66);
            put(b, Xf { x: [-1., 0., 0.], y: [0., 1., 0.], z: [0., 0., -1.], o: [0.0, 0.037, 0.585] }, |s| chart(s, 1.5, 1.06, lod));
            // brass weights
            if lod == 0 { for (x, z) in [(-0.68f32, 1.05f32), (0.66, 1.06), (-0.70, 0.12)] { turned(b, [x, 0.045, z], &[(0.035, 0.0), (0.038, 0.012), (0.012, 0.03), (0.016, 0.045), (0.0, 0.05)], 9, brass(), PLAIN); } }
        });
        for s in [-1.0f32, 1.0] { crate::kit::post(q, [s * 0.55, 0.74, 0.40], [s * 0.55, 1.42, 0.30], 0.05, 0.05, c, lod, 67); }
        if lod == 0 {
            let mut g = Rng::new(77);
            put(q, Xf::yaw([-0.86, 0.76, -0.28], 0.5, [1.; 3]), |b| books(b, -0.05, 0.22, 0.0, 0.0, 0.06, &mut g));
            candle(q, [0.97, 0.76, -0.30], 0.16);
            turned(q, [-0.90, 0.76, 0.05], &[(0.04, 0.0), (0.045, 0.02), (0.03, 0.06), (0.018, 0.065), (0.0, 0.05)], 8, hex(0x2f3a48), PLAIN);
            limb(q, &[([-0.90, 0.80, 0.05], 0.004), ([-0.86, 0.95, 0.10], 0.004), ([-0.80, 1.08, 0.17], 0.012), ([-0.76, 1.14, 0.21], 0.002)], 4, hex(0xe8e2d2), 0.0, PLAIN, 1.0, 1);
            for k in 0..3 { let z = 0.12 + 0.10 * k as f32; limb(q, &[([0.92, 0.79, z], 0.028), ([1.02, 0.79, z - 0.5], 0.028)], 8, mul(hex(0xd2be90), 0.9 + 0.08 * k as f32), 0.0, PLAIN, 1.0, 1); }
        }
    });
}
/// Brass spyglass on a wooden tripod, pointing along +Z.
pub fn spyglass(m: &mut Mesh, x: Xf, lod: u8) {
    if lod > 0 { return; }
    put(m, x, |q| {
        for k in 0..3 { let a = k as f32 * TAU / 3.0 + 0.5; crate::kit::post(q, [a.sin() * 0.42, 0.0, a.cos() * 0.42], [a.sin() * 0.05, 1.22, a.cos() * 0.05], 0.035, 0.03, hex(0x6a4530), 0, 70 + k); }
        turned(q, [0., 1.20, 0.], &[(0.06, 0.0), (0.07, 0.03), (0.03, 0.05), (0.03, 0.12)], 10, brass(), PLAIN);
        let f = |t: f32| [0., 1.36 + 0.16 * t, t];
        limb(q, &[(f(-0.52), 0.0), (f(-0.52), 0.032), (f(-0.44), 0.034), (f(-0.43), 0.026), (f(-0.10), 0.026), (f(-0.09), 0.036), (f(-0.06), 0.036), (f(-0.05), 0.033), (f(0.36), 0.036), (f(0.37), 0.046), (f(0.42), 0.046), (f(0.43), 0.041), (f(0.72), 0.045), (f(0.73), 0.054), (f(0.80), 0.054), (f(0.80), 0.03)], 12, brass(), 0.0, PLAIN, 1.0, 1);
    });
}

// ------------------------------------------------------------------ the lighthouse

pub const LAMP_FLOOR: f32 = 37.0;
/// Gap in the glazing that leads out to the gallery.
const LAMP_DOOR: f32 = -0.9817;
/// Well of the winding stair.
const WELL: [f32; 3] = [0.0, 3.42, 1.0];
fn shaft_r(y: f32) -> f32 { if y < 3.6 { mix(7.5, 6.9, y / 3.6) } else { mix(6.6, 5.0, ((y - 3.6) / 29.4).clamp(0.0, 1.0).powf(0.85)) } }

pub fn lighthouse_boxes() -> Vec<Bx> {
    let y = LAMP_FLOOR;
    let mut b = vec![];
    let at = |a: f32, r: f32| [a.sin() * r, y, a.cos() * r];
    for k in 0..16 { let a = (k as f32 + 0.5) / 16.0 * TAU; if ((a - LAMP_DOOR + PI).rem_euclid(TAU) - PI).abs() < 0.1 { continue; } let c = at(a, 5.55); b.push(Bx::span([c[0] - 0.72, y - 1.0, c[2] - 0.72], [c[0] + 0.72, y + 1.0, c[2] + 0.72])); }
    for k in 0..36 { let c = at(k as f32 / 36.0 * TAU, 7.85); b.push(Bx::span([c[0] - 0.45, y - 0.5, c[2] - 0.45], [c[0] + 0.45, y + 1.05, c[2] + 0.45])); }
    b.push(Bx::span([-5.6, y - 2.0, -5.6], [5.6, y + 0.03, 5.6]));
    for s in [-1.0f32, 1.0] { b.push(Bx::span([s * 5.6, y - 2.0, -5.4], [s * 7.6, y + 0.03, 5.4])); b.push(Bx::span([-5.4, y - 2.0, s * 5.6], [5.4, y + 0.03, s * 7.6])); }
    for k in 0..5 { let c = at(PI + (k as f32 - 2.0) * 0.42, 4.78); b.push(Bx::span([c[0] - 0.75, y, c[2] - 0.5], [c[0] + 0.75, y + 2.6, c[2] + 0.5])); }
    let d = at(0.9, 2.72);
    b.push(Bx::span([d[0] - 0.75, y, d[2] - 0.75], [d[0] + 0.75, y + 0.95, d[2] + 0.75]));
    b.push(Bx::span([WELL[0] - 1.0, y, WELL[1] - 0.7], [WELL[0] + 1.0, y + 1.0, WELL[1] + 0.7]));
    b.push(Bx::span([WELL[0] - 0.7, y, WELL[1] - 1.0], [WELL[0] + 0.7, y + 1.0, WELL[1] + 1.0]));
    b
}

pub fn lighthouse(lod: u8) -> Mesh {
    let mut p = Mesh::default();
    let m = &mut p;
    let y = LAMP_FLOOR;
    let at = |a: f32, r: f32, yy: f32| [a.sin() * r, yy, a.cos() * r];
    let seg = [40, 24, 12][lod as usize];
    // ---- shaft of dressed stone, battered foot, string courses
    let st = salt();
    let mut prof: Vec<(f32, f32, C3)> = vec![(7.7, -9.0, mul(st, 0.55)), (7.6, 0.0, mul(st, 0.62)), (7.55, 1.0, mul(st, 0.80)), (7.35, 1.15, mul(st, 1.05))];
    let n = [16, 8, 3][lod as usize];
    for k in 0..=n { let yy = mix(1.2, 36.6, k as f32 / n as f32); prof.push((shaft_r(yy) - 0.05, yy, st)); }
    turn(m, &prof, 0.0, TAU, seg, false, RUBBLE, 2.8);
    for (i, yy) in [3.6f32, 14.0, 24.0, 33.2].into_iter().enumerate() { if lod < 2 || i % 3 == 0 { let r = shaft_r(yy); let c = mul(st, 1.06); turn(m, &[(r - 0.1, yy - 0.42, mul(st, 0.6)), (r + 0.10, yy - 0.30, mul(st, 0.7)), (r + 0.26, yy - 0.10, c), (r + 0.28, yy + 0.10, c), (r - 0.1, yy + 0.26, c)], 0.0, TAU, seg, false, RUBBLE, 2.8); } }
    // stains: green at the foot, rust and soot under the gallery
    for k in 0..m.pos.len() {
        let q = m.pos[k];
        let a = q[0].atan2(q[2]);
        let run = grad(a.sin() * 9.0 + 4.0, a.cos() * 9.0, 631, 0);
        let c = m.col[k];
        let mut c = [c[0], c[1], c[2]];
        c = lerp(c, [c[0] * 0.55, c[1] * 0.68, c[2] * 0.58], (1.0 - smooth(0.5, 9.0, q[1] - 5.0 * run)) * 0.8);
        c = lerp(c, [c[0] * 0.66, c[1] * 0.52, c[2] * 0.42], smooth(15.0, 33.0, q[1] + 9.0 * run) * smooth(0.02, 0.25, run) * 0.7);
        for e in 0..3 { m.col[k][e] = c[e]; }
    }
    for k in 0..4 { let a = k as f32 * PI * 0.5 + PI * 0.25; let r = shaft_r(0.0) - 0.15; crate::kit::buttress(m, at(a, r, -1.5), at(a, 1.0, 0.0), 1.3, 1.5, 8.5, mul(st, 0.92), lod); }
    // windows climb with the stair
    for k in 0..8 { let yy = 6.0 + 3.35 * k as f32; let a = 0.7 + k as f32 * 1.02; let r = shaft_r(yy + 0.8) + 0.02; crate::kit::window(m, at(a, r, yy), [a.cos(), 0., -a.sin()], 0.95, 1.75, 0.85, false, lod, 40 + k); }
    // porch
    let r = shaft_r(1.5);
    put(m, Xf::yaw(at(PI, r + 0.25, 0.35), PI, [1.; 3]), |q| {
        q.mat = ROCK;
        for s in [-1.0f32, 1.0] { block(q, Xf::at([s * 1.25, -3.0, 0.0]), [0.85, 5.6, 1.7], 0.06, 0.02, mul(st, 0.95), lod, 80 + (s > 0.0) as u32); }
        block(q, Xf::at([0., 2.55, -0.35]), [3.3, 1.5, 1.0], 0.05, 0.02, mul(st, 0.92), lod, 82);
        crate::kit::doorway(q, [0., 0., 0.18], 1.35, 2.25, 0.85, true, lod, 83);
        q.mat = PLANKS;
        block(q, Xf::at([0., 0., 0.02]), [1.40, 2.35, 0.12], 0.01, 0.004, hex(0x4c3a30), lod, 84);
        for y in [0.5f32, 1.8] { if lod == 0 { bar(q, &[[-0.62, y, 0.10], [0.1, y, 0.10], [0.3, y + 0.10, 0.10], [0.42, y + 0.02, 0.10]], |_| [0., 0., 1.], 0.07, 0.02, sea_iron(), 0); } }
        for k in 0..3 { let t = k as f32; q.mat = ROCK; block(q, Xf::at([0., -3.0, 1.15 + 0.38 * t]), [2.7 + 0.5 * t, 2.98 - 0.17 * t, 0.7], 0.05, 0.02, mul(st, 1.0 - 0.05 * t), lod, 86 + k as u32); }
        for s in [-1.0f32, 1.0] { plate(q, [s * 1.95, 3.55, 0.95], [s * 1.95, 3.55, -1.1], [0., 5.1, -1.1], [0., 5.1, 0.95], [s * 0.7, 0.7, 0.], mul(crate::kit::slate(), 1.0), SLATE); plate(q, [s * 1.95, 3.45, 0.95], [s * 1.95, 3.45, -1.1], [0., 5.0, -1.1], [0., 5.0, 0.95], [-s * 0.7, -0.7, 0.], hex(0x4a3a2e), PLANKS); plate(q, [s * 1.95, 3.40, 0.95], [s * 1.95, 3.55, 0.95], [0., 5.1, 0.95], [0., 4.90, 0.95], [0., 0., 1.], mul(st, 1.05), ROCK); }
        plate(q, [-1.8, 3.4, 0.55], [1.8, 3.4, 0.55], [0.02, 4.9, 0.55], [-0.02, 4.9, 0.55], [0., 0., 1.], mul(st, 0.85), STONES);
        block(q, Xf::at([0., 3.0, 0.2]), [3.4, 0.5, 1.2], 0.05, 0.01, mul(st, 1.02), lod, 90);
    });
    // ---- gallery on corbels
    let nc = [32, 24, 0][lod as usize];
    for k in 0..nc { let a = k as f32 / nc as f32 * TAU; crate::kit::corbel(m, at(a, shaft_r(33.0) - 0.05, y - 0.62), at(a, 1.0, 0.0), 0.42, 2.45, 2.3, RUBBLE, mul(st, 0.92)); }
    turn(m, &[(5.0, y - 0.70, mul(st, 0.42)), (7.75, y - 0.66, mul(st, 0.52)), (7.95, y - 0.55, mul(st, 0.9)), (8.05, y - 0.30, st), (8.12, y - 0.12, mul(st, 1.08)), (8.0, y, mul(st, 1.1)), (7.4, y + 0.01, mul(st, 0.85))], 0.0, TAU, seg, false, RUBBLE, 2.8);
    railing(m, &ring(7.86, y, 0.0, TAU, [36, 28, 16][lod as usize]), 1.06, true, lod);
    if lod > 0 { floor(m, lod); }
    // ---- iron cage
    let ribs = 16usize;
    let c = sea_iron();
    let r = 5.6f32;
    let away = |p: V3| norm([p[0], 0.0, p[2]]);
    let rib = [(r, 0.0f32), (r, 2.3), (r, 4.2), (r + 0.02, 4.45)];
    for k in 0..ribs {
        if lod == 2 && k % 2 == 1 { continue; }
        let (a, b) = (k as f32 / ribs as f32 * TAU, (k + 1) as f32 / ribs as f32 * TAU);
        let mid = (a + b) * 0.5;
        bar(m, &rib.map(|q| at(a, q.0, y + q.1)), away, 0.10, 0.20, c, lod);
        if lod == 0 {
            // a slimmer mullion bolted to each side, collars at the crossings
            for s in [-1.0f32, 1.0] { let d = a + s * 0.018; bar(m, &[at(d, r - 0.07, y), at(d, r - 0.07, y + 4.2)], away, 0.035, 0.06, mul(c, 0.8), 1); }
            for yy in [0.96f32, 2.3, 4.2] { bar(m, &[at(a, r, y + yy - 0.10), at(a, r, y + yy + 0.10)], away, 0.17, 0.27, mul(c, 0.9), 0); }
            for q in 0..3 { turned(m, add(at(a, r - 0.115, y + 0.6 + 1.3 * q as f32), [0., 0., 0.]), &[(0.0, -0.016), (0.018, 0.0), (0.0, 0.016)], 5, mul(c, 1.3), PLAIN); }
        }
        let door = ((mid - LAMP_DOOR + PI).rem_euclid(TAU) - PI).abs() < 0.1;
        for (yy, w, d) in [(2.3f32, 0.07f32, 0.10f32), (4.2, 0.16, 0.22), (0.04, 0.14, 0.24)] { if yy < 1.0 && door || lod == 2 && yy < 4.0 { continue; } bar(m, &[at(a, r, y + yy), at(mid, r * 1.003, y + yy), at(b, r, y + yy)], away, w, d, c, lod); }
        if lod == 0 {
            // panes with rounded upper corners
            for (e, s) in [(a, 1.0f32), (b, -1.0)] { for (y0, rr) in [(4.12f32, 0.42f32), (2.26, 0.26)] {
                if door && y0 < 3.0 { continue; }
                let q = |t: f32| { let g = t * PI * 0.5; at(e + s * (0.012 + rr / r * (1.0 - g.sin())), r, y + y0 - rr * (1.0 - g.cos())) };
                for (n, o) in [(mul(away(at(e, 1.0, 0.0)), 1.0), 0.03f32), (mul(away(at(e, 1.0, 0.0)), -1.0), -0.03)] {
                    let i = m.pos.len() as u32;
                    m.mat = PLAIN;
                    let sh = |p: V3| add(p, mul(away(p), o));
                    m.v(sh(at(e, r, y + y0 + 0.02)), n, [0.; 2], G0, c);
                    for t in 0..=6 { m.v(sh(q(t as f32 / 6.0)), n, [0.; 2], G0, mul(c, 1.1)); }
                    for t in 1..7 { face(m, i, i + t, i + t + 1); }
                }
                let p: Vec<(V3, f32)> = (0..=6).map(|t| (q(t as f32 / 6.0), 0.022)).collect();
                limb(m, &p, 4, c, 0.0, PLAIN, 1.0, 1);
            } }
        }
        if door && lod == 0 {
            // leaf of the gallery door, standing open outwards
            put(m, Xf::yaw(at(a, r + 0.06, y + 0.04), a + 0.35, [1.; 3]), |q| {
                let o = |_: V3| [1.0f32, 0., 0.];
                bar(q, &[[0., 0., 0.0], [0., 2.18, 0.0]], o, 0.07, 0.05, c, 0); bar(q, &[[0., 0., 1.5], [0., 2.18, 1.5]], o, 0.07, 0.05, c, 0);
                for yy in [0.03f32, 0.9, 2.15] { bar(q, &[[0., yy, 0.0], [0., yy, 1.5]], o, 0.07, 0.04, c, 0); }
                bar(q, &[[0., 0.05, 0.75], [0., 2.15, 0.75]], o, 0.04, 0.03, c, 0);
                q.mat = PLANKS; block(q, Xf::at([0., 0.05, 0.75]), [0.03, 0.84, 1.42], 0.008, 0.002, hex(0x5e4636), 0, 95);
                turned(q, [0.06, 1.0, 1.38], &[(0.0, -0.04), (0.02, -0.02), (0.02, 0.02), (0.0, 0.04)], 6, brass(), PLAIN);
            });
        }
    }
    dome(m, lod);
    lens(m, lod);
    p
}
/// What stands in the lantern room; hung apart so that it is only drawn near.
pub fn study(lod: u8) -> Mesh {
    let mut p = Mesh::default();
    let m = &mut p;
    let y = LAMP_FLOOR;
    let at = |a: f32, r: f32, yy: f32| [a.sin() * r, yy, a.cos() * r];
    let away = |p: V3| norm([p[0], 0.0, p[2]]);
    if lod == 0 {
        floor(m, 0);
        for k in 0..16 { let (a, b) = (k as f32 / 16.0 * TAU, (k + 1) as f32 / 16.0 * TAU); let mid = (a + b) * 0.5; if ((mid - LAMP_DOOR + PI).rem_euclid(TAU) - PI).abs() < 0.1 || ((mid - PI + PI).rem_euclid(TAU) - PI).abs() < 1.05 { continue; } railing(m, &ring(5.36, y + 0.03, a, b, 3), 0.94, false, 0); }
    }
    // boarded wall behind the shelves
    turn(m, &[(5.42, y, hex(0x4a3a30)), (5.42, y + 2.98, hex(0x5a4738))], PI - 1.14, PI + 1.14, 14, true, PLANKS, 2.0);
    turn(m, &[(5.46, y, hex(0x5a4738)), (5.46, y + 2.98, hex(0x5a4738))], PI - 1.14, PI + 1.14, 14, false, PLANKS, 2.0);
    for k in 0..5 { let a = PI + (k as f32 - 2.0) * 0.42; put(m, Xf::yaw(at(a, 4.98, y + 0.03), a + PI, [1.; 3]), |q| bookcase(q, lod, 3 + k)); }
    // timber architrave over the cases, on carved brackets
    let arc = ring(4.92, y + 2.98, PI - 1.10, PI + 1.10, if lod == 0 { 12 } else { 5 });
    bar(m, &arc, away, 0.30, 0.22, hex(0x54402f), lod);
    if lod == 0 { for k in 0..6 { let a = PI + (k as f32 - 2.5) * 0.42; crate::kit::corbel(m, at(a, 4.98, y + 2.86), mul(at(a, 1.0, 0.0), -1.0), 0.16, 0.34, 0.42, BEAM, hex(0x6b4a34)); } }
    chart_table(m, Xf::yaw(at(0.9, 2.72, y + 0.03), 0.9, [1.; 3]), lod);
    chair(m, Xf::yaw(at(0.9, 1.5, y + 0.03), 0.9, [1.; 3]), lod);
    if lod == 0 {
        spyglass(m, Xf::yaw(at(1.0, 4.55, y + 0.03), 1.0, [1.; 3]), lod);
        // box of charts and a brass lantern on the floor by the shelves
        put(m, Xf::yaw([2.55, y + 0.03, -2.75], -0.45, [1.; 3]), |q| {
            q.mat = PLANKS;
            for (o, s) in [([0., 0., 0.26f32], [0.80f32, 0.50f32, 0.03f32]), ([0., 0., -0.26], [0.80, 0.50, 0.03]), ([0.385, 0., 0.], [0.03, 0.50, 0.50]), ([-0.385, 0., 0.], [0.03, 0.50, 0.50]), ([0., 0.02, 0.], [0.75, 0.03, 0.50])] { block(q, Xf::at(o), s, 0.008, 0.003, hex(0x8a6846), 0, 96); }
            for x in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { crate::kit::post(q, [x * 0.37, 0., z * 0.25], [x * 0.37, 0.54, z * 0.25], 0.055, 0.055, hex(0x6a4c36), 0, 97); } }
            let mut g = Rng::new(9);
            for _ in 0..11 { let a = [g.s() * 0.26, 0.08, g.s() * 0.16]; let b = [a[0] + g.s() * 0.22, g.range(0.62, 0.95), a[2] + g.s() * 0.14]; let r = g.range(0.022, 0.036); limb(q, &[(a, r), (b, r), (b, r * 0.4)], 8, mul(hex(0xd2be90), g.range(0.75, 1.05)), 0.0, PLAIN, 1.0, 1); }
        });
        let o = [1.75, y + 0.03, -3.0];
        turned(m, o, &[(0.10, 0.0), (0.11, 0.03), (0.07, 0.05), (0.07, 0.06)], 12, brass(), PLAIN);
        let b = m.uv2.len();
        turned(m, add(o, [0., 0.06, 0.]), &[(0.065, 0.0), (0.075, 0.09), (0.06, 0.18)], 10, hex(0xffce86), PLAIN);
        for u in &mut m.uv2[b..] { u[0] = 1.8; }
        turned(m, add(o, [0., 0.24, 0.]), &[(0.085, 0.0), (0.05, 0.05), (0.02, 0.08), (0.02, 0.11), (0.0, 0.11)], 10, brass(), PLAIN);
        for k in 0..4 { let a = k as f32 * PI * 0.5; limb(m, &[(add(o, [a.sin() * 0.085, 0.03, a.cos() * 0.085]), 0.006), (add(o, [a.sin() * 0.085, 0.25, a.cos() * 0.085]), 0.006)], 4, brass(), 0.0, PLAIN, 1.0, 1); }
        // globe of the known world, by the end of the shelves
        put(m, Xf::yaw([-3.35, y + 0.03, -2.45], 0.4, [1.; 3]), |q| {
            for k in 0..3 { let a = k as f32 * TAU / 3.0; crate::kit::post(q, [a.sin() * 0.34, 0.0, a.cos() * 0.34], [a.sin() * 0.05, 0.42, a.cos() * 0.05], 0.05, 0.05, hex(0x5c4030), 0, 98 + k); }
            let i = q.pos.len();
            q.mat = PLAIN;
            q.blob([0., 0.80, 0.], [0.34; 3], 22, hex(0x5c7f86), 0.0, 1);
            for k in i..q.pos.len() { let p = q.pos[k]; let l = fbm(p[0] * 3.2 + 4.0, p[2] * 3.2 + p[1] * 2.1, 4, 641); let c = if l > 0.02 { hex(0xc0a46a) } else { hex(0x5c7f86) }; let c = if l.abs() < 0.03 { hex(0x5a4030) } else { c }; for e in 0..3 { q.col[k][e] = c[e]; } }
            let p: Vec<(V3, f32)> = (0..=20).map(|k| { let a = k as f32 / 20.0 * TAU; ([a.sin() * 0.38, 0.80 + a.cos() * 0.38, 0.0], 0.012) }).collect();
            limb(q, &p, 5, brass(), 0.0, PLAIN, 1.0, 1);
            turned(q, [0., 0.80, 0.], &[(0.37, -0.02), (0.44, -0.02), (0.44, 0.02), (0.37, 0.02)], 20, hex(0x6b4a34), BEAM);
        });
    }
    p
}
/// Radial boards by the glass, long boards within, worn pale along the ways one walks; the winding stair goes down through them.
fn floor(m: &mut Mesh, lod: u8) {
    let y = LAMP_FLOOR + 0.03;
    let c = hex(0xa48c70);
    let was = m.mat;
    let hole = |x: f32, z: f32| (x - WELL[0]).hypot(z - WELL[1]) < WELL[2] - 0.02;
    m.mat = PLANKS;
    if lod > 0 {
        turn(m, &[(7.5, y, mul(c, 0.9)), (0.0, y, c)], 0.0, TAU, 24, false, if lod == 1 { PLANKS } else { PLAIN }, 2.0);
        m.mat = was;
        return;
    }
    let worn = |x: f32, z: f32| {
        // door to desk, desk to shelves, around the stair
        let s = |a: P2, b: P2| seg_dist((x, z), a, b);
        let d = s((-4.6, 3.1), (0.4, 0.6)).min(s((0.4, 0.6), (1.2, 0.9))).min(s((0.6, 0.6), (-0.4, -3.6))).min(((x - WELL[0]).hypot(z - WELL[1]) - 1.45).abs());
        1.0 + 0.28 * (1.0 - smooth(0.1, 0.9, d + 0.5 * grad(x * 1.6, z * 1.6, 651, 0)))
    };
    let strip = |m: &mut Mesh, a: V3, b: V3, wa: f32, wb: f32, k: i32| {
        let l = len(sub(b, a));
        let n = (l / 0.26).ceil() as usize;
        let d = norm(sub(b, a));
        let s = cross([0., 1., 0.], d);
        let (h, t) = (0.012 * (hashf(k, 1, 652) - 0.5), 0.86 + 0.26 * hashf(k, 2, 652));
        let tilt = 0.05 * (hashf(k, 3, 652) - 0.5);
        let mut last: Option<u32> = None;
        for q in 0..=n {
            let u = q as f32 / n as f32;
            let p = lerp(a, b, u);
            let w = mix(wa, wb, u) * 0.5 - 0.006;
            let i = m.pos.len() as u32;
            for (e, nn) in [(-1.0f32, -0.35f32), (-0.80, 0.0), (0.80, 0.0), (1.0, 0.35)] {
                let v = add(p, add(mul(s, e * w), [0., h - if e.abs() > 0.9 { 0.012 } else { 0.0 }, 0.]));
                let g = if e.abs() > 0.9 { 0.55 } else { worn(v[0], v[2]) };
                let end = if q == 0 || q == n { 0.7 } else { 1.0 };
                m.v(v, norm(add([0., 1., 0.], mul(s, nn + tilt))), [0.1 + 0.8 * (e * 0.5 + 0.5), u * l / 2.4 + hashf(k, 4, 652) * 5.0], G0, mul(c, t * g * end));
            }
            if let Some(j) = last { let mid = lerp(m.pos[i as usize], m.pos[j as usize + 3], 0.5); if !hole(mid[0], mid[2]) { for e in 0..3 { face(m, j + e, j + e + 1, i + e); face(m, j + e + 1, i + e + 1, i + e); } } }
            last = Some(i);
        }
    };
    // dark void under the joints
    m.mat = PLAIN;
    for k in 0..48 { let (a0, a1) = (k as f32 / 48.0 * TAU, (k + 1) as f32 / 48.0 * TAU); for (r0, r1) in [(5.6f32, 4.5f32), (4.5, 3.4), (3.4, 2.4), (2.4, 0.0)] { let q = [[a0.sin() * r0, y - 0.03, a0.cos() * r0], [a1.sin() * r0, y - 0.03, a1.cos() * r0], [a1.sin() * r1, y - 0.03, a1.cos() * r1], [a0.sin() * r1, y - 0.03, a0.cos() * r1]]; if q.iter().any(|p| (p[0] - WELL[0]).hypot(p[2] - WELL[1]) < WELL[2] + 0.1) { continue; } plate(m, q[0], q[1], q[2], q[3], [0., 1., 0.], hex(0x2a2522), PLAIN); } }
    m.mat = BEAM;
    for k in 0..104 { let a = (k as f32 + 0.5) / 104.0 * TAU; let d = [a.sin(), 0., a.cos()]; strip(m, add(mul(d, 5.52), [0., y, 0.]), add(mul(d, 2.92), [0., y, 0.]), 5.52 * TAU / 104.0, 2.92 * TAU / 104.0, k); }
    for k in 0..23 { let z = (k as f32 - 11.0) * 0.245; let h = (2.78f32 * 2.78 - z * z).max(0.0).sqrt(); if h < 0.2 { continue; } let j = (hashf(k, 5, 652) - 0.5) * 2.2; for (a, b) in [(-h, j), (j, h)] { strip(m, [a, y, z], [b, y, z], 0.245, 0.245, 200 + k * 2 + (a > -h) as i32); } }
    // curved joist between the two fields, curb by the glass
    let up = |_: V3| [0., 1., 0.];
    let beam = hex(0x5b4839);
    let p: Vec<V3> = ring(2.85, y + 0.005, 0.0, TAU, 64);
    for w in p.windows(2) { if w.iter().all(|q| (q[0] - WELL[0]).hypot(q[2] - WELL[1]) > WELL[2] + 0.05) { bar(m, w, up, 0.17, 0.05, beam, 1); } }
    bar(m, &ring(5.44, y + 0.05, 0.0, TAU, 64), up, 0.16, 0.12, mul(beam, 1.1), 0);
    // stone boards of the gallery
    turn(m, &[(7.5, y - 0.02, mul(salt(), 0.7)), (6.6, y - 0.02, mul(salt(), 0.86)), (5.62, y - 0.02, mul(salt(), 0.62))], 0.0, TAU, 64, false, STONES, 2.8);
    // ---- winding stair
    let o = [WELL[0], y, WELL[1]];
    put(m, Xf::at(o), |q| {
        let r = WELL[2];
        turn(q, &[(r, -3.6, mul(salt(), 0.16)), (r, -1.6, mul(salt(), 0.40)), (r, 0.0, mul(salt(), 0.75))], 0.0, TAU, 28, true, RUBBLE, 2.8);
        turn(q, &[(r - 0.05, -0.02, beam), (r - 0.02, 0.05, mul(beam, 1.2)), (r + 0.13, 0.05, mul(beam, 1.1)), (r + 0.16, 0.0, beam)], 0.0, TAU, 28, false, BEAM, 2.4);
        limb(q, &[([0., -3.6, 0.], 0.09), ([0., 0.95, 0.], 0.075)], 10, hex(0x5c4636), 0.0, BEAM, 2.4, 1);
        turned(q, [0., 0.95, 0.], &[(0.085, 0.0), (0.095, 0.03), (0.05, 0.06), (0.07, 0.12), (0.05, 0.18), (0.0, 0.20)], 10, brass(), PLAIN);
        for k in 0..16 {
            let a = PI * 1.0 + k as f32 * 0.42;
            let h = -0.20 - 0.205 * k as f32;
            let s = 0.80f32.powi(k / 3) * 1.0;
            let i = q.pos.len() as u32;
            q.mat = PLANKS;
            let e = 0.24;
            for (yy, col) in [(h, 1.0f32), (h - 0.06, 0.6)] { for (t, rr) in [(-e, 0.07f32), (-e, r - 0.02), (0.0, r - 0.01), (e, r - 0.02), (e, 0.07)] { let v = a + t; q.v([v.sin() * rr, yy, v.cos() * rr], if yy == h { [0., 1., 0.] } else { [v.sin(), 0.2, v.cos()] }, [0.; 2], G0, mul(hex(0x9a7c5c), col * s)); } }
            for t in 1..4 { face(q, i, i + t, i + t + 1); }
            for t in 0..4u32 { let (a, b) = (i + t, i + t + 1); q.tri(a, b, a + 5); q.tri(b, b + 5, a + 5); q.tri(b, a, a + 5); q.tri(b, a + 5, b + 5); }
        }
        // rail around the well, open where the stair comes up, its end drawn out into a curl
        let gap = 0.62;
        railing(q, &ring(r + 0.05, 0.04, PI + gap - 0.35, PI + TAU - gap - 0.35, 13), 0.96, false, 0);
        for (a, s) in [(PI + gap - 0.35, -1.0f32), (PI - gap - 0.35, 1.0)] {
            let u = [a.cos() * s, 0., -a.sin() * s];
            let b = [a.sin() * (r + 0.05), 0.04, a.cos() * (r + 0.05)];
            let f = |x: f32, y: f32, w: f32| (add(add(b, mul(u, x)), [0., y, 0.]), w);
            limb(q, &[f(0.0, 0.0, 0.034), f(0.0, 0.5, 0.030), f(0.0, 0.96, 0.028), f(0.02, 1.12, 0.028), f(0.09, 1.24, 0.026), f(0.18, 1.24, 0.023), f(0.22, 1.16, 0.020), f(0.18, 1.09, 0.017), f(0.12, 1.12, 0.022), f(0.13, 1.16, 0.004)], 8, hex(0x6a4a3c), 0.0, PLAIN, 1.0, 1);
        }
        // hand rail that follows the steps down
        let p: Vec<(V3, f32)> = (0..=22).map(|k| { let a = PI + k as f32 * 0.27; ([a.sin() * (r - 0.10), 0.72 - 0.132 * k as f32, a.cos() * (r - 0.10)], 0.02) }).collect();
        limb(q, &p, 6, hex(0x7d5540), 0.0, PLAIN, 1.0, 1);
    });
    m.mat = was;
}
/// Copper dome with standing seams outside, rafters and boards inside, a lantern and a ship vane on top.
fn dome(m: &mut Mesh, lod: u8) {
    let y = LAMP_FLOOR;
    let seg = [32, 16, 8][lod as usize];
    let cu = hex(0x55716a);
    let at = |a: f32, r: f32, yy: f32| [a.sin() * r, y + yy, a.cos() * r];
    let line: &[(f32, f32)] = &[(6.35, 4.22), (6.42, 4.40), (6.15, 4.62), (5.55, 5.15), (4.95, 5.95), (4.15, 6.85), (3.1, 7.65), (2.05, 8.20), (1.25, 8.62), (1.02, 9.00)];
    let line: Vec<(f32, f32)> = if lod == 2 { [0usize, 2, 4, 6, 9].map(|k| line[k]).to_vec() } else { line.to_vec() };
    let p: Vec<(f32, f32, C3)> = line.iter().enumerate().map(|(k, q)| (q.0, y + q.1, mul(cu, if k < 2 { 0.7 } else { 0.92 + 0.05 * (k % 3) as f32 }))).collect();
    let i = m.pos.len();
    turn(m, &p, 0.0, TAU, seg, false, SLATE, 2.6);
    // rain has drawn paler and rustier runs down the copper
    for k in i..m.pos.len() { let q = m.pos[k]; let a = q[0].atan2(q[2]); let s = grad(a.sin() * 7.0, a.cos() * 7.0 + 3.0, 661, 0); let c = [m.col[k][0], m.col[k][1], m.col[k][2]]; let c = if s > 0.0 { lerp(c, hex(0x7f9a8e), s * 1.3) } else { lerp(c, hex(0x4a3f38), -s * 1.6) }; for e in 0..3 { m.col[k][e] = c[e]; } }
    if lod < 2 {
        for k in 0..16 { let a = (k as f32 + 0.5) / 16.0 * TAU; let q: Vec<V3> = line[1..].iter().map(|q| at(a, q.0 + 0.02, q.1 + 0.02)).collect(); bar(m, &q, |p| norm([p[0], (p[1] - y - 3.0) * 1.2, p[2]]), 0.07, 0.10, mul(cu, 0.8), 1); }
        // eave: moulded iron gutter with a spike over every other rib
        bar(m, &ring(6.40, y + 4.30, 0.0, TAU, seg), |p| norm([p[0], 0., p[2]]), 0.22, 0.12, sea_iron(), lod);
        if lod == 0 { for k in 0..8 { let a = (k as f32 + 0.5) / 8.0 * TAU; crate::kit::finial(m, at(a, 6.30, 4.52), 0.75); } }
        // underside
        turn(m, &[(6.35, y + 4.20, hex(0x4a3b30)), (5.5, y + 4.34, hex(0x5a4636)), (5.0, y + 5.35, hex(0x66503c)), (3.9, y + 6.55, hex(0x5a4636)), (2.4, y + 7.60, hex(0x4a3a2e)), (0.0, y + 8.30, hex(0x30281f))], 0.0, TAU, seg, true, PLANKS, 2.0);
    }
    if lod == 0 {
        for k in 0..16 {
            let a = k as f32 / 16.0 * TAU;
            let q: Vec<V3> = [(5.55f32, 4.30f32), (4.98, 5.22), (3.95, 6.36), (2.5, 7.38), (0.62, 7.95)].iter().map(|q| at(a, q.0, q.1)).collect();
            crate::kit::bent(m, &q, [-a.sin() * 0.55, -0.83, -a.cos() * 0.55], 0.15, 0.17, hex(0x6a4f3a), 0, 700 + k);
            if k % 2 == 0 { let q: Vec<V3> = (0..=4).map(|t| { let t = t as f32 / 4.0; at(a, 5.50 - 1.35 * t, 3.55 + 1.50 * t.powf(0.6)) }).collect(); crate::kit::bent(m, &q, [a.cos(), 0., -a.sin()], 0.11, 0.05, hex(0x5a4434), 0, 720 + k); crate::kit::bent(m, &q, [-a.cos(), 0., a.sin()], 0.11, 0.05, hex(0x5a4434), 0, 740 + k); }
        }
        for (r, h) in [(4.45f32, 5.72f32), (2.45, 7.28)] { bar(m, &ring(r, y + h, 0.0, TAU, 32), |_| [0., 1., 0.], 0.13, 0.16, hex(0x5f4736), 0); }
        turned(m, [0., y + 7.55, 0.], &[(0.0, 0.0), (0.18, 0.02), (0.50, 0.16), (0.66, 0.34), (0.66, 0.62)], 16, hex(0x5f4736), BEAM);
    }
    // lantern
    let s = [14, 8, 5][lod as usize];
    turned(m, [0., y, 0.], &[(1.02, 9.0), (1.12, 9.12), (0.86, 9.2), (0.86, 9.95), (1.16, 10.05), (1.12, 10.2), (0.72, 10.65), (0.30, 11.3), (0.10, 12.2), (0.03, 13.4)], s, mul(cu, 0.9), PLAIN);
    if lod == 0 {
        for k in 0..8 { let a = k as f32 / 8.0 * TAU; let c = [a.cos(), 0., -a.sin()]; crate::kit::window(m, at(a, 0.86, 9.26), c, 0.34, 0.36, 0.2, false, 1, 760 + k); }
        // vane: a small ship and the four winds
        let i = sea_iron();
        turned(m, [0., y + 12.3, 0.], &[(0.0, -0.10), (0.10, 0.0), (0.0, 0.10)], 8, brass(), PLAIN);
        let q = |x: f32, h: f32| ([x, y + 13.05 + h, 0.0], 0.022);
        limb(m, &[q(-0.7, 0.25), q(-0.5, 0.0), q(0.4, 0.0), q(0.75, 0.3)], 4, i, 0.0, PLAIN, 1.0, 1);
        for (x, h, w) in [(-0.25f32, 0.75f32, 0.5f32), (0.25, 0.6, 0.4)] { limb(m, &[q(x, 0.0), q(x, h)], 4, i, 0.0, PLAIN, 1.0, 1); for s in [1.0f32, -1.0] { plate(m, [x, y + 13.12, 0.01 * s], [x + w, y + 13.16, 0.01 * s], [x + w * 0.8, y + 13.05 + h * 0.8, 0.01 * s], [x, y + 13.05 + h * 0.95, 0.01 * s], [0., 0., s], i, PLAIN); } }
    }
}
/// The light: rings of golden glass around a flame, hung in a brass cage under the dome.
fn lens(m: &mut Mesh, lod: u8) {
    let o = [0., LAMP_FLOOR + 5.75, 0.];
    let s = [20, 10, 6][lod as usize];
    let b = m.uv2.len();
    let mut p: Vec<(f32, f32)> = vec![(0.30, -0.95)];
    let n = [9, 3, 1][lod as usize];
    for k in 0..n { let y0 = -0.95 + 1.9 * k as f32 / n as f32; let y1 = -0.95 + 1.9 * (k + 1) as f32 / n as f32; let r = |y: f32| 0.74 * (1.0 - (y / 1.35).powi(2)).max(0.0).sqrt(); p.push((r(y0) + 0.05, y0 + 0.02)); p.push((r(y1) - 0.03, y1 - 0.01)); }
    p.push((0.25, 0.95));
    turned(m, o, &p, s, hex(0xe9b25c), PLAIN);
    for (k, u) in m.uv2[b..].iter_mut().enumerate() { u[0] = 1.75 + 0.5 * ((k / (s + 1)) % 2) as f32; }
    for (y, r) in [(-1.02f32, 0.46f32), (0.98, 0.46)] { turned(m, add(o, [0., y, 0.]), &[(0.0, -0.06), (r, -0.05), (r + 0.06, 0.0), (r, 0.05), (0.0, 0.08)], s, brass(), PLAIN); }
    if lod == 0 { for k in 0..8 { let a = k as f32 / 8.0 * TAU; let q: Vec<(V3, f32)> = (0..=6).map(|t| { let y = -1.0 + t as f32 / 3.0; let r = 0.80 * (1.0 - (y / 1.5).powi(2)).max(0.0).sqrt(); (add(o, [a.sin() * r, y, a.cos() * r]), 0.018) }).collect(); limb(m, &q, 5, brass(), 0.0, PLAIN, 1.0, 1); } }
    limb(m, &[(add(o, [0., 1.0, 0.]), 0.03), (add(o, [0., 1.95, 0.]), 0.03)], 5, sea_iron(), 0.0, PLAIN, 1.0, 1);
}
/// Flat piece with a given normal, seen from that side.
pub fn plate(m: &mut Mesh, a: V3, b: V3, c: V3, d: V3, n: V3, col: C3, mat: u8) {
    let was = m.mat;
    m.mat = mat;
    let n = norm(n);
    let (u, v) = (len(sub(b, a)) / 2.6, len(sub(d, a)) / 2.6);
    let i = m.pos.len() as u32;
    for (p, t) in [(a, [0., v]), (b, [u, v]), (c, [u, 0.]), (d, [0., 0.0f32])] { m.v(p, n, t, G0, col); }
    face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3);
    m.mat = was;
}

// ------------------------------------------------------------------ the terrace

/// Paving stone from its corners (any number, in order): worn round at the rim, its middle a little hollow.
pub fn flag(m: &mut Mesh, c: &[V3], col: C3, lod: u8, seed: u32) {
    let was = m.mat;
    m.mat = if seed % 5 == 0 { ROCK } else { PLASTER };
    let n = c.len();
    let mid = mul(c.iter().fold([0.; 3], |a, b| add(a, *b)), 1.0 / n as f32);
    let i = m.pos.len() as u32;
    let tilt = [0.05 * (hashf(seed as i32, 1, 671) - 0.5), 1.0, 0.05 * (hashf(seed as i32, 2, 671) - 0.5)];
    if lod > 0 { for p in c { m.v(*p, norm(tilt), [0.; 2], G0, mul(col, 0.94)); } for k in 1..n as u32 - 1 { face(m, i, i + k, i + k + 1); } m.mat = was; return; }
    for p in c { let o = norm(sub(*p, mid)); m.v([p[0], p[1] - 0.05, p[2]], norm(add(o, [0., 0.2, 0.])), [0.; 2], G0, mul(col, 0.42)); }
    for (k, p) in c.iter().enumerate() { let o = norm(sub(*p, mid)); m.v(sub(*p, mul(o, 0.018)), norm(add(mul(o, 0.55), [0., 1., 0.])), [0.; 2], G0, mul(col, 0.92 + 0.16 * hashf(seed as i32, k as i32, 672))); }
    for p in c { let o = norm(sub(*p, mid)); let q = sub(*p, mul(o, 0.075)); m.v([q[0], q[1] + 0.006, q[2]], norm(tilt), [0.; 2], G0, col); }
    m.v([mid[0], mid[1] - 0.004, mid[2]], norm(tilt), [0.; 2], G0, mul(col, 1.07));
    let n = n as u32;
    for r in 0..2u32 { for k in 0..n { let (a, b) = (i + r * n + k, i + r * n + (k + 1) % n); face(m, a, b, a + n); face(m, b, b + n, a + n); } }
    for k in 0..n { face(m, i + 2 * n + k, i + 2 * n + (k + 1) % n, i + 3 * n); }
    m.mat = was;
}
/// Heavy rocking chair: square posts, slatted back, woven seat. Seat at 0.42 m, front toward +Z.
pub fn rocker(m: &mut Mesh, x: Xf, lod: u8) {
    let c = hex(0x6a4330);
    put(m, x, |q| {
        let post = |q: &mut Mesh, a: V3, b: V3, w: f32, d: f32, k: f32, s: u32| crate::kit::post(q, a, b, w, d, mul(c, k), lod.min(1), s);
        for s in [-1.0f32, 1.0] {
            let x = s * 0.31;
            // runner: a sawn curve, deeper in the middle
            let r: Vec<V3> = (0..=12).map(|k| { let a = (k as f32 / 12.0 - 0.52) * 1.32; [x, 0.045 + 1.02 * (1.0 - a.cos()), 1.02 * a.sin()] }).collect();
            bar(q, &r, |_| [0., 1., 0.], 0.052, 0.085, c, lod);
            let i = q.pos.len();
            for k in i.saturating_sub(r.len() * if lod == 0 { 9 } else { 5 })..i { q.col[k][3] = alpha(BEAM); let p = q.pos[k]; q.uv[k] = [0.2 + p[1] * 2.0, p[2] / 2.4]; for e in 0..3 { q.col[k][e] = c[e] * (0.9 + 0.25 * smooth(0.05, 0.12, p[1])); } }
            post(q, [x, 0.08, 0.27], [x, 0.70, 0.30], 0.058, 0.058, 1.0, 1);
            post(q, [x, 0.08, -0.27], [x, 0.46, -0.25], 0.060, 0.060, 1.0, 2);
            post(q, [x, 0.44, -0.25], [x * 1.02, 1.36, -0.52], 0.058, 0.055, 1.0, 3);
            // ears on the posts
            if lod == 0 { turned(q, [x * 1.02, 1.35, -0.52], &[(0.028, 0.0), (0.024, 0.02), (0.042, 0.055), (0.045, 0.09), (0.028, 0.125), (0.0, 0.135)], 10, c, PLAIN); }
            post(q, [x, 0.19, 0.27], [x, 0.21, -0.26], 0.030, 0.040, 0.9, 4);
            post(q, [x, 0.39, 0.27], [x, 0.38, -0.25], 0.030, 0.070, 0.95, 5);
            // broad arm with a rolled end
            if lod == 0 { let a: Vec<V3> = [(-0.36f32, 0.735f32), (-0.12, 0.735), (0.16, 0.725), (0.34, 0.715), (0.40, 0.695)].iter().map(|p| [x * 1.05, p.1, p.0]).collect(); crate::kit::bent(q, &a, [0., 1., 0.], 0.115, 0.022, mul(c, 1.2), 0, 6); crate::kit::bent(q, &a, [0., -1., 0.], 0.10, 0.018, mul(c, 0.7), 0, 6); } else { post(q, [x, 0.73, -0.36], [x, 0.71, 0.40], 0.11, 0.035, 1.1, 6); }
        }
        for (y, z) in [(0.20f32, 0.28f32), (0.30, 0.285), (0.24, -0.27)] { post(q, [-0.31, y, z], [0.31, y, z], 0.035, 0.030, 0.9, 7); }
        for (z, w) in [(0.285f32, 0.075f32), (-0.255, 0.07)] { post(q, [-0.31, 0.39, z], [0.31, 0.39, z], w, 0.035, 1.0, 8); }
        // woven rush seat: strands toward the middle, hollowed by use
        let rush = hex(0x9a7a4a);
        q.mat = PLAIN;
        let n = if lod == 0 { 22 } else { 4 };
        crate::kit::skin(q, n, n, |_, _| [0.; 2], [0., 1., 0.], |u, v| { let k = ((u * 11.0).fract() < 0.5) ^ ((v * 11.0).fract() < 0.5); mul(rush, if k { 1.12 } else { 0.72 }) }, |u, v| [(u - 0.5) * 0.60, 0.425 - 0.03 * ((u * PI).sin() * (v * PI).sin()), (v - 0.5) * 0.52]);
        let back = |x: f32, t: f32| [x, 0.50 + 0.82 * t, -0.262 - 0.24 * t - 0.035 * (t * PI).sin()];
        for k in 0..6 { let x = -0.225 + 0.09 * k as f32; if lod == 0 { let p: Vec<V3> = (0..=4).map(|t| back(x, t as f32 / 4.0)).collect(); crate::kit::bent(q, &p, [0., 0.28, 0.96], 0.055, 0.012, mul(c, 1.05 + 0.06 * (k % 2) as f32), 0, 20 + k); crate::kit::bent(q, &p, [0., -0.28, -0.96], 0.055, 0.012, mul(c, 0.95), 0, 20 + k); } else { post(q, back(x, 0.0), back(x, 1.0), 0.055, 0.02, 1.0, 20); } }
        for (t, h) in [(0.02f32, 0.07f32), (0.98, 0.12)] { let a = back(-0.31, t); let b = back(0.31, t); let p: Vec<V3> = (0..=4).map(|k| { let u = k as f32 / 4.0; add(lerp(a, b, u), [0., if t > 0.5 { 0.05 * (u * PI).sin() } else { 0.0 }, 0.]) }).collect(); crate::kit::bent(q, &p, [0., 0.28, 0.96], h, 0.022, mul(c, 1.1), lod.min(1), 30); crate::kit::bent(q, &p, [0., -0.28, -0.96], h, 0.022, mul(c, 0.95), lod.min(1), 31); }
    });
}
/// Garden urn, `s` = height of the vessel in metres. kind 0 terracotta with a rolled rim, 1 glazed blue and cream band, 2 stone krater.
pub fn planter(m: &mut Mesh, c: V3, s: f32, kind: u32, lod: u8, seed: u32) {
    let (col, mat) = [(hex(0x9c5a40), PLAIN), (hex(0xb39a6c), PLAIN), (mul(salt(), 0.9), ROCK)][kind as usize % 3];
    let line: &[(f32, f32)] = match kind % 3 {
        0 => &[(0.27, 0.0), (0.30, 0.03), (0.27, 0.07), (0.33, 0.16), (0.44, 0.38), (0.49, 0.60), (0.47, 0.76), (0.44, 0.84), (0.50, 0.87), (0.55, 0.92), (0.54, 0.98), (0.48, 1.0), (0.43, 0.96), (0.42, 0.86), (0.0, 0.86)],
        1 => &[(0.28, 0.0), (0.30, 0.03), (0.38, 0.14), (0.47, 0.34), (0.50, 0.44), (0.50, 0.62), (0.46, 0.78), (0.43, 0.86), (0.48, 0.92), (0.49, 0.97), (0.43, 1.0), (0.40, 0.90), (0.0, 0.88)],
        _ => &[(0.32, 0.0), (0.32, 0.08), (0.22, 0.12), (0.14, 0.22), (0.17, 0.27), (0.34, 0.36), (0.46, 0.52), (0.47, 0.72), (0.43, 0.84), (0.55, 0.93), (0.56, 1.0), (0.47, 0.99), (0.42, 0.88), (0.0, 0.88)],
    };
    let seg = [22, 12, 7][lod as usize];
    let line: Vec<(f32, f32)> = if lod == 2 { line.iter().step_by(3).copied().chain([(0.0, 0.88)]).collect() } else { line.to_vec() };
    let p: Vec<(f32, f32, C3)> = line.iter().map(|q| { let k = 0.72 + 0.34 * smooth(0.0, 0.5, q.1); let base = if kind % 3 == 1 && q.1 > 0.40 && q.1 < 0.65 { hex(0x3f5f7a) } else { col }; let soil = q.0 < 0.01 || q.1 > 0.84 && q.1 < 0.91 && q.0 < 0.43; (q.0 * s, q.1 * s, if soil { hex(0x3a2c20) } else { mul(base, k) }) }).collect();
    let was = m.mat;
    put(m, Xf::yaw(c, seed as f32 * 1.3, [1.; 3]), |q| {
        turn(q, &p, 0.0, TAU, seg, false, mat, 2.4);
        for k in 0..q.pos.len() { let p = q.pos[k]; let d = grad(p[0] * 5.0 / s + seed as f32, p[1] * 4.0 / s + p[2] * 3.0 / s, 681, 0); let c = [q.col[k][0], q.col[k][1], q.col[k][2]]; let c = lerp(c, hex(0xc9c0a4), smooth(0.05, 0.4, d) * 0.35); let c = lerp(c, hex(0x4e5a38), smooth(0.05, 0.35, -d) * 0.4 * (1.0 - smooth(0.0, 0.6 * s, p[1]))); for e in 0..3 { q.col[k][e] = c[e]; } }
        if lod == 0 {
            match kind % 3 {
                // swags pressed into the clay, two ring handles
                0 => { for k in 0..6 { let a0 = k as f32 / 6.0 * TAU; let w: Vec<(V3, f32)> = (0..=6).map(|t| { let u = t as f32 / 6.0; let a = a0 + u * TAU / 6.0; let h = 0.70 - 0.13 * (u * PI).sin(); ([a.sin() * 0.482 * s, h * s, a.cos() * 0.482 * s], 0.022 * s) }).collect(); limb(q, &w, 5, mul(col, 1.12), 0.1, PLAIN, 1.0, k); turned(q, [a0.sin() * 0.485 * s, 0.70 * s, a0.cos() * 0.485 * s], &[(0.0, -0.05 * s), (0.045 * s, 0.0), (0.0, 0.05 * s)], 7, mul(col, 1.15), PLAIN); } }
                1 => { for k in 0..14 { let a = k as f32 / 14.0 * TAU; turned(q, [a.sin() * 0.498 * s, 0.53 * s, a.cos() * 0.498 * s], &[(0.0, -0.055 * s), (0.032 * s, 0.0), (0.0, 0.055 * s)], 5, hex(0xd8cba8), PLAIN); } }
                _ => { for e in [-1.0f32, 1.0] { let w: Vec<(V3, f32)> = [(0.44f32, 0.52f32), (0.60, 0.56), (0.66, 0.70), (0.60, 0.84), (0.50, 0.90)].iter().map(|p| ([e * p.0 * s, p.1 * s, 0.0], 0.034 * s)).collect(); limb(q, &w, 6, mul(col, 0.95), 0.0, ROCK, 1.0, 1); } }
            }
        }
    });
    m.mat = was;
}
/// Old watch tower, 13 m to the walk and a broken cone above, grown over with ivy on the side of `sun`.
pub fn ivy_tower(m: &mut Mesh, lod: u8) {
    let st = mul(salt(), 0.96);
    let r = 3.25f32;
    let seg = [36, 20, 10][lod as usize];
    let at = |a: f32, r: f32, y: f32| [a.sin() * r, y, a.cos() * r];
    let mut p: Vec<(f32, f32, C3)> = vec![(3.75, -6.0, mul(st, 0.5)), (3.7, 0.0, mul(st, 0.62)), (3.65, 0.9, mul(st, 0.9)), (3.42, 1.05, mul(st, 1.08))];
    let n = [10, 5, 2][lod as usize];
    for k in 0..=n { let t = k as f32 / n as f32; p.push((r - 0.25 * t, 1.1 + 11.6 * t, st)); }
    turn(m, &p, 0.0, TAU, seg, false, RUBBLE, 3.6);
    for k in 0..m.pos.len() { let q = m.pos[k]; let a = q[0].atan2(q[2]); let g = grad(a.sin() * 6.0, a.cos() * 6.0 + 2.0, 691, 0); let c = [m.col[k][0], m.col[k][1], m.col[k][2]]; let c = lerp(c, [c[0] * 0.58, c[1] * 0.66, c[2] * 0.55], (1.0 - smooth(0.2, 3.5, q[1] - 3.0 * g)) * 0.7 + smooth(9.0, 12.5, q[1] + 4.0 * g) * 0.35); let c = if lod == 2 { lerp(c, hex(0x4a6630), 0.6 * smooth(-0.1, 0.3, (a - 3.1).cos() + 1.4 * g) * smooth(12.0, 7.0, q[1])) } else { c }; for e in 0..3 { m.col[k][e] = c[e]; } }
    // parapet on corbels, half of it fallen
    let nc = [22, 14, 0][lod as usize];
    for k in 0..nc { let a = k as f32 / nc as f32 * TAU; crate::kit::corbel(m, at(a, 2.98, 12.9), at(a, 1.0, 0.0), 0.34, 0.62, 0.75, RUBBLE, mul(st, 0.95)); }
    turn(m, &[(2.9, 12.85, mul(st, 0.45)), (3.60, 12.88, mul(st, 0.6)), (3.68, 13.0, st), (3.68, 13.22, mul(st, 1.08)), (2.4, 13.25, mul(st, 0.9))], 0.0, TAU, seg, false, RUBBLE, 3.6);
    m.mat = ROCK;
    let nm = 13;
    for k in 0..nm { let a = (k as f32 + 0.5) / nm as f32 * TAU; let fall = smooth(-0.2, 0.7, (a - 2.2).cos()); let h = 1.25 * (1.0 - fall * 0.9) * (0.9 + 0.2 * hashf(k, 1, 692)); if h < 0.25 { continue; } block(m, Xf::yaw(at(a, 3.42, 13.2), a, [1.; 3]), [1.02, h, 0.46], 0.07, 0.03, mul(st, 0.92 + 0.14 * hashf(k, 2, 692)), lod, 900 + k as u32); }
    // steep hat of slate, its ridge sunk with age
    let cone: Vec<(f32, f32, C3)> = [(3.12f32, 13.55f32), (2.95, 13.75), (2.35, 15.1), (1.62, 17.0), (0.85, 19.2), (0.10, 21.4)].iter().enumerate().map(|(k, q)| (q.0, q.1, mul(crate::kit::slate(), if k == 0 { 0.6 } else { 0.95 }))).collect();
    turn(m, &[(2.62, 13.2, mul(st, 0.7)), (2.62, 13.8, mul(st, 0.45))], 0.0, TAU, seg, false, RUBBLE, 3.6);
    turn(m, &cone, 0.0, TAU, seg, false, SLATE, 2.6);
    if lod < 2 { crate::kit::finial(m, [0., 21.3, 0.], 1.3); }
    for (a, y) in [(2.35f32, 5.0f32), (3.6, 8.2), (5.0, 6.4), (1.2, 9.4)] { let rr = 3.27 - 0.022 * y; crate::kit::window(m, at(a, rr, y), [a.cos(), 0., -a.sin()], 0.70, 1.15, 0.6, false, lod, 80); }
    // stepped foot like the root of a lost wall
    let a = 2.72f32;
    put(m, Xf::yaw(at(a, 3.3, 0.0), a, [1.; 3]), |q| { q.mat = ROCK; let mut k = 0; for (z, h) in [(0.35f32, 3.1f32), (1.15, 2.0), (1.95, 0.95)] { let mut y = -0.5; while y < h - 0.1 { let hh = 0.52 + 0.12 * hashf(k, 3, 693); block(q, Xf::yaw([0.04 * hashf(k, 4, 693), y, z], 0.06 * (hashf(k, 5, 693) - 0.5), [1.; 3]), [1.15, hh.min(h - y), 0.84], 0.07, 0.025, mul(st, 0.86 + 0.2 * hashf(k, 6, 693)), lod, 920 + k as u32); y += hh; k += 1; } } });
    // door
    let a = 3.75f32;
    put(m, Xf::yaw(at(a, 3.45, 0.06), a, [1.; 3]), |q| { crate::kit::doorway(q, [0., 0., 0.02], 1.2, 2.05, 0.75, true, lod, 95); q.mat = PLANKS; block(q, Xf::at([0., 0., 0.0]), [1.3, 2.15, 0.2], 0.01, 0.004, hex(0x4d3d32), lod, 96); });
    if lod < 2 {
        let mut g = Rng::new(31);
        for k in 0..16 {
            let a = 1.25 + 0.27 * k as f32 + 0.1 * g.s();
            let h = g.range(5.0, 13.0) * if k > 11 { 0.6 } else { 1.0 };
            let q = |t: f32| { let y = h * t; at(a + 0.16 * (t * 7.0 + k as f32).sin(), (3.40 - 0.03 * y).max(2.9) + 0.04, y) };
            let path: Vec<V3> = (0..=6).map(|t| q(t as f32 / 6.0)).collect();
            if lod == 0 { let s: Vec<(V3, f32)> = path.iter().enumerate().map(|(i, p)| (*p, 0.045 - 0.006 * i as f32)).collect(); limb(m, &s, 5, hex(0x54412f), 0.3, BARK, 1.2, k); }
            crate::kit::creeper(m, &path, at(a, 1.0, 0.0), 0.62, if lod == 0 { 34 } else { 15 }, 40 + k);
        }
    }
}
/// Where the ivy tower stands on the terrace.
pub const TOWER: [f32; 2] = [-7.9, 4.0];
const POTS: [(f32, f32, f32, u32); 7] = [(-3.55, 2.35, 0.78, 0), (-4.35, 3.35, 0.62, 1), (-3.30, 3.45, 0.50, 2), (-4.55, 1.25, 0.70, 0), (7.4, 4.4, 0.75, 2), (8.2, 3.0, 0.55, 0), (6.9, 6.2, 0.5, 1)];
/// Paved terrace over the drop: worn flags with grass between, low wall, rocking chair, urns, ivy tower. Faces +Z.
pub fn terrace(lod: u8) -> Mesh {
    let mut mesh = Mesh::default();
    let m = &mut mesh;
    let st = salt();
    let soil = hex(0x66743c);
    turn(m, &[(14.3, -6.0, mul(st, 0.45)), (14.2, -1.0, mul(st, 0.75)), (14.05, -0.02, mul(st, 0.85)), (13.9, 0.02, mul(st, 0.8))], 0.0, TAU, [56, 32, 16][lod as usize], false, RUBBLE, 2.8);
    turn(m, &[(13.95, 0.015, mul(soil, 0.9)), (7.0, 0.02, soil), (0.0, 0.02, soil)], 0.0, TAU, [40, 24, 12][lod as usize], false, if lod == 2 { STONES } else { PLAIN }, 2.8);
    if lod == 2 { for c in &mut m.col[..] { if c[1] > c[0] { let s = mul(st, 0.85); for e in 0..3 { c[e] = s[e]; } } } }
    // ---- flags: courses of uneven length that lean a little out of true
    let mut g = Rng::new(171);
    let edge = |x: f32, z: f32| x.hypot(z);
    if lod < 2 {
        let mut z = -12.9f32;
        let mut row = 0;
        while z < 12.8 {
            let h = g.range(0.72, 1.12);
            let mut x = -13.0 + g.range(-0.6, 0.2);
            let bow = |x: f32| 0.05 * (x * 0.7 + row as f32).sin();
            while x < 13.0 {
                let w = g.range(0.75, 1.65);
                let (cx, cz) = (x + w * 0.5, z + h * 0.5);
                let jig = |g: &mut Rng| [g.s() * 0.035, g.s() * 0.035];
                // the garden strip by the wall is left to grass
                let green = edge(cx, cz) > 11.75 + 0.55 * grad(cx * 0.35, cz * 0.35, 701, 0) * 3.0;
                if !green && edge(cx, cz) < 12.7 && (cx - TOWER[0]).hypot(cz - TOWER[1]) > 3.2 {
                    let y = 0.075 + 0.016 * g.s();
                    let e = 0.028;
                    let mut c: Vec<V3> = vec![];
                    for (sx, sz) in [(0.0f32, 1.0f32), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)] {
                        let j = jig(&mut g);
                        let p = [x + e + sx * (w - 2.0 * e) + j[0], y, z + e + sz * (h - 2.0 * e) + bow(x + sx * w) + j[1]];
                        // broken corners
                        if g.f() < 0.30 { let k = g.range(0.08, 0.24); let (ax, az) = (if sx > 0.5 { -k } else { k }, if sz > 0.5 { -k } else { k }); let (a, b) = ([p[0], y, p[2] + az], [p[0] + ax, y, p[2]]); if (sx > 0.5) == (sz > 0.5) { c.push(b); c.push(a); } else { c.push(a); c.push(b); } } else { c.push(p); }
                    }
                    let col = mul(lerp(hex(0xc7b795), hex(0xa79a86), g.f()), g.range(0.84, 1.08));
                    flag(m, &c, col, lod, 1000 + row * 40 + (x + 14.0) as u32);
                }
                x += w;
            }
            z += h; row += 1;
        }
    }
    // ---- grass in the joints and along the wall
    if lod == 0 {
        for k in 0..430 {
            let strip = k > 150;
            let (r, a) = if strip { (13.05 - 1.5 * g.f().powi(2), g.s() * 1.3) } else { (12.0 * g.f().sqrt(), g.f() * TAU) };
            let p = [a.sin() * r, 0.06, a.cos() * r];
            if (p[0] - TOWER[0]).hypot(p[2] - TOWER[1]) < 3.6 { continue; }
            if !strip && fbm(p[0] * 0.22, p[2] * 0.22, 2, 702) < 0.02 { continue; }
            let s = if strip { g.range(0.32, 0.60) } else { g.range(0.16, 0.30) };
            let c = lerp(hex(0x5f7f30), hex(0x9aa648), g.f());
            let d = [g.s(), 0.25, g.s()];
            crate::kit::tuft(m, add(p, [0., s * 0.36, 0.]), norm(d), [0., 1., 0.], s, 0.0, c, BLADE);
        }
    }
    // ---- low wall along the drop: two rough courses, broad worn copings
    let n = 30;
    for k in 0..n {
        let a = -1.27 + 2.54 * (k as f32 + 0.5) / n as f32;
        let x = Xf::yaw([a.sin() * 13.55, 0.0, a.cos() * 13.55], a, [1.; 3]);
        let h = 0.44;
        put(m, x, |q| {
            q.mat = ROCK;
            if lod == 0 { for c in 0..2 { let y = -0.4 + 0.42 * c as f32; let cut = g.range(-0.25, 0.25); for (x0, x1) in [(-0.57f32, cut), (cut, 0.57f32)] { block(q, Xf::at([(x0 + x1) * 0.5, y, 0.02 * g.s()]), [x1 - x0 - 0.02, 0.41, 0.66 + 0.06 * g.f()], 0.06, 0.018, mul(st, g.range(0.74, 0.95)), 0, 1500 + k * 8 + c * 2 + (x0 > cut - 0.01) as u32); } } }
            else { q.mat = if lod == 1 { ROCK } else { STONES }; block(q, Xf::at([0., -0.4, 0.]), [1.16, h + 0.4, 0.68], 0.05, 0.0, mul(st, 0.86), 1, 1); }
            q.mat = ROCK;
            let hh = 0.15 + 0.03 * g.f();
            block(q, Xf::yaw([0.0, h, 0.01 * g.s()], 0.02 * g.s(), [1.; 3]), [1.15 + 0.02 * g.s(), hh, 0.94 + 0.07 * g.f()], 0.055, 0.02, mul(st, g.range(0.98, 1.12)), lod, 1900 + k);
        });
    }
    put(m, Xf::at([TOWER[0], 0., TOWER[1]]), |q| ivy_tower(q, lod));
    if lod == 2 { return mesh; }
    rocker(m, Xf::yaw([1.6, 0.075, 2.6], -0.5, [1.12; 3]), lod);
    for (k, (x, z, s, kind)) in POTS.into_iter().enumerate() {
        planter(m, [x, 0.07, z], s, kind, lod, k as u32);
        let bloom = [None, Some(hex(0x8a5a86)), None, None, Some(hex(0xb8504a)), None, Some(hex(0xc9a24e))][k];
        crate::kit::posy(m, [x, 0.07 + s * 0.98, z], [s * 0.62, s * 0.50, s * 0.62], if lod == 0 { 30 } else { 18 }, bloom, lod, 90 + k as u32);
        if k % 3 == 1 && lod == 0 { for q in 0..12 { let a = q as f32 * 0.52; crate::kit::tuft(m, [x + a.sin() * 0.10, 0.07 + s * 1.35, z + a.cos() * 0.10], [a.cos(), 0.1, a.sin()], [0., 1., 0.], s * 1.0, 0.0, hex(0x6a4a5c), BLADE); } }
    }
    if lod == 0 {
        // turned tea table: pot, cup, an open book
        let t = [0.35, 0.075, 3.1];
        turned(m, t, &[(0.20, 0.0), (0.21, 0.02), (0.08, 0.06), (0.045, 0.14), (0.07, 0.24), (0.04, 0.34), (0.035, 0.46), (0.08, 0.54), (0.30, 0.57), (0.345, 0.58), (0.35, 0.60), (0.34, 0.62), (0.0, 0.622)], 26, hex(0x7a5238), BEAM);
        let tp = add(t, [-0.10, 0.62, -0.06]);
        turned(m, tp, &[(0.05, 0.0), (0.085, 0.02), (0.105, 0.07), (0.09, 0.12), (0.045, 0.145), (0.05, 0.15), (0.03, 0.17), (0.012, 0.175), (0.016, 0.19), (0.0, 0.20)], 16, hex(0x5a7480), PLAIN);
        limb(m, &[(add(tp, [0.09, 0.06, 0.]), 0.016), (add(tp, [0.15, 0.10, 0.]), 0.011), (add(tp, [0.18, 0.15, 0.]), 0.008)], 6, hex(0x5a7480), 0.0, PLAIN, 1.0, 1);
        limb(m, &[(add(tp, [-0.08, 0.12, 0.]), 0.007), (add(tp, [-0.16, 0.11, 0.]), 0.007), (add(tp, [-0.15, 0.04, 0.]), 0.007), (add(tp, [-0.09, 0.03, 0.]), 0.007)], 5, hex(0x5a7480), 0.0, PLAIN, 1.0, 1);
        turned(m, add(t, [0.16, 0.62, 0.10]), &[(0.022, 0.0), (0.040, 0.03), (0.045, 0.065), (0.038, 0.062), (0.0, 0.03)], 12, hex(0xd8cba8), PLAIN);
        let mut g = Rng::new(5);
        put(m, Xf::yaw(add(t, [0.10, 0.62, -0.16]), 0.7, [1.; 3]), |b| books(b, 0.0, 0.24, 0.0, 0.0, 0.05, &mut g));
        // stone bench against the tower side, half sunk
        m.mat = ROCK;
        block(m, Xf::yaw([-7.2, 0.40, -4.6], 0.9, [1.; 3]), [1.9, 0.14, 0.52], 0.045, 0.012, mul(st, 1.02), 0, 2001);
        for s in [-1.0f32, 1.0] { block(m, Xf::yaw([-7.2 + s * 0.62 * 0.9f32.cos(), 0.0, -4.6 - s * 0.62 * 0.9f32.sin()], 0.9, [1.; 3]), [0.24, 0.41, 0.44], 0.04, 0.012, mul(st, 0.9), 0, 2002); }
    }
    mesh
}
pub fn terrace_boxes() -> Vec<Bx> {
    let mut b = vec![Bx::span([-10., -3., -10.], [10., 0.08, 10.])];
    for a in 0..4 { let (s, k) = (a as f32 * PI * 0.5).sin_cos(); b.push(Bx::span([s * 10. - 5.8 * k.abs() - 1.5 * s.abs(), -3., k * 10. - 5.8 * s.abs() - 1.5 * k.abs()], [s * 11.6 + 5.8 * k.abs() + 1.5 * s.abs(), 0.08, k * 11.6 + 5.8 * s.abs() + 1.5 * k.abs()])); }
    for k in 0..30 { let a = -1.27 + 2.54 * (k as f32 + 0.5) / 30.0; let (x, z) = (a.sin() * 13.55, a.cos() * 13.55); b.push(Bx::span([x - 0.55, -0.5, z - 0.55], [x + 0.55, 0.60, z + 0.55])); }
    let solid = |c: V3, s: V3| Bx::span([c[0] - s[0] * 0.5, c[1], c[2] - s[2] * 0.5], [c[0] + s[0] * 0.5, c[1] + s[1], c[2] + s[2] * 0.5]);
    b.push(solid([1.6, 0., 2.6], [0.8, 0.9, 1.1]));
    b.push(solid([0.35, 0., 3.1], [0.5, 0.75, 0.5]));
    for (x, z, s, _) in POTS { b.push(solid([x, 0., z], [s, s + 0.2, s])); }
    // round tower out of three boxes, plus its stepped foot
    for (x, z) in [(6.6f32, 3.0f32), (3.0, 6.6), (5.0, 5.0)] { b.push(solid([TOWER[0], 0., TOWER[1]], [x, 16., z])); }
    let a = 2.72f32;
    for (r, h) in [(3.65f32, 3.1f32), (4.45, 2.0), (5.25, 0.95)] { b.push(solid([TOWER[0] + a.sin() * r, 0., TOWER[1] + a.cos() * r], [1.1, h, 0.95])); }
    b.push(solid([-7.2, 0., -4.6], [1.5, 0.54, 1.6]));
    b
}

/// Set pieces of the coast. Each keeps its walkable boxes in `l.pieces`; its meshes, one per distance, go to `l.sets`.
pub fn pieces(w: &World, l: &mut Layout) {
    let mut one = |name: &'static str, lod: Vec<(Mesh, f32)>, boxes: Vec<Bx>, o: V3, yaw: f32| {
        l.pieces.push((crate::places::Piece { mesh: Mesh::default(), boxes }, o, yaw, crate::scatter::Look::Stone));
        l.sets.push(Set { name, lod, at: vec![Xf::yaw(o, yaw, [1.; 3])], chunk: 64.0, shadow: true, tune: vec![("moss", 0.06)], ..Default::default() });
    };
    let t = w.net.terrace;
    one("terraco", vec![(terrace(0), 75.0), (terrace(1), 300.0), (terrace(2), 5000.0)], terrace_boxes(), t.0, t.1);
    let o = [LIGHTHOUSE.0, w.height(LIGHTHOUSE.0, LIGHTHOUSE.1), LIGHTHOUSE.1];
    one("farol", vec![(lighthouse(0), 130.0), (lighthouse(1), 420.0), (lighthouse(2), 9000.0)], lighthouse_boxes(), o, -2.2);
    l.sets.push(Set { name: "gabinete", lod: vec![(study(0), 62.0), (study(1), 260.0)], at: vec![Xf::yaw(o, -2.2, [1.; 3])], chunk: 64.0, shadow: true, tune: vec![("moss", 0.0)], ..Default::default() });
}
