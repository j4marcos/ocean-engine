pub mod bake;
pub mod controls;
mod engine;
pub mod flight;
pub mod mesh;
pub mod noise;
pub mod palette;
#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod portable;
pub mod props;
pub mod scatter;
mod solids;
pub mod textures;
pub mod tour;
pub mod trees;
pub mod world;

use godot::prelude::*;

struct OceanExtension;

#[gdextension]
unsafe impl ExtensionLibrary for OceanExtension {}
