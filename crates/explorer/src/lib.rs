//! The explorer. The scene godot/explorer.tscn has one node, `Explorer`; it makes the rest.
//!
//! - `args`      the command line
//! - `view`      what is on the screen, as numbers: a view can be saved, copied and opened again
//! - `command`   all that a person can do, with the table of keys (the help comes from it)
//! - `menus`     the pie menus
//! - `app`       the node: events in, commands done, a picture out
//! - `hud`       the texts
//! - `sky`       the texts for a view of space
//! - `selftest`  a robot that uses all of it
//! - `window`    its place and size, kept from the last time
//! - `catalogue` the views that a person keeps

mod app;
mod catalogue;
mod args;
mod command;
mod hud;
mod menus;
mod selftest;
mod sky;
mod view;
mod window;

use godot::prelude::*;

/// A file of the explorer in ~/.config/ballerinas-v49
pub(crate) fn config_file(name: &str) -> Option<std::path::PathBuf> {
    Some(std::path::PathBuf::from(std::env::var_os("HOME")?).join(".config/ballerinas-v49").join(name))
}

struct Extension;

#[gdextension]
unsafe impl ExtensionLibrary for Extension {}
