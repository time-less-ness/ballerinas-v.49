//! Layer 2: surfaces. A surface is a function of the place on the body, not a picture. It can be baked into a
//! small picture for each species, or run for each pixel.

use super::tools::*;
use glam::*;

/// What light meets at one point
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub colour: Vec3,
    /// 0 is a mirror, 1 is chalk
    pub rough: f32,
    pub metal: f32,
    pub glow: f32,
    /// How much light comes through a thin sheet
    pub through: f32,
}

/// A stripe of colour across the body: cap, mask, collar, wing bar, tail band. A few of these make most of the
/// markings of real animals.
#[derive(Clone, Copy, Debug)]
pub struct Band {
    pub along: Axis,
    pub from: f32,
    pub to: f32,
    pub soft: f32,
    pub colour: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub enum Axis {
    /// From one end of the part to the other
    U,
    /// From the top (0) to the bottom (1) of the part
    Down,
    /// Across a feather or a sheet, 0 at the middle
    Across,
}

pub const NO_BAND: Band = Band { along: Axis::U, from: 9.0, to: 9.0, soft: 1.0, colour: Vec3::ZERO };

/// What the surface is made of
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stuff {
    /// Rows of small feathers that lie over each other
    Plumage,
    /// One large feather: shaft and barbs
    Feather,
    /// Soft hair or down
    Fur,
    /// Thin skin with veins, light comes through
    Membrane,
    /// Bare skin with folds
    Skin,
    /// Beak, claw, horn: layers along the length
    Horn,
    /// Plates, as on the leg of a bird
    Scutes,
    /// Small round scales
    Scales,
    /// u from the front of the eye: pupil, iris, white
    Eye,
    Bark,
    Leaf,
    /// Rock and soil: colour from height and slope
    Ground,
    /// A clump of leaves: bunches of leaves with dark gaps; `count.x` bunches for each metre
    Crown,
}

#[derive(Clone, Copy, Debug)]
pub struct Skin {
    pub stuff: Stuff,
    /// Main colour, and the colour of the pattern
    pub base: Vec3,
    pub mark: Vec3,
    pub bands: [Band; 3],
    /// Feathers or scales along the part and round it
    pub count: Vec2,
    /// The pattern of COAT
    pub coat: Pattern,
    pub gloss: f32,
    pub sheen: f32,
    pub sheen_hue: f32,
    pub glow: f32,
    pub seed: u32,
    /// The size of the body in metres: the soft edges of bands and sheen use it
    pub size: f32,
}

/// Stripes, spots or nets from one noise field (the formula COAT)
#[derive(Clone, Copy, Debug, Default)]
pub struct Pattern {
    /// 0 is no pattern
    pub amount: f32,
    /// Cells for each metre
    pub scale: f32,
    pub stretch: f32,
    pub warp: f32,
    pub stripe: f32,
    pub level: f32,
    pub soft: f32,
}

impl Pattern {
    /// 0 to 1: how much of the mark colour is here
    pub fn at(&self, p: Vec3, seed: u32) -> f32 {
        if self.amount <= 0.0 {
            return 0.0;
        }
        let q = bend(p * self.scale * vec3(self.stretch, 1.0, 1.0), self.warp, seed);
        let spots = || { let c = cells(q, seed); (c.1 - c.0).min(1.0) };
        let lines = || 0.5 + 0.5 * (q.x * std::f32::consts::TAU).sin();
        let v = if self.stripe > 0.6 { lines() } else if self.stripe < 0.4 { spots() } else { lerp(spots(), lines(), self.stripe) };
        self.amount * ss(self.level - self.soft, self.level + self.soft, v)
    }
}

impl Skin {
    pub fn new(stuff: Stuff, base: Vec3) -> Self {
        Skin { stuff, base, mark: base, bands: [NO_BAND; 3], count: vec2(20.0, 20.0), coat: Pattern::default(), gloss: 0.2, sheen: 0.0, sheen_hue: 0.5, glow: 0.0, seed: 1, size: 1.0 }
    }
    pub fn band(mut self, b: Band) -> Self {
        if let Some(free) = self.bands.iter_mut().find(|b| b.from > 8.0) {
            *free = b;
        }
        self
    }

    /// The shader godot/shaders/skin.gdshader is the same function: change both.
    /// `p` is the place on the part at rest, `facing` is the cosine between the surface and the eye, `px` is the
    /// size of a pixel: details that are smaller fade away, so nothing flickers.
    pub fn look(&self, p: Vec3, uv: Vec2, normal: Vec3, facing: f32, px: f32) -> Look {
        let mut c = self.base.lerp(self.mark, self.coat.at(p, self.seed));
        let down = 1.0 - (uv.y * 2.0 - 1.0).abs();
        for b in self.bands.iter().filter(|b| b.from < 8.0) {
            let x = match b.along { Axis::U => uv.x, Axis::Down => down, Axis::Across => (uv.y * 2.0 - 1.0).abs() };
            let wave = b.soft * 0.6 * noise(p * (12.0 / self.size), 3);
            c = c.lerp(b.colour, ss(b.from - b.soft, b.from + b.soft, x + wave) * (1.0 - ss(b.to - b.soft, b.to + b.soft, x + wave)));
        }
        let mut l = Look { colour: c, rough: 1.0 - 0.7 * self.gloss, metal: 0.0, glow: self.glow, through: 0.0 };
        let shade = |l: &mut Look, k: f32| l.colour *= k;
        match self.stuff {
            Stuff::Plumage => {
                // soft tracts of feathers: broad patches of tone, and short streaks along the body
                let q = uv * self.count;
                let broad = noise(vec3(q.x * 0.22, q.y * 0.30, 0.0), self.seed);
                let streak = noise(vec3(q.x * 0.5, q.y * 1.6, 5.0), self.seed);
                let near = 1.0 / (1.0 + (px * self.count.x).powi(2));
                shade(&mut l, 0.94 + 0.16 * broad + 0.07 * streak * near);
            }
            Stuff::Feather => {
                let y = uv.y * 2.0 - 1.0;
                let barb = ((uv.x * 90.0 + y.abs() * 22.0) * std::f32::consts::TAU).sin();
                let near = 1.0 / (1.0 + (px * 90.0 * 3.0).powi(2) * self.count.x);
                shade(&mut l, 0.92 + 0.08 * barb * near - 0.12 * y.abs().powi(3));
                l.colour = l.colour.lerp(vec3(0.75, 0.7, 0.6), 0.5 * edge(y, 0.0, 0.05) * (1.0 - uv.x));
                l.through = 0.25;
            }
            Stuff::Fur => {
                let hair = noise(vec3(uv.x * self.count.x * 0.7, uv.y * self.count.y * 6.0, 0.0), self.seed);
                shade(&mut l, 0.92 + 0.35 * hair);
                l.rough = 1.0;
                l.colour += self.base * 0.35 * (1.0 - facing).powi(3);
            }
            Stuff::Membrane => {
                let q = bend(vec3(uv.x * 5.0, uv.y * 3.0, 0.0), 0.5, self.seed);
                let c1 = cells(q, self.seed);
                let vein = edge(c1.1 - c1.0, 0.0, 0.05);
                shade(&mut l, 1.0 - 0.18 * vein);
                l.through = 0.6;
                l.rough = 0.6;
            }
            Stuff::Skin => {
                let fold = ridge(vec3(uv.x * self.count.x, uv.y * self.count.y, 0.0), 3.0, self.seed);
                shade(&mut l, 1.15 - 0.35 * fold);
            }
            Stuff::Horn => {
                let line = noise(vec3(uv.x * 3.0, uv.y * 40.0, 0.0), self.seed);
                shade(&mut l, 0.95 + 0.08 * line);
                l.rough = 0.35;
            }
            Stuff::Scutes => {
                let q = uv * self.count;
                let x = q.x - q.x.floor();
                shade(&mut l, 0.75 + 0.35 * ss(0.0, 0.25, x) * (1.0 - 0.5 * ss(0.8, 1.0, x)));
                l.rough = 0.5;
            }
            Stuff::Scales => {
                let (q, id) = hex(vec2(uv.y * self.count.y.round(), uv.x * self.count.x));
                let r = q.abs().dot(vec2(0.5, 0.866)).max(q.x.abs()) * 2.0;
                shade(&mut l, (0.88 + 0.2 * unit(id)) * (1.05 - 0.45 * ss(0.7, 1.0, r)));
                l.rough = 0.45;
            }
            Stuff::Eye => {
                let ring = ss(0.0, 1.0, uv.x * 2.2);
                let streak = 0.8 + 0.4 * noise(vec3(uv.y * 40.0, uv.x * 4.0, 0.0), self.seed);
                l.colour = if ring < 0.38 { Vec3::splat(0.005) } else { self.base * streak * (1.0 - 0.7 * ss(0.8, 0.95, ring)) };
                l.colour = l.colour.lerp(self.mark, ss(0.95, 1.0, ring));
                l.rough = 0.05;
            }
            Stuff::Bark => {
                let q = vec3(uv.x * self.count.x, uv.y * self.count.y, 0.0);
                let c = cells(bend(q, 0.6, self.seed), self.seed);
                shade(&mut l, 0.45 + 0.75 * ss(0.0, 0.35, c.1 - c.0) + 0.25 * fbm(q * 3.0, 3.0, self.seed));
                l.rough = 1.0;
            }
            Stuff::Leaf => {
                let y = uv.y * 2.0 - 1.0;
                let side = (uv.x * self.count.x - y.abs() * 1.6).fract();
                let vein = edge(y, 0.0, 0.05).max(0.6 * edge(side, 0.5, 0.07));
                l.colour = l.colour.lerp(self.mark, 0.5 * vein);
                l.through = 0.55;
                l.rough = 0.55;
            }
            Stuff::Crown => {
                let q = p * self.count.x;
                let c1 = cells(bend(q, 0.5, self.seed), self.seed);
                // each bunch is a small dome: light at its middle, darker at its rim
                let near = 1.0 / (1.0 + (px * self.count.x * 2.0).powi(2));
                let bunch = lerp(0.5, 1.0 - c1.0.min(1.0), near);
                l.colour = self.base.lerp(self.mark, 0.35 * unit(c1.2) * near) * (0.7 + 0.45 * bunch) * (0.68 + 0.4 * normal.y);
                l.through = 0.5;
                l.rough = 0.85;
            }
            Stuff::Ground => {
                let flat = ss(0.55, 0.85, normal.y);
                l.colour = self.mark.lerp(self.base, flat) * (0.85 + 0.5 * fbm(p * self.count.x, 5.0, self.seed));
                l.rough = 1.0;
            }
        }
        if self.sheen > 0.0 {
            // a film on the feather: the hue moves a little with the angle, and dark feathers show it best
            let film = oklch(0.50, 0.13, self.sheen_hue + 0.16 * (1.0 - facing));
            let dark = 1.0 - ss(0.15, 0.7, l.colour.max_element());
            l.colour = l.colour.lerp(film, self.sheen * lerp(0.12, 0.6, dark) * ss(0.15, 0.6, noise(p * (9.0 / self.size), 9) * 0.5 + 0.6));
            l.metal = 0.4 * self.sheen * dark;
            l.rough *= 1.0 - 0.45 * self.sheen;
        }
        l
    }
}
