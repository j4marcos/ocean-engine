shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
stencil_mode write, compare_always, 0;
#include "common.gdshaderinc"
varying vec3 wp;
varying float len;
void vertex() { wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; len = UV2.x; }
void fragment() {
	vec2 q = vec2(UV.x * len / 24.0, -wp.y / 90.0 - g_time * 0.42);
	float a = texture(g_noise, q * vec2(1.0, 0.45)).a;
	float b = texture(g_brush, vec2(-wp.y / 60.0 - g_time * 0.55, UV.x * len / 26.0)).r;
	float t = a * 0.5 + b * 0.5;
	vec3 lit = mix(g_shade_col, g_sun_col, sun_vis(wp + vec3(0.0, 8.0, 0.0)));
	vec3 c = mix(g_water_shallow * 0.9, vec3(0.80, 0.93, 0.95) * lit, smoothstep(0.42, 0.46, t));
	c = mix(c, vec3(1.0) * lit, smoothstep(0.58, 0.61, t));
	float e = smoothstep(0.0, 0.16, UV.x) * smoothstep(1.0, 0.84, UV.x);
	ALPHA = step(0.30 + 0.35 * UV.y, e + (t - 0.5) * 0.9);
	ALPHA_SCISSOR_THRESHOLD = 0.5;
	ALBEDO = c;
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
