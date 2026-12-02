# libs

The GUI packages the skeleton and every app built on it (such as Cyberdog) depend on: the `gui` dependency
plus the root `[patch.crates-io]` block. Everything else comes from crates.io, so `cargo build --offline` works
once the crates.io cache is filled.

| Folder | What it is |
|---|---|
| `gui/` | The GUI toolkit: windows, menus, keymap, themes, dialogs, panels, widgets. Apps import the facade crate `gui`. |
| `egui/` | egui 0.37 with the patches the toolkit needs (viewport hooks, IME, …). Only the 9 crates used are kept. |
| `winit/` | winit 0.30.13 with patches (listed in `winit/PATCHES.md`). |

These folders build on open-source projects; their copyright notices and licenses are in
`../THIRD_PARTY_LICENSES.md`, which must ship with any build. The stock egui 0.37 release lacks the patches the
toolkit calls into, so it can't be dropped in.

## Notes

- Code behind features that were removed is left in the source but never compiled, so the `unexpected_cfgs` lint
  is allowed in the workspace.
- `egui/crates/egui/src/ime_context.rs` has one `#[allow(deprecated)]` (path dependencies aren't lint-capped).
- `grep -rn 'git =' libs --include=Cargo.toml` must stay empty: everything builds from local paths.
