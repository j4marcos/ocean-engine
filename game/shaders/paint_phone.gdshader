shader_type canvas_item;
render_mode unshaded, blend_disabled;
// Paint filter, grade and enlargement of the phone in one pass: nine reads of the small picture, straight onto the
// screen. Of the four corners round a pixel the calmest wins, as in paint_web.gdshader; being picked at the full
// size of the screen, edges stay sharp however small the picture is.
uniform mediump float radius = 2.0;
uniform mediump float saturation = 1.06;
uniform mediump float vignette = 0.35;
// 1 while the arcane sight opens: alpha then says where it has come to (sight_mark.gdshader)
uniform mediump float spirits = 0.0;
uniform mediump float gamma = 0.6;
// the veil of light that the glow of the other renderers lays over everything, in the colour of the air
global uniform vec3 g_horizon;
global uniform vec4 g_air;
global uniform float g_night;
const mediump vec3 LUMA = vec3(0.3, 0.55, 0.15);

void calm(mediump vec3 a, mediump vec3 b, mediump vec3 c, mediump vec3 d, inout mediump vec3 best, inout mediump float bv) {
	mediump vec3 hi = max(max(a, b), max(c, d)), lo = min(min(a, b), min(c, d));
	mediump float v = dot(hi - lo, vec3(1.0));
	if (v < bv) { bv = v; best = (a + b + c + d) * 0.25; }
}
void fragment() {
	vec2 px = TEXTURE_PIXEL_SIZE;
	// how far apart the reads are: a share of the screen, but never so close that they read the same texel
	vec2 st = vec2(px.x / px.y, 1.0) * max(radius * 0.72 / 1080.0, px.y * 0.72);
	mediump vec4 mid = textureLod(TEXTURE, UV, 0.0);
	mediump vec3 raw = mid.rgb;
	mediump vec3 w = textureLod(TEXTURE, UV + vec2(-st.x, 0.0), 0.0).rgb;
	mediump vec3 e = textureLod(TEXTURE, UV + vec2(st.x, 0.0), 0.0).rgb;
	mediump vec3 n = textureLod(TEXTURE, UV + vec2(0.0, -st.y), 0.0).rgb;
	mediump vec3 s = textureLod(TEXTURE, UV + vec2(0.0, st.y), 0.0).rgb;
	mediump vec3 best = raw;
	mediump float bv = 1e3;
	calm(raw, w, n, textureLod(TEXTURE, UV - st, 0.0).rgb, best, bv);
	calm(raw, e, n, textureLod(TEXTURE, UV + vec2(st.x, -st.y), 0.0).rgb, best, bv);
	calm(raw, w, s, textureLod(TEXTURE, UV + vec2(-st.x, st.y), 0.0).rgb, best, bv);
	calm(raw, e, s, textureLod(TEXTURE, UV + st, 0.0).rgb, best, bv);
	// stars and lamps are smaller than the brush: keep them
	mediump vec3 c = mix(best, raw, smoothstep(0.12, 0.3, dot(raw - best, LUMA)));
	c += (c * 0.14 + g_horizon * (mix(0.018, 0.055, g_night) * (1.0 - 0.9 * g_air.w))) * (1.0 - min(c, 1.0));
	c = pow(c, vec3(gamma));
	c = max(mix(vec3(dot(c, LUMA)), c, saturation), 0.0);
	if (spirits > 0.5) {
		// thin veils of light do not bring the old colours back, lines do
		// matter dims to a blue shade of itself, as in paint_post.glsl
		mediump float q = 1.0 - smoothstep(0.35, 0.85, mid.a), k = dot(c, LUMA);
		mediump vec3 shade = mix(vec3(0.02, 0.035, 0.11), vec3(0.11, 0.33, 0.50), smoothstep(0.0, 0.52, k));
		c = mix(c, mix(shade, vec3(0.50, 0.86, 0.98), smoothstep(0.52, 1.0, k)), q);
	}
	mediump vec2 v = UV - 0.5;
	COLOR = vec4(c * (1.0 - vignette * dot(v, v)), 1.0);
}
