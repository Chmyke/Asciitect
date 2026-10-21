//! ROLE: From pictures laid over a drawing to the layer a conversion adds to it: the engine's
//! input built from the drawing, the plan and the choices of Apply, and the grids of the
//! selections laid in the frames of a `NewLayer`. One way, shared by the command line and the
//! workshop of the application, so that both make the same layer from the same settings.
//! INVARIANTS: Picture frame `i` goes in frame `i` of the drawing; the frames the drawing lacks
//! are added at the end with the durations of their pictures, and the frames no picture reaches
//! get an empty cel. The colours appended are those `converted` found missing from the palette
//! of the drawing, which the layer is computed against (`palette_len`).

use asciitect_core::{Document, GlyphId, Grid, NewLayer, Rgb};

use crate::engine::{ConvertError, Engine, Frames, Input, Plan};
use crate::output::{Converted, converted};
use crate::preselect::Effort;
use crate::sample::{Area, Source};
use crate::select::{Choices, GlyphChoices, Rule};
use crate::settings::Settings;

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

/// The layer named `name` that `made` gives `doc`: its grids are those of picture frames
/// `first`, `first + 1` and on. The layer has a cel for every frame of the drawing and for
/// every picture frame of `durations` (the duration of each picture frame, in ms), empty where
/// no grid of `made` goes; the frames the drawing lacks are added with their durations.
///
/// WHY: the preview of one picture frame and the apply of all of them make the very same
/// layer for the frames they share, so that the preview shows exactly what Apply gives.
pub fn new_layer(
    doc: &Document,
    name: &str,
    made: Converted,
    first: usize,
    durations: &[u32],
) -> NewLayer {
    let existing = doc.frames().len();
    let frames = existing.max(durations.len()).max(first + made.grids.len());
    let mut cels: Vec<Grid> = (0..first.min(frames))
        .map(|_| Grid::new(doc.cols(), doc.rows()))
        .collect();
    cels.extend(made.grids);
    cels.resize_with(frames, || Grid::new(doc.cols(), doc.rows()));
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
    Some(new_layer(doc, name, made, 0, durations))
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

    #[test]
    fn picture_frames_land_in_their_frames_and_the_missing_ones_are_added() {
        let doc = Document::new(3, 2, vga_8x16()).unwrap();
        assert_eq!(doc.frames().len(), 1);
        let made = Converted {
            colors: vec![Rgb::new(1, 2, 3)],
            grids: vec![filled(&doc, 1), filled(&doc, 2)],
        };
        let layer = new_layer(&doc, "sunset", made, 1, &[40, 50, 60]);
        assert_eq!(layer.name, "sunset");
        assert_eq!(layer.cels.len(), 3);
        assert!(layer.cels[0].cells().iter().all(|cell| cell.is_empty()));
        assert_eq!(layer.cels[1], filled(&doc, 1));
        assert_eq!(layer.cels[2], filled(&doc, 2));
        assert_eq!(layer.new_frames, [50, 60], "the drawing had frame 0");
        assert_eq!(layer.palette_len, doc.palette.len());
        assert_eq!(layer.colors, [Rgb::new(1, 2, 3)]);
        assert!(doc.with_new_layer(&layer).is_ok());
    }

    #[test]
    fn a_still_picture_goes_in_the_first_frame_and_the_others_stay_empty() {
        let mut doc = Document::new(3, 2, vga_8x16()).unwrap();
        let second = asciitect_core::Op::Timeline(asciitect_core::TimelineEdit::Frame {
            index: 1,
            value: Some(asciitect_core::Frame { duration_ms: 80 }),
            cels: vec![Grid::new(3, 2)],
            tags: Vec::new(),
        });
        asciitect_core::apply(&mut doc, &second).unwrap();
        let made = Converted {
            colors: Vec::new(),
            grids: vec![filled(&doc, 0)],
        };
        let layer = new_layer(&doc, "Reference", made, 0, &[100]);
        assert_eq!(layer.cels.len(), doc.frames().len());
        assert_eq!(layer.cels[0], filled(&doc, 0));
        assert!(
            layer.cels[1..]
                .iter()
                .all(|grid| grid.cells().iter().all(|cell| cell.is_empty()))
        );
        assert!(layer.new_frames.is_empty());
    }
}
