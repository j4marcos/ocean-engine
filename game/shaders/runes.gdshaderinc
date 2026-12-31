// What all magic circles are drawn with: lines, arcs, stars and bands of signs (rust/src/aura.rs).
uniform sampler2D atlas : filter_linear_mipmap, repeat_disable;
uniform int signs[256];
// where each writing begins and how long it is: verse, trigrams and elements, stars, what is told about someone
uniform vec2 span[4];
uniform int live_len = 1;
// 0..1: how much of the circle has been drawn
uniform float open = 0.0;
uniform float time = 0.0;
const vec3 LIGHT_BLUE = vec3(0.50, 1.55, 2.30);
const vec3 SHADE = vec3(0.012, 0.026, 0.070);

vec2 turn(vec2 p, float a) { return vec2(p.x * cos(a) - p.y * sin(a), p.x * sin(a) + p.y * cos(a)); }
// clockwise from the top
float angle(vec2 p) { return atan(p.x, p.y); }
float stage(float a, float b) { return clamp((open - a) / (b - a), 0.0, 1.0); }
float hash(float n) { return fract(sin(n * 127.1) * 43758.5453); }
// a line never gets thinner than the brush can keep; it pales instead
float line(float d, float w, float px) { float k = max(w, px * 0.75); return (1.0 - smoothstep(k - px * 0.5, k + px * 0.5, abs(d))) * min(1.0, w / px * 1.8 + 0.25); }
float seg(vec2 p, vec2 a, vec2 b, float w, float px) { vec2 q = p - a, d = b - a; return line(length(q - d * clamp(dot(q, d) / dot(d, d), 0.0, 1.0)), w, px); }
// piece of a circle between two angles, in degrees; a must be 0..TAU or folded
float arc(float a, float r, float radius, float w, float from, float to, float px) {
	float side = max(radians(from) - a, a - radians(to)) * radius;
	return line(r - radius, w, px) * (1.0 - smoothstep(-px, px, side));
}
// short stroke along the radius at an angle in degrees
float bar(float a, float r, float at, float r0, float r1, float w, float px) { return r > r0 && r < r1 ? line((a - radians(at)) * r, w, px) : 0.0; }
// a circle that draws itself
float sweep(float a, float k) { return step(fract(a / TAU + 0.5), k * 1.001); }
float glyph(int id, vec2 f, float px) {
	if (id < 0 || f.x < 0.0 || f.x > 1.0 || f.y < 0.0 || f.y > 1.0) return 0.0;
	vec2 grid = vec2(textureSize(atlas, 0)) / 72.0;
	vec2 uv = (vec2(float(id % 16), float(id / 16)) + clamp(vec2(f.x, 1.0 - f.y), 0.01, 0.99)) / grid;
	// the brush filter would eat thin strokes: ink them heavier
	return smoothstep(0.16, 0.56, textureGrad(atlas, uv, vec2(px, 0.0) / grid, vec2(0.0, px) / grid).r);
}
int any_sign(float k) { return int(hash(k + floor(time * 13.0) * 7.3) * 118.0); }
// A band of n signs, tops outward. They come one by one, first as noise, then as what they are.
float band(float a, float r, float mid, float h, float n, int text, float k, float px) {
	float v = (r - mid) / h + 0.5;
	if (v < 0.0 || v > 1.0 || k <= 0.0) return 0.0;
	float u = fract(a / TAU) * n, id = floor(u), late = id / n * 0.7;
	if (k < late) return 0.0;
	int len = text == 3 ? max(live_len, 1) : int(span[text].y);
	int s = k < late + 0.3 ? any_sign(id) : signs[int(span[text].x) + int(id) % len];
	return glyph(s, vec2(fract(u), v), px / h);
}
// chords that join every k-th of n points on a circle, drawn one after the other
float star(vec2 p, float radius, int n, float k, float w, float grow, float px) {
	float o = 0.0;
	for (int i = 0; i < n; i++) {
		float g = clamp(grow * float(n) - float(i), 0.0, 1.0);
		if (g <= 0.0) break;
		float a = mod(float(i) * k, float(n)) * TAU / float(n) + (int(k) > 1 && n % int(k) == 0 ? floor(float(i) * k / float(n)) * TAU / float(n) : 0.0), b = a + k * TAU / float(n);
		vec2 s = vec2(sin(a), cos(a)) * radius, e = vec2(sin(b), cos(b)) * radius;
		o = max(o, seg(p, s, mix(s, e, g), w, px));
	}
	return o;
}
