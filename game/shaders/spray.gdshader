shader_type spatial;
// Water thrown up along the wizard's path. Each quad belongs to one point of the trail (see water.gdshader):
// UV2 = slot, side; COLOR = four randoms. Nothing is simulated: age gives the place in the air.
render_mode unshaded, cull_disabled, shadows_disabled, skip_vertex_transform;
stencil_mode write, compare_always, 0;
#include "common.gdshaderinc"
uniform vec4 trail[40];
varying vec3 v_col;
varying float v_age;
varying float v_id;
varying vec4 v_air;
void vertex() {
	int i = int(UV2.x + 0.5);
	vec4 a = trail[i], b = trail[(i + 39) % 40];
	vec4 r = COLOR;
	float t = g_time - a.z - r.a * 0.12, s = a.w;
	vec3 o = vec3(0.0, 0.0, 1e4);
	bool mist = r.b > 0.72;
	float up = (mist ? 1.0 + 1.6 * r.g : 2.2 + 5.0 * r.g * r.g) * (0.35 + 0.65 * s);
	if (s > 0.03 && b.w > 0.0 && t > 0.0 && t < up / 4.9) {
		vec2 d = a.xy - b.xy;
		float l = length(d);
		d /= max(l, 0.01);
		float out_ = (0.7 + 3.4 * r.r) * (mist ? 0.6 : 1.0) * (0.3 + 0.7 * s);
		vec2 p = a.xy - d * l * r.a + vec2(-d.y, d.x) * UV2.y * (0.25 + out_ * t) + d * 2.5 * s * t;
		float y = 0.05 + up * t - 4.9 * t * t;
		float k = t * 4.9 / up;
		float size = (mist ? 0.55 + 0.5 * r.r : 0.07 + 0.16 * r.r) * (0.4 + 0.6 * s) * (mist ? 0.5 + k : 1.0 - 0.45 * k);
		vec3 wp = vec3(p.x, y, p.y);
		o = (VIEW_MATRIX * vec4(wp, 1.0)).xyz;
		// drops stretch along their flight
		o.xy += VERTEX.xy * vec2(size, size * (mist ? 0.75 : 1.0 + 0.9 * abs(1.0 - 2.0 * k)));
		v_col = mix(mix(g_water_shallow, vec3(1.0), mist ? 0.62 : 0.85), vec3(1.0), 0.3) * mix(g_shade_col * 1.2, g_sun_col, sun_vis(wp) * 0.85);
		v_age = k;
		v_air = air(wp, CAMERA_POSITION_WORLD);
	}
	v_id = r.r * 7.0 + r.g * 3.0 + (mist ? 100.0 : 0.0);
	VERTEX = o;
}
void fragment() {
	float r = length(UV - 0.5) * 2.0;
	float g = texture(g_dabs, UV * 0.10 + v_id * 0.37).r;
	if (r + (g - 0.5) * 1.3 > (v_id > 50.0 ? 0.95 - 0.7 * v_age : 0.95)) discard;
	ALBEDO = v_col;
	FOG = v_air;
}
