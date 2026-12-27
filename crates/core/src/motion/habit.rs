//! How animals on legs live together, and the movement that is their own. A recipe names one `Band` and one `Act`.

/// Numbers of a way to live in a group. Lengths are for an animal 1 m long; `herd` scales them.
#[derive(Clone, Copy, Debug)]
pub struct Habit {
    /// How many in a group, for kinds that like to be alone and kinds that like company
    pub count: (f32, f32),
    /// To the nearest neighbour, in body lengths
    pub gap: f32,
    /// How far the group goes from its home, in metres
    pub roam: f32,
    /// It runs when you are so near, in metres
    pub shy: f32,
    /// Parts of the time that it feeds, and that the group lies down
    pub feed: f32,
    pub rest: f32,
    /// The gait when the group goes to a new place: 0 walk, 1 trot
    pub travel: f32,
    /// 0: each goes its own way; 1: each follows the one in front, in a line
    pub follow: f32,
}

const HERD: Habit = Habit { count: (6.0, 18.0), gap: 1.6, roam: 40.0, shy: 22.0, feed: 0.55, rest: 0.12, travel: 0.0, follow: 0.2 };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Band {
    /// Grazers: many, close, all run at once
    Herd,
    /// Hunters: a few, they go in a line at a trot
    Pack,
    /// One, or a mother and a young one
    Lone,
    /// Small animals: many, each for itself
    Crowd,
}

impl Band {
    pub const fn habit(self) -> Habit {
        match self {
            Band::Herd => HERD,
            Band::Pack => Habit { count: (3.0, 7.0), gap: 1.4, roam: 70.0, shy: 30.0, feed: 0.2, rest: 0.2, travel: 1.0, follow: 0.8, ..HERD },
            Band::Lone => Habit { count: (1.0, 2.0), gap: 2.5, roam: 30.0, shy: 26.0, feed: 0.5, rest: 0.15, follow: 0.9, ..HERD },
            Band::Crowd => Habit { count: (5.0, 14.0), gap: 3.0, roam: 3.0, shy: 2.5, feed: 0.5, rest: 0.05, follow: 0.0, ..HERD },
        }
    }
}

/// The movement of its own: one of the five (the others are stand, walk, run and feed)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Sits down and looks round
    Sit,
    /// Runs in bounds with all four feet (deer)
    Bound,
    /// Sits, lifts its head and howls (wolf); the pack goes at a trot
    Howl,
    /// Stands up on its hind legs (bear)
    Rear,
    /// Runs fast on two legs, tail straight (two-leg hunter)
    Sprint,
    /// Runs in short dashes and stops; sits up (mouse)
    Dash,
    /// Swings its trunk up and blows dust (elephant)
    Trunk,
}

/// What the bones do for `act` = 1 and for a full sit (`rest` = -1). Angles in radians.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gains {
    /// How far the body turns up round the hips when it sits or rears
    pub rear: f32,
    /// How far the hips go down when it sits, for a hip height of 1
    pub sit: f32,
    /// The head goes up (+) or down
    pub neck: f32,
    pub jaw: f32,
    /// The ears go back
    pub ears: f32,
    pub tail: f32,
    /// The trunk curls up
    pub trunk: f32,
    pub arms: f32,
}

impl Act {
    pub const fn gains(self) -> Gains {
        let g = Gains { rear: 0.55, sit: 0.4, neck: 0.0, jaw: 0.0, ears: 0.0, tail: 0.0, trunk: 0.0, arms: 0.0 };
        match self {
            Act::Sit => g,
            Act::Bound => Gains { tail: 0.9, ears: -0.3, ..g },
            Act::Howl => Gains { neck: 0.9, jaw: 0.45, ears: 0.4, tail: -0.2, ..g },
            Act::Rear => Gains { rear: 1.2, sit: 0.06, neck: 0.25, jaw: 0.25, arms: 0.6, ..g },
            Act::Sprint => Gains { rear: 0.3, sit: 0.3, neck: -0.25, jaw: 0.4, tail: 0.15, arms: 0.4, ..g },
            Act::Dash => Gains { rear: 1.0, sit: 0.25, neck: 0.3, ears: -0.4, arms: 0.8, ..g },
            Act::Trunk => Gains { rear: 0.25, sit: 0.05, neck: 0.3, ears: -0.6, trunk: 2.0, tail: 0.3, jaw: 0.15, ..g },
        }
    }
}
