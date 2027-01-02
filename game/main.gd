extends Node3D
## Wires engine, wizard, camera, post-process and HUD.
## User args after `--`: tour[=start], fly, log_input, bench=SECONDS, shots=DIR, duplas=DIR [only=a,b], view=NAME|DUPLA, tod=N, scale=F, quit_after=SECONDS, out=FILE

const VIEWS := {
	# name: position (y above ground), yaw deg, pitch deg, zoom, time of day
	"castelo_golfo": [Vector3(-1700, 95, 1600), 52.0, -5.0, 9.0, 0],
	"cidade_ponte": [Vector3(-1700, 130, 1480), 58.0, -20.0, 8.0, 4],
	"cidade_perto": [Vector3(-2150, 90, 1180), 62.0, -12.0, 7.0, 1],
	"pico_gemeo": [Vector3(648.5, 4.4, -1354), -36.6, 9.0, 7.0, 1],
	"arvore_ancia": [Vector3(1935, 4, 1775), 97.0, 13.0, 8.0, 2],
	"vila_vale": [Vector3(150, 120, 1000), -42.0, -16.0, 8.0, 0],
	"noite_castelo": [Vector3(-1400, 60, 1600), 60.0, 3.0, 7.0, 3],
	"floresta_musgo": [Vector3(-920, 6, -1945), -115.0, 3.0, 7.0, 4],
	"lagoa_lotus": [Vector3(2700, 3, 420), -60.0, 0.0, 5.5, 3],
	"cristais": [Vector3(3252, 5, -1046), 10.0, 5.0, 7.0, 3],
	"delta_torres": [Vector3(-1900, 220, -1100), 75.0, -16.0, 8.0, 0],
	"farol": [Vector3(-2500, 55, 2400), 38.0, -12.0, 8.0, 1],
	"alto": [Vector3(-900, 750, 2300), 10.0, -14.0, 9.0, 0],
	"prado": [Vector3(-1290, 3.2, 1500), 60.0, -7.0, 6.0, 0],
	"mago": [Vector3(-1290, 40, 1500), 60.0, -14.0, 3.6, 0],
	"nuvens": [Vector3(300, 1050, 300), -30.0, 0.0, 8.0, 1],
}

## One composed shot per reference painting, in their order. Places are relative to a set piece ("site") or
## to a point of the map ("at": x, z, yaw): right, up, ahead, in metres.
## hero: where he is; face: degrees he turns left from the way ahead; eye, look: lens and what it points at.
const DUPLAS := {
	"01_prado": {"at": [-972, 1548, 103], "hero": [0.9, 0, 0], "face": 15, "eye": [0, 2.0, -4.9], "look": [-0.3, -0.25, 0], "fov": 50, "tod": 0, "pose": 1},
	"02_floresta": {"at": [-920, -1945, 75], "hero": [0.8, 0, 0], "face": 0, "eye": [0, 1.2, -8], "look": [0, 1.2, 0], "fov": 42, "tod": 4, "wait": 2.5},
	"03_litoral": {"at": [-3160, -2040, 17], "hero": [-1.5, 0, 0], "face": 0, "eye": [0, 2.5, -3.9], "look": [0.15, -0.95, 0], "fov": 52, "tod": 0, "wait": 3.5},
	"04_noite": {"at": [-3160, -2040, 17], "hero": [-1.5, 0, 0], "face": -35, "eye": [0, 1.3, -3.6], "look": [-0.55, 0.55, 0], "fov": 42, "tod": 3, "pose": 1},
	"05_templo": {"site": "templo", "hero": [-1.0, 0.5, 4.6], "face": -10, "eye": [0, 1.3, 0.5], "look": [0, 3.6, 8], "fov": 62, "tod": 1, "pose": 1},
	"06_cidade": {"at": [-1560, 1510, -118], "hero": [-1.2, 0, -1.2], "face": 0, "eye": [-0.4, 2.3, -4.9], "look": [-0.7, -0.5, 0], "fov": 47, "tod": 4, "pose": 1},
	"07_terraco": {"site": "terraco", "hero": [-1.6, 0.1, 2.6], "stand": [0.2, 0.1, 1.9], "face": 35, "eye": [-0.9, 3.3, -4.6], "look": [-1.0, 2.6, 2], "fov": 45, "tod": 0, "pose": 2},
	"08_arvore": {"at": [1922, 1750, -90], "hero": [7, 0.3, 161], "face": 0, "eye": [0, 1.4, 0], "look": [0, 25, 170], "fov": 38, "tod": 2, "pose": 1, "ride": false},
	"09_vila": {"at": [1700, 1020, -115.6], "hero": [-2.4, 0, 0], "face": 0, "eye": [0, 2.5, -7.5], "look": [-0.6, -0.5, 0], "fov": 33, "tod": 0},
	"10_farol": {"site": "farol", "hero": [-1.2, 37.1, 0.9], "stand": [-0.35, 37.1, 1.5], "face": -50, "eye": [3.4, 40.5, 0.4], "look": [-2.0, 37.7, -0.4], "fov": 62, "tod": 4, "pose": 3},
	"11_mirante": {"site": "mirante", "hero": [-3.0, 0, 1.2], "face": 50, "eye": [-6.0, 1.8, -4.6], "look": [-5.2, 2.2, 4], "fov": 50, "tod": 2, "pose": 1},
	"12_lotus": {"site": "barco", "hero": [0, 0.3, 0], "face": 0, "eye": [13.2, 1.3, -12.0], "look": [0.4, 1.2, 0], "fov": 17, "tod": 3, "pose": 4, "ride": false},
	"13_cristais": {"at": [3297.5, -1089.9, 130], "hero": [-9.4, 0, -45], "face": 0, "eye": [-7.6, 1.6, -49.2], "look": [-7.7, 0.5, -45], "fov": 48, "tod": 3},
}

var engine: OceanEngine
var wizard: WizardFlight
var ship: Ship
var cam: Camera3D
## PaintEffect; null in the browser, where even its script cannot load (no RenderingDevice)
var paint: CompositorEffect
var painted := true
var web := OS.has_feature("web")
## Android; "celular" on the command line tries its controls on a computer
var phone := Celular.here()
var toque: Toque
## Seconds the help stays for someone with a controller on a phone
var hud_left := 0.0
var back_left := 0.0
var tune_time := -3.0
var tune_frames := 0
var lean := false
var env: Environment
var compat := false
## Carries the paint filter where there is no compute.
var paint_rect: CanvasItem
var paint_off: Material
var hud: Label
var title: Label
var veil: ColorRect
var args := {}
var ready_world := false
var ground: ImageTexture
var towns: ImageTexture
var frames: PackedFloat32Array = []
var gpu: PackedFloat32Array = []
var worst: Array = []
var cam_blocked := 0
var hero_blocked := 0
var jolts := PackedFloat32Array()
var last_off := Vector3.ZERO
var bench_left := 0.0
var show_hud := true
## Online (online.rs); null in the browser, which has no such class
var online: Node
var notice: Label
## Middle of the view, for the spells that need aim
var mark: ColorRect
var notice_left := 0.0
var photo_wait := 0.0
var photo_step := 0
## Phones: the 3D picture, painted at its own small size and only then spread over the screen. Null elsewhere.
var lens: SubViewport
var lens_scale := 1.0
var lens_best := 1.0
var lens_fine := 0
## The quads of the arcane sight in the lens, and the last size that was too much for the phone
var sight_quads: Array[MeshInstance3D] = []
var lens_bad := 9.0
## Frame rate before the last step down, and how long to rest after one that was not worth it
var lens_was := 0.0
var lens_rest := 0
## The world is being shown to the graphics chip behind the veil
var warming := false
## Arcane sight: the world of spirits, with rings of writing around every wizard
var arcane := false
var sight := 0.0
## Controller used last, -1 for keyboard and mouse. Picks the help line.
var last_pad := -1
var pad_step := -1
var pad_on := false
var fade := 1.0
var elapsed := 0.0
var drawn0 := 0
var draw_calls: PackedFloat32Array = []
var last_usec := 0
var scales: PackedFloat32Array = []
var prims: PackedFloat32Array = []
var cpu: PackedFloat32Array = []
var game_ms: PackedFloat32Array = []
var stage: PackedFloat32Array = []


func _ready() -> void:
	for a in OS.get_cmdline_user_args():
		var kv := a.trim_prefix("--").split("=", true, 1)
		args[kv[0]] = kv[1] if kv.size() > 1 else ""
	# macOS hands a clicked link over in its own way
	for a in OS.get_cmdline_args():
		if a.begins_with("--uri="):
			args["entrar"] = a.trim_prefix("--uri=").trim_prefix("\"").trim_suffix("\"")
	if web:
		# same options from the address: index.html?view=cristais&bench=20
		for a in str(JavaScriptBridge.eval("location.search.slice(1)")).split("&", false):
			var kv := a.split("=", true, 1)
			args[kv[0]] = kv[1] if kv.size() > 1 else ""
	if args.has("celular"):
		phone = true
	# the measuring app; no other package has the file
	if OS.has_feature("medidor"): args["medidor"] = ""
	if not ResourceLoader.exists("res://medidor.gd"): args.erase("medidor")
	if args.has("medidor") and not args.has("scale"): args["scale"] = "0.42"
	if phone:
		_phone()
	_own_links()
	engine = OceanEngine.new()
	engine.world_ready.connect(_on_world)
	add_child(engine)

	cam = Camera3D.new()
	cam.near = 0.25
	cam.far = 45000.0
	cam.fov = 62.0
	add_child(cam)
	cam.make_current()

	env = Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.4, 0.7, 0.85)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_DISABLED
	env.reflected_light_source = Environment.REFLECTION_SOURCE_DISABLED
	env.tonemap_mode = Environment.TONE_MAPPER_LINEAR
	env.glow_enabled = true
	env.glow_intensity = 0.55
	env.glow_bloom = 0.0
	env.glow_hdr_threshold = 1.0
	env.glow_blend_mode = Environment.GLOW_BLEND_MODE_SCREEN
	var we := WorldEnvironment.new()
	we.environment = env
	add_child(we)

	compat = RenderingServer.get_current_rendering_method() == "gl_compatibility"
	if compat:
		if phone or web: _lens()
		else: _paint_without_compute()
	else:
		paint = load("res://paint_effect.gd").new()
		paint.near = cam.near
		var comp := Compositor.new()
		comp.compositor_effects = [paint]
		for k: String in ["soft", "leaf", "hero"]:
			var q := QuadMesh.new()
			q.size = Vector2(2, 2)
			var mat := ShaderMaterial.new()
			mat.shader = load("res://shaders/mark_%s.gdshader" % k)
			mat.render_priority = 127
			var mark := MeshInstance3D.new()
			mark.mesh = q
			mark.material_override = mat
			mark.extra_cull_margin = 16384.0
			mark.position.z = -1.0
			cam.add_child(mark)
		cam.compositor = comp

	wizard = WizardFlight.new()
	wizard.engine = engine
	wizard.camera = cam
	add_child(wizard)
	ship = Ship.new()
	ship.visible = false
	add_child(ship)
	if ClassDB.class_exists("Online"):
		online = ClassDB.instantiate("Online")
		online.engine = engine
		online.wizard = wizard
		online.invited.connect(_on_invited)
		online.told.connect(_say)
		arcane = args.has("visao")
		add_child(online)
	_build_hud()
	if phone:
		# phones have more pixels than they can fill: start near 720p, _tune goes on from there
		var px := DisplayServer.window_get_size()
		_resize(clampf(sqrt(1280.0 * 720.0 / maxf(px.x * px.y, 1.0)), 0.36, 1.0))
	elif web:
		# high-density screens ask for up to 4x the pixels of 1080p; _tune goes on from here
		var px := DisplayServer.window_get_size()
		_resize(clampf(sqrt(1600.0 * 900.0 / maxf(px.x * px.y, 1.0)), 0.45, 1.0))
	if args.has("scale"):
		_resize(float(args["scale"]))
	RenderingServer.viewport_set_measure_render_time(_screen().get_viewport_rid(), true)
	if lens:
		for v: Viewport in [easel, get_viewport()]: RenderingServer.viewport_set_measure_render_time(v.get_viewport_rid(), true)


## Milliseconds of the graphics chip for one picture, the phone's second pass included.
func _gpu_ms() -> float:
	var ms := RenderingServer.viewport_get_measured_render_time_gpu(_screen().get_viewport_rid())
	if lens:
		for v: Viewport in [easel, get_viewport()]: ms += RenderingServer.viewport_get_measured_render_time_gpu(v.get_viewport_rid())
	return ms


## The viewport that draws the world.
func _screen() -> Viewport:
	return lens if lens else get_viewport()


func _scale_now() -> float:
	return lens_scale if lens else get_viewport().scaling_3d_scale


func _resize(s: float) -> void:
	if not lens:
		get_viewport().scaling_3d_scale = s
		return
	lens_scale = s
	var full := Vector2(get_window().size)
	lens.size = Vector2i((full * s).ceil()).max(Vector2i(16, 16))
	# the filter paints fewer pixels than the screen has, and a plain enlargement does the rest
	var board := Vector2i((full * clampf(EASEL / maxf(full.y, 1.0), s, 1.0)).ceil()).max(Vector2i(16, 16))
	if easel.size != board: easel.size = board


## Lines of the phone's filtered picture.
const EASEL := 540.0
var easel: SubViewport

func _lens() -> void:
	lens = SubViewport.new()
	lens.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	lens.positional_shadow_atlas_size = 0
	add_child(lens)
	RenderingServer.viewport_attach_camera(lens.get_viewport_rid(), cam.get_camera_rid())
	get_viewport().disable_3d = true
	var layer := CanvasLayer.new()
	layer.layer = -1
	add_child(layer)
	var sheet := TextureRect.new()
	sheet.texture = lens.get_texture()
	sheet.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	sheet.set_anchors_preset(Control.PRESET_FULL_RECT)
	sheet.mouse_filter = Control.MOUSE_FILTER_IGNORE
	sheet.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	sheet.material = ShaderMaterial.new()
	sheet.material.shader = load("res://shaders/paint_phone.gdshader")
	easel = SubViewport.new()
	easel.disable_3d = true
	easel.render_target_update_mode = SubViewport.UPDATE_ALWAYS
	add_child(easel)
	easel.add_child(sheet)
	paint_rect = sheet
	var show := TextureRect.new()
	show.texture = easel.get_texture()
	show.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	show.set_anchors_preset(Control.PRESET_FULL_RECT)
	show.mouse_filter = Control.MOUSE_FILTER_IGNORE
	show.texture_filter = CanvasItem.TEXTURE_FILTER_LINEAR
	layer.add_child(show)
	# without compute this pass adds no glow, it only drowns the darkest tones
	env.glow_enabled = false
	get_window().size_changed.connect(func() -> void: _resize(lens_scale))
	for k in 3:
		var q := QuadMesh.new()
		q.size = Vector2(2, 2)
		var mat := ShaderMaterial.new()
		mat.shader = load("res://shaders/%s.gdshader" % ["sight_mark", "sight_glow", "sight_hero"][k])
		# over water and clouds, under the magic circles (aura.rs)
		mat.render_priority = 10 + k
		var n := MeshInstance3D.new()
		n.mesh = q
		n.material_override = mat
		n.extra_cull_margin = 16384.0
		n.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
		n.position.z = -1.0
		n.visible = false
		cam.add_child(n)
		sight_quads.append(n)


func _paint_on(on: bool) -> void:
	if not lens:
		paint_rect.visible = on
	elif on != (paint_rect.material != null):
		var was := paint_rect.material
		paint_rect.material = paint_off
		paint_off = was


## Browsers have no compute shaders: the paint filter becomes a canvas pass.
func _paint_without_compute() -> void:
	var layer := CanvasLayer.new()
	layer.layer = 0
	if lens: lens.add_child(layer)
	else: add_child(layer)
	paint_rect = ColorRect.new()
	paint_rect.set_anchors_preset(Control.PRESET_FULL_RECT)
	paint_rect.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var m := ShaderMaterial.new()
	m.shader = load("res://shaders/paint_web.gdshader")
	paint_rect.material = m
	layer.add_child(paint_rect)


func _build_hud() -> void:
	var layer := CanvasLayer.new()
	add_child(layer)
	veil = ColorRect.new()
	veil.color = Color("#123a5c")
	veil.set_anchors_preset(Control.PRESET_FULL_RECT)
	# invisible after loading, but it would still swallow the click that captures the mouse
	veil.mouse_filter = Control.MOUSE_FILTER_IGNORE
	layer.add_child(veil)
	title = Label.new()
	title.text = "Pintando o mundo..."
	title.set_anchors_preset(Control.PRESET_FULL_RECT)
	title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	title.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
	title.add_theme_font_size_override("font_size", 40)
	layer.add_child(title)
	hud = Label.new()
	hud.position = Vector2(24, 18)
	hud.add_theme_font_size_override("font_size", 18)
	hud.add_theme_color_override("font_outline_color", Color(0.02, 0.05, 0.12, 0.8))
	hud.add_theme_constant_override("outline_size", 6)
	layer.add_child(hud)
	notice = Label.new()
	notice.set_anchors_and_offsets_preset(Control.PRESET_BOTTOM_WIDE, Control.PRESET_MODE_MINSIZE, 90)
	notice.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	notice.grow_vertical = Control.GROW_DIRECTION_BEGIN
	notice.mouse_filter = Control.MOUSE_FILTER_IGNORE
	notice.add_theme_font_size_override("font_size", 26)
	notice.add_theme_color_override("font_outline_color", Color(0.02, 0.05, 0.12, 0.8))
	notice.add_theme_constant_override("outline_size", 8)
	layer.add_child(notice)
	mark = ColorRect.new()
	mark.color = Color(0.6, 1.0, 1.0, 0.75)
	mark.size = Vector2(6, 6)
	mark.pivot_offset = Vector2(3, 3)
	mark.rotation = PI / 4
	mark.set_anchors_and_offsets_preset(Control.PRESET_CENTER, Control.PRESET_MODE_KEEP_SIZE)
	mark.mouse_filter = Control.MOUSE_FILTER_IGNORE
	mark.visible = false
	layer.add_child(mark)
	if phone:
		for l: Label in [hud, notice]:
			l.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		hud.mouse_filter = Control.MOUSE_FILTER_IGNORE
		hud.add_theme_font_size_override("font_size", 15)
		notice.add_theme_font_size_override("font_size", 20)
		title.add_theme_font_size_override("font_size", 30)
		toque = Toque.new()
		toque.wizard = wizard
		toque.menu = _buttons
		toque.visible = false
		toque.process_mode = Node.PROCESS_MODE_DISABLED
		toque.pressed.connect(_on_button)
		# back from the controller to the glass
		toque.touched.connect(func() -> void: last_pad = -1)
		layer.add_child(toque)


func _say(text: String) -> void:
	notice.text = text
	notice_left = 6.0
	print("[online] ", text)


## The sight opens as a wave that runs from the wizard over the land, and closes the same way.
func _see(dt: float) -> void:
	sight = clampf(sight + dt / (1.7 if arcane else -0.7), 0.0, 1.0)
	online.sight = clampf(sight * 1.6, 0.0, 1.0)
	if paint:
		paint.seconds = fmod(elapsed, 3600.0)
		paint.magic = sight > 0.0 or online.glowing()
		online.painted = paint.enabled
		paint.sight = _sight_way()
	elif lens:
		online.painted = false
		lens.transparent_bg = sight > 0.0
		if paint_rect.material: paint_rect.material.set_shader_parameter("spirits", float(sight > 0.0))
		for n in sight_quads:
			n.visible = sight > 0.0
			if n.visible:
				n.material_override.set_shader_parameter("sight", _sight_way())
				n.material_override.set_shader_parameter("seconds", fmod(elapsed, 3600.0))


## Metres the sight has spread.
func _sight_way() -> float:
	return 0.0 if sight <= 0.0 else (1e9 if sight >= 1.0 else 2.0 * exp(sight * 10.0))


## Text in millimetres, not pixels; links that open the game; no accidental goodbye.
func _phone() -> void:
	Celular.prepare()
	var win := Vector2(DisplayServer.window_get_size())
	var fit := minf(win.x / 1920.0, win.y / 1080.0)
	get_window().content_scale_factor = clampf(DisplayServer.screen_get_dpi() / 250.0 / maxf(fit, 0.1), 1.0, 2.2)
	Engine.max_fps = 60
	get_tree().quit_on_go_back = false
	Input.joy_connection_changed.connect(func(pad: int, on: bool) -> void:
		if on: _say("Controle conectado: " + Input.get_joy_name(pad))
		elif pad == last_pad:
			last_pad = -1
			_say("Controle desconectado"))


func _notification(what: int) -> void:
	if not phone or not ready_world:
		return
	if what in [NOTIFICATION_APPLICATION_RESUMED, NOTIFICATION_APPLICATION_FOCUS_IN]:
		_open_link()
	elif what == NOTIFICATION_WM_GO_BACK_REQUEST:
		if online and online.casting() == 1:
			online.stop()
		elif back_left > 0.0:
			if online: online.leave()
			Celular.hold(false)
			get_tree().quit()
		else:
			back_left = 2.5
			_say("Volte outra vez para sair do jogo")


func _open_link() -> void:
	var l := Celular.link()
	if l != "" and online:
		_visit(l)


## The buttons that mean something now.
func _buttons() -> Dictionary:
	if online and online.casting() == 1:
		return {"agir": "Desenhar", "desistir": "Desistir"}
	var b := {}
	if wizard.touring:
		b["passeio"] = "Assumir"
	elif wizard.at_helm():
		b["agir"] = "Soltar"
		b["ancora"] = "Âncora"
		b["rumo"] = "Rumo"
	else:
		b["voar"] = "Voar" if wizard.on_foot() else "Acelerar"
		b["subir"] = "Subir"
		b["descer"] = "Descer"
		if wizard.aboard() and wizard.deck_spot() > 0:
			b["agir"] = "Leme" if wizard.deck_spot() == 1 else "Âncora"
		b["passeio"] = "Passeio"
	b["hora"] = "Hora"
	if online:
		b["visao"] = "Visão"
		if online.casting() == 2:
			b["enviar"] = "Enviar"
			b["desfazer"] = "Desfazer"
		elif not online.visiting():
			b["invocar"] = "Invocar"
		if not online.active():
			b["entrar"] = "Entrar"
		elif online.casting() != 2:
			b["sair"] = "Sair" if online.visiting() else "Fechar"
	return b


func _on_button(what: String) -> void:
	match what:
		"agir":
			if online and online.casting() == 1: _summon()
			else: wizard.interact()
		"desistir", "desfazer": online.stop()
		"passeio": _toggle_tour()
		"ancora": wizard.anchor()
		"rumo": wizard.aim()
		"hora": engine.set_time_of_day(posmod(engine.time_of_day() + 1, 5), false)
		"visao": arcane = not arcane
		"invocar": _summon()
		"enviar": _send_invite()
		"entrar": _visit(DisplayServer.clipboard_get())
		"sair": _leave_world()


func _leave_world() -> void:
	if online.active():
		_say("De volta ao próprio mundo" if online.visiting() else "O mundo foi fechado")
		online.leave()


## The link goes last: whoever copies the whole message can still enter with it (online.rs, `invited`).
func _send_invite() -> void:
	if online.door() != "":
		Celular.share("Venha para o meu mundo no Ocean Engine: " + online.door())


## Address and password of the meeting point (servidor/): beside the game, or in the user's settings.
func _relay() -> String:
	# inside an Android package only res:// means anything
	if phone:
		return FileAccess.get_file_as_string("res://relay.conf")
	for p: String in [OS.get_executable_path().get_base_dir().path_join("relay.conf"), OS.get_config_dir().path_join("ocean-engine/relay.conf"), "res://relay.conf"]:
		if FileAccess.file_exists(p):
			return FileAccess.get_file_as_string(p)
	return ""


## The spell that calls an ally, see ritual.rs: aim, lay the circle, stay still.
func _summon() -> void:
	arcane = false
	online.cast(_relay(), args.get("nome", "Mago"))


func _visit(code: String) -> void:
	if online.visit(code, _relay(), args.get("nome", "Mago")):
		_say("Seguindo o convite...")
	else:
		_say("Não há um convite copiado" if _relay() != "" else "Falta o arquivo relay.conf ao lado do jogo")


func _on_invited(code: String) -> void:
	# a test run must not replace what the user has copied
	if args.has("invocar") or args.has("ritual"):
		print("[online] mundo %s convite %s" % [online.map_number(), code])
	else:
		DisplayServer.clipboard_set(online.door())
	if phone:
		_say("Mostre o QR code ou envie o link. Não se afaste do círculo")
		if not args.has("invocar") and not args.has("ritual"):
			_send_invite()
		return
	_say("Mostre o QR code ou envie o link, que já está copiado" if online.casting() == 2 else "Convite copiado. Envie a quem quiser chamar")


## Browsers hand links that begin with ocean-engine:// to the installed game. Only a packed game asks for them.
## On macOS the package itself declares them (export_presets.cfg).
func _own_links() -> void:
	if not OS.has_feature("template") or web or phone:
		return
	var exe := OS.get_executable_path()
	if OS.get_name() == "Linux":
		var dir := OS.get_environment("XDG_DATA_HOME")
		if dir == "":
			dir = OS.get_environment("HOME").path_join(".local/share")
		var file := dir.path_join("applications/ocean-engine.desktop")
		var text := "[Desktop Entry]\nType=Application\nName=Ocean Engine\nExec=\"%s\" -- entrar=%%u\nPath=%s\nTerminal=false\nNoDisplay=true\nMimeType=x-scheme-handler/ocean-engine;\n" % [exe, exe.get_base_dir()]
		if FileAccess.get_file_as_string(file) != text:
			DirAccess.make_dir_recursive_absolute(file.get_base_dir())
			var f := FileAccess.open(file, FileAccess.WRITE)
			if f:
				f.store_string(text)
				f.close()
				OS.create_process("xdg-mime", ["default", "ocean-engine.desktop", "x-scheme-handler/ocean-engine"])
	elif OS.get_name() == "Windows":
		var key := "HKCU\\Software\\Classes\\ocean-engine"
		# Godot wraps arguments that hold a space in quotes, but does not escape the quotes inside them
		OS.create_process("reg", ["add", key, "/ve", "/d", "URL:Ocean Engine", "/f"])
		OS.create_process("reg", ["add", key, "/v", "URL Protocol", "/f"])
		OS.create_process("reg", ["add", key + "\\shell\\open\\command", "/ve", "/d", "\\\"%s\\\" -- \\\"entrar=%%1\\\"" % exe.replace("/", "\\"), "/f"])


## Lays a circle by itself, for tests: on the meadow, or on the wall of a house with ritual=parede.
func _try_ritual() -> void:
	var p := Vector3(-1290, 0, 1500)
	var yaw := deg_to_rad(60.0)
	var pitch := -0.32
	if args["ritual"] == "parede":
		var d: Vector4 = engine.nearest_home(-2300.0, 900.0, -1)
		var out := Vector3(sin(d.w), 0, cos(d.w))
		var side := Vector3(out.z, 0, -out.x)
		p = Vector3(d.x, 0, d.z) + out * 6.0 + side * 1.5
		p.y = d.y
		yaw = d.w
		pitch = 0.05
	else:
		p.y = engine.ground(p.x, p.z) + 0.05
	wizard.place(p, yaw, pitch, 5.0)
	await get_tree().create_timer(2.0).timeout
	_summon()
	await get_tree().create_timer(1.0).timeout
	_shoot("mira")
	var t0 := Time.get_ticks_usec()
	_summon()
	print("[ritual] gravar levou %.1f ms" % ((Time.get_ticks_usec() - t0) / 1000.0))
	await get_tree().create_timer(1.3).timeout
	_shoot("meio")
	print("[ritual] porta %s" % online.gate_text())
	await get_tree().create_timer(2.7).timeout
	_shoot("qr")
	# as a player would stand to show the code to a phone
	if args["ritual"] == "parede":
		wizard.place(p - Vector3(cos(yaw), 0, -sin(yaw)) * 2.2, yaw - 0.3, 0.05, 4.0)
	else:
		wizard.place(p, yaw, -0.85, 7.0)
	await get_tree().create_timer(0.8).timeout
	_shoot("ler")
	if args.has("quebrar"):
		# away in three steps: whole, weak, gone
		for far: float in [9.0, 19.0, 24.0]:
			wizard.place(p + Vector3(sin(yaw), 0, cos(yaw)) * far, yaw, pitch, 5.0)
			await get_tree().create_timer(0.7).timeout
			_shoot("longe%d" % far)
			print("[ritual] a %d m: magia %d, mundo aberto %s, link '%s'" % [far, online.casting(), online.active(), online.door().left(20)])
	else:
		_film_crossing()


## Pictures of someone coming through the circle, for tests.
func _film_crossing() -> void:
	while not online.crossing():
		await get_tree().process_frame
	for k in 7:
		await get_tree().create_timer(0.7).timeout
		_shoot("passa%d" % k)
	print("[ritual] passou: magia %d, link '%s', em %.1v, a pé %s" % [online.casting(), online.door(), wizard.position, wizard.on_foot()])


func _shoot(what: String) -> void:
	await RenderingServer.frame_post_draw
	get_viewport().get_texture().get_image().save_png("%s_%s.png" % [args.get("foto", "ritual"), what])


func _on_world() -> void:
	ready_world = true
	if args.has("solido"): engine.set_flat(int(args["solido"]) if args["solido"] != "" else 31)
	if phone:
		toque.visible = true
		toque.process_mode = Node.PROCESS_MODE_INHERIT
	if online and args.has("mapa"):
		print("[online] mapa %s" % online.map_number())
	ship.visible = true
	wizard.give_ship(ship)
	title.text = ""
	if paint:
		paint.dabs = engine.dabs_texture()
		if args.has("kinds"):
			paint.ink = -1.0
	if args.has("bake"):
		var ok := engine.bake(args["bake"])
		print("[bake] ", ok)
		get_tree().quit(0 if ok else 1)
		return
	# measuring aids: clock=SECOND stops the wind, off=shadow,grass,paint,glow hides parts
	engine.clock = float(args.get("clock", "0"))
	for what: String in args.get("off", "").split(",", false):
		_part(what, false)
	if lens: await _map_ground()
	if args.has("profile"):
		show_hud = false
		_profile()
		return
	if args.has("minimo"):
		show_hud = false
		_lowest()
		return
	if args.has("pesos"):
		show_hud = false
		_weights()
		return
	if args.has("spots"):
		show_hud = false
		_spots(args["spots"], args.get("shots", "shots"))
		return
	if args.has("duplas"):
		show_hud = false
		_duplas(args["duplas"])
		return
	if args.has("shots"):
		show_hud = false
		_shots(args["shots"])
		return
	if lens:
		if phone and not args.has("scale"): _recall()
		await _warm()
		if phone: _open_link()
	if args.has("view"):
		if DUPLAS.has(args["view"]): _pose_dupla(DUPLAS[args["view"]])
		else: _go(args["view"])
		if args.has("solto"): wizard.frame(Vector3.ZERO, Vector3.ZERO, 0.0)
	elif args.has("stop"):
		_stop(args["stop"])
	elif args.has("walk"):
		_walk(args["walk"])
	elif args.has("navio"):
		var t: Node = load("res://ship_trial.gd").new()
		t.g = self
		add_child(t)
	elif args.has("tour"):
		wizard.start_tour(int(args["tour"]) if args["tour"] != "" else 0)
	else:
		# the mouse steers the camera from the start; browsers only allow it after a click
		if not web and not phone:
			Input.mouse_mode = Input.MOUSE_MODE_CAPTURED
		if args.has("fly") or args.has("autopad") or args.has("bench"):
			wizard.place(Vector3(-1240, engine.ground(-1240, 1545), 1545), deg_to_rad(60), deg_to_rad(-5), 6.5)
		else:
			# opens on the tour; the first touch of the controls takes over (flight.rs)
			wizard.start_tour(0)
			if args.has("maos"): _hands()
			if args.has("dedos"): _thumbs()
	if args.has("tod"):
		engine.set_time_of_day(int(args["tod"]), true)
	if online and args.has("invocar"):
		online.summon(_relay(), args.get("nome", "Mago"))
	elif online and args.has("ritual"):
		_try_ritual()
	elif online and args.has("entrar"):
		if args.has("chegada"):
			_film_crossing()
		_visit(args["entrar"])
	if args.has("nohud"):
		show_hud = false
	if args.has("medidor"):
		var m: Node = load("res://medidor.gd").new()
		m.g = self
		add_child(m)
	if args.has("bench"):
		DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
		await get_tree().create_timer(2.0).timeout
		bench_left = float(args["bench"])
		drawn0 = Engine.get_frames_drawn()
		last_usec = Time.get_ticks_usec()


## Scripted walks for tests and clips: walk=cidade|vila|casa0..3|tunel|avenida|degraus|carvalho|abeto|cipreste|pinho|antiga|lago
func _walk(n: String) -> void:
	var pts := PackedVector2Array()
	var woods := {"carvalho": 0, "abeto": 1, "cipreste": 2, "pinho": 3}
	if n == "cidade" or n == "vila":
		var t := 0 if n == "cidade" else 1
		pts = engine.street_walk(t, 7 if t == 0 else 1, 2.4 if t == 0 else 0.5, 220.0)
	elif n.begins_with("casa"):
		var d := engine.nearest_home(-2300.0, 900.0, int(n.substr(4)))
		var into := Vector2(-sin(d.w), -cos(d.w))
		var side := Vector2(-into.y, into.x)
		var door := Vector2(d.x, d.z)
		pts = [door - into * 5.0, door - into * 1.5, door + into * 1.6, door + into * 2.6 + side * 0.8, door + into * 3.4]
	elif n == "tunel":
		# through the hill and out onto the bridge
		pts = [Vector2(-1622, 1293), Vector2(-1652, 1322.5), Vector2(-1690, 1304.5)]
	elif n == "avenida":
		# off the bridge, under the gate, up the avenue
		pts = [Vector2(-2012, 1161), Vector2(-2035, 1151), Vector2(-2078, 1130)]
	elif n == "degraus":
		pts = [Vector2(3292, -1087), Vector2(3328, -1110)]
	elif woods.has(n):
		var p := engine.deep_wood(woods[n])
		# follow the lie of the land, as a path would
		var at := Vector2(p.x, p.z)
		var dir := 0.8
		for i in 14:
			pts.append(at)
			var best := dir
			var least := INF
			for k in range(-4, 5):
				var q := at + Vector2.from_angle(dir + k * 0.16) * 7.0
				var climb := absf(engine.raw(q.x, q.y) - engine.raw(at.x, at.y)) + absf(k) * 0.15
				if climb < least:
					least = climb
					best = dir + k * 0.16
			dir = best
			at += Vector2.from_angle(dir) * 7.0
	elif n == "lago":
		# from the beach into the shallows
		var a := Vector2(1750, 1750)
		var r := 20.0
		while r < 400.0 and engine.raw(a.x, a.y + r) > -0.1:
			r += 1.0
		for i in 8:
			pts.append(a + Vector2(i * 3.0, r - 8.0 + minf(i * 2.0, 8.4)))
	else:
		for i in 14:
			pts.append(Vector2(-920, -1945) + Vector2(sin(deg_to_rad(115.0)), -cos(deg_to_rad(115.0))) * i * 6.0)
	var to := pts[1] - pts[0]
	# the bridge deck is far above the ground, the tunnel floor far below it
	var floor_y := 120.65 if n in ["avenida", "tunel"] else engine.ground(pts[0].x, pts[0].y) + 0.05
	wizard.place(Vector3(pts[0].x, floor_y, pts[0].y), atan2(-to.x, -to.y), deg_to_rad(-4), 6.5)
	wizard.stroll_to(pts)
	var worst_stuck := 0.0
	while wizard.strolling():
		worst_stuck = maxf(worst_stuck, wizard.stuck)
		await get_tree().process_frame
	print("[walk] %s done at height %.1f, %.1f m from the goal, longest halt %.1f s, inside %s" % [n, wizard.position.y, Vector2(wizard.position.x, wizard.position.z).distance_to(pts[pts.size() - 1]), worst_stuck, wizard.is_inside()])


func _part(what: String, on: bool) -> void:
	if what.begins_with("sh:"):
		for n in what.trim_prefix("sh:").split("+"):
			_rival(n, on)
		return
	match what:
		"paint":
			if compat: _paint_on(on)
			else: paint.enabled = on
		"glow": env.glow_enabled = on
		"soft": RenderingServer.directional_soft_shadow_filter_set_quality(RenderingServer.SHADOW_QUALITY_SOFT_VERY_LOW if on else RenderingServer.SHADOW_QUALITY_HARD)
		"smaa": get_viewport().screen_space_aa = Viewport.SCREEN_SPACE_AA_DISABLED if on else Viewport.SCREEN_SPACE_AA_SMAA
		"half": _resize(1.0 if on else 0.7)
		"hero": wizard.visible = on
		"all": engine.visible = on
		"marks":
			for c in get_viewport().get_camera_3d().get_children():
				if c is MeshInstance3D: c.visible = on
		_: engine.set_part(what, on)


func _mean_gpu(n: int) -> float:
	for i in 6:
		await get_tree().process_frame
	var t := 0.0
	for i in n:
		await get_tree().process_frame
		t += _gpu_ms()
	return t / n


## A stop of the tour or a named view: t28 is stage 28 of the tour, t28+6 six seconds into it.
func _stop(v: String) -> void:
	if not VIEWS.has(v):
		var q := v.trim_prefix("t").split("+")
		wizard.start_tour(int(q[0]))
		await get_tree().create_timer(float(q[1]) if q.size() > 1 else 5.0).timeout
		wizard.touring = false
	else:
		_go(v)


## What each part costs on a warm GPU: profile=view,view parts=a,b. Each part goes off and on several times
## and is compared with its neighbours in time, so other programs on the GPU disturb both sides alike.
## A part can also be a rival shader: alt=DIR parts=sh:terrain,sh:paint_post swaps in DIR/terrain.gdshader.
func _profile() -> void:
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	var turns := int(args.get("turns", "3"))
	for v: String in args["profile"].split(",", false):
		await _stop(v)
		await _mean_gpu(60)
		print("[profile] %s total %.2f ms" % [v, await _mean_gpu(60)])
		for what: String in args.get("parts", "grass,shadow,paint,glow,homes,rooms,houses,dots,trees,cards,under,terrain,water,clouds,SkyDome").split(",", false):
			var gains := PackedFloat32Array()
			var tris := 0
			var base := 0.0
			_part(what, false)
			await _mean_gpu(20)
			_part(what, true)
			var before := await _mean_gpu(30)
			for k in turns:
				_part(what, false)
				var ms := await _mean_gpu(30)
				tris = -RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME)
				_part(what, true)
				var again := await _mean_gpu(30)
				gains.append(((before + again) * 0.5 - ms) / ((before + again) * 0.5) * 100.0)
				base += again / turns
				before = again
				tris += RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME)
			var m := 0.0
			for g in gains: m += g / turns
			var dev := 0.0
			for g in gains: dev += (g - m) * (g - m)
			print("[profile] %s  %-12s saves %5.1f%% +- %.1f  (of %.2f ms)  %5d mil tris" % [v, what, m, sqrt(dev / maxf(turns * (turns - 1), 1)), base, tris / 1000])
	get_tree().quit()


## Like profile, for a chip that other programs are using too: only ever adds time, so the lowest of many frames counts.
## minimo=view,view parts=a,b turns=N
func _lowest() -> void:
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	var parts := args.get("parts", "paint,glow").split(",", false) as PackedStringArray
	for v: String in args["minimo"].split(",", false):
		await _stop(v)
		var low := {"": 1e9}
		for what in parts:
			low[what] = 1e9
			_part(what, false)
			await _least(4)
			_part(what, true)
		for k in int(args.get("turns", "6")):
			for what: String in low:
				if what != "": _part(what, false)
				low[what] = minf(low[what], await _least(14))
				if what != "": _part(what, true)
		var line := ""
		for what: String in low: line += "  %s %.1f" % [what if what != "" else "tudo", low[what] if what == "" else low[""] - low[what]]
		print("[minimo] %s%s" % [v, line])
	get_tree().quit()


func _least(n: int) -> float:
	var m := 1e9
	for i in n:
		await RenderingServer.frame_post_draw
		# the reading comes some frames late
		if i > 6: m = minf(m, _gpu_ms())
	return m


## Which objects bring the most triangles and draw calls: pesos=view,view.
func _weights() -> void:
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	var count := func() -> Vector2i:
		return Vector2i(RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME), RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME))
	for v: String in args["pesos"].split(",", false):
		await _stop(v)
		wizard.film = Vector3.ZERO
		for i in 30: await get_tree().process_frame
		var all: Vector2i = count.call()
		var groups := {}
		for n in engine.get_children():
			if n is VisualInstance3D and n.visible:
				var k := String(n.name).rstrip("0123456789")
				# nameless ones are single pieces: told apart by where they stand
				if n is MeshInstance3D and k.begins_with("@"): k = "peça em %.0v" % n.position
				# malhas: every mesh on its own, by the triangles of one copy
				if args.has("malhas") and n is MultiMeshInstance3D and n.multimesh.mesh: k += " x%d" % (n.multimesh.mesh.surface_get_array_index_len(0) / 3)
				if not groups.has(k): groups[k] = []
				groups[k].append(n)
		for n: Node3D in [wizard, ship]:
			if n: groups["= %s" % n.name] = [n]
		var rows := []
		for k: String in groups:
			for n: Node3D in groups[k]: n.visible = false
			for i in 3: await get_tree().process_frame
			var d: Vector2i = all - count.call()
			for n: Node3D in groups[k]: n.visible = true
			rows.append([d.x / 1000, d.y, k, groups[k].size()])
		rows.sort_custom(func(a: Array, b: Array) -> bool: return a[0] > b[0])
		print("[pesos] %s: %d mil triângulos, %d chamadas, jogo %.1f ms, desenho %.1f ms" % [v, all.x / 1000, all.y, Performance.get_monitor(Performance.TIME_PROCESS) * 1000.0, RenderingServer.viewport_get_measured_render_time_cpu(_screen().get_viewport_rid()) + RenderingServer.get_frame_setup_time_cpu()])
		for r: Array in rows.slice(0, 16): print("[pesos]   %5d mil %4d chamadas  %s(%d)" % r)
	get_tree().quit()


var _own := {}

## Swaps a shader for a rival version read from alt=DIR, and back.
func _rival(n: String, on: bool) -> void:
	if n.begins_with("paint"):
		paint.rival = "" if on else FileAccess.get_file_as_string("%s/%s.glsl" % [args["alt"], n])
		return
	# sh:impostor_x swaps in DIR/impostor_x.gdshader for impostor.gdshader
	var s: Shader = load("res://shaders/%s.gdshader" % n.get_slice("_", 0))
	if not _own.has(n):
		_own[n] = s.code
	s.code = _own[n] if on else FileAccess.get_file_as_string("%s/%s.gdshader" % [args["alt"], n])


## Paints the land once from straight above; from afar the ground is read off this (terrain.gdshaderinc).
func _map_ground() -> void:
	var city := Vector2(-2540.0, 900.0)
	var village := Vector2(620.0, 520.0)
	ground = await _sheet(Vector2i(2048, 2048), [[Rect2(0, 0, 2048, 2048), Vector3(0, 0, 12288)]])
	RenderingServer.global_shader_parameter_set("g_ground", ground)
	towns = await _sheet(Vector2i(1024, 1536), [[Rect2(0, 0, 1024, 1024), Vector3(city.x, city.y, 1320)], [Rect2(0, 1024, 512, 512), Vector3(village.x, village.y, 480)]])
	RenderingServer.global_shader_parameter_set("g_town", towns)
	if args.has("mapa_chao"): towns.get_image().save_png(args["mapa_chao"])


func _sheet(size: Vector2i, parts: Array) -> ImageTexture:
	var desk := SubViewport.new()
	desk.size = size
	desk.disable_3d = true
	desk.transparent_bg = true
	desk.render_target_update_mode = SubViewport.UPDATE_ONCE
	for p: Array in parts:
		var sheet := ColorRect.new()
		sheet.position = p[0].position
		sheet.size = p[0].size
		sheet.material = ShaderMaterial.new()
		sheet.material.shader = load("res://shaders/ground_map.gdshader")
		sheet.material.set_shader_parameter("part", p[1])
		desk.add_child(sheet)
	add_child(desk)
	for i in 2: await RenderingServer.frame_post_draw
	var img := desk.get_texture().get_image()
	img.generate_mipmaps()
	desk.queue_free()
	return ImageTexture.create_from_image(img)


## Phones and browsers build each shader the first time it is on screen, and stall for it. So everything is
## shown once behind the veil, at a tiny size, before the player sees the world.
func _warm() -> void:
	var start := Time.get_ticks_msec()
	var tod: int = engine.time_of_day()
	warming = true
	var size_was := lens_scale
	_resize(0.1)
	if online:
		for n in sight_quads: n.visible = true
	var all := ["cidade_perto", "floresta_musgo", "noite_castelo"]
	for v: String in all:
		title.text = "Pintando o mundo... %d%%" % (30 * all.find(v) / all.size())
		await get_tree().process_frame
		_go(v)
		for i in 3: await get_tree().process_frame
	if phone and not args.has("scale") and not spare_known:
		await _fit()
		size_was = lens_scale
		_resize(0.1)
	# what the views did not show: one of each material, wherever in the world it belongs
	var extra: Array[GeometryInstance3D] = []
	var seen := {}
	for n: Node in find_children("*", "GeometryInstance3D", true, false):
		var mesh: Mesh = n.mesh if n is MeshInstance3D else (n.multimesh.mesh if n is MultiMeshInstance3D and n.multimesh else null)
		if not mesh: continue
		for k in mesh.get_surface_count():
			var mat: Material = n.material_override if n.material_override else mesh.surface_get_material(k)
			for coat: Material in [mat] + Array(engine.coats(n)):
				if coat is ShaderMaterial and coat.shader: _sample(n, mesh, k, coat, seen, extra)
	for i in extra.size():
		title.text = "Pintando o mundo... %d%%" % (30 + 70 * i / extra.size())
		extra[i].visible = true
		await get_tree().process_frame
		await get_tree().process_frame
		extra[i].visible = false
	for n in extra: n.queue_free()
	_resize(size_was)
	engine.set_time_of_day(tod, true)
	title.text = ""
	warming = false
	tune_time = -3.0
	print("[aquece] %d ms, %d exemplares" % [Time.get_ticks_msec() - start, extra.size()])


func _sample(n: GeometryInstance3D, mesh: Mesh, k: int, mat: ShaderMaterial, seen: Dictionary, extra: Array[GeometryInstance3D]) -> void:
	var many := n is MultiMeshInstance3D
	var key := "%s %s %s %s" % [mat.shader.get_rid(), many, n.cast_shadow, mesh.surface_get_format(k) if mesh is ArrayMesh else 0]
	if seen.has(key): return
	seen[key] = true
	var twin: GeometryInstance3D
	if many:
		twin = MultiMeshInstance3D.new()
		twin.multimesh = MultiMesh.new()
		twin.multimesh.transform_format = MultiMesh.TRANSFORM_3D
		twin.multimesh.use_colors = n.multimesh.use_colors
		twin.multimesh.use_custom_data = n.multimesh.use_custom_data
		twin.multimesh.mesh = mesh
		twin.multimesh.instance_count = 1
		twin.multimesh.set_instance_transform(0, Transform3D.IDENTITY)
	else:
		twin = MeshInstance3D.new()
		twin.mesh = mesh
	twin.material_override = mat
	twin.cast_shadow = n.cast_shadow
	twin.extra_cull_margin = 16384.0
	twin.visible = false
	add_child(twin)
	twin.global_position = cam.global_position - cam.global_basis.z * 20.0
	extra.append(twin)


func _go(v: String) -> void:
	var d: Array = VIEWS[v]
	var p: Vector3 = d[0]
	p.y += engine.ground(p.x, p.z)
	engine.set_time_of_day(d[4], true)
	wizard.place(p, deg_to_rad(d[1]), deg_to_rad(d[2]), d[3])


## Free studies from a JSON file: name -> { at:[x,agl,z] or home:[x,z,kind,forward metres], yaw, pitch, zoom, tod, film:[deg,h,d], ride, speed, walk:[[x,z]..], wait }
func _spots(file: String, dir: String) -> void:
	DirAccess.make_dir_recursive_absolute(dir)
	var list: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(file))
	for n: String in list:
		var d: Dictionary = list[n]
		engine.set_time_of_day(int(d.get("tod", 0)), true)
		var yaw := deg_to_rad(d.get("yaw", 0.0))
		var p := Vector3.ZERO
		if d.has("home"):
			var h: Array = d["home"]
			var door := engine.nearest_home(h[0], h[1], int(h[2]))
			# yaw 0 looks into the house
			p = Vector3(door.x, door.y + 0.05, door.z) - Vector3(sin(door.w), 0, cos(door.w)) * float(h[3])
			yaw += door.w
		elif d.has("wood"):
			p = engine.deep_wood(int(d["wood"]))
		elif d.has("shoal"):
			p = engine.nearest_shoal(d["shoal"][0], d["shoal"][1]) + Vector3(0, 2.4, 0) - Vector3(sin(yaw), 0, cos(yaw)) * -7.0
			p.y = 1.6
		else:
			p = Vector3(d["at"][0], engine.ground(d["at"][0], d["at"][2]) + float(d["at"][1]), d["at"][2])
		wizard.film = Vector3.ZERO
		wizard.place(p, yaw, deg_to_rad(d.get("pitch", -6.0)), d.get("zoom", 6.5))
		if d.has("film"):
			wizard.film = Vector3(deg_to_rad(d["film"][0]), d["film"][1], d["film"][2])
		if d.has("walk"):
			var pts := PackedVector2Array()
			for q: Array in d["walk"]:
				pts.append(Vector2(p.x + q[0], p.z + q[1]))
			wizard.stroll_to(pts)
		var until := elapsed + float(d.get("wait", 0.6))
		while elapsed < until:
			if d.has("ride"):
				wizard.hold(d["ride"], d.get("speed", 0.0))
			await get_tree().process_frame
		await RenderingServer.frame_post_draw
		var ms := _gpu_ms()
		get_viewport().get_texture().get_image().save_png("%s/%s.png" % [dir, n])
		print("[shot] %s gpu %.2f ms, at %.1v foot %s inside %s stuck %.1f" % [n, ms, wizard.position, wizard.on_foot(), wizard.is_inside(), wizard.stuck])
	get_tree().quit()


## Sets up one composed shot: wizard, lens and light.
func _pose_dupla(d: Dictionary) -> void:
	var o: Vector4
	if d.has("site"):
		o = wizard.site(d["site"])
	else:
		o = Vector4(d["at"][0], engine.ground(d["at"][0], d["at"][1]), d["at"][1], deg_to_rad(d["at"][2]))
	var ahead := Vector3(sin(o.w), 0, cos(o.w))
	var right := Vector3(-ahead.z, 0, ahead.x)
	var from := Vector3(o.x, o.y, o.z)
	var put := func(a: Array) -> Vector3: return from + right * float(a[0]) + Vector3(0, a[1], 0) + ahead * float(a[2])
	engine.set_time_of_day(int(d["tod"]), true)
	# without a sitting pose he stands beside the chair
	var h: Array = d["hero"] if wizard.has_method("pose") else d.get("stand", d["hero"])
	var p: Vector3 = put.call(h)
	var eye: Vector3 = put.call(d["eye"])
	var look: Vector3 = put.call(d["look"])
	if d.has("at"):
		# open country: heights count from the ground right there
		p.y = engine.ground(p.x, p.z) + h[1]
		eye.y = engine.ground(eye.x, eye.z) + d["eye"][1]
		look.y = eye.y + d["look"][1]
	# the wizard's yaw 0 looks along -z
	wizard.frame(eye, eye + ahead, d["fov"])
	wizard.place(p, o.w + PI + deg_to_rad(d.get("face", 0.0)), 0.0, 5.0)
	if d.has("ride"):
		wizard.hold(d["ride"], 0.0)
	# sitting poses exist only in newer wizards
	if wizard.has_method("pose"):
		wizard.call("pose", int(d.get("pose", 0)))
	wizard.frame(eye, look, d["fov"])


func _duplas(dir: String) -> void:
	DirAccess.make_dir_recursive_absolute(dir)
	var only: PackedStringArray = args.get("only", "").split(",", false)
	var list: Dictionary = DUPLAS
	if args.has("file"):
		list = JSON.parse_string(FileAccess.get_file_as_string(args["file"]))
	for n: String in list:
		if only.size() > 0 and not Array(only).any(func(o: String) -> bool: return n.contains(o)):
			continue
		_pose_dupla(list[n])
		var until := elapsed + float(list[n].get("wait", 1.0))
		while elapsed < until:
			if list[n].has("ride"):
				wizard.hold(list[n]["ride"], 0.0)
			await get_tree().process_frame
		await RenderingServer.frame_post_draw
		var ms := _gpu_ms()
		get_viewport().get_texture().get_image().save_png("%s/%s.png" % [dir, n])
		print("[shot] %s gpu %.2f ms, hero %.1v lens %.1v ground %.1f" % [n, ms, wizard.position, cam.position, engine.raw(cam.position.x, cam.position.z)])
	get_tree().quit()


func _shots(dir: String) -> void:
	DirAccess.make_dir_recursive_absolute(dir)
	var only: PackedStringArray = args.get("only", "").split(",", false)
	for v: String in VIEWS:
		if only.size() > 0 and not only.has(v):
			continue
		_go(v)
		for i in 24:
			await get_tree().process_frame
		# the shadows of the hills are worked out on the side and arrive later
		await get_tree().create_timer(1.2).timeout
		await RenderingServer.frame_post_draw
		var ms := _gpu_ms()
		get_viewport().get_texture().get_image().save_png("%s/%s.png" % [dir, v])
		print("[shot] %s gpu %.2f ms, terrain %d, trees %d" % [v, ms, engine.terrain_nodes, engine.near_trees])
	get_tree().quit()


func _process(dt: float) -> void:
	if not ready_world:
		return
	elapsed += dt
	if not warming: fade = move_toward(fade, 0.0, dt / 1.2)
	veil.color.a = 0.0 if args.has("shots") or args.has("spots") or args.has("duplas") else fade
	if (web or phone) and not args.has("scale") and not warming:
		_tune(dt)
	elif not web and not args.has("scale") and not args.has("spots") and not args.has("shots") and not args.has("duplas") and not args.has("profile") and not args.has("pesos"):
		_pace(_gpu_ms(), dt)
	if args.has("fly"):
		_autofly()
	if args.has("autopad"):
		_autopad()
	if args.has("log_input") and Engine.get_process_frames() % 10 == 0:
		var fwd := -cam.global_basis.z
		print("[input] %.2f pos %.1v yaw %.2f pitch %.2f speed %.0f dist %.1f tod %d tour %s pads %s" % [Time.get_unix_time_from_system(), wizard.position, atan2(-fwd.x, -fwd.z), asin(fwd.y), wizard.speed, cam.position.distance_to(wizard.position), engine.time_of_day(), wizard.touring, Input.get_connected_joypads().map(func(d: int) -> String: return "%s known=%s" % [Input.get_joy_name(d), Input.is_joy_known(d)])])
	if args.has("quit_after") and elapsed > float(args["quit_after"]):
		if wizard.strolling():
			print("[walk] %s unfinished at %.1v, halted for %.1f s, inside %s" % [args.get("walk", ""), wizard.position, wizard.stuck, wizard.is_inside()])
		get_tree().quit()
	var g := _gpu_ms()
	if bench_left > 0.0:
		# wall clock, not dt: the engine smooths and clamps dt
		var now := Time.get_ticks_usec()
		var ms := (now - last_usec) / 1000.0
		last_usec = now
		frames.append(ms)
		gpu.append(g)
		scales.append(_scale_now())
		prims.append(RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME))
		cpu.append(RenderingServer.viewport_get_measured_render_time_cpu(_screen().get_viewport_rid()) + RenderingServer.get_frame_setup_time_cpu())
		game_ms.append(Performance.get_monitor(Performance.TIME_PROCESS) * 1000.0)
		stage.append(engine.stage_ms.x + engine.stage_ms.y + engine.stage_ms.z)
		draw_calls.append(RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME))
		if ms > 16.67:
			worst.append([snappedf(elapsed, 0.01), snappedf(ms, 0.1), wizard.tour_index(), engine.stage_ms.snappedf(0.01)])
		if engine.blocked(cam.position, 0.3):
			cam_blocked += 1
		if engine.blocked(wizard.position + Vector3(0, 1.0, 0), 0.4) and not wizard.on_foot():
			hero_blocked += 1
		# camera jolt: change of its offset to the wizard in one frame, as a speed
		var off := cam.position - wizard.position
		if frames.size() > 1:
			jolts.append(off.distance_to(last_off))
		last_off = off
		bench_left -= dt
		if bench_left <= 0.0:
			_report()
	notice_left -= dt
	notice.visible = notice_left > 0.0
	notice.modulate.a = clampf(notice_left, 0.0, 1.0)
	if phone:
		back_left -= dt
		hud_left -= dt
		if online:
			Celular.hold(online.active())
		if last_pad >= 0: toque.rest()
		hud.size.x = get_viewport().get_visible_rect().size.x - 620.0
		hud.modulate.a = clampf(maxf(toque.shown, hud_left), 0.0, 1.0)
	hud.visible = show_hud and not warming
	mark.visible = online != null and (sight > 0.5 or online.casting() == 1)
	# online test: a picture and the cost once visitors have settled
	if online and args.has("foto") and not (args.has("ritual") or args.has("chegada") or args.has("navio")) and (online.others() > 0 or not online.active()):
		photo_wait += dt
		if photo_wait > 5.0 and not (photo_step == 1 or photo_step == 2 and photo_wait < 14.0):
			game_ms.append(online.cost_ms)
			gpu.append(g)
			frames.append(dt * 1000.0)
		# plain, while the sight opens, and open
		for k in 3:
			if photo_step == k and photo_wait > [10.0, 13.0, 18.0][k]:
				photo_step += 1
				print("[foto] %d: %d aqui, linha %s, magos %.2f ms (pior de 100: %.2f), placa %.2f ms, quadro %.2f ms (pior de 100: %.2f), %s, em %.0v" % ([k, online.others(), online.line()] + _photo_cost() + [engine.time_name(), wizard.position]))
				get_viewport().get_texture().get_image().save_png("%s_%d.png" % [args["foto"], k])
				arcane = true
				if k == 2:
					get_tree().quit()
	if online:
		_see(dt)
	if show_hud:
		var cost := "GPU %.1f ms" % g if g > 0.0 else "resolução %d%%" % roundi(_scale_now() * 100.0)
		hud.text = "%d FPS   %s   %s   %d km/h   altitude %d m\n%s" % [Engine.get_frames_per_second(), cost, engine.time_name(), wizard.speed * 3.6, cam.position.y, _help()]


## A phone shows what the PC shows. Only one that cannot keep up gives things away, one on top of the other, from what
## is missed least: shadows and far grass, then the paint of sky, leaves, water, ground and objects (see FLAT in engine.rs).
const SPARE: Array[int] = [0, 0, 16, 18, 26, 30, 31]
const SPARE_FILE := "user://celular.cfg"
## Changes whenever the cost of the picture does, so that every phone is measured anew.
const SPARE_VERSION := 1
## Fewer pixels than this only once there is nothing left to give away.
const SPARE_SCALE := 0.5
var spare := 0
var spare_known := false
var spare_slow := 0
## Fewer cuts than this were too much for it, and whether it has strength left over for one cut less
var spare_least := 0
var spare_slack := false


func _spare(level: int) -> void:
	spare = clampi(level, 0, SPARE.size() - 1)
	lean = spare > 0
	engine.set_lean(lean)
	engine.set_flat(SPARE[spare])


## What this phone turned out to manage the last time.
func _recall() -> void:
	var f := ConfigFile.new()
	if f.load(SPARE_FILE) != OK or f.get_value("imagem", "versao", 0) != SPARE_VERSION: return
	spare_known = true
	spare_least = f.get_value("imagem", "minimo", 0)
	var level: int = f.get_value("imagem", "cortes", 0)
	if f.get_value("imagem", "folga", false) and level > spare_least: level -= 1
	_spare(level)
	_resize(clampf(f.get_value("imagem", "escala", 1.0), 0.42, 1.0))
	if args.has("afina"): print("[afina] lembrado: %d cortes, %.2f" % [spare, lens_scale])


func _remember() -> void:
	var f := ConfigFile.new()
	f.set_value("imagem", "versao", SPARE_VERSION)
	f.set_value("imagem", "cortes", spare)
	f.set_value("imagem", "escala", lens_scale)
	f.set_value("imagem", "minimo", spare_least)
	f.set_value("imagem", "folga", spare_slack)
	f.save(SPARE_FILE)


## First start: finds out behind the veil how much this phone can show, so that nothing changes its looks in play.
func _fit() -> void:
	var sync := DisplayServer.window_get_vsync_mode()
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	var cap := Engine.max_fps
	Engine.max_fps = 0
	var ms := 0.0
	title.text = "Ajustando ao seu celular..."
	_resize(SPARE_SCALE)
	while true:
		ms = 0.0
		for v: String in ["floresta_musgo", "cidade_perto"]:
			_go(v)
			for i in 5: await get_tree().process_frame
			var took: Array[float] = []
			for i in 14:
				var t := Time.get_ticks_usec()
				await get_tree().process_frame
				took.append((Time.get_ticks_usec() - t) / 1000.0)
			took.sort()
			# a phone shows a picture only when its screen ticks (11 or 22 ms at 90 Hz): the mean tells what lies between
			var sum := 0.0
			for k in range(1, took.size() - 1): sum += took[k]
			ms = maxf(ms, sum / (took.size() - 2) * float(args.get("lento", "1")))
		if args.has("afina"): print("[afina] %d cortes a %.2f: %.1f ms" % [spare, lens_scale, ms])
		if ms <= 17.5 or spare == SPARE.size() - 1: break
		# far too slow: no need to try every step
		_spare(spare + (2 if ms > 28.0 else 1))
	# what is left over goes into pixels, what is missing comes out of them; about half of the time follows their number
	_resize(clampf(SPARE_SCALE * sqrt(maxf(1.0 + (15.5 / ms - 1.0) * 1.6, 0.3)), 0.42, 1.0))
	Engine.max_fps = cap
	DisplayServer.window_set_vsync_mode(sync)
	_remember()


## Browsers often run on the integrated GPU: lower the 3D resolution until the frame rate holds,
## and drop shadows last. A browser only goes down, so it never oscillates.
func _tune(dt: float) -> void:
	# background tabs and hitches say nothing about the GPU
	if dt > 0.5:
		return
	tune_time += dt
	if tune_time < 0.0:
		return
	tune_frames += 1
	if tune_time < 1.5:
		return
	var fps := tune_frames / tune_time
	tune_time = 0.0
	tune_frames = 0
	if args.has("afina"): print("[afina] %.1f fps a %.2f, teto %.2f" % [fps, _scale_now(), lens_bad])
	var goal := 60.0 if phone else 55.0
	var least := (0.42 if spare == SPARE.size() - 1 else SPARE_SCALE) if phone else 0.45
	lens_rest = maxi(lens_rest - 1, 0)
	if fps >= goal * 0.9:
		spare_slow = 0
		# The phone keeps up with its 60: give the picture more pixels by small steps. A size that failed is left
		# alone for a minute or so, then tried again, for the view may have grown lighter.
		if lens:
			lens_was = 0.0
			lens_bad *= 1.001
			lens_fine = lens_fine + 1 if fps > goal * 0.965 else 0
			if lens_fine >= 8 and _scale_now() < lens_best:
				lens_fine = 0
				var up := minf(lens_best, _scale_now() * 1.10)
				if up < lens_bad * 0.98:
					_resize(up)
					if phone and spare > 0 and up > 0.66 and not spare_slack:
						spare_slack = true
						_remember()
					tune_time = -0.5
		return
	lens_fine = 0
	if lens and lens_rest > 0: return
	if lens and lens_was > 0.0 and fps < lens_was * 1.06:
		# fewer pixels hardly helped: what weighs here is something else, so keep the finer picture
		lens_was = 0.0
		lens_rest = 120
		_resize(minf(lens_bad, 1.0))
		if phone: _give_up_one()
		return
	if _scale_now() > least:
		lens_was = fps
		lens_bad = minf(lens_bad, _scale_now())
		_resize(maxf(least, _scale_now() * clampf(sqrt(fps / goal), 0.6, 0.93)))
	# a little short of 60, or for a moment, is better than a poorer picture
	elif phone:
		spare_slow += 1
		if fps < goal * 0.85 and spare_slow >= 3: _give_up_one()
	elif not lean and fps < goal * 0.9:
		lean = true
		engine.set_lean(true)
	tune_time = -0.5


func _give_up_one() -> void:
	spare_slow = 0
	if spare < SPARE.size() - 1:
		_spare(spare + 1)
		spare_least = spare
		spare_slack = false
		lens_bad = 9.0
		lens_was = 0.0
	_remember()
	if args.has("afina"): print("[afina] agora %d cortes" % spare)


## Desktop: keep the GPU inside the 120 fps budget by painting on a slightly smaller canvas when a view is
## heavy. Few sizes and rare steps, because each change rebuilds the buffers, which costs one long frame.
const BUDGET := 6.9
const SIZES: Array[float] = [1.0, 0.92, 0.85, 0.78, 0.72]
## Measured: a little over half of the frame follows the number of pixels.
const PER_PIXEL := 0.58
var pace_ms := 0.0
var pace_wait := 1.0
var pace_at := -1

func _pace(ms: float, dt: float) -> void:
	var vp := get_viewport()
	var px := vp.get_visible_rect().size if vp is Window == false else Vector2((vp as Window).size)
	# sizes are relative to 1080p, so a 4K screen starts from the same amount of paint
	var top := minf(1.0, sqrt(1920.0 * 1080.0 / maxf(px.x * px.y, 1.0)))
	if pace_at < 0:
		pace_at = 1
		vp.scaling_3d_mode = Viewport.SCALING_3D_MODE_FSR if top < 0.8 else Viewport.SCALING_3D_MODE_BILINEAR
		vp.scaling_3d_scale = SIZES[pace_at] * top
	# quick to notice a heavier view, slow to trust a lighter one
	pace_ms = lerpf(pace_ms, ms, 0.10 if ms > pace_ms else 0.05)
	pace_wait -= dt
	if pace_wait > 0.0 or ms <= 0.0:
		return
	var cost := func(k: int) -> float: return pace_ms * (1.0 - PER_PIXEL + PER_PIXEL * pow(SIZES[k] / SIZES[pace_at], 2.0))
	var next := pace_at
	if pace_ms > BUDGET:
		# straight to the size that fits
		while next < SIZES.size() - 1 and cost.call(next) > BUDGET * 0.97:
			next += 1
	elif pace_at > 0 and cost.call(pace_at - 1) < BUDGET * 0.93:
		next = pace_at - 1
	if next != pace_at:
		pace_wait = 0.5 if next > pace_at else 2.5
		pace_ms = cost.call(next)
		pace_at = next
		vp.scaling_3d_scale = SIZES[pace_at] * top


func _photo_cost() -> Array:
	if game_ms.is_empty():
		return [0.0, 0.0, 0.0, 0.0, 0.0]
	var c := _sorted(game_ms)
	var f := _sorted(frames)
	var r := [c[c.size() / 2], c[c.size() * 99 / 100], _sorted(gpu)[gpu.size() / 2], f[f.size() / 2], f[f.size() * 99 / 100]]
	game_ms.clear()
	gpu.clear()
	frames.clear()
	return r


func _sorted(a: PackedFloat32Array) -> PackedFloat32Array:
	var b := a.duplicate()
	b.sort()
	return b


## Test pilot: drives the real keyboard and mouse path of free flight.
func _autofly() -> void:
	var t := fmod(elapsed, 16.0)
	_key(KEY_W, t < 13.0)
	_key(KEY_SHIFT, t > 3.0 and t < 11.0)
	_key(KEY_D, t > 5.0 and t < 7.0)
	_key(KEY_SPACE, t > 1.0 and t < 2.5)
	_key(KEY_CTRL, t > 8.0 and t < 9.5)
	Input.mouse_mode = Input.MOUSE_MODE_CAPTURED
	var m := InputEventMouseMotion.new()
	m.relative = Vector2(6.0 * sin(elapsed * 0.7), 1.5 * cos(elapsed * 1.1)) * get_process_delta_time() * 60.0
	Input.parse_input_event(m)


## Test pilot for controllers: one input at a time, two seconds each, on an empty slot.
func _autopad() -> void:
	var step := int(elapsed / 2.0)
	var on := fmod(elapsed, 2.0) < 1.0
	if step == pad_step and on == pad_on:
		return
	pad_step = step
	pad_on = on
	var axes := [[JOY_AXIS_LEFT_Y, -1.0], [JOY_AXIS_RIGHT_X, 1.0], [JOY_AXIS_RIGHT_Y, -1.0], [JOY_AXIS_TRIGGER_RIGHT, 1.0], [JOY_AXIS_LEFT_X, 0.1]]
	var buttons := [JOY_BUTTON_A, JOY_BUTTON_B, JOY_BUTTON_DPAD_DOWN, JOY_BUTTON_DPAD_RIGHT, JOY_BUTTON_Y]
	if step < axes.size():
		var m := InputEventJoypadMotion.new()
		m.axis = axes[step][0]
		m.axis_value = axes[step][1] if on else 0.0
		print("[pad] axis %d = %.1f" % [m.axis, m.axis_value])
		Input.parse_input_event(m)
	elif step < axes.size() + buttons.size():
		var b := InputEventJoypadButton.new()
		b.button_index = buttons[step - axes.size()]
		b.pressed = on
		print("[pad] button %d %s" % [b.button_index, on])
		Input.parse_input_event(b)
	elif step < axes.size() + buttons.size() + 4:
		_key([KEY_LEFT, KEY_RIGHT, KEY_UP, KEY_X][step - 10], on)
		print("[key] %d %s" % [step - 10, on])


## Test pilot (maos): every kind of control must take over from the tour; a knock on the mouse must not.
func _hands() -> void:
	await get_tree().create_timer(3.0).timeout
	print("[maos] abre no passeio: ", wizard.touring)
	for n: String in ["nada", "tremor", "mouse", "W", "seta", "espaco", "shift", "zoom", "roda", "clique", "analogico", "camera", "gatilho", "botao A", "tecla H"]:
		wizard.start_tour(0)
		await get_tree().create_timer(1.5).timeout
		var before := wizard.position
		for on: bool in [true, false]:
			match n:
				"tremor", "mouse":
					var m := InputEventMouseMotion.new()
					m.relative = Vector2(3.0 if n == "tremor" else 40.0, 0.0) if on else Vector2.ZERO
					Input.parse_input_event(m)
				"W": _key(KEY_W, on)
				"seta": _key(KEY_LEFT, on)
				"espaco": _key(KEY_SPACE, on)
				"shift": _key(KEY_SHIFT, on)
				"zoom": _key(KEY_X, on)
				"tecla H": _key(KEY_H, on)
				"roda", "clique":
					var b := InputEventMouseButton.new()
					b.button_index = MOUSE_BUTTON_WHEEL_UP if n == "roda" else MOUSE_BUTTON_LEFT
					b.pressed = on
					Input.parse_input_event(b)
				"analogico", "camera", "gatilho":
					var a := InputEventJoypadMotion.new()
					a.axis = {"analogico": JOY_AXIS_LEFT_Y, "camera": JOY_AXIS_RIGHT_X, "gatilho": JOY_AXIS_TRIGGER_RIGHT}[n]
					a.axis_value = 0.8 if on else 0.0
					Input.parse_input_event(a)
				"botao A":
					var j := InputEventJoypadButton.new()
					j.button_index = JOY_BUTTON_A
					j.pressed = on
					Input.parse_input_event(j)
			await get_tree().create_timer(0.3).timeout
		var stays: bool = n in ["nada", "tremor", "tecla H"]
		print("[maos] %s: passeio %s, %s (andou %.0f m)" % [n, wizard.touring, "certo" if wizard.touring == stays else "ERRADO", wizard.position.distance_to(before)])
	get_tree().quit()


## Test pilot (dedos, with celular): what fingers on the glass must and must not do.
func _thumbs() -> void:
	var ok := func(what: String, good: bool) -> void: print("[dedos] %s: %s" % [what, "certo" if good else "ERRADO"])
	var finger := func(k: int, p: Vector2, down: bool) -> void:
		var t := InputEventScreenTouch.new()
		t.index = k
		t.position = p
		t.pressed = down
		toque._input(t)
	var drag := func(k: int, p: Vector2, by: Vector2) -> void:
		var d := InputEventScreenDrag.new()
		d.index = k
		d.position = p
		d.relative = by
		toque._input(d)
	var wait := func(s: float) -> void: await get_tree().create_timer(s).timeout
	var s := toque.size
	var free := Vector2(s.x * 0.6, s.y * 0.5)
	await wait.call(1.0)
	ok.call("escondidos no começo", toque.shown == 0.0)
	finger.call(0, free, true)
	finger.call(0, free, false)
	await wait.call(0.4)
	ok.call("um toque mostra", toque.shown == 1.0 and wizard.touring)
	if args.has("foto"): await _shoot("botoes")
	await wait.call(2.2)
	ok.call("ainda visíveis aos 2,6 s", toque.shown == 1.0)
	await wait.call(1.3)
	ok.call("sumiram aos 3,9 s", toque.shown == 0.0)
	# a hidden button only shows itself
	var day := engine.time_of_day()
	var hour: Vector2 = toque._at["hora"][0]
	finger.call(0, hour, true)
	finger.call(0, hour, false)
	await wait.call(0.3)
	ok.call("botão escondido não dispara", engine.time_of_day() == day)
	finger.call(0, hour, true)
	finger.call(0, hour, false)
	ok.call("botão visível dispara", engine.time_of_day() == posmod(day + 1, 5))
	finger.call(0, free, true)
	drag.call(0, free + Vector2(60, 0), Vector2(60, 0))
	ok.call("arrastar assume o controle", not wizard.touring)
	finger.call(0, free, false)
	wizard.place(Vector3(-1290, engine.ground(-1290, 1500) + 0.05, 1500), 1.0, -0.1, 5.0)
	await wait.call(0.5)
	var was := wizard.position
	var left := Vector2(s.x * 0.2, s.y * 0.6)
	finger.call(0, left, true)
	drag.call(0, left + Vector2(0, -80), Vector2(0, -80))
	await wait.call(1.5)
	ok.call("polegar esquerdo anda", wizard.position.distance_to(was) > 1.0 and wizard.on_foot())
	await wait.call(2.5)
	ok.call("botões somem com o polegar ainda no lugar", toque.shown == 0.0)
	var fly: Vector2 = toque._at["voar"][0]
	finger.call(1, fly, true)
	await wait.call(1.5)
	ok.call("segurar Voar monta na vassoura", not wizard.on_foot())
	finger.call(1, fly, false)
	finger.call(0, left, false)
	await wait.call(0.2)
	was = wizard.position
	await wait.call(4.0)
	ok.call("soltar para", wizard.speed < 3.0)
	var pad := InputEventJoypadMotion.new()
	pad.axis = JOY_AXIS_RIGHT_X
	pad.axis_value = 0.8
	_unhandled_input(pad)
	await wait.call(1.0)
	ok.call("controle dispensa os botões", last_pad == 0 and toque.shown == 0.0)
	finger.call(0, free, true)
	finger.call(0, free, false)
	await wait.call(0.3)
	ok.call("tocar traz os botões de volta", last_pad == -1 and toque.shown == 1.0)
	get_tree().quit()


func _key(k: Key, down: bool) -> void:
	if Input.is_physical_key_pressed(k) == down:
		return
	var e := InputEventKey.new()
	e.physical_keycode = k
	e.keycode = k
	e.pressed = down
	Input.parse_input_event(e)


func _slowest() -> Array:
	worst.sort_custom(func(a: Array, b: Array) -> bool: return a[1] > b[1])
	return worst.slice(0, 12)


func _report() -> void:
	var f := frames.duplicate()
	f.sort()
	var gs := gpu.duplicate()
	gs.sort()
	var n := f.size()
	var sum := 0.0
	for x in f:
		sum += x
	var pick := func(a: PackedFloat32Array, q: float) -> float: return a[mini(int(a.size() * q), a.size() - 1)]
	var slow := 0
	for x in f:
		if x > 16.67:
			slow += 1
	var mean := func(a: PackedFloat32Array) -> float:
		var t := 0.0
		for x in a: t += x
		return t / maxi(a.size(), 1)
	var r := {
		# time spent at a low internal resolution is what the picture pays for the frame rate
		"scale_avg": mean.call(scales), "scale_min": _sorted(scales)[0],
		"prims_median": pick.call(_sorted(prims), 0.5), "prims_max": _sorted(prims)[-1], "draw_calls_max": _sorted(draw_calls)[-1],
		"cpu_render_ms": pick.call(_sorted(cpu), 0.5), "cpu_render_p99": pick.call(_sorted(cpu), 0.99), "process_ms": mean.call(game_ms),
		"stage_ms": mean.call(stage), "stage_p99": pick.call(_sorted(stage), 0.99), "stage_max": _sorted(stage)[-1],
		"vram_mb": RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_VIDEO_MEM_USED) / 1048576.0,
		# a covered window stops presenting and reports a frozen GPU time: such a run measures nothing
		"valid": gs[gs.size() - 1] - gs[0] > 0.3,
		"gpu": RenderingServer.get_video_adapter_name(), "size": str(get_viewport().get_visible_rect().size), "window": str(DisplayServer.window_get_size()),
		"scale": _scale_now(), "frames": n, "seconds": sum / 1000.0, "end_pos": str(wizard.position.round()),
		"fps_avg": n / (sum / 1000.0), "fps_1pct_low": 1000.0 / pick.call(f, 0.99), "fps_0.1pct_low": 1000.0 / pick.call(f, 0.999),
		"ms_median": pick.call(f, 0.5), "ms_max": f[n - 1], "gpu_ms_median": pick.call(gs, 0.5), "gpu_ms_p99": pick.call(gs, 0.99),
		"frames_drawn": Engine.get_frames_drawn() - drawn0, "draw_calls_median": pick.call(_sorted(draw_calls), 0.5), "gpu_ms_min": gs[0], "gpu_ms_max": gs[gs.size() - 1],
		"cam_blocked": cam_blocked, "hero_blocked": hero_blocked, "cam_jolt_max_m": _sorted(jolts)[-1], "frames_over_16.67ms": slow, "slow_frames": _slowest(),
	}
	var s := JSON.stringify(r, "  ")
	print("[bench] ", s)
	if args.has("out"):
		var fa := FileAccess.open(args["out"], FileAccess.WRITE)
		fa.store_string(s)
	get_tree().quit()


func _unhandled_input(ev: InputEvent) -> void:
	if ev is InputEventKey or ev is InputEventMouseMotion:
		last_pad = -1
	elif ev is InputEventJoypadButton or (ev is InputEventJoypadMotion and absf(ev.axis_value) > 0.4):
		if last_pad != ev.device:
			hud_left = 8.0
		last_pad = ev.device
	if not ev.is_pressed() or ev.is_echo() or not ready_world:
		return
	if ev is InputEventJoypadButton:
		match ev.button_index:
			JOY_BUTTON_Y: _toggle_tour()
			# with the arcane sight open the same button casts; at sea it belongs to the ship
			JOY_BUTTON_X:
				if online and (arcane or online.casting() == 1):
					_summon()
				else:
					wizard.interact()
			JOY_BUTTON_A: wizard.anchor()
			JOY_BUTTON_RIGHT_SHOULDER: wizard.aim()
			JOY_BUTTON_DPAD_LEFT: engine.set_time_of_day(posmod(engine.time_of_day() - 1, 5), false)
			JOY_BUTTON_DPAD_RIGHT: engine.set_time_of_day(posmod(engine.time_of_day() + 1, 5), false)
			JOY_BUTTON_LEFT_STICK when online: arcane = not arcane
			JOY_BUTTON_BACK:
				if phone: hud_left = 0.0 if hud_left > 0.0 else 30.0
				else: show_hud = not show_hud
			JOY_BUTTON_START: _toggle_fullscreen()
	elif ev is InputEventMouseButton:
		if online and online.casting() == 1 and ev.button_index in [MOUSE_BUTTON_LEFT, MOUSE_BUTTON_RIGHT]:
			if ev.button_index == MOUSE_BUTTON_LEFT:
				_summon()
			else:
				online.stop()
	elif ev is InputEventKey:
		match ev.physical_keycode:
			KEY_1, KEY_2, KEY_3, KEY_4, KEY_5: engine.set_time_of_day(ev.physical_keycode - KEY_1, false)
			KEY_T: _toggle_tour()
			KEY_F: wizard.interact()
			KEY_SPACE: wizard.anchor()
			KEY_E: wizard.aim()
			KEY_H: show_hud = not show_hud
			KEY_P:
				painted = not painted
				if compat:
					_paint_on(painted)
				else:
					paint.enabled = painted
					# the paint pass smooths edges itself
					get_viewport().screen_space_aa = Viewport.SCREEN_SPACE_AA_DISABLED if painted else Viewport.SCREEN_SPACE_AA_SMAA
			KEY_F11: _toggle_fullscreen()
			KEY_R when online: arcane = not arcane
			KEY_I when online: _summon()
			KEY_V when online: _visit(DisplayServer.clipboard_get())
			KEY_L when online: _leave_world()
			KEY_ESCAPE:
				if online and online.casting() > 0:
					online.stop()
				else:
					Input.mouse_mode = Input.MOUSE_MODE_VISIBLE


func _toggle_tour() -> void:
	if wizard.touring:
		wizard.touring = false
	else:
		wizard.start_tour(wizard.tour_index())


func _toggle_fullscreen() -> void:
	var full := DisplayServer.window_get_mode() == DisplayServer.WINDOW_MODE_FULLSCREEN
	DisplayServer.window_set_mode(DisplayServer.WINDOW_MODE_WINDOWED if full else DisplayServer.WINDOW_MODE_FULLSCREEN)


func _help() -> String:
	if phone and last_pad < 0:
		if wizard.aboard(): return ship.report()
		return "arraste na tela para assumir o controle" if wizard.touring else "polegar esquerdo anda, direito olha, dois dedos aproximam"
	if wizard.aboard():
		var line := wizard.ship_help(last_pad >= 0)
		return ship.report() + "\n" + line
	if wizard.touring:
		return "passeio automático: mova-se ou mexa na câmera para assumir o controle"
	if last_pad >= 0:
		return "%s\nanalógico esquerdo anda  direito câmera  RT monta na vassoura e acelera  A/B subir/descer  direcional: zoom e hora do dia  Y passeio  L3 visão arcana  X com ela aberta: invocar  Select esconder" % Input.get_joy_name(last_pad)
	# in a browser Ctrl+W closes the tab, so Q is the key to show there
	var down := "Q" if web else "Ctrl"
	var click := "clique para usar o mouse   " if web and Input.mouse_mode != Input.MOUSE_MODE_CAPTURED else ""
	return click + "WASD andar  Shift montar na vassoura e voar  Espaço/" + down + " subir/descer  mouse ou setas: câmera  Z/X ou roda: zoom  1-5 hora do dia  T passeio  H esconder  F11 tela cheia  Esc soltar mouse" + _help_online()


func _help_online() -> String:
	if not online:
		return ""
	if online.casting() == 1:
		return "\nI ou clique desenha o círculo  Esc desiste"
	if online.casting() == 2:
		return "\nCírculo aberto: longe dele o convite perde o valor  I desfaz"
	if not online.active():
		return "\nR visão arcana  I invocar um aliado  V entrar com o convite copiado"
	var line: Vector2 = online.line()
	var way := "" if online.others() == 0 else "   %d ms %s" % [line.x, "direto" if line.y > 0.5 else "pelo intermediário"]
	return "\nR visão arcana   %d %s aqui%s   %sL %s" % [online.others(), "visitante" if online.others() == 1 else "visitantes", way, "" if online.visiting() else "I invocar um aliado  ", "voltar ao próprio mundo" if online.visiting() else "fechar o mundo"]
