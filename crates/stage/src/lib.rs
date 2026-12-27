//! The Godot side that the explorer and the game share.
//!
//! - `input`   what a move of the mouse, the trackpad or the fingers means
//! - `camera`  round a thing, or on foot. Only numbers, no Godot nodes
//! - `render`  from a mesh and its surfaces to Godot
//! - `scene`   light, a stage with things on it, a land to walk on
//! - `ui`      pie menus, panels, lists

pub mod camera;
pub mod input;
pub mod render;
pub mod scene;
pub mod ui;
