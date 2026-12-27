//! One flyer that stays on the spot, to look at: it flies as in the flock, but the camera flies with it.

use super::air::{self, Want};
use super::flock::STEP;
use super::style::Form;
use super::*;

pub struct Model {
    style: Style,
    build: Build,
    bird: Bird,
    time: f64,
    rest: f32,
}

impl Model {
    pub fn new(style: Style, build: Build, me: u64) -> Self {
        let mut bird = Bird::new(me as u16, Vec3::ZERO, 0.0, true, Dice(crate::seed::seed(&[me, 77])));
        bird.v = if style.form == Form::Dart { Vec3::ZERO } else { Vec3::X * build.cruise };
        Model { style, build, bird, time: 0.0, rest: 0.0 }
    }
    /// `at` is how far it is from its spot, in metres
    pub fn update(&mut self, time: f64) -> Show {
        self.rest += ((time - self.time) as f32).clamp(0.0, 4.0);
        self.time = time;
        while self.rest >= STEP {
            self.rest -= STEP;
            let (b, k) = (&mut self.bird, &self.build);
            b.was = b.show();
            let push = vec2(b.dice.between(-1.0, 1.0), b.dice.between(-1.0, 1.0));
            b.will += (push * 5.5 - b.will * 0.9) * STEP;
            if self.style.form == Form::Dart {
                b.goal = vec3(b.will.x, b.will.y, 0.0) * 0.15 * k.span;
                b.look_to = b.heading.0 * 0.5;
                air::hover(b, k, STEP);
            } else {
                let side = -b.heading.0 * k.cruise + G * 0.12 * b.will.x;
                // the camera goes down with it in a glide
                let rise = if b.glides { k.cruise / k.glide } else { 0.0 };
                air::fly(b, Want { side, speed: k.cruise, climb: rise - b.at.y * 1.2, rise }, k, &self.style, STEP);
                (b.at.x, b.at.z) = (0.0, 0.0);
            }
        }
        let mut s = self.bird.was.mix(&self.bird.show(), self.rest / STEP);
        // the camera follows a wave of the way, but not all of it
        let most = 0.35 * self.build.span;
        s.at = s.at.map(|x| most * (x / most).tanh());
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::Atlas;
    use crate::place::Place;

    /// It stays near its spot, and its wings beat
    #[test]
    fn a_model_stays_on_its_spot() {
        let atlas = Atlas::load();
        let place = Place::random(&atlas, 7, 0);
        for name in ["heron", "sparrow", "hummingbird", "vulture", "starling", "dragon"] {
            let t = atlas.thing(atlas.search(name)[0], &place, 1);
            let (s, b) = t.moves().unwrap();
            let mut m = Model::new(s, b, 1);
            let (mut most, mut power) = (0.0f32, 0.0f32);
            for k in 0..900 {
                let s = m.update(k as f64 / 60.0);
                most = most.max(s.at.length() / b.span);
                power = power.max(s.limbs.power);
            }
            println!("{name}: {most:.2} spans away, power {power:.2}, {b:?}");
            assert!(most < 0.6 && power > 0.5, "{name}: {most} spans away, power {power}");
        }
    }
}
