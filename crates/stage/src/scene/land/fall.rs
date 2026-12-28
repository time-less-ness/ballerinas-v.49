//! What falls and blows on a land: rain, snow, sand, whirls of dust, and the air between the eyes and the land
//! (brown air, a veil of far rain, hot air that shimmers). The globals of the sky come from sky.rs.
//!
//! The shaders move each drop from its lot, the way of the air (core weather/air.rs) and how far the drops fell. Those
//! two are sums over time; the drops have no other state. A whirl has its place from the seed of a square and the time.

use crate::render::shader;
use ballerinas_core::seed::*;
use ballerinas_core::weather::{usual, Sky};
use glam::{dvec2, DVec2, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, GeometryInstance3D, MeshInstance3D, Node3D, QuadMesh, RenderingServer, ShaderMaterial};
use godot::obj::EngineEnum;
use godot::prelude::*;

/// Drops in the box round the eyes, at most
const DROPS: usize = 16384;
/// Dust in one whirl
const PUFFS: usize = 900;
/// Whirls at one time, at most
const WHIRLS: usize = 3;
/// A whirl can come in each square of this side (metres), once in each life (seconds)
const WHIRL_SQUARE: f64 = 220.0;
const WHIRL_LIFE: f64 = 80.0;
/// The boxes of the drops, in metres; and how fast snow falls, metres each second
const RAIN_TALL: f64 = 10.0;
const SNOW_TALL: f64 = 12.0;
const SNOW_SPEED: f32 = 0.9;
/// The clock in the shaders (`land_wind.w`) goes round after so many seconds, so that a 32 bit number keeps it exact
pub const CLOCK: f64 = 3600.0;

/// One mesh of quads and its look
struct Layer {
    node: Gd<MeshInstance3D>,
    look: Gd<ShaderMaterial>,
}

pub struct Fall {
    rain: Layer,
    snow: Layer,
    sand: Layer,
    whirls: Vec<Layer>,
    air: Layer,
    seed: u64,
    /// Metres that rain and snow fell until now
    fallen: [f64; 2],
    last: Option<f64>,
}

fn layer(parent: &mut Gd<Node3D>, mesh: &Gd<ArrayMesh>, look: Gd<ShaderMaterial>, priority: i32) -> Layer {
    let mut look = look;
    look.set_render_priority(priority);
    let mut node = MeshInstance3D::new_alloc();
    node.set_mesh(mesh);
    node.set_material_override(&look);
    node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
    // the shader puts the quads round the eyes: never out of the view
    node.upcast_mut::<GeometryInstance3D>().set_custom_aabb(Aabb::new(Vector3::splat(-1e6), Vector3::splat(2e6)));
    node.set_visible(false);
    parent.add_child(&node);
    Layer { node, look }
}

/// `n` quads; the shader knows each from VERTEX_ID
fn quads(n: usize) -> Gd<ArrayMesh> {
    let at: Vec<Vector3> = (0..n * 4).map(|k| Vector3::new((k & 1) as f32, ((k >> 1) & 1) as f32, 0.0)).collect();
    let index: Vec<i32> = (0..n as i32).flat_map(|q| [0, 1, 2, 1, 3, 2].map(|i| q * 4 + i)).collect();
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(at.as_slice()).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(index.as_slice()).to_variant());
    let mut mesh = ArrayMesh::new_gd();
    mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
    mesh
}

fn v3(v: Vec3) -> Variant {
    Vector3::new(v.x, v.y, v.z).to_variant()
}

impl Fall {
    /// `soil`: the colour of the ground, for the colour of the dust
    pub fn new(parent: &mut Gd<Node3D>, seed: u64, soil: Vec3) -> Result<Self, String> {
        let mut root = Node3D::new_alloc();
        parent.add_child(&root);
        let fall = shader("land_fall")?;
        let (many, few) = (quads(DROPS), quads(PUFFS));
        let dust = soil.lerp(Vec3::new(0.66, 0.47, 0.29), 0.75);
        let look = |mode: i32, n: u64| {
            let mut m = ShaderMaterial::new_gd();
            m.set_shader(&fall);
            m.set_shader_parameter("mode", &mode.to_variant());
            m.set_shader_parameter("lot", &((seed ^ n) as u32 as i64).to_variant());
            m
        };
        let mut rain = layer(&mut root, &many, look(0, 1), 2);
        rain.look.set_shader_parameter("colour", &v3(Vec3::new(0.72, 0.76, 0.82)));
        rain.look.set_shader_parameter("reach", &12f32.to_variant());
        rain.look.set_shader_parameter("tall", &(RAIN_TALL as f32).to_variant());
        let mut snow = layer(&mut root, &many, look(1, 2), 2);
        snow.look.set_shader_parameter("colour", &v3(Vec3::new(0.95, 0.96, 1.0)));
        snow.look.set_shader_parameter("speed", &SNOW_SPEED.to_variant());
        snow.look.set_shader_parameter("thick", &0.022f32.to_variant());
        snow.look.set_shader_parameter("streak", &0.02f32.to_variant());
        snow.look.set_shader_parameter("reach", &14f32.to_variant());
        snow.look.set_shader_parameter("tall", &(SNOW_TALL as f32).to_variant());
        snow.look.set_shader_parameter("strong", &0.9f32.to_variant());
        let mut sand = layer(&mut root, &many, look(2, 3), 1);
        sand.look.set_shader_parameter("colour", &v3(dust * 1.15));
        sand.look.set_shader_parameter("thick", &0.004f32.to_variant());
        sand.look.set_shader_parameter("reach", &24f32.to_variant());
        let mut whirls = vec![];
        for _ in 0..WHIRLS {
            // each has its own look, with its place. No instance uniforms: Godot can give one node its place in
            // their buffer two times, and then says so with an error.
            let mut w = layer(&mut root, &few, look(3, 4), 1);
            w.look.set_shader_parameter("colour", &v3(dust));
            w.look.set_shader_parameter("amount", &1f32.to_variant());
            w.look.set_shader_parameter("strong", &0.3f32.to_variant());
            whirls.push(w);
        }
        let mut air = ShaderMaterial::new_gd();
        air.set_shader(&shader("land_air")?);
        air.set_shader_parameter("dust_colour", &v3(dust));
        let mut screen = QuadMesh::new_gd();
        screen.set_size(Vector2::ONE);
        let mut mesh = ArrayMesh::new_gd();
        mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &screen.get_mesh_arrays());
        let air = layer(&mut root, &mesh, air, -2);
        Ok(Fall { rain, snow, sand, whirls, air, seed, fallen: [0.0; 2], last: None })
    }

    /// `at`: the eyes on the land; `ground` gives the height of the ground
    pub fn update(&mut self, sky: &Sky, time: f64, at: DVec2, anchor: DVec2, ground: impl Fn(DVec2) -> f32) {
        let r = sky.rain;
        // a sum, not speed × time: the speed changes with the rain
        let quick = 2.0 + 7.5 * r.powf(1.5);
        let dt = self.last.map_or(time, |l| (time - l).clamp(0.0, 1.0));
        self.last = Some(time);
        for (f, (speed, tall)) in self.fallen.iter_mut().zip([(quick, RAIN_TALL), (SNOW_SPEED, SNOW_TALL)]) {
            *f = (*f + speed as f64 * dt).rem_euclid(100.0 * tall);
        }
        let [rain_fell, snow_fell] = self.fallen.map(|f| (f as f32).to_variant());
        show(&mut self.rain, r > 0.01, |m| {
            // drizzle: many fine slow drops; a storm: long heavy streaks
            m.set_shader_parameter("amount", &(0.4 + 0.6 * r).to_variant());
            m.set_shader_parameter("speed", &quick.to_variant());
            m.set_shader_parameter("fallen", &rain_fell);
            m.set_shader_parameter("thick", &(0.0016 + 0.002 * r).to_variant());
            m.set_shader_parameter("strong", &(0.5 - 0.25 * r).to_variant());
            m.set_shader_parameter("streak", &(0.12 - 0.06 * r).to_variant());
        });
        let s = sky.snow;
        show(&mut self.snow, s > 0.01, |m| {
            m.set_shader_parameter("amount", &(0.2 + 0.8 * s).to_variant());
            m.set_shader_parameter("fallen", &snow_fell);
        });
        let d = sky.dust;
        let floor = ground(at);
        show(&mut self.sand, d > 0.05, |m| {
            m.set_shader_parameter("amount", &d.to_variant());
            m.set_shader_parameter("strong", &(0.35 * d).to_variant());
            m.set_shader_parameter("ground", &floor.to_variant());
        });
        let found = whirls(self.seed, sky, time, at);
        for (k, w) in self.whirls.iter_mut().enumerate() {
            let one = found.get(k);
            w.node.set_visible(one.is_some());
            if let Some(&(p, there)) = one {
                let q = (p - anchor).as_vec2();
                w.look.set_shader_parameter("whirl", &Vector4::new(q.x, ground(p) - 0.3, q.y, there).to_variant());
            }
        }
        let air = sky.dust > 0.01 || sky.heat > 0.01 || sky.rain > 0.01;
        self.air.node.set_visible(air);
    }
}

fn show(l: &mut Layer, on: bool, set: impl FnOnce(&mut Gd<ShaderMaterial>)) {
    l.node.set_visible(on);
    if on {
        set(&mut l.look);
    }
}

/// The whirls of dust near the eyes: place, and how much it is there (0 to 1). Hot or dusty land only.
fn whirls(seed: u64, sky: &Sky, time: f64, at: DVec2) -> Vec<(DVec2, f32)> {
    let chance = (sky.heat * 0.5 + sky.dust * 0.6 - 0.1).clamp(0.0, 0.8) as f64;
    if chance <= 0.0 {
        return vec![];
    }
    let here = (at / WHIRL_SQUARE).floor();
    // at one speed: a whirl that is old must not jump when the wind changes
    let way = usual(seed) * 0.6 * 4.0;
    let mut out = vec![];
    for x in -2..=2 {
        for z in -2..=2 {
            let c = here + dvec2(x as f64, z as f64);
            let first = seed_of(seed, c, 0);
            // each square has its own times
            let t = time / WHIRL_LIFE + u01(first);
            let life = t.floor();
            let s = seed_of(seed, c, life as i64 + 1);
            if u01(s) > chance {
                continue;
            }
            let age = t - life;
            let start = (c + dvec2(u01(mix(s)), u01(mix(mix(s))))) * WHIRL_SQUARE;
            let p = start + way * age * WHIRL_LIFE;
            let there = (age * std::f64::consts::PI).sin().powf(0.5) as f32;
            out.push((p.distance(at), (p, there)));
        }
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out.into_iter().filter(|w| w.0 < 600.0).take(WHIRLS).map(|w| w.1).collect()
}

fn seed_of(seed: u64, c: DVec2, n: i64) -> u64 {
    ballerinas_core::seed::seed(&[seed, 0x7768_6972, c.x as i64 as u64, c.y as i64 as u64, n as u64])
}

impl Drop for Fall {
    /// The stage has no weather
    fn drop(&mut self) {
        let mut rs = RenderingServer::singleton();
        for name in ["land_weather", "land_fall"] {
            rs.global_shader_parameter_set(name, &Vector4::ZERO.to_variant());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ballerinas_core::weather::{preset, Kind};

    #[test]
    fn whirls_are_the_same_each_time_and_only_on_hot_land() {
        let at = dvec2(5000.0, 7000.0);
        let hot = preset(Kind::Heat);
        assert_eq!(whirls(3, &hot, 100.0, at), whirls(3, &hot, 100.0, at));
        assert!(whirls(3, &preset(Kind::Snow), 100.0, at).is_empty());
        let seen = (0..40).map(|k| whirls(3, &hot, k as f64 * 37.0, at).len()).sum::<usize>();
        assert!(seen > 0, "a hot land has whirls");
    }
}
