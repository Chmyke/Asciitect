//! Live glyph strokes, independent variants and document-safe font replacement.

use std::collections::{BTreeMap, BTreeSet};

use crate::op::glyph_dirty;
use crate::{Dirty, Font, FontError, Glyph, GlyphId, Op, line_cells};

use super::{Gesture, Session, clamp};

/// Glyphs of a target font found by what they look like: the character they stand for (or none)
/// and their drawing, both exactly.
///
/// ROLE: the one place that says when a glyph already exists in a font. Replacing the font
/// (`Session::use_font`) and pasting cells copied under another font (`Clip::remap_font`) both
/// resample a glyph of the other font to the cell size of the target (`Font::resampled_bits`) and
/// ask this index which target glyph looks like it. WHY it stops there: what each does with the
/// answer differs on purpose. A paste reuses the first match every time (`first`); a replacement
/// lets each match answer once (`take_last`).
pub(super) struct GlyphIndex<'a>(BTreeMap<Option<char>, BTreeMap<&'a [bool], Vec<GlyphId>>>);

impl<'a> GlyphIndex<'a> {
    /// Indexes `glyphs`, which must come from the target font so that their drawings are already
    /// at its cell size. Glyphs that look alike are kept in the order given.
    pub(super) fn new(glyphs: impl IntoIterator<Item = &'a Glyph>) -> Self {
        let mut index: BTreeMap<_, BTreeMap<_, Vec<GlyphId>>> = BTreeMap::new();
        for glyph in glyphs {
            index
                .entry(glyph.ch())
                .or_default()
                .entry(glyph.bits())
                .or_default()
                .push(glyph.id());
        }
        Self(index)
    }

    /// The first indexed glyph standing for `ch` and drawn as `bits`. It answers the same every
    /// time.
    pub(super) fn first(&self, ch: Option<char>, bits: &[bool]) -> Option<GlyphId> {
        self.0.get(&ch)?.get(bits)?.first().copied()
    }

    /// The last indexed glyph standing for `ch` and drawn as `bits` that no earlier call took,
    /// which it takes: each glyph answers once. Taking the last leaves the earlier equal ones
    /// untaken, which the caller then finds in their own order.
    pub(super) fn take_last(&mut self, ch: Option<char>, bits: &[bool]) -> Option<GlyphId> {
        self.0.get_mut(&ch)?.get_mut(bits)?.pop()
    }
}

pub(super) struct GlyphStroke {
    id: GlyphId,
    last: (i32, i32),
    ink: bool,
    /// The cells that show the glyph, priced once when the stroke begins. No edit can change a
    /// cell during a stroke: a pointer press and every other editing call end it first
    /// (`finish_glyph_stroke`, `begin_gesture`), and a committed edit does too (`one_step`).
    footprint: Dirty,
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
    pub fn use_font(&mut self, font: Font) -> Result<(), FontError> {
        if self.doc.font == font {
            self.prepare_font_edit();
            return Ok(());
        }
        let old = &self.doc.font;
        let mut replacement = Font::new(font.cell_w(), font.cell_h())?;
        let mut used = BTreeSet::new();
        // Only the incoming anonymous glyphs are matched by their drawing; a named one is matched
        // by its character, below.
        let mut custom = GlyphIndex::new(font.glyphs().iter().filter(|glyph| glyph.ch().is_none()));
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
                && let Some(id) = custom.take_last(None, &bits)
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
        self.prepare_font_edit();
        self.commit(Op::ReplaceFont { font: replacement });
        self.validate_brush_glyph();
        Ok(())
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
    use super::GlyphIndex;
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

    /// A one-row font whose glyphs are listed as (id, character, drawing), in sheet order.
    fn font_of(glyphs: &[(u32, Option<char>, [bool; 2])]) -> Font {
        let mut font = Font::new(2, 1).unwrap();
        for &(id, ch, bits) in glyphs {
            font.insert(GlyphId(id), ch, bits.to_vec()).unwrap();
        }
        font
    }

    #[test]
    fn the_glyph_index_tells_glyphs_apart_by_character_and_by_drawing() {
        let font = font_of(&[
            (4, Some('a'), [true, false]),
            (2, Some('a'), [true, false]),
            (9, Some('b'), [true, false]),
            (6, None, [true, false]),
            (3, Some('a'), [false, true]),
        ]);
        let index = GlyphIndex::new(font.glyphs());
        assert_eq!(
            index.first(Some('a'), &[true, false]),
            Some(GlyphId(4)),
            "the first in sheet order, not the lowest id"
        );
        assert_eq!(index.first(Some('b'), &[true, false]), Some(GlyphId(9)));
        assert_eq!(index.first(None, &[true, false]), Some(GlyphId(6)));
        assert_eq!(index.first(Some('a'), &[false, true]), Some(GlyphId(3)));
        assert_eq!(index.first(Some('a'), &[true, true]), None);
        assert_eq!(index.first(Some('c'), &[true, false]), None);
        assert_eq!(index.first(None, &[false, true]), None);
        assert_eq!(
            index.first(Some('a'), &[true, false]),
            Some(GlyphId(4)),
            "asking again changes nothing"
        );
    }

    #[test]
    fn the_glyph_index_lets_each_glyph_answer_once_from_the_last() {
        let font = font_of(&[
            (4, None, [true, false]),
            (2, None, [true, false]),
            (9, None, [true, false]),
            (3, None, [false, true]),
        ]);
        let mut index = GlyphIndex::new(font.glyphs());
        let alike = |index: &mut GlyphIndex| index.take_last(None, &[true, false]);
        assert_eq!(alike(&mut index), Some(GlyphId(9)));
        assert_eq!(alike(&mut index), Some(GlyphId(2)));
        assert_eq!(index.first(None, &[true, false]), Some(GlyphId(4)));
        assert_eq!(alike(&mut index), Some(GlyphId(4)));
        assert_eq!(alike(&mut index), None);
        assert_eq!(index.first(None, &[true, false]), None);
        assert_eq!(index.take_last(None, &[false, true]), Some(GlyphId(3)));
        assert_eq!(index.take_last(Some('a'), &[false, true]), None);
    }

    #[test]
    fn the_glyph_index_holds_only_the_glyphs_it_is_given() {
        let font = font_of(&[(1, Some('a'), [true, false]), (2, None, [true, false])]);
        let anonymous = GlyphIndex::new(font.glyphs().iter().filter(|glyph| glyph.ch().is_none()));
        assert_eq!(anonymous.first(Some('a'), &[true, false]), None);
        assert_eq!(anonymous.first(None, &[true, false]), Some(GlyphId(2)));
    }
}
