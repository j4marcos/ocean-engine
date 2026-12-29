//! Wizard flight: smoothed velocity, banking, chase camera, and a guided tour.
use crate::engine::{material, to_mesh, OceanEngine};
use crate::props;
use godot::classes::input::MouseMode;
use godot::classes::*;
use godot::global::{Key, MouseButton};
use godot::prelude::*;

/// x, height above ground/sea, z, speed, camera orbit (rad), camera distance, time of day (-1 keeps)
const TOUR: &[[f32; 7]] = &[
    [-1240., 16., 1560., 26., 0.0, 6.5, 1.],
    [-1420., 30., 1420., 45., 0.35, 7.0, -1.],
    [-1800., 70., 1330., 75., 0.5, 8.0, -1.],
    [-2250., 110., 1650., 85., 0.7, 9.0, -1.],
    [-3000., 120., 1700., 85., 0.8, 9.0, -1.],
    [-3500., 190., 900., 85., 0.7, 9.0, -1.],
    [-3000., 215., 230., 80., 0.4, 9.0, 0.],
    [-2600., 70., -350., 80., 0.0, 8.0, -1.],
    [-2500., 26., -900., 70., -0.3, 7.0, -1.],
    [-2300., 45., -1500., 70., 0.3, 7.0, -1.],
    [-1800., 70., -1900., 65., 0.0, 7.0, 4.],
    [-1250., 26., -1980., 34., 0.0, 6.0, -1.],
    [-900., 11., -1900., 24., 0.3, 5.5, -1.],
    [-560., 22., -1760., 40., 0.0, 6.5, -1.],
    [0., 120., -1450., 75., 0.0, 8.0, 1.],
    [560., 26., -1180., 50., -0.2, 7.5, -1.],
    [840., 60., -1640., 70., 0.0, 8.0, -1.],
    [1300., 330., -2050., 100., -0.4, 9.0, -1.],
    [1250., 520., -3000., 110., -1.0, 10.0, -1.],
    [2100., 420., -3700., 110., -1.0, 10.0, 2.],
    [2900., 260., -2700., 105., 0.0, 9.0, -1.],
    [3150., 120., -1700., 80., 0.0, 8.0, 3.],
    [3250., 14., -1080., 28., 0.3, 6.0, -1.],
    [3200., 70., -500., 65., 0.0, 7.0, -1.],
    [2950., 9., 190., 26., 0.2, 6.0, -1.],
    [2650., 7., 420., 20., -0.3, 6.0, -1.],
    [2350., 60., 900., 60., 0.0, 7.5, 2.],
    [2120., 10., 1560., 30., 0.0, 6.5, -1.],
    [1850., 8., 1900., 24., 0.9, 7.0, -1.],
    [1500., 30., 1960., 45., 0.5, 7.5, -1.],
    [1150., 110., 1300., 75., 0.0, 8.0, 0.],
    [750., 85., 860., 60., 0.4, 8.0, -1.],
    [330., 45., 250., 65., 0.4, 8.0, -1.],
    [-100., 60., 900., 80., 0.0, 8.0, -1.],
    [-450., 80., 2300., 95., 0.0, 8.5, -1.],
    [-560., 60., 3250., 60., 0.5, 8.0, 1.],
    [-850., 45., 3620., 55., 0.9, 8.0, -1.],
    [-1350., 90., 3000., 90., 0.0, 8.0, -1.],
    [-1150., 50., 2050., 70., 0.0, 7.0, -1.],
];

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
    seg_t: f32,
    orbit: f32,
    tour_v: f32,
    #[var]
    touring: bool,
    #[var]
    speed: f32,
}

fn tour_point(e: &OceanEngine, i: usize) -> Vector3 {
    let p = TOUR[i % TOUR.len()];
    Vector3::new(p[0], e.ground(p[0], p[2]) + p[1], p[2])
}

#[godot_api]
impl INode3D for WizardFlight {
    fn init(base: Base<Node3D>) -> Self {
        Self { base, engine: None, camera: None, body: None, lantern: None, mats: vec![], vel: Vector3::ZERO, yaw: 1.05, pitch: -0.12, roll: 0.0, heading: 1.05, climb: 0.0, cam_pos: Vector3::ZERO, zoom: 6.5, swing: Vector2::ZERO, swing_v: Vector2::ZERO, time: 0.0, seg: 0, seg_t: 0.0, orbit: 0.0, tour_v: 26.0, touring: false, speed: 0.0 }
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
        if self.touring { self.fly_tour(&eng, &mut pos, dt); } else { self.fly_free(&mut pos, dt); }
        // soft ground cushion, looking slightly ahead
        let e = eng.bind();
        let ahead = pos + self.vel * 0.35;
        let floor = e.ground(pos.x, pos.z).max(e.ground(ahead.x, ahead.z) - 4.0) + 2.6;
        if pos.y < floor {
            pos.y += (floor - pos.y) * (1.0 - (-14.0 * dt).exp());
            pos.y = pos.y.max(e.ground(pos.x, pos.z) + 1.0);
            self.vel.y = self.vel.y.max(0.0);
        }
        pos.x = pos.x.clamp(-6500.0, 6500.0);
        pos.z = pos.z.clamp(-6500.0, 6500.0);
        pos.y = pos.y.min(2600.0);
        self.speed = self.vel.length();
        self.animate(pos, before, dt);
        self.chase(&e, pos, dt);
    }
}

#[godot_api]
impl WizardFlight {
    #[func]
    fn start_tour(&mut self, at: i32) {
        let Some(e) = self.engine.clone() else { return };
        self.touring = true;
        self.seg = at.max(0) as usize % TOUR.len();
        self.seg_t = 0.0;
        let p = tour_point(&e.bind(), self.seg);
        let d = tour_point(&e.bind(), self.seg + 1) - p;
        self.tour_v = TOUR[self.seg][3];
        self.vel = d.normalized() * self.tour_v;
        self.heading = (-d.x).atan2(-d.z);
        self.yaw = self.heading;
        self.climb = 0.0;
        self.orbit = TOUR[self.seg][4];
        self.zoom = TOUR[self.seg][5] * 1.25;
        self.base_mut().set_position(p);
        self.snap_camera();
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

    fn fly_free(&mut self, pos: &mut Vector3, dt: f32) {
        let i = Input::singleton();
        let k = |a: Key| i.is_physical_key_pressed(a) as i32 as f32;
        let pad = |a| { let v = i.get_joy_axis(0, a); if v.abs() > 0.15 { v } else { 0.0 } };
        use godot::global::JoyAxis;
        self.yaw -= pad(JoyAxis::RIGHT_X) * 2.0 * dt;
        self.pitch = (self.pitch - pad(JoyAxis::RIGHT_Y) * 1.5 * dt).clamp(-1.35, 1.25);
        let b = self.look();
        let mut wish = b * Vector3::new(k(Key::D) - k(Key::A) + pad(JoyAxis::LEFT_X), 0.0, k(Key::S) - k(Key::W) + pad(JoyAxis::LEFT_Y));
        wish.y += k(Key::SPACE) + k(Key::E) - k(Key::CTRL) - k(Key::Q);
        let boost = (k(Key::SHIFT) + pad(JoyAxis::TRIGGER_RIGHT)).min(1.0);
        let max = 42.0 + 170.0 * boost;
        if wish.length() > 1.0 { wish = wish.normalized(); }
        let target = wish * max;
        // quick to respond, long glide when released
        let rate = if wish.length() > 0.05 { 1.9 } else { 0.85 };
        self.vel = self.vel.lerp(target, 1.0 - (-rate * dt).exp());
        *pos += self.vel * dt;
        self.orbit *= (-3.0 * dt).exp();
    }

    fn fly_tour(&mut self, eng: &Gd<OceanEngine>, pos: &mut Vector3, dt: f32) {
        let n = TOUR.len();
        let (p0, p1, p2, p3);
        {
            let e = eng.bind();
            p0 = tour_point(&e, self.seg + n - 1);
            p1 = tour_point(&e, self.seg);
            p2 = tour_point(&e, self.seg + 1);
            p3 = tour_point(&e, self.seg + 2);
        }
        let (a, b) = (TOUR[self.seg % n], TOUR[(self.seg + 1) % n]);
        let t = self.seg_t;
        // Catmull-Rom position and derivative; advance by arc length for constant speed
        let q = |t: f32| (p1 * 2.0 + (p2 - p0) * t + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t * t + (p1 * 3.0 - p0 - p2 * 3.0 + p3) * t * t * t) * 0.5;
        let dq = ((p2 - p0) + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * 2.0 * t + (p1 * 3.0 - p0 - p2 * 3.0 + p3) * 3.0 * t * t) * 0.5;
        let want = a[3] + (b[3] - a[3]) * t;
        self.tour_v += (want - self.tour_v) * (1.0 - (-1.2 * dt).exp());
        self.seg_t += self.tour_v * dt / dq.length().max(1.0);
        let next = q(self.seg_t.min(1.0));
        let ease = |x: f32, y: f32, r: f32| x + (y - x) * (1.0 - (-r * dt).exp());
        self.orbit = ease(self.orbit, a[4] + (b[4] - a[4]) * t, 0.8);
        self.zoom = ease(self.zoom, (a[5] + (b[5] - a[5]) * t) * 1.25, 0.8);
        let dir = dq.normalized();
        let want_yaw = (-dir.x).atan2(-dir.z);
        self.yaw += wrap(want_yaw - self.yaw) * (1.0 - (-1.8 * dt).exp());
        self.pitch = ease(self.pitch, dir.y.asin() * 0.55 - 0.09, 1.5);
        let v = (next - *pos) / dt.max(1e-4);
        self.vel = self.vel.lerp(v, 1.0 - (-6.0 * dt).exp());
        *pos = next;
        if self.seg_t >= 1.0 {
            self.seg = (self.seg + 1) % n;
            self.seg_t -= 1.0;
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

    fn chase(&mut self, e: &OceanEngine, pos: Vector3, dt: f32) {
        let want = pos + self.cam_offset();
        // follow in the moving frame so fast flight does not stretch the boom
        self.cam_pos += self.vel * dt;
        self.cam_pos = self.cam_pos.lerp(want, 1.0 - (-7.0 * dt).exp());
        let g = e.ground(self.cam_pos.x, self.cam_pos.z) + 1.3;
        if self.cam_pos.y < g { self.cam_pos.y = g; }
        let look = self.look();
        let roll = Basis::from_axis_angle(Vector3::BACK, self.roll * 0.16);
        let fov = 62.0 + 16.0 * (self.speed / 210.0).min(1.0);
        let p = self.cam_pos;
        if let Some(c) = &mut self.camera {
            c.set_global_transform(Transform3D::new(look * roll, p));
            let f = c.get_fov();
            c.set_fov(f + (fov - f) * (1.0 - (-2.5 * dt).exp()));
        }
    }
}

fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    (a + t * 0.5).rem_euclid(t) - t * 0.5
}
