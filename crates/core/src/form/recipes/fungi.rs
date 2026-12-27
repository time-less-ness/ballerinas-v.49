//! Mushrooms and shelf fungi by shape.

use crate::form::bodies::fungus::{Fungus, Parts};

crate::recipes! { Fungus, Fungus, Parts;
    "mushroom" [] ["Fungi", "Mushrooms and toadstools", "Mushrooms with caps", "Small fungi", "Large fungi", "Giant mushrooms"]
        { cap: 0.6, 1.5; stem_width: 0.15, 0.35; gills: 30.0, 80.0; } {} {};
    "giant cap" ["giant cap", "toadstool", "fly agaric"] []
        { height: 0.3, 0.45; cap: 1.2, 2.0; dome: 0.4, 0.8; cap_power: 0.5, 1.0; stem_width: 0.15, 0.25; bulb: 0.3, 0.7; ring: 0.5, 1.0; ring_height: 0.7, 0.85; gills: 40.0, 80.0; warts: 0.3, 0.8; count: 1.0, 1.0; hue: 0.0, 0.1; gill_hue: 0.8, 1.0; } {} {};
    "bracket" ["bracket", "shelf"] ["Shelf, coral and jelly fungi", "Shelves, crusts and balls"]
        { height: 0.3, 0.6; cap: 1.0, 1.8; shelf: 0.9, 1.0; count: 4.0, 9.0; bands: 2.0, 3.0; hue: 0.08, 0.15; dome: 0.2, 0.6; } {} {};
    "mushroom ring" ["ring", "fairy"] []
        { height: 0.3, 0.4; cap: 0.8, 1.2; dome: 0.4, 0.8; stem_width: 0.15, 0.25; count: 10.0, 20.0; hue: 0.1, 0.16; gill_hue: 0.6, 0.9; } {} { ring: true };
}
