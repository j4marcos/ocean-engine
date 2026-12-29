//! What the wizard stirs: a small field that follows him. Grass, leaves and ferns read the push (a damped
//! spring, so they swing back). The wake on water is a separate trail of points, drawn by the shaders.
pub const N: usize = 128;
pub const CELL: f32 = 0.5;
pub const SIDE: f32 = N as f32 * CELL;

#[derive(Clone, Copy, Default)]
struct Cell { p: [f32; 2], v: [f32; 2] }

pub struct Wake { cells: Vec<Cell>, at: (i32, i32), left: f32, live: f32, pub px: Vec<u8> }

/// What touches the field this frame: feet or broom at `at`, moving at `vel`. `splash` 0..1 on water.
pub struct Touch { pub at: [f32; 2], pub vel: [f32; 2], pub reach: f32, pub force: f32, pub splash: f32 }

fn half(v: f32) -> u16 {
    let b = v.to_bits();
    let (s, e, m) = ((b >> 16) as u16 & 0x8000, ((b >> 23) & 255) as i32 - 112, (b >> 13) as u16 & 0x3ff);
    if e <= 0 { s } else { s | ((e.min(30) as u16) << 10) | m }
}

impl Wake {
    pub fn new() -> Wake { Wake { cells: vec![Cell::default(); N * N], at: (0, 0), left: 0.0, live: 1.0, px: vec![0; N * N * 8] } }
    pub fn centre(&self) -> [f32; 2] { [(self.at.0 as f32 + 0.5) * CELL, (self.at.1 as f32 + 0.5) * CELL] }
    fn follow(&mut self, x: f32, z: f32) {
        let to = ((x / CELL).floor() as i32, (z / CELL).floor() as i32);
        let (dx, dz) = (to.0 - self.at.0, to.1 - self.at.1);
        // small steps are free: the field only shifts when he nears its edge
        if dx.abs() < 14 && dz.abs() < 14 { return; }
        let n = N as i32;
        let old = std::mem::take(&mut self.cells);
        self.cells = (0..n * n).map(|k| {
            let (i, j) = (k % n + dx, k / n + dz);
            if i < 0 || j < 0 || i >= n || j >= n { Cell::default() } else { old[(j * n + i) as usize] }
        }).collect();
        self.at = to;
    }
    /// Returns true when the picture changed and must be uploaded.
    pub fn step(&mut self, t: &Touch, dt: f32) -> bool {
        self.follow(t.at[0], t.at[1]);
        if t.force > 0.0 { self.live = 6.0; }
        if self.live <= 0.0 { return false; }
        self.live -= dt;
        let n = N as i32;
        let c = self.centre();
        let (cx, cz) = ((t.at[0] - c[0]) / CELL + n as f32 * 0.5, (t.at[1] - c[1]) / CELL + n as f32 * 0.5);
        let sp = t.vel[0].hypot(t.vel[1]);
        let r = (t.reach / CELL).ceil() as i32 + 1;
        for j in (cz as i32 - r).max(1)..(cz as i32 + r + 1).min(n - 1) { for i in (cx as i32 - r).max(1)..(cx as i32 + r + 1).min(n - 1) {
            let (dx, dz) = ((i as f32 + 0.5 - cx) * CELL, (j as f32 + 0.5 - cz) * CELL);
            let d = dx.hypot(dz);
            let k = (1.0 - d / t.reach).max(0.0);
            if k <= 0.0 { continue; }
            let q = &mut self.cells[(j * n + i) as usize];
            // away from the body, and dragged along with it
            let along = (sp * 0.05).min(0.5);
            let to = [(dx / d.max(0.1) + t.vel[0] / sp.max(0.1) * along) * k.sqrt() * t.force, (dz / d.max(0.1) + t.vel[1] / sp.max(0.1) * along) * k.sqrt() * t.force];
            let e = (14.0 * dt).min(1.0) * (t.force * 2.0).min(1.0);
            for a in 0..2 { q.p[a] += (to[a] - q.p[a]) * e; }
        } }
        const H: f32 = 1.0 / 60.0;
        self.left = (self.left + dt).min(H * 3.0);
        while self.left >= H {
            self.left -= H;
            for q in &mut self.cells { for a in 0..2 { q.v[a] += (-q.p[a] * 60.0 - q.v[a] * 5.5) * H; q.p[a] += q.v[a] * H; } }
        }
        for (k, q) in self.cells.iter().enumerate() {
            for (a, v) in [q.p[0], q.p[1], 0.0, 0.0].into_iter().enumerate() { self.px[k * 8 + a * 2..k * 8 + a * 2 + 2].copy_from_slice(&half(v.clamp(-4.0, 4.0)).to_le_bytes()); }
        }
        true
    }
}

/// Points left on the water, as (x, z, time, strength). The newest one follows him until it is far enough
/// from the last to be set down.
pub const TRAIL: usize = 40;
pub struct Trail { pub at: [[f32; 4]; TRAIL], pub head: usize, live: f32 }
impl Trail {
    pub fn new() -> Trail { Trail { at: [[0.0, 0.0, -99.0, 0.0]; TRAIL], head: 0, live: 0.0 } }
    /// Returns true while there is something to draw.
    pub fn step(&mut self, t: &Touch, now: f32, dt: f32) -> bool {
        self.live -= dt;
        if t.splash > 0.01 {
            let sp = t.vel[0].hypot(t.vel[1]);
            let far = |q: [f32; 4]| (q[0] - t.at[0]).hypot(q[1] - t.at[1]);
            let gap = (sp * 0.13).max(0.7);
            let last = self.at[self.head];
            if self.live <= 4.9 || far(last) > gap * 3.0 + 2.0 || now - last[2] > 0.5 {
                // touches down here: a point without strength keeps this trail apart from the one before
                self.head = (self.head + 1) % TRAIL;
                self.at[self.head] = [t.at[0], t.at[1], now, 0.0];
                self.head = (self.head + 1) % TRAIL;
            } else if far(self.at[(self.head + TRAIL - 1) % TRAIL]) > gap { self.head = (self.head + 1) % TRAIL; }
            self.at[self.head] = [t.at[0], t.at[1], now, t.splash];
            self.live = 5.0;
        }
        self.live > 0.0
    }
    /// xz bounds, grown by the reach of the arms
    pub fn bounds(&self, now: f32) -> [f32; 4] {
        self.at.iter().filter(|q| now - q[2] < 5.5).fold([1e9, 1e9, -1e9, -1e9], |b, q| [b[0].min(q[0] - 8.0), b[1].min(q[1] - 8.0), b[2].max(q[0] + 8.0), b[3].max(q[1] + 8.0)])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stirs_and_settles() {
        let mut w = Wake::new();
        for k in 0..240 { w.step(&Touch { at: [k as f32 * 0.02, 0.0], vel: [2.4, 0.0], reach: 1.1, force: 1.0, splash: 1.0 }, 1.0 / 120.0); }
        let peak = |w: &Wake| w.cells.iter().map(|c| c.p[0].abs().max(c.p[1].abs())).fold(0.0, f32::max);
        let a = peak(&w);
        assert!(a > 0.2 && a < 3.0, "peak {a}");
        for _ in 0..700 { w.step(&Touch { at: [4.8, 0.0], vel: [0.0; 2], reach: 1.1, force: 0.0, splash: 0.0 }, 1.0 / 120.0); }
        assert!(peak(&w) < 0.05, "left {}", peak(&w));
        assert_eq!(half(1.0), 0x3c00);
        assert_eq!(half(-0.5), 0xb800);
    }
}
