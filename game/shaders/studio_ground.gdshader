shader_type spatial;
// Plain painted lawn for the model studio.
render_mode ambient_light_disabled, specular_disabled;
#include "common.gdshaderinc"
varying vec3 wp;
void vertex() { wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; }
void fragment() {
	vec4 d = brush_lod(g_dabs, wp.xz, distance(wp, CAMERA_POSITION_WORLD), 9.0);
	ALBEDO = mix(vec3(0.20, 0.34, 0.09), vec3(0.34, 0.47, 0.13), d.r);
	ROUGHNESS = d.r;
}
void light() { DIFFUSE_LIGHT += toon(dot(NORMAL, LIGHT), 0.5, smoothstep(0.35, 0.65, ATTENUATION)); }
