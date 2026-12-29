//! Writes the painted layers as raw RGBA files: `cargo run --release --example atlas DIR`
fn main() {
    let dir = std::env::args().nth(1).expect("dir");
    let t = std::time::Instant::now();
    let l = ocean_engine::canvas::layers();
    println!("{} layers in {:.2} s", l.len(), t.elapsed().as_secs_f32());
    for (k, t) in l.iter().enumerate() { std::fs::write(format!("{dir}/{k:02}_{}.rgba", t.w), &t.px).unwrap(); }
}
