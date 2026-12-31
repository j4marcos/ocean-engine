shader_type spatial;
// Circle of a spell laid on the ground, on water or on a wall (rust/src/ritual.rs). This one calls an ally:
// its square heart holds the QR code of the invitation. It hovers a hand above the surface.
render_mode unshaded, blend_mix, cull_disabled, depth_draw_never, depth_test_disabled, shadows_disabled, fog_disabled;
stencil_mode read, compare_not_equal, 2;
#include "runes.gdshaderinc"
uniform sampler2D qr_tex : filter_nearest, repeat_disable;
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
// the code is there
uniform float qr = 0.0;
// 1 = only shows where the circle would go
uniform float ghost = 0.0;
uniform float fade = 1.0;
// concentration broken
uniform float broken = 0.0;
const float REACH = 2.55;
const float HEART = 1.06;
varying vec2 v_p;
varying vec3 v_wp;

void vertex() {
	v_p = vec2(UV.x - 0.5, 0.5 - UV.y) * 2.0 * REACH;
	v_wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

void fragment() {
	vec2 p = v_p;
	float r = length(p), a = angle(p);
	// a broken circle comes apart, ring by ring
	if (broken > 0.0) { float s = floor(r * 3.0); p = turn(p, broken * (hash(s) - 0.5) * 2.5); p *= 1.0 - broken * 0.25 * hash(s + 9.0); r = length(p); a = angle(p); }
	if (r > REACH) discard;
	float px = max(length(vec2(dFdx(v_p.x), dFdy(v_p.x))), length(vec2(dFdx(v_p.y), dFdy(v_p.y)))) * 0.8;
	float box = max(abs(p.x), abs(p.y));
	float m = 0.0, veil = 0.0;
	// rim, with a row of fine strokes
	m = max(line(r - 2.42, 0.034, px) * sweep(a, stage(0.0, 0.25)), line(r - 2.33, 0.010, px) * sweep(-a, stage(0.05, 0.3)));
	if (ghost < 0.5) {
		float k = stage(0.12, 0.4);
		if (r > 2.16 && r < 2.28) m = max(m, line((fract((a + time * 0.05) / TAU * 140.0) - 0.5) * TAU / 140.0 * r, 0.013, px) * sweep(a, k));
		m = max(m, max(line(r - 2.12, 0.012, px), line(r - 1.86, 0.012, px)) * sweep(-a, k));
		m = max(m, band(a + time * 0.07, r, 1.99, 0.205, 61.0, 0, stage(0.25, 0.6), px));
		if (r < 1.88 && box > HEART + 0.06) {
			// two squares turn one way
			vec2 q = turn(p, time * 0.09);
			m = max(m, star(q, 1.85, 8, 2.0, 0.011, stage(0.35, 0.65), px));
			// half moons on the rim turn the other way
			vec2 h = turn(p, -time * 0.13);
			float g = floor(angle(h) / TAU * 4.0 + 0.5);
			h = turn(h, g * TAU / 4.0) - vec2(0.0, 1.86);
			float moon = length(h), grow = stage(0.5, 0.75);
			if (moon < 0.34) { m = max(m, max(max(line(moon - 0.32 * grow, 0.012, px), line(moon - 0.22 * grow, 0.008, px)), line(moon, 0.045 * grow, px))); }
			// a small circle at every corner of the heart
			vec2 c = abs(p) - vec2(1.225);
			float eye = length(c), w = stage(0.6, 0.8);
			if (eye < 0.15) m = max(line(eye - 0.128 * w, 0.012, px), line(eye, 0.05 * w, px));
		}
	}
	// the heart
	float s = stage(0.45, 0.7);
	m = max(m, ghost > 0.5 ? line(box - HEART, 0.012, px) : max(line(box - HEART - 0.05, 0.010, px), line(box - HEART, 0.010, px)) * step(fract(a / TAU + 0.5), s));
	veil = 0.42 * (1.0 - ghost * 0.6) * smoothstep(0.0, 0.2, open);
	vec3 c = LIGHT_BLUE, dark = SHADE;
	if (box < HEART - 0.03 && ghost < 0.5) {
		veil = mix(veil, 0.75, s);
		float in_ = 1.0 - qr;
		float star_ = max(star(turn(p, -time * 0.3), 0.80, 8, 3.0, 0.010, stage(0.6, 0.85), px), max(line(r - 0.86, 0.010, px), line(r - 0.36, 0.010, px)) * stage(0.6, 0.85));
		m = max(m, star_ * in_);
		if (qr > 0.0) {
			vec2 f = p / (HEART - 0.03) * 0.5 + 0.5;
			vec2 n = vec2(textureSize(qr_tex, 0)), cell = floor(vec2(f.x, 1.0 - f.y) * n);
			// it settles square by square
			float there = step(hash(cell.x * 1.7 + cell.y * 57.3), qr * 1.01);
			// averaged over the pixel, so far modules do not shimmer
			float lit = texture(qr_tex, vec2(f.x, 1.0 - f.y)).r;
			m = mix(m, lit, there);
			veil = mix(veil, 1.0, there);
			c = mix(c, vec3(0.62, 1.35, 1.75), there);
			// red below zero tells the brush filter to leave this pixel exactly as it is
			dark = mix(dark, vec3(-0.5, 0.004, 0.02), step(0.99, there));
		}
	}
	c = mix(c, vec3(2.3, 0.45, 0.35), broken);
	float all = m + veil * (1.0 - m);
	// grass and small bumps do not cover it, a hill does
	vec4 d = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, textureLod(depth_tex, SCREEN_UV, 0.0).r, 1.0);
	float ahead = -(VIEW_MATRIX * vec4(v_wp, 1.0)).z + d.z / d.w;
	ALBEDO = mix(dark, c, m / max(all, 0.001));
	ALPHA = all * fade * mix(1.0, 0.55, ghost) * (1.0 - smoothstep(1.2, 2.0, ahead));
}
