shader_type spatial;
// Blades of one ring of the meadow. Colour, light and tone are those of the ground they stand on, so they
// melt into it with distance; only the tips are lifted toward the light.
#ifdef SOLID
render_mode unshaded, cull_disabled, depth_draw_always, skip_vertex_transform, shadows_disabled;
#else
render_mode ambient_light_disabled, specular_disabled, cull_disabled, depth_draw_always, skip_vertex_transform, shadows_disabled;
#endif
stencil_mode write, compare_always, 0;
#include "common.gdshaderinc"
#if defined(PHONE) && !defined(SOLID)
#include "coats.gdshaderinc"
#endif
// fade in from .x to .y metres, out from .z to .w
uniform vec4 span = vec4(-2.0, -1.0, 28.0, 38.0);
uniform float size = 1.0;
varying vec3 v_col;
varying vec4 v_air;
varying float v_vis;
varying float v_tone;
// how much of a blade is there already
varying float v_there;

void vertex() {
	// UV = root inside the tile, COLOR = three randoms and kind (blade 0, flower 1), UV2 = across, height 0..1
	vec3 root = (MODEL_MATRIX * vec4(UV.x, 0.0, UV.y, 1.0)).xyz;
	vec2 p = root.xz;
	vec2 uv = world_uv(p);
	float d = distance(p, g_eye.xz);
	float r = COLOR.r, t = UV2.y;
	float y = textureLod(g_height, uv, 0.0).r;
	d = length(vec2(d, max(g_eye.y - y - 25.0, 0.0)));
	vec3 shape = VERTEX;
	// most blades end here: out of their ring, or on ground where nothing grows
	VERTEX = vec3(0.0, 0.0, 1e4);
	float j = (r - 0.5) * 0.35;
	float vis = smoothstep(span.x, span.y, d * (1.0 + j)) * (1.0 - smoothstep(span.z, span.w, d * (1.0 + j)));
	if (vis > 0.0) {
		vec4 sp = textureLod(g_splat, uv, 0.0);
		vec3 nm = textureLod(g_normal, uv, 0.0).xyz;
		vec3 n = vec3(nm.x * 2.0 - 1.0, 0.0, nm.y * 2.0 - 1.0);
		n.y = sqrt(max(1.0 - dot(n.xz, n.xz), 0.01));
		float macro = textureLod(g_noise, p / 1500.0, 0.0).r;
		float meso = textureLod(g_noise, p.yx / 260.0, 0.0).r;
		vec4 patchy = textureLod(g_noise, p / 37.0, 0.0);
		float woods = smoothstep(0.35, 0.5, sp.r);
		float oldf = old_forest(p);
		// where grass may grow, thinning out instead of stopping
		float room = smoothstep(1.4, 2.6, y) * (1.0 - smoothstep(0.22, 0.50, sp.b)) * (1.0 - smoothstep(0.12, 0.24, 1.0 - n.y)) * (1.0 - smoothstep(470.0, 600.0, y));
		room *= 1.0 - woods * mix(0.80, 0.45, oldf) * smoothstep(0.35, 0.6, patchy.g + 0.1);
		room *= smoothstep(150.0, 185.0, distance(p, vec2(3250.0, -1050.0))) * (1.0 - paved(p, y));
		room *= 1.0 - 0.75 * smoothstep(0.3, 0.6, sp.g);
		// drifts: lawn, knee-high waves, bare spots where only the painted ground shows
		float tall = smoothstep(0.38, 0.70, patchy.r * 0.7 + meso * 0.3);
		float keep = step(COLOR.g, room * mix(0.60, 1.0, smoothstep(0.30, 0.52, patchy.g * 0.5 + patchy.r * 0.5)));
		float s = keep * smoothstep(0.0, 0.3, room) * mix(0.55, 1.30, tall) * (0.7 + 0.6 * r);
		float flower = step(0.5, COLOR.a);
		float drift = textureLod(g_noise, p / 88.0 + 0.3, 0.0).g;
		s = mix(s, keep * step(0.50 + 0.3 * COLOR.b, drift) * mix(0.55, 1.0, tall), flower);
		// a circle engraved here (ritual.rs) keeps the ground bare
		s *= 1.0 - g_seal.w * (1.0 - smoothstep(2.35, 2.75, distance(p, g_seal.xy))) * step(abs(y - g_seal.z), 3.0);
		if (s > 0.004) {
			vec3 v = shape * size * s;
			// wind travels in broad waves, each blade adds its own shiver
			float gust = textureLod(g_noise, p / 70.0 - g_time * vec2(0.13, 0.05), 0.0).r - 0.38;
			float b2 = t * t * s * size;
			v.xz += vec2(1.0, 0.45) * b2 * (gust * 1.15 + 0.05 * sin(g_time * 4.0 + r * 40.0));
			vec3 k = stir(root);
			vec2 push = k.xy * t * 0.85 * size;
			v.xz += push;
			v.y *= 1.0 - 0.75 * min(length(k.xy), 1.0) * t;
			vec3 wp = vec3(p.x, y - 0.03, p.y) + v;

			vec4 b = brush_v(g_brush, p, d, 15.0);
			vec4 db = brush_v(g_dabs, p, d, 22.0);
			vec3 col = turf(p, sp, b, db, macro, texture(g_noise, p.yx / 260.0).r);
			col = mix(col, forest_floor(p, y, b, db, meso) * vec3(0.8, 1.25, 0.8), woods * (1.0 - 0.6 * oldf) * 0.7);
			col *= mix(0.72, 1.12, smoothstep(0.30, 0.62, nm.z));
			// one flat colour per blade, tips catch the sky
			float near = 1.0 - smoothstep(25.0, 170.0, d);
			vec3 tip = col * vec3(1.55, 1.38, 1.0) + vec3(0.035, 0.04, 0.0);
			v_col = mix(col * mix(1.0, 0.86, near), mix(col, tip, 0.45 + 0.55 * COLOR.b), t * mix(0.35, 1.0, near));
			if (flower > 0.5 && UV2.x > 1.5) {
				float h = fract(drift * 5.0 + macro * 3.0);
				v_col = h < 0.3 ? vec3(0.95, 0.93, 0.86) : (h < 0.55 ? vec3(0.96, 0.74, 0.16) : (h < 0.78 ? vec3(0.36, 0.46, 0.92) : vec3(0.92, 0.36, 0.33)));
				v_col *= 0.8 + 0.3 * COLOR.b;
				if (UV2.x > 2.5) v_col = vec3(0.85, 0.55, 0.12);
			}
			v_vis = sun_vis(vec3(p.x, y, p.y));
			v_tone = mix(0.5, b.r, 0.85);
			v_there = vis;
			v_air = air(wp, CAMERA_POSITION_WORLD);
			VERTEX = (VIEW_MATRIX * vec4(wp, 1.0)).xyz;
			NORMAL = (VIEW_MATRIX * vec4(normalize(n + vec3(v.x, 0.0, v.z) * 0.12), 0.0)).xyz;
#ifdef PHONE
			vec3 paint = dusk(v_col), nn = normalize(n + vec3(v.x, 0.0, v.z) * 0.12);
			vec3 dark_ = paint * sunlit(nn, v_tone, 0.0);
			vec3 full_ = paint * sunlit(nn, v_tone, v_vis);
			vec4 haze_ = v_air;
#ifdef SOLID
			v_col = full_;
#else
			LAY(paint, dark_, full_, haze_)
#endif
#endif
		}
	}
}
void fragment() {
	// drawn after the opaque pass: its many blades then skip the depth prepass and run only once
	ALPHA = v_there;
#ifdef SOLID
	ALBEDO = v_col;
	FOG = v_air;
#elif defined(PHONE)
	SHOW
#else
	ALBEDO = dusk(v_col);
	if (!FRONT_FACING) NORMAL = -NORMAL;
	FOG = v_air;
#endif
}
#ifndef SOLID
void light() {
#ifdef PHONE
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += sun_coat(smoothstep(0.35, 0.65, ATTENUATION));
	else DIFFUSE_LIGHT += lamp_coat(LIGHT_COLOR * ATTENUATION * 0.3);
#else
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += toon(dot(NORMAL, LIGHT), v_tone, v_vis * smoothstep(0.35, 0.65, ATTENUATION));
	else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * 0.3;
#endif
}
#endif
