//! Triangles and corners of the meshes that are seen from afar. cargo run --release --example pesos
use ocean_engine::{mesh::Mesh, old_wood, reg_cidade as c, trees};
fn say(n: &str, m: &Mesh) { println!("{n:<22} {:>7} tri {:>7} cantos", m.idx.len() / 3, m.pos.len()); }
fn main() {
    for l in 0..3u8 {
        for k in 0..3u8 { say(&format!("manor {k} lod{l}"), &c::manor(k, l)); say(&format!("terrace {k} lod{l}"), &c::terrace_wall(k, l)); }
        for k in 0..2u8 { say(&format!("church {k} lod{l}"), &c::church(k, l)); say(&format!("tower {k} lod{l}"), &c::wall_tower(k, l)); }
        say(&format!("city_wall lod{l}"), &c::city_wall(l));
        if l < 2 { say(&format!("castle lod{l}"), &c::castle(l)); }
    }
    for k in 0..6 { say(&format!("speck {k}"), &c::speck(k)); }
    for k in 0..3 { let [t, f] = trees::pair(old_wood::arch_tree(k + 1)); say(&format!("arch {k} madeira"), &t.wood); say(&format!("arch {k} folhas"), &t.leaf); say(&format!("arch {k} folhas longe"), &f.leaf); }
}
