//! Pixel-exact preview, independent of the canvas zoom and editing overlays.
use crate::editor::Editor;
use crate::frame::{Display, Update, color_image, display, update_for};
use asciitect_core::{Dirty, ViewId};
use asciitect_text::{Phrase, TimelineText, ToolText};
use eframe::egui::{self, TextureHandle, TextureOptions, Ui};

/// The preview's own account of the session's changes.
const PREVIEW_VIEW: ViewId = ViewId(2);

#[derive(Default)]
pub struct Preview {
    texture: Option<TextureHandle>,
    /// How the frame was shown when the texture was last filled.
    shown: Option<Display>,
}

impl Preview {
    /// Shows the current frame at 1:1, or reduced like the canvas when it is too large. Only
    /// what changed since the last frame is drawn again; a new frame, size or palette color
    /// draws it all.
    pub fn show(&mut self, ui: &mut Ui, editor: &mut Editor) {
        let changes = editor.session.take_changes(PREVIEW_VIEW);
        let shape = editor.shown_shape();
        let session = &editor.session;
        let max = ui.input(|i| i.max_texture_side) as u32;
        let shown = display(session.doc(), shape, max);
        if self.texture.is_none() || self.shown != Some(shown) || changes == Dirty::All {
            self.shown = Some(shown);
            self.texture = update_for(
                session.doc(),
                shape,
                session.frame(),
                Dirty::All,
                shown.step,
            )
            .and_then(|update| match update {
                Update::Full(image) => Some(image),
                _ => None,
            })
            .map(|image| {
                ui.ctx().load_texture(
                    // text-ok: the name of the texture
                    "animation-preview",
                    color_image(&image),
                    TextureOptions::NEAREST,
                )
            });
        } else if let Some(texture) = &mut self.texture {
            match update_for(session.doc(), shape, session.frame(), changes, shown.step) {
                Some(Update::Patch { x, y, image }) => {
                    texture.set_partial(
                        [x as usize, y as usize],
                        color_image(&image),
                        TextureOptions::NEAREST,
                    );
                }
                Some(Update::Patches(patches)) => {
                    for patch in patches {
                        texture.set_partial(
                            [patch.x as usize, patch.y as usize],
                            color_image(&patch.image),
                            TextureOptions::NEAREST,
                        );
                    }
                }
                Some(Update::Full(image)) => {
                    texture.set(color_image(&image), TextureOptions::NEAREST);
                }
                Some(Update::Nothing) | None => {}
            }
        }
        ui.strong(TimelineText::Preview.show());
        match shown.step {
            1 => ui.weak(TimelineText::PixelsOneToOne.show()),
            step => ui.weak(TimelineText::PixelsReduced { step }.show()),
        };
        if let Some(texture) = &self.texture {
            egui::ScrollArea::both()
                .id_salt("animation-preview-scroll")
                .auto_shrink([false, false])
                // WHY: a scroll area is at least 64 points tall by default, more than the column
                // of the smallest window leaves over the open section: it would paint over it.
                .min_scrolled_height(0.0)
                .show(ui, |ui| {
                    let size = texture.size_vec2() / ui.ctx().pixels_per_point();
                    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Other,
                            true,
                            TimelineText::AnimationPreview.show(),
                        )
                    });
                    let ppp = ui.ctx().pixels_per_point();
                    let min = egui::pos2(
                        (rect.min.x * ppp).round() / ppp,
                        (rect.min.y * ppp).round() / ppp,
                    );
                    let rect = egui::Rect::from_min_size(min, size);
                    crate::canvas_overlay::checkerboard(
                        ui.painter(),
                        rect.intersect(ui.clip_rect()),
                    );
                    ui.painter().image(
                        texture.id(),
                        rect,
                        egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                });
        } else {
            ui.label(ToolText::CannotDisplay.show());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::editor::ResizePreview;
    use crate::test_fonts::tall_font;
    use asciitect_core::Rgb;

    #[test]
    fn the_preview_shows_the_cells_the_size_panel_asks_for() {
        let ctx = egui::Context::default();
        let mut editor = Editor::new(asciitect_core::Document::new(6, 4, tall_font()).unwrap());
        let mut preview = Preview::default();
        let mut draw = |editor: &mut Editor| {
            ctx.run_ui(egui::RawInput::default(), |ui| preview.show(ui, editor))
                .drop_without_applying_deltas();
            preview.texture.as_ref().unwrap().size()
        };
        assert_eq!(draw(&mut editor), [48, 64], "the drawing's own cells");
        editor.resize_preview = Some(ResizePreview {
            cols: 6,
            rows: 4,
            anchor: asciitect_core::Anchor::CENTER,
            shape: asciitect_core::CellShape::Square,
        });
        assert_eq!(draw(&mut editor), [96, 64], "the cells being previewed");
        editor.resize_preview = None;
        assert_eq!(draw(&mut editor), [48, 64], "the drawing's own cells again");
    }

    #[test]
    fn preview_refreshes_during_palette_adjustment_and_after_cancellation() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(2, 2).unwrap();
        editor.session.pointer_down(0, 0);
        editor.session.pointer_up(0, 0);
        let mut preview = Preview::default();
        let draw = |p: &mut Preview, e: &mut Editor| {
            ctx.run_ui(egui::RawInput::default(), |ui| p.show(ui, e))
                .drop_without_applying_deltas();
        };
        draw(&mut preview, &mut editor);
        editor.session.take_dirty();
        let original = preview.texture.as_ref().unwrap().id();
        let revision = editor.session.revision();
        editor.session.begin_palette_edit(editor.session.brush.fg);
        editor.session.preview_palette_edit(Rgb::new(255, 0, 0));
        assert_eq!(editor.session.revision(), revision);
        draw(&mut preview, &mut editor);
        let red = preview.texture.as_ref().unwrap().id();
        assert_ne!(original, red, "live color must upload a new preview");
        editor.session.take_dirty();
        editor.session.cancel_palette_edit();
        draw(&mut preview, &mut editor);
        assert_ne!(
            red,
            preview.texture.as_ref().unwrap().id(),
            "cancel restores original colors"
        );
    }

    #[test]
    fn the_preview_shows_every_layer_while_one_is_in_solo() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        for (layer, x) in [(0, 1), (1, 3)] {
            if layer == 1 {
                editor.session.insert_layer().unwrap();
            }
            editor.session.pointer_down(x, 1);
            editor.session.pointer_up(x, 1);
        }
        editor.session.toggle_solo(0);
        let mut preview = Preview::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            preview.show(ui, &mut editor)
        });
        let image = output
            .textures_delta
            .set
            .iter()
            .filter(|(id, _)| **id != egui::TextureId::default())
            .flat_map(|(_, sent)| sent.iter())
            .map(|sent| match &sent.image {
                egui::ImageData::Color(image) => image.clone(),
            })
            // The checkerboard is a texture too: the frame is the one of the drawing's size.
            .find(|image| image.size == [48, 32])
            .expect("the preview uploads its frame");
        output.textures_delta.clear();
        let shows = |x: usize| {
            (0..8).any(|row| {
                (0..8)
                    .any(|column| image.pixels[(8 + row) * image.size[0] + x * 8 + column].a() != 0)
            })
        };
        assert!(
            shows(1) && shows(3),
            "the layer above the solo is in the preview"
        );
    }
}
