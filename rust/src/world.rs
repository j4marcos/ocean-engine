//! World heightfield: composition of authored landmarks, hydraulic erosion, masks.
use crate::noise::*;
use rayon::prelude::*;

pub const RES: usize = 3072;
pub const CELL: f32 = 4.0;
pub const SIZE: f32 = RES as f32 * CELL;
pub const HALF: f32 = SIZE * 0.5;

pub type P2 = (f32, f32);
pub const TWIN: P2 = (1800.0, -2900.0);
pub const CITY: P2 = (-2600.0, 900.0);
pub const VILLAGE: P2 = (620.0, 520.0);
pub const LAKE: P2 = (1750.0, 1750.0);
pub const OLD_FOREST: P2 = (-900.0, -1900.0);
pub const DELTA: P2 = (-2500.0, -1250.0);
pub const LOTUS: P2 = (2750.0, 350.0);
pub const CRYSTAL: P2 = (3250.0, -1050.0);
pub const LIGHTHOUSE: P2 = (-2620.0, 2260.0);
pub const OVERLOOK: P2 = (-1250.0, 1500.0);
pub const TEMPLE: P2 = (650.0, -1350.0);
pub const CITY_TOP: f32 = 120.0;

pub fn dist(a: P2, x: f32, z: f32) -> f32 {
    ((a.0 - x).powi(2) + (a.1 - z).powi(2)).sqrt()
}

const RIVERS: &[&[P2]] = &[
    &[(1500., -1500.), (1050., -1000.), (900., -500.), (300., -250.), (180., 250.), (-250., 420.), (-500., 80.), (-1000., -100.), (-1500., -350.), (-2100., -500.)],
    &[(1750., 1500.), (1300., 1150.), (1000., 950.), (350., 1000.), (-50., 750.), (-250., 420.)],
    &[(2600., 350.), (2000., 250.), (1500., 350.), (1100., 100.), (900., -500.)],
    &[(-600., -1200.), (-900., -800.), (-1350., -700.), (-1500., -350.)],
];

pub struct World {
    pub h: Vec<f32>,
    /// forest, farmland, sand/path, dry grass
    pub splat: Vec<[u8; 4]>,
    pub normal: Vec<[u8; 4]>,
    /// (min,max) height pyramid; level 0 = 16 cells (64 m)
    pub mm: Vec<(usize, Vec<(f32, f32)>)>,
    pub plots: Vec<crate::town::Plot>,
    pub net: crate::roads::Net,
}

pub fn seg_dist(p: P2, a: P2, b: P2) -> f32 {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dz) / (dx * dx + dz * dz)).clamp(0.0, 1.0);
    dist((a.0 + dx * t, a.1 + dz * t), p.0, p.1)
}
pub fn river_dist(x: f32, z: f32) -> f32 {
    let wx = x + 70.0 * fbm(x / 340.0, z / 340.0, 3, 501) * 2.0;
    let wz = z + 70.0 * fbm(x / 340.0, z / 340.0, 3, 502) * 2.0;
    RIVERS.iter().flat_map(|r| r.windows(2)).map(|s| seg_dist((wx, wz), s[0], s[1])).fold(1e9, f32::min)
}

/// Authored shape before erosion.
fn base(x: f32, z: f32) -> f32 {
    let wx = 420.0 * fbm(x / 1700.0, z / 1700.0, 4, 11);
    let wz = 420.0 * fbm(x / 1700.0, z / 1700.0, 4, 12);
    let (px, pz) = (x + wx, z + wz);
    let r = (px * px + pz * pz).sqrt();
    let mut land = 1.0 - smooth(3900.0, 5100.0, r);
    let bay = smooth(1900.0, 2700.0, dist((-3900.0, 500.0), px, pz));
    land *= bay;
    // lowland plain with rolling hills
    let from_plain = dist((150.0, 250.0), px, pz);
    let hills = smooth(900.0, 2400.0, from_plain);
    let roll = fbm(x / 620.0, z / 620.0, 5, 21);
    let mut h = 13.0 + roll * 14.0 + hills * (45.0 + 130.0 * (roll + 0.25).max(0.0));
    // mountain arc to the north and east
    let dir = ((-pz * 0.85 + px * 0.5) / (r + 1.0)).clamp(-1.0, 1.0);
    let m = smooth(1700.0, 3600.0, from_plain) * smooth(-0.35, 0.6, dir);
    h += m * 620.0 * ridged(px / 1500.0, pz / 1500.0, 6, 31).powf(1.35);
    // twin peak
    let d = dist(TWIN, x + wx * 0.25, z + wz * 0.25);
    let cone = (1.0 - d / 2000.0).max(0.0);
    let crag = ridged(x / 520.0, z / 520.0, 6, 41);
    h += cone.powf(2.1) * (760.0 + 520.0 * crag);
    for (ox, oz, ht, w) in [(-90.0, 0.0, 640.0, 190.0), (230.0, 60.0, 620.0, 135.0), (-330.0, 190.0, 190.0, 110.0), (430.0, 230.0, 190.0, 90.0), (560.0, -120.0, 150.0, 80.0), (20.0, 420.0, 130.0, 90.0)] {
        let dd = dist((TWIN.0 + ox, TWIN.1 + oz), x, z) * (1.0 + 0.35 * grad(x / 60.0, z / 60.0, 43, 0));
        h += ht * (-(dd / w).powf(1.25)).exp();
    }
    // old forest: lumpy ground
    let f = 1.0 - smooth(500.0, 1100.0, dist(OLD_FOREST, x, z));
    h += f * 26.0 * fbm(x / 120.0, z / 120.0, 3, 51);
    // overlook hill, steep on the bay side
    let o = dist(OVERLOOK, x, z);
    h += 215.0 * (1.0 - smooth(120.0, 720.0, o + 160.0 * fbm(x / 260.0, z / 260.0, 3, 61)));
    // temple terrace
    h += 150.0 * (1.0 - smooth(60.0, 620.0, dist(TEMPLE, x, z)));
    // delta: shallow turquoise shelf
    let dl = 1.0 - smooth(700.0, 1500.0, dist(DELTA, px, pz));
    // sea floor
    let floor = -46.0 + 26.0 * fbm(x / 500.0, z / 500.0, 3, 71);
    let floor = mix(floor, -5.0 + 16.0 * fbm(x / 210.0, z / 210.0, 4, 72), dl);
    // lighthouse headland
    let lh = 1.0 - smooth(75.0, 175.0, dist(LIGHTHOUSE, x, z) + 70.0 * fbm(x / 110.0, z / 110.0, 3, 73));
    let e = land.powf(0.8);
    let mut h = mix(floor, h, smooth(0.0, 1.0, e));
    h = mix(h, 48.0 + 8.0 * roll, lh);
    h
}

/// Shapes that must stay crisp after erosion.
fn stamp(x: f32, z: f32, mut h: f32) -> f32 {
    // city plateau, terraced toward the castle, sheer cliffs
    let n = fbm(x / 170.0, z / 170.0, 4, 81);
    let c = dist(CITY, x, z) + n * 330.0;
    let k = 1.0 - smooth(560.0, 640.0, c);
    if k > 0.0 {
        let cr = dist((CITY.0 + 60.0, CITY.1), x, z);
        let t = (1.0 - (cr / 480.0).min(1.0)) * 5.0;
        let ter = (t.floor() + smooth(0.55, 1.0, t.fract())) * 20.0;
        h = mix(h, CITY_TOP + ter + n * 34.0, k);
    }
    // sea stacks around it and in the delta: tall leaning needles
    for (i, (cx, cz, rad, cnt)) in [(DELTA.0, DELTA.1, 1050.0, 26), (CITY.0, CITY.1, 1150.0, 9), (LIGHTHOUSE.0 - 170.0, LIGHTHOUSE.1 - 110.0, 300.0, 15)].into_iter().enumerate() {
        for k in 0..cnt {
            let a = hashf(k, i as i32, 91) * std::f32::consts::TAU;
            let rr = rad * (0.25 + 0.75 * hashf(k, i as i32, 92));
            let rr = if i == 1 { rad * (0.72 + 0.28 * hashf(k, 1, 92)) } else { rr };
            let (sx, sz) = (cx + a.cos() * rr, cz + a.sin() * rr);
            let big = hashf(k, i as i32, 93);
            let w = if i == 2 { 14.0 + 16.0 * big } else { 20.0 + 38.0 * big * big };
            let d = dist((sx, sz), x, z) * (1.0 + 0.5 * grad(x / 24.0, z / 24.0, 94, 0));
            if d < w * 3.0 && dist(CITY, sx, sz) > 700.0 {
                let ht = if i == 2 { 14.0 + 12.0 * big } else { 45.0 + 130.0 * big };
                // four silhouettes: needle, tower, leaning blade, stepped stack
                let kind = (hashf(k, i as i32, 95) * 4.0) as i32;
                let lean = (x - sx) * a.sin() + (z - sz) * a.cos();
                let q = (d / w * if kind == 2 { 1.0 + 0.45 * (lean / w).clamp(-1.0, 1.0) } else { 1.0 }).min(3.0);
                let prof = match kind { 0 => 1.0 - q.powf(0.85), 1 => 1.0 - q.powf(3.2), 2 => 1.0 - q.powf(1.5), _ => { let t = (1.0 - q) * 3.0; (t.floor() + smooth(0.6, 1.0, t.rem_euclid(1.0))) / 3.0 } };
                let top = 1.0 + 0.28 * grad(x / 13.0, z / 13.0, 96, 0);
                h = h.max(-30.0).max(h.min(4.0) + ht * if q < 1.0 { prof * top } else { (1.0 - q).max(-0.3) * 0.35 });
            }
        }
    }
    // old forest floor: gentle enough to fly under the boughs
    let k = 0.86 * (1.0 - smooth(270.0, 520.0, dist(OLD_FOREST, x, z)));
    if k > 0.0 { h = mix(h, 84.0 + 7.0 * fbm(x / 70.0, z / 70.0, 3, 52), k); }
    // mirror lake with the tree islet
    let l = dist(LAKE, x, z) + 60.0 * fbm(x / 150.0, z / 150.0, 3, 101);
    let k = 1.0 - smooth(330.0, 560.0, l);
    h = mix(h, 2.6, k);
    let k = 1.0 - smooth(290.0, 345.0, l);
    h = mix(h, -7.0, k);
    let i = dist(LAKE, x, z);
    h = h.max(6.2 - (i / 52.0).powi(2) * 6.0);
    // lotus lagoon
    let l = dist(LOTUS, x, z) + 110.0 * fbm(x / 130.0, z / 130.0, 3, 111);
    h = mix(h, 3.0, 1.0 - smooth(260.0, 480.0, l));
    h = mix(h, -2.2, 1.0 - smooth(190.0, 250.0, l));
    // crystal bowl
    let l = dist(CRYSTAL, x, z) + 60.0 * fbm(x / 90.0, z / 90.0, 3, 121);
    h = mix(h, 46.0 + 3.0 * fbm(x / 40.0, z / 40.0, 2, 122), 1.0 - smooth(120.0, 210.0, l));
    // gorge that lets the route enter the bowl near the ground and run down to the lagoon
    let (c, l) = (dist(CRYSTAL, x, z), dist(LOTUS, x, z));
    if c < 1500.0 || l < 1300.0 {
        static LANE: std::sync::OnceLock<crate::tour::Lane> = std::sync::OnceLock::new();
        let g = LANE.get_or_init(|| crate::tour::Lane::with(230.0, 4)).dist(x, z).min(230.0) + 34.0 * fbm(x / 75.0, z / 75.0, 4, 123);
        let floor = (46.0 + (c - 150.0).max(0.0) * 0.24).min(7.0 + (l - 330.0).max(0.0) * 0.22);
        let reach = (1.0 - smooth(1100.0, 1500.0, c)).max(1.0 - smooth(800.0, 1300.0, l));
        // open V: a flat bed, then ledges climbing away from it
        let up = (g - 26.0).max(0.0) * 1.15;
        let t = up / 38.0;
        let ledge = mix(up, (t.floor() + smooth(0.35, 0.95, t.fract())) * 38.0, 0.7);
        h = mix(h, h.min(floor + ledge), reach * (1.0 - smooth(190.0, 230.0, g)));
    }
    // building ground
    let v = dist(VILLAGE, x, z);
    h = mix(h, 13.0 + 3.0 * fbm(x / 160.0, z / 160.0, 2, 131), 1.0 - smooth(260.0, 480.0, v));
    h = mix(h, 172.0, 1.0 - smooth(34.0, 70.0, dist(TEMPLE, x, z)));
    h = mix(h, 50.0, 1.0 - smooth(18.0, 40.0, dist(LIGHTHOUSE, x, z)));
    // rivers at sea level through the lowland
    let rd = river_dist(x, z);
    let gate = 1.0 - smooth(40.0, 150.0, h);
    let w = 15.0 + 9.0 * grad(x / 190.0, z / 190.0, 141, 0);
    let valley = 1.0 - smooth(w, w + 95.0, rd);
    h = mix(h, h.min(5.0), valley * gate);
    h = mix(h, -3.2, (1.0 - smooth(w * 0.7, w * 1.25, rd)) * gate);
    h
}

fn erode(h: &mut [f32], n: usize, drops: usize) {
    let mut rng = Rng::new(4242);
    let at = |h: &[f32], x: f32, y: f32| -> (f32, f32, f32) {
        let (i, j) = (x as usize, y as usize);
        let (u, v) = (x - i as f32, y - j as f32);
        let (a, b, c, d) = (h[j * n + i], h[j * n + i + 1], h[(j + 1) * n + i], h[(j + 1) * n + i + 1]);
        ((a * (1. - u) + b * u) * (1. - v) + (c * (1. - u) + d * u) * v, (b - a) * (1. - v) + (d - c) * v, (c - a) * (1. - u) + (d - b) * u)
    };
    let mut brush = vec![];
    for j in -2i32..=2 {
        for i in -2i32..=2 {
            let w = (2.6 - ((i * i + j * j) as f32).sqrt()).max(0.0);
            brush.push((i, j, w));
        }
    }
    let tot: f32 = brush.iter().map(|b| b.2).sum();
    let lim = n as f32 - 4.0;
    for _ in 0..drops {
        let (mut x, mut y) = (rng.range(4.0, lim), rng.range(4.0, lim));
        if at(h, x, y).0 < 1.0 {
            continue;
        }
        let (mut dx, mut dy, mut spd, mut water, mut sed) = (0.0f32, 0.0f32, 1.0f32, 1.0f32, 0.0f32);
        for _ in 0..48 {
            let (h0, gx, gy) = at(h, x, y);
            dx = dx * 0.08 - gx * 0.92;
            dy = dy * 0.08 - gy * 0.92;
            let l = (dx * dx + dy * dy).sqrt();
            if l < 1e-5 {
                break;
            }
            dx /= l;
            dy /= l;
            let (ox, oy) = (x, y);
            x += dx;
            y += dy;
            if x < 3.0 || y < 3.0 || x > lim || y > lim {
                break;
            }
            let dh = at(h, x, y).0 - h0;
            let cap = (-dh).max(0.05) * spd * water * 2.6;
            let (i, j) = (ox as usize, oy as usize);
            if sed > cap || dh > 0.0 {
                let dep = if dh > 0.0 { dh.min(sed) } else { (sed - cap) * 0.3 };
                sed -= dep;
                let (u, v) = (ox - i as f32, oy - j as f32);
                h[j * n + i] += dep * (1. - u) * (1. - v);
                h[j * n + i + 1] += dep * u * (1. - v);
                h[(j + 1) * n + i] += dep * (1. - u) * v;
                h[(j + 1) * n + i + 1] += dep * u * v;
            } else {
                let er = ((cap - sed) * 0.3).min(-dh);
                for &(bx, by, w) in &brush {
                    let k = (j as i32 + by) as usize * n + (i as i32 + bx) as usize;
                    h[k] -= er * w / tot;
                }
                sed += er;
            }
            spd = (spd * spd - dh * 0.4).max(0.0).sqrt().min(6.0);
            water *= 0.98;
            if h0 < -1.0 {
                break;
            }
        }
    }
}

impl World {
    pub fn generate() -> World {
        // erode at half resolution, then upsample and add detail
        let n = RES / 2;
        let c = CELL * 2.0;
        let mut lo: Vec<f32> = (0..n * n).into_par_iter().map(|k| base((k % n) as f32 * c - HALF + c * 0.5, (k / n) as f32 * c - HALF + c * 0.5)).collect();
        erode(&mut lo, n, 900_000);
        let samp = |x: f32, z: f32| bilinear(&lo, n, c, x, z);
        let mut h: Vec<f32> = (0..RES * RES)
            .into_par_iter()
            .map(|k| {
                let (x, z) = ((k % RES) as f32 * CELL - HALF + 2.0, (k / RES) as f32 * CELL - HALF + 2.0);
                let e = samp(x, z);
                let sl = ((samp(x + 8.0, z) - e).abs() + (samp(x, z + 8.0) - e).abs()) / 8.0;
                let rough = smooth(0.35, 1.0, sl);
                let d = rough * 13.0 * (ridged(x / 62.0, z / 62.0, 4, 151) - 0.45) + 0.9 * fbm(x / 26.0, z / 26.0, 2, 152);
                stamp(x, z, e + d)
            })
            .collect();
        let net = crate::roads::Net::build(&mut h);
        crate::reg_cidade::terraces(&mut h);
        let mut plots = crate::town::plots(&|x, z| bilinear(&h, RES, CELL, x, z), &net);
        // orange tiles everywhere in the castle city: the thatched cottage gives way to the tiled one
        for p in &mut plots { if p.kind == 0 && dist(CITY, p.p[0], p.p[2]) < 760.0 { p.kind = 4; } }
        level(&mut h, &plots);
        crate::canais::dig(&mut h);
        let mut w = World { h, splat: vec![], normal: vec![], mm: vec![], plots, net };
        w.masks();
        w.normals();
        w.pyramid();
        w
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        bilinear(&self.h, RES, CELL, x, z)
    }
    pub fn slope(&self, x: f32, z: f32) -> f32 {
        let dx = self.height(x + 3.0, z) - self.height(x - 3.0, z);
        let dz = self.height(x, z + 3.0) - self.height(x, z - 3.0);
        (dx * dx + dz * dz).sqrt() / 6.0
    }
    pub fn splat_at(&self, x: f32, z: f32) -> [f32; 4] {
        let i = (((x + HALF) / CELL) as i32).clamp(0, RES as i32 - 1) as usize;
        let j = (((z + HALF) / CELL) as i32).clamp(0, RES as i32 - 1) as usize;
        self.splat[j * RES + i].map(|v| v as f32 / 255.0)
    }

    fn masks(&mut self) {
        let lane = crate::tour::Lane::new();
        let h = &self.h;
        let net = &self.net;
        let g = |i: i32, j: i32| h[j.clamp(0, RES as i32 - 1) as usize * RES + i.clamp(0, RES as i32 - 1) as usize];
        self.splat = (0..RES * RES)
            .into_par_iter()
            .map(|k| {
                let (i, j) = ((k % RES) as i32, (k / RES) as i32);
                let (x, z) = (i as f32 * CELL - HALF + 2.0, j as f32 * CELL - HALF + 2.0);
                let y = h[k];
                let (nx, nz) = ((g(i - 1, j) - g(i + 1, j)) / 8.0, (g(i, j - 1) - g(i, j + 1)) / 8.0);
                let slope = (nx * nx + nz * nz).sqrt();
                let plain = 1.0 - smooth(1250.0, 1900.0, dist((250.0, 300.0), x, z));
                let open = smooth(330.0, 450.0, dist(VILLAGE, x, z)) * smooth(560.0, 640.0, dist(CITY, x, z) + 0.0) * smooth(70.0, 130.0, dist(TEMPLE, x, z)) * smooth(70.0, 150.0, dist(OVERLOOK, x, z)) * smooth(60.0, 120.0, dist(LIGHTHOUSE, x, z)) * smooth(150.0, 200.0, dist(CRYSTAL, x, z)) * smooth(380.0, 470.0, dist(LAKE, x, z));
                let old = 1.0 - smooth(550.0, 950.0, dist(OLD_FOREST, x, z));
                let lot = 1.0 - smooth(330.0, 700.0, dist(LOTUS, x, z));
                let fnoise = fbm(x / 430.0, z / 430.0, 5, 201) + 0.18 - 0.42 * plain + old * 0.8 + lot * 0.7;
                let forest = smooth(0.02, 0.2, fnoise) * smooth(3.0, 7.0, y) * (1.0 - smooth(430.0, 620.0, y + 90.0 * fbm(x / 90.0, z / 90.0, 2, 202))) * (1.0 - smooth(0.75, 1.05, slope)) * open;
                let farm = plain * (1.0 - smooth(0.05, 0.16, slope)) * smooth(3.5, 6.0, y) * (1.0 - forest);
                let sand = (1.0 - smooth(1.6, 3.6, y + 1.5 * grad(x / 30.0, z / 30.0, 203, 0))) * (1.0 - smooth(0.4, 0.7, slope));
                let path = old * (1.0 - smooth(1.6, 4.2, lane.dist(x, z) + 1.6 * grad(x / 9.0, z / 9.0, 205, 0))) * smooth(2.0, 4.0, y);
                // country roads: beaten earth with ragged grass edges
                let edge = net.edge(x, z);
                let forest = forest * smooth(0.0, 6.0, edge);
                let sand = sand.max(path * 0.9).max((1.0 - smooth(-0.6, 2.8, edge)) * 0.92);
                let sand = if net.tunnel.over(x, z).is_some() && net.tunnel.uv(x, z).1.abs() < 9.0 { 1.0 } else { sand };
                let dry = smooth(-0.05, 0.35, fbm(x / 260.0, z / 260.0, 4, 204) + smooth(120.0, 380.0, y) * 0.35 - plain * 0.3);
                let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
                let town = smooth(225.0, 260.0, dist(VILLAGE, x, z)) * smooth(600.0, 680.0, dist(CITY, x, z));
                [q(forest * town), q(farm * town), q(sand), q(dry)]
            })
            .collect();
        // yards of the city: trodden earth and flags round the houses, green only in the gardens between
        for p in self.plots.iter().filter(|p| dist(CITY, p.p[0], p.p[2]) < 720.0) {
            let k = |v: f32| ((v + HALF) / CELL) as i32;
            for j in k(p.p[2] - 17.0)..=k(p.p[2] + 17.0) { for i in k(p.p[0] - 17.0)..=k(p.p[0] + 17.0) {
                let (x, z) = (i as f32 * CELL - HALF + 2.0, j as f32 * CELL - HALF + 2.0);
                let garden = fbm(x / 26.0, z / 26.0, 2, 426);
                if crate::town::covers(p, x, z, 6.5 - 9.0 * smooth(0.24, 0.40, garden)) { let s = &mut self.splat[j as usize * RES + i as usize]; s[2] = s[2].max(205); s[0] = 0; s[1] = 0; }
            } }
        }
        let rim = crate::reg_cidade::works(&|x, z| { let q = |v: f32| (((v + HALF) / CELL - 0.5).round() as usize).min(RES - 1); self.h[q(z) * RES + q(x)] });
        let k = |v: f32| ((v + HALF) / CELL) as i32;
        for j in k(CITY.1 - 720.0)..k(CITY.1 + 720.0) { for i in k(CITY.0 - 720.0)..k(CITY.0 + 720.0) {
            let (x, z) = (i as f32 * CELL - HALF + 2.0, j as f32 * CELL - HALF + 2.0);
            if !crate::reg_cidade::within(&rim, x, z, -3.0) {
                // outside the wall: thin, sun-burnt turf worn through to the earth, and the watch's path along the foot
                let q = j as usize * RES + i as usize;
                if self.h[q] > CITY_TOP - 16.0 {
                    let path = !crate::reg_cidade::within(&rim, x, z, -5.0) && crate::reg_cidade::within(&rim, x, z, -9.0);
                    let s = &mut self.splat[q];
                    s[3] = 255;
                    s[2] = s[2].max(if path { 205 } else { (smooth(-0.05, 0.22, fbm(x / 19.0, z / 19.0, 3, 442)) * 150.0) as u8 });
                }
                continue;
            }
            // streets stop at the wall; turf inside it is trodden and dry
            let s = &mut self.splat[j as usize * RES + i as usize];
            if crate::town::PLANS[0].road(x, z) < 6.0 { s[2] = s[2].max(205); }
            s[3] = s[3].max(185);
        } }
        // quays and beds of the canals: no grass grows through the water
        for j in k(CITY.1 - 720.0)..k(CITY.1 + 720.0) { for i in k(CITY.0 - 720.0)..k(CITY.0 + 720.0) {
            let (x, z) = (i as f32 * CELL - HALF + 2.0, j as f32 * CELL - HALF + 2.0);
            if crate::canais::near(x, z).0 < 6.4 { self.splat[j as usize * RES + i as usize] = [0, 0, 215, 200]; }
        } }
        for p in &self.plots {
            let k = |v: f32| ((v + HALF) / CELL) as i32;
            for j in k(p.p[2] - 9.0)..=k(p.p[2] + 9.0) { for i in k(p.p[0] - 9.0)..=k(p.p[0] + 9.0) {
                let (x, z) = (i as f32 * CELL - HALF + 2.0, j as f32 * CELL - HALF + 2.0);
                if crate::town::covers(p, x, z, 2.0) { let s = &mut self.splat[j as usize * RES + i as usize]; s[2] = s[2].max(150); s[0] = 0; }
            } }
        }
    }
    fn normals(&mut self) {
        let h = &self.h;
        let g = |i: i32, j: i32| h[j.clamp(0, RES as i32 - 1) as usize * RES + i.clamp(0, RES as i32 - 1) as usize];
        self.normal = (0..RES * RES)
            .into_par_iter()
            .map(|k| {
                let (i, j) = ((k % RES) as i32, (k / RES) as i32);
                let (nx, nz) = ((g(i - 1, j) - g(i + 1, j)) / 8.0, (g(i, j - 1) - g(i, j + 1)) / 8.0);
                let l = (nx * nx + nz * nz + 1.0).sqrt();
                // cavity: how far below the neighbourhood average we sit
                let mut av = 0.0;
                for (a, b) in [(6, 0), (-6, 0), (0, 6), (0, -6), (4, 4), (-4, 4), (4, -4), (-4, -4)] { av += g(i + a, j + b); }
                let cav = (0.5 + (h[k] - av / 8.0) / 26.0).clamp(0.0, 1.0);
                let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
                [q(nx / l * 0.5 + 0.5), q(nz / l * 0.5 + 0.5), q(cav), 255]
            })
            .collect();
    }
    pub fn from_baked(h: Vec<f32>, splat: Vec<[u8; 4]>, plots: Vec<crate::town::Plot>, net: crate::roads::Net) -> World {
        let mut w = World { h, splat, normal: vec![], mm: vec![], plots, net };
        w.normals();
        w.pyramid();
        w
    }

    fn pyramid(&mut self) {
        let mut n = RES / 16;
        let mut l: Vec<(f32, f32)> = (0..n * n)
            .map(|k| {
                let (bi, bj) = (k % n * 16, k / n * 16);
                let mut m = (1e9f32, -1e9f32);
                for j in bj.saturating_sub(1)..(bj + 17).min(RES) {
                    for i in bi.saturating_sub(1)..(bi + 17).min(RES) {
                        let v = self.h[j * RES + i];
                        m = (m.0.min(v), m.1.max(v));
                    }
                }
                m
            })
            .collect();
        loop {
            self.mm.push((n, l.clone()));
            if n <= 3 {
                break;
            }
            let m = n / 2;
            let up = (0..m * m)
                .map(|k| {
                    let (i, j) = (k % m * 2, k / m * 2);
                    [l[j * n + i], l[j * n + i + 1], l[(j + 1) * n + i], l[(j + 1) * n + i + 1]].iter().fold((1e9f32, -1e9f32), |a, b| (a.0.min(b.0), a.1.max(b.1)))
                })
                .collect();
            l = up;
            n = m;
        }
    }

    /// For each cell, the altitude below which a point is in terrain shadow.
    pub fn shadow_ceiling(&self, sun: [f32; 3], n: usize) -> Vec<f32> { self.shadow_ceiling_rows(sun, n, 0..n) }
    /// Some rows of the map, so a build without threads can spread the work over frames.
    pub fn shadow_ceiling_rows(&self, sun: [f32; 3], n: usize, rows: std::ops::Range<usize>) -> Vec<f32> {
        let c = SIZE / n as f32;
        let hl = (sun[0] * sun[0] + sun[2] * sun[2]).sqrt().max(1e-3);
        let (dx, dz, tan) = (sun[0] / hl, sun[2] / hl, sun[1] / hl);
        (rows.start * n..rows.end * n)
            .into_par_iter()
            .map(|k| {
                let (x, z) = ((k % n) as f32 * c - HALF + c * 0.5, (k / n) as f32 * c - HALF + c * 0.5);
                let mut best = -100.0f32;
                let mut t = c * 0.9;
                while t < 5200.0 {
                    let (px, pz) = (x + dx * t, z + dz * t);
                    if px.abs() > HALF || pz.abs() > HALF || 1600.0 - t * tan < best {
                        break;
                    }
                    best = best.max(self.height(px, pz) - t * tan);
                    t += c * 0.7 + t * 0.035;
                }
                best
            })
            .collect()
    }
}

/// Levels the ground under every house, so floors are flat and doors open onto the street.
fn level(h: &mut [f32], plots: &[crate::town::Plot]) {
    let k = |v: f32| ((v + HALF) / CELL) as i32;
    for p in plots {
        for j in k(p.p[2] - 13.0)..=k(p.p[2] + 13.0) { for i in k(p.p[0] - 13.0)..=k(p.p[0] + 13.0) {
            let (x, z) = (i as f32 * CELL - HALF + 2.0, j as f32 * CELL - HALF + 2.0);
            if crate::town::covers(p, x, z, 2.9) { h[j as usize * RES + i as usize] = p.p[1] - 0.06; }
        } }
    }
    // where two lots meet on a slope the lower floor wins; the upper house shows its foundation
    for p in plots {
        for j in k(p.p[2] - 16.0)..=k(p.p[2] + 16.0) { for i in k(p.p[0] - 16.0)..=k(p.p[0] + 16.0) {
            let (x, z) = (i as f32 * CELL - HALF + 2.0, j as f32 * CELL - HALF + 2.0);
            if crate::town::covers(p, x, z, 5.75) { let c = &mut h[j as usize * RES + i as usize]; *c = c.min(p.p[1] - 0.06); }
        } }
    }
}

pub fn bilinear(h: &[f32], n: usize, c: f32, x: f32, z: f32) -> f32 {
    let m = n as f32 - 1.001;
    let (u, v) = (((x + HALF) / c - 0.5).clamp(0.0, m), ((z + HALF) / c - 0.5).clamp(0.0, m));
    let (i, j) = (u as usize, v as usize);
    let (u, v) = (u - i as f32, v - j as f32);
    let k = j * n + i;
    mix(mix(h[k], h[k + 1], u), mix(h[k + n], h[k + n + 1], u), v)
}

/// One generated world shared by every test.
#[cfg(test)]
pub fn test_world() -> &'static World {
    static W: std::sync::OnceLock<World> = std::sync::OnceLock::new();
    W.get_or_init(World::generate)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_ground_inside_houses() {
        let w = test_world();
        let mut bad = 0;
        for p in &w.plots {
            let (wd, d, ..) = crate::town::DIM[p.kind as usize];
            let f = crate::mesh::Xf::yaw(p.p, p.yaw, [1.; 3]);
            let high = (0..81).any(|k| { let q = f.p([wd * ((k % 9) as f32 / 8.0 - 0.5), 0.0, d * ((k / 9) as f32 / 8.0 - 0.5)]); w.height(q[0], q[2]) > p.p[1] + 0.02 });
            bad += high as usize;
        }
        assert_eq!(bad, 0, "of {} houses", w.plots.len());
    }
    #[test]
    fn landmarks_are_where_they_should_be() {
        let w = test_world();
        assert!(w.h.iter().all(|v| v.is_finite()));
        let at = |p: P2| w.height(p.0, p.1);
        assert!(at(TWIN) > 1000.0, "twin peak {}", at(TWIN));
        assert!(at(CITY) > 100.0);
        assert!(at(LAKE) > 3.0, "islet");
        assert!(w.height(LAKE.0 + 180.0, LAKE.1) < -1.0, "lake water");
        assert!(at(VILLAGE) > 4.0 && at(VILLAGE) < 40.0);
        assert!(at(LOTUS) < 0.0);
        assert!(w.height(-HALF + 50.0, 0.0) < -10.0, "map edge is sea");
        for (n, l) in &w.mm {
            assert_eq!(n * n, l.len());
        }
        for (name, p) in [("overlook", OVERLOOK), ("temple", TEMPLE), ("light", LIGHTHOUSE), ("crystal", CRYSTAL), ("delta", DELTA)] {
            println!("{name} {}", at(p));
        }
    }
}
