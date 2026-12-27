//! The colours of the ground from the biome: grass and soil from the colours of the planet (`low` where it is
//! wet, `middle` where it is dry), rock from its high ground, sand at the sea and in deserts, snow where it is cold.
//! ground.gdshader mixes them in patches.

use ballerinas_core::biome::Biome;
use ballerinas_core::form::surface::Skin;
use ballerinas_core::form::tools::{oklch, ss};
use glam::Vec3;
use godot::classes::ShaderMaterial;
use godot::prelude::*;

pub struct Colours {
    lush: Vec3,
    dry: Vec3,
    dirt: Vec3,
    sand: Vec3,
    rock: Vec3,
    biome: Biome,
    /// How much soil the land has (`soil` of TERRAIN): little soil, more bare earth and stones
    bare: f32,
}

fn v(c: Vec3) -> Variant {
    Vector3::new(c.x, c.y, c.z).to_variant()
}

impl Colours {
    pub fn new(cover: &Skin, b: &Biome, soil: f32) -> Self {
        // a little less colour than from space, where the air and the distance mix all
        let calm = |c: Vec3, k: f32| c.lerp(Vec3::splat(c.dot(Vec3::new(0.3, 0.55, 0.15))), k);
        let lush = calm(b.low.lerp(b.middle, 0.2), 0.25) * 0.9;
        let dry = calm(b.middle.lerp(oklch(0.62, 0.07, 0.24), 0.35), 0.15) * 0.85;
        let rock = cover.mark.lerp(b.top, 0.55);
        let dirt = oklch(0.40, 0.045, 0.17).lerp(rock * 0.6, 0.25);
        let sand = oklch(0.74, 0.05, 0.22).lerp(b.middle.lerp(b.top, 0.5) * 1.5, 0.25 * b.desert());
        Colours { lush, dry, dirt, sand, rock, biome: *b, bare: ss(0.5, 0.0, soil) }
    }
    /// Grass where it is wet and where it is dry
    pub fn lush(&self) -> Vec3 {
        self.lush
    }
    pub fn dry(&self) -> Vec3 {
        self.dry
    }
    /// The grass colour that most of the land has
    fn grass(&self) -> Vec3 {
        self.lush.lerp(self.dry, ss(0.85, 0.25, self.biome.wet))
    }
    /// At the foot of a plant: soil with some bare earth, as in ground.gdshader
    pub fn foot(&self) -> Vector3 {
        let c = self.grass().lerp(self.dirt, 0.25).lerp(self.sand, 0.6 * self.biome.desert());
        Vector3::new(c.x, c.y, c.z)
    }
    pub fn set(&self, look: &mut Gd<ShaderMaterial>, sea: Option<f32>) {
        let b = &self.biome;
        for (k, c) in [("soil", self.grass()), ("rock", self.rock), ("lush", self.lush), ("dry_grass", self.dry), ("dirt", self.dirt), ("sand_colour", self.sand)] {
            look.set_shader_parameter(k, &v(c));
        }
        for (k, x) in [("wetness", b.wet), ("desert", b.desert()), ("snow_part", b.ice), ("cold", ss(0.45, 0.1, b.warm)), ("bare", self.bare), ("sea_level", sea.unwrap_or(-1e9))] {
            look.set_shader_parameter(k, &x.to_variant());
        }
    }
}
