#[compute]
#version 450
// Pass 0: brush pass, an edge-preserving filter whose stroke grows with distance.
// Pass 1: sparse coloured contour, grading, write back.
layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;
layout(set = 0, binding = 0) uniform sampler2D src;
layout(set = 0, binding = 1) uniform sampler2D depth_tex;
layout(rgba16f, set = 0, binding = 2) uniform restrict writeonly image2D dst;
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
} p;

float luma(vec3 c) { return dot(c, vec3(0.3, 0.55, 0.15)); }
float inv(ivec2 q) { return max(texelFetch(depth_tex, clamp(q, ivec2(0), ivec2(p.size) - 1), 0).r, 1e-7) / p.near; }
vec3 tap(vec2 uv) { return min(textureLod(src, uv, 0.0).rgb, vec3(8.0)); }
// strokes are pinned to the direction of view, so they stay on the scenery while the camera turns
vec2 pinned(vec2 uv) {
	vec2 n = vec2(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
	vec3 d = normalize(p.fwd.xyz + p.right.xyz * n.x + p.up.xyz * n.y);
	return vec2(atan(d.x, d.z) * 0.95, d.y);
}

void main() {
	ivec2 q = ivec2(gl_GlobalInvocationID.xy);
	if (q.x >= int(p.size.x) || q.y >= int(p.size.y)) return;
	vec2 px = 1.0 / p.size;
	vec2 uv = (vec2(q) + 0.5) * px;
	float w0 = inv(q);
	float z = 1.0 / w0;
	if (p.pass < 0.5) {
		float a = textureLod(src, uv, 0.0).a;
		float far = smoothstep(25.0, 260.0, z);
		// far shapes are laid down as dabs: whole patches of colour shift together and break the edge
		vec2 c0 = uv;
		if (far > 0.0) c0 += (textureLod(dabs, pinned(uv) * 3.4, 1.0).rg - 0.5) * px * p.radius * 2.6 * far;
		vec3 best = vec3(0.0);
		float bv = 1e9;
		vec2 st = px * p.radius * mix(0.5, 0.85, far) * (z > 3000.0 ? 1.35 : 1.0);
		for (int s = 0; s < 4; s++) {
			vec2 dir = vec2((s & 1) == 0 ? -1.0 : 1.0, (s & 2) == 0 ? -1.0 : 1.0);
			vec3 m = vec3(0.0);
			vec3 sq = vec3(0.0);
			for (int j = 0; j < 3; j++) for (int i = 0; i < 3; i++) {
				vec3 c = tap(c0 + dir * vec2(i, j) * st);
				vec3 t = c / (1.0 + c);
				m += t;
				sq += t * t;
			}
			m /= 9.0;
			vec3 va = abs(sq / 9.0 - m * m);
			float v = va.r + va.g + va.b;
			if (v < bv) { bv = v; best = m; }
		}
		vec3 o = best / max(1.0 - best, 0.02);
		// lamps, stars and fireflies are a few pixels wide: the filter would erase them as noise
		vec3 raw = tap(uv);
		o = mix(o, raw, smoothstep(1.30, 1.65, max(raw.r, raw.b)) * step(luma(o), luma(raw)));
		imageStore(dst, q, vec4(o, a));
		return;
	}
	vec3 c = tap(uv);
	// Contour. Materials opt in through alpha: 1 = scenery, 0.97 = characters, anything lower (leaves,
	// grass, clouds, water) is soft and never gets a line. It is drawn on the near side of a silhouette only.
	float kind = textureLod(src, uv, 0.0).a;
	float hero = step(0.95, kind) * step(kind, 0.985);
	float reach = max(hero, 1.0 - smoothstep(30.0, 170.0, z));
	if (kind > 0.95 && reach > 0.0) {
		vec4 n = textureLod(dabs, pinned(uv) * 0.9, 0.0);
		vec4 n2 = textureLod(dabs, pinned(uv) * 2.3 + 0.4, 2.0);
		// pressure of the hand: the line swells, thins and lifts off
		float press = clamp(n.a * 1.7 - 0.45 + (n2.a - 0.5) * 0.9, 0.0, 1.0);
		float wid = mix(0.8, mix(2.4, 3.0, hero), press) * p.size.y / 1080.0;
		int o = max(int(wid + 0.5), 1);
		float e = 0.0, front = 0.0;
		for (int k = 0; k < 4; k++) {
			ivec2 d = k == 0 ? ivec2(o, 0) : (k == 1 ? ivec2(0, o) : (k == 2 ? ivec2(o, o) : ivec2(o, -o)));
			float a = inv(q + d), b = inv(q - d);
			front = max(front, max(a, b));
			// drop beyond the plane through the other side; thin things that drop on both sides stay clean
			e = max(e, max(w0 - a, w0 - b) - 2.2 * max(min(w0 - a, w0 - b), 0.0) - max(max(a, b) - w0, 0.0));
		}
		float edge = smoothstep(mix(0.10, 0.03, hero), mix(0.24, 0.07, hero), e / w0);
		// something soft hangs in front (leaves, grass): no line between it and what is behind
		if (hero < 0.5) edge *= 1.0 - smoothstep(1.06, 1.18, front / w0);
		edge *= mix(smoothstep(0.10, 0.45, press), 0.35 + 0.65 * press, hero) * min(wid, 1.0) * reach;
		// the line is the object's own colour, deeper and richer
		vec3 dark = c * c / (luma(c) + 0.06) * 0.30 + c * 0.05;
		c = mix(c, dark, edge * p.ink);
	}
	vec3 bl = (tap(uv + vec2(px.x, 0)) + tap(uv - vec2(px.x, 0)) + tap(uv + vec2(0, px.y)) + tap(uv - vec2(0, px.y))) * 0.25;
	c = max(c + (c - bl) * (kind > 0.9 ? 0.35 : 0.0), 0.0);
	float l = luma(c);
	c = max(mix(vec3(l), c, p.saturation), 0.0);
	vec2 v = uv - 0.5;
	c *= 1.0 - p.vignette * dot(v, v);
	if (p.ink < 0.0) c = kind > 0.985 ? vec3(1, 0, 0) : (kind > 0.95 ? vec3(0, 0, 1) : vec3(0, 1, 0)); // debug: kinds
	imageStore(dst, q, vec4(c, 1.0));
}
