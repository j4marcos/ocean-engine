//! Guided tour: authored waypoints turned into one smooth path that always clears the ground.
use crate::noise::{mix, smooth};
use crate::world::World;

/// x, height above ground/sea, z, speed, camera orbit (rad), camera distance, time of day (-1 keeps)
pub const TOUR: &[[f32; 7]] = &[
    [-1240., 16., 1560., 26., 0.0, 6.5, 1.],
    // past the terrace and its round tower on the seaward side, never over them
    [-1410., 30., 1545., 45., -0.15, 7.0, -1.],
    [-1800., 70., 1330., 80., -0.3, 8.0, -1.],
    [-2300., 100., 1720., 105., -0.75, 9.0, -1.],
    [-3000., 110., 1700., 110., -0.8, 9.0, -1.],
    [-3450., 190., 900., 105., -0.7, 9.0, -1.],
    [-3000., 215., 230., 90., -0.6, 9.0, 0.],
    [-2600., 70., -350., 90., 0.0, 8.0, -1.],
    [-2500., 26., -900., 75., 0.3, 7.0, -1.],
    [-2300., 40., -1500., 75., -0.2, 7.0, -1.],
    [-1800., 45., -1950., 60., 0.0, 7.0, 4.],
    [-1250., 12., -1980., 26., 0.0, 6.0, -1.],
    [-1090., 7., -1885., 17., 0.0, 5.5, -1.],
    [-920., 7., -1945., 15., 0.0, 5.5, -1.],
    [-760., 7., -1850., 17., 0.0, 5.5, -1.],
    [-560., 14., -1760., 30., 0.0, 6.5, -1.],
    [0., 70., -1500., 75., 0.0, 8.0, 1.],
    [560., 26., -1180., 50., 0.2, 7.5, -1.],
    [840., 50., -1640., 70., 0.0, 8.0, -1.],
    [1080., 110., -2300., 100., -0.5, 9.0, -1.],
    [1120., 130., -3300., 115., -0.9, 10.0, -1.],
    [2000., 130., -3900., 115., -0.9, 10.0, 2.],
    [2700., 110., -3000., 110., -0.5, 9.0, -1.],
    [3000., 60., -1900., 85., 0.0, 8.0, 3.],
    [3250., 14., -1080., 13., -0.2, 6.0, -1.],
    [3180., 40., -500., 60., 0.0, 7.0, -1.],
    [2950., 8., 190., 22., 0.2, 6.0, -1.],
    [2650., 6., 420., 18., -0.2, 6.0, -1.],
    [2620., 45., 1150., 65., 0.0, 7.5, 2.],
    [2200., 9., 1690., 30., 0.0, 6.5, -1.],
    [1930., 7., 1850., 20., -0.5, 7.0, -1.],
    [1560., 18., 1930., 38., -0.8, 7.5, -1.],
    [1150., 70., 1400., 75., 0.0, 8.0, 0.],
    [780., 75., 900., 60., -0.3, 8.0, -1.],
    [330., 45., 350., 60., -0.7, 8.0, -1.],
    [-100., 50., 900., 80., 0.0, 8.0, -1.],
    [-450., 70., 2300., 100., 0.0, 8.5, -1.],
    [-1350., 60., 3000., 90., 0.0, 8.0, 1.],
    [-2300., 60., 2620., 60., -0.4, 8.0, -1.],
    [-2820., 45., 2290., 55., -0.9, 8.0, -1.],
    [-2500., 60., 1940., 70., 0.0, 8.0, -1.],
    [-1700., 60., 2150., 80., 0.0, 7.5, -1.],
    [-1150., 40., 2050., 70., 0.0, 7.0, -1.],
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
        for q in 0..1600 {
            let t = q as f32 / 1600.0;
            let f = |i: usize| 0.5 * (2.0 * p1[i] + (p2[i] - p0[i]) * t + (2.0 * p0[i] - 5.0 * p1[i] + 4.0 * p2[i] - p3[i]) * t * t + (3.0 * p1[i] - p0[i] - 3.0 * p2[i] + p3[i]) * t * t * t);
            let c = [f(0), f(1)];
            if out.last().map_or(true, |l| ((l.0[0] - c[0]).powi(2) + (l.0[1] - c[1]).powi(2)).sqrt() >= STEP) { out.push((c, t, s)); }
        }
    }
    // the loop closes on the first node: a stub segment there would jolt speed and aim
    let gap = |a: [f32; 2], b: [f32; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    while gap(out[out.len() - 1].0, out[0].0) < STEP * 0.6 { out.pop(); }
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
    let need: Vec<f32> = (0..n).map(|k| ground[k] + agl(k).min(24.0) * 0.7).collect();
    // the three blurs below reach 21 nodes: a floor widened by as much survives them, so nothing is clamped (and kinked) later
    let floor: Vec<f32> = (0..n).map(|k| (-21..=21).map(|d| ground[at(k as isize + d)]).fold(0.0, f32::max) + 4.0).collect();
    let mut y: Vec<f32> = (0..n).map(|k| abs[k].max(need[k]).max(floor[k])).collect();
    // spread peaks forward and back at a gentle climb rate, then blur
    for _ in 0..2 {
        for k in 0..n * 2 { let a = y[at(k as isize - 1)] - 0.72 * STEP; let i = k % n; y[i] = y[i].max(a); }
        for k in (0..n * 2).rev() { let a = y[(k + 1) % n] - 0.72 * STEP; let i = k % n; y[i] = y[i].max(a); }
    }
    for _ in 0..3 {
        let c = y.clone();
        for k in 0..n { y[k] = (-7..=7).map(|d| c[at(k as isize + d)]).sum::<f32>() / 15.0; }
    }
    (0..n).map(|k| {
        let (p, t, s) = pl[k];
        let (a, b) = (TOUR[s], TOUR[(s + 1) % TOUR.len()]);
        let q = smooth(0.0, 1.0, t);
        Node { p: [p[0], y[k], p[1]], speed: mix(a[3], b[3], q), orbit: mix(a[4], b[4], q), zoom: mix(a[5], b[5], q) * 1.25, seg: s }
    }).collect()
}

/// Distance to the route in plan view, through a coarse grid.
pub struct Lane { cell: f32, cells: std::collections::HashMap<(i32, i32), Vec<[f32; 2]>> }
impl Lane {
    pub fn new() -> Lane { Lane::with(32.0, 1) }
    /// Exact up to `cell` metres away; keeps one node in `skip`.
    pub fn with(cell: f32, skip: usize) -> Lane {
        let mut cells: std::collections::HashMap<(i32, i32), Vec<[f32; 2]>> = Default::default();
        for (p, _, _) in plan().into_iter().step_by(skip) { cells.entry(((p[0] / cell).floor() as i32, (p[1] / cell).floor() as i32)).or_default().push(p); }
        Lane { cell, cells }
    }
    pub fn dist(&self, x: f32, z: f32) -> f32 {
        let (i, j) = ((x / self.cell).floor() as i32, (z / self.cell).floor() as i32);
        let mut d = 1e9f32;
        for b in j - 1..=j + 1 { for a in i - 1..=i + 1 { if let Some(v) = self.cells.get(&(a, b)) { for p in v { d = d.min((p[0] - x).powi(2) + (p[1] - z).powi(2)); } } } }
        d.sqrt()
    }
}

#[cfg(test)]
mod tests {
    /// The route exists to show places up close, not to fly over them.
    #[test]
    fn route_visits_the_scenes_low() {
        let w = crate::world::test_world();
        let r = super::build(w);
        let mut high = vec![];
        for seg in [13usize, 14, 15, 24, 26, 27, 29, 30] {
            let n = r.iter().find(|n| n.seg == seg).unwrap();
            let agl = n.p[1] - w.height(n.p[0], n.p[2]).max(0.0);
            println!("seg {seg}: {agl:.1} m");
            if agl >= 34.0 { high.push(seg); }
        }
        assert!(high.is_empty(), "too high: {high:?}");
    }
    #[test]
    fn route_clears_terrain_and_is_smooth() {
        let w = crate::world::test_world();
        let r = super::build(w);
        for k in 0..r.len() {
            let (p, q) = (r[k].p, r[(k + 1) % r.len()].p);
            let step = ((p[0] - q[0]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
            assert!((super::STEP * 0.6..super::STEP * 1.8).contains(&step), "node {k} is {step} m from the next");
            let (a, b, c) = (r[k].p, r[(k + 1) % r.len()].p, r[(k + 2) % r.len()].p);
            assert!(a[1] > w.height(a[0], a[2]) + 3.5, "node {k} seg {} is at {} over {}", r[k].seg, a[1], w.height(a[0], a[2]));
            assert!((a[1] - 2.0 * b[1] + c[1]).abs() < 3.0, "kink at {k} seg {}", r[k].seg);
        }
    }
}
