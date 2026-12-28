// All gas and all stars that are too far to be points: the disc of the galaxy, and up to 48 clouds. It marches a ray
// for each pixel, at half size (crates/stage/src/scene/space/glow.rs). Lengths: thousands of light years.
shader_type canvas_item;
render_mode unshaded, blend_disabled;

uniform sampler2D arms : filter_linear, repeat_disable;     // all stars, young stars, dust, pink gas
uniform sampler3D mist : filter_linear, repeat_enable;
// a galaxy drawn from a picture (crates/core/src/space/map.rs): its colours, and 1 (0: the galaxy of the formula)
uniform sampler2D map_tint : filter_linear, repeat_disable;
uniform float drawn = 0.0;
uniform vec3 eye;                                           // from the centre of the galaxy, z up
uniform vec3 right;
uniform vec3 up;
uniform vec3 back;
uniform vec2 slope;                                         // of the corner of the window
uniform float power = 1.0;
uniform int clouds = 0;
uniform float view = 1.0;                                   // how wide the view is, in thousands of light years
// The clouds come from `Gas` in crates/core/src/space/gas.rs. Lengths: radii of the cloud.
uniform vec4 cloud_at[48];                                  // from the eye, and how much of it is there
uniform vec4 cloud_x[48];                                   // the sides of the cloud in the galaxy, and its form
uniform vec4 cloud_y[48];                                   // (0 NEBULA, 1 SHELL, 2 the core, 3 JET, 4 SHEET, 5 THREAD,
                                                            // 6 WAKE, 7 DISC); power
uniform vec4 cloud_z[48];                                   // w: how far its thin gas goes out of the box
uniform vec4 cloud_limit[48];                               // the box round it
uniform vec4 cloud_half[48];                                // half its sides
uniform vec4 cloud_star[48];
uniform vec4 cloud_noise[48];                               // w: its radius, for 1 of `view`
uniform vec4 cloud_near[48];                                // colours; the inputs of the formula are in w and in a, b, c
uniform vec4 cloud_mid[48];
uniform vec4 cloud_far[48];
uniform vec4 cloud_a[48];
uniform vec4 cloud_b[48];
uniform vec4 cloud_c[48];
uniform vec4 cloud_tide[48];                                // from the core to it; how much the core winds it up (0: not); 300 ly
uniform vec4 cloud_long[48];                                // how far it goes in the disc and out of it, when it is wound up; z: oddity
uniform vec4 cloud_fine[48];                                // fine_h, fine_long, fine_ridge, fine_curl
uniform vec4 cloud_d[48];                                   // what more a form has: see each form
uniform vec4 cloud_e[48];
uniform vec4 cloud_bone[768];                               // NEBULA: 8 bones for each cloud, 2 ends for each bone
// NEBULA: 4 hot stars for each cloud that cut a hollow in it (crates/core/src/space/gas.rs, `Galaxy::sculpt`): their place,
// and the radius of the hollow. d.x: how many, d.y: the part of its own light that is left; e: the light of each.
uniform vec4 cloud_sun[192];

// the black hole (crates/stage/src/scene/space/mod.rs): its way from the eye, z up, and its radius; its distance. Light years.
global uniform vec4 hole_lens;
global uniform float hole_far;

// The picture of the frame before, and where its eye was. A ray has few steps, and this mean of many frames has many.
uniform sampler2D before_ : filter_linear, repeat_disable;
uniform vec3 before_right;
uniform vec3 before_up;
uniform vec3 before_back;
uniform vec2 before_slope;
uniform vec3 moved;                                         // from the old eye to the eye, for 1 of `view`
uniform float fresh = 1.0;                                  // the part of this frame in the mean; 1: there is no old picture
// PROTOTYPE (--gas=voxels): what is there, for a NEBULA, SHELL, SHEET or THREAD. A block of VOXELS^3 for each cloud, its slices
// side by side. What the four numbers are: `make_voxel`.
uniform sampler2D voxels : filter_linear, repeat_disable;
uniform int bake = -1;                                      // this pass makes the block of this cloud
// ... and each cloud has a picture of its own, all in one texture. A graphics card has many cores, but the clouds of one
// pixel wait for each other; clouds side by side do not. PARTS: this pass draws them. Then `picture` lays them together.
const int PARTS = -2;
uniform sampler2D part_picture : filter_linear, repeat_disable;
uniform int by_parts = 0;                                      // `picture` reads them
uniform vec4 cloud_part[48];                                // place and size of its picture in `part_picture`, in pixels; 0: not in view
uniform vec4 cloud_from[48];                                // its place on the screen; pixels of it for one pixel there
uniform vec2 screen = vec2(1.0);                            // pixels
varying flat int which;
uniform vec4 lots = vec4(0.0, 0.5, 0.5, 0.0);               // other places on the rays in each frame: steps, x, y, parts

const float WIDE = 110.0;
const float NEAR = 0.22;                                    // the most of `near_eye`, in radii of the cloud

float speck(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(0.06711056, 0.00583715)))); }
float sq(float x) { return x * x; }
// the one of the graphics card is not exact for large negative numbers
float arsinh(float x) { return sign(x) * log(abs(x) + sqrt(x * x + 1.0)); }

// The disc. Returns light, and how far away the middle of that light is.
vec4 galaxy(vec3 d, float lot) {
	// the part of the ray in a flat cylinder
	float a = dot(d.xy, d.xy), b = dot(eye.xy, d.xy), c = dot(eye.xy, eye.xy) - 54.0 * 54.0;
	float h = b * b - a * c;
	if (h <= 0.0) return vec4(0.0, 0.0, 0.0, 1.0);
	h = sqrt(h);
	float t0 = (-b - h) / a, t1 = (-b + h) / a;
	float dz = abs(d.z) < 1e-5 ? 1e-5 : d.z;
	float z0 = (-9.0 * sign(dz) - eye.z) / dz, z1 = (9.0 * sign(dz) - eye.z) / dz;
	t0 = max(max(t0, z0), 0.0);
	t1 = min(t1, z1);
	if (t1 <= t0) return vec4(0.0, 0.0, 0.0, 1.0);
	// most steps are where the ray goes through the thin disc
	// (a smooth change at the horizon, or there is a seam)
	float mid = clamp(-eye.z * dz / (dz * dz + 1e-4), t0, t1), w = 0.10 / max(abs(d.z), 0.03);
	float s0 = arsinh((t0 - mid) / w), s1 = arsinh((t1 - mid) / w);
	const int STEPS = 28;
	float ds = (s1 - s0) / float(STEPS), old = t0;
	vec3 light = vec3(0.0);
	float through = 1.0, all = 0.0, way_ = 0.0;
	for (int i = 0; i < STEPS && through > 0.01; i++) {
		float t = mid + w * sinh(s0 + ds * (float(i) + lot));
		float next = mid + w * sinh(s0 + ds * float(i + 1));
		float dt = next - old;
		old = next;
		vec3 p = eye + d * t;
		float r = length(p.xy);
		float bulge = 1.5 * pow(1.0 + (dot(p.xy, p.xy) + 1.7 * p.z * p.z) / 5.0, -2.1) + 0.10 * exp(-length(p * vec3(1.0, 1.0, 1.3)) / 3.5);
		float rim = 1.0 - smoothstep(38.0, 53.0, r);
		vec4 m = vec4(0.0);
		vec3 own = vec3(1.0);
		float grain = 1.0;
		if (abs(p.z) < 2.5 && rim > 0.0) {
			m = textureLod(arms, p.xy / WIDE + 0.5, 0.0);
			if (drawn > 0.0) own = textureLod(map_tint, p.xy / WIDE + 0.5, 0.0).rgb;
			grain = 0.35 + 1.3 * textureLod(mist, p * vec3(0.55, 0.55, 1.1), 0.0).r;
			grain *= 0.6 + 0.8 * textureLod(mist, p * 3.1, 0.0).g;
		}
		// a picture fades less to the rim, all of it must show; its disc is thickest in the middle; its colours stay
		float disc = exp(-r / mix(13.0, 32.0, drawn)) * rim;
		float thick = exp(-abs(p.z) / (0.45 * (1.0 + 1.5 * drawn * exp(-r / 9.0)))), thin = exp(-sq(p.z / 0.16));
		vec3 glow = vec3(1.0, 0.77, 0.52) * bulge * mix(1.0, 0.25, drawn);
		glow += mix(vec3(1.0, 0.86, 0.70), own, 0.8 * drawn) * disc * thick * (0.15 + 0.55 * m.r);
		glow += mix(vec3(0.42, 0.62, 1.0), own, 0.5 * drawn) * exp(-r / 24.0) * rim * thin * grain * 3.6 * m.g * smoothstep(1.5, 5.0, r);
		glow += mix(vec3(1.0, 0.22, 0.34), own, 0.5 * drawn) * exp(-r / 24.0) * thin * m.a * 3.2 * grain;
		float dust = 9.0 * m.b * grain * exp(-sq(p.z / 0.11)) * exp(-r / 30.0);
		float stop = exp(-dust * dt);
		vec3 more = through * glow * dt * mix(1.0, stop, 0.5);
		light += more;
		all += more.g;
		way_ += more.g * t;
		through *= stop;
	}
	return vec4(light, way_ / max(all, 1e-9));
}

// Folds of gas, from 0 to 1
float folds(vec3 p) {
	float v = textureLod(mist, p, 0.0).r;
	v += 0.5 * textureLod(mist, p * 2.13 + 0.31, 0.0).g;
	v += 0.25 * textureLod(mist, p * 4.37 + 0.73, 0.0).r;
	return v / 1.75;
}

float ridge(float n) { n = 1.0 - abs(2.0 * n - 1.0); return n * n; }
vec2 mist_at(vec3 p) { return textureLod(mist, p, 0.0).rg; }

// Light of a thin thing in one step of the ray, as a part of the step. `a`, `b`: how far it is at both ends of the step.
// A sheet: signed distances. So a sheet or a thread that is thinner than a step is never lost.
float sheet_in(float a, float b, float w) {
	float v = b - a;
	if (abs(v) < 0.05 * w) return exp(-sq(0.5 * (a + b) / w));
	return 0.886 * w * (tanh(1.2 * b / w) - tanh(1.2 * a / w)) / v;
}
// a thread: the way across it
float thread_in(vec2 a, vec2 b, float w) {
	vec2 v = b - a;
	float l = length(v);
	if (l < 0.05 * w) return exp(-dot(a, a) / (w * w));
	v /= l;
	float along = dot(a, v), side = a.x * v.y - a.y * v.x;
	return exp(-sq(side / w)) * sheet_in(along, along + l, w);
}
// gas only at one side of a sheet, thinner by exp(-k x)
float behind_in(float a, float b, float k) {
	float v = b - a;
	if (abs(v) < 1e-3) return a + b > 0.0 ? exp(-0.5 * k * (a + b)) : 0.0;
	return (exp(-k * max(a, 0.0)) - exp(-k * max(b, 0.0))) / (k * v);
}
// where the ray goes through a sheet, 0 to 1 in the step. What changes along a thin sheet must be read there. If it is read
// at an end or in the middle of the step, each step makes a band with a sharp edge, and the bands move with the eye.
float cross_at(float a, float b) { return clamp(a / (abs(a - b) < 1e-6 ? 1e-6 : a - b), 0.0, 1.0); }

// `lay`: the way of the bone that is nearest, not of length 1
float body_way(vec3 u, int i, out vec3 lay) {
	float body = -9.0, best = -9.0;
	lay = vec3(1.0, 0.0, 0.0);
	for (int k = 0; k < 8; k++) {
		vec4 a = cloud_bone[16 * i + 2 * k], b = cloud_bone[16 * i + 2 * k + 1];
		vec3 v = u - a.xyz, way = b.xyz - a.xyz;
		float h = clamp(dot(v, way) / max(dot(way, way), 1e-6), 0.0, 1.0);
		float one = 1.0 - length(v - way * h) / mix(a.w, b.w, h);
		float near = max(0.4 - abs(body - one), 0.0);
		body = max(body, one) + near * near / 1.6;
		if (one > best) {
			best = one;
			lay = way;
		}
	}
	return body;
}
float body_of(vec3 u, int i) {
	vec3 lay;
	return body_way(u, i, lay);
}
const vec3 WIND = vec3(0.86, 0.38, 0.34);
// NEBULA: the middle of the skin, in the units of the shape, and its light
const float RIM = -0.12;
const float RIM_LIGHT = 6.0;

// NEBULA. The same lines are in `Gas::shape` (crates/core/src/space/gas.rs).
// `thin`: the gas that is left when the cloud ends. It fades out over `fade`, in torn wisps.
float nebula(vec3 p, int i, out float thin, out vec3 lay) {
	lay = vec3(1.0, 0.0, 0.0);
	vec3 s = cloud_noise[i].xyz;
	vec4 A = cloud_a[i];                                    // warp, fold, rough, grain
	float far_out = length(p / cloud_limit[i].xyz), near_ = 1.0 - smoothstep(0.8, 1.1, far_out);
	vec2 b = mist_at(p * 0.17 - s.zxy);
	if (near_ <= 0.0) {
		// only the thin gas
		float away = max(0.35 - body_of(vec3(p.xy, p.z / cloud_half[i].w), i), 0.0) * cloud_half[i].y / cloud_limit[i].w;
		float torn = mist_at((p - WIND * dot(p, WIND) * 0.6) * 0.31 - s).x + 0.5 * ridge(b.y) - 0.25;
		thin = exp(-1.5 * away) * mix(0.6, smoothstep(0.1, 1.0, torn) * 1.6, min(1.2 * away, 1.0));
		return -1.0;
	}
	vec2 a = mist_at(p * 0.17 + s), c = mist_at(p * 0.5 + s.yzx), d = mist_at(p * 0.5 - s);
	vec3 u = p + near_ * A.x * (0.36 * (vec3(a, b.x) - 0.5) + 0.18 * (vec3(c, d.y) - 0.5));
	u.z /= cloud_half[i].w;
	float body = body_way(u, i, lay);
	lay.z *= cloud_half[i].w;
	lay = normalize(lay + 1e-6);
	float out_ = max(0.35 - body, 0.0) * cloud_half[i].y / cloud_limit[i].w;
	float wisps = mist_at((p - WIND * dot(p, WIND) * 0.6) * 0.31 - s).x + 0.5 * ridge(b.y) - 0.25;
	thin = exp(-1.5 * out_) * mix(0.6, smoothstep(0.1, 1.0, wisps) * 1.6, min(1.2 * out_, 1.0));
	if (body < -1.6) return -1.0;
	vec3 q = (p - WIND * dot(p, WIND) * 0.85 * cloud_star[i].w) * A.w * 0.2 + s;
	vec2 n = mist_at(q), o = mist_at(q * 2.03 + 0.31);
	float soft = 2.0 * (n.x + 0.5 * o.y + 0.25 * mist_at(q * 4.1 + 0.73).x) / 1.75 - 1.0;
	float one = 1.0 - abs(2.0 * n.y - 1.0), two = 1.0 - abs(2.0 * o.x - 1.0);
	float lumps = mix(soft, 2.6 * one * one * (0.35 + 0.65 * two) - 0.95, A.y);
	float hollow = length(p - cloud_star[i].xyz) / cloud_b[i].y;
	return 1.1 * min(body, 0.6) + (0.3 + 0.8 * A.z) * lumps - cloud_b[i].x * exp(-hollow * hollow);
}
// What is smaller than the formula: octaves of noise, each 3 times smaller, until one is smaller than 2 pixels (`px`, in
// radii). Nothing here is a step in time: each octave is a function of the place, so 1/10 and 1/10 000 of a cloud are
// read in the same way. Each octave is drawn out along `lay`, the way of the gas there, and bends the way for the next:
// long gas has long wisps, and they wander. In a few cells of each octave (`oddity`) there is something odd in place of
// the usual detail. `shape`: when all octaves together cannot bring it into the gas, they are not read.
// Returns the change of the shape; it is the change of the log of the density too.
const float FINE_START = 0.09;                              // the first octave, in radii: the formula has what is larger
const mat3 FINE_TURN = mat3(vec3(0.47992, 0.79361, -0.37398), vec3(-0.66651, 0.60701, 0.43279), vec3(0.57048, 0.04155, 0.82026));
uvec3 pcg3(uvec3 v) {
	v = v * 1664525u + 1013904223u;
	v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
	v ^= v >> 16u;
	v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
	return v;
}
// The form in an odd cell. `c`: from the middle of the cell, -0.5 to 0.5. `h`: a hash for its turn.
// 0 a dense globe, 1 a hole with a rim, 2 a sharp fold, 3 a ring, 4 a whirl with 2 or 3 arms, 5 a soft cushion
float odd_form(vec3 c, uint kind, uint h) {
	vec3 axis = normalize(vec3(float(h & 255u), float(h >> 8u & 255u), float(h >> 16u & 255u)) - 127.5 + 0.1);
	float r = length(c), high = dot(c, axis), flat_ = length(c - axis * high);
	if (kind == 0u) return mix(-0.6, 3.2, smoothstep(0.24, 0.18, r));
	if (kind == 1u) return mix(1.6 * exp(-sq((r - 0.3) / 0.06)), -3.0, smoothstep(0.26, 0.2, r));
	if (kind == 2u) return 3.4 * exp(-sq(high / 0.035)) - 0.6;
	if (kind == 3u) return 3.4 * exp(-(sq(flat_ - 0.24) + sq(high)) / sq(0.05)) - 0.5;
	if (kind == 4u) {
		float n_arms = 2.0 + float(h >> 24u & 1u), turn = atan(dot(c, normalize(cross(axis, vec3(0.3, 1.0, 0.2)))), dot(c, normalize(cross(axis, cross(axis, vec3(0.3, 1.0, 0.2))))));
		return 3.0 * sq(sq(0.5 + 0.5 * cos(n_arms * turn - 9.0 * flat_))) * exp(-sq(high / 0.08)) * smoothstep(0.42, 0.1, flat_) - 0.5;
	}
	return 1.8 - 10.0 * r * r;
}
// `amp`: the first octave. `lo`, `hi`: how far the value can go down and up before a change shows (1e9: no limit).
// `more`: it is drawn out so many times more than `fine_long` (1: as the formula has it)
float fine(vec3 p, vec3 lay, float px, float amp, float lo, float hi, int i, float more) {
	vec4 F = cloud_fine[i];
	vec3 s = cloud_noise[i].xyz;
	float odd = cloud_long[i].z, g = pow(3.0, -F.x), left = amp / (1.0 - g), lam = FINE_START, sum = 0.0;
	uint me = floatBitsToUint(s.x) ^ (floatBitsToUint(s.y) * 747796405u);
	mat3 turn = FINE_TURN;
	for (int k = 0; k < 9; k++) {
		// One read of the mist has grain down to lam / 8, and most of it to lam / 2. It comes in before that is 2 pixels:
		// you do not see it arrive, and nothing smaller than a pixel makes moiré.
		float seen = smoothstep(2.0 * px, 5.0 * px, lam);
		// out of the gas, or so deep in it that only its density changes: a long way through it hides small changes
		if (seen <= 0.0 || lo + sum + left < 0.0 || k >= 3 && hi - sum + left < 0.0) break;
		// drawn out along the gas, and its own turn, so no two octaves have the same grain
		vec3 q = p / lam, off = s * float(4 * k + 3);
		// the odd cells are not drawn out: a globe stays a globe
		vec3 cell = (turn * q + off) / 3.0;
		q -= lay * dot(q, lay) * (1.0 - 1.0 / (F.y * more));
		q = turn * q + off;
		vec2 n = mist_at(q * 0.25);
		float r = 1.0 - abs(2.0 * n.x - 1.0);
		float v = mix(1.5 * (2.0 * n.x - 1.0), 2.6 * r * r - 1.0, F.z);
		// An odd cell: 3 grains wide, so it is as strong as the octave before. It has a form of its own, not more noise.
		float strong = 1.0;
		uvec3 h = pcg3(uvec3(ivec3(floor(cell))) + uvec3(me, uint(k) * 2891336453u, me >> 7u));
		if (float(h.x) / 4294967296.0 < odd) {
			vec3 c = fract(cell) - 0.5;
			float w = smoothstep(0.5, 0.3, length(c));
			v = mix(v, odd_form(c, h.y % 6u, h.z), w);
			strong = mix(1.0, 1.0 / g, w);
		}
		sum += amp * strong * seen * v;
		left -= amp;
		// the way of the next octave bends with this one
		lay = normalize(lay + F.w * 2.4 * (vec3(n, 1.0 - n.x) - 0.5));
		amp *= g;
		lam /= 3.0;
		turn = FINE_TURN * turn;
	}
	return sum;
}

// The shape with the fine detail. `detail`: the part of it that is fine.
// The hollows of the hot stars near it (`Gas::hollows` in gas.rs). `lay`: near a star its light combs the gas, so the fine
// detail points at it: the dense knots shade the gas behind them, and pillars and trunks grow out of the rim. `more`: how
// much longer the fine detail is drawn out there.
float hollows(vec3 p, int i, inout vec3 lay, out float more) {
	float cut = 0.0, comb = 0.0;
	vec3 to = vec3(0.0);
	more = 1.0;
	for (int j = 0; j < int(cloud_d[i].x + 0.5); j++) {
		vec4 S = cloud_sun[4 * i + j];
		vec3 v = p - S.xyz;
		float d = length(v) + 1e-6, x = d / S.w;
		cut += 1.8 * exp(-x * x);
		// from the rim out to 3 radii of the hollow
		float w = smoothstep(3.0, 1.0, x);
		if (w > comb) {
			comb = w;
			to = v / d;
		}
	}
	if (comb > 0.0) {
		lay = normalize(mix(lay, to, 0.85 * comb));
		more = 1.0 + 2.5 * comb;
	}
	return cut;
}
float nebula_fine(vec3 p, int i, float px, out float thin, out vec3 lay, out float detail) {
	float shape = nebula(p, i, thin, lay), more;
	// the fine detail goes along the gas, and along the wind if it combs the gas
	lay = normalize(mix(lay, WIND * sign(dot(lay, WIND) + 1e-6), 0.6 * cloud_star[i].w));
	shape -= hollows(p, i, lay, more);
	detail = shape > -1.0 ? fine(p, lay, px, 0.55 * (0.3 + 0.8 * cloud_a[i].z), shape + 0.35, 1.0 - shape, i, more) : 0.0;
	return shape + detail;
}
// The fine detail as a factor of the density: for the forms with no skin
// `k`: how strong: thin lines need less, or they break into beads
float fine_gain(vec3 p, vec3 lay, float px, float k, int i) {
	return exp(clamp(k * fine(p, lay, px, 0.45, 1e9, 1e9, i, 1.0) - 0.1 * k, -3.0, 1.2));
}
// An axis of its own for part `j` of a cloud
vec3 axis_of(vec3 s, int j) {
	return normalize(vec3(fract(s.x * 5.31 + float(j) * 0.618), fract(s.y * 7.13 + float(j) * 0.382), fract(s.z * 3.77 + float(j) * 0.7236)) - 0.5 + 1e-3);
}

// the same with less detail: for shadows
float nebula_soft(vec3 p, int i) {
	vec3 s = cloud_noise[i].xyz;
	vec4 A = cloud_a[i];
	vec2 a = mist_at(p * 0.17 + s);
	vec3 u = p + A.x * 0.36 * (vec3(a, 0.5) - 0.5);
	u.z /= cloud_half[i].w;
	float body = body_of(u, i);
	if (body < -1.2) return -1.0;
	vec2 n = mist_at((p - WIND * dot(p, WIND) * 0.85 * cloud_star[i].w) * A.w * 0.2 + s);
	float hollow = length(p - cloud_star[i].xyz) / cloud_b[i].y, more;
	vec3 lay;
	return 1.1 * min(body, 0.6) + (0.3 + 0.8 * A.z) * mix(1.6 * n.x - 0.8, 1.7 * sq(1.0 - abs(2.0 * n.y - 1.0)) - 0.95, A.y) - cloud_b[i].x * exp(-hollow * hollow) - hollows(p, i, lay, more);
}

// SHELL: how far from the middle, 1 in the first shell
float shell(vec3 p, int i, out float size) {
	vec4 A = cloud_a[i];                                    // bipolar, waist, waist_width, rough
	vec3 s = cloud_noise[i].xyz;
	p.y *= cloud_half[i].w;
	float r = length(p), cs = p.z / max(r, 1e-4);
	size = max(cloud_half[i].x * (1.0 + A.x * cs * cs - A.y * exp(-sq(cs / A.z))), 0.01);
	// d: side_lobes, side_lobe_size, lobe_bend, lobe_pairs; e.y: blowout
	vec4 D = cloud_d[i];
	vec3 n = p / max(r, 1e-4);
	size *= 1.0 + 1.5 * cloud_e[i].y * smoothstep(0.2, 1.0, dot(n, axis_of(s, 11)));
	// Side lobes: bubbles that a second outflow blew, each on an axis of its own. The radius of the shell in the way `n` is
	// the farthest point of a bubble there. A bent lobe has a second, smaller bubble round the corner; a twin at the far
	// side makes a bowtie of four arms with the two lobes of the poles.
	for (int j = 0; j < int(D.x + 0.5); j++) {
		vec3 a = axis_of(s, j), side = normalize(cross(a, axis_of(s, j + 7)));
		// as long as the lobes of the poles, near so
		float l = D.y * (0.8 + 0.4 * fract(s.y * 3.1 + float(j) * 0.29)), big = 1.0 + 0.5 * A.x, d = (0.5 + 0.6 * l) * big, rho = 0.45 * sqrt(l) * big;
		bool twin = fract(s.z * 13.3 + float(j) * 0.37) < D.w;
		for (int k = 0; k < (twin ? 4 : 2); k++) {
			vec3 c = k % 2 == 0 ? a * d : normalize(a + 1.2 * D.z * side) * d * 1.6;
			if (k >= 2) c = -c;
			float rr = (k % 2 == 0 ? rho : 0.7 * rho) * (k % 2 == 1 && D.z < 0.05 ? 0.0 : 1.0), along = dot(n, c), h = along * along - dot(c, c) + rr * rr;
			if (h > 0.0 && rr > 0.0) size = max(size, cloud_half[i].x * (along + sqrt(h)));
		}
	}
	return r / size + A.w * (0.9 * (mist_at(p * 0.33 + s.yzx).x - 0.5) + 0.7 * (mist_at(p * cloud_near[i].w * 0.09 + s).x - 0.5));
}

// JET: the axis at a height
vec2 jet_axis(float z, int i) {
	float s = abs(z), t = 6.2832 * cloud_b[i].x * s;
	return cloud_a[i].w * s * vec2(cos(t), sin(t)) * sign(z) + vec2(0.5 * cloud_c[i].y * s * s, 0.0);
}
// SHEET: how far a point is from the curtain
float curtain(vec3 p, int i) {
	vec4 A = cloud_a[i], B = cloud_b[i];                    // thin, fold, folds, curve; wave_high, waves, rolls, roll_size
	vec3 s = cloud_noise[i].xyz;
	vec2 half = cloud_half[i].xy;
	// d.x: twist, half turns from end to end, round the long side
	if (cloud_d[i].x > 0.0) {
		float t = 1.5708 * cloud_d[i].x * p.x / max(half.x, 0.1), c = cos(t), n = sin(t);
		p.yz = vec2(c * p.y - n * p.z, n * p.y + c * p.z);
	}
	if (B.z > 0.5) {
		// the edge of the sheet rolls up, as a wave does
		float step_ = 2.0 * half.x / B.z, c = (floor(p.x / step_) + 0.5) * step_;
		vec2 v = p.xz - vec2(c, 0.3 * B.w);
		float turn = 4.5 * exp(-dot(v, v) / sq(min(0.6 * B.w, 0.45 * step_)));
		p.xz = vec2(c, 0.3 * B.w) + mat2(vec2(cos(turn), sin(turn)), vec2(-sin(turn), cos(turn))) * v;
	}
	float n = mist_at(vec3(p.x * 0.35, p.y * 0.22, 0.0) + s).x - 0.5, m = mist_at(vec3(p.xy * 0.9, 0.3) - s).y - 0.5;
	float k = 3.1416 * A.z * 0.5, x = p.x + 0.35 * n + 0.10 * p.y;
	float z = A.y * (0.22 * sin(k * x + 5.0 * n + 6.0 * s.x) + 0.12 * sin(k * 2.3 * x + 3.0 * m) + 0.45 * n + 0.18 * m);
	z += B.x * sin(3.1416 * B.y * (x + 0.15 * m)) + 0.35 * A.w * (p.x * p.x - 0.35);
	return p.z - z;
}
// SHEET: how much gas a layer has at a place on it. `n`, `m`: its noise.
float sheet_body(vec3 c, float layer, int i, out vec2 n, out vec2 m) {
	vec3 s = cloud_noise[i].xyz;
	vec4 C = cloud_c[i];
	vec2 half = cloud_half[i].xy;
	n = mist_at(vec3(c.xy * 0.8, 0.2 * layer) + s);
	m = mist_at(vec3(c.xy * 2.3, 0.5 + 0.2 * layer) - s);
	// no straight end: it frays out
	float ray_ = mist_at(vec3(c.x * 1.7, c.y * 0.12, 0.35) - s).x;
	float edge = 1.0 - length(c.xy / half) - 0.9 * n.x - 0.7 * (ray_ - 0.35) - 0.3 * (m.x - 0.5) + 0.25;
	float body = smoothstep(-1.1, 0.8, edge) * smoothstep(-1.1, 0.8, edge);
	body *= 1.0 - C.z * smoothstep(0.45, 0.62, 0.65 * n.y + 0.35 * m.y);
	float hairs = ridge(mist_at(vec3(c.x * C.y * 0.055, c.y * 0.13, 0.7) + s).x) * (0.4 + 1.2 * m.x);
	// with many sheets in the stack, each one is weaker
	return body * (0.25 + 0.9 * ridge(n.y) * (0.5 + m.x) + C.x * hairs) / (1.0 + 0.45 * C.x) * exp(-3.5 * layer / max(cloud_near[i].w, 7.0));
}
// WAKE: the bow, 0 at the first one
float bow(vec3 p, int i) {
	vec3 o = (p - vec3(cloud_star[i].x, 0.0, 0.0)) / (cloud_a[i].x * cloud_a[i].y);
	return o.x + 0.35 * dot(o.yz, o.yz) - 1.0 + 0.25 * (mist_at(vec3(p.x * 0.25, p.yz * 1.1) + cloud_noise[i].xyz).x - 0.5);
}
// THREAD: the middle of the bundle
vec2 bundle(float x, int i) {
	vec3 s = cloud_noise[i].xyz;
	vec4 B = cloud_b[i];                                    // bend, arch, twist, fan
	vec2 n = mist_at(vec3(x * 0.30, 0.0, 0.0) + s) - 0.5, m = mist_at(vec3(x * 1.1, 0.4, 0.0) - s) - 0.5;
	// a break in the field: a sharp step to the side
	float kink = cloud_mid[i].w > 0.5 ? 0.10 * (clamp((fract(x * 0.5 * cloud_mid[i].w + s.x) - 0.5) * 12.0, -1.0, 1.0)) : 0.0;
	return B.x * (0.8 * n + 0.16 * m) + vec2(kink, B.y * 0.7 * (0.5 - x * x));
}

// Cones that point at the star
float pillars(vec3 p, int i) {
	int n = int(cloud_c[i].x + 0.5);
	vec3 v = p - cloud_star[i].xyz, s = cloud_noise[i].xyz;
	float far = length(v), most = 0.0, wall = cloud_half[i].y;
	if (n == 0 || far < 0.02) return 0.0;
	v += 0.10 * (vec3(mist_at(p * 0.9 + s), 0.5) - 0.5);
	for (int k = 0; k < min(n, 7); k++) {
		float z = 1.6 * fract(s.x * 5.1 + float(k) * 0.618) - 0.8, t = 6.2832 * fract(s.y * 7.7 + float(k) * 0.382);
		vec3 way = vec3(sqrt(1.0 - z * z) * vec2(cos(t), sin(t)), z);
		float tip = wall * (0.35 + 0.35 * fract(s.z * 3.3 + float(k) * 0.71)), along = dot(v, way);
		float wide = wall * (0.05 + 0.22 * max(along - tip, 0.0) / wall) * (0.6 + 0.8 * mist_at(p * 1.7 - s).y);
		float in_it = smoothstep(tip, tip + 0.12, along) * (1.0 - smoothstep(tip + cloud_c[i].y, tip + 1.3 * cloud_c[i].y + 0.05, along));
		most = max(most, in_it * (1.0 - smoothstep(0.2 * wide, 1.2 * wide, length(v - way * along))));
	}
	return most;
}

// The inner side of a cloud goes round the core faster than its outer side. `x`: from the middle of the cloud, in the
// galaxy. Returns where this piece of gas would be with no tide. The same as `Gas::unwound` in gas.rs.
float turn_of(float r, vec4 T) { return T.z / sqrt(max(r * (r + T.w), 1e-6)); }
vec3 unwound(vec3 x, vec4 T) {
	vec2 g = T.xy + x.xy;
	float a = -2.2 * tanh((turn_of(length(T.xy), T) - turn_of(length(g), T)) / 2.2), s = sin(a), c = cos(a);
	// drawn out gas also sank to the disc (FLATTEN in gas.rs)
	return vec3(c * g.x - s * g.y - T.x, s * g.x + c * g.y - T.y, x.z * (1.0 + 0.6 * abs(a)));
}

// One cloud: its light, and what comes through it
// ---- PROTOTYPE: NEBULA, SHELL, SHEET and THREAD from voxels, and JET with the same kind of steps
const float VOXELS = 64.0;
const float SHEETS = 8.0;                                   // slices in a row of a block
const vec2 BLOCKS = vec2(8.0, 6.0);                         // blocks in the picture; `BLOCKS` in glow.rs
const float ROOM = 1.12;                                    // the block is so much larger than the box of the cloud

// SHELL: how far it is to the outer shell, two kinds of noise, and its radius in this way from the middle.
// (Not the gas: a shell can be thinner than a voxel. The way to it is smooth, so the shell stays thin and exact.)
vec4 shell_voxel(vec3 p, int i) {
	float size, q = shell(p, i, size);
	return vec4((q - 1.0) * size, mist_at(p * 0.33 + cloud_noise[i].yzx), size);
}
// SHEET: how far it is to the first sheet, along z; the gas behind the shock, its colour; how fast the way changes
vec4 sheet_voxel(vec3 p, int i) {
	vec2 n, m;
	float body = sheet_body(p, 0.0, i, n, m), z = curtain(p, i), e = 0.02;
	vec3 slant = vec3(curtain(p + vec3(e, 0.0, 0.0), i), curtain(p + vec3(0.0, e, 0.0), i), curtain(p + vec3(0.0, 0.0, e), i)) - z;
	return vec4(z, body * (0.4 + m.y), n.x, clamp(length(slant) / e, 1.0, 8.0));
}
// THREAD: a place across the bundle, in the turn of the twist
vec2 across(vec3 p, int i) {
	vec2 e = p.yz - bundle(p.x, i);
	float t = 3.1416 * cloud_b[i].z * p.x;
	return cloud_b[i].z > 0.0 ? mat2(vec2(cos(t), sin(t)), vec2(-sin(t), cos(t))) * e : e;
}
// THREAD: the middle of thread `j` at `x`, and how bright it is there (z), with its beads (w)
vec4 one_thread(float x, int j, int i) {
	vec4 A = cloud_a[i], B = cloud_b[i], C = cloud_c[i];
	vec3 s = cloud_noise[i].xyz;
	float u = fract(float(j) * 0.618 + s.y * 3.7), v = fract(float(j) * 0.755 + s.z * 5.3), row = float(j) - 0.5 * (A.x - 1.0);
	float y = row * A.z * (1.0 + A.w * 0.7 * (u - 0.5)), open = 1.0 + 0.5 * B.w * (x + 1.0);
	float away = cloud_half[i].w * 0.35 * sq(max(x - (1.4 * v - 0.7), 0.0)) * (u < 0.5 ? -1.0 : 1.0);
	vec2 c = vec2(y * open + away, (v - 0.5) * 0.7 * A.z * open) + B.x * 0.05 * vec2(sin(5.0 * x + 6.3 * u), cos(4.0 * x + 6.3 * v));
	if (cloud_d[i].x > 0.0) {
		float a = 3.1416 * cloud_d[i].y * x + 6.2832 * float(j) / max(A.x, 1.0);
		c = mix(c, (0.25 * A.x * A.z + 0.02) * vec2(cos(a), sin(a)), cloud_d[i].x);
	}
	float ends = 0.97 * mix(1.0, 0.45 + 0.55 * u, 0.5 * A.w) * (1.0 - 0.6 * cloud_near[i].w * float(j) / max(A.x, 1.0));
	float bead = C.y > 0.5 ? C.x * exp(-sq((fract(x * 0.5 * C.y + v) - 0.5) / 0.10)) : 0.0;
	return vec4(c, exp(-2.6 * sq(x / ends)) * exp(-C.z * 0.5 * abs(x - (u - 0.5))) * (0.45 + 0.8 * v), bead);
}
// THREAD: how far it is to the nearest thread, the wide thin gas of all threads, the part of every second one, a noise.
// (The threads themselves can be thinner than a voxel: `voxel_line` draws them.)
vec4 thread_voxel(vec3 p, int i) {
	vec4 A = cloud_a[i];
	vec3 s = cloud_noise[i].xyz;
	vec2 e = across(p, i);
	float near_ = 9.0, all = 0.0, other = 0.0, w = A.y, n = mist_at(vec3(p.x * 0.9, p.yz * 0.6) + s).x;
	for (int j = 0; j < int(A.x + 0.5); j++) {
		vec4 T = one_thread(p.x, j, i);
		float r = length(e - T.xy), one = T.z * (exp(-sq(r / (4.0 * w))) + 0.25 * exp(-sq(r / (12.0 * w + 0.03)))) * 0.035 / w;
		near_ = min(near_, r);
		all += one;
		if (j % 2 == 1) other += one;
	}
	if (cloud_c[i].w > 0.0) {
		float t = cloud_limit[i].w, g = max(A.z, 0.06), g0 = dot(vec2(p.x, e.x), vec2(sin(t), -cos(t)));
		near_ = min(near_, length(vec2(g0 - clamp(round(g0 / g), -6.0, 6.0) * g, e.y)));
	}
	return vec4(near_, all * 0.35 * ridge(mist_at(p * vec3(1.0, 2.6, 2.6) + s).y) * (0.35 + 1.3 * n), other / max(all, 1e-6), n);
}
// One voxel: the mean of 4 places in it, so it has no detail that is smaller than itself.
// NEBULA: the smooth shape, the threads, the light of its star that comes there, the thin gas.
vec4 make_voxel(vec2 uv, int i) {
	int form = int(cloud_x[i].w + 0.5);
	vec2 at = floor(uv * VOXELS * SHEETS), tile = floor(at / VOXELS);
	vec3 cell = vec3(at - tile * VOXELS, tile.x + SHEETS * tile.y);
	vec3 s = cloud_noise[i].xyz, lay;
	vec4 sum = vec4(0.0);
	for (int k = 0; k < 4; k++) {
		vec3 o = vec3(k == 1 || k == 2 ? 0.75 : 0.25, k == 1 || k == 3 ? 0.75 : 0.25, k >= 2 ? 0.75 : 0.25);
		vec3 p = ((cell + o) / VOXELS * 2.0 - 1.0) * cloud_limit[i].xyz * ROOM;
		if (form != 0) {
			sum += form == 1 ? shell_voxel(p, i) : (form == 4 ? sheet_voxel(p, i) : thread_voxel(p, i));
			continue;
		}
		float haze, more, shape = nebula(p, i, haze, lay) - hollows(p, i, lay, more);
		vec3 q = p * min(cloud_b[i].w, 18.0) * 0.13;
		float threads = 0.65 * ridge(mist_at(q + s).x) + 0.35 * ridge(mist_at(q * 2.2 - s).y);
		vec3 to = cloud_star[i].xyz - p;
		float away = max(length(to), 1e-4), step_ = min(away, 0.5) * 0.2, stop = 0.0;
		for (int j = 1; j <= 4; j++) stop += smoothstep(-0.3, 0.4, nebula_soft(p + to / away * step_ * float(j), i));
		sum += vec4(max(shape, -1.5), threads, exp(-(0.35 + 0.6 * cloud_c[i].z) * stop * step_ * 2.0), haze);
	}
	return sum / 4.0;
}
// `p` in the block, 0 to 1. The voxels go over into each other: each one is a soft globe that touches the next.
vec4 voxel(vec3 p, int block) {
	vec3 g = clamp(p, vec3(0.0), vec3(1.0)) * VOXELS;
	vec2 base = vec2(float(block % int(BLOCKS.x)), float(block / int(BLOCKS.x))) * VOXELS * SHEETS + clamp(g.xy, vec2(0.5), vec2(VOXELS - 0.5));
	float z = clamp(g.z - 0.5, 0.0, VOXELS - 1.0), z0 = min(floor(z), VOXELS - 2.0);
	vec2 a = vec2(mod(z0, SHEETS), floor(z0 / SHEETS)), b = vec2(mod(z0 + 1.0, SHEETS), floor((z0 + 1.0) / SHEETS));
	vec2 size = BLOCKS * VOXELS * SHEETS;
	return mix(textureLod(voxels, (base + a * VOXELS) / size, 0.0), textureLod(voxels, (base + b * VOXELS) / size, 0.0), z - z0);
}
// The steps are short at the surface and long in empty and deep gas, by the smooth shape: so they change smoothly too.
// Detail that is smaller than two steps is not read. So nothing depends on where a step ends, and nothing boils.
vec4 voxel_cloud(vec3 d, int i, out float where) {
	vec3 c = cloud_at[i].xyz;
	where = length(c);
	float b0 = dot(c, d), wide_ = cloud_z[i].w;
	vec3 low = c - d * b0;
	vec4 tide = cloud_tide[i];
	bool torn = tide.z > 0.0;
	if (torn) wide_ = min(wide_, 1.5);
	float size_ = torn ? length(cloud_long[i].xy) : 1.0;
	if (dot(low, low) >= sq(size_ + wide_) || b0 < -size_ - wide_) return vec4(0.0, 0.0, 0.0, 1.0);
	mat3 own = transpose(mat3(cloud_x[i].xyz, cloud_y[i].xyz, cloud_z[i].xyz));
	vec3 limit = (torn ? cloud_long[i].xxy : cloud_limit[i].xyz) + wide_, from = torn ? -low : own * -low, way = torn ? d : own * d;
	vec3 f1 = from / limit, w1 = way / limit;
	float a = dot(w1, w1), b = dot(f1, w1), h = b * b - a * (dot(f1, f1) - 1.0);
	if (h <= 0.0) return vec4(0.0, 0.0, 0.0, 1.0);
	h = sqrt(h);
	float t = max((-b - h) / a, -b0), t1 = (-b + h) / a;
	int block = int(cloud_long[i].w + 0.5) - 1;
	float px = slope.y / 200.0, near_eye = min(NEAR, 0.6 / max(cloud_noise[i].w, 1e-6)), strong = cloud_y[i].w;
	vec3 s = cloud_noise[i].xyz, box = cloud_limit[i].xyz * ROOM, light = vec3(0.0);
	vec4 near = cloud_near[i], mid = cloud_mid[i], far = cloud_far[i], A = cloud_a[i], B = cloud_b[i], C = cloud_c[i];
	float through = 1.0, old = 0.0, before = -1.5, amp = 0.55 * (0.3 + 0.8 * A.z), way_ = 0.0, all = 0.0;
	for (int n = 0; n < 300 && through > 0.02 && t < t1; n++) {
		vec3 x = from + way * t, p = x;
		float edge_ = 1.0;
		if (torn) {
			edge_ = 1.0 - smoothstep(0.5, 1.0, length(x / limit));
			p = own * unwound(x, tide);
		}
		vec3 u = p / box;
		float out_ = max(max(abs(u.x), abs(u.y)), abs(u.z)), dot_ = px * max(b0 + t, 0.001);
		float shape = -1.5, detail = 0.0, dt, haze, gas = 0.0, dark = 0.0;
		vec3 lay, tint = vec3(0.0);
		vec4 V = vec4(-1.5, 0.0, 1.0, 0.0);
		if (out_ < 1.0) {
			V = voxel(u * 0.5 + 0.5, block);
			shape = V.x;
			haze = V.w;
			// the skin, and deeper gas, which is fuzzier: also by how much gas is before it
			float skin = smoothstep(-1.1, -0.5, shape) * (1.0 - 0.95 * smoothstep(0.0, 0.5, shape));
			// (shorter from near, where the same detail has more pixels)
			float least = max(1.2 * dot_, 0.012 * clamp(sqrt(max(b0 + t, 0.0)), 0.3, 1.0)) * (1.0 + 4.0 * (1.0 - through));
			dt = 1.0 / mix(1.0 / 0.09, 1.0 / min(least, 0.09), skin);
		} else {
			nebula(p, i, haze, lay);
			dt = 0.09 + 0.25 * (out_ - 1.0);
		}
		float w = 0.5 * (old + dt);
		vec3 from_star = p - cloud_star[i].xyz;
		float away2 = dot(from_star, from_star), suns_light = 0.0;
		for (int j = 0; j < int(cloud_d[i].x + 0.5); j++) {
			vec4 S = cloud_sun[4 * i + j];
			float y = length(p - S.xyz) / S.w;
			suns_light += cloud_e[i][j] * 3.5 * exp(-5.0 * max(y - 1.0, 0.0)) / (y * y + 0.15);
		}
		if (shape > -1.0) {
			float more;
			body_way(vec3(p.xy, p.z / cloud_half[i].w), i, lay);
			lay = normalize(lay * vec3(1.0, 1.0, cloud_half[i].w) + 1e-6);
			lay = normalize(mix(lay, WIND * sign(dot(lay, WIND) + 1e-6), 0.6 * cloud_star[i].w));
			hollows(p, i, lay, more);
			detail = fine(p, lay, max(dot_, max(dt, old)), amp, shape + 0.35, 1.0 - shape, i, more);
			shape += detail;
		}
		// (Not thinner from near, though its edge is soft there: a thin skin on fine detail boils.)
		float rim = sheet_in(before - RIM, shape - RIM, 0.10 + 0.5 * B.z);
		before = shape;
		float pillar = C.x > 0.5 && shape + B.x * 0.8 > -0.5 ? pillars(p, i) * smoothstep(-0.5, 0.0, shape + B.x * 0.8) : 0.0;
		if (shape > -0.35 || pillar > 0.0 || rim > 0.01) {
			float dense = smoothstep(-0.35, 0.40 + B.z, shape) * exp((0.6 + near.w) * (V.y - 0.75) + clamp(2.4 * detail - 0.25, -4.0, 1.2));
			if (mid.w > 0.0) dense += 1.1 * mid.w * smoothstep(0.75, 1.0, mist_at(p * 1.9 - s.yzx).x) * smoothstep(-0.2, 0.3, shape);
			float shine = V.z * (far.w > 0.5 ? 0.16 / (away2 + 0.05) : 0.9) * cloud_d[i].y + suns_light;
			float lane = C.w > 0.0 ? C.w * exp(-sq((dot(p, vec3(0.35, 0.80, 0.45)) + 0.55 * (mist_at(p * 0.6 + s).y - 0.5)) / 0.09)) : 0.0;
			dense *= 1.0 - pillar;
			dark = C.z * (far.w > 0.5 ? 0.55 : 1.0) * dense + 14.0 * pillar + 14.0 * lane * smoothstep(-0.3, 0.4, shape);
			gas = dense * (0.35 + 0.65 * min(dense, 2.0)) * (shine + 0.03) + 3.0 * pillar * (1.0 - pillar) * min(shine, 1.2);
			gas += RIM_LIGHT * rim * (1.0 - pillar) * (shine + 0.03);
			float hot = shine / (shine + 0.45);
			tint = hot > 0.5 ? mix(mid.rgb, near.rgb, 2.0 * hot - 1.0) : mix(far.rgb, mid.rgb, 2.0 * hot);
		}
		float weak = haze * 0.45 * ((far.w > 0.5 ? 0.16 / (away2 + 0.12) : 0.35) * cloud_d[i].y + 0.08 * suns_light);
		tint = mix(tint, mix(far.rgb, mid.rgb, 0.5), weak / (weak + gas + 1e-5));
		gas += weak;
		dark += 0.10 * C.z * haze;
		float end = (1.0 - smoothstep(0.35, 1.0, length(p / (cloud_limit[i].xyz + wide_)))) * edge_ * (1.0 - exp(-sq(max(b0 + t, 0.0) / near_eye)));
		vec3 more_ = through * tint * gas * end * strong * w;
		light += more_;
		all += more_.r + more_.g + more_.b;
		way_ += (more_.r + more_.g + more_.b) * max(b0 + t, 0.0);
		through *= exp(-(dark + 0.15 * gas) * end * w);
		old = dt;
		t += dt;
	}
	if (all > 1e-9) where = way_ / all;
	float sum = dot(light, vec3(0.3, 0.5, 0.2)) + 1e-6;
	return vec4(light * (1.0 - exp(-1.4 * sum)) / (1.4 * sum), through);
}

// What the voxels say. Out of the block: the nearest voxel, and the way to it. There is only thin, even gas.
vec4 film_at(vec3 p, int form, int block, vec3 box) {
	vec3 near_ = clamp(p, -box, box), away = p - near_;
	vec4 V = voxel(near_ / box * 0.5 + 0.5, block);
	V.x += form == 1 ? length(away) : away.z;
	return V;
}
// `sheet_in` for `count` sheets at 0, gap, 2 gap ... together. When they are nearer than they are wide, their light runs
// into one body, and it is the same as an integral. Else only the nearest three count.
float stack_in(float a, float b, float w, float gap, float count) {
	if (gap < w) {
		float end = (count - 0.5) * gap, begin = -0.5 * gap;
		vec4 t = tanh(1.2 * vec4(a - begin, b - begin, end - a, end - b) / w);
		return 0.443 * w / gap * (t.x + t.y + t.z + t.w);
	}
	float sum = 0.0, c = clamp(round(0.5 * (a + b) / gap), 0.0, count - 1.0);
	for (float l = max(c - 1.0, 0.0); l <= min(c + 1.0, count - 1.0); l += 1.0) sum += sheet_in(a - l * gap, b - l * gap, w);
	return sum;
}
// SHELL and SHEET: thin skins. The steps are short near a skin, by the way to it, and long elsewhere. The light of a skin
// is counted between the two ends of a step, so it is never lost, and what changes along it is read where the ray meets it.
vec4 voxel_film(vec3 d, int i, out float where) {
	vec3 c = cloud_at[i].xyz;
	where = length(c);
	float b0 = dot(c, d), wide_ = cloud_z[i].w;
	vec3 low = c - d * b0;
	vec4 tide = cloud_tide[i];
	bool torn = tide.z > 0.0;
	if (torn) wide_ = min(wide_, 1.5);
	float size_ = torn ? length(cloud_long[i].xy) : 1.0;
	if (dot(low, low) >= sq(size_ + wide_) || b0 < -size_ - wide_) return vec4(0.0, 0.0, 0.0, 1.0);
	mat3 own = transpose(mat3(cloud_x[i].xyz, cloud_y[i].xyz, cloud_z[i].xyz));
	vec3 limit = (torn ? cloud_long[i].xxy : cloud_limit[i].xyz) + wide_, from = torn ? -low : own * -low, way = torn ? d : own * d;
	vec3 f1 = from / limit, w1 = way / limit;
	float a = dot(w1, w1), b = dot(f1, w1), h = b * b - a * (dot(f1, f1) - 1.0);
	if (h <= 0.0) return vec4(0.0, 0.0, 0.0, 1.0);
	h = sqrt(h);
	float t = max((-b - h) / a, -b0), t1 = (-b + h) / a;
	int block = int(cloud_long[i].w + 0.5) - 1, form = int(cloud_x[i].w + 0.5);
	float px = slope.y / 200.0, near_eye = min(NEAR, 0.6 / max(cloud_noise[i].w, 1e-6)), strong = cloud_y[i].w;
	vec3 s = cloud_noise[i].xyz, box = cloud_limit[i].xyz * ROOM, light = vec3(0.0);
	vec4 near = cloud_near[i], mid = cloud_mid[i], far = cloud_far[i], A = cloud_a[i], B = cloud_b[i], C = cloud_c[i], X = cloud_e[i];
	float through = 1.0, way_ = 0.0, all = 0.0, h0 = cloud_half[i].x;
	// the fine detail moves a skin by about so much; the skins are from the first to the last
	float amp = form == 1 ? min(1.5 * B.x + 0.02, 0.12) : min(0.04 + 1.5 * A.x, 0.1);
	float last = form == 1 ? max(B.y - 1.0, B.w > 0.0 ? B.w : 0.0) : 0.0, gap = max(mid.w, 1e-3), top = (near.w - 1.0) * gap;
	vec3 p1 = from + way * t, turn_axis = axis_of(s, 3);
	if (torn) p1 = own * unwound(p1, tide);
	vec4 V1 = film_at(p1, form, block, box);
	float after = form == 1 ? 1.0 + V1.x / V1.w : V1.x;
	for (int k = 0; k < 220 && through > 0.02 && t < t1; k++) {
		vec3 p0 = p1;
		vec4 V0 = V1;
		float before = after, dot_ = px * max(b0 + t, 0.001);
		// how far it is to the nearest skin, with its fine detail
		float clear;
		if (form == 1) {
			float turn = B.w > 0.0 ? fract(atan(p0.y, p0.x) / 6.2832 + 0.5) : 0.0;
			clear = abs(before - 1.0 + (clamp(round((1.0 - before) / B.z - turn), 0.0, last) + turn) * B.z) * V0.w;
		} else {
			clear = abs(before - clamp(round(before / gap), 0.0, near.w - 1.0) * gap);
			// between the sheets of a stack no step is shorter than a part of the gap: the light of each one is exact
			clear = (near.w > 1.5 ? max(clear, 0.5 * gap) : clear) / V0.w;
		}
		float least = max(1.2 * dot_, 0.012 * clamp(sqrt(max(b0 + t, 0.0)), 0.3, 1.0)) * (1.0 + 4.0 * (1.0 - through));
		// where the sheet gives so little light that you can hardly see it, the steps are long
		if (form == 4) least *= 1.0 + 6.0 * (1.0 - smoothstep(0.0, 0.06, V0.y * strong * cloud_at[i].w));
		float most = 0.15 + 0.30 * max(length(p0 / box) - 1.0, 0.0);
		float dt = min(min(least + 0.4 * clear, max(most, least)), t1 - t);
		vec3 x = from + way * (t + dt);
		float edge_ = 1.0, hit = t + 0.5 * dt;
		p1 = x;
		if (torn) {
			edge_ = 1.0 - smoothstep(0.5, 1.0, length(x / limit));
			p1 = own * unwound(x, tide);
		}
		V1 = film_at(p1, form, block, box);
		float gas = 0.0, dark = 0.0, sharp = max(dot_, dt);
		vec3 tint = vec3(0.0), p = 0.5 * (p0 + p1);
		vec4 V = 0.5 * (V0 + V1);
		if (form == 1) {
			after = 1.0 + V1.x / V1.w;
			float size = V.w, gate = 1.0 - smoothstep(2.0 * amp, 3.0 * amp, max(max(after - 1.0, 1.0 - (max(B.y - 1.0, B.w) + 1.0) * B.z - after), 0.0));
			if (gate > 0.0) {
				vec3 out_ = normalize(p1 + 1e-6), lay = normalize(mix(normalize(cross(out_, turn_axis) + 1e-6), out_, X.z));
				after += gate * fine(p1, lay, sharp, amp, 1e9, 1e9, i, 1.0);
			}
			float q = 0.5 * (before + after);
			float turn = B.w > 0.0 ? fract(atan(p.y, p.x) / 6.2832 + 0.5) : 0.0;
			float one = clamp(round((1.0 - q) / B.z - turn), 0.0, last), place = 1.0 - (one + turn) * B.z, off = (q - place) / B.x;
			float part = cross_at(before - place, after - place);
			vec3 at = mix(p0, p1, part);
			float thin = max(B.x * (1.0 - 0.2 * mid.w), dot_ / size), lit = 0.0;
			float j0 = clamp(round((1.0 - max(before, after)) / B.z - turn), 0.0, last), j1 = clamp(round((1.0 - min(before, after)) / B.z - turn), j0, min(last, j0 + 4.0));
			for (float j = j0; j <= j1; j += 1.0) {
				float z = 1.0 - (j + turn) * B.z;
				lit += (0.5 * sheet_in(before - z, after - z, thin) + 0.13 * sheet_in(before - z, after - z, 3.5 * thin + 0.05)) / thin * B.x * exp(-0.35 * j);
			}
			lit += 0.30 * B.x * exp(-2.0 * abs(q - 1.0)) * (0.2 + 1.3 * V.y) * (1.0 - 0.6 * mid.w * smoothstep(0.0, 0.4, 1.0 - q)) * exp(-0.35 * one);
			if (lit > 1e-5) {
				float net = C.x > 0.0 ? ridge(mist_at(at * C.y * 0.11 + s.zxy).x) * ridge(mist_at(at * C.y * 0.17 - s).y) : 0.0;
				gas = lit * (0.30 + 0.15 * C.x + 1.9 * C.x * net) * (0.45 + 1.1 * mist_at(at * near.w * 0.09 + s).y) / (1.0 + 0.8 * C.x);
			}
			gas *= mix(1.0, smoothstep(-0.35, 0.55, dot(at / max(length(at), 1e-4), cloud_star[i].xyz) + 1.2 * (V.z - 0.5)), C.z);
			float fill = C.w > 0.0 && q < 1.3 ? C.w * exp(-2.5 * q * q) * (0.35 + 1.1 * ridge(mist_at(p * 1.3 - s).x)) * (1.0 - smoothstep(0.9, 1.3, q)) : 0.0;
			dark = gas * far.w * 1.2;
			gas = gas * 0.085 / max(B.x * size, 0.01) + 0.6 * fill;
			float wr = max(0.012, 0.5 * dot_), extra = 0.0;
			for (int j = 0; j < int(X.x + 0.5); j++) {
				float up_ = j == 0 ? 0.0 : (j == 1 ? 0.45 : -0.45) * h0, R = h0 * (j == 0 ? 0.62 : 0.42);
				extra += 0.09 / wr * thread_in(vec2(length(p0.xy) - R, p0.z - up_), vec2(length(p1.xy) - R, p1.z - up_), wr);
			}
			vec3 tip = vec3(0.0, 0.0, h0 * (1.0 + A.x) * 1.08);
			extra += X.w * 2.5 * (exp(-dot(p - tip, p - tip) / 0.004) + exp(-dot(p + tip, p + tip) / 0.004));
			tint = off < 0.0 ? mix(mid.rgb, near.rgb, min(-off, 1.0)) : mix(mid.rgb, far.rgb, min(off, 1.0));
			tint = mix(tint, near.rgb, fill / (fill + gas + 0.01));
			tint = mix(tint, near.rgb, extra / (extra + gas + 1e-5));
			gas += extra;
		} else {
			after = V1.x;
			float w = max(A.x, dot_);
			float gate = 1.0 - smoothstep(2.0 * amp, 3.0 * amp, abs(after - clamp(round(after / gap), 0.0, near.w - 1.0) * gap));
			gate *= smoothstep(0.02, 0.06, V1.y * strong * cloud_at[i].w);
			if (gate > 0.0) after += gate * fine(p1, normalize(vec3(0.15, 1.0, 0.0)), sharp, amp, 1e9, 1e9, i, 1.0);
			// the soft light of all layers together: the voxels know enough about it
			float at = clamp(0.5 * (before + after) / gap, 0.0, near.w - 1.0), many = max(near.w - 1.0, 1.0);
			float g = (0.12 * stack_in(before, after, 3.0 * w + 0.02, gap, near.w) + 0.025 * stack_in(before, after, 8.0 * w + 0.10, gap, near.w)) * 0.13 / w;
			g *= 1.1 * V.y * exp(-3.5 * at / max(near.w, 7.0));
			vec3 lit = g * mix(mix(near.rgb, mid.rgb, smoothstep(0.25, 0.65, V.z)), far.rgb, near.w > 1.5 ? at / many : 0.3);
			gas = g;
			// the sheets themselves: only those that this step meets, with their pattern
			vec2 n, m;
			bool merged = gap < w;
			float l0 = max(ceil((min(before, after) - 2.0 * w) / gap), 0.0), l1 = min(floor((max(before, after) + 2.0 * w) / gap), near.w - 1.0);
			if (merged && l1 >= l0) l0 = l1 = round(at);
			for (float layer = l0; layer <= min(l1, l0 + 7.0); layer += 1.0) {
				float z = layer * gap;
				g = 0.5 * (merged ? stack_in(before, after, w, gap, near.w) : sheet_in(before - z, after - z, w)) * 0.13 / w;
				if (g < 1e-4) continue;
				g *= sheet_body(mix(p0, p1, cross_at(before - z, after - z)), layer, i, n, m);
				gas += g;
				lit += g * mix(mix(near.rgb, mid.rgb, smoothstep(0.25, 0.65, n.x)), far.rgb, near.w > 1.5 ? layer / many : smoothstep(0.45, 0.8, m.y));
			}
			float soft = V.y * 0.35 * behind_in(before, after, 3.0 + C.w);
			gas += soft;
			lit += soft * mix(near.rgb, mid.rgb, smoothstep(0.25, 0.65, V.z));
			tint = lit / max(gas, 1e-6);
			dark = far.w * 0.35 * gas;
		}
		float end = (1.0 - smoothstep(0.35, 1.0, length(p / (cloud_limit[i].xyz + wide_)))) * edge_ * (1.0 - exp(-sq(max(b0 + hit, 0.0) / near_eye)));
		vec3 more_ = through * tint * gas * end * strong * dt;
		light += more_;
		all += more_.r + more_.g + more_.b;
		way_ += (more_.r + more_.g + more_.b) * max(b0 + hit, 0.0);
		through *= exp(-(dark + 0.15 * gas) * end * dt);
		t += dt;
	}
	if (all > 1e-9) where = way_ / all;
	float sum = dot(light, vec3(0.3, 0.5, 0.2)) + 1e-6;
	return vec4(light * (1.0 - exp(-1.4 * sum)) / (1.4 * sum), through);
}

// JET: how wide the hollow round it is
float hollow(float z, int i) {
	vec4 A = cloud_a[i];
	float h = abs(z), bowl = 0.5 * A.y * pow(h + 1e-12, A.z), cone = 0.09 * h + 1e-12;
	return 2.6 * (A.x + bowl * cone / (bowl + cone)) + 0.03 * h / (h + 0.3);
}
// JET and THREAD: thin lines. The light of a line is counted between the two ends of a step, so it is never lost. The steps
// are short near a line or a skin, by the way to it. A jet is made of exact forms and has no voxels.
vec4 voxel_line(vec3 d, int i, out float where) {
	vec3 c = cloud_at[i].xyz;
	where = length(c);
	float b0 = dot(c, d), wide_ = cloud_z[i].w;
	vec3 low = c - d * b0;
	vec4 tide = cloud_tide[i];
	bool torn = tide.z > 0.0;
	if (torn) wide_ = min(wide_, 1.5);
	float size_ = torn ? length(cloud_long[i].xy) : 1.0;
	if (dot(low, low) >= sq(size_ + wide_) || b0 < -size_ - wide_) return vec4(0.0, 0.0, 0.0, 1.0);
	mat3 own = transpose(mat3(cloud_x[i].xyz, cloud_y[i].xyz, cloud_z[i].xyz));
	vec3 limit = (torn ? cloud_long[i].xxy : cloud_limit[i].xyz) + wide_, from = torn ? -low : own * -low, way = torn ? d : own * d;
	vec3 f1 = from / limit, w1 = way / limit;
	float a = dot(w1, w1), b = dot(f1, w1), h2 = b * b - a * (dot(f1, f1) - 1.0);
	if (h2 <= 0.0) return vec4(0.0, 0.0, 0.0, 1.0);
	h2 = sqrt(h2);
	float t0 = max((-b - h2) / a, -b0), t1 = (-b + h2) / a, t = t0;
	int block = int(cloud_long[i].w + 0.5) - 1, form = int(cloud_x[i].w + 0.5);
	float px = slope.y / 200.0, near_eye = min(NEAR, 0.6 / max(cloud_noise[i].w, 1e-6)), strong = cloud_y[i].w;
	vec3 s = cloud_noise[i].xyz, box = cloud_limit[i].xyz * ROOM, light = vec3(0.0);
	vec4 near = cloud_near[i], mid = cloud_mid[i], far = cloud_far[i], A = cloud_a[i], B = cloud_b[i], C = cloud_c[i], D = cloud_d[i];
	float through = 1.0, way_ = 0.0, all = 0.0, foot = max(length(from), px * abs(b0)) + 1e-12;
	const vec3 BUBBLE = vec3(0.30, 0.30, 0.26);
	// JET: its fine detail is on the skin of the hollow round it. A ray meets the skin of each of the two sides two times: the
	// detail is read at these places, so it stays on the gas when the eye goes round it, and no step can miss it or make it
	// soft. Each side is searched alone: else the search jumps from one to the other, and that is a line in the picture.
	vec4 skin = vec4(1.0);  // in and out for z < 0, in and out for z > 0
	vec2 skin_mid = vec2(0.0), skin_half = vec2(0.0);
	float side_ = length(way.xy) / length(way);
	if (form == 3 && side_ > 0.1) {
		float flat_ = dot(way.xy, way.xy), z0 = from.z + way.z * t0, z1 = from.z + way.z * t1;
		for (int e = 0; e < 4; e++) {
			int lobe = e / 2;
			float end_ = lobe == 0 ? -1.0 : 1.0;
			if (max(end_ * z0, end_ * z1) < -0.06) continue;
			float to = clamp(-dot(from.xy, way.xy) / flat_, t0, t1), mid_ = to, slant = 1.0;
			vec3 q = from + way * to;
			for (int n = 0; n < 6; n++) {
				float h = clamp(end_ * q.z, 0.0, 1.3), wall = hollow(h, i);
				vec2 o = from.xy - jet_axis(end_ * h, i);
				mid_ = -dot(o, way.xy) / flat_;
				vec2 low_ = o + way.xy * mid_;
				float in_ = max(sq(wall) - dot(low_, low_), 0.0);
				slant = sqrt(in_) / wall;
				to = mix(to, mid_ + (e % 2 == 0 ? -1.0 : 1.0) * sqrt(in_ / flat_), n == 0 ? 1.0 : 0.7);
				q = from + way * to;
			}
			// past the tip there is no skin: the detail fades out before it, else the pattern has a fold there
			float tip = 1.0 - smoothstep(0.8, 1.2, end_ * q.z);
			q.z = clamp(q.z, -1.2, 1.2);
			float one = fine_gain(q, vec3(0.0, 0.0, 1.0), px * max(b0 + to, 0.001) / max(slant, 0.25), 1.4, i) * mix(1.0, 0.3 + 1.4 * mist_at(vec3(0.0, 0.0, q.z * 3.0) + s).x, D.y);
			skin[e] = mix(1.0, one, tip * smoothstep(0.1, 0.4, side_));
			skin_mid[lobe] = mid_;
			skin_half[lobe] = abs(to - mid_);
		}
	}
	vec3 p1 = from + way * t;
	if (torn) p1 = own * unwound(p1, tide);
	vec2 e1 = form == 3 ? p1.xy - jet_axis(p1.z, i) : across(p1, i);
	vec4 V1 = form == 5 ? film_at(p1, 1, block, box) : vec4(0.0);
	for (int k = 0; k < 200 && through > 0.02 && t < t1; k++) {
		vec3 p0 = p1;
		vec2 e0 = e1;
		vec4 V0 = V1;
		float dot_ = px * max(b0 + t, 0.0), dt, bowl, cone, gas = 0.0, dark = 0.0, hit = t;
		if (form == 3) {
			float h = abs(p0.z), rho = length(e0);
			bowl = 0.5 * A.y * pow(h + 1e-12, A.z);
			cone = 0.09 * h + 1e-12;
			float glove = 2.6 * (A.x + bowl * cone / (bowl + cone)) + 0.03 * h / (h + 0.3);
			// a jet has small detail near its source: there the steps are a part of the way to it
			dt = min(0.115 * min(sqrt(t * t + 0.36), 3.0 * sqrt(t * t + foot * foot)), 0.3 * rho + 0.2 * glove + 0.2 * max(h - 1.25, 0.0));
			if (D.x > 0.0) dt = min(dt, 0.4 * 0.26 * abs(length((p0 - vec3(0.0, 0.0, 0.70 * sign(p0.z))) / BUBBLE) - 1.0) + 0.012);
			if (C.z > 0.0) {
				vec2 o = e0 / C.z;
				dt = min(dt, C.z * (0.05 + 0.2 * abs((h - 0.93) / C.z + 1.6 * dot(o, o)) + 0.3 * max(dot(o, o) - 1.5, 0.0)));
			}
		} else {
			// where the thin gas is dense the steps are short too: it has fine detail
			float most = 0.12 + 0.30 * max(length(p0 / box) - 1.0, 0.0), w = max(A.y, 0.7 * dot_);
			dt = min(0.012 + 0.4 * max(V0.x - 1.5 * w, 0.0), 1.0 / mix(1.0 / most, 1.0 / 0.035, smoothstep(0.0, 0.6, V0.y))) * (1.0 + 3.0 * (1.0 - through));
		}
		dt = min(max(dt, 1.2 * dot_ + 1e-12), t1 - t);
		vec3 x = from + way * (t + dt), tint = vec3(0.0);
		float edge_ = 1.0;
		p1 = x;
		if (torn) {
			edge_ = 1.0 - smoothstep(0.5, 1.0, length(x / limit));
			p1 = own * unwound(x, tide);
		}
		vec3 p = 0.5 * (p0 + p1);
		if (form == 3) {
			// a: base, open, collimate, wobble; b: turns, knots, knot_gap, knot_size; c: knot_gain, bend, head_size,
			// head_glow; d: cocoon, flicker; near.w: far_jet, mid.w: sheath
			e1 = p1.xy - jet_axis(p1.z, i);
			vec2 over = e1 - e0;
			// what changes along the jet is read where the ray is nearest to the axis in this step
			float part = clamp(-dot(e0, over) / max(dot(over, over), 1e-20), 0.0, 1.0);
			vec3 at = mix(p0, p1, part);
			float h = abs(at.z), side = at.z < 0.0 ? near.w : 1.0;
			hit = t + dt * part;
			dot_ = px * max(b0 + hit, 0.0);
			bowl = 0.5 * A.y * pow(h + 1e-12, A.z);
			cone = 0.09 * h + 1e-12;
			float wide = A.x + bowl * cone / (bowl + cone), w = max(wide, dot_), beads = 0.0;
			vec2 n = mist_at(vec3(at.xy * 0.9, at.z * 0.35) + s);
			if (B.y > 0.5) {
				float g = h / B.z, one = clamp(round(g), 1.0, B.y);
				beads = C.x * exp(-sq((g - one) * B.z / max(B.w, 0.012)));
			}
			float fade = exp(-1.6 * h) * (1.0 - smoothstep(0.6, 1.25, h));
			gas = (0.6 * thread_in(e0, e1, w) + 0.10 * thread_in(e0, e1, 3.0 * w) + 0.007 * thread_in(e0, e1, 12.0 * w)) * (0.12 / w) * fade * (0.45 + 1.1 * n.x + beads);
			float glove = 2.6 * wide + 0.03 * h / (h + 0.3);
			gas += (0.25 + mid.w) * 2.0 * max(thread_in(e0, e1, 1.25 * glove) - 0.9 * thread_in(e0, e1, 0.75 * glove), 0.0) * ridge(mist_at(vec3(at.xy * 1.6, at.z * 0.5) - s).y) * fade;
			if (C.z > 0.0) {
				vec2 o0 = e0 / C.z, o1 = e1 / C.z;
				float g0 = (abs(p0.z) - 0.93) / C.z + 1.6 * dot(o0, o0), g1 = (abs(p1.z) - 0.93) / C.z + 1.6 * dot(o1, o1), cut = cross_at(g0, g1);
				vec2 o = mix(o0, o1, cut);
				float rim = exp(-2.2 * dot(o, o)) * (1.0 - exp(-sq(max(b0 + t + dt * cut, 0.0) / near_eye)));
				gas += (0.4 + C.w) * 0.10 / (0.12 * C.z) * (0.5 * sheet_in(g0, g1, 0.12) + 0.15 * sheet_in(g0, g1, 0.45)) * rim * (0.3 + 1.2 * ridge(n.y));
			}
			vec2 out_ = smoothstep(-0.5, 0.5, (vec2(hit) - skin_mid) / max(skin_half, vec2(0.02)));
			gas *= mix(mix(skin.x, skin.y, out_.x), mix(skin.z, skin.w, out_.y), smoothstep(-0.05, 0.05, at.z));
			tint = mix(near.rgb, mix(mid.rgb, far.rgb, smoothstep(0.45, 0.9, h)), smoothstep(0.0, 0.25, h) * (1.0 - 0.5 * min(beads, 1.0)));
			if (D.x > 0.0) {
				// the bubble round each end. Its pattern is read where the ray goes through its skin.
				vec3 mid_ = vec3(0.0, 0.0, 0.70 * sign(p.z));
				float v0 = length((p0 - mid_) / BUBBLE) - 1.0, v1 = length((p1 - mid_) / BUBBLE) - 1.0;
				float bub = D.x * (0.25 * sheet_in(v0, v1, 0.06) + 0.08 * sheet_in(v0, v1, 0.25) + 0.03 * smoothstep(0.0, -0.6, v1));
				if (bub > 1e-4) bub *= 0.4 + 1.2 * ridge(mist_at(mix(p0, p1, cross_at(v0, v1)) * 1.7 + s).y);
				tint = mix(tint, far.rgb, bub / (bub + gas + 1e-5));
				gas += bub;
			}
			gas *= side;
		} else {
			// a: threads, thin, gap, uneven; b: bend, arch, twist, fan; c: bead, beads, fade, cross; near.w: short_side,
			// mid.w: kinks, far.w: dust; limit.w: the other angle, half.w: branch; d: braid, braid_turns
			V1 = film_at(p1, 1, block, box);
			e1 = across(p1, i);
			hit = t + 0.5 * dt;
			vec4 V = 0.5 * (V0 + V1);
			float w = max(A.y, 0.7 * dot_), out_ = length(p - clamp(p, -box, box));
			gas = V.y * exp(-8.0 * out_);
			float other = gas * V.z;
			if (min(V0.x, V1.x) < 2.5 * w + dt + 0.04) {
				for (int j = 0; j < int(A.x + 0.5); j++) {
					vec4 T = one_thread(p.x, j, i);
					float one = T.z * (0.35 + 1.3 * V.w) * thread_in(e0 - T.xy, e1 - T.xy, w) * (0.035 / w) * (1.0 + T.w);
					gas += one;
					if (j % 2 == 1) other += one;
				}
				if (C.w > 0.0) {
					float angle = cloud_limit[i].w, g = max(A.z, 0.06);
					vec2 f = vec2(sin(angle), -cos(angle));
					float g0 = dot(vec2(p0.x, e0.x), f), g1 = dot(vec2(p1.x, e1.x), f), m = clamp(round(0.5 * (g0 + g1) / g), -6.0, 6.0) * g;
					gas += C.w * thread_in(vec2(g0 - m, e0.y), vec2(g1 - m, e1.y), w) * (0.025 / w) * smoothstep(0.3, 0.7, mist_at(vec3(m * 1.9, p.x * 0.7, 0.2) + s).y) * (0.3 + 1.4 * V.w) * (1.0 - smoothstep(0.3, 0.9, abs(p.x)));
				}
			}
			tint = mix(mix(near.rgb, mid.rgb, smoothstep(-0.9, 0.0, p.x)), far.rgb, smoothstep(0.1, 0.9, p.x + 0.8 * (V.w - 0.5)));
			tint = mix(tint, cloud_e[i].rgb, D.x * other / max(gas, 1e-6));
			if (gas > 1e-3) gas *= fine_gain(p, vec3(1.0, 0.0, 0.0), max(dot_, dt), 0.8, i);
			dark = far.w * 0.3 * gas;
		}
		float end = (1.0 - smoothstep(0.35, 1.0, length(p / (cloud_limit[i].xyz + wide_)))) * edge_;
		vec3 more_ = through * tint * gas * end * strong * dt;
		light += more_;
		all += more_.r + more_.g + more_.b;
		way_ += (more_.r + more_.g + more_.b) * max(b0 + hit, 0.0);
		through *= exp(-(dark + 0.15 * gas) * end * dt);
		t += dt;
	}
	if (all > 1e-9) where = way_ / all;
	float sum = dot(light, vec3(0.3, 0.5, 0.2)) + 1e-6;
	return vec4(light * (1.0 - exp(-1.4 * sum)) / (1.4 * sum), through);
}

// WAKE, DISC and the core: exact forms too, with no voxels. A bow and a disc are thin skins, a tail is a soft line; the core
// is a flat ring of gas. The steps are short near them and long elsewhere.
vec4 voxel_rest(vec3 d, int i, out float where) {
	vec3 c = cloud_at[i].xyz;
	where = length(c);
	float b0 = dot(c, d), wide_ = cloud_z[i].w;
	vec3 low = c - d * b0;
	vec4 tide = cloud_tide[i];
	bool torn = tide.z > 0.0;
	if (torn) wide_ = min(wide_, 1.5);
	float size_ = torn ? length(cloud_long[i].xy) : 1.0;
	if (dot(low, low) >= sq(size_ + wide_) || b0 < -size_ - wide_) return vec4(0.0, 0.0, 0.0, 1.0);
	mat3 own = transpose(mat3(cloud_x[i].xyz, cloud_y[i].xyz, cloud_z[i].xyz));
	vec3 limit = (torn ? cloud_long[i].xxy : cloud_limit[i].xyz) + wide_, from = torn ? -low : own * -low, way = torn ? d : own * d;
	vec3 f1 = from / limit, w1 = way / limit;
	float a = dot(w1, w1), b = dot(f1, w1), h2 = b * b - a * (dot(f1, f1) - 1.0);
	if (h2 <= 0.0) return vec4(0.0, 0.0, 0.0, 1.0);
	h2 = sqrt(h2);
	float t0 = max((-b - h2) / a, -b0), t1 = (-b + h2) / a, t = t0;
	int block = int(cloud_long[i].w + 0.5) - 1, form = int(cloud_x[i].w + 0.5);
	float px = slope.y / 200.0, near_eye = min(NEAR, 0.6 / max(cloud_noise[i].w, 1e-6)), strong = cloud_y[i].w;
	vec3 s = cloud_noise[i].xyz, box = cloud_limit[i].xyz * ROOM, light = vec3(0.0);
	vec4 near = cloud_near[i], mid = cloud_mid[i], far = cloud_far[i], A = cloud_a[i], B = cloud_b[i], C = cloud_c[i], D = cloud_d[i];
	float through = 1.0, way_ = 0.0, all = 0.0, foot = max(length(from), px * abs(b0)) + 1e-12;
	// WAKE: its fine detail is on the skin of the tail that looks at the eye, and is read there once
	float skin = 1.0, before = 0.0, after = 0.0;
	if (form == 6) {
		float flat_ = dot(way.yz, way.yz), tj = clamp(-dot(from.yz, way.yz) / max(flat_, 1e-9), t0, t1);
		vec3 q = from + way * tj;
		if (torn) q = own * unwound(q, tide);
		float back_ = clamp((cloud_star[i].x - q.x) / B.x, 0.0, 1.6), wide = A.x * (1.0 + B.y * pow(back_ + 1e-3, 0.6));
		float at = max(tj - sqrt(max(sq(wide) - dot(q.yz, q.yz), 0.0) / max(flat_, 1e-9)), t0);
		q = from + way * at;
		if (torn) q = own * unwound(q, tide);
		skin = mix(1.0, fine_gain(q, vec3(1.0, 0.0, 0.0), px * max(b0 + at, 0.001), 1.4, i), smoothstep(0.1, 0.4, sqrt(flat_) / length(way)));
	}
	// The core: each step reads its fine detail, so it has depth, but that is soft. A little more, and sharp, comes from
	// where the ray goes through the plane of the ring. From the side there is no such place.
	float flat_on = 0.0;
	if (form == 2) {
		flat_on = smoothstep(0.08, 0.25, abs(way.z) / length(way));
		float at = -from.z / (abs(way.z) < 1e-6 ? 1e-6 : way.z);
		vec3 q = from + way * at;
		if (at > t0 && at < t1 && flat_on > 0.0) skin = fine_gain(q, normalize(vec3(-q.y, q.x, 0.0) + 1e-6), px * max(b0 + at, 0.001) * length(way) / abs(way.z), 1.0, i);
	}
	vec3 p1 = from + way * t;
	if (torn) p1 = own * unwound(p1, tide);
	if (form == 6 && A.w > 0.0) after = bow(p1, i);
	for (int k = 0; k < 200 && through > 0.02 && t < t1; k++) {
		vec3 p0 = p1;
		before = after;
		float dot_ = px * max(b0 + t, 0.0), dt, gas = 0.0, dark = 0.0;
		float least = max(1.2 * dot_, 0.012 * clamp(sqrt(max(b0 + t, 0.0)), 0.3, 1.0)) * (1.0 + 4.0 * (1.0 - through));
		if (form == 7) {
			float q = length(p0.xy) + 1e-3, h = max(A.z * pow(q, 1.0 + A.w), 0.5 * dot_), off = abs(p0.z - C.w * 0.4 * p0.x * abs(p0.x));
			dt = least + 0.3 * h + 0.4 * off + 0.3 * max(q - 1.4, 0.0);
		} else if (form == 2) {
			float q = length(p0.xy), thick = 0.03 + 0.10 * q;
			dt = 0.25 * thick + 0.4 * max(abs(p0.z) - 2.0 * thick, 0.0) + 0.3 * max(q - 1.2, 0.0);
		} else {
			float so = A.x * A.y, h = clamp((cloud_star[i].x - p0.x) / B.x, 0.0, 1.6), wide = A.x * (1.0 + B.y * pow(h + 1e-3, 0.6));
			// the tail sways: so far from the middle it can be
			float sway = h * (0.35 * C.z + 0.5 * B.z + (cloud_d[i].x > 0.01 ? 0.5 * B.x * tan(cloud_d[i].y) : 0.0)) + 0.7 * mid.w * wide;
			dt = 0.3 * wide + 0.35 * max(length(p0.yz) - 1.5 * wide - sway, 0.0) + 0.3 * max(p0.x - cloud_star[i].x - 0.2 * B.x, 0.0);
			if (A.w > 0.0) {
				float off = abs(before + 0.3 * clamp(round(-before / 0.3), 0.0, near.w - 1.0));
				dt = min(dt, least + 0.3 * so * off);
			}
		}
		dt = min(max(min(dt, 0.35), 1.2 * dot_ + 1e-12), t1 - t);
		vec3 x = from + way * (t + dt), tint = vec3(0.0);
		float edge_ = 1.0, hit = t + 0.5 * dt;
		p1 = x;
		if (torn) {
			edge_ = 1.0 - smoothstep(0.5, 1.0, length(x / limit));
			p1 = own * unwound(x, tide);
		}
		vec3 p = 0.5 * (p0 + p1);
		if (form == 2) {
			float q = length(p.xy) + 1e-3, turn = atan(p.y, p.x);
			float f = folds(vec3(p.xy * 1.5, p.z * 3.0) + s);
			float arm = pow(0.5 + 0.5 * cos(3.0 * turn - 5.5 * log(q) + 4.0 * f), 3.0);
			float ring = exp(-sq((q - 0.55) / 0.22)) + 1.3 * arm * smoothstep(0.02, 0.12, q) * exp(-q * 3.0);
			gas = ring * exp(-sq(p.z / (0.03 + 0.10 * q))) * (0.12 * smoothstep(0.3, 0.7, f) + pow(1.0 - abs(2.0 * f - 1.0), 5.0) * (0.3 + 1.2 * mist_at(p * vec3(3.1, 3.1, 6.0) + s).y)) * 5.0;
			if (gas > 1e-4) gas *= fine_gain(p, normalize(vec3(-p.y, p.x, 0.0) + 1e-6), max(dot_, 0.4 * dt), 2.2, i) * mix(1.0, skin, flat_on);
			dark = gas * 0.5;
			tint = mix(near.rgb, far.rgb, smoothstep(0.1, 0.7, q)) * (0.6 + 1.6 * exp(-q * 5.0));
		} else if (form == 6) {
			float head = cloud_star[i].x, so = A.x * A.y, back_ = (head - p.x) / B.x;
			vec2 n = mist_at(vec3(p.x * 0.25, p.yz * 1.1) + s), m = mist_at(vec3(p.x * 0.8, p.yz * 2.6) - s);
			if (A.w > 0.0) {
				after = bow(p1, i);
				float w = max(0.6 * A.z, dot_ / so);
				for (float j = 0.0; j < near.w; j += 1.0) {
					float z = -0.3 * j, part = cross_at(before - z, after - z);
					float in_it = 0.5 * sheet_in(before - z, after - z, w) + 0.12 * sheet_in(before - z, after - z, 3.0 * w + 0.1);
					vec3 at = mix(p0, p1, part);
					in_it *= exp(-0.30 * dot(at.yz, at.yz) / (so * so) - 0.7 * j);
					if (in_it < 1e-4) continue;
					// near the eye it goes out slowly, at the place of the bow
					in_it *= 1.0 - exp(-sq(max(b0 + t + dt * part, 0.0) / near_eye));
					gas += in_it * (0.35 + 1.2 * ridge(mist_at(vec3(at.x * 0.8, at.yz * 2.6) - s).x));
				}
				gas *= (0.4 + 0.4 * A.w) * 0.09 / (w * so);
				tint = near.rgb;
			}
			if (back_ > -0.1) {
				// d: tail_split, split_angle, puffs, neck
				vec4 D = cloud_d[i];
				float h = clamp(back_, 0.0, 1.6), wide = A.x * (1.0 + B.y * pow(h + 1e-3, 0.6)) * (1.0 - D.w * exp(-sq((h - 0.12) / 0.08)));
				vec2 axis = 0.35 * C.z * h * (vec2(n.y, mist_at(vec3(p.x * 0.4, 0.2, 0.7) + s).x) - 0.5) * 2.0 + vec2(0.5 * B.z * h * sin(6.2832 * B.w * h), 0.0);
				axis.x += mid.w * wide * 0.7 * sin(p.x / max(3.0 * wide, 0.05)) * smoothstep(0.1, 0.4, h);
				float w = max(wide, dot_);
				float strands = ridge(mist_at(vec3(p.x * 0.22, p.yz * clamp(0.35 * C.y, 1.0, 6.0) / max(wide, 0.05) * 0.10) + s.zxy).x);
				// a split tail: two, at an angle, from where the head is
				vec2 apart = vec2(tan(D.y) * 0.5 * h * B.x * step(0.01, D.x), 0.0);
				float tail = 0.0;
				for (int k = 0; k < (D.x > 0.01 ? 2 : 1); k++) {
					vec2 a = axis + (k == 0 ? apart : -apart);
					tail += (k == 0 ? 1.0 : D.x) * (0.7 * thread_in(p0.yz - a, p1.yz - a, w) + 0.08 * thread_in(p0.yz - a, p1.yz - a, 3.0 * w + 0.03));
				}
				tail *= 0.16 / w * exp(-2.2 * h) * (1.0 - smoothstep(0.3, 1.5, h)) * smoothstep(-0.12, 0.10, back_);
				// lumps along it
				if (D.z > 0.5) tail *= 0.6 + 1.6 * exp(-sq((fract(h * D.z * 0.6 + s.x) - 0.5) / 0.12));
				tail *= skin;
				tail *= mix(0.6, 1.7 * strands, 0.8) * (0.5 + 0.5 * C.x * ridge(m.y) + 0.5 * m.x);
				tint = mix(tint, mix(mid.rgb, far.rgb, h), tail / (tail + gas + 1e-4));
				gas += tail;
				dark = C.w * 0.4 * tail;
			}
		} else {
			float w0 = C.w * 0.4 * p0.x * abs(p0.x), w1 = C.w * 0.4 * p1.x * abs(p1.x);
			float cut = cross_at(p0.z - w0, p1.z - w1);
			hit = t + dt * cut;
			// Its pattern is read where the ray goes through the disc, also by a step that does not get there: else each step
			// draws rings of its own. (Not farther away than 12 times the way out of the disc: a ray can go along it.)
			float o0 = p0.z - w0, o1 = p1.z - w1, reach_ = 12.0 * min(abs(o0), abs(o1)) / max(length(p1 - p0), 1e-9);
			vec3 c = mix(p0, p1, clamp(o0 / (abs(o0 - o1) < 1e-7 ? 1e-7 : o0 - o1), -reach_, 1.0 + reach_));
			// from the side a pixel has more of the disc in it
			float slant_dot = dot_ / clamp(abs(o1 - o0) / max(length(p1 - p0), 1e-9), 0.1, 1.0);
			// d: spokes, shepherds, clumps, clump_count; e.x: off_centre. The rings need not be round the star.
			vec4 D = cloud_d[i];
			vec2 rim_ = c.xy - vec2(0.6 * cloud_e[i].x * length(c.xy), 0.0);
			float q = length(rim_) + 1e-3, turn = atan(c.y, c.x), h = max(A.z * pow(q, 1.0 + A.w), 0.5 * dot_);
			float in_it = (0.7 * sheet_in(p0.z - w0, p1.z - w1, h) + 0.08 * sheet_in(p0.z - w0, p1.z - w1, 3.5 * h + 0.02)) * 0.10 / h;
			if (in_it > 1e-4 && q < 1.8) {
			float wind = turn - log(q) / C.y;
			// gas in a disc is drawn out into arms, also without strong ones
			vec2 n = mist_at(vec3(0.45 * cos(wind), 0.45 * sin(wind), 0.45 * log(q)) + s), m = mist_at(vec3(1.3 * cos(wind), 1.3 * sin(wind), 1.6 * q) - s);
			float dense = pow(max(q, A.x), -min(A.y, 1.5)) * smoothstep(0.5 * A.x, 1.3 * A.x + 0.08, q) * exp(-sq((q + 0.4 * (n.x - 0.5)) / 0.62));
			dense *= max(1.0 + C.z * 1.6 * cos(C.x * wind + 2.5 * (n.y - 0.5)), 0.05) * (0.25 + 1.1 * ridge(n.x) * (0.5 + m.x));
			if (B.x > 0.5) {
				float ring = q * min(B.x, 8.0);
				dense *= 1.0 - B.z * exp(-sq((fract(ring) - 0.5) / max(B.y * min(B.x, 8.0), 0.12)));
			}
			// dark spokes across the rings
			dense *= 1.0 - D.x * 0.75 * smoothstep(0.55, 0.85, mist_at(vec3(turn * 1.6, q * 0.15, 0.5) + s).x);
			// narrow bright rings with sharp edges, and bright clumps on their orbits
			for (int k = 0; k < int(D.y + 0.5); k++) dense += 1.4 * exp(-sq((q - 0.25 - 0.7 * fract(s.x * 3.1 + float(k) * 0.618)) / max(0.006, 0.8 * slant_dot)));
			for (int k = 0; k < int(D.w + 0.5); k++) {
				float r = 0.3 + 0.6 * fract(s.y * 5.7 + float(k) * 0.382), a = 6.2832 * fract(s.z * 2.3 + float(k) * 0.7236);
				vec2 d = rim_ - r * vec2(cos(a), sin(a));
				dense += 2.5 * D.z * exp(-dot(d, d) / 0.003);
			}
			if (dense > 1e-4) dense *= fine_gain(c, normalize(vec3(-c.y, c.x, 0.0) + 1e-6), slant_dot, 2.0, i);
			gas = in_it * dense;
			dark = min(far.w, 3.0) * 0.7 * gas;
			tint = mix(near.rgb, mid.rgb, smoothstep(0.0, 0.35, q));
			tint = mix(tint, far.rgb, smoothstep(0.35, 0.9, q)) * (0.6 + 0.35 / (q + 0.15));
			}
		}
		float end = (1.0 - smoothstep(0.35, 1.0, length(p / (cloud_limit[i].xyz + wide_)))) * edge_;
		if (form == 7) end *= 1.0 - exp(-sq(max(b0 + hit, 0.0) / near_eye));
		vec3 more_ = through * tint * gas * end * strong * dt;
		light += more_;
		all += more_.r + more_.g + more_.b;
		way_ += (more_.r + more_.g + more_.b) * max(b0 + hit, 0.0);
		through *= exp(-(dark + 0.15 * gas) * end * dt);
		t += dt;
	}
	if (all > 1e-9) where = way_ / all;
	float sum = dot(light, vec3(0.3, 0.5, 0.2)) + 1e-6;
	return vec4(light * (1.0 - exp(-1.4 * sum)) / (1.4 * sum), through);
}

// `where`: how far away the middle of its light is, in its radii
vec4 cloud(vec3 d, int i, float lot, float lot2, out float where) {
	vec3 c = cloud_at[i].xyz;
	where = length(c);
	float way_ = 0.0, all = 0.0;
	// far away: the part of the way that is only empty space goes first
	float b0 = dot(c, d);
	vec3 low = c - d * b0;
	float wide_ = cloud_z[i].w;
	// wound up: it is longer, and the ray goes in the directions of the galaxy
	vec4 tide = cloud_tide[i];
	bool torn = tide.z > 0.0;
	if (torn) wide_ = min(wide_, 1.5);
	float size_ = torn ? length(cloud_long[i].xy) : 1.0;
	if (dot(low, low) >= sq(size_ + wide_) || b0 < -size_ - wide_) return vec4(0.0, 0.0, 0.0, 1.0);
	mat3 own = transpose(mat3(cloud_x[i].xyz, cloud_y[i].xyz, cloud_z[i].xyz));
	vec3 box = torn ? cloud_long[i].xxy : cloud_limit[i].xyz;
	vec3 limit = box + wide_, from = torn ? -low : own * -low, way = torn ? d : own * d;
	vec3 f1 = from / limit, w1 = way / limit;
	float a = dot(w1, w1), b = dot(f1, w1), h = b * b - a * (dot(f1, f1) - 1.0);
	if (h <= 0.0) return vec4(0.0, 0.0, 0.0, 1.0);
	h = sqrt(h);
	float in_ = (-b - h) / a, t0 = max(in_, -b0), t1 = (-b + h) / a;
	if (t1 <= t0) return vec4(0.0, 0.0, 0.0, 1.0);
	int form = int(cloud_x[i].w + 0.5);
	float px = slope.y / 200.0, before = 0.0, size0;
	// a ray that goes only through the thin gas needs few steps, and so does a cloud that is small or faint
	vec3 f2 = from / (box * 1.12), w2 = way / (box * 1.12);
	float b2 = dot(f2, w2);
	// 1: through the middle, 0: only through the thin gas. All of it changes slowly, or bits would come in one frame.
	float rich = smoothstep(-0.30, 0.10, b2 * b2 / dot(w2, w2) - dot(f2, f2) + 1.0);
	// a long arc has more ways to go through
	float zone = 0.6 * max(size_, 1.0);
	// the thin gas of a faint cloud is too faint to see
	float some = mix(smoothstep(0.04, 0.16, cloud_at[i].w), 1.0, rich);
	if (some <= 0.0) return vec4(0.0, 0.0, 0.0, 1.0);
	// The steps end on balls round the middle of the cloud, fixed in it. So the steps do not move when the eye moves, and
	// what they cannot resolve stays in its place too. Else the gas boils, and bands swim over it. (Planes across the
	// sides of the cloud make seams where a ray changes from one side to the next.) Most balls are near the middle: the
	// thin gas far out has no detail. Not fewer for a far cloud: when their number changes, all steps move.
	// `from` is the point of the ray nearest to the middle, so a ball of radius R is at t = ±sqrt(R² - |from|²).
	float balls = 13.0 * (torn ? 1.0 + 0.8 * smoothstep(1.0, 4.0, size_) : 1.0);
	// Ball k has the radius zone sinh((k + lot) ds): each pixel has its balls a little bigger or smaller. Else each ball
	// is a thin band where the steps are too long for the gas, and they are seen as shells; so they are grain, and
	// space_back takes the mean of 3 x 3 pixels.
	float ds = arsinh(length(limit) / zone) / balls, old = t0, low2 = dot(from, from);
	// the first ball that the ray goes into, and how many it goes into (the last one is out of the cloud)
	float first_ball = max(floor(arsinh(sqrt(low2) / zone) / ds - lot) + 1.0, 0.0), inside_ = max(balls - first_ball + 1.0, 0.0);
	// between going in and out of the smallest one the step is long: three parts
	float deep = sqrt(max(sq(zone * sinh((first_ball + lot) * ds)) - low2, 0.0)), j = 0.0;
	float strong = cloud_y[i].w, through = 1.0;
	// NEBULA, SHELL, SHEET: near the eye a step is divided into 2 or 4 equal parts, so the fine detail there has steps. The parts are
	// fixed in the cloud, as the steps are, so they do not swim when the eye moves.
	float part_end = -1e30, part_dt = 0.0, beam = -1.0;
	vec3 light = vec3(0.0), s = cloud_noise[i].xyz;
	vec4 near = cloud_near[i], mid = cloud_mid[i], far = cloud_far[i], B = cloud_b[i], C = cloud_c[i];
	vec4 A = cloud_a[i];
	vec3 p1 = from + way * t0;
	if (torn) p1 = own * unwound(p1, tide);
	if (form == 1) before = shell(p1, i, size0);
	if (form == 4) before = curtain(p1, i);
	if (form == 0) {
		float haze, detail;
		vec3 lay;
		before = nebula_fine(p1, i, px * max(b0 + t0, 0.001), haze, lay, detail);
	}
	// A ray can go in and out of a round surface in one step, and then both hits are lost: a hole. So one step ends where
	// the ray is deepest in it.
	float bend = 1e9;
	if (form == 1 && !torn) {
		vec3 k = vec3(1.0, cloud_half[i].w, 1.0);
		bend = -dot(from * k, way * k) / dot(way * k, way * k);
	}
	if (form == 6 && A.w > 0.0) {
		before = bow(p1, i);
		if (!torn) bend = -(way.x * A.x * A.y / 0.7 + dot(from.yz, way.yz)) / max(dot(way.yz, way.yz), 1e-6);
	}
	// gas nearer than this fades: about what you fly in one second, and never a large part of a giant
	float near_eye = min(NEAR, 0.6 / max(cloud_noise[i].w, 1e-6));
	// a jet has small detail near its source: there the steps are a part of the way to it
	float foot = max(length(from), px * abs(b0)) + 1e-12;
	// JET: its fine detail and its flicker are read once for each ray, where the ray is nearest to the axis. The steps of a
	// jet move with the eye; detail read in them would boil.
	float jet_fine = 1.0;
	// A ray that goes along the axis has no such point: there the detail fades out, else it is a whirl round the axis.
	if (form == 3) {
		float side_ = length(way.xy) / length(way);
		if (side_ > 0.2) {
			float tj = clamp(-dot(from.xy, way.xy) / dot(way.xy, way.xy), t0, t1);
			vec3 pj = from + way * tj;
			pj.z = clamp(pj.z, -1.2, 1.2);
			float k = smoothstep(0.2, 0.5, side_);
			jet_fine = mix(1.0, fine_gain(pj, vec3(0.0, 0.0, 1.0), px * max(b0 + tj, 0.001), 1.4, i) * mix(1.0, 0.3 + 1.4 * mist_at(vec3(0.0, 0.0, pj.z * 3.0) + s).x, cloud_d[i].y), k);
		}
	}
	int most_ = form == 3 ? 100 : int(2.0 * balls) + (form == 0 || form == 1 || form == 4 ? 72 : 8);
	for (int n_ = 0; n_ < most_ && through > 0.02; n_++) {
		if (old >= t1) break;
		float next = 1e30;
		bool in_part = old < part_end - 0.25 * part_dt;
		if (in_part) {
			next = old + part_dt > part_end - 0.25 * part_dt ? part_end : old + part_dt;
		} else {
			// the next ball, in, then out; the last step can be a part of one
			if (j < inside_) next = -sqrt(max(sq(zone * sinh((balls - j + lot) * ds)) - low2, 0.0));
			else if (j < inside_ + 2.0) next = deep * (2.0 * (j - inside_ + 1.0) / 3.0 - 1.0);
			else if (j < 2.0 * inside_ + 2.0) next = sqrt(max(sq(zone * sinh((first_ball + j - inside_ - 2.0 + lot) * ds)) - low2, 0.0));
			next = min(next, t1);
			j += 1.0;
			if (form == 3) next = min(old + 0.115 * min(sqrt(old * old + 0.36), 3.0 * sqrt(old * old + foot * foot)), t1);
			if (old < bend && next > bend) {
				next = bend;
				j -= 1.0;
			}
			if (form == 0 || form == 1 || form == 4) {
				// (no sharp change from 1 to 2 to 4: it would be a line in the gas that moves with the eye)
				float parts = exp2(clamp(floor(log2((next - old) / (0.15 * max(b0 + old, 1e-4))) + 0.5 + lot2), 0.0, 2.0));
				if (parts > 1.0) {
					part_end = next;
					part_dt = (next - old) / parts;
					next = old + part_dt;
				}
			}
		}
		// NEBULA: read at the end of the step, so the skin between two ends is never lost (the ends have their own `lot`)
		float dt = next - old, t = form == 0 ? next : mix(old, next, lot), hit = t;
		if (dt <= 0.0) continue;
		float first = old;
		vec3 p = from + way * t, p0 = p1;
		p1 = from + way * next;
		float edge_ = 1.0;
		if (torn) {
			edge_ = 1.0 - smoothstep(0.5, 1.0, length(p / limit));
			p = own * unwound(p, tide);
			p1 = own * unwound(p1, tide);
		}
		old = next;
		float gas = 0.0, dark = 0.0, end = 1.0 - smoothstep(0.35, 1.0, length(p / (cloud_limit[i].xyz + wide_))) * edge_, dot_ = px * max(b0 + t, 0.001);
		vec3 tint = vec3(0.0);
		if (form == 2) {
			// the core: a ring with three arms of gas that fall in
			float q = length(p.xy) + 1e-3, turn = atan(p.y, p.x);
			float f = folds(vec3(p.xy * 1.5, p.z * 3.0) + s);
			float arm = pow(0.5 + 0.5 * cos(3.0 * turn - 5.5 * log(q) + 4.0 * f), 3.0);
			float ring = exp(-sq((q - 0.55) / 0.22)) + 1.3 * arm * smoothstep(0.02, 0.12, q) * exp(-q * 3.0);
			gas = ring * exp(-sq(p.z / (0.03 + 0.10 * q))) * (0.12 * smoothstep(0.3, 0.7, f) + pow(1.0 - abs(2.0 * f - 1.0), 5.0) * (0.3 + 1.2 * mist_at(p * vec3(3.1, 3.1, 6.0) + s).y)) * 5.0;
			if (gas > 1e-4) gas *= fine_gain(p, normalize(vec3(-p.y, p.x, 0.0) + 1e-6), dot_, 2.2, i);
			dark = gas * 0.5;
			tint = mix(near.rgb, far.rgb, smoothstep(0.1, 0.7, q)) * (0.6 + 1.6 * exp(-q * 5.0));
		} else if (form == 1) {
			// SHELL. a: bipolar, waist, waist_width, rough; b: thick, shells, gap, spiral; c: filament, net, broken_side,
			// inner_glow; near.w: knots, mid.w: wind_power, far.w: dust
			float size, after = shell(p1, i, size);
			// The fine detail crumples the shells: filaments that lie along them, or fingers that point out (e.z: radial)
			float amp = min(1.5 * B.x + 0.02, 0.12), last_ = max(B.y - 1.0, B.w);
			float gate = 1.0 - smoothstep(2.0 * amp, 3.0 * amp, max(max(after - 1.0, 1.0 - (last_ + 1.0) * B.z - after), 0.0));
			if (gate > 0.0) {
				vec3 out_ = normalize(p1 + 1e-6), lay = normalize(mix(normalize(cross(out_, axis_of(s, 3)) + 1e-6), out_, cloud_e[i].z));
				after += gate * fine(p1, lay, px * max(b0 + next, 0.001), amp, 1e9, 1e9, i, 1.0);
			}
			float q = mix(before, after, 0.5);
			// the nearest one of the shells; a spiral joins each with the next
			float turn = B.w > 0.0 ? fract(atan(p.y, p.x) / 6.2832 + 0.5) : 0.0, last = max(B.y - 1.0, B.w > 0.0 ? B.w : 0.0);
			float one = clamp(round((1.0 - q) / B.z - turn), 0.0, last), place = 1.0 - (one + turn) * B.z, off = (q - place) / B.x;
			float part = cross_at(before - place, after - place);
			hit = mix(first, next, part);
			vec3 at = mix(p0, p1, part);
			vec2 n1 = mist_at(at * 0.33 + s.yzx), n2 = mist_at(at * near.w * 0.09 + s);
			// all shells that this step goes through
			float thin = max(B.x * (1.0 - 0.2 * mid.w), dot_ / size), lit = 0.0;
			float j0 = clamp(round((1.0 - max(before, after)) / B.z - turn), 0.0, last), j1 = clamp(round((1.0 - min(before, after)) / B.z - turn), j0, min(last, j0 + 4.0));
			for (float j = j0; j <= j1; j += 1.0) {
				float z = 1.0 - (j + turn) * B.z;
				lit += (0.5 * sheet_in(before - z, after - z, thin) + 0.13 * sheet_in(before - z, after - z, 3.5 * thin + 0.05)) / thin * B.x * exp(-0.35 * j);
			}
			// and a haze that gets thinner for a long way. A wind from the star makes the inner side clean.
			lit += 0.30 * B.x * exp(-2.0 * abs(q - 1.0)) * (0.2 + 1.3 * n1.x) * (1.0 - 0.6 * mid.w * smoothstep(0.0, 0.4, 1.0 - q)) * exp(-0.35 * one);
			before = after;
			float net = ridge(mist_at(at * C.y * 0.11 + s.zxy).x) * ridge(mist_at(at * C.y * 0.17 - s).y);
			gas = lit * (0.30 + 0.15 * C.x + 1.9 * C.x * net) * (0.45 + 1.1 * n2.y) / (1.0 + 0.8 * C.x);
			// one side is weak or gone
			gas *= mix(1.0, smoothstep(-0.35, 0.55, dot(at / max(length(at), 1e-4), cloud_star[i].xyz) + 1.2 * (n1.y - 0.5)), C.z);
			float fill = C.w * exp(-2.5 * q * q) * (0.35 + 1.1 * ridge(mist_at(p * 1.3 - s).x)) * (1.0 - smoothstep(0.9, 1.3, q));
			dark = gas * far.w * 1.2;
			gas = gas * 0.085 / max(B.x * size, 0.01) + 0.6 * fill;
			// e: rings, blowout, radial, ansae. Thin rings round the pole: at the waist, then over and under it.
			vec4 X = cloud_e[i];
			float h0 = cloud_half[i].x, wr = max(0.012, 0.5 * dot_), extra = 0.0;
			for (int j = 0; j < int(X.x + 0.5); j++) {
				float h = j == 0 ? 0.0 : (j == 1 ? 0.45 : -0.45) * h0, R = h0 * (j == 0 ? 0.62 : 0.42);
				extra += 0.09 / wr * thread_in(vec2(length(p0.xy) - R, p0.z - h), vec2(length(p1.xy) - R, p1.z - h), wr);
			}
			// two bright knots at the poles, out of the shell
			vec3 tip = vec3(0.0, 0.0, h0 * (1.0 + A.x) * 1.08);
			extra += X.w * 2.5 * (exp(-dot(p - tip, p - tip) / 0.004) + exp(-dot(p + tip, p + tip) / 0.004));
			tint = off < 0.0 ? mix(mid.rgb, near.rgb, min(-off, 1.0)) : mix(mid.rgb, far.rgb, min(off, 1.0));
			tint = mix(tint, near.rgb, fill / (fill + gas + 0.01));
			tint = mix(tint, near.rgb, extra / (extra + gas + 1e-5));
			gas += extra;
		} else if (form == 3) {
			// JET. a: base, open, collimate, wobble; b: turns, knots, knot_gap, knot_size; c: knot_gain, bend, head_size,
			// head_glow; near.w: far_jet, mid.w: sheath
			vec2 e0 = p0.xy - jet_axis(p0.z, i), e1 = p1.xy - jet_axis(p1.z, i), across = e1 - e0;
			// all is read where the ray is nearest to the axis in this step
			float part = clamp(-dot(e0, across) / max(dot(across, across), 1e-20), 0.0, 1.0);
			vec3 at = mix(p0, p1, part);
			float h = abs(at.z), side = at.z < 0.0 ? near.w : 1.0;
			dot_ = px * max(b0 + mix(first, next, part), 0.0);
			// its foot is a cone, so it can start at a thing as small as a black hole
			float bowl = 0.5 * A.y * pow(h + 1e-12, A.z), cone = 0.09 * h + 1e-12;
			float wide = A.x + bowl * cone / (bowl + cone), w = max(wide, dot_);
			vec2 n = mist_at(vec3(at.xy * 0.9, at.z * 0.35) + s);
			float beads = 0.0;
			if (B.y > 0.5) {
				float g = h / B.z, one = clamp(round(g), 1.0, B.y);
				beads = C.x * exp(-sq((g - one) * B.z / max(B.w, 0.012)));
			}
			float fade = exp(-1.6 * h) * (1.0 - smoothstep(0.6, 1.25, h));
			gas = (0.6 * thread_in(e0, e1, w) + 0.10 * thread_in(e0, e1, 3.0 * w) + 0.007 * thread_in(e0, e1, 12.0 * w)) * (0.12 / w) * fade * (0.45 + 1.1 * n.x + beads);
			// the gas that it pushes to the side: a torn, hollow glove
			float glove = 2.6 * wide + 0.03 * h / (h + 0.3);
			gas += (0.25 + mid.w) * 2.0 * max(thread_in(e0, e1, 1.25 * glove) - 0.9 * thread_in(e0, e1, 0.75 * glove), 0.0) * ridge(mist_at(vec3(at.xy * 1.6, at.z * 0.5) - s).y) * fade;
			// the bow at its end
			if (C.z > 0.0) {
				vec2 o0 = e0 / C.z, o1 = e1 / C.z;
				float f0 = (abs(p0.z) - 0.93) / C.z + 1.6 * dot(o0, o0), f1 = (abs(p1.z) - 0.93) / C.z + 1.6 * dot(o1, o1);
				float cut = cross_at(f0, f1);
				vec2 o = mix(o0, o1, cut);
				float rim = exp(-2.2 * dot(o, o)) * (1.0 - exp(-sq(max(b0 + mix(first, next, cut), 0.0) / near_eye)));
				gas += (0.4 + C.w) * 0.10 / (0.12 * C.z) * (0.5 * sheet_in(f0, f1, 0.12) + 0.15 * sheet_in(f0, f1, 0.45)) * rim * (0.3 + 1.2 * ridge(n.y));
			}
			// d: cocoon, flicker. The jet is not even along its length, and it has fine detail too.
			vec4 D = cloud_d[i];
			gas *= jet_fine;
			tint = mix(near.rgb, mix(mid.rgb, far.rgb, smoothstep(0.45, 0.9, h)), smoothstep(0.0, 0.25, h) * (1.0 - 0.5 * min(beads, 1.0)));
			// the gas that the jet pushed back makes a bubble round each end
			if (D.x > 0.0) {
				vec3 c = vec3(0.0, 0.0, 0.70 * sign(at.z)), R = vec3(0.30, 0.30, 0.26);
				float v0 = length((p0 - c) / R) - 1.0, v1 = length((p1 - c) / R) - 1.0;
				float bub = D.x * (0.25 * sheet_in(v0, v1, 0.06) + 0.08 * sheet_in(v0, v1, 0.25) + 0.03 * smoothstep(0.0, -0.6, v1)) * (0.4 + 1.2 * ridge(mist_at(p * 1.7 + s).y));
				tint = mix(tint, far.rgb, bub / (bub + gas + 1e-5));
				gas += bub;
			}
			gas *= side;
		} else if (form == 4) {
			// SHEET. a, b: see `curtain`; c: comb, teeth, torn, soft; near.w: layers, mid.w: layer_gap, far.w: dust
			// All layers that this step goes through. If it reads only one, a long step loses the others, and which one it
			// reads changes at the ends of the steps: bands that move with the eye.
			float after = curtain(p1, i), gap = max(mid.w, 1e-3), w = max(A.x, dot_), out_ = 2.0 * (8.0 * w + 0.10);
			// the fine detail crumples the sheets near them; their rays go along the short side
			float amp = min(0.04 + 1.5 * A.x, 0.1);
			// a soft edge, and not one that moves with the eye: else the gas boils when the eye goes nearer
			float gate = 1.0 - smoothstep(2.0 * amp, 3.0 * amp, abs(after - clamp(round(after / gap), 0.0, near.w - 1.0) * gap));
			if (gate > 0.0) after += gate * fine(p1, normalize(vec3(0.15, 1.0, 0.0)), px * max(b0 + next, 0.001), amp, 1e9, 1e9, i, 1.0);
			float l0 = max(ceil((min(before, after) - out_) / gap), 0.0), l1 = min(min(floor((max(before, after) + out_) / gap), near.w - 1.0), l0 + 11.0);
			vec3 lit = vec3(0.0);
			float most = 0.0;
			vec2 n, m;
			for (float layer = l0; layer <= l1; layer += 1.0) {
				float z = layer * gap, part = cross_at(before - z, after - z);
				float body = sheet_body(mix(p0, p1, part), layer, i, n, m);
				float g = body * (0.5 * sheet_in(before - z, after - z, w) + 0.12 * sheet_in(before - z, after - z, 3.0 * w + 0.02) + 0.025 * sheet_in(before - z, after - z, 8.0 * w + 0.10)) * 0.13 / w;
				gas += g;
				lit += g * mix(mix(near.rgb, mid.rgb, smoothstep(0.25, 0.65, n.x)), far.rgb, near.w > 1.5 ? layer / (near.w - 1.0) : smoothstep(0.45, 0.8, m.y));
				if (g > most) {
					most = g;
					hit = mix(first, next, part);
				}
			}
			// soft at one side: thin gas behind the shock
			float soft = sheet_body(p, 0.0, i, n, m) * 0.35 * behind_in(before, after, 3.0 + C.w) * (0.4 + m.y);
			gas += soft;
			lit += soft * mix(mix(near.rgb, mid.rgb, smoothstep(0.25, 0.65, n.x)), far.rgb, near.w > 1.5 ? 0.0 : smoothstep(0.45, 0.8, m.y));
			tint = lit / max(gas, 1e-6);
			dark = far.w * 0.35 * gas;
			before = after;
		} else if (form == 5) {
			// THREAD. a: threads, thin, gap, uneven; b: bend, arch, twist, fan; c: bead, beads, fade, cross;
			// near.w: short_side, mid.w: kinks, far.w: dust; limit.w: the other angle, half.w: branch
			vec2 e0 = p0.yz - bundle(p0.x, i), e1 = p1.yz - bundle(p1.x, i);
			if (B.z > 0.0) {
				float t = 3.1416 * B.z * p.x;
				mat2 roll = mat2(vec2(cos(t), sin(t)), vec2(-sin(t), cos(t)));
				e0 = roll * e0;
				e1 = roll * e1;
			}
			float w = max(A.y, 0.7 * dot_), n = mist_at(vec3(p.x * 0.9, p.yz * 0.6) + s).x, haze = 0.35 * ridge(mist_at(p * vec3(1.0, 2.6, 2.6) + s).y);
			// far from all threads there is nothing
			float wide = 0.5 * A.x * A.z * (1.0 + A.w) * (1.0 + B.w) + 0.35 * cloud_half[i].w + 0.1 * B.x + 16.0 * w + 0.06;
			bool near_it = min(min(length(e0), length(e1)), length(0.5 * (e0 + e1))) < wide + length(e1 - e0) * 0.5;
			float other = 0.0;
			for (int j = 0; near_it && j < int(A.x + 0.5); j++) {
				float u = fract(float(j) * 0.618 + s.y * 3.7), v = fract(float(j) * 0.755 + s.z * 5.3), row = float(j) - 0.5 * (A.x - 1.0);
				// its own place, its own small waves, and the threads part to the end
				float y = row * A.z * (1.0 + A.w * 0.7 * (u - 0.5)), open = 1.0 + 0.5 * B.w * (p.x + 1.0);
				float away = cloud_half[i].w * 0.35 * sq(max(p.x - (1.4 * v - 0.7), 0.0)) * (u < 0.5 ? -1.0 : 1.0);
				vec2 c = vec2(y * open + away, (v - 0.5) * 0.7 * A.z * open) + B.x * 0.05 * vec2(sin(5.0 * p.x + 6.3 * u), cos(4.0 * p.x + 6.3 * v));
				// d: braid, braid_turns. The threads wind round the middle: a helix
				if (cloud_d[i].x > 0.0) {
					float a = 3.1416 * cloud_d[i].y * p.x + 6.2832 * float(j) / max(A.x, 1.0);
					c = mix(c, (0.25 * A.x * A.z + 0.02) * vec2(cos(a), sin(a)), cloud_d[i].x);
				}
				// this thread is far away
				if (min(min(length(e0 - c), length(e1 - c)), length(0.5 * (e0 + e1) - c)) > 14.0 * w + 0.05 + 0.5 * length(e1 - e0)) continue;
				float ends = 0.97 * mix(1.0, 0.45 + 0.55 * u, 0.5 * A.w) * (1.0 - 0.6 * near.w * float(j) / max(A.x, 1.0));
				float on = exp(-2.6 * sq(p.x / ends)), bead = 0.0;
				if (C.y > 0.5) bead = C.x * exp(-sq((fract(p.x * 0.5 * C.y + v) - 0.5) / 0.10));
				on *= exp(-C.z * 0.5 * abs(p.x - (u - 0.5))) * (0.35 + 1.3 * n) * (0.45 + 0.8 * v);
				float one = on * (thread_in(e0 - c, e1 - c, w) * (0.035 / w) * (1.0 + bead) + haze * (thread_in(e0 - c, e1 - c, 4.0 * w) + 0.25 * thread_in(e0 - c, e1 - c, 12.0 * w + 0.03)) * 0.035 / w);
				gas += one;
				// every second one has the colour of the braid
				if (j % 2 == 1) other += one;
			}
			if (C.w > 0.0) {
				// the second set goes across the first
				float t = cloud_limit[i].w;
				vec2 f = vec2(cos(t), sin(t));
				float g0 = dot(vec2(p0.x, e0.x), f.yx * vec2(1.0, -1.0)), g1 = dot(vec2(p1.x, e1.x), f.yx * vec2(1.0, -1.0)), g = max(A.z, 0.06);
				float c = clamp(round(0.5 * (g0 + g1) / g), -6.0, 6.0) * g;
				gas += C.w * thread_in(vec2(g0 - c, e0.y), vec2(g1 - c, e1.y), w) * (0.025 / w) * smoothstep(0.3, 0.7, mist_at(vec3(c * 1.9, p.x * 0.7, 0.2) + s).y) * (0.3 + 1.4 * n) * (1.0 - smoothstep(0.3, 0.9, abs(p.x)));
			}
			if (gas > 1e-4) gas *= fine_gain(p, vec3(1.0, 0.0, 0.0), dot_, 0.8, i);
			dark = far.w * 0.3 * gas;
			tint = mix(mix(near.rgb, mid.rgb, smoothstep(-0.9, 0.0, p.x)), far.rgb, smoothstep(0.1, 0.9, p.x + 0.8 * (n - 0.5)));
			tint = mix(tint, cloud_e[i].rgb, cloud_d[i].x * other / max(gas, 1e-6));
		} else if (form == 6) {
			// WAKE. It moves to +x. a: body, stand_off, bow_thick, bow_gain; b: length, open, sway, turns; c: knots, strands,
			// drift, dust; near.w: bows, mid.w: street
			float head = cloud_star[i].x, so = A.x * A.y, back_ = (head - p.x) / B.x;
			vec2 n = mist_at(vec3(p.x * 0.25, p.yz * 1.1) + s), m = mist_at(vec3(p.x * 0.8, p.yz * 2.6) - s);
			if (A.w > 0.0) {
				float after = bow(p1, i), w = max(0.6 * A.z, dot_ / so);
				for (float j = 0.0; j < near.w; j += 1.0) {
					float z = -0.3 * j, part = cross_at(before - z, after - z);
					float in_it = 0.5 * sheet_in(before - z, after - z, w) + 0.12 * sheet_in(before - z, after - z, 3.0 * w + 0.1);
					vec3 at = mix(p0, p1, part);
					in_it *= exp(-0.30 * dot(at.yz, at.yz) / (so * so) - 0.7 * j);
					if (in_it < 1e-4) continue;
					// near the eye it goes out slowly, at the place of the bow
					in_it *= 1.0 - exp(-sq(max(b0 + mix(first, next, part), 0.0) / near_eye));
					gas += in_it * (0.35 + 1.2 * ridge(mist_at(vec3(at.x * 0.8, at.yz * 2.6) - s).x));
				}
				gas *= (0.4 + 0.4 * A.w) * 0.09 / (w * so);
				before = after;
				tint = near.rgb;
			}
			if (back_ > -0.1) {
				// d: tail_split, split_angle, puffs, neck
				vec4 D = cloud_d[i];
				float h = clamp(back_, 0.0, 1.6), wide = A.x * (1.0 + B.y * pow(h + 1e-3, 0.6)) * (1.0 - D.w * exp(-sq((h - 0.12) / 0.08)));
				vec2 axis = 0.35 * C.z * h * (vec2(n.y, mist_at(vec3(p.x * 0.4, 0.2, 0.7) + s).x) - 0.5) * 2.0 + vec2(0.5 * B.z * h * sin(6.2832 * B.w * h), 0.0);
				axis.x += mid.w * wide * 0.7 * sin(p.x / max(3.0 * wide, 0.05)) * smoothstep(0.1, 0.4, h);
				float w = max(wide, dot_);
				float strands = ridge(mist_at(vec3(p.x * 0.22, p.yz * clamp(0.35 * C.y, 1.0, 6.0) / max(wide, 0.05) * 0.10) + s.zxy).x);
				// a split tail: two, at an angle, from where the head is
				vec2 apart = vec2(tan(D.y) * 0.5 * h * B.x * step(0.01, D.x), 0.0);
				float tail = 0.0;
				for (int k = 0; k < (D.x > 0.01 ? 2 : 1); k++) {
					vec2 a = axis + (k == 0 ? apart : -apart);
					tail += (k == 0 ? 1.0 : D.x) * (0.7 * thread_in(p0.yz - a, p1.yz - a, w) + 0.08 * thread_in(p0.yz - a, p1.yz - a, 3.0 * w + 0.03));
				}
				tail *= 0.16 / w * exp(-2.2 * h) * (1.0 - smoothstep(0.3, 1.5, h)) * smoothstep(-0.12, 0.10, back_);
				// lumps along it
				if (D.z > 0.5) tail *= 0.6 + 1.6 * exp(-sq((fract(h * D.z * 0.6 + s.x) - 0.5) / 0.12));
				if (tail > 1e-4) tail *= fine_gain(p, vec3(1.0, 0.0, 0.0), dot_, 1.4, i);
				tail *= mix(0.6, 1.7 * strands, 0.8) * (0.5 + 0.5 * C.x * ridge(m.y) + 0.5 * m.x);
				tint = mix(tint, mix(mid.rgb, far.rgb, h), tail / (tail + gas + 1e-4));
				gas += tail;
				dark = C.w * 0.4 * tail;
			}
		} else if (form == 7) {
			// DISC. a: inner, fall, thick, flare; b: gaps, gap_width, gap_depth, clumps; c: arms, tan of the pitch, arm_gain, warp;
			// far.w: opacity
			float w0 = C.w * 0.4 * p0.x * abs(p0.x), w1 = C.w * 0.4 * p1.x * abs(p1.x);
			vec3 c = mix(p0, p1, cross_at(p0.z - w0, p1.z - w1));
			// d: spokes, shepherds, clumps, clump_count; e.x: off_centre. The rings need not be round the star.
			vec4 D = cloud_d[i];
			vec2 rim_ = c.xy - vec2(0.6 * cloud_e[i].x * length(c.xy), 0.0);
			float q = length(rim_) + 1e-3, turn = atan(c.y, c.x), h = max(A.z * pow(q, 1.0 + A.w), 0.5 * dot_);
			float wind = turn - log(q) / C.y;
			// gas in a disc is drawn out into arms, also without strong ones
			vec2 n = mist_at(vec3(0.45 * cos(wind), 0.45 * sin(wind), 0.45 * log(q)) + s), m = mist_at(vec3(1.3 * cos(wind), 1.3 * sin(wind), 1.6 * q) - s);
			float dense = pow(max(q, A.x), -min(A.y, 1.5)) * smoothstep(0.5 * A.x, 1.3 * A.x + 0.08, q) * exp(-sq((q + 0.4 * (n.x - 0.5)) / 0.62));
			dense *= max(1.0 + C.z * 1.6 * cos(C.x * wind + 2.5 * (n.y - 0.5)), 0.05) * (0.25 + 1.1 * ridge(n.x) * (0.5 + m.x));
			if (B.x > 0.5) {
				float ring = q * min(B.x, 8.0);
				dense *= 1.0 - B.z * exp(-sq((fract(ring) - 0.5) / max(B.y * min(B.x, 8.0), 0.12)));
			}
			// dark spokes across the rings
			dense *= 1.0 - D.x * 0.75 * smoothstep(0.55, 0.85, mist_at(vec3(turn * 1.6, q * 0.15, 0.5) + s).x);
			// narrow bright rings with sharp edges, and bright clumps on their orbits
			for (int k = 0; k < int(D.y + 0.5); k++) dense += 1.4 * exp(-sq((q - 0.25 - 0.7 * fract(s.x * 3.1 + float(k) * 0.618)) / max(0.006, dot_)));
			for (int k = 0; k < int(D.w + 0.5); k++) {
				float r = 0.3 + 0.6 * fract(s.y * 5.7 + float(k) * 0.382), a = 6.2832 * fract(s.z * 2.3 + float(k) * 0.7236);
				vec2 d = rim_ - r * vec2(cos(a), sin(a));
				dense += 2.5 * D.z * exp(-dot(d, d) / 0.003);
			}
			if (dense > 1e-4) dense *= fine_gain(c, normalize(vec3(-c.y, c.x, 0.0) + 1e-6), dot_, 2.0, i);
			gas = dense * (0.7 * sheet_in(p0.z - w0, p1.z - w1, h) + 0.08 * sheet_in(p0.z - w0, p1.z - w1, 3.5 * h + 0.02)) * 0.10 / h;
			dark = min(far.w, 3.0) * 0.7 * gas;
			tint = mix(near.rgb, mid.rgb, smoothstep(0.0, 0.35, q));
			tint = mix(tint, far.rgb, smoothstep(0.35, 0.9, q)) * (0.6 + 0.35 / (q + 0.15));
		} else {
			// NEBULA. a: see `nebula`; b: cavity, hole, skin, filament; c: pillars, pillar_length, dust, dark_lane;
			// near.w: gain, mid.w: knots, far.w: a star is inside
			vec3 lay;
			float haze, detail, shape = nebula_fine(p, i, dot_, haze, lay, detail);
			// The light of the hot stars that cut hollows in it. It goes into the gas past the rim of the hollow only a
			// little way: so the rim that looks at the star is bright, and what is behind it is dark.
			// (read at a place in the step that changes from pixel to pixel: its sharp edge makes no rings)
			float suns_light = 0.0;
			vec3 pl = mix(p0, p, lot);
			for (int j = 0; j < int(cloud_d[i].x + 0.5); j++) {
				vec4 S = cloud_sun[4 * i + j];
				float d = length(pl - S.xyz), x = d / S.w;
				suns_light += cloud_e[i][j] * 3.5 * exp(-5.0 * max(x - 1.0, 0.0)) / (x * x + 0.15);
			}
			// The skin, where the light meets new gas, gives most of the light. It is thin, more so with the fine detail,
			// so it is counted between the two ends of the step. Seen from the side a crumpled skin is a bright thread.
			float rim = sheet_in(before - RIM, shape - RIM, 0.10 + 0.5 * B.z);
			before = shape;
			float pillar = C.x > 0.5 && shape + B.x * 0.8 > -0.5 ? pillars(p, i) * smoothstep(-0.5, 0.0, shape + B.x * 0.8) : 0.0;
			if (shape > -0.35 || pillar > 0.0 || rim > 0.01) {
				vec3 q = p * min(B.w, 18.0) * 0.13;
				float threads = 0.65 * ridge(mist_at(q + s).x) + 0.35 * ridge(mist_at(q * 2.2 - s).y);
				float dense = smoothstep(-0.35, 0.40 + B.z, shape) * exp((0.6 + near.w) * (threads - 0.75) + clamp(2.4 * detail - 0.25, -4.0, 1.2));
				float knot = mid.w * smoothstep(0.75, 1.0, mist_at(p * 1.9 - s.yzx).x) * smoothstep(-0.2, 0.3, shape);
				dense += 1.1 * knot;
				// dust stops the light of the star
				vec3 to = cloud_star[i].xyz - p;
				float away = length(to), step_ = min(away, 0.5) * 0.4;
				// the parts of one step have the shadow of its first part: it is soft
				if (!in_part || beam < 0.0) {
					float stop = 0.0;
					for (int j = 1; j <= (dense > 0.03 ? 2 : 0); j++) stop += smoothstep(-0.3, 0.4, nebula_soft(p + to / away * step_ * float(j), i));
					beam = exp(-(0.35 + 0.6 * C.z) * stop * step_ * 2.0);
				}
				float shine = beam * (far.w > 0.5 ? 0.16 / (away * away + 0.05) : 0.9) * cloud_d[i].y + suns_light;
				float lane = C.w * exp(-sq((dot(p, vec3(0.35, 0.80, 0.45)) + 0.55 * (mist_at(p * 0.6 + s).y - 0.5)) / 0.09));
				// a pillar is cold and dark, and only its skin is bright
				dense *= 1.0 - pillar;
				dark = C.z * (far.w > 0.5 ? 0.55 : 1.0) * dense + 14.0 * pillar + 14.0 * lane * smoothstep(-0.3, 0.4, shape);
				gas = dense * (0.35 + 0.65 * min(dense, 2.0)) * (shine + 0.03) * 1.0 + 3.0 * pillar * (1.0 - pillar) * min(shine, 1.2);
				gas += RIM_LIGHT * rim * (1.0 - pillar) * (shine + 0.03);
				float hot = shine / (shine + 0.45);
				tint = hot > 0.5 ? mix(mid.rgb, near.rgb, 2.0 * hot - 1.0) : mix(far.rgb, mid.rgb, 2.0 * hot);
			}
			// the thin gas round it has the same light, and a little dust
			vec3 from_star = p - cloud_star[i].xyz;
			float weak = haze * 0.45 * ((far.w > 0.5 ? 0.16 / (dot(from_star, from_star) + 0.12) : 0.35) * cloud_d[i].y + 0.08 * suns_light);
			tint = mix(tint, mix(far.rgb, mid.rgb, 0.5), weak / (weak + gas + 1e-5));
			gas += weak;
			dark += 0.10 * C.z * haze;
		}
		// what is very near to the eye is thin: else a surface is cut open in one moment when the eye goes through it
		// (a jet and threads are soft lines: nothing to cut, and from the side they must not get weaker)
		if (form != 2 && form != 3 && form != 5 && form != 6) end *= 1.0 - exp(-sq(max(b0 + hit, 0.0) / near_eye));
		vec3 more_ = through * tint * gas * end * strong * dt;
		light += more_;
		all += more_.r + more_.g + more_.b;
		way_ += (more_.r + more_.g + more_.b) * max(b0 + hit, 0.0);
		through *= exp(-(dark + 0.15 * gas) * end * dt);
	}
	if (all > 1e-9) where = way_ / all;
	// bright places keep their colour
	float sum = dot(light, vec3(0.3, 0.5, 0.2)) + 1e-6;
	return vec4(some * light * (1.0 - exp(-1.4 * sum)) / (1.4 * sum), mix(1.0, through, some));
}

// The old picture, read with a sharp curve (Catmull-Rom): a mean of four pixels in each frame makes it soft in a second
vec3 old_light(vec2 uv) {
	vec2 size = vec2(textureSize(before_, 0)), p = uv * size, m = floor(p - 0.5) + 0.5, f = p - m;
	vec2 w0 = f * (-0.5 + f * (1.0 - 0.5 * f)), w1 = 1.0 + f * f * (-2.5 + 1.5 * f), w2 = f * (0.5 + f * (2.0 - 1.5 * f)), w3 = f * f * (-0.5 + 0.5 * f);
	vec2 w = w1 + w2, a = (m - 1.0) / size, b = (m + w2 / w) / size, c = (m + 2.0) / size;
	vec4 sum = vec4(textureLod(before_, b, 0.0).rgb, 1.0) * w.x * w.y;
	sum += vec4(textureLod(before_, vec2(b.x, a.y), 0.0).rgb, 1.0) * w.x * w0.y + vec4(textureLod(before_, vec2(b.x, c.y), 0.0).rgb, 1.0) * w.x * w3.y;
	sum += vec4(textureLod(before_, vec2(a.x, b.y), 0.0).rgb, 1.0) * w0.x * w.y + vec4(textureLod(before_, vec2(c.x, b.y), 0.0).rgb, 1.0) * w3.x * w.y;
	return max(sum.rgb / sum.a, vec3(0.0));
}
// Its dust: how much it stops, and how far away it is. Two numbers in one, so the graphics card cannot take their mean.
vec2 old_dust(vec2 uv) {
	ivec2 size = textureSize(before_, 0);
	vec2 p = uv * vec2(size) - 0.5, f = fract(p), sum = vec2(0.0);
	for (int k = 0; k < 4; k++) {
		ivec2 o = ivec2(k & 1, k >> 1);
		float v = texelFetch(before_, clamp(ivec2(floor(p)) + o, ivec2(0), size - 1), 0).a;
		sum += vec2(floor(v) / 31.0, fract(v)) * (o.x == 1 ? f.x : 1.0 - f.x) * (o.y == 1 ? f.y : 1.0 - f.y);
	}
	return sum;
}

// One cloud: its light, and how much of what is behind it goes through
vec4 one_cloud(vec3 d, int i, float lot, float lot2, out float mid) {
	if (cloud_long[i].w < 0.5) return cloud(d, i, lot, lot2, mid);
	int form = int(cloud_x[i].w + 0.5);
	if (form == 0) return voxel_cloud(d, i, mid);
	if (form == 1 || form == 4) return voxel_film(d, i, mid);
	return form == 3 || form == 5 ? voxel_line(d, i, mid) : voxel_rest(d, i, mid);
}
// The same, from its picture. `at`: pixels of the screen.
vec4 part_of(vec2 at, int i) {
	vec4 P = cloud_part[i];
	vec2 p = (clamp(at, vec2(0.5), screen - 0.5) - cloud_from[i].xy) * cloud_from[i].z;
	if (P.z <= 0.0 || any(lessThan(p, vec2(0.0))) || any(greaterThan(p, P.zw))) return vec4(0.0, 0.0, 0.0, 1.0);
	return textureLod(part_picture, (P.xy + clamp(p, vec2(0.5), P.zw - 0.5)) / vec2(textureSize(part_picture, 0)), 0.0);
}
vec4 make_part(vec2 coord, int i) {
	vec2 at = (coord - cloud_part[i].xy) / cloud_from[i].z + cloud_from[i].xy, q = (at / screen * 2.0 - 1.0) * slope;
	float mid;
	vec4 c = one_cloud(normalize(right * q.x - up * q.y - back), i, fract(speck(at)), fract(speck(at.yx + 37.0) + 0.5), mid);
	return any(isnan(c)) || any(isinf(c)) ? vec4(0.0, 0.0, 0.0, 1.0) : c;
}

void picture(vec2 uv, vec2 coord, vec2 one, out vec4 color) {
	vec2 q = (uv * 2.0 - 1.0) * slope;
	// where the middle of the pixel looks; the ray is at another place in the pixel in each frame
	vec3 straight = normalize(right * q.x - up * q.y - back);
	q += (lots.yz - 0.5) * 2.0 * slope * one;
	vec3 d = normalize(right * q.x - up * q.y - back);
	// The hole bends the rays that go near it: a ray seen at `theta` from it comes from `beta`, at the other side if
	// beta < 0 (a lens of one mass, with all behind it far away). So what is behind it makes a ring round it.
	vec3 side = d - hole_lens.xyz * dot(d, hole_lens.xyz);
	float theta = atan(length(side), dot(d, hole_lens.xyz));
	if (hole_lens.w > 0.0 && theta > 1e-6 && theta < 1.5) {
		float beta = clamp(theta - 2.0 * hole_lens.w / hole_far / theta, -3.1, 3.1);
		d = hole_lens.xyz * cos(beta) + normalize(side) * sin(beta);
	}
	float lot = fract(speck(coord) + lots.x), lot2 = fract(speck(coord.yx + 37.0) + lots.w);
	vec4 g = galaxy(d, lot);
	// where a ray that the hole did not bend goes through the screen
	vec2 at = vec2(dot(d, right), -dot(d, up)) / max(-dot(d, back), 1e-4) / slope;
	at = (at * 0.5 + 0.5) * screen;
	// bright places keep their colour
	vec3 light = g.rgb * power;
	float sum = dot(light, vec3(0.3, 0.5, 0.2)) + 1e-6;
	light *= log(1.0 + 1.5 * sum) / (1.5 * sum) * 0.75;
	float open = 1.0, stops = 0.0, where = 0.0;
	// 1 / how far away the light is that has detail, and its square: all, by its brightness. The disc is even: it counts little.
	vec3 deep = vec3(1.0, view / max(g.a, 1e-3), sq(view / max(g.a, 1e-3))) * (0.03 * dot(light, vec3(1.0)) + 1e-5);
	for (int i = 0; i < clouds; i++) {
		float mid = length(cloud_at[i].xyz);
		vec4 c = by_parts > 0 ? part_of(at, i) : one_cloud(d, i, lot, lot2, mid);
		float far = length(cloud_at[i].xyz) * cloud_noise[i].w, stop = (1.0 - c.a) * cloud_at[i].w;
		// a part of the light of the disc is on this side of the cloud: far clouds sink into it
		float front = 1.0 - exp(-2.0 * far * view / max(g.a, 4.0));
		light = light * (1.0 - stop * (1.0 - front)) + c.rgb * cloud_at[i].w;
		float near_ = 1.0 / max(mid * cloud_noise[i].w, 1e-4);
		deep = deep * (1.0 - stop * (1.0 - front)) + vec3(1.0, near_, near_ * near_) * dot(c.rgb, vec3(1.0)) * cloud_at[i].w;
		open *= 1.0 - stop;
		stops += stop;
		where += stop * log2(max(far, 1e-4));
	}
	// for the stars (space_stars.gdshader): how much the dust stops, in 31 steps, and how far away it is
	float place = clamp((where / max(stops, 1e-4) + 8.0) / 16.0, 0.0, 0.98);
	vec2 dust = vec2(1.0 - open, place);
	if (any(isnan(light)) || any(isinf(light))) light = vec3(0.0);
	float part = fresh;
	if (part < 1.0) {
		// where this gas was in the old picture
		deep /= deep.x;
		vec3 v = straight + moved * deep.y;
		float ahead = -dot(v, before_back);
		vec2 at = vec2(dot(v, before_right), -dot(v, before_up)) / max(ahead, 1e-6) / before_slope * 0.5 + 0.5;
		if (ahead <= 0.0 || any(lessThan(at, vec2(0.0))) || any(greaterThan(at, vec2(1.0)))) {
			part = 1.0;
		} else {
			// Gas at different distances moves by different ways, and one place cannot be right for all of it. So the more
			// pixels they are apart, the less the old picture counts.
			float apart = length(moved - straight * dot(moved, straight)) * sqrt(max(deep.z - deep.y * deep.y, 0.0)) / slope.y * 0.5 * float(textureSize(before_, 0).y);
			part = max(part, min(0.30 * apart, 0.8));
			light = mix(min(old_light(at), vec3(60.0)), light, part);
			dust = mix(old_dust(at), dust, part);
		}
	}
	// rounded up or down by lot, so the mean of many frames is exact
	color = vec4(light, min(floor(dust.x * 31.0 + lot2), 31.0) + clamp(dust.y, 0.0, 0.98));
}

void vertex() {
	which = int(UV.x + 0.5);
}

void fragment() {
	vec2 one = vec2(dFdx(UV.x), dFdy(UV.y));
	vec4 color;
	if (bake >= 0) color = make_voxel(UV, bake);
	else if (bake == PARTS) color = make_part(FRAGCOORD.xy, which);
	else picture(UV, FRAGCOORD.xy, one, color);
	COLOR = color;
}
