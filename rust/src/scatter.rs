//! Decides where everything goes. Pure data, runs on the loader thread.
use crate::mesh::*;
use crate::noise::*;
use crate::tour::Lane;
use crate::world::*;
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy)]
pub struct TreeAt { pub p: V3, pub s: f32, pub yaw: f32, pub kind: u8 }

/// One instanced batch: transform plus custom data.
#[derive(Default)]
pub struct Batch { pub at: Vec<(Xf, [f32; 4])> }

#[derive(Default)]
pub struct Layout {
    pub trees: Vec<TreeAt>,
    pub houses: [Batch; 3],
    pub towers: Batch,
    pub rocks: [Batch; 3],
    pub crystals: [Batch; 3],
    pub lotus: Batch,
    pub pads: Batch,
    pub motes: Batch,
    pub arches: [Batch; 3],
    pub clouds: Vec<[f32; 12]>,
    pub falls: Vec<(Vec<V3>, V3, f32)>,
    pub castle: V3,
    pub ferns: Batch,
    pub ships: Batch,
    pub ruin: (V3, f32),
    pub bridge: (V3, f32, f32),
    pub solids: crate::solids::Solids,
}

pub fn build(w: &World) -> Layout {
    let mut l = Layout::default();
    let lane = Lane::new();
    trees(w, &mut l, &lane);
    town(w, &mut l);
    landmarks(w, &mut l, &lane);
    l.clouds = clouds();
    let mut s = crate::solids::Solids::build(&l);
    s.lighthouse([LIGHTHOUSE.0, w.height(LIGHTHOUSE.0, LIGHTHOUSE.1), LIGHTHOUSE.1]);
    l.solids = s;
    l
}

fn trees(w: &World, l: &mut Layout, lane: &Lane) {
    let l_city = (CITY.0 + 60.0, CITY.1);
    let step = 9.5f32;
    let n = (10600.0 / step) as i32;
    l.trees = (0..n * n)
        .into_par_iter()
        .filter_map(|k| {
            let (i, j) = (k % n, k / n);
            let x = i as f32 * step - 5300.0 + hashf(i, j, 1) * step;
            let z = j as f32 * step - 5300.0 + hashf(i, j, 2) * step;
            let y = w.height(x, z);
            if y < 2.4 { return None; }
            let sp = w.splat_at(x, z);
            let r = hashf(i, j, 3);
            let slope = w.slope(x, z);
            let clump = fbm(x / 95.0, z / 95.0, 2, 221);
            let in_city = dist(CITY, x, z) < 600.0;
            let lone = if in_city { 0.0 } else { 0.012 + 0.16 * smooth(0.18, 0.3, clump) };
            let mut p = sp[0] * 0.92 + lone;
            if dist(VILLAGE, x, z) < 300.0 { p = 0.10; }
            if in_city && y > CITY_TOP - 10.0 && dist(l_city, x, z) > 105.0 { p = 0.16 + 0.45 * smooth(0.05, 0.25, clump); }
            // leave room for the mossy arches, fill with undergrowth
            let glade = 1.0 - smooth(380.0, 560.0, dist(OLD_FOREST, x, z));
            p *= 1.0 - 0.45 * glade;
            for (c, rad) in [(TEMPLE, 60.0), (OVERLOOK, 85.0), (LIGHTHOUSE, 45.0), (LAKE, 75.0), (CRYSTAL, 130.0)] {
                if dist(c, x, z) < rad { p = 0.0; }
            }
            if slope > 0.95 || y > 640.0 || r > p { return None; }
            // the guided route gets a glade to fly through
            let ld = lane.dist(x, z);
            if ld < 7.0 + 14.0 * smooth(-0.3, 0.4, fbm(x / 38.0, z / 38.0, 2, 223)) && (ld < 6.0 || hashf(i, j, 8) > 0.3) { return None; }
            let bushy = ld < 15.0;
            let v = hashf(i, j, 4);
            let cold = smooth(120.0, 330.0, y) + 0.35 * fbm(x / 500.0, z / 500.0, 3, 222);
            let kind = if glade > 0.5 { if v < 0.5 { 4 } else if v < 0.8 { 0 } else { 3 } } else if sp[0] < 0.25 {
                if v < 0.35 { 4 } else if v < 0.75 { 0 } else if v < 0.9 { 2 } else { 3 }
            } else if v < cold { 1 } else if v < 0.62 { 0 } else if v < 0.74 { 2 } else if v < 0.88 { 1 } else { 3 };
            let old = 1.0 - smooth(400.0, 900.0, dist(OLD_FOREST, x, z));
            let kind = if bushy { 4 } else { kind };
            let s = (0.7 + 0.65 * hashf(i, j, 5)) * (1.0 + 0.5 * old) * if glade > 0.5 && kind != 4 { 1.35 } else { 1.0 };
            Some(TreeAt { p: [x, y - 0.2, z], s, yaw: hashf(i, j, 6) * TAU, kind })
        })
        .collect();
}

fn town(w: &World, l: &mut Layout) {
    let light = |l: &mut Layout, p: V3, s: f32, r: f32| l.motes.at.push((Xf::at(p), [1.0, s, r, 0.0]));
    // city on the plateau, houses on rings around the castle
    let cc = (CITY.0 + 60.0, CITY.1);
    l.castle = [cc.0, w.height(cc.0, cc.1) - 4.0, cc.1];
    let mut rng = Rng::new(51);
    let mut r = 112.0;
    while r < 640.0 {
        let n = (TAU * r / 13.5) as i32;
        for k in 0..n {
            let a = (k as f32 + rng.s() * 0.18) / n as f32 * TAU;
            // radial streets
            let street = ((a * 7.0 / TAU).fract() - 0.5).abs() < 5.0 / r * 1.2;
            let (x, z) = (cc.0 + a.cos() * (r + rng.s() * 2.0), cc.1 + a.sin() * (r + rng.s() * 2.0));
            let y = w.height(x, z);
            if street || y < CITY_TOP - 12.0 || w.slope(x, z) > 0.85 || rng.f() < 0.07 { continue; }
            if rng.f() < 0.012 + 0.05 * (1.0 - r / 330.0).max(0.0) {
                let s = rng.range(0.7, 1.35);
                l.towers.at.push((Xf::yaw([x, y, z], a, [s, s * rng.range(0.9, 1.5), s]), [0.; 4]));
            } else {
                let s = rng.range(0.8, 1.2) * (1.0 + 0.45 * smooth(0.0, 0.35, fbm(x / 60.0, z / 60.0, 2, 63)));
                let yaw = -a + if rng.f() < 0.7 { 0.0 } else { PI * 0.5 } + rng.s() * 0.12;
                l.houses[rng.u() as usize % 3].at.push((Xf::yaw([x, y, z], yaw, [s, s * rng.range(0.9, 1.3), s]), [0.; 4]));
            }
            if rng.f() < 0.45 { light(l, [x + 6.0, y + 9.0, z + 6.0], 1.3, rng.f()); }
        }
        r += 16.5;
    }
    // village by the river
    for j in -17..=17 {
        for i in -17..=17 {
            let (x, z) = (VILLAGE.0 + i as f32 * 15.5 + rng.s() * 3.5, VILLAGE.1 + j as f32 * 15.5 + rng.s() * 3.5);
            let d = dist(VILLAGE, x, z);
            let keep = 1.0 - d / 250.0 + 0.55 * fbm(x / 70.0, z / 70.0, 2, 231);
            let y = w.height(x, z);
            if keep < 0.12 || y < 5.0 || i % 6 == 0 || j % 7 == 0 { continue; }
            let s = rng.range(0.9, 1.35);
            l.houses[rng.u() as usize % 2].at.push((Xf::yaw([x, y, z], (rng.u() % 4) as f32 * PI * 0.5 + rng.s() * 0.25, [s; 3]), [0.; 4]));
            if rng.f() < 0.6 { light(l, [x + 5.0, y + 4.0, z + 4.0], 1.2, rng.f()); }
        }
    }
    l.towers.at.push((Xf::yaw([VILLAGE.0, w.height(VILLAGE.0, VILLAGE.1), VILLAGE.1], 0.3, [1.3, 1.5, 1.3]), [0.; 4]));
    // farmsteads and their lights over the plain
    for k in 0..900 {
        let (x, z) = (250.0 + (hashf(k, 1, 61) - 0.5) * 3600.0, 300.0 + (hashf(k, 2, 61) - 0.5) * 3400.0);
        let y = w.height(x, z);
        let sp = w.splat_at(x, z);
        if sp[1] < 0.5 || y < 5.0 || dist(VILLAGE, x, z) < 300.0 || fbm(x / 330.0, z / 330.0, 2, 62) < 0.0 { continue; }
        if k % 3 == 0 {
            let s = rng.range(0.95, 1.3);
            l.houses[k as usize % 2].at.push((Xf::yaw([x, y, z], rng.f() * TAU, [s; 3]), [0.; 4]));
        }
        light(l, [x + 6.0, y + 4.0, z], 1.4, rng.f());
    }
    // bridge from the plateau to the overlook foothill
    let d = norm([OVERLOOK.0 - CITY.0, 0.0, OVERLOOK.1 - CITY.1]);
    let at = |t: f32| (CITY.0 + d[0] * t, CITY.1 + d[2] * t);
    // last solid plateau ground, then first solid ground on the far side
    let hh = |t: f32| w.height(at(t).0, at(t).1);
    let t0 = (400..800).rev().map(|k| k as f32).find(|t| hh(*t) > CITY_TOP - 6.0).unwrap_or(600.0);
    let mut t1 = t0 + 220.0;
    while hh(t1) < CITY_TOP - 2.0 && t1 < 1450.0 { t1 += 4.0; }
    let a = at(t0 - 6.0);
    l.bridge = ([a.0, CITY_TOP + 0.6, a.1], d[0].atan2(d[2]), t1 - t0 + 12.0);
}

fn landmarks(w: &World, l: &mut Layout, lane: &Lane) {
    let mut rng = Rng::new(81);
    // rocks: cliffs, shore, highland meadows
    for k in 0..90_000i32 {
        let (x, z) = ((hashf(k, 1, 71) - 0.5) * 10600.0, (hashf(k, 2, 71) - 0.5) * 10600.0);
        let y = w.height(x, z);
        if y < -3.0 || (y > 60.0 && y < 100.0 && dist(CITY, x, z) < 700.0) { continue; }
        let sl = w.slope(x, z);
        let shore = y < 3.0;
        let want = if shore { 0.16 } else if sl > 0.45 && sl < 1.4 { 0.30 } else if y > 100.0 { 0.05 } else { 0.006 };
        if dist(CITY, x, z) < 600.0 || dist(TEMPLE, x, z) < 50.0 || w.splat_at(x, z)[1] > 0.4 && !shore || hashf(k, 3, 71) > want { continue; }
        if lane.dist(x, z) < 6.0 { continue; }
        let big = hashf(k, 4, 71).powi(4);
        let s = 0.9 + 9.0 * big * if sl > 0.4 { 1.0 } else { 0.5 };
        l.rocks[k as usize % 3].at.push((Xf::yaw([x, y - s * 0.15, z], hashf(k, 5, 71) * TAU, [s * rng.range(0.8, 1.4), s * rng.range(0.6, 1.5), s]), [0.; 4]));
    }
    // foreground rocks on the overlook crest
    for k in 0..46 {
        let a = rng.f() * TAU;
        let r = 14.0 + 80.0 * rng.f();
        let (x, z) = (OVERLOOK.0 + a.cos() * r, OVERLOOK.1 + a.sin() * r);
        let s = rng.range(0.4, 2.8);
        l.rocks[k % 3].at.push((Xf::yaw([x, w.height(x, z) - s * 0.2, z], a * 3.0, [s * 1.5, s * 0.7, s]), [0.; 4]));
    }
    // crystals: rooted in the ground, leaning with the slope, each on a skirt of stones
    let normal = |x: f32, z: f32| norm([w.height(x - 3.0, z) - w.height(x + 3.0, z), 6.0, w.height(x, z - 3.0) - w.height(x, z + 3.0)]);
    for k in 0..400 {
        let a = rng.f() * TAU;
        let r = 24.0 + 175.0 * rng.f().sqrt();
        let (x, z) = (CRYSTAL.0 + a.cos() * r, CRYSTAL.1 + a.sin() * r);
        let s = rng.range(0.5, 1.4) * if k % 12 == 0 && r > 70.0 { 3.0 } else { 1.0 };
        if w.slope(x, z) > 1.1 || lane.dist(x, z) < 5.0 + 3.0 * s { continue; }
        let y = w.height(x, z);
        let n = normal(x, z);
        l.crystals[k % 3].at.push((Xf::along([x - n[0] * s, y - 1.1 * s, z - n[2] * s], norm(lerp(n, [0., 1., 0.], 0.45)), [s; 3]), [0.; 4]));
        for q in 0..5 {
            let b = q as f32 / 5.0 * TAU + rng.f();
            let (rx, rz) = (x + b.cos() * 2.6 * s, z + b.sin() * 2.6 * s);
            let rs = s * rng.range(0.7, 1.5);
            l.rocks[q % 3].at.push((Xf::yaw([rx, w.height(rx, rz), rz], b * 4.0, [rs * 1.3, rs, rs]), [0.; 4]));
        }
        l.motes.at.push((Xf::at([x + rng.s() * 12.0, y + rng.range(2.0, 22.0), z + rng.s() * 12.0]), [0.0, 0.5, rng.f(), 0.35]));
    }
    // the stair climbs the bowl away from the route
    let best = (0..36).map(|k| k as f32 / 36.0 * TAU).max_by(|a, b| {
        let f = |a: f32| lane.dist(CRYSTAL.0 + a.cos() * 70.0, CRYSTAL.1 + a.sin() * 70.0).min(90.0) + w.height(CRYSTAL.0 + a.cos() * 125.0, CRYSTAL.1 + a.sin() * 125.0).min(100.0);
        f(*a).total_cmp(&f(*b))
    }).unwrap();
    let rp = (CRYSTAL.0 + best.cos() * 62.0, CRYSTAL.1 + best.sin() * 62.0);
    l.ruin = ([rp.0, w.height(rp.0, rp.1), rp.1], (-best.cos()).atan2(-best.sin()));
    for b in &mut l.crystals { b.at.retain(|(x, _)| dist(rp, x.o[0], x.o[2]) > 26.0); }
    // ferns under the arches, thinning out from the path
    for _ in 0..15000 {
        let a = rng.f() * TAU;
        let r = 560.0 * rng.f().sqrt();
        let (x, z) = (OLD_FOREST.0 + a.cos() * r, OLD_FOREST.1 + a.sin() * r);
        let y = w.height(x, z);
        if y < 3.0 || lane.dist(x, z) < 3.4 || w.slope(x, z) > 0.9 || fbm(x / 22.0, z / 22.0, 2, 83) < -0.05 { continue; }
        let s = rng.range(0.8, 2.3);
        l.ferns.at.push((Xf::yaw([x, y - 0.1, z], a * 9.0, [s; 3]), [0.; 4]));
    }
    // ships in the bay
    for (x, z, yaw) in [(-3250., 1850., 0.8), (-3480., 1500., 2.2), (-1950., 1750., 1.2), (-3650., 700., 0.2), (-3300., -150., -0.7), (-2150., -250., 1.9), (-1900., 260., 0.4), (-4100., 1200., 1.4), (-2700., 2100., -0.4), (-1100., 3900., 1.0), (-3000., 2350., 2.6f32)] {
        if w.height(x, z) < -4.0 { l.ships.at.push((Xf::yaw([x, 0.2, z], yaw, [1.25; 3]), [0.; 4])); }
    }
    // lotus lagoon and mirror lake edge
    for k in 0..5200 {
        let (c, rad) = if k % 6 == 0 { (LAKE, 400.0) } else { (LOTUS, 330.0) };
        let a = rng.f() * TAU;
        let r = rad * rng.f().sqrt();
        let (x, z) = (c.0 + a.cos() * r, c.1 + a.sin() * r);
        let y = w.height(x, z);
        if y > -0.25 { continue; }
        // open channel through the middle of the lagoon
        let lane = ((x - LOTUS.0) * 0.35 + (z - LOTUS.1) + 35.0 * ((x - LOTUS.0) / 60.0).sin()).abs();
        if c == LOTUS && lane < 26.0 || c == LAKE && y < -3.5 || fbm(x / 28.0, z / 28.0, 2, 82) < -0.08 { continue; }
        let s = rng.range(1.0, 2.6);
        l.pads.at.push((Xf::yaw([x, 0.06 + rng.f() * 0.05, z], a * 7.0, [s, 1.0, s]), [0.; 4]));
        if rng.f() < 0.42 {
            let s = rng.range(1.0, 2.6);
            l.lotus.at.push((Xf::yaw([x + rng.s(), 0.35, z + rng.s()], a, [s; 3]), [0.; 4]));
        }
    }
    // fireflies: lagoon, old forest, lake
    for k in 0..2600 {
        let (c, rad, h) = [(LOTUS, 330.0, 16.0), (OLD_FOREST, 420.0, 18.0), (LAKE, 300.0, 12.0)][k % 3];
        let a = rng.f() * TAU;
        let r = rad * rng.f().sqrt();
        let (x, z) = (c.0 + a.cos() * r, c.1 + a.sin() * r);
        let y = w.height(x, z).max(0.0);
        l.motes.at.push((Xf::at([x, y + 1.5 + h * rng.f() * rng.f(), z]), [0.0, 0.42, rng.f(), if k % 3 == 1 { 0.55 } else { 0.0 }]));
    }
    // mossy arches
    for k in 0..360 {
        // most in the old forest, a ring of them shelters the lagoon
        let a = rng.f() * TAU;
        let lag = k % 7 == 0;
        let r = if lag { rng.range(255.0, 370.0) } else { 25.0 + 560.0 * rng.f().sqrt() };
        let c = if lag { LOTUS } else { OLD_FOREST };
        let (x, z) = (c.0 + a.cos() * r, c.1 + a.sin() * r);
        let y = w.height(x, z);
        if y < if lag { 0.6 } else { 4.0 } || w.slope(x, z) > 0.8 { continue; }
        let s = rng.range(0.7, 1.2);
        let yaw = rng.f() * TAU;
        // both feet must stand clear of the route; the span itself may cross high above it
        let (fx, fz) = (yaw.cos() * 20.0 * s, -yaw.sin() * 20.0 * s);
        if [-1.0f32, -0.6, 0.6, 1.0].iter().any(|q| lane.dist(x + fx * q, z + fz * q) < 8.0) || lane.dist(x, z) < 9.0 && !lag && s < 1.0 { continue; }
        l.arches[k % 3].at.push((Xf::yaw([x, y - 1.0, z], yaw, [s; 3]), [0.; 4]));
    }
    // boughs that vault over the path itself, one after another
    let path = crate::tour::plan();
    let mut last = [1e9f32, 0.0];
    for (k, (p, _, _)) in path.iter().enumerate() {
        if dist(OLD_FOREST, p[0], p[1]) > 330.0 || dist((last[0], last[1]), p[0], p[1]) < 33.0 { continue; }
        last = *p;
        let q = path[(k + 2) % path.len()].0;
        // trunk span runs across the direction of travel, never quite square to it
        let yaw = (q[0] - p[0]).atan2(q[1] - p[1]) + rng.s() * 0.35 + if rng.f() < 0.5 { PI } else { 0.0 };
        l.arches[k % 3].at.push((Xf::yaw([p[0] + rng.s() * 2.0, w.height(p[0], p[1]) - 1.0, p[1] + rng.s() * 2.0], yaw, [rng.range(1.0, 1.2); 3]), [0.; 4]));
    }
    // waterfalls off the city plateau
    for (a, wd) in [(0.05f32, 22.0), (0.75, 24.0), (1.5, 36.0), (2.1, 20.0), (5.4, 32.0), (5.95, 24.0), (4.6, 26.0)] {
        let d = [a.cos(), 0.0, a.sin()];
        let mut r = 300.0;
        while w.height(CITY.0 + d[0] * r, CITY.1 + d[2] * r) > CITY_TOP - 14.0 && r < 900.0 { r += 3.0; }
        let mut path = vec![];
        for k in 0..=14 {
            let t = k as f32 / 14.0;
            let rr = r - 9.0 + 30.0 * t.sqrt();
            let p = (CITY.0 + d[0] * rr, CITY.1 + d[2] * rr);
            // walk outward until the sheet hangs in front of the cliff
            let y = CITY_TOP - 6.0 - (CITY_TOP - 5.0) * t * t;
            let mut q = p;
            let mut g = 0.0;
            while w.height(q.0, q.1) > y - 1.0 && g < 160.0 && k > 1 { g += 2.0; q = (p.0 + d[0] * g, p.1 + d[2] * g); }
            path.push([q.0, y, q.1]);
        }
        let foot = path[14];
        for _ in 0..36 { l.motes.at.push((Xf::at([foot[0] + rng.s() * wd, 0.5, foot[2] + rng.s() * wd]), [2.0, 13.0, rng.f(), 0.8])); }
        l.falls.push((path, [-d[2], 0.0, d[0]], wd));
    }
}

/// 12 floats per puff laid out as a MultiMesh transform; the columns are data (see cloud.gdshader).
fn clouds() -> Vec<[f32; 12]> {
    let mut rng = Rng::new(91);
    let mut out = vec![];
    for k in 0..74 {
        let giant = k < 24;
        let (x, z) = if giant {
            let a = k as f32 / 24.0 * TAU + rng.s() * 0.1;
            let r = rng.range(7200.0, 10200.0);
            (a.cos() * r, a.sin() * r)
        } else { (rng.s() * 9500.0, rng.s() * 9500.0) };
        let (wide, tall, base) = if giant { (rng.range(1100.0, 1900.0), rng.range(1200.0, 2600.0), rng.range(350.0, 750.0)) } else { let s = rng.range(0.35, 1.0); (520.0 * s, 330.0 * s, rng.range(780.0, 1250.0)) };
        let lobes: Vec<(f32, f32, f32, f32)> = (0..if giant { 6 } else { 4 }).map(|q| { let a = rng.f() * TAU; let r = if q == 0 { 0.0 } else { rng.range(0.35, 0.95) }; (a.cos() * r, a.sin() * r * 0.7, if q == 0 { 1.0 } else { rng.range(0.28, 0.62) }, rng.range(0.38, 0.6)) }).collect();
        let n = if giant { 170 } else { 62 };
        for i in 0..n {
            let b = lobes[i % lobes.len()];
            // distribute on a dome that stays wide until close to its crown
            let v = rng.f().powf(1.15);
            let a = rng.f() * TAU;
            let bulge = 0.86 + 0.18 * (v * 7.0 + b.0 * 5.0).sin();
            let r = b.3 * (1.0 - v.powf(2.6)).sqrt() * bulge * rng.f().sqrt();
            let size = wide * mix(0.60, 0.40, v) * rng.range(0.7, 1.15) * if giant { 0.85 } else { 1.0 };
            let off = [(b.0 * 0.8 + a.cos() * r) * wide, v * (b.2 * tall - size * 0.3), (b.1 * 0.8 + a.sin() * r) * wide];
            let y = (off[1] / tall).min(1.0);
            // row-major 3x4: columns are offset, (size,height,seed), unused, origin
            out.push([off[0], size, 0.0, x, off[1] + size * 0.22, y, 1.0, base, off[2], rng.f(), 0.0, z]);
        }
    }
    out
}
