//! Surfaces for the graphics card. The surfaces of one object are the rows of a small table (a texture), and one
//! shader reads them. The shader is the function `Skin::look` of the core.

use super::Units;
use ballerinas_core::form::mesh::{Joint, Mesh};
use ballerinas_core::form::rig::{Limbs, Role};
use ballerinas_core::form::surface::*;
use godot::classes::image::Format;
use godot::classes::{Image, ImageTexture, ResourceLoader, Shader, ShaderMaterial};
use godot::prelude::*;

/// Numbers in one row: 12 texels of 4
const ROW: usize = 48;
const BONE: usize = 16;

pub struct Paint {
    skin: Gd<Shader>,
}

impl Paint {
    pub fn load() -> Result<Self, String> {
        Ok(Paint { skin: shader("skin")? })
    }
    /// The material for all surfaces of one object
    pub fn material(&self, mesh: &Mesh, unit: Units) -> Gd<ShaderMaterial> {
        let mut m = ShaderMaterial::new_gd();
        m.set_shader(&self.skin);
        let skins: Vec<f32> = mesh.skins.iter().flat_map(|s| row(s, unit.0)).collect();
        m.set_shader_parameter("skins", &table(&skins, ROW).to_variant());
        m
    }
    /// The same for a thing with bones that move
    pub fn rigged(&self, mesh: &Mesh, unit: Units, how: Rigged) -> Gd<ShaderMaterial> {
        let mut m = self.material(mesh, unit);
        let joints: Vec<f32> = mesh.joints.iter().flat_map(|j| bone(j, unit.0)).collect();
        m.set_shader_parameter("joints", &table(&joints, BONE).to_variant());
        m.set_shader_parameter("rigged", &(how as i32).to_variant());
        m
    }
}

/// Where the shader finds the pose
#[derive(Clone, Copy)]
pub enum Rigged {
    /// In its uniforms: `set_limbs`
    One = 1,
    /// In the data of each instance of a MultiMesh
    Each = 2,
}

/// The pose as the shader wants it: phase, power, raise, fold, and look, down, brake, there
pub fn limbs(l: &Limbs) -> [[f32; 4]; 2] {
    [[l.phase, l.power, l.raise, l.fold], [l.look, l.down, l.brake, l.there]]
}
pub fn set_limbs(m: &mut Gd<ShaderMaterial>, l: &Limbs) {
    for (name, v) in ["limbs_a", "limbs_b"].iter().zip(limbs(l)) {
        m.set_shader_parameter(*name, &Vector4::new(v[0], v[1], v[2], v[3]).to_variant());
    }
}

/// The order is that of `bone` in skin.gdshader: 4 texels
fn bone(j: &Joint, unit: f32) -> [f32; BONE] {
    let k = 1.0 / unit;
    // these two are lengths
    let gain = if j.role == Role::Body { j.gain * k } else { j.gain };
    let soft = if j.role == Role::Wing { j.soft * k } else { j.soft };
    // walkers: `more` is a place for some bones (see `stride`)
    let more = if matches!(j.role, Role::Spine | Role::Neck | Role::Tail | Role::Snout) { j.more * k } else { j.more };
    [j.at.x * k, j.at.y * k, j.at.z * k, j.role as u8 as f32, j.turn.x, j.turn.y, j.turn.z, j.turn.w, j.side, gain, j.late, soft, j.parent as f32, more.x, more.y, more.z]
}

/// A shader of the folder godot/shaders
pub fn shader(name: &str) -> Result<Gd<Shader>, String> {
    let path = format!("res://shaders/{name}.gdshader");
    ResourceLoader::singleton().load(&path).and_then(|r| r.try_cast().ok()).ok_or(format!("cannot load {path}"))
}

/// Rows of `wide` numbers as a texture
fn table(rows: &[f32], wide: usize) -> Option<Gd<ImageTexture>> {
    let bytes: Vec<u8> = rows.iter().flat_map(|v| v.to_le_bytes()).collect();
    let image = Image::create_from_data(wide as i32 / 4, (rows.len() / wide) as i32, false, Format::RGBAF, &PackedByteArray::from(bytes.as_slice()))?;
    ImageTexture::create_from_image(&image)
}

/// The order is that of `read_skin` in skin.gdshader. Lengths change from metres to units.
fn row(s: &Skin, unit: f32) -> [f32; ROW] {
    let mut r = [0.0; ROW];
    let c = &s.coat;
    r[..24].copy_from_slice(&[
        s.base.x, s.base.y, s.base.z, s.stuff as u8 as f32,
        s.mark.x, s.mark.y, s.mark.z, s.gloss,
        s.count.x, s.count.y, s.sheen, s.sheen_hue,
        s.glow, (s.seed & 0xffff) as f32, (s.seed >> 16) as f32, c.amount,
        c.scale * unit, c.stretch, c.warp, c.stripe,
        c.level, c.soft, s.size / unit, 0.0,
    ]);
    for (b, r) in s.bands.iter().zip(r[24..].chunks_exact_mut(8)) {
        r.copy_from_slice(&[b.colour.x, b.colour.y, b.colour.z, b.along as u8 as f32, b.from, b.to, b.soft, 0.0]);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers of the kinds in the shader are those of the enum
    #[test]
    fn the_shader_knows_all_kinds_of_stuff() {
        let text = include_str!("../../../../godot/shaders/skin.gdshader");
        for s in [Stuff::Plumage, Stuff::Feather, Stuff::Fur, Stuff::Membrane, Stuff::Skin, Stuff::Horn, Stuff::Scutes, Stuff::Scales, Stuff::Eye, Stuff::Bark, Stuff::Leaf, Stuff::Ground, Stuff::Crown] {
            let line = format!("const int {} = {};", format!("{s:?}").to_uppercase(), s as u8);
            assert!(text.contains(&line), "{line}");
        }
    }

    #[test]
    fn the_shader_knows_all_bones() {
        let text = include_str!("../../../../godot/shaders/skin.gdshader");
        for r in [Role::Body, Role::Neck, Role::Head, Role::Wing, Role::Hand, Role::Tail, Role::Leg, Role::Tucked, Role::Hips, Role::Spine, Role::Shin, Role::Cannon, Role::Paw, Role::Jaw, Role::Ear, Role::Snout, Role::Arm] {
            let line = format!("const int {} = {};", format!("{r:?}").to_uppercase(), r as u8);
            assert!(text.contains(&line), "{line}");
        }
        assert!(text.contains(&format!("const float STANCE = {};", ballerinas_core::form::rig::STANCE)));
    }
}
