//! Plain mesh builder: positions, normals, uv, uv2, vertex colour.
use crate::noise::*;
use std::f32::consts::{PI, TAU};

pub type V3 = [f32; 3];
pub fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn mul(a: V3, s: f32) -> V3 { [a[0] * s, a[1] * s, a[2] * s] }
pub fn dot(a: V3, b: V3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cross(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn norm(a: V3) -> V3 {
    let l = dot(a, a).sqrt();
    if l < 1e-9 { [0.0, 1.0, 0.0] } else { mul(a, 1.0 / l) }
}
pub fn lerp(a: V3, b: V3, t: f32) -> V3 { add(mul(a, 1.0 - t), mul(b, t)) }

/// Row-major 3x4 transform.
#[derive(Clone, Copy)]
pub struct Xf { pub x: V3, pub y: V3, pub z: V3, pub o: V3 }
impl Xf {
    pub fn at(o: V3) -> Xf { Xf { x: [1., 0., 0.], y: [0., 1., 0.], z: [0., 0., 1.], o } }
    /// yaw about Y, non-uniform scale
    pub fn yaw(o: V3, a: f32, s: V3) -> Xf {
        let (sn, c) = a.sin_cos();
        Xf { x: [c * s[0], 0., -sn * s[0]], y: [0., s[1], 0.], z: [sn * s[2], 0., c * s[2]], o }
    }
    /// Y axis along `d`
    pub fn along(o: V3, d: V3, s: V3) -> Xf {
        let y = norm(d);
        let r = if y[1].abs() > 0.95 { [1., 0., 0.] } else { [0., 1., 0.] };
        let x = norm(cross(r, y));
        let z = cross(x, y);
        Xf { x: mul(x, s[0]), y: mul(y, s[1]), z: mul(z, s[2]), o }
    }
    pub fn scaled(self, s: f32) -> Xf { Xf { x: mul(self.x, s), y: mul(self.y, s), z: mul(self.z, s), o: self.o } }
    pub fn p(&self, v: V3) -> V3 { add(self.o, self.d(v)) }
    pub fn d(&self, v: V3) -> V3 { add(add(mul(self.x, v[0]), mul(self.y, v[1])), mul(self.z, v[2])) }
    pub fn n(&self, v: V3) -> V3 {
        let f = |a: V3| mul(a, 1.0 / dot(a, a).max(1e-9));
        norm(add(add(mul(f(self.x), v[0]), mul(f(self.y), v[1])), mul(f(self.z), v[2])))
    }
}

#[derive(Default, Clone)]
pub struct Mesh {
    pub pos: Vec<V3>,
    pub nrm: Vec<V3>,
    pub uv: Vec<[f32; 2]>,
    /// x = glow at night, y = cloth / sway weight
    pub uv2: Vec<[f32; 2]>,
    pub col: Vec<[f32; 4]>,
    pub idx: Vec<u32>,
    /// card centres, leaf meshes only: lets a card shrink in place
    pub ctr: Vec<V3>,
    /// painted surface given to new vertices, see `surface()` in prop.gdshader. Stored in colour alpha.
    pub mat: u8,
}
pub const PLAIN: u8 = 0;
pub const TILES: u8 = 1;
pub const PLANKS: u8 = 2;
pub const STONES: u8 = 3;
pub const PLASTER: u8 = 4;
pub const WEAVE: u8 = 5;
/// oriental carpet, laid around the mesh origin
pub const CARPET: u8 = 6;
/// stone carved with scrolls
pub const RELIEF: u8 = 7;
/// From here on the vertex uv says where on the painted layer a spot lies (see canvas.rs), in whole layers.
pub const CLAY: u8 = 8;
pub const SLATE: u8 = 9;
pub const STRAW: u8 = 10;
pub const BEAM: u8 = 11;
pub const BARK: u8 = 12;
pub const GLASS: u8 = 13;
pub const CLOTH: u8 = 14;
/// cards cut out by their paint: ivy, round leaves, blossoms, blades
pub const IVY: u8 = 15;
pub const SPRIG: u8 = 16;
pub const BLOOM: u8 = 17;
pub const BLADE: u8 = 18;
/// projected along the axes again
pub const ROCK: u8 = 19;
pub const BRICK: u8 = 20;
/// masonry that follows the uv, for round walls
pub const RUBBLE: u8 = 21;
/// carved stone, four strips along v: see `reg_magia::STRIPS`
pub const CARVED: u8 = 22;
/// Colour alpha that carries a surface number.
pub fn alpha(mat: u8) -> f32 { 1.0 - mat as f32 * 0.04 }
pub type C3 = [f32; 3];
/// sRGB hex to linear
pub fn hex(h: u32) -> C3 {
    let f = |v: u32| { let c = (v & 255) as f32 / 255.0; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } };
    [f(h >> 16), f(h >> 8), f(h)]
}

impl Mesh {
    pub fn v(&mut self, p: V3, n: V3, uv: [f32; 2], uv2: [f32; 2], c: C3) -> u32 {
        self.pos.push(p); self.nrm.push(n); self.uv.push(uv); self.uv2.push(uv2); self.col.push([c[0], c[1], c[2], alpha(self.mat)]);
        self.pos.len() as u32 - 1
    }
    pub fn add(&mut self, m: &Mesh, x: Xf) {
        let b = self.pos.len() as u32;
        self.pos.extend(m.pos.iter().map(|p| x.p(*p)));
        self.nrm.extend(m.nrm.iter().map(|n| x.n(*n)));
        self.ctr.extend(m.ctr.iter().map(|p| x.p(*p)));
        self.uv.extend(&m.uv); self.uv2.extend(&m.uv2); self.col.extend(&m.col);
        self.idx.extend(m.idx.iter().map(|i| i + b));
    }
    /// Flat quad, a..d counter-clockwise seen from outside.
    pub fn quad(&mut self, a: V3, b: V3, c: V3, d: V3, col: C3, uv2: [f32; 2]) {
        let n = norm(cross(sub(b, a), sub(d, a)));
        let i = self.v(a, n, [0., 1.], uv2, col);
        self.v(b, n, [1., 1.], uv2, col); self.v(c, n, [1., 0.], uv2, col); self.v(d, n, [0., 0.], uv2, col);
        self.tri(i, i + 1, i + 2); self.tri(i, i + 2, i + 3);
    }
    /// Godot front faces are clockwise.
    pub fn tri(&mut self, a: u32, b: u32, c: u32) { self.idx.extend([a, c, b]); }
    pub fn tri_flat(&mut self, a: V3, b: V3, c: V3, col: C3) {
        let n = norm(cross(sub(b, a), sub(c, a)));
        let i = self.v(a, n, [0., 1.], [0., 0.], col);
        self.v(b, n, [1., 1.], [0., 0.], col); self.v(c, n, [0.5, 0.], [0., 0.], col);
        self.tri(i, i + 1, i + 2);
    }
    /// Axis box: base centre at c, full size s.
    pub fn cube(&mut self, c: V3, s: V3, col: C3) {
        let (x, z) = (s[0] * 0.5, s[2] * 0.5);
        let p = |sx: f32, y: f32, sz: f32| [c[0] + sx * x, c[1] + y * s[1], c[2] + sz * z];
        let g = [0., 0.];
        self.quad(p(-1., 0., 1.), p(1., 0., 1.), p(1., 1., 1.), p(-1., 1., 1.), col, g);
        self.quad(p(1., 0., -1.), p(-1., 0., -1.), p(-1., 1., -1.), p(1., 1., -1.), col, g);
        self.quad(p(1., 0., 1.), p(1., 0., -1.), p(1., 1., -1.), p(1., 1., 1.), col, g);
        self.quad(p(-1., 0., -1.), p(-1., 0., 1.), p(-1., 1., 1.), p(-1., 1., -1.), col, g);
        self.quad(p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.), col, g);
        self.quad(p(-1., 0., -1.), p(1., 0., -1.), p(1., 0., 1.), p(-1., 0., 1.), mul(col, 0.8), g);
    }
    /// Surface of revolution. profile: (radius, y, colour, cloth weight)
    pub fn lathe(&mut self, prof: &[(f32, f32, C3, f32)], seg: usize, wob: f32, seed: u32) {
        let b = self.pos.len() as u32;
        for (k, p) in prof.iter().enumerate() {
            let q0 = prof[k.saturating_sub(1)];
            let q1 = prof[(k + 1).min(prof.len() - 1)];
            let (dr, dy) = (q1.0 - q0.0, q1.1 - q0.1);
            for s in 0..=seg {
                let a = s as f32 / seg as f32 * TAU;
                let r = p.0 * (1.0 + wob * grad(a.cos() * 2.2 + 5.0, a.sin() * 2.2 + p.1 * 0.9, seed, 0));
                self.v([a.cos() * r, p.1, a.sin() * r], norm([a.cos() * dy, -dr, a.sin() * dy]), [s as f32 / seg as f32, k as f32 / prof.len() as f32], [0., p.3], p.2);
            }
        }
        let w = seg as u32 + 1;
        for k in 0..prof.len() as u32 - 1 {
            for s in 0..seg as u32 {
                let a = b + k * w + s;
                self.tri(a, a + w, a + 1);
                self.tri(a + 1, a + w, a + w + 1);
            }
        }
    }
    /// Tube along points with radii.
    /// The same shape for the distance: corners closer together than `cell` become one, and what that flattens goes.
    /// Lit windows stay, they are seen from across the sea.
    pub fn coarse(&self, cell: f32) -> Mesh {
        let key = |p: &V3| p.map(|v| (v / cell).round() as i32);
        let mut cells: std::collections::HashMap<[i32; 3], (V3, f32)> = Default::default();
        for p in &self.pos { let c = cells.entry(key(p)).or_insert(([0.; 3], 0.)); for a in 0..3 { c.0[a] += p[a]; } c.1 += 1.0; }
        let mut m = Mesh { mat: self.mat, ..Default::default() };
        let mut new = vec![u32::MAX; self.pos.len()];
        for t in self.idx.chunks_exact(3) {
            let t = [t[0] as usize, t[1] as usize, t[2] as usize];
            let lit = self.uv2[t[0]][0] > 0.0;
            let k = t.map(|i| key(&self.pos[i]));
            if !lit && (k[0] == k[1] || k[1] == k[2] || k[0] == k[2]) { continue; }
            for (q, i) in t.into_iter().enumerate() {
                if new[i] == u32::MAX {
                    new[i] = m.pos.len() as u32;
                    let c = cells[&k[q]];
                    m.pos.push(if lit { self.pos[i] } else { c.0.map(|v| v / c.1) });
                    m.nrm.push(self.nrm[i]); m.uv.push(self.uv[i]); m.uv2.push(self.uv2[i]); m.col.push(self.col[i]);
                }
                m.idx.push(new[i]);
            }
        }
        m
    }
    pub fn tube(&mut self, pts: &[(V3, f32)], seg: usize, col: C3, wob: f32, seed: u32) {
        let b = self.pos.len() as u32;
        let mut side = [1.0, 0.0, 0.1];
        for (k, (p, r)) in pts.iter().enumerate() {
            let d = norm(sub(pts[(k + 1).min(pts.len() - 1)].0, pts[k.saturating_sub(1)].0));
            let z = norm(cross(side, d));
            side = norm(cross(d, z));
            for s in 0..=seg {
                let a = (s % seg) as f32 / seg as f32 * TAU;
                let n = add(mul(side, a.cos()), mul(z, a.sin()));
                let r = r * (1.0 + wob * grad(a.cos() * 1.7 + 9.0, a.sin() * 1.7 + k as f32 * 0.45, seed, 0));
                self.v(add(*p, mul(n, r)), n, [s as f32 / seg as f32, k as f32], [0., 0.], col);
            }
        }
        let w = seg as u32 + 1;
        for k in 0..pts.len() as u32 - 1 {
            for s in 0..seg as u32 {
                let a = b + k * w + s;
                self.tri(a, a + w, a + 1);
                self.tri(a + 1, a + w, a + w + 1);
            }
        }
    }
    /// Lumpy sphere.
    pub fn blob(&mut self, c: V3, r: V3, seg: usize, col: C3, wob: f32, seed: u32) {
        let b = self.pos.len() as u32;
        let rows = seg / 2 + 1;
        for j in 0..=rows {
            let t = j as f32 / rows as f32 * PI;
            for i in 0..=seg {
                let a = (i % seg) as f32 / seg as f32 * TAU;
                let n = [t.sin() * a.cos(), t.cos(), t.sin() * a.sin()];
                let k = 1.0 + wob * (grad(n[0] * 2.0 + n[1] * 1.3 + 7.0, n[2] * 2.0 - n[1] + 3.0, seed, 0));
                self.v(add(c, [n[0] * r[0] * k, n[1] * r[1] * k, n[2] * r[2] * k]), norm([n[0] / r[0], n[1] / r[1], n[2] / r[2]]), [i as f32 / seg as f32, j as f32 / rows as f32], [0., 0.], col);
            }
        }
        let w = seg as u32 + 1;
        for j in 0..rows as u32 {
            for i in 0..seg as u32 {
                let a = b + j * w + i;
                self.tri(a, a + 1, a + w);
                self.tri(a + 1, a + w + 1, a + w);
            }
        }
    }
    /// Split vertices so every face is flat shaded.
    pub fn facet(&self) -> Mesh {
        let mut m = Mesh::default();
        for t in self.idx.chunks(3) {
            let (a, b, c) = (t[0] as usize, t[1] as usize, t[2] as usize);
            let n = norm(cross(sub(self.pos[c], self.pos[a]), sub(self.pos[b], self.pos[a])));
            for k in [a, b, c] {
                let cc = self.col[k];
                m.v(self.pos[k], n, self.uv[k], self.uv2[k], [cc[0], cc[1], cc[2]]);
                m.idx.push(m.pos.len() as u32 - 1);
            }
        }
        m
    }
    /// Leaf / cloud card centred at c, facing n. Every corner shares normal `ln`.
    pub fn card(&mut self, c: V3, n: V3, ln: V3, size: f32, roll: f32, col: C3, sway: f32) {
        let x = Xf::along([0.; 3], n, [1.; 3]);
        let (s, k) = roll.sin_cos();
        let u = mul(add(mul(x.x, k), mul(x.z, s)), size * 0.5);
        let v = mul(add(mul(x.x, -s), mul(x.z, k)), size * 0.5);
        let i = self.v(sub(sub(c, u), v), ln, [0., 1.], [0., sway], col);
        self.v(add(c, sub(u, v)), ln, [1., 1.], [0., sway], col);
        self.v(add(c, add(u, v)), ln, [1., 0.], [0., sway], col);
        self.v(add(c, sub(v, u)), ln, [0., 0.], [0., sway], col);
        self.tri(i, i + 1, i + 2); self.tri(i, i + 2, i + 3);
        self.ctr.extend([c; 4]);
    }
    /// Recomputes normals from the faces, shared by all vertices at one spot.
    pub fn resmooth(&mut self) {
        let key = |p: V3| [0, 1, 2].map(|k: usize| (p[k] * 2048.0).round() as i32);
        let mut sum: std::collections::HashMap<[i32; 3], V3> = Default::default();
        for t in self.idx.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k: usize| self.pos[t[k] as usize]);
            let n = cross(sub(c, a), sub(b, a));
            for p in [a, b, c] { let e = sum.entry(key(p)).or_default(); *e = add(*e, n); }
        }
        for k in 0..self.pos.len() { if let Some(n) = sum.get(&key(self.pos[k])) { self.nrm[k] = norm(*n); } }
    }
    pub fn with(&mut self, mat: u8) -> &mut Mesh { self.mat = mat; self }
}
