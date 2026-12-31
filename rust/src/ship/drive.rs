//! How the ship moves: wind on the sails, rudder, anchor, shallows and swell. Plain numbers, no engine types.
use crate::noise::{mix, smooth};
use std::f32::consts::{PI, TAU};

/// Metres per second with every sail well trimmed and the wind astern.
pub const TOP: f32 = 15.0;
const EDGE: f32 = 6000.0;
/// Water she needs under the waterline.
pub const DRAUGHT: f32 = 2.9;

/// What the helmsman asks for this frame, each -1..1.
#[derive(Default, Clone, Copy)]
pub struct Orders { pub wheel: f32, pub sails: f32, pub brace: f32 }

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
    pub speed: f32, pub spin: f32,
    /// wheel, sails set, yards: all stay where they are left
    pub helm: f32, pub sails: f32, pub brace: f32,
    pub anchored: bool,
    /// how far down the anchor is, 0..1
    pub drop: f32,
    pub y: f32, vy: f32,
    pub pitch: f32, vp: f32,
    pub roll: f32, vr: f32,
    /// heading the wind blows toward, and its strength around 1
    pub wind: f32, pub gust: f32,
    /// how well the yards take the wind, 0..1
    pub fit: f32,
    pub aground: f32,
    trimmed: f32,
    t: f32,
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
    pub fn new(x: f32, z: f32, yaw: f32) -> Drive { Drive { x, z, yaw, speed: 0.0, spin: 0.0, helm: 0.0, sails: 0.0, brace: 0.0, anchored: true, drop: 1.0, y: 0.0, vy: 0.0, pitch: 0.0, vp: 0.0, roll: 0.0, vr: 0.0, wind: 0.0, gust: 1.0, fit: 0.0, aground: 0.0, trimmed: 0.0, t: 0.0 } }
    pub fn time(&self) -> f32 { self.t }
    pub fn ahead(&self) -> [f32; 2] { [-self.yaw.sin(), -self.yaw.cos()] }
    /// Where the wind comes from, seen from the deck: 0 astern, PI ahead.
    pub fn slant(&self) -> f32 { wrap(self.wind - self.yaw) }
    /// Best angle for the yards: halfway to the wind, as far as the shrouds allow.
    pub fn best(&self) -> f32 { (self.slant() * 0.5).clamp(-0.72, 0.72) }

    /// Does the wind still get behind a sail? 1 up to a beam wind, 0 when it blows from ahead. `more` radians of grace.
    pub fn draw(&self, more: f32) -> f32 { 1.0 - smooth(1.75 + more, 2.45 + more, self.slant().abs()) }

    pub fn step(&mut self, sea: &impl Sea, o: Orders, dt: f32) {
        self.t += dt;
        let t = self.t;
        // the wind turns slowly over minutes
        self.wind = wrap(0.95 + 0.75 * (t / 97.0).sin() + 0.35 * (t / 41.0 + 1.0).sin());
        self.gust = 1.0 + 0.10 * (t * 0.31).sin() + 0.06 * (t * 0.83 + 2.0).sin();
        let ease = |r: f32| 1.0 - (-r * dt).exp();

        // wheel: a full turn takes time, and near the middle it comes to rest there
        self.helm = (self.helm + o.wheel * 0.75 * dt).clamp(-1.0, 1.0);
        if o.wheel.abs() < 0.05 && self.helm.abs() < 0.10 { self.helm *= 1.0 - ease(2.5); }
        self.sails = (self.sails + o.sails * 0.42 * dt).clamp(0.0, 1.0);
        // hands on deck follow the wind slowly by themselves; the captain is quicker
        if o.brace.abs() > 0.05 { self.brace = (self.brace + o.brace * 0.65 * dt).clamp(-0.72, 0.72); self.trimmed = 14.0; }
        self.trimmed = (self.trimmed - dt).max(0.0);
        if self.trimmed <= 0.0 { let d = self.best() - self.brace; self.brace += d.clamp(-0.07 * dt, 0.07 * dt); }
        self.fit = (1.0 - ((self.brace - self.best()) / 0.85).powi(2)).max(0.0);

        self.drop += (self.anchored as i32 as f32 - self.drop).clamp(-dt / 5.0, dt / 1.6);
        let held = smooth(0.75, 1.0, self.drop);

        // point of sail: best with the wind behind the beam, slow but never dead against it
        let a = self.slant().abs();
        let point = mix(1.0, 0.28, smooth(1.5, 2.9, a));
        let want = TOP * self.sails * (0.40 + 0.60 * self.fit) * point * self.gust * (1.0 - held);
        let rate = if held > 0.1 { 0.9 * held } else if want > self.speed { 0.16 } else { 0.10 };
        self.speed += (want - self.speed) * ease(rate);

        // rudder bites with speed; a dropped anchor swings her round
        let way = (self.speed / 5.0).clamp(0.0, 1.0);
        let turn = -self.helm * mix(0.05, 0.26, way) * mix(1.0, 0.75, smooth(8.0, 15.0, self.speed)) * (1.0 + 1.6 * held * way);
        let turn = if self.speed < 0.3 { turn * (1.0 - held) } else { turn };
        self.spin += (turn - self.spin) * ease(0.85);
        let was = (self.x, self.z, self.yaw);
        self.yaw = wrap(self.yaw + self.spin * dt);
        let f = self.ahead();
        let (x, z) = (self.x + f[0] * self.speed * dt, self.z + f[1] * self.speed * dt);

        // shallows and walls: felt at the bow, along the sides and at the stern
        let side = [-f[1], f[0]];
        let mut push = [0.0f32; 2];
        let mut hits = 0.0;
        for (l, w) in HULL {
            let p = [x + f[0] * l + side[0] * w, z + f[1] * l + side[1] * w];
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
            let nose = push[0] * side[0] + push[1] * side[1];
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
        if out > 0.0 { self.yaw = wrap(self.yaw + wrap(self.x.atan2(self.z) - self.yaw).clamp(-1.0, 1.0) * 0.45 * out * dt); }
        for q in [&mut self.x, &mut self.z] { *q = q.clamp(-EDGE - 100.0, EDGE + 100.0); }

        // rides the swell: mean height, slope along and across, each on a damped spring
        let h = |l: f32, w: f32| sea.swell(self.x + f[0] * l + side[0] * w, self.z + f[1] * l + side[1] * w);
        let (b, s, l, r) = (h(12.0, 0.0), h(-12.0, 0.0), h(0.0, -5.0), h(0.0, 5.0));
        let fast = (self.speed / TOP).min(1.2);
        let want_y = (b + s + l + r) * 0.25;
        let want_p = (b - s) / 24.0 * 1.9 + 0.012 * (t * 1.05).sin() * (0.5 + fast) + 0.018 * fast;
        let heel = -self.slant().sin() * 0.075 * self.sails * self.gust * (1.0 - 0.6 * held) - self.spin * 0.42 * fast;
        let want_r = (l - r) / 10.0 * 0.8 + heel + 0.016 * (t * 0.77 + 0.6).sin();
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
        assert!(wrap(d.yaw - y) < -0.5, "turned {}", wrap(d.yaw - y));
        assert!(d.roll.abs() < 0.35 && d.pitch.abs() < 0.2 && d.y.abs() < 1.2, "{d:?}");
        d.anchored = true;
        run(&mut d, &sea, Orders::default(), 9.0);
        assert!(d.speed < 0.4, "anchor holds: {}", d.speed);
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
