// The sea of a land (crates/stage/src/scene/land/water.rs) and its lakes (lake.rs): the colour of depth, waves
// that move, foam at the shore, and the sky in it. A lake is calm: small waves, no swell, little foam. Light goes through shallow water, so the sand under it shows.
shader_type spatial;
render_mode cull_disabled, depth_draw_always, diffuse_burley, specular_schlick_ggx;

#include "noise.gdshaderinc"

uniform vec3 deep = vec3(0.02, 0.06, 0.10);
uniform vec3 shallow = vec3(0.10, 0.30, 0.30);
// The place of the anchor in metres, modulo 4096, so the waves stay at their place on the land
uniform vec2 origin = vec2(0.0);
uniform float time = 0.0;
// 0 the sea, 1 a still lake
uniform float calm = 0.0;
uniform sampler2D depth_tex : hint_depth_texture, filter_nearest;
uniform sampler2D screen_tex : hint_screen_texture, filter_linear_mipmap;

varying vec2 at;
varying float far;

// Long waves that go to the shore, and short ones in all directions. The slope (x, z) of the surface.
vec2 waves(vec2 p, float px) {
	vec2 s = vec2(0.0);
	float t = time;
	// a few long waves, each with its own direction and speed (deep water: speed = sqrt(g L / 2 pi))
	for (int i = 0; i < 5; i++) {
		float a = 0.6 + float(i) * 1.7;
		vec2 d = vec2(cos(a), sin(a));
		float l = 14.0 / (1.0 + float(i) * 0.8), k = TAU / l;
		float fade = 1.0 - smoothstep(0.15 * l, 0.5 * l, px);
		float w = k * dot(p, d) - sqrt(9.8 * k) * t + float(i) * 1.3;
		s += d * (0.09 * l / 14.0) * k * cos(w) * fade * (1.0 - 0.9 * calm);
	}
	// small ripples from noise that moves
	float fade = 1.0 - smoothstep(0.05, 0.6, px);
	vec3 q = vec3(p * 0.9, t * 0.35);
	float e = 0.15;
	float n = fbm(q, 3, 41u, px);
	s += 0.35 * (1.0 - 0.5 * calm) * fade * vec2(fbm(q + vec3(e, 0.0, 0.0), 3, 41u, px) - n, fbm(q + vec3(0.0, e, 0.0), 3, 41u, px) - n) / e;
	return s;
}

void vertex() {
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz;
	at = w.xz + origin;
	far = length(VERTEX.xz);
	// a gentle swell near the eyes
	float near = (1.0 - smoothstep(60.0, 200.0, far)) * (1.0 - calm);
	VERTEX.y += near * 0.12 * (sin(at.x * 0.31 - time * 1.1) + sin(at.y * 0.23 + time * 0.8 + 1.7)) * 0.5;
}

void fragment() {
	float px = length(fwidth(at));
	vec2 s = waves(at, px);
	vec3 n = normalize(vec3(-s.x, 1.0, -s.y));
	NORMAL = normalize((VIEW_MATRIX * vec4(n, 0.0)).xyz);
	// how deep the water is along the ray: from the depth of what is behind it
	float d = texture(depth_tex, SCREEN_UV).r;
	vec4 back = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, d, 1.0);
	back.xyz /= back.w;
	float thick = max(-back.z + VERTEX.z, 0.0);
	// the depth under the surface is less than along the ray when one looks at a low angle
	float down = thick * clamp(abs(dot(normalize(VERTEX), (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz)), 0.05, 1.0);
	// what is under the water, a little moved by the waves, and gone in deep water
	vec2 bent = SCREEN_UV + s * 0.012 * clamp(down, 0.0, 1.0);
	float bd = texture(depth_tex, bent).r;
	vec4 b2 = INV_PROJECTION_MATRIX * vec4(bent * 2.0 - 1.0, bd, 1.0);
	b2.xyz /= b2.w;
	if (-b2.z < -VERTEX.z) bent = SCREEN_UV;   // a thing before the water: do not take its colour
	vec3 under = texture(screen_tex, bent).rgb;
	float clear = exp(-down * 0.55);
	vec3 body = mix(deep, shallow, exp(-down * 0.18));
	// foam where the water is thin, in lines that come to the shore
	float line = 0.5 + 0.5 * sin(down * 7.0 - time * 1.6 + 3.0 * noise(vec3(at * 0.15, time * 0.1), 43u));
	float foam = smoothstep(0.9, 0.0, down + 0.25 * noise(vec3(at * 1.3, time * 0.4), 44u)) * mix(0.55, 1.0, line);
	foam *= 1.0 - smoothstep(0.3, 2.0, px);
	foam = clamp(foam * (1.0 - 0.8 * calm), 0.0, 1.0);
	ALBEDO = mix(body * (1.0 - clear), vec3(0.85, 0.9, 0.92), foam);
	EMISSION = under * clear * (1.0 - foam) * 0.85;
	ROUGHNESS = mix(0.06 + 0.25 * smoothstep(1.0, 40.0, px), 0.8, foam);
	METALLIC = 0.0;
	SPECULAR = 0.5;
	ALPHA = 1.0;
}
