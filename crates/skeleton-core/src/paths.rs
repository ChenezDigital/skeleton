use std::path::{Path, PathBuf};

/// Per-user directories of an app, following the platform's conventions
/// (XDG on Linux, `~/Library` on macOS, `%APPDATA%` on Windows).
#[derive(Clone, Debug)]
pub struct AppPaths {
    pub config: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
}

impl AppPaths {
    pub fn for_app(app_id: &str) -> Self {
        let base = |d: Option<PathBuf>| d.unwrap_or_else(std::env::temp_dir).join(app_id);
        Self { config: base(dirs::config_dir()), data: base(dirs::data_dir()), cache: base(dirs::cache_dir()) }
    }

    /// Paths under one root, for tests and portable installs.
    pub fn rooted(root: &Path) -> Self {
        Self { config: root.join("config"), data: root.join("data"), cache: root.join("cache") }
    }

    pub fn settings_file(&self) -> PathBuf {
        self.config.join("settings.toml")
    }

    pub fn ensure(&self) -> std::io::Result<()> {
        for dir in [&self.config, &self.data, &self.cache] {
            std::fs::create_dir_all(dir)?;
        }
        Ok(())
    }
}
