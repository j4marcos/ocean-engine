// The painted ground. CAP: a mesh laid over the tunnel instead of the heightfield patches.
varying vec3 wp;
varying float v_vis;
varying float v_tone;
varying float v_dapple;
varying float v_spot;
#ifdef PHONE
varying vec4 v_air;
#endif

#ifdef CAP
varying vec3 wn;
void vertex() {
	wp = VERTEX;
	wn = NORMAL;
#ifdef PHONE
	v_air = air(wp, CAMERA_POSITION_WORLD);
#endif
	VERTEX = (VIEW_MATRIX * vec4(wp, 1.0)).xyz;
	NORMAL = (VIEW_MATRIX * vec4(wn, 0.0)).xyz;
}
#else
// along one side of a patch
uniform float cells = 32.0;
void vertex() {
	// instance: origin xz, scale = node size. custom.x = morph start, custom.y = morph end
	vec3 p = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	float size = length(MODEL_MATRIX[0].xyz);
	float d = distance(g_eye, vec3(p.x, textureLod(g_height, world_uv(p.xz), 0.0).r, p.z));
	float m = clamp((d - INSTANCE_CUSTOM.x) / (INSTANCE_CUSTOM.y - INSTANCE_CUSTOM.x), 0.0, 1.0);
	vec2 g = VERTEX.xz * cells;
	vec2 odd = fract(g * 0.5) * 2.0;
	p.xz -= odd / cells * size * m;
	p.y = textureLod(g_height, world_uv(p.xz), 0.0).r;
	wp = p;
#ifdef PHONE
	v_air = air(wp, CAMERA_POSITION_WORLD);
#endif
	VERTEX = (VIEW_MATRIX * vec4(p, 1.0)).xyz;
	NORMAL = (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz;
}
#endif

void fragment() {
	vec2 uv = world_uv(wp.xz);
	vec4 nm = texture(g_normal, uv);
	vec3 n = vec3(nm.xy * 2.0 - 1.0, 0.0).xzy;
	n.y = sqrt(max(1.0 - dot(n.xz, n.xz), 0.02));
	n = normalize(n);
	float dist = distance(wp, CAMERA_POSITION_WORLD);
	vec4 sp = texture(g_splat, uv);
#ifdef CAP
	// the heightfield below is the tunnel; the hill above has its own shape
	n = normalize(wn);
	nm = vec4(n.xz * 0.5 + 0.5, 0.62, nm.w);
	sp = vec4(0.0);
#endif
	vec4 b = brush_lod(g_brush, wp.xz, dist, 15.0);
	vec4 d = brush_lod(g_dabs, wp.xz, dist, 22.0);
	float slope = 1.0 - n.y;
	// broad colour variation
	float macro = texture(g_noise, wp.xz / 1500.0).r;
	float meso = texture(g_noise, wp.zx / 260.0).r;

	vec3 grass = turf(wp.xz, sp, b, d, macro, meso);
	// from afar the ground under a wood is the wood itself; from inside it is litter and moss
	vec3 canopy = mix(vec3(0.03, 0.13, 0.055), vec3(0.15, 0.32, 0.07), smoothstep(0.45, 0.75, d.r));
	float fm = smoothstep(0.35, 0.5, sp.r + (d.g - 0.5) * 0.5);
	float near = 1.0 - smoothstep(90.0, 420.0, dist);
	float oldf = old_forest(wp.xz);
	vec3 wood = mix(canopy, forest_floor(wp.xz, wp.y, b, d, meso), near);
	vec3 alb = mix(grass, wood, fm * (1.0 - 0.6 * oldf));
	// beaches are pale; inland it is a beaten road, with ruts and tufts
	vec3 earth = mix(vec3(0.33, 0.255, 0.135), vec3(0.60, 0.49, 0.29), smoothstep(0.25, 0.75, b.r * 0.6 + d.g * 0.4));
	alb = mix(alb, mix(vec3(0.80, 0.70, 0.47) * (0.88 + 0.2 * b.r), earth, smoothstep(3.0, 7.0, wp.y)), smoothstep(0.40, 0.60, sp.b + (b.r - 0.5) * 0.35));
	float pave = paved(wp.xz + (b.rg - 0.5) * 0.9, wp.y);
	if (pave > 0.0) {
		float grout = 0.0;
		if (dist < 70.0) grout = 1.0 - smoothstep(0.03, 0.16, texture(g_noise, wp.xz / 3.7).b);
		vec3 st = mix(vec3(0.42, 0.37, 0.31), vec3(0.66, 0.58, 0.47), b.r * 0.6 + d.r * 0.4);
		st = mix(st, vec3(0.24, 0.30, 0.13), smoothstep(0.62, 0.8, meso + (1.0 - pave) * 0.5));
		// castle city: feet polish the middle of the way, damp stays in the hollows, straw blows off the market
		if (distance(wp.xz, CITY_C) < 660.0) {
			vec4 w = texture(g_noise, wp.xz / 23.0), w2 = texture(g_noise, wp.yx * 0.0 + wp.zx / 9.0 + 0.4);
			float mk = distance(wp.xz, vec2(-2236.0, 1051.0));
			st *= mix(vec3(1.0), vec3(0.60, 0.62, 0.66), smoothstep(0.52, 0.66, w.r * 0.7 + w2.g * 0.3) * 0.8);
			st = mix(st, vec3(0.74, 0.65, 0.50), (1.0 - smoothstep(1.2, 3.4, avenue(wp.xz) + (w2.r - 0.5) * 2.0)) * 0.45);
			st = mix(st, vec3(0.62, 0.50, 0.24) * (0.8 + 0.4 * b.r), smoothstep(0.50, 0.62, w2.r * 0.6 + d.r * 0.4) * (1.0 - smoothstep(15.0, 23.0, mk)) * smoothstep(3.0, 7.0, avenue(wp.xz)) * 0.7);
		}
		alb = mix(alb, st * (1.0 - 0.38 * grout * (1.0 - smoothstep(18.0, 70.0, dist))), pave);
	}

	// rock on slopes, strokes running down the face
	float rk = smoothstep(0.17, 0.27, slope + (b.r - 0.5) * 0.10 + (meso - 0.5) * 0.12);
	float tone = mix(b.r, d.r, fm * 0.8);
	rk *= 1.0 - pave;
	if (rk > 0.01) {
		vec2 ru = abs(n.x) > abs(n.z) ? wp.yz : wp.yx;
		vec4 r = brush_lod(g_brush, ru * vec2(0.8, 1.0), dist, 40.0);
		float hi = smoothstep(260.0, 620.0, wp.y);
		vec3 rock = mix(vec3(0.49, 0.44, 0.345), vec3(0.62, 0.56, 0.45), r.r);
		rock = mix(rock, vec3(0.62, 0.60, 0.58) * (0.8 + 0.3 * r.r), hi);
		rock = mix(rock, vec3(0.20, 0.34, 0.10), smoothstep(0.80, 1.0, r.g * 0.75 + meso * 0.5) * (1.0 - hi));
		alb = mix(alb, rock, rk);
		tone = mix(tone, mix(r.r, 0.5, smoothstep(300.0, 3000.0, dist) * 0.55), rk);
		n = normalize(n + (vec3(r.g, 0.5, r.r) - 0.5) * 0.55 * rk * (1.0 - 0.75 * smoothstep(400.0, 2500.0, dist)));
	}
	float snow = smoothstep(0.0, 0.03, (wp.y - 560.0) / 900.0 + (0.30 - slope) * 0.55 + (b.r - 0.5) * 0.12 + (meso - 0.5) * 0.2) * smoothstep(420.0, 560.0, wp.y);
	alb = mix(alb, vec3(0.93, 0.92, 0.90), snow);
	// snow reads as broad planes: one large stroke, almost no grain
	if (snow > 0.0) tone = mix(tone, 0.35 + 0.3 * brush_lod(g_brush, wp.zx, dist, 70.0).r, snow * 0.9);
	n = normalize(mix(n, vec3(nm.x * 2.0 - 1.0, n.y, nm.y * 2.0 - 1.0), snow));
	// cracked flagstones in the crystal bowl
	float bowl = (1.0 - smoothstep(120.0, 175.0, distance(wp.xz, vec2(3250.0, -1050.0)) + b.r * 26.0));
	if (bowl > 0.0) {
		float crack = 1.0 - smoothstep(0.03, 0.075, texture(g_noise, wp.xz / 85.0).b);
		vec3 slab = mix(vec3(0.13, 0.12, 0.23), vec3(0.24, 0.21, 0.35), b.g * 0.6 + d.r * 0.4) * (1.0 - 0.6 * crack);
		alb = mix(alb, slab, bowl);
	}
	alb *= mix(0.72, 1.12, smoothstep(0.30, 0.62, nm.z));
	if (wp.y < 0.6) alb = mix(alb, alb * vec3(0.55, 0.7, 0.7), 0.7);

	ALBEDO = dusk(alb);
	NORMAL = (VIEW_MATRIX * vec4(n, 0.0)).xyz;
	v_tone = mix(0.5, tone, mix(0.85, 0.62, rk));
	// sun coins on the forest floor, pink bounce around the crystals
	v_dapple = max(oldf, fm * near * 0.85) * (1.0 - g_night);
	v_spot = 1.0;
	if (v_dapple > 0.0) v_spot = smoothstep(0.52, 0.60, texture(g_noise, wp.xz / 95.0).g * 0.75 + d.r * 0.32);
	float glow = 1.0 - smoothstep(90.0, 260.0, distance(wp.xz, vec2(3250.0, -1050.0)));
	// pools of light, not an even wash: the stone between them stays deep blue
	if (glow > 0.0) EMISSION = glow * alb * mix(vec3(0.10, 0.09, 0.42), vec3(1.55, 0.62, 1.05), smoothstep(0.60, 0.74, texture(g_noise, wp.xz / 90.0).r + 0.2 * d.r)) * mix(0.35, 0.8, g_night);
	v_vis = sun_vis(wp);
#ifdef PHONE
	FOG = v_air;
#else
	FOG = air(wp, CAMERA_POSITION_WORLD);
#endif
#ifdef FAR
	ALBEDO = ALBEDO * sunlit(normalize(n), v_tone, v_vis * mix(1.0, v_spot, v_dapple)) + EMISSION;
#else
#ifdef PHONE
	vec3 paint = ALBEDO;
	n = normalize(n);
	vec3 dark_ = paint * sunlit(n, v_tone, v_vis * v_spot * v_dapple) + EMISSION;
	vec3 full_ = paint * sunlit(n, v_tone, v_vis * mix(1.0, v_spot, v_dapple)) + EMISSION;
	vec4 haze_ = v_air;
	LAY(paint, dark_, full_, haze_)
	SHOW
#endif
#endif
}
#ifndef FAR
void light() {
#ifdef PHONE
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += sun_coat(smoothstep(0.35, 0.65, ATTENUATION));
	else DIFFUSE_LIGHT += lamp_coat(LIGHT_COLOR * ATTENUATION * 0.3);
#else
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += toon(dot(NORMAL, LIGHT), v_tone, v_vis * mix(smoothstep(0.35, 0.65, ATTENUATION), v_spot, v_dapple));
	else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * 0.3;
#endif
}
#endif
