//! ROLE: Big letters in the Text tool: a click with a variant of big letters anchors them, the
//! lines they make float there while they are typed, and Place turns them into a paste.
//! INVARIANTS: Until Place, nothing of the document or of its history changes: the preview is a
//! floating paste that Cancel drops, and a free glyph color joins the palette only at Place. The
//! corner of the lines stays at the click, their blank rows and columns included, so that letters
//! already shown never move as others are typed.

use super::selection::lost_notice;
use super::*;
use crate::{Palette, big_pixels, read_text_art};
use std::borrow::Cow;

/// What lights the pixels of big pixels when no character was chosen, or the font lacks it:
/// the full block, else the hash.
const DEFAULT_INKS: [char; 2] = ['█', '#'];

impl Session {
    /// The variant of the Text tool.
    pub fn text_shape(&self) -> TextShape {
        self.text_shape
    }

    /// Makes `shape` the variant of the Text tool. Big letters being typed are given up, and so
    /// is the text cursor. Not an edit, not saved.
    pub fn set_text_shape(&mut self, shape: TextShape) {
        if shape == self.text_shape {
            return;
        }
        self.cancel_big_text();
        self.end_text();
        self.text_shape = shape;
    }

    /// The character chosen for the lit pixels of big pixels, kept even while the drawing's font
    /// lacks it; `None` for the default.
    pub fn chosen_pixel_ink(&self) -> Option<char> {
        self.pixel_ink
    }

    /// Chooses the character of the lit pixels of big pixels; `None` goes back to the default.
    pub fn set_pixel_ink(&mut self, ink: Option<char>) {
        self.pixel_ink = ink;
    }

    /// The character that lights the pixels of big pixels: the one chosen while the drawing's
    /// font has it, else the full block, else the hash.
    pub fn pixel_ink(&self) -> char {
        let font = self.drawing_font();
        self.pixel_ink
            .into_iter()
            .chain(DEFAULT_INKS)
            .find(|&ch| font.by_char(ch).is_some())
            .unwrap_or(DEFAULT_INKS[1])
    }

    /// The lines of `text` in big pixels of the drawing's font, in the cells of the drawing.
    pub fn big_pixel_lines(&self, text: &str) -> Vec<String> {
        big_pixels(
            self.drawing_font(),
            self.doc.geometry(),
            text,
            self.pixel_ink(),
        )
    }

    /// The cell where big letters are being typed, from the click until they are placed or
    /// given up.
    pub fn big_text_at(&self) -> Option<(i32, i32)> {
        self.big_text
    }

    /// Anchors big letters at `point`, the click of the Text tool in a variant of big letters:
    /// `None` (outside the drawing) anchors nothing. A locked layer refuses.
    pub(super) fn anchor_big_text(&mut self, point: Option<(i32, i32)>) {
        self.cancel_big_text();
        let Some(point) = point else {
            return;
        };
        if self.locked() {
            self.refuse(Refused::LayerLocked);
            return;
        }
        self.big_text = Some(point);
    }

    /// Shows `lines` floating at the anchor of the big letters, in the glyph color of the brush,
    /// a space leaving the drawing seen through, in place of the lines shown before. What the
    /// drawing's font lacks and what passes the largest canvas are said as for a pasted text.
    /// Nothing happens without an anchor.
    pub fn preview_big_text(&mut self, lines: &[String]) {
        let Some(at) = self.big_text else {
            return;
        };
        let art = read_text_art(&lines.join("\n"), &self.doc.font, self.brush.fg);
        self.paste_notice = lost_notice(&art);
        let corner = (
            at.0.saturating_add(art.left as i32),
            at.1.saturating_add(art.top as i32),
        );
        let clip = Clip::of_text(art, &self.doc.font);
        self.float_preview(clip, corner);
    }

    /// The colors the floating cells of `selection_preview_at` refer to: the drawing's, and the
    /// free glyph color of big letters being typed, which joins the palette only at Place.
    pub fn selection_preview_palette(&self) -> Cow<'_, Palette> {
        match self.pending_big_ink() {
            Some((_, rgb)) => {
                let mut palette = self.doc.palette.clone();
                palette.push(rgb);
                Cow::Owned(palette)
            }
            None => Cow::Borrowed(&self.doc.palette),
        }
    }

    /// `cell` of the floating big letters as the preview shows it: in the free glyph color, by
    /// the id Place will give it, while the color is not in the palette yet.
    pub(super) fn shown_big_ink(&self, mut cell: Cell) -> Cell {
        if let (Some((id, _)), Some(ink)) = (self.pending_big_ink(), &mut cell.ink) {
            ink.fg = id;
        }
        cell
    }

    /// The free glyph color of the big letters floating, with the id Place will give it: the
    /// next of the palette.
    fn pending_big_ink(&self) -> Option<(ColorId, Rgb)> {
        let rgb = self
            .free_fg
            .filter(|_| self.big_text.is_some() && self.floating.is_some())?;
        Some((ColorId(self.doc.palette.len() as u32), rgb))
    }

    /// Makes the big letters shown a paste that floats, to move and set down as one: the tool
    /// becomes Select, and a free glyph color joins the palette. Without letters shown, it only
    /// gives the anchor up.
    pub fn place_big_text(&mut self) {
        if self.big_text.take().is_none() || self.floating.is_none() {
            return;
        }
        self.resolve_free_colors(true, false);
        self.paint_floating_glyphs(self.brush.fg);
        self.tool = Tool::Select;
    }

    /// Gives the big letters up: what floated goes, with its notice, and the drawing and its
    /// history are as they were before the click.
    pub fn cancel_big_text(&mut self) {
        if self.big_text.take().is_none() {
            return;
        }
        if self.floating.is_some() {
            self.float_preview(None, (0, 0));
        }
        self.paste_notice = None;
    }
}
