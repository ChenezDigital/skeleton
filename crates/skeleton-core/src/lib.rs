//! The GUI-free foundation every skeleton app shares.
//!
//! Nothing here depends on egui or the GUI toolkit, so services (a sync engine, a CLI, tests) can use it
//! without pulling a window toolkit in.

#![forbid(unsafe_code)]

pub mod args;
pub mod commands;
pub mod info;
pub mod jobs;
pub mod logging;
pub mod paths;
pub mod settings;

pub use args::LaunchArgs;
pub use commands::{CommandSpec, MenuSpec};
pub use info::AppInfo;
pub use jobs::{JobHandle, Jobs};
pub use paths::AppPaths;
pub use settings::Settings;
