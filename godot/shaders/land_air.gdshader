// The air between the eyes and the land, over all the screen: brown air in a dust storm, a grey veil of far rain,
// and hot air that shimmers near the horizon (crates/stage/src/scene/land/fall.rs). Fog is the sky's work.
shader_type spatial;
render_mode unshaded, depth_draw_never, depth_test_disabled, cull_disabled, shadows_disabled, fog_disabled;

#include "noise.gdshaderinc"

global uniform vec4 land_wind;             // wind x, z, gust, time
global uniform vec4 land_weather;          // wet, snow cover, dust, fog
global uniform vec4 land_sun;              // to the sun, daylight
global uniform vec4 land_fall;             // rain, snow, heat, lightning

uniform vec3 dust_colour = vec3(0.55, 0.42, 0.28);
uniform vec3 rain_colour = vec3(0.45, 0.5, 0.55);
uniform sampler2D screen : hint_screen_texture, filter_linear, repeat_disable;
uniform sampler2D depth : hint_depth_texture, filter_nearest, repeat_disable;

void vertex() {
	POSITION = vec4(VERTEX.xy * 2.0, 1.0, 1.0);
}

// Metres to the thing at this point of the screen, and the direction (in the world) to it
float distance_at(vec2 uv, mat4 inv_proj, out vec3 way) {
	float d = texture(depth, uv).x;
	vec4 v = inv_proj * vec4(uv * 2.0 - 1.0, d, 1.0);
	v.xyz /= v.w;
	way = normalize(v.xyz);
	return d <= 1e-7 ? 1e6 : length(v.xyz);
}

void fragment() {
	float t = land_wind.w;
	float dust = land_weather.z, rain = land_fall.x, heat = land_fall.z;
	vec3 way;
	float dist = distance_at(SCREEN_UV, INV_PROJECTION_MATRIX, way);
	vec3 up = (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz;
	float rise = dot(way, up);
	vec2 uv = SCREEN_UV;
	if (heat > 0.0) {
		// hot air rises in thin waves; it bends the light of far things near the horizon only
		float k = heat * smoothstep(30.0, 300.0, dist) * (1.0 - smoothstep(0.0, 0.1, abs(rise)));
		vec2 a = SCREEN_UV * vec2(90.0, 260.0) * vec2(VIEWPORT_SIZE.x / VIEWPORT_SIZE.y, 1.0) / 1.6;
		vec2 wob = vec2(noise(vec3(a.x, a.y + t * 6.0, t * 1.3), 61u), noise(vec3(a.x * 0.7, a.y + t * 5.0, t * 1.1 + 4.0), 62u));
		uv += wob * k * vec2(0.002, 0.004);
	}
	vec3 c = textureLod(screen, uv, 0.0).rgb;
	float light = 0.2 + 0.8 * land_sun.w;
	// hot air near the horizon is pale
	if (heat > 0.0) {
		float k = heat * 0.25 * smoothstep(100.0, 2000.0, dist) * (1.0 - smoothstep(0.0, 0.15, abs(rise)));
		c = mix(c, vec3(0.85, 0.82, 0.75) * light, k);
	}
	// brown air: thick near the ground, less up high; it moves in clouds with the wind
	if (dust > 0.0) {
		float low = mix(1.0, 0.25, smoothstep(0.0, 0.35, rise));
		vec3 w = (INV_VIEW_MATRIX * vec4(way, 0.0)).xyz;
		float puff = 0.75 + 0.5 * noise(vec3(w.xz / max(abs(w.y), 0.05) * 0.4 - land_wind.xy * t * 0.02, t * 0.1), 63u);
		float k = 1.0 - exp(-min(dist, 4000.0) * 0.006 * dust * dust * low * puff);
		c = mix(c, dust_colour * light, k * (0.35 + 0.6 * dust));
	}
	// far rain is a grey veil; near it is drops
	if (rain > 0.0) {
		float k = (1.0 - exp(-min(dist, 6000.0) * 0.0015 * sqrt(rain))) * (1.0 - 0.5 * smoothstep(0.0, 0.5, rise));
		c = mix(c, rain_colour * light, k * 0.8);
	}
	ALBEDO = c;
	ALPHA = 1.0;
}
