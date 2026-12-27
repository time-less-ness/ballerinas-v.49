//! A mesh of the core as a surface of Godot. All of one object is one surface: one draw call.

use ballerinas_core::form::mesh::Mesh;
use godot::classes::mesh::{ArrayCustomFormat, ArrayFormat, ArrayType, PrimitiveType};
use godot::classes::ArrayMesh;
use godot::obj::{EngineBitfield, EngineEnum};
use godot::prelude::*;

/// Metres for one unit of the scene. A mite and a mountain are both about one unit on the stage, because the
/// graphics card has 32-bit numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Units(pub f32);

/// Replaces what is in `to`. CUSTOM0 is the place at rest, and the numbers of the surface and
/// of the bone in one (see skin.gdshader).
pub fn fill(to: &mut Gd<ArrayMesh>, mesh: &Mesh, unit: Units) {
    to.clear_surfaces();
    if mesh.indices.is_empty() {
        return;
    }
    let k = 1.0 / unit.0;
    let v = &mesh.vertices;
    let at: Vec<Vector3> = v.iter().map(|v| super::v3(v.at * k)).collect();
    let normal: Vec<Vector3> = v.iter().map(|v| super::v3(v.normal)).collect();
    let uv: Vec<Vector2> = v.iter().map(|v| Vector2::new(v.uv.x, v.uv.y)).collect();
    let rest: Vec<f32> = v.iter().flat_map(|v| [v.rest.x * k, v.rest.y * k, v.rest.z * k, (v.skin as u32 + 1024 * v.joint as u32) as f32]).collect();
    // Godot sees the front of a triangle from the other side
    let index: Vec<i32> = mesh.indices.chunks_exact(3).flat_map(|t| [t[0] as i32, t[2] as i32, t[1] as i32]).collect();
    let mut a = VarArray::new();
    a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
    let mut set = |k: ArrayType, v: Variant| a.set(k.ord() as usize, &v);
    set(ArrayType::VERTEX, PackedVector3Array::from(at.as_slice()).to_variant());
    set(ArrayType::NORMAL, PackedVector3Array::from(normal.as_slice()).to_variant());
    set(ArrayType::TEX_UV, PackedVector2Array::from(uv.as_slice()).to_variant());
    set(ArrayType::CUSTOM0, PackedFloat32Array::from(rest.as_slice()).to_variant());
    set(ArrayType::INDEX, PackedInt32Array::from(index.as_slice()).to_variant());
    to.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a).flags(custom_format()).done();
}

/// Tells Godot that CUSTOM0 is 4 numbers for each point
pub fn custom_format() -> ArrayFormat {
    ArrayFormat::from_ord((ArrayCustomFormat::RGBA_FLOAT.ord() as u64) << ArrayFormat::CUSTOM0_SHIFT_BITS)
}

/// The part of `ArrayFormat` that Godot gives as a number: `ARRAY_FORMAT_CUSTOM0_SHIFT`
trait Shift {
    const CUSTOM0_SHIFT_BITS: u64 = 13;
}
impl Shift for ArrayFormat {}
