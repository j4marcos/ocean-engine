shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, shadows_disabled;
#include "common.gdshaderinc"
uniform sampler2D puffs : filter_linear_mipmap, repeat_disable;
varying vec3 wp;
varying vec3 r_;
varying vec3 u_;
varying vec3 f_;
varying vec3 v_dir;
varying float v_h;
varying float v_fade;
varying float v_seed;
const float WRAP = 22000.0;

void vertex() {
	// matrix columns carry data: [0] = puff offset, [1] = (size, height 0..1, seed), origin = cloud centre
	vec3 off = MODEL_MATRIX[0].xyz;
	vec3 d = MODEL_MATRIX[1].xyz;
	vec3 c = MODEL_MATRIX[3].xyz;
	c.xz += vec2(g_time * 9.0, g_time * 3.0);
	c.xz = mod(c.xz + WRAP * 0.5, WRAP) - WRAP * 0.5;
	float size = d.x * (1.0 + 0.035 * sin(g_time * 0.35 + d.z * 40.0));
	vec3 o = c + off;
	vec3 tc = CAMERA_POSITION_WORLD - o;
	float dist = length(tc);
	f_ = tc / dist;
	r_ = normalize(cross(vec3(0.0, 1.0, 0.0), f_ + vec3(0.0001, 0.0, 0.0)));
	u_ = cross(f_, r_);
	float a = (fract(d.z * 7.3) - 0.5) * 0.9;
	vec2 q = mat2(vec2(cos(a), sin(a)), vec2(-sin(a), cos(a))) * VERTEX.xy;
	wp = o + (r_ * q.x + u_ * q.y) * size;
	v_fade = smoothstep(size * 0.25, size * 0.6, dist);
	v_dir = off / max(length(off), 1.0) * vec3(1.0, 0.6, 1.0);
	v_h = d.y;
	v_seed = d.z;
	float cell = floor(fract(d.z * 13.7) * 4.0);
	UV = (vec2(VERTEX.x + 0.5, 0.5 - VERTEX.y) + vec2(mod(cell, 2.0), floor(cell * 0.5))) * 0.5;
	// normals from the atlas rotate with the card
	vec3 rr = r_ * cos(a) + u_ * sin(a);
	u_ = -r_ * sin(a) + u_ * cos(a);
	r_ = rr;
	VERTEX = (VIEW_MATRIX * vec4(wp, 1.0)).xyz;
}
void fragment() {
	vec4 t = texture(puffs, UV);
	if (v_fade < 1.0 && h1(floor(FRAGCOORD.xy)) > v_fade) discard;
	// passing pixels carry 0.6 in the alpha channel: the ink pass reads it as 'do not outline'
	ALPHA = step(0.5, t.a) * 0.6;
	ALPHA_SCISSOR_THRESHOLD = 0.5;
	vec2 xy = t.rg * 2.0 - 1.0;
	vec3 n = normalize(r_ * xy.x + u_ * xy.y + f_ * sqrt(max(1.0 - dot(xy, xy), 0.05)));
	n = normalize(n * 0.6 + v_dir * 1.05);
	vec3 l = normalize(g_sun_dir + vec3(0.0, 0.45, 0.0));
	float k = dot(n, l) * 0.5 + 0.5;
	k = k * 0.80 + v_h * 0.30 + (t.b - 0.5) * 0.16;
	vec3 c = g_cloud_dark;
	c = mix(c, mix(g_cloud_dark, g_cloud_mid, 0.30), smoothstep(0.27, 0.29, k));
	c = mix(c, mix(g_cloud_dark, g_cloud_mid, 0.60), smoothstep(0.38, 0.40, k));
	c = mix(c, g_cloud_mid, smoothstep(0.50, 0.52, k));
	c = mix(c, mix(g_cloud_mid, g_cloud_lit, 0.6), smoothstep(0.62, 0.64, k));
	c = mix(c, g_cloud_lit, smoothstep(0.72, 0.745, k));
	// silver edge when back lit
	float s = max(dot(-f_, g_sun_dir), 0.0);
	c += g_sun_col * pow(s, 12.0) * smoothstep(0.55, 0.95, length(xy)) * 0.6 * smoothstep(0.55, 0.7, k) * (1.0 - g_night);
	ALBEDO = c;
	vec4 a = air(wp, CAMERA_POSITION_WORLD);
	FOG = vec4(mix(g_fog_far, g_horizon, 0.6), a.a * 0.55);
}
