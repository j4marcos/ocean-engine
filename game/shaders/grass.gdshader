shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_disabled, skip_vertex_transform, shadows_disabled;
#include "common.gdshaderinc"
uniform float extent = 130.0;
varying vec3 wp;
varying vec3 v_col;
varying float v_vis;
varying float v_tone;

void vertex() {
	vec3 o = MODEL_MATRIX[3].xyz;
	vec2 cam = CAMERA_POSITION_WORLD.xz;
	vec2 p = cam + mod(o.xz - cam, extent) - extent * 0.5;
	vec2 cell = floor(p * 2.0);
	float r = h1(mod(o.xz, 97.0));
	float d = length(p - cam) / (extent * 0.5);
	vec2 uv = world_uv(p);
	vec4 sp = textureLod(g_splat, uv, 0.0);
	vec3 nm = textureLod(g_normal, uv, 0.0).xyz;
	vec3 n = vec3(nm.x * 2.0 - 1.0, 0.0, nm.y * 2.0 - 1.0);
	n.y = sqrt(max(1.0 - dot(n.xz, n.xz), 0.01));
	float y = textureLod(g_height, uv, 0.0).r;
	float meso = textureLod(g_noise, p.yx / 260.0, 0.0).r;
	float patchy = textureLod(g_noise, p / 41.0, 0.0).r;
	float s = (0.55 + 1.1 * patchy) * mix(1.0, 0.55, smoothstep(0.2, 0.5, sp.g));
	s *= step(1.6, y) * step(sp.b, 0.45) * (1.0 - smoothstep(0.17, 0.23, 1.0 - n.y)) * (1.0 - smoothstep(500.0, 600.0, y));
	s *= 1.0 - smoothstep(0.65 + 0.3 * r, 0.75 + 0.3 * r, d);
	float oldf = 1.0 - smoothstep(420.0, 640.0, distance(p, vec2(-900.0, -1900.0)));
	s *= mix(1.0, step(0.55, patchy + r * 0.2) * 0.7, oldf);
	s *= smoothstep(150.0, 185.0, distance(p, vec2(3250.0, -1050.0)));
	float a = r * 6.283;
	vec3 v = VERTEX;
	v.xz = mat2(vec2(cos(a), sin(a)), vec2(-sin(a), cos(a))) * v.xz;
	v *= s * vec3(1.35, 1.15, 1.35);
	float t = UV2.y;
	float gust = textureLod(g_noise, p / 60.0 - g_time * vec2(0.16, 0.06), 0.0).r - 0.4;
	v.xz += vec2(1.0, 0.5) * t * t * s * (gust * 1.5 + 0.07 * sin(g_time * 5.0 + r * 40.0));
	wp = vec3(p.x, y - 0.05, p.y) + v;
	vec3 base = mix(vec3(0.17, 0.36, 0.055), vec3(0.42, 0.56, 0.10), smoothstep(0.35, 0.6, meso * 0.7 + r * 0.3));
	base = mix(base, vec3(0.62, 0.42, 0.11), step(0.72, sp.a * 0.9 + (r - 0.5) * 0.5));
	base = mix(base, mix(vec3(0.06, 0.22, 0.05), vec3(0.24, 0.46, 0.08), r), oldf);
	v_col = base * mix(0.62, 1.32, t);
	float fl = h1(mod(o.xz, 53.0) + 9.0);
	if (fl > 0.955 && t > 0.9) v_col = fl > 0.985 ? vec3(0.35, 0.55, 0.95) : vec3(0.98, 0.95, 0.85);
	v_vis = sun_vis(wp);
	v_tone = r;
	VERTEX = (VIEW_MATRIX * vec4(wp, 1.0)).xyz;
	NORMAL = (VIEW_MATRIX * vec4(n, 0.0)).xyz;
}
void fragment() {
	ALBEDO = dusk(v_col);
	if (!FRONT_FACING) NORMAL = -NORMAL;
	FOG = air(wp, CAMERA_POSITION_WORLD);
}
void light() {
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += toon(dot(NORMAL, LIGHT) + 0.25, v_tone, v_vis * step(0.5, ATTENUATION));
	else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * 0.3;
}
