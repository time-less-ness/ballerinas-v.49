//! The sun and the sky of a world.

use ballerinas_core::form::tools::{lerp, oklch};
use ballerinas_core::form::World;
use godot::classes::environment::{AmbientSource, BgMode, ReflectionSource, ToneMapper};
use godot::classes::light_3d::Param;
use godot::classes::sky::{ProcessMode, RadianceSize};
use godot::classes::{DirectionalLight3D, Environment, Node3D, ProceduralSkyMaterial, ShaderMaterial, Sky, WorldEnvironment};
use godot::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hour {
    Morning,
    Noon,
    Evening,
    Night,
}

impl Hour {
    pub const ALL: [Hour; 4] = [Hour::Morning, Hour::Noon, Hour::Evening, Hour::Night];
    pub fn name(self) -> &'static str {
        match self { Hour::Morning => "morning", Hour::Noon => "noon", Hour::Evening => "evening", Hour::Night => "night" }
    }
    /// Height of the sun, direction (degrees), strength, warmth from 0 to 1
    fn sun(self) -> (f32, f32, f32, f32) {
        match self {
            Hour::Morning => (34.0, -40.0, 2.2, 0.25),
            Hour::Noon => (66.0, -30.0, 2.4, 0.05),
            Hour::Evening => (9.0, 50.0, 2.0, 1.0),
            Hour::Night => (48.0, 20.0, 0.16, 0.0),
        }
    }
}

pub struct Light {
    sun: Gd<DirectionalLight3D>,
    sky: Gd<ProceduralSkyMaterial>,
    env: Gd<Environment>,
    res: Gd<Sky>,
    /// The sky of a land is on (land/sky.rs)
    on_land: bool,
}

/// The hue of the sky (oklch): blue for a normal star and air, moved to the colours of the world by the steepness
/// of its air
pub(crate) fn sky_hue(world: &World) -> f32 {
    let p = &world.palette;
    let odd = ((p.slope - 2.0).abs() * 0.5 - 0.3).clamp(0.0, 0.7);
    lerp(0.69, 0.69 + ((p.base - 0.69 + 0.5).rem_euclid(1.0) - 0.5), odd)
}

pub(crate) fn colour(v: glam::Vec3) -> Color {
    Color::from_rgb(v.x, v.y, v.z).linear_to_srgb()
}

impl Light {
    pub fn new(parent: &mut Gd<Node3D>) -> Self {
        let mut sun = DirectionalLight3D::new_alloc();
        sun.set_shadow(true);
        sun.set_param(Param::SIZE, 0.6);
        sun.set_param(Param::SHADOW_NORMAL_BIAS, 1.2);
        let sky = ProceduralSkyMaterial::new_gd();
        let mut s = Sky::new_gd();
        s.set_material(&sky);
        let mut env = Environment::new_gd();
        env.set_background(BgMode::SKY);
        env.set_sky(&s);
        env.set_ambient_source(AmbientSource::SKY);
        // part of the light from all sides has no colour, or a green sky makes black-green shadows
        env.set_ambient_light_sky_contribution(0.55);
        env.set_reflection_source(ReflectionSource::SKY);
        env.set_tonemapper(ToneMapper::AGX);
        env.set_ssao_enabled(true);
        env.set_glow_enabled(true);
        env.set_glow_intensity(0.35);
        let mut world = WorldEnvironment::new_alloc();
        world.set_environment(&env);
        parent.add_child(&sun);
        parent.add_child(&world);
        Light { sun, sky, env, res: s, on_land: false }
    }

    /// The sky of a land: its own shader, and land/sky.rs sets the sun and the air each frame
    pub(crate) fn land(&mut self, sky: &Gd<ShaderMaterial>) -> (&mut Gd<DirectionalLight3D>, &mut Gd<Environment>) {
        if !self.on_land {
            self.on_land = true;
            self.res.set_material(sky);
            // the sky changes each frame: a small light from all sides, made in some frames
            self.res.set_radiance_size(RadianceSize::SIZE_64);
            self.res.set_process_mode(ProcessMode::INCREMENTAL);
            self.env.set_ambient_source(AmbientSource::COLOR);
        }
        (&mut self.sun, &mut self.env)
    }

    /// Back to the sky of a line-up
    fn off_land(&mut self) {
        if std::mem::take(&mut self.on_land) {
            self.res.set_material(&self.sky);
            self.res.set_radiance_size(RadianceSize::SIZE_256);
            self.res.set_process_mode(ProcessMode::AUTOMATIC);
            self.env.set_ambient_source(AmbientSource::SKY);
            self.env.set_fog_height_density(0.0);
            self.env.set_fog_sky_affect(0.0);
            self.sun.set_param(Param::SHADOW_OPACITY, 1.0);
            // no cloud shadows on a line-up
            godot::classes::RenderingServer::singleton().global_shader_parameter_set("land_cloud", &Vector4::new(0.0, 1e6, 0.0, 0.0).to_variant());
        }
    }

    /// Space has its own light: black behind all, and no air
    pub fn space(&mut self, on: bool) {
        self.off_land();
        self.sun.set_visible(!on);
        self.env.set_background(if on { BgMode::COLOR } else { BgMode::SKY });
        self.env.set_bg_color(Color::BLACK);
        self.env.set_ssao_enabled(!on);
        self.env.set_tonemapper(if on { ToneMapper::ACES } else { ToneMapper::AGX });
        if on {
            self.env.set_fog_enabled(false);
            self.env.set_tonemap_exposure(1.0);
        }
    }

    /// `reach` is how far shadows go, in units; `haze` is the density of the air near the ground (0: none)
    pub fn set(&mut self, world: &World, hour: Hour, reach: f32, haze: f32) {
        self.off_land();
        let (high, side, power, warm) = hour.sun();
        self.sun.set_rotation_degrees(Vector3::new(-high, side, 0.0));
        self.sun.set_param(Param::ENERGY, power);
        self.sun.set_param(Param::SHADOW_MAX_DISTANCE, reach);
        self.sun.set_param(Param::SHADOW_NORMAL_BIAS, 1.2);
        self.sun.set_color(Color::from_rgb(1.0, lerp(0.97, 0.66, warm), lerp(0.93, 0.38, warm)));
        let hue = sky_hue(world);
        let day = if hour == Hour::Night { 0.12 } else { lerp(1.0, 0.75, warm) };
        let top = oklch(lerp(0.55, 0.42, warm) * day.sqrt(), 0.10 * day, hue);
        let low = oklch(lerp(0.86, 0.78, warm) * day.sqrt(), lerp(0.03, 0.12, warm) * day, lerp(hue, 0.15, warm));
        let ground = low * 0.8;
        self.sky.set_sky_top_color(colour(top));
        self.sky.set_sky_horizon_color(colour(low));
        self.sky.set_ground_horizon_color(colour(low));
        self.sky.set_ground_bottom_color(colour(ground));
        self.sky.set_sun_angle_max(6.0);
        self.env.set_ambient_light_color(colour(oklch(lerp(0.80, 0.70, warm) * day.sqrt(), 0.02, 0.7)));
        self.env.set_ambient_light_energy(1.15 + 0.9 * warm);
        // the eye opens in the dark
        self.env.set_tonemap_exposure(match hour { Hour::Morning | Hour::Noon => 1.0, Hour::Evening => 1.7, Hour::Night => 2.6 });
        self.env.set_fog_enabled(haze > 0.0);
        if haze > 0.0 {
            self.env.set_fog_density(haze);
            self.env.set_fog_light_color(colour(low));
            self.env.set_fog_sky_affect(0.0);
            self.env.set_fog_sun_scatter(0.15);
            self.env.set_fog_aerial_perspective(0.6);
        }
    }
}
