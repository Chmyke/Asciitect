//! ROLE: The glyph sheet of the workshop: every glyph of the drawing's font, which a click
//! turns from allowed to banned, to favourite, and back to allowed; with the Density method, a
//! click puts a glyph in the Density ramp or takes it out instead (`Recipe::ramp`).
//! INVARIANTS: The sheet lists the glyphs in the order of the font whatever the method, so a
//! tile never moves. In Density the bans and favourites are left as they are, and outside it
//! the ramp is: each is edited on its own sheet of the same tiles.

use asciitect_convert::{GlyphChoices, Recipe};
use asciitect_core::{Font, Glyph, GlyphId};
use asciitect_text::WorkshopText;
use eframe::egui::{
    self, CursorIcon, Popup, PopupCloseBehavior, Rect, Response, Sense, StrokeKind, Ui, WidgetInfo,
    WidgetType, vec2,
};

use crate::glyphs::{self, GlyphSheet as Atlas, glyph_name};
use crate::theme;

/// Side of a glyph tile, in points.
const TILE: f32 = 28.0;
/// Space between two tiles, in points.
const GAP: f32 = 2.0;
/// Tiles in a row of the sheet.
const COLUMNS: usize = 12;
/// The most rows the sheet shows at once; it scrolls beyond.
const ROWS: usize = 12;

/// The state of a glyph on the sheet, as its tile names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Allowed,
    Banned,
    Favourite,
    InRamp,
    OutOfRamp,
}

impl State {
    fn name(self) -> WorkshopText {
        match self {
            Self::Allowed => WorkshopText::GlyphAllowed,
            Self::Banned => WorkshopText::GlyphBanned,
            Self::Favourite => WorkshopText::GlyphFavourite,
            Self::InRamp => WorkshopText::GlyphInRamp,
            Self::OutOfRamp => WorkshopText::GlyphOutOfRamp,
        }
    }
}

/// The state of glyph `id` under `choices`.
fn choice(choices: &GlyphChoices, id: GlyphId) -> State {
    if choices.is_banned(id) {
        State::Banned
    } else if choices.is_favourite(id) {
        State::Favourite
    } else {
        State::Allowed
    }
}

/// Whether glyph `id` is in `ramp`, a sorted set (`ramp_set`); `None` holds every glyph.
fn in_ramp(ramp: Option<&[GlyphId]>, id: GlyphId) -> bool {
    ramp.is_none_or(|ramp| ramp.binary_search(&id).is_ok())
}

/// The glyphs of `ramp` sorted, each once: what `in_ramp` searches.
fn ramp_set(ramp: Option<&[GlyphId]>) -> Option<Vec<GlyphId>> {
    ramp.map(|ramp| {
        let mut set = ramp.to_vec();
        set.sort_unstable();
        set.dedup();
        set
    })
}

/// What the line of the GLYPHS section says: the bans and favourites of `choices`, or with
/// Density how many glyphs of `font` the ramp holds, `ramp` being its sorted set (`ramp_set`).
fn summary(font: &Font, choices: &GlyphChoices, ramp: Option<&[GlyphId]>, density: bool) -> String {
    let glyphs = font.glyphs();
    if density {
        let count = glyphs
            .iter()
            .filter(|glyph| in_ramp(ramp, glyph.id()))
            .count();
        return WorkshopText::GlyphsInRamp { count }.to_string();
    }
    let (mut allowed, mut banned, mut favourite) = (0usize, 0usize, 0usize);
    for glyph in glyphs {
        match choice(choices, glyph.id()) {
            State::Banned => banned += 1,
            State::Favourite => favourite += 1,
            _ => allowed += 1,
        }
    }
    WorkshopText::GlyphsSummary {
        allowed,
        banned,
        favourite,
    }
    .to_string()
}

/// The ramp as a sorted set and the line of the GLYPHS section, made again only when what they
/// are made of changes.
///
/// WHY: a font may hold 65 536 glyphs, and a ramp as many: counting them every frame, each
/// looked for in the ramp, would be billions of comparisons a frame.
#[derive(Default)]
struct Counted {
    /// The ramp, the glyph choices and the method (Density or not) they were made of.
    of: Option<(Option<Vec<GlyphId>>, GlyphChoices, bool)>,
    /// The sorted set of the ramp; `None` for every glyph.
    ramp: Option<Vec<GlyphId>>,
    summary: String,
    /// How many times they were made.
    #[cfg(test)]
    made: usize,
}

impl Counted {
    /// Makes them again for `recipe` and `density` over `font`, unless they are of them already.
    fn follow(&mut self, font: &Font, recipe: &Recipe, density: bool) {
        let fresh = self.of.as_ref().is_some_and(|(ramp, glyphs, of_density)| {
            *of_density == density && *ramp == recipe.ramp && *glyphs == recipe.glyphs
        });
        if fresh {
            return;
        }
        self.ramp = ramp_set(recipe.ramp.as_deref());
        self.summary = summary(font, &recipe.glyphs, self.ramp.as_deref(), density);
        self.of = Some((recipe.ramp.clone(), recipe.glyphs.clone(), density));
        #[cfg(test)]
        {
            self.made += 1;
        }
    }
}

/// The sheet, shown under the button that opens it, and the pictures of its glyphs.
#[derive(Default)]
pub struct Sheet {
    open: bool,
    atlas: Atlas,
    counted: Counted,
}

impl Sheet {
    /// Opens the sheet when it is closed, and closes it when it is open.
    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// What the line of the GLYPHS section says of `recipe` over `font`: the bans and
    /// favourites, or with Density how many glyphs the ramp holds.
    pub fn summary(&mut self, font: &Font, recipe: &Recipe, density: bool) -> &str {
        self.counted.follow(font, recipe, density);
        &self.counted.summary
    }

    /// The sheet under `anchor`, while it is open: a click edits `recipe`. Returns whether it did.
    pub fn show(
        &mut self,
        anchor: &Response,
        font: &Font,
        recipe: &mut Recipe,
        density: bool,
    ) -> bool {
        let mut changed = false;
        let atlas = &mut self.atlas;
        self.counted.follow(font, recipe, density);
        let ramp = self.counted.ramp.as_deref();
        Popup::from_response(anchor)
            .open_bool(&mut self.open)
            .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
            .show(|ui| {
                changed = tiles(ui, atlas, font, recipe, ramp, density);
            });
        changed
    }
}

/// The tiles of every glyph of `font`, `ramp` being the sorted set of the ramp of `recipe`.
/// Returns whether a click edited `recipe`.
fn tiles(
    ui: &mut Ui,
    atlas: &mut Atlas,
    font: &Font,
    recipe: &mut Recipe,
    ramp: Option<&[GlyphId]>,
    density: bool,
) -> bool {
    let glyphs = font.glyphs();
    let mut clicked = None;
    ui.spacing_mut().item_spacing = vec2(GAP, GAP);
    let rows = glyphs.len().div_ceil(COLUMNS);
    egui::ScrollArea::vertical()
        .max_height(ROWS as f32 * (TILE + GAP))
        .show_rows(ui, TILE, rows, |ui, shown| {
            for row in shown {
                ui.horizontal(|ui| {
                    for glyph in &glyphs[row * COLUMNS..((row + 1) * COLUMNS).min(glyphs.len())] {
                        let state = if density {
                            if in_ramp(ramp, glyph.id()) {
                                State::InRamp
                            } else {
                                State::OutOfRamp
                            }
                        } else {
                            choice(&recipe.glyphs, glyph.id())
                        };
                        if tile(ui, atlas, font, glyph, state).clicked() {
                            clicked = Some(glyph.id());
                        }
                    }
                });
            }
        });
    let Some(id) = clicked else {
        return false;
    };
    if density {
        toggle_ramp(recipe, font, id);
    } else {
        // Allowed, then banned, then favourite, then allowed again.
        match choice(&recipe.glyphs, id) {
            State::Allowed => recipe.glyphs.ban(id),
            State::Banned => recipe.glyphs.favour(id),
            _ => recipe.glyphs.allow(id),
        }
    }
    true
}

/// Puts glyph `id` in the ramp of `recipe`, or takes it out; a ramp of every glyph is made
/// first when the recipe has none of its own.
fn toggle_ramp(recipe: &mut Recipe, font: &Font, id: GlyphId) {
    let ramp = recipe
        .ramp
        .get_or_insert_with(|| font.glyphs().iter().map(Glyph::id).collect());
    if let Some(at) = ramp.iter().position(|&glyph| glyph == id) {
        ramp.remove(at);
    } else {
        ramp.push(id);
    }
}

/// One tile: the glyph, dimmed when it is out of use, outlined in blue when it is a favourite,
/// crossed in red when it is banned.
fn tile(ui: &mut Ui, atlas: &mut Atlas, font: &Font, glyph: &Glyph, state: State) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(TILE, TILE), Sense::click());
    let name = format!("{} · {}", glyph_name(glyph), state.name());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &name));
    if ui.is_rect_visible(rect) {
        let fill = if response.hovered() {
            theme::CARD2
        } else {
            theme::CARD
        };
        ui.painter().rect_filled(rect, 3.0, fill);
        let tint = match state {
            State::Banned | State::OutOfRamp => theme::DIM.linear_multiply(0.5),
            _ => theme::TEXT,
        };
        glyphs::paint_glyph(ui, atlas, font, glyph.id(), rect.shrink(3.0), tint);
        mark(ui, rect, state);
    }
    response
        .on_hover_text(name)
        .on_hover_cursor(CursorIcon::PointingHand)
}

/// The mark of a banned glyph (a red cross) and of a favourite (a blue outline).
fn mark(ui: &Ui, rect: Rect, state: State) {
    let painter = ui.painter();
    match state {
        State::Banned => {
            let inner = rect.shrink(4.0);
            let stroke = (1.5, theme::RED);
            painter.line_segment([inner.left_top(), inner.right_bottom()], stroke);
            painter.line_segment([inner.right_top(), inner.left_bottom()], stroke);
        }
        State::Favourite => {
            painter.rect_stroke(rect, 3.0, (1.5, theme::BLUE), StrokeKind::Inside);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn font() -> Font {
        let mut font = Font::new(1, 1).unwrap();
        for ch in ['a', 'b', 'c'] {
            font.push(Some(ch), vec![true]).unwrap();
        }
        font
    }

    /// The line of a sheet that never showed, for `recipe`.
    fn line(font: &Font, recipe: &Recipe, density: bool) -> String {
        Sheet::default().summary(font, recipe, density).to_owned()
    }

    #[test]
    fn the_summary_counts_the_choices_or_the_ramp() {
        let font = font();
        let ids: Vec<GlyphId> = font.glyphs().iter().map(Glyph::id).collect();
        let mut recipe = Recipe::default();
        assert_eq!(
            line(&font, &recipe, false),
            "3 allowed · 0 banned · 0 favourite"
        );
        recipe.glyphs.ban(ids[0]);
        recipe.glyphs.favour(ids[1]);
        assert_eq!(
            line(&font, &recipe, false),
            "1 allowed · 1 banned · 1 favourite"
        );
        assert_eq!(line(&font, &recipe, true), "3 glyphs in the ramp");
        toggle_ramp(&mut recipe, &font, ids[2]);
        assert_eq!(recipe.ramp.as_deref(), Some(&ids[..2]));
        assert_eq!(line(&font, &recipe, true), "2 glyphs in the ramp");
        toggle_ramp(&mut recipe, &font, ids[2]);
        assert_eq!(line(&font, &recipe, true), "3 glyphs in the ramp");
    }

    #[test]
    fn the_ramp_of_a_large_font_is_counted_once_until_it_changes() {
        let mut font = Font::new(1, 1).unwrap();
        for _ in 0..6000 {
            font.push(None, vec![true]).unwrap();
        }
        let ids: Vec<GlyphId> = font.glyphs().iter().map(Glyph::id).collect();
        let mut recipe = Recipe::default();
        // Every glyph but one, the last first, one of them twice: each counted once.
        toggle_ramp(&mut recipe, &font, ids[17]);
        let ramp = recipe.ramp.as_mut().unwrap();
        ramp.reverse();
        ramp.push(ids[3]);
        let mut sheet = Sheet::default();
        let started = std::time::Instant::now();
        for _ in 0..100 {
            assert_eq!(
                sheet.summary(&font, &recipe, true),
                "5999 glyphs in the ramp"
            );
        }
        assert_eq!(sheet.counted.made, 1, "a hundred frames, one count");
        assert!(
            started.elapsed() < std::time::Duration::from_secs(1),
            "{:?} for a hundred frames",
            started.elapsed()
        );
        toggle_ramp(&mut recipe, &font, ids[17]);
        assert_eq!(
            sheet.summary(&font, &recipe, true),
            "6000 glyphs in the ramp"
        );
        assert_eq!(sheet.counted.made, 2, "counted again once the ramp changed");
        recipe.glyphs.ban(ids[0]);
        assert_eq!(
            sheet.summary(&font, &recipe, false),
            "5999 allowed · 1 banned · 0 favourite"
        );
        assert!(in_ramp(sheet.counted.ramp.as_deref(), ids[5999]));
    }
}
