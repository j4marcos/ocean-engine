extends Node
## Diagnosis on a real phone: takes the picture apart piece by piece and says what each piece costs.
## Only packed in the preset "Android medidor" (a separate app beside the game); every other preset leaves this file out.
## On the PC: celular medidor[=auto] [lugares=cidade_perto,prado] [escala=1.8, as on a phone]; auto measures everything,
## prints the report and quits; fotos pictures every switch into pasta=DIR; dedo tries the panel with a finger.

const PLACES := {"cidade_perto": "Cidade", "floresta_musgo": "Floresta", "cidade_ponte": "Ponte e mar", "prado": "Campo"}
const SIZES: Array[float] = [1.0, 0.75, 0.5, 0.42, 0.25, 0.1]
const SHARES: Array[int] = [1, 2, 4, 10]
const REACH: Array[float] = [45000.0, 1000.0, 400.0, 150.0]
## Shaders by what they paint, and the plain colour that replaces them where the corners carry none.
const PAINTS := {
	"objetos": {"prop": "", "sail": ""},
	"folhas": {"leaf": "", "flora": "", "impostor": "vec3(0.10, 0.22, 0.06)", "grass": "vec3(0.30, 0.45, 0.12)"},
	"chao": {"terrain": "vec3(0.32, 0.46, 0.14)", "cap": "vec3(0.45, 0.40, 0.30)"},
	"agua": {"water": "vec3(0.04, 0.18, 0.45)", "waterfall": "vec3(0.4, 0.7, 0.9)", "canal": "vec3(0.10, 0.35, 0.55)"},
	"ceu": {"sky": "vec3(0.15, 0.45, 0.85)", "cloud": "vec3(0.85, 0.86, 0.84)"},
}
## Scenery by the names engine.rs gives; what is left falls to its shader, and then to "resto".
const PIECES := {
	"arvores": ["trees", "cards", "crowns", "boles", "thin"],
	"casas": ["houses", "dots", "homes", "rooms", "skyline", "castle", "works", "bases", "props"],
	"plantas": ["under", "lilies"],
	"agua": ["water", "open_sea", "canais"],
	"ceu": ["SkyDome", "clouds"],
	"chao": ["terrain"],
}
const BY_SHADER := {"grass": "plantas", "flora": "plantas", "water": "agua", "waterfall": "agua", "canal": "agua", "cloud": "ceu", "sky": "ceu", "leaf": "arvores", "impostor": "arvores"}

## Every switch: name -> label. On means: taken away.
const CUTS := {
	"filtro": "Sem filtro de pintura",
	"cor_objetos": "Casas: cor única, sem luz",
	"cor_folhas": "Folhas: cor única, sem luz",
	"cor_chao": "Chão: cor única, sem luz",
	"cor_agua": "Água: cor única, sem luz",
	"cor_ceu": "Céu: cor única, sem luz",
	"tira_arvores": "Sem árvores",
	"tira_casas": "Sem construções",
	"tira_plantas": "Sem grama e plantas",
	"tira_agua": "Sem água",
	"tira_ceu": "Sem céu e nuvens",
	"tira_chao": "Sem chão",
	"tira_resto": "Sem luzes e enfeites",
	"tira_mago": "Sem mago e navio",
	"tudo": "Sem nada na tela",
	"mundo": "Cálculos do mundo parados",
}
## Taken away one on top of the other, from what shows least to nothing left.
const LADDER := ["filtro", "cor_agua", "cor_ceu", "cor_chao", "cor_folhas", "cor_objetos", "tri2", "tri4", "tira_plantas", "tira_resto", "tira_arvores", "tira_casas", "tira_agua", "tira_ceu", "tira_chao", "tudo", "mundo"]

var g: Node
var off := {}
var size_at := 3
var share_at := 0
var reach_at := 0
var place_at := 0
var busy := false
var stop := false
var report := ""

var nodes := {}  # piece -> [[node, layers]]
var mats: Array = []  # [material, own shader, group, name]
var plain := {}  # shader id + way -> shader
var meshes := {}  # mesh -> {share: mesh}

var panel: PanelContainer
var tab: Button
var numbers: Label
var body: Control
var picks := {}  # cut -> CheckButton
var steps := {}  # name -> Button
var sheet: Control
var sheet_text: Label
var stamps: PackedInt64Array = []
var shown_at := 0.0


func _ready() -> void:
	Engine.max_fps = 0
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	DisplayServer.screen_set_keep_on(true)
	g.show_hud = false
	if g.args.has("escala"): get_window().content_scale_factor = float(g.args["escala"])
	_collect()
	_build()
	g.wizard.touring = false
	g._go(PLACES.keys()[0])
	if g.args["medidor"] == "auto": _auto()
	elif g.args["medidor"] == "so": _few()
	elif g.args["medidor"] == "fotos": _pictures()
	elif g.args["medidor"] == "dedo": _finger()


# ---- what there is to take away

func _collect() -> void:
	var names := {}
	for group: String in PAINTS:
		for n: String in PAINTS[group]:
			names[(load("res://shaders/%s.gdshader" % n) as Shader).code] = [group, n]
	var seen := {}
	for root: Node in [g.engine, g.ship, g.wizard]:
		for n: Node in root.find_children("*", "GeometryInstance3D", true, false):
			if root != g.engine:
				_file("mago", n)
				continue
			var mesh: Mesh = n.mesh if n is MeshInstance3D else (n.multimesh.mesh if n is MultiMeshInstance3D and n.multimesh else null)
			if not mesh: continue
			var kind := ""
			for k in mesh.get_surface_count():
				var mat: Material = n.material_override if n.material_override else mesh.surface_get_material(k)
				for coat: Material in [mat] + Array(g.engine.coats(n)):
					if not (coat is ShaderMaterial and coat.shader): continue
					var what: Array = names.get(coat.shader.code.replace("#define FAR\n", "").replace("#define DISTANT\n", "").replace("#define MOSSY\n", "").replace("#define FADES\n", "").replace("#define HOLES\n", "").replace("#define CUTS\n", ""), ["", ""])
					if kind == "": kind = what[1]
					if seen.has(coat): continue
					seen[coat] = true
					mats.append([coat, coat.shader, what[0], what[1]])
			var name_ := String(n.name).rstrip("0123456789")
			var piece := ""
			for p: String in PIECES:
				if name_ in PIECES[p]: piece = p
			_file(piece if piece != "" else BY_SHADER.get(kind, "resto"), n)


func _file(piece: String, n: GeometryInstance3D) -> void:
	# shapes that only throw shadows go with the shadows
	if n.cast_shadow == GeometryInstance3D.SHADOW_CASTING_SETTING_SHADOWS_ONLY: return
	if not nodes.has(piece): nodes[piece] = []
	nodes[piece].append([n, n.layers])


func _cut(what: String, on: bool) -> void:
	if on: off[what] = true
	else: off.erase(what)
	match what:
		"sombra": g.engine.set_part("shadow", not on)
		"filtro": g._paint_on(not on)
		"mundo": g.engine.set_process(not on)
		_:
			if what == "luz" or what.begins_with("cor_"): _paint()
			else: _hide()


## Layers, not visible: the engine shows and hides its pieces by itself all the time.
func _hide() -> void:
	for p: String in nodes:
		var gone: bool = off.has("tira_" + p) or off.has("tudo")
		for n: Array in nodes[p]:
			if is_instance_valid(n[0]): n[0].layers = 0 if gone else n[1]


func _paint() -> void:
	for m: Array in mats:
		m[0].shader = _plain(m[1], m[3], "cor") if off.has("cor_" + m[2]) else (_plain(m[1], m[3], "luz") if off.has("luz") else m[1])


## cor: one colour for each face with a hint of light, nothing else per pixel. luz: the twin of engine.rs that lights itself.
func _plain(s: Shader, n: String, way: String) -> Shader:
	var key := "%d %s" % [s.get_instance_id(), way]
	if plain.has(key): return plain[key]
	var code := s.code
	if way == "luz":
		if code.contains("#define FAR\n") or not (code.contains("#ifdef FAR") or code.contains("terrain.gdshaderinc")):
			plain[key] = s
			return s
		code = code.replace("#define PHONE\n", "#define PHONE\n#define FAR\n#define MOSSY\n#define FADES\n#define HOLES\n")
	else:
		var inc := "#include \"res://shaders/terrain.gdshaderinc\""
		if code.contains(inc): code = code.replace(inc, (load("res://shaders/terrain.gdshaderinc") as ShaderInclude).code)
		for f: String in ["void fragment()", "void light()"]:
			while code.contains(f): code = _without(code, f)
		code = code.replace("ambient_light_disabled, specular_disabled", "unshaded")
		var c := ""
		for group: String in PAINTS: c = PAINTS[group].get(n, c)
		code += "\nvoid fragment() { ALBEDO = %s; }\n" % (c if c != "" else "COLOR.rgb * (0.55 + 0.45 * clamp(dot(normalize((INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz), vec3(0.48, 0.72, 0.5)), 0.0, 1.0))")
	var t := Shader.new()
	t.code = code
	plain[key] = t
	return t


func _without(code: String, f: String) -> String:
	var a := code.find(f)
	var i := code.find("{", a)
	var deep := 0
	while i < code.length():
		var c := code[i]
		if c == "{": deep += 1
		elif c == "}":
			deep -= 1
			if deep == 0: break
		i += 1
	return code.left(a) + code.substr(i + 1)


## Leaves one in `k` of the triangles of every mesh, in small bunches, so the thing stays where it is but full of holes.
func _thin(k: int) -> void:
	for p: String in nodes:
		if p == "mago": continue
		for e: Array in nodes[p]:
			var n: GeometryInstance3D = e[0]
			if not is_instance_valid(n): continue
			var holder: Object = n if n is MeshInstance3D else n.multimesh
			if not holder.has_meta("whole"): holder.set_meta("whole", holder.mesh)
			holder.mesh = _holed(holder.get_meta("whole"), k)


func _holed(m: Mesh, k: int) -> Mesh:
	if k == 1 or not m is ArrayMesh: return m
	if not meshes.has(m): meshes[m] = {}
	if meshes[m].has(k): return meshes[m][k]
	var t := ArrayMesh.new()
	for i in m.get_surface_count():
		var d := RenderingServer.mesh_get_surface(m.get_rid(), i)
		var step := 2 if d["vertex_count"] <= 65536 else 4
		var all: PackedByteArray = d.get("index_data", PackedByteArray())
		if all.is_empty(): continue
		var bunch := 3 * step * 4
		var some := PackedByteArray()
		var at := 0
		while at < all.size():
			some.append_array(all.slice(at, mini(at + bunch, all.size())))
			at += bunch * k
		d["index_data"] = some
		d["index_count"] = some.size() / step
		d.erase("lods")
		RenderingServer.mesh_add_surface(t.get_rid(), d)
		if m.surface_get_material(i): RenderingServer.mesh_surface_set_material(t.get_rid(), i, m.surface_get_material(i).get_rid())
	t.custom_aabb = m.get_aabb()
	meshes[m][k] = t
	return t


func _all_back() -> void:
	for c: String in off.keys(): _cut(c, false)
	if share_at != 0: _set_share(0)
	if reach_at != 0: _set_reach(0)


func _set_size(k: int) -> void:
	size_at = k
	g._resize(SIZES[k])


func _set_share(k: int) -> void:
	share_at = k
	_thin(SHARES[k])


func _set_reach(k: int) -> void:
	reach_at = k
	g.cam.far = REACH[k]


# ---- measuring

## What engine.rs works out for every picture.
func _world_ms() -> float:
	var t: Vector3 = g.engine.stage_ms
	return 0.0 if off.has("mundo") else t.x + t.y + t.z


## Milliseconds of a whole picture, of the engine's own sums and of handing it to the graphics chip.
func _measure(rest := 0.7, span := 1.6) -> Dictionary:
	await get_tree().create_timer(rest).timeout
	var ms := PackedFloat32Array()
	var cpu := 0.0
	var game := 0.0
	var last := Time.get_ticks_usec()
	var start := last
	while Time.get_ticks_usec() - start < span * 1e6 or ms.size() < 8:
		await get_tree().process_frame
		var now := Time.get_ticks_usec()
		ms.append((now - last) / 1000.0)
		last = now
		cpu += RenderingServer.viewport_get_measured_render_time_cpu(g._screen().get_viewport_rid()) + RenderingServer.get_frame_setup_time_cpu()
		game += _world_ms()
	var order := ms.duplicate()
	order.sort()
	# a hitch is not the cost of the picture
	var sum := 0.0
	var n := 0
	for v in ms:
		if v < order[order.size() / 2] * 3.0 + 4.0:
			sum += v
			n += 1
	return {"ms": sum / n, "cpu": cpu / ms.size(), "game": game / ms.size(),
		"tri": RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000,
		"calls": RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME)}


func _do(what: String, on: bool) -> void:
	match what:
		"tri2": _set_share(1 if on else 0)
		"tri4": _set_share(2 if on else 0)
		"longe400": _set_reach(2 if on else 0)
		"longe1000": _set_reach(1 if on else 0)
		"res100": _set_size(0 if on else 3)
		"res10": _set_size(5 if on else 3)
		_: _cut(what, on)


func _label(what: String) -> String:
	return {"tri2": "Metade dos polígonos", "tri4": "1/4 dos polígonos", "longe400": "Ver só até 400 m", "longe1000": "Ver só até 1000 m", "res100": "Resolução 100%", "res10": "Resolução 10%"}.get(what, CUTS.get(what, what))


## The least a picture can take to show: a phone never shows more of them than its screen changes.
func _beat() -> float: return 1000.0 / maxf(DisplayServer.screen_get_refresh_rate(), 30.0)


## True when the picture was ready early and the time left went by waiting for the screen.
func _idle(ms: float) -> bool: return OS.has_feature("android") and ms < _beat() * 1.05


func _line(name_: String, m: Dictionary, base: float) -> String:
	return "%-28s %5.1f ms  %3d fps  %s" % [name_, m.ms, roundi(1000.0 / m.ms), "ganhou %.1f ms (%d%%)" % [base - m.ms, roundi((base - m.ms) / base * 100.0)] if base > 0.0 else ""] + (" (pronto, esperando a tela)" if _idle(m.ms) else "")


func _auto() -> void:
	if busy: return
	busy = true
	stop = false
	_all_back()
	_set_size(3)
	body.visible = false
	var px := DisplayServer.window_get_size()
	report = "MEDIDOR 3\n%s | %s | tela %dx%d a %d Hz\nresolução base 42%%\nA tela só troca de imagem a cada %.1f ms: quem chega nesse tempo já está pronto e só espera por ela.\n" % [OS.get_model_name(), RenderingServer.get_video_adapter_name(), px.x, px.y, roundi(DisplayServer.screen_get_refresh_rate()), _beat()]
	var singles: Array = ["res10", "res100", "tri2", "tri4", "longe1000", "longe400"] + CUTS.keys()
	var places: Array = g.args.get("lugares", "cidade_perto,floresta_musgo,cidade_ponte").split(",")
	# every rival shader and mesh is built before anything is timed
	_say("Preparando...")
	g._go(places[0])
	await get_tree().process_frame
	for what: String in singles:
		_do(what, true)
		for i in 4: await get_tree().process_frame
		_do(what, false)
	var total := places.size() * (singles.size() + LADDER.size())
	var done := 0
	for v: String in places:
		g._go(v)
		await _measure(2.0, 1.0)
		var base := await _measure()
		report += "\n== %s ==\n%s\n  mundo %.1f ms, envio %.1f ms, %d mil triângulos, %d ordens\n" % [PLACES.get(v, v), _line("Tudo ligado", base, 0.0), base.game, base.cpu, base.tri, base.calls]
		var now: float = base.ms
		var rows := []
		for i in singles.size():
			if stop: break
			# a phone slows down as it warms up: the whole picture is timed again now and then
			if i % 4 == 3: now = (await _measure()).ms
			done += 1
			_say("%s: %s\n%d de %d" % [PLACES.get(v, v), _label(singles[i]), done, total])
			_do(singles[i], true)
			var m := await _measure()
			_do(singles[i], false)
			rows.append([now - m.ms, _line(_label(singles[i]), m, now)])
		rows.sort_custom(func(a: Array, b: Array) -> bool: return a[0] > b[0])
		report += "-- tirando uma coisa de cada vez --\n"
		for r: Array in rows: report += r[1] + "\n"
		report += "-- tirando uma por cima da outra --\n"
		now = (await _measure()).ms
		for what: String in LADDER:
			if stop: break
			done += 1
			_say("%s, somando: %s\n%d de %d" % [PLACES.get(v, v), _label(what), done, total])
			_do(what, true)
			var m := await _measure()
			report += "%s  %d mil tri, %d ordens, mundo %.1f\n" % [_line(_label(what), m, 0.0), m.tri, m.calls, m.game]
		_all_back()
		if stop: break
	if stop: report += "\n(interrompido)\n"
	busy = false
	_sync()
	var f := FileAccess.open("user://medidas.txt", FileAccess.WRITE)
	if f: f.store_string(report)
	DisplayServer.clipboard_set(report)
	print(report)
	if g.args["medidor"] == "auto": get_tree().quit()
	sheet_text.text = report
	sheet.visible = true


## For the PC: only some switches (so=a,b+c; + adds one to another) at one size, by the lowest reading of the graphics chip.
func _few() -> void:
	_set_size(SIZES.find(float(g.args.get("base", "1.0"))))
	for v: String in g.args.get("lugares", "cidade_perto,floresta_musgo,cidade_ponte").split(","):
		g._go(v)
		await get_tree().create_timer(1.5).timeout
		var line := "[so] %s" % v
		for what: String in ["", "sombra"] + Array(g.args["so"].split(",", false)):
			var all := ["sombra"] + Array(what.split("+", false)) if what not in ["", "sombra"] else Array(what.split("+", false))
			for w: String in all: _do(w, true)
			await g._least(12)
			line += "  %s %.1f" % [what if what != "" else "tudo", await g._least(int(g.args.get("n", "24")))]
			for w: String in all: _do(w, false)
		print(line)
	get_tree().quit()


func _save(what: String) -> void:
	get_viewport().get_texture().get_image().save_png("%s/%s.png" % [g.args["pasta"], what])


func _tap(p: Vector2) -> void:
	for down: bool in [true, false]:
		var e := InputEventScreenTouch.new()
		e.index = 0
		e.pressed = down
		e.position = get_viewport().get_screen_transform() * p
		Input.parse_input_event(e)
		for i in 4: await get_tree().process_frame


func _finger() -> void:
	var ok := func(what: String, good: bool) -> void: print("[medidor] %s: %s" % [what, "certo" if good else "ERRADO"])
	for i in 20: await get_tree().process_frame
	_save("painel")
	var s: CheckButton = picks["filtro"]
	await _tap(s.get_global_rect().get_center())
	ok.call("o dedo liga uma chave", off.has("filtro"))
	ok.call("e nao vira a camera", g.toque._fingers.is_empty())
	await _tap(steps.res.get_global_rect().get_center())
	ok.call("o dedo muda a resolucao", size_at == 4)
	await _tap(steps.volta.get_global_rect().get_center())
	ok.call("religar tudo", off.is_empty())
	await _tap(tab.get_global_rect().get_center())
	ok.call("o painel fecha", not body.visible)
	for i in 10: await get_tree().process_frame
	_save("fechado")
	report = "MEDIDOR\n" + "\n".join(range(60).map(func(i: int) -> String: return _line("Linha %d" % i, {"ms": 30.0 + i}, 40.0)))
	sheet_text.text = report
	sheet.visible = true
	for i in 10: await get_tree().process_frame
	_save("folha")
	get_tree().quit()


## For the PC: one picture of every switch.
func _pictures() -> void:
	g.fade = 0.0
	for v: String in g.args.get("lugares", "cidade_perto").split(","):
		g._go(v)
		for what: String in ["inteiro", "tri2", "tri4", "longe400"] + CUTS.keys():
			if what != "inteiro": _do(what, true)
			_sync()
			for i in 25: await get_tree().process_frame
			_save("%s_%s" % [v, what])
			if what != "inteiro": _do(what, false)
	get_tree().quit()


# ---- the panel

func _build() -> void:
	var layer := CanvasLayer.new()
	layer.layer = 20
	add_child(layer)
	panel = PanelContainer.new()
	var box := StyleBoxFlat.new()
	box.bg_color = Color(0.02, 0.07, 0.16, 0.82)
	box.set_corner_radius_all(10)
	box.set_content_margin_all(10)
	panel.add_theme_stylebox_override("panel", box)
	panel.position = g.toque._frame().position if g.phone else Vector2(18, 18)
	panel.custom_minimum_size.x = 500
	layer.add_child(panel)
	var col := VBoxContainer.new()
	panel.add_child(col)
	numbers = Label.new()
	numbers.add_theme_font_size_override("font_size", 17)
	col.add_child(numbers)
	tab = _button("Abrir ou fechar as chaves", func() -> void:
		if busy: stop = true
		else: body.visible = not body.visible)
	col.add_child(tab)
	body = VBoxContainer.new()
	col.add_child(body)
	var grid := GridContainer.new()
	grid.columns = 3
	body.add_child(grid)
	for b: Array in [
		["medir", "MEDIR TUDO", _auto],
		["volta", "Religar tudo", _all_back],
		["lugar", "", func() -> void:
			place_at = (place_at + 1) % PLACES.size()
			g._go(PLACES.keys()[place_at])],
		["res", "", func() -> void: _set_size((size_at + 1) % SIZES.size())],
		["tri", "", func() -> void: _set_share((share_at + 1) % SHARES.size())],
		["longe", "", func() -> void: _set_reach((reach_at + 1) % REACH.size())],
	]:
		steps[b[0]] = _button(b[1], func() -> void:
			b[2].call()
			_sync())
		grid.add_child(steps[b[0]])
	var roll := ScrollContainer.new()
	roll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	roll.custom_minimum_size.y = maxf(get_viewport().get_visible_rect().size.y - 300.0, 150.0)
	body.add_child(roll)
	var list := VBoxContainer.new()
	list.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	roll.add_child(list)
	for c: String in CUTS:
		var s := CheckButton.new()
		s.text = CUTS[c]
		s.focus_mode = Control.FOCUS_NONE
		s.mouse_filter = Control.MOUSE_FILTER_PASS
		s.custom_minimum_size.y = 46
		s.add_theme_font_size_override("font_size", 18)
		s.toggled.connect(func(on: bool) -> void: _cut(c, on))
		picks[c] = s
		list.add_child(s)
	# the report, over everything
	sheet = PanelContainer.new()
	var thick := box.duplicate()
	thick.bg_color.a = 0.95
	sheet.add_theme_stylebox_override("panel", thick)
	sheet.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT, Control.PRESET_MODE_MINSIZE, 20)
	sheet.visible = false
	layer.add_child(sheet)
	var v := VBoxContainer.new()
	sheet.add_child(v)
	var bar := HBoxContainer.new()
	v.add_child(bar)
	bar.add_child(_button("ENVIAR RESULTADO", func() -> void: Celular.share(report, "Enviar as medidas")))
	bar.add_child(_button("Copiar", func() -> void: DisplayServer.clipboard_set(report)))
	bar.add_child(_button("Fechar", func() -> void:
		sheet.visible = false
		body.visible = true))
	var far := ScrollContainer.new()
	far.size_flags_vertical = Control.SIZE_EXPAND_FILL
	v.add_child(far)
	sheet_text = Label.new()
	sheet_text.mouse_filter = Control.MOUSE_FILTER_PASS
	sheet_text.add_theme_font_size_override("font_size", 16)
	var mono := SystemFont.new()
	mono.font_names = ["monospace"]
	sheet_text.add_theme_font_override("font", mono)
	far.add_child(sheet_text)
	_sync()


func _button(text: String, act: Callable) -> Button:
	var b := Button.new()
	b.text = text
	b.focus_mode = Control.FOCUS_NONE
	b.custom_minimum_size = Vector2(156, 46)
	b.add_theme_font_size_override("font_size", 16)
	b.pressed.connect(act)
	return b


## The buttons say what is so now.
func _sync() -> void:
	for c: String in picks: picks[c].set_pressed_no_signal(off.has(c))
	steps.lugar.text = "Lugar: %s" % PLACES.values()[place_at]
	steps.res.text = "Resolução: %d%%" % roundi(SIZES[size_at] * 100.0)
	steps.tri.text = "Polígonos: %s" % ["todos", "1/2", "1/4", "1/10"][share_at]
	steps.longe.text = "Distância: %s" % ["toda", "1000 m", "400 m", "150 m"][reach_at]


func _say(text: String) -> void:
	numbers.text = "MEDINDO, não toque na tela\n" + text
	tab.text = "Parar"


func _process(_dt: float) -> void:
	# thumbs on the panel do not steer
	if g.toque:
		g.toque.keep_out = get_viewport().get_visible_rect() if busy or sheet.visible else panel.get_global_rect()
	if busy: return
	tab.text = "Fechar as chaves" if body.visible else "Abrir as chaves"
	var now := Time.get_ticks_usec()
	stamps.append(now)
	while stamps.size() > 2 and now - stamps[0] > 1000000: stamps.remove_at(0)
	if now / 1e6 - shown_at < 0.25 or stamps.size() < 2: return
	shown_at = now / 1e6
	var ms := (now - stamps[0]) / 1000.0 / (stamps.size() - 1)
	numbers.text = "%d FPS    %.1f ms por quadro    mundo %.1f    envio %.1f\n%d mil triângulos    %d ordens%s" % [roundi(1000.0 / ms), ms,
		_world_ms(),
		RenderingServer.viewport_get_measured_render_time_cpu(g._screen().get_viewport_rid()) + RenderingServer.get_frame_setup_time_cpu(),
		RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000,
		RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME),
		"    (pronto, esperando a tela)" if _idle(ms) else ""]
	panel.size = Vector2.ZERO
