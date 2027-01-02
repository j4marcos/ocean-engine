shader_type spatial;
#if defined(FAR) || defined(PHONE)
render_mode unshaded, cull_disabled;
#else
render_mode ambient_light_disabled, specular_disabled, cull_disabled;
#endif
#ifdef PHONE
// the world is where the work is done: no matrix to turn back in every corner
render_mode world_vertex_coords;
#endif
stencil_mode write, compare_always, 3;
#include "common.gdshaderinc"
uniform sampler2D card : filter_linear_mipmap, repeat_disable;
// trees closer than lod.x are whole; by lod.y only a third of the cards is left, grown to cover the rest,
// which is exactly the far mesh. From lod.z to lod.w that one dissolves into its painted card.
uniform vec4 lod = vec4(0.0);
varying vec3 vn;
varying float v_vis;
varying float v_fade;
varying vec3 v_tint;
varying vec4 v_air;
#ifdef PHONE
varying vec3 v_wp;
// the leaf in the shade, in the sun, against the sun; and how it faces the sun
varying mediump vec3 v_shade;
varying mediump vec3 v_light;
varying mediump vec3 v_glow;
varying mediump float v_k;
#endif
// SOLID: a spray is cut to shape (Mesh::pointed), so nothing has to be looked up or thrown away

void vertex() {
	vec3 o = MODEL_MATRIX[3].xyz;
	vec3 c = CUSTOM0.xyz;
#ifdef PHONE
	vec3 wc = (MODEL_MATRIX * vec4(c, 1.0)).xyz;
	c = wc;
#endif
	v_fade = 1.0;
	if (lod.w > 0.0) {
		float d = distance(o, g_eye);
#ifdef PHONE
		d *= own_way(o.xz);
#endif
		float m = smoothstep(lod.x, lod.y, d);
		float rank = COLOR.a;
		VERTEX = c + (VERTEX - c) * (rank > 0.33 ? 1.0 - smoothstep(0.0, 0.5, m - (rank - 0.33) * 0.7) : mix(1.0, 1.65, m));
		v_fade = 1.0 - smoothstep(lod.z, lod.w, d);
#ifdef PHONE
		// the painted card already stands behind: spray by spray the leaves draw back and leave it
		VERTEX = c + (VERTEX - c) * smoothstep(0.0, 0.25 + 0.6 * fract(rank * 7.3), v_fade);
		v_fade = step(0.001, v_fade);
#endif
	}
#ifdef PHONE
	vec3 wp = VERTEX;
	if (v_fade > 0.0) {
#else
	vec3 wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec3 wc = (MODEL_MATRIX * vec4(c, 1.0)).xyz;
#endif
	float g = textureLod(g_noise, wc.xz / 130.0 - g_time * vec2(0.075, 0.03), 0.0).r - 0.5;
	wp += vec3(1.0, 0.25, 0.5) * g * 1.5 * UV2.y;
#ifndef FAR
	// every spray of leaves nods on its own
	wp += 0.09 * sin(g_time * vec3(2.3, 3.1, 2.7) + wc.zxy * 1.7) * UV2.y;
	// brushed aside by the wizard, then rustling
	vec3 h = wc - g_hero;
	float near = exp(-dot(h, h) / 5.0);
	vec3 k = stir(wc) * exp(-abs(h.y) / 3.0);
	wp += vec3(k.x, -0.25 * length(k.xy), k.y) * 0.9 + h * near * 0.35;
	wp += 0.10 * sin(g_time * 17.0 + wc.zxy * 5.0) * min(length(k.xy), 1.0);
#endif
#ifdef PHONE
	vn = normalize(NORMAL);
#else
	vn = normalize(MODEL_NORMAL_MATRIX * NORMAL);
#endif
#ifndef FAR
	v_fade = min(v_fade, see_through(wp, CAMERA_POSITION_WORLD));
#endif
	float id = h1(floor(o.xz));
	v_tint = mix(vec3(0.82, 0.95, 0.95), vec3(1.28, 1.12, 0.72), id * id);
	v_vis = sun_vis(wc);
	v_air = air(wp, CAMERA_POSITION_WORLD);
#ifdef PHONE
	// leaf_light() below, taken apart
	vec3 paint = dusk(COLOR.rgb * v_tint), to = normalize(CAMERA_POSITION_WORLD - wp);
	float sun = dot(g_sun_col, vec3(0.33)), s = max(-dot(to, g_sun_dir), 0.0);
	v_k = dot(vn, g_sun_dir) * 0.5 + 0.5;
	v_shade = g_shade_col * mix(vec3(0.72, 0.92, 1.35), vec3(1.0), smoothstep(0.35, 0.8, dot(g_shade_col, vec3(0.33)) / sun));
	v_light = paint * (g_sun_col - v_shade);
	v_shade *= paint;
	v_shade += paint * g_sun_col * vec3(3.4, 1.25, 0.42) * smoothstep(0.42, 0.16, g_sun_dir.y) * (1.0 - g_night) * (0.55 + 0.45 * v_vis) * smoothstep(0.80, 1.12, 1.0 - abs(dot(vn, to))) * s * s;
	v_glow = paint * g_sun_col * vec3(0.55, 0.6, 0.15) * s * s * s;
	} else wp = o;
	VERTEX = wp;
	v_wp = wp;
#else
	VERTEX = (inverse(MODEL_MATRIX) * vec4(wp, 1.0)).xyz;
#endif
}
vec3 leaf_light(vec3 n, vec3 v, vec3 l, float tone, float vis) {
	vec3 t = toon(dot(n, l), tone, vis);
	vec3 o = mix(t * vec3(0.72, 0.92, 1.35), t, smoothstep(0.35, 0.8, dot(t, vec3(0.33)) / dot(g_sun_col, vec3(0.33))));
	float s = max(dot(-v, l), 0.0);
	// translucent rim when looking into the sun
	o += g_sun_col * vec3(0.55, 0.6, 0.15) * smoothstep(0.5, 0.75, tone) * vis * s * s * s;
	// far crowns against a low sun: a warm rim where the mass turns away
	float low = smoothstep(0.42, 0.16, g_sun_dir.y) * (1.0 - g_night);
	return o + g_sun_col * vec3(3.4, 1.25, 0.42) * low * (0.55 + 0.45 * v_vis) * smoothstep(0.80, 1.12, 1.0 - abs(dot(n, v)) + (tone - 0.5) * 0.6) * s * s;
}
void fragment() {
#ifdef SOLID
#ifndef FAR
	if (unpainted(v_wp, v_fade * 3.0 - 2.0)) discard;
#endif
	mediump vec2 k = shares(v_k, 0.5);
	ALBEDO = v_shade * k.x + (v_light * k.y + v_glow * 0.35) * v_vis;
	FOG = v_air;
#else
	vec4 t = texture(card, UV);
#ifdef PHONE
	// the last dabs of a bough that is cut away would hang in the air
	if (unpainted(v_wp, v_fade * 3.0 - 2.0)) discard;
#else
	if (faded(FRAGCOORD.xy, v_fade)) discard;
#endif
	float dist = -VERTEX.z;
#ifdef PHONE
	if (t.a < mix(0.5, 0.25, clamp(dist / 250.0, 0.0, 1.0))) discard;
	mediump float tone = mix(t.r, 0.5, smoothstep(15.0, 110.0, dist) * 0.75);
	mediump vec2 k = shares(v_k, tone);
	mediump float touch = 0.76 + 0.48 * tone;
	vec3 dark_ = v_shade * (k.x * touch), full_ = dark_ + (v_light * k.y + v_glow * smoothstep(0.5, 0.75, tone)) * (v_vis * touch);
	ALBEDO = full_;
	FOG = v_air;
#else
	ALPHA = step(mix(0.5, 0.25, clamp(dist / 250.0, 0.0, 1.0)), t.a);
	ALPHA_SCISSOR_THRESHOLD = 0.5;
	// up close each leaf is a dab; farther out a spray is one flat stroke
	float tone = mix(t.r, 0.5, smoothstep(15.0, 110.0, dist) * 0.75);
	ALBEDO = dusk(COLOR.rgb * v_tint * (0.76 + 0.48 * tone));
	NORMAL = normalize((VIEW_MATRIX * vec4(vn, 0.0)).xyz);
	ROUGHNESS = tone;
	FOG = v_air;
#endif
#endif
}
#ifndef PHONE
void light() {
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += leaf_light(NORMAL, VIEW, LIGHT, ROUGHNESS, v_vis * smoothstep(0.30, 0.65, ATTENUATION));
	else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * 0.3;
}
#endif
