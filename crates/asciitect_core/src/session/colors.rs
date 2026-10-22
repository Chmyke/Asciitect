//! The brush colors: palette entries, colors not in the palette yet, and editing an entry.

use crate::{Brush, Channel, ColorId, Dirty, Document, GlyphId, Rgb};

use super::Session;

/// One of the two colors of the brush.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Well {
    /// The color that tints the glyph.
    #[default]
    Glyph,
    /// The color of the cell's background.
    Background,
}

/// A palette entry being adjusted: the palette shows the new color, the history does not
/// know it yet.
pub(super) struct PaletteEdit {
    id: ColorId,
    original: Rgb,
}

impl Session {
    /// Copies the document without temporary palette or font previews, leaving the live edit
    /// intact.
    pub fn committed_snapshot(&self) -> Document {
        let mut snapshot = self.doc.clone();
        if let Some(edit) = &self.palette_edit {
            snapshot.palette.set(edit.id, edit.original);
        }
        if let Some(font) = self.untried_font() {
            snapshot.font = font.clone();
        }
        snapshot
    }

    /// The color the brush shows for `well`; `None` is a transparent background.
    pub fn brush_rgb(&self, well: Well) -> Option<Rgb> {
        let (free, entry) = match well {
            Well::Glyph => (self.free_fg, Some(self.brush.fg)),
            Well::Background => (self.free_bg, self.brush.bg),
        };
        free.or_else(|| entry.and_then(|id| self.doc.palette.get(id)))
    }

    /// The palette entry `well` paints with; `None` for a free color or no background.
    pub fn brush_entry(&self, well: Well) -> Option<ColorId> {
        match well {
            Well::Glyph => self.free_fg.is_none().then_some(self.brush.fg),
            Well::Background => self.brush.bg.filter(|_| self.free_bg.is_none()),
        }
    }

    /// Paints `well` with a palette entry. Returns false, changing nothing, for an unknown one.
    pub fn set_brush_color(&mut self, well: Well, id: ColorId) -> bool {
        if !self.doc.palette.contains(id) {
            return false;
        }
        match well {
            Well::Glyph => {
                self.brush.fg = id;
                self.free_fg = None;
            }
            Well::Background => {
                self.brush.bg = Some(id);
                self.free_bg = None;
            }
        }
        true
    }

    /// Paints `well` with any color. One the palette lacks joins it at the first stroke,
    /// so trying colors does not fill the palette.
    pub fn set_free_color(&mut self, well: Well, rgb: Rgb) {
        if let Some(id) = self.doc.palette.find(rgb) {
            self.set_brush_color(well, id);
            return;
        }
        match well {
            Well::Glyph => self.free_fg = Some(rgb),
            Well::Background => self.free_bg = Some(rgb),
        }
    }

    /// Makes the brush background transparent.
    pub fn clear_background(&mut self) {
        self.brush.bg = None;
        self.free_bg = None;
    }

    /// Exchanges the glyph and background colors. Without a background there is nothing
    /// to exchange.
    pub fn swap_brush_colors(&mut self) {
        if self.brush.bg.is_none() && self.free_bg.is_none() {
            return;
        }
        let (fg_id, fg_free) = (self.brush.fg, self.free_fg.take());
        let (bg_id, bg_free) = (self.brush.bg, self.free_bg.take());
        if let Some(id) = bg_id {
            self.brush.fg = id;
        }
        self.free_fg = bg_free;
        self.brush.bg = Some(fg_id);
        self.free_bg = fg_free;
    }

    /// Gives the brush its starting colors: the first white of the palette for the glyph (a free
    /// white when the palette has none, which does not join it) and no background. Like the
    /// swap, it changes the brush only: it is not an undo step.
    pub fn reset_brush_colors(&mut self) {
        let white = Rgb::new(255, 255, 255);
        match self.doc.palette.find(white) {
            Some(id) => {
                self.set_brush_color(Well::Glyph, id);
            }
            None => self.free_fg = Some(white),
        }
        self.clear_background();
    }

    /// The brush with `glyph`, once the free colors the cells at `points` take have palette
    /// entries. A free color that no cell takes stays pending: the palette cannot lose an entry,
    /// so one that ends up unused must not join it.
    pub(super) fn resolve_brush(&mut self, points: &[(i32, i32)], glyph: Option<GlyphId>) -> Brush {
        let mask = self.mask;
        let (mut on_canvas, mut fg) = (false, false);
        if let Some(grid) = self.doc.cel(self.layer, self.frame) {
            for target in points.iter().filter_map(|&(x, y)| grid.get(x, y)) {
                on_canvas = true;
                fg |= mask.takes_brush_fg(target, glyph.is_some());
            }
        }
        self.resolve_free_colors(fg, on_canvas && mask.has(Channel::Background));
        Brush {
            glyph,
            ..self.brush
        }
    }

    /// Gives the free colors a write is about to use their palette entries: `fg` the glyph
    /// color, `bg` the background. Nothing is written on a locked layer.
    pub(super) fn resolve_free_colors(&mut self, fg: bool, bg: bool) {
        if self.locked() {
            return;
        }
        if fg && let Some(rgb) = self.free_fg.take() {
            self.brush.fg = self.add_color(rgb);
        }
        if bg && let Some(rgb) = self.free_bg.take() {
            self.brush.bg = Some(self.add_color(rgb));
        }
    }

    /// Starts adjusting a palette entry. Returns false for an unknown one.
    pub fn begin_palette_edit(&mut self, id: ColorId) -> bool {
        self.finish_glyph_stroke();
        self.finish_palette_edit();
        let Some(original) = self.doc.palette.get(id) else {
            return false;
        };
        self.palette_edit = Some(PaletteEdit { id, original });
        true
    }

    /// The entry being adjusted.
    pub fn palette_edit(&self) -> Option<ColorId> {
        self.palette_edit.as_ref().map(|edit| edit.id)
    }

    /// Whether the entry being adjusted shows another color than it had: finishing the edit
    /// would record a step.
    pub(crate) fn palette_edit_changed(&self) -> bool {
        self.palette_edit
            .as_ref()
            .is_some_and(|edit| self.doc.palette.get(edit.id) != Some(edit.original))
    }

    /// Shows the entry being adjusted in another color, without recording an edit.
    pub fn preview_palette_edit(&mut self, rgb: Rgb) {
        let Some(edit) = &self.palette_edit else {
            return;
        };
        if self.doc.palette.set(edit.id, rgb) != Some(rgb) {
            self.mark(Dirty::All);
        }
    }

    /// Keeps the adjusted color as one undo step; none when the color did not change.
    pub fn finish_palette_edit(&mut self) {
        let Some(edit) = self.palette_edit.take() else {
            return;
        };
        // Back to the original first, so the recorded edit goes from it to the new color.
        if let Some(current) = self.doc.palette.set(edit.id, edit.original) {
            self.set_palette_color(edit.id, current);
        }
    }

    /// Gives the entry its original color back.
    pub fn cancel_palette_edit(&mut self) {
        if let Some(edit) = self.palette_edit.take() {
            self.doc.palette.set(edit.id, edit.original);
            self.mark(Dirty::All);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Document, Font, GlyphId, Palette, Tool};

    const RED: Rgb = Rgb::new(250, 1, 2);
    const TEAL: Rgb = Rgb::new(3, 200, 190);

    fn session() -> Session {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
        Session::new(Document::new(6, 4, font).unwrap())
    }

    fn click(session: &mut Session, x: i32, y: i32) {
        session.pointer_down(x, y);
        session.pointer_up(x, y);
    }

    fn colors(session: &Session) -> usize {
        session.doc().palette.len()
    }

    #[test]
    fn a_free_color_joins_the_palette_at_the_first_stroke() {
        let mut s = session();
        let before = colors(&s);
        s.set_free_color(Well::Glyph, RED);
        s.set_free_color(Well::Background, TEAL);
        assert_eq!(
            colors(&s),
            before,
            "trying colors does not grow the palette"
        );
        assert_eq!(s.brush_rgb(Well::Glyph), Some(RED));
        assert_eq!(s.brush_rgb(Well::Background), Some(TEAL));
        assert_eq!(s.brush_entry(Well::Glyph), None);
        click(&mut s, 1, 1);
        assert_eq!(colors(&s), before + 2);
        let cell = s.doc().cel(0, 0).unwrap().get(1, 1).unwrap();
        assert_eq!(s.doc().palette.get(cell.ink.unwrap().fg), Some(RED));
        assert_eq!(s.doc().palette.get(cell.bg.unwrap()), Some(TEAL));
        assert_eq!(s.brush_entry(Well::Glyph), Some(cell.ink.unwrap().fg));
        click(&mut s, 2, 2);
        assert_eq!(colors(&s), before + 2, "the entry is reused");
    }

    #[test]
    fn a_color_already_in_the_palette_reuses_its_entry() {
        let mut s = session();
        let before = colors(&s);
        let existing = s.doc().palette.get(ColorId(3)).unwrap();
        s.set_free_color(Well::Background, existing);
        assert_eq!(s.brush_entry(Well::Background), Some(ColorId(3)));
        click(&mut s, 0, 0);
        assert_eq!(colors(&s), before);
    }

    #[test]
    fn every_painting_tool_resolves_a_free_color_and_the_eraser_does_not() {
        for tool in [Tool::Pencil, Tool::Line, Tool::Rect, Tool::Fill] {
            let mut s = session();
            let before = colors(&s);
            s.tool = tool;
            s.set_free_color(Well::Glyph, RED);
            click(&mut s, 1, 1);
            assert_eq!(colors(&s), before + 1, "{tool:?}");
        }
        let mut s = session();
        let before = colors(&s);
        s.set_free_color(Well::Glyph, RED);
        s.tool = Tool::Text;
        click(&mut s, 1, 1);
        assert_eq!(colors(&s), before, "placing the cursor paints nothing");
        s.type_char('#');
        assert_eq!(colors(&s), before + 1);
        let mut s = session();
        let before = colors(&s);
        s.set_free_color(Well::Glyph, RED);
        s.tool = Tool::Eraser;
        click(&mut s, 1, 1);
        assert_eq!(colors(&s), before);
    }

    #[test]
    fn a_stroke_that_misses_the_canvas_takes_no_free_color_into_the_palette() {
        for tool in [Tool::Pencil, Tool::Line, Tool::Rect, Tool::Fill] {
            let mut s = session();
            let before = colors(&s);
            let (revision, state) = (s.revision(), s.state_id());
            s.tool = tool;
            s.set_free_color(Well::Glyph, RED);
            s.set_free_color(Well::Background, TEAL);
            s.pointer_down(-5, -5);
            s.pointer_drag(-6, -1);
            s.pointer_up(-3, -9);
            assert_eq!(colors(&s), before, "{tool:?}");
            assert_eq!((s.revision(), s.state_id()), (revision, state), "{tool:?}");
            assert_eq!(s.brush_rgb(Well::Glyph), Some(RED), "{tool:?}");
            // A stroke on the canvas still takes them.
            s.pointer_down(1, 1);
            s.pointer_drag(3, 1);
            s.pointer_up(3, 1);
            assert_eq!(colors(&s), before + 2, "{tool:?}");
        }
    }

    #[test]
    fn a_free_glyph_color_waits_while_no_glyph_is_painted() {
        let mut s = session();
        let before = colors(&s);
        s.brush.glyph = None;
        s.set_free_color(Well::Glyph, RED);
        s.set_free_color(Well::Background, TEAL);
        click(&mut s, 1, 1);
        assert_eq!(colors(&s), before + 1, "only the background was painted");
        assert_eq!(
            s.brush_entry(Well::Glyph),
            None,
            "the glyph color is pending"
        );
        assert_eq!(s.brush_rgb(Well::Glyph), Some(RED));
        s.brush.glyph = Some(GlyphId(35));
        click(&mut s, 2, 2);
        assert_eq!(colors(&s), before + 2, "it joins with the first glyph");
        assert!(s.brush_entry(Well::Glyph).is_some());
    }

    #[test]
    fn a_locked_layer_takes_no_free_color_into_the_palette() {
        for tool in [Tool::Pencil, Tool::Line, Tool::Rect, Tool::Fill, Tool::Text] {
            let mut s = session();
            s.doc.layer_mut(0).unwrap().locked = true;
            let before = colors(&s);
            s.tool = tool;
            s.set_free_color(Well::Glyph, RED);
            s.set_free_color(Well::Background, TEAL);
            click(&mut s, 1, 1);
            s.type_char('#');
            assert_eq!(colors(&s), before, "{tool:?}");
            assert_eq!(s.brush_entry(Well::Glyph), None, "{tool:?}");
            assert_eq!(s.brush_entry(Well::Background), None, "{tool:?}");
            assert_eq!(s.brush_rgb(Well::Glyph), Some(RED), "{tool:?}");
        }
    }

    #[test]
    fn typing_resolves_both_free_colors() {
        let mut s = session();
        let before = colors(&s);
        s.tool = Tool::Text;
        s.set_free_color(Well::Glyph, RED);
        s.set_free_color(Well::Background, TEAL);
        click(&mut s, 1, 1);
        s.type_char('#');
        assert_eq!(colors(&s), before + 2);
        let cell = s.doc().cel(0, 0).unwrap().get(1, 1).unwrap();
        assert_eq!(s.doc().palette.get(cell.ink.unwrap().fg), Some(RED));
        assert_eq!(s.doc().palette.get(cell.bg.unwrap()), Some(TEAL));
    }

    #[test]
    fn choosing_an_entry_replaces_a_free_color() {
        let mut s = session();
        s.set_free_color(Well::Glyph, RED);
        assert!(s.set_brush_color(Well::Glyph, ColorId(4)));
        assert_eq!(s.brush_entry(Well::Glyph), Some(ColorId(4)));
        assert!(!s.set_brush_color(Well::Glyph, ColorId(9999)));
        assert_eq!(s.brush_entry(Well::Glyph), Some(ColorId(4)));
        assert!(s.set_brush_color(Well::Background, ColorId(2)));
        assert_eq!(s.brush.bg, Some(ColorId(2)));
        s.set_free_color(Well::Background, TEAL);
        s.clear_background();
        assert_eq!(s.brush_rgb(Well::Background), None);
        assert_eq!(s.brush.bg, None);
    }

    #[test]
    fn swap_exchanges_entries_and_free_colors() {
        let mut s = session();
        let glyph = s.brush_rgb(Well::Glyph);
        s.swap_brush_colors();
        assert_eq!(
            s.brush_rgb(Well::Glyph),
            glyph,
            "no background: nothing to swap"
        );
        assert_eq!(s.brush_rgb(Well::Background), None);
        s.set_brush_color(Well::Glyph, ColorId(4));
        s.set_brush_color(Well::Background, ColorId(2));
        s.swap_brush_colors();
        assert_eq!(s.brush_entry(Well::Glyph), Some(ColorId(2)));
        assert_eq!(s.brush_entry(Well::Background), Some(ColorId(4)));
        s.set_free_color(Well::Glyph, RED);
        s.swap_brush_colors();
        assert_eq!(s.brush_rgb(Well::Background), Some(RED));
        assert_eq!(s.brush_entry(Well::Glyph), Some(ColorId(4)));
        s.set_free_color(Well::Glyph, TEAL);
        s.swap_brush_colors();
        assert_eq!(s.brush_rgb(Well::Glyph), Some(RED));
        assert_eq!(s.brush_rgb(Well::Background), Some(TEAL));
    }

    #[test]
    fn reset_takes_the_first_white_of_the_palette_and_a_transparent_background() {
        let mut s = session();
        let white = Rgb::new(255, 255, 255);
        let first_white = s.doc().palette.find(white).unwrap();
        let before = colors(&s);
        s.set_brush_color(Well::Glyph, ColorId(4));
        s.set_brush_color(Well::Background, ColorId(2));
        s.reset_brush_colors();
        assert_eq!(s.brush_entry(Well::Glyph), Some(first_white));
        assert_eq!(s.brush_rgb(Well::Background), None);
        assert_eq!(s.brush.bg, None);
        s.set_free_color(Well::Glyph, RED);
        s.set_free_color(Well::Background, TEAL);
        s.reset_brush_colors();
        assert_eq!(s.brush_entry(Well::Glyph), Some(first_white));
        assert_eq!(s.brush_rgb(Well::Background), None);
        assert_eq!(colors(&s), before);
    }

    #[test]
    fn reset_without_a_white_in_the_palette_uses_a_free_white() {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
        let mut doc = Document::new(6, 4, font).unwrap();
        doc.palette = Palette::from_colors(vec![RED, TEAL]);
        let mut s = Session::new(doc);
        let before = colors(&s);
        s.set_brush_color(Well::Glyph, ColorId(0));
        s.set_brush_color(Well::Background, ColorId(1));
        s.reset_brush_colors();
        assert_eq!(s.brush_rgb(Well::Glyph), Some(Rgb::new(255, 255, 255)));
        assert_eq!(s.brush_entry(Well::Glyph), None);
        assert_eq!(s.brush_rgb(Well::Background), None);
        assert_eq!(colors(&s), before, "the palette does not grow");
    }

    #[test]
    fn reset_is_not_an_undo_step_like_the_swap() {
        let mut s = session();
        s.set_brush_color(Well::Background, ColorId(2));
        let (revision, state) = (s.revision(), s.state_id());
        s.reset_brush_colors();
        assert_eq!((s.revision(), s.state_id()), (revision, state));
        assert!(!s.can_undo());
    }

    #[test]
    fn the_picker_tool_forgets_free_colors() {
        let mut s = session();
        s.set_brush_color(Well::Background, ColorId(2));
        click(&mut s, 1, 1);
        s.set_free_color(Well::Glyph, RED);
        s.set_free_color(Well::Background, TEAL);
        s.tool = Tool::Picker;
        click(&mut s, 1, 1);
        assert_eq!(s.brush_entry(Well::Background), Some(ColorId(2)));
        assert!(s.brush_entry(Well::Glyph).is_some());
    }

    #[test]
    fn a_palette_edit_previews_live_and_is_one_undo_step() {
        let mut s = session();
        let id = s.brush.fg;
        let original = s.doc().palette.get(id).unwrap();
        click(&mut s, 1, 1);
        assert!(s.begin_palette_edit(id));
        assert_eq!(s.palette_edit(), Some(id));
        let revision = s.revision();
        s.take_dirty();
        s.preview_palette_edit(RED);
        s.preview_palette_edit(TEAL);
        assert_eq!(s.doc().palette.get(id), Some(TEAL));
        assert_eq!(s.take_dirty(), Dirty::All);
        assert_eq!(s.revision(), revision, "a preview is not an edit yet");
        s.finish_palette_edit();
        assert_eq!(s.palette_edit(), None);
        assert_eq!(s.doc().palette.get(id), Some(TEAL));
        s.undo();
        assert_eq!(s.doc().palette.get(id), Some(original));
        assert!(s.can_undo(), "the painted cell is still there to undo");
        s.undo();
        assert!(!s.can_undo());
    }

    #[test]
    fn undo_is_offered_while_a_palette_color_is_adjusted_away_from_its_original() {
        let mut s = session();
        let id = s.brush.fg;
        let original = s.doc().palette.get(id).unwrap();
        assert!(!s.can_undo());
        assert!(s.begin_palette_edit(id));
        assert!(!s.can_undo(), "nothing changed yet");
        s.preview_palette_edit(RED);
        assert!(s.can_undo());
        s.preview_palette_edit(original);
        assert!(!s.can_undo(), "back to the original: nothing to undo");
        s.preview_palette_edit(TEAL);
        s.undo();
        assert_eq!(s.doc().palette.get(id), Some(original));
        assert!(!s.can_undo());
    }

    #[test]
    fn redo_is_not_offered_while_a_palette_color_is_adjusted() {
        let mut s = session();
        let id = s.brush.fg;
        click(&mut s, 1, 1);
        s.undo();
        assert!(s.can_redo());
        assert!(s.begin_palette_edit(id));
        assert!(
            s.can_redo(),
            "nothing adjusted yet: redo still brings the cell back"
        );
        s.preview_palette_edit(RED);
        assert!(!s.can_redo(), "redo would keep the color and lose the cell");
        // The shortcut does not lose it either.
        s.redo();
        assert_eq!(
            s.palette_edit(),
            Some(id),
            "the color is still being adjusted"
        );
        s.cancel_palette_edit();
        assert!(s.can_redo());
        s.redo();
        assert!(!s.can_redo(), "the cell came back");
    }

    #[test]
    fn setting_a_color_during_a_palette_edit_finishes_the_edit_first() {
        let mut s = session();
        let id = s.brush.fg;
        let original = s.doc().palette.get(id).unwrap();
        assert!(s.begin_palette_edit(id));
        s.preview_palette_edit(RED);
        s.set_palette_color(id, TEAL);
        assert_eq!(s.palette_edit(), None);
        assert_eq!(s.doc().palette.get(id), Some(TEAL));
        s.finish_palette_edit();
        s.undo();
        assert_eq!(s.doc().palette.get(id), Some(RED));
        s.undo();
        assert_eq!(
            s.doc().palette.get(id),
            Some(original),
            "the kept edit goes back to the color before it"
        );
        assert!(!s.can_undo());
    }

    #[test]
    fn a_committed_snapshot_excludes_the_palette_preview_without_changing_the_session() {
        let mut s = session();
        click(&mut s, 1, 1);
        let original = s.doc().clone();
        let id = s.brush.fg;
        let revision = s.revision();
        let state = s.state_id();
        assert!(s.begin_palette_edit(id));
        s.preview_palette_edit(TEAL);
        let snapshot = s.committed_snapshot();
        assert_eq!(snapshot.palette.get(id), original.palette.get(id));
        assert_eq!(snapshot, original);
        assert_eq!(s.doc().palette.get(id), Some(TEAL));
        assert_eq!(s.palette_edit(), Some(id));
        assert_eq!(s.revision(), revision);
        assert_eq!(s.state_id(), state);
        s.cancel_palette_edit();
        assert_eq!(s.committed_snapshot(), original);
    }

    #[test]
    fn a_committed_snapshot_includes_a_finished_palette_edit() {
        let mut s = session();
        let id = s.brush.fg;
        assert!(s.begin_palette_edit(id));
        s.preview_palette_edit(TEAL);
        s.finish_palette_edit();
        let snapshot = s.committed_snapshot();
        assert_eq!(snapshot.palette.get(id), Some(TEAL));
        assert_eq!(&snapshot, s.doc());
    }

    #[test]
    fn an_edit_without_a_change_or_cancelled_leaves_no_undo_step() {
        let mut s = session();
        let id = s.brush.fg;
        let original = s.doc().palette.get(id).unwrap();
        assert!(s.begin_palette_edit(id));
        s.finish_palette_edit();
        assert!(!s.can_undo());
        assert!(s.begin_palette_edit(id));
        s.preview_palette_edit(RED);
        s.preview_palette_edit(original);
        s.finish_palette_edit();
        assert!(!s.can_undo());
        assert!(s.begin_palette_edit(id));
        s.preview_palette_edit(RED);
        s.cancel_palette_edit();
        assert_eq!(s.doc().palette.get(id), Some(original));
        assert_eq!(s.palette_edit(), None);
        assert!(!s.can_undo());
        s.set_palette_color(id, original);
        assert!(!s.can_undo(), "setting the same color changes nothing");
        assert!(!s.begin_palette_edit(ColorId(9999)));
    }

    #[test]
    fn another_action_finishes_a_palette_edit_first() {
        let mut s = session();
        let id = s.brush.fg;
        let original = s.doc().palette.get(id).unwrap();
        s.begin_palette_edit(id);
        s.preview_palette_edit(RED);
        click(&mut s, 0, 0);
        assert_eq!(s.palette_edit(), None);
        assert_eq!(s.doc().palette.get(id), Some(RED));
        s.begin_palette_edit(id);
        s.preview_palette_edit(TEAL);
        s.undo();
        assert_eq!(
            s.doc().palette.get(id),
            Some(RED),
            "the edit was finished, then undone"
        );
        s.undo();
        s.undo();
        assert_eq!(s.doc().palette.get(id), Some(original));
    }
}
