//! ROLE: The live effects a layer goes through at one frame, its own then its groups', folded
//! into one chain: a table per colour channel over the whole palette and the glyph replacements
//! in order. Every composition (flatten, strata, the cell under the pointer, the canvas) reads a
//! cell through it before posing it: the one evaluation of the live effects (R5b).
//! INVARIANTS: The chain of a stack is the effects applied one after another, those turned off
//! skipped. It makes no colour: every entry of a table is an entry of the palette. An id the
//! palette lacks is left alone, an empty cell stays empty, an absent channel absent. The tables of
//! Hue and Levels are worked out once per transform and palette, in a bounded cache of the
//! process, so that a frame of an animation does not pay for them again.

use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Mutex};

use crate::{Cell, ColorId, Font, GlyphId, Palette};

use super::{Colours, LiveEffect, Transform, computed, prepare_with};

/// A stack of live effects at one frame, ready for the cells.
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    /// What each colour of a glyph becomes, by its id.
    fg: Vec<ColorId>,
    /// What each background becomes, by its id.
    bg: Vec<ColorId>,
    /// The glyphs replaced, in the order of the stack: each pair applies to what the ones before
    /// it made.
    glyphs: Vec<(GlyphId, GlyphId)>,
}

impl Chain {
    /// The chain of `effects`, applied first to last, with this palette and font, at `frame`.
    pub fn of<'a>(
        effects: impl IntoIterator<Item = &'a LiveEffect>,
        frame: usize,
        palette: &Palette,
        font: &Font,
    ) -> Chain {
        let identity: Vec<ColorId> = (0..palette.len()).map(|i| ColorId(i as u32)).collect();
        let mut chain = Chain {
            fg: identity.clone(),
            bg: identity,
            glyphs: Vec::new(),
        };
        let mut print = None;
        for live in effects.into_iter().filter(|live| live.on) {
            let settings = live.settings_at(frame);
            let mut prepared = prepare_with(live.effect, &settings, palette, font, |transform| {
                let print = *print.get_or_insert_with(|| fingerprint(palette));
                Colours::Table(cached(transform, print, palette))
            });
            if prepared.is_identity() {
                continue;
            }
            if let Some(pair) = prepared.glyph {
                chain.glyphs.push(pair);
            }
            if prepared.fg {
                for id in &mut chain.fg {
                    *id = prepared.colour(*id);
                }
            }
            if prepared.bg {
                for id in &mut chain.bg {
                    *id = prepared.colour(*id);
                }
            }
        }
        chain
    }

    /// What the chain makes of `cell`.
    pub fn apply(&self, cell: Cell) -> Cell {
        let mut out = cell;
        if let Some(ink) = &mut out.ink {
            for &(from, to) in &self.glyphs {
                if ink.glyph == from {
                    ink.glyph = to;
                }
            }
            ink.fg = self.fg.get(ink.fg.0 as usize).copied().unwrap_or(ink.fg);
        }
        if let Some(bg) = &mut out.bg {
            *bg = self.bg.get(bg.0 as usize).copied().unwrap_or(*bg);
        }
        out
    }

    /// Whether no cell can change.
    pub fn is_identity(&self) -> bool {
        let same = |table: &[ColorId]| table.iter().enumerate().all(|(i, id)| id.0 as usize == i);
        self.glyphs.iter().all(|(from, to)| from == to) && same(&self.fg) && same(&self.bg)
    }
}

/// The length of a palette and a hash of its colours: what a table of a transform depends on.
type Print = (usize, u64);

fn fingerprint(palette: &Palette) -> Print {
    let mut hasher = DefaultHasher::new();
    palette.colors().hash(&mut hasher);
    (palette.len(), hasher.finish())
}

/// How many tables the cache keeps; the oldest goes first.
const CACHE: usize = 256;

type Tables = VecDeque<((Transform, Print), Arc<[ColorId]>)>;

static TABLES: Mutex<Tables> = Mutex::new(VecDeque::new());

/// The table `transform` makes of `palette`, whose print is `print`: from the cache, or worked out
/// and kept.
fn cached(transform: Transform, print: Print, palette: &Palette) -> Arc<[ColorId]> {
    let key = (transform, print);
    // A poisoned lock only means a panic elsewhere while it was held: the tables stay sound.
    let found = {
        let tables = TABLES.lock().unwrap_or_else(|poison| poison.into_inner());
        tables
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, table)| Arc::clone(table))
    };
    if let Some(table) = found {
        return table;
    }
    let mut colours = computed(transform, palette);
    let table: Arc<[ColorId]> = (0..palette.len())
        .map(|i| colours.colour(ColorId(i as u32)))
        .collect();
    let mut tables = TABLES.lock().unwrap_or_else(|poison| poison.into_inner());
    if tables.len() >= CACHE {
        tables.pop_front();
    }
    tables.push_back((key, Arc::clone(&table)));
    table
}
