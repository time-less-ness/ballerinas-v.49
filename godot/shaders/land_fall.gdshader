// What falls and blows round the eyes: rain, snow, sand, and the dust of a whirl (crates/stage/src/scene/land/fall.rs).
// The mesh is only quads; each quad is one drop. Its place is a function of its lot and the clock, so there is
// no state, and the same time gives the same picture. A drop lives in a box round the eyes: when it goes out of one
// side, it comes in at the other.
shader_type spatial;
render_mode unshaded, blend_mix, depth_draw_never, cull_disabled, world_vertex_coords, shadows_disabled;

#include "noise.gdshaderinc"

global uniform vec4 land_wind;             // wind x, z in m/s, gust, time in seconds
global uniform vec4 land_sun;              // to the sun, daylight

const int RAIN = 0;
const int SNOW = 1;
const int SAND = 2;
const int WHIRL = 3;

uniform int mode = 0;
uniform uint lot = 0u;
// The part of the drops that is there, 0 to 1
uniform float amount = 0.0;
// Half the side of the box, and its height
uniform float reach = 20.0;
uniform float tall = 16.0;
// Metres each second down
uniform float speed = 8.0;
// The width of a drop in metres, and how strong it is
uniform float thick = 0.002;
uniform float strong = 0.3;
// Seconds that the eye sees a drop as one line
uniform float streak = 0.06;
uniform vec3 colour = vec3(0.7, 0.75, 0.8);
// The height of the ground under the eyes (sand goes along it)
uniform float ground = 0.0;
// A whirl: its foot (x, y, z) and how much it is there; its height and width
instance uniform vec4 whirl = vec4(0.0);
uniform vec2 whirl_size = vec2(28.0, 2.0);

uniform sampler2D depth : hint_depth_texture, filter_nearest;

varying vec2 q;
varying float see;
varying float soft;

vec4 lots(int id, uint s) {
	uint h = dot_lot(ivec3(id, 0, 0), s);
	return vec4(unit(h), unit(h * 0x9E3779B1u), unit(h * 0x85EBCA77u), unit(h * 0xC2B2AE3Du));
}

// Into the box round the eyes
vec3 boxed(vec3 p, vec3 eye, vec3 size) {
	return eye + mod(p - eye + 0.5 * size, size) - 0.5 * size;
}

void vertex() {
	int id = VERTEX_ID / 4, c = VERTEX_ID % 4;
	q = vec2(float(c & 1), float(c >> 1));
	vec4 r = lots(id, lot), r2 = lots(id, lot ^ 0x5bd1e995u);
	vec3 eye = CAMERA_POSITION_WORLD;
	float t = land_wind.w;
	vec2 wind = land_wind.xy;
	vec3 right = INV_VIEW_MATRIX[0].xyz, up = INV_VIEW_MATRIX[1].xyz;
	// one pixel at one metre, in metres
	float pixel = 2.0 / (PROJECTION_MATRIX[1][1] * VIEWPORT_SIZE.y);
	vec3 p;
	vec3 along = vec3(0.0);                // a line: its direction and length; else a round flake
	float size = thick, fade = 1.0;
	if (mode == RAIN || mode == SNOW) {
		vec3 box = vec3(2.0 * reach, tall, 2.0 * reach);
		float fall = speed * (0.8 + 0.4 * r2.x);
		vec3 v = vec3(wind.x, -fall, wind.y) * vec3(0.9 + 0.2 * r2.y, 1.0, 0.9 + 0.2 * r2.y);
		p = r.xyz * box + v * t;
		if (mode == SNOW) {
			// flakes swirl: each on its own small circle, and all in slow eddies of the wind
			float ph = r2.z * TAU, w = 0.8 + 0.8 * r2.w;
			p += 0.35 * vec3(sin(t * w + ph), 0.3 * sin(t * 1.7 * w + 2.0 * ph), cos(t * 0.9 * w + ph));
			vec3 e = p * 0.12 + vec3(0.0, t * 0.15, 0.0);
			p += (1.0 + land_wind.z) * vec3(noise(e, 3u), 0.3 * noise(e, 4u), noise(e, 5u)) * 1.5;
			size = thick * (0.6 + 0.8 * r2.x);
		} else {
			along = v * streak;
		}
		p = boxed(p, eye, box);
		vec3 d = p - eye;
		fade = (1.0 - smoothstep(0.75, 1.0, max(abs(d.x), abs(d.z)) / reach)) * (1.0 - smoothstep(0.7, 1.0, abs(d.y) * 2.0 / tall));
	} else if (mode == SAND) {
		// grains hop low along the ground, fast; a few are soft clouds of dust, higher and slower
		vec3 box = vec3(2.0 * reach, 1.0, 2.0 * reach);
		bool cloud = r2.w < 0.03;
		float gust = 1.0 + land_wind.z * 0.5 * sin(t * 0.7 + r.x * 3.0);
		vec3 v = vec3(wind.x, 0.0, wind.y) * (cloud ? 0.7 : 1.1) * (0.8 + 0.4 * r2.x);
		p = boxed(vec3(r.x * box.x, 0.0, r.z * box.z) + v * t * gust, eye, box);
		float hop = fract(t * (1.2 + r2.y) + r.y);
		p.y = ground + (cloud ? 0.5 + 6.0 * r.y * r.y : 1.8 * r.y * r.y + 0.25 * sin(PI * hop));
		// the ground is not flat: away from the eyes it can be higher or lower
		vec3 d = p - eye;
		fade = 1.0 - smoothstep(0.7, 1.0, length(d.xz) / reach);
		if (cloud) {
			size = 1.5 + 3.5 * r2.z;
		} else {
			along = v * streak * 1.5;
		}
	} else {
		// WHIRL: dust goes round and up in a column that leans with the wind
		float h = r.y * r.y * whirl_size.x, k = h / whirl_size.x;
		float wide = whirl_size.y * (0.6 + 2.5 * k * k) * (0.7 + 0.6 * r2.x);
		float a = r.x * TAU + t * 4.0 / (0.4 + 0.3 * wide) + 0.3 * h;
		p = whirl.xyz + vec3(cos(a) * wide, h, sin(a) * wide) + vec3(wind.x, 0.0, wind.y) * 0.04 * h * h / whirl_size.x;
		p.xz += 0.5 * whirl_size.y * vec2(sin(t * 0.8 + h * 0.2), cos(t * 0.6 + h * 0.25));
		size = whirl_size.y * (0.5 + 1.2 * k) * (0.6 + 0.8 * r2.z);
		fade = whirl.w * (1.0 - k) * (1.0 - k) * smoothstep(0.0, 0.08, k + 0.04);
	}
	vec3 to = p - eye;
	float dist = length(to);
	// a drop thinner than a pixel is a pixel, but fainter (less than true: else fine rain is not seen)
	float w = max(size, 1.2 * pixel * dist);
	see = fade * float(r.w < amount) * sqrt(size / w) * smoothstep(0.5, 2.5, dist);
	soft = (mode == SAND && along == vec3(0.0)) || mode == WHIRL ? 1.0 : 0.0;
	if (along != vec3(0.0)) {
		vec3 side = normalize(cross(along, to));
		float l = max(length(along), 3.0 * pixel * dist);
		p += normalize(along) * (q.y - 0.5) * l + side * (q.x - 0.5) * w;
	} else {
		p += (right * (q.x - 0.5) + up * (q.y - 0.5)) * w;
	}
	VERTEX = see > 0.002 ? p : eye - vec3(0.0, 1e4, 0.0);
}

void fragment() {
	vec2 o = q * 2.0 - 1.0;
	float a;
	if (mode == RAIN || (mode == SAND && soft < 0.5)) {
		// a line: sharp across, soft at its ends
		a = (1.0 - o.x * o.x) * (1.0 - o.y * o.y);
	} else {
		a = max(1.0 - dot(o, o), 0.0);
		a = soft > 0.5 ? a * a : smoothstep(0.0, 0.6, a);
	}
	float light = 0.25 + 0.75 * land_sun.w;
	vec3 c = colour * light;
	if (soft > 0.5) {
		// a cloud of dust goes softly into the ground and into things in front of it
		float d = texture(depth, SCREEN_UV).x;
		vec4 v = INV_PROJECTION_MATRIX * vec4(SCREEN_UV * 2.0 - 1.0, d, 1.0);
		float behind = VERTEX.z - v.z / v.w;
		a *= clamp(behind / 1.5, 0.0, 1.0);
		c *= 0.85 + 0.25 * o.y;
	}
	ALBEDO = c;
	ALPHA = clamp(a * see * strong, 0.0, 1.0);
}
