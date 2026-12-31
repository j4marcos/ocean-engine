//! How the ship moves: wind on the sails, rudder, anchor, shallows and swell. Plain numbers, no engine types.
//! The captain orders a course; the crew (`crew`) puts the rudder over, swings the yards and holds it.
//! Angles: yaw grows to the left. `slant` is where the wind blows seen from the deck, 0 from astern, PI from ahead,
//! positive when it blows toward the left. A yard at `b` has turned that far to the left from square across.
use crate::noise::smooth;
use std::f32::consts::{PI, TAU};

/// Metres per second with every sail well trimmed and the wind astern.
pub const TOP: f32 = 15.0;
const EDGE: f32 = 6000.0;
/// Water she needs under the waterline.
pub const DRAUGHT: f32 = 2.9;

/// How far the shrouds let a yard turn.
pub const SHARP: f32 = 0.72;
/// Closest she sails to the wind, as a slant: 65 degrees off the bow. Nearer than that she goes in zigzag.
pub const CLOSE: f32 = 2.0;
/// Half width of the zigzag, metres.
const LEG: f32 = 170.0;

/// What is asked for this frame, each -1..1. `course` swings the ordered course to the right.
/// `wheel` and `brace` are for whoever wants to do the crew's work by hand: the wheel then stays where it is left.
#[derive(Default, Clone, Copy)]
pub struct Orders { pub course: f32, pub sails: f32, pub wheel: f32, pub brace: f32 }

/// What the ship feels around her.
pub trait Sea {
    /// Terrain height, negative under water.
    fn bed(&self, x: f32, z: f32) -> f32;
    fn swell(&self, x: f32, z: f32) -> f32;
    /// Shortest way out for a ball, if it touches something.
    fn shove(&self, x: f32, z: f32, r: f32) -> Option<[f32; 2]>;
}

#[derive(Clone, Copy, Debug)]
pub struct Drive {
    pub x: f32, pub z: f32, pub yaw: f32,
    /// along the keel (negative: astern), sideways to the right, turning to the left
    pub speed: f32, pub sway: f32, pub spin: f32,
    /// rudder (right is positive), sails set, yards of the main and of the fore mast
    pub helm: f32, pub sails: f32, pub brace: f32, pub fore: f32,
    /// ordered heading, and whether the crew holds it
    pub course: f32, pub crew: bool,
    /// side of the zigzag against the wind: 0 none, else the sign of the slant she keeps
    pub beat: f32,
    /// turning through the eye of the wind
    pub tack: bool,
    /// stopped with the wind ahead: falls off until she has way again
    pub irons: bool,
    /// fore yards held against the wind to push the bow round, and the side the jibs are hauled to for the same end
    boxed: bool, jib: f32,
    /// direction of a long turn, once chosen: 1 left, -1 right
    pub way: f32, decided: f32, clock: f32,
    /// where the zigzag began, and which course it serves
    from: [f32; 3],
    /// rudder kept over to balance the sails
    lean: f32,
    hauling: [bool; 2],
    pub anchored: bool,
    /// how far down the anchor is, 0..1
    pub drop: f32,
    pub y: f32, pub vy: f32,
    pub pitch: f32, vp: f32,
    pub roll: f32, vr: f32,
    /// heading the wind blows toward, and its strength around 1
    pub wind: f32, pub gust: f32,
    /// how well the yards take the wind, 0..1
    pub fit: f32,
    pub aground: f32,
    trimmed: f32,
    pub t: f32,
}
pub fn wrap(a: f32) -> f32 { (a + PI).rem_euclid(TAU) - PI }

/// Places along the hull that feel for bottom and walls: ahead, aside.
const HULL: [(f32, f32); 10] = [(17.0, 0.0), (9.0, 3.4), (9.0, -3.4), (0.0, 4.4), (0.0, -4.4), (-9.0, 4.0), (-9.0, -4.0), (-15.0, 0.0), (5.0, 0.0), (-5.0, 0.0)];
/// How badly she is caught there: metres of keel in the ground and of hull in walls, summed.
fn stuck(sea: &impl Sea, x: f32, z: f32, yaw: f32) -> f32 {
    let (s, c) = yaw.sin_cos();
    HULL.iter().map(|(l, w)| {
        let (px, pz) = (x - s * l + c * w, z - c * l - s * w);
        (sea.bed(px, pz) + DRAUGHT).max(0.0) + sea.shove(px, pz, 2.2).map_or(0.0, |v| v[0].hypot(v[1]))
    }).sum()
}

impl Drive {
    pub fn new(x: f32, z: f32, yaw: f32) -> Drive { Drive { x, z, yaw, speed: 0.0, spin: 0.0, sway: 0.0, helm: 0.0, sails: 0.0, brace: 0.0, fore: 0.0, course: yaw, crew: true, beat: 0.0, tack: false, irons: false, boxed: false, jib: 0.0, way: 0.0, decided: yaw, clock: 0.0, from: [x, z, yaw], lean: 0.0, hauling: [false; 2], anchored: true, drop: 1.0, y: 0.0, vy: 0.0, pitch: 0.0, vp: 0.0, roll: 0.0, vr: 0.0, wind: 0.0, gust: 1.0, fit: 0.0, aground: 0.0, trimmed: 0.0, t: 0.0 } }
    pub fn time(&self) -> f32 { self.t }
    pub fn ahead(&self) -> [f32; 2] { [-self.yaw.sin(), -self.yaw.cos()] }
    /// Where the wind comes from, seen from the deck: 0 astern, PI ahead.
    pub fn slant(&self) -> f32 { wrap(self.wind - self.yaw) }
    /// Best angle for the yards: halfway to the wind, as far as the shrouds allow.
    pub fn best(&self) -> f32 { (self.slant() * 0.5).clamp(-SHARP, SHARP) }

    /// Does the wind still get behind a sail? 1 up to a beam wind, 0 when it blows from ahead. `more` radians of grace.
    pub fn draw(&self, more: f32) -> f32 { 1.0 - smooth(1.75 + more, 2.45 + more, self.slant().abs()) }

    /// Wind on a square sail whose yard stands at `b`: 1 full, 0 edge on, negative when it is pressed back on the mast.
    pub fn press(&self, b: f32) -> f32 { (2.6 * (self.slant() - b).cos()).clamp(-1.0, 1.0) }
    /// Pull ahead of both masts with their yards at these angles.
    fn pull(&self, fore: f32, main: f32) -> f32 {
        // dead before the wind the after sails take it from the fore sails
        let shade = 1.0 - 0.15 * (1.0 - smooth(0.0, 0.6, self.slant().abs()));
        (0.45 * self.press(fore) * fore.cos() + 0.55 * self.press(main) * main.cos()) * shade
    }
    /// Swings the ordered course to the right by this much. It stops short of half a turn ahead of her, so that holding the key never flips the side.
    fn point(&mut self, by: f32) {
        let off = if self.crew { wrap(self.course - self.yaw) } else { 0.0 };
        self.order(self.yaw + (off - by).clamp(-2.8, 2.8));
    }
    /// Which way she is being turned: 1 left, -1 right, 0 on her course.
    pub fn turning(&self) -> f32 {
        let off = wrap(self.course - self.yaw);
        if self.way != 0.0 { self.way } else if self.beat == 0.0 && off.abs() > 0.12 { off.signum() } else { 0.0 }
    }
    /// Orders a heading. The crew takes over from there.
    pub fn order(&mut self, yaw: f32) { self.course = wrap(yaw); self.crew = true; }

    /// The crew's work for one frame: which way to turn, rudder, yards.
    fn work(&mut self, dt: f32) {
        let a = self.slant();
        // a course too near the wind is reached in zigzag, as close to it as she goes
        let against = wrap(self.wind - self.course).abs();
        let goal = if against <= CLOSE + if self.beat != 0.0 { -0.06 } else { 0.06 } { self.beat = 0.0; self.course } else {
            if self.beat == 0.0 || wrap(self.from[2] - self.course).abs() > 0.05 { self.beat = if a >= 0.0 { 1.0 } else { -1.0 }; self.from = [self.x, self.z, self.course]; }
            let (s, c) = self.course.sin_cos();
            let off = -(self.x - self.from[0]) * c + (self.z - self.from[1]) * s;
            let leg = wrap(self.wind - self.beat * CLOSE);
            if off.abs() > LEG && off * wrap(leg - self.course) > 0.0 && self.way == 0.0 { self.beat = -self.beat; }
            wrap(self.wind - self.beat * CLOSE)
        };
        if self.speed < 1.5 && a.abs() > 2.25 && !self.tack { self.irons = true; }
        if self.speed > 4.5 { self.irons = false; }
        let goal = if self.irons { wrap(self.wind - a.signum() * 1.45) } else { goal };
        let err = wrap(goal - self.yaw);
        // a long turn keeps its direction; through the eye of the wind only with enough way on, else round before it
        let mid = self.tack && a.abs() > CLOSE;
        if err.abs() < 0.30 { self.way = 0.0; self.tack = false; }
        else if self.way == 0.0 || (wrap(goal - self.decided).abs() > 0.25 && !mid) {
            let d = err.signum();
            let eye = (a - err).abs() > PI;
            self.tack = eye && self.speed > 7.0 && self.sails > 0.5;
            self.way = if eye && !self.tack { -d } else { d };
            self.decided = goal;
            self.clock = 0.0;
        }
        self.clock += dt;
        if self.tack && (self.clock > 40.0 || self.speed < 0.5) { self.tack = false; if a * self.way < 0.0 { self.way = -self.way; } }
        let left = if self.way != 0.0 { self.way * (err * self.way).rem_euclid(TAU) } else { err };

        // rudder: over for the turn, eased before she gets there, a little kept on against the pull of the sails
        if left.abs() < 0.15 && self.speed > 1.0 { self.lean = (self.lean + left * 0.10 * dt).clamp(-0.5, 0.5); }
        let astern = if self.speed < -0.3 { -1.0 } else { 1.0 };
        let afloat = 1.0 - smooth(0.2, 0.75, self.drop);
        let to = (-(1.6 * (left.clamp(-1.5, 1.5) - 4.5 * self.spin) + self.lean) * astern).clamp(-1.0, 1.0) * afloat;
        self.helm += (to - self.helm).clamp(-0.50 * dt, 0.50 * dt);

        // yards: halfway between wind and keel. With the wind ahead the fore yards are left standing, so that it presses
        // the bow round, while the main yards already swing over for the new side
        let s = left.signum();
        let (mut fore, mut main) = (self.best(), self.best());
        if left.abs() > 0.2 {
            // once well past the eye they are let go in time to fill on the new side
            if a.abs() > 2.25 { self.boxed = true; }
            if a.abs() < if self.irons { 1.75 } else if a * s > 0.0 { 2.85 } else { 2.25 } { self.boxed = false; }
            if self.boxed { fore = -s * SHARP; }
            if a.abs() > 2.85 { main = s * SHARP; }
        }
        self.jib = if a * s > 0.0 && left.abs() > 0.05 { a.signum() * smooth(1.8, 2.2, a.abs()) } else { 0.0 };
        // hauled in spells, not trembled about; the main mast is the heavier
        for (k, (yard, to, rate)) in [(&mut self.fore, fore, 0.20f32), (&mut self.brace, main, 0.17)].into_iter().enumerate() {
            let d = to - *yard;
            if d.abs() > 0.07 { self.hauling[k] = true; }
            if d.abs() < 0.004 { self.hauling[k] = false; }
            if self.hauling[k] { let v = rate * smooth(0.0, 0.10, d.abs() + 0.02); *yard += d.clamp(-v * dt, v * dt); }
        }
    }

    /// The wind follows from her clock alone. It turns slowly over minutes.
    pub fn weather(&mut self) {
        let t = self.t;
        self.wind = wrap(0.95 + 0.75 * (t / 97.0).sin() + 0.35 * (t / 41.0 + 1.0).sin());
        self.gust = 1.0 + 0.10 * (t * 0.31).sin() + 0.06 * (t * 0.83 + 2.0).sin();
    }
    pub fn step(&mut self, sea: &impl Sea, o: Orders, dt: f32) {
        self.t += dt;
        let t = self.t;
        self.weather();
        let ease = |r: f32| 1.0 - (-r * dt).exp();

        self.sails = (self.sails + o.sails * 0.42 * dt).clamp(0.0, 1.0);
        if o.course.abs() > 0.05 { self.point(o.course * 0.70 * dt); }
        if o.wheel.abs() > 0.05 { self.crew = false; self.helm = (self.helm + o.wheel * 0.75 * dt).clamp(-1.0, 1.0); }
        if self.crew { self.work(dt); }
        // yards by hand, for a while; without a course to hold they only follow the wind
        if o.brace.abs() > 0.05 { self.brace = (self.brace + o.brace * 0.65 * dt).clamp(-SHARP, SHARP); self.trimmed = 14.0; }
        self.trimmed = (self.trimmed - dt).max(0.0);
        if !self.crew && self.trimmed <= 0.0 { let d = self.best() - self.brace; self.brace += d.clamp(-0.17 * dt, 0.17 * dt); }
        if !self.crew { self.fore = self.brace; }
        let (pf, pm) = (self.press(self.fore), self.press(self.brace));
        let pull = self.pull(self.fore, self.brace);
        self.fit = (pull / self.pull(self.best(), self.best()).max(0.15)).clamp(0.0, 1.0);

        self.drop += (self.anchored as i32 as f32 - self.drop).clamp(-dt / 5.0, dt / 1.6);
        let held = smooth(0.75, 1.0, self.drop);

        // heavy: she gathers way slowly and carries it long. Pressed back, the sails drive her slowly astern
        let set = self.sails * self.gust * (1.0 - held);
        let fast = if pull > 0.0 { TOP * pull.sqrt() } else { -TOP * 0.22 * (-pull).sqrt() };
        let want = fast * set * (1.0 - 0.30 * (self.spin.abs() / 0.14).min(1.0));
        let rate = if held > 0.1 { 0.9 * held } else if pull < 0.0 && self.speed > 0.0 { 0.055 } else if want.abs() > self.speed.abs() { 0.13 } else { 0.085 };
        self.speed += (want - self.speed) * ease(rate);

        // push to the left of all square sails: heels her and sets her off sideways
        let side = 0.45 * pf * self.fore.sin() + 0.55 * pm * self.brace.sin();
        // the rudder only bites in moving water, and turns her in a wide circle; a dropped anchor swings her round
        let u = self.speed;
        let way = (u / 5.0).clamp(0.0, 1.0);
        let mut turn = -self.helm * u / (52.0 + 2.2 * u.abs()) * (1.0 + 2.6 * held * way);
        // sails at the bow push it off the wind, the mizzen pushes the stern: balanced on a reach, strong when aback
        turn += 0.050 * set * (pf * self.fore.sin() - 0.66 * self.slant().sin() + if self.crew { self.jib } else { 0.0 });
        // aground the hands pole her off
        if self.aground > 0.0 { turn -= self.helm * 0.05; }
        self.spin += (turn - self.spin) * ease(0.45);
        // she turns about a point near the bow: the stern swings wide and the hull slides outward; the wind adds its drift
        let slide = (self.spin * 9.0 - 1.1 * side * set) * (1.0 - held);
        self.sway += (slide - self.sway) * ease(1.1);
        let was = (self.x, self.z, self.yaw);
        self.yaw = wrap(self.yaw + self.spin * dt);
        let f = self.ahead();
        // shallows and walls: felt at the bow, along the sides and at the stern
        let across = [-f[1], f[0]];
        let (x, z) = (self.x + (f[0] * self.speed + across[0] * self.sway) * dt, self.z + (f[1] * self.speed + across[1] * self.sway) * dt);
        let mut push = [0.0f32; 2];
        let mut hits = 0.0;
        for (l, w) in HULL {
            let p = [x + f[0] * l + across[0] * w, z + f[1] * l + across[1] * w];
            let over = sea.bed(p[0], p[1]) + DRAUGHT;
            if over > 0.0 {
                // toward deeper water
                let g = [sea.bed(p[0] + 3.0, p[1]) - sea.bed(p[0] - 3.0, p[1]), sea.bed(p[0], p[1] + 3.0) - sea.bed(p[0], p[1] - 3.0)];
                let n = g[0].hypot(g[1]).max(1e-3);
                let k = over.min(3.0) * 0.5;
                push = [push[0] - g[0] / n * k, push[1] - g[1] / n * k];
                hits += 1.0;
            }
            if let Some(v) = sea.shove(p[0], p[1], 2.2) { push = [push[0] + v[0], push[1] + v[1]]; hits += 1.0; }
        }
        self.x = x;
        self.z = z;
        if hits > 0.0 {
            let l = push[0].hypot(push[1]);
            let cap = (l.min(4.0) * 2.2 + 0.4) * dt;
            if l > 1e-4 { self.x += push[0] / l * cap; self.z += push[1] / l * cap; }
            // only the part of her way that runs into it is lost
            let into = -(push[0] * f[0] + push[1] * f[1]) / l.max(1e-4);
            self.speed *= 1.0 - ease(3.2 * into.max(0.12));
            self.sway *= 1.0 - ease(3.0);
            let nose = push[0] * across[0] + push[1] * across[1];
            self.spin -= nose.clamp(-1.0, 1.0) * 0.10 * dt * into.max(0.0);
            self.aground = 1.2;
            // in a tight spot the pushes cancel out: then she gives way wherever it gets better, and never goes deeper in
            let (a, b) = (stuck(sea, was.0, was.1, was.2), stuck(sea, self.x, self.z, self.yaw));
            if b > a && b > 0.5 {
                let mut best = (a, was);
                for k in 0..9 { for yaw in [was.2, self.yaw] {
                    let step = if k < 8 { 2.5 * dt } else { 0.0 };
                    let q = (was.0 + (k as f32 * TAU / 8.0).cos() * step, was.1 + (k as f32 * TAU / 8.0).sin() * step, yaw);
                    let v = stuck(sea, q.0, q.1, q.2);
                    if v < best.0 { best = (v, q); }
                } }
                (self.x, self.z, self.yaw) = best.1;
            }
        }
        self.aground = (self.aground - dt).max(0.0);
        // the edge of the world: a current turns her back toward the land
        let out = smooth(EDGE - 400.0, EDGE, self.x.abs().max(self.z.abs()));
        if out > 0.0 {
            let home = self.x.atan2(self.z);
            if self.crew && wrap(home - self.course).abs() > 1.2 { self.order(home); }
            self.yaw = wrap(self.yaw + wrap(self.x.atan2(self.z) - self.yaw).clamp(-1.0, 1.0) * 0.45 * out * dt);
        }
        for q in [&mut self.x, &mut self.z] { *q = q.clamp(-EDGE - 100.0, EDGE + 100.0); }

        // rides the swell: mean height, slope along and across, each on a damped spring
        let h = |l: f32, w: f32| sea.swell(self.x + f[0] * l + across[0] * w, self.z + f[1] * l + across[1] * w);
        let (b, s, l, r) = (h(12.0, 0.0), h(-12.0, 0.0), h(0.0, -5.0), h(0.0, 5.0));
        let fast = (self.speed / TOP).clamp(0.0, 1.2);
        let want_y = (b + s + l + r) * 0.25;
        let want_p = (b - s) / 24.0 * 1.9 + 0.012 * (t * 1.05).sin() * (0.5 + fast) + 0.018 * fast;
        // roll grows to the left. The wind presses her over to its far side, a turn throws her outward
        let heel = side * 0.115 * self.sails * self.gust * (1.0 - 0.6 * held) - self.spin * 0.50 * fast;
        let want_r = (r - l) / 10.0 * 0.8 + heel + 0.016 * (t * 0.77 + 0.6).sin();
        let n = (dt / 0.02).ceil().max(1.0);
        let d = dt / n;
        for _ in 0..n as i32 {
            self.vy += ((want_y - self.y) * 5.0 - self.vy * 3.2) * d; self.y += self.vy * d;
            self.vp += ((want_p - self.pitch) * 3.2 - self.vp * 2.0) * d; self.pitch += self.vp * d;
            self.vr += ((want_r - self.roll) * 2.2 - self.vr * 1.5) * d; self.roll += self.vr * d;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Bay(f32);
    impl Sea for Bay {
        fn bed(&self, x: f32, _: f32) -> f32 { if self.0 > 0.0 { (x - self.0) * 0.2 - 8.0 } else { -40.0 } }
        fn swell(&self, x: f32, z: f32) -> f32 { 0.45 * (x * 0.045).sin() + 0.35 * (z * 0.07).sin() }
        fn shove(&self, _: f32, _: f32, _: f32) -> Option<[f32; 2]> { None }
    }
    fn run(d: &mut Drive, sea: &Bay, o: Orders, secs: f32) { for _ in 0..(secs * 60.0) as i32 { d.step(sea, o, 1.0 / 60.0); } }
    fn full(yaw: f32, sea: &Bay) -> Drive { let mut d = Drive::new(0.0, 0.0, yaw); d.anchored = false; d.drop = 0.0; d.sails = 1.0; d.step(sea, Orders::default(), 0.01); d }
    #[test]
    fn sails_turns_and_stops() {
        let sea = Bay(0.0);
        let mut d = Drive::new(0.0, 0.0, 0.95);
        run(&mut d, &sea, Orders { sails: 1.0, ..Default::default() }, 10.0);
        assert!(d.speed < 0.2, "held by the anchor: {}", d.speed);
        d.anchored = false;
        run(&mut d, &sea, Orders::default(), 45.0);
        assert!(d.speed > 9.0 && d.speed < 18.0, "speed {}", d.speed);
        // wheel to the right turns her to the right: heading falls
        let y = d.yaw;
        run(&mut d, &sea, Orders { wheel: 1.0, ..Default::default() }, 8.0);
        assert!(wrap(d.yaw - y) < -0.4, "turned {}", wrap(d.yaw - y));
        assert!(d.roll.abs() < 0.35 && d.pitch.abs() < 0.2 && d.y.abs() < 1.2, "{d:?}");
        // the hull slides to the outside of the turn, which is left
        assert!(d.sway < -0.3, "sway {}", d.sway);
        d.anchored = true;
        run(&mut d, &sea, Orders::default(), 9.0);
        assert!(d.speed < 0.6, "anchor holds: {}", d.speed);
    }
    #[test]
    fn holding_the_key_never_flips_the_side() {
        let mut d = full(0.0, &Bay(0.0));
        d.speed = 9.0;
        for _ in 0..60 * 6 { d.step(&Bay(0.0), Orders { course: 1.0, ..Default::default() }, 1.0 / 60.0); assert!(wrap(d.course - d.yaw) < 0.01, "{d:?}"); }
    }
    #[test]
    fn needs_way_to_steer() {
        let mut d = Drive::new(0.0, 0.0, 0.9);
        (d.anchored, d.drop) = (false, 0.0);
        run(&mut d, &Bay(0.0), Orders { wheel: 1.0, ..Default::default() }, 20.0);
        assert!(wrap(d.yaw - 0.9).abs() < 0.03 && d.speed.abs() < 0.1, "turned on the spot: {d:?}");
    }
    #[test]
    fn heels_away_from_the_wind() {
        let sea = Bay(0.0);
        for s in [-1.0f32, 1.0] {
            let mut d = full(0.95 - s * PI * 0.5, &sea);
            let mut sum = 0.0;
            for _ in 0..3600 { d.step(&sea, Orders::default(), 1.0 / 60.0); sum += d.roll / 3600.0; }
            // wind toward the left (s = 1) leans her to the left, which is positive, and yards turn left with it
            assert!(sum * s > 0.03 && d.brace * s > 0.3, "side {s}: roll {sum}, yards {}", d.brace);
            assert!(d.sway * s < 0.0, "drifts to windward");
        }
    }
    /// Any course from any heading: she gets there by herself and stays, whatever the wind does.
    #[test]
    fn the_crew_reaches_and_holds_any_course() {
        let sea = Bay(0.0);
        let mut bad = vec![];
        for i in 0..12 { for j in 0..12 { for speed in [0.0f32, 9.0] {
            let mut d = full(i as f32 * TAU / 12.0, &sea);
            d.speed = speed;
            let c = j as f32 * TAU / 12.0;
            d.order(c);
            let (mut done, mut worst, mut most) = (-1.0, 0.0f32, 0.0f32);
            let mut mark = (0.0, 0.0);
            for k in 0..60 * 300 {
                d.step(&sea, Orders::default(), 1.0 / 60.0);
                let t = k as f32 / 60.0;
                most = most.max(d.spin.abs());
                if k == 60 * 100 { mark = (d.x, d.z); }
                if d.beat != 0.0 || d.way != 0.0 { continue; }
                let e = wrap(d.yaw - c).abs();
                if done < 0.0 && e < 0.08 { done = t; }
                if done >= 0.0 && t > done + 15.0 && t > 100.0 { worst = worst.max(e); }
            }
            // made good along the ordered course in the last 200 s, zigzag included
            let made = (-(d.x - mark.0) * c.sin() - (d.z - mark.1) * c.cos()) / 200.0;
            println!("rumo {:4.0} de {:4.0} a {speed}: {:5.0} s, desvio {:4.1}, rende {made:4.1} m/s, giro {:4.1}/s", c.to_degrees(), (i as f32 * 30.0), done, worst.to_degrees(), most.to_degrees());
            if made < 1.4 || worst > 0.14 || most > 0.26 { bad.push((i, j, speed, done, worst, made, most)); }
        } } }
        assert!(bad.is_empty(), "{} {bad:.2?}", bad.len());
    }
    #[test]
    fn never_climbs_a_beach() {
        let sea = Bay(100.0);
        // straight at the shore, which rises toward +x
        let mut d = Drive::new(0.0, 0.0, -PI * 0.5);
        d.anchored = false;
        let mut deepest = f32::MIN;
        for _ in 0..60 * 120 { d.step(&sea, Orders { sails: 1.0, ..Default::default() }, 1.0 / 60.0); deepest = deepest.max(sea.bed(d.x, d.z)); }
        assert!(deepest < -1.5, "ran up to {deepest}");
        assert!(d.x.is_finite() && d.speed < 6.0, "{d:?}");
    }
}
