use serde::{Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};

/// A TOML settings file holding `T`. Loading never fails: a missing or broken file yields the default and
/// the broken file is kept aside as `*.bad` so the user's data is not lost.
#[derive(Debug)]
pub struct Settings<T> {
    path: PathBuf,
    pub value: T,
    saved: Option<String>,
}

impl<T: Serialize + DeserializeOwned + Default> Settings<T> {
    pub fn load(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let value = match std::fs::read_to_string(&path) {
            Ok(text) => match toml::from_str(&text) {
                Ok(v) => v,
                Err(e) => {
                    log::warn!("settings {}: {e}; using defaults", path.display());
                    let _ = std::fs::rename(&path, path.with_extension("toml.bad"));
                    T::default()
                }
            },
            Err(_) => T::default(),
        };
        let saved = toml::to_string_pretty(&value).ok();
        Self { path, value, saved }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Writes the file when the value changed since the last load or save. Atomic: temp file then rename.
    pub fn save(&mut self) -> std::io::Result<bool> {
        let text = toml::to_string_pretty(&self.value).map_err(std::io::Error::other)?;
        if self.saved.as_deref() == Some(text.as_str()) {
            return Ok(false);
        }
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("toml.tmp");
        std::fs::write(&tmp, &text)?;
        std::fs::rename(&tmp, &self.path)?;
        self.saved = Some(text);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Serialize, serde::Deserialize, Default, PartialEq, Debug)]
    struct S {
        n: u32,
    }

    #[test]
    fn round_trip_and_skip_unchanged() {
        let dir = std::env::temp_dir().join(format!("skeleton-settings-{}", std::process::id()));
        let file = dir.join("s.toml");
        let mut s = Settings::<S>::load(&file);
        assert_eq!(s.value, S::default());
        assert!(!s.save().unwrap());
        s.value.n = 7;
        assert!(s.save().unwrap());
        assert_eq!(Settings::<S>::load(&file).value.n, 7);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
