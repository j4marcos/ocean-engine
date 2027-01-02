shader_type spatial;
// Small plants of the forest floor (reg_floresta.rs): solid leaves, vertex paint, no texture layers and no contour.
#ifdef SOLID
render_mode unshaded, cull_disabled;
#else
render_mode ambient_light_disabled, specular_disabled, cull_disabled;
#endif
stencil_mode write, compare_always, 0;
#include "common.gdshaderinc"
#if defined(PHONE) && !defined(SOLID)
#include "coats.gdshaderinc"
#endif
// is painted away, dab by dab, between .x and .y metres instead of popping
uniform vec2 shrink = vec2(0.0);
varying vec3 wp;
varying vec3 wn;
varying float v_vis;
varying vec4 v_air;
varying vec3 v_col;
varying float v_fade;

void vertex() {
	vec3 o = MODEL_MATRIX[3].xyz;
	v_fade = shrink.y > 0.0 ? 1.0 - smoothstep(shrink.x, shrink.y, distance(o, g_eye)) : 1.0;
	if (v_fade <= 0.0) VERTEX = vec3(0.0);
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	// UV2.y: how freely this part swings, in the wind and when the wizard brushes past
	vec3 k = stir(wp);
	float g = textureLod(g_noise, wp.xz / 70.0 - g_time * vec2(0.13, 0.05), 0.0).r - 0.4;
	wp.xz += (k.xy * 0.8 + vec2(1.0, 0.45) * (g * 0.5 + 0.04 * sin(g_time * 3.0 + o.x * 3.0))) * UV2.y;
	wp.y -= length(k.xy) * 0.35 * UV2.y;
	VERTEX = (inverse(MODEL_MATRIX) * vec4(wp, 1.0)).xyz;
	wn = normalize(MODEL_NORMAL_MATRIX * NORMAL);
	v_vis = sun_vis(wp + vec3(0.0, 1.0, 0.0));
	v_air = air(wp, CAMERA_POSITION_WORLD);
	// every plant has its own green
	float id = h1(floor(o.xz * 3.0));
	v_col = COLOR.rgb * mix(vec3(0.84, 0.94, 0.98), vec3(1.18, 1.08, 0.78), id);
#ifdef SOLID
	v_col = dusk(v_col) * sunlit(wn, 0.5, v_vis) + v_col * UV2.x * (0.35 + 0.65 * g_night) * vec3(0.55, 1.25, 1.20);
#endif
}
void fragment() {
	if (unpainted(wp, v_fade)) discard;
#ifdef SOLID
	ALBEDO = v_col;
	FOG = v_air;
#else
	vec4 d = brush_lod(g_dabs, wp.xz + wp.y, distance(wp, CAMERA_POSITION_WORLD), 6.0);
	ALBEDO = dusk(v_col * (0.88 + 0.24 * d.g));
	EMISSION = v_col * UV2.x * (0.35 + 0.65 * g_night) * vec3(0.55, 1.25, 1.20);
	NORMAL = normalize((VIEW_MATRIX * vec4(wn, 0.0)).xyz);
	ROUGHNESS = d.r;
#ifdef PHONE
	vec3 paint = ALBEDO, nn = normalize(FRONT_FACING ? wn : -wn);
	vec3 dark_ = paint * sunlit(nn, d.r, 0.0) + EMISSION;
	vec3 full_ = paint * sunlit(nn, d.r, v_vis) + EMISSION;
	vec4 haze_ = v_air;
	LAY(paint, dark_, full_, haze_)
	SHOW
#else
	FOG = v_air;
#endif
#endif
}
#ifndef SOLID
void light() {
#ifdef PHONE
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += sun_coat(smoothstep(0.35, 0.65, ATTENUATION));
	else DIFFUSE_LIGHT += lamp_coat(LIGHT_COLOR * ATTENUATION * smoothstep(0.0, 0.3, dot(NORMAL, LIGHT)) * 0.35);
#else
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += toon(dot(NORMAL, LIGHT), ROUGHNESS, v_vis * smoothstep(0.35, 0.65, ATTENUATION));
	else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * smoothstep(0.0, 0.3, dot(NORMAL, LIGHT)) * 0.35;
#endif
}
#endif
