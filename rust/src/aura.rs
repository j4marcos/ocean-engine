//! The arcane sight: whoever is looked at steadily is read, and a magic circle fills in behind them layer by
//! layer. The name stands in plain letters at the top; what the Chinese says is true: who they are here, how they move, how far they are.
use crate::avatar::Seen;
use crate::engine::material;
use godot::classes::image::Format;
use godot::classes::sub_viewport::UpdateMode;
use godot::classes::*;
use godot::prelude::*;

// After changing any writing here run `python3 rust/src/aura/glifos.py`: it draws every sign used below.
/// Ancient Daoist verse of the golden light.
const VERSE: &str = "天地玄宗万炁本根广修亿劫证吾神通三界内外惟道独尊体有金光覆映吾身";
/// The eight trigrams, each followed by its name and element; the halo shows every third sign.
const SIGNS: &str = "☰乾天☱兑泽☲离火☳震雷☴巽风☵坎水☶艮山☷坤地·金木水火土·";
/// The twenty-eight mansions of the moon.
const STARS: &str = "角亢氐房心尾箕斗牛女虚危室壁奎娄胃昴毕觜参井鬼柳星张翼轸";
const DIGITS: &str = "零一二三四五六七八九";

const GLYPHS: &str = include_str!("aura/glyphs.txt");


/// Room for what is told about them; with the other writings it must fit `signs` in aura.gdshader.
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
pub enum Role { Host, Guest }

fn story(s: &Seen, role: Role, far: f32, dark: bool) -> String {
    let speed = s.vel.length();
    let who = match role { Role::Host => "此界之主", Role::Guest => "异界来客" };
    let does = match (s.mounted, speed > 1.0) { (true, true) => "御帚乘风", (true, false) => "悬空凝神", (false, true) => "踏地而行", (false, false) => "静立观心" };
    let mut o = format!("{who}·{does}·高{}米·", count(s.pos.y.max(0.0) as u32));
    if speed > 1.0 { o += &format!("速{}米·", count(speed as u32)); }
    o += &format!("距{}米·", count(far as u32));
    if dark { o += "灯火长明·"; }
    o
}

/// What all halos share.
pub struct Ink { mesh: Gd<QuadMesh>, atlas: Gd<ImageTexture> }

impl Ink {
    pub fn new() -> Ink {
        let mut img = Image::new_gd();
        img.load_png_from_buffer(&PackedByteArray::from(include_bytes!("aura/glyphs.png").as_slice()));
        img.convert(Format::R8);
        img.generate_mipmaps();
        let atlas = ImageTexture::create_from_image(&img).expect("signs");
        let mut mesh = QuadMesh::new_gd();
        mesh.set_size(Vector2::new(2.0, 2.0));
        Ink { mesh, atlas }
    }
}

/// Gives a circle its signs: the writings that never change, and room for one that does.
fn write(mat: &mut Gd<ShaderMaterial>, ink: &Ink) -> Vec<i32> {
    let (mut text, mut span) = (vec![], vec![]);
    for s in [VERSE, SIGNS, STARS] { let g = signs(s); span.push(Vector2::new(text.len() as f32, g.len() as f32)); text.extend(g); }
    span.push(Vector2::new(text.len() as f32, 1.0));
    mat.set_shader_parameter("span", &PackedVector2Array::from(span).to_variant());
    mat.set_shader_parameter("atlas", &ink.atlas.to_variant());
    mat.set_shader_parameter("signs", &PackedInt32Array::from(text.clone()).to_variant());
    text
}
/// The renderer of browsers and phones, without compute passes.
pub fn compat() -> bool { RenderingServer::singleton().get_current_rendering_method().to_string() == "gl_compatibility" }
/// A flat sheet for a magic circle, with its material.
pub fn sheet(ink: &Ink, shader: &str) -> (Gd<MeshInstance3D>, Gd<ShaderMaterial>, Vec<i32>) {
    let mut mat = material(shader);
    let text = write(&mut mat, ink);
    let mut node = MeshInstance3D::new_alloc();
    node.set_mesh(&ink.mesh);
    node.set_material_override(&mat);
    node.set_custom_aabb(Aabb::new(Vector3::splat(-4.0), Vector3::splat(8.0)));
    node.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
    node.set_visible(false);
    // over the quads of the arcane sight that phones use (main.gd, _lens)
    if compat() { mat.set_render_priority(20); }
    (node, mat, text)
}

/// Seconds of steady looking until someone is read to the last layer, and until they are forgotten again.
const READ: f32 = 4.5;
const FORGET: f32 = 0.6;

pub struct Halo {
    root: Gd<MeshInstance3D>,
    mat: Gd<ShaderMaterial>,
    text: Vec<i32>,
    wait: f32,
    time: f32,
    /// how much has been read, and how visible that still is
    known: f32,
    fade: f32,
}

impl Halo {
    pub fn new(parent: &mut Gd<Node>, ink: &Ink, name: &str, seed: u16) -> Halo {
        let (mut root, mut mat, text) = sheet(ink, "aura");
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
        mat.set_shader_parameter("name_wide", &(size.x / size.y).to_variant());
        Halo { root, mat, text, wait: 0.0, time: seed as f32 * 2.3, known: 0.0, fade: 0.0 }
    }
    pub fn remove(mut self) { self.root.queue_free(); }

    /// `looked`: is this the one being read? Answers false once nothing of the circle is left.
    pub fn update(&mut self, s: &Seen, eye: Vector3, looked: bool, role: Role, me: Vector3, dark: bool, dt: f32) -> bool {
        if looked { self.known = (self.known + dt / READ).min(1.0); self.fade = (self.fade + dt / 0.25).min(1.0); }
        else { self.fade -= dt / FORGET; if self.fade <= 0.0 { return false; } }
        self.root.set_visible(true);
        self.time += dt;
        self.wait -= dt;
        if self.wait <= 0.0 {
            self.wait = 0.5;
            let mut g = signs(&story(s, role, me.distance_to(s.pos), dark));
            g.truncate(LIVE);
            let mut all = self.text.clone();
            self.mat.set_shader_parameter("live_len", &(g.len() as i32).to_variant());
            all.extend(g);
            all.resize(self.text.len() + LIVE, -1);
            self.mat.set_shader_parameter("signs", &PackedInt32Array::from(all).to_variant());
        }
        let mid = s.pos + Vector3::new(0.0, 1.0, 0.0);
        // it can be read from anywhere: far away the circle grows as fast as the wizard shrinks
        let size = (eye.distance_to(mid) / 8.5).max(1.0);
        self.root.set_position(mid);
        self.root.set_scale(Vector3::splat(size));
        for (k, v) in [("size", size), ("open", self.known), ("time", self.time), ("fade", self.fade)] { self.mat.set_shader_parameter(k, &v.to_variant()); }
        true
    }
}
