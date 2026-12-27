//! What a formula makes: a mesh with surfaces and bones.

use super::rig::Role;
use super::surface::Skin;
use glam::*;

/// 48 bytes
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    /// Metres, in the space of the object. x is forward, y is up, z is right.
    pub at: Vec3,
    pub normal: Vec3,
    pub uv: Vec2,
    /// The place on the part before it moved. Patterns use it, so they stay on a wing that beats.
    pub rest: Vec3,
    /// The surface of this point: a number in `Mesh::skins`
    pub skin: u16,
    /// The bone that moves this point: a number in `Mesh::joints`
    pub joint: u16,
}

/// A bone (see `rig`)
#[derive(Clone, Copy, Debug, Default)]
pub struct Joint {
    pub parent: u16,
    /// The point that it turns round
    pub at: Vec3,
    pub role: Role,
    /// -1 left, 1 right
    pub side: f32,
    /// How far it goes: see `Role`
    pub gain: f32,
    /// Radians that it is behind in the beat or the stride. For the body: 1 if it stands.
    pub late: f32,
    /// A wing of skin: metres to the tip. For the body: radians that it leans for a peck.
    pub soft: f32,
    /// The directions of the part: a wing beats round the x of this
    pub turn: Quat,
    /// Three more numbers for the bones of a walker (see `stride`)
    pub more: Vec3,
}

#[derive(Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub skins: Vec<Skin>,
    pub joints: Vec<Joint>,
}

impl Mesh {
    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }
}
