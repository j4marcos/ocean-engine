shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_back;
stencil_mode write, compare_always, 2;
#include "common.gdshaderinc"
#ifdef PHONE
#include "coats.gdshaderinc"
#endif
#include "skin.gdshaderinc"
varying vec3 wp;
varying vec3 wn;
varying vec4 v_paint;
varying float v_strand;
// where this figure stands: there may be several wizards
varying flat vec3 v_body;
// coming through a gate: only what is past this plane (way out, distance) is there; zero = whole
uniform vec4 gate = vec4(0.0);

void vertex() {
	// across a lock, before the cloth moves it
	v_strand = VERTEX.x * 9.0 + UV.x * 7.0;
	skin(VERTEX, NORMAL, UV, UV2);
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	wn = NORMAL;
	v_body = MODEL_MATRIX[3].xyz + vec3(0.0, 1.05, 0.0);
	// coordinates of the brush: along the cloth, or over the bind pose
	v_paint = vec4(UV, UV2.x > 999.0 ? UV2.x - 999.0 : 0.0, COLOR.a);
}
void fragment() {
	bool passing = dot(gate.xyz, gate.xyz) > 0.5;
	float past = dot(wp, gate.xyz) - gate.w;
	if (passing && past < 0.0) discard;
	bool hair = min(COLOR.r, COLOR.b) > 0.55;
	vec2 q = v_paint.z > 0.5 ? v_paint.xy * vec2(1.6, 0.55) : v_paint.xy * vec2(0.5, 0.35);
	// hair is painted lock by lock, along its fall
	if (hair) q = vec2(v_strand, v_paint.y * 0.12 + v_strand * 0.05);
	vec4 b = texture(g_brush, q + v_paint.z * 0.3);
	vec4 d = texture(g_dabs, q * 1.7);
	vec3 alb = COLOR.rgb;
	float lum = dot(alb, vec3(0.33));
	// washes: cooler in the thin paint, warmer in the thick
	alb *= mix(vec3(0.80, 0.86, 0.98), vec3(1.14, 1.08, 0.98), b.r * 0.6 + d.r * 0.4);
	if (hair) alb *= mix(vec3(0.70, 0.77, 0.90), vec3(1.0), smoothstep(0.30, 0.55, b.g * 0.6 + d.r * 0.4));
	ALBEDO = mix(alb, dusk(alb), 0.6);
	NORMAL = (VIEW_MATRIX * vec4(wn, 0.0)).xyz;
	// warm rim, as every painted figure has
	float rim = 1.0 - max(dot(wn, normalize(CAMERA_POSITION_WORLD - wp)), 0.0);
	EMISSION = alb * g_sun_col * 0.75 * smoothstep(0.58, 0.72, rim) * smoothstep(-0.2, 0.3, dot(wn, g_sun_dir)) * (1.0 - g_air.z);
	EMISSION += alb * vec3(0.55, 0.36, 0.22) * g_air.z;
	if (v_paint.w < 0.5) EMISSION += vec3(3.2, 1.75, 0.70) * (0.9 + 0.1 * sin(g_time * 11.0));
	if (passing) {
		// friction: the cut glows, and scorched streaks are dragged along the way out
		vec3 side = abs(gate.y) > 0.6 ? vec3(wp.x + wp.z, 0.0, wp.x - wp.z) : vec3(wp.y, 0.0, wp.x + wp.z);
		float n = texture(g_dabs, side.xz * 1.3 + vec2(0.0, g_time * 2.3)).r;
		float drag = texture(g_dabs, vec2(side.x * 3.1 + side.z * 1.7, past * 0.45 - g_time * 1.4)).r;
		float cut = 1.0 - smoothstep(0.02, 0.05 + 0.13 * n, past);
		float streak = smoothstep(0.52, 0.72, drag) * exp(-past * 2.6);
		float veil = exp(-past * 1.5) * 0.35;
		EMISSION += vec3(0.50, 1.55, 2.30) * (cut * 1.3 + streak * 1.1) + vec3(0.03, 0.16, 0.26) * veil;
		ALBEDO *= 1.0 - 0.8 * max(cut, streak);
	}
	ROUGHNESS = b.r;
	// 0.97: the contour pass gives characters their own line
#ifdef PHONE
	vec3 paint = ALBEDO, nn = normalize(wn);
	float tone = 0.25 + 0.5 * b.r, dim = mix(1.0, 0.75, g_air.z);
	vec3 dark_ = paint * sunlit(nn, tone, 0.0) * dim + EMISSION;
	vec3 full_ = paint * sunlit(nn, tone, sun_vis(v_body)) * dim + EMISSION;
	vec4 haze_ = vec4(0.0);
	LAY(paint, dark_, full_, haze_)
	SHOW
#endif
}
void light() {
#ifdef PHONE
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += sun_coat(smoothstep(0.35, 0.65, ATTENUATION));
	else DIFFUSE_LIGHT += lamp_coat(LIGHT_COLOR * ATTENUATION * smoothstep(-0.2, 0.4, dot(NORMAL, LIGHT)) * 0.13);
#else
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += toon(dot(NORMAL, LIGHT), 0.25 + 0.5 * ROUGHNESS, sun_vis(v_body) * smoothstep(0.35, 0.65, ATTENUATION)) * mix(1.0, 0.75, g_air.z);
	else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * smoothstep(-0.2, 0.4, dot(NORMAL, LIGHT)) * 0.13;
#endif
}
