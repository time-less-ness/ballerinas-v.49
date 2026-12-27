//! Cacti and fat plants by shape.

use crate::form::bodies::succulent::{Parts, Succulent};

crate::recipes! { Succulent, Succulent, Parts;
    "cactus" [] ["Succulents", "Cacti and drop plants", "Cacti and succulents", "Desert giants with stored water", "Giant fat plants"]
        { ribs: 8.0, 24.0; rib: 0.08, 0.2; spines: 2.0, 8.0; spine_length: 0.08, 0.3; leaf_thick: 0.2, 0.5; } {} {};
    "barrel" ["barrel"] []
        { size: 0.4, 0.8; tall: 1.1, 1.6; ribs: 18.0, 28.0; rib: 0.12, 0.2; arms: 0.0, 0.0; spines: 4.0, 8.0; spine_length: 0.15, 0.3; spine_curve: 0.3, 0.8; wool: 0.3, 0.8; flower: 0.3, 1.0; } {} {};
    "column" ["column", "saguaro", "organ pipe", "pillar"] []
        { size: 0.4, 1.0; tall: 8.0, 12.0; ribs: 12.0, 20.0; rib: 0.08, 0.15; arms: 1.0, 5.0; arm_height: 0.35, 0.6; spines: 3.0, 5.0; spine_length: 0.05, 0.12; } {} {};
    "agave" ["agave", "century"] []
        { size: 0.8, 1.6; leaves: 25.0, 50.0; leaf_thick: 0.25, 0.4; leaf_width: 0.5, 0.8; leaf_curl: 0.0, 0.4; spines: 3.0, 6.0; spine_length: 0.2, 0.4; wax: 0.4, 0.9; mast: 0.0, 3.5; offsets: 0.0, 3.0; } {} {};
    "prickly pear" ["prickly", "pad", "paddle"] []
        { size: 0.8, 1.5; leaves: 8.0, 20.0; leaf_width: 0.5, 0.9; leaf_thick: 0.3, 0.6; spines: 1.0, 3.0; flower: 0.3, 1.0; } {} {};
    "aloe" ["aloe"] []
        { size: 0.4, 0.7; leaves: 14.0, 24.0; leaf_thick: 0.3, 0.5; leaf_width: 0.3, 0.5; leaf_curl: -0.6, 0.0; spines: 1.0, 3.0; spots: 0.2, 0.6; offsets: 3.0, 8.0; mast: 0.6, 1.5; } {} { clump: true };
}
