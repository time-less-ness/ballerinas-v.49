// The wind over a land, one for all that it moves: grass, flowers, trees, snow, rain and sand.
// Four trains of sine waves of different length roll downwind. Their sum is the strength of the wind at a place, and
// with other phases its turn to the side. Where the tops meet there is a gust, and one can see it go over the field.
// The phases come from crates/core/src/weather/air.rs. All places `p` are x, z in the scene.
#ifndef LAND_WIND
#define LAND_WIND

global uniform vec4 land_wind;             // wind x, z in m/s (the mean), gust, clock in seconds (goes round at 3600)
global uniform vec4 land_roll;             // the phase of each train at the middle of the scene
global uniform vec4 land_way;              // the way of the trains x, z; the phases of the bend of their fronts
global uniform vec4 land_gone;             // metres that the air has gone x, z; the anchor x, z. Modulo 16800

// These must agree with air.rs: waves in radians each metre. The speeds there are 2, 2.4, 0.5 and 0.35 of the wind.
const vec4 WIND_WAVES = vec4(0.19, 0.071, 0.43, 1.1);
// How much each train adds, along the wind and across it (parts of the wind)
const vec4 WIND_ALONG = vec4(0.30, 0.40, 0.12, 0.06);
const vec4 WIND_ACROSS = vec4(0.16, 0.22, 0.10, 0.06);
const vec4 WIND_SHIFT = vec4(1.1, 2.3, 0.4, 4.0);
// Metres that one train moves a thing that floats: 1 / (waves * (speed - 1)), the sum of its pushes over time
const vec4 WIND_FLOAT = vec4(5.263, 10.06, -4.651, -1.399);

vec4 wind_trains(vec2 p) {
	float a = dot(p, land_way.xy), b = dot(p, vec2(-land_way.y, land_way.x));
	return land_roll + WIND_WAVES * a + vec4(1.4 * sin(b * 0.045 + land_way.z), 2.0 * sin(b * 0.027 + land_way.w), 0.08 * b, 0.35 * b);
}
float wind_rough() { return 0.5 + 0.6 * land_wind.z; }

// The wind at a place, x and z in m/s. Never quite still, never backwards.
vec2 wind_at(vec2 p) {
	vec4 w = wind_trains(p);
	float m = wind_rough();
	return land_wind.xy * (1.0 + m * dot(WIND_ALONG, sin(w))) + vec2(-land_wind.y, land_wind.x) * m * dot(WIND_ACROSS, sin(w + WIND_SHIFT));
}

vec2 wind_way() {
	float speed = length(land_wind.xy);
	return speed > 0.01 ? land_wind.xy / speed : land_way.xy;
}

// How far the gusts have pushed a thing that floats at a place away from the mean way of the air (x, y, z in metres).
// Its change over time is the wind of `wind_at`, less the mean.
vec3 wind_carry(vec2 p) {
	vec4 w = wind_trains(p);
	float m = wind_rough();
	vec2 f = wind_way();
	vec2 d = f * dot(WIND_ALONG * WIND_FLOAT, cos(w)) + vec2(-f.y, f.x) * dot(WIND_ACROSS * WIND_FLOAT, cos(w + WIND_SHIFT));
	return m * vec3(d.x, dot(vec4(0.5, 0.8, 0.25, 0.08), sin(w + 1.7)), d.y);
}

// A speed in radians each second that fits the clock: no jump when the clock goes round
float wind_beat(float speed) { return round(speed * 572.958) / 572.958; }

// How a blade bends: the angle of its top in radians, as x and z. In a lull it springs back a little past upright.
// `gust` is about 0 in a lull, 0.5 in the mean wind, 1 in a gust.
vec2 wind_bend(vec2 p, float phase, out float gust) {
	vec2 v = wind_at(p);
	float mean = length(land_wind.xy), speed = length(v);
	vec2 f = speed > 0.01 ? v / speed : land_way.xy;
	gust = 0.5 * speed / max(mean, 0.01);
	float along = -0.12 + 0.35 * gust + 0.85 * gust * gust;
	float flutter = sin(land_wind.w * wind_beat(3.1) + phase) * (0.05 + 0.08 * gust);
	return 1.5 * (1.0 - exp(-0.16 * mean)) * (f * along + vec2(-f.y, f.x) * flutter);
}

// A blade that bends to the angle `a` keeps its length: a point at the part `y` of it goes (to the side, up)
vec2 wind_arc(float a, float y) {
	if (abs(a) < 1e-3) { return vec2(0.5 * a * y * y, y); }
	return vec2((1.0 - cos(a * y)) / a, sin(a * y) / a);
}
#endif
