//! What stands in the sky over a point of a planet: its sun, its own moons, its ring and the galaxy. All of it comes
//! from the same planets and orbits that one sees from space, so the land and space show one world.
//!
//! Three frames:
//!
//! 1. The galaxy, as in space.
//! 2. The equator of the planet: z is its axis, and x and y do not turn with the ground.
//! 3. The land: x is east, y is up, z is south.
//!
//! A day on a land is short (`weather::DAY`). So the turn of the ground does not come from the date but from the hour
//! of the land: the sky turns until the sun of the date stands where that hour has it. The date moves in step with
//! the days of the land, so the moons go on and change their phase.

use crate::galaxy::Galaxy;
use crate::space::suns::Sun;
use crate::space::system::System;
use crate::space::Spot;
use crate::time::Time;
use glam::{DMat3, DVec3, Mat3, Vec3};
use std::f64::consts::TAU;

/// Moons in the sky, at most
pub const MOONS: usize = 4;

#[derive(Clone, Debug)]
pub struct Heavens {
    system: System,
    planet: usize,
    /// Latitude of the point, radians
    lat: f64,
    /// Seconds of one turn of the planet
    pub day: f64,
    /// From the galaxy to the equator
    equator: DMat3,
    /// The direction of the core of the galaxy, on the equator
    core: DVec3,
    /// The ring in radii of the planet, its colour, and the seed of its lines (as space_body.gdshader has them)
    pub ring: Option<(f32, f32)>,
    pub ring_colour: Vec3,
    pub seed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moon {
    /// To it, in the frame of the land
    pub to: Vec3,
    /// Half of its width in the sky, radians
    pub wide: f32,
    pub colour: Vec3,
}

/// The sky at one moment, in the frame of the land
#[derive(Clone, Debug)]
pub struct Now {
    /// The height of the sun over the equator, radians: the season
    pub season: f32,
    /// From the equator (where the stars stand still) to the land
    pub turn: Mat3,
    pub moons: Vec<Moon>,
    /// The axis of the planet, the pole of the galaxy, and the way to its core
    pub pole: Vec3,
    pub galaxy: Vec3,
    pub core: Vec3,
}

/// How much of a moon is lit as one sees it: 0 new, 1 full
pub fn phase(moon: Vec3, sun: Vec3) -> f32 {
    0.5 - 0.5 * moon.dot(sun)
}

impl Heavens {
    /// `at`: the point on the ball of the planet with life, in the frame of its ground
    pub fn new(galaxy: &Galaxy, sun: &Sun, at: Vec3) -> Option<Heavens> {
        let system = galaxy.system(sun);
        let planet = system.living()?;
        let b = &system.bodies[planet];
        // as `Body::frame`
        let x = b.axis.any_orthonormal_vector();
        let equator = DMat3::from_cols(x, b.axis.cross(x), b.axis).transpose();
        Some(Heavens {
            planet, lat: (at.z as f64).clamp(-1.0, 1.0).asin(), day: b.day, equator,
            core: equator * Spot::CORE.minus(&sun.spot).normalize_or(DVec3::X),
            ring: b.ring, ring_colour: b.face.colours[1], seed: b.face.seed, system,
        })
    }

    /// `hour`: the time of the day on the land, 0 to 1
    pub fn at(&self, date: Time, hour: f32) -> Now {
        let b = &self.system.bodies[self.planet];
        let sun = self.equator * -b.orbit.at(date).normalize();
        // the direction on the equator that is over the land now
        let noon = sun.y.atan2(sun.x) + (hour as f64 - 0.5) * TAU;
        let ((s, c), (sl, cl)) = (noon.sin_cos(), self.lat.sin_cos());
        let (east, up, south) = (DVec3::new(-s, c, 0.0), DVec3::new(cl * c, cl * s, sl), DVec3::new(sl * c, sl * s, -cl));
        let turn = DMat3::from_cols(east, up, south).transpose();
        let mut moons: Vec<Moon> = self.system.bodies.iter().filter(|m| m.parent == Some(self.planet)).map(|m| {
            // from the ground, not from the middle of the planet
            let way = turn * (self.equator * m.orbit.at(date)) - DVec3::Y * b.radius;
            Moon { to: way.normalize().as_vec3(), wide: (m.radius / way.length()) as f32, colour: m.face.colours[1] }
        }).collect();
        moons.sort_by(|a, b| b.wide.total_cmp(&a.wide));
        moons.truncate(MOONS);
        Now {
            season: sun.z.clamp(-1.0, 1.0).asin() as f32,
            turn: turn.as_mat3(),
            moons,
            pole: (turn * DVec3::Z).as_vec3(),
            galaxy: (turn * (self.equator * DVec3::Z)).as_vec3(),
            core: (turn * self.core).as_vec3(),
        }
    }

    /// From the land to the middle of the ring where it is highest, if one sees it and the sun is on it
    pub fn ring_light(&self, pole: Vec3, sun: Vec3) -> Option<Vec3> {
        let (a, b) = self.ring?;
        // over the same line of longitude
        let out = (Vec3::Y - pole * pole.y).normalize_or(Vec3::Y) * 0.5 * (a + b);
        let (to, along) = ((out - Vec3::Y).normalize(), out.dot(sun));
        let dark = along < 0.0 && (out - sun * along).length() < 1.0;
        (to.y > 0.02 && !dark).then_some(to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::Atlas;
    use crate::biome::{from_degrees, Biome};
    use crate::weather;

    fn ringed(atlas: &Atlas, spot: [f32; 2]) -> Heavens {
        let sun = atlas.galaxy.sun("5000.5000.4999#2").expect("the star of the first view with a ring");
        Heavens::new(&atlas.galaxy, &sun, from_degrees(spot)).unwrap()
    }

    /// The sun of the weather and that of the orbits are one, at each hour, season and latitude
    #[test]
    fn there_is_one_sun() {
        let atlas = Atlas::load();
        for lat in [-60.0, 0.0, 9.0, 43.0] {
            let h = ringed(&atlas, [lat, 20.0]);
            let b = &h.system.bodies[h.planet];
            for k in 0..12 {
                let (date, hour) = (Time::from_seconds(k as f64 * 3.1e6), k as f32 / 12.0);
                let now = h.at(date, hour);
                let sun = now.turn * (h.equator * -b.orbit.at(date).normalize()).as_vec3();
                let same = weather::sun(&Biome { at: from_degrees([lat, 20.0]), season: now.season, ..Biome::MILD }, hour);
                assert!(sun.distance(same) < 1e-4, "{sun} {same}");
                assert!((now.pole.y - lat.to_radians().sin()).abs() < 1e-5 && now.pole.z <= 0.0, "the north is at -z");
            }
        }
    }

    /// The ground under the eyes in space is the ground under the feet: the sun has the same hour there
    #[test]
    fn a_landing_keeps_the_hour() {
        let atlas = Atlas::load();
        let at = from_degrees([20.0, 70.0]);
        let h = ringed(&atlas, [20.0, 70.0]);
        let b = &h.system.bodies[h.planet];
        for k in 0..8 {
            let date = Time::from_seconds(k as f64 * 7.7e4);
            let sun = b.on_ground(date, -b.orbit.at(date));
            let now = h.at(date, crate::biome::hour(at, sun));
            let up = (h.equator * (now.turn.transpose() * Vec3::Y).as_dvec3().normalize()).length();
            assert!((up - 1.0).abs() < 1e-5);
            // the height of the sun is the angle between the two directions, in each frame
            let same = weather::sun(&Biome { at, season: now.season, ..Biome::MILD }, crate::biome::hour(at, sun));
            assert!((same.y - at.dot(sun)).abs() < 1e-4);
        }
    }

    /// cargo test -p ballerinas-core --profile fast list_moons -- --ignored --nocapture
    #[test]
    #[ignore = "a list to look at"]
    fn list_moons() {
        let atlas = Atlas::load();
        let show = |name: String, sun: &Sun, date: Time| {
            let y = atlas.galaxy.system(sun);
            let b = &y.bodies[y.living().unwrap()];
            let h = Heavens::new(&atlas.galaxy, sun, from_degrees([20.0, 0.0])).unwrap();
            let sun = -b.orbit.at(date).normalize();
            let moons: Vec<String> = y.bodies.iter().filter(|m| m.parent == Some(h.planet)).map(|m| {
                let d = m.orbit.at(date);
                format!("half width {:.2} deg, lit {:.2}, east of the sun {:.0} deg", (m.radius / d.length()).to_degrees(), phase(d.normalize().as_vec3(), sun.as_vec3()), {
                    let (a, b) = (h.equator * d, h.equator * sun);
                    (a.y.atan2(a.x) - b.y.atan2(b.x)).to_degrees().rem_euclid(360.0)
                })
            }).collect();
            println!("{name} {} ring {:?} moons {moons:?}", y.sun.address(), b.ring);
        };
        show("yours".into(), &atlas.galaxy.sun("5000.5000.4999#2").unwrap(), Time::from_seconds(3.0));
        for k in 0..14 {
            show(format!("world {k}"), &Sun::from_star(&crate::place::Place::random(&atlas, 7, k).star), Time::from_seconds(3.0));
        }
    }
}
