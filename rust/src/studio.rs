//! Model studio: shows single models on a plain ground without building the world. See studio.sh.
use crate::engine::{material, to_mesh};
use crate::mesh::Mesh;
use crate::{canvas, palette, textures};
use godot::classes::image::Format;
use godot::classes::*;
use godot::prelude::*;

/// Hands the painted materials to every shader.
pub fn hang_paint() -> Gd<Texture2DArray> {
    let imgs: Array<Gd<Image>> = canvas::shared().iter().map(|t| {
        let mut i = Image::create_from_data(t.w as i32, t.h as i32, false, Format::RGBA8, &PackedByteArray::from(t.px.as_slice())).expect("image");
        i.generate_mipmaps();
        i
    }).collect();
    let mut a = Texture2DArray::new_gd();
    a.create_from_images(&imgs);
    RenderingServer::singleton().global_shader_parameter_set("g_paint", &a.to_variant());
    a
}

#[derive(GodotClass)]
#[class(init, base=Node3D)]
pub struct ModelStudio {
    base: Base<Node3D>,
    keep: Vec<Gd<Resource>>,
}
#[godot_api]
impl ModelStudio {
    /// Sets the light of an hour of the day and flat surroundings.
    #[func]
    fn light(&mut self, hour: i32) -> Vector3 {
        let mut rs = RenderingServer::singleton();
        if self.keep.is_empty() {
            self.keep.push(hang_paint().upcast());
            let t = [("g_brush", textures::strokes(1024, 5200, 34.0, 4.2, 1)), ("g_dabs", textures::strokes(1024, 5600, 26.0, 1.0, 2)), ("g_noise", textures::noise_tex(1024))];
            for (n, t) in t {
                let mut i = Image::create_from_data(t.w as i32, t.h as i32, false, Format::RGBA8, &PackedByteArray::from(t.px.as_slice())).unwrap();
                i.generate_mipmaps();
                let g = ImageTexture::create_from_image(&i).unwrap();
                rs.global_shader_parameter_set(n, &g.to_variant());
                self.keep.push(g.upcast());
            }
            let low: Vec<u8> = (0..16).flat_map(|_| (-500.0f32).to_le_bytes()).collect();
            let i = Image::create_from_data(4, 4, false, Format::RF, &PackedByteArray::from(low.as_slice())).unwrap();
            let g = ImageTexture::create_from_image(&i).unwrap();
            for n in ["g_ceiling", "g_height"] { rs.global_shader_parameter_set(n, &g.to_variant()); }
            self.keep.push(g.upcast());
        }
        let p = palette::preset(hour as usize);
        let v = |a: [f32; 3]| Vector3::new(a[0], a[1], a[2]);
        for (n, c) in [("g_sun_dir", p.sun_dir), ("g_sun_col", p.sun), ("g_shade_col", p.shade), ("g_zenith", p.zenith), ("g_mid", p.mid), ("g_horizon", p.horizon), ("g_fog_near", p.fog_near), ("g_fog_far", p.fog_far)] { rs.global_shader_parameter_set(n, &v(c).to_variant()); }
        rs.global_shader_parameter_set("g_night", &p.night.to_variant());
        rs.global_shader_parameter_set("g_fog", &p.fog.to_variant());
        v(p.sun_dir)
    }
    /// Adds a model by name (`house3:0` = kind and level) and returns its triangle count.
    #[func]
    fn model(&mut self, name: GString, at: Vector3, yaw: f32, town: f32) -> i32 {
        let n = name.to_string();
        let (kind, lod) = n.split_once(':').unwrap_or((&n, "0"));
        let lod: usize = lod.parse().unwrap_or(0);
        if let Some((_, leaf)) = region(kind, lod as u8).filter(|p| !p.1.idx.is_empty()) {
            let mut mat = material("leaf");
            let t = textures::leaf_card(512, 0, 3);
            let mut i = Image::create_from_data(t.w as i32, t.h as i32, false, Format::RGBA8, &PackedByteArray::from(t.px.as_slice())).unwrap();
            i.generate_mipmaps();
            mat.set_shader_parameter("card", &ImageTexture::create_from_image(&i).unwrap().to_variant());
            let mut n = MeshInstance3D::new_alloc();
            n.set_mesh(&to_mesh(&leaf));
            n.set_material_override(&mat);
            n.set_position(at);
            n.set_rotation(Vector3::new(0.0, yaw, 0.0));
            self.base_mut().add_child(&n);
        }
        let Some((mesh, room)) = make(kind, lod) else { godot_error!("no model {n}"); return 0 };
        let mut count = 0;
        for (m, inside) in [(Some(mesh), None), (room.as_ref().map(|r| r.0.clone()), room.as_ref().map(|r| r.1))] {
            let Some(m) = m else { continue };
            count += m.idx.len() / 3;
            let mut mat = material("prop");
            if let Some(l) = inside {
                mat.set_shader_parameter("room", &true.to_variant());
                for (k, q) in ["lamp_a", "lamp_b"].iter().zip(l) { mat.set_shader_parameter(*k, &Vector4::new(q[0], q[1], q[2], q[3]).to_variant()); }
            } else { mat.set_shader_parameter("town", &town.to_variant()); if kind.starts_with("rock") { mat.set_shader_parameter("moss", &0.35f32.to_variant()); } }
            let mut i = MeshInstance3D::new_alloc();
            i.set_mesh(&to_mesh(&m));
            i.set_material_override(&mat);
            i.set_position(at);
            i.set_rotation(Vector3::new(0.0, yaw, 0.0));
            self.base_mut().add_child(&i);
        }
        count as i32
    }
}

type Lamps = [[f32; 4]; 2];
fn make(kind: &str, lod: usize) -> Option<(Mesh, Option<(Mesh, Lamps)>)> {
    use crate::{places, props, town};
    if let Some((m, _)) = region(kind, lod as u8) { return Some((m, None)); }
    if let Some(k) = kind.strip_prefix("house") {
        let h = town::house(k.parse().ok()?);
        return Some(match lod { 0 => (h.near, Some((h.room, h.lamps))), 1 => (h.far, None), _ => (h.dot, None) });
    }
    if let Some(k) = kind.strip_prefix("rock") { return Some((props::rock(k.parse().ok()?), None)); }
    if let Some(k) = kind.strip_prefix("stall") { return Some((town::stall(k.parse().ok()?), None)); }
    if let Some(k) = kind.strip_prefix("clutter") { return Some((town::clutter(k.parse().ok()?), None)); }
    Some((match kind {
        "gate" => places::gatehouse(places::slate()).mesh,
        "church" => places::church().mesh,
        "tower" => props::tower(3.3, 33.0, 21.0, places::slate()),
        "castle" => props::castle(),
        "well" => town::well(),
        "cart" => town::cart(),
        "lamp" => town::lamp_post(),
        "terrace" => places::terrace().mesh,
        "gazebo" => places::gazebo().mesh,
        "boat" => places::boat().mesh,
        "picnic" => places::picnic().mesh,
        "temple" => props::temple(),
        _ => return None,
    }, None))
}

/// `region/name`: every region file lists its own models.
fn region(kind: &str, lod: u8) -> Option<(Mesh, Mesh)> {
    use crate::*;
    let (r, n) = kind.split_once('/')?;
    match r { "cidade" => reg_cidade::model(n, lod), "vila" => reg_vila::model(n, lod), "floresta" => reg_floresta::model(n, lod), "litoral" => reg_litoral::model(n, lod), "magia" => reg_magia::model(n, lod), _ => None }
}
