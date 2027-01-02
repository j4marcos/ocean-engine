shader_type spatial;
render_mode unshaded, blend_add, cull_disabled, skip_vertex_transform, depth_draw_never, shadows_disabled, fog_disabled;
#include "common.gdshaderinc"
// custom: kind (0 firefly, 1 town light, 2 spray), size, random, day visibility
varying vec4 v;
void vertex() {
	vec3 o = MODEL_MATRIX[3].xyz;
	v = INSTANCE_CUSTOM;
	float s = v.y;
	if (v.x < 0.5) o += vec3(sin(g_time * 0.5 + v.z * 40.0) * 3.0, sin(g_time * 0.8 + v.z * 70.0) * 1.4, cos(g_time * 0.43 + v.z * 90.0) * 3.0);
	if (v.x > 1.5) { float t = fract(g_time * 0.22 + v.z); o += vec3(sin(v.z * 90.0) * 16.0 * t, 14.0 * t, cos(v.z * 70.0) * 16.0 * t); s *= 0.5 + t; v.w *= 1.0 - t; }
	vec3 q = (VIEW_MATRIX * vec4(o, 1.0)).xyz;
	float d = -q.z;
	// street lights float just in front of the roofs that would hide them
	if (v.x > 0.5 && v.x < 1.5) q *= max(1.0 - 16.0 / max(d, 40.0), 0.6);
	if (v.x < 1.5) s = max(s, d * (v.x < 0.5 ? 0.026 : mix(0.022, 0.0125, smoothstep(300.0, 1800.0, d))));
	float vis = v.x < 1.5 ? max(g_night, v.w) : v.w;
	// far towns keep a thinning handful of lamps, so the glow stays amber points
	if (v.x > 0.5 && v.x < 1.5) vis *= smoothstep(-0.16, 0.0, clamp(620.0 / d, 0.13, 1.0) - fract(v.z * 17.0)) * mix(1.0, 0.72, smoothstep(500.0, 2500.0, d));
	// 1.2: lit window of the castle city. Up close the window itself glows
	if (v.x > 1.1 && v.x < 1.3) vis *= smoothstep(150.0, 320.0, d);
	if (v.x < 0.5) vis *= (1.0 - smoothstep(500.0, 900.0, d)) * smoothstep(-0.20, 0.0, clamp(130.0 / d, 0.22, 1.0) - fract(v.z * 23.0));
	VERTEX = q + vec3(VERTEX.xy * s * step(0.02, vis), 0.0);
	UV = VERTEX.xy * 0.0 + UV;
	v.w = vis;
}
void fragment() {
	float r = length(UV - 0.5) * 2.0;
	float core = smoothstep(0.34, 0.24, r), halo = pow(max(1.0 - r, 0.0), 2.5);
	vec3 c = v.x > 1.5 ? vec3(0.8, 0.95, 1.0) * 0.12 : mix(vec3(1.0, 0.55, 0.30), vec3(1.0, 0.78, 0.42), v.z);
	float tw = 0.7 + 0.3 * sin(g_time * 2.0 + v.z * 60.0);
	ALBEDO = c * (v.x > 1.5 ? halo * 2.0 : core * (v.x > 1.1 ? 1.7 : 3.6) + halo * 0.7) * v.w * tw * 100.0;
	// added light must not touch the kind of the pixel, which paint_post reads from alpha
#ifdef PHONE
	// there a colour is cut at 1 before it is weighed, so the weight itself has to carry the light
	vec3 lit = ALBEDO * 0.01;
	float top = max(max(lit.r, lit.g), max(lit.b, 1e-4));
	ALBEDO = lit / top;
	ALPHA = min(top, 1.0);
#else
	ALPHA = 0.01;
#endif
}
