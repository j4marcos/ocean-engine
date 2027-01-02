shader_type canvas_item;
render_mode unshaded, blend_disabled;
// Phones: the colour of the whole land seen from afar, painted once behind the veil (main.gd) and read as g_ground.
// The same as terrain.gdshaderinc makes of it, with every brush at rest. rgb: root of the colour, a: how much of it is rock
#define PHONE
#include "common.gdshaderinc"

void fragment() {
	vec2 p = (UV - 0.5) * WORLD;
	float y = textureLod(g_height, UV, 0.0).r;
	vec4 nm = textureLod(g_normal, UV, 0.0), sp = textureLod(g_splat, UV, 0.0);
	vec3 n = vec3(nm.x * 2.0 - 1.0, 0.0, nm.y * 2.0 - 1.0);
	n.y = sqrt(max(1.0 - dot(n.xz, n.xz), 0.02));
	float slope = 1.0 - normalize(n).y;
	vec4 b = vec4(0.5), d = vec4(0.5);
	float macro = textureLod(g_noise, p / 1500.0, 0.0).r, meso = textureLod(g_noise, p.yx / 260.0, 0.0).r;
	float fm = smoothstep(0.35, 0.5, sp.r), oldf = old_forest(p);
	vec3 alb = mix(turf(p, sp, b, d, macro, meso), vec3(0.055, 0.172, 0.058), fm * (1.0 - 0.6 * oldf));
	vec3 earth = vec3(0.465, 0.372, 0.212);
	alb = mix(alb, mix(vec3(0.784, 0.686, 0.461), earth, smoothstep(3.0, 7.0, y)), smoothstep(0.40, 0.60, sp.b));
	float pave = paved(p, y);
	alb = mix(alb, mix(vec3(0.54, 0.475, 0.39), vec3(0.24, 0.30, 0.13), smoothstep(0.62, 0.8, meso + (1.0 - pave) * 0.5)), pave);
	float rk = smoothstep(0.17, 0.27, slope + (meso - 0.5) * 0.12) * (1.0 - pave);
	float hi = smoothstep(260.0, 620.0, y);
	alb = mix(alb, mix(vec3(0.555, 0.50, 0.397), vec3(0.589, 0.57, 0.551), hi), rk);
	float snow = smoothstep(0.0, 0.03, (y - 560.0) / 900.0 + (0.30 - slope) * 0.55 + (meso - 0.5) * 0.2) * smoothstep(420.0, 560.0, y);
	alb = mix(alb, vec3(0.93, 0.92, 0.90), snow);
	alb = mix(alb, vec3(0.143, 0.127, 0.228), 1.0 - smoothstep(120.0, 175.0, distance(p, vec2(3250.0, -1050.0)) + 13.0));
	alb *= mix(0.72, 1.12, smoothstep(0.30, 0.62, nm.z));
	if (y < 0.6) alb = mix(alb, alb * vec3(0.55, 0.7, 0.7), 0.7);
	COLOR = vec4(sqrt(clamp(alb, 0.0, 1.0)), rk * (1.0 - snow));
}
