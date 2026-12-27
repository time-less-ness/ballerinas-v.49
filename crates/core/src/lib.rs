//! The core of Ballerinas-v.49. README.md of the project tells the design; the section numbers in
//! the comments are from there.
pub mod atlas;
pub mod biome;
pub mod catalogue;
pub mod form;
pub mod galaxy;
pub mod lakes;
pub mod motion;
pub mod names;
pub mod place;
pub mod seed;
pub mod space;
pub mod weather;

use std::path::{Path, PathBuf};

/// The folder with the data files
pub fn data_dir() -> PathBuf {
    std::env::var_os("BALLERINAS_DATA").map_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data"), PathBuf::from)
}

pub fn read_json(path: &Path) -> serde_json::Value {
    let text = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_slice(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}
