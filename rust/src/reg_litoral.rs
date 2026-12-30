//! Lighthouse, terrace, harbour, ships, coastal rocks.
//! Shared parts come from kit.rs. New models of this region live here.
use crate::kit::{face, G0};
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
        else { return None };
    Some((m, Mesh::default()))
}

// ------------------------------------------------------------------ rock

/// sun-bleached top, face, crack
pub fn rock_light() -> C3 { hex(0xd9cbae) }
pub fn rock_face() -> C3 { hex(0x968f88) }
pub fn rock_deep() -> C3 { hex(0x4a5560) }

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
    /// Tall shaft from `y0` to `y1` standing around (x, z), half size (w, d), narrowing by `taper` at the top and leaning
    /// (metres per metre). Its head is broken off at a slant, its long edges are split away.
    pub fn shaft(x: f32, z: f32, y0: f32, y1: f32, w: f32, d: f32, yaw: f32, taper: f32, lean: [f32; 2], seed: u32) -> Stone {
        let mut g = Rng::new(seed.wrapping_mul(6421) + 23);
        let t = Xf::yaw([0.; 3], yaw, [1.; 3]);
        let half = (y1 - y0) * 0.5;
        let mut f = vec![];
        let k = taper / (2.0 * half);
        // side planes lean in as they rise and follow the lean of the whole
        let mut side = |a: f32, r: f32, f: &mut Vec<(V3, f32)>, g: &mut Rng| {
            let q = t.d([a.sin(), 0.0, a.cos()]);
            let n = norm([q[0], -(q[0] * lean[0] + q[2] * lean[1]) + r * k * g.range(0.7, 1.5), q[2]]);
            f.push((n, r * n[0].hypot(n[2]) * (1.0 - taper * 0.5)));
        };
        for (q, r) in [d, w, d, w].into_iter().enumerate() { side(q as f32 * TAU / 4.0 + g.s() * 0.16, r, &mut f, &mut g); }
        for q in 0..4 { if g.f() < 0.8 { let a = (q as f32 + 0.5) * TAU / 4.0 + g.s() * 0.28; side(a, w.hypot(d) * g.range(0.74, 0.90), &mut f, &mut g); } }
        let r = w.min(d);
        // beds dip one way all over the crag
        f.push((norm([0.20 + g.s() * 0.22 + lean[0], 1.0, 0.24 + g.s() * 0.20 + lean[1]]), half * 0.97));
        f.push(([0., -1., 0.], half));
        // broken faces: from some height up, a side falls back
        let a0 = g.f() * TAU;
        for q in 0..4 {
            let a = a0 + q as f32 * 1.65 + g.s() * 0.4;
            let q = t.d([a.sin(), 0.0, a.cos()]);
            let yc = half * [0.80, 0.30, 0.62, -0.10][((a - a0) / 1.7) as usize % 4] * g.range(0.8, 1.2);
            let rim = (w * a.sin()).hypot(d * a.cos()) * (1.0 - taper * (yc / half * 0.5 + 0.5)) * g.range(0.72, 0.98);
            let n = norm([q[0], g.range(0.14, 0.50), q[2]]);
            f.push((n, n[1] * yc + rim * n[0].hypot(n[2]) - (lean[0] * n[0] + lean[1] * n[2]) * 0.0));
        }
        let m = (y0 + y1) * 0.5;
        Stone { c: [x + lean[0] * m.max(0.0), m, z + lean[1] * m.max(0.0)], f, bevel: r * 0.055 }
    }
    /// Parts a block along a slanted bed at height `y` (share of its height); the upper piece has slipped a little.
    pub fn split(self, y: f32, slip: V3, seed: u32) -> [Stone; 2] {
        let g = |k: i32| hashf(seed as i32, k, 505) - 0.5;
        let n = norm([0.35 + g(1) * 0.9, 1.0, 0.25 + g(2) * 0.9]);
        let half = self.f.iter().map(|q| if q.0[1] < -0.9 { q.1 } else { 0.0 }).fold(0.0, f32::max);
        let e = half * (2.0 * y - 1.0);
        let mut a = Stone { c: self.c, f: self.f.clone(), bevel: self.bevel };
        a.f.push((n, e));
        let mut b = Stone { c: add(self.c, slip), f: self.f, bevel: self.bevel };
        b.f.push((mul(n, -1.0), -e + 0.05));
        [a, b]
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
/// Shafts (x, z, half width, half depth, top) from `y0` up, each with its share of splits.
fn shafts(list: &mut Vec<Stone>, cols: &[(f32, f32, f32, f32, f32)], y0: f32, taper: f32, lean: [f32; 2], seed: u32) {
    for (q, (x, z, w, d, top)) in cols.iter().enumerate() {
        let id = seed * 100 + q as u32;
        let h = |k: i32| hashf(id as i32, k, 506);
        let l = [lean[0] + (h(1) - 0.5) * 0.07, lean[1] + (h(2) - 0.5) * 0.07];
        let s = Stone::shaft(*x, *z, y0, *top, *w * 1.28, *d * 1.28, 0.3 + (h(3) - 0.5) * 0.22, taper * (0.8 + 0.4 * h(4)), l, id);
        if *top > 4.0 {
            let [a, b] = s.split((0.45 + 0.28 * h(5)) as f32, [(h(6) - 0.5) * w * 0.16, 0.0, (h(7) - 0.3) * -d * 0.14], id);
            list.push(a);
            if *top > 12.0 { let [b, c] = b.split(0.70, [(h(8) - 0.5) * w * 0.2, 0.0, -d * 0.05], id + 50); list.push(b); list.push(c); } else { list.push(b); }
        } else { list.push(s); }
    }
}
/// Crag 10 to 16 m high at scale `CRAG`; stands alone or leans on a slope behind it (-Z). Origin at the foot, 4 m go under.
pub fn cliff(seed: u32, lod: u8) -> Mesh {
    let mut g = Rng::new(seed * 57 + 3);
    let mut list = vec![];
    // the tallest behind, broken buttresses and thin flakes before it
    let cols: &[(f32, f32, f32, f32, f32)] = match seed % 3 {
        0 => &[(-0.2, -1.8, 2.7, 2.4, 13.0), (-3.7, -1.3, 2.0, 2.1, 9.2), (3.4, -1.3, 2.1, 2.2, 10.4), (1.4, 0.8, 1.5, 1.2, 8.2), (-1.6, 0.9, 1.2, 0.9, 6.0), (-3.9, 1.2, 1.4, 1.0, 4.2), (4.3, 1.4, 1.2, 1.1, 5.0), (6.0, 0.0, 1.2, 1.5, 4.1), (-6.0, 0.0, 1.3, 1.5, 3.2), (0.2, 2.3, 1.4, 0.8, 2.5)],
        1 => &[(0.4, -1.3, 2.1, 2.1, 16.0), (2.9, -0.9, 1.5, 1.9, 11.6), (-2.2, -0.8, 1.6, 1.8, 10.0), (0.3, 1.0, 1.2, 0.9, 9.0), (2.4, 1.3, 1.1, 0.9, 5.4), (-1.5, 1.4, 1.1, 0.8, 5.0), (4.5, 0.6, 1.0, 1.3, 3.8), (-3.9, 0.6, 1.1, 1.2, 4.2), (0.8, 2.4, 1.2, 0.7, 2.2)],
        _ => &[(-3.4, -1.6, 2.6, 2.3, 9.4), (0.8, -1.9, 2.4, 2.3, 10.8), (4.7, -1.3, 2.2, 2.0, 7.6), (-1.4, 0.8, 1.7, 1.2, 6.2), (2.6, 0.9, 1.6, 1.1, 5.0), (-4.4, 1.2, 1.3, 1.1, 4.0), (6.9, 0.0, 1.3, 1.5, 3.6), (-6.4, 0.0, 1.3, 1.6, 4.4), (0.4, 2.3, 1.5, 0.8, 2.0)],
    };
    shafts(&mut list, cols, -4.0, 0.34, [[0.04f32, -0.06, 0.02][seed as usize % 3], -0.05], seed + 1);
    for k in 0..6 { let s = g.range(0.35, 0.8); list.push(Stone::new([g.s() * 6.0, 0.05, 2.6 + g.f() * 1.8], [s * 1.2, s * 0.8, s], g.f() * 3.0, [g.s() * 0.3, g.s() * 0.3], 7, seed * 700 + 680 + k)); }
    let mut m = Mesh::default();
    stones(&mut m, &list, -4.0, lod, 80 + seed);
    for p in &mut m.pos { *p = mul(*p, 1.0 / CRAG); }
    m
}
/// Sea stack at scale `CRAG`; origin on the water line, 3 m of it below. Weed and wet stone at the foot, pale crown.
/// 0 leaning spire, 1 twin blades, 2 low skerry
pub fn stack(seed: u32, lod: u8) -> Mesh {
    let mut list = vec![];
    let cols: &[(f32, f32, f32, f32, f32)] = match seed % 3 {
        0 => &[(0.0, 0.0, 2.1, 1.9, 13.0), (1.7, 0.5, 1.3, 1.2, 7.6), (-1.5, 0.8, 1.2, 1.2, 5.6), (0.4, 1.7, 1.2, 0.8, 4.0), (0.2, -1.9, 1.5, 1.0, 5.0), (3.2, 1.1, 1.1, 1.2, 2.2), (-3.0, -0.4, 1.2, 1.1, 1.5)],
        1 => &[(-1.3, 0.0, 1.5, 1.6, 8.8), (1.4, 0.4, 1.3, 1.4, 6.2), (0.0, 1.5, 1.3, 0.8, 3.4), (3.0, -0.4, 1.3, 1.3, 2.0), (-3.3, 0.7, 1.4, 1.3, 1.9)],
        _ => &[(0.0, 0.0, 2.6, 1.8, 2.5), (2.7, 0.6, 1.8, 1.5, 1.4), (-2.8, -0.3, 1.9, 1.6, 1.7), (0.8, 1.9, 1.7, 1.0, 1.0)],
    };
    shafts(&mut list, cols, -3.0, 0.52, [[0.07f32, -0.13, 0.0][seed as usize % 3], 0.02], seed + 11);
    let mut m = Mesh::default();
    stones(&mut m, &list, -3.0, lod, 120 + seed);
    for (p, c) in m.pos.iter_mut().zip(&mut m.col) {
        let y = p[1] + 0.35 * grad(p[0] * 0.8, p[2] * 0.8, 88, 0);
        let wet = 1.0 - smooth(0.5, 1.7, y);
        let weed = hex(0x3a4a34);
        let q = lerp([c[0], c[1], c[2]], [weed[0] * (0.4 + c[0]), weed[1] * (0.4 + c[1]), weed[2] * (0.4 + c[2])], wet * 0.85);
        // salt above it
        let q = mul(q, 1.0 + 0.10 * smooth(1.7, 5.0, y));
        for k in 0..3 { c[k] = q[k]; }
        *p = mul(*p, 1.0 / CRAG);
    }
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
    for (k, at) in crags.into_iter().enumerate() { l.sets.push(Set { name: "penhascos", lod: three(&|q| cliff(k as u32, q), 48.0, 170.0, 2600.0), at, chunk: 128.0, shadow: true, tune: vec![("moss", 0.16)], ..Default::default() }); }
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
