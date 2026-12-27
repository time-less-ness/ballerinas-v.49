//! The family of flocks. A style is a short list of numbers, so a new one is a few lines. A recipe names its way.

use Form::*;
use Rhythm::*;

/// The form that the group keeps in the air
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Form {
    /// Boids and nothing more
    Free,
    /// Two arms behind a leader. Each one flies in the air that the one before pushes up.
    Vee,
    /// One row, low: the beat runs along it
    Row,
    /// Turns in warm air that rises, then glides to the next place
    Circle,
    /// Stands in the air at one point, then darts to the next
    Dart,
}

/// When the wings beat and when they rest
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rhythm {
    /// Beats, with a rare short glide
    Steady,
    /// Some beats, a glide, some beats
    FlapGlide,
    /// Some beats, then closed wings: the way goes up and down in waves. Small birds of trees.
    Bound,
    /// Open wings for a long time
    Soar,
    /// Always
    Hover,
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub form: Form,
    pub rhythm: Rhythm,
    /// How many are in the air, for kinds that like to be alone and kinds that like company
    pub count: (f32, f32),
    /// How many are on the ground
    pub feeding: f32,
    /// To the nearest neighbour, in wing spans
    pub gap: f32,
    /// The three rules of boids: accelerations, as parts of g
    pub apart: f32,
    pub align: f32,
    pub cohere: f32,
    /// Its own will, the same unit
    pub wander: f32,
    /// Metres over the ground: least and most
    pub height: (f32, f32),
    /// The group stays about so near to its home, in metres
    pub roam: f32,
    /// Seconds between two frights for no reason; 0 is never. A fright runs through the group as a wave.
    pub fright: f32,
    /// It leaves when you are so near, in metres for a small bird
    pub shy: f32,
    pub flies: bool,
}

const LOOSE: Style = Style { form: Free, rhythm: Bound, count: (8.0, 34.0), feeding: 11.0, gap: 6.0, apart: 0.9, align: 0.35, cohere: 0.35, wander: 0.30, height: (7.0, 18.0), roam: 45.0, fright: 45.0, shy: 5.0, flies: true };

/// The ways to live together. `Parts::way` of a recipe names one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Way {
    /// Sparrows, finches, tits
    Loose,
    /// Crows, doves, gulls: loose, but no closed wings
    Troop,
    /// Starlings in the evening
    Cloud,
    /// Small waders: fast, low, and all turn as one
    Shore,
    /// Geese, swans, cranes
    Vee,
    /// Pelicans, flamingos
    Row,
    /// Vultures, eagles, storks
    Circle,
    /// Falcons, owls, kingfishers: one or two
    Lone,
    /// Hummingbirds
    Dart,
    /// Bats and swallows: each hunts for itself in one crowd
    Swarm,
    /// Ostriches, penguins: on foot only
    Foot,
    /// Hens and quails: on foot, and a short loud flight if you come near
    Flush,
}

impl Way {
    pub const fn style(self) -> Style {
        match self {
            Way::Loose => LOOSE,
            Way::Troop => Style { rhythm: FlapGlide, count: (6.0, 40.0), feeding: 14.0, gap: 5.0, align: 0.4, height: (9.0, 26.0), roam: 60.0, wander: 0.22, shy: 7.0, ..LOOSE },
            Way::Cloud => Style { rhythm: Steady, count: (350.0, 700.0), feeding: 34.0, gap: 3.2, apart: 1.1, align: 0.75, cohere: 0.75, wander: 0.10, height: (24.0, 38.0), roam: 42.0, fright: 9.0, ..LOOSE },
            Way::Shore => Style { rhythm: Steady, count: (90.0, 260.0), feeding: 26.0, gap: 3.0, apart: 1.1, align: 1.0, cohere: 0.7, wander: 0.10, height: (4.0, 13.0), roam: 55.0, fright: 6.0, shy: 9.0, ..LOOSE },
            Way::Vee => Style { form: Vee, rhythm: Steady, count: (9.0, 27.0), feeding: 16.0, gap: 2.5, wander: 0.03, height: (26.0, 44.0), roam: 130.0, fright: 0.0, shy: 11.0, ..LOOSE },
            Way::Row => Style { form: Row, rhythm: FlapGlide, count: (6.0, 15.0), feeding: 14.0, gap: 2.5, wander: 0.03, height: (5.0, 12.0), roam: 110.0, fright: 0.0, shy: 11.0, ..LOOSE },
            Way::Circle => Style { form: Circle, rhythm: Soar, count: (5.0, 14.0), feeding: 6.0, gap: 5.0, wander: 0.05, height: (30.0, 110.0), roam: 110.0, fright: 0.0, shy: 10.0, ..LOOSE },
            Way::Lone => Style { rhythm: FlapGlide, count: (1.0, 3.0), feeding: 3.0, gap: 40.0, align: 0.0, cohere: 0.0, wander: 0.3, height: (10.0, 32.0), roam: 70.0, fright: 0.0, shy: 9.0, ..LOOSE },
            Way::Dart => Style { form: Dart, rhythm: Hover, count: (5.0, 14.0), feeding: 0.0, gap: 8.0, height: (0.5, 3.2), roam: 14.0, fright: 0.0, shy: 1.2, ..LOOSE },
            Way::Swarm => Style { rhythm: FlapGlide, count: (70.0, 260.0), feeding: 0.0, gap: 7.0, apart: 1.0, align: 0.12, cohere: 0.25, wander: 0.95, height: (6.0, 24.0), roam: 40.0, fright: 0.0, ..LOOSE },
            Way::Foot => Style { count: (0.0, 0.0), feeding: 17.0, gap: 2.0, shy: 7.0, flies: false, ..LOOSE },
            Way::Flush => Style { rhythm: FlapGlide, count: (0.0, 0.0), feeding: 14.0, gap: 4.0, height: (2.5, 5.0), roam: 40.0, shy: 4.0, ..LOOSE },
        }
    }
}
