// The black hole in the centre of the galaxy. It bends each ray, so the disc behind it shows over it. The unit is the
// radius of the hole.
shader_type spatial;
render_mode unshaded, depth_draw_never, depth_test_disabled, cull_disabled, blend_premul_alpha, fog_disabled;
#include "noise.gdshaderinc"
#include "space_ball.gdshaderinc"
uniform float there = 1.0;
// 0 to ROUND, and then 0 again
uniform float time = 0.0;
const float ROUND = 24.0;
uniform vec3 pole = vec3(0.0, 1.0, 0.0);
const float INNER = 2.6;
const float OUTER = 11.0;

void vertex() {
	vec4 p;
	vec3 a, b;
	place(VERTEX.xy, PROJECTION_MATRIX, VIEW_MATRIX, INV_PROJECTION_MATRIX, INV_VIEW_MATRIX, p, a, b);
	POSITION = p;
	ray = a;
	onto = b;
}
void fragment() {
	vec3 d = normalize(ray), low = low_point(d);
	float start = min(sqrt(max(0.0, 15.0 * 15.0 - dot(low, low))), dot(at + low, d));
	vec3 p = low - d * start, v = d;
	float spin = dot(cross(p, v), cross(p, v));
	vec3 light = vec3(0.0);
	float through = 1.0;
	bool fell = false;
	vec3 side = normalize(cross(pole, vec3(0.31, 0.2, 0.93))), other = cross(pole, side);
	for (int i = 0; i < 110; i++) {
		float r2 = dot(p, p), r = sqrt(r2);
		if (r < 1.0) { fell = true; break; }
		if (r > 16.0 && dot(p, v) > 0.0) break;
		float dt = clamp(0.13 * r, 0.05, 1.2);
		v += -1.5 * spin * p / (r2 * r2 * r) * dt;
		vec3 q = p + v * dt;
		float a = dot(p, pole), b = dot(q, pole);
		if (a * b < 0.0) {
			vec3 c = mix(p, q, a / (a - b));
			float k = length(c);
			if (k > INNER && k < OUTER) {
				// The inner gas goes round faster, so it winds a pattern up without end. Two patterns take turns: each
				// starts again when it does not show.
				float turn = atan(dot(c, other), dot(c, side)), fast = ROUND * 1.6 / pow(k, 1.5);
				vec2 part = fract(time / ROUND + vec2(0.0, 0.5)), shows = 1.0 - abs(2.0 * part - 1.0);
				float gas = 0.0;
				for (int j = 0; j < 2; j++) {
					float w = turn + (part[j] - 0.5) * fast;
					gas += shows[j] * fbm(vec3(k * 3.2 + 40.0 * float(j), cos(w) * 2.2, sin(w) * 2.2), 5, 5u, px * length(at + c) * 3.0);
				}
				float streak = 0.55 + 0.9 * gas / length(shows);
				float heat = pow(INNER / k, 1.6) * smoothstep(INNER, INNER + 0.5, k) * smoothstep(OUTER, OUTER * 0.5, k);
				// the side that comes to you is brighter
				float move = dot(normalize(cross(pole, c)), normalize(v)) / sqrt(k);
				float boost = pow(1.0 / (1.0 + 0.95 * move), 3.0);
				vec3 tint = mix(vec3(1.0, 0.36, 0.10), vec3(1.0, 0.86, 0.68), clamp(heat * 1.2 * boost, 0.0, 1.0));
				float body = clamp(streak * heat * 2.6, 0.0, 1.0);
				light += through * tint * streak * heat * boost * 2.4;
				through *= 1.0 - 0.85 * body;
			}
		}
		p = q;
	}
	float ends = smoothstep(15.0, 11.0, length(low));
	float a = fell ? 1.0 : 1.0 - through;
	ALBEDO = light * there * ends;
	ALPHA = a * there * ends;
}
