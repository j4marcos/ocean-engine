shader_type spatial;
// Sailcloth: filled by the wind, gathered to its yard, seen against the light. Pose comes from rig.rs.
render_mode ambient_light_disabled, specular_disabled, cull_disabled;
stencil_mode write, compare_always, 1;
#include "common.gdshaderinc"
#ifdef PHONE
#include "coats.gdshaderinc"
#endif
global uniform sampler2DArray g_paint : repeat_enable, filter_linear_mipmap_anisotropic;
// 0 gathered, 1 fully set
uniform float set = 1.0;
// depth of the belly in metres, signed
uniform float belly = 1.5;
// 0 full .. 1 flapping
uniform float luff = 0.0;
// width and height in metres
uniform vec2 span = vec2(12.0, 7.0);
uniform float flag = 0.0;
uniform float crest = 0.0;
// how far the mast's yards are turned: ropes undo it at their fixed end
uniform float brace = 0.0;
varying vec3 wp;
varying vec3 wn;
varying vec3 v_side;
varying vec3 v_down;
varying vec2 uv_;
varying vec2 at_;
// way from the cloth to its yard, metres
varying float v_far;

// Belly: hollow under the yard, deepest in the lower third, foot free to swell between its corners.
float shape(vec2 q) {
	float e = abs(2.0 * q.x - 1.0);
	return (1.0 - 0.55 * e * e - 0.45 * e * e * e * e * e) * sin(pow(max(q.y, 0.0), 1.18) * 2.45) * (1.0 + 0.10 * sin(q.x * 5.0 + span.x));
}
vec3 pose(vec3 p, vec3 n, vec3 home, vec2 q) {
	if (flag > 0.5) {
		// a slow whip runs down the streamer and grows toward the tails
		float t = g_time * 4.2, l = q.x * span.x;
		float k = q.x * (0.55 + 0.6 * q.x);
		p.x += (0.34 * sin(l * 1.55 - t) + 0.13 * sin(l * 3.4 - t * 1.7 + q.y * 1.6)) * k * min(span.x * 0.22, 1.3);
		p.y += (0.16 * sin(l * 1.1 - t * 0.8 + 1.0) * k - 0.12 * q.x * q.x) * min(span.x * 0.25, 1.4);
		return p;
	}
	float in_ = 1.0 - set;
	p += home * in_ * 0.97;
	float w = g_time * 5.0;
	float flap = luff * (0.45 * sin(q.x * 11.0 + w * 1.3) * sin(q.y * 7.0 - w) + 0.25 * sin(q.y * 15.0 - w * 1.9)) * q.y;
	float breathe = 1.0 + 0.05 * sin(g_time * 0.9 + q.x * 2.0) + 0.02 * sin(g_time * 2.7 + q.y * 5.0);
	// half taken in, the cloth hangs in deep folds from its yard
	float fold = sin(q.x * span.x * 2.3 + 1.7 * sin(q.x * span.x * 0.7)) * 0.20 * sin(3.14159 * set) * sin(q.y * 2.6);
	p += n * (shape(q) * belly * breathe + flap * min(abs(belly) + 0.5, 1.2) + fold) * smoothstep(0.0, 0.5, set);
	// the furled roll: fat between its gaskets, no two swags alike
	float k = in_ * in_ * in_;
	float g = q.x * span.x / 1.05, id = floor(g), f = abs(sin(fract(g) * 3.14159));
	float fat = 0.15 + (0.07 + 0.09 * h1(vec2(id, span.x))) * f;
	// only what hangs under a yard has swags
	float hang = 0.18 * f * h1(vec2(id, 7.0 + span.y)) * step(0.0, home.y);
	float a = q.y * 6.2831853;
	float crumple = 1.0 + 0.16 * sin(a * 3.0 + g * 5.0) * f;
	vec3 up = normalize(home + vec3(0.0, 1e-4, 0.0));
	p += (n * sin(a) * fat * crumple + up * ((cos(a) - 1.0) * fat * crumple - hang * (1.0 - cos(a)) * 0.5)) * k;
	return p;
}
void vertex() {
	vec3 home = CUSTOM0.xyz;
	uv_ = UV;
	at_ = UV2;
	v_far = length(home);
	if (UV2.x > 1.5) {
		// a rope: one end goes with spar or cloth, the other stays fast to the ship
		float s = sin(brace), c = cos(brace);
		vec3 b = home;
		if (UV2.x < 2.5) VERTEX += (vec3(c * b.x - s * b.z, b.y, s * b.x + c * b.z) - b) * UV2.y;
		// the jibs (4) are hauled fore and aft, the others across
		VERTEX += (UV2.x > 3.5 ? vec3(0.0, UV.yx) : vec3(UV, 0.0)) * (1.0 - set) * (1.0 - UV2.y);
		wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
		// at least a pixel wide, gone one after another by 115 m
		float away = distance(wp, g_eye);
		float px = PROJECTION_MATRIX[3][3] > 0.5 ? 0.0 : 1.3 * away / (abs(PROJECTION_MATRIX[1][1]) * VIEWPORT_SIZE.y);
		VERTEX += NORMAL * clamp(px - 0.017, 0.0, 0.1);
		if (smoothstep(60.0, 115.0, away) > 0.05 + 0.9 * h1(home.xz)) VERTEX = vec3(0.0);
		wn = normalize(MODEL_NORMAL_MATRIX * NORMAL);
		v_side = v_down = vec3(0.0);
	} else {
		vec3 p = pose(VERTEX, NORMAL, home, UV2);
		vec3 up = length(home) > 0.01 ? normalize(home) : vec3(0.0, 1.0, 0.0);
		vec3 side = normalize(cross(up, NORMAL));
		const float e = 0.02;
		// slope of the cloth from the same pose a little further on
		vec3 o = pose(vec3(0.0), NORMAL, vec3(0.0, 1e-4, 0.0), UV2);
		vec3 a = pose(vec3(0.0), NORMAL, vec3(0.0, 1e-4, 0.0), UV2 + vec2(e, 0.0)) - o;
		vec3 b = pose(vec3(0.0), NORMAL, vec3(0.0, 1e-4, 0.0), UV2 + vec2(0.0, e)) - o;
		if (flag > 0.5) side = vec3(0.0, 0.0, 1.0);
		vec3 du = -side * span.x * e + a, dv = -up * span.y * e * mix(0.03, 1.0, set) + b;
		vec3 n = normalize(cross(du, dv));
		// rolled up, both sides of the turn are seen from outside
		if (dot(n, NORMAL) < 0.0 && set > 0.5) n = -n;
		if (set <= 0.5) { float t = UV2.y * 6.2831853; n = normalize(mix(NORMAL * sin(t) + vec3(0.0, cos(t), 0.0) + a * 1.2, dot(n, NORMAL) < 0.0 ? -n : n, smoothstep(0.15, 0.5, set))); }
		NORMAL = n;
		VERTEX = p;
		wp = (MODEL_MATRIX * vec4(p, 1.0)).xyz;
		wn = normalize(MODEL_NORMAL_MATRIX * n);
		v_side = normalize(MODEL_NORMAL_MATRIX * -side);
		v_down = normalize(MODEL_NORMAL_MATRIX * -up);
	}
}
varying float v_tone;
varying float v_vis;

// A cut patch: uneven outline, stitches just inside its rim. x = inside, y = stitches
vec2 patch_(vec2 p, vec2 c, vec2 h, float turn) {
	vec2 q = p - c;
	q = vec2(q.x * cos(turn) - q.y * sin(turn), q.x * sin(turn) + q.y * cos(turn));
	q += 0.06 * vec2(sin(q.y * 7.0 + c.x), sin(q.x * 6.0 + c.y * 3.0));
	vec2 d = h - abs(q);
	float e = min(d.x, d.y);
	float along = d.x < d.y ? q.y : q.x;
	return vec2(smoothstep(0.0, 0.015, e), (1.0 - smoothstep(0.012, 0.022, abs(e - 0.055))) * step(0.45, fract(along * 9.0)));
}
// side: 1 the lit face, 0 the one behind it, 0.5 solid; at: what cast shadows leave
vec3 cloth(float nl, float side, float at) {
	float s = side > 0.25 ? 1.0 : -1.0;
	float k = nl * s;
	// cloth turns to shade more gently than wood or stone
	float kk = k * 0.5 + 0.5 + (v_tone - 0.5) * 0.20;
	// blue-grey in the shade, whatever green the sky throws on the land
	vec3 sh = mix(g_shade_col, dot(g_shade_col, vec3(0.3, 0.5, 0.2)) * vec3(1.00, 1.0, 1.14), 0.75) * 1.32;
	vec3 lit = mix(sh, g_sun_col, smoothstep(0.32, 0.72, kk) * v_vis * at) + g_sun_col * smoothstep(0.74, 0.92, kk) * v_vis * at * 0.16;
	if (abs(side - 0.5) > 0.2) {
		// light soaks through the weave: cream at noon, apricot when the sun is low
		float day = v_vis * (1.0 - 0.75 * g_night);
		float low = 1.0 - smoothstep(0.20, 0.55, g_sun_dir.y);
		float thru = smoothstep(0.02, 0.55, -k + (v_tone - 0.5) * 0.12) * day * mix(0.55, 1.0, at);
		// a low sun sets the whole cloth alight, also where hills already shade the hull
		thru = max(thru, smoothstep(0.02, 0.4, -k) * low * (1.0 - g_night) * 0.85);
		vec3 warm = mix(vec3(0.70, 0.60, 0.44), vec3(0.98, 0.66, 0.40), low);
		// and even in shade the cloth is never as dead as a wall
		float noon = smoothstep(0.25, 0.60, g_sun_dir.y) * (1.0 - g_night);
		lit += g_sun_col * vec3(0.29, 0.275, 0.25) * noon * (1.0 - smoothstep(0.32, 0.72, kk) * v_vis * at);
		lit += sh * vec3(0.34, 0.27, 0.16) * (1.0 - g_night * 0.6) + g_sun_col * warm * thru;
	}
	return lit;
}
void fragment() {
	float dist = distance(wp, CAMERA_POSITION_WORLD);
	vec4 b = brush_lod(g_brush, uv_ * 2.0, dist, 7.0);
	vec3 n = wn;
	vec3 alb = COLOR.rgb;
	float relief = 0.5;
	if (at_.x < 1.5) {
		vec4 d = brush_lod(g_dabs, uv_.yx * 2.0, dist, 6.0);
		vec4 t = texture(g_paint, vec3(uv_, 11.0));
		relief = t.a;
		alb *= mix(vec3(1.0), t.rgb * 2.0, flag > 0.5 ? 0.8 : 0.45);
		float fine = 1.0 - smoothstep(40.0, 180.0, dist);
		// from afar panels are only a change of tone, never a grid of lines
		float near = 1.0 - smoothstep(32.0, 66.0, dist);
		if (flag < 0.5) {
			// the furled roll shows only the outer panels, not every painted detail squeezed together
			float open = smoothstep(0.15, 0.6, set);
			vec2 m = uv_ * 2.0;
			// panels sewn side by side, never quite one width; each bolt of cloth has its own tone
			float x = m.x / 1.1 + 0.13 * sin(floor(m.x / 1.1) * 2.7);
			float id = floor(x);
			float bolt = h1(vec2(id, 3.0 + floor(m.y / 3.1 + h1(vec2(id, 1.0)))));
			alb *= mix(vec3(0.91, 0.90, 0.92), vec3(1.05, 1.02, 0.96), mix(0.5, bolt, mix(0.6, 1.0, near)));
			float sx = min(fract(x), 1.0 - fract(x));
			float seam = 1.0 - smoothstep(0.012, 0.012 + 0.02 + fwidth(x), sx);
			alb *= 1.0 - 0.34 * seam * mix(0.16, 1.0, near);
			// two reef bands with their hanging cords
			for (int k = 0; k < 2; k++) {
				float y = (at_.y - (k == 0 ? 0.20 : 0.38)) * span.y;
				alb *= 1.0 - 0.13 * (1.0 - smoothstep(0.13, 0.15, abs(y))) * open * near;
				alb *= 1.0 - 0.30 * (1.0 - smoothstep(0.010, 0.028, abs(abs(y) - 0.14))) * near * open;
				float cx = abs(fract(at_.x * span.x / 0.62) - 0.5 + 0.03 * sin(y * 9.0)) * 0.62;
				alb = mix(alb, vec3(0.36, 0.25, 0.13), (1.0 - smoothstep(0.012, 0.026, cx)) * step(0.0, y) * step(y, 0.55) * fine * open * 0.85);
			}
			// pull of the sheets: creases fan out of the lower corners and die in the belly
			vec2 c0 = vec2(at_.x < 0.5 ? at_.x : 1.0 - at_.x, 1.0 - at_.y) * span;
			float r0 = length(c0), a0 = atan(c0.x, c0.y);
			vec2 c1 = vec2(c0.x, at_.y * span.y);
			float r1 = length(c1), a1 = atan(c1.x, c1.y);
			float cr = sin(a0 * 17.0 + 0.8 * sin(r0 * 1.3)) * exp(-r0 / 2.6) + 0.7 * sin(a1 * 14.0 + r1 * 0.5) * exp(-r1 / 1.9);
			float sag = sin(m.x * 2.1 + 1.3 * sin(m.y * 0.7 + m.x * 0.3)) * smoothstep(0.75, 0.05, at_.y) * 0.45;
			n = normalize(n + (v_side * (cr * 0.55 + sag * 0.30) + v_down * cr * 0.20) * open);
			alb *= 1.0 + (cr * 0.13 + sag * 0.05) * open;
			// weather: runs from the yard, tan foot, damp in the creases
			float n1 = texture(g_noise, vec2(m.x * 0.15, m.y * 0.025)).r, n2 = texture(g_noise, m * 0.055 + 0.4).g;
			float foot = smoothstep(0.62, 1.05, at_.y + (n2 - 0.5) * 0.7), head = smoothstep(0.30, 0.0, at_.y + (n1 - 0.45) * 0.8);
			vec3 stain = vec3(0.80, 0.68, 0.52);
			alb *= mix(vec3(1.0), stain, max(foot, head * 0.75) * 0.75 * mix(0.6, 1.0, open));
			alb *= mix(vec3(1.0), vec3(0.88, 0.80, 0.70), smoothstep(0.50, 0.66, n1) * 0.55);
			alb *= mix(vec3(1.0), stain, smoothstep(0.15, 0.6, -cr) * 0.5 * open);
			// a few mended places, sewn by hand
			float who = fract(span.x * 7.31);
			vec2 half_ = span * 0.5;
			vec2 at = (at_ - vec2(0.5, 0.0)) * span;
			vec2 p1 = patch_(at, vec2(half_.x * mix(-0.62, 0.55, who), span.y * 0.74), vec2(0.50, 0.38), 0.10);
			vec2 p2 = patch_(at, vec2(half_.x * mix(0.70, -0.55, who), span.y * 0.50), vec2(0.28, 0.46), -0.16);
			vec2 pt = max(p1, who > 0.45 ? p2 : vec2(0.0)) * open;
			alb = mix(alb, alb * vec3(0.84, 0.74, 0.58) + 0.01, pt.x);
			alb = mix(alb, vec3(0.20, 0.13, 0.08), pt.y * pt.x * fine * 0.8);
			// rope along the edges, foot worn to threads
			vec2 e = min(at_, 1.0 - at_) * span;
			float fray = (1.0 - at_.y) * span.y - 0.05 * texture(g_noise, vec2(m.x * 0.9, 0.3)).r * step(0.5, texture(g_noise, vec2(m.x * 0.11, 0.7)).g + 0.08);
			if (fray < 0.0 && set > 0.6) discard;
			alb *= mix(vec3(0.50, 0.40, 0.30), vec3(1.0), smoothstep(0.05, 0.08 + fwidth(e.x + e.y), min(e.x, e.y)));
			// gaskets round the roll
			float gk = abs(fract(at_.x * span.x / 1.05 + 0.5) - 0.5) * 1.05;
			alb = mix(alb, vec3(0.30, 0.21, 0.12), (1.0 - smoothstep(0.045, 0.06, gk)) * smoothstep(0.25, 0.05, set));
			// crescent cradling a star of eight points, faded madder; paint is lost only along seams and creases
			if (crest > 0.0) {
				vec2 q = (at_ - vec2(0.5, 0.52)) * span;
				float w = fwidth(q.x) + 0.02;
				const vec2 dir = vec2(0.50, -0.866);
				float moon = smoothstep(w, -w, length(q) - 2.25) * smoothstep(-w, w, length(q - dir * 0.86) - 1.72);
				vec2 s = q - dir * 0.80;
				vec2 s1 = sqrt(abs(s)), s2 = sqrt(abs(vec2(s.x + s.y, s.x - s.y) * 0.7071));
				float star = max(smoothstep(w, -w, s1.x + s1.y - 1.09), smoothstep(w, -w, s2.x + s2.y - 0.86));
				float lost = seam * 0.75 + 0.6 * smoothstep(0.62, 0.72, n1) + smoothstep(0.68, 0.76, d.r * 0.5 + b.g * 0.5) * 0.5;
				float k = max(moon, star) * open * step(0.01, crest) * (1.0 - min(lost, 0.8));
				alb = mix(alb, vec3(0.330, 0.050, 0.034) * mix(0.80, 1.2, t.a) * mix(1.0, 0.8, foot), k * 0.94);
			}
		} else {
			alb *= mix(1.10, 0.62, smoothstep(0.42, 0.50, abs(at_.y - 0.5)));
			alb = mix(alb, vec3(0.62, 0.42, 0.16), 0.75 * (1.0 - smoothstep(0.02, 0.035, abs(abs(at_.y - 0.5) - 0.37))) * smoothstep(0.96, 0.6, at_.x));
		}
	}
	alb *= mix(vec3(0.93, 0.95, 0.98), vec3(1.05, 1.03, 0.98), b.r);
	ALBEDO = dusk(alb);
	NORMAL = (VIEW_MATRIX * vec4(n, 0.0)).xyz;
	v_tone = mix(0.5, mix(b.r, relief, 0.35), at_.x > 1.5 ? 1.0 : 0.45);
	v_vis = sun_vis(wp);
	// which side of the cloth the eye is on; the roll and the ropes are solid
	bool solid = at_.x > 1.5 || set < 0.25 && flag < 0.5;
	ROUGHNESS = solid ? 0.5 : (dot(n, CAMERA_POSITION_WORLD - wp) > 0.0 ? 1.0 : 0.0);
#ifdef PHONE
	vec3 paint = ALBEDO;
	float side = solid ? 0.5 : (dot(n, CAMERA_POSITION_WORLD - wp) > 0.0 ? 1.0 : 0.0), nl = dot(normalize(n), g_sun_dir);
	if (!FRONT_FACING) nl = -nl;
	vec3 dark_ = paint * cloth(nl, side, 0.0);
	vec3 full_ = paint * cloth(nl, side, 1.0);
	vec4 haze_ = air(wp, CAMERA_POSITION_WORLD);
	LAY(paint, dark_, full_, haze_)
	SHOW
#else
	FOG = air(wp, CAMERA_POSITION_WORLD);
#endif
}
void light() {
#ifdef PHONE
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += sun_coat(smoothstep(0.35, 0.65, ATTENUATION));
	else DIFFUSE_LIGHT += lamp_coat(LIGHT_COLOR * ATTENUATION * 0.25);
#else
	if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += cloth(dot(NORMAL, LIGHT), ROUGHNESS, smoothstep(0.35, 0.65, ATTENUATION));
	else DIFFUSE_LIGHT += LIGHT_COLOR * ATTENUATION * 0.25;
#endif
}
