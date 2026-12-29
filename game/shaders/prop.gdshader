shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_back;
#include "common.gdshaderinc"
uniform float moss = 0.0;
uniform float cloth = 0.0;
uniform float stroke_tile = 9.0;
uniform float ink_amount = 0.5;
uniform vec3 wind = vec3(0.0, 0.0, 1.0);
uniform float glow_day = 0.0;
// warm street light washing up the walls at night
uniform float town = 0.0;
uniform bool cutaway = false;
varying vec3 wp;
varying vec3 wn;
varying float v_vis;
varying float v_tone;
varying float v_id;

void vertex() {
	if (cloth > 0.0) {
		float w = UV2.y * cloth;
		float ph = VERTEX.z * 3.4 - g_time * 9.0;
		VERTEX += vec3(sin(ph + VERTEX.y * 3.0) * 0.09, sin(ph * 0.83 + VERTEX.x * 4.0) * 0.13, sin(ph * 0.5) * 0.05) * w + wind * w * 0.25;
	}
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = normalize(MODEL_NORMAL_MATRIX * NORMAL);
	v_id = h1(floor(MODEL_MATRIX[3].xz));
}
void fragment() {
	if (cutaway && see_through(wp, CAMERA_POSITION_WORLD) < h1(floor(FRAGCOORD.xy)) + 0.001) discard;
	vec3 a = abs(wn);
	vec2 uv = a.y > 0.75 ? wp.xz : (a.x > a.z ? wp.yz : wp.yx);
	if (cloth > 0.0) uv = UV * vec2(3.0, 1.2);
	float dist = distance(wp, CAMERA_POSITION_WORLD);
	vec4 b = brush_lod(g_brush, uv, dist, cloth > 0.0 ? 2.6 : stroke_tile);
	vec3 alb = COLOR.rgb * (0.91 + 0.17 * b.r) * mix(vec3(1.0), mix(vec3(0.66, 0.70, 0.78), vec3(1.10, 1.02, 0.92), v_id), town > 0.0 ? 1.0 : 0.0);
	if (town > 0.0 && town < 0.9 && COLOR.r > COLOR.b * 3.0) {
		// roofs: some slate, some ochre, most terracotta
		float k = fract(v_id * 13.0);
		alb = k > 0.86 ? vec3(0.13, 0.19, 0.26) * (0.85 + 0.3 * b.r) : (k > 0.68 ? alb * vec3(0.95, 1.5, 1.4) : alb);
	}
	if (cloth > 0.0) {
		// drawn folds and hair strands
		float hair = step(0.75, min(COLOR.r, COLOR.b));
		float w = UV.x * mix(34.0, 26.0, hair) + sin(UV.y * 7.0 + UV.x * 9.0) * mix(1.6, 0.5, hair);
		float ln = smoothstep(0.90, 0.98, sin(w)) * mix(smoothstep(0.05, 0.4, UV2.y), 0.8, hair);
		alb *= 1.0 - 0.45 * ln;
		alb *= mix(1.0, 0.80 + 0.28 * smoothstep(-0.2, 0.2, sin(w * 0.5)), smoothstep(0.05, 0.3, UV2.y) * (1.0 - hair));
	}
	if (moss > 0.0) {
		vec4 d = brush_lod(g_dabs, wp.xz + wp.y, dist, 9.0);
		float m = smoothstep(0.0, 0.12, wn.y + (d.r - 0.5) * 0.9 - 0.05) * moss;
		alb = mix(alb, mix(vec3(0.06, 0.22, 0.05), vec3(0.30, 0.50, 0.08), smoothstep(0.35, 0.8, d.r)), m);
	}
	alb *= 1.0 - b.b * ink_amount * (1.0 - smoothstep(60.0, 500.0, dist));
	ALBEDO = cloth > 0.0 ? alb : mix(dusk(alb), alb, max(town, glow_day));
	float on = step(0.25, fract(v_id * 7.0 + floor(wp.y * 0.37) * 0.37 + floor(dot(wp.xz, vec2(0.31, 0.17))) * 0.23));
	float g = UV2.x * max(g_night, glow_day);
	EMISSION = g * (glow_day > 0.0 ? COLOR.rgb * 0.75 : vec3(2.4, 1.25, 0.45) * on);
	EMISSION += alb * vec3(1.25, 0.70, 0.30) * town * smoothstep(0.35, 1.0, g_night) * (0.35 + 0.65 * smoothstep(0.35, 0.65, b.r));
	if (cloth > 0.0) {
		// warm rim, as every painted figure has
		float rim = 1.0 - max(dot(wn, normalize(CAMERA_POSITION_WORLD - wp)), 0.0);
		EMISSION += alb * g_sun_col * 0.9 * smoothstep(0.62, 0.68, rim) * smoothstep(-0.2, 0.3, dot(wn, g_sun_dir));
	}
	NORMAL = (VIEW_MATRIX * vec4(wn, 0.0)).xyz;
	v_tone = b.r;
	v_vis = sun_vis(wp + wn * 2.0);
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
void light() {
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += toon(dot(NORMAL, LIGHT), v_tone, v_vis * smoothstep(0.4, 0.6, ATTENUATION));
	else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * smoothstep(0.0, 0.1, dot(NORMAL, LIGHT)) * 0.3;
}
