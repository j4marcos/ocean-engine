class_name Toque
extends Control
## Touch controls. A touch brings the buttons up; three seconds after the last one they fade away.
## The left side is a stick that is born under the thumb, the rest turns the view, two fingers there zoom.
## Both work with the buttons hidden. A hidden button only shows itself: nothing fires unseen.

signal pressed(what: String)
signal touched

const STAY := 3.0
const FADE := 0.6
const REACH := 85.0
const INK := Color(0.02, 0.07, 0.16)
const GLOW := Color(0.56, 0.96, 1.0)
## Hold buttons work while held, and a drag that starts on them still turns the view.
const HOLD := ["voar", "subir", "descer"]

var wizard: WizardFlight
## Names and labels of the buttons that make sense right now, asked every frame.
var menu: Callable
## Touches born in here belong to someone else.
var keep_out := Rect2()
var idle := 99.0
var shown := 0.0
var _at := {}  # name -> [centre, radius, label]
var _fingers := {}  # index -> {kind, from, pos, name, age, moved}


func _ready() -> void:
	set_anchors_and_offsets_preset(PRESET_FULL_RECT)
	mouse_filter = MOUSE_FILTER_IGNORE


func wake() -> void:
	idle = 0.0


## A controller in use needs no glass buttons.
func rest() -> void:
	idle = 99.0


func _process(dt: float) -> void:
	idle += dt
	var goal := 1.0 if idle < STAY else 0.0
	shown = move_toward(shown, goal, dt / (0.12 if goal > shown else FADE))
	_lay()
	var push := Vector2.ZERO
	var rise := 0.0
	var boost := 0.0
	for f: Dictionary in _fingers.values():
		f.age += dt
		if f.kind == "stick":
			push = ((f.pos - f.from) / REACH).limit_length(1.0)
		elif f.kind == "asleep" and f.age > 0.2 and f.moved < 14.0:
			# still resting where a hidden hold button just came up: he means it
			f.kind = "hold"
		if f.kind == "hold":
			match f.name:
				"voar": boost = 1.0
				"subir": rise += 1.0
				"descer": rise -= 1.0
	wizard.touch(push, rise, boost)
	queue_redraw()


func _frame() -> Rect2:
	var s := size
	var win := Vector2(DisplayServer.window_get_size())
	if win.x <= 0.0 or win.y <= 0.0:
		return Rect2(Vector2.ZERO, s)
	# clear of the notch and the rounded corners
	var safe := Rect2(DisplayServer.get_display_safe_area())
	var r := Rect2(safe.position * s / win, safe.size * s / win).intersection(Rect2(Vector2.ZERO, s))
	return (r if r.has_area() else Rect2(Vector2.ZERO, s)).grow(-18.0)


func _lay() -> void:
	_at.clear()
	var r := _frame()
	var items: Dictionary = menu.call()
	var corner := r.end
	var fixed := {"voar": [Vector2(-70, -75), 62.0], "subir": [Vector2(-60, -205), 44.0], "descer": [Vector2(-190, -52), 44.0], "agir": [Vector2(-175, -165), 48.0]}
	for k: String in fixed:
		if items.has(k):
			_at[k] = [corner + fixed[k][0], fixed[k][1], items[k]]
	# the rest in a row along the top, from the right
	var x := r.end.x - 42.0
	for k: String in items:
		if not fixed.has(k):
			_at[k] = [Vector2(x, r.position.y + 42.0), 42.0, items[k]]
			x -= 96.0


func _under(p: Vector2) -> String:
	for k: String in _at:
		if p.distance_to(_at[k][0]) < _at[k][1] + 8.0:
			return k
	return ""


func _input(ev: InputEvent) -> void:
	if ev is InputEventScreenTouch:
		if ev.pressed and not ev.canceled:
			if keep_out.has_point(ev.position): return
			_down(ev.index, ev.position)
		else:
			if not _fingers.has(ev.index): return
			_up(ev.index, ev.position, ev.canceled)
		get_viewport().set_input_as_handled()
	elif ev is InputEventScreenDrag and _fingers.has(ev.index):
		_drag(_fingers[ev.index], ev.position, ev.relative)
		get_viewport().set_input_as_handled()


func _down(k: int, p: Vector2) -> void:
	var seen := shown > 0.3
	touched.emit()
	wake()
	_lay()
	var f := {"kind": "look", "from": p, "pos": p, "name": _under(p), "age": 0.0, "moved": 0.0}
	if f.name != "":
		if f.name in HOLD:
			f.kind = "hold" if seen else "asleep"
		elif seen:
			f.kind = "tap"
	elif p.x < size.x * 0.42 and not _fingers.values().any(func(o: Dictionary) -> bool: return o.kind == "stick"):
		f.kind = "stick"
	_fingers[k] = f


func _drag(f: Dictionary, p: Vector2, by: Vector2) -> void:
	f.moved += by.length()
	if f.kind in ["look", "asleep", "hold"] and f.moved > 10.0:
		var others := _fingers.values().filter(func(o: Dictionary) -> bool: return o.kind == "look" and not is_same(o, f))
		if f.kind == "look" and not others.is_empty():
			var o: Vector2 = others[0].pos
			wizard.pinch(maxf(p.distance_to(o), 20.0) / maxf(f.pos.distance_to(o), 20.0))
		else:
			wizard.turn(Vector2(by.x, -by.y) * 0.0042)
	f.pos = p
	# the stick follows a thumb that wanders off
	if f.kind == "stick" and p.distance_to(f.from) > REACH * 1.4:
		f.from = p + (f.from - p).limit_length(REACH * 1.4)


func _up(k: int, p: Vector2, canceled: bool) -> void:
	if not _fingers.has(k):
		return
	var f: Dictionary = _fingers[k]
	_fingers.erase(k)
	wake()
	if f.kind == "tap" and not canceled and _under(p) == f.name:
		pressed.emit(f.name)


func _notification(what: int) -> void:
	# fingers lifted in another app never report it here
	if what in [NOTIFICATION_APPLICATION_PAUSED, NOTIFICATION_APPLICATION_FOCUS_OUT]:
		_fingers.clear()


func _draw() -> void:
	for f: Dictionary in _fingers.values():
		if f.kind == "stick":
			draw_circle(f.from, REACH, Color(INK, 0.22), true, -1.0, true)
			draw_circle(f.from, REACH, Color(GLOW, 0.45), false, 2.0, true)
			draw_circle(f.from + (f.pos - f.from).limit_length(REACH), 32.0, Color(GLOW, 0.4), true, -1.0, true)
	if shown <= 0.0:
		return
	var font := ThemeDB.fallback_font
	var down := _fingers.values().filter(func(o: Dictionary) -> bool: return o.kind in ["hold", "tap"]).map(func(o: Dictionary) -> String: return o.name)
	for k: String in _at:
		var c: Vector2 = _at[k][0]
		var r: float = _at[k][1]
		var on := k in down
		draw_circle(c, r, Color(GLOW if on else INK, (0.5 if on else 0.55) * shown), true, -1.0, true)
		draw_circle(c, r, Color(GLOW, 0.8 * shown), false, 2.0, true)
		var text: String = _at[k][2]
		var px := 18
		while px > 11 and font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x > r * 1.8:
			px -= 1
		var w := font.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, px).x
		draw_string(font, c + Vector2(-w * 0.5, px * 0.36), text, HORIZONTAL_ALIGNMENT_LEFT, -1, px, Color(1, 1, 1, shown))
