//! ROLE: Play the decoded export at its encoded delays and display exact pixels.

use asciitect_io::GifPlayback;
use asciitect_text::{DialogText, Phrase};

use crate::icons::{self, Icon};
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
            let (icon, name, what) = if self.paused || self.ended {
                (Icon::Play, DialogText::Play, DialogText::WhatPlayPreview)
            } else {
                (Icon::Pause, DialogText::Pause, DialogText::WhatPausePreview)
            };
            let name = name.show();
            let tip = crate::shortcuts::tip(&name, &what.show(), None);
            if icons::button(ui, icon, &name, &tip, false, true).clicked() {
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
            let name = DialogText::Restart.show();
            let tip = crate::shortcuts::tip(&name, &DialogText::WhatRestart.show(), None);
            if icons::button(ui, Icon::FirstFrame, &name, &tip, false, true).clicked() {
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
        // The preview keeps the place of the largest image, fitted or at its own size: showing
        // it otherwise moves nothing under it.
        crate::widgets::fixed_region(ui, bounds, |ui| {
            egui::ScrollArea::both()
                .max_width(bounds.x)
                .max_height(bounds.y)
                .show_viewport(ui, |ui, viewport| {
                    let (rect, response) = ui
                        .allocate_exact_size((native * factor).max(vec2(1.0, 1.0)), Sense::hover());
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Image,
                            true,
                            DialogText::GifPreview.show(),
                        )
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
                                "gif-preview", // text-ok: the name of a texture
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
        doc.add_frame(20);
        doc.add_frame(20);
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
        assert!(preview.advance_at(0.121).unwrap());
        assert_eq!(
            preview.playback.image(),
            &asciitect_render::render_frame(&doc, 2, 1).unwrap()
        );
        assert!((preview.deadline.unwrap() - 0.14).abs() < 0.000_001);
        assert!(preview.advance_at(0.141).unwrap());
        assert_eq!(
            preview.playback.image(),
            &asciitect_render::render_frame(&doc, 0, 1).unwrap()
        );
    }

    /// Three frames of one pixel, red, green then blue, each shown for 100 ms.
    fn three_colors() -> asciitect_core::Document {
        use asciitect_core::{Cell, ColorId, Document, Font, Palette, Rgb};
        let mut doc = Document::new(1, 1, Font::new(1, 1).unwrap()).unwrap();
        doc.palette = Palette::from_colors(vec![
            Rgb::new(255, 0, 0),
            Rgb::new(0, 255, 0),
            Rgb::new(0, 0, 255),
        ]);
        doc.add_frame(100);
        doc.add_frame(100);
        for frame in 0..3 {
            let cell = Cell {
                ink: None,
                bg: Some(ColorId(frame as u32)),
            };
            doc.cel_mut(0, frame).unwrap().set(0, 0, cell);
        }
        doc
    }

    /// The preview of `doc` in a page of its own, on its first frame as the dialog shows it.
    fn preview_page(
        doc: &asciitect_core::Document,
        looping: bool,
    ) -> egui_kittest::Harness<'static, GifPreview> {
        let options = asciitect_io::GifOptions { scale: 1, looping };
        let encoded = asciitect_io::export_gif(doc, options).unwrap();
        let mut playback = GifPlayback::new(std::sync::Arc::from(encoded.bytes)).unwrap();
        playback.advance().unwrap();
        let mut page = egui_kittest::Harness::builder()
            .with_size(vec2(400.0, 300.0))
            .with_step_dt(1.0 / 60.0)
            .build_ui_state(
                |ui, preview: &mut GifPreview| preview.show(ui).unwrap(),
                GifPreview::new(playback),
            );
        page.step();
        page
    }

    fn shows(
        page: &egui_kittest::Harness<'static, GifPreview>,
        doc: &asciitect_core::Document,
        frame: usize,
    ) -> bool {
        page.state().playback.image() == &asciitect_render::render_frame(doc, frame, 1).unwrap()
    }

    // The preview shows each frame for 6 steps of the page (100 ms at 60 frames a second).

    #[test]
    fn a_gif_that_does_not_loop_stops_on_its_last_frame_and_play_starts_it_over() {
        use egui_kittest::kittest::Queryable;
        let doc = three_colors();
        let mut page = preview_page(&doc, false);
        // Half a second: past the three frames.
        page.run_steps(30);
        assert!(shows(&page, &doc, 2));
        page.get_by_label("Play").click();
        page.step();
        assert!(shows(&page, &doc, 0), "back to the first frame");
        page.step();
        page.get_by_label("Pause");
        page.run_steps(9);
        assert!(shows(&page, &doc, 1), "and playing again");
    }

    #[test]
    fn pause_holds_the_frame_and_play_goes_on_where_it_stopped() {
        use egui_kittest::kittest::Queryable;
        let doc = three_colors();
        let mut page = preview_page(&doc, true);
        page.get_by_label("Pause").click();
        page.step();
        let held = (0..3).find(|&frame| shows(&page, &doc, frame)).unwrap();
        // Two seconds: playing, it would have gone round the animation many times.
        page.run_steps(120);
        assert!(shows(&page, &doc, held), "held on its frame");
        page.get_by_label("Play").click();
        page.step();
        let mut steps = 0;
        while shows(&page, &doc, held) {
            assert!(steps < 60, "it does not play again");
            page.step();
            steps += 1;
        }
        assert!(
            shows(&page, &doc, (held + 1) % 3),
            "the next frame, none skipped to catch up with the pause"
        );
        assert!(steps <= 6, "no more than the frame's time: {steps} steps");
    }

    #[test]
    fn restart_goes_back_to_the_first_frame() {
        use egui_kittest::kittest::Queryable;
        let doc = three_colors();
        let mut page = preview_page(&doc, true);
        page.run_steps(5);
        assert!(shows(&page, &doc, 1));
        page.get_by_label("Restart").click();
        page.step();
        assert!(shows(&page, &doc, 0));
        page.step();
        page.get_by_label("Pause");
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
