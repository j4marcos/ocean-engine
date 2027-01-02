//! Spells that need a circle on a surface. The first one calls an ally: aim, lay the circle down, and it stays
//! engraved there while its mage is near. Its heart shows the invitation as a QR code. Far from him it falls
//! apart, and the invitation with it. Whoever accepts comes out of the circle as through a gate.
use crate::aura::{sheet, Ink};
use crate::engine::OceanEngine;
use godot::classes::image::Format;
use godot::classes::*;
use godot::prelude::*;
use ocean_net::protocol::Gate;

/// Page that opens the game with an invitation. What follows the `#` never leaves the browser.
pub const DOOR: &str = "https://j4marcos.github.io/ocean-engine/entrar/#";
/// How far away a circle can be laid, in metres.
const ARM: f32 = 14.0;
const SIZE: f32 = 2.55;
/// Seconds the circle takes to draw itself, and to fall apart.
const DRAW: f32 = 2.6;
const FALL: f32 = 1.7;
/// Metres between the mage and his circle where it begins to weaken, and where it falls apart.
const WEAK: f32 = 14.0;
pub const FAR: f32 = 22.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Phase { Aim, Hold, Pass, Done, Broken }

pub struct Ritual {
    node: Gd<MeshInstance3D>,
    mat: Gd<ShaderMaterial>,
    light: Gd<OmniLight3D>,
    sparks: Gd<CpuParticles3D>,
    pub phase: Phase,
    time: f32,
    since: f32,
    pub spot: Option<Transform3D>,
    code: bool,
    qr: f32,
    gate: f32,
    /// someone is halfway through: how strongly the surface resists
    rub: f32,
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
    Some(Transform3D::new(Basis::from_cols(up.cross(n), up, n), p))
}

fn picture(text: &str) -> Option<Gd<ImageTexture>> {
    let q = qrcodegen::QrCode::encode_text(text, qrcodegen::QrCodeEcc::Low).ok()?;
    // one row of quiet all around: the frame of the circle is far enough away
    let n = q.size() + 2;
    let px: Vec<u8> = (0..n * n).map(|i| if q.get_module(i % n - 1, i / n - 1) { 0 } else { 255 }).collect();
    let img = Image::create_from_data(n, n, false, Format::L8, &PackedByteArray::from(px))?;
    ImageTexture::create_from_image(&img)
}

/// The circle's skin: a net that lies on every bump of the surface, or it would float over hollows.
fn cloth(e: &OceanEngine, t: &Transform3D) -> Gd<ArrayMesh> {
    const N: i32 = 28;
    let (n, deep) = (t.basis.col_c(), 0.6);
    let (mut pos, mut uv, mut idx) = (vec![], vec![], vec![]);
    for j in 0..=N { for i in 0..=N {
        let (x, y) = (i as f32 / N as f32 * 2.0 - 1.0, j as f32 / N as f32 * 2.0 - 1.0);
        let p = *t * Vector3::new(x * SIZE, y * SIZE, 0.0);
        // outside the round nothing is drawn
        let mut h = 0.0;
        if x * x + y * y < 1.15 {
            let mut a = deep;
            while a > -deep && !e.solid(p + n * a) { a -= 0.1; }
            // over an edge or a doorway it stays flat
            if a > -deep && a < deep { let (mut lo, mut hi) = (a, a + 0.1); for _ in 0..5 { let m = (lo + hi) * 0.5; if e.solid(p + n * m) { lo = m } else { hi = m } } h = hi; }
        }
        pos.push(Vector3::new(x, y, h + 0.02));
        uv.push(Vector2::new(x * 0.5 + 0.5, 0.5 - y * 0.5));
        if i < N && j < N { let a = j * (N + 1) + i; idx.extend([a, a + 1, a + N + 1, a + 1, a + N + 2, a + N + 1]); }
    } }
    let mut a = VarArray::new();
    a.resize(13, &Variant::nil());
    a.set(0, &PackedVector3Array::from(pos).to_variant());
    a.set(4, &PackedVector2Array::from(uv).to_variant());
    a.set(12, &PackedInt32Array::from(idx).to_variant());
    let mut m = ArrayMesh::new_gd();
    m.add_surface_from_arrays(mesh::PrimitiveType::TRIANGLES, &a);
    m
}

/// Splinters of light torn off where a body rubs against the surface.
fn sparks() -> Gd<CpuParticles3D> {
    let mut look = StandardMaterial3D::new_gd();
    look.set_shading_mode(base_material_3d::ShadingMode::UNSHADED);
    look.set_transparency(base_material_3d::Transparency::ALPHA);
    look.set_cull_mode(base_material_3d::CullMode::DISABLED);
    // after the circle, whose code replaces whatever is under it
    look.set_render_priority(if crate::aura::compat() { 21 } else { 1 });
    look.set_albedo(Color::from_rgb(0.75, 1.9, 2.6));
    let mut bit = BoxMesh::new_gd();
    bit.set_size(Vector3::new(0.014, 0.13, 0.014));
    bit.set_material(&look);
    let mut p = CpuParticles3D::new_alloc();
    p.set_mesh(&bit);
    p.set_amount(110);
    p.set_lifetime(0.55);
    p.set_use_local_coordinates(false);
    p.set_emission_shape(cpu_particles_3d::EmissionShape::RING);
    p.set_emission_ring_axis(Vector3::BACK);
    p.set_emission_ring_radius(0.42);
    p.set_emission_ring_inner_radius(0.26);
    p.set_emission_ring_height(0.02);
    p.set_direction(Vector3::BACK);
    p.set_spread(62.0);
    p.set_gravity(Vector3::new(0.0, -7.0, 0.0));
    p.set_param_min(cpu_particles_3d::Parameter::INITIAL_LINEAR_VELOCITY, 1.2);
    p.set_param_max(cpu_particles_3d::Parameter::INITIAL_LINEAR_VELOCITY, 4.6);
    p.set_param_min(cpu_particles_3d::Parameter::SCALE, 0.4);
    p.set_param_max(cpu_particles_3d::Parameter::SCALE, 1.2);
    p.set_particle_flag(cpu_particles_3d::ParticleFlags::ALIGN_Y_TO_VELOCITY, true);
    p.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
    p.set_emitting(false);
    p
}

/// The net's gate as a frame in the world, and back.
pub fn frame(g: &Gate) -> Transform3D {
    let v = |a: [f32; 3]| Vector3::new(a[0], a[1], a[2]);
    let (n, up) = (v(g.out).normalized(), v(g.up));
    let up = (up - n * n.dot(up)).normalized();
    Transform3D::new(Basis::from_cols(up.cross(n), up, n), v(g.pos))
}

impl Ritual {
    pub fn new(parent: &mut Gd<Node>, ink: &Ink) -> Ritual {
        let (mut node, mat, _) = sheet(ink, "spell");
        let mut light = OmniLight3D::new_alloc();
        light.set_color(Color::from_rgb(0.35, 0.85, 1.0));
        light.set_param(light_3d::Param::RANGE, 6.5);
        light.set_position(Vector3::new(0.0, 0.0, 0.9));
        light.set_param(light_3d::Param::ENERGY, 0.0);
        node.add_child(&light);
        let sparks = sparks();
        node.add_child(&sparks);
        parent.add_child(&node);
        Ritual { node, mat, light, sparks, phase: Phase::Aim, time: 0.0, since: 0.0, spot: None, code: false, qr: 0.0, gate: 0.0, rub: 0.0 }
    }
    /// Someone else's circle, already lying there.
    pub fn found(parent: &mut Gd<Node>, ink: &Ink, e: &OceanEngine, g: &Gate) -> Ritual {
        let mut r = Ritual::new(parent, ink);
        r.spot = Some(frame(g));
        r.lay(e);
        // guests see the same pattern, but no invitation: the page would call this one incomplete
        let mut k = 7u32;
        r.show(&(0..62).map(|_| { k = k.wrapping_mul(1103515245).wrapping_add(12345); (b'a' + (k >> 16) as u8 % 26) as char }).collect::<String>());
        r
    }
    pub fn remove(mut self) { ground(Vector4::ZERO); self.node.queue_free(); }
    pub fn turn(&mut self, to: Phase) { self.phase = to; self.since = 0.0; }
    /// Engraves it where it is aimed.
    pub fn lay(&mut self, e: &OceanEngine) {
        let Some(t) = self.spot else { return };
        e.stand(t.origin);
        self.node.set_mesh(&cloth(e, &t));
        self.turn(Phase::Hold);
    }
    pub fn gate(&self) -> Option<Gate> {
        let (t, a) = (self.spot?, |v: Vector3| [v.x, v.y, v.z]);
        Some(Gate { pos: a(t.origin), out: a(t.basis.col_c()), up: a(t.basis.col_b()) })
    }
    pub fn show(&mut self, code: &str) {
        if let Some(t) = picture(&format!("{DOOR}{code}")) { self.mat.set_shader_parameter("qr_tex", &t.to_variant()); self.code = true; }
    }
    /// 0 = whole, 1 = its mage is too far away.
    pub fn weak(&self, him: Vector3) -> f32 { self.spot.map_or(0.0, |t| ((t.origin.distance_to(him) - WEAK) / (FAR - WEAK)).clamp(0.0, 1.0)) }
    /// False once it is over. `through`: someone is crossing the surface at this moment. `coded`: the paint
    /// filter is on and leaves the QR code alone.
    pub fn update(&mut self, e: &OceanEngine, cam: &Gd<Camera3D>, him: Vector3, weak: f32, through: Option<Vector3>, coded: bool, dt: f32) -> bool {
        self.time += dt;
        self.since += dt;
        if self.phase == Phase::Aim {
            let own = cam.get_global_transform();
            self.spot = surface(e, &own, (own.origin.distance_to(him) - 0.5).max(0.5));
        }
        self.node.set_visible(self.spot.is_some());
        let over = matches!(self.phase, Phase::Done | Phase::Broken);
        if over && self.since > FALL { return false; }
        let Some(t) = self.spot else { return true };
        let end = if over { (self.since / FALL).min(1.0) } else { 0.0 };
        self.node.set_global_transform(t);
        // the net is in circle units across, in metres outward
        self.node.set_scale(Vector3::new(SIZE, SIZE, 1.0));
        let go = |a: &mut f32, to: bool, up: f32, down: f32| *a = (*a + if to { dt / up } else { -dt / down }).clamp(0.0, 1.0);
        // the pattern stays to the end, and crumbles with the rest
        go(&mut self.qr, self.code && (self.phase != Phase::Hold || self.since > DRAW * 0.8), 0.9, 0.5);
        go(&mut self.gate, self.phase == Phase::Pass, 0.8, 0.9);
        go(&mut self.rub, through.is_some(), 0.15, 0.35);
        let aim = self.phase == Phase::Aim;
        let open = if self.phase == Phase::Hold { (self.since / DRAW).min(1.0) } else { 1.0 };
        for (k, v) in [("open", open), ("time", self.time), ("ghost", aim as i32 as f32), ("qr", self.qr), ("end", end), ("weak", weak), ("gate", self.gate), ("rub", self.rub), ("coded", coded as i32 as f32)] { self.mat.set_shader_parameter(k, &v.to_variant()); }
        if let Some(p) = through {
            let q = p - t.origin;
            let q = Vector2::new(q.dot(t.basis.col_a()), q.dot(t.basis.col_b()));
            self.mat.set_shader_parameter("body", &q.to_variant());
            self.sparks.set_position(Vector3::new(q.x / SIZE, q.y / SIZE, 0.04));
        }
        // the sparks must not be stretched with the net
        self.sparks.set_scale(Vector3::new(1.0 / SIZE, 1.0 / SIZE, 1.0));
        self.sparks.set_emitting(through.is_some());
        let beat = 0.85 + 0.15 * (self.time * 23.0).sin() * (self.time * 7.1).sin();
        self.light.set_param(light_3d::Param::ENERGY, if aim { 0.0 } else { (0.22 * open + 0.30 * self.gate + 0.50 * self.rub * beat) * (1.0 - end) * (1.0 - 0.6 * weak) });
        // grass lies flat where the circle is cut into the ground
        ground(if aim || t.basis.col_c().y < 0.6 { Vector4::ZERO } else { Vector4::new(t.origin.x, t.origin.z, t.origin.y, (self.since * 1.2).min(1.0).max(if self.phase == Phase::Hold { 0.0 } else { 1.0 }) * (1.0 - end)) });
        true
    }
}
fn ground(v: Vector4) { RenderingServer::singleton().global_shader_parameter_set("g_seal", &v.to_variant()); }
