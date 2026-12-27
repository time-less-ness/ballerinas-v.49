//! From the core to Godot: meshes and surfaces.

pub mod fade;
mod mesh;
mod paint;
pub mod rough;

pub use mesh::{custom_format, fill, Units};
pub use paint::{limbs, set_limbs, shader, Paint, Rigged};

use godot::builtin::Vector3;

pub fn v3(v: glam::Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}
