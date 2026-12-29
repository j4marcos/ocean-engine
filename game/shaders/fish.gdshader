shader_type spatial;
// One draw per shoal. custom: phase, roaming radius, random, body scale. The whole path runs on the GPU.
render_mode unshaded, cull_disabled, shadows_disabled;
stencil_mode write, compare_always, 0;
#include "common.gdshaderinc"
varying vec3 wp;
varying vec3 vn;
varying float deep;
void vertex() {
	vec4 k = INSTANCE_CUSTOM;
	vec3 c = MODEL_MATRIX[3].xyz;
	float t = g_time * (0.26 + 0.05 * sin(c.x)) + c.z;
	float a = t + k.x;
	vec2 off = vec2(sin(k.z * 40.0), cos(k.z * 73.0)) * (0.5 + 0.25 * k.w);
	// a slow figure that never quite repeats; the shoal strings out along it
	vec2 p = vec2(sin(a) + 0.35 * sin(a * 2.3 + 1.0), cos(a * 0.9) + 0.35 * cos(a * 1.7)) * k.y * 0.7 + off;
	vec2 d = vec2(cos(a) + 0.8 * cos(a * 2.3 + 1.0), -0.9 * sin(a * 0.9) - 0.6 * sin(a * 1.7));
	float y = c.y + 0.35 * sin(t * 1.3 + k.z * 9.0) + off.x * 0.2;
	// scatter from the wizard's shadow
	vec2 h = c.xz + p - g_hero.xz;
	float near = exp(-dot(h, h) / 14.0) * (1.0 - smoothstep(2.0, 6.0, g_hero.y));
	p += normalize(h + 0.001) * near * 2.6;
	d = normalize(d + normalize(h + 0.001) * near * 3.0);
	// now and then one leaps
	float lp = fract(g_time * 0.035 + k.z * 7.0 + c.x * 0.37);
	float jump = lp < 0.045 && k.z > 0.72 ? lp / 0.045 : 0.0;
	float up = 4.0 * jump * (1.0 - jump);
	y = mix(y, 0.9 * k.w, up);
	vec3 v = VERTEX * k.w * 1.5;
	float sw = sin(g_time * (7.0 + near * 14.0) + k.z * 30.0 - UV2.y * 9.0);
	v.x += sw * UV2.y * UV2.y * 0.55 * k.w;
	float tilt = jump > 0.0 ? (jump - 0.5) * 1.8 : 0.0;
	v.yz = mat2(vec2(cos(tilt), sin(tilt)), vec2(-sin(tilt), cos(tilt))) * v.yz;
	vec3 f = vec3(d.x, 0.0, d.y), r = vec3(-d.y, 0.0, d.x);
	wp = vec3(c.x + p.x, y, c.z + p.y) + r * v.x + vec3(0.0, v.y, 0.0) - f * v.z;
	vn = normalize(r * NORMAL.x + vec3(0.0, NORMAL.y, 0.0) - f * NORMAL.z);
	deep = clamp(-wp.y, 0.0, 6.0);
	VERTEX = (inverse(MODEL_MATRIX) * vec4(wp, 1.0)).xyz;
}
void fragment() {
	vec3 c = COLOR.rgb * mix(g_shade_col, g_sun_col, smoothstep(0.0, 0.35, vn.y) * sun_vis(wp));
	c = mix(c, mix(g_water_shallow, g_water_deep, 0.5) * mix(g_shade_col, g_sun_col, 0.5), clamp(deep * 0.10, 0.0, 0.3));
	// the water above washes it out, so it is painted stronger than it is
	ALBEDO = dusk(c) * vec3(1.9, 1.25, 1.0);
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
