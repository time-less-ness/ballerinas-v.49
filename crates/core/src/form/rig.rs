//! How a mesh moves: bones, and a few numbers for each animal.
//!
//! A formula makes one mesh. Each bone knows what it is (a wing, a leg), and `Limbs` says what the animal does now.
//! So 1000 birds are one mesh and 1000 x 8 numbers, and each has its own pose. The graphics card does the same in
//! `limbs` of godot/shaders/skin.gdshader. Change both.

use super::mesh::{Joint, Mesh};
use super::tools::{ss, swing};
use glam::*;

/// What a bone is. The numbers are those of the shader.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Role {
    /// Trunk and all that is fixed to it. `gain`: metres that it heaves for a full beat.
    #[default]
    Body = 0,
    /// The loft from the tail to the head: its front half bends round the chest. `gain`: radians for a peck.
    Neck = 1,
    Head = 2,
    /// `gain`: radians from the middle to the end of a beat
    Wing = 3,
    /// The outer half of a wing with feathers
    Hand = 4,
    Tail = 5,
    /// A leg that stands: the foot stays on the ground. `late`: where it is in the stride.
    Leg = 6,
    /// A leg that hangs behind in flight, and comes down before the landing
    Tucked = 7,
    // ---- walkers (see `stride`). A walker has `Hips` as its first bone; then Neck, Head, Tail and Leg mean
    // what `stride` says, not what they mean for a bird.
    /// The root of a walker, at its hips
    Hips = 8,
    /// Trunk, neck and all that lies on them: each point bends by its place between hips, chest and head
    Spine = 9,
    /// The second, third and last part of a leg: below the thigh (`Leg`)
    Shin = 10,
    Cannon = 11,
    Paw = 12,
    Jaw = 13,
    Ear = 14,
    /// A long nose that bends: a trunk
    Snout = 15,
    /// An arm that does not walk
    Arm = 16,
}

/// What one animal does at this moment: 8 numbers
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Limbs {
    /// Where it is in the beat, or in the stride. One turn is TAU.
    pub phase: f32,
    /// In the air: how strong the beat is; 0 glides. On the ground: half of a stride, for a leg of 1.
    pub power: f32,
    /// Radians that the wings are up
    pub raise: f32,
    /// 0 open wings, 1 closed to the body
    pub fold: f32,
    /// Radians that the head looks to the right
    pub look: f32,
    /// 0 head up, 1 beak on the ground
    pub down: f32,
    /// 1: legs down, tail wide
    pub brake: f32,
    /// 1 is there. From 0 to 1 while it comes; from -0 to -1 while it goes.
    pub there: f32,
}

impl Limbs {
    pub const STILL: Limbs = Limbs { phase: 0.0, power: 0.0, raise: 0.0, fold: 0.0, look: 0.0, down: 0.0, brake: 0.0, there: 1.0 };
}

/// The way down is the working stroke: it is faster
const HASTE: f32 = 0.2;
/// The part of a stride that a foot stands
pub const STANCE: f32 = 0.6;

/// How far a foot is in front (-1 to 1) and over the ground (0 to 1), at a part of the stride from 0 to 1.
/// On the ground it goes back at one speed, so it does not slide. In the air it starts and ends with that speed.
fn foot(x: f32) -> Vec2 {
    if x < STANCE {
        return vec2(1.0 - 2.0 * x / STANCE, 0.0);
    }
    let t = (x - STANCE) / (1.0 - STANCE);
    let m = -2.0 * (1.0 - STANCE) / STANCE;
    let (t2, t3) = (t * t, t * t * t);
    vec2(-(2.0 * t3 - 3.0 * t2 + 1.0) + (t3 - 2.0 * t2 + t) * m + (-2.0 * t3 + 3.0 * t2) + (t3 - t2) * m, (std::f32::consts::PI * t).sin().powi(2))
}

fn about(p: Vec3, at: Vec3, q: Quat) -> Vec3 {
    at + q * (p - at)
}

/// Moves one point and its normal. `u` is the first number of its uv.
pub fn bend(joints: &[Joint], j: usize, mut p: Vec3, mut n: Vec3, u: f32, l: &Limbs) -> (Vec3, Vec3) {
    if joints[0].role == Role::Hips {
        return super::stride::bend(joints, j, p, n, l, 0.0);
    }
    let body = &joints[0];
    let b = &joints[j];
    let mut turn = |p: &mut Vec3, at: Vec3, q: Quat| {
        *p = about(*p, at, q);
        n = q * n;
    };
    // how much a leg takes part in what the trunk does
    let mut trunk = 1.0;
    let mut still = 0.0;
    match b.role {
        Role::Wing | Role::Hand => {
            let wing = if b.role == Role::Hand { &joints[b.parent as usize] } else { b };
            let (x, s) = (l.phase - wing.late, wing.side);
            let open = |a: Vec3, r: f32| wing.turn * Quat::from_axis_angle(a, r) * wing.turn.inverse();
            // on the way up the wing is a little closed: less air pushes it down
            let up = 0.5 + 0.5 * x.cos();
            let lag = 0.35 * wing.gain * l.power * swing(x - 0.9, 0.0);
            let hand = 0.35 * l.fold + 0.30 * l.power * up;
            if b.role == Role::Hand {
                turn(&mut p, b.at, open(Vec3::Y, -s * hand) * open(Vec3::X, -s * lag));
            } else if wing.soft > 0.0 {
                // a wing of skin has no gap at the wrist: it bends
                let out = (p - wing.at).length() / wing.soft;
                turn(&mut p, wing.at, open(Vec3::X, -s * 0.5 * lag * ss(0.3, 1.0, out)));
            }
            turn(&mut p, wing.at, open(Vec3::Z, 0.16 * l.power * x.cos()));
            turn(&mut p, wing.at, open(Vec3::Y, -s * (1.15 * l.fold + 0.14 * l.power * up)));
            turn(&mut p, wing.at, open(Vec3::X, -s * (wing.gain * l.power * swing(x, HASTE) + l.raise)));
        }
        Role::Neck | Role::Head => {
            let neck = if b.role == Role::Head { &joints[b.parent as usize] } else { b };
            let w = if b.role == Role::Head { 1.0 } else { ss(0.5, 1.0, u) };
            if b.role == Role::Head {
                turn(&mut p, b.at, Quat::from_rotation_y(-l.look));
            }
            turn(&mut p, neck.at, Quat::from_rotation_z(-neck.gain * l.down * w));
            still = 0.7 * w;
        }
        Role::Tail => turn(&mut p, b.at, Quat::from_rotation_z(0.5 * l.brake)),
        Role::Tucked => turn(&mut p, b.at, Quat::from_rotation_z(1.75 * l.brake)),
        Role::Leg => {
            let high = b.at.y.max(1e-6);
            let w = (1.0 - p.y / high).clamp(0.0, 1.0);
            let f = foot(((l.phase - b.late) / std::f32::consts::TAU).rem_euclid(1.0));
            let lift = 0.45 * l.power.min(1.0) * f.y;
            // the leg becomes shorter while the foot is up, so the joint in the middle goes back
            p += high * vec3(l.power * f.x * w - lift * 1.2 * w * (1.0 - w), lift * w, 0.0);
            trunk = 1.0 - w;
        }
        _ => {}
    }
    if body.role == Role::Body && body.late > 0.0 {
        // it stands: the trunk leans when it pecks, and goes up and down with each step
        if b.role != Role::Leg {
            turn(&mut p, body.at, Quat::from_rotation_z(-body.soft * l.down));
        }
        p.y += trunk * 0.05 * body.at.y * l.power * (2.0 * l.phase).cos();
    } else {
        // the wings push the body: it goes up while they go down, a little late, because it is heavy
        p.y -= (1.0 - still) * body.gain * l.power * swing(l.phase - 0.5, 0.0);
    }
    (p, n)
}

impl Mesh {
    /// Puts the whole mesh in a pose
    pub fn pose(&mut self, l: &Limbs) {
        self.pose_at(l, 0.0);
    }
    /// The same; `clock` (seconds) moves the small things that a walker does by itself: tail, ears, breath
    pub fn pose_at(&mut self, l: &Limbs, clock: f32) {
        let joints = &self.joints;
        let walker = joints[0].role == Role::Hips;
        for v in &mut self.vertices {
            (v.at, v.normal) = if walker { super::stride::bend(joints, v.joint as usize, v.at, v.normal, l, clock) } else { bend(joints, v.joint as usize, v.at, v.normal, v.uv.x, l) };
        }
    }
    /// How far the neck must turn until the beak is on the ground: 1 for `Limbs::down`
    pub fn fit_peck(&mut self) {
        let Some(neck) = self.joints.iter().position(|j| j.role == Role::Neck) else { return };
        let Some(tip) = self.vertices.iter().filter(|v| self.joints[v.joint as usize].role == Role::Head).max_by(|a, b| a.at.x.total_cmp(&b.at.x)).map(|v| *v) else { return };
        let high = self.joints[0].at.y;
        for k in 1..=40 {
            let s = k as f32 * 0.05;
            (self.joints[neck].gain, self.joints[0].soft) = (1.15 * s, 0.45 * s);
            if bend(&self.joints, tip.joint as usize, tip.at, tip.normal, tip.uv.x, &Limbs { down: 1.0, ..Limbs::STILL }).0.y < 0.06 * high {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_foot_on_the_ground_does_not_slide() {
        let n = 1000;
        let d = 1.0 / n as f32;
        let speed: Vec<f32> = (0..n).map(|k| (foot((k + 1) as f32 * d % 1.0).x - foot(k as f32 * d).x) / d).collect();
        let stand = -2.0 / STANCE;
        assert!((0..(STANCE * n as f32) as usize - 1).all(|k| (speed[k] - stand).abs() < 0.02 && foot(k as f32 * d).y == 0.0));
        assert!(speed.windows(2).all(|w| (w[0] - w[1]).abs() < 0.25), "a jump of the speed");
    }
}
