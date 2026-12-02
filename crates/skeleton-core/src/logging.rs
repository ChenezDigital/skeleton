/// Starts logging to stderr. `RUST_LOG` overrides the default level (`info` for the app's crates, `warn` otherwise).
pub fn init(app_crate: &str) {
    let default = format!("warn,{}=info,skeleton_core=info,skeleton_ui=info", app_crate.replace('-', "_"));
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(default)).try_init();
}
