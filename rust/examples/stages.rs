use ocean_engine::*;
use std::time::Instant;
fn main() {
    let t = |n: &str, t0: Instant| println!("{n}: {:.2}s", t0.elapsed().as_secs_f32());
    let a = Instant::now(); let w = world::World::generate(); t("world", a);
    let a = Instant::now(); let _l = scatter::build(&w); t("scatter", a);
    let a = Instant::now();
    let tex = [textures::strokes(1024, 5200, 34.0, 4.2, 1), textures::strokes(1024, 5600, 26.0, 1.0, 2), textures::noise_tex(1024), textures::leaf_card(512, 0, 3), textures::leaf_card(512, 1, 4), textures::cloud_puffs(1024)]; t("textures", a);
    let a = Instant::now(); let _i = trees::bake_impostors(&tex[3], &tex[4]); t("impostors", a);
    let a = Instant::now(); for s in 0..trees::SPECIES { trees::species(s, 0); trees::species(s, 1); } t("species", a);
    let a = Instant::now(); let _c = w.shadow_ceiling([0.5, 0.5, 0.5], 1024); t("ceiling", a);
}
