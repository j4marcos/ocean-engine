shader_type spatial;
// Contour of the wizard for renderers without the compute pass: a pushed-out hull with uneven pressure.
render_mode unshaded, cull_front, shadows_disabled;
#include "common.gdshaderinc"
#include "skin.gdshaderinc"
varying vec3 v_c;
void vertex() {
	skin(VERTEX, NORMAL, UV, UV2);
	float d = -(MODELVIEW_MATRIX * vec4(VERTEX, 1.0)).z;
	float press = textureLod(g_noise, UV * 1.7 + UV2.x * 0.13, 0.0).r;
	VERTEX += NORMAL * clamp(d * 0.0015, 0.002, 0.02) * smoothstep(0.25, 0.75, press);
	v_c = COLOR.rgb;
}
void fragment() { ALBEDO = v_c * v_c * 0.35 * mix(g_shade_col, vec3(1.0), 0.4) + vec3(0.01); }
