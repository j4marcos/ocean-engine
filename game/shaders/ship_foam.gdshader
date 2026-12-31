shader_type spatial;
// Foam of the ship: a ring round the hull and a long wake. Lies on the swell of water.gdshader without touching it.
render_mode unshaded, cull_disabled, shadows_disabled, skip_vertex_transform;
stencil_mode write, compare_always, 0;
#include "common.gdshaderinc"
// xz, time, strength; the first is the newest
uniform vec4 trail[60];
uniform float ring = 0.0;
// speed as a share of the top speed
uniform float rush = 0.0;
varying vec3 wp;
varying vec4 k_;
// place along the way she went, metres
varying float v_run;

// height of the bow wave differs from crest to crest
float ragged(float t) { return 0.74 + 0.24 * sin(t * 39.0 - g_time * 2.1) * sin(t * 17.0 + g_time * 0.9) + 0.10 * sin(t * 71.0 + g_time * 3.3) + 0.07 * sin(t * 133.0 - g_time * 4.1) - 0.30 * smoothstep(0.12, 0.26, t); }
float swell(vec2 p, vec3 eye) {
	float shore = smoothstep(-1.0, -9.0, textureLod(g_height, world_uv(p), 0.0).r);
	float k = (1.0 - smoothstep(150.0, 1200.0, distance(p, eye.xz))) * shore;
	return k * (0.45 * sin(p.x * 0.045 + g_time * 1.1) + 0.35 * sin(p.y * 0.07 - g_time * 1.3 + p.x * 0.02));
}
void vertex() {
	if (ring > 0.5 && UV2.y > 1.5) {
		// a drop: up and outward from the crest, back to the sea, again
		float t = UV2.y - 2.0, id = UV2.x;
		float ph = fract(g_time * (0.75 + 0.5 * id) + id * 17.0);
		float k = rush * smoothstep(0.0, 0.08, t) * (1.0 - smoothstep(0.15, 0.30, t));
		vec3 out_ = normalize(MODEL_NORMAL_MATRIX * NORMAL);
		wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz + out_ * (0.3 + t * 4.6 + (1.2 + 2.4 * fract(id * 7.3)) * ph);
		wp.y = swell(wp.xz, CAMERA_POSITION_WORLD) + 0.05 + k * (0.55 + (1.9 + 1.6 * fract(id * 3.7)) * ph - 3.2 * ph * ph);
		float size = (0.030 + 0.075 * fract(id * 11.9) * fract(id * 5.1)) * smoothstep(0.0, 0.3, k) * smoothstep(1.0, 0.7, ph);
		VERTEX = (VIEW_MATRIX * vec4(wp, 1.0)).xyz + vec3((UV.x + 0.5 * UV.y) * size * 1.5, UV.y * size, 0.0);
		k_ = vec4(-9.0, 0.0, 0.0, 0.0);
	} else {
	if (ring > 0.5) {
		wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
		k_ = vec4(UV2, 0.0, 0.0);
	} else {
		int i = int(UV2.x + 0.5);
		vec4 a = trail[max(i - 1, 0)], b = trail[i], c = trail[min(i + 1, 59)];
		vec2 d = a.xy - c.xy;
		float l = length(d);
		d = l > 0.01 ? d / l : vec2(0.0, 1.0);
		float age = max(g_time - b.z, 0.0);
		float w = 3.5 + 1.25 * age;
		vec2 p = b.xy + vec2(-d.y, d.x) * UV2.y * (w + 1.5);
		wp = vec3(p.x, 0.0, p.y);
		k_ = vec4(UV2.y * (w + 1.5), age, b.w, w);
		v_run = dot(b.xy, d);
	}
	float up = 0.09;
	if (ring > 0.5) {
		// the bow throws up a wave that leans outward, runs aft and is spent amidships
		float t = UV2.y, crest = 0.10 + t * 4.6;
		float k = rush * smoothstep(0.0, 0.11, t) * (1.0 - smoothstep(0.13, 0.38, t)) * ragged(t);
		float w = 0.28 + 1.5 * t;
		float q = (UV2.x - crest) / w;
		up += 1.35 * k * exp(-q * q) + 0.55 * k * smoothstep(crest, 0.0, UV2.x) + 0.10 * k * sin(t * 90.0 - g_time * 7.0) * exp(-q * q);
		up += 0.05 * rush * sin(t * 40.0 - g_time * 5.0) * exp(-UV2.x);
		wp += normalize(MODEL_NORMAL_MATRIX * NORMAL) * 0.45 * k * exp(-q * q);
	}
	wp.y = swell(wp.xz, CAMERA_POSITION_WORLD) + up;
	VERTEX = (VIEW_MATRIX * vec4(wp, 1.0)).xyz;
	}
	NORMAL = (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz;
}
void fragment() {
	float dist = distance(wp, CAMERA_POSITION_WORLD);
	// behind her the strokes run along her way
	vec2 way = ring > 0.5 ? wp.xz : vec2(k_.x, v_run * 0.55);
	vec4 b = brush_lod(g_brush, way, dist, 9.0);
	vec4 d = brush_lod(g_dabs, ring > 0.5 ? way.yx : way, dist, 7.0);
	float net = abs(texture(g_noise, wp.xz / 34.0 + g_time * 0.010).b - texture(g_noise, wp.zx / 21.0 - g_time * 0.013).b);
	float grain = b.r * 0.55 + d.g * 0.45;
	float blue = 0.0;
	float k, k_edge = 0.0, face = 0.0;
	if (ring > 0.5 && k_.x < -5.0) {
		// round, with a brushed rim
		if (length(UV) > 0.72 + 0.28 * d.r) discard;
		k = 2.0;
		k_edge = 0.6;
	} else if (ring > 0.5) {
		float out_ = k_.x, t = k_.y;
		// at rest only a broken line laps at the planks
		float lap = 0.16 + 0.10 * sin(g_time * 1.3 + t * 23.0) + 0.10 * sin(g_time * 0.8 - t * 51.0) + 0.18 * rush;
		k = (1.0 - smoothstep(lap * 0.6, lap + 0.10, out_ - 0.25)) * mix(0.62, 0.85, rush) * mix(smoothstep(0.46, 0.60, texture(g_noise, wp.xz / 11.0 + g_time * 0.01).r + 0.06), 1.0, rush);
		float crest = 0.10 + t * 4.6, w = 0.28 + 1.5 * t;
		float q = (out_ - crest) / w;
		float wave = rush * smoothstep(0.0, 0.05, t) * (1.0 - smoothstep(0.20, 0.50, t + 0.10 * (ragged(t) - 0.7)));
		// white lip, streaked water behind it
		k = max(k, wave * 1.25 * exp(-q * q * 1.6));
		// the face of the wave stays closed down to its foot; torn into lace as it is spent
		face = wave * (1.0 - smoothstep(1.45, 2.3, q));
		// spikes and holes along the top, water showing between runnels of foam lower down
		float comb = texture(g_noise, vec2(t * 9.0 - g_time * 0.10, out_ * 0.10 + g_time * 0.05)).r;
		float froth = texture(g_noise, vec2(t * 7.0 + 0.3, out_ * 0.30 - g_time * 0.22)).g;
		float torn = step(comb * 0.7 + froth * 0.3, 0.47) * smoothstep(0.75, 0.15, abs(q)) * wave * smoothstep(0.06, 0.11, t);
		blue = face * smoothstep(0.10, 0.70, q) * smoothstep(0.47, 0.53, froth * 0.5 + comb * 0.3 + b.r * 0.2 + 0.06 * smoothstep(0.5, 1.5, q));
		k = max(k, face * mix(1.2, 0.55 + 0.4 * sin(out_ * 7.0 + d.r * 6.0), smoothstep(0.24, 0.44, t)));
		k = max(k, rush * (1.0 - smoothstep(0.4, 2.6, out_)) * smoothstep(0.82, 1.0, t));
		// flecks thrown clear of the crest
		k = max(k, wave * 0.75 * smoothstep(3.0, 1.6, q) * step(1.5, q) * step(0.62, texture(g_noise, wp.xz / 3.7 + g_time * 0.05).r));
		k = mix(k, 0.0, torn);
		k_edge = exp(-q * q * 3.0) * wave * (1.0 - smoothstep(0.10, 0.22, t));
	} else {
		float q = abs(k_.x), age = k_.y, w = k_.w;
		float life = 1.0 - smoothstep(6.0, 15.0, age);
		// churned water behind the rudder opens into lace as it is left behind
		float hole = smoothstep(0.02, 0.10, net) * smoothstep(0.0, 3.5, age) + 0.35 * smoothstep(0.45, 0.62, texture(g_noise, wp.xz / 9.0).g);
		float core = (1.0 - smoothstep(1.0, 3.2 + 0.16 * age, q)) * (1.0 - smoothstep(0.0, 9.5, age)) * (0.95 - 0.75 * min(hole, 1.0));
		float bits = smoothstep(0.36, 0.58, texture(g_noise, wp.zx / 13.0 + 0.3).r);
		float arm = (1.0 - smoothstep(0.0, 0.75 + 0.17 * age, abs(q - w + 0.8 * (bits - 0.5)))) * mix(0.9, 0.30 + 0.55 * bits, smoothstep(0.0, 2.5, age)) * life;
		float veil = (1.0 - smoothstep(w * 0.7, w, q)) * 0.42 * life * smoothstep(0.10, 0.02, net);
		k = max(max(core, arm), veil) * k_.z;
	}
	if (k < 0.04 || grain > k * 0.95 + 0.06) discard;
	// colour of the hour; pure white only on the lip of the bow wave
	float thick = smoothstep(0.0, 0.45, k - grain);
	vec3 lit = min(g_sun_col * vec3(0.92, 0.95, 0.96), vec3(1.0)), sh = g_shade_col * 1.5;
	vec3 c = mix(mix(g_water_shallow, vec3(0.92), 0.62) * mix(sh, lit, 0.7), vec3(0.95) * mix(sh, lit, 0.95), thick);
	c = mix(c, c * vec3(0.66, 0.84, 0.92), face * (1.0 - k_edge) * smoothstep(0.42, 0.58, d.r) * 0.8);
	c = mix(c, lit, max(k_edge * thick, 0.0));
	// the sea seen through the thin of the wave
	c = mix(c, mix(g_water_deep, g_water_shallow, 0.15 + 0.35 * d.r) * mix(sh, lit, 0.8), blue);
	ALBEDO = mix(c * 0.72, c, sun_vis(wp));
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
