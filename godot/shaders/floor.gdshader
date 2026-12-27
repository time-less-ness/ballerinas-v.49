// The floor of the stage: a ruler. It fades away, and it takes shadows.
shader_type spatial;
render_mode blend_mix, cull_disabled, depth_draw_never;

// The size of one square, in units
uniform float cell = 0.1;
varying vec3 at;

void vertex() { at = VERTEX; }

float lines(vec2 p) {
	vec2 w = fwidth(p);
	vec2 d = abs(fract(p - 0.5) - 0.5) / max(w, vec2(1e-6));
	return (1.0 - smoothstep(0.4, 1.4, min(d.x, d.y))) * (1.0 - smoothstep(0.15, 0.5, max(w.x, w.y)));
}

void fragment() {
	vec2 p = at.xz / cell;
	float line = max(0.35 * lines(p), 0.8 * lines(p / 10.0));
	ALBEDO = mix(vec3(0.30, 0.32, 0.34), vec3(0.08, 0.11, 0.13), line);
	ROUGHNESS = 0.95;
	SPECULAR = 0.2;
	ALPHA = 0.92 * (1.0 - smoothstep(4.0, 34.0, length(at.xz)));
}
