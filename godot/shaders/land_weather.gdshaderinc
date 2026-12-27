// Weather on a surface: wet ground that shines, puddles with rings of rain, snow on flat places and on the tops of
// things, sand that blows along the ground (crates/stage/src/scene/land/fall.rs sets the globals).
// Include noise.gdshaderinc first. `n` is the normal and `p` the place, both in the world. `height` is the bump of
// the caller in metres: snow and water make it flat, and rain on water adds rings.
//   ground:  weathered_ground(albedo, roughness, specular, height, n, p);
//   things:  weathered(albedo, roughness, specular, height, n, p);
// It declares the globals below: a shader that includes it must not declare them again.

global uniform vec4 land_wind;             // wind x, z in m/s, gust, time in seconds
global uniform vec4 land_weather;          // wet ground, snow cover, dust, fog
global uniform vec4 land_fall;             // rain, snow, heat, lightning

// Rings where drops fall on water: a height in metres
float weather_rings(vec2 p, float t, float rain) {
	vec2 cell = floor(p * 3.0);
	float h = 0.0;
	for (int k = 0; k < 9; k++) {
		vec2 c = cell + vec2(float(k % 3 - 1), float(k / 3 - 1));
		uint s = dot_lot(ivec3(int(c.x), int(c.y), 0), 71u);
		float age = fract(t * 1.3 + unit(s * 0x85EBCA77u));
		// with less rain, fewer cells have a drop now
		if (unit(s * 0xC2B2AE3Du) > rain) { continue; }
		vec2 at = (c + vec2(unit(s), unit(s * 0x9E3779B1u))) / 3.0;
		float d = length(p - at), r = age * 0.3;
		h += sin(clamp((d - r) * 60.0, -PI, PI)) * (1.0 - age) * step(abs(d - r), 0.05);
	}
	return h * 0.002;
}

void weather_on(inout vec3 albedo, inout float roughness, inout float specular, inout float height, vec3 n, vec3 p, bool ground) {
	float wet = land_weather.x, snow = land_weather.y, dust = land_weather.z;
	if (wet + snow + dust < 0.004) { return; }
	float t = land_wind.w;
	float px = length(fwidth(p));
	float level = smoothstep(0.7, 0.96, n.y);
	if (wet > 0.0) {
		// water fills the small holes: darker, and smooth so it shines; more on flat places
		float k = wet * (0.55 + 0.45 * level);
		albedo *= mix(1.0, 0.42, k);
		roughness = mix(roughness, 0.3, k);
		specular = mix(specular, 0.5, k);
		if (ground) {
			// puddles in the low places of a flat ground: dark water that is a mirror
			float low = fbm(p * 0.09, 3, 41u, px * 0.09) + 0.35 * fbm(p * 0.7, 2, 42u, px * 0.7);
			float deep = 0.3 * wet - 0.5 - low;
			float pool = level * smoothstep(0.0, 0.03, deep);
			// mud round the edge
			albedo *= 1.0 - 0.3 * level * smoothstep(-0.1, 0.0, deep) * (1.0 - pool);
			albedo *= mix(1.0, 0.35, pool);
			roughness = mix(roughness, 0.02, pool);
			specular = mix(specular, 0.6, pool);
			float rings = pool > 0.0 && land_fall.x > 0.0 && px < 0.03 ? weather_rings(p.xz, t, land_fall.x) * (1.0 - smoothstep(0.01, 0.03, px)) : 0.0;
			height = mix(height, rings, pool);
		}
	}
	if (snow > 0.0) {
		// snow stays where the surface faces up; with little snow, only in patches
		float spots = fbm(p * 0.06, 3, 44u, px * 0.06) + 0.4 * fbm(p * 0.9, 3, 45u, px * 0.9);
		float lie = smoothstep(0.45, 0.8, n.y + 0.15 * spots + 0.4 * (snow - 0.5));
		lie *= smoothstep(-0.05, 0.1, snow - 0.55 + 0.6 * spots + 0.15 * n.y);
		vec3 white = vec3(0.84, 0.87, 0.93) * (0.94 + 0.12 * fbm(p * 4.0, 3, 46u, px * 4.0));
		albedo = mix(albedo, white, lie);
		roughness = mix(roughness, 0.8, lie);
		specular = mix(specular, 0.3, lie);
		height = mix(height, ground ? 0.03 * fbm(p * 1.2, 3, 47u, px * 1.2) : 0.0, lie);
	}
	if (dust > 0.0) {
		// a skin of dust on all that faces up
		vec3 sand = mix(albedo, vec3(0.62, 0.5, 0.36), 0.6) * 1.1;
		albedo = mix(albedo, sand, dust * 0.35 * level);
		if (ground && px < 0.3) {
			// streams of sand snake along the ground with the wind, fast
			vec2 w = land_wind.xy;
			float speed = max(length(w), 0.1);
			vec2 f = w / speed;
			vec2 a = vec2(dot(p.xz, f), dot(p.xz, vec2(-f.y, f.x)));
			vec3 q = vec3(a.x * 0.12 - t * speed * 0.12, a.y * 1.1, t * 0.4);
			q.y += 0.6 * noise(q * vec3(0.25, 0.1, 1.0), 48u);
			float stream = pow(1.0 - abs(noise(q, 49u)), 5.0) * smoothstep(0.0, 0.4, noise(q * vec3(0.3, 0.3, 1.0) + 9.0, 50u) + 0.2);
			float k = dust * level * stream * (1.0 - smoothstep(0.08, 0.3, px));
			albedo = mix(albedo, sand * 1.2, 0.7 * k);
			height *= 1.0 - k;
		}
	}
}

void weathered(inout vec3 albedo, inout float roughness, inout float specular, inout float height, vec3 n, vec3 p) {
	weather_on(albedo, roughness, specular, height, n, p, false);
}
void weathered_ground(inout vec3 albedo, inout float roughness, inout float specular, inout float height, vec3 n, vec3 p) {
	weather_on(albedo, roughness, specular, height, n, p, true);
}
