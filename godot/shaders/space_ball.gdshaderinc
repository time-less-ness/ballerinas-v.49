// A quad for a round body. The eye is at the origin. `at` is the middle of the body in units of `r`, its radius on
// the screen (never less than some pixels). Near a body the quad is the full window.
uniform vec3 at;
uniform float half_wide = 1.1;
uniform bool full = false;
uniform float px = 0.001;       // the slope of one pixel
varying vec3 ray;
varying vec3 onto;

void place(vec2 v, mat4 proj, mat4 view, mat4 inv_proj, mat4 inv_view, out vec4 pos, out vec3 to_ray, out vec3 to_onto) {
	if (full) {
		pos = vec4(v, 0.5, 1.0);
		vec4 p = inv_proj * vec4(v, 0.5, 1.0);
		to_ray = mat3(inv_view) * (p.xyz / p.w);
		to_onto = -at;
	} else {
		vec3 n = normalize(at), a = normalize(cross(abs(n.y) > 0.99 ? vec3(1.0, 0.0, 0.0) : vec3(0.0, 1.0, 0.0), n)), b = cross(n, a);
		to_onto = (a * v.x + b * v.y) * half_wide;
		to_ray = to_onto + at;
		// the scale does not change the picture: all is near the eye for the graphics card
		vec4 p = proj * vec4(mat3(view) * (to_ray / length(at)), 1.0);
		pos = vec4(p.xy, 0.5 * p.w, p.w);
	}
}
// The point of the ray that is nearest to the middle, from the middle. Exact for a body that is far away.
vec3 low_point(vec3 d) { return onto - d * dot(onto, d); }
