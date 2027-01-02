// Shared paint model: every material breaks its light edge with brush tones.
global uniform vec3 g_sun_dir;
global uniform vec3 g_sun_col;
global uniform vec3 g_shade_col;
global uniform vec3 g_zenith;
global uniform vec3 g_mid;
global uniform vec3 g_horizon;
global uniform vec3 g_fog_near;
global uniform vec3 g_fog_far;
global uniform vec3 g_cloud_lit;
global uniform vec3 g_cloud_mid;
global uniform vec3 g_cloud_dark;
global uniform vec3 g_water_deep;
global uniform vec3 g_water_shallow;
global uniform vec3 g_hero;
// circle on the ground: x, z, height, strength
global uniform vec4 g_seal;
global uniform vec3 g_eye;
global uniform vec3 g_air_near;
global uniform vec3 g_air_far;
// strength, distance scale, indoors 0..1, spare
global uniform vec4 g_air;
// what the wizard stirs: rg = push, b = water height. g_wake_o = centre xz, side in metres
global uniform vec4 g_wake_o;
global uniform sampler2D g_wake : repeat_disable, filter_linear;
global uniform float g_night;
global uniform float g_fog;
global uniform float g_time;
// 1: nothing throws shadows (set_lean in engine.rs)
global uniform float g_plain;
// Compiled in by engine.rs, never here. PHONE: the phone build. FAR: the twin of a material for whatever is beyond the
// reach of shadows and lamps there; it shades itself by sunlit() and spares every pixel the engine's machinery of lights.
#ifdef PHONE
global uniform sampler2D g_brush : repeat_enable, filter_linear_mipmap;
global uniform sampler2D g_dabs : repeat_enable, filter_linear_mipmap;
#else
global uniform sampler2D g_brush : repeat_enable, filter_linear_mipmap_anisotropic;
global uniform sampler2D g_dabs : repeat_enable, filter_linear_mipmap_anisotropic;
#endif
global uniform sampler2D g_noise : repeat_enable, filter_linear_mipmap;
global uniform sampler2D g_height : repeat_disable, filter_linear;
global uniform sampler2D g_normal : repeat_disable, filter_linear_mipmap;
global uniform sampler2D g_splat : repeat_disable, filter_linear_mipmap;
global uniform sampler2D g_ceiling : repeat_disable, filter_linear;

const float WORLD = 12288.0;
// metres over which the ground of a phone turns into its map (terrain.gdshaderinc), see GROUND_R in engine.rs
const vec2 FROM_AFAR = vec2(34.0, 84.0);

// the two curves of the OpenGL renderer, as it has them
vec3 lin(vec3 c) { return c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878); }
vec3 enc(vec3 c) { return max(1.055 * pow(c, vec3(0.416666667)) - 0.055, 0.0); }

vec2 world_uv(vec2 xz) { return xz / WORLD + 0.5; }
float h1(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
vec2 h2(vec2 p) { return fract(sin(vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)))) * 43758.5453); }

// Terrain shadow (altitude ceiling) and drifting cloud shadow, 0..1 visible sun.
float hill_vis(vec3 wp) { return smoothstep(-5.0, 9.0, wp.y - textureLod(g_ceiling, world_uv(wp.xz), 0.0).r); }
float cloud_vis(vec3 wp) {
	vec2 q = wp.xz + g_sun_dir.xz / max(g_sun_dir.y, 0.2) * (900.0 - wp.y) + vec2(g_time * 9.0, g_time * 3.0);
	float cl = textureLod(g_noise, q / 5200.0, 1.0).r + 0.12 * textureLod(g_noise, q / 900.0, 1.0).g;
	// broad patches: a painted valley is part shade, part sunlit clearing
	return 1.0 - 0.85 * smoothstep(0.605, 0.64, cl);
}
float sun_vis(vec3 wp) { return hill_vis(wp) * cloud_vis(wp); }

float old_forest(vec2 p) { return 1.0 - smoothstep(420.0, 640.0, distance(p, vec2(-900.0, -1900.0))); }

// Night drains warm hues toward blue, as in the lagoon painting. Emerald light turns red roofs to pale sand.
vec3 dusk(vec3 a) {
	float em = smoothstep(0.48, 0.62, g_zenith.g / max(g_zenith.b, 0.01)) * (1.0 - g_night);
	a = mix(a, dot(a, vec3(0.42, 0.50, 0.08)) * vec3(1.16, 1.06, 0.74), em * 0.72 * smoothstep(0.0, 0.16, a.r - a.g));
	return mix(a, dot(a, vec3(0.3, 0.55, 0.15)) * vec3(0.55, 0.92, 1.35), g_night * 0.62);
}

vec3 toon(float ndl, float tone, float vis) {
	float k = ndl * 0.5 + 0.5 + (tone - 0.5) * 0.34;
	float lit = smoothstep(0.50, 0.59, k) * vis;
	float hi = smoothstep(0.79, 0.90, k) * vis;
	float deep = 1.0 - 0.3 * (1.0 - smoothstep(0.24, 0.34, k));
	return mix(g_shade_col * deep, g_sun_col, lit) + g_sun_col * hi * 0.22;
}

// Phones settle light and paint in the corners of a shape. What is left for a pixel: how far the sun gets on it, k and tone
// as in toon(). x: of the shade, y: of the sun
mediump vec2 shares(mediump float k, mediump float tone) {
	k += (tone - 0.5) * 0.34;
	return vec2(1.0 - 0.3 * (1.0 - smoothstep(0.24, 0.34, k)), smoothstep(0.50, 0.59, k) + 0.22 * smoothstep(0.79, 0.90, k));
}

// light() of the sun alone, for materials that are unshaded
vec3 sunlit(vec3 n, float tone, float vis) { return toon(dot(n, g_sun_dir), tone, vis); }

// Air of the place the camera is in (forest, crystal bowl, lagoon), blended on the CPU once per frame.
vec4 zone(vec3 wp, vec3 cam, float l) {
	float oldf = old_forest(cam.xz), day = 1.0 - g_night;
	float s = g_air.x * (1.0 - exp(-(l / g_air.y) * sqrt(l / g_air.y))) * (1.0 - 0.7 * smoothstep(60.0, 330.0, wp.y - cam.y));
	// a common wood lends part of its haze to the open country behind it: a veil, not a wall
	s *= 1.0 - 0.50 * g_air.w * (1.0 - oldf) * smoothstep(120.0, 420.0, l);
	vec3 c = mix(g_air_near, g_air_far, smoothstep(30.0, 300.0, l));
	// low sun warms the haze between the trees
	c *= mix(vec3(1.0), vec3(1.25, 0.72, 0.62), g_air.w * day * (1.0 - oldf) * smoothstep(0.8, 1.15, g_sun_col.r - g_sun_col.b));
	return vec4(c, s);
}

// Two-stage aerial perspective: saturated blue first, then pale horizon.
vec4 air(vec3 wp, vec3 cam) {
	vec3 d = wp - cam;
	float l = length(d);
	float low = exp(-max(min(wp.y, cam.y), 0.0) / 900.0);
	float x = l * g_fog * mix(0.55, 1.0, low);
	float f = 1.0 - exp(-x * sqrt(sqrt(x)));
	vec3 c = mix(g_fog_near, g_fog_far, smoothstep(1800.0, 9500.0, l));
	float s = max(dot(d / max(l, 0.01), g_sun_dir), 0.0);
	s *= s; s *= s;
	c = mix(c, g_sun_col, 0.35 * s * s * (1.0 - g_night) * smoothstep(400.0, 5000.0, l));
	vec4 z = zone(wp, cam, l);
	float a = min(f, 0.97);
#ifdef PHONE
	// this renderer lays haze on more thickly than the PC does
	a *= 0.38 + 0.62 * a;
	z.a *= 0.32 + 0.68 * z.a;
#endif
	float o = a + z.a - a * z.a;
	return vec4(mix(c, z.rgb, z.a / max(o, 1e-4)), o);
}

// Brush sample whose stroke size grows with distance, so strokes stay visible on screen. Every size lies in a place of
// its own (0.37 per step): the larger strokes of one step are the smaller ones of the next, with no seam between.
vec4 brush_lod(sampler2D t, vec2 uv, float dist, float tile) {
	float l = log2(max(dist, 24.0) / 24.0);
#ifdef PHONE
	// The change of size follows the lie of the land, not a circle round the traveller: here it comes early, there late,
	// and so gradually that no front of it is seen on the move.
	vec2 w = uv * 0.043 + 1.3 * sin(uv.yx * 0.017);
	l = max(l + 0.55 * sin(w.x) * sin(w.y) * min(l, 1.0), 0.0);
	float b = floor(l), s = tile * exp2(b), k = smoothstep(0.24, 0.76, l - b);
	vec2 dx = dFdx(uv) / s, dy = dFdy(uv) / s;
	float lod = 0.5 * log2(max(max(dot(dx, dx), dot(dy, dy)) * float(textureSize(t, 0).x * textureSize(t, 0).x), 1e-8)) - 0.5;
	vec4 c = k < 1.0 ? textureLod(t, uv / s + 0.37 * b, lod) : vec4(0.0);
	return k > 0.0 ? mix(c, textureLod(t, uv / (s * 2.0) + 0.37 * (b + 1.0), lod - 1.0), k) : c;
#else
	float b = floor(l);
	float s = tile * exp2(b);
	vec2 dx = dFdx(uv), dy = dFdy(uv);
	return mix(textureGrad(t, uv / s + 0.37 * b, dx / s, dy / s), textureGrad(t, uv / (s * 2.0) + 0.37 * (b + 1.0), dx / (s * 2.0), dy / (s * 2.0)), smoothstep(0.25, 0.75, l - b));
#endif
}

// Clears foliage and bark between camera and wizard. 0 = cut away.
float see_through(vec3 wp, vec3 cam) {
	vec3 a = g_hero - cam;
	float t = clamp(dot(wp - cam, a) / max(dot(a, a), 0.01), 0.0, 1.0);
	float d = distance(wp, cam + a * min(t, 0.93));
	// a tunnel of sight, wider near the lens; boughs right above the hat stay
	float w = mix(3.2, 1.5, t);
	return smoothstep(w * 0.75, w * 1.35, d);
}

vec3 sky_grad(vec3 d) {
	float y = max(d.y, 0.0);
	vec3 c = mix(g_horizon, g_mid, smoothstep(0.0, 0.26, y));
	float s = max(dot(d, g_sun_dir), 0.0);
	float low = 1.0 - smoothstep(0.16, 0.42, g_sun_dir.y);
	// with the sun down low, blue already waits above the glow
	c = mix(c, g_zenith, smoothstep(0.18, mix(0.85, 0.62, low), y));
#ifdef PHONE
	// the same powers by plain multiplication
	float s2 = s * s, s4 = s2 * s2, s5 = s4 * s, s7 = s5 * s2, s60 = s4 * s4;
	s60 *= s60; s60 *= s60; s60 *= s60 / max(s4, 1e-3);
#else
	float s5 = pow(s, 5.0), s7 = pow(s, 7.0), s60 = pow(s, 60.0);
#endif
	c = mix(c, g_sun_col * vec3(0.85, 1.05, 0.75), low * s5 * 0.75 * (1.0 - smoothstep(0.0, 0.42, y)) * (1.0 - g_night));
	c += g_sun_col * (0.22 * s7 + 0.35 * s60) * (1.0 - g_night);
	return c;
}

// Push of the wizard at a world point; w = height weight, 1 at his feet.
vec3 stir(vec3 wp) {
	vec2 q = (wp.xz - g_wake_o.xy) / g_wake_o.z + 0.5;
	if (any(lessThan(q, vec2(0.02))) || any(greaterThan(q, vec2(0.98)))) return vec3(0.0);
	return textureLod(g_wake, q, 0.0).rgb;
}

// Screen-door cross-fade between two versions of one object. 1 = visible.
bool faded(vec2 frag, float k) { return k < 0.999 && fract(52.9829189 * fract(dot(floor(frag), vec2(0.06711056, 0.00583715)))) >= k; }
// Small screens show such dots. There the new version is painted over the old one dab by dab, and the dabs keep to the
// thing itself, whatever the camera does.
#ifdef SOLID
// flat colours ask for broad washes: a few soft-edged pools that run together, no crumbs
bool unpainted(vec3 p, float k) { return k < 0.999 && clamp((textureLod(g_noise, (p.xz + p.y * vec2(0.83, 0.56)) / 38.0, 1.5).r - 0.5) * 1.9 + 0.5, 0.0, 0.998) >= k; }
#else
bool unpainted(vec3 p, float k) { return k < 0.999 && clamp(textureLod(g_dabs, (p.xz + p.y * vec2(0.83, 0.56)) / 11.0, 1.0).r * 1.3 - 0.15, 0.0, 0.998) >= k; }
#endif

// Each thing changes at a distance of its own, so that no front of changes runs over the land ahead of the traveller.
// Both versions ask this, with the same origin.
float own_way(vec2 o) { return 1.0 + 0.15 * h1(floor(o) + 3.0); }

// Same, but the edge breaks up like dry brush instead of dots: for things seen up close.
bool brushed_out(vec2 frag, float k) { return k < 0.999 && clamp(texture(g_dabs, frag / 640.0).r * 1.3 - 0.15, 0.0, 0.998) >= k; }

// Distance to the nearest street centre line of a ring town. Mirrors town.rs.
float road(vec2 p, vec2 c, float r0, float pitch, float n) {
	vec2 q = p - c;
	float r = length(q), a = atan(q.y, q.x);
	float rw = r + 9.0 * sin(3.0 * a + 1.0) + 5.0 * sin(5.0 * a + 2.0);
	float ring = abs(mod(rw - r0 + pitch * 0.5, pitch) - pitch * 0.5);
	if (rw < r0) ring = 0.0;
	float m = rw > 260.0 ? n * 2.0 : n;
	float w = (a + 0.10 * sin(r / 60.0)) * m / 6.2831853;
	return min(ring, abs(fract(w + 0.5) - 0.5) * 6.2831853 / m * r);
}
const vec2 CITY_C = vec2(-2540.0, 900.0);
const vec2 VILL_C = vec2(620.0, 520.0);
// 1 on a street or square, soft edge
float avenue(vec2 p) {
	vec2 a = vec2(-2035.26, 1150.99), b = vec2(-2454.31, 942.61);
	return distance(p, a + (b - a) * clamp(dot(p - a, b - a) / dot(b - a, b - a), 0.0, 1.0));
}
float paved(vec2 p, float y) {
	if (distance(p, CITY_C) < 660.0 && y > 104.0) return max(max((1.0 - smoothstep(2.9, 3.6, road(p, CITY_C, 128.0, 36.0, 9.0))) * smoothstep(0.35, 0.55, textureLod(g_splat, world_uv(p), 0.0).b), 1.0 - smoothstep(4.6, 5.4, avenue(p))), 1.0 - smoothstep(22.0, 23.0, distance(p, vec2(-2236.0, 1051.0))));
	if (distance(p, VILL_C) < 235.0) return 1.0 - smoothstep(2.4, 3.4, road(p, VILL_C, 26.0, 34.0, 5.0));
	return 0.0;
}

// ---- the painted ground, shared by the terrain and by every blade that grows on it, so they always match
vec4 brush_v(sampler2D t, vec2 uv, float dist, float tile) {
	float l = log2(max(dist, 24.0) / 24.0), b = floor(l), s = tile * exp2(b);
	return mix(textureLod(t, uv / s + 0.37 * b, 2.0), textureLod(t, uv / (s * 2.0) + 0.37 * (b + 1.0), 2.0), smoothstep(0.25, 0.75, l - b));
}
vec3 fields(vec2 p, vec4 b, out float hedge) {
	p += (textureLod(g_noise, p / 900.0, 0.0).ra - 0.5) * 110.0;
	vec2 q = p / vec2(120.0, 78.0);
	vec2 c = floor(q);
	float d1 = 9.0, d2 = 9.0, id = 0.0;
	for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
		vec2 k = c + vec2(float(i), float(j));
		vec2 o = k + 0.15 + 0.7 * h2(k) - q;
		float d = max(abs(o.x), abs(o.y)) * 0.6 + 0.4 * length(o);
		if (d < d1) { d2 = d1; d1 = d; id = h1(k + 3.0); } else if (d < d2) d2 = d;
	}
	hedge = 1.0 - smoothstep(0.025, 0.05, d2 - d1 + (b.r - 0.5) * 0.05);
	vec3 a = vec3(0.24, 0.42, 0.075);
	if (id > 0.35) a = vec3(0.36, 0.50, 0.11);
	if (id > 0.62) a = vec3(0.50, 0.54, 0.17);
	if (id > 0.82) a = vec3(0.16, 0.34, 0.09);
	return a;
}
vec3 turf(vec2 p, vec4 sp, vec4 b, vec4 d, float macro, float meso) {
	// three greens laid wet in wet: olive shade, fresh green, warm light
	float k = meso * 0.62 + b.r * 0.22 + d.g * 0.16;
	vec3 g = mix(vec3(0.135, 0.30, 0.060), vec3(0.27, 0.45, 0.075), smoothstep(0.34, 0.50, k));
	g = mix(g, vec3(0.35, 0.51, 0.115), smoothstep(0.54, 0.72, k));
	vec3 dry = mix(vec3(0.50, 0.38, 0.11), vec3(0.60, 0.53, 0.19), b.g);
	g = mix(g, dry, smoothstep(0.60, 0.80, sp.a * 0.8 + (b.g - 0.5) * 0.3 + (macro - 0.5) * 0.7) * 0.70);
	if (sp.g > 0.05) {
		float hedge;
		vec3 f = fields(p, d, hedge) * (0.88 + 0.22 * b.r);
		g = mix(g, f, smoothstep(0.2, 0.45, sp.g + (b.r - 0.5) * 0.3));
		g = mix(g, g * vec3(0.86, 0.92, 0.86), hedge * smoothstep(0.25, 0.4, sp.g));
	}
	return mix(g, mix(vec3(0.05, 0.19, 0.05), vec3(0.25, 0.44, 0.07), smoothstep(0.35, 0.75, d.r * 0.6 + meso * 0.4)), old_forest(p));
}
// needles, leaf litter and moss under the trees
vec3 forest_floor(vec2 p, float y, vec4 b, vec4 d, float meso) {
	float cold = smoothstep(120.0, 330.0, y);
	vec3 litter = mix(mix(vec3(0.17, 0.13, 0.055), vec3(0.36, 0.23, 0.08), d.r), mix(vec3(0.16, 0.10, 0.06), vec3(0.27, 0.19, 0.11), d.r), cold);
	vec3 moss = mix(vec3(0.075, 0.21, 0.045), vec3(0.24, 0.39, 0.075), d.g);
	return mix(litter, moss, smoothstep(0.40, 0.56, meso * 0.75 + b.r * 0.25));
}
