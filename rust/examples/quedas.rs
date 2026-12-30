//! Waterfalls of the city: how much of each sheet is inside the rock, and a camera in front of each (spots JSON).
use ocean_engine::{canais, scatter, world::*};
fn main() {
    let w = World::generate();
    let l = scatter::build(&w);
    let mut o = vec![];
    for (k, (path, side, wd)) in l.falls.iter().enumerate() {
        let n = path.len() as f32;
        let (mut wet, mut all, mut worst, mut leap) = (0, 0, 0.0f32, 0.0f32);
        for (i, p) in path.iter().enumerate() {
            let hw = (5.0 + (wd - 5.0) * i as f32 / n) * 0.45;
            for q in [-1.0f32, -0.5, 0.0, 0.5, 1.0] { let d = w.height(p[0] + side[0] * hw * q, p[2] + side[2] * hw * q) - p[1]; all += 1; if d > 0.0 && p[1] > 1.0 { wet += 1; worst = worst.max(d); } }
            if i > 0 { let a = path[i - 1]; leap = leap.max((p[0] - a[0]).hypot(p[2] - a[2])); }
        }
        let (a, b) = (path[0], path[path.len() - 1]);
        println!("fall {k} from {:.0?} to {:.0?} wide {wd:.0} in rock {}% worst {worst:.0} m leap {leap:.0} m", a, b, wet * 100 / all);
        let d = canais::way(&canais::all()[k], &|x, z| w.height(x, z));
        let lots = w.plots.iter().filter(|p| dist((a[0] + d.0 * 25.0, a[2] + d.1 * 25.0), p.p[0], p.p[2]) < 24.0).count();
        if lots > 0 { println!("fall {k}: {lots} houses near the cleft"); }
        // from the sea, a little to one side
        let (fx, fz) = (d.0 * 0.80 - d.1 * 0.60, d.1 * 0.80 + d.0 * 0.60);
        let far = if k == 6 { 48.0 } else { 95.0 };
        let c = (a[0] + fx * far, a[2] + fz * far);
        let g = w.height(c.0, c.1).max(0.0);
        o.push(format!("\"{k}_queda\":{{\"at\":[{},{},{}],\"yaw\":{},\"pitch\":-18,\"zoom\":8,\"tod\":0}}", c.0, (a[1] - 15.0 - g).max(12.0), c.1, fx.atan2(fz).to_degrees()));
    }
    std::fs::write(std::env::args().nth(1).unwrap(), format!("{{{}}}", o.join(",\n"))).unwrap();
}
