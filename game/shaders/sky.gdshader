shader_type spatial;
render_mode unshaded, cull_front, shadows_disabled, fog_disabled;
stencil_mode write, compare_always, 0;
#include "common.gdshaderinc"
varying vec3 dir;
void vertex() { dir = VERTEX; }

float layer(vec2 a, float h, float s) {
	return textureLod(g_noise, vec2(a.x * s, 0.13 * s), 0.0).r * h + textureLod(g_noise, vec2(a.x * s * 5.0, 0.4), 0.0).r * h * 0.22;
}
vec3 stars(vec3 d) {
	vec3 a = abs(d);
	vec2 u = a.x > a.y && a.x > a.z ? d.yz / d.x : (a.y > a.z ? d.xz / d.y : d.xy / d.z);
	float face = a.x > a.y && a.x > a.z ? 1.0 + sign(d.x) : (a.y > a.z ? 5.0 + sign(d.y) : 9.0 + sign(d.z));
	// milky way: a tilted great circle
	float band = dot(d, normalize(vec3(-0.42, 0.30, 0.86)));
	vec2 mu = vec2(atan(d.y, -d.x), band);
	float dust = textureLod(g_noise, mu * vec2(0.35, 0.9), 0.0).r;
	float fine = textureLod(g_noise, mu * vec2(1.4, 3.0), 0.0).g;
	float mw = exp(-pow(band * 5.5, 2.0)) * smoothstep(0.30, 0.75, dust + fine * 0.25);
	vec3 c = mw * mix(vec3(0.10, 0.36, 0.50), vec3(0.95, 0.72, 0.62), smoothstep(0.35, 0.9, mw + fine * 0.4)) * 0.27;
	for (int k = 0; k < 3; k++) {
		float s = 38.0 * exp2(float(k));
		vec2 g = u * s;
		vec2 i = floor(g) + face * 57.0 + float(k) * 211.0;
		vec2 o = h2(i) * 0.7 + 0.15;
		float r = h1(i + 4.0);
		float on = step(1.0 - (0.26 + 2.2 * mw + (k == 2 ? 0.1 : 0.0)), r);
		float q = length(fract(g) - o) * 1.0;
		float rad = mix(0.07, 0.17, pow(h1(i + 8.0), 4.0)) * (k == 0 ? 0.75 : 1.15);
		float tw = 0.75 + 0.25 * sin(g_time * (1.0 + 3.0 * r) + r * 90.0);
		vec3 tint = mix(vec3(0.55, 0.85, 1.0), vec3(1.0, 0.82, 0.62), step(0.6, h1(i + 2.0)));
		c += on * tint * tw * (smoothstep(rad, rad * 0.4, q) * 2.4 + 0.30 * exp(-q * 13.0));
	}
	return c;
}
void fragment() {
	vec3 d = normalize(dir);
	vec3 c = sky_grad(d);
	// flat brush bands keep the gradient from reading as digital
	vec2 a = vec2(atan(d.z, d.x) / 6.28318, d.y);
	c *= 0.97 + 0.06 * texture(g_noise, a * vec2(4.0, 3.0)).a;
	float sd = dot(d, g_sun_dir);
	c += g_sun_col * smoothstep(0.99955, 0.9997, sd) * 3.0 * (1.0 - g_night);
	if (g_night > 0.02) {
		vec3 st = stars(d) * smoothstep(-0.02, 0.22, d.y);
		c += st * g_night;
		// moon stands where the key light comes from
		c = mix(c, vec3(1.0, 0.96, 0.86), smoothstep(0.99972, 0.9998, sd) * g_night);
	}
	// torn cirrus strokes, hard edged
	if (d.y > 0.02) {
		vec2 p = d.xz / (d.y + 0.16);
		p = mat2(vec2(0.86, 0.5), vec2(-0.5, 0.86)) * p;
		float w = texture(g_noise, p * vec2(0.055, 0.17) + g_time * vec2(0.0009, 0.0002)).r;
		float fine = texture(g_noise, p * vec2(0.42, 1.15) + g_time * 0.0011).r;
		float m = w * 0.72 + fine * 0.34;
		float e = smoothstep(0.02, 0.12, d.y);
		vec3 lit = mix(g_cloud_mid, g_cloud_lit, step(0.5, fine));
		c = mix(c, lit, smoothstep(0.655, 0.67, m) * e * mix(0.85, 0.12, g_night));
	}
	// painted far ranges below the horizon haze
	float m1 = layer(a, 0.085, 3.0) - 0.018;
	float m2 = layer(a + 0.31, 0.055, 6.0) - 0.014;
	c = mix(c, mix(g_horizon, g_fog_near, 0.45), smoothstep(m1 + 0.0012, m1, d.y));
	c = mix(c, mix(g_horizon, g_fog_near, 0.75), smoothstep(m2 + 0.0012, m2, d.y));
	ALBEDO = c;
}
