//! The ship one can board and sail. `hull` and `rig` are her models, `drive` how she moves,
//! `aboard` (a child of flight.rs) what the wizard does on her.
pub mod drive;
pub mod hull;
pub mod rig;

use crate::engine::{material, to_mesh, OceanEngine};
use crate::mesh::Mesh;
use crate::walk::Walls;
use drive::{Drive, Orders, TOP};
use godot::classes::*;
use godot::prelude::*;
use std::f32::consts::TAU;
use std::sync::Arc;

/// Where she waits at anchor: x, z, heading. Between the castle city and the lighthouse, bow toward the open sea.
pub const BERTH: (f32, f32, f32) = (-2250.0, 1600.0, 1.94);

fn v3(a: [f32; 3]) -> Vector3 { Vector3::new(a[0], a[1], a[2]) }
fn arr(v: Vector3) -> [f32; 3] { [v.x, v.y, v.z] }

/// prop.gdshader paints by place in the world; on something that moves the strokes would swim and the tints flicker.
/// Here they are bound to the model instead.
fn moving_prop() -> Gd<ShaderMaterial> {
    let mut m = material("prop");
    let mut code = m.get_shader().unwrap().get_code().to_string().replace("\"common.gdshaderinc\"", "\"res://shaders/common.gdshaderinc\"");
    for (a, b) in [
        ("v_id = h1(floor(o.xz));", "v_id = 0.31;"),
        ("vec3 a = abs(wn);\n\tvec2 uv = a.y > 0.75 ? wp.xz : (a.x > a.z ? wp.yz : wp.yx);", "vec3 a = abs(ln);\n\tvec2 uv = a.y > 0.75 ? lp.xz : (a.x > a.z ? lp.yz : lp.yx);"),
        ("uv + wp.y", "uv + lp.y"),
        // no bleaching of whatever faces +Z: that is all the helmsman sees
        ("dot(ln, vec3(0.35, 0.55, 0.75)) + (d.g - 0.5) * 0.8", "ln.y * 0.9 - 0.15"),
        ("vec3(2.4, 1.25, 0.45) * on", "vec3(2.4, 1.25, 0.45)"),
    ].into_iter().chain(hull::PAINT.iter().copied()) {
        if !code.contains(a) { godot_error!("prop.gdshader changed, the ship needs: {a}"); }
        code = code.replacen(a, b, 1);
    }
    let mut s = Shader::new_gd();
    // written from a file that may be flat already: start it from its painted state
    s.set_code(&code.replacen("#define SOLID\n", "", 1));
    crate::engine::written(&mut s, 1, true);
    m.set_shader(&s);
    m
}

/// A sail: its cloth, belly at full wind, and the mast it turns with.
struct Sail { mat: Gd<ShaderMaterial>, belly: f32, across: bool, mast: Option<usize> }

struct Around<'a> { e: &'a OceanEngine }
impl drive::Sea for Around<'_> {
    fn bed(&self, x: f32, z: f32) -> f32 { self.e.raw(x, z) }
    fn swell(&self, x: f32, z: f32) -> f32 { self.e.swell(x, z) }
    fn shove(&self, x: f32, z: f32, r: f32) -> Option<[f32; 2]> {
        if let Some(v) = self.e.solids.push([x, 2.0, z], r) { if v[0].hypot(v[2]) > 0.01 { return Some([v[0], v[2]]); } }
        for s in crate::scatter::MOORED {
            // places on land hold no ship (see landmarks in scatter.rs)
            if self.e.raw(s.0, s.1) >= -4.0 { continue; }
            let (dx, dz) = (x - s.0, z - s.1);
            let d = dx.hypot(dz).max(0.01);
            if d < 13.0 + r { let k = (13.0 + r - d) / d; return Some([dx * k, dz * k]); }
        }
        None
    }
}

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct Ship {
    base: Base<Node3D>,
    pub drive: Drive,
    pub walls: Arc<Walls>,
    /// what stops the camera: decks, sides and cabin. It passes masts, rails and cargo, or it would jump at each one.
    pub bulk: Arc<Walls>,
    sails: Vec<Sail>,
    masts: Vec<Gd<Node3D>>,
    flags: Vec<Gd<Node3D>>,
    wheel: Option<Gd<Node3D>>,
    rudder: Option<Gd<Node3D>>,
    anchors: Vec<Gd<Node3D>>,
    cables: Vec<Gd<Node3D>>,
    lamps: Vec<Gd<OmniLight3D>>,
    ring: Option<Gd<ShaderMaterial>>,
    wake: Option<Gd<ShaderMaterial>>,
    trail: Vec<[f32; 4]>,
    fill: f32,
    press: [f32; 2],
    /// metres of open water ahead, as far as the lookout sees
    clear: f32,
    watch: f32,
    /// distance versions: the detailed hull and the plain one, the cabin and the dim door that stands for it
    near: Option<Gd<MeshInstance3D>>,
    far: Option<Gd<MeshInstance3D>>,
    cabin: Option<Gd<MeshInstance3D>>,
    plug: Option<Gd<MeshInstance3D>>,
    /// 0 close by, 1 cabin gone, 2 plain hull
    level: u8,
    /// sails taken in by hand for pictures: foremast and jibs
    furled: bool,
    /// sailed in another player's world: here she only goes where she is told to be
    pub afar: Option<Drive>,
}

#[godot_api]
impl INode3D for Ship {
    fn init(base: Base<Node3D>) -> Self {
        let mut w = Walls::default();
        let k = w.kit(hull::boxes(), None);
        w.place([0.0; 3], 0.0, k);
        let mut c = Walls::default();
        let k = c.kit(hull::boxes().into_iter().filter(|b| { let l = |k: usize| b.hi[k] - b.lo[k]; l(0).max(l(2)) > 1.0 && l(1) > 1.6 || l(0) > 2.4 && l(2) > 0.5 }).map(|mut b| { b.hi[1] = b.hi[1].max(b.lo[1] + 0.95); b }).collect(), None);
        c.place([0.0; 3], 0.0, k);
        Self { base, bulk: Arc::new(c), drive: Drive::new(BERTH.0, BERTH.1, BERTH.2), walls: Arc::new(w), sails: vec![], masts: vec![], flags: vec![], wheel: None, rudder: None, anchors: vec![], cables: vec![], lamps: vec![], ring: None, wake: None, trail: vec![], fill: 0.0, press: [1.0; 2], clear: 999.0, watch: 0.0, near: None, far: None, cabin: None, plug: None, level: 0, furled: false, afar: None }
    }
    fn ready(&mut self) {
        let wood = moving_prop();
        let mut room = wood.duplicate_resource();
        room.set_shader_parameter("room", &true.to_variant());
        for (n, l) in ["lamp_a", "lamp_b"].iter().zip(hull::LAMPS) { room.set_shader_parameter(*n, &Vector4::new(l[0], l[1], l[2], l[3]).to_variant()); }
        let mut me: Gd<Node3D> = self.to_gd().upcast();
        self.near = Some(part(&mut me, &hull::body(), &wood));
        let mut n = part(&mut me, &hull::cabin(), &room);
        // closed in by the hull, which already keeps the sun out
        n.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
        self.cabin = Some(n);
        let hung = |me: &mut Gd<Node3D>, p: [f32; 3]| { let mut n = Node3D::new_alloc(); n.set_position(v3(p)); me.add_child(&n); n };
        let cloth = |belly: f32, w: f32, h: f32, crest: f32| { let mut m = material("sail"); m.set_shader_parameter("span", &Vector2::new(w, h).to_variant()); m.set_shader_parameter("crest", &crest.to_variant()); m.set_shader_parameter("belly", &belly.to_variant()); m };
        for k in 0..2 {
            let mut n = hung(&mut me, [0., 0., rig::mast_z(k)]);
            part(&mut n, &rig::yards(k), &wood);
            for q in 0..2 {
                let (w, h, b) = rig::SPAN[k][q];
                let m = cloth(b, w, h, if k == 1 && q == 0 { 0.85 } else { 0.0 });
                part(&mut n, &rig::square(k, q), &m);
                self.sails.push(Sail { mat: m, belly: b, across: true, mast: Some(k) });
            }
            self.masts.push(n);
        }
        let mut n = hung(&mut me, [0., 0., rig::mast_z(2)]);
        let (spar, sail) = rig::lateen();
        part(&mut n, &spar, &wood);
        let (w, h, b) = rig::LATEEN;
        let m = cloth(b, w, h, 0.0);
        part(&mut n, &sail, &m);
        self.sails.push(Sail { mat: m, belly: b, across: false, mast: Some(2) });
        self.masts.push(n);
        for k in 0..2 { let (w, h, b) = rig::JIB[k]; let m = cloth(b, w, h, 0.0); part(&mut me, &rig::jib(k), &m); self.sails.push(Sail { mat: m, belly: b, across: false, mast: None }); }
        for (k, (l, h, y)) in rig::PENNANT.into_iter().enumerate() {
            let mut n = hung(&mut me, [0., y, rig::mast_z(k)]);
            let mut m = cloth(0.0, l, h, 0.0);
            m.set_shader_parameter("flag", &1.0f32.to_variant());
            part(&mut n, &rig::pennant(l, h, crate::mesh::hex(0x9c2f2a)), &m);
            self.flags.push(n);
        }
        let mut n = hung(&mut me, [0., hull::QUARTER + 1.10, hull::WHEEL[2] + 0.30]);
        part(&mut n, &hull::wheel(), &wood);
        self.wheel = Some(n);
        let mut n = hung(&mut me, [0., 0., hull::STERN + 0.05]);
        part(&mut n, &hull::rudder(), &wood);
        self.rudder = Some(n);
        let c = hull::CATHEAD;
        for s in [-1.0f32, 1.0] {
            let at = [s * c[0], c[1], c[2]];
            let mut n = hung(&mut me, at);
            part(&mut n, &hull::anchor(), &wood);
            self.anchors.push(n);
            let mut n = hung(&mut me, at);
            part(&mut n, &hull::cable(), &wood);
            n.set_scale(Vector3::new(1.0, 0.05, 1.0));
            self.cables.push(n);
        }
        for (p, r, e) in hull::GLOW {
            let mut l = OmniLight3D::new_alloc();
            l.set_color(Color::from_rgb(1.0, 0.68, 0.34));
            l.set_param(light_3d::Param::RANGE, r);
            l.set_param(light_3d::Param::ENERGY, e);
            l.set_position(v3(p));
            l.set_visible(false);
            me.add_child(&l);
            self.lamps.push(l);
        }
        let far = hull::far();
        let mut n = part(&mut me, &far, &wood);
        n.set_visible(false);
        if crate::engine::PHONE {
            n.set_visibility_range_end(150.0);
            // hidden and shown together with the other
            let mut less = n.clone().upcast();
            part(&mut less, &far.lighter(0.40), &wood).set_visibility_range_begin(150.0);
        }
        self.far = Some(n);
        // from afar the open door shows a dim room instead of the sea behind her
        let mut m = Mesh::default();
        let (w, z) = (0.75, 7.06);
        // lamp light falls off toward the floor
        for (y0, y1, c, g) in [(hull::MAIN - 0.10, hull::MAIN + 0.55, 0x241a16, 0.05), (hull::MAIN + 0.55, hull::MAIN + 1.35, 0x2e211a, 0.10), (hull::MAIN + 1.35, hull::MAIN + 2.05, 0x3a2820, 0.17)] {
            m.quad([w, y0, z], [-w, y0, z], [-w, y1, z], [w, y1, z], crate::mesh::hex(c), [g, 0.0]);
        }
        let mut n = part(&mut me, &m, &wood);
        n.set_visible(false);
        self.plug = Some(n);
        let mut m = material("ship_foam");
        m.set_shader_parameter("ring", &1.0f32.to_variant());
        let mut n = part(&mut me, &rig::skirt(), &m);
        n.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
        n.set_custom_aabb(Aabb::new(Vector3::new(-12., -6., -26.), Vector3::new(24., 12., 50.)));
        self.ring = Some(m);
        let m = material("ship_foam");
        let mut n = part(&mut me, &rig::ribbon(), &m);
        n.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
        n.set_custom_aabb(Aabb::new(Vector3::splat(-400.0), Vector3::splat(800.0)));
        self.wake = Some(m);
        self.trail = vec![[BERTH.0, BERTH.1, -99.0, 0.0]; rig::TRAIL];
        let f = self.frame();
        self.base_mut().set_global_transform(f);
    }
}

fn part(to: &mut Gd<Node3D>, m: &Mesh, mat: &Gd<ShaderMaterial>) -> Gd<MeshInstance3D> {
    let mut n = MeshInstance3D::new_alloc();
    n.set_mesh(&to_mesh(m));
    n.set_material_override(mat);
    n.set_extra_cull_margin(3.0);
    to.add_child(&n);
    n
}

impl Ship {
    /// Her place in the world, bow toward -Z.
    pub fn frame(&self) -> Transform3D {
        let d = &self.drive;
        let b = Basis::from_axis_angle(Vector3::UP, d.yaw) * Basis::from_axis_angle(Vector3::RIGHT, d.pitch) * Basis::from_axis_angle(Vector3::BACK, d.roll);
        Transform3D::new(b, Vector3::new(d.x, d.y - 0.15, d.z))
    }
    pub fn velocity(&self) -> Vector3 { let d = &self.drive; let f = d.ahead(); Vector3::new(f[0], 0.0, f[1]) * d.speed + Vector3::new(-f[1], 0.0, f[0]) * d.sway }
    /// Deck under feet at a point of her own frame.
    pub fn floor(&self, p: Vector3) -> Option<f32> { self.walls.floor(arr(p), 0.2) }
    /// How much she carries along whoever hovers at a point of her frame: 1 above the decks and among the sails, fading outside.
    pub fn over(&self, p: Vector3) -> f32 {
        use crate::noise::smooth;
        let out = |v: f32, a: f32| 1.0 - smooth(a, a + 5.0, v);
        out(p.y, 24.0) * out(p.x.abs(), 6.0) * out(p.z, 17.0) * out(-p.z, 19.0) * (p.y > 0.5) as i32 as f32
    }

    /// Back to our own sea, where she was left.
    pub fn restore(&mut self, d: Drive) { self.afar = None; self.drive = d; self.trail = vec![[d.x, d.z, -99.0, 0.0]; rig::TRAIL]; }

    /// Swaps versions by distance, both in the same frame; a little slack keeps it from flickering at the border.
    fn dress(&mut self, away: f32) {
        let was = self.level;
        // phones: her hull alone is as much as a whole quarter of the city
        let (near, mid) = if crate::engine::PHONE { (24.0, 42.0) } else { (45.0, 120.0) };
        let edge = |at: f32, l: u8| away > if was >= l { at - 5.0 } else { at };
        let now = if edge(mid, 2) { 2 } else if edge(near, 1) { 1 } else { 0 };
        if now == was { return; }
        self.level = now;
        let show = |n: &mut Option<Gd<MeshInstance3D>>, on: bool| if let Some(n) = n { n.set_visible(on); };
        show(&mut self.near, now < 2);
        show(&mut self.far, now == 2);
        show(&mut self.cabin, now == 0);
        show(&mut self.plug, now == 1);
        for n in self.anchors.iter_mut().chain(&mut self.cables).chain(self.wheel.as_mut()) { n.set_visible(now < 2); }
    }

    pub fn advance(&mut self, e: &OceanEngine, o: Orders, dt: f32) {
        if let Some(d) = self.afar {
            let leap = (d.x - self.drive.x).hypot(d.z - self.drive.z) > 60.0;
            self.drive = d;
            if leap { self.trail = vec![[d.x, d.z, -99.0, 0.0]; rig::TRAIL]; }
        } else { self.drive.step(&Around { e }, o, dt); }
        self.watch -= dt;
        if self.watch < 0.0 {
            self.watch = 0.25;
            let d = &self.drive;
            // along the way she really goes, drift included
            let v = self.velocity();
            let f = if v.length() > 1.0 { [v.x / v.length(), v.z / v.length()] } else { d.ahead() };
            self.clear = (1..30).map(|k| k as f32 * 12.0 + 12.0).find(|l| e.raw(d.x + f[0] * l, d.z + f[1] * l) > -drive::DRAUGHT).unwrap_or(999.0);
        }
        let f = self.frame();
        self.base_mut().set_global_transform(f);
        if let Some(c) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) { self.dress((c.get_global_position() - f.origin).length()); }
        let d = self.drive;
        let now = e.seconds();
        let rush = (d.speed / TOP).clamp(0.0, 1.0);
        // sails: how full, which way, and whether they shake
        let r = 1.0 - (-1.3 * dt).exp();
        self.fill += (d.gust - self.fill) * r;
        // wind on the fore and on the main yards, softened so that cloth does not snap from one side to the other
        for (q, yard) in self.press.iter_mut().zip([d.fore, d.brace]) { *q += (d.press(yard) - *q) * (1.0 - (-2.2 * dt).exp()); }
        let side = -d.slant().sin();
        let turn = |k: usize| if k == 0 { d.fore } else if k == 1 { d.brace } else { (d.brace * 0.8).clamp(-0.55, 0.55) };
        for s in &mut self.sails {
            if let Some(k) = s.mast { s.mat.set_shader_parameter("brace", &turn(k).to_variant()); }
            // edge on, a square sail empties and shakes; from ahead the wind lays it back against the mast. The others hold longer
            let press = self.press[s.mast.unwrap_or(0).min(1)];
            let draw = if s.across { press.abs() } else { d.draw(0.5) };
            let k = if s.across { self.fill * if press > 0.0 { press.max(0.10) } else { press * 0.16 } } else { side.signum() * side.abs().max(0.25) * self.fill * draw.max(0.2) };
            s.mat.set_shader_parameter("belly", &(s.belly * k).to_variant());
            s.mat.set_shader_parameter("set", &if self.furled && s.mast.is_none_or(|k| k == 0) { 0.0 } else { d.sails }.to_variant());
            s.mat.set_shader_parameter("luff", &((1.0 - draw) * 0.8).to_variant());
        }
        for (k, n) in self.masts.iter_mut().enumerate() { n.set_rotation(Vector3::new(0., turn(k), 0.)); }
        for n in &mut self.flags { n.set_rotation(Vector3::new(0., d.slant(), 0.)); }
        if let Some(n) = &mut self.wheel { n.set_rotation(Vector3::new(0., 0., -d.helm * 7.5)); }
        if let Some(n) = &mut self.rudder { n.set_rotation(Vector3::new(0., d.helm * 0.6, 0.)); }
        let deep = d.drop * d.drop;
        // one anchor is let go, the other stays on its beam
        if let Some(n) = self.anchors.first_mut() { let p = n.get_position(); n.set_position(Vector3::new(p.x, hull::CATHEAD[1] - 9.0 * deep, p.z)); }
        if let Some(n) = self.cables.first_mut() { n.set_scale(Vector3::new(1.0, (9.0 * deep).max(0.05), 1.0)); }
        let dark = e.darkness(Vector3::new(d.x, 5.0, d.z), 0.0);
        for (k, l) in self.lamps.iter_mut().enumerate() { l.set_visible(dark > 0.05); l.set_param(light_3d::Param::ENERGY, dark * hull::GLOW[k].2 * (1.0 + 0.05 * (now * 9.0 + k as f32).sin())); }

        // wake: points let go at the stern
        let a = d.ahead();
        let at = [d.x - a[0] * 13.0, d.z - a[1] * 13.0];
        let q = self.trail[1];
        let force = crate::noise::smooth(0.6, 7.0, d.speed);
        if (q[0] - at[0]).hypot(q[1] - at[1]) > (d.speed * 0.26).max(1.1) { self.trail.rotate_right(1); }
        self.trail[0] = [at[0], at[1], now, force];
        if let Some(m) = &mut self.wake { m.set_shader_parameter("trail", &PackedVector4Array::from_iter(self.trail.iter().map(|q| Vector4::new(q[0], q[1], q[2], q[3]))).to_variant()); }
        if let Some(m) = &mut self.ring { m.set_shader_parameter("rush", &rush.to_variant()); }
    }
}

#[godot_api]
impl Ship {
    /// A line for the screen: speed, course, and what the crew is doing about it.
    #[func]
    fn report(&self) -> GString {
        let d = &self.drive;
        let name = |yaw: f32| { let k = (-yaw).rem_euclid(TAU) / TAU * 8.0; ["N", "NE", "L", "SE", "S", "SO", "O", "NO"][(k.round() as usize) % 8] };
        // where the wind comes from, seen from the deck
        let a = d.slant();
        let wind = if a.abs() < 0.45 { "de popa" } else if a.abs() > 2.6 { "de proa" } else if a > 0.0 { "da direita" } else { "da esquerda" };
        let way = d.turning();
        let doing = if d.drop > 0.75 { if d.anchored { "âncora no fundo" } else { "recolhendo a âncora" } }
            else if d.sails < 0.05 { "velas recolhidas" }
            else if !d.crew { "leme na mão" }
            else if d.tack { "cruzando o vento pela proa" }
            else if d.irons { "parado contra o vento, abrindo para pegar velocidade" }
            else if d.beat != 0.0 && way == 0.0 { "vento contra: indo em zigue-zague" }
            else if way != 0.0 { if way > 0.0 { "virando à esquerda" } else { "virando à direita" } }
            else { "mantendo o rumo" };
        let land = if d.aground > 0.0 { "   RASPANDO NO FUNDO" } else if self.clear < 40.0 + d.speed.max(0.0) * 14.0 && !d.anchored { "   TERRA À FRENTE" } else { "" };
        (&format!("{:.0} nós   rumo {}   velas {:.0}%   vento {wind}   {doing}{land}", d.speed.abs() * 1.944, name(d.course), d.sails * 100.0)).into()
    }
    #[func]
    fn set_course(&mut self, sails: f32, helm: f32, anchored: bool) {
        let yaw = self.drive.yaw;
        if helm == 0.0 { self.drive.order(yaw); } else { self.drive.crew = false; }
        (self.drive.sails, self.drive.helm, self.drive.anchored, self.drive.drop) = (sails, helm, anchored, anchored as i32 as f32);
    }
    /// Orders a heading; the crew turns her and holds it.
    #[func]
    fn order(&mut self, yaw: f32) { self.drive.order(yaw); }
    #[func]
    fn moor(&mut self, x: f32, z: f32, yaw: f32) { let (w, g) = (self.drive.sails, self.drive.anchored); self.drive = Drive::new(x, z, yaw); self.drive.sails = w; self.drive.anchored = g; self.drive.drop = g as i32 as f32; self.trail = vec![[x, z, -99.0, 0.0]; rig::TRAIL]; }
    /// For pictures: under way from the first moment, sails and yards already settled.
    #[func]
    fn pose(&mut self, x: f32, z: f32, yaw: f32, speed: f32, sails: f32) {
        let mut d = Drive::new(x, z, yaw);
        d.anchored = speed <= 0.0;
        d.drop = d.anchored as i32 as f32;
        (d.speed, d.sails, d.wind) = (speed, sails, 1.24);
        d.brace = d.best();
        d.fore = d.brace;
        self.press = [1.0; 2];
        self.drive = d;
        self.fill = 1.0;
        self.trail = vec![[x, z, -99.0, 0.0]; rig::TRAIL];
        let f = self.frame();
        self.base_mut().set_global_transform(f);
    }
    #[func]
    fn furl_fore(&mut self, on: bool) { self.furled = on; }
    /// Numbers for the test pilots.
    #[func]
    fn state(&self) -> VarDictionary {
        let d = &self.drive;
        vdict! { "speed" => d.speed, "helm" => d.helm, "sails" => d.sails, "brace" => d.brace, "fore" => d.fore, "sway" => d.sway, "spin" => d.spin, "yaw" => d.yaw, "course" => d.course, "crew" => d.crew, "wind" => d.wind, "beat" => d.beat, "tack" => d.tack, "clear" => self.clear, "anchored" => d.anchored, "aground" => d.aground, "roll" => d.roll, "pitch" => d.pitch, "fit" => d.fit, "t" => d.time() }
    }
    /// Is a ball at this place of the world inside her timber?
    #[func]
    fn solid_at(&self, p: Vector3, r: f32) -> bool { self.bulk.hit(arr(self.frame().affine_inverse() * p), r) }
    #[func]
    fn knots(&self) -> f32 { self.drive.speed * 1.944 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::noise::mix;
    fn walls() -> Walls { let mut w = Walls::default(); let k = w.kit(hull::boxes(), None); w.place([0.0; 3], 0.0, k); w }
    /// Walks from point to point as feet would; returns where it ended.
    fn stroll(w: &Walls, from: [f32; 3], to: &[[f32; 2]]) -> [f32; 3] {
        let mut p = from;
        for t in to { for _ in 0..1500 {
            let (dx, dz) = (t[0] - p[0], t[1] - p[2]);
            let l = dx.hypot(dz);
            if l < 0.08 { break; }
            let q = w.slide(p, dx / l * 0.03, dz / l * 0.03, 0.30, 1.75);
            p = [q[0], p[1], q[1]];
            if let Some(f) = w.floor(p, 0.2) { p[1] = f; }
        } }
        p
    }
    #[test]
    fn every_deck_can_be_reached_on_foot() {
        let w = walls();
        let near = |p: [f32; 3], q: [f32; 3]| (0..3).all(|k| (p[k] - q[k]).abs() < 0.35);
        for s in [-1.0f32, 1.0] {
            let p = stroll(&w, [s * 1.6, hull::MAIN, 2.8], &[[s * 1.9, 3.0], [s * 2.75, 3.6], [s * 2.75, 7.8], [s * 1.2, 9.9], [0.0, 9.95]]);
            assert!(near(p, [0.0, hull::QUARTER, 9.95]), "helm by side {s}: {p:?}");
            let p = stroll(&w, [s * 1.6, hull::MAIN, -5.4], &[[s * 1.9, -6.6], [s * 2.35, -7.4], [s * 2.35, -10.2]]);
            assert!(near(p, [s * 2.35, hull::FORE, -10.2]), "forecastle by side {s}: {p:?}");
        }
        let p = stroll(&w, [0.0, hull::MAIN, 5.0], &[[0.0, 7.6], [1.6, 8.6]]);
        assert!(p[2] > 7.8 && hull::indoors([p[0], p[1] + 0.3, p[2]]), "cabin: {p:?}");
    }
    #[test]
    fn nobody_walks_overboard() {
        let w = walls();
        for (y, z0, z1) in [(hull::MAIN, -8.6f32, 6.6f32), (hull::QUARTER, 7.6, 14.8), (hull::FORE, -14.0, -10.0)] { for k in 0..24 { for s in [-1.0f32, 1.0] {
            let z = mix(z0, z1, k as f32 / 23.0);
            let mut p = [s * 0.9, y, z];
            for _ in 0..400 { let q = w.slide(p, s * 0.03, 0.004, 0.30, 1.75); p = [q[0], p[1], q[1]]; if let Some(f) = w.floor(p, 0.2) { p[1] = f; } }
            assert!(p[0].abs() < hull::half(p[2], p[1]) + 0.1, "over the side at {p:?}");
            assert!(w.floor(p, 0.2).is_some_and(|f| (f - p[1]).abs() < 0.6), "no deck at {p:?}");
        } } }
    }
    fn models() -> Vec<(&'static str, Mesh)> {
        let (spar, late) = rig::lateen();
        let mut v = vec![("body", hull::body()), ("cabin", hull::cabin()), ("wheel", hull::wheel()), ("rudder", hull::rudder()), ("anchor", hull::anchor()), ("cable", hull::cable()), ("spar", spar), ("lateen", late), ("skirt", rig::skirt()), ("ribbon", rig::ribbon())];
        for k in 0..2 { v.push(("yards", rig::yards(k))); v.push(("jib", rig::jib(k))); for q in 0..2 { v.push(("square", rig::square(k, q))); } }
        v
    }
    /// Also lists what each model costs: cargo test --release models_are -- --nocapture
    #[test]
    fn models_are_finite() {
        let mut bad = vec![];
        for (n, m) in models() {
            println!("{n:8} {:7} triangles {:7} vertices", m.idx.len() / 3, m.pos.len());
            let k = (0..m.pos.len()).filter(|k| m.pos[*k].iter().chain(&m.nrm[*k]).any(|v| !v.is_finite())).collect::<Vec<_>>();
            if let Some(f) = k.first() { bad.push(format!("{n}: {} vertices, first at {:?} normal {:?}", k.len(), m.pos[*f], m.nrm[*f])); }
            let z = m.nrm.iter().filter(|q| q.iter().map(|v| v * v).sum::<f32>() < 0.2).count();
            if z > 0 && n != "ribbon" { println!("   {z} normals of length zero"); }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }
    #[test]
    fn berth_is_deep_with_a_long_clear_run() {
        let w = crate::world::test_world();
        let a = [-BERTH.2.sin(), -BERTH.2.cos()];
        for k in 0..120 { for s in [-60.0f32, -30.0, 0.0, 30.0, 60.0] {
            let l = k as f32 * 20.0 - 40.0;
            let (x, z) = (BERTH.0 + a[0] * l - a[1] * s, BERTH.1 + a[1] * l + a[0] * s);
            assert!(w.height(x, z) < -8.0, "{} m deep at {l} m ahead, {s} m aside", -w.height(x, z));
            for m in crate::scatter::MOORED { assert!((m.0 - x).hypot(m.1 - z) > 25.0, "ship at {} {} in the way", m.0, m.1); }
        } }
    }
    /// Survey for choosing berths: depth every 20 m into $MAPA.
    #[test]
    #[ignore]
    fn survey() {
        let w = crate::world::test_world();
        let b: Vec<u8> = (0..400 * 400).flat_map(|k| w.height((k % 400) as f32 * 20.0 - 4000.0 - 1000.0, (k / 400) as f32 * 20.0 - 4000.0 + 500.0).to_le_bytes()).collect();
        std::fs::write(std::env::var("MAPA").unwrap(), b).unwrap();
    }
}
