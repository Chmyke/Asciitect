//! The glyph sheet: every glyph of the document font; a click puts it on the brush.

use asciitect_core::{ColorId, Font, Glyph, GlyphId, Grid, Ink, Palette, Rgb};
use asciitect_render::render_grid;
use eframe::egui::{
    self, Color32, CursorIcon, Rect, Sense, StrokeKind, TextureHandle, TextureId, TextureOptions,
    Ui, WidgetInfo, WidgetType, pos2, vec2,
};

use crate::editor::Editor;
use crate::theme;

/// Glyphs per row in the texture that holds them all.
const ATLAS_COLUMNS: u32 = 16;

/// Side of a glyph button, in points.
const TILE: f32 = 30.0;

/// Name of the button that clears the brush glyph.
pub const NO_GLYPH: &str = "No glyph";

/// The name of a glyph button: its character when it has one, else its id.
pub fn glyph_name(glyph: &Glyph) -> String {
    format!("Glyph {}", glyph_label(glyph))
}

/// The short text standing for a glyph: its character, else `#` and its id.
fn glyph_label(glyph: &Glyph) -> String {
    match glyph.ch() {
        Some(ch) => ch.to_string(),
        None => format!("#{}", glyph.id().0),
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
    /// Redraws the texture when the document font changed. `None` when the font is too
    /// large for one texture.
    fn sync(&mut self, ctx: &egui::Context, font: &Font) -> Option<&TextureHandle> {
        if self.font.as_ref() != Some(font) {
            self.font = Some(font.clone());
            let max_side = u32::try_from(ctx.input(|i| i.max_texture_side)).unwrap_or(u32::MAX);
            self.texture = atlas(font, max_side).map(|image| {
                let size = [image.width as usize, image.height as usize];
                let image = egui::ColorImage::from_rgba_unmultiplied(size, &image.rgba);
                ctx.load_texture("glyphs", image, TextureOptions::NEAREST)
            });
        }
        self.texture.as_ref()
    }
}

/// `None` when the atlas would exceed `max_side` pixels in either direction.
fn atlas(font: &Font, max_side: u32) -> Option<asciitect_render::Image> {
    let count = font.glyphs().len() as u32;
    let rows = count.div_ceil(ATLAS_COLUMNS).max(1);
    let too_wide = u64::from(ATLAS_COLUMNS) * u64::from(font.cell_w()) > u64::from(max_side);
    let too_high = u64::from(rows) * u64::from(font.cell_h()) > u64::from(max_side);
    if too_wide || too_high {
        return None;
    }
    let mut grid = Grid::new(ATLAS_COLUMNS, rows);
    for (index, glyph) in font.glyphs().iter().enumerate() {
        let (x, y) = (index as u32 % ATLAS_COLUMNS, index as u32 / ATLAS_COLUMNS);
        let ink = Some(Ink {
            glyph: glyph.id(),
            fg: ColorId(0),
        });
        grid.set(x as i32, y as i32, asciitect_core::Cell { ink, bg: None });
    }
    // Pure white, so that tinting the image gives the exact color asked for.
    let palette = Palette::from_colors(vec![Rgb::new(255, 255, 255)]);
    render_grid(&grid, font, &palette, 1)
}

/// Paints one glyph of `font` centered in `rect`, as large as whole screen pixels allow,
/// tinted with `tint`. Paints nothing when the font has no such glyph or no atlas.
pub fn paint_glyph(
    ui: &Ui,
    sheet: &mut GlyphSheet,
    font: &Font,
    id: GlyphId,
    rect: Rect,
    tint: Color32,
) {
    let Some(index) = font.glyphs().iter().position(|glyph| glyph.id() == id) else {
        return;
    };
    let Some(texture) = sheet.sync(ui.ctx(), font).map(|texture| texture.id()) else {
        return;
    };
    paint_atlas_glyph(ui, texture, font, index, rect, tint);
}

/// Paints the glyph at `index` of the atlas `texture` centered in `rect`.
fn paint_atlas_glyph(
    ui: &Ui,
    texture: TextureId,
    font: &Font,
    index: usize,
    rect: Rect,
    tint: Color32,
) {
    let (cell_w, cell_h) = (font.cell_w() as f32, font.cell_h() as f32);
    let ppp = ui.ctx().pixels_per_point();
    // Whole screen pixels per glyph pixel when the glyph is small, shrunk to fit otherwise.
    let fit = (rect.width().min(rect.height()) * ppp) / cell_w.max(cell_h);
    let scale = if fit >= 1.0 { fit.floor() } else { fit };
    let rows = (font.glyphs().len() as u32).div_ceil(ATLAS_COLUMNS).max(1);
    let (column, row) = (index as u32 % ATLAS_COLUMNS, index as u32 / ATLAS_COLUMNS);
    let uv = Rect::from_min_size(
        pos2(
            column as f32 / ATLAS_COLUMNS as f32,
            row as f32 / rows as f32,
        ),
        vec2(1.0 / ATLAS_COLUMNS as f32, 1.0 / rows as f32),
    );
    let size = vec2(cell_w * scale, cell_h * scale) / ppp;
    ui.painter().image(
        texture,
        Rect::from_center_size(rect.center(), size),
        uv,
        tint,
    );
}

/// The sheet. A click on a glyph puts it on the brush; "No glyph" paints backgrounds only.
pub fn show(ui: &mut Ui, editor: &mut Editor, sheet: &mut GlyphSheet) {
    let font = &editor.session.doc().font;
    let (cell_w, cell_h) = (font.cell_w() as f32, font.cell_h() as f32);
    let count = font.glyphs().len();
    ui.weak(format!("Glyphs · {count} · {cell_w}×{cell_h}"));
    let glyphs: Vec<(asciitect_core::GlyphId, String, String)> = font
        .glyphs()
        .iter()
        .map(|glyph| (glyph.id(), glyph_name(glyph), glyph_label(glyph)))
        .collect();
    let texture = sheet.sync(ui.ctx(), font).map(|texture| texture.id());
    let current = editor.session.brush.glyph;
    // `Some(None)` is a click on "No glyph".
    let mut chosen = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
            let (rect, response) = tile(ui, NO_GLYPH, current.is_none());
            ui.painter().line_segment(
                [rect.shrink(7.0).left_bottom(), rect.shrink(7.0).right_top()],
                (1.5, theme::DIM),
            );
            if response
                .on_hover_text("No glyph: paint backgrounds only")
                .clicked()
            {
                chosen = Some(None);
            }
            for (index, (id, name, label)) in glyphs.iter().enumerate() {
                let (rect, response) = tile(ui, name, current == Some(*id));
                if let Some(texture) = texture {
                    paint_atlas_glyph(ui, texture, font, index, rect.shrink(3.0), theme::TEXT);
                } else {
                    // No texture (font too large): the tile shows the glyph as text.
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        label,
                        egui::FontId::monospace(11.0),
                        theme::TEXT,
                    );
                }
                if response.on_hover_text(name.as_str()).clicked() {
                    chosen = Some(Some(*id));
                }
            }
        });
    });
    if let Some(glyph) = chosen {
        editor.session.brush.glyph = glyph;
    }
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
        let image = atlas(&font, 2048).unwrap();
        let rows = (font.glyphs().len() as u32).div_ceil(ATLAS_COLUMNS);
        assert_eq!((image.width, image.height), (16 * 8, rows * 8));
    }

    #[test]
    fn a_font_too_large_for_one_texture_gets_no_atlas() {
        let mut font = Font::new(64, 64).unwrap();
        for _ in 0..600 {
            font.push(None, vec![false; 64 * 64]).unwrap();
        }
        // 600 glyphs make 38 rows of 64 pixels: 2432 high.
        assert_eq!(atlas(&font, 2048), None);
        assert!(atlas(&font, 4096).is_some());
        assert!(atlas(&default_font(), 2048).is_some());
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
