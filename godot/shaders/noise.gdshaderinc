// The tools of crates/core/src/form/tools.rs: the same numbers.

uint dot_lot(ivec3 p, uint s) {
	uint h = uint(p.x) * 0x9E3779B1u ^ uint(p.y) * 0x85EBCA77u ^ uint(p.z) * 0xC2B2AE3Du ^ s * 0x27D4EB2Fu;
	h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
	h = (h ^ (h >> 12u)) * 0x297A2D39u;
	return h ^ (h >> 15u);
}
float unit(uint h) { return float(h >> 8u) / 16777216.0; }
float edge(float x, float c, float w) { float d = (x - c) / w; return exp(-d * d); }

float corner(ivec3 i, vec3 f, ivec3 o, uint s) {
	uint h = dot_lot(i + o, s) >> 24u;
	vec3 d = f - vec3(o);
	uint k = h % 3u;
	vec2 g = k == 0u ? d.xy : k == 1u ? d.yz : d.zx;
	return ((h & 64u) == 0u ? g.x : -g.x) + ((h & 128u) == 0u ? g.y : -g.y);
}
float noise(vec3 p, uint s) {
	vec3 fl = floor(p);
	ivec3 i = ivec3(fl);
	vec3 f = p - fl;
	vec3 u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
	vec4 a = vec4(corner(i, f, ivec3(0, 0, 0), s), corner(i, f, ivec3(0, 1, 0), s), corner(i, f, ivec3(0, 0, 1), s), corner(i, f, ivec3(0, 1, 1), s));
	vec4 b = vec4(corner(i, f, ivec3(1, 0, 0), s), corner(i, f, ivec3(1, 1, 0), s), corner(i, f, ivec3(1, 0, 1), s), corner(i, f, ivec3(1, 1, 1), s));
	vec4 x = mix(a, b, u.x);
	vec2 y = mix(x.xz, x.yw, u.y);
	return mix(y.x, y.y, u.z);
}
// `px` is the size of a pixel in units of p: details that are smaller do not count, so nothing flickers.
float fbm(vec3 p, int octaves, uint s, float px) {
	float sum = 0.0, g = 0.5;
	for (int i = 0; i < octaves && px < 1.0; i++) {
		sum += g * noise(p, s + uint(i)) * (1.0 - smoothstep(0.35, 0.9, px));
		p = p * 2.03 + vec3(17.1, 9.7, 3.3);
		g *= 0.5;
		px *= 2.03;
	}
	return sum;
}
float ridge(vec3 p, int octaves, uint s) {
	float sum = 0.0, g = 0.5;
	for (int i = 0; i < octaves; i++) {
		float n = 1.0 - abs(noise(p, s + uint(i)));
		sum += g * n * n;
		p = p * 2.03 + vec3(17.1, 9.7, 3.3);
		g *= 0.5;
	}
	return sum;
}
vec3 bend(vec3 p, float a, uint s) {
	return p + a * vec3(fbm(p, 2, s, 0.0), fbm(p + 31.7, 2, s ^ 1u, 0.0), fbm(p - 11.3, 2, s ^ 2u, 0.0));
}
// Distance to the nearest random point, and to the second
vec2 cells(vec3 p, uint s) {
	ivec3 i = ivec3(floor(p));
	float a = 9.0, b = 9.0;
	for (int k = 0; k < 27; k++) {
		ivec3 c = i + ivec3(k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1);
		uint h = dot_lot(c, s);
		vec3 d = vec3(c) + vec3(unit(h), unit(h * 0x9E3779B1u), unit(h * 0x85EBCA77u)) - p;
		float q = dot(d, d);
		if (q < a) { b = a; a = q; } else if (q < b) { b = q; }
	}
	return sqrt(vec2(a, b));
}
// The same, and the lot of the nearest point (0 to 1)
vec3 cells_id(vec3 p, uint s) {
	ivec3 i = ivec3(floor(p));
	float a = 9.0, b = 9.0;
	uint id = 0u;
	for (int k = 0; k < 27; k++) {
		ivec3 c = i + ivec3(k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1);
		uint h = dot_lot(c, s);
		vec3 d = vec3(c) + vec3(unit(h), unit(h * 0x9E3779B1u), unit(h * 0x85EBCA77u)) - p;
		float q = dot(d, d);
		if (q < a) { b = a; a = q; id = h; } else if (q < b) { b = q; }
	}
	return vec3(sqrt(vec2(a, b)), unit(id));
}
vec3 oklch(float l, float c, float hue) {
	float a = c * cos(hue * TAU), b = c * sin(hue * TAU);
	vec3 v = vec3(l + 0.39633778 * a + 0.21580376 * b, l - 0.105561346 * a - 0.06385417 * b, l - 0.08948418 * a - 1.2914855 * b);
	v = v * v * v;
	return clamp(vec3(4.0767417 * v.x - 3.3077116 * v.y + 0.23096994 * v.z, -1.268438 * v.x + 2.6097574 * v.y - 0.3413194 * v.z,
		-0.0041960863 * v.x - 0.7034186 * v.y + 1.7076147 * v.z), vec3(0.0), vec3(1.0));
}
// A normal with bumps: `h` is a height in units of the scene, at each pixel
vec3 bumped(vec3 n, vec3 at, float h) {
	vec3 dx = dFdx(at), dy = dFdy(at);
	vec3 r1 = cross(dy, n), r2 = cross(n, dx);
	float det = dot(dx, r1);
	vec3 g = sign(det) * (dFdx(h) * r1 + dFdy(h) * r2);
	// On a far or edge-on triangle the two steps can be parallel or zero: then det and g are 0, and normalize of
	// zero is NaN. One NaN pixel on a far bird, spread by the glow, is a flash. Then the normal stays as it is.
	vec3 b = abs(det) * n - g;
	float l = length(b);
	return l > 1e-12 && l < 1e30 ? b / l : n;
}
