// All surfaces of living things: `Skin::look` of crates/core/src/form/surface.rs. Change both.
shader_type spatial;
render_mode cull_disabled, diffuse_burley, specular_schlick_ggx;

#include "noise.gdshaderinc"
#include "land_weather.gdshaderinc"
#include "land_cloud.gdshaderinc"

const int PLUMAGE = 0;
const int FEATHER = 1;
const int FUR = 2;
const int MEMBRANE = 3;
const int SKIN = 4;
const int HORN = 5;
const int SCUTES = 6;
const int SCALES = 7;
const int EYE = 8;
const int BARK = 9;
const int LEAF = 10;
const int GROUND = 11;
const int CROWN = 12;

// One row for each surface (crates/stage/src/render/paint.rs)
uniform sampler2D skins : filter_nearest, repeat_disable;
// Wind for plants: how far the top moves, in units
uniform float sway = 0.0;
// A thing that stands in the ground: the height (units) over which it takes the colour of the ground. 0: none.
uniform float touch = 0.0;
uniform vec3 ground_colour = vec3(0.3);
// Crowns near the eyes have holes (0 or 1): only the near mesh of a plant, as a hole costs time
uniform float holes = 0.0;

// Nothing appears or changes in one frame. `there` goes from 0 to 1 while a thing comes, `gone` while it goes.
uniform float there = 1.0;
uniform float gone = 0.0;
// The same by the distance from the eyes: comes from x to y, goes from z to w (crates/stage/src/render/fade.rs)
uniform vec4 fade_range = vec4(-2.0, -1.0, 1e9, 2e9);

// Bones: one row for each (crates/stage/src/render/paint.rs). `rigged`: 0 a stiff thing, 1 the pose is in the two
// uniforms, 2 each instance has its own: INSTANCE_CUSTOM and COLOR.
uniform sampler2D joints : filter_nearest, repeat_disable;
uniform int rigged = 0;
uniform vec4 limbs_a = vec4(0.0);          // phase, power, raise, fold
uniform vec4 limbs_b = vec4(0.0, 0.0, 0.0, 1.0);    // look, down, brake, there

varying flat vec2 fade;
varying vec3 rest;
varying flat int row;
// Height over the ground (units), and how much the surface faces out from the middle (-1 to 1)
varying vec2 plant;

const int BODY = 0;
const int NECK = 1;
const int HEAD = 2;
const int WING = 3;
const int HAND = 4;
const int TAIL = 5;
const int LEG = 6;
const int TUCKED = 7;
const float STANCE = 0.6;

vec4 bone(int j, int k) { return texelFetch(joints, ivec2(k, j), 0); }
vec3 turned(vec4 q, vec3 v) { return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
vec4 about(vec3 axis, float a) { return vec4(axis * sin(0.5 * a), cos(0.5 * a)); }
float swing(float x, float haste) { return sin(x) - haste * sin(2.0 * x); }

vec2 foot(float x) {
	if (x < STANCE) { return vec2(1.0 - 2.0 * x / STANCE, 0.0); }
	float t = (x - STANCE) / (1.0 - STANCE), m = -2.0 * (1.0 - STANCE) / STANCE, t2 = t * t, t3 = t2 * t;
	float up = sin(PI * t);
	return vec2(-(2.0 * t3 - 3.0 * t2 + 1.0) + (t3 - 2.0 * t2 + t) * m + (-2.0 * t3 + 3.0 * t2) + (t3 - t2) * m, up * up);
}

// Turns a point and its normal round `at`, in the directions `f`
void turn(inout vec3 p, inout vec3 n, vec3 at, vec4 f, vec3 axis, float angle) {
	vec4 q = about(turned(f, axis), angle);
	p = at + turned(q, p - at);
	n = turned(q, n);
}

// The function `bend` of crates/core/src/form/rig.rs. Change both.
void limbs(int j, inout vec3 p, inout vec3 n, float u, vec4 a, vec4 b) {
	const vec4 NONE = vec4(0.0, 0.0, 0.0, 1.0);
	const vec3 X = vec3(1.0, 0.0, 0.0), Y = vec3(0.0, 1.0, 0.0), Z = vec3(0.0, 0.0, 1.0);
	float phase = a.x, power = a.y;
	vec4 me = bone(j, 0), body = bone(0, 0), body_more = bone(0, 2);
	vec4 more = bone(j, 2);                    // side, gain, late, soft
	int role = int(me.w + 0.5);
	float trunk = 1.0, still = 0.0;
	if (role == WING || role == HAND) {
		int w = role == HAND ? int(bone(j, 3).x + 0.5) : j;
		vec3 root = bone(w, 0).xyz;
		vec4 f = bone(w, 1), m = bone(w, 2);
		float x = phase - m.z, s = m.x;
		float up = 0.5 + 0.5 * cos(x);
		float lag = 0.35 * m.y * power * swing(x - 0.9, 0.0);
		if (role == HAND) {
			turn(p, n, me.xyz, f, X, -s * lag);
			turn(p, n, me.xyz, f, Y, -s * (0.35 * a.w + 0.30 * power * up));
		} else if (m.w > 0.0) {
			turn(p, n, root, f, X, -s * 0.5 * lag * smoothstep(0.3, 1.0, length(p - root) / m.w));
		}
		turn(p, n, root, f, Z, 0.16 * power * cos(x));
		turn(p, n, root, f, Y, -s * (1.15 * a.w + 0.14 * power * up));
		turn(p, n, root, f, X, -s * (m.y * power * swing(x, 0.2) + a.z));
	} else if (role == NECK || role == HEAD) {
		int k = role == HEAD ? int(bone(j, 3).x + 0.5) : j;
		float w = role == HEAD ? 1.0 : smoothstep(0.5, 1.0, u);
		if (role == HEAD) { turn(p, n, me.xyz, NONE, Y, -b.x); }
		turn(p, n, bone(k, 0).xyz, NONE, Z, -bone(k, 2).y * b.y * w);
		still = 0.7 * w;
	} else if (role == TAIL) {
		turn(p, n, me.xyz, NONE, Z, 0.5 * b.z);
	} else if (role == TUCKED) {
		turn(p, n, me.xyz, NONE, Z, 1.75 * b.z);
	} else if (role == LEG) {
		float high = max(me.y, 1e-6);
		float w = clamp(1.0 - p.y / high, 0.0, 1.0);
		vec2 f = foot(fract((phase - more.z) / TAU));
		float lift = 0.45 * min(power, 1.0) * f.y;
		p += high * vec3(power * f.x * w - lift * 1.2 * w * (1.0 - w), lift * w, 0.0);
		trunk = 1.0 - w;
	}
	if (body_more.z > 0.0) {
		if (role != LEG) { turn(p, n, body.xyz, NONE, Z, -body_more.w * b.y); }
		p.y += trunk * 0.05 * body.y * power * cos(2.0 * phase);
	} else {
		p.y -= (1.0 - still) * body_more.y * power * swing(phase - 0.5, 0.0);
	}
}

// ---- walkers: the function `bend` of crates/core/src/form/stride.rs. Change both.
// The pose: a = phase, power, gait, rest; b = look, down, act, there.
const int HIPS = 8;
const int SPINE = 9;
const int SHIN = 10;
const int CANNON = 11;
const int PAW = 12;
const int JAW = 13;
const int EAR = 14;
const int SNOUT = 15;
const int ARM = 16;

struct Frame { vec4 q; vec3 t; };
struct Body { Frame body; float yaw; float arch; float look; float nod; };

vec4 qmul(vec4 a, vec4 b) { return vec4(a.w * b.xyz + b.w * a.xyz + cross(a.xyz, b.xyz), a.w * b.w - dot(a.xyz, b.xyz)); }
vec4 qinv(vec4 q) { return vec4(-q.xyz, q.w); }
vec4 rz(float a) { return about(vec3(0.0, 0.0, 1.0), a); }
vec4 ry(float a) { return about(vec3(0.0, 1.0, 0.0), a); }
Frame frame_about(vec3 c, vec4 q) { return Frame(q, c - turned(q, c)); }
vec3 frame_at(Frame f, vec3 p) { return turned(f.q, p) + f.t; }
Frame frame_then(Frame a, Frame b) { return Frame(qmul(a.q, b.q), turned(a.q, b.t) + a.t); }
float along(vec3 p, vec3 a, vec3 b) { vec3 d = b - a; return clamp(dot(p - a, d) / max(dot(d, d), 1e-12), 0.0, 1.0); }
float pulse(float t, float every) { float x = fract(t / every); return smoothstep(0.0, 0.04, x) * (1.0 - smoothstep(0.04, 0.12, x)); }
float mix4(vec4 v, float g) { g = clamp(g, 0.0, 3.0); int k = min(int(g), 2); return mix(v[k], v[k + 1], g - float(k)); }
float duty_of(float g) { return mix4(vec4(0.68, 0.5, 0.36, 0.3), g); }
vec2 stride_foot(float x, float duty) {
	if (x < duty) { return vec2(1.0 - 2.0 * x / duty, 0.0); }
	float t = (x - duty) / (1.0 - duty), m = -2.0 * (1.0 - duty) / duty, t2 = t * t, t3 = t2 * t;
	float up = sin(PI * t);
	return vec2(-(2.0 * t3 - 3.0 * t2 + 1.0) + (t3 - 2.0 * t2 + t) * m + (-2.0 * t3 + 3.0 * t2) + (t3 - t2) * m, up * up);
}

Body body_of(vec4 a, vec4 b, float clock) {
	vec4 hips = bone(0, 0), hm = bone(0, 2), sm = bone(1, 2), nm = bone(2, 2);
	float lie = max(a.w, 0.0), up = max(-a.w, 0.0), high = max(hips.y, 1e-6);
	float gallop = smoothstep(1.5, 2.5, a.z);
	float wave = mix(0.5 * cos(2.0 * a.x), cos(a.x - 0.75 * PI), gallop);
	float breath = 0.004 * sin(clock * 1.7);
	float lift = hm.z * high * min(a.y, 1.2) * wave - (lie * hm.w + up * hm.x) * high + breath * high;
	Frame f = frame_then(Frame(vec4(0.0, 0.0, 0.0, 1.0), vec3(0.0, lift, 0.0)), frame_about(hips.xyz, rz(up * hm.y)));
	float nod = -b.y * nm.y + b.z * nm.w + 0.25 * lie * nm.y + 0.02 * sin(clock * 0.9) - 0.1 * up * abs(nm.w);
	return Body(f, -sm.w * b.x, sm.z * gallop * min(a.y, 1.0) * sin(a.x + 0.3), b.x, nod);
}

Frame front_of(Body B, float wc, float wn, float wh) {
	Frame chest = frame_about(bone(1, 0).xyz, qmul(ry(B.yaw * wc), rz(B.arch * wc)));
	float t = B.look - B.yaw;
	Frame n = frame_about(bone(2, 0).xyz, qmul(ry(-0.6 * t * wn), rz(B.nod * wn)));
	Frame h = frame_about(bone(3, 0).xyz, ry(-0.4 * t * wh));
	return frame_then(frame_then(frame_then(B.body, chest), n), h);
}

float cross2(vec2 a, vec2 b) { return a.x * b.y - a.y * b.x; }
vec2 cmul(vec2 a, vec2 b) { return vec2(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x); }

// One part of a leg (0 thigh, 1 shin, 2 cannon, 3 foot): its new joint and turn
void leg_part(int r, int i, vec4 a, Body B, out vec3 joint, out vec4 q) {
	vec4 thigh = bone(r, 2);
	vec3 more = bone(r, 3).yzw;
	vec3 h = bone(r, 0).xyz, k = bone(r + 1, 0).xyz, an = bone(r + 2, 0).xyz, f = bone(r + 3, 0).xyz;
	float high = max(bone(0, 0).y, 1e-6);
	bool front = thigh.y > 0.5;
	Frame parent = front ? front_of(B, 1.0, 0.0, 0.0) : B.body;
	float lie = max(a.w, 0.0), up = max(-a.w, 0.0);
	float late = mix4(vec4(thigh.z, more), a.z);
	float x = fract(a.x / TAU - late);
	vec2 s = stride_foot(x, duty_of(a.z));
	float lift = s.y * high * thigh.w * clamp(1.6 * a.y, 0.0, 1.0) * (1.0 + 0.5 * smoothstep(1.0, 2.5, a.z));
	vec3 to = f + vec3(s.x * a.y * high, lift, 0.0);
	vec3 under = vec3(h.x + (front ? -0.1 : 0.25) * high, f.y + 0.15 * high * lie, f.z * 0.85);
	to = mix(to, under, lie);
	// a full rear lifts the fore feet; a sit keeps them on the ground
	float fold = up * smoothstep(0.7, 1.1, bone(0, 2).y);
	if (front) { to = mix(to, frame_at(parent, f + vec3(-0.15 * high, 0.55 * high, 0.0)), fold); }
	vec3 hip = frame_at(parent, h);
	vec2 d = turned(qinv(parent.q), to - hip).xy;
	vec2 e1 = (k - h).xy, e2 = (an - k).xy, e3 = (f - an).xy;
	float l1 = max(length(e1), 1e-6), l2 = max(length(e2), 1e-6), l3 = length(e3);
	float c0 = atan(e3.y, e3.x) - atan(e1.y, e1.x);
	vec2 m = vec2(l1 + l3 * cos(c0), l3 * sin(c0));
	float la = max(length(m), 1e-6), lb = l2;
	float sgn = sign(cross2(cmul(m, e1 / l1), e2));
	float far = max(min(length(d), (la + lb) * 0.999), abs(la - lb) * 1.001 + 1e-6);
	float cos_a = clamp((la * la + far * far - lb * lb) / (2.0 * la * far), -1.0, 1.0);
	float v1 = atan(d.y, d.x) - sgn * acos(cos_a);
	float t1 = v1 - atan(m.y, m.x);
	vec2 dir = (length(d) > 1e-9 ? normalize(d) : vec2(0.0, -1.0)) * far;
	vec2 v2 = dir - vec2(cos(v1), sin(v1)) * la;
	float t2 = atan(v2.y, v2.x);
	vec4 p1 = qmul(parent.q, rz(t1 - atan(e1.y, e1.x))), p2 = qmul(parent.q, rz(t2 - atan(e2.y, e2.x)));
	vec3 knee = hip + turned(p1, k - h);
	vec3 hock = knee + turned(p2, an - k);
	if (i == 0) { joint = hip; q = p1; }
	else if (i == 1) { joint = knee; q = p2; }
	else if (i == 2) { joint = hock; q = p1; }
	else {
		joint = hock + turned(p1, f - an);
		float paw = bone(r + 3, 2).y;
		vec4 qf = rz(-paw * s.y * min(1.6 * a.y, 1.0) - 1.2 * lie * paw);
		// rearing, the fore foot turns with the body: a part of the turn of the parent, as the slerp of the core
		if (front && fold > 0.0) {
			vec4 pq = parent.q.w < 0.0 ? -parent.q : parent.q;
			float ang = 2.0 * acos(clamp(pq.w, -1.0, 1.0));
			vec3 ax = length(pq.xyz) > 1e-6 ? normalize(pq.xyz) : vec3(0.0, 0.0, 1.0);
			qf = qmul(qf, about(ax, ang * fold));
		}
		q = qf;
	}
}

void walker(int j, inout vec3 p, inout vec3 n, vec4 a, vec4 b, float clock) {
	vec4 me = bone(j, 0), mm = bone(j, 2);
	int role = int(me.w + 0.5);
	Body B = body_of(a, b, clock);
	Frame f = B.body;
	if (role == LEG || role == SHIN || role == CANNON || role == PAW) {
		int r = j;
		for (int k = 0; k < 3; k++) { if (int(bone(r, 0).w + 0.5) == LEG) { break; } r = int(bone(r, 3).x + 0.5); }
		vec3 joint; vec4 q;
		int i = min(j - r, 3);
		leg_part(r, i, a, B, joint, q);
		p = joint + turned(q, p - bone(r + i, 0).xyz);
		n = turned(q, n);
		return;
	} else if (role == SPINE) {
		float wc = smoothstep(0.0, 1.0, along(p, bone(0, 0).xyz, bone(1, 3).yzw));
		float wn = smoothstep(0.0, 1.0, along(p, bone(1, 3).yzw, bone(2, 3).yzw));
		f = front_of(B, wc, wn, smoothstep(0.6, 1.0, along(p, bone(2, 0).xyz, bone(3, 0).xyz)));
	} else if (role == NECK || role == HEAD) {
		f = front_of(B, 1.0, 1.0, 1.0);
	} else if (role == JAW) {
		float chew = b.y * 0.07 * (0.5 + 0.5 * sin(clock * 7.0));
		f = frame_then(front_of(B, 1.0, 1.0, 1.0), frame_about(me.xyz, rz(-(mm.y * b.z + chew))));
	} else if (role == EAR) {
		float flick = mm.z * pulse(clock + mm.x * 1.3 + me.x * 7.0, 3.7) - mm.y * b.z;
		f = frame_then(front_of(B, 1.0, 1.0, 1.0), frame_about(me.xyz, about(vec3(1.0, 0.0, 0.0), mm.x * flick)));
	} else if (role == SNOUT) {
		float k = along(p, me.xyz, bone(j, 3).yzw);
		float curl = mm.y * b.z + 0.15 * sin(clock * 0.8) + 0.25 * b.y;
		float side = 0.2 * sin(clock * 0.55 + 1.0) * (1.0 - b.z);
		f = frame_then(front_of(B, 1.0, 1.0, 1.0), frame_about(me.xyz, qmul(ry(side * k), rz(curl * k * k))));
	} else if (role == TAIL) {
		float k = along(p, me.xyz, bone(j, 3).yzw);
		float loose = 1.0 - mm.w;
		float sw = mm.y * loose * (0.5 * min(a.y, 1.0) * sin(a.x) + 0.35 * pulse(clock + 0.7, 2.9) * sin(clock * 9.0) + 0.1 * sin(clock * 0.8));
		float raise = mm.z * b.z + 0.35 * loose * min(a.y, 1.0) * smoothstep(1.0, 2.5, a.z) - 0.15 * max(a.w, 0.0);
		f = frame_then(B.body, frame_about(me.xyz, qmul(ry(sw * k), rz(raise * k))));
	} else if (role == ARM) {
		float sw = -sin(a.x - mm.z) * min(a.y, 1.0) * 0.6 + mm.y * b.z;
		f = frame_then(front_of(B, 1.0, 0.0, 0.0), frame_about(me.xyz, rz(sw)));
	}
	p = frame_at(f, p);
	n = turned(f.q, n);
}

void vertex() {
	rest = CUSTOM0.xyz;
	int both = int(CUSTOM0.w + 0.5);
	row = both % 1024;
	vec4 pose_a = rigged == 2 ? INSTANCE_CUSTOM : limbs_a, pose_b = rigged == 2 ? COLOR : limbs_b;
	if (rigged > 0) {
		if (int(bone(0, 0).w + 0.5) == HIPS) {
			// the small movements of its own: each animal has its own clock
			float clock = TIME + 40.0 * fract(sin(dot(MODEL_MATRIX[3].xz, vec2(12.9898, 78.233))) * 43758.5453);
			walker(both / 1024, VERTEX, NORMAL, pose_a, pose_b, clock);
		} else {
			limbs(both / 1024, VERTEX, NORMAL, UV.x, pose_a, pose_b);
		}
	}
	// the eyes, also when this is drawn for a shadow
	float away = distance(MODEL_MATRIX[3].xyz, MAIN_CAM_INV_VIEW_MATRIX[3].xyz);
	fade = vec2(min(there, smoothstep(fade_range.x, fade_range.y, away)), max(gone, smoothstep(fade_range.z, fade_range.w, away)));
	// the standing and the flying mesh of one animal share the pixels while it leaves the ground
	if (rigged > 0) { if (pose_b.w >= 0.0) { fade.x = min(fade.x, pose_b.w); } else { fade.y = max(fade.y, -pose_b.w); } }
	if (sway > 0.0) {
		// the plant bends with the wind of the land and swings in its gusts (land_wind)
		vec3 base = MODEL_MATRIX[3].xyz;
		vec2 wind = wind_at(base.xz);
		float speed = length(wind);
		vec2 f = speed > 0.01 ? wind / speed : land_way.xy;
		vec3 way = transpose(mat3(MODEL_MATRIX)) * vec3(f.x, 0.0, f.y);
		way = normalize(vec3(way.x, 0.0, way.z) + vec3(1e-5, 0.0, 0.0));
		// each plant swings at its own beat. The beat must not follow the wind: then all would race when it changes.
		vec2 land = base.xz + land_gone.zw;
		float t = land_wind.w, phase = land.x * 0.13 + land.y * 0.17;
		float push = speed * (0.08 + 0.014 * speed);
		float swing = (0.08 + 0.06 * speed) * (sin(t * wind_beat(1.1 + 0.4 * fract(phase * 1.7)) + phase) + 0.4 * sin(t * wind_beat(2.7) + VERTEX.z * 5.0 + phase));
		float k = 6.0 * sway * VERTEX.y * VERTEX.y;
		VERTEX += k * (way * (push + swing) + vec3(-way.z, 0.0, way.x) * 0.35 * swing * sin(t * wind_beat(1.3) + 1.0 + VERTEX.x * 5.0));
	}
	plant = vec2(VERTEX.y * length(MODEL_MATRIX[1].xyz), dot(normalize(NORMAL.xz + 1e-6), normalize(VERTEX.xz + 1e-6)));
}

vec4 cell_of(int k) { return texelFetch(skins, ivec2(k, row), 0); }

void fragment() {
	// The one that comes and the one that goes share the pixels: together they are always whole
	float lot = fract(52.9829189 * fract(dot(FRAGCOORD.xy, vec2(0.06711056, 0.00583715))));
	if (lot >= fade.x || lot < fade.y) { discard; }
	vec4 t0 = cell_of(0), t1 = cell_of(1), t2 = cell_of(2), t3 = cell_of(3), t4 = cell_of(4), t5 = cell_of(5);
	int stuff = int(t0.w + 0.5);
	vec3 base = t0.rgb, mark = t1.rgb;
	float gloss = t1.w, sheen = t2.z, glow = t3.x, size = t5.z;
	vec2 count = t2.xy;
	uint s = uint(t3.y) | (uint(t3.z) << 16u);
	vec2 uv = UV;
	// Near the eyes a crown has holes (count.y: how much): the sky and the branches show. Only cheap noise here,
	// as the shadows and the depth pass run it too.
	if (holes > 0.0 && stuff == CROWN) {
		vec3 q = rest * count.x * 0.7;
		float open = count.y * (1.0 - smoothstep(0.2, 0.6, length(fwidth(q))));
		if (open > 0.0 && noise(q, s) + 0.5 * noise(q * 2.7, s ^ 5u) < 0.9 * open - 0.6) { discard; }
	}
	float facing = abs(dot(NORMAL, VIEW));

	// the pattern of COAT
	vec3 c = base;
	if (t3.w > 0.0) {
		vec3 q = rest * t4.x * vec3(t4.y, 1.0, 1.0);
		float small = smoothstep(0.4, 1.2, length(fwidth(q)));
		q = bend(q, t4.z, s);
		float lines = 0.5 + 0.5 * sin(q.x * TAU), v = lines;
		if (t4.w <= 0.6) {
			vec2 d = cells(q, s);
			float spots = min(d.y - d.x, 1.0);
			v = t4.w < 0.4 ? spots : mix(spots, lines, t4.w);
		}
		c = mix(c, mark, t3.w * mix(smoothstep(t5.x - t5.y, t5.x + t5.y, v), 0.5, small));
	}
	// bands: cap, mask, collar, wing bar
	float across = abs(uv.y * 2.0 - 1.0);
	for (int k = 0; k < 3; k++) {
		vec4 d = cell_of(7 + 2 * k);
		if (d.x > 8.0) { continue; }
		vec4 col = cell_of(6 + 2 * k);
		float x = col.w < 0.5 ? uv.x : col.w < 1.5 ? 1.0 - across : across;
		x += d.z * 0.6 * noise(rest * (12.0 / size), 3u);
		c = mix(c, col.rgb, smoothstep(d.x - d.z, d.x + d.z, x) * (1.0 - smoothstep(d.y - d.z, d.y + d.z, x)));
	}

	float rough = 1.0 - 0.7 * gloss, metal = 0.0, through = 0.0;
	float bump = 0.0;                          // height, in units of the scene
	if (stuff == PLUMAGE) {
		// Soft tracts of feathers, not one by one: broad patches of tone, and short streaks along the body
		vec2 q = uv * count;
		float broad = noise(vec3(q.x * 0.22, q.y * 0.30, 0.0), s);
		float streak = noise(vec3(q.x * 0.5, q.y * 1.6, 5.0), s);
		float near = 1.0 - smoothstep(0.4, 1.2, max(fwidth(q.x) * 0.5, fwidth(q.y) * 1.6));
		c *= 0.94 + 0.16 * broad + 0.07 * streak * near;
	} else if (stuff == FEATHER) {
		float y = uv.y * 2.0 - 1.0;
		float wave = uv.x * 90.0 + abs(y) * 22.0;
		float near = 1.0 - smoothstep(0.3, 0.8, fwidth(wave));
		c *= 0.92 + 0.08 * sin(wave * TAU) * near - 0.12 * pow(abs(y), 3.0);
		c = mix(c, vec3(0.75, 0.7, 0.6), 0.5 * edge(y, 0.0, 0.05) * (1.0 - uv.x));
		through = 0.25;
	} else if (stuff == FUR) {
		vec2 q = vec2(uv.x * count.x * 0.7, uv.y * count.y * 6.0);
		float near = 1.0 - smoothstep(0.4, 1.0, max(fwidth(q.x), fwidth(q.y)));
		float hair = noise(vec3(q, 0.0), s) * near;
		c *= 0.92 + 0.35 * hair;
		c += base * 0.35 * pow(1.0 - facing, 3.0);
		bump = size * 0.003 * hair;
		rough = 1.0;
	} else if (stuff == MEMBRANE) {
		vec2 d = cells(bend(vec3(uv.x * 5.0, uv.y * 3.0, 0.0), 0.5, s), s);
		float vein = edge(d.y - d.x, 0.0, 0.05);
		c *= 1.0 - 0.18 * vein;
		bump = size * 0.002 * vein * (1.0 - smoothstep(0.1, 0.4, length(fwidth(uv * vec2(5.0, 3.0)))));
		through = 0.6;
		rough = 0.6;
	} else if (stuff == SKIN) {
		float fold = ridge(vec3(uv * count, 0.0), 3, s);
		c *= 1.15 - 0.35 * fold;
		bump = -size * 0.003 * fold * (1.0 - smoothstep(0.3, 1.0, length(fwidth(uv * count))));
	} else if (stuff == HORN) {
		c *= 0.95 + 0.08 * noise(vec3(uv.x * 3.0, uv.y * 40.0, 0.0), s);
		rough = 0.35;
	} else if (stuff == SCUTES) {
		float x = fract(uv.x * count.x);
		float plate = smoothstep(0.0, 0.25, x) * (1.0 - 0.5 * smoothstep(0.8, 1.0, x));
		c *= 0.75 + 0.35 * plate;
		bump = size * 0.0008 * plate * (1.0 - smoothstep(0.3, 1.0, fwidth(uv.x * count.x)));
		rough = 0.5;
	} else if (stuff == SCALES) {
		vec2 p = vec2(uv.y * round(count.y), uv.x * count.x), st = vec2(1.0, sqrt(3.0));
		vec2 ca = round(p / st), cb = round((p - st * 0.5) / st);
		vec2 qa = p - ca * st, qb = p - st * 0.5 - cb * st;
		bool first = dot(qa, qa) < dot(qb, qb);
		vec2 q = abs(first ? qa : qb), id = first ? ca * 2.0 : cb * 2.0 + 1.0;
		float r = max(dot(q, vec2(0.5, 0.866)), q.x) * 2.0;
		float near = 1.0 - smoothstep(0.4, 1.0, length(fwidth(p)));
		c *= mix(0.95, (0.88 + 0.2 * unit(dot_lot(ivec3(int(id.x), int(id.y), 7), 5u))) * (1.05 - 0.45 * smoothstep(0.7, 1.0, r)), near);
		bump = -near * size * 0.003 * r * r;
		rough = 0.45;
	} else if (stuff == EYE) {
		float ring = smoothstep(0.0, 1.0, uv.x * 2.2);
		float streak = 0.8 + 0.4 * noise(vec3(uv.y * 40.0, uv.x * 4.0, 0.0), s);
		c = ring < 0.38 ? vec3(0.005) : base * streak * (1.0 - 0.7 * smoothstep(0.8, 0.95, ring));
		c = mix(c, mark, smoothstep(0.95, 1.0, ring));
		// a far eye is a pixel or less: a sharp light on it blinks from frame to frame
		rough = mix(0.05, 0.6, smoothstep(0.05, 0.3, fwidth(uv.x)));
	} else if (stuff == BARK) {
		vec3 q = vec3(uv * count, 0.0);
		float px = max(fwidth(q.x), fwidth(q.y));
		vec2 d = cells(bend(q, 0.6, s), s);
		float plate = smoothstep(0.0, 0.35, d.y - d.x), grain = fbm(q * 3.0, 4, s, px * 3.0);
		c *= 0.45 + 0.75 * plate + 0.25 * grain;
		bump = 0.006 * (plate + 0.6 * grain) * (1.0 - smoothstep(0.3, 1.0, px));
		rough = 1.0;
	} else if (stuff == LEAF) {
		float y = uv.y * 2.0 - 1.0;
		float side = fract(uv.x * count.x - abs(y) * 1.6);
		float vein = max(edge(y, 0.0, 0.05), 0.6 * edge(side, 0.5, 0.07)) * (1.0 - smoothstep(0.1, 0.5, fwidth(y)));
		c = mix(c, mark, 0.5 * vein);
		through = 0.55;
		rough = 0.55;
	} else if (stuff == CROWN) {
		// bunches of leaves with dark gaps; the gaps go before they are smaller than a pixel
		vec3 q = rest * count.x;
		vec3 d = cells_id(bend(q, 0.5, s), s);
		float px = length(fwidth(q));
		// each bunch is a small dome: light at its middle, darker at its rim
		float near = 1.0 - smoothstep(0.25, 0.8, px);
		float bunch = mix(0.5, 1.0 - min(d.x, 1.0), near);
		float up_n = (INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).y;
		// the inside of the crown is in its own shade
		c = mix(base, mark, 0.35 * d.z * near) * (0.7 + 0.45 * bunch) * (0.68 + 0.4 * up_n) * (0.72 + 0.28 * smoothstep(-0.7, 0.7, plant.y));
		through = 0.5;
		rough = 0.85;
	} else {
		float flat_part = smoothstep(0.55, 0.85, (INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).y);
		vec3 q = rest * count.x;
		c = mix(mark, base, flat_part) * (0.85 + 0.5 * fbm(q, 8, s, length(fwidth(q))));
		rough = 1.0;
	}
	if (sheen > 0.0) {
		vec3 film = oklch(0.50, 0.13, t2.w + 0.16 * (1.0 - facing));
		float dark = 1.0 - smoothstep(0.15, 0.7, max(c.r, max(c.g, c.b)));
		c = mix(c, film, sheen * mix(0.12, 0.6, dark) * smoothstep(0.15, 0.6, noise(rest * (9.0 / size), 9u) * 0.5 + 0.6));
		metal = 0.4 * sheen * dark;
		rough *= 1.0 - 0.45 * sheen;
	}
	// A body that is only a few pixels wide has no sharp lights: on its tiny triangles they blink as it moves,
	// and the glow makes each blink a flash. Its bumps go too.
	float tiny = smoothstep(0.03, 0.15, length(fwidth(rest)) / max(size, 1e-6));
	rough = mix(rough, max(rough, 0.75), tiny);
	metal *= 1.0 - tiny;
	bump *= 1.0 - tiny;
	// Where a thing stands in the ground it takes the colour and the light of the ground, over a ragged line:
	// no hard edge where the two meet
	if (touch > 0.0) {
		float k = 1.0 - smoothstep(0.0, touch, plant.x + touch * 0.45 * noise(rest * (4.0 / touch), 5u));
		vec3 up_v = (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz;
		c = mix(c, ground_colour * (0.85 + 0.3 * noise(rest * (9.0 / touch), 6u)), 0.85 * k);
		NORMAL = normalize(mix(NORMAL, up_v, 0.6 * k));
		rough = mix(rough, 1.0, k);
		bump *= 1.0 - k;
	}
	float spec = 0.5;
	weathered(c, rough, spec, bump, (INV_VIEW_MATRIX * vec4(NORMAL, 0.0)).xyz, (INV_VIEW_MATRIX * vec4(VERTEX, 1.0)).xyz);
	if (bump != 0.0) {
		NORMAL = bumped(NORMAL, VERTEX, bump);
	}
	c *= 1.0 - 0.55 * cloud_shadow((INV_VIEW_MATRIX * vec4(VERTEX, 1.0)).xyz, land_sun.xyz) * land_sun.w;
	ALBEDO = clamp(c, vec3(0.0), vec3(1.0));
	ROUGHNESS = clamp(rough, 0.04, 1.0);
	METALLIC = metal;
	SPECULAR = spec;
	EMISSION = c * glow * 1.6;
	BACKLIGHT = c * through;
}
