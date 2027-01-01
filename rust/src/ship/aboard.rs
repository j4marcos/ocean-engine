//! The wizard aboard: carried by the ship, walking her decks, holding the wheel. A child of flight.rs.
use super::*;
use crate::ship::drive::{wrap as turnof, Orders};
use crate::ship::{hull, Ship};
use crate::walk::Walls;
use godot::global::{JoyAxis, Key};
use std::sync::Arc;

/// What is asked of a ship that sails in another player's world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Wish { Helm(bool), Anchor(bool), Course(f32) }

#[derive(Default)]
pub struct Crew {
    pub ship: Option<Gd<Ship>>,
    pub on: bool,
    pub helm: bool,
    /// feet, in the ship's own frame: the truth while aboard
    deck: Vector3,
    zoom: f32,
    /// last place on the broom close to her, in her frame
    near: Option<Vector3>,
    /// lets a script steer
    pub auto: Option<Orders>,
    /// her master is another player's game: orders go there and come back as her movement
    pub afar: bool,
    pub wishes: Vec<Wish>,
    /// the wheel was asked for
    pub want: bool,
    /// own hands on the controls, for the ship afar
    pub hands: [f32; 2],
    /// name of someone else at the wheel, and how they hold it
    pub pilot: Option<String>,
    pub theirs: [f32; 2],
}
impl Crew {
    pub fn place(&self) -> Vector3 { self.deck }
    /// Floor for whatever keeps him company: planks while he is aboard.
    pub fn footing(&self, e: &OceanEngine, p: Vector3) -> f32 {
        let Some(s) = self.ship.as_ref().filter(|_| self.on) else { return e.floor(p) };
        let s = s.bind();
        let q = s.frame().affine_inverse() * p;
        s.floor(q).map_or(p.y, |y| (s.frame() * Vector3::new(q.x, y, q.z)).y)
    }
}
/// Her walls and the way into her frame, for the camera.
pub struct Shape { walls: Arc<Walls>, into: Transform3D }
impl Shape {
    pub fn hit(&self, p: Vector3, r: f32) -> bool { let q = self.into * p; self.walls.hit([q.x, q.y, q.z], r) }
}
fn a3(v: Vector3) -> [f32; 3] { [v.x, v.y, v.z] }

fn orders(touch: Vector3) -> Orders {
    let i = Input::singleton();
    let k = |a: Key| i.is_physical_key_pressed(a) as i32 as f32;
    let mut o = Orders { course: k(Key::D) - k(Key::A), sails: k(Key::W) - k(Key::S), ..Default::default() };
    let far = |v: f32| if v.abs() < 0.2 { 0.0 } else { v };
    for d in 0..8 {
        o.course += far(i.get_joy_axis(d, JoyAxis::LEFT_X));
        o.sails -= far(i.get_joy_axis(d, JoyAxis::LEFT_Y));
    }
    o.course += far(touch.x);
    o.sails -= far(touch.z);
    Orders { course: o.course.clamp(-1.0, 1.0), sails: o.sails.clamp(-1.0, 1.0), ..o }
}

impl WizardFlight {
    /// Moves the ship, and with her whoever stands on her or hovers close above.
    pub(super) fn sail(&mut self, e: &OceanEngine, c: &mut Controls, pos: &mut Vector3, dt: f32) {
        let Some(mut ship) = self.crew.ship.clone() else { return };
        if self.touring || !self.path.is_empty() { self.go_ashore(); }
        let old = ship.bind().frame();
        let yaw = ship.bind().drive.yaw;
        let mut o = self.crew.auto.unwrap_or_default();
        if self.crew.pilot.is_some() { o = Orders { course: self.crew.theirs[0], sails: self.crew.theirs[1], ..Default::default() }; }
        self.crew.hands = [0.0; 2];
        if self.crew.helm {
            let q = orders(self.input.touch.fly);
            if q.course != 0.0 || q.sails != 0.0 { o = q; self.crew.auto = None; }
            self.crew.hands = [o.course, o.sails];
            c.fly = Vector3::ZERO;
            c.boost = 0.0;
        }
        ship.bind_mut().advance(e, o, dt);
        let s = ship.bind();
        let turned = turnof(s.drive.yaw - yaw);
        let local = old.affine_inverse() * *pos;
        let held = if self.crew.on { *pos = s.frame() * self.crew.deck; 1.0 } else if self.mounted && !self.touring {
            let k = s.over(local);
            *pos += (s.frame() * local - *pos) * k;
            k
        } else { 0.0 };
        self.yaw += turned * held;
        self.heading += turned * held;
    }

    pub(super) fn walk_deck(&mut self, c: Controls, pos: &mut Vector3, dt: f32) {
        let Some(ship) = self.crew.ship.clone() else { return };
        let s = ship.bind();
        let f = s.frame();
        if self.crew.helm {
            self.crew.deck = v3(hull::HELM);
            self.vel = Vector3::ZERO;
            self.grounded = true;
            self.heading += wrap(s.drive.yaw - self.heading) * (1.0 - (-8.0 * dt).exp());
            *pos = f * self.crew.deck;
            return;
        }
        let mut p = self.crew.deck;
        let inside = hull::indoors([p.x, p.y + 0.3, p.z]);
        let mut wish = Basis::from_axis_angle(Vector3::UP, self.yaw) * Vector3::new(c.fly.x, 0.0, c.fly.z);
        if wish.length() > 1.0 { wish = wish.normalized(); }
        let top = WALK + c.boost * if inside { 1.0 } else { 2.2 };
        let flat = Vector3::new(self.vel.x, 0.0, self.vel.z).lerp(wish * top, 1.0 - (-9.0 * dt).exp());
        if c.fly.y > 0.3 && !inside {
            let v = s.velocity();
            drop(s);
            self.crew.on = false;
            self.vel = flat + v * 0.25;
            self.mount(5.5);
            return;
        }
        // from here on in her frame: the deck is flat there
        let turn = Basis::from_axis_angle(Vector3::UP, -s.drive.yaw);
        let d = turn * flat * dt;
        let q = s.walls.slide(a3(p), d.x, d.z, BODY, TALL);
        let real = turn.transposed() * (Vector3::new(q[0] - p.x, 0.0, q[1] - p.z) / dt.max(1e-4));
        let keep = if real.length() < flat.length() { real } else { flat };
        (self.vel.x, self.vel.z) = (keep.x, keep.z);
        (p.x, p.z) = (q[0], q[1]);
        let Some(floor) = s.floor(p) else { drop(s); self.crew.on = false; self.mount(2.0); return };
        let gap = p.y - floor;
        if gap <= 0.5 && self.vel.y <= 0.0 { p.y -= gap * (1.0 - (-12.0 * dt).exp()); self.vel.y = 0.0; self.grounded = true; } else {
            self.vel.y -= 15.0 * dt;
            p.y = (p.y + self.vel.y * dt).max(floor);
            self.grounded = p.y <= floor;
            if self.grounded { self.vel.y = 0.0; }
        }
        self.crew.deck = p;
        *pos = f * p;
    }

    /// On the broom near her: keeps out of planks and masts, and sets foot on deck when he settles.
    pub(super) fn near_ship(&mut self, c: Controls, pos: &mut Vector3) {
        let Some(ship) = self.crew.ship.clone() else { return };
        if !self.mounted { self.crew.near = None; return; }
        let s = ship.bind();
        let f = s.frame();
        if (f.origin - *pos).length() > 45.0 { self.crew.near = None; return; }
        let to = f.affine_inverse() * *pos;
        // short steps from where he was, seen from the ship: neither a dive nor her own speed takes him through a plank
        let from = match self.crew.near { Some(q) if (q - to).length() < 30.0 => q, _ => to };
        let n = ((to - from).length() / 0.35).ceil().max(1.0);
        let mut p = from;
        for _ in 0..n as i32 {
            p += (to - from) / n;
            if let Some(v) = s.walls.push([p.x, p.y + 0.2, p.z], 0.5, 1.4) {
                (p.x, p.z) = (p.x + v[0], p.z + v[1]);
                let d = f.basis * Vector3::new(v[0], 0.0, v[1]).normalized_or_zero();
                let k = self.vel.dot(d).min(0.0);
                self.vel -= d * k;
            }
            if let Some(y) = s.floor(p) { if p.y < y + 0.25 { p.y = y + 0.25; self.vel.y = self.vel.y.max(0.0); } }
        }
        if let Some(y) = s.floor(p) {
            let idle = c.fly.length() < 0.05;
            if idle && p.y - y < 2.5 && p.y > y + 0.25 { self.vel.y = self.vel.y.min(-1.6); }
            if (idle || c.fly.y < -0.2) && c.boost < 0.1 && self.ride > 0.95 && p.y - y < 0.75 && self.vel.length() < 6.0 && s.walls.push([p.x, y, p.z], BODY, TALL).is_none() {
                self.crew.on = true;
                self.crew.deck = p;
                self.mounted = false;
                self.grounded = true;
                self.vel = Vector3::ZERO;
            }
        }
        // once on deck the next flight starts afresh
        self.crew.near = (!self.crew.on).then_some(p);
        *pos = f * p;
    }

    pub(super) fn go_ashore(&mut self) {
        self.let_go();
        self.crew.on = false;
        self.crew.near = None;
    }
    pub(super) fn below_deck(&self) -> bool { let p = self.crew.deck; self.crew.on && hull::indoors([p.x, p.y + 0.3, p.z]) }
    pub(super) fn ship_shape(&self) -> Option<Shape> {
        // from the wheel the whole ship is in view and nothing of her stops the camera
        if self.crew.helm { return None; }
        let s = self.crew.ship.as_ref()?.bind();
        let f = s.frame();
        (self.crew.on || (f.origin - self.cam_pos).length() < 60.0).then(|| Shape { walls: s.bulk.clone(), into: f.affine_inverse() })
    }

    /// At the wheel the lens is either far enough astern to see all of her, or right behind the helmsman: never in the stern.
    pub(super) fn helm_boom(&self) -> f32 {
        let z = self.zoom * 0.68;
        if z < 9.0 { 2.3 } else { z.max(18.0) }
    }
    /// Close behind him the lens stands to one side and a little higher, so the wheel shows: share of the boom, metres up.
    pub(super) fn helm_aside(&self) -> (f32, f32) { if self.helm_boom() < 9.0 { (0.85, 0.45) } else { (0.0, 0.0) } }

    /// Wheel within reach?
    pub(super) fn station(&self) -> u8 {
        if !self.crew.on { return 0; }
        let d = |q: [f32; 3]| (self.crew.deck - v3(q)).length();
        if d(hull::HELM) < 1.6 { 1 } else if d(hull::CAPSTAN) < 2.0 { 2 } else { 0 }
    }
    pub(super) fn use_station(&mut self) -> bool {
        let Some(mut ship) = self.crew.ship.clone() else { return false };
        if self.crew.helm || self.crew.want { self.let_go(); return true; }
        match self.station() {
            1 if self.crew.pilot.is_some() => false,
            1 if self.crew.afar => { self.crew.want = true; self.crew.wishes.push(Wish::Helm(true)); true }
            1 => { self.take_wheel(); true }
            2 => { self.turn_capstan(&mut ship); true }
            _ => false,
        }
    }
    pub fn take_wheel(&mut self) {
        let Some(ship) = self.crew.ship.clone() else { return };
        self.crew.want = false;
        self.crew.helm = true;
        self.crew.zoom = self.zoom;
        self.zoom = 33.0;
        self.reach = 1.0;
        self.yaw = ship.bind().drive.yaw;
        self.pitch = -0.16;
    }
    /// Hands off the wheel, or no longer waiting for it.
    pub fn let_go(&mut self) {
        if self.crew.helm { self.zoom = self.crew.zoom; }
        if self.crew.afar && (self.crew.helm || self.crew.want) { self.crew.wishes.push(Wish::Helm(false)); }
        self.crew.helm = false;
        self.crew.want = false;
    }
    fn turn_capstan(&mut self, ship: &mut Gd<Ship>) {
        let down = !ship.bind().drive.anchored;
        if self.crew.afar { self.crew.wishes.push(Wish::Anchor(down)); } else { ship.bind_mut().drive.anchored = down; }
    }
    /// The ship under him goes back to another sea: he stays in the air where he is.
    pub fn cast_off(&mut self) {
        let was = self.crew.on;
        self.go_ashore();
        if was { self.mount(2.0); self.ride = 1.0; }
    }
    pub(super) fn haul_anchor(&mut self) -> bool {
        if !self.crew.helm { return false; }
        if let Some(mut s) = self.crew.ship.clone() { self.turn_capstan(&mut s); }
        true
    }
    pub(super) fn order_ahead(&mut self) -> bool {
        if !self.crew.helm { return false; }
        self.crew.auto = None;
        if self.crew.afar { self.crew.wishes.push(Wish::Course(turnof(self.yaw))); }
        else if let Some(s) = &mut self.crew.ship { s.bind_mut().drive.order(self.yaw); }
        true
    }
    pub(super) fn go_aboard(&mut self) {
        let Some(ship) = self.crew.ship.clone() else { return };
        self.touring = false;
        self.path.clear();
        if self.crew.helm { return; }
        let s = ship.bind();
        self.crew.on = true;
        self.crew.deck = Vector3::new(0.9, hull::QUARTER, 11.0);
        self.vel = Vector3::ZERO;
        self.mounted = false;
        self.grounded = true;
        self.ride = 0.0;
        self.orbit = 0.0;
        self.yaw = s.drive.yaw;
        self.heading = self.yaw;
        self.pitch = -0.08;
        self.zoom = 6.5;
        let p = s.frame() * self.crew.deck;
        drop(s);
        self.base_mut().set_position(p);
        self.rig.reset();
        self.snap_camera();
    }
    pub(super) fn put_on_deck(&mut self, p: Vector3, yaw: f32) {
        let Some(ship) = self.crew.ship.clone() else { return };
        self.crew.deck = p;
        let (f, y) = { let s = ship.bind(); (s.frame(), s.drive.yaw) };
        self.yaw = y + yaw;
        self.heading = self.yaw;
        self.inside = self.below_deck() as i32 as f32;
        self.base_mut().set_position(f * p);
        self.snap_camera();
    }
    pub(super) fn deck_help(&self, pad: bool) -> String {
        let (f, a) = if pad { ("X", "A") } else { ("F", "Espaço") };
        if self.crew.helm { return if pad { "analógico: rumo e velas   RB rumo para onde você olha   A âncora   X soltar o leme".into() } else { "A/D mudar o rumo   E rumo para onde você olha   W/S soltar e recolher velas   Espaço âncora   F soltar o leme".into() }; }
        match self.station() {
            1 if self.crew.want => "esperando o leme".into(),
            1 => self.crew.pilot.as_ref().map_or(format!("{f}: assumir o leme"), |n| format!("{n} está no leme")),
            2 => format!("{f}: âncora"),
            _ if self.crew.on => format!("o leme fica no convés de trás, a âncora na proa   {a}: montar na vassoura e sair voando"),
            _ => String::new(),
        }
    }
}
