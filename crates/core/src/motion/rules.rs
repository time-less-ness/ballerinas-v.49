//! What each flyer wants, from what it sees: only its nearest neighbours, as real birds do. The form of the whole
//! group is not written anywhere; it comes from these rules (Reynolds 1987, Ballerini 2008, Hemelrijk 2011).

use super::air::{turn_to, Want};
use super::style::{Form, Style};
use super::*;

/// A starling follows about seven others, near or far
pub const NEAR: usize = 7;

/// Finds the nearest ones that it can see: not those right behind it
pub fn look_round(me: usize, all: &[Bird]) -> ([u16; NEAR], u8) {
    let b = &all[me];
    let ahead = b.ahead();
    let (mut who, mut far, mut n) = ([0u16; NEAR], [f32::MAX; NEAR], 0usize);
    for (j, o) in all.iter().enumerate() {
        let d = o.at - b.at;
        let q = d.length_squared();
        if j == me || q >= far[NEAR - 1] || o.aloft != b.aloft || (d.dot(ahead) < 0.0 && d.dot(ahead).powi(2) > 0.75 * q) {
            continue;
        }
        let mut k = n.min(NEAR - 1);
        while k > 0 && far[k - 1] > q {
            (far[k], who[k]) = (far[k - 1], who[k - 1]);
            k -= 1;
        }
        (far[k], who[k]) = (q, j as u16);
        n = (n + 1).min(NEAR);
    }
    (who, n as u8)
}

/// The group as each member knows it
pub struct Group<'a> {
    pub all: &'a [Bird],
    pub style: &'a Style,
    pub build: &'a Build,
    /// Where they want to stay, and the height over the ground that is normal
    pub home: Vec2,
    pub height: (f32, f32),
    pub roam: f32,
    /// For the places with warm air
    pub seed: u64,
    /// No flight lower than this, in metres over the ground: the trees
    pub least: f32,
    pub form: Form,
}

impl Group<'_> {
    /// The place of warm air number `leg`
    pub fn warm(&self, leg: u32) -> Vec2 {
        let mut d = Dice(self.seed ^ (leg as u64).wrapping_mul(0x9E3779B97F4A7C15));
        self.home + Vec2::from_angle(d.u() * std::f32::consts::TAU) * self.roam * d.between(0.3, 1.0)
    }
    /// Along a ring round `centre`
    fn round(&self, b: &Bird, centre: Vec2, radius: f32) -> Vec3 {
        let out = b.at.xz() - centre;
        let r = out.length().max(1e-3);
        let out = out / r;
        // in to the ring if it is too far, out if it is too near
        let x = ((r - radius) / radius * 1.6).clamp(-1.3, 1.3);
        (vec2(-out.y, out.x) * x.cos() - out * x.sin()).extend(0.0).xzy()
    }

    /// The three rules of boids. An acceleration.
    fn boids(&self, b: &Bird) -> Vec3 {
        let (s, k) = (self.style, self.build);
        let n = b.near_count as usize;
        if n == 0 {
            return Vec3::ZERO;
        }
        let gap = s.gap * k.span;
        let mine = b.v.normalize_or(b.ahead());
        let (mut apart, mut middle, mut way, mut edge) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO);
        for o in b.near[..n].iter().map(|&j| &self.all[j as usize]) {
            let d = o.at - b.at;
            let far = d.length().max(1e-3);
            let to = d / far;
            apart -= to * (1.0 - far / gap).max(0.0) * 1.8;
            middle += (d / (2.5 * gap)).clamp_length_max(1.0);
            edge += to;
            way += o.v.normalize_or(o.ahead());
        }
        let n = n as f32;
        // one at the border of the group pulls in more than one in its middle, so the group has a sharp border
        let edge = 0.25 + 1.2 * (edge / n).length();
        G * (s.apart * apart / n.sqrt() + s.cohere * edge * middle / n + s.align * (way.normalize_or(mine) - mine))
    }

    pub fn want(&self, me: usize) -> Want {
        let (s, k) = (self.style, self.build);
        let b = &self.all[me];
        let over = b.at.y - b.floor;
        let (low, high) = (self.height.0.max(self.least), self.height.1.max(self.least + 0.3 * self.height.1));
        // its own height, that changes slowly
        let own = low + (high - low) * (0.5 + 0.35 * b.will.y).clamp(0.0, 1.0);
        let level = |h: f32| (h - over) * 0.35;
        let mut w = match self.form {
            Form::Vee | Form::Row if me > 0 => self.behind(me),
            Form::Vee | Form::Row => Want { side: turn_to(b, self.round(b, self.home, self.roam)), speed: k.cruise, climb: level(0.5 * (low + high)), rise: 0.0 },
            Form::Circle => {
                let spot = self.warm(b.leg);
                let r = 5.0 * k.span + 9.0 + 3.0 * b.will.y;
                let far = b.at.xz().distance(spot);
                let push = self.boids(b);
                if far < 2.2 * r {
                    // the turn needs a steady roll: v^2 / r
                    let v = b.v.xz().length();
                    let rise = 0.09 * k.cruise + 0.6;
                    Want { side: turn_to(b, self.round(b, spot, r)) + v * v / r + 0.4 * push.dot(b.right()), speed: 0.9 * k.cruise, climb: if over < high { rise } else { 0.0 }, rise }
                } else {
                    let to = (spot - b.at.xz()).extend(0.0).xzy();
                    Want { side: turn_to(b, to) + 0.4 * push.dot(b.right()), speed: 1.15 * k.cruise, climb: if over > low { -k.cruise / k.glide } else { level(low) }, rise: 0.0 }
                }
            }
            _ => {
                let a = self.boids(b);
                let mut side = a.dot(b.right());
                // home: the farther out, the more it turns back
                let out = self.home - b.at.xz();
                let far = (out.length() / self.roam - 0.75).clamp(0.0, 1.5);
                if far > 0.0 {
                    side += (turn_to(b, out.extend(0.0).xzy()) * 0.8).clamp(-G, G) * far.min(1.0);
                }
                Want { side, speed: k.cruise + (0.5 * a.dot(b.ahead())).clamp(-0.3 * k.cruise, 0.3 * k.cruise), climb: 0.55 * a.y + level(own), rise: 0.0 }
            }
        };
        w.side += G * (s.wander * b.will.x + 1.5 * b.alarm * b.alarm_side);
        w.climb -= 0.12 * k.cruise * b.alarm;
        // the ground comes near
        if over < 0.7 * low {
            w.climb = w.climb.max((0.7 * low - over) * 0.9);
        }
        w
    }

    /// The one that `me` follows, and the side where it flies: 1 is right
    pub fn leader(&self, me: usize) -> (usize, f32) {
        if self.form == Form::Row { (me - 1, 1.0) } else { (me.saturating_sub(2), if me % 2 == 1 { -1.0 } else { 1.0 }) }
    }

    /// The place behind the wing of the one before: there the air goes up
    fn behind(&self, me: usize) -> Want {
        let (b, k) = (&self.all[me], self.build);
        let (next, side) = self.leader(me);
        let slot = |o: &Bird, n: f32| o.at + (o.right() * side * 0.92 - o.ahead() * 1.05) * k.span * n;
        let first = &self.all[0];
        let steps = if self.form == Form::Row { me as f32 } else { me.div_ceil(2) as f32 };
        // The one before gives the near place. The first one gives the line and the speed: if each only copies the next,
        // a small error grows from bird to bird, and the end of a long arm swings out.
        let o = &self.all[next];
        let to = slot(o, 1.0).lerp(slot(first, steps), 0.6) - b.at;
        let go = o.v.lerp(first.v, 0.6) + (to * 0.7).clamp_length_max(0.35 * k.cruise);
        let e = go - b.v;
        Want { side: 1.7 * e.dot(b.right()) + G * (0.4 * o.roll.0 + 0.6 * first.roll.0).tan(), speed: go.xz().length(), climb: go.y, rise: 0.0 }
    }
}
