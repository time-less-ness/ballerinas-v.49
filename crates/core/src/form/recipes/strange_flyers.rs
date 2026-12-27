//! Plans that Earth does not have.

use crate::form::bodies::flyer::{Flyer, Marks::*, Parts, Tail::*, Tone};
use crate::form::parts::{Beak::*, Crest, Eye, Foot};
use crate::form::surface::Stuff;
use crate::motion::Way;

crate::recipes! { Flyer, Flyer, Parts;
    "cross flyer" ["four-wing"] ["Flyers with a strange plan", "Flyers of strange worlds", "Very strange flyers"]
        { wings: 4.0, 4.0; body: 0.3, 0.45; wing_long: 5.0, 9.0; sweep: 0.0, 20.0; }
        { sheen: 0.2, 1.0; } { tone: &[Tone::Vivid, Tone::Soft, Tone::White], crest: &[Crest::Crown, Crest::Fan], stand: 0.4, way: Way::Troop };
    "flower flyer" ["six-wing", "six wings", "flower bird"] []
        { wings: 6.0, 6.0; wing_long: 3.0, 5.0; tip_round: 0.9, 1.0; tail: 0.1, 0.4; hover: 0.5, 1.0; }
        { sheen: 0.3, 0.8; } { tone: &[Tone::Vivid], beak: &[Needle, Stub], marks: &[Pattern, Pied, WingBar], stand: 0.6, way: Way::Dart };
    "spinner" ["three-wing", "five-wing", "spinner", "helicopter"] []
        { wings: 3.0, 5.0; legs: 0.0, 1.0; tail: 0.0, 0.0; body: 0.2, 0.3; wing_long: 4.0, 7.0; }
        {} { tone: &[Tone::Soft, Tone::Brown], stand: 0.9, way: Way::Dart };
    "eternal flyer" ["no legs", "legless", "never lands", "lands only once"] []
        { legs: 0.0, 0.0; wing_long: 10.0, 12.0; body: 0.18, 0.28; glide_ratio: 20.0, 25.0; tail: 0.6, 1.4; tip_round: 0.0, 0.2; }
        {} { tail: &[Fork, Wire], beak: &[Gape, Stub], tone: &[Tone::White, Tone::Grey, Tone::Soft], way: Way::Circle };
    "ribbon flyer" ["ribbon", "kite", "ribbons"] []
        { tail_ribbon: 1.0, 1.0; tail: 1.8, 2.5; body: 0.25, 0.4; }
        { sheen: 0.3, 1.0; } { tail: &[Ribbon], tone: &[Tone::Vivid, Tone::White], stand: 0.5, way: Way::Circle };
    "glass flyer" ["glass", "see-through", "transparent", "translucent", "film"] []
        { skin_wing: 1.0, 1.0; fingers: 3.0, 5.0; }
        { see_through: 0.6, 0.8; gloss: 0.8, 1.0; sheen: 0.5, 1.0; } { cover: &[Stuff::Skin], tone: &[Tone::White, Tone::Soft], marks: &[Plain], way: Way::Swarm };
    "metal flyer" ["metal", "copper", "bronze", "clockwork", "coin"] []
        { metal_sheen: 1.0, 1.0; }
        { gloss: 0.9, 1.0; sheen: 0.8, 1.0; } { cover: &[Stuff::Scales, Stuff::Plumage], beak: &[Hook, Dagger, Saw], tone: &[Tone::Grey, Tone::Rust], stand: 0.6, way: Way::Troop };
    "lantern bird" ["lantern", "lamp-breast", "glow", "glows", "ember", "lit"] []
        { eye_size: 0.25, 0.35; }
        { glow: 0.7, 1.0; } { tone: &[Tone::Black, Tone::Vivid], marks: &[Bib, Pattern, Hood], stand: 0.6, way: Way::Swarm };
    "leaf bird" ["leaf", "twig", "moss", "garden", "stone mimic"] []
        { body: 0.42, 0.55; tail: 0.6, 1.0; tip_round: 0.5, 1.0; }
        { warp: 0.5, 0.8; contrast: 0.3, 0.7; } { tone: &[Tone::Soft, Tone::Brown], marks: &[Pattern], tail: &[Wedge, Round], foot: &[Foot::Climb, Foot::Perch], eye: &[Eye::Bead], stand: 0.7, way: Way::Troop };
}
