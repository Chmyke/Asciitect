//! Live glyph strokes, independent variants and document-safe font replacement.

use std::collections::{BTreeMap, BTreeSet};

use crate::closest::closest;
use crate::op::{CellChange, glyph_dirty};
use crate::{Dirty, Font, FontError, GlyphId, Grid, Ink, LiveEffect, Op, TimelineEdit, line_cells};

use super::{Gesture, Session, clamp};

pub(super) struct GlyphStroke {
    id: GlyphId,
    last: (i32, i32),
    ink: bool,
    /// The cells that show the glyph, priced once when the stroke begins. No edit can change a
    /// cell during a stroke: a pointer press and every other editing call end it first
    /// (`finish_glyph_stroke`, `begin_gesture`), and a committed edit does too (`one_step`).
    footprint: Dirty,
}

/// Fonts being tried on the drawing: the drawing shows the last one, the history does not
/// know it yet.
pub(super) struct FontTrial {
    original: Font,
    tried: Option<Font>,
    /// The glyphs of the drawing whose character the tried font lacks, each with the number of
    /// cells that use it. The drawing cannot change during a trial: priced once per font.
    lacking: BTreeMap<GlyphId, usize>,
    /// Whether the drawing shows those glyphs as the closest character of the tried font, and
    /// keeps them so when the font is kept.
    closest: bool,
}

/// The glyphs of `original` used in `cels` or named by the settings of the live effects
/// (`effect_glyphs`) whose character `font` has no glyph for, each with the number of cells that
/// use it, and one more for each setting (constant or key) that names it. A glyph without a
/// character is the person's own drawing: no font lacks it.
fn lacking(
    cels: &[Grid],
    effect_glyphs: impl Iterator<Item = GlyphId>,
    original: &Font,
    font: &Font,
) -> BTreeMap<GlyphId, usize> {
    let absent: BTreeSet<GlyphId> = original
        .glyphs()
        .iter()
        .filter(|glyph| glyph.ch().is_some_and(|ch| font.by_char(ch).is_none()))
        .map(|glyph| glyph.id())
        .collect();
    let mut counts = BTreeMap::new();
    if absent.is_empty() {
        return counts;
    }
    for cell in cels.iter().flat_map(|grid| grid.cells()) {
        if let Some(ink) = cell.ink.filter(|ink| absent.contains(&ink.glyph)) {
            *counts.entry(ink.glyph).or_insert(0) += 1;
        }
    }
    for glyph in effect_glyphs.filter(|glyph| absent.contains(glyph)) {
        *counts.entry(glyph).or_insert(0) += 1;
    }
    counts
}

/// The font `font` makes of `old`: characters `font` has take its pixels, the others keep
/// theirs resized to its cell, every glyph keeps its id, and the glyphs `font` adds follow.
fn adapted(old: &Font, font: &Font) -> Result<Font, FontError> {
    let mut replacement = Font::new(font.cell_w(), font.cell_h())?;
    let mut used = BTreeSet::new();
    let mut custom: BTreeMap<&[bool], Vec<GlyphId>> = BTreeMap::new();
    for glyph in font.glyphs().iter().filter(|glyph| glyph.ch().is_none()) {
        custom.entry(glyph.bits()).or_default().push(glyph.id());
    }
    for glyph in old.glyphs() {
        let matched = glyph.ch().and_then(|ch| font.by_char(ch));
        let bits = if let Some(id) = matched {
            used.insert(id);
            font.get(id)
                .expect("character lookup points to an existing glyph")
                .bits()
                .to_vec()
        } else {
            old.resampled_bits(glyph.id(), font.cell_w(), font.cell_h())
        };
        if glyph.ch().is_none()
            && let Some(id) = custom.get_mut(bits.as_slice()).and_then(Vec::pop)
        {
            used.insert(id);
        }
        replacement.insert(glyph.id(), glyph.ch(), bits)?;
    }
    for glyph in font.glyphs() {
        if !used.contains(&glyph.id()) {
            replacement.push(glyph.ch(), glyph.bits().to_vec())?;
        }
    }
    Ok(replacement)
}

impl Session {
    /// Begins one undoable bitmap gesture. Invalid glyphs and starting pixels are ignored.
    pub fn begin_glyph_stroke(&mut self, id: GlyphId, x: i32, y: i32, ink: bool) -> bool {
        if !self.doc.font.contains(id) || !self.glyph_pixel_inside(x, y) {
            return false;
        }
        self.finish_palette_edit();
        self.cancel_pointer_gesture();
        let footprint = glyph_dirty(&self.doc, id);
        self.begin_gesture(Gesture::Glyph(GlyphStroke {
            id,
            last: (x, y),
            ink,
            footprint,
        }));
        self.paint_glyph_segment(id, &footprint, (x, y), (x, y), ink);
        true
    }

    /// Interpolates the pointer path, clipping pixels outside the glyph cell.
    pub fn drag_glyph_stroke(&mut self, x: i32, y: i32) {
        let point = clamp(x, y);
        let Some(Gesture::Glyph(stroke)) = &mut self.gesture else {
            return;
        };
        let (id, ink, footprint) = (stroke.id, stroke.ink, stroke.footprint);
        let previous = std::mem::replace(&mut stroke.last, point);
        self.paint_glyph_segment(id, &footprint, previous, point, ink);
    }

    /// Closes the undo step of the glyph stroke; its pixels already belong to committed
    /// snapshots.
    pub fn finish_glyph_stroke(&mut self) {
        if matches!(self.gesture, Some(Gesture::Glyph(_))) {
            self.end_gesture();
        }
    }

    /// Copies a glyph into a new variant without assigning its source character twice.
    pub fn duplicate_glyph(&mut self, id: GlyphId) -> Result<GlyphId, FontError> {
        let bits = self
            .doc
            .font
            .get(id)
            .ok_or(FontError::UnknownGlyph(id))?
            .bits()
            .to_vec();
        self.insert_glyph(None, bits)
    }

    /// Whether a new glyph may stand for `ch`: a character that stands alone in a line of text
    /// (not a control, invisible or combining one) and that no other glyph of the font stands
    /// for.
    pub fn check_new_glyph_char(&self, ch: char) -> Result<(), FontError> {
        if !crate::plain_text::stands_alone(ch) {
            return Err(FontError::UnusableCharacter(ch));
        }
        if self.doc.font.by_char(ch).is_some() {
            return Err(FontError::CharacterTaken(ch));
        }
        Ok(())
    }

    /// Extends the sheet with an empty glyph, standing for `ch` when it passes
    /// `check_new_glyph_char`.
    pub fn add_glyph(&mut self, ch: Option<char>) -> Result<GlyphId, FontError> {
        if let Some(ch) = ch {
            self.check_new_glyph_char(ch)?;
        }
        self.insert_glyph(
            ch,
            vec![false; (self.doc.font.cell_w() * self.doc.font.cell_h()) as usize],
        )
    }

    /// Reuses the incoming masks by character while retaining existing document glyph ids.
    /// Unmatched glyphs survive, resized with nearest-neighbor sampling when needed.
    /// Equal anonymous masks match one for one, preserving variants on repeated imports.
    /// A font being tried is given up first: the font is used from the drawing's own.
    pub fn use_font(&mut self, font: Font) -> Result<(), FontError> {
        self.cancel_font_trial();
        if self.doc.font == font {
            self.prepare_font_edit();
            return Ok(());
        }
        let replacement = adapted(&self.doc.font, &font)?;
        self.prepare_font_edit();
        self.commit(Op::ReplaceFont { font: replacement });
        self.validate_brush_glyph();
        Ok(())
    }

    /// Starts trying fonts on the drawing; a trial still open is given up first.
    pub fn begin_font_trial(&mut self) {
        self.cancel_font_trial();
        self.finish_glyph_stroke();
        self.prepare_font_edit();
        self.trial = Some(FontTrial {
            original: self.doc.font.clone(),
            tried: None,
            lacking: BTreeMap::new(),
            closest: false,
        });
    }

    /// Whether a font is being tried on the drawing.
    pub fn font_trial(&self) -> bool {
        self.trial.is_some()
    }

    /// Shows the drawing as `use_font` would make it from the drawing's own font, without
    /// recording anything. Does nothing outside a trial.
    pub fn try_font(&mut self, font: &Font) -> Result<(), FontError> {
        let Some(trial) = &mut self.trial else {
            return Ok(());
        };
        let mut shown = if *font == trial.original {
            trial.original.clone()
        } else {
            adapted(&trial.original, font)?
        };
        let effect_glyphs = self
            .doc
            .layers()
            .iter()
            .flat_map(|layer| layer.motion.effects.iter().flat_map(LiveEffect::glyphs));
        trial.lacking = lacking(self.doc.cels(), effect_glyphs, &trial.original, font);
        if trial.closest {
            for &id in trial.lacking.keys() {
                let target = shown
                    .get(id)
                    .and_then(|glyph| closest(font, glyph.ch(), glyph.bits()));
                let bits = target
                    .and_then(|target| font.get(target))
                    .map(|glyph| glyph.bits().to_vec());
                if let (Some(bits), Some(shown_bits)) = (bits, shown.bits_mut(id)) {
                    *shown_bits = bits;
                }
            }
        }
        trial.tried = Some(font.clone());
        if self.doc.font != shown {
            self.doc.font = shown;
            self.mark(Dirty::All);
        }
        Ok(())
    }

    /// Keeps the font being tried as one undo step, the step `use_font` would record from the
    /// drawing's own font; none when nothing else was tried.
    /// With `set_replace_lacking`, the closest character of the font takes the place of each
    /// glyph it lacks, in the same step.
    pub fn finish_font_trial(&mut self) -> Result<(), FontError> {
        let Some(trial) = self.trial.as_mut() else {
            return Ok(());
        };
        let replaced: Vec<GlyphId> = if trial.closest {
            trial.lacking.keys().copied().collect()
        } else {
            Vec::new()
        };
        match trial.tried.take() {
            Some(font) if replaced.is_empty() => self.use_font(font),
            Some(font) => {
                let mut result = Ok(());
                self.one_step(|session| {
                    result = session.use_font(font.clone());
                    if result.is_ok() {
                        session.replace_with_closest(&font, &replaced);
                    }
                });
                result
            }
            None => {
                self.cancel_font_trial();
                Ok(())
            }
        }
    }

    /// The glyphs of the drawing whose character the font being tried lacks, each with the
    /// number of cells that use it, in every layer and frame; none outside a trial.
    pub fn lacking_glyphs(&self) -> Option<&BTreeMap<GlyphId, usize>> {
        self.trial.as_ref().map(|trial| &trial.lacking)
    }

    /// Whether the glyphs the font being tried lacks are shown, and kept, as its closest
    /// characters.
    pub fn replaces_lacking(&self) -> bool {
        self.trial.as_ref().is_some_and(|trial| trial.closest)
    }

    /// Shows the glyphs the font being tried lacks as its closest characters, or as themselves
    /// again. Does nothing outside a trial.
    pub fn set_replace_lacking(&mut self, on: bool) -> Result<(), FontError> {
        let Some(trial) = &mut self.trial else {
            return Ok(());
        };
        if trial.closest == on {
            return Ok(());
        }
        trial.closest = on;
        let shown = trial
            .tried
            .clone()
            .unwrap_or_else(|| trial.original.clone());
        self.try_font(&shown)
    }

    /// Writes in every cel and every setting of a live effect, in the open step, the glyph of the
    /// drawing's font that stands for the closest character of `font` in place of each glyph of
    /// `ids`.
    fn replace_with_closest(&mut self, font: &Font, ids: &[GlyphId]) {
        let doc_font = &self.doc.font;
        let targets: BTreeMap<GlyphId, GlyphId> = ids
            .iter()
            .filter_map(|&id| {
                let glyph = doc_font.get(id)?;
                let target = closest(font, glyph.ch(), glyph.bits())?;
                let ch = font.get(target)?.ch()?;
                Some((id, doc_font.by_char(ch)?))
            })
            .collect();
        let (layers, frames) = (self.doc.layers().len(), self.doc.frames().len());
        for layer in 0..layers {
            for frame in 0..frames {
                let Some(grid) = self.doc.cel(layer, frame) else {
                    continue;
                };
                let cols = grid.cols();
                let changes: Vec<CellChange> = grid
                    .cells()
                    .iter()
                    .enumerate()
                    .filter_map(|(index, cell)| {
                        let ink = cell.ink?;
                        let glyph = *targets.get(&ink.glyph)?;
                        Some(CellChange {
                            x: index as u32 % cols,
                            y: index as u32 / cols,
                            cell: crate::Cell {
                                ink: Some(Ink { glyph, ..ink }),
                                ..*cell
                            },
                        })
                    })
                    .collect();
                if !changes.is_empty() {
                    self.record(Op::SetCells {
                        layer,
                        frame,
                        changes,
                    });
                }
            }
        }
        for layer in 0..layers {
            let mut motion = (*self.doc.layers()[layer].motion).clone();
            for live in &mut motion.effects {
                live.map_glyphs(|id| targets.get(&id).copied().unwrap_or(id));
            }
            if motion != *self.doc.layers()[layer].motion {
                self.record(Op::Timeline(TimelineEdit::Motion {
                    layer,
                    value: Box::new(motion),
                }));
            }
        }
    }

    /// Gives the drawing its own font back.
    pub fn cancel_font_trial(&mut self) {
        if let Some(trial) = self.trial.take()
            && self.doc.font != trial.original
        {
            self.doc.font = trial.original;
            self.mark(Dirty::All);
        }
    }

    /// The drawing's own font while another is tried on it.
    pub(super) fn untried_font(&self) -> Option<&Font> {
        self.trial.as_ref().map(|trial| &trial.original)
    }

    /// The drawing's own font, never one being tried on it: what is saved or exported.
    pub fn drawing_font(&self) -> &Font {
        self.untried_font().unwrap_or(&self.doc.font)
    }

    /// Counts every reference across all layers and frames, including hidden content.
    pub fn glyph_usage(&self, id: GlyphId) -> usize {
        self.doc
            .cels()
            .iter()
            .flat_map(|grid| grid.cells())
            .filter(|cell| cell.ink.is_some_and(|ink| ink.glyph == id))
            .count()
    }

    fn insert_glyph(&mut self, ch: Option<char>, bits: Vec<bool>) -> Result<GlyphId, FontError> {
        let mut font = self.doc.font.clone();
        let id = font.push(ch, bits)?;
        self.prepare_font_edit();
        self.commit(Op::ReplaceFont { font });
        Ok(id)
    }

    fn prepare_font_edit(&mut self) {
        self.finish_palette_edit();
        self.cancel_pointer_gesture();
    }

    pub(super) fn validate_brush_glyph(&mut self) {
        if self
            .brush
            .glyph
            .is_some_and(|id| !self.doc.font.contains(id))
        {
            self.brush.glyph = self
                .doc
                .font
                .by_char('#')
                .or_else(|| self.doc.font.glyphs().first().map(|glyph| glyph.id()));
        }
    }

    fn glyph_pixel_inside(&self, x: i32, y: i32) -> bool {
        x >= 0
            && y >= 0
            && (x as u32) < self.doc.font.cell_w()
            && (y as u32) < self.doc.font.cell_h()
    }

    fn paint_glyph_segment(
        &mut self,
        id: GlyphId,
        footprint: &Dirty,
        from: (i32, i32),
        to: (i32, i32),
        ink: bool,
    ) {
        let changes = line_cells(from, to)
            .into_iter()
            .filter(|&(x, y)| {
                self.glyph_pixel_inside(x, y) && self.doc.font.pixel(id, x as u32, y as u32) != ink
            })
            .map(|(x, y)| (y as u32 * self.doc.font.cell_w() + x as u32, ink))
            .collect::<Vec<_>>();
        // A segment over pixels already as they should be changes nothing: it is not boxed.
        let footprint = (!changes.is_empty()).then(|| Box::new(*footprint));
        self.record(Op::SetGlyphPixels {
            id,
            changes,
            footprint,
        });
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Cell, CellRect, ColorId, Dirty, Document, Font, FontError, GlyphId, Ink, Rgb, Session, Tool,
    };

    const A: GlyphId = GlyphId(7);

    fn session() -> Session {
        let mut font = Font::new(4, 3).unwrap();
        font.insert(A, Some('A'), vec![false; 12]).unwrap();
        font.insert(GlyphId(90), None, vec![true; 12]).unwrap();
        Session::new(Document::new(3, 2, font).unwrap())
    }

    #[test]
    fn a_glyph_stroke_is_live_interpolated_and_undoes_as_one_saved_state() {
        let mut s = session();
        s.pointer_down(0, 0);
        s.pointer_up(0, 0);
        s.pointer_down(1, 0);
        s.pointer_up(1, 0);
        let before = s.doc().clone();
        let saved = s.state_id();
        s.take_dirty();
        assert!(s.begin_glyph_stroke(A, 0, 0, true));
        assert!(s.doc().font.pixel(A, 0, 0));
        assert_ne!(s.state_id(), saved);
        assert_eq!(
            s.take_dirty(),
            Dirty::Cells(CellRect {
                x: 0,
                y: 0,
                w: 2,
                h: 1
            })
        );
        assert_eq!(s.committed_snapshot(), *s.doc());
        s.drag_glyph_stroke(3, 0);
        for x in 0..4 {
            assert!(s.doc().font.pixel(A, x, 0));
        }
        assert_eq!(s.glyph_usage(A), 2);
        assert_eq!(s.doc().cels(), before.cels());
        let edited = s.doc().clone();
        let edited_id = s.state_id();
        s.finish_glyph_stroke();
        s.undo();
        assert_eq!(s.doc(), &before);
        assert_eq!(s.state_id(), saved);
        s.redo();
        assert_eq!(s.doc(), &edited);
        assert_eq!(s.state_id(), edited_id);
    }

    #[test]
    fn a_glyph_stroke_prices_its_footprint_once_at_its_start() {
        let mut s = session();
        let shows = Cell {
            ink: Some(Ink {
                glyph: A,
                fg: ColorId(0),
            }),
            bg: None,
        };
        s.doc.cel_mut(0, 0).unwrap().set(0, 0, shows);
        s.take_dirty();
        s.begin_glyph_stroke(A, 0, 0, true);
        let at_the_start = s.take_dirty();
        assert_eq!(
            at_the_start,
            Dirty::Cells(CellRect {
                x: 0,
                y: 0,
                w: 1,
                h: 1
            })
        );
        // No edit can change a cell during a stroke, since a pointer press or any other edit ends
        // the stroke first.
        // Changing one behind its back shows that a segment does not look at the cells again.
        s.doc.cel_mut(0, 0).unwrap().set(2, 1, shows);
        s.drag_glyph_stroke(3, 0);
        assert!(s.doc().font.pixel(A, 3, 0));
        assert_eq!(s.take_dirty(), at_the_start);
    }

    #[test]
    fn invalid_and_unchanged_strokes_preserve_redo_and_state() {
        let mut s = session();
        s.begin_glyph_stroke(A, 0, 0, true);
        s.undo();
        let state = s.state_id();
        let revision = s.revision();
        assert!(!s.begin_glyph_stroke(GlyphId(99), 0, 0, true));
        assert!(!s.begin_glyph_stroke(A, -1, 0, true));
        assert!(s.begin_glyph_stroke(A, 0, 0, false));
        s.drag_glyph_stroke(3, 2);
        s.finish_glyph_stroke();
        assert_eq!(s.state_id(), state);
        assert_eq!(s.revision(), revision);
        assert!(s.can_redo());
        assert!(!s.can_undo());
    }

    #[test]
    fn an_unused_glyph_changes_saved_state_and_recovery_without_redrawing_the_canvas() {
        let mut s = session();
        let original = s.doc().clone();
        let saved = s.state_id();
        s.take_dirty();
        s.begin_glyph_stroke(A, 0, 0, true);
        let edited = s.state_id();
        assert_ne!(edited, saved);
        assert_eq!(s.revision(), 1);
        assert_eq!(s.take_dirty(), Dirty::None);
        assert!(s.committed_snapshot().font.pixel(A, 0, 0));
        assert!(s.can_undo());
        s.undo();
        assert_eq!(s.doc(), &original);
        assert_eq!(s.state_id(), saved);
        assert_eq!(s.revision(), 2);
        assert_eq!(s.take_dirty(), Dirty::None);
        s.redo();
        assert_eq!(s.state_id(), edited);
        assert_eq!(s.revision(), 3);
        assert_eq!(s.take_dirty(), Dirty::None);
        s.undo();
        s.begin_glyph_stroke(A, 3, 2, true);
        assert!(
            !s.can_redo(),
            "an unused glyph edit still creates a new history branch"
        );
    }

    #[test]
    fn sparse_glyph_edits_invalidate_only_reference_regions_across_all_cels() {
        let mut doc = Document::new(160, 160, session().doc().font.clone()).unwrap();
        let hidden = doc.add_layer("Hidden");
        doc.layer_mut(hidden).unwrap().visible = false;
        let frame = doc.add_frame(100);
        let cell = Cell {
            ink: Some(Ink {
                glyph: A,
                fg: ColorId(0),
            }),
            bg: None,
        };
        for (layer, frame, x, y) in [
            (0, 0, 1, 2),
            (0, 0, 159, 159),
            (hidden, 0, 81, 82),
            (0, frame, 120, 12),
        ] {
            doc.cel_mut(layer, frame).unwrap().set(x, y, cell);
        }
        let mut s = Session::new(doc);
        s.take_dirty();
        s.begin_glyph_stroke(A, 0, 0, true);
        let dirty = s.take_dirty();
        assert!(matches!(dirty, Dirty::Tiles(_)));
        let regions: Vec<_> = dirty.regions(160, 160).collect();
        assert!(regions.iter().map(|r| r.w * r.h).sum::<u32>() <= 4 * 32 * 32);
        for (x, y) in [(1, 2), (159, 159), (81, 82), (120, 12)] {
            assert!(
                regions
                    .iter()
                    .any(|r| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h)
            );
        }
        s.undo();
        assert_eq!(s.take_dirty(), dirty);
        s.redo();
        assert_eq!(s.take_dirty(), dirty);
    }

    #[test]
    fn other_edits_and_tool_changes_finish_the_glyph_group() {
        let mut s = session();
        s.begin_glyph_stroke(A, 0, 0, true);
        s.set_palette_color(ColorId(0), Rgb::new(1, 2, 3));
        s.drag_glyph_stroke(3, 0);
        assert!(!s.doc().font.pixel(A, 3, 0));
        s.undo();
        assert!(s.doc().font.pixel(A, 0, 0));
        s.undo();
        assert!(!s.doc().font.pixel(A, 0, 0));
        s.begin_glyph_stroke(A, 1, 1, true);
        s.set_tool(Tool::Rect);
        s.drag_glyph_stroke(3, 1);
        assert!(!s.doc().font.pixel(A, 3, 1));
    }

    #[test]
    fn palette_preview_finishes_the_glyph_stroke_before_it_starts() {
        let mut s = session();
        s.begin_glyph_stroke(A, 0, 0, true);
        s.begin_palette_edit(ColorId(0));
        s.drag_glyph_stroke(3, 0);
        assert!(!s.doc().font.pixel(A, 3, 0));
    }

    #[test]
    fn duplication_is_an_independent_variant_and_undo_keeps_the_brush_valid() {
        let mut s = session();
        s.begin_glyph_stroke(A, 0, 0, true);
        let variant = s.duplicate_glyph(A).unwrap();
        assert_ne!(variant, A);
        assert_eq!(s.doc().font.get(variant).unwrap().ch(), None);
        assert!(s.doc().font.pixel(variant, 0, 0));
        s.brush.glyph = Some(variant);
        s.begin_glyph_stroke(variant, 0, 0, false);
        s.finish_glyph_stroke();
        assert!(s.doc().font.pixel(A, 0, 0));
        assert!(!s.doc().font.pixel(variant, 0, 0));
        s.undo();
        s.undo();
        assert!(!s.doc().font.contains(variant));
        assert!(s.brush.glyph.is_some_and(|id| s.doc().font.contains(id)));
        s.redo();
        assert!(s.doc().font.contains(variant));
    }

    #[test]
    fn adding_a_blank_character_and_undoing_restores_the_font() {
        let mut s = session();
        let before = s.doc().font.clone();
        let new = s.add_glyph(Some('Z')).unwrap();
        assert_eq!(s.doc().font.by_char('Z'), Some(new));
        assert_eq!(s.doc().font.get(new).unwrap().bits(), &[false; 12]);
        s.undo();
        assert_eq!(s.doc().font, before);
    }

    #[test]
    fn a_new_glyph_takes_only_a_printable_character_no_glyph_has() {
        let mut s = session();
        let before = s.doc().font.clone();
        let revision = s.revision();
        assert_eq!(s.add_glyph(Some('A')), Err(FontError::CharacterTaken('A')));
        assert_eq!(
            s.add_glyph(Some('\n')),
            Err(FontError::UnusableCharacter('\n'))
        );
        assert_eq!(
            s.add_glyph(Some('\u{7f}')),
            Err(FontError::UnusableCharacter('\u{7f}'))
        );
        assert_eq!(s.doc().font, before);
        assert_eq!(s.revision(), revision, "nothing recorded");
        assert_eq!(
            s.add_glyph(Some('\u{00AD}')),
            Err(FontError::UnusableCharacter('\u{00AD}'))
        );
        assert_eq!(s.check_new_glyph_char('é'), Ok(()));
        assert!(
            s.add_glyph(None).is_ok(),
            "a drawing symbol needs no character"
        );
    }

    #[test]
    fn using_a_font_matches_characters_preserves_custom_ids_and_resizes_unmatched() {
        let mut s = session();
        s.pointer_down(0, 0);
        s.pointer_up(0, 0);
        let before = s.doc().clone();
        let mut imported = Font::new(2, 2).unwrap();
        imported
            .insert(GlyphId(1), Some('A'), vec![true, false, false, true])
            .unwrap();
        imported
            .insert(A, Some('B'), vec![false, true, true, false])
            .unwrap();
        s.use_font(imported).unwrap();
        assert_eq!(s.doc().font.by_char('A'), Some(A));
        assert_eq!(
            s.doc().font.get(A).unwrap().bits(),
            &[true, false, false, true]
        );
        assert_eq!(s.doc().font.get(GlyphId(90)).unwrap().bits(), &[true; 4]);
        assert_ne!(s.doc().font.by_char('B'), Some(A));
        assert_eq!(s.doc().cels(), before.cels());
        assert!(s.doc().validate().is_ok());
        let after = s.doc().clone();
        s.undo();
        assert_eq!(s.doc(), &before);
        s.redo();
        assert_eq!(s.doc(), &after);
    }

    #[test]
    fn glyph_usage_counts_hidden_layers_and_all_frames() {
        let mut doc = session().into_document();
        let layer = doc.add_layer("Hidden");
        doc.layer_mut(layer).unwrap().visible = false;
        let frame = doc.add_frame(120);
        let cell = Cell {
            ink: Some(Ink {
                glyph: A,
                fg: ColorId(0),
            }),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(0, 0, cell);
        doc.cel_mut(layer, frame).unwrap().set(0, 0, cell);
        let s = Session::new(doc);
        assert_eq!(s.glyph_usage(A), 2);
        assert_eq!(s.glyph_usage(GlyphId(90)), 0);
    }

    #[test]
    fn editing_one_glyph_shares_other_bitmaps_and_retains_only_pixel_history() {
        let mut s = session();
        let snapshot = s.doc().font.clone();
        s.begin_glyph_stroke(A, 0, 0, true);
        s.drag_glyph_stroke(3, 0);
        s.drag_glyph_stroke(3, 2);
        s.finish_glyph_stroke();
        assert_eq!(
            s.doc().font.get(GlyphId(90)).unwrap().bits().as_ptr(),
            snapshot.get(GlyphId(90)).unwrap().bits().as_ptr()
        );
        assert!(!snapshot.pixel(A, 0, 0));
        assert!(
            s.history_bytes() < 2048,
            "one small stroke must not retain font snapshots per pixel"
        );
    }

    #[test]
    fn applying_the_current_font_does_not_duplicate_custom_glyphs_or_add_history() {
        let mut s = session();
        let before = s.doc().clone();
        let state = s.state_id();
        s.use_font(s.doc().font.clone()).unwrap();
        assert_eq!(s.doc(), &before);
        assert_eq!(s.state_id(), state);
        assert!(!s.can_undo());
    }

    #[test]
    fn reapplying_a_source_font_preserves_merged_custom_glyphs_and_saved_state() {
        let mut s = session();
        let mut source = Font::new(4, 3).unwrap();
        source.insert(GlyphId(900), None, vec![false; 12]).unwrap();
        s.use_font(source.clone()).unwrap();
        assert_eq!(s.doc().font.glyphs().len(), 3);
        let merged = s.doc().font.clone();
        let saved = s.state_id();
        let revision = s.revision();
        s.take_dirty();
        s.use_font(source).unwrap();
        assert_eq!(s.doc().font, merged);
        assert_eq!(s.state_id(), saved);
        assert_eq!(s.revision(), revision);
        assert_eq!(s.take_dirty(), Dirty::None);
    }

    #[test]
    fn matching_custom_variants_preserves_the_sources_bitmap_multiplicity() {
        let mut s = session();
        let mut source = Font::new(4, 3).unwrap();
        source.insert(GlyphId(800), None, vec![true; 12]).unwrap();
        source.insert(GlyphId(900), None, vec![true; 12]).unwrap();
        s.use_font(source.clone()).unwrap();
        let variants: Vec<_> = s
            .doc()
            .font
            .glyphs()
            .iter()
            .filter(|glyph| glyph.ch().is_none())
            .collect();
        assert_eq!(variants.len(), 2);
        assert_eq!(variants[0].id(), GlyphId(90));
        assert_eq!(variants[0].bits(), variants[1].bits());
        assert_ne!(variants[0].id(), variants[1].id());
        let saved = s.state_id();
        s.use_font(source).unwrap();
        assert_eq!(s.doc().font.glyphs().len(), 3);
        assert_eq!(s.state_id(), saved);
    }

    #[test]
    fn matching_custom_glyphs_uses_resized_pixels_and_keeps_existing_ids() {
        let mut s = session();
        let mut source = Font::new(2, 2).unwrap();
        source.insert(GlyphId(900), None, vec![true; 4]).unwrap();
        s.use_font(source).unwrap();
        assert_eq!(s.doc().font.glyphs().len(), 2);
        assert_eq!(s.doc().font.get(GlyphId(90)).unwrap().bits(), &[true; 4]);
    }

    #[test]
    fn equal_ids_in_different_fonts_do_not_replace_different_custom_pixels() {
        let mut s = session();
        let mut source = Font::new(4, 3).unwrap();
        source.insert(GlyphId(90), None, vec![false; 12]).unwrap();
        s.use_font(source.clone()).unwrap();
        assert_eq!(s.doc().font.get(GlyphId(90)).unwrap().bits(), &[true; 12]);
        assert_eq!(s.doc().font.glyphs().len(), 3);
        let imported = s.doc().font.glyphs().last().unwrap();
        assert_ne!(imported.id(), GlyphId(90));
        assert_eq!(imported.ch(), None);
        assert_eq!(imported.bits(), &[false; 12]);
        let saved = s.state_id();
        s.use_font(source).unwrap();
        assert_eq!(s.state_id(), saved);
    }

    #[test]
    fn unmatched_characters_are_resampled_with_their_original_ids() {
        let mut font = Font::new(2, 2).unwrap();
        font.insert(A, Some('A'), vec![true, false, false, true])
            .unwrap();
        let mut s = Session::new(Document::new(1, 1, font).unwrap());
        s.use_font(Font::new(4, 4).unwrap()).unwrap();
        assert_eq!(s.doc().font.by_char('A'), Some(A));
        assert_eq!(
            s.doc().font.get(A).unwrap().bits(),
            &[
                true, true, false, false, true, true, false, false, false, false, true, true,
                false, false, true, true
            ]
        );
    }

    #[test]
    fn a_strokes_history_size_does_not_grow_with_the_font_sheet() {
        let mut small = session();
        let mut doc = session().into_document();
        for id in 100..2100 {
            doc.font.insert(GlyphId(id), None, vec![true; 12]).unwrap();
        }
        let mut large = Session::new(doc);
        for s in [&mut small, &mut large] {
            s.begin_glyph_stroke(A, 0, 0, true);
            s.drag_glyph_stroke(3, 2);
            s.finish_glyph_stroke();
        }
        assert_eq!(small.history_bytes(), large.history_bytes());
    }

    /// A taller font of other looks: 'A' differs, 'B' is new, no glyph 90.
    fn tall() -> Font {
        let mut font = Font::new(2, 4).unwrap();
        font.insert(GlyphId(1), Some('A'), vec![true; 8]).unwrap();
        font.insert(GlyphId(2), Some('B'), vec![false; 8]).unwrap();
        font
    }

    /// A wider font that lacks 'A': trying it resamples the document's own 'A'.
    fn wide() -> Font {
        let mut font = Font::new(8, 3).unwrap();
        font.insert(GlyphId(1), Some('C'), vec![true; 24]).unwrap();
        font
    }

    #[test]
    fn a_tried_font_shows_on_the_drawing_and_nothing_is_recorded_or_saved() {
        let mut s = session();
        let original = s.doc().clone();
        let state = s.state_id();
        s.take_dirty();
        s.begin_font_trial();
        s.try_font(&tall()).unwrap();
        assert!(s.font_trial());
        assert_eq!((s.doc().font.cell_w(), s.doc().font.cell_h()), (2, 4));
        assert_eq!(s.doc().font.get(A).unwrap().bits(), &[true; 8]);
        assert_eq!(s.take_dirty(), Dirty::All);
        assert_eq!(s.committed_snapshot(), original);
        assert_eq!(
            s.drawing_font(),
            &original.font,
            "what is saved or exported"
        );
        assert_eq!(s.state_id(), state);
        assert!(!s.can_undo());
        s.cancel_font_trial();
        assert_eq!(s.drawing_font(), &s.doc().font);
    }

    #[test]
    fn keeping_a_tried_font_is_one_undo_step_equal_to_using_it() {
        let mut used = session();
        used.use_font(tall()).unwrap();
        let mut s = session();
        let original = s.doc().clone();
        s.begin_font_trial();
        s.try_font(&wide()).unwrap();
        s.try_font(&tall()).unwrap();
        s.finish_font_trial().unwrap();
        assert!(!s.font_trial());
        assert_eq!(s.doc(), used.doc());
        assert_eq!(s.committed_snapshot(), *used.doc());
        s.undo();
        assert_eq!(s.doc(), &original);
        assert!(!s.can_undo());
    }

    #[test]
    fn cancelling_a_trial_gives_the_drawing_its_font_back_and_records_nothing() {
        let mut s = session();
        let original = s.doc().clone();
        let state = s.state_id();
        s.begin_font_trial();
        s.try_font(&tall()).unwrap();
        s.take_dirty();
        s.cancel_font_trial();
        assert!(!s.font_trial());
        assert_eq!(s.doc(), &original);
        assert_eq!(s.state_id(), state);
        assert_eq!(s.take_dirty(), Dirty::All);
        assert!(!s.can_undo());
    }

    #[test]
    fn each_tried_font_starts_from_the_drawings_own_font() {
        let mut direct = session();
        direct.begin_font_trial();
        direct.try_font(&tall()).unwrap();
        let mut s = session();
        s.begin_font_trial();
        s.try_font(&wide()).unwrap();
        assert_eq!(s.doc().font.cell_w(), 8, "the wide font is shown first");
        s.try_font(&tall()).unwrap();
        assert_eq!(s.doc().font, direct.doc().font);
    }

    #[test]
    fn trying_the_drawings_own_font_shows_it_unchanged() {
        let mut s = session();
        let original = s.doc().font.clone();
        s.begin_font_trial();
        s.try_font(&tall()).unwrap();
        s.try_font(&original).unwrap();
        assert_eq!(s.doc().font, original);
        let state = s.state_id();
        s.finish_font_trial().unwrap();
        assert_eq!(s.doc().font, original);
        assert_eq!(
            s.state_id(),
            state,
            "keeping the drawing's own font records nothing"
        );
    }

    #[test]
    fn an_undo_or_an_edit_during_a_trial_first_gives_the_drawing_its_font_back() {
        let mut s = session();
        s.add_glyph(Some('Z')).unwrap();
        let with_z = s.doc().font.clone();
        s.begin_font_trial();
        s.try_font(&tall()).unwrap();
        s.undo();
        assert!(!s.font_trial());
        assert_eq!(
            s.doc().font.by_char('Z'),
            None,
            "the undo reverts the added glyph"
        );
        assert_eq!(s.doc().font.cell_h(), 3, "and the tried font is gone");
        s.redo();
        assert_eq!(s.doc().font, with_z);
        s.begin_font_trial();
        s.try_font(&tall()).unwrap();
        s.pointer_down(0, 0);
        s.pointer_up(0, 0);
        assert!(!s.font_trial());
        assert_eq!(
            s.doc().font,
            with_z,
            "the drawn cell is recorded over the drawing's font"
        );
        s.undo();
        assert_eq!(s.doc().font, with_z);
    }

    #[test]
    fn extreme_pointer_coordinates_are_clipped_and_eraser_interpolates() {
        let mut s = session();
        s.begin_glyph_stroke(A, 0, 1, true);
        s.drag_glyph_stroke(i32::MAX, 1);
        s.finish_glyph_stroke();
        assert_eq!(&s.doc().font.get(A).unwrap().bits()[4..8], &[true; 4]);
        s.begin_glyph_stroke(A, 3, 1, false);
        s.drag_glyph_stroke(i32::MIN, 1);
        s.finish_glyph_stroke();
        assert_eq!(&s.doc().font.get(A).unwrap().bits()[4..8], &[false; 4]);
        s.undo();
        assert_eq!(&s.doc().font.get(A).unwrap().bits()[4..8], &[true; 4]);
    }

    /// A drawing whose font has `#` and `é`, no cell using `é`, and a Replace glyph from `#` to
    /// `é` keyed at frames 0 and 1, then a font with `#` and `e` but no `é`.
    fn effect_on_e_acute() -> (Session, Font) {
        use crate::effects::{Effect, ParamValue};
        const HASH: GlyphId = GlyphId(1);
        const E_ACUTE: GlyphId = GlyphId(2);
        let mut font = Font::new(2, 1).unwrap();
        font.insert(HASH, Some('#'), vec![true, true]).unwrap();
        font.insert(E_ACUTE, Some('é'), vec![true, false]).unwrap();
        let mut s = Session::new(Document::new(3, 1, font).unwrap());
        s.insert_frame(false).unwrap();
        s.set_frame(0);
        s.add_effect(Effect::ReplaceGlyph).unwrap();
        s.set_effect_param(0, 0, ParamValue::Glyph(Some(HASH)))
            .unwrap();
        s.set_effect_param_animated(0, 1, true).unwrap();
        s.set_effect_param(0, 1, ParamValue::Glyph(Some(E_ACUTE)))
            .unwrap();
        s.set_frame(1);
        s.set_effect_param(0, 1, ParamValue::Glyph(Some(E_ACUTE)))
            .unwrap();
        let mut other = Font::new(2, 1).unwrap();
        other
            .insert(GlyphId(1), Some('#'), vec![true, true])
            .unwrap();
        other
            .insert(GlyphId(21), Some('e'), vec![true, false])
            .unwrap();
        (s, other)
    }

    #[test]
    fn a_glyph_only_an_effect_uses_is_reported_lacking() {
        let (mut s, other) = effect_on_e_acute();
        s.begin_font_trial();
        s.try_font(&other).unwrap();
        let lacking: Vec<_> = s
            .lacking_glyphs()
            .unwrap()
            .iter()
            .map(|(&id, &n)| (id, n))
            .collect();
        // Two keys name it; the constant under them is still the default, no glyph.
        assert_eq!(lacking, [(GlyphId(2), 2)]);
    }

    #[test]
    fn replacing_with_the_closest_reaches_the_effects() {
        use crate::effects::ParamValue;
        let (mut s, other) = effect_on_e_acute();
        let before = s.doc().clone();
        s.begin_font_trial();
        s.try_font(&other).unwrap();
        s.set_replace_lacking(true).unwrap();
        s.finish_font_trial().unwrap();
        let e = s.doc().font.by_char('e').unwrap();
        let live = &s.doc().layers()[0].motion.effects[0];
        assert_eq!(live.value_at(1, 0), ParamValue::Glyph(Some(e)));
        assert_eq!(live.value_at(1, 1), ParamValue::Glyph(Some(e)));
        s.doc().validate().unwrap();
        s.undo();
        assert_eq!(*s.doc(), before, "one step");
    }
}
