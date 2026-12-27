// The sky over a land: the colours by the sun, the sun and the moon, stars at night, thin high clouds, and the
// far clouds at the horizon. The near clouds are land_clouds.gdshader. crates/stage/src/scene/land/sky.rs sets all.
shader_type sky;

#include "land_cloud.gdshaderinc"

uniform vec3 zenith = vec3(0.1, 0.3, 0.7);
uniform vec3 horizon = vec3(0.6, 0.7, 0.8);
uniform vec3 below = vec3(0.3);
uniform vec3 sun_dir = vec3(0.0, 1.0, 0.0);
// the colour of the light round the sun, and of the disc
uniform vec3 glow = vec3(1.0, 0.8, 0.5);
uniform vec3 disc = vec3(30.0);
uniform vec3 moon_dir = vec3(0.0, -1.0, 0.0);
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
// the stars turn round the pole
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
	// the band of the galaxy: a faint light
	float band = exp(-pow(dot(stars_turn * d, normalize(vec3(0.3, 0.2, 1.0))) * 4.0, 2.0));
	sum += vec3(0.05, 0.055, 0.07) * band * (0.5 + cl_noise(d.xy * 30.0 + d.z * 11.0));
	return sum;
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
		// the sun
		float sun = smoothstep(0.99985, 0.99992, mu);
		c += disc * sun * clear;
		// the moon, with its phase from the sun
		float mm = dot(d, moon_dir);
		if (mm > 0.9997) {
			vec3 side = normalize(d - moon_dir * mm);
			float r = sqrt(max(1.0 - mm * mm, 0.0)) / 0.0245;
			vec3 n = normalize(moon_dir * -sqrt(max(1.0 - r * r, 0.0)) + side * r);
			float lit = smoothstep(-0.05, 0.1, dot(-n, sun_dir));
			float spots = 0.8 + 0.2 * cl_noise(side.xy * 900.0);
			float edge = smoothstep(1.0, 0.94, r);
			c = mix(c, vec3(1.6, 1.55, 1.4) * lit * spots + c * 0.4, edge * clear * smoothstep(-0.02, 0.03, moon_dir.y));
		}
		c += vec3(0.25, 0.3, 0.4) * exp(-(1.0 - mm) * 900.0) * clear * night;
		if (night > 0.0) {
			c += stars(d) * night * clear * smoothstep(-0.02, 0.2, y) * (1.0 - smoothstep(0.75, 0.97, land_cloud.w));
		}
	}
	c += vec3(0.85, 0.88, 1.0) * flash * (0.4 + 0.6 * up);
	COLOR = c;
}
