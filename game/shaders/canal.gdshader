shader_type spatial;
// Water led through stone (canais.rs). UV: across 0..1, metres along the flow. UV2.x: how broken the water is, 0 pool .. 1 fall.
render_mode unshaded, cull_disabled, shadows_disabled;
stencil_mode write, compare_always, 0;
#include "common.gdshaderinc"
varying vec3 wp;
varying float foam;
void vertex() { wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; foam = UV2.x; }
void fragment() {
	float speed = mix(1.1, 4.2, foam);
	vec2 q = vec2(UV.x * 5.0, UV.y - g_time * speed);
	float a = texture(g_noise, q / vec2(9.0, 26.0)).a;
	float b = texture(g_noise, (q + vec2(3.7, g_time * 0.35)) / vec2(6.0, 15.0)).r;
	float c = texture(g_brush, q.yx / vec2(14.0, 6.0)).r;
	// long threads along the flow
	float d = texture(g_noise, vec2(UV.x * 5.0 / 3.2, (UV.y - g_time * speed) / 46.0) + 0.31).a;
	float t = a * 0.30 + b * 0.20 + c * 0.10 + d * 0.40;
	float vis = sun_vis(wp + vec3(0.0, 3.0, 0.0));
	vec3 lit = mix(g_shade_col, g_sun_col, vis);
	vec3 deep = mix(g_water_deep, g_water_shallow, 0.35), pale = g_water_shallow;
	vec3 col = mix(deep, pale, smoothstep(0.42, 0.52, t));
	// sky on the quiet pools
	vec3 r = reflect(normalize(wp - CAMERA_POSITION_WORLD), vec3(0.0, 1.0, 0.0));
	float fr = pow(1.0 - max(abs(r.y), 0.0), 3.0) * (1.0 - foam);
	col = mix(col, sky_grad(r), fr * 0.55);
	float edge = smoothstep(0.10, 0.02, min(UV.x, 1.0 - UV.x) + (c - 0.5) * 0.10) * 0.8;
	float w = smoothstep(0.66 - 0.19 * foam, 0.69 - 0.17 * foam, t + edge * 0.12);
	col = mix(col, vec3(0.86, 0.96, 0.97) * mix(lit, vec3(1.0), 0.25), w * mix(0.75, 0.95, foam));
	ALBEDO = col;
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
