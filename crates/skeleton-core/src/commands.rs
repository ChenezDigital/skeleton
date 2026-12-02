//! The app's commands as plain data. The UI layer turns them into the toolkit's command catalog, the menu bar
//! and keyboard shortcuts, so one list drives menus, shortcuts and toolbar buttons.

/// A top-level menu, in bar order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuSpec {
    pub title: &'static str,
}

/// One command.
#[derive(Clone, Debug)]
pub struct CommandSpec {
    /// Dotted id, unique in the app (`file.open`).
    pub id: &'static str,
    /// Menu and tooltip text, English as the translation key.
    pub label: &'static str,
    /// Menu path (`["File"]`, `["View", "Sort By"]`); empty keeps it out of the menus.
    pub menu: Vec<&'static str>,
    /// Default shortcut in chord syntax (`Cmd+O`, `F5`, `Shift+F6`); `Cmd` is Ctrl off macOS.
    pub shortcut: Option<&'static str>,
    /// A separator goes above this item in its menu.
    pub separator_before: bool,
}

impl CommandSpec {
    pub fn new(id: &'static str, label: &'static str) -> Self {
        Self { id, label, menu: Vec::new(), shortcut: None, separator_before: false }
    }

    pub fn menu(mut self, path: &[&'static str]) -> Self {
        self.menu = path.to_vec();
        self
    }

    pub fn shortcut(mut self, chord: &'static str) -> Self {
        self.shortcut = Some(chord);
        self
    }

    pub fn separated(mut self) -> Self {
        self.separator_before = true;
        self
    }
}
