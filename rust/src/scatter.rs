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

/// A thing that stands in many places, with its own versions: each mesh is shown up to its distance in metres
/// (measured to the origin) and dissolves into the next. `boxes`: what one bumps into on foot. `tune`: extra shader values.
#[derive(Default)]
pub struct Set { pub name: &'static str, pub lod: Vec<(Mesh, f32)>, pub at: Vec<Xf>, pub boxes: Vec<crate::walk::Bx>, pub chunk: f32, pub shadow: bool, pub tune: Vec<(&'static str, f32)> }

#[derive(Default)]
pub struct Layout {
    pub sets: Vec<Set>,
    /// windmill axles: hub, heading
    pub sails: Vec<(V3, f32)>,
    /// big rocks to fly around: foot, radius, height
    pub crags: Vec<(V3, f32, f32)>,
    pub trees: Vec<TreeAt>,
    pub plots: Vec<crate::town::Plot>,
    pub lamps: Batch,
    pub stalls: [Batch; 3],
    pub wells: Batch,
    pub carts: Batch,
    pub clutter: [Batch; 3],
    pub fish: Vec<(V3, f32, i32, f32)>,
    pub towers: Batch,
    pub rocks: [Batch; 3],
    pub crystals: [Batch; 4],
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
    pub vale: Option<crate::reg_magia::Vale>,
    pub bridge: (V3, f32, f32),
    pub solids: crate::solids::Solids,
    pub walls: crate::walk::Walls,
    pub houses: Vec<crate::town::House>,
    /// set pieces: what, where, facing, how it is drawn
    pub pieces: Vec<(crate::places::Piece, V3, f32, Look)>,
    pub cap: Mesh,
    /// city walls, terraces, churches
    pub works: crate::reg_cidade::Works,
    /// trees that frame a view: kind, foot, yaw of their lean, scale (reg_floresta.rs)
    pub frames: Vec<(u32, V3, f32, f32)>,
}
#[derive(Clone, Copy, PartialEq)]
pub enum Look { Stone, Wood, Tunnel, Near, Far }

pub fn build(w: &World) -> Layout {
    let mut l = Layout::default();
    let lane = Lane::new();
    l.works = crate::reg_cidade::works(&|x, z| w.height(x, z));
    trees(w, &mut l, &lane);
    for (x, z, s) in crate::reg_floresta::MEADOW_FIRS { l.trees.push(TreeAt { p: [x, w.height(x, z), z], s, yaw: x, kind: 1 }); }
    town(w, &mut l);
    crate::reg_vila::sets(w, &mut l);
    landmarks(w, &mut l, &lane);
    crate::reg_litoral::sets(w, &mut l);
    l.frames = crate::reg_floresta::frames(w, &lane);
    l.clouds = clouds();
    // street things need a street: nothing on the face of a cliff
    let flat = |o: V3| { let y = w.height(o[0], o[2]); (0..8).all(|k| { let a = k as f32 * PI / 4.0; (w.height(o[0] + a.cos() * 2.5, o[2] + a.sin() * 2.5) - y).abs() < 2.4 }) };
    let n = |l: &Layout| l.stalls.iter().chain(&l.clutter).map(|b| b.at.len()).sum::<usize>() + l.carts.at.len() + l.wells.at.len() + l.lamps.at.len() + l.works.lines.len();
    let before = n(&l);
    for b in l.stalls.iter_mut().chain(l.clutter.iter_mut()) { b.at.retain(|(x, _)| flat(x.o)); }
    for b in [&mut l.carts, &mut l.wells, &mut l.lamps] { b.at.retain(|(x, _)| flat(x.o)); }
    l.works.lines.retain(|s| flat(s.at));
    if std::env::var_os("OCEAN_COUNTS").is_some() { eprintln!("street things on a cliff, removed: {} of {before}", before - n(&l)); }
    let mut s = crate::solids::Solids::build(&l);
    s.lighthouse([LIGHTHOUSE.0, w.height(LIGHTHOUSE.0, LIGHTHOUSE.1), LIGHTHOUSE.1]);
    pieces(w, &mut l);
    for (p, o, yaw, _) in &l.pieces { s.boxes(*o, *yaw, &p.boxes); }
    l.solids = s;
    l.houses = (0..crate::town::ALL).map(crate::town::house).collect();
    l.walls = walls(&l, w);
    l
}

/// The set pieces of the paintings, each where its painting would have been made.
fn pieces(w: &World, l: &mut Layout) {
    use crate::places::*;
    let n = &w.net;
    let [a, b] = n.bridge;
    let yaw = (b[0] - a[0]).atan2(b[2] - a[2]);
    let back = |p: V3, yaw: f32, d: f32| [p[0] - yaw.sin() * d, p[1], p[2] - yaw.cos() * d];
    l.pieces.push((crate::reg_cidade::gatehouse(), back(a, yaw, 3.4), yaw, Look::Stone));
    l.pieces.push((tunnel(&n.tunnel), n.tunnel.a, n.tunnel.yaw, Look::Tunnel));
    l.cap = cap(&n.tunnel);
    for s in &n.spans { l.pieces.push((span(s[0], s[1]), s[0], (s[1][0] - s[0][0]).atan2(s[1][2] - s[0][2]), Look::Stone)); }
    crate::reg_litoral::pieces(w, l);
    for (k, look) in [(0u8, Look::Near), (1, Look::Far)] { let mut g = crate::reg_magia::gazebo(k); if k > 0 { g.boxes.clear(); } l.pieces.push((g, n.gazebo.0, n.gazebo.1, look)); }
    l.pieces.push((Piece { boxes: crate::reg_vila::igreja::boxes(), ..Default::default() }, n.church.0, n.church.1, Look::Stone));
    for (k, look) in [(0u8, Look::Near), (1, Look::Far)] { let mut g = crate::reg_magia::boat(k); if k > 0 { g.boxes.clear(); } l.pieces.push((g, [BOAT.0, 0.12, BOAT.1], -2.3, look)); }
}
const BOAT_YAW: f32 = -2.3;
/// The old man's boat, in the open channel of the lagoon.
pub const BOAT: P2 = (2716.0, 411.0);

/// Everything he can bump into or stand on while walking.
fn walls(l: &Layout, w: &World) -> crate::walk::Walls {
    use crate::walk::Bx;
    let mut q = crate::walk::Walls::default();
    let bx = |c: V3, s: V3| Bx::span([c[0] - s[0] * 0.5, c[1], c[2] - s[2] * 0.5], [c[0] + s[0] * 0.5, c[1] + s[1], c[2] + s[2] * 0.5]);
    let kits: Vec<u32> = l.houses.iter().enumerate().map(|(k, h)| q.kit(h.boxes.clone(), Some(crate::town::DIM[k]).map(|d| if crate::town::across(k) { (d.0, d.1, d.2, -d.3) } else { d }).filter(|_| k < crate::town::KINDS || crate::town::open(k)))).collect();
    for p in &l.plots { q.place(p.p, p.yaw, kits[p.kind as usize]); }
    let stall = q.kit(vec![bx([0.; 3], [2.7, 1.1, 1.1])], None);
    let cart = q.kit(vec![bx([0., 0., -0.1], [1.75, 1.2, 2.3])], None);
    let well = q.kit(vec![bx([0.; 3], [4.7, 0.8, 1.9]), bx([0.; 3], [1.9, 0.8, 4.7]), bx([0.; 3], [3.5, 0.8, 3.5]), bx([0.; 3], [1.4, 2.6, 1.4])], None);
    let pile = q.kit(vec![bx([0., 0., 0.05], [2.1, 0.9, 0.8])], None);
    let yaw = |x: &Xf| x.z[0].atan2(x.z[2]);
    for b in &l.stalls { for (x, _) in &b.at { q.place(x.o, yaw(x), stall); } }
    for b in &l.clutter { for (x, _) in &b.at { q.place(x.o, yaw(x), pile); } }
    for (x, _) in &l.carts.at { q.place(x.o, yaw(x), cart); }
    for (x, _) in &l.wells.at { q.place(x.o, yaw(x), well); }
    for (x, _) in &l.lamps.at { q.trunk(x.o[0], x.o[2], 0.12, x.o[1] + 3.0); }
    for s in l.sets.iter().filter(|s| !s.boxes.is_empty()) { let id = q.kit(s.boxes.clone(), None); for x in &s.at { q.place(x.o, yaw(x), id); } }
    // bridge deck with parapets, gate towers and steps at both ends
    let (o, a, len) = l.bridge;
    let mut b = vec![bx([0., -3.0, len * 0.5], [11.0, 3.0, len]), bx([-5.2, 0., len * 0.5], [0.8, 1.5, len]), bx([5.2, 0., len * 0.5], [0.8, 1.5, len])];
    let n = (len / 46.0).round() as usize;
    for k in (2..n).step_by(2) { for x in [-5.9f32, 5.9] { b.push(bx([x, 0., len * k as f32 / n as f32], [3.6, 13.0, 4.0])); } }
    for k in 1..9 { let k = k as f32; for z in [-0.2 * k, len + 0.2 * k] { b.push(bx([0., -3.0, z], [11.0, 3.0 - 0.3 * k, 0.5])); } }
    let id = q.kit(b, None);
    q.place(o, a, id);
    for (p, o, yaw, _) in &l.pieces { let id = q.kit(p.boxes.clone(), None); q.place(*o, *yaw, id); }
    for (n, list) in [("church", &l.works.churches), ("step", &l.works.steps), ("stair", &l.works.steps), ("wall", &l.works.wall), ("tower", &l.works.towers), ("bed", &l.works.beds)] { let id = q.kit(crate::reg_cidade::solid(n), None); for s in list { if (n == "stair") == (s.kind == 2) { q.place(s.at, s.yaw, id); } } }
    for (k, n) in ["manor0", "manor1", "manor2"].into_iter().enumerate() { let id = q.kit(crate::reg_cidade::solid(n), None); for s in l.works.manors.iter().filter(|s| s.kind as usize == k) { q.place(s.at, s.yaw, id); } }
    if let Some((at, yaw)) = l.works.cross { let id = q.kit(crate::reg_cidade::solid("cross"), None); q.place(at, yaw, id); }
    for c in crate::canais::all() { for (b, at, yaw) in crate::canais::solid(c) { let id = q.kit(b, None); q.place(at, yaw, id); } }
    for b in crate::bases::all(w) { let id = q.kit(b.solid(), None); q.place(b.at, b.yaw, id); }
    // the castle's outer drum, eight slabs across one another, and the two towers of its gate
    let k = crate::reg_cidade::CASTLE_K;
    let drum = q.kit(vec![bx([0., -30.0, 0.], [170.0 * k, 58.0 * k, 23.0 * k])], None);
    for j in 0..12 { q.place(l.castle, crate::reg_cidade::CASTLE_YAW + j as f32 * PI / 12.0, drum); }
    let id = q.kit([-12.5f32, 12.5].map(|x| bx([x * k, -20.0, 85.0 * k], [13.5 * k, 60.0, 13.5 * k])).into_iter().chain([bx([0., -20.0, 84.0 * k], [14.0 * k, 50.0, 6.0 * k])]).collect(), None);
    q.place(l.castle, crate::reg_cidade::CASTLE_YAW, id);
    // temple: stepped platform and columns
    let ya = (TEMPLE.0 - TWIN.0).atan2(TEMPLE.1 - TWIN.1);
    let mut b: Vec<Bx> = (0..5).map(|k| { let k = k as f32; bx([0., -10.0, 0.], [48.0 + 2.0 * k, 10.0 - 0.4 * k, 40.0 + 2.0 * k]) }).collect();
    b.push(bx([0., -9.0, 0.], [46.0, 9.4, 38.0]));
    for x in [-19.0f32, -6.6, 6.6, 19.0] { for z in [-15.0f32, 0.0, 15.0] { if z != 0.0 || x.abs() > 10.0 { b.push(bx([x, 0., z], [5.3, 15.0, 5.3])); } } }
    for x in [-12.9f32, 12.9] { b.push(bx([x, 0., -15.0], [8.0, 2.2, 2.5])); }
    let id = q.kit(b, None);
    q.place([TEMPLE.0, w.height(TEMPLE.0, TEMPLE.1) + 1.5, TEMPLE.1], ya, id);
    // the stair of the crystal bowl
    let id = q.kit(l.vale.as_ref().map_or(vec![], |v| v.boxes.clone()), None);
    q.place(l.ruin.0, l.ruin.1, id);
    for b in &l.crystals { for (x, _) in &b.at { let k = dot(x.y, x.y).sqrt(); if k < 1.1 { q.trunk(x.o[0], x.o[2], 1.5 * k, x.o[1] + 6.0 * k); } } }
    // trunks
    for t in &l.trees { let r = [0.62f32, 0.36, 0.28, 0.48, 0.0][t.kind as usize] * t.s; if r > 0.0 { q.trunk(t.p[0], t.p[2], r, t.p[1] + 5.0); } }
    for (k, b) in l.arches.iter().enumerate() {
        let seed = k as u32 + 1;
        let (path, _) = crate::old_wood::arch_path(seed, &mut crate::old_wood::arch_rng(seed));
        for (x, _) in &b.at { let s = x.y[1]; for (p, r) in &path {
            let c = x.p(*p);
            let g = w.height(c[0], c[2]);
            if c[1] - r * s < g + 1.9 && c[1] + r * s > g + 0.3 { q.trunk(c[0], c[2], r * s * 0.85, c[1] + r * s); }
        } }
    }
    for (kind, o, yaw, s) in &l.frames {
        let x = Xf::yaw(*o, *yaw, [*s; 3]);
        for (p, r) in crate::reg_floresta::cliff_run(*kind) {
            let c = x.p(p);
            let g = w.height(c[0], c[2]);
            if c[1] - r * s < g + 1.9 && c[1] + r * s > g + 0.3 { q.trunk(c[0], c[2], r * s * 0.85, c[1] + r * s); }
        }
    }
    q.trunk(LIGHTHOUSE.0, LIGHTHOUSE.1, 7.6, w.height(LIGHTHOUSE.0, LIGHTHOUSE.1) + 30.0);
    q.trunk(LAKE.0, LAKE.1, 8.0, w.height(LAKE.0, LAKE.1) + 7.0);
    q.trunk(LAKE.0, LAKE.1, 5.4, w.height(LAKE.0, LAKE.1) + 45.0);
    q
}

pub const UNDER: usize = 11;
/// Side of a tile of undergrowth, metres.
pub const UNDER_TILE: f32 = 12.6;
/// What grows on one tile of the forest floor: kind and transform. Same seed, same place, every time.
pub fn undergrowth(w: &World, ti: i32, tj: i32) -> Vec<(u8, Xf)> {
    let mut out = vec![];
    const S: f32 = UNDER_TILE / 6.0;
    for j in tj * 6..tj * 6 + 6 { for i in ti * 6..ti * 6 + 6 {
        let (x, z) = ((i as f32 + hashf(i, j, 301)) * S, (j as f32 + hashf(i, j, 302)) * S);
        let y = w.height(x, z);
        if y < 1.6 || y > 640.0 { continue; }
        if w.net.edge(x, z) < 1.2 || w.net.tunnel.over(x, z).is_some() || [(w.net.terrace, 14.5), (w.net.gazebo, 7.0), (w.net.church, 14.0)].iter().any(|(s, r)| dist((s.0[0], s.0[2]), x, z) < *r) { continue; }
        let sp = w.splat_at(x, z);
        let old = 1.0 - smooth(400.0, 600.0, dist(OLD_FOREST, x, z));
        let wood = sp[0].max(old);
        let v = hashf(i, j, 303);
        // drifts of one kind, not an even sprinkle
        let drift = fbm(x / 11.0, z / 11.0, 2, 304) + 0.5;
        let pick = |t: &[(f32, usize)]| { let mut a = 0.0; for (p, k) in t { a += p; if v < a { return Some(*k); } } None };
        let k = if sp[2] > 0.45 || w.slope(x, z) > 0.9 { None } else if old > 0.5 {
            pick(&[(0.50 * smooth(0.15, 0.55, drift), 0), (0.16, 1), (0.14 * smooth(0.45, 0.6, drift), 5), (0.05, 4), (0.022, 6), (0.03, 3), (0.05, 9), (0.05, 10)])
        } else if wood > 0.40 {
            if y > 170.0 + 90.0 * fbm(x / 90.0, z / 90.0, 2, 305) { pick(&[(0.26 * smooth(0.3, 0.6, drift), 0), (0.10, 1), (0.05, 4), (0.05, 8), (0.02, 6), (0.022, 7), (0.05, 9)]) }
            else { pick(&[(0.17 * smooth(0.3, 0.6, drift), 0), (0.15, 1), (0.30 * smooth(0.5, 0.65, drift), 2), (0.09, 3), (0.05, 4), (0.012, 6), (0.018, 7), (0.03, 9)]) }
        } else if sp[1] < 0.25 && drift > 0.62 && !((dist(CITY, x, z) < 680.0 || dist(VILLAGE, x, z) < 250.0) && crate::town::street(x, z) < 4.2) { pick(&[(0.05, 1), (0.09, 3), (0.06, 2)]) } else { None };
        let Some(k) = k else { continue };
        // nothing long or wide lies across a path
        if matches!(k, 6 | 7 | 11) && (0..8).any(|q| { let (s, c) = (q as f32 * TAU / 8.0).sin_cos(); w.splat_at(x + c * 4.5, z + s * 4.5)[2] > 0.2 }) { continue; }
        let s = 0.7 + 0.7 * hashf(i, j, 306);
        let s = match k { 9 => s * 0.4, 11 => 0.8 + 1.5 * (s - 0.7), _ => s };
        out.push((k as u8, Xf::yaw([x, y - 0.04, z], hashf(i, j, 307) * TAU, [s; 3])));
    } }
    out
}

fn trees(w: &World, l: &mut Layout, lane: &Lane) {
    let works = l.works.clone();
    let l_city = (CITY.0 + 60.0, CITY.1);
    let step = 9.5f32;
    let n = (10600.0 / step) as i32;
    let mut taken: std::collections::HashMap<(i32, i32), Vec<&crate::town::Plot>> = Default::default();
    for p in &w.plots { for j in -1..=1 { for i in -1..=1 { taken.entry(((p.p[0] / 12.0).floor() as i32 + i, (p.p[2] / 12.0).floor() as i32 + j)).or_default().push(p); } } }
    l.trees = (0..n * n)
        .into_par_iter()
        .filter_map(|k| {
            let (i, j) = (k % n, k / n);
            let x = i as f32 * step - 5300.0 + hashf(i, j, 1) * step;
            let z = j as f32 * step - 5300.0 + hashf(i, j, 2) * step;
            let y = w.height(x, z);
            // tall trees stand round the lagoon like a curtain, down to the water
            let curtain = (1.0 - smooth(330.0, 430.0, dist(LOTUS, x, z))) * smooth(0.5, 1.2, y);
            if y < 2.4 && curtain <= 0.0 { return None; }
            let sp = w.splat_at(x, z);
            let r = hashf(i, j, 3);
            let slope = w.slope(x, z);
            let clump = fbm(x / 95.0, z / 95.0, 2, 221);
            let in_city = dist(CITY, x, z) < 600.0;
            let lone = if in_city { 0.0 } else { 0.012 + 0.16 * smooth(0.18, 0.3, clump) };
            let mut p = sp[0] * 0.92 + lone;
            let village = dist(VILLAGE, x, z) < 250.0;
            if village { p = 0.20 + 0.55 * smooth(0.0, 0.22, clump); }
            if in_city && y > CITY_TOP - 10.0 && dist(l_city, x, z) > 118.0 { p = 0.34 + 0.45 * smooth(0.05, 0.25, clump); }
            if (village || in_city) && crate::town::street(x, z) < 6.0 { return None; }
            if in_city && crate::reg_cidade::taken(&works, x, z, 2.5) { return None; }
            // leave room for the mossy arches, fill with undergrowth
            let glade = 1.0 - smooth(380.0, 560.0, dist(OLD_FOREST, x, z));
            p *= 1.0 - 0.45 * glade;
            for (c, rad) in [(TEMPLE, 60.0), (OVERLOOK, 85.0), (LIGHTHOUSE, 45.0), (LAKE, 75.0), (CRYSTAL, 130.0)] {
                if dist(c, x, z) < rad { p = 0.0; }
            }
            p = p.max(0.95 * curtain);
            if slope > 0.95 + 0.6 * curtain || y > 640.0 || r > p { return None; }
            if w.net.edge(x, z) < 3.2 || w.net.tunnel.over(x, z).is_some() { return None; }
            // the terrace looks out over the bay: nothing tall between it and the city
            let t = (w.net.terrace.0[0], w.net.terrace.0[2]);
            let (d, a, b) = (dist(t, x, z), (x - t.0, z - t.1), (CITY.0 - t.0, CITY.1 - t.1));
            if d < 250.0 && a.0 * b.0 + a.1 * b.1 > 25.0f32.to_radians().cos() * d * b.0.hypot(b.1) { return None; }
            if [w.net.terrace, w.net.gazebo, w.net.church].iter().any(|s| dist((s.0[0], s.0[2]), x, z) < 19.0) { return None; }
            if taken.get(&((x / 12.0).floor() as i32, (z / 12.0).floor() as i32)).map_or(false, |v| v.iter().any(|p| crate::town::covers(p, x, z, 2.2))) { return None; }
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
            // small round trees and bushes in town yards
            let kind = if (village || in_city) && y > 10.0 && kind == 3 { 4 } else { kind };
            let kind = if curtain > 0.4 && kind == 4 && !bushy { 0 } else { kind };
            let s = (0.7 + 0.65 * hashf(i, j, 5)) * (1.0 + 0.75 * curtain) * if village || in_city { 0.62 } else { 1.0 } * (1.0 + 0.5 * old) * if glade > 0.5 && kind != 4 { 1.35 } else { 1.0 };
            Some(TreeAt { p: [x, y - 0.2, z], s, yaw: hashf(i, j, 6) * TAU, kind })
        })
        .collect();
    for (k, (p, s)) in crate::reg_cidade::alley(w).into_iter().enumerate() { l.trees.push(TreeAt { p, s, yaw: k as f32 * 2.4, kind: if k % 5 == 3 { 2 } else { 0 } }); }
}

fn town(w: &World, l: &mut Layout) {
    let light = |l: &mut Layout, p: V3, s: f32, r: f32| l.motes.at.push((Xf::at(p), [1.0, s, r, 0.0]));
    let cc = (CITY.0 + 60.0, CITY.1);
    l.castle = [cc.0, w.height(cc.0, cc.1), cc.1];
    let mut rng = Rng::new(51);
    l.plots = w.plots.clone();
    // lights of the windows seen from afar, clutter by the walls
    for p in &w.plots {
        let f = [p.yaw.sin(), p.yaw.cos()];
        let (wd, d, h, _) = crate::town::DIM[p.kind as usize];
        // the city wakes in quarters: clusters of lit windows, dark streets between
        let lit = if dist(CITY, p.p[0], p.p[2]) < 700.0 { if fbm(p.p[0] / 48.0, p.p[2] / 48.0, 2, 425) > 0.10 { 0.5 } else { 0.02 } } else { 0.45 };
        let town_light = l.motes.at.len();
        if rng.f() < lit { light(l, [p.p[0] + f[0] * (d * 0.5 + 0.8), p.p[1] + h * 0.6, p.p[2] + f[1] * (d * 0.5 + 0.8)], 1.1, rng.f()); }
        if dist(CITY, p.p[0], p.p[2]) < 700.0 { for m in &mut l.motes.at[town_light..] { m.1[0] = 1.2; } }
        if rng.f() < 0.45 {
            let q = wd * 0.5 + 0.55;
            let c = rng.u() as usize % 3;
            let (x, z) = (p.p[0] + f[1] * q + f[0] * d * 0.3, p.p[2] - f[0] * q + f[1] * d * 0.3);
            l.clutter[c].at.push((Xf::yaw([x, w.height(x, z) - 0.03, z], p.yaw + PI * 0.5, [1.; 3]), [0.; 4]));
        }
    }
    // along the streets: lamps at the kerb, stalls and carts on the squares, towers in the yards
    for (t, pl) in crate::town::PLANS.iter().enumerate() {
        let n = (pl.rmax / 3.0) as i32;
        for j in -n..=n { for i in -n..=n {
            let (x, z) = (pl.c.0 + i as f32 * 3.0 + (hashf(i, j, 41) - 0.5) * 2.0, pl.c.1 + j as f32 * 3.0 + (hashf(i, j, 42) - 0.5) * 2.0);
            let y = w.height(x, z);
            let r = dist(pl.c, x, z);
            if r > pl.rmax || t == 0 && (y < CITY_TOP - 11.0 || r < 112.0) || y < 4.0 { continue; }
            let rd = pl.road(x, z);
            let v = hashf(i, j, 43);
            if t == 0 && crate::canais::near(x, z).0 < 8.0 { continue; }
            let clear = |g: f32| !w.plots.iter().any(|p| (p.p[0] - x).abs() < 14.0 && (p.p[2] - z).abs() < 14.0 && crate::town::covers(p, x, z, g));
            // which way the street lies
            let toward = || { let e = 0.6; let (gx, gz) = (pl.road(x + e, z) - pl.road(x - e, z), pl.road(x, z + e) - pl.road(x, z - e)); (-gx).atan2(-gz) };
            if (2.5..3.1).contains(&rd) && v < 0.075 && clear(0.7) {
                l.lamps.at.push((Xf::yaw([x, y - 0.02, z], toward() - PI * 0.5, [1.; 3]), [0.; 4]));
                light(l, [x, y + 2.6, z], if t == 0 { 0.55 } else { 1.0 }, 0.5);
                if t == 0 { l.motes.at.last_mut().unwrap().1[0] = 1.4; }
            } else if rd < 2.6 && rd > 1.8 && v > if t == 0 { 0.994 } else { 0.985 } && clear(1.6) {
                if hashf(i, j, 44) < 0.7 { l.stalls[(v * 9999.0) as usize % 3].at.push((Xf::yaw([x, y - 0.03, z], toward(), [1.; 3]), [0.; 4])); }
                else { l.carts.at.push((Xf::yaw([x, y - 0.03, z], hashf(i, j, 45) * TAU, [1.; 3]), [0.; 4])); }
            }
        } }
        // fountains
        let sq: Vec<(f32, f32)> = if t == 1 { vec![pl.c] } else { (0..5).map(|k| { let a = k as f32 / 5.0 * TAU + 1.05; (pl.c.0 + a.cos() * 120.0, pl.c.1 + a.sin() * 120.0) }).collect() };
        for (x, z) in sq { if w.plots.iter().all(|p| !crate::town::covers(p, x, z, 2.6)) { l.wells.at.push((Xf::at([x, w.height(x, z), z]), [0.; 4])); } }
    }
    l.works.beds = crate::reg_cidade::beds(w, &l.works);
    for (what, at, yaw) in crate::reg_cidade::market(w) { let x = (Xf::yaw(at, yaw, [1.; 3]), [0.; 4]); match what { 0..=2 => l.stalls[what as usize].at.push(x), 3 => l.carts.at.push(x), 4 => l.wells.at.push(x), _ => l.works.cross = Some((at, yaw)) } }
    for (tree, p, s, a) in crate::reg_cidade::crags(w, &l.works) { if tree { l.trees.push(TreeAt { p, s, yaw: a, kind: 4 }); } else { l.rocks[(a * 7.0) as usize % 3].at.push((Xf::yaw(p, a, [s * 1.4, s, s]), [0.; 4])); } }
    // bridge from the city gate to the tunnel
    let [a, b] = w.net.bridge;
    l.bridge = (a, (b[0] - a[0]).atan2(b[2] - a[2]), dist((a[0], a[2]), b[0], b[2]));
}

fn landmarks(w: &World, l: &mut Layout, lane: &Lane) {
    let mut rng = Rng::new(81);
    crate::reg_litoral::rocks(w, l, lane);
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
        let lean = Xf::along([x - n[0] * s, y - 0.25 * s, z - n[2] * s], norm(lerp(n, [0., 1., 0.], 0.45)), [s * 1.3; 3]);
        let (sn, cs) = (k as f32 * 2.4).sin_cos();
        l.crystals[k % 4].at.push((Xf { x: add(mul(lean.x, cs), mul(lean.z, -sn)), z: add(mul(lean.x, sn), mul(lean.z, cs)), ..lean }, [0.; 4]));
        for q in 0..2 {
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
    let f = Xf::yaw(l.ruin.0, l.ruin.1, [1.; 3]);
    let v = crate::reg_magia::vale(&|x, z| { let p = f.p([x, 0., z]); w.height(p[0], p[2]) - l.ruin.0[1] });
    // nothing grows at random where the hall stands
    let inside = |o: V3, r: f32| { let d = sub(o, l.ruin.0); let (x, z) = (dot(d, f.x), dot(d, f.z)); x.abs() < 27.0 + r && z > -50.0 - r && z < 46.0 + r };
    for b in &mut l.crystals { b.at.retain(|(x, _)| !inside(x.o, 2.0 * dot(x.x, x.x).sqrt())); }
    for b in &mut l.rocks { b.at.retain(|(x, _)| !inside(x.o, 0.0)); }
    for (k, p, a, s) in &v.crystals { l.crystals[*k].at.push((Xf::yaw(sub(f.p(*p), [0., 0.15 * s, 0.]), l.ruin.1 + a, [*s; 3]), [0.; 4])); }
    l.vale = Some(v);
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
        let s = rng.range(1.3, 3.6);
        if dist(BOAT, x, z) < 6.0 { continue; }
        l.pads.at.push((Xf::yaw([x, 0.06 + rng.f() * 0.05, z], a * 7.0, [s, 1.0, s]), [0.; 4]));
        // the far banks are a field of blossoms
        let bank = if c == LOTUS { smooth(26.0, 90.0, lane) } else { 0.0 };
        if rng.f() < 0.42 + 0.45 * bank {
            let s = rng.range(1.0, 2.6);
            l.lotus.at.push((Xf::yaw([x + rng.s(), 0.15 + 0.55 * rng.f() * s * 0.5, z + rng.s()], a, [s; 3]), [0.; 4]));
        }
    }
    // big blossoms ahead of the boat: turn from the bow, distance, size
    for (k, (a, d, s)) in [(0.10f32, 9.2f32, 1.9f32), (-0.34, 8.3, 1.5), (0.52, 8.6, 1.7), (-0.70, 10.4, 2.2), (0.95, 10.8, 2.0), (0.28, 11.8, 1.6), (-1.15, 9.0, 1.4)].into_iter().enumerate() {
        let t = -2.3 + PI + a;
        let (x, z) = (BOAT.0 + t.sin() * d, BOAT.1 + t.cos() * d);
        if w.height(x, z) > -0.25 { continue; }
        l.lotus.at.push((Xf::yaw([x, 0.12 + 0.1 * s, z], k as f32 * 1.7, [s; 3]), [0.; 4]));
        for q in 0..2 { let b = k as f32 * 2.1 + q as f32 * 2.6; let r = s * 1.25; l.pads.at.push((Xf::yaw([x + b.cos() * r, 0.07 + 0.02 * q as f32, z + b.sin() * r], b * 3.0, [s * (0.95 - 0.25 * q as f32), 1.0, s * (0.95 - 0.25 * q as f32)]), [0.; 4])); }
    }
    // shoals: centre, roaming radius, how many, body scale
    for (c, rad, n, tries, s) in [(LOTUS, 230.0, 14, 60, 1.0f32), (LAKE, 300.0, 12, 60, 1.2), (CITY, 1150.0, 14, 40, 2.6), (LIGHTHOUSE, 700.0, 22, 24, 2.0), (OVERLOOK, 1100.0, 16, 50, 1.8), (VILLAGE, 900.0, 9, 260, 0.9)] {
        for _ in 0..tries {
            let a = rng.f() * TAU;
            let r = rad * rng.f().sqrt();
            let (x, z) = (c.0 + a.cos() * r, c.1 + a.sin() * r);
            // enough water all round the swim
            let deep = (0..6).map(|k| { let b = k as f32 * 1.05; w.height(x + b.cos() * 6.0, z + b.sin() * 6.0) }).fold(w.height(x, z), f32::max);
            if deep > -1.0 { continue; }
            l.fish.push(([x, (deep * 0.45).max(-0.75 - 0.3 * s), z], rng.range(3.0, 5.5), n, s * rng.range(0.8, 1.2)));
        }
    }
    // a few always patrol the lake shore, where people stand
    for k in 0..12 {
        let a = k as f32 * TAU / 12.0 + PI * 0.5;
        let Some(r) = (20..300).map(|r| r as f32).find(|r| w.height(LAKE.0 + a.cos() * r, LAKE.1 + a.sin() * r) < -1.6) else { continue };
        let r = r + 4.0;
        l.fish.push(([LAKE.0 + a.cos() * r, -0.7, LAKE.1 + a.sin() * r], 3.0, 9, 1.2));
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
    // waterfalls off the city plateau: each leaves the spout of its canal
    for c in crate::canais::all() {
        let e = c.st[c.st.len() - 1];
        let wd = c.fall * 0.62;
        let d = crate::canais::way(c, &|x, z| w.height(x, z));
        let d = [d.0, 0.0, d.1];
        let mut path = vec![[e.p.0 + e.d.0 * 1.6, e.y + 0.02, e.p.1 + e.d.1 * 1.6]];
        let mut out = 2.4f32;
        // over the rock to the very edge
        let mut lip = e.y;
        while out < 60.0 { let g = w.height(e.p.0 + d[0] * out, e.p.1 + d[2] * out); if g < lip - 4.0 { break; } lip = lip.min(g + 0.45); path.push([e.p.0 + d[0] * out, lip, e.p.1 + d[2] * out]); out += 2.0; }
        let brink = out;
        for k in 1..=44 {
            let t = k as f32 / 44.0;
            let y = lip - (lip + 1.0) * t.powf(1.6);
            // the sheet hangs in front of the cliff over its whole width, and never swings back
            out = out.max(brink + 10.0 * t.sqrt());
            let wide = mix(5.0, wd, t);
            let open = |g: f32| [-0.6f32, 0.0, 0.6].iter().all(|q| w.height(e.p.0 + d[0] * g - d[2] * q * wide, e.p.1 + d[2] * g + d[0] * q * wide) < y - 0.5);
            let mut g = out;
            while !open(g) && g < 190.0 { g += 1.5; }
            if g < 190.0 { out = g; }
            // clear of the rock, also of its coarser shape far away
            let off = out + 3.5 * smooth(0.0, 0.35, t);
            path.push([e.p.0 + d[0] * off, y, e.p.1 + d[2] * off]);
        }
        let foot = path[path.len() - 1];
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
