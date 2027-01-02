//! Godot-facing engine: loads the world on a worker thread, owns LOD selection and time of day.
use crate::mesh::{Mesh, Xf};
use crate::palette::{self, Palette};
use crate::textures::{self, Tex};
use crate::trees::{self, Tree};
use crate::world::*;
use crate::sight::{Horizon, View};
use crate::{meadow, props, scatter, town, wake};
use godot::classes::image::Format;
use godot::classes::mesh::PrimitiveType;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::*;
use godot::classes::Mesh as Mesh3;
use godot::classes::file_access::{CompressionMode, ModeFlags};
use godot::prelude::*;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

struct Loaded {
    world: World,
    layout: scatter::Layout,
    tex: Vec<Tex>,
    imp: (Tex, Tex),
    species: Vec<[Tree; 2]>,
    /// seconds: unpacking the file, placing things, painting the trees
    took: [f32; 3],
}

/// Can the eye see water inside this terrain tile? Errs on the side of yes.
fn wet(w: &World, eye: Vector3, a: Vector3, size: f32) -> bool {
    let e = [eye.x, eye.y + 2.0, eye.z];
    let mut any = false;
    for k in 0..9 {
        let (x, z) = (a.x + size * (0.08 + 0.42 * (k % 3) as f32), a.z + size * (0.08 + 0.42 * (k / 3) as f32));
        if w.height(x, z) > 0.9 { continue; }
        any = true;
        let blocked = (1..40).any(|s| { let t = (s as f32 / 40.0).powf(1.6); w.height(e[0] + (x - e[0]) * t, e[2] + (z - e[2]) * t) > e[1] + (0.9 - e[1]) * t + 1.0 });
        if !blocked { return true; }
    }
    !any
}
struct NearSet { wood: Gd<MultiMesh>, leaf: Gd<MultiMesh>, shade: Option<Gd<MultiMesh>> }
/// A batch the hills may hide: node, middle, radius, top, does it throw shadows, is it drawn now.
struct Chunk { node: Gd<MultiMeshInstance3D>, at: [f32; 2], radius: f32, top: f32, from: f32, reach: f32, shadow: bool, shown: bool }
/// Kind of air around the camera, eased over time: colour near and far, strength, distance scale, forest.
#[derive(Clone, Copy, Default)]
struct Air { near: [f32; 3], far: [f32; 3], k: f32, scale: f32, wood: f32, deep: f32 }

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct OceanEngine {
    base: Base<Node3D>,
    rx: Option<Receiver<Loaded>>,
    pub world: Option<Arc<World>>,
    pub solids: crate::solids::Solids,
    terrain: Option<Gd<MultiMesh>>,
    /// Patches within reach of shadows, on phones only.
    terrain_near: Option<Gd<MultiMesh>>,
    /// and those read off the map of the land (ground_map.gdshader)
    terrain_far: Option<Gd<MultiMesh>>,
    twins: HashMap<(InstanceId, bool, bool), Gd<ShaderMaterial>>,
    /// where in `dressed` a node is
    closet: HashMap<InstanceId, usize>,
    twin_shaders: HashMap<(InstanceId, bool, bool, bool, bool), Gd<Shader>>,
    dressed: Vec<Dressed>,
    /// Worn near the eye only: whole while painted, the light twin while flat.
    lodgers: Vec<(Gd<GeometryInstance3D>, Gd<ShaderMaterial>, Gd<ShaderMaterial>)>,
    leafy: Vec<(Option<Gd<MultiMesh>>, Option<Gd<MeshInstance3D>>, Gd<Mesh3>, Gd<Mesh3>)>,
    tbuf: Vec<f32>,
    tnear: Vec<f32>,
    tfar: Vec<f32>,
    last_sight: f32,
    /// what the three of them were last told to draw
    tlast: [Vec<f32>; 3],
    /// distance from which the lots being laid out are seen at all
    begin: f32,
    /// bounds, from the middle of a lot, at which one mesh takes over from another
    after: f32,
    until: f32,
    /// phones, while building: poured land (grade, square) and the detailed lots it stands for
    skyline: HashMap<(usize, i32, i32), Mesh>,
    quarters: Vec<(Gd<Node3D>, i32, i32)>,
    near: Vec<[NearSet; 2]>,
    tree_cells: HashMap<(i32, i32), Vec<scatter::TreeAt>>,
    grass: Vec<Gd<MultiMeshInstance3D>>,
    gbuf: [Vec<f32>; 4],
    soil: meadow::Soil,
    pub walls: crate::walk::Walls,
    plots: Vec<town::Plot>,
    homes: Vec<[Gd<MultiMesh>; 2]>,
    sails: Vec<Gd<MeshInstance3D>>,
    under: Vec<Gd<MultiMesh>>,
    /// batches filled around the camera: an empty one still costs the whole model, so it is switched off
    loose: Vec<(Gd<MultiMesh>, Gd<MultiMeshInstance3D>, bool)>,
    /// forest floor already grown, by tile
    under_tiles: HashMap<(i32, i32), Vec<(u8, Xf)>>,
    horizon: Horizon,
    chunks: Vec<Chunk>,
    /// what is drawn after everything near: material and turn
    behind: Vec<(Gd<ShaderMaterial>, i32)>,
    turn: usize,
    /// camera (and sun) the near trees and the forest floor were last chosen for
    seen_from: Option<(View, [f32; 3])>,
    last_homes: Vector3,
    /// above zero the world stands still at this second, so two pictures can be compared
    #[var]
    clock: f64,
    /// visiting someone: hour and clock are theirs
    pub sky_from_afar: bool,
    last_eye: Vector3,
    count: usize,
    sea: Option<Gd<Node3D>>,
    sea_seen: i32,
    /// hidden by a measurement
    sea_off: bool,
    shoals: Vec<Vector3>,
    haunts: Vec<Gd<MultiMeshInstance3D>>,
    air: Air,
    wake: wake::Wake,
    wake_tex: Option<Gd<ImageTexture>>,
    trail: wake::Trail,
    /// water, spray
    wet_mats: Vec<Gd<ShaderMaterial>>,
    spray: Option<Gd<MeshInstance3D>>,
    dabs: Option<Gd<ImageTexture>>,
    sun: Option<Gd<DirectionalLight3D>>,
    ceil_rx: Option<Receiver<(Vec<f32>, [f32; 3])>>,
    ceil_tex: Option<Gd<ImageTexture>>,
    ceil_dir: [f32; 3],
    pal: Palette,
    from: Palette,
    to: usize,
    blend: f32,
    time: f64,
    keep: Vec<Gd<Resource>>,
    /// frames left before the baked world loads; 0 = not used
    baked: u8,
    #[cfg(not(feature = "nothreads"))]
    pool: rayon::ThreadPool,
    #[cfg(feature = "nothreads")]
    ceil_part: (Vec<f32>, [f32; 3]),
    /// milliseconds of the last frame: sky/relight, terrain, trees
    #[var]
    stage_ms: Vector3,
    #[var]
    terrain_nodes: i32,
    /// is the wizard on the hill over the tunnel (or anywhere else) rather than inside it?
    aloft: std::cell::Cell<bool>,
    /// No cast shadows (set_lean).
    plain: bool,
    #[var]
    near_trees: i32,
    #[var]
    tree_total: i32,
}

/// Drawn by OpenGL, as in browsers and phones.
pub fn compat() -> bool { RenderingServer::singleton().get_current_rendering_method().to_string() == "gl_compatibility" }
const CELL_T: f32 = 64.0;
/// Tree versions: whole up to LOD.0, thinned by LOD.1, painted card from LOD.2 to LOD.3.
const LOD: [f32; 4] = if PHONE { [14.0, 38.0, 50.0, 66.0] } else { [42.0, 72.0, 125.0, 165.0] };
/// Refreshed every 5 m, hence the margin.
const NEAR_R: f32 = LOD[3] + 6.0;
const LOD0_R: f32 = LOD[1] + 6.0;
/// Houses closer than this are real ones, with rooms.
const HOME_R: f32 = if PHONE { 24.0 } else { 42.0 };
/// How far off the giants of the old forest are drawn; the haze has them long before.
/// Phones: where the giants of the old forest turn into their plainest version.
const HAZED: f32 = 250.0;
const GIANTS: f32 = if PHONE { 700.0 } else { 1500.0 };
/// How far from the eye a phone draws shadows of things; the land shades itself everywhere (g_ceiling).
const SHADE_R: f32 = 40.0;
/// The same with cast shadows off: only lamps, woven patterns and the view through boughs still ask for the whole material.
const PLAIN_R: f32 = 25.0;
/// Phones: from here on the ground is read off its map; FROM_AFAR.y in common.gdshaderinc.
const GROUND_R: f32 = 84.0;
/// Most pieces of ground drawn at once.
const TILES: usize = if PHONE { 400 } else { 1400 };
/// Phones: side of a square of poured land, and the distances where its two grades take over.
const QUARTER: f32 = 160.0;
const SKYLINE: [f32; 2] = [230.0, 520.0];

const UNDER_R: f32 = if PHONE { 21.0 } else { 46.0 };
/// Beyond this a house is a few flat strokes.
const BLOCK_R: f32 = if PHONE { 54.0 } else { 130.0 };
/// and how far the plainer one keeps its beams and eaves
const DOT_R: f32 = if PHONE { 112.0 } else { 250.0 };
/// Browsers and phones: smaller shadow map and tree cards, lighter grass.
pub const LIGHT: bool = cfg!(any(feature = "nothreads", feature = "phone", target_os = "android"));
/// Phones stall on triangles long before they stall on pixels: everything turns into its simpler version
/// closer by, and the sun only throws shadows around the wizard.
pub const PHONE: bool = cfg!(any(feature = "phone", target_os = "android"));
const K: f32 = if PHONE { 0.4 } else { 1.0 };
/// Cells along one side of a terrain patch. Near ones are still finer than the map of heights.
const PATCH: u32 = if PHONE { 16 } else { 32 };
/// Side of the terrain shadow map. Without threads it is smaller and computed a few rows per frame.
const CEIL_N: usize = if LIGHT { 512 } else { 1024 };
const BAKED: &str = "res://web/world.bin";

fn paint_textures() -> Vec<Tex> {
    vec![textures::strokes(1024, 5200, 34.0, 4.2, 1), textures::strokes(1024, 5600, 26.0, 1.0, 2), textures::noise_tex(1024), textures::leaf_card(512, 0, 3), textures::leaf_card(512, 1, 4), textures::cloud_puffs(1024), textures::leaf_card(512, 2, 3)]
}
fn trees_for(tex: &[Tex]) -> ((Tex, Tex), Vec<[Tree; 2]>) {
    (trees::bake_impostors(&tex[3], &tex[4]), (0..trees::SPECIES).map(trees::species).collect())
}
/// The file as it is, read through Godot: on a phone it lives inside the package.
fn baked_file() -> Option<Vec<u8>> {
    let mut f = FileAccess::open_compressed_ex(BAKED, ModeFlags::READ).compression_mode(CompressionMode::ZSTD).done()?;
    let n = f.get_length() as i64;
    Some(f.get_buffer(n).to_vec())
}
fn unpack(file: &[u8]) -> Loaded {
    let t = std::time::Instant::now();
    let (world, tex) = crate::bake::decode(file);
    let a = t.elapsed().as_secs_f32();
    let layout = scatter::build(&world);
    let b = t.elapsed().as_secs_f32();
    let (imp, species) = trees_for(&tex);
    if PHONE { crate::facade::shared(); }
    Loaded { world, layout, tex, imp, species, took: [a, b - a, t.elapsed().as_secs_f32() - b] }
}
/// What is left of each picture of the atlas once the tree is a few pixels tall: nine corners (foot, waist and top of the
/// crown, then the trunk, in card uv) and the mean colour of its lower and upper half.
fn tufts((n, c): &(Tex, Tex)) -> (PackedVector2Array, PackedVector3Array, PackedVector3Array) {
    let s = trees::CELLPX;
    let (mut shape, mut low, mut high) = (PackedVector2Array::new(), PackedVector3Array::new(), PackedVector3Array::new());
    for row in 0..n.h / s {
        // pixels covered per line, and their middle, over all views from around
        let (mut wide, mut left) = (vec![0.0f32; s], vec![0.0f32; s]);
        for (y, w) in wide.iter_mut().enumerate() { for x in 0..n.w { if n.px[((row * s + y) * n.w + x) * 4 + 3] > 110 { *w += 1.0 / n.w as f32; left[y] += (x % s) as f32 / (s * n.w) as f32; } } }
        let most = wide.iter().copied().fold(0.0, f32::max);
        let top = wide.iter().position(|w| *w > most * 0.06).unwrap_or(0);
        let ground = wide.iter().rposition(|w| *w > 0.004).unwrap_or(s - 1);
        // the crown: two pieces of straight outline that follow the true one most closely; below it stands the trunk
        let mean = |y: usize| { let (a, b) = (y.saturating_sub(s / 64).max(top), (y + s / 64).min(ground)); wide[a..=b].iter().sum::<f32>() / (b - a + 1) as f32 };
        let mut best = (1e9f32, top, ground);
        for waist in (top + 2..ground).step_by(s / 64) { for foot in (waist + 2..=ground).step_by(s / 64) {
            let (w0, w1, w2) = (mean(top), mean(waist), mean(foot));
            let miss = (top..=ground).map(|y| {
                let w = if y <= waist { w0 + (w1 - w0) * (y - top) as f32 / (waist - top) as f32 } else if y <= foot { w1 + (w2 - w1) * (y - waist) as f32 / (foot - waist) as f32 } else { mean(ground - (ground - foot) / 3) };
                (w - wide[y]).powi(2)
            }).sum::<f32>();
            if miss < best.0 { best = (miss, waist, foot); }
        } }
        let (_, waist, foot) = best;
        let centre = |y: usize| left[y] / wide[y].max(1e-4);
        for (y, side) in [(foot, -1.0), (foot, 1.0), (waist, 1.0), (top, 1.0), (top, -1.0), (waist, -1.0)] { shape.push(Vector2::new(centre(y) + mean(y) * 0.52 * side, (y as f32 + 0.5) / s as f32)); }
        // the trunk runs to a point up in the crown
        let stem = mean(ground - (ground - foot) / 3) * if ground - foot > s / 20 { 0.8 } else { 0.0 };
        for side in [-1.0, 1.0] { shape.push(Vector2::new(centre(ground) + stem * side, (ground as f32 + 0.5) / s as f32)); }
        shape.push(Vector2::new(centre(waist), (waist as f32 + 0.5) / s as f32));
        for (out, a, b) in [(&mut high, top, waist), (&mut low, waist, foot + 1)] {
            let (mut sum, mut k) = (Vector3::ZERO, 0.0f32);
            for y in a..b { for x in 0..n.w { let i = ((row * s + y) * n.w + x) * 4; if n.px[i + 3] > 110 { sum += Vector3::new(c.px[i] as f32, c.px[i + 1] as f32, c.px[i + 2] as f32); k += 1.0; } } }
            out.push(sum / (k.max(1.0) * 255.0 * 1.4));
        }
    }
    (shape, low, high)
}
fn load_baked() -> Option<Loaded> { Some(unpack(&baked_file()?)) }

/// Tightest eight-sided outline of every painted tree view, all yaws together, one per row of the atlas:
/// extents along x, y and along the two diagonals x + y and x - y, in units of the cell.
fn outline(t: &Tex) -> (PackedVector4Array, PackedVector4Array) {
    let c = trees::CELLPX;
    let rows = t.h / c;
    let all: Vec<[f32; 8]> = (0..rows).map(|row| {
        let mut e = [1e9f32, -1e9, 1e9, -1e9, 1e9, -1e9, 1e9, -1e9];
        for y in 0..c { for x in 0..t.w {
            if t.px[((row * c + y) * t.w + x) * 4 + 3] < 40 { continue; }
            // far away the picture is blurred: leave a rim
            let (u, v, m) = (((x % c) as f32 + 0.5) / c as f32, (y as f32 + 0.5) / c as f32, 0.02);
            for (k, q) in [u, v, u + v, u - v].into_iter().enumerate() { e[k * 2] = e[k * 2].min(q - m); e[k * 2 + 1] = e[k * 2 + 1].max(q + m); }
        } }
        for q in &mut e[0..4] { *q = q.clamp(0.0, 1.0); }
        e
    }).collect();
    let pick = |a: usize| PackedVector4Array::from_iter(all.iter().map(|e| Vector4::new(e[a], e[a + 1], e[a + 2], e[a + 3])));
    (pick(0), pick(4))
}

fn v3(a: [f32; 3]) -> Vector3 { Vector3::new(a[0], a[1], a[2]) }

pub fn to_mesh(m: &Mesh) -> Gd<ArrayMesh> {
    let mut a = VarArray::new();
    a.resize(13, &Variant::nil());
    a.set(0, &PackedVector3Array::from_iter(m.pos.iter().map(|p| v3(*p))).to_variant());
    a.set(1, &PackedVector3Array::from_iter(m.nrm.iter().map(|p| v3(*p))).to_variant());
    a.set(3, &PackedColorArray::from_iter(m.col.iter().map(|c| Color::from_rgba(c[0], c[1], c[2], c[3]))).to_variant());
    a.set(4, &PackedVector2Array::from_iter(m.uv.iter().map(|c| Vector2::new(c[0], c[1]))).to_variant());
    a.set(5, &PackedVector2Array::from_iter(m.uv2.iter().map(|c| Vector2::new(c[0], c[1]))).to_variant());
    a.set(12, &PackedInt32Array::from_iter(m.idx.iter().map(|i| *i as i32)).to_variant());
    let mut am = ArrayMesh::new_gd();
    if m.ctr.is_empty() { am.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a); } else {
        a.set(6, &PackedFloat32Array::from_iter(m.ctr.iter().flatten().copied()).to_variant());
        // three floats per vertex in CUSTOM0
        am.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a).flags(mesh::ArrayFormat::from_ord(6 << 13)).done();
    }
    // ivy and the like are cut out by their paint: only these need a shader with holes in it
    if PHONE && m.col.iter().any(|c| (15..=18).contains(&(((1.0 - c[3]) * 25.0 + 0.5) as i32))) { am.set_meta("holes", &true.to_variant()); }
    // the flat style shows the same leaves cut to shape instead of painted on a card, see set_flat
    if PHONE && !m.ctr.is_empty() && m.ctr.len() == m.pos.len() && m.sprays() {
        let mut cut = m.clone();
        if m.needles { cut.fingered(); } else { cut.pointed(); }
        am.set_meta("cut", &to_mesh(&cut).to_variant());
    }
    am
}
fn image_tex(w: usize, h: usize, f: Format, bytes: &[u8], mips: bool) -> Gd<ImageTexture> {
    let mut img = Image::create_from_data(w as i32, h as i32, false, f, &PackedByteArray::from(bytes)).expect("image");
    if mips { img.generate_mipmaps(); }
    ImageTexture::create_from_image(&img).expect("texture")
}
fn rgba(t: &Tex) -> Gd<ImageTexture> { image_tex(t.w, t.h, Format::RGBA8, &t.px, true) }
fn floats(v: &[f32]) -> Vec<u8> { v.iter().flat_map(|f| f.to_le_bytes()).collect() }

pub fn material(name: &str) -> Gd<ShaderMaterial> {
    let mut m = ShaderMaterial::new_gd();
    let mut s = load::<Shader>(&format!("res://shaders/{name}.gdshader"));
    if PHONE {
        let code = s.get_code().to_string();
        if !code.contains(PHONE_MARK) {
            s.set_code(&code.replacen("shader_type spatial;", &format!("shader_type spatial;\n{PHONE_MARK}"), 1).replace("#include \"", "#include \"res://shaders/").replace("res://shaders/res://shaders/", "res://shaders/"));
        }
    }
    if let Some((_, g)) = FLAT.iter().find(|f| f.0 == name) { written(&mut s, *g, false); }
    m.set_shader(&s);
    m
}
/// Phones: what ends at `far` metres is painted in over the last of them instead of standing there at once.
fn grow(m: &mut Gd<ShaderMaterial>, far: f32) { if PHONE { m.set_shader_parameter("shrink", &Vector2::new(far * 0.62, far * 0.86).to_variant()); } }
/// What a weak phone may show in flat colours, one group after the other: every face one colour, lit but without a picture
/// on it. Everything starts out painted, as on the PC.
pub const FLAT: [(&str, u32); 10] = [("prop", 1), ("leaf", 2), ("flora", 2), ("impostor", 2), ("grass", 2), ("terrain", 4), ("cap", 4), ("water", 8), ("sky", 16), ("cloud", 16)];
const SOLID_MARK: &str = "#define PHONE\n#define SOLID\n";
thread_local! {
    /// Groups that are flat now, and every shader written from one of the files above: its group, and whether it is the
    /// ship's, which wears its light twin only while it is flat.
    static FLAT_NOW: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static WRITTEN: std::cell::RefCell<HashMap<InstanceId, (u32, bool)>> = std::cell::RefCell::new(HashMap::new());
}
/// Keeps a shader in step with the style of its group.
pub fn written(s: &mut Gd<Shader>, group: u32, moving: bool) {
    if !PHONE || group == 0 { return; }
    WRITTEN.with_borrow_mut(|w| w.insert(s.instance_id(), (group, moving)));
    restyle(s, FLAT_NOW.get() & group != 0, moving);
}
fn restyle(s: &mut Gd<Shader>, flat: bool, moving: bool) {
    let code = s.get_code().to_string();
    let to = if moving { format!("{SOLID_MARK}#define FAR\n") } else { SOLID_MARK.to_string() };
    if code.contains(SOLID_MARK) != flat { s.set_code(&if flat { code.replacen(PHONE_MARK, &to, 1) } else { code.replacen(&to, PHONE_MARK, 1) }); }
}
fn group_of(m: &Gd<ShaderMaterial>) -> u32 { m.get_shader().and_then(|s| WRITTEN.with_borrow(|w| w.get(&s.instance_id()).map(|g| g.0))).unwrap_or(0) }
const PHONE_MARK: &str = "#define PHONE\n";

/// Something that wears its whole material near the eye and the light twin of it (FAR in the shaders) beyond the reach of shadows.
/// `full`: the same twin without a way to dissolve, from .0 to .1 metres, where nothing of it does. A chip that knows a
/// shape to be without holes skips whatever lies behind it.
struct Dressed { node: Gd<GeometryInstance3D>, near: Gd<ShaderMaterial>, far: Gd<ShaderMaterial>, full: Option<(Gd<ShaderMaterial>, f32, f32)>, lo: Vector3, hi: Vector3, wears: u8, lone: bool, group: u32, room: bool, shown: bool }
/// The painted prop material for living wood: counted among the soft things, so no ink runs along boughs and trunks up close.
pub fn bark_material() -> Gd<ShaderMaterial> {
    let mut m = material("prop");
    let code = m.get_shader().unwrap().get_code().to_string().replacen("compare_always, 1;", "compare_always, 0;", 1).replace("\"common.gdshaderinc\"", "\"res://shaders/common.gdshaderinc\"");
    let mut s = Shader::new_gd();
    s.set_code(&code);
    written(&mut s, 1, false);
    m.set_shader(&s);
    m
}
fn push(buf: &mut Vec<f32>, x: &Xf) {
    for r in 0..3 { buf.extend([x.x[r], x.y[r], x.z[r], x.o[r]]); }
}
fn multimesh(mesh: &Gd<ArrayMesh>, n: usize, custom: bool, buf: &[f32]) -> Gd<MultiMesh> {
    let mut mm = MultiMesh::new_gd();
    mm.set_transform_format(TransformFormat::TRANSFORM_3D);
    mm.set_use_custom_data(custom);
    mm.set_mesh(mesh);
    mm.set_instance_count(n as i32);
    // batches filled later are shown wherever their node says; without a box the engine measures every
    // instance again on each upload
    if buf.is_empty() { mm.set_custom_aabb(Aabb::new(Vector3::splat(-40000.0), Vector3::splat(80000.0))); } else { mm.set_buffer(&PackedFloat32Array::from(buf)); }
    mm
}

#[godot_api]
impl INode3D for OceanEngine {
    fn init(base: Base<Node3D>) -> Self {
        let p = palette::preset(1);
        Self { base, rx: None, world: None, terrain: None, terrain_near: None, terrain_far: None, twins: HashMap::new(), closet: HashMap::new(), twin_shaders: HashMap::new(), dressed: vec![], lodgers: vec![], leafy: vec![], tbuf: vec![], tnear: vec![], tfar: vec![], last_sight: 1e9, tlast: Default::default(), begin: 0.0, after: 0.0, until: 0.0, skyline: HashMap::new(), quarters: vec![], near: vec![], tree_cells: HashMap::new(), grass: vec![], gbuf: Default::default(), soil: Default::default(), walls: Default::default(), plots: vec![], homes: vec![], sails: vec![], under: vec![], loose: vec![], under_tiles: HashMap::new(), horizon: Horizon::new(), chunks: vec![], behind: vec![], turn: 0, seen_from: None, last_homes: Vector3::new(1e9, 0., 0.), clock: 0.0, sky_from_afar: false, last_eye: Vector3::new(1e9, 0., 0.), count: 0, sea: None, sea_seen: 0, sea_off: false, shoals: vec![], haunts: vec![], air: Air { scale: 230.0, ..Default::default() }, wake: wake::Wake::new(), wake_tex: None, trail: wake::Trail::new(), wet_mats: vec![], spray: None, dabs: None, sun: None, ceil_rx: None, ceil_tex: None, ceil_dir: [0.; 3], pal: p, from: p, to: 1, blend: 1.0, time: 0.0, keep: vec![], baked: 0, #[cfg(not(feature = "nothreads"))] pool: rayon::ThreadPoolBuilder::new().num_threads(3).build().expect("pool"), #[cfg(feature = "nothreads")] ceil_part: (vec![], [0.0; 3]), stage_ms: Vector3::ZERO, solids: Default::default(), terrain_nodes: 0, aloft: std::cell::Cell::new(true), plain: false, near_trees: 0, tree_total: 0 }
    }
    fn ready(&mut self) {
        let (tx, rx) = channel();
        self.rx = Some(rx);
        // no threads in the browser build: parallel loops then run on this one
        #[cfg(feature = "nothreads")]
        let _ = rayon::ThreadPoolBuilder::new().num_threads(1).use_current_thread().build_global();
        if cfg!(target_os = "android") {
            // a phone takes long to unpack the world, and a game that stands still looks broken
            let Some(file) = baked_file() else { godot_error!("cannot read {BAKED}"); return };
            std::thread::spawn(move || { let _ = tx.send(unpack(&file)); });
            return;
        }
        if self.use_baked() {
            // everything heavy comes from the file, so this fits in one long frame (see `process`)
            self.baked = 2;
            return;
        }
        #[cfg(not(feature = "nothreads"))]
        std::thread::spawn(move || {
            let ((world, layout), (tex, imp, species)) = rayon::join(
                || { let w = World::generate(); let l = scatter::build(&w); (w, l) },
                || {
                    let tex = paint_textures();
                    crate::canvas::shared();
                    let (imp, sp) = trees_for(&tex);
                    (tex, imp, sp)
                },
            );
            let _ = tx.send(Loaded { world, layout, tex, imp, species, took: [0.0; 3] });
        });
        #[cfg(feature = "nothreads")]
        drop(tx);
    }
    fn process(&mut self, dt: f64) {
        self.time = if self.clock > 0.0 { self.clock } else { self.time + dt };
        if self.baked > 0 {
            // let the loading screen reach the display first
            self.baked -= 1;
            if self.baked == 0 {
                self.rx = None;
                let Some(l) = load_baked() else { godot_error!("cannot read {BAKED}"); return };
                self.build(l);
                self.signals().world_ready().emit();
            }
            return;
        }
        if let Some(rx) = &self.rx {
            if let Ok(l) = rx.try_recv() {
                self.rx = None;
                self.build(l);
                self.signals().world_ready().emit();
            }
            return;
        }
        // mill sails: seven turns in two minutes, a little uneven like the wind
        for n in &mut self.sails { n.rotate_object_local(Vector3::BACK, dt as f32 * (0.37 + 0.10 * (self.time as f32 * 0.31).sin())); }
        let t0 = std::time::Instant::now();
        self.update_sky(dt as f32);
        let t1 = t0.elapsed();
        let Some(cam) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) else { return };
        let a = |v: Vector3| [v.x, v.y, v.z];
        let (p, b) = (cam.get_global_position(), cam.get_global_basis());
        let view = View { planes: cam.get_frustum().iter_shared().map(|p| (a(p.normal), p.d)).collect(), eye: a(p), fwd: a(-b.col_c()), right: a(b.col_a()) };
        self.look_around(&view);
        self.select_terrain(&view);
        self.select_grass(&view);
        let t2 = t0.elapsed();
        if (p - self.last_homes).length() > 5.0 {
            self.last_homes = p;
            self.select_homes(p);
            self.redress(p);
        } else if self.last_sight != self.sight() { self.redress(p); }
        let sun = self.pal.sun_dir;
        if self.seen_from.as_ref().map_or(true, |(v, s)| v.stale(&view) || crate::mesh::dot(*s, sun) < 0.9995) {
            self.select_trees(&view);
            let grown = self.select_under(&view);
            self.seen_from = grown.then_some((view, sun));
        }
        for (mm, n, on) in &mut self.loose {
            let any = mm.get_visible_instance_count() != 0;
            if any != *on { *on = any; n.set_layer_mask(any as u32); }
        }
        let ms = |d: std::time::Duration| d.as_secs_f32() * 1000.0;
        self.stage_ms = Vector3::new(ms(t1), ms(t2 - t1), ms(t0.elapsed() - t2));
    }
}

#[godot_api]
impl OceanEngine {
    #[signal]
    fn world_ready();

    #[func]
    pub fn ground(&self, x: f32, z: f32) -> f32 { self.raw(x, z).max(0.0) }

    /// Terrain height, below zero under water.
    #[func]
    pub fn raw(&self, x: f32, z: f32) -> f32 {
        self.world.as_ref().map_or(0.0, |w| { let h = w.height(x, z); if self.aloft.get() { w.net.tunnel.over(x, z).map_or(h, |r| r.max(h)) } else { h } })
    }
    /// From here on, heights are those that matter to someone at `p`: the hill, or the tunnel under it.
    pub fn stand(&self, p: Vector3) { if let Some(w) = &self.world { self.aloft.set(w.net.tunnel.above([p.x, p.y, p.z])); } }
    /// Where feet at `p` come to rest: terrain, floors, steps.
    pub fn floor(&self, p: Vector3) -> f32 { let g = self.raw(p.x, p.z); self.walls.floor([p.x, p.y, p.z], 0.2).map_or(g, |f| f.max(g)) }
    /// Seconds on the clock every shader reads.
    pub fn seconds(&self) -> f32 { self.time as f32 }
    /// Height of the sea near the camera: the same sum as in water.gdshader.
    pub fn swell(&self, x: f32, z: f32) -> f32 {
        let t = self.time as f32;
        crate::noise::smooth(-1.0, -9.0, self.raw(x, z)) * (0.45 * (x * 0.045 + t * 1.1).sin() + 0.35 * (z * 0.07 - t * 1.3 + x * 0.02).sin())
    }
    /// How much a lantern is wanted, 0..1.
    pub fn darkness(&self, p: Vector3, inside: f32) -> f32 {
        let deep = (1.0 - crate::noise::smooth(380.0, 560.0, dist(OLD_FOREST, p.x, p.z))) * (1.0 - crate::noise::smooth(12.0, 30.0, p.y - self.raw(p.x, p.z)));
        crate::noise::smooth(0.25, 0.7, self.pal.night).max(deep * 0.85).max(inside * 0.0)
    }
    #[func]
    fn dabs_texture(&self) -> Option<Gd<ImageTexture>> { self.dabs.clone() }
    /// Door of the house nearest to (x, z), of one kind or any (-1): x, floor, z, yaw it faces.
    #[func]
    fn nearest_home(&self, x: f32, z: f32, kind: i32) -> Vector4 {
        let best = self.plots.iter().filter(|p| kind < 0 || p.kind as i32 == kind).min_by(|a, b| dist((x, z), a.p[0], a.p[2]).total_cmp(&dist((x, z), b.p[0], b.p[2])));
        best.map_or(Vector4::ZERO, |p| { let d = town::door(p); Vector4::new(d[0], d[1], d[2], p.yaw) })
    }

    /// A walk along a ring street of the city (0) or the village (1).
    #[func]
    fn street_walk(&self, town: i32, ring: i32, angle: f32, metres: f32) -> PackedVector2Array {
        town::along(town as usize, ring as usize, angle, metres).into_iter().map(|p| Vector2::new(p.0, p.1)).collect()
    }
    /// Middle of the thickest wood where `kind` leads: 0 oak, 1 spruce, 2 cypress, 3 pine, 4 thicket.
    #[func]
    fn deep_wood(&self, kind: i32) -> Vector3 {
        let mut best = (0.0f32, Vector3::ZERO);
        for ((i, j), v) in &self.tree_cells {
            let c = (*i as f32 * CELL_T + CELL_T * 0.5, *j as f32 * CELL_T + CELL_T * 0.5);
            let k = v.iter().filter(|t| t.kind as i32 == kind).count() as f32;
            let tall = v.iter().filter(|t| t.kind != 4).count() as f32;
            let score = k * (0.3 + k / v.len() as f32) + tall * 0.15;
            if score > best.0 && dist(OLD_FOREST, c.0, c.1) > 900.0 { best = (score, Vector3::new(c.0, self.raw(c.0, c.1), c.1)); }
        }
        best.1
    }
    /// Centre of the shoal nearest to (x, z).
    #[func]
    fn nearest_shoal(&self, x: f32, z: f32) -> Vector3 {
        self.shoals.iter().copied().min_by(|a, b| dist((x, z), a.x, a.z).total_cmp(&dist((x, z), b.x, b.z))).unwrap_or(Vector3::ZERO)
    }

    /// Per-frame state shared with every shader: eye, air of the place, and the stirred field.
    pub fn surroundings(&mut self, touch: &wake::Touch, inside: f32, dt: f32) {
        let Some(w) = self.world.clone() else { return };
        let Some(cam) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) else { return };
        let e = cam.get_global_position();
        use crate::noise::{mix, smooth};
        let agl = e.y - w.height(e.x, e.z).max(0.0);
        let low = 1.0 - smooth(14.0, 34.0, agl);
        let wood = [(0.0, 0.0), (14.0, 0.0), (-14.0, 0.0), (0.0, 14.0), (0.0, -14.0)].iter().map(|(a, b)| w.splat_at(e.x + a, e.z + b)[0]).sum::<f32>() / 5.0;
        // above the crowns the country lies open. On phones, where the same veil lies thicker, it lifts sooner and comes and
        // goes more slowly: whole valleys changed colour between one grove and the next
        let wood = smooth(0.30, 0.62, wood) * if PHONE { 1.0 - smooth(7.0, 18.0, agl) } else { low };
        let old = (1.0 - smooth(430.0, 660.0, dist(OLD_FOREST, e.x, e.z))) * (1.0 - smooth(14.0, 38.0, agl));
        let bowl = (1.0 - smooth(170.0, 330.0, dist(CRYSTAL, e.x, e.z))) * (1.0 - smooth(60.0, 160.0, agl));
        let lagoon = (1.0 - smooth(380.0, 560.0, dist(LOTUS, e.x, e.z))) * self.pal.night * (1.0 - smooth(60.0, 160.0, agl));
        let cold = smooth(120.0, 300.0, e.y);
        let n = self.pal.night;
        let dim = |c: [f32; 3]| [c[0] * mix(1.0, 0.16, n), c[1] * mix(1.0, 0.24, n), c[2] * mix(1.0, 0.42, n)];
        let warm = crate::mesh::lerp([0.13, 0.27, 0.10], [0.05, 0.17, 0.21], cold);
        let glow = crate::mesh::lerp([0.66, 0.80, 0.34], [0.40, 0.68, 0.70], cold);
        // colour, colour, strength, scale
        let zones = [(old, dim([0.0, 0.34, 0.40]), dim([0.10, 1.05, 0.80]), 0.95, 170.0), (bowl, [0.10, 0.055, 0.26], [0.20, 0.17, 0.52], 0.88, 230.0), (lagoon, [0.010, 0.085, 0.27], [0.008, 0.050, 0.19], 0.96, 240.0), (wood * (1.0 - old), dim(warm), dim(glow), if PHONE { 0.42 } else { 0.62 }, 120.0)];
        let sum: f32 = zones.iter().map(|z| z.0).sum();
        let mut to = Air { k: 0.0, wood: wood.max(old), deep: old, ..self.air };
        if sum > 0.001 {
            let avg = |f: &dyn Fn(usize) -> f32| (0..4).map(|q| f(q) * zones[q].0).sum::<f32>() / sum;
            to.near = [0, 1, 2].map(|a: usize| avg(&|q| zones[q].1[a]));
            to.far = [0, 1, 2].map(|a: usize| avg(&|q| zones[q].2[a]));
            to.k = avg(&|q| zones[q].3) * sum.min(1.0);
            to.scale = avg(&|q| zones[q].4);
        }
        let a = &mut self.air;
        // a cut of the camera changes the air at once
        let r = if (e - self.last_eye).length() > 60.0 { 1.0 } else { 1.0 - (-if PHONE { 0.8 } else { 1.8 } * dt).exp() };
        self.last_eye = e;
        for q in 0..3 { a.near[q] += (to.near[q] - a.near[q]) * r; a.far[q] += (to.far[q] - a.far[q]) * r; }
        a.k += (to.k - a.k) * r;
        a.scale += (to.scale - a.scale) * r;
        a.wood += (to.wood - a.wood) * r;
        a.deep += (to.deep - a.deep) * r;
        let a = *a;
        // under a canopy nobody sees far: shadows closer by are cheaper, and finer
        let reach = if PHONE { SHADE_R } else { mix(300.0, 150.0, a.wood).round() };
        if let Some(s) = &mut self.sun { if (s.get_param(light_3d::Param::SHADOW_MAX_DISTANCE) - reach).abs() >= 2.0 { s.set_param(light_3d::Param::SHADOW_MAX_DISTANCE, reach); } }
        for h in &mut self.haunts { h.set_visible(a.wood > 0.02 && inside < 0.9); }
        let mut rs = RenderingServer::singleton();
        rs.global_shader_parameter_set("g_eye", &e.to_variant());
        rs.global_shader_parameter_set("g_air_near", &v3(a.near).to_variant());
        rs.global_shader_parameter_set("g_air_far", &v3(a.far).to_variant());
        rs.global_shader_parameter_set("g_air", &Vector4::new(a.k * (1.0 - inside), a.scale.max(1.0), inside, a.wood).to_variant());
        let now = self.time as f32;
        let on = self.trail.step(touch, now, dt);
        if let Some(s) = &mut self.spray { s.set_visible(on); }
        if on {
            let q = PackedVector4Array::from_iter(self.trail.at.iter().map(|q| Vector4::new(q[0], q[1], q[2], q[3]))).to_variant();
            let b = self.trail.bounds(now);
            for m in &mut self.wet_mats {
                m.set_shader_parameter("trail", &q);
                m.set_shader_parameter("head", &(self.trail.head as i32).to_variant());
                m.set_shader_parameter("trail_box", &Vector4::new(b[0], b[1], b[2], b[3]).to_variant());
            }
        }
        if self.wake.step(touch, dt) || self.wake_tex.is_none() {
            let img = Image::create_from_data(wake::N as i32, wake::N as i32, false, Format::RGBAH, &PackedByteArray::from(self.wake.px.as_slice())).unwrap();
            if let Some(t) = &mut self.wake_tex { t.update(&img); } else {
                let t = ImageTexture::create_from_image(&img).unwrap();
                rs.global_shader_parameter_set("g_wake", &t.to_variant());
                self.wake_tex = Some(t);
            }
            let c = self.wake.centre();
            rs.global_shader_parameter_set("g_wake_o", &Vector4::new(c[0], c[1], wake::SIDE, 0.0).to_variant());
        }
    }

    /// True when a ball at `p` touches terrain or a building. Used by the flight test.
    #[func]
    fn blocked(&self, p: Vector3, r: f32) -> bool { p.y < self.ground(p.x, p.z) + r || self.solids.push([p.x, p.y, p.z], r).is_some() }

    /// Is this point inside anything a spell can lie on: ground, sea, floors, walls, towers?
    pub fn solid(&self, p: Vector3) -> bool {
        let q = [p.x, p.y, p.z];
        p.y < 0.0 || p.y < self.floor(p) || self.walls.hit(q, 0.0) || self.solids.push(q, 0.02).is_some()
    }

    /// Cheaper picture for weak GPUs: no cast shadows, a third of the grass.
    #[func]
    fn set_lean(&mut self, on: bool) {
        if let Some(s) = &mut self.sun { s.set_shadow(!on); }
        self.plain = on;
        RenderingServer::singleton().global_shader_parameter_set("g_plain", &(on as u32 as f32).to_variant());
        // the far ring costs the most for the least
        for g in self.grass.iter_mut().rev().take(meadow::SHARES.len() - 1) { g.set_visible(!on); }
    }

    /// Phones: which groups are in flat colours, bits of FLAT. Can change at any moment.
    #[func]
    fn set_flat(&mut self, groups: i64) {
        let (now, groups) = (FLAT_NOW.get(), groups as u32);
        if !PHONE || now == groups { return; }
        FLAT_NOW.set(groups);
        WRITTEN.with_borrow_mut(|w| w.retain(|id, (g, moving)| {
            let Ok(mut s) = Gd::<Shader>::try_from_instance_id(*id) else { return false };
            restyle(&mut s, groups & *g != 0, *moving);
            true
        }));
        if (now ^ groups) & 2 != 0 {
            for (many, one, whole, cut) in &mut self.leafy {
                let m = if groups & 2 != 0 { &*cut } else { &*whole };
                if let Some(h) = many { h.set_mesh(m); }
                if let Some(h) = one { h.set_mesh(m); }
            }
        }
        for (n, near, far) in &mut self.lodgers { n.set_material_override(if groups & group_of(near) != 0 { &*far } else { &*near }); }
        self.last_homes = Vector3::new(1e9, 0., 0.);
    }

    /// Every material a thing may wear, near and far.
    #[func]
    fn coats(&self, node: Gd<GeometryInstance3D>) -> Array<Gd<Material>> {
        let Some(d) = self.closet.get(&node.instance_id()).map(|i| &self.dressed[*i]) else { return node.get_material_override().into_iter().collect() };
        [Some(&d.near), Some(&d.far), d.full.as_ref().map(|f| &f.0)].into_iter().flatten().map(|m| m.clone().upcast()).collect()
    }

    /// Turns one part of the picture on or off, to measure what it costs.
    #[func]
    fn set_part(&mut self, part: GString, on: bool) {
        match part.to_string().as_str() {
            "shadow" => if let Some(s) = &mut self.sun { self.plain = !on; s.set_shadow(on); RenderingServer::singleton().global_shader_parameter_set("g_plain", &(!on as u32 as f32).to_variant()); },
            // `off` here means: draw what the hills hide too
            "hills" => { self.horizon.off = !on; self.seen_from = None; }
            "order" => for (m, k) in &mut self.behind { m.set_render_priority(if on { *k } else if *k == 4 { -100 } else { 0 }) },
            "grass" => for g in &mut self.grass { g.set_visible(on) },
            other => {
                if other == "water" { self.sea_off = !on; }
                // any group of children: terrain, clouds, water, ...
                for n in self.base().get_children().iter_shared() {
                    if n.get_name().to_string().trim_end_matches(|c: char| c.is_ascii_digit()) == other { n.cast::<Node3D>().set_visible(on); }
                }
            }
        }
    }

    /// Writes the world file the browser build loads instead of generating.
    #[func]
    fn bake(&self, path: GString) -> bool {
        let Some(w) = &self.world else { return false };
        let Some(mut f) = FileAccess::open_compressed_ex(&path, ModeFlags::WRITE).compression_mode(CompressionMode::ZSTD).done() else { return false };
        f.store_buffer(&PackedByteArray::from(crate::bake::encode(w, &paint_textures()).as_slice()))
    }

    /// 0 noon, 1 golden, 2 sunset, 3 night, 4 emerald
    #[func]
    pub fn set_time_of_day(&mut self, i: i32, instant: bool) {
        if !self.sky_from_afar { self.shine(i, instant); }
    }
    pub fn shine(&mut self, i: i32, instant: bool) {
        let i = i.rem_euclid(5) as usize;
        if i == self.to && !instant { return; }
        self.from = self.pal;
        self.to = i;
        self.blend = if instant { 1.0 } else { 0.0 };
        if instant { self.pal = palette::preset(i); self.push_palette(); self.ceiling_now(); }
    }
    /// Seconds this world has lived: waves, wind and clouds follow it.
    pub fn clock_now(&self) -> f64 { self.time }
    /// Leans toward another world's clock, or jumps when it is too far off.
    pub fn follow_clock(&mut self, t: f64) { let d = t - self.time; self.time += if d.abs() > 2.0 { d } else { d * 0.02 }; }
    /// A number for the map: houses, roads and masks. Heights are left out, the packed world rounds them.
    pub fn fingerprint(&self) -> u64 {
        let Some(w) = &self.world else { return 0 };
        let mut h = 0xcbf29ce484222325u64;
        let mut eat = |b: &[u8]| for b in b { h = (h ^ *b as u64).wrapping_mul(0x100000001b3); };
        for p in &w.plots { for v in [p.p[0], p.p[1], p.p[2], p.yaw] { eat(&v.to_le_bytes()); } eat(&[p.kind]); }
        for v in w.net.encode() { eat(&v.to_le_bytes()); }
        for s in w.splat.iter().step_by(97) { eat(s); }
        h
    }
    #[func]
    pub fn time_of_day(&self) -> i32 { self.to as i32 }
    #[func]
    pub fn time_name(&self) -> GString { palette::NAMES[self.to].into() }

    fn update_sky(&mut self, dt: f32) {
        let t = self.time as f32;
        RenderingServer::singleton().global_shader_parameter_set("g_time", &t.to_variant());
        if self.blend < 1.0 {
            self.blend = (self.blend + dt / 7.0).min(1.0);
            let k = self.blend * self.blend * (3.0 - 2.0 * self.blend);
            self.pal = palette::blend(&self.from, &palette::preset(self.to), k);
            self.push_palette();
        }
        // relight terrain shadows off the main thread whenever the sun has moved
        #[cfg(not(feature = "nothreads"))]
        {
        if let Some(rx) = &self.ceil_rx {
            if let Ok((data, dir)) = rx.try_recv() {
                self.ceil_rx = None;
                self.ceil_dir = dir;
                self.upload_ceiling(&data);
            }
        } else if crate::mesh::dot(self.ceil_dir, self.pal.sun_dir) < 0.9999 {
            let (tx, rx) = channel();
            let (w, d) = (self.world.clone().unwrap(), self.pal.sun_dir);
            self.ceil_rx = Some(rx);
            self.pool.spawn(move || { let _ = tx.send((w.shadow_ceiling(d, CEIL_N), d)); });
        }
        }
        #[cfg(feature = "nothreads")]
        self.ceiling_slice();
    }
    #[cfg(feature = "nothreads")]
    fn ceiling_slice(&mut self) {
        if self.ceil_part.0.is_empty() {
            if crate::mesh::dot(self.ceil_dir, self.pal.sun_dir) >= 0.9999 { return; }
            self.ceil_part.1 = self.pal.sun_dir;
        }
        let (dir, row) = (self.ceil_part.1, self.ceil_part.0.len() / CEIL_N);
        let part = self.world.as_ref().unwrap().shadow_ceiling_rows(dir, CEIL_N, row..(row + 6).min(CEIL_N));
        self.ceil_part.0.extend(part);
        if self.ceil_part.0.len() == CEIL_N * CEIL_N {
            let data = std::mem::take(&mut self.ceil_part.0);
            self.ceil_dir = dir;
            self.upload_ceiling(&data);
        }
    }
    fn upload_ceiling(&mut self, data: &[f32]) {
        let img = Image::create_from_data(CEIL_N as i32, CEIL_N as i32, false, Format::RF, &PackedByteArray::from(floats(data).as_slice())).unwrap();
        if let Some(t) = &mut self.ceil_tex { t.update(&img); } else {
            let t = ImageTexture::create_from_image(&img).unwrap();
            RenderingServer::singleton().global_shader_parameter_set("g_ceiling", &t.to_variant());
            self.ceil_tex = Some(t);
        }
    }
    fn use_baked(&self) -> bool {
        // Windows, macOS and phones round sines their own way and would grow a slightly different world
        (LIGHT || cfg!(any(windows, target_os = "macos"))) || Os::singleton().get_cmdline_user_args().as_slice().iter().any(|a| a.to_string() == "baked")
    }
    fn ceiling_now(&mut self) {
        if let Some(w) = self.world.clone() {
            self.ceil_rx = None;
            #[cfg(feature = "nothreads")]
            self.ceil_part.0.clear();
            self.ceil_dir = self.pal.sun_dir;
            let d = w.shadow_ceiling(self.pal.sun_dir, CEIL_N);
            self.upload_ceiling(&d);
        }
    }
    fn push_palette(&mut self) {
        let mut rs = RenderingServer::singleton();
        let p = self.pal;
        for (n, v) in [("g_sun_dir", p.sun_dir), ("g_sun_col", p.sun), ("g_shade_col", p.shade), ("g_zenith", p.zenith), ("g_mid", p.mid), ("g_horizon", p.horizon), ("g_fog_near", p.fog_near), ("g_fog_far", p.fog_far), ("g_cloud_lit", p.c_lit), ("g_cloud_mid", p.c_mid), ("g_cloud_dark", p.c_dark), ("g_water_deep", p.deep), ("g_water_shallow", p.shallow)] {
            rs.global_shader_parameter_set(n, &v3(v).to_variant());
        }
        rs.global_shader_parameter_set("g_night", &p.night.to_variant());
        rs.global_shader_parameter_set("g_fog", &p.fog.to_variant());
        if let Some(s) = &mut self.sun { s.look_at_from_position(v3(p.sun_dir) * 100.0, Vector3::ZERO); }
    }

    fn put(&mut self, mm: &Gd<MultiMesh>, mat: Option<&Gd<ShaderMaterial>>, aabb: Aabb, shadow: bool, vis: f32) -> Gd<MultiMeshInstance3D> {
        let mut n = MultiMeshInstance3D::new_alloc();
        n.set_multimesh(mm);
        if let Some(m) = mat { n.set_material_override(m); }
        n.set_custom_aabb(aabb);
        n.set_cast_shadows_setting(if shadow { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
        if vis > 0.0 { n.set_visibility_range_end(vis); }
        self.base_mut().add_child(&n);
        n
    }
    /// A batch that is filled around the camera.
    fn loose(&mut self, mm: &Gd<MultiMesh>, mat: &Gd<ShaderMaterial>, shadow: bool) -> Gd<MultiMeshInstance3D> {
        let n = self.put(mm, Some(mat), Aabb::new(Vector3::splat(-40000.0), Vector3::splat(80000.0)), shadow, 0.0);
        self.loose.push((mm.clone(), n.clone(), true));
        n
    }
    /// Splits a batch into square chunks so the renderer can cull them.
    /// Children are grouped by name: `homes`, `homes2`, ...
    fn chunks(&mut self, mesh: &Gd<ArrayMesh>, mat: &Gd<ShaderMaterial>, at: &[(Xf, [f32; 4])], size: f32, custom: bool, shadow: bool, vis: f32, pad: f32) { self.chunks_as("props", mesh, mat, at, size, custom, shadow, vis, pad) }
    /// What is seen from far away: phones get it in three grades, each whole lot changing at once.
    fn faraway(&mut self, name: &str, mesh: &Mesh, mat: &Gd<ShaderMaterial>, at: &[(Xf, [f32; 4])], size: f32, shadow: bool, pad: f32, house: bool) {
        if !PHONE { return self.chunks_as(name, &to_mesh(mesh), mat, at, size, false, shadow, 0.0, pad); }
        let first = self.chunks.len();
        self.chunks_as(name, &to_mesh(mesh), mat, at, QUARTER, false, shadow, 0.0, pad);
        for c in &self.chunks[first..] { self.quarters.push((c.node.clone().upcast(), (c.at[0] / QUARTER).floor() as i32, (c.at[1] / QUARTER).floor() as i32)); }
        // the other two are poured into one mesh per piece of land, whatever stands on it
        for (q, cell) in [1.4f32, 2.2].into_iter().enumerate() {
            let m = if house { let m = mesh.hut(); if q > 0 { m.fewer_lights() } else { m } } else if q > 0 { mesh.coarse(if mesh.idx.len() > 300 { 3.2 } else { cell }).fewer_lights() } else { mesh.coarse(cell) };
            let size = QUARTER * (q + 1) as f32;
            for (x, _) in at {
                let at = (q, (x.o[0] / size).floor() as i32, (x.o[2] / size).floor() as i32);
                let g = self.skyline.entry(at).or_default();
                let o = [x.o[0] - (at.1 as f32 + 0.5) * size, x.o[1], x.o[2] - (at.2 as f32 + 0.5) * size];
                g.add(&m, Xf { o, ..*x });
                // where each came from: the shader tells one house from the next by it
                g.ctr.resize(g.pos.len(), x.o);
            }
        }
    }
    /// Phones: the poured pieces of `faraway`. Each hides everything that it stands for, and is itself hidden by the
    /// larger and simpler one, so exactly one version of a place is ever drawn.
    fn raise_skyline(&mut self, town: &Gd<ShaderMaterial>) {
        let mut m = town.duplicate_resource();
        m.set_shader_parameter("merged", &true.to_variant());
        let m = self.twin(&m).unwrap();
        let mut all: HashMap<(usize, i32, i32), Gd<MeshInstance3D>> = HashMap::new();
        for (k, g) in std::mem::take(&mut self.skyline) {
            let size = QUARTER * (k.0 + 1) as f32;
            let mut n = self.single(&g, &m, Vector3::new((k.1 as f32 + 0.5) * size, 0.0, (k.2 as f32 + 0.5) * size), 0.0, 1.0, false);
            n.set_visibility_range_begin(SKYLINE[k.0]);
            self.named(&mut n.clone().upcast(), "skyline");
            all.insert(k, n);
        }
        for (k, n) in &all {
            if k.0 > 0 { continue; }
            if let Some(big) = all.get(&(1, k.1.div_euclid(2), k.2.div_euclid(2))) { let p = n.get_path_to(big); n.clone().set_visibility_parent(&p); }
        }
        for (mut n, i, j) in std::mem::take(&mut self.quarters) {
            if let Some(q) = all.get(&(0, i, j)) { let p = n.get_path_to(q); n.set_visibility_parent(&p); }
        }
    }
    /// Phones: a detailed version is a batch of few, so that its neighbours do not wait beside it unseen: what has
    /// dissolved still costs every one of its corners.
    fn lot(size: f32, vis: f32, mesh: &Mesh) -> f32 { if PHONE && vis > 0.0 && vis < 200.0 && mesh.idx.len() > 900 { size.min(16.0) } else { size } }
    fn chunks_as(&mut self, name: &str, mesh: &Gd<ArrayMesh>, mat: &Gd<ShaderMaterial>, at: &[(Xf, [f32; 4])], size: f32, custom: bool, shadow: bool, vis: f32, pad: f32) {
        let mut g: HashMap<(i32, i32), Vec<&(Xf, [f32; 4])>> = HashMap::new();
        for a in at { g.entry(((a.0.o[0] / size).floor() as i32, (a.0.o[2] / size).floor() as i32)).or_default().push(a); }
        for (_, v) in g {
            let (mut lo, mut hi) = (Vector3::splat(1e9), Vector3::splat(-1e9));
            let mut buf = Vec::with_capacity(v.len() * 16);
            for (x, c) in &v {
                push(&mut buf, x);
                if custom { buf.extend(c); }
                lo = lo.coord_min(v3(x.o));
                hi = hi.coord_max(v3(x.o));
            }
            let c = (lo + hi) * 0.5;
            // origin at the chunk centre so visibility ranges measure from it
            let st = if custom { 16 } else { 12 };
            for k in 0..v.len() { buf[k * st + 3] -= c.x; buf[k * st + 7] -= c.y; buf[k * st + 11] -= c.z; }
            let mm = multimesh(mesh, v.len(), custom, &buf);
            let e = (hi - lo) * 0.5 + Vector3::splat(pad);
            let mut n = self.put(&mm, Some(mat), Aabb::new(-e, e * 2.0), shadow, if vis > 0.0 { vis + size * 0.7 } else { 0.0 });
            n.set_position(c);
            // a far version waits unseen until its nearest member is due
            let begin = self.begin - e.x.hypot(e.z);
            if begin > 0.0 { n.set_visibility_range_begin(begin); }
            if self.after > 0.0 { n.set_visibility_range_begin(self.after); }
            if self.until > 0.0 { n.set_visibility_range_end(self.until); }
            self.chunks.push(Chunk { node: n.clone(), at: [c.x, c.z], radius: e.x.hypot(e.z), top: c.y + e.y, from: self.after, reach: if vis > 0.0 { vis + size * 1.5 + e.x.hypot(e.z) } else { 1e9 }, shadow, shown: true });
            self.named(&mut n.upcast(), name);
        }
    }
    /// Phones: shadows are thrown by a plain version of a thing, whatever version is on show.
    fn shade_only(&mut self, name: &str, mesh: &Mesh, mat: &Gd<ShaderMaterial>, at: &[(Xf, [f32; 4])], pad: f32) {
        let (a, b) = (self.after, self.until);
        (self.after, self.until) = (0.0, 0.0);
        let first = self.chunks.len();
        self.chunks_as(name, &to_mesh(mesh), mat, at, 32.0, false, true, 90.0, pad);
        (self.after, self.until) = (a, b);
        for c in &mut self.chunks[first..] { c.node.set_cast_shadows_setting(ShadowCastingSetting::SHADOWS_ONLY); }
    }
    /// Castle, churches, city wall and terraces: each near and far, dissolving into one another.
    fn city(&mut self, w: &crate::reg_cidade::Works, castle: [f32; 3], town: &Gd<ShaderMaterial>, royal: &Gd<ShaderMaterial>) {
        use crate::reg_cidade as c;
        let band = |m: &Gd<ShaderMaterial>, a: f32, b: f32| { let mut m = m.duplicate_resource(); if b == 170.0 { grow(&mut m, 155.0 * K); } m.set_shader_parameter("band", &Vector4::new((a - 30.0) * K, a * K, (b - 30.0) * K, b * K).to_variant()); m };
        for (k, a, b) in [(0u8, -1.0, 420.0), (1, 390.0, 1e6)] {
            let mut n = self.single(&c::castle(k), &band(royal, a, b), v3(castle), c::CASTLE_YAW, c::CASTLE_K, k == 0);
            self.named(&mut n.clone().upcast(), "castle");
            if k == 0 { n.set_visibility_range_end(420.0 * K + 190.0); } else { n.set_visibility_range_begin((390.0 * K - 210.0).max(0.0)); }
        }
        let place = |l: &[c::Spot], kind: u8, along: f32| -> Vec<(Xf, [f32; 4])> { l.iter().filter(|s| s.kind == kind).map(|s| (Xf::yaw(s.at, s.yaw, if along > 0.0 { [s.len / along, 1., 1.] } else { [1., 1., 1.] }), [0.; 4])).collect() };
        self.chunks_as("works", &to_mesh(&c::washing()), &band(town, -1.0, 170.0), &place(&w.lines, 0, 0.0), 160.0, false, false, 175.0 * K, 6.0);
        for (lod, a, b) in [(0u8, -1.0, 45.0f32), (1, 25.0, 170.0)] { self.chunks_as("works", &to_mesh(&c::garden(lod)), &band(town, a, b), &place(&w.beds, 0, 0.0), 80.0, false, false, (b + 5.0) * K, 4.0); }
        if let Some((at, yaw)) = w.cross { let mut n = self.single(&c::market_cross(0), town, v3(at), yaw, 1.0, true); n.set_visibility_range_end(420.0); }
        const FAR: f32 = 1e6;
        for k in 0..3u8 { for (lod, a, b) in [(0u8, -1.0, 45.0f32), (1, 25.0, 130.0), (2, 105.0, FAR)] {
            let (m, v) = (c::manor(k, lod), if b < FAR { (b + 15.0) * K } else { 0.0 });
            if PHONE { self.begin = (a - 30.0) * K * 0.85; }
            let (mat, at) = (band(town, a, b), place(&w.manors, k, 0.0));
            if lod < 2 { self.chunks_as("works", &to_mesh(&m), &mat, &at, Self::lot(80.0, v, &m), false, !PHONE, v, 16.0); if PHONE && lod == 0 { self.shade_only("shades", &c::manor(k, 2), town, &at, 16.0); } } else { self.faraway("works", &m, &mat, &at, 320.0, true, 16.0, true); }
        } }
        for k in 0..3u8 {
            for (lod, a, b) in [(0u8, -1.0, 70.0f32), (1, 40.0, 220.0), (2, 190.0, FAR)] {
                let v = if b < FAR { (b + 5.0) * K } else { 0.0 };
                if PHONE { self.begin = (a - 30.0) * K * 0.85; }
                let m = band(town, a, b);
                if PHONE && lod == 2 {
                    self.faraway("works", &c::terrace_wall(k, 2), &m, &place(&w.steps, k, 0.0), 200.0, false, 14.0, false);
                    if k > 1 { continue; }
                    self.faraway("works", &c::church(k, 2), &m, &place(&w.churches, k, 0.0), 64.0, false, 50.0, false);
                    self.faraway("works", &c::wall_tower(k, 2), &m, &place(&w.towers, k, 0.0), 200.0, false, 40.0, false);
                    if k == 0 { self.faraway("works", &c::city_wall(2), &m, &place(&w.wall, 0, c::CURTAIN.0), 120.0, false, 20.0, false); }
                    continue;
                }
                self.chunks_as("works", &to_mesh(&c::terrace_wall(k, lod)), &m, &place(&w.steps, k, 0.0), if lod == 0 { 80.0 } else { 200.0 }, false, false, v, 14.0);
                if k > 1 { continue; }
                let (nave, post) = (c::church(k, lod), c::wall_tower(k, lod));
                self.chunks_as("works", &to_mesh(&nave), &m, &place(&w.churches, k, 0.0), Self::lot(64.0, v, &nave), false, lod < 2, v, 50.0);
                self.chunks_as("works", &to_mesh(&post), &m, &place(&w.towers, k, 0.0), Self::lot(200.0, v, &post), false, lod < 2, v, 40.0);
                if k == 0 { self.chunks_as("works", &to_mesh(&c::city_wall(lod)), &m, &place(&w.wall, 0, c::CURTAIN.0), 120.0, false, lod < 2, v, 20.0); }
            }
        }
        self.begin = 0.0;
    }
    /// Every version of a set, each in its own band of distance.
    fn hang(&mut self, s: &scatter::Set) {
        let at: Vec<(Xf, [f32; 4])> = s.at.iter().map(|x| (*x, [0.; 4])).collect();
        let mut near = 0.0f32;
        for (m, far) in s.lod.iter().map(|(m, far)| (m, if *far < 1e5 { far * K } else { *far })) {
            let mut mat = material("prop");
            for (n, v) in &s.tune { mat.set_shader_parameter(*n, &v.to_variant()); }
            let (x, y) = if near > 0.0 { (near * 0.76, near * 0.88) } else { (-2.0, -1.0) };
            mat.set_shader_parameter("band", &Vector4::new(x, y, far * 0.88, far).to_variant());
            if far < 1e5 && far == s.lod.last().unwrap().1 * K { grow(&mut mat, far * 0.94); }
            let big = s.at.iter().map(|x| [x.x, x.y, x.z].map(|a| crate::mesh::dot(a, a)).into_iter().fold(0.0, f32::max)).fold(1.0, f32::max);
            let r = (m.pos.iter().map(|p| crate::mesh::dot(*p, *p)).fold(0.0, f32::max) * big).sqrt();
            let first = self.count + 1;
            // far versions are light: larger lots, fewer draw calls
            let lot = Self::lot(s.chunk.max(far * 0.45), far, m);
            self.chunks_as(s.name, &to_mesh(m), &mat, &at, lot, false, s.shadow, far, r);
            let begin = near * 0.76 - lot * 0.72;
            if begin > 0.0 { for i in first..=self.count { if let Some(n) = self.base().get_node_or_null(&format!("{}{i}", s.name)) { n.cast::<MultiMeshInstance3D>().set_visibility_range_begin(begin); } } }
            near = far;
        }
    }
    fn named(&mut self, n: &mut Gd<Node>, name: &str) { self.count += 1; let c = self.count; n.set_name(&format!("{name}{c}")); }
    fn single(&mut self, mesh: &Mesh, mat: &Gd<ShaderMaterial>, pos: Vector3, yaw: f32, scale: f32, shadow: bool) -> Gd<MeshInstance3D> {
        let mut n = MeshInstance3D::new_alloc();
        n.set_mesh(&to_mesh(mesh));
        n.set_material_override(mat);
        n.set_position(pos);
        n.set_rotation(Vector3::new(0., yaw, 0.));
        n.set_scale(Vector3::splat(scale));
        if !shadow { n.set_cast_shadows_setting(ShadowCastingSetting::OFF); }
        self.base_mut().add_child(&n);
        n
    }

    /// Phones: two plainer versions of a large single piece, for when all of it is far off.
    fn plainer(&mut self, mut n: Gd<MeshInstance3D>, mesh: &Mesh, mat: &Gd<ShaderMaterial>) {
        if !PHONE || mesh.idx.len() < 6000 { return; }
        let b = n.get_aabb();
        let r = b.size.length() * 0.5;
        n.set_visibility_range_end(r + 170.0);
        for (cell, from, to) in [(0.55, r + 170.0, r + 520.0), (1.6, r + 520.0, 0.0)] {
            let mut f = self.single(&mesh.coarse(cell), mat, n.get_position(), n.get_rotation().y, 1.0, false);
            f.set_visibility_range_begin(from);
            f.set_visibility_range_end(to);
        }
    }
    /// A dissolved version is invisible but still passes through the GPU, point by point: phones leave it out
    /// altogether. The margin is for pieces whose middle is not their origin.
    fn within(n: &mut Gd<MeshInstance3D>, far: f32) { if PHONE { n.set_visibility_range_end(far.min(2400.0) + 120.0); } }

    fn build(&mut self, mut l: Loaded) {
        if LIGHT { godot_print!("[engine] carga {:.1?} s", l.took); }
        self.solids = std::mem::take(&mut l.layout.solids);
        self.walls = std::mem::take(&mut l.layout.walls);
        self.plots = l.layout.plots.clone();
        self.dabs = None;
        let mut rs = RenderingServer::singleton();
        let w = Arc::new(l.world);
        self.world = Some(w.clone());
        let tex: Vec<Gd<ImageTexture>> = l.tex.iter().map(rgba).collect();
        self.dabs = Some(tex[1].clone());
        self.soil = meadow::Soil::new(&l.tex[2]);
        let height = image_tex(RES, RES, Format::RF, &floats(&w.h), false);
        let normal = image_tex(RES, RES, Format::RGBA8, w.normal.as_flattened(), true);
        let splat = image_tex(RES, RES, Format::RGBA8, w.splat.as_flattened(), true);
        for (n, t) in [("g_brush", &tex[0]), ("g_dabs", &tex[1]), ("g_noise", &tex[2]), ("g_height", &height), ("g_normal", &normal), ("g_splat", &splat)] {
            rs.global_shader_parameter_set(n, &t.to_variant());
            self.keep.push(t.clone().upcast());
        }
        self.keep.push(crate::studio::hang_paint().upcast());
        let huge = Aabb::new(Vector3::splat(-40000.0), Vector3::splat(80000.0));

        let mut sun = DirectionalLight3D::new_alloc();
        sun.set_shadow(true);
        sun.set_param(light_3d::Param::SHADOW_MAX_DISTANCE, if PHONE { SHADE_R } else { 300.0 });
        // gone by where the light twins take over: no edge of shadow travels with him
        if PHONE { sun.set_param(light_3d::Param::SHADOW_FADE_START, 0.55); }
        sun.set_param(light_3d::Param::SHADOW_NORMAL_BIAS, 1.4);
        sun.set_param(light_3d::Param::SHADOW_BIAS, 0.06);
        sun.set_shadow_mode(if PHONE { directional_light_3d::ShadowMode::ORTHOGONAL } else { directional_light_3d::ShadowMode::PARALLEL_2_SPLITS });
        sun.set_param(light_3d::Param::SHADOW_SPLIT_1_OFFSET, 0.2);
        self.base_mut().add_child(&sun);
        self.sun = Some(sun);
        self.pal = palette::preset(self.to);
        self.push_palette();
        self.ceiling_now();

        // terrain: one 32x32 patch instanced by the quadtree
        let mut g = Mesh::default();
        for j in 0..=PATCH { for i in 0..=PATCH {
            g.v([i as f32 / PATCH as f32, 0., j as f32 / PATCH as f32], [0., 1., 0.], [0.; 2], [0.; 2], [1.; 3]);
            if i < PATCH && j < PATCH { let (a, n) = (j * (PATCH + 1) + i, PATCH + 1); g.idx.extend([a, a + 1, a + n, a + 1, a + n + 1, a + n]); }
        } }
        let mm = multimesh(&to_mesh(&g), TILES, true, &[]);
        let mut m = material("terrain");
        m.set_shader_parameter("cells", &(PATCH as f32).to_variant());
        self.behind.push((m.clone(), 1));
        let far = if PHONE { self.twin(&m) } else { None }.unwrap_or_else(|| m.clone());
        if PHONE { self.behind.push((far.clone(), 1)); }
        self.put(&mm, Some(&far), huge, false, 0.0).set_name("terrain");
        self.terrain = Some(mm);
        if PHONE {
            let mm = multimesh(&to_mesh(&g), 64, true, &[]);
            self.put(&mm, Some(&m), huge, false, 0.0).set_name("terrain2");
            self.terrain_near = Some(mm);
            let mut t = Shader::new_gd();
            t.set_code(&far.get_shader().unwrap().get_code().to_string().replacen("#define FAR\n", "#define FAR\n#define DISTANT\n", 1));
            written(&mut t, 4, false);
            let mut m = far.duplicate_resource();
            m.set_shader(&t);
            self.behind.push((m.clone(), 1));
            let mm = multimesh(&to_mesh(&g), TILES, true, &[]);
            self.put(&mm, Some(&m), huge, false, 0.0).set_name("terrain3");
            self.terrain_far = Some(mm);
        }

        // sky dome, water disc
        let mut dome = Mesh::default();
        dome.blob([0.; 3], [30000.0; 3], if PHONE { 64 } else { 32 }, [1.; 3], 0.0, 0);
        let m = material("sky");
        self.behind.push((m.clone(), 4));
        let mut d = self.single(&dome, &m, Vector3::ZERO, 0.0, 1.0, false);
        d.set_name("SkyDome");
        d.set_custom_aabb(huge);
        // phones: beyond SEA_R the sea needs neither mirror nor wake, so the disc comes in two pieces
        const SEA_R: f32 = 720.0;
        let (rings, seg) = if PHONE { (70u32, 104u32) } else { (110, 160) };
        let radius = |r: u32| if r == 0 { 0.0 } else { 3.0 * (28000.0f32 / 3.0).powf((r - 1) as f32 / (rings - 1) as f32) };
        let cut = if PHONE { (0..=rings).find(|r| radius(*r) >= SEA_R).unwrap() } else { rings };
        let ring = |from: u32, to: u32| {
            let mut disc = Mesh::default();
            for r in from..=to { for s in 0..=seg {
                let (rad, a) = (radius(r), s as f32 / seg as f32 * std::f32::consts::TAU);
                disc.v([a.cos() * rad, 0., a.sin() * rad], [0., 1., 0.], [0.; 2], [0.; 2], [1.; 3]);
                if r > from && s > 0 { let (r, s) = (r - from, s); let (a, b) = ((r - 1) * (seg + 1) + s - 1, r * (seg + 1) + s - 1); disc.idx.extend([a, b, a + 1, a + 1, b, b + 1]); }
            } }
            disc
        };
        let water = material("water");
        let mut n = self.single(&ring(0, cut), &water, Vector3::ZERO, 0.0, 1.0, false);
        n.set_custom_aabb(huge);
        n.set_name("water");
        self.sea = Some(n.clone().upcast());
        if PHONE {
            let out = self.twin(&water).unwrap();
            let mut o = self.single(&ring(cut, rings), &out, Vector3::ZERO, 0.0, 1.0, false);
            o.set_custom_aabb(huge);
            // a child: shown and hidden together with the near piece
            o.reparent(&n);
            o.set_name("open_sea");
        }
        // drops thrown up behind him: sixteen per point of the trail
        let mut drops = Mesh::default();
        for k in 0..(wake::TRAIL * 16) as i32 {
            let r = |s| crate::noise::hashf(k, 5, s);
            let b = drops.pos.len() as u32;
            for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
                drops.v([x, y, 0.], [0., 0., 1.], [x + 0.5, 0.5 - y], [(k / 16) as f32, if k % 2 == 0 { 1.0 } else { -1.0 }], [r(1), r(2), r(3)]);
                drops.col.last_mut().unwrap()[3] = r(4);
            }
            drops.idx.extend([b, b + 2, b + 1, b, b + 3, b + 2]);
        }
        let spray = material("spray");
        let mut n = self.single(&drops, &spray, Vector3::ZERO, 0.0, 1.0, false);
        n.set_custom_aabb(huge);
        n.set_visible(false);
        self.spray = Some(n);
        self.wet_mats = vec![water, spray];

        // trees: static impostor chunks + near sets refreshed around the camera
        let mut quad = Mesh::default();
        for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] { quad.v([x, y, 0.], [0., 0., 1.], [x + 0.5, 0.5 - y], [0.; 2], [1.; 3]); }
        quad.idx = vec![0, 2, 1, 0, 3, 2];
        let quad = to_mesh(&quad);
        let mut im = material("impostor");
        im.set_shader_parameter("atlas_n", &rgba(&l.imp.0).to_variant());
        im.set_shader_parameter("atlas_c", &rgba(&l.imp.1).to_variant());
        self.behind.push((im.clone(), 2));
        im.set_shader_parameter("fade", &Vector2::new(LOD[2], LOD[3]).to_variant());
        let at: Vec<(Xf, [f32; 4])> = l.layout.trees.iter().map(|t| (Xf::at(t.p), [t.kind as f32, t.s, t.yaw, 0.0])).collect();
        let (sides, slants) = outline(&l.imp.0);
        im.set_shader_parameter("sides", &sides.to_variant());
        im.set_shader_parameter("slants", &slants.to_variant());
        // eight corners: a square frame would be painted mostly with nothing
        let mut eight = Mesh::default();
        for k in 0..8 { eight.v([k as f32, 0., 0.], [0., 0., 1.], [0.; 2], [0.; 2], [1.; 3]); }
        eight.idx = (1..7).flat_map(|k| [0, k, k + 1]).collect();
        // beyond a kilometre a tree is a few pixels and corners cost more than they save
        let mut four = Mesh::default();
        for k in 8..12 { four.v([k as f32, 0., 0.], [0., 0., 1.], [0.; 2], [0.; 2], [1.; 3]); }
        four.idx = vec![0, 1, 2, 0, 2, 3];
        const SWAP: f32 = 1100.0;
        if PHONE {
            // own_way in the shaders: a tree changes up to 15% sooner than the next
            const CARD: f32 = 430.0;
            im.set_shader_parameter("until", &CARD.to_variant());
            self.chunks_as("cards", &to_mesh(&eight), &im, &at, 256.0, true, false, CARD, 32.0);
            let (shape, low, high) = tufts(&l.imp);
            let mut far = material("tuft");
            far.set_shader_parameter("shape", &shape.to_variant());
            far.set_shader_parameter("low", &low.to_variant());
            far.set_shader_parameter("high", &high.to_variant());
            let fan = |v: &[u32], t: &[[u32; 3]]| { let mut m = Mesh::default(); for k in v { m.v([*k as f32, 0., 0.], [0., 0., 1.], [0.; 2], [0.; 2], [1.; 3]); } m.idx = t.concat(); to_mesh(&m) };
            let (six, four) = (fan(&[0, 1, 2, 3, 4, 5, 6, 7, 8], &[[0, 1, 2], [0, 2, 5], [5, 2, 3], [5, 3, 4], [6, 7, 8]]), fan(&[5, 2, 3, 4, 6], &[[0, 1, 2], [0, 2, 3], [0, 4, 1]]));
            // the farther, the fewer and the broader; bushes are lost first
            for (k, (from, to, lot)) in [(CARD, 1400.0f32, 512.0f32), (1400.0, 2600.0, 1024.0), (2600.0, 1e6, 2048.0)].into_iter().enumerate() {
                let mut m = far.duplicate_resource();
                m.set_shader_parameter("span", &Vector2::new(from, to).to_variant());
                let some: Vec<(Xf, [f32; 4])> = at.iter().step_by([1, 3, 7][k]).filter(|(_, c)| k == 0 || c[0] < 3.5).map(|(x, c)| (*x, [c[0], c[1] * [1.0, 1.5, 2.0][k], c[2], c[3]])).collect();
                self.after = (from / 1.15 - lot * 0.72).max(1.0);
                self.until = if to < 1e5 { to + lot * 0.72 } else { 4200.0 + lot * 0.5 };
                self.chunks_as("tufts", if k == 0 { &six } else { &four }, &m, &some, lot, true, false, 4200.0, 32.0);
            }
            (self.after, self.until) = (0.0, 0.0);
        } else {
            self.chunks_as("cards", &to_mesh(&eight), &im, &at, 512.0, true, false, SWAP - 512.0 * 0.7, 32.0);
            let before = self.count;
            self.chunks_as("cards", &to_mesh(&four), &im, &at, 512.0, true, false, 4200.0, 32.0);
            for i in before + 1..=self.count { if let Some(n) = self.base().get_node_or_null(&format!("cards{i}")) { n.cast::<MultiMeshInstance3D>().set_visibility_range_begin(SWAP); } }
        }
        self.tree_total = l.layout.trees.len() as i32;
        for t in &l.layout.trees { self.tree_cells.entry(((t.p[0] / CELL_T).floor() as i32, (t.p[2] / CELL_T).floor() as i32)).or_default().push(*t); }
        let leaf_mat = |needle: bool, lod: bool| { let mut m = material("leaf"); m.set_shader_parameter("card", &tex[if needle { 4 } else { 3 }].to_variant()); if lod { m.set_shader_parameter("lod", &Vector4::new(LOD[0], LOD[1], LOD[2], LOD[3]).to_variant()); } m };
        let mut bark = bark_material();
        bark.set_shader_parameter("cutaway", &true.to_variant());
        // trunks dissolve together with their leaves
        let mut trunk = bark.duplicate_resource();
        trunk.set_shader_parameter("band", &Vector4::new(-2.0, -1.0, LOD[2], LOD[3]).to_variant());
        trunk.set_shader_parameter("moss", &0.30f32.to_variant());
        let mut town = material("prop");
        town.set_shader_parameter("town", &0.62f32.to_variant());
        let mut royal = material("prop");
        royal.set_shader_parameter("town", &0.95f32.to_variant());
        for t in l.species.iter_mut().flatten() { t.leaf.needles = t.needles; }
        for sp in &l.species {
            let sets = [0, 1].map(|q| {
                let t = &sp[q];
                let wood = if t.wood.pos.is_empty() { let mut m = Mesh::default(); m.tri_flat([0.; 3], [0.; 3], [0.; 3], [0.; 3]); to_mesh(&m) } else { to_mesh(&t.wood) };
                let (a, b) = (multimesh(&wood, 128, false, &[]), multimesh(&to_mesh(&t.leaf), 128, false, &[]));
                let i = self.near.len() * 2 + q;
                self.loose(&a, &trunk, q == 0).set_name(&format!("trees{i}"));
                self.loose(&b, &leaf_mat(t.needles, true), q == 1).set_name(&format!("trees{}", i + 100));
                // full trees throw the shadow of the far mesh: a third of the cards, grown to match
                let shade = (q == 0).then(|| {
                    let c = multimesh(&to_mesh(&sp[1].leaf), 128, false, &[]);
                    let mut m = leaf_mat(t.needles, true);
                    m.set_shader_parameter("lod", &Vector4::new(-2.0, -1.0, LOD[2], LOD[3]).to_variant());
                    let mut n = self.loose(&c, &m, true);
                    n.set_cast_shadows_setting(ShadowCastingSetting::SHADOWS_ONLY);
                    c
                });
                NearSet { wood: a, leaf: b, shade }
            });
            self.near.push(sets);
        }

        // meadow
        for (k, r) in meadow::RINGS.iter().enumerate().take(if PHONE { 2 } else { 3 }) {
            let mut m = material("grass");
            m.set_shader_parameter("span", &Vector4::new(r.fade[0], r.fade[1], r.fade[2], r.fade[3]).to_variant());
            m.set_shader_parameter("size", &r.size.to_variant());
            let whole = meadow::tile(k, LIGHT);
            for q in 0..meadow::SHARES.len() - 1 {
                let mm = multimesh(&to_mesh(&meadow::share(&whole, q)), 32, false, &[]);
                let g = self.loose(&mm, &m, false);
                self.grass.push(g);
            }
        }

        // clouds
        let mut cm = material("cloud");
        self.behind.push((cm.clone(), 3));
        cm.set_shader_parameter("puffs", &tex[5].to_variant());
        let cb: Vec<f32> = l.layout.clouds.iter().flatten().copied().collect();
        // a puff is round: cut the empty corners off its card
        let mut round = Mesh::default();
        for k in 0..8 {
            let (s, c) = ((k as f32 + 0.5) * std::f32::consts::FRAC_PI_4).sin_cos();
            let (x, y) = (c * 0.5087, s * 0.5087);
            round.v([x, y, 0.], [0., 0., 1.], [x + 0.5, 0.5 - y], [0.; 2], [1.; 3]);
        }
        round.idx = (1..7).flat_map(|k| [0, k + 1, k]).collect();
        let round = if PHONE { let mut q = Mesh::default(); for (x, y) in [(-0.47f32, -0.47f32), (0.47, -0.47), (0.47, 0.47), (-0.47, 0.47)] { q.v([x, y, 0.], [0., 0., 1.], [x + 0.5, 0.5 - y], [0.; 2], [1.; 3]); } q.idx = vec![0, 2, 1, 0, 3, 2]; q } else { round };
        let mm = multimesh(&to_mesh(&round), l.layout.clouds.len(), false, &cb);
        self.put(&mm, Some(&cm), huge, false, 0.0).set_name("clouds");

        // architecture
        let ly = &l.layout;
        // houses: a closed shell far away; near, a hollow one with its furnished room
        let mut shell = town.duplicate_resource();
        shell.set_shader_parameter("band", &Vector4::new(-2.0, -1.0, HOME_R - 7.0, HOME_R - 1.0).to_variant());
        let mut block = town.duplicate_resource();
        block.set_shader_parameter("band", &Vector4::new(HOME_R - 14.0, HOME_R - 8.0, BLOCK_R, BLOCK_R + 20.0 * K).to_variant());
        let mut dots = town.duplicate_resource();
        dots.set_shader_parameter("band", &Vector4::new(BLOCK_R - 25.0 * K, BLOCK_R - 5.0 * K, DOT_R - 40.0 * K, DOT_R).to_variant());
        let mut specks = town.duplicate_resource();
        specks.set_shader_parameter("band", &Vector4::new(DOT_R - 40.0 * K, DOT_R, 1e6, 2e6).to_variant());
        for (k, h) in ly.houses.iter().enumerate() {
            let at: Vec<(Xf, [f32; 4])> = ly.plots.iter().filter(|p| p.kind as usize == k).map(|p| (Xf::yaw(p.p, p.yaw, [1.; 3]), [0.; 4])).collect();
            if PHONE { self.shade_only("shades", &h.dot, &town, &at, 14.0); }
            self.chunks_as("houses", &to_mesh(&h.far), &block, &at, 80.0, false, !PHONE, BLOCK_R + 20.0 * K, 14.0);
            self.chunks_as("dots", &to_mesh(&h.dot), &dots, &at, 120.0, false, !PHONE, DOT_R, 14.0);
            if PHONE { self.begin = (DOT_R - 40.0 * K) * 0.85; }
            self.faraway("specks", &if PHONE { crate::facade::speck(k) } else { crate::reg_cidade::speck(k) }, &specks, &at, 320.0, true, 14.0, true);
            self.begin = 0.0;
            let mut room = material("prop");
            room.set_shader_parameter("room", &true.to_variant());
            let l = h.lamps.map(|l| Vector4::new(l[0], l[1], l[2], l[3]));
            room.set_shader_parameter("lamp_a", &l[0].to_variant());
            room.set_shader_parameter("lamp_b", &l[1].to_variant());
            let (a, b) = (multimesh(&to_mesh(&h.near), 16, false, &[]), multimesh(&to_mesh(&h.room), 16, false, &[]));
            self.loose(&a, &shell, !PHONE).set_name(&format!("homes{k}"));
            self.loose(&b, &room, false).set_name(&format!("rooms{k}"));
            self.homes.push([a, b]);
        }
        let street = material("prop");
        let (mut posts, mut bits) = (street.duplicate_resource(), street.duplicate_resource());
        grow(&mut posts, 300.0 * K);
        grow(&mut bits, 110.0 * K);
        self.chunks(&to_mesh(&town::lamp_post()), &posts, &ly.lamps.at, 128.0, false, true, 300.0 * K, 3.0);
        for k in 0..3 {
            self.chunks(&to_mesh(&town::clutter(k as u32)), &bits, &ly.clutter[k].at, 96.0, false, false, 110.0 * K, 3.0);
        }
        self.city(&ly.works, ly.castle, &town, &royal);
        for s in &ly.sets { self.hang(s); }
        for (o, yaw) in &ly.sails { let n = self.single(&crate::reg_vila::campo::sails(), &street, v3(*o), *yaw, 1.0, true); self.sails.push(n); }
        let b = ly.bridge;
        godot_print!("[engine] trees {} houses {} rocks {} puffs {} bridge {:.0} m ruin {:.0?}", ly.trees.len(), ly.plots.len(), ly.rocks.iter().map(|h| h.at.len()).sum::<usize>(), ly.clouds.len(), b.2, ly.ruin);
        let bridge = crate::reg_cidade::bridge(b.2, 150.0);
        let n = self.single(&bridge, &town, v3(b.0), b.1, 1.0, true);
        self.plainer(n, &bridge, &town);
        let y = |p: P2| w.height(p.0, p.1);
        let mut masonry = material("prop");
        masonry.set_shader_parameter("moss", &0.12f32.to_variant());
        for (p, o, yaw, look) in &ly.pieces {
            if p.mesh.pos.is_empty() { continue; }
            let m = match look {
                crate::scatter::Look::Tunnel => { let mut m = material("prop"); m.set_shader_parameter("bore", &w.net.tunnel.len.to_variant()); m }
                crate::scatter::Look::Wood => street.clone(),
                crate::scatter::Look::Stone => masonry.clone(),
                crate::scatter::Look::Near | crate::scatter::Look::Far => { let mut m = street.duplicate_resource(); let b = if *look == crate::scatter::Look::Near { Vector4::new(-2.0, -1.0, 90.0 * K, 110.0 * K) } else { Vector4::new(90.0 * K, 110.0 * K, 1e6, 2e6) }; m.set_shader_parameter("band", &b.to_variant()); m }
            };
            let mut n = self.single(&p.mesh, &m, v3(*o), *yaw, 1.0, true);
            if *look == crate::scatter::Look::Near { Self::within(&mut n, 110.0 * K); } else if *look != crate::scatter::Look::Tunnel { self.plainer(n, &p.mesh, &m); }
        }
        self.single(&ly.cap, &material("cap"), Vector3::ZERO, 0.0, 1.0, true);
        let mut fine = material("prop");
        fine.set_shader_parameter("stroke_tile", &24.0f32.to_variant());
        // temple looks toward the twin peak
        let yaw = (TEMPLE.0 - TWIN.0).atan2(TEMPLE.1 - TWIN.1);
        for (lod, band) in [(0u8, [-2.0f32, -1.0, 130.0 * K, 155.0 * K]), (1, [130.0 * K, 155.0 * K, 1e6, 2e6])] {
            let mut q = fine.duplicate_resource();
            q.set_shader_parameter("band", &Vector4::new(band[0], band[1], band[2], band[3]).to_variant());
            let mut n = self.single(&crate::reg_magia::temple(lod), &q, Vector3::new(TEMPLE.0, y(TEMPLE) + 1.5, TEMPLE.1), yaw, 1.0, true);
            if lod == 0 { Self::within(&mut n, band[3]); }
        }

        // hero trees
        let mut mossy = bark_material();
        mossy.set_shader_parameter("moss", &1.0f32.to_variant());
        mossy.set_shader_parameter("cutaway", &true.to_variant());
        // the giants of the old forest are the ones of v0.3.0, bark and leaves; the crooked new ones wait in reg_floresta::arch
        let mut gnarl = material("prop");
        gnarl.set_shader_parameter("moss", &1.0f32.to_variant());
        gnarl.set_shader_parameter("cutaway", &true.to_variant());
        let round_leaf = || { let mut m = leaf_mat(false, false); m.set_shader_parameter("card", &tex[6].to_variant()); m };
        let mut old = bark_material();
        old.set_shader_parameter("moss", &0.25f32.to_variant());
        let [an, few] = trees::pair(crate::reg_floresta::ancient());
        let lp = Vector3::new(LAKE.0, y(LAKE), LAKE.1);
        self.single(&an.wood, &old, lp, 0.0, 1.6, true);
        // whole crown up to 300 m; by then only the third that the far mesh keeps is left
        let mut full = leaf_mat(false, false);
        full.set_shader_parameter("lod", &Vector4::new(190.0, 295.0, 1e6, 2e6).to_variant());
        let mut third = leaf_mat(false, false);
        third.set_shader_parameter("lod", &Vector4::new(-2.0, -1.0, 1e6, 2e6).to_variant());
        self.single(&an.leaf, &full, lp, 0.0, 1.6, false).set_visibility_range_end(300.0);
        self.single(&few.leaf, &third, lp, 0.0, 1.6, false).set_visibility_range_begin(300.0);
        self.single(&few.leaf, &third, lp, 0.0, 1.6, true).set_cast_shadows_setting(ShadowCastingSetting::SHADOWS_ONLY);
        for k in 0..3 {
            let [t, far] = trees::pair(crate::old_wood::arch_tree(k as u32 + 1, false));
            let at = &ly.arches[k].at;
            if PHONE {
                // the lots change hands at one distance, never both at once
                const S: f32 = 64.0;
                self.until = 120.0;
                self.chunks_as("boles", &to_mesh(&t.wood), &gnarl, at, S, false, false, GIANTS, 45.0);
                self.shade_only("crownshade", &crate::old_wood::arch_tree(k as u32 + 1, true).wood, &gnarl, at, 45.0);
                let slim = crate::old_wood::arch_tree(k as u32 + 1, true).wood;
                (self.after, self.until) = (120.0, HAZED);
                self.chunks_as("boles", &to_mesh(&slim), &gnarl, at, S, false, false, GIANTS, 45.0);
                // behind so much haze only the outline is left
                (self.after, self.until) = (HAZED, 0.0);
                self.chunks_as("boles", &to_mesh(&slim.coarse(1.1)), &gnarl, at, S, false, false, GIANTS, 45.0);
                self.after = 0.0;
            } else { self.chunks_as("boles", &to_mesh(&t.wood), &gnarl, at, 256.0, false, true, GIANTS, 45.0); }
            // by 110 m a crown has turned into its third of the cards, so chunks swap unseen
            let mut full = round_leaf();
            full.set_shader_parameter("lod", &Vector4::new(55.0 * K, 110.0 * K, 1e6, 2e6).to_variant());
            let mut few = round_leaf();
            few.set_shader_parameter("lod", &Vector4::new(-2.0, -1.0, 1e6, 2e6).to_variant());
            const S: f32 = 64.0;
            let swap = 110.0 * K + S * 0.75;
            self.chunks(&to_mesh(&t.leaf), &full, at, S, false, false, swap - S * 0.7, 45.0);
            let few_mesh = to_mesh(&far.leaf);
            let before = self.count;
            if PHONE {
                self.until = 130.0;
                self.chunks_as("crowns", &few_mesh, &few, at, S, false, false, GIANTS, 45.0);
                let half = far.leaf.half_the_cards();
                (self.after, self.until) = (130.0, HAZED);
                self.chunks_as("thin", &to_mesh(&half), &few, at, S, false, false, GIANTS, 45.0);
                (self.after, self.until) = (HAZED, 0.0);
                self.chunks_as("thin", &to_mesh(&half.half_the_cards()), &few, at, S, false, false, GIANTS, 45.0);
                self.after = 0.0;
            } else { self.chunks_as("crowns", &few_mesh, &few, at, S, false, true, GIANTS, 45.0); }
            self.chunks_as("crownshade", &if PHONE { to_mesh(&far.leaf.half_the_cards()) } else { few_mesh.clone() }, &few, at, S, false, true, swap - S * 0.7, 45.0);
            for i in before + 1..=self.count {
                if let Some(n) = self.base().get_node_or_null(&format!("crowns{i}")) { n.cast::<MultiMeshInstance3D>().set_visibility_range_begin(swap); }
                if let Some(n) = self.base().get_node_or_null(&format!("crownshade{i}")) { n.cast::<MultiMeshInstance3D>().set_cast_shadows_setting(ShadowCastingSetting::SHADOWS_ONLY); }
            }
        }

        // framing trees on brinks: whole near, slim beyond 80 m, as the arches
        for k in 0..2u32 {
            let [t, far] = trees::pair(crate::reg_floresta::cliff_tree(k, 0));
            let slim = to_mesh(&crate::reg_floresta::cliff_tree(k, 1).wood);
            let at: Vec<(Xf, [f32; 4])> = ly.frames.iter().filter(|f| f.0 == k).map(|f| (Xf::yaw(f.1, f.2, [f.3; 3]), [0.; 4])).collect();
            let mut close = mossy.duplicate_resource();
            close.set_shader_parameter("moss", &0.35f32.to_variant());
            close.set_shader_parameter("plant", &1.0f32.to_variant());
            let mut away = close.duplicate_resource();
            close.set_shader_parameter("band", &Vector4::new(-2.0, -1.0, 62.0, 68.0).to_variant());
            away.set_shader_parameter("band", &Vector4::new(57.0, 62.0, 1e6, 2e6).to_variant());
            let leaf = |a: f32, b: f32| { let mut m = leaf_mat(false, false); m.set_shader_parameter("lod", &Vector4::new(a, b, 1e6, 2e6).to_variant()); m };
            self.chunks_as("boles", &to_mesh(&t.wood), &close, &at, 48.0, false, true, 68.0, 12.0);
            self.chunks_as("boles", &slim, &away, &at, 48.0, false, true, 1400.0, 12.0);
            // chunks hold one tree each, so the change of mesh falls where both look the same
            let before = self.count;
            self.chunks_as("crowns", &to_mesh(&far.leaf), &leaf(-2.0, -1.0), &at, 48.0, false, true, 1400.0, 12.0);
            for i in before + 1..=self.count { if let Some(n) = self.base().get_node_or_null(&format!("crowns{i}")) { n.cast::<MultiMeshInstance3D>().set_visibility_range_begin(100.0 + 48.0 * 0.7); } }
            self.chunks_as("crowns", &to_mesh(&t.leaf), &leaf(50.0, 95.0), &at, 48.0, false, true, 100.0, 12.0);
        }
        // forest floor, planted around the camera
        let mut fern = material("flora");
        let mut wild = material("prop");
        wild.set_shader_parameter("moss", &0.5f32.to_variant());
        for m in [&mut fern, &mut wild] { m.set_shader_parameter("shrink", &Vector2::new(UNDER_R - 14.0, UNDER_R - 3.0).to_variant()); }
        let fungi = fern.clone();
        let floor = [(props::fern(), &fern), (props::herb(1, 0x4f8a3c, None, 0.55, 11, 0.34), &fern), (props::herb(2, 0x5d9444, Some(0x6f7ce0), 0.32, 10, 0.34), &fern), (props::herb(3, 0x6f9a48, Some(0xf4ead0), 0.34, 9, 0.30), &fern), (props::mushrooms(0), &fungi), (props::mushrooms(2), &fungi), (props::log(), &wild), (props::stump(), &wild), (props::mushrooms(1), &fungi), (props::rock(2), &wild), (props::sapling(), &fern)];
        for (m, mat) in &floor {
            let mm = multimesh(&to_mesh(m), 64, false, &[]);
            self.loose(&mm, mat, false).set_name(&format!("under{}", self.under.len()));
            self.under.push(mm);
        }
        // leaves on the wind and beams of light
        for (name, n, side) in [("drift", 260, 34.0f32), ("shaft", 26, 84.0)] {
            let mut buf = vec![];
            for k in 0..n {
                let r = |s| crate::noise::hashf(k, side as i32, s);
                push(&mut buf, &Xf::at([r(1) * side, r(2) * side, r(3) * side]));
                let spore = k % 5 > 2;
                buf.extend([spore as i32 as f32, if spore { 0.022 } else { 0.10 + 0.07 * r(4) }, r(5), r(6)]);
            }
            let mm = multimesh(&quad, n as usize, true, &buf);
            let g = self.put(&mm, Some(&material(name)), huge, false, 0.0);
            self.haunts.push(g);
        }
        // fish
        let (fish, fm) = (to_mesh(&props::fish()), material("fish"));
        for (q, (c, roam, n, s)) in ly.fish.iter().enumerate() {
            let mut buf = vec![];
            for k in 0..*n {
                push(&mut buf, &Xf::at([0.; 3]));
                let r = |s| crate::noise::hashf(k, q as i32, s);
                buf.extend([k as f32 * 0.085 + r(1) * 0.12, *roam, r(2), s * (0.75 + 0.5 * r(3))]);
            }
            let mm = multimesh(&fish, *n as usize, true, &buf);
            let mut node = self.put(&mm, Some(&fm), Aabb::new(Vector3::splat(-12.0), Vector3::splat(24.0)), false, 95.0);
            node.set_position(v3(*c));
            self.shoals.push(v3(*c));
        }
        let mut ruin = material("prop");
        ruin.set_shader_parameter("moss", &0.10f32.to_variant());
        if let Some(v) = &ly.vale { for (m, band) in [(&v.near, [-2.0f32, -1.0, 105.0 * K, 125.0 * K]), (&v.far, [105.0 * K, 125.0 * K, 1e6, 2e6])] {
            let mut q = ruin.duplicate_resource();
            q.set_shader_parameter("band", &Vector4::new(band[0], band[1], band[2], band[3]).to_variant());
            let mut n = self.single(m, &q, v3(ly.ruin.0), ly.ruin.1, 1.0, true);
            Self::within(&mut n, band[3]);
        } }
        self.chunks(&to_mesh(&props::ship()), &town, &ly.ships.at, 512.0, false, true, 5000.0, 40.0);

        // rocks, crystals, lotus
        let mut xm = material("prop");
        xm.set_shader_parameter("glow_day", &0.85f32.to_variant());
        for k in 0..4 { for (lod, band, size, vis) in [(0u8, [-2.0f32, -1.0, 90.0 * K, 110.0 * K], 64.0f32, 110.0f32 * K), (1, [90.0 * K, 110.0 * K, 1e6, 2e6], 256.0, 3000.0)] {
            // fan and the rock it breaks from, near and far version cross-fade
            for (mesh, mat) in [(crate::reg_magia::cluster(k as u32, lod), &xm), (crate::reg_magia::matrix_rock(k as u32, lod), &ruin)] {
                let mut q = mat.duplicate_resource();
                q.set_shader_parameter("band", &Vector4::new(band[0], band[1], band[2], band[3]).to_variant());
                self.chunks(&to_mesh(&mesh), &q, &ly.crystals[k].at, size, false, false, vis, 45.0);
            }
        } }
        let mut lm = material("prop");
        lm.set_shader_parameter("glow_day", &0.18f32.to_variant());
        lm.set_shader_parameter("stroke_tile", &3.0f32.to_variant());
        // full flowers near, a dozen petals farther out; ranges count from the middle of a chunk
        for (mesh, at, far, full) in [(crate::reg_magia::lotus as fn(bool) -> Mesh, &ly.lotus.at, 700.0, 95.0f32 * K), (crate::reg_magia::lilypad, &ly.pads.at, 900.0, 75.0 * K)] {
            self.chunks(&to_mesh(&mesh(false)), &lm, at, 40.0, false, false, full, 4.0);
            let before = self.count;
            self.chunks_as("lilies", &to_mesh(&mesh(true)), &lm, at, 40.0, false, false, far, 4.0);
            for i in before + 1..=self.count { if let Some(n) = self.base().get_node_or_null(&format!("lilies{i}")) { n.cast::<MultiMeshInstance3D>().set_visibility_range_begin(full + 28.0); } }
        }
        self.chunks(&quad, &material("mote"), &ly.motes.at, 512.0, true, false, 0.0, 30.0);
        // canals of the city: stone, water, bridges
        let stream = material("canal");
        for c in crate::canais::all() {
            godot_print!("[canal] cabeca {:.0} {:.0} {:.0} yaw {:.0} fundo {:.1} fim {:.0} {:.0} {:.0} pontes {:?}", c.head[0], c.head[1], c.head[2], c.yaw[0].to_degrees(), c.back, c.tail[0], c.tail[1], c.tail[2], c.bridges.iter().map(|b| (b.at[0] as i32, b.crown as i32, b.at[2] as i32, b.yaw.to_degrees() as i32)).collect::<Vec<_>>());
            let (stone, flow, o) = crate::canais::model(c);
            let mut n = self.single(&stone, &town, v3(o), 0.0, 1.0, true);
            self.named(&mut n.clone().upcast(), "canais");
            if PHONE {
                n.set_visibility_range_end(150.0);
                let mut f = self.single(&stone.coarse(0.8), &town, v3(o), 0.0, 1.0, false);
                f.set_visibility_range_begin(150.0);
                f.set_visibility_range_end(360.0);
                self.named(&mut f.clone().upcast(), "canais");
                f = self.single(&stone.coarse(2.0), &town, v3(o), 0.0, 1.0, false);
                f.set_visibility_range_begin(360.0);
                f.set_visibility_range_end(1800.0);
                self.named(&mut f.clone().upcast(), "canais");
            }
            n = self.single(&flow, &stream, v3(o), 0.0, 1.0, false);
            self.named(&mut n.clone().upcast(), "canais");
        }
        // wide stone footings of the houses that stand by a drop, joined by neighbourhood
        let mut lots: std::collections::BTreeMap<(i32, i32, bool), (Mesh, [f32; 3])> = Default::default();
        let bases = crate::bases::all(&w);
        { let mut q: Vec<_> = bases.iter().map(|b| (b.drop() as i32, b.at[0] as i32, b.at[1] as i32, b.at[2] as i32, b.yaw.to_degrees() as i32)).collect(); q.sort(); godot_print!("[engine] bases {} fundas {:?}", bases.len(), &q[q.len().saturating_sub(24)..]); }
        for (k, b) in bases.iter().enumerate() {
            // on the brink they show from afar; on the low terraces only from the streets
            let e = lots.entry(((b.at[0] / 120.0).floor() as i32, (b.at[2] / 120.0).floor() as i32, b.drop() > 12.5)).or_insert_with(|| (Mesh::default(), b.at));
            e.0.add(&b.model(k as i32), Xf::yaw(crate::mesh::sub(b.at, e.1), b.yaw, [1.; 3]));
        }
        for ((.., brink), (m, o)) in &lots { let mut n = self.single(m, &town, v3(*o), 0.0, 1.0, false); n.set_visibility_range_end(if *brink { 1500.0 } else if PHONE { 300.0 } else { 240.0 }); self.named(&mut n.clone().upcast(), "bases"); }
        let fm = material("waterfall");
        for (p, side, wd) in &ly.falls { self.single(&props::ribbon(p, *side, 5.0, *wd), &fm, Vector3::ZERO, 0.0, 1.0, false); }

        // the near things first: what they cover is then never painted twice
        for (m, k) in &mut self.behind { m.set_render_priority(*k); }

        // birds circling landmarks: switched off for now, at the owner's wish
        const BIRDS: bool = false;
        let bird = to_mesh(&props::bird());
        let bm = material("bird");
        for (c, h, n) in [(CITY, 190.0, 40), (LAKE, 60.0, 22), (LIGHTHOUSE, 70.0, 26), (DELTA, 110.0, 30), (OVERLOOK, 300.0, 18), (VILLAGE, 80.0, 16)].into_iter().filter(|_| BIRDS) {
            let mut buf = vec![];
            for k in 0..n {
                push(&mut buf, &Xf::at([0.; 3]));
                let r = |s| crate::noise::hashf(k, h as i32, s);
                buf.extend([(k / 7) as f32 * 0.21 + (k % 7) as f32 * 0.012 + r(1) * 0.012, 90.0 + 210.0 * ((k / 7) as f32 * 0.37).fract() + r(2) * 16.0, 0.10 + 0.05 * ((k / 7) as f32 * 0.61).fract(), r(3) * 14.0 + 22.0 * (k / 7) as f32]);
            }
            let mm = multimesh(&bird, n as usize, true, &buf);
            let mut node = self.put(&mm, Some(&bm), Aabb::new(Vector3::splat(-350.0), Vector3::splat(700.0)), false, 1700.0);
            node.set_position(Vector3::new(c.0, h, c.1));
        }
        if PHONE { self.raise_skyline(&town); self.dress(); self.leafage(); }
    }

    /// CDLOD: walk the quadtree, cull against the frustum, write one instance buffer.
    fn select_terrain(&mut self, view: &View) {
        let Some(w) = self.world.clone() else { return };
        let planes: Vec<(Vector3, f32)> = view.planes.iter().map(|p| (v3(p.0), p.1)).collect();
        let eye = v3(view.eye);
        let whole = if self.plain { PLAIN_R } else { SHADE_R };
        let (buf, close, far) = (&mut self.tbuf, &mut self.tnear, &mut self.tfar);
        far.clear();
        buf.clear();
        close.clear();
        let mut count = 0usize;
        let mut sea = false;
        // trunks and mist close the view deep inside the old forest; from a common wood one sees out to the sea
        let sight = if self.air.deep > 0.7 { 260.0 } else { 1e9 };
        // roots: the 64 m pyramid has 192 cells per side; level 6 nodes are 4096 m
        let top = 6usize;
        let mut stack: Vec<(usize, i32, i32)> = (0..3).flat_map(|j| (0..3).map(move |i| (top, i, j))).collect();
        while let Some((lv, i, j)) = stack.pop() {
            let size = 64.0 * (1 << lv) as f32;
            let (x, z) = (i as f32 * size - HALF, j as f32 * size - HALF);
            let (n, mm) = &w.mm[lv];
            let (lo, hi) = mm[j as usize * n + i as usize];
            let (a, b) = (Vector3::new(x, lo, z), Vector3::new(x + size, hi, z + size));
            if planes.iter().any(|(nn, d)| {
                let p = Vector3::new(if nn.x > 0.0 { a.x } else { b.x }, if nn.y > 0.0 { a.y } else { b.y }, if nn.z > 0.0 { a.z } else { b.z });
                nn.dot(p) > *d
            }) { continue; }
            let q = Vector3::new(eye.x.clamp(a.x, b.x), eye.y.clamp(a.y, b.y), eye.z.clamp(a.z, b.z));
            if hi < -14.0 { sea = sea || (q - eye).length() < sight; continue; }
            let range = size * if PHONE { 1.8 } else { 2.6 };
            if lv > 0 && (q - eye).length() < range {
                for k in 0..4 { stack.push((lv - 1, i * 2 + (k & 1), j * 2 + (k >> 1))); }
                continue;
            }
            if self.horizon.hides(x + size * 0.5, z + size * 0.5, size * 0.7072, hi) { continue; }
            if count >= TILES { break; }
            count += 1;
            sea = sea || lo < 0.9 && (q - eye).length() < sight && wet(&w, eye, a, size);
            // this node is used from `range` up to twice that; morph over the last part
            let buf = if PHONE && close.len() < 64 * 16 && (q - eye).length() < whole { &mut *close } else if PHONE && (q - eye).length() > GROUND_R { &mut *far } else { &mut *buf };
            buf.extend([size, 0., 0., x, 0., 1., 0., 0., 0., 0., size, z]);
            // a steep place may reach far beyond the range of its piece: morphing too early tears it from its neighbour
            buf.extend([range * if PHONE { 1.72 } else { 1.45 }, range * 1.95, 0.0, 0.0]);
        }
        self.terrain_nodes = count as i32;
        // the water pass copies the whole screen: skip it while hills hide every shore
        self.sea_seen = if sea { 30 } else { (self.sea_seen - 1).max(0) };
        let on = self.sea_seen > 0;
        if let Some(s) = &mut self.sea { if s.is_visible() != on && !self.sea_off { s.set_visible(on); } }
        let [o0, o1, o2] = &mut self.tlast;
        for (t, b, room, old) in [(&mut self.terrain, buf, TILES, o0), (&mut self.terrain_near, close, 64, o1), (&mut self.terrain_far, far, TILES, o2)] {
            let Some(t) = t else { continue };
            let n = b.len() / 16;
            // the same pieces as in the last frame: nothing to hand over
            if PHONE && old == b { continue; }
            old.clone_from(b);
            b.resize(room * 16, 0.0);
            t.set_buffer(&PackedFloat32Array::from(b.as_slice()));
            t.set_visible_instance_count(n as i32);
        }
    }

    /// Refreshes what the hills hide and switches whole batches; a quarter of them per frame.
    fn look_around(&mut self, view: &View) {
        let Some(w) = self.world.clone() else { return };
        // half the diagonal of a 16:9 view of 62 degrees and some; looking steeply down or up sees all around
        let flat = view.fwd[0].hypot(view.fwd[2]);
        let half = if flat < 0.6 { 7.0 } else { 1.05 / flat };
        self.horizon.look(&w, view.eye, view.fwd[2].atan2(view.fwd[0]), half);
        self.turn = (self.turn + 1) % 4;
        let (fx, fz, edge) = (view.fwd[0] / flat.max(0.01), view.fwd[2] / flat.max(0.01), if half < 1.5 { half.cos() } else { -2.0 });
        // trunks and mist close the view deep inside a wood, see select_terrain
        let sight = self.sight();
        for c in self.chunks.iter_mut().skip(self.turn).step_by(4) {
            let (x, z) = (c.at[0] - view.eye[0], c.at[1] - view.eye[2]);
            let d = x.hypot(z);
            // too far to be drawn at all: whatever it is now will do
            if d > c.reach { continue; }
            // a hidden house may still throw its shadow into view; what is out of view waits switched on
            let shown = (d - c.radius).max(c.from) < sight && (c.shadow && d - c.radius < 340.0 || x * fx + z * fz < edge * d - c.radius || !self.horizon.hides(c.at[0], c.at[1], c.radius, c.top));
            if shown != c.shown { c.shown = shown; c.node.set_layer_mask(shown as u32); }
        }
    }

    /// How far one sees through what stands around him.
    fn sight(&self) -> f32 { if PHONE && self.air.deep > 0.7 { 250.0 } else { 1e9 } }

    fn select_grass(&mut self, view: &View) {
        let Some(w) = self.world.clone() else { return };
        for (k, g) in self.grass.chunks(meadow::SHARES.len() - 1).enumerate() {
            meadow::select(k, &w, view, &self.horizon, &mut self.soil, &mut self.gbuf);
            for (g, b) in g.iter().zip(&mut self.gbuf) { if let Some(mut mm) = g.get_multimesh() { Self::fill(&mut mm, b); } }
        }
    }
    /// Uploads 12 floats per instance; the batch grows when it has to and never shrinks.
    fn fill(mm: &mut Gd<MultiMesh>, buf: &mut Vec<f32>) {
        let n = buf.len() / 12;
        if n > 0 {
            let mut cap = mm.get_instance_count() as usize;
            if n > cap { cap = n.next_power_of_two(); mm.set_instance_count(cap as i32); }
            buf.resize(cap * 12, 0.0);
            mm.set_buffer(&PackedFloat32Array::from(buf.as_slice()));
        }
        if mm.get_visible_instance_count() != n as i32 { mm.set_visible_instance_count(n as i32); }
    }
    /// The light twin of a material; None when its shader has none.
    fn twin(&mut self, m: &Gd<ShaderMaterial>) -> Option<Gd<ShaderMaterial>> { self.twin_as(m, true, false) }
    /// `soft`: may dissolve; `holes`: see to_mesh.
    fn twin_as(&mut self, m: &Gd<ShaderMaterial>, soft: bool, holes: bool) -> Option<Gd<ShaderMaterial>> {
        if let Some(t) = self.twins.get(&(m.instance_id(), soft, holes)) { return Some(t.clone()); }
        let s = m.get_shader()?;
        let code = s.get_code().to_string();
        if code.contains("#define FAR\n") { return None; }
        if !code.contains("#ifdef FAR") && !code.contains("terrain.gdshaderinc") { return None; }
        // a lit tunnel keeps its whole paint, and nothing carries code it has no use for
        let given = |k: &str| m.get_shader_parameter(k);
        if given("bore").try_to::<f32>().is_ok_and(|b| b > 0.0) { return None; }
        let mossy = given("moss").try_to::<f32>().is_ok_and(|b| b > 0.2);
        let fades = soft && (given("band").try_to::<Vector4>().is_ok_and(|b| b.w > 0.0) || given("shrink").try_to::<Vector2>().is_ok_and(|b| b.y > 0.0));
        let cuts = given("cutaway").try_to::<bool>().is_ok_and(|b| b);
        let light = self.twin_shaders.entry((s.instance_id(), mossy, fades, holes, cuts)).or_insert_with(|| {
            let mut t = Shader::new_gd();
            t.set_code(&code.replacen(PHONE_MARK, &format!("{PHONE_MARK}#define FAR\n{}{}{}{}", if mossy { "#define MOSSY\n" } else { "" }, if fades { "#define FADES\n" } else { "" }, if holes { "#define HOLES\n" } else { "" }, if cuts { "#define CUTS\n" } else { "" }), 1));
            written(&mut t, group_of(m), false);
            t
        }).clone();
        let mut t = m.duplicate_resource();
        t.set_shader(&light);
        self.twins.insert((m.instance_id(), soft, holes), t.clone());
        Some(t)
    }
    /// After everything stands: finds out what can change clothes.
    fn dress(&mut self) {
        for c in self.base().get_children().iter_shared() {
            let Ok(mut node) = c.try_cast::<GeometryInstance3D>() else { continue };
            let Some(near) = node.get_material_override().and_then(|m| m.try_cast::<ShaderMaterial>().ok()) else { continue };
            let name = node.get_name().to_string();
            // filled round the camera: houses with their rooms and plants are always near; the lighter half of the trees never is
            let tree = name.strip_prefix("trees").and_then(|n| n.parse::<usize>().ok());
            if name.starts_with("terrain") || name.starts_with("rooms") { continue; }
            // these are near for as long as they are painted
            let near_by = name.starts_with("homes") || name.starts_with("under") || tree.is_some_and(|i| i % 2 == 0);
            let mesh = node.clone().try_cast::<MeshInstance3D>().ok().and_then(|n| n.get_mesh())
                .or_else(|| node.clone().try_cast::<MultiMeshInstance3D>().ok().and_then(|n| n.get_multimesh()).and_then(|m| m.get_mesh()));
            let holes = mesh.is_some_and(|m| m.has_meta("holes"));
            // the poured land is its own twin; it is only ever shown or hidden
            let Some(far) = self.twin_as(&near, true, holes).or_else(|| name.starts_with("skyline").then(|| near.clone())) else { continue };
            if near_by { self.lodgers.push((node, near, far)); continue; }
            if tree.is_some() || name.starts_with("cards") { node.set_material_override(&far); continue; }
            let b = node.get_global_transform() * node.get_aabb();
            // v_fade and own_way of the shaders, the other way round
            let band = near.get_shader_parameter("band").try_to::<Vector4>().ok().filter(|b| b.w > 0.0);
            let gone = near.get_shader_parameter("shrink").try_to::<Vector2>().ok().filter(|b| b.y > 0.0).map_or(f32::MAX, |b| b.x);
            let full = band.and_then(|b| Some((self.twin_as(&near, false, holes)?, b.y, b.z.min(gone) / 1.15)));
            let o = node.get_global_position();
            self.closet.insert(node.instance_id(), self.dressed.len());
            self.dressed.push(Dressed { lo: b.position.coord_min(o), hi: (b.position + b.size).coord_max(o), lone: node.is_class("MeshInstance3D"), group: group_of(&near), room: near.get_shader_parameter("room").try_to::<bool>().is_ok_and(|b| b), node, near, far, full, wears: 9, shown: true });
        }
    }
    /// Every leaf that can change between its painted card and its cut shape.
    fn leafage(&mut self) {
        for c in self.base().get_children().iter_shared() {
            let (many, one) = (c.clone().try_cast::<MultiMeshInstance3D>().ok().and_then(|n| n.get_multimesh()), c.try_cast::<MeshInstance3D>().ok());
            let Some(whole) = many.as_ref().and_then(|m| m.get_mesh()).or_else(|| one.as_ref().and_then(|n| n.get_mesh())) else { continue };
            if !whole.has_meta("cut") { continue; }
            let Ok(cut) = whole.get_meta("cut").try_to::<Gd<Mesh3>>() else { continue };
            self.leafy.push((many, one, whole, cut));
        }
    }
    fn redress(&mut self, eye: Vector3) {
        let painted = if self.plain { PLAIN_R } else { SHADE_R };
        let sight = self.sight();
        self.last_sight = sight;
        for d in &mut self.dressed {
            let close = (eye.coord_max(d.lo).coord_min(d.hi) - eye).length();
            let last = (eye - d.lo).abs().coord_max((eye - d.hi).abs()).length();
            // batches are look_around's business
            if d.lone && d.shown != (close < sight) { d.shown = close < sight; d.node.set_layer_mask(d.shown as u32); }
            // flat, only the inside of a house still needs its whole material: for its lamps
            let whole = if !d.room && FLAT_NOW.get() & d.group != 0 { -1.0 } else { painted };
            // he is asked again after five metres
            let wears = if close <= whole { 0 } else if d.full.as_ref().is_some_and(|f| close > f.1 + 6.0 && last < f.2 - 6.0) { 2 } else { 1 };
            if d.wears != wears { d.wears = wears; d.node.set_material_override(match (wears, &d.full) { (0, _) => &d.near, (2, Some(f)) => &f.0, _ => &d.far }); }
        }
    }
    fn select_homes(&mut self, eye: Vector3) {
        for (k, h) in self.homes.iter_mut().enumerate() {
            let mut buf = vec![];
            for p in self.plots.iter().filter(|p| p.kind as usize == k && (v3(p.p) - eye).length() < HOME_R + 6.0) { push(&mut buf, &Xf::yaw(p.p, p.yaw, [1.; 3])); }
            for m in h { Self::fill(m, &mut buf.clone()); }
        }
    }
    /// Returns false while some of it is still to be grown.
    fn select_under(&mut self, view: &View) -> bool {
        let Some(w) = self.world.clone() else { return true };
        let eye = view.eye;
        let mut b: Vec<Vec<f32>> = vec![vec![]; self.under.len()];
        let agl = eye[1] - w.height(eye[0], eye[2]);
        let mut fresh = 0;
        // grown a few tiles at a time, starting well before he comes down to them
        if agl < UNDER_R + 60.0 {
            const T: f32 = scatter::UNDER_TILE;
            let c = |v: f32| (v / T).floor() as i32;
            if self.under_tiles.len() > 600 { self.under_tiles.retain(|k, _| (k.0 - c(eye[0])).abs() < 8 && (k.1 - c(eye[2])).abs() < 8); }
            // room for the few metres until the next selection; plants at the rim have shrunk to nothing
            let reach = UNDER_R + 1.0;
            for j in c(eye[2] - reach)..=c(eye[2] + reach) { for i in c(eye[0] - reach)..=c(eye[0] + reach) {
                if !self.under_tiles.contains_key(&(i, j)) {
                    fresh += 1;
                    if fresh > 8 { continue; }
                    self.under_tiles.insert((i, j), scatter::undergrowth(&w, i, j));
                }
                if agl > UNDER_R { continue; }
                for (k, x) in &self.under_tiles[&(i, j)] {
                    if (x.o[0] - eye[0]).hypot(x.o[2] - eye[2]) < reach && view.sees(x.o, 2.5) { push(&mut b[*k as usize], x); }
                }
            } }
        }
        for (m, v) in self.under.iter_mut().zip(&mut b) { Self::fill(m, v); }
        fresh <= 8
    }

    /// Trees around the camera: those in view, nearest first, and those whose shadow falls into view.
    fn select_trees(&mut self, view: &View) {
        let eye = view.eye;
        let mut list: Vec<(f32, &scatter::TreeAt)> = vec![];
        let r = (NEAR_R / CELL_T).ceil() as i32;
        let (ci, cj) = ((eye[0] / CELL_T).floor() as i32, (eye[2] / CELL_T).floor() as i32);
        for j in cj - r..=cj + r { for i in ci - r..=ci + r {
            let Some(c) = self.tree_cells.get(&(i, j)) else { continue };
            list.extend(c.iter().map(|t| ((v3(t.p) - v3(eye)).length(), t)).filter(|(d, _)| *d < NEAR_R));
        } }
        list.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        self.near_trees = list.len() as i32;
        let sun = self.pal.sun_dir;
        // leaves near, leaves far, trunks near, trunks far, shadows; per kind
        let mut b: Vec<[Vec<f32>; 5]> = (0..trees::SPECIES).map(|_| Default::default()).collect();
        for (d, t) in list {
            let h = trees::FRAME[t.kind as usize] * t.s;
            let mid = [t.p[0], t.p[1] + h * 0.5, t.p[2]];
            let seen = view.sees(mid, h * 0.65);
            // the shadow stretches away from the sun
            let reach = (h / sun[1].max(0.1)).min(180.0);
            let shade = seen || (1..=4).any(|k| { let q = k as f32 / 4.0 * reach; view.sees([mid[0] - sun[0] * q, mid[1] - sun[1] * q, mid[2] - sun[2] * q], h * 0.65 + reach / 8.0) });
            // phones throw shadows only around the wizard
            let shade = if PHONE { shade && d < SHADE_R + reach + h } else { shade };
            if !shade && !seen { continue; }
            let far = d > LOD0_R;
            let x = Xf::yaw(t.p, t.yaw, [t.s; 3]);
            let to = &mut b[t.kind as usize];
            if seen { push(&mut to[far as usize], &x); }
            if seen || !far { push(&mut to[2 + far as usize], &x); }
            // a far crown in view throws its own
            if shade && (!far || !seen) { push(&mut to[4], &x); }
        }
        for (set, b) in self.near.iter_mut().zip(&mut b) {
            for q in 0..2 { Self::fill(&mut set[q].leaf, &mut b[q]); Self::fill(&mut set[q].wood, &mut b[2 + q]); }
            if let Some(s) = &mut set[0].shade { Self::fill(s, &mut b[4]); }
        }
    }
}
