//! The pen draws meshes. It knows how large one pixel is, so a small or a far part costs few triangles or none.

pub use super::mesh::*;
use super::surface::Skin;
use super::tools::noise;
use glam::*;
use std::f32::consts::TAU;

pub struct Pen {
    pub mesh: Mesh,
    /// The size of one pixel at the object, in metres
    pub px: f32,
    frame: Affine3A,
    skin: u16,
    joint: u16,
}

/// The half sizes of a cross section
#[derive(Clone, Copy)]
pub struct Section {
    pub wide: f32,
    pub up: f32,
    pub down: f32,
}

impl Section {
    pub fn round(r: f32) -> Self {
        Section { wide: r, up: r, down: r }
    }
    pub fn flat(wide: f32, thick: f32) -> Self {
        Section { wide, up: thick, down: thick }
    }
}

impl Pen {
    pub fn new(px: f32) -> Self {
        let mesh = Mesh { joints: vec![Joint::default()], ..Default::default() };
        Pen { mesh, px, frame: Affine3A::IDENTITY, skin: 0, joint: 0 }
    }
    /// Empties the pen but keeps its memory
    pub fn reset(&mut self, px: f32) {
        self.mesh.vertices.clear();
        self.mesh.indices.clear();
        self.mesh.skins.clear();
        self.mesh.joints.clear();
        self.mesh.joints.push(Joint::default());
        (self.px, self.frame, self.skin, self.joint) = (px, Affine3A::IDENTITY, 0, 0);
    }
    /// Is a thing of this size worth drawing?
    #[inline]
    pub fn shows(&self, size: f32) -> bool {
        size > 1.5 * self.px
    }
    /// From here on, all triangles have this surface
    pub fn skin(&mut self, s: Skin) {
        self.mesh.skins.push(s);
        self.skin = self.mesh.skins.len() as u16 - 1;
    }
    pub fn same_skin(&mut self, k: u16) {
        self.skin = k;
    }
    pub fn skin_number(&self) -> u16 {
        self.skin
    }
    /// Draw in the space of a part
    pub fn inside<R>(&mut self, f: Affine3A, draw: impl FnOnce(&mut Pen) -> R) -> R {
        let old = self.frame;
        self.frame = old * f;
        let r = draw(self);
        self.frame = old;
        r
    }
    /// Draw with a new bone. `bone.at` and `bone.turn` are in the space of the part that draws now.
    pub fn bone<R>(&mut self, bone: Joint, draw: impl FnOnce(&mut Pen) -> R) -> R {
        let old = self.joint;
        self.mesh.joints.push(Joint { parent: old, at: self.frame.transform_point3(bone.at), ..bone });
        self.joint = self.mesh.joints.len() as u16 - 1;
        let r = draw(self);
        self.joint = old;
        r
    }
    /// The number of the bone that draws now
    pub fn joint_number(&self) -> u16 {
        self.joint
    }
    /// Draw with a bone that is already there
    pub fn with_joint<R>(&mut self, k: u16, draw: impl FnOnce(&mut Pen) -> R) -> R {
        let old = self.joint;
        self.joint = k;
        let r = draw(self);
        self.joint = old;
        r
    }
    /// Sides of a tube: the corners stay within half a pixel of the true circle
    pub fn sides(&self, r: f32) -> usize {
        ((std::f32::consts::PI / (self.px / r.max(1e-9)).min(2.0).sqrt()) as usize).clamp(4, 40)
    }
    /// Steps along a curve of this length that turns by about `turn` radians
    pub fn steps(&self, len: f32, turn: f32) -> usize {
        ((turn * (len / self.px / (8.0 * turn.max(0.05))).sqrt()) as usize).clamp(2, 48)
    }

    /// A sheet of nu x nv squares. f gives the place for u, v from 0 to 1. `round`: the v edges meet.
    pub fn sheet(&mut self, nu: usize, nv: usize, round: bool, f: impl Fn(f32, f32) -> Vec3) {
        let (first, w) = (self.mesh.vertices.len(), nv + 1);
        let wide = |i: usize, j: usize| i * w + j;
        for i in 0..=nu {
            for j in 0..=nv {
                let uv = vec2(i as f32 / nu as f32, j as f32 / nv as f32);
                let rest = f(uv.x, uv.y);
                self.mesh.vertices.push(Vertex { at: self.frame.transform_point3(rest), rest, normal: Vec3::ZERO, uv, skin: self.skin, joint: self.joint });
            }
        }
        // a mirrored part keeps its outside outside
        let flip = self.frame.matrix3.determinant() < 0.0;
        let v = &mut self.mesh.vertices[first..];
        for i in 0..nu {
            for j in 0..nv {
                let [a, b, c, d] = [wide(i, j), wide(i, j + 1), wide(i + 1, j), wide(i + 1, j + 1)];
                // the cross of the two long lines is the normal of the square, weighted by its area
                let n = (v[d].at - v[a].at).cross(v[b].at - v[c].at) * if flip { -1.0 } else { 1.0 };
                [a, b, c, d].iter().for_each(|k| v[*k].normal += n);
                let order = if flip { [a, b, c, b, d, c] } else { [a, c, b, b, c, d] };
                // a pole or a sharp tip: there a square is one triangle or none, and a triangle of no area goes
                let tiny = 1e-5 * (v[d].at - v[a].at).length_squared().max((v[b].at - v[c].at).length_squared());
                for t in order.chunks_exact(3) {
                    if (v[t[1]].at - v[t[0]].at).cross(v[t[2]].at - v[t[0]].at).length() > tiny {
                        self.mesh.indices.extend(t.iter().map(|k| (first + k) as u32));
                    }
                }
            }
        }
        if round {
            for i in 0..=nu {
                let n = v[wide(i, 0)].normal + v[wide(i, nv)].normal;
                v[wide(i, 0)].normal = n;
                v[wide(i, nv)].normal = n;
            }
        }
        v.iter_mut().for_each(|p| p.normal = p.normal.normalize_or(Vec3::Y));
    }

    /// A body along a curve: s runs from 0 to 1, v runs round it from the top. `up` is the direction of the top.
    pub fn loft(&mut self, steps: usize, up: Vec3, spine: impl Fn(f32) -> Vec3, section: impl Fn(f32) -> Section) {
        self.loft_side(steps, |along| along.cross(up).normalize_or(Vec3::Z), spine, section);
    }

    /// As `loft`, for a curve in the xy plane that can also go straight up: the side is always z
    pub fn loft_spine(&mut self, steps: usize, spine: impl Fn(f32) -> Vec3, section: impl Fn(f32) -> Section) {
        self.loft_side(steps, |_| Vec3::Z, spine, section);
    }

    fn loft_side(&mut self, steps: usize, side_of: impl Fn(Vec3) -> Vec3, spine: impl Fn(f32) -> Vec3, section: impl Fn(f32) -> Section) {
        let most = (0..=4).map(|k| { let s = section(k as f32 / 4.0); s.wide.max(s.up).max(s.down) }).fold(0.0, f32::max);
        if !self.shows(most) && !self.shows(spine(0.0).distance(spine(1.0)) * 0.3) {
            return;
        }
        let sides = self.sides(most);
        // rings: middle, side direction, top direction, sizes
        let mut rings = [(Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Section::round(0.0)); 50];
        for (i, r) in rings.iter_mut().enumerate().take(steps + 1) {
            let s = i as f32 / steps as f32;
            let along = (spine((s + 0.01).min(1.0)) - spine((s - 0.01).max(0.0))).normalize_or(Vec3::X);
            let side = side_of(along);
            *r = (spine(s), side, side.cross(along), section(s));
        }
        self.sheet(steps, sides, true, |u, v| {
            let (c, side, top, s) = rings[(u * steps as f32).round() as usize];
            let (a, b) = (v * TAU).sin_cos();
            c + side * (a * s.wide) + top * (b * if b > 0.0 { s.up } else { s.down })
        });
    }

    /// A ball with three half sizes
    pub fn ball(&mut self, at: Vec3, r: Vec3) {
        if !self.shows(r.max_element()) {
            return;
        }
        let n = self.sides(r.max_element());
        self.sheet((n / 2).max(3), n, true, |u, v| {
            let ((a, b), (c, d)) = ((u * TAU / 2.0).sin_cos(), (v * TAU).sin_cos());
            at + r * vec3(b, a * d, a * c)
        });
    }

    /// A lumpy ball of few faces: a clump of leaves, a stone. An icosahedron, cut finer only when it is large on
    /// the screen; `lumps` from 0 (round) to 1 (deep bumps). Always 20 faces at least: far, it is a low-poly shape.
    pub fn lump(&mut self, at: Vec3, r: Vec3, lumps: f32, seed: u32) {
        if !self.shows(r.max_element() * 0.7) {
            return;
        }
        let big = r.max_element() / self.px;
        let cuts = if big < 10.0 { 0 } else if big < 40.0 { 1 } else { 2 };
        let t = (1.0 + 5f32.sqrt()) / 2.0;
        let mut p: Vec<Vec3> = [(-1.0, t, 0.0), (1.0, t, 0.0), (-1.0, -t, 0.0), (1.0, -t, 0.0), (0.0, -1.0, t), (0.0, 1.0, t), (0.0, -1.0, -t), (0.0, 1.0, -t), (t, 0.0, -1.0), (t, 0.0, 1.0), (-t, 0.0, -1.0), (-t, 0.0, 1.0)]
            .map(|(x, y, z)| vec3(x, y, z).normalize()).to_vec();
        let mut f: Vec<[usize; 3]> = vec![[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
            [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
        for _ in 0..cuts {
            let mut mid = std::collections::HashMap::new();
            let mut half = |a: usize, b: usize, p: &mut Vec<Vec3>| *mid.entry((a.min(b), a.max(b))).or_insert_with(|| { p.push((p[a] + p[b]).normalize()); p.len() - 1 });
            f = f.iter().flat_map(|&[a, b, c]| { let (x, y, z) = (half(a, b, &mut p), half(b, c, &mut p), half(c, a, &mut p)); [[a, x, z], [b, y, x], [c, z, y], [x, y, z]] }).collect();
        }
        // bumps that are large on a large clump: the outline is never a circle
        let k = 1.6 / r.max_element().max(1e-6);
        let rest: Vec<Vec3> = p.iter().map(|d| {
            let q = *d * r;
            let bump = 0.65 * noise(q * k, seed) + 0.35 * noise(q * k * 2.3, seed ^ 7);
            at + q * (1.0 + lumps * 0.45 * bump).max(0.4)
        }).collect();
        let first = self.mesh.vertices.len();
        let flip = self.frame.matrix3.determinant() < 0.0;
        let world: Vec<Vec3> = rest.iter().map(|q| self.frame.transform_point3(*q)).collect();
        let mut normal = vec![Vec3::ZERO; world.len()];
        for t in &f {
            let n = (world[t[1]] - world[t[0]]).cross(world[t[2]] - world[t[0]]) * if flip { -1.0 } else { 1.0 };
            t.iter().for_each(|k| normal[*k] += n);
        }
        for (i, q) in rest.iter().enumerate() {
            let d = p[i];
            let uv = vec2(0.5 + d.y * 0.5, 0.5 + 0.5 * d.z.atan2(d.x) / std::f32::consts::PI);
            let n = normal[i].normalize_or((world[i] - self.frame.transform_point3(at)).normalize_or(Vec3::Y));
            self.mesh.vertices.push(Vertex { at: world[i], rest: *q, normal: n, uv, skin: self.skin, joint: self.joint });
        }
        self.mesh.indices.extend(f.iter().flat_map(|t| if flip { [t[0], t[2], t[1]] } else { *t }).map(|k| (first + k) as u32));
    }

    /// A thin tube with a round end, from a to b
    pub fn stick(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32) {
        let up = if (b - a).normalize_or(Vec3::Y).y.abs() > 0.8 { Vec3::X } else { Vec3::Y };
        self.loft(5, up, |s| a.lerp(b, s), |s| Section::round((ra + (rb - ra) * s) * (1.0 - ((s - 0.8).max(0.0) * 5.0).powi(4)).max(0.0).sqrt()));
    }
}
