//! Pixel-exact preview, independent of the canvas zoom and editing overlays.
use crate::editor::Editor;
use eframe::egui::{self, TextureHandle, TextureOptions, Ui};

#[derive(Default)]
pub struct Preview {
    key: Option<(u64, usize)>,
    texture: Option<TextureHandle>,
}
impl Preview {
    pub fn show(&mut self, ui: &mut Ui, editor: &Editor) {
        let session = &editor.session;
        let key = (session.revision(), session.frame());
        if self.key != Some(key) || session.needs_redraw() {
            self.key = Some(key);
            let max = ui.input(|i| i.max_texture_side) as u32;
            self.texture = crate::frame::frame_size(session.doc(), max)
                .and_then(|_| {
                    asciitect_render::render_frame(session.doc(), session.frame(), 1).ok()
                })
                .map(|image| {
                    ui.ctx().load_texture(
                        "animation-preview",
                        egui::ColorImage::from_rgba_unmultiplied(
                            [image.width as usize, image.height as usize],
                            &image.rgba,
                        ),
                        TextureOptions::NEAREST,
                    )
                });
        }
        ui.strong("Preview");
        ui.weak("1:1 pixels · scroll to inspect");
        if let Some(texture) = &self.texture {
            egui::ScrollArea::both()
                .id_salt("animation-preview-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let size = texture.size_vec2() / ui.ctx().pixels_per_point();
                    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Other,
                            true,
                            "Animation preview",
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
            ui.label(crate::canvas::TOO_LARGE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::Rgb;

    #[test]
    fn preview_refreshes_during_palette_adjustment_and_after_cancellation() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(2, 2).unwrap();
        editor.session.pointer_down(0, 0);
        editor.session.pointer_up(0, 0);
        let mut preview = Preview::default();
        let draw = |p: &mut Preview, e: &Editor| {
            ctx.run_ui(egui::RawInput::default(), |ui| p.show(ui, e))
                .drop_without_applying_deltas();
        };
        draw(&mut preview, &editor);
        editor.session.take_dirty();
        let original = preview.texture.as_ref().unwrap().id();
        let revision = editor.session.revision();
        editor.session.begin_palette_edit(editor.session.brush.fg);
        editor.session.preview_palette_edit(Rgb::new(255, 0, 0));
        assert_eq!(editor.session.revision(), revision);
        draw(&mut preview, &editor);
        let red = preview.texture.as_ref().unwrap().id();
        assert_ne!(original, red, "live color must upload a new preview");
        editor.session.take_dirty();
        editor.session.cancel_palette_edit();
        draw(&mut preview, &editor);
        assert_ne!(
            red,
            preview.texture.as_ref().unwrap().id(),
            "cancel restores original colors"
        );
    }
}
