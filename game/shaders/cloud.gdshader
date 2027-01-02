shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, shadows_disabled;
stencil_mode write, compare_always, 0;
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
#ifdef PHONE
varying mediump vec4 v_air;
#ifdef SOLID
varying mediump float v_k;
#endif
#endif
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
#ifdef PHONE
	v_air = vec4(mix(g_fog_far, g_horizon, 0.6), air(wp, CAMERA_POSITION_WORLD).a * 0.55);
#endif
#ifdef SOLID
	// a puff is round as far as its corners know: that is enough for broad washes
	vec3 nn = normalize((r_ * VERTEX.x + u_ * VERTEX.y) * 1.9 + f_ * 0.45 + v_dir * 0.85);
	v_k = (dot(nn, normalize(g_sun_dir + vec3(0.0, 0.45, 0.0))) * 0.5 + 0.5) * 0.80 + v_h * 0.30;
#endif
	VERTEX = (VIEW_MATRIX * vec4(wp, 1.0)).xyz;
}
void fragment() {
	// crisp torn edge, but light laid on in broad, smooth masses
#ifdef SOLID
	mediump vec4 t = texture(puffs, UV);
	if (t.a < 0.45 || v_fade < 0.35) discard;
	mediump float k = v_k + (t.b - 0.5) * 0.07;
	mediump vec3 c = mix(mix(g_cloud_dark, g_cloud_mid, 0.3), g_cloud_mid, smoothstep(0.38, 0.44, k));
	ALBEDO = mix(c, g_cloud_lit, smoothstep(0.60, 0.67, k));
	FOG = v_air;
#else
	float edge = texture(puffs, UV).a;
#ifdef PHONE
	// most of a card is air
	if (edge < 0.30) discard;
#endif
	vec4 t = texture(puffs, UV, 2.8);
	// torn edge of a loaded brush, dissolving only when the lens passes through
	float g = fract(52.9829189 * fract(dot(floor(FRAGCOORD.xy), vec2(0.06711056, 0.00583715))));
	ALPHA = step(0.30 + 0.45 * t.b, edge) * step(g + 0.001, v_fade);
	ALPHA_SCISSOR_THRESHOLD = 0.5;
	vec2 xy = t.rg * 2.0 - 1.0;
	vec3 n = normalize(r_ * xy.x + u_ * xy.y + f_ * sqrt(max(1.0 - dot(xy, xy), 0.05)));
	n = normalize(n * 0.95 + v_dir * 0.85);
	vec3 l = normalize(g_sun_dir + vec3(0.0, 0.45, 0.0));
	float k = dot(n, l) * 0.5 + 0.5;
	k = k * 0.80 + v_h * 0.30 + (t.b - 0.5) * 0.26;
	// four paints, blended where they meet
	vec3 c = mix(g_cloud_dark, mix(g_cloud_dark, g_cloud_mid, 0.55), smoothstep(0.24, 0.35, k));
	c = mix(c, g_cloud_mid, smoothstep(0.42, 0.53, k));
	c = mix(c, mix(g_cloud_mid, g_cloud_lit, 0.6), smoothstep(0.56, 0.66, k));
	c = mix(c, g_cloud_lit, smoothstep(0.68, 0.78, k));
	// silver edge when back lit
	float s = max(dot(-f_, g_sun_dir), 0.0);
	c += g_sun_col * pow(s, 12.0) * smoothstep(0.55, 0.95, length(xy)) * 0.6 * smoothstep(0.55, 0.7, k) * (1.0 - g_night);
	ALBEDO = c;
#ifdef PHONE
	FOG = v_air;
#else
	vec4 a = air(wp, CAMERA_POSITION_WORLD);
	FOG = vec4(mix(g_fog_far, g_horizon, 0.6), a.a * 0.55);
#endif
#endif
}
