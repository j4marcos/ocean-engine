pub mod engine;
pub mod flight;
pub mod mesh;
pub mod noise;
pub mod palette;
pub mod props;
pub mod scatter;
pub mod textures;
pub mod tour;
pub mod trees;
pub mod world;

use godot::prelude::*;

struct OceanExtension;

#[gdextension]
unsafe impl ExtensionLibrary for OceanExtension {}
