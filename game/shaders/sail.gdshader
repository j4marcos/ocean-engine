shader_type spatial;
// Sailcloth: filled by the wind, gathered to its yard, seen against the light. Pose comes from rig.rs.
render_mode ambient_light_disabled, specular_disabled, cull_disabled;
stencil_mode write, compare_always, 1;
#include "common.gdshaderinc"
global uniform sampler2DArray g_paint : repeat_enable, filter_linear_mipmap_anisotropic;
// 0 gathered, 1 fully set
uniform float set = 1.0;
// depth of the belly in metres, signed
uniform float belly = 1.5;
// 0 full .. 1 flapping
uniform float luff = 0.0;
// width and height in metres
uniform vec2 span = vec2(12.0, 7.0);
uniform float flag = 0.0;
uniform float crest = 0.0;
varying vec3 wp;
varying vec3 wn;
varying vec2 uv_;
varying vec2 at_;

float shape(vec2 q) {
	float e = 2.0 * q.x - 1.0;
	return (1.0 - e * e * e * e * 0.35 - e * e * 0.65) * sin(q.y * 2.35);
}
vec3 pose(vec3 p, vec3 n, vec3 home, vec2 q) {
	if (flag > 0.5) {
		float t = g_time * 6.5;
		p.x += (0.20 * sin(q.x * 9.0 - t) + 0.08 * sin(q.x * 17.0 - t * 1.6 + q.y * 2.0)) * q.x * (0.7 + 1.1 * q.x);
		p.y += 0.10 * sin(q.x * 6.0 - t * 0.8) * q.x - 0.30 * q.x * q.x;
		return p;
	}
	float in_ = 1.0 - set;
	p += home * in_ * 0.95;
	float w = g_time * 5.0;
	float flap = luff * (0.45 * sin(q.x * 11.0 + w * 1.3) * sin(q.y * 7.0 - w) + 0.25 * sin(q.y * 15.0 - w * 1.9)) * q.y;
	float breathe = 1.0 + 0.05 * sin(g_time * 0.9 + q.x * 2.0) + 0.02 * sin(g_time * 2.7 + q.y * 5.0);
	p += n * (shape(q) * belly * breathe + flap * min(abs(belly) + 0.5, 1.2)) * smoothstep(0.0, 0.5, set);
	// the gathered roll: folds piled up under the yard
	float k = in_ * in_ * in_;
	float lump = 0.72 + 0.28 * abs(sin(q.x * 14.0));
	p += (n * sin(q.y * 6.2831853) + normalize(home + vec3(0.0, 1e-4, 0.0)) * (cos(q.y * 6.2831853) - 1.0)) * 0.27 * lump * k;
	return p;
}
void vertex() {
	vec3 home = CUSTOM0.xyz;
	vec3 p = pose(VERTEX, NORMAL, home, UV2);
	vec3 up = length(home) > 0.01 ? normalize(home) : vec3(0.0, 1.0, 0.0);
	vec3 side = normalize(cross(up, NORMAL));
	const float e = 0.03;
	// slope of the cloth from the same pose a little further on
	vec3 a = pose(vec3(0.0), NORMAL, vec3(0.0, 1e-4, 0.0), UV2 + vec2(e, 0.0)) - pose(vec3(0.0), NORMAL, vec3(0.0, 1e-4, 0.0), UV2);
	vec3 b = pose(vec3(0.0), NORMAL, vec3(0.0, 1e-4, 0.0), UV2 + vec2(0.0, e)) - pose(vec3(0.0), NORMAL, vec3(0.0, 1e-4, 0.0), UV2);
	if (flag > 0.5) side = vec3(0.0, 0.0, -1.0);
	vec3 n = normalize(cross(side * span.x * e + a, -up * span.y * e * mix(0.15, 1.0, set) + b));
	if (dot(n, NORMAL) < 0.0) n = -n;
	NORMAL = n;
	VERTEX = p;
	wp = (MODEL_MATRIX * vec4(p, 1.0)).xyz;
	wn = normalize(MODEL_NORMAL_MATRIX * n);
	uv_ = UV;
	at_ = UV2;
}
varying float v_tone;
varying float v_vis;
void fragment() {
	float dist = distance(wp, CAMERA_POSITION_WORLD);
	vec4 b = brush_lod(g_brush, uv_ * 2.0, dist, 7.0);
	vec4 d = brush_lod(g_dabs, uv_.yx * 2.0, dist, 6.0);
	vec4 t = texture(g_paint, vec3(uv_, 11.0));
	vec3 alb = COLOR.rgb * mix(vec3(1.0), t.rgb * 2.0, 0.8);
	float fine = 1.0 - smoothstep(30.0, 160.0, dist);
	if (flag < 0.5) {
		// panels sewn side by side, reef bands with their points, roped edges
		float x = uv_.x * 2.0 / 1.15;
		float id = floor(x);
		alb *= mix(vec3(0.90, 0.90, 0.93), vec3(1.07, 1.03, 0.95), h1(vec2(id, 3.0 + floor(at_.y * 2.3 + h1(vec2(id, 1.0))))));
		float seam = 1.0 - smoothstep(0.02, 0.06, abs(fract(x) - 0.5 + 0.5 * sign(0.5 - fract(x))));
		seam = 1.0 - smoothstep(0.015, 0.05, min(fract(x), 1.0 - fract(x)));
		alb *= 1.0 - 0.30 * seam * fine;
		float reef = min(abs(at_.y - 0.24), abs(at_.y - 0.46));
		alb *= 1.0 - 0.22 * (1.0 - smoothstep(0.008, 0.014, abs(reef - 0.010))) * mix(0.4, 1.0, fine);
		// weather: grey runs from the yard, a tan foot, mended patches
		float n = texture(g_noise, vec2(uv_.x * 0.30, uv_.y * 0.06)).r, n2 = texture(g_noise, uv_ * 0.11 + 0.4).g;
		alb *= mix(vec3(1.0), vec3(0.72, 0.68, 0.60), smoothstep(0.50, 0.66, n) * 0.55);
		alb *= mix(vec3(1.0), vec3(0.86, 0.74, 0.56), smoothstep(0.45, 0.70, n2 * 0.7 + at_.y * 0.35) * 0.6);
		vec2 c = floor(uv_ * vec2(1.7, 1.4));
		vec2 f = abs(fract(uv_ * vec2(1.7, 1.4)) - 0.5);
		if (h1(c) > 0.93) alb *= mix(vec3(1.0), vec3(0.82, 0.72, 0.58), step(max(f.x, f.y), 0.30));
		vec2 e = min(at_, 1.0 - at_) * span;
		alb *= mix(vec3(0.55, 0.47, 0.38), vec3(1.0), smoothstep(0.06, 0.11, min(e.x, e.y)));
		// crescent and star, painted long ago
		if (crest > 0.0) {
			vec2 q = (at_ - vec2(0.5, 0.50)) * span;
			float r = 2.15 + (b.r - 0.5) * 0.16;
			float moon = step(length(q), r) * step(r * 0.86, length(q - vec2(0.95, -0.25)));
			vec2 s = q - vec2(0.95, -0.15);
			float a = atan(s.x, -s.y);
			float star = step(length(s), 0.30 + 0.62 * pow(abs(cos(a * 2.0)), 9.0));
			alb = mix(alb, alb * vec3(0.62, 0.16, 0.14), max(moon, star) * crest * smoothstep(0.30, 0.44, b.g * 0.5 + d.r * 0.5 + 0.12));
		}
	}
	alb *= mix(vec3(0.92, 0.94, 0.98), vec3(1.06, 1.03, 0.98), b.r);
	ALBEDO = dusk(alb);
	vec3 n = (VIEW_MATRIX * vec4(wn, 0.0)).xyz;
	NORMAL = FRONT_FACING ? n : n;
	v_tone = mix(b.r, t.a, 0.45);
	v_vis = sun_vis(wp);
	// which side of the cloth the eye is on
	ROUGHNESS = dot(wn, CAMERA_POSITION_WORLD - wp) > 0.0 ? 1.0 : 0.0;
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
void light() {
	if (LIGHT_IS_DIRECTIONAL) {
		float s = ROUGHNESS > 0.5 ? 1.0 : -1.0;
		float k = dot(NORMAL, LIGHT) * s;
		float at = smoothstep(0.35, 0.65, ATTENUATION);
		vec3 lit = toon(k, v_tone, v_vis * at);
		// light that comes through the weave
		float thru = smoothstep(0.05, 0.75, -k) * v_vis * mix(0.35, 1.0, at);
		DIFFUSE_LIGHT += lit + g_sun_col * vec3(0.62, 0.50, 0.33) * thru;
	} else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * 0.25;
}
