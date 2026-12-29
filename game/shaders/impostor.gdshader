shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_disabled, skip_vertex_transform, shadows_disabled;
#include "common.gdshaderinc"
uniform sampler2D atlas_n : filter_linear_mipmap, repeat_disable;
uniform sampler2D atlas_c : filter_linear_mipmap, repeat_disable;
uniform float fade_at = 230.0;
const float FR[5] = {15.0, 19.0, 15.0, 13.0, 4.0};
varying vec3 wp;
varying vec3 r_;
varying vec3 u_;
varying vec3 f_;
varying vec3 v_tint;
varying float v_vis;
varying float v_tone;
varying float v_fade;

void vertex() {
	// custom: species, scale, yaw variant, random
	vec3 o = MODEL_MATRIX[3].xyz;
	int sp = int(INSTANCE_CUSTOM.x + 0.5);
	float fr = FR[sp] * INSTANCE_CUSTOM.y;
	vec3 c = o + vec3(0.0, fr * 0.5, 0.0);
	vec3 tc = CAMERA_POSITION_WORLD - c;
	float dist = length(tc);
	f_ = tc / dist;
	r_ = normalize(cross(vec3(0.0, 1.0, 0.0), f_ + vec3(0.0001, 0.0, 0.0)));
	u_ = cross(f_, r_);
	float el = asin(clamp(f_.y, -1.0, 1.0));
	float row = el < 0.32 ? 0.0 : (el < 0.95 ? 1.0 : 2.0);
	wp = c + (r_ * VERTEX.x + u_ * VERTEX.y) * fr * 1.12;
	float g = textureLod(g_noise, o.xz / 130.0 - g_time * vec2(0.075, 0.03), 0.0).r - 0.5;
	wp += vec3(1.0, 0.0, 0.5) * g * 1.4 * (VERTEX.y + 0.5);
	v_fade = smoothstep(fade_at - 30.0, fade_at, distance(o, CAMERA_POSITION_WORLD));
	if (v_fade <= 0.0) wp = o;
	UV = (vec2(INSTANCE_CUSTOM.x * 2.0 + INSTANCE_CUSTOM.z, row) + vec2(VERTEX.x + 0.5, 0.5 - VERTEX.y)) / vec2(10.0, 3.0);
	float id = h1(floor(o.xz));
	v_tint = mix(vec3(0.82, 0.95, 0.95), vec3(1.28, 1.12, 0.72), id * id);
	v_vis = sun_vis(c);
	VERTEX = (VIEW_MATRIX * vec4(wp, 1.0)).xyz;
	NORMAL = (VIEW_MATRIX * vec4(f_, 0.0)).xyz;
}
void fragment() {
	vec4 n = texture(atlas_n, UV);
	if (v_fade < 1.0 && h1(floor(FRAGCOORD.xy)) < 1.0 - v_fade) discard;
	float dist = -VERTEX.z;
	ALPHA = n.a;
	ALPHA_SCISSOR_THRESHOLD = mix(0.5, 0.22, clamp(dist / 1500.0, 0.0, 1.0));
	vec4 c = texture(atlas_c, UV);
	vec3 v = normalize(n.xyz * 2.0 - 1.0);
	NORMAL = normalize((VIEW_MATRIX * vec4(r_ * v.x + u_ * v.y + f_ * v.z, 0.0)).xyz);
	ALBEDO = dusk(c.rgb / 1.4 * v_tint * (0.72 + 0.56 * c.a));
	v_tone = c.a;
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
void light() {
	if (LIGHT_IS_DIRECTIONAL) {
		vec3 t = toon(dot(NORMAL, LIGHT), v_tone, v_vis);
		DIFFUSE_LIGHT += mix(t * vec3(0.72, 0.92, 1.35), t, smoothstep(0.35, 0.8, dot(t, vec3(0.33)) / dot(g_sun_col, vec3(0.33))));
	}
}
