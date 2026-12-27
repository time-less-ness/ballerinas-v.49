// The clouds over a land: their large forms. The sky (land_sky), the clouds (land_clouds) and the shadows on the
// ground use the same numbers. crates/stage/src/scene/land/sky.rs sets the globals each frame.

// x, z: add to a place in the scene to get the place in the clouds (they move with the wind); y of the bottom of
// the clouds; how much of the sky has clouds (0 to 1)
global uniform vec4 land_cloud;
// to the sun (x, y, z), daylight 0 to 1. A shader that includes this file must not declare these two again.
global uniform vec4 land_sun;

float cl_hash(vec2 p) {
	uvec2 q = uvec2(ivec2(p));
	uint h = q.x * 0x9E3779B1u ^ q.y * 0x85EBCA77u;
	h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
	h = (h ^ (h >> 12u)) * 0x297A2D39u;
	return float((h ^ (h >> 15u)) >> 8u) / 16777216.0;
}
float cl_noise(vec2 p) {
	vec2 i = floor(p), f = p - i;
	vec2 u = f * f * (3.0 - 2.0 * f);
	return mix(mix(cl_hash(i), cl_hash(i + vec2(1.0, 0.0)), u.x), mix(cl_hash(i + vec2(0.0, 1.0)), cl_hash(i + vec2(1.0)), u.x), u.y);
}
// The large form, 0 to 1, mean 0.5. `at`: a place in the clouds, metres.
float cl_field(vec2 at) {
	vec2 p = at / 1500.0;
	float f = 0.5 * cl_noise(p) + 0.3 * cl_noise(p * 2.13 + 5.3) + 0.2 * cl_noise(p * 4.37 - 11.1);
	// the clouds are in groups with clear sky between
	return f * 0.7 + 0.3 * cl_noise(p * 0.23 + 2.7);
}
// How much cloud is over a place (0 to 1): the threshold of the field comes from the cover
float cl_mass(float field, float cover) {
	float edge = mix(0.66, 0.22, cover);
	return smoothstep(edge, edge + 0.16, field);
}
// The shadow of the clouds at a place in the scene, 0 to 1. With full cover all is in shadow, and the sun is weak
// for all: then this is 0.
float cloud_shadow(vec3 world, vec3 sun) {
	if (sun.y < 0.05 || land_cloud.w < 0.01) { return 0.0; }
	float up = land_cloud.y + 250.0 - world.y;
	vec2 at = world.xz + sun.xz / sun.y * max(up, 0.0) + land_cloud.xz;
	float cover = land_cloud.w;
	return cl_mass(cl_field(at), cover) * (1.0 - smoothstep(0.75, 0.97, cover));
}
