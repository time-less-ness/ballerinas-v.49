//! The carpet of the ground near the eyes: blades of grass, wild flowers, stones, old leaves and twigs. And the shade
//! at the feet of trees and bushes, so that they stand in the ground and do not float.
//!
//! Godot draws all from a few meshes that are the same for each patch (land_grass.gdshader, land_bits.gdshader). The
//! place, form and colour of each blade come from its number and its cell on the land, so the same place has the
//! same grass. The shaders read the height of the ground and the shade from a map round the eyes (`Map`). Far,
//! there are fewer and wider blades; at the end they go into the ground, which has their colour (meadow.gdshaderinc).

use ballerinas_core::biome::Biome;
use crate::render::shader;
use ballerinas_core::form::bodies::terrain::{Ground, Parts, Terrain};
use ballerinas_core::form::inputs::{Inputs, Values};
use ballerinas_core::form::surface::Skin;
use ballerinas_core::form::tools::oklch;
use ballerinas_core::form::World;
use glam::{dvec2, vec3, DVec2, DVec3, Vec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::image::Format;
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, Image, ImageTexture, MultiMesh, MultiMeshInstance3D, Node3D, ShaderMaterial};
use godot::obj::EngineEnum;
use godot::prelude::*;
use rayon::prelude::*;

/// Blades in a cell of 1 m², near the eyes
const BLADES: usize = 300;
/// Up to here all blades are there; past it, fewer with the square of the distance (land_grass.gdshader: `full`)
const FULL: f64 = 4.0;
/// The blades end here (meadow.gdshaderinc: CARPET_FAR)
const FAR: f64 = 62.0;
/// Patches have sides of 1, 2, 4 and 8 m. A patch of side 2^k has the blades of a cell of 1 m to the part 4^-k.
const LEVELS: usize = 4;
/// Small things end here (land_bits.gdshader: `range`)
const BITS: [f64; 2] = [15.0, 24.0];
const BIT_SIDE: f64 = 2.0;
/// Choose the patches again when the eyes move so far
const STEP: f64 = 1.0;
const SLACK: f64 = 1.5;

/// The map: points on a side, metres between them, and how far the eyes go from its middle before it moves
const MAP: usize = 384;
const MAP_STEP: f64 = 0.5;
const MAP_MOVE: f64 = 28.0;

/// The colours and the amount of grass of a land. The biome can change it.
#[derive(Clone, Copy, Debug)]
pub struct Meadow {
    pub grass: Vec3,
    pub dry: Vec3,
    /// How much of the flat land has grass, 0 to 1
    pub amount: f32,
    pub flowers: [Vec3; 4],
}

impl Meadow {
    /// From the world palette and the land: the green of the plants of this world
    pub fn of(world: &World, parts: &Parts, values: &Values) -> Self {
        let p = &world.palette;
        let soil = Terrain::read(values).soil;
        let green = 0.36 + p.plant_shift * 0.6;
        let accent = p.base + p.accent_shift;
        Meadow {
            grass: oklch(0.46, 0.10, green),
            dry: oklch(0.66, 0.08, green + (0.24 - green) * 0.7),
            amount: if parts.grass && soil > 0.2 { 0.75 + 0.25 * soil } else { 0.55 + 0.3 * soil },
            flowers: [oklch(0.93, 0.03, accent), oklch(0.75, 0.16, accent), oklch(0.66, 0.17, accent + 0.42), oklch(0.85, 0.15, 0.27)],
        }
    }
    /// The grass of the place on the planet: the colours of the ground (soil.rs), little in a desert and under
    /// snow, much where it is green and wet
    pub fn biome(mut self, c: &super::soil::Colours, b: &Biome) -> Self {
        self.grass = c.lush();
        self.dry = c.dry();
        let more = (0.35 + 0.75 * b.green * (0.5 + 0.5 * b.wet)).min(1.0);
        self.amount = (self.amount * more * (1.0 - 0.9 * b.desert()) * (1.0 - 0.8 * b.ice) * (1.0 - 0.6 * b.rock)).clamp(0.0, 1.0);
        self
    }
    /// The grass goes near the colour of the leaves of the trees
    pub fn leaves(mut self, leaves: Option<Vector3>) -> Self {
        if let Some(l) = leaves {
            self.grass = self.grass.lerp(vec3(l.x, l.y, l.z), 0.6);
        }
        self
    }
    fn set(&self, look: &mut Gd<ShaderMaterial>) {
        look.set_shader_parameter("grass_colour", &v3(self.grass).to_variant());
        look.set_shader_parameter("grass_dry", &v3(self.dry).to_variant());
        look.set_shader_parameter("grass_amount", &self.amount.to_variant());
    }
}

fn v3(v: Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}

/// A foot of a plant: where, the radius of its shade, and how dark
#[derive(Clone, Copy)]
pub struct Foot {
    pub at: DVec2,
    pub radius: f32,
    pub dark: f32,
}

/// Heights of the ground and shade round the eyes, for the shaders
struct Map {
    /// Its corner on the land
    corner: DVec2,
    height: Vec<f32>,
    shade: Vec<f32>,
    texture: Option<Gd<ImageTexture>>,
}

impl Map {
    fn side() -> f64 {
        MAP as f64 * MAP_STEP
    }
    /// The place of a point
    fn point(&self, i: usize) -> DVec2 {
        self.corner + (dvec2((i % MAP) as f64, (i / MAP) as f64) + 0.5) * MAP_STEP
    }
    /// Moves the middle near `at`; keeps the heights that it has. True if it moved.
    fn centre(&mut self, form: &Ground, at: DVec2) -> bool {
        let half = Map::side() / 2.0;
        if !self.height.is_empty() && (at - (self.corner + half)).abs().max_element() < MAP_MOVE {
            return false;
        }
        let corner = ((at - half) / 4.0).round() * 4.0;
        let shift = ((corner - self.corner) / MAP_STEP).round();
        let (dx, dz) = (shift.x as i64, shift.y as i64);
        let old = std::mem::take(&mut self.height);
        self.corner = corner;
        let point = |i: usize| corner + (dvec2((i % MAP) as f64, (i / MAP) as f64) + 0.5) * MAP_STEP;
        self.height = (0..MAP * MAP).into_par_iter().with_min_len(256).map(|i| {
            let (x, z) = ((i % MAP) as i64 + dx, (i / MAP) as i64 + dz);
            let n = MAP as i64;
            if !old.is_empty() && (0..n).contains(&x) && (0..n).contains(&z) {
                old[(z * n + x) as usize]
            } else {
                form.height(point(i), 0.11)
            }
        }).collect();
        true
    }
    /// The height of the ground between the points
    fn height_at(&self, p: DVec2) -> f32 {
        let q = ((p - self.corner) / MAP_STEP - 0.5).clamp(DVec2::ZERO, DVec2::splat(MAP as f64 - 1.001));
        let (i, f) = (q.floor(), q - q.floor());
        let at = |x: usize, z: usize| self.height[z * MAP + x] as f64;
        let (x, z) = (i.x as usize, i.y as usize);
        let a = at(x, z) + (at(x + 1, z) - at(x, z)) * f.x;
        let b = at(x, z + 1) + (at(x + 1, z + 1) - at(x, z + 1)) * f.x;
        (a + (b - a) * f.y) as f32
    }
    fn paint(&mut self, feet: &[Foot]) {
        self.shade = vec![0.0; MAP * MAP];
        for f in feet {
            let r = f.radius as f64;
            let lo = ((f.at - r - self.corner) / MAP_STEP).floor().max(DVec2::ZERO);
            let hi = ((f.at + r - self.corner) / MAP_STEP).ceil().min(DVec2::splat(MAP as f64 - 1.0));
            for z in lo.y as usize..=hi.y as usize {
                for x in lo.x as usize..=hi.x as usize {
                    let i = z * MAP + x;
                    let d = (self.point(i).distance(f.at) / r) as f32;
                    if d < 1.0 {
                        let k = f.dark * (1.0 - d * d).powi(2);
                        // shade on shade is darker, but never black
                        self.shade[i] = 1.0 - (1.0 - self.shade[i]) * (1.0 - k);
                    }
                }
            }
        }
    }
    fn upload(&mut self) {
        let bytes: Vec<u8> = self.height.iter().zip(&self.shade).flat_map(|(h, s)| [h.to_le_bytes(), s.to_le_bytes()]).flatten().collect();
        let Some(image) = Image::create_from_data(MAP as i32, MAP as i32, false, Format::RGF, &PackedByteArray::from(bytes.as_slice())) else { return };
        match &mut self.texture {
            Some(t) => t.update(&image),
            None => self.texture = ImageTexture::create_from_image(&image),
        }
    }
}

pub struct Carpet {
    form: Ground,
    grass: Gd<ShaderMaterial>,
    bits: Gd<ShaderMaterial>,
    /// The ground also reads the map: its shade and the place of the carpet
    ground: Gd<ShaderMaterial>,
    /// One for each size of patch
    patches: [Gd<MultiMesh>; LEVELS],
    pieces: Gd<MultiMesh>,
    triangles: [usize; LEVELS + 1],
    map: Map,
    feet: Vec<Foot>,
    /// Where the eyes were at the last choice
    last: Option<DVec3>,
    anchor: DVec2,
}

impl Carpet {
    /// `litter`: the colour of old leaves; `ground`: the material of the ground
    pub fn new(parent: &mut Gd<Node3D>, form: Ground, meadow: &Meadow, cover: &Skin, litter: Option<Vector3>, ground: Gd<ShaderMaterial>) -> Result<Self, String> {
        let mut root = Node3D::new_alloc();
        parent.add_child(&root);
        let slope = form.inputs.rock_slope.to_radians().cos();
        let material = |name: &str| -> Result<Gd<ShaderMaterial>, String> {
            let mut m = ShaderMaterial::new_gd();
            m.set_shader(&shader(name)?);
            meadow.set(&mut m);
            m.set_shader_parameter("rock_slope", &slope.to_variant());
            Ok(m)
        };
        let mut grass = material("land_grass")?;
        grass.set_shader_parameter("blades", &(BLADES as f32).to_variant());
        grass.set_shader_parameter("full", &(FULL as f32).to_variant());
        let mut bits = material("land_bits")?;
        bits.set_shader_parameter("side", &(BIT_SIDE as f32).to_variant());
        bits.set_shader_parameter("range", &Vector2::new(BITS[0] as f32, BITS[1] as f32).to_variant());
        bits.set_shader_parameter("rock", &v3(cover.mark).to_variant());
        let brown = Vector3::new(0.17, 0.10, 0.045);
        bits.set_shader_parameter("litter", &litter.map_or(brown, |l| l * 0.45 + brown * 0.55).to_variant());
        let flowers: Vec<Vector3> = meadow.flowers.iter().map(|c| v3(*c)).collect();
        bits.set_shader_parameter("flower_colours", &PackedVector3Array::from(flowers.as_slice()).to_variant());
        let mut ground = ground;
        meadow.set(&mut ground);
        let mut triangles = [0; LEVELS + 1];
        let patches = std::array::from_fn(|k| {
            let (mesh, t) = blades_mesh(k);
            triangles[k] = t;
            many(&mut root, mesh, &grass)
        });
        let (mesh, t) = bits_mesh();
        triangles[LEVELS] = t;
        let pieces = many(&mut root, mesh, &bits);
        let map = Map { corner: DVec2::ZERO, height: vec![], shade: vec![], texture: None };
        Ok(Carpet { form, grass, bits, ground, patches, pieces, triangles, map, feet: vec![], last: None, anchor: DVec2::NAN })
    }
    pub fn triangles(&self) -> usize {
        self.patches.iter().chain([&self.pieces]).zip(self.triangles).map(|(m, t)| m.get_instance_count() as usize * t).sum()
    }
    /// The anchor moved: all must be placed again
    pub fn forget(&mut self) {
        self.last = None;
    }
    /// New places of trees and bushes
    pub fn feet(&mut self, feet: Vec<Foot>) {
        self.feet = feet;
        if !self.map.height.is_empty() {
            self.map.paint(&self.feet);
            self.map.upload();
        }
    }

    /// `eye` is the height of the eyes, `over` the same over the ground
    pub fn update(&mut self, at: DVec2, eye: f32, over: f32, anchor: DVec2) {
        let now = at.extend(eye as f64);
        if self.last.is_some_and(|l| l.distance(now) < STEP) {
            return;
        }
        self.last = Some(now);
        if self.map.centre(&self.form, at) {
            self.map.paint(&self.feet);
            self.map.upload();
        }
        if anchor != self.anchor {
            self.anchor = anchor;
            let m = anchor.rem_euclid(DVec2::splat(4096.0));
            for look in [&mut self.grass, &mut self.bits] {
                look.set_shader_parameter("world_mod", &Vector2::new(m.x as f32, m.y as f32).to_variant());
            }
        }
        let c = (self.map.corner - anchor).as_vec2();
        let box_ = Vector3::new(c.x, c.y, (1.0 / Map::side()) as f32).to_variant();
        let texture = self.map.texture.as_ref().map(|t| t.to_variant()).unwrap_or_default();
        for look in [&mut self.grass, &mut self.bits, &mut self.ground] {
            look.set_shader_parameter("carpet_box", &box_);
            look.set_shader_parameter("carpet_map", &texture);
        }
        // high in the air there is no carpet to see
        let lists = if over as f64 > FAR { Default::default() } else { patches(at) };
        let put = |m: &mut Gd<MultiMesh>, corners: &[DVec2], side: f64, map: &Map| {
            let rows: Vec<f32> = corners.iter().flat_map(|c| {
                let q = (*c - anchor).as_vec2();
                let y = map.height_at(*c + side / 2.0);
                [1.0, 0.0, 0.0, q.x, 0.0, 1.0, 0.0, y, 0.0, 0.0, 1.0, q.y]
            }).collect();
            m.set_instance_count(rows.len() as i32 / 12);
            if !rows.is_empty() {
                m.set_buffer(&PackedFloat32Array::from(rows.as_slice()));
            }
        };
        for (k, list) in lists.iter().enumerate() {
            put(&mut self.patches[k], list, (1 << k) as f64, &self.map);
        }
        let bits = if over as f64 > BITS[1] { vec![] } else { squares(at, BIT_SIDE, BITS[1] + SLACK) };
        put(&mut self.pieces, &bits, BIT_SIDE, &self.map);
    }
}

/// The corners of the patches round `at`, for each size. A patch is as large as it can be: its nearest point is
/// past the distance where the blades of a smaller one are no longer all there.
fn patches(at: DVec2) -> [Vec<DVec2>; LEVELS] {
    let mut out: [Vec<DVec2>; LEVELS] = Default::default();
    let top = LEVELS - 1;
    let mut open: Vec<(usize, DVec2)> = squares(at, (1 << top) as f64, FAR + SLACK).into_iter().map(|c| (top, c)).collect();
    while let Some((k, c)) = open.pop() {
        let side = (1 << k) as f64;
        let near = (at - at.clamp(c, c + side)).length();
        if k == 0 || near - SLACK >= FULL * side {
            out[k].push(c);
        } else {
            let h = side / 2.0;
            open.extend([(0.0, 0.0), (h, 0.0), (0.0, h), (h, h)].map(|(x, z)| (k - 1, c + dvec2(x, z))));
        }
    }
    out
}

/// The corners of squares of a side that are nearer to `at` than `reach`
fn squares(at: DVec2, side: f64, reach: f64) -> Vec<DVec2> {
    let lo = ((at - reach) / side).floor();
    let n = (2.0 * reach / side) as i64 + 2;
    (0..n * n).map(|i| (lo + dvec2((i % n) as f64, (i / n) as f64)) * side)
        .filter(|c| (at - at.clamp(*c, *c + side)).length() < reach)
        .collect()
}

/// A MultiMesh with its node, with no shadow
fn many(parent: &mut Gd<Node3D>, mesh: Gd<ArrayMesh>, look: &Gd<ShaderMaterial>) -> Gd<MultiMesh> {
    let mut mesh = mesh;
    mesh.surface_set_material(0, look);
    let mut m = MultiMesh::new_gd();
    m.set_transform_format(TransformFormat::TRANSFORM_3D);
    m.set_mesh(&mesh);
    let mut node = MultiMeshInstance3D::new_alloc();
    node.set_multimesh(&m);
    node.set_cast_shadows_setting(ShadowCastingSetting::OFF);
    parent.add_child(&node);
    m
}

#[derive(Default)]
struct Build {
    at: Vec<Vector3>,
    normal: Vec<Vector3>,
    uv: Vec<Vector2>,
    uv2: Vec<Vector2>,
    index: Vec<i32>,
}

impl Build {
    fn point(&mut self, at: Vec3, normal: Vec3, uv: Vector2, uv2: Vector2) -> i32 {
        self.at.push(v3(at));
        self.normal.push(v3(normal.normalize_or(Vec3::Y)));
        self.uv.push(uv);
        self.uv2.push(uv2);
        self.at.len() as i32 - 1
    }
    /// The mesh; `size` is the side of the patch, and the shader moves the points up to the ground
    fn mesh(self, size: f32) -> (Gd<ArrayMesh>, usize) {
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(self.at.as_slice()).to_variant());
        a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(self.normal.as_slice()).to_variant());
        a.set(ArrayType::TEX_UV.ord() as usize, &PackedVector2Array::from(self.uv.as_slice()).to_variant());
        a.set(ArrayType::TEX_UV2.ord() as usize, &PackedVector2Array::from(self.uv2.as_slice()).to_variant());
        a.set(ArrayType::INDEX.ord() as usize, &PackedInt32Array::from(self.index.as_slice()).to_variant());
        let mut mesh = ArrayMesh::new_gd();
        mesh.add_surface_from_arrays(PrimitiveType::TRIANGLES, &a);
        // the shader moves the points: room for slopes
        mesh.set_custom_aabb(Aabb::new(Vector3::new(-1.0, -30.0, -1.0), Vector3::new(size + 2.0, 60.0, size + 2.0)));
        (mesh, self.index.len() / 3)
    }
}

/// The patch of side 2^k: for each cell of 1 m, the blades with the first numbers
fn blades_mesh(k: usize) -> (Gd<ArrayMesh>, usize) {
    let side = 1usize << k;
    let each = BLADES.div_ceil(1 << (2 * k));
    let mut b = Build::default();
    for cell in 0..side * side {
        let mid = vec3((cell % side) as f32 + 0.5, 0.0, (cell / side) as f32 + 0.5);
        for n in 0..each {
            // two points at each of three heights, and the tip
            let first = b.at.len() as i32;
            for (across, along) in [(-1.0, 0.0), (1.0, 0.0), (-1.0, 0.33), (1.0, 0.33), (-1.0, 0.66), (1.0, 0.66), (0.0, 1.0)] {
                b.point(mid, Vec3::Y, Vector2::new(across, along), Vector2::new(n as f32, 0.0));
            }
            b.index.extend([0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 5, 4, 4, 5, 6].map(|i| first + i));
        }
    }
    b.mesh(side as f32)
}

/// Kinds of small things, as in land_bits.gdshader, and how many a patch has of each
const FLOWER: f32 = 0.0;
const STONE: f32 = 1.0;
const LEAF: f32 = 2.0;
const TWIG: f32 = 3.0;
const BIT_COUNTS: [(f32, usize); 4] = [(FLOWER, 20), (STONE, 8), (LEAF, 16), (TWIG, 3)];

/// The patch of small things: each one round its own foot at (0, 0, 0)
fn bits_mesh() -> (Gd<ArrayMesh>, usize) {
    let mut b = Build::default();
    let mut n = 0.0;
    for (kind, count) in BIT_COUNTS {
        for _ in 0..count {
            let uv2 = Vector2::new(n, kind);
            n += 1.0;
            let mut tri = |b: &mut Build, p: [(Vec3, Vec3); 3], head: f32| {
                let i = p.map(|(at, nr)| b.point(at, nr, Vector2::new(head, 0.0), uv2));
                b.index.extend(i);
            };
            let quad = |b: &mut Build, p: [Vec3; 4], nr: Vec3, head: f32, tri: &mut dyn FnMut(&mut Build, [(Vec3, Vec3); 3], f32)| {
                tri(b, [(p[0], nr), (p[1], nr), (p[2], nr)], head);
                tri(b, [(p[1], nr), (p[3], nr), (p[2], nr)], head);
            };
            if kind == FLOWER {
                // a thin stem and a star of petals that looks up
                let (top, w) = (0.3, 0.003);
                quad(&mut b, [vec3(-w, 0.0, 0.0), vec3(w, 0.0, 0.0), vec3(-w * 0.6, top, 0.0), vec3(w * 0.6, top, 0.0)], Vec3::Z, 0.0, &mut tri);
                let mid = vec3(0.0, top + 0.006, 0.0);
                let rim = |a: usize| {
                    let r = if a % 2 == 0 { 0.055 } else { 0.02 };
                    let t = a as f32 * std::f32::consts::TAU / 10.0;
                    vec3(t.cos() * r, top + 0.004 * (a % 2) as f32, t.sin() * r)
                };
                for a in 0..10 {
                    tri(&mut b, [(mid, Vec3::Y), (rim(a), Vec3::Y + rim(a) * 8.0), (rim(a + 1), Vec3::Y + rim(a + 1) * 8.0)], 1.0);
                }
            } else if kind == STONE {
                // a low stone: eight faces, round normals
                let p = [vec3(0.07, 0.0, 0.0), vec3(0.0, 0.0, 0.05), vec3(-0.06, 0.0, 0.0), vec3(0.0, 0.0, -0.055), vec3(0.01, 0.05, 0.005), vec3(0.0, -0.03, 0.0)];
                for s in 0..4 {
                    let (a, c) = (p[s], p[(s + 1) % 4]);
                    tri(&mut b, [(a, a), (p[4], p[4]), (c, c)], 0.0);
                    tri(&mut b, [(a, a), (c, c), (p[5], p[5])], 0.0);
                }
            } else if kind == LEAF {
                let p = [vec3(-0.045, 0.012, 0.0), vec3(0.0, 0.004, 0.022), vec3(0.0, 0.004, -0.022), vec3(0.045, 0.01, 0.0)];
                quad(&mut b, p, Vec3::Y, 0.0, &mut tri);
            } else {
                let (l, w) = (0.16, 0.005);
                quad(&mut b, [vec3(-l, 0.0, 0.0), vec3(l, 0.0, 0.0), vec3(-l, w * 1.6, 0.0), vec3(l, w, 0.0)], Vec3::Z, 0.0, &mut tri);
                quad(&mut b, [vec3(-l, w, -w), vec3(l, w * 0.6, -w), vec3(-l, w, w), vec3(l, w * 0.6, w)], Vec3::Y, 0.0, &mut tri);
            }
        }
    }
    b.mesh(BIT_SIDE as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each patch has all the blades that its distance needs, and the patches cover the ground with no gap
    #[test]
    fn patches_cover_the_ground_once() {
        let at = dvec2(1234.4, -77.7);
        let lists = patches(at);
        let mut area = 0.0;
        for (k, list) in lists.iter().enumerate() {
            let side = (1 << k) as f64;
            for c in list {
                assert_eq!((c / side).fract(), DVec2::ZERO, "on the grid of its size");
                let near = (at - at.clamp(*c, *c + side)).length();
                // the part of the blades in this patch is enough for its nearest point
                let part = (FULL / near.max(1e-9)).powi(2).min(1.0);
                assert!(k == 0 || part <= 0.25f64.powi(k as i32) + 1e-9, "level {k} at {near} m");
                area += side * side;
            }
        }
        let want = std::f64::consts::PI * (FAR + SLACK).powi(2);
        assert!(area > want && area < want * 1.4, "{area} m² for {want}");
    }
}
