//! The arcane sight: rings of writing around every wizard. The name stays in plain letters on the ring
//! that faces the viewer; what the Chinese says is true: who they are here, how they move, how far they are.
use crate::avatar::Seen;
use crate::engine::material;
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::*;
use godot::obj::EngineEnum;
use godot::prelude::*;

// After changing any writing here run `python3 rust/src/aura/glifos.py`: it draws every sign used below.
/// Ancient Daoist verse of the golden light.
const VERSE: &str = "天地玄宗万炁本根广修亿劫证吾神通三界内外惟道独尊体有金光覆映吾身";
/// The five elements and the eight trigrams.
const SIGNS: &str = "☰乾天☱兑泽☲离火☳震雷☴巽风☵坎水☶艮山☷坤地·金木水火土·";
/// The twenty-eight mansions of the moon.
const STARS: &str = "角亢氐房心尾箕斗牛女虚危室壁奎娄胃昴毕觜参井鬼柳星张翼轸";
const DIGITS: &str = "零一二三四五六七八九";

const GLYPHS: &str = include_str!("aura/glyphs.txt");


/// Must match aura.gdshader.
const RINGS: usize = 7;
const LIVE: usize = 48;
const FONT: i32 = 84;

fn signs(s: &str) -> Vec<i32> { s.chars().map(|c| GLYPHS.chars().position(|g| g == c).map_or(-1, |i| i as i32)).collect() }

/// 286 -> 二百八十六
fn count(n: u32) -> String {
    let d: Vec<char> = DIGITS.chars().collect();
    if n >= 10000 { return format!("{}万{}", count(n / 10000), if n % 10000 >= 1000 { count(n % 10000) } else { String::new() }); }
    if n == 0 { return d[0].to_string(); }
    let (mut o, mut gap) = (String::new(), false);
    for (v, u) in [(1000, "千"), (100, "百"), (10, "十"), (1, "")] {
        let k = (n / v % 10) as usize;
        if k == 0 { gap = !o.is_empty(); continue; }
        if gap { o.push(d[0]); gap = false; }
        if !(k == 1 && v == 10 && o.is_empty()) { o.push(d[k]); }
        o.push_str(u);
    }
    o
}

#[derive(Clone, Copy, PartialEq)]
pub enum Role { Alone, Host, Guest }

fn story(s: &Seen, role: Role, far: Option<f32>, dark: bool) -> String {
    let speed = s.vel.length();
    let who = match role { Role::Alone => "独行法师", Role::Host => "此界之主", Role::Guest => "异界来客" };
    let does = match (s.mounted, speed > 1.0) { (true, true) => "御帚乘风", (true, false) => "悬空凝神", (false, true) => "踏地而行", (false, false) => "静立观心" };
    let mut o = format!("{who}·{does}·高{}米·", count(s.pos.y.max(0.0) as u32));
    if speed > 1.0 { o += &format!("速{}米·", count(speed as u32)); }
    if let Some(f) = far { o += &format!("距{}米·", count(f as u32)); }
    if dark { o += "灯火长明·"; }
    o
}

/// What all halos share.
pub struct Ink { mesh: Gd<ArrayMesh>, atlas: Gd<ImageTexture> }

impl Ink {
    pub fn new() -> Ink {
        let mut img = Image::new_gd();
        img.load_png_from_buffer(&PackedByteArray::from(include_bytes!("aura/glyphs.png").as_slice()));
        img.convert(Format::R8);
        img.generate_mipmaps();
        let atlas = ImageTexture::create_from_image(&img).expect("signs");
        // flat strips; the shader bends each one into its ring
        const SEG: usize = 96;
        let (mut v, mut uv, mut uv2, mut idx) = (vec![], vec![], vec![], vec![]);
        // the ring of the name comes last, over the others
        for r in (0..RINGS).rev() {
            let b = v.len() as i32;
            for i in 0..=SEG { for k in 0..2 {
                v.push(Vector3::ZERO);
                uv.push(Vector2::new(i as f32 / SEG as f32, k as f32));
                uv2.push(Vector2::new(r as f32, 0.0));
            } }
            for i in 0..SEG as i32 { let q = b + i * 2; idx.extend([q, q + 1, q + 2, q + 1, q + 3, q + 2]); }
        }
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(v).to_variant());
        a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(uv).to_variant());
        a.set(ArrayType::TEX_UV2.ord() as usize, &PackedVector2Array::from(uv2).to_variant());
        a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(idx).to_variant());
        let mut mesh = ArrayMesh::new_gd();
        mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
        Ink { mesh, atlas }
    }
}

pub struct Halo {
    root: Gd<MeshInstance3D>,
    mat: Gd<ShaderMaterial>,
    text: Vec<i32>,
    wait: f32,
    time: f32,
    few: f32,
}

impl Halo {
    pub fn new(parent: &mut Gd<Node>, ink: &Ink, name: &str, seed: u16) -> Halo {
        let mut mat = material("aura");
        let mut root = MeshInstance3D::new_alloc();
        root.set_mesh(&ink.mesh);
        root.set_material_override(&mat);
        root.set_custom_aabb(Aabb::new(Vector3::splat(-3.0), Vector3::splat(6.0)));
        root.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
        root.set_visible(false);
        // the name is written once, by the game's own font, whatever its alphabet
        let mut l = Label::new_alloc();
        l.set_text(name);
        l.add_theme_font_size_override("font_size", FONT);
        let mut page = SubViewport::new_alloc();
        page.set_transparent_background(true);
        page.set_disable_3d(true);
        page.add_child(&l);
        root.add_child(&page);
        parent.add_child(&root);
        let size = l.get_minimum_size().clamp(Vector2::new(16.0, 16.0), Vector2::new(1600.0, 160.0));
        page.set_size(Vector2i::new(size.x.ceil() as i32, size.y.ceil() as i32));
        page.set_update_mode(UpdateMode::ONCE);
        if let Some(t) = page.get_texture() { mat.set_shader_parameter("name_tex", &t.to_variant()); }
        mat.set_shader_parameter("name_cells", &(size.x / size.y).to_variant());
        mat.set_shader_parameter("atlas", &ink.atlas.to_variant());
        let mut text = vec![];
        let mut span = vec![];
        for s in [VERSE, SIGNS, STARS] { let g = signs(s); span.push(Vector2::new(text.len() as f32, g.len() as f32)); text.extend(g); }
        span.push(Vector2::new(text.len() as f32, 1.0));
        mat.set_shader_parameter("span", &PackedVector2Array::from(span).to_variant());
        Halo { root, mat, text, wait: 0.0, time: seed as f32 * 2.3, few: 0.0 }
    }
    pub fn remove(mut self) { self.root.queue_free(); }
    pub fn hide(&mut self) { self.root.set_visible(false); }

    /// `open` 0..1: how far the sight has opened. `crowd`: how many are nearer than this one. `me`: distance to oneself is not worth writing.
    pub fn update(&mut self, s: &Seen, eye: Vector3, open: f32, role: Role, crowd: usize, me: Option<Vector3>, dark: bool, dt: f32) {
        self.root.set_visible(open > 0.0);
        if open <= 0.0 { self.wait = 0.0; return; }
        self.time += dt;
        self.wait -= dt;
        if self.wait <= 0.0 {
            self.wait = 0.5;
            let mut g = signs(&story(s, role, me.map(|m| m.distance_to(s.pos)), dark));
            g.truncate(LIVE);
            let mut all = self.text.clone();
            self.mat.set_shader_parameter("live_len", &(g.len() as i32).to_variant());
            all.extend(g);
            all.resize(self.text.len() + LIVE, -1);
            self.mat.set_shader_parameter("signs", &PackedInt32Array::from(all).to_variant());
        }
        let mid = s.pos + Vector3::new(0.0, 1.0, 0.0);
        let to = eye - mid;
        let far = to.length();
        // the name can be read from anywhere: far away the rings grow as fast as the wizard shrinks
        let size = (far / 11.0).max(1.0);
        // in a crowd full halos would tangle: the nearest keep theirs, then two rings, then the name alone
        let want = ((far - 50.0) / 40.0).clamp(0.0, 1.0).max(if crowd < 6 { 0.0 } else if crowd < 14 { 1.0 } else { 2.0 });
        self.few += (want - self.few).clamp(-dt * 2.5, dt * 2.5);
        self.root.set_position(mid);
        self.root.set_scale(Vector3::splat(size));
        for (k, v) in [("face", to.x.atan2(to.z)), ("size", size), ("open", open), ("time", self.time), ("few", self.few)] {
            self.mat.set_shader_parameter(k, &v.to_variant());
        }
    }
}
