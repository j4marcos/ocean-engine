//! Where the guided tour comes too close to something solid.
use ocean_engine::{scatter, tour, world::*};
fn main() {
    let w = World::generate();
    let l = scatter::build(&w);
    let s = &l.solids;
    let r = tour::build(&w);
    let mut bad = 0;
    for (k, n) in r.iter().enumerate() {
        if let Some(d) = s.push(n.p, 12.0) { bad += 1; println!("node {k} seg {} at {:.0?} agl {:.0} push {:.1?}", n.seg, n.p, n.p[1] - w.height(n.p[0], n.p[2]), d); }
    }
    println!("{bad} of {} nodes too close", r.len());
}
