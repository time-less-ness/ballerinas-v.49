//! The sea of a land: one surface at the height of the sea, round the eyes (land_water.gdshader). The ground
//! goes under it where the planet has its sea, so the coast is where space shows it.

use crate::render::shader;
use ballerinas_core::biome::Biome;
use ballerinas_core::form::tools::oklch;
use glam::{DVec2, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, MeshInstance3D, Node3D, ShaderMaterial};
use godot::obj::EngineEnum;
use godot::prelude::*;

/// Rings and points on a ring. The rings are near together at the eyes and far apart at the horizon.
const RINGS: usize = 110;
const ROUND: usize = 96;
/// Metres: the first ring, and how much larger each next one is
const FIRST: f32 = 0.6;
const GROW: f32 = 1.105;

pub struct Water {
    node: Gd<MeshInstance3D>,
    look: Gd<ShaderMaterial>,
}

fn v(c: Vec3) -> Variant {
    Vector3::new(c.x, c.y, c.z).to_variant()
}

impl Water {
    pub fn new(parent: &mut Gd<Node3D>, b: &Biome) -> Result<Self, String> {
        let mut look = ShaderMaterial::new_gd();
        look.set_shader(&shader("land_water")?);
        // as space shows the sea: dark far from the coast, light over sand
        look.set_shader_parameter("deep", &v(b.water * 0.8));
        look.set_shader_parameter("shallow", &v((b.water * 1.9 + Vec3::new(0.0, 0.03, 0.03)).lerp(oklch(0.62, 0.08, 0.53), 0.35)));
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&disc(&look));
        node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
        parent.add_child(&node);
        Ok(Water { node, look })
    }
    /// The disc goes with the eyes; the waves stay at their place on the land
    pub fn update(&mut self, at: DVec2, anchor: DVec2, time: f64) {
        let q = (at - anchor).as_vec2();
        self.node.set_position(Vector3::new(q.x, 0.0, q.y));
        let part = |v: f64| v.rem_euclid(4096.0) as f32;
        self.look.set_shader_parameter("origin", &Vector2::new(part(anchor.x), part(anchor.y)).to_variant());
        self.look.set_shader_parameter("time", &((time % 4096.0) as f32).to_variant());
    }
}

/// A flat disc of rings round the middle, y = 0
fn disc(look: &Gd<ShaderMaterial>) -> Gd<ArrayMesh> {
    let mut at = vec![Vector3::ZERO];
    let mut r = FIRST;
    for _ in 0..RINGS {
        for k in 0..ROUND {
            let (s, c) = (k as f32 / ROUND as f32 * std::f32::consts::TAU).sin_cos();
            at.push(Vector3::new(c * r, 0.0, s * r));
        }
        r *= GROW;
    }
    let mut index: Vec<i32> = vec![];
    let n = ROUND as i32;
    for k in 0..n {
        index.extend([0, 1 + (k + 1) % n, 1 + k]);
    }
    for ring in 0..RINGS as i32 - 1 {
        let (a, b) = (1 + ring * n, 1 + (ring + 1) * n);
        for k in 0..n {
            let k1 = (k + 1) % n;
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
