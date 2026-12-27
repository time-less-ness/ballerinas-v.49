//! Flowers by shape.

use crate::form::bodies::flower::{Flower, Form::*, Parts};

crate::recipes! { Flower, Flower, Parts;
    "flower" [] ["Large flowers", "Flowers", "Tall garden and meadow flowers", "Flowers of meadow and field", "Flowers of the forest floor", "Garden flowers", "Small flowers"]
        { open: 40.0, 90.0; petal_width: 0.4, 0.9; centre_size: 0.1, 0.3; } {} {};
    "sunflower" ["sunflower"] []
        { size: 1.4, 2.4; petals: 21.0, 34.0; rings: 2.0, 3.0; petal_width: 0.25, 0.4; petal_tip: 0.6, 1.0; open: 85.0, 95.0; curl: -0.2, 0.2; tube: 0.0, 0.0; centre_size: 0.45, 0.6; centre_dome: 0.1, 0.3; blooms: 1.0, 1.0; hue: 0.27, 0.31; tip_hue: 0.27, 0.3; throat_hue: 0.0, 0.15; } {} { form: &[Stems] };
    "foxglove" ["foxglove", "spire", "bell spike"] []
        { size: 0.9, 1.5; petals: 5.0, 5.0; open: 20.0, 40.0; tube: 0.7, 1.0; petal_width: 0.8, 1.2; curl: -0.8, -0.4; blooms: 20.0, 40.0; hue: 0.85, 0.95; throat_hue: 0.5, 0.8; spots: 0.5, 1.0; centre_size: 0.03, 0.06; } {} { form: &[Spire] };
    "poppy" ["poppy"] []
        { size: 2.0, 3.0; petals: 4.0, 4.0; rings: 1.0, 1.0; open: 55.0, 75.0; curl: 0.1, 0.4; petal_width: 1.0, 1.2; petal_tip: 1.5, 2.5; ruffle: 0.2, 0.5; tube: 0.0, 0.0; centre_size: 0.12, 0.2; centre_dome: 0.4, 0.8; throat_hue: 0.0, 0.1; hue: 0.06, 0.09; blooms: 1.0, 3.0; stamens: 10.0, 30.0; stamen_length: 0.2, 0.4; } {} { form: &[Stems] };
    "daisy" ["daisy", "aster"] []
        { size: 1.0, 2.0; petals: 13.0, 21.0; rings: 1.0, 1.0; petal_width: 0.2, 0.3; petal_tip: 0.8, 1.2; open: 85.0, 100.0; tube: 0.0, 0.0; centre_size: 0.3, 0.4; centre_dome: 0.3, 0.6; throat_hue: 0.85, 1.0; blooms: 3.0, 8.0; } {} { form: &[Stems], pale: 1.0 };
    "night flower" ["glowing", "night flower", "glow flower", "moon flower"] ["Night flowers", "Night and glow flowers"]
        { size: 0.5, 1.0; petals: 5.0, 8.0; open: 60.0, 85.0; curl: 0.2, 0.6; petal_width: 0.5, 0.8; centre_size: 0.1, 0.2; blooms: 3.0, 8.0; hue: 0.55, 0.75; throat_hue: 0.8, 1.0; glow: 0.6, 1.0; } {} { form: &[Stems] };
}
