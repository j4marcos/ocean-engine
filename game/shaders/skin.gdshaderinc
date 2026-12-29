// Bones and cloth nets of the wizard (hero.rs). Positions are relative to his feet, in world axes.
uniform vec4 bones[48];
uniform vec4 net[230];
const ivec4 NET[4] = {ivec4(14, 7, 1, 0), ivec4(9, 8, 0, 98), ivec4(5, 5, 0, 170), ivec4(7, 5, 0, 195)};

vec3 net_at(ivec4 n, int i, int j) {
	i = n.z == 1 ? (i + n.x) % n.x : clamp(i, 0, n.x - 1);
	return net[n.w + clamp(j, 0, n.y - 1) * n.x + i].xyz;
}
vec4 spline(float t) { float s = 1.0 - t; return vec4(s * s * s, 3.0 * t * t * t - 6.0 * t * t + 4.0, 3.0 * s * s * s - 6.0 * s * s + 4.0, t * t * t) / 6.0; }
vec4 slope(float t) { float s = 1.0 - t; return vec4(-s * s, 3.0 * t * t - 4.0 * t, 1.0 + 2.0 * t - 3.0 * t * t, t * t) * 0.5; }

void skin(inout vec3 v, inout vec3 nrm, vec2 uv, vec2 uv2) {
	if (uv2.x < 999.0) {
		int c = int(uv2.x + 0.5);
		int a = (c % 16) * 3, b = (c / 16) * 3;
		vec4 r0 = mix(bones[a], bones[b], uv2.y), r1 = mix(bones[a + 1], bones[b + 1], uv2.y), r2 = mix(bones[a + 2], bones[b + 2], uv2.y);
		vec4 p = vec4(v, 1.0);
		v = vec3(dot(r0, p), dot(r1, p), dot(r2, p));
		nrm = normalize(vec3(dot(r0.xyz, nrm), dot(r1.xyz, nrm), dot(r2.xyz, nrm)));
		return;
	}
	int id = int(uv2.x - 999.5);
	ivec4 n = NET[id];
	float x = uv.x * float(n.z == 1 ? n.x : n.x - 1), y = uv.y * float(n.y - 1);
	int i = int(floor(x)), j = int(floor(y));
	vec4 wx = spline(fract(x)), wy = spline(fract(y)), dx = slope(fract(x)), dy = slope(fract(y));
	vec3 p = vec3(0.0), du = vec3(0.0), dv = vec3(0.0);
	for (int q = 0; q < 4; q++) for (int k = 0; k < 4; k++) {
		vec3 c = net_at(n, i + k - 1, j + q - 1);
		p += c * wx[k] * wy[q];
		du += c * dx[k] * wy[q];
		dv += c * wx[k] * dy[q];
	}
	du = normalize(du + vec3(1e-5));
	vec3 nn = normalize(cross(du, dv));
	float tilt = 0.0;
	if (id < 2) {
		// gathered folds, deeper toward the hem
		float f = id == 0 ? 12.0 : 7.0;
		float ph = uv.x * 6.2831853 * f + 1.7 * sin(uv.x * 11.0) + uv.y * 1.4;
		float deep = smoothstep(0.0, 0.9, uv.y) * (id == 0 ? 0.024 : 0.030);
		p += nn * deep * sin(ph);
		tilt = -cos(ph) * smoothstep(0.0, 0.8, uv.y) * 0.75;
	}
	vec3 vv = v;
	v = p + du * vv.x + nn * vv.z;
	nrm = normalize(du * nrm.x + nn * nrm.z + du * tilt * nrm.z);
}
