//! Wings of skin: bats, flying reptiles, small dragons.

use crate::form::bodies::flyer::{Flyer, Marks::*, Parts, Tail::*, Tone};
use crate::form::parts::{Beak::*, Crest, Eye, Foot};
use crate::form::surface::Stuff;
use crate::motion::Way;

crate::recipes! { Flyer, Flyer, Parts;
    "bat" ["bat", "echo flyer", "night visitor", "cave flyer"] ["Small bats and skin wings", "Skin wings"]
        { skin_wing: 1.0, 1.0; fingers: 4.0, 4.0; beak: 0.0, 0.0; body: 0.26, 0.36; wing_long: 4.0, 6.0; leg: 0.2, 0.3; tail: 0.1, 0.5; head: 0.34, 0.4; body_round: 0.5, 0.9; neck: 0.0, 0.1; crest: 0.0, 0.0; }
        { fur_length: 0.1, 0.18; } { eye: &[Eye::Bead], foot: &[Foot::Hang], cover: &[Stuff::Fur], tone: &[Tone::Brown, Tone::Black, Tone::Grey, Tone::Rust], marks: &[Plain, Counter, Mask], stand: 0.4, way: Way::Swarm };
    "fruit bat" ["fruit bat", "flying fox", "fox-face", "fig"] []
        { skin_wing: 1.0, 1.0; fingers: 4.0, 4.0; beak: 0.0, 0.0; body: 0.24, 0.3; wing_long: 4.5, 6.0; eye_size: 0.26, 0.34; head: 0.32, 0.38; leg: 0.3, 0.4; tail: 0.0, 0.0; neck: 0.1, 0.2; }
        { fur_length: 0.12, 0.2; contrast: 0.7, 1.0; } { eye: &[Eye::Ring], foot: &[Foot::Grab], cover: &[Stuff::Fur], tone: &[Tone::Rust, Tone::Brown], marks: &[Hood, Collar, Bib], stand: 0.5, way: Way::Swarm };
    "pterosaur" ["pterosaur", "sail wing", "crest-head", "crane-tall", "wing walker", "leather-wing", "skin wing", "sail-wing"] ["Skin-winged flyers"]
        { skin_wing: 1.0, 1.0; fingers: 1.0, 1.0; beak: 1.1, 1.5; beak_width: 0.2, 0.35; crest: 0.7, 1.0; body: 0.18, 0.26; wing_long: 7.0, 11.0; neck: 0.6, 1.2; head: 0.34, 0.4; leg: 0.5, 0.8; tail: 0.0, 0.3; sweep: 10.0, 30.0; }
        { gloss: 0.1, 0.4; fur_length: 0.0, 0.05; } { beak: &[Dagger, Saw, Skimmer], eye: &[Eye::Ring], crest: &[Crest::Helmet], foot: &[Foot::Perch], cover: &[Stuff::Skin, Stuff::Fur], marks: &[Counter, Pattern, Hood], stand: 0.35, way: Way::Circle };
    "dragon" ["dragon", "dragon-like", "drake of"] []
        { skin_wing: 1.0, 1.0; fingers: 3.0, 5.0; beak: 0.5, 0.8; beak_width: 0.6, 0.8; beak_curve: 0.0, 0.3; body: 0.3, 0.4; neck: 0.8, 1.2; tail: 1.2, 2.2; talons: 0.9, 1.0; leg: 0.55, 0.8; wing_long: 3.0, 4.5; head: 0.26, 0.34; crest: 0.6, 1.0; eye_size: 0.12, 0.18; }
        { gloss: 0.3, 0.7; fur_length: 0.0, 0.0; } { beak: &[Saw], eye: &[Eye::Brow], crest: &[Crest::Tufts, Crest::Helmet], foot: &[Foot::Grab], tail: &[Whip], cover: &[Stuff::Scales], tone: &[Tone::Vivid, Tone::Black, Tone::Rust, Tone::Soft], marks: &[Counter, Pattern], stand: 0.25, way: Way::Lone };
    "gliding lizard" ["lizard", "rib wings", "frog", "squirrel", "sail-membrane"] []
        { skin_wing: 1.0, 1.0; fingers: 5.0, 5.0; legs: 4.0, 4.0; beak: 0.0, 0.0; body: 0.45, 0.6; wing_long: 1.8, 2.6; tail: 1.0, 1.8; leg: 0.3, 0.4; }
        {} { eye: &[Eye::Ring], foot: &[Foot::Climb], tail: &[Whip], cover: &[Stuff::Scales, Stuff::Skin], tone: &[Tone::Vivid, Tone::Soft, Tone::Brown], marks: &[Pattern, Counter], stand: 0.0, way: Way::Troop };
    "ray" ["sky ray", "manta", "eagle-ray", "only wing", "night sheet"] []
        { skin_wing: 1.0, 1.0; fingers: 1.0, 2.0; beak: 0.0, 0.0; legs: 0.0, 0.0; body: 0.3, 0.45; wing_long: 2.0, 3.0; tail: 1.2, 2.4; neck: 0.0, 0.0; head: 0.3, 0.4; crest: 0.0, 0.0; body_round: 0.0, 0.2; }
        { gloss: 0.5, 1.0; belly_light: 0.5, 0.6; } { tail: &[Whip], cover: &[Stuff::Skin], tone: &[Tone::Grey, Tone::Black, Tone::Soft], marks: &[Counter, Pattern], stand: 0.0, way: Way::Circle };
}
