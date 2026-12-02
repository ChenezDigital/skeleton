#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

//! The gui UI library: runtime, style, fonts, primitives, the component contract, layout, components, panels and
//! the shell, re-exported under one root so every `gui_ui::…` path names the same item as in the crate that
//! defines it.
#![warn(missing_docs)]

extern crate self as gui_ui;

#[doc(hidden)]
pub use gui_ui_contract::{__private, __register_command_set, __register_contract, __register_pattern};
pub use gui_ui_contract::{InstallError, InstallSpec, contract, fonts, install, layout, primitives, runtime, style, words};
pub use gui_ui_panels::{dialog, docking, rails, sections};
pub use gui_ui_shell::shell;
pub use gui_ui_widgets::{
    bars, buttons, choice, controls, display, edit, form, graph, layout_components, list, menu, notices, pickers, popover, table, tabs, text,
    tile_grid, value_drag,
};
