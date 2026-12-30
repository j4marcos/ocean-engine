//! Supper on the grass. +Z is the way he looks; his right hand is -X.
use super::*;

/// Checked linen, basket, bread on a board, cheese, a bowl, a bottle of blue glass.
pub fn spread(lod: u8) -> Mesh {
    let mut m = Mesh::default();
    let (hx, hz) = (1.55f32, 1.05f32);
    // the cloth lies on uneven turf and its corners give way
    let f = |u: f32, v: f32| { let (x, z) = ((u * 2.0 - 1.0) * hx, (v * 2.0 - 1.0) * hz); let e = (u - 0.5).abs().max((v - 0.5).abs()) * 2.0; let fold = 0.020 * (x * 5.1 + z * 2.2).sin() * (z * 4.3 - x).cos() + 0.014 * (x * 13.0 + z * 9.0).sin() * smooth(0.55, 1.0, e); [x + 0.035 * (z * 4.0).sin(), 0.075 + fold - 0.075 * smooth(0.80, 1.0, e), z + 0.035 * (x * 3.4).sin()] };
    let linen = hex(0xc6b99e);
    m.mat = CLOTH;
    let (nu, nv) = [(26, 18), (10, 7), (4, 3)][lod as usize];
    shell(&mut m, nu, nv, |u, v| mul(linen, 0.90 + 0.12 * grad(u * 5.0, v * 4.0, 31, 0) * 2.0 - 0.10 * smooth(0.9, 1.0, (u - 0.5).abs().max((v - 0.5).abs()) * 2.0)), f, [0., -3., 0.]);
    if lod < 2 {
        let red = hex(0xa65a4c);
        let lines: &[f32] = &[0.09, 0.115, 0.36, 0.385, 0.63, 0.655, 0.90, 0.925];
        let n = [22usize, 8][lod as usize];
        let mut lay = |a: &dyn Fn(f32, f32) -> V3| { let b = m.pos.len() as u32; m.mat = CLOTH; for k in 0..=n { let t = k as f32 / n as f32; for s in [0.0f32, 1.0] { m.v(add(a(t, s), [0., 0.004, 0.]), UP, [t * 3.0, s * 0.05], G0, mul(red, 0.9 + 0.2 * hashf(k as i32, b as i32, 580))); } } for k in 0..n as u32 { let i = b + k * 2; face(&mut m, i, i + 1, i + 2); face(&mut m, i + 1, i + 3, i + 2); } };
        for (k, c) in lines.iter().enumerate() { if lod == 1 && k % 2 == 1 { continue; } let c = *c; lay(&|t, s| f(c + s * 0.010, t)); lay(&|t, s| f(t, c + s * 0.015)); }
    }
    if lod == 0 {
        // knotted fringe on the two short ends
        for e in [0.0f32, 1.0] { for k in 0..34 { let v = (k as f32 + 0.5) / 34.0; let j = hashf(k, e as i32, 581); let p = f(e, v); let o = if e > 0.5 { 1.0 } else { -1.0 }; m.with(PLAIN).tube(&[(p, 0.010), (add(p, [o * 0.05, 0.004, 0.012 * (j - 0.5)]), 0.007), (add(p, [o * (0.09 + 0.04 * j), -0.012, 0.05 * (j - 0.5)]), 0.003)], 3, mul(linen, 0.85 + 0.25 * j), 0., 1); } }
    }
    let y = 0.085;
    // basket of dark willow, linen turned over its rim, loaves standing in it
    let wick = hex(0x5e3c2a);
    let bx = [-1.08f32, y - 0.01, -0.28];
    basket(&mut m, Xf::at(bx), 0.27, 0.33, [11, 0, 0][lod as usize], wick);
    if lod < 2 {
        let n = [30usize, 10][lod as usize];
        m.mat = CLOTH;
        kit::sheet(&mut m, n, 5, |u, v| { let a = u * TAU; let w = 0.030 * (a * 7.0 + 1.0).sin() + 0.020 * (a * 11.0).sin(); let (r, h) = [(0.20f32, 0.24f32), (0.255, 0.335), (0.295, 0.375), (0.330, 0.330), (0.335 + w * 0.6, 0.265 + w), (0.325 + w * 0.6, 0.215 + w * 1.6)][(v * 5.0).round() as usize]; let q = r + w * 0.5 * v; Vert { p: add(bx, [a.cos() * q, h, a.sin() * q]), n: norm([a.cos() * (0.2 + v), 0.9 - v * 0.8, a.sin() * (0.2 + v)]), uv: [u * 3.0, v * 0.5], c: mul(hex(0xd0c3a4), 0.80 + 6.0 * w - 0.15 * v) } });
        let h: Vec<(V3, f32)> = (0..=14).map(|k| { let a = k as f32 / 14.0 * PI; (add(bx, [a.cos() * 0.30, 0.31 + a.sin() * 0.36, 0.02 * (a * 14.0).sin()]), 0.019) }).collect();
        for s in 0..[2, 1][lod as usize] { let p: Vec<(V3, f32)> = h.iter().enumerate().map(|(k, (p, r))| (add(*p, [0., 0., 0.016 * ((k + s * 7) as f32 * 1.6).sin()]), *r)).collect(); m.with(BEAM).tube(&p, [6, 4][lod as usize], mul(wick, 1.0 + 0.25 * s as f32), 0., 1); }
        for k in 0..4 { let a = k as f32 * 1.4 + 0.4; let o = add(bx, [0.07 * a.cos(), 0.27, 0.07 * a.sin()]); let d = norm([0.35 * a.cos() - 0.2, 1.0, 0.35 * a.sin()]); let xx = norm(cross(d, [0.1, 0., 1.])); loaf(&mut m, Xf { x: mul(xx, 0.52), y: mul(cross(d, xx), 0.52), z: mul(d, 0.62), o: add(o, mul(d, 0.10)) }, lod); }
        heap(&mut m, add(bx, [0.08, 0.31, -0.08]), [0.13, 0.10], [0.05; 3], [6, 2][lod as usize], hex(0xc2993c), 8);
    }
    // loaf and board
    loaf(&mut m, Xf::yaw([0.52, y + 0.03, 0.10], -0.75, [1.12, 1.25, 1.0]), lod.min(1));
    let bo = Xf::yaw([0.02, y, -0.18], 0.35, [1.; 3]);
    let mut b = Mesh::default();
    b.mat = BEAM;
    kit::block(&mut b, Xf::at([0.; 3]), [0.78, 0.035, 0.34], 0.03, 0.004, mul(wood(), 1.25), lod, 5);
    if lod == 0 {
        for k in 0..9 { let j = |q| hashf(k, q, 582); kit::tuft(&mut b, [0.16 - 0.40 * j(1), 0.055 + 0.02 * j(2), 0.10 * (j(3) - 0.2)], norm([j(4) - 0.5, 0.8, j(5) - 0.5]), UP, 0.17, j(6) * 6.0, mul(hex(0x7f9e46), 0.8 + 0.4 * j(2)), SPRIG); }
        for (k, (x, z)) in [(-0.06f32, 0.06f32), (-0.14, -0.01), (0.03, 0.10)].into_iter().enumerate() { b.with(PLAIN).blob([x, 0.075, z], [0.052, 0.046, 0.052], 9, hex(0xa83c28), 0.03, k as u32); b.tube(&[([x, 0.115, z], 0.012), ([x + 0.01, 0.135, z], 0.004)], 5, hex(0x5a6b30), 0., 1); }
        wedge(&mut b, frame([-0.27, 0.035, 0.0], 0.5), 0.20, 0.05, hex(0xd9c88c));
        for k in 0..4 { let o = [0.24 - 0.055 * k as f32, 0.036 + 0.012 * k as f32, -0.05]; b.with(PLAIN).blob(o, [0.062, 0.010, 0.085], 9, mul(hex(0xdcc08e), 0.95 + 0.04 * k as f32), 0.03, k as u32); }
        // knife
        b.with(PLAIN).tube(&[([0.10, 0.045, -0.13], 0.004), ([0.36, 0.045, -0.12], 0.012)], 4, hex(0xa9b0b4), 0., 1); b.with(BEAM).tube(&[([0.36, 0.047, -0.12], 0.015), ([0.50, 0.047, -0.115], 0.013)], 6, mul(wood(), 0.7), 0., 1);
    }
    m.add(&b, bo);
    wedge(&mut m, frame([0.90, y, -0.42], -0.35), 0.40, 0.17, hex(0xcfae58));
    if lod < 2 {
        let c = hex(0x8c8f90);
        let mut q = Mesh::default();
        q.with(PLAIN).lathe(&[(0.07, 0., mul(c, 0.7), 0.), (0.15, 0.035, c, 0.), (0.185, 0.09, mul(c, 1.2), 0.), (0.170, 0.088, mul(c, 1.1), 0.), (0.13, 0.045, mul(c, 0.6), 0.), (0., 0.035, mul(c, 0.6), 0.)], [20, 9][lod as usize], 0., 1);
        heap(&mut q, [0.07, 0.03, 0.02], [0.09, 0.10], [0.036; 3], [7, 3][lod as usize], hex(0x9c2f2a), 14);
        heap(&mut q, [-0.07, 0.035, -0.01], [0.085, 0.11], [0.017, 0.014, 0.024], [26, 3][lod as usize], hex(0xa87842), 15);
        m.add(&q, Xf::at([0.42, y, -0.68]));
    }
    // bottle: thick glass, the drink stands blue in it, ribbed pewter cap
    let mut q = Mesh::default();
    let g = [22usize, 10, 6][lod as usize];
    let (gl, dr) = (hex(0x8fb7b4), hex(0x2f7f96));
    q.with(PLAIN).lathe(&[(0.10, 0., mul(gl, 0.55), 0.), (0.135, 0.015, mul(gl, 1.1), 0.), (0.138, 0.05, mul(dr, 0.75), 0.), (0.134, 0.15, dr, 0.), (0.128, 0.19, mul(dr, 1.35), 0.), (0.126, 0.195, mul(gl, 1.35), 0.), (0.105, 0.26, mul(gl, 1.0), 0.), (0.068, 0.32, mul(gl, 1.25), 0.), (0.066, 0.345, mul(gl, 0.8), 0.)], g, 0., 1);
    if lod == 0 { for k in 0..8 { let a = k as f32 * TAU / 8.0; q.tube(&[([a.cos() * 0.134, 0.03, a.sin() * 0.134], 0.006), ([a.cos() * 0.128, 0.18, a.sin() * 0.128], 0.006), ([a.cos() * 0.104, 0.255, a.sin() * 0.104], 0.004)], 4, mul(gl, 1.25), 0., 1); } }
    let p = hex(0x9a9a98);
    q.lathe(&[(0.080, 0.335, mul(p, 0.6), 0.), (0.082, 0.36, p, 0.), (0.074, 0.368, mul(p, 0.6), 0.), (0.080, 0.38, mul(p, 1.15), 0.), (0.072, 0.392, mul(p, 0.6), 0.), (0.072, 0.41, mul(p, 1.1), 0.), (0.045, 0.43, mul(p, 1.2), 0.), (0., 0.435, p, 0.)], g, 0., 1);
    m.add(&q, Xf::at([1.02, y, 0.30]));
    m
}
/// Cut of cheese: rind at the back, three holes.
fn wedge(m: &mut Mesh, x: Xf, l: f32, h: f32, c: C3) {
    let mut q = Mesh::default();
    q.mat = PLAIN;
    let (a, b) = (l * 0.5, l * 0.32);
    let base = [[-a, 0., -b], [a, 0., -b * 0.8], [a, 0., b * 0.8], [-a * 0.9, 0., b]];
    let up = |p: V3| [p[0] * 0.985, h, p[2] * 0.985];
    for k in 0..4 { let (p, r) = (base[k], base[(k + 1) % 4]); let n = norm(cross(UP, sub(r, p))); let n = if dot(n, p) < 0.0 { mul(n, -1.0) } else { n }; let i = q.pos.len() as u32; for (v, t) in [(p, 0.72f32), (r, 0.76), (up(r), 1.0), (up(p), 0.98)] { q.v(v, n, [0.; 2], G0, mul(c, if k == 1 { 0.7 } else { 1.0 } * t)); } face(&mut q, i, i + 1, i + 2); face(&mut q, i, i + 2, i + 3); }
    let i = q.pos.len() as u32;
    for p in base { q.v(up(p), UP, [0.; 2], G0, mul(c, 1.18)); }
    face(&mut q, i, i + 1, i + 2); face(&mut q, i, i + 2, i + 3);
    for (u, v) in [(-0.3f32, 0.55f32), (0.25, 0.35), (0.05, 0.75)] { q.blob([u * l, v * h, -b * 0.90], [0.026, 0.022, 0.008], 6, mul(c, 0.55), 0., 1); }
    m.add(&q, x);
}
/// Small fire in a ring of stones, kettle on a tripod.
pub fn fire(lod: u8) -> Mesh {
    let mut m = Mesh::default();
    for k in 0..9 { let a = k as f32 * 0.7; let j = hashf(k, 1, 583); m.mat = ROCK; kit::block(&mut m, frame([a.sin() * 0.45, -0.05, a.cos() * 0.45], a + j), [0.26 + 0.06 * j, 0.17 + 0.06 * j, 0.20], 0.05, 0.03, mul(stone(), 0.62 + 0.25 * j), lod, 40 + k as u32); }
    m.with(PLAIN).blob([0., 0., 0.], [0.36, 0.05, 0.36], 8, hex(0x4a4442), 0.2, 1);
    for k in 0..4 { let a = k as f32 * 1.57 + 0.3; kit::limb(&mut m, &[([a.cos() * 0.34, 0.06, a.sin() * 0.34], 0.045), ([-a.cos() * 0.10, 0.18, -a.sin() * 0.10], 0.038)], 6, hex(0x3f2d22), 0.2, BARK, 0.4, k as u32); }
    for k in 0..3 { let a = k as f32 * 2.1 + 0.4; kit::limb(&mut m, &[([a.cos() * 0.72, 0., a.sin() * 0.72], 0.026), ([0.03 * a.cos(), 1.22, 0.03 * a.sin()], 0.020), ([-0.05 * a.cos(), 1.36, -0.05 * a.sin()], 0.016)], 5, wood(), 0.1, BEAM, 1.0, k as u32); }
    let i = iron();
    m.with(PLAIN).tube(&[([0., 1.2, 0.], 0.008), ([0., 0.86, 0.], 0.008)], 4, i, 0., 1);
    m.lathe(&[(0.05, 0.48, i, 0.), (0.15, 0.52, i, 0.), (0.18, 0.60, mul(i, 1.3), 0.), (0.13, 0.70, i, 0.), (0.07, 0.73, mul(i, 1.4), 0.), (0., 0.75, i, 0.)], [16, 8, 6][lod as usize], 0., 1);
    m.tube(&[([0.15, 0.60, 0.], 0.03), ([0.24, 0.66, 0.], 0.02), ([0.28, 0.73, 0.], 0.014)], 6, i, 0., 1);
    if lod == 0 { let p: Vec<(V3, f32)> = (0..=8).map(|k| { let a = k as f32 / 8.0 * PI; ([a.cos() * 0.13, 0.69 + a.sin() * 0.17, 0.], 0.009) }).collect(); m.tube(&p, 4, i, 0., 1); }
    crate::town::glow(&mut m, 2.0, |m| for k in 0..6 { let a = k as f32 * 1.05; let h = 0.24 + 0.14 * hashf(k, 3, 583); m.tube(&[([a.cos() * 0.11, 0.10, a.sin() * 0.11], 0.05), ([a.cos() * 0.09, 0.10 + h * 0.5, a.sin() * 0.09], 0.04), ([a.cos() * 0.03, 0.10 + h, a.sin() * 0.03], 0.003)], 6, if k % 2 == 0 { hex(0xf08a30) } else { hex(0xffd070) }, 0.2, k as u32); });
    m
}
/// By the lake road, where the old set piece was, and on the hill of the first painting.
pub fn lay(w: &World, l: &mut Layout) {
    let lying = |x: f32, z: f32, yaw: f32| {
        let up = norm([w.height(x - 1.2, z) - w.height(x + 1.2, z), 2.4, w.height(x, z - 1.2) - w.height(x, z + 1.2)]);
        let f = [yaw.sin(), 0., yaw.cos()];
        let r = norm(cross(up, f));
        Xf { x: r, y: up, z: cross(r, up), o: [x, w.height(x, z) - 0.01, z] }
    };
    let mut at = vec![];
    if let Some(e) = w.net.roads.get(3).and_then(|r| r.get(r.len().saturating_sub(6)).copied().zip(r.last().copied())) {
        let (p, q) = e;
        let t = (q[0] - p[0]).atan2(q[2] - p[2]);
        let (x, z) = (p[0] + t.cos() * 7.0, p[2] - t.sin() * 7.0);
        at.push(lying(x, z, t));
        let f = Xf::yaw([x, 0., z], t + PI, [1.; 3]).p([-2.3, 0., -0.6]);
        l.sets.push(Set { name: "fogueira", lod: vec![(fire(0), 25.0), (fire(1), 120.0)], at: vec![Xf::at([f[0], w.height(f[0], f[2]), f[2]])], boxes: vec![Bx::span([-0.4, 0., -0.4], [0.4, 0.5, 0.4])], chunk: 64.0, shadow: true, ..Default::default() });
    }
    // seen from behind his left shoulder: he sits on the far edge, food to his left
    let yaw = 103.0f32.to_radians();
    let c = Xf::yaw([-972.0, 0., 1548.0], yaw, [1.; 3]).p([-0.62, 0., -0.55]);
    at.push(lying(c[0], c[2], yaw));
    l.sets.push(Set { name: "piquenique", lod: vec![(spread(0), 20.0), (spread(1), 70.0), (spread(2), 200.0)], at, chunk: 64.0, shadow: true, ..Default::default() });
}
