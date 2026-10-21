//! ROLE: From pictures laid over a drawing to the layer a conversion adds to it: the engine's
//! input built from the drawing (the reference among the pictures), the plan and the choices of
//! Apply, and the grids of the selections laid in the frames of a `NewLayer`. One way, shared by
//! the command line and the workshop of the application, so that both make the same layer from
//! the same settings; and the one frame of it the workshop shows.
//! INVARIANTS: Picture frame `i` of an animation goes in frame `i` of the drawing; the frames the
//! drawing lacks are added at the end with the durations of their pictures, and the frames no
//! picture reaches get an empty cel. A still picture goes in every frame of the drawing, the same
//! grid in each: a backdrop for the whole drawing, as the reference is. The colours appended are
//! those `converted` found missing from the palette of the drawing, which the layer is computed
//! against (`palette_len`).

use asciitect_core::{DocError, Document, GlyphId, Grid, NewLayer, Rgb};

use crate::engine::{ConvertError, Engine, Frames, Input, Plan};
use crate::output::{Converted, converted};
use crate::preselect::Effort;
use crate::sample::{Area, Source};
use crate::select::{Choices, GlyphChoices, Rule};
use crate::settings::Settings;

/// The name of the layer a conversion of the reference makes.
pub const REFERENCE_NAME: &str = "Reference";

/// Everything the person tunes in a conversion: the settings (the seed among them), the glyph
/// choices, the replacement rules and the Density ramp. Its default is what a conversion with
/// nothing remembered uses.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Recipe {
    pub settings: Settings,
    pub glyphs: GlyphChoices,
    pub rules: Vec<Rule>,
    /// The glyphs of the Density ramp; `None` for every glyph of the font (see `Plan::ramp`).
    pub ramp: Option<Vec<GlyphId>>,
}

impl Recipe {
    /// The plan that ranks `frames` with these settings at `effort`.
    pub fn plan(&self, effort: Effort, frames: Frames) -> Plan {
        Plan {
            settings: self.settings,
            glyphs: self.glyphs.clone(),
            effort,
            frames,
            ramp: self.ramp.clone(),
        }
    }

    /// What the selection reads from these choices.
    pub fn choices(&self) -> Choices<'_> {
        Choices {
            glyphs: &self.glyphs,
            rules: &self.rules,
            variants: self.settings.variants,
            seed: self.settings.seed,
        }
    }

    /// Starts the apply work of `engine` with this recipe: every frame ranked at full effort,
    /// then selected under these choices (`Engine::start_apply`).
    pub fn start_apply(&self, engine: &mut Engine) {
        engine.start_apply(&self.plan(Effort::Full, Frames::All), &self.choices());
    }
}

/// A picture laid over a drawing, ready to be converted: its frames, the duration of each, in
/// ms, and where it lies, in drawing pixels.
pub struct Laid {
    pub frames: Vec<Source>,
    pub durations: Vec<u32>,
    pub area: Area,
}

/// The reference of `doc` as a conversion reads it: its one picture, where it lies on the
/// drawing. `None` when the drawing has no reference.
pub fn reference_input(doc: &Document) -> Option<Laid> {
    let reference = doc.reference()?;
    let (x, y, width, height) = reference.rect();
    let picture = &reference.picture;
    Some(Laid {
        frames: vec![Source {
            width: picture.width(),
            height: picture.height(),
            rgba: picture.rgba().clone(),
        }],
        // A still picture: its one frame is never added to the drawing, its duration unread.
        durations: vec![doc.frames()[0].duration_ms],
        area: Area {
            x,
            y,
            width,
            height,
        },
    })
}

/// The input of a conversion of `frames`, laid on `area` of `doc`: its size, its font, its
/// pitch and its palette.
pub fn drawing_input(doc: &Document, frames: Vec<Source>, area: Area) -> Input {
    Input {
        frames,
        area,
        cols: doc.cols(),
        rows: doc.rows(),
        font: doc.font.clone(),
        shape: doc.cell_shape(),
        palette: doc.palette.colors().to_vec(),
    }
}

/// The layer named `name` that `made`, the grids of every picture frame, gives `doc`. One grid
/// is a still picture: it goes in every frame of the drawing. Otherwise grid `i` goes in frame
/// `i`; the layer has a cel for every frame of the drawing and for every picture frame of
/// `durations` (the duration of each picture frame, in ms), empty where no grid goes, and the
/// frames the drawing lacks are added with their durations.
pub fn new_layer(doc: &Document, name: &str, made: Converted, durations: &[u32]) -> NewLayer {
    let existing = doc.frames().len();
    let frames = existing.max(durations.len()).max(made.grids.len());
    let mut cels = made.grids;
    if let [still] = cels.as_slice() {
        // Copies of a grid share its cells: a long drawing costs no more cells.
        cels = vec![still.clone(); frames];
    } else {
        cels.resize_with(frames, || Grid::new(doc.cols(), doc.rows()));
    }
    // A picture frame without a duration (none is ever missing) is shown as long as the last.
    let fallback = doc.frames().last().map_or(100, |frame| frame.duration_ms);
    let new_frames = (existing..frames)
        .map(|frame| durations.get(frame).copied().unwrap_or(fallback))
        .collect();
    NewLayer {
        name: name.to_owned(),
        colors: made.colors,
        cels,
        new_frames,
        palette_len: doc.palette.len(),
    }
}

/// Frame `frame` of `doc` as Apply makes it, `made` being the grid of the picture frame that
/// lands there: a drawing of that frame alone (`Document::one_frame`) with the layer named
/// `name` on top. The other frames are neither converted nor copied.
///
/// WHY: what the workshop shows is this frame of the drawing Apply gives: the same
/// `with_new_layer`, on the same cels, so the preview shows exactly what Apply gives, at the
/// cost of one frame however long the animation is.
///
/// # Errors
/// `DocError::Outdated`, or a glyph or a colour the drawing lacks, when `made` was computed for
/// another state of the drawing.
pub fn previewed_frame(
    doc: &Document,
    name: &str,
    made: Converted,
    frame: usize,
) -> Result<Document, DocError> {
    let cel = made
        .grids
        .into_iter()
        .next()
        .unwrap_or_else(|| Grid::new(doc.cols(), doc.rows()));
    let layer = NewLayer {
        name: name.to_owned(),
        colors: made.colors,
        cels: vec![cel],
        new_frames: Vec::new(),
        palette_len: doc.palette.len(),
    };
    doc.one_frame(frame).with_new_layer(&layer)
}

/// The layer the apply work of `engine` made for `doc`, once it is done: every frame's
/// selection written in the colours of the drawing. `None` while the work is not done.
pub fn applied_layer(
    engine: &Engine,
    doc: &Document,
    name: &str,
    durations: &[u32],
) -> Option<NewLayer> {
    let selections = engine.selections()?;
    let colours = engine.selection_colours()?;
    let palette: Vec<Rgb> = doc.palette.colors().to_vec();
    let made = converted(&selections.iter().collect::<Vec<_>>(), colours, &palette);
    Some(new_layer(doc, name, made, durations))
}

/// The whole conversion at once: `frames`, laid on `area` of `doc`, converted with `recipe`
/// into the layer named `name`. What the command line does; the workshop runs the same steps
/// one at a time.
///
/// # Errors
/// What `Engine::new` refuses.
pub fn convert_to_layer(
    doc: &Document,
    frames: Vec<Source>,
    durations: &[u32],
    area: Area,
    name: &str,
    recipe: &Recipe,
) -> Result<NewLayer, ConvertError> {
    let mut engine = Engine::new(drawing_input(doc, frames, area))?;
    recipe.start_apply(&mut engine);
    while !engine.step().done {}
    Ok(applied_layer(&engine, doc, name, durations)
        .expect("the apply work is done once a step says so"))
}

#[cfg(test)]
mod tests {
    use asciitect_core::{Cell, ColorId};

    use super::*;
    use crate::testing::vga_8x16;

    fn filled(doc: &Document, colour: u32) -> Grid {
        let mut grid = Grid::new(doc.cols(), doc.rows());
        grid.set(
            0,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(colour)),
            },
        );
        grid
    }

    /// A 3 by 2 drawing of `frames` frames of 80 ms.
    fn frames(frames: usize) -> Document {
        let mut doc = Document::new(3, 2, vga_8x16()).unwrap();
        for _ in 1..frames {
            doc.add_frame(80);
        }
        doc
    }

    #[test]
    fn picture_frames_land_in_their_frames_and_the_missing_ones_are_added() {
        let doc = Document::new(3, 2, vga_8x16()).unwrap();
        assert_eq!(doc.frames().len(), 1);
        let made = Converted {
            colors: vec![Rgb::new(1, 2, 3)],
            grids: vec![filled(&doc, 1), filled(&doc, 2), filled(&doc, 3)],
        };
        let layer = new_layer(&doc, "sunset", made, &[40, 50, 60]);
        assert_eq!(layer.name, "sunset");
        assert_eq!(layer.cels.len(), 3);
        for (frame, colour) in [(0, 1), (1, 2), (2, 3)] {
            assert_eq!(layer.cels[frame], filled(&doc, colour));
        }
        assert_eq!(layer.new_frames, [50, 60], "the drawing had frame 0");
        assert_eq!(layer.palette_len, doc.palette.len());
        assert_eq!(layer.colors, [Rgb::new(1, 2, 3)]);
        assert!(doc.with_new_layer(&layer).is_ok());
    }

    #[test]
    fn an_animation_shorter_than_the_drawing_leaves_the_last_frames_empty() {
        let doc = frames(3);
        let made = Converted {
            colors: Vec::new(),
            grids: vec![filled(&doc, 1), filled(&doc, 2)],
        };
        let layer = new_layer(&doc, "dance", made, &[40, 50]);
        assert_eq!(layer.cels.len(), 3);
        assert!(layer.cels[2].cells().iter().all(|cell| cell.is_empty()));
        assert!(layer.new_frames.is_empty());
    }

    #[test]
    fn a_still_picture_fills_every_frame_of_the_drawing() {
        let doc = frames(3);
        let made = Converted {
            colors: Vec::new(),
            grids: vec![filled(&doc, 4)],
        };
        let layer = new_layer(&doc, REFERENCE_NAME, made, &[100]);
        assert_eq!(
            layer.cels,
            vec![filled(&doc, 4); 3],
            "the same grid in each"
        );
        assert!(layer.new_frames.is_empty(), "no frame added");
        assert!(doc.with_new_layer(&layer).is_ok());
    }

    #[test]
    fn the_preview_of_a_frame_is_that_frame_of_the_applied_drawing_alone() {
        let doc = frames(300);
        let colors = vec![Rgb::new(9, 8, 7)];
        let colour = doc.palette.len() as u32;
        let grids: Vec<Grid> = (0..300).map(|f| filled(&doc, f % 2 + colour - 1)).collect();
        let durations = vec![80; 300];
        let all = Converted {
            colors: colors.clone(),
            grids: grids.clone(),
        };
        let applied = doc
            .with_new_layer(&new_layer(&doc, "dance", all, &durations))
            .unwrap();
        for frame in [0, 7, 299] {
            let one = Converted {
                colors: colors.clone(),
                grids: vec![grids[frame].clone()],
            };
            let preview = previewed_frame(&doc, "dance", one, frame).unwrap();
            assert_eq!(preview.frames().len(), 1, "one frame, not 300");
            assert_eq!(preview.cels(), &applied.cels()[frame * 2..frame * 2 + 2]);
            assert_eq!(preview.palette, applied.palette);
            assert_eq!(preview.layers(), applied.layers());
            assert_eq!(
                asciitect_render::render_frame(&preview, 0, 1).unwrap(),
                asciitect_render::render_frame(&applied, frame, 1).unwrap(),
                "frame {frame}"
            );
        }
    }

    #[test]
    fn the_reference_is_read_where_it_lies() {
        let doc = Document::new(3, 2, vga_8x16()).unwrap();
        assert!(reference_input(&doc).is_none());
        let picture = asciitect_io::picture_from_rgba(2, 1, vec![9; 8]).unwrap();
        let reference = asciitect_core::Reference::fitted(picture, 24, 32);
        let (x, y, width, height) = reference.rect();
        let doc = doc.with_reference(Some(reference)).unwrap();
        let laid = reference_input(&doc).unwrap();
        assert_eq!(laid.frames.len(), 1);
        assert_eq!((laid.frames[0].width, laid.frames[0].height), (2, 1));
        assert_eq!(laid.durations, [100]);
        assert_eq!(
            laid.area,
            Area {
                x,
                y,
                width,
                height
            }
        );
    }
}
