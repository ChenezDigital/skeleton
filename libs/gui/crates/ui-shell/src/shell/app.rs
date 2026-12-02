//! `app::run`, the eframe entry point, and `native_options`: the root window opens where it was and the runtime is
//! installed on eframe's context. Behind the `app` feature because eframe is a heavy, platform-specific dependency.
//!
//! Apps with their own eframe `App` call the hooks of [`embed`] instead, as `run`'s driver does.

use super::embed::{self, CloseDecision};
use crate::runtime::InstallSpec;
use crate::runtime::frame::{FrameInput, FrameOutput, request_repaint_after};
use gui_behavior::placement::Defaults;
use gui_host::target::{Backend, ShellInfo};
use gui_window::policy::Decision;
use gui_window::restore::Store;
use gui_window::system::{SystemWindows, WindowSystem};
use egui::{Context, Ui};
use std::sync::{Arc, Mutex};
use web_time::Instant;

/// What `run` needs of the app.
#[non_exhaustive]
pub struct AppSpec {
    /// The root window's title.
    pub title: String,
    /// The app id: the Wayland app id and the name eframe stores the app under.
    pub app_id: String,
    /// The platform the app runs on.
    pub shell_info: ShellInfo,
    /// The first window's size and the smallest window.
    pub defaults: Defaults,
    /// Where window placement is kept.
    pub placement: Arc<Mutex<Store>>,
    /// The OS services the window host reads: the system pointer, button and modifier state, and the pointer's warp.
    pub window_system: Arc<dyn WindowSystem>,
    /// Who draws the root window's frame (`gui_window::policy::decide_for`). Unset: the OS draws it.
    pub frame: Option<Decision>,
    /// Whether the stories' command sets load ([`InstallSpec::stories`]): the gallery's spec sets it.
    pub stories: bool,
    /// The window's icon as PNG bytes; `None` keeps eframe's default.
    pub icon: Option<&'static [u8]>,
    /// The graphics interface the window prefers to draw with.
    pub graphics: Graphics,
}

/// The graphics interface a window draws with. A preference: one this computer cannot draw the window with (no
/// driver, or one that fails) gives way to the one `Auto` picks, so the window always opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Graphics {
    /// wgpu's pick: the system's native interface on the fastest adapter.
    #[default]
    Auto,
    /// Vulkan (Windows, Linux).
    Vulkan,
    /// DirectX 12 (Windows).
    Dx12,
    /// Metal (macOS).
    Metal,
    /// OpenGL, the widest supported and the slowest.
    OpenGl,
}

impl Graphics {
    /// The interfaces worth offering on the platform the build runs on, `Auto` first.
    pub fn offered() -> &'static [Graphics] {
        if cfg!(windows) {
            &[Graphics::Auto, Graphics::Dx12, Graphics::Vulkan, Graphics::OpenGl]
        } else if cfg!(target_os = "macos") {
            &[Graphics::Auto, Graphics::Metal]
        } else {
            &[Graphics::Auto, Graphics::Vulkan, Graphics::OpenGl]
        }
    }

    /// The interface's name as its vendor writes it; `Auto` has none.
    pub fn name(self) -> &'static str {
        match self {
            Graphics::Auto => "",
            Graphics::Vulkan => "Vulkan",
            Graphics::Dx12 => "DirectX 12",
            Graphics::Metal => "Metal",
            Graphics::OpenGl => "OpenGL",
        }
    }

    /// The key it is saved under: `auto`, `vulkan`, `dx12`, `metal`, `opengl`.
    pub fn key(self) -> &'static str {
        match self {
            Graphics::Auto => "auto",
            Graphics::Vulkan => "vulkan",
            Graphics::Dx12 => "dx12",
            Graphics::Metal => "metal",
            Graphics::OpenGl => "opengl",
        }
    }

    /// The interface saved as `key`; an unknown key is `Auto`.
    pub fn from_key(key: &str) -> Graphics {
        [Graphics::Vulkan, Graphics::Dx12, Graphics::Metal, Graphics::OpenGl].into_iter().find(|g| g.key() == key).unwrap_or_default()
    }
}

impl AppSpec {
    /// A spec for `app_id` titled `title`, with the running build's shell on the backend winit opens by default (the one
    /// `run` opens its windows on) and an in-memory placement store.
    pub fn new(app_id: impl Into<String>, title: impl Into<String>, defaults: Defaults) -> Self {
        AppSpec {
            title: title.into(),
            app_id: app_id.into(),
            shell_info: ShellInfo::default().backend(Backend::from_env()),
            defaults,
            placement: Arc::new(Mutex::new(Store::in_memory())),
            window_system: Arc::new(SystemWindows),
            frame: None,
            stories: false,
            icon: None,
            graphics: Graphics::Auto,
        }
    }

    /// The graphics interface the window prefers (see [`Graphics`]).
    pub fn graphics(mut self, graphics: Graphics) -> Self {
        self.graphics = graphics;
        self
    }

    /// The window's icon, as PNG bytes: the taskbar, the window switcher and the title bar show it where the platform
    /// takes it from the window (X11, Windows). A PNG that does not decode is reported on stderr and the default stays.
    pub fn icon(mut self, png: Option<&'static [u8]>) -> Self {
        self.icon = png;
        self
    }

    /// Loads the stories' command sets too, for an app that shows stories (the gallery).
    pub fn stories(mut self) -> Self {
        self.stories = true;
        self
    }

    /// Sets the placement store, shared by every window of the app.
    pub fn placement(mut self, store: Arc<Mutex<Store>>) -> Self {
        self.placement = store;
        self
    }

    /// Sets the OS services the window host reads.
    pub fn window_system(mut self, window_system: Arc<dyn WindowSystem>) -> Self {
        self.window_system = window_system;
        self
    }

    /// Sets the decision on who draws the root window's frame. The native options decorate the window by it and
    /// the runtime reads the window's chrome from it.
    pub fn frame(mut self, decision: Decision) -> Self {
        self.frame = Some(decision);
        self
    }

    /// Sets the shell info.
    pub fn shell_info(mut self, shell_info: ShellInfo) -> Self {
        self.shell_info = shell_info;
        self
    }
}

/// The app `run` drives.
pub trait ShellApp {
    /// What the runtime reads before each pass.
    fn frame_input(&mut self) -> FrameInput;

    /// Shows the root window.
    fn ui(&mut self, ui: &mut Ui);

    /// Runs before each frame, also while the window is minimized or hidden and `ui` does not run.
    /// `WindowHost::visible` tells which.
    fn logic(&mut self, _ctx: &Context) {}

    /// Runs each frame with the clock's reading, which layer 8 cannot take itself. Returns when the app next needs a
    /// frame without input (a pending save, a retry), or `None`. The driver asks for a frame at that instant.
    fn tick(&mut self, _now: Instant) -> Option<Instant> {
        None
    }

    /// Decides what a close request of the root window does. Runs in `logic`, so it also runs for a hidden window.
    fn close_requested(&mut self) -> CloseDecision {
        CloseDecision::Close
    }

    /// Receives what the runtime accumulated since the last frame: fired commands, announcements, the chrome toggle.
    fn output(&mut self, _output: FrameOutput) {}
}

/// eframe's `App` over a `ShellApp`: an app with its own eframe `App`, calling the hooks of [`embed`] as every such
/// app does.
struct Driver<A> {
    app: A,
}

impl<A: ShellApp> eframe::App for Driver<A> {
    fn raw_input_hook(&mut self, ctx: &Context, _: &mut crate::runtime::egui::input::RawInput) {
        embed::before_input(ctx, |output| {
            self.app.output(output);
            self.app.frame_input()
        });
    }

    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.app.logic(ctx);
        let now = crate::runtime::motion::now();
        if let Some(due) = self.app.tick(now) {
            request_repaint_after(ctx, due.saturating_duration_since(now).as_secs_f64());
        }
        embed::logic(ctx, || self.app.close_requested());
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        #[cfg(not(target_arch = "wasm32"))]
        embed::before_ui(ui.ctx(), frame);
        #[cfg(target_arch = "wasm32")]
        let _ = frame;
        self.app.ui(ui);
    }
}

/// The native options for the root window: its saved placement, else the defaults.
#[cfg(not(target_arch = "wasm32"))]
pub fn native_options(spec: &AppSpec) -> eframe::NativeOptions {
    use gui_behavior::placement::place;
    use gui_window::policy::apply;
    use gui_window::restore::MAIN;
    use egui::{Pos2, ViewportBuilder};
    let saved = spec.placement.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get(MAIN);
    // The monitors are not known before the window exists, so the saved geometry is kept as it is.
    let placed = place(saved.as_ref(), &[], None, &spec.defaults);
    let scale = placed.scale.max(f32::EPSILON);
    let mut viewport = ViewportBuilder::default()
        .with_title(spec.title.clone())
        .with_app_id(spec.app_id.clone())
        .with_inner_size(placed.normal.size)
        .with_min_inner_size(spec.defaults.min)
        .with_maximized(placed.maximized)
        .with_fullscreen(placed.fullscreen);
    if let Some([x, y]) = placed.position_px {
        viewport = viewport.with_position(Pos2::new(x as f32 / scale, y as f32 / scale));
    }
    if let Some(decision) = &spec.frame {
        viewport = apply(viewport, &decision.frame);
    }
    if let Some(png) = spec.icon {
        match eframe::icon_data::from_png_bytes(png) {
            Ok(icon) => viewport = viewport.with_icon(std::sync::Arc::new(icon)),
            Err(e) => eprintln!("the window icon does not decode as a PNG: {e}"),
        }
    }
    let mut options = eframe::NativeOptions { viewport, ..eframe::NativeOptions::default() };
    prefer_graphics(&mut options, spec.graphics);
    options
}

/// Makes the window draw with `graphics` where it can. Every interface wgpu opens stays enabled, so a missing or broken
/// driver for the one asked for cannot stop the window opening: the adapter picked is the best one of that interface
/// that can draw to the window, else the best of any.
#[cfg(not(target_arch = "wasm32"))]
fn prefer_graphics(options: &mut eframe::NativeOptions, graphics: Graphics) {
    use eframe::egui_wgpu::WgpuSetup;
    use eframe::wgpu::{Backend, DeviceType};
    let wanted = match graphics {
        Graphics::Auto => return,
        Graphics::Vulkan => Backend::Vulkan,
        Graphics::Dx12 => Backend::Dx12,
        Graphics::Metal => Backend::Metal,
        Graphics::OpenGl => Backend::Gl,
    };
    let WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup else { return };
    setup.native_adapter_selector = Some(Arc::new(move |adapters, surface| {
        let device_rank = |kind: DeviceType| match kind {
            DeviceType::DiscreteGpu => 0,
            DeviceType::IntegratedGpu => 1,
            DeviceType::VirtualGpu => 2,
            DeviceType::Other => 3,
            DeviceType::Cpu => 4,
        };
        adapters
            .iter()
            .filter(|adapter| surface.is_none_or(|surface| adapter.is_surface_supported(surface)))
            // The interface asked for first; then a native one before OpenGL; then a real GPU before a software one.
            .min_by_key(|adapter| {
                let info = adapter.get_info();
                (info.backend != wanted, info.backend == Backend::Gl, device_rank(info.device_type))
            })
            .cloned()
            .ok_or_else(|| "no graphics adapter can draw to the window".to_owned())
    }));
}

/// Installs the runtime on eframe's context, then builds the app with `make`. An install error (two style
/// replacements for one style key) ends the start with it.
fn create<A: ShellApp + 'static>(
    spec: AppSpec,
    make: impl FnOnce(&Context) -> A + 'static,
) -> impl FnOnce(&eframe::CreationContext<'_>) -> Result<Box<dyn eframe::App>, Box<dyn std::error::Error + Send + Sync>> {
    move |cc| {
        let ctx = cc.egui_ctx.clone();
        let system = crate::runtime::env::SystemReader::start(move || ctx.request_repaint());
        let mut install = InstallSpec::new(spec.shell_info, spec.window_system).placement(spec.placement).system(system).app_id(spec.app_id.clone());
        if let Some(decision) = spec.frame {
            install = install.frame(decision);
        }
        if spec.stories {
            install = install.stories();
        }
        // The suite's interface face; an app that installs its own fonts in `make` replaces it.
        let fonts = crate::fonts::UiFonts::new(&crate::fonts::I18nScripts);
        embed::install(&cc.egui_ctx, install, &fonts).map_err(|error| format!("the runtime could not be installed: {error}"))?;
        Ok(Box::new(Driver { app: make(&cc.egui_ctx) }))
    }
}

/// Opens the root window and runs `make`'s app until it closes. The runtime is installed on eframe's context
/// before `make` runs; an install error ends the run with it.
#[cfg(not(target_arch = "wasm32"))]
pub fn run<A: ShellApp + 'static>(spec: AppSpec, make: impl FnOnce(&Context) -> A + 'static) -> eframe::Result {
    let options = native_options(&spec);
    let title = spec.app_id.clone();
    eframe::run_native(&title, options, Box::new(create(spec, make)))
}

/// Runs `make`'s app on `canvas`. The runtime is installed on eframe's context before `make` runs. The returned
/// runner owns the running app; dropping it does not stop the app, `destroy` does.
#[cfg(target_arch = "wasm32")]
pub async fn start_web<A: ShellApp + 'static>(
    canvas: eframe::web_sys::HtmlCanvasElement,
    spec: AppSpec,
    make: impl FnOnce(&Context) -> A + 'static,
) -> Result<eframe::WebRunner, eframe::wasm_bindgen::JsValue> {
    let runner = eframe::WebRunner::new();
    runner.start(canvas, eframe::WebOptions::default(), Box::new(create(spec, make))).await?;
    Ok(runner)
}
