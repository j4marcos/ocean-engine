//! Godot-facing engine: loads the world on a worker thread, owns LOD selection and time of day.
use crate::mesh::{Mesh, Xf};
use crate::palette::{self, Palette};
use crate::textures::{self, Tex};
use crate::trees::{self, Tree};
use crate::world::*;
use crate::{props, scatter};
use godot::classes::image::Format;
use godot::classes::mesh::PrimitiveType;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::*;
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
}

struct NearSet { wood: Gd<MultiMesh>, leaf: Gd<MultiMesh> }

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct OceanEngine {
    base: Base<Node3D>,
    rx: Option<Receiver<Loaded>>,
    pub world: Option<Arc<World>>,
    pub solids: crate::solids::Solids,
    terrain: Option<Gd<MultiMesh>>,
    tbuf: Vec<f32>,
    near: Vec<[NearSet; 2]>,
    tree_cells: HashMap<(i32, i32), Vec<scatter::TreeAt>>,
    last_near: Vector3,
    grass: Option<Gd<MultiMeshInstance3D>>,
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
    #[var]
    near_trees: i32,
    #[var]
    tree_total: i32,
}

const CELL_T: f32 = 64.0;
const NEAR_R: f32 = 232.0;
const LOD0_R: f32 = 75.0;
/// Side of the terrain shadow map. Without threads it is smaller and computed a few rows per frame.
const CEIL_N: usize = if cfg!(feature = "nothreads") { 512 } else { 1024 };
const BAKED: &str = "res://web/world.bin";

fn paint_textures() -> Vec<Tex> {
    vec![textures::strokes(1024, 5200, 34.0, 4.2, 1), textures::strokes(1024, 5600, 26.0, 1.0, 2), textures::noise_tex(1024), textures::leaf_card(512, 0, 3), textures::leaf_card(512, 1, 4), textures::cloud_puffs(1024)]
}
fn trees_for(tex: &[Tex]) -> ((Tex, Tex), Vec<[Tree; 2]>) {
    (trees::bake_impostors(&tex[3], &tex[4]), (0..trees::SPECIES).map(|s| [trees::species(s, 0), trees::species(s, 1)]).collect())
}
fn load_baked() -> Option<Loaded> {
    let mut f = FileAccess::open_compressed_ex(BAKED, ModeFlags::READ).compression_mode(CompressionMode::ZSTD).done()?;
    let n = f.get_length() as i64;
    let (world, tex) = crate::bake::decode(f.get_buffer(n).as_slice());
    let layout = scatter::build(&world);
    let (imp, species) = trees_for(&tex);
    Some(Loaded { world, layout, tex, imp, species })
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
    am.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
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
    m.set_shader(&load::<Shader>(&format!("res://shaders/{name}.gdshader")));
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
    if !buf.is_empty() { mm.set_buffer(&PackedFloat32Array::from(buf)); }
    mm
}

#[godot_api]
impl INode3D for OceanEngine {
    fn init(base: Base<Node3D>) -> Self {
        let p = palette::preset(1);
        Self { base, rx: None, world: None, terrain: None, tbuf: vec![], near: vec![], tree_cells: HashMap::new(), last_near: Vector3::new(1e9, 0., 0.), grass: None, sun: None, ceil_rx: None, ceil_tex: None, ceil_dir: [0.; 3], pal: p, from: p, to: 1, blend: 1.0, time: 0.0, keep: vec![], baked: 0, #[cfg(not(feature = "nothreads"))] pool: rayon::ThreadPoolBuilder::new().num_threads(3).build().expect("pool"), #[cfg(feature = "nothreads")] ceil_part: (vec![], [0.0; 3]), stage_ms: Vector3::ZERO, solids: Default::default(), terrain_nodes: 0, near_trees: 0, tree_total: 0 }
    }
    fn ready(&mut self) {
        let (tx, rx) = channel();
        self.rx = Some(rx);
        // no threads in the browser build: parallel loops then run on this one
        #[cfg(feature = "nothreads")]
        let _ = rayon::ThreadPoolBuilder::new().num_threads(1).use_current_thread().build_global();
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
                    let (imp, sp) = trees_for(&tex);
                    (tex, imp, sp)
                },
            );
            let _ = tx.send(Loaded { world, layout, tex, imp, species });
        });
        #[cfg(feature = "nothreads")]
        drop(tx);
    }
    fn process(&mut self, dt: f64) {
        self.time += dt;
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
        let t0 = std::time::Instant::now();
        self.update_sky(dt as f32);
        let t1 = t0.elapsed();
        let Some(cam) = self.base().get_viewport().and_then(|v| v.get_camera_3d()) else { return };
        self.select_terrain(&cam);
        let t2 = t0.elapsed();
        let p = cam.get_global_position();
        if (p - self.last_near).length() > 5.0 {
            self.last_near = p;
            self.select_trees(p);
        }
        let ms = |d: std::time::Duration| d.as_secs_f32() * 1000.0;
        self.stage_ms = Vector3::new(ms(t1), ms(t2 - t1), ms(t0.elapsed() - t2));
        let agl = p.y - self.ground(p.x, p.z);
        if let Some(g) = &mut self.grass { g.set_visible(agl < 75.0); }
    }
}

#[godot_api]
impl OceanEngine {
    #[signal]
    fn world_ready();

    #[func]
    pub fn ground(&self, x: f32, z: f32) -> f32 { self.world.as_ref().map_or(0.0, |w| w.height(x, z)).max(0.0) }

    /// True when a ball at `p` touches terrain or a building. Used by the flight test.
    #[func]
    fn blocked(&self, p: Vector3, r: f32) -> bool { p.y < self.ground(p.x, p.z) + r || self.solids.push([p.x, p.y, p.z], r).is_some() }

    /// Cheaper picture for weak GPUs: no cast shadows, a third of the grass.
    #[func]
    fn set_lean(&mut self, on: bool) {
        if let Some(s) = &mut self.sun { s.set_shadow(!on); }
        if let Some(mut m) = self.grass.as_ref().and_then(|g| g.get_multimesh()) {
            let n = m.get_instance_count();
            m.set_visible_instance_count(if on { n / 3 } else { -1 });
        }
    }

    /// Turns one part of the picture on or off, to measure what it costs.
    #[func]
    fn set_part(&mut self, part: GString, on: bool) {
        match part.to_string().as_str() {
            "shadow" => if let Some(s) = &mut self.sun { s.set_shadow(on) },
            "grass" => if let Some(m) = self.grass.as_ref().and_then(|g| g.get_multimesh()) { let mut m = m; m.set_visible_instance_count(if on { -1 } else { 0 }) },
            _ => godot_warn!("unknown part {part}"),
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
        let i = i.rem_euclid(5) as usize;
        if i == self.to && !instant { return; }
        self.from = self.pal;
        self.to = i;
        self.blend = if instant { 1.0 } else { 0.0 };
        if instant { self.pal = palette::preset(i); self.push_palette(); self.ceiling_now(); }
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
        cfg!(feature = "nothreads") || Os::singleton().get_cmdline_user_args().as_slice().iter().any(|a| a.to_string() == "baked")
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
    /// Splits a batch into square chunks so the renderer can cull them.
    fn chunks(&mut self, mesh: &Gd<ArrayMesh>, mat: &Gd<ShaderMaterial>, at: &[(Xf, [f32; 4])], size: f32, custom: bool, shadow: bool, vis: f32, pad: f32) {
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
        }
    }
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

    fn build(&mut self, mut l: Loaded) {
        self.solids = std::mem::take(&mut l.layout.solids);
        let mut rs = RenderingServer::singleton();
        let w = Arc::new(l.world);
        self.world = Some(w.clone());
        let tex: Vec<Gd<ImageTexture>> = l.tex.iter().map(rgba).collect();
        let height = image_tex(RES, RES, Format::RF, &floats(&w.h), false);
        let normal = image_tex(RES, RES, Format::RGBA8, w.normal.as_flattened(), true);
        let splat = image_tex(RES, RES, Format::RGBA8, w.splat.as_flattened(), true);
        for (n, t) in [("g_brush", &tex[0]), ("g_dabs", &tex[1]), ("g_noise", &tex[2]), ("g_height", &height), ("g_normal", &normal), ("g_splat", &splat)] {
            rs.global_shader_parameter_set(n, &t.to_variant());
            self.keep.push(t.clone().upcast());
        }
        let huge = Aabb::new(Vector3::splat(-40000.0), Vector3::splat(80000.0));

        let mut sun = DirectionalLight3D::new_alloc();
        sun.set_shadow(true);
        sun.set_param(light_3d::Param::SHADOW_MAX_DISTANCE, 300.0);
        sun.set_param(light_3d::Param::SHADOW_NORMAL_BIAS, 1.4);
        sun.set_param(light_3d::Param::SHADOW_BIAS, 0.06);
        sun.set_shadow_mode(directional_light_3d::ShadowMode::PARALLEL_2_SPLITS);
        sun.set_param(light_3d::Param::SHADOW_SPLIT_1_OFFSET, 0.2);
        self.base_mut().add_child(&sun);
        self.sun = Some(sun);
        self.pal = palette::preset(self.to);
        self.push_palette();
        self.ceiling_now();

        // terrain: one 32x32 patch instanced by the quadtree
        let mut g = Mesh::default();
        for j in 0..=32u32 { for i in 0..=32u32 {
            g.v([i as f32 / 32.0, 0., j as f32 / 32.0], [0., 1., 0.], [0.; 2], [0.; 2], [1.; 3]);
            if i < 32 && j < 32 { let a = j * 33 + i; g.idx.extend([a, a + 1, a + 33, a + 1, a + 34, a + 33]); }
        } }
        let mm = multimesh(&to_mesh(&g), 1400, true, &[]);
        self.put(&mm, Some(&material("terrain")), huge, false, 0.0);
        self.terrain = Some(mm);

        // sky dome, water disc
        let mut dome = Mesh::default();
        dome.blob([0.; 3], [30000.0; 3], 32, [1.; 3], 0.0, 0);
        let mut m = material("sky");
        m.set_render_priority(-100);
        let mut d = self.single(&dome, &m, Vector3::ZERO, 0.0, 1.0, false);
        d.set_name("SkyDome");
        d.set_custom_aabb(huge);
        let mut disc = Mesh::default();
        let (rings, seg) = (110u32, 160u32);
        for r in 0..=rings {
            let rad = if r == 0 { 0.0 } else { 3.0 * (28000.0f32 / 3.0).powf((r - 1) as f32 / (rings - 1) as f32) };
            for s in 0..=seg {
                let a = s as f32 / seg as f32 * std::f32::consts::TAU;
                disc.v([a.cos() * rad, 0., a.sin() * rad], [0., 1., 0.], [0.; 2], [0.; 2], [1.; 3]);
                if r > 0 && s > 0 { let (a, b) = ((r - 1) * (seg + 1) + s - 1, r * (seg + 1) + s - 1); disc.idx.extend([a, b, a + 1, a + 1, b, b + 1]); }
            }
        }
        let mut n = self.single(&disc, &material("water"), Vector3::ZERO, 0.0, 1.0, false);
        n.set_custom_aabb(huge);

        // trees: static impostor chunks + near sets refreshed around the camera
        let sizes = [1.0, 1.0, 1.0, 1.0, 1.0];
        let mut quad = Mesh::default();
        for (x, y) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] { quad.v([x, y, 0.], [0., 0., 1.], [x + 0.5, 0.5 - y], [0.; 2], [1.; 3]); }
        quad.idx = vec![0, 2, 1, 0, 3, 2];
        let quad = to_mesh(&quad);
        let mut im = material("impostor");
        im.set_shader_parameter("atlas_n", &rgba(&l.imp.0).to_variant());
        im.set_shader_parameter("atlas_c", &rgba(&l.imp.1).to_variant());
        im.set_shader_parameter("fade_at", &NEAR_R.to_variant());
        let at: Vec<(Xf, [f32; 4])> = l.layout.trees.iter().map(|t| (Xf::at(t.p), [t.kind as f32, t.s * sizes[t.kind as usize], ((t.yaw * 10.0) as i32 % 2) as f32, 0.0])).collect();
        self.chunks(&quad, &im, &at, 512.0, true, false, 4200.0, 32.0);
        self.tree_total = l.layout.trees.len() as i32;
        for t in &l.layout.trees { self.tree_cells.entry(((t.p[0] / CELL_T).floor() as i32, (t.p[2] / CELL_T).floor() as i32)).or_default().push(*t); }
        let leaf_mat = |needle: bool, fade: f32| { let mut m = material("leaf"); m.set_shader_parameter("card", &tex[if needle { 4 } else { 3 }].to_variant()); m.set_shader_parameter("fade_at", &fade.to_variant()); m };
        let mut bark = material("prop");
        bark.set_shader_parameter("cutaway", &true.to_variant());
        let mut town = material("prop");
        town.set_shader_parameter("town", &0.62f32.to_variant());
        let mut royal = material("prop");
        royal.set_shader_parameter("town", &0.95f32.to_variant());
        for sp in &l.species {
            let sets = [0, 1].map(|q| {
                let t = &sp[q];
                let wood = if t.wood.pos.is_empty() { let mut m = Mesh::default(); m.tri_flat([0.; 3], [0.; 3], [0.; 3], [0.; 3]); to_mesh(&m) } else { to_mesh(&t.wood) };
                let (a, b) = (multimesh(&wood, 1700, false, &[]), multimesh(&to_mesh(&t.leaf), 1700, false, &[]));
                self.put(&a, Some(&bark), huge, q == 0, 0.0);
                self.put(&b, Some(&leaf_mat(t.needles, NEAR_R)), huge, true, 0.0);
                NearSet { wood: a, leaf: b }
            });
            self.near.push(sets);
        }

        // grass carpet, wrapped around the camera in the vertex shader
        let (n, ext) = (215, 130.0f32);
        let mut buf = Vec::with_capacity(n * n * 12);
        for k in 0..n * n {
            // scattered order: drawing only the first part still covers the whole carpet
            let k = k * 7919 % (n * n);
            let (i, j) = ((k % n) as i32, (k / n) as i32);
            let c = ext / n as f32;
            push(&mut buf, &Xf::at([(i as f32 + crate::noise::hashf(i, j, 7)) * c, 0., (j as f32 + crate::noise::hashf(i, j, 8)) * c]));
        }
        let mm = multimesh(&to_mesh(&props::grass_tuft()), n * n, false, &buf);
        let gm = self.put(&mm, Some(&material("grass")), huge, false, 0.0);
        self.grass = Some(gm);

        // clouds
        let mut cm = material("cloud");
        cm.set_shader_parameter("puffs", &tex[5].to_variant());
        let cb: Vec<f32> = l.layout.clouds.iter().flatten().copied().collect();
        let mm = multimesh(&quad, l.layout.clouds.len(), false, &cb);
        self.put(&mm, Some(&cm), huge, false, 0.0);

        // architecture
        let ly = &l.layout;
        for k in 0..3 { self.chunks(&to_mesh(&props::house(k)), &town, &ly.houses[k].at, 256.0, false, true, 0.0, 14.0); }
        self.chunks(&to_mesh(&props::tower(4.2, 30.0, 15.0, crate::mesh::hex(0x9a5a45))), &town, &ly.towers.at, 400.0, false, true, 0.0, 70.0);
        self.single(&props::castle(), &royal, v3(ly.castle), 0.4, 1.3, true);
        let b = ly.bridge;
        godot_print!("[engine] trees {} houses {} rocks {} puffs {} bridge {:.0} m", ly.trees.len(), ly.houses.iter().map(|h| h.at.len()).sum::<usize>(), ly.rocks.iter().map(|h| h.at.len()).sum::<usize>(), ly.clouds.len(), b.2);
        self.single(&props::bridge(b.2, 150.0), &town, v3(b.0), b.1, 1.0, true);
        let y = |p: P2| w.height(p.0, p.1);
        self.single(&props::lighthouse(), &bark, Vector3::new(LIGHTHOUSE.0, y(LIGHTHOUSE), LIGHTHOUSE.1), 0.0, 1.0, true);
        let mut fine = material("prop");
        fine.set_shader_parameter("stroke_tile", &24.0f32.to_variant());
        fine.set_shader_parameter("ink_amount", &0.25f32.to_variant());
        // temple looks toward the twin peak
        let yaw = (TEMPLE.0 - TWIN.0).atan2(TEMPLE.1 - TWIN.1);
        self.single(&props::temple(), &fine, Vector3::new(TEMPLE.0, y(TEMPLE) + 1.5, TEMPLE.1), yaw, 1.0, true);

        // hero trees
        let mut mossy = material("prop");
        mossy.set_shader_parameter("moss", &1.0f32.to_variant());
        mossy.set_shader_parameter("cutaway", &true.to_variant());
        let mut old = material("prop");
        old.set_shader_parameter("moss", &0.25f32.to_variant());
        let an = trees::ancient();
        let lp = Vector3::new(LAKE.0, y(LAKE), LAKE.1);
        self.single(&an.wood, &old, lp, 0.0, 1.6, true);
        self.single(&an.leaf, &leaf_mat(false, 0.0), lp, 0.0, 1.6, true);
        for k in 0..3 {
            let t = trees::arch_tree(k as u32 + 1);
            self.chunks(&to_mesh(&t.wood), &mossy, &ly.arches[k].at, 256.0, false, true, 1500.0, 45.0);
            self.chunks(&to_mesh(&t.leaf), &leaf_mat(false, 0.0), &ly.arches[k].at, 256.0, false, true, 1500.0, 45.0);
        }

        let mut fern = material("prop");
        fern.set_shader_parameter("ink_amount", &0.0f32.to_variant());
        self.chunks(&to_mesh(&props::fern()), &fern, &ly.ferns.at, 96.0, false, false, 260.0, 4.0);
        let mut ruin = material("prop");
        ruin.set_shader_parameter("moss", &0.3f32.to_variant());
        self.single(&props::ruin(), &ruin, v3(ly.ruin.0), ly.ruin.1, 1.0, true);
        self.chunks(&to_mesh(&props::ship()), &town, &ly.ships.at, 512.0, false, true, 5000.0, 40.0);

        // rocks, crystals, lotus
        let mut rm = material("prop");
        rm.set_shader_parameter("moss", &0.35f32.to_variant());
        for k in 0..3 { self.chunks(&to_mesh(&props::rock(k as u32)), &rm, &ly.rocks[k].at, 512.0, false, true, 1500.0, 14.0); }
        let mut xm = material("prop");
        xm.set_shader_parameter("glow_day", &0.85f32.to_variant());
        for k in 0..3 { self.chunks(&to_mesh(&props::crystal(k as u32)), &xm, &ly.crystals[k].at, 512.0, false, false, 3000.0, 45.0); }
        let mut lm = material("prop");
        lm.set_shader_parameter("glow_day", &0.18f32.to_variant());
        lm.set_shader_parameter("ink_amount", &0.2f32.to_variant());
        lm.set_shader_parameter("stroke_tile", &3.0f32.to_variant());
        self.chunks(&to_mesh(&props::lotus()), &lm, &ly.lotus.at, 128.0, false, false, 700.0, 4.0);
        self.chunks(&to_mesh(&props::lilypad()), &lm, &ly.pads.at, 128.0, false, false, 900.0, 4.0);
        self.chunks(&quad, &material("mote"), &ly.motes.at, 512.0, true, false, 0.0, 30.0);
        let fm = material("waterfall");
        for (p, side, wd) in &ly.falls { self.single(&props::ribbon(p, *side, *wd, *wd * 1.5), &fm, Vector3::ZERO, 0.0, 1.0, false); }

        // birds circling landmarks
        let bird = to_mesh(&props::bird());
        let bm = material("bird");
        for (c, h, n) in [(CITY, 190.0, 40), (LAKE, 60.0, 22), (LIGHTHOUSE, 70.0, 26), (DELTA, 110.0, 30), (OVERLOOK, 300.0, 18), (VILLAGE, 80.0, 16)] {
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
    }

    /// CDLOD: walk the quadtree, cull against the frustum, write one instance buffer.
    fn select_terrain(&mut self, cam: &Gd<Camera3D>) {
        let Some(w) = self.world.clone() else { return };
        let planes: Vec<(Vector3, f32)> = cam.get_frustum().iter_shared().map(|p| (p.normal, p.d)).collect();
        let eye = cam.get_global_position();
        let buf = &mut self.tbuf;
        buf.clear();
        let mut count = 0;
        // roots: the 64 m pyramid has 192 cells per side; level 6 nodes are 4096 m
        let top = 6usize;
        let mut stack: Vec<(usize, i32, i32)> = (0..3).flat_map(|j| (0..3).map(move |i| (top, i, j))).collect();
        while let Some((lv, i, j)) = stack.pop() {
            let size = 64.0 * (1 << lv) as f32;
            let (x, z) = (i as f32 * size - HALF, j as f32 * size - HALF);
            let (n, mm) = &w.mm[lv];
            let (lo, hi) = mm[j as usize * n + i as usize];
            if hi < -14.0 { continue; }
            let (a, b) = (Vector3::new(x, lo, z), Vector3::new(x + size, hi, z + size));
            if planes.iter().any(|(nn, d)| {
                let p = Vector3::new(if nn.x > 0.0 { a.x } else { b.x }, if nn.y > 0.0 { a.y } else { b.y }, if nn.z > 0.0 { a.z } else { b.z });
                nn.dot(p) > *d
            }) { continue; }
            let q = Vector3::new(eye.x.clamp(a.x, b.x), eye.y.clamp(a.y, b.y), eye.z.clamp(a.z, b.z));
            let range = size * 2.6;
            if lv > 0 && (q - eye).length() < range {
                for k in 0..4 { stack.push((lv - 1, i * 2 + (k & 1), j * 2 + (k >> 1))); }
                continue;
            }
            if count >= 1400 { break; }
            count += 1;
            // this node is used from `range` up to twice that; morph over the last part
            buf.extend([size, 0., 0., x, 0., 1., 0., 0., 0., 0., size, z]);
            buf.extend([range * 1.45, range * 1.95, 0.0, 0.0]);
        }
        self.terrain_nodes = count;
        buf.resize(1400 * 16, 0.0);
        if let Some(t) = &mut self.terrain {
            t.set_buffer(&PackedFloat32Array::from(buf.as_slice()));
            t.set_visible_instance_count(count);
        }
    }

    fn select_trees(&mut self, eye: Vector3) {
        let mut b: Vec<Vec<f32>> = vec![vec![]; trees::SPECIES * 2];
        let r = (NEAR_R / CELL_T).ceil() as i32;
        let (ci, cj) = ((eye.x / CELL_T).floor() as i32, (eye.z / CELL_T).floor() as i32);
        let mut total = 0;
        for j in cj - r..=cj + r { for i in ci - r..=ci + r {
            let Some(c) = self.tree_cells.get(&(i, j)) else { continue };
            for t in c {
                let d = (v3(t.p) - eye).length();
                if d > NEAR_R + 6.0 { continue; }
                let k = t.kind as usize * 2 + (d > LOD0_R) as usize;
                if b[k].len() >= 1700 * 12 { continue; }
                push(&mut b[k], &Xf::yaw(t.p, t.yaw, [t.s; 3]));
                total += 1;
            }
        } }
        self.near_trees = total;
        for (k, v) in b.iter_mut().enumerate() {
            let n = (v.len() / 12) as i32;
            let set = &mut self.near[k / 2][k % 2];
            if n > 0 {
                v.resize(1700 * 12, 0.0);
                let p = PackedFloat32Array::from(v.as_slice());
                set.wood.set_buffer(&p);
                set.leaf.set_buffer(&p);
            }
            set.wood.set_visible_instance_count(n);
            set.leaf.set_visible_instance_count(n);
        }
    }
}
