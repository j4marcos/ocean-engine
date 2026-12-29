shader_type spatial;
render_mode unshaded, cull_back, depth_draw_always, shadows_disabled, skip_vertex_transform;
stencil_mode write, compare_always, 0;
#include "common.gdshaderinc"
uniform sampler2D screen : hint_screen_texture, repeat_disable, filter_linear;
uniform sampler2D depth_tex : hint_depth_texture, repeat_disable, filter_nearest;
uniform vec2 lotus = vec2(2750.0, 350.0);
varying vec3 wp;

void vertex() {
	vec3 p = vec3(VERTEX.x + CAMERA_POSITION_WORLD.x, 0.0, VERTEX.z + CAMERA_POSITION_WORLD.z);
	float d = length(VERTEX.xz);
	float shore = smoothstep(-1.0, -9.0, textureLod(g_height, world_uv(p.xz), 0.0).r);
	float k = (1.0 - smoothstep(150.0, 1200.0, d)) * shore;
	p.y = k * (0.45 * sin(p.x * 0.045 + g_time * 1.1) + 0.35 * sin(p.z * 0.07 - g_time * 1.3 + p.x * 0.02));
	wp = p;
	VERTEX = (VIEW_MATRIX * vec4(p, 1.0)).xyz;
}
vec3 at_depth(vec2 uv, mat4 ip) {
	float d = textureLod(depth_tex, uv, 0.0).r;
#if CURRENT_RENDERER == RENDERER_COMPATIBILITY
	d = d * 2.0 - 1.0;
#endif
	vec4 v = ip * vec4(uv * 2.0 - 1.0, d, 1.0);
	return v.xyz / v.w;
}
void fragment() {
	vec2 p = wp.xz;
	bool outside = any(greaterThan(abs(p), vec2(WORLD * 0.5 - 8.0)));
	float ground = outside ? -40.0 : texture(g_height, world_uv(p)).r;
	float dep = max(wp.y - ground, 0.0);
	float dist = length(VERTEX);
	vec3 vdir = normalize(wp - CAMERA_POSITION_WORLD);

	float n1 = texture(g_noise, p / 210.0 + g_time * vec2(0.006, 0.003)).r;
	float n2 = texture(g_noise, p.yx / 63.0 - g_time * vec2(0.012, 0.009)).r;
	float big = texture(g_noise, p / 2300.0).r;
	vec4 br = brush_lod(g_brush, p + vec2(n1, n2) * 14.0 + g_time * vec2(1.1, 0.3), dist, 34.0);
	vec4 br2 = brush_lod(g_brush, p * vec2(0.55, 1.4) - g_time * vec2(0.8, 0.5), dist, 60.0);

	// flat tone steps between shallow turquoise and deep blue
	float k = 1.0 - exp(-dep * 0.085);
	k += (br.r - 0.5) * 0.30 + (big - 0.5) * 0.5;
	vec3 c = g_water_shallow;
	c = mix(c, mix(g_water_shallow, g_water_deep, 0.45), smoothstep(0.30, 0.34, k));
	c = mix(c, mix(g_water_shallow, g_water_deep, 0.78), smoothstep(0.56, 0.60, k));
	c = mix(c, g_water_deep, smoothstep(0.80, 0.85, k));
	float vis = sun_vis(wp);
	c *= mix(0.72, 1.0, vis);

	// reflection
	float calm = 1.0 - smoothstep(6.0, 16.0, dep);
	float amp = mix(0.10, 0.035, calm) / (1.0 + dist * 0.002);
	vec3 n = normalize(vec3((n1 - 0.5) * amp * 2.0 + (br.g - 0.5) * amp, 1.0, (n2 - 0.5) * amp * 3.0 + (br.r - 0.5) * amp * 1.4));
	// rings the wizard leaves: they tilt the mirror and catch a drawn highlight on the crest
	float ring = 0.0;
	if (dist < 60.0) {
		float h0 = stir(wp).b;
		vec2 g = vec2(stir(wp + vec3(0.5, 0.0, 0.0)).b, stir(wp + vec3(0.0, 0.0, 0.5)).b) - h0;
		n = normalize(n - vec3(g.x, 0.0, g.y) * 0.9);
		ring = smoothstep(0.10, 0.16, h0 + (br.r - 0.5) * 0.08) - 0.6 * smoothstep(0.08, 0.14, -h0);
	}
	float fres = 0.05 + 0.95 * pow(1.0 - max(dot(-vdir, vec3(0.0, 1.0, 0.0)), 0.0), 4.0);
	vec3 r = reflect(vdir, n);
	r.y = abs(r.y);
	vec3 refl = sky_grad(r);
	vec2 cp = r.xz / (r.y + 0.25);
	float cn = texture(g_noise, cp * 0.16 + g_time * 0.0009).r;
	refl = mix(refl, g_cloud_mid, smoothstep(0.53, 0.56, cn) * mix(0.18, 0.75, calm) * (1.0 - 0.75 * g_night));
	refl = mix(refl, g_cloud_lit, smoothstep(0.62, 0.64, cn) * mix(0.15, 0.75, calm) * (1.0 - 0.8 * g_night));
	// what the screen already shows comes first; the bank march only fills the rest
	vec4 ssr = vec4(0.0);
	if (fres > 0.08 && dist < 2500.0) {
		vec3 rv = (VIEW_MATRIX * vec4(r, 0.0)).xyz;
		float jit = fract(52.98 * fract(dot(FRAGCOORD.xy, vec2(0.0671, 0.00584))));
		float t = 2.0 + dist * 0.01;
		float prev = 0.0;
		for (int i = 0; i < 18; i++) {
			vec3 q = VERTEX + rv * (t * (0.9 + 0.2 * jit));
			vec4 cl = PROJECTION_MATRIX * vec4(q, 1.0);
			vec2 uv = cl.xy / cl.w * 0.5 + 0.5;
			if (cl.w <= 0.0 || any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) break;
			float dz = at_depth(uv, INV_PROJECTION_MATRIX).z - q.z;
			if (dz > 0.0 && dz < (t - prev) * 2.2 + 3.0) {
				float a = prev, b = t;
				for (int j = 0; j < 4; j++) {
					float m = (a + b) * 0.5;
					vec4 c2 = PROJECTION_MATRIX * vec4(VERTEX + rv * m, 1.0);
					uv = c2.xy / c2.w * 0.5 + 0.5;
					if (at_depth(uv, INV_PROJECTION_MATRIX).z > (VERTEX + rv * m).z) b = m; else a = m;
				}
				vec2 e = smoothstep(vec2(0.0), vec2(0.22, 0.10), uv) * smoothstep(vec2(0.0), vec2(0.22, 0.10), 1.0 - uv);
				ssr = vec4(textureLod(screen, uv, 0.0).rgb, e.x * e.y);
				break;
			}
			prev = t;
			t *= 1.36;
		}
	}
	if (ssr.a < 0.98 && r.y < 0.5 && fres > 0.08 && dist < 3000.0) {
		// off-screen banks: walk the heightmap so the mirror never runs out at the frame edge
		float t = 12.0;
		for (int i = 0; i < 10; i++) {
			vec3 q = wp + r * t;
			float gh = textureLod(g_height, world_uv(q.xz), 1.0).r;
			if (gh > q.y) {
				vec4 qs = textureLod(g_splat, world_uv(q.xz), 2.0);
				vec3 bank = mix(vec3(0.30, 0.38, 0.11), vec3(0.06, 0.17, 0.06), smoothstep(0.2, 0.5, qs.r + (br.r - 0.5) * 0.4));
				bank = dusk(bank) * mix(g_shade_col, g_sun_col, 0.35);
				vec4 fg = air(q, CAMERA_POSITION_WORLD);
				refl = mix(bank, fg.rgb, fg.a);
				break;
			}
			t *= 1.42;
		}
	}
	// the ancient tree has its own mirror card, so its reflection survives leaving the frame
	vec2 tw = vec2(1750.0, 1750.0) - p;
	float td = length(tw);
	if (ssr.a < 0.98 && td > 45.0 && td < 700.0) {
		vec2 tn = tw / td;
		float along = dot(r.xz, tn);
		if (along > 0.05) {
			float tt = td / along;
			float tu = dot(r.xz * tt, vec2(-tn.y, tn.x));
			float th = r.y * tt - 6.0 + (br.g - 0.5) * 5.0;
			tu += (br.r - 0.5) * 7.0;
			float crown = length(vec2(tu / 41.0, (th - 34.0) / (th > 34.0 ? 18.0 : 12.0)));
			float trunk = abs(tu) - 3.4 - 7.0 * pow(clamp(1.0 - th / 26.0, 0.0, 1.0), 4.0);
			vec3 tc = dusk(mix(vec3(0.05, 0.13, 0.05), vec3(0.12, 0.22, 0.07), step(0.55, br2.r))) * mix(g_shade_col, g_sun_col, 0.3);
			if (th < 30.0 && trunk < 0.0) refl = dusk(vec3(0.16, 0.08, 0.05)) * mix(g_shade_col, g_sun_col, 0.3);
			if (crown < 1.0) refl = tc;
		}
	}
	refl = mix(refl, ssr.rgb, ssr.a);
	c = mix(c, refl, clamp(fres * mix(0.55, 1.0, calm), 0.0, 0.92));

	// sun glitter as hard dabs
	vec3 h = normalize(g_sun_dir - vdir);
	float sp = pow(max(dot(normalize(n + vec3((br2.r - 0.5) * 0.22, 0.0, (br2.g - 0.5) * 0.22)), h), 0.0), 180.0);
	c += g_sun_col * step(0.42, sp) * vis * mix(0.8, 0.35, g_night);

	// white strokes on open water
	vec4 fl = brush_lod(g_dabs, (p + vec2(n2, n1) * 46.0) * vec2(0.62, 1.0) + g_time * vec2(0.7, 0.2), dist, 40.0);
	float dash = step(0.965, fl.r) * step(0.5, fl.g + (n1 - 0.5) * 1.4) * smoothstep(4.0, 12.0, dep);
	c = mix(c, mix(g_water_shallow, vec3(1.0), 0.65) * mix(g_shade_col, g_sun_col, 0.7), dash * 0.55 * (1.0 - g_night * 0.6));

	// foam: broken net close to shore plus travelling surf lines on the open coast
	float open = smoothstep(0.35, 0.8, textureLod(g_splat, world_uv(p), 3.0).b);
	vec2 wq = p + (vec2(n1, n2) - 0.5) * 9.0;
	float net = texture(g_noise, wq / 95.0 + g_time * 0.004).b;
	float net2 = texture(g_noise, wq.yx / 41.0 - g_time * 0.006).b;
	float edge = exp(-dep * 0.36);
	float surf = 0.5 + 0.5 * sin(dep * 1.15 + g_time * 1.0 + n1 * 9.0);
	float foam = step(net + net2 * 0.45, edge * (0.18 + 0.62 * surf) * 0.8);
	foam = max(foam, step(dep, 0.22 + 0.25 * n2 + 0.2 * surf));
	foam *= 1.0 - smoothstep(1500.0, 3500.0, dist) * 0.7;
	// sheltered water stays glassy
	float inland = max(1.0 - smoothstep(400.0, 520.0, distance(p, vec2(1750.0, 1750.0))), 1.0 - smoothstep(380.0, 480.0, distance(p, lotus)));
	foam *= 1.0 - inland * 0.93;
	c = mix(c, vec3(0.96, 0.98, 0.95) * mix(g_shade_col * 1.2, g_sun_col, vis), foam * mix(0.75, 0.92, open));

	c += ring * 0.30 * mix(g_shade_col, g_sun_col, vis);
	ALBEDO = c;
	// close by, the water is clear enough to see the bed and the fish
	float clear = (1.0 - smoothstep(18.0, 75.0, dist)) * (1.0 - fres);
	float body = mix(smoothstep(0.4, 2.2, dep), smoothstep(0.2, 7.0, dep) * 0.30 + 0.24 + 0.46 * smoothstep(8.0, 13.5, dep + (br.r - 0.5) * 3.0), clear);
	ALPHA = max(max(foam, abs(ring) * 0.5), max(body, clamp(fres * 1.6, 0.0, 1.0))) * clamp(dep * 1.6, 0.0, 1.0);
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
