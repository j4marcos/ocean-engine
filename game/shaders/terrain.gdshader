shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_back, skip_vertex_transform;
#include "common.gdshaderinc"

varying vec3 wp;
varying float v_vis;
varying float v_tone;
varying float v_dapple;
varying float v_spot;

void vertex() {
	// instance: origin xz, scale = node size. custom.x = morph start, custom.y = morph end
	vec3 p = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	float size = length(MODEL_MATRIX[0].xyz);
	float d = distance(CAMERA_POSITION_WORLD, vec3(p.x, textureLod(g_height, world_uv(p.xz), 0.0).r, p.z));
	float m = clamp((d - INSTANCE_CUSTOM.x) / (INSTANCE_CUSTOM.y - INSTANCE_CUSTOM.x), 0.0, 1.0);
	vec2 g = VERTEX.xz * 32.0;
	vec2 odd = fract(g * 0.5) * 2.0;
	p.xz -= odd / 32.0 * size * m;
	p.y = textureLod(g_height, world_uv(p.xz), 0.0).r;
	wp = p;
	VERTEX = (VIEW_MATRIX * vec4(p, 1.0)).xyz;
	NORMAL = (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz;
}

vec3 fields(vec2 p, vec4 b, out float hedge) {
	p += (textureLod(g_noise, p / 900.0, 0.0).ra - 0.5) * 110.0;
	vec2 q = p / vec2(120.0, 78.0);
	vec2 c = floor(q);
	float d1 = 9.0, d2 = 9.0, id = 0.0;
	for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
		vec2 k = c + vec2(float(i), float(j));
		vec2 o = k + 0.15 + 0.7 * h2(k) - q;
		float d = max(abs(o.x), abs(o.y)) * 0.6 + 0.4 * length(o);
		if (d < d1) { d2 = d1; d1 = d; id = h1(k + 3.0); } else if (d < d2) d2 = d;
	}
	hedge = 1.0 - smoothstep(0.025, 0.05, d2 - d1 + (b.r - 0.5) * 0.05);
	vec3 a = vec3(0.24, 0.42, 0.075);
	if (id > 0.35) a = vec3(0.36, 0.50, 0.11);
	if (id > 0.62) a = vec3(0.50, 0.54, 0.17);
	if (id > 0.82) a = vec3(0.16, 0.34, 0.09);
	return a;
}

void fragment() {
	vec2 uv = world_uv(wp.xz);
	vec4 nm = texture(g_normal, uv);
	vec3 n = vec3(nm.xy * 2.0 - 1.0, 0.0).xzy;
	n.y = sqrt(max(1.0 - dot(n.xz, n.xz), 0.02));
	n = normalize(n);
	float dist = distance(wp, CAMERA_POSITION_WORLD);
	vec4 sp = texture(g_splat, uv);
	vec4 b = brush_lod(g_brush, wp.xz, dist, 15.0);
	vec4 d = brush_lod(g_dabs, wp.xz, dist, 22.0);
	float slope = 1.0 - n.y;
	// broad colour variation
	float macro = texture(g_noise, wp.xz / 1500.0).r;
	float meso = texture(g_noise, wp.zx / 260.0).r;

	vec3 grass = mix(vec3(0.17, 0.36, 0.055), vec3(0.42, 0.56, 0.10), smoothstep(0.32, 0.68, meso * 0.6 + b.r * 0.4));
	vec3 dry = mix(vec3(0.52, 0.36, 0.10), vec3(0.62, 0.52, 0.18), b.g);
	grass = mix(grass, dry, step(0.62, sp.a * 0.8 + (b.g - 0.5) * 0.5 + (macro - 0.5) * 0.7));
	float ink = b.b * 0.35;

	if (sp.g > 0.05) {
		float hedge;
		vec3 f = fields(wp.xz, d, hedge) * (0.86 + 0.28 * b.r);
		grass = mix(grass, f, smoothstep(0.25, 0.4, sp.g + (b.r - 0.5) * 0.3));
		grass = mix(grass, vec3(0.055, 0.17, 0.06), hedge * step(0.3, sp.g) * 0.85);
	}
	// forest floor becomes canopy paint far away
	// moss carpet of the old forest
	float oldf = 1.0 - smoothstep(420.0, 640.0, distance(wp.xz, vec2(-900.0, -1900.0)));
	grass = mix(grass, mix(vec3(0.045, 0.17, 0.05), vec3(0.20, 0.40, 0.06), smoothstep(0.4, 0.75, d.r)), oldf);
	vec3 canopy = mix(vec3(0.03, 0.13, 0.055), vec3(0.15, 0.32, 0.07), smoothstep(0.45, 0.75, d.r));
	float fm = smoothstep(0.35, 0.5, sp.r + (d.g - 0.5) * 0.5);
	vec3 alb = mix(grass, canopy, fm);
	alb = mix(alb, vec3(0.80, 0.70, 0.47) * (0.88 + 0.2 * b.r), step(0.5, sp.b + (b.r - 0.5) * 0.35));

	// rock on slopes, strokes running down the face
	float rk = smoothstep(0.17, 0.24, slope + (b.r - 0.5) * 0.10 + (meso - 0.5) * 0.12);
	float tone = mix(b.r, d.r, fm * 0.8);
	if (rk > 0.01) {
		vec2 ru = abs(n.x) > abs(n.z) ? wp.yz : wp.yx;
		vec4 r = brush_lod(g_brush, ru * vec2(0.8, 1.0), dist, 40.0);
		float hi = smoothstep(260.0, 620.0, wp.y);
		vec3 rock = mix(vec3(0.49, 0.44, 0.345), vec3(0.62, 0.56, 0.45), r.r);
		rock = mix(rock, vec3(0.62, 0.60, 0.58) * (0.8 + 0.3 * r.r), hi);
		rock = mix(rock, vec3(0.20, 0.34, 0.10), step(0.90, r.g * 0.75 + meso * 0.5) * (1.0 - hi));
		alb = mix(alb, rock, rk);
		tone = mix(tone, mix(r.r, 0.5, smoothstep(300.0, 3000.0, dist) * 0.55), rk);
		ink = mix(ink, r.b * 0.5, rk);
		n = normalize(n + (vec3(r.g, 0.5, r.r) - 0.5) * 0.55 * rk * (1.0 - 0.75 * smoothstep(400.0, 2500.0, dist)));
	}
	float snow = smoothstep(0.0, 0.03, (wp.y - 560.0) / 900.0 + (0.30 - slope) * 0.55 + (b.r - 0.5) * 0.12 + (meso - 0.5) * 0.2) * smoothstep(420.0, 560.0, wp.y);
	alb = mix(alb, vec3(0.93, 0.92, 0.90), snow);
	ink *= 1.0 - snow * 0.7;
	// snow reads as broad planes: one large stroke, almost no grain
	tone = mix(tone, 0.35 + 0.3 * brush_lod(g_brush, wp.zx, dist, 70.0).r, snow * 0.9);
	n = normalize(mix(n, vec3(nm.x * 2.0 - 1.0, n.y, nm.y * 2.0 - 1.0), snow));
	// cracked flagstones in the crystal bowl
	float bowl = (1.0 - smoothstep(120.0, 175.0, distance(wp.xz, vec2(3250.0, -1050.0)) + b.r * 26.0));
	if (bowl > 0.0) {
		float crack = 1.0 - smoothstep(0.03, 0.075, texture(g_noise, wp.xz / 85.0).b);
		vec3 slab = mix(vec3(0.24, 0.21, 0.31), vec3(0.36, 0.31, 0.43), b.g) * (1.0 - 0.6 * crack);
		alb = mix(alb, slab, bowl);
	}
	alb *= mix(0.72, 1.12, smoothstep(0.30, 0.62, nm.z));
	if (wp.y < 0.6) alb = mix(alb, alb * vec3(0.55, 0.7, 0.7), 0.7);
	alb *= 1.0 - ink * (1.0 - smoothstep(100.0, 700.0, dist) * 0.6);

	ALBEDO = dusk(alb);
	NORMAL = (VIEW_MATRIX * vec4(n, 0.0)).xyz;
	v_tone = mix(0.5, tone, mix(0.85, 0.62, rk));
	// sun coins on the forest floor, pink bounce around the crystals
	v_dapple = oldf * (1.0 - g_night);
	v_spot = smoothstep(0.54, 0.57, texture(g_noise, wp.xz / 95.0).g * 0.75 + d.r * 0.32);
	float glow = 1.0 - smoothstep(90.0, 260.0, distance(wp.xz, vec2(3250.0, -1050.0)));
	EMISSION = glow * alb * mix(vec3(0.34, 0.15, 0.55), vec3(1.25, 0.48, 0.66), smoothstep(0.55, 0.7, texture(g_noise, wp.xz / 160.0).r + 0.2 * d.r)) * mix(0.35, 0.8, g_night);
	v_vis = sun_vis(wp);
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
void light() {
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += toon(dot(NORMAL, LIGHT), v_tone, v_vis * mix(step(0.5, ATTENUATION), v_spot, v_dapple));
	else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * 0.3;
}
