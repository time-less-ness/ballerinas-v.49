//! Ferns, palms and great leaves by shape.

use crate::form::bodies::frond::{Frond, Habit::*, Parts};

crate::recipes! { Frond, Frond, Parts;
    "fern" [] ["Ferns and broad leaves", "Ferns and big leaves, more", "Ferns, mosses with stems and small green things", "Small plants", "Ferns, palms and great leaves", "Giant ferns and leaf plants"]
        { fronds: 5.0, 14.0; length: 0.5, 1.2; arch: 0.6, 1.4; coil: 1.0, 5.0; age: 0.6, 1.0; leaflets: 14.0, 30.0; side: 0.15, 0.3; low: 0.2, 0.6; high: 0.6, 1.2; depth: 2.0, 3.0; leaflet_angle: 60.0, 85.0; leaflet_width: 0.15, 0.3; leaflet_droop: 0.1, 0.3; } {} {};
    "palm" ["palm"] ["Palms and crown plants", "Palms, ferns and stalks"]
        { fronds: 16.0, 28.0; length: 0.4, 0.55; stem: 1.8, 3.0; stem_width: 0.05, 0.07; arch: 1.8, 2.6; coil: 0.0, 0.0; age: 0.8, 1.0; leaflets: 40.0, 70.0; side: 0.15, 0.22; low: 0.1, 0.3; high: 0.3, 0.6; depth: 1.0, 1.0; leaflet_angle: 55.0, 75.0; leaflet_width: 0.06, 0.1; leaflet_droop: 0.5, 0.8; ring_stem: 0.6, 1.0; hair: 0.0, 0.0; } {} { stalk: 0.2 };
    "tree fern" ["tree fern"] ["Tree ferns and giant leaves"]
        { fronds: 10.0, 18.0; length: 0.3, 0.36; stem: 0.7, 1.3; stem_width: 0.06, 0.1; arch: 0.8, 1.4; coil: 3.0, 6.0; age: 0.6, 0.85; leaflets: 24.0, 40.0; side: 0.13, 0.2; low: 0.3, 0.5; high: 0.5, 0.8; depth: 2.0, 3.0; leaflet_angle: 70.0, 85.0; leaflet_width: 0.18, 0.28; leaflet_droop: 0.1, 0.3; hair: 0.6, 1.0; ring_stem: 0.0, 0.2; } {} { stalk: 0.1 };
    "cycad" ["cycad", "sago"] []
        { fronds: 14.0, 26.0; length: 0.3, 0.34; stem: 0.2, 0.45; stem_width: 0.15, 0.2; arch: 0.2, 0.6; coil: 0.0, 0.0; age: 0.7, 1.0; leaflets: 30.0, 50.0; side: 0.1, 0.15; low: 0.0, 0.2; high: 0.4, 0.7; depth: 1.0, 1.0; leaflet_angle: 50.0, 70.0; leaflet_width: 0.07, 0.12; leaflet_droop: 0.0, 0.15; gloss: 0.6, 1.0; ring_stem: 0.5, 1.0; } {} { stalk: 0.12 };
    "banana" ["banana", "plantain"] []
        { fronds: 6.0, 10.0; length: 0.3, 0.36; stem: 0.6, 0.9; stem_width: 0.1, 0.14; arch: 0.8, 1.4; coil: 0.0, 0.0; age: 0.75, 1.0; leaflets: 20.0, 30.0; side: 0.16, 0.22; low: 0.3, 0.5; high: 0.3, 0.5; split_tip: 0.3, 0.7; leaflet_droop: 0.2, 0.5; } {} { habit: &[Whole], stalk: 0.12 };
    "bracken" ["bracken"] []
        { fronds: 3.0, 7.0; length: 0.6, 1.2; stem: 0.0, 0.0; arch: 1.0, 1.6; coil: 2.0, 5.0; age: 0.85, 1.0; leaflets: 12.0, 20.0; side: 0.25, 0.4; low: 0.05, 0.2; high: 0.8, 1.2; depth: 3.0, 3.0; leaflet_angle: 70.0, 85.0; leaflet_width: 0.2, 0.3; leaflet_droop: 0.1, 0.3; } {} { stalk: 0.3 };
    "horsetail" ["horsetail", "joint reed"] []
        { fronds: 10.0, 20.0; length: 0.4, 0.8; stem: 0.0, 0.0; stem_width: 0.04, 0.08; arch: 0.0, 0.3; leaflets: 8.0, 14.0; side: 0.12, 0.2; leaflet_angle: 45.0, 65.0; leaflet_width: 0.02, 0.05; leaflet_droop: 0.3, 0.6; } {} { habit: &[Whorl] };
    "giant leaf" ["giant-leaf", "giant leaf", "elephant ear", "big leaf", "great leaf"] []
        { fronds: 4.0, 8.0; length: 0.9, 1.8; stem: 0.0, 0.0; arch: 0.8, 1.4; leaflets: 16.0, 24.0; side: 0.25, 0.35; low: 0.4, 0.6; high: 0.4, 0.7; split_tip: 0.0, 0.0; leaflet_droop: 0.1, 0.3; } {} { habit: &[Whole], stalk: 0.45 };
}
