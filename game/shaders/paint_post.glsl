#[compute]
#version 450
// Pass 0: edge-preserving paint filter (4-sector Kuwahara). Pass 1: ink lines, grading, write back.
layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;
layout(set = 0, binding = 0) uniform sampler2D src;
layout(set = 0, binding = 1) uniform sampler2D depth_tex;
layout(rgba16f, set = 0, binding = 2) uniform restrict writeonly image2D dst;
layout(push_constant, std430) uniform P {
	vec2 size;
	float pass;
	float radius;
	float ink;
	float near;
	float saturation;
	float vignette;
	float ink_far;
	float pad0;
	float pad1;
	float pad2;
} p;

float luma(vec3 c) { return dot(c, vec3(0.3, 0.55, 0.15)); }
float lin(ivec2 q) {
	float d = texelFetch(depth_tex, clamp(q, ivec2(0), ivec2(p.size) - 1), 0).r;
	return p.near / max(d, 1e-7);
}
vec3 tap(vec2 uv) { return min(textureLod(src, uv, 0.0).rgb, vec3(8.0)); }

void main() {
	ivec2 q = ivec2(gl_GlobalInvocationID.xy);
	if (q.x >= int(p.size.x) || q.y >= int(p.size.y)) return;
	vec2 px = 1.0 / p.size;
	vec2 uv = (vec2(q) + 0.5) * px;
	if (p.pass < 0.5) {
		vec3 best = vec3(0.0);
		float bv = 1e9;
		vec2 st = px * p.radius * 0.5;
		// bilinear taps halfway between texels: 9 taps cover each 5x5 sector
		for (int s = 0; s < 4; s++) {
			vec2 dir = vec2((s & 1) == 0 ? -1.0 : 1.0, (s & 2) == 0 ? -1.0 : 1.0);
			vec3 m = vec3(0.0);
			vec3 sq = vec3(0.0);
			for (int j = 0; j < 3; j++) for (int i = 0; i < 3; i++) {
				vec3 c = tap(uv + dir * vec2(i, j) * st);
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
		imageStore(dst, q, vec4(o, textureLod(src, uv, 0.0).a));
		return;
	}
	vec3 c = tap(uv);
	// ink: second derivative of 1/depth is zero on planes, so only silhouettes and creases draw
	float z = lin(q);
	float w0 = 1.0 / z;
	int o = 1;
	float lx = 1.0 / lin(q + ivec2(-o, 0)) + 1.0 / lin(q + ivec2(o, 0)) - 2.0 * w0;
	float ly = 1.0 / lin(q + ivec2(0, -o)) + 1.0 / lin(q + ivec2(0, o)) - 2.0 * w0;
	// thin things (grass, needles) jump on both sides at once: keep one-sided steps only
	float l0 = abs(1.0 / lin(q + ivec2(-o, 0)) - w0), l1 = abs(1.0 / lin(q + ivec2(o, 0)) - w0);
	float l2 = abs(1.0 / lin(q + ivec2(0, -o)) - w0), l3 = abs(1.0 / lin(q + ivec2(0, o)) - w0);
	float e = max(max(l0, l1) - 2.5 * min(l0, l1), 0.0) + max(max(l2, l3) - 2.5 * min(l2, l3), 0.0);
	e = min(e, abs(lx) + abs(ly));
	float edge = smoothstep(0.06, 0.18, e / w0);
	// clutter test: when a wider ring is also full of steps this is foliage, not an outline
	float ring = 0.0;
	for (int k = 0; k < 8; k++) {
		int m = k < 4 ? 4 : 9;
		int j = k & 3;
		ivec2 d = ivec2(j == 0 ? m : (j == 1 ? -m : 0), j == 2 ? m : (j == 3 ? -m : 0));
		float a = 1.0 / lin(q + d), b = 1.0 / lin(q + d + ivec2(2, 1));
		ring += step(0.022, abs(a - b) / w0);
	}
	edge *= 1.0 - smoothstep(1.5, 4.0, ring);
	edge *= 1.0 - smoothstep(p.ink_far * 0.2, p.ink_far, z);
	float kind = textureLod(src, uv, 0.0).a;
	edge *= kind < 0.7 ? 0.0 : (kind < 0.9 ? 0.45 : 1.0);
	c = mix(c, c * vec3(0.16, 0.17, 0.24), edge * p.ink);
	// unsharp keeps dabs crisp after the paint filter
	vec3 bl = (tap(uv + vec2(px.x, 0)) + tap(uv - vec2(px.x, 0)) + tap(uv + vec2(0, px.y)) + tap(uv - vec2(0, px.y))) * 0.25;
	c = max(c + (c - bl) * 0.55, 0.0);
	float l = luma(c);
	c = max(mix(vec3(l), c, p.saturation), 0.0);
	vec2 v = uv - 0.5;
	c *= 1.0 - p.vignette * dot(v, v);
	imageStore(dst, q, vec4(c, 1.0));
}
