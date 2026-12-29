//! Towns made for walking: street plan, levelled plots, hollow houses with furnished rooms, street furniture.
use crate::mesh::*;
use crate::kit::{self, face, plaster, stone, timber, wood, Roof, G0};
use crate::noise::*;
use crate::walk::Bx;
use crate::world::*;
use std::f32::consts::{PI, TAU};

/// One house. The door faces local +Z; `p` is the ground in front of it.
#[derive(Clone, Copy, Debug)]
pub struct Plot { pub p: V3, pub yaw: f32, pub kind: u8 }

/// cottage, mapmaker, tavern, alchemist; closed: cottage, narrow house, house with a turret; plain townhouse
pub const KINDS: usize = 8;
/// Houses one can enter. The others keep their door shut and have nothing behind it.
pub fn open(k: usize) -> bool { !(4..=6).contains(&k) }
/// width, depth, eave height, roof height
pub const DIM: [(f32, f32, f32, f32); KINDS] = [(7.4, 8.6, 3.0, 4.6), (8.4, 9.6, 6.0, 5.4), (9.6, 9.8, 5.9, 5.8), (6.8, 8.4, 8.6, 6.4), (6.6, 7.6, 2.9, 4.4), (5.8, 8.0, 8.7, 5.0), (8.0, 8.8, 5.9, 5.8), (7.6, 8.6, 5.9, 4.4)];
const FLOOR: f32 = 0.16;
const WALL: f32 = 0.24;
/// Door centre along x, and its size.
const DOOR: [f32; KINDS] = [0.9, -1.2, 0.0, 1.0, -0.8, 0.7, 0.4, -1.0];
const DW: f32 = 1.3;
const DH: f32 = 2.35;

/// Ring town: centre, first ring, ring spacing, radial streets, reach. Mirrors `road()` in common.gdshaderinc.
pub struct Plan { pub c: P2, r0: f32, pitch: f32, n: f32, pub rmax: f32, half: f32 }
pub const PLANS: [Plan; 2] = [
    Plan { c: (CITY.0 + 60.0, CITY.1), r0: 128.0, pitch: 36.0, n: 9.0, rmax: 650.0, half: 3.3 },
    Plan { c: VILLAGE, r0: 26.0, pitch: 34.0, n: 5.0, rmax: 225.0, half: 3.0 },
];
/// Points along a ring street, 4 m apart, starting at angle `a`.
pub fn along(town: usize, ring: usize, mut a: f32, metres: f32) -> Vec<P2> {
    let p = &PLANS[town];
    let base = p.r0 + p.pitch * ring as f32;
    (0..(metres / 4.0) as usize).map(|_| { let r = base - warp(a); let q = (p.c.0 + a.cos() * r, p.c.1 + a.sin() * r); a += 4.0 / r; q }).collect()
}
/// Gate and castle end of the avenue, as laid out in roads.rs; also in common.gdshaderinc.
pub const AVENUE: (P2, P2) = ((-2035.26, 1150.99), (-2454.31, 942.61));
fn warp(a: f32) -> f32 { 9.0 * (3.0 * a + 1.0).sin() + 5.0 * (5.0 * a + 2.0).sin() }
impl Plan {
    fn radial(&self, r: f32, a: f32) -> f32 {
        let m = if r + warp(a) > 260.0 { self.n * 2.0 } else { self.n };
        let w = (a + 0.10 * (r / 60.0).sin()) * m / TAU + 0.5;
        ((w - w.floor()) - 0.5).abs() * TAU / m * r
    }
    pub fn road(&self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (x - self.c.0, z - self.c.1);
        let (r, a) = (dx.hypot(dz), dz.atan2(dx));
        let rw = r + warp(a);
        let ring = if rw < self.r0 { 0.0 } else { ((rw - self.r0 + self.pitch * 0.5).rem_euclid(self.pitch) - self.pitch * 0.5).abs() };
        // the city's avenue is a wide street: measured so that its kerb lies where any street's does
        let av = if self.r0 > 100.0 { (seg_dist((x, z), AVENUE.0, AVENUE.1) - crate::roads::AVENUE + self.half).max(0.0) } else { 1e9 };
        ring.min(self.radial(r, a)).min(av)
    }
}
/// Distance to the nearest street, or a large number outside the towns.
pub fn street(x: f32, z: f32) -> f32 {
    PLANS.iter().filter(|p| dist(p.c, x, z) < p.rmax + 12.0).map(|p| p.road(x, z)).fold(1e9, f32::min)
}

pub fn plots(h: &(dyn Fn(f32, f32) -> f32 + Sync), net: &crate::roads::Net) -> Vec<Plot> {
    let mut out: Vec<Plot> = vec![];
    let mut rng = Rng::new(4051);
    for (t, pl) in PLANS.iter().enumerate() {
        let mut ring = pl.r0;
        while ring < pl.rmax {
            for side in [-1.0f32, 1.0] {
                // nothing but the square inside the first ring of the village; the castle inside the city's
                if side < 0.0 && ring < pl.r0 + 1.0 { continue; }
                let mut a = rng.f() * 0.1;
                while a < TAU {
                    let v = rng.f();
                    // more than half of the doors are shut; of the open ones most lead to a plain room
                    let odds: [f32; KINDS] = if t == 0 { [0.10, 0.07, 0.06, 0.06, 0.10, 0.27, 0.18, 0.16] } else { [0.22, 0.06, 0.05, 0.03, 0.30, 0.04, 0.12, 0.18] };
                    let mut q = v;
                    let kind = odds.iter().position(|o| { q -= o; q < 0.0 }).unwrap_or(4);
                    let (w, d, ..) = DIM[kind];
                    let at = ring + side * (pl.half + 0.9 + d * 0.5) - warp(a);
                    let step = (w + if t == 0 { rng.range(0.9, 2.6) } else { rng.range(2.5, 9.0) }) / at.max(20.0);
                    let b = a + step * 0.5;
                    a += step;
                    if a > TAU + 0.02 { break; }
                    let r = ring + side * (pl.half + 0.9 + d * 0.5 + rng.f() * 0.5) - warp(b);
                    if r > pl.rmax || pl.radial(r, b) < w * 0.5 + pl.half + 0.8 { continue; }
                    let (cx, cz) = (pl.c.0 + b.cos() * r, pl.c.1 + b.sin() * r);
                    if net.edge(cx, cz) < w.max(d) * 0.62 + 1.2 || t == 0 && dist((net.bridge[0][0], net.bridge[0][2]), cx, cz) < 26.0 { continue; }
                    let f = [-b.cos() * side, 0.0, -b.sin() * side];
                    let door = [cx + f[0] * (d * 0.5 + 1.2), cz + f[2] * (d * 0.5 + 1.2)];
                    let y = h(door[0], door[1]);
                    if t == 0 && y < CITY_TOP - 12.0 || y < 4.0 { continue; }
                    if t == 1 && 1.0 - r / 235.0 + 0.5 * fbm(cx / 70.0, cz / 70.0, 2, 231) < 0.14 { continue; }
                    if rng.f() < [0.06, 0.16][t] { continue; }
                    // gardens and groves between the blocks
                    if fbm(cx / 62.0, cz / 62.0, 2, 233) > [0.13, 0.16][t] { continue; }
                    let (mut lo, mut hi) = (y, y);
                    for (sx, sz) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                        let q = h(cx + f[2] * sx * w + f[0] * sz * d, cz - f[0] * sx * w + f[2] * sz * d);
                        lo = lo.min(q);
                        hi = hi.max(q);
                    }
                    if hi - lo > 5.5 { continue; }
                    out.push(Plot { p: [cx, y, cz], yaw: f[0].atan2(f[2]), kind: kind as u8 });
                }
            }
            ring += pl.pitch;
        }
    }
    // the lighthouse keeper's home
    { let (x, z) = (LIGHTHOUSE.0 + 14.0, LIGHTHOUSE.1 + 4.0); out.push(Plot { p: [x, h(x, z), z], yaw: 0.5, kind: 1 }); }
    // farmsteads over the plain
    for k in 0..420i32 {
        let (x, z) = (250.0 + (hashf(k, 1, 61) - 0.5) * 3600.0, 300.0 + (hashf(k, 2, 61) - 0.5) * 3400.0);
        let y = h(x, z);
        let sl = (h(x + 5.0, z) - y).abs().max((h(x, z + 5.0) - y).abs());
        if y < 5.0 || y > 60.0 || sl > 0.8 || dist(VILLAGE, x, z) < 300.0 || dist(CITY, x, z) < 760.0 || dist(LAKE, x, z) < 420.0 || dist(LOTUS, x, z) < 480.0 || fbm(x / 330.0, z / 330.0, 2, 62) < 0.0 || river_dist(x, z) < 45.0 || net.edge(x, z) < 9.0 || dist((net.church.0[0], net.church.0[2]), x, z) < 40.0 { continue; }
        out.push(Plot { p: [x, y, z], yaw: rng.f() * TAU, kind: [4, 0, 4, 7, 1][k as usize % 5] });
    }
    out
}

/// Middle of the threshold, at floor height.
pub fn door(p: &Plot) -> V3 { let k = p.kind as usize; add(Xf::yaw(p.p, p.yaw, [1.; 3]).p([DOOR[k], FLOOR, DIM[k].1 * 0.5]), [0.; 3]) }

/// True when the point lies under the house or its doorstep, `grow` metres wider.
pub fn covers(p: &Plot, x: f32, z: f32, grow: f32) -> bool {
    let (w, d, ..) = DIM[p.kind as usize];
    let (sn, cs) = p.yaw.sin_cos();
    let (dx, dz) = (x - p.p[0], z - p.p[2]);
    let (lx, lz) = (dx * cs - dz * sn, dx * sn + dz * cs);
    lx.abs() < w * 0.5 + grow && lz > -d * 0.5 - grow && lz < d * 0.5 + grow
}

// ------------------------------------------------------------------ building kit

fn dark() -> C3 { hex(0x4c3324) }

/// u0, u1, v0, v1 along the wall; `door` leaves the threshold open.
type Hole = (f32, f32, f32, f32);

struct Shell<'a> { look: (u8, C3), seed: u32, shut: bool, out: &'a mut Mesh, inn: &'a mut Mesh, bx: &'a mut Vec<Bx> }
impl Shell<'_> {
    /// Wall from `o` along `u` (u x up = outward), with real openings.
    fn wall(&mut self, o: V3, u: V3, len: f32, h: f32, holes: &[Hole], inner_h: f32) {
        let n = cross(u, [0., 1., 0.]);
        let at = |a: f32, y: f32, depth: f32| add(add(o, mul(u, a)), [n[0] * -depth, y, n[2] * -depth]);
        let mut cuts = vec![0.0, len];
        for q in holes { cuts.push(q.0); cuts.push(q.1); }
        cuts.sort_by(f32::total_cmp);
        for c in cuts.windows(2) {
            let (a, b) = (c[0], c[1]);
            if b - a < 1e-3 { continue; }
            let mid = (a + b) * 0.5;
            let mut hs: Vec<&Hole> = holes.iter().filter(|q| q.0 < mid && q.1 > mid).collect();
            hs.sort_by(|p, q| p.2.total_cmp(&q.2));
            let mut y = 0.0;
            let mut spans = vec![];
            for q in hs { if q.2 > y { spans.push((y, q.2)); } y = q.3; }
            spans.push((y, h));
            for (y0, y1) in spans {
                // darker and cooler at the foot, and under the floor above
                self.out.mat = self.look.0;
                let mut ys = vec![y0];
                for c in [0.55, h - 0.5] { if c > y0 + 0.05 && c < y1 - 0.05 { ys.push(c); } }
                ys.push(y1);
                let i = self.out.pos.len() as u32;
                for y in &ys { let f = 0.24 * (1.0 - smooth(0.0, 0.9, *y)) + 0.22 * smooth(h - 0.7, h, *y); let c = self.look.1; for t in [a, b] { self.out.v(at(t, *y, 0.), n, [0.; 2], G0, [c[0] * (1.0 - f), c[1] * (1.0 - f * 0.88), c[2] * (1.0 - f * 0.62)]); } }
                for q in 0..ys.len() as u32 - 1 { let j = i + q * 2; face(self.out, j, j + 1, j + 2); face(self.out, j + 1, j + 3, j + 2); }
                let (i0, i1) = (y0.max(FLOOR), y1.min(inner_h));
                if i1 > i0 { self.inn.with(PLASTER).quad(at(b, i0, WALL), at(a, i0, WALL), at(a, i1, WALL), at(b, i1, WALL), mul(plaster(), 0.95), G0); }
                let (p, q) = (at(a, y0, 0.), at(b, y1, WALL));
                self.bx.push(Bx::span(p, q));
            }
        }
        for q in holes {
            let c = mul(timber(), 1.15);
            self.out.with(PLANKS);
            self.out.quad(at(q.0, q.2, 0.), at(q.0, q.3, 0.), at(q.0, q.3, WALL), at(q.0, q.2, WALL), c, G0);
            self.out.quad(at(q.1, q.2, WALL), at(q.1, q.3, WALL), at(q.1, q.3, 0.), at(q.1, q.2, 0.), c, G0);
            self.out.quad(at(q.0, q.3, 0.), at(q.1, q.3, 0.), at(q.1, q.3, WALL), at(q.0, q.3, WALL), c, G0);
            self.out.quad(at(q.0, q.2, WALL), at(q.1, q.2, WALL), at(q.1, q.2, 0.), at(q.0, q.2, 0.), c, G0);
            if q.2 > 0.3 {
                let sd = self.seed * 9 + (q.0 * 10.0) as u32;
                for e in [q.0 - 0.05, q.1 + 0.05] { kit::beam(self.out, at(e, q.2 - 0.05, 0.), at(e, q.3, 0.), n, 0.13, 0.09, c, 0, sd); }
                kit::beam(self.out, at(q.0 - 0.16, q.3 + 0.05, 0.), at(q.1 + 0.16, q.3 + 0.05, 0.), n, 0.17, 0.12, c, 0, sd + 1);
                self.out.mat = BEAM;
                let o = at((q.0 + q.1) * 0.5, q.2 - 0.12, -0.06);
                kit::block(self.out, Xf { x: u, y: [0., 1., 0.], z: n, o }, [q.1 - q.0 + 0.36, 0.11, 0.34], 0.03, 0.006, mul(c, 1.1), 0, sd + 2);
                self.out.mat = PLANKS;
                let m = (q.0 + q.1) * 0.5;
                bar(self.out, at(m - 0.03, q.2, 0.10), at(m + 0.03, q.3, 0.05), c);
                let v = (q.2 + q.3) * 0.5;
                bar(self.out, at(q.0, v - 0.03, 0.10), at(q.1, v + 0.03, 0.05), c);
                if self.shut { kit::leaves_of(self.out, &|x, y, d| at(m + x, q.2 + y, -d), (q.1 - q.0) * 0.5, q.3 - q.2, 0, self.seed); }
                self.bx.push(Bx::span(at(q.0, q.2, 0.0), at(q.1, q.3, WALL)));
            }
        }
    }
}
fn bar(m: &mut Mesh, a: V3, b: V3, c: C3) {
    let lo = [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])];
    let hi = [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])];
    m.cube([(lo[0] + hi[0]) * 0.5, lo[1], (lo[2] + hi[2]) * 0.5], sub(hi, lo), c);
}
pub struct House { pub dot: Mesh, pub far: Mesh, pub near: Mesh, pub room: Mesh, pub boxes: Vec<Bx>, pub lamps: [[f32; 4]; 2] }

/// Window centres along the side walls (z), and beside the door (x).
fn openings(k: usize) -> (Vec<f32>, Vec<f32>) {
    match k { 0 => (vec![-1.7, 1.6], vec![-1.7]), 1 => (vec![-2.4, 0.4, 2.8], vec![1.6]), 2 => (vec![-2.6, 0.0, 2.6], vec![-2.9, 2.9]), 4 => (vec![-1.4, 1.4], vec![1.5]), 5 => (vec![-1.8, 1.6], vec![-1.4]), 6 => (vec![-2.2, 0.2, 2.6], vec![-2.2]), 7 => (vec![-2.0, 1.8], vec![1.4]), _ => (vec![-1.6, 1.4], vec![-1.5]) }
}

/// What sets one family of houses apart. Lengths in metres.
struct Style {
    /// ground floor and upper floors: surface and colour
    base: (u8, C3), up: (u8, C3),
    /// how far each upper floor juts out over the street, and over the sides
    jut: f32, side: f32,
    roof: (u8, C3), hip: [f32; 2], sag: f32, belly: f32, kick: f32, wave: f32,
    /// side, z, width, share of the slope
    dormers: &'static [(f32, f32, f32, f32)],
    /// timber frame: 0 none, 1 posts and curved braces, 2 crosses under the sills
    frame: u8,
    /// windows of an upper floor, across the front
    wins: &'static [f32],
    shut: bool,
}
fn style(k: usize) -> Style {
    let s = Style { base: (PLASTER, plaster()), up: (PLASTER, plaster()), jut: 0.0, side: 0.0, roof: (CLAY, kit::clay()), hip: [0.0; 2], sag: 0.15, belly: 0.03, kick: 0.38, wave: 0.0, dormers: &[], frame: 1, wins: &[-0.26, 0.26], shut: true };
    let rock = (STONES, stone());
    let planks = (PLANKS, mul(wood(), 1.05));
    match k {
        // cottage under a thick, low thatch
        0 => Style { roof: (STRAW, kit::straw()), hip: [0.0, 0.42], sag: 0.18, belly: 0.10, kick: 0.50, wave: 0.02, dormers: &[(1.0, 0.6, 1.5, 0.62), (-1.0, -0.2, 1.5, 0.62)], frame: 0, ..s },
        // mapmaker: masonry below, a framed floor leaning over it
        1 => Style { base: rock, jut: 0.45, side: 0.16, dormers: &[(1.0, 0.4, 1.4, 0.60), (-1.0, 1.6, 1.4, 0.60)], ..s },
        // inn
        2 => Style { base: rock, up: s.up, jut: 0.40, side: 0.10, hip: [0.28, 0.28], sag: 0.18, dormers: &[(1.0, 2.3, 1.5, 0.66), (1.0, -1.5, 1.5, 0.66), (-1.0, 1.2, 1.5, 0.66)], frame: 2, wins: &[-0.33, 0.0, 0.33], ..s },
        // alchemist: a tall crooked tower-house under steep blue slate
        3 => Style { base: rock, jut: 0.28, side: 0.14, roof: (SLATE, kit::slate()), sag: 0.14, belly: 0.0, kick: 0.55, wave: 0.0, dormers: &[(1.0, 1.0, 1.2, 0.58), (-1.0, 0.0, 1.2, 0.58)], ..s },
        // small stone house
        4 => Style { base: rock, up: rock, hip: [0.45, 0.45], sag: 0.15, belly: 0.05, dormers: &[(1.0, -0.2, 1.3, 0.60)], frame: 0, ..s },
        // merchant: narrow, two floors stepping out over the street
        5 => Style { base: rock, jut: 0.42, side: 0.06, dormers: &[(1.0, -0.8, 1.2, 0.60)], frame: 2, sag: 0.12, wins: &[-0.25, 0.25], shut: false, ..s },
        // house with a turret
        6 => Style { base: rock, jut: 0.20, side: 0.10, roof: (SLATE, kit::slate()), sag: 0.12, dormers: &[(-1.0, 0.6, 1.4, 0.60)], wins: &[-0.27, 0.10], ..s },
        // timber house with a gallery
        _ => Style { up: planks, hip: [0.0, 0.3], sag: 0.16, dormers: &[(1.0, 0.0, 1.4, 0.62)], frame: 1, wins: &[-0.30, 0.02, 0.32], ..s },
    }
}
/// Upper floors: number and height of each.
fn floors(h: f32) -> (usize, f32) { let n = ((h - 2.95) / 2.85).round().max(0.0) as usize; (n, if n > 0 { (h - 2.95) / n as f32 } else { 0.0 }) }

/// Frame of a floor on one face: `a` its lower left corner, `wins` window middles along `u`.
fn framing(m: &mut Mesh, a: V3, u: V3, l: f32, h: f32, wins: &[f32], ww: f32, kind: u8, lod: u8, seed: u32) {
    let n = cross(u, [0., 1., 0.]);
    let at = |x: f32, y: f32| add(add(a, mul(u, x)), [0., y, 0.]);
    let t = timber();
    let mut s = seed * 40;
    let mut b = |m: &mut Mesh, p: V3, q: V3, w: f32, d: f32| { s += 1; kit::beam(m, p, q, n, w, d, t, lod, s) };
    b(m, at(-0.04, 0.11), at(l + 0.04, 0.11), 0.28, 0.13);
    b(m, at(-0.02, h - 0.10), at(l + 0.02, h - 0.10), 0.22, 0.10);
    if kind == 0 || lod > 1 && h < 1.0 { return; }
    for x in [0.10, l - 0.10] { b(m, at(x, 0.2), at(x, h - 0.2), 0.24, 0.09); }
    if lod > 1 && wins.len() < 1 { return; }
    if wins.is_empty() { b(m, at(l * 0.5, 0.2), at(l * 0.5, h - 0.2), 0.2, 0.08); }
    b(m, at(0.2, 0.86), at(l - 0.2, 0.86), 0.16, 0.07);
    for x in wins { if lod > 1 { continue; } for e in [-1.0f32, 1.0] { let q = x + e * (ww * 0.5 + 0.14); b(m, at(q, 0.2), at(q, h - 0.2), 0.16, 0.08); } }
    // the bays beside the windows
    let mut edge = vec![0.2];
    for x in wins { edge.push(x - ww * 0.5 - 0.2); edge.push(x + ww * 0.5 + 0.2); }
    edge.push(l - 0.2);
    let bays = edge.len() / 2;
    for (i, c) in edge.chunks(2).enumerate() {
        let (p, q) = (c[0], c[1]);
        if q - p < 0.45 { continue; }
        let first = i * 2 < bays;
        let (lo, hi) = if first { (p, q) } else { (q, p) };
        s += 1;
        let hi = lo + (hi - lo).clamp(-1.2, 1.2);
        // braces bend like the trunks they were cut from
        let mid = add(lerp(at(lo, h - 0.25), at(hi, 0.95), 0.5), add(mul(u, (lo - hi) * 0.14), [0., -0.10, 0.]));
        if lod == 0 { kit::bent(m, &[at(lo, 0.95 + (h - 1.2) * 0.05), mid, at(hi, h - 0.25)], n, 0.17, 0.06, t, 0, s); } else { kit::beam(m, at(lo, 0.95), at(hi, h - 0.25), n, 0.17, 0.06, t, 1, s); }
    }
    if kind == 2 { for x in wins { for e in [-1.0f32, 1.0] { s += 1; kit::beam(m, at(x - e * ww * 0.5, 0.24), at(x + e * ww * 0.5, 0.80), n, 0.12, 0.05, t, lod, s); } } }
}
/// Round tower hung on a corner, with its own pointed hat.
fn turret(m: &mut Mesh, o: V3, r: f32, y0: f32, y1: f32, hat: f32, roof: (u8, C3), lod: u8) {
    let seg = [16, 9, 6][lod as usize];
    let mut t = Mesh::default();
    let st = mul(stone(), 0.9);
    let pl = plaster();
    kit::round(&mut t, &[(0.12, y0 - 1.5, mul(st, 0.7), ), (r * 0.55, y0 - 0.9, mul(st, 0.8)), (r * 0.98, y0 - 0.15, st), (r * 1.06, y0, st), (r * 1.06, y0 + 0.14, st)], seg, RUBBLE, kit::STONE_M, 1);
    kit::round(&mut t, &[(r, y0 + 0.14, mul(pl, 0.82)), (r, y0 + 0.9, pl), (r, y1 - 0.5, pl), (r, y1, mul(pl, 0.72))], seg, PLASTER, kit::STONE_M, 1);
    let c = roof.1;
    let prof: &[(f32, f32)] = if lod < 2 { &[(1.36, -0.22), (1.12, 0.10), (0.78, 0.30), (0.44, 0.58), (0.17, 0.86), (0.02, 1.04)] } else { &[(1.36, -0.05), (0.6, 0.42), (0.02, 1.04)] };
    let pr: Vec<_> = prof.iter().enumerate().map(|(k, (a, b))| (a * r, y1 + if k == 0 { -0.22 } else { b * hat }, mul(c, 0.84 + 0.05 * k as f32))).collect();
    kit::round(&mut t, &pr, seg, roof.0, kit::TILE_M, 1);
    kit::round(&mut t, &[(r * 0.9, y1 - 0.02, mul(wood(), 0.4)), (r * 1.36, y1 - 0.24, mul(wood(), 0.5))], seg, PLAIN, 1.0, 1);
    if lod == 0 {
        // leaning finial, and a belt of timber
        t.with(PLAIN).tube(&[([0., y1 + hat * 0.98, 0.], 0.05), ([0.05, y1 + hat * 1.10, 0.], 0.035), ([0.02, y1 + hat * 1.2, 0.], 0.004)], 6, kit::iron(), 0., 1);
        t.blob([0.05, y1 + hat * 1.08, 0.], [0.10; 3], 8, hex(0xd0a24a), 0., 1);
        for y in [y0 + 0.95, y1 - 0.28] { t.with(BEAM).lathe(&[(r, y - 0.09, timber(), 0.), (r + 0.06, y - 0.06, timber(), 0.), (r + 0.06, y + 0.06, timber(), 0.), (r, y + 0.09, timber(), 0.)], seg, 0., 1); }
    }
    let hh = (y1 - y0 - 1.6).clamp(0.9, 1.4);
    for q in 0..3 { let a = 0.1 + q as f32 * 0.85; kit::window(&mut t, [a.cos() * r, y0 + 1.05, a.sin() * r], [a.sin(), 0., -a.cos()], 0.62, hh - 0.25, 0.42, false, lod, q); }
    m.add(&t, Xf::at(o));
}
/// Wooden gallery along the front, on brackets, with washing over the rail.
fn gallery(m: &mut Mesh, x0: f32, x1: f32, y: f32, z: f32, deep: f32, lod: u8, seed: u32) {
    let c = mul(wood(), 1.05);
    let (mid, w) = ((x0 + x1) * 0.5, x1 - x0);
    m.with(BEAM);
    kit::block(m, Xf::at([mid, y - 0.12, z + deep * 0.5]), [w + 0.1, 0.13, deep + 0.1], 0.03, 0.008, mul(c, 0.9), lod, seed);
    if lod > 1 { kit::beam(m, [x0, y + 0.55, z + deep], [x1, y + 0.55, z + deep], [0., 0., 1.], 0.9, 0.02, mul(c, 0.7), 2, seed); return; }
    let n = (w / 1.7).round().max(1.0) as usize;
    for k in 0..=n {
        let x = mix(x0 + 0.08, x1 - 0.08, k as f32 / n as f32);
        kit::post(m, [x, y, z + deep - 0.06], [x + 0.02, y + 2.15, z + deep - 0.03], 0.14, 0.14, c, lod, seed + k as u32);
        if lod == 0 { kit::post(m, [x, y - 0.95, z], [x, y - 0.12, z + deep * 0.8], 0.12, 0.14, mul(c, 0.8), 1, seed + 9 + k as u32); }
    }
    for h in [0.92f32, 0.16] { kit::post(m, [x0, y + h, z + deep - 0.05], [x1, y + h - 0.03, z + deep - 0.05], 0.09, 0.10, c, lod, seed + 20); }
    for x in [x0 + 0.06, x1 - 0.06] { kit::post(m, [x, y + 0.92, z], [x, y + 0.92, z + deep], 0.09, 0.09, c, 1, seed + 21); }
    kit::post(m, [x0 - 0.1, y + 2.18, z + deep - 0.05], [x1 + 0.1, y + 2.16, z + deep - 0.05], 0.15, 0.16, c, lod, seed + 22);
    if lod == 0 {
        // flat, sawn balusters
        let b = (w / 0.24) as usize;
        for k in 1..b { let x = mix(x0, x1, k as f32 / b as f32); m.with(PLANKS).cube([x, y + 0.16, z + deep - 0.05], [0.11 + 0.03 * (k % 2) as f32, 0.74, 0.035], mul(c, 0.86 + 0.14 * hashf(k as i32, 1, seed))); }
    }
}

/// Everything of a house that is seen from outside, except the walls of the ground floor.
fn outside(k: usize, lod: u8) -> Mesh {
    let (w, d, h, rh) = DIM[k];
    let (x, z) = (w * 0.5, d * 0.5);
    let s = style(k);
    let (sides, front) = openings(k);
    let dx = DOOR[k];
    let sd = k as u32 * 100 + 7;
    let (n, fh) = floors(h);
    let g = if n > 0 { 2.95 } else { h };
    let mut m = Mesh::default();
    // foundation reaches down any slope
    m.with(STONES).cube([0., -5.0, 0.], [w + 0.30, 5.0 + FLOOR * 0.7, d + 0.30], mul(stone(), 0.80));
    if lod < 2 {
        m.mat = ROCK;
        kit::block(&mut m, Xf::at([dx, -1.0, z + 0.55]), [2.0, 1.0 + FLOOR * 0.6, 1.1], 0.07, 0.02, mul(stone(), 1.02), lod, sd);
        kit::doorway(&mut m, [dx, 0., z], DW, DH, 0.42, s.base.0 == STONES || k == 0, lod, sd);
    }
    if lod == 0 {
        for (a, l) in [(-x - 0.05, dx - 1.05 + x), (dx + 1.05, x - dx - 1.0)] { if l > 0.5 { kit::plinth(&mut m, [a, 0., z], [1., 0., 0.], l, 0.40, mul(stone(), 0.88), 0, sd + 3); } }
    }
    if s.base.0 == STONES {
        for sx in [1.0f32, -1.0] { kit::quoins(&mut m, [sx * x, 0., z], sx, 1.0, g - 0.1, mul(stone(), 1.03), lod, sd + 5 + (sx > 0.0) as u32); if lod == 0 { kit::quoins(&mut m, [sx * x, 0., -z], sx, -1.0, g - 0.1, mul(stone(), 1.0), 1, sd + 7); } }
    } else {
        for sx in [1.0f32, -1.0] { for sz in [1.0f32, -1.0] { kit::post(&mut m, [sx * (x - 0.06), 0., sz * (z - 0.06)], [sx * (x - 0.09), g, sz * (z - 0.06)], 0.32, 0.32, timber(), if sz > 0.0 { lod } else { lod.max(1) }, sd + 9 + (sx * 2.0 + sz + 3.0) as u32); } }
        framing(&mut m, [-x, g - 0.45, z], [1., 0., 0.], w, 0.45, &[], 0.0, 0, 2, sd);
    }
    // upper floors
    let mut foot = (x, z);
    for lv in 1..=n {
        let (bx, bz) = foot;
        let (tx, tz) = (x + s.side * lv as f32, z + s.jut * lv as f32);
        foot = (tx, tz);
        let y = g + fh * (lv - 1) as f32;
        if lod < 2 || s.jut > 0.3 { m.with(PLANKS).quad([-tx, y, -z], [tx, y, -z], [tx, y, tz], [-tx, y, tz], mul(wood(), 0.42), G0); }
        let ww = 0.95;
        let wh = 1.30;
        let sill = 0.95;
        let len = z + tz;
        // the turret takes the right corner of its house
        let fw: Vec<f32> = s.wins.iter().map(|q| q * w + tx).collect();
        let sw: Vec<f32> = [0.27f32, 0.73].iter().filter(|q| !(k == 6 && **q < 0.5)).map(|q| q * len).collect();
        let faces: [(V3, V3, f32, &[f32]); 4] = [([-tx, y, tz], [1., 0., 0.], tx * 2.0, &fw), ([tx, y, tz], [0., 0., -1.], len, &sw), ([-tx, y, -z], [0., 0., 1.], len, &sw), ([tx, y, -z], [-1., 0., 0.], tx * 2.0, &[])];
        for (i, (a, u, l, wins)) in faces.into_iter().enumerate() {
            m.mat = s.up.0;
            kit::panel(&mut m, a, u, l, fh, s.up.1, 0.0, 0.28, lod);
            framing(&mut m, a, u, l, fh, wins, ww, if i == 3 { s.frame.min(1) } else { s.frame }, if i == 0 { lod } else { lod.max(1) }, sd + lv as u32 * 10 + i as u32);
            for (j, c) in wins.iter().enumerate() {
                if k == 7 && i == 0 && j == 1 { continue; }
                kit::window(&mut m, add(add(a, mul(u, *c)), [0., sill, 0.]), u, ww, wh, if (k == 3 || k == 6) && i == 0 { 0.50 } else { 0.0 }, s.shut && i == 0 && k != 7, if i == 0 { lod } else { lod.max(1) }, sd + (lv * 7 + i * 3 + j) as u32);
            }
        }
        // ends of the floor joists carry the overhang
        if lod == 0 && s.jut > 0.15 { let rock = lv == 1 && s.base.0 == STONES; let c = (w / if rock { 1.15 } else { 0.75 }) as usize; for q in 0..=c { let xx = mix(-bx + 0.15, bx - 0.15, q as f32 / c as f32); if rock { kit::corbel(&mut m, [xx, y, bz], [0., 0., 1.], 0.26, s.jut + 0.06, 0.50, ROCK, stone()); continue; } m.mat = BEAM; kit::block(&mut m, Xf::at([xx, y - 0.24, bz + s.jut * 0.42]), [0.17, 0.24, s.jut + 0.2], 0.03, 0.01, mul(timber(), 0.95), 1, sd + 60 + q as u32); } }
        if lod == 0 && s.jut > 0.3 && lv == 1 && s.base.0 != STONES { for sx in [-1.0f32, 1.0] { kit::post(&mut m, [sx * (bx - 0.12), y - 0.95, bz + 0.05], [sx * (bx - 0.12), y - 0.08, bz + s.jut], 0.17, 0.17, timber(), 0, sd + 70); } }
    }
    // roof over the topmost floor, whose middle has moved forward
    let (tx, tz) = foot;
    let (hz, oz) = ((z + tz) * 0.5, (tz - z) * 0.5);
    let mut r = Roof::new(tx, hz, h, rh, s.roof.0, s.roof.1);
    (r.hip, r.sag, r.belly, r.kick, r.wave) = (s.hip, s.sag, s.belly, s.kick, s.wave);
    if s.roof.0 == STRAW { r.thick = 0.36; r.ov = 0.24; }
    if k == 5 { r.oz = 0.8; }
    let mut t = Mesh::default();
    r.build(&mut t, lod, sd);
    for (e, f) in [(0usize, 1.0f32), (1, -1.0)] {
        let top = if s.hip[e] > 0.0 { r.y(s.hip[e], f * hz) - 0.1 } else { h + rh - 0.02 };
        t.mat = if k == 2 || k == 7 { PLANKS } else { s.up.0 };
        let c = if k == 2 || k == 7 { mul(wood(), 0.95) } else { s.up.1 };
        kit::gable(&mut t, f * hz, h - 0.02, top, |y| r.half(y, f * hz), c, lod);
        if lod > 1 && f < 0.0 { continue; }
        let l = if f > 0.0 { lod } else { 1 };
        let nn = [0., 0., f];
        let u = [f, 0., 0.];
        let p = |a: f32, y: f32| [a, y, f * hz];
        if s.frame > 0 {
            let y1 = h + rh * 0.50;
            let q = r.half(y1, f * hz);
            kit::beam(&mut t, p(-q, y1), p(q, y1), nn, 0.18, 0.08, timber(), l, sd + 30);
            if top > y1 + 0.8 { kit::beam(&mut t, p(0., y1), p(0., top - 0.1), nn, 0.18, 0.07, timber(), l, sd + 31); }
            for a in [-1.0f32, 1.0] { let b = r.half(h + 0.35, f * hz); kit::beam(&mut t, p(a * b * 0.86, h + 0.05), p(a * q * 0.55, y1), nn, 0.17, 0.06, timber(), l, sd + 33); }
        }
        kit::window(&mut t, p(0., h + rh * 0.12), u, 0.95, (rh * 0.20).min(1.1), 0.62, false, l, sd + 35);
    }
    for (i, q) in s.dormers.iter().enumerate() { r.dormer(&mut t, q.0, q.1, q.2, 1.05, q.3, lod, sd + 40 + i as u32); }
    let (cx, cz) = (-tx * 0.55, -hz * 0.35);
    let (cw, cm) = if k == 2 { (1.25, STONES) } else if k % 3 == 1 { (0.95, BRICK) } else { (1.0, STONES) };
    kit::chimney(&mut t, cx, cz, r.y(0.55, cz) - 0.9, h + rh + if k == 0 { 0.7 } else { 0.95 }, cw, cm, if cm == BRICK { hex(0xb8705a) } else { mul(stone(), 0.95) }, lod, sd + 50);
    m.add(&t, Xf::at([0., 0., oz]));

    // what each trade adds
    if k == 6 { turret(&mut m, [tx - 0.30, 0., tz - 0.30], 1.45, 3.0, h + 1.5, 5.0, s.roof, lod); }
    if k == 3 { turret(&mut m, [-tx + 0.15, 0., tz - 0.15], 0.95, 5.9, h + 1.0, 3.6, s.roof, lod); }
    if k == 3 || k == 6 { for (px, nn) in [(-x, [-1.0f32, 0., 0.]), (x, [1.0, 0., 0.])] { if lod < 2 { for q in [-z + 0.5, 0.35] { kit::buttress(&mut m, [px, -0.3, q], nn, 0.62, 0.50, 3.2, mul(stone(), 0.98), lod); } } } }
    if k == 7 { gallery(&mut m, -x + 0.1, x - 0.1, 3.05, z, 1.05, lod, sd + 80); kit::laundry(&mut m, [-x + 0.2, 4.95, z + 1.12], [0.4, 5.0, z + 1.12], 5, lod, sd); }
    let stripe = [[hex(0x6e332e), hex(0x7a3b33)], [hex(0x3a4f4c), hex(0x455a54)]];
    if k == 2 { kit::awning(&mut m, [-x + 0.3, 2.86, z + 0.06], [1., 0., 0.], 3.5, 1.5, 0.55, stripe[0], lod); }
    if k == 5 { kit::awning(&mut m, [-x + 0.15, 2.84, z + 0.06], [1., 0., 0.], 2.6, 1.25, 0.50, stripe[1], lod); }
    if k == 5 && lod < 2 {
        // hoist for the loft
        let y = h + rh * 0.56;
        kit::post(&mut m, [0., y, tz - 0.2], [0., y + 0.04, tz + 1.15], 0.17, 0.2, timber(), lod, sd + 90);
        if lod == 0 { m.with(PLAIN).tube(&[([0., y - 0.08, tz + 0.98], 0.014), ([0.02, y - 1.7, tz + 0.98], 0.014)], 4, hex(0xb79a68), 0., 1); m.blob([0.02, y - 1.76, tz + 0.98], [0.07, 0.10, 0.04], 7, kit::iron(), 0., 1); }
    }
    let nn = [0., 0., 1.0f32];
    match k { 1 => kit::sign(&mut m, [2.95, 2.80, z], nn, 1, lod), 2 => kit::sign(&mut m, [1.35, 2.80, z], nn, 0, lod), 3 => kit::sign(&mut m, [-0.25, 2.80, z], nn, 2, lod), 5 => kit::sign(&mut m, [2.2, 2.70, z], nn, 3, lod), _ => {} }
    if lod < 2 {
        m.with(PLANKS).cube([dx + 1.05, 2.55, z + 0.3], [0.08, 0.08, 0.6], dark());
        lantern_box(&mut m, [dx + 1.05, 2.05, z + 0.52]);
    }
    // ivy up a corner; from afar the same patch is a few big sprays
    let count = [46, 12, 4][lod as usize];
    match k {
        0 => kit::creeper(&mut m, &[[-x + 0.4, 0.1, z], [-x + 0.9, 1.6, z], [-x + 0.5, 2.8, z]], nn, 0.75, count, sd),
        3 => { kit::creeper(&mut m, &[[x, 0., z - 0.6], [x, 2.6, z - 1.0], [x + 0.3, 5.2, z - 0.5], [x + 0.32, 7.4, z - 1.4]], [1., 0., 0.], 1.0, count, sd); kit::creeper(&mut m, &[[x - 0.3, 0., z], [x - 0.7, 1.7, z + 0.05], [x - 0.2, 2.8, z + 0.1]], nn, 0.6, count / 2, sd + 1); }
        4 => { kit::creeper(&mut m, &[[x - 0.4, 0.1, z], [x - 0.9, 1.9, z], [0.4, 2.7, z + 0.1], [-0.6, 2.75, z + 0.1]], nn, 0.7, count, sd); kit::creeper(&mut m, &[[x, 0., z - 0.5], [x, 2.4, z - 1.2]], [1., 0., 0.], 0.9, count / 2, sd + 1); }
        6 => kit::creeper(&mut m, &[[-x, 0., -z + 1.0], [-x, 2.2, -z + 2.0], [-x - 0.1, 4.6, -z + 1.6]], [-1., 0., 0.], 1.1, count, sd),
        _ => {}
    }
    // solid ground floor for the versions seen from afar
    if lod > 0 {
        for (a, u, l) in [([-x, 0., z], [1.0f32, 0., 0.0f32], w), ([x, 0., -z], [-1., 0., 0.], w), ([x, 0., z], [0., 0., -1.], d), ([-x, 0., -z], [0., 0., 1.], d)] { m.mat = s.base.0; kit::panel(&mut m, a, u, l, g, s.base.1, 0.24, 0.22, lod); }
        for c in &front { kit::window(&mut m, [*c, 1.05, z], [1., 0., 0.], 1.1, 1.2, 0.0, s.shut, lod, sd); }
        for c in &sides { kit::window(&mut m, [x, 1.05, *c], [0., 0., -1.], 1.1, 1.2, 0.0, s.shut, lod, sd); }
        for c in &sides[1..] { kit::window(&mut m, [-x, 1.05, *c], [0., 0., 1.], 1.1, 1.2, 0.0, s.shut, lod, sd); }
        let i = m.pos.len() as u32;
        m.mat = PLANKS;
        for p in [[dx - DW * 0.5, 0., z + 0.05], [dx + DW * 0.5, 0., z + 0.05], [dx + DW * 0.5, DH, z + 0.05], [dx - DW * 0.5, DH, z + 0.05]] { m.v(p, nn, [0.; 2], G0, hex(0x5e3f2a)); }
        face(&mut m, i, i + 1, i + 2); face(&mut m, i, i + 2, i + 3);
    }
    m
}

pub fn house(k: usize) -> House {
    let (w, d, h, rh) = DIM[k];
    let (x, z) = (w * 0.5, d * 0.5);
    let (sides, front) = openings(k);
    let dx = DOOR[k];
    let tall = h > 4.0;
    let ceil = if tall { 2.95 } else { h };
    let st = style(k);
    let far = outside(k, 1);
    let mut m = outside(k, 0);
    let mut room = Mesh::default();
    let mut bx = vec![];
    {
        let mut s = Shell { look: st.base, seed: k as u32 * 100, shut: st.shut, out: &mut m, inn: &mut room, bx: &mut bx };
        let win = |c: f32| (c - 0.55, c + 0.55, 1.05, 2.25);
        let mut f: Vec<Hole> = if open(k) { front.iter().map(|c| win(c + x)).collect() } else { vec![] };
        f.push((dx + x - DW * 0.5, dx + x + DW * 0.5, 0.0, DH));
        s.wall([-x, 0., z], [1., 0., 0.], w, ceil, &f, ceil);
        s.wall([x, 0., -z], [-1., 0., 0.], w, ceil, &[], ceil);
        let side: Vec<Hole> = if open(k) { sides.iter().map(|c| win(z - c)).collect() } else { vec![] };
        s.wall([x, 0., z], [0., 0., -1.], d, ceil, &side, ceil);
        let side: Vec<Hole> = if open(k) { sides.iter().map(|c| win(c + z)).collect() } else { vec![win(1.0); 2] };
        // the hearth stands on the left wall: no window behind it
        s.wall([-x, 0., -z], [0., 0., 1.], d, ceil, if open(k) { &side[1..] } else { &[] }, ceil);
    }
    if !open(k) {
        // painted windows
        for (n, (o, u)) in front.iter().map(|q| ([*q, 1.05, z], [1.0f32, 0., 0.])).chain(sides.iter().map(|q| ([x, 1.05, *q], [0., 0., -1.0f32]))).chain(sides[1..].iter().map(|q| ([-x, 1.05, *q], [0., 0., 1.0f32]))).enumerate() {
            kit::window(&mut m, o, u, 1.1, 1.2, 0.0, st.shut, if n < front.len() + 1 { 0 } else { 1 }, (k * 100 + n) as u32);
        }
    }
    // near only: open door leaf, flower boxes, a bench or barrels by the wall
    let hinge = [dx - DW * 0.5, 0.0, z + 0.02];
    let mut leaf = Mesh::default();
    leaf.with(PLANKS);
    kit::block(&mut leaf, Xf::at([DW * 0.5, FLOOR * 0.6, 0.0]), [DW - 0.04, DH - 0.12, 0.09], 0.02, 0.0, hex(0x6d4529), 0, 1);
    for y in [0.5f32, 1.7] { leaf.with(PLAIN).cube([DW * 0.42, y, 0.0], [DW * 0.75, 0.07, 0.12], hex(0x34302e)); }
    leaf.blob([DW * 0.86, 1.1, 0.08], [0.05; 3], 6, hex(0xc9a04a), 0.0, 1);
    m.add(&leaf, Xf::yaw(hinge, if open(k) { -2.0 } else { 0.0 }, [1.; 3]));
    for (n, c) in front.iter().enumerate() { flower_box(&mut m, [*c, 0.76, z + 0.26], 1.2, n as u32 + k as u32 * 5); }
    let bxs = &mut bx;
    match k {
        0 => { barrel(&mut m, bxs, [x - 0.8, 0., z + 0.5], 1.0); bench(&mut m, bxs, [-1.7, 0., z + 0.55], 0.0); }
        1 => { pot(&mut m, [dx - 1.2, 0., z + 0.5], 1.2, 1); pot(&mut m, [x - 0.6, 0., z + 0.5], 0.9, 2); }
        2 => { barrel(&mut m, bxs, [-1.4, 0., z + 0.55], 1.05); barrel(&mut m, bxs, [-1.0, 0., z + 1.2], 0.9); bench(&mut m, bxs, [2.9, 0., z + 0.55], 0.0); }
        4 => { barrel(&mut m, bxs, [-x + 0.6, 0., z + 0.5], 0.95); pot(&mut m, [x - 0.6, 0., z + 0.5], 1.0, 4); }
        5 => { pot(&mut m, [-0.7, 0., z + 0.5], 1.0, 2); }
        6 => { bench(&mut m, bxs, [-2.2, 0., z + 0.55], 0.0); pot(&mut m, [-0.8, 0., z + 0.5], 1.0, 6); }
        7 => { crate_(&mut m, bxs, [2.6, 0., z + 0.55], 0.7, 0.2); barrel(&mut m, bxs, [0.9, 0., z + 0.55], 0.95); }
        _ => { pot(&mut m, [dx - 1.3, 0., z + 0.5], 1.1, 3); crate_(&mut m, bxs, [-2.4, 0., z + 0.5], 0.7, 0.3); }
    }
    if !open(k) {
        bx.push(Bx::span([-x, -3.0, -z], [x, h, z]));
        bx.push(Bx::span([dx - 1.0, -2.0, z], [dx + 1.0, FLOOR * 0.6, z + 1.1]));
        let mut room = Mesh::default();
        room.tri_flat([0.; 3], [0.; 3], [0.; 3], [0.; 3]);
        return House { dot: outside(k, 2), far, near: m, room, boxes: bx, lamps: [[0., 1., 0., 1.]; 2] };
    }
    // room: boards, ceiling with beams or open rafters
    let (ix, iz) = (x - WALL, z - WALL);
    room.with(PLANKS).cube([0., FLOOR - 0.14, 0.], [ix * 2.0 + 0.1, 0.14, iz * 2.0 + 0.1], hex(0xa67a50));
    room.cube([dx, FLOOR - 0.14, z - WALL * 0.5], [DW, 0.14, WALL + 0.1], hex(0x8f6845));
    bx.push(Bx::span([-x, -3.0, -z], [x, FLOOR, z]));
    bx.push(Bx::span([dx - 1.0, -2.0, z], [dx + 1.0, FLOOR * 0.6, z + 1.1]));
    if tall {
        room.quad([-ix, 2.95, iz], [-ix, 2.95, -iz], [ix, 2.95, -iz], [ix, 2.95, iz], hex(0x9a7350), G0);
        let mut q = -iz + 0.7;
        while q < iz { room.cube([0., 2.72, q], [ix * 2.0, 0.24, 0.2], timber()); q += 1.35; }
        bx.push(Bx::span([-x, 2.72, -z], [x, h, z]));
    } else {
        let mut q = -iz + 0.8;
        while q < iz {
            room.cube([0., h - 0.12, q], [ix * 2.0, 0.22, 0.2], timber());
            for s in [-1.0f32, 1.0] { room.tube(&[([s * ix, h, q], 0.09), ([0.0, h + rh - 0.35, q], 0.09)], 4, timber(), 0.0, 1); }
            q += 1.7;
        }
        // hams, herbs and garlic hang from the beams
        for (n, (a, b)) in [(-1.6f32, -1.2f32), (-0.6, -1.2), (0.7, 0.5), (1.9, 0.5), (1.4, -1.2)].into_iter().enumerate() { bunch(&mut room, [a, h - 0.12, b], n as u32); }
        for s in [-1.0f32, 1.0] {
            let p = [[-ix * s, h, iz * s], [ix * s, h, iz * s], [0., h + rh - 0.25, iz * s]];
            room.with(PLASTER).tri_flat(p[1], p[0], p[2], mul(plaster(), 0.9));
        }
    }
    let lamps = furnish(k, &mut room, &mut bx, ix, iz);
    House { dot: outside(k, 2), far, near: m, room, boxes: bx, lamps }
}

// ------------------------------------------------------------------ furniture

fn lantern_box(m: &mut Mesh, c: V3) {
    let i = hex(0x2f2c31);
    m.with(PLAIN).cube([c[0], c[1], c[2]], [0.24, 0.05, 0.24], i);
    m.cube([c[0], c[1] + 0.33, c[2]], [0.28, 0.06, 0.28], i);
    m.cube([c[0], c[1] + 0.39, c[2]], [0.12, 0.10, 0.12], i);
    let s = m.uv2.len();
    m.cube([c[0], c[1] + 0.05, c[2]], [0.17, 0.28, 0.17], hex(0xffdf9a));
    for u in &mut m.uv2[s..] { u[0] = 1.6; }
}
fn glow(m: &mut Mesh, k: f32, f: impl FnOnce(&mut Mesh)) {
    let s = m.uv2.len();
    f(m);
    for u in &mut m.uv2[s..] { u[0] = k; }
}
fn candle(m: &mut Mesh, c: V3) {
    m.with(PLAIN).lathe(&[(0.07, c[1], hex(0xb08a45), 0.), (0.075, c[1] + 0.02, hex(0xb08a45), 0.), (0.028, c[1] + 0.025, hex(0xf3e8cf), 0.), (0.026, c[1] + 0.18, hex(0xf3e8cf), 0.), (0.0, c[1] + 0.18, hex(0xf3e8cf), 0.)], 8, 0.0, 1);
    let n = m.pos.len();
    for p in &mut m.pos[n - 45..] { p[0] += c[0]; p[2] += c[2]; }
    glow(m, 1.8, |m| m.blob([c[0], c[1] + 0.23, c[2]], [0.018, 0.045, 0.018], 6, hex(0xffc860), 0.0, 1));
}
fn table(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, w: f32, d: f32, h: f32) {
    m.with(PLANKS).cube([c[0], c[1] + h - 0.08, c[2]], [w, 0.08, d], wood());
    m.cube([c[0], c[1] + h - 0.19, c[2]], [w - 0.2, 0.11, d - 0.2], mul(wood(), 0.8));
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.0f32)] {
        m.tube(&[([c[0] + x * (w * 0.5 - 0.11), c[1], c[2] + z * (d * 0.5 - 0.11)], 0.045), ([c[0] + x * (w * 0.5 - 0.12), c[1] + h * 0.5, c[2] + z * (d * 0.5 - 0.12)], 0.065), ([c[0] + x * (w * 0.5 - 0.13), c[1] + h - 0.1, c[2] + z * (d * 0.5 - 0.13)], 0.05)], 6, mul(wood(), 0.85), 0.0, 1);
    }
    b.push(Bx::span([c[0] - w * 0.5, c[1], c[2] - d * 0.5], [c[0] + w * 0.5, c[1] + h, c[2] + d * 0.5]));
}
fn chair(m: &mut Mesh, c: V3, yaw: f32) {
    let mut q = Mesh::default();
    q.mat = PLANKS;
    let w = hex(0x7b5234);
    q.cube([0., 0.44, 0.], [0.46, 0.05, 0.44], w);
    for (x, z) in [(-0.19, 0.18), (0.19, 0.18)] { q.tube(&[([x, 0., z], 0.026), ([x, 0.45, z], 0.028)], 5, w, 0., 1); }
    for x in [-0.2f32, 0.2] { q.tube(&[([x, 0., -0.2], 0.026), ([x, 0.5, -0.19], 0.028), ([x * 1.05, 1.02, -0.28], 0.026)], 5, w, 0., 1); }
    for y in [0.62f32, 0.78, 0.93] { q.cube([0., y, -0.2 - (y - 0.5) * 0.15], [0.42, 0.08, 0.03], w); }
    m.add(&q, Xf::yaw(c, yaw, [1.; 3]));
}
fn stool(m: &mut Mesh, c: V3) {
    let w = hex(0x83593a);
    m.with(PLANKS).tube(&[(add(c, [0., 0.42, 0.]), 0.19), (add(c, [0., 0.47, 0.]), 0.2), (add(c, [0., 0.475, 0.]), 0.01)], 10, w, 0.0, 1);
    for a in [0.3f32, 2.4, 4.5] { m.tube(&[(add(c, [a.cos() * 0.2, 0., a.sin() * 0.2]), 0.024), (add(c, [a.cos() * 0.11, 0.43, a.sin() * 0.11]), 0.026)], 5, w, 0., 1); }
}
pub fn bench(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, yaw: f32) {
    let mut q = Mesh::default();
    q.mat = PLANKS;
    q.cube([0., 0.42, 0.], [1.7, 0.08, 0.42], wood());
    for x in [-0.65f32, 0.65] { q.cube([x, 0., 0.], [0.1, 0.42, 0.36], mul(wood(), 0.8)); }
    m.add(&q, Xf::yaw(c, yaw, [1.; 3]));
    let (a, d) = if yaw.sin().abs() > 0.7 { (0.2, 0.85) } else { (0.85, 0.2) };
    b.push(Bx::span([c[0] - a, c[1], c[2] - d], [c[0] + a, c[1] + 0.5, c[2] + d]));
}
pub fn barrel(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, s: f32) {
    let (w, i) = (hex(0x8c5f3a), hex(0x4a4648));
    let mut q = Mesh::default();
    q.with(PLANKS).lathe(&[(0.30, 0., w, 0.), (0.36, 0.22, w, 0.), (0.385, 0.45, w, 0.), (0.36, 0.68, w, 0.), (0.30, 0.9, w, 0.), (0.28, 0.9, mul(w, 0.7), 0.), (0.27, 0.86, mul(w, 0.8), 0.), (0.0, 0.86, mul(w, 0.8), 0.)], 14, 0., 1);
    for (y, r) in [(0.16f32, 0.352f32), (0.72, 0.354)] { q.with(PLAIN).lathe(&[(r, y - 0.03, i, 0.), (r + 0.015, y, i, 0.), (r, y + 0.03, i, 0.)], 14, 0., 1); }
    m.add(&q, Xf::at(c).scaled(s));
    b.push(Bx::span([c[0] - 0.33 * s, c[1], c[2] - 0.33 * s], [c[0] + 0.33 * s, c[1] + 0.9 * s, c[2] + 0.33 * s]));
}
pub fn crate_(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, s: f32, yaw: f32) {
    let mut q = Mesh::default();
    q.with(PLANKS).cube([0.; 3], [s * 0.94, s * 0.94, s * 0.94], hex(0x9c7348));
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.0f32)] { q.cube([x * s * 0.46, 0., z * s * 0.46], [0.09, s, 0.09], hex(0x7d5836)); }
    for z in [-1.0f32, 1.0] { q.cube([0., s * 0.9, z * s * 0.46], [s, 0.09, 0.09], hex(0x7d5836)); q.cube([z * s * 0.46, s * 0.9, 0.], [0.09, 0.09, s], hex(0x7d5836)); }
    m.add(&q, Xf::yaw(c, yaw, [1.; 3]));
    b.push(Bx::span([c[0] - s * 0.5, c[1], c[2] - s * 0.5], [c[0] + s * 0.5, c[1] + s, c[2] + s * 0.5]));
}
fn leaves(m: &mut Mesh, c: V3, r: f32, n: usize, col: C3, bloom: Option<C3>, seed: u32) {
    let s = m.pos.len();
    kit::posy(m, add(c, [0., r * 0.25, 0.]), [r * 0.8, r * 0.8, r * 0.8], n / 2, bloom, 0, seed);
    let k = mul(col, 1.0 / kit::leaf()[1]);
    for q in s..m.pos.len() { if m.col[q][1] > m.col[q][0] { for e in 0..3 { m.col[q][e] *= 0.4 + 0.6 * k[e] / k[1]; } } }
}
pub fn pot(m: &mut Mesh, c: V3, s: f32, seed: u32) {
    let t = [hex(0xb0603e), hex(0x49677f), hex(0x8f7a55)][seed as usize % 3];
    let mut q = Mesh::default();
    q.lathe(&[(0.13, 0., t, 0.), (0.22, 0.12, t, 0.), (0.25, 0.28, t, 0.), (0.19, 0.40, t, 0.), (0.24, 0.44, mul(t, 1.1), 0.), (0.2, 0.43, mul(t, 0.5), 0.), (0.0, 0.40, hex(0x3a2a1c), 0.)], 14, 0.03, seed);
    leaves(&mut q, [0., 0.4, 0.], 0.42, 22, hex(0x5a8a3c), if seed % 3 != 1 { Some([hex(0xe0607a), hex(0xb48ae0), hex(0xf0c050)][seed as usize % 3]) } else { None }, seed);
    m.add(&q, Xf::yaw(c, seed as f32, [s; 3]));
}
fn flower_box(m: &mut Mesh, c: V3, w: f32, seed: u32) {
    m.with(PLANKS).cube(c, [w, 0.2, 0.24], hex(0x7a5335));
    for k in 0..4 { leaves(m, [c[0] + (k as f32 / 3.0 - 0.5) * w * 0.8, c[1] + 0.18, c[2]], 0.26, 10, hex(0x5f9440), Some([hex(0xe84a52), hex(0xf6d25a), hex(0xf2f0e6), hex(0xd070c0)][(seed as usize + k) % 4]), seed + k as u32); }
}
fn bunch(m: &mut Mesh, c: V3, seed: u32) {
    let col = [hex(0x6f8a3e), hex(0xa86a8a), hex(0xd8c89a), hex(0x8a3f2c), hex(0x9a8a40)][seed as usize % 5];
    let l = 0.42;
    m.with(PLAIN).tube(&[(c, 0.012), (add(c, [0., -0.2, 0.]), 0.02)], 4, hex(0xb59a6a), 0., 1);
    for k in 0..7 { let a = k as f32 * 0.9; m.tube(&[(add(c, [0., -0.18, 0.]), 0.02), (add(c, [a.cos() * 0.07, -0.18 - l * 0.6, a.sin() * 0.07]), 0.045), (add(c, [a.cos() * 0.09, -0.18 - l, a.sin() * 0.09]), 0.006)], 5, mul(col, 0.8 + 0.06 * k as f32), 0.3, seed + k as u32); }
}
fn books(m: &mut Mesh, a: V3, u: V3, len: f32, seed: u32) {
    let mut g = Rng::new(seed);
    let n = cross(u, [0., 1., 0.]);
    let mut t = 0.03;
    m.with(PLAIN);
    while t < len - 0.08 {
        let (w, h) = (g.range(0.035, 0.075), g.range(0.20, 0.30));
        if g.f() < 0.10 { t += g.range(0.08, 0.2); continue; }
        let c = [hex(0x8a3a34), hex(0x2f5a6e), hex(0xb58a42), hex(0x4f6a3c), hex(0x6a4a72), hex(0xd8c49a), hex(0x3a3f5a)][g.u() as usize % 7];
        let p = add(a, mul(u, t + w * 0.5));
        let dp = g.range(0.16, 0.21);
        let q = add(p, mul(n, dp * 0.5));
        m.cube(q, [w * u[0].abs() + dp * n[0].abs(), h, w * u[2].abs() + dp * n[2].abs()], c);
        t += w + 0.004;
    }
}
fn bottles(m: &mut Mesh, a: V3, u: V3, len: f32, seed: u32) {
    let mut g = Rng::new(seed);
    let n = cross(u, [0., 1., 0.]);
    let mut t = 0.12;
    while t < len - 0.1 {
        let c = [hex(0x4fb0a0), hex(0xd8604a), hex(0x7a6ad0), hex(0xe0b040), hex(0x60a84a), hex(0xc070b0)][g.u() as usize % 6];
        let (r, h) = (g.range(0.045, 0.08), g.range(0.09, 0.16));
        let mut q = Mesh::default();
        q.lathe(&[(r * 0.8, 0., c, 0.), (r, h * 0.35, c, 0.), (r * 0.9, h * 0.8, c, 0.), (r * 0.35, h, mul(c, 1.2), 0.), (r * 0.33, h * 1.5, mul(c, 1.2), 0.), (r * 0.4, h * 1.52, hex(0xb08a5a), 0.), (0.0, h * 1.7, hex(0xb08a5a), 0.)], 8, 0.0, 1);
        for u in &mut q.uv2 { u[0] = 0.22; }
        m.add(&q, Xf::at(add(add(a, mul(u, t)), mul(n, 0.12))));
        t += r * 2.0 + g.range(0.03, 0.12);
    }
}
/// Shelf against a wall: `a` is its foot at the wall, `u` runs along it, u x up points into the room.
fn shelf(m: &mut Mesh, b: &mut Vec<Bx>, a: V3, u: V3, len: f32, rows: usize, potions: bool, seed: u32) {
    let n = cross(u, [0., 1., 0.]);
    let c = hex(0x72492e);
    let at = |t: f32, y: f32, d: f32| add(add(a, mul(u, t)), [n[0] * d, y, n[2] * d]);
    let gap = 0.42;
    let top = 0.12 + gap * rows as f32;
    m.with(PLANKS);
    bar(m, at(0., 0., 0.), at(0.05, top, 0.30), c);
    bar(m, at(len - 0.05, 0., 0.), at(len, top, 0.30), c);
    bar(m, at(0., 0., 0.), at(len, top, 0.02), mul(c, 0.55));
    for r in 0..=rows {
        let y = 0.08 + gap * r as f32;
        bar(m, at(0., y, 0.), at(len, y + 0.04, 0.31), c);
        if r == rows { continue; }
        let base = at(0.05, y + 0.04, 0.03);
        if potions && r > 0 { bottles(m, base, u, len - 0.1, seed + r as u32 * 3) } else { books(m, base, u, len - 0.1, seed + r as u32 * 3) }
        m.with(PLANKS);
    }
    b.push(Bx::span(at(0., 0., 0.), at(len, top, 0.31)));
}
/// Stone hearth on the left wall (-X), burning.
fn hearth(m: &mut Mesh, b: &mut Vec<Bx>, x: f32, z: f32, top: f32, cauldron: bool) {
    let s = hex(0xb9a88e);
    m.with(STONES);
    for q in [-0.85f32, 0.85] { m.cube([x + 0.32, FLOOR, z + q], [0.64, 1.25, 0.34], s); }
    m.cube([x + 0.32, FLOOR + 1.25, z], [0.72, 0.32, 2.1], mul(s, 1.05));
    m.cube([x + 0.24, FLOOR + 1.57, z], [0.48, top - 1.57 - FLOOR, 1.3], s);
    m.cube([x + 0.40, FLOOR, z], [0.9, 0.09, 1.9], mul(s, 0.8));
    m.with(PLAIN).quad([x + 0.02, FLOOR, z + 0.7], [x + 0.02, FLOOR, z - 0.7], [x + 0.02, FLOOR + 1.3, z - 0.7], [x + 0.02, FLOOR + 1.3, z + 0.7], hex(0x1c1412), G0);
    for (k, a) in [0.5f32, -0.4, 0.1].into_iter().enumerate() { m.tube(&[([x + 0.18 + 0.1 * k as f32, FLOOR + 0.14 + 0.05 * k as f32, z - 0.4], 0.06), ([x + 0.35 + a * 0.2, FLOOR + 0.16, z + 0.4], 0.055)], 6, hex(0x4a2f20), 0.2, k as u32); }
    glow(m, 2.2, |m| for k in 0..7 {
        let q = (k as f32 / 6.0 - 0.5) * 0.7;
        let h = 0.34 * (1.0 - q * q * 3.0) + 0.10 * (k % 2) as f32;
        m.tube(&[([x + 0.3, FLOOR + 0.14, z + q], 0.07), ([x + 0.3 + 0.03 * (k % 3) as f32, FLOOR + 0.14 + h * 0.6, z + q + 0.02], 0.055), ([x + 0.29, FLOOR + 0.18 + h, z + q], 0.004)], 6, if k % 2 == 0 { hex(0xff9a38) } else { hex(0xffd060) }, 0.25, k as u32);
    });
    // mantelpiece
    candle(m, [x + 0.34, FLOOR + 1.57, z + 0.85]);
    pot(m, [x + 0.34, FLOOR + 1.57, z - 0.85], 0.5, 1);
    if cauldron {
        let i = hex(0x35333a);
        let mut q = Mesh::default();
        q.lathe(&[(0.05, 0., i, 0.), (0.22, 0.06, i, 0.), (0.29, 0.22, i, 0.), (0.23, 0.38, i, 0.), (0.27, 0.41, i, 0.), (0.2, 0.36, hex(0x6a4a2a), 0.), (0., 0.36, hex(0x7a5a30), 0.)], 14, 0., 1);
        m.add(&q, Xf::at([x + 0.38, FLOOR + 0.48, z]));
        m.tube(&[([x + 0.38, FLOOR + 0.9, z - 0.26], 0.012), ([x + 0.38, FLOOR + 1.15, z], 0.012), ([x + 0.38, FLOOR + 0.9, z + 0.26], 0.012)], 4, i, 0., 1);
    }
    b.push(Bx::span([x, 0., z - 1.05], [x + 0.75, top, z + 1.05]));
}
fn bed(m: &mut Mesh, b: &mut Vec<Bx>, c: V3, col: C3) {
    let w = hex(0x7a5032);
    m.with(PLANKS).cube([c[0], c[1] + 0.22, c[2]], [1.15, 0.2, 2.05], w);
    m.cube([c[0], c[1], c[2] - 1.0], [1.2, 1.15, 0.1], w);
    m.cube([c[0], c[1], c[2] + 1.0], [1.2, 0.62, 0.1], w);
    m.with(PLAIN).blob([c[0], c[1] + 0.47, c[2] + 0.1], [0.56, 0.13, 0.92], 14, hex(0xf2ead8), 0.06, 3);
    m.with(WEAVE).blob([c[0], c[1] + 0.50, c[2] + 0.28], [0.61, 0.15, 0.76], 16, col, 0.10, 4);
    m.with(PLAIN).blob([c[0], c[1] + 0.60, c[2] - 0.72], [0.38, 0.11, 0.2], 10, hex(0xfaf4e6), 0.12, 5);
    b.push(Bx::span([c[0] - 0.6, c[1], c[2] - 1.05], [c[0] + 0.6, c[1] + 0.62, c[2] + 1.05]));
}
fn rug(m: &mut Mesh, c: V3, w: f32, d: f32, col: C3) {
    m.with(WEAVE).cube([c[0], FLOOR, c[2]], [w, 0.02, d], col);
    m.with(PLAIN).cube([c[0], FLOOR, c[2]], [w + 0.14, 0.014, d + 0.14], mul(hex(0xe0c890), 0.9));
}
fn plate(m: &mut Mesh, c: V3, food: u32) {
    let p = hex(0xd8cbb0);
    let mut q = Mesh::default();
    q.lathe(&[(0.06, 0., p, 0.), (0.13, 0.025, p, 0.), (0.12, 0.022, mul(p, 0.85), 0.), (0., 0.012, p, 0.)], 12, 0., 1);
    match food % 4 {
        0 => q.blob([0., 0.055, 0.], [0.10, 0.055, 0.065], 9, hex(0xc98a45), 0.15, 2),
        1 => for k in 0..5 { let a = k as f32 * 1.25; q.blob([a.cos() * 0.05, 0.045, a.sin() * 0.05], [0.035; 3], 6, hex(0xc03a3a), 0.05, k); },
        2 => q.cube([0., 0.02, 0.], [0.13, 0.07, 0.09], hex(0xf0cf6a)),
        _ => {}
    }
    m.add(&q, Xf::yaw(c, food as f32 * 0.9, [1.; 3]));
}
fn mug(m: &mut Mesh, c: V3) {
    let w = hex(0x9a6a40);
    let mut q = Mesh::default();
    q.lathe(&[(0.045, 0., w, 0.), (0.05, 0.12, w, 0.), (0.04, 0.12, w, 0.), (0.038, 0.10, hex(0xf6ecd0), 0.), (0., 0.105, hex(0xf6ecd0), 0.)], 9, 0., 1);
    q.tube(&[([0.045, 0.10, 0.], 0.009), ([0.085, 0.085, 0.], 0.009), ([0.085, 0.045, 0.], 0.009), ([0.045, 0.03, 0.], 0.009)], 4, w, 0., 1);
    m.add(&q, Xf::at(c));
}
fn picture(m: &mut Mesh, c: V3, u: V3, w: f32, h: f32, seed: u32) {
    // `u` runs as on the outer face; the painting looks into the room
    let u = mul(u, -1.0);
    let n = cross(u, [0., 1., 0.]);
    let r = mul(u, w * 0.5);
    m.with(PLANKS);
    bar(m, sub(sub(c, r), [0.; 3]), add(add(add(c, r), [0., h, 0.]), mul(n, 0.04)), hex(0x8a6236));
    let i = |a: f32, y0: f32, y1: f32, col: C3, m: &mut Mesh, dd: f32| {
        let q = add(c, mul(n, dd));
        let r = mul(u, a * 0.5);
        m.with(PLAIN).quad(add(sub(q, r), [0., y0, 0.]), add(add(q, r), [0., y0, 0.]), add(add(q, r), [0., y1, 0.]), add(sub(q, r), [0., y1, 0.]), col, G0);
    };
    let pal = [[0x7ec0d8, 0x5a8a4a, 0x3a5a7a], [0xe8a860, 0x7a4a6a, 0x3a3050], [0xe0d2a0, 0xb09058, 0x806040]][seed as usize % 3];
    i(w - 0.12, 0.06, h - 0.06, hex(pal[0]), m, 0.045);
    i(w - 0.12, 0.06, h * 0.45, hex(pal[1]), m, 0.05);
    i((w - 0.12) * 0.5, h * 0.3, h * 0.65, hex(pal[2]), m, 0.055);
}
fn scroll(m: &mut Mesh, c: V3, yaw: f32) {
    let (s, k) = yaw.sin_cos();
    m.with(PLAIN).tube(&[(add(c, [-0.17 * k, 0.025, 0.17 * s]), 0.026), (add(c, [0.17 * k, 0.025, -0.17 * s]), 0.026)], 7, hex(0xe9dab2), 0.05, 1);
}

/// Fills a room of half size (x, z). Returns two lamps: local position and reach.
fn furnish(k: usize, m: &mut Mesh, b: &mut Vec<Bx>, x: f32, z: f32) -> [[f32; 4]; 2] {
    let f = FLOOR;
    let top = if DIM[k].2 > 4.0 { 2.95 } else { DIM[k].2 };
    match k {
        0 => {
            // one room for everything: fire, table, straw bed
            hearth(m, b, -x, -1.7, top, true);
            table(m, b, [-0.5, f, 0.6], 1.6, 0.8, 0.76);
            bench(m, b, [-0.5, f, 1.35], 0.0); stool(m, [-0.6, f, -0.15]);
            let t = f + 0.76;
            plate(m, [-0.9, t, 0.65], 0); mug(m, [-0.4, t, 0.75]); mug(m, [-0.1, t, 0.5]); candle(m, [-0.5, t, 0.5]);
            bed(m, b, [x - 0.75, f, -z + 1.2], hex(0x8a7a5a));
            chest(m, b, [x - 0.75, f, -z + 2.65]);
            barrel(m, b, [-x + 0.45, f, z - 0.5], 0.85); sack(m, [-x + 1.15, f, z - 0.42], 1); sack(m, [-x + 0.5, f, z - 1.25], 2);
            broom(m, [x - 0.12, f, 0.75]);
            firewood(m, b, [-x + 0.45, f, -0.15]);
            [[-x + 0.7, 0.9, -1.7, 5.6], [-0.5, 1.3, 0.5, 3.6]]
        }
        7 => {
            // a craftsman's plain ground floor: bench, tools, stores, a ladder up
            hearth(m, b, -x, -1.4, top, false);
            table(m, b, [1.2, f, -z + 0.75], 2.6, 0.8, 0.84);
            for q in 0..5 { m.with(PLAIN).cube([0.3 + 0.45 * q as f32, 1.35, -z + 0.03], [0.05, 0.4 + 0.06 * (q % 3) as f32, 0.04], hex(0x6a4a30)); m.cube([0.3 + 0.45 * q as f32, 1.7 + 0.06 * (q % 3) as f32, -z + 0.05], [0.18, 0.09, 0.05], hex(0x6c7074)); }
            candle(m, [2.0, f + 0.84, -z + 0.7]); mug(m, [0.4, f + 0.84, -z + 0.8]);
            stool(m, [1.2, f, -z + 1.7]);
            table(m, b, [0.9, f, 1.2], 1.3, 0.8, 0.76);
            stool(m, [0.0, f, 1.2]); stool(m, [1.8, f, 1.3]);
            plate(m, [0.7, f + 0.76, 1.2], 0); plate(m, [1.2, f + 0.76, 1.1], 3); candle(m, [0.95, f + 0.76, 1.35]);
            for (q, p) in [[x - 0.45, f, z - 0.5], [x - 0.45, f, z - 1.3]].into_iter().enumerate() { barrel(m, b, p, 0.95 - 0.1 * q as f32); }
            sack(m, [-x + 0.5, f, z - 0.5], 3); sack(m, [-x + 1.1, f, z - 0.45], 4); crate_(m, b, [-x + 0.5, f, z - 1.4], 0.65, 0.1);
            for q in [-0.22f32, 0.22] { m.with(PLANKS).tube(&[([x - 1.0, f, -0.4 + q], 0.04), ([x - 0.15, 2.9, -0.4 + q], 0.04)], 5, wood(), 0., 1); }
            for q in 1..8 { let t = q as f32 / 8.0; m.cube([x - 1.0 + 0.85 * t, f + 2.7 * t, -0.4], [0.05, 0.04, 0.46], wood()); }
            [[-x + 0.7, 0.9, -1.4, 5.4], [1.6, 1.4, -z + 0.9, 4.2]]
        }
        1 => {
            // the mapmaker's study: slanted desk by the window, walls of books and instruments
            hearth(m, b, -x, -2.4, top, false);
            rug(m, [0.6, f, 0.2], 3.0, 2.4, hex(0x37607a));
            table(m, b, [1.9, f, 0.4], 0.95, 2.1, 0.78);
            let t = f + 0.78;
            let mut map = Mesh::default();
            map.with(PLANKS).cube([0., 0., 0.], [0.85, 0.03, 1.25], hex(0x9a6e45));
            map.with(PLAIN).cube([0., 0.03, 0.], [0.78, 0.008, 1.18], hex(0xe6cf92));
            for (q, (a, w)) in [(-0.2f32, 0.5f32), (0.05, 0.7), (0.25, 0.35)].into_iter().enumerate() { map.cube([a, 0.036, 0.1 * q as f32 - 0.1], [0.012, 0.006, w], hex(0x9a7a4a)); map.cube([a * 0.7, 0.036, 0.2 - 0.2 * q as f32], [w * 0.5, 0.006, 0.012], hex(0xb0864a)); }
            m.add(&map, Xf { x: [0.86, 0.5, 0.], y: [-0.5, 0.86, 0.], z: [0., 0., 1.], o: [1.95, t + 0.2, 0.25] });
            for (q, a) in [(1.0f32, 0.4f32), (1.2, 1.2), (1.05, 2.2)] { scroll(m, [1.75, t, q], a); }
            candle(m, [1.6, t, -0.5]); books(m, [2.25, t, 1.35], [0., 0., -1.0], 0.35, 77);
            chair(m, [0.95, f, 0.3], PI * 0.5);
            globe(m, b, [-1.2, f, 1.6]);
            shelf(m, b, [-1.6, f, -z], [1., 0., 0.], 2.6, 6, false, 31);
            shelf(m, b, [1.1, f, -z], [1., 0., 0.], 2.4, 6, false, 57);
            shelf(m, b, [x, f, -z + 3.3], [0., 0., -1.0], 1.0, 5, true, 41);
            chest(m, b, [-x + 0.8, f, 0.3]);
            telescope(m, [x - 0.8, f, z - 0.9]);
            crate_(m, b, [-x + 0.5, f, z - 0.6], 0.6, 0.2);
            for q in 0..5 { let a = q as f32 * 1.3; m.with(PLAIN).tube(&[([-x + 0.5 + a.cos() * 0.12, f + 0.4, z - 0.6 + a.sin() * 0.12], 0.03), ([-x + 0.5 + a.cos() * 0.22, f + 1.1, z - 0.6 + a.sin() * 0.22], 0.03)], 6, hex(0xe8d8ae), 0., 1); }
            picture(m, [-x, 1.4, -1.0], [0., 0., 1.0], 1.1, 0.8, 2);
            stool(m, [-0.3, f, -1.0]);
            [[-x + 0.7, 0.9, -2.4, 5.4], [1.6, 1.25, -0.4, 4.4]]
        }
        2 => {
            hearth(m, b, -x, -1.6, top, true);
            // bar with kegs behind it
            table(m, b, [1.6, f, -z + 1.7], 4.2, 0.6, 1.05);
            m.with(PLANKS).cube([1.6, f, -z + 1.95], [4.1, 0.95, 0.06], hex(0x6a452c));
            for q in 0..4 { keg(m, [0.4 + q as f32 * 0.95, f + 0.12, -z + 0.45]); }
            b.push(Bx::span([-0.1, 0., -z], [3.8, 1.4, -z + 0.8]));
            shelf(m, b, [-1.9, f, -z], [1., 0., 0.], 1.6, 5, true, 71);
            for q in 0..5 { mug(m, [0.1 + q as f32 * 0.62, f + 1.05, -z + 1.65 + 0.08 * (q % 2) as f32]); }
            for (n, (tx, tz)) in [(-1.7f32, 1.4f32), (1.9, 1.7), (2.7, -0.7)].into_iter().enumerate() {
                table(m, b, [tx, f, tz], 1.1, 1.1, 0.76);
                for q in 0..4 { let a = q as f32 * PI * 0.5 + 0.3; stool(m, [tx + a.cos() * 0.88, f, tz + a.sin() * 0.88]); }
                let t = f + 0.76;
                candle(m, [tx, t, tz]); plate(m, [tx - 0.3, t, tz + 0.2], n as u32); plate(m, [tx + 0.28, t, tz - 0.22], n as u32 + 2); mug(m, [tx + 0.3, t, tz + 0.25]); mug(m, [tx - 0.2, t, tz - 0.3]);
            }
            rug(m, [0.0, f, 2.9], 1.5, 2.0, hex(0x8a3a3a));
            barrel(m, b, [-x + 0.5, f, z - 0.55], 1.0); barrel(m, b, [-x + 0.5, f, 0.75], 0.9);
            // antlers and a shield over the hearth
            picture(m, [x, 1.4, -1.6], [0., 0., -1.0], 1.0, 0.7, 1);
            pot(m, [x - 0.4, f, z - 0.4], 1.0, 2);
            chandelier(m, [0.2, top - 0.23, 0.6]);
            [[-x + 0.7, 0.9, -1.6, 6.2], [0.2, 2.2, 0.6, 5.6]]
        }
        _ => {
            // alchemist: cauldron, rows of bottles, herbs drying from the beams
            hearth(m, b, -x, -0.8, top, true);
            rug(m, [0.4, f, 0.4], 2.0, 2.0, hex(0x5a3f78));
            table(m, b, [x - 0.55, f, -0.4], 0.8, 2.2, 0.82);
            let t = f + 0.82;
            bottles(m, [x - 0.2, t, 0.6], [0., 0., -1.0], 1.9, 91);
            books(m, [x - 0.65, t, -1.05], [0., 0., -1.0], 0.3, 14);
            candle(m, [x - 0.75, t, 0.35]); scroll(m, [x - 0.7, t, -0.3], 0.5);
            shelf(m, b, [-x + 0.2, f, -z], [1., 0., 0.], 2.3, 6, true, 101);
            shelf(m, b, [0.0, f, -z], [1., 0., 0.], 2.6, 6, false, 113);
            stool(m, [x - 1.3, f, -0.4]);
            crystal_ball(m, b, [0.3, f, 0.5]);
            for (n, a) in [-2.2f32, -1.2, -0.2, 0.9, 1.9].into_iter().enumerate() { bunch(m, [a, 2.72, if n % 2 == 0 { 0.9 } else { -1.8 }], n as u32); }
            sack(m, [-x + 0.5, f, z - 0.5], 3); crate_(m, b, [-x + 0.5, f, 1.6], 0.55, 0.1); pot(m, [-x + 0.5, f + 0.55, 1.6], 0.8, 1);
            pot(m, [x - 0.4, f, z - 0.45], 1.1, 3);
            picture(m, [x, 1.5, 2.6], [0., 0., -1.0], 0.7, 0.9, 1);
            [[-x + 0.7, 0.9, -0.8, 5.2], [x - 0.75, 1.3, 0.2, 4.0]]
        }
    }
}
fn chest(m: &mut Mesh, b: &mut Vec<Bx>, c: V3) {
    m.with(PLANKS).cube(c, [0.95, 0.42, 0.55], hex(0x7d5233));
    m.tube(&[(add(c, [-0.475, 0.42, 0.]), 0.26), (add(c, [0.475, 0.42, 0.]), 0.26)], 12, hex(0x8a5c39), 0., 1);
    for x in [-0.34f32, 0.0, 0.34] { m.with(PLAIN).tube(&[(add(c, [x - 0.03, 0.42, 0.]), 0.272), (add(c, [x + 0.03, 0.42, 0.]), 0.272)], 12, hex(0xb08a44), 0., 1); m.cube(add(c, [x, 0., 0.]), [0.06, 0.42, 0.575], hex(0xb08a44)); }
    b.push(Bx::span(add(c, [-0.48, 0., -0.28]), add(c, [0.48, 0.65, 0.28])));
}
fn firewood(m: &mut Mesh, b: &mut Vec<Bx>, c: V3) {
    m.mat = PLANKS;
    for k in 0..14 { let (i, j) = (k % 5, k / 5); m.tube(&[(add(c, [-0.35, 0.08 + 0.14 * j as f32, -0.32 + 0.15 * i as f32 + 0.07 * (j % 2) as f32]), 0.07), (add(c, [0.35, 0.08 + 0.14 * j as f32, -0.32 + 0.15 * i as f32 + 0.07 * (j % 2) as f32]), 0.065)], 6, mul(hex(0x7a5638), 0.8 + 0.08 * (k % 4) as f32), 0.15, k as u32); }
    b.push(Bx::span(add(c, [-0.4, 0., -0.4]), add(c, [0.4, 0.5, 0.4])));
}
fn sack(m: &mut Mesh, c: V3, seed: u32) {
    m.with(PLAIN).blob(add(c, [0., 0.27, 0.]), [0.27, 0.32, 0.24], 12, hex(0xc4a877), 0.25, seed);
    m.tube(&[(add(c, [0., 0.52, 0.]), 0.09), (add(c, [0.02, 0.6, 0.]), 0.05), (add(c, [0.05, 0.7, 0.]), 0.1)], 8, hex(0xb89a68), 0.3, seed);
}
fn broom(m: &mut Mesh, c: V3) {
    m.with(PLAIN).tube(&[(add(c, [0.02, 1.5, 0.]), 0.018), (add(c, [-0.12, 0.4, 0.]), 0.02)], 6, hex(0x8a6240), 0., 1);
    for k in 0..9 { let a = k as f32 * 0.7; m.tube(&[(add(c, [-0.12, 0.45, 0.]), 0.02), (add(c, [-0.16 + a.cos() * 0.10, 0.02, a.sin() * 0.10]), 0.018)], 4, hex(0xd0a858), 0.2, k); }
}
fn globe(m: &mut Mesh, b: &mut Vec<Bx>, c: V3) {
    m.with(PLAIN).blob(add(c, [0., 0.95, 0.]), [0.3; 3], 18, hex(0x4f93a8), 0.02, 3);
    for k in 0..6 { let a = k as f32 * 1.1; m.blob(add(c, [a.cos() * 0.2, 0.95 + 0.12 * (a * 2.0).sin(), a.sin() * 0.2]), [0.13, 0.12, 0.13], 8, hex(0xb8a45a), 0.4, k); }
    let ring: Vec<(V3, f32)> = (0..=20).map(|k| { let a = k as f32 / 20.0 * TAU; (add(c, [a.cos() * 0.36, 0.95 + a.sin() * 0.36, 0.0]), 0.014) }).collect();
    m.tube(&ring, 5, hex(0xc09a4a), 0., 1);
    m.with(PLANKS).tube(&[(add(c, [0., 0.6, 0.]), 0.03), (add(c, [0., 0.1, 0.]), 0.045)], 7, wood(), 0., 1);
    for a in [0.2f32, 2.3, 4.4] { m.tube(&[(add(c, [0., 0.16, 0.]), 0.035), (add(c, [a.cos() * 0.3, 0.0, a.sin() * 0.3]), 0.03)], 5, wood(), 0., 1); }
    b.push(Bx::span(add(c, [-0.3, 0., -0.3]), add(c, [0.3, 1.3, 0.3])));
}
fn telescope(m: &mut Mesh, c: V3) {
    m.with(PLAIN).tube(&[(add(c, [0.35, 1.65, 0.45]), 0.075), (add(c, [0.0, 1.35, 0.0]), 0.06), (add(c, [-0.02, 1.33, -0.02]), 0.045), (add(c, [-0.28, 1.1, -0.36]), 0.04)], 10, hex(0xc09445), 0., 1);
    for a in [0.4f32, 2.5, 4.6] { m.with(PLANKS).tube(&[(add(c, [0., 1.34, 0.]), 0.022), (add(c, [a.cos() * 0.42, 0., a.sin() * 0.42]), 0.022)], 5, wood(), 0., 1); }
}
fn keg(m: &mut Mesh, c: V3) {
    let w = hex(0x8c5f3a);
    m.with(PLANKS).tube(&[(add(c, [0., 0.35, -0.38]), 0.28), (add(c, [0., 0.35, -0.15]), 0.34), (add(c, [0., 0.35, 0.15]), 0.34), (add(c, [0., 0.35, 0.38]), 0.28), (add(c, [0., 0.35, 0.36]), 0.02)], 14, w, 0., 1);
    m.cube(add(c, [0., -0.05, 0.]), [0.6, 0.12, 0.6], mul(w, 0.7));
    m.with(PLAIN).tube(&[(add(c, [0., 0.2, 0.38]), 0.02), (add(c, [0., 0.2, 0.50]), 0.02), (add(c, [0., 0.13, 0.50]), 0.015)], 5, hex(0xc09a4a), 0., 1);
}
fn chandelier(m: &mut Mesh, c: V3) {
    m.with(PLAIN).tube(&[(c, 0.015), (add(c, [0., -0.35, 0.]), 0.015)], 4, hex(0x3a3638), 0., 1);
    let ring: Vec<(V3, f32)> = (0..=16).map(|k| { let a = k as f32 / 16.0 * TAU; (add(c, [a.cos() * 0.5, -0.45, a.sin() * 0.5]), 0.035) }).collect();
    m.with(PLANKS).tube(&ring, 6, wood(), 0., 1);
    for k in 0..6 { let a = k as f32 / 6.0 * TAU; candle(m, add(c, [a.cos() * 0.5, -0.42, a.sin() * 0.5])); m.tube(&[(add(c, [0., -0.3, 0.]), 0.01), (add(c, [a.cos() * 0.5, -0.45, a.sin() * 0.5]), 0.01)], 4, hex(0x3a3638), 0., 1); }
}
fn crystal_ball(m: &mut Mesh, b: &mut Vec<Bx>, c: V3) {
    m.with(WEAVE).lathe(&[(0.5, 0., hex(0x5a3f88), 0.), (0.44, 0.35, hex(0x5a3f88), 0.), (0.42, 0.7, hex(0x6a4f98), 0.), (0.0, 0.72, hex(0x6a4f98), 0.)], 14, 0.08, 4);
    let n = m.pos.len();
    for p in &mut m.pos[n - 60..] { *p = add(*p, c); }
    m.with(PLAIN).tube(&[(add(c, [0., 0.71, 0.]), 0.09), (add(c, [0., 0.78, 0.]), 0.06)], 10, hex(0xb08a44), 0., 1);
    glow(m, 0.7, |m| m.blob(add(c, [0., 0.90, 0.]), [0.14; 3], 16, hex(0x9ad0f0), 0., 1));
    b.push(Bx::span(add(c, [-0.45, 0., -0.45]), add(c, [0.45, 0.75, 0.45])));
}

// ------------------------------------------------------------------ streets

pub fn lamp_post() -> Mesh {
    let mut m = Mesh::default();
    let i = hex(0x34363e);
    m.lathe(&[(0.2, 0., i, 0.), (0.16, 0.2, i, 0.), (0.07, 0.35, i, 0.), (0.05, 2.6, i, 0.), (0.09, 2.7, i, 0.), (0.0, 2.75, i, 0.)], 10, 0., 1);
    m.tube(&[([0., 2.6, 0.], 0.03), ([0.25, 2.95, 0.], 0.028), ([0.5, 2.9, 0.], 0.025)], 6, i, 0., 1);
    lantern_box(&mut m, [0.5, 2.42, 0.]);
    m
}
pub fn stall(seed: u32) -> Mesh {
    let mut m = Mesh::default();
    let mut b = vec![];
    table(&mut m, &mut b, [0., 0., 0.], 2.6, 1.0, 0.9);
    for (x, z) in [(-1.4, -0.7), (1.4, -0.7), (-1.4, 0.7), (1.4, 0.7f32)] { m.with(PLANKS).tube(&[([x, 0., z], 0.045), ([x, 2.3 + if z < 0.0 { 0.35 } else { 0.0 }, z], 0.04)], 5, wood(), 0., 1); }
    let c = [[hex(0xc8483c), hex(0xf2e6cc)], [hex(0x3f7a9a), hex(0xf2e6cc)], [hex(0x5a8a48), hex(0xf0d890)]][seed as usize % 3];
    m.with(PLAIN);
    for k in 0..8 {
        let (a, w) = (-1.6 + k as f32 * 0.4, 0.4);
        let col = c[k % 2];
        let p = |x: f32, t: f32| [x, 2.75 - 0.55 * t - 0.10 * (t * PI).sin(), -0.95 + 1.95 * t];
        for q in 0..4 { let (t0, t1) = (q as f32 / 4.0, (q + 1) as f32 / 4.0); m.quad(p(a, t1), p(a + w, t1), p(a + w, t0), p(a, t0), col, G0); m.quad(p(a, t0), p(a + w, t0), p(a + w, t1), p(a, t1), mul(col, 0.6), G0); }
        let e = p(a, 1.0);
        m.tri_flat([a, e[1], e[2]], [a + w * 0.5, e[1] - 0.25, e[2]], [a + w, e[1], e[2]], col);
        m.tri_flat([a + w, e[1], e[2]], [a + w * 0.5, e[1] - 0.25, e[2]], [a, e[1], e[2]], mul(col, 0.7));
    }
    let mut g = Rng::new(seed + 9);
    for k in 0..5 {
        let x = -1.05 + k as f32 * 0.52;
        m.with(PLANKS).cube([x, 0.9, 0.], [0.46, 0.14, 0.8], hex(0xb08a55));
        let col = [hex(0xd84a38), hex(0xf0a838), hex(0x86b040), hex(0xc88a48), hex(0x8a5aa0)][(k + seed as usize) % 5];
        m.mat = PLAIN;
        for q in 0..14 { let s = g.range(0.05, 0.075); m.blob([x + g.s() * 0.16, 1.05 + 0.05 * (q % 3) as f32, g.s() * 0.32], [s; 3], 6, mul(col, g.range(0.85, 1.15)), 0.1, q); }
    }
    m
}
pub fn well() -> Mesh {
    let mut m = Mesh::default();
    let s = stone();
    m.with(STONES).lathe(&[(2.3, -0.6, s, 0.), (2.3, 0.62, s, 0.), (2.45, 0.66, mul(s, 1.1), 0.), (2.45, 0.80, mul(s, 1.1), 0.), (1.95, 0.80, s, 0.), (1.95, 0.35, mul(s, 0.7), 0.)], 28, 0., 1);
    m.lathe(&[(0.45, 0., s, 0.), (0.34, 0.5, s, 0.), (0.28, 1.5, s, 0.), (1.1, 1.75, s, 0.), (1.15, 1.85, s, 0.), (0.9, 1.80, s, 0.), (0.2, 1.78, s, 0.), (0.16, 2.5, s, 0.), (0.4, 2.62, s, 0.), (0.0, 2.75, s, 0.)], 18, 0., 1);
    let w = hex(0x4fb6c8);
    m.with(PLAIN).lathe(&[(1.96, 0.60, w, 0.), (0.3, 0.61, w, 0.)], 28, 0., 1);
    m.lathe(&[(0.9, 1.83, w, 0.), (0.2, 1.84, w, 0.)], 18, 0., 1);
    for k in 0..8 { let a = k as f32 / 8.0 * TAU; m.tube(&[([a.cos() * 1.1, 1.84, a.sin() * 1.1], 0.05), ([a.cos() * 1.35, 1.6, a.sin() * 1.35], 0.05), ([a.cos() * 1.5, 0.6, a.sin() * 1.5], 0.09)], 5, hex(0xbfe8ee), 0.2, k); }
    m
}
pub fn cart() -> Mesh {
    let mut m = Mesh::default();
    let w = hex(0x8a6240);
    m.with(PLANKS).cube([0., 0.75, 0.], [1.4, 0.08, 2.2], w);
    for x in [-0.68f32, 0.68] { m.cube([x, 0.83, 0.], [0.06, 0.42, 2.2], w); }
    m.cube([0., 0.83, -1.08], [1.4, 0.42, 0.06], w);
    for x in [-0.5f32, 0.5] { m.tube(&[([x, 0.78, 1.0], 0.04), ([x, 0.55, 2.4], 0.035)], 6, w, 0., 1); }
    for x in [-0.82f32, 0.82] {
        let ring: Vec<(V3, f32)> = (0..=18).map(|k| { let a = k as f32 / 18.0 * TAU; ([x, 0.6 + a.sin() * 0.56, -0.2 + a.cos() * 0.56], 0.05) }).collect();
        m.tube(&ring, 6, mul(w, 0.75), 0., 1);
        for k in 0..6 { let a = k as f32 / 6.0 * TAU; m.tube(&[([x, 0.6, -0.2], 0.04), ([x, 0.6 + a.sin() * 0.54, -0.2 + a.cos() * 0.54], 0.03)], 4, w, 0., 1); }
    }
    let mut g = Rng::new(5);
    for k in 0..26 { m.with(PLAIN).blob([g.s() * 0.45, 0.95 + g.f() * 0.4, g.s() * 0.85], [0.24, 0.15, 0.3], 7, mul(hex(0xdcb458), g.range(0.8, 1.15)), 0.4, k); }
    m
}
/// Barrels and crates, or flower pots, stacked against a wall.
pub fn clutter(seed: u32) -> Mesh {
    let mut m = Mesh::default();
    let mut b = vec![];
    match seed % 3 {
        0 => { barrel(&mut m, &mut b, [0., 0., 0.], 1.0); barrel(&mut m, &mut b, [0.8, 0., 0.15], 0.9); crate_(&mut m, &mut b, [-0.85, 0., 0.05], 0.7, 0.2); sack(&mut m, [0.4, 0., 0.7], 2); }
        1 => { pot(&mut m, [0., 0., 0.], 1.3, 3); pot(&mut m, [0.65, 0., 0.1], 1.0, 2); pot(&mut m, [-0.6, 0., 0.15], 1.1, 4); }
        _ => { crate_(&mut m, &mut b, [0., 0., 0.], 0.85, 0.1); crate_(&mut m, &mut b, [0.05, 0.85, 0.0], 0.6, 0.5); crate_(&mut m, &mut b, [0.9, 0., 0.05], 0.7, -0.2); pot(&mut m, [0.9, 0.7, 0.05], 0.7, 1); }
    }
    m
}
