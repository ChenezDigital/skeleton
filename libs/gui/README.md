# gui

The GUI toolkit the skeleton and its apps are built on: an egui-based shell with windows, menus, keymap, themes,
dialogs, panels and widgets. Apps depend on the facade crate only:

```toml
gui = { path = "libs/gui/crates/gui", default-features = false, features = ["ui-app"] }
```

| Facade feature | Turns on |
|---|---|
| `ui` | `gui::ui` (widgets, dialogs, shell) and `gui::egui` |
| `ui-app` | `ui` plus the app runner (window, settings, quit) |
| `keymap` / `keymap-egui` | `gui::keymap`, shortcut tables (and their egui side) |
| `menu` | `gui::menu`, the menu model |

`gui::behavior`, `gui::theme`, `gui::host` and `gui::i18n` are always there.

The crates in `crates/` are the ones the facade reaches. License: MIT OR Apache-2.0; third-party notices are in
`../../THIRD_PARTY_LICENSES.md`.
