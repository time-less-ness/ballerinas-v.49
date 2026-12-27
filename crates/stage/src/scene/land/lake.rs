//! The water of the lakes (core lakes.rs): a flat disc at the level of each lake. The ground over the level hides
//! its edge, so the shore is where the ground goes under the water. Reeds grow at the shore (plants.rs).

use crate::render::shader;
use ballerinas_core::atlas::{Atlas, Thing};
use ballerinas_core::biome::Biome;
use ballerinas_core::form::tools::{oklch, ss};
use ballerinas_core::form::Make;
use ballerinas_core::lakes::{Lake, DISC};
use ballerinas_core::place::Place;
use ballerinas_core::seed::*;
use glam::{DVec2, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, MeshInstance3D, Node3D, ShaderMaterial};
use godot::obj::EngineEnum;
use godot::prelude::*;

/// How many lakes a land has, 0 to 1: wet green low land has the most, a desert or ice has none
pub fn amount(b: &Biome) -> f32 {
    ss(0.45, 0.8, b.wet) * (1.0 - b.ice) * (1.0 - b.desert()) * (1.0 - 0.7 * b.high.max(b.rock))
}

/// Reeds for the shore: a kind whose recipe is a reed or a papyrus, the same for one land each time
pub fn reeds<'a>(atlas: &'a Atlas, place: &Place) -> Vec<Thing<'a>> {
    let mut all: Vec<(u64, usize)> = atlas.library.items.iter().enumerate()
        .filter(|(_, e)| matches!(e.recipe().make, Make::Grass(_)) && ["reed", "papyrus"].contains(&e.recipe().name))
        .map(|(k, e)| (seed(&[place.land, e.plan.item]), k))
        .collect();
    all.sort_unstable();
    all.into_iter().map(|(_, k)| atlas.thing(k, place, 1)).filter(|t| (0.3..2.0).contains(&t.reach())).take(1).collect()
}

pub struct Lakes {
    nodes: Vec<(Gd<MeshInstance3D>, DVec2, f32)>,
    look: Gd<ShaderMaterial>,
}

fn v(c: Vec3) -> Variant {
    Vector3::new(c.x, c.y, c.z).to_variant()
}

impl Lakes {
    pub fn new(parent: &mut Gd<Node3D>, lakes: &[Lake], b: &Biome) -> Result<Self, String> {
        let mut look = ShaderMaterial::new_gd();
        look.set_shader(&shader("land_water")?);
        // fresh water: darker and greener than the sea, brown in a swamp
        let deep = (b.water * 0.5).lerp(oklch(0.25, 0.04, 0.42), 0.5).lerp(oklch(0.24, 0.04, 0.2), 0.4 * ss(0.8, 1.0, b.wet));
        look.set_shader_parameter("deep", &v(deep));
        look.set_shader_parameter("shallow", &v(deep * 1.8 + Vec3::new(0.02, 0.04, 0.02)));
        look.set_shader_parameter("calm", &1.0f32.to_variant());
        let mesh = disc(&look);
        let nodes = lakes.iter().map(|l| {
            let mut node = MeshInstance3D::new_alloc();
            node.set_mesh(&mesh);
            node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
            node.set_scale(Vector3::new(DISC * l.r, 1.0, DISC * l.r));
            parent.add_child(&node);
            (node, l.centre, l.level)
        }).collect();
        Ok(Lakes { nodes, look })
    }
    /// The shores for the ground shader (ground.gdshader `lakes`), in the frame of the scene
    pub fn shores(&self, ground: &mut Gd<ShaderMaterial>, anchor: DVec2) {
        let all: Vec<Vector4> = self.nodes.iter().take(16).map(|(n, c, level)| { let q = (*c - anchor).as_vec2(); Vector4::new(q.x, q.y, n.get_scale().x, *level) }).collect();
        let mut list = all.clone();
        list.resize(16, Vector4::ZERO);
        ground.set_shader_parameter("lakes", &PackedVector4Array::from(list.as_slice()).to_variant());
        ground.set_shader_parameter("lake_count", &(all.len() as i32).to_variant());
    }
    pub fn update(&mut self, anchor: DVec2, time: f64) {
        for (node, centre, level) in &mut self.nodes {
            let q = (*centre - anchor).as_vec2();
            node.set_position(Vector3::new(q.x, *level, q.y));
        }
        let part = |v: f64| v.rem_euclid(4096.0) as f32;
        self.look.set_shader_parameter("origin", &Vector2::new(part(anchor.x), part(anchor.y)).to_variant());
        self.look.set_shader_parameter("time", &((time % 4096.0) as f32).to_variant());
    }
}

/// A flat disc of radius 1, y = 0
fn disc(look: &Gd<ShaderMaterial>) -> Gd<ArrayMesh> {
    const RINGS: i32 = 24;
    const ROUND: i32 = 96;
    let mut at = vec![Vector3::ZERO];
    for ring in 1..=RINGS {
        let r = ring as f32 / RINGS as f32;
        for k in 0..ROUND {
            let (s, c) = (k as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
            at.push(Vector3::new(c * r, 0.0, s * r));
        }
    }
    let mut index: Vec<i32> = vec![];
    for k in 0..ROUND {
        index.extend([0, 1 + (k + 1) % ROUND, 1 + k]);
    }
    for ring in 0..RINGS - 1 {
        let (a, b) = (1 + ring * ROUND, 1 + (ring + 1) * ROUND);
        for k in 0..ROUND {
            let k1 = (k + 1) % ROUND;
            index.extend([a + k, a + k1, b + k, a + k1, b + k1, b + k]);
        }
    }
    let normal = vec![Vector3::UP; at.len()];
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(at.as_slice()).to_variant());
    a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(normal.as_slice()).to_variant());
    a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(index.as_slice()).to_variant());
    let mut mesh = ArrayMesh::new_gd();
    mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
    mesh.surface_set_material(0, look);
    mesh
}
