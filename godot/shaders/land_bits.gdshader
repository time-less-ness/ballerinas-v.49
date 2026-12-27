// Small things on the ground near the eyes (crates/stage/src/scene/land/carpet.rs): wild flowers in patches, stones,
// old leaves and twigs under the trees. A patch is a square of 2 m; each thing has a number, and its place comes from
// that number and the patch on the land.
shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_schlick_ggx;

#include "noise.gdshaderinc"
#include "meadow.gdshaderinc"
#include "land_weather.gdshaderinc"
#include "land_cloud.gdshaderinc"

uniform float rock_slope = 0.7;
uniform vec2 world_mod = vec2(0.0);
uniform float side = 2.0;
uniform vec3 rock = vec3(0.3);
uniform vec3 litter = vec3(0.25, 0.15, 0.06);
uniform vec3 flower_colours[4];
// They go from here to the far end (carpet.rs: BITS)
uniform vec2 range = vec2(16.0, 24.0);

const int FLOWER = 0;
const int STONE = 1;
const int LEAF = 2;
const int TWIG = 3;

// Per vertex: VERTEX is the form round its foot; UV.x is 1 on a flower head; UV2 is (number, kind)
varying vec3 colour;
varying vec3 spot;
varying float head;
varying float low;

void vertex() {
	vec2 corner = MODEL_MATRIX[3].xz;
	vec2 w = corner + world_mod;
	int kind = int(UV2.y + 0.5);
	uint h = dot_lot(ivec3(ivec2(floor(w + 0.5)), int(UV2.x)), 43u);
	float u1 = unit(h), u2 = unit(h * 0x9E3779B1u), u3 = unit(h * 0x85EBCA77u), u4 = unit(h * 0xC2B2AE3Du);
	float u5 = unit(h * 0x27D4EB2Fu);
	vec2 root = corner + vec2(u1, u2) * side;
	vec2 ground = carpet_read(root);
	vec3 base = vec3(root.x, ground.x, root.y);
	vec3 at = vec3(root.x + world_mod.x, ground.x, root.y + world_mod.y);
	float away = length(base - CAMERA_POSITION_WORLD);
	float e = 0.5;
	float sx = carpet_read(root + vec2(e, 0.0)).x - carpet_read(root - vec2(e, 0.0)).x;
	float sz = carpet_read(root + vec2(0.0, e)).x - carpet_read(root - vec2(0.0, e)).x;
	vec3 up = normalize(vec3(-sx, 2.0 * e, -sz));
	float broad = fbm(at * 0.02, 4, 11u, 0.0), mid = fbm(at * 0.35, 4, 12u, 0.0);
	float grow = grass_here(broad, mid, up.y, rock_slope);
	float shade = carpet_shade(root);
	vec2 uv = carpet_uv(root);
	bool inside = all(greaterThan(uv, vec2(0.0))) && all(lessThan(uv, vec2(1.0)));
	// how many of this kind are here
	float want = 0.0;
	float size = 1.0;
	head = UV.x;
	low = clamp(VERTEX.y * 8.0, 0.0, 1.0);
	if (kind == FLOWER) {
		// patches of flowers, most of one colour
		float patch = smoothstep(0.05, 0.35, noise(vec3(at.x * 0.09, 3.0, at.z * 0.09), 71u) + 0.25 * noise(at * 0.5, 72u));
		want = patch * grow;
		size = 0.6 + 0.8 * u4;
		int pick = int(floor(4.0 * fract(0.5 + 1.3 * noise(vec3(at.x * 0.05, 7.0, at.z * 0.05), 73u) + 0.15 * u5)));
		colour = mix(grass_colour * 0.9, flower_colours[pick] * (0.85 + 0.3 * u5), head);
	} else if (kind == STONE) {
		// more where the grass is thin
		want = 0.06 + 0.4 * (1.0 - grow);
		size = 0.3 + 1.2 * u4 * u4;
		colour = rock * (1.0 + 0.5 * u5);
	} else if (kind == LEAF) {
		want = smoothstep(0.05, 0.5, shade);
		size = 0.7 + 0.6 * u4;
		colour = mix(litter, grass_dry, 0.5 * u5) * (0.7 + 0.5 * u4);
	} else {
		want = 0.7 * smoothstep(0.1, 0.6, shade);
		size = 0.6 + 0.8 * u4;
		colour = litter * vec3(0.55, 0.45, 0.4) * (0.8 + 0.4 * u5);
	}
	size *= 1.0 - smoothstep(range.x, range.y, away);
	if (u3 > want || size <= 0.0 || !inside) {
		VERTEX = vec3(0.0);
	} else {
		float turn = u5 * TAU;
		mat3 r = mat3(vec3(cos(turn), 0.0, sin(turn)), vec3(0.0, 1.0, 0.0), vec3(-sin(turn), 0.0, cos(turn)));
		vec3 v = r * VERTEX * size;
		vec3 nrm = r * NORMAL;
		if (kind == FLOWER) {
			// the stem bends in the wind
			float speed = length(land_wind.xy);
			vec2 way = speed > 0.01 ? land_wind.xy / speed : vec2(1.0, 0.0);
			float sway = min(speed * 0.02, 0.25) * (0.7 + 0.3 * sin(land_wind.w * (2.0 + u4) + u1 * TAU));
			float k = VERTEX.y / 0.36;
			v.xz += way * sway * k * k * 0.3 * size;
			// a little lower in tall grass
			v.y -= 0.03;
		} else {
			// it lies on the slope of the ground, and a little in it
			vec3 x = normalize(cross(up, vec3(0.0, 0.0, 1.0)));
			vec3 z = cross(x, up);
			mat3 tilt = mat3(x, up, z);
			v = tilt * v;
			nrm = tilt * nrm;
			v.y -= kind == STONE ? 0.35 * 0.06 * size : 0.005;
		}
		VERTEX = base + v - MODEL_MATRIX[3].xyz;
		spot = base + v + vec3(world_mod.x, 0.0, world_mod.y);
		NORMAL = normalize(nrm);
		colour *= 1.0 - 0.4 * shade;
	}
}

void fragment() {
	vec3 c = colour;
	float rough = head > 0.5 ? 0.5 : 0.8, spec = 0.3, bump = 0.0;
	if (head < 0.5) {
		c *= mix(0.6, 1.0, low);
	}
	weathered(c, rough, spec, bump, (INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz, spot);
	c *= 1.0 - 0.55 * cloud_shadow((INV_VIEW_MATRIX * vec4(VERTEX, 1.0)).xyz, land_sun.xyz) * land_sun.w;
	ALBEDO = clamp(c, vec3(0.0), vec3(1.0));
	ROUGHNESS = rough;
	SPECULAR = spec;
	BACKLIGHT = c * (head > 0.5 ? 0.6 : 0.3);
}
