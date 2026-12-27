// Planets and moons, with air, clouds and rings (formulas PLANET, GASGIANT). `Face` of
// crates/core/src/space/system.rs has the inputs.
shader_type spatial;
render_mode unshaded, depth_draw_never, depth_test_disabled, cull_disabled, blend_premul_alpha, fog_disabled;
#include "noise.gdshaderinc"
#include "space_ball.gdshaderinc"

const int LIVING = 0;
const int ROCK = 1;
const int DESERT = 2;
const int ICE = 3;
const int LAVA = 4;
const int VEILED = 5;
const int GIANT = 6;

uniform int sort;
uniform vec3 low;
uniform vec3 middle;
uniform vec3 high;
uniform vec3 sea;
uniform vec3 air;
uniform vec3 sun = vec3(1.0, 0.0, 0.0);     // to the star
uniform vec3 sunlight = vec3(1.0);
uniform mat3 turned;                        // from the scene to the ground
uniform float level = 0.0;                  // height of the sea
uniform float ice = 0.0;
uniform float cloud = 0.0;
uniform float craters = 0.0;
uniform float thick = 0.0;
uniform float glow = 0.0;
uniform float bands = 0.0;
uniform float wild = 0.0;
uniform vec2 ring = vec2(0.0);
uniform vec3 pole = vec3(0.0, 1.0, 0.0);
uniform float dot_px = 0.0;                 // pixels for the radius
uniform float there = 1.0;
uniform float time = 0.0;
uniform int seed = 1;

void vertex() {
	vec4 p;
	vec3 a, b;
	place(VERTEX.xy, PROJECTION_MATRIX, VIEW_MATRIX, INV_PROJECTION_MATRIX, INV_VIEW_MATRIX, p, a, b);
	POSITION = p;
	ray = a;
	onto = b;
}

float hills(vec3 p, float pixel) {
	vec3 q = p * 1.7 + 0.55 * vec3(fbm(p * 1.3, 3, uint(seed) + 1u, 0.0), fbm(p * 1.3 + 9.0, 3, uint(seed) + 2u, 0.0), fbm(p * 1.3 - 7.0, 3, uint(seed) + 3u, 0.0));
	return fbm(q, 13, uint(seed), pixel * 1.7) * 1.9;
}
float bowls(vec3 p, float pixel) {
	float h = 0.0, k = 3.0, g = 1.0;
	for (int i = 0; i < 5; i++) {
		float show = 1.0 - smoothstep(0.15, 0.5, pixel * k);
		if (show <= 0.0) break;
		float c = cells(p * k, uint(seed) + 40u + uint(i)).x, w = 0.30;
		h += show * g * (smoothstep(w * 0.55, w, c) - 1.0 + 0.55 * edge(c, w, 0.06));
		k *= 2.3;
		g *= 0.6;
	}
	return h;
}

// colour and height of the ground
vec3 ground(vec3 p, float pixel, out float h, out float shine, out float light) {
	shine = 0.0;
	light = 0.0;
	if (sort == GIANT || sort == VEILED) {
		float lat = p.z;
		float push = wild * 0.10;
		vec3 q = vec3(p.xy, p.z * 3.5);
		float swirl = fbm(q * 2.6 + vec3(0.0, 0.0, time * 0.01), 6, uint(seed), pixel * 5.0);
		float curl = fbm(vec3(p.xy * 5.0, p.z * 14.0) + swirl * 2.2, 6, uint(seed) + 7u, pixel * 14.0);
		float y = lat + push * swirl + push * 0.5 * curl;
		float a = 0.5 + 0.5 * sin(y * bands * PI + 1.6 * noise(vec3(y * bands * 0.7, 3.0, 1.0), uint(seed) + 4u));
		float b = 0.5 + 0.5 * sin(y * bands * 2.7 * PI + 2.0);
		vec3 c = mix(low, middle, smoothstep(0.15, 0.6, a));
		c = mix(c, high, smoothstep(0.55, 0.95, a * 0.75 + 0.25 * b + 0.25 * curl));
		// one great storm
		float turn = unit(dot_lot(ivec3(1), uint(seed))) * TAU, wide = 0.10 + 0.13 * unit(dot_lot(ivec3(2), uint(seed)));
		vec3 eye_at = normalize(vec3(cos(turn), sin(turn), -0.38 + 0.25 * unit(dot_lot(ivec3(3), uint(seed)))));
		vec3 e = p - eye_at;
		float o = length(e * vec3(1.0, 1.0, 1.9)) / wide;
		if (wild > 0.4 && o < 1.6) {
			float s = 0.5 + 0.5 * sin(o * 9.0 + 3.0 * swirl + 2.0 * atan(e.z * 1.9, dot(e, vec3(-sin(turn), cos(turn), 0.0))));
			c = mix(c, mix(low * vec3(1.15, 0.85, 0.75), high, s * 0.55), smoothstep(1.35, 0.7, o));
		}
		h = 0.02 * curl;
		return c * (0.92 + 0.2 * curl) * mix(1.0, 0.75, smoothstep(0.75, 1.0, abs(lat)));
	}
	h = hills(p, pixel);
	float cold = abs(p.z) + 0.25 * h;
	if (sort == LIVING) {
		float deep = level - h;
		float wet = fbm(p * 3.1 + 5.0, 5, uint(seed) + 11u, pixel * 3.1);
		vec3 land = mix(low, middle, smoothstep(-0.12, 0.22, wet + 0.35 * (abs(p.z) < 0.35 ? 0.35 - abs(p.z) : 0.0) + 0.5 * (h - level)));
		land = mix(land, high, smoothstep(0.30, 0.62, h - level + 0.15 * wet));
		land *= 0.88 + 0.5 * fbm(p * 21.0, 6, uint(seed) + 12u, pixel * 21.0);
		vec3 water = mix(sea * 1.9 + vec3(0.0, 0.03, 0.03), sea, smoothstep(0.0, 0.12, deep));
		float coast = smoothstep(-0.004 - pixel, 0.004 + pixel, deep);
		vec3 c = mix(land, water, coast);
		shine = coast;
		float white = smoothstep(1.08 - 0.45 * ice, 1.13 - 0.45 * ice, cold);
		c = mix(c, vec3(0.86, 0.91, 0.95), white);
		shine *= 1.0 - white;
		h = max(h, level);
		return c;
	}
	float b = bowls(p, pixel) * craters;
	h += 0.16 * b;
	vec3 c = mix(low, middle, smoothstep(-0.35, 0.15, h));
	c = mix(c, high, smoothstep(0.12, 0.55, h));
	c *= 0.9 + 0.45 * fbm(p * 9.0, 7, uint(seed) + 13u, pixel * 9.0);
	if (sort == ICE) {
		vec3 q = bend(p * 2.4, 0.5, uint(seed) + 20u);
		vec2 k = cells(q, uint(seed) + 21u);
		vec2 k2 = cells(q * 2.9, uint(seed) + 22u);
		float crack = edge(k.y - k.x, 0.0, 0.035 + 2.0 * pixel) + 0.5 * edge(k2.y - k2.x, 0.0, 0.05 + 5.0 * pixel);
		c = mix(c, vec3(0.42, 0.20, 0.13), clamp(crack * wild * 0.7, 0.0, 0.8));
	}
	if (sort == LAVA) {
		vec2 k = cells(bend(p * 4.0, 0.6, uint(seed) + 20u), uint(seed) + 21u);
		light = glow * (edge(k.y - k.x, 0.0, 0.10) + 1.3 * smoothstep(-0.05, -0.45, h));
	}
	c = mix(c, vec3(0.88, 0.92, 0.95), ice > 0.0 ? smoothstep(1.12 - 0.4 * ice, 1.18 - 0.4 * ice, cold) : 0.0);
	return c;
}

vec4 ring_at(vec3 d) {
	if (ring.y <= 0.0) return vec4(0.0);
	float k = dot(d, pole);
	if (abs(k) < 1e-4) return vec4(0.0);
	float t = -dot(onto, pole) / k;             // from the plane of the quad, so it is exact far away
	vec3 p = onto + d * t;
	float r = length(p);
	if (r < ring.x || r > ring.y || t + dot(at + onto, d) < 0.0) return vec4(0.0);
	float x = (r - ring.x) / (ring.y - ring.x), pixel = px * length(p + at) * 3.0;
	float v = 0.55 + 0.9 * fbm(vec3(r * 22.0, 0.5, 0.5), 6, uint(seed) + 30u, pixel * 22.0);
	v *= 1.0 - 0.85 * edge(x, 0.62, 0.025 + pixel);
	v *= smoothstep(0.0, 0.05 + pixel, x) * smoothstep(1.0, 0.94 - pixel, x);
	// the shadow of the planet
	float along = dot(p, sun);
	float dark = along < 0.0 ? smoothstep(0.97, 1.03, length(p - sun * along)) : 1.0;
	vec3 c = mix(middle, vec3(0.75, 0.70, 0.62), 0.6) * (0.45 + 0.55 * abs(dot(pole, sun))) * 1.25;
	return vec4(c * sunlight * mix(0.03, 1.0, dark), clamp(v, 0.0, 0.92));
}

void fragment() {
	vec3 d = normalize(ray), p = low_point(d);
	float q2 = dot(p, p);
	float ahead = dot(-p + onto, -d) + 0.0;
	vec4 sum = vec4(0.0);
	float side = px * length(at + p);           // one pixel, in radii
	bool front = dot(at + p, d) > 0.0;
	vec4 r = ring_at(d);
	float h2 = 1.0 - q2;
	float cover = clamp(0.5 + (1.0 - sqrt(q2)) / max(side, 1e-6), 0.0, 1.0);
	if (full && h2 < 0.0) cover = 0.0;
	if (cover > 0.0 && front) {
		vec3 n = normalize(p - d * sqrt(max(h2, 0.0)));
		float away = length(at + n), facing = max(-dot(n, d), 0.02);
		float pixel = px * away / mix(1.0, facing, 0.6);
		vec3 g = turned * n;
		float h, shine, light;
		vec3 c = ground(g, pixel, h, shine, light);
		float bump = sort == GIANT || sort == VEILED ? 0.10 : 0.035;
		// hills throw light and dark: more for small hills when the eye is near
		vec3 m = dot_px > 6.0 ? bumped(n, n, h * bump) : n;
		float day = dot(n, sun);
		float lit = max(dot(m, sun), 0.0) * smoothstep(-0.02, 0.10, day);
		if (thick > 0.0) lit = mix(lit, smoothstep(-0.12, 1.0, day), 0.30);
		vec3 warm = mix(vec3(1.0), vec3(1.0, 0.55, 0.28), thick > 0.0 ? smoothstep(0.35, 0.0, day) * 0.8 : 0.0);
		vec3 s = c * (lit * 1.35 * sunlight * warm + 0.006);
		s += shine * sunlight * warm * 0.45 * pow(max(dot(reflect(d, n), sun), 0.0), 90.0);
		if (cloud > 0.0) {
			vec3 w = bend(g * vec3(1.6, 1.6, 2.6) + vec3(time * 0.002, 0.0, 0.0), 0.9, uint(seed) + 60u);
			float v = fbm(w * 1.5, 11, uint(seed) + 61u, pixel * 4.0) + 0.10 * cos(g.z * 9.0) - 0.05;
			float a = smoothstep(0.30 - 0.55 * cloud, 0.62 - 0.55 * cloud, v);
			a *= mix(1.0, 0.35, smoothstep(0.02, 0.006, away - 0.0) );
			s = mix(s, vec3(0.93, 0.95, 0.98) * (smoothstep(-0.10, 0.9, day) * 1.3 * sunlight * warm + 0.006) * (0.82 + 0.6 * v), a * 0.92);
		}
		if (thick > 0.0) {
			float rim = pow(1.0 - facing, 3.0);
			s = mix(s, air * sunlight * warm * smoothstep(-0.25, 0.6, day) * 1.1, clamp(thick * (0.05 + 0.60 * rim), 0.0, 0.9));
		}
		s += vec3(2.6, 0.62, 0.10) * light;
		if (ring.y > 0.0) {
			float k = dot(sun, pole);
			float t = -dot(n, pole) / (abs(k) < 1e-3 ? 1e-3 : k), at_r = length(n + sun * t);
			if (t > 0.0) s *= 1.0 - 0.55 * smoothstep(ring.x, ring.x + 0.05, at_r) * smoothstep(ring.y, ring.y - 0.05, at_r);
		}
		sum = vec4(s, 1.0) * cover;
	}
	// the thin line of air round the edge
	if (thick > 0.0 && dot_px > 6.0 && cover < 1.0 && (front || full)) {
		float over = sqrt(q2) - 1.0, deep = 0.006 + 0.004 * thick;
		vec3 n = normalize(p);
		float a = exp(-max(over, 0.0) / deep) * smoothstep(-0.30, 0.45, dot(n, sun)) * min(thick, 1.0);
		vec3 c = mix(air * 0.9, vec3(1.3, 0.6, 0.3), smoothstep(0.25, -0.15, dot(n, sun)) * 0.6);
		sum += vec4(c * a * sunlight, a * 0.4) * (1.0 - cover);
	}
	if (r.a > 0.0) {
		// is the ring before the ball?
		float t = -dot(onto, pole) / dot(d, pole), ball = dot(p - onto, d) - sqrt(max(h2, 0.0));
		bool before = cover < 0.5 || t < ball;
		vec4 c = vec4(r.rgb * r.a, r.a);
		sum = before ? c + sum * (1.0 - r.a) : sum + c * (1.0 - sum.a);
	}
	ALBEDO = sum.rgb * there;
	ALPHA = sum.a * there;
}
