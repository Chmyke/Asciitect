//! ROLE: The shade column of the workshop: the shade a click on the drawing picked, the glyphs
//! and the nearby colours that replace it everywhere, Ban and Favourite for its glyph, and the
//! list of the replacement rules, each with the cells it changed and a cross that undoes it.
//! INVARIANTS: Every zone has a fixed size that depends on the width of the column alone: a
//! tile, a swatch or a button is there, greyed, before a shade is picked, so that picking a
//! shade, adding or removing a rule never moves a button. A text that may be long wraps in a
//! zone as high as its longest form needs; nothing is cut. A rule names its colours by their
//! place: a place the colours shown do not have is drawn greyed, and the rule counts 0 cells.

use std::collections::BTreeMap;

use asciitect_convert::{Candidate, Colours, GlyphChoices, Ranked, Rule, Shade};
use asciitect_core::{Font, GlyphId, Rgb};
use asciitect_text::{Phrase, WorkshopText};
use eframe::egui::{
    self, Align, Color32, CursorIcon, Label, Layout, Rect, Response, RichText, Sense, StrokeKind,
    Ui, UiBuilder, Vec2, WidgetInfo, WidgetType, vec2,
};

use crate::glyphs::{self, GlyphSheet as Atlas};
use crate::icons::{self, Icon};
use crate::{shortcuts, theme};

/// The glyph tiles: the glyph of the shade, then those that may replace it.
pub const TILES: usize = 8;
/// Tiles in a row.
const TILE_COLUMNS: usize = 4;
/// Height of a glyph tile, in points.
const TILE_HEIGHT: f32 = 40.0;
/// The colours of a row of swatches: the colour of the shade, then the nearest.
const SWATCHES: usize = 8;
/// Height of a swatch, in points.
const SWATCH_HEIGHT: f32 = 22.0;
/// Side of the picture of the shade, in points.
const SHADE_SIDE: f32 = 40.0;
/// Height of a row of the rule list, in points.
const RULE_ROW: f32 = 28.0;
/// The rows the rule list shows at once; it scrolls beyond.
const RULE_ROWS: usize = 4;
/// Side of the picture of a shade in a rule, in points.
const RULE_TILE: f32 = 22.0;
/// Space between two tiles or swatches, in points.
const GAP: f32 = 4.0;

/// The longest text of the shade zone, which gives it its height.
fn shade_template() -> String {
    WorkshopText::ShadeOn {
        glyph: "#65535".to_owned(),
        // text-ok: a colour, only as long as the longest
        background: "ffffff".to_owned(),
    }
    .to_string()
}

/// The longest text of the ink zone, which gives it its height.
fn ink_template() -> String {
    WorkshopText::ShadeInk {
        // text-ok: a colour, only as long as the longest
        ink: "ffffff".to_owned(),
        cells: u32::MAX as usize,
    }
    .to_string()
}

/// The shade picked by a click on the drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Picked {
    pub shade: Shade,
    /// The cells drawn with the shade.
    pub cells: usize,
}

/// What a click in the column asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Replace a shade everywhere: a rule at the end of the list.
    Replace(Rule),
    /// Remove the rule at this place of the list.
    Remove(usize),
    /// Ban the glyph, or allow it again when it is banned.
    Ban(GlyphId),
    /// Favour the glyph, or allow it again when it is a favourite.
    Favour(GlyphId),
}

/// What the column shows.
pub struct Seen<'a> {
    pub font: &'a Font,
    pub picked: Option<Picked>,
    /// What draws the cells of the shade, best first (`shade_candidates`).
    pub candidates: &'a [Candidate],
    /// The permitted glyphs that look most like the shade's, nearest first
    /// (`asciitect_convert::nearest_shapes`): they fill the tiles the candidates leave.
    pub similar: &'a [GlyphId],
    /// The colours the shades name places in; `None` before a result.
    pub colours: Option<&'a Colours>,
    pub rules: &'a [Rule],
    /// The cells each rule changed, in the order of the rules.
    pub rule_cells: &'a [u32],
    pub glyphs: &'a GlyphChoices,
}

/// The shade column, and the pictures of its glyphs.
#[derive(Default)]
pub struct ShadePanel {
    atlas: Atlas,
}

impl ShadePanel {
    /// The column, from the top: the shade, its glyphs, its colours, the rules. Returns what a
    /// click asked for.
    pub fn show(&mut self, ui: &mut Ui, seen: &Seen) -> Option<Action> {
        let mut action = None;
        heading(ui, &WorkshopText::SelectedShade);
        self.selected(ui, seen);
        heading(ui, &WorkshopText::GlyphBestMatches);
        action = action.or(self.glyph_tiles(ui, seen));
        action = action.or(choice_buttons(ui, seen));
        heading(ui, &WorkshopText::ForegroundNearby);
        action = action.or(swatches(ui, seen, Side::Ink));
        heading(ui, &WorkshopText::BackgroundNearby);
        action = action.or(swatches(ui, seen, Side::Background));
        heading(ui, &WorkshopText::Replacements);
        action = action.or(self.rule_list(ui, seen));
        let note = WorkshopText::RulesNote.to_string();
        text_zone(ui, &note, &note);
        action
    }

    /// The picture of the shade, what it is drawn with and how many cells carry it.
    fn selected(&mut self, ui: &mut Ui, seen: &Seen) {
        let (first, second) = seen.picked.map_or_else(Default::default, |picked| {
            let shade = picked.shade;
            let text = shade
                .glyph
                .map_or_else(|| " ".to_owned(), |id| glyph_text(seen.font, id));
            (
                WorkshopText::ShadeOn {
                    glyph: text,
                    background: hex(seen.colours, shade.bg),
                }
                .to_string(),
                WorkshopText::ShadeInk {
                    ink: hex(seen.colours, shade.fg),
                    cells: picked.cells,
                }
                .to_string(),
            )
        });
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(SHADE_SIDE), Sense::hover());
            let shade = seen.picked.map(|picked| picked.shade);
            self.paint_shade(ui, seen, shade, rect);
            ui.vertical(|ui| {
                text_zone(ui, &first, &shade_template());
                text_zone(ui, &second, &ink_template());
            });
        });
    }

    /// Two rows of tiles: the glyph of the shade, then the glyphs that replace it.
    fn glyph_tiles(&mut self, ui: &mut Ui, seen: &Seen) -> Option<Action> {
        let shade = seen.picked.map(|picked| picked.shade);
        let tiles = shade.map_or_else(Vec::new, |shade| {
            let offered: Vec<GlyphId> = seen
                .candidates
                .iter()
                .filter_map(|candidate| candidate.glyph)
                .chain(seen.similar.iter().copied())
                .collect();
            tile_glyphs(&offered, shade.glyph, seen.glyphs)
        });
        // The ink a glyph takes on a flat, which has none, when the ranking gave it none: the
        // colour nearest the background, so that the glyph shows.
        let other_ink = shade
            .zip(seen.colours)
            .and_then(|(shade, colours)| colours.nearest_to(shade.bg, 2).get(1).copied());
        let width = (ui.available_width() - GAP * (TILE_COLUMNS - 1) as f32) / TILE_COLUMNS as f32;
        let mut action = None;
        for row in 0..TILES / TILE_COLUMNS {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for column in 0..TILE_COLUMNS {
                    let glyph = tiles.get(row * TILE_COLUMNS + column).copied();
                    let current = glyph.is_some() && glyph == shade.and_then(|shade| shade.glyph);
                    let replaced = shade.zip(glyph).map(|(shade, glyph)| Shade {
                        glyph: Some(glyph),
                        // A flat has no ink of its own: the glyph takes the ink it ranked with.
                        fg: if shade.glyph.is_some() {
                            shade.fg
                        } else {
                            ink_of(seen.candidates, glyph)
                                .or(other_ink)
                                .unwrap_or(shade.fg)
                        },
                        bg: shade.bg,
                    });
                    let name = glyph.map_or_else(
                        || WorkshopText::Empty.to_string(),
                        |id| {
                            WorkshopText::GlyphTile {
                                glyph: glyph_text(seen.font, id),
                                current,
                            }
                            .to_string()
                        },
                    );
                    let response = self.tile(ui, seen, vec2(width, TILE_HEIGHT), replaced, &name);
                    if current {
                        ui.painter().rect_stroke(
                            response.rect,
                            3.0,
                            (1.5, theme::BLUE),
                            StrokeKind::Inside,
                        );
                    }
                    if response.clicked()
                        && !current
                        && let (Some(shade), Some(to)) = (shade, replaced)
                    {
                        action = Some(Action::Replace(Rule { from: shade, to }));
                    }
                }
            });
        }
        action
    }

    /// A tile of `size` showing `shade`, named `name`; greyed without a shade.
    fn tile(
        &mut self,
        ui: &mut Ui,
        seen: &Seen,
        size: Vec2,
        shade: Option<Shade>,
        name: &str,
    ) -> Response {
        let enabled = shade.is_some() && ui.is_enabled();
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, response) = ui.allocate_exact_size(size, sense);
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
        self.paint_shade(ui, seen, shade, rect);
        if response.hovered() && enabled {
            ui.painter()
                .rect_stroke(rect, 3.0, (1.0, theme::TEXT), StrokeKind::Inside);
        }
        if enabled {
            response
                .on_hover_text(name)
                .on_hover_cursor(CursorIcon::PointingHand)
        } else {
            response
        }
    }

    /// Paints `shade` over `rect`: its background, and its glyph in its ink; a greyed card
    /// without a shade or for a colour the colours shown do not have.
    fn paint_shade(&mut self, ui: &Ui, seen: &Seen, shade: Option<Shade>, rect: Rect) {
        let painter = ui.painter();
        let Some(shade) = shade else {
            painter.rect_filled(rect, 3.0, theme::CARD);
            return;
        };
        let (Some(bg), Some(fg)) = (rgb(seen.colours, shade.bg), rgb(seen.colours, shade.fg))
        else {
            painter.rect_filled(rect, 3.0, theme::CARD2);
            painter.rect_stroke(rect, 3.0, (1.0, theme::LINE), StrokeKind::Inside);
            return;
        };
        painter.rect_filled(rect, 3.0, color(bg));
        if let Some(glyph) = shade.glyph {
            glyphs::paint_glyph(
                ui,
                &mut self.atlas,
                seen.font,
                glyph,
                rect.shrink(3.0),
                color(fg),
            );
        }
    }

    /// The rules, in their order, in a zone of a fixed height that scrolls beyond `RULE_ROWS`.
    fn rule_list(&mut self, ui: &mut Ui, seen: &Seen) -> Option<Action> {
        let width = ui.available_width();
        let height = RULE_ROWS as f32 * RULE_ROW;
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let mut action = None;
        ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
            egui::ScrollArea::vertical()
                .id_salt("workshop-rules")
                .auto_shrink(false)
                .show(ui, |ui| {
                    for (place, rule) in seen.rules.iter().enumerate() {
                        let cells = seen.rule_cells.get(place).copied().unwrap_or(0);
                        if self.rule_row(ui, seen, place, rule, cells) {
                            action = Some(Action::Remove(place));
                        }
                    }
                });
        });
        action
    }

    /// One rule: its two shades, the cells it changed and its cross. Returns whether the cross
    /// was clicked.
    fn rule_row(
        &mut self,
        ui: &mut Ui,
        seen: &Seen,
        place: usize,
        rule: &Rule,
        cells: u32,
    ) -> bool {
        let width = ui.available_width();
        let (row, _) = ui.allocate_exact_size(vec2(width, RULE_ROW), Sense::hover());
        let tile = |left: f32| {
            Rect::from_min_size(
                egui::pos2(left, row.center().y - RULE_TILE / 2.0),
                Vec2::splat(RULE_TILE),
            )
        };
        let from = tile(row.left() + 2.0);
        let to = tile(from.right() + 20.0);
        self.paint_shade(ui, seen, Some(rule.from), from);
        self.paint_shade(ui, seen, Some(rule.to), to);
        ui.painter().arrow(
            egui::pos2(from.right() + 5.0, row.center().y),
            vec2(10.0, 0.0),
            (1.0, theme::DIM),
        );
        let cross = Rect::from_center_size(
            egui::pos2(row.right() - 12.0, row.center().y),
            Vec2::splat(20.0),
        );
        let count = Rect::from_min_max(
            egui::pos2(to.right() + 8.0, row.top()),
            egui::pos2(cross.left() - 4.0, row.bottom()),
        );
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(count)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| ui.add(Label::new(WorkshopText::RuleCells { cells }.to_string()).wrap()),
        );
        let label = WorkshopText::RemoveRule { place: place + 1 }.to_string();
        let response = ui.interact(cross, ui.id().with(("rule", place)), Sense::click()); // text-ok: id salt
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), &label));
        let stroke_color = if response.hovered() {
            theme::TEXT
        } else {
            theme::DIM
        };
        let inner = cross.shrink(6.0);
        let painter = ui.painter();
        painter.line_segment(
            [inner.left_top(), inner.right_bottom()],
            (1.5, stroke_color),
        );
        painter.line_segment(
            [inner.right_top(), inner.left_bottom()],
            (1.5, stroke_color),
        );
        response.on_hover_text(label).clicked() && ui.is_enabled()
    }
}

/// Which colour of the shade a row of swatches replaces.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Ink,
    Background,
}

/// A row of swatches: the colour of the shade, then the nearest colours; a click replaces that
/// colour of the shade everywhere. The ink of a flat (no glyph) has nothing to replace: greyed.
fn swatches(ui: &mut Ui, seen: &Seen, side: Side) -> Option<Action> {
    let shade = seen.picked.map(|picked| picked.shade);
    let of = shade.filter(|shade| side == Side::Background || shade.glyph.is_some());
    let places = match (of, seen.colours) {
        (Some(shade), Some(colours)) => {
            let place = if side == Side::Ink {
                shade.fg
            } else {
                shade.bg
            };
            colours.nearest_to(place, SWATCHES)
        }
        _ => Vec::new(),
    };
    let width = (ui.available_width() - GAP * (SWATCHES - 1) as f32) / SWATCHES as f32;
    let mut action = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        for at in 0..SWATCHES {
            let place = places.get(at).copied();
            let colour = place.and_then(|place| rgb(seen.colours, place));
            let enabled = colour.is_some() && ui.is_enabled();
            let sense = if enabled {
                Sense::click()
            } else {
                Sense::hover()
            };
            let (rect, response) = ui.allocate_exact_size(vec2(width, SWATCH_HEIGHT), sense);
            let name = colour.map_or_else(
                || WorkshopText::Empty.to_string(),
                |colour| {
                    WorkshopText::Swatch {
                        background: side == Side::Background,
                        hex: colour.to_hex(),
                        current: at == 0,
                    }
                    .to_string()
                },
            );
            response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, &name));
            let painter = ui.painter();
            match colour {
                Some(colour) => {
                    painter.rect_filled(rect, 3.0, self::color(colour));
                    let line = if at == 0 {
                        Some((1.5, theme::BLUE))
                    } else if response.hovered() {
                        Some((1.0, theme::TEXT))
                    } else {
                        None
                    };
                    if let Some(line) = line {
                        painter.rect_stroke(rect, 3.0, line, StrokeKind::Inside);
                    }
                }
                None => {
                    painter.rect_filled(rect, 3.0, theme::CARD);
                }
            }
            if enabled
                && response.on_hover_text(&name).clicked()
                && at > 0
                && let (Some(shade), Some(place)) = (of, place)
            {
                let to = match side {
                    Side::Ink => Shade { fg: place, ..shade },
                    Side::Background if shade.glyph.is_none() => Shade::flat(place),
                    Side::Background => Shade { bg: place, ..shade },
                };
                action = Some(Action::Replace(Rule { from: shade, to }));
            }
        }
    });
    action
}

/// Ban glyph and Favourite glyph, for the glyph of the shade; greyed without one.
fn choice_buttons(ui: &mut Ui, seen: &Seen) -> Option<Action> {
    let glyph = seen.picked.and_then(|picked| picked.shade.glyph);
    let banned = glyph.is_some_and(|id| seen.glyphs.is_banned(id));
    let favourite = glyph.is_some_and(|id| seen.glyphs.is_favourite(id));
    let mut action = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        let tip = |name: WorkshopText, what: WorkshopText| {
            shortcuts::tip(&name.show(), &what.show(), None)
        };
        let ban = icons::button(
            ui,
            Icon::Ban,
            &WorkshopText::BanGlyph.show(),
            &tip(WorkshopText::BanGlyph, WorkshopText::WhatBan),
            banned,
            glyph.is_some(),
        );
        let favour = icons::button(
            ui,
            Icon::Favourite,
            &WorkshopText::FavouriteGlyph.show(),
            &tip(WorkshopText::FavouriteGlyph, WorkshopText::WhatFavourite),
            favourite,
            glyph.is_some(),
        );
        if let Some(id) = glyph {
            if ban.clicked() {
                action = Some(Action::Ban(id));
            }
            if favour.clicked() {
                action = Some(Action::Favour(id));
            }
        }
    });
    action
}

/// The glyphs that draw the cells of a shade, best first, from the candidates of each of
/// `cells` in `ranked`: a glyph kept by more of the cells comes first, then one that costs less
/// on average, then the lower glyph. Each glyph once, with the ink of its best candidate in the
/// first cell that has it; the flat is left out (a tile is a glyph).
///
/// WHY: the shade is replaced in every cell that carries it, so what may replace it is read
/// from all of them, not from the one cell clicked: one cell of a smooth area keeps few glyphs
/// (the glyphs whose best colours are one colour become the same flat).
pub fn shade_candidates(ranked: &Ranked, cells: &[(u32, u32)]) -> Vec<Candidate> {
    // Per glyph: the cells that keep it, their costs added, and its first candidate.
    let mut seen: BTreeMap<GlyphId, (u32, f64, Candidate)> = BTreeMap::new();
    for &(x, y) in cells {
        let mut counted: Vec<GlyphId> = Vec::new();
        for candidate in ranked.candidates(x, y) {
            let Some(glyph) = candidate.glyph else {
                continue;
            };
            // The best pair of a glyph comes first in a cell: the others are left out.
            if counted.contains(&glyph) {
                continue;
            }
            counted.push(glyph);
            let entry = seen.entry(glyph).or_insert((0, 0.0, *candidate));
            entry.0 += 1;
            entry.1 += f64::from(candidate.cost);
        }
    }
    let mut ranked: Vec<(u32, f64, Candidate)> = seen.into_values().collect();
    ranked.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then((a.1 / f64::from(a.0)).total_cmp(&(b.1 / f64::from(b.0))))
            .then(a.2.glyph.cmp(&b.2.glyph))
    });
    ranked
        .into_iter()
        .map(|(_, _, candidate)| candidate)
        .collect()
}

/// The glyphs of the tiles: `current` first when the shade has a glyph, then the other glyphs
/// `offered` (the ranking's, then the nearest shapes), each once and none banned, the
/// favourites first, else in the order offered; at most `TILES` in all.
pub fn tile_glyphs(
    offered: &[GlyphId],
    current: Option<GlyphId>,
    choices: &GlyphChoices,
) -> Vec<GlyphId> {
    let mut tiles: Vec<GlyphId> = current.into_iter().collect();
    let others = || {
        offered
            .iter()
            .copied()
            .filter(|&glyph| !choices.is_banned(glyph))
    };
    let favourites = others().filter(|&glyph| choices.is_favourite(glyph));
    let rest = others().filter(|&glyph| !choices.is_favourite(glyph));
    for glyph in favourites.chain(rest) {
        if tiles.len() == TILES {
            break;
        }
        if !tiles.contains(&glyph) {
            tiles.push(glyph);
        }
    }
    tiles
}

/// The ink `glyph` ranked with first among `candidates`.
fn ink_of(candidates: &[Candidate], glyph: GlyphId) -> Option<u16> {
    candidates
        .iter()
        .find(|candidate| candidate.glyph == Some(glyph))
        .map(|candidate| candidate.fg)
}

/// The heading of a zone: small, dimmed, one line.
fn heading(ui: &mut Ui, name: &WorkshopText) {
    ui.separator();
    ui.label(RichText::new(name.to_string()).small().color(theme::DIM));
}

/// `text`, wrapped, in a zone as high as `template` needs at the width of `ui`: the zone keeps
/// its height whatever `text` is, when `template` is its longest form.
pub fn text_zone(ui: &mut Ui, text: &str, template: &str) {
    let width = ui.available_width();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let height = ui.ctx().fonts_mut(|fonts| {
        fonts
            .layout(template.to_owned(), font, Color32::PLACEHOLDER, width)
            .size()
            .y
    });
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    if !text.is_empty() {
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
            |ui| ui.add(Label::new(text).wrap()),
        );
    }
}

/// The text standing for glyph `id` of `font`: its character, else `#` and its id.
fn glyph_text(font: &Font, id: GlyphId) -> String {
    match font.get(id).and_then(|glyph| glyph.ch()) {
        Some(ch) => ch.to_string(),
        None => format!("#{}", id.0),
    }
}

/// The colour at `place` of `colours`, if it has one.
fn rgb(colours: Option<&Colours>, place: u16) -> Option<Rgb> {
    colours?.rgb().get(usize::from(place)).copied()
}

/// The colour at `place` as `rrggbb`; `??????` for a place the colours do not have.
fn hex(colours: Option<&Colours>, place: u16) -> String {
    rgb(colours, place).map_or_else(|| "??????".to_owned(), Rgb::to_hex)
}

fn color(rgb: Rgb) -> Color32 {
    Color32::from_rgb(rgb.r, rgb.g, rgb.b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tiles_put_the_current_glyph_then_the_favourites_then_the_rest_in_order() {
        // The ranking's glyphs (1 twice), then the nearest shapes (3 again, 5).
        let offered = [1, 2, 1, 3, 4, 3, 5].map(GlyphId);
        let mut choices = GlyphChoices::default();
        assert_eq!(
            tile_glyphs(&offered, Some(GlyphId(9)), &choices),
            [9, 1, 2, 3, 4, 5].map(GlyphId)
        );
        choices.favour(GlyphId(5));
        choices.ban(GlyphId(2));
        assert_eq!(
            tile_glyphs(&offered, Some(GlyphId(1)), &choices),
            [1, 5, 3, 4].map(GlyphId),
            "the shade's own glyph once, a favourite first, a ban never"
        );
        let many: Vec<GlyphId> = (0..20).map(GlyphId).collect();
        assert_eq!(
            tile_glyphs(&many, None, &GlyphChoices::default()).len(),
            TILES
        );
    }
}
