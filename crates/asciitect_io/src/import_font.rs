//! ROLE: Convert local outline fonts into reusable monochrome glyph sheets.
//! INVARIANTS: Imports are pure; Unicode order and character-based IDs are deterministic.

use std::fmt;

use ab_glyph_rasterizer::{Rasterizer, point};
use asciitect_core::{Font, GlyphId, MAX_CELL_SIZE};
use ttf_parser::Face;

mod outline;
use outline::Outline;

pub const MAX_IMPORT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_IMPORT_GLYPHS: usize = 65_536;
pub const MAX_PIXEL_HEIGHT: f32 = 256.0;
const MAX_OUTPUT_PIXELS: usize = 64 * 1024 * 1024;
const MAX_RASTER_SIDE: usize = 1024;
const MAX_RASTER_PIXELS: usize = 64 * 1024 * 1024;
const MAX_OUTLINE_COMMANDS: usize = 8192;
const MAX_TOTAL_COMMANDS: usize = 4 * 1024 * 1024;
const MAX_CMAP_TABLES: u16 = 64;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImportOptions {
    pub cell_w: u32,
    pub cell_h: u32,
    /// Pixels per em. Glyphs outside the selected cell are clipped.
    pub pixel_height: f32,
    /// Minimum coverage from 1 to 255; zero would turn empty pixels on.
    pub threshold: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportError {
    InvalidOptions,
    FileTooLarge,
    InvalidFont,
    NoCharacters,
    TooManyGlyphs,
    ResourceLimit,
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
                "Font exceeds an import resource limit (64 Mi pixels, 1024 pixels per raster side, 8192 outline commands per glyph, 4 Mi commands in total, or 64 character maps). Try smaller cells or a smaller pixel height."
            ),
        }
    }
}

impl std::error::Error for ImportError {}

/// Imports every mapped non-control Unicode character, including spaces, in codepoint order.
/// A collection uses its first face. Characters retain their advance-centered placement and
/// share a baseline; the line's ascent/descent box is centered vertically within the cell.
pub fn import_ttf(bytes: &[u8], options: ImportOptions) -> Result<Font, ImportError> {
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
    let source = Face::parse(bytes, 0).map_err(|_| ImportError::InvalidFont)?;
    if source.tables().glyf.is_none() && source.tables().cff.is_none() {
        return Err(ImportError::InvalidFont);
    }
    convert(&source, options)
}

fn convert(source: &Face<'_>, options: ImportOptions) -> Result<Font, ImportError> {
    let characters = characters(source, options)?;
    let scale = options.pixel_height / f32::from(source.units_per_em());
    let ascent = f32::from(source.ascender()) * scale;
    let descent = f32::from(source.descender()) * scale;
    let baseline = (options.cell_h as f32 - (ascent - descent)) / 2.0 + ascent;
    let mut font =
        Font::new(options.cell_w, options.cell_h).map_err(|_| ImportError::InvalidOptions)?;
    let mut budget = Budget {
        pixels: MAX_RASTER_PIXELS,
        commands: MAX_TOTAL_COMMANDS,
    };
    for (ch, id) in characters {
        let bits = rasterize(source, id, scale, baseline, options, &mut budget)?;
        font.insert(GlyphId(ch as u32), Some(ch), bits)
            .map_err(|_| ImportError::InvalidFont)?;
    }
    Ok(font)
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

fn characters(
    source: &Face<'_>,
    options: ImportOptions,
) -> Result<Vec<(char, ttf_parser::GlyphId)>, ImportError> {
    let cmap = source.tables().cmap.ok_or(ImportError::NoCharacters)?;
    if cmap.subtables.len() > MAX_CMAP_TABLES {
        return Err(ImportError::ResourceLimit);
    }
    let mut characters = Vec::new();
    // WHY: Walking Unicode scalars bounds work even when a malformed cmap advertises
    // billions of codepoints; iterating a library's cmap callback cannot stop early.
    for ch in (0..=char::MAX as u32)
        .filter_map(char::from_u32)
        .filter(|ch| !ch.is_control())
    {
        if let Some(id) = source.glyph_index(ch).filter(|id| id.0 != 0) {
            if id.0 >= source.number_of_glyphs() {
                return Err(ImportError::InvalidFont);
            }
            characters.push((ch, id));
            check_output_budget(characters.len(), options)?;
        }
    }
    check_output_budget(characters.len(), options)?;
    Ok(characters)
}

struct Budget {
    pixels: usize,
    commands: usize,
}

fn rasterize(
    source: &Face<'_>,
    id: ttf_parser::GlyphId,
    scale: f32,
    baseline: f32,
    options: ImportOptions,
    budget: &mut Budget,
) -> Result<Vec<bool>, ImportError> {
    let mut bits = vec![false; (options.cell_w * options.cell_h) as usize];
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
        let mut cmap = vec![0, 0, 0, 1, 0, 0, 0, 6, 0, 0, 0, 12, 0, 13, 0, 0];
        for word in [28, 0, 1, first, last, glyph] {
            cmap.extend_from_slice(&word.to_be_bytes());
        }
        let mut bytes = TEST_FONT.to_vec();
        let tables = u16::from_be_bytes([bytes[4], bytes[5]]) as usize;
        let record = (12..12 + tables * 16)
            .step_by(16)
            .find(|&offset| &bytes[offset..offset + 4] == b"cmap")
            .unwrap();
        let offset = bytes.len() as u32;
        bytes[record + 8..record + 12].copy_from_slice(&offset.to_be_bytes());
        bytes[record + 12..record + 16].copy_from_slice(&(cmap.len() as u32).to_be_bytes());
        bytes.extend(cmap);
        bytes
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
}
