shader_type spatial;
// Opaque materials cannot leave a value in alpha, so they write their kind to the stencil and this
// screen-wide quad turns it into alpha for paint_post: 1 scenery, 0.97 hero, 0.8 soft, 0.6 leaves (no line at any distance).
render_mode unshaded, blend_mul, cull_disabled, depth_test_disabled, depth_draw_never, shadows_disabled, fog_disabled;
stencil_mode read, compare_equal, 3;
void vertex() { POSITION = vec4(VERTEX.xy, 1.0, 1.0); }
void fragment() { ALBEDO = vec3(1.0); ALPHA = 0.6; }
