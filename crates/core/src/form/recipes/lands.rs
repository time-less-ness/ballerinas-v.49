//! Ground by its shape.

use crate::form::bodies::terrain::{Parts, Terrain};

crate::recipes! { Terrain, Terrain, Parts;
    "hills" [] ["Hills and downs", "Hills and heights", "Slopes and ground"]
        { relief: 0.08, 0.2; ridge: 0.0, 0.2; warp: 0.2, 0.5; octaves: 7.0, 11.0; terrace_mix: 0.0, 0.1; power: 0.9, 1.4; soil: 0.5, 1.0; } {} {};
    "young mountains" ["alp", "peak", "peaks", "range"] ["Young mountains", "Mountains", "Mountain lands", "Snow and high-air mountains", "Peaks with a story", "Ridges and passes"]
        { relief: 0.3, 0.35; ridge: 0.8, 1.0; warp: 0.2, 0.6; erosion: 0.5, 3.0; octaves: 10.0, 12.0; power: 1.2, 2.0; terrace_mix: 0.0, 0.0; soil: 0.0, 0.15; size: 0.5, 0.9; } {} {};
    "old mountains" [] ["Old worn mountains"]
        { relief: 0.12, 0.22; ridge: 0.3, 0.5; erosion: 4.0, 8.0; octaves: 9.0, 12.0; soil: 0.6, 1.0; } {} {};
    "table land" ["mesa", "table", "plateau", "canyon"] ["Plateaus and table lands", "Mesas and tables", "High and flat lands", "Great scarps and walls"]
        { relief: 0.18, 0.3; ridge: 0.0, 0.3; terraces: 3.0, 6.0; terrace_mix: 0.85, 1.0; warp: 0.4, 0.8; octaves: 8.0, 11.0; soil: 0.0, 0.15; layers: 10.0, 40.0; } {} {};
    "badlands" ["badland", "gully", "clay"] ["Badlands and carved clay"]
        { relief: 0.12, 0.2; ridge: 0.6, 0.9; gullies: 0.8, 1.0; gully_size: 0.03, 0.06; size: 0.3, 0.5; octaves: 9.0, 12.0; soil: 0.0, 0.1; } {} {};
    "plain" ["plain", "steppe"] ["Plains", "Plains with one odd thing"]
        { relief: 0.01, 0.04; ridge: 0.0, 0.1; warp: 0.0, 0.3; soil: 0.7, 1.0; terrace_mix: 0.0, 0.1; } {} {};
}
