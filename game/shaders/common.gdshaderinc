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
global uniform float g_night;
global uniform float g_fog;
global uniform float g_time;
global uniform sampler2D g_brush : repeat_enable, filter_linear_mipmap_anisotropic;
global uniform sampler2D g_dabs : repeat_enable, filter_linear_mipmap_anisotropic;
global uniform sampler2D g_noise : repeat_enable, filter_linear_mipmap;
global uniform sampler2D g_height : repeat_disable, filter_linear;
global uniform sampler2D g_normal : repeat_disable, filter_linear_mipmap;
global uniform sampler2D g_splat : repeat_disable, filter_linear_mipmap;
global uniform sampler2D g_ceiling : repeat_disable, filter_linear;

const float WORLD = 12288.0;

vec2 world_uv(vec2 xz) { return xz / WORLD + 0.5; }
float h1(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
vec2 h2(vec2 p) { return fract(sin(vec2(dot(p, vec2(127.1, 311.7)), dot(p, vec2(269.5, 183.3)))) * 43758.5453); }

// Terrain shadow (altitude ceiling) and drifting cloud shadow, 0..1 visible sun.
float sun_vis(vec3 wp) {
	float c = textureLod(g_ceiling, world_uv(wp.xz), 0.0).r;
	float s = smoothstep(-5.0, 9.0, wp.y - c);
	vec2 q = wp.xz + g_sun_dir.xz / max(g_sun_dir.y, 0.2) * (900.0 - wp.y) + vec2(g_time * 9.0, g_time * 3.0);
	float cl = textureLod(g_noise, q / 5200.0, 1.0).r + 0.12 * textureLod(g_noise, q / 900.0, 1.0).g;
	return s * (1.0 - 0.85 * smoothstep(0.66, 0.69, cl));
}

// Night drains warm hues toward blue, as in the lagoon painting.
vec3 dusk(vec3 a) { return mix(a, dot(a, vec3(0.3, 0.55, 0.15)) * vec3(0.55, 0.92, 1.35), g_night * 0.62); }

vec3 toon(float ndl, float tone, float vis) {
	float k = ndl * 0.5 + 0.5 + (tone - 0.5) * 0.34;
	float lit = smoothstep(0.53, 0.565, k) * vis;
	float hi = smoothstep(0.83, 0.86, k) * vis;
	float deep = 1.0 - 0.3 * (1.0 - smoothstep(0.27, 0.31, k));
	return mix(g_shade_col * deep, g_sun_col, lit) + g_sun_col * hi * 0.22;
}

// Two-stage aerial perspective: saturated blue first, then pale horizon.
vec4 air(vec3 wp, vec3 cam) {
	vec3 d = wp - cam;
	float l = length(d);
	float low = exp(-max(min(wp.y, cam.y), 0.0) / 900.0);
	float f = 1.0 - exp(-pow(l * g_fog * mix(0.55, 1.0, low), 1.25));
	vec3 c = mix(g_fog_near, g_fog_far, smoothstep(1800.0, 9500.0, l));
	float s = max(dot(d / max(l, 0.01), g_sun_dir), 0.0);
	c = mix(c, g_sun_col, 0.35 * pow(s, 8.0) * (1.0 - g_night) * smoothstep(400.0, 5000.0, l));
	return vec4(c, min(f, 0.97));
}

// Brush sample whose stroke size grows with distance, so strokes stay visible on screen.
vec4 brush_lod(sampler2D t, vec2 uv, float dist, float tile) {
	float l = log2(max(dist, 24.0) / 24.0);
	float b = floor(l);
	float s = tile * exp2(b);
	vec2 dx = dFdx(uv), dy = dFdy(uv);
	return mix(textureGrad(t, uv / s, dx / s, dy / s), textureGrad(t, uv / (s * 2.0) + 0.37, dx / (s * 2.0), dy / (s * 2.0)), smoothstep(0.25, 0.75, l - b));
}

vec3 sky_grad(vec3 d) {
	float y = max(d.y, 0.0);
	vec3 c = mix(g_horizon, g_mid, smoothstep(0.0, 0.26, y));
	c = mix(c, g_zenith, smoothstep(0.18, 0.85, y));
	float s = max(dot(d, g_sun_dir), 0.0);
	c += g_sun_col * (0.22 * pow(s, 7.0) + 0.35 * pow(s, 60.0)) * (1.0 - g_night);
	return c;
}
