//! Water of the castle city, kept in stone: springs caught in tanks under the terrace walls, canals that step down from
//! street to street, a humped bridge at every street they meet, a last tank at the brink and the spout of the waterfall.
//! Courses follow from the plan of the city alone, so terrain, houses, baked world and models always agree.
use crate::kit::{self, face, G0};
use crate::mesh::*;
use crate::noise::*;
use crate::reg_cidade::{castle_stone, f4, planned, ring_at, stone_box, SQUARE};
use crate::town::{AVENUE, PLANS};
use crate::walk::Bx;
use crate::world::*;
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// half width of the water, outer face of the kerb
const W: f32 = 2.6;
const O: f32 = 3.5;
/// kerb over the water
const K: f32 = 0.90;
const D: f32 = 2.0;
const UP: V3 = [0., 1., 0.];
/// tank: half width across, half length, along the water
const TANK: (f32, f32) = (6.6, 4.6);

#[derive(Clone, Copy)]
pub struct St { pub p: P2, pub d: P2, pub y: f32, pub g: f32 }
pub struct Bridge { pub at: V3, pub yaw: f32, pub ends: [f32; 2], pub crown: f32, pub y: f32 }
pub struct Canal { pub st: Vec<St>, pub head: V3, pub tail: V3, pub back: f32, pub yaw: [f32; 2], pub bridges: Vec<Bridge>, pub fall: f32 }

/// How far out on the plateau, same measure as the cliff in world.rs: it breaks off between 560 and 640.
fn brink(x: f32, z: f32) -> f32 { dist(CITY, x, z) + fbm(x / 170.0, z / 170.0, 4, 81) * 330.0 }

pub fn all() -> &'static [Canal] {
    static C: OnceLock<Vec<Canal>> = OnceLock::new();
    C.get_or_init(|| {
        let mut used = vec![];
        // the way each waterfall lies from the castle, its width, the terrace its spring rises under
        [(0.05f32, 22.0f32, 4), (1.02, 24.0, 7), (1.5, 36.0, 4), (2.1, 20.0, 8), (5.4, 32.0, 4), (5.95, 24.0, 7), (4.6, 26.0, 4), (3.3, 24.0, 5)].into_iter().filter_map(|(a, wd, k)| {
            // half way between two climbing streets
            let s = (a / TAU * 18.0).floor() as i32;
            if used.contains(&s) { return None; }
            let c = course((s as f32 + 0.5) / 18.0 * TAU, k, wd)?;
            used.push(s);
            Some(c)
        }).collect()
    })
}
fn course(a0: f32, k: i32, fall: f32) -> Option<Canal> {
    let c = PLANS[0].c;
    let at = |r: f32| { let a = a0 - 0.10 * (r / 60.0).sin(); (c.0 + a.cos() * r, c.1 + a.sin() * r) };
    // foot of the terrace wall
    let mut r0 = 128.0 + 36.0 * (k as f32 + 0.5);
    r0 -= crate::town::warp(a0 - 0.10 * (r0 / 60.0).sin());
    let first = r0 + 2.2 + TANK.1 * 2.0;
    let pts: Vec<P2> = (0..220).map(|i| at(first + i as f32 * D)).take_while(|p| brink(p.0, p.1) < 578.0).collect();
    if pts.len() < 24 || pts.iter().any(|p| seg_dist(*p, AVENUE.0, AVENUE.1) < 15.0 || dist(SQUARE.0, p.0, p.1) < SQUARE.1 + 8.0) { return None; }
    let n = pts.len();
    let g: Vec<f32> = pts.iter().map(|p| planned(p.0, p.1)).collect();
    let street = |p: P2| { let q = ring_at(p.0, p.1); (q - q.round()).abs() < 0.17 };
    let mut y = vec![0.0f32; n];
    let mut cur = g[0].min(g[2]);
    for i in 0..n {
        let next = g[i].min(g[(i + 1).min(n - 1)]);
        // pools hold their level and drop in one step, never under a bridge
        if next < cur - 0.9 && (!street(pts[i]) || next < cur - 2.5) && i > 1 && i + 13 < n { cur = next; }
        y[i] = cur - 1.1;
    }
    let dir = |i: usize| { let (p, q) = (pts[i.saturating_sub(1)], pts[(i + 1).min(n - 1)]); let l = dist(p, q.0, q.1); ((q.0 - p.0) / l, (q.1 - p.1) / l) };
    let st: Vec<St> = (0..n).map(|i| St { p: pts[i], d: dir(i), y: y[i], g: g[i] }).collect();
    let mut bridges = vec![];
    for i in 4..n - 13 {
        let (a, b) = (ring_at(pts[i - 1].0, pts[i - 1].1), ring_at(pts[i].0, pts[i].1));
        if a.floor() == b.floor() { continue; }
        let d = st[i].d;
        let end = |s: f32| planned(pts[i].0 + d.1 * s, pts[i].1 - d.0 * s) - 0.02;
        let ends = [end(-10.0), end(10.0)];
        let yy = y[i - 2].max(y[i]);
        bridges.push(Bridge { at: [pts[i].0, 0.0, pts[i].1], yaw: d.0.atan2(d.1), ends, crown: (yy + 2.7).max((ends[0] + ends[1]) * 0.5 + 0.7), y: yy });
    }
    let (a, b) = (st[0], st[n - 9]);
    let q = |s: &St, l: f32| [s.p.0 + s.d.0 * l, s.y, s.p.1 + s.d.1 * l];
    let (hp, up) = (q(&a, -TANK.1), q(&a, -TANK.1 * 2.0 - 4.5));
    let back = (planned(up[0], up[2]) - a.y).clamp(2.6, 7.5);
    Some(Canal { head: hp, tail: q(&b, 0.0), back, yaw: [a.d.0.atan2(a.d.1), b.d.0.atan2(b.d.1)], st, bridges, fall })
}
/// Distance to the nearest canal or tank edge-line, and the lowest water within reach.
pub fn near(x: f32, z: f32) -> (f32, f32) {
    let mut o = (1e9f32, 1e9f32);
    if dist(CITY, x, z) > 760.0 { return o; }
    for c in all() {
        if dist(c.st[0].p, x, z).min(dist(c.st[c.st.len() / 2].p, x, z)).min(dist(c.st[c.st.len() - 1].p, x, z)) > 190.0 { continue; }
        for s in &c.st { let d = dist(s.p, x, z); if d < o.0 { o.0 = d; } if d < 6.5 { o.1 = o.1.min(s.y); } }
        for t in [c.head, c.tail] { let d = (dist((t[0], t[2]), x, z) - 5.0).max(0.0); if d < o.0 { o.0 = d; } if d < 6.5 { o.1 = o.1.min(t[1]); } }
    }
    o
}
/// Weight of the city's own ground near the water, so that the last tank stands on firm rock; and how far the banks dip.
pub fn bank(x: f32, z: f32) -> (f32, f32) {
    let d = near(x, z).0;
    if d > 17.0 { return (0.0, 0.0); }
    // the made ground ends with the spout, so that the water falls free
    let past = smooth(2.0, 8.0, past(x, z, 24.0).map_or(0.0, |p| p.0));
    ((1.0 - smooth(9.0, 17.0, d)) * (1.0 - past), 1.25 * (1.0 - smooth(5.0, 10.0, d)))
}
/// Beyond the spout of a canal, within `side` of its line: metres past it and the level of its water.
fn past(x: f32, z: f32, side: f32) -> Option<(f32, f32)> {
    all().iter().find_map(|c| { let e = &c.st[c.st.len() - 1]; let (dx, dz) = (x - e.p.0, z - e.p.1); let (a, s) = (dx * e.d.0 + dz * e.d.1, dx * e.d.1 - dz * e.d.0); (a > 0.0 && a < 60.0 && s.abs() < side).then_some((a, e.y)) })
}
/// The way the water leaves the spout: the shortest one down, not into the next spur of the cliff.
pub fn way(c: &Canal, h: &dyn Fn(f32, f32) -> f32) -> P2 {
    let e = &c.st[c.st.len() - 1];
    let turned = |a: f32| { let (sn, cs) = a.sin_cos(); (e.d.0 * cs - e.d.1 * sn, e.d.0 * sn + e.d.1 * cs) };
    let cost = |a: f32| {
        let d = turned(a);
        // rock standing in the way, metres of it above a steep line down from the spout
        let rock = (4..46).map(|k| { let g = k as f32 * 2.0; (h(e.p.0 + d.0 * g, e.p.1 + d.1 * g) - floor(e.y, g)).max(0.0) }).sum::<f32>();
        rock + 60.0 * a.abs()
    };
    turned((-9..=9).map(|k| k as f32 * 0.17).min_by(|a, b| cost(*a).total_cmp(&cost(*b))).unwrap())
}
/// Ground of the cleft under a waterfall, `a` metres past the spout.
fn floor(y: f32, a: f32) -> f32 { (y - 0.8 - (a - 2.5).max(0.0) * 13.0).max(-9.0) }
/// Opens the rock before every spout, so that the water falls free all the way to the sea.
fn cleave(h: &mut [f32]) {
    for c in all() {
        let e = &c.st[c.st.len() - 1];
        let at = |x: f32, z: f32| bilinear(h, RES, CELL, x, z);
        let d = way(c, &at);
        // ends where open water begins
        let end = (8..60).map(|k| k as f32 * 2.0).find(|g| (0..13).all(|q| at(e.p.0 + d.0 * (g + q as f32 * 3.0), e.p.1 + d.1 * (g + q as f32 * 3.0)) < -1.0)).unwrap_or(110.0);
        let half = c.fall * 0.62 * 0.6 + 3.5;
        let k = |v: f32| ((v + HALF) / CELL) as i32;
        let r = end + 40.0;
        for j in k(e.p.1 - r)..=k(e.p.1 + r) { for i in k(e.p.0 - r)..=k(e.p.0 + r) {
            let (x, z) = (i as f32 * CELL - HALF + 2.0, j as f32 * CELL - HALF + 2.0);
            let (dx, dz) = (x - e.p.0, z - e.p.1);
            let (a, s) = (dx * d.0 + dz * d.1, (dx * d.1 - dz * d.0).abs());
            if a < 0.5 { continue; }
            let wide = half + 5.0 * fbm(x / 23.0, z / 23.0, 2, 83) + a * 0.08;
            let top = floor(e.y, a) + (s - wide).max(0.0) * 6.0 + (a - end).max(0.0) * 5.0;
            let q = &mut h[j as usize * RES + i as usize];
            *q = q.min(top);
        } }
    }
}
/// Last word on the ground: nothing pokes through the water.
pub fn dig(h: &mut [f32]) {
    cleave(h);
    let k = |v: f32| ((v + HALF) / CELL) as i32;
    for j in k(CITY.1 - 760.0)..k(CITY.1 + 760.0) { for i in k(CITY.0 - 760.0)..k(CITY.0 + 760.0) {
        let (x, z) = (i as f32 * CELL - HALF + 2.0, j as f32 * CELL - HALF + 2.0);
        let (d, y) = near(x, z);
        if d < 6.4 { let q = &mut h[j as usize * RES + i as usize]; *q = q.min(y - 0.5); }
        // the notch the water has worn into the brink
        if let Some((a, y)) = past(x, z, 13.0).filter(|p| p.0 < 13.0) { let q = &mut h[j as usize * RES + i as usize]; *q = q.min(y - 0.8 - a * 0.25); }
    } }
}

// ------------------------------------------------------------------ masonry

/// Stone and water of one canal, in metres around its spring (heights are heights of the map).
pub fn model(c: &Canal) -> (Mesh, Mesh, V3) {
    let (mut m, mut w) = (Mesh::default(), Mesh::default());
    let o = [c.head[0], 0.0, c.head[2]];
    let s = mul(castle_stone(), 0.98);
    let n = c.st.len();
    let at = |q: &St, side: f32, y: f32| [q.p.0 + q.d.1 * side - o[0], y, q.p.1 - q.d.0 * side - o[2]];
    let tail = |i: usize| i + 9 >= n - 2 && i < n - 9 + 2; // the tank stands here
    let mut i = 0;
    while i + 1 < n {
        // one length of kerb: up to 6 m on one level
        let mut j = i + 1;
        while j - i < 3 && j + 1 < n && c.st[j].y == c.st[i].y { j += 1; }
        let (a, b, y) = (&c.st[i], &c.st[j], c.st[i].y);
        if !(tail(i) && tail(j - 1)) { for e in [-1.0f32, 1.0] {
            let nn = [a.d.1 * e, 0., -a.d.0 * e];
            m.mat = STONES;
            f4(&mut m, [at(a, e * W, y - 1.0), at(b, e * W, y - 1.0), at(b, e * W, y + K), at(a, e * W, y + K)], mul(nn, -1.0), [mul(s, 0.5), mul(s, 0.5), mul(s, 0.95), mul(s, 0.95)]);
            f4(&mut m, [at(a, e * O, y - 9.0), at(b, e * O, y - 9.0), at(b, e * O, y + K), at(a, e * O, y + K)], nn, [mul(s, 0.7), mul(s, 0.7), s, s]);
            m.mat = ROCK;
            for q in i..j { let (p, r) = (&c.st[q], &c.st[q + 1]); let mid = lerp(at(p, e * (W + O) * 0.5, 0.0), at(r, e * (W + O) * 0.5, 0.0), 0.5); let q0 = sub(at(p, e * O, 0.0), at(r, e * O, 0.0)); let long = q0[0].hypot(q0[2]) + 0.06; let k = 0.90 + 0.22 * hashf(q as i32, (e as i32) * 7 + n as i32, 451); stone_box(&mut m, [mid[0], y + K, mid[2]], p.d.0.atan2(p.d.1), [1.15, 0.20 + 0.05 * hashf(q as i32, e as i32, 452), long], mul(s, k)); }
        } }
        i = j;
    }
    // where the pool drops: a sill across the way, wings into the terrace, the fall itself
    let mut run = 0.0;
    let mut water = |p: [V3; 4], nn: V3, v: [f32; 2], foam: f32| { let k = w.pos.len() as u32; for (q, u, t) in [(p[0], 0., v[0]), (p[1], 1., v[0]), (p[2], 1., v[1]), (p[3], 0., v[1])] { w.v(q, nn, [u, t], [foam, 0.], [1.; 3]); } face(&mut w, k, k + 1, k + 2); face(&mut w, k, k + 2, k + 3); };
    for q in 0..n - 1 {
        let (a, b) = (&c.st[q], &c.st[q + 1]);
        water([at(a, -W, a.y), at(a, W, a.y), at(b, W, a.y), at(b, -W, a.y)], UP, [run, run + D], 0.0);
        run += D;
        let drop = a.y - b.y;
        if drop > 0.05 {
            let yaw = b.d.0.atan2(b.d.1);
            let p = at(b, 0.0, 0.0);
            let f = [b.d.0, 0., b.d.1];
            m.mat = STONES;
            let wing = if drop > 2.5 { 15.0 } else { O * 2.0 };
            for (x, l, top) in [(-(wing * 0.25 + W * 0.5), wing * 0.5 - W, K + 0.2), (0.0, W * 2.0, -0.12), (wing * 0.25 + W * 0.5, wing * 0.5 - W, K + 0.2)] {
                let side = [b.d.1 * x, 0., -b.d.0 * x];
                stone_box(&mut m, add(add(p, side), [0., b.y - 3.0, 0.]), yaw, [l, a.y + top - b.y + 3.0, 1.0], mul(s, 0.97));
            }
            m.mat = ROCK;
            if drop > 2.5 { for x in [-1.0f32, 1.0] { let side = [b.d.1 * x * (O + 0.4), 0., -b.d.0 * x * (O + 0.4)]; stone_box(&mut m, add(add(p, side), [0., b.y - 2.0, 0.]), yaw, [1.3, a.y - b.y + 3.9, 1.9], mul(s, 1.04)); } }
            let lip = |t: f32, y: f32, e: f32| add(at(b, e * (W - 0.25), y), mul(f, t));
            let steps = [(-0.05f32, 0.0f32), (0.55, 0.05), (0.85, 0.30), (1.05, 1.0)];
            for k in 0..3 { let ((t0, y0), (t1, y1)) = (steps[k], steps[k + 1]); water([lip(t0, a.y - drop * y0 + 0.02, -1.), lip(t0, a.y - drop * y0 + 0.02, 1.), lip(t1, a.y - drop * y1 + 0.02, 1.), lip(t1, a.y - drop * y1 + 0.02, -1.)], f, [run + drop * y0, run + drop * y1], 0.8); }
            // churned water at the foot
            water([lip(0.9, b.y + 0.03, -1.), lip(0.9, b.y + 0.03, 1.), lip(3.4, b.y + 0.03, 1.), lip(3.4, b.y + 0.03, -1.)], UP, [run, run + 2.5], 0.45);
            run += drop;
        }
    }
    // ---- tanks
    for (t, (c0, yaw)) in [(c.head, c.yaw[0]), (c.tail, c.yaw[1])].into_iter().enumerate() {
        let y = c0[1];
        let x = Xf::yaw([c0[0] - o[0], 0., c0[2] - o[2]], yaw, [1.; 3]);
        let mut q = Mesh::default();
        let (hw, hl) = TANK;
        let side = |q: &mut Mesh, x0: f32, z0: f32, x1: f32, z1: f32| {
            let l = (x1 - x0).hypot(z1 - z0);
            let yaw = (x1 - x0).atan2(z1 - z0);
            q.mat = STONES;
            stone_box(q, [(x0 + x1) * 0.5, y - 9.0, (z0 + z1) * 0.5], yaw, [1.1, 9.0 + K, l], s);
            q.mat = ROCK;
            let k = (l / 1.6).round().max(1.0) as i32;
            for i in 0..k { let u = (i as f32 + 0.5) / k as f32; stone_box(q, [mix(x0, x1, u), y + K, mix(z0, z1, u)], yaw, [1.45, 0.26, l / k as f32 * 0.99], mul(s, 0.92 + 0.2 * hashf(i, (x0 * 9.0 + z1 * 3.0) as i32, 453))); }
        };
        for e in [-1.0f32, 1.0] {
            side(&mut q, e * hw, -hl, e * hw, hl);
            side(&mut q, e * (W + 0.5), hl, e * hw, hl);
            if t == 1 { side(&mut q, e * (W + 0.5), -hl, e * hw, -hl); }
            q.mat = ROCK;
            for z in [-hl, hl] { if t == 0 && z < 0.0 { continue; } stone_box(&mut q, [e * hw, y - 6.0, z], 0.0, [1.7, 6.0 + K + 0.7, 1.7], mul(s, 1.05)); q.with(ROCK).lathe(&[(0.75, y + K + 0.7, mul(s, 0.9), 0.), (0.62, y + K + 1.0, s, 0.), (0.22, y + K + 1.35, mul(s, 1.05), 0.), (0.30, y + K + 1.6, mul(s, 1.08), 0.), (0.02, y + K + 1.95, s, 0.)], 10, 0., 1); }
        }
        if t == 0 {
            // the spring: a wall with three arched mouths
            let top = y + c.back + 0.5;
            q.mat = STONES;
            stone_box(&mut q, [0., y - 9.0, -hl - 0.4], 0.0, [hw * 2.0 + 3.0, top - y + 9.0, 1.4], s);
            q.mat = ROCK;
            for k in 0..8 { stone_box(&mut q, [(k as f32 - 3.5) * (hw * 2.0 + 3.4) / 8.0, top, -hl - 0.35], 0.0, [(hw * 2.0 + 3.4) / 8.0 - 0.03, 0.32, 1.8], mul(s, 0.95 + 0.16 * hashf(k, 3, 454))); }
            for e in [-1.0f32, 1.0] { stone_box(&mut q, [e * (hw + 0.9), y - 6.0, -hl + 0.1], 0.0, [1.6, top - y + 6.9, 2.4], mul(s, 1.05)); }
            for k in -1..=1 {
                let (cx, r, z) = (k as f32 * 3.9, 0.95f32, -hl + 0.32);
                let sill = y + (c.back * 0.32).min(1.7);
                let arc: Vec<[f32; 2]> = (0..=8).map(|i| { let a = i as f32 / 8.0 * TAU * 0.5; [cx + a.cos() * r, sill + 0.75 + a.sin() * r] }).collect();
                q.mat = PLAIN;
                let n = q.v([cx, sill + 0.5, z], [0., 0., 1.], [0.; 2], G0, hex(0x1c2a30));
                let rim: Vec<u32> = [[cx + r, sill]].into_iter().chain(arc.iter().copied()).chain([[cx - r, sill]]).map(|p| q.v([p[0], p[1], z], [0., 0., 1.], [0.; 2], G0, hex(0x26363c))).collect();
                for p in rim.windows(2) { face(&mut q, n, p[0], p[1]); }
                face(&mut q, n, rim[0], rim[rim.len() - 1]);
                q.mat = ROCK;
                for i in 0..7 { let a = (i as f32 + 0.5) / 7.0 * TAU * 0.5; kit::block(&mut q, Xf { x: [a.sin(), -a.cos(), 0.], y: [a.cos(), a.sin(), 0.], z: [0., 0., 1.], o: [cx + a.cos() * r * 0.98, sill + 0.75 + a.sin() * r * 0.98, z] }, [0.50, 0.42, 0.34], 0.03, 0.0, mul(s, 0.95 + 0.2 * hashf(i, k, 455)), 1, i as u32); }
                stone_box(&mut q, [cx, sill - 0.28, z + 0.25], 0.0, [r * 2.0 + 0.5, 0.28, 0.9], mul(s, 1.08));
                let p = |e: f32, zz: f32, yy: f32| x.p([cx + e * r * 0.72, yy, z + zz]);
                let nn = x.d([0., 0., 1.]);
                for (v, z0, y0, z1, y1) in [(0.0f32, 0.05f32, sill + 0.06, 0.75f32, sill + 0.06), (0.8, 0.75, sill + 0.06, 1.05, sill - 0.35), (1.3, 1.05, sill - 0.35, 1.25, y)] { water([p(-1., z0, y0), p(1., z0, y0), p(1., z1, y1), p(-1., z1, y1)], nn, [v, v + (y0 - y1).abs() + 0.4], 0.75); }
                water([p(-1.4, 1.1, y + 0.03), p(1.4, 1.1, y + 0.03), p(1.4, 2.9, y + 0.03), p(-1.4, 2.9, y + 0.03)], UP, [0.0, 1.8], 0.45);
            }
        }
        m.add(&q, x);
        let p = |a: f32, b: f32| x.p([a * (hw - 0.5), y - 0.015, b * hl]);
        water([p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.)], UP, [0.0, hl * 2.0], 0.0);
    }
    // ---- the spout at the brink: the bed runs out over the drop on two corbels
    {
        let e = &c.st[n - 1];
        let yaw = e.d.0.atan2(e.d.1);
        let f = |t: f32, side: f32, y: f32| add(at(e, side, y), [e.d.0 * t, 0., e.d.1 * t]);
        m.mat = ROCK;
        stone_box(&mut m, f(0.2, 0.0, e.y - 1.1), yaw, [O * 2.0 + 0.6, 1.0, 3.6], mul(s, 0.95));
        stone_box(&mut m, f(-0.8, 0.0, e.y - 9.0), yaw, [O * 2.0 - 0.6, 8.0, 2.6], mul(s, 0.85));
        for k in [-1.0f32, 1.0] { stone_box(&mut m, f(0.2, k * (O + W) * 0.5, e.y - 0.6), yaw, [1.3, K + 1.5, 3.7], mul(s, 1.04)); stone_box(&mut m, f(0.2, k * (O + W) * 0.5, e.y + K + 0.9), yaw, [1.7, 0.3, 4.1], mul(s, 1.1)); }
        water([f(0.0, -W, e.y), f(0.0, W, e.y), f(2.2, W, e.y - 0.05), f(2.2, -W, e.y - 0.05)], UP, [run, run + 2.2], 0.25);
    }
    for b in &c.bridges { let q = span(b); m.add(&q, Xf::yaw([b.at[0] - o[0], 0., b.at[2] - o[2]], b.yaw, [1.; 3])); }
    (m, w, o)
}
/// Height of the roadway at x along the street.
fn deck(b: &Bridge, x: f32) -> f32 { let t = x / 10.0; let base = mix(b.ends[0], b.ends[1], t * 0.5 + 0.5); let k = 0.5 + 0.5 * (t * TAU * 0.5).cos(); mix(base, b.crown, k) }
const HALF_WAY: f32 = 3.9;
/// Humped street bridge; the street runs along X, the water along Z.
fn span(b: &Bridge) -> Mesh {
    let mut m = Mesh::default();
    let s = mul(castle_stone(), 1.0);
    const N: usize = 20;
    let xs = |i: usize| -10.0 + 20.0 * i as f32 / N as f32;
    let soffit = |x: f32| { let t = (x / W).clamp(-1.0, 1.0); b.y + 0.25 + (b.crown - 0.60 - b.y - 0.25) * (1.0 - t * t).sqrt() };
    for i in 0..N {
        let (x0, x1) = (xs(i), xs(i + 1));
        let (y0, y1) = (deck(b, x0), deck(b, x1));
        let up = norm([y0 - y1, x1 - x0, 0.]);
        m.mat = RUBBLE;
        let q = |x: f32| [x / kit::STONE_M, 0.0];
        let k = m.pos.len() as u32;
        for (x, y, z) in [(x0, y0, -HALF_WAY), (x1, y1, -HALF_WAY), (x1, y1, HALF_WAY), (x0, y0, HALF_WAY)] { m.v([x, y, z], up, [q(x)[0], z / kit::STONE_M], G0, mul(s, 0.86)); }
        face(&mut m, k, k + 1, k + 2); face(&mut m, k, k + 2, k + 3);
        m.mat = STONES;
        for e in [-1.0f32, 1.0] {
            let z = e * HALF_WAY;
            let foot = |x: f32| if x.abs() < W - 0.01 { soffit(x) } else { b.y - 2.5 };
            // the faces are cut where the arch springs
            for (a, c) in cut(x0, x1) { let mid = (a + c) * 0.5; let (fa, fc) = if mid.abs() < W { (soffit(a), soffit(c)) } else { (foot(mid), foot(mid)) }; f4(&mut m, [[a, fa, z], [c, fc, z], [c, deck(b, c) + 0.8, z], [a, deck(b, a) + 0.8, z]], [0., 0., e], [mul(s, 0.85), mul(s, 0.85), s, s]); }
            f4(&mut m, [[x0, y0 - 0.1, z - e * 0.45], [x1, y1 - 0.1, z - e * 0.45], [x1, y1 + 0.8, z - e * 0.45], [x0, y0 + 0.8, z - e * 0.45]], [0., 0., -e], [mul(s, 0.8), mul(s, 0.8), s, s]);
            m.mat = ROCK;
            let l = (x1 - x0).hypot(y1 - y0);
            kit::block(&mut m, Xf { x: [(x1 - x0) / l, (y1 - y0) / l, 0.], y: up, z: [0., 0., 1.], o: [(x0 + x1) * 0.5, (y0 + y1) * 0.5 + 0.8, z - e * 0.22] }, [l * 0.99, 0.22, 0.72], 0.03, 0.0, mul(s, 0.95 + 0.2 * hashf(i as i32, e as i32, 456)), 1, i as u32);
            m.mat = STONES;
        }
    }
    // vault and its ring of cut stones
    const V: usize = 12;
    let p = |k: usize| { let a = k as f32 / V as f32 * TAU * 0.5; let x = -a.cos() * W; [x, soffit(x)] };
    for k in 0..V {
        let (a, c) = (p(k), p(k + 1));
        m.mat = STONES;
        f4(&mut m, [[a[0], a[1], -HALF_WAY], [c[0], c[1], -HALF_WAY], [c[0], c[1], HALF_WAY], [a[0], a[1], HALF_WAY]], norm([-(a[0] + c[0]) * 0.3, -1.0, 0.]), [mul(s, 0.55); 4]);
        m.mat = ROCK;
        let n = norm([(a[0] + c[0]) * 0.5 / W, (a[1] + c[1]) * 0.5 - b.y - 0.1, 0.]);
        let col = mul(s, 1.0 + 0.16 * hashf(k as i32, 1, 457));
        for e in [-1.0f32, 1.0] { let z = e * (HALF_WAY + 0.07); f4(&mut m, [[a[0], a[1], z], [c[0], c[1], z], [c[0] + n[0] * 0.5, c[1] + n[1] * 0.5, z], [a[0] + n[0] * 0.5, a[1] + n[1] * 0.5, z]], [0., 0., e], [col; 4]); }
    }
    for e in [-1.0f32, 1.0] { for x in [-9.6f32, -3.4, 3.4, 9.6] { let y = deck(b, x); stone_box(&mut m, [x, b.y - 2.0, e * (HALF_WAY - 0.18)], 0.0, [0.95, y - b.y + 3.25, 0.95], mul(s, 1.04)); stone_box(&mut m, [x, y + 1.25, e * (HALF_WAY - 0.18)], 0.0, [1.2, 0.2, 1.2], mul(s, 1.12)); } }
    m
}
fn cut(a: f32, b: f32) -> Vec<P2> { let mut v = vec![a]; for x in [-W, W] { if x > a + 1e-3 && x < b - 1e-3 { v.push(x); } } v.push(b); v.windows(2).map(|q| (q[0], q[1])).collect() }

/// What one walks on and against: (boxes, place, heading).
pub fn solid(c: &Canal) -> Vec<(Vec<Bx>, V3, f32)> {
    let mut o = vec![];
    let n = c.st.len();
    let mut i = 0;
    while i + 1 < n {
        let (a, b) = (&c.st[i], &c.st[i + 1]);
        let at = [(a.p.0 + b.p.0) * 0.5, a.y, (a.p.1 + b.p.1) * 0.5];
        // under a bridge the road has the say
        let road = c.bridges.iter().any(|q| dist((q.at[0], q.at[2]), at[0], at[2]) < HALF_WAY + 0.8);
        let tank = dist((c.tail[0], c.tail[2]), at[0], at[2]) < TANK.1;
        if !road && !tank { o.push((vec![Bx::span([-O, -9.0, -1.05], [-W, K + 0.2, 1.05]), Bx::span([W, -9.0, -1.05], [O, K + 0.2, 1.05])], at, a.d.0.atan2(a.d.1))); }
        i += 1;
    }
    for (t, (p, yaw)) in [(c.head, c.yaw[0]), (c.tail, c.yaw[1])].into_iter().enumerate() {
        let (w, l) = TANK;
        let mut v = vec![];
        for e in [-1.0f32, 1.0] { v.push(Bx::span([e * (w - 0.55), -9., -l], [e * (w + 0.55), K + 0.26, l])); v.push(Bx::span([e * W, -9., l - 0.55], [e * w, K + 0.26, l + 0.55])); if t == 1 { v.push(Bx::span([e * W, -9., -l - 0.55], [e * w, K + 0.26, -l + 0.55])); } }
        if t == 0 { v.push(Bx::span([-w - 1.5, -9., -l - 1.1], [w + 1.5, c.back + 0.5, -l + 0.3])); }
        o.push((v, p, yaw));
    }
    for b in &c.bridges {
        let mut v = vec![];
        for i in 0..40 { let (x0, x1) = (-10.0 + 0.5 * i as f32, -9.5 + 0.5 * i as f32); let y = deck(b, (x0 + x1) * 0.5); let lo = if x1 <= -W || x0 >= W { b.y - 3.0 } else { y - 0.5 }; v.push(Bx::span([x0, lo, -HALF_WAY], [x1, y, HALF_WAY])); for e in [-1.0f32, 1.0] { v.push(Bx::span([x0, y - 0.3, e * (HALF_WAY - 0.45)], [x1, y + 0.95, e * HALF_WAY])); } }
        o.push((v, b.at, b.yaw));
    }
    o
}
