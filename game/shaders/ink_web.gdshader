shader_type spatial;
// Ink pass for renderers without compute: darkens silhouettes by multiplying the finished 3D image.
render_mode unshaded, blend_mul, depth_test_disabled, depth_draw_never, cull_disabled, fog_disabled, shadows_disabled;
uniform sampler2D depth_tex : hint_depth_texture, repeat_disable, filter_nearest;
uniform float ink = 0.75;
uniform float ink_far = 850.0;
void vertex() { POSITION = vec4(VERTEX.xy * 2.0, 1.0, 1.0); }
float inv(ivec2 q, ivec2 size, mat4 ip) {
	float d = texelFetch(depth_tex, clamp(q, ivec2(0), size - 1), 0).r;
#if CURRENT_RENDERER == RENDERER_COMPATIBILITY
	d = d * 2.0 - 1.0;
#endif
	vec4 v = ip * vec4(0.0, 0.0, d, 1.0);
	return max(-v.w / v.z, 1e-6);
}
void fragment() {
	ivec2 q = ivec2(FRAGCOORD.xy), s = textureSize(depth_tex, 0);
	mat4 ip = INV_PROJECTION_MATRIX;
	float w0 = inv(q, s, ip);
	float a = inv(q + ivec2(-1, 0), s, ip), b = inv(q + ivec2(1, 0), s, ip), c = inv(q + ivec2(0, -1), s, ip), d = inv(q + ivec2(0, 1), s, ip);
	float l0 = abs(a - w0), l1 = abs(b - w0), l2 = abs(c - w0), l3 = abs(d - w0);
	float e = max(max(l0, l1) - 2.5 * min(l0, l1), 0.0) + max(max(l2, l3) - 2.5 * min(l2, l3), 0.0);
	e = min(e, abs(a + b - 2.0 * w0) + abs(c + d - 2.0 * w0));
	float edge = smoothstep(0.06, 0.18, e / w0);
	float ring = 0.0;
	if (edge > 0.0) for (int k = 0; k < 4; k++) {
		ivec2 o = ivec2(k == 0 ? 5 : (k == 1 ? -5 : 0), k == 2 ? 5 : (k == 3 ? -5 : 0));
		ring += 2.0 * step(0.022, abs(inv(q + o, s, ip) - inv(q + o + ivec2(2, 1), s, ip)) / w0);
	}
	edge *= (1.0 - smoothstep(1.5, 4.0, ring)) * (1.0 - smoothstep(ink_far * 0.2, ink_far, 1.0 / w0));
	ALBEDO = mix(vec3(1.0), vec3(0.16, 0.17, 0.24), edge * ink);
}
