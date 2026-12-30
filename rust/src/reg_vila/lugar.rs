//! Where the village's houses stand, and the farms of the plain.
use super::*;
use crate::roads::{Net, TRACK};
use crate::town::{Plot, ALL, DIM, KINDS, PLANS};

type Ground<'a> = &'a (dyn Fn(f32, f32) -> f32 + Sync);
/// left, right, front, back beyond the walls
fn reach(k: usize) -> [f32; 4] { if k >= KINDS { casas::REACH[k - KINDS] } else { [0.4, 0.4, 0.9, 0.4] } }
/// Points over the ground a house takes, `g` metres wider all round.
fn cover(p: &Plot, g: f32, mut f: impl FnMut(f32, f32) -> bool) -> bool {
    let k = p.kind as usize;
    let ((w, d, ..), r, x) = (DIM[k], reach(k), Xf::yaw(p.p, p.yaw, [1.; 3]));
    (0..36).all(|q| { let (u, v) = ((q % 6) as f32 / 5.0, (q / 6) as f32 / 5.0); let c = x.p([mix(-w * 0.5 - r[0] - g, w * 0.5 + r[1] + g, u), 0., mix(-d * 0.5 - r[3] - g, d * 0.5 + r[2] + g, v)]); f(c[0], c[2]) })
}
fn inside(p: &Plot, x: f32, z: f32) -> bool {
    let k = p.kind as usize;
    let ((w, d, ..), r) = (DIM[k], reach(k));
    let (sn, cs) = p.yaw.sin_cos();
    let (dx, dz) = (x - p.p[0], z - p.p[2]);
    let (lx, lz) = (dx * cs - dz * sn, dx * sn + dz * cs);
    lx > -w * 0.5 - r[0] && lx < w * 0.5 + r[1] && lz > -d * 0.5 - r[3] && lz < d * 0.5 + r[2]
}
/// Takes the lot if ground, roads and neighbours allow it.
fn settle(p: Plot, h: Ground, net: &Net, gap: f32, out: &mut Vec<Plot>) -> bool {
    let (c, yaw) = (p.p, p.yaw);
    let y = p.p[1];
    if y < 4.0 || dist((net.church.0[0], net.church.0[2]), c[0], c[2]) < 32.0 { return false; }
    let square = |x: f32, z: f32| dist(VILLAGE, x, z) < PLANS[1].rmax + 8.0 && PLANS[1].road(x, z) < 2.9;
    let (mut lo, mut hi) = (y, y);
    if !cover(&p, 0.0, |x, z| { let q = h(x, z); lo = lo.min(q); hi = hi.max(q); hi - lo < 3.4 && net.edge(x, z) > 0.9 && !square(x, z) && river_dist(x, z) > 34.0 }) { return false; }
    let near: Vec<&Plot> = out.iter().filter(|o| dist((o.p[0], o.p[2]), c[0], c[2]) < 26.0).collect();
    if !cover(&p, gap, |x, z| !near.iter().any(|o| inside(o, x, z))) { return false; }
    if near.iter().any(|o| !cover(o, gap, |x, z| !inside(&p, x, z))) { return false; }
    let _ = yaw;
    out.push(p);
    true
}
/// Lot with its door towards (fx, fz), its front wall `set` metres from (x, z).
fn lot(h: Ground, x: f32, z: f32, f: P2, set: f32, kind: usize) -> Plot {
    let d = DIM[kind].1;
    let q = set + reach(kind)[2] + d * 0.5;
    let (cx, cz) = (x - f.0 * q, z - f.1 * q);
    let door = (cx + f.0 * (d * 0.5 + 1.2), cz + f.1 * (d * 0.5 + 1.2));
    Plot { p: [cx, h(door.0, door.1), cz], yaw: f.0.atan2(f.1), kind: kind as u8 }
}
fn draw(odds: &[(usize, f32)], v: f32) -> usize { let t: f32 = odds.iter().map(|o| o.1).sum(); let mut q = v * t; odds.iter().find(|o| { q -= o.1; q < 0.0 }).unwrap_or(&odds[0]).0 }

/// Houses crowd round the square, thin out along the lanes and follow the country roads into the fields.
pub fn plots(h: Ground, net: &Net, out: &mut Vec<Plot>) {
    let pl = &PLANS[1];
    let mut g = Rng::new(7411);
    // tall and joined to the square; then a mix; at the edge farms and barns
    let core: &[(usize, f32)] = &[(9, 0.30), (10, 0.26), (13, 0.18), (2, 0.08), (7, 0.10), (1, 0.08)];
    let mid: &[(usize, f32)] = &[(8, 0.24), (13, 0.24), (9, 0.16), (10, 0.13), (11, 0.12), (4, 0.06), (0, 0.05)];
    let edge: &[(usize, f32)] = &[(11, 0.30), (8, 0.26), (12, 0.20), (13, 0.14), (4, 0.10)];
    let mut k = 0;
    let mut ring = pl.r0;
    while ring < pl.rmax {
        for side in [1.0f32, -1.0] {
            if side < 0.0 && ring < pl.r0 + 1.0 { continue; }
            let mut a = g.f() * 0.2;
            while a < TAU + 0.1 {
                let kind = draw([core, mid, mid, edge, edge, edge][k.min(5)], g.f());
                let base = ring - crate::town::warp(a);
                let (x, z) = (pl.c.0 + a.cos() * base, pl.c.1 + a.sin() * base);
                // yards of uneven depth, houses not quite square to the lane
                let set = 3.0 + if k == 0 { 0.4 } else { g.range(0.3, 3.8) };
                let t = a + g.range(-0.10, 0.10);
                let f = (-t.cos() * side, -t.sin() * side);
                let p = lot(h, x, z, f, set, kind);
                let grove = fbm(p.p[0] / 48.0, p.p[2] / 48.0, 2, 233) > 0.24 && k > 0;
                let thin = g.f() < [0.0, 0.03, 0.06, 0.16, 0.38, 0.62][k.min(5)];
                let ok = !grove && !thin && settle(p, h, net, [0.6, 1.2, 3.0, 5.0, 7.5, 10.0][k.min(5)], out);
                a += if ok { (DIM[kind].0 * 0.62 + g.range(0.8, 3.5) + [0.0, 1.5, 5.0, 11.0, 19.0, 28.0][k.min(5)] * g.range(0.7, 1.3)) / base.max(18.0) } else { 2.2 / base.max(18.0) };
            }
        }
        ring += pl.pitch;
        k += 1;
    }
    // ribbons of houses along the roads that leave
    for r in net.roads.iter().skip(1) {
        let mut run = [0.0f32; 2];
        for s in r.windows(2) {
            let (dx, dz) = (s[1][0] - s[0][0], s[1][2] - s[0][2]);
            let l = dx.hypot(dz).max(1e-3);
            let far = dist(VILLAGE, s[0][0], s[0][2]);
            if !(pl.rmax - 30.0..470.0).contains(&far) { continue; }
            for (e, side) in [1.0f32, -1.0].into_iter().enumerate() {
                run[e] -= l;
                if run[e] > 0.0 { continue; }
                let f = (dz / l * side, -dx / l * side);
                let kind = draw(edge, g.f());
                if g.f() < smooth(230.0, 470.0, far) * 0.8 || !settle(lot(h, s[0][0], s[0][2], f, TRACK + g.range(1.2, 5.5), kind), h, net, 2.0, out) { run[e] = 6.0; continue; }
                run[e] = DIM[kind].0 + g.range(16.0, 34.0) + smooth(230.0, 470.0, far) * 26.0;
            }
        }
    }
}
/// A farm of the plain: dwelling and, most times, a barn across the yard.
pub fn farm(h: Ground, net: &Net, x: f32, z: f32, yaw: f32, k: usize, out: &mut Vec<Plot>) {
    let kind = [11, 8, 4, 13, 10, 0, 11][k % 7];
    let home = Plot { p: [x, h(x, z), z], yaw, kind };
    if !settle(home, h, net, 2.0, out) || k % 4 == 3 { return; }
    let side = if k % 2 == 0 { 1.0 } else { -1.0 };
    let c = Xf::yaw(home.p, yaw, [1.; 3]).p([side * 13.5, 0., 9.0]);
    settle(Plot { p: [c[0], h(c[0], c[2]), c[2]], yaw: yaw - side * PI * 0.5, kind: 12 }, h, net, 2.0, out);
}
const _: () = assert!(ALL == 14);
