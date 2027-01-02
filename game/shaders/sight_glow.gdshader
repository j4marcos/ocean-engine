shader_type spatial;
// Light of the arcane sight on phones: veins that wander over the land and the front of the wave. Drawn over
// sight_mark: where there is light, alpha goes back to 1 and the colour stays as it is here.
render_mode unshaded, blend_mix, cull_disabled, depth_test_disabled, depth_draw_never, shadows_disabled, fog_disabled;
#include "sight.gdshaderinc"
// Glowing veins, as in paint_post.glsl.
float veins(vec3 w, float t, float wide) {
	vec2 q = w.xz * 0.085 + w.y * vec2(0.11, 0.13);
	q += 1.3 * sin(q.yx * 0.63 + vec2(t * 0.11, -t * 0.09));
	q += 0.7 * sin(q.yx * 1.71 + vec2(-t * 0.17, 2.0));
	return 1.0 - smoothstep(0.0, wide, abs(sin(q.x) + sin(q.y * 0.83) * 0.9));
}
void fragment() {
	vec3 w = behind(SCREEN_UV, INV_PROJECTION_MATRIX, INV_VIEW_MATRIX);
	float way = distance(w, CAMERA_POSITION_WORLD);
	float v = 0.0;
	if (way < 700.0) {
		float beat = 0.55 + 0.45 * sin(seconds * 1.6 - distance(w.xz, CAMERA_POSITION_WORLD.xz) * 0.16);
		v = veins(w, seconds, 0.07 + way * 0.0016) * beat * (1.0 - smoothstep(120.0, 700.0, way)) * reached(way);
	}
	float ring = exp(-abs(way - sight) / (way * 0.10 + 1.5) * 3.0) * step(sight, 40000.0);
	ALBEDO = mix(vec3(0.02, 0.48, 0.68), vec3(0.18, 0.80, 1.0), ring);
	ALPHA = max(v * 0.85, ring);
}
