//! How a walker moves: a spine that bends, legs that step, a neck that grazes, a tail, a jaw, ears and a trunk.
//!
//! The pose is the 8 numbers of `Limbs`, read in another way (`Walk`). The bones keep the rest: where the joints
//! are, when each leg steps in each gait, and how far each part goes. Then 1000 deer are one mesh and 1000 x 8
//! numbers. The graphics card does the same in `walker` of godot/shaders/skin.gdshader. Change both.
//!
//! The bones of a walker, in this order:
//!
//! | # | Role | at | side, gain, late, soft | turn, more |
//! |---|---|---|---|---|
//! | 0 | Hips | the hips | sit drop, rear angle, bob, lie drop | |
//! | 1 | Spine | middle of the back | -, -, arch, bend | more: the shoulders |
//! | 2 | Neck | root of the neck | -, graze angle, -, raise for `act` | more: back of the head |
//! | 3 | Head | back of the head | | |
//! | 4 | Tail | root of the tail | -, swing, raise for `act`, stiff | more: the tip |
//! | | Leg, Shin, Cannon, Paw | hip, knee, hock, fetlock | side, front (1) or back (0), walk, lift | more: trot, gallop, bound |
//! | | Jaw, Ear, Snout, Arm | the root | side, gain for `act`, late, - | Snout more: the tip |
//!
//! All numbers in side, gain, late, soft and turn are angles or parts; lengths come from the places, so a mesh
//! in any unit moves in the same way.

use super::mesh::Joint;
use super::rig::{Limbs, Role};
use super::tools::{lerp, ss};
use glam::*;
use std::f32::consts::{PI, TAU};

/// The part of a stride that a foot stands on the ground, for walk, trot, gallop and bound
pub const DUTY: [f32; 4] = [0.68, 0.5, 0.36, 0.3];

/// The pose of a walker: the same 8 numbers as `Limbs`
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Walk {
    /// Where it is in the stride: one turn is TAU
    pub phase: f32,
    /// Half of a stride, for a hip height of 1
    pub power: f32,
    /// 0 walk, 1 trot (or run on two legs), 2 gallop, 3 bound or hop. Between two: a mix.
    pub gait: f32,
    /// 0 stands, 1 lies down, -1 sits or rears up
    pub rest: f32,
    /// Radians to the right
    pub look: f32,
    /// 0 head up, 1 mouth on the ground
    pub down: f32,
    /// Its own movement, 0 to 1: howl, trunk up ... (the gains of the bones say what)
    pub act: f32,
    pub there: f32,
}

impl Walk {
    pub const STILL: Walk = Walk { phase: 0.0, power: 0.0, gait: 0.0, rest: 0.0, look: 0.0, down: 0.0, act: 0.0, there: 1.0 };
    pub fn limbs(&self) -> Limbs {
        Limbs { phase: self.phase, power: self.power, raise: self.gait, fold: self.rest, look: self.look, down: self.down, brake: self.act, there: self.there }
    }
    pub fn of(l: &Limbs) -> Walk {
        Walk { phase: l.phase, power: l.power, gait: l.raise, rest: l.fold, look: l.look, down: l.down, act: l.brake, there: l.there }
    }
}

/// From the table of 4 gaits, for a gait between them
pub fn mix4(v: [f32; 4], gait: f32) -> f32 {
    let g = gait.clamp(0.0, 3.0);
    let k = (g as usize).min(2);
    lerp(v[k], v[k + 1], g - k as f32)
}

pub fn duty(gait: f32) -> f32 {
    mix4(DUTY, gait)
}

/// When each leg steps, as a part of the stride, in walk, trot, gallop and bound. `pair` counts from the back,
/// `side` is -1 left, 1 right, 0 for the odd leg in the middle.
pub fn lates(legs: usize, pair: usize, side: f32, upright: bool) -> [f32; 4] {
    let pairs = legs.div_ceil(2).max(1);
    let right = (side > 0.0) as i32 as f32;
    if side == 0.0 {
        // three legs turn by thirds: the odd one is the third
        return [0.67, 0.67, 0.67, 0.0];
    }
    match pairs {
        // two legs: walk and run step in turn, a hop is both at once
        1 => [0.5 * right, 0.5 * right, 0.5 * right, 0.0],
        2 => {
            let front = pair == 1;
            if upright && legs == 4 {
                // two legs and two arms that also walk: as a walk
                return [0.5 * right + 0.25 * front as i32 as f32; 4];
            }
            // walk: left hind, left fore, right hind, right fore. Trot: the diagonals. Gallop: hinds, then fores.
            match (front, right > 0.0) {
                (false, false) => [0.0, 0.0, 0.0, 0.0],
                (true, false) => [0.25, 0.5, 0.55, 0.5],
                (false, true) => [0.5, 0.5, 0.1, 0.06],
                (true, true) => [0.75, 1.0, 0.66, 0.56],
            }
        }
        _ => {
            // more legs: a wave from back to front when it walks, two sets in turn (tripods) when it runs
            let k = pair as f32 / (pairs - 1) as f32;
            let odd = (pair % 2) as f32;
            let walk = 0.5 * right + 0.45 * k;
            let set = 0.5 * ((odd + right) % 2.0);
            [walk, set, set, set]
        }
    }
}

/// How far a foot is in front (-1 to 1) and over the ground (0 to 1), at a part of the stride. On the ground it
/// goes back at one speed, so it does not slide; in the air it starts and ends at that speed.
pub fn foot(x: f32, duty: f32) -> Vec2 {
    if x < duty {
        return vec2(1.0 - 2.0 * x / duty, 0.0);
    }
    let t = (x - duty) / (1.0 - duty);
    let m = -2.0 * (1.0 - duty) / duty;
    let (t2, t3) = (t * t, t * t * t);
    vec2(-(2.0 * t3 - 3.0 * t2 + 1.0) + (t3 - 2.0 * t2 + t) * m + (-2.0 * t3 + 3.0 * t2) + (t3 - t2) * m, (PI * t).sin().powi(2))
}

/// A turn and a move: p -> q p + t
#[derive(Clone, Copy, Debug)]
struct Frame {
    q: Quat,
    t: Vec3,
}

impl Frame {
    /// A turn round the point c
    fn about(c: Vec3, q: Quat) -> Frame {
        Frame { q, t: c - q * c }
    }
    fn at(&self, p: Vec3) -> Vec3 {
        self.q * p + self.t
    }
    /// First `o`, then self
    fn then(&self, o: &Frame) -> Frame {
        Frame { q: self.q * o.q, t: self.q * o.t + self.t }
    }
}

fn rz(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}
fn ry(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}

/// 0 to 1: where p is on the line from a to b
fn along(p: Vec3, a: Vec3, b: Vec3) -> f32 {
    let d = b - a;
    ((p - a).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0)
}

/// A small pulse now and then, from the clock: an ear that flicks, a tail that swishes
fn pulse(t: f32, every: f32) -> f32 {
    let x = (t / every).fract();
    ss(0.0, 0.04, x) * (1.0 - ss(0.04, 0.12, x))
}

/// Everything that the bones of the trunk do, for one pose
struct Body {
    body: Frame,
    /// Angles of the chest round the middle of the back, and of the neck round its root
    yaw: f32,
    arch: f32,
    look: f32,
    nod: f32,
}

impl Body {
    fn new(joints: &[Joint], w: &Walk, clock: f32) -> Body {
        let (hips, spine, neck) = (&joints[0], &joints[1], &joints[2]);
        let (lie, up) = (w.rest.max(0.0), (-w.rest).max(0.0));
        let high = hips.at.y.max(1e-6);
        let gallop = ss(1.5, 2.5, w.gait);
        // up and down with each step: twice in a stride when it walks or trots, once when it gallops
        let wave = lerp(0.5 * (2.0 * w.phase).cos(), (w.phase - 0.75 * PI).cos(), gallop);
        let breath = 0.004 * (clock * 1.7).sin();
        let lift = hips.late * high * w.power.min(1.2) * wave - (lie * hips.soft + up * hips.side) * high + breath * high;
        let body = Frame { q: Quat::IDENTITY, t: vec3(0.0, lift, 0.0) }.then(&Frame::about(hips.at, rz(up * hips.gain)));
        Body {
            body,
            yaw: -spine.soft * w.look,
            arch: spine.late * gallop * w.power.min(1.0) * (w.phase + 0.3).sin(),
            look: w.look,
            nod: -w.down * neck.gain + w.act * neck.soft + 0.25 * lie * neck.gain + 0.02 * (clock * 0.9).sin() - 0.1 * up * neck.soft.abs(),
        }
    }
    /// The frame of a point of the front half: `wc` of the chest, `wn` of the neck, `wh` of the head
    fn front(&self, joints: &[Joint], wc: f32, wn: f32, wh: f32) -> Frame {
        let (spine, neck, head) = (&joints[1], &joints[2], &joints[3]);
        let chest = Frame::about(spine.at, ry(self.yaw * wc) * rz(self.arch * wc));
        let turn = self.look - self.yaw;
        let n = Frame::about(neck.at, ry(-0.6 * turn * wn) * rz(self.nod * wn));
        let h = Frame::about(head.at, ry(-0.4 * turn * wh));
        self.body.then(&chest).then(&n).then(&h)
    }
}

/// The bones of the walker from the leg bone r: hip, knee, hock, fetlock
fn leg_of(joints: &[Joint], mut j: usize) -> usize {
    for _ in 0..3 {
        if joints[j].role == Role::Leg {
            break;
        }
        j = joints[j].parent as usize;
    }
    j
}

fn cross2(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}
fn cmul(a: Vec2, b: Vec2) -> Vec2 {
    vec2(a.x * b.x - a.y * b.y, a.x * b.y + a.y * b.x)
}

/// The new places of hip, knee, hock and fetlock, the turns of the three parts, and the turn of the foot
fn leg(joints: &[Joint], r: usize, w: &Walk, b: &Body) -> ([Vec3; 4], [Quat; 4]) {
    let thigh = &joints[r];
    let [h, k, a, f] = [0, 1, 2, 3].map(|i| joints[r + i].at);
    let high = joints[0].at.y.max(1e-6);
    let front = thigh.gain > 0.5;
    let parent = if front { b.front(joints, 1.0, 0.0, 0.0) } else { b.body };
    let (lie, up) = (w.rest.max(0.0), (-w.rest).max(0.0));
    // where the foot wants to be, on the ground
    let late = mix4([thigh.late, thigh.more.x, thigh.more.y, thigh.more.z], w.gait);
    let x = (w.phase / TAU - late).rem_euclid(1.0);
    let s = foot(x, duty(w.gait));
    let lift = s.y * high * thigh.soft * (1.6 * w.power).clamp(0.0, 1.0) * (1.0 + 0.5 * ss(1.0, 2.5, w.gait));
    let mut to = f + vec3(s.x * w.power * high, lift, 0.0);
    // lying, the feet go under the body; rearing, the fore feet fold up
    let under = vec3(h.x + if front { -0.1 } else { 0.25 } * high, f.y + 0.15 * high * lie, f.z * 0.85);
    to = to.lerp(under, lie);
    // a full rear lifts the fore feet; a sit keeps them on the ground
    let fold = up * ss(0.7, 1.1, joints[0].gain);
    if front {
        to = to.lerp(parent.at(f + vec3(-0.15 * high, 0.55 * high, 0.0)), fold);
    }
    let hip = parent.at(h);
    let d3 = parent.q.inverse() * (to - hip);
    let d = d3.xy();
    // two parts and a third that stays parallel to the first: m is the first and the third as one
    let (e1, e2, e3) = ((k - h).xy(), (a - k).xy(), (f - a).xy());
    let (l1, l2, l3) = (e1.length().max(1e-6), e2.length().max(1e-6), e3.length());
    let c0 = e3.y.atan2(e3.x) - e1.y.atan2(e1.x);
    let m = vec2(l1 + l3 * c0.cos(), l3 * c0.sin());
    let (la, lb) = (m.length().max(1e-6), l2);
    let sign = cross2(cmul(m, e1 / l1), e2).signum();
    let far = d.length().min((la + lb) * 0.999).max((la - lb).abs() * 1.001 + 1e-6);
    let cos_a = ((la * la + far * far - lb * lb) / (2.0 * la * far)).clamp(-1.0, 1.0);
    let base = d.y.atan2(d.x);
    let v1 = base - sign * cos_a.acos();
    let t1 = v1 - m.y.atan2(m.x);
    let dir = d.normalize_or(Vec2::NEG_Y) * far;
    let v2 = dir - Vec2::from_angle(v1) * la;
    let t2 = v2.y.atan2(v2.x);
    let (q1, q2) = (rz(t1 - e1.y.atan2(e1.x)), rz(t2 - e2.y.atan2(e2.x)));
    let (p1, p2) = (parent.q * q1, parent.q * q2);
    let knee = hip + p1 * (k - h);
    let hock = knee + p2 * (a - k);
    let ankle = hock + p1 * (f - a);
    // the foot stays flat while it stands, and curls back in the air
    let paw = joints[r + 3].gain;
    let qf = rz(-paw * s.y * (1.6 * w.power).min(1.0) - 1.2 * lie * paw) * if front { Quat::IDENTITY.slerp(parent.q, fold) } else { Quat::IDENTITY };
    ([hip, knee, hock, ankle], [p1, p2, p1, qf])
}

/// Moves one point and its normal. `clock` in seconds.
pub fn bend(joints: &[Joint], j: usize, p: Vec3, n: Vec3, l: &Limbs, clock: f32) -> (Vec3, Vec3) {
    let w = Walk::of(l);
    let me = &joints[j];
    let b = Body::new(joints, &w, clock);
    let local = |f: Frame| (f.at(p), f.q * n);
    match me.role {
        Role::Leg | Role::Shin | Role::Cannon | Role::Paw => {
            let r = leg_of(joints, j);
            let (at, q) = leg(joints, r, &w, &b);
            let i = (j - r).min(3);
            (at[i] + q[i] * (p - joints[r + i].at), q[i] * n)
        }
        Role::Spine => {
            let (hips, spine, neck, head) = (&joints[0], &joints[1], &joints[2], &joints[3]);
            let wc = ss(0.0, 1.0, along(p, hips.at, spine.more));
            let wn = ss(0.0, 1.0, along(p, spine.more, neck.more));
            local(b.front(joints, wc, wn, ss(0.6, 1.0, along(p, neck.at, head.at))))
        }
        Role::Neck | Role::Head => local(b.front(joints, 1.0, 1.0, 1.0)),
        Role::Jaw => {
            let chew = w.down * 0.07 * (0.5 + 0.5 * (clock * 7.0).sin());
            local(b.front(joints, 1.0, 1.0, 1.0).then(&Frame::about(me.at, rz(-(me.gain * w.act + chew)))))
        }
        Role::Ear => {
            let flick = me.late * pulse(clock + me.side * 1.3 + me.at.x * 7.0, 3.7) - me.gain * w.act;
            local(b.front(joints, 1.0, 1.0, 1.0).then(&Frame::about(me.at, Quat::from_rotation_x(me.side * flick))))
        }
        Role::Snout => {
            let k = along(p, me.at, me.more);
            let curl = me.gain * w.act + 0.15 * (clock * 0.8).sin() + 0.25 * w.down;
            let side = 0.2 * (clock * 0.55 + 1.0).sin() * (1.0 - w.act);
            local(b.front(joints, 1.0, 1.0, 1.0).then(&Frame::about(me.at, ry(side * k) * rz(curl * k * k))))
        }
        Role::Tail => {
            let k = along(p, me.at, me.more);
            let loose = 1.0 - me.soft;
            let swing = me.gain * loose * (0.5 * w.power.min(1.0) * w.phase.sin() + 0.35 * pulse(clock + 0.7, 2.9) * (clock * 9.0).sin() + 0.1 * (clock * 0.8).sin());
            let raise = me.late * w.act + 0.35 * loose * w.power.min(1.0) * ss(1.0, 2.5, w.gait) - 0.15 * w.rest.max(0.0);
            local(b.body.then(&Frame::about(me.at, ry(swing * k) * rz(raise * k))))
        }
        Role::Arm => {
            let swing = -(w.phase - me.late).sin() * w.power.min(1.0) * 0.6 + me.gain * w.act;
            local(b.front(joints, 1.0, 0.0, 0.0).then(&Frame::about(me.at, rz(swing))))
        }
        _ => local(b.body),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_foot_on_the_ground_does_not_slide() {
        for duty in DUTY {
            let n = 2000;
            let d = 1.0 / n as f32;
            let speed: Vec<f32> = (0..n).map(|k| (foot((k + 1) as f32 * d % 1.0, duty).x - foot(k as f32 * d, duty).x) / d).collect();
            assert!((0..(duty * n as f32) as usize - 1).all(|k| (speed[k] + 2.0 / duty).abs() < 0.05));
            assert!(speed.windows(2).all(|w| (w[0] - w[1]).abs() < 0.5), "a jump of the speed");
        }
    }

    /// Four legs in a trot: two diagonals in turn
    #[test]
    fn gaits_have_their_order() {
        let t = |pair, side| lates(4, pair, side, false)[1].rem_euclid(1.0);
        assert_eq!(t(0, -1.0), t(1, 1.0));
        assert_eq!(t(0, 1.0), t(1, -1.0));
        assert!((t(0, -1.0) - t(0, 1.0)).abs() == 0.5);
    }
}
