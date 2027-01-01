//! One reading of keyboard and every connected controller, merged.
use godot::classes::Input;
use godot::global::{JoyAxis, JoyButton, Key};
use godot::prelude::*;

const PADS: i32 = 8;

#[derive(Default, Clone, Copy)]
pub struct Controls {
    /// x right, y up, z back; length up to 1
    pub fly: Vector3,
    /// camera turn, -1..1: x right, y up
    pub look: Vector2,
    pub boost: f32,
    /// camera distance: -1 closer, 1 farther
    pub zoom: f32,
}

/// Round dead zone, then a soft curve: fine control near the centre, full speed at the rim.
fn stick(x: f32, y: f32) -> Vector2 {
    let v = Vector2::new(x, y);
    let l = v.length();
    if l < 0.16 { return Vector2::ZERO; }
    let t = ((l - 0.16) / 0.80).min(1.0);
    v / l * (0.35 * t + 0.65 * t * t)
}
fn longer(a: Vector2, b: Vector2) -> Vector2 { if b.length() > a.length() { b } else { a } }

#[derive(Default)]
pub struct Reader {
    /// Axes of unmapped controllers that rest at an end (raw triggers): never used as sticks.
    trigger: [[bool; 6]; PADS as usize],
    /// fingers on the glass (game/toque.gd): `fly` and `boost`, added to the rest
    pub touch: Controls,
}

impl Reader {
    pub fn read(&mut self) -> Controls {
        let i = Input::singleton();
        let k = |a: Key| i.is_physical_key_pressed(a) as i32 as f32;
        let mut c = Controls::default();
        let (mut mv, mut look, mut up) = (Vector2::ZERO, Vector2::ZERO, 0.0f32);
        // empty slots read as zero, so there is no need to ask which are connected
        for d in 0..PADS {
            let ax = |a: JoyAxis| i.get_joy_axis(d, a);
            let b = |b: JoyButton| i.is_joy_button_pressed(d, b) as i32 as f32;
            if i.is_joy_known(d) || i.get_joy_name(d).is_empty() {
                mv = longer(mv, stick(ax(JoyAxis::LEFT_X), ax(JoyAxis::LEFT_Y)));
                look = longer(look, stick(ax(JoyAxis::RIGHT_X), ax(JoyAxis::RIGHT_Y)));
                c.boost = c.boost.max(ax(JoyAxis::TRIGGER_RIGHT)).max(b(JoyButton::LEFT_STICK));
                let v = b(JoyButton::A) + b(JoyButton::RIGHT_SHOULDER) - b(JoyButton::B) - b(JoyButton::LEFT_SHOULDER) - ax(JoyAxis::TRIGGER_LEFT).max(0.0);
                if v.abs() > up.abs() { up = v; }
                c.zoom += b(JoyButton::DPAD_DOWN) - b(JoyButton::DPAD_UP);
            } else {
                // No layout on file. First two axes are the main stick on practically every device,
                // the next pair is usually the second one.
                let raw = [ax(JoyAxis::LEFT_X), ax(JoyAxis::LEFT_Y), ax(JoyAxis::RIGHT_X), ax(JoyAxis::RIGHT_Y)];
                let t = &mut self.trigger[d as usize];
                for q in 2..4 { if raw[q] < -0.97 && raw[5 - q].abs() < 0.2 { t[q] = true; } }
                mv = longer(mv, stick(raw[0], raw[1]));
                look = longer(look, stick(if t[2] { 0.0 } else { raw[2] }, if t[3] { 0.0 } else { raw[3] }));
                let v = b(JoyButton::A) - b(JoyButton::B);
                if v.abs() > up.abs() { up = v; }
                c.boost = c.boost.max(b(JoyButton::X)).max(b(JoyButton::from_ord(5))).max(b(JoyButton::from_ord(7)));
            }
        }
        mv = longer(mv, stick(self.touch.fly.x, self.touch.fly.z));
        if self.touch.fly.y != 0.0 { up = self.touch.fly.y; }
        c.boost = c.boost.max(self.touch.boost);
        c.fly = Vector3::new(k(Key::D) - k(Key::A) + mv.x, k(Key::SPACE) + k(Key::E) - k(Key::CTRL) - k(Key::Q) + up, k(Key::S) - k(Key::W) + mv.y);
        c.look = Vector2::new(k(Key::RIGHT) - k(Key::LEFT) + look.x, k(Key::UP) - k(Key::DOWN) - look.y);
        c.look = Vector2::new(c.look.x.clamp(-1.0, 1.0), c.look.y.clamp(-1.0, 1.0));
        c.boost = (c.boost + k(Key::SHIFT)).clamp(0.0, 1.0);
        c.zoom = (c.zoom + k(Key::X) - k(Key::Z)).clamp(-1.0, 1.0);
        c
    }
}
