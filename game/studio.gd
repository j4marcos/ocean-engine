extends Node3D
## Shows models alone, for modelling work. User args: sheet=FILE.json out=DIR
## Sheet: name -> { models:[[name,x,z,yaw,town]..], eye:[x,y,z], aim:[x,y,z], fov, tod }

func _ready() -> void:
	var args := {}
	for a in OS.get_cmdline_user_args():
		var kv := a.split("=", true, 1)
		args[kv[0]] = kv[1] if kv.size() > 1 else ""
	var env := Environment.new()
	env.background_mode = Environment.BG_COLOR
	env.background_color = Color(0.45, 0.68, 0.86)
	env.ambient_light_source = Environment.AMBIENT_SOURCE_DISABLED
	var we := WorldEnvironment.new()
	we.environment = env
	add_child(we)
	var cam := Camera3D.new()
	cam.far = 4000.0
	add_child(cam)
	cam.make_current()
	var sun := DirectionalLight3D.new()
	sun.shadow_enabled = true
	sun.directional_shadow_max_distance = 200.0
	sun.shadow_normal_bias = 1.4
	add_child(sun)
	var ground := MeshInstance3D.new()
	var plane := PlaneMesh.new()
	plane.size = Vector2(3000, 3000)
	ground.mesh = plane
	var gm := ShaderMaterial.new()
	gm.shader = load("res://shaders/studio_ground.gdshader")
	ground.material_override = gm
	add_child(ground)
	DirAccess.make_dir_recursive_absolute(args["out"])
	var sheet: Dictionary = JSON.parse_string(FileAccess.get_file_as_string(args["sheet"]))
	var counted := {}
	for n: String in sheet:
		var d: Dictionary = sheet[n]
		var s := ModelStudio.new()
		add_child(s)
		var dir := s.light(int(d.get("tod", 0)))
		sun.look_at_from_position(dir * 100.0, Vector3.ZERO)
		for m: Array in d["models"]:
			var c := s.model(m[0], Vector3(m[1], 0, m[2]), deg_to_rad(m[3]), m[4] if m.size() > 4 else 0.62)
			if not counted.has(m[0]):
				counted[m[0]] = c
				print("[model] %s %d triangles" % [m[0], c])
		var e: Array = d["eye"]
		var t: Array = d["aim"]
		cam.fov = d.get("fov", 45.0)
		cam.look_at_from_position(Vector3(e[0], e[1], e[2]), Vector3(t[0], t[1], t[2]))
		for g: Array in [["g_eye", cam.position], ["g_hero", Vector3(0, -900, 0)], ["g_air", Vector4(0, 230, 0, 0)], ["g_time", 3.0]]:
			RenderingServer.global_shader_parameter_set(g[0], g[1])
		for i in 5:
			await get_tree().process_frame
		await RenderingServer.frame_post_draw
		get_viewport().get_texture().get_image().save_png("%s/%s.png" % [args["out"], n])
		s.free()
	get_tree().quit()
