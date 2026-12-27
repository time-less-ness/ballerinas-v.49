// The star of the system: a point with a glare far away, a ball of hot gas near it (formula STAR)
shader_type spatial;
render_mode unshaded, depth_draw_never, depth_test_disabled, cull_disabled, blend_add, fog_disabled;
#include "noise.gdshaderinc"
#include "space_ball.gdshaderinc"
uniform vec3 tint;
uniform float real = 1.0;       // its true radius, in units of `r`
uniform float wide_px = 1.0;    // pixels for `r`
uniform float bright = 1.0;     // as in space_stars: 1 is the faintest star
uniform float there = 1.0;
uniform float grain = 60.0;
uniform float time = 0.0;
uniform int seed = 1;

float sq_(float x) { return x * x; }

void vertex() {
	vec4 p;
	vec3 a, b;
	place(VERTEX.xy, PROJECTION_MATRIX, VIEW_MATRIX, INV_PROJECTION_MATRIX, INV_VIEW_MATRIX, p, a, b);
	POSITION = p;
	ray = a;
	onto = b;
}
void fragment() {
	vec3 d = normalize(ray), p = low_point(d);
	bool behind = dot(at, d) < 0.0;
	float r = length(p) / real, s = length(p) * wide_px, disc = real * wide_px;
	float m = log2(1.0 + bright);
	vec3 light = vec3(0.0);
	float big = smoothstep(3.0, 25.0, disc);
	// the ball
	float cover = smoothstep(disc + 0.7, disc - 0.7, s);
	if (cover > 0.0 && !behind) {
		float mu = sqrt(max(0.0, 1.0 - r * r));
		vec3 n = p / real - d * mu;
		float cell_px = px * length(at) / real * grain;
		vec2 c = cells(bend(n * grain * 0.35, 0.3, uint(seed)) + time * 0.05, uint(seed));
		float g = mix(1.0, 0.72 + 0.55 * smoothstep(0.0, 0.5, c.y - c.x), smoothstep(1.5, 0.3, cell_px) * big);
		float spot = smoothstep(0.30, 0.42, fbm(n * 3.0 + 7.0, 3, uint(seed) + 5u, 0.0)) * big;
		float edge_dark = 1.0 - 0.62 * (1.0 - mu);
		// near it the eye closes, and the grain shows
		light = mix(vec3(1.0), tint, 0.35 + 0.65 * big) * mix(2.6, 1.15, big) * mix(1.0, edge_dark * g * (1.0 - 0.75 * spot), big) * cover;
		light = mix(light, light * vec3(1.1, 0.75, 0.5), big * (1.0 - mu) * 0.7);
	}
	// the glare in the eye, and thin rays of the corona
	float size = clamp(1.2 + 0.42 * m, 1.6, 9.0), out_px = max(s - disc, 0.0);
	float glare = smoothstep(0.35, 6.0, m + 0.35) * exp(-s * s * 1.4 / max(1.0, disc * disc)) * 0.95 * (1.0 - big);
	glare += 0.9 * smoothstep(14.0, 26.0, m) / (1.0 + sq_(out_px / (2.0 + 0.10 * disc)));
	// on the screen, not round an axis of the world: else from over a pole all rays meet in one point
	float turn = atan(dot(p, INV_VIEW_MATRIX[0].xyz), dot(p, INV_VIEW_MATRIX[1].xyz));
	float rays = 0.6 + 0.9 * noise(vec3(cos(turn) * 4.0, sin(turn) * 4.0, time * 0.03), uint(seed) + 9u);
	glare += big * 0.45 * rays * exp(-max(r - 1.0, 0.0) * 5.0);
	float ends = smoothstep(half_wide, half_wide * 0.55, length(p));
	ALBEDO = (light + tint * glare * (1.0 - cover * big) * (full ? 1.0 : ends) * (behind ? 0.0 : 1.0)) * there;
	ALPHA = 1.0;
}
