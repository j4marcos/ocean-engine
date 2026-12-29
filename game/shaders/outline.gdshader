shader_type spatial;
render_mode unshaded, cull_front, shadows_disabled;
#include "common.gdshaderinc"
uniform float cloth = 0.0;
uniform vec3 wind = vec3(0.0, 0.0, 1.0);
void vertex() {
	float w = UV2.y * cloth;
	float ph = VERTEX.z * 3.4 - g_time * 9.0;
	vec3 n = NORMAL;
	VERTEX += vec3(sin(ph + VERTEX.y * 3.0) * 0.09, sin(ph * 0.83 + VERTEX.x * 4.0) * 0.13, sin(ph * 0.5) * 0.05) * w + wind * w * 0.25;
	float d = -(MODELVIEW_MATRIX * vec4(VERTEX, 1.0)).z;
	VERTEX += n * clamp(d * 0.0013, 0.003, 0.03);
}
void fragment() { ALBEDO = mix(vec3(0.03, 0.022, 0.03), g_shade_col * 0.12, 0.5); }
