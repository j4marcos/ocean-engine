//! The church on its knoll: older than every house. Romanesque, thick-walled, a square tower that could be defended.
use super::*;
use crate::kit::ogive;

const R: V3 = [1., 0., 0.];
const L: V3 = [-1., 0., 0.];
const F: V3 = [0., 0., 1.];
const B: V3 = [0., 0., -1.];
/// half width, back and front of the nave, eave
const NAVE: (f32, f32, f32, f32) = (4.2, -7.0, 6.6, 7.6);
/// middle and half width of the tower
const TOWER: (f32, f32, f32, f32) = (-6.4, 3.4, 2.9, 19.0);

fn wall(m: &mut Mesh, a: V3, u: V3, l: f32, h: f32, c: f32, lod: u8) { m.mat = STONES; kit::panel(m, a, u, l, h, mul(stone(), c), 0.22, 0.10, lod); }
/// Blind arches on small corbels running under an eave: `y` is their springing.
fn band(m: &mut Mesh, a: V3, u: V3, len: f32, y: f32, step: f32, lod: u8, seed: u32) {
    let n = cross(u, UP);
    let k = (len / step).round().max(1.0) as usize;
    let w = len / k as f32;
    let c = mul(stone(), 1.06);
    m.mat = ROCK;
    if lod > 0 { if lod == 1 { kit::block(m, Xf { x: u, y: UP, z: n, o: add(a, add(mul(u, len * 0.5), [0., y + w * 0.35, 0.])) }, [len, w * 0.45, 0.20], 0.0, 0.0, mul(c, 0.86), 1, seed); } return; }
    for q in 0..k {
        let o = add(a, mul(u, w * (q as f32 + 0.5)));
        let p: Vec<V3> = (0..=6).map(|e| { let t = e as f32 / 6.0 * PI; add(o, add(mul(u, -t.cos() * w * 0.40), [0., y + t.sin() * w * 0.40, 0.])) }).collect();
        kit::mould(m, &p, n, 0.13, 0.17, mul(c, 0.92 + 0.16 * hashf(q as i32, seed as i32, 540)), true, seed);
    }
    for q in 0..=k { kit::corbel(m, add(a, add(mul(u, w * q as f32), [0., y + 0.03, 0.])), n, 0.20, 0.19, 0.30, ROCK, mul(c, 0.95)); }
    m.mat = ROCK;
    kit::block(m, Xf { x: u, y: UP, z: n, o: add(a, add(mul(u, len * 0.5), [0., y + w * 0.44, 0.])) }, [len, 0.16, 0.36], 0.03, 0.01, c, 0, seed + 1);
}
/// Flat buttress strip from the ground to `h`.
fn strip(m: &mut Mesh, p: V3, u: V3, w: f32, h: f32, lod: u8, seed: u32) {
    let n = cross(u, UP);
    m.mat = ROCK;
    if lod > 0 { kit::block(m, Xf { x: u, y: UP, z: n, o: add(p, mul(n, 0.02)) }, [w, h, 0.34], 0.0, 0.0, mul(stone(), 0.96), 1, seed); return; }
    let k = (h / 0.52).round() as usize;
    for q in 0..k { let j = hashf(q as i32, seed as i32, 541); kit::block(m, Xf { x: u, y: UP, z: n, o: add(p, add([0., h * q as f32 / k as f32, 0.], mul(n, 0.02))) }, [w * (0.96 + 0.08 * j), h / k as f32 - 0.012, 0.34 + 0.05 * j], 0.045, 0.012, mul(stone(), (0.84 + 0.28 * j) * mix(0.80, 1.0, smooth(0.0, 0.25, q as f32 / k as f32))), 0, seed + q as u32); }
}
/// Ring of wedge stones round a pointed arch springing at `c`, inner half width r.
fn ring(m: &mut Mesh, c: V3, n: V3, r: f32, rise: f32, wide: f32, deep: f32, k: usize, tone: [f32; 2], lod: u8, seed: u32) {
    let u = cross(UP, n);
    m.mat = ROCK;
    let p = |t: f32| add(c, add(mul(u, (t - 0.5) * 2.0 * (r + wide * 0.5)), [0., (rise + wide * 0.5) * ogive(2.0 * t - 1.0), 0.]));
    // even steps along the curve, not along the chord
    let s: Vec<f32> = { let mut l = vec![0.0f32]; for q in 1..=64 { let d = sub(p(q as f32 / 64.0), p((q - 1) as f32 / 64.0)); l.push(l[q - 1] + dot(d, d).sqrt()); } (0..=k).map(|q| { let w = l[64] * q as f32 / k as f32; let i = l.iter().position(|v| *v >= w - 1e-4).unwrap_or(64).max(1); (i as f32 - 1.0 + ((w - l[i - 1]) / (l[i] - l[i - 1])).clamp(0.0, 1.0)) / 64.0 }).collect() };
    for q in 0..k {
        let (a, b) = (p(s[q]), p(s[q + 1]));
        let e = sub(b, a);
        let d = norm(e);
        let up = cross(n, d);
        kit::block(m, Xf { x: d, y: up, z: n, o: sub(lerp(a, b, 0.5), mul(up, wide * 0.5)) }, [dot(e, e).sqrt() + 0.015, wide, deep], 0.035, 0.010, mul(stone(), tone[q % 2] * (0.94 + 0.12 * hashf(q as i32, seed as i32, 542))), lod, seed + q as u32);
    }
}
/// The worn eight-pointed star.
fn star(m: &mut Mesh, c: V3, n: V3, r: f32) {
    let u = cross(UP, n);
    let was = m.mat;
    m.mat = ROCK;
    let i = m.v(add(c, mul(n, 0.10)), n, [0.; 2], G0, mul(stone(), 1.18));
    for k in 0..16 { let a = k as f32 / 16.0 * TAU; let q = if k % 2 == 0 { r } else { r * 0.52 }; let d = add(mul(u, a.sin()), [0., a.cos(), 0.]); m.v(add(add(c, mul(d, q)), mul(n, 0.02)), norm(add(n, mul(d, 0.7))), [0.; 2], G0, mul(stone(), if k % 2 == 0 { 0.92 } else { 0.62 })); }
    for k in 0..16 { face(m, i, i + 1 + k, i + 1 + (k + 1) % 16); }
    let p: Vec<V3> = (0..=16).map(|k| { let a = k as f32 / 16.0 * TAU; add(c, add(mul(u, a.sin() * r * 1.22), [0., a.cos() * r * 1.22, 0.])) }).collect();
    kit::mould(m, &p, n, 0.13, 0.12, mul(stone(), 1.02), true, 3);
    m.mat = was;
}
/// Round-headed slit deep in the wall.
fn slit(m: &mut Mesh, c: V3, u: V3, w: f32, h: f32, lod: u8, seed: u32) {
    kit::window(m, c, u, w, h, w * 0.5, false, if lod == 0 { 1 } else { lod }, seed);
    if lod == 0 { let n = cross(u, UP); ring(m, add(c, [0., h, 0.]), n, w * 0.5, w * 0.5, 0.26, 0.20, 7, [1.05, 0.78], 1, seed); m.mat = ROCK; for e in [-1.0f32, 1.0] { kit::block(m, Xf { x: u, y: UP, z: n, o: add(c, add(mul(u, e * (w * 0.5 + 0.13)), [0., 0.0, 0.])) }, [0.26, h, 0.16], 0.03, 0.01, stone(), 1, seed + 1); } kit::block(m, Xf { x: u, y: UP, z: n, o: add(c, [0., -0.16, 0.]) }, [w + 0.7, 0.16, 0.30], 0.03, 0.01, mul(stone(), 1.05), 1, seed + 2); }
}
/// Half-round chapel with a stepped tiled cone, bulging to -Z.
fn apse(m: &mut Mesh, c: V3, r: f32, h: f32, rh: f32, lod: u8, seed: u32) {
    let k = [18usize, 10, 6][lod as usize];
    let dir = |t: f32| { let a = PI * t; [a.cos(), 0.0f32, -a.sin()] };
    let at = |t: f32, q: f32, y: f32| add(c, add(mul(dir(t), q), [0., y, 0.]));
    // bands of pale and dark stone
    let rows: Vec<(f32, f32)> = if lod == 2 { vec![(-1.0, 0.85), (h, 1.0)] } else { vec![(-1.0, 0.72), (0.5, 0.86), (0.5, 1.02), (h * 0.36, 1.0), (h * 0.36, 0.70), (h * 0.42, 0.70), (h * 0.42, 1.03), (h * 0.62, 1.03), (h * 0.62, 0.70), (h * 0.68, 0.72), (h * 0.68, 1.02), (h, 0.90)] };
    m.mat = STONES;
    let i = m.pos.len() as u32;
    for (y, s) in &rows { for q in 0..=k { let t = q as f32 / k as f32; m.v(at(t, if *y < 0.45 { r + 0.18 } else { r }, *y), dir(t), [0.; 2], G0, mul(stone(), *s)); } }
    let w = k as u32 + 1;
    for j in 0..rows.len() as u32 - 1 { for q in 0..k as u32 { let a = i + j * w + q; face(m, a, a + 1, a + w); face(m, a + 1, a + w + 1, a + w); } }
    // cone in two steps, tiles laid in rings
    for (r0, r1, y0, y1) in [(r + 0.42, r * 0.56, h - 0.05, h + rh * 0.50), (r * 0.62, 0.02, h + rh * 0.52, h + rh)] {
        m.mat = CLAY;
        let sl = (r0 - r1).hypot(y1 - y0);
        let nv = [5usize, 2, 1][lod as usize];
        kit::sheet(m, k, nv, |t, v| { let q = mix(r0, r1, v); let sag = 0.05 * (v * PI).sin(); let d = dir(t); Vert { p: at(t, q - sag, mix(y0, y1, v)), n: norm(add(mul(d, (y1 - y0) / sl), [0., (r0 - r1) / sl, 0.])), uv: [t * PI * r / kit::TILE_M, -v * sl / kit::TILE_M], c: mul(kit::clay(), 0.80 + 0.22 * v + 0.10 * hashf((t * 9.0) as i32, seed as i32, 543)) } });
        if lod < 2 { m.mat = ROCK; let p: Vec<V3> = (0..=k).map(|q| at(q as f32 / k as f32, r0 - 0.10, y0 - 0.10)).collect(); let b = m.pos.len() as u32; for v in &p { let d = norm(sub(*v, [c[0], v[1], c[2]])); m.v(sub(*v, mul(d, 0.4)), [0., -1., 0.], [0.; 2], G0, mul(stone(), 0.5)); m.v(*v, d, [0.; 2], G0, mul(stone(), 0.85)); m.v(add(*v, [0., 0.13, 0.]), d, [0.; 2], G0, mul(stone(), 0.95)); } for q in 0..k as u32 { for e in 0..2 { let a = b + q * 3 + e; face(m, a, a + 1, a + 3); face(m, a + 1, a + 4, a + 3); } } }
    }
    if lod == 0 {
        let n = (PI * r / 0.95).round() as usize;
        for q in 0..n { let (a, b) = (at(q as f32 / n as f32, r, 0.0), at((q + 1) as f32 / n as f32, r, 0.0)); let e = sub(b, a); let l = dot(e, e).sqrt(); let u = mul(e, 1.0 / l); let u = if dot(cross(u, UP), dir((q as f32 + 0.5) / n as f32)) > 0.0 { u } else { mul(u, -1.0) }; let o = if dot(u, e) > 0.0 { a } else { b }; band(m, o, u, l, h - 0.86, l, 0, seed + q as u32); }
    }
    for q in 0..3 { let t = 0.2 + 0.3 * q as f32; let d = dir(t); if r > 2.0 || q == 1 { slit(m, at(t, r + 0.01, h * 0.40), cross(UP, d), 0.5, h * 0.24, lod, seed + 40 + q as u32); } }
}

/// Front looks to +Z. LOD 2 is the silhouette with the same roofs.
pub fn church(lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let (hw, zb, zf, h) = NAVE;
    let (tx, tz, tw, th) = TOWER;
    let len = zf - zb;
    let l1 = lod.max(1);
    let clay = kit::clay();
    // nave and its roof; the front gable rises above the tiles
    for (k, (a, u, l)) in [([-hw, -4.0, zf], R, hw * 2.0), ([hw, -4.0, zf], B, len), ([-hw, -4.0, zb], F, len), ([hw, -4.0, zb], L, hw * 2.0)].into_iter().enumerate() { wall(&mut m, a, u, l, h + 4.0, 1.0 - 0.02 * k as f32, lod); }
    let rh = 5.0;
    let mut r = Roof::new(hw, len * 0.5, h, rh, CLAY, clay);
    (r.oz, r.sag, r.kick, r.ov) = (0.12, 0.16, 0.30, 0.35);
    let mut q = Mesh::default();
    r.build(&mut q, lod, 7001);
    m.add(&q, Xf::at([0., 0., (zf + zb) * 0.5]));
    for (z, f) in [(zf, 1.0f32), (zb, -1.0)] { let mut q = Mesh::default(); q.mat = STONES; let up = if f > 0.0 { 0.55 } else { 0.05 }; kit::gable(&mut q, f * len * 0.5 + f * 0.02, h - 0.02, h + rh + up, |y| r.half((y - up).max(h), f * len * 0.5) + if f > 0.0 { 0.12 } else { 0.0 }, stone(), lod); m.add(&q, Xf::at([0., 0., (zf + zb) * 0.5])); let _ = z; }
    if lod < 2 {
        // coping of the front gable, a stone cross on top
        for e in [-1.0f32, 1.0] { let n = if lod == 0 { 8 } else { 2 }; let p = |t: f32| { let y = mix(h - 0.1, h + rh + 0.45, t); [e * (r.half((y - 0.55).max(h), 0.0) + 0.16), y, zf - 0.12] }; m.mat = ROCK; for k in 0..n { let (a, b) = (p(k as f32 / n as f32), p((k + 1) as f32 / n as f32)); let d = sub(b, a); let l = dot(d, d).sqrt(); let x = mul(d, 1.0 / l); let up = mul(cross(F, x), -e); let up = if up[1] < 0.0 { mul(up, -1.0) } else { up }; kit::block(&mut m, Xf { x, y: up, z: F, o: lerp(a, b, 0.5) }, [l + 0.02, 0.18, 0.62], 0.04, 0.012, mul(stone(), 0.95 + 0.12 * hashf(k, e as i32, 544)), l1, 7100 + k as u32); } }
        let o = [0., h + rh + 0.55, zf - 0.12];
        m.mat = ROCK;
        kit::block(&mut m, Xf::at(o), [0.5, 0.3, 0.5], 0.05, 0.01, stone(), l1, 1); kit::block(&mut m, Xf::at(add(o, [0., 0.3, 0.])), [0.20, 1.15, 0.18], 0.04, 0.01, stone(), l1, 2); kit::block(&mut m, Xf::at(add(o, [0., 0.88, 0.])), [0.74, 0.20, 0.17], 0.04, 0.01, stone(), l1, 3);
        // the walls stand on a battered footing, strips divide them
        m.mat = RUBBLE;
        for (a, u, l) in [([-hw - 0.22, -2.0, zf + 0.22], R, hw * 2.0 + 0.44), ([hw + 0.22, -2.0, zf + 0.22], B, len + 0.44), ([-hw - 0.22, -2.0, zb - 0.22], F, len + 0.44)] { let n = cross(u, UP); let i = m.pos.len() as u32; let c = mul(stone(), 0.76); for (s, y, o, k) in [(0.0f32, 0.0f32, 0.0f32, 0.85f32), (l, 0.0, 0.0, 0.85), (0.0, 2.6, 0.0, 1.0), (l, 2.6, 0.0, 1.0), (0.0, 2.85, -0.22, 1.25), (l, 2.85, -0.22, 1.25)] { m.v(add(a, add(mul(u, s), add([0., y, 0.], mul(n, o)))), if y > 2.7 { norm(add(n, UP)) } else { n }, [0.; 2], G0, mul(c, k)); } for q in 0..2 { let j = i + q * 2; face(&mut m, j, j + 1, j + 2); face(&mut m, j + 1, j + 3, j + 2); } }
        for k in 0..5 { let z = mix(zf - 0.35, zb + 0.35, k as f32 / 4.0); strip(&mut m, [hw, 0., z], B, 0.7, h - 0.95, lod, 7200 + k * 20); if k > 1 { strip(&mut m, [-hw, 0., z], F, 0.7, h - 0.95, lod, 7320 + k * 20); } }
        for x in [-hw + 0.35, hw - 0.35] { strip(&mut m, [x, 0., zf], R, 0.7, h - 0.1, lod, 7440 + (x > 0.0) as u32 * 20); }
        for (a, u) in [([hw, 0., zf], B), ([-hw, 0., zb], F)] { band(&mut m, a, u, len, h - 0.85, 0.86, lod, 7500); }
    }
    for k in 0..4 { let z = mix(zf - 0.35, zb + 0.35, (k as f32 + 0.5) / 4.0); slit(&mut m, [hw + 0.01, 3.5, z], B, 0.62, 1.75, lod, 7600 + k * 10); if k > 1 { slit(&mut m, [-hw - 0.01, 3.5, z], F, 0.62, 1.75, lod, 7650 + k * 10); } }
    // three apses at the east end
    apse(&mut m, [0., 0., zb], 3.1, 6.2, 3.4, lod, 7700);
    if lod < 2 { let mut q = Mesh::default(); apse(&mut q, [0.; 3], 1.45, 3.9, 1.9, l1, 7800); m.add(&q, frame([hw, 0., zb + 3.55], -PI * 0.5)); }
    // tower: three storeys, each a hand narrower, bells under a low tiled pyramid
    let lv = [(0.0f32, 8.2f32, 0.0f32), (8.2, 13.4, 0.14), (13.4, th, 0.28)];
    for (k, (y0, y1, s)) in lv.into_iter().enumerate() {
        let w = tw - s;
        for (q, (a, u)) in [([tx - w, 0., tz + w], R), ([tx + w, 0., tz + w], B), ([tx - w, 0., tz - w], F), ([tx + w, 0., tz - w], L)].into_iter().enumerate() {
            let y = if k == 0 { -4.0 } else { y0 };
            wall(&mut m, add(a, [0., y, 0.]), u, w * 2.0, y1 - y, 1.0, lod);
            let mid = add(a, mul(u, w));
            if lod < 2 {
                for e in [0.34, w * 2.0 - 0.34] { let p = add(a, mul(u, e)); strip(&mut m, add(p, [0., y0, 0.]), u, 0.68, y1 - y0 - 0.9, lod, 7900 + (k * 40 + q * 10) as u32 + (e > 1.0) as u32 * 5); }
                band(&mut m, add(add(a, mul(u, 0.68)), [0., 0., 0.]), u, w * 2.0 - 1.36, y1 - 0.92, 0.76, if q < 2 { lod } else { l1 }, 8000);
                m.mat = ROCK; kit::block(&mut m, Xf { x: u, y: UP, z: cross(u, UP), o: add(mid, [0., y1 - 0.14, 0.]) }, [w * 2.0 + 0.36, 0.24, 0.40], 0.05, 0.012, mul(stone(), 1.05), lod, 8050 + q as u32);
            }
            match k {
                0 => if q == 1 || q == 2 || q == 0 { slit(&mut m, add(mid, [0., 4.6, 0.]), u, 0.34, 1.2, lod, 8100 + q as u32); },
                1 => slit(&mut m, add(mid, [0., 9.7, 0.]), u, 0.55, 1.5, lod, 8110 + q as u32),
                _ => {
                    // paired bell openings with a colonnette between them
                    let n = cross(u, UP);
                    for e in [-0.72f32, 0.72] {
                        let c = add(mid, mul(u, e));
                        m.mat = PLAIN;
                        let i = m.pos.len() as u32;
                        let kk = if lod == 2 { 2 } else { 6 };
                        for j in 0..=kk { let t = j as f32 / kk as f32; for y in [14.5, 16.4 + 0.55 * ogive(2.0 * t - 1.0)] { m.v(add(c, add(mul(u, (t - 0.5) * 1.1), add([0., y, 0.], mul(n, 0.02)))), n, [0.; 2], G0, if y > 15.0 { hex(0x1a1a20) } else { hex(0x34302e) }); } }
                        for j in 0..kk as u32 { let a = i + j * 2; face(&mut m, a, a + 1, a + 2); face(&mut m, a + 1, a + 3, a + 2); }
                        if lod == 0 { ring(&mut m, add(c, [0., 16.4, 0.]), n, 0.55, 0.55, 0.26, 0.26, 7, [1.06, 0.72], 1, 8200 + q as u32); for y in 0..5 { m.mat = PLANKS; let o = add(c, add([0., 14.62 + 0.36 * y as f32, 0.], mul(n, 0.06))); kit::block(&mut m, Xf { x: u, y: norm(add(UP, mul(n, 0.9))), z: norm(sub(n, mul(UP, 0.9))), o }, [1.06, 0.03, 0.26], 0.0, 0.0, mul(wood(), 0.75), 1, y as u32); } }
                    }
                    if lod < 2 { m.mat = ROCK; let c = add(mid, mul(n, 0.12)); let y = |v: f32| add(c, [0., v, 0.]); kit::limb(&mut m, &[(y(14.35), 0.20), (y(14.5), 0.20), (y(14.62), 0.12), (y(16.1), 0.115), (y(16.2), 0.13), (y(16.42), 0.23), (y(16.55), 0.23)], if lod == 0 { 10 } else { 5 }, mul(stone(), 1.08), 0., ROCK, 1.0, 1); kit::block(&mut m, Xf { x: u, y: UP, z: n, o: add(mid, [0., 14.25, 0.05]) }, [2.9, 0.18, 0.36], 0.04, 0.01, mul(stone(), 1.05), l1, 8300); }
                }
            }
        }
    }
    let mut cap = Roof::new(tw - 0.28, tw - 0.28, th, 5.6, CLAY, mul(clay, 0.95));
    (cap.hip, cap.sag, cap.kick, cap.oz, cap.ov) = ([0.985, 0.985], 0.0, 0.45, 0.45, 0.45);
    let _ = cap;
    { // four-sided roof with a flared foot
        let w = tw - 0.28;
        let nv = [7usize, 3, 1][lod as usize];
        let prof = |v: f32| { let g = 1.0 - v; ((w + 0.50) * (g * 0.80 + 0.20 * g.powi(3)) + 0.03, th - 0.12 + 5.9 * v.powf(1.0 + 0.10 * g)) };
        for k in 0..4 { let a = k as f32 * PI * 0.5; let (n, u) = ([a.sin(), 0., a.cos()], [a.cos(), 0., -a.sin()]); m.mat = CLAY; kit::sheet(&mut m, [6usize, 2, 1][lod as usize], nv, |s, v| { let (r, y) = prof(v); let e = (s - 0.5) * 2.0; Vert { p: add([tx, y, tz], add(mul(n, r), mul(u, e * r))), n: norm(add(mul(n, 0.86), [0., 0.5, 0.])), uv: [e * r / kit::TILE_M, -v * 6.6 / kit::TILE_M], c: mul(clay, 0.78 + 0.25 * v + 0.05 * hashf((s * 6.0) as i32, (v * 7.0) as i32 + k * 9, 545)) } });
            if lod < 2 { let p: Vec<(V3, f32)> = (0..=nv).map(|q| { let (r, y) = prof(q as f32 / nv as f32); (add([tx, y + 0.02, tz], mul(add(n, u), r)), 0.10) }).collect(); kit::limb(&mut m, &p, if lod == 0 { 6 } else { 4 }, mul(clay, 0.88), 0.05, CLAY, 0.6, 3); m.with(PLANKS); let (r, y) = prof(0.0); let c = [tx, y - 0.02, tz]; m.quad(add(c, mul(add(n, u), r)), add(c, mul(sub(n, u), r)), add(c, mul(sub(n, u), w)), add(c, mul(add(n, u), w)), mul(wood(), 0.45), G0); } }
        if lod < 2 { kit::finial(&mut m, [tx, th + 5.7, tz], 1.5); }
    }
    // portal: a gabled block of its own, three orders stepping in, star above
    let (pw, ph, pz) = (2.55f32, 4.5f32, zf + 1.15);
    wall(&mut m, [-pw, -1.0, pz], R, pw * 2.0, ph + 1.0, 1.04, lod); wall(&mut m, [pw, -1.0, pz], B, 1.15, ph + 1.0, 0.98, l1); wall(&mut m, [-pw, -1.0, zf], F, 1.15, ph + 1.0, 0.98, l1);
    { let mut r = Roof::new(pw, 0.72, ph, 2.1, CLAY, clay); (r.oz, r.sag, r.kick, r.ov) = (0.24, 0.0, 0.25, 0.28); let mut q = Mesh::default(); r.build(&mut q, l1, 7002); q.mat = STONES; kit::gable(&mut q, 0.60, ph - 0.02, ph + 2.06, |y| r.half(y, 0.6), mul(stone(), 1.04), lod); m.add(&q, Xf::at([0., 0., pz - 0.58])); }
    m.mat = PLANKS;
    { let i = m.v([0., 0.3, pz + 0.03], F, [0.; 2], G0, mul(wood(), 0.62)); let k = 10; for q in 0..=k { let t = q as f32 / k as f32; m.v([(t - 0.5) * 1.8, 2.55 + 1.05 * ogive(2.0 * t - 1.0), pz + 0.03], F, [0.; 2], G0, mul(wood(), 0.48)); } m.v([0.9, 0.3, pz + 0.03], F, [0.; 2], G0, mul(wood(), 0.70)); m.v([-0.9, 0.3, pz + 0.03], F, [0.; 2], G0, mul(wood(), 0.70)); for q in 1..=k as u32 + 1 { face(&mut m, i, i + q, i + q + 1); } face(&mut m, i, i + k as u32 + 3, i + 1); }
    if lod < 2 {
        for (k, (r, d)) in [(0.90f32, 0.10f32), (1.22, 0.26), (1.54, 0.44)].into_iter().enumerate() {
            let k = k as u32;
            ring(&mut m, [0., 2.55, pz + d * 0.5], F, r, r * 1.12, 0.31, 0.30 + d * 0.3, if lod == 0 { 13 } else { 7 }, [1.08, if k == 1 { 0.66 } else { 0.92 }], l1.min(lod), 8400 + k * 20);
            for e in [-1.0f32, 1.0] { let x = e * (r + 0.155); let p = |y: f32| [x, y, pz + d * 0.6]; m.mat = ROCK; if lod == 0 { kit::block(&mut m, Xf::at(p(0.0)), [0.34, 0.42, 0.34 + d * 0.3], 0.04, 0.01, mul(stone(), 0.9), 0, 8460 + k); kit::limb(&mut m, &[(p(0.40), 0.16), (p(0.52), 0.15), (p(0.58), 0.105), (p(2.05), 0.10), (p(2.10), 0.125), (p(2.18), 0.11), (p(2.42), 0.19), (p(2.45), 0.19)], 9, mul(stone(), 1.05), 0., ROCK, 1.0, 5); for q in 0..5 { let a = q as f32 / 4.0 * PI - PI * 0.5; m.blob([x + a.sin() * 0.14, 2.34, pz + d * 0.6 + a.cos() * 0.14], [0.05, 0.07, 0.05], 5, mul(stone(), 1.05), 0.05, q); } kit::block(&mut m, Xf::at(p(2.45)), [0.42, 0.12, 0.42 + d * 0.3], 0.02, 0.006, mul(stone(), 1.1), 0, 8470 + k); } else { kit::block(&mut m, Xf::at(p(0.0)), [0.30, 2.55, 0.3], 0.0, 0.0, stone(), 1, 8480 + k); } }
        }
        star(&mut m, [0., 5.55, pz + 0.05], F, 0.42);
        if lod == 0 {
            // two oak leaves with long strap hinges, a ring to pull
            for e in [-1.0f32, 1.0] { for k in 0..4 { let j = hashf(k, e as i32, 546); m.mat = BEAM; kit::block(&mut m, Xf::at([e * (0.12 + 0.22 * k as f32), 0.30, pz + 0.05]), [0.21, 2.32 + 0.9 * (1.0 - (0.12 + 0.22 * k as f32) / 0.9).max(0.0).powf(0.6), 0.06], 0.012, 0.003, mul(wood(), 0.62 + 0.25 * j), 1, 8500 + k as u32); } for y in [0.85f32, 1.75, 2.5] { m.with(PLAIN).tube(&[([e * 0.88, y, pz + 0.09], 0.045), ([e * 0.35, y, pz + 0.09], 0.032), ([e * 0.18, y + 0.03, pz + 0.09], 0.004)], 5, iron(), 0., 1); } let p: Vec<(V3, f32)> = (0..=10).map(|q| { let a = q as f32 / 10.0 * TAU; ([e * 0.16 + a.sin() * 0.075, 1.38 + a.cos() * 0.075, pz + 0.11], 0.012) }).collect(); m.tube(&p, 5, mul(iron(), 1.3), 0., 1); }
            for (k, x) in [-2.0f32, 2.0].into_iter().enumerate() { kit::creeper(&mut m, &[[x, 0., pz + 0.05], [x * 1.05, 1.8, pz + 0.05], [x * 1.1, 3.4, pz + 0.05]], F, 0.5, 14, 30 + k as u32); }
        }
        // worn steps
        for k in 0..3 { let k = k as f32; m.mat = ROCK; for q in 0..3 { kit::block(&mut m, Xf::at([-1.25 + 1.25 * q as f32, -0.9, pz + 0.55 + 0.42 * k]), [1.24 + 0.1 * k, 1.20 - 0.15 * k, 0.9], 0.05, 0.014, mul(stone(), 0.92 + 0.14 * hashf(q, k as i32, 547)), lod, 8600 + q as u32 + k as u32 * 3); } }
        // round window over the portal
        let c = [0., h + 0.75, zf + 0.04];
        m.mat = GLASS; let i = m.v(c, F, [0.5, 0.5], [0.16, 0.], hex(0x35464e)); for q in 0..=12 { let a = q as f32 / 12.0 * TAU; m.v(add(c, [a.sin() * 0.62, a.cos() * 0.62, 0.]), F, [0.5 + a.sin() * 0.5, 0.5 + a.cos() * 0.5], [0.16, 0.], hex(0x35464e)); } for q in 1..13 { face(&mut m, i, i + q, i + q + 1); }
        let p: Vec<V3> = (0..=16).map(|q| { let a = q as f32 / 16.0 * TAU; add(c, [a.sin() * 0.72, a.cos() * 0.72, 0.]) }).collect(); kit::mould(&mut m, &p, F, 0.24, 0.22, mul(stone(), 1.05), true, 9);
        if lod == 0 { for q in 0..4 { let a = q as f32 * PI / 4.0; let d = [a.sin() * 0.62, a.cos() * 0.62, 0.02]; kit::mould(&mut m, &[sub(c, [d[0], d[1], -0.02]), add(c, d)], F, 0.07, 0.07, stone(), true, 4); } }
        // old ivy on the tower's weather side
        let w = tw + 0.02;
        kit::creeper(&mut m, &[[tx - 1.6, 0., tz + w], [tx - 1.9, 3.0, tz + w], [tx - 1.2, 6.0, tz + w], [tx - 1.5, 8.6, tz + w - 0.1]], F, 1.25, [70, 16][lod as usize], 21);
        kit::creeper(&mut m, &[[tx - w, 0., tz + 1.2], [tx - w, 4.0, tz + 0.6], [tx - w, 7.0, tz + 1.4]], L, 1.2, [50, 12][lod as usize], 22);
    }
    m
}
pub fn boxes() -> Vec<Bx> {
    let (hw, zb, zf, h) = NAVE;
    let (tx, tz, tw, th) = TOWER;
    let mut b = vec![Bx::span([-hw - 0.2, -4., zb], [hw + 0.2, h, zf + 0.2]), Bx::span([-hw * 0.6, h, zb], [hw * 0.6, h + 2.2, zf]), Bx::span([-hw * 0.22, h + 2.2, zb], [hw * 0.22, h + 4.8, zf]),
        Bx::span([tx - tw - 0.1, -4., tz - tw - 0.1], [tx + tw + 0.1, th, tz + tw + 0.1]), Bx::span([tx - 1.3, th, tz - 1.3], [tx + 1.3, th + 4.0, tz + 1.3]),
        Bx::span([-2.6, -4., zb - 3.3], [2.6, 6.2, zb]), Bx::span([hw, -4., zb + 2.1], [hw + 1.6, 4.0, zb + 5.0]), Bx::span([-2.55, -4., zf], [2.55, 4.5, zf + 1.6])];
    for k in 0..3 { let k = k as f32; b.push(Bx::span([-1.9, -4., zf + 1.2 + 0.42 * k], [1.9, 0.30 - 0.15 * k, zf + 2.2 + 0.42 * k])); }
    b
}
