//! Trees and bushes by shape. The height is in units of the level: 1.0 is 10 m for a tree (L20), 1 m for a
//! bush (L21). Real trees: a trunk is 1/15 (oak) to 1/50 (birch) of the height.

use crate::form::bodies::tree::{Bark, Habit::*, Parts, Trunk, Tree};

crate::recipes! { Tree, Tree, Parts;
    "broad tree" [] ["Broad trees", "Trees that bear strange fruit"]
        { height: 1.0, 2.2; trunk: 0.035, 0.06; bare: 0.3, 0.42; levels: 6.0, 7.0; fork: 3.0, 3.0; fork_angle: 55.0, 80.0; shrink: 0.72, 0.8; up_pull: 0.05, 0.3; gnarl: 0.2, 0.6; leaf_density: 0.75, 1.0; leaf_size: 0.03, 0.06; crown_width: 0.9, 1.3; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} {};
    "oak" ["oak", "wide shade"] ["Trees of wide shade"]
        { height: 1.2, 2.2; trunk: 0.05, 0.075; bare: 0.28, 0.38; levels: 6.0, 7.0; fork: 3.0, 3.0; fork_angle: 70.0, 90.0; shrink: 0.74, 0.8; up_pull: -0.05, 0.15; gnarl: 0.6, 1.0; leaf_density: 0.8, 1.0; leaf_size: 0.035, 0.06; flare: 0.5, 0.9; crown_width: 1.1, 1.4; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { leaf_long: 1.6 };
    "maple" ["maple", "sycamore"] []
        { height: 1.3, 2.4; trunk: 0.04, 0.06; bare: 0.3, 0.4; levels: 6.0, 7.0; fork: 3.0, 3.0; fork_angle: 50.0, 70.0; shrink: 0.75, 0.8; up_pull: 0.15, 0.35; gnarl: 0.2, 0.4; leaf_density: 0.9, 1.0; leaf_size: 0.04, 0.07; crown_width: 0.9, 1.1; autumn: 0.0, 0.5; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { leaf_long: 1.2, bark: Bark::Smooth };
    "cherry" ["cherry", "blossom", "plum", "almond"] ["Blossom trees"]
        { height: 0.6, 1.0; trunk: 0.05, 0.07; bare: 0.3, 0.4; levels: 5.0, 6.0; fork: 3.0, 3.0; fork_angle: 60.0, 85.0; shrink: 0.7, 0.78; up_pull: 0.1, 0.3; gnarl: 0.3, 0.6; leaf_density: 0.75, 0.95; flowers: 0.7, 1.0; crown_width: 1.2, 1.5; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { leaf_long: 1.5, bark: Bark::Smooth };
    "willow" ["willow", "weeping", "hanging"] ["Trees of wet ground"]
        { height: 1.0, 1.8; trunk: 0.06, 0.09; bare: 0.22, 0.3; levels: 5.0, 6.0; fork: 3.0, 3.0; fork_angle: 60.0, 80.0; shrink: 0.75, 0.82; up_pull: -0.2, 0.0; gnarl: 0.3, 0.6; leaf_density: 0.85, 1.0; leaf_size: 0.05, 0.08; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { habit: &[Weep], leaf_long: 6.0 };
    "birch" ["birch", "white-bark", "aspen"] []
        { height: 1.4, 2.4; trunk: 0.018, 0.028; bare: 0.2, 0.3; levels: 6.0, 7.0; fork: 3.0, 3.0; fork_angle: 40.0, 60.0; shrink: 0.74, 0.8; up_pull: 0.1, 0.3; gnarl: 0.2, 0.4; leaf_density: 0.5, 0.7; leaf_size: 0.02, 0.03; crown_width: 0.6, 0.8; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { leaf_long: 1.4, bark: Bark::White };
    "silver tree" ["silver-leaf", "silver", "grey-leaf"] []
        { height: 1.2, 2.0; trunk: 0.04, 0.06; bare: 0.3, 0.4; levels: 6.0, 7.0; fork: 3.0, 3.0; fork_angle: 55.0, 75.0; shrink: 0.74, 0.8; up_pull: 0.1, 0.3; gnarl: 0.3, 0.5; leaf_density: 0.75, 0.9; crown_width: 1.0, 1.2; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { silver: 0.8, bark: Bark::Smooth };
    "olive" ["olive", "twisted"] []
        { height: 0.5, 0.9; trunk: 0.08, 0.12; bare: 0.25, 0.35; levels: 5.0, 6.0; fork: 3.0, 3.0; fork_angle: 60.0, 85.0; shrink: 0.7, 0.78; up_pull: 0.0, 0.2; gnarl: 0.85, 1.0; trunks: 1.0, 2.0; lean: 5.0, 15.0; leaf_density: 0.6, 0.8; crown_width: 1.2, 1.5; flare: 0.6, 1.0; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; twist: 0.0, 0.0; } {} { silver: 0.5, leaf_long: 3.0 };
    "fig" ["banyan", "hanging roots", "aerial roots", "strangler"] []
        { height: 1.2, 2.0; trunk: 0.07, 0.1; bare: 0.35, 0.45; levels: 6.0, 7.0; fork: 3.0, 3.0; fork_angle: 75.0, 90.0; shrink: 0.76, 0.82; up_pull: 0.1, 0.25; gnarl: 0.4, 0.7; leaf_density: 0.9, 1.0; crown_width: 1.5, 1.9; flare: 0.6, 1.0; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { leaf_long: 1.8, hang: true, bark: Bark::Smooth };
    "umbrella tree" ["umbrella", "acacia", "flat-top", "table"] ["Trees of dry land"]
        { height: 0.7, 1.3; trunk: 0.03, 0.05; bare: 0.35, 0.5; levels: 5.0, 6.0; fork: 3.0, 3.0; fork_angle: 60.0, 85.0; shrink: 0.7, 0.78; up_pull: 0.25, 0.5; gnarl: 0.4, 0.7; leaf_density: 0.65, 0.9; leaf_size: 0.02, 0.04; crown_width: 1.4, 2.0; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { habit: &[Flat], leaf_long: 2.0 };
    "pine" ["pine"] []
        { height: 1.4, 2.6; trunk: 0.025, 0.04; bare: 0.5, 0.65; levels: 5.0, 6.0; fork: 3.0, 3.0; fork_angle: 50.0, 70.0; shrink: 0.68, 0.76; up_pull: 0.15, 0.35; gnarl: 0.4, 0.7; leaf_density: 0.8, 1.0; crown_width: 0.8, 1.1; autumn: 0.0, 0.0; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { habit: &[Pine], leaf_long: 8.0, leaves: 12 };
    "fir" ["fir", "spruce", "needle", "cone"] ["Cone and needle trees"]
        { height: 1.6, 3.0; trunk: 0.025, 0.035; bare: 0.04, 0.12; levels: 4.0, 6.0; crown_width: 0.45, 0.65; crown_high: 2.0, 3.0; up_pull: -0.4, 0.0; leaf_density: 0.9, 1.0; leaf_size: 0.03, 0.05; autumn: 0.0, 0.0; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { habit: &[Mast], leaf_long: 4.0, leaves: 12 };
    "larch" ["larch", "tamarack"] []
        { height: 1.4, 2.6; trunk: 0.02, 0.03; bare: 0.15, 0.3; levels: 4.0, 5.0; crown_width: 0.5, 0.7; crown_high: 1.0, 2.0; up_pull: 0.0, 0.3; leaf_density: 0.35, 0.55; leaf_hue: 0.6, 0.9; autumn: 0.0, 0.4; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { habit: &[Mast], leaf_long: 4.0, leaves: 12 };
    "cypress" ["cypress"] []
        { height: 1.5, 2.5; trunk: 0.02, 0.03; bare: 0.0, 0.08; crown_width: 0.14, 0.22; crown_high: 0.5, 1.2; leaf_density: 0.95, 1.0; leaf_hue: 0.2, 0.4; autumn: 0.0, 0.0; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { habit: &[Column], leaf_long: 3.0 };
    "poplar" ["poplar", "column", "narrow", "candle"] ["Tall and narrow trees"]
        { height: 1.8, 3.0; trunk: 0.02, 0.035; bare: 0.05, 0.15; levels: 4.0, 6.0; crown_width: 0.2, 0.32; crown_high: 0.5, 1.0; up_pull: 0.7, 0.8; leaf_density: 0.8, 0.95; leaf_size: 0.02, 0.035; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { habit: &[Column], leaf_long: 1.4, leaves: 7 };
    "bottle tree" ["bottle", "baobab"] []
        { height: 0.8, 1.6; trunk: 0.12, 0.15; bare: 0.45, 0.55; levels: 5.0, 5.0; fork: 3.0, 3.0; fork_angle: 70.0, 90.0; shrink: 0.6, 0.7; up_pull: 0.2, 0.4; gnarl: 0.3, 0.6; leaf_density: 0.4, 0.6; crown_width: 1.3, 1.6; flare: 0.0, 0.2; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { trunk: Trunk::Bottle, bark: Bark::Smooth };
    "stilt tree" ["stilt", "mangrove"] []
        { height: 0.8, 1.4; trunk: 0.04, 0.06; bare: 0.2, 0.3; roots_above: 0.7, 1.0; levels: 6.0, 7.0; fork: 3.0, 3.0; fork_angle: 80.0, 90.0; up_pull: -0.1, 0.1; shrink: 0.76, 0.82; leaf_density: 0.9, 1.0; crown_width: 1.1, 1.3; flare: 0.0, 0.1; flowers: 0.0, 0.15; fruit: 0.0, 0.15; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { leaf_long: 1.8 };
    "wind tree" ["wind", "bent", "leaning"] ["Trees shaped by wind and weather"]
        { height: 0.5, 1.2; trunk: 0.04, 0.07; lean: 20.0, 30.0; gnarl: 0.8, 1.0; levels: 5.0, 6.0; fork: 2.0, 3.0; bare: 0.25, 0.4; leaf_density: 0.4, 0.8; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} {};
    "dead tree" ["dead", "burnt", "bare", "lightning", "ghost"] ["Old and wounded trees"]
        { height: 0.6, 1.6; trunk: 0.05, 0.09; levels: 5.0, 7.0; fork: 2.0, 3.0; gnarl: 0.7, 1.0; leaf_density: 0.0, 0.0; bare: 0.15, 0.35; flare: 0.5, 1.0; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} {};
    "bush" ["bush", "shrub", "hedge"] ["Bushes and small trees", "Flower shrubs", "Cold and wind shrubs"]
        { height: 0.5, 2.0; trunks: 5.0, 8.0; trunk: 0.03, 0.06; levels: 4.0, 5.0; leaf_density: 0.8, 1.0; leaf_size: 0.06, 0.12; crown_width: 0.8, 1.2; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; twist: 0.0, 0.0; } {} { habit: &[Mound] };
    "berry bush" ["berry", "currant", "bramble"] ["Berry and fruit shrubs"]
        { height: 0.8, 1.8; trunks: 5.0, 8.0; trunk: 0.03, 0.05; leaf_density: 0.8, 1.0; leaf_size: 0.06, 0.1; crown_width: 0.9, 1.2; fruit: 0.6, 1.0; flowers: 0.0, 0.15; roots_above: 0.0, 0.0; twist: 0.0, 0.0; } {} { habit: &[Mound] };
    "thorn bush" ["thorn"] ["Thorn and dry shrubs"]
        { height: 0.8, 1.8; trunks: 5.0, 8.0; trunk: 0.03, 0.05; gnarl: 0.6, 1.0; leaf_density: 0.35, 0.55; leaf_size: 0.03, 0.05; crown_width: 1.0, 1.4; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; twist: 0.0, 0.0; } {} { habit: &[Mound], leaf_long: 3.0 };
    "juniper" ["juniper"] []
        { height: 1.2, 2.5; trunk: 0.04, 0.06; bare: 0.0, 0.05; crown_width: 0.35, 0.6; crown_high: 0.3, 0.8; leaf_density: 0.85, 1.0; leaf_hue: 0.6, 0.9; autumn: 0.0, 0.0; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { habit: &[Column], leaf_long: 4.0 };
    "sage" ["sage", "lavender", "salt"] []
        { height: 0.4, 0.9; trunks: 6.0, 8.0; trunk: 0.03, 0.05; leaf_density: 0.7, 0.9; leaf_size: 0.04, 0.06; crown_width: 1.1, 1.4; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; twist: 0.0, 0.0; } {} { habit: &[Mound], silver: 0.7, leaf_long: 3.0 };
    "holly" ["holly", "laurel"] []
        { height: 1.2, 2.5; trunks: 3.0, 5.0; trunk: 0.04, 0.06; leaf_density: 0.95, 1.0; crown_width: 0.7, 0.9; fruit: 0.4, 0.7; leaf_hue: 0.2, 0.4; autumn: 0.0, 0.0; flowers: 0.0, 0.15; roots_above: 0.0, 0.0; twist: 0.0, 0.0; } {} { habit: &[Mound], leaf_long: 1.8 };
    "tumbleweed" ["tumbleweed", "tumble", "rolling"] []
        { height: 0.6, 1.1; trunk: 0.04, 0.06; leaf_density: 0.0, 0.0; autumn: 0.9, 1.0; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { habit: &[Ball], bark: Bark::Smooth };
    "sapling" ["sapling", "seedling", "sprout"] ["Seedlings and tiny trees", "Saplings and survivors"]
        { height: 0.8, 2.0; trunk: 0.015, 0.03; bare: 0.35, 0.5; levels: 3.0, 4.0; fork: 2.0, 3.0; leaf_size: 0.12, 0.2; leaf_density: 0.7, 1.0; gnarl: 0.1, 0.4; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} { leaves: 6 };
    "world tree" ["world tree"] ["World trees", "Giant trees", "Giant single plants", "Giant trees by shape"]
        { height: 2.2, 3.0; trunk: 0.08, 0.12; bare: 0.3, 0.45; levels: 6.0, 7.0; fork: 3.0, 3.0; fork_angle: 65.0, 90.0; flare: 0.8, 1.0; leaf_density: 0.8, 1.0; leaf_size: 0.025, 0.045; flowers: 0.0, 0.15; fruit: 0.0, 0.15; roots_above: 0.0, 0.0; trunks: 1.0, 1.0; twist: 0.0, 0.0; } {} {};
}
