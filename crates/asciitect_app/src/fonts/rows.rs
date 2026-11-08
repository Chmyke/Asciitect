//! A row of the font list: the font's name written with the font itself, and what it holds.

use asciitect_core::Font;
use asciitect_text::{FontsText, Phrase, ShortcutText};
use eframe::egui::{
    self, Align2, CursorIcon, FontId, Rect, StrokeKind, TextStyle, Ui, Vec2, WidgetInfo,
    WidgetType, emath::GuiRounding, pos2, vec2,
};

use crate::glyphs::{self, GlyphSheet};

/// The height, in points, a font's name is written at: each pixel of the font is drawn with the
/// largest whole number of screen pixels that keeps its cells within it, so that the pixels stay
/// square and sharp. A cell taller than this is written with one screen pixel per font pixel.
pub(super) const NAME_HEIGHT: u32 = 20;
/// Between the edge of a row and what it holds, in points.
pub(super) const ROW_PADDING: f32 = 4.0;

/// What ends a name cut to the width of its row.
const ELLIPSIS: &str = "…"; // text-ok: a sign, spelled alike in every language

/// The size, in points, of one letter of a font's name on a screen of `pixels_per_point`. It is
/// counted in screen pixels, as `glyphs::drawn_size` draws, so the letter fills its box and the
/// step to the next one is its width: at 125 % or 150 % the letters still touch.
pub(super) fn name_cell(font: &Font, pixels_per_point: f32) -> Vec2 {
    cell_at(font, name_scale(font, pixels_per_point), pixels_per_point)
}

/// The screen pixels per pixel of the font a name is written with when it has room.
fn name_scale(font: &Font, pixels_per_point: f32) -> f32 {
    (NAME_HEIGHT as f32 * pixels_per_point / font.cell_h() as f32)
        .floor()
        .max(1.0)
}

/// The size, in points, of a letter of `font` drawn with `scale` screen pixels per pixel.
fn cell_at(font: &Font, scale: f32, pixels_per_point: f32) -> Vec2 {
    vec2(font.cell_w() as f32, font.cell_h() as f32) * scale / pixels_per_point
}

/// The size of a letter that writes `count` letters within `room` points: that of `name_cell`, or
/// fewer whole screen pixels per pixel of the font when the name is too wide, down to one. Below
/// that, the name is cut.
fn fitted_cell(font: &Font, pixels_per_point: f32, count: usize, room: f32) -> Vec2 {
    let one = cell_at(font, 1.0, pixels_per_point);
    let fits = (room / (count.max(1) as f32 * one.x)).floor();
    let scale = name_scale(font, pixels_per_point).min(fits).max(1.0);
    cell_at(font, scale, pixels_per_point)
}

/// The box of each letter of `name`, each of `cell`, left to right from `left`, centered on
/// `center_y`. The first box starts on a whole screen pixel and the others follow by whole pixels.
pub(super) fn name_boxes(
    cell: Vec2,
    name: &str,
    left: f32,
    center_y: f32,
    pixels_per_point: f32,
) -> Vec<Rect> {
    let start = pos2(left, center_y - cell.y / 2.0).round_to_pixels(pixels_per_point);
    (0..name.chars().count())
        .map(|index| {
            let origin = pos2(start.x + cell.x * index as f32, start.y);
            Rect::from_min_size(origin, cell)
        })
        .collect()
}

/// The width `text` takes in `font`, in the interface's letters.
fn text_width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::WHITE)
        .size()
        .x
}

/// How many letters of `count`, each `step` wide, fit in `room` whole, and whether they all do:
/// when they do not, room is kept for an ellipsis of `ellipsis` points after the last.
fn letters_that_fit(count: usize, step: f32, room: f32, ellipsis: f32) -> (usize, bool) {
    if count as f32 * step <= room {
        return (count, false);
    }
    (((room - ellipsis) / step).floor().max(0.0) as usize, true)
}

/// `name` in the interface's letters, cut after its last whole letter that leaves room for an
/// ellipsis within `room`, and whether it was cut.
fn cut_text(ui: &Ui, name: &str, font: &FontId, room: f32) -> (String, bool) {
    if text_width(ui, name, font) <= room {
        return (name.to_owned(), false);
    }
    let ellipsis = text_width(ui, ELLIPSIS, font);
    let mut kept = String::new();
    for ch in name.chars() {
        kept.push(ch);
        if text_width(ui, &kept, font) + ellipsis > room {
            kept.pop();
            break;
        }
    }
    kept.push_str(ELLIPSIS);
    (kept, true)
}

/// The height of the row of `font`, its padding included: what its name needs, at least
/// `NAME_HEIGHT`. A field that renames the font takes the same height.
pub(super) fn row_height(ui: &Ui, font: Option<&Font>) -> f32 {
    let pixels_per_point = ui.ctx().pixels_per_point();
    let name_height = font.map_or(NAME_HEIGHT as f32, |font| {
        name_cell(font, pixels_per_point).y.max(NAME_HEIGHT as f32)
    });
    name_height + 2.0 * ROW_PADDING
}

/// A row of the list: the name on the left, written with the font's own glyphs when there is a
/// `sheet` to draw them and in the interface's letters otherwise, what the font holds in small
/// grey on the right, framed in blue when it is the one shown. A name too wide for the row is cut
/// after its last whole letter with an ellipsis, and given whole in a tooltip.
///
/// `font: None` is a font that could not be read: its name in grey, in the interface's letters,
/// and nothing on the right (the caller gives the reason in a tooltip). `busy` is a font being
/// read or converted: a spinner and "Converting…" in place of what it holds.
pub(super) fn library_row(
    ui: &mut Ui,
    name: &str,
    font: Option<&Font>,
    sheet: Option<&mut GlyphSheet>,
    selected: bool,
    busy: bool,
) -> egui::Response {
    let pixels_per_point = ui.ctx().pixels_per_point();
    let height = row_height(ui, font);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), egui::Sense::click());
    // What the right of the row says: the work going on, or what the font holds.
    let aside = if busy {
        Some(FontsText::Converting.to_string())
    } else {
        font.map(|font| {
            FontsText::LibraryRowSummary {
                width: font.cell_w(),
                height: font.cell_h(),
                glyphs: font.glyphs().len(),
            }
            .to_string()
        })
    };
    // The name and what follows it are drawn, not written: this is what a screen reader and a
    // test read.
    response.widget_info(|| {
        let mut info = WidgetInfo::selected(WidgetType::SelectableLabel, true, selected, name);
        info.current_text_value = aside.clone();
        info
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter_at(rect);
        let visuals = ui.visuals();
        let radius = visuals.widgets.inactive.corner_radius;
        if selected {
            painter.rect(
                rect,
                radius,
                visuals.selection.bg_fill,
                visuals.selection.stroke,
                StrokeKind::Inside,
            );
        } else if response.hovered() || response.has_focus() {
            painter.rect_filled(rect, radius, visuals.widgets.hovered.weak_bg_fill);
        }
        // The keyboard focus has an outline of its own: on the row shown, the highlight alone
        // would not change when Tab reaches it.
        if response.has_focus() {
            painter.rect_stroke(
                rect.shrink(1.0),
                radius,
                egui::Stroke::new(1.0, crate::theme::TEXT),
                StrokeKind::Inside,
            );
        }
        let small = TextStyle::Small.resolve(ui.style());
        let body = TextStyle::Body.resolve(ui.style());
        let right = rect.right() - 2.0 * ROW_PADDING;
        let mut name_right = right;
        if busy {
            let text = aside.clone().unwrap_or_default();
            let galley = painter.layout_no_wrap(text, small, crate::theme::DIM);
            let text_left = right - galley.size().x;
            painter.galley(
                pos2(text_left, rect.center().y - galley.size().y / 2.0),
                galley,
                crate::theme::DIM,
            );
            let side = small_spinner_side(ui);
            let spinner = Rect::from_center_size(
                pos2(text_left - ROW_PADDING - side / 2.0, rect.center().y),
                Vec2::splat(side),
            );
            egui::Spinner::new().size(side).paint_at(ui, spinner);
            name_right = spinner.left() - 2.0 * ROW_PADDING;
        } else if let Some(summary) = &aside {
            let at = painter.text(
                pos2(right, rect.center().y),
                Align2::RIGHT_CENTER,
                summary,
                small,
                crate::theme::DIM,
            );
            name_right = at.left() - 2.0 * ROW_PADDING;
        }
        let left = rect.left() + 2.0 * ROW_PADDING;
        let room = (name_right - left).max(0.0);
        match (font, sheet) {
            (Some(font), Some(sheet)) => {
                let cell = fitted_cell(font, pixels_per_point, name.chars().count(), room);
                let boxes = name_boxes(cell, name, left, rect.center().y, pixels_per_point);
                let step = cell.x;
                let ellipsis = text_width(ui, ELLIPSIS, &body);
                // The tooltip names the font whole: a name cut here is read there.
                let (shown, cut) = letters_that_fit(boxes.len(), step, room, ellipsis);
                for (ch, at) in name.chars().zip(&boxes).take(shown) {
                    if let Some(id) = font.by_char(ch) {
                        glyphs::paint_glyph(ui, sheet, font, id, *at, crate::theme::TEXT);
                    }
                }
                if cut {
                    let after = left + step * shown as f32;
                    painter.text(
                        pos2(after, rect.center().y),
                        Align2::LEFT_CENTER,
                        ELLIPSIS,
                        body,
                        crate::theme::TEXT,
                    );
                }
            }
            (font, _) => {
                let (text, _) = cut_text(ui, name, &body, room);
                let color = if font.is_some() {
                    crate::theme::TEXT
                } else {
                    crate::theme::DIM
                };
                painter.text(
                    pos2(left, rect.center().y),
                    Align2::LEFT_CENTER,
                    text,
                    body,
                    color,
                );
            }
        }
    }
    // The arrows go through the list, as a click does.
    let keys = ShortcutText::KeyPair {
        first: crate::shortcuts::key_name(egui::Key::ArrowUp),
        second: crate::shortcuts::key_name(egui::Key::ArrowDown),
    }
    .to_string();
    let what = FontsText::WhatTryFont.show();
    response
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(crate::shortcuts::tip(name, &what, Some(&keys)))
}

/// The side of the spinner of a busy row: the height of its small text.
fn small_spinner_side(ui: &Ui) -> f32 {
    ui.text_style_height(&TextStyle::Small)
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_io::builtin_fonts;

    /// The display scales of Windows (100 %, 125 %, 150 %, 175 %, 200 %, 300 %).
    const SCALES: [f32; 6] = [1.0, 1.25, 1.5, 1.75, 2.0, 3.0];

    #[test]
    fn every_built_in_font_can_write_its_own_name() {
        for entry in builtin_fonts() {
            let missing: Vec<char> = entry
                .name
                .chars()
                .filter(|&ch| entry.font.by_char(ch).is_none())
                .collect();
            assert!(missing.is_empty(), "{} lacks {missing:?}", entry.name);
        }
    }

    #[test]
    fn the_boxes_of_a_name_touch_and_are_the_size_the_glyphs_are_drawn_at_any_display_scale() {
        for entry in builtin_fonts() {
            let font = &entry.font;
            for ppp in SCALES {
                let boxes = name_boxes(name_cell(font, ppp), entry.name, 10.3, 40.7, ppp);
                let context = format!("{} at {ppp}", entry.name);
                assert_eq!(boxes.len(), entry.name.chars().count(), "{context}");
                let on_a_pixel = |points: f32| (points * ppp - (points * ppp).round()).abs() < 1e-3;
                assert!(
                    on_a_pixel(boxes[0].min.x) && on_a_pixel(boxes[0].min.y),
                    "{context}"
                );
                for pair in boxes.windows(2) {
                    assert!(
                        (pair[1].min.x - pair[0].max.x).abs() < 1e-3,
                        "{context}: {pair:?}"
                    );
                    assert_eq!(pair[0].min.y, pair[1].min.y, "{context}");
                }
                for at in &boxes {
                    // The size `paint_glyph` gives a glyph in this box is the box: no gap, no overlap.
                    let drawn = glyphs::drawn_size(font, at.size(), ppp);
                    assert!((drawn - at.size()).abs().max_elem() < 1e-3, "{context}");
                    // And it is a whole number of screen pixels per pixel of the font.
                    let scale = at.height() * ppp / font.cell_h() as f32;
                    assert!(
                        scale.round() >= 1.0 && (scale - scale.round()).abs() < 1e-3,
                        "{context}: {scale}"
                    );
                }
            }
        }
    }

    /// The meshes of glyphs a frame painted, left to right.
    fn glyph_meshes(output: &egui::FullOutput) -> Vec<Rect> {
        let mut letters: Vec<Rect> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Mesh(mesh) if mesh.texture_id != egui::TextureId::default() => {
                    Some(mesh.calc_bounds())
                }
                _ => None,
            })
            .collect();
        letters.sort_by(|a, b| a.min.x.total_cmp(&b.min.x));
        letters
    }

    /// What a row really paints, not only what it plans: the letters at 125 % and 150 %.
    #[test]
    fn a_row_paints_the_letters_of_its_name_side_by_side_on_a_scaled_screen() {
        for name in ["Unscii 8", "VGA 8×16", "Cozette", "Spleen 12×24"] {
            let entry = builtin_fonts()
                .iter()
                .find(|entry| entry.name == name)
                .unwrap();
            for ppp in [1.25, 1.5] {
                let ctx = egui::Context::default();
                let mut input = egui::RawInput::default();
                input.viewports.insert(
                    input.viewport_id,
                    egui::ViewportInfo {
                        native_pixels_per_point: Some(ppp),
                        ..Default::default()
                    },
                );
                let mut sheet = GlyphSheet::default();
                let output = ctx.run_ui(input, |ui| {
                    assert_eq!(ui.ctx().pixels_per_point(), ppp);
                    library_row(
                        ui,
                        entry.name,
                        Some(&entry.font),
                        Some(&mut sheet),
                        false,
                        false,
                    );
                });
                let letters = glyph_meshes(&output);
                output.drop_without_applying_deltas();
                let context = format!("{name} at {ppp}");
                assert_eq!(letters.len(), name.chars().count(), "{context}");
                let cell = name_cell(&entry.font, ppp);
                for letter in &letters {
                    assert!((letter.size() - cell).abs().max_elem() < 1e-3, "{context}");
                }
                for pair in letters.windows(2) {
                    assert!(
                        (pair[1].min.x - pair[0].max.x).abs() < 1e-3,
                        "{context}: {pair:?}"
                    );
                }
            }
        }
    }

    /// The keyboard reaches the rows with Tab: the one it is on must show it, the row shown on
    /// the drawing included, or Tab would seem to do nothing.
    #[test]
    fn the_row_with_the_keyboard_focus_is_outlined_even_when_it_is_the_one_shown() {
        let entry = &builtin_fonts()[0];
        let outlines = |selected: bool, focused: bool| {
            let ctx = egui::Context::default();
            let mut sheet = GlyphSheet::default();
            let mut count = 0;
            // The first frame gives the row the focus, the second paints it.
            for frame in 0..2 {
                let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let response = library_row(
                        ui,
                        entry.name,
                        Some(&entry.font),
                        Some(&mut sheet),
                        selected,
                        false,
                    );
                    if focused && frame == 0 {
                        response.request_focus();
                    }
                });
                count = output
                    .shapes
                    .iter()
                    .filter(|clipped| {
                        matches!(&clipped.shape, egui::Shape::Rect(rect)
                            if rect.stroke.color == crate::theme::TEXT)
                    })
                    .count();
                output.drop_without_applying_deltas();
            }
            count
        };
        assert_eq!(outlines(true, false), 0);
        assert_eq!(outlines(true, true), 1, "the row shown, with the focus");
        assert_eq!(outlines(false, true), 1, "another row, with the focus");
    }

    /// A font of 64 × 64 pixels, the largest cell, with an `A`.
    fn huge_font() -> Font {
        let mut font = Font::new(64, 64).unwrap();
        font.push(Some('A'), vec![true; 64 * 64]).unwrap();
        font
    }

    /// The row of `name` in `font` in a column of `width` points, hovered for a while; what the
    /// harness then holds.
    fn hovered_row(
        name: &'static str,
        font: Option<Font>,
        width: f32,
    ) -> egui_kittest::Harness<'static, GlyphSheet> {
        use egui_kittest::kittest::Queryable;
        let mut harness = egui_kittest::Harness::builder()
            .with_size(vec2(width + 40.0, 300.0))
            .build_ui_state(
                move |ui, sheet: &mut GlyphSheet| {
                    ui.set_max_width(width);
                    library_row(ui, name, font.as_ref(), Some(sheet), false, false);
                },
                GlyphSheet::default(),
            );
        harness.run();
        harness.get_by_label(name).hover();
        // A tooltip waits a moment before it shows.
        for _ in 0..60 {
            harness.step();
        }
        harness
    }

    #[test]
    fn a_long_name_is_cut_with_an_ellipsis_inside_the_row() {
        use egui_kittest::kittest::Queryable;
        // What the panel holds, in the glyph column it covers.
        let width = crate::layout::GLYPHS_WIDTH
            - 2.0 * (super::super::PANEL_MARGIN + super::super::PANEL_BORDER);
        let name: &'static str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"; // text-ok: a name
        assert_eq!(name.chars().count(), 60);
        let ctx = egui::Context::default();
        let mut sheet = GlyphSheet::default();
        let font = huge_font();
        let mut row = Rect::NOTHING;
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.set_max_width(width);
            row = library_row(ui, name, Some(&font), Some(&mut sheet), false, false).rect;
        });
        let painted = output
            .shapes
            .iter()
            .map(|clipped| clipped.shape.visual_bounding_rect())
            .filter(|bounds| bounds.is_positive())
            .fold(Rect::NOTHING, |all, bounds| all.union(bounds));
        let letters = glyph_meshes(&output).len();
        output.drop_without_applying_deltas();
        assert!(row.width() <= width + 1e-3, "{row:?}");
        assert!(
            painted.left() >= row.left() - 1e-3 && painted.right() <= row.left() + width + 1e-3,
            "painted {painted:?} out of {row:?}"
        );
        assert!(letters > 0 && letters < 60, "{letters} letters drawn");
        // The tooltip gives the whole name, what a click does and the keys of the list.
        let harness = hovered_row(name, Some(huge_font()), width);
        let tip = format!("{name}: tries this font on the drawing (↑ / ↓)");
        assert_eq!(harness.query_all_by_label(&tip).count(), 1);
    }

    #[test]
    fn a_name_too_wide_is_written_smaller_by_whole_pixels_before_it_is_cut() {
        let font = &builtin_fonts()
            .iter()
            .find(|entry| entry.name == "Font8x8")
            .unwrap()
            .font;
        for ppp in SCALES {
            let full = name_cell(font, ppp);
            assert_eq!(
                fitted_cell(font, ppp, 3, 1000.0),
                full,
                "room enough at {ppp}"
            );
            let narrower = fitted_cell(font, ppp, 13, 13.0 * full.x - 1.0);
            assert!(narrower.x < full.x, "{ppp}");
            let scale = narrower.y * ppp / font.cell_h() as f32;
            assert!(
                (scale - scale.round()).abs() < 1e-3 && scale >= 1.0,
                "{ppp}: {scale}"
            );
            let one = fitted_cell(font, ppp, 13, 1.0);
            assert!(
                (one.y * ppp - font.cell_h() as f32).abs() < 1e-3,
                "never below a pixel"
            );
        }
    }

    #[test]
    fn a_name_in_the_interface_letters_is_cut_too() {
        use egui_kittest::kittest::Queryable;
        let name: &'static str = "An unreadable font with a name far too long for its row"; // text-ok: a name
        let harness = hovered_row(name, None, 120.0);
        let tip = format!("{name}: tries this font on the drawing (↑ / ↓)");
        assert_eq!(harness.query_all_by_label(&tip).count(), 1);
    }

    #[test]
    fn a_busy_row_says_it_converts_in_place_of_what_the_font_holds() {
        let entry = &builtin_fonts()[0];
        let texts = |busy: bool| {
            let ctx = egui::Context::default();
            let mut sheet = GlyphSheet::default();
            let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                library_row(
                    ui,
                    entry.name,
                    Some(&entry.font),
                    Some(&mut sheet),
                    false,
                    busy,
                );
            });
            let mut found = Vec::new();
            for clipped in &output.shapes {
                if let egui::Shape::Text(text) = &clipped.shape {
                    found.push(text.galley.text().to_owned());
                }
            }
            output.drop_without_applying_deltas();
            found
        };
        let summary = FontsText::LibraryRowSummary {
            width: entry.font.cell_w(),
            height: entry.font.cell_h(),
            glyphs: entry.font.glyphs().len(),
        }
        .to_string();
        assert_eq!(texts(false), [summary]);
        assert_eq!(texts(true), [FontsText::Converting.to_string()]);
    }
}
