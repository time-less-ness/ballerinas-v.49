//! Grasses, reeds and canes by shape.

use crate::form::bodies::grass::{Grass, Head::*, Parts};

crate::recipes! { Grass, Grass, Parts;
    "grass tuft" [] ["Grasses and reeds", "Grass of plains and hills", "Grasses", "Grass, sedge and rush", "Small grasses and blades", "Grass, reeds and hairs of the ground", "Grass-like life of other worlds"]
        { width: 0.01, 0.03; taper: 1.5, 3.0; lean: 0.3, 0.8; blades: 30.0, 120.0; spread: 0.1, 0.3; stiff: 0.3, 0.7; head_length: 0.1, 0.25; } {} {};
    "tall grass" ["tall grass", "fountain grass", "oat", "feather grass", "foxtail", "fox tail", "hare-tail", "love grass", "seed-head", "bent grass", "quaking"] ["Large canes and tall grass"]
        { length: 0.6, 1.1; width: 0.01, 0.02; taper: 1.5, 3.0; lean: 0.4, 0.8; blades: 60.0, 160.0; spread: 0.1, 0.25; stiff: 0.2, 0.5; head: 0.5, 1.0; head_length: 0.15, 0.3; head_droop: 0.3, 0.7; dry: 0.05, 0.3; } {} { head: &[Spray] };
    "reed" ["reed", "cat-tail", "flute reed", "rice"] ["Reeds, canes and water grass"]
        { length: 1.6, 2.6; width: 0.02, 0.035; lean: 0.1, 0.3; blades: 20.0, 50.0; spread: 0.15, 0.3; stiff: 0.7, 1.0; joints: 4.0, 8.0; joint_size: 1.05, 1.2; head: 0.6, 1.0; head_length: 0.12, 0.2; head_fluff: 0.15, 0.45; head_droop: 0.4, 0.8; dry: 0.1, 0.4; } {} { head: &[Plume], stems: 0.6 };
    "pampas" ["pampas", "plume", "feather-head", "cotton-head"] []
        { length: 1.2, 1.8; width: 0.008, 0.015; taper: 2.0, 4.0; lean: 0.6, 1.0; blades: 150.0, 300.0; spread: 0.15, 0.3; stiff: 0.1, 0.3; head: 0.8, 1.0; head_length: 0.2, 0.3; head_fluff: 0.7, 1.0; head_droop: 0.0, 0.3; dry: 0.1, 0.4; } {} { head: &[Plume], stems: 0.06 };
    "wheat" ["wheat", "barley", "corn", "ear", "whisker"] []
        { length: 0.7, 1.1; width: 0.015, 0.025; lean: 0.15, 0.4; blades: 40.0, 90.0; spread: 0.1, 0.2; stiff: 0.5, 0.8; head: 0.8, 1.0; head_length: 0.08, 0.14; head_fluff: 0.0, 0.8; head_droop: 0.2, 0.6; dry: 0.5, 0.9; } {} { head: &[Spike], stems: 0.5 };
    "sedge" ["sedge", "tussock", "bunch grass", "rush"] []
        { length: 0.4, 0.8; width: 0.006, 0.012; taper: 2.0, 4.0; lean: 0.7, 1.1; blades: 150.0, 350.0; spread: 0.15, 0.3; stiff: 0.1, 0.3; fold: 0.5, 1.0; head: 0.2, 0.5; head_length: 0.06, 0.1; dry: 0.2, 0.5; } {} { head: &[Spike], stems: 0.04 };
    "bamboo" ["bamboo", "cane", "sugar-cane", "sugar cane", "jointed pole"] ["Cane, reed and grass giants"]
        { length: 1.5, 3.0; width: 0.02, 0.03; lean: 0.1, 0.3; blades: 60.0, 150.0; spread: 0.2, 0.4; stiff: 0.8, 1.0; joints: 6.0, 12.0; joint_size: 1.15, 1.35; dry: 0.0, 0.3; } {} { cane: true };
    "blue grass" ["blue", "fescue", "silver hair", "needle"] []
        { length: 0.3, 0.45; width: 0.005, 0.01; taper: 1.0, 2.0; lean: 0.6, 1.0; blades: 100.0, 250.0; spread: 0.1, 0.2; stiff: 0.5, 0.8; head: 0.3, 0.6; head_length: 0.15, 0.25; dry: 0.0, 0.15; } {} { head: &[Spray], shift: 0.15 };
    "papyrus" ["papyrus", "umbrella sedge"] []
        { length: 1.4, 2.2; width: 0.02, 0.04; lean: 0.1, 0.3; blades: 10.0, 30.0; spread: 0.2, 0.35; stiff: 0.85, 1.0; head: 0.8, 1.0; head_length: 0.15, 0.22; head_droop: 0.4, 0.8; } {} { head: &[Umbrella], stems: 1.5 };
}
