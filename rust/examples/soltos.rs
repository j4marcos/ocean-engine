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
    std::env::set_var("OCEAN_COUNTS", "1");
    let l = ocean_engine::scatter::build(&w);
    println!("{} houses of {} with an open door", l.plots.iter().filter(|p| ocean_engine::town::open(p.kind as usize)).count(), l.plots.len());
}
