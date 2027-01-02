shader_type spatial;
// Magic circle behind the wizard one is trying to read with the arcane sight (rust/src/aura.rs).
// It fills in layer by layer, from the heart outward; the name comes last. Its layers turn against each other.
// Flat, facing the viewer, behind every figure: the stencil says where wizards are.
render_mode unshaded, blend_mix, cull_disabled, depth_draw_never, depth_test_disabled, shadows_disabled, fog_disabled;
stencil_mode read, compare_not_equal, 2;
#include "runes.gdshaderinc"
uniform sampler2D name_tex : filter_linear, repeat_disable;
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
// width over height of the written name
uniform float name_wide = 3.0;
uniform float size = 1.0;
uniform float fade = 1.0;

// metres from the middle to where the radius is 1
const float UNIT = 2.35;
const float REACH = 1.06;
varying vec2 v_p;
varying vec3 v_wp;

void vertex() {
	v_p = (UV - 0.5) * 2.0 * REACH;
	v_wp = NODE_POSITION_WORLD + (INV_VIEW_MATRIX[0].xyz * v_p.x + INV_VIEW_MATRIX[1].xyz * v_p.y) * size * UNIT;
	POSITION = PROJECTION_MATRIX * VIEW_MATRIX * vec4(v_wp, 1.0);
}

void fragment() {
	vec2 p = v_p;
	float r = length(p);
	if (r > REACH) discard;
	float px = length(vec2(dFdx(p.x), dFdy(p.x)));
	float a = angle(p), m = 0.0;
	const float FIFTH = TAU / 5.0;

	// the pentagram
	if (r < 0.37) m = max(star(turn(p, time * 0.10), 0.345, 5, 2.0, 0.0085, stage(0.0, 0.16), px), line(r - 0.355, 0.006, px) * sweep(a, stage(0.10, 0.20)));
	// wands and pairs of horns between two circles
	float k = stage(0.18, 0.32);
	if (r > 0.30 && r < 0.46 && k > 0.0) {
		float f = mod(a + time * 0.16 + 10.0 * TAU, FIFTH);
		vec2 q = r * vec2(sin(f - radians(18.0)), cos(f - radians(18.0)));
		float side = abs(q.x);
		vec2 h = vec2(abs(side - 0.055), q.y);
		float o = max(seg(h, vec2(0.0, 0.362), vec2(0.028, 0.436), 0.0055, px), seg(h, vec2(0.0, 0.436), vec2(0.028, 0.436), 0.004, px));
		vec2 w = r * vec2(sin(f - radians(54.0)), cos(f - radians(54.0)));
		w.x = abs(w.x);
		o = max(o, seg(w, vec2(0.008, 0.44), vec2(0.008, 0.405), 0.0035, px));
		o = max(o, max(seg(w, vec2(0.0, 0.405), vec2(0.017, 0.375), 0.0045, px), seg(w, vec2(0.017, 0.375), vec2(0.0, 0.350), 0.0045, px)));
		o = max(o, max(seg(w, vec2(0.0, 0.350), vec2(0.007, 0.335), 0.004, px), seg(w, vec2(0.007, 0.335), vec2(0.0, 0.308), 0.004, px)));
		m = max(m, o * step(f / FIFTH, k));
	}
	// the heavy ring
	k = stage(0.28, 0.42);
	m = max(m, max(line(r - 0.476, 0.0165, px) * (1.0 - 0.75 * line(r - 0.470, 0.0022, px)), max(line(r - 0.448, 0.0035, px), line(r - 0.505, 0.003, px))) * sweep(a, k));
	// what is told about them
	m = max(m, band(a - time * 0.09, r, 0.572, 0.092, 38.0, 3, stage(0.38, 0.62), px));
	k = stage(0.52, 0.66);
	m = max(m, line(r - 0.636, 0.0035, px) * sweep(-a, k));
	if (r > 0.63 && r < 0.77 && k > 0.0) {
		float t = mod(a - time * 0.05 + 10.0 * TAU, TAU / 12.0);
		m = max(m, bar(t, r, 15.0, 0.636, 0.662, 0.0035, px) * k);
		// broken arcs, joined by short bars
		float f = mod(a + time * 0.21 + 10.0 * TAU, FIFTH), g = stage(0.56, 0.74) * 72.0;
		float o = arc(f, r, 0.752, 0.0055, 2.0, 32.0, px);
		o = max(o, arc(f, r, 0.722, 0.0045, 6.0, 26.0, px));
		o = max(o, bar(f, r, 13.0, 0.722, 0.752, 0.006, px));
		o = max(o, arc(f, r, 0.700, 0.0115, 38.0, 60.0, px));
		o = max(o, bar(f, r, 38.6, 0.660, 0.700, 0.007, px));
		o = max(o, arc(f, r, 0.664, 0.0045, 38.0, 45.0, px));
		m = max(m, o * step(degrees(f), g));
	}
	// The verse, in the open between the arcs. The name keeps its place at the top while the signs pass behind it.
	float veil = 0.20 * smoothstep(1.0, 0.85, r) * stage(0.0, 0.5);
	const float MID = 0.850, HIGH = 0.132;
	if (abs(r - MID) < HIGH * 0.5) {
		float half_name = name_wide * HIGH * 0.5, along = a * MID;
		float gap = smoothstep(0.0, 0.03, abs(along) - half_name - 0.035);
		m = max(m, band(a + time * 0.06, r, MID, 0.100, 52.0, 0, stage(0.64, 0.88), px) * gap);
		if (abs(along) < half_name + 0.03) {
			float x = along / half_name * 0.5 + 0.5, v = (r - MID) / HIGH + 0.5;
			float known = stage(0.86, 1.0) * 1.1;
			// still a riddle: signs that keep changing, until the letters come through from left to right
			float cells = max(floor(name_wide), 1.0);
			float riddle = glyph(any_sign(floor(x * cells) + 50.0), vec2(fract(x * cells), (v - 0.5) * 1.3 + 0.5), px / 0.100) * step(0.0, x) * step(x, 1.0);
			float text = x > 0.0 && x < 1.0 ? smoothstep(0.25, 0.65, texture(name_tex, vec2(x, 1.0 - v)).a) : 0.0;
			m = max(m, (x < known - 0.05 ? text : riddle) * stage(0.70, 0.76));
			veil = max(veil, 0.55 * stage(0.70, 0.80));
		}
	}
	// outermost arcs, five times round
	if (r > 0.91) {
		float f = mod(a - time * 0.13 + 10.0 * TAU, FIFTH), g = stage(0.76, 0.94) * 72.0;
		float o = arc(f, r, 0.955, 0.0115 * smoothstep(0.0, 0.30, f), 4.0, 42.0, px);
		o = max(o, arc(f, r, 0.930, 0.003, 12.0, 38.0, px));
		o = max(o, arc(f, r, 1.030, 0.0065, 25.0, 58.0, px));
		o = max(o, bar(f, r, 37.0, 0.955, 1.030, 0.009, px));
		m = max(m, o * step(degrees(f), g));
	}

	float all = m + veil * (1.0 - m);
	// walls and hills in front let the spirit through, paler; the ground at the feet does not count
	float deep = textureLod(depth_tex, SCREEN_UV, 0.0).r;
#if CURRENT_RENDERER == RENDERER_COMPATIBILITY
	deep = deep * 2.0 - 1.0;
#endif
	vec4 d = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, deep, 1.0);
	float ahead = -(VIEW_MATRIX * vec4(v_wp, 1.0)).z + d.z / d.w;
	ALBEDO = mix(SHADE, LIGHT_BLUE, m / max(all, 0.001));
	ALPHA = all * fade * mix(1.0, 0.6, smoothstep(3.6, 5.0, ahead / size));
}
