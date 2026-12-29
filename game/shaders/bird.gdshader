shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled;
#include "common.gdshaderinc"
varying vec3 wp;
void vertex() {
	// custom: centre-relative phase, radius, speed, height
	vec4 k = INSTANCE_CUSTOM;
	float a = k.x * 6.283 + g_time * k.z;
	float f = g_time * 7.0 + k.x * 50.0;
	float glide = smoothstep(-0.2, 0.5, sin(g_time * 0.6 + k.x * 20.0));
	vec3 v = VERTEX * 1.6;
	v.y += UV2.y * UV2.y * 1.3 * (sin(f) * glide + 0.25);
	float s = sin(a), c = cos(a);
	v.xy = mat2(vec2(0.94, 0.34), vec2(-0.34, 0.94)) * v.xy;
	v = vec3(c * v.x - s * v.z, v.y, s * v.x + c * v.z);
	VERTEX = v + vec3(c, 0.0, s) * k.y + vec3(0.0, k.w + 5.0 * sin(a * 2.0 + k.x * 9.0), 0.0);
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
}
void fragment() { ALBEDO = COLOR.rgb * mix(g_shade_col, g_sun_col, 0.8); FOG = air(wp, CAMERA_POSITION_WORLD); }
