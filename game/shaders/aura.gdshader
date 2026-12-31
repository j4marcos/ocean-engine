shader_type spatial;
// Rings of writing around a wizard, seen only with the arcane sight (rust/src/aura.rs).
render_mode unshaded, blend_mix, cull_disabled, depth_draw_never, depth_test_disabled, shadows_disabled, fog_disabled;
uniform sampler2D atlas : filter_linear_mipmap_anisotropic, repeat_disable;
uniform sampler2D name_tex : filter_linear, repeat_disable;
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
uniform int signs[256];
uniform vec2 span[4];
uniform int live_len = 1;
// width of the name, in squares as tall as its ring
uniform float name_cells = 3.0;
uniform float face = 0.0;
uniform float size = 1.0;
uniform float open = 0.0;
uniform float time = 0.0;
// 1 = only the name and what is told about them, 2 = only the name
uniform float few = 0.0;

const int RINGS = 7;
// radius, height above the waist, width of the band, squares around
const vec4 SHAPE[RINGS] = {
	vec4(1.55, -0.12, 0.30, 32.0), vec4(1.85, 0.05, 0.22, 60.0), vec4(1.30, 0.25, 0.18, 51.0), vec4(2.10, 0.05, 0.17, 84.0),
	vec4(1.02, -1.02, 0.25, 28.0), vec4(1.42, -1.02, 0.18, 54.0), vec4(0.64, 0.85, 0.19, 23.0)};
// lean toward the viewer, lean sideways, turns (rad/s), kind: 0 band, 1 lying flat, 2 upright behind the head
const vec4 WAY[RINGS] = {
	vec4(0.16, 0.0, 0.0, 0.0), vec4(-0.20, 0.30, 0.10, 0.0), vec4(0.10, -0.42, -0.16, 0.0), vec4(0.35, 1.05, 0.07, 0.0),
	vec4(0.0, 0.0, 0.12, 1.0), vec4(0.0, 0.0, -0.08, 1.0), vec4(0.0, 0.0, 0.10, 2.0)};
// which writing: 0 verse, 1 signs, 2 stars, 3 what is told about them
const int TEXT[RINGS] = {0, 3, 0, 1, 2, 1, 2};

varying flat int v_ring;
varying vec3 v_out;
varying vec3 v_wp;
varying float v_a;
varying float v_show;

void vertex() {
	v_ring = int(UV2.x + 0.5);
	vec4 s = SHAPE[v_ring], w = WAY[v_ring];
	float late = float(v_ring) * 0.07;
	v_show = smoothstep(late, late + 0.55, open);
	if (v_ring > 0) v_show *= 1.0 - clamp(v_ring > 1 ? few : few - 1.0, 0.0, 1.0);
	float r = s.x * mix(0.15, 1.0, v_show);
	v_a = (UV.x - 0.5) * TAU;
	float a = v_a + (v_ring == 0 ? 0.0 : w.z * time) + (1.0 - v_show) * 2.5;
	float h = (UV.y - 0.5) * s.z;
	vec3 p, n;
	if (w.w < 0.5) { p = vec3(r * sin(a), h, r * cos(a)); n = vec3(sin(a), 0.0, cos(a)); }
	else if (w.w < 1.5) { p = vec3((r - h) * sin(a), 0.0, (r - h) * cos(a)); n = vec3(0.0, 1.0, 0.0); }
	else { p = vec3((r + h) * sin(a), (r + h) * cos(a), -0.45); n = vec3(0.0, 0.0, 1.0); }
	mat3 lean = mat3(vec3(1.0, 0.0, 0.0), vec3(0.0, cos(w.x), sin(w.x)), vec3(0.0, -sin(w.x), cos(w.x)));
	mat3 side = mat3(vec3(cos(w.y), sin(w.y), 0.0), vec3(-sin(w.y), cos(w.y), 0.0), vec3(0.0, 0.0, 1.0));
	mat3 turn = mat3(vec3(cos(face), 0.0, -sin(face)), vec3(0.0, 1.0, 0.0), vec3(sin(face), 0.0, cos(face)));
	mat3 m = turn * lean * side;
	VERTEX = m * p + vec3(0.0, s.y, 0.0);
	v_out = m * n;
	v_wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	if (v_show <= 0.001) VERTEX = vec3(0.0);
}

float sign_at(int id, vec2 f, vec2 dx, vec2 dy) {
	if (id < 0) return 0.0;
	vec2 grid = vec2(textureSize(atlas, 0)) / 72.0;
	vec2 cell = vec2(float(id % 16), float(id / 16));
	return textureGrad(atlas, (cell + clamp(f, 0.01, 0.99)) / grid, dx / grid, dy / grid).r;
}

void fragment() {
	vec4 s = SHAPE[v_ring];
	vec3 view = CAMERA_POSITION_WORLD - v_wp;
	// writing is never mirrored: from inside, or from below, it runs the other way
	float a = dot(v_out, view) > 0.0 ? v_a : -v_a;
	float u = a / TAU * s.w;
	vec2 dx = vec2(abs(dFdx(v_a)) / TAU * s.w, dFdx(UV.y)), dy = vec2(abs(dFdy(v_a)) / TAU * s.w, dFdy(UV.y));
	float v = UV.y;
	// thin lines close the band above and below
	float in_v = (v - 0.13) / 0.74;
	float px = fwidth(v);
	float rail = (1.0 - smoothstep(0.02, 0.02 + px * 1.2, abs(v - 0.05))) + (1.0 - smoothstep(0.02, 0.02 + px * 1.2, abs(v - 0.95)));
	rail *= min(0.03 / px, 1.0);
	float mark = 0.0;
	bool name = v_ring == 0 && dot(v_out, view) > 0.0 && abs(u) < name_cells * 0.5 + 0.6;
	if (name) {
		vec2 q = vec2(u / name_cells + 0.5, 1.0 - v);
		if (q.x > 0.0 && q.x < 1.0) mark = texture(name_tex, q).a;
	} else if (in_v > 0.0 && in_v < 1.0) {
		// beside the name, whole signs begin right at its edge
		if (v_ring == 0 && dot(v_out, view) > 0.0) u -= sign(u) * (name_cells * 0.5 + 0.6);
		int k = int(floor(u)) + 512;
		vec2 sp = span[TEXT[v_ring]];
		int len = TEXT[v_ring] == 3 ? max(live_len, 1) : int(sp.y);
		mark = sign_at(signs[int(sp.x) + k % len], vec2(fract(u), 1.0 - in_v), dx, dy);
		// the brush filter would eat thin strokes: ink them heavier
		mark = smoothstep(0.16, 0.56, mark);
	}
	vec3 blue = vec3(0.45, 1.45, 2.5), gold = vec3(2.5, 1.75, 0.62), violet = vec3(1.35, 0.85, 2.5);
	vec3 c = v_ring == 0 ? (name ? gold : blue) : (v_ring == 1 ? blue : (v_ring == 3 || v_ring == 5 ? violet : (v_ring == 6 ? gold : blue)));
	float alpha = max(mark, rail * 0.8);
	float back = name ? 0.85 : 0.16;
	vec3 veil = name ? vec3(0.015, 0.03, 0.09) : c * 0.05;
	float all = alpha + back * (1.0 - alpha);
	c = mix(veil, c, alpha / max(all, 0.001));
	// the far half of a ring recedes; what is close to the lens gives way
	float near_half = dot(normalize(v_wp - NODE_POSITION_WORLD), normalize(view));
	float fade = mix(0.55, 1.0, smoothstep(-0.5, 0.2, near_half)) * smoothstep(0.5, 1.6, length(view));
	// a body hides the ring behind it, but spirits are seen through walls and hills
	vec4 d = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, textureLod(depth_tex, SCREEN_UV, 0.0).r, 1.0);
	float ahead = -VERTEX.z + d.z / d.w;
	if (ahead > 0.03) fade *= ahead < 3.6 * size && !name ? 0.0 : 0.6;
	ALBEDO = c;
	ALPHA = all * fade * smoothstep(0.0, 0.6, v_show);
}
