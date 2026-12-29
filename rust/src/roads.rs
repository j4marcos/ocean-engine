//! Roads that go somewhere: the long bridge with a gate and avenue at the city end and a tunnel at the
//! mountain end, and a network of country roads found by least effort over the finished terrain.
use crate::mesh::{Xf, V3};
use crate::noise::*;
use crate::world::*;
use std::collections::{BinaryHeap, HashMap};

/// Rock left standing over a cutting: the road runs from `a` along `yaw` for `len` metres at height `y`.
/// `roof` keeps the hill as it was, on a grid of 2 m: along the road, then across from -ROOF to ROOF.
#[derive(Clone, Default)]
pub struct Tunnel { pub a: V3, pub yaw: f32, pub len: f32, pub roof: Vec<f32> }
pub const ROOF: f32 = 24.0;
const GRID: f32 = 2.0;
const ACROSS: usize = (ROOF * 2.0 / GRID) as usize + 1;
impl Tunnel {
    pub fn rows(&self) -> usize { (self.len / GRID).round() as usize + 1 }
    pub fn frame(&self) -> Xf { Xf::yaw(self.a, self.yaw, [1.; 3]) }
    /// Position along and across the road.
    pub fn uv(&self, x: f32, z: f32) -> (f32, f32) {
        let (sn, cs) = self.yaw.sin_cos();
        let (dx, dz) = (x - self.a[0], z - self.a[2]);
        (dx * sn + dz * cs, dx * cs - dz * sn)
    }
    /// Is something at `p` on the hill (or anywhere outside) rather than in the tunnel?
    pub fn above(&self, p: V3) -> bool {
        let (u, v) = self.uv(p[0], p[2]);
        if self.roof.is_empty() || u < -14.0 || u > self.len + 14.0 || v.abs() > ROOF { return true; }
        let q = self.frame().p([v, 0.0, u.clamp(0.01, self.len - 0.01)]);
        self.over(q[0], q[2]).map_or(true, |r| p[1] > r - 4.0)
    }
    /// Height of the hill above the tunnel; None outside of it.
    pub fn over(&self, x: f32, z: f32) -> Option<f32> {
        let (u, v) = self.uv(x, z);
        if self.roof.is_empty() || u < 0.0 || u > self.len || v.abs() > ROOF { return None; }
        let (i, j) = ((u / GRID).min(self.rows() as f32 - 1.001), ((v + ROOF) / GRID).min(ACROSS as f32 - 1.001));
        let q = |a: usize, b: usize| self.roof[a * ACROSS + b];
        let (a, b, s, t) = (i as usize, j as usize, i.fract(), j.fract());
        Some(mix(mix(q(a, b), q(a, b + 1), t), mix(q(a + 1, b), q(a + 1, b + 1), t), s))
    }
}

/// A place something is built on: where, and the way it faces (local +Z).
pub type Site = (V3, f32);

#[derive(Default, Clone)]
pub struct Net {
    /// both ends of the long bridge, at deck height: city, mountain
    pub bridge: [V3; 2],
    pub tunnel: Tunnel,
    /// centre lines, a point every 4 m; the first one is the avenue of the city
    pub roads: Vec<Vec<V3>>,
    /// small stone bridges, bank to bank
    pub spans: Vec<[V3; 2]>,
    pub terrace: Site,
    pub gazebo: Site,
    pub church: Site,
    near: HashMap<(i32, i32), Vec<(P2, P2, f32)>>,
}
pub const AVENUE: f32 = 5.0;
pub const TRACK: f32 = 2.4;
const B: f32 = 32.0;

impl Net {
    fn index(&mut self) {
        self.near.clear();
        for (k, r) in self.roads.iter().enumerate() { for s in r.windows(2) {
            let (a, b) = ((s[0][0], s[0][2]), (s[1][0], s[1][2]));
            let c = |v: f32| (v / B).floor() as i32;
            for j in c(a.1.min(b.1) - 16.0)..=c(a.1.max(b.1) + 16.0) { for i in c(a.0.min(b.0) - 16.0)..=c(a.0.max(b.0) + 16.0) {
                self.near.entry((i, j)).or_default().push((a, b, if k == 0 { AVENUE } else { TRACK }));
            } }
        } }
    }
    /// Distance to the edge of the nearest road (negative on it), exact up to 16 m.
    pub fn edge(&self, x: f32, z: f32) -> f32 {
        self.near.get(&((x / B).floor() as i32, (z / B).floor() as i32)).into_iter().flatten().map(|(a, b, w)| seg_dist((x, z), *a, *b) - w).fold(1e9, f32::min)
    }
    pub fn encode(&self) -> Vec<f32> {
        let mut o = vec![];
        for p in self.bridge { o.extend(p); }
        for s in [self.terrace, self.gazebo, self.church] { o.extend(s.0); o.push(s.1); }
        o.extend(self.tunnel.a);
        o.extend([self.tunnel.yaw, self.tunnel.len, self.tunnel.roof.len() as f32]);
        o.extend(&self.tunnel.roof);
        o.push(self.spans.len() as f32);
        for s in &self.spans { o.extend(s.as_flattened()); }
        o.push(self.roads.len() as f32);
        for r in &self.roads { o.push(r.len() as f32); o.extend(r.as_flattened()); }
        o
    }
    pub fn decode(v: &[f32]) -> Net {
        let mut it = v.iter().copied();
        let mut f = || it.next().unwrap_or(0.0);
        let mut n = Net::default();
        macro_rules! p { () => { [f(), f(), f()] } }
        n.bridge = [p!(), p!()];
        n.terrace = (p!(), f());
        n.gazebo = (p!(), f());
        n.church = (p!(), f());
        n.tunnel.a = p!();
        n.tunnel.yaw = f();
        n.tunnel.len = f();
        n.tunnel.roof = (0..f() as usize).map(|_| f()).collect();
        n.spans = (0..f() as usize).map(|_| [p!(), p!()]).collect();
        n.roads = (0..f() as usize).map(|_| (0..f() as usize).map(|_| p!()).collect()).collect();
        n.index();
        n
    }

    /// Plans everything on the terrain `h` and cuts it into the ground.
    pub fn build(h: &mut [f32]) -> Net {
        let mut n = Net::default();
        let at = |h: &[f32], x: f32, z: f32| bilinear(h, RES, CELL, x, z);
        // ---- the long bridge
        let l = dist(CITY, OVERLOOK.0, OVERLOOK.1);
        let d = ((OVERLOOK.0 - CITY.0) / l, (OVERLOOK.1 - CITY.1) / l);
        let on = |t: f32| (CITY.0 + d.0 * t, CITY.1 + d.1 * t);
        let ht = |t: f32| at(h, on(t).0, on(t).1);
        let t0 = (400..800).rev().map(|k| k as f32).find(|t| ht(*t) > CITY_TOP - 14.0).unwrap_or(612.0) - 6.0;
        let mut t1 = t0 + 220.0;
        while ht(t1) < CITY_TOP - 6.0 && t1 < 1450.0 { t1 += 2.0; }
        let (a, b) = (on(t0), on(t1));
        n.bridge = [[a.0, CITY_TOP + 0.6, a.1], [b.0, CITY_TOP + 0.6, b.1]];
        // ---- the tunnel through a spur of the hill: comes out where the slope is at road height again
        let to = d.0.atan2(d.1);
        let (mut len, mut yaw, mut best) = (128.0, to, 1e9);
        for i in -24..=24 { for j in 0..=20 {
            let (l, y) = (100.0 + 8.0 * j as f32, to + i as f32 * 0.05);
            let g = |q: f32| at(h, b.0 + y.sin() * q, b.1 + y.cos() * q);
            // daylight at road height, on ground that does not climb again right after
            let c = (g(l) - CITY_TOP - 3.0).abs() + (g(l + 24.0) - CITY_TOP).abs() * 0.6 + (y - to).abs() * 22.0 + l * 0.05;
            if c < best { (len, yaw, best) = (l, y, c); }
        } }
        let dir = (yaw.sin(), yaw.cos());
        let mid = (b.0 + dir.0 * len * 0.5, b.1 + dir.1 * len * 0.5);
        let exit = (b.0 + dir.0 * len, b.1 + dir.1 * len);
        area(mid, len * 0.6 + 60.0, |i, x, z| {
            // along and across the road; a shoulder of rock with a craggy back
            let (u, v) = ((x - mid.0) * dir.0 + (z - mid.1) * dir.1, (x - mid.0) * dir.1 - (z - mid.1) * dir.0);
            let k = (1.0 - smooth(0.35, 1.0, (u / (len * 0.60)).abs())) * (1.0 - smooth(20.0, 105.0, v.abs()));
            let want = CITY_TOP + 34.0 + 12.0 * fbm(x / 38.0, z / 38.0, 3, 611);
            if k > 0.0 { h[i] = h[i].max(mix(h[i], want, k)); }
        });
        n.tunnel = Tunnel { a: [b.0, CITY_TOP + 0.6, b.1], yaw, len, roof: vec![] };
        let f = n.tunnel.frame();
        for i in 0..n.tunnel.rows() { for j in 0..ACROSS {
            let q = f.p([j as f32 * GRID - ROOF, 0.0, i as f32 * GRID]);
            // enough rock over the vault, even at the mouths
            let v = (j as f32 * GRID - ROOF).abs();
            n.tunnel.roof.push(at(h, q[0], q[2]).max(CITY_TOP + 10.5 - (v - 9.0).max(0.0) * 1.1));
        } }
        // ---- sites
        let t = on(l - 105.0);
        n.terrace = ([t.0, at(h, t.0, t.1), t.1], (-d.0).atan2(-d.1));
        let far = |c: P2, x: f32, z: f32| { let q = dist(c, x, z); ((c.0 - x) / q, (c.1 - z) / q) };
        let mut best = (-1e9, (0.0, 0.0));
        for k in 0..6400 {
            let (x, z) = (-1400.0 + 50.0 * (k % 80) as f32, -2400.0 + 50.0 * (k / 80) as f32);
            let (y, q) = (at(h, x, z), dist(TWIN, x, z));
            if !(1500.0..3300.0).contains(&q) || y < 60.0 || y > 340.0 || dist(TEMPLE, x, z) < 160.0 || dist(OLD_FOREST, x, z) < 700.0 || dist(CRYSTAL, x, z) < 500.0 { continue; }
            let e = far(TWIN, x, z);
            // the ground falls away ahead and stays low until the foot of the mountain
            let g = |d: f32, s: f32| at(h, x + e.0 * d - e.1 * s, z + e.1 * d + e.0 * s);
            let clear = (1..26).map(|n| n as f32 * 40.0).flat_map(|d| [-0.22f32, 0.0, 0.22].map(|s| (d, s))).map(|(d, s)| (g(d, d * s) - y) / d).fold(-9.0f32, f32::max);
            let s = (y - g(60.0, 0.0)).clamp(0.0, 35.0) - (clear + 0.10).max(0.0) * 300.0 - (g(-10.0, 0.0) - y).abs() * 1.5 - q * 0.004;
            if s > best.0 { best = (s, (x, z)); }
        }
        let g = best.1;
        let e = far(TWIN, g.0, g.1);
        n.gazebo = ([g.0, at(h, g.0, g.1) + 1.0, g.1], e.0.atan2(e.1));
        let mut best = (-1e9, (0.0, 0.0));
        for k in 0..2400 {
            let a = k as f32 * 0.21;
            let r = 330.0 + 0.16 * k as f32;
            let (x, z) = (VILLAGE.0 + a.cos() * r, VILLAGE.1 + a.sin() * r);
            let y = at(h, x, z);
            if y > 60.0 || river_dist(x, z) < 70.0 { continue; }
            let around = (0..8).map(|q| { let b = q as f32 * 0.785; at(h, x + b.cos() * 70.0, z + b.sin() * 70.0) }).sum::<f32>() / 8.0;
            let s = y - around + y * 0.15;
            if s > best.0 { best = (s, (x, z)); }
        }
        let c = best.1;
        let v = far(VILLAGE, c.0, c.1);
        n.church = ([c.0, at(h, c.0, c.1), c.1], v.0.atan2(v.1));
        // the church gets the knoll it deserves
        n.church.0[1] += 9.0;
        area(c, 185.0, |i, x, z| { h[i] += 9.0 * (1.0 - smooth(15.0, 180.0, dist(c, x, z))); });
        for (c, y, r) in [(t, n.terrace.0[1], 17.0), (c, n.church.0[1], 17.0), (a, CITY_TOP + 0.45, 13.0)] {
            let run = if y < 80.0 { 60.0 } else { 20.0 };
            area(c, r + run + 2.0, |i, x, z| { h[i] = mix(h[i], y, 1.0 - smooth(r, r + run, dist(c, x, z))); });
        }
        // ---- the avenue climbs from the gate to the foot of the castle
        let c = (CITY.0 + 60.0, CITY.1);
        let q = dist(c, a.0, a.1);
        let e = ((c.0 - a.0) / q, (c.1 - a.1) / q);
        let line: Vec<P2> = (0..=((q - 92.0) / 4.0) as usize).map(|k| (a.0 + e.0 * 4.0 * k as f32, a.1 + e.1 * 4.0 * k as f32)).collect();
        n.roads.push(grade(h, &line, 14, Some(CITY_TOP + 0.45)));
        // ---- country roads, each joining those already there
        let lake = shore(h, LAKE, VILLAGE);
        let lotus = shore(h, LOTUS, VILLAGE);
        let mut cost = Effort::new(h);
        let back = f.p([0.0, 0.0, len + 10.0]);
        let mouth = (back[0], back[2]);
        let tb = (t.0 + d.0 * 14.0, t.1 + d.1 * 14.0);
        let gb = (g.0 - e2(n.gazebo.1).0 * 7.0, g.1 - e2(n.gazebo.1).1 * 7.0);
        let cb = (n.church.0[0] + e2(n.church.1).0 * 13.0, n.church.0[2] + e2(n.church.1).1 * 13.0);
        let tm = far(TWIN, TEMPLE.0, TEMPLE.1);
        let tb2 = (TEMPLE.0 - tm.0 * 27.0, TEMPLE.1 - tm.1 * 27.0);
        for (p, q) in [(mouth, VILLAGE), (tb, mouth), (VILLAGE, lake), (VILLAGE, tb2), (VILLAGE, lotus), (cb, VILLAGE), (mouth, (LIGHTHOUSE.0 + 14.0, LIGHTHOUSE.1 + 18.0)), (tb2, gb), (tb2, (OLD_FOREST.0 + 330.0, OLD_FOREST.1 + 40.0))] {
            let mut path = cost.path(p, q);
            if p == mouth { path.insert(0, exit); }
            if path.len() < 3 { continue; }
            let line = ease(&path);
            cost.pave(&line);
            n.roads.push(grade(h, &line, 9, if p == mouth { Some(CITY_TOP + 0.45) } else { None }));
        }
        // ---- fords become bridges
        for r in &n.roads[1..] {
            let mut k = 0;
            while k < r.len() {
                let wet = |p: &V3| at(h, p[0], p[2]) < 1.2;
                if !wet(&r[k]) { k += 1; continue; }
                let s = k;
                while k < r.len() && wet(&r[k]) { k += 1; }
                if s < 3 || k + 3 > r.len() { continue; }
                let (mut p, mut q) = (r[s - 2], r[(k + 1).min(r.len() - 1)]);
                p[1] = at(h, p[0], p[2]).max(1.5);
                q[1] = at(h, q[0], q[2]).max(1.5);
                if n.spans.iter().all(|o| dist((o[0][0], o[0][2]), p[0], p[2]) > 30.0 && dist((o[1][0], o[1][2]), p[0], p[2]) > 30.0) { n.spans.push([p, q]); }
            }
        }
        // ---- cut and fill
        for (k, r) in n.roads.iter().enumerate() {
            let w = if k == 0 { AVENUE } else { TRACK };
            let mut cells: HashMap<usize, (f32, f32)> = HashMap::new();
            for p in r.iter() { area((p[0], p[2]), w + 16.0, |i, x, z| {
                let d = dist((p[0], p[2]), x, z);
                let c = cells.entry(i).or_insert((1e9, 0.0));
                if d < c.0 { *c = (d, p[1]); }
            }); }
            for (i, (d, y)) in cells {
                // rivers stay rivers, and the roof of the tunnel is not touched
                if h[i] < 0.6 && k > 0 { continue; }
                h[i] = mix(h[i], y, 1.0 - smooth(w + 1.5, w + 14.0, d));
            }
        }
        // last, so that no road softens the floor of the tunnel
        area(mid, len * 0.5 + 40.0, |i, x, z| {
            let (u, v) = n.tunnel.uv(x, z);
            let k = (1.0 - smooth(11.0, 17.0, v.abs())) * (1.0 - smooth(0.0, 14.0, (-u).max(u - len)));
            h[i] = mix(h[i], CITY_TOP + 0.45, k);
        });
        n.index();
        n
    }
}
fn e2(yaw: f32) -> P2 { (yaw.sin(), yaw.cos()) }
/// First dry ground on the way from water `c` towards `to`.
fn shore(h: &[f32], c: P2, to: P2) -> P2 {
    let q = dist(c, to.0, to.1);
    let e = ((to.0 - c.0) / q, (to.1 - c.1) / q);
    let mut r = q;
    while r > 60.0 && bilinear(h, RES, CELL, c.0 + e.0 * r, c.1 + e.1 * r) > 1.4 { r -= 4.0; }
    (c.0 + e.0 * (r + 6.0), c.1 + e.1 * (r + 6.0))
}
/// Every terrain cell within `r` of `c`: index and centre.
fn area(c: P2, r: f32, mut f: impl FnMut(usize, f32, f32)) {
    let k = |v: f32| (((v + HALF) / CELL) as i32).clamp(0, RES as i32 - 1);
    for j in k(c.1 - r)..=k(c.1 + r) { for i in k(c.0 - r)..=k(c.0 + r) {
        let (x, z) = (i as f32 * CELL - HALF + 2.0, j as f32 * CELL - HALF + 2.0);
        if dist(c, x, z) < r { f(j as usize * RES + i as usize, x, z); }
    } }
}
/// Rounds the corners of a grid path and samples it every 4 m.
fn ease(p: &[P2]) -> Vec<P2> {
    let mut p = p.to_vec();
    for _ in 0..3 {
        let mut q = vec![p[0]];
        for s in p.windows(2) { let l = |t: f32| (mix(s[0].0, s[1].0, t), mix(s[0].1, s[1].1, t)); q.push(l(0.25)); q.push(l(0.75)); }
        q.push(p[p.len() - 1]);
        p = q;
    }
    let mut out = vec![p[0]];
    for s in p.windows(2) {
        loop {
            let last = out[out.len() - 1];
            if dist(last, s[1].0, s[1].1) < 4.0 { break; }
            let l = dist(last, s[1].0, s[1].1);
            out.push((last.0 + (s[1].0 - last.0) / l * 4.0, last.1 + (s[1].1 - last.1) / l * 4.0));
        }
    }
    out
}
/// Heights along a line, smoothed over `n` points either way; the first may be given.
fn grade(h: &[f32], line: &[P2], n: usize, first: Option<f32>) -> Vec<V3> {
    let mut y: Vec<f32> = line.iter().map(|p| bilinear(h, RES, CELL, p.0, p.1).max(1.7)).collect();
    for _ in 0..3 {
        if let Some(f) = first { y[0] = f; let k = n.min(y.len()); for q in 1..k { y[q] = mix(f, y[q], q as f32 / k as f32); } }
        y = (0..y.len()).map(|k| { let r = n.min(k).min(y.len() - 1 - k); y[k - r..=k + r].iter().sum::<f32>() / (2 * r + 1) as f32 }).collect();
    }
    // no cart climbs more than this
    let s = if first.is_some() && n > 10 { 0.42 } else { 0.30 } * 4.0;
    for k in 1..y.len() { y[k] = y[k].clamp(y[k - 1] - s, y[k - 1] + s); }
    line.iter().zip(y).map(|(p, y)| [p.0, y, p.1]).collect()
}

/// Least-effort search on a 16 m grid.
struct Effort { h: Vec<f32>, paved: Vec<bool> }
const G: usize = RES / 4;
const GC: f32 = CELL * 4.0;
impl Effort {
    fn new(h: &[f32]) -> Effort {
        let p = |k: usize| (k as f32 + 0.5) * GC - HALF;
        Effort { h: (0..G * G).map(|k| bilinear(h, RES, CELL, p(k % G), p(k / G))).collect(), paved: vec![false; G * G] }
    }
    fn cell(p: P2) -> usize { let c = |v: f32| (((v + HALF) / GC) as usize).min(G - 1); c(p.1) * G + c(p.0) }
    fn pave(&mut self, l: &[P2]) { for p in l { self.paved[Self::cell(*p)] = true; } }
    fn path(&self, a: P2, b: P2) -> Vec<P2> {
        let (s, e) = (Self::cell(a), Self::cell(b));
        let mut best = vec![f32::MAX; G * G];
        let mut from = vec![u32::MAX; G * G];
        let mut heap = BinaryHeap::new();
        let centre = |k: usize| ((k % G) as f32 * GC - HALF + GC * 0.5, (k / G) as f32 * GC - HALF + GC * 0.5);
        let eb = centre(e);
        let guess = |k: usize| { let c = centre(k); dist(eb, c.0, c.1) * 0.45 };
        best[s] = 0.0;
        heap.push((std::cmp::Reverse((guess(s) * 100.0) as u64), s));
        while let Some((_, k)) = heap.pop() {
            if k == e { break; }
            let (i, j) = ((k % G) as i32, (k / G) as i32);
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1), (2, 1), (2, -1), (-2, 1), (-2, -1), (1, 2), (1, -2), (-1, 2), (-1, -2)] {
                let (x, y) = (i + di, j + dj);
                if x < 2 || y < 2 || x >= G as i32 - 2 || y >= G as i32 - 2 { continue; }
                let q = y as usize * G + x as usize;
                let hq = self.h[q];
                if hq < -8.0 { continue; }
                let c = centre(q);
                if dist(CITY, c.0, c.1) < 640.0 { continue; }
                let l = ((di * di + dj * dj) as f32).sqrt() * GC;
                let g = ((hq.max(0.0) - self.h[k].max(0.0)) / l).abs();
                // steep is dear, water needs a bridge, somebody else's road is easy going
                let mut w = l * (1.0 + 90.0 * g * g + if g > 0.32 { 30.0 * (g - 0.32) } else { 0.0 });
                if hq < 1.0 { w += l * 9.0; }
                if self.paved[q] { w *= 0.45; }
                let t = best[k] + w;
                if t < best[q] { best[q] = t; from[q] = k as u32; heap.push((std::cmp::Reverse(((t + guess(q)) * 100.0) as u64), q)); }
            }
        }
        if best[e] == f32::MAX { return vec![]; }
        let mut out = vec![b];
        let mut k = from[e] as usize;
        while k != s && k != u32::MAX as usize { out.push(centre(k)); k = from[k] as usize; }
        out.push(a);
        out.reverse();
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roads_lead_somewhere() {
        let w = crate::world::test_world();
        let n = &w.net;
        println!("bridge {:?} tunnel {:?} {:.2} {:.0}", n.bridge, n.tunnel.a, n.tunnel.yaw, n.tunnel.len);
        println!("terrace {:?} gazebo {:?} church {:?}", n.terrace, n.gazebo, n.church);
        println!("avenue {:?} .. {:?}", n.roads[0][0], n.roads[0].last());
        assert!(n.roads.len() >= 9, "{} roads", n.roads.len());
        for (k, r) in n.roads.iter().enumerate() {
            let steep = r.windows(3).map(|s| (s[2][1] - s[0][1]).abs() / 8.0).fold(0.0, f32::max);
            println!("road {k}: {} m, steepest {steep:.2}, {:?} -> {:?}", r.len() * 4, r[0], r[r.len() - 1]);
            assert!(steep < 0.75, "road {k} climbs {steep}");
        }
        println!("exit ground {:?}", n.tunnel.frame().p([0., 0., n.tunnel.len + 10.0]));
        let (p, q) = (n.roads[0][0], n.roads[0][n.roads[0].len() - 1]);
        assert!(dist(crate::town::AVENUE.0, p[0], p[2]) < 1.0 && dist(crate::town::AVENUE.1, q[0], q[2]) < 1.0, "town::AVENUE and common.gdshaderinc are out of date");
        println!("spans {:?}", n.spans);
        // no house on any road, no house in front of the gate
        for p in &w.plots { for q in [(0.0, 0.0), (3.0, 0.0), (-3.0, 0.0), (0.0, 3.0), (0.0, -3.0f32)] { assert!(n.edge(p.p[0] + q.0, p.p[2] + q.1) > 0.0, "house on the road {p:?}"); } }
        // the hill still stands over the tunnel, and the road under it is flat
        let f = n.tunnel.frame();
        for u in 1..12 { let q = f.p([0., 0., u as f32 * 10.0]); assert!(n.tunnel.over(q[0], q[2]).unwrap() > CITY_TOP + 9.0); assert!((w.height(q[0], q[2]) - CITY_TOP).abs() < 1.2, "floor {}", w.height(q[0], q[2])); }
        let m = Net::decode(&n.encode());
        assert!(m.roads == n.roads && m.spans == n.spans && m.tunnel.roof == n.tunnel.roof && m.church == n.church);
    }
}
