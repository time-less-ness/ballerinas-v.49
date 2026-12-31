// Stars as points. VERTEX is the place from the middle of the layer, in units of the layer; UV.x is log10 of the
// brightness in Suns, COLOR.a is the radius (`Points::add` in stars.rs). The eye is at the origin of the scene.
shader_type spatial;
render_mode unshaded, depth_draw_never, depth_test_disabled, cull_disabled, blend_add, fog_disabled;

uniform vec3 eye;               // from the middle of the layer, in its units
uniform vec3 eye_rest;          // what the 32-bit `eye` leaves out; UV.y and UV2: the same for the star
uniform vec3 target;            // the stars near it show; they fade at `reach`
uniform float reach = 1e9;
uniform float unit;             // light years
uniform float power = 5000.0;   // brightness 1 is the faintest star that shows
uniform float there = 1.0;
uniform sampler2D glow : filter_nearest, repeat_disable;       // its fourth number: the dust in front (space_glow.gdshader)
uniform float view = 1.0;       // how wide the view is, in light years
uniform float ball = 0.0;       // stars with no system: the slope of one pixel, and their balls come later. 0: stars with planets
uniform float fine = 1.0;       // pixels of the window for each pixel of the design
// the black hole (crates/stage/src/scene/space/mod.rs): its way from the eye, z up, and its radius; its distance. Light years.
global uniform vec4 hole_lens;
global uniform float hole_far;
uniform bool inner = false;     // the second picture of the stars behind the hole, inside its ring; no other star
varying flat vec3 tint;
varying flat float size;
varying flat float shine;
varying flat float flare;       // the length of the rays, in pixels of the design
varying flat float span;        // the side of the point, in pixels of the design

void vertex() {
	// the large parts first: they are near each other, so their difference is exact, and then the small ones
	vec3 v = (VERTEX - eye) + (vec3(UV.y, UV2) - eye_rest);
	float far = length(v), ly = far * unit;
	// The second picture is only for stars that are nearly behind the hole: all others go at once. (They are all of them,
	// and this pass costs as much as the first.)
	vec3 h0 = vec3(hole_lens.x, hole_lens.z, -hole_lens.y);
	float e0 = 2.0 * hole_lens.w * max(ly - hole_far, 0.0) / (hole_far * max(ly, 1e-20));
	if (inner && (hole_lens.w <= 0.0 || ly <= hole_far || dot(v, h0) < far * cos(min(60.0 * sqrt(e0), 1.5)))) {
		POSITION = vec4(2.0, 2.0, 2.0, 1.0);
		POINT_SIZE = 1.0;
		tint = vec3(0.0);
		size = 1.0; shine = 0.0; flare = 1.0; span = 1.0;
	} else {
		float e = pow(10.0, UV.x) / (ly * ly) * power;
		// a point: larger when it is brighter, as the eye sees it
		float m = log2(1.0 + e);
		size = clamp(0.9 + 0.38 * m, 1.3, 8.0);
		shine = smoothstep(7.0, 14.0, m);
		// Six rays, as a lens with six sides makes them: about 1 pixel for a faint star, up to 38 for the brightest. The point
		// is only as large as it must be, so the many faint stars cost nothing more.
		flare = 1.0 + 37.0 * pow(smoothstep(6.0, 18.0, m), 1.7);
		span = max(size * 2.0 + 1.0, 2.0 * flare + 1.0);
		float light = smoothstep(0.35, 6.0, m + 0.35) * 0.95;
		light *= 1.0 - smoothstep(0.75, 1.0, distance(VERTEX, target) / reach);
		// nearer: space_sun draws it. A star with no system stays a point until its disc is about a pixel (`BALL` in stars.rs)
		float disc = ball > 0.0 ? pow(10.0, COLOR.a * 7.0 - 3.0) * 7.3535e-8 / max(ly, 1e-20) / ball : 0.0;
		light *= ball > 0.0 ? 1.0 - smoothstep(0.7, 2.0, disc) : smoothstep(0.05, 0.1, ly);
		// A star behind the hole shows in two places: farther out from it and brighter, and inside the ring at the other
		// side, fainter (`inner`). A lens of one mass.
		vec3 u = v / max(far, 1e-20), h = vec3(hole_lens.x, hole_lens.z, -hole_lens.y);
		bool lensed = false;
		if (ly > hole_far && hole_lens.w > 0.0 && dot(u, h) > 0.0) {
			float e2 = 2.0 * hole_lens.w * (ly - hole_far) / (hole_far * ly);
			vec3 side = u - h * dot(u, h);
			float beta = atan(length(side), dot(u, h)), x = beta / sqrt(e2);
			if (x < 60.0 && length(side) > 1e-9) {
				float root = sqrt(beta * beta + 4.0 * e2), theta = 0.5 * (beta + (inner ? -root : root));
				u = h * cos(theta) + normalize(side) * sin(theta);
				float both = (x * x + 2.0) / (2.0 * max(x, 1e-3) * sqrt(x * x + 4.0));
				light *= min(both + (inner ? -0.5 : 0.5), 5.0);
				lensed = true;
			}
		}
		if (inner && !lensed) light = 0.0;
		vec4 at = PROJECTION_MATRIX * vec4(mat3(VIEW_MATRIX) * u, 1.0);
		// dust hides the stars behind it
		// A star this weak is hardly a dot, and there are hundreds of thousands of them: each costs its pixels. They fade
		// out softly before the cut, so none goes in one frame.
		light *= smoothstep(0.03, 0.06, light);
		if (at.w > 0.0 && light * there > 0.004) {
			vec3 seen = mat3(VIEW_MATRIX) * v;
			// the picture has y down; the matrix can have it up or down
			vec2 uv = vec2(0.5) + vec2(0.5, -0.5) * seen.xy / max(-seen.z, 1e-20) * vec2(abs(PROJECTION_MATRIX[0][0]), abs(PROJECTION_MATRIX[1][1]));
			float dust = textureLod(glow, clamp(uv, 0.0, 1.0), 0.0).a, place = exp2(fract(dust) * 16.0 - 8.0);
			light *= 1.0 - floor(dust) / 31.0 * smoothstep(0.75, 1.3, ly / view / place);
		}
		tint = COLOR.rgb * light * there;
		POSITION = light * there < 0.004 ? vec4(2.0, 2.0, 2.0, 1.0) : vec4(at.xy, at.w * 0.5, at.w);
		POINT_SIZE = span * fine;
	}
}
float sq_(float x) { return x * x; }
// Light along the six rays at `q` pixels from the middle: thin, and weaker to their ends. One ray goes up.
float rays(vec2 q) {
	float r = length(q), sum = 0.0;
	for (int k = 0; k < 3; k++) {
		float a = 1.5708 + 1.0472 * float(k);
		vec2 way = vec2(cos(a), sin(a));
		float side = abs(dot(q, vec2(-way.y, way.x)));
		sum += exp(-side * side / 0.45);
	}
	float x = r / flare;
	return sum * sq_(max(1.0 - x, 0.0)) * smoothstep(0.6, 1.6, r);
}
void fragment() {
	vec2 q = (POINT_COORD - 0.5) * span;
	float r = length(q);
	float core = exp(-r * r * 1.4), halo = mix(0.35, 0.6, shine) * exp(-r * mix(1.5, 0.75, shine)) * (1.0 - smoothstep(size * 0.4, size + 0.4, r)) * smoothstep(1.8, 4.0, size);
	ALBEDO = mix(tint, vec3(max(tint.r, tint.b)), 0.35 * smoothstep(3.0, 7.0, size)) * core + mix(tint, vec3(dot(tint, vec3(0.33))), 0.15) * halo;
	if (flare > 2.0) ALBEDO += mix(tint, vec3(dot(tint, vec3(0.33))), 0.25) * 0.45 * rays(q);
	ALPHA = 1.0;
}
