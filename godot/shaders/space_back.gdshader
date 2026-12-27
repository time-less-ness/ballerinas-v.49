// Puts the picture of space_glow behind all other things
shader_type spatial;
render_mode unshaded, depth_draw_never, depth_test_disabled, cull_disabled, blend_mix, fog_disabled;
uniform sampler2D glow : filter_linear, repeat_disable;
void vertex() { POSITION = vec4(VERTEX.xy, 0.5, 1.0); }
// The rays start at places that differ from pixel to pixel, and the mean of 3 x 3 of them has no pattern
void fragment() {
	vec2 one = 1.0 / vec2(textureSize(glow, 0));
	vec3 sum = vec3(0.0);
	for (int k = 0; k < 9; k++) sum += texture(glow, SCREEN_UV + one * vec2(float(k % 3 - 1), float(k / 3 - 1)) * 0.9).rgb;
	ALBEDO = sum / 9.0;
	ALPHA = 1.0;
}
