//! What the hills hide. A fan of rays walks the heightmap once per frame and keeps, for every direction and
//! distance, the steepest ground met so far; anything whose top stays under that line cannot be seen.
use crate::world::World;
use std::f32::consts::TAU;

const FAN: usize = 512;
const RINGS: usize = 64;
/// First ring and growth from one to the next: 64 rings reach 11 km.
const FIRST: f32 = 24.0;
const GROW: f32 = 1.102;
/// Metres by which the ground must win: covers sampling gaps and the few frames until the next look.
const MARGIN: f32 = 5.0;

pub struct Horizon { eye: [f32; 3], slope: Vec<f32>, ring: [f32; RINGS], turn: usize, pub off: bool }

impl Horizon {
    pub fn new() -> Self {
        let mut ring = [0.0; RINGS];
        for (k, r) in ring.iter_mut().enumerate() { *r = FIRST * GROW.powi(k as i32); }
        Self { eye: [0.0; 3], slope: vec![f32::NEG_INFINITY; FAN * RINGS], ring, turn: 0, off: false }
    }
    /// Looks around from `eye`, over the directions within `half` radians of `yaw` (atan2(z, x)): a third of the
    /// rays per call, all of them after a jump.
    pub fn look(&mut self, w: &World, eye: [f32; 3], yaw: f32, half: f32) {
        let jump = crate::mesh::sub(eye, self.eye).iter().any(|d| d.abs() > 6.0);
        self.eye = eye;
        self.turn = (self.turn + 1) % 3;
        for a in 0..FAN {
            let row = &mut self.slope[a * RINGS..(a + 1) * RINGS];
            let t = a as f32 / FAN as f32 * TAU;
            let off = (t - yaw + TAU * 1.5).rem_euclid(TAU) - TAU * 0.5;
            if off.abs() > half { row.fill(f32::NEG_INFINITY); continue; }
            if !jump && a % 3 != self.turn { continue; }
            let (s, c) = t.sin_cos();
            let mut m = f32::NEG_INFINITY;
            for (k, v) in row.iter_mut().enumerate() {
                let r = self.ring[k];
                m = m.max((w.height(eye[0] + c * r, eye[2] + s * r).max(0.0) - MARGIN - eye[1]) / r);
                *v = m;
            }
        }
    }
    /// Is an upright cylinder (centre, radius, top) certainly behind the ground?
    pub fn hides(&self, x: f32, z: f32, radius: f32, top: f32) -> bool {
        if self.off { return false; }
        let (dx, dz) = (x - self.eye[0], z - self.eye[2]);
        let d = dx.hypot(dz);
        let near = d - radius;
        if near < 60.0 { return false; }
        // last ring wholly in front of it
        let k = ((near / FIRST).ln() / GROW.ln()).floor() as usize;
        let k = k.min(RINGS - 1);
        let up = top - self.eye[1];
        let need = up / if up > 0.0 { near } else { d + radius };
        let mid = dz.atan2(dx) / TAU * FAN as f32;
        let side = (radius / d).min(1.0).asin() / TAU * FAN as f32;
        let (a, b) = ((mid - side).floor() as i32, (mid + side).ceil() as i32);
        (a..=b).all(|q| self.slope[q.rem_euclid(FAN as i32) as usize * RINGS + k] > need)
    }
}

/// The camera as culling needs it. `slack` lets one selection serve until the camera has moved or turned a bit.
#[derive(Clone)]
pub struct View { pub planes: Vec<([f32; 3], f32)>, pub eye: [f32; 3], pub fwd: [f32; 3], pub right: [f32; 3] }
/// How far the camera may go before a selection made with `sees` is stale: metres, and radians.
const DRIFT: f32 = 2.5;
const TURN: f32 = 0.06;
impl View {
    pub fn stale(&self, o: &View) -> bool {
        let gap = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        gap(self.eye, o.eye) > DRIFT || gap(self.fwd, o.fwd) + gap(self.right, o.right) * 0.5 > TURN
    }
    pub fn sees(&self, p: [f32; 3], r: f32) -> bool {
        let d = { let q = crate::mesh::sub(p, self.eye); crate::mesh::dot(q, q).sqrt() };
        let r = r + DRIFT + d * TURN * 1.5;
        self.planes.iter().all(|(n, k)| crate::mesh::dot(*n, p) - k < r)
    }
}

#[cfg(test)]
mod tests {
    /// Nothing the horizon hides may be reachable by a straight line of sight.
    #[test]
    fn hides_only_what_ground_covers() {
        let w = crate::world::test_world();
        let mut h = super::Horizon::new();
        let mut hidden = 0;
        for (ex, ez, up) in [(-920.0f32, -1945.0f32, 6.0f32), (-1240.0, 1545.0, 12.0), (620.0, 520.0, 5.0), (2200.0, 1690.0, 9.0), (1080.0, -2300.0, 110.0)] {
            let eye = [ex, w.height(ex, ez).max(0.0) + up, ez];
            h.look(w, eye, 0.0, 7.0);
            for j in -14..14 { for i in -14..14 {
                let (x, z) = (i as f32 * 256.0 + 128.0, j as f32 * 256.0 + 128.0);
                let top = (0..25).map(|k| w.height(x - 128.0 + (k % 5) as f32 * 64.0, z - 128.0 + (k / 5) as f32 * 64.0)).fold(0.0f32, f32::max) + 20.0;
                if !h.hides(x, z, 182.0, top) { continue; }
                hidden += 1;
                for k in 0..81 {
                    let (px, pz) = (x - 128.0 + (k % 9) as f32 * 32.0, z - 128.0 + (k / 9) as f32 * 32.0);
                    let py = top;
                    let n = ((px - ex).hypot(pz - ez) / 4.0) as i32;
                    let open = (1..n).all(|s| { let t = s as f32 / n as f32; w.height(ex + (px - ex) * t, ez + (pz - ez) * t) < eye[1] + (py - eye[1]) * t });
                    assert!(!open, "{x} {z} seen from {eye:?}");
                }
            } }
        }
        assert!(hidden > 200, "only {hidden} hidden");
    }
}
