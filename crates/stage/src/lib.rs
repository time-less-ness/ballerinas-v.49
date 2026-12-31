//! The Godot side that the explorer and the game share.
//!
//! - `input`   what a move of the mouse, the trackpad or the fingers means
//! - `camera`  through space, or on foot. Only numbers, no Godot nodes
//! - `render`  from a mesh and its surfaces to Godot
//! - `scene`   light, a land to walk on, space
//! - `ui`      pie menus, panels, lists

pub mod camera;
pub mod input;
pub mod render;
pub mod scene;
pub mod ui;
