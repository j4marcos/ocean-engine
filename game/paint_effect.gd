@tool
class_name PaintEffect
extends CompositorEffect
## Paint filter and ink pass. Runs on the render thread after transparents, before glow.

var radius := 2.0
var ink := 0.75
var saturation := 1.1
var vignette := 0.35
var near := 0.1
var dabs: Texture2D
## Arcane sight: how far it reaches in metres, 0 = closed
var sight := 0.0
var seconds := 0.0
## Signs of light are on screen: ink stays off them
var magic := false
## Source of another version of the filter, for measurements.
var rival := ""

var _rd: RenderingDevice
var _shader: RID
var _pipe: RID
var _linear: RID
var _nearest: RID
# each pass writes one of two pictures; these stand in for the other
var _none: RID
var _none_small: RID
var _linear_rep: RID


func _init() -> void:
	effect_callback_type = EFFECT_CALLBACK_TYPE_POST_TRANSPARENT
	RenderingServer.call_on_render_thread(_setup)


func _setup() -> void:
	_rd = RenderingServer.get_rendering_device()
	if not _rd:
		return
	var f: RDShaderFile = load("res://shaders/paint_post.glsl")
	_shader = _rd.shader_create_from_spirv(f.get_spirv())
	_pipe = _rd.compute_pipeline_create(_shader)
	var s := RDSamplerState.new()
	s.min_filter = RenderingDevice.SAMPLER_FILTER_LINEAR
	s.mag_filter = RenderingDevice.SAMPLER_FILTER_LINEAR
	_linear = _rd.sampler_create(s)
	s.repeat_u = RenderingDevice.SAMPLER_REPEAT_MODE_REPEAT
	s.repeat_v = RenderingDevice.SAMPLER_REPEAT_MODE_REPEAT
	s.mip_filter = RenderingDevice.SAMPLER_FILTER_LINEAR
	s.max_lod = 12.0
	_linear_rep = _rd.sampler_create(s)
	_nearest = _rd.sampler_create(RDSamplerState.new())


var _rivals := {}

func _rival_pipe() -> Array:
	if not _rivals.has(rival):
		var src := RDShaderSource.new()
		src.source_compute = rival.replace("#[compute]", "")
		var sp := _rd.shader_compile_spirv_from_source(src)
		if sp.compile_error_compute:
			push_error(sp.compile_error_compute)
		var sh := _rd.shader_create_from_spirv(sp)
		_rivals[rival] = [sh, _rd.compute_pipeline_create(sh)]
	return _rivals[rival]


func _notification(what: int) -> void:
	if what == NOTIFICATION_PREDELETE and _rd:
		for r: RID in [_shader, _linear, _linear_rep, _nearest, _none, _none_small]:
			if r.is_valid():
				_rd.free_rid(r)


func _tex(binding: int, sampler: RID, t: RID) -> RDUniform:
	var u := RDUniform.new()
	u.uniform_type = RenderingDevice.UNIFORM_TYPE_SAMPLER_WITH_TEXTURE
	u.binding = binding
	u.add_id(sampler)
	u.add_id(t)
	return u


func _img(binding: int, t: RID) -> RDUniform:
	var u := RDUniform.new()
	u.uniform_type = RenderingDevice.UNIFORM_TYPE_IMAGE
	u.binding = binding
	u.add_id(t)
	return u


func _render_callback(_type: int, data: RenderData) -> void:
	if not _rd or not _pipe.is_valid():
		return
	var b := data.get_render_scene_buffers() as RenderSceneBuffersRD
	var size := b.get_internal_size()
	if size.x == 0:
		return
	if not b.has_texture(&"paint", &"tmp"):
		var usage := RenderingDevice.TEXTURE_USAGE_SAMPLING_BIT | RenderingDevice.TEXTURE_USAGE_STORAGE_BIT
		b.create_texture(&"paint", &"tmp", RenderingDevice.DATA_FORMAT_A2B10G10R10_UNORM_PACK32, usage, RenderingDevice.TEXTURE_SAMPLES_1, size, 1, 1, true, false)
	if not _none.is_valid():
		for k in 2:
			var f := RDTextureFormat.new()
			f.width = 1
			f.height = 1
			f.format = [RenderingDevice.DATA_FORMAT_R16G16B16A16_SFLOAT, RenderingDevice.DATA_FORMAT_A2B10G10R10_UNORM_PACK32][k]
			f.usage_bits = RenderingDevice.TEXTURE_USAGE_STORAGE_BIT
			var t := _rd.texture_create(f, RDTextureView.new())
			if k == 0: _none = t
			else: _none_small = t
	if not dabs:
		return
	var brush := RenderingServer.texture_get_rd_texture(dabs.get_rid())
	var cam := data.get_render_scene_data()
	var t := cam.get_cam_transform()
	var pr := cam.get_cam_projection()
	var r := t.basis.x / pr.x.x
	var u := t.basis.y / absf(pr.y.y)
	var f := -t.basis.z
	var color := b.get_color_layer(0)
	var depth := b.get_depth_layer(0)
	var tmp := b.get_texture(&"paint", &"tmp")
	var use := [_shader, _pipe] if rival == "" else _rival_pipe()
	for i in 2:
		var src := color if i == 0 else tmp
		var us := UniformSetCacheRD.get_cache(use[0], 0, [_tex(0, _linear, src), _tex(1, _nearest, depth), _img(2, _none if i == 0 else color), _tex(3, _linear_rep, brush), _img(4, tmp if i == 0 else _none_small)])
		var pc := PackedFloat32Array([size.x, size.y, i, radius * size.y / 1080.0, ink, near, saturation, vignette, r.x, r.y, r.z, float(sight > 0.0), u.x, u.y, u.z, seconds, f.x, f.y, f.z, sight, t.origin.x, t.origin.y, t.origin.z, float(magic)]).to_byte_array()
		var cl := _rd.compute_list_begin()
		_rd.compute_list_bind_compute_pipeline(cl, use[1])
		_rd.compute_list_bind_uniform_set(cl, us, 0)
		_rd.compute_list_set_push_constant(cl, pc, pc.size())
		_rd.compute_list_dispatch(cl, ceili(size.x / 8.0), ceili(size.y / 8.0), 1)
		_rd.compute_list_end()
