shader_type canvas_item;
render_mode unshaded;
// Paint filter and grade for renderers without compute. Works on the finished 8-bit image.
uniform sampler2D screen : hint_screen_texture, repeat_disable, filter_linear;
uniform float radius = 2.0;
uniform float saturation = 1.0;
uniform float vignette = 0.35;
// this renderer comes out darker than Forward+; measured on matching views
uniform float gamma = 0.6;
// 1 while the arcane sight opens: alpha then says where it has come to (sight_mark.gdshader)
uniform float spirits = 0.0;
vec3 tap(vec2 uv) { return textureLod(screen, uv, 0.0).rgb; }
void fragment() {
	vec2 uv = SCREEN_UV;
	vec2 st = SCREEN_PIXEL_SIZE * max(radius / SCREEN_PIXEL_SIZE.y / 1080.0, 1.0) * 0.5;
	vec3 best = vec3(0.0);
	float bv = 1e9;
	for (int s = 0; s < 4; s++) {
		vec2 dir = vec2((s & 1) == 0 ? -1.0 : 1.0, (s & 2) == 0 ? -1.0 : 1.0);
		vec3 m = vec3(0.0), sq = vec3(0.0);
		for (int j = 0; j < 3; j++) for (int i = 0; i < 3; i++) {
			vec3 c = tap(uv + dir * vec2(float(i), float(j)) * st);
			m += c;
			sq += c * c;
		}
		m /= 9.0;
		vec3 va = abs(sq / 9.0 - m * m);
		float v = va.r + va.g + va.b;
		if (v < bv) { bv = v; best = m; }
	}
	vec3 raw = tap(uv);
	// stars and lamps are smaller than the brush: keep them
	float l = dot(raw, vec3(0.3, 0.55, 0.15));
	vec3 c = mix(best, raw, smoothstep(0.12, 0.3, l - dot(best, vec3(0.3, 0.55, 0.15))));
	c = pow(max(c, 0.0), vec3(gamma));
	c = max(mix(vec3(dot(c, vec3(0.3, 0.55, 0.15))), c, saturation), 0.0);
	if (spirits > 0.5) {
		// thin veils of light do not bring the old colours back, lines do
		// matter dims to a blue shade of itself, as in paint_post.glsl
		float s = 1.0 - smoothstep(0.35, 0.85, textureLod(screen, uv, 0.0).a), k = dot(c, vec3(0.3, 0.55, 0.15));
		vec3 shade = mix(vec3(0.02, 0.035, 0.11), vec3(0.11, 0.33, 0.50), smoothstep(0.0, 0.52, k));
		c = mix(c, mix(shade, vec3(0.50, 0.86, 0.98), smoothstep(0.52, 1.0, k)), s);
	}
	vec2 v = uv - 0.5;
	COLOR = vec4(c * (1.0 - vignette * dot(v, v)), 1.0);
}
