use crate::app::{Appearance, SkeletonApp, ids};
use crate::{about, menus, screenshot::Screenshot};
use gui::menu::{MenuBar, MenuBarUi};
use gui::ui::bars::{Bar, BarKind};
use gui::ui::contract::ShowContainer as _;
use gui::theme::ModeChoice;
use gui::ui::contract::Tracked;
use gui::ui::runtime::commands::{AppCatalog, CommandInput, CommandState, CommandStates};
use gui::ui::runtime::env::{RootEnv, WindowKey};
use gui::ui::runtime::frame::{FrameInput, FrameOutput};
use gui::ui::shell::app::{AppSpec, ShellApp};
use gui::ui::shell::embed::CloseDecision;
use gui::ui::shell::{AppShell, Slot, SlotSize, Title, TitleBar};
use egui::{Context, Ui};
use serde::{Deserialize, Serialize};
use skeleton_core::{AppPaths, CommandSpec, LaunchArgs, Settings};

/// What the skeleton itself remembers between runs.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
struct ShellPrefs {
    mode: String,
    toolbar: bool,
    status_bar: bool,
}

impl Default for ShellPrefs {
    fn default() -> Self {
        Self { mode: "system".into(), toolbar: true, status_bar: true }
    }
}

fn mode_of(name: &str) -> ModeChoice {
    match name {
        "light" => ModeChoice::Light,
        "dark" => ModeChoice::Dark,
        _ => ModeChoice::System,
    }
}

struct Shell<A: SkeletonApp> {
    app: A,
    ctx: Context,
    env: RootEnv,
    prefs: Settings<ShellPrefs>,
    generation: u64,
    /// The interface language the menus were built in.
    language: String,
    catalog: AppCatalog,
    bar: Tracked<MenuBar>,
    /// The toggles' checked states, which the menus show as checks.
    states: Tracked<CommandStates>,
    /// The ids of every command, read for their states each frame.
    command_ids: Vec<&'static str>,
    about: bool,
    screenshot: Option<Screenshot>,
    startup: Vec<String>,
    /// `--keys` still to press, and frames to wait before the next.
    keys: std::collections::VecDeque<gui::keymap::Chord>,
    key_wait: u32,
}

/// Frames between scripted key presses, so the app's background work (listings) can settle between them.
const KEY_GAP: u32 = 8;

impl<A: SkeletonApp> Shell<A> {
    fn new(app: A, ctx: &Context, args: &LaunchArgs) -> Self {
        let paths = AppPaths::for_app(app.info().id);
        let prefs = Settings::<ShellPrefs>::load(paths.config.join("shell.toml"));
        let env = RootEnv::new().mode(mode_of(&prefs.value.mode));
        let screenshot = args.screenshot.clone().map(|p| Screenshot::new(p, args.screenshot_frames.unwrap_or(30)));
        let mut shell = Self {
            app,
            ctx: ctx.clone(),
            env,
            prefs,
            generation: u64::MAX,
            language: String::new(),
            catalog: menus::catalog(ctx, &[], 0),
            bar: Tracked::new(MenuBar::new(Vec::new())),
            states: Tracked::new(CommandStates::new()),
            command_ids: Vec::new(),
            about: false,
            screenshot,
            startup: args.run.clone(),
            keys: args
                .keys
                .iter()
                .filter_map(|name| match gui::keymap::Chord::parse(name) {
                    Ok(chord) => Some(chord),
                    Err(e) => {
                        log::warn!("--keys: cannot read {name}: {e:?}");
                        None
                    }
                })
                .collect(),
            key_wait: KEY_GAP * 3,
        };
        shell.rebuild_commands();
        shell
    }

    /// Whether the command `id` is on: the skeleton's own toggles, else what the app says.
    fn checked(&self, id: &str) -> Option<bool> {
        match id {
            ids::TOOLBAR => Some(self.prefs.value.toolbar),
            ids::STATUS_BAR => Some(self.prefs.value.status_bar),
            ids::MODE_SYSTEM => Some(self.prefs.value.mode == "system"),
            ids::MODE_LIGHT => Some(self.prefs.value.mode == "light"),
            ids::MODE_DARK => Some(self.prefs.value.mode == "dark"),
            _ => self.app.checked(id),
        }
    }

    /// The toggles' states for this frame; the revision moves only when one changed.
    fn update_states(&mut self) {
        let mut states = CommandStates::new();
        for &id in &self.command_ids {
            if let Some(on) = self.checked(id) {
                states.set(gui::keymap::CommandRef::new(id), CommandState::new().checked(on));
            }
        }
        if *self.states != states {
            self.states.edit(|held| *held = states);
        }
    }

    fn all_commands(&self) -> Vec<CommandSpec> {
        let mut specs = self.app.commands();
        specs.extend(menus::skeleton_commands(self.app.appearance_in_menu()));
        specs
    }

    fn rebuild_commands(&mut self) {
        let generation = self.app.commands_generation();
        let language = menus::language(&self.ctx);
        if generation == self.generation && language == self.language {
            return;
        }
        // A new language is a new catalog generation too, so the command labels it carries are read again.
        let catalog_generation = if language == self.language { generation } else { self.generation.max(generation).wrapping_add(1) };
        self.generation = generation;
        self.language = language;
        let specs = self.all_commands();
        self.command_ids = specs.iter().map(|s| s.id).collect();
        self.catalog = menus::catalog(&self.ctx, &specs, catalog_generation);
        self.bar = Tracked::new(menus::menu_bar(&self.ctx, self.app.info().name, &self.app.menus(), &specs));
    }

    fn set_mode(&mut self, name: &str) {
        self.prefs.value.mode = name.into();
        self.env.mode = mode_of(name);
    }

    fn press_scripted_key(&mut self, ctx: &Context) {
        if self.keys.is_empty() {
            return;
        }
        ctx.request_repaint();
        if self.key_wait > 0 {
            self.key_wait -= 1;
            return;
        }
        if let Some(chord) = self.keys.pop_front() {
            log::debug!("scripted key {chord:?}");
            // Through the runtime's own injection, so the key passes every input stage as a real press does.
            gui::ui::runtime::windows::WindowHost::of(ctx).inject_key(egui::ViewportId::ROOT, chord.key, chord.mods, false);
            self.key_wait = KEY_GAP;
        }
    }

    fn run_command(&mut self, id: &str) {
        match id {
            ids::ABOUT => self.about = true,
            ids::TOOLBAR => self.prefs.value.toolbar = !self.prefs.value.toolbar,
            ids::STATUS_BAR => self.prefs.value.status_bar = !self.prefs.value.status_bar,
            ids::MODE_SYSTEM => self.set_mode("system"),
            ids::MODE_LIGHT => self.set_mode("light"),
            ids::MODE_DARK => self.set_mode("dark"),
            _ => self.app.command(id, &self.ctx),
        }
    }
}

impl<A: SkeletonApp> ShellApp for Shell<A> {
    fn frame_input(&mut self) -> FrameInput {
        self.rebuild_commands();
        self.update_states();
        FrameInput::new(self.env.clone()).commands(CommandInput::new().catalog(self.catalog.clone()).states(&self.states))
    }

    fn logic(&mut self, ctx: &Context) {
        for id in std::mem::take(&mut self.startup) {
            self.run_command(&id);
        }
        self.app.update(ctx);
        let current = Appearance::from_name(&self.prefs.value.mode);
        if let Some(wanted) = self.app.appearance(current).filter(|&a| a != current) {
            self.set_mode(wanted.name());
        }
        self.press_scripted_key(ctx);
        if let Some(shot) = &mut self.screenshot {
            shot.step(ctx);
        }
    }

    fn ui(&mut self, ui: &mut Ui) {
        let toolbar = self.prefs.value.toolbar && self.app.has_toolbar();
        let status = self.prefs.value.status_bar && self.app.has_status();
        let name = self.app.info().name;
        AppShell::new(WindowKey::main())
            .title_bar(move |ui, _, s: &mut Self| {
                TitleBar::new().show_titled(
                    ui,
                    Title::new(name),
                    |ui, _| {
                        MenuBarUi::new(&s.bar).target(menus::target()).show(ui);
                    },
                    |_, _| {},
                );
            })
            // As tall as the app's toolbar: one line of buttons, or icons stacked over their labels.
            .top(Slot::new("toolbar").size(SlotSize::Content).visible(toolbar).reveal(), |ui, _, s: &mut Self| s.app.toolbar(ui))
            .status(status, |ui, _, s: &mut Self| {
                Bar::new("Status", BarKind::Status).show(ui, |ui, _| s.app.status(ui));
            })
            .body_label(name)
            .body(|ui, _, s: &mut Self| s.app.body(ui))
            .show(ui, self);
        about::show(ui, &mut self.about, self.app.info());
        self.app.overlays(ui);
    }

    fn output(&mut self, output: FrameOutput) {
        for fired in output.fired {
            let id = fired.command.id.clone();
            log::debug!("command {id}");
            self.run_command(&id);
        }
        if let Err(e) = self.prefs.save() {
            log::warn!("cannot save {}: {e}", self.prefs.path().display());
        }
    }

    fn close_requested(&mut self) -> CloseDecision {
        if !self.app.close() {
            return CloseDecision::Hold;
        }
        let _ = self.prefs.save();
        CloseDecision::Close
    }
}

/// Opens the app's window and runs until it closes. `info` names the window before the app exists; `make` builds
/// the app once the UI context does, so it can keep the context (for example to wake the UI from background jobs).
pub fn run<A: SkeletonApp>(info: &skeleton_core::AppInfo, args: LaunchArgs, make: impl FnOnce(&Context) -> A + 'static) -> Result<(), String> {
    run_with(info, args, gui::ui::shell::app::Graphics::Auto, make)
}

/// [`run`], the window drawing with `graphics` where the computer can (a saved preference, read before the window
/// opens).
pub fn run_with<A: SkeletonApp>(
    info: &skeleton_core::AppInfo,
    args: LaunchArgs,
    graphics: gui::ui::shell::app::Graphics,
    make: impl FnOnce(&Context) -> A + 'static,
) -> Result<(), String> {
    let defaults = gui::behavior::placement::Defaults::new(info.window_size, info.min_window_size);
    let spec = AppSpec::new(info.id, info.name, defaults).icon(info.icon).graphics(graphics);
    gui::ui::shell::app::run(spec, move |ctx| Shell::new(make(ctx), ctx, &args)).map_err(|e| e.to_string())
}
