shader_type spatial;
// Arcane sight where there is no compute pass (phones). This screen-wide quad leaves in alpha how far the sight
// has come: 1 = not here, less = spirit world. paint_web turns that into the blue shade, and the circles drawn
// later put alpha back to 1, so they keep their light. Wizards stay out of it: the stencil knows them.
render_mode unshaded, blend_mul, cull_disabled, depth_test_disabled, depth_draw_never, shadows_disabled, fog_disabled;
stencil_mode read, compare_not_equal, 2;
#include "sight.gdshaderinc"
void fragment() {
	float way = distance(behind(SCREEN_UV, INV_PROJECTION_MATRIX, INV_VIEW_MATRIX), CAMERA_POSITION_WORLD);
	float s = reached(way);
	ALBEDO = way > 20000.0 ? mix(vec3(1.0), vec3(0.75, 0.66, 1.0), s) : vec3(1.0);
	ALPHA = 1.0 - s;
}
