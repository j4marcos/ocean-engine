//! Retaining walls of the city whose foot hangs in the air.
use ocean_engine::{reg_cidade as c, world::*};
fn main() {
    let w = World::generate();
    let k = c::works(&|x, z| w.height(x, z));
    let mut bad = 0;
    for s in &k.steps {
        if c::hangs(s, &|x, z| w.height(x, z)) { bad += 1; println!("{:.0?} kind {} yaw {:.0}", s.at, s.kind, s.yaw.to_degrees()); }
    }
    println!("{bad} of {}", k.steps.len());
    let l = ocean_engine::scatter::build(&w);
    let steep = |o: [f32; 3]| (0..8).any(|k| { let a = k as f32 * 0.7854; (w.height(o[0] + a.cos() * 2.5, o[2] + a.sin() * 2.5) - w.height(o[0], o[2])).abs() > 2.4 });
    for q in &l.sets { let n = q.at.iter().filter(|x| steep(x.o)).count(); if n > 0 { println!("set {}: {n} of {} on a cliff", q.name, q.at.len()); } }
    println!("{} houses of {} with an open door", l.plots.iter().filter(|p| ocean_engine::town::open(p.kind as usize)).count(), l.plots.len());
}
