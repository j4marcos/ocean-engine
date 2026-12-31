#[compute]
#version 450
// Pass 0: brush pass, an edge-preserving filter, wide close by and fine in the distance.
// Then coloured ink. The result waits in a small format: root of a squeezed colour, 10 bits each, and a mark
// for hard things.
// Pass 1: smooths stairs in paint and ink alike, grading, write back.
layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;
layout(set = 0, binding = 0) uniform sampler2D src;
layout(set = 0, binding = 1) uniform sampler2D depth_tex;
layout(rgba16f, set = 0, binding = 2) uniform restrict writeonly image2D dst;
layout(rgb10_a2, set = 0, binding = 4) uniform restrict writeonly image2D rest;
layout(set = 0, binding = 3) uniform sampler2D dabs;
layout(push_constant, std430) uniform P {
	vec2 size;
	float pass;
	float radius;
	float ink;
	float near;
	float saturation;
	float vignette;
	// camera axes; right and up are scaled by the half field of view
	vec4 right;
	vec4 up;
	vec4 fwd;
	// w of the axes: arcane sight on, seconds, how far it has spread; then the lens in the world
	// and whether signs of light are on screen
	vec4 eye;
} p;

// Glowing veins that wander over everything, as a sum of bent waves.
float veins(vec3 w, float t, float wide) {
	vec2 q = w.xz * 0.085 + w.y * vec2(0.11, 0.13);
	q += 1.3 * sin(q.yx * 0.63 + vec2(t * 0.11, -t * 0.09));
	q += 0.7 * sin(q.yx * 1.71 + vec2(-t * 0.17, 2.0));
	float f = abs(sin(q.x) + sin(q.y * 0.83) * 0.9);
	return 1.0 - smoothstep(0.0, wide, f);
}


float luma(vec3 c) { return dot(c, vec3(0.3, 0.55, 0.15)); }
float inv(ivec2 q) { return max(texelFetch(depth_tex, clamp(q, ivec2(0), ivec2(p.size) - 1), 0).r, 1e-7) / p.near; }
// colours of a QR code arrive two below their value (spell.gdshader)
bool exact(vec3 c) { return p.eye.w > 0.0 && c.r < -0.1; }
vec3 plain(vec3 c) { return p.eye.w > 0.0 ? max(exact(c) ? c + 2.0 : c, 0.0) : c; }
vec3 tap(vec2 uv) { return min(plain(textureLod(src, uv, 0.0).rgb), vec3(8.0)); }
// strokes are pinned to the direction of view, so they stay on the scenery while the camera turns
vec2 pinned(vec2 uv) {
	vec2 n = vec2(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
	vec3 d = normalize(p.fwd.xyz + p.right.xyz * n.x + p.up.xyz * n.y);
	return vec2(atan(d.x, d.z) * 0.95, d.y);
}

// Strength of the ink line at a pixel, 0..1.
float ink_at(ivec2 q, vec2 uv, float kind, float w0, float z) {
	if (p.ink <= 0.0) return 0.0;
	// Ink. Materials say what they are through alpha: 1 = scenery, 0.97 = characters, lower = soft (leaves,
	// grass, clouds, water). Scenery and characters get silhouettes and creases; of the soft things only
	// whole crowns of trees do, faintly. The line is drawn on the near side of a silhouette.
	float hero = step(0.95, kind) * step(kind, 0.985);
	float soft = 1.0 - step(0.95, kind);
	if (z < 5000.0 && kind > 0.7 && !(soft > 0.5 && (z < 22.0 || z > 700.0))) {
		vec4 n = textureLod(dabs, pinned(uv) * 0.9, 0.0);
		vec4 n2 = textureLod(dabs, pinned(uv) * 2.3 + 0.4, 2.0);
		// pressure of the hand: the line swells, thins and lifts off
		float press = clamp(n.a * 1.7 - 0.45 + (n2.a - 0.5) * 0.9, 0.0, 1.0);
		float nearby = 1.0 - smoothstep(20.0, 220.0, z);
		float wid = mix(0.8, mix(mix(1.3, 2.5, nearby), 3.0, hero), press) * p.size.y / 1080.0;
		int o = max(int(wid + 0.5), 1);
		float e = 0.0, front = 0.0, fold = 0.0;
		for (int k = 0; k < 4; k++) {
			ivec2 d = k == 0 ? ivec2(o, 0) : (k == 1 ? ivec2(0, o) : (k == 2 ? ivec2(o, o) : ivec2(o, -o)));
			float a = inv(q + d), b = inv(q - d);
			front = max(front, max(a, b));
			// drop beyond the plane through the other side; thin things that drop on both sides stay clean
			e = max(e, max(w0 - a, w0 - b) - 2.2 * max(min(w0 - a, w0 - b), 0.0) - max(max(a, b) - w0, 0.0));
			// inverse depth is linear across any plane, so what is left over is a fold of the surface
			if (min(a, b) > w0 * 0.93 && max(a, b) < w0 * 1.07) fold = max(fold, 2.0 * w0 - a - b);
		}
		float edge = smoothstep(mix(0.05, 0.03, hero), mix(0.16, 0.07, hero), e / w0);
		if (soft > 0.5) edge = 0.42 * smoothstep(0.10, 0.35, e / w0);
		// something soft hangs in front (leaves, grass): no line between it and what is behind
		if (hero < 0.5) edge *= 1.0 - smoothstep(1.06, 1.18, front / w0);
		// ridges, corners and beams: a lighter touch than the silhouette
		float crease = smoothstep(0.0016, 0.0050, fold / w0 / float(o)) * (1.0 - soft) * mix(0.62, 0.45, hero);
		// beams and corners: full weight only up close
		if (hero < 0.5) crease *= 1.0 - 0.70 * smoothstep(14.0, 90.0, z);
		edge = max(edge, crease);
		edge *= mix(smoothstep(0.02, 0.45, press), 0.35 + 0.65 * press, max(hero, 0.35)) * min(wid, 1.0);
		// lines thin out into the air
		edge *= mix(1.0, 0.45, smoothstep(150.0, 1500.0, z)) * (1.0 - smoothstep(2500.0, 5000.0, z));
		return edge * p.ink;
	}
	return 0.0;
}

float weight(vec3 t) { return dot(t, vec3(0.3, 0.55, 0.15)); }
vec3 soft_tap(vec2 uv) { return textureLod(src, uv, 0.0).rgb; }
vec3 squeeze(vec3 c) { return c / (1.0 + c); }

void main() {
	ivec2 q = ivec2(gl_GlobalInvocationID.xy);
	if (q.x >= int(p.size.x) || q.y >= int(p.size.y)) return;
	vec2 px = 1.0 / p.size;
	vec2 uv = (vec2(q) + 0.5) * px;
	float w0 = inv(q);
	float z = 1.0 / w0;
	if (p.pass < 0.5) {
		float a = textureLod(src, uv, 0.0).a;
		// a wide brush close by, a fine one for the distance: far shapes stay crisp, only their grain is laid flat
		float far = smoothstep(12.0, 110.0, z);
		vec3 raw = tap(uv);
		bool code = exact(texelFetch(src, q, 0).rgb);
		vec2 st = px * max(p.radius * mix(0.5, 0.26, far), 0.5);
		vec4 lt = vec4(0.0), rt = vec4(0.0), lb = vec4(0.0), rb = vec4(0.0);
		// w carries the squared length, so the spread of a window is one subtraction
		if (far > 0.97) {
			// steps of half a pixel: each window comes down to the four pixels of its corner
			vec4 g[9];
			for (int k = 0; k < 9; k++) { vec3 c = squeeze(min(plain(texelFetch(src, clamp(q + ivec2(k % 3 - 1, k / 3 - 1), ivec2(0), ivec2(p.size) - 1), 0).rgb), vec3(8.0))); g[k] = vec4(c, dot(c, c)); }
			vec4 up = g[1] + g[4], down = g[7] + g[4];
			lt = (g[0] + g[3] + up) * 0.25; rt = (g[2] + g[5] + up) * 0.25;
			lb = (g[6] + g[3] + down) * 0.25; rb = (g[8] + g[5] + down) * 0.25;
		} else {
			// four 3x3 windows share 25 taps and the sums along each row
			for (int j = 0; j < 5; j++) {
				vec4 l = vec4(0.0), r = vec4(0.0);
				for (int i = 0; i < 5; i++) {
					vec3 c = squeeze(tap(uv + vec2(i - 2, j - 2) * st));
					vec4 t = vec4(c, dot(c, c));
					if (i < 3) l += t;
					if (i > 1) r += t;
				}
				if (j < 3) { lt += l; rt += r; }
				if (j > 1) { lb += l; rb += r; }
			}
			lt /= 9.0; rt /= 9.0; lb /= 9.0; rb /= 9.0;
		}
		vec4 spread = vec4(lt.w - dot(lt.rgb, lt.rgb), rt.w - dot(rt.rgb, rt.rgb), lb.w - dot(lb.rgb, lb.rgb), rb.w - dot(rb.rgb, rb.rgb));
		float least = min(min(spread.x, spread.y), min(spread.z, spread.w));
		vec3 best = spread.x == least ? lt.rgb : (spread.y == least ? rt.rgb : (spread.z == least ? lb.rgb : rb.rgb));
		vec3 o = best / max(1.0 - best, 0.02);
		// lamps, stars and fireflies are a few pixels wide: the filter would erase them as noise
		o = mix(o, raw, smoothstep(1.30, 1.65, max(raw.r, raw.b)) * step(luma(o), luma(raw)));
		// Arcane sight: matter dims to a blue shade of itself, wizards and flames keep their colour.
		float sight = 0.0, spirit = 0.0;
		vec3 aura = vec3(0.0);
		if (p.right.w > 0.0) {
			vec3 ray = p.fwd.xyz + p.right.xyz * (uv.x * 2.0 - 1.0) + p.up.xyz * (1.0 - uv.y * 2.0);
			float way = min(z, 1e6) * length(ray);
			float edge = way * 0.10 + 1.5;
			sight = smoothstep(-edge, 0.0, p.fwd.w - way);
			spirit = smoothstep(1.35, 1.65, max(raw.r, raw.b));
			float l = luma(o);
			vec3 shade = mix(vec3(0.006, 0.010, 0.040), vec3(0.035, 0.125, 0.235), smoothstep(0.0, 0.32, l));
			shade = mix(shade, vec3(0.20, 0.42, 0.56), smoothstep(0.32, 1.1, l));
			if (z > 20000.0) shade *= vec3(0.55, 0.50, 0.75);
			bool hero = a > 0.95 && a < 0.985;
			if (hero) shade = o * mix(3.2, 1.0, smoothstep(0.0, 0.16, l)) + vec3(0.012, 0.045, 0.085);
			else if (way < 700.0) {
				vec3 wp = p.eye.xyz + ray * z;
				float v = veins(wp, p.up.w, 0.07 + way * 0.0016);
				float beat = 0.55 + 0.45 * sin(p.up.w * 1.6 - length(wp.xz - p.eye.xz) * 0.16);
				aura = vec3(0.05, 0.42, 0.62) * v * beat * (1.0 - smoothstep(120.0, 700.0, way)) * (a > 0.985 ? 1.0 : 0.45);
			}
			// the front of the wave as it runs over the land
			float ring = exp(-abs(way - p.fwd.w) / edge * 3.0);
			o = mix(o, shade + aura, sight * (1.0 - spirit)) + vec3(0.18, 0.75, 1.0) * ring * step(p.fwd.w, 40000.0);
		}
		// the line is the object's own colour, deeper and richer
		vec3 dark = o * o / (luma(o) + 0.06) * 0.26 + o * 0.05;
		// never plain black: on dark timber the line stays a warm brown (the hero keeps his)
		if (!(a > 0.95 && a < 0.985)) dark = max(dark, o * 0.42 + vec3(0.010, 0.006, 0.005) * (1.0 - smoothstep(0.0, 0.10, luma(o))));
		// with the sight open, lines are light instead of shadow
		if (sight > 0.0) dark = mix(dark, a > 0.95 && a < 0.985 ? vec3(0.35, 0.85, 1.05) : vec3(0.10, 0.50, 0.70), sight);
		o = mix(o, dark, min(ink_at(q, uv, a, w0, z) * 1.3, 1.0) * (1.0 - p.eye.w * smoothstep(1.35, 1.65, max(raw.r, raw.b))));
		// squares of a QR code: any softening would make it unreadable
		if (code) o = raw;
		if (p.ink < 0.0) o = a > 0.985 ? vec3(1, 0, 0) : (a > 0.95 ? vec3(0, 0, 1) : vec3(0, 1, 0)); // debug: kinds
		imageStore(rest, q, vec4(sqrt(squeeze(max(o, 0.0))), a > 0.9 ? 1.0 : 0.0));
		return;
	}
	// Stairs run along edges: four taps between pixels tell their direction, a few more smooth along it.
	// Lines are already in the picture, so nothing further has to smooth them.
	vec4 was = texelFetch(src, q, 0);
	vec3 m = was.rgb;
	vec3 t0 = soft_tap(uv + vec2(-0.5, -0.5) * px), t1 = soft_tap(uv + vec2(0.5, -0.5) * px), t2 = soft_tap(uv + vec2(-0.5, 0.5) * px), t3 = soft_tap(uv + vec2(0.5, 0.5) * px);
	float wm = weight(m), a0 = weight(t0), a1 = weight(t1), a2 = weight(t2), a3 = weight(t3);
	float lo = min(wm, min(min(a0, a1), min(a2, a3))), hi = max(wm, max(max(a0, a1), max(a2, a3)));
	vec3 bl = (t0 + t1 + t2 + t3) * 0.25;
	if (hi - lo > max(0.025, hi * 0.10)) {
		vec2 d = vec2(a2 + a3 - a0 - a1, a0 + a2 - a1 - a3);
		d = clamp(d / (min(abs(d.x), abs(d.y)) + max((a0 + a1 + a2 + a3) * 0.03125, 0.0078)), -8.0, 8.0) * px;
		vec3 s0 = 0.5 * (soft_tap(uv - d / 6.0) + soft_tap(uv + d / 6.0));
		vec3 s1 = s0 * 0.5 + 0.25 * (soft_tap(uv - d * 0.5) + soft_tap(uv + d * 0.5));
		float w1 = weight(s1);
		m = w1 < lo || w1 > hi ? s0 : s1;
	}
	vec3 c = clamp(m + (m - bl) * (was.a > 0.5 ? 0.75 : 0.45), 0.0, 0.95);
	c *= c;
	c /= 1.0 - c;
	float l = luma(c);
	c = max(mix(vec3(l), c, p.saturation), 0.0);
	vec2 v = uv - 0.5;
	c *= 1.0 - p.vignette * dot(v, v);
	imageStore(dst, q, vec4(c, 1.0));
}
