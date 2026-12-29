// The clouds over a land, over all the screen. A ray goes from the bottom to the top of the clouds in a few steps. It stops at the ground (the depth texture), so a hill can go into a low cloud, and from
// over the clouds the ground is under them. crates/stage/src/scene/land/sky.rs sets all.
shader_type spatial;
render_mode unshaded, cull_disabled, depth_test_disabled, depth_draw_never, blend_premul_alpha, fog_disabled, shadows_disabled;

#include "land_cloud.gdshaderinc"

uniform sampler2D depth : hint_depth_texture, filter_nearest;
// y of the top of the highest cloud
uniform float top = 2000.0;
// 0 thin white, 1 storm
uniform float dark = 0.0;
// 0 heaps (cumulus), 1 a flat sheet
uniform float sheet = 0.0;
uniform vec3 sun_dir = vec3(0.0, 1.0, 0.0);
// The light of the sun (or moon) on the clouds, the light from the sky over them and from the ground under them
uniform vec3 sun_light = vec3(1.0);
uniform vec3 sky_light = vec3(0.5, 0.6, 0.8);
uniform vec3 ground_light = vec3(0.3);
// Far clouds go into the air of the horizon
uniform vec3 haze = vec3(0.7, 0.8, 0.9);
uniform float haze_far = 30000.0;
uniform float far = 30000.0;
uniform float flash = 0.0;

void vertex() {
	POSITION = vec4(VERTEX.xy * 2.0, 1.0, 1.0);
}

void fragment() {
	vec3 ro = CAMERA_POSITION_WORLD;
	float z = texture(depth, SCREEN_UV).r;
	vec4 v = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, z, 1.0);
	vec4 w = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, 0.5, 1.0);
	vec3 rd = normalize(mat3(INV_VIEW_MATRIX) * (w.xyz / w.w));
	float scene = z <= 1e-7 ? 1e12 : length(v.xyz / v.w);
	float base = land_cloud.y, cover = land_cloud.w;
	float t0, t1;
	if (abs(rd.y) < 1e-5) {
		if (ro.y < base || ro.y > top) { discard; }
		t0 = 0.0; t1 = far;
	} else {
		float a = (base - ro.y) / rd.y, b = (top - ro.y) / rd.y;
		t0 = max(min(a, b), 0.0);
		t1 = min(max(a, b), min(scene, far));
	}
	if (t1 <= t0) { discard; }
	// more steps on a long way through the clouds (near the horizon), so that far clouds have no stripes
	int steps = int(clamp((t1 - t0) / 160.0, 8.0, 28.0));
	float dt = (t1 - t0) / float(steps);
	float jitter = cl_hash(FRAGCOORD.xy);
	float thick = top - base;
	// how much the light goes through: thin clouds are white, storm clouds are dark
	float sigma = mix(0.005, 0.008, dark);
	float mu = dot(rd, sun_dir);
	float phase = 0.8 + 1.6 * pow(max(mu, 0.0), 12.0) + 0.2 * mu;
	vec3 sum = vec3(0.0);
	float through = 1.0, first = -1.0;
	for (int i = 0; i < steps; i++) {
		float t = t0 + (float(i) + jitter) * dt;
		vec3 p = ro + rd * t;
		float h = clamp((p.y - base) / thick, 0.0, 1.0);
		vec2 at = p.xz + land_cloud.xz;
		float field = cl_field(at);
		float m = cl_mass(field, cover);
		if (m <= 0.001) { continue; }
		// heaps: round puffs on the tops and the sides; a sheet: soft waves
		vec2 q = at / 240.0;
		float puff = cl_noise(q + h * 1.7) * 0.6 + cl_noise(q * 2.7 + 7.0 - h * 2.0) * 0.3 + cl_noise(q * 7.1 + 3.0) * 0.1;
		// a heap is a round hill: high in the middle of a cloud, low at its edge
		float edge = mix(0.66, 0.22, cover);
		float dome = smoothstep(edge, edge + 0.3, field) * (0.75 + 0.25 * cl_noise(q * 0.34 + 5.0));
		float column = mix(dome * (0.8 + 0.3 * puff), m * (0.8 + 0.2 * puff), sheet);
		float floor_h = 0.05 * (1.0 - m) * (1.0 - sheet);
		float d = smoothstep(0.0, 0.04, column - h) * smoothstep(floor_h, floor_h + 0.03, h);
		d *= mix(smoothstep(0.32, 0.5, puff + 0.45 * m), 1.0, sheet);
		if (d <= 0.001) { continue; }
		if (first < 0.0) { first = t; }
		// the cloud between this point and the sun makes the bottom and the far side dark
		float over = max(column - h, 0.0) * thick / max(sun_dir.y, 0.25);
		// more cloud on the side of the sun: this side is in shade
		vec2 ts = (at + sun_dir.xz * 350.0) / 1500.0;
		float toward = cl_mass(field + 0.5 * (cl_noise(ts) - cl_noise(at / 1500.0)) * 0.7, cover) - m;
		float lit = exp(-over * sigma * 0.5) * clamp(1.0 - 1.2 * toward * (1.0 - sheet), 0.25, 1.3);
		vec3 amb = mix(ground_light, sky_light, smoothstep(0.0, 0.8, h)) * 0.8;
		// the bottom of a sheet or a storm has lumps of light and dark
		float lumps = mix(1.0, 0.7 + 0.6 * puff, max(sheet, dark) * (1.0 - h));
		vec3 c = (sun_light * lit * phase + amb) * mix(1.0, 0.3, dark * (1.0 - 0.5 * h)) * lumps + vec3(0.9, 0.92, 1.0) * flash * (1.0 - h * 0.5);
		float a = 1.0 - exp(-d * sigma * dt * 2.5);
		sum += c * a * through;
		through *= 1.0 - a;
		if (through < 0.02) { break; }
	}
	if (first < 0.0) { discard; }
	float alpha = 1.0 - through;
	float air = 1.0 - exp(-first / haze_far);
	sum = mix(sum, haze * alpha, air);
	float fade = 1.0 - smoothstep(0.65 * far, far, first);
	ALBEDO = sum * fade;
	ALPHA = alpha * fade;
}
