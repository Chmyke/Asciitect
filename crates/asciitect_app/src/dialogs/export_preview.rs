//! ROLE: Cache a bounded PNG preview with transparent pixels over a checkerboard.
//! OWNER: One export dialog; the full document is never retained by the preview.

use asciitect_core::Document;
use asciitect_render::{Image, render_thumbnail};
use asciitect_text::{DialogText, Phrase};
use eframe::egui::{self, Color32, Rect, Sense, TextureHandle, TextureOptions, Ui, pos2, vec2};

const BOUNDS: (u32, u32) = (320, 200);

pub struct ExportPreview {
    pixels: Option<Image>,
    texture: Option<TextureHandle>,
}

impl ExportPreview {
    pub(super) fn new(doc: &Document, frame: usize) -> Self {
        Self {
            pixels: render_thumbnail(doc, frame, BOUNDS).ok(),
            texture: None,
        }
    }

    pub(super) fn show(&mut self, ui: &mut Ui, scale: u32) {
        if let Some(image) = self.pixels.take() {
            self.texture = Some(ui.ctx().load_texture(
                "png-preview", // text-ok: the name of a texture
                egui::ColorImage::from_rgba_unmultiplied(
                    [image.width as usize, image.height as usize],
                    &image.rgba,
                ),
                TextureOptions::NEAREST,
            ));
        }
        let Some(texture) = &self.texture else {
            ui.label(DialogText::PreviewUnavailable.show());
            return;
        };
        let native = texture.size_vec2();
        let zoom = (scale as f32)
            .min(BOUNDS.0 as f32 / native.x)
            .min(BOUNDS.1 as f32 / native.y);
        // The preview keeps the place of the largest image, whatever the scale: the image
        // grows inside it, from its top left, and moves nothing.
        let (place, response) =
            ui.allocate_exact_size(vec2(BOUNDS.0 as f32, BOUNDS.1 as f32), Sense::hover());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Image, true, DialogText::PngPreview.show())
        });
        let rect = Rect::from_min_size(place.min, (native * zoom).floor());
        crate::canvas_overlay::checkerboard(ui.painter(), rect);
        ui.painter().image(
            texture.id(),
            rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        ui.allocate_space(vec2(0.0, 4.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialogs::Dialog;
    use asciitect_core::{Cell, ColorId, Font, Palette, Rgb};

    #[test]
    fn the_dialog_previews_the_requested_frame() {
        let mut doc = Document::new(1, 1, Font::new(1, 1).unwrap()).unwrap();
        doc.palette = Palette::from_colors(vec![Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)]);
        doc.add_frame(100);
        for (frame, color) in [(0, 0), (1, 1)] {
            doc.cel_mut(0, frame).unwrap().set(
                0,
                0,
                Cell {
                    ink: None,
                    bg: Some(ColorId(color)),
                },
            );
        }
        let Dialog::Export { preview, .. } = Dialog::export_frame(&doc, 1) else {
            panic!("export dialog missing");
        };
        assert_eq!(preview.pixels.unwrap().rgba, vec![0, 0, 255, 255]);
        let Dialog::Export { preview, .. } = Dialog::export(&doc) else {
            panic!("export dialog missing");
        };
        assert_eq!(preview.pixels.unwrap().rgba, vec![255, 0, 0, 255]);
    }

    #[test]
    fn the_preview_of_an_export_holds_every_layer_whatever_is_in_solo() {
        let mut doc = Document::new(2, 1, Font::new(1, 1).unwrap()).unwrap();
        doc.add_layer("Top");
        for (layer, x, color) in [(0, 0, 0), (1, 1, 1)] {
            doc.cel_mut(layer, 0).unwrap().set(
                x,
                0,
                Cell {
                    ink: None,
                    bg: Some(ColorId(color)),
                },
            );
        }
        let mut session = asciitect_core::Session::new(doc);
        session.toggle_solo(0);
        let Dialog::Export { preview, .. } = Dialog::export(session.doc()) else {
            panic!("export dialog missing");
        };
        let rgba = preview.pixels.unwrap().rgba;
        assert!(
            rgba[3] != 0 && rgba[7] != 0,
            "both cells are painted: {rgba:?}"
        );
    }
}
