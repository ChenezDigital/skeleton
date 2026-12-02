//! The app's [`CommandSpec`]s plus the skeleton's own items, as the command catalog and menu bar.

use crate::app::ids;
use gui::keymap::{Binding, CommandDef, CommandRef, Scope};
use gui::menu::{Chord, ItemRole, LayoutOptions, MenuBar, MenuRole, Row, Target, from_items, layout};
use gui::ui::runtime::commands::AppCatalog;
use skeleton_core::CommandSpec;

/// `text` in the interface language of the host installed on `ctx`: its plain catalog row, else a matching `@msg`
/// row, else `text` itself. English when no host or no catalogs are installed.
pub fn tr(ctx: &egui::Context, text: &str) -> String {
    let Some(host) = gui::host::Host::try_of_ctx(ctx) else { return text.to_string() };
    let Some(i18n) = host.i18n() else { return text.to_string() };
    let plain = i18n.t(host.lang(), text);
    if plain != text { plain.to_string() } else { i18n.message(host.lang(), text) }
}

/// The interface language's code, which changes when the app switches language.
pub(crate) fn language(ctx: &egui::Context) -> String {
    gui::host::Host::try_of_ctx(ctx).map_or_else(|| "en".to_string(), |h| h.language_code().to_string())
}

/// A menu path in the interface language.
fn path(ctx: &egui::Context, menu: &[&str]) -> Vec<String> {
    menu.iter().map(|p| tr(ctx, p)).collect()
}

/// The skeleton's own commands; `appearance` adds View › Appearance.
pub(crate) fn skeleton_commands(appearance: bool) -> Vec<CommandSpec> {
    let mut specs = vec![
        CommandSpec::new(ids::TOOLBAR, "Toolbar").menu(&["View"]).separated(),
        CommandSpec::new(ids::STATUS_BAR, "Status Bar").menu(&["View"]),
    ];
    if appearance {
        specs.extend([
            CommandSpec::new(ids::MODE_SYSTEM, "Match System").menu(&["View", "Appearance"]),
            CommandSpec::new(ids::MODE_LIGHT, "Light").menu(&["View", "Appearance"]),
            CommandSpec::new(ids::MODE_DARK, "Dark").menu(&["View", "Appearance"]),
        ]);
    }
    specs.push(CommandSpec::new(ids::ABOUT, "About").menu(&["Help"]));
    specs
}

fn chord(spec: &CommandSpec) -> Option<Chord> {
    let text = spec.shortcut?;
    match Chord::parse(text) {
        Ok(c) => Some(c),
        Err(e) => {
            log::warn!("command {}: bad shortcut {text:?}: {e:?}", spec.id);
            None
        }
    }
}

pub(crate) fn catalog(ctx: &egui::Context, specs: &[CommandSpec], generation: u64) -> AppCatalog {
    let defs = specs
        .iter()
        .map(|s| {
            let mut def = CommandDef::new(CommandRef::new(s.id), tr(ctx, s.label), Scope::app());
            if let Some(b) = s.shortcut.and_then(|t| Binding::parse(t).ok()) {
                def = def.with_default(b);
            }
            if !s.menu.is_empty() {
                def = def.with_path(path(ctx, &s.menu));
            }
            def
        })
        .collect();
    AppCatalog::new(defs, generation).unwrap_or_else(|e| {
        log::error!("command catalog refused: {e:?}");
        AppCatalog::new(Vec::new(), generation).expect("an empty catalog is valid")
    })
}

pub(crate) fn target() -> Target {
    if cfg!(target_os = "macos") {
        Target::Mac
    } else if cfg!(target_os = "windows") {
        Target::Windows
    } else {
        Target::Linux
    }
}

/// The menu bar, its titles and labels in the interface language. Menus are tagged by their English titles.
pub(crate) fn menu_bar(ctx: &egui::Context, app_name: &str, menus: &[&'static str], specs: &[CommandSpec]) -> MenuBar {
    let mut rows = Vec::new();
    for s in specs.iter().filter(|s| !s.menu.is_empty()) {
        let at = path(ctx, &s.menu);
        let at: Vec<&str> = at.iter().map(String::as_str).collect();
        if s.separator_before {
            rows.push(Row::separator(&at));
        }
        let mut row = Row::new(&at, CommandRef::new(s.id), tr(ctx, s.label));
        if let Some(c) = chord(s) {
            row = row.shortcut(c);
        }
        rows.push(row);
    }
    let titles: Vec<String> = menus.iter().map(|m| tr(ctx, m)).collect();
    let titles: Vec<&str> = titles.iter().map(String::as_str).collect();
    let mut bar = from_items(&titles, &rows);
    for (title, role) in [("File", MenuRole::File), ("Edit", MenuRole::Edit), ("View", MenuRole::View), ("Window", MenuRole::Window), ("Help", MenuRole::Help)] {
        if menus.contains(&title) {
            bar.tag_menu(&tr(ctx, title), role);
        }
    }
    bar.tag_item(&CommandRef::new(ids::ABOUT), ItemRole::About);
    let label = |english: &'static str| tr(ctx, english);
    layout(&bar, target(), &LayoutOptions::new(app_name).label(&label)).bar
}
