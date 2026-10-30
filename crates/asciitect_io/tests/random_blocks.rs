//! Random runs of block and timeline gestures, saved and reopened: the project reads back as the
//! same document, sharing and numbering of the drawings included.
#[path = "../../asciitect_core/tests/support/gestures.rs"]
mod gestures;

use asciitect_core::{
    CellShape, Document, DocumentParts, Frame, GlyphId, Grid, Layer, Mirror, Palette, Property,
    Session, Value,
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
            group: None,
            depth: 0,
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

/// Keys and values drawn at random, curves and bounds included, saved and reopened.
#[test]
fn random_motions_save_and_reopen_unchanged() {
    for seed in 0..40 {
        let mut doc = six();
        let mut rng = gestures::Lcg::new(seed);
        let motion = &mut doc.layer_mut(0).unwrap().motion;
        for _ in 0..rng.below(20) {
            let frame = (rng.below(3) != 0).then(|| rng.below(6));
            let property = Property::ALL[rng.below(5)];
            let point = |rng: &mut gestures::Lcg| rng.below(8193) as i32 - 4096;
            let value = match property {
                Property::Position | Property::Anchor => {
                    Value::Point((point(&mut rng), point(&mut rng)))
                }
                Property::Scale => Value::Number(1 + rng.below(1600) as i32),
                Property::Rotation => Value::Number(rng.below(72_001) as i32 - 36_000),
                Property::Opacity => Value::Number(rng.below(101) as i32),
            };
            motion.set(property, frame, value);
            if let Some(frame) = frame {
                let ease = asciitect_core::Ease::PRESETS[rng.below(5)];
                motion.set_ease(property, frame, ease);
            }
        }
        let text = write_project(&doc);
        assert_eq!(read_project(&text), Ok(doc), "seed {seed}");
    }
}
