shader_type spatial;
// Falling leaves and floating spores, wrapped around the camera. custom: kind (0 leaf, 1 spore), size, random, random
render_mode unshaded, cull_disabled, shadows_disabled;
stencil_mode write, compare_always, 0;
#include "common.gdshaderinc"
const float BOX = 34.0;
varying vec4 v_c;
void vertex() {
	vec4 k = INSTANCE_CUSTOM;
	vec3 o = MODEL_MATRIX[3].xyz;
	bool leaf = k.x < 0.5;
	vec3 mv = leaf ? vec3(0.8, -0.85 - 0.4 * k.z, 0.35) : vec3(0.15, 0.06 * sin(k.z * 50.0), 0.08);
	o += mv * g_time + vec3(sin(g_time * 0.9 + k.z * 40.0), 0.0, cos(g_time * 0.7 + k.w * 40.0)) * (leaf ? 0.8 : 0.5);
	vec3 e = g_eye;
	vec3 q = mod(o - e + BOX * 0.5, BOX) - BOX * 0.5;
	vec3 p = e + q;
	float edge = 1.0 - smoothstep(BOX * 0.36, BOX * 0.5, max(abs(q.x), max(abs(q.y), abs(q.z))));
	float g = textureLod(g_height, world_uv(p.xz), 0.0).r;
	float s = k.y * edge * step(k.w, g_air.w) * step(g + 0.05, p.y);
	vec2 k2 = stir(p).xy * exp(-abs(p.y - g_hero.y) / 2.0);
	p.xz += k2 * 0.8;
	vec3 r, u;
	if (leaf) {
		float a = g_time * (1.2 + 2.0 * k.z) + k.w * 30.0, b = a * 0.7;
		r = vec3(cos(a), sin(b) * 0.6, sin(a));
		u = normalize(cross(r, vec3(sin(a) * cos(b), sin(b), 0.3)));
	} else { r = INV_VIEW_MATRIX[0].xyz; u = INV_VIEW_MATRIX[1].xyz; }
	vec3 wp = p + (r * VERTEX.x * (leaf ? 1.0 : 1.0) + u * VERTEX.y * (leaf ? 0.55 : 1.0)) * s;
	vec3 c = mix(vec3(0.62, 0.30, 0.06), vec3(0.45, 0.55, 0.09), k.z);
	v_c = vec4(leaf ? dusk(c) * mix(g_shade_col, g_sun_col, 0.55) : mix(vec3(1.0, 0.95, 0.65), vec3(0.6, 1.0, 0.8), g_night) * 1.1, leaf ? 0.0 : 1.0);
	VERTEX = (inverse(MODEL_MATRIX) * vec4(wp, 1.0)).xyz;
}
void fragment() {
	vec2 q = UV * 2.0 - 1.0;
	if (abs(q.y) > (1.0 - q.x * q.x) * (v_c.a > 0.5 ? 0.9 : 0.8)) discard;
	ALBEDO = v_c.rgb;
}
