@tool
class_name PaintEffect
extends CompositorEffect
## Paint filter and ink pass. Runs on the render thread after transparents, before glow.

var radius := 2.0
var ink := 0.75
var saturation := 1.1
var vignette := 0.35
var near := 0.1
## Distance where ink is gone. Hazy light swallows lines sooner.
var ink_far := 850.0

var _rd: RenderingDevice
var _shader: RID
var _pipe: RID
var _linear: RID
var _nearest: RID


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
	_nearest = _rd.sampler_create(RDSamplerState.new())


func _notification(what: int) -> void:
	if what == NOTIFICATION_PREDELETE and _rd:
		for r: RID in [_shader, _linear, _nearest]:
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
		b.create_texture(&"paint", &"tmp", RenderingDevice.DATA_FORMAT_R16G16B16A16_SFLOAT, usage, RenderingDevice.TEXTURE_SAMPLES_1, size, 1, 1, true, false)
	var color := b.get_color_layer(0)
	var depth := b.get_depth_layer(0)
	var tmp := b.get_texture(&"paint", &"tmp")
	for i in 2:
		var src := color if i == 0 else tmp
		var dst := tmp if i == 0 else color
		var us := UniformSetCacheRD.get_cache(_shader, 0, [_tex(0, _linear, src), _tex(1, _nearest, depth), _img(2, dst)])
		var pc := PackedFloat32Array([size.x, size.y, i, radius * size.y / 1080.0, ink, near, saturation, vignette, ink_far, 0.0, 0.0, 0.0]).to_byte_array()
		var cl := _rd.compute_list_begin()
		_rd.compute_list_bind_compute_pipeline(cl, _pipe)
		_rd.compute_list_bind_uniform_set(cl, us, 0)
		_rd.compute_list_set_push_constant(cl, pc, pc.size())
		_rd.compute_list_dispatch(cl, ceili(size.x / 8.0), ceili(size.y / 8.0), 1)
		_rd.compute_list_end()
