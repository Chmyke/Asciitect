//! ROLE: Convert local outline fonts into reusable monochrome glyph sheets.
//! INVARIANTS: Imports are pure; Unicode order and character-based IDs are deterministic.

use std::fmt;
use std::sync::Arc;

use ab_glyph_rasterizer::{Rasterizer, point};
use asciitect_core::{Font, GlyphId, MAX_CELL_SIZE};
use ttf_parser::Face;

use crate::job::{Job, Progress, Step};

mod cff_table;
mod charstrings;
mod components;
#[cfg(test)]
mod fuzz;
mod outline;
#[cfg(test)]
mod test_fonts;
use charstrings::Charstrings;
use components::Components;
use outline::Outline;

/// Largest font file an import accepts, in bytes (16 MiB).
pub const MAX_IMPORT_BYTES: usize = 16 * 1024 * 1024;
/// Most characters one import may produce: as many glyphs as a font holds.
pub const MAX_IMPORT_GLYPHS: usize = asciitect_core::MAX_GLYPHS;
/// Largest `ImportOptions::pixel_height` accepted.
pub const MAX_PIXEL_HEIGHT: f32 = 256.0;
const MAX_OUTPUT_PIXELS: usize = 64 * 1024 * 1024;
const MAX_RASTER_SIDE: usize = 1024;
const MAX_RASTER_PIXELS: usize = 64 * 1024 * 1024;
const MAX_OUTLINE_COMMANDS: usize = 8192;
const MAX_TOTAL_COMMANDS: usize = 4 * 1024 * 1024;
// The parser's walk through a TrueType glyph, in glyphs visited, component records and points
// read (see `components`). An ordinary glyph walks about one unit per outline command, twice
// that with many curves, plus its components: four times the command limits only refuses what
// they would let through.
const MAX_GLYPH_WALK: usize = 4 * MAX_OUTLINE_COMMANDS;
const MAX_TOTAL_WALK: usize = 4 * MAX_TOTAL_COMMANDS;
// The parser's walk through a CFF glyph, in operators and operands read and charstrings entered
// (see `charstrings`). A curve costs about seven of them, its six operands and its share of an
// operator, and a subroutine call a few more: eight times the command limits only refuses what
// they would let through.
const MAX_CFF_GLYPH_WALK: usize = 8 * MAX_OUTLINE_COMMANDS;
const MAX_CFF_TOTAL_WALK: usize = 8 * MAX_TOTAL_COMMANDS;
const MAX_CMAP_TABLES: u16 = 64;

/// How an outline font is converted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImportOptions {
    /// Cell width, in pixels: 1 to `asciitect_core::MAX_CELL_SIZE`.
    pub cell_w: u32,
    /// Cell height, in pixels: 1 to `asciitect_core::MAX_CELL_SIZE`.
    pub cell_h: u32,
    /// Pixels per em. Glyphs outside the selected cell are clipped.
    pub pixel_height: f32,
    /// Minimum coverage from 1 to 255; zero would turn empty pixels on.
    pub threshold: u8,
}

impl Default for ImportOptions {
    /// The settings the font panel opens with and the command line uses unless told otherwise:
    /// cells of 8 by 16, 14 pixels per em, threshold 128.
    fn default() -> Self {
        Self {
            cell_w: 8,
            cell_h: 16,
            pixel_height: 14.0,
            threshold: 128,
        }
    }
}

/// Why a font import failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportError {
    /// A cell side is outside 1 to `asciitect_core::MAX_CELL_SIZE`, the pixel height is not a
    /// finite number above 0 and at most `MAX_PIXEL_HEIGHT`, or the threshold is 0.
    InvalidOptions,
    /// The file is larger than `MAX_IMPORT_BYTES`.
    FileTooLarge,
    /// The file is not an outline font this importer can read, or it is malformed.
    InvalidFont,
    /// The font maps no non-control Unicode character.
    NoCharacters,
    /// The font maps more than `MAX_IMPORT_GLYPHS` characters.
    TooManyGlyphs,
    /// The font needs more pixels, outline commands, parser work or character maps than an
    /// import allows.
    ResourceLimit,
    /// A step was asked of an import that already ended.
    Finished,
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOptions => write!(
                f,
                "Use cells from 1 to {MAX_CELL_SIZE} pixels, a finite pixel height above 0 and at most {MAX_PIXEL_HEIGHT}, and a threshold from 1 to 255."
            ),
            Self::FileTooLarge => write!(
                f,
                "Font file exceeds the {} MiB import limit.",
                MAX_IMPORT_BYTES / 1024 / 1024
            ),
            Self::InvalidFont => write!(f, "This file is not a valid supported outline font."),
            Self::NoCharacters => write!(
                f,
                "This font has no supported non-control Unicode characters."
            ),
            Self::TooManyGlyphs => write!(
                f,
                "Font exceeds the {MAX_IMPORT_GLYPHS} character import limit."
            ),
            Self::ResourceLimit => write!(
                f,
                "Font exceeds an import resource limit (64 Mi pixels, 1024 pixels per raster side, 8192 outline commands per glyph, 4 Mi commands in total, 32 Ki glyph parts walked per glyph, 16 Mi in total, 64 Ki charstring operations per glyph, 32 Mi in total, or 64 character maps). Try smaller cells or a smaller pixel height."
            ),
            Self::Finished => write!(f, "This import already finished."),
        }
    }
}

impl std::error::Error for ImportError {}

/// Converts a whole outline font at once: a loop over [`FontImportJob`].
///
/// Imports every mapped non-control Unicode character, including spaces, in codepoint order.
/// A collection uses its first face. Characters retain their advance-centered placement and
/// share a baseline; the line's ascent/descent box is centered vertically within the cell.
pub fn import_ttf(bytes: &[u8], options: ImportOptions) -> Result<Font, ImportError> {
    let mut job = FontImportJob::new(Arc::from(bytes), options)?;
    loop {
        if let Step::Done { output, .. } = job.step()? {
            return Ok(output);
        }
    }
}

/// Characters looked up per step: the walk covers every Unicode scalar, whatever the font holds.
const CODEPOINTS_PER_STEP: u32 = 16 * 1024;
/// Glyphs drawn per step.
const GLYPHS_PER_STEP: usize = 64;

// Cost model, in the units of the GIF export (see `WRITE_PER_DRAWN_PIXEL`: a million of them
// take about 7 to 10 ms on the desktop in release):
/// A codepoint looked up in the character map.
const LOOKUP_COST: u64 = 7;
/// The fixed part of a glyph drawn: the outline is read and a raster is allocated. Each glyph
/// also counts a quarter unit per pixel and one per outline command.
const GLYPH_COST: u64 = 150;

/// An import that advances one piece at a time: first the characters the font maps, a range of
/// codepoints per step, then a pack of glyphs per step. The font stays parsed only for the
/// length of a step. Dropping the job cancels it. The number of lookup steps is fixed, but
/// the number of drawing steps is only known once the lookup is over: until then the total
/// counts one drawing step, the least there can be.
pub struct FontImportJob {
    bytes: Arc<[u8]>,
    options: ImportOptions,
    codepoints_per_step: u32,
    glyphs_per_step: usize,
    state: ImportState,
    progress: Progress,
}

enum ImportState {
    Lookup(Lookup),
    Draw(Box<Draw>),
    Finished,
}

struct Lookup {
    next: u32,
    characters: Vec<(char, ttf_parser::GlyphId)>,
}

struct Draw {
    characters: Vec<(char, ttf_parser::GlyphId)>,
    next: usize,
    font: Font,
    budget: Budget,
    scale: f32,
    baseline: f32,
}

impl FontImportJob {
    /// Checks the options and the file now, so a doomed import never starts.
    pub fn new(bytes: Arc<[u8]>, options: ImportOptions) -> Result<Self, ImportError> {
        let cells = 1..=MAX_CELL_SIZE;
        if !cells.contains(&options.cell_w)
            || !cells.contains(&options.cell_h)
            || !options.pixel_height.is_finite()
            || options.pixel_height <= 0.0
            || options.pixel_height > MAX_PIXEL_HEIGHT
            || options.threshold == 0
        {
            return Err(ImportError::InvalidOptions);
        }
        if bytes.len() > MAX_IMPORT_BYTES {
            return Err(ImportError::FileTooLarge);
        }
        let source = Face::parse(&bytes, 0).map_err(|_| ImportError::InvalidFont)?;
        if Outlines::of(&source) == Outlines::Absent {
            return Err(ImportError::InvalidFont);
        }
        Ok(Self {
            bytes,
            options,
            codepoints_per_step: CODEPOINTS_PER_STEP,
            glyphs_per_step: GLYPHS_PER_STEP,
            state: ImportState::Lookup(Lookup {
                next: 0,
                characters: Vec::new(),
            }),
            progress: Progress {
                done: 0,
                total: lookup_steps(CODEPOINTS_PER_STEP) + 1,
            },
        })
    }

    /// Changes how much one step covers; the result never depends on it.
    #[cfg(test)]
    pub(crate) fn with_step_sizes(mut self, codepoints: u32, glyphs: usize) -> Self {
        self.codepoints_per_step = codepoints.max(1);
        self.glyphs_per_step = glyphs.max(1);
        self.progress = Progress {
            done: 0,
            total: lookup_steps(self.codepoints_per_step) + 1,
        };
        self
    }

    fn step_state(&mut self) -> Result<Step<Font>, ImportError> {
        let source = Face::parse(&self.bytes, 0).map_err(|_| ImportError::InvalidFont)?;
        let options = self.options;
        match &mut self.state {
            ImportState::Lookup(lookup) => {
                let cmap = source.tables().cmap.ok_or(ImportError::NoCharacters)?;
                if cmap.subtables.len() > MAX_CMAP_TABLES {
                    return Err(ImportError::ResourceLimit);
                }
                let first = lookup.next;
                let end = first
                    .saturating_add(self.codepoints_per_step)
                    .min(char::MAX as u32 + 1);
                // WHY: Walking Unicode scalars bounds work even when a malformed cmap advertises
                // billions of codepoints; iterating a library's cmap callback cannot stop early.
                for ch in (first..end)
                    .filter_map(char::from_u32)
                    .filter(|ch| !ch.is_control())
                {
                    if let Some(id) = source.glyph_index(ch).filter(|id| id.0 != 0) {
                        if id.0 >= source.number_of_glyphs() {
                            return Err(ImportError::InvalidFont);
                        }
                        lookup.characters.push((ch, id));
                        check_output_budget(lookup.characters.len(), options)?;
                    }
                }
                lookup.next = end;
                let cost = u64::from(end - first) * LOOKUP_COST;
                if end <= char::MAX as u32 {
                    return Ok(Step::Pending { cost });
                }
                check_output_budget(lookup.characters.len(), options)?;
                let scale = options.pixel_height / f32::from(source.units_per_em());
                let ascent = f32::from(source.ascender()) * scale;
                let descent = f32::from(source.descender()) * scale;
                let baseline = (options.cell_h as f32 - (ascent - descent)) / 2.0 + ascent;
                let font = Font::new(options.cell_w, options.cell_h)
                    .map_err(|_| ImportError::InvalidOptions)?;
                let packs = lookup.characters.len().div_ceil(self.glyphs_per_step);
                self.progress.total = lookup_steps(self.codepoints_per_step)
                    + u32::try_from(packs).unwrap_or(u32::MAX);
                self.state = ImportState::Draw(Box::new(Draw {
                    characters: std::mem::take(&mut lookup.characters),
                    next: 0,
                    font,
                    budget: Budget {
                        pixels: MAX_RASTER_PIXELS,
                        commands: MAX_TOTAL_COMMANDS,
                        walk: Outlines::of(&source).total_walk(),
                    },
                    scale,
                    baseline,
                }));
                Ok(Step::Pending { cost })
            }
            ImportState::Draw(draw) => {
                let end = draw
                    .next
                    .saturating_add(self.glyphs_per_step)
                    .min(draw.characters.len());
                let mut cost = 0u64;
                // Found once per step: the table directory can hold 65 535 records.
                let pricing = Pricing::new(&source);
                for index in draw.next..end {
                    let (ch, id) = draw.characters[index];
                    let before = (draw.budget.pixels, draw.budget.commands);
                    let bits = rasterize(
                        &source,
                        &pricing,
                        id,
                        draw.scale,
                        draw.baseline,
                        options,
                        &mut draw.budget,
                    )?;
                    draw.font
                        .insert(GlyphId(ch as u32), Some(ch), bits)
                        .map_err(|_| ImportError::InvalidFont)?;
                    let pixels = u64::from(options.cell_w * options.cell_h)
                        + (before.0 - draw.budget.pixels) as u64;
                    cost += GLYPH_COST + pixels / 4 + (before.1 - draw.budget.commands) as u64;
                }
                draw.next = end;
                if end < draw.characters.len() {
                    return Ok(Step::Pending { cost });
                }
                let ImportState::Draw(draw) =
                    std::mem::replace(&mut self.state, ImportState::Finished)
                else {
                    return Err(ImportError::InvalidFont);
                };
                Ok(Step::Done {
                    cost,
                    output: draw.font,
                })
            }
            ImportState::Finished => Err(ImportError::Finished),
        }
    }
}

impl Job for FontImportJob {
    type Output = Font;
    type Error = ImportError;

    /// A range of codepoints looked up, or a pack of glyphs drawn. A failure ends the job.
    fn step(&mut self) -> Result<Step<Font>, ImportError> {
        let step = self.step_state();
        match &step {
            Ok(_) => self.progress.done += 1,
            Err(_) => self.state = ImportState::Finished,
        }
        step
    }

    fn progress(&self) -> Progress {
        self.progress
    }
}

/// How many steps walk every Unicode scalar at `per_step` codepoints each.
fn lookup_steps(per_step: u32) -> u32 {
    (char::MAX as u32 + 1).div_ceil(per_step)
}

fn check_output_budget(count: usize, options: ImportOptions) -> Result<(), ImportError> {
    if count == 0 {
        return Err(ImportError::NoCharacters);
    }
    if count > MAX_IMPORT_GLYPHS {
        return Err(ImportError::TooManyGlyphs);
    }
    let pixels = count.checked_mul((options.cell_w * options.cell_h) as usize);
    if pixels.is_none_or(|pixels| pixels > MAX_OUTPUT_PIXELS) {
        return Err(ImportError::ResourceLimit);
    }
    Ok(())
}

struct Budget {
    pixels: usize,
    commands: usize,
    walk: usize,
}

/// The table the parser outlines the glyphs of a font from: the `glyf` table whenever the font
/// has one, whatever else it holds, and the `CFF ` table otherwise. The importer asks it here and
/// nowhere else, so that what it budgets and what it prices is what the parser walks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outlines {
    Glyf,
    Cff,
    /// Neither table: the parser draws nothing, and the importer refuses the font.
    Absent,
}

impl Outlines {
    fn of(source: &Face<'_>) -> Self {
        let tables = source.tables();
        if tables.glyf.is_some() {
            Self::Glyf
        } else if tables.cff.is_some() {
            Self::Cff
        } else {
            Self::Absent
        }
    }

    /// How much work of the parser through these outlines one import may take in all.
    fn total_walk(self) -> usize {
        match self {
            Self::Glyf => MAX_TOTAL_WALK,
            Self::Cff => MAX_CFF_TOTAL_WALK,
            Self::Absent => 0,
        }
    }
}

/// What prices the walk of the parser through a glyph before the parser makes it: the composite
/// glyphs of a TrueType font, the charstrings of a CFF font.
struct Pricing<'a> {
    outlines: Outlines,
    components: Option<Components<'a>>,
    charstrings: Option<Charstrings<'a>>,
}

impl<'a> Pricing<'a> {
    fn new(source: &Face<'a>) -> Self {
        Self {
            outlines: Outlines::of(source),
            components: Components::new(source),
            charstrings: Charstrings::new(source),
        }
    }

    /// The work the parser does to outline `id`, which the caller takes from its budget before
    /// the parser does it. Outlines that cannot be priced here are refused.
    fn walk(&self, id: ttf_parser::GlyphId) -> Result<usize, ImportError> {
        match self.outlines {
            Outlines::Glyf => {
                let components = self.components.as_ref().ok_or(ImportError::ResourceLimit)?;
                let walk = components.cost(id, MAX_GLYPH_WALK);
                if walk > MAX_GLYPH_WALK {
                    return Err(ImportError::ResourceLimit);
                }
                Ok(walk)
            }
            Outlines::Cff => {
                let charstrings = self
                    .charstrings
                    .as_ref()
                    .ok_or(ImportError::ResourceLimit)?;
                let walk = charstrings.walk(id, MAX_CFF_GLYPH_WALK).cost;
                if walk > MAX_CFF_GLYPH_WALK {
                    return Err(ImportError::ResourceLimit);
                }
                Ok(walk)
            }
            Outlines::Absent => Ok(0),
        }
    }
}

fn rasterize(
    source: &Face<'_>,
    pricing: &Pricing<'_>,
    id: ttf_parser::GlyphId,
    scale: f32,
    baseline: f32,
    options: ImportOptions,
    budget: &mut Budget,
) -> Result<Vec<bool>, ImportError> {
    let mut bits = vec![false; (options.cell_w * options.cell_h) as usize];
    // The parser's walk is priced before it is made.
    let walk = pricing.walk(id)?;
    budget.walk = budget
        .walk
        .checked_sub(walk)
        .ok_or(ImportError::ResourceLimit)?;
    let mut outline = Outline::default();
    let bounds = source.outline_glyph(id, &mut outline);
    if outline.exceeded() {
        return Err(ImportError::ResourceLimit);
    }
    budget.commands = budget
        .commands
        .checked_sub(outline.command_count())
        .ok_or(ImportError::ResourceLimit)?;
    let Some(bounds) = bounds else {
        return Ok(bits);
    };
    let left = (f32::from(bounds.x_min) * scale).floor();
    let top = (-f32::from(bounds.y_max) * scale).floor();
    let width = (f32::from(bounds.x_max) * scale).ceil() - left;
    let height = (-f32::from(bounds.y_min) * scale).ceil() - top;
    if width > MAX_RASTER_SIDE as f32 || height > MAX_RASTER_SIDE as f32 {
        return Err(ImportError::ResourceLimit);
    }
    budget.pixels = budget
        .pixels
        .checked_sub(width as usize * height as usize)
        .ok_or(ImportError::ResourceLimit)?;
    let mut raster = Rasterizer::new(width as usize, height as usize);
    outline.draw(&mut raster, scale, point(-left, -top))?;
    let advance = f32::from(source.glyph_hor_advance(id).unwrap_or(0)) * scale;
    let x_offset = ((options.cell_w as f32 - advance) / 2.0).round() as i32 + left as i32;
    let y_offset = baseline.round() as i32 + top as i32;
    raster.for_each_pixel_2d(|x, y, coverage| {
        let x = x as i32 + x_offset;
        let y = y as i32 + y_offset;
        if (0..options.cell_w as i32).contains(&x) && (0..options.cell_h as i32).contains(&y) {
            bits[(y as u32 * options.cell_w + x as u32) as usize] =
                (coverage * 255.0) as u8 >= options.threshold;
        }
    });
    Ok(bits)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_default_settings_are_the_ones_the_application_always_had() {
        let options = super::ImportOptions::default();
        assert_eq!((options.cell_w, options.cell_h), (8, 16));
        assert_eq!(options.pixel_height, 14.0);
        assert_eq!(options.threshold, 128);
    }

    use super::test_fonts::{Cff, glyf_tables, sfnt};
    use super::*;
    use crate::{read_font_file, write_font_file};

    const TEST_FONT: &[u8] = include_bytes!("../assets/Abel-Regular.ttf");

    fn options() -> ImportOptions {
        ImportOptions {
            cell_w: 16,
            cell_h: 24,
            pixel_height: 20.0,
            threshold: 128,
        }
    }

    fn with_cmap_range(first: u32, last: u32, glyph: u32) -> Vec<u8> {
        with_cmap_tables(1, first, last, glyph)
    }

    /// The test font with a character map of `tables` encoding records, the first one Unicode
    /// and the others Macintosh Roman, all pointing at the same subtable that maps `first` to
    /// `last` to `glyph`.
    fn with_cmap_tables(tables: u16, first: u32, last: u32, glyph: u32) -> Vec<u8> {
        let subtable = 4 + 8 * u32::from(tables);
        let mut cmap = [0, tables]
            .iter()
            .flat_map(|w| w.to_be_bytes())
            .collect::<Vec<_>>();
        for index in 0..tables {
            let (platform, encoding) = if index == 0 { (0u16, 6u16) } else { (1, 0) };
            cmap.extend_from_slice(&platform.to_be_bytes());
            cmap.extend_from_slice(&encoding.to_be_bytes());
            cmap.extend_from_slice(&subtable.to_be_bytes());
        }
        cmap.extend_from_slice(&[0, 13, 0, 0]);
        for word in [28, 0, 1, first, last, glyph] {
            cmap.extend_from_slice(&word.to_be_bytes());
        }
        let mut bytes = TEST_FONT.to_vec();
        let record = table_record(&bytes, b"cmap");
        let offset = bytes.len() as u32;
        bytes[record + 8..record + 12].copy_from_slice(&offset.to_be_bytes());
        bytes[record + 12..record + 16].copy_from_slice(&(cmap.len() as u32).to_be_bytes());
        bytes.extend(cmap);
        bytes
    }

    /// Where the table directory of `bytes` describes `tag`.
    fn table_record(bytes: &[u8], tag: &[u8; 4]) -> usize {
        let tables = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
        (12..12 + tables * 16)
            .step_by(16)
            .find(|&offset| &bytes[offset..offset + 4] == tag)
            .unwrap()
    }

    #[test]
    fn aliases_and_supplementary_characters_are_not_lost() {
        let bytes = with_cmap_range(0x10000, 0x10002, 1);
        let font = import_ttf(&bytes, options()).unwrap();
        assert_eq!(font.glyphs().len(), 3);
        assert_eq!(
            font.glyphs().iter().map(|g| g.id().0).collect::<Vec<_>>(),
            vec![0x10000, 0x10001, 0x10002]
        );
    }

    #[test]
    fn rejects_excessive_character_counts_without_partial_import() {
        let bytes = with_cmap_range(0x10000, 0x10000 + MAX_IMPORT_GLYPHS as u32, 1);
        assert_eq!(
            import_ttf(&bytes, options()),
            Err(ImportError::TooManyGlyphs)
        );
        assert_eq!(
            import_ttf(
                &bytes,
                ImportOptions {
                    cell_w: 64,
                    cell_h: 64,
                    ..options()
                }
            ),
            Err(ImportError::ResourceLimit)
        );
        assert_eq!(
            import_ttf(&with_cmap_range(0, 31, 1), options()),
            Err(ImportError::NoCharacters)
        );
        assert_eq!(
            import_ttf(&with_cmap_range(65, 65, u16::MAX as u32), options()),
            Err(ImportError::InvalidFont)
        );
    }

    #[test]
    fn rejects_glyph_geometry_before_allocating_a_large_raster() {
        let mut bytes = TEST_FONT.to_vec();
        let tables = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
        let record = (12..12 + tables * 16)
            .step_by(16)
            .find(|&offset| &bytes[offset..offset + 4] == b"head")
            .unwrap();
        let head = u32::from_be_bytes(bytes[record + 8..record + 12].try_into().unwrap()) as usize;
        bytes[head + 18..head + 20].copy_from_slice(&16_u16.to_be_bytes());
        assert_eq!(
            import_ttf(
                &bytes,
                ImportOptions {
                    pixel_height: MAX_PIXEL_HEIGHT,
                    ..options()
                }
            ),
            Err(ImportError::ResourceLimit)
        );
    }

    #[test]
    fn imports_unicode_in_stable_order_and_roundtrips() {
        let font = import_ttf(TEST_FONT, options()).unwrap();
        assert_eq!(font, import_ttf(TEST_FONT, options()).unwrap());
        assert_eq!(read_font_file(&write_font_file(&font)), Ok(font.clone()));
        assert!(font.glyphs().len() > 95);
        for ch in ['A', 'g', 'é', '€'] {
            let id = font.by_char(ch).unwrap();
            assert_eq!(id.0, ch as u32);
            assert!(font.get(id).unwrap().bits().iter().any(|&ink| ink));
        }
        assert!(
            font.glyphs()
                .windows(2)
                .all(|pair| pair[0].ch() < pair[1].ch())
        );
        assert!(
            font.glyphs()
                .iter()
                .all(|glyph| !glyph.ch().unwrap().is_control())
        );
        let space = font.get(font.by_char(' ').unwrap()).unwrap();
        assert!(space.bits().iter().all(|&ink| !ink));
    }

    /// FNV-1a, 64 bits: pins a file's text without a hashing dependency.
    fn fnv1a(text: &str) -> u64 {
        text.bytes().fold(0xcbf29ce484222325u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        })
    }

    #[test]
    fn the_font_file_is_the_one_the_one_shot_import_used_to_write() {
        // Read off the implementation that preceded FontImportJob.
        for (cell_w, cell_h, pixel_height, threshold, hash) in [
            (8, 16, 14.0, 128, 0x090a85fffc19e432),
            (16, 24, 20.0, 128, 0xba33f4ebb10159e8),
            (1, 1, 20.0, 1, 0x4cea9d50c1774a16),
            (64, 64, 256.0, 255, 0x3d472e2a9c8cb596),
        ] {
            let font = import_ttf(
                TEST_FONT,
                ImportOptions {
                    cell_w,
                    cell_h,
                    pixel_height,
                    threshold,
                },
            )
            .unwrap();
            assert_eq!(font.glyphs().len(), 248);
            assert_eq!(fnv1a(&write_font_file(&font)), hash, "{cell_w}x{cell_h}");
        }
    }

    /// Runs a job to its end; returns the font and every step's cost.
    fn run(job: &mut FontImportJob) -> (Font, Vec<u64>) {
        let mut costs = Vec::new();
        loop {
            match job.step().unwrap() {
                Step::Pending { cost } => costs.push(cost),
                Step::Done { cost, output } => {
                    costs.push(cost);
                    return (output, costs);
                }
            }
        }
    }

    #[test]
    fn the_size_of_a_step_never_changes_the_font_and_the_total_cost_is_a_count() {
        let whole = import_ttf(TEST_FONT, options()).unwrap();
        let mut totals = Vec::new();
        for (codepoints, glyphs) in [(1 << 20, usize::MAX), (4096, 1), (0x20000, 7), (65, 1000)] {
            let mut job = FontImportJob::new(Arc::from(TEST_FONT), options())
                .unwrap()
                .with_step_sizes(codepoints, glyphs);
            let (font, costs) = run(&mut job);
            assert_eq!(font, whole, "{codepoints} codepoints, {glyphs} glyphs");
            totals.push(costs.iter().sum::<u64>());
        }
        assert!(
            totals.windows(2).all(|pair| pair[0] == pair[1]),
            "pricing must not depend on how the work is cut: {totals:?}"
        );
        assert!(totals[0] > 0);
    }

    #[test]
    fn progress_counts_every_step_and_learns_the_drawing_steps_when_the_lookup_ends() {
        let mut job = FontImportJob::new(Arc::from(TEST_FONT), options()).unwrap();
        let lookups = lookup_steps(CODEPOINTS_PER_STEP);
        assert_eq!(lookups, 68);
        // Until the lookup is over the total is a lower bound: the walk, and one drawing step.
        assert_eq!(
            job.progress(),
            Progress {
                done: 0,
                total: lookups + 1
            }
        );
        let mut seen = Vec::new();
        loop {
            let before = job.progress();
            let finished = matches!(job.step().unwrap(), Step::Done { .. });
            let after = job.progress();
            assert_eq!(after.done, before.done + 1);
            assert!(after.total >= before.total, "the total never shrinks");
            seen.push(after);
            if finished {
                break;
            }
            assert!(
                after.done < after.total,
                "only the last step reaches the total"
            );
        }
        let packs = 248usize.div_ceil(GLYPHS_PER_STEP) as u32;
        let last = *seen.last().unwrap();
        assert_eq!(last.total, lookups + packs);
        assert_eq!(last.done, last.total);
        // The total changes once, on the step that ends the lookup.
        let changes = seen
            .windows(2)
            .filter(|pair| pair[0].total != pair[1].total)
            .count();
        assert_eq!(changes, 1);
        assert_eq!(seen[lookups as usize - 1].total, lookups + packs);
        assert_eq!(seen[lookups as usize - 2].total, lookups + 1);
    }

    #[test]
    fn a_finished_or_failed_job_refuses_steps_and_a_dropped_one_leaves_nothing() {
        let mut job = FontImportJob::new(Arc::from(TEST_FONT), options()).unwrap();
        run(&mut job);
        assert_eq!(job.step().err(), Some(ImportError::Finished));
        let mut job = FontImportJob::new(Arc::from(TEST_FONT), options()).unwrap();
        assert!(matches!(job.step().unwrap(), Step::Pending { .. }));
        drop(job);
        // The broken character is found by the fifth lookup step, after four that succeed.
        let broken = with_cmap_range(0x10000, 0x10000, u16::MAX as u32);
        let mut job = FontImportJob::new(Arc::from(broken), options()).unwrap();
        let error = loop {
            match job.step() {
                Ok(Step::Pending { .. }) => {}
                Ok(Step::Done { .. }) => panic!("a glyph outside the font cannot import"),
                Err(error) => break error,
            }
        };
        assert_eq!(error, ImportError::InvalidFont);
        assert_eq!(job.progress().done, 4, "the failed step is not counted");
        assert_eq!(job.step().err(), Some(ImportError::Finished));
    }

    #[test]
    fn a_doomed_import_is_refused_before_the_first_step() {
        let bad = ImportOptions {
            threshold: 0,
            ..options()
        };
        assert!(matches!(
            FontImportJob::new(Arc::from(TEST_FONT), bad),
            Err(ImportError::InvalidOptions)
        ));
        assert!(matches!(
            FontImportJob::new(Arc::from(&b"not a font"[..]), options()),
            Err(ImportError::InvalidFont)
        ));
    }

    #[test]
    fn rejects_invalid_bytes_and_options_without_panicking() {
        for data in [&[][..], b"not a font", &TEST_FONT[..24]] {
            assert_eq!(import_ttf(data, options()), Err(ImportError::InvalidFont));
        }
        for (cell_w, cell_h, pixel_height, threshold) in [
            (0, 8, 8.0, 128),
            (65, 8, 8.0, 128),
            (8, 0, 8.0, 128),
            (8, 65, 8.0, 128),
            (8, 8, 0.0, 128),
            (8, 8, f32::NAN, 128),
            (8, 8, f32::INFINITY, 128),
            (8, 8, MAX_PIXEL_HEIGHT + 1.0, 128),
            (8, 8, 8.0, 0),
        ] {
            assert_eq!(
                import_ttf(
                    TEST_FONT,
                    ImportOptions {
                        cell_w,
                        cell_h,
                        pixel_height,
                        threshold
                    }
                ),
                Err(ImportError::InvalidOptions)
            );
        }
        assert_eq!(
            import_ttf(&vec![0; MAX_IMPORT_BYTES + 1], options()),
            Err(ImportError::FileTooLarge)
        );
        // The limit itself is allowed: these bytes are read, and are not a font.
        assert_eq!(
            import_ttf(&vec![0; MAX_IMPORT_BYTES], options()),
            Err(ImportError::InvalidFont)
        );
    }

    #[test]
    fn threshold_changes_ink_without_changing_metrics_or_characters() {
        let low = import_ttf(
            TEST_FONT,
            ImportOptions {
                threshold: 1,
                ..options()
            },
        )
        .unwrap();
        let high = import_ttf(
            TEST_FONT,
            ImportOptions {
                threshold: 255,
                ..options()
            },
        )
        .unwrap();
        let ink = |font: &Font| {
            font.glyphs()
                .iter()
                .flat_map(|g| g.bits())
                .filter(|&&bit| bit)
                .count()
        };
        assert!(ink(&low) > ink(&high));
        assert_eq!(low.glyphs().len(), high.glyphs().len());
        for (a, b) in low.glyphs().iter().zip(high.glyphs()) {
            assert_eq!((a.id(), a.ch()), (b.id(), b.ch()));
            assert!(a.bits().iter().zip(b.bits()).all(|(&a, &b)| !b || a));
        }
    }

    #[test]
    fn cells_clip_large_glyphs_and_preserve_a_common_baseline() {
        let font = import_ttf(TEST_FONT, options()).unwrap();
        let bottom = |ch| {
            let glyph = font.get(font.by_char(ch).unwrap()).unwrap();
            glyph.bits().iter().rposition(|&bit| bit).unwrap() / font.cell_w() as usize
        };
        assert!(bottom('g') > bottom('H'));
        let clipped = import_ttf(
            TEST_FONT,
            ImportOptions {
                cell_w: 1,
                cell_h: 1,
                ..options()
            },
        )
        .unwrap();
        assert!(clipped.glyphs().iter().all(|glyph| glyph.bits().len() == 1));
    }

    #[test]
    fn each_import_error_tells_the_user_what_was_wrong() {
        for (error, message) in [
            (
                ImportError::InvalidOptions,
                "Use cells from 1 to 64 pixels, a finite pixel height above 0 and at most 256, \
                 and a threshold from 1 to 255.",
            ),
            (
                ImportError::FileTooLarge,
                "Font file exceeds the 16 MiB import limit.",
            ),
            (
                ImportError::InvalidFont,
                "This file is not a valid supported outline font.",
            ),
            (
                ImportError::NoCharacters,
                "This font has no supported non-control Unicode characters.",
            ),
            (
                ImportError::TooManyGlyphs,
                "Font exceeds the 65536 character import limit.",
            ),
            (
                ImportError::ResourceLimit,
                "Font exceeds an import resource limit (64 Mi pixels, 1024 pixels per raster \
                 side, 8192 outline commands per glyph, 4 Mi commands in total, 32 Ki glyph parts \
                 walked per glyph, 16 Mi in total, 64 Ki charstring operations per glyph, 32 Mi \
                 in total, or 64 character maps). Try smaller cells or a smaller pixel height.",
            ),
            (ImportError::Finished, "This import already finished."),
        ] {
            assert_eq!(error.to_string(), message);
        }
        // The resource message names the limits in force.
        assert_eq!(
            (
                MAX_OUTPUT_PIXELS >> 20,
                MAX_RASTER_PIXELS >> 20,
                MAX_RASTER_SIDE,
                MAX_OUTLINE_COMMANDS,
                MAX_TOTAL_COMMANDS >> 20,
                MAX_GLYPH_WALK >> 10,
                MAX_TOTAL_WALK >> 20,
                MAX_CFF_GLYPH_WALK >> 10,
                MAX_CFF_TOTAL_WALK >> 20,
                MAX_CMAP_TABLES,
            ),
            (64, 64, 1024, 8192, 4, 32, 16, 64, 32, 64)
        );
    }

    #[test]
    fn a_font_starts_with_the_walk_budget_of_the_outlines_it_has() {
        let walk_budget = |bytes: &[u8]| {
            let mut job = FontImportJob::new(Arc::from(bytes), options()).unwrap();
            loop {
                job.step().unwrap();
                if let ImportState::Draw(draw) = &job.state {
                    return draw.budget.walk;
                }
            }
        };
        let cff = Cff {
            charstrings: vec![vec![14], vec![14]],
            ..Cff::default()
        };
        assert_eq!(walk_budget(&cff.otf(&[('A', 1)])), MAX_CFF_TOTAL_WALK);
        assert_eq!(walk_budget(TEST_FONT), MAX_TOTAL_WALK);
        assert_eq!(walk_budget(&font_with_both_outlines()), MAX_TOTAL_WALK);
    }

    /// A font with both kinds of outlines: TrueType ones that draw nothing, and CFF ones that
    /// draw nothing either.
    fn font_with_both_outlines() -> Vec<u8> {
        let cff = Cff {
            charstrings: vec![vec![14], vec![14]],
            ..Cff::default()
        };
        let mut tables = glyf_tables(&[Vec::new(), Vec::new()]);
        tables.push((*b"CFF ", cff.table()));
        sfnt(0x0001_0000, 2, &[('A', 1)], tables, false)
    }

    #[test]
    fn the_parser_outlines_from_glyf_whenever_the_font_has_it() {
        let cff_only = Cff {
            charstrings: vec![vec![14], vec![14]],
            ..Cff::default()
        };
        let neither = sfnt(0x0001_0000, 2, &[('A', 1)], Vec::new(), false);
        let fonts = [
            (TEST_FONT.to_vec(), Outlines::Glyf),
            (font_with_both_outlines(), Outlines::Glyf),
            (cff_only.otf(&[('A', 1)]), Outlines::Cff),
            (neither, Outlines::Absent),
        ];
        for (bytes, expected) in fonts {
            let face = Face::parse(&bytes, 0).unwrap();
            assert_eq!(Outlines::of(&face), expected);
            // What is priced is what the parser walks: the glyphs of a TrueType font, the
            // charstrings of a CFF one, and nothing for a font that draws nothing.
            let pricing = Pricing::new(&face);
            assert_eq!(pricing.components.is_some(), expected == Outlines::Glyf);
            assert_eq!(pricing.charstrings.is_some(), expected == Outlines::Cff);
        }
    }

    #[test]
    fn outlines_that_cannot_be_priced_are_refused_whichever_table_they_come_from() {
        let walk_of = |outlines| {
            let pricing = Pricing {
                outlines,
                components: None,
                charstrings: None,
            };
            pricing.walk(ttf_parser::GlyphId(1))
        };
        assert_eq!(walk_of(Outlines::Glyf), Err(ImportError::ResourceLimit));
        assert_eq!(walk_of(Outlines::Cff), Err(ImportError::ResourceLimit));
        // A font that draws nothing has nothing to price.
        assert_eq!(walk_of(Outlines::Absent), Ok(0));
    }

    #[test]
    fn a_font_without_outlines_the_importer_can_draw_is_refused_before_the_first_step() {
        // Like a bitmap-only font: the file is a font, but has neither `glyf` nor `CFF `.
        let mut bytes = TEST_FONT.to_vec();
        let record = table_record(&bytes, b"glyf");
        bytes[record..record + 4].copy_from_slice(b"EBDT");
        assert!(Face::parse(&bytes, 0).is_ok());
        assert!(matches!(
            FontImportJob::new(Arc::from(bytes), options()),
            Err(ImportError::InvalidFont)
        ));
    }

    #[test]
    fn more_than_64_character_maps_are_refused_before_any_character_is_looked_up() {
        let first_step = |tables| {
            let bytes = with_cmap_tables(tables, 65, 90, 1);
            FontImportJob::new(Arc::from(bytes), options())
                .unwrap()
                .with_step_sizes(1, 1)
                .step()
        };
        assert!(matches!(first_step(64), Ok(Step::Pending { .. })));
        assert!(matches!(first_step(65), Err(ImportError::ResourceLimit)));
    }
}
