//! Vines by how they hold: up a post, down from a crown, across a gap, over a stone.

use crate::form::bodies::vine::{Habit::*, Leaf::*, Parts, Vine};

crate::recipes! { Vine, Vine, Parts;
    "vine" [] ["Vine and root lands", "Vine lands", "Giant vines and roots", "Great vines and hangings", "Vines and climbing plants", "Vines and hanging plants", "Strange vines", "Hanging and climbing plants", "Vines, tendrils and runners", "Vines and threads of plants", "Vines, tendrils and small shoots"]
        { width: 0.005, 0.03; strands: 4.0, 30.0; hold: 0.5, 1.0; droop: 0.0, 0.5; leaf_gap: 0.02, 0.08; leaf_size: 0.03, 0.08; hue: 0.30, 0.42; dead_part: 0.0, 0.15; } {} { habit: &[Climb, Hang], leaf: &[Heart, Lobed] };
    "ivy" ["ivy", "creeper", "climber", "wall-climber", "kudzu", "pads", "feet", "pepper-like", "wall"] []
        { width: 0.004, 0.012; strands: 24.0, 60.0; wander: 0.3, 0.7; hold: 0.85, 1.0; droop: 0.0, 0.2; light: 0.0, 0.3; coil: 0.0, 0.15; forks: 0.3, 0.8; leaf_gap: 0.015, 0.035; leaf_size: 0.03, 0.06; flowers: 0.0, 0.05; sag: 0.0, 0.0; hue: 0.34, 0.42; dead_part: 0.0, 0.1; fruit: 0.0, 0.1; } {} { habit: &[Climb], leaf: &[Lobed] };
    "strangler" ["strangler", "strangled", "coil", "coiled", "spring", "spring-shaped", "bean", "hop", "hop-like", "bindweed", "snake-pattern", "knot"] []
        { width: 0.02, 0.06; strands: 3.0, 12.0; hold: 0.85, 1.0; droop: 0.0, 0.2; coil: 0.6, 1.0; coil_gap: 1.5, 4.0; leaf_gap: 0.06, 0.15; leaf_size: 0.04, 0.08; bark: 0.4, 1.0; hue: 0.32, 0.4; dead_part: 0.0, 0.15; } {} { habit: &[Climb], leaf: &[Heart] };
    "flower vine" ["flower", "bell", "bell-flower", "passion-like", "passion-flower", "clematis-like", "moon-flower", "blossom"] []
        { width: 0.004, 0.012; strands: 6.0, 24.0; hold: 0.7, 1.0; droop: 0.0, 0.4; coil: 0.2, 0.8; leaf_gap: 0.03, 0.07; leaf_size: 0.03, 0.07; flowers: 0.6, 1.0; hue: 0.32, 0.42; dead_part: 0.0, 0.15; } {} { habit: &[Climb], leaf: &[Heart] };
    "liana" ["liana", "rope", "cable", "swing", "loop", "loops", "umbilical"] []
        { width: 0.02, 0.05; strands: 2.0, 8.0; hold: 0.2, 0.8; droop: 0.6, 1.0; leaf_gap: 0.08, 0.2; leaf_size: 0.03, 0.08; bark: 0.5, 1.0; sag: 0.6, 1.0; hue: 0.32, 0.4; dead_part: 0.0, 0.15; } {} { habit: &[Hang], leaf: &[Heart] };
    "curtain" ["curtain", "hanging", "hangings", "veil", "veils", "cascade", "fall", "rain", "drips", "wisteria-like", "string", "air root", "air-root", "air roots", "chain"] []
        { width: 0.003, 0.01; strands: 30.0, 80.0; wander: 0.1, 0.5; droop: 0.8, 1.0; sag: 0.0, 0.15; leaf_gap: 0.02, 0.06; leaf_size: 0.02, 0.05; hue: 0.32, 0.42; dead_part: 0.0, 0.15; } {} { habit: &[Hang], leaf: &[Heart, Round] };
    "moss" ["moss", "hanging moss", "moss rope", "moss strand", "beard", "lichen", "dodder", "dodder-like"] []
        { width: 0.002, 0.006; strands: 40.0, 80.0; wander: 0.1, 0.4; droop: 0.9, 1.0; sag: 0.0, 0.1; leaf_gap: 0.01, 0.03; leaf_size: 0.01, 0.03; hue: 0.22, 0.36; } {} { habit: &[Hang], leaf: &[Thread] };
    "vine bridge" ["bridge", "joins", "joined", "between", "across", "crossing", "crosses"] []
        { width: 0.01, 0.03; strands: 6.0, 30.0; sag: 0.3, 0.9; leaf_gap: 0.04, 0.12; leaf_size: 0.03, 0.08; hue: 0.32, 0.42; dead_part: 0.0, 0.15; } {} { habit: &[Span], leaf: &[Heart] };
    "thorn tangle" ["thorn", "bramble", "tangle", "briar", "barbed"] []
        { width: 0.008, 0.02; strands: 10.0, 40.0; wander: 0.3, 0.8; hold: 0.0, 0.4; thorns: 0.6, 1.0; leaf_gap: 0.04, 0.1; leaf_size: 0.03, 0.06; bark: 0.0, 0.4; hue: 0.30, 0.38; dead_part: 0.0, 0.15; } {} { habit: &[Cover], leaf: &[Heart] };
    "root net" ["root", "roots", "net", "web", "mat", "lace", "ladder", "stair"] []
        { width: 0.006, 0.03; strands: 20.0, 60.0; hold: 0.7, 1.0; forks: 0.3, 1.0; leaf_gap: 0.05, 0.2; leaf_size: 0.01, 0.02; bark: 0.6, 1.0; hue: 0.10, 0.16; } {} { habit: &[Cover], leaf: &[Thread] };
    "runner" ["runner", "ground vine", "creeping", "jenny-like", "kelp", "strand"] []
        { width: 0.004, 0.012; strands: 2.0, 10.0; hold: 0.8, 1.0; leaf_gap: 0.04, 0.1; leaf_size: 0.04, 0.1; hue: 0.32, 0.42; dead_part: 0.0, 0.15; } {} { habit: &[Cover], leaf: &[Round] };
}
