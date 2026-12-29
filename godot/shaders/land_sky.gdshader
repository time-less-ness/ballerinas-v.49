// The sky over a land: the colours by the sun, the sun and the moon, stars at night, thin high clouds, and the
// far clouds at the horizon. The near clouds are land_clouds.gdshader. crates/stage/src/scene/land/sky.rs sets all.
shader_type sky;

#include "noise.gdshaderinc"
#include "land_cloud.gdshaderinc"

uniform vec3 zenith = vec3(0.1, 0.3, 0.7);
uniform vec3 horizon = vec3(0.6, 0.7, 0.8);
uniform vec3 below = vec3(0.3);
uniform vec3 sun_dir = vec3(0.0, 1.0, 0.0);
// the colour of the light round the sun, and of the disc
uniform vec3 glow = vec3(1.0, 0.8, 0.5);
uniform vec3 disc = vec3(30.0);
// the moons of the planet: the direction and half the width in radians; the colour and how much of it is lit
uniform vec4 moons[4];
uniform vec4 moon_tints[4];
uniform int moon_count = 0;
// the ring of the planet, inner and outer edge in radii (0: none), as in space_body.gdshader; and the axis
uniform vec2 ring = vec2(0.0);
uniform vec3 ring_colour = vec3(0.5);
uniform int ring_seed = 0;
uniform vec3 pole = vec3(0.0, 1.0, 0.0);
// the pole of the galaxy, and the way to its core
uniform vec3 galaxy = vec3(0.3, 0.2, 0.9);
uniform vec3 core = vec3(1.0, 0.0, 0.0);
// 0 day, 1 full night
uniform float night = 0.0;
// how much the sun, moon and stars go through the clouds and the air
uniform float clear = 1.0;
// high thin clouds: how much, their colour, how far they went
uniform float wisps = 0.3;
uniform vec3 wisp_light = vec3(1.0);
uniform vec2 wisp_at = vec2(0.0);
// the clouds far away, as a band at the horizon
uniform vec3 far_cloud = vec3(0.6);
uniform float flash = 0.0;
// from the land to where the stars stand still
uniform mat3 stars_turn = mat3(1.0);

float star_hash(vec3 p) {
	uvec3 q = uvec3(ivec3(p));
	uint h = q.x * 0x9E3779B1u ^ q.y * 0x85EBCA77u ^ q.z * 0xC2B2AE3Du;
	h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
	h = (h ^ (h >> 12u)) * 0x297A2D39u;
	return float((h ^ (h >> 15u)) >> 8u) / 16777216.0;
}

vec3 stars(vec3 d) {
	vec3 q = stars_turn * d * 140.0;
	vec3 cell = floor(q);
	vec3 sum = vec3(0.0);
	float h = star_hash(cell);
	if (h < 0.09) {
		vec3 at = cell + 0.5 + 0.35 * (vec3(star_hash(cell + 7.1), star_hash(cell + 3.3), star_hash(cell + 9.7)) - 0.5);
		float r = length(q - at);
		float b = pow(h / 0.09, 3.0) * 3.0 + 0.15;
		vec3 c = mix(vec3(1.0, 0.75, 0.55), vec3(0.7, 0.8, 1.0), star_hash(cell + 1.9));
		sum += c * b * exp(-r * r * 30.0);
	}
	// the disc of the galaxy that we are in: a faint band with dark dust, wide and bright to the core
	float off = dot(d, galaxy), near = 0.5 + 0.5 * dot(d, core);
	vec3 at = stars_turn * d;
	float cloudy = fbm(at * 5.0, 5, 81u, 0.004), dust = fbm(at * 9.0, 5, 82u, 0.004);
	float band = exp(-pow(off * mix(9.0, 4.5, near * near), 2.0)) * (0.15 + 0.85 * near * near * near);
	float lane = smoothstep(0.10, 0.0, abs(off + 0.03 * cloudy)) * smoothstep(-0.15, 0.25, dust);
	sum += vec3(0.034, 0.032, 0.036) * band * clamp(0.7 + 1.3 * cloudy, 0.1, 2.0) * (1.0 - 0.75 * lane);
	return sum;
}

// The ring from a point on the ground: a flat disc round the middle of the planet. Colour, and how much it hides.
vec4 ring_at(vec3 d) {
	float k = dot(d, pole);
	if (ring.y <= 0.0 || abs(k) < 1e-4) { return vec4(0.0); }
	// all in radii of the planet: the eyes are at (0, 1, 0)
	float t = -pole.y / k;
	if (t <= 0.0) { return vec4(0.0); }
	vec3 p = vec3(0.0, 1.0, 0.0) + d * t;
	float r = length(p);
	if (r < ring.x || r > ring.y) { return vec4(0.0); }
	// one pixel on the ring: wider where one sees it from the side
	float x = (r - ring.x) / (ring.y - ring.x), pixel = 0.001 * t / max(abs(k), 0.05);
	float v = 0.55 + 0.9 * fbm(vec3(r * 22.0, 0.5, 0.5), 6, uint(ring_seed) + 30u, pixel * 22.0);
	v *= 1.0 - 0.85 * (1.0 - smoothstep(0.0, 0.025 + pixel, abs(x - 0.62)));
	v *= smoothstep(0.0, 0.05 + pixel, x) * smoothstep(1.0, 0.94 - pixel, x);
	// the shadow of the planet: at night it cuts a dark gap into the arc
	float along = dot(p, sun_dir);
	float dark = along < 0.0 ? smoothstep(0.97, 1.03, length(p - sun_dir * along)) : 1.0;
	vec3 c = mix(ring_colour, vec3(0.75, 0.70, 0.62), 0.6) * (0.45 + 0.55 * abs(dot(pole, sun_dir))) * 1.25;
	return vec4(c * mix(0.02, 1.0, dark), clamp(v, 0.0, 0.92));
}

void sky() {
	vec3 d = EYEDIR;
	float y = d.y;
	float up = clamp(y, 0.0, 1.0);
	vec3 c = mix(horizon, zenith, pow(up, 0.5));
	// the air under the horizon (the planet is round; you see it only from high up)
	c = mix(c, below, smoothstep(0.0, -0.25, y));
	float mu = dot(d, sun_dir);
	float m = max(mu, 0.0);
	// light round the sun; near the horizon it spreads along it at sunrise and sunset
	float low = exp(-abs(y) * 5.0);
	c += glow * (0.18 * pow(m, 3.0) + 0.5 * pow(m, 24.0) + 0.6 * low * pow(mu * 0.5 + 0.5, 4.0) * (1.0 - smoothstep(0.0, 0.5, sun_dir.y)));
	if (!AT_CUBEMAP_PASS) {
		// the far clouds: a band at the horizon
		float band = smoothstep(0.32, 0.0, y) * smoothstep(-0.06, 0.0, y);
		c = mix(c, far_cloud, band * min(land_cloud.w * 1.1, 1.0));
		// high thin clouds
		if (y > 0.01 && wisps > 0.0) {
			vec2 p = d.xz / (y + 0.05) * 6.0 + wisp_at / 1000.0;
			// thin streaks along one way, bent a little
			vec2 s = vec2(p.x * 0.8 + p.y * 0.6, (p.y * 0.8 - p.x * 0.6) * 5.0);
			s.y += 1.5 * cl_noise(s * vec2(0.3, 0.06));
			float n = cl_noise(s * vec2(0.5, 0.35)) * 0.6 + cl_noise(s * vec2(1.3, 0.9) + 3.1) * 0.3 + cl_noise(s * 3.0 - 7.0) * 0.1;
			float w = smoothstep(0.55, 0.85, n) * smoothstep(0.35, 0.65, cl_noise(p * 0.15 + 9.0)) * wisps * smoothstep(0.08, 0.4, y);
			c = mix(c, wisp_light, w);
		}
		// what is behind the air, from far to near; the light of the air is added to it
		vec3 behind = vec3(0.0);
		if (night > 0.0) {
			behind += stars(d) * night * smoothstep(-0.02, 0.2, y);
		}
		behind += disc * smoothstep(0.99985, 0.99992, mu);
		// a day sky hides what is faint
		float far_light = mix(0.55, 1.0, night);
		for (int i = 0; i < moon_count; i++) {
			vec3 to = moons[i].xyz;
			float wide = moons[i].w, mm = dot(d, to);
			if (mm > 0.0) {
				float r = length(d - to * mm) / wide;
				if (r < 1.0) {
					// the side that we see, with its phase from the sun
					vec3 n = normalize(d - to * mm + 1e-7) * r - to * sqrt(max(1.0 - r * r, 0.0));
					float lit = smoothstep(-0.05, 0.25, dot(n, sun_dir));
					float spots = 1.0 + 0.7 * fbm(n * 2.2, 5, 83u + uint(i), 0.02);
					vec3 tint = moon_tints[i].rgb / max(max(moon_tints[i].r, moon_tints[i].g), moon_tints[i].b);
					behind = mix(behind, mix(vec3(1.0), tint, 0.6) * (1.1 * lit * spots + 0.006) * far_light, smoothstep(1.0, 0.96, r));
				}
				// its light in the air
				behind += vec3(0.25, 0.3, 0.4) * 0.35 * moon_tints[i].w * exp(-max(length(d - to * mm) - wide, 0.0) * 28.0) * night;
			}
		}
		vec4 arc = ring_at(d);
		behind = mix(behind, arc.rgb * 0.55 * far_light, arc.a);
		// low in the sky, and in clouds and dust, less comes through
		c += behind * clear * smoothstep(-0.02, 0.06, y) * (1.0 - smoothstep(0.75, 0.97, land_cloud.w));
	}
	c += vec3(0.85, 0.88, 1.0) * flash * (0.4 + 0.6 * up);
	COLOR = c;
}
