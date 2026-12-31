shader_type spatial;
// Circle of a spell, engraved on the ground, on water or on a wall (rust/src/ritual.rs). This one calls an ally:
// its square heart holds the QR code of the invitation, and turns into a gate when somebody comes.
render_mode unshaded, blend_mix, cull_disabled, depth_draw_never, depth_test_disabled, shadows_disabled, fog_disabled;
stencil_mode read, compare_not_equal, 2;
#include "runes.gdshaderinc"
uniform sampler2D qr_tex : filter_nearest, repeat_disable;
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
uniform sampler2D screen_tex : hint_screen_texture, filter_linear, repeat_disable;
// the code is there
uniform float qr = 0.0;
// 1 = only shows where the circle would go
uniform float ghost = 0.0;
// falling apart, 0..1
uniform float end = 0.0;
// its mage is far away
uniform float weak = 0.0;
// the heart is an opening
uniform float gate = 0.0;
// somebody is halfway through, at `body`
uniform float rub = 0.0;
uniform vec2 body = vec2(0.0);
// the paint filter runs after this and knows how to leave the code alone
uniform float coded = 1.0;
const float REACH = 2.55;
const float HEART = 1.12;
varying vec2 v_p;
varying vec3 v_wp;

void vertex() {
	v_p = vec2(UV.x - 0.5, 0.5 - UV.y) * 2.0 * REACH;
	v_wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}

float grain(vec2 p) {
	vec2 i = floor(p), f = p - i;
	f = f * f * (3.0 - 2.0 * f);
	float a = i.x + i.y * 57.0;
	return mix(mix(hash(a), hash(a + 1.0), f.x), mix(hash(a + 57.0), hash(a + 58.0), f.x), f.y);
}

// every line of the circle, 0..1
float lines(vec2 p, float px) {
	float r = length(p), a = angle(p), box = max(abs(p.x), abs(p.y));
	// rim, with a row of fine strokes
	float m = max(line(r - 2.42, 0.034, px) * sweep(a, stage(0.0, 0.25)), line(r - 2.33, 0.010, px) * sweep(-a, stage(0.05, 0.3)));
	if (ghost < 0.5) {
		float k = stage(0.12, 0.4);
		if (r > 2.16 && r < 2.28) m = max(m, line((fract((a + time * 0.05) / TAU * 140.0) - 0.5) * TAU / 140.0 * r, 0.013, px) * sweep(a, k));
		m = max(m, max(line(r - 2.12, 0.012, px), line(r - 1.86, 0.012, px)) * sweep(-a, k));
		m = max(m, band(a + time * mix(0.07, 0.5, gate), r, 1.99, 0.205, 61.0, 0, stage(0.25, 0.6), px));
		if (r < 1.88 && box > HEART + 0.06) {
			// two squares turn one way
			m = max(m, star(turn(p, time * mix(0.09, 0.6, gate)), 1.85, 8, 2.0, 0.011, stage(0.35, 0.65), px));
			// half moons on the rim turn the other way
			vec2 h = turn(p, -time * mix(0.13, 0.8, gate));
			float g = floor(angle(h) / TAU * 4.0 + 0.5);
			h = turn(h, g * TAU / 4.0) - vec2(0.0, 1.86);
			float moon = length(h), grow = stage(0.5, 0.75);
			if (moon < 0.34) m = max(m, max(max(line(moon - 0.32 * grow, 0.012, px), line(moon - 0.22 * grow, 0.008, px)), line(moon, 0.045 * grow, px)));
			// a small circle at every corner of the heart
			float eye = length(abs(p) - vec2(1.25)), w = stage(0.6, 0.8);
			if (eye < 0.13) m = max(line(eye - 0.108 * w, 0.012, px), line(eye, 0.045 * w, px));
		}
	}
	// the heart
	float s = stage(0.45, 0.7);
	m = max(m, ghost > 0.5 ? line(box - HEART, 0.012, px) : max(line(box - HEART - 0.05, 0.010, px), line(box - HEART, 0.010, px)) * step(fract(a / TAU + 0.5), s));
	if (box < HEART - 0.03 && ghost < 0.5 && qr < 1.0) {
		float w = stage(0.6, 0.85);
		m = max(m, max(star(turn(p, -time * 0.3), 0.80, 8, 3.0, 0.010, w, px), max(line(r - 0.86, 0.010, px), line(r - 0.36, 0.010, px)) * w) * (1.0 - qr) * (1.0 - gate));
	}
	return m;
}

void fragment() {
	vec2 p = v_p;
	float px = max(length(vec2(dFdx(v_p.x), dFdy(v_p.x))), length(vec2(dFdx(v_p.y), dFdy(v_p.y)))) * 0.8;
	float r = length(p);
	if (r > REACH) discard;
	// it comes apart in flakes, the rim last
	float flake = grain(p * 7.0) * 0.7 + grain(p * 19.0) * 0.3, left = 1.0, ember = 0.0;
	if (end > 0.0) {
		float k = end * 1.5 - r / REACH * 0.4;
		left = smoothstep(k - 0.02, k + 0.02, flake);
		ember = left * (1.0 - smoothstep(k + 0.02, k + 0.16, flake));
		p += (vec2(grain(p * 5.0), grain(p * 5.0 + 40.0)) - 0.5) * end * 0.5;
		r = length(p);
	}
	// the surface heaves around whoever is coming through
	float wave = 0.0;
	if (rub > 0.0) {
		float q = distance(p, body);
		wave = sin(q * 22.0 - time * 17.0) * exp(-q * 1.5) * rub;
		p += normalize(p - body + 1e-4) * wave * 0.05;
	}
	float box = max(abs(p.x), abs(p.y));
	float m = lines(p, px);
	// cut into the surface: the upper lip of every groove throws a shadow
	float groove = ghost > 0.5 ? 0.0 : max(lines(p + vec2(0.022, -0.030), px * 1.6) - m, 0.0);
	float dark_a = (0.78 * groove + 0.14 * (1.0 - smoothstep(2.35, 2.5, r))) * smoothstep(0.0, 0.2, open) * (1.0 - ghost);
	vec3 c = LIGHT_BLUE, dark = SHADE;
	bool square = box < HEART - 0.03 && ghost < 0.5;
	if (square && gate > 0.0) {
		// a shaft of squares that turn as they sink
		float edge = HEART - 0.03, deep = log(edge / max(box, 0.02));
		vec2 q = turn(p, deep * 0.55 - time * 0.25);
		float b2 = max(abs(q.x), abs(q.y));
		float d2 = log(edge / max(b2, 0.02)) * 1.7 + time * 1.3;
		float ring = 1.0 - smoothstep(0.05, 0.16, abs(fract(d2) - 0.5));
		float mist = grain(q * 3.0 / max(b2, 0.12) + time * 2.0);
		float in_ = step(box, edge * gate);
		m = max(m, in_ * (ring * (0.55 + 0.45 * mist) + 0.9 * smoothstep(0.5, 0.0, r) * (0.7 + 0.3 * mist)));
		m = max(m, line(box - edge * gate, 0.02, px) * step(gate, 0.995));
		dark = mix(dark, vec3(0.02, 0.16, 0.34) * (0.6 + 0.8 * mist), in_);
		dark_a = mix(dark_a, 0.93, in_);
	}
	if (rub > 0.0) {
		// friction: a ragged ring that burns round the body, and threads of lightning that run from it
		vec2 q = p - body;
		float d = length(q), a = angle(q), t = floor(time * 24.0);
		float rough = grain(vec2(a * 5.0, t * 3.1)) * 0.16 + grain(vec2(a * 16.0, t * 7.7)) * 0.07;
		m = max(m, rub * (1.0 - smoothstep(0.02, 0.07, abs(d - 0.40 - rough))));
		float ray = floor(a / TAU * 9.0 + 0.5), jag = (grain(vec2(d * 9.0, ray * 13.0 + t)) - 0.5) * 0.35;
		float far = 0.7 + 1.1 * hash(ray + t * 0.37);
		m = max(m, rub * step(0.45, hash(ray * 3.0 + t)) * line((a - ray * TAU / 9.0 + jag / max(d, 0.3)) * d, 0.012, px) * smoothstep(0.38, 0.45, d) * (1.0 - smoothstep(far * 0.8, far, d)));
		m = max(m, 0.5 * max(wave, 0.0) * smoothstep(0.45, 0.7, d));
	}
	// far from its mage it flickers, piece by piece
	float faint = 1.0 - weak * (0.35 + 0.55 * step(0.5, grain(p * 2.2 + floor(time * 9.0) * 3.7)));
	float show = left * faint;
	c = mix(c, vec3(1.3, 2.1, 2.5), max(ember, rub * 0.35));
	m = max(m, ember * 0.8 * step(0.05, m + groove));
	float all = m + dark_a * (1.0 - m);
	// grass and small bumps do not cover it, a hill does
	vec4 d = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, textureLod(depth_tex, SCREEN_UV, 0.0).r, 1.0);
	float ahead = -(VIEW_MATRIX * vec4(v_wp, 1.0)).z + d.z / d.w;
	float clear = 1.0 - smoothstep(0.9, 1.6, ahead);
	ALBEDO = mix(dark, c, m / max(all, 0.001));
	ALPHA = all * show * mix(1.0, 0.55, ghost) * clear;
	if (square && qr > 0.0 && gate <= 0.0 && clear > 0.5) {
		vec2 f = p / (HEART - 0.03) * 0.5 + 0.5;
		f.y = 1.0 - f.y;
		vec2 cell = floor(f * vec2(textureSize(qr_tex, 0)));
		// it settles square by square, and crumbles with the rest
		if (hash(cell.x * 1.7 + cell.y * 57.3) < qr * 1.01 && left > 0.5) {
			// both kinds of squares let the ground through: one as lit glass, the other burnt in
			vec3 under = min(textureLod(screen_tex, SCREEN_UV, 0.0).rgb, vec3(1.0));
			vec3 lit = under * 0.55 + vec3(0.16, 0.42, 0.52), burnt = under * 0.10 + vec3(0.002, 0.006, 0.018);
			vec3 o = min(mix(burnt, lit, texture(qr_tex, f).r), vec3(1.7)) * mix(1.0, faint, 0.4);
			// two below its true value: the brush filter reads that as a pixel not to be touched
			ALBEDO = o - 2.0 * coded;
			ALPHA = 1.0;
		}
	}
}
