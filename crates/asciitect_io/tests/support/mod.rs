//! Seeded documents and a stable hash, shared by the step-by-step proofs.

use asciitect_core::{Cell, ColorId, Document, Font, Ink, Palette, Rgb};

#[allow(dead_code)]
pub mod blocks;
#[allow(dead_code)]
pub mod motion;

/// Small deterministic generator: the same seed gives the same drawing everywhere.
pub struct Lcg(pub u64);

impl Lcg {
    pub fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
    pub fn below(&mut self, n: u32) -> u32 {
        self.next() % n.max(1)
    }
}

/// An animation of `frames` images. `colors` palette entries are used; `clear_percent` of the
/// cells have a transparent background; a frame repeats the previous one one time in four,
/// durations vary (including 0 and a very long one).
pub fn animated(
    seed: u64,
    (cols, rows): (u32, u32),
    font: Font,
    frames: usize,
    colors: u16,
    clear_percent: u32,
) -> Document {
    let glyphs: Vec<_> = font.glyphs().iter().map(|glyph| glyph.id()).collect();
    let mut doc = Document::new(cols, rows, font).unwrap();
    doc.palette = Palette::from_colors(
        (0..colors)
            .map(|n| Rgb::new((n >> 8) as u8, n as u8, (n % 7) as u8 * 30))
            .collect(),
    );
    let durations = [100, 40, 125, 0, 7, 100_000, 330, 10];
    let mut rng = Lcg(seed);
    let mut content = rng.next();
    for frame in 0..frames {
        if frame > 0 {
            doc.add_frame(durations[rng.below(durations.len() as u32) as usize]);
        }
        if frame > 0 && rng.below(4) != 0 {
            content = rng.next();
        }
        let mut paint = Lcg(u64::from(content));
        for y in 0..rows as i32 {
            for x in 0..cols as i32 {
                let bg = (paint.below(100) >= clear_percent)
                    .then(|| ColorId(paint.below(u32::from(colors))));
                let ink = (paint.below(3) == 0 && !glyphs.is_empty()).then(|| Ink {
                    glyph: glyphs[paint.below(glyphs.len() as u32) as usize],
                    fg: ColorId(paint.below(u32::from(colors))),
                });
                doc.cel_mut(0, frame).unwrap().set(x, y, Cell { ink, bg });
            }
        }
    }
    doc
}

/// FNV-1a, 64 bits: enough to pin a file without a hashing dependency.
pub fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for &byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Named animations covering a global palette, local palettes, transparency, merged repeats,
/// long and null delays, one image, and an export that must fail.
pub fn gif_cases() -> Vec<(&'static str, Document, asciitect_io::GifOptions)> {
    use asciitect_io::{GifOptions, default_font};
    let opts = |scale, looping| GifOptions { scale, looping };
    vec![
        (
            "ordinary",
            animated(1, (80, 25), default_font(), 12, 16, 0),
            opts(4, true),
        ),
        (
            "transparent",
            animated(2, (20, 10), default_font(), 6, 10, 30),
            opts(2, false),
        ),
        (
            "local-palettes",
            animated(3, (10, 10), default_font(), 12, 600, 0),
            opts(1, true),
        ),
        (
            "single-image",
            animated(4, (7, 3), default_font(), 1, 5, 0),
            opts(3, true),
        ),
        (
            "one-cell",
            animated(5, (1, 1), default_font(), 9, 3, 50),
            opts(1, false),
        ),
        (
            "repeats-and-delays",
            animated(6, (16, 4), default_font(), 40, 4, 10),
            opts(2, true),
        ),
        (
            "too-many-colors",
            animated(7, (30, 10), default_font(), 3, 600, 0),
            opts(1, true),
        ),
    ]
}
