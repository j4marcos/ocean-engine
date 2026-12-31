//! Another player, seen from outside. Position, speed and gaze arrive (online.rs); cloth, steps, bank of
//! the broom and lantern are worked out here, with the same `Rig` as our own wizard.
use crate::engine::{material, to_mesh, OceanEngine};
use crate::hero::{self, Motion, Rig};
use crate::noise::{mix, smooth};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::*;
use godot::prelude::*;

/// What can be told of a wizard from outside.
#[derive(Clone, Copy, Default)]
pub struct Seen {
    pub pos: Vector3,
    pub vel: Vector3,
    pub yaw: f32,
    pub pitch: f32,
    pub heading: f32,
    pub mounted: bool,
    pub grounded: bool,
    /// halfway through a gate
    pub crossing: bool,
    /// on the ship, and in her cabin
    pub aboard: bool,
    pub below: bool,
}

/// Farther than this a figure is less than a pixel or two.
const SIGHT: f32 = 1100.0;

pub struct Avatar {
    root: Gd<Node3D>,
    figure: Gd<MeshInstance3D>,
    skin: Gd<ShaderMaterial>,
    light: Gd<OmniLight3D>,
    rig: Rig,
    ride: f32,
    climb: f32,
    roll: f32,
    gaze: Vector2,
    accel: Vector3,
    vel: Vector3,
    inside: f32,
    time: f32,
    /// time not yet lived by the body: far ones move their cloth less often
    due: f32,
    fresh: bool,
    cut: Vector4,
}

pub fn mesh() -> Gd<ArrayMesh> { to_mesh(&hero::wizard()) }

impl Avatar {
    pub fn new(parent: &mut Gd<Node>, mesh: &Gd<ArrayMesh>, seed: u16) -> Avatar {
        let mut root = Node3D::new_alloc();
        let skin = material("hero");
        let mut figure = MeshInstance3D::new_alloc();
        figure.set_mesh(mesh);
        figure.set_material_override(&skin);
        figure.set_custom_aabb(Aabb::new(Vector3::splat(-3.0), Vector3::splat(6.0)));
        root.add_child(&figure);
        let mut light = OmniLight3D::new_alloc();
        light.set_color(Color::from_rgb(1.0, 0.70, 0.36));
        light.set_param(light_3d::Param::RANGE, 17.0);
        light.set_visible(false);
        root.add_child(&light);
        root.set_visible(false);
        parent.add_child(&root);
        // each on their own beat, or a group would breathe as one
        Avatar { root, figure, skin, light, rig: Rig::new(), ride: 0.0, climb: 0.0, roll: 0.0, gaze: Vector2::ZERO, accel: Vector3::ZERO, vel: Vector3::ZERO, inside: 0.0, time: seed as f32 * 1.37, due: 0.0, fresh: true, cut: Vector4::ZERO }
    }
    pub fn remove(mut self) { self.root.queue_free(); }

    /// The plane that hides what has not come through yet; zero = nothing to hide.
    pub fn cut(&mut self, plane: Vector4) {
        if self.cut != plane { self.cut = plane; self.skin.set_shader_parameter("gate", &plane.to_variant()); }
    }
    /// `lamp`: may this one carry a real light? Only the nearest do. `least`: seconds between two moves of its cloth.
    /// `floor`: what is under a point, planks included.
    pub fn update(&mut self, e: &OceanEngine, floor: &dyn Fn(Vector3) -> f32, s: &Seen, eye: Vector3, lamp: bool, least: f32, dt: f32) {
        let far = eye.distance_to(s.pos);
        let seen = far < SIGHT;
        self.root.set_visible(seen);
        self.root.set_position(s.pos);
        let to = s.mounted as i32 as f32;
        if self.fresh { self.ride = to; self.vel = s.vel; } else { self.ride += (to - self.ride).clamp(-dt / 0.65, dt / 0.65); }
        self.time += dt;
        self.due += dt;
        if !seen { self.due = 0.0; self.fresh = true; return; }
        let every = least.max(if far < 60.0 { 0.0 } else if far < 200.0 { 0.030 } else { 0.10 });
        if self.due < every && !self.fresh { return; }
        let dt = self.due.min(0.1);
        // not all in the same frame
        self.due = if self.fresh { (self.time * 7.3).fract() * every } else { 0.0 };
        if self.fresh { self.rig.reset(); self.fresh = false; }

        let (vel, ride, t) = (s.vel, self.ride, self.time);
        let speed = vel.length();
        let flat = Vector2::new(vel.x, vel.z).length();
        let ease = |a: f32, b: f32, r: f32| a + (b - a) * (1.0 - (-r * dt).exp());
        // same rules as for our own wizard, see `animate` in flight.rs
        let want = if flat > mix(0.35, 4.0, ride) { (-vel.x).atan2(-vel.z) } else { s.heading };
        let turn = wrap(want - s.heading);
        let side = wrap(s.yaw - s.heading);
        let reach = 1.0 - smooth(1.5, 2.4, side.abs());
        self.gaze = self.gaze.lerp(Vector2::new(side.clamp(-0.85, 0.85) * reach, s.pitch.clamp(-0.5, 0.5)), 1.0 - (-3.6 * dt).exp());
        self.climb = ease(self.climb, vel.y.atan2(flat + 14.0) * 0.8 * ride, 4.0);
        self.roll = ease(self.roll, (turn * 1.5).clamp(-0.9, 0.9) * ride, 3.0);
        let acc = (vel - self.vel) / dt.max(1e-3);
        self.vel = vel;
        self.accel = self.accel.lerp(acc.limit_length(Some(40.0)), 1.0 - (-16.0 * dt).exp());
        self.inside = ease(self.inside, (s.below || e.walls.indoors([s.pos.x, s.pos.y + 0.3, s.pos.z])) as i32 as f32, 5.0);
        let gust = 1.0 + 0.6 * (t * 0.7).sin() + 0.35 * (t * 1.9 + 1.0).sin();
        let mut wind = Vector3::new(1.0, 0.0, 0.45) * 1.9 * gust * (1.0 - self.inside);
        wind -= vel.limit_length(Some(48.0)) * mix(0.55, 0.36, ride);
        e.stand(s.pos);
        let dark = e.darkness(s.pos, self.inside);
        let steps = if s.grounded && far < 60.0 { self.rig.soles.map(|q| (floor(s.pos + q) - s.pos.y).clamp(-0.45, 0.5)) } else { [0.0; 2] };
        self.rig.step(&Motion {
            yaw: s.heading, pitch: self.climb + 0.03 * (t * 1.1).sin(), roll: self.roll + 0.04 * (t * 0.9).sin(),
            walk: if s.grounded { flat * (1.0 - ride) } else { 0.0 }, ride, rush: ((flat - 8.0) / 45.0).clamp(0.0, 1.0) * ride,
            lamp: dark, look: self.gaze, steps, accel: self.accel, wind,
            floor: if s.mounted { (e.floor(s.pos) - s.pos.y).clamp(-9.0, 0.0) } else { 0.0 }, time: t,
        }, dt);
        let idle = 1.0 - (speed / 40.0).min(1.0);
        let bob = Vector3::new(0.0, (t * 1.5).sin() * (0.05 + 0.10 * idle) * ride, 0.0);
        self.skin.set_shader_parameter("bones", &self.rig.rows().to_variant());
        self.skin.set_shader_parameter("net", &self.rig.points().to_variant());
        self.figure.set_position(bob);
        self.figure.set_cast_shadows_setting(if far < 90.0 { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
        self.light.set_visible(lamp && dark > 0.02 && far < 160.0);
        self.light.set_position(self.rig.lamp_at + bob);
        self.light.set_param(light_3d::Param::ENERGY, dark * mix(2.6, 0.9, self.inside) * (1.0 + 0.05 * (t * 11.0).sin()));
    }
}

fn wrap(a: f32) -> f32 {
    let t = std::f32::consts::TAU;
    (a + t * 0.5).rem_euclid(t) - t * 0.5
}
