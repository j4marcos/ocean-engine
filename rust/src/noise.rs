//! Deterministic noise used by every generator. No engine types here.

#[inline]
pub fn hash(x: i32, y: i32, s: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA77) ^ s.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}
#[inline]
pub fn hashf(x: i32, y: i32, s: u32) -> f32 {
    (hash(x, y, s) >> 8) as f32 / 16_777_216.0
}

/// Small xorshift RNG.
#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn new(seed: u32) -> Self {
        Rng(hash(seed as i32, 77, 1234) | 1)
    }
    pub fn u(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    pub fn f(&mut self) -> f32 {
        (self.u() >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    /// Uniform in -1..1
    pub fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Gradient noise, about -1..1. `period` > 0 makes it tile.
pub fn grad(x: f32, y: f32, seed: u32, period: i32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (xi, yi) = (xi as i32, yi as i32);
    let g = |ix: i32, iy: i32, dx: f32, dy: f32| {
        let (ix, iy) = if period > 0 { (ix.rem_euclid(period), iy.rem_euclid(period)) } else { (ix, iy) };
        let a = hashf(ix, iy, seed) * std::f32::consts::TAU;
        a.cos() * dx + a.sin() * dy
    };
    let q = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    let (u, v) = (q(fx), q(fy));
    let a = mix(g(xi, yi, fx, fy), g(xi + 1, yi, fx - 1.0, fy), u);
    let b = mix(g(xi, yi + 1, fx, fy - 1.0), g(xi + 1, yi + 1, fx - 1.0, fy - 1.0), u);
    mix(a, b, v) * 1.5
}

pub fn fbm(x: f32, y: f32, oct: u32, seed: u32) -> f32 {
    let (mut a, mut f, mut s) = (0.5, 1.0, 0.0);
    for o in 0..oct {
        s += a * grad(x * f, y * f, seed + o, 0);
        a *= 0.5;
        f *= 2.03;
    }
    s
}
pub fn fbm_tile(x: f32, y: f32, oct: u32, seed: u32, period: i32) -> f32 {
    let (mut a, mut p, mut s) = (0.5, 1, 0.0);
    for o in 0..oct {
        s += a * grad(x * p as f32, y * p as f32, seed + o, period * p);
        a *= 0.5;
        p *= 2;
    }
    s
}
/// Ridged multifractal, about 0..1, sharp crests.
pub fn ridged(x: f32, y: f32, oct: u32, seed: u32) -> f32 {
    let (mut a, mut f, mut s, mut w) = (0.5, 1.0, 0.0, 1.0);
    for o in 0..oct {
        let n = 1.0 - grad(x * f, y * f, seed + o, 0).abs();
        let n = n * n * w;
        w = (n * 1.6).clamp(0.0, 1.0);
        s += n * a;
        a *= 0.5;
        f *= 2.07;
    }
    s
}
/// Tiling worley: (nearest distance, second nearest, id of nearest)
pub fn worley(x: f32, y: f32, seed: u32, period: i32) -> (f32, f32, f32) {
    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
    let (mut d1, mut d2, mut id) = (9.0f32, 9.0f32, 0.0);
    for j in -1..=1 {
        for i in -1..=1 {
            let (cx, cy) = (xi + i, yi + j);
            let (hx, hy) = if period > 0 { (cx.rem_euclid(period), cy.rem_euclid(period)) } else { (cx, cy) };
            let px = cx as f32 + 0.1 + 0.8 * hashf(hx, hy, seed);
            let py = cy as f32 + 0.1 + 0.8 * hashf(hx, hy, seed + 9);
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            if d < d1 {
                d2 = d1;
                d1 = d;
                id = hashf(hx, hy, seed + 17);
            } else if d < d2 {
                d2 = d;
            }
        }
    }
    (d1, d2, id)
}

/// Streaky variant for noise.A: x tiles at 3, y at 24.
pub fn fbm_tile2(x: f32, y: f32, oct: u32, seed: u32) -> f32 {
    // blend across the x wrap; cheaper than separate periods in grad()
    let t = smooth(2.4, 3.0, x);
    mix(fbm_tile(x, y, oct, seed, 24), fbm_tile(x - 3.0, y, oct, seed, 24), t)
}
