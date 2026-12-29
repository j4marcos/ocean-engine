//! Triangle cost of every kit part at each level, for KIT.md.
use ocean_engine::{kit::*, mesh::*};
fn main() {
    let (u, n, o) = ([1.0f32, 0., 0.], [0.0f32, 0., 1.], [0.0f32; 3]);
    let c = stone();
    let list: Vec<(&str, Box<dyn Fn(&mut Mesh, u8)>)> = vec![
        ("panel", Box::new(move |m, l| panel(m, o, u, 4., 3., c, 0.2, 0.2, l))),
        ("beam 2 m", Box::new(move |m, l| beam(m, o, [0., 2., 0.], n, 0.2, 0.1, c, l, 1))),
        ("beam 4 m", Box::new(move |m, l| beam(m, o, [0., 4., 0.], n, 0.2, 0.1, c, l, 1))),
        ("post 2 m", Box::new(move |m, l| post(m, o, [0., 2., 0.], 0.2, 0.2, c, l, 1))),
        ("block", Box::new(move |m, l| block(m, Xf::at(o), [1.; 3], 0.1, 0.02, c, l, 1))),
        ("quoins 3 m", Box::new(move |m, l| quoins(m, o, 1., 1., 3., c, l, 1))),
        ("plinth 4 m", Box::new(move |m, l| plinth(m, o, u, 4., 0.4, c, l, 1))),
        ("corbel", Box::new(move |m, _| corbel(m, o, n, 0.3, 0.5, 0.5, ROCK, c))),
        ("buttress", Box::new(move |m, l| buttress(m, o, n, 0.8, 1., 5., c, l))),
        ("finial", Box::new(move |m, _| finial(m, o, 1.))),
        ("window reta", Box::new(move |m, l| window(m, o, u, 1., 1.3, 0., false, l, 1))),
        ("window reta + folhas", Box::new(move |m, l| window(m, o, u, 1., 1.3, 0., true, l, 1))),
        ("window ogival", Box::new(move |m, l| window(m, o, u, 1., 1.3, 0.6, false, l, 1))),
        ("doorway pedra", Box::new(move |m, l| doorway(m, o, 1.3, 2.3, 0.42, true, l, 1))),
        ("doorway madeira", Box::new(move |m, l| doorway(m, o, 1.3, 2.3, 0.1, false, l, 1))),
        ("Roof 8x9", Box::new(move |m, l| Roof::new(4., 4.5, 3., 5., CLAY, clay()).build(m, l, 1))),
        ("Roof::dormer", Box::new(move |m, l| Roof::new(4., 4.5, 3., 5., CLAY, clay()).dormer(m, 1., 0., 1.4, 1., 0.6, l, 1))),
        ("chimney", Box::new(move |m, l| chimney(m, 0., 0., 0., 4., 1., STONES, c, l, 1))),
        ("framing 6x2.9, 2 janelas", Box::new(move |m, l| framing(m, o, u, 6., 2.9, &[1.5, 4.5], 1., 1, l, 1))),
        ("turret", Box::new(move |m, l| turret(m, o, 1.5, 3., 7., 5., (SLATE, slate()), l))),
        ("gallery 7 m", Box::new(move |m, l| gallery(m, 0., 7., 3., 0., 1., l, 1))),
        ("awning 3.5 m", Box::new(move |m, l| awning(m, o, u, 3.5, 1.5, 0.5, [c, c], l))),
        ("laundry 5 panos", Box::new(move |m, l| laundry(m, o, [4., 0., 0.], 5, l, 1))),
        ("creeper n=40", Box::new(move |m, _| creeper(m, &[o, [0., 3., 0.]], n, 0.8, 40, 1))),
        ("posy n=20", Box::new(move |m, l| posy(m, o, [0.4; 3], 20, Some(c), l, 1))),
        ("sign", Box::new(move |m, l| sign(m, o, n, 1, l))),
    ];
    for (name, f) in list { let t: Vec<usize> = (0..3).map(|l| { let mut m = Mesh::default(); f(&mut m, l); m.idx.len() / 3 }).collect(); println!("{name} | {} | {} | {}", t[0], t[1], t[2]); }
}
