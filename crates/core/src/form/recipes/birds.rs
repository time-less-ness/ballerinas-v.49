//! Birds: real plans of Earth, and what other worlds make of them.
#![allow(clippy::excessive_precision)]

use crate::form::bodies::flyer::{Flyer, Marks::*, Parts, Tail::*, Tone};
use crate::form::parts::{Beak::*, Crest, Eye, Foot};
use crate::form::surface::Stuff;
use crate::motion::Way;

crate::recipes! { Flyer, Flyer, Parts;
    // ------------------------------------------------ small birds of trees and hedges
    "songbird" [] ["Small birds and flyers", "Singers", "Birds of cities and ruins", "Town and roof birds", "Birds at a moment"]
        { body: 0.42, 0.55; wing_long: 3.5, 5.0; leg: 0.35, 0.5; head: 0.32, 0.4; tail: 0.5, 0.8; body_round: 0.5, 0.9; eye_size: 0.2, 0.3; talons: 0.0, 0.3; webbed: 0.0, 0.0; tail_fan: 0.0, 0.3; }
        { fur_length: 0.0, 0.05; } { stand: 0.55 };
    "sparrow" ["sparrow", "finch", "bunting", "grosbeak", "canary"] []
        { body: 0.45, 0.56; wing_long: 3.6, 4.6; leg: 0.3, 0.42; head: 0.35, 0.4; beak: 0.3, 0.45; beak_width: 0.5, 0.8; tail: 0.5, 0.75; body_round: 0.6, 0.9; eye_size: 0.2, 0.26; webbed: 0.0, 0.0; }
        { fur_length: 0.0, 0.03; } { beak: &[Cone], stand: 0.5 };
    "wren" ["wren"] []
        { body: 0.5, 0.62; wing_long: 2.8, 3.6; leg: 0.45, 0.6; beak: 0.4, 0.6; tail: 0.3, 0.45; body_round: 0.9, 1.0; eye_size: 0.24, 0.3; tail_fan: 0.3, 0.6; }
        { stripe: 0.7, 1.0; scale: 25.0, 60.0; } { beak: &[Tweezer], tone: &[Tone::Brown, Tone::Rust], marks: &[Pattern, Counter], stand: 0.35 };
    "robin" ["robin", "nightingale", "redstart", "thrush"] []
        { body: 0.44, 0.54; leg: 0.5, 0.65; beak: 0.3, 0.42; tail: 0.5, 0.7; body_round: 0.7, 1.0; eye_size: 0.26, 0.32; }
        { fur_length: 0.0, 0.03; } { beak: &[Tweezer], marks: &[Bib, Hood, Counter], stand: 0.6 };
    "tit" ["tit", "chickadee", "bushtit"] []
        { body: 0.48, 0.6; leg: 0.4, 0.5; beak: 0.18, 0.28; tail: 0.6, 1.1; body_round: 0.95, 1.0; head: 0.38, 0.4; eye_size: 0.22, 0.28; }
        { fur_length: 0.02, 0.06; } { beak: &[Cone, Tweezer], marks: &[Cap, Mask, Bib], stand: 0.4 };
    "warbler" ["warbler", "gleaner", "reed singer", "songster"] []
        { body: 0.4, 0.5; leg: 0.38, 0.5; beak: 0.3, 0.42; beak_width: 0.1, 0.25; tail: 0.55, 0.8; body_round: 0.4, 0.6; }
        {} { beak: &[Tweezer], tone: &[Tone::Soft, Tone::Vivid, Tone::Brown], stand: 0.4 };
    "oriole" ["oriole", "tanager", "blackbird", "starling", "jackdaw"] []
        { body: 0.42, 0.52; leg: 0.4, 0.5; beak: 0.5, 0.7; beak_width: 0.2, 0.35; tail: 0.6, 0.8; }
        { gloss: 0.4, 1.0; } { beak: &[Dagger, Cone], tone: &[Tone::Black, Tone::Vivid, Tone::Vivid], marks: &[Hood, WingBar, Pied, Plain], stand: 0.5, way: Way::Cloud };
    "swallow" ["swallow", "swift", "martin"] ["Small hunters of the air"]
        { body: 0.3, 0.38; wing_long: 7.0, 10.0; sweep: 25.0, 45.0; tip_round: 0.0, 0.1; tip_slots: 0.0, 0.0; leg: 0.1, 0.18; beak: 0.1, 0.2; beak_width: 0.6, 0.8; tail: 0.6, 1.3; tail_fork: 0.6, 1.0; body_round: 0.1, 0.4; }
        { sheen: 0.0, 0.7; } { beak: &[Gape], foot: &[Foot::Hang, Foot::Perch], tone: &[Tone::Black, Tone::Grey, Tone::Brown], marks: &[Counter, Bib, Collar], stand: 0.3, way: Way::Swarm };
    "fantail" ["fan-tail"] []
        { tail: 0.9, 1.3; tail_fan: 0.8, 1.0; body: 0.38, 0.48; beak: 0.2, 0.35; leg: 0.4, 0.55; }
        {} { beak: &[Gape, Tweezer], marks: &[TailBand, Counter, Mask], stand: 0.3 };
    "waxwing" ["waxwing", "crest bird", "crested"] []
        { crest: 0.7, 1.0; body: 0.44, 0.54; beak: 0.2, 0.35; tail: 0.4, 0.6; body_round: 0.6, 0.9; }
        {} { crest: &[Crest::Swept, Crest::Fan, Crest::Plume], marks: &[Mask, TailBand, Counter], stand: 0.6 };
    "shrike" ["shrike", "butcher bird", "impaler"] []
        { body: 0.4, 0.5; beak: 0.35, 0.5; beak_width: 0.35, 0.5; tail: 0.8, 1.1; head: 0.36, 0.4; }
        { contrast: 0.7, 1.0; } { beak: &[Hook], marks: &[Mask, Pied], tone: &[Tone::Grey, Tone::White, Tone::Rust], stand: 0.6, way: Way::Lone };

    // ------------------------------------------------ trunk, hole and fruit
    "woodpecker" ["wood-tapper", "drummer", "woodpecker", "sapsucker", "sap sipper", "taps", "climber"] ["Birds of trunk and branch"]
        { body: 0.45, 0.58; beak: 0.7, 1.0; beak_width: 0.15, 0.3; crest: 0.4, 1.0; leg: 0.25, 0.4; tail: 0.45, 0.6; tail_fork: 0.0, 0.3; talons: 0.3, 0.6; }
        { contrast: 0.7, 1.0; } { beak: &[Dagger], crest: &[Crest::Swept], foot: &[Foot::Climb], tail: &[Wedge], marks: &[Cap, Pattern, Pied], stand: 0.85 };
    "nuthatch" ["nuthatch", "creeper", "acorn", "bark-peeler"] []
        { body: 0.44, 0.56; beak: 0.5, 0.75; tail: 0.2, 0.4; leg: 0.25, 0.35; head: 0.36, 0.4; }
        {} { beak: &[Dagger, Tweezer], marks: &[Mask, Counter], tone: &[Tone::Grey, Tone::Brown], stand: 0.1 };
    "crossbill" ["cone opener", "crossed beak", "sideways beak"] []
        { body: 0.46, 0.56; beak: 0.45, 0.6; beak_width: 0.4, 0.6; }
        {} { beak: &[Cross], tone: &[Tone::Rust, Tone::Soft], stand: 0.4 };
    "parrot" ["parrot", "talker", "lorikeet", "lovebird", "cage bird"] []
        { body: 0.44, 0.54; beak: 0.5, 0.7; beak_width: 0.5, 0.75; beak_curve: 0.8, 1.0; tail: 0.7, 1.7; head: 0.38, 0.4; leg: 0.2, 0.3; crest: 0.0, 0.7; tail_fork: 0.0, 0.2; }
        { gloss: 0.2, 0.7; } { beak: &[Parrot], eye: &[Eye::Bare, Eye::Ring], foot: &[Foot::Climb], tail: &[Wedge], tone: &[Tone::Vivid], marks: &[Hood, WingBar, Bib, Cap], stand: 0.75, way: Way::Troop };
    "toucan" ["toucan", "rainbow beak", "mostly beak", "barbet"] []
        { body: 0.42, 0.52; beak: 1.2, 1.5; beak_width: 0.6, 0.8; beak_curve: 0.3, 0.7; tail: 0.6, 0.9; leg: 0.25, 0.35; }
        { contrast: 0.8, 1.0; } { beak: &[Banana], eye: &[Eye::Bare], foot: &[Foot::Climb], tone: &[Tone::Black], marks: &[Bib, Mask], stand: 0.5, way: Way::Troop };
    "hornbill" ["casque", "hammer-beak", "drum beak"] []
        { beak: 1.1, 1.5; beak_width: 0.4, 0.7; beak_curve: 0.4, 0.8; tail: 0.8, 1.3; body: 0.4, 0.5; }
        {} { beak: &[Casque], eye: &[Eye::Bare], marks: &[Pied, TailBand, Hood], tone: &[Tone::Black, Tone::Grey], stand: 0.45, way: Way::Troop };
    "kingfisher" ["kingfisher"] []
        { body: 0.46, 0.58; beak: 1.0, 1.35; beak_width: 0.3, 0.5; beak_curve: -0.1, 0.1; head: 0.4, 0.4; leg: 0.1, 0.18; tail: 0.2, 0.45; crest: 0.0, 0.6; body_round: 0.6, 0.9; tail_fork: 0.0, 0.0; }
        { sheen: 0.4, 1.0; } { beak: &[Dagger], foot: &[Foot::Hang], tone: &[Tone::Vivid], marks: &[Collar, Counter, Bib], stand: 0.7, way: Way::Lone };
    "bee-eater" ["bee-eater", "bee bird", "motmot", "jacamar"] []
        { body: 0.36, 0.46; beak: 0.8, 1.0; beak_curve: 0.4, 0.7; beak_width: 0.12, 0.25; tail: 0.9, 1.4; leg: 0.1, 0.2; sweep: 15.0, 30.0; }
        { contrast: 0.8, 1.0; } { beak: &[Probe], tail: &[Wire, Wedge], tone: &[Tone::Vivid], marks: &[Mask, Bib, Cap], stand: 0.65, way: Way::Swarm };
    "hoopoe" ["hoopoe", "standard-wing"] []
        { crest: 0.9, 1.0; beak: 0.9, 1.2; beak_curve: 0.3, 0.6; beak_width: 0.1, 0.2; tip_round: 0.8, 1.0; }
        { contrast: 0.9, 1.0; } { beak: &[Probe], crest: &[Crest::Fan], marks: &[Pied, WingBar], tone: &[Tone::Rust], stand: 0.4 };

    // ------------------------------------------------ nectar
    "hummingbird" ["hoverer", "hummer", "hummingbird", "sword-beak"] ["Nectar birds", "Tiny birds and winged things", "Dwarf flyers of a millimetre"]
        { hover: 0.7, 1.0; body: 0.42, 0.54; wing_long: 5.0, 7.5; sweep: 15.0, 35.0; beak: 0.8, 1.5; beak_width: 0.05, 0.12; leg: 0.05, 0.12; tail: 0.4, 0.8; body_round: 0.3, 0.6; eye_size: 0.2, 0.28; tip_slots: 0.0, 0.0; }
        { sheen: 0.7, 1.0; } { beak: &[Needle], foot: &[Foot::Hang], tone: &[Tone::Vivid], marks: &[Bib, Hood, Counter], stand: 0.7, way: Way::Dart };
    "sunbird" ["sun-bird", "sickle-beak", "nectar bird", "flower piercer"] []
        { body: 0.4, 0.5; beak: 0.7, 1.2; beak_width: 0.08, 0.16; beak_curve: 0.5, 1.0; tail: 0.5, 1.4; leg: 0.35, 0.45; }
        { sheen: 0.5, 1.0; } { beak: &[Needle], tail: &[Wedge, Wire, Square], tone: &[Tone::Vivid], marks: &[Bib, Hood], stand: 0.6, way: Way::Dart };
    "racket-tail" ["racket-tail", "comet-tail", "two flags", "streamer-tail"] []
        { tail: 1.6, 2.4; tail_ribbon: 0.0, 0.0; tail_fan: 0.0, 0.1; tail_fork: 0.0, 0.0; beak: 0.5, 0.9; beak_width: 0.06, 0.15; body: 0.4, 0.5; }
        { sheen: 0.6, 1.0; } { beak: &[Needle], tail: &[Wire], tone: &[Tone::Vivid, Tone::White], stand: 0.6, way: Way::Lone };

    // ------------------------------------------------ show
    "paradise bird" ["paradise", "disc", "quetzal", "lyre", "green train", "bride", "parade"] ["Birds with gifts of colour", "Dancers and singers"]
        { tail: 1.0, 2.2; body: 0.42, 0.52; crest: 0.3, 1.0; beak: 0.35, 0.6; }
        { sheen: 0.4, 1.0; contrast: 0.8, 1.0; } { crest: &[Crest::Crown, Crest::Plume, Crest::Pompom, Crest::Fan], tail: &[Wire, Ribbon, Wheel, Wedge], tone: &[Tone::Vivid, Tone::Vivid, Tone::Black, Tone::Rust], stand: 0.6, way: Way::Lone };
    "peacock" ["peacock", "wheel", "fan-body"] []
        { tail: 1.6, 2.4; tail_fan: 0.9, 1.0; neck: 0.6, 0.9; crest: 0.7, 1.0; body: 0.4, 0.5; leg: 0.7, 0.9; head: 0.18, 0.24; beak: 0.35, 0.5; }
        { eye_spot: 0.8, 1.0; sheen: 0.7, 1.0; } { crest: &[Crest::Crown], tail: &[Wheel], beak: &[Cone], foot: &[Foot::Run], tone: &[Tone::Vivid], marks: &[Counter, Hood], stand: 0.35, way: Way::Flush };
    "pheasant" ["pheasant", "sword-tail", "tail longer"] []
        { tail: 1.6, 2.5; body: 0.5, 0.65; wing_long: 2.5, 3.5; leg: 0.55, 0.75; beak: 0.35, 0.5; head: 0.2, 0.26; }
        { scale: 15.0, 40.0; contrast: 0.7, 1.0; } { tail: &[Wedge], beak: &[Cone], eye: &[Eye::Bare], foot: &[Foot::Run], marks: &[Hood, Collar, Pattern], tone: &[Tone::Rust, Tone::Brown, Tone::Vivid], stand: 0.25, way: Way::Flush };
    "bower bird" ["bower", "strutter", "duel", "courtship", "courting"] []
        { body: 0.46, 0.56; leg: 0.5, 0.7; beak: 0.4, 0.55; tail_fan: 0.3, 0.8; }
        { sheen: 0.3, 0.8; gloss: 0.6, 1.0; } { beak: &[Cone, Hook], tail: &[Round, Square], foot: &[Foot::Run, Foot::Perch], stand: 0.45, way: Way::Flush };

    // ------------------------------------------------ hunters
    "eagle" ["eagle", "eaglet", "hawk", "hunter", "raptor"] ["Hunting birds"]
        { body: 0.32, 0.42; wing_long: 4.5, 6.5; tip_slots: 4.0, 7.0; tip_round: 0.6, 1.0; beak: 0.5, 0.65; beak_width: 0.4, 0.6; beak_curve: 0.6, 1.0; talons: 0.8, 1.0; leg: 0.45, 0.65; tail: 0.6, 0.9; head: 0.26, 0.32; eye_size: 0.14, 0.2; }
        { contrast: 0.5, 1.0; } { beak: &[Hook], eye: &[Eye::Brow], foot: &[Foot::Grab], tail: &[Round, Square], tone: &[Tone::Brown, Tone::Brown, Tone::Rust, Tone::Grey], marks: &[Hood, Pattern, TailBand, Counter], stand: 0.8, way: Way::Circle };
    "falcon" ["falcon", "falconet", "kestrel", "dive hunter", "hobby"] []
        { body: 0.36, 0.44; wing_long: 6.0, 8.5; sweep: 25.0, 45.0; tip_slots: 0.0, 1.0; tip_round: 0.0, 0.2; beak: 0.35, 0.45; talons: 0.8, 1.0; tail: 0.6, 0.9; leg: 0.35, 0.5; eye_size: 0.2, 0.27; head: 0.3, 0.36; }
        { stripe: 0.6, 1.0; contrast: 0.6, 1.0; } { beak: &[Hook], eye: &[Eye::Bare, Eye::Bead], foot: &[Foot::Grab], tone: &[Tone::Grey, Tone::Rust, Tone::Brown], marks: &[Mask, Pattern, Counter], stand: 0.85, way: Way::Lone };
    "kite" ["kite-like", "fork-tail", "twin-tail"] []
        { body: 0.3, 0.38; wing_long: 6.0, 8.0; tail: 0.9, 1.3; tail_fork: 0.8, 1.0; talons: 0.6, 0.9; tip_slots: 3.0, 5.0; }
        {} { beak: &[Hook], foot: &[Foot::Grab], tail: &[Fork], tone: &[Tone::Rust, Tone::Grey, Tone::White], stand: 0.65, way: Way::Circle };
    "owl" ["owl", "owlet", "barn ghost"] ["Night flyers and small owls"]
        { body: 0.36, 0.46; head: 0.4, 0.4; eye_size: 0.36, 0.4; beak: 0.2, 0.3; beak_width: 0.2, 0.35; talons: 0.7, 1.0; tail: 0.3, 0.5; body_round: 0.8, 1.0; neck: 0.0, 0.0; tip_round: 0.8, 1.0; wing_long: 4.0, 5.5; leg: 0.3, 0.5; tail_fork: 0.0, 0.0; }
        { fur_length: 0.0, 0.06; scale: 14.0, 40.0; } { beak: &[Stub], eye: &[Eye::Owl], foot: &[Foot::Grab], tail: &[Round], crest: &[Crest::Tufts], tone: &[Tone::Brown, Tone::Rust, Tone::Grey, Tone::White], marks: &[Pattern, Counter], stand: 1.0, way: Way::Lone };
    "nightjar" ["nightjar", "night jar", "frogmouth", "moth catcher", "potoo", "oilbird"] []
        { body: 0.42, 0.52; head: 0.36, 0.4; beak: 0.2, 0.3; beak_width: 0.7, 0.8; eye_size: 0.3, 0.4; leg: 0.06, 0.14; tail: 0.7, 0.95; wing_long: 5.5, 7.0; }
        { scale: 20.0, 60.0; warp: 0.4, 0.8; contrast: 0.4, 0.8; } { beak: &[Gape], eye: &[Eye::Ring], foot: &[Foot::Hang], tone: &[Tone::Brown, Tone::Grey], marks: &[Pattern], stand: 0.2, way: Way::Lone };
    "vulture" ["vulture", "condor", "carrion", "bare neck"] []
        { body: 0.3, 0.38; wing_long: 5.0, 7.0; tip_slots: 6.0, 8.0; tip_round: 0.8, 1.0; neck: 0.4, 0.7; beak: 0.7, 0.9; beak_width: 0.35, 0.5; beak_curve: 0.6, 0.9; talons: 0.4, 0.6; head: 0.22, 0.28; tail: 0.4, 0.6; }
        { contrast: 0.6, 1.0; } { beak: &[Hook], eye: &[Eye::Brow, Eye::Bare], foot: &[Foot::Perch], tone: &[Tone::Black, Tone::Brown], marks: &[Collar, Hood], stand: 0.6, way: Way::Circle };
    "secretary" ["secretary", "snake-stamp", "snake-stamping"] []
        { leg: 1.5, 1.8; crest: 0.8, 1.0; tail: 1.0, 1.5; neck: 0.4, 0.6; beak: 0.5, 0.6; }
        {} { beak: &[Hook], eye: &[Eye::Brow], crest: &[Crest::Plume, Crest::Fan], foot: &[Foot::Run], tail: &[Wedge], tone: &[Tone::Grey], marks: &[Pied, Mask], stand: 0.5, way: Way::Lone };

    // ------------------------------------------------ water and shore
    "heron" ["heron", "fisher", "bittern", "egret", "stalker", "white plume"] ["Wading birds"]
        { body: 0.3, 0.4; neck: 0.9, 1.2; leg: 1.3, 1.8; beak: 1.0, 1.3; beak_width: 0.15, 0.3; beak_curve: 0.0, 0.1; head: 0.2, 0.26; tail: 0.2, 0.35; crest: 0.4, 1.0; body_round: 0.0, 0.3; webbed: 0.0, 0.0; tip_round: 0.8, 1.0; }
        {} { beak: &[Dagger], foot: &[Foot::Lily, Foot::Perch], crest: &[Crest::Plume, Crest::Swept], tone: &[Tone::Grey, Tone::White, Tone::Soft], marks: &[Cap, Counter, Bib], stand: 0.55, way: Way::Lone };
    "crane" ["crane", "stork", "dancer in snow", "marsh king"] []
        { body: 0.34, 0.42; neck: 0.8, 1.1; leg: 1.5, 2.0; beak: 0.8, 1.2; beak_width: 0.2, 0.3; head: 0.18, 0.24; tail: 0.3, 0.5; tip_slots: 5.0, 7.0; }
        { contrast: 0.8, 1.0; } { beak: &[Dagger], foot: &[Foot::Run], crest: &[Crest::Crown, Crest::Swept], tone: &[Tone::White, Tone::Grey], marks: &[Pied, Hood, Cap], stand: 0.35, way: Way::Vee };
    "flamingo" ["flamingo", "pink filterer", "comb"] []
        { body: 0.32, 0.4; neck: 1.1, 1.2; leg: 1.8, 2.0; beak: 0.8, 1.0; beak_curve: 0.9, 1.0; beak_width: 0.4, 0.5; head: 0.2, 0.24; webbed: 1.0, 1.0; tail: 0.15, 0.25; }
        {} { beak: &[Hook], foot: &[Foot::Web], tone: &[Tone::Vivid, Tone::Soft], marks: &[Plain, Pied], stand: 0.4, way: Way::Row };
    "ibis" ["ibis", "bent-bill", "crooked-bill", "curlew", "down-curved"] []
        { beak: 1.2, 1.5; beak_curve: 0.8, 1.0; beak_width: 0.15, 0.25; neck: 0.6, 0.8; leg: 0.9, 1.3; head: 0.22, 0.28; tail: 0.25, 0.4; }
        {} { beak: &[Probe], tone: &[Tone::White, Tone::Rust, Tone::Black], marks: &[Hood, Pied, Plain], stand: 0.4, way: Way::Vee };
    "spoonbill" ["spoon-bill", "spoon-beak", "sifter", "sweeper"] []
        { beak: 1.1, 1.4; beak_width: 0.6, 0.8; beak_curve: -0.1, 0.1; neck: 0.7, 1.0; leg: 1.0, 1.4; head: 0.22, 0.28; }
        {} { beak: &[Spoon], crest: &[Crest::Swept, Crest::Plume], tone: &[Tone::White, Tone::Soft], stand: 0.4, way: Way::Row };
    "shoebill" ["shoe-bill", "boat-bill", "marsh starer"] []
        { beak: 1.1, 1.3; beak_width: 0.75, 0.8; head: 0.34, 0.4; neck: 0.4, 0.6; leg: 1.0, 1.3; crest: 0.3, 0.6; }
        {} { beak: &[Shoe], eye: &[Eye::Ring], crest: &[Crest::Swept], tone: &[Tone::Grey], marks: &[Counter, Plain], stand: 0.7, way: Way::Lone };
    "sandpiper" ["wader", "probe", "wave chaser", "shore bird", "shore runner", "stilt", "prober"] ["Shore and stream birds"]
        { body: 0.4, 0.5; leg: 0.7, 1.3; beak: 0.8, 1.4; beak_width: 0.1, 0.2; neck: 0.25, 0.5; tail: 0.3, 0.45; wing_long: 6.0, 8.0; sweep: 15.0, 30.0; head: 0.26, 0.32; }
        { scale: 20.0, 50.0; } { beak: &[Probe], foot: &[Foot::Run, Foot::Perch], tone: &[Tone::Brown, Tone::Grey, Tone::Rust], marks: &[Counter, Pattern], stand: 0.2, way: Way::Shore };
    "plover" ["plover", "turnstone", "picker", "beach runner"] []
        { body: 0.42, 0.52; leg: 0.55, 0.75; beak: 0.25, 0.38; head: 0.34, 0.4; eye_size: 0.26, 0.32; body_round: 0.6, 0.9; tail: 0.3, 0.5; }
        { contrast: 0.8, 1.0; } { beak: &[Dagger, Cone], foot: &[Foot::Run], marks: &[Collar, Mask], tone: &[Tone::Brown, Tone::Grey], stand: 0.25, way: Way::Shore };
    "jacana" ["trotter", "lily", "long-toed", "giant toes"] []
        { leg: 0.9, 1.2; beak: 0.5, 0.65; neck: 0.4, 0.6; tail: 0.2, 1.4; }
        {} { foot: &[Foot::Lily], beak: &[Dagger], tone: &[Tone::Rust, Tone::Black], marks: &[Hood, Bib, Cap], stand: 0.3, way: Way::Flush };
    "gull" ["gull", "tern", "skua", "seabird", "petrel", "storm bird"] ["Birds of the sea"]
        { body: 0.32, 0.42; wing_long: 7.0, 10.0; sweep: 12.0, 28.0; tip_round: 0.0, 0.2; tip_slots: 0.0, 0.0; beak: 0.5, 0.7; beak_width: 0.25, 0.4; beak_curve: 0.1, 0.4; leg: 0.32, 0.48; webbed: 1.0, 1.0; tail: 0.35, 0.6; head: 0.26, 0.32; neck: 0.15, 0.3; talons: 0.0, 0.1; crest: 0.0, 0.0; tail_fan: 0.0, 0.3; }
        { contrast: 0.6, 1.0; fur_length: 0.0, 0.0; } { beak: &[Dagger, Hook], tail: &[Square, Fork], foot: &[Foot::Web], tone: &[Tone::White, Tone::White, Tone::Grey, Tone::Brown], marks: &[Counter, Hood, Cap, Pied], stand: 0.2, way: Way::Troop };
    "albatross" ["albatross", "wind rider", "glider", "frigate"] []
        { body: 0.22, 0.3; wing_long: 10.0, 12.0; sweep: 5.0, 18.0; tip_round: 0.0, 0.2; tip_slots: 0.0, 0.0; beak: 0.8, 1.0; beak_width: 0.3, 0.4; webbed: 1.0, 1.0; tail: 0.3, 0.5; glide_ratio: 18.0, 25.0; head: 0.24, 0.3; leg: 0.3, 0.4; }
        {} { beak: &[Hook], tail: &[Round, Wedge], foot: &[Foot::Web], tone: &[Tone::White, Tone::Grey, Tone::Brown], marks: &[Pied, Counter], stand: 0.2, way: Way::Circle };
    "puffin" ["puffin", "auk", "clown-beak", "cliff diver"] []
        { body: 0.5, 0.62; beak: 0.5, 0.65; beak_width: 0.4, 0.5; beak_curve: 0.2, 0.5; wing_long: 4.0, 5.5; webbed: 1.0, 1.0; leg: 0.2, 0.3; tail: 0.12, 0.2; body_round: 0.8, 1.0; head: 0.34, 0.4; }
        { contrast: 1.0, 1.0; belly_light: 0.6, 0.6; belly_width: 0.9, 1.0; } { beak: &[Parrot, Banana], foot: &[Foot::Web], tone: &[Tone::Black], marks: &[Counter, Mask, Bib], stand: 0.95, way: Way::Troop };
    "penguin" ["penguin", "ice diver", "flightless ice"] []
        { body: 0.65, 0.7; wing_long: 3.5, 4.5; beak: 0.5, 0.8; beak_width: 0.15, 0.3; webbed: 1.0, 1.0; leg: 0.12, 0.2; tail: 0.12, 0.2; head: 0.24, 0.3; body_round: 0.6, 0.9; swim: 1.0, 1.0; }
        { contrast: 1.0, 1.0; belly_light: 0.6, 0.6; belly_width: 0.9, 1.0; } { beak: &[Dagger], foot: &[Foot::Web], tail: &[Wedge], crest: &[Crest::Swept, Crest::Tufts], tone: &[Tone::Black, Tone::Grey], marks: &[Counter, Hood, Bib], stand: 1.3, way: Way::Foot };
    "pelican" ["pelican", "pouch-beak", "bucket beak", "throat-balloon", "throat bag"] []
        { beak: 1.3, 1.5; beak_width: 0.5, 0.7; neck: 0.6, 0.9; leg: 0.3, 0.4; webbed: 1.0, 1.0; tail: 0.2, 0.3; head: 0.26, 0.32; body: 0.36, 0.44; tip_slots: 4.0, 7.0; }
        {} { beak: &[Pouch], foot: &[Foot::Web], tone: &[Tone::White, Tone::Grey, Tone::Soft], marks: &[Pied, Hood], stand: 0.3, way: Way::Row };
    "duck" ["duck", "duckling", "drake", "eider", "teal", "mallard"] []
        { body: 0.46, 0.58; beak: 0.55, 0.7; beak_width: 0.5, 0.7; beak_curve: -0.1, 0.1; neck: 0.3, 0.45; leg: 0.22, 0.32; webbed: 1.0, 1.0; tail: 0.2, 0.35; body_round: 0.6, 0.9; wing_long: 5.5, 7.5; head: 0.26, 0.32; swim: 1.0, 1.0; }
        { contrast: 0.7, 1.0; sheen: 0.0, 0.6; } { beak: &[Flat], foot: &[Foot::Web], tail: &[Wedge, Round], marks: &[Hood, Collar, Bib, WingBar], tone: &[Tone::Brown, Tone::Grey, Tone::White, Tone::Rust], stand: 0.05, way: Way::Vee };
    "swan" ["swan", "goose", "cygnet"] []
        { body: 0.4, 0.5; neck: 0.8, 1.2; beak: 0.5, 0.65; beak_width: 0.4, 0.6; webbed: 1.0, 1.0; leg: 0.35, 0.5; tail: 0.2, 0.3; head: 0.2, 0.25; body_round: 0.5, 0.8; }
        {} { beak: &[Flat], foot: &[Foot::Web], tail: &[Round, Wedge], tone: &[Tone::White, Tone::White, Tone::Grey, Tone::Black], marks: &[Plain, Hood, Collar], stand: 0.08, way: Way::Vee };
    "cormorant" ["cormorant", "black fisher", "diver", "grebe"] []
        { neck: 0.6, 0.9; beak: 0.7, 0.9; beak_width: 0.2, 0.3; webbed: 1.0, 1.0; leg: 0.22, 0.3; tail: 0.4, 0.6; body: 0.44, 0.54; head: 0.22, 0.26; swim: 1.0, 1.0; }
        { gloss: 0.6, 1.0; sheen: 0.2, 0.6; } { beak: &[Saw, Hook], foot: &[Foot::Web, Foot::Lobe], tail: &[Wedge], crest: &[Crest::Swept, Crest::Tufts], tone: &[Tone::Black, Tone::Brown], marks: &[Bib, Mask, Plain], stand: 0.75, way: Way::Vee };
    "skimmer" ["skimmer", "knife-beak", "scissor-beak"] []
        { beak: 1.0, 1.3; beak_width: 0.4, 0.5; wing_long: 9.0, 11.0; leg: 0.2, 0.3; webbed: 1.0, 1.0; tail: 0.4, 0.5; tail_fork: 0.5, 0.8; }
        { contrast: 1.0, 1.0; belly_light: 0.6, 0.6; } { beak: &[Skimmer], foot: &[Foot::Web], tone: &[Tone::Black], marks: &[Counter, Mask], stand: 0.15, way: Way::Row };
    "oystercatcher" ["oyster", "red-bill", "crab-cracking"] []
        { beak: 0.9, 1.1; beak_width: 0.2, 0.3; leg: 0.5, 0.65; tail: 0.3, 0.4; body: 0.44, 0.52; }
        { contrast: 1.0, 1.0; belly_light: 0.6, 0.6; } { beak: &[Dagger], foot: &[Foot::Run], tone: &[Tone::Black], marks: &[Hood, Counter, WingBar], stand: 0.2, way: Way::Shore };
    "rail" ["rail", "crake", "dipper", "coot"] []
        { leg: 0.5, 0.8; beak: 0.35, 0.8; tail: 0.15, 0.3; body_round: 0.6, 0.9; wing_long: 2.5, 3.5; neck: 0.3, 0.4; }
        {} { beak: &[Dagger, Cone], foot: &[Foot::Lily, Foot::Lobe], tail: &[Wedge], tone: &[Tone::Black, Tone::Brown, Tone::Grey], stand: 0.25, way: Way::Flush };

    // ------------------------------------------------ on the ground
    "hen" ["hen", "rooster", "cock", "grouse", "turkey", "scratch bird"] ["Ground birds", "Birds of the ground"]
        { body: 0.55, 0.7; body_round: 0.8, 1.0; leg: 0.45, 0.65; beak: 0.35, 0.5; beak_width: 0.35, 0.5; crest: 0.6, 1.0; tail: 0.5, 0.9; neck: 0.35, 0.55; head: 0.2, 0.26; wing_long: 2.0, 3.0; webbed: 0.0, 0.0; }
        { sheen: 0.0, 0.4; } { beak: &[Cone], crest: &[Crest::Comb], eye: &[Eye::Bare], foot: &[Foot::Run], tail: &[Wedge, Round], tone: &[Tone::Rust, Tone::Brown, Tone::White, Tone::Black], stand: 0.3, way: Way::Flush };
    "quail" ["quail", "partridge", "ptarmigan", "button"] []
        { body: 0.6, 0.7; body_round: 1.0, 1.0; leg: 0.3, 0.42; beak: 0.25, 0.35; beak_width: 0.4, 0.5; tail: 0.12, 0.25; head: 0.26, 0.32; neck: 0.1, 0.2; crest: 0.0, 1.0; wing_long: 2.2, 3.0; }
        { scale: 20.0, 50.0; } { beak: &[Cone], crest: &[Crest::Plume], foot: &[Foot::Run], tail: &[Round], marks: &[Mask, Pattern, Bib], tone: &[Tone::Brown, Tone::Grey, Tone::Rust], stand: 0.3, way: Way::Flush };
    "ostrich" ["ostrich", "plain runner", "browser", "blue runner", "forest kicker", "moa"] []
        { neck: 1.0, 1.2; leg: 1.3, 1.7; wing_long: 1.5, 2.0; head: 0.16, 0.2; beak: 0.5, 0.7; beak_width: 0.5, 0.7; body: 0.62, 0.7; body_round: 0.8, 1.0; talons: 0.3, 0.5; tail: 0.1, 0.35; eye_size: 0.28, 0.36; span: 0.9, 1.8; }
        { fur_length: 0.09, 0.16; } { beak: &[Flat, Cone], crest: &[Crest::Helmet, Crest::Pompom], foot: &[Foot::Run], tail: &[Round], cover: &[Stuff::Fur], tone: &[Tone::Black, Tone::Brown, Tone::Grey], marks: &[Hood, Pied, Plain], stand: 0.25, way: Way::Foot };
    "terror bird" ["terror", "useless wings"] []
        { neck: 0.7, 1.0; leg: 1.2, 1.5; beak: 1.0, 1.3; beak_width: 0.5, 0.7; beak_curve: 0.8, 1.0; head: 0.34, 0.4; wing_long: 1.5, 2.0; body: 0.6, 0.7; talons: 0.9, 1.0; crest: 0.4, 1.0; }
        {} { beak: &[Hook], eye: &[Eye::Brow], crest: &[Crest::Swept, Crest::Fan], foot: &[Foot::Grab], stand: 0.35, way: Way::Foot };
    "kiwi" ["round nose-bill", "hair feathers", "kiwi", "forgot to fly"] []
        { beak: 1.2, 1.5; beak_width: 0.1, 0.2; tail: 0.0, 0.0; wing_long: 1.5, 1.8; body: 0.65, 0.7; body_round: 1.0, 1.0; leg: 0.5, 0.65; head: 0.22, 0.28; neck: 0.2, 0.3; eye_size: 0.08, 0.14; }
        { fur_length: 0.12, 0.2; } { beak: &[Probe], foot: &[Foot::Run], cover: &[Stuff::Fur], tone: &[Tone::Brown, Tone::Grey], marks: &[Plain], stand: 0.25, way: Way::Foot };
    "roadrunner" ["roadrunner", "runner", "runner bird", "road-crossing"] []
        { leg: 0.8, 1.1; tail: 1.0, 1.4; crest: 0.6, 1.0; beak: 0.7, 0.9; beak_width: 0.2, 0.3; neck: 0.4, 0.6; body: 0.44, 0.54; wing_long: 2.5, 3.5; }
        { stripe: 0.8, 1.0; } { beak: &[Hook, Dagger], crest: &[Crest::Swept], foot: &[Foot::Climb, Foot::Run], tail: &[Wedge], tone: &[Tone::Brown], marks: &[Pattern], stand: 0.15, way: Way::Foot };
    "dove" ["dove", "pigeon"] []
        { body: 0.44, 0.54; head: 0.22, 0.26; beak: 0.35, 0.45; beak_width: 0.15, 0.25; neck: 0.25, 0.35; leg: 0.28, 0.38; body_round: 0.6, 0.9; tail: 0.5, 0.75; tip_round: 0.2, 0.4; crest: 0.0, 0.0; }
        { sheen: 0.1, 0.5; } { beak: &[Tweezer], eye: &[Eye::Ring, Eye::Bare], tail: &[Round, Square], marks: &[Collar, WingBar, TailBand, Hood], tone: &[Tone::Grey, Tone::Soft, Tone::White, Tone::Brown], stand: 0.4, way: Way::Troop };
    "crow" ["crow", "raven", "magpie", "thief", "jay"] []
        { body: 0.42, 0.5; beak: 0.65, 0.85; beak_width: 0.35, 0.5; beak_curve: 0.2, 0.4; leg: 0.42, 0.55; tail: 0.6, 1.0; tip_slots: 4.0, 6.0; tip_round: 0.6, 0.9; head: 0.28, 0.34; }
        { gloss: 0.7, 1.0; sheen: 0.2, 0.6; } { beak: &[Dagger, Hook], tone: &[Tone::Black, Tone::Black, Tone::Grey], marks: &[Plain, Pied, Hood], tail: &[Wedge, Round], stand: 0.4, way: Way::Troop };
    "chick" ["chick", "nestling", "fledgling", "baby", "young", "down ball", "runt"] ["Chicks, eggs just open, and fledglings"]
        { body: 0.6, 0.7; head: 0.4, 0.4; eye_size: 0.3, 0.4; body_round: 1.0, 1.0; wing_long: 1.5, 2.2; tail: 0.0, 0.1; beak: 0.2, 0.3; beak_width: 0.4, 0.8; leg: 0.35, 0.5; neck: 0.0, 0.1; crest: 0.0, 0.3; }
        { fur_length: 0.12, 0.2; contrast: 0.2, 0.7; } { beak: &[Cone, Gape], cover: &[Stuff::Fur], tone: &[Tone::Soft, Tone::Grey, Tone::Brown, Tone::White], marks: &[Plain, Cap, Pattern], crest: &[Crest::Pompom], stand: 0.6, way: Way::Foot };
    "snow bird" ["snow", "ice", "frost", "polar", "hoarfrost"] ["Birds of snow and ice"]
        { body_round: 0.9, 1.0; body: 0.5, 0.62; beak: 0.2, 0.4; leg: 0.25, 0.4; neck: 0.05, 0.15; tail: 0.3, 0.5; }
        { fur_length: 0.05, 0.12; } { tone: &[Tone::White, Tone::White, Tone::Grey], marks: &[Cap, Pied, Plain, Mask], stand: 0.4, way: Way::Troop };
    "giant bird" ["giant", "roc", "thunder bird"] ["Giant birds", "Giant flyers", "Flyers of great size", "Large birds and flyers", "Large flyers", "Flyers at rest or at work on the ground", "Birds doing something"]
        { body: 0.28, 0.4; wing_long: 5.0, 8.0; tip_slots: 4.0, 8.0; tip_round: 0.5, 1.0; beak: 0.6, 1.1; head: 0.22, 0.32; talons: 0.4, 1.0; leg: 0.5, 1.0; neck: 0.3, 0.8; }
        {} { beak: &[Hook, Dagger, Shoe, Casque], eye: &[Eye::Brow, Eye::Ring, Eye::Bare], foot: &[Foot::Grab, Foot::Perch], crest: &[Crest::Swept, Crest::Fan, Crest::Helmet, Crest::Comb], stand: 0.5, way: Way::Circle };
}
