//! Triangles of every house: near shell, room, far, dot.
fn main() { for k in 0..ocean_engine::town::KINDS { let h = ocean_engine::town::house(k); println!("house{k} near {} room {} far {} dot {}", h.near.idx.len() / 3, h.room.idx.len() / 3, h.far.idx.len() / 3, h.dot.idx.len() / 3); } }
