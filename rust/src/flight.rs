//! The wizard: walks, mounts his staff and flies. Chase camera, guided tour, cloth, cat and lantern.
use crate::controls::{Controls, Reader};
use crate::engine::{material, to_mesh, OceanEngine};
use crate::hero::{self, Motion, Rig};
use crate::noise::{mix, smooth};
use crate::tour::{self, TOUR};
use crate::wake::Touch;
use godot::classes::input::MouseMode;
use godot::classes::*;
use godot::global::MouseButton;
use godot::prelude::*;

#[path = "ship/aboard.rs"]
pub mod aboard;

const WALK: f32 = 2.4;
const BODY: f32 = 0.30;
const TALL: f32 = 1.75;

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct WizardFlight {
    base: Base<Node3D>,
    #[export]
    engine: Option<Gd<OceanEngine>>,
    #[export]
    camera: Option<Gd<Camera3D>>,
    skin: Vec<Gd<ShaderMaterial>>,
    figure: Option<Gd<MeshInstance3D>>,
    light: Option<Gd<OmniLight3D>>,
    rig: Rig,
    cat: Option<Gd<MeshInstance3D>>,
    cat_mat: Option<Gd<ShaderMaterial>>,
    cat_a: f32,
    cat_show: f32,
    cat_step: f32,
    cat_y: f32,
    still: f32,
    input: Reader,
    turn: Vector2,
    vel: Vector3,
    yaw: f32,
    pitch: f32,
    roll: f32,
    heading: f32,
    /// turning rate of the body, and where the eyes rest: both eased, so he never snaps round
    spin: f32,
    gaze: Vector2,
    climb: f32,
    cam_pos: Vector3,
    zoom: f32,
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
    /// on the broom (goal) and how far the change has come, 0 on foot .. 1 riding
    mounted: bool,
    ride: f32,
    grounded: bool,
    /// seconds of held acceleration
    push: f32,
    inside: f32,
    focus: Vector3,
    accel: Vector3,
    #[var]
    touring: bool,
    /// mouse travel during the tour, fading: a knock on the desk does not end it, a real move does
    nudge: f32,
    #[var]
    speed: f32,
    /// fixed camera around him for close studies: angle, height, distance; zero = off
    #[var]
    film: Vector3,
    /// composed shot: eye, point looked at, lens; lens 0 = off
    shot: (Vector3, Vector3, f32),
    /// taken through a gate: position, speed, way he faces
    carried: Option<(Vector3, Vector3, f32)>,
    /// a scripted stroll: points to walk to, for tests and films
    path: Vec<Vector2>,
    /// seconds without progress on the stroll
    #[var]
    stuck: f32,
    pub crew: aboard::Crew,
}

#[godot_api]
impl INode3D for WizardFlight {
    fn init(base: Base<Node3D>) -> Self {
        Self { base, engine: None, camera: None, skin: vec![], figure: None, light: None, rig: Rig::new(), spin: 0.0, gaze: Vector2::ZERO, nudge: 0.0, cat: None, cat_mat: None, cat_a: 0.0, cat_show: 0.0, cat_step: 0.0, cat_y: 0.0, still: 0.0, input: Reader::default(), turn: Vector2::ZERO, vel: Vector3::ZERO, yaw: 1.05, pitch: -0.12, roll: 0.0, heading: 1.05, climb: 0.0, cam_pos: Vector3::ZERO, zoom: 6.5, time: 0.0, seg: 0, at: 0.0, route: vec![], reach: 1.0, tight: 0.0, tight_to: 0.0, orbit: 0.0, tour_v: 26.0, mounted: true, ride: 1.0, grounded: false, push: 0.0, inside: 0.0, focus: Vector3::ZERO, accel: Vector3::ZERO, touring: false, speed: 0.0, path: vec![], stuck: 0.0, crew: Default::default(), film: Vector3::ZERO, shot: (Vector3::ZERO, Vector3::ZERO, 0.0), carried: None }
    }
    fn ready(&mut self) {
        let mut mat = material("hero");
        let compat = crate::engine::compat();
        let mut line = None;
        self.skin.push(mat.clone());
        if compat {
            let o = material("outline");
            if crate::engine::PHONE { line = Some(o.clone()); } else { mat.set_next_pass(&o); }
            self.skin.push(o);
        }
        let around = Aabb::new(Vector3::splat(-3.0), Vector3::splat(6.0));
        let mut fig = MeshInstance3D::new_alloc();
        let body = hero::wizard();
        fig.set_mesh(&to_mesh(&body));
        fig.set_material_override(&mat);
        fig.set_custom_aabb(around);
        // phones: the contour needs no more than the gist of his shape
        if let Some(o) = line {
            let mut n = MeshInstance3D::new_alloc();
            n.set_mesh(&to_mesh(&body.lighter(0.03)));
            n.set_material_override(&o);
            n.set_custom_aabb(around);
            n.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
            fig.add_child(&n);
        }
        self.base_mut().add_child(&fig);
        self.figure = Some(fig);
        let mut li = OmniLight3D::new_alloc();
        li.set_color(Color::from_rgb(1.0, 0.70, 0.36));
        li.set_param(light_3d::Param::RANGE, 17.0);
        li.set_param(light_3d::Param::ENERGY, 0.0);
        self.base_mut().add_child(&li);
        self.light = Some(li);
        let gm = material("ghost");
        let mut c = MeshInstance3D::new_alloc();
        c.set_mesh(&to_mesh(&hero::cat()));
        c.set_material_override(&gm);
        c.set_custom_aabb(around);
        c.set_visible(false);
        c.set_cast_shadows_setting(geometry_instance_3d::ShadowCastingSetting::OFF);
        self.base_mut().add_child(&c);
        self.cat = Some(c);
        self.cat_mat = Some(gm);
    }
    fn unhandled_input(&mut self, ev: Gd<InputEvent>) {
        let mut input = Input::singleton();
        if let Ok(m) = ev.clone().try_cast::<InputEventMouseMotion>() {
            if input.get_mouse_mode() == MouseMode::CAPTURED {
                let r = m.get_relative();
                self.nudge += r.length();
                if self.nudge > 14.0 { self.touring = false; }
                self.yaw -= r.x * 0.0024;
                self.pitch = (self.pitch - r.y * 0.0021).clamp(-1.35, 1.25);
            }
        } else if let Ok(b) = ev.clone().try_cast::<InputEventMouseButton>() {
            if b.is_pressed() {
                self.touring = false;
                match b.get_button_index() {
                    MouseButton::LEFT => input.set_mouse_mode(MouseMode::CAPTURED),
                    MouseButton::WHEEL_UP => self.zoom = (self.zoom * 0.88).max(2.6),
                    MouseButton::WHEEL_DOWN => self.zoom = (self.zoom * 1.13).min(40.0),
                    _ => {}
                }
            }
        }
    }
    fn process(&mut self, dt: f64) {
        let dt = (dt as f32).min(0.05);
        let Some(mut eng) = self.engine.clone() else { return };
        if eng.bind().world.is_none() || self.camera.is_none() { return; }
        self.time += dt;
        let before = self.vel;
        let mut pos = self.base().get_position();
        let from = pos;
        let mut c = self.input.read();
        if !self.path.is_empty() { self.stroll(&mut c, pos, dt); }
        // any hand on the controls takes over from the tour, right where it is
        self.nudge *= (-4.0 * dt).exp();
        if c.fly.length() > 0.02 || c.look.length() > 0.02 || c.boost > 0.2 || c.zoom != 0.0 { self.touring = false; }
        // stick and arrow keys ease in, so the view starts and stops without a jerk
        let turn = Vector2::new(c.look.x * 2.3, c.look.y * 1.6);
        self.turn = self.turn.lerp(turn, 1.0 - (-14.0 * dt).exp());
        self.yaw -= self.turn.x * dt;
        self.pitch = (self.pitch + self.turn.y * dt).clamp(-1.35, 1.25);
        self.zoom = (self.zoom * (c.zoom * 1.1 * dt).exp()).clamp(2.6, 40.0);
        self.sail(&eng.bind(), &mut c, &mut pos, dt);
        let mut busy = c.fly.length() > 0.05;
        if let Some((p, v, h)) = self.carried {
            (pos, self.vel, self.heading, self.spin) = (p, v, h, 0.0);
            (self.mounted, self.grounded, self.touring) = (false, false, false);
        } else if self.touring {
            self.mounted = true;
            self.fly_tour(&eng, &mut pos, dt);
            busy = true;
        } else if self.crew.on { self.walk_deck(c, &mut pos, dt); } else {
            let e = eng.bind();
            if self.mounted { self.fly_free(&e, c, &mut pos, dt); } else { self.walk(&e, c, &mut pos, dt); }
            self.near_ship(c, &mut pos);
        }
        let to = self.mounted as i32 as f32;
        self.ride += (to - self.ride).clamp(-dt / 0.65, dt / 0.65);
        pos.x = pos.x.clamp(-6500.0, 6500.0);
        pos.z = pos.z.clamp(-6500.0, 6500.0);
        pos.y = pos.y.min(2600.0);
        self.speed = self.vel.length();
        self.base_mut().set_position(pos);
        {
            let e = eng.bind();
            let inside = (e.walls.indoors([pos.x, pos.y + 0.3, pos.z]) || self.below_deck()) as i32 as f32;
            self.inside += (inside - self.inside) * (1.0 - (-5.0 * dt).exp());
            self.animate(&e, pos, before, dt);
            self.chase(&e, pos, pos - from, dt);
            self.familiar(&e, pos, busy, dt);
        }
        // grass, leaves and water answer to him
        eng.bind().stand(pos);
        let low = { let e = eng.bind(); let g = e.ground(pos.x, pos.z); (1.0 - (pos.y - g).max(0.0) / mix(0.6, 5.0, self.ride)).clamp(0.0, 1.0) };
        let v = [self.vel.x, self.vel.z];
        let sp = v[0].hypot(v[1]);
        let low = if self.crew.on { 0.0 } else { low };
        let wet = !self.crew.on && eng.bind().raw(pos.x, pos.z) < -0.05;
        let touch = Touch { at: [pos.x, pos.z], vel: v, reach: mix(1.0, 3.2, self.ride), force: low * mix(0.9, 0.35 + (sp / 25.0).min(0.9), self.ride), splash: if wet { mix(0.30 * smooth(0.4, 2.0, sp), smooth(0.0, 0.45, low) * smooth(2.5, 15.0, sp), self.ride) } else { 0.0 } };
        eng.bind_mut().surroundings(&touch, self.inside, dt);
    }
}

#[godot_api]
impl WizardFlight {
    /// Fingers on the glass: where the left thumb pushes (x right, y back), up or down, and how hard to speed.
    #[func]
    fn touch(&mut self, push: Vector2, rise: f32, boost: f32) { self.input.touch = Controls { fly: Vector3::new(push.x, rise, push.y), boost, ..Default::default() }; }
    /// A finger drags the view: radians right and up.
    #[func]
    fn turn(&mut self, by: Vector2) {
        self.touring = false;
        self.yaw -= by.x;
        self.pitch = (self.pitch + by.y).clamp(-1.35, 1.25);
    }
    /// Two fingers: above 1 brings him closer.
    #[func]
    fn pinch(&mut self, by: f32) { self.zoom = (self.zoom / by.max(0.2)).clamp(2.6, 40.0); }
    /// What can be done at this spot of the deck: 0 nothing, 1 the wheel, 2 the anchor.
    #[func]
    fn deck_spot(&self) -> i32 { self.station() as i32 }
    #[func]
    fn start_tour(&mut self, at: i32) {
        let Some(mut e) = self.engine.clone() else { return };
        self.ensure_route(&e);
        self.touring = true;
        // capturing the mouse can report a jump of its own
        self.nudge = -200.0;
        self.path.clear();
        self.mounted = true;
        self.ride = 1.0;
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
        self.rig.reset();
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
    fn give_ship(&mut self, ship: Gd<crate::ship::Ship>) { self.crew.ship = Some(ship); }
    /// Straight to the quarterdeck.
    #[func]
    fn board(&mut self) { self.go_aboard(); }
    /// Takes or leaves the wheel, works the capstan. False when nothing is in reach.
    #[func]
    fn interact(&mut self) -> bool { self.use_station() }
    #[func]
    fn anchor(&mut self) -> bool { self.haul_anchor() }
    #[func]
    fn at_helm(&self) -> bool { self.crew.helm }
    #[func]
    fn aboard(&self) -> bool { self.crew.on }
    #[func]
    fn ship_help(&self, pad: bool) -> GString { (&self.deck_help(pad)).into() }
    /// Steers by script until someone touches the wheel.
    #[func]
    fn steer(&mut self, wheel: f32, sails: f32, brace: f32) { self.crew.auto = Some(crate::ship::drive::Orders { wheel, sails, brace, course: 0.0 }); }
    /// At the wheel: orders the course the lens looks along.
    #[func]
    fn aim(&mut self) -> bool { self.order_ahead() }
    /// Puts him at a place of the ship, in her own frame.
    #[func]
    fn stand_on_deck(&mut self, p: Vector3, yaw: f32) { self.go_aboard(); self.put_on_deck(p, yaw); }
    /// Feet, in the ship's own frame.
    #[func]
    fn deck_place(&self) -> Vector3 { self.crew.place() }
    #[func]
    fn look_toward(&mut self, yaw: f32, pitch: f32) { self.yaw = yaw; self.pitch = pitch; }
    #[func]
    fn on_foot(&self) -> bool { !self.mounted }
    #[func]
    fn is_inside(&self) -> bool { self.inside > 0.5 }
    /// Puts him somewhere. Close to the ground he stands on it, otherwise he hovers.
    #[func]
    pub fn place(&mut self, p: Vector3, yaw: f32, pitch: f32, zoom: f32) {
        self.go_ashore();
        self.touring = false;
        self.path.clear();
        self.vel = Vector3::ZERO;
        self.yaw = yaw;
        self.heading = yaw;
        self.pitch = pitch;
        self.roll = 0.0;
        self.zoom = zoom;
        self.orbit = 0.0;
        self.still = 0.0;
        let mut p = p;
        if let Some(e) = &self.engine {
            let e = e.bind();
            e.stand(p);
            let f = e.floor(p + Vector3::new(0.0, 0.3, 0.0));
            self.mounted = p.y - f > 1.0 || e.raw(p.x, p.z) < -0.6;
            if !self.mounted { p.y = f; }
            self.inside = e.walls.indoors([p.x, p.y + 0.3, p.z]) as i32 as f32;
        }
        self.ride = self.mounted as i32 as f32;
        self.grounded = !self.mounted;
        self.base_mut().set_position(p);
        self.rig.reset();
        self.snap_camera();
    }
    /// Composed shot for the reference pairs: the lens stands at `eye` and looks at `at`. `fov` 0 gives the camera back.
    #[func]
    fn frame(&mut self, eye: Vector3, at: Vector3, fov: f32) { self.shot = (eye, at, fov); }
    /// Where a set piece stands and the way it faces: x, ground, z, yaw.
    #[func]
    fn site(&self, name: GString) -> Vector4 {
        let Some(e) = &self.engine else { return Vector4::ZERO };
        let e = e.bind();
        let Some(w) = &e.world else { return Vector4::ZERO };
        use crate::world::*;
        let at = |p: P2, yaw: f32| Vector4::new(p.0, w.height(p.0, p.1).max(0.0), p.1, yaw);
        let s = |s: ([f32; 3], f32)| Vector4::new(s.0[0], s.0[1], s.0[2], s.1);
        match name.to_string().as_str() {
            "terraco" => s(w.net.terrace),
            "mirante" => s(w.net.gazebo),
            "igreja" => s(w.net.church),
            "templo" => { let mut q = at(TEMPLE, (TWIN.0 - TEMPLE.0).atan2(TWIN.1 - TEMPLE.1)); q.y += 1.5; q }
            "farol" => at(LIGHTHOUSE, -2.2),
            "barco" => { let b = crate::scatter::BOAT; Vector4::new(b.0, 0.12, b.1, -2.3) }
            "lago" => at(LAKE, 0.0),
            _ => Vector4::ZERO,
        }
    }
    /// Walks through these points by itself (x, z), then stops.
    #[func]
    fn stroll_to(&mut self, points: PackedVector2Array) { self.path = points.to_vec(); self.path.reverse(); self.stuck = 0.0; }
    /// Rides or stands without input, for studies.
    #[func]
    fn hold(&mut self, ride: bool, speed: f32) { self.mounted = ride; self.ride = ride as i32 as f32; self.touring = false; let h = self.heading; self.vel = Vector3::new(-h.sin(), 0.0, -h.cos()) * speed; }
    #[func]
    fn strolling(&self) -> bool { !self.path.is_empty() }

    fn stroll(&mut self, c: &mut Controls, pos: Vector3, dt: f32) {
        let Some(&to) = self.path.last() else { return };
        let d = to - Vector2::new(pos.x, pos.z);
        if d.length() < 0.5 { self.path.pop(); self.stuck = 0.0; }
        let want = (-d.x).atan2(-d.y);
        // the view follows, unless someone steers it
        if c.look.length() < 0.1 { self.yaw += wrap(want - self.yaw) * (1.0 - (-2.2 * dt).exp()); self.pitch += (-0.10 - self.pitch) * (1.0 - (-1.0 * dt).exp()); }
        // something in the way: go round it, one side first and then the other
        let round = if self.stuck < 0.25 { 0.0 } else if self.stuck < 2.0 { 1.15 } else { -1.3 };
        let a = want - self.yaw + round;
        c.fly = Vector3::new(-a.sin(), 0.0, -a.cos());
        c.boost = 0.0;
        if Vector2::new(self.vel.x, self.vel.z).length() < 0.5 { self.stuck += dt; } else { self.stuck = (self.stuck - dt * 0.35).max(0.0); }
        if self.stuck > 5.0 { self.path.pop(); self.stuck = 0.0; }
    }

    fn snap_camera(&mut self) {
        let p = self.base().get_position();
        self.focus = p + Vector3::new(0.0, self.chest(), 0.0);
        self.reach = 1.0;
        self.tight = 0.0;
        self.tight_to = 0.0;
        self.cam_pos = self.focus + self.cam_offset();
    }
    fn chest(&self) -> f32 { mix(mix(1.35, 1.25, self.inside), 1.15, self.ride) }
    fn look(&self) -> Basis { Basis::from_axis_angle(Vector3::UP, self.yaw + self.orbit) * Basis::from_axis_angle(Vector3::RIGHT, self.pitch) }
    fn boom(&self) -> f32 {
        if self.crew.helm { return self.helm_boom(); }
        let foot = mix(self.zoom * 0.68, (self.zoom * 0.42).min(2.3), self.inside);
        mix(foot, self.zoom, self.ride * self.ride * (3.0 - 2.0 * self.ride))
    }
    fn cam_offset(&self) -> Vector3 {
        // rule of thirds: the figure sits low and to one side
        let z = self.boom();
        let (side, up) = if self.crew.helm { self.helm_aside() } else { (mix(0.22, 0.34, self.ride), 0.0) };
        self.look() * Vector3::new(z * side, z * mix(0.10, 0.22, self.ride) + mix(0.12, 0.4, self.ride) + up, z)
    }

    // ---------------------------------------------------------------- on foot

    fn walk(&mut self, e: &OceanEngine, c: Controls, pos: &mut Vector3, dt: f32) {
        let turn = Basis::from_axis_angle(Vector3::UP, self.yaw);
        let mut wish = turn * Vector3::new(c.fly.x, 0.0, c.fly.z);
        if wish.length() > 1.0 { wish = wish.normalized(); }
        let inside = e.walls.indoors([pos.x, pos.y + 0.3, pos.z]);
        // room to unfold the broom?
        let clear = !inside && e.solids.push([pos.x, pos.y + 1.0, pos.z], 0.45).is_none();
        let top = WALK + c.boost * if clear { 3.6 } else { 1.4 };
        let flat = Vector3::new(self.vel.x, 0.0, self.vel.z).lerp(wish * top, 1.0 - (-mix(9.0, 2.6, c.boost) * dt).exp());
        self.vel.x = flat.x;
        self.vel.z = flat.z;
        if clear && (c.fly.y > 0.3 || flat.length() > 4.9) {
            self.mount(if c.fly.y > 0.3 { 5.5 } else { 2.2 });
            return;
        }
        let a = [pos.x, pos.y, pos.z];
        let mut q = e.walls.slide(a, flat.x * dt, flat.z * dt, BODY, TALL);
        // rocks, towers, the keep
        for _ in 0..2 { if let Some(v) = e.solids.push_if([q[0], pos.y + 0.8, q[1]], 0.35, true) { if v[1].abs() < 0.01 { q = [q[0] + v[0], q[1] + v[2]]; } } }
        // slopes too steep to climb turn him along the hillside
        let (dx, dz) = (q[0] - pos.x, q[1] - pos.z);
        let step = dx.hypot(dz);
        let on_box = |x: f32, z: f32| e.walls.floor([x, pos.y, z], 0.2).is_some_and(|f| f > e.raw(x, z) - 0.02);
        if step > 1e-5 && !on_box(q[0], q[1]) {
            let g = |x: f32, z: f32| e.raw(x, z);
            let n = Vector2::new(g(pos.x + 0.7, pos.z) - g(pos.x - 0.7, pos.z), g(pos.x, pos.z + 0.7) - g(pos.x, pos.z - 0.7)) / 1.4;
            let into = (dx * n.x + dz * n.y) / n.length().max(1e-4);
            if n.length() > 1.05 && into > 0.0 && !on_box(pos.x, pos.z) {
                let u = n.normalized();
                q = [q[0] - u.x * into, q[1] - u.y * into];
            }
        }
        let real = Vector2::new(q[0] - pos.x, q[1] - pos.z) / dt.max(1e-4);
        if real.length() < flat.length() { self.vel.x = real.x; self.vel.z = real.y; }
        pos.x = q[0];
        pos.z = q[1];
        let floor = e.floor(*pos);
        // knee deep is fine; beyond that the staff carries him
        if floor < -0.62 && pos.y < 0.0 { pos.y = pos.y.max(-0.62); self.mount(3.0); return; }
        let gap = pos.y - floor;
        if gap <= 0.5 && self.vel.y <= 0.0 && (self.grounded || gap <= 0.02) {
            pos.y -= gap * (1.0 - (-12.0 * dt).exp());
            self.vel.y = 0.0;
            self.grounded = true;
        } else {
            self.grounded = false;
            self.vel.y -= 15.0 * dt;
            pos.y = (pos.y + self.vel.y * dt).max(floor);
            if pos.y <= floor { self.vel.y = 0.0; self.grounded = true; }
            if gap > 4.0 && clear { self.mount(1.0); }
        }
    }
    fn mount(&mut self, hop: f32) {
        self.mounted = true;
        self.grounded = false;
        self.push = 0.0;
        self.vel.y = self.vel.y.max(hop);
    }

    // ---------------------------------------------------------------- on the broom

    fn fly_free(&mut self, e: &OceanEngine, c: Controls, pos: &mut Vector3, dt: f32) {
        let from = *pos;
        let b = self.look();
        let mut wish = b * Vector3::new(c.fly.x, 0.0, c.fly.z);
        wish.y += c.fly.y;
        if wish.length() > 1.0 { wish = wish.normalized(); }
        let under = e.floor(*pos).max(0.0);
        let agl = pos.y - under;
        // close to the ground things are near: gentle there, and the gallop builds up while held
        self.push = if c.boost > 0.1 && wish.length() > 0.2 { (self.push + dt).min(3.0) } else { (self.push - dt * 2.0).max(0.0) };
        let k = smooth(0.0, 2.6, self.push);
        let max = mix(15.0, 40.0, smooth(3.0, 32.0, agl)) + c.boost * mix(12.0, 172.0, smooth(6.0, 70.0, agl)) * (0.25 + 0.75 * k);
        let mut target = wish * max;
        let idle = wish.length() < 0.05;
        if c.fly.y < -0.2 && agl < 5.0 { target *= mix(0.22, 1.0, smooth(0.5, 5.0, agl)); }
        // left alone just above the ground, he settles
        if idle && agl < 2.0 { target.y = -1.4; }
        // quick to respond, long glide when released
        let rate = if !idle { 1.9 } else { mix(2.6, 0.85, smooth(4.0, 40.0, agl)) };
        self.vel = self.vel.lerp(target, 1.0 - (-rate * dt).exp());
        *pos += self.vel * dt;
        self.orbit *= (-3.0 * dt).exp();

        // soft cushion, looking slightly ahead
        let ahead = *pos + self.vel * 0.35;
        let floor = under.max(e.ground(pos.x, pos.z)).max(e.ground(ahead.x, ahead.z) - 3.0) + 0.30;
        if pos.y < floor {
            // climbs along a cliff at a human pace instead of popping to its top
            pos.y += ((floor - pos.y) * (1.0 - (-14.0 * dt).exp())).min(mix(1.6, 75.0, self.ride * self.ride) * dt);
            self.vel.y = self.vel.y.max(0.0);
        }
        if pos.y < e.ground(pos.x, pos.z) - 0.3 {
            // too steep to climb: keep only the part of the move that does not go uphill
            let up = Vector2::new(e.ground(from.x + 2.0, from.z) - e.ground(from.x - 2.0, from.z), e.ground(from.x, from.z + 2.0) - e.ground(from.x, from.z - 2.0)).normalized_or_zero();
            let into = ((pos.x - from.x) * up.x + (pos.z - from.z) * up.y).max(0.0);
            pos.x -= up.x * into;
            pos.z -= up.y * into;
            let v = (self.vel.x * up.x + self.vel.z * up.y).max(0.0) * (1.0 - (-8.0 * dt).exp());
            self.vel.x -= up.x * v;
            self.vel.z -= up.y * v;
            let g = e.ground(pos.x, pos.z) - 0.3;
            if pos.y < g { pos.x = from.x; pos.z = from.z; pos.y = pos.y.max(e.ground(from.x, from.z)); }
        }
        // buildings: slide along walls, ride over roofs. Short steps so speed cannot tunnel.
        let r = mix(0.45, 1.0, self.ride);
        let up = Vector3::new(0.0, 1.0, 0.0);
        let mv = *pos - from;
        let n = (mv.length() / 0.9).ceil().max(1.0);
        let mut p = from + up;
        for _ in 0..n as i32 {
            let step = mv / n;
            let (q, push) = e.solids.slide([p.x, p.y, p.z], [step.x, step.y, step.z], r);
            p = v3(q);
            let dir = v3(push).normalized_or_zero();
            let into = self.vel.dot(dir).min(0.0);
            self.vel -= dir * into;
            // speed lost against a wall lifts the wizard over it
            if dir.y > -0.3 && into < -4.0 { self.vel.y = (self.vel.y - into * 0.55 * (1.0 - dir.y.max(0.0))).min(self.vel.y.max(34.0)); }
            // trunks and street furniture
            if self.vel.length() < 45.0 { if let Some(v) = e.walls.push([p.x, p.y - 0.7, p.z], 0.55, 1.6) {
                p.x += v[0];
                p.z += v[1];
                let d = Vector3::new(v[0], 0.0, v[1]).normalized_or_zero();
                let into = self.vel.dot(d).min(0.0);
                self.vel -= d * into;
            } }
        }
        *pos = p - up;

        // set foot on the ground
        let floor = e.floor(*pos);
        let calm = c.fly.y < -0.2 || idle;
        let hill = (e.raw(pos.x + 1.0, pos.z) - e.raw(pos.x - 1.0, pos.z)).abs().max((e.raw(pos.x, pos.z + 1.0) - e.raw(pos.x, pos.z - 1.0)).abs()) * 0.5;
        if calm && c.boost < 0.1 && self.ride > 0.95 && pos.y - floor < 0.75 && floor > -0.5 && self.vel.length() < 6.0 && hill < 0.9 && e.walls.push([pos.x, pos.y, pos.z], BODY, TALL).is_none() {
            self.mounted = false;
            self.grounded = true;
            self.vel.y = 0.0;
        }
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

    // ---------------------------------------------------------------- body, cat, camera

    fn animate(&mut self, e: &OceanEngine, pos: Vector3, before: Vector3, dt: f32) {
        let flat = Vector2::new(self.vel.x, self.vel.z).length();
        let foot = 1.0 - self.ride;
        let want = if flat > mix(0.35, 4.0, self.ride) { (-self.vel.x).atan2(-self.vel.z) } else if self.mounted { self.yaw } else { self.heading };
        let turn = wrap(want - self.heading);
        let rate = (turn * mix(7.5, 3.2, self.ride)).clamp(-6.5, 6.5);
        self.spin += (rate - self.spin) * (1.0 - (-13.0 * dt).exp());
        self.heading += self.spin * dt;
        // he follows the view as far as a neck turns; behind him, he looks ahead again
        let side = wrap(self.yaw + self.orbit - self.heading);
        let reach = 1.0 - smooth(1.5, 2.4, side.abs());
        let want = Vector2::new(side.clamp(-0.85, 0.85) * reach, self.pitch.clamp(-0.5, 0.5));
        self.gaze = self.gaze.lerp(want, 1.0 - (-3.6 * dt).exp());
        let ease = |a: f32, b: f32, r: f32| a + (b - a) * (1.0 - (-r * dt).exp());
        self.climb = ease(self.climb, self.vel.y.atan2(flat + 14.0) * 0.8 * self.ride, 4.0);
        self.roll = ease(self.roll, (turn * 1.5).clamp(-0.9, 0.9) * self.ride, 3.0);
        let acc = (self.vel - before) / dt.max(1e-3);
        self.accel = self.accel.lerp(acc.limit_length(Some(40.0)), 1.0 - (-16.0 * dt).exp());
        let t = self.time;
        let idle = 1.0 - (self.speed / 40.0).min(1.0);
        // breeze plus the air he moves through
        let gust = 1.0 + 0.6 * (t * 0.7).sin() + 0.35 * (t * 1.9 + 1.0).sin();
        let mut wind = Vector3::new(1.0, 0.0, 0.45) * 1.9 * gust * (1.0 - self.inside);
        wind -= self.vel.limit_length(Some(48.0)) * mix(0.55, 0.36, self.ride);
        let dark = e.darkness(pos, self.inside);
        let steps = if self.grounded && !self.crew.on { self.rig.soles.map(|q| (e.floor(pos + q) - pos.y).clamp(-0.45, 0.5)) } else { [0.0; 2] };
        let m = Motion {
            yaw: self.heading, pitch: self.climb + 0.03 * (t * 1.1).sin(), roll: self.roll + 0.04 * (t * 0.9).sin(),
            walk: if self.grounded { flat * foot } else { 0.0 }, ride: self.ride, rush: ((flat - 8.0) / 45.0).clamp(0.0, 1.0) * self.ride,
            lamp: dark, look: self.gaze, steps, accel: self.accel, wind,
            floor: if self.mounted { (e.floor(pos) - pos.y).clamp(-9.0, 0.0) } else { 0.0 }, time: t,
        };
        self.rig.step(&m, dt);
        let bob = Vector3::new(0.0, (t * 1.5).sin() * (0.05 + 0.10 * idle) * self.ride, 0.0);
        let (rows, pts) = (self.rig.rows().to_variant(), self.rig.points().to_variant());
        for s in &mut self.skin { s.set_shader_parameter("bones", &rows); s.set_shader_parameter("net", &pts); }
        // seen from inside his own hat there is nothing to see
        let close = self.cam_pos.distance_to(pos + Vector3::new(0.0, 1.3, 0.0)) > 0.62;
        if let Some(f) = &mut self.figure { f.set_position(bob); f.set_visible(close); }
        if let Some(l) = &mut self.light {
            l.set_position(self.rig.lamp_at + bob);
            l.set_param(light_3d::Param::ENERGY, dark * mix(2.6, 0.9, self.inside) * (1.0 + 0.05 * (t * 11.0).sin()));
            l.set_visible(dark > 0.02);
        }
        RenderingServer::singleton().global_shader_parameter_set("g_hero", &(pos + Vector3::new(0.0, 1.05, 0.0)).to_variant());
    }

    /// The spirit cat keeps him company whenever he stands still on the ground.
    fn familiar(&mut self, e: &OceanEngine, pos: Vector3, busy: bool, dt: f32) {
        self.still = if busy || self.speed > 0.8 || self.mounted || !self.grounded || self.ride > 0.02 { 0.0 } else { self.still + dt };
        let to = (self.still > 1.3) as i32 as f32;
        self.cat_show += (to - self.cat_show).clamp(-dt / if self.mounted { 0.25 } else { 0.7 }, dt / 1.2);
        let Some(c) = &mut self.cat else { return };
        c.set_visible(self.cat_show > 0.0);
        if self.cat_show <= 0.0 { return; }
        // stops now and then to look around
        let pace = 0.85 * smooth(-0.75, -0.35, (self.time * 0.31).sin());
        self.cat_a += pace * dt;
        self.cat_step += pace * dt * 15.0;
        let mut r = 1.05;
        let dir = Vector3::new(self.cat_a.cos(), 0.0, self.cat_a.sin());
        while r > 0.5 && e.walls.push([pos.x + dir.x * r, pos.y, pos.z + dir.z * r], 0.15, 0.4).is_some() { r -= 0.08; }
        let at = pos + dir * r;
        let ground = self.crew.footing(e, at + Vector3::new(0.0, 0.2, 0.0)) - pos.y;
        let y = ground.clamp(-0.6, 0.5);
        if self.cat_show < 0.05 { self.cat_y = y; }
        self.cat_y += (y - self.cat_y) * (1.0 - (-8.0 * dt).exp());
        c.set_position(Vector3::new(dir.x * r, self.cat_y, dir.z * r));
        // walks along the circle
        c.set_rotation(Vector3::new(0.0, (dir.z).atan2(-dir.x), 0.0));
        if let Some(m) = &mut self.cat_mat {
            m.set_shader_parameter("bones", &hero::cat_pose(self.cat_step, self.time).to_variant());
            m.set_shader_parameter("show", &self.cat_show.to_variant());
        }
    }

    fn chase(&mut self, e: &OceanEngine, pos: Vector3, moved: Vector3, dt: f32) {
        let to = pos + Vector3::new(0.0, self.chest(), 0.0);
        // steps and stairs are smoothed for the eye
        self.focus = Vector3::new(to.x, self.focus.y + moved.y * self.ride, to.z);
        self.focus.y += (to.y - self.focus.y) * (1.0 - (-mix(9.0, 30.0, self.ride) * dt).exp());
        let pos = self.focus;
        let off = self.cam_offset();
        let boom = self.boom();
        // second choice for tight places: centred and higher
        let high = off + self.look() * Vector3::new(-boom * 0.30, 0.0, 0.0) + Vector3::new(0.0, boom * 0.55, 0.0);
        // free length of a boom, as a fraction: stops short of terrain and walls
        let inside = self.inside > 0.5;
        let pad = mix(0.22, 0.5, self.ride);
        let deck = self.ship_shape();
        let hit = |p: Vector3| {
            let q = [p.x, p.y, p.z];
            if deck.as_ref().is_some_and(|d| d.hit(p, if inside { 0.16 } else { pad })) { return true; }
            p.y < e.ground(p.x, p.z) + pad || e.walls.hit(q, if inside { 0.16 } else { pad }) || if inside { false } else if self.ride > 0.5 { e.solids.push(q, 0.6).is_some() } else { e.solids.push_if(q, 0.3, true).is_some() }
        };
        let free = |d: Vector3| {
            let n = (d.length() / if inside { 0.15 } else { 0.4 }).ceil().clamp(8.0, 60.0) as i32;
            for k in 1..=n {
                if !hit(pos + d * (k as f32 / n as f32)) { continue; }
                let (mut a, mut b) = ((k - 1) as f32 / n as f32, k as f32 / n as f32);
                for _ in 0..4 { let m = (a + b) * 0.5; if hit(pos + d * m) { b = m } else { a = m } }
                return a;
            }
            1.0
        };
        let (a, b) = (free(off), if self.ride > 0.5 { free(high) } else { 0.0 });
        // switching needs a clear winner, so the camera does not flutter between the two
        let want_high = if a < 0.55 && b > a + 0.12 { 1.0 } else if a > 0.8 || self.ride < 0.5 { 0.0 } else { self.tight_to };
        self.tight_to = want_high;
        self.tight += (want_high - self.tight) * (1.0 - (-4.5 * dt).exp());
        let off = off.lerp(high, self.tight);
        let least = (0.45 / off.length()).min(0.22);
        let clear = free(off).max(least);
        let rate = if clear < self.reach { 16.0 } else { 1.6 };
        self.reach += (clear - self.reach) * (1.0 - (-rate * dt).exp());
        let want = pos + off * self.reach;
        // follow in the moving frame so fast flight does not stretch the boom
        self.cam_pos += Vector3::new(moved.x, moved.y * self.ride, moved.z);
        self.cam_pos = self.cam_pos.lerp(want, 1.0 - (-mix(11.0, 7.0, self.ride) * dt).exp());
        // whatever the easing did, the lens never ends up inside something
        let d = self.cam_pos - pos;
        self.cam_pos = pos + d * free(d).max(least);
        // aim at a point locked to the wizard: whatever moves the camera, the framing holds
        let look = self.look();
        let fwd = look * Vector3::new(0.0, 0.0, -1.0);
        let aim = pos + off + fwd * (boom + 9.0);
        // from the high spot, tilt down so the wizard stays in the lower third
        let aim = aim.lerp(pos + Vector3::new(0.0, 0.8, 0.0) + fwd * 4.0, self.tight);
        let dir = (aim - self.cam_pos).normalized();
        let basis = Basis::looking_at(dir);
        let roll = Basis::from_axis_angle(Vector3::BACK, self.roll * 0.16);
        let fov = mix(60.0, 62.0, self.ride) + 16.0 * (self.speed / 210.0).min(1.0) + 6.0 * self.inside;
        let mut p = self.cam_pos;
        let mut basis = basis * roll;
        if self.film.z > 0.0 {
            let base = self.base().get_position();
            let a = self.heading + self.film.x;
            p = base + Vector3::new(-a.sin() * self.film.z, self.film.y, -a.cos() * self.film.z);
            basis = Basis::looking_at(base + Vector3::new(0.0, 1.0, 0.0) - p);
            self.cam_pos = p;
        }
        if self.shot.2 > 0.0 {
            p = self.shot.0;
            basis = Basis::looking_at(self.shot.1 - p);
            self.cam_pos = p;
        }
        if let Some(c) = &mut self.camera {
            c.set_global_transform(Transform3D::new(basis, p));
            let f = c.get_fov();
            c.set_fov(if self.shot.2 > 0.0 { self.shot.2 } else { f + (fov - f) * (1.0 - (-2.5 * dt).exp()) });
        }
    }
}

fn v3(a: [f32; 3]) -> Vector3 { Vector3::new(a[0], a[1], a[2]) }

#[cfg(not(target_arch = "wasm32"))]
impl WizardFlight {
    /// Someone else moves him, until `None`: the way through a gate. `gate`: plane that hides what is behind it.
    pub fn carry(&mut self, to: Option<(Vector3, Vector3, f32)>, gate: Vector4) {
        self.carried = to;
        self.still = 0.0;
        for s in &mut self.skin { s.set_shader_parameter("gate", &gate.to_variant()); }
    }
    pub fn film_from(&mut self, eye: Vector3, at: Vector3, fov: f32) { self.shot = (eye, at, fov); }
    /// Standing on the ship, which moves under him.
    pub fn at_sea(&self) -> bool { self.crew.on }
    /// Not a moment for the spirit cat.
    pub fn hush(&mut self) { self.still = 0.0; }
    /// What other players see of him (online.rs).
    pub fn seen(&self) -> crate::avatar::Seen {
        crate::avatar::Seen { pos: self.base().get_position(), vel: self.vel, yaw: self.yaw + self.orbit, pitch: self.pitch, heading: self.heading, mounted: self.mounted, grounded: self.grounded, crossing: self.carried.is_some(), aboard: self.crew.on, below: self.below_deck() }
    }
}

fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    (a + t * 0.5).rem_euclid(t) - t * 0.5
}
