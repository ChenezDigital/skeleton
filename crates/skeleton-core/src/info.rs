/// Who the app is: shown in the title, About box and used for config paths.
#[derive(Clone, Debug)]
pub struct AppInfo {
    /// Stable machine id (`cyberdog`): config directory and window placement key.
    pub id: &'static str,
    /// Display name (`Cyberdog`).
    pub name: &'static str,
    pub version: &'static str,
    /// One line on what the app is.
    pub tagline: &'static str,
    pub authors: &'static str,
    pub license: &'static str,
    pub homepage: &'static str,
    /// Initial window size in points.
    pub window_size: [f32; 2],
    /// Smallest window size in points.
    pub min_window_size: [f32; 2],
    /// The window's icon as PNG bytes (`include_bytes!` of a square PNG of 128 px at most: X11 refuses a 256 px one, over its largest request); `None` keeps the
    /// toolkit's default.
    pub icon: Option<&'static [u8]>,
}

impl AppInfo {
    pub const fn new(id: &'static str, name: &'static str, version: &'static str) -> Self {
        Self {
            id,
            name,
            version,
            tagline: "",
            authors: "",
            license: "",
            homepage: "",
            window_size: [1200.0, 800.0],
            min_window_size: [640.0, 400.0],
            icon: None,
        }
    }
}
