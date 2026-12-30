//! Collision on foot: every walkable place is a set of boxes in its own frame (walls with real door gaps,
//! floors, stairs, furniture), found through a coarse grid. Trunks are upright cylinders.
use crate::mesh::V3;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct Bx { pub lo: V3, pub hi: V3 }
impl Bx {
    pub fn span(a: V3, b: V3) -> Bx { Bx { lo: [0, 1, 2].map(|k: usize| a[k].min(b[k])), hi: [0, 1, 2].map(|k: usize| a[k].max(b[k])) } }
}

struct Item { o: V3, sn: f32, cs: f32, kit: u32 }
impl Item {
    fn to(&self, p: V3) -> V3 { let (x, z) = (p[0] - self.o[0], p[2] - self.o[2]); [x * self.cs - z * self.sn, p[1] - self.o[1], x * self.sn + z * self.cs] }
    fn dir(&self, x: f32, z: f32) -> [f32; 2] { [x * self.cs + z * self.sn, -x * self.sn + z * self.cs] }
}
#[derive(Default)]
struct Kit { boxes: Vec<Bx>, lo: V3, hi: V3, house: Option<(f32, f32, f32, f32)> }
impl Kit { fn room(&self) -> f32 { self.house.map_or(0.0, |h| if h.2 > 4.0 { 2.72 } else { h.2 + h.3.abs() * 0.6 }) } }

const CELL: f32 = 16.0;
/// Highest ledge a step can take.
pub const STEP: f32 = 0.55;

#[derive(Default)]
pub struct Walls { kits: Vec<Kit>, items: Vec<Item>, cells: HashMap<(i32, i32), Vec<u32>>, trunks: HashMap<(i32, i32), Vec<[f32; 4]>> }

impl Walls {
    /// `house` = width, depth, eave and roof height: marks a closed room under a gable.
    pub fn kit(&mut self, boxes: Vec<Bx>, house: Option<(f32, f32, f32, f32)>) -> u32 {
        let (mut lo, mut hi) = ([1e9f32; 3], [-1e9f32; 3]);
        for b in &boxes { for k in 0..3 { lo[k] = lo[k].min(b.lo[k]); hi[k] = hi[k].max(b.hi[k]); } }
        self.kits.push(Kit { boxes, lo, hi, house });
        self.kits.len() as u32 - 1
    }
    pub fn place(&mut self, o: V3, yaw: f32, kit: u32) {
        let (sn, cs) = yaw.sin_cos();
        let it = Item { o, sn, cs, kit };
        let k = &self.kits[kit as usize];
        if k.boxes.is_empty() { return; } // an empty kit has endless bounds
        let (mut a, mut b) = ([1e9f32; 2], [-1e9f32; 2]);
        for (x, z) in [(k.lo[0], k.lo[2]), (k.hi[0], k.lo[2]), (k.lo[0], k.hi[2]), (k.hi[0], k.hi[2])] {
            let w = it.dir(x, z);
            for (q, c) in [w[0] + o[0], w[1] + o[2]].into_iter().enumerate() { a[q] = a[q].min(c - 1.0); b[q] = b[q].max(c + 1.0); }
        }
        let id = self.items.len() as u32;
        self.items.push(it);
        let c = |v: f32| (v / CELL).floor() as i32;
        for j in c(a[1])..=c(b[1]) { for i in c(a[0])..=c(b[0]) { self.cells.entry((i, j)).or_default().push(id); } }
    }
    /// x, z, radius, top
    pub fn trunk(&mut self, x: f32, z: f32, r: f32, top: f32) {
        let c = |v: f32| (v / CELL).floor() as i32;
        for j in c(z - r - 1.0)..=c(z + r + 1.0) { for i in c(x - r - 1.0)..=c(x + r + 1.0) { self.trunks.entry((i, j)).or_default().push([x, z, r, top]); } }
    }
    fn near(&self, p: V3) -> impl Iterator<Item = (&Item, &Kit, V3)> {
        self.cells.get(&((p[0] / CELL).floor() as i32, (p[2] / CELL).floor() as i32)).into_iter().flatten().filter_map(move |id| {
            let it = &self.items[*id as usize];
            let k = &self.kits[it.kit as usize];
            let q = it.to(p);
            (q[0] > k.lo[0] - 1.0 && q[0] < k.hi[0] + 1.0 && q[2] > k.lo[2] - 1.0 && q[2] < k.hi[2] + 1.0).then_some((it, k, q))
        })
    }
    /// Highest box top that feet at `p` can stand on, reaching up one step.
    pub fn floor(&self, p: V3, r: f32) -> Option<f32> {
        let mut best: Option<f32> = None;
        for (it, k, q) in self.near(p) { for b in &k.boxes {
            if q[0] > b.lo[0] - r && q[0] < b.hi[0] + r && q[2] > b.lo[2] - r && q[2] < b.hi[2] + r && b.hi[1] <= q[1] + STEP {
                let y = b.hi[1] + it.o[1];
                if best.map_or(true, |v| y > v) { best = Some(y); }
            }
        } }
        best
    }
    /// Horizontal way out for a body of radius `r` standing at `p`, `tall` metres high.
    pub fn push(&self, p: V3, r: f32, tall: f32) -> Option<[f32; 2]> {
        let mut out: Option<(f32, [f32; 2])> = None;
        let mut put = |d: f32, v: [f32; 2]| if out.map_or(true, |o| d > o.0) { out = Some((d, v)); };
        for (it, k, q) in self.near(p) { for b in &k.boxes {
            if b.hi[1] <= q[1] + STEP || b.lo[1] >= q[1] + tall { continue; }
            // nearest point of the box
            let c = [q[0].clamp(b.lo[0], b.hi[0]), q[2].clamp(b.lo[2], b.hi[2])];
            let (dx, dz) = (q[0] - c[0], q[2] - c[1]);
            let d = dx.hypot(dz);
            if d >= r { continue; }
            let v = if d > 1e-4 { [dx / d * (r - d), dz / d * (r - d)] } else {
                let e = [q[0] - b.lo[0] + r, b.hi[0] - q[0] + r, q[2] - b.lo[2] + r, b.hi[2] - q[2] + r];
                let m = (0..4).min_by(|a, b| e[*a].total_cmp(&e[*b])).unwrap();
                [[-e[0], 0.0], [e[1], 0.0], [0.0, -e[2]], [0.0, e[3]]][m]
            };
            let w = it.dir(v[0], v[1]);
            put(v[0].hypot(v[1]), w);
        } }
        for t in self.trunks.get(&((p[0] / CELL).floor() as i32, (p[2] / CELL).floor() as i32)).into_iter().flatten() {
            let (dx, dz) = (p[0] - t[0], p[2] - t[1]);
            let d = dx.hypot(dz).max(1e-3);
            if d < r + t[2] && p[1] < t[3] { put(r + t[2] - d, [dx / d * (r + t[2] - d), dz / d * (r + t[2] - d)]); }
        }
        out.map(|o| o.1)
    }
    /// Moves feet from `p` by (dx, dz), sliding along whatever is in the way.
    pub fn slide(&self, p: V3, dx: f32, dz: f32, r: f32, tall: f32) -> [f32; 2] {
        let n = (dx.hypot(dz) / (r * 0.5)).ceil().max(1.0);
        let mut q = [p[0], p[2]];
        for _ in 0..n as i32 {
            let was = q;
            q = [q[0] + dx / n, q[1] + dz / n];
            let mut free = false;
            for _ in 0..5 {
                match self.push([q[0], p[1], q[1]], r, tall) { None => { free = true; break; } Some(v) => q = [q[0] + v[0] * 1.01, q[1] + v[1] * 1.01] }
            }
            // a corner too tight to resolve: stay
            if !free && self.push([was[0], p[1], was[1]], r, tall).is_none() { return was; }
        }
        q
    }
    /// Does a ball touch anything? For the camera. Trunks do not count: they fade out of its way instead.
    pub fn hit(&self, p: V3, r: f32) -> bool {
        self.near(p).any(|(_, k, q)| k.house.is_some_and(|(w, d, h, rh)| {
                // inside or just under the slab of the roof
                // a negative roof height marks a ridge along x
                let line = if rh < 0.0 { h - rh * (1.0 - q[2].abs() / (d * 0.5)) } else { h + rh * (1.0 - q[0].abs() / (w * 0.5)) };
                q[1] > line - 0.25 - r && q[1] < line + 0.45 + r && q[0].abs() < w * 0.5 + 0.75 + r && q[2].abs() < d * 0.5 + 0.6 + r
            })
            || k.boxes.iter().any(|b| (0..3).all(|a| q[a] > b.lo[a] - r && q[a] < b.hi[a] + r) && b.hi[1] - b.lo[1] > 0.9))
    }
    /// Under a roof?
    pub fn indoors(&self, p: V3) -> bool {
        self.near(p).any(|(_, k, q)| k.house.is_some_and(|(w, d, ..)| q[1] > -0.5 && q[1] < k.room() && q[0].abs() < w * 0.5 - 0.1 && q[2].abs() < d * 0.5 - 0.05))
    }
    #[cfg(test)]
    pub fn len(&self) -> usize { self.items.len() }
}
