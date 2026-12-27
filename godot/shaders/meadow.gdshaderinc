// The carpet of the ground: where grass grows and its colour. ground.gdshader, land_grass.gdshader and
// land_bits.gdshader read this file, so the green of the ground and the blades over it agree.
// crates/stage/src/scene/land/carpet.rs sets the uniforms.

uniform vec3 grass_colour = vec3(0.10, 0.17, 0.04);
uniform vec3 grass_dry = vec3(0.32, 0.27, 0.10);
// How much of the flat land has grass: 0 none, 1 all
uniform float grass_amount = 0.0;
// A square round the eyes: height of the ground (r) and shade at the feet of plants (g).
// x, z of its corner in the scene, and 1 / its side in metres.
uniform sampler2D carpet_map : filter_nearest, repeat_disable;
uniform vec3 carpet_box = vec3(0.0, 0.0, 0.0);

// The blades go into the ground between these distances (carpet.rs: FAR)
const float CARPET_FROM = 38.0;
const float CARPET_FAR = 62.0;

// How much grass grows at a place, 0 to 1. `broad` and `mid` are the noises of ground.gdshader, `up` the y of
// the normal. Not on rock, not on bare earth, and on dry land only in patches.
float grass_here(float broad, float mid, float up, float rock_slope) {
	float steep = smoothstep(rock_slope + 0.10, rock_slope - 0.06, up + 0.20 * mid);
	float earth = smoothstep(0.26, 0.46, mid - 0.5 * broad + 0.25 * (0.6 - grass_amount));
	float thin = smoothstep(-0.45, -0.05, 0.7 * broad + 0.35 * mid + grass_amount - 0.70);
	return (1.0 - steep) * (1.0 - earth) * thin * step(0.01, grass_amount);
}

// The colour of the tops of the grass: green, with dry patches
vec3 grass_tone(vec3 at, float broad, float mid) {
	float dry = smoothstep(-0.05, 0.45, broad + 0.6 * mid);
	vec3 c = mix(grass_colour, grass_dry, 0.75 * dry);
	return c * (0.85 + 0.35 * noise(at * vec3(0.7, 0.0, 0.7), 31u));
}

// How much of the carpet is there at a distance: 1 near, 0 far
float carpet_fade(float away) {
	return 1.0 - smoothstep(CARPET_FROM, CARPET_FAR, away);
}

// Place in the square of the map, or a value outside 0 to 1
vec2 carpet_uv(vec2 scene_xz) {
	return (scene_xz - carpet_box.xy) * carpet_box.z;
}

// The map at a place, between its four nearest points
vec2 carpet_read(vec2 scene_xz) {
	vec2 size = vec2(textureSize(carpet_map, 0));
	vec2 p = clamp(carpet_uv(scene_xz) * size - 0.5, vec2(0.0), size - 1.001);
	ivec2 i = ivec2(floor(p));
	vec2 f = p - vec2(i);
	vec2 a = mix(texelFetch(carpet_map, i, 0).rg, texelFetch(carpet_map, i + ivec2(1, 0), 0).rg, f.x);
	vec2 b = mix(texelFetch(carpet_map, i + ivec2(0, 1), 0).rg, texelFetch(carpet_map, i + ivec2(1, 1), 0).rg, f.x);
	return mix(a, b, f.y);
}

// Shade at the feet of trees and bushes, 0 to 1
float carpet_shade(vec2 scene_xz) {
	vec2 uv = carpet_uv(scene_xz);
	if (carpet_box.z <= 0.0 || any(lessThan(uv, vec2(0.0))) || any(greaterThan(uv, vec2(1.0)))) { return 0.0; }
	vec2 e = min(uv, 1.0 - uv) / max(carpet_box.z, 1e-6);
	// it goes softly to nothing at the sides of the square
	return carpet_read(scene_xz).g * smoothstep(0.0, 8.0, min(e.x, e.y));
}
