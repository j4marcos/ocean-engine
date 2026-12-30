//! Stone footings under houses that stand by a drop: a terrace wider than the house, battered walls down to the rock
//! and buttresses along the open sides.
use crate::mesh::*;
use crate::noise::*;
use crate::reg_cidade::{castle_stone, f4, stone_box};
use crate::town::{Plot, DIM};
use crate::walk::Bx;
use crate::world::World;

pub struct Base { pub at: V3, pub yaw: f32, half: [f32; 2], out: [f32; 4], down: [f32; 4] }
/// sides: +X, -X, +Z, -Z
const SIDE: [[f32; 2]; 4] = [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]];
const DEEP: f32 = 26.0;

pub fn all(w: &World) -> Vec<Base> { w.plots.iter().filter_map(|p| of(w, p)).collect() }
fn of(w: &World, p: &Plot) -> Option<Base> {
    let (a, b) = (DIM[p.kind as usize].0 * 0.5 + 0.15, DIM[p.kind as usize].1 * 0.5 + 0.15);
    let x = Xf::yaw(p.p, p.yaw, [1.; 3]);
    let (mut out, mut down) = ([0.0f32; 4], [0.0f32; 4]);
    for (k, s) in SIDE.iter().enumerate() {
        let (h, l) = if k < 2 { (a, b) } else { (b, a) };
        let probe = |d: f32, t: f32| { let q = x.p([s[0] * (h + d) + s[1] * t * l, 0., s[1] * (h + d) + s[0] * t * l]); p.p[1] - w.height(q[0], q[2]) };
        let far = [3.0f32, 6.0, 9.0].iter().flat_map(|d| [-0.8f32, 0.0, 0.8].map(|t| probe(*d, t))).fold(0.0f32, f32::max);
        if far < 3.4 { continue; }
        // room for the terrace: not into the neighbour
        let room = |d: f32| [-1.0f32, 0.0, 1.0].iter().all(|t| { let q = x.p([s[0] * (h + d) + s[1] * t * l, 0., s[1] * (h + d) + s[0] * t * l]); !w.plots.iter().any(|o| !std::ptr::eq(o, p) && (o.p[0] - q[0]).abs() < 12.0 && (o.p[2] - q[2]).abs() < 12.0 && crate::town::covers(o, q[0], q[2], 0.5)) && crate::canais::near(q[0], q[2]).0 > 4.2 });
        if !room(1.2) { continue; }
        out[k] = if room(2.6) && far > 4.0 { 2.0 } else { 1.0 };
        let near = [-1.0f32, 0.0, 1.0].iter().flat_map(|t| [out[k], out[k] + 1.6].map(|d| probe(d, *t))).fold(0.0f32, f32::max);
        down[k] = (near + 2.5).clamp(3.0, DEEP);
    }
    if out.iter().all(|v| *v == 0.0) { return None; }
    Some(Base { at: p.p, yaw: p.yaw, half: [a, b], out, down })
}
impl Base {
    fn span(&self) -> [f32; 4] { [-self.half[0] - self.out[1], self.half[0] + self.out[0], -self.half[1] - self.out[3], self.half[1] + self.out[2]] }
    fn deep(&self) -> f32 { self.down.iter().copied().fold(0.0, f32::max) }
    pub fn drop(&self) -> f32 { self.deep() }
    pub fn solid(&self) -> Vec<Bx> { let s = self.span(); vec![Bx::span([s[0], -self.deep(), s[2]], [s[1], 0.02, s[3]])] }
    pub fn model(&self, seed: i32) -> Mesh {
        let mut m = Mesh::default();
        let c = mul(castle_stone(), 0.92 + 0.10 * hashf(seed, 1, 471));
        let [x0, x1, z0, z1] = self.span();
        let y = -self.deep();
        let bat = -y * 0.07;
        let g = |k: usize| if self.out[k] > 0.0 { bat } else { 0.0 };
        let (bx0, bx1, bz0, bz1) = (x0 - g(1), x1 + g(0), z0 - g(3), z1 + g(2));
        m.mat = STONES;
        let t = -0.28;
        let lo = mul(c, 0.72);
        f4(&mut m, [[bx1, y, bz0], [bx1, y, bz1], [x1, t, z1], [x1, t, z0]], [1., 0.07, 0.], [lo, lo, c, c]);
        f4(&mut m, [[bx0, y, bz0], [bx0, y, bz1], [x0, t, z1], [x0, t, z0]], [-1., 0.07, 0.], [lo, lo, c, c]);
        f4(&mut m, [[bx0, y, bz1], [bx1, y, bz1], [x1, t, z1], [x0, t, z1]], [0., 0.07, 1.], [lo, lo, c, c]);
        f4(&mut m, [[bx0, y, bz0], [bx1, y, bz0], [x1, t, z0], [x0, t, z0]], [0., 0.07, -1.], [lo, lo, c, c]);
        // the paved top with its projecting course
        m.mat = ROCK;
        stone_box(&mut m, [(x0 + x1) * 0.5, t, (z0 + z1) * 0.5], 0.0, [x1 - x0 + 0.36, 0.30, z1 - z0 + 0.36], mul(c, 1.05));
        // buttresses on the open sides
        for (k, s) in SIDE.iter().enumerate() {
            if self.out[k] == 0.0 || self.down[k] < 4.0 { continue; }
            let (l0, l1, face) = match k { 0 => (z0, z1, x1), 1 => (z0, z1, -x0), 2 => (x0, x1, z1), _ => (x0, x1, -z0) };
            let n = (((l1 - l0) / 4.2).round() as i32).max(1);
            for i in 0..=n {
                let u = mix(l0 + 0.5, l1 - 0.5, i as f32 / n as f32);
                let d = self.down[k].min(-y);
                for (part, thick, wide) in [(0.80f32, 0.55f32, 1.0f32), (0.45, 1.15 + d * 0.03, 1.25)] {
                    let q = face + thick * 0.5 - 0.1;
                    let (px, pz) = if k < 2 { (s[0] * q, u) } else { (u, s[1] * q) };
                    let size = if k < 2 { [thick + 0.2, 0., wide] } else { [wide, 0., thick + 0.2] };
                    m.mat = STONES;
                    stone_box(&mut m, [px, -d - 1.0, pz], 0.0, [size[0], d * part + 1.0, size[2]], c);
                    m.mat = ROCK;
                    stone_box(&mut m, [px, -d + d * part, pz], 0.0, [size[0] + 0.16, 0.2, size[2] + 0.16], mul(c, 1.08));
                }
            }
        }
        m
    }
}
