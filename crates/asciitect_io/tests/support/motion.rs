//! A layer that moves: the animation the motion file and its reference GIF are made from.

use asciitect_core::{
    Cell, CellShape, ColorId, Document, DocumentParts, Ease, Frame, GlyphId, Grid, Ink, Layer,
    Mirror, Palette, Property, Value,
};
use asciitect_io::default_font;

/// 16 x 8 cells, twelve images, one layer showing one 4 x 2 drawing through all of them (a
/// block). Its position goes from (0, 0) on image 0 to (6, 0) on image 11, easing in and out;
/// its rotation from 0 to 90 degrees over the same images, linearly.
pub fn sliding_block() -> Document {
    let mut grid = Grid::new(16, 8);
    let spots = [
        (6, 2),
        (7, 2),
        (8, 2),
        (9, 2),
        (6, 3),
        (7, 3),
        (8, 3),
        (9, 3),
    ];
    for (n, (x, y)) in spots.into_iter().enumerate() {
        let n = n as u32;
        let ink = (n.is_multiple_of(2)).then_some(Ink {
            glyph: GlyphId(65 + n),
            fg: ColorId(14),
        });
        let bg = Some(ColorId(1 + n % 3));
        grid.set(x, y, Cell { ink, bg });
    }
    let mut doc = Document::from_parts(DocumentParts {
        cols: 16,
        rows: 8,
        palette: Palette::vga_16(),
        font: default_font(),
        cell_shape: CellShape::Native,
        mirror: Mirror::OFF,
        layers: vec![Layer {
            name: "Block".into(),
            visible: true,
            locked: false,
            group: None,
            depth: 0,
            motion: Box::default(),
        }],
        frames: vec![Frame { duration_ms: 100 }; 12],
        cels: vec![grid],
        slots: Some(vec![0; 12]),
        tags: Vec::new(),
    })
    .unwrap();
    let motion = &mut doc.layer_mut(0).unwrap().motion;
    motion.set(Property::Position, Some(0), Value::Point((0, 0)));
    motion.set(Property::Position, Some(11), Value::Point((6, 0)));
    motion.position.keys[0].ease = Ease::EASE_IN_OUT;
    motion.set(Property::Rotation, Some(0), Value::Number(0));
    motion.set(Property::Rotation, Some(11), Value::Number(90));
    doc
}
