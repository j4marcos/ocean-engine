//! City plateau: ground plan in steps, rows of houses, retaining walls, city wall, castle, gate, bridge, squares.
//! Shared parts come from kit.rs. New models of this region live here.
use crate::kit::{self, face, stone, G0, LIT, STONE_M, TILE_M};
use crate::town::{covers, Plot, AVENUE, DIM, PLANS};
use crate::walk::Bx;
use crate::world::*;
use crate::{mesh::*, noise::*};
use std::f32::consts::{PI, TAU};

/// Models shown by the studio under the name `cidade/NAME:LOD`. Second mesh: foliage for the leaf shader, may be empty.
pub fn model(name: &str, lod: u8) -> Option<(Mesh, Mesh)> {
    let m = match name {
        "castelo" => castle(lod),
        "arrimo" => terrace_wall(0, lod),
        "arrimo_hera" => terrace_wall(1, lod),
        "muralha" => city_wall(lod),
        "arrimo_escada" => terrace_wall(2, lod),
        "varal" => washing(),
        "horta" => garden(lod),
        "casarao" => manor(0, lod),
        "casa_torre" => manor(1, lod),
        "patio" => manor(2, lod),
        "cruzeiro" => market_cross(lod),
        "torre_muralha" => wall_tower(0, lod),
        "torre_redonda" => wall_tower(1, lod),
        "igreja" => church(0, lod),
        "portao" => gatehouse().mesh,
        "ponte" => bridge(140.0, 60.0),
        "guilda" => church(1, lod),
        _ => return None,
    };
    Some((m, Mesh::default()))
}

// ------------------------------------------------------------------ ground plan

/// Height of every ring street, castle side first. Between two of them stands a retaining wall, or,
/// where the step is low, a yard that slopes.
const RISE: [f32; 12] = [7.0, 8.0, 7.0, 3.0, 6.0, 7.0, 2.0, 5.0, 6.0, 2.5, 5.0, 2.0];
/// Steps lower than this have no wall: the block closes round a common yard.
const LOW: f32 = 3.2;
fn ring_y(k: i32) -> f32 { CITY_TOP + 0.45 + RISE.iter().skip(k.max(0) as usize).sum::<f32>() }
/// Rings counted from the first street round the castle, whole numbers on the streets.
fn ring_at(x: f32, z: f32) -> f32 {
    let p = &PLANS[0];
    let (dx, dz) = (x - p.c.0, z - p.c.1);
    (dx.hypot(dz) + crate::town::warp(dz.atan2(dx)) - 128.0) / 36.0
}
fn gate_dist(x: f32, z: f32) -> f32 { dist(AVENUE.0, x, z) }
/// The ground as the builders of the city left it.
fn planned(x: f32, z: f32) -> f32 {
    let k = ring_at(x, z).max(0.0);
    let step = |k: f32| { let j = k.floor(); let (a, b) = (ring_y(j as i32), ring_y(j as i32 + 1)); (j, k - j, a, b) };
    let (_, f, a, b) = step(k);
    let ramp = mix(a, b, f);
    // upper level first (towards the castle), then the drop
    let flat = if a - b > LOW { if f < 0.5 - 1.5 / 36.0 { a } else { b } } else { mix(a, b, smooth(0.36, 0.64, f)) };
    let p = &PLANS[0];
    let (dx, dz) = (x - p.c.0, z - p.c.1);
    let lane = p.radial(dx.hypot(dz), dz.atan2(dx)).min((seg_dist((x, z), AVENUE.0, AVENUE.1) - 2.0).max(0.0)).min((dist(SQUARE.0, x, z) - SQUARE.1 + 2.0).max(0.0));
    let y = mix(ramp, flat, smooth(5.0, 9.0, lane));
    y + 9.0 * fbm(x / 270.0, z / 270.0, 2, 411) * smooth(30.0, 110.0, gate_dist(x, z)) * smooth(120.0, 230.0, dist(p.c, x, z))
}
/// Cuts the plateau into steps, one ring street on each.
pub fn terraces(h: &mut [f32]) {
    let k = |v: f32| ((v + HALF) / CELL) as i32;
    for j in k(CITY.1 - 760.0)..k(CITY.1 + 760.0) { for i in k(CITY.0 - 760.0)..k(CITY.0 + 760.0) {
        let (x, z) = (i as f32 * CELL - HALF + 2.0, j as f32 * CELL - HALF + 2.0);
        let c = dist(CITY, x, z) + fbm(x / 170.0, z / 170.0, 4, 81) * 330.0;
        let w = (1.0 - smooth(545.0, 598.0, c)).max(1.0 - smooth(9.0, 20.0, seg_dist((x, z), AVENUE.0, AVENUE.1)));
        if w > 0.0 { let q = &mut h[j as usize * RES + i as usize]; *q = mix(*q, planned(x, z), w); }
    } }
}

/// What stands in the city besides houses. `at`: ground point, `yaw`: local +Z.
#[derive(Clone, Copy, Debug)]
pub struct Spot { pub at: V3, pub yaw: f32, pub kind: u8, pub len: f32 }
#[derive(Default, Clone)]
pub struct Works {
    /// retaining walls, 8 m each, `at` on the upper level
    pub steps: Vec<Spot>,
    /// lengths of the city wall and its towers
    pub wall: Vec<Spot>, pub towers: Vec<Spot>,
    pub churches: Vec<Spot>,
    /// washing lines across the streets, `at` under the middle
    pub lines: Vec<Spot>,
    /// larger buildings among the houses: 0 long house, 1 stone tower-house, 2 four wings round a court
    pub manors: Vec<Spot>,
    /// market cross on the square
    pub cross: Option<(V3, f32)>,
    /// kitchen gardens at the foot of the retaining walls
    pub beds: Vec<Spot>,
    /// distance of the edge from the castle, by angle
    pub rim: Vec<f32>,
}
type Height<'a> = &'a (dyn Fn(f32, f32) -> f32 + Sync);
/// Half size of the churches' ground, porch included.
const NAVE: (f32, f32) = (9.0, 13.5);

fn rim(h: Height) -> Vec<P2> {
    let c = PLANS[0].c;
    const N: usize = 260;
    let r: Vec<f32> = (0..N).map(|k| {
        let a = k as f32 / N as f32 * TAU;
        let mut r = 380.0;
        while r < 760.0 && h(c.0 + a.cos() * (r + 5.0), c.1 + a.sin() * (r + 5.0)) > CITY_TOP - 8.0 { r += 3.0; }
        r - 5.0
    }).collect();
    // follows the cliff without its every notch, never past the edge
    let low: Vec<f32> = (0..N).map(|k| (0..5).map(|q| r[(k + N + q - 2) % N]).fold(1e9, f32::min)).collect();
    (0..N).map(|k| { let a = k as f32 / N as f32 * TAU; let q = (0..5).map(|q| low[(k + N + q - 2) % N]).sum::<f32>() / 5.0; (c.0 + a.cos() * q, c.1 + a.sin() * q) }).collect()
}
/// Angles (seen from CITY) and widths of the waterfalls, as in scatter.rs.
const FALLS: [(f32, f32); 7] = [(0.05, 22.0), (0.75, 24.0), (1.5, 36.0), (2.1, 20.0), (5.4, 32.0), (5.95, 24.0), (4.6, 26.0)];

pub fn works(h: Height) -> Works {
    let mut w = Works::default();
    let pl = &PLANS[0];
    let gate_yaw = (AVENUE.0 .0 - AVENUE.1 .0).atan2(AVENUE.0 .1 - AVENUE.1 .1);
    // ---- the wall, one stretch at a time round the edge
    let path = rim(h);
    w.rim = path.iter().map(|p| dist(pl.c, p.0, p.1)).collect();
    let mut pts: Vec<P2> = vec![];
    for k in 0..=path.len() * 8 {
        let (i, t) = (k / 8 % path.len(), (k % 8) as f32 / 8.0);
        let (a, b) = (path[i], path[(i + 1) % path.len()]);
        let p = (mix(a.0, b.0, t), mix(a.1, b.1, t));
        if pts.last().map_or(true, |q| dist(*q, p.0, p.1) >= 13.0) { pts.push(p); }
    }
    let g = |s: f32, back: f32| (AVENUE.0 .0 - gate_yaw.sin() * back + gate_yaw.cos() * s, AVENUE.0 .1 - gate_yaw.cos() * back - gate_yaw.sin() * s);
    let mut open: Vec<bool> = pts.iter().map(|p| {
        gate_dist(p.0, p.1) < 24.0 || seg_dist(*p, AVENUE.0, AVENUE.1) < 15.0 || FALLS.iter().any(|(a, wd)| { let d = (a.cos(), a.sin()); let q = (p.0 - CITY.0, p.1 - CITY.1); q.0 * d.0 + q.1 * d.1 > 0.0 && (q.0 * d.1 - q.1 * d.0).abs() < wd * 0.5 + 5.0 })
    }).collect();
    let n = pts.len();
    open[n - 1] |= dist(pts[n - 1], pts[0].0, pts[0].1) < 4.0;
    let stretch = |w: &mut Works, a: P2, b: P2| {
        let (l, m) = (dist(a, b.0, b.1), ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5));
        let y = h(a.0, a.1).min(h(b.0, b.1)).min(h(m.0, m.1)).max(CITY_TOP - 12.0);
        // local +Z looks out of the city
        let (dx, dz) = ((b.0 - a.0) / l, (b.1 - a.1) / l);
        let out = if dz * (m.0 - pl.c.0) - dx * (m.1 - pl.c.1) > 0.0 { (dz, -dx) } else { (-dz, dx) };
        w.wall.push(Spot { at: [m.0, y, m.1], yaw: out.0.atan2(out.1), kind: 0, len: l });
    };
    for k in 0..n {
        let j = (k + 1) % n;
        if !open[k] && !open[j] && dist(pts[k], pts[j].0, pts[j].1) < 30.0 { stretch(&mut w, pts[k], pts[j]); }
        let ends = !open[k] && (open[j] || open[(k + n - 1) % n]);
        if ends || !open[k] && k % 5 == 0 {
            let p = pts[k];
            w.towers.push(Spot { at: [p.0, h(p.0, p.1), p.1], yaw: (p.0 - pl.c.0).atan2(p.1 - pl.c.1), kind: (k * 7 % 3 == 1) as u8, len: 0.85 + 0.5 * hashf(k as i32, 3, 412) });
        }
    }
    // from the last open point on either side of the gate up to its towers
    for s in [-1.0f32, 1.0] {
        let e = g(s * 11.5, 3.4);
        if let Some(p) = pts.iter().zip(&open).filter(|(p, o)| !**o && (p.0 - e.0) * gate_yaw.cos() * s - (p.1 - e.1) * gate_yaw.sin() * s > 0.0).map(|q| *q.0).min_by(|a, b| dist(e, a.0, a.1).total_cmp(&dist(e, b.0, b.1))) {
            let l = dist(e, p.0, p.1);
            let c = (l / 14.0).ceil().max(1.0) as usize;
            for q in 0..c { let f = |t: f32| (mix(e.0, p.0, t), mix(e.1, p.1, t)); stretch(&mut w, f(q as f32 / c as f32), f((q + 1) as f32 / c as f32)); }
        }
    }
    // ---- churches and guild halls run from one street through to the next, where the step is low
    for (n, (k, a)) in [(3, 0.92f32), (6, -0.25), (9, 1.35), (6, 2.55), (3, -2.1), (9, -1.15), (9, 3.3), (11, 0.12)].into_iter().enumerate() {
        let r = |a: f32| 128.0 + 36.0 * (k as f32 + 0.5) - crate::town::warp(a);
        let at = |a: f32| (pl.c.0 + a.cos() * r(a), pl.c.1 + a.sin() * r(a));
        // the nearest place along the block that is clear of streets
        let Some(b) = (0..160).map(|q| a + (q as f32 / 2.0).ceil() * if q % 2 == 0 { 0.006 } else { -0.006 }).find(|b| { let p = at(*b); pl.radial(r(*b), *b) > NAVE.0 + 5.5 && seg_dist(p, AVENUE.0, AVENUE.1) > 26.0 && dist(SQUARE.0, p.0, p.1) > SQUARE.1 + 17.0 && h(p.0, p.1) > CITY_TOP - 6.0 && w.wall.iter().all(|s| dist((s.at[0], s.at[2]), p.0, p.1) > 30.0) }) else { continue };
        let p = at(b);
        let (q0, q1) = (at(b - 0.01), at(b + 0.01));
        let t = ((q1.0 - q0.0), (q1.1 - q0.1));
        // the porch looks down the hill
        let y = ring_y(k + 1) + (planned(p.0, p.1) - mix(ring_y(k), ring_y(k + 1), 0.5));
        w.churches.push(Spot { at: [p.0, y + 0.3, p.1], yaw: (t.1).atan2(-t.0), kind: (n % 3 == 1) as u8, len: 1.0 });
    }
    // ---- larger buildings: they break the rows with other heights, widths and roofs
    for k in 0..13i32 { for side in [-1.0f32, 1.0] {
        if side < 0.0 && k == 0 { continue; }
        // blocks that slope can hold a deep building, the others end at a retaining wall
        let b = if side > 0.0 { k } else { k - 1 };
        let deep_block = RISE.get(b as usize).map_or(true, |r| *r <= LOW);
        let e = |a: f32| { let r = 128.0 + 36.0 * k as f32 - crate::town::warp(a); (pl.c.0 + a.cos() * r, pl.c.1 + a.sin() * r) };
        let mut a = 0.25 * hashf(k, side as i32, 430);
        while a < TAU - 0.1 {
            let v = hashf(k * 2 + (side > 0.0) as i32, (a * 400.0) as i32, 431);
            let kind = if v < 0.30 && deep_block { 2u8 } else if v < 0.58 { 1 } else { 0 };
            let (wd, d, _) = MANOR[kind as usize];
            let (p, q) = (e(a - 0.004), e(a + 0.004));
            let l = dist(p, q.0, q.1);
            let n = ((q.1 - p.1) / l * side, -(q.0 - p.0) / l * side);
            let (c, deep) = (e(a), pl.half + 0.95 + d * 0.5);
            let s = Spot { at: [c.0 + n.0 * deep, 0.0, c.1 + n.1 * deep], yaw: (-n.0).atan2(-n.1), kind, len: 1.0 };
            let door = (s.at[0] - n.0 * (d * 0.5 + 1.0), s.at[2] - n.1 * (d * 0.5 + 1.0));
            let s = Spot { at: [s.at[0], h(door.0, door.1), s.at[2]], ..s };
            let f = Xf::yaw(s.at, s.yaw, [1.; 3]);
            let ok = [(-1., -1.), (0., -1.), (1., -1.), (1., 0.), (1., 1.), (0., 1.), (-1., 1.), (-1., 0.0f32)].iter().all(|(i, j)| {
                let q = f.p([i * wd * 0.5, 0., j * d * 0.5]);
                let y = h(q[0], q[2]);
                pl.road(q[0], q[2]) > pl.half + 0.5 && seg_dist((q[0], q[2]), AVENUE.0, AVENUE.1) > 8.0 && gate_dist(q[0], q[2]) > 30.0 && (y - s.at[1]).abs() < 3.0 && within(&w, q[0], q[2], 3.0) && !taken(&w, q[0], q[2], 1.5)
            });
            let r = dist(c, pl.c.0, pl.c.1);
            if ok { w.manors.push(s); a += (50.0 + 52.0 * hashf(k, w.manors.len() as i32, 432)) / r; } else { a += 5.0 / r; }
        }
    } }
    // ---- retaining walls between the streets
    for (k, rise) in RISE.iter().enumerate() {
        if *rise <= LOW { continue; }
        let r = |a: f32| 128.0 + 36.0 * (k as f32 + 0.5) - crate::town::warp(a) + 1.6;
        let mut a = 0.0f32;
        while a < TAU {
            let e = |a: f32| (pl.c.0 + a.cos() * r(a), pl.c.1 + a.sin() * r(a));
            let p = e(a);
            let mut b = a + 8.0 / r(a);
            for _ in 0..3 { let q = e(b); b = a + (b - a) * 8.0 / dist(p, q.0, q.1); }
            let q = e(b);
            let c = ((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5);
            if [p, c, q].iter().all(|p| pl.road(p.0, p.1) > 6.0 && dist(SQUARE.0, p.0, p.1) > SQUARE.1 + 1.8) && h(c.0, c.1) > CITY_TOP - 4.0 && w.wall.iter().all(|s| dist((s.at[0], s.at[2]), c.0, c.1) > 12.0) {
                let inn = ((pl.c.0 - c.0), (pl.c.1 - c.1));
                let t = ((q.0 - p.0) / 8.0, (q.1 - p.1) / 8.0);
                let out = if t.1 * inn.0 - t.0 * inn.1 < 0.0 { (t.1, -t.0) } else { (-t.1, t.0) };
                let l = dist(c, pl.c.0, pl.c.1);
                let up = (c.0 + inn.0 / l * 5.0, c.1 + inn.1 / l * 5.0);
                w.steps.push(Spot { at: [c.0, planned(up.0, up.1) + 0.04, c.1], yaw: out.0.atan2(out.1), kind: if *rise <= 6.0 && w.steps.len() % 7 == 3 { 2 } else { (hashf(k as i32, (a * 90.0) as i32, 413) > 0.62) as u8 }, len: *rise });
                a = b;
            } else { a += 2.0 / r(a); }
        }
    }
    // ---- washing over the ring streets of the lower town
    for k in 3..11 { for q in 0..46 {
        let a = (q as f32 + 0.8 * hashf(k, q, 418)) / 46.0 * TAU;
        let r = 128.0 + 36.0 * k as f32 - crate::town::warp(a);
        let (x, z) = (pl.c.0 + a.cos() * r, pl.c.1 + a.sin() * r);
        if hashf(k, q, 419) > 0.5 || pl.radial(r, a) < 11.0 || seg_dist((x, z), AVENUE.0, AVENUE.1) < 14.0 || dist(SQUARE.0, x, z) < SQUARE.1 + 9.0 { continue; }
        let e = |b: f32| { let r = 128.0 + 36.0 * k as f32 - crate::town::warp(b); (pl.c.0 + b.cos() * r, pl.c.1 + b.sin() * r) };
        let (p, n) = (e(a - 0.01), e(a + 0.01));
        // the line runs along local X, from house to house
        w.lines.push(Spot { at: [x, h(x, z), z], yaw: (n.0 - p.0).atan2(n.1 - p.1), kind: 0, len: 1.0 });
    } }
    w
}
/// Inside the ring of the wall, or on the headland of the gate.
pub fn within(w: &Works, x: f32, z: f32, grow: f32) -> bool {
    let c = PLANS[0].c;
    let n = w.rim.len();
    let t = ((z - c.1).atan2(x - c.0) / TAU).rem_euclid(1.0) * n as f32;
    let r = mix(w.rim[t as usize % n], w.rim[(t as usize + 1) % n], t.fract());
    dist(c, x, z) + grow < r || seg_dist((x, z), AVENUE.0, AVENUE.1) < 26.0
}
/// Trees along the avenue and round the market: place, size.
pub fn alley(w: &World) -> Vec<(V3, f32)> {
    let (a, b) = AVENUE;
    let l = dist(a, b.0, b.1);
    let d = ((b.0 - a.0) / l, (b.1 - a.1) / l);
    let mut o = vec![];
    let mut put = |x: f32, z: f32, s: f32| { let free = w.plots.iter().all(|p| !covers(p, x, z, 0.7)); if free && w.height(x, z) > CITY_TOP - 6.0 && PLANS[0].road(x, z) > 0.4 && w.net.edge(x, z) > 0.8 { o.push(([x, w.height(x, z) - 0.15, z], s)); } };
    for k in 3..(l / 8.5) as i32 { for e in [-1.0f32, 1.0] { let (t, q) = (k as f32 * 8.5 + 1.5 * hashf(k, e as i32, 420), e * (6.9 + 0.5 * hashf(k, e as i32, 421))); let (x, z) = (a.0 + d.0 * t - d.1 * q, a.1 + d.1 * t + d.0 * q); if dist(SQUARE.0, x, z) > SQUARE.1 + 1.5 { put(x, z, 0.36 + 0.16 * hashf(k, e as i32, 422)); } } }
    // shade on the market, one tree to each quarter
    let u = d.0.atan2(d.1);
    for (k, t) in [0.75f32, 2.35, -0.75, -2.35].into_iter().enumerate() { let q = u + t; let (x, z) = (SQUARE.0 .0 + q.sin() * 12.0, SQUARE.0 .1 + q.cos() * 12.0); o.push(([x, w.height(x, z) - 0.15, z], 0.40 + 0.03 * k as f32)); }
    let mut put = |x: f32, z: f32, s: f32| { let free = w.plots.iter().all(|p| !covers(p, x, z, 0.7)); if free && PLANS[0].road(x, z) > 0.4 && w.net.edge(x, z) > 0.8 { o.push(([x, w.height(x, z) - 0.15, z], s)); } };
    for k in 0..14 { let t = k as f32 / 14.0 * TAU; let (x, z) = (SQUARE.0 .0 + t.cos() * (SQUARE.1 + 1.4), SQUARE.0 .1 + t.sin() * (SQUARE.1 + 1.4)); put(x, z, 0.42 + 0.14 * hashf(k, 1, 423)); }
    o
}
/// Kitchen gardens where a yard is wide enough, their back to the retaining wall.
pub fn beds(w: &World, k: &Works) -> Vec<Spot> {
    k.steps.iter().filter(|s| s.kind != 2).filter_map(|s| {
        let f = Xf::yaw(s.at, s.yaw, [1.; 3]);
        let at = |x: f32, z: f32| { let p = f.p([x, 0., z]); (p[0], p[2]) };
        let c = at(0., 4.3);
        let y = |q: P2| w.height(q.0, q.1);
        let q: Vec<P2> = [(-3.4, 2.6), (3.4, 2.6), (3.4, 6.2), (-3.4, 6.2), (0., 6.2), (0., 2.6)].into_iter().map(|(x, z)| at(x, z)).collect();
        if y(c) > s.at[1] - 2.5 || q.iter().any(|q| (y(*q) - y(c)).abs() > 0.5 || PLANS[0].road(q.0, q.1) < 4.0 || taken(k, q.0, q.1, 0.5) || w.plots.iter().any(|p| covers(p, q.0, q.1, 0.4))) { return None; }
        Some(Spot { at: [c.0, y(c), c.1], yaw: s.yaw, kind: 0, len: 1.0 })
    }).collect()
}
/// Three raised beds, 6.4 x 3.2 m: cabbages, beans on poles, flowers.
pub fn garden(lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let mut g = Rng::new(612);
    for b in 0..3 {
        let x = -2.2 + 2.2 * b as f32;
        m.mat = ROCK;
        stone_box(&mut m, [x, -0.6, 0.], 0.0, [1.75, 0.80, 3.2], mul(stone(), 0.95));
        m.mat = PLAIN;
        stone_box(&mut m, [x, 0.0, 0.], 0.0, [1.45, 0.24, 2.9], hex(0x4c3a2a));
        for q in 0..7 { for e in [-0.38f32, 0.38] {
            let p = [x + e + g.range(-0.05, 0.05), 0.42, -1.25 + 0.42 * q as f32];
            let r = g.range(0.18, 0.27);
            kit::posy(&mut m, p, [r, r * if b == 1 { 1.5 } else { 0.8 }, r], 5, if b == 2 { Some(if q % 2 == 0 { hex(0xc9a24a) } else { hex(0x9a4c5c) }) } else { None }, lod, (b * 20 + q) as u32);
        } }
        if b == 1 && lod == 0 { for q in 0..4 { let z = -1.1 + 0.73 * q as f32; for e in [-0.5f32, 0.5] { kit::post(&mut m, [x + e, 0.2, z], [x, 2.0, z], 0.05, 0.05, kit::wood(), 1, q as u32); } } kit::post(&mut m, [x, 1.95, -1.2], [x, 1.95, 1.2], 0.05, 0.05, kit::wood(), 1, 9); }
    }
    m
}
/// The market: stalls in two bent rows with the avenue free between them, carts behind, a fountain. (what, at, yaw)
pub fn market(w: &World) -> Vec<(u8, V3, f32)> {
    let ((cx, cz), r) = SQUARE;
    let u = (AVENUE.1 .0 - AVENUE.0 .0).atan2(AVENUE.1 .1 - AVENUE.0 .1);
    let mut o = vec![];
    let mut put = |what: u8, t: f32, rr: f32, turn: f32| { let a = u + t; let (x, z) = (cx + a.sin() * rr, cz + a.cos() * rr); o.push((what, [x, w.height(x, z) - 0.03, z], a + turn)); };
    for e in [-1.0f32, 1.0] {
        // an outer row against the houses
        for k in 0..6 { let t = 0.52 + 0.40 * k as f32; put((k * 2 % 3) as u8, e * t, r - 3.2 + 0.7 * (k % 2) as f32, PI + 0.15 * (k as f32 * 2.3).sin()); }
        // and stalls back to back in the middle
        for k in 0..2 { let t = 1.22 + 0.62 * k as f32; put(k as u8, e * t, r - 7.4, 0.12); put(k as u8 + 1, e * t, r - 9.6, PI - 0.10); }
        put(3, e * 2.80, r - 4.5, 0.7);
    }
    put(3, 0.42, r - 2.6, 2.0);
    put(4, -PI * 0.5, 7.6, 0.0);
    put(5, PI * 0.5, 7.4, 0.0);
    o
}
/// Is the point inside something of `w`, or closer than `grow` to it?
pub fn taken(w: &Works, x: f32, z: f32, grow: f32) -> bool {
    w.churches.iter().any(|s| { let (sn, cs) = s.yaw.sin_cos(); let (dx, dz) = (x - s.at[0], z - s.at[2]); (dx * cs - dz * sn).abs() < NAVE.0 + grow && (dx * sn + dz * cs).abs() < NAVE.1 + grow })
        || w.wall.iter().any(|s| { let (sn, cs) = s.yaw.sin_cos(); let (dx, dz) = (x - s.at[0], z - s.at[2]); (dx * cs - dz * sn).abs() < s.len * 0.5 + grow && (dx * sn + dz * cs).abs() < 1.8 + grow })
        || w.towers.iter().any(|s| dist((s.at[0], s.at[2]), x, z) < 5.0 + grow)
        || w.manors.iter().any(|s| { let (sn, cs) = s.yaw.sin_cos(); let (dx, dz) = (x - s.at[0], z - s.at[2]); let m = MANOR[s.kind as usize]; (dx * cs - dz * sn).abs() < m.0 * 0.5 + grow - 0.95 && (dx * sn + dz * cs).abs() < m.1 * 0.5 + grow - 0.95 })
}
/// Market square on the avenue: centre and radius. Also in common.gdshaderinc.
pub const SQUARE: (P2, f32) = ((-2236.0, 1051.0), 20.0);

/// Houses of the city: rows wall to wall along the ring streets, broken by lanes, closed at the corners.
pub fn plots(h: Height, net: &crate::roads::Net) -> Vec<Plot> {
    let pl = &PLANS[0];
    let w = works(h);
    let mut g = Rng::new(4177);
    let mut out: Vec<Plot> = vec![];
    let mut grid: std::collections::HashMap<(i32, i32), Vec<usize>> = Default::default();
    let cell = |x: f32, z: f32| ((x / 16.0).floor() as i32, (z / 16.0).floor() as i32);
    // outline of a house, a little in from the eaves
    let ring_of = |p: &Plot, e: f32| -> Vec<P2> {
        let (wd, d, ..) = DIM[p.kind as usize];
        let f = Xf::yaw(p.p, p.yaw, [1.; 3]);
        [(-1., -1.), (0., -1.), (1., -1.), (1., 0.), (1., 1.), (0., 1.), (-1., 1.), (-1., 0.0f32)].iter().map(|(a, b)| { let q = f.p([a * (wd * 0.5 + e), 0., b * (d * 0.5 + e)]); (q[0], q[2]) }).collect()
    };
    let fits = |p: &Plot, out: &[Plot], grid: &std::collections::HashMap<(i32, i32), Vec<usize>>, side: f32| -> bool {
        let q = ring_of(p, 0.0);
        if q.iter().any(|q| pl.road(q.0, q.1) < pl.half + 0.55 || net.edge(q.0, q.1) < 1.0 || gate_dist(q.0, q.1) < 24.0 || !within(&w, q.0, q.1, 2.0) || taken(&w, q.0, q.1, 1.0)) { return false; }
        let y: Vec<f32> = q.iter().map(|q| h(q.0, q.1)).collect();
        let (lo, hi) = y.iter().fold((1e9f32, -1e9f32), |a, v| (a.0.min(*v), a.1.max(*v)));
        if lo < CITY_TOP - 9.0 || hi - lo > 4.6 || hi - p.p[1] > 3.4 { return false; }
        // neighbours may share a wall, nothing more
        let c = cell(p.p[0], p.p[2]);
        for j in -1..=1 { for i in -1..=1 { for k in grid.get(&(c.0 + i, c.1 + j)).into_iter().flatten() {
            let o = &out[*k];
            if q.iter().any(|q| covers(o, q.0, q.1, side)) || covers(o, p.p[0], p.p[2], 0.0) || ring_of(o, 0.0).iter().any(|q| covers(p, q.0, q.1, side)) { return false; }
        } } }
        true
    };
    for k in 0..=14i32 {
        let base = 128.0 + 36.0 * k as f32;
        for side in [-1.0f32, 1.0] {
            // the castle has the inside of the first ring to itself
            if side < 0.0 && k == 0 { continue; }
            let e = |a: f32| { let r = base - crate::town::warp(a); (pl.c.0 + a.cos() * r, pl.c.1 + a.sin() * r) };
            let mut a = g.f() * 0.1;
            let end = a + TAU;
            let mut run = 0;
            let mut last = 9usize;
            while a < end {
                // tall and narrow near the castle, lower and wider by the wall; the same kind never twice running
                let near = 1.0 - smooth(1.0, 10.0, k as f32);
                let odds: [f32; 8] = [0.10 * (1.0 - near) * (k > 8) as u8 as f32, 0.12, 0.05 + 0.04 * near, 0.09 + 0.08 * near, 0.16 * (1.0 - near), 0.15 + 0.10 * near, 0.17, 0.17];
                let mut kind = 5;
                for _ in 0..4 { let mut v = g.f() * odds.iter().sum::<f32>(); kind = odds.iter().position(|o| { v -= o; v < 0.0 }).unwrap_or(5); if kind != last { break; } }
                let (wd, d, ..) = DIM[kind];
                let deep = pl.half + 0.9 + 0.35 * g.f() + d * 0.5;
                // square to the street, not to the castle
                let frame = |b: f32| { let (p, q) = (e(b - 0.004), e(b + 0.004)); let l = dist(p, q.0, q.1); let t = ((q.0 - p.0) / l, (q.1 - p.1) / l); let c = e(b); let n = (t.1 * side, -t.0 * side); ((c.0 + n.0 * deep, c.1 + n.1 * deep), n) };
                let along = |b: f32| { let (p, q) = (frame(b).0, frame(b + 0.004).0); dist(p, q.0, q.1) / 0.004 };
                let b = a + (wd * 0.5) / along(a).max(20.0);
                let ((x, z), n) = frame(b);
                let door = (x - n.0 * (d * 0.5 + 1.0), z - n.1 * (d * 0.5 + 1.0));
                let p = Plot { p: [x, h(door.0, door.1), z], yaw: (-n.0).atan2(-n.1), kind: kind as u8 };
                // groves and orchards grow towards the edge of the city
                let wild = fbm(x / 74.0, z / 74.0, 2, 414) > mix(0.32, -0.10, smooth(3.0, 12.0, k as f32));
                if wild || !fits(&p, &out, &grid, -0.35) { a += 1.2 / along(a).max(20.0); run = 0; continue; }
                grid.entry(cell(x, z)).or_default().push(out.len());
                out.push(p);
                last = kind;
                run += 1;
                a = b + (wd * 0.5 - 0.06) / along(b).max(20.0);
                // a lane through to the yard after five to nine houses
                if run >= 5 + (g.u() % 5) as i32 { a += g.range(1.7, 2.6) / along(b).max(20.0); run = 0; }
            }
        }
    }
    // corner houses shut the ends of the blocks and look onto the climbing streets
    for k in 0..14i32 {
        if RISE.get(k as usize).map_or(false, |r| *r > LOW) { continue; }
        for q in 0..36 { for side in [-1.0f32, 1.0] {
            let r = 128.0 + 36.0 * (k as f32 + 0.5);
            let m = if r > 260.0 { 18.0 } else { 9.0 };
            if q as f32 >= m { continue; }
            // follow the street itself: it winds a little
            let ang = |r: f32| q as f32 / m * TAU - 0.10 * (r / 60.0).sin();
            let r = r - crate::town::warp(ang(r));
            let c = |r: f32| (pl.c.0 + ang(r).cos() * r, pl.c.1 + ang(r).sin() * r);
            let (p0, p1) = (c(r - 2.0), c(r + 2.0));
            let l = dist(p0, p1.0, p1.1);
            let n = ((p1.1 - p0.1) / l * side, -(p1.0 - p0.0) / l * side);
            for kind in [5usize, 4, 7, 5] {
                let d = DIM[kind].1;
                let deep = pl.half + 1.0 + d * 0.5;
                let o = c(r);
                let (x, z) = (o.0 + n.0 * deep, o.1 + n.1 * deep);
                let door = (x - n.0 * (d * 0.5 + 1.0), z - n.1 * (d * 0.5 + 1.0));
                let p = Plot { p: [x, h(door.0, door.1), z], yaw: (-n.0).atan2(-n.1), kind: kind as u8 };
                if fits(&p, &out, &grid, 0.15) { grid.entry(cell(x, z)).or_default().push(out.len()); out.push(p); break; }
            }
        } }
    }
    out
}

// ------------------------------------------------------------------ gothic masonry, any size

const UP: V3 = [0., 1., 0.];
fn castle_stone() -> C3 { hex(0xe2d2ab) }
fn slate() -> C3 { hex(0x4a606c) }
/// Flat four-sided face seen from `n`.
fn f4(m: &mut Mesh, v: [V3; 4], n: V3, c: [C3; 4]) {
    let i = m.pos.len() as u32;
    for (p, c) in v.into_iter().zip(c) { m.v(p, n, [0.; 2], G0, c); }
    face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3);
}
/// Wall face with the mason's gradient: `foot` and `head` darken its ends.
fn wall(m: &mut Mesh, a: V3, u: V3, l: f32, h: f32, c: C3, foot: f32, head: f32) {
    let n = cross(u, UP);
    let s = |f: f32| [c[0] * (1.0 - f), c[1] * (1.0 - f * 0.88), c[2] * (1.0 - f * 0.62)];
    let p = |x: f32, y: f32| add(add(a, mul(u, x)), [0., y, 0.]);
    let (y1, y2) = ((h * 0.22).min(5.0), h - (h * 0.18).min(4.0));
    f4(m, [p(0., 0.), p(l, 0.), p(l, y1), p(0., y1)], n, [s(foot), s(foot), c, c]);
    f4(m, [p(0., y1), p(l, y1), p(l, y2), p(0., y2)], n, [c; 4]);
    f4(m, [p(0., y2), p(l, y2), p(l, h), p(0., h)], n, [c, c, s(head), s(head)]);
}
/// Block standing on `p`, turned by `yaw`, without its underside.
fn stone_box(m: &mut Mesh, p: V3, yaw: f32, s: V3, c: C3) {
    let x = Xf::yaw(p, yaw, [1.; 3]);
    let (a, b) = (s[0] * 0.5, s[2] * 0.5);
    let q = |i: f32, y: f32, k: f32| x.p([i * a, y * s[1], k * b]);
    let d = mul(c, 0.86);
    f4(m, [q(-1., 0., 1.), q(1., 0., 1.), q(1., 1., 1.), q(-1., 1., 1.)], x.d([0., 0., 1.]), [d, d, c, c]);
    f4(m, [q(-1., 0., -1.), q(1., 0., -1.), q(1., 1., -1.), q(-1., 1., -1.)], x.d([0., 0., -1.]), [d, d, c, c]);
    f4(m, [q(1., 0., -1.), q(1., 0., 1.), q(1., 1., 1.), q(1., 1., -1.)], x.d([1., 0., 0.]), [d, d, c, c]);
    f4(m, [q(-1., 0., -1.), q(-1., 0., 1.), q(-1., 1., 1.), q(-1., 1., -1.)], x.d([-1., 0., 0.]), [d, d, c, c]);
    f4(m, [q(-1., 1., -1.), q(1., 1., -1.), q(1., 1., 1.), q(-1., 1., 1.)], UP, [mul(c, 1.08); 4]);
}
/// Tall pointed light: `c` middle of its sill, u along the wall. Splayed stone frame, mullion and a Y of tracery.
fn lancet(m: &mut Mesh, c: V3, u: V3, w: f32, h: f32, lod: u8) {
    let n = cross(u, UP);
    let was = m.mat;
    let at = |x: f32, y: f32, d: f32| add(add(c, mul(u, x)), add([0., y, 0.], mul(n, d)));
    let hw = w * 0.5;
    let rise = (w * 0.95).min(h * 0.4);
    let sp = h - rise;
    if lod > 1 {
        for (g, d, c, l) in [(1.32f32, 0.08f32, mul(castle_stone(), 1.02), G0), (1.0, 0.16, hex(0x33414e), LIT)] {
            m.mat = if g > 1.1 { ROCK } else { PLAIN };
            let i = m.pos.len() as u32;
            for (x, y) in [(-hw * g, 0.), (hw * g, 0.), (hw * g, sp), (0., sp + rise * g), (-hw * g, sp)] { m.v(at(x, y, d), n, [0.; 2], l, c); }
            for q in 1..4 { face(m, i, i + q, i + q + 1); }
        }
        m.mat = was;
        return;
    }
    let k = if lod == 0 { 6 } else { 2 };
    let head = |s: f32, k: usize, q: usize| { let x = q as f32 / k as f32 * 2.0 - 1.0; (x * s, sp + rise * kit::ogive(x) * s / hw) };
    // glass, darker towards the head
    m.mat = GLASS;
    let i = m.pos.len() as u32;
    let around = (w / 1.1).max(1.0);
    for q in 0..=k { let (x, y) = head(hw, k, q); for (yy, col) in [(0.0, hex(0x46586a)), (y, hex(0x25323f))] { m.v(at(x, yy, 0.03), n, [(x / w + 0.5) * around, -yy / 1.3], LIT, col); } }
    for q in 0..k as u32 { let a = i + q * 2; face(m, a, a + 1, a + 2); face(m, a + 1, a + 3, a + 2); }
    // frame: flat band proud of the wall and the splay behind it
    m.mat = ROCK;
    let (t, d) = ((0.12 * w).clamp(0.12, 0.42), (0.10 * w).clamp(0.10, 0.35));
    let s = castle_stone();
    let mut p: Vec<((f32, f32), (f32, f32))> = vec![((-hw, -0.1), (-hw - t, -0.1))];
    for q in 0..=k { p.push((head(hw, k, q), { let o = head(hw + t, k, q); (o.0, o.1 + t * 0.4) })); }
    p.push(((hw, -0.1), (hw + t, -0.1)));
    for q in p.windows(2) {
        let ((a, oa), (b, ob)) = (q[0], q[1]);
        f4(m, [at(a.0, a.1, d), at(b.0, b.1, d), at(ob.0, ob.1, d), at(oa.0, oa.1, d)], n, [mul(s, 1.06); 4]);
        if lod == 0 {
            let e = norm(sub(at(0., sp * 0.6, 0.), at((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5, 0.)));
            f4(m, [at(a.0, a.1, 0.02), at(b.0, b.1, 0.02), at(b.0, b.1, d), at(a.0, a.1, d)], norm(add(e, mul(n, 0.4))), [mul(s, 0.62); 4]);
            f4(m, [at(oa.0, oa.1, 0.0), at(ob.0, ob.1, 0.0), at(ob.0, ob.1, d), at(oa.0, oa.1, d)], norm(add(mul(e, -1.0), mul(n, 0.4))), [mul(s, 0.9); 4]);
        }
    }
    let z = mul(s, 0.92);
    if w > 1.0 {
        let b = (w * 0.055).max(0.05);
        f4(m, [at(-b, 0., 0.10), at(b, 0., 0.10), at(b, sp + rise * 0.35, 0.10), at(-b, sp + rise * 0.35, 0.10)], n, [z; 4]);
        if lod == 0 { for e in [-1.0f32, 1.0] { let p: Vec<V3> = (0..=4).map(|q| { let x = q as f32 / 2.0 - 1.0; at(e * hw * 0.5 + x * hw * 0.5, sp + rise * 0.30 * kit::ogive(x), 0.0) }).collect(); for s in p.windows(2) { kit::beam(m, s[0], s[1], n, b * 2.0, 0.12, z, 1, 1); } } }
    }
    if lod == 0 { m.mat = ROCK; let x = Xf { x: u, y: UP, z: n, o: at(0., -0.32, d * 0.5) }; let mut q = Mesh::default(); q.mat = ROCK; q.cube([0.; 3], [w + t * 2.6, 0.24, d * 2.2], mul(s, 1.04)); m.add(&q, x); }
    m.mat = was;
}
/// Square shaft with a crocketed point.
fn pinnacle(m: &mut Mesh, p: V3, w: f32, h: f32, lod: u8) {
    let was = m.mat;
    let s = castle_stone();
    m.mat = ROCK;
    if lod > 1 { let mut q = Mesh::default(); q.mat = ROCK; q.lathe(&[(w * 0.7, 0., s, 0.), (w * 0.7, h * 0.45, s, 0.), (0.02, h, mul(s, 0.85), 0.)], 4, 0., 1); m.add(&q, Xf::at(p)); m.mat = was; return; }
    stone_box(m, p, 0.0, [w, h * 0.42, w], s);
    let y = h * 0.42;
    stone_box(m, add(p, [0., y, 0.]), 0.0, [w * 1.3, w * 0.22, w * 1.3], mul(s, 1.05));
    let (b, top) = (add(p, [0., y + w * 0.22, 0.]), add(p, [0., h, 0.]));
    for k in 0..4 {
        let a = k as f32 * PI * 0.5;
        let (d, u) = ([a.sin(), 0., a.cos()], [a.cos(), 0., -a.sin()]);
        let e = |x: f32| add(b, add(mul(d, w * 0.42), mul(u, x * w * 0.42)));
        let n = norm(add(d, [0., 0.25, 0.]));
        let i = m.v(e(-1.), n, [0.; 2], G0, mul(s, 0.9)); m.v(e(1.), n, [0.; 2], G0, mul(s, 0.9)); m.v(top, n, [0.; 2], G0, mul(s, 0.8));
        face(m, i, i + 1, i + 2);
        // crockets climb the edges
        if lod == 0 { let c = add(d, u); for q in 1..4 { let t = q as f32 * 0.24; let o = add(lerp(b, top, t), mul(c, w * 0.42 * (1.0 - t))); let r = w * 0.16 * (1.0 - t * 0.5); let e = norm(add(d, u)); let v = norm(sub(u, d)); let tip = add(o, add(mul(e, r * 1.5), [0., r * 0.8, 0.])); for w in [-1.0f32, 1.0] { let i = m.v(add(o, [0., -r, 0.]), norm(add(mul(v, w), e)), [0.; 2], G0, mul(s, 0.8)); m.v(tip, norm(add(mul(v, w), UP)), [0.; 2], G0, mul(s, 1.1)); m.v(add(o, add(mul(v, w * r), [0., r * 0.7, 0.])), norm(add(mul(v, w), UP)), [0.; 2], G0, s); face(m, i, i + 1, i + 2); } } }
    }
    m.mat = was;
}
/// Row of merlons with sloped caps from a to b.
fn merlons(m: &mut Mesh, a: V3, b: V3, t: f32, size: f32, c: C3) {
    let d = sub(b, a);
    let l = dot(d, d).sqrt();
    let n = (l / (size * 1.75)).round().max(1.0) as usize;
    let yaw = d[0].atan2(d[2]) - PI * 0.5;
    for k in 0..n { stone_box(m, lerp(a, b, (k as f32 + 0.5) / n as f32), yaw, [size, size * 1.05, t], c); }
}

/// Round or many-sided tower. Everything scales with `r`.
#[derive(Clone, Copy)]
pub struct Tower {
    pub r: f32,
    /// foot (the masonry goes on 14 m below) and top of the shaft
    pub y0: f32, pub y1: f32,
    /// height of the slate hat, 0 for none
    pub hat: f32,
    /// machicolated gallery under the hat; without it the eave sits right on a cornice
    pub crown: bool,
    /// storeys with windows, windows on each
    pub rows: usize, pub lights: usize,
    pub turn: f32,
}
pub fn tower(m: &mut Mesh, o: V3, t: Tower, lod: u8, seed: u32) {
    let (r, s) = (t.r, castle_stone());
    let h = t.y1 - t.y0;
    let seg = match lod { 0 => if r > 6.0 { 24 } else { 16 }, 1 => if r > 6.0 { 14 } else { 8 }, _ => if r > 6.0 { 8 } else { 6 } };
    let lights = if lod > 1 { t.lights.min(3) } else { t.lights };
    let rows = if lod > 1 { t.rows.min(3) } else { t.rows }.max(1);
    let mut q = Mesh::default();
    let dk = |f: f32| [s[0] * (1.0 - f), s[1] * (1.0 - f * 0.88), s[2] * (1.0 - f * 0.62)];
    let b = (r * 1.4).min(h * 0.25);
    // battered foot, shaft drawn in a little, dark under the gallery
    if lod > 1 { kit::round(&mut q, &[(r * 1.2, t.y0 - 14.0, dk(0.3)), (r * 1.0, t.y0 + b, s), (r * 0.97, t.y1, dk(0.15))], seg, RUBBLE, STONE_M, seed); }
    else { kit::round(&mut q, &[(r * 1.24, t.y0 - 14.0, dk(0.3)), (r * 1.17, t.y0, dk(0.24)), (r * 1.02, t.y0 + b, s), (r * 0.97, t.y1 - r * 0.9, s), (r * 0.97, t.y1, dk(0.3))], seg, RUBBLE, STONE_M, seed); }
    let fl = (h - b - r * 0.9) / rows as f32;
    // string courses between storeys
    let belt = |q: &mut Mesh, y: f32, rr: f32, e: f32, hh: f32| kit::round(q, &[(rr, y - hh, dk(0.35)), (rr + e, y - hh * 0.3, mul(s, 1.02)), (rr + e, y + hh * 0.3, mul(s, 1.08)), (rr, y + hh, s)], seg, ROCK, STONE_M, 1);
    for k in 0..=rows { if lod > 1 || lod > 0 && k > 0 && k < rows && rows > 2 { continue; } let y = t.y0 + b + fl * k as f32; belt(&mut q, y, r * mix(1.02, 0.97, k as f32 / rows as f32), r * 0.05, r * 0.07 + 0.08); }
    // engaged shafts give the height its lines
    if r > 3.5 && lod < 2 { for k in 0..8 {
        let a = k as f32 / 8.0 * TAU + t.turn + PI / 8.0;
        let d = [a.sin(), 0., a.cos()];
        q.mat = ROCK;
        let w = r * 0.12;
        let u = [a.cos(), 0., -a.sin()];
        let p = |x: f32, y: f32, e: f32| add(add(mul(d, r * 0.96 + e), mul(u, x * w)), [0., y, 0.]);
        let (y0, y1, e) = (t.y0, t.y1 - r * 0.25, w * 0.9 + r * 0.05);
        f4(&mut q, [p(-1., y0, e), p(1., y0, e), p(1., y1, e), p(-1., y1, e)], d, [dk(0.2), dk(0.2), s, s]);
        if lod == 0 { for x in [-1.0f32, 1.0] { f4(&mut q, [p(x, y0, 0.), p(x, y0, e), p(x, y1, e), p(x, y1, 0.)], mul(u, x), [dk(0.3), dk(0.25), mul(s, 0.88), mul(s, 0.82)]); } }
    } }
    for k in 0..rows { for j in 0..lights {
        // stairs wind up inside, so the lights wind up outside
        let a = (j as f32 + if r > 3.5 { 0.0 } else { 0.35 * k as f32 }) / lights as f32 * TAU + t.turn;
        let a = if r > 3.5 { (a / (PI / 4.0)).round() * PI / 4.0 + t.turn - (t.turn / (PI / 4.0)).round() * PI / 4.0 } else { a };
        let d = [a.sin(), 0., a.cos()];
        let w = (r * 0.30).max(0.7);
        let y = t.y0 + b + fl * (k as f32 + 0.22);
        lancet(&mut q, [d[0] * r * 1.0, y, d[2] * r * 1.0], [a.cos(), 0., -a.sin()], w, (fl * 0.58).min(w * 5.0), if lod == 1 && y > 78.0 { 2 } else { lod });
    } }
    let mut eave = r * 1.16;
    let mut base = t.y1;
    if t.crown {
        // gallery thrown out on corbels, with murder holes in the shade between them
        let (e, c) = (r * 1.24, (r * 0.34).max(0.5));
        let n = if lod == 0 { (r * 3.6).clamp(12.0, 34.0) as usize } else { 0 };
        q.mat = ROCK;
        for k in 0..n { let a = k as f32 / n as f32 * TAU; let d = [a.sin(), 0., a.cos()]; let w = r * TAU / n as f32 * 0.42; stone_box(&mut q, [d[0] * r * 1.03, t.y1 - c, d[2] * r * 1.03], a, [w, c, r * 0.24], mul(s, 0.95)); stone_box(&mut q, [d[0] * r * 1.10, t.y1 - c * 0.5, d[2] * r * 1.10], a, [w, c * 0.5, r * 0.26], mul(s, 0.98)); }
        if lod > 1 { kit::round(&mut q, &[(r * 0.97, t.y1 - c, dk(0.55)), (e, t.y1, dk(0.2)), (e, t.y1 + c * 1.9, s), (0.02, t.y1 + c * 1.9, dk(0.3))], seg, RUBBLE, STONE_M, 1); }
        else { kit::round(&mut q, &[(r * 0.97, t.y1 - if lod == 0 { 0.02 } else { c }, dk(0.55)), (e, t.y1, dk(0.45)), (e, t.y1 + c * 0.2, mul(s, 1.05)), (e, t.y1 + c * 1.5, s), (e - r * 0.10, t.y1 + c * 1.5, mul(s, 1.05)), (e - r * 0.10, t.y1 + c * 0.6, dk(0.3)), (0.02, t.y1 + c * 0.6, dk(0.3))], seg, RUBBLE, STONE_M, 1); }
        let k = match lod { 0 => (r * 2.6).clamp(9.0, 26.0) as usize, 1 => (r * 1.4).clamp(6.0, 12.0) as usize, _ => 0 };
        q.mat = STONES;
        for j in 0..k { let a = (j as f32 + 0.5) / k as f32 * TAU; let rr = e - r * 0.05; stone_box(&mut q, [a.sin() * rr, t.y1 + c * 1.5, a.cos() * rr], a, [rr * TAU / k as f32 * 0.55, c * 0.9, r * 0.10], mul(s, 1.03)); }
        // drum behind the gallery carries the hat
        if t.hat > 0.0 { kit::round(&mut q, &[(r * 0.86, t.y1 + c * 0.5, dk(0.3)), (r * 0.86, t.y1 + c * 2.6, dk(0.1))], seg, RUBBLE, STONE_M, 1); base = t.y1 + c * 2.6; eave = r * 1.02; }
    } else if lod < 2 { belt(&mut q, t.y1, r * 0.97, r * 0.14, r * 0.10); }
    if t.hat > 0.0 {
        spire(&mut q, base, eave, t.hat, seg, lod);
        if r > 3.0 && lod == 0 { for k in 0..4 { let a = k as f32 * PI * 0.5 + t.turn; lucarne(&mut q, [a.sin(), 0., a.cos()], eave * 0.74, base + t.hat * 0.115, r * 0.34, lod); } }
    }
    m.add(&q, Xf::at(o));
}
/// Steep slate hat round the axis, flared at the eave, with its iron point.
fn spire(m: &mut Mesh, y: f32, r: f32, h: f32, seg: usize, lod: u8) {
    let c = slate();
    let p: &[(f32, f32, f32)] = if lod == 0 { &[(1.0, -0.012, 0.6), (1.02, 0.0, 0.9), (0.80, 0.075, 0.96), (0.62, 0.20, 1.0), (0.42, 0.42, 1.04), (0.20, 0.72, 1.08), (0.03, 0.985, 1.12), (0.001, 1.0, 1.1)] } else { &[(1.02, -0.01, 0.8), (0.70, 0.13, 0.97), (0.36, 0.5, 1.05), (0.001, 1.0, 1.1)] };
    let far = [p[0], p[1], p[p.len() - 1]];
    let p = if lod > 1 { &far[..] } else { p };
    let pr: Vec<_> = p.iter().map(|q| (q.0 * r, y + q.1 * h, mul(c, q.2))).collect();
    if lod < 2 { kit::round(m, &[(r * 0.8, y - 0.05, mul(c, 0.4)), (r * 1.0, y - 0.012 * h, mul(c, 0.4))], seg, PLAIN, 1.0, 1); }
    kit::round(m, &pr, seg, SLATE, TILE_M, 1);
    let was = m.mat;
    let s = (r * 0.5).clamp(0.8, 5.0);
    if lod == 0 { kit::finial(m, [0., y + h * 0.985, 0.], s); } else if lod < 2 { m.with(PLAIN).lathe(&[(0.10 * s, y + h * 0.97, kit::iron(), 0.), (0.02, y + h + 1.1 * s, kit::iron(), 0.)], 4, 0., 1); }
    m.mat = was;
}
/// Small gabled stone window on a slope: `d` the way it faces, `r` how far out, sill at y.
fn lucarne(m: &mut Mesh, d: V3, r: f32, y: f32, w: f32, lod: u8) {
    let was = m.mat;
    if lod > 1 { return; }
    let u = cross(UP, d);
    let s = castle_stone();
    let p = |x: f32, yy: f32, e: f32| add(add(mul(d, r + e), mul(u, x * w * 0.5)), [0., y + yy * w, 0.]);
    m.mat = ROCK;
    f4(m, [p(-1., -0.3, 0.), p(1., -0.3, 0.), p(1., 1.3, 0.), p(-1., 1.3, 0.)], d, [s; 4]);
    let i = m.v(p(-1.1, 1.3, 0.), d, [0.; 2], G0, s); m.v(p(1.1, 1.3, 0.), d, [0.; 2], G0, s); m.v(p(0., 2.6, 0.), d, [0.; 2], G0, mul(s, 0.9));
    face(m, i, i + 1, i + 2);
    let deep = -w * 1.6;
    for x in [-1.0f32, 1.0] {
        f4(m, [p(x, -0.3, 0.), p(x, 1.3, 0.), p(x, 1.3, deep), p(x, -0.3, deep)], mul(u, x), [mul(s, 0.85); 4]);
        m.mat = SLATE;
        let i = m.pos.len() as u32;
        let n = norm(add(mul(u, x), [0., 0.5, 0.]));
        for (q, uv) in [(p(x * 1.3, 1.05, 0.2 * w), [0., 0.6]), (p(0., 2.75, 0.2 * w), [0., 0.]), (p(0., 2.75, deep), [0.7, 0.]), (p(x * 1.3, 1.05, deep), [0.7, 0.6])] { m.v(q, n, uv, G0, slate()); }
        face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3);
        m.mat = ROCK;
    }
    lancet(m, p(0., 0., 0.), u, w * 0.5, w * 1.5, lod.max(1));
    m.mat = was;
}
/// Gabled slate roof over a hall: ridge along Z of `x`, half width, half length, eave and rise. Coped stone gables.
fn hall_roof(m: &mut Mesh, x: Xf, hw: f32, hl: f32, y: f32, rh: f32, lod: u8) {
    let mut q = Mesh::default();
    let (c, s) = (slate(), castle_stone());
    let n = if lod == 0 { 5 } else { 2 };
    let sl = hw.hypot(rh);
    // a slope that swells a hand's breadth and kicks out at the gutter
    let at = |sd: f32, t: f32, v: f32| { let k = 1.05 * (1.0 - t); [sd * hw * k, y + rh * if k <= 1.0 { 1.0 - k + 0.02 * (k * PI).sin() } else { (1.0 - k) * 0.4 }, mix(-hl, hl, v)] };
    for sd in [1.0f32, -1.0] {
        q.mat = SLATE;
        kit::skin(&mut q, n, if lod == 0 { 6 } else { 1 }, |t, v| [v * hl * 2.0 / TILE_M, (1.0 - t) * sl / TILE_M], [sd, 0.6, 0.], |t, _| mul(c, 0.86 + 0.2 * t), |t, v| at(sd, t, v));
        q.mat = ROCK;
        f4(&mut q, [at(sd, 0., 0.), at(sd, 0., 1.), add(at(sd, 0., 1.), [0., -0.5, 0.]), add(at(sd, 0., 0.), [0., -0.5, 0.])], [sd, 0., 0.], [mul(s, 1.05), mul(s, 1.05), mul(s, 0.6), mul(s, 0.6)]);
    }
    for f in [1.0f32, -1.0] {
        q.mat = STONES;
        let z = f * hl;
        let i = q.pos.len() as u32;
        for (a, yy, d) in [(-hw, y - 0.1, 1.0f32), (hw, y - 0.1, 1.0), (0., y + rh, 0.85)] { q.v([a, yy, z], [0., 0., f], [0.; 2], G0, mul(s, d)); }
        face(&mut q, i, i + 1, i + 2);
        // coping stands above the slates
        if lod < 2 { for sd in [-1.0f32, 1.0] { kit::mould(&mut q, &[[sd * hw * 1.06, y - 0.2, z - f * 0.3], [sd * hw * 0.5, y + rh * 0.51, z - f * 0.3], [0., y + rh + 0.3, z - f * 0.3]], [0., 0., f], (hw * 0.10).clamp(0.4, 1.0), 0.75, mul(s, 1.05), true, 3); } }
        if lod == 0 { kit::finial(&mut q, [0., y + rh + 0.4, z], (hw * 0.25).clamp(1.0, 3.0)); }
    }
    // iron comb along the ridge
    if lod == 0 { let k = (hl * 2.0 / 1.4) as usize; for j in 1..k { let z = -hl + hl * 2.0 * j as f32 / k as f32; q.mat = PLAIN; let c = kit::iron(); f4(&mut q, [[0.0, y + rh, z - 0.35], [0., y + rh, z + 0.35], [0., y + rh + 1.1, z], [0., y + rh + 1.1, z]], [1., 0., 0.], [c; 4]); f4(&mut q, [[0.0, y + rh, z - 0.35], [0., y + rh, z + 0.35], [0., y + rh + 1.1, z], [0., y + rh + 1.1, z]], [-1., 0., 0.], [c; 4]); } }
    m.add(&q, x);
}
/// Gothic elevation: bays between buttresses, a tall light in each, parapet and pinnacles.
/// `a` lower left corner, `u` along the wall, `n` bays, `y` sill and height of the lights as shares of h.
#[derive(Clone, Copy)]
struct Bays { n: usize, sill: f32, tall: f32, wide: f32, upper: bool, butt: f32, pins: bool }
fn elevation(m: &mut Mesh, a: V3, u: V3, l: f32, h: f32, b: Bays, lod: u8) {
    let was = m.mat;
    let (n, s) = (cross(u, UP), castle_stone());
    let at = |x: f32, y: f32, d: f32| add(add(a, mul(u, x)), add([0., y, 0.], mul(n, d)));
    m.mat = STONES;
    wall(m, at(0., -12., 0.), u, l, h + 12.0, s, 0.3, 0.25);
    let yaw = n[0].atan2(n[2]);
    m.mat = ROCK;
    // plinth, sill course, cornice
    for (y, e, t) in [(h - 0.5, 0.65, 0.8f32), (0.0f32, 0.55f32, 2.2f32), (h * b.sill - 0.9, 0.35, 0.5)].into_iter().take(if lod > 1 { 1 } else { 3 }) { stone_box(m, at(l * 0.5, y, e * 0.5 - 0.1), yaw, [l + e, t, e + 0.2], mul(s, 1.05)); }
    let bw = l / b.n as f32;
    for k in 0..b.n {
        let x = bw * (k as f32 + 0.5);
        let w = bw * b.wide;
        lancet(m, at(x, h * b.sill, 0.02), u, w, h * b.tall, lod);
        if b.upper && lod < 2 { for e in [-0.25f32, 0.25] { lancet(m, at(x + e * w * 1.1, h * (b.sill + b.tall + 0.06), 0.02), u, w * 0.40, h * (0.93 - b.sill - b.tall - 0.06).max(0.08), lod.max(1)); } }
    }
    if b.butt > 0.0 { for k in 0..=b.n {
        let x = (bw * k as f32).clamp(0.6, l - 0.6);
        let w = (bw * 0.20).clamp(0.8, 2.4);
        if lod > 1 { stone_box(m, at(x, -1.0, b.butt * 0.3), yaw, [w, h * 0.93, b.butt * 0.6], mul(s, 0.96)); } else { kit::buttress(m, at(x, -1.0, 0.0), n, w, b.butt, h * 0.96 + 1.0, s, lod); }
        if b.pins { pinnacle(m, at(x, h * 0.90, b.butt * 0.25), w * 0.85, h * 0.12 + w * 4.0, lod); }
    } }
    m.mat = was;
}
/// Four elevations round a rectangle centred on `c` (front +Z).
fn mass(m: &mut Mesh, c: V3, hw: f32, hl: f32, h: f32, front: Bays, side: Bays, lod: u8) {
    elevation(m, add(c, [-hw, 0., hl]), [1., 0., 0.], hw * 2.0, h, front, lod);
    elevation(m, add(c, [hw, 0., -hl]), [-1., 0., 0.], hw * 2.0, h, front, lod);
    elevation(m, add(c, [hw, 0., hl]), [0., 0., -1.], hl * 2.0, h, side, lod);
    elevation(m, add(c, [-hw, 0., -hl]), [0., 0., 1.], hl * 2.0, h, side, lod);
}
/// Flying buttress or covered bridge from `a` to `b`; `arch` how deep its pointed underside is cut.
fn flyer(m: &mut Mesh, a: V3, b: V3, w: f32, t: f32, arch: f32, rail: bool, lod: u8) {
    let was = m.mat;
    let s = castle_stone();
    let d = sub(b, a);
    let side = norm(cross([d[0], 0., d[2]], UP));
    let k = [8, 4, 2][lod as usize];
    let top = |x: f32| lerp(a, b, x);
    let low = |x: f32| add(top(x), [0., -t - arch * (1.0 - kit::ogive(x * 2.0 - 1.0)), 0.]);
    m.mat = ROCK;
    for q in 0..k {
        let (x0, x1) = (q as f32 / k as f32, (q + 1) as f32 / k as f32);
        for e in [-1.0f32, 1.0] { let o = mul(side, e * w * 0.5); f4(m, [add(low(x0), o), add(low(x1), o), add(top(x1), o), add(top(x0), o)], mul(side, e), [mul(s, 0.8), mul(s, 0.8), s, s]); }
        let o = mul(side, w * 0.5);
        f4(m, [sub(low(x0), o), add(low(x0), o), add(low(x1), o), sub(low(x1), o)], [0., -1., 0.], [mul(s, 0.5); 4]);
    }
    let o = mul(side, w * 0.62);
    let (p, q) = (add(top(0.), [0., 0.25, 0.]), add(top(1.), [0., 0.25, 0.]));
    f4(m, [sub(p, o), add(p, o), add(q, o), sub(q, o)], UP, [mul(s, 1.08); 4]);
    for e in [-1.0f32, 1.0] { let o = mul(o, e); f4(m, [add(top(0.), add(o, [0., -0.2, 0.])), add(top(1.), add(o, [0., -0.2, 0.])), add(q, o), add(p, o)], mul(side, e), [mul(s, 1.02); 4]); }
    if rail && lod < 2 { for e in [-1.0f32, 1.0] { let o = mul(side, e * w * 0.5); merlons(m, add(p, o), add(q, o), 0.5, 1.3, s); } }
    m.mat = was;
}
/// Receding rings of voussoirs on slim shafts round an opening in the plane z = `zz`, facing `f`.
/// `shape` is the arch over -1..1: `kit::ogive`, or a half circle.
pub fn archivolt(m: &mut Mesh, a: f32, sp: f32, rise: f32, shape: impl Fn(f32) -> f32, zz: f32, f: f32, orders: usize, lod: u8, seed: u32) {
    let was = m.mat;
    let (s, n) = (castle_stone(), [0., 0., f]);
    m.mat = ROCK;
    for o in 0..orders {
        let (r0, w, d) = (a + 0.42 * o as f32, 0.42, 0.18 + 0.20 * o as f32);
        let kk = if lod == 0 { 17 } else { 6 };
        for q in 0..kk {
            let gg = |r: f32, t: f32| { let x = t * 2.0 - 1.0; [x * r, sp + (rise + (r - a) * 1.2) * shape(x)] };
            let (t0, t1) = ((q as f32 + 0.03) / kk as f32, (q as f32 + 0.97) / kk as f32);
            let c = mul(s, 0.90 + 0.22 * hashf(q as i32, (seed + o as u32) as i32, 415));
            let (p, r, pp, rr) = (gg(r0, t0), gg(r0, t1), gg(r0 + w, t0), gg(r0 + w, t1));
            let e = |v: [f32; 2], d: f32| [v[0], v[1], zz + f * d];
            f4(m, [e(p, d), e(r, d), e(rr, d), e(pp, d)], n, [c; 4]);
            let inn = norm([-(p[0] + r[0]) * 0.5, sp - (p[1] + r[1]) * 0.5 - 0.5, f * 0.5]);
            f4(m, [e(p, 0.), e(r, 0.), e(r, d), e(p, d)], inn, [mul(c, 0.6); 4]);
            if o + 1 == orders { f4(m, [e(pp, 0.), e(rr, 0.), e(rr, d), e(pp, d)], mul(inn, -1.0), [mul(c, 0.9); 4]); }
        }
        for e in [-1.0f32, 1.0] { let x = e * (r0 + w * 0.5); m.mat = ROCK; stone_box(m, [x, -2.0, zz + f * (d * 0.5)], 0.0, [w * 0.92, sp + 1.75, d + 0.02], mul(s, 0.92)); stone_box(m, [x, sp - 0.3, zz + f * (d * 0.5)], 0.0, [w * 1.15, 0.42, d + 0.14], mul(s, 1.08)); }
    }
    m.mat = was;
}
/// Wall across the road with a pointed passage of half width `a`, springing at `sp`, in `z0..z1`; the arch steps back in
/// `orders` rings of voussoirs. `half` its half width, `top` its height.
pub fn portal(m: &mut Mesh, half: f32, top: f32, a: f32, sp: f32, rise: f32, z: (f32, f32), orders: usize, lod: u8, seed: u32) {
    let was = m.mat;
    let s = castle_stone();
    let orders = if lod > 1 { 0 } else { orders };
    let k = if lod == 0 { 14 } else { 6 };
    let g = |r: f32, q: usize| { let x = q as f32 / k as f32 * 2.0 - 1.0; [x * r, sp + (rise + (r - a) * 1.2) * kit::ogive(x)] };
    m.mat = STONES;
    for (zz, f) in [(z.1, 1.0f32), (z.0, -1.0)] {
        let n = [0., 0., f];
        for e in [-1.0f32, 1.0] { f4(m, [[e * a, -8., zz], [e * half, -8., zz], [e * half, top, zz], [e * a, top, zz]], n, [mul(s, 0.75), mul(s, 0.75), s, s]); }
        for q in 0..k { let (p, r) = (g(a, q), g(a, q + 1)); f4(m, [[p[0], p[1], zz], [r[0], r[1], zz], [r[0], top, zz], [p[0], top, zz]], n, [mul(s, 0.95), mul(s, 0.95), s, s]); }
        archivolt(m, a, sp, rise, kit::ogive, zz, f, orders, lod, seed);
        m.mat = STONES;
    }
    for e in [-1.0f32, 1.0] {
        f4(m, [[e * a, -2., z.0], [e * a, -2., z.1], [e * a, sp, z.1], [e * a, sp, z.0]], [-e, 0., 0.], [mul(s, 0.62), mul(s, 0.62), mul(s, 0.8), mul(s, 0.8)]);
        f4(m, [[e * half, -8., z.0], [e * half, -8., z.1], [e * half, top, z.1], [e * half, top, z.0]], [e, 0., 0.], [mul(s, 0.8), mul(s, 0.8), s, s]);
    }
    for q in 0..k { let (p, r) = (g(a, q), g(a, q + 1)); f4(m, [[p[0], p[1], z.0], [r[0], r[1], z.0], [r[0], r[1], z.1], [p[0], p[1], z.1]], norm([-(p[0] + r[0]), -2.0, 0.]), [mul(s, 0.6); 4]); }
    f4(m, [[-half, top, z.0], [half, top, z.0], [half, top, z.1], [-half, top, z.1]], UP, [mul(s, 1.05); 4]);
    m.mat = was;
}

// ------------------------------------------------------------------ the castle

/// Front (+Z) looks down the avenue; y = 0 is the street at its foot.
/// Masses as cylinders for whoever flies: x, z, radius, foot, eave, top.
pub const HULL: [(f32, f32, f32, f32, f32, f32); 8] = [(0., 0., 88., -30., 28., 29.), (-6., -14., 27., 0., 112., 134.), (-6., -14., 17., 90., 222., 330.), (34., -34., 13., 0., 158., 214.), (-48., -26., 12., 0., 122., 168.), (24., 34., 20., 0., 66., 98.), (24., 6., 20., 0., 66., 98.), (-34., 24., 24., 0., 58., 86.)];
/// Square to the avenue.
pub const CASTLE_YAW: f32 = 1.1096;
pub const CASTLE_K: f32 = 1.15;
pub fn castle(far: u8) -> Mesh {
    let mut m = Mesh::default();
    // seen from the street: the gate and the outer wall whole, everything above it one level plainer
    let lod = if far == 0 { 0 } else { 2 };
    let high = if far == 0 { 1 } else { 2 };
    let s = castle_stone();
    const D: f32 = 26.0;
    // ---- bastion: battered drum of sixteen faces, stepped buttresses and blind arches, crenellated
    let r = 82.0;
    let n = 24;
    let p = |k: usize, r: f32, y: f32| { let a = (k as f32 + 0.5) / n as f32 * TAU; [a.sin() * r, y, a.cos() * r] };
    for k in 0..n {
        let a = (k as f32 + 1.0) / n as f32 * TAU;
        let d = [a.sin(), 0., a.cos()];
        m.mat = STONES;
        let (b, c) = (mul(s, 0.70), mul(s, 0.92));
        f4(&mut m, [p(k, r + 6.0, -30.), p(k + 1, r + 6.0, -30.), p(k + 1, r + 1.5, 9.), p(k, r + 1.5, 9.)], norm(add(d, [0., 0.12, 0.])), [b, b, c, c]);
        f4(&mut m, [p(k, r + 1.0, 9.), p(k + 1, r + 1.0, 9.), p(k + 1, r, D), p(k, r, D)], d, [c, c, s, s]);
        f4(&mut m, [p(k, r + 1.0, D), p(k + 1, r + 1.0, D), p(k + 1, r - 6.0, D), p(k, r - 6.0, D)], UP, [mul(s, 0.95); 4]);
        f4(&mut m, [p(k, r - 6.0, D), p(k + 1, r - 6.0, D), [0., D, 0.], [0., D, 0.]], UP, [mul(s, 0.8); 4]);
        let w = { let q = sub(p(k, r, 0.), p(k + 1, r, 0.)); dot(q, q).sqrt() };
        let u = [a.cos(), 0., -a.sin()];
        let o = mul(d, r * (PI / n as f32).cos());
        m.mat = ROCK;
        stone_box(&mut m, add(o, add(mul(d, 0.8), [0., 8.6, 0.])), a, [w + 0.3, 0.9, 2.4], mul(s, 1.05));
        // parapet on corbels
        if lod == 0 { for j in 0..7 { let x = (j as f32 + 0.5) / 7.0 - 0.5; stone_box(&mut m, add(o, add(mul(u, x * w), add(mul(d, 0.6), [0., D - 1.5, 0.]))), a, [0.85, 1.6, 1.4], mul(s, 0.9)); } }
        stone_box(&mut m, add(o, add(mul(d, 0.95), [0., D + 0.05, 0.])), a, [w + 0.6, 1.5, 0.8], s);
        let q = add(o, add(mul(d, 0.95), [0., D + 1.5, 0.]));
        merlons(&mut m, sub(q, mul(u, w * 0.5)), add(q, mul(u, w * 0.5)), 0.8, if lod == 0 { 1.9 } else { 7.0 }, s);
        if k + 1 == n { continue; }
        // two blind arches to a face
        for e in [-0.25f32, 0.25] { if lod == 0 { lancet(&mut m, add(o, add(mul(u, e * w), add(mul(d, 0.65), [0., 11.5, 0.]))), u, 2.6, 9.5, lod); } }
        kit::buttress(&mut m, add(p(k, r + 1.0, 0.), [0., -4., 0.]), { let a = (k as f32 + 0.5) / n as f32 * TAU; [a.sin(), 0., a.cos()] }, 3.2, 6.5, D + 2.0, s, lod.min(1));
    }
    // towers of the outer wall, no two alike
    for (k, (a, r1, h, hat)) in [(0.62f32, 6.4f32, 46.0f32, 26.0f32), (1.32, 5.0, 38.0, 20.0), (2.05, 7.2, 52.0, 0.0), (2.75, 5.0, 36.0, 21.0), (3.5, 6.2, 44.0, 25.0), (4.25, 5.2, 40.0, 0.0), (4.95, 6.6, 50.0, 27.0), (5.66, 5.0, 37.0, 19.0)].into_iter().enumerate() {
        tower(&mut m, [a.sin() * r, 0., a.cos() * r], Tower { r: r1, y0: 0.0, y1: h, hat, crown: k % 2 == 0, rows: 3, lights: 4, turn: a }, high, k as u32);
    }
    // ---- gate: deep portal between two drums
    let mut g = Mesh::default();
    portal(&mut g, 9.0, 34.0, 3.6, 7.0, 5.6, (-4.0, 4.0), 4, lod, 5);
    g.mat = PLANKS;
    f4(&mut g, [[-3.6, -1., 2.2], [3.6, -1., 2.2], [3.6, 13., 2.2], [-3.6, 13., 2.2]], [0., 0., 1.], [mul(kit::wood(), 0.55); 4]);
    if lod == 0 { for k in 0..6 { g.with(PLAIN).cube([0., 1.0 + 1.9 * k as f32, 2.3], [7.2, 0.28, 0.16], kit::iron()); } g.cube([0., -1.0, 2.35], [0.22, 14.0, 0.2], mul(kit::iron(), 0.8)); }
    for x in [-4.2f32, 0.0, 4.2] { lancet(&mut g, [x, 17.5, 4.05], [1., 0., 0.], if x == 0.0 { 3.0 } else { 1.8 }, if x == 0.0 { 11.0 } else { 8.5 }, lod); }
    g.mat = STONES;
    for f in [4.2f32, -4.2] { merlons(&mut g, [-8., 34., f], [8., 34., f], 0.8, 1.5, s); }
    m.add(&g, Xf::at([0., 0., r + 2.0]));
    for x in [-1.0f32, 1.0] { tower(&mut m, [x * 12.5, 0., r + 3.0], Tower { r: 6.6, y0: 0., y1: 42.0, hat: 27.0, crown: true, rows: 3, lights: 4, turn: 0.0 }, lod, 11); }
    // ---- great chapel, on the right, its front over the gate
    let chapel = Bays { n: 7, sill: 0.20, tall: 0.62, wide: 0.42, upper: false, butt: 3.2, pins: true };
    let face1 = Bays { n: 1, sill: 0.30, tall: 0.66, wide: 0.42, upper: false, butt: 3.0, pins: false };
    let c = [24.0, D, 16.0];
    mass(&mut m, c, 12.5, 31.0, 40.0, face1, chapel, high);
    hall_roof(&mut m, Xf::at([c[0], 0., c[2]]), 12.8, 31.6, D + 40.0, 31.0, high);
    for x in [-1.0f32, 1.0] { tower(&mut m, [c[0] + x * 13.0, 0., c[2] + 31.0], Tower { r: 3.1, y0: D - 4.0, y1: D + 50.0, hat: 21.0, crown: false, rows: 5, lights: 4, turn: 0.0 }, high, 21); }
    for k in 1..7 { let z = c[2] + 31.0 - 62.0 / 7.0 * k as f32; let q = [c[0] + 24.0, D, z]; m.mat = STONES; stone_box(&mut m, add(q, [0., -3., 0.]), 0.0, [2.4, 25.0, 3.4], s); pinnacle(&mut m, add(q, [0., 22., 0.]), 2.0, 13.0, high); flyer(&mut m, [c[0] + 12.4, D + 34.0, z], [q[0] - 0.6, D + 22.0, z], 1.5, 1.2, 6.0, false, high); }
    lancet(&mut m, [c[0], D + 45.0, c[2] + 31.2], [1., 0., 0.], 3.4, 13.0, high);
    // ---- palace on the left, across the hill, with dormers
    let pal = Bays { n: 6, sill: 0.16, tall: 0.34, wide: 0.42, upper: true, butt: 2.2, pins: true };
    let end = Bays { n: 3, ..pal };
    let c = [-35.0, D, 24.0];
    mass(&mut m, c, 24.0, 10.5, 32.0, pal, end, high);
    hall_roof(&mut m, Xf::yaw([c[0], 0., c[2]], PI * 0.5, [1.; 3]), 11.0, 24.6, D + 32.0, 25.0, high);
    for k in 0..4 { for f in [1.0f32, -1.0] { let mut q = Mesh::default(); lucarne(&mut q, [0., 0., f], 7.2, D + 38.0, 3.2, high); m.add(&q, Xf::at([c[0] - 16.0 + 10.6 * k as f32, 0., c[2]])); } }
    tower(&mut m, [c[0] - 24.0, 0., c[2] + 10.5], Tower { r: 4.2, y0: 0.0, y1: D + 44.0, hat: 24.0, crown: true, rows: 5, lights: 4, turn: 0.3 }, high, 23);
    // lower wing behind
    mass(&mut m, [2.0, D, -52.0], 20.0, 11.0, 26.0, Bays { n: 5, ..pal }, end, high);
    hall_roof(&mut m, Xf::yaw([2.0, 0., -52.0], PI * 0.5, [1.; 3]), 11.4, 20.6, D + 26.0, 23.0, high);
    // ---- keep
    let k0 = [-6.0f32, -14.0f32];
    let kb = Bays { n: 3, sill: 0.42, tall: 0.40, wide: 0.36, upper: true, butt: 3.6, pins: false };
    mass(&mut m, [k0[0], D, k0[1]], 19.0, 19.0, 82.0, kb, kb, high);
    let y = D + 82.0;
    m.mat = STONES;
    stone_box(&mut m, [k0[0], y - 0.2, k0[1]], 0.0, [40.6, 2.0, 40.6], s);
    for a in 0..4 { let (sn, cs) = (a as f32 * PI * 0.5).sin_cos(); let q = |x: f32| [k0[0] + sn * 19.9 + cs * x, y + 1.8, k0[1] + cs * 19.9 - sn * x]; m.mat = STONES; merlons(&mut m, q(-20.), q(20.), 0.9, if high < 2 { 2.4 } else { 6.0 }, s); if high < 2 { m.mat = ROCK; for j in 0..14 { let x = -18.5 + 37.0 * j as f32 / 13.0; let p = q(x); stone_box(&mut m, [p[0] - sn * 0.5, y - 2.2, p[2] - cs * 0.5], a as f32 * PI * 0.5, [1.1, 2.2, 1.6], mul(s, 0.88)); } } }
    for (k, (x, z)) in [(-1.0f32, 1.0f32), (1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)].into_iter().enumerate() {
        tower(&mut m, [k0[0] + x * 19.0, 0., k0[1] + z * 19.0], Tower { r: 4.3, y0: 0.0, y1: y + [16.0, 9.0, 13.0, 20.0][k], hat: [27.0, 22.0, 24.0, 29.0][k], crown: true, rows: 7, lights: 3, turn: 0.4 }, high, 31 + k as u32);
    }
    // ---- the great tower: shaft, gallery, lantern stage among pinnacles, spire
    let (x, z) = (k0[0], k0[1]);
    tower(&mut m, [x, 0., z], Tower { r: 12.6, y0: y, y1: 204.0, hat: 0.0, crown: true, rows: 4, lights: 8, turn: 0.0 }, high, 41);
    for k in 0..8 {
        let a = (k as f32 + 0.5) * PI / 4.0;
        if k % 2 == 0 { tower(&mut m, [x + a.sin() * 13.4, 0., z + a.cos() * 13.4], Tower { r: 2.5, y0: 158.0, y1: 216.0 + 4.0 * (k % 3) as f32, hat: 24.0, crown: false, rows: 4, lights: 3, turn: a }, high, 43); }
        else { pinnacle(&mut m, [x + a.sin() * 13.6, 206.0, z + a.cos() * 13.6], 2.0, 19.0, high); flyer(&mut m, [x + a.sin() * 8.0, 226.0, z + a.cos() * 8.0], [x + a.sin() * 13.2, 216.0, z + a.cos() * 13.2], 1.1, 1.0, 3.0, false, high); }
    }
    tower(&mut m, [x, 0., z], Tower { r: 8.2, y0: 208.0, y1: 238.0, hat: 92.0, crown: false, rows: 1, lights: 8, turn: 0.0 }, high, 45);
    // ---- the two lesser towers, and slim ones that fill the gaps between
    tower(&mut m, [34., 0., -34.], Tower { r: 9.4, y0: 0., y1: 152.0, hat: 50.0, crown: true, rows: 7, lights: 4, turn: 0.2 }, high, 51);
    tower(&mut m, [34. + 9.0, 0., -34. + 5.0], Tower { r: 3.2, y0: 60., y1: 124.0, hat: 24.0, crown: false, rows: 5, lights: 3, turn: 0.2 }, high, 52);
    tower(&mut m, [-48., 0., -26.], Tower { r: 8.2, y0: 0., y1: 116.0, hat: 42.0, crown: true, rows: 6, lights: 4, turn: 0.5 }, high, 53);
    tower(&mut m, [-55., 0., -20.], Tower { r: 2.8, y0: 40., y1: 94.0, hat: 20.0, crown: false, rows: 4, lights: 3, turn: 0.5 }, high, 54);
    for (k, (x, z, r, h, hat)) in [(56.0f32, 2.0f32, 5.2f32, 74.0f32, 28.0f32), (-22.0, -56.0, 5.6, 86.0, 31.0), (52.0, -56.0, 4.6, 64.0, 24.0), (-64.0, 8.0, 5.0, 66.0, 25.0)].into_iter().enumerate() { tower(&mut m, [x, 0., z], Tower { r, y0: 0., y1: h, hat, crown: k % 2 == 0, rows: 5, lights: 4, turn: k as f32 }, high, 61 + k as u32); }
    // ---- bridges in the air
    flyer(&mut m, [27.0, 98.0, -29.5], [13.0, 98.0, -22.0], 3.6, 1.6, 7.0, true, high);
    flyer(&mut m, [-40.5, 92.0, -23.0], [-25.0, 92.0, -18.0], 3.4, 1.6, 7.0, true, high);
    flyer(&mut m, [38.0, 58.0, -26.0], [30.0, 58.0, -14.0], 3.0, 1.5, 6.0, true, high);
    // banners, faded teal, on the gate and the keep
    for (q, w, h) in [([-12.5f32, 36.0, r + 10.2], 3.2f32, 16.0f32), ([12.5, 36.0, r + 10.2], 3.2, 16.0), ([k0[0], y - 6.0, k0[1] + 19.6], 5.0, 24.0)] { banner(&mut m, q, [1., 0., 0.], w, h); }
    m
}
/// Long cloth with a forked hem and a worn star. Hangs from `a`, its middle.
fn banner(m: &mut Mesh, a: V3, u: V3, w: f32, h: f32) {
    let was = m.mat;
    let n = cross(u, UP);
    let c = hex(0x2f5660);
    m.mat = CLOTH;
    let at = |x: f32, y: f32| add(add(a, mul(u, x * w * 0.5)), add([0., -y * h - 0.12 * h * y * if x.abs() > 0.9 { 1.0 } else { 0.0 }, 0.], mul(n, 0.12 + 0.05 * w * (y * 5.0 + x * 2.0).sin() * y)));
    for f in [1.0f32, -1.0] { kit::skin(m, 4, 6, |x, y| [x * w / 2.0, y * h / 2.0], mul(n, f), |_, y| mul(c, (1.0 - 0.25 * y) * if f < 0.0 { 0.7 } else { 1.0 }), |x, y| add(at(x * 2.0 - 1.0, y), mul(n, 0.01 * f))); }
    m.mat = PLAIN;
    let o = add(a, add([0., -h * 0.36, 0.], mul(n, 0.12 + 0.07 * w)));
    for q in [0.0f32, PI * 0.25] { for k in 0..4 { let b = q + k as f32 * PI * 0.5; let p = |b: f32, r: f32| add(o, add(mul(u, b.sin() * r * w), [0., b.cos() * r * w, 0.])); let i = m.v(p(b, 0.30), n, [0.; 2], G0, hex(0xb59a5c)); m.v(p(b + 0.5, 0.10), n, [0.; 2], G0, hex(0x9a8450)); m.v(p(b - 0.5, 0.10), n, [0.; 2], G0, hex(0x9a8450)); m.v(o, n, [0.; 2], G0, hex(0xa89058)); face(m, i, i + 1, i + 3); face(m, i, i + 3, i + 2); } }
    m.with(BEAM);
    kit::beam(m, add(at(-1.15, 0.0), [0., 0.05, 0.]), add(at(1.15, 0.0), [0., 0.05, 0.]), n, 0.10 * w.min(3.0), 0.14, kit::timber(), 1, 1);
    m.mat = was;
}

// ------------------------------------------------------------------ gate and bridge

/// Lantern on a wrought bracket; `n` away from the wall.
fn wall_lamp(m: &mut Mesh, p: V3, n: V3, k: f32) {
    let was = m.mat;
    let e = add(p, mul(n, 0.85 * k));
    m.with(PLAIN).tube(&[(p, 0.04 * k), (add(lerp(p, e, 0.5), [0., 0.22 * k, 0.]), 0.035 * k), (e, 0.03 * k)], 5, kit::iron(), 0., 1);
    let mut q = Mesh::default();
    crate::town::lantern_box(&mut q, [0.; 3]);
    m.add(&q, Xf::at(add(e, [0., -0.62 * k, 0.])).scaled(k * 1.2));
    m.mat = was;
}
/// City gate. Road along Z, +Z towards the bridge, opening 9.2 m. A stone passage with a timbered house on its back,
/// between two towers of different age.
pub fn gatehouse() -> crate::places::Piece {
    let mut p = crate::places::Piece::default();
    let m = &mut p.mesh;
    let s = castle_stone();
    portal(m, 7.0, 13.0, 4.6, 4.0, 4.9, (-3.2, 3.2), 3, 0, 9);
    for f in [1.0f32, -1.0] {
        let z = f * 3.2;
        let n = [0., 0., f];
        let u = [f, 0., 0.];
        m.mat = ROCK;
        stone_box(m, [0., 10.6, z + f * 0.1], 0.0, [10.4, 0.4, 0.5], mul(s, 1.06));
        for k in 0..8 { let x = -4.7 + 9.4 * k as f32 / 7.0; kit::corbel(m, [x, 13.0, z], n, 0.5, 0.75, 1.5, ROCK, s); }
        // the house above: plaster and oak, thrown out over the arch
        let o = 3.95;
        m.mat = PLASTER;
        kit::panel(m, [-f * 5.4, 13.0, f * o], u, 10.8, 3.0, kit::plaster(), 0.0, 0.3, 0);
        let wins = [2.0f32, 5.4, 8.8];
        kit::framing(m, [-f * 5.4, 13.0, f * o], u, 10.8, 3.0, &wins, 1.1, 2, 0, 71);
        for w in wins { kit::window(m, add([-f * 5.4, 14.0, f * o], mul(u, w)), u, 1.1, 1.3, 0.0, false, 0, 73); }
        f4(m, [[-5.4, 13.0, 0.], [5.4, 13.0, 0.], [5.4, 13.0, f * o], [-5.4, 13.0, f * o]], [0., -1., 0.], [mul(kit::wood(), 0.4); 4]);
        // worn star over the keystone
        for q in 0..8 { let a = q as f32 * PI / 4.0; let r = |b: f32, r: f32| [b.sin() * r, 11.8 + b.cos() * r, z + f * 0.16]; let i = m.v(r(a, 0.85), n, [0.; 2], G0, mul(s, 1.12)); m.v(r(a + 0.39, 0.34), n, [0.; 2], G0, s); m.v(r(a - 0.39, 0.34), n, [0.; 2], G0, s); m.v(r(a, 0.0), n, [0.; 2], G0, mul(s, 0.8)); face(m, i, i + 1, i + 3); face(m, i, i + 3, i + 2); }
        for x in [-1.0f32, 1.0] { wall_lamp(m, [x * 5.9, 4.6, z], n, 1.3); }
    }
    let mut r = Mesh::default();
    hall_roof(&mut r, Xf::yaw([0.; 3], PI * 0.5, [1.; 3]), 4.3, 5.6, 16.0, 6.2, 0);
    for f in [1.0f32, -1.0] { for x in [-2.6f32, 2.6] { let mut q = Mesh::default(); lucarne(&mut q, [0., 0., f], 3.0, 17.4, 1.3, 1); r.add(&q, Xf::at([x, 0., 0.])); } }
    m.add(&r, Xf::at([0.; 3]));
    kit::chimney(m, 3.9, 0.6, 18.0, 24.0, 1.1, BRICK, hex(0xa86a55), 0, 5);
    // portcullis drawn up into its slot
    m.mat = PLAIN;
    let i = kit::iron();
    for k in 0..12 { let x = -4.2 + 8.4 * k as f32 / 11.0; let y = 6.3 + 0.25 * (k % 2) as f32; m.cube([x, y, 1.6], [0.13, 5.5, 0.13], i); }
    for y in [7.0f32, 7.9, 8.8] { m.cube([0., y, 1.6], [9.0, 0.12, 0.10], mul(i, 0.85)); }
    tower(m, [-8.7, 0., 0.], Tower { r: 3.7, y0: 0.0, y1: 25.0, hat: 17.0, crown: true, rows: 4, lights: 4, turn: 0.0 }, 0, 3);
    tower(m, [8.7, 0., 0.], Tower { r: 3.7, y0: 0.0, y1: 18.5, hat: 12.5, crown: true, rows: 3, lights: 4, turn: 0.0 }, 0, 4);
    for x in [-8.7f32, 8.7] { banner(m, [x, 13.6, 4.75], [1., 0., 0.], 1.7, 7.5); }
    for s in [-1.0f32, 1.0] { p.boxes.push(Bx::span([s * 4.6, -6., -3.7], [s * 12.6, 24., 3.7])); }
    p.boxes.push(Bx::span([-7., 9.0, -3.3], [7., 16., 3.3]));
    p
}
/// The long bridge, +Z from 0 to `len`, roadway at y = 0, parapets inside +-5.6. Pointed arches on stepped piers.
pub fn bridge(len: f32, depth: f32) -> Mesh {
    let mut m = Mesh::default();
    let s = castle_stone();
    let c = |f: f32| [s[0] * f, s[1] * mix(1.0, f, 0.9), s[2] * mix(1.0, f, 0.7)];
    let n = (len / 46.0).round() as usize;
    let sp = len / n as f32;
    m.mat = STONES;
    f4(&mut m, [[-5.5, 0., 0.], [5.5, 0., 0.], [5.5, 0., len], [-5.5, 0., len]], UP, [c(0.82); 4]);
    for e in [-1.0f32, 1.0] {
        let out = [e, 0., 0.];
        // parapet: inner and outer face, coping, posts
        f4(&mut m, [[e * 4.8, 0., 0.], [e * 4.8, 0., len], [e * 4.8, 1.3, len], [e * 4.8, 1.3, 0.]], mul(out, -1.0), [c(0.8), c(0.8), c(1.0), c(1.0)]);
        f4(&mut m, [[e * 5.6, -1.6, 0.], [e * 5.6, -1.6, len], [e * 5.6, 1.3, len], [e * 5.6, 1.3, 0.]], out, [c(0.9), c(0.9), c(1.0), c(1.0)]);
        m.mat = ROCK;
        stone_box(&mut m, [e * 5.2, 1.3, len * 0.5], 0.0, [1.05, 0.22, len], c(1.08));
        stone_box(&mut m, [e * 5.55, -1.75, len * 0.5], 0.0, [0.7, 0.35, len], c(1.05));
        for k in 0..(len / 2.6) as usize { stone_box(&mut m, [e * 5.1, -2.7, 1.3 + 2.6 * k as f32], 0.0, [1.1, 1.0, 0.8], c(0.86)); }
        for k in 1..n * 4 { if k % 8 == 0 { continue; } let z = sp * k as f32 / 4.0; stone_box(&mut m, [e * 5.25, -1.4, z], 0.0, [1.15, 3.2, 1.2], c(1.0)); stone_box(&mut m, [e * 5.25, 1.8, z], 0.0, [1.35, 0.25, 1.4], c(1.1)); if k % 4 == 2 { let mut q = Mesh::default(); wall_lamp(&mut q, [0.; 3], [-e, 0., 0.], 1.1); m.with(PLAIN).tube(&[([e * 5.25, 2.0, z], 0.09), ([e * 5.25, 4.3, z], 0.05)], 6, kit::iron(), 0., 1); m.add(&q, Xf::at([e * 5.25, 4.1, z])); m.mat = ROCK; } }
        m.mat = STONES;
    }
    let half = sp * 0.5 - 3.3;
    let rise = half * 1.15;
    for k in 0..=n {
        let z = k as f32 * sp;
        // pier in three stages, each with a shed course; pointed cutwaters below
        let mut y = -3.0;
        for (i, (wx, wz, h)) in [(8.8f32, 6.2f32, 24.0f32), (10.2, 7.4, 34.0), (11.8, 9.0, depth)].into_iter().enumerate() {
            m.mat = STONES;
            let y1 = (y - h).max(-depth);
            stone_box(&mut m, [0., y1, z], 0.0, [wx, y - y1, wz], c(0.95));
            for e in [-1.0f32, 1.0] { let w = wx * 0.5; for f in [-1.0f32, 1.0] { f4(&mut m, [[e * w, y1, z + f * wz * 0.36], [e * (w + 2.0 + i as f32 * 0.7), y1, z], [e * (w + 2.0 + i as f32 * 0.7), y - 1.5, z], [e * w, y - 1.5, z + f * wz * 0.36]], norm([e, 0., f * 0.9]), [c(0.8), c(0.86), c(1.02), c(0.95)]); let i2 = m.v([e * w, y - 1.5, z + f * wz * 0.36], [e * 0.6, 0.8, 0.], [0.; 2], G0, c(1.08)); m.v([e * (w + 2.0 + i as f32 * 0.7), y - 1.5, z], [e * 0.6, 0.8, 0.], [0.; 2], G0, c(1.1)); m.v([e * w, y + 1.2, z], [e * 0.6, 0.8, 0.], [0.; 2], G0, c(1.08)); face(&mut m, i2, i2 + 1, i2 + 2); } }
            m.mat = ROCK;
            if i > 0 { stone_box(&mut m, [0., y - 0.6, z], 0.0, [wx + 0.7, 0.9, wz + 0.7], c(1.08)); }
            y = y1;
            if y <= -depth { break; }
        }
        if k % 2 == 0 && k > 0 && k < n {
            for e in [-1.0f32, 1.0] {
                // look-out hung on the pier
                let mut q = Mesh::default();
                kit::round(&mut q, &[(0.2, -11.0, c(0.6)), (1.5, -6.0, c(0.75)), (2.25, -2.0, c(0.9)), (2.35, -1.2, c(1.05)), (2.05, -0.9, c(1.0)), (2.0, 5.6, c(1.0)), (2.35, 6.2, c(0.85)), (2.4, 6.6, c(1.05))], 16, RUBBLE, STONE_M, 1);
                spire(&mut q, 6.6, 2.65, 7.5, 16, 0);
                for a in 0..3 { let a = (a as f32 - 1.0) * 1.2 + e * PI * 0.5; lancet(&mut q, [a.sin() * 2.0, 1.7, a.cos() * 2.0], [a.cos(), 0., -a.sin()], 0.6, 2.2, 1); }
                lancet(&mut q, [-e * 1.98, 0.0, 0.], [0., 0., e], 1.1, 3.0, 1);
                m.add(&q, Xf::at([e * 5.9, 0., z]));
            }
        }
        if k == n { continue; }
        let mid = z + sp * 0.5;
        let g = |q: usize, of: usize| { let t = q as f32 / of as f32 * 2.0 - 1.0; [mid + t * half, -3.6 - rise * (1.0 - kit::ogive(t))] };
        for q in 0..12 {
            let (a, b) = (g(q, 12), g(q + 1, 12));
            m.mat = STONES;
            for e in [4.4f32, -4.4] { f4(&mut m, [[e, a[1], a[0]], [e, b[1], b[0]], [e, -2.9, b[0]], [e, -2.9, a[0]]], [e.signum(), 0., 0.], [c(0.92), c(0.92), c(0.8), c(0.8)]); }
            f4(&mut m, [[-4.4, a[1], a[0]], [-4.4, b[1], b[0]], [4.4, b[1], b[0]], [4.4, a[1], a[0]]], norm([0., -1., mid - a[0]]), [c(0.55); 4]);
        }
        // voussoirs, a little proud
        m.mat = ROCK;
        for q in 0..26 {
            let (a, b) = (g(q, 26), g(q + 1, 26));
            let col = c(0.94 + 0.2 * hashf(q as i32, k as i32, 417));
            let o = norm([0., a[1] + b[1] - 2.0 * (-3.6 - rise * 1.6), (a[0] + b[0]) - 2.0 * mid]);
            let t = if q == 12 || q == 13 { 1.7 } else { 1.25 };
            for e in [4.62f32, -4.62] { f4(&mut m, [[e, a[1], a[0] + 0.04], [e, b[1], b[0] - 0.04], [e, b[1] + o[1] * t, b[0] + o[2] * t - 0.04], [e, a[1] + o[1] * t, a[0] + o[2] * t + 0.04]], [e.signum(), 0., 0.], [col; 4]); }
            f4(&mut m, [[-4.62, a[1], a[0]], [-4.62, b[1], b[0]], [-4.3, b[1] - 0.02, b[0]], [-4.3, a[1] - 0.02, a[0]]], [0., -1., 0.], [c(0.5); 4]);
        }
    }
    m
}

// ------------------------------------------------------------------ walls of the city

/// Eight metres of retaining wall. y = 0 is the upper level: a paved strip 5 m deep behind the face (+Z), parapet on
/// the edge, blind arches below that sink into the lower ground.
pub const STEP_WALL: (f32, f32) = (8.0, 5.0);
/// How far down its stairs lead.
const STAIR: f32 = 6.2;
pub fn terrace_wall(kind: u8, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let s = mul(stone(), 1.04);
    let (l, d) = STEP_WALL;
    m.mat = STONES;
    let x = l * 0.5;
    let z = 0.9;
    if lod < 2 {
        // two arches of 2.6 m between piers
        for e in [-2.0f32, 2.0] {
            let (a, sp, rise) = (1.3f32, -3.2f32, 1.7f32);
            let k = if lod == 0 { 8 } else { 4 };
            let g = |q: usize| { let t = q as f32 / k as f32 * 2.0 - 1.0; [e + t * a, sp + rise * kit::ogive(t)] };
            let n = [0., 0., 1.0f32];
            m.mat = STONES;
            for q in 0..k { let (p, r) = (g(q), g(q + 1)); f4(&mut m, [[p[0], p[1], z], [r[0], r[1], z], [r[0], 0., z], [p[0], 0., z]], n, [s, s, mul(s, 0.9), mul(s, 0.9)]); f4(&mut m, [[p[0], p[1], z], [r[0], r[1], z], [r[0], r[1], z - 0.7], [p[0], p[1], z - 0.7]], norm([e - p[0], -1.0, 0.2]), [mul(s, 0.55); 4]); }
            for f in [-1.0f32, 1.0] {
                f4(&mut m, [[e + f * a, -10., z], [e + f * 2.0, -10., z], [e + f * 2.0, 0., z], [e + f * a, 0., z]], n, [mul(s, 0.8), mul(s, 0.8), s, s]);
                f4(&mut m, [[e + f * a, -10., z - 0.7], [e + f * a, -10., z], [e + f * a, sp, z], [e + f * a, sp, z - 0.7]], [-f, 0., 0.1], [mul(s, 0.6); 4]);
            }
            f4(&mut m, [[e - a, -10., z - 0.7], [e + a, -10., z - 0.7], [e + a, sp + rise, z - 0.7], [e - a, sp + rise, z - 0.7]], n, [mul(s, 0.58), mul(s, 0.58), mul(s, 0.45), mul(s, 0.45)]);
            if lod == 0 {
                m.mat = ROCK;
                for q in 0..9 { let (t0, t1) = (q as f32 / 9.0, (q + 1) as f32 / 9.0); let p = |t: f32| [e + (t * 2.0 - 1.0) * (a + 0.17), sp + (rise + 0.2) * kit::ogive(t * 2.0 - 1.0), z]; let (p, r) = (p(t0), p(t1)); let dd = norm(sub(r, p)); let ln = { let q = sub(r, p); dot(q, q).sqrt() }; let up = cross([0., 0., 1.], dd); kit::block(&mut m, Xf { x: dd, y: up, z: [0., 0., 1.], o: sub(lerp(p, r, 0.5), mul(up, 0.2)) }, [ln - 0.02, 0.4, 0.22], 0.04, 0.01, mul(s, 0.92 + 0.2 * hashf(q, e as i32, 416)), 1, q as u32); }
            }
        }
        m.mat = STONES;
        kit::buttress(&mut m, [-x, -10., z - 0.1], [0., 0., 1.], 0.9, 1.0, 9.7, s, lod);
    } else {
        f4(&mut m, [[-x, -10., z], [x, -10., z], [x, 0., z], [-x, 0., z]], [0., 0., 1.], [mul(s, 0.7), mul(s, 0.7), mul(s, 0.9), mul(s, 0.9)]);
    }
    // stairs down along the face, two paces wide, on their own solid flank
    if kind == 2 {
        m.mat = ROCK;
        let k = [28usize, 14, 7][lod as usize];
        for q in 0..k { let (w, y) = (l / k as f32, -STAIR * (q as f32 + 1.0) / k as f32); stone_box(&mut m, [x - w * (q as f32 + 0.5), -10.0, z + 0.85], 0.0, [w, y + 10.0, 1.7], mul(s, 0.92 + 0.1 * hashf(q as i32, 2, 424))); }
        if lod < 2 { flyer(&mut m, [x - 1.0, 0.35, z + 1.62], [-x, -STAIR + 1.0, z + 1.62], 0.26, 1.2, 0.0, false, 1); stone_box(&mut m, [-x + 0.15, -10.0, z + 1.62], 0.0, [0.5, 11.4 - STAIR, 0.5], mul(s, 1.05)); }
    }
    // ends, paving, parapet with coping
    for e in [-1.0f32, 1.0] { f4(&mut m, [[e * x, -10., z - d], [e * x, -10., z], [e * x, 0., z], [e * x, 0., z - d]], [e, 0., 0.], [mul(s, 0.75), mul(s, 0.75), s, s]); }
    f4(&mut m, [[-x, 0., z - d], [x, 0., z - d], [x, 0., z], [-x, 0., z]], UP, [mul(s, 0.84); 4]);
    m.mat = ROCK;
    if lod < 2 {
        stone_box(&mut m, [0., -0.35, z - 0.15], 0.0, [l, 0.35, 0.7], mul(s, 1.02));
        // a gap where the stairs begin
        let (l, c) = if kind == 2 { (l - 1.5, -0.75) } else { (l, 0.0) };
        stone_box(&mut m, [c, 0., z - 0.2], 0.0, [l, 0.78, 0.36], mul(s, 0.96));
        stone_box(&mut m, [c, 0.78, z - 0.2], 0.0, [l, 0.16, 0.52], mul(s, 1.08));
    } else { stone_box(&mut m, [0., 0., z - 0.2], 0.0, [l, 0.9, 0.45], mul(s, 1.05)); }
    if kind == 1 && lod < 2 {
        let n = [90, 26][lod as usize];
        kit::creeper(&mut m, &[[-3.2, 0.9, z + 0.05], [-2.0, -0.6, z + 0.1], [-2.6, -2.8, z + 0.1], [-1.9, -5.0, z + 0.1]], [0., 0., 1.], 1.5, n, 7);
        kit::creeper(&mut m, &[[1.6, 0.9, z + 0.05], [2.6, -0.8, z + 0.1], [2.2, -2.4, z + 0.1]], [0., 0., 1.], 1.0, n / 2, 8);
        if lod == 0 { for k in 0..3 { kit::posy(&mut m, [-2.6 + 2.4 * k as f32, 1.05, z - 0.2], [0.35, 0.28, 0.25], 7, if k == 1 { Some(hex(0xb8503e)) } else { None }, 0, k); } }
    }
    m
}
/// Length of the city wall, 14 m along X, outside +Z. y = 0 the ground at its inner foot.
pub const CURTAIN: (f32, f32) = (14.0, 9.0);
pub fn city_wall(lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let s = mul(stone(), 1.06);
    let (l, h) = CURTAIN;
    let x = l * 0.5;
    m.mat = STONES;
    // battered outside, plain inside
    f4(&mut m, [[-x, -16., 3.4], [x, -16., 3.4], [x, 1.2, 1.7], [-x, 1.2, 1.7]], norm([0., 0.1, 1.]), [mul(s, 0.62), mul(s, 0.62), mul(s, 0.92), mul(s, 0.92)]);
    f4(&mut m, [[-x, 1.2, 1.5], [x, 1.2, 1.5], [x, h, 1.5], [-x, h, 1.5]], [0., 0., 1.], [mul(s, 0.95), mul(s, 0.95), s, s]);
    f4(&mut m, [[-x, -6., -1.5], [x, -6., -1.5], [x, h, -1.5], [-x, h, -1.5]], [0., 0., -1.], [mul(s, 0.7), mul(s, 0.7), s, s]);
    f4(&mut m, [[-x, h, -1.5], [x, h, -1.5], [x, h, 1.5], [-x, h, 1.5]], UP, [mul(s, 0.95); 4]);
    for e in [-1.0f32, 1.0] { f4(&mut m, [[e * x, -16., -1.5], [e * x, -16., 2.0], [e * x, h, 1.5], [e * x, h, -1.5]], [e, 0., 0.], [mul(s, 0.8); 4]); }
    m.mat = ROCK;
    stone_box(&mut m, [0., h + 0.0, 1.75], 0.0, [l, 1.1, 0.6], s);
    merlons(&mut m, [-x, h + 1.1, 1.75], [x, h + 1.1, 1.75], 0.6, if lod == 0 { 1.15 } else { 1.7 }, mul(s, 1.03));
    if lod == 0 {
        stone_box(&mut m, [0., 1.0, 1.6], 0.0, [l, 0.4, 0.45], mul(s, 1.05));
        for k in 0..13 { let xx = -x + l * (k as f32 + 0.5) / 13.0; kit::corbel(&mut m, [xx, h, 1.5], [0., 0., 1.], 0.45, 0.55, 0.95, ROCK, mul(s, 0.96)); }
        // walk boards and struts on the town side
        for k in 0..5 { let xx = -x + 1.4 + 2.8 * k as f32; kit::post(&mut m, [xx, h - 1.7, -1.5], [xx, h - 0.2, -2.6], 0.2, 0.2, kit::wood(), 1, k); }
        m.with(PLANKS).cube([0., h - 0.15, -2.1], [l, 0.14, 1.3], mul(kit::wood(), 0.9));
        for k in 0..6 { let xx = -x + 0.2 + 2.72 * k as f32; kit::post(&mut m, [xx, h, -2.65], [xx, h + 1.0, -2.65], 0.11, 0.11, kit::wood(), 1, k + 9); }
        kit::post(&mut m, [-x, h + 0.95, -2.65], [x, h + 0.95, -2.65], 0.1, 0.1, kit::wood(), 1, 20);
    }
    if lod < 2 { for e in [-3.5f32, 3.5] { kit::buttress(&mut m, [e, -4., 1.4], [0., 0., 1.], 1.5, 2.2, h + 2.8, s, lod); m.mat = PLAIN; f4(&mut m, [[e + 3.4, 4.6, 1.53], [e + 3.62, 4.6, 1.53], [e + 3.62, 6.6, 1.53], [e + 3.4, 6.6, 1.53]], [0., 0., 1.], [hex(0x1d242c); 4]); } }
    m
}
/// Towers of the wall: square with a hipped hat, round with an open top. 5 m half width at most.
pub fn wall_tower(kind: u8, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    if kind == 1 { tower(&mut m, [0.; 3], Tower { r: 3.7, y0: 0., y1: 15.0, hat: 13.0, crown: true, rows: 2, lights: 4, turn: 0.4 }, lod.min(1), 7); return m; }
    let s = mul(stone(), 1.06);
    let (w, h) = (3.5f32, 17.0f32);
    for a in 0..4 {
        let t = a as f32 * PI * 0.5;
        let (n, u) = ([t.sin(), 0., t.cos()], [t.cos(), 0., -t.sin()]);
        let at = |x: f32, y: f32, d: f32| add(mul(u, x), add([0., y, 0.], mul(n, d)));
        m.mat = STONES;
        f4(&mut m, [at(-w - 0.9, -16., w + 0.9), at(w + 0.9, -16., w + 0.9), at(w, 2., w), at(-w, 2., w)], norm(add(n, [0., 0.05, 0.])), [mul(s, 0.65), mul(s, 0.65), mul(s, 0.95), mul(s, 0.95)]);
        f4(&mut m, [at(-w, 2., w), at(w, 2., w), at(w, h, w), at(-w, h, w)], n, [mul(s, 0.95), mul(s, 0.95), mul(s, 0.8), mul(s, 0.8)]);
        // timbered top floor leaning out on corbels, as on C16
        let (o, h2) = (w + 0.55, h + 3.0);
        m.mat = PLASTER;
        kit::panel(&mut m, at(-o, h, o), u, o * 2.0, h2 - h, kit::plaster(), 0.0, 0.3, 2);
        if lod < 2 { kit::framing(&mut m, at(-o, h, o), u, o * 2.0, h2 - h, &[o], 0.8, 1, lod.max(1), a); }
        if lod == 0 { for k in 0..6 { kit::corbel(&mut m, at(-w + 0.4 + (w * 2.0 - 0.8) * k as f32 / 5.0, h, w), n, 0.34, 0.55, 0.8, ROCK, s); } }
        kit::window(&mut m, at(0., h + 1.05, o), u, 0.8, 1.1, 0.0, false, lod.max(1), a);
        lancet(&mut m, at(0., 9.0, w), u, 0.75, 3.0, lod.min(1));
        f4(&mut m, [at(-o, h, 0.), at(o, h, 0.), at(o, h, o), at(-o, h, o)], [0., -1., 0.], [mul(kit::wood(), 0.4); 4]);
        // hipped hat, flared
        m.mat = SLATE;
        let e = o + 0.6;
        let i = m.pos.len() as u32;
        let nn = norm(add(n, [0., 0.5, 0.]));
        for (x, y, d, v) in [(-e, h2 - 0.3, e, 0.0f32), (e, h2 - 0.3, e, 0.0), (e * 0.66, h2 + 1.9, e * 0.66, 0.9), (-e * 0.66, h2 + 1.9, e * 0.66, 0.9), (0.0, h2 + 9.5, 0.0, 4.0)] { m.v(at(x, y, d), nn, [x / TILE_M, -v], G0, mul(slate(), 0.85 + 0.05 * v)); }
        face(&mut m, i, i + 1, i + 2); face(&mut m, i, i + 2, i + 3); face(&mut m, i + 3, i + 2, i + 4);
    }
    if lod == 0 { kit::finial(&mut m, [0., h + 12.4, 0.], 1.4); }
    m
}
/// Church of the lower town (0) or guild hall with a clock-tower (1). Front +Z, porch end at z = 13.
pub fn church(kind: u8, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let s = mul(stone(), 1.06);
    let l = lod;
    let (hw, hl, h, rh) = if kind == 0 { (5.2f32, 11.5f32, 13.0f32, 10.5f32) } else { (6.0, 11.0, 11.0, 9.0) };
    let side = Bays { n: 5, sill: 0.28, tall: if kind == 0 { 0.60 } else { 0.32 }, wide: 0.34, upper: kind == 1, butt: 1.4, pins: kind == 0 };
    let front = Bays { n: 1, sill: 0.42, tall: 0.52, wide: 0.30, upper: false, butt: 1.3, pins: false };
    mass(&mut m, [0.; 3], hw, hl, h, front, side, l);
    hall_roof(&mut m, Xf::at([0.; 3]), hw + 0.15, hl + 0.3, h, rh, l);
    if lod < 2 { let mut q = Mesh::default(); kit::doorway(&mut q, [0., 0.3, hl + 0.55], 2.2, 2.9, 1.5, true, lod, 5); q.mat = PLANKS; f4(&mut q, [[-1.1, 0.3, hl + 0.62], [1.1, 0.3, hl + 0.62], [1.1, 3.3, hl + 0.62], [-1.1, 3.3, hl + 0.62]], [0., 0., 1.], [mul(kit::wood(), 0.6); 4]); m.add(&q, Xf::at([0.; 3])); }
    m.mat = ROCK;
    for k in 0..4 { stone_box(&mut m, [0., -3.0, hl + 0.6], 0.0, [4.0 + k as f32 * 0.8, 3.3 - 0.35 * k as f32, 1.6 + 0.8 * k as f32], s); }
    if kind == 0 {
        // the tower stands against the choir, a slim stair turret beside it
        tower(&mut m, [-hw - 0.2, 0., -hl + 3.2], Tower { r: 3.1, y0: 0., y1: 27.0, hat: 19.0, crown: false, rows: 4, lights: 4, turn: 0.0 }, l, 5);
        tower(&mut m, [hw, 0., hl - 0.2], Tower { r: 1.3, y0: 0., y1: 16.0, hat: 7.5, crown: false, rows: 3, lights: 2, turn: 0.4 }, l, 6);
        // apse
        kit::round(&mut m, &[(4.2, -6., mul(s, 0.7)), (4.2, 8.6, s), (4.5, 9.0, mul(s, 1.05)), (4.5, 9.3, mul(s, 1.05))], if lod == 0 { 16 } else { 8 }, RUBBLE, STONE_M, 1);
    } else {
        tower(&mut m, [hw - 0.6, 0., hl - 1.2], Tower { r: 2.6, y0: 0., y1: 22.0, hat: 13.0, crown: true, rows: 4, lights: 4, turn: 0.0 }, l, 5);
        for k in 0..3 { let mut q = Mesh::default(); for f in [1.0f32, -1.0] { lucarne(&mut q, [f, 0., 0.], 4.0, h + 2.2, 1.5, l); } m.add(&q, Xf::at([0., 0., -7.0 + 6.0 * k as f32])); }
    }
    m
}
/// Washing from house to house, 4.6 m up; X across the street.
pub fn washing() -> Mesh {
    let mut m = Mesh::default();
    kit::laundry(&mut m, [-4.6, 4.9, 0.], [4.6, 5.2, 0.], 9, 0, 3);
    m
}
/// Ground and wall height of the larger buildings.
pub const MANOR: [(f32, f32, f32); 3] = [(14.0, 9.6, 10.2), (9.0, 9.0, 14.5), (20.0, 13.4, 7.4)];
/// Larger buildings, front +Z, seen only from outside. 0: long house with its eaves to the street;
/// 1: tower-house of stone; 2: guild court, four wings round a yard.
pub fn manor(kind: u8, lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let (w, d, h) = MANOR[kind as usize];
    let (hw, hd) = (w * 0.5, d * 0.5);
    let s = mul(stone(), 1.04);
    let l1 = lod.max(1);
    // storeys of plaster and oak on all four sides
    let storey = |m: &mut Mesh, x: f32, z: f32, y: f32, hh: f32, n: usize, seed: u32| for a in 0..4u32 {
        let t = a as f32 * PI * 0.5;
        let (n3, u) = ([t.sin(), 0., t.cos()], [t.cos(), 0., -t.sin()]);
        let (l, o) = if a % 2 == 0 { (x * 2.0, z) } else { (z * 2.0, x) };
        let c = add(mul(u, -l * 0.5), add(mul(n3, o), [0., y, 0.]));
        m.mat = PLASTER;
        kit::panel(m, c, u, l, hh, kit::plaster(), 0.0, 0.3, lod);
        let k = if a % 2 == 0 { n } else { (n * 2 / 3).max(1) };
        let wins: Vec<f32> = (0..k).map(|q| l * (q as f32 + 0.5) / k as f32).collect();
        if lod < 2 { kit::framing(m, c, u, l, hh, &wins, 1.0, (seed + a) as u8 % 3, l1, seed + a); }
        for q in wins { let c = add(add(c, mul(u, q)), [0., hh * 0.30, 0.]); if lod < 2 { kit::window(m, c, u, 1.0, 1.35, 0.0, seed % 2 == 0, l1, seed + a); } else { let was = m.mat; m.mat = PLAIN; let i = m.pos.len() as u32; for (a, b) in [(-0.45f32, 0.0f32), (0.45, 0.0), (0.45, 1.3), (-0.45, 1.3)] { m.v(add(add(c, mul(u, a)), add([0., b, 0.], mul(n3, 0.04))), n3, [0.; 2], LIT, hex(0x33414e)); } face(m, i, i + 1, i + 2); face(m, i, i + 2, i + 3); m.mat = was; } }
    };
    let ground = |m: &mut Mesh, x: f32, z: f32, y: f32| for a in 0..4 {
        let t = a as f32 * PI * 0.5;
        let (n3, u) = ([t.sin(), 0., t.cos()], [t.cos(), 0., -t.sin()]);
        let (l, o) = if a % 2 == 0 { (x * 2.0, z) } else { (z * 2.0, x) };
        m.mat = STONES;
        wall(m, add(mul(u, -l * 0.5), add(mul(n3, o), [0., -5., 0.])), u, l, y + 5.0, s, 0.3, 0.15);
        if lod < 2 { for q in 0..(l / 3.4) as usize { let x = -l * 0.5 + 1.9 + 3.4 * q as f32; if a == 0 && x.abs() < 1.8 { continue; } lancet(m, add(add(mul(u, x), mul(n3, o + 0.02)), [0., 1.1, 0.]), u, 0.8, 1.7, l1); } }
    };
    let turned = |m: &mut Mesh, f: &dyn Fn(&mut Mesh)| { let mut q = Mesh::default(); f(&mut q); m.add(&q, Xf::yaw([0.; 3], PI * 0.5, [1.; 3])); };
    match kind {
        0 => {
            ground(&mut m, hw - 0.5, hd - 0.5, 3.5);
            storey(&mut m, hw - 0.2, hd - 0.2, 3.5, 3.3, 4, 3);
            storey(&mut m, hw, hd, 6.8, h - 6.8, 5, 8);
            turned(&mut m, &|q| {
                let mut r = kit::Roof::new(hd, hw, h, 6.4, CLAY, kit::clay());
                r.sag = 0.22;
                r.hip = [0.35, 0.35];
                r.build(q, lod, 5);
                if lod < 2 { for (s, z) in [(1.0f32, -4.0f32), (1.0, 0.0), (1.0, 4.0), (-1.0, 2.2), (-1.0, -2.6)] { r.dormer(q, s, z, 1.4, 1.4, 0.62, l1, 6); } }
                kit::chimney(q, 1.6, -4.6, h + 2.5, h + 8.4, 1.1, BRICK, hex(0xa86a55), lod, 4);
                kit::chimney(q, -1.8, 3.4, h + 2.0, h + 7.6, 0.95, BRICK, hex(0x9a6450), lod, 7);
            });
            if lod == 0 { kit::gallery(&mut m, -5.8, -1.8, 3.5, hd - 0.4, 1.1, 0, 4); kit::awning(&mut m, [2.0, 3.1, hd - 0.45], [1., 0., 0.], 3.6, 1.5, 0.6, [hex(0x4f6a6c), hex(0x4f6a6c)], 0); }
        }
        1 => {
            ground(&mut m, hw - 0.4, hd - 0.4, h);
            m.mat = ROCK;
            for y in [4.6f32, 9.2, h - 0.4] { stone_box(&mut m, [0., y, 0.], 0.0, [w - 0.4, 0.4, d - 0.4], mul(s, 1.07)); }
            for a in 0..4 { let t = a as f32 * PI * 0.5; let (n3, u) = ([t.sin(), 0., t.cos()], [t.cos(), 0., -t.sin()]); for (y, k, ww, hh) in [(5.5f32, 2usize, 1.1f32, 2.9f32), (10.1, 3, 0.8, 2.6)] { for q in 0..k { let x = (q as f32 - (k as f32 - 1.0) * 0.5) * 2.5; lancet(&mut m, add(add(mul(u, x), mul(n3, hd - 0.38)), [0., y, 0.]), u, ww, hh, if lod == 0 { 0 } else { lod }); } } }
            turned(&mut m, &|q| { hall_roof(q, Xf::at([0.; 3]), hd - 0.2, hw - 0.1, h, 8.2, l1); kit::chimney(q, 1.9, -2.7, h + 3.0, h + 9.2, 1.0, STONES, s, lod, 9); });
            tower(&mut m, [hw - 0.5, 0., hd - 0.5], Tower { r: 1.35, y0: 5.5, y1: h + 1.6, hat: 6.4, crown: false, rows: 3, lights: 3, turn: 0.2 }, l1, 3);
            m.mat = ROCK;
            if lod < 2 { m.lathe(&[(0.1, -8.7, s, 0.)], 3, 0., 1); }
        }
        _ => {
            // wings 4.2 m deep; the front one higher, with the gateway
            let wd = 2.1f32;
            for (c, x, z, hh, turn) in [([0., 0., hd - wd], hw, wd, h + 1.4, true), ([0.0f32, 0., -hd + wd], hw, wd, h - 1.0, true), ([hw - wd, 0., 0.], wd, hd - wd * 2.0, h - 1.6, false), ([-hw + wd, 0., 0.], wd, hd - wd * 2.0, h - 1.6, false)] {
                let mut q = Mesh::default();
                ground(&mut q, x - 0.15, z - 0.15, 3.4);
                storey(&mut q, x, z, 3.4, hh - 3.4, if turn { 7 } else { 2 }, if turn { 5 } else { 12 });
                let mut r = kit::Roof::new(if turn { z } else { x }, if turn { x } else { z }, hh, 3.4, if turn { SLATE } else { CLAY }, if turn { slate() } else { kit::clay() });
                r.oz = 0.3;
                let mut t = Mesh::default();
                r.build(&mut t, lod, 7);
                if turn && lod < 2 { for z in [-6.0f32, -2.0, 2.0, 6.0] { r.dormer(&mut t, 1.0, z, 1.1, 1.1, 0.6, l1, 3); } }
                if turn { kit::chimney(&mut t, 0.5, 5.2, hh + 1.6, hh + 5.4, 0.9, BRICK, hex(0xa06853), lod, 3); }
                q.add(&t, if turn { Xf::yaw([0.; 3], PI * 0.5, [1.; 3]) } else { Xf::at([0.; 3]) });
                m.add(&q, Xf::at(c));
            }
            m.mat = STONES;
            f4(&mut m, [[-hw + 4., 0.1, -hd + 4.], [hw - 4., 0.1, -hd + 4.], [hw - 4., 0.1, hd - 4.], [-hw + 4., 0.1, hd - 4.]], UP, [mul(s, 0.75); 4]);
            tower(&mut m, [-hw + 4.6, 0., hd - 4.6], Tower { r: 1.5, y0: 0.0, y1: h + 4.5, hat: 6.2, crown: false, rows: 3, lights: 3, turn: 0.3 }, l1, 3);
            if lod < 2 { for (k, p) in [[2.6f32, 0.9, 0.4], [3.3, 1.5, -0.2], [2.0, 1.3, -0.4]].into_iter().enumerate() { kit::posy(&mut m, p, [0.9, 0.8, 0.9], 9, None, lod, k as u32 + 4); } }
        }
    }
    if lod < 2 {
        let z = if kind == 1 { hd - 0.4 } else if kind == 0 { hd - 0.5 } else { hd - 0.15 };
        kit::doorway(&mut m, [0., 0.1, z], 1.7, 2.3, 0.8, true, lod, 5);
        m.mat = PLANKS;
        f4(&mut m, [[-0.85, 0.1, z + 0.05], [0.85, 0.1, z + 0.05], [0.85, 2.6, z + 0.05], [-0.85, 2.6, z + 0.05]], [0., 0., 1.], [mul(kit::wood(), 0.6); 4]);
        if lod == 0 { for x in [-1.7f32, 1.7] { wall_lamp(&mut m, [x, 2.5, z], [0., 0., 1.], 0.7); } }
    }
    m
}
/// Market cross: worn steps, clustered shaft, a canopy of pinnacles under the eight-pointed star.
pub fn market_cross(lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let s = castle_stone();
    let g = |r: f32, y: f32, c: f32| (r, y, mul(s, c));
    let l = lod.min(1);
    kit::round(&mut m, &[g(2.7, -1.0, 0.6), g(2.7, 0.35, 0.95), g(2.1, 0.35, 0.8), g(2.1, 0.75, 1.0), g(1.5, 0.75, 0.8), g(1.5, 1.15, 1.0), g(0.9, 1.15, 0.8), g(0.75, 1.8, 1.0), g(0.42, 2.1, 0.85)], 8, RUBBLE, STONE_M, 1);
    kit::round(&mut m, &[g(0.34, 2.0, 0.9), g(0.30, 5.0, 1.0), g(0.62, 5.5, 1.0), g(0.70, 5.7, 1.1), g(0.5, 5.8, 1.0), g(0.36, 6.9, 0.9), g(0.05, 7.9, 1.0)], 12, ROCK, STONE_M, 2);
    for k in 0..8 { let a = k as f32 * PI / 4.0; let d = [a.sin(), 0., a.cos()]; m.with(ROCK).tube(&[(add(mul(d, 0.38), [0., 2.1, 0.]), 0.09), (add(mul(d, 0.33), [0., 5.2, 0.]), 0.08)], 6, mul(s, 1.02), 0., 1); if k % 2 == 0 { pinnacle(&mut m, add(mul(d, 0.62), [0., 5.6, 0.]), 0.2, 1.7, l); } }
    m.mat = ROCK;
    for f in [1.0f32, -1.0] { let n = [0., 0., f]; for q in 0..8 { let a = q as f32 * PI / 4.0; let p = |b: f32, r: f32, z: f32| [b.sin() * r, 8.3 + b.cos() * r, z * f]; for e in [-1.0f32, 1.0] { let i = m.v(p(a, if q == 3 { 0.42 } else { 0.62 }, 0.0), n, [0.; 2], G0, mul(s, 1.1)); m.v(p(a + e * PI / 8.0, 0.24, 0.03), n, [0.; 2], G0, s); m.v(p(a, 0.0, 0.12), n, [0.; 2], G0, mul(s, 0.75 + 0.2 * (e + 1.0))); face(&mut m, i, i + 1, i + 2); } } }
    m
}
/// Boulders and scrub on the turf between the wall and the cliff: (tree? , place, size, turn).
pub fn crags(w: &World, k: &Works) -> Vec<(bool, V3, f32, f32)> {
    let c = PLANS[0].c;
    (0..5200i32).filter_map(|i| {
        let (a, r) = (hashf(i, 1, 440) * TAU, 330.0 + 420.0 * hashf(i, 2, 440));
        let (x, z) = (c.0 + a.cos() * r, c.1 + a.sin() * r);
        let y = w.height(x, z);
        if y < CITY_TOP - 14.0 || within(k, x, z, -2.5) || w.slope(x, z) > 0.9 || w.net.edge(x, z) < 3.0 || taken(k, x, z, 1.0) || fbm(x / 22.0, z / 22.0, 2, 441) < 0.0 { return None; }
        let v = hashf(i, 3, 440);
        Some((v < 0.45, [x, y - 0.2, z], if v < 0.45 { 0.30 + 0.5 * v } else { 0.4 + 2.0 * (v - 0.45).powi(2) * 3.0 }, v * 50.0))
    }).collect()
}
/// A house from more than 350 m: walls, roof, chimney and the lit windows, about thirty triangles.
pub fn speck(kind: usize) -> Mesh {
    let mut m = Mesh::default();
    let (w, d, h, rh) = DIM[kind];
    let (x, z) = (w * 0.5, d * 0.5);
    let oak = lerp(kit::plaster(), kit::timber(), 0.30);
    let foot = (h * 0.42).min(3.0);
    for (n, u, l, o) in [([0., 0., 1.0f32], [1.0f32, 0., 0.], x, z), ([0., 0., -1.0], [-1.0, 0., 0.], x, z), ([1.0, 0., 0.], [0., 0., -1.0], z, x), ([-1.0, 0., 0.], [0., 0., 1.0], z, x)] {
        let at = |a: f32, y: f32| add(mul(u, a * l), add(mul(n, o), [0., y, 0.]));
        m.mat = STONES;
        f4(&mut m, [at(-1., -3.), at(1., -3.), at(1., foot), at(-1., foot)], n, [stone(); 4]);
        m.mat = PLASTER;
        f4(&mut m, [at(-1., foot), at(1., foot), at(1., h), at(-1., h)], n, [oak; 4]);
        if n[2] != 0.0 {
            let i = m.v(at(-1., h), n, [0.; 2], G0, oak); m.v(at(1., h), n, [0.; 2], G0, oak); m.v(at(0., h + rh), n, [0.; 2], G0, oak); face(&mut m, i, i + 1, i + 2);
            m.mat = PLAIN;
            let i = m.pos.len() as u32;
            for (a, y) in [(-0.6f32, h * 0.62), (0.6, h * 0.62), (0.6, h * 0.62 + 1.0), (-0.6, h * 0.62 + 1.0)] { m.v(add(at(a, y), mul(n, 0.05)), n, [0.; 2], LIT, mul(oak, 0.62)); }
            face(&mut m, i, i + 1, i + 2); face(&mut m, i, i + 2, i + 3);
        }
    }
    let (mat, col) = match kind { 0 => (STRAW, kit::straw()), 3 | 6 => (SLATE, kit::slate()), _ => (CLAY, kit::clay()) };
    m.mat = mat;
    for s in [1.0f32, -1.0] {
        let i = m.pos.len() as u32;
        let n = norm([rh * s, x, 0.]);
        let (e, sl) = (1.14, (x * x + rh * rh).sqrt() / TILE_M);
        for (a, y, b) in [(e, h - rh * 0.10, -1.0f32), (e, h - rh * 0.10, 1.0), (0.0, h + rh + 0.15, 1.0), (0.0, h + rh + 0.15, -1.0)] { m.v([s * a * x, y, b * (z + 0.5)], n, [b * z / TILE_M, if a > 0.5 { sl } else { 0.0 }], G0, mul(col, if a > 0.5 { 0.9 } else { 1.04 })); }
        face(&mut m, i, i + 1, i + 2); face(&mut m, i, i + 2, i + 3);
    }
    m.mat = PLAIN;
    stone_box(&mut m, [x * 0.45, h + rh * 0.3, -z * 0.4], 0.0, [0.9, rh * 0.9, 0.9], mul(stone(), 0.85));
    m
}
/// What one walks into: the churches, a retaining wall, a length of wall, a wall tower.
pub fn solid(kind: &str) -> Vec<Bx> {
    match kind {
        "bed" => (0..3).map(|b| Bx::span([-3.1 + 2.2 * b as f32, -1., -1.6], [-1.3 + 2.2 * b as f32, 0.3, 1.6])).collect(),
        "manor0" | "manor1" | "manor2" => { let (w, d, h) = MANOR[(kind.as_bytes()[5] - b'0') as usize]; vec![Bx::span([-w * 0.5 + 0.3, -5., -d * 0.5 + 0.3], [w * 0.5 - 0.3, h, d * 0.5 - 0.3])] }
        "cross" => vec![Bx::span([-2.0, -1., -2.0], [2.0, 0.35, 2.0]), Bx::span([-1.5, 0., -1.5], [1.5, 0.75, 1.5]), Bx::span([-0.9, 0., -0.9], [0.9, 6., 0.9])],
        "church" => vec![Bx::span([-6.6, -4., -12.2], [6.6, 16., 12.2]), Bx::span([-9.0, -4., -12.0], [-5.0, 26., -5.0])],
        "step" => vec![Bx::span([-4., -10., -4.1], [4., 0., 0.9]), Bx::span([-4., -10., 0.5], [4., 0.94, 0.9])],
        "stair" => { let mut v = vec![Bx::span([-4., -10., -4.1], [4., 0., 0.9]), Bx::span([-4., -10., 0.5], [2.5, 0.94, 0.9])]; for q in 0..16 { let x = 4.0 - 0.5 * q as f32; v.push(Bx::span([x - 0.5, -10., 0.9], [x, -STAIR * (q as f32 + 1.0) / 16.0, 2.6])); } v }
        "wall" => vec![Bx::span([-7., -16., -1.5], [7., 10.1, 2.2])],
        _ => vec![Bx::span([-3.9, -16., -3.9], [3.9, 20., 3.9])],
    }
}
