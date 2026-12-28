// The ground of a land. The biome (crates/core/src/biome.rs, colours in land/soil.rs) gives the materials:
// grass (wet and dry), bare earth, sand, rock, snow. They make patches by slope, height and noise, as in nature:
// meadows with bare spots, dry grass and earth in a savanna, sand and ripples in a desert, sand at the sea.
shader_type spatial;
render_mode diffuse_burley;

#include "noise.gdshaderinc"
#include "meadow.gdshaderinc"
#include "land_weather.gdshaderinc"
#include "land_cloud.gdshaderinc"

// The grass colour of most of the land, and the rock
uniform vec3 soil = vec3(0.2, 0.3, 0.1);
uniform vec3 rock = vec3(0.3);
// The cosine of the slope where rock begins
uniform float rock_slope = 0.7;
// Layers of rock for each metre of height
uniform float layers = 0.0;
uniform float layer_contrast = 0.0;
uniform float scree = 0.0;
// UV: the corner of the tile, in metres, modulo 4096. UV2: from this distance to that one, the tile goes to the
// form of the coarser one (ground.rs: morph). Both are the same at all points of a tile.

// ---- the biome: colours and amounts, 0 to 1
uniform vec3 lush = vec3(0.10, 0.16, 0.06);       // grass where it is wet (the planet's `low`)
uniform vec3 dry_grass = vec3(0.25, 0.22, 0.10);  // grass where it is dry (the planet's `middle`)
uniform vec3 dirt = vec3(0.14, 0.10, 0.07);
uniform vec3 sand_colour = vec3(0.50, 0.42, 0.30);
uniform float wetness = 0.55;                         // 0 desert, 1 swamp
uniform float desert = 0.0;
uniform float snow_part = 0.0;
uniform float cold = 0.0;
uniform float bare = 0.0;                         // little soil: more earth and stones
uniform float sea_level = -1e9;                   // the height of the water; very low: no sea
// Lakes (crates/stage/src/scene/land/lake.rs): x, z in the scene, the radius of the water disc, the level
uniform vec4 lakes[16];
uniform int lake_count = 0;

// CUSTOM0: height and normal (x, z) of the coarser tile. Near the distance where the tiles change, a tile has
// exactly the form of the coarser one, so the change does not show.
uniform vec3 eye = vec3(0.0);              // x, z of the eyes in the scene, and their height over the ground
// Far woods: past the last trees (2 km, crates/stage/src/scene/land/plants.rs) they are a colour on the ground.
// CUSTOM0.w is how much of the place is woods.
uniform bool woods_on = false;
uniform vec3 wood_colour = vec3(0.1, 0.2, 0.05);

varying vec3 at;
varying vec3 up;
varying float wood;
varying vec2 scene_xz;

void vertex() {
	vec2 tile_corner = UV, morph = UV2;
	vec2 flat_way = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xz - eye.xy;
	float k = clamp((length(vec3(flat_way, eye.z)) - morph.x) / (morph.y - morph.x), 0.0, 1.0);
	VERTEX.y = mix(VERTEX.y, CUSTOM0.x, k);
	NORMAL = normalize(mix(NORMAL, vec3(CUSTOM0.y, sqrt(max(1.0 - dot(CUSTOM0.yz, CUSTOM0.yz), 0.0)), CUSTOM0.z), k));
	at = VERTEX + vec3(tile_corner.x, 0.0, tile_corner.y);
	wood = CUSTOM0.w;
	up = NORMAL;
	scene_xz = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xz;
}

// Grass: patches of lush and dry, short strokes of light and dark, a few flowers of colour far away
vec3 ground_grass(float broad, float mid, float fine, float px) {
	float big = fbm(at * 0.004, 3, 14u, px * 0.004);
	float dry = clamp(1.0 - wetness + 0.9 * big + 0.55 * broad + 0.35 * mid, 0.0, 1.0);
	vec3 g = mix(lush, dry_grass, smoothstep(0.25, 0.85, dry));
	// cold: brown and grey-green, as tundra
	g = mix(g, mix(dry_grass, rock, 0.35) * vec3(0.95, 0.9, 0.8), cold * 0.6);
	g *= 0.78 + 0.45 * broad + 0.45 * mid + 0.55 * fine;
	// clumps: darker hollows between tufts
	if (px < 0.25) {
		float tuft = cells(at * vec3(3.0, 3.0, 3.0), 31u).x;
		g *= mix(1.0, 0.75 + 0.4 * smoothstep(0.1, 0.6, tuft), 1.0 - smoothstep(0.05, 0.25, px));
	}
	return g;
}

void fragment() {
	float px = length(fwidth(at));
	vec3 n = normalize(up);
	float broad = fbm(at * 0.02, 4, 11u, px * 0.02), mid = fbm(at * 0.35, 4, 12u, px * 0.35), fine = fbm(at * 5.0, 5, 13u, px * 5.0);
	float big = fbm(at * 0.004, 3, 14u, px * 0.004);
	float over = at.y - sea_level;
	float steep = smoothstep(rock_slope + 0.10, rock_slope - 0.06, n.y + 0.20 * mid + 0.06 * fine);
	float height = 0.05 * fine + 0.10 * mid;

	// ---- the materials
	vec3 g = ground_grass(broad, mid, fine, px);
	vec3 earth = dirt * (0.8 + 0.5 * mid + 0.4 * fine);
	vec3 grit = sand_colour * (0.88 + 0.18 * broad + 0.12 * mid + 0.10 * fine);
	// the carpet (meadow.gdshaderinc): near, the ground is in the shade of the blades; far, it has their colour
	float meadow = grass_here(broad, mid, n.y, rock_slope);
	float under = carpet_fade(length(VERTEX));
	g = mix(g, grass_tone(at, broad, mid) * mix(0.95 + 0.25 * fine, 0.3, under), smoothstep(0.0, 0.45, meadow) * (1.0 - desert));
	float bed = layers > 0.0 ? sin((at.y + 1.5 * mid + 6.0 * broad) * layers * TAU) : 0.0;
	vec3 stone = rock * (0.85 + 0.35 * mid + 0.55 * fine + 0.30 * layer_contrast * bed);

	// ---- where each one is
	// bare earth: dry places, worn spots, the foot of slopes, and more where the soil is thin
	float earth_part = smoothstep(0.22, 0.42, mid - 0.5 * broad + 0.35 * (1.0 - wetness) + 0.3 * bare - 0.15);
	earth_part = max(earth_part, smoothstep(0.92, 0.80, n.y) * 0.7);
	vec3 c = mix(g, earth, earth_part * (1.0 - desert));
	// desert: sand on flat ground, with ripples; dry grass and earth only in hollows
	float sandy = desert * smoothstep(-0.25, 0.15, broad * 0.6 + big + 0.35 * desert - 0.1);
	if (desert > 0.0 && px < 0.5) {
		float r = sin(dot(at.xz, vec2(0.83, 0.55)) * 5.5 + 7.0 * mid);
		height += 0.025 * r * sandy * (1.0 - smoothstep(0.1, 0.5, px));
		grit *= 1.0 + 0.04 * r;
	}
	c = mix(c, grit, sandy);
	// under trees: fallen leaves, dark earth and moss
	float litter = smoothstep(0.35, 0.85, wood + 0.2 * mid) * (1.0 - smoothstep(300.0, 900.0, length(VERTEX))) * (1.0 - desert);
	c = mix(c, mix(earth * 0.75, lush * 0.8, 0.35 + 0.3 * fine), 0.55 * litter);
	// the shore: sand up to a few metres over the sea, wet and dark at the water
	float beach = smoothstep(2.6, 0.8, over + 1.2 * mid + 0.4 * broad);
	c = mix(c, grit * mix(0.62, 1.0, smoothstep(0.0, 0.5, over)), beach);
	// the shore of a lake: dark wet mud at the water, a band that is not even
	for (int i = 0; i < lake_count; i++) {
		vec4 l = lakes[i];
		if (distance(scene_xz, l.xy) < l.z) {
			float wet_mud = smoothstep(1.4, 0.15, at.y - l.w + 0.5 * mid + 0.3 * broad);
			c = mix(c, mix(earth * 0.5, lush * 0.6, 0.3 + 0.3 * fine), 0.85 * wet_mud);
		}
	}
	// rock on steep places, with layers and cracks
	c = mix(c, stone, steep);
	// snow: on flat places first, in drifts; a little where it is only cold
	float white = clamp(snow_part * 1.3 + 0.25 * cold - 0.2, 0.0, 1.0);
	float drift = smoothstep(0.45, 0.6, white + 0.35 * broad + 0.2 * mid - 0.5 * steep);
	c = mix(c, vec3(0.82, 0.86, 0.90) * (0.92 + 0.1 * fine), drift);
	height *= 1.0 - 0.7 * drift;

	// loose stones below steep places
	float gravel = scree * smoothstep(0.10, 0.0, abs(n.y - rock_slope - 0.08)) + (0.25 + 0.4 * bare) * smoothstep(0.15, 0.4, mid);
	gravel *= 1.0 - drift;
	if (px < 0.12 && gravel > 0.02) {
		vec2 d = cells(at * 7.0, 21u);
		float piece = smoothstep(0.42, 0.25, d.x) * gravel * (1.0 - smoothstep(0.03, 0.12, px));
		c = mix(c, rock * 1.25, clamp(piece, 0.0, 1.0));
		height += 0.03 * piece;
	}
	// dark soil, old leaves and moss at the feet of trees and bushes
	float shade = carpet_shade(scene_xz);
	c = mix(c, mix(earth * 0.55, grass_colour * 0.6, 0.4 + 0.4 * mid), 0.6 * shade) * (1.0 - 0.45 * shade);
	// the trees fade out from 1.5 to 2 km, and their colour comes in on the ground: lumps of crowns in shade
	if (woods_on) {
		float far = smoothstep(900.0, 1900.0, length(VERTEX));
		float k = 0.85 * smoothstep(0.15, 0.6, wood + 0.25 * mid) * far;
		c = mix(c, wood_colour * (0.55 + 0.35 * broad + 0.45 * mid), k);
		height *= 1.0 - k;
	}
	float rough = 0.95, spec = 0.25;
	weathered_ground(c, rough, spec, height, n, at);
	NORMAL = bumped(NORMAL, VERTEX, height);
	// the shadows of the clouds
	c *= 1.0 - 0.55 * cloud_shadow((INV_VIEW_MATRIX * vec4(VERTEX, 1.0)).xyz, land_sun.xyz) * land_sun.w;
	ALBEDO = clamp(c, vec3(0.0), vec3(1.0));
	ROUGHNESS = mix(rough, 0.5, beach * smoothstep(0.6, 0.0, over));
	SPECULAR = spec;
}
