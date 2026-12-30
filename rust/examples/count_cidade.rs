//! Triangles of the city's own models, by level.
fn main() { for n in ["castelo", "portao", "ponte", "muralha", "torre_muralha", "torre_redonda", "igreja", "guilda", "arrimo", "arrimo_hera", "arrimo_escada", "horta", "varal"] { let c: Vec<usize> = (0..3).map(|l| ocean_engine::reg_cidade::model(n, l).unwrap().0.idx.len() / 3).collect(); println!("{n} {c:?}"); } }
