//! Wizard flight: smoothed velocity, banking, chase camera, and a guided tour.
use crate::engine::{material, to_mesh, OceanEngine};
use crate::controls::{Controls, Reader};
use crate::props;
use crate::tour::{self, TOUR};
use godot::classes::input::MouseMode;
use godot::classes::*;
use godot::global::MouseButton;
use godot::prelude::*;

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct WizardFlight {
    base: Base<Node3D>,
    #[export]
    engine: Option<Gd<OceanEngine>>,
    #[export]
    camera: Option<Gd<Camera3D>>,
    body: Option<Gd<Node3D>>,
    lantern: Option<Gd<Node3D>>,
    mats: Vec<Gd<ShaderMaterial>>,
    input: Reader,
    turn: Vector2,
    vel: Vector3,
    yaw: f32,
    pitch: f32,
    roll: f32,
    heading: f32,
    climb: f32,
    cam_pos: Vector3,
    zoom: f32,
    swing: Vector2,
    swing_v: Vector2,
    time: f32,
    seg: usize,
    /// position along the route in nodes
    at: f32,
    route: Vec<tour::Node>,
    reach: f32,
    /// 0 = usual framing, 1 = high and centred for tight places
    tight: f32,
    tight_to: f32,
    orbit: f32,
    tour_v: f32,
    #[var]
    touring: bool,
    #[var]
    speed: f32,
}

#[godot_api]
impl INode3D for WizardFlight {
    fn init(base: Base<Node3D>) -> Self {
        Self { base, engine: None, camera: None, body: None, lantern: None, mats: vec![], input: Reader::default(), turn: Vector2::ZERO, vel: Vector3::ZERO, yaw: 1.05, pitch: -0.12, roll: 0.0, heading: 1.05, climb: 0.0, cam_pos: Vector3::ZERO, zoom: 6.5, swing: Vector2::ZERO, swing_v: Vector2::ZERO, time: 0.0, seg: 0, at: 0.0, route: vec![], reach: 1.0, tight: 0.0, tight_to: 0.0, orbit: 0.0, tour_v: 26.0, touring: false, speed: 0.0 }
    }
    fn ready(&mut self) {
        let mut body = Node3D::new_alloc();
        let add = |m: &crate::mesh::Mesh, parent: &mut Gd<Node3D>, cloth: f32, glow: f32, mats: &mut Vec<Gd<ShaderMaterial>>| {
            let mut mi = MeshInstance3D::new_alloc();
            mi.set_mesh(&to_mesh(m));
            let mut mat = material("prop");
            mat.set_shader_parameter("cloth", &cloth.to_variant());
            mat.set_shader_parameter("glow_day", &glow.to_variant());
            mat.set_shader_parameter("ink_amount", &0.35f32.to_variant());
            let mut o = material("outline");
            o.set_shader_parameter("cloth", &cloth.to_variant());
            mat.set_next_pass(&o);
            mi.set_material_override(&mat);
            mi.set_extra_cull_margin(2.0);
            parent.add_child(&mi);
            mats.push(mat);
            mats.push(o);
            mi
        };
        let mut mats = vec![];
        add(&props::wizard(), &mut body, 1.0, 0.0, &mut mats);
        let mut c = add(&props::cat(), &mut body, 1.0, 0.0, &mut mats);
        c.set_position(Vector3::new(0.0, 0.0, -1.42));
        c.set_scale(Vector3::splat(0.78));
        let mut hook = Node3D::new_alloc();
        hook.set_position(Vector3::new(0.03, 0.02, -1.98));
        add(&props::lantern(), &mut hook, 0.0, 0.6, &mut mats);
        let mut li = OmniLight3D::new_alloc();
        li.set_color(Color::from_rgb(1.0, 0.72, 0.38));
        li.set_param(light_3d::Param::RANGE, 9.0);
        li.set_param(light_3d::Param::ENERGY, 1.0);
        li.set_position(Vector3::new(0.0, -0.4, 0.0));
        hook.add_child(&li);
        body.add_child(&hook);
        self.base_mut().add_child(&body);
        self.lantern = Some(hook);
        self.body = Some(body);
        self.mats = mats;
    }
    fn unhandled_input(&mut self, ev: Gd<InputEvent>) {
        let mut input = Input::singleton();
        if let Ok(m) = ev.clone().try_cast::<InputEventMouseMotion>() {
            if input.get_mouse_mode() == MouseMode::CAPTURED {
                let r = m.get_relative();
                self.yaw -= r.x * 0.0024;
                self.pitch = (self.pitch - r.y * 0.0021).clamp(-1.35, 1.25);
            }
        } else if let Ok(b) = ev.clone().try_cast::<InputEventMouseButton>() {
            if b.is_pressed() {
                match b.get_button_index() {
                    MouseButton::LEFT => input.set_mouse_mode(MouseMode::CAPTURED),
                    MouseButton::WHEEL_UP => self.zoom = (self.zoom * 0.88).max(3.6),
                    MouseButton::WHEEL_DOWN => self.zoom = (self.zoom * 1.13).min(40.0),
                    _ => {}
                }
            }
        }
    }
    fn process(&mut self, dt: f64) {
        let dt = (dt as f32).min(0.05);
        let Some(eng) = self.engine.clone() else { return };
        if eng.bind().world.is_none() || self.camera.is_none() { return; }
        self.time += dt;
        let before = self.vel;
        let mut pos = self.base().get_position();
        let from = pos;
        let c = self.input.read();
        // stick and arrow keys ease in, so the view starts and stops without a jerk
        let turn = Vector2::new(c.look.x * 2.3, c.look.y * 1.6);
        self.turn = self.turn.lerp(turn, 1.0 - (-14.0 * dt).exp());
        self.yaw -= self.turn.x * dt;
        self.pitch = (self.pitch + self.turn.y * dt).clamp(-1.35, 1.25);
        self.zoom = (self.zoom * (c.zoom * 1.1 * dt).exp()).clamp(3.6, 40.0);
        if self.touring { self.fly_tour(&eng, &mut pos, dt); } else { self.fly_free(c, &mut pos, dt); }
        // soft ground cushion, looking slightly ahead
        let e = eng.bind();
        let ahead = pos + self.vel * 0.35;
        let floor = e.ground(pos.x, pos.z).max(e.ground(ahead.x, ahead.z) - 4.0) + 2.6;
        if !self.touring {
            if pos.y < floor {
                // climbs along a cliff at a human pace instead of popping to its top
                pos.y += ((floor - pos.y) * (1.0 - (-14.0 * dt).exp())).min(75.0 * dt);
                self.vel.y = self.vel.y.max(0.0);
            }
            if pos.y < e.ground(pos.x, pos.z) + 1.0 {
                // too steep to climb: keep only the part of the move that does not go uphill
                let up = Vector2::new(e.ground(from.x + 2.0, from.z) - e.ground(from.x - 2.0, from.z), e.ground(from.x, from.z + 2.0) - e.ground(from.x, from.z - 2.0)).normalized_or_zero();
                let into = ((pos.x - from.x) * up.x + (pos.z - from.z) * up.y).max(0.0);
                pos.x -= up.x * into;
                pos.z -= up.y * into;
                let v = (self.vel.x * up.x + self.vel.z * up.y).max(0.0) * (1.0 - (-8.0 * dt).exp());
                self.vel.x -= up.x * v;
                self.vel.z -= up.y * v;
                let g = e.ground(pos.x, pos.z) + 1.0;
                if pos.y < g { pos.x = from.x; pos.z = from.z; pos.y = pos.y.max(e.ground(from.x, from.z) + 1.0); }
            }
            // buildings: slide along walls, ride over roofs. Short steps so speed cannot tunnel.
            let mv = pos - from;
            let n = (mv.length() / 1.5).ceil().max(1.0);
            let mut p = from;
            for _ in 0..n as i32 {
                let step = mv / n;
                let (q, push) = e.solids.slide([p.x, p.y, p.z], [step.x, step.y, step.z], 1.5);
                p = v3(q);
                let dir = v3(push).normalized_or_zero();
                let into = self.vel.dot(dir).min(0.0);
                self.vel -= dir * into;
                // speed lost against a wall lifts the wizard over it
                if dir.y > -0.3 { self.vel.y = (self.vel.y - into * 0.55 * (1.0 - dir.y.max(0.0))).min(self.vel.y.max(34.0)); }
            }
            pos = p;
        }
        pos.x = pos.x.clamp(-6500.0, 6500.0);
        pos.z = pos.z.clamp(-6500.0, 6500.0);
        pos.y = pos.y.min(2600.0);
        self.speed = self.vel.length();
        self.animate(pos, before, dt);
        self.chase(&e, pos, pos - from, dt);
    }
}

#[godot_api]
impl WizardFlight {
    #[func]
    fn start_tour(&mut self, at: i32) {
        let Some(mut e) = self.engine.clone() else { return };
        self.ensure_route(&e);
        self.touring = true;
        self.seg = at.max(0) as usize % TOUR.len();
        self.at = self.route.iter().position(|n| n.seg == self.seg).unwrap_or(0) as f32;
        // light belongs to the place: apply the last cue at or before this point
        let cue = (0..TOUR.len()).map(|k| TOUR[(self.seg + TOUR.len() - k) % TOUR.len()][6]).find(|t| *t >= 0.0).unwrap_or(1.0);
        e.bind_mut().set_time_of_day(cue as i32, true);
        let n = self.node(self.at);
        let d = v3(self.node(self.at + 6.0).p) - v3(n.p);
        self.tour_v = n.speed;
        self.vel = d.normalized() * self.tour_v;
        self.heading = (-d.x).atan2(-d.z);
        self.yaw = self.heading;
        self.climb = 0.0;
        self.orbit = n.orbit;
        self.zoom = n.zoom;
        self.base_mut().set_position(v3(n.p));
        self.snap_camera();
    }
    fn ensure_route(&mut self, e: &Gd<OceanEngine>) {
        if self.route.is_empty() { if let Some(w) = &e.bind().world { self.route = tour::build(w); } }
    }
    fn node(&self, at: f32) -> tour::Node {
        let n = self.route.len();
        let i = at.floor() as usize;
        let t = at - i as f32;
        let q = |k: usize| self.route[(i + n - 1 + k) % n];
        let (z, a, b, c) = (q(0), q(1), q(2), q(3));
        let cr = |f: &dyn Fn(&tour::Node) -> f32| { let (p0, p1, p2, p3) = (f(&z), f(&a), f(&b), f(&c)); 0.5 * (2.0 * p1 + (p2 - p0) * t + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t * t * t) };
        tour::Node { p: [cr(&|n| n.p[0]), cr(&|n| n.p[1]), cr(&|n| n.p[2])], ..a }
    }
    #[func]
    fn tour_len(&self) -> i32 { TOUR.len() as i32 }
    #[func]
    fn tour_index(&self) -> i32 { self.seg as i32 }
    #[func]
    fn place(&mut self, p: Vector3, yaw: f32, pitch: f32, zoom: f32) {
        self.touring = false;
        self.vel = Vector3::ZERO;
        self.yaw = yaw;
        self.heading = yaw;
        self.pitch = pitch;
        self.zoom = zoom;
        self.orbit = 0.0;
        self.base_mut().set_position(p);
        self.snap_camera();
    }
    fn snap_camera(&mut self) {
        let p = self.base().get_position();
        self.cam_pos = p + self.cam_offset();
    }
    fn look(&self) -> Basis { Basis::from_axis_angle(Vector3::UP, self.yaw + self.orbit) * Basis::from_axis_angle(Vector3::RIGHT, self.pitch) }
    fn cam_offset(&self) -> Vector3 {
        // rule of thirds: the figure sits low and to one side
        self.look() * Vector3::new(self.zoom * 0.34, self.zoom * 0.22 + 0.4, self.zoom)
    }

    fn fly_free(&mut self, c: Controls, pos: &mut Vector3, dt: f32) {
        let b = self.look();
        let mut wish = b * Vector3::new(c.fly.x, 0.0, c.fly.z);
        wish.y += c.fly.y;
        let max = 42.0 + 170.0 * c.boost;
        if wish.length() > 1.0 { wish = wish.normalized(); }
        let target = wish * max;
        // quick to respond, long glide when released
        let rate = if wish.length() > 0.05 { 1.9 } else { 0.85 };
        self.vel = self.vel.lerp(target, 1.0 - (-rate * dt).exp());
        *pos += self.vel * dt;
        self.orbit *= (-3.0 * dt).exp();
    }

    fn fly_tour(&mut self, eng: &Gd<OceanEngine>, pos: &mut Vector3, dt: f32) {
        self.ensure_route(eng);
        let n = self.node(self.at);
        let ease = |x: f32, y: f32, r: f32| x + (y - x) * (1.0 - (-r * dt).exp());
        self.tour_v = ease(self.tour_v, n.speed, 0.9);
        let here = v3(n.p);
        let per = (v3(self.node(self.at + 1.0).p) - here).length().max(0.5);
        self.at = (self.at + self.tour_v * dt / per).rem_euclid(self.route.len() as f32);
        let next = v3(self.node(self.at).p);
        self.orbit = ease(self.orbit, n.orbit, 0.7);
        self.zoom = ease(self.zoom, n.zoom, 0.7);
        // aim a second ahead so the view leads into turns instead of chasing them
        let ahead = v3(self.node(self.at + self.tour_v / crate::tour::STEP).p) - next;
        let dir = ahead.normalized();
        let want_yaw = (-dir.x).atan2(-dir.z);
        self.yaw += wrap(want_yaw - self.yaw) * (1.0 - (-1.7 * dt).exp());
        self.pitch = ease(self.pitch, dir.y.asin() * 0.6 - 0.08, 1.5);
        self.vel = (next - *pos) / dt.max(1e-4);
        *pos = next;
        if n.seg != self.seg {
            self.seg = n.seg;
            let tod = TOUR[self.seg][6];
            if tod >= 0.0 { eng.clone().bind_mut().set_time_of_day(tod as i32, false); }
        }
    }

    fn animate(&mut self, pos: Vector3, before: Vector3, dt: f32) {
        let flat = Vector2::new(self.vel.x, self.vel.z).length();
        let want = if flat > 4.0 { (-self.vel.x).atan2(-self.vel.z) } else { self.yaw };
        let turn = wrap(want - self.heading);
        self.heading += turn * (1.0 - (-3.2 * dt).exp());
        let climb = self.vel.y.atan2(flat + 14.0) * 0.8;
        self.climb += (climb - self.climb) * (1.0 - (-4.0 * dt).exp());
        let bank = (turn * 1.5).clamp(-0.9, 0.9);
        self.roll += (bank - self.roll) * (1.0 - (-3.0 * dt).exp());
        let idle = 1.0 - (self.speed / 40.0).min(1.0);
        let t = self.time;
        let bob = Vector3::new(0.0, (t * 1.5).sin() * (0.05 + 0.12 * idle), 0.0);
        self.base_mut().set_position(pos);
        let rot = Vector3::new(self.climb + 0.03 * (t * 1.1).sin(), self.heading, self.roll + 0.04 * (t * 0.9).sin());
        if let Some(b) = &mut self.body { b.set_rotation(rot); b.set_position(bob); }
        // lantern: damped pendulum driven by acceleration
        let acc = (self.vel - before) / dt.max(1e-3);
        let l = Basis::from_axis_angle(Vector3::UP, -self.heading) * acc;
        let drag = (self.speed * 0.012).min(0.9);
        let f = Vector2::new(-l.z * 0.10 - drag * 9.0 * 1.6, l.x * 0.10) - self.swing * 26.0 - self.swing_v * 2.4;
        self.swing_v += f * dt;
        self.swing = (self.swing + self.swing_v * dt).clamp(Vector2::splat(-1.1), Vector2::splat(1.1));
        let sw = self.swing;
        let (c, r) = (self.climb, self.roll);
        if let Some(h) = &mut self.lantern { h.set_rotation(Vector3::new(sw.x - c, 0.0, sw.y - r)); }
        let flutter = 0.45 + (self.speed / 90.0).min(1.0) * 0.75;
        let wind = Vector3::new(-self.roll * 0.8, -0.25 * idle - self.climb * 0.6, (self.speed / 120.0).min(1.0));
        for m in self.mats.iter_mut().take(4) {
            m.set_shader_parameter("cloth", &flutter.to_variant());
            m.set_shader_parameter("wind", &wind.to_variant());
        }
    }

    fn chase(&mut self, e: &OceanEngine, pos: Vector3, moved: Vector3, dt: f32) {
        let off = self.cam_offset();
        // second choice for tight places: centred and higher
        let high = off + self.look() * Vector3::new(-self.zoom * 0.34, 0.0, 0.0) + Vector3::new(0.0, self.zoom * 0.55, 0.0);
        // free length of a boom, as a fraction: stops short of terrain and walls
        let hit = |p: Vector3| p.y < e.ground(p.x, p.z) + 0.9 || e.solids.push([p.x, p.y, p.z], 0.7).is_some();
        let free = |d: Vector3| {
            let n = (d.length() / 0.6).ceil().clamp(8.0, 48.0) as i32;
            for k in 1..=n {
                if !hit(pos + d * (k as f32 / n as f32)) { continue; }
                let (mut a, mut b) = ((k - 1) as f32 / n as f32, k as f32 / n as f32);
                for _ in 0..4 { let m = (a + b) * 0.5; if hit(pos + d * m) { b = m } else { a = m } }
                return a;
            }
            1.0
        };
        let (a, b) = (free(off), free(high));
        // switching needs a clear winner, so the camera does not flutter between the two
        let want_high = if a < 0.55 && b > a + 0.12 { 1.0 } else if a > 0.8 { 0.0 } else { self.tight_to };
        self.tight_to = want_high;
        self.tight += (want_high - self.tight) * (1.0 - (-4.5 * dt).exp());
        let off = off.lerp(high, self.tight);
        let clear = free(off).max(0.22);
        let rate = if clear < self.reach { 16.0 } else { 1.6 };
        self.reach += (clear - self.reach) * (1.0 - (-rate * dt).exp());
        let want = pos + off * self.reach;
        // follow in the moving frame so fast flight does not stretch the boom
        self.cam_pos += moved;
        self.cam_pos = self.cam_pos.lerp(want, 1.0 - (-7.0 * dt).exp());
        // whatever the easing did, the lens never ends up inside something
        let d = self.cam_pos - pos;
        self.cam_pos = pos + d * free(d).max(0.2);
        // aim at a point locked to the wizard: whatever moves the camera, the framing holds
        let look = self.look();
        let fwd = look * Vector3::new(0.0, 0.0, -1.0);
        let aim = pos + off + fwd * (self.zoom + 9.0);
        // from the high spot, tilt down so the wizard stays in the lower third
        let aim = aim.lerp(pos + Vector3::new(0.0, 1.6, 0.0) + fwd * 4.0, self.tight);
        let dir = (aim - self.cam_pos).normalized();
        let basis = Basis::looking_at(dir);
        let roll = Basis::from_axis_angle(Vector3::BACK, self.roll * 0.16);
        let fov = 62.0 + 16.0 * (self.speed / 210.0).min(1.0);
        let p = self.cam_pos;
        RenderingServer::singleton().global_shader_parameter_set("g_hero", &(pos + Vector3::new(0.0, 0.5, 0.0)).to_variant());
        if let Some(c) = &mut self.camera {
            c.set_global_transform(Transform3D::new(basis * roll, p));
            let f = c.get_fov();
            c.set_fov(f + (fov - f) * (1.0 - (-2.5 * dt).exp()));
        }
    }
}

fn v3(a: [f32; 3]) -> Vector3 { Vector3::new(a[0], a[1], a[2]) }

fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    (a + t * 0.5).rem_euclid(t) - t * 0.5
}
