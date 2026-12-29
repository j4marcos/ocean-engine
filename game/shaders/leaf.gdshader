shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_disabled;
#include "common.gdshaderinc"
uniform sampler2D card : filter_linear_mipmap, repeat_disable;
uniform float fade_at = 0.0;
varying vec3 wp;
varying vec3 vn;
varying float v_vis;
varying float v_tone;
varying float v_fade;
varying vec3 v_tint;

void vertex() {
	vec3 o = MODEL_MATRIX[3].xyz;
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	float g = textureLod(g_noise, wp.xz / 130.0 - g_time * vec2(0.075, 0.03), 0.0).r - 0.5;
	wp += vec3(1.0, 0.25, 0.5) * g * 1.5 * UV2.y;
	wp += 0.07 * sin(g_time * vec3(2.3, 3.1, 2.7) + wp.zxy * 1.7) * UV2.y;
	vn = normalize(MODEL_NORMAL_MATRIX * NORMAL);
	float id = h1(floor(o.xz));
	// each tree swaps whole at its own distance: no dither, nothing for the ink pass to outline
	if (fade_at > 0.0 && distance(o, CAMERA_POSITION_WORLD) > fade_at - 34.0 * id) wp = o;
	v_fade = see_through(wp, CAMERA_POSITION_WORLD);
	v_tint = mix(vec3(0.82, 0.95, 0.95), vec3(1.28, 1.12, 0.72), id * id);
	VERTEX = (inverse(MODEL_MATRIX) * vec4(wp, 1.0)).xyz;
}
void fragment() {
	vec4 t = texture(card, UV);
	if (v_fade < 1.0 && h1(floor(FRAGCOORD.xy)) > v_fade) discard;
	float dist = -VERTEX.z;
	// 0.8 marks foliage for the ink pass: silhouettes yes, pinholes no
	ALPHA = step(mix(0.5, 0.25, clamp(dist / 250.0, 0.0, 1.0)), t.a) * 0.8;
	ALPHA_SCISSOR_THRESHOLD = 0.5;
	ALBEDO = dusk(COLOR.rgb * v_tint * (0.72 + 0.56 * t.r) * (1.0 - 0.28 * t.g * (1.0 - smoothstep(20.0, 90.0, dist))));
	NORMAL = normalize((VIEW_MATRIX * vec4(vn, 0.0)).xyz);
	v_tone = t.r;
	v_vis = sun_vis(wp);
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
void light() {
	if (LIGHT_IS_DIRECTIONAL) {
		float vis = v_vis * smoothstep(0.35, 0.6, ATTENUATION);
		vec3 t = toon(dot(NORMAL, LIGHT), v_tone, vis);
		DIFFUSE_LIGHT += mix(t * vec3(0.72, 0.92, 1.35), t, smoothstep(0.35, 0.8, dot(t, vec3(0.33)) / dot(g_sun_col, vec3(0.33))));
		// translucent rim when looking into the sun
		DIFFUSE_LIGHT += g_sun_col * vec3(0.55, 0.6, 0.15) * step(0.62, v_tone) * vis * pow(max(dot(-VIEW, LIGHT), 0.0), 3.0);
	} else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * 0.3;
}
