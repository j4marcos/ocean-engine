shader_type spatial;
// Halo of a wizard, seen only with the arcane sight (rust/src/aura.rs): flat, as in old religious paintings.
// A gilded nimbus behind the head, and behind the body a magic circle with the name at the top.
// It is drawn behind every figure: the stencil says where wizards are.
render_mode unshaded, blend_mix, cull_disabled, depth_draw_never, depth_test_disabled, shadows_disabled, fog_disabled;
stencil_mode read, compare_not_equal, 2;
uniform sampler2D atlas : filter_linear_mipmap, repeat_disable;
uniform sampler2D name_tex : filter_linear, repeat_disable;
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
uniform int signs[256];
// where each writing begins and how long it is: verse, trigrams and elements, stars, what is told about them
uniform vec2 span[4];
uniform int live_len = 1;
// width of the name, in squares as tall as its band
uniform float name_cells = 3.0;
// middle of the head, from the middle of the circle, in the world
uniform vec3 head = vec3(0.0, 0.8, 0.0);
uniform float size = 1.0;
uniform float open = 0.0;
uniform float time = 0.0;
// 1 = without the star and the inner circles, 2 = only the name
uniform float few = 0.0;

const float REACH = 2.75;
const vec3 GOLD = vec3(2.5, 1.75, 0.62);
const vec3 DEEP = vec3(2.0, 1.02, 0.20);
const vec3 BLUE = vec3(0.45, 1.45, 2.5);
varying vec2 v_p;
varying flat vec2 v_head;
varying vec3 v_wp;

void vertex() {
	vec3 right = INV_VIEW_MATRIX[0].xyz, up = INV_VIEW_MATRIX[1].xyz;
	v_p = (UV - 0.5) * 2.0 * REACH;
	v_head = vec2(dot(head, right), dot(head, up)) / size;
	v_wp = NODE_POSITION_WORLD + (right * v_p.x + up * v_p.y) * size;
	POSITION = PROJECTION_MATRIX * VIEW_MATRIX * vec4(v_wp, 1.0);
}

vec2 turn(vec2 p, float a) { return vec2(p.x * cos(a) - p.y * sin(a), p.x * sin(a) + p.y * cos(a)); }
// a line never gets thinner than the brush can keep; it pales instead
float line(float d, float w, float px) { float k = max(w, px * 0.75); return (1.0 - smoothstep(k - px * 0.5, k + px * 0.5, abs(d))) * min(1.0, w / px * 1.8 + 0.25); }
float glyph(int id, vec2 f, float px) {
	if (id < 0 || f.x < 0.0 || f.x > 1.0 || f.y < 0.0 || f.y > 1.0) return 0.0;
	vec2 grid = vec2(textureSize(atlas, 0)) / 72.0;
	vec2 uv = (vec2(float(id % 16), float(id / 16)) + clamp(vec2(f.x, 1.0 - f.y), 0.01, 0.99)) / grid;
	// the brush filter would eat thin strokes: ink them heavier
	return smoothstep(0.16, 0.56, textureGrad(atlas, uv, vec2(px, 0.0) / grid, vec2(0.0, px) / grid).r);
}
// a band of n signs, tops outward; a = clockwise from the top
float band(float a, float r, float mid, float h, float n, int text, float px) {
	float v = (r - mid) / h + 0.5;
	if (v < 0.0 || v > 1.0) return 0.0;
	float u = fract(a / TAU) * n;
	int len = int(span[text].y);
	return glyph(signs[int(span[text].x) + int(floor(u)) % len], vec2(fract(u), v), px / h);
}
// chords that join every k-th of n points on a circle
float star(vec2 p, float radius, int n, float k, float w, float px) {
	float o = 0.0, d = radius * cos(PI * k / float(n)), half_len = radius * sin(PI * k / float(n));
	for (int i = 0; i < n; i++) {
		vec2 q = turn(p, (float(i) + k * 0.5) * TAU / float(n));
		if (abs(q.x) < half_len) o = max(o, line(q.y - d, w, px));
	}
	return o;
}
// each circle draws itself, one after the other
float shown(float late, float a) { return step(fract(a / TAU + 0.5), smoothstep(late, late + 0.6, open) * 1.001); }

void fragment() {
	// where only the name is left, it comes down to just above the head
	vec2 p = v_p + vec2(0.0, 1.15 * smoothstep(1.0, 2.0, few));
	float r = length(p);
	if (r > REACH + 1.2) discard;
	float px = length(vec2(dFdx(p.x), dFdy(p.x)));
	float a = atan(p.x, p.y);
	float full = 1.0 - clamp(few, 0.0, 1.0), some = 1.0 - clamp(few - 1.0, 0.0, 1.0);
	// strongest mark wins: c = its colour
	float m = 0.0;
	vec3 c = GOLD;
	// a breath of shade over what lies behind, so that halos in a row do not tangle
	float veil = r < 1.82 ? 0.22 * (1.0 - clamp(few, 0.0, 1.0)) * smoothstep(0.2, 0.8, open) : 0.0;

	// Band of the name: r 1.82 to 2.14. The name sits at the top; what is told about them follows, clockwise.
	float mid = 1.98, h = 0.27, n = 45.0;
	float s0 = shown(0.0, a);
	float cell = TAU * mid / n;
	float u = a / TAU * n, half_name = name_cells * 0.38 / cell * 0.5;
	float in_band = step(1.82, r) * step(r, 2.14) * s0;
	bool name = in_band > 0.0 && abs(u) < half_name + 0.6;
	float name_on = smoothstep(0.35, 0.8, open);
	if (name) {
		veil = 0.88 * name_on;
		vec2 q = vec2(u / half_name * 0.5 + 0.5, 0.5 - (r - mid) / 0.38);
		if (q.x > 0.0 && q.x < 1.0 && q.y > 0.0 && q.y < 1.0) m = texture(name_tex, q).a * name_on;
	} else if (in_band > 0.0) {
		veil = 0.42 * some;
		float w = (u < 0.0 ? u + n : u) - half_name - 0.6;
		int room = int(n - half_name * 2.0 - 1.2), k = int(floor(w));
		if (k < room) m = glyph(signs[int(span[3].x) + k % max(live_len, 1)], vec2(fract(w), (r - mid) / (h * 0.86) + 0.5), px / h) * some;
		c = BLUE;
	}
	float gild = max(line(r - 2.16, 0.016, px), line(r - 1.80, 0.010, px)) * s0;
	gild *= max(some, step(abs(u), half_name + 0.6));
	// small crosses the name between two bars
	gild = max(gild, line((abs(u) - half_name - 0.6) * cell, 0.010, px) * in_band * name_on);

	// Rays of a gilded glory, long and short.
	float t = (r - 2.20) / 0.46;
	if (t > 0.0 && t < 1.0 && some > 0.0) {
		float k = a / TAU * 48.0 + 0.5, id = floor(k);
		float reach = mod(id, 4.0) == 0.0 ? 1.0 : (mod(id, 2.0) == 0.0 ? 0.62 : 0.34);
		reach *= smoothstep(0.35, 1.0, open) * (0.94 + 0.06 * sin(time * 1.3 + id * 1.7));
		float ray = line((fract(k) - 0.5) * TAU / 48.0 * r, 0.030 * max(1.0 - t / reach, 0.0), px) * step(t, reach) * some;
		if (ray > gild) { gild = ray; }
	}

	if (full > 0.0) {
		// ticks, as punched into gold leaf
		if (r > 1.70 && r < 1.77) gild = max(gild, line((fract(a / TAU * 120.0) - 0.5) * TAU / 120.0 * r, 0.008, px) * full * shown(0.1, a));
		gild = max(gild, line(r - 1.67, 0.008, px) * full * shown(0.1, a));
		// the verse turns slowly between its two circles
		float ve = band(a + time * 0.05, r, 1.57, 0.155, 64.0, 0, px) * full * shown(0.15, a);
		if (ve > m) { m = ve; c = BLUE; }
		gild = max(gild, line(r - 1.47, 0.010, px) * full * shown(0.2, a));
		// eight-pointed star, the other way round, with a trigram at every point
		float grow = smoothstep(0.3, 0.9, open);
		vec2 q = turn(p, time * 0.035);
		float medal = 1e3;
		if (r > 1.0 && r < 1.5) {
			float qa = atan(q.x, q.y);
			float id = floor(qa / TAU * 8.0 + 0.5);
			vec2 e = turn(q, id * TAU / 8.0) - vec2(0.0, 1.27);
			medal = length(e);
			if (medal < 0.185) {
				veil = max(veil, 0.6 * full * grow);
				float tri = glyph(signs[int(span[1].x) + (int(id) + 8) % 8 * 3], e / 0.23 + 0.5, px / 0.23) * full * grow;
				if (tri > m) { m = tri; c = GOLD; }
			}
			gild = max(gild, line(medal - 0.185, 0.010, px) * full * grow);
		}
		if (medal > 0.185 && r < 1.3) {
			float st = max(star(q, 1.27 * grow, 8, 3.0, 0.009, px), star(q, 1.27 * grow, 8, 2.0, 0.005, px) * 0.8) * full;
			if (st > m) { m = st; c = BLUE; }
		}
		// the houses of the moon, close to the body
		float lu = band(a - time * 0.04, r, 0.80, 0.165, 28.0, 2, px) * full * shown(0.3, a);
		if (r > 0.70 && r < 0.90) { m = lu; c = GOLD; veil = max(veil, 0.7 * full * grow); }
		gild = max(gild, max(line(r - 0.90, 0.009, px), line(r - 0.70, 0.006, px)) * full * shown(0.3, a));
	}
	if (gild > m) { m = gild; c = GOLD; }

	// Nimbus: rays engraved in gold leaf, a rim of beads. It lies over the circle.
	vec2 e = v_p - v_head;
	float er = length(e), ea = atan(e.x, e.y), big = max(0.58 / size, 0.15) * smoothstep(0.1, 0.7, open);
	if (er < big + 0.02 && !name) {
		float q = er / max(big, 0.01);
		float rim = max(line(er - big, 0.029 * big, px), line(er - big * 0.80, 0.014 * big, px));
		vec2 bead = vec2((fract(ea / TAU * 36.0) - 0.5) * TAU / 36.0 * er, er - big * 0.90);
		rim = max(rim, 1.0 - smoothstep(0.034 * big - px * 0.5, 0.034 * big + px * 0.5, length(bead)));
		// strokes swell toward the rim, every other one short
		float k = ea / TAU * 72.0, id = floor(k);
		float from = mod(id, 2.0) == 0.0 ? 0.25 : 0.52;
		float ray = q < 0.77 && q > from ? line((fract(k) - 0.5) * TAU / 72.0 * er, (0.022 * smoothstep(from, 0.77, q) + 0.004) * big, px) : 0.0;
		m = max(rim, ray);
		c = rim >= ray ? GOLD : DEEP;
		veil = 0.62;
	}

	float all = m + veil * (1.0 - m);
	// walls and hills in front let the spirit through, paler; the ground at the feet does not count
	vec4 d = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, textureLod(depth_tex, SCREEN_UV, 0.0).r, 1.0);
	float ahead = -(VIEW_MATRIX * vec4(v_wp, 1.0)).z + d.z / d.w;
	float fade = mix(1.0, 0.6, smoothstep(3.6, 5.0, ahead / size)) * smoothstep(0.6, 1.8, distance(v_wp, CAMERA_POSITION_WORLD));
	ALBEDO = mix(vec3(0.015, 0.022, 0.075), c, m / max(all, 0.001));
	ALPHA = all * fade * smoothstep(0.0, 0.1, open);
}
