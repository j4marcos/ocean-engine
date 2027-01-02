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
    /// sprays of needles rather than of leaves, see `fingered`
    pub needles: bool,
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
/// a whole wall of a house in one picture, see facade.rs; two layers
pub const FACADE: u8 = 23;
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
    pub fn coarse(&self, cell: f32) -> Mesh { self.welded(cell, false) }
    /// The same for a figure: limbs (uv2.x) do not grow together, and no part of it is a window.
    pub fn lighter(&self, cell: f32) -> Mesh { self.welded(cell, true) }
    fn welded(&self, cell: f32, limbs: bool) -> Mesh {
        let key = |i: usize| (self.pos[i].map(|v| (v / cell).round() as i32), if limbs { (self.uv2[i][0] * 64.0) as i32 } else { 0 });
        let mut cells: std::collections::HashMap<([i32; 3], i32), (V3, f32)> = Default::default();
        for (i, p) in self.pos.iter().enumerate() { let c = cells.entry(key(i)).or_insert(([0.; 3], 0.)); for a in 0..3 { c.0[a] += p[a]; } c.1 += 1.0; }
        let mut m = Mesh { mat: self.mat, ..Default::default() };
        let mut new = vec![u32::MAX; self.pos.len()];
        for t in self.idx.chunks_exact(3) {
            let t = [t[0] as usize, t[1] as usize, t[2] as usize];
            // cloth of a figure has its place in uv (skin.gdshaderinc): hands off
            let lit = self.uv2[t[0]][0] > if limbs { 999.0 } else { 0.0 };
            let k = t.map(key);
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
    /// A house seen from a kilometre off: four walls, two gables, two slopes and its lit panes, in the colours of this one.
    pub fn hut(&self) -> Mesh {
        let kind = |i: usize| ((1.0 - self.col[i][3]) * 25.0).round() as u8;
        let mean = |want: &[u8]| { let (mut c, mut n) = ([0.0f32; 3], 0.0); for i in 0..self.pos.len() { if want.contains(&kind(i)) { for a in 0..3 { c[a] += self.col[i][a]; } n += 1.0; } } (n > 0.0).then(|| mul(c, 1.0 / n)) };
        if (0..self.pos.len()).any(|i| kind(i) >= FACADE) { return self.clone(); }
        const ROOFS: [u8; 4] = [TILES, CLAY, SLATE, STRAW];
        let roof: Vec<usize> = (0..self.pos.len()).filter(|i| ROOFS.contains(&kind(*i))).collect();
        let (Some(wall), false) = (mean(&[PLASTER]).or(mean(&[STONES])), roof.is_empty()) else { return self.clone() };
        let span = |a: usize, l: &mut dyn Iterator<Item = usize>| l.fold((1e9f32, -1e9f32), |(lo, hi), i| (lo.min(self.pos[i][a]), hi.max(self.pos[i][a])));
        let (x, z) = (span(0, &mut roof.iter().copied()), span(2, &mut roof.iter().copied()));
        let (eave, top) = span(1, &mut roof.iter().copied());
        let foot = span(1, &mut (0..self.pos.len())).0;
        // the ridge runs along the axis its slopes do not look to
        let (sx, sz) = self.idx.chunks(3).filter(|t| ROOFS.contains(&kind(t[0] as usize))).fold((0.0, 0.0), |(a, b), t| {
            let p = [0, 1, 2].map(|q| self.pos[t[q] as usize]);
            let n = cross(sub(p[1], p[0]), sub(p[2], p[0]));
            (a + n[0].abs(), b + n[2].abs())
        });
        let turned = sz > sx;
        let ((u0, u1), (w0, w1)) = if turned { (z, x) } else { (x, z) };
        let p = |u: f32, y: f32, w: f32| if turned { [w, y, -u] } else { [u, y, w] };
        let (u0, u1) = if turned { (-u1, -u0) } else { (u0, u1) };
        // eaves stand out over the walls
        let (i, o) = (0.94f32, 0.0f32);
        let (cu, cw, hu, hw) = ((u0 + u1) * 0.5, (w0 + w1) * 0.5, (u1 - u0) * 0.5, (w1 - w0) * 0.5);
        let (a, b, c, d) = (cu - hu * i, cu + hu * i, cw - hw * i, cw + hw * i);
        let mut m = Mesh { mat: PLASTER, ..Default::default() };
        let g = [0.0f32; 2];
        m.quad(p(a, foot, d), p(b, foot, d), p(b, eave + o, d), p(a, eave + o, d), wall, g);
        m.quad(p(b, foot, c), p(a, foot, c), p(a, eave + o, c), p(b, eave + o, c), wall, g);
        m.quad(p(b, foot, d), p(b, foot, c), p(b, eave + o, c), p(b, eave + o, d), wall, g);
        m.quad(p(a, foot, c), p(a, foot, d), p(a, eave + o, d), p(a, eave + o, c), wall, g);
        m.tri_flat(p(a, eave, d), p(b, eave, d), p(cu, top, d), wall);
        m.tri_flat(p(b, eave, c), p(a, eave, c), p(cu, top, c), wall);
        m.mat = kind(roof[0]);
        let col = mean(&[m.mat]).unwrap();
        let n = m.uv.len();
        m.quad(p(u1, eave, w1), p(u1, eave, w0), p(cu, top, w0), p(cu, top, w1), col, g);
        m.quad(p(u0, eave, w0), p(u0, eave, w1), p(cu, top, w1), p(cu, top, w0), col, g);
        for (k, t) in m.uv[n..].iter_mut().enumerate() { *t = [if k % 4 == 0 || k % 4 == 3 { 0.0 } else { hw * 2.0 / 4.0 }, t[1] * hu.hypot(top - eave) / 4.0]; }
        for t in self.idx.chunks(3).filter(|t| self.uv2[t[0] as usize][0] > 0.0) {
            for i in t { let i = *i as usize; m.mat = kind(i); let c = self.col[i]; let j = m.v(self.pos[i], self.nrm[i], self.uv[i], self.uv2[i], [c[0], c[1], c[2]]); m.idx.push(j); }
        }
        m
    }
    /// Leaf meshes: every other card, grown about its middle to cover for the one left out.
    pub fn half_the_cards(&self) -> Mesh {
        let mut m = self.clone();
        let mut order: Vec<V3> = vec![];
        let mut rank = vec![0usize; self.ctr.len()];
        for (i, c) in self.ctr.iter().enumerate() { if order.last() != Some(c) { order.push(*c); } rank[i] = order.len() - 1; }
        m.idx = self.idx.chunks(3).filter(|t| rank[t[0] as usize] % 2 == 0).flatten().copied().collect();
        for (p, c) in m.pos.iter_mut().zip(&self.ctr) { *p = add(*c, mul(sub(*p, *c), 1.38)); }
        m
    }
    /// Nothing but fans of eight corners: leaves, not houses poured together.
    pub fn sprays(&self) -> bool { self.pos.len() % 8 == 0 && self.ctr.len() == self.pos.len() && self.idx.chunks(3).all(|t| t[0] % 8 == 0 && t[1].abs_diff(t[2]) == 1 && t[1].min(t[2]) > t[0] && t[1].max(t[2]) < t[0] + 8) }
    /// Sprays of leaves (eight corners round a centre, see `reg_floresta::spray`) cut to the shape of a tuft with four
    /// torn points, for the flat style: no picture, no holes, as many triangles as before.
    pub fn pointed(&mut self) {
        const RIM: usize = 8;
        let mut kept = vec![false; self.ctr.len() / RIM + 1];
        for t in self.idx.chunks(3) { kept[t[0] as usize / RIM] = true; }
        self.idx.clear();
        for (g, c) in self.ctr.chunks_exact(RIM).enumerate() {
            let b = g * RIM;
            // the larger the spray, the deeper it is torn: a broad one would show as a plate
            let d = sub(self.pos[b], c[0]);
            let torn = smooth(0.7, 1.5, dot(d, d).sqrt());
            for i in 0..RIM {
                let r = crate::noise::hashf(g as i32, i as i32, 77);
                let k = if i % 2 == 0 { 0.90 + 0.24 * r + torn * (0.5 * r - 0.12) } else { 0.60 + 0.24 * r - torn * 0.27 };
                self.pos[b + i] = add(c[0], mul(sub(self.pos[b + i], c[0]), k));
                // the points catch the light, the heart lies in the shade of its neighbours
                for a in 0..3 { self.col[b + i][a] *= if i % 2 == 0 { 1.12 } else { 0.86 }; }
            }
            if kept[g] { let b = b as u32; for t in [[1, 3, 5], [1, 5, 7], [7, 0, 1], [1, 2, 3], [3, 4, 5], [5, 6, 7]] { self.idx.extend(t.map(|k| b + k)); } }
        }
    }
    /// The same for a bough of needles: eight slender fingers, hanging a little, pale at their tips.
    pub fn fingered(&mut self) {
        const RIM: usize = 8;
        let old = std::mem::take(self);
        self.mat = old.mat;
        for (g, c) in old.ctr.chunks_exact(RIM).enumerate() {
            let (b, c) = (g * RIM, c[0]);
            let at = |i: usize, k: f32| add(c, mul(sub(old.pos[b + i % RIM], c), k));
            for i in 0..RIM {
                let r = crate::noise::hashf(g as i32, i as i32, 78);
                let long = 0.86 + 0.42 * r;
                let mut tip = at(i, long);
                tip[1] -= 0.16 * long * dot(sub(tip, c), sub(tip, c)).sqrt();
                let n = self.pos.len() as u32;
                for (q, (p, shade)) in [(at(i + RIM - 1, 0.25), 0.72), (tip, 1.22 + 0.3 * r), (at(i + 1, 0.25), 0.72)].into_iter().enumerate() {
                    let k = b + (i + [RIM - 1, 0, 1][q]) % RIM;
                    let w = old.col[k];
                    self.v(p, old.nrm[k], old.uv[k], old.uv2[k], [w[0] * shade, w[1] * shade, w[2] * shade]);
                    self.col.last_mut().unwrap()[3] = w[3];
                    self.ctr.push(c);
                }
                self.tri(n, n + 1, n + 2);
            }
        }
    }
    /// One lit pane in three, grown to give the light of all of them: for a town seen from a kilometre off.
    pub fn fewer_lights(&self) -> Mesh {
        let mut m = Mesh { idx: vec![], ..self.clone() };
        let mut seen = 0;
        for q in self.idx.chunks(3) {
            if self.uv2[q[0] as usize][0] <= 0.0 || self.col[q[0] as usize][3] < alpha(FACADE) + 0.02 { m.idx.extend(q); continue; }
            // panes come as pairs of triangles
            seen += 1;
            if (seen - 1) / 2 % 3 != 0 { continue; }
            m.idx.extend(q);
        }
        let mut grown = vec![false; m.pos.len()];
        let lit: Vec<u32> = m.idx.iter().copied().filter(|i| m.uv2[*i as usize][0] > 0.0).collect();
        for pane in lit.chunks(6) {
            let (lo, hi) = pane.iter().fold(([1e9f32; 3], [-1e9f32; 3]), |(l, h), i| { let p = m.pos[*i as usize]; ([l[0].min(p[0]), l[1].min(p[1]), l[2].min(p[2])], [h[0].max(p[0]), h[1].max(p[1]), h[2].max(p[2])]) });
            let c = lerp(lo, hi, 0.5);
            for i in pane { let i = *i as usize; if !grown[i] { grown[i] = true; m.pos[i] = add(c, mul(sub(m.pos[i], c), 1.6)); } }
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
