//! Animals on legs (WALKER). The first recipe is for all items that no other recipe takes.
//!
//! How to add an animal:
//!
//! 1. Find the item in data/ObjectCatalogue (for example "goat-like climber", L21: the level is 1 m, so `length`
//!    1.2 is 1.2 m). Choose one or two words of its name for the recipe ("goat", "ibex").
//! 2. Copy the recipe that is nearest (a deer for a goat), give it a new name and the words.
//! 3. Make the ranges smaller until the shape is right: the inputs are in `bodies/walker.rs`, with their units.
//!    A range must stay inside the range of the formula (the test `recipes_fit` tells you).
//! 4. Choose the parts: `stance` (Hoof, Paw, Pad, Claw, Pillar), `horn`, `ear`, `carry` (the tail), `cover`
//!    (Fur, Skin, Scales), `marks`, `tone`. A part that is not there: add a line to its table in `parts/`.
//! 5. Choose `band` (how the group lives, `motion/habit.rs`) and `act` (its own movement). A new movement: add it
//!    to `Act` with its gains (what the bones do), to `Stride::show` (the film and the stage) and to the step of
//!    `Herd` (when it does it).
//! 6. Look: `make draw ITEM="goat-like climber"`, `make film ITEM="goat-like climber"`, and
//!    `make shot ARGS="--mode=land --bare --item=goat-like climber"`. Compare with photos. Then `make test`.

use crate::form::bodies::walker::{Carry::*, Marks::*, Parts, Tone, Walker};
use crate::form::parts::{Ear, Eye, Horn, Stance};
use crate::form::surface::Stuff;
use crate::motion::{Act, Band};

crate::recipes! { Walker, Walker, Parts;
    "beast" [] ["Hoofed and grazing animals", "Hunters on legs", "Small mammals and like", "Large walkers"]
        { leg: 0.6, 1.3; leg_width: 0.05, 0.12; foot: 0.5, 2.0; body_deep: 0.35, 0.55; body_long: 0.6, 0.9; belly: 0.3, 0.7; neck: 0.3, 1.0; head: 0.25, 0.4; snout: 0.4, 0.9; jaw: 0.3, 0.6; ears: 0.2, 0.6; eye_size: 0.1, 0.2; tail: 0.2, 1.0; }
        {} {};

    // #1 deer: long thin legs on hoofs, a neck that rises, antlers, a white flag of a tail. Runs in bounds.
    "deer" ["deer", "stag", "elk", "fawn"] ["Forest browsers"]
        { length: 1.4, 1.8; legs: 4.0, 4.0; leg: 1.1, 1.25; leg_width: 0.04, 0.055; foot: 0.5, 1.0; claws: 0.0, 0.0; body_deep: 0.42, 0.5; body_long: 0.8, 0.9; back_arch: 0.0, 0.1; belly: 0.3, 0.5;
          neck: 0.8, 1.0; neck_curve: 0.2, 0.4; head: 0.28, 0.32; snout: 0.6, 0.8; jaw: 0.2, 0.3; horns: 2.0, 2.0; horn_length: 0.6, 0.9; ears: 0.45, 0.6; eye_size: 0.18, 0.24; eyes_front: 0.0, 0.1;
          tail: 0.12, 0.2; tail_fluff: 0.5, 0.8; plates: 0.0, 0.0; mane: 0.0, 0.0; muscle: 0.3, 0.5; wool: 0.0, 0.0; speed: 12.0, 18.0; meat_eater: 0.0, 0.0; }
        { fur_length: 0.01, 0.03; contrast: 0.2, 0.5; belly_light: 0.3, 0.6; }
        { stance: &[Stance::Hoof], horn: &[Horn::Antler], ear: &[Ear::Point], carry: &[Up], cover: &[Stuff::Fur], marks: &[Counter, Rump], tone: &[Tone::Brown, Tone::Rust, Tone::Earth], act: Act::Bound, band: Band::Herd };

    // #8 wolf: deep chest, thin waist, long muzzle, bushy tail that hangs. A pack that trots in a line, and howls.
    "wolf" ["wolf", "dog", "hound", "jackal", "coyote"] ["Pack hunters"]
        { length: 1.1, 1.4; legs: 4.0, 4.0; leg: 1.0, 1.15; leg_width: 0.05, 0.07; foot: 1.0, 1.5; claws: 0.3, 0.5; body_deep: 0.45, 0.55; body_long: 0.75, 0.85; back_arch: 0.0, 0.1; belly: 0.1, 0.3;
          neck: 0.5, 0.7; neck_curve: -0.3, 0.0; head: 0.3, 0.35; snout: 0.8, 1.0; jaw: 0.5, 0.7; ears: 0.35, 0.45; eye_size: 0.15, 0.2; eyes_front: 0.5, 0.7;
          tail: 0.55, 0.7; tail_fluff: 0.5, 0.8; plates: 0.0, 0.0; mane: 0.1, 0.3; muscle: 0.4, 0.6; wool: 0.0, 0.0; speed: 14.0, 18.0; meat_eater: 0.9, 1.0; }
        { fur_length: 0.04, 0.07; contrast: 0.4, 0.7; belly_light: 0.3, 0.6; }
        { stance: &[Stance::Paw], ear: &[Ear::Point], carry: &[Hang], cover: &[Stuff::Fur], marks: &[Points, Counter, Saddle], tone: &[Tone::Grey, Tone::Earth, Tone::Brown], act: Act::Howl, band: Band::Pack };

    // #10 bear: heavy, a hump at the shoulders, small round ears, flat feet with long claws. Stands up to look.
    "bear" ["bear"] ["Bears and big solitary beasts"]
        { length: 1.7, 2.2; legs: 4.0, 4.0; leg: 0.8, 0.95; leg_width: 0.12, 0.16; foot: 2.0, 3.0; claws: 0.7, 1.0; body_deep: 0.45, 0.5; body_long: 0.8, 0.95; back_arch: 0.0, 0.2; hump: 0.05, 0.12; belly: 0.7, 0.9;
          neck: 0.25, 0.4; neck_curve: -0.5, -0.2; head: 0.36, 0.42; snout: 0.4, 0.55; jaw: 0.6, 0.8; ears: 0.15, 0.22; eye_size: 0.08, 0.12; eyes_front: 0.5, 0.6;
          tail: 0.05, 0.1; tail_fluff: 0.0, 0.0; plates: 0.0, 0.0; mane: 0.0, 0.0; muscle: 0.8, 1.0; wool: 0.0, 0.0; speed: 10.0, 14.0; meat_eater: 0.6, 0.8; }
        { fur_length: 0.08, 0.14; contrast: 0.0, 0.3; belly_light: 0.0, 0.2; }
        { stance: &[Stance::Pad], ear: &[Ear::Round], carry: &[Hang], cover: &[Stuff::Fur], marks: &[Plain, Counter], tone: &[Tone::Brown, Tone::Black, Tone::Earth], act: Act::Rear, band: Band::Lone };

    // #13 two-leg raptor: a level body over two bird legs, a long stiff tail, small arms, a large head with teeth
    "raptor" ["raptor", "sickle claw", "two-leg terror"] []
        { length: 1.3, 1.8; legs: 2.0, 2.0; leg: 1.0, 1.25; leg_width: 0.06, 0.09; foot: 2.0, 3.0; claws: 0.8, 1.0; upright: 0.0, 0.0; body_deep: 0.45, 0.55; body_long: 0.6, 0.75; belly: 0.2, 0.4;
          neck: 0.7, 0.9; neck_curve: 0.3, 0.6; head: 0.4, 0.45; snout: 0.8, 1.0; jaw: 0.8, 1.0; ears: 0.05, 0.1; eye_size: 0.12, 0.16; eyes_front: 0.3, 0.5;
          tail: 1.4, 1.8; tail_fluff: 0.0, 0.0; arms: 2.0, 2.0; horns: 0.0, 0.0; plates: 0.0, 0.0; muscle: 0.6, 0.8; wool: 0.0, 0.0; speed: 14.0, 20.0; meat_eater: 1.0, 1.0; }
        { fur_length: 0.0, 0.01; contrast: 0.4, 0.8; gloss: 0.2, 0.5; }
        { stance: &[Stance::Claw], ear: &[Ear::Hole], eye: &[Eye::Ring, Eye::Brow], carry: &[Level], cover: &[Stuff::Scales], marks: &[Pattern, Counter, Stripe], tone: &[Tone::Earth, Tone::Brown, Tone::Soft], act: Act::Sprint, band: Band::Pack };

    // #28 mouse: a round body on short legs, a pointed snout, large round ears and eyes, a long bare tail
    "mouse" ["mouse", "rat", "vole", "shrew"] ["Mice of many trades"]
        { length: 0.8, 1.1; legs: 4.0, 4.0; leg: 0.15, 0.22; leg_width: 0.06, 0.08; foot: 1.0, 1.5; claws: 0.2, 0.4; body_deep: 0.5, 0.6; body_long: 0.7, 0.8; belly: 0.7, 0.9;
          neck: 0.1, 0.2; neck_curve: -0.3, 0.0; head: 0.42, 0.45; snout: 0.8, 1.0; jaw: 0.2, 0.3; ears: 0.5, 0.7; eye_size: 0.28, 0.35; eyes_front: 0.0, 0.1;
          tail: 1.3, 1.6; tail_fluff: 0.0, 0.0; horns: 0.0, 0.0; plates: 0.0, 0.0; muscle: 0.0, 0.2; speed: 2.0, 4.0; meat_eater: 0.0, 0.2; }
        { fur_length: 0.03, 0.06; contrast: 0.1, 0.4; belly_light: 0.3, 0.6; }
        { stance: &[Stance::Pad], ear: &[Ear::Round], carry: &[Trail], cover: &[Stuff::Fur], marks: &[Counter, Plain], tone: &[Tone::Brown, Tone::Grey, Tone::Sand, Tone::Earth], act: Act::Dash, band: Band::Crowd };

    // #23 elephant: a huge body on columns, large flat ears, a trunk to the ground, tusks
    "elephant" ["elephant", "mammoth"] []
        { length: 0.5, 0.65; legs: 4.0, 4.0; leg: 0.9, 1.0; leg_width: 0.17, 0.21; foot: 3.0, 4.0; claws: 0.0, 0.0; body_deep: 0.5, 0.55; body_long: 0.75, 0.85; back_arch: 0.1, 0.25; belly: 0.7, 0.9;
          neck: 0.05, 0.12; neck_curve: 0.0, 0.2; head: 0.42, 0.45; snout: 0.3, 0.5; jaw: 0.3, 0.5; trunk: 0.9, 1.0; tusks: 2.0, 2.0; ears: 0.7, 0.8; eye_size: 0.04, 0.06; eyes_front: 0.0, 0.2;
          tail: 0.35, 0.45; tail_fluff: 0.1, 0.25; horns: 0.0, 0.0; plates: 0.0, 0.0; mane: 0.0, 0.0; muscle: 0.6, 0.8; wool: 0.0, 0.0; speed: 5.0, 7.0; meat_eater: 0.0, 0.0; }
        { fur_length: 0.0, 0.005; contrast: 0.0, 0.15; }
        { stance: &[Stance::Pillar], ear: &[Ear::Flap], carry: &[Hang], cover: &[Stuff::Skin], marks: &[Plain, Plain, Counter], tone: &[Tone::Grey, Tone::Earth], act: Act::Trunk, band: Band::Herd };
}
