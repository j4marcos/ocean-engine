shader_type spatial;
// Wizards shine in the arcane sight on phones; everywhere else paint_post.glsl does this.
render_mode unshaded, blend_add, cull_disabled, depth_test_disabled, depth_draw_never, shadows_disabled, fog_disabled;
stencil_mode read, compare_equal, 2;
uniform float sight = 0.0;
void vertex() { POSITION = vec4(VERTEX.xy, 1.0, 1.0); }
void fragment() { ALBEDO = vec3(0.07, 0.16, 0.24) * smoothstep(2.0, 30.0, sight); }
