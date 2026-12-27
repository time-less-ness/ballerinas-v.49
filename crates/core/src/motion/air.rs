//! One body in the air. It cannot slide to the side: it rolls, and then its wings pull it round. The rules say what
//! it wants, this says what it gets.

use super::style::{Rhythm, Style};
use super::*;

/// What a flyer wants now
#[derive(Clone, Copy, Debug)]
pub struct Want {
    /// To its right, in m/s2
    pub side: f32,
    /// Metres each second
    pub speed: f32,
    /// Metres up each second
    pub climb: f32,
    /// What the air itself goes up: this part is free
    pub rise: f32,
}

/// The steepest roll. tan(1.15) = 2.2 g for a small one.
fn most_roll(b: &Build) -> f32 {
    (1.2 - 0.22 * b.span.max(0.3).log2().max(0.0)).clamp(0.5, 1.2)
}

/// The change to the side that turns it to a direction
pub fn turn_to(b: &Bird, to: Vec3) -> f32 {
    short(b.heading.0, to.z.atan2(to.x)) * b.v.length().max(1.0) * 1.1
}

pub fn fly(b: &mut Bird, w: Want, k: &Build, s: &Style, dt: f32) {
    let v = b.v.length().max(0.1);
    let flat = b.v.xz().length().max(0.05);
    // ---- turn: roll first, and the roll has mass
    let most = most_roll(k);
    let roll = (w.side / G).atan().clamp(-most, most);
    b.roll.to(roll, k.nimble, dt);
    let heading = b.heading.0 + G * b.roll.0.tan() / flat.max(0.45 * k.cruise) * dt;
    b.heading = Soft(heading, 0.0);

    // ---- beat or glide
    let climb = w.climb.clamp(-0.55 * k.cruise, 0.35 * k.cruise);
    let slow = (0.75 * k.cruise / v).clamp(0.0, 2.0);
    // 1 holds the height at the best speed
    let need = 0.55 + 0.45 * slow * slow + 2.6 * (climb - w.rise) / k.cruise + 1.2 * (w.speed - v).max(0.0) / k.cruise + 0.35 * (1.0 / b.roll.0.cos() - 1.0);
    rhythm(b, need, k, s, dt);
    let beat = if b.glides { 0.0 } else { (0.35 + 0.55 * need).clamp(0.45, 1.35) };
    // strength and wing form change within about a beat
    let quick = (5.0 * k.beats).clamp(4.0, 40.0);
    b.power.to(beat, quick, dt);
    let shut = if !b.glides { 0.0 } else if s.rhythm == Rhythm::Bound { 0.95 } else { (0.6 * (v / k.cruise - 1.25)).clamp(0.0, 0.6) };
    b.fold.to(shut, k.nimble * 1.8, dt);
    b.raise.to(if !b.glides { 0.0 } else if s.rhythm == Rhythm::Soar { 0.20 } else { 0.06 }, k.nimble, dt);
    b.phase = (b.phase + std::f32::consts::TAU * k.beats * (0.86 + 0.16 * need.clamp(0.0, 1.6)) * dt).rem_euclid(std::f32::consts::TAU);

    // ---- up and down: closed wings carry nothing, a glide loses height
    let sink = if b.glides && s.rhythm != Rhythm::Soar { flat / k.glide } else { 0.0 };
    let lift = 1.0 - b.fold.0.clamp(0.0, 1.0);
    let up = ((climb - sink - b.v.y) * 0.45 * k.nimble).clamp(-0.9 * G, 1.3 * G) * lift - G * (1.0 - lift) * 0.9;
    let vy = (b.v.y + up * dt).clamp(-1.4 * k.cruise, 0.5 * k.cruise);
    // ---- speed: a dive gives some, a climb takes some
    let pull = (w.speed - v) * if v > w.speed { 0.5 } else { 1.0 } - 0.45 * G * vy / v;
    let v = (v + pull * dt).clamp(0.25 * k.cruise, 2.0 * k.cruise);
    let flat = (v * v - vy * vy).max(0.04 * v * v).sqrt();
    b.v = b.ahead() * flat + Vec3::Y * vy;
    b.at += b.v * dt;

    // ---- the nose: along the way, and higher when it is slow
    let nose = (vy / flat).atan() * 0.8 + 0.05 + 0.35 * (slow * slow - 0.7).max(0.0);
    b.pitch.to(nose.clamp(-1.1, 0.95), k.nimble * 1.2, dt);
    b.look.to(0.25 * b.roll.0, 6.0, dt);
    b.down.to(0.0, 8.0, dt);
}

fn rhythm(b: &mut Bird, need: f32, k: &Build, s: &Style, dt: f32) {
    let beat = 1.0 / k.beats;
    b.bout -= dt;
    if b.bout <= 0.0 {
        b.glides = !b.glides;
        let d = &mut b.dice;
        b.bout = match (s.rhythm, b.glides) {
            (Rhythm::Hover, _) => { b.glides = false; 9.0 }
            (Rhythm::Steady, true) => d.between(0.25, 0.7),
            (Rhythm::Steady, false) => d.between(3.0, 9.0),
            (Rhythm::FlapGlide, true) => d.between(0.7, 2.2),
            (Rhythm::FlapGlide, false) => beat * d.between(3.0, 8.0),
            (Rhythm::Bound, true) => d.between(0.14, 0.27),
            (Rhythm::Bound, false) => beat * d.between(3.0, 6.0),
            (Rhythm::Soar, true) => d.between(6.0, 18.0),
            (Rhythm::Soar, false) => beat * d.between(2.0, 5.0),
        };
    }
    // it cannot rest when it must climb, and it need not beat when it goes down
    let easy = if s.rhythm == Rhythm::Bound { 1.9 } else { 1.45 };
    if need > easy && b.glides {
        (b.glides, b.bout) = (false, beat * 3.0);
    } else if need < 0.45 && !b.glides && s.rhythm != Rhythm::Hover {
        (b.glides, b.bout) = (true, 0.3);
    }
}

/// Goes down to its spot. In the last metres the wings push against the speed, with the legs down and the tail wide.
/// True: it stands.
pub fn land(b: &mut Bird, k: &Build, s: &Style, dt: f32) -> bool {
    let to = b.goal - b.at;
    let far = to.xz().length();
    let near = 5.0 * k.span + 2.5;
    let speed = (0.5 * G * far).sqrt().clamp(0.35 * k.cruise, k.cruise);
    let (at, v) = (b.at, b.v);
    // no closed wings so near to the ground
    let s = Style { rhythm: Rhythm::FlapGlide, ..*s };
    let flat = v.xz().length().max(0.3);
    // over the hills on the way
    let over = if far > near { (b.floor + 1.5 + k.span - b.at.y) * 1.2 } else { f32::MIN };
    fly(b, Want { side: turn_to(b, to) * 1.6, speed, climb: (to.y / (far / flat).max(0.35)).max(-0.3 * k.cruise).max(over), rise: 0.0 }, k, &s, dt);
    // once it brakes, it goes on to brake
    let last = b.brake.0 > 0.1 || to.length() < near;
    b.brake.to(last as i32 as f32, 5.0, dt);
    if last {
        (b.at, b.v) = (at, v);
        // the push grows with the brake, so it has no start
        let rate = (1.1 * k.cruise / near).clamp(0.8, 2.4) * b.brake.0.clamp(0.02, 1.0);
        for i in 0..3 {
            let (mut x, mut v) = (b.at[i], b.v[i]);
            spring(&mut x, &mut v, b.goal[i], rate, dt);
            (b.at[i], b.v[i]) = (x, v);
        }
        if b.v.xz().length() > 0.1 * k.cruise {
            b.heading.0 += short(b.heading.0, b.v.z.atan2(b.v.x)) * (1.0 - (-6.0 * dt).exp());
        }
        b.power.to(1.1, 5.0 * k.beats.min(8.0), dt);
    }
    last && b.at.distance(b.goal) < 0.05 + 0.12 * k.span
}

/// Stands in the air at a point, or darts to the next
pub fn hover(b: &mut Bird, k: &Build, dt: f32) {
    let rate = 0.45 * k.nimble.min(9.0);
    let old = b.v;
    for i in 0..3 {
        let (mut x, mut v) = (b.at[i], b.v[i]);
        spring(&mut x, &mut v, b.goal[i], rate, dt);
        (b.at[i], b.v[i]) = (x, v);
    }
    let push = (b.v - old) / dt.max(1e-4);
    let far = b.goal - b.at;
    if far.xz().length() > 0.5 * k.span {
        b.look_to = far.z.atan2(far.x);
    }
    let to = b.heading.0 + short(b.heading.0, b.look_to);
    b.heading.to(to, 7.0, dt);
    // it leans to where it pushes
    b.roll.to((push.dot(b.right()) / G).atan().clamp(-0.9, 0.9), k.nimble, dt);
    b.pitch.to((-push.dot(b.ahead()) / G).atan().clamp(-0.9, 0.7) * 0.8, k.nimble, dt);
    b.power.to((1.0 + 0.3 * push.length() / G).min(1.35), 20.0, dt);
    b.phase = (b.phase + std::f32::consts::TAU * k.beats * dt).rem_euclid(std::f32::consts::TAU);
}
