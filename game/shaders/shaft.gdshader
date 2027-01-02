shader_type spatial;
// Beams of light between the trees, wrapped around the camera and aligned with the sun.
render_mode unshaded, blend_add, cull_disabled, shadows_disabled, depth_draw_never, fog_disabled;
#include "common.gdshaderinc"
const float BOX = 84.0;
varying float v_a;
varying float v_id;
void vertex() {
	vec4 k = INSTANCE_CUSTOM;
	vec3 o = MODEL_MATRIX[3].xyz;
	vec2 q = mod(o.xz - g_eye.xz + BOX * 0.5, BOX) - BOX * 0.5;
	vec2 p = g_eye.xz + q;
	float g = textureLod(g_height, world_uv(p), 0.0).r;
	vec3 ax = normalize(g_sun_dir + vec3(0.0, 0.6, 0.0));
	vec3 foot = vec3(p.x, g - 0.5, p.y);
	vec3 r = normalize(cross(ax, normalize(CAMERA_POSITION_WORLD - foot)));
	vec3 wp = foot + ax * (VERTEX.y + 0.5) * 24.0 + r * VERTEX.x * (1.2 + 3.0 * k.z);
	float d = length(q);
	float wood = smoothstep(0.35, 0.6, textureLod(g_splat, world_uv(p), 0.0).r);
	v_a = smoothstep(4.0, 12.0, d) * (1.0 - smoothstep(BOX * 0.32, BOX * 0.5, d)) * g_air.w * (1.0 - 0.75 * g_night) * max(wood, old_forest(p)) * (0.5 + 0.5 * sin(g_time * 0.35 + k.w * 40.0));
	v_id = k.z;
	VERTEX = (inverse(MODEL_MATRIX) * vec4(wp, 1.0)).xyz;
}
void fragment() {
	float e = smoothstep(0.0, 0.35, UV.x) * smoothstep(1.0, 0.65, UV.x) * smoothstep(1.0, 0.55, UV.y) * smoothstep(0.0, 0.25, UV.y);
	float s = texture(g_brush, vec2(UV.x * 0.35 + v_id, UV.y * 0.12 + v_id * 3.0)).r;
	ALBEDO = mix(g_sun_col, vec3(0.7, 0.95, 1.0), g_night * 0.8) * e * v_a * (0.35 + 0.65 * smoothstep(0.35, 0.6, s)) * 13.0;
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
