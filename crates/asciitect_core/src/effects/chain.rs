//! ROLE: The live effects a layer goes through at one frame, its own then its groups', folded
//! into one chain: the colour steps and the glyph replacements, in order. Every composition
//! (flatten, strata, the cell under the pointer, the canvas) reads a cell through it before
//! posing it: the one evaluation of the live effects (R5b).
//! INVARIANTS: The chain of a stack is the effects applied one after another, those turned off
//! skipped. It makes no colour: every colour it gives is an entry of the palette. An id the
//! palette lacks is left alone, an empty cell stays empty, an absent channel absent. The colours
//! Hue and Levels make are worked out lazily, one entry the first time a cell asks for it, in a
//! table per transform and palette kept in a bounded cache of the process: a frame of an
//! animation pays only for the entries its cells use, never for the whole palette squared.

use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use crate::nearest::Nearest;
use crate::{Cell, ColorId, Font, GlyphId, Palette, Rgb};

use super::{Colours, LiveEffect, Transform, made_of, prepare_with};

/// A stack of live effects at one frame, ready for the cells.
#[derive(Clone, Debug, PartialEq)]
pub struct Chain {
    /// The effects that change colours, in the order of the stack.
    steps: Vec<Step>,
    /// The glyphs replaced, in the order of the stack: each pair applies to what the ones before
    /// it made.
    glyphs: Vec<(GlyphId, GlyphId)>,
}

/// One effect of a chain that changes colours.
#[derive(Clone, Debug, PartialEq)]
struct Step {
    colours: Colours,
    /// Whether the colours of the glyphs change.
    fg: bool,
    /// Whether the backgrounds change.
    bg: bool,
}

#[cfg(any(test, feature = "testing"))]
thread_local! {
    static BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many chains this thread has built: what a test counts to keep a composition from
/// building them per cell.
#[cfg(any(test, feature = "testing"))]
pub fn chain_builds() -> usize {
    BUILDS.with(std::cell::Cell::get)
}

impl Chain {
    /// The chain of `effects`, applied first to last, with this palette and font, at `frame`.
    /// It costs a lookup per effect; build it once per layer and frame, not per cell.
    pub fn of<'a>(
        effects: impl IntoIterator<Item = &'a LiveEffect>,
        frame: usize,
        palette: &Palette,
        font: &Font,
    ) -> Chain {
        #[cfg(any(test, feature = "testing"))]
        BUILDS.with(|builds| builds.set(builds.get() + 1));
        let mut chain = Chain {
            steps: Vec::new(),
            glyphs: Vec::new(),
        };
        let mut print = None;
        for live in effects.into_iter().filter(|live| live.on) {
            let settings = live.settings_at(frame);
            let prepared = prepare_with(live.effect, &settings, palette, font, |transform| {
                let print = *print.get_or_insert_with(|| fingerprint(palette));
                Colours::Table(cached(transform, print, palette))
            });
            if prepared.is_identity() {
                continue;
            }
            if let Some(pair) = prepared.glyph {
                chain.glyphs.push(pair);
            }
            if (prepared.fg || prepared.bg) && prepared.colours != Colours::Same {
                chain.steps.push(Step {
                    colours: prepared.colours,
                    fg: prepared.fg,
                    bg: prepared.bg,
                });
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
        }
        for step in &self.steps {
            if step.fg
                && let Some(ink) = &mut out.ink
            {
                ink.fg = step.colours.colour_shared(ink.fg);
            }
            if step.bg
                && let Some(bg) = &mut out.bg
            {
                *bg = step.colours.colour_shared(*bg);
            }
        }
        out
    }

    /// Whether no cell can change: no effect changes a colour, and each glyph replaced is
    /// replaced by itself.
    pub fn is_identity(&self) -> bool {
        self.steps.is_empty() && self.glyphs.iter().all(|(from, to)| from == to)
    }
}

/// What a transform makes of the colours of one palette, each entry worked out the first time a
/// cell asks for it and kept for every chain that shares the table.
#[derive(Debug)]
pub(super) struct Table {
    transform: Transform,
    print: Print,
    palette: Arc<Measured>,
    /// The entry made of each entry, `UNKNOWN` until asked for.
    made: Vec<AtomicU32>,
}

/// An entry of `Table::made` not worked out yet: no palette holds `u32::MAX + 1` entries.
const UNKNOWN: u32 = u32::MAX;

/// The colours of a palette and their OKLab, measured once for the tables of all transforms.
#[derive(Debug)]
struct Measured {
    rgb: Vec<Rgb>,
    nearest: Nearest,
}

impl Table {
    /// The entry the transform makes of entry `id`; an id the palette lacks is left alone.
    pub(super) fn colour(&self, id: ColorId) -> ColorId {
        let at = id.0 as usize;
        let (Some(&source), Some(slot)) = (self.palette.rgb.get(at), self.made.get(at)) else {
            return id;
        };
        let known = slot.load(Ordering::Relaxed);
        if known != UNKNOWN {
            return ColorId(known);
        }
        // Two threads may both work it out: they find the same entry.
        let found = made_of(self.transform, &self.palette.nearest, id, source);
        slot.store(found.0, Ordering::Relaxed);
        found
    }

    /// How many entries have been worked out.
    #[cfg(test)]
    fn worked_out(&self) -> usize {
        self.made
            .iter()
            .filter(|slot| slot.load(Ordering::Relaxed) != UNKNOWN)
            .count()
    }
}

/// Two tables are the same when they are of the same transform and palette, whatever they have
/// worked out so far.
impl PartialEq for Table {
    fn eq(&self, other: &Self) -> bool {
        (self.transform, self.print) == (other.transform, other.print)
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

/// How many entries the tables of the cache hold together at most (4 bytes each): a palette of
/// many colours keeps fewer tables.
const CACHE_ENTRIES: usize = 1 << 22;

static TABLES: Mutex<VecDeque<Arc<Table>>> = Mutex::new(VecDeque::new());

/// The table `transform` makes of `palette`, whose print is `print`: from the cache, or a new one
/// with nothing worked out yet, kept.
fn cached(transform: Transform, print: Print, palette: &Palette) -> Arc<Table> {
    // A poisoned lock only means a panic elsewhere while it was held: the tables stay sound.
    let mut tables = TABLES.lock().unwrap_or_else(|poison| poison.into_inner());
    if let Some(table) = tables
        .iter()
        .find(|table| (table.transform, table.print) == (transform, print))
    {
        return Arc::clone(table);
    }
    let measured = tables
        .iter()
        .find(|table| table.print == print)
        .map(|table| Arc::clone(&table.palette))
        .unwrap_or_else(|| {
            Arc::new(Measured {
                rgb: palette.colors().to_vec(),
                nearest: Nearest::new(palette),
            })
        });
    let table = Arc::new(Table {
        transform,
        print,
        made: (0..measured.rgb.len())
            .map(|_| AtomicU32::new(UNKNOWN))
            .collect(),
        palette: measured,
    });
    tables.push_back(Arc::clone(&table));
    let mut held: usize = tables.iter().map(|table| table.made.len()).sum();
    while tables.len() > CACHE || (held > CACHE_ENTRIES && tables.len() > 1) {
        if let Some(gone) = tables.pop_front() {
            held -= gone.made.len();
        }
    }
    table
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::{Effect, ParamValue};

    /// A palette of `n` greys and colours, every entry its own.
    fn palette(n: u32) -> Palette {
        Palette::from_colors(
            (0..n)
                .map(|i| Rgb::new((i % 256) as u8, ((i / 256) * 16 % 256) as u8, (i * 7) as u8))
                .collect(),
        )
    }

    #[test]
    fn a_hue_works_out_only_the_entries_the_cells_use() {
        // A palette of 65536 entries: a table worked out whole would take each entry's nearest
        // among all the others, four billion distances, every time the hue moves.
        let palette = palette(1 << 16);
        let font = Font::new(1, 1).unwrap();
        let mut hue = LiveEffect::new(Effect::Hue);
        assert!(hue.set(0, None, ParamValue::Number(37)));
        let cell = Cell {
            ink: Some(crate::Ink {
                glyph: GlyphId(0),
                fg: ColorId(1000),
            }),
            bg: Some(ColorId(2000)),
        };
        let started = std::time::Instant::now();
        let chain = Chain::of([&hue], 0, &palette, &font);
        let made = chain.apply(cell);
        assert_eq!(chain.apply(cell), made, "the same, read back");
        let [
            Step {
                colours: Colours::Table(table),
                ..
            },
        ] = chain.steps.as_slice()
        else {
            panic!("a hue is one step of a table: {chain:?}")
        };
        assert_eq!(
            table.worked_out(),
            2,
            "the glyph's colour and the background's"
        );
        assert!(
            started.elapsed() < std::time::Duration::from_secs(1),
            "{:?}",
            started.elapsed()
        );
        let shared = Chain::of([&hue], 5, &palette, &font);
        assert_eq!(shared, chain, "the next frame shares the table");
    }

    #[test]
    fn a_chain_gives_what_the_effects_give_one_after_another() {
        let palette = palette(40);
        let font = Font::new(1, 1).unwrap();
        let mut hue = LiveEffect::new(Effect::Hue);
        assert!(hue.set(0, None, ParamValue::Number(120)));
        let mut levels = LiveEffect::new(Effect::Levels);
        assert!(levels.set(0, None, ParamValue::Number(60)));
        let chain = Chain::of([&hue, &levels], 0, &palette, &font);
        for id in 0..40 {
            let cell = Cell {
                ink: Some(crate::Ink {
                    glyph: GlyphId(0),
                    fg: ColorId(id),
                }),
                bg: Some(ColorId(39 - id)),
            };
            let one_after_another = |cell| {
                let mut one =
                    super::super::prepare(hue.effect, &hue.settings_at(0), &palette, &font);
                let mut two =
                    super::super::prepare(levels.effect, &levels.settings_at(0), &palette, &font);
                two.apply(one.apply(cell))
            };
            assert_eq!(chain.apply(cell), one_after_another(cell), "{id}");
        }
    }
}
