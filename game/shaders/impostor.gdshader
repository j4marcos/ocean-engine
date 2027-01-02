shader_type spatial;
#ifdef FAR
render_mode unshaded, cull_disabled, skip_vertex_transform, shadows_disabled;
#else
render_mode ambient_light_disabled, specular_disabled, cull_disabled, skip_vertex_transform, shadows_disabled;
#endif
stencil_mode write, compare_always, 3;
#include "common.gdshaderinc"
uniform sampler2D atlas_n : filter_linear_mipmap, repeat_disable;
uniform sampler2D atlas_c : filter_linear_mipmap, repeat_disable;
// dissolves in from .x to .y metres; must match lod.zw of the leaf material
uniform vec2 fade = vec2(130.0, 170.0);
#ifdef PHONE
// from here on tuft.gdshader takes its place
uniform float until = 1e9;
#endif
// outline of each row of the atlas: x from .x to .y, y from .z to .w; x + y from .x to .y, x - y from .z to .w
uniform vec4 sides[15];
uniform vec4 slants[15];
const float YAWS = 8.0;
const float FR[5] = {15.0, 19.0, 15.0, 13.0, 4.0};
varying flat vec3 r_;
varying flat vec3 u_;
varying flat vec3 f_;
varying flat vec3 v_tint;
varying flat float v_vis;
varying flat vec4 v_air;
// species row, view angle in cells, elevation in cells, fade
varying flat vec4 v_cell;
#ifdef PHONE
varying vec3 v_wp;
// the sun as the card sees it; its light and shade already tinted
varying flat vec3 v_sun;
varying flat mediump vec3 v_shade;
varying flat mediump vec3 v_light;
#ifdef SOLID
// the view to show and the one it turns into, in the atlas; how much of that
varying flat vec4 v_at;
varying flat mediump float v_turn;
#endif
#endif

void vertex() {
	// custom: species, scale, yaw, random
	vec3 o = MODEL_MATRIX[3].xyz;
	int sp = int(INSTANCE_CUSTOM.x + 0.5);
	float fr = FR[sp] * INSTANCE_CUSTOM.y;
	vec3 c = o + vec3(0.0, fr * 0.5, 0.0);
	f_ = normalize(CAMERA_POSITION_WORLD - c);
	r_ = normalize(cross(vec3(0.0, 1.0, 0.0), f_ + vec3(0.0001, 0.0, 0.0)));
	u_ = cross(f_, r_);
	float tilt = clamp(asin(clamp(f_.y, -1.0, 1.0)) / 0.625, 0.0, 2.0);
	// one of eight corners round both rows that may be shown, or from 8 on one of four; VERTEX.x is which
	int k = int(VERTEX.x + 0.5), row = sp * 3 + int(tilt), next = min(row + 1, sp * 3 + 2);
	vec4 a = sides[row], b = sides[next], sa = slants[row], sb = slants[next];
	a = vec4(min(a.x, b.x), max(a.y, b.y), min(a.z, b.z), max(a.w, b.w));
	sa = vec4(min(sa.x, sb.x), max(sa.y, sb.y), min(sa.z, sb.z), max(sa.w, sb.w));
	vec2 q;
	if (k > 7) q = vec2(k == 8 || k == 11 ? a.x : a.y, k < 10 ? a.z : a.w);
	else if (k == 0) q = vec2(sa.x - a.z, a.z);
	else if (k == 1) q = vec2(a.z + sa.w, a.z);
	else if (k == 2) q = vec2(a.y, a.y - sa.w);
	else if (k == 3) q = vec2(a.y, sa.y - a.y);
	else if (k == 4) q = vec2(sa.y - a.w, a.w);
	else if (k == 5) q = vec2(a.w + sa.z, a.w);
	else if (k == 6) q = vec2(a.x, a.x - sa.z);
	else q = vec2(a.x, sa.x - a.x);
	q = clamp(q, a.xz, a.yw);
	VERTEX = vec3(q.x - 0.5, 0.5 - q.y, 0.0);
	vec3 wp = c + (r_ * VERTEX.x + u_ * VERTEX.y) * fr * 1.12;
	float g = textureLod(g_noise, o.xz / 130.0 - g_time * vec2(0.075, 0.03), 0.0).r - 0.5;
	wp += vec3(1.0, 0.0, 0.5) * g * 1.4 * (VERTEX.y + 0.5);
	float de = distance(o, g_eye);
#ifdef PHONE
	// it waits behind the leaves until they are all there, then wears away dab by dab
	de *= own_way(o.xz);
	float worn = smoothstep(fade.x * 0.90, fade.x, de);
	if (worn <= 0.0 || de >= until) wp = o;
#else
	if (de < fade.x) wp = o;
#endif
	v_cell = vec4(float(sp) * 3.0, fract((atan(f_.x, f_.z) - INSTANCE_CUSTOM.z) / 6.2831853) * YAWS, tilt,
#ifdef PHONE
		worn);
	v_wp = wp;
#else
		smoothstep(fade.x, fade.y, de));
#endif
	UV = vec2(VERTEX.x + 0.5, 0.5 - VERTEX.y);
	float id = h1(floor(o.xz));
	v_tint = mix(vec3(0.82, 0.95, 0.95), vec3(1.28, 1.12, 0.72), id * id);
	v_vis = sun_vis(c);
	v_air = air(c, CAMERA_POSITION_WORLD);
#ifdef PHONE
	v_sun = vec3(dot(r_, g_sun_dir), dot(u_, g_sun_dir), dot(f_, g_sun_dir));
	v_shade = g_shade_col * mix(vec3(0.72, 0.92, 1.35), vec3(1.0), smoothstep(0.35, 0.8, dot(g_shade_col, vec3(0.33)) / dot(g_sun_col, vec3(0.33))));
	v_light = (g_sun_col - v_shade) * v_vis;
#endif
#ifdef SOLID
	vec2 off = fract(v_cell.yz + 0.5) - 0.5;
	v_at.xy = vec2(mod(floor(v_cell.y + 0.5), YAWS), floor(v_cell.z + 0.5));
	v_at.zw = abs(off.x) > abs(off.y) ? vec2(mod(v_at.x + sign(off.x), YAWS), v_at.y) : vec2(v_at.x, clamp(v_at.y + sign(off.y), 0.0, 2.0));
	v_at.yw += v_cell.x;
	v_turn = 0.5 * smoothstep(0.34, 0.5, max(abs(off.x), abs(off.y)));
	v_shade *= v_tint / 1.4;
	v_light *= v_tint / 1.4;
#endif
	VERTEX = (VIEW_MATRIX * vec4(wp, 1.0)).xyz;
	NORMAL = (VIEW_MATRIX * vec4(f_, 0.0)).xyz;
}
void fragment() {
#ifdef PHONE
	if (unpainted(v_wp, v_cell.w)) discard;
#else
	float g = fract(52.9829189 * fract(dot(floor(FRAGCOORD.xy), vec2(0.06711056, 0.00583715))));
	if (g < 1.0 - v_cell.w) discard;
	const vec2 MIX = vec2(0.25, 0.75);
#endif
#ifdef SOLID
	vec2 to = clamp(UV, 0.01, 0.99);
	const vec2 SC = vec2(1.0 / 8.0, 1.0 / 15.0);
	mediump vec4 n = texture(atlas_n, (v_at.xy + to) * SC), c;
	mediump float hole = mix(0.5, 0.22, clamp(-VERTEX.z / 1500.0, 0.0, 1.0));
	if (v_turn > 0.01) { n = mix(n, texture(atlas_n, (v_at.zw + to) * SC), v_turn); hole *= 1.0 - 0.6 * v_turn; }
	if (n.a < hole) discard;
	// from a coarse picture: the mass of the crown in one wash, no single leaves
	c = texture(atlas_c, (v_at.xy + to) * SC, 2.0);
	mediump vec2 k = shares(dot(n.xyz * 2.0 - 1.0, v_sun) * 0.5 + 0.5, 0.5);
	ALBEDO = dusk(c.rgb) * (v_shade * k.x + v_light * k.y);
	FOG = v_air;
#else
	// four baked views surround ours; the pixel grain mixes them, so turning never jumps
#ifdef PHONE
	// grain would show: the nearest view, and the next one washed over it while turning from one to the other
	float col = mod(floor(v_cell.y + 0.5), YAWS), row = floor(v_cell.z + 0.5);
#else
	float col = mod(floor(v_cell.y) + step(fract(g * 7.0), smoothstep(MIX.x, MIX.y, fract(v_cell.y))), YAWS);
	float row = floor(v_cell.z) + step(fract(g * 13.0) + 0.001, smoothstep(MIX.x, MIX.y, fract(v_cell.z)));
#endif
	vec2 sc = 1.0 / vec2(YAWS, 15.0);
	vec2 uv = (vec2(col, v_cell.x + row) + clamp(UV, 0.01, 0.99)) * sc;
	vec2 dx = dFdx(UV) * sc, dy = dFdy(UV) * sc;
	vec4 n = textureGrad(atlas_n, uv, dx, dy);
	float dist = -VERTEX.z;
	float hole = mix(0.5, 0.22, clamp(dist / 1500.0, 0.0, 1.0));
#ifdef PHONE
	vec2 off = fract(v_cell.yz + 0.5) - 0.5;
	bool turning = abs(off.x) > abs(off.y);
	float w = 0.5 * smoothstep(0.34, 0.5, max(abs(off.x), abs(off.y)));
	vec4 c2 = vec4(0.0);
	if (w > 0.01) {
		vec2 at2 = turning ? vec2(mod(col + sign(off.x), YAWS), row) : vec2(col, clamp(row + sign(off.y), 0.0, 2.0));
		vec2 uv2 = (vec2(at2.x, v_cell.x + at2.y) + clamp(UV, 0.01, 0.99)) * sc;
		n = mix(n, textureGrad(atlas_n, uv2, dx, dy), w);
		c2 = textureGrad(atlas_c, uv2, dx, dy);
		hole *= 1.0 - 0.6 * w;
	}
#endif
#ifdef PHONE
	if (n.a < hole) discard;
#else
	ALPHA = step(hole, n.a);
	ALPHA_SCISSOR_THRESHOLD = 0.5;
#endif
	vec4 c = textureGrad(atlas_c, uv, dx, dy);
#ifdef PHONE
	c = mix(c, c2, w);
#endif
	vec3 v = normalize(n.xyz * 2.0 - 1.0);
#ifndef FAR
	NORMAL = normalize((VIEW_MATRIX * vec4(r_ * v.x + u_ * v.y + f_ * v.z, 0.0)).xyz);
#endif
	float tone = mix(c.a, 0.5, 0.75);
	ALBEDO = dusk(c.rgb / 1.4 * v_tint * (0.76 + 0.48 * tone));
	ROUGHNESS = tone;
	FOG = v_air;
#ifdef FAR
	mediump vec2 k = shares(dot(v, v_sun) * 0.5 + 0.5, tone);
	ALBEDO *= v_shade * k.x + v_light * k.y;
#endif
#endif
}
#ifndef FAR
void light() {
	if (LIGHT_IS_DIRECTIONAL) {
		vec3 t = toon(dot(NORMAL, LIGHT), ROUGHNESS, v_vis);
		DIFFUSE_LIGHT += mix(t * vec3(0.72, 0.92, 1.35), t, smoothstep(0.35, 0.8, dot(t, vec3(0.33)) / dot(g_sun_col, vec3(0.33))));
	}
}
#endif
