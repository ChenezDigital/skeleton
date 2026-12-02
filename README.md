# App Skeleton

A blank desktop app built with Rust and egui (through a GUI toolkit on a patched egui; every GUI dependency is in `libs/`). It gives an app a native-feeling window, menu bar, keyboard shortcuts, toolbar, status bar,
About box, settings/paths, background jobs and logging, so the app only writes its own UI.

Apps take it as a git submodule (or any path), so a fix to the skeleton reaches every app that moves the submodule
forward.

## Layout

| Crate | What it is |
|---|---|
| `crates/skeleton-core` | No GUI: `AppInfo`, `AppPaths` (XDG config/data/cache), `Settings<T>` (TOML), `LaunchArgs`, `CommandSpec`, `Jobs<M>` (background threads that wake the UI), `logging`. |
| `crates/skeleton-ui` | The window: the `SkeletonApp` trait, `run()`, the menu bar built from commands, About, `--screenshot`. Re-exports the GUI toolkit and `skeleton-core` (`skeleton_ui::gui`, `skeleton_ui::core`) and a `prelude`. |
| `apps/blank` | The template app. |
| `libs/` | The GUI toolkit (`libs/gui`), and egui and winit with the patches it needs (see `libs/README.md`). |

## Making a new app

1. Copy `apps/blank` (in this workspace, or into a new workspace, as [Cyberdog](https://github.com/ChenezDigital/cyberdog)
   does).
2. In a **new workspace**, add the skeleton as a submodule (`git submodule add https://github.com/ChenezDigital/skeleton skeleton`),
   exclude it from the workspace (`exclude = ["skeleton"]`), depend on it, and copy the whole `[patch]` section from this `Cargo.toml` into the
   new root `Cargo.toml`, with `libs/` paths made `skeleton/libs/` — Cargo only applies `[patch]` from the root workspace, and the toolkit needs the patched egui and winit:
   ```toml
   skeleton-ui = { path = "skeleton/crates/skeleton-ui" }
   gui = { path = "skeleton/libs/gui/crates/gui", default-features = false }
   ```
3. Implement `SkeletonApp`: `info` and `body` are required; `commands`/`command` give menu items, shortcuts
   (`"Cmd+K"`, `"F5"`, `"Shift+F5"`; `Cmd` is Ctrl on Linux/Windows) and toolbar buttons; `update` drains jobs;
   `overlays` draws dialogs; `close` saves state.
4. `fn main` calls `skeleton_ui::run(&INFO, LaunchArgs::from_env(), |ctx| App::new(ctx))`.

## Build and check

```sh
cargo run -p blank
cargo run -p blank -- --screenshot /tmp/blank.png             # render, save, quit
cargo run -p blank -- --run blank.hello --screenshot /tmp/x.png # fire commands first (repeatable)
cargo run -p blank -- --keys Down,Cmd+K --screenshot /tmp/x.png  # then press keys, a few frames apart
```

## Updating the GUI toolkit

The toolkit, egui and winit live in `libs/` and build offline with no git dependencies. Edit them in place; see
`libs/README.md`. Their copyright notices are in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

License: MIT OR Apache-2.0.
