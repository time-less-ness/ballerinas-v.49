//! Weather and the hour on a land (README rule 1: a pure function of the seed, the place and the time).
//!
//! `Sky` is all that the engine needs for one moment: the sun, the clouds, what falls, the wind. The kinds of
//! weather are in LANDLIFE.md. The kind changes slowly; between two kinds all numbers go smoothly.

use crate::biome::Biome;
use crate::seed::{mix, seed, u01};
use glam::{DVec2, Vec2, Vec3};

mod air;
mod preset;
pub use air::{Air, ROUND};
pub use preset::preset;

/// The kinds of weather (LANDLIFE.md, list 3)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Clear,
    Fair,
    Overcast,
    Showers,
    Thunder,
    Fog,
    Snow,
    Dust,
    Drizzle,
    Heat,
}

impl Kind {
    pub const ALL: [Kind; 10] = [Kind::Clear, Kind::Fair, Kind::Overcast, Kind::Showers, Kind::Thunder, Kind::Fog, Kind::Snow, Kind::Dust, Kind::Drizzle, Kind::Heat];
    pub fn name(self) -> &'static str {
        match self {
            Kind::Clear => "clear",
            Kind::Fair => "fair clouds",
            Kind::Overcast => "overcast",
            Kind::Showers => "rain showers",
            Kind::Thunder => "thunderstorm",
            Kind::Fog => "fog",
            Kind::Snow => "snow",
            Kind::Dust => "dust storm",
            Kind::Drizzle => "drizzle and low cloud",
            Kind::Heat => "heat haze",
        }
    }
}

/// The sky at one moment. 0 to 1 where not told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    /// The kind that is most there now, and the next one with how far the change is
    pub kind: Kind,
    pub next: Kind,
    pub change: f32,
    /// To the sun, in the frame of the land (y up). Under the horizon at night.
    pub sun: Vec3,
    /// 0 night, 1 full day
    pub day: f32,
    /// How much of the sky has clouds
    pub cover: f32,
    /// Height of the bottom of the clouds, metres over the ground
    pub base: f32,
    /// How dark and deep the clouds are: 0 thin white, 1 storm
    pub dark: f32,
    pub rain: f32,
    pub snow: f32,
    /// Dust and sand in the air
    pub dust: f32,
    /// Fog near the ground
    pub fog: f32,
    /// Shimmer of hot air
    pub heat: f32,
    /// Chance of a flash of lightning in one second
    pub lightning: f32,
    /// Metres each second, along the ground (x, z): the mean over the land. The gusts are in `Air`.
    pub wind: Vec2,
    /// How much the wind comes in gusts
    pub gust: f32,
    /// How wet the ground is now: it stays wet some time after rain
    pub wet: f32,
    /// How much snow lies on the ground
    pub snow_cover: f32,
}

/// Seconds of a full day on a land. A short day, so that you can see it go.
pub const DAY: f64 = 24.0 * 60.0;
/// Seconds of one spell of weather. In its last quarter it changes into the next spell.
pub const SPELL: f64 = 420.0;

impl Kind {
    /// How usual the kind is in a biome. 0: never.
    pub fn chance(self, b: &Biome) -> f32 {
        let hot = smooth(0.62, 0.9, b.warm);
        let cold = b.ice.max(smooth(0.42, 0.18, b.warm));
        let mild = (1.0 - hot) * (1.0 - cold);
        let (wet, dry) = (b.wet, 1.0 - b.wet);
        let w = match self {
            Kind::Clear => 0.35 + 0.9 * dry,
            Kind::Fair => 0.5 + 0.6 * mild,
            Kind::Overcast => 0.1 + 0.6 * wet + 0.4 * cold,
            Kind::Showers => wet * (1.0 - cold) * (0.3 + 0.6 * mild),
            Kind::Thunder => wet * (1.0 - cold) * (0.08 + 1.1 * hot),
            Kind::Fog => (0.25 * wet + 0.5 * b.sea) * (1.0 - hot) * (1.0 - 0.5 * dry),
            Kind::Snow => 1.2 * cold * smooth(0.5, 0.35, b.warm),
            Kind::Dust => 1.1 * hot * smooth(0.45, 0.15, wet) * (1.0 - b.sea),
            Kind::Drizzle => wet * (1.0 - hot) * (0.15 + 0.8 * b.high + 0.3 * b.sea),
            Kind::Heat => 1.2 * hot * smooth(0.5, 0.2, wet),
        };
        w.max(0.0)
    }
    /// From the full name, the first word or the short one: "rain showers", "rain" or "showers"
    pub fn read(name: &str) -> Option<Kind> {
        let n = name.to_ascii_lowercase();
        Kind::ALL.into_iter().find(|k| k.name().split(' ').next() == Some(n.as_str()) || k.name() == n || format!("{k:?}").to_ascii_lowercase() == n)
    }
}

/// The numbers of one kind; between two kinds they mix
#[derive(Clone, Copy)]
struct Look {
    cover: f32,
    base: f32,
    dark: f32,
    rain: f32,
    snow: f32,
    dust: f32,
    fog: f32,
    heat: f32,
    lightning: f32,
    wind: f32,
    gust: f32,
}

impl Look {
    fn of(k: Kind) -> Look {
        let l = |cover, base, dark, wind, gust| Look { cover, base, dark, rain: 0.0, snow: 0.0, dust: 0.0, fog: 0.0, heat: 0.0, lightning: 0.0, wind, gust };
        match k {
            Kind::Clear => l(0.08, 2600.0, 0.0, 2.5, 0.2),
            Kind::Fair => l(0.42, 1300.0, 0.12, 4.0, 0.35),
            Kind::Overcast => Look { fog: 0.12, ..l(0.97, 900.0, 0.45, 5.0, 0.3) },
            Kind::Showers => Look { rain: 0.6, fog: 0.15, ..l(0.75, 800.0, 0.7, 6.5, 0.55) },
            Kind::Thunder => Look { rain: 1.0, fog: 0.2, lightning: 0.35, ..l(0.78, 700.0, 1.0, 9.0, 0.9) },
            Kind::Fog => Look { fog: 1.0, ..l(0.55, 350.0, 0.2, 0.8, 0.05) },
            Kind::Snow => Look { snow: 0.8, fog: 0.3, ..l(0.95, 600.0, 0.4, 3.0, 0.35) },
            Kind::Dust => Look { dust: 1.0, ..l(0.15, 2200.0, 0.05, 13.0, 0.8) },
            Kind::Drizzle => Look { rain: 0.25, fog: 0.45, ..l(1.0, 160.0, 0.5, 4.0, 0.3) },
            Kind::Heat => Look { heat: 1.0, dust: 0.15, ..l(0.02, 3000.0, 0.0, 2.0, 0.3) },
        }
    }
    fn mix(self, o: Look, t: f32) -> Look {
        let m = |a: f32, b: f32| a + (b - a) * t;
        Look {
            cover: m(self.cover, o.cover),
            base: m(self.base, o.base),
            dark: m(self.dark, o.dark),
            rain: m(self.rain, o.rain),
            snow: m(self.snow, o.snow),
            dust: m(self.dust, o.dust),
            fog: m(self.fog, o.fog),
            heat: m(self.heat, o.heat),
            lightning: m(self.lightning, o.lightning),
            wind: m(self.wind, o.wind),
            gust: m(self.gust, o.gust),
        }
    }
}

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A smooth row of numbers from 0 to 1 along x: one new value at each whole x
fn wave(land: u64, channel: u64, x: f64) -> f32 {
    let i = x.floor();
    let f = (x - i) as f32;
    let at = |k: f64| u01(seed(&[land, channel, k as i64 as u64])) as f32;
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    at(i) + (at(i + 1.0) - at(i)) * u
}

/// The kind of one spell
fn pick(land: u64, b: &Biome, n: i64) -> Kind {
    let w = Kind::ALL.map(|k| k.chance(b));
    let total: f32 = w.iter().sum();
    let mut lot = u01(seed(&[land, 0x5713, n as u64])) as f32 * total;
    for (k, w) in Kind::ALL.iter().zip(w) {
        if lot < w {
            return *k;
        }
        lot -= w;
    }
    Kind::Clear
}

/// The kind now, the next, and how far the change is
fn spell(land: u64, b: &Biome, time: f64, force: Option<Kind>) -> (Kind, Kind, f32) {
    if let Some(k) = force {
        return (k, k, 0.0);
    }
    let x = time / SPELL + u01(mix(land ^ 0x5714));
    let n = x.floor() as i64;
    let (a, z) = (pick(land, b, n), pick(land, b, n + 1));
    (a, z, if a == z { 0.0 } else { smooth(0.75, 1.0, (x - n as f64) as f32) })
}

fn look(land: u64, b: &Biome, time: f64, force: Option<Kind>) -> Look {
    let (a, z, t) = spell(land, b, time, force);
    Look::of(a).mix(Look::of(z), t)
}

/// The direction to the sun. East is +x, north is -z. The latitude comes from the point on the planet; the
/// season from the seed.
pub fn sun(land: u64, b: &Biome, hour: f32) -> Vec3 {
    let lat = libm::asinf(b.at.z.clamp(-1.0, 1.0)) * 0.6;
    let decl = (u01(mix(land ^ 0x5011)) as f32 - 0.5) * 0.6;
    let h = (hour - 0.5) * std::f32::consts::TAU;
    let (sh, ch) = (libm::sinf(h), libm::cosf(h));
    let (sl, cl, sd, cd) = (libm::sinf(lat), libm::cosf(lat), libm::sinf(decl), libm::cosf(decl));
    Vec3::new(-cd * sh, cl * cd * ch + sl * sd, -(sd * cl - cd * ch * sl)).normalize()
}

/// The hour of the day at a time, 0 to 1 (0 midnight)
pub fn hour(b: &Biome, time: f64) -> f32 {
    (b.hour as f64 + time / DAY).rem_euclid(1.0) as f32
}

/// The sky over a land at a time in seconds. `land` is the seed of the land.
pub fn sky(land: u64, biome: &Biome, time: f64) -> Sky {
    sky_as(land, biome, time, None)
}

/// The same, but with one kind all the time: to look at a kind
pub fn sky_as(land: u64, biome: &Biome, time: f64, force: Option<Kind>) -> Sky {
    let (kind, next, change) = spell(land, biome, time, force);
    let l = look(land, biome, time, force);
    let hour = hour(biome, time);
    let sun = sun(land, biome, hour);
    // fog is thickest a little after sunrise
    let morning = libm::expf(-((hour - 0.29) / 0.1).powi(2));
    // the wind turns slowly round the usual direction, and is stronger and weaker: sines of different periods
    let start = u01(mix(land ^ 0x3172)) * 1000.0;
    let s = |turn: f64, shift: f64| libm::sin((time + start) * turn + shift) as f32;
    let turn = 0.34 * s(0.019, 0.0) + 0.22 * s(0.043, 1.9) + 0.10 * s(0.113, 4.0);
    let speed = l.wind * (1.0 + 0.20 * s(0.031, 0.7) + 0.14 * s(0.073, 2.6) + 0.08 * s(0.171, 5.1));
    let wind = Vec2::from_angle(turn).rotate(usual(land).as_vec2()) * speed;
    let past = |k: usize, step: f64| look(land, biome, time - k as f64 * step, force);
    let wet = (0..12).map(|k| past(k, 60.0).rain * 0.35 * 0.8f32.powi(k as i32)).sum::<f32>().min(1.0);
    let lying = (0..16).map(|k| past(k, 90.0).snow * 0.22 * 0.9f32.powi(k as i32)).sum::<f32>().min(1.0);
    Sky {
        kind,
        next,
        change,
        sun,
        day: smooth(-0.1, 0.12, sun.y),
        cover: l.cover,
        base: l.base,
        dark: l.dark,
        rain: l.rain,
        snow: l.snow,
        dust: l.dust,
        fog: (l.fog * (0.6 + 0.4 * morning)).min(1.0),
        heat: l.heat * smooth(0.0, 0.5, sun.y),
        lightning: l.lightning,
        wind,
        gust: l.gust,
        wet,
        snow_cover: biome.ice.max(lying),
    }
}

/// The usual direction of the wind on a land (x, z)
pub fn usual(land: u64) -> DVec2 {
    DVec2::from_angle(u01(mix(land ^ 0x3171)) * std::f64::consts::TAU)
}

/// How far the clouds have gone with the wind at a time, in metres (x, z)
pub fn drift(land: u64, time: f64) -> Vec2 {
    let d = usual(land);
    let p = d * 6.0 * time + d.perp() * 400.0 * (wave(land, 5, time / 300.0) as f64 - 0.5);
    p.as_vec2()
}

/// The light of lightning at a time, 0 to 1: short flashes, each with a second stroke
pub fn flash(land: u64, time: f64, lightning: f32) -> f32 {
    const SLOT: f64 = 0.2;
    let n = (time / SLOT).floor() as i64;
    (n - 4..=n).map(|j| {
        let h = seed(&[land, 0xF1A5, j as u64]);
        if (u01(h) as f32) >= lightning * SLOT as f32 {
            return 0.0;
        }
        let age = (time - (j as f64 + u01(mix(h)) * 0.5) * SLOT) as f32;
        if age < 0.0 { 0.0 } else { libm::expf(-age * 9.0) + 0.7 * libm::expf(-((age - 0.17) * 22.0).powi(2)) }
    }).fold(0.0, f32::max).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn biome(warm: f32, wet: f32) -> Biome {
        Biome { warm, wet, ice: 0.0, ..Biome::MILD }
    }

    #[test]
    fn same_input_same_sky() {
        for t in [0.0, 3.0, 999.5, 123456.0] {
            assert_eq!(sky(7, &Biome::MILD, t), sky(7, &Biome::MILD, t));
        }
    }

    #[test]
    fn kinds_fit_the_biome() {
        let desert = biome(0.95, 0.05);
        let swamp = biome(0.75, 0.95);
        assert_eq!(Kind::Snow.chance(&desert), 0.0);
        assert_eq!(Kind::Dust.chance(&swamp), 0.0);
        assert_eq!(Kind::Dust.chance(&Biome { ice: 0.9, warm: 0.1, ..Biome::MILD }), 0.0);
        for land in 0..20u64 {
            for k in 0..200 {
                let t = k as f64 * 97.0;
                let d = sky(land, &desert, t);
                assert!(d.snow == 0.0 && d.snow_cover == 0.0 && ![d.kind, d.next].contains(&Kind::Snow));
                let s = sky(land, &swamp, t);
                assert!(s.dust == 0.0 && ![s.kind, s.next].contains(&Kind::Dust));
            }
        }
    }

    #[test]
    fn all_kinds_come_somewhere() {
        let lands = [biome(0.95, 0.05), biome(0.8, 0.9), biome(0.55, 0.55), Biome { ice: 0.8, warm: 0.1, ..Biome::MILD }, Biome { high: 0.9, warm: 0.4, wet: 0.8, ..Biome::MILD }, Biome { sea: 0.8, ..Biome::MILD }];
        let mut seen = std::collections::HashSet::new();
        for b in &lands {
            for n in 0..400 {
                seen.insert(sky(3, b, n as f64 * SPELL).kind);
            }
        }
        assert_eq!(seen.len(), 10, "{seen:?}");
    }

    #[test]
    fn smooth_in_time() {
        let b = biome(0.7, 0.7);
        let mut last = sky(11, &b, 0.0);
        for k in 1..20000 {
            let s = sky(11, &b, k as f64 * 0.5);
            assert!((s.cover - last.cover).abs() < 0.01, "cover at {k}");
            assert!((s.rain - last.rain).abs() < 0.01 && (s.fog - last.fog).abs() < 0.01);
            assert!((s.wind - last.wind).length() < 0.5, "wind at {k}");
            assert!((s.wet - last.wet).abs() < 0.01 && s.sun.angle_between(last.sun) < 0.01);
            last = s;
        }
    }

    #[test]
    fn day_and_night() {
        let noon = sky(5, &Biome { hour: 0.5, ..Biome::MILD }, 0.0);
        let night = sky(5, &Biome { hour: 0.0, ..Biome::MILD }, 0.0);
        let dawn = sky(5, &Biome { hour: 0.25, ..Biome::MILD }, 0.0);
        assert!(noon.sun.y > 0.5 && noon.day == 1.0);
        assert!(night.sun.y < -0.3 && night.day == 0.0);
        assert!(dawn.sun.x > 0.5, "the sun comes up in the east");
        // a full day later the sun is at the same place
        assert!((sky(5, &Biome::MILD, DAY).sun - sky(5, &Biome::MILD, 0.0).sun).length() < 1e-4);
    }

    #[test]
    fn the_ground_is_wet_after_rain() {
        let b = Biome::MILD;
        assert!(sky_as(2, &b, 3600.0, Some(Kind::Showers)).wet > 0.8);
        assert_eq!(sky_as(2, &b, 3600.0, Some(Kind::Clear)).wet, 0.0);
        let wet = biome(0.6, 0.9);
        let after = (0..5000).map(|k| k as f64 * 30.0).find(|&t| sky(4, &wet, t).rain == 0.0 && sky(4, &wet, t - 120.0).rain > 0.4);
        let t = after.expect("rain stops some time");
        assert!(sky(4, &wet, t).wet > 0.2);
    }

    #[test]
    fn lightning_only_in_storms() {
        assert!((0..2000).all(|k| flash(1, k as f64 * 0.05, 0.0) == 0.0));
        assert!((0..2000).any(|k| flash(1, k as f64 * 0.05, 0.35) > 0.5));
    }

    #[test]
    fn names_read_back() {
        for k in Kind::ALL {
            assert_eq!(Kind::read(k.name().split(' ').next().unwrap()), Some(k));
        }
        assert_eq!(Kind::read("thunder"), Some(Kind::Thunder));
    }
}

