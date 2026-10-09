//! ROLE: Play the decoded export at its encoded delays and display exact pixels.

use asciitect_io::GifPlayback;
use eframe::egui::{self, Color32, Rect, Sense, TextureHandle, TextureOptions, Ui, pos2, vec2};

pub(super) struct GifPreview {
    playback: GifPlayback,
    texture: Option<TextureHandle>,
    deadline: Option<f64>,
    paused: bool,
    pause_started: f64,
    native_size: bool,
    ended: bool,
    region: Option<[u32; 6]>,
}

impl GifPreview {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn new(playback: GifPlayback) -> Self {
        Self {
            playback,
            texture: None,
            deadline: None,
            paused: false,
            pause_started: 0.0,
            native_size: false,
            ended: false,
            region: None,
        }
    }

    fn advance_at(&mut self, now: f64) -> Result<bool, String> {
        if self.paused || self.ended {
            return Ok(false);
        }
        let mut changed = false;
        let mut deadline = self
            .deadline
            .unwrap_or(now + f64::from(self.playback.delay_ms()) / 1000.0);
        // PERF: Catch up incrementally after a long stall without monopolizing the UI.
        for _ in 0..8 {
            if now < deadline {
                break;
            }
            if self.playback.advance().map_err(|error| error.to_string())? {
                changed = true;
                deadline += f64::from(self.playback.delay_ms()) / 1000.0;
            } else {
                self.ended = true;
                break;
            }
        }
        self.deadline = Some(deadline);
        Ok(changed)
    }

    pub fn show(&mut self, ui: &mut Ui) -> Result<(), String> {
        let now = ui.input(|input| input.time);
        let mut changed = self.advance_at(now)? || self.texture.is_none();
        let mut restart = false;
        ui.horizontal(|ui| {
            if ui
                .button(if self.paused || self.ended {
                    "Play"
                } else {
                    "Pause"
                })
                .clicked()
            {
                if self.ended {
                    restart = true;
                } else if self.paused {
                    self.paused = false;
                    self.deadline = self
                        .deadline
                        .map(|deadline| deadline + now - self.pause_started);
                } else {
                    self.paused = true;
                    self.pause_started = now;
                }
            }
            if ui.button("Restart").clicked() {
                self.ended = false;
                self.paused = false;
                self.deadline = None;
                restart = true;
            }
            ui.checkbox(&mut self.native_size, "1:1");
        });
        if restart {
            self.ended = false;
            self.paused = false;
            self.deadline = None;
            self.playback.restart().map_err(|error| error.to_string())?;
            self.playback.advance().map_err(|error| error.to_string())?;
            changed = true;
        }
        if !self.paused && !self.ended {
            let deadline = *self
                .deadline
                .get_or_insert(now + f64::from(self.playback.delay_ms()) / 1000.0);
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(
                    (deadline - now).max(0.001),
                ));
        }
        self.paint(ui, changed);
        Ok(())
    }

    fn paint(&mut self, ui: &mut Ui, changed: bool) {
        let image = self.playback.image();
        let native = vec2(image.width as f32, image.height as f32);
        let bounds = vec2(ui.available_width().clamp(1.0, 320.0), 200.0);
        let pixel_points = 1.0 / ui.ctx().pixels_per_point();
        let factor = if self.native_size {
            pixel_points
        } else {
            (bounds.x / native.x)
                .min(bounds.y / native.y)
                .min(pixel_points)
        };
        let texture_limit = ui.input(|input| input.max_texture_side) as u32;
        egui::ScrollArea::both()
            .max_width(bounds.x)
            .max_height(bounds.y)
            .show_viewport(ui, |ui, viewport| {
                let (rect, response) =
                    ui.allocate_exact_size((native * factor).max(vec2(1.0, 1.0)), Sense::hover());
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Image, true, "GIF preview")
                });
                let region = if self.native_size {
                    let left = (viewport.min.x / factor).floor().max(0.0) as u32;
                    let top = (viewport.min.y / factor).floor().max(0.0) as u32;
                    let left = left.min(image.width - 1);
                    let top = top.min(image.height - 1);
                    let width = ((viewport.width() / factor).ceil() as u32 + 1)
                        .min(image.width - left)
                        .min(texture_limit);
                    let height = ((viewport.height() / factor).ceil() as u32 + 1)
                        .min(image.height - top)
                        .min(texture_limit);
                    [left, top, width, height, width, height]
                } else {
                    let width = (native.x * factor / pixel_points).round().max(1.0) as u32;
                    let height = (native.y * factor / pixel_points).round().max(1.0) as u32;
                    [
                        0,
                        0,
                        image.width,
                        image.height,
                        width.min(texture_limit),
                        height.min(texture_limit),
                    ]
                };
                if changed || self.region != Some(region) || self.texture.is_none() {
                    let pixels = sample_region(image, region);
                    if let Some(texture) = &mut self.texture {
                        texture.set(pixels, TextureOptions::NEAREST);
                    } else {
                        self.texture = Some(ui.ctx().load_texture(
                            "gif-preview",
                            pixels,
                            TextureOptions::NEAREST,
                        ));
                    }
                    self.region = Some(region);
                }
                let painted = Rect::from_min_size(
                    rect.min + vec2(region[0] as f32, region[1] as f32) * factor,
                    vec2(region[2] as f32, region[3] as f32) * factor,
                );
                crate::canvas_overlay::checkerboard(
                    ui.painter(),
                    painted.intersect(ui.clip_rect()),
                );
                let Some(texture) = &self.texture else {
                    return;
                };
                ui.painter().image(
                    texture.id(),
                    painted,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            });
    }
}

fn sample_region(image: &asciitect_render::Image, region: [u32; 6]) -> egui::ColorImage {
    let [left, top, width, height, output_w, output_h] = region;
    let mut rgba = Vec::with_capacity((output_w * output_h * 4) as usize);
    for y in 0..output_h {
        let source_y = top + (u64::from(y) * u64::from(height) / u64::from(output_h)) as u32;
        for x in 0..output_w {
            let source_x = left + (u64::from(x) * u64::from(width) / u64::from(output_w)) as u32;
            let offset = ((source_y * image.width + source_x) * 4) as usize;
            rgba.extend_from_slice(&image.rgba[offset..offset + 4]);
        }
    }
    egui::ColorImage::from_rgba_unmultiplied([output_w as usize, output_h as usize], &rgba)
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delayed_repaints_catch_up_without_adding_latency_to_every_frame() {
        use asciitect_core::{Cell, ColorId, Document, Font};
        let mut doc = Document::new(1, 1, Font::new(1, 1).unwrap()).unwrap();
        doc.add_frame(10);
        doc.add_frame(10);
        for frame in 0..3 {
            doc.cel_mut(0, frame).unwrap().set(
                0,
                0,
                Cell {
                    ink: None,
                    bg: Some(ColorId(frame as u32)),
                },
            );
        }
        let encoded = asciitect_io::export_gif(
            &doc,
            asciitect_io::GifOptions {
                scale: 1,
                looping: true,
            },
        )
        .unwrap();
        let mut playback = GifPlayback::new(std::sync::Arc::from(encoded.bytes)).unwrap();
        playback.advance().unwrap();
        let mut preview = GifPreview::new(playback);
        assert!(!preview.advance_at(0.0).unwrap());
        assert!(preview.advance_at(0.111).unwrap());
        assert_eq!(
            preview.playback.image(),
            &asciitect_render::render_frame(&doc, 2, 1).unwrap()
        );
        assert!((preview.deadline.unwrap() - 0.12).abs() < 0.000_001);
        assert!(preview.advance_at(0.121).unwrap());
        assert_eq!(
            preview.playback.image(),
            &asciitect_render::render_frame(&doc, 0, 1).unwrap()
        );
    }

    #[test]
    fn a_native_preview_uploads_only_the_visible_pixels_of_a_wide_gif() {
        let mut image = asciitect_render::Image {
            width: 40_000,
            height: 1,
            rgba: vec![0; 160_000],
        };
        image.rgba[120_000..120_004].copy_from_slice(&[255, 0, 0, 255]);
        let sample = sample_region(&image, [30_000, 0, 2, 1, 2, 1]);
        assert_eq!(sample.size, [2, 1]);
        assert_eq!(sample.pixels, [Color32::RED, Color32::TRANSPARENT]);
    }

    #[test]
    fn fitted_preview_samples_without_inventing_colors() {
        let image = asciitect_render::Image {
            width: 4,
            height: 1,
            rgba: vec![
                255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
            ],
        };
        let sample = sample_region(&image, [0, 0, 4, 1, 2, 1]);
        assert_eq!(sample.pixels, [Color32::RED, Color32::BLUE]);
    }
}
