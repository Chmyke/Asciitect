//! One animation built twice: with a drawing shared by consecutive images, and with copies.

use asciitect_core::{
    Cell, CellShape, ColorId, Document, DocumentParts, Frame, GlyphId, Grid, Ink, Layer, Mirror,
    Palette,
};
use asciitect_io::default_font;

/// A drawing of `w` x `h` cells with one inked cell and one background cell, told apart by `n`.
fn marked(w: u32, h: u32, n: u32) -> Grid {
    let mut grid = Grid::new(w, h);
    let ink = Cell {
        ink: Some(Ink {
            glyph: GlyphId(33 + n),
            fg: ColorId(1 + n % 7),
        }),
        bg: None,
    };
    let fill = Cell {
        ink: None,
        bg: Some(ColorId(8 + n % 5)),
    };
    grid.set((n % w) as i32, (n % h) as i32, ink);
    grid.set(((n + 3) % w) as i32, ((n + 1) % h) as i32, fill);
    grid
}

/// 8 x 4 cells, two layers, four images. Layer 0 shows one drawing on images 0 to 2 and another
/// on image 3; layer 1 has a drawing of its own on each image. The first document stores the
/// shared drawing once, the second holds three copies of it.
pub fn block_and_dense() -> (Document, Document) {
    let parts = |cels: Vec<Grid>, slots: Option<Vec<u32>>| DocumentParts {
        cols: 8,
        rows: 4,
        palette: Palette::resurrect_64(),
        font: default_font(),
        cell_shape: CellShape::Native,
        mirror: Mirror::OFF,
        layers: ["Back", "Front"]
            .map(|name| Layer {
                name: name.into(),
                visible: true,
                locked: false,
                group: None,
                depth: 0,
                motion: Box::default(),
            })
            .to_vec(),
        frames: [100, 120, 140, 160]
            .map(|duration_ms| Frame { duration_ms })
            .to_vec(),
        cels,
        slots,
        tags: Vec::new(),
    };
    // Numbered in first-met order: slots[frame * 2 + layer].
    let slots = vec![0, 1, 0, 2, 0, 3, 4, 5];
    let arena: Vec<Grid> = (0..6).map(|n| marked(8, 4, n)).collect();
    let dense: Vec<Grid> = slots.iter().map(|&s| arena[s as usize].clone()).collect();
    (
        Document::from_parts(parts(arena, Some(slots))).unwrap(),
        Document::from_parts(parts(dense, None)).unwrap(),
    )
}
