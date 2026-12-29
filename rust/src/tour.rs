//! Guided tour: authored waypoints turned into one smooth path that always clears the ground.
use crate::noise::{mix, smooth};
use crate::world::World;

/// x, height above ground/sea, z, speed, camera orbit (rad), camera distance, time of day (-1 keeps)
pub const TOUR: &[[f32; 7]] = &[
    [-1240., 16., 1560., 26., 0.0, 6.5, 1.],
    [-1420., 30., 1420., 45., 0.35, 7.0, -1.],
    [-1800., 70., 1330., 75., 0.5, 8.0, -1.],
    [-2250., 110., 1650., 85., 0.7, 9.0, -1.],
    [-3000., 120., 1700., 85., 0.8, 9.0, -1.],
    [-3500., 190., 900., 85., 0.7, 9.0, -1.],
    [-3000., 215., 230., 80., 0.4, 9.0, 0.],
    [-2600., 70., -350., 80., 0.0, 8.0, -1.],
    [-2500., 26., -900., 70., -0.3, 7.0, -1.],
    [-2300., 45., -1500., 70., 0.3, 7.0, -1.],
    [-1800., 70., -1900., 65., 0.0, 7.0, 4.],
    [-1250., 26., -1980., 34., 0.0, 6.0, -1.],
    [-900., 11., -1900., 24., 0.3, 5.5, -1.],
    [-560., 22., -1760., 40., 0.0, 6.5, -1.],
    [0., 120., -1450., 75., 0.0, 8.0, 1.],
    [560., 26., -1180., 50., -0.2, 7.5, -1.],
    [840., 60., -1640., 70., 0.0, 8.0, -1.],
    [1300., 330., -2050., 100., -0.4, 9.0, -1.],
    [1250., 520., -3000., 110., -1.0, 10.0, -1.],
    [2100., 420., -3700., 110., -1.0, 10.0, 2.],
    [2900., 260., -2700., 105., 0.0, 9.0, -1.],
    [3150., 120., -1700., 80., 0.0, 8.0, 3.],
    [3250., 14., -1080., 28., 0.3, 6.0, -1.],
    [3200., 70., -500., 65., 0.0, 7.0, -1.],
    [2950., 9., 190., 26., 0.2, 6.0, -1.],
    [2650., 7., 420., 20., -0.3, 6.0, -1.],
    [2350., 60., 900., 60., 0.0, 7.5, 2.],
    [2120., 10., 1560., 30., 0.0, 6.5, -1.],
    [1850., 8., 1900., 24., 0.9, 7.0, -1.],
    [1500., 30., 1960., 45., 0.5, 7.5, -1.],
    [1150., 110., 1300., 75., 0.0, 8.0, 0.],
    [750., 85., 860., 60., 0.4, 8.0, -1.],
    [330., 45., 250., 65., 0.4, 8.0, -1.],
    [-100., 60., 900., 80., 0.0, 8.0, -1.],
    [-450., 80., 2300., 95., 0.0, 8.5, -1.],
    [-560., 60., 3250., 60., 0.5, 8.0, 1.],
    [-850., 45., 3620., 55., 0.9, 8.0, -1.],
    [-1350., 90., 3000., 90., 0.0, 8.0, -1.],
    [-1150., 50., 2050., 70., 0.0, 7.0, -1.],
];


pub const STEP: f32 = 4.0;

#[derive(Clone, Copy)]
pub struct Node { pub p: [f32; 3], pub speed: f32, pub orbit: f32, pub zoom: f32, pub seg: usize }

/// Plan view of the route, sampled every few metres. Needs no terrain, so scatter can use it too.
pub fn plan() -> Vec<([f32; 2], f32, usize)> {
    let n = TOUR.len();
    let mut out: Vec<([f32; 2], f32, usize)> = vec![];
    for s in 0..n {
        let p = |k: usize| [TOUR[(s + k + n - 1) % n][0], TOUR[(s + k + n - 1) % n][2]];
        let (p0, p1, p2, p3) = (p(0), p(1), p(2), p(3));
        for q in 0..400 {
            let t = q as f32 / 400.0;
            let f = |i: usize| 0.5 * (2.0 * p1[i] + (p2[i] - p0[i]) * t + (2.0 * p0[i] - 5.0 * p1[i] + 4.0 * p2[i] - p3[i]) * t * t + (3.0 * p1[i] - p0[i] - 3.0 * p2[i] + p3[i]) * t * t * t);
            let c = [f(0), f(1)];
            if out.last().map_or(true, |l| ((l.0[0] - c[0]).powi(2) + (l.0[1] - c[1]).powi(2)).sqrt() >= STEP) { out.push((c, t, s)); }
        }
    }
    out
}

pub fn build(w: &World) -> Vec<Node> {
    let pl = plan();
    let n = pl.len();
    let at = |i: isize| i.rem_euclid(n as isize) as usize;
    let ground: Vec<f32> = pl.iter().map(|(p, _, _)| {
        // widest of the lane, so a banked camera has room too
        let mut g = 0.0f32;
        for (a, b) in [(0.0, 0.0), (9.0, 0.0), (-9.0, 0.0), (0.0, 9.0), (0.0, -9.0)] { g = g.max(w.height(p[0] + a, p[1] + b)); }
        g
    }).collect();
    let agl = |k: usize| { let (_, t, s) = pl[k]; mix(TOUR[s][1], TOUR[(s + 1) % TOUR.len()][1], smooth(0.0, 1.0, t)) };
    // wanted height, then the least smooth curve that stays above the terrain
    let abs: Vec<f32> = (0..n).map(|k| { let (_, t, s) = pl[k]; let h = |q: usize| { let c = TOUR[q % TOUR.len()]; w.height(c[0], c[2]).max(0.0) + c[1] }; mix(h(s), h(s + 1), smooth(0.0, 1.0, t)) }).collect();
    let need: Vec<f32> = (0..n).map(|k| ground[k] + agl(k).min(24.0) * 0.8).collect();
    let mut y: Vec<f32> = (0..n).map(|k| abs[k].max(need[k])).collect();
    // spread peaks forward and back at a gentle climb rate, then blur
    for _ in 0..2 {
        for k in 0..n * 2 { let a = y[at(k as isize - 1)] - 0.30 * STEP; let i = k % n; y[i] = y[i].max(a); }
        for k in (0..n * 2).rev() { let a = y[(k + 1) % n] - 0.30 * STEP; let i = k % n; y[i] = y[i].max(a); }
    }
    for _ in 0..3 {
        let c = y.clone();
        for k in 0..n { y[k] = (-7..=7).map(|d| c[at(k as isize + d)]).sum::<f32>() / 15.0; }
    }
    for k in 0..n { y[k] = y[k].max(ground[k] + 4.0); }
    (0..n).map(|k| {
        let (p, t, s) = pl[k];
        let (a, b) = (TOUR[s], TOUR[(s + 1) % TOUR.len()]);
        let q = smooth(0.0, 1.0, t);
        Node { p: [p[0], y[k], p[1]], speed: mix(a[3], b[3], q), orbit: mix(a[4], b[4], q), zoom: mix(a[5], b[5], q) * 1.25, seg: s }
    }).collect()
}

/// Distance to the route in plan view, through a coarse grid.
pub struct Lane { cells: std::collections::HashMap<(i32, i32), Vec<[f32; 2]>> }
impl Lane {
    pub fn new() -> Lane {
        let mut cells: std::collections::HashMap<(i32, i32), Vec<[f32; 2]>> = Default::default();
        for (p, _, _) in plan() { cells.entry(((p[0] / 32.0).floor() as i32, (p[1] / 32.0).floor() as i32)).or_default().push(p); }
        Lane { cells }
    }
    pub fn dist(&self, x: f32, z: f32) -> f32 {
        let (i, j) = ((x / 32.0).floor() as i32, (z / 32.0).floor() as i32);
        let mut d = 1e9f32;
        for b in j - 1..=j + 1 { for a in i - 1..=i + 1 { if let Some(v) = self.cells.get(&(a, b)) { for p in v { d = d.min(((p[0] - x).powi(2) + (p[1] - z).powi(2)).sqrt()); } } } }
        d
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn route_clears_terrain_and_is_smooth() {
        let w = crate::world::World::generate();
        let r = super::build(&w);
        for k in 0..r.len() {
            let (a, b, c) = (r[k].p, r[(k + 1) % r.len()].p, r[(k + 2) % r.len()].p);
            assert!(a[1] > w.height(a[0], a[2]) + 3.5, "node {k} seg {} is at {} over {}", r[k].seg, a[1], w.height(a[0], a[2]));
            assert!((a[1] - 2.0 * b[1] + c[1]).abs() < 3.0, "kink at {k} seg {}", r[k].seg);
        }
    }
}
