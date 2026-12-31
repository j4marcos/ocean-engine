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
float swell(vec2 p) {
	float shore = smoothstep(-1.0, -9.0, textureLod(g_height, world_uv(p), 0.0).r);
	float k = (1.0 - smoothstep(150.0, 1200.0, distance(p, CAMERA_POSITION_WORLD.xz))) * shore;
	return k * (0.45 * sin(p.x * 0.045 + g_time * 1.1) + 0.35 * sin(p.y * 0.07 - g_time * 1.3 + p.x * 0.02));
}
void vertex() {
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
		float w = 4.6 + 1.25 * age;
		vec2 p = b.xy + vec2(-d.y, d.x) * UV2.y * (w + 1.5);
		wp = vec3(p.x, 0.0, p.y);
		k_ = vec4(UV2.y * (w + 1.5), age, b.w, w);
	}
	wp.y = swell(wp.xz) + 0.09 + (ring > 0.5 ? 0.35 * rush * exp(-UV2.x * 1.1) * smoothstep(0.35, 0.0, UV2.y) : 0.0);
	VERTEX = (VIEW_MATRIX * vec4(wp, 1.0)).xyz;
	NORMAL = (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz;
}
void fragment() {
	float dist = distance(wp, CAMERA_POSITION_WORLD);
	vec4 b = brush_lod(g_brush, wp.xz, dist, 9.0);
	vec4 d = brush_lod(g_dabs, wp.zx, dist, 7.0);
	float net = abs(texture(g_noise, wp.xz / 34.0 + g_time * 0.010).b - texture(g_noise, wp.zx / 21.0 - g_time * 0.013).b);
	float grain = b.r * 0.55 + d.g * 0.45;
	float k;
	if (ring > 0.5) {
		float out_ = k_.x, t = k_.y;
		float lap = 0.35 + 0.2 * sin(g_time * 1.6 + t * 21.0);
		k = (1.0 - smoothstep(0.2, 0.7 + lap, out_)) * mix(0.45, 1.0, rush);
		// the bow throws a wave that runs aft along the side
		float crest = 0.35 + t * 6.5;
		k = max(k, rush * (1.0 - smoothstep(0.15, 0.55 + 0.5 * t, abs(out_ - crest))) * (1.0 - smoothstep(0.35, 0.60, t)) * 1.1);
		k = max(k, rush * (1.0 - smoothstep(0.3, 2.2, out_)) * smoothstep(0.80, 1.0, t));
	} else {
		float q = abs(k_.x), age = k_.y, w = k_.w;
		float life = 1.0 - smoothstep(6.0, 15.0, age);
		float core = (1.0 - smoothstep(1.6, 3.4 + 0.12 * age, q)) * (1.0 - smoothstep(0.5, 11.0, age));
		float arm = (1.0 - smoothstep(0.1, 0.55 + 0.09 * age, abs(q - w))) * 0.85 * life;
		float veil = (1.0 - smoothstep(w * 0.7, w, q)) * 0.42 * life * smoothstep(0.10, 0.02, net);
		k = max(max(core, arm), veil) * k_.z;
	}
	if (k < 0.04 || grain > k * 0.95 + 0.06) discard;
	vec3 c = mix(g_water_shallow, vec3(1.0), smoothstep(0.0, 0.5, k - grain) * 0.45 + 0.45);
	ALBEDO = c * mix(g_shade_col * 1.25, g_sun_col, sun_vis(wp) * 0.8);
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
