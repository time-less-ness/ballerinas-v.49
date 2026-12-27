//! Trees and bushes. Each square of the land has its own seed, so a tree is always at its place.
//!
//! A kind has a few meshes, from fine to coarse, and each is drawn many times in one call.

use super::carpet::Foot;
use super::Living;
use crate::render::fade::Bands;
use crate::render::{fill, Paint, Units};
use ballerinas_core::atlas::Thing;
use ballerinas_core::form::bodies::terrain::Ground;
use ballerinas_core::form::pen::Pen;
use ballerinas_core::form::surface::Stuff;
use ballerinas_core::form::tools::{noise_far, ss};
use ballerinas_core::form::Pose;
use ballerinas_core::seed::*;
use glam::{dvec2, DVec2, DVec3};
use godot::classes::geometry_instance_3d::ShadowCastingSetting;
use godot::classes::multi_mesh::TransformFormat;
use godot::classes::{ArrayMesh, MultiMesh, MultiMeshInstance3D, Node3D};
use godot::prelude::*;
use rayon::prelude::*;

/// A layer of plants
pub(super) struct Rule {
    /// The side of a square in metres; one plant at most in each
    pub square: f64,
    /// Each mesh is for up to this distance
    pub bands: Bands<3>,
    /// One pixel of each mesh in metres, for a plant of reach 1 m
    pub detail: [f32; 3],
    /// Chance in a dense place
    pub most: f64,
    /// How much it likes a place, 0 to 1: (woods there, place, seed of the layer)
    pub likes: fn(f64, DVec2, u64) -> f64,
    /// How far the wind moves its top
    pub sway: f32,
}

// Few faces: a far tree is a trunk and a few clumps of leaves. Woods go on to 2 km, so no edge of the plants shows.
const TREES: Rule = Rule { square: 11.0, bands: Bands([40.0, 200.0, 2000.0]), detail: [0.006, 0.024, 0.25], most: 0.75, likes: |w, _, _| w, sway: 0.0022 };
/// Bushes grow most at the edge of the woods, few in deep shade
const BUSHES: Rule = Rule { square: 3.6, bands: Bands([14.0, 60.0, 300.0]), detail: [0.015, 0.05, 0.25], most: 0.5, likes: |w, _, _| 0.3 + 2.4 * w * (1.0 - w), sway: 0.0022 };

/// Small plants: formula, reach in metres, kinds, and the dryness of the lands where they live (`Living::dry`)
pub const SMALL: [(&str, std::ops::Range<f32>, usize, std::ops::RangeInclusive<f64>); 5] =
    [("GRASS", 0.15..1.6, 3, 0.0..=1.0), ("FROND", 0.25..9.0, 3, 0.0..=0.6), ("SUCCULENT", 0.15..6.0, 2, 0.5..=1.0), ("FLOWER", 0.05..1.2, 3, 0.0..=0.85), ("FUNGUS", 0.05..2.0, 2, 0.0..=0.5)];
/// Their layers: tufts in the open, ferns under trees, cacti in the open, flowers in meadow patches, fungi in
/// patches under trees
const SMALL_RULES: [Rule; 5] = [
    Rule { square: 2.0, bands: Bands([10.0, 35.0, 120.0]), detail: [0.02, 0.06, 0.25], most: 0.7, likes: |w, p, own| (1.0 - 0.8 * w) * patch(p, own, 30.0), sway: 0.015 },
    Rule { square: 4.5, bands: Bands([15.0, 60.0, 250.0]), detail: [0.015, 0.05, 0.25], most: 0.45, likes: |w, p, own| (0.2 + 0.8 * w) * patch(p, own, 50.0), sway: 0.006 },
    Rule { square: 5.0, bands: Bands([20.0, 80.0, 400.0]), detail: [0.015, 0.05, 0.25], most: 0.4, likes: |w, p, own| (1.0 - w) * patch(p, own, 60.0), sway: 0.0 },
    Rule { square: 1.5, bands: Bands([8.0, 25.0, 80.0]), detail: [0.02, 0.06, 0.3], most: 0.8, likes: |w, p, own| (1.0 - w) * patch(p, own, 15.0).powi(2), sway: 0.02 },
    Rule { square: 3.0, bands: Bands([8.0, 30.0, 100.0]), detail: [0.02, 0.06, 0.3], most: 0.5, likes: |w, p, own| w * patch(p, own, 12.0).powi(2), sway: 0.0 },
];
/// Reeds at the shore of a lake: dense, in the band from a little under the water to a little over it
const SHORE: Rule = Rule { square: 1.6, bands: Bands([12.0, 40.0, 160.0]), detail: [0.02, 0.06, 0.25], most: 0.85, likes: |_, p, own| 0.35 + 0.65 * patch(p, own, 9.0), sway: 0.012 };
/// The number of the layer of reeds
const SHORE_LAYER: usize = 7;
/// Choose the plants again after so many metres
const STEP: f64 = 5.0;

pub(super) struct Kind {
    /// One for each step of detail
    pub many: [Gd<MultiMesh>; 3],
    pub triangles: [usize; 3],
    /// Metres
    reach: f64,
    /// The mean colour of its leaves, if it has any
    leaf: Option<Vector3>,
    hash: u64,
}

struct Layer {
    rule: Rule,
    kinds: Vec<Kind>,
    /// How dense the woods are, 0 to 1 (`woods`)
    thick: f64,
}

pub struct Plants {
    form: Ground,
    seed: u64,
    /// No plant hides the first look
    start: DVec2,
    layers: Vec<Layer>,
    /// The leaf colour of each kind of tree
    leaves: Vec<Vector3>,
    /// Where the eyes were at the last choice
    last: Option<DVec3>,
    /// Near trees and bushes, new at each choice (carpet.rs: shade at their feet)
    pub feet: Option<Vec<Foot>>,
    /// The trees, new at each choice (vines.rs: vines on them)
    pub trees: Option<Vec<Tree>>,
}

/// A tree that stands: its kind, its place on the land, its transform for Godot, and how far it is
pub struct Tree {
    pub kind: usize,
    pub at: DVec2,
    pub put: Transform3D,
    pub away: f64,
}

struct Put {
    kind: usize,
    foot: Foot,
    away: f64,
    at: Transform3D,
}

impl Plants {
    /// `ground`: the colour of the ground where plants stand. `thick`: how dense the trees and the other plants are.
    pub fn new(parent: &mut Gd<Node3D>, living: &Living, paint: &Paint, form: Ground, seed: u64, start: DVec2, ground: Vector3, thick: [f64; 2]) -> Self {
        let layers = [(TREES, &living.trees), (BUSHES, &living.bushes)].into_iter().chain(SMALL_RULES.into_iter().zip(&living.small)).chain([(SHORE, &living.reeds)])
            .enumerate()
            .map(|(n, (mut rule, things))| {
                // a dry land has fewer tufts and flowers, and more cacti
                rule.most *= [1.0, 1.0, 1.25 - living.dry, 1.0, 0.5 + living.dry, 1.0 - 0.5 * living.dry, 1.0, 1.0][n];
                let thick = thick[n.min(1)];
                let kinds = things.iter().map(|t| kind(parent, t, &rule, paint, ground)).collect();
                Layer { rule, kinds, thick }
            })
            .collect::<Vec<Layer>>();
        let leaves = layers[0].kinds.iter().filter_map(|k| k.leaf).collect();
        Plants { form, seed, start, layers, leaves, last: None, feet: None, trees: None }
    }
    /// The anchor moved: all must be placed again
    pub fn forget(&mut self) {
        self.last = None;
    }
    /// The mean colour of the leaves of the trees
    pub fn canopy(&self) -> Option<Vector3> {
        let c: Vec<Vector3> = self.leaves.iter().copied().collect();
        (!c.is_empty()).then(|| c.iter().fold(Vector3::ZERO, |a, b| a + *b) / c.len() as f32)
    }
    pub fn triangles(&self) -> usize {
        self.layers.iter().flat_map(|l| &l.kinds).flat_map(|k| k.many.iter().zip(k.triangles)).map(|(m, t)| m.get_instance_count() as usize * t).sum()
    }

    /// `eye` is the height of the eyes, `over` the same over the ground
    pub fn update(&mut self, at: DVec2, eye: f32, over: f32, anchor: DVec2) {
        let step = STEP.max(over as f64 * 0.1);
        let now = at.extend(eye as f64);
        // choose again before a plant that is not in the list can show
        if self.last.is_some_and(|l| l.distance(now) < step) {
            return;
        }
        self.last = Some(now);
        let slack = step * 1.5;
        let mut feet = vec![];
        let wood_thick = self.layers[0].thick;
        for (n, layer) in self.layers.iter_mut().enumerate() {
            let (rule, form, thick) = (&layer.rule, &self.form, layer.thick);
            let shore = form.sea().map_or(f32::MIN, |s| s + 1.2);
            if layer.kinds.is_empty() {
                continue;
            }
            let own = layer_seed(self.seed, n);
            let trees = layer_seed(self.seed, 0);
            let r = ((rule.bands.far() + slack) / rule.square) as i64 + 1;
            let c = (at / rule.square).floor();
            let hashes: Vec<u64> = layer.kinds.iter().map(|k| k.hash).collect();
            let reach: Vec<f64> = layer.kinds.iter().map(|k| k.reach).collect();
            let start = self.start;
            let all: Vec<Put> = (-r..=r).into_par_iter()
                .flat_map_iter(|x| (-r..=r).map(move |z| (x, z)))
                .filter_map(|(x, z)| {
                    let (x, z) = (c.x as i64 + x, c.y as i64 + z);
                    let mut lot = Rng::new(seed(&[own, x as u64, z as u64]), 1);
                    let mut u = || u01(lot.next());
                    let p = dvec2(x as f64 + u(), z as f64 + u()) * rule.square;
                    if p.distance(at) > rule.bands.far() + slack || n == SHORE_LAYER && form.lakes.water(p).is_none() {
                        return None;
                    }
                    // woods and clearings; the trees already have their thickness in `wood`
                    let wood = woods(p, trees, wood_thick);
                    if u() > rule.most * (rule.likes)(wood, p, own) * if n == 0 { 1.0 } else { thick } {
                        return None;
                    }
                    // near the eyes the ground is fine: a plant must stand on it, not over it
                    let fine = if p.distance(at) < 120.0 { 0.1 } else { 0.6 };
                    let h = |d: DVec2| form.height(p + d, fine);
                    let y = h(DVec2::ZERO);
                    if y < shore {
                        return None;
                    }
                    // a lake: reeds only at its edge, the others only on dry ground
                    let lake = form.lakes.water(p);
                    if if n == SHORE_LAYER { lake.is_none_or(|l| y < l - 0.5 || y > l + 0.6) } else { lake.is_some_and(|l| y < l + 0.3) } {
                        return None;
                    }
                    let slope = ((h(DVec2::X) - y).powi(2) + (h(DVec2::Y) - y).powi(2)).sqrt();
                    if slope as f64 > 0.35 + 0.4 * u() {
                        return None;
                    }
                    // a kind grows in groups: each has a field of patches, and the highest field wins
                    let one = lot_of(seed(&[own, x as u64, z as u64]), 1);
                    let kind = (0..hashes.len()).max_by(|a, b| {
                        let l = |k: usize| noise_far((p * 0.011).extend(0.0), hashes[k] as u32) as f64 + 0.35 * lot_of(seed(&[own, x as u64, z as u64]), hashes[k]);
                        l(*a).total_cmp(&l(*b))
                    })?;
                    // large ones need more room, and none stands before the first look
                    if u() > (rule.square / (1.3 * reach[kind])).powi(2) || p.distance(start) < 4.0 + 3.0 * reach[kind].min(9.0) {
                        return None;
                    }
                    // young trees at the edge of the woods and in clearings, old ones deep inside
                    let young = if n == 0 { 0.55 + 0.5 * ss(0.1, 0.8, wood as f32) } else { 1.0 };
                    let (turn, size) = (u() as f32 * std::f32::consts::TAU, (0.65 + 0.5 * one as f32) * young);
                    let q = (p - anchor).as_vec2();
                    // on a slope the foot goes deeper, so no side of it is over the ground
                    let y = y - 0.05 - slope * 0.25 * (reach[kind] as f32 * size).min(3.0);
                    let away = (p - at).length().hypot((y - eye) as f64);
                    // the foot goes into the ground (y has the slope in it); a bush a little deeper, so its lowest leaves touch it
                    let r = reach[kind] as f32 * size;
                    let (down, foot) = if n == 0 { (0.0, Foot { at: p, radius: 0.7 + 0.12 * r, dark: 0.75 }) } else { (0.08 * r, Foot { at: p, radius: 0.3 + 0.9 * r, dark: 0.8 }) };
                    Some(Put { kind, foot, away, at: Transform3D::new(Basis::from_axis_angle(Vector3::UP, turn).scaled(Vector3::ONE * size), Vector3::new(q.x, y - down, q.y)) })
                })
                .collect();
            feet.extend(all.iter().filter(|p| p.away < 110.0).map(|p| p.foot));
            if n == 0 {
                self.trees = Some(all.iter().map(|p| Tree { kind: p.kind, at: p.foot.at, put: p.at, away: p.away }).collect());
            }
            for (k, kind) in layer.kinds.iter_mut().enumerate() {
                for (s, m) in kind.many.iter_mut().enumerate() {
                    let rows: Vec<f32> = all.iter().filter(|p| p.kind == k && rule.bands.shown(p.away, slack).any(|b| b == s)).flat_map(|p| matrix(&p.at)).collect();
                    m.set_instance_count(rows.len() as i32 / 12);
                    if !rows.is_empty() {
                        m.set_buffer(&PackedFloat32Array::from(rows.as_slice()));
                    }
                }
            }
        }
        self.feet = Some(feet);
    }
}

/// How much of a place is woods, 0 to 1, for a layer with this seed. The ground has the same, so far woods are
/// a colour on the ground where the trees end (ground.gdshader). `thick` (0 to 1, from the biome): 0 a few
/// trees in groups, 0.5 woods and clearings, 1 nearly all woods.
pub fn woods(p: DVec2, own: u64, thick: f64) -> f64 {
    let wood = noise_far((p * 0.006).extend(0.0), own as u32) + 0.5 * noise_far((p * 0.03).extend(1.0), own as u32);
    let shift = (thick as f32 - 0.5) * 1.1;
    (ss(-0.30, 0.45, wood + shift) * (0.15 + 0.85 * ss(0.0, 0.3, thick as f32))) as f64
}

/// Patches of a kind, 0 to 1, about `size` metres wide
fn patch(p: DVec2, own: u64, size: f64) -> f64 {
    ss(-0.15, 0.35, noise_far((p / size).extend(2.0), own as u32 ^ 77)) as f64
}

/// The seed of a layer of plants
pub fn layer_seed(land: u64, n: usize) -> u64 {
    seed(&[land, n as u64])
}

fn lot_of(s: u64, h: u64) -> f64 {
    u01(seed(&[s, h]))
}

/// A transform in the order of the buffer of a MultiMesh
pub fn matrix(t: &Transform3D) -> [f32; 12] {
    let (r, o) = (&t.basis.rows, t.origin);
    [r[0].x, r[0].y, r[0].z, o.x, r[1].x, r[1].y, r[1].z, o.y, r[2].x, r[2].y, r[2].z, o.z]
}

/// A MultiMesh with its node
pub fn many(parent: &mut Gd<Node3D>, mesh: &Gd<ArrayMesh>, shadow: bool) -> Gd<MultiMesh> {
    let mut m = MultiMesh::new_gd();
    m.set_transform_format(TransformFormat::TRANSFORM_3D);
    m.set_mesh(mesh);
    let mut node = MultiMeshInstance3D::new_alloc();
    node.set_multimesh(&m);
    node.set_cast_shadows_setting(if shadow { ShadowCastingSetting::ON } else { ShadowCastingSetting::OFF });
    parent.add_child(&node);
    m
}

pub(super) fn kind(parent: &mut Gd<Node3D>, thing: &Thing, rule: &Rule, paint: &Paint, ground: Vector3) -> Kind {
    let reach = thing.reach();
    let made: Vec<Pen> = rule.detail.par_iter().map(|d| {
        let mut pen = Pen::new(d * reach);
        thing.build(Pose::Rest, &mut pen);
        pen
    }).collect();
    let mut triangles = [0; 3];
    let many = std::array::from_fn(|k| {
        let mut mesh = ArrayMesh::new_gd();
        fill(&mut mesh, &made[k].mesh, Units(1.0));
        triangles[k] = made[k].mesh.triangles();
        if triangles[k] > 0 {
            let mut look = paint.material(&made[k].mesh, Units(1.0));
            look.set_shader_parameter("sway", &(rule.sway / reach).to_variant());
            // the foot of the plant goes into the ground with no line
            look.set_shader_parameter("touch", &(0.06 * reach).max(0.04).to_variant());
            look.set_shader_parameter("ground_colour", &ground.to_variant());
            rule.bands.set(k, &mut look);
            look.set_shader_parameter("holes", &((k == 0) as i32 as f32).to_variant());
            mesh.surface_set_material(0, &look);
        }
        self::many(parent, &mesh, k < 2)
    });
    let crowns: Vec<_> = made[2].mesh.skins.iter().filter(|s| s.stuff == Stuff::Crown).map(|s| s.base).collect();
    let leaf = (!crowns.is_empty()).then(|| { let c = crowns.iter().sum::<glam::Vec3>() / crowns.len() as f32; Vector3::new(c.x, c.y, c.z) });
    Kind { many, triangles, hash: thing.entry.plan.item, reach: reach as f64, leaf }
}
