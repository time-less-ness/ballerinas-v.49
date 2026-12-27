//! Vines on the trees: ivy up a trunk, curtains and lianas from a crown. A vine has no place of its own: it
//! takes the place of a tree (plants.rs `Tree`), and its mesh is scaled to the trunk or to the crown of that tree.
//!
//! Wet and warm woods have the most. A climber needs some rain; a hanger needs much.

use super::plants::{kind, Kind, Rule, Tree};
use crate::render::fade::Bands;
use crate::render::Paint;
use ballerinas_core::atlas::Thing;
use ballerinas_core::biome::Biome;
use ballerinas_core::form::bodies::tree::Tree as TreeInputs;
use ballerinas_core::form::bodies::vine::{Habit, POST, RING};
use ballerinas_core::form::inputs::Inputs;
use ballerinas_core::form::tools::ss;
use ballerinas_core::form::Make;
use ballerinas_core::seed::*;
use godot::classes::Node3D;
use godot::prelude::*;

/// Vines show to here; past it the crown hides them
const RULE: Rule = Rule { square: 0.0, bands: Bands([40.0, 140.0, 400.0]), detail: [0.006, 0.02, 0.08], most: 0.0, likes: |_, _, _| 0.0, sway: 0.0033 };

struct Vine {
    kind: Kind,
    habit: Habit,
    /// Metres: the length of the mesh
    long: f32,
}

/// The parts of a tree kind that a vine holds, in metres, for a tree of scale 1
#[derive(Clone, Copy)]
struct Shape {
    trunk: f32,
    /// Where the trunk forks: a climber goes to here
    fork: f32,
    crown: f32,
}

pub struct Vines {
    vines: Vec<Vine>,
    shapes: Vec<Shape>,
    seed: u64,
    /// Chance for each tree: of a climber, of a hanger
    chance: [f64; 2],
}

impl Vines {
    pub fn new(parent: &mut Gd<Node3D>, vines: &[Thing], trees: &[Thing], biome: &Biome, paint: &Paint, ground: Vector3, seed: u64) -> Self {
        let wet = biome.wet as f64;
        let warm = biome.warm as f64;
        let green = (biome.green * (1.0 - biome.ice)) as f64;
        let chance = [0.55 * ss(0.35, 0.7, wet as f32) as f64 * green, 0.6 * ss(0.55, 0.85, wet as f32) as f64 * ss(0.3, 0.6, warm as f32) as f64 * green];
        let mut out: Vec<Vine> = vec![];
        for t in vines {
            let Make::Vine(p) = &t.entry.recipe().make else { continue };
            let habit = p.habit(t.entry.who(&t.world, t.me).kind);
            let slot = match habit { Habit::Climb => 0, Habit::Hang => 1, _ => continue };
            // one of each, and none where it cannot live
            if chance[slot] < 0.02 || out.iter().any(|v| v.habit == habit) {
                continue;
            }
            let long = t.entry.recipe().make.reach(&t.values, t.entry.level()) * 2.0 / match habit { Habit::Hang => 1.0 + RING, _ => 1.0 };
            out.push(Vine { kind: kind(parent, t, &RULE, paint, ground), habit, long });
        }
        let shapes = trees.iter().map(|t| {
            let f = TreeInputs::read(&t.values);
            let high = f.height * t.entry.level();
            Shape { trunk: high * f.trunk * 0.5, fork: high * f.bare.clamp(0.25, 0.6), crown: high * f.crown_width.clamp(0.4, 1.2) * 0.32 }
        }).collect();
        Vines { vines: out, shapes, seed: seed ^ text_hash("vines"), chance }
    }
    pub fn triangles(&self) -> usize {
        self.vines.iter().flat_map(|v| v.kind.many.iter().zip(v.kind.triangles)).map(|(m, t)| m.get_instance_count() as usize * t).sum()
    }

    /// The trees moved: put the vines on them again
    pub fn update(&mut self, trees: &[Tree]) {
        if self.vines.is_empty() {
            return;
        }
        let slack = 7.5;
        let mut rows: Vec<[Vec<f32>; 3]> = self.vines.iter().map(|_| Default::default()).collect();
        for t in trees.iter().filter(|t| t.away < RULE.bands.far() + slack) {
            let Some(shape) = self.shapes.get(t.kind) else { continue };
            // the same tree has the same vine each time
            let lot = u01(seed(&[self.seed, t.at.x.to_bits(), t.at.y.to_bits()]));
            let turn = (lot * 977.0).fract() as f32 * std::f32::consts::TAU;
            let Some(k) = self.vines.iter().position(|v| {
                let c = self.chance[(v.habit == Habit::Hang) as usize];
                if v.habit == Habit::Climb { lot < c } else { lot > 1.0 - c }
            }) else { continue };
            let v = &self.vines[k];
            let size = t.put.basis.col_b().length();
            // up the trunk to the fork, or down from the low part of the crown
            let (wide, high) = match v.habit {
                Habit::Climb => (shape.trunk * size * 1.12 / (POST * v.long), shape.fork * size / v.long),
                _ => (shape.crown * size / (RING * v.long), (shape.fork * 1.25) * size / v.long),
            };
            let wide = wide.clamp(0.35 * high, 2.5 * high);
            let put = Transform3D::new(Basis::from_axis_angle(Vector3::UP, turn).scaled(Vector3::new(wide, high, wide)), t.put.origin);
            for b in RULE.bands.shown(t.away, slack) {
                rows[k][b].extend(super::plants::matrix(&put));
            }
        }
        for (v, rows) in self.vines.iter_mut().zip(rows) {
            for (m, r) in v.kind.many.iter_mut().zip(rows) {
                m.set_instance_count(r.len() as i32 / 12);
                if !r.is_empty() {
                    m.set_buffer(&PackedFloat32Array::from(r.as_slice()));
                }
            }
        }
    }
}
