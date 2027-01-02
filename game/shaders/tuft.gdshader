shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, shadows_disabled;
stencil_mode write, compare_always, 3;
#include "common.gdshaderinc"
// Phones: a tree that is only a few pixels tall. The outline and the mean colours of its painted card (engine.rs, tufts)
// and nothing else: no picture and no holes, so a chip skips every tree that stands behind another one.
// nine corners for each row of the atlas, in card uv: six round the crown, three of the trunk
uniform vec2 shape[135];
uniform vec3 low[15];
uniform vec3 high[15];
// metres between which it stands in for the card, or for the lighter sets
uniform vec2 span = vec2(0.0, 1e9);
const float FR[5] = {15.0, 19.0, 15.0, 13.0, 4.0};
varying flat mediump vec4 v_air;
varying mediump vec3 v_shade;
varying mediump vec3 v_light;
varying mediump float v_k;

void vertex() {
	// custom: species, scale, yaw, random
	vec3 o = MODEL_MATRIX[3].xyz, wp = o;
	float de = distance(o, g_eye) * own_way(o.xz);
	v_shade = v_light = vec3(0.0);
	v_k = 0.0;
	v_air = vec4(0.0);
	if (de >= span.x && de < span.y) {
		int sp = int(INSTANCE_CUSTOM.x + 0.5), k = int(VERTEX.x + 0.5);
		float fr = FR[sp] * INSTANCE_CUSTOM.y;
		vec3 c = o + vec3(0.0, fr * 0.5, 0.0);
		vec3 f = normalize(CAMERA_POSITION_WORLD - c);
		vec3 r = normalize(cross(vec3(0.0, 1.0, 0.0), f + vec3(0.0001, 0.0, 0.0)));
		vec3 u = cross(f, r);
		float tilt = clamp(asin(clamp(f.y, -1.0, 1.0)) / 0.625, 0.0, 1.999);
		int row = sp * 3 + int(tilt);
		vec2 q = mix(shape[row * 9 + k], shape[(row + 1) * 9 + k], fract(tilt));
		wp = c + (r * (q.x - 0.5) + u * (0.5 - q.y)) * fr * 1.12;
		bool top = k > 1 && k < 6;
		vec3 paint = mix(top ? high[row] : low[row], top ? high[row + 1] : low[row + 1], fract(tilt));
		float id = h1(floor(o.xz));
		if (k > 5) paint *= 0.62;
		paint = dusk(paint * mix(vec3(0.82, 0.95, 0.95), vec3(1.28, 1.12, 0.72), id * id));
		vec3 n = normalize(r * (q.x - 0.5) * 2.4 + u * (top ? 0.9 : -0.35) + f * 0.7);
		v_k = dot(n, g_sun_dir) * 0.5 + 0.5;
		vec3 shade = g_shade_col * mix(vec3(0.84, 0.97, 1.14), vec3(1.0), smoothstep(0.35, 0.8, dot(g_shade_col, vec3(0.33)) / dot(g_sun_col, vec3(0.33))));
		v_shade = paint * shade;
		v_light = paint * (g_sun_col - shade) * sun_vis(c);
		v_air = air(c, CAMERA_POSITION_WORLD);
	}
	VERTEX = (VIEW_MATRIX * vec4(wp, 1.0)).xyz;
	NORMAL = vec3(0.0, 0.0, 1.0);
}
void fragment() {
	mediump vec2 k = shares(v_k, 0.5);
	ALBEDO = v_shade * k.x + v_light * k.y;
	FOG = v_air;
}
