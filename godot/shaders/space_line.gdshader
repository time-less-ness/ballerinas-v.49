// The orbit of a planet or a moon
shader_type spatial;
render_mode unshaded, depth_draw_never, depth_test_disabled, cull_disabled, blend_add, fog_disabled;
uniform vec3 tint = vec3(0.3, 0.5, 0.6);
uniform float there = 1.0;
varying float turn;
void vertex() { turn = UV.x; }
void fragment() { ALBEDO = tint * there * (0.35 + 0.65 * turn); ALPHA = 1.0; }
