//! Time-of-day palettes sampled from the reference paintings.
use crate::mesh::{hex, lerp, V3};

#[derive(Clone, Copy)]
pub struct Palette {
    pub sun_dir: V3, pub sun: V3, pub shade: V3,
    pub zenith: V3, pub mid: V3, pub horizon: V3,
    pub fog_near: V3, pub fog_far: V3,
    pub c_lit: V3, pub c_mid: V3, pub c_dark: V3,
    pub deep: V3, pub shallow: V3,
    pub night: f32, pub fog: f32,
}
fn dir(az: f32, el: f32) -> V3 {
    let (a, e) = (az.to_radians(), el.to_radians());
    [a.sin() * e.cos(), e.sin(), -a.cos() * e.cos()]
}
pub const NAMES: [&str; 5] = ["Meio-dia", "Tarde dourada", "Pôr do sol", "Noite", "Esmeralda"];

pub fn preset(i: usize) -> Palette {
    match i % 5 {
        0 => Palette {
            sun_dir: dir(140.0, 52.0), sun: [1.18, 1.08, 0.82], shade: [0.23, 0.39, 0.50],
            zenith: hex(0x1670c4), mid: hex(0x3a9fe0), horizon: hex(0xa5d9ec),
            fog_near: hex(0x2f8dbb), fog_far: hex(0x8fcbe6),
            c_lit: hex(0xfffaec), c_mid: hex(0xc2dae4), c_dark: hex(0x82abc6),
            deep: hex(0x0d4d9e), shallow: hex(0x2fbccb), night: 0.0, fog: 1.0 / 7200.0,
        },
        1 => Palette {
            sun_dir: dir(165.0, 33.0), sun: [1.32, 1.05, 0.66], shade: [0.27, 0.37, 0.50],
            zenith: hex(0x1569b4), mid: hex(0x2f98d2), horizon: hex(0xcfe3d4),
            fog_near: hex(0x457fa6), fog_far: hex(0xb4d2d2),
            c_lit: hex(0xfff0c8), c_mid: hex(0xd9c8a8), c_dark: hex(0x8fa4b0),
            deep: hex(0x0c4796), shallow: hex(0x2fa9bd), night: 0.0, fog: 1.0 / 7600.0,
        },
        2 => Palette {
            sun_dir: dir(262.0, 9.0), sun: [1.55, 0.80, 0.34], shade: [0.27, 0.20, 0.38],
            zenith: hex(0x1f4a94), mid: hex(0xc07f9c), horizon: hex(0xffb540),
            fog_near: hex(0x6d4a78), fog_far: hex(0xea8a5e),
            c_lit: hex(0xffbe5c), c_mid: hex(0xd0808c), c_dark: hex(0x59508a),
            deep: hex(0x4f4684), shallow: hex(0xc97f86), night: 0.12, fog: 1.0 / 7000.0,
        },
        3 => Palette {
            sun_dir: dir(200.0, 38.0), sun: [0.21, 0.36, 0.46], shade: [0.035, 0.095, 0.185],
            zenith: hex(0x05173a), mid: hex(0x0a3560), horizon: hex(0x2a7690),
            fog_near: hex(0x0a3052), fog_far: hex(0x1d5a7a),
            c_lit: hex(0xc99a8e), c_mid: hex(0x3d748e), c_dark: hex(0x174464),
            deep: hex(0x07284e), shallow: hex(0x2496b8), night: 1.0, fog: 1.0 / 7000.0,
        },
        _ => Palette {
            sun_dir: dir(95.0, 40.0), sun: [1.10, 1.14, 0.66], shade: [0.05, 0.29, 0.37],
            zenith: hex(0x0e8ea6), mid: hex(0x14aeb8), horizon: hex(0x58dcc8),
            fog_near: hex(0x078296), fog_far: hex(0x1fbcc0),
            c_lit: hex(0xeafff0), c_mid: hex(0x8adcd4), c_dark: hex(0x3a9cae),
            deep: hex(0x067a98), shallow: hex(0x18d2cc), night: 0.15, fog: 1.0 / 2600.0,
        },
    }
}
pub fn blend(a: &Palette, b: &Palette, t: f32) -> Palette {
    let l = |x: V3, y: V3| lerp(x, y, t);
    let f = |x: f32, y: f32| x + (y - x) * t;
    Palette {
        sun_dir: crate::mesh::norm(l(a.sun_dir, b.sun_dir)), sun: l(a.sun, b.sun), shade: l(a.shade, b.shade),
        zenith: l(a.zenith, b.zenith), mid: l(a.mid, b.mid), horizon: l(a.horizon, b.horizon),
        fog_near: l(a.fog_near, b.fog_near), fog_far: l(a.fog_far, b.fog_far),
        c_lit: l(a.c_lit, b.c_lit), c_mid: l(a.c_mid, b.c_mid), c_dark: l(a.c_dark, b.c_dark),
        deep: l(a.deep, b.deep), shallow: l(a.shallow, b.shallow),
        night: f(a.night, b.night), fog: f(a.fog, b.fog),
    }
}
