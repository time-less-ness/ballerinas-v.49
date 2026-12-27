//! Rough edges: a compositor effect after the transparent pass, before glow and tonemap. No line stays straight.
//!
//! Each pixel takes the colour from a point near it. The offset is noise in the world, so it stays on the thing while
//! the eyes move. Its size comes from the roughness of the surface: 0.01 (glass, metal) keeps a straight edge, 0.5
//! makes a ragged one, 1 a very ragged one. The noise has octaves 3 times smaller each, and only those of 2 to 60
//! pixels count, so the edge is equally ragged near and far. A thing in front also gives its offset to the pixels
//! next to it, so its edge goes out as well as in. Only pixels near an outline or a crease move: inside a surface
//! the pattern stays sharp. A short smear along the offset softens hard polygon edges.
//!
//! First a filter: a pixel that is NaN or infinite takes the mean of its good neighbours, and colours stay in 0..MAX.
//! A bad pixel spread by the offset, the glow and the blur makes a disc that flashes for one frame (adviser-botarena).

use godot::classes::compositor_effect::EffectCallbackType;
use godot::classes::rendering_device::{SamplerFilter, SamplerRepeatMode, ShaderLanguage, ShaderStage, TextureUsageBits, UniformType};
use godot::classes::{
    CompositorEffect, ICompositorEffect, RdSamplerState, RdShaderSource, RdTextureFormat, RdTextureView, RdUniform, RenderData, RenderSceneBuffersRd, RenderingDevice, RenderingServer,
    UniformSetCacheRd,
};
use godot::prelude::*;

/// The largest offset, in points (2 pixels on a Retina screen)
const REACH: f32 = 10.0;
/// Brightest colour kept: far above white, so the sun on a wet leaf still glows
const MAX: f32 = 2000.0;

#[derive(GodotClass)]
#[class(base = CompositorEffect)]
pub struct Rough {
    base: Base<CompositorEffect>,
    shader: Rid,
    pipeline: Rid,
    copy_shader: Rid,
    copy_pipeline: Rid,
    linear: Rid,
    nearest: Rid,
    copy: Rid,
    copy_size: Vector2i,
    /// Pixels for one point
    scale: f32,
    /// 0: no offset (the filter still works); 1: as made
    pub gain: f32,
    failed: bool,
}

#[godot_api]
impl ICompositorEffect for Rough {
    fn init(base: Base<CompositorEffect>) -> Self {
        let none = Rid::Invalid;
        Rough { base, shader: none, pipeline: none, copy_shader: none, copy_pipeline: none, linear: none, nearest: none, copy: none, copy_size: Vector2i::ZERO, scale: 1.0, gain: 1.0, failed: false }
    }

    fn render_callback(&mut self, _kind: i32, data: Option<Gd<RenderData>>) {
        let Some(data) = data else { return };
        let Some(mut rd) = RenderingServer::singleton().get_rendering_device() else { return };
        if !self.pipeline.is_valid() && !self.setup(&mut rd) {
            return;
        }
        let Some(buffers) = data.get_render_scene_buffers().and_then(|b| b.try_cast::<RenderSceneBuffersRd>().ok()) else { return };
        let Some(scene) = data.get_render_scene_data() else { return };
        let size = buffers.get_internal_size();
        if size.x <= 0 || size.y <= 0 {
            return;
        }
        let proj = scene.get_cam_projection();
        let cam = scene.get_cam_transform();
        // from the screen to the world in one matrix: the camera after the inverse projection
        let inv = proj.inverse().cols.map(|c| [c.x, c.y, c.z, c.w]);
        let b = cam.basis;
        let m = [b.col_a(), b.col_b(), b.col_c(), cam.origin].map(|v| [v.x, v.y, v.z]);
        let mut push: Vec<f32> = Vec::with_capacity(28);
        for c in inv {
            let w = (0..3).map(|r| m[0][r] * c[0] + m[1][r] * c[1] + m[2][r] * c[2] + m[3][r] * c[3]);
            push.extend(w);
            push.push(c[3]);
        }
        let o = cam.origin;
        // pixels for one unit at a distance of one unit
        let focal = proj.cols[1].y.abs() * size.y as f32 * 0.5;
        push.extend_from_slice(&[o.x, o.y, o.z, focal, size.x as f32, size.y as f32, REACH * self.scale, self.gain, self.scale, 0.0, 0.0, 0.0]);
        let bytes: Vec<u8> = push.iter().flat_map(|f| f.to_le_bytes()).collect();
        let bytes = PackedByteArray::from(bytes.as_slice());
        let (gx, gy) = ((size.x as u32).div_ceil(8), (size.y as u32).div_ceil(8));
        let has_rough = buffers.has_texture("forward_clustered", "normal_roughness");
        for view in 0..buffers.get_view_count() {
            let color = buffers.get_color_layer(view);
            let depth = buffers.get_depth_layer(view);
            if self.copy_size != size || !self.copy.is_valid() {
                if self.copy.is_valid() {
                    rd.free_rid(self.copy);
                }
                let Some(src) = rd.texture_get_format(color) else { return };
                let mut f = RdTextureFormat::new_gd();
                f.set_format(src.get_format());
                f.set_width(size.x as u32);
                f.set_height(size.y as u32);
                f.set_usage_bits(TextureUsageBits::SAMPLING_BIT | TextureUsageBits::STORAGE_BIT);
                self.copy = rd.texture_create(&f, &RdTextureView::new_gd());
                self.copy_size = size;
            }
            let c0 = uniform(UniformType::IMAGE, 0, &[color]);
            let c1 = uniform(UniformType::IMAGE, 1, &[self.copy]);
            let set = UniformSetCacheRd::get_cache(self.copy_shader, 0, &array![&c0, &c1]);
            let max = PackedByteArray::from([MAX, 0.0, 0.0, 0.0].iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>().as_slice());
            let cl = rd.compute_list_begin();
            rd.compute_list_bind_compute_pipeline(cl, self.copy_pipeline);
            rd.compute_list_bind_uniform_set(cl, set, 0);
            rd.compute_list_set_push_constant(cl, &max, max.len() as u32);
            rd.compute_list_dispatch(cl, gx, gy, 1);
            rd.compute_list_end();
            if self.gain <= 0.0 || !has_rough {
                continue;
            }
            let rough = buffers.get_texture_slice("forward_clustered", "normal_roughness", view as u32, 0, 1, 1);
            let u0 = uniform(UniformType::IMAGE, 0, &[color]);
            let u1 = uniform(UniformType::SAMPLER_WITH_TEXTURE, 1, &[self.linear, self.copy]);
            let u2 = uniform(UniformType::SAMPLER_WITH_TEXTURE, 2, &[self.nearest, depth]);
            let u3 = uniform(UniformType::SAMPLER_WITH_TEXTURE, 3, &[self.nearest, rough]);
            let set = UniformSetCacheRd::get_cache(self.shader, 0, &array![&u0, &u1, &u2, &u3]);
            let cl = rd.compute_list_begin();
            rd.compute_list_bind_compute_pipeline(cl, self.pipeline);
            rd.compute_list_bind_uniform_set(cl, set, 0);
            rd.compute_list_set_push_constant(cl, &bytes, bytes.len() as u32);
            rd.compute_list_dispatch(cl, gx, gy, 1);
            rd.compute_list_end();
        }
    }
}

impl Rough {
    fn setup(&mut self, rd: &mut Gd<RenderingDevice>) -> bool {
        if self.failed {
            return false;
        }
        self.failed = true;
        let Some(shader) = compile(rd, GLSL) else { return false };
        let Some(copy) = compile(rd, COPY_GLSL) else { return false };
        self.failed = false;
        (self.shader, self.copy_shader) = (shader, copy);
        self.pipeline = rd.compute_pipeline_create(shader);
        self.copy_pipeline = rd.compute_pipeline_create(copy);
        let mut sampler = |filter: SamplerFilter| {
            let mut s = RdSamplerState::new_gd();
            s.set_min_filter(filter);
            s.set_mag_filter(filter);
            s.set_repeat_u(SamplerRepeatMode::CLAMP_TO_EDGE);
            s.set_repeat_v(SamplerRepeatMode::CLAMP_TO_EDGE);
            rd.sampler_create(&s)
        };
        self.linear = sampler(SamplerFilter::LINEAR);
        self.nearest = sampler(SamplerFilter::NEAREST);
        self.pipeline.is_valid() && self.copy_pipeline.is_valid()
    }
}

fn compile(rd: &mut Gd<RenderingDevice>, code: &str) -> Option<Rid> {
    let mut src = RdShaderSource::new_gd();
    src.set_language(ShaderLanguage::GLSL);
    src.set_stage_source(ShaderStage::COMPUTE, code);
    let spirv = rd.shader_compile_spirv_from_source(&src)?;
    let err = spirv.get_stage_compile_error(ShaderStage::COMPUTE);
    if !err.is_empty() {
        godot_error!("rough shader: {err}");
        return None;
    }
    Some(rd.shader_create_from_spirv(&spirv)).filter(|r| r.is_valid())
}

impl Drop for Rough {
    fn drop(&mut self) {
        if let Some(mut rd) = RenderingServer::singleton().get_rendering_device() {
            for r in [self.copy, self.linear, self.nearest, self.pipeline, self.shader, self.copy_pipeline, self.copy_shader] {
                if r.is_valid() {
                    rd.free_rid(r);
                }
            }
        }
    }
}

fn uniform(t: UniformType, binding: i32, ids: &[Rid]) -> Gd<RdUniform> {
    let mut u = RdUniform::new_gd();
    u.set_uniform_type(t);
    u.set_binding(binding);
    for &id in ids {
        u.add_id(id);
    }
    u
}

/// The effect, for a camera's compositor. `gain` 0: only the filter.
pub fn effect(gain: f32) -> Gd<Rough> {
    let mut e = Rough::new_gd();
    // here, on the main thread: not in the callback
    {
        let mut r = e.bind_mut();
        r.scale = godot::classes::DisplayServer::singleton().screen_get_scale().max(1.0);
        r.gain = gain;
    }
    e.set_effect_callback_type(EffectCallbackType::POST_TRANSPARENT);
    e.set_access_resolved_color(true);
    e.set_access_resolved_depth(true);
    e.set_needs_normal_roughness(true);
    e
}

/// Bad pixels mended in the frame itself (so glow and blur see them mended too) and in the copy that the offset reads
const COPY_GLSL: &str = r#"
#version 450
layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;
layout(rgba16f, set = 0, binding = 0) uniform image2D color_img;
layout(rgba16f, set = 0, binding = 1) uniform writeonly image2D copy_img;
layout(push_constant, std430) uniform Pc { float max_v; float a; float b; float c; } pc;

bool ok(vec3 c) { return !any(isnan(c)) && !any(isinf(c)); }

void main() {
	ivec2 px = ivec2(gl_GlobalInvocationID.xy);
	ivec2 size = imageSize(color_img);
	if (any(greaterThanEqual(px, size))) {
		return;
	}
	vec4 c = imageLoad(color_img, px);
	bool bad = !ok(c.rgb);
	bool out_ = !bad && (max(c.r, max(c.g, c.b)) > pc.max_v || min(c.r, min(c.g, c.b)) < 0.0);
	if (bad) {
		vec3 acc = vec3(0.0);
		float n = 0.0;
		for (int y = -1; y <= 1; y++) {
			for (int x = -1; x <= 1; x++) {
				vec3 s = imageLoad(color_img, clamp(px + ivec2(x, y), ivec2(0), size - 1)).rgb;
				if ((x != 0 || y != 0) && ok(s)) {
					acc += clamp(s, vec3(0.0), vec3(pc.max_v));
					n += 1.0;
				}
			}
		}
		c.rgb = n > 0.0 ? acc / n : vec3(0.0);
	} else {
		c.rgb = clamp(c.rgb, vec3(0.0), vec3(pc.max_v));
	}
	if (isnan(c.a) || isinf(c.a)) {
		c.a = 1.0;
	}
	if (bad || out_) {
		imageStore(color_img, px, c);
	}
	imageStore(copy_img, px, c);
}
"#;

const GLSL: &str = r#"
#version 450
layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;
layout(rgba16f, set = 0, binding = 0) uniform image2D color_img;
layout(set = 0, binding = 1) uniform sampler2D src;
layout(set = 0, binding = 2) uniform sampler2D depth_tex;
layout(set = 0, binding = 3) uniform sampler2D rough_tex;
layout(push_constant, std430) uniform Params {
	mat4 to_world;
	vec3 eye;
	float focal;
	vec2 size;
	float reach;
	float gain;
	float scale;
	float pad0;
	float pad1;
	float pad2;
} pc;

uint lot(ivec3 q, uint s) {
	uint h = uint(q.x) * 73856093u ^ uint(q.y) * 19349663u ^ uint(q.z) * 83492791u ^ s * 2654435761u;
	h ^= h >> 16; h *= 0x7feb352du; h ^= h >> 15; h *= 0x846ca68bu; h ^= h >> 16;
	return h;
}
// Two channels of value noise, -1 to 1
vec2 noise2(vec3 p, uint s) {
	ivec3 i = ivec3(floor(p));
	vec3 f = fract(p);
	vec3 u = f * f * (3.0 - 2.0 * f);
	vec2 v[8];
	for (int k = 0; k < 8; k++) {
		uint h = lot(i + ivec3(k & 1, (k >> 1) & 1, k >> 2), s);
		v[k] = vec2(float(h & 0xffffu), float(h >> 16)) / 32767.5 - 1.0;
	}
	vec2 a = mix(mix(v[0], v[1], u.x), mix(v[2], v[3], u.x), u.y);
	vec2 b = mix(mix(v[4], v[5], u.x), mix(v[6], v[7], u.x), u.y);
	return mix(a, b, u.z);
}

// Reversed depth: 0 is the sky
float depth_at(vec2 p) { return texture(depth_tex, p / pc.size).r; }
vec3 world_at(vec2 p, float z) {
	vec4 v = pc.to_world * vec4(p / pc.size * 2.0 - 1.0, z, 1.0);
	return v.xyz / v.w;
}
// As Godot's normal_roughness_compatibility
float rough_at(vec2 p) {
	float r = texture(rough_tex, p / pc.size).w;
	if (r > 0.5) { r = 1.0 - r; }
	return clamp(r / (127.0 / 255.0), 0.0, 1.0);
}
vec3 normal_at(vec2 p) { return normalize(texture(rough_tex, p / pc.size).xyz * 2.0 - 1.0 + 1e-6); }

// The offset in pixels for the surface seen at pixel p
vec2 offset(vec2 p, float z) {
	if (z <= 1e-7) { return vec2(0.0); }
	float r = rough_at(p);
	float amp = r * r * pc.gain;
	if (amp < 0.004) { return vec2(0.0); }
	vec3 w = world_at(p, z);
	float far = max(distance(w, pc.eye), 1e-4);
	vec2 d = vec2(0.0);
	float size = 0.03;
	// octaves 3 times smaller each: only those of 2 to 30 pixels
	for (int k = 0; k < 9; k++) {
		float px = size * pc.focal / far;
		float on = smoothstep(2.0, 5.0, px / pc.scale) * (1.0 - smoothstep(14.0, 30.0, px / pc.scale));
		if (on > 0.0) {
			d += on * 0.25 * px * noise2(w / size, uint(k));
		}
		size *= 3.0;
	}
	d *= amp;
	float l = length(d);
	return l > pc.reach ? d * (pc.reach / l) : d;
}

void main() {
	ivec2 px = ivec2(gl_GlobalInvocationID.xy);
	if (px.x >= int(pc.size.x) || px.y >= int(pc.size.y)) {
		return;
	}
	vec2 p = vec2(px) + 0.5;
	float z = depth_at(p);
	vec3 n = normal_at(p);
	// Only near an edge: an outline (a step in depth) or a crease (a step in the normal). Inside, the pattern stays.
	float h = pc.reach * 0.7, edge = 0.0, best = z;
	vec2 d = vec2(0.0);
	const vec2 TAPS[4] = vec2[](vec2(1.0, 0.0), vec2(-1.0, 0.0), vec2(0.0, 1.0), vec2(0.0, -1.0));
	for (int k = 0; k < 4; k++) {
		vec2 q = p + TAPS[k] * h;
		float zq = depth_at(q);
		edge = max(edge, smoothstep(0.004, 0.02, abs(zq - z) / max(max(z, zq), 1e-7)));
		edge = max(edge, smoothstep(0.92, 0.7, dot(n, normal_at(q))) * step(1e-7, z));
		// A thing in front gives its own offset, if that lands on it: its edge goes out as well as in
		if (zq > best * 1.02 + 1e-7) {
			vec2 dq = offset(q, zq);
			// well inside it: a pixel of the rim has the colour of both
			vec2 in_ = p + dq + normalize(dq + 1e-6) * 1.5 * pc.scale;
			if (abs(depth_at(p + dq) - zq) < zq * 0.02 && abs(depth_at(in_) - zq) < zq * 0.02) {
				best = zq;
				d = dq;
			}
		}
	}
	// a borrowed offset stays whole: it was tested where it lands
	if (best == z) {
		if (edge <= 0.0) {
			return;
		}
		d = offset(p, z) * edge;
		// its own offset never takes the colour of a thing in front: that is the job of the thing in front
		if (depth_at(p + d) > z * 1.02 + 1e-7 || depth_at(p + 1.2 * d) > z * 1.02 + 1e-7) {
			return;
		}
	}
	if (dot(d, d) < 0.01) {
		return;
	}
	// a short smear along the offset
	vec3 c = 0.5 * texture(src, (p + d) / pc.size).rgb + 0.25 * texture(src, (p + 0.7 * d) / pc.size).rgb + 0.25 * texture(src, (p + 1.2 * d) / pc.size).rgb;
	imageStore(color_img, px, vec4(c, imageLoad(color_img, px).a));
}
"#;
