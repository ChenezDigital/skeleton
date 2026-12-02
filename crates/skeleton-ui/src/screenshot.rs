//! `--screenshot <file.png>`: lets the window settle for some frames, saves it and closes. For docs and visual checks.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) struct Screenshot {
    path: PathBuf,
    frames_left: u32,
    requested: bool,
    done: Arc<AtomicBool>,
}

impl Screenshot {
    pub(crate) fn new(path: PathBuf, frames: u32) -> Self {
        Self { path, frames_left: frames, requested: false, done: Arc::new(AtomicBool::new(false)) }
    }

    pub(crate) fn step(&mut self, ctx: &egui::Context) {
        ctx.request_repaint();
        if self.frames_left > 0 {
            self.frames_left -= 1;
        } else if !self.requested {
            self.requested = true;
            let (path, done, wake) = (self.path.clone(), self.done.clone(), ctx.clone());
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |image| {
                match save_png(&path, &image) {
                    Ok(()) => log::info!("screenshot saved to {}", path.display()),
                    Err(e) => log::error!("screenshot {}: {e}", path.display()),
                }
                done.store(true, Ordering::Release);
                wake.request_repaint();
            })));
        } else if self.done.load(Ordering::Acquire) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

fn save_png(path: &std::path::Path, image: &egui::ColorImage) -> Result<(), String> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let file = std::io::BufWriter::new(std::fs::File::create(path).map_err(|e| e.to_string())?);
    let [w, h] = image.size;
    let mut enc = png::Encoder::new(file, w as u32, h as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let bytes: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect();
    enc.write_header().and_then(|mut w| w.write_image_data(&bytes)).map_err(|e| e.to_string())
}
