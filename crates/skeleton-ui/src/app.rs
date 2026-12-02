use egui::{Context, Ui};
use skeleton_core::{AppInfo, CommandSpec};

/// Command ids the skeleton owns. An app's command must not reuse them.
pub mod ids {
    pub const ABOUT: &str = "app.about";
    pub const TOOLBAR: &str = "view.toolbar";
    pub const STATUS_BAR: &str = "view.status_bar";
    pub const MODE_SYSTEM: &str = "view.mode.system";
    pub const MODE_LIGHT: &str = "view.mode.light";
    pub const MODE_DARK: &str = "view.mode.dark";
    /// The runtime's own Quit (Ctrl+Q); the File menu gets it without the app listing it.
    pub const QUIT: &str = "window.quit";
}

/// The light or dark look of the window, as View › Appearance (or an app's own preferences) picks it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    /// Follows the system's light or dark setting.
    #[default]
    System,
    Light,
    Dark,
}

impl Appearance {
    pub const ALL: [Appearance; 3] = [Appearance::System, Appearance::Light, Appearance::Dark];

    /// The name the skeleton saves (`system`, `light`, `dark`).
    pub fn name(self) -> &'static str {
        match self {
            Appearance::System => "system",
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        }
    }

    /// What a menu or picker shows.
    pub fn label(self) -> &'static str {
        match self {
            Appearance::System => "Match System",
            Appearance::Light => "Light",
            Appearance::Dark => "Dark",
        }
    }

    /// The appearance saved as `name`; anything else is [`Appearance::System`].
    pub fn from_name(name: &str) -> Self {
        Appearance::ALL.into_iter().find(|a| a.name() == name).unwrap_or_default()
    }
}

/// One app built on the skeleton. Everything but [`SkeletonApp::info`] and [`SkeletonApp::body`] has a default,
/// so a new app starts as a blank window and grows from there.
pub trait SkeletonApp: 'static {
    fn info(&self) -> &AppInfo;

    /// Menu titles in bar order. The skeleton adds its items to File, View and Help.
    fn menus(&self) -> Vec<&'static str> {
        vec!["File", "Edit", "View", "Help"]
    }

    /// The app's commands: the menus, shortcuts and toolbar buttons all come from this list.
    fn commands(&self) -> Vec<CommandSpec> {
        Vec::new()
    }

    /// Bump when [`SkeletonApp::commands`] changes so the menus and keymap rebuild.
    fn commands_generation(&self) -> u64 {
        0
    }

    /// A command of the app fired: from a menu, a shortcut or a `Button::command`.
    fn command(&mut self, _id: &str, _ctx: &Context) {}

    /// Runs every frame before the UI, also while the window is hidden: drain background jobs here.
    fn update(&mut self, _ctx: &Context) {}

    /// The toolbar under the menu bar; `false` hides the slot.
    fn has_toolbar(&self) -> bool {
        false
    }
    fn toolbar(&mut self, _ui: &mut Ui) {}

    /// The window's main area.
    fn body(&mut self, ui: &mut Ui);

    /// The status bar; `false` hides the slot.
    fn has_status(&self) -> bool {
        true
    }
    fn status(&mut self, _ui: &mut Ui) {}

    /// Modal layers (dialogs, alerts) drawn after the window.
    fn overlays(&mut self, _ui: &mut Ui) {}

    /// Whether the command `id` is on, for a toggle (`Some(true)` shows a check beside it in the menus); `None` for a
    /// command that is not a toggle. Read every frame, so it follows the app's state.
    fn checked(&self, _id: &str) -> Option<bool> {
        None
    }

    /// Whether View › Appearance lists the light and dark choices. An app that shows them in its own preferences
    /// returns `false` and uses [`SkeletonApp::appearance`].
    fn appearance_in_menu(&self) -> bool {
        true
    }

    /// Called every frame with the appearance in use; return another one to switch to it (the skeleton saves it).
    fn appearance(&mut self, _current: Appearance) -> Option<Appearance> {
        None
    }

    /// The window is closing: save state. Return `false` to keep it open.
    fn close(&mut self) -> bool {
        true
    }
}
