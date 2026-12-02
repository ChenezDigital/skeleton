//! The shared window of skeleton apps.
//!
//! An app implements [`SkeletonApp`] (its commands, toolbar, body and status line) and calls [`run`]. The skeleton
//! supplies the GUI runtime, the menu bar built from the app's [`CommandSpec`]s, keyboard shortcuts, the toolbar
//! and status bar slots, Help › About, View › Appearance, persisted shell preferences and `--screenshot`.

#![forbid(unsafe_code)]

mod about;
mod app;
mod menus;
mod screenshot;
mod shell;

pub use app::{Appearance, SkeletonApp, ids};
pub use menus::tr;
pub use shell::{run, run_with};
pub use skeleton_core::{self as core, AppInfo, CommandSpec, LaunchArgs};

/// What app code usually needs, in one import.
pub mod prelude {
    pub use super::{AppInfo, Appearance, CommandSpec, LaunchArgs, SkeletonApp, ids};
    pub use gui::ui::bars::{Bar, BarKind};
    pub use gui::ui::buttons::{Button, IconButton};
    pub use gui::ui::contract::{Bind, Show as _, ShowContainer as _};
    pub use gui::ui::display::Text;
    pub use gui::ui::layout_components::{Row, Stack};
    pub use gui::ui::text::TextField;
    pub use gui::keymap::CommandRef;
    pub use egui::Ui;
}

/// The GUI toolkit, for components the prelude does not name.
pub use gui;
