//! Random runs of block and timeline gestures, saved and reopened: the project reads back as the
//! same document, sharing and numbering of the drawings included.
#[path = "../../asciitect_core/tests/support/gestures.rs"]
mod gestures;

use asciitect_core::{
    CellShape, Document, DocumentParts, Frame, GlyphId, Grid, Layer, Mirror, Palette, Session,
};
use asciitect_io::{default_font, read_project, write_project};

/// One layer of six empty frames, 4 x 1 cells.
fn six() -> Document {
    Document::from_parts(DocumentParts {
        cols: 4,
        rows: 1,
        palette: Palette::resurrect_64(),
        font: default_font(),
        cell_shape: CellShape::Native,
        mirror: Mirror::OFF,
        layers: vec![Layer {
            name: "Base".into(),
            visible: true,
            locked: false,
            motion: Box::default(),
        }],
        frames: vec![Frame { duration_ms: 100 }; 6],
        cels: (0..6).map(|_| Grid::new(4, 1)).collect(),
        slots: None,
        tags: Vec::new(),
    })
    .unwrap()
}

#[test]
fn random_runs_of_gestures_save_and_reopen_unchanged() {
    for seed in 0..20 {
        let mut s = Session::new(six());
        s.brush.glyph = Some(GlyphId(65));
        let mut rng = gestures::Lcg::new(seed);
        for step in 0..60 {
            gestures::gesture(&mut s, &mut rng);
            if step % 10 == 9 {
                let reopened = read_project(&write_project(s.doc())).unwrap();
                assert_eq!(reopened, *s.doc(), "seed {seed}, step {step}");
            }
        }
    }
}
