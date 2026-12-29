//! City plateau: streets, castle, walls, gate, bridge, square.
//! Shared parts come from kit.rs. New models of this region live here.
#[allow(unused_imports)]
use crate::{kit, mesh::*, noise::*};

/// Models shown by the studio under the name `cidade/NAME:LOD`. Second mesh: foliage for the leaf shader, may be empty.
pub fn model(name: &str, lod: u8) -> Option<(Mesh, Mesh)> {
    let _ = lod;
    match name { _ => None }
}
