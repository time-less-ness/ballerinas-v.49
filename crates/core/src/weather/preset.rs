//! A fixed sky for each kind of weather: for tests and pictures (`--weather=KIND`), not for the real land.

use super::{Kind, Sky};
use glam::{Vec2, Vec3};

/// A morning sky of one kind, with numbers set by hand
pub fn preset(kind: Kind) -> Sky {
    let calm = Sky {
        kind,
        next: kind,
        change: 0.0,
        sun: Vec3::new(0.45, 0.55, -0.70).normalize(),
        day: 1.0,
        cover: 0.1,
        base: 1500.0,
        dark: 0.0,
        rain: 0.0,
        snow: 0.0,
        dust: 0.0,
        fog: 0.0,
        heat: 0.0,
        lightning: 0.0,
        wind: Vec2::new(2.0, 0.8),
        gust: 0.2,
        wet: 0.0,
        snow_cover: 0.0,
    };
    match kind {
        Kind::Clear => calm,
        Kind::Fair => Sky { cover: 0.35, base: 900.0, dark: 0.1, wind: Vec2::new(3.0, 1.0), gust: 0.3, ..calm },
        Kind::Overcast => Sky { cover: 1.0, base: 600.0, dark: 0.4, wind: Vec2::new(4.0, 1.5), gust: 0.3, wet: 0.2, ..calm },
        Kind::Showers => Sky { cover: 0.8, base: 700.0, dark: 0.6, rain: 0.6, wind: Vec2::new(5.0, 2.0), gust: 0.5, wet: 0.8, ..calm },
        Kind::Thunder => Sky { cover: 1.0, base: 500.0, dark: 1.0, rain: 1.0, lightning: 0.15, wind: Vec2::new(10.0, 4.0), gust: 0.9, wet: 1.0, ..calm },
        Kind::Fog => Sky { cover: 0.9, base: 80.0, dark: 0.2, fog: 0.8, wind: Vec2::new(0.5, 0.2), gust: 0.05, wet: 0.35, ..calm },
        Kind::Snow => Sky { cover: 1.0, base: 400.0, dark: 0.5, snow: 0.7, wind: Vec2::new(3.0, 1.5), gust: 0.4, snow_cover: 0.85, ..calm },
        Kind::Dust => Sky { cover: 0.4, base: 2000.0, dark: 0.2, dust: 0.85, wind: Vec2::new(14.0, 5.0), gust: 0.8, ..calm },
        Kind::Drizzle => Sky { cover: 1.0, base: 150.0, dark: 0.5, rain: 0.2, fog: 0.25, wind: Vec2::new(3.0, 1.0), gust: 0.2, wet: 0.6, ..calm },
        Kind::Heat => Sky { cover: 0.05, base: 3000.0, dark: 0.0, heat: 0.9, dust: 0.15, wind: Vec2::new(1.5, 0.5), gust: 0.3, ..calm },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_has_its_own_sky() {
        for k in Kind::ALL {
            let s = preset(k);
            assert_eq!((s.kind, Kind::read(&format!("{k:?}")), Kind::read(k.name())), (k, Some(k), Some(k)));
            for v in [s.rain, s.snow, s.dust, s.fog, s.heat, s.wet, s.snow_cover, s.gust, s.cover, s.dark] {
                assert!((0.0..=1.0).contains(&v), "{k:?}");
            }
        }
        assert!(preset(Kind::Thunder).rain > preset(Kind::Drizzle).rain);
    }
}
