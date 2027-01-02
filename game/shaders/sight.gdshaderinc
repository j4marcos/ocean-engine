// What both quads of the arcane sight on phones share (sight_mark, sight_glow).
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest, repeat_disable;
// metres the sight has spread, and its clock
uniform float sight = 0.0;
uniform float seconds = 0.0;
void vertex() { POSITION = vec4(VERTEX.xy, 1.0, 1.0); }
// the point of the world behind a pixel
vec3 behind(vec2 uv, mat4 ip, mat4 iv) {
	float d = textureLod(depth_tex, uv, 0.0).r;
#if CURRENT_RENDERER == RENDERER_COMPATIBILITY
	d = d * 2.0 - 1.0;
#endif
	vec4 v = ip * vec4(uv * 2.0 - 1.0, d, 1.0);
	return (iv * vec4(v.xyz / v.w, 1.0)).xyz;
}
float reached(float way) { return smoothstep(-(way * 0.10 + 1.5), 0.0, sight - way); }
