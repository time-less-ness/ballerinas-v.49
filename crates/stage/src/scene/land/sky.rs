//! The sky of a land at each moment (crates/core/src/weather.rs): the sun and the moon, the colours of the air,
//! clouds that move with the wind, fog, lightning. It also sets the shader globals of LANDLIFE.md.

use crate::render::{shader, v3};
use crate::scene::light::{colour, sky_hue, Hour, Light};
use ballerinas_core::biome::Biome;
use ballerinas_core::form::tools::{lerp, oklch};
use ballerinas_core::form::World;
use ballerinas_core::weather::{self, Kind, Sky, DAY};
use glam::{vec3, DVec2, Vec3};
use godot::classes::environment::FogMode;
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::light_3d::Param;
use godot::classes::{BoxMesh, MeshInstance3D, Node3D, RenderingServer, ShaderMaterial};
use godot::prelude::*;

/// The clouds go so far round the eyes, in metres (at least)
const REACH: f32 = 80_000.0;
/// The box of the clouds: its faces must be nearer than the far end of the camera (30 km at least). The rays go on
/// past the box to `REACH`.
const BOX: f32 = 25_000.0;

pub struct Weather {
    /// The land under the sky: the biome work sets it
    pub biome: Biome,
    /// One kind all the time (to look at it): --weather
    pub force: Option<Kind>,
    land: u64,
    /// The way of the wind and its gusts
    air: weather::Air,
    /// Height of the ground at the start: the clouds are over it
    floor: f32,
    hue: f32,
    sky: Gd<ShaderMaterial>,
    clouds: Gd<ShaderMaterial>,
    cloud_box: Gd<MeshInstance3D>,
    mesh: Gd<BoxMesh>,
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn material(name: &str) -> Gd<ShaderMaterial> {
    let mut m = ShaderMaterial::new_gd();
    match shader(name) {
        Ok(s) => m.set_shader(&s),
        Err(e) => godot_error!("{e}"),
    }
    m
}

impl Weather {
    pub fn new(parent: &mut Gd<Node3D>, land: u64, world: &World, floor: f32) -> Self {
        let clouds = material("land_clouds");
        let mut mesh = BoxMesh::new_gd();
        mesh.set_material(&clouds);
        let mut cloud_box = MeshInstance3D::new_alloc();
        cloud_box.set_mesh(&mesh);
        cloud_box.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        // it is always round the eyes; Godot must not cut it away
        cloud_box.set_extra_cull_margin(16384.0);
        parent.add_child(&cloud_box);
        Weather { biome: Biome::MILD, force: None, land, air: weather::Air::new(land), floor, hue: sky_hue(world), sky: material("land_sky"), clouds, cloud_box, mesh }
    }

    /// The clock goes to this hour; then the day goes on
    pub fn jump(&mut self, hour: Hour, clock: f64) {
        let sun = |h: f32| weather::sun(self.land, &self.biome, h).y;
        let steps = (0..500).map(|k| k as f32 / 500.0);
        let h = match hour {
            Hour::Noon => 0.5,
            Hour::Night => 0.0,
            // the sun at 22 degrees, and at 6 degrees before it sets
            Hour::Morning => steps.clone().find(|&h| sun(h) > 0.37).unwrap_or(0.32),
            Hour::Evening => steps.clone().find(|&h| h > 0.5 && sun(h) < 0.1).unwrap_or(0.74),
        };
        self.set(h, clock);
    }
    /// The same, to a part of the day
    pub fn set(&mut self, day: f32, clock: f64) {
        self.biome.hour = (day as f64 - clock / DAY).rem_euclid(1.0) as f32;
    }
    /// The part of the day now
    pub fn day(&self, clock: f64) -> f32 {
        weather::hour(&self.biome, clock)
    }

    pub fn now(&self, time: f64) -> Sky {
        weather::sky_as(self.land, &self.biome, time, self.force)
    }

    /// Each frame: `eye` is the place of the eyes in the scene, `anchor` the place of the scene on the land
    pub fn update(&mut self, light: &mut Light, time: f64, eye: Vec3, anchor: DVec2) -> Sky {
        let s = self.now(time);
        let flash = weather::flash(self.land, time, s.lightning);
        let hour = weather::hour(&self.biome, time);
        let moon = weather::sun(self.land, &self.biome, hour + 0.47);
        let hue = self.hue;
        let e = s.sun.y;
        let low = smooth(0.5, 0.0, e) * smooth(-0.2, -0.02, e);
        let night = smooth(-0.03, -0.2, e);
        let day = s.day;

        // the colours of a clear sky
        let pick = |d: Vec3, set: Vec3, n: Vec3| d.lerp(set, low).lerp(n, 1.0 - day);
        let zenith = pick(oklch(0.54, 0.12, hue), oklch(0.42, 0.10, hue + 0.04), oklch(0.15, 0.05, 0.72));
        let horizon = pick(oklch(0.87, 0.035, hue), oklch(0.74, 0.14, 0.13), oklch(0.23, 0.045, 0.70));
        let (clear_zenith, clear_horizon) = (zenith, horizon);
        // then the clouds, the dust, the hot air and the fog change them
        let bright = lerp(0.22, 1.0, day) * lerp(1.0, 0.55, low * 0.5);
        let grey = smooth(0.4, 0.8, s.cover).max(s.dark * 0.8);
        let (mut zenith, mut horizon) = (
            zenith.lerp(oklch(lerp(0.62, 0.3, s.dark) * bright, 0.012, hue), grey),
            horizon.lerp(oklch(lerp(0.68, 0.36, s.dark) * bright, 0.012, hue), grey),
        );
        let sand = oklch(0.66 * bright, 0.09, 0.19);
        zenith = zenith.lerp(sand * 0.8, s.dust * 0.75);
        horizon = horizon.lerp(sand, s.dust * 0.9);
        horizon = horizon.lerp(oklch(0.93, 0.02, 0.2), s.heat * 0.6);
        zenith = zenith.lerp(horizon, s.heat * 0.35);
        let mist = oklch(lerp(0.88, 0.75, s.dark) * bright, 0.01, hue);
        horizon = horizon.lerp(mist, s.fog * 0.8);
        zenith = zenith.lerp(mist, s.fog * 0.5);

        // the sun and the moon
        let warm = smooth(0.45, 0.0, e);
        let sun_colour = vec3(1.0, lerp(0.96, 0.6, warm), lerp(0.9, 0.32, warm));
        let block = (smooth(0.55, 0.97, s.cover) * 0.88 + s.dark * 0.08 + s.fog * 0.45 + s.dust * 0.5).min(0.95);
        let sun_up = smooth(-0.04, 0.12, e);
        let moon_up = smooth(0.0, 0.15, moon.y) * night;
        let clear = (1.0 - grey * 0.97 - s.fog * 0.7 - s.dust * 0.6).clamp(0.0, 1.0);
        let glow = (oklch(0.72, 0.16, 0.12) * low + vec3(1.0, 0.95, 0.85) * 0.35 * (1.0 - low)) * sun_up.max(low) * (0.2 + 0.8 * clear);

        // the sky
        let mut sky = self.sky.clone();
        let set = |m: &mut Gd<ShaderMaterial>, k: &str, v: Variant| m.set_shader_parameter(k, &v);
        let cloud_light = (sun_colour * 1.6 * sun_up + vec3(0.5, 0.6, 0.9) * 0.06 * moon_up) * lerp(1.0, 0.75, low);
        let sky_light = (clear_zenith * 0.5 + clear_horizon * 0.5) * lerp(1.0, 0.7, s.dark);
        let far_cloud = (sky_light * 0.9 + cloud_light * 0.45 * (1.0 - s.dark)) * lerp(1.0, 0.4, s.dark);
        set(&mut sky, "zenith", v3(zenith).to_variant());
        set(&mut sky, "horizon", v3(horizon).to_variant());
        set(&mut sky, "below", v3(horizon * 0.55).to_variant());
        set(&mut sky, "sun_dir", v3(s.sun).to_variant());
        set(&mut sky, "glow", v3(glow).to_variant());
        set(&mut sky, "disc", v3(sun_colour * 40.0).to_variant());
        set(&mut sky, "moon_dir", v3(moon).to_variant());
        set(&mut sky, "night", night.to_variant());
        set(&mut sky, "clear", clear.to_variant());
        set(&mut sky, "wisps", ((1.0 - smooth(0.2, 0.7, s.cover)) * 0.5 * (1.0 - s.heat * 0.7) * (1.0 - s.dust) * lerp(0.35, 1.0, day) + 0.15 * low).to_variant());
        set(&mut sky, "wisp_light", v3(cloud_light * 0.8 + sky_light * 0.6 + glow * 0.5).to_variant());
        set(&mut sky, "far_cloud", v3(far_cloud.lerp(horizon, 0.35 * (1.0 - grey))).to_variant());
        set(&mut sky, "flash", (flash * 0.8).to_variant());
        set(&mut sky, "wisp_at", Vector2::new(time as f32 * 9.0, time as f32 * 3.0).to_variant());
        // the stars turn round the pole, once a day
        let lat = (self.biome.at.z.clamp(-1.0, 1.0).asin() * 0.6) as f32;
        let pole = Vector3::new(0.0, lat.sin(), -lat.cos());
        set(&mut sky, "stars_turn", Basis::from_axis_angle(pole, hour * std::f32::consts::TAU).to_variant());

        // the air near the ground: fog, dust, rain and hot air
        let density = 0.00016 + s.fog * 0.0045 + s.dust * 0.0015 + s.rain * 0.0012 + s.snow * 0.0018 + s.heat * 0.00025;
        let air = horizon.lerp(sand, s.dust * 0.5);

        // the clouds
        let sheet = smooth(0.8, 0.97, s.cover);
        let thick = 400.0 + 1600.0 * s.cover + 6500.0 * smooth(0.75, 1.0, s.dark) * (1.0 - sheet);
        let base = self.floor + s.base;
        let wide = REACH.max((eye.y - self.floor) * 8.0);
        let side = BOX.max((eye.y - self.floor) * 8.0);
        self.mesh.set_size(Vector3::new(2.0 * side, thick, 2.0 * side));
        self.cloud_box.set_position(Vector3::new(eye.x, base + thick * 0.5, eye.z));
        let mut c = self.clouds.clone();
        set(&mut c, "top", (base + thick).to_variant());
        set(&mut c, "dark", s.dark.to_variant());
        set(&mut c, "sheet", sheet.to_variant());
        set(&mut c, "sun_dir", v3(if sun_up > 0.0 { s.sun } else { moon }).to_variant());
        set(&mut c, "sun_light", v3(cloud_light).to_variant());
        set(&mut c, "sky_light", v3(sky_light * lerp(0.75, 1.0, day)).to_variant());
        set(&mut c, "ground_light", v3(horizon * 0.5).to_variant());
        set(&mut c, "haze", v3(air).to_variant());
        set(&mut c, "haze_far", (2.5 / density).min(40_000.0).to_variant());
        set(&mut c, "far", wide.to_variant());
        set(&mut c, "flash", (flash * 1.5).to_variant());

        // the light
        let (sun, env) = light.land(&self.sky);
        let moon_light = moon_up * 0.3 * (1.0 - block);
        let (to, energy, tint) = if e > -0.04 { (s.sun, 2.3 * sun_up * (1.0 - block), sun_colour) } else { (moon, moon_light, vec3(0.6, 0.7, 1.0)) };
        // the light shines along its -z
        let side = (if to.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y }).cross(to).normalize();
        sun.set_basis(Basis::from_cols(v3(side), v3(to.cross(side)), v3(to)));
        sun.set_param(Param::ENERGY, energy);
        sun.set_param(Param::SHADOW_OPACITY, 1.0 - block * 0.85);
        sun.set_color(colour(tint));
        let ambient = (zenith * 0.45 + horizon * 0.55).max(oklch(0.33, 0.05, 0.72) * night);
        env.set_ambient_light_color(colour(ambient));
        env.set_ambient_light_energy(1.0 + 0.7 * block + 6.0 * flash);
        env.set_tonemap_exposure(lerp(2.3, 1.0, day) + 0.25 * block * day);
        env.set_fog_enabled(true);
        env.set_fog_mode(FogMode::EXPONENTIAL);
        env.set_fog_density(density);
        env.set_fog_light_color(colour(air));
        env.set_fog_light_energy(1.0);
        env.set_fog_sun_scatter(0.12 + 0.3 * s.fog);
        env.set_fog_aerial_perspective(0.35);
        env.set_fog_sky_affect((s.fog * 0.75 + s.dust * 0.7 + s.rain * 0.25).min(0.9));
        // fog lies in the valleys
        env.set_fog_height(self.floor + 30.0);
        env.set_fog_height_density(s.fog * 0.02);

        // what the other shaders read (LANDLIFE.md)
        let mut rs = RenderingServer::singleton();
        let drift = anchor - weather::drift(self.land, time).as_dvec2();
        let clock = time.rem_euclid(super::fall::CLOCK) as f32;
        rs.global_shader_parameter_set("land_wind", &Vector4::new(s.wind.x, s.wind.y, s.gust, clock).to_variant());
        self.air.step(s.wind, time);
        let (gone, corner) = (self.air.gone, anchor.rem_euclid(DVec2::splat(weather::ROUND)));
        let (bows, way) = (self.air.bows(anchor), self.air.way);
        rs.global_shader_parameter_set("land_roll", &Vector4::from_array(self.air.phases(anchor)).to_variant());
        rs.global_shader_parameter_set("land_way", &Vector4::new(way.x as f32, way.y as f32, bows[0], bows[1]).to_variant());
        rs.global_shader_parameter_set("land_gone", &Vector4::new(gone.x as f32, gone.y as f32, corner.x as f32, corner.y as f32).to_variant());
        rs.global_shader_parameter_set("land_fall", &Vector4::new(s.rain, s.snow, s.heat, s.lightning).to_variant());
        rs.global_shader_parameter_set("land_weather", &Vector4::new(s.wet, s.snow_cover, s.dust, s.fog).to_variant());
        rs.global_shader_parameter_set("land_sun", &Vector4::new(s.sun.x, s.sun.y, s.sun.z, day).to_variant());
        // y is the height: `drift` is x and z of the land
        rs.global_shader_parameter_set("land_cloud", &Vector4::new(drift.x as f32, base, drift.y as f32, s.cover).to_variant());
        s
    }
}
