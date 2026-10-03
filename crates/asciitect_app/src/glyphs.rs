//! The glyph sheet: every glyph of the document font; a click puts it on the brush.

use asciitect_core::{ColorId, Font, Glyph, Grid, Ink, Palette, Rgb};
use asciitect_render::render_grid;
use eframe::egui::{
    self, Color32, CursorIcon, Rect, Sense, StrokeKind, TextureHandle, TextureOptions, Ui,
    WidgetInfo, WidgetType, pos2, vec2,
};

use crate::editor::Editor;
use crate::theme;

/// Glyphs per row in the texture that holds them all.
const ATLAS_COLUMNS: u32 = 16;

/// Side of a glyph button, in points.
const TILE: f32 = 26.0;

/// Name of the button that clears the brush glyph.
pub const NO_GLYPH: &str = "No glyph";

/// The name of a glyph button: its character when it has one, else its id.
pub fn glyph_name(glyph: &Glyph) -> String {
    match glyph.ch() {
        Some(ch) => format!("Glyph {ch}"),
        None => format!("Glyph #{}", glyph.id().0),
    }
}

/// Every glyph of a font drawn once, in rows of `ATLAS_COLUMNS`, light on transparent.
#[derive(Default)]
pub struct GlyphSheet {
    texture: Option<TextureHandle>,
    /// The font the texture was drawn from.
    font: Option<Font>,
}

impl GlyphSheet {
    /// Redraws the texture when the document font changed. `None` when it is too large.
    fn sync(&mut self, ctx: &egui::Context, font: &Font) -> Option<&TextureHandle> {
        if self.font.as_ref() != Some(font) {
            self.font = Some(font.clone());
            self.texture = atlas(font).map(|image| {
                let size = [image.width as usize, image.height as usize];
                let image = egui::ColorImage::from_rgba_unmultiplied(size, &image.rgba);
                ctx.load_texture("glyphs", image, TextureOptions::NEAREST)
            });
        }
        self.texture.as_ref()
    }
}

fn atlas(font: &Font) -> Option<asciitect_render::Image> {
    let count = font.glyphs().len() as u32;
    let rows = count.div_ceil(ATLAS_COLUMNS).max(1);
    let mut grid = Grid::new(ATLAS_COLUMNS, rows);
    for (index, glyph) in font.glyphs().iter().enumerate() {
        let (x, y) = (index as u32 % ATLAS_COLUMNS, index as u32 / ATLAS_COLUMNS);
        let ink = Some(Ink {
            glyph: glyph.id(),
            fg: ColorId(0),
        });
        grid.set(x as i32, y as i32, asciitect_core::Cell { ink, bg: None });
    }
    let text = theme::TEXT;
    let palette = Palette::from_colors(vec![Rgb::new(text.r(), text.g(), text.b())]);
    render_grid(&grid, font, &palette, 1)
}

/// The sheet. A click on a glyph puts it on the brush; "No glyph" paints backgrounds only.
pub fn show(ui: &mut Ui, editor: &mut Editor, sheet: &mut GlyphSheet) {
    let font = &editor.session.doc().font;
    let (cell_w, cell_h) = (font.cell_w() as f32, font.cell_h() as f32);
    let count = font.glyphs().len();
    ui.weak(format!("Glyphs · {count} · {cell_w}×{cell_h}"));
    let glyphs: Vec<(asciitect_core::GlyphId, String)> = font
        .glyphs()
        .iter()
        .map(|glyph| (glyph.id(), glyph_name(glyph)))
        .collect();
    let texture = sheet.sync(ui.ctx(), font).map(|texture| texture.id());
    // Whole screen pixels per glyph pixel when the glyph is small, shrunk to fit otherwise.
    let fit = (TILE - 6.0) / cell_w.max(cell_h);
    let scale = if fit >= 1.0 { fit.floor() } else { fit };
    let brush = &mut editor.session.brush;
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
            let (rect, response) = tile(ui, NO_GLYPH, brush.glyph.is_none());
            ui.painter().line_segment(
                [rect.shrink(7.0).left_bottom(), rect.shrink(7.0).right_top()],
                (1.5, theme::DIM),
            );
            if response
                .on_hover_text("No glyph: paint backgrounds only")
                .clicked()
            {
                brush.glyph = None;
            }
            for (index, (id, name)) in glyphs.iter().enumerate() {
                let (rect, response) = tile(ui, name, brush.glyph == Some(*id));
                if let Some(texture) = texture {
                    let (column, row) =
                        (index as u32 % ATLAS_COLUMNS, index as u32 / ATLAS_COLUMNS);
                    let rows = (glyphs.len() as u32).div_ceil(ATLAS_COLUMNS).max(1);
                    let uv = Rect::from_min_size(
                        pos2(
                            column as f32 / ATLAS_COLUMNS as f32,
                            row as f32 / rows as f32,
                        ),
                        vec2(1.0 / ATLAS_COLUMNS as f32, 1.0 / rows as f32),
                    );
                    let size = vec2(cell_w * scale, cell_h * scale) / ui.ctx().pixels_per_point();
                    let image = Rect::from_center_size(rect.center(), size);
                    ui.painter().image(texture, image, uv, Color32::WHITE);
                }
                if response.on_hover_text(name.as_str()).clicked() {
                    brush.glyph = Some(*id);
                }
            }
        });
    });
}

/// A square button; the selected one gets the accent outline.
fn tile(ui: &mut Ui, name: &str, selected: bool) -> (Rect, egui::Response) {
    let (rect, response) = ui.allocate_exact_size(vec2(TILE, TILE), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let fill = if selected || response.hovered() {
            theme::CARD2
        } else {
            theme::CARD
        };
        painter.rect_filled(rect, 3.0, fill);
        if selected {
            painter.rect_stroke(rect, 3.0, (1.5, theme::BLUE), StrokeKind::Inside);
        }
    }
    (rect, response.on_hover_cursor(CursorIcon::PointingHand))
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_io::default_font;

    #[test]
    fn the_atlas_holds_every_glyph_in_rows_of_sixteen() {
        let font = default_font();
        let image = atlas(&font).unwrap();
        let rows = (font.glyphs().len() as u32).div_ceil(ATLAS_COLUMNS);
        assert_eq!((image.width, image.height), (16 * 8, rows * 8));
    }

    #[test]
    fn glyphs_are_named_by_their_character_or_their_id() {
        let mut font = Font::new(1, 1).unwrap();
        let letter = font.push(Some('a'), vec![true]).unwrap();
        let shape = font.push(None, vec![true]).unwrap();
        assert_eq!(glyph_name(font.get(letter).unwrap()), "Glyph a");
        assert_eq!(
            glyph_name(font.get(shape).unwrap()),
            format!("Glyph #{}", shape.0)
        );
    }
}
