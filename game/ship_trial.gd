extends Node
## Studies and test pilots of the ship, only created by main.gd for navio=NAME:
## conves (stand on deck), leme (at the wheel, sailing by herself; roda=-1..1), fotos (review views; prefixo= pasta= only=1,2),
## manobras (yards and rudder for each wind and in the middle of a turn),
## estados (pictures of turning, half sails, anchor, distance versions), provas (every trial, or only=teclas,andar,voar,mergulho,batidas,rumos,piloto,luzes,troca). Run the last two with --disable-vsync --fixed-fps 30 or 60.
## custo (what she adds to a frame, whole and part by part; without --fixed-fps).
## at=x,z,degrees moors her somewhere else first.

var g: Node
var ship: Ship
var wizard: WizardFlight
var engine: OceanEngine
var args: Dictionary


func _ready() -> void:
	ship = g.ship
	wizard = g.wizard
	engine = g.engine
	args = g.args
	if args.has("at"):
		var a: PackedStringArray = args["at"].split(",")
		ship.moor(float(a[0]), float(a[1]), deg_to_rad(float(a[2])))
	match args["navio"]:
		"fotos": _fotos(FOTOS)
		"estados": _fotos(ESTADOS)
		"manobras": _fotos(MANOBRAS)
		"provas": _trials()
		"custo": _cost()
		"leme":
			_take_wheel()
			ship.set_course(1.0, float(args.get("roda", "0")), false)
		_: wizard.board()


func _take_wheel() -> void:
	wizard.stand_on_deck(Vector3(0, 4.75, 9.85), 0.0)
	if not wizard.at_helm():
		wizard.interact()


## The twelve review views of the ship. Places are right, up, ahead of her in metres; "deck" ones move with the deck.
const FOTOS := [
	{"tod": 0, "yaw": 0, "speed": 11, "eye": [60, 9, 0], "look": [0, 11, 0], "fov": 42},
	{"tod": 1, "yaw": 20, "speed": 9, "eye": [19, 9, -44], "look": [0, 8, -4], "fov": 50},
	{"tod": 0, "yaw": 117, "speed": 14, "eye": [-20, 6, 42], "look": [0, 8, 4], "fov": 50},
	{"tod": 1, "yaw": 60, "speed": 11, "deck": true, "eye": [1.95, 7.05, -12.15], "look": [0.75, 6.1, 0], "fov": 62},
	{"tod": 0, "yaw": 20, "speed": 11, "deck": true, "eye": [1.7, 5.7, 13.2], "look": [0, 4.4, -6], "fov": 70},
	{"tod": 0, "yaw": 20, "speed": 6, "deck": true, "eye": [0.25, 3.85, -7.5], "look": [-0.1, 3.2, -14], "fov": 75, "hero": Vector3(1.5, 2.2, 8.2)},
	{"tod": 2, "yaw": 0, "speed": 11, "eye": [60, 7, 0], "look": [0, 11, 0], "fov": 42},
	{"tod": 3, "yaw": 20, "speed": 0, "eye": [10, 6, -55], "look": [0, 8, 0], "fov": 50},
	{"tod": 0, "yaw": 0, "speed": 14, "eye": [260, 35, 150], "look": [0, 12, 0], "fov": 30},
	{"tod": 0, "yaw": 20, "speed": 14, "eye": [14, 42, -72], "look": [0, 2, -8], "fov": 55},
	{"tod": 0, "yaw": 117, "speed": 9, "eye": [130, 12, 75], "look": [0, 11, 0], "fov": 22, "furl": true},
	{"tod": 0, "yaw": 117, "speed": 9, "eye": [-8.5, 6.6, 30], "look": [0, 5.8, 20.6], "fov": 42},
]

## Working states (navio=estados): turning, half sails, sails shaking into the wind, anchor going down, and the doorway on both sides of the cabin's range.
const ESTADOS := [
	{"tod": 0, "yaw": 40, "speed": 12, "helm": 1.0, "time": 5.0, "eye": [30, 14, -30], "look": [0, 9, 0], "fov": 50},
	{"tod": 0, "yaw": 40, "speed": 12, "helm": -1.0, "time": 7.0, "eye": [-30, 14, 30], "look": [0, 9, 0], "fov": 50},
	{"tod": 0, "yaw": 117, "speed": 6, "sails": 0.5, "eye": [-34, 10, 20], "look": [0, 9, 0], "fov": 50},
	{"tod": 1, "yaw": -110, "speed": 4, "eye": [30, 12, 22], "look": [0, 10, 0], "fov": 50},
	{"tod": 0, "yaw": 117, "speed": 0.01, "sails": 0.0, "anchor": true, "time": 1.1, "eye": [-14, 5, 24], "look": [-3, 2, 13], "fov": 45},
	{"tod": 0, "yaw": 117, "speed": 0, "eye": [-14, 5, 24], "look": [-3, 2, 13], "fov": 45},
	{"tod": 0, "yaw": 117, "speed": 0, "eye": [8, 10, 36], "look": [0, 3.2, -7], "fov": 9},
	{"tod": 0, "yaw": 117, "speed": 0, "eye": [10, 13, 46], "look": [0, 3.2, -7], "fov": 8.2},
	{"tod": 3, "yaw": 117, "speed": 0, "eye": [8, 10, 36], "look": [0, 3.2, -7], "fov": 9},
	{"tod": 3, "yaw": 117, "speed": 0, "eye": [10, 13, 46], "look": [0, 3.2, -7], "fov": 8.2},
	{"tod": 3, "yaw": 20, "speed": 0, "eye": [3, 5, -43], "look": [0, 5, -15], "fov": 22},
	{"tod": 3, "yaw": 20, "speed": 0, "eye": [3, 5, -48], "look": [0, 5, -15], "fov": 18.7},
	{"tod": 0, "yaw": 117, "speed": 9, "eye": [-72.5, 12, 85.5], "look": [0, 11, 0], "fov": 24.8},
	{"tod": 0, "yaw": 117, "speed": 9, "eye": [-79, 12, 93], "look": [0, 11, 0], "fov": 22.8},
	{"tod": 0, "yaw": 0, "speed": 11, "eye": [112, 12, 0], "look": [0, 11, 0], "fov": 21.6},
	{"tod": 0, "yaw": 0, "speed": 11, "eye": [125, 12, 0], "look": [0, 11, 0], "fov": 19.3},
]

## Yards and rudder (navio=manobras): wind from astern, on each side, close to the wind, then turning. The wind of a pose blows to 71 degrees.
const MANOBRAS := [
	{"tod": 0, "yaw": 71, "speed": 12, "eye": [16, 46, -46], "look": [0, 9, 0], "fov": 40},
	{"tod": 0, "yaw": -19, "speed": 12, "eye": [16, 46, -46], "look": [0, 9, 0], "fov": 40},
	{"tod": 0, "yaw": 161, "speed": 12, "eye": [16, 46, -46], "look": [0, 9, 0], "fov": 40},
	{"tod": 0, "yaw": -44, "speed": 11, "eye": [16, 46, -46], "look": [0, 9, 0], "fov": 40},
	{"tod": 0, "yaw": -44, "speed": 11, "order": -175, "time": 9.0, "eye": [16, 46, -46], "look": [0, 9, 0], "fov": 40},
	{"tod": 0, "yaw": -44, "speed": 11, "order": -175, "time": 15.0, "eye": [16, 46, -46], "look": [0, 9, 0], "fov": 40},
	{"tod": 0, "yaw": 71, "speed": 12, "order": 0, "time": 4.0, "eye": [-10, 8, -42], "look": [0, 5, -8], "fov": 45},
	{"tod": 0, "yaw": 71, "speed": 12, "order": 0, "time": 4.0, "deck": true, "eye": [1.7, 7.0, -13.6], "look": [0, 5.2, -6], "fov": 70},
]

func _fotos(list: Array) -> void:
	g.show_hud = false
	args["scale"] = "1"
	get_viewport().scaling_3d_scale = 1.0
	var dir: String = args.get("pasta", "res://../videos/navio")
	DirAccess.make_dir_recursive_absolute(dir)
	var only: PackedStringArray = args.get("only", "").split(",", false)
	for k in list.size():
		if only.size() > 0 and not only.has(str(k + 1)):
			continue
		var f: Dictionary = list[k]
		engine.set_time_of_day(f["tod"], true)
		ship.pose(-4500.0, 1900.0, deg_to_rad(f["yaw"]), f["speed"], f.get("sails", 1.0 if f["speed"] > 0 else 0.0))
		if f.has("helm"):
			ship.set_course(1.0, f["helm"], false)
		if f.has("order"):
			ship.order(deg_to_rad(f["order"]))
		ship.furl_fore(f.has("furl"))
		if f.has("hero"):
			wizard.stand_on_deck(f["hero"], 0.0)
		else:
			wizard.stand_on_deck(Vector3(0, 4.75, 9.85), 0.0)
			if not wizard.at_helm():
				wizard.interact()
		var t := 0.0
		var until: float = f.get("time", 9.0)
		if f.has("anchor"):
			wizard.anchor()
		while t < until:
			var o := ship.global_transform if f.has("deck") else Transform3D(Basis(Vector3.UP, ship.rotation.y), Vector3(ship.position.x, 0, ship.position.z))
			var put := func(a: Array) -> Vector3: return o * Vector3(a[0], a[1], -a[2])
			wizard.frame(put.call(f["eye"]), put.call(f["look"]), f["fov"])
			await get_tree().process_frame
			t += get_process_delta_time()
		await RenderingServer.frame_post_draw
		var n := "%s/%s_%02d.png" % [dir, args.get("prefixo", "foto"), k + 1]
		get_viewport().get_texture().get_image().save_png(n)
		print("[foto] %s %.1f nós, gpu %.2f ms, %d desenhos" % [n, ship.knots(), RenderingServer.viewport_get_measured_render_time_gpu(get_viewport().get_viewport_rid()), RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME)])
	get_tree().quit()


# ---------------------------------------------------------------- trials

var fails := 0

func _check(what: String, ok: bool, more: String = "") -> void:
	if not ok:
		fails += 1
	print("[prova] %s  %s  %s" % ["ok    " if ok else "FALHOU", what, more])


func _wait(s: float, each := Callable()) -> void:
	var t := 0.0
	while t < s:
		await get_tree().process_frame
		t += get_process_delta_time()
		if each.is_valid():
			each.call()


func _tap(k: Key, s := 0.05) -> void:
	g._key(k, true)
	await _wait(s)
	g._key(k, false)
	await _wait(0.1)


func _pad(b: JoyButton, s := 0.05) -> void:
	for on: bool in [true, false]:
		var j := InputEventJoypadButton.new()
		j.button_index = b
		j.pressed = on
		Input.parse_input_event(j)
		await _wait(s)


func _trials() -> void:
	# nothing is judged by eye here: small and plain, so it runs many times faster than real time
	args["scale"] = "1"
	get_viewport().scaling_3d_scale = 0.3
	for part: String in ["shadow", "grass", "paint", "glow"]:
		g._part(part, false)
	var only: PackedStringArray = args.get("only", "").split(",", false)
	var list := {"teclas": _keys, "andar": _stroll, "voar": _fly, "mergulho": _dive, "batidas": _bumps, "rumos": _courses, "piloto": _pilot, "luzes": _lamps, "troca": _swap}
	for n: String in list:
		if only.size() == 0 or only.has(n):
			print("[prova] == ", n)
			await list[n].call()
	print("[prova] falhas: ", fails)
	get_tree().quit()


## Real key and button events, one effect each.
func _keys() -> void:
	ship.pose(-2250, 1600, 1.94, 0.0, 0.0)
	wizard.start_tour(0)
	await _wait(0.5)
	await _tap(KEY_B)
	_check("B leva ao navio e encerra o passeio", wizard.aboard() and not wizard.touring)
	await _wait(0.5)
	_check("fica no convés", wizard.aboard() and wizard.on_foot(), "%.2v" % wizard.deck_place())
	await _go([Vector2(0.0, 10.0)])
	await _tap(KEY_F)
	_check("F assume o leme", wizard.at_helm())
	await _tap(KEY_SPACE)
	_check("Espaço no leme iça a âncora, sem voar", wizard.at_helm() and wizard.aboard() and not ship.state()["anchored"])
	await _tap(KEY_W, 1.5)
	var s: Dictionary = ship.state()
	_check("W solta as velas", s["sails"] > 0.4, str(s["sails"]))
	await _wait(1.0)
	_check("velas ficam onde estão", absf(ship.state()["sails"] - s["sails"]) < 0.01)
	await _tap(KEY_D, 1.0)
	s = ship.state()
	_check("D pede um rumo mais à direita", wrapf(s["course"] - s["yaw"], -PI, PI) < -0.5, "%.2f" % wrapf(s["course"] - s["yaw"], -PI, PI))
	await _wait(1.5)
	_check("a tripulação vira o leme à direita", ship.state()["helm"] > 0.4 and is_equal_approx(ship.state()["course"], s["course"]), str(ship.state()["helm"]))
	wizard.look_toward(2.6, 0.0)
	await _tap(KEY_E)
	_check("E pede o rumo para onde ele olha", absf(wrapf(ship.state()["course"] - 2.6, -PI, PI)) < 0.12, str(ship.state()["course"]))
	wizard.look_toward(-0.4, 0.0)
	await _pad(JOY_BUTTON_RIGHT_SHOULDER)
	_check("RB também", absf(wrapf(ship.state()["course"] + 0.4, -PI, PI)) < 0.12, str(ship.state()["course"]))
	await _tap(KEY_F)
	_check("F solta o leme", wizard.aboard() and not wizard.at_helm())
	await _tap(KEY_SPACE, 0.3)
	_check("Espaço a pé levanta voo", not wizard.aboard() and not wizard.on_foot())
	_check("Espaço a pé não mexe na âncora", not ship.state()["anchored"])
	await _pad(JOY_BUTTON_RIGHT_STICK)
	_check("R3 leva ao navio", wizard.aboard())
	await _go([Vector2(0.0, 10.0)])
	await _pad(JOY_BUTTON_X)
	_check("X assume o leme", wizard.at_helm())
	await _pad(JOY_BUTTON_A)
	_check("A solta a âncora, sem voar", wizard.at_helm() and ship.state()["anchored"])
	await _pad(JOY_BUTTON_X)
	_check("X solta o leme", wizard.aboard() and not wizard.at_helm())
	await _go([Vector2(1.7, 8.2), Vector2(2.75, 7.4), Vector2(2.75, 4.7), Vector2(1.9, 3.8), Vector2(1.9, -6.6), Vector2(2.35, -7.4), Vector2(2.35, -10.2), Vector2(1.2, -11.4)])
	await _tap(KEY_F)
	_check("F na proa iça a âncora", not ship.state()["anchored"], "%.2v" % wizard.deck_place())


## Walks from place to place of the deck with the real W key; false when stuck.
func _go(to: Array, each := Callable()) -> bool:
	for q: Vector2 in to:
		var t := 0.0
		while true:
			var p := wizard.deck_place()
			var d := q - Vector2(p.x, p.z)
			if d.length() < 0.25:
				break
			t += get_process_delta_time()
			if t > 14.0 or not wizard.aboard():
				g._key(KEY_W, false)
				print("[prova]   parou em %.2v a caminho de %.1v" % [p, q])
				return false
			# turns as a hand on the mouse would
			look += clampf(wrapf(atan2(-d.x, -d.y) - look, -PI, PI), -3.0 * get_process_delta_time(), 3.0 * get_process_delta_time())
			wizard.look_toward(ship.rotation.y + look, -0.1)
			g._key(KEY_W, absf(wrapf(atan2(-d.x, -d.y) - look, -PI, PI)) < 0.6)
			await get_tree().process_frame
			if each.is_valid():
				each.call()
	g._key(KEY_W, false)
	return true


var seen: Array[Vector3] = []
var body: Array[Vector3] = []
var in_wood := 0
var ticks := 0
var look := 0.0
var cuts := 0
var t_cut := 0

## Keeps lens and wizard as seen from the ship, to find jumps.
func _watch() -> void:
	var i := ship.global_transform.affine_inverse()
	seen.append(i * g.cam.global_position)
	body.append(i * wizard.global_position)
	ticks += 1
	var n := seen.size()
	if n > 2 and (seen[-1] - seen[-2] * 2.0 + seen[-3]).length() > 0.3:
		if t_cut < Time.get_ticks_msec() - 60: cuts += 1
		t_cut = Time.get_ticks_msec()
		if args.has("saltos"): print("[salto] mago %.2v  câmera %.2v -> %.2v  dentro %s" % [body[-1], seen[-2], seen[-1], wizard.is_inside()])
	if ship.solid_at(g.cam.global_position, 0.08):
		in_wood += 1


## Largest change of step between frames, in metres.
func _jerk(a: Array[Vector3]) -> float:
	var m := 0.0
	for k in range(2, a.size()):
		m = maxf(m, (a[k] - a[k - 1] * 2.0 + a[k - 2]).length())
	return m


func _stroll() -> void:
	for helm: float in ([0.0] if args.has("saltos") else [0.0, 1.0, -1.0]):
		ship.pose(-4500, 1500, 0.9, 12.0, 1.0)
		ship.set_course(1.0, helm, false)
		wizard.stand_on_deck(Vector3(0.0, 4.75, 9.9), 0.0)
		await _wait(1.0)
		seen.clear()
		body.clear()
		in_wood = 0
		cuts = 0
		ticks = 0
		for s: float in [1.0, -1.0]:
			var ok: bool = await _go([Vector2(s * 1.7, 8.2), Vector2(s * 2.75, 7.4), Vector2(s * 2.75, 4.7), Vector2(s * 1.9, 3.8)], _watch)
			ok = ok and await _go([Vector2(0.0, 5.0), Vector2(0.0, 7.8), Vector2(s * 1.5, 8.6), Vector2(s * 1.5, 11.3)], _watch)
			_check("cabine, lado %d, leme %d" % [s, helm], ok and wizard.is_inside(), "%.2v" % wizard.deck_place())
			ok = await _go([Vector2(s * 1.5, 8.6), Vector2(0.0, 7.8), Vector2(0.0, 5.0), Vector2(s * 1.9, 3.0), Vector2(s * 1.9, -6.6), Vector2(s * 2.35, -7.4), Vector2(s * 2.35, -10.2), Vector2(s * 1.2, -13.0)], _watch)
			_check("proa, lado %d, leme %d" % [s, helm], ok and wizard.deck_place().y > 3.4, "%.2v" % wizard.deck_place())
			ok = await _go([Vector2(s * 2.35, -10.2), Vector2(s * 2.35, -7.4), Vector2(s * 1.9, -6.6), Vector2(s * 1.9, 3.0), Vector2(s * 1.95, 4.2), Vector2(s * 2.75, 4.9), Vector2(s * 2.75, 7.6), Vector2(s * 1.7, 9.9), Vector2(0.0, 9.95)], _watch)
			_check("de volta ao leme, lado %d, leme %d" % [s, helm], ok and wizard.deck_place().y > 4.6, "%.2v" % wizard.deck_place())
		var d := get_process_delta_time()
		# a deck or lintel that comes between lens and wizard forces a cut; anything else must be smooth
		_check("cortes de câmera", cuts <= 14, "%d em duas voltas, quadros de %.0f ms" % [cuts, d * 1000.0])
		_check("mago sem saltos", _jerk(body) < 0.12, "maior %.3f m" % _jerk(body))
		_check("câmera fora da madeira", in_wood * 200 < ticks, "%d de %d quadros" % [in_wood, ticks])


func _fly() -> void:
	ship.pose(-4500, 1500, 0.9, 12.0, 1.0)
	ship.set_course(1.0, 0.4, false)
	for from: Vector3 in [Vector3(0, 4.75, 11.0), Vector3(1.5, 2.2, -1.0), Vector3(1.5, 3.5, -10.6)]:
		wizard.stand_on_deck(from, 0.0)
		await _wait(1.0)
		await _tap(KEY_SPACE, 0.35)
		_check("decola de %.0v" % from, not wizard.on_foot())
		await _wait(2.0)
		var l0 := ship.global_transform.affine_inverse() * wizard.global_position
		await _wait(4.0)
		var l := ship.global_transform.affine_inverse() * wizard.global_position
		_check("solto no ar, é levado com o navio", l.distance_to(l0) < 0.4 and Vector2(l.x - from.x, l.z - from.z).length() < 2.5 and not wizard.aboard(), "%.1v -> %.1v" % [l0, l])
		g._key(KEY_CTRL, true)
		var t := 0.0
		while t < 10.0 and not wizard.aboard():
			await get_tree().process_frame
			t += get_process_delta_time()
		g._key(KEY_CTRL, false)
		await _wait(0.5)
		_check("Ctrl pousa no convés em movimento", wizard.aboard() and wizard.on_foot(), "em %.1f s, %.1v" % [t, wizard.deck_place()])
	# from far away, by hand: chases the ship and comes down on the waist
	wizard.place(ship.global_transform * Vector3(0, 22, 60), ship.rotation.y, 0.0, 6.5)
	var time := 0.0
	while time < 40.0 and not wizard.aboard():
		var l := ship.global_transform.affine_inverse() * wizard.global_position
		var d := Vector2(1.6, 4.0) - Vector2(l.x, l.z)
		wizard.look_toward(ship.rotation.y + atan2(-d.x, -d.y), 0.0)
		g._key(KEY_W, d.length() > 1.5)
		g._key(KEY_CTRL, d.length() < 3.0 and l.y > 3.2)
		await get_tree().process_frame
		time += get_process_delta_time()
	g._key(KEY_W, false)
	g._key(KEY_CTRL, false)
	_check("alcança o navio voando e pousa", wizard.aboard(), "em %.1f s, %.1v" % [time, wizard.deck_place()])


## Straight down at every speed: never below the planks.
func _dive() -> void:
	for h: float in [12.0, 40.0, 120.0, 300.0]:
		for at: Vector2 in [Vector2(1.6, 0.0), Vector2(1.5, 11.0), Vector2(1.0, -12.8), Vector2(0.0, -3.0)]:
			ship.pose(-4500, 1500, 0.9, 12.0, 1.0)
			await _wait(0.2)
			wizard.place(ship.global_transform * Vector3(at.x, h, at.y), 0.0, -1.3, 6.5)
			var low := [99.0, 0.0]
			g._key(KEY_W, true)
			g._key(KEY_CTRL, true)
			g._key(KEY_SHIFT, true)
			await _wait(4.0 + h / 60.0, func() -> void:
				wizard.look_toward(0.0, -1.3)
				# holds him over the same planks while he falls
				var l := ship.global_transform.affine_inverse() * wizard.global_position
				if l.y > 9.0 and not wizard.aboard():
					var p := ship.global_transform * Vector3(at.x, l.y, at.y)
					wizard.position = Vector3(p.x, wizard.position.y, p.z)
				low[1] = maxf(low[1], wizard.speed)
				l = ship.global_transform.affine_inverse() * wizard.global_position
				if absf(l.x) < 2.5 and l.z > -13.5 and l.z < 14.5: low[0] = minf(low[0], l.y))
			for k: Key in [KEY_W, KEY_CTRL, KEY_SHIFT]: g._key(k, false)
			_check("mergulho de %d m em %.0v" % [h, at], low[0] > 2.0, "mais baixo %.2f m, até %.0f m/s" % low)
			await _wait(0.2)


## Full sail into everything, then a turn of the wheel must free her.
func _bumps() -> void:
	var list := {
		"costa leste": [-1900, 1250, -90], "cidade": [-2600, 1750, 0], "farol": [-3000, 2100, -115], "ponte": [-2050, 1420, -45],
		"navio fundeado": [-4100, 1500, 0], "navio de lado": [-3950, 1200, 90], "ilhota": [-3500, 1700, 5], "delta": [-3100, -300, -10], "promontório": [-3400, 2300, 180],
	}
	for n: String in list:
		if args.has("lugar") and args["lugar"] != n:
			continue
		var a: Array = list[n]
		ship.pose(a[0], a[1], deg_to_rad(a[2]), 10.0, 1.0)
		_take_wheel()
		var r := {"touch": -1.0, "bed": -99.0, "step": 0.0, "t": 0.0, "last": ship.position, "spin": 0.0, "yaw": ship.rotation.y}
		var each := func() -> void:
			r["t"] += get_process_delta_time()
			if ship.state()["aground"] > 0.0 and r["touch"] < 0.0: r["touch"] = r["t"]
			for l: float in [-14.0, -7.0, 0.0, 7.0, 13.0]: r["bed"] = maxf(r["bed"], engine.raw((ship.global_transform * Vector3(0, 0, l)).x, (ship.global_transform * Vector3(0, 0, l)).z))
			r["step"] = maxf(r["step"], Vector2(ship.position.x - r["last"].x, ship.position.z - r["last"].z).length() / get_process_delta_time())
			r["last"] = ship.position
		await _wait(45.0, each)
		var at := ship.position
		var slow: float = ship.state()["speed"]
		ship.set_course(1.0, 1.0, false)
		await _wait(50.0, each)
		ship.set_course(1.0, 0.0, false)
		await _wait(25.0, each)
		_check(n, r["touch"] >= 0.0 and r["bed"] < -0.8 and r["step"] < 18.0 and at.distance_to(ship.position) > 40.0,
			"tocou em %.0f s, quilha sobre %.1f m, passo %.1f m/s, velocidade presa %.1f, depois da roda andou %.0f m, ficou em %.0v a %.1f" % [r["touch"], r["bed"], r["step"], slow, at.distance_to(ship.position), ship.position, ship.state()["speed"]])


## Long legs all round the compass, across changes of wind and up to the edge of the world.
func _courses() -> void:
	for k in 8:
		ship.pose(-4600, 1200, k * TAU / 8.0, 0.1, 1.0)
		_take_wheel()
		var r := [0.0, 99.0, 0.0, 0.0]
		await _wait(150.0, func() -> void:
			var s: Dictionary = ship.state()
			r[0] = maxf(r[0], s["speed"])
			if s["t"] > 40.0: r[1] = minf(r[1], s["speed"])
			r[2] = maxf(r[2], absf(s["roll"]))
			r[3] = maxf(r[3], absf(s["pitch"])))
		_check("rumo %d°" % (k * 45), ship.position.is_finite() and r[0] > 3.0 and r[2] < 0.35 and r[3] < 0.25 and absf(ship.position.x) < 6200.0,
			"de %.1f a %.1f m/s, inclina %.0f°, arfa %.0f°, acabou em %.0v" % [r[1], r[0], rad_to_deg(r[2]), rad_to_deg(r[3]), ship.position])


## A course is ordered at the wheel, the wheel is left, and he walks about while she turns and goes on by herself.
func _pilot() -> void:
	# before the wind to one side, to the other, and from one side of the wind to the other
	for leg: Vector2 in [Vector2(0.0, -1.4), Vector2(0.0, 1.4), Vector2(1.3, -2.6)]:
		var turn := leg.y
		ship.pose(-4600, 1200, 1.24 + leg.x, 10.0, 1.0)
		_take_wheel()
		await _wait(0.5)
		var want := 1.24 + leg.x + turn
		wizard.look_toward(want, 0.0)
		await _tap(KEY_E)
		await _tap(KEY_F)
		_check("largou o leme", wizard.aboard() and not wizard.at_helm())
		var yards: float = ship.state()["brace"]
		var r := {"rudder": 0.0, "off": 0.0, "t": 0.0, "there": -1.0, "slide": 0.0}
		var each := func() -> void:
			var s: Dictionary = ship.state()
			r["t"] += get_process_delta_time()
			r["rudder"] = maxf(r["rudder"], absf(s["helm"]))
			r["slide"] = maxf(r["slide"], absf(s["sway"]))
			var e := absf(wrapf(s["yaw"] - want, -PI, PI))
			if e < 0.08 and r["there"] < 0.0: r["there"] = r["t"]
			if r["there"] >= 0.0 and r["t"] > r["there"] + 10.0: r["off"] = maxf(r["off"], e)
		var walked := await _go([Vector2(1.7, 8.2), Vector2(2.75, 7.4), Vector2(2.75, 4.7), Vector2(1.9, 3.8), Vector2(1.9, -6.6)], each)
		await _wait(60.0, each)
		walked = await _go([Vector2(1.9, 3.8), Vector2(2.75, 4.7), Vector2(2.75, 7.4), Vector2(1.7, 8.2)], each) and walked
		var s: Dictionary = ship.state()
		_check("vira %d° sozinho e mantém, com ele andando" % rad_to_deg(turn), walked and wizard.aboard() and r["there"] >= 0.0 and r["off"] < 0.12 and s["speed"] > 5.0 and absf(s["helm"]) < 0.35 and r["rudder"] > 0.6 and absf(s["brace"] - yards) > 0.3,
			"chegou em %.0f s, desvio %.1f°, leme até %.2f e agora %.2f, vergas de %.2f a %.2f, escorregou até %.1f m/s" % [r["there"], rad_to_deg(r["off"]), r["rudder"], s["helm"], yards, s["brace"], r["slide"]])


func _lamps() -> void:
	for tod in 5:
		engine.set_time_of_day(tod, true)
		ship.pose(-4500, 1900, 0.3, 0.0, 0.0)
		wizard.stand_on_deck(Vector3(1.5, 2.2, 11.0), 0.0)
		await _wait(0.5)
		var on := 0
		for l in ship.find_children("*", "OmniLight3D", true, false):
			if l.visible and l.light_energy > 0.2: on += 1
		_check("lampiões, %s" % engine.time_name(), on == (3 if tod == 3 else 0), "%d acesos" % on)


## Away and back through both borders: exactly one hull at any time, and each border crossed once each way in spite of the swell.
func _swap() -> void:
	ship.pose(-4500, 1900, 0.35, 12.0, 1.0)
	var near := ship.get_child(PARTS.find("casco"))
	var far := ship.get_child(PARTS.find("casco longe"))
	var cabin := ship.get_child(PARTS.find("cabine"))
	var door := ship.get_child(PARTS.find("porta"))
	var r := {"both": 0, "hull": 0, "cabin": 0, "n": true, "c": true}
	for k in 1200:
		# lingers at 45 and at 120 m
		var a := 30.0 + 105.0 * (0.5 - 0.5 * cos(k * TAU / 1200.0)) + 1.5 * sin(k * 0.2)
		wizard.frame(ship.position + Vector3(a, 9, 0), ship.position + Vector3(0, 9, 0), 40.0)
		await get_tree().process_frame
		if k < 5: r["n"] = near.visible; r["c"] = cabin.visible
		if near.visible == far.visible or (near.visible and cabin.visible == door.visible) or (far.visible and (cabin.visible or door.visible)): r["both"] += 1
		if near.visible != r["n"]: r["hull"] += 1
		if cabin.visible != r["c"]: r["cabin"] += 1
		r["n"] = near.visible
		r["c"] = cabin.visible
	_check("um só casco e uma só cabine em cada quadro", r["both"] == 0, str(r["both"]))
	_check("cada fronteira cruzada uma vez na ida e uma na volta", r["hull"] == 2 and r["cabin"] == 2, "casco %d, cabine %d" % [r["hull"], r["cabin"]])


## Her children in the order mod.rs builds them.
const PARTS := ["casco", "cabine", "traquete", "grande", "mezena", "bujarrona", "bujarrona", "flâmula", "flâmula", "flâmula", "roda", "leme", "âncora", "cabo", "âncora", "cabo", "luz", "luz", "luz", "casco longe", "porta", "espuma", "esteira"]

## Frame cost with her, without her and without each of her parts. Same lens, taken in turns so heat and clock drift cancel out.
func _cost() -> void:
	args["scale"] = "1"
	g.show_hud = false
	get_viewport().scaling_3d_scale = 1.0
	var views := {
		"leme": [Vector3(0, 12, 32), Vector3(0, 9, 0), 62.0], "conves": [Vector3(1.7, 5.7, -13.2), Vector3(0, 4.4, 6), 60.0], "cabine": [Vector3(0.25, 3.85, 7.5), Vector3(0, 3.2, 14), 75.0],
		"lado 60 m": [Vector3(60, 9, 0), Vector3(0, 11, 0), 42.0], "300 m": [Vector3(280, 30, -100), Vector3(0, 10, 0), 60.0], "900 m": [Vector3(850, 60, -300), Vector3(0, 10, 0), 60.0],
	}
	await _wait(1.0)
	engine.set_time_of_day(int(args.get("tod", "1")), true)
	var out := {}
	for v: String in views:
		if args.has("lugar") and args["lugar"] != v:
			continue
		if args.has("at"):
			ship.pose(ship.position.x, ship.position.z, ship.rotation.y, 0.0, 1.0)
		else:
			ship.pose(-4500, 1900, 0.35, 12.0, 1.0)
			ship.set_course(1.0, 0.0, false)
		wizard.stand_on_deck(Vector3(0, 4.75, 9.9), 0.0)
		var a: Array = views[v]
		var aim := func() -> void: wizard.frame(ship.global_transform * a[0], ship.global_transform * a[1], a[2])
		await _wait(1.5, aim)
		var with := [[], [], [], [], []]
		var none := [[], [], [], [], []]
		for turn in 8:
			for on: bool in [true, false]:
				ship.visible = on
				var to: Array = with if on else none
				var last := 0
				for k in 90:
					aim.call()
					await get_tree().process_frame
					var now := Time.get_ticks_usec()
					if k > 20:
						var id := get_viewport().get_viewport_rid()
						to[0].append((now - last) / 1000.0)
						to[1].append(RenderingServer.viewport_get_measured_render_time_gpu(id))
						to[2].append(RenderingServer.viewport_get_measured_render_time_cpu(id) + RenderingServer.get_frame_setup_time_cpu())
						to[3].append(float(RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME)))
						to[4].append(float(RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME)))
					last = now
		ship.visible = true
		var q := func(x: Array, f: float) -> float:
			var y := x.duplicate()
			y.sort()
			return y[int((y.size() - 1) * f)]
		var line := func(x: Array) -> String:
			var t := 0.0
			for m: float in x[0]: t += m
			return "%.0f fps, 1%% %.0f, gpu %.2f ms, cpu %.2f ms, %d desenhos, %d mil tri" % [1000.0 * x[0].size() / t, 1000.0 / q.call(x[0], 0.99), q.call(x[1], 0.5), q.call(x[2], 0.5), q.call(x[3], 0.5), q.call(x[4], 0.5) / 1000.0]
		print("[custo] %s com navio: %s" % [v, line.call(with)])
		print("[custo] %s sem navio: %s" % [v, line.call(none)])
		if args.has("partes"):
			var s := [[], []]
			for turn in 6:
				for on: bool in [true, false]:
					for m in ship.find_children("*", "MeshInstance3D", true, false):
						if not on: m.set_meta("sombra", m.cast_shadow)
						m.cast_shadow = m.get_meta("sombra", m.cast_shadow) if on else GeometryInstance3D.SHADOW_CASTING_SETTING_OFF
					for k in 45:
						aim.call()
						await get_tree().process_frame
						if k > 15: s[0 if on else 1].append([RenderingServer.viewport_get_measured_render_time_gpu(get_viewport().get_viewport_rid()), RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_PRIMITIVES_IN_FRAME) / 1000.0, RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME) * 1.0])
			for m in ship.find_children("*", "MeshInstance3D", true, false): m.cast_shadow = m.get_meta("sombra")
			var col := func(x: Array, i: int) -> float: return q.call(x.map(func(e: Array) -> float: return e[i]), 0.5)
			print("[custo]    todas as sombras dela: %.2f ms, %d mil tri, %d desenhos" % [col.call(s[0], 0) - col.call(s[1], 0), col.call(s[0], 1) - col.call(s[1], 1), col.call(s[0], 2) - col.call(s[1], 2)])
			for c in ship.get_children():
				if c is OmniLight3D or not c.visible: continue
				var d := [[], []]
				for turn in 6:
					for on: bool in [true, false]:
						c.visible = on
						for k in 45:
							aim.call()
							await get_tree().process_frame
							if k > 15: d[0 if on else 1].append(RenderingServer.viewport_get_measured_render_time_gpu(get_viewport().get_viewport_rid()))
				c.visible = true
				print("[custo]    %s: %.2f ms" % [PARTS[c.get_index()], q.call(d[0], 0.5) - q.call(d[1], 0.5)])
	get_tree().quit()
