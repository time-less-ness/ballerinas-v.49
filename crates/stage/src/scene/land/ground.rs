//! The ground as a tree of square tiles: each tile has the same number of points, and near tiles are smaller. A tile
//! has a skirt, so no gap shows between a fine and a coarse one.
//!
//! A change of tiles never shows. Each point also knows its height on the coarser tile, and goes there with the
//! distance (`morph` in ground.gdshader). When four tiles take the place of one, they have exactly its form.

use crate::render::{custom_format, shader};
use ballerinas_core::biome::Biome;
use ballerinas_core::form::bodies::terrain::Ground;
use glam::{dvec2, vec3, DVec2, Vec3};
use godot::classes::mesh::{ArrayType, PrimitiveType};
use godot::classes::{ArrayMesh, MeshInstance3D, Node3D, ShaderMaterial};
use godot::obj::EngineEnum;
use godot::prelude::*;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};

/// Squares on one side of a tile
const N: usize = 32;
/// The side of the smallest tile in metres is at least this
const LEAST: f64 = 5.0;
/// A tile splits when the eyes are nearer than so many sides
const NEAR: f64 = 2.0;
/// They split a little earlier, so the new tiles are there in time
const EARLY: f64 = 1.1;
/// New tiles in one frame at most: about 3 ms on 8 cores
const EACH_FRAME: usize = 48;
/// The land goes on so many times past its own side
const BEYOND: i64 = 1;

/// (how often it was cut in four, column, row)
type Key = (u8, i64, i64);

pub struct Tiles {
    pub form: Ground,
    root: Gd<Node3D>,
    look: Gd<ShaderMaterial>,
    index: PackedInt32Array,
    tiles: HashMap<Key, Gd<MeshInstance3D>>,
    anchor: DVec2,
    /// The seed and the density of the woods (plants::woods)
    woods: (u64, f64),
    pub ready: bool,
}

fn side(form: &Ground, cut: u8) -> f64 {
    form.level / (1u64 << cut) as f64
}
fn corner(form: &Ground, k: Key) -> DVec2 {
    dvec2(k.1 as f64, k.2 as f64) * side(form, k.0)
}

struct Made {
    key: Key,
    at: Vec<Vector3>,
    normal: Vec<Vector3>,
    /// Height and normal (x, z) on the coarser tile
    coarse: Vec<[f32; 4]>,
}

impl Tiles {
    pub fn new(parent: &mut Gd<Node3D>, form: Ground, c: &super::soil::Colours, biome: &Biome, woods: (u64, f64)) -> Result<Self, String> {
        let root = Node3D::new_alloc();
        parent.add_child(&root);
        let mut look = ShaderMaterial::new_gd();
        look.set_shader(&shader("ground")?);
        let i = &form.inputs;
        c.set(&mut look, form.sea());
        look.set_shader_parameter("rock_slope", &(i.rock_slope - 12.0 * biome.rock).to_radians().cos().to_variant());
        look.set_shader_parameter("layers", &(i.layers / (i.relief * form.level as f32).max(1.0)).to_variant());
        look.set_shader_parameter("layer_contrast", &i.layer_contrast.to_variant());
        look.set_shader_parameter("scree", &i.scree.to_variant());
        Ok(Tiles { form, root, look, index: indices(), tiles: HashMap::new(), anchor: DVec2::NAN, woods, ready: false })
    }
    /// Far, past the last trees, the woods are the colour of their leaves on the ground. None: no trees.
    pub fn woods(&mut self, leaves: Option<Vector3>) {
        self.look.set_shader_parameter("wood_colour", &leaves.unwrap_or(Vector3::ZERO).to_variant());
        self.look.set_shader_parameter("woods_on", &leaves.is_some().to_variant());
    }
    /// The material of all tiles
    pub fn material(&self) -> Gd<ShaderMaterial> {
        self.look.clone()
    }
    pub fn triangles(&self) -> usize {
        self.tiles.len() * self.index.len() / 3
    }
    pub fn moved(&mut self, anchor: DVec2) {
        self.anchor = anchor;
        let all: Vec<(Key, Gd<MeshInstance3D>)> = self.tiles.iter().map(|(k, n)| (*k, n.clone())).collect();
        all.into_iter().for_each(|(k, mut n)| n.set_position(self.place(k)));
    }
    fn place(&self, k: Key) -> Vector3 {
        let p = (corner(&self.form, k) - self.anchor).as_vec2();
        Vector3::new(p.x, 0.0, p.y)
    }

    /// The tiles for eyes at a place
    fn wanted(&self, at: DVec2, over: f64) -> Vec<Key> {
        let mut out = vec![];
        let span = -BEYOND..=BEYOND;
        let here = (at / self.form.level).floor();
        let mut open: Vec<Key> = span.clone().flat_map(|x| span.clone().map(move |z| (0, here.x as i64 + x, here.y as i64 + z))).collect();
        while let Some(k) = open.pop() {
            let (side, c) = (side(&self.form, k.0), corner(&self.form, k));
            let near = (at - at.clamp(c, c + side)).length().hypot(over);
            if side / 2.0 >= LEAST && near < side * NEAR * EARLY {
                open.extend([(0, 0), (1, 0), (0, 1), (1, 1)].map(|(x, z)| (k.0 + 1, k.1 * 2 + x, k.2 * 2 + z)));
            } else {
                out.push(k);
            }
        }
        out
    }

    pub fn update(&mut self, at: DVec2, eye: f32, anchor: DVec2) {
        if self.anchor.is_nan() {
            self.anchor = anchor;
        }
        let first = self.tiles.is_empty();
        let over = (eye - self.form.height(at, 1.0)).max(0.0) as f64;
        let q = (at - self.anchor).as_vec2();
        self.look.set_shader_parameter("eye", &Vector3::new(q.x, q.y, over as f32).to_variant());
        let want = self.wanted(at, over);
        let mut new: Vec<Key> = want.iter().filter(|k| !self.tiles.contains_key(k)).copied().collect();
        // the first time all at once: nobody sees a land that is not complete
        let most = if first { usize::MAX } else { EACH_FRAME };
        self.ready = new.len() <= most;
        // the large ones first: they fill the view
        new.sort_unstable();
        new.truncate(most);
        let (form, woods) = (&self.form, self.woods);
        let made: Vec<Made> = new.into_par_iter().map(|k| make(form, k, woods)).collect();
        for m in made {
            let node = self.node(m);
            self.root.add_child(&node.1);
            self.tiles.insert(node.0, node.1);
        }
        if self.ready {
            // old tiles stay until all new ones are there, so there is never a hole
            let want: HashSet<Key> = want.into_iter().collect();
            self.tiles.retain(|k, n| want.contains(k) || { n.queue_free(); false });
        }
    }

    fn node(&self, m: Made) -> (Key, Gd<MeshInstance3D>) {
        let mut a = VarArray::new();
        a.resize(ArrayType::MAX.ord() as usize, &Variant::nil());
        a.set(ArrayType::VERTEX.ord() as usize, &PackedVector3Array::from(m.at.as_slice()).to_variant());
        a.set(ArrayType::NORMAL.ord() as usize, &PackedVector3Array::from(m.normal.as_slice()).to_variant());
        a.set(ArrayType::INDEX.ord() as usize, &self.index.to_variant());
        a.set(ArrayType::CUSTOM0.ord() as usize, &PackedFloat32Array::from(m.coarse.as_flattened()).to_variant());
        // For the shader, the same at each point: the corner of the tile (it draws stones and grass at the true place),
        // and where the tile goes to the coarser form. No instance uniforms: tiles come and go all the time, and Godot
        // can then give one node its place in their buffer two times.
        let c = corner(&self.form, m.key);
        let part = |v: f64| v.rem_euclid(4096.0) as f32;
        let [from, to] = if m.key.0 > 0 { morph(side(&self.form, m.key.0)) } else { [1e9, 2e9] };
        let same = |x: f32, y: f32| PackedVector2Array::from(vec![Vector2::new(x, y); m.at.len()].as_slice()).to_variant();
        a.set(ArrayType::TEX_UV.ord() as usize, &same(part(c.x), part(c.y)));
        a.set(ArrayType::TEX_UV2.ord() as usize, &same(from as f32, to as f32));
        let mut mesh = ArrayMesh::new_gd();
        mesh.add_surface_from_arrays_ex(PrimitiveType::TRIANGLES, &a).flags(custom_format()).done();
        mesh.surface_set_material(0, &self.look);
        let mut node = MeshInstance3D::new_alloc();
        node.set_mesh(&mesh);
        node.set_position(self.place(m.key));
        (m.key, node)
    }
}

/// Between these distances a tile goes to the form of the coarser one. It is complete before the coarser tile
/// comes (a side of 2, times NEAR), and it starts only where this tile itself can no more be split.
fn morph(side: f64) -> [f64; 2] {
    [side * (NEAR * EARLY + 2f64.sqrt() + 0.01), side * 2.0 * NEAR]
}

/// Heights and normals of `n` + 1 points on a side, `step` metres apart
fn grid(form: &Ground, c: DVec2, n: usize, step: f64) -> Vec<(f32, Vec3)> {
    // one more point on each side, for the normals
    let w = n + 3;
    let h: Vec<f32> = (0..w * w).map(|i| form.height(c + dvec2((i % w) as f64 - 1.0, (i / w) as f64 - 1.0) * step, step as f32 * 0.7)).collect();
    (0..(n + 1) * (n + 1)).map(|i| {
        let i = (i / (n + 1) + 1) * w + i % (n + 1) + 1;
        (h[i], vec3(h[i - 1] - h[i + 1], 2.0 * step as f32, h[i - w] - h[i + w]).normalize())
    }).collect()
}

fn make(form: &Ground, key: Key, woods: (u64, f64)) -> Made {
    let (side, c) = (side(form, key.0), corner(form, key));
    let step = side / N as f64;
    let own = grid(form, c, N, step);
    // the points of the coarser tile: each second one, with its own detail
    let half = N / 2;
    let few = if key.0 > 0 { grid(form, c, half, step * 2.0) } else { vec![] };
    let coarse = |x: usize, z: usize| {
        if few.is_empty() {
            return own[z * (N + 1) + x];
        }
        let at = |x: usize, z: usize| few[z * (half + 1) + x];
        // between two points: on the line of the triangle that joins them
        let (a, b) = match (x % 2, z % 2) {
            (1, 1) => (at(x / 2 + 1, z / 2), at(x / 2, z / 2 + 1)),
            (1, _) => (at(x / 2, z / 2), at(x / 2 + 1, z / 2)),
            (_, 1) => (at(x / 2, z / 2), at(x / 2, z / 2 + 1)),
            _ => return at(x / 2, z / 2),
        };
        ((a.0 + b.0) / 2.0, ((a.1 + b.1) / 2.0).normalize())
    };
    let mut m = Made { key, at: vec![], normal: vec![], coarse: vec![] };
    let mut put = |x: usize, z: usize, down: f32| {
        let ((h, n), (low, flat)) = (own[z * (N + 1) + x], coarse(x, z));
        m.at.push(Vector3::new((x as f64 * step) as f32, h - down, (z as f64 * step) as f32));
        m.normal.push(Vector3::new(n.x, n.y, n.z));
        let p = c + dvec2(x as f64, z as f64) * step;
        m.coarse.push([low - down, flat.x, flat.z, super::plants::woods(p, woods.0, woods.1) as f32]);
    };
    for z in 0..=N {
        (0..=N).for_each(|x| put(x, z, 0.0));
    }
    let skirt = step as f32 * 1.5;
    (0..=N).for_each(|k| put(k, 0, skirt));
    (0..=N).for_each(|k| put(k, N, skirt));
    (0..=N).for_each(|k| put(0, k, skirt));
    (0..=N).for_each(|k| put(N, k, skirt));
    m
}

/// The triangles of a tile and of its four skirts
fn indices() -> PackedInt32Array {
    let w = N as i32 + 1;
    let mut i = vec![];
    let mut quad = |a: i32, b: i32, c: i32, d: i32| i.extend([a, b, c, b, d, c]);
    for z in 0..N as i32 {
        for x in 0..N as i32 {
            let a = z * w + x;
            quad(a, a + 1, a + w, a + w + 1);
        }
    }
    for k in 0..N as i32 {
        let edge = |e: i32, k: i32| match e { 0 => k, 1 => w * (w - 1) + k, 2 => k * w, _ => k * w + w - 1 };
        for e in 0..4 {
            let s = w * w + e * w + k;
            let (a, b) = (edge(e, k), edge(e, k + 1));
            if e == 1 || e == 2 { quad(a, b, s, s + 1) } else { quad(b, a, s + 1, s) }
        }
    }
    PackedInt32Array::from(i.as_slice())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ballerinas_core::form::bodies::terrain::{Parts, Terrain};
    use ballerinas_core::form::inputs::{Inputs, MOST};

    fn land() -> Ground {
        let mut v = [0.0; MOST];
        Terrain::SPECS.iter().zip(&mut v).for_each(|(s, v)| *v = 0.5 * (s.lo + s.hi));
        Ground::new(&Parts::ANY, &v, 1e4, 5)
    }

    /// Four tiles in the form of the coarser one are the coarser one, at each point
    #[test]
    fn a_change_of_tiles_does_not_show() {
        let form = land();
        let old = make(&form, (6, 20, 31), (1, 0.5));
        let w = N + 1;
        for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let new = make(&form, (7, 40 + dx, 62 + dz), (1, 0.5));
            for z in (0..=N).step_by(2) {
                for x in (0..=N).step_by(2) {
                    let i = (z / 2 + dz as usize * N / 2) * w + x / 2 + dx as usize * N / 2;
                    let (a, b) = (new.coarse[z * w + x], (old.at[i], old.normal[i]));
                    assert!((a[0] - b.0.y).abs() < 1e-3 && (a[1] - b.1.x).abs() < 1e-3 && (a[2] - b.1.z).abs() < 1e-3, "{x} {z}");
                }
            }
        }
    }

    /// The new form is complete before the tiles change, and the old one is not yet on its own way
    #[test]
    fn the_distances_agree() {
        let [from, to] = morph(1.0);
        assert!(from < to);
        assert!(to <= 2.0 * NEAR * EARLY, "complete when the coarser tile comes");
        assert!(from > NEAR * EARLY + 2f64.sqrt(), "no point of a tile that splits has started");
    }
}
