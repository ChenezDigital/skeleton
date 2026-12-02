//! The GUI toolkit in one dependency. Turn on `ui` for the egui side, `keymap` and `menu` for
//! the shortcut map and the menu model; import through `gui::<crate>`.
#![warn(missing_docs)]

pub use gui_behavior as behavior;
pub use gui_host as host;
pub use gui_i18n as i18n;
#[cfg(feature = "keymap")]
pub use gui_keymap as keymap;
#[cfg(feature = "menu")]
pub use gui_menu as menu;
pub use gui_theme as theme;
#[cfg(feature = "ui")]
pub use gui_ui as ui;

#[cfg(feature = "ui")]
pub use egui;

/// The types an app imports first: the host handle, a dialog stack, the dialog outcome and the theme
/// tokens.
pub mod prelude {
    pub use gui_host::{AppInfo, Host, Section};
    pub use gui_theme::Tokens;
    #[cfg(feature = "ui")]
    pub use gui_ui::{contract::Outcome, dialog::DialogStack};
}
