//! Houses whose rooms a retaining wall's paving cuts into; and the test houses of the walks.
use ocean_engine::{reg_cidade as c, town, world::*};
fn main() {
    let w = World::generate();
    for p in [(-3158.0f32, -2040.0f32), (-3150.0, -2030.0), (-3140.0, -2020.0)] { println!("splat {:?}", w.splat_at(p.0, p.1)); }
    let k = c::works(&|x, z| w.height(x, z));
    let hit = |q: &town::Plot| k.steps.iter().filter(|s| (s.at[0] - q.p[0]).hypot(s.at[2] - q.p[2]) < 16.0).map(|s| { let (sn, cs) = s.yaw.sin_cos(); let mut m = -9.0f32; for i in 0..9 { for j in 0..6 { let (a, b) = (i as f32 - 4.0, -4.1 + j as f32); let (x, z) = (s.at[0] + a * cs + b * sn, s.at[2] - a * sn + b * cs); if town::covers(q, x, z, -0.3) { m = m.max(s.at[1] - q.p[1]); } } } m }).fold(-9.0f32, f32::max);
    for kind in 0..4 { let q = w.plots.iter().filter(|q| q.kind == kind).min_by(|a, b| dist((-2300.0, 900.0), a.p[0], a.p[2]).total_cmp(&dist((-2300.0, 900.0), b.p[0], b.p[2]))).unwrap(); println!("casa{kind} {:?} yaw {:.2} dim {:?} slab {:.2}", q.p, q.yaw, town::DIM[kind as usize], hit(q)); }
    // where the walk casa1 ends, in the frame of its house
    let q = w.plots.iter().filter(|q| q.kind == 1).min_by(|a, b| dist((-2300.0, 900.0), a.p[0], a.p[2]).total_cmp(&dist((-2300.0, 900.0), b.p[0], b.p[2]))).unwrap();
    let d = town::door(q);
    let (sn, cs) = q.yaw.sin_cos();
    let loc = |x: f32, z: f32| { let (dx, dz) = (x - q.p[0], z - q.p[2]); (dx * cs - dz * sn, dx * sn + dz * cs) };
    let into = (-sn, -cs);
    let side = (-into.1, into.0);
    for (i, s) in [(-1.5f32, 0.0f32), (1.6, 0.0), (2.6, 0.8), (3.4, 0.0)] { let l = loc(d[0] + into.0 * i + side.0 * s, d[2] + into.1 * i + side.1 * s); println!("point {l:.2?}"); for b in &town::house(1).boxes { if l.0 > b.lo[0] - 0.4 && l.0 < b.hi[0] + 0.4 && l.1 > b.lo[2] - 0.4 && l.1 < b.hi[2] + 0.4 && b.hi[1] > 0.6 && b.lo[1] < 1.8 { println!("   touches {b:?}"); } } }
    let v: Vec<f32> = w.plots.iter().map(|q| hit(q)).collect();
    println!("slab inside, above floor by >0.1: {}  >0.5: {}  >1.0: {}", v.iter().filter(|v| **v > 0.1).count(), v.iter().filter(|v| **v > 0.5).count(), v.iter().filter(|v| **v > 1.0).count());
}
