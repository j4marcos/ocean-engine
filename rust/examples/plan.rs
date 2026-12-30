//! City plan as a picture (ppm): cargo run --release --example plan -- OUT [cx cz half]
use ocean_engine::{reg_cidade as c, town, world::*};
fn main() {
    let v: Vec<String> = std::env::args().collect();
    let f = |k: usize, d: f32| v.get(k).and_then(|s| s.parse().ok()).unwrap_or(d);
    let (cx, cz, half) = (f(2, -2510.0), f(3, 900.0), f(4, 640.0));
    let w = World::generate();
    let k = c::works(&|x, z| w.height(x, z));
    println!("houses {} walls {} steps {} towers {} churches {} manors {:?}", w.plots.len(), k.wall.len(), k.steps.len(), k.towers.len(), k.churches.len(), [0, 1, 2].map(|q| k.manors.iter().filter(|m| m.kind == q).count()));
    for s in k.lines.iter().filter(|s| (s.at[0] + 2236.0).hypot(s.at[2] - 1051.0) < 160.0).take(4) { println!("line {:?} street heading {:.0}", s.at, (s.yaw + std::f32::consts::FRAC_PI_2).to_degrees()); }
    for s in k.steps.iter().filter(|s| s.kind == 2 && (s.at[0] + 2236.0).hypot(s.at[2] - 1051.0) < 160.0).take(4) { println!("stairs {:?} yaw {:.0} rise {}", s.at, s.yaw.to_degrees(), s.len); }
    for q in w.plots.iter().filter(|q| dist(VILLAGE, q.p[0], q.p[2]) < 330.0).take(3) { println!("village {:?} {} {}", q.p, q.yaw, q.kind); }
    println!("outside the city {}", w.plots.iter().filter(|q| dist(CITY, q.p[0], q.p[2]) > 800.0).count());
    const N: usize = 1300;
    let near = |s: &c::Spot, x: f32, z: f32, a: f32, b: f32| { let (sn, cs) = s.yaw.sin_cos(); let (dx, dz) = (x - s.at[0], z - s.at[2]); (dx * cs - dz * sn).abs() < a && (dx * sn + dz * cs).abs() < b };
    let mut o = format!("P6 {N} {N} 255\n").into_bytes();
    for j in 0..N { for i in 0..N {
        let (x, z) = (cx + (i as f32 / N as f32 - 0.5) * 2.0 * half, cz + (j as f32 / N as f32 - 0.5) * 2.0 * half);
        let y = w.height(x, z);
        let g = ((y - 60.0) / 130.0).clamp(0.0, 1.0);
        let mut p = [60.0 + 90.0 * g, 110.0 + 90.0 * g, 60.0 + 60.0 * g];
        if w.slope(x, z) > 0.8 { p = [120.0, 120.0, 120.0]; }
        if y < 0.0 { p = [40.0, 80.0, 150.0]; }
        if town::PLANS[0].road(x, z) < town::PLANS[0].half || w.net.edge(x, z) < 0.0 { p = [225.0, 215.0, 190.0]; }
        if k.manors.iter().any(|s| near(s, x, z, c::MANOR[s.kind as usize].0 * 0.5, c::MANOR[s.kind as usize].1 * 0.5)) { p = [255.0, 140.0, 0.0]; }
        if let Some(q) = w.plots.iter().find(|q| (q.p[0] - x).abs() < 12.0 && (q.p[2] - z).abs() < 12.0 && town::covers(q, x, z, 0.0)) { p = [[200.0, 90.0, 60.0], [180.0, 70.0, 50.0], [90.0, 100.0, 130.0], [210.0, 140.0, 70.0]][q.kind as usize % 4]; }
        if k.steps.iter().any(|s| near(s, x, z, 4.0, 0.9)) { p = [250.0, 250.0, 90.0]; }
        if k.wall.iter().any(|s| near(s, x, z, s.len * 0.5, 1.6)) { p = [255.0, 255.0, 255.0]; }
        if k.towers.iter().any(|s| near(s, x, z, 4.0, 4.0)) { p = [255.0, 0.0, 255.0]; }
        if k.churches.iter().any(|s| near(s, x, z, 6.0, 12.0)) { p = [20.0, 20.0, 20.0]; }
        o.extend(p.map(|v| v as u8));
    } }
    std::fs::write(&v[1], o).unwrap();
}
