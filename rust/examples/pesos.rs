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
    let far = |n: &str, m: Mesh| for c in [0.9, 2.2] { say(&format!("{n} a {c}"), &m.coarse(c)); };
    for k in 0..3u8 { far(&format!("manor {k}"), c::manor(k, 2)); far(&format!("terrace {k}"), c::terrace_wall(k, 2)); }
    for k in 0..2u8 { far(&format!("church {k}"), c::church(k, 2)); far(&format!("tower {k}"), c::wall_tower(k, 2)); }
    far("city_wall", c::city_wall(2)); far("speck 1", c::speck(1));
    for c in ocean_engine::canais::all() { let m = ocean_engine::canais::model(c).0; say("canal", &m); far("canal", m); }
    say("arch magro", &old_wood::arch_tree(1, true).wood);
    for k in 0..6 { say(&format!("speck {k}"), &c::speck(k)); }
    for k in 0..3 { let [t, f] = trees::pair(old_wood::arch_tree(k + 1, false)); say(&format!("arch {k} madeira"), &t.wood); say(&format!("arch {k} folhas"), &t.leaf); say(&format!("arch {k} folhas longe"), &f.leaf); }
}
