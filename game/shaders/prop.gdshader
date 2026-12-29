shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_back;
stencil_mode write, compare_always, 1;
#include "common.gdshaderinc"
uniform float moss = 0.0;
uniform float stroke_tile = 9.0;
uniform float glow_day = 0.0;
// warm street light washing up the walls at night
uniform float town = 0.0;
uniform bool cutaway = false;
// sways like a plant and bends around the wizard
uniform float plant = 0.0;
// shrinks away between .x and .y metres instead of popping
uniform vec2 shrink = vec2(0.0);
// dissolves: visible from .x-.y to .z-.w metres, measured to the object's origin
uniform vec4 band = vec4(0.0);
// inside of a house: lit by its own lamps (local position, reach), hardly by the sky
uniform bool room = false;
// length of a tunnel along local z, lit by a lantern every other bay
uniform float bore = 0.0;
uniform vec4 lamp_a = vec4(0.0);
uniform vec4 lamp_b = vec4(0.0);
varying vec3 wp;
varying vec3 wn;
varying vec3 lp;
varying vec3 ln;
varying float v_vis;
varying float v_tone;
varying float v_id;
varying float v_fade;

void vertex() {
	vec3 o = MODEL_MATRIX[3].xyz;
	float d = distance(o, g_eye);
	v_fade = 1.0;
	if (band.w > 0.0) {
		v_fade = min(smoothstep(band.x, band.y, d + 0.001), 1.0 - smoothstep(band.z, band.w, d));
		if (v_fade <= 0.0) VERTEX = vec3(0.0);
	}
	lp = VERTEX;
	ln = NORMAL;
	if (shrink.y > 0.0) VERTEX *= 1.0 - smoothstep(shrink.x, shrink.y, d);
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	if (plant > 0.0) {
		vec3 k = stir(wp);
		float g = textureLod(g_noise, wp.xz / 70.0 - g_time * vec2(0.13, 0.05), 0.0).r - 0.4;
		wp.xz += (k.xy * 0.8 + vec2(1.0, 0.45) * (g * 0.5 + 0.04 * sin(g_time * 3.0 + o.x * 3.0))) * UV2.y * plant;
		wp.y -= length(k.xy) * 0.35 * UV2.y * plant;
		VERTEX = (inverse(MODEL_MATRIX) * vec4(wp, 1.0)).xyz;
	}
	wn = normalize(MODEL_NORMAL_MATRIX * NORMAL);
	v_id = h1(floor(o.xz));
}

// Painted surface patterns. m: 1 roof tiles, 2 planks, 3 stone blocks, 4 plaster, 5 cloth/rug, 6 shingled thatch
vec3 surface(int m, vec3 alb, vec3 p, vec3 n, vec4 b, vec4 d, float near, float seed) {
	vec3 a = abs(n);
	vec2 q = a.y > 0.8 ? p.xz : (a.x > a.z ? p.zy : p.xy);
	if (m == 1) {
		// slope runs along x: rows of rounded tiles
		vec2 t = vec2(p.z / 0.34, length(vec2(p.x, p.y) - vec2(0.0, 40.0)) / 0.30);
		t.x += 0.5 * mod(floor(t.y), 2.0) + (b.g - 0.5) * 0.16;
		vec2 c = floor(t), f = fract(t);
		float r = h1(c + floor(seed * 91.0));
		float lap = smoothstep(0.0, 0.26, f.y + 0.10 * sin(f.x * 3.14159));
		vec3 tint = mix(vec3(0.80, 0.72, 0.74), vec3(1.22, 1.14, 1.0), r);
		return alb * mix(vec3(1.0), tint * mix(0.68, 1.0, lap), near);
	}
	if (m == 2) {
		bool along = a.y > 0.8;
		vec2 t = along ? vec2(q.x / 0.24, q.y) : vec2(q.x / 0.24, q.y);
		float c = floor(t.x), f = fract(t.x);
		float r = h1(vec2(c, 7.0 + floor(seed * 91.0)));
		float seam = smoothstep(0.0, 0.10, min(f, 1.0 - f));
		float grain = texture(g_brush, vec2(q.y * 0.30 + r * 5.0, q.x * 1.6)).r;
		return alb * mix(1.0, (0.78 + 0.34 * r) * mix(0.62, 1.0, seam) * (0.86 + 0.26 * grain), near);
	}
	if (m == 3) {
		vec2 t = q / vec2(0.78, 0.42);
		t.x += 0.5 * mod(floor(t.y), 2.0) + 0.2 * h1(vec2(floor(t.y), 3.0));
		vec2 c = floor(t), f = fract(t) + (b.rg - 0.5) * 0.12;
		float r = h1(c + 11.0);
		float seam = smoothstep(0.02, 0.13, min(min(f.x, 1.0 - f.x) * 1.8, min(f.y, 1.0 - f.y)));
		return alb * mix(vec3(1.0), mix(vec3(0.80, 0.82, 0.86), vec3(1.14, 1.08, 0.98), r) * mix(0.70, 1.0, seam), near);
	}
	if (m == 4) {
		// rain-washed plaster: grime from the ground and under the eaves, here and there bare brick
		float g = texture(g_noise, q / 7.0 + seed).r;
		alb *= mix(vec3(0.80, 0.77, 0.70), vec3(1.04, 1.03, 1.0), smoothstep(0.0, 1.4, p.y + (g - 0.5) * 2.2));
		float bare = smoothstep(0.755, 0.79, g + 0.10 * (1.0 - smoothstep(0.0, 2.5, p.y))) * near;
		vec2 t = q / vec2(0.30, 0.13);
		t.x += 0.5 * mod(floor(t.y), 2.0);
		vec2 f = fract(t);
		vec3 br = mix(vec3(0.40, 0.20, 0.13), vec3(0.58, 0.33, 0.21), h1(floor(t))) * mix(0.75, 1.0, smoothstep(0.0, 0.16, min(f.x, f.y)));
		return mix(alb, br, bare);
	}
	if (m == 5) {
		vec2 f = abs(fract(q * vec2(2.2, 2.2)) - 0.5);
		float k = smoothstep(0.20, 0.24, f.x + f.y) - smoothstep(0.36, 0.40, f.x + f.y);
		return mix(alb, alb * vec3(1.6, 1.25, 0.7) + 0.02, k * 0.55 * near);
	}
	if (m == 6) {
		// oriental carpet, 16 x 32 m around the origin: borders, medallions, small flowers
		vec2 e = vec2(8.0, 16.0) - abs(p.xz);
		float edge = min(e.x, e.y);
		vec3 red = vec3(0.50, 0.055, 0.05), navy = vec3(0.055, 0.07, 0.19), gold = vec3(0.72, 0.42, 0.16), pink = vec3(0.66, 0.24, 0.20);
		vec2 g = fract(p.xz / 1.1) - 0.5;
		float an = atan(g.y, g.x), r = length(g);
		float flower = 1.0 - smoothstep(0.02, 0.05, r - 0.20 - 0.09 * cos(an * 6.0));
		float vine = 1.0 - smoothstep(0.03, 0.06, abs(sin(p.x * 2.86 + sin(p.z * 2.86) * 1.3)) * 0.35);
		vec3 c = mix(mix(red, pink, vine), gold, flower);
		c = mix(c, navy, flower * (1.0 - smoothstep(0.09, 0.12, r)));
		vec2 md = vec2(p.x, mod(p.z + 5.0, 10.0) - 5.0);
		float ma = atan(md.y, md.x), mr = length(md * vec2(1.0, 0.8)) + 0.10 * cos(ma * 8.0);
		float ring = sin(mr * 3.6);
		if (mr < 3.4) c = mix(mix(navy, red, step(0.0, ring)), gold, smoothstep(0.72, 0.85, abs(ring)));
		if (edge < 2.6) c = mix(navy, gold, max(flower, vine * 0.6));
		if (abs(edge - 2.6) < 0.12 || abs(edge - 0.55) < 0.10) c = gold;
		if (edge < 0.45) c = red * 0.8;
		return a.y > 0.5 ? mix(alb, c, 0.35 + 0.65 * near) : alb;
	}
	if (m == 7) {
		// scrolls cut into the stone, two to a panel, mirrored
		vec2 t = q / 0.95;
		if (a.y < 0.8 && length(p.xz) > 0.0) t.x = q.x / 0.95;
		vec2 c = floor(t), f = fract(t) - 0.5;
		f.x *= mod(c.x + c.y, 2.0) * 2.0 - 1.0;
		float r = length(f), an = atan(f.y, f.x);
		float s = abs(sin(an * 1.0 + r * 17.0)) ;
		float line = (1.0 - smoothstep(0.16, 0.42, s)) * (1.0 - smoothstep(0.44, 0.50, r));
		float lit = smoothstep(0.55, 0.9, s) * (1.0 - smoothstep(0.44, 0.50, r));
		float frame = 1.0 - smoothstep(0.02, 0.05, 0.5 - max(abs(f.x), abs(f.y)));
		return alb * mix(1.0, (1.0 - 0.48 * line - 0.30 * frame) * (1.0 + 0.12 * lit), near);
	}
	return alb;
}

void fragment() {
	if (faded(FRAGCOORD.xy, v_fade)) discard;
	if (cutaway && brushed_out(FRAGCOORD.xy, see_through(wp, CAMERA_POSITION_WORLD))) discard;
	vec3 a = abs(wn);
	vec2 uv = a.y > 0.75 ? wp.xz : (a.x > a.z ? wp.yz : wp.yx);
	float dist = distance(wp, CAMERA_POSITION_WORLD);
	vec4 b = brush_lod(g_brush, uv, dist, room ? 3.0 : stroke_tile);
	vec4 d = brush_lod(g_dabs, uv + wp.y, dist, room ? 3.0 : 9.0);
	int m = int((1.0 - COLOR.a) * 10.0 + 0.5);
	vec3 alb = COLOR.rgb;
	if (town > 0.0) {
		alb *= mix(vec3(1.0), mix(vec3(0.72, 0.75, 0.80), vec3(1.08, 1.01, 0.92), v_id), town);
		if (m == 1 && town < 0.9) {
			// roofs: some slate, some ochre, most terracotta
			float k = fract(v_id * 13.0);
			float q = fract(v_id * 37.0);
			alb = k > 0.84 ? vec3(0.13, 0.19, 0.26) : (k > 0.62 ? alb * vec3(0.95, 1.5, 1.4) : (k > 0.45 ? alb * vec3(0.62, 0.66, 0.8) : alb));
			alb *= mix(vec3(0.72, 0.78, 0.9), vec3(1.06, 1.1, 1.0), q);
		}
	}
	if (m > 0) alb = surface(m, alb, lp, ln, b, d, 1.0 - smoothstep(18.0, 80.0, dist), v_id);
	// hue wanders inside every wash: warm where paint is thick, cool where it is thin
	alb *= mix(vec3(0.86, 0.90, 0.97), vec3(1.10, 1.05, 0.95), b.r * 0.65 + d.g * 0.35);
	float moss_lit = 0.0;
	if (moss > 0.0) {
		float t = smoothstep(0.0, 0.30, wn.y + (d.r - 0.5) * 0.7 - 0.05) * moss;
		alb = mix(alb, mix(vec3(0.07, 0.21, 0.05), vec3(0.30, 0.48, 0.085), smoothstep(0.25, 0.85, d.g * 0.5 + b.r * 0.5)), t);
		// pools of light that the canopy lets through
		moss_lit = t * old_forest(wp.xz) * (1.0 - g_night) * smoothstep(0.50, 0.62, texture(g_noise, wp.xz / 60.0 + 0.3).g * 0.75 + d.r * 0.32) * smoothstep(0.1, 0.6, wn.y);
	}
	ALBEDO = mix(dusk(alb), alb, room ? 1.0 : max(town, glow_day));
	// flames and lanterns that never go out
	float always = step(1.7, UV2.x) * step(glow_day, 0.0);
	float on = step(0.25, fract(v_id * 7.0 + floor(wp.y * 0.37) * 0.37 + floor(dot(wp.xz, vec2(0.31, 0.17))) * 0.23));
	float g = UV2.x * max(g_night, glow_day);
	EMISSION = g * (glow_day > 0.0 ? COLOR.rgb * 0.75 : vec3(2.4, 1.25, 0.45) * on);
	EMISSION += alb * vec3(1.25, 0.70, 0.30) * town * smoothstep(0.35, 1.0, g_night) * (0.68 + 0.32 * smoothstep(0.35, 0.65, b.r));
	EMISSION += moss_lit * mix(vec3(0.16, 0.42, 0.03), vec3(0.62, 0.74, 0.08), b.r);
	EMISSION = mix(EMISSION, COLOR.rgb * min(UV2.x, 2.2), always);
	float dark = 0.0;
	if (bore > 0.0) {
		dark = smoothstep(1.0, 16.0, min(lp.z, bore - lp.z)) * step(lp.y, 7.4);
		float z = lp.z - 0.6, k = abs(mod(z + 8.0, 16.0) - 8.0);
		float w = 1.0 - length(vec2(k, (lp.y - 2.7) * 0.7)) / 8.5 + (b.r - 0.5) * 0.12;
		EMISSION += alb * dark * (vec3(0.16, 0.13, 0.14) + vec3(1.15, 0.62, 0.28) * (smoothstep(0.10, 0.22, w) * 0.35 + smoothstep(0.38, 0.50, w) * 0.4 + smoothstep(0.66, 0.76, w) * 0.4));
	}
	if (room) {
		// hearth and candles: three flat rings of warm light with a brushed border
		vec3 q = lp;
		vec3 la = lamp_a.xyz - q, lb = lamp_b.xyz - q;
		float fl = 1.0 + 0.05 * sin(g_time * 9.0 + v_id * 50.0) + 0.04 * sin(g_time * 14.3);
		float ka = max(1.0 - length(la) / (lamp_a.w * fl), 0.0) * (0.55 + 0.45 * dot(normalize(la), ln));
		float kb = max(1.0 - length(lb) / (lamp_b.w * fl), 0.0) * (0.55 + 0.45 * dot(normalize(lb), ln));
		float k = ka + kb + (b.r - 0.5) * 0.10;
		float w = smoothstep(0.08, 0.22, k) * 0.40 + smoothstep(0.28, 0.42, k) * 0.45 + smoothstep(0.52, 0.66, k) * 0.45;
		EMISSION = alb * (vec3(0.30, 0.20, 0.16) + vec3(1.30, 0.74, 0.36) * w) + UV2.x * COLOR.rgb;
	}
	NORMAL = (VIEW_MATRIX * vec4(wn, 0.0)).xyz;
	v_tone = b.r;
	v_vis = sun_vis(wp + wn * 2.0);
	ROUGHNESS = room ? 0.0 : 1.0 - dark;
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
void light() {
	if (LIGHT_IS_DIRECTIONAL) {
		float at = smoothstep(0.35, 0.65, ATTENUATION);
		vec3 t = toon(dot(NORMAL, LIGHT), v_tone, v_vis * at);
		// indoors the sky does not reach: only the sun through door and windows counts
		DIFFUSE_LIGHT += max(t - g_shade_col * 0.80 * (1.0 - ROUGHNESS), 0.0);
	} else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * smoothstep(0.0, 0.3, dot(NORMAL, LIGHT)) * 0.35;
}
