use std::path::PathBuf;

/// The command-line switches every skeleton app understands; the rest is left for the app.
#[derive(Clone, Debug, Default)]
pub struct LaunchArgs {
    /// `--screenshot <file.png>`: render a few frames, save the window to the file and quit.
    pub screenshot: Option<PathBuf>,
    /// `--frames <n>`: frames to render before the screenshot (default 30).
    pub screenshot_frames: Option<u32>,
    /// `--run <command.id>` (repeatable): commands fired once the window is up, in order. For scripted checks.
    pub run: Vec<String>,
    /// `--keys Down,Shift+Down,Backspace` (repeatable): key chords sent one by one once the window is up,
    /// after the `--run` commands. For scripted checks of keyboard handling.
    pub keys: Vec<String>,
    /// Everything not understood here, in order.
    pub rest: Vec<String>,
}

impl LaunchArgs {
    pub fn from_env() -> Self {
        Self::parse(std::env::args().skip(1))
    }

    pub fn parse(args: impl IntoIterator<Item = String>) -> Self {
        let mut out = Self::default();
        let mut it = args.into_iter();
        while let Some(a) = it.next() {
            match a.as_str() {
                "--screenshot" => out.screenshot = it.next().map(PathBuf::from),
                "--run" => out.run.extend(it.next()),
                "--keys" => out.keys.extend(it.next().iter().flat_map(|k| k.split(',')).map(|k| k.trim().to_string()).filter(|k| !k.is_empty())),
                "--frames" => out.screenshot_frames = it.next().and_then(|n| n.parse().ok()),
                _ => out.rest.push(a),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_known_and_keeps_rest() {
        let a = super::LaunchArgs::parse(["x".into(), "--screenshot".into(), "/tmp/a.png".into(), "--frames".into(), "5".into(), "--run".into(), "a.b".into()]);
        assert_eq!(a.run, vec!["a.b".to_string()]);
        assert_eq!(a.screenshot.unwrap().to_str(), Some("/tmp/a.png"));
        assert_eq!(a.screenshot_frames, Some(5));
        let k = super::LaunchArgs::parse(["x".into(), "--keys".into(), "Down, Backspace".into()]);
        assert_eq!(k.keys, vec!["Down".to_string(), "Backspace".to_string()]);
        assert_eq!(a.rest, vec!["x".to_string()]);
    }
}
