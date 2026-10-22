//! ROLE: The output stage: selections become grids of core cells, and the colours they use
//! become the entries to add to the palette of the drawing.
//! INVARIANTS: One grid per selection, of its size. Every cell a selection leaves empty is
//! `Cell::EMPTY`; every other cell has a background (`bg: Some(_)`), and an ink only when its
//! shade has a glyph. A colour of the conversion that the palette of the drawing already holds
//! (the same `Rgb`) is the palette entry, the first of them if it holds it twice; a colour that
//! is used and absent is appended, in the order of the conversion's colours, once however many
//! places of the conversion have it: so a conversion never appends more entries than it has
//! colours, whatever the number of its selections. All the selections of one call share the
//! same appended colours, so that the images of an animation share one palette.

use std::collections::BTreeMap;

use asciitect_core::{Cell, ColorId, Grid, Ink, Rgb};

use crate::colours::Colours;
use crate::select::{Selection, Shade};

/// What applying a conversion writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converted {
    /// The colours to append to the palette of the drawing, in order: `ColorId`s from
    /// `palette.len()` on name them.
    pub colors: Vec<Rgb>,
    /// One grid per selection, in the order of the selections.
    pub grids: Vec<Grid>,
}

/// The grids of `selections`, whose shades name places of `colours`. A colour of `colours` that
/// some cell uses and that `palette` lacks is appended after `palette`, in the order of
/// `colours`; one that `palette` holds is that entry.
///
/// A cell whose shade names a place beyond `colours` (the selection was made against other
/// colours) is left empty rather than guessed at.
///
/// WHY: only the used colours are appended (spec 7, point 6): a conversion that asked for 32
/// colours and drew with 20 adds 20 at most, and none the drawing has. The used ones are found
/// first, over every selection, so that the images of an animation share their entries.
pub fn converted(selections: &[&Selection], colours: &Colours, palette: &[Rgb]) -> Converted {
    let (colors, ids) = appended(selections, colours, palette);
    let grids = selections
        .iter()
        .map(|selection| {
            let mut grid = Grid::new(selection.cols(), selection.rows());
            for y in 0..selection.rows() {
                for x in 0..selection.cols() {
                    let cell = selection
                        .shade(x, y)
                        .and_then(|shade| cell_of(shade, &ids))
                        .unwrap_or(Cell::EMPTY);
                    grid.set(x as i32, y as i32, cell);
                }
            }
            grid
        })
        .collect();
    Converted { colors, grids }
}

/// The colours `converted` would append to `palette` for `selections`, without making their
/// grids: what a conversion of many frames adds, told before it is applied.
pub fn appended_colours(selections: &[&Selection], colours: &Colours, palette: &[Rgb]) -> Vec<Rgb> {
    appended(selections, colours, palette).0
}

/// The colours to append to `palette` for `selections`, and the entry of each place of
/// `colours` (`None` for a place no cell uses).
fn appended(
    selections: &[&Selection],
    colours: &Colours,
    palette: &[Rgb],
) -> (Vec<Rgb>, Vec<Option<ColorId>>) {
    let used = used_places(selections, colours.len());

    let mut known: BTreeMap<u32, u32> = BTreeMap::new();
    for (index, &colour) in palette.iter().enumerate() {
        // The first entry of a colour is the one that stays.
        known.entry(packed(colour)).or_insert(index as u32);
    }
    let mut colors = Vec::new();
    let mut ids: Vec<Option<ColorId>> = Vec::with_capacity(colours.len());
    for (&colour, &used) in colours.rgb().iter().zip(&used) {
        if !used {
            ids.push(None);
            continue;
        }
        let next = (palette.len() + colors.len()) as u32;
        let id = *known.entry(packed(colour)).or_insert(next);
        if id == next {
            colors.push(colour);
        }
        ids.push(Some(ColorId(id)));
    }
    (colors, ids)
}

/// Which of `count` places some cell of some selection draws with: the background of every
/// shade, and the ink of those that have a glyph. A shade that names a place beyond `count`
/// uses none, since its cell is left empty.
fn used_places(selections: &[&Selection], count: usize) -> Vec<bool> {
    let mut used = vec![false; count];
    for selection in selections {
        for y in 0..selection.rows() {
            for x in 0..selection.cols() {
                let Some(shade) = selection.shade(x, y) else {
                    continue;
                };
                if !fits(shade, count) {
                    continue;
                }
                used[usize::from(shade.bg)] = true;
                if shade.glyph.is_some() {
                    used[usize::from(shade.fg)] = true;
                }
            }
        }
    }
    used
}

/// Whether every colour `shade` draws with is among `count` places.
fn fits(shade: Shade, count: usize) -> bool {
    usize::from(shade.bg) < count && (shade.glyph.is_none() || usize::from(shade.fg) < count)
}

/// The cell for `shade`, its places turned into ids by `ids`; `None` when one of them is not
/// an entry.
fn cell_of(shade: Shade, ids: &[Option<ColorId>]) -> Option<Cell> {
    let id = |place: u16| ids.get(usize::from(place)).copied().flatten();
    let bg = id(shade.bg)?;
    let ink = match shade.glyph {
        Some(glyph) => Some(Ink {
            glyph,
            fg: id(shade.fg)?,
        }),
        None => None,
    };
    Some(Cell { ink, bg: Some(bg) })
}

/// A colour as one number, the key of the search of the palette.
///
/// WHY: `Rgb` is not ordered, and no hash table may be used (an iteration order must never
/// depend on a random seed); a number keys a `BTreeMap`.
fn packed(colour: Rgb) -> u32 {
    u32::from(colour.r) << 16 | u32::from(colour.g) << 8 | u32::from(colour.b)
}

#[cfg(test)]
mod tests {
    use asciitect_core::GlyphId;

    use super::*;
    use crate::select::fixtures::{random_ranked, ranked_of_shades, shade};
    use crate::select::{Choices, GlyphChoices, select};
    use crate::testing::vga_8x16;

    fn rgb(r: u8, g: u8, b: u8) -> Rgb {
        Rgb::new(r, g, b)
    }

    fn selection(cols: u32, rows: u32, colours: usize, shades: &[Option<Shade>]) -> Selection {
        select(
            &ranked_of_shades(cols, rows, colours, shades),
            &Choices {
                glyphs: &GlyphChoices::default(),
                rules: &[],
                variants: 0,
                seed: 0,
            },
        )
    }

    #[test]
    fn converted_appends_only_the_colours_used_and_missing() {
        // Five colours from the image, by lightness: black, a red, a grey, white, a blue.
        let (black, red, grey, white, blue) = (
            rgb(0, 0, 0),
            rgb(200, 30, 30),
            rgb(128, 128, 128),
            rgb(255, 255, 255),
            rgb(30, 30, 200),
        );
        let colours = Colours::drawing(&[black, red, grey, white, blue]);
        // The drawing already has the grey and the white, at 2 and 5; it has a colour that is
        // not in the conversion at 0.
        let palette = [
            rgb(9, 9, 9),
            rgb(1, 2, 3),
            white,
            rgb(7, 7, 7),
            rgb(8, 8, 8),
            grey,
        ];
        // The cells use black (as a background and as an ink), the red, the grey and the white;
        // the blue is not used.
        let sel = selection(
            3,
            1,
            5,
            &[
                Some(shade(1, 0, 3)),
                Some(shade(2, 1, 2)),
                Some(Shade::flat(2)),
            ],
        );
        let out = converted(&[&sel], &colours, &palette);
        assert_eq!(
            out.colors,
            [black, red],
            "used and missing, in the order of the colours"
        );
        assert_eq!(
            appended_colours(&[&sel], &colours, &palette),
            out.colors,
            "told without the grids"
        );
        assert_eq!(out.grids.len(), 1);
        let grid = &out.grids[0];
        // black is appended at 6, red at 7, the grey is entry 5 and the white entry 2.
        assert_eq!(
            grid.get(0, 0),
            Some(Cell {
                ink: Some(Ink {
                    glyph: GlyphId(1),
                    fg: ColorId(6)
                }),
                bg: Some(ColorId(2)),
            })
        );
        assert_eq!(
            grid.get(1, 0),
            Some(Cell {
                ink: Some(Ink {
                    glyph: GlyphId(2),
                    fg: ColorId(7)
                }),
                bg: Some(ColorId(5)),
            })
        );
        assert_eq!(
            grid.get(2, 0),
            Some(Cell {
                ink: None,
                bg: Some(ColorId(5)),
            }),
            "a flat has a background and no ink"
        );
    }

    #[test]
    fn nothing_is_appended_when_the_drawing_has_every_colour_and_ids_are_its_entries() {
        let palette = [rgb(10, 20, 30), rgb(40, 50, 60), rgb(70, 80, 90)];
        let colours = Colours::drawing(&palette);
        let sel = selection(2, 1, 3, &[Some(shade(5, 2, 0)), Some(Shade::flat(1))]);
        let out = converted(&[&sel], &colours, &palette);
        assert!(out.colors.is_empty());
        assert_eq!(
            out.grids[0].get(0, 0).and_then(|cell| cell.bg),
            Some(ColorId(0))
        );
        assert_eq!(
            out.grids[0]
                .get(0, 0)
                .and_then(|cell| cell.ink)
                .map(|ink| ink.fg),
            Some(ColorId(2))
        );
        assert_eq!(
            out.grids[0].get(1, 0).and_then(|cell| cell.bg),
            Some(ColorId(1))
        );
    }

    #[test]
    fn a_colour_is_appended_once_however_many_places_or_images_have_it() {
        // Places 0 and 2 are the same colour; the drawing's palette holds a colour twice.
        let (a, b, c) = (rgb(5, 5, 5), rgb(100, 0, 0), rgb(0, 0, 100));
        let colours = Colours::drawing(&[a, b, a, c]);
        let palette = [c, rgb(1, 1, 1), c];
        let first = selection(2, 1, 4, &[Some(Shade::flat(0)), Some(shade(1, 3, 2))]);
        let second = selection(1, 2, 4, &[Some(shade(2, 1, 3)), Some(Shade::flat(2))]);
        let out = converted(&[&first, &second], &colours, &palette);
        // a (places 0 and 2) at 3, b at 4, c is the first entry of the palette that has it.
        assert_eq!(out.colors, [a, b]);
        assert_eq!(out.grids.len(), 2);
        assert_eq!((out.grids[1].cols(), out.grids[1].rows()), (1, 2));
        let bg = |grid: usize, x: i32, y: i32| out.grids[grid].get(x, y).and_then(|cell| cell.bg);
        assert_eq!(bg(0, 0, 0), Some(ColorId(3)));
        assert_eq!(
            bg(0, 1, 0),
            Some(ColorId(3)),
            "place 2 is the very colour of place 0"
        );
        assert_eq!(
            bg(1, 0, 0),
            Some(ColorId(0)),
            "c is the first entry that holds it"
        );
        assert_eq!(
            bg(1, 0, 1),
            Some(ColorId(3)),
            "both images share their entries"
        );
        let ink = |grid: usize, x: i32, y: i32| {
            out.grids[grid]
                .get(x, y)
                .and_then(|cell| cell.ink)
                .map(|ink| ink.fg)
        };
        assert_eq!(ink(0, 1, 0), Some(ColorId(0)), "place 3 is c");
        assert_eq!(ink(1, 0, 0), Some(ColorId(4)), "place 1 is b");
    }

    #[test]
    fn a_colour_only_the_ink_of_a_flat_would_name_is_not_used() {
        // A flat has no ink: its `fg` is the background, which is what is used.
        let palette = [rgb(1, 1, 1), rgb(2, 2, 2), rgb(3, 3, 3)];
        let colours = Colours::drawing(&palette);
        let sel = selection(1, 1, 3, &[Some(Shade::flat(2))]);
        let out = converted(&[&sel], &colours, &[]);
        assert_eq!(out.colors, [rgb(3, 3, 3)]);
        assert_eq!(
            out.grids[0].get(0, 0).and_then(|cell| cell.bg),
            Some(ColorId(0))
        );
    }

    #[test]
    fn every_filled_cell_has_a_background() {
        // A made-up ranking, with variants and a ban in the way.
        let ranked = random_ranked(16, 10, 6, 5);
        let palette: Vec<Rgb> = (0..6).map(|i| rgb(i * 40, 255 - i * 40, i * 20)).collect();
        let colours = Colours::drawing(&palette);
        let mut glyphs = GlyphChoices::default();
        glyphs.ban(GlyphId(2));
        let sel = select(
            &ranked,
            &Choices {
                glyphs: &glyphs,
                rules: &[],
                variants: 60,
                seed: 3,
            },
        );
        let out = converted(&[&sel], &colours, &palette[..2]);
        let grid = &out.grids[0];
        let mut filled = 0;
        for y in 0..10 {
            for x in 0..16 {
                let cell = grid.get(x, y).expect("inside the grid");
                if ranked.candidates(x as u32, y as u32).is_empty() {
                    assert!(cell.is_empty(), "cell ({x}, {y}) is covered by nothing");
                } else {
                    filled += 1;
                    assert!(cell.bg.is_some(), "cell ({x}, {y}) has no background");
                    if let Some(ink) = cell.ink {
                        assert_ne!(ink.glyph, GlyphId(2), "a banned glyph came through");
                    }
                }
            }
        }
        assert!(filled > 100, "{filled} cells are filled");
        // The palette gets at most the six colours, and only the four it lacks.
        assert!(out.colors.len() <= 4);
    }

    #[test]
    fn every_filled_cell_of_a_real_ranking_has_a_background() {
        // A picture of 4 by 2 cells of the real font whose right half is transparent: two
        // columns of empty cells, and a gradient on the left.
        let font = vga_8x16();
        let mut rgba = Vec::new();
        for y in 0..32_u32 {
            for x in 0..32_u32 {
                let level = (x * 8 + y * 2) as u8;
                rgba.extend_from_slice(&[level, level, level, if x < 16 { 255 } else { 0 }]);
            }
        }
        let source = crate::Source {
            width: 32,
            height: 32,
            rgba: rgba.into(),
        };
        let palette = [rgb(0, 0, 0), rgb(120, 120, 120), rgb(255, 255, 255)];
        let colours = Colours::drawing(&palette);
        let cells = crate::testing::rank_picture(
            &source,
            &font,
            asciitect_core::CellShape::Native,
            &colours,
            50,
        );
        assert_eq!(cells.len(), 8);
        let ranked = crate::select::Ranked::new(4, 2, colours.len(), cells);
        let sel = select(
            &ranked,
            &Choices {
                glyphs: &GlyphChoices::default(),
                rules: &[],
                variants: 0,
                seed: 0,
            },
        );
        let out = converted(&[&sel], &colours, &palette);
        assert!(
            out.colors.is_empty(),
            "the colours are the palette of the drawing"
        );
        for y in 0..2 {
            for x in 0..4 {
                let cell = out.grids[0].get(x, y).expect("inside the grid");
                if x < 2 {
                    assert!(cell.bg.is_some(), "cell ({x}, {y}) has no background");
                } else {
                    assert!(cell.is_empty(), "cell ({x}, {y}) is transparent");
                }
            }
        }
    }

    #[test]
    fn a_shade_beyond_the_colours_leaves_its_cell_empty() {
        // A selection made against four colours, written against two.
        let sel = selection(
            3,
            1,
            4,
            &[
                Some(shade(1, 0, 3)),
                Some(shade(2, 3, 1)),
                Some(shade(3, 1, 0)),
            ],
        );
        let colours = Colours::drawing(&[rgb(0, 0, 0), rgb(255, 255, 255)]);
        let out = converted(&[&sel], &colours, &[]);
        let grid = &out.grids[0];
        assert!(
            grid.get(0, 0).is_some_and(Cell::is_empty),
            "its background is beyond"
        );
        assert!(
            grid.get(1, 0).is_some_and(Cell::is_empty),
            "its ink is beyond"
        );
        assert!(grid.get(2, 0).is_some_and(|cell| cell.bg.is_some()));
        // Only what the one good cell uses is appended.
        assert_eq!(out.colors, [rgb(0, 0, 0), rgb(255, 255, 255)]);
    }

    #[test]
    fn no_selection_gives_no_grid_and_no_colour() {
        let colours = Colours::drawing(&[rgb(0, 0, 0)]);
        let out = converted(&[], &colours, &[rgb(1, 2, 3)]);
        assert!(out.colors.is_empty() && out.grids.is_empty());
        let empty = selection(2, 2, 1, &[None, None, None, None]);
        let out = converted(&[&empty], &colours, &[]);
        assert!(out.colors.is_empty());
        assert!(out.grids[0].cells().iter().all(|cell| cell.is_empty()));
    }
}
