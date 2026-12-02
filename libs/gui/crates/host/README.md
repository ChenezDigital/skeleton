# gui-host

The services every GUI library feature reads from the app: who the app is (`AppInfo`, and its
icon), the catalogs and current language, settings sections, command words and background jobs. The app builds
one `Host` at startup and installs it on the egui context; features read it with `Host::of(ui)` and
never take services as parameters.

```ignore
let host = gui_host::Host::builder(gui_host::AppInfo { id: "myapp", name: "My App", version: "1.0" })
    .icon_png(include_bytes!("../assets/icon-128.png"))
    .i18n(i18n)
    .settings(settings)
    .build();
host.install(&ctx); // feature `ui`
```

Every service has a default, so a test writes `Host::builder(app).install(ctx)`:

| Service | Trait | Default |
| --- | --- | --- |
| Settings sections | `SectionStore` | `MemorySections` |
| Command words | `Commands` | `NoCommands` (English labels) |
| Background work | `Jobs` | `ThreadJobs`; `InlineJobs` on wasm32 |
| Catalogs | `gui_i18n::I18n` | none (English) |

`queue::JobQueue` runs prioritised background work with one job per key on the host's `Jobs`.
Stories and tests step it with `ManualJobs`, which keeps each job until `run_next` runs it.

`Host::install_scoped` installs a host until the returned `HostScope` drops, then puts back the
one installed before. A story swaps in a fake service this way for the time it draws.

## Boundaries

- Depends on `gui-i18n`, `serde` and `toml` only. Implementations depend on this crate:
  `gui-settings` implements `SectionStore`, `gui-keymap` implements `Commands`.
- Feature `ui` adds egui for `install` and `of`. It never depends on `gui-ui`.
- A settings section is a serde struct saved as one TOML table under `Section::KEY`.
