shader_type spatial;
render_mode unshaded, cull_back, depth_draw_always, shadows_disabled, skip_vertex_transform;
stencil_mode write, compare_always, 0;
#include "common.gdshaderinc"
// FAR (phones): the sea beyond the reach of mirrors, wakes and foam nets, see engine.rs
#if !defined(FAR) && !defined(SOLID)
uniform sampler2D screen : hint_screen_texture, repeat_disable, filter_linear;
uniform sampler2D depth_tex : hint_depth_texture, repeat_disable, filter_nearest;
#endif
uniform vec2 lotus = vec2(2750.0, 350.0);
uniform vec2 lighthouse = vec2(-2620.0, 2260.0);
varying vec3 wp;
#ifdef PHONE
varying vec4 v_air;
// broad colour, open coast: too broad to be asked for in every pixel
varying mediump vec2 v_broad;
varying mediump float v_cloud;
#ifdef SOLID
// the sky in a still sea; a: how much of it shows at this angle
varying mediump vec4 v_mirror;
#endif
// fewer, longer steps: the sea fills the screen there and every one of its pixels walks them
const int MARCH = 8, CLOSE_IN = 3;
const float STRIDE = 1.95, MIRROR = 700.0, LEAST = 0.12;
#else
const int MARCH = 18, CLOSE_IN = 4, BANK = 10;
const float STRIDE = 1.36, BANK_STRIDE = 1.42, MIRROR = 2500.0, LEAST = 0.08;
#endif
// where the wizard skimmed the water: xz, time, strength; a ring buffer, `head` is the newest
uniform vec4 trail[40];
uniform int head = 0;
uniform vec4 trail_box = vec4(1e9, 1e9, -1e9, -1e9);

// Wake of a boat: x = foam of the churned track and of the two arms, y = water pushed up between them.
vec2 wake(vec2 p, vec4 b) {
	if (any(lessThan(p, trail_box.xy)) || any(greaterThan(p, trail_box.zw))) return vec2(0.0);
	vec2 o = vec2(0.0);
	for (int k = 0; k < 39; k++) {
		vec4 m = trail[(head - k + 40) % 40], n = trail[(head - k + 39) % 40];
		// newest first: past the first dead or wrapped point there is nothing left
		if (n.z > m.z || g_time - n.z > 5.5) break;
		if (max(m.w, n.w) < 0.02) continue;
		vec2 d = m.xy - n.xy;
		float l2 = dot(d, d);
		if (l2 < 1e-4) continue;
		float t = dot(p - n.xy, d) / l2;
		if (t < -0.15 || t > 1.15) continue;
		t = clamp(t, 0.0, 1.0);
		float s = mix(n.w, m.w, t), age = g_time - mix(n.z, m.z, t);
		float q = distance(p, n.xy + d * t);
		if (q > 8.0) continue;
		float life = 1.0 - smoothstep(1.2, 5.0, age);
		// metres since the wizard passed: a fast wake opens over its length, not over its age
		float run = age * min(sqrt(l2) / max(m.z - n.z, 0.004), 45.0);
		float w = 0.12 + 5.4 * s * (1.0 - exp(-run * 0.055 - age * 0.25));
		// two crests, thin at the bow, torn into slanted strokes as they roll outwards
		float arm = 1.0 - smoothstep(0.0, 0.10 + 0.030 * run + 0.22 * age, abs(q - w));
		arm *= smoothstep(0.34 + 0.12 * age, 0.52 + 0.12 * age, b.r * 0.60 + 0.42 * (0.5 + 0.5 * sin(run * 0.9 + q * 2.6)));
		// churned track: patches that thin out behind the broom
		float mid = (1.0 - smoothstep(0.10, 0.35 + 0.045 * run + 0.35 * age, q)) * (1.0 - smoothstep(0.4, 3.0, age));
		mid *= smoothstep(0.40 + 0.10 * age, 0.54 + 0.10 * age, b.g * 0.72 + 0.28 * (0.5 + 0.5 * sin(run * 1.7 - q * 3.0)));
		float in_ = 1.0 - smoothstep(w * 0.6, w * 1.15, q);
		float ladder = in_ * smoothstep(0.62, 0.85, 0.5 + 0.5 * sin(run * 0.75 + q * 2.6) + (b.r - 0.5) * 0.5);
		o = max(o, vec2(max(arm, mid) * life * smoothstep(0.0, 0.25, s), max(in_ * 0.55, ladder) * life * s));
	}
	return o;
}

void vertex() {
	vec3 p = vec3(VERTEX.x + CAMERA_POSITION_WORLD.x, 0.0, VERTEX.z + CAMERA_POSITION_WORLD.z);
	float d = length(VERTEX.xz);
	float shore = smoothstep(-1.0, -9.0, textureLod(g_height, world_uv(p.xz), 0.0).r);
	float k = (1.0 - smoothstep(150.0, 1200.0, d)) * shore;
	p.y = k * (0.45 * sin(p.x * 0.045 + g_time * 1.1) + 0.35 * sin(p.z * 0.07 - g_time * 1.3 + p.x * 0.02));
	wp = p;
#ifdef PHONE
	v_air = air(wp, CAMERA_POSITION_WORLD);
	v_cloud = cloud_vis(wp);
#ifdef SOLID
	v_cloud *= hill_vis(wp);
	vec3 see = normalize(wp - CAMERA_POSITION_WORLD);
	float gl = 1.0 - max(-see.y, 0.0);
	gl *= gl;
	v_mirror = vec4(sky_grad(vec3(see.x, abs(see.y), see.z)), 0.05 + 0.95 * gl * gl);
#endif
	v_broad = vec2(textureLod(g_noise, p.xz / 2300.0, 0.0).r, smoothstep(0.35, 0.8, textureLod(g_splat, world_uv(p.xz), 3.0).b));
#endif
	VERTEX = (VIEW_MATRIX * vec4(p, 1.0)).xyz;
}
#if !defined(FAR) && !defined(SOLID)
vec3 at_depth(vec2 uv, mat4 ip) {
	float d = textureLod(depth_tex, uv, 0.0).r;
#if CURRENT_RENDERER == RENDERER_COMPATIBILITY
	d = d * 2.0 - 1.0;
#endif
	vec4 v = ip * vec4(uv * 2.0 - 1.0, d, 1.0);
	return v.xyz / v.w;
}
#endif
#ifdef SOLID
// The same sea in flat paints: depth in four steps, threads of light, foam, his wake. No mirror of the land: that asks
// for a copy of the whole picture, and this chip builds its picture tile by tile.
void fragment() {
	vec2 p = wp.xz;
	float ground = any(greaterThan(abs(p), vec2(WORLD * 0.5 - 8.0))) ? -40.0 : texture(g_height, world_uv(p)).r;
	float dep = max(wp.y - ground, 0.0), dist = length(VERTEX);
	vec4 wide = texture(g_noise, p / 210.0 + g_time * vec2(0.006, 0.003));
	vec4 pa = texture(g_noise, (p + (wide.rg - 0.5) * 75.0) / 130.0 + g_time * vec2(0.0035, -0.002));
	float k = 1.0 - exp(-dep * 0.085) + (wide.g - 0.5) * 0.40 + (v_broad.x - 0.5) * 0.5;
	vec3 c = mix(g_water_shallow, mix(g_water_shallow, g_water_deep, 0.45), smoothstep(0.30, 0.34, k));
	c = mix(c, mix(g_water_shallow, g_water_deep, 0.78), smoothstep(0.56, 0.60, k));
	c = mix(c, g_water_deep, smoothstep(0.80, 0.85, k));
	float fine = 1.0 - smoothstep(250.0, 1400.0, dist);
	c = mix(c, c * vec3(1.18, 0.80, 1.10) + g_water_deep * vec3(0.10, 0.0, 0.06), smoothstep(0.50, 0.54, pa.g) * 0.55);
	c = mix(c, mix(g_water_shallow, g_water_deep, 0.35), (1.0 - smoothstep(0.014, 0.026, abs(pa.r - 0.5))) * 0.55 * fine);
	c = mix(c, mix(g_water_shallow, vec3(0.75, 1.0, 0.95), 0.35), (1.0 - smoothstep(0.005, 0.011, abs(pa.g - 0.47))) * 0.45 * fine);
	c *= mix(0.72, 1.0, v_cloud);
	float calm = 1.0 - smoothstep(6.0, 16.0, dep), fres = v_mirror.a;
	vec3 refl = mix(v_mirror.rgb, g_cloud_mid, smoothstep(0.55, 0.57, wide.r) * mix(0.18, 0.5, calm) * (1.0 - 0.75 * g_night));
	c = mix(c, refl, clamp(fres * mix(0.50, 0.92, calm), 0.0, 0.88));
	// sun glitter as hard dabs
	vec3 h = normalize(g_sun_dir - normalize(wp - CAMERA_POSITION_WORLD));
	float sp = dot(normalize(vec3((pa.r - 0.5) * 0.34, 1.0, (pa.g - 0.5) * 0.34)), h);
	c += g_sun_col * step(0.9952, sp) * v_cloud * mix(0.8, 0.35, g_night);
	// foam along the coast, and rolling in under the lighthouse
	float net = pa.b + wide.b * 0.45, surf = 0.5 + 0.5 * sin(dep * 1.15 + g_time + wide.r * 9.0);
	float foam = max(step(net, exp(-dep * 0.36) * (0.18 + 0.62 * surf) * 0.8), step(dep, 0.30 + 0.25 * wide.g + 0.2 * surf));
	float rough = 1.0 - smoothstep(150.0, 330.0, distance(p, lighthouse));
	if (rough > 0.0) foam = max(foam, step(net, rough * (0.10 + 0.52 * (0.5 + 0.5 * sin(dep * 0.42 + g_time * 0.8 + wide.r * 14.0)) * exp(-dep * 0.045))));
	foam *= (1.0 - smoothstep(1500.0, 3500.0, dist) * 0.7) * (1.0 - 0.93 * max(1.0 - smoothstep(400.0, 520.0, distance(p, vec2(1750.0, 1750.0))), 1.0 - smoothstep(380.0, 480.0, distance(p, lotus))));
	c = mix(c, vec3(0.96, 0.98, 0.95) * mix(g_shade_col * 1.2, g_sun_col, v_cloud), foam * mix(0.75, 0.92, v_broad.y));
#ifndef FAR
	if (all(greaterThan(p, trail_box.xy - 1.0)) && all(lessThan(p, trail_box.zw + 1.0))) {
		vec2 wk = wake(p + (pa.rg - 0.5) * 0.5, texture(g_brush, p / 5.0));
		c = mix(c, mix(g_water_shallow, vec3(0.8, 1.0, 0.95), 0.25) * mix(g_shade_col * 1.1, g_sun_col, v_cloud * 0.8), wk.y * 0.55);
		c = mix(c, vec3(0.90, 0.95, 0.95) * mix(g_shade_col * 1.25, min(g_sun_col, vec3(1.0)), v_cloud), wk.x * 0.92);
		foam = max(foam, max(wk.x, wk.y * 0.7));
	}
#endif
	ALBEDO = c;
	float body = 0.30 * smoothstep(0.0, 0.25, dep) + 0.70 * (1.0 - exp(-dep * 1.25));
	ALPHA = max(foam, max(body, clamp(fres * 1.6, 0.0, 1.0))) * clamp(dep * 1.6, 0.0, 1.0);
	FOG = v_air;
}
#else
void fragment() {
	vec2 p = wp.xz;
	bool outside = any(greaterThan(abs(p), vec2(WORLD * 0.5 - 8.0)));
	float ground = outside ? -40.0 : texture(g_height, world_uv(p)).r;
	float dep = max(wp.y - ground, 0.0);
	float dist = length(VERTEX);
	vec3 vdir = normalize(wp - CAMERA_POSITION_WORLD);

	vec4 wide = texture(g_noise, p / 210.0 + g_time * vec2(0.006, 0.003));
	float n1 = wide.r;
	float n2 = texture(g_noise, p.yx / 63.0 - g_time * vec2(0.012, 0.009)).r;
#ifdef PHONE
	float big = v_broad.x;
#else
	float big = texture(g_noise, p / 2300.0).r;
#endif
	vec4 br = brush_lod(g_brush, p + vec2(n1, n2) * 14.0 + g_time * vec2(1.1, 0.3), dist, 34.0);
#ifdef PHONE
	vec4 br2 = br.grba;
#else
	vec4 br2 = brush_lod(g_brush, p * vec2(0.55, 1.4) - g_time * vec2(0.8, 0.5), dist, 60.0);
#endif

	// flat tone steps between shallow turquoise and deep blue
	float k = 1.0 - exp(-dep * 0.085);
	k += (br.r - 0.5) * 0.30 + (big - 0.5) * 0.5;
	vec3 c = g_water_shallow;
	c = mix(c, mix(g_water_shallow, g_water_deep, 0.45), smoothstep(0.30, 0.34, k));
	c = mix(c, mix(g_water_shallow, g_water_deep, 0.78), smoothstep(0.56, 0.60, k));
	c = mix(c, g_water_deep, smoothstep(0.80, 0.85, k));
	// slow currents: long threads of light and violet that curl through the body of the water
#ifdef PHONE
	vec2 cw = p + (wide.rg - 0.5) * 75.0;
#else
	vec2 cw = p + (vec2(n1, texture(g_noise, p / 170.0 - g_time * 0.004).g) - 0.5) * 75.0;
#endif
#ifdef PHONE
	// one reading gives a thread and a net of foam
	vec4 pa = texture(g_noise, cw / 130.0 + g_time * vec2(0.0035, -0.002)), pb = texture(g_noise, cw.yx / 56.0 - g_time * 0.003);
	float cu = pa.r, cv = pb.r;
#else
	float cu = texture(g_noise, cw / 150.0 + g_time * vec2(0.0035, -0.002)).r;
	float cv = texture(g_noise, cw.yx / 64.0 - g_time * 0.003).r;
#endif
	float fine = 1.0 - smoothstep(250.0, 1400.0, dist);
	c = mix(c, c * vec3(1.18, 0.80, 1.10) + g_water_deep * vec3(0.10, 0.0, 0.06), smoothstep(0.50, 0.56, cv) * 0.55);
	c = mix(c, mix(g_water_shallow, g_water_deep, 0.35), (1.0 - smoothstep(0.012, 0.030, abs(cu - 0.5) + (br.r - 0.5) * 0.03)) * 0.55 * fine);
	c = mix(c, mix(g_water_shallow, vec3(0.75, 1.0, 0.95), 0.35), (1.0 - smoothstep(0.004, 0.012, abs(cv - 0.47) + (br.g - 0.5) * 0.02)) * 0.45 * fine);
#ifdef PHONE
	float vis = v_cloud * hill_vis(wp);
#else
	float vis = sun_vis(wp);
#endif
	c *= mix(0.72, 1.0, vis);

	// reflection
	float calm = 1.0 - smoothstep(6.0, 16.0, dep);
	float amp = mix(0.10, 0.035, calm) / (1.0 + dist * 0.002);
	vec3 n = normalize(vec3((n1 - 0.5) * amp * 2.0 + (br.g - 0.5) * amp, 1.0, (n2 - 0.5) * amp * 3.0 + (br.r - 0.5) * amp * 1.4));
#ifdef FAR
	vec2 wk = vec2(0.0);
#else
#ifdef PHONE
	vec2 wk = vec2(0.0);
	if (all(greaterThan(p, trail_box.xy - 1.0)) && all(lessThan(p, trail_box.zw + 1.0))) wk = wake(p + (br.rg - 0.5) * 0.5, texture(g_brush, p / 5.0));
#else
	vec2 wk = wake(p + (br.rg - 0.5) * 0.5, texture(g_brush, p / 5.0));
#endif
#endif
	n = normalize(n + vec3(br.r - 0.5, 0.0, br.g - 0.5) * wk.y * 0.5);
	float fres = 1.0 - max(-vdir.y, 0.0);
	fres *= fres;
	fres = 0.05 + 0.95 * fres * fres;
	vec3 r = reflect(vdir, n);
	r.y = abs(r.y);
	vec3 refl = sky_grad(r);
	vec2 cp = r.xz / (r.y + 0.25);
	float cn = texture(g_noise, cp * 0.16 + g_time * 0.0009).r;
	refl = mix(refl, g_cloud_mid, smoothstep(0.53, 0.56, cn) * mix(0.18, 0.75, calm) * (1.0 - 0.75 * g_night));
	refl = mix(refl, g_cloud_lit, smoothstep(0.62, 0.64, cn) * mix(0.15, 0.75, calm) * (1.0 - 0.8 * g_night));
	// what the screen already shows comes first; the bank march only fills the rest
	vec4 ssr = vec4(0.0);
#ifndef FAR
	if (fres > LEAST && dist < MIRROR) {
		vec3 rv = (VIEW_MATRIX * vec4(r, 0.0)).xyz;
		float jit = fract(52.98 * fract(dot(FRAGCOORD.xy, vec2(0.0671, 0.00584))));
		float t = 2.0 + dist * 0.01;
		float prev = 0.0;
#ifdef PHONE
		// a straight line stays straight on the screen: both ends are projected once, steps only add
		vec4 from = PROJECTION_MATRIX * vec4(VERTEX, 1.0), along_ = PROJECTION_MATRIX * vec4(rv, 0.0);
		float zn = PROJECTION_MATRIX[3][2], zf = PROJECTION_MATRIX[2][2];
		t *= 0.9 + 0.2 * jit;
		for (int i = 0; i < MARCH; i++) {
			vec4 cl = from + along_ * t;
			vec2 uv = cl.xy / cl.w * 0.5 + 0.5;
			if (cl.w <= 0.0 || any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) break;
			float dz = -zn / (textureLod(depth_tex, uv, 0.0).r * 2.0 - 1.0 + zf) - VERTEX.z - rv.z * t;
			if (dz > 0.0 && dz < (t - prev) * 2.2 + 3.0) {
				float a = prev, b = t;
				for (int j = 0; j < CLOSE_IN; j++) {
					float m = (a + b) * 0.5;
					vec4 c2 = from + along_ * m;
					uv = c2.xy / c2.w * 0.5 + 0.5;
					if (-zn / (textureLod(depth_tex, uv, 0.0).r * 2.0 - 1.0 + zf) > VERTEX.z + rv.z * m) b = m; else a = m;
				}
				vec2 e = smoothstep(vec2(0.0), vec2(0.22, 0.10), uv) * smoothstep(vec2(0.0), vec2(0.22, 0.10), 1.0 - uv);
				ssr = vec4(textureLod(screen, uv, 0.0).rgb, e.x * e.y);
				break;
			}
			prev = t;
			t *= STRIDE;
		}
#else
		for (int i = 0; i < MARCH; i++) {
			vec3 q = VERTEX + rv * (t * (0.9 + 0.2 * jit));
			vec4 cl = PROJECTION_MATRIX * vec4(q, 1.0);
			vec2 uv = cl.xy / cl.w * 0.5 + 0.5;
			if (cl.w <= 0.0 || any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) break;
			float dz = at_depth(uv, INV_PROJECTION_MATRIX).z - q.z;
			if (dz > 0.0 && dz < (t - prev) * 2.2 + 3.0) {
				float a = prev, b = t;
				for (int j = 0; j < CLOSE_IN; j++) {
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
			t *= STRIDE;
		}
#endif
	}
#endif
#ifndef PHONE
	if (ssr.a < 0.98 && r.y < 0.5 && fres > LEAST && dist < MIRROR * 1.2) {
		// off-screen banks: walk the heightmap so the mirror never runs out at the frame edge
		float t = 12.0;
		for (int i = 0; i < BANK; i++) {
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
			t *= BANK_STRIDE;
		}
	}
#endif
	// the ancient tree has its own mirror card, so its reflection survives leaving the frame
	vec2 tw = vec2(1750.0, 1750.0) - p;
	float td = length(tw);
#ifndef FAR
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
#endif

#ifdef PHONE
	ssr.a *= (1.0 - smoothstep(MIRROR * 0.55, MIRROR, dist)) * smoothstep(LEAST, LEAST * 1.6, fres);
#endif
	refl = mix(refl, ssr.rgb, ssr.a);
	c = mix(c, refl, clamp(fres * mix(0.50, 0.92, calm), 0.0, 0.88));

	// sun glitter as hard dabs
	vec3 h = normalize(g_sun_dir - vdir);
	float sp = pow(max(dot(normalize(n + vec3((br2.r - 0.5) * 0.22, 0.0, (br2.g - 0.5) * 0.22)), h), 0.0), 180.0);
	c += g_sun_col * step(0.42, sp) * vis * mix(0.8, 0.35, g_night);

	// white strokes on open water
#ifdef FAR
	float dash = 0.0;
#else
	vec4 fl = brush_lod(g_dabs, (p + vec2(n2, n1) * 46.0) * vec2(0.62, 1.0) + g_time * vec2(0.7, 0.2), dist, 40.0);
	float dash = step(0.965, fl.r) * step(0.5, fl.g + (n1 - 0.5) * 1.4) * smoothstep(4.0, 12.0, dep);
#ifdef PHONE
	// gone by where the open sea begins
	dash *= 1.0 - smoothstep(380.0, 690.0, dist);
#endif
#endif
	c = mix(c, mix(g_water_shallow, vec3(1.0), 0.65) * mix(g_shade_col, g_sun_col, 0.7), dash * 0.55 * (1.0 - g_night * 0.6));

	// foam: broken net close to shore plus travelling surf lines on the open coast
#ifdef PHONE
	float open = v_broad.y;
#else
	float open = smoothstep(0.35, 0.8, textureLod(g_splat, world_uv(p), 3.0).b);
#endif
	vec2 wq = p + (vec2(n1, n2) - 0.5) * 9.0;
	float rough = 1.0 - smoothstep(150.0, 330.0, distance(p, lighthouse));
#ifdef PHONE
	float net = pa.b, net2 = pb.b;
#else
	float net = texture(g_noise, wq / 95.0 + g_time * 0.004).b;
	float net2 = texture(g_noise, wq.yx / 41.0 - g_time * 0.006).b;
#endif
	float edge = exp(-dep * 0.36);
	float surf = 0.5 + 0.5 * sin(dep * 1.15 + g_time * 1.0 + n1 * 9.0);
	float foam = step(net + net2 * 0.45, edge * (0.18 + 0.62 * surf) * 0.8);
	foam = max(foam, step(dep, 0.22 + 0.25 * n2 + 0.2 * surf));
	// heavy sea under the lighthouse: wide torn sheets rolling in, veined in between
	if (rough > 0.0) {
		float roll = 0.5 + 0.5 * sin(dep * 0.42 + g_time * 0.8 + n1 * 11.0 + n2 * 4.0);
		foam = max(foam, step(net + net2 * 0.40 + (br.r - 0.5) * 0.25, rough * (0.10 + 0.52 * roll * exp(-dep * 0.045))));
	}
	foam *= 1.0 - smoothstep(1500.0, 3500.0, dist) * 0.7;
	// sheltered water stays glassy
	float inland = max(1.0 - smoothstep(400.0, 520.0, distance(p, vec2(1750.0, 1750.0))), 1.0 - smoothstep(380.0, 480.0, distance(p, lotus)));
	foam *= 1.0 - inland * 0.93;
	c = mix(c, vec3(0.96, 0.98, 0.95) * mix(g_shade_col * 1.2, g_sun_col, vis), foam * mix(0.75, 0.92, open));

	c = mix(c, mix(g_water_shallow, vec3(0.8, 1.0, 0.95), 0.25) * mix(g_shade_col * 1.1, g_sun_col, vis * 0.8), wk.y * 0.55);
	c = mix(c, vec3(0.90, 0.95, 0.95) * mix(g_shade_col * 1.25, min(g_sun_col, vec3(1.0)), vis), wk.x * 0.92);
	foam = max(foam, wk.x);
	ALBEDO = c;
	// heavy paint: only the shallows and what swims right under the surface show through
#ifdef FAR
	float body = 0.30 * smoothstep(0.0, 0.25, dep) + 0.70 * (1.0 - exp(-dep * 1.25));
#else
	vec2 suv = SCREEN_UV;
#ifdef PHONE
	float zb = -PROJECTION_MATRIX[3][2] / (textureLod(depth_tex, suv, 0.0).r * 2.0 - 1.0 + PROJECTION_MATRIX[2][2]);
	float thick = max((CAMERA_POSITION_WORLD.y - wp.y) * (zb / VERTEX.z - 1.0), 0.0);
#else
	vec3 beneath = at_depth(suv, INV_PROJECTION_MATRIX);
	float thick = max(wp.y - (INV_VIEW_MATRIX * vec4(beneath, 1.0)).y, 0.0);
#endif
	float body = 0.30 * smoothstep(0.0, 0.25, thick) + 0.70 * (1.0 - exp(-thick * 1.25));
#endif
	ALPHA = max(max(foam, wk.y * 0.7), max(body, clamp(fres * 1.6, 0.0, 1.0))) * clamp(dep * 1.6, 0.0, 1.0);
#ifdef PHONE
	FOG = v_air;
#else
	FOG = air(wp, CAMERA_POSITION_WORLD);
#endif
}
#endif
