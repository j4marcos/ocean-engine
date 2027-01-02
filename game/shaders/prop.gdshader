shader_type spatial;
#ifdef FAR
render_mode unshaded, cull_back;
#else
render_mode ambient_light_disabled, specular_disabled, cull_back;
#endif
stencil_mode write, compare_always, 1;
#include "common.gdshaderinc"
#ifdef PHONE
#ifndef FAR
#include "coats.gdshaderinc"
#endif
#endif
// painted materials, one per layer (canvas.rs). rgb: colour times two, a: relief or cut-out
#ifdef PHONE
global uniform sampler2DArray g_paint : repeat_enable, filter_linear_mipmap;
#else
global uniform sampler2DArray g_paint : repeat_enable, filter_linear_mipmap_anisotropic;
#endif
uniform float moss = 0.0;
uniform float stroke_tile = 9.0;
uniform float glow_day = 0.0;
// warm street light washing up the walls at night
uniform float town = 0.0;
uniform bool cutaway = false;
// sways like a plant and bends around the wizard
uniform float plant = 0.0;
// is painted away, dab by dab, between .x and .y metres instead of popping
uniform vec2 shrink = vec2(0.0);
// dissolves: visible from .x-.y to .z-.w metres, measured to the object's origin
uniform vec4 band = vec4(0.0);
// inside of a house: lit by its own lamps (local position, reach), hardly by the sky
uniform bool room = false;
#ifdef FAR
// many houses poured into one mesh: CUSTOM0 says where each of them stands (engine.rs, raise_skyline)
uniform bool merged = false;
#endif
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
varying float v_low;
// how awake this quarter of the city is at night
varying float v_wake;
varying float v_fade;
varying vec2 v_uv;
#ifdef PHONE
varying mediump float v_sun;
varying mediump vec4 v_air;
// what does not change over a face is settled once per corner: its own colour, in the shade and what the sun adds
varying mediump vec3 v_col;
varying mediump vec3 v_shade;
varying mediump vec3 v_light;
varying mediump float v_k;
varying flat int v_m;
// layer of g_paint and size of its picture, see LAYER and SPAN
varying flat vec2 v_lay;
// below this, moss is left out from afar
const float THIN = 0.2;
#ifdef SOLID
varying mediump vec3 v_warm;
#endif
// the picture of a whole wall (facade.rs) says by its relief where there is glass
float glazed(float relief) { return v_m > 22 ? 1.0 - smoothstep(0.16, 0.34, relief) : 1.0; }
vec3 window(float w, vec3 col, vec3 at, float id, float wake) {
	if (w > 1.7 && glow_day <= 0.0) return col * min(w, 2.2);
	float on = step(mix(0.86, 0.25, wake), fract(id * 7.0 + floor(at.y * 0.37) * 0.37 + floor(dot(at.xz, vec2(0.31, 0.17))) * 0.23));
	return w * max(g_night, glow_day) * (glow_day > 0.0 ? col * 0.75 : vec3(2.4, 1.25, 0.45) * on);
}
#endif

// Layer and size in metres for each surface number of mesh.rs; size 0 = the uv already counts layers.
const float LAYER[25] = {-1.0, 0.0, 3.0, 5.0, 6.0, -1.0, -1.0, -1.0, 0.0, 1.0, 2.0, 4.0, 8.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 9.0, 7.0, 5.0, 16.0, 17.0, 18.0};
const float SPAN[25] = {0.0, 2.6, 2.0, 2.8, 5.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 3.4, 2.0, 0.0, 0.0, 0.0, 0.0};

// The colour a house was given: tiles, slate, plaster and timber differ from one to the next.
vec3 livery(int m, vec3 col, vec2 p, out float roof) {
	vec3 alb = col;
	if (town > 0.0) {
		alb *= mix(vec3(1.0), mix(vec3(0.74, 0.76, 0.80), vec3(1.04, 1.0, 0.93), v_id), town);
		if ((m == 1 || m == 8) && town < 0.9) {
			// roofs: terracotta, old brown, sand, and here and there slate
			float k = fract(v_id * 13.0);
			float q = fract(v_id * 37.0);
			alb = k > 0.88 ? vec3(0.15, 0.24, 0.29) : (k > 0.66 ? alb * vec3(0.92, 1.42, 1.55) : (k > 0.40 ? alb * vec3(0.66, 0.74, 0.86) : alb));
			// sand and brown rule the lower town, red is for the few
			if (v_low > 0.5 && k <= 0.88 && fract(v_id * 71.0) < 0.82) alb = mix(vec3(0.30, 0.205, 0.125), vec3(0.47, 0.345, 0.20), fract(v_id * 29.0));
			alb *= mix(vec3(0.80, 0.84, 0.92), vec3(1.06, 1.08, 1.0), q);
		}
		if (m == 4 || m > 22) alb *= mix(vec3(1.0), fract(v_id * 23.0) > 0.72 ? vec3(1.0, 0.86, 0.66) : (fract(v_id * 23.0) > 0.5 ? vec3(0.90, 0.95, 0.97) : vec3(1.0)), town);
		// timber of one house: chestnut, silver grey, or tarred nearly black
		if (m == 11) { float k = fract(v_id * 53.0); alb *= k < 0.42 ? vec3(1.22, 0.98, 0.76) : (k < 0.80 ? vec3(1.06, 1.12, 1.16) : vec3(0.46, 0.44, 0.47)); }
	}
	// the castle city wears the orange tiles of the first version, every roof a little lighter or older than the next
	roof = town > 0.0 && town < 0.9 && m == 8 && distance(p, CITY_C) < 760.0 ? 1.0 : 0.0;
	if (roof > 0.0) {
		float k = fract(v_id * 37.0);
		alb = col * vec3(1.55, 1.42, 1.30) * mix(vec3(0.80, 0.76, 0.78), vec3(1.10, 1.12, 1.02), k) * (fract(v_id * 13.0) > 0.8 ? vec3(0.84, 0.86, 0.95) : vec3(1.0));
	}
	// and here and there a blue one: slate houses, and one tiled roof in eight
	if (town > 0.0 && town < 0.9 && distance(p, CITY_C) < 760.0 && (m == 9 || m == 8 && fract(v_id * 13.0) > 0.88)) {
		roof = 0.0;
		alb = vec3(0.095, 0.205, 0.330) * mix(0.82, 1.15, fract(v_id * 37.0));
	}
	return alb;
}

void vertex() {
	vec3 o = MODEL_MATRIX[3].xyz;
#ifdef FAR
	if (merged) o = CUSTOM0.xyz;
#endif
	float d = distance(o, g_eye);
	v_fade = 1.0;
	float there = d;
	if (band.w > 0.0) {
#ifdef PHONE
		d *= own_way(o.xz);
#endif
		v_fade = min(smoothstep(band.x, band.y, d + 0.001), 1.0 - smoothstep(band.z, band.w, d));
#ifdef PHONE
		// both versions cost while they change places: a short stretch of the way is enough
		v_fade = clamp(v_fade * 2.2 - 0.6, 0.0, 1.0);
#endif
	}
	if (shrink.y > 0.0) v_fade = min(v_fade, 1.0 - smoothstep(shrink.x, shrink.y, there));
	if (v_fade <= 0.0) VERTEX = vec3(0.0);
	lp = VERTEX;
#ifdef FAR
	if (merged) lp.y -= o.y;
#endif
	v_uv = UV;
	ln = NORMAL;
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
#ifdef PHONE
	// a version that is not on show costs its corners no more than this
	if (v_fade > 0.0) {
#endif
	if (plant > 0.0) {
		vec3 k = stir(wp);
		float g = textureLod(g_noise, wp.xz / 70.0 - g_time * vec2(0.13, 0.05), 0.0).r - 0.4;
		wp.xz += (k.xy * 0.8 + vec2(1.0, 0.45) * (g * 0.5 + 0.04 * sin(g_time * 3.0 + o.x * 3.0))) * UV2.y * plant;
		wp.y -= length(k.xy) * 0.35 * UV2.y * plant;
		VERTEX = (inverse(MODEL_MATRIX) * vec4(wp, 1.0)).xyz;
	}
	wn = normalize(MODEL_NORMAL_MATRIX * NORMAL);
	v_id = h1(floor(o.xz));
	// lower town of the castle city
	v_low = step(distance(o.xz, CITY_C), 760.0) * step(0.35 * h1(floor(o.zx)) + 0.75, distance(o.xz, CITY_C) / 260.0);
	v_wake = g_night > 0.01 && distance(o.xz, CITY_C) < 760.0 && town < 0.9 ? smoothstep(0.42, 0.60, textureLod(g_noise, o.xz / 210.0, 0.0).r + 0.10 * v_id) : 1.0;
#ifdef PHONE
	v_m = int((1.0 - COLOR.a) * 25.0 + 0.5);
	v_lay = vec2(LAYER[v_m], SPAN[v_m]);
	float roof;
	vec3 alb = livery(v_m, COLOR.rgb, wp.xz, roof);
	// wood bleached by the sky, soot and lichen, damp at the foot: all as they are on the whole
	if (v_m == 11) { float l = dot(alb, vec3(0.3, 0.55, 0.15)); alb = mix(alb, vec3(l) * vec3(1.16, 1.14, 1.10), smoothstep(0.1, 0.9, dot(ln, vec3(0.35, 0.55, 0.75))) * 0.55); }
	if (v_m == 1 || v_m == 3 || v_m == 4 || v_m >= 8 && v_m <= 10 || v_m >= 19) {
		bool lies = ln.y > 0.3;
		alb *= mix(vec3(1.0), lies ? vec3(0.70, 0.80, 0.70) : vec3(0.62, 0.64, 0.68), 0.30);
		if (town > 0.0 && !lies) alb *= mix(vec3(0.95, 0.94, 0.93), vec3(0.72, 0.79, 0.71), smoothstep(1.5, 0.1, lp.y));
	}
	alb *= vec3(0.985, 0.985, 0.975);
	vec3 more = vec3(0.0);
	if (town > 0.0) {
		more = vec3(1.25, 0.70, 0.30) * town * mix(0.22, 1.1, v_wake) * smoothstep(0.35, 1.0, g_night) * 0.84;
		more += vec3(0.045, 0.075, 0.115) * (1.0 - abs(ln.y)) * smoothstep(14.0, 0.0, lp.y) * (1.0 - g_night);
	}
	vec3 seen = mix(dusk(alb), alb, max(max(town > 0.0 ? 0.35 : 0.0, 0.85 * roof * (1.0 - g_night)), glow_day));
	v_col = alb;
	v_k = dot(wn, g_sun_dir) * 0.5 + 0.5;
	// moss is laid on in the pixel, so there these two are only the light
	v_shade = moss > THIN ? g_shade_col : seen * g_shade_col + alb * more;
	v_light = moss > THIN ? g_sun_col - g_shade_col : seen * (g_sun_col - g_shade_col);
#ifdef SOLID
#ifdef FAR
	// one colour for each face: whatever the painted version lays on in the pixel is settled here
	v_warm = vec3(0.0);
	if (moss > 0.0) {
		float grows = smoothstep(0.0, 0.30, wn.y + (h1(floor(wp.xz * 0.7)) - 0.5) * 0.4) * moss;
		alb = dusk(mix(alb, vec3(0.19, 0.36, 0.07), grows));
		v_shade = alb * g_shade_col;
		v_light = alb * (g_sun_col - g_shade_col);
		v_warm = grows * old_forest(wp.xz) * (1.0 - g_night) * smoothstep(0.1, 0.6, wn.y) * smoothstep(0.46, 0.60, textureLod(g_noise, wp.xz / 60.0 + 0.3, 0.0).g) * vec3(0.36, 0.55, 0.05);
	}
	if (UV2.x > 0.0) v_warm += window(UV2.x, COLOR.rgb, wp, v_id, v_wake);
#endif
#endif
	v_sun = sun_vis(wp + wn * 2.0);
	v_air = air(wp, CAMERA_POSITION_WORLD);
	}
#endif
}

#ifdef PHONE
// Colour and relief at one reading, for whatever is farther than a stone's throw. False: a hole in the paint.
bool plain_paint(vec3 at, vec3 p, vec3 n, vec2 uv, int m, float id, mediump vec3 col, float up, float lamp, vec3 own, out mediump vec3 paint, out mediump vec3 glow, out mediump float tone) {
	paint = vec3(1.0);
	glow = vec3(0.0);
	tone = 0.5;
	if (lamp > 0.0) glow = window(lamp, own, at, id, v_wake);
	if (v_lay.x >= 0.0) {
		vec2 q = uv;
		if (v_lay.y > 0.0) q = (m == 1 ? vec2(p.z, length(vec2(p.x, p.y - 40.0))) : (n.y > 0.75 ? p.xz : vec2(n.x > n.z ? p.z : p.x, -p.y))) / v_lay.y + id * 7.0;
		mediump vec4 t = texture(g_paint, vec3(q, v_lay.x));
#if !defined(FAR) || defined(HOLES)
		if (m >= 15 && m <= 18) { if (t.a < 0.3) return false; }
		else
#endif
		tone = mix(0.5, t.a, 0.65);
		paint = t.rgb * 2.0;
		glow *= glazed(t.a);
	}
#if !defined(FAR) || defined(MOSSY)
	if (moss > THIN) {
		mediump vec4 b = texture(g_brush, (n.y > 0.75 ? at.xz : vec2(at.x + at.z, at.y)) / (stroke_tile * 2.0));
		mediump float t = smoothstep(0.0, 0.30, up + (b.g - 0.5) * 0.7 - 0.05) * moss;
		paint = dusk(mix(paint * col, mix(vec3(0.07, 0.21, 0.05), vec3(0.30, 0.48, 0.085), smoothstep(0.25, 0.85, b.r)), t));
		tone = b.r;
		mediump float lit = t * old_forest(at.xz) * (1.0 - g_night) * smoothstep(0.1, 0.6, up);
		if (lit > 0.0) glow += lit * smoothstep(0.50, 0.62, texture(g_noise, at.xz / 60.0 + 0.3).g * 0.75 + b.g * 0.32) * mix(vec3(0.16, 0.42, 0.03), vec3(0.62, 0.74, 0.08), b.r);
	}
#endif
	return true;
}
#endif

// Flowers on curling stems, staggered rows of size s.
vec3 sprigs(vec2 p, float s, vec3 ground, vec3 stem, vec3 petal, vec3 heart) {
	vec2 q = p / s;
	float line = abs(sin(3.14159 * (q.x + 0.32 * sin(q.y * 3.14159) + 0.10 * sin(q.y * 9.42))));
	float leaf = abs(sin(q.y * 6.28318)) * 0.16;
	vec3 c = mix(ground, stem, (1.0 - smoothstep(0.07 + leaf, 0.13 + leaf, line)) * 0.75);
	q.x += 0.5 * mod(floor(q.y), 2.0);
	vec2 f = fract(q) - 0.5;
	float r = length(f), an = atan(f.y, f.x) + floor(q.y);
	c = mix(c, petal, 1.0 - smoothstep(0.0, 0.03, r - 0.27 * (0.66 + 0.34 * abs(cos(an * 3.0)))));
	return mix(c, heart, 1.0 - smoothstep(0.08, 0.11, r));
}

// Patterns that are drawn rather than painted. m: 5 cloth/rug, 6 carpet, 7 carved stone
vec3 surface(int m, vec3 alb, vec3 p, vec3 n, float near) {
	vec3 a = abs(n);
	vec2 q = a.y > 0.8 ? p.xz : (a.x > a.z ? p.zy : p.xy);
	if (m == 5) {
		vec2 f = abs(fract(q * vec2(2.2, 2.2)) - 0.5);
		float k = smoothstep(0.20, 0.24, f.x + f.y) - smoothstep(0.36, 0.40, f.x + f.y);
		return mix(alb, alb * vec3(1.6, 1.25, 0.7) + 0.02, k * 0.55 * near);
	}
	if (m == 6) {
		// old woven carpet, 16 x 32 m around the origin: borders, three pointed medallions, small flowers on stems
		vec2 e = vec2(8.0, 16.0) - abs(p.xz);
		float edge = min(e.x, e.y);
		const vec3 madder = vec3(0.30, 0.036, 0.034), navy = vec3(0.030, 0.045, 0.105), gold = vec3(0.50, 0.31, 0.13), rose = vec3(0.44, 0.15, 0.115), cream = vec3(0.60, 0.47, 0.31);
		vec3 c = sprigs(p.xz, 0.46, madder, rose * 0.62, mix(rose, gold, 0.35), navy);
		vec2 md = vec2(p.x, mod(p.z + 5.2, 10.4) - 5.2);
		float ma = atan(md.y, md.x);
		// lobed almond: its rim, a dark field, a pale heart
		float mr = abs(md.x) * 1.05 + abs(md.y) * 0.72 - 0.22 * abs(cos(ma * 8.0)) + 0.18 * length(md);
		if (mr < 3.9) c = sprigs(p.xz + 0.31, 0.50, navy, gold * 0.7, rose, cream);
		if (mr < 1.75) c = sprigs(p.xz, 0.36, madder * 1.25, gold, cream, navy);
		c = mix(c, gold, 1.0 - smoothstep(0.05, 0.08, abs(mr - 3.9)));
		c = mix(c, cream, 1.0 - smoothstep(0.03, 0.06, abs(mr - 3.68)));
		c = mix(c, gold, 1.0 - smoothstep(0.04, 0.07, abs(mr - 1.75)));
		if (edge < 2.30) {
			// wide border of rosettes between two narrow ones
			float along = e.x < e.y ? p.z : p.x;
			c = sprigs(vec2(along, edge * 1.02), 0.64, navy, madder * 1.3, rose, gold);
			if (edge < 0.62) c = sprigs(vec2(along, edge), 0.40, madder, gold * 0.7, cream, navy);
			if (abs(edge - 2.10) < 0.17) c = sprigs(vec2(along, edge - 2.10), 0.30, cream * 0.8, madder, madder, gold);
		}
		c = mix(c, gold, 1.0 - smoothstep(0.03, 0.05, min(min(abs(edge - 2.30), abs(edge - 1.90)), min(abs(edge - 0.62), abs(edge - 0.10)))));
		// trodden and faded along the middle
		float worn = texture(g_noise, p.xz / 17.0).r * 0.7 + texture(g_noise, p.xz / 3.1).g * 0.3;
		c = mix(c, dot(c, vec3(0.4, 0.4, 0.2)) * vec3(1.35, 1.02, 0.78) + 0.03, smoothstep(0.46, 0.68, worn) * 0.55 * (1.0 - smoothstep(2.0, 7.0, abs(p.x))));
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

#ifndef FAR
void fragment() {
#ifdef PHONE
	if (unpainted(wp, v_fade)) discard;
#else
	if (faded(FRAGCOORD.xy, v_fade)) discard;
#endif
	if (cutaway && brushed_out(FRAGCOORD.xy, see_through(wp, CAMERA_POSITION_WORLD))) discard;
	vec3 a = abs(wn);
	vec2 uv = a.y > 0.75 ? wp.xz : (a.x > a.z ? wp.yz : wp.yx);
	float dist = distance(wp, CAMERA_POSITION_WORLD);
	vec4 b = brush_lod(g_brush, uv, dist, room ? 3.0 : stroke_tile);
	vec4 d = brush_lod(g_dabs, uv + wp.y, dist, room ? 3.0 : 9.0);
#ifdef PHONE
	// by the distance where the light twin takes over it has come to look the same
	if (moss <= 0.0) d = mix(d, b.grba, smoothstep(mix(20.0, 12.0, g_plain), mix(38.0, 24.0, g_plain), dist));
#endif
	// the finest layers of paint fade to their mean and are no longer sampled where they are smaller than a brush stroke
#ifdef PHONE
	float fine = 1.0 - smoothstep(55.0, 80.0, dist);
	float drawn = 1.0 - smoothstep(10.0, mix(38.0, 24.0, g_plain), dist);
#else
	float fine = 1.0 - smoothstep(75.0, 115.0, dist);
	float drawn = 1.0 - smoothstep(18.0, 80.0, dist);
#endif
	int m = int((1.0 - COLOR.a) * 25.0 + 0.5);
	vec3 alb = COLOR.rgb;
	float roof;
	alb = livery(m, alb, wp.xz, roof);
	float relief = 0.5;
	if (LAYER[m] >= 0.0) {
		vec3 n = abs(ln);
		vec2 q = v_uv;
		if (SPAN[m] > 0.0) q = (m == 1 ? vec2(lp.z, length(vec2(lp.x, lp.y - 40.0))) : (n.y > 0.75 ? lp.xz : (n.x > n.z ? vec2(lp.z, -lp.y) : vec2(lp.x, -lp.y)))) / SPAN[m] + v_id * 7.0;
		vec4 t = texture(g_paint, vec3(q, LAYER[m]));
		if (m >= 15 && m <= 18) {
			// far away the holes of a spray fill up instead of the leaves thinning out
			if (t.a < mix(0.5, 0.22, smoothstep(8.0, 60.0, dist))) discard;
		} else {
			relief = t.a;
			// the same paint in another place, much larger: breaks up the repeat
			if (fine > 0.0) alb *= mix(1.0, 0.90 + 0.20 * texture(g_paint, vec3(q * 0.23 + 0.37, LAYER[m])).a, fine);
		}
		alb *= t.rgb * 2.0;
	} else if (m > 0) alb = surface(m, alb, lp, ln, drawn);
	// weather bleaches the timber that faces the open sky
	if (m == 11 && !room) { float l = dot(alb, vec3(0.3, 0.55, 0.15)); alb = mix(alb, vec3(l) * vec3(1.16, 1.14, 1.10), smoothstep(0.1, 0.9, dot(ln, vec3(0.35, 0.55, 0.75)) + (d.g - 0.5) * 0.8) * 0.55); }
	// centuries: runs of soot under ledges, lichen on slopes, damp and moss at the foot
	if (!room && (m == 1 || m == 3 || m == 4 || m >= 8 && m <= 10 || m >= 19)) {
		bool lies = ln.y > 0.3;
		vec2 q = lies ? lp.xz * 0.16 : vec2((abs(ln.x) > abs(ln.z) ? lp.z : lp.x) * 0.42, lp.y * 0.035);
		float w = 0.40;
		if (fine > 0.0) {
			vec4 t = texture(g_noise, q + v_id * 5.0);
			w = mix(w, smoothstep(0.48, 0.66, t.r * 0.7 + t.g * 0.3), fine);
		}
		alb *= mix(vec3(1.0), lies ? vec3(0.70, 0.80, 0.70) : vec3(0.62, 0.64, 0.68), w * 0.75);
		if (town > 0.0 && !lies) {
			float damp = smoothstep(1.5, 0.1, lp.y + (d.r - 0.5) * 1.5);
			alb = mix(alb, alb * vec3(0.52, 0.64, 0.50), damp * 0.8);
			// broad soft stains, warm and cool, so that a wall in shade is never one flat tone
			float st = 0.5;
			if (fine > 0.0) st = mix(st, texture(g_noise, vec2(abs(ln.x) > abs(ln.z) ? lp.z : lp.x, lp.y * 0.6) * 0.055 + v_id * 3.0).r, fine);
			alb *= mix(vec3(0.76, 0.82, 0.92), vec3(1.10, 1.04, 0.94), smoothstep(0.36, 0.62, st * 0.75 + d.g * 0.25));
		}
	}
	// hue wanders inside every wash: warm where paint is thick, cool where it is thin
	alb *= mix(vec3(0.90, 0.93, 0.98), vec3(1.07, 1.04, 0.97), b.r * 0.65 + d.g * 0.35);
	float moss_lit = 0.0;
	if (moss > 0.0) {
		float t = smoothstep(0.0, 0.30, wn.y + (d.r - 0.5) * 0.7 - 0.05) * moss;
		alb = mix(alb, mix(vec3(0.07, 0.21, 0.05), vec3(0.30, 0.48, 0.085), smoothstep(0.25, 0.85, d.g * 0.5 + b.r * 0.5)), t);
		// pools of light that the canopy lets through
		moss_lit = t * old_forest(wp.xz) * (1.0 - g_night) * smoothstep(0.50, 0.62, texture(g_noise, wp.xz / 60.0 + 0.3).g * 0.75 + d.r * 0.32) * smoothstep(0.1, 0.6, wn.y);
	}
	ALBEDO = mix(dusk(alb), alb, room ? 1.0 : max(max(town > 0.0 ? 0.35 : 0.0, 0.85 * roof * (1.0 - g_night)), glow_day));
	// flames and lanterns that never go out
	float always = step(1.7, UV2.x) * step(glow_day, 0.0);
	float on = step(mix(0.86, 0.25, v_wake), fract(v_id * 7.0 + floor(wp.y * 0.37) * 0.37 + floor(dot(wp.xz, vec2(0.31, 0.17))) * 0.23));
	float g = UV2.x * max(g_night, glow_day);
#ifdef PHONE
	g *= glazed(relief);
#endif
	EMISSION = g * (glow_day > 0.0 ? COLOR.rgb * 0.75 : vec3(2.4, 1.25, 0.45) * on);
	EMISSION += alb * vec3(1.25, 0.70, 0.30) * town * mix(0.22, 1.1, v_wake) * smoothstep(0.35, 1.0, g_night) * (0.68 + 0.32 * smoothstep(0.35, 0.65, b.r));
	EMISSION += moss_lit * mix(vec3(0.16, 0.42, 0.03), vec3(0.62, 0.74, 0.08), b.r);
	EMISSION = mix(EMISSION, COLOR.rgb * min(UV2.x, 2.2), always);
	// sky thrown back from the paving on upright walls
	if (town > 0.0 && !room) EMISSION += alb * vec3(0.045, 0.075, 0.115) * (1.0 - abs(ln.y)) * smoothstep(14.0, 0.0, lp.y) * (1.0 - g_night);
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
	// light breaks along the painted relief
	v_tone = LAYER[m] >= 0.0 ? mix(b.r, relief, 0.65) : b.r;
#ifdef PHONE
	float indoors = room ? 1.0 : dark;
	vec3 paint = ALBEDO, nn = normalize(wn), less = g_shade_col * 0.80 * indoors;
	vec3 dark_ = paint * max(sunlit(nn, v_tone, 0.0) - less, 0.0) + EMISSION;
	vec3 full_ = paint * max(sunlit(nn, v_tone, v_sun) - less, 0.0) + EMISSION;
	// step by step into what the light twin makes of it
	float away = room || bore > 0.0 ? 0.0 : smoothstep(mix(16.0, 9.0, g_plain), mix(36.0, 22.0, g_plain), dist);
	if (away > 0.0) {
		mediump vec3 flat_, glow;
		mediump float tone;
		plain_paint(wp, lp, abs(ln), v_uv, v_m, v_id, v_col, wn.y, UV2.x, COLOR.rgb, flat_, glow, tone);
		mediump vec2 k = shares(v_k, tone);
		vec3 in_shade = flat_ * v_shade * k.x + glow;
		dark_ = mix(dark_, in_shade, away);
		full_ = mix(full_, in_shade + flat_ * v_light * k.y * v_sun, away);
	}
	vec4 haze_ = v_air;
	LAY(paint, dark_, full_, haze_)
	SHOW
#else
	v_vis = sun_vis(wp + wn * 2.0);
	ROUGHNESS = room ? 0.0 : 1.0 - dark;
	FOG = air(wp, CAMERA_POSITION_WORLD);
#endif
}
void light() {
#ifdef PHONE
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += sun_coat(smoothstep(0.35, 0.65, ATTENUATION));
	else DIFFUSE_LIGHT += lamp_coat(LIGHT_COLOR * ATTENUATION * smoothstep(0.0, 0.3, dot(NORMAL, LIGHT)) * 0.35);
#else
	if (LIGHT_IS_DIRECTIONAL) {
		float at = smoothstep(0.35, 0.65, ATTENUATION);
		vec3 t = toon(dot(NORMAL, LIGHT), v_tone, v_vis * at);
		// indoors the sky does not reach: only the sun through door and windows counts
		DIFFUSE_LIGHT += max(t - g_shade_col * 0.80 * (1.0 - ROUGHNESS), 0.0);
	} else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * smoothstep(0.0, 0.3, dot(NORMAL, LIGHT)) * 0.35;
#endif
}
#else
// What the near material turns into before this one takes over. engine.rs says what the thing at hand needs
// (MOSSY, FADES, HOLES): a chip pays for every road in the code, also for those nobody takes.
void fragment() {
#ifdef FADES
	if (unpainted(wp, v_fade)) discard;
#endif
#ifdef SOLID
#ifdef CUTS
	if (brushed_out(FRAGCOORD.xy, see_through(wp, CAMERA_POSITION_WORLD))) discard;
#endif
	mediump vec3 stuff = vec3(1.0);
	mediump float pane = 1.0;
	if (v_m > 22) { mediump vec4 t = texture(g_paint, vec3(v_uv, v_lay.x)); stuff = t.rgb * 2.0; pane = glazed(t.a); }
#ifdef HOLES
	if (v_m >= 15 && v_m <= 18) { mediump vec4 t = texture(g_paint, vec3(v_uv, v_lay.x)); if (t.a < 0.3) discard; stuff = t.rgb * 2.0; }
#endif
	mediump vec2 k = shares(v_k, 0.5);
	ALBEDO = stuff * (v_shade * k.x + v_light * k.y * v_sun) + v_warm * pane;
	FOG = v_air;
#else
	mediump vec3 paint, glow;
	mediump float tone;
	bool whole = plain_paint(wp, lp, abs(ln), v_uv, v_m, v_id, v_col, wn.y, UV2.x, COLOR.rgb, paint, glow, tone);
#ifdef HOLES
	if (!whole) discard;
#endif
	mediump vec2 k = shares(v_k, tone);
	ALBEDO = paint * (v_shade * k.x + v_light * k.y * v_sun) + glow;
	FOG = v_air;
#endif
}
#endif
