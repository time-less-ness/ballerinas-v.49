//! The inputs of the space formulas that make gas and clusters: the same names and ranges as in data/ObjectFormulas.
//! The test `same_ranges_as_data` compares them.

use crate::inputs;

inputs! {
    /// `NEBULA`: a gas cloud with limbs
    Nebula {
        tide_age: 0.5, 8.0, Log;
        size: 0.3, 3.0, Log;
        long: 1.0, 7.0, Log;
        curve: 0.0, 1.0;
        limbs: 1.0, 5.0, Count;
        swirl: 0.0, 1.2;
        fold: 0.2, 1.0;
        comb: 0.0, 1.0;
        squash: 0.3, 1.0;
        warp: 0.1, 1.2;
        rough: 0.1, 0.9;
        grain: 1.0, 6.0;
        skin: 0.02, 0.4, Log;
        fade: 0.35, 1.2, Log;
        filament: 2.0, 30.0, Log;
        gain: 0.0, 3.0;
        cavity: 0.0, 1.5;
        hole: 0.1, 0.8;
        star_off: 0.05, 1.0;
        stars_inside: 0.0, 200.0, Count;
        star_heat: 8000.0, 50000.0;
        dust: 0.0, 8.0;
        hydrogen: 0.0, 1.0;
        oxygen: 0.0, 1.0;
        sulphur: 0.0, 1.0;
        reflection: 0.0, 1.0;
        pillars: 0.0, 12.0, Count;
        pillar_length: 0.05, 0.6;
        knots: 0.0, 80.0, Count;
        new_stars: 0.0, 100.0, Count;
        flow_speed: 1.0, 50.0;
        dark_lane: 0.0, 1.0;
        dust_heat: 10.0, 80.0;
        fine_h: 0.45, 0.85;
        fine_long: 1.0, 8.0, Log;
        fine_ridge: 0.05, 1.0;
        fine_curl: 0.05, 1.0;
        oddity: 0.002, 0.03, Log;
    }
}
inputs! {
    /// `SHELL`: a bubble or an explosion
    Shell {
        radius: 0.3, 3.0, Log;
        age: 10.0, 1000000.0, Log;
        grow: 0.25, 1.0;
        thick: 0.02, 0.4, Log;
        bipolar: 0.0, 3.0 = 0.0;
        waist: 0.0, 0.9 = 0.0;
        waist_width: 0.05, 0.5;
        oval: 1.0, 2.2, Log;
        rough: 0.02, 0.7;
        knots: 2.0, 40.0, CountLog;
        filament: 0.0, 4.0;
        net: 3.0, 40.0, Log;
        shells: 1.0, 8.0, Count = 1.0;
        shell_gap: 0.05, 0.4;
        spiral: 0.0, 3.0 = 0.0;
        inner_glow: 0.0, 1.0;
        wind_power: 0.0, 1.0;
        broken_side: 0.1, 1.0;
        oxygen: 0.0, 1.0;
        nitrogen: 0.0, 1.0;
        dust: 0.0, 2.0;
        tilt: 0.0, 90.0;
        centre_star: 0.0, 1.0;
        side_lobes: 0.0, 4.0, Count;
        side_lobe_size: 0.3, 1.6;
        lobe_bend: 0.0, 1.0;
        lobe_pairs: 0.0, 1.0;
        rings: 0.0, 3.0, Count;
        blowout: 0.0, 1.0;
        radial: 0.0, 1.0;
        ansae: 0.0, 1.0;
        fine_h: 0.45, 0.85;
        fine_long: 1.0, 8.0, Log;
        fine_ridge: 0.05, 1.0;
        fine_curl: 0.05, 1.0;
        oddity: 0.002, 0.03, Log;
    }
}
inputs! {
    /// `CLUSTER`: a group of stars
    Cluster {
        count: 3.0, 300000.0, CountLog;
        core: 0.02, 0.4;
        limit: 3.0, 30.0;
        flat: 0.4, 1.0;
        age: 1000000.0, 13000000000.0, Log;
        metals: 0.01, 2.0, Log;
        sorting: 0.0, 0.7;
        binaries: 0.0, 0.7;
        gas_left: 0.0, 1.0;
        stretch: 1.0, 5.0;
        clumps: 1.0, 6.0 = 1.0;
        clump_gap: 0.5, 4.0;
        blue_stragglers: 0.0, 0.02;
        core_hole: 0.0, 10000.0 = 0.0;
        spin: 0.0, 0.5;
        tail_length: 0.0, 5.0;
        brightness_cut: 0.0001, 1.0, Log;
        mass_top: 5.0, 120.0, Log;
    }
}
inputs! {
    /// `JET`: a thin, fast stream from a pole
    Jet {
        length: 0.3, 3.0, Log;
        base: 0.001, 0.05;
        open: 0.01, 0.3;
        collimate: 0.4, 1.0;
        wobble: 0.0, 0.2;
        turns: 0.0, 6.0;
        knots: 0.0, 20.0, Count;
        knot_gap: 0.03, 0.3;
        knot_size: 0.005, 0.06;
        knot_gain: 0.0, 8.0;
        speed: 0.0005, 0.995, Log;
        bend: 0.0, 0.6;
        head_size: 0.0, 0.4;
        head_glow: 0.0, 3.0;
        far_jet: 0.0, 1.0 = 1.0;
        slope: 0.4, 1.2;
        heat: 1000.0, 10000000.0, Log;
        sheath: 0.0, 1.0;
        flicker: 0.0, 1.0;
        cocoon: 0.0, 1.0;
        fine_h: 0.45, 0.85;
        fine_long: 1.0, 8.0, Log;
        fine_ridge: 0.05, 1.0;
        fine_curl: 0.05, 1.0;
        oddity: 0.002, 0.03, Log;
    }
}
inputs! {
    /// `SHEET`: a thin curtain of gas
    Sheet {
        tide_age: 0.5, 8.0, Log;
        length: 0.3, 3.0, Log;
        high: 0.1, 2.0;
        thin: 0.002, 0.2, Log;
        fold: 0.0, 0.8;
        folds: 1.0, 14.0, Count;
        wave_high: 0.0, 0.4;
        waves: 0.0, 20.0, Count;
        rolls: 0.0, 16.0, Count;
        roll_size: 0.02, 0.3;
        comb: 0.0, 3.0;
        teeth: 5.0, 100.0, Log;
        torn: 0.0, 1.0;
        fringe: 0.0, 1.0;
        layers: 1.0, 80.0, CountLog;
        layer_gap: 0.02, 0.4;
        soft: 0.0, 10.0;
        curve: -1.0, 1.0;
        twist: 0.0, 1.0;
        stars_on_edge: 0.0, 300.0, Count;
        back_light: 0.0, 1.0;
        dust: 0.0, 6.0;
        hydrogen: 0.0, 1.0;
        oxygen: 0.0, 1.0;
        sulphur: 0.0, 1.0;
        reflection: 0.0, 1.0;
        speed: 1.0, 3000.0, Log;
        hue: 0.0, 1.0, Hue;
        hue_step: 0.0, 0.3;
        fine_h: 0.45, 0.85;
        fine_long: 1.0, 8.0, Log;
        fine_ridge: 0.05, 1.0;
        fine_curl: 0.05, 1.0;
        oddity: 0.002, 0.03, Log;
    }
}
inputs! {
    /// `THREAD`: thin bright lines of gas
    Thread {
        tide_age: 0.5, 8.0, Log;
        length: 0.1, 3.0;
        threads: 1.0, 200.0, CountLog;
        thin: 0.0005, 0.05, Log;
        gap: 0.005, 0.3;
        uneven: 0.0, 1.0;
        bend: 0.0, 0.6;
        arch: 0.0, 1.0 = 0.0;
        arches: 0.0, 12.0, Count;
        twist: 0.0, 6.0;
        fan: 0.0, 3.0;
        bead: 0.0, 5.0;
        beads: 0.0, 60.0, Count;
        fade: 0.0, 5.0;
        cross: 0.0, 1.0 = 0.0;
        cross_angle: 20.0, 90.0;
        kinks: 0.0, 6.0, Count;
        flare: 0.0, 3.0;
        source: 0.0, 1.0;
        source_place: 0.0, 1.0;
        branch: 0.0, 1.0;
        branches: 0.0, 9.0, Count;
        short_side: 0.0, 1.0;
        speed: 0.0, 1.0;
        heat: 10.0, 10000000.0, Log;
        dust: 0.0, 3.0;
        radio: 0.0, 1.0;
        glow: 0.0, 1.0;
        hue: 0.0, 1.0, Hue;
        braid: 0.0, 1.0;
        braid_turns: 1.0, 12.0, Log;
        braid_hue: 0.0, 1.0, Hue;
        fine_h: 0.45, 0.85;
        fine_long: 1.0, 8.0, Log;
        fine_ridge: 0.05, 1.0;
        fine_curl: 0.05, 1.0;
        oddity: 0.002, 0.03, Log;
    }
}
inputs! {
    /// `WAKE`: a bow wave in front, a tail behind
    Wake {
        tide_age: 0.5, 8.0, Log;
        body: 0.005, 0.3, Log;
        length: 0.2, 3.0;
        stand_off: 0.5, 6.0;
        bow_thick: 0.02, 0.5;
        bow_gain: 0.0, 4.0;
        bows: 1.0, 4.0, Count = 1.0;
        open: 0.0, 2.0;
        neck: 0.0, 0.8;
        strands: 1.0, 20.0, Count;
        knots: 0.0, 3.0;
        drift: 0.0, 0.6;
        sway: 0.0, 0.4;
        turns: 0.0, 5.0;
        street: 0.0, 1.0;
        new_stars: 0.0, 400.0, Count;
        bare_core: 0.0, 1.0;
        core_light: 0.0, 5.0;
        speed: 10.0, 5000.0, Log;
        heat: 100.0, 100000000.0, Log;
        tail_split: 0.0, 1.0 = 0.0;
        split_angle: 5.0, 80.0;
        puffs: 0.0, 12.0, Count;
        dust: 0.0, 3.0;
        front_hue: 0.0, 1.0, Hue;
        tail_hue: 0.0, 1.0, Hue;
        age: 0.0, 1.0;
        fine_h: 0.45, 0.85;
        fine_long: 1.0, 8.0, Log;
        fine_ridge: 0.05, 1.0;
        fine_curl: 0.05, 1.0;
        oddity: 0.002, 0.03, Log;
    }
}
inputs! {
    /// `DISC`: a flat disc of gas
    Disc {
        inner: 0.01, 0.7;
        outer: 0.3, 3.0, Log;
        fall: 0.0, 2.5;
        thick: 0.000001, 0.4, Log;
        flare: 0.0, 0.3;
        gaps: 0.0, 40.0, Count;
        gap_width: 0.002, 0.15;
        gap_depth: 0.0, 1.0;
        arms: 0.0, 5.0, Count;
        arm_pitch: 5.0, 35.0;
        arm_gain: 0.0, 0.9;
        warp: 0.0, 0.5;
        off_centre: 0.0, 0.2;
        clumps: 0.0, 1.0;
        clump_count: 0.0, 6.0, Count;
        spokes: 0.0, 1.0;
        ice: 0.0, 1.0;
        gas: 0.0, 1.0;
        heat_inner: 30.0, 1000000.0, Log;
        heat_slope: -0.9, -0.4;
        opacity: 0.001, 5.0, Log;
        forward: 0.0, 3.0;
        stone_size: 0.00001, 10000.0, Log;
        shepherds: 0.0, 5.0, Count;
        fine_h: 0.45, 0.85;
        fine_long: 1.0, 8.0, Log;
        fine_ridge: 0.05, 1.0;
        fine_curl: 0.05, 1.0;
        oddity: 0.002, 0.03, Log;
    }
}
