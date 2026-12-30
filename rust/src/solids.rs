//! Simple solid shapes (boxes and cylinders) so flight and camera respect buildings.
use crate::mesh::{add, dot, mul, Xf, V3};
use crate::scatter::Layout;
use std::collections::HashMap;

const CELL: f32 = 16.0;

/// Upright shape. `round` turns the box into a cylinder of radius `hx`. The top falls by `slope`
/// (0 flat, 1 to a point) between `eave` and `top`, which covers gables and spires.
#[derive(Clone, Copy)]
struct Solid { c: V3, sn: f32, cs: f32, hx: f32, hz: f32, lo: f32, eave: f32, top: f32, round: bool, walk: bool }

#[derive(Default)]
pub struct Solids { all: Vec<Solid>, cells: HashMap<(i32, i32), Vec<u32>> }

impl Solids {
    fn add(&mut self, s: Solid) {
        let r = if s.round { s.hx } else { (s.hx * s.hx + s.hz * s.hz).sqrt() } + 3.0;
        let k = |v: f32| (v / CELL).floor() as i32;
        let id = self.all.len() as u32;
        self.all.push(s);
        for j in k(s.c[2] - r)..=k(s.c[2] + r) { for i in k(s.c[0] - r)..=k(s.c[0] + r) {
            // long thin shapes only claim the cells they pass through
            let (x, z) = ((i as f32 + 0.5) * CELL - s.c[0], (j as f32 + 0.5) * CELL - s.c[2]);
            let (lx, lz) = (x * s.cs - z * s.sn, x * s.sn + z * s.cs);
            if lx.abs() < s.hx + 15.0 && lz.abs() < s.hz + 15.0 { self.cells.entry((i, j)).or_default().push(id); }
        } }
    }
    fn boxed(&mut self, x: &Xf, hx: f32, hz: f32, lo: f32, eave: f32, top: f32) {
        let (sx, sz) = ((x.x[0] * x.x[0] + x.x[2] * x.x[2]).sqrt(), (x.z[0] * x.z[0] + x.z[2] * x.z[2]).sqrt());
        let sy = x.y[1];
        self.add(Solid { c: x.o, sn: x.z[0] / sz, cs: x.x[0] / sx, hx: hx * sx, hz: hz * sz, lo: x.o[1] + lo * sy, eave: x.o[1] + eave * sy, top: x.o[1] + top * sy, round: false, walk: false });
    }
    fn round(&mut self, c: V3, r: f32, lo: f32, eave: f32, top: f32) {
        self.add(Solid { c, sn: 0.0, cs: 1.0, hx: r, hz: r, lo: c[1] + lo, eave: c[1] + eave, top: c[1] + top, round: true, walk: false });
    }

    pub fn build(l: &Layout) -> Solids {
        let mut s = Solids::default();
        for p in &l.plots {
            let (w, d, h, rh) = crate::town::DIM[p.kind as usize];
            let turn = crate::town::across(p.kind as usize);
            let (w, d, yaw) = if turn { (d, w, p.yaw + std::f32::consts::PI * 0.5) } else { (w, d, p.yaw) };
            s.boxed(&Xf::yaw(p.p, yaw, [1.; 3]), w * 0.5 + 0.6, d * 0.5 + 0.6, -4.0, h, h + rh + 0.4);
        }
        for (x, _) in &l.towers.at { s.round(x.o, 5.6 * x.x[0].hypot(x.x[2]), -14.0, 30.0 * x.y[1], 45.0 * x.y[1]); }
        let q = crate::reg_cidade::CASTLE_K;
        let f = Xf::yaw(l.castle, crate::reg_cidade::CASTLE_YAW, [q; 3]);
        for (x, z, r, lo, eave, top) in crate::reg_cidade::HULL { let c = f.p([x, 0., z]); s.round(c, r * q, lo * q, eave * q, top * q); }
        let w = &l.works;
        for p in &w.churches { s.boxed(&Xf::yaw(p.at, p.yaw, [1.; 3]), 7.0, 12.5, -5.0, 13.0, 24.0); s.round(Xf::yaw(p.at, p.yaw, [1.; 3]).p(if p.kind == 0 { [-5.4, 0., -8.3] } else { [5.4, 0., 9.8] }), 3.8, -5.0, 27.0, 45.0); }
        for p in &w.manors { let (x, z, h) = crate::reg_cidade::MANOR[p.kind as usize]; s.boxed(&Xf::yaw(p.at, p.yaw, [1.; 3]), x * 0.5 + 0.3, z * 0.5 + 0.3, -5.0, h, h + 7.0); }
        for p in &w.wall { s.boxed(&Xf::yaw(p.at, p.yaw, [1.; 3]), p.len * 0.5, 2.0, -16.0, 11.2, 11.3); }
        for p in &w.towers { s.round(p.at, 5.0, -16.0, 20.0, 32.0); }
        let (o, yaw, len) = l.bridge;
        s.boxed(&Xf::yaw([o[0] + yaw.sin() * len * 0.5, o[1], o[2] + yaw.cos() * len * 0.5], yaw, [1.; 3]), 5.8, len * 0.5, -4.0, -0.05, 0.0);
        let n = (len / 46.0).round();
        for k in 0..=n as i32 {
            let t = k as f32 * len / n;
            s.boxed(&Xf::yaw([o[0] + yaw.sin() * t, o[1], o[2] + yaw.cos() * t], yaw, [1.; 3]), 4.6, 3.4, -150.0, -3.0, -2.9);
        }
        // everything so far has a walkable version made of boxes (see walk.rs) except towers and castle
        for q in &mut s.all { q.walk = !q.round; }
        for b in &l.rocks { for (x, _) in &b.at {
            let r = x.x[0].hypot(x.x[2]).max(x.z[0].hypot(x.z[2]));
            if r > 2.4 { s.round(x.o, r * 0.85, -r, 0.35 * x.y[1], 0.8 * x.y[1]); }
        } }
        for b in &l.crystals { for (x, _) in &b.at {
            let k = (x.y[0] * x.y[0] + x.y[1] * x.y[1] + x.y[2] * x.y[2]).sqrt();
            if k > 0.8 { s.round(x.o, 2.2 * k, -2.0, 5.0 * k, 12.0 * k); }
        } }
        s
    }
    pub fn lighthouse(&mut self, c: V3) {
        self.round(c, 6.4, -8.0, 34.8, 34.9);
    }
    /// The boxes of a set piece; on foot the same boxes come from `walk`.
    pub fn boxes(&mut self, o: V3, yaw: f32, list: &[crate::walk::Bx]) {
        let f = Xf::yaw(o, yaw, [1.; 3]);
        for b in list {
            let (hx, hz) = ((b.hi[0] - b.lo[0]) * 0.5, (b.hi[2] - b.lo[2]) * 0.5);
            let c = f.p([b.lo[0] + hx, 0.0, b.lo[2] + hz]);
            self.boxed(&Xf::yaw(c, yaw, [1.; 3]), hx, hz, b.lo[1], b.hi[1], b.hi[1]);
            self.all.last_mut().unwrap().walk = true;
        }
    }

    /// Moves a ball by `step`: slides on walls, rides over roofs, and stops where a gap is too tight.
    /// Returns the new position and the summed push, whose direction is the surface normal.
    pub fn slide(&self, from: V3, step: V3, r: f32) -> (V3, V3) {
        let want = add(from, step);
        let (mut p, mut all) = (want, [0.0f32; 3]);
        for _ in 0..4 {
            let Some(d) = self.push(p, r) else { return (p, all) };
            p = add(p, mul(d, 1.01));
            all = add(all, d);
        }
        // wedged between two walls: climb out of the gap, or stay put under an eave
        if self.push(from, r).is_none() {
            let up = [from[0], from[1] + dot(step, step).sqrt() * 0.7, from[2]];
            return (if self.push(up, r).is_none() { up } else { from }, mul(step, -1.0));
        }
        let mut p = want;
        for _ in 0..800 { if self.push(p, r).is_none() { break; } p[1] += 0.5; }
        (p, [0.0, 1.0, 0.0])
    }

    /// Shortest way out of every shape for a ball at `p`; None when it is free.
    pub fn push(&self, p: V3, r: f32) -> Option<V3> { self.push_if(p, r, false) }
    /// On foot, shapes that have a detailed version in `walk` are left out.
    pub fn push_if(&self, p: V3, r: f32, foot: bool) -> Option<V3> {
        let list = self.cells.get(&((p[0] / CELL).floor() as i32, (p[2] / CELL).floor() as i32))?;
        let mut best: Option<(f32, V3)> = None;
        for id in list {
            let s = &self.all[*id as usize];
            if foot && s.walk || p[1] > s.top + r || p[1] < s.lo - r { continue; }
            let (x, z) = (p[0] - s.c[0], p[2] - s.c[2]);
            let (lx, lz) = (x * s.cs - z * s.sn, x * s.sn + z * s.cs);
            let (side, dir, across) = if s.round {
                let d = lx.hypot(lz).max(1e-3);
                (s.hx + r - d, [lx / d, lz / d], d / s.hx)
            } else {
                let (px, pz) = (s.hx + r - lx.abs(), s.hz + r - lz.abs());
                if px < pz { (px, [lx.signum(), 0.0], lx.abs() / s.hx) } else { (pz, [0.0, lz.signum()], lx.abs() / s.hx) }
            };
            if side <= 0.0 { continue; }
            // roof line at this spot: ridge in the middle, eave at the edge
            let roof = s.eave + (s.top - s.eave) * (1.0 - across.min(1.0));
            let up = roof + r - p[1];
            if up <= 0.0 { continue; }
            let down = p[1] - (s.lo - r);
            let (d, v) = if up <= side && up <= down { (up, [0.0, up, 0.0]) } else if down < side { (down, [0.0, -down, 0.0]) } else {
                let w = [dir[0] * s.cs + dir[1] * s.sn, -dir[0] * s.sn + dir[1] * s.cs];
                (side, [w[0] * side, 0.0, w[1] * side])
            };
            if best.map_or(true, |b| d > b.0) { best = Some((d, v)); }
        }
        best.map(|b| b.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ball_never_stays_inside_a_building() {
        let w = crate::world::test_world();
        let l = crate::scatter::build(w);
        let s = Solids::build(&l);
        assert!(s.all.len() > 3000);
        // shove a ball at walls from every side and height: it must end outside, or on top
        let mut stuck = 0;
        let mut hits = 0;
        for (x, _) in l.plots.iter().filter(|p| p.kind == 1).map(|p| (Xf::yaw(p.p, p.yaw, [1.; 3]), 0)).collect::<Vec<_>>().iter() {
            for k in 0..24 {
                let a = k as f32 * 0.7;
                let p = [x.o[0] + a.cos() * 3.0, x.o[1] + 1.0 + k as f32 * 0.5, x.o[2] + a.sin() * 3.0];
                if s.push(p, 1.2).is_some() { hits += 1; }
                if s.push(s.slide(p, [0.0; 3], 1.2).0, 1.1).is_some() { stuck += 1; }
            }
        }
        println!("hits {hits} stuck {stuck}");
        assert!(hits > 1000);
        assert_eq!(stuck, 0, "{stuck} of {hits} stuck");
        // fly straight through the whole city at several heights: never inside, never a leap
        for k in 0..60 {
            let a = k as f32 * 0.105;
            let y = 118.0 + (k % 6) as f32 * 7.0;
            let mut p = [l.castle[0] - a.cos() * 640.0, y, l.castle[2] - a.sin() * 640.0];
            for _ in 0..700 {
                let step = [a.cos() * 1.5, 0.0, a.sin() * 1.5];
                let inside = s.push(p, 1.4).is_some();
                let q = s.slide(p, step, 1.5).0;
                if !inside {
                    let j = ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2) + (q[2] - p[2]).powi(2)).sqrt();
                    assert!(s.push(q, 1.4).is_none(), "ends inside at {q:?}");
                    assert!(j < 9.0, "leap of {j} at {p:?}");
                }
                p = q;
            }
        }
    }
}
