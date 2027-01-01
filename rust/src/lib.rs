#[cfg(not(target_arch = "wasm32"))]
mod aura;
#[cfg(not(target_arch = "wasm32"))]
mod avatar;
pub mod bake;
pub mod canvas;
#[cfg(any(target_os = "android", target_os = "ios"))]
mod celular;
pub mod controls;
mod engine;
pub mod flight;
pub mod hero;
pub mod kit;
pub mod meadow;
pub mod mesh;
pub mod noise;
pub mod palette;
#[cfg(all(target_os = "linux", target_env = "gnu"))]
mod portable;
pub mod places;
pub mod props;
pub mod reg_cidade;
pub mod reg_floresta;
pub mod reg_litoral;
pub mod reg_magia;
pub mod reg_vila;
pub mod roads;
pub mod scatter;
pub mod ship;
pub mod sight;
mod solids;
#[cfg(not(target_arch = "wasm32"))]
mod online;
#[cfg(not(target_arch = "wasm32"))]
mod ritual;
mod studio;
pub mod textures;
pub mod tour;
pub mod town;
pub mod trees;
pub mod old_wood;
pub mod canais;
pub mod bases;
pub mod wake;
pub mod walk;
pub mod world;

use godot::prelude::*;

struct OceanExtension;

#[gdextension]
unsafe impl ExtensionLibrary for OceanExtension {}
