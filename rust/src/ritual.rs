//! Spells that need a circle on a surface. The first one calls an ally: aim, lay the circle down, then stay
//! still. The heart of the circle shows the invitation as a QR code; it is worth nothing once the
//! concentration breaks or somebody has come through.
use crate::aura::{sheet, Ink};
use crate::engine::OceanEngine;
use godot::classes::image::Format;
use godot::classes::*;
use godot::prelude::*;

/// Page that opens the game with an invitation. What follows the `#` never leaves the browser.
pub const DOOR: &str = "https://j4marcos.github.io/ocean-engine/entrar/#";
/// How far away a circle can be laid, in metres.
const ARM: f32 = 14.0;
/// Room between the circle and its surface.
const LIFT: f32 = 0.14;
const SIZE: f32 = 2.55;
/// Seconds the circle takes to draw itself.
const DRAW: f32 = 2.6;

#[derive(Clone, Copy, PartialEq)]
pub enum Phase { Aim, Hold, Done, Broken }

pub struct Ritual {
    node: Gd<MeshInstance3D>,
    mat: Gd<ShaderMaterial>,
    pub phase: Phase,
    time: f32,
    since: f32,
    pub spot: Option<Transform3D>,
    /// where he stood when the concentration began
    stand: Vector3,
    code: String,
    qr: f32,
    /// 0 = the player's own view, 1 = over the circle
    lens: f32,
}

/// Where the view meets a surface: the circle's middle and frame (right, up, out of the surface).
fn surface(e: &OceanEngine, cam: &Transform3D, from: f32) -> Option<Transform3D> {
    let fwd = -cam.basis.col_c();
    let at = |d: f32| cam.origin + fwd * d;
    let mut d = from;
    while !e.solid(at(d)) { d += 0.12; if d > from + ARM { return None; } }
    let (mut a, mut b) = (d - 0.12, d);
    for _ in 0..8 { let m = (a + b) * 0.5; if e.solid(at(m)) { b = m } else { a = m } }
    let p = at(a);
    // out of the surface is where there is room, all around the point
    let mut out = Vector3::ZERO;
    for i in 0..60 {
        let y = 1.0 - (i as f32 + 0.5) / 30.0;
        let (s, c) = (i as f32 * 2.39996).sin_cos();
        let v = Vector3::new(c * (1.0 - y * y).sqrt(), y, s * (1.0 - y * y).sqrt());
        if !e.solid(p + v * 0.7) { out += v; }
    }
    let mut n = out.normalized_or_zero();
    if n == Vector3::ZERO { return None; }
    if n.y > 0.94 { n = Vector3::UP; } else if n.y.abs() < 0.2 { n = Vector3::new(n.x, 0.0, n.z).normalized(); }
    // the top points away from the viewer on the ground, to the sky on a wall
    let hint = if n.y > 0.7 { Vector3::new(fwd.x, 0.0, fwd.z) } else { Vector3::UP };
    let up = (hint - n * hint.dot(n)).normalized_or_zero();
    if up == Vector3::ZERO { return None; }
    Some(Transform3D::new(Basis::from_cols(up.cross(n), up, n), p + n * LIFT))
}

fn picture(text: &str) -> Option<Gd<ImageTexture>> {
    let q = qrcodegen::QrCode::encode_text(text, qrcodegen::QrCodeEcc::Low).ok()?;
    // the quiet border belongs to the code
    let n = q.size() + 8;
    let px: Vec<u8> = (0..n * n).map(|i| if q.get_module(i % n - 4, i / n - 4) { 0 } else { 255 }).collect();
    let img = Image::create_from_data(n, n, false, Format::L8, &PackedByteArray::from(px))?;
    ImageTexture::create_from_image(&img)
}

impl Ritual {
    pub fn new(parent: &mut Gd<Node>, ink: &Ink) -> Ritual {
        let (node, mat, _) = sheet(ink, "spell");
        parent.add_child(&node);
        Ritual { node, mat, phase: Phase::Aim, time: 0.0, since: 0.0, spot: None, stand: Vector3::ZERO, code: String::new(), qr: 0.0, lens: 0.0 }
    }
    pub fn remove(mut self) { self.node.queue_free(); }
    pub fn turn(&mut self, to: Phase) { self.phase = to; self.since = 0.0; }
    pub fn show(&mut self, code: &str) {
        if let Some(t) = picture(&format!("{DOOR}{code}")) { self.mat.set_shader_parameter("qr_tex", &t.to_variant()); self.code = code.into(); }
    }
    /// Has he moved away from his concentration?
    pub fn shaken(&mut self, at: Vector3, calm: bool) -> bool {
        // the last step before the spell may still end
        if self.since < 0.6 { self.stand = at; return !calm; }
        !calm || at.distance_to(self.stand) > 0.3
    }
    /// False once it is over. Moves the lens over the circle while it is held.
    pub fn update(&mut self, e: &OceanEngine, cam: &mut Gd<Camera3D>, him: Vector3, dt: f32) -> bool {
        self.time += dt;
        self.since += dt;
        let own = cam.get_global_transform();
        if self.phase == Phase::Aim { self.spot = surface(e, &own, (own.origin.distance_to(him) - 0.5).max(0.5)); }
        self.node.set_visible(self.spot.is_some());
        let over = matches!(self.phase, Phase::Done | Phase::Broken);
        if over && self.since > 1.2 { return false; }
        let Some(t) = self.spot else { return true };
        let end = if over { (self.since / 1.0).min(1.0) } else { 0.0 };
        let grow = SIZE * if self.phase == Phase::Done { 1.0 + end * 0.35 } else { 1.0 };
        self.node.set_global_transform(Transform3D::new(t.basis * Basis::from_scale(Vector3::new(grow, grow, 1.0)), t.origin));
        if self.phase == Phase::Hold && !self.code.is_empty() && self.since > DRAW * 0.8 { self.qr = (self.qr + dt / 0.9).min(1.0); }
        let aim = self.phase == Phase::Aim;
        let open = if aim || over { 1.0 } else { (self.since / DRAW).min(1.0) };
        for (k, v) in [("open", open), ("time", self.time), ("ghost", aim as i32 as f32), ("qr", if over { self.qr * (1.0 - end * 3.0).max(0.0) } else { self.qr }),
            ("fade", 1.0 - end), ("broken", if self.phase == Phase::Broken { end } else { 0.0 })] { self.mat.set_shader_parameter(k, &v.to_variant()); }
        // concentrated, he sees nothing but the circle
        self.lens = (self.lens + if self.phase == Phase::Hold && self.since > 0.3 { dt / 1.4 } else { -dt / 0.8 }).clamp(0.0, 1.0);
        if self.lens > 0.0 {
            let k = self.lens * self.lens * (3.0 - 2.0 * self.lens);
            let (up, n) = (t.basis.col_b(), t.basis.col_c());
            let way = (n * 0.93 - up * 0.37).normalized();
            let mut d = 1.2;
            while d < 7.4 && !e.solid(t.origin + way * (d + 0.4)) { d += 0.2; }
            let eye = t.origin + way * d;
            let there = Transform3D::new(Basis::looking_at_with(t.origin - eye, up), eye);
            cam.set_global_transform(own.interpolate_with(&there, k));
            let f = cam.get_fov();
            cam.set_fov(f + (44.0 - f) * k);
        }
        true
    }
}
trait Look { fn looking_at_with(to: Vector3, up: Vector3) -> Basis; }
impl Look for Basis {
    fn looking_at_with(to: Vector3, up: Vector3) -> Basis {
        let z = -to.normalized();
        let x = up.cross(z).normalized();
        Basis::from_cols(x, z.cross(x), z)
    }
}
