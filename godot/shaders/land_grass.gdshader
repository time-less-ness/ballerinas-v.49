// Blades of grass near the eyes (crates/stage/src/scene/land/carpet.rs). A patch is a square of cells of 1 m; each
// blade has a number, and its place, form and colour come from that number and its cell on the land. So the same
// place has the same grass. Far, fewer and wider blades; at the end they go into the ground, which has their colour.
shader_type spatial;
render_mode cull_disabled, diffuse_lambert, specular_disabled;

#include "noise.gdshaderinc"
#include "meadow.gdshaderinc"
#include "land_weather.gdshaderinc"
#include "land_cloud.gdshaderinc"

uniform float rock_slope = 0.7;
// The anchor modulo 4096: a place in the scene plus this is `at` of ground.gdshader
uniform vec2 world_mod = vec2(0.0);
// Blades in each cell of 1 m, when all are there
uniform float blades = 160.0;
// Up to this distance all blades are there; past it, fewer with the square of the distance (carpet.rs: FULL)
uniform float full = 5.0;

// Per vertex: VERTEX is the middle of the cell in the patch, UV is (across -1 to 1, along 0 to 1), UV2.x the number
varying float along;
varying vec3 tone;
varying float dry_tip;
varying float shade;
varying vec3 spot;

void vertex() {
	vec3 cell_mid = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	vec2 w = cell_mid.xz + world_mod;
	ivec2 cell = ivec2(floor(w));
	float n = UV2.x;
	uint h = dot_lot(ivec3(cell, int(n)), 41u);
	float u1 = unit(h), u2 = unit(h * 0x9E3779B1u), u3 = unit(h * 0x85EBCA77u), u4 = unit(h * 0xC2B2AE3Du);
	float u5 = unit(h * 0x27D4EB2Fu), u6 = unit(h * 0x165667B1u), u7 = unit(h * 0xD3A2646Cu);
	vec2 root = floor(w) - world_mod + vec2(u1, u2);
	vec2 uv = carpet_uv(root);
	vec2 ground = carpet_read(root);
	vec3 base = vec3(root.x, ground.x, root.y);
	float away = length(base - CAMERA_POSITION_WORLD);
	// fewer blades far away, and they are wider, so the grass covers the same part of the ground
	float part = min(1.0, full * full / max(away * away, 1e-4));
	float fade = carpet_fade(away);
	along = 0.0;
	VERTEX = vec3(0.0);
	if ((n + 0.5) / blades <= part && fade > 0.0 && all(greaterThan(uv, vec2(0.0))) && all(lessThan(uv, vec2(1.0)))) {
		// the slope from the map
		float e = 0.5;
		float sx = carpet_read(root + vec2(e, 0.0)).x - ground.x;
		float sz = carpet_read(root + vec2(0.0, e)).x - ground.x;
		vec3 up = normalize(vec3(-sx, e, -sz));
		vec3 at = vec3(root.x + world_mod.x, ground.x, root.y + world_mod.y);
		// the noises of ground.gdshader, with fewer steps: the last ones are too small to change the grass
		float broad = fbm(at * 0.02, 3, 11u, 0.0), mid = fbm(at * 0.35, 3, 12u, 0.0);
		float grow = grass_here(broad, mid, up.y, rock_slope);
		if (u3 * u3 <= grow * 1.3) {
			float t = UV.y;
			along = t;
			// tufts: tall in some places, short in others
			float tall = 0.45 + 0.9 * smoothstep(-0.25, 0.35, noise(vec3(at.x * 0.3, 0.0, at.z * 0.3), 51u) + 0.3 * broad);
			float height = 0.32 * tall * (0.4 + 0.9 * u4 * u4 + 0.2 * u4) * fade * smoothstep(0.0, 0.5, grow) * (0.6 + 0.4 * grass_amount) * (1.0 - 0.5 * land_weather.y);
			float wide = (0.005 + 0.009 * u5) * min(sqrt(1.0 / part), 7.0);
			float turn = u6 * TAU;
			vec3 side = vec3(cos(turn), 0.0, sin(turn));
			// it leans to its own side, and the wind bends it with gusts that go over the field
			vec2 lean = vec2(cos(u7 * TAU), sin(u7 * TAU)) * (0.15 + 0.45 * u5);
			float time = land_wind.w;
			float speed = length(land_wind.xy);
			vec2 way = speed > 0.01 ? land_wind.xy / speed : vec2(1.0, 0.0);
			float gust = 0.5 + 0.5 * noise(vec3(w * 0.12 - way * time * speed * 0.12, time * 0.15), 61u);
			float strong = min(speed * 0.07, 0.8) * (0.55 + 0.9 * gust * (0.5 + land_wind.z));
			vec2 bend = lean + way * strong + way * 0.06 * sin(time * (2.5 + u4) + u1 * TAU) * (0.3 + strong);
			// a curve: the top goes over most; it keeps about its length
			float k = t * t;
			vec3 p = base + up * height * t * (1.0 - 0.25 * k * dot(bend, bend)) + vec3(bend.x, 0.0, bend.y) * height * k;
			p.y -= 0.04;
			p += side * UV.x * wide * (1.0 - pow(t, 1.4));
			VERTEX = p - MODEL_MATRIX[3].xyz;
			spot = p + vec3(world_mod.x, 0.0, world_mod.y);
			// the normal: across the blade, round a little, and near the normal of the ground, so it looks soft
			vec3 tangent = normalize(up + 2.0 * vec3(bend.x, 0.0, bend.y) * t);
			vec3 face = normalize(cross(side, tangent));
			NORMAL = normalize(mix(face + side * UV.x * 0.4, up, 0.75));
			tone = mix(grass_tone(at, broad, mid), grass_dry, 0.35 * u7 * u7) * (0.7 + 0.5 * u1);
			dry_tip = u2 * u2;
			shade = carpet_shade(root);
		}
	}
}

void fragment() {
	// the colour of the top, with some dry tops; wet or under snow (land_weather.gdshaderinc)
	vec3 c = mix(tone * 1.1, grass_dry * 1.25, dry_tip * smoothstep(0.55, 1.0, along));
	float rough = 0.65, spec = 0.3, bump = 0.0;
	weathered(c, rough, spec, bump, vec3(0.0, 1.0, 0.0), spot);
	// dark at the root, in the shade of the others
	c *= mix(vec3(0.38, 0.33, 0.2), vec3(1.0), smoothstep(0.0, 0.8, along));
	c *= 1.0 - 0.45 * shade;
	c *= 1.0 - 0.55 * cloud_shadow((INV_VIEW_MATRIX * vec4(VERTEX, 1.0)).xyz, land_sun.xyz) * land_sun.w;
	ALBEDO = clamp(c, vec3(0.0), vec3(1.0));
	AO = mix(0.35, 1.0, along);
	AO_LIGHT_AFFECT = 0.35;
	ROUGHNESS = rough;
	SPECULAR = spec;
	BACKLIGHT = c * 0.7;
}
