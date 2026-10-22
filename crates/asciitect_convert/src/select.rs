//! ROLE: The selection stage of the engine: from the candidates every cell kept, the one shade
//! each cell takes under the glyphs the person banned or favoured, the variants of a seed and
//! the replacement rules. Cheap enough to run again at every click and every slider that does
//! not rank.
//! INVARIANTS: The selection is a pure function of the ranking and the choices: no clock, no
//! thread, no table that iterates in a random order. The candidates of a cell come in the
//! written total order of `rank` (cost, then the place of the glyph with the flat first, then
//! ink colour, then background colour), and every tie here goes to the first of them, so that
//! the order of a tie never depends on anything but the ranking. Banning a glyph and allowing it
//! again, or adding a rule and removing it, gives the very same selection back: nothing is
//! kept from one call to the next. The rules act in the order of their list, in one pass, each
//! on the shade the earlier ones left. An empty cell (the picture does not cover it) has no
//! shade. A shade whose glyph is `None` is a flat and has `fg == bg`, whatever way it was made;
//! a shade given from outside (the `from` of a rule, the argument of `cells_with`) is read in
//! that form.

use std::collections::BTreeSet;

use asciitect_core::GlyphId;

use crate::rank::{Candidate, CellRank};
use crate::seed::cell_hash;

/// How much more than the best a favourite may cost, relative, and still be chosen: 0.15 is
/// 15 %.
pub const FAVOURITE_TOLERANCE: f32 = 0.15;

/// Added to the limit of a favourite (and, scaled by the variants, of a variant), so that a cell
/// the best candidate draws almost perfectly still has a limit above zero.
const FAVOURITE_FLOOR: f32 = 1e-4;

/// What a variant of 100 % adds to the best cost, relative: half of it.
const VARIANT_SPREAD: f32 = 0.5;

/// What a variant of 100 % adds to the limit, whatever the best cost.
const VARIANT_FLOOR: f32 = 1e-3;

/// How one cell is drawn: a glyph, its ink colour and its background colour. The colours are
/// places in the `Colours` the ranking used.
///
/// WHY: the unit of the quick replacement (spec 5.4): a click picks the shade of a cell, a rule
/// replaces it everywhere. Ordered, so that a set of shades has one order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Shade {
    /// `None` is a flat: the background alone, and then `fg == bg`.
    pub glyph: Option<GlyphId>,
    /// The place of the ink colour.
    pub fg: u16,
    /// The place of the background colour.
    pub bg: u16,
}

impl Shade {
    /// The flat of colour `colour`: no glyph, that colour as the background.
    pub fn flat(colour: u16) -> Self {
        Self {
            glyph: None,
            fg: colour,
            bg: colour,
        }
    }

    /// The shade of a candidate.
    fn of(candidate: &Candidate) -> Self {
        Self {
            glyph: candidate.glyph,
            fg: candidate.fg,
            bg: candidate.bg,
        }
        .normal()
    }

    /// This shade with the ink of a flat made the colour of its background, so that a flat has
    /// one spelling.
    fn normal(self) -> Self {
        if self.glyph.is_none() {
            Self::flat(self.bg)
        } else {
            self
        }
    }
}

/// A replacement: every cell drawn as `from` is drawn as `to` instead.
///
/// A rule is about a shade, not about cells, so it goes on applying to the cells that carry the
/// shade when a slider moves (spec 5.4). The rules of a list act in its order, each on the shade
/// the earlier ones left (see `select`); a click adds its rule at the end (`with_rule`). A rule
/// whose colours are not all among the colours of the ranking does not apply, and costs
/// nothing: the colours were cut down below a place it named. Nor does a rule whose `to` is its
/// `from`. A flat is the same shade whatever its `fg`: only its `bg` counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    pub from: Shade,
    pub to: Shade,
}

/// The glyphs the person banned (a cell never takes them) and those they favoured (a cell takes
/// them when they draw it nearly as well as the best). A glyph is one or the other or neither.
///
/// WHY: a banned favourite would be a contradiction the selection would have to settle in some
/// order; here it cannot exist: asking for one cancels the other. Sets, so that a choice is
/// stored once and the choices compare equal whatever order they were made in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlyphChoices {
    banned: BTreeSet<GlyphId>,
    favourite: BTreeSet<GlyphId>,
}

impl GlyphChoices {
    /// Bans `id`; it is no longer a favourite.
    pub fn ban(&mut self, id: GlyphId) {
        self.favourite.remove(&id);
        self.banned.insert(id);
    }

    /// Favours `id`; it is no longer banned.
    pub fn favour(&mut self, id: GlyphId) {
        self.banned.remove(&id);
        self.favourite.insert(id);
    }

    /// Neither bans nor favours `id`.
    pub fn allow(&mut self, id: GlyphId) {
        self.banned.remove(&id);
        self.favourite.remove(&id);
    }

    /// Whether `id` is banned.
    pub fn is_banned(&self, id: GlyphId) -> bool {
        self.banned.contains(&id)
    }

    /// Whether `id` is a favourite.
    pub fn is_favourite(&self, id: GlyphId) -> bool {
        self.favourite.contains(&id)
    }

    /// The banned glyphs, in rising order.
    pub fn banned(&self) -> impl Iterator<Item = GlyphId> + '_ {
        self.banned.iter().copied()
    }

    /// The favourite glyphs, in rising order.
    pub fn favourites(&self) -> impl Iterator<Item = GlyphId> + '_ {
        self.favourite.iter().copied()
    }

    /// These choices with the bans alone: what a ranking that has no use for favourites reads.
    pub(crate) fn bans_only(&self) -> Self {
        Self {
            banned: self.banned.clone(),
            favourite: BTreeSet::new(),
        }
    }
}

/// What the selection reads besides the ranking.
#[derive(Clone, Copy, Debug)]
pub struct Choices<'a> {
    pub glyphs: &'a GlyphChoices,
    /// The replacement rules, in the order the person made them.
    pub rules: &'a [Rule],
    /// How far from the best a cell may stray, 0 to 100 (more is taken as 100); 0 takes the
    /// best.
    pub variants: u8,
    /// The seed of the variants.
    pub seed: u32,
}

/// The ranking of a whole picture: for each cell its candidates, or nothing when the picture
/// does not cover it.
#[derive(Clone, Debug, PartialEq)]
pub struct Ranked {
    cols: u32,
    rows: u32,
    /// How many colours the places of the candidates range over.
    colours: usize,
    /// The ranking of each cell, row by row; `None` for an empty cell.
    cells: Vec<Option<CellRank>>,
}

impl Ranked {
    /// The ranking of `cols` by `rows` cells, row by row, whose colour places are those of a
    /// set of `colours` colours.
    ///
    /// WHY: the selection needs the number of colours to tell a rule that names a colour the
    /// ranking does not have (it cannot be applied) from one that does; the ranking is the one
    /// thing it receives, so it carries the number.
    ///
    /// # Panics
    /// When `cells` is not `cols * rows` long: the engine that builds it cannot get that wrong.
    /// In a debug build, also when a candidate or a flat names a place that is not below
    /// `colours`: the selection would hand the output a colour that does not exist.
    pub(crate) fn new(cols: u32, rows: u32, colours: usize, cells: Vec<Option<CellRank>>) -> Self {
        assert_eq!(
            cells.len(),
            cols as usize * rows as usize,
            "one ranking a cell"
        );
        debug_assert!(
            cells.iter().flatten().all(|rank| {
                usize::from(rank.flat) < colours
                    && rank.candidates.iter().all(|candidate| {
                        usize::from(candidate.fg) < colours && usize::from(candidate.bg) < colours
                    })
            }),
            "every place of a candidate and of a flat is below the number of colours"
        );
        Self {
            cols,
            rows,
            colours,
            cells,
        }
    }

    /// Width, in cells.
    pub fn cols(&self) -> u32 {
        self.cols
    }

    /// Height, in cells.
    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// The candidates of cell (`x`, `y`), best first; none for an empty cell or a place outside
    /// the picture.
    pub fn candidates(&self, x: u32, y: u32) -> &[Candidate] {
        self.rank_at(x, y)
            .map_or(&[][..], |rank| rank.candidates.as_slice())
    }

    /// The ranking of cell (`x`, `y`); `None` for an empty cell or a place outside the picture.
    fn rank_at(&self, x: u32, y: u32) -> Option<&CellRank> {
        if x >= self.cols || y >= self.rows {
            return None;
        }
        self.cells
            .get(y as usize * self.cols as usize + x as usize)?
            .as_ref()
    }
}

/// What was chosen for each cell, and what the rules did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    cols: u32,
    rows: u32,
    /// The shade of each cell, row by row; `None` for an empty cell.
    shades: Vec<Option<Shade>>,
    /// For each rule, in the order of the rules, the cells it applied to.
    rule_cells: Vec<u32>,
}

impl Selection {
    /// Width, in cells.
    pub fn cols(&self) -> u32 {
        self.cols
    }

    /// Height, in cells.
    pub fn rows(&self) -> u32 {
        self.rows
    }

    /// The shade of cell (`x`, `y`), the rules applied; `None` for an empty cell or a place
    /// outside the picture.
    pub fn shade(&self, x: u32, y: u32) -> Option<Shade> {
        if x >= self.cols || y >= self.rows {
            return None;
        }
        *self
            .shades
            .get(y as usize * self.cols as usize + x as usize)?
    }

    /// The cells drawn as `shade`, row by row: what lights up when a cell is picked. A flat is
    /// found by its background, whatever ink the `shade` given has.
    pub fn cells_with(&self, shade: Shade) -> Vec<(u32, u32)> {
        let shade = shade.normal();
        self.shades
            .iter()
            .enumerate()
            .filter(|&(_, &own)| own == Some(shade))
            .map(|(index, _)| (index as u32 % self.cols, index as u32 / self.cols))
            .collect()
    }

    /// The cells each rule replaced the shade of, in the order of the rules, in the one pass the
    /// rules make in that order: a cell is counted for every rule that found it in its `from`,
    /// the shade an earlier rule gave it included. 0 for a rule whose shade no cell has by then,
    /// for one that cannot be applied, and for one that replaces a shade by itself: it changes
    /// no cell.
    pub fn rule_cells(&self) -> &[u32] {
        &self.rule_cells
    }
}

/// The shade of every cell of `ranked` under `choices`.
///
/// For each cell: the candidates that are not a banned glyph (the flat is never banned); with
/// none left, the flat of the cell. Else the favourite that costs at most the best times
/// `1 + FAVOURITE_TOLERANCE`, plus a hair, the cheapest of them if several. Else, with
/// `v = variants / 100`, one of the candidates that cost at most the best times `1 + v / 2`,
/// plus `v / 1000`, picked by the hash of the seed and the place of the cell; at 0 variants,
/// the best. Last, the rules, in the order of the list and in one pass: each rule that can be
/// applied and whose `from` is the shade the cell has by then changes it to its `to`. A rule
/// whose `to` is its `from` is not applied.
///
/// WHY: a favourite comes before a variant, so a favourite is not lost to the dice. The rules
/// chain in their order so that a shade a rule gave can be replaced in its turn: a click on a
/// cell that shows B, B being what A became, replaces B everywhere (spec 5.4), the former A
/// cells included; one pass, no repeat until nothing changes, so a pair of rules that undo one
/// another cannot loop. Each rule still undoes by itself: the others go on acting in their
/// order on what is left. The hair
/// added to the limits lets a cell the best candidate draws perfectly (cost 0) take a candidate
/// that costs a rounding error. The costs are read from zero up: a cost may come out a hair
/// below it, and the best must always fit under its own limit.
pub fn select(ranked: &Ranked, choices: &Choices) -> Selection {
    let mut selecting = Selecting::new(ranked, choices);
    while !selecting.is_done(ranked) {
        selecting.next(ranked, choices);
    }
    selecting.finish(ranked)
}

/// A selection under way, a cell at a time in row order: what lets the engine select a large
/// ranking over several steps. `select` is this, run to its end; the ranking and the choices
/// must be the same at every call.
pub(crate) struct Selecting {
    /// Whether each rule can be applied.
    applicable: Vec<bool>,
    /// The shades selected so far, row by row.
    shades: Vec<Option<Shade>>,
    rule_cells: Vec<u32>,
}

impl Selecting {
    /// The selection of `ranked` under `choices`, before any cell is selected.
    pub fn new(ranked: &Ranked, choices: &Choices) -> Self {
        // A rule that replaces a shade by itself changes nothing: it is not applied, so it
        // counts no cell.
        let applicable = choices
            .rules
            .iter()
            .map(|rule| {
                let (from, to) = (rule.from.normal(), rule.to.normal());
                from != to
                    && names_colours_of(from, ranked.colours)
                    && names_colours_of(to, ranked.colours)
            })
            .collect();
        Self {
            applicable,
            shades: Vec::with_capacity(ranked.cells.len()),
            rule_cells: vec![0; choices.rules.len()],
        }
    }

    /// Whether every cell of `ranked` is selected.
    pub fn is_done(&self, ranked: &Ranked) -> bool {
        self.shades.len() >= ranked.cells.len()
    }

    /// The cells selected so far.
    pub fn selected(&self) -> usize {
        self.shades.len()
    }

    /// Selects the next cell of `ranked` under `choices`; nothing once every cell is selected.
    pub fn next(&mut self, ranked: &Ranked, choices: &Choices) {
        if self.is_done(ranked) {
            return;
        }
        let index = self.shades.len();
        let cols = ranked.cols as usize;
        let (x, y) = ((index % cols) as u32, (index / cols) as u32);
        let shade = ranked.rank_at(x, y).map(|rank| {
            let mut shade = shade_of(rank, choices, x, y);
            // The rules act in the order of the list, each on the shade the earlier ones left,
            // in one pass.
            for ((rule, &applies), cells) in choices
                .rules
                .iter()
                .zip(&self.applicable)
                .zip(&mut self.rule_cells)
            {
                if applies && rule.from.normal() == shade {
                    shade = rule.to.normal();
                    *cells += 1;
                }
            }
            shade
        });
        self.shades.push(shade);
    }

    /// The selection of `ranked`, once every cell is selected.
    pub fn finish(self, ranked: &Ranked) -> Selection {
        debug_assert!(self.is_done(ranked), "every cell is selected");
        Selection {
            cols: ranked.cols,
            rows: ranked.rows,
            shades: self.shades,
            rule_cells: self.rule_cells,
        }
    }
}

/// Whether every colour `shade` draws with (the ink only for a glyph) is among `count` colours.
fn names_colours_of(shade: Shade, count: usize) -> bool {
    usize::from(shade.bg) < count && (shade.glyph.is_none() || usize::from(shade.fg) < count)
}

/// The shade cell (`x`, `y`) takes before the rules.
fn shade_of(rank: &CellRank, choices: &Choices, x: u32, y: u32) -> Shade {
    let glyphs = choices.glyphs;
    let usable = || {
        rank.candidates
            .iter()
            .filter(|candidate| candidate.glyph.is_none_or(|glyph| !glyphs.is_banned(glyph)))
    };
    let Some(best) = cheapest(usable()) else {
        return Shade::flat(rank.flat);
    };
    let base = best.cost.max(0.0);

    let near = base * (1.0 + FAVOURITE_TOLERANCE) + FAVOURITE_FLOOR;
    let favourite = cheapest(usable().filter(|candidate| {
        candidate
            .glyph
            .is_some_and(|glyph| glyphs.is_favourite(glyph))
            && candidate.cost <= near
    }));
    if let Some(favourite) = favourite {
        return Shade::of(favourite);
    }

    if choices.variants == 0 {
        return Shade::of(best);
    }
    let strength = f32::from(choices.variants.min(100)) / 100.0;
    let limit = base * (1.0 + VARIANT_SPREAD * strength) + VARIANT_FLOOR * strength;
    let eligible = || usable().filter(|candidate| candidate.cost <= limit);
    let count = eligible().count();
    if count < 2 {
        return Shade::of(best);
    }
    let at = (cell_hash(choices.seed, x, y) % count as u64) as usize;
    Shade::of(eligible().nth(at).unwrap_or(best))
}

/// The first of the cheapest of `candidates`: the one the written order puts first among those
/// that cost the same.
fn cheapest<'a>(candidates: impl Iterator<Item = &'a Candidate>) -> Option<&'a Candidate> {
    candidates.reduce(|best, candidate| {
        if candidate.cost.total_cmp(&best.cost).is_lt() {
            candidate
        } else {
            best
        }
    })
}

/// The rule list `rules` with `rule` added at the end, every earlier rule kept; the same list
/// when `rule` replaces a shade by itself, or is the last rule made again (a flat is the same
/// shade whatever its ink).
///
/// WHY: a click picks a shade the cells show once every rule has acted, so the rule it makes
/// must act after all of them: at the end, it changes exactly the cells that show its `from`
/// and no other (spec 5.4). Put in the place of an earlier rule for the same shade, it would
/// act before the rules that gave that shade to other cells, and leave those cells as they
/// were. Earlier rules are kept so that each still undoes by itself. A rule that changes
/// nothing, or that the list already ends with, would only lengthen the list.
pub fn with_rule(rules: &[Rule], rule: Rule) -> Vec<Rule> {
    let new = Rule {
        from: rule.from.normal(),
        to: rule.to.normal(),
    };
    let repeated = rules
        .last()
        .is_some_and(|last| last.from.normal() == new.from && last.to.normal() == new.to);
    let mut list = rules.to_vec();
    if new.from != new.to && !repeated {
        list.push(rule);
    }
    list
}

/// What the tests of the selection and of the output build their rankings from.
#[cfg(test)]
pub(crate) mod fixtures {
    use super::*;
    use crate::testing::Lcg;

    /// A candidate: glyph number (or the flat), ink, background and cost.
    pub fn candidate(glyph: Option<u32>, fg: u16, bg: u16, cost: f32) -> Candidate {
        Candidate {
            glyph: glyph.map(GlyphId),
            fg,
            bg,
            cost,
        }
    }

    /// A glyph shade.
    pub fn shade(glyph: u32, fg: u16, bg: u16) -> Shade {
        Shade {
            glyph: Some(GlyphId(glyph)),
            fg,
            bg,
        }
    }

    /// A ranking of `cols` by `rows` cells in which each cell has the one candidate that draws
    /// the shade given for it (`None`: an empty cell), at `colours` colours.
    pub fn ranked_of_shades(
        cols: u32,
        rows: u32,
        colours: usize,
        shades: &[Option<Shade>],
    ) -> Ranked {
        let cells = shades
            .iter()
            .map(|shade| {
                shade.map(|shade| CellRank {
                    candidates: vec![Candidate {
                        glyph: shade.glyph,
                        fg: shade.fg,
                        bg: shade.bg,
                        cost: 0.1,
                    }],
                    flat: shade.bg,
                })
            })
            .collect();
        Ranked::new(cols, rows, colours, cells)
    }

    /// A ranking of `cols` by `rows` cells made up from `seed`: one cell in eight empty, the
    /// others with six candidates of glyphs 0 to 7, over `colours` colours, with costs in
    /// hundredths so that ties happen, best first, as a ranking leaves them.
    pub fn random_ranked(cols: u32, rows: u32, colours: u16, seed: u64) -> Ranked {
        let mut rng = Lcg::new(seed);
        let cells = (0..cols * rows)
            .map(|_| {
                if rng.below(8) == 0 {
                    return None;
                }
                let mut costs: Vec<f32> = (0..6).map(|_| rng.below(50) as f32 / 100.0).collect();
                costs.sort_by(f32::total_cmp);
                let candidates = costs
                    .into_iter()
                    .map(|cost| {
                        let glyph = (rng.below(5) != 0).then(|| rng.below(8));
                        let bg = rng.below(u32::from(colours)) as u16;
                        let fg = if glyph.is_some() {
                            rng.below(u32::from(colours)) as u16
                        } else {
                            bg
                        };
                        candidate(glyph, fg, bg, cost)
                    })
                    .collect();
                Some(CellRank {
                    candidates,
                    flat: rng.below(u32::from(colours)) as u16,
                })
            })
            .collect();
        Ranked::new(cols, rows, usize::from(colours), cells)
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::{candidate, random_ranked, ranked_of_shades, shade};
    use super::*;

    fn glyph(id: u32) -> GlyphId {
        GlyphId(id)
    }

    /// A 1 by 1 ranking over four colours.
    fn one_cell(candidates: Vec<Candidate>, flat: u16) -> Ranked {
        Ranked::new(1, 1, 4, vec![Some(CellRank { candidates, flat })])
    }

    /// A ranking of `cols` by `rows` cells that all have the same `candidates`, over four
    /// colours.
    fn uniform(cols: u32, rows: u32, candidates: &[Candidate]) -> Ranked {
        let cell = CellRank {
            candidates: candidates.to_vec(),
            flat: 0,
        };
        Ranked::new(
            cols,
            rows,
            4,
            (0..cols * rows).map(|_| Some(cell.clone())).collect(),
        )
    }

    fn plain<'a>(glyphs: &'a GlyphChoices, variants: u8, seed: u32) -> Choices<'a> {
        Choices {
            glyphs,
            rules: &[],
            variants,
            seed,
        }
    }

    /// The shade of the only cell of `ranked` under `glyphs`, with no variant.
    fn picked(ranked: &Ranked, glyphs: &GlyphChoices) -> Option<Shade> {
        select(ranked, &plain(glyphs, 0, 0)).shade(0, 0)
    }

    #[test]
    fn a_banned_glyph_gives_way_to_the_next_candidate() {
        let ranked = one_cell(
            vec![
                candidate(Some(1), 1, 0, 0.10),
                candidate(Some(2), 2, 0, 0.20),
                candidate(None, 0, 0, 0.30),
            ],
            0,
        );
        let mut glyphs = GlyphChoices::default();
        assert_eq!(picked(&ranked, &glyphs), Some(shade(1, 1, 0)));
        glyphs.ban(glyph(1));
        assert_eq!(picked(&ranked, &glyphs), Some(shade(2, 2, 0)));
        // The flat candidate is no glyph: nothing bans it.
        glyphs.ban(glyph(2));
        assert_eq!(picked(&ranked, &glyphs), Some(Shade::flat(0)));
    }

    #[test]
    fn a_cell_whose_candidates_are_all_banned_becomes_its_flat() {
        let ranked = one_cell(
            vec![
                candidate(Some(1), 1, 0, 0.10),
                candidate(Some(2), 2, 3, 0.20),
            ],
            3,
        );
        let mut glyphs = GlyphChoices::default();
        glyphs.ban(glyph(1));
        glyphs.ban(glyph(2));
        assert_eq!(
            picked(&ranked, &glyphs),
            Some(Shade {
                glyph: None,
                fg: 3,
                bg: 3
            })
        );
        // The same when no candidate was kept at all.
        assert_eq!(
            picked(&one_cell(Vec::new(), 2), &GlyphChoices::default()),
            Some(Shade::flat(2))
        );
    }

    #[test]
    fn banning_then_allowing_gives_the_first_result_back() {
        let ranked = random_ranked(12, 9, 5, 1);
        let rules = [Rule {
            from: shade(2, 1, 0),
            to: Shade::flat(4),
        }];
        let run = |glyphs: &GlyphChoices| {
            select(
                &ranked,
                &Choices {
                    glyphs,
                    rules: &rules,
                    variants: 40,
                    seed: 9,
                },
            )
        };
        let mut glyphs = GlyphChoices::default();
        glyphs.favour(glyph(6));
        let first = run(&glyphs);

        for id in [0, 3, 5] {
            glyphs.ban(glyph(id));
        }
        assert_ne!(run(&glyphs), first, "three banned glyphs change the cells");
        for id in [5, 0, 3] {
            glyphs.allow(glyph(id));
        }
        assert_eq!(run(&glyphs), first);
    }

    #[test]
    fn adding_then_removing_a_rule_gives_the_first_result_back() {
        let ranked = random_ranked(12, 9, 5, 2);
        let glyphs = GlyphChoices::default();
        let run = |rules: &[Rule]| {
            select(
                &ranked,
                &Choices {
                    glyphs: &glyphs,
                    rules,
                    variants: 25,
                    seed: 4,
                },
            )
        };
        let first = run(&[]);
        let from = (0..12)
            .find_map(|x| first.shade(x, 0))
            .expect("a cell of the first row is filled");
        let rule = Rule {
            from,
            to: shade(7, 3, 2),
        };
        let with = run(&with_rule(&[], rule));
        assert_ne!(
            with, first,
            "the rule changes the cells that carry its shade"
        );
        assert_eq!(run(&[]), first);
    }

    #[test]
    fn a_glyph_is_banned_or_a_favourite_never_both() {
        let mut glyphs = GlyphChoices::default();
        glyphs.ban(glyph(4));
        assert!(glyphs.is_banned(glyph(4)) && !glyphs.is_favourite(glyph(4)));
        glyphs.favour(glyph(4));
        assert!(!glyphs.is_banned(glyph(4)) && glyphs.is_favourite(glyph(4)));
        glyphs.ban(glyph(4));
        assert!(glyphs.is_banned(glyph(4)) && !glyphs.is_favourite(glyph(4)));
        glyphs.allow(glyph(4));
        assert!(!glyphs.is_banned(glyph(4)) && !glyphs.is_favourite(glyph(4)));
        assert_eq!(
            glyphs,
            GlyphChoices::default(),
            "allowed is as if never asked"
        );
        // The same choices made in another order are the same choices.
        let (mut a, mut b) = (GlyphChoices::default(), GlyphChoices::default());
        a.ban(glyph(1));
        a.favour(glyph(2));
        b.favour(glyph(2));
        b.ban(glyph(1));
        assert_eq!(a, b);
    }

    #[test]
    fn the_choices_read_back_in_the_order_of_the_glyphs() {
        let mut glyphs = GlyphChoices::default();
        assert_eq!(glyphs.banned().count() + glyphs.favourites().count(), 0);
        for id in [9, 2, 5] {
            glyphs.ban(glyph(id));
        }
        for id in [7, 1, 5] {
            glyphs.favour(glyph(id));
        }
        glyphs.allow(glyph(1));
        assert_eq!(glyphs.banned().collect::<Vec<_>>(), [glyph(2), glyph(9)]);
        assert_eq!(
            glyphs.favourites().collect::<Vec<_>>(),
            [glyph(5), glyph(7)]
        );
    }

    #[test]
    fn a_favourite_wins_when_nearly_as_good() {
        // 0.100 is the best; 0.114 is within 15 % of it (limit 0.1151), 0.116 is not.
        let ranked = one_cell(
            vec![
                candidate(Some(1), 1, 0, 0.100),
                candidate(Some(2), 2, 0, 0.114),
                candidate(Some(3), 3, 0, 0.116),
                candidate(None, 0, 0, 0.200),
            ],
            0,
        );
        let favouring = |ids: &[u32]| {
            let mut glyphs = GlyphChoices::default();
            for &id in ids {
                glyphs.favour(glyph(id));
            }
            picked(&ranked, &glyphs)
        };
        assert_eq!(favouring(&[]), Some(shade(1, 1, 0)));
        assert_eq!(
            favouring(&[2]),
            Some(shade(2, 2, 0)),
            "within the tolerance"
        );
        assert_eq!(
            favouring(&[3]),
            Some(shade(1, 1, 0)),
            "beyond the tolerance"
        );
        assert_eq!(
            favouring(&[3, 2]),
            Some(shade(2, 2, 0)),
            "the cheapest favourite"
        );
        assert_eq!(
            favouring(&[1]),
            Some(shade(1, 1, 0)),
            "the best, favourite or not"
        );
    }

    #[test]
    fn a_favourite_may_cost_a_hair_more_than_a_perfect_best() {
        // A best of cost 0 has no 15 % to give: a hair (1e-4) is allowed all the same.
        let ranked = one_cell(
            vec![
                candidate(Some(1), 1, 0, 0.0),
                candidate(Some(2), 2, 0, 0.00005),
                candidate(Some(3), 3, 0, 0.0005),
            ],
            0,
        );
        let favouring = |id: u32| {
            let mut glyphs = GlyphChoices::default();
            glyphs.favour(glyph(id));
            picked(&ranked, &glyphs)
        };
        assert_eq!(favouring(2), Some(shade(2, 2, 0)));
        assert_eq!(favouring(3), Some(shade(1, 1, 0)));
    }

    #[test]
    fn a_favourite_beats_the_variants_and_a_banned_one_is_not_a_favourite() {
        let ranked = one_cell(
            vec![
                candidate(Some(1), 1, 0, 0.100),
                candidate(Some(2), 2, 0, 0.101),
                candidate(Some(3), 3, 0, 0.102),
            ],
            0,
        );
        let mut glyphs = GlyphChoices::default();
        glyphs.favour(glyph(3));
        let cells = uniform(4, 4, ranked.candidates(0, 0));
        let selection = select(&cells, &plain(&glyphs, 100, 77));
        assert_eq!(
            selection.cells_with(shade(3, 3, 0)).len(),
            16,
            "every cell takes the favourite whatever the variants"
        );
        glyphs.ban(glyph(3));
        let selection = select(&cells, &plain(&glyphs, 100, 77));
        assert!(selection.cells_with(shade(3, 3, 0)).is_empty());
    }

    #[test]
    fn variants_zero_takes_the_best_and_a_seed_always_gives_the_same_variants() {
        // Four candidates that cost the same: at 0 variants the first of them, in every cell.
        let tied = vec![
            candidate(Some(1), 1, 0, 0.2),
            candidate(Some(2), 2, 0, 0.2),
            candidate(Some(3), 3, 0, 0.2),
            candidate(Some(4), 1, 2, 0.2),
        ];
        let ranked = uniform(20, 20, &tied);
        let glyphs = GlyphChoices::default();
        for seed in [0, 1, 99] {
            let selection = select(&ranked, &plain(&glyphs, 0, seed));
            assert_eq!(
                selection.cells_with(shade(1, 1, 0)).len(),
                400,
                "seed {seed}"
            );
        }

        // A seed always brings the same cells back; another seed brings others.
        let once = select(&ranked, &plain(&glyphs, 60, 7));
        assert_eq!(select(&ranked, &plain(&glyphs, 60, 7)), once);
        assert_ne!(select(&ranked, &plain(&glyphs, 60, 8)), once);

        // The four are chosen about as often as one another: 100 of 400, give or take.
        for candidate in &tied {
            let own = shade(
                candidate.glyph.map_or(0, |glyph| glyph.0),
                candidate.fg,
                candidate.bg,
            );
            let cells = once.cells_with(own).len();
            assert!(
                (70..=130).contains(&cells),
                "{own:?} has {cells} of 400 cells"
            );
        }
    }

    #[test]
    fn a_variant_stays_within_its_limit_of_the_best() {
        // Best 0.100; at 100 % the limit is 0.1 * 1.5 + 0.001 = 0.151, at 50 % 0.1255.
        let candidates = vec![
            candidate(Some(1), 1, 0, 0.100),
            candidate(Some(2), 2, 0, 0.150),
            candidate(Some(3), 3, 0, 0.152),
        ];
        let ranked = uniform(20, 20, &candidates);
        let glyphs = GlyphChoices::default();
        let count = |variants: u8, which: u32| {
            select(&ranked, &plain(&glyphs, variants, 5))
                .cells_with(shade(which, which as u16, 0))
                .len()
        };
        let full = (count(100, 1), count(100, 2), count(100, 3));
        assert_eq!(full.2, 0, "0.152 is past the limit of 0.151");
        assert!(
            full.0 > 120 && full.1 > 120,
            "the other two share the cells: {full:?}"
        );
        assert_eq!(full.0 + full.1, 400);
        assert_eq!(
            count(50, 1),
            400,
            "at 50 % the limit is 0.1255: only the best"
        );
        assert_eq!(count(0, 1), 400, "at 0 every cell takes the best");
    }

    #[test]
    fn a_rule_replaces_its_shade_everywhere_and_counts_its_cells() {
        let (a, b, c) = (shade(1, 1, 0), shade(2, 2, 0), shade(3, 1, 2));
        let d = shade(9, 3, 1);
        let ranked = ranked_of_shades(
            4,
            2,
            4,
            &[
                Some(a),
                Some(b),
                Some(a),
                None,
                Some(c),
                Some(a),
                Some(b),
                Some(b),
            ],
        );
        let glyphs = GlyphChoices::default();
        let rules = [Rule { from: a, to: d }];
        let selection = select(
            &ranked,
            &Choices {
                glyphs: &glyphs,
                rules: &rules,
                variants: 0,
                seed: 0,
            },
        );
        assert!(selection.cells_with(a).is_empty());
        assert_eq!(selection.cells_with(d), [(0, 0), (2, 0), (1, 1)]);
        assert_eq!(
            selection.cells_with(b),
            [(1, 0), (2, 1), (3, 1)],
            "others stay"
        );
        assert_eq!(selection.shade(3, 0), None, "an empty cell stays empty");
        assert_eq!(selection.rule_cells(), [3]);
    }

    #[test]
    fn a_later_rule_replaces_the_shade_an_earlier_rule_gave() {
        let (a, b, c) = (shade(1, 1, 0), shade(2, 2, 0), shade(3, 1, 2));
        let ranked = ranked_of_shades(3, 1, 4, &[Some(a), Some(b), Some(a)]);
        let glyphs = GlyphChoices::default();
        let run = |rules: &[Rule]| {
            select(
                &ranked,
                &Choices {
                    glyphs: &glyphs,
                    rules,
                    variants: 0,
                    seed: 0,
                },
            )
        };
        let (a_to_b, b_to_c) = (Rule { from: a, to: b }, Rule { from: b, to: c });

        // a becomes b, then a click on a cell that shows b replaces b: the former a cells and
        // the former b cells are all c.
        let both = run(&[a_to_b, b_to_c]);
        assert_eq!(both.cells_with(c), [(0, 0), (1, 0), (2, 0)]);
        assert!(both.cells_with(a).is_empty() && both.cells_with(b).is_empty());
        assert_eq!(
            both.rule_cells(),
            [2, 3],
            "the second rule found b on all three"
        );

        // Each rule undoes by itself. Without b to c, b is what a became, and what b was.
        let first_only = run(&[a_to_b]);
        assert_eq!(first_only.cells_with(b), [(0, 0), (1, 0), (2, 0)]);
        assert_eq!(first_only.rule_cells(), [2]);
        // Without a to b, the a cells are a again and the b cell is c.
        let second_only = run(&[b_to_c]);
        assert_eq!(second_only.cells_with(a), [(0, 0), (2, 0)]);
        assert_eq!(second_only.cells_with(c), [(1, 0)]);
        assert_eq!(second_only.rule_cells(), [1]);
        assert_eq!(run(&[]).cells_with(a), [(0, 0), (2, 0)]);

        // The order of the list is the order of the rules: b to c first leaves the cells a gave
        // b alone, since it has already gone by.
        let reversed = run(&[b_to_c, a_to_b]);
        assert_eq!(reversed.cells_with(b), [(0, 0), (2, 0)]);
        assert_eq!(reversed.cells_with(c), [(1, 0)]);
        assert_eq!(reversed.rule_cells(), [1, 2]);
    }

    #[test]
    fn rules_that_undo_one_another_do_not_loop() {
        let (a, b) = (shade(1, 1, 0), shade(2, 2, 0));
        let ranked = ranked_of_shades(2, 1, 4, &[Some(a), Some(b)]);
        let glyphs = GlyphChoices::default();
        let rules = [Rule { from: a, to: b }, Rule { from: b, to: a }];
        let selection = select(
            &ranked,
            &Choices {
                glyphs: &glyphs,
                rules: &rules,
                variants: 0,
                seed: 0,
            },
        );
        // One pass: a becomes b, then every b (both cells) becomes a.
        assert_eq!(selection.cells_with(a), [(0, 0), (1, 0)]);
        assert_eq!(selection.rule_cells(), [1, 2]);
    }

    #[test]
    fn of_two_rules_for_one_shade_made_by_hand_the_first_acts() {
        let (a, b, c) = (shade(1, 1, 0), shade(2, 2, 0), shade(3, 1, 2));
        let ranked = ranked_of_shades(3, 1, 4, &[Some(a), Some(b), Some(a)]);
        let glyphs = GlyphChoices::default();
        let rules = [Rule { from: a, to: b }, Rule { from: a, to: c }];
        let selection = select(
            &ranked,
            &Choices {
                glyphs: &glyphs,
                rules: &rules,
                variants: 0,
                seed: 0,
            },
        );
        // The first takes the a cells to b; the second finds no a left.
        assert_eq!(selection.cells_with(b).len(), 3);
        assert_eq!(selection.rule_cells(), [2, 0]);
    }

    #[test]
    fn a_flat_is_the_same_shade_whatever_ink_it_is_given() {
        let a = shade(1, 1, 0);
        let ranked = ranked_of_shades(
            3,
            1,
            4,
            &[Some(Shade::flat(2)), Some(a), Some(Shade::flat(2))],
        );
        let glyphs = GlyphChoices::default();
        let inked = Shade {
            glyph: None,
            fg: 1,
            bg: 2,
        };
        // As the `from` of a rule...
        let rules = [Rule { from: inked, to: a }];
        let selection = select(
            &ranked,
            &Choices {
                glyphs: &glyphs,
                rules: &rules,
                variants: 0,
                seed: 0,
            },
        );
        assert_eq!(selection.cells_with(a), [(0, 0), (1, 0), (2, 0)]);
        assert_eq!(selection.rule_cells(), [2]);
        // ... and as what to look for.
        let unchanged = select(&ranked, &plain(&glyphs, 0, 0));
        assert_eq!(unchanged.cells_with(inked), [(0, 0), (2, 0)]);
        assert_eq!(unchanged.cells_with(Shade::flat(2)), [(0, 0), (2, 0)]);
        // And in the list: the last rule made again is not added twice, however the flat is
        // spelt.
        let old = Rule { from: inked, to: a };
        let again = Rule {
            from: Shade::flat(2),
            to: a,
        };
        assert_eq!(with_rule(&[old], again), [old]);
        assert_eq!(with_rule(&[again], old), [again]);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn a_ranking_that_names_a_colour_beyond_its_colours_is_refused() {
        let refused = |candidates: Vec<Candidate>, flat: u16| {
            std::panic::catch_unwind(|| {
                Ranked::new(1, 1, 4, vec![Some(CellRank { candidates, flat })])
            })
            .is_err()
        };
        assert!(!refused(vec![candidate(Some(1), 3, 3, 0.1)], 3), "inside");
        assert!(
            refused(vec![candidate(Some(1), 4, 0, 0.1)], 0),
            "an ink at the count"
        );
        assert!(
            refused(vec![candidate(Some(1), 0, 9, 0.1)], 0),
            "a background beyond"
        );
        assert!(
            refused(vec![candidate(None, 7, 7, 0.1)], 0),
            "a flat candidate beyond"
        );
        assert!(
            refused(vec![candidate(Some(1), 0, 0, 0.1)], 4),
            "the fallback flat beyond"
        );
    }

    #[test]
    fn a_rule_that_names_a_colour_beyond_the_colours_applies_to_nothing() {
        let (a, b) = (shade(1, 1, 0), shade(2, 2, 0));
        let ranked = ranked_of_shades(3, 1, 4, &[Some(a), Some(b), Some(a)]);
        let glyphs = GlyphChoices::default();
        let rules = [
            // Its target has an ink beyond the four colours.
            Rule {
                from: a,
                to: shade(5, 9, 0),
            },
            // Its target has a background at the count.
            Rule {
                from: a,
                to: shade(5, 0, 4),
            },
            // It is about a colour the ranking does not have.
            Rule {
                from: shade(1, 1, 7),
                to: b,
            },
            // A flat at the last place is fine.
            Rule {
                from: b,
                to: Shade::flat(3),
            },
        ];
        let selection = select(
            &ranked,
            &Choices {
                glyphs: &glyphs,
                rules: &rules,
                variants: 0,
                seed: 0,
            },
        );
        assert_eq!(selection.rule_cells(), [0, 0, 0, 1]);
        assert_eq!(selection.cells_with(a), [(0, 0), (2, 0)], "a is untouched");
        assert_eq!(selection.shade(1, 0), Some(Shade::flat(3)));
    }

    #[test]
    fn a_new_rule_goes_at_the_end_unless_it_changes_nothing() {
        let (a, b, c) = (shade(1, 1, 0), shade(2, 2, 0), shade(3, 1, 2));
        let (first, second, third) = (
            Rule { from: a, to: b },
            Rule {
                from: c,
                to: Shade::flat(1),
            },
            Rule { from: a, to: c },
        );
        assert_eq!(with_rule(&[], first), [first]);
        assert_eq!(with_rule(&[first], second), [first, second]);
        // At the end, the earlier rules kept: a rule for a shade an earlier one replaced acts
        // on the cells that shade still shows, after the rules before it.
        assert_eq!(with_rule(&[first, second], third), [first, second, third]);
        // A shade replaced by itself changes nothing, and is not added.
        assert_eq!(with_rule(&[first], Rule { from: c, to: c }), [first]);
        let inked_flat = Shade {
            glyph: None,
            fg: 3,
            bg: 1,
        };
        assert_eq!(
            with_rule(
                &[first],
                Rule {
                    from: inked_flat,
                    to: Shade::flat(1)
                }
            ),
            [first],
            "a flat is itself whatever its ink"
        );
        // The last rule made again is not added twice; an earlier one is, at the end.
        assert_eq!(with_rule(&[first, second], second), [first, second]);
        assert_eq!(with_rule(&[first, second], first), [first, second, first]);
    }

    #[test]
    fn a_rule_that_maps_a_shade_to_itself_counts_no_cell() {
        let (a, b) = (shade(1, 1, 0), shade(2, 2, 0));
        let ranked = ranked_of_shades(3, 1, 4, &[Some(a), Some(b), Some(Shade::flat(2))]);
        let glyphs = GlyphChoices::default();
        let inked_flat = Shade {
            glyph: None,
            fg: 1,
            bg: 2,
        };
        // Lists made by hand, as an old file could hold them.
        let rules = [
            Rule { from: a, to: a },
            Rule {
                from: Shade::flat(2),
                to: inked_flat,
            },
            Rule { from: a, to: b },
        ];
        let selection = select(
            &ranked,
            &Choices {
                glyphs: &glyphs,
                rules: &rules,
                variants: 0,
                seed: 0,
            },
        );
        assert_eq!(selection.rule_cells(), [0, 0, 1]);
        assert_eq!(selection.cells_with(b), [(0, 0), (1, 0)]);
        assert_eq!(selection.cells_with(Shade::flat(2)), [(2, 0)]);
    }

    #[test]
    fn a_click_changes_exactly_the_cells_that_show_the_clicked_shade() {
        // For random rankings and random clicks: a click on any shown shade, then any target,
        // as the quick replacement makes them (spec 5.4). After each, exactly the cells that
        // showed the clicked shade change, to the target, and no other cell does.
        let mut rng = crate::testing::Lcg::new(1081);
        for draw in 0..40_u64 {
            let colours = 3 + rng.below(4) as u16;
            let ranked = random_ranked(9, 7, colours, 500 + draw);
            let mut glyphs = GlyphChoices::default();
            if draw % 3 == 0 {
                glyphs.favour(glyph(rng.below(8)));
                glyphs.ban(glyph(rng.below(8)));
            }
            let variants = [0, 30, 100][draw as usize % 3];
            let seed = rng.next_u32();
            let run = |rules: &[Rule]| {
                select(
                    &ranked,
                    &Choices {
                        glyphs: &glyphs,
                        rules,
                        variants,
                        seed,
                    },
                )
            };
            let mut rules: Vec<Rule> = Vec::new();
            for click in 0..12 {
                let before = run(&rules);
                let shown: Vec<Shade> = (0..7)
                    .flat_map(|y| (0..9).map(move |x| (x, y)))
                    .filter_map(|(x, y)| before.shade(x, y))
                    .collect();
                let Some(&from) = shown.get(rng.below(shown.len() as u32 + 1) as usize) else {
                    continue;
                };
                // Any target, a flat spelt with any ink, the clicked shade itself sometimes.
                let to = if rng.below(6) == 0 {
                    from
                } else {
                    Shade {
                        glyph: (rng.below(4) != 0).then(|| glyph(rng.below(8))),
                        fg: rng.below(u32::from(colours)) as u16,
                        bg: rng.below(u32::from(colours)) as u16,
                    }
                };
                let next = with_rule(&rules, Rule { from, to });
                let after = run(&next);
                let what = format!("draw {draw}, click {click}: {from:?} to {to:?}");
                let mut changed = 0;
                for y in 0..7 {
                    for x in 0..9 {
                        let (was, is) = (before.shade(x, y), after.shade(x, y));
                        if was == Some(from) {
                            assert_eq!(is, Some(to.normal()), "{what}: ({x}, {y})");
                            changed += u32::from(to.normal() != from);
                        } else {
                            assert_eq!(is, was, "{what}: ({x}, {y}) did not show it");
                        }
                    }
                }
                // The earlier rules count what they counted; the new one counts its cells.
                assert_eq!(
                    after.rule_cells()[..rules.len()],
                    *before.rule_cells(),
                    "{what}"
                );
                if to.normal() == from {
                    assert_eq!(next, rules, "{what}: nothing to add");
                } else {
                    assert_eq!(after.rule_cells().last(), Some(&changed), "{what}");
                }
                rules = next;
            }
        }
    }

    #[test]
    fn an_empty_cell_stays_empty_and_nothing_lies_outside_the_picture() {
        let ranked = random_ranked(6, 4, 3, 3);
        let glyphs = GlyphChoices::default();
        let selection = select(&ranked, &plain(&glyphs, 30, 2));
        let mut empty = 0;
        for y in 0..4 {
            for x in 0..6 {
                let none = ranked.candidates(x, y).is_empty();
                assert_eq!(selection.shade(x, y).is_none(), none, "cell ({x}, {y})");
                empty += usize::from(none);
            }
        }
        assert!(empty > 0, "the picture has an empty cell to look at");
        assert!(ranked.candidates(6, 0).is_empty() && ranked.candidates(0, 4).is_empty());
        assert_eq!(selection.shade(6, 0), None);
        assert_eq!(selection.shade(0, 4), None);
        assert_eq!(selection.shade(u32::MAX, u32::MAX), None);
        assert_eq!((selection.cols(), selection.rows()), (6, 4));
    }

    #[test]
    fn the_cells_of_a_shade_come_row_by_row_and_a_picture_without_cells_selects_nothing() {
        let a = shade(1, 1, 0);
        let ranked = ranked_of_shades(3, 2, 2, &[Some(a), None, Some(a), None, Some(a), Some(a)]);
        assert_eq!((ranked.cols(), ranked.rows()), (3, 2));
        let selection = select(&ranked, &plain(&GlyphChoices::default(), 0, 0));
        assert_eq!(selection.cells_with(a), [(0, 0), (2, 0), (1, 1), (2, 1)]);
        assert!(selection.cells_with(shade(2, 1, 0)).is_empty());

        let nothing = Ranked::new(0, 0, 0, Vec::new());
        let selection = select(&nothing, &plain(&GlyphChoices::default(), 50, 1));
        assert_eq!((selection.cols(), selection.rows()), (0, 0));
        assert!(selection.cells_with(a).is_empty());
    }

    #[test]
    fn a_flat_target_is_written_with_one_spelling() {
        let a = shade(1, 1, 0);
        let ranked = ranked_of_shades(2, 1, 4, &[Some(a), Some(Shade::flat(2))]);
        // A flat whose ink is not its background (a rule built by hand).
        let rules = [Rule {
            from: a,
            to: Shade {
                glyph: None,
                fg: 1,
                bg: 3,
            },
        }];
        let selection = select(
            &ranked,
            &Choices {
                glyphs: &GlyphChoices::default(),
                rules: &rules,
                variants: 0,
                seed: 0,
            },
        );
        assert_eq!(selection.shade(0, 0), Some(Shade::flat(3)));
        assert_eq!(selection.cells_with(Shade::flat(3)), [(0, 0)]);
    }

    #[test]
    fn costs_that_are_odd_never_panic_and_always_leave_a_candidate() {
        let costs = [
            f32::NAN,
            -1.0,
            -0.001,
            0.0,
            1e-9,
            0.5,
            f32::INFINITY,
            f32::MAX,
        ];
        let candidates: Vec<Candidate> = costs
            .iter()
            .enumerate()
            .map(|(at, &cost)| candidate(Some(at as u32), 1, 0, cost))
            .collect();
        let ranked = uniform(6, 6, &candidates);
        let mut glyphs = GlyphChoices::default();
        glyphs.favour(glyph(3));
        glyphs.favour(glyph(0));
        glyphs.ban(glyph(5));
        for variants in [0, 1, 50, 100, 255] {
            for favourites in [false, true] {
                let none = GlyphChoices::default();
                let selection = select(
                    &ranked,
                    &plain(if favourites { &glyphs } else { &none }, variants, 11),
                );
                for y in 0..6 {
                    for x in 0..6 {
                        let shade = selection.shade(x, y).expect("every cell is filled");
                        let id = shade.glyph.expect("a candidate with a glyph").0;
                        assert!(id < 8 && id != 5, "glyph {id} is no candidate or is banned");
                    }
                }
            }
        }
    }

    #[test]
    fn a_ranking_of_the_wrong_length_is_refused() {
        let result = std::panic::catch_unwind(|| Ranked::new(2, 2, 1, vec![None; 3]));
        assert!(result.is_err());
    }
}
