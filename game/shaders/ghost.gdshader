shader_type spatial;
// Spirit cat: a body of light, dense at the rim and thin at the heart, unravelling downward.
render_mode unshaded, blend_premul_alpha, cull_back, shadows_disabled;
#include "common.gdshaderinc"
#include "skin.gdshaderinc"
uniform float show = 0.0;
varying vec3 v_n;
varying vec3 v_p;
void vertex() {
	skin(VERTEX, NORMAL, UV, UV2);
	v_p = VERTEX;
	v_n = NORMAL;
}
void fragment() {
	vec3 n = normalize(NORMAL);
	float rim = 1.0 - max(dot(n, VIEW), 0.0);
	float w = texture(g_noise, v_p.xy * 0.9 + vec2(v_p.z, -g_time * 0.07)).r;
	float veil = smoothstep(0.0, 0.16, v_p.y + (w - 0.5) * 0.12);
	vec3 c = mix(vec3(0.16, 0.50, 0.95), vec3(0.72, 0.98, 1.0), smoothstep(0.25, 0.75, rim + (w - 0.5) * 0.5));
	bool eye = COLOR.r > COLOR.b * 1.6;
	float a = eye ? 1.0 : (0.22 + 0.60 * smoothstep(0.25, 0.8, rim)) * veil;
	if (eye) c = vec3(1.8, 1.4, 0.6);
	a *= smoothstep(0.0, 1.0, show * 1.6 - w * 0.6);
	ALBEDO = c * a * 1.15;
	ALPHA = a * 0.62;
}
