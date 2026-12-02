use gui::theme::TypeRole;
use gui::ui::buttons::Link;
use gui::ui::contract::{Bind, Show as _, ShowContainer as _};
use gui::ui::dialog::Dialog;
use gui::ui::display::{Shade, Text};
use gui::ui::layout_components::Stack;
use gui::ui::sections::{DialogRole, FooterButton};
use egui::Ui;
use skeleton_core::AppInfo;
use std::sync::OnceLock;

/// The side of the app's icon in the box, in points.
const ICON: f32 = 64.0;
/// The widest the box's text runs before it wraps.
const WIDTH: f32 = 380.0;

/// Help › About: the app's icon beside its name and version, what it is, then its details as label–value rows, the
/// homepage a link that opens in the browser.
pub(crate) fn show(ui: &mut Ui, open: &mut bool, info: &AppInfo) {
    if !*open {
        return;
    }
    let ctx = ui.ctx().clone();
    let tr = |text: &str| crate::menus::tr(&ctx, text);
    let icon = info.icon.and_then(|png| icon_texture(&ctx, png));
    Dialog::new(tr(&format!("About {}", info.name)))
        .opened(Bind::bound(open))
        .buttons([FooterButton::new(tr("OK"), DialogRole::Accept)])
        .show(ui, |ui, _| {
            ui.set_max_width(WIDTH);
            // The icon, and beside it the name over the version.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 14.0;
                if let Some(texture) = &icon {
                    ui.add(egui::Image::new((texture.id(), egui::vec2(ICON, ICON))));
                }
                ui.vertical(|ui| {
                    ui.add_space(8.0);
                    Text::new(info.name).role(TypeRole::Title).show(ui);
                    Text::new(tr(&format!("Version {}", info.version))).shade(Shade::Muted).show(ui);
                });
            });
            if !info.tagline.is_empty() {
                ui.add_space(10.0);
                Text::new(tr(info.tagline)).show(ui);
            }
            let rows: Vec<(&str, &str)> =
                [("Authors", info.authors), ("License", info.license), ("Website", info.homepage)].into_iter().filter(|(_, v)| !v.is_empty()).collect();
            if rows.is_empty() {
                return;
            }
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(6.0);
            Stack::new().show(ui, |ui, _| {
                egui::Grid::new("skeleton.about.details").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                    for &(label, value) in &rows {
                        Text::new(tr(label)).shade(Shade::Muted).show(ui);
                        if label == "Website" {
                            // The address without its scheme, as it reads; a click opens it in the browser.
                            let shown = value.trim_start_matches("https://").trim_start_matches("http://");
                            let link = Link::new(shown.to_string()).show(ui);
                            if link.clicked() {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(value));
                            }
                            link.response.on_hover_text(value);
                        } else {
                            Text::new(tr(value)).show(ui);
                        }
                        ui.end_row();
                    }
                });
            });
        });
}

/// The app's icon as a texture, decoded once from its PNG bytes; `None` when they do not decode.
fn icon_texture(ctx: &egui::Context, png: &'static [u8]) -> Option<egui::TextureHandle> {
    static ICON_TEXTURE: OnceLock<Option<egui::TextureHandle>> = OnceLock::new();
    ICON_TEXTURE
        .get_or_init(|| {
            let image = decode_rgba(png)?;
            Some(ctx.load_texture("skeleton.about.icon", image, egui::TextureOptions::LINEAR))
        })
        .clone()
}

/// The PNG `bytes` as an RGBA picture: 8-bit, palette and grey expanded, an alpha channel added when missing.
fn decode_rgba(bytes: &[u8]) -> Option<egui::ColorImage> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16 | png::Transformations::ALPHA);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buf).ok()?;
    let data = &buf[..frame.buffer_size()];
    let (w, h) = (frame.width as usize, frame.height as usize);
    match frame.color_type {
        png::ColorType::Rgba => Some(egui::ColorImage::from_rgba_unmultiplied([w, h], data)),
        png::ColorType::GrayscaleAlpha => {
            let rgba: Vec<u8> = data.as_chunks::<2>().0.iter().flat_map(|&[l, a]| [l, l, l, a]).collect();
            Some(egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small RGB PNG (no alpha) comes out as RGBA of its size.
    #[test]
    fn decodes_a_png_to_rgba() {
        let mut bytes = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut bytes, 2, 1);
            encoder.set_color(png::ColorType::Rgb);
            encoder.set_depth(png::BitDepth::Eight);
            encoder.write_header().unwrap().write_image_data(&[255, 0, 0, 0, 0, 255]).unwrap();
        }
        let image = decode_rgba(&bytes).unwrap();
        assert_eq!(image.size, [2, 1]);
        assert_eq!(image.pixels[0], egui::Color32::from_rgb(255, 0, 0));
        assert_eq!(image.pixels[1], egui::Color32::from_rgb(0, 0, 255));
    }
}
