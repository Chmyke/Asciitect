//! ROLE: What the workshop converts, made ready for the engine: the frames of the picture,
//! their durations, where they lie over the drawing, and the names of the title and the layer;
//! and the engine over them, or why the drawing cannot be converted.
//! INVARIANTS: The reference is converted where it lies (`Reference::rect`); an imported or
//! pasted picture is fitted over the drawing as an imported reference would be
//! (`asciitect_core::fitted_rect`), so the two ways place a picture alike.

pub use asciitect_convert::REFERENCE_NAME;
use asciitect_convert::{
    Area, ConvertError, Engine, Source, drawing_input, most_cells, reference_input,
};
use asciitect_core::{CellGeometry, Document, layer_name};
use asciitect_io::AnimationFrame;
/// The name of the layer a conversion of a pasted image makes.
pub const PASTED_NAME: &str = "Pasted image";

/// What the workshop converts.
pub enum WorkshopSource {
    /// The reference of the drawing, where it lies.
    Reference,
    /// The frames of an image file, fitted over the drawing; `name` is the file's.
    File {
        name: String,
        frames: Vec<AnimationFrame>,
    },
    /// The frames of an image pasted, fitted over the drawing.
    Pasted { frames: Vec<AnimationFrame> },
}

/// The picture being converted, ready for the engine.
#[derive(Default)]
pub(super) struct Picture {
    /// The name the title shows: the file's, or what the source is; empty for no picture.
    pub title: String,
    /// The name of the layer it makes, as the drawing cuts it (`asciitect_core::layer_name`).
    pub layer: String,
    /// The size of its first frame, in pixels.
    pub size: (u32, u32),
    pub frames: Vec<Source>,
    /// The duration of each frame, in ms.
    pub durations: Vec<u32>,
    /// Where it lies over the drawing, in drawing pixels.
    pub area: Option<Area>,
}

impl Picture {
    /// What `source` gives over `doc`.
    ///
    /// # Errors
    /// When there is no picture: no reference, or a file of no frame.
    pub fn of(source: WorkshopSource, doc: &Document) -> Result<Self, String> {
        let (title, layer, frames) = match source {
            WorkshopSource::Reference => {
                let laid = reference_input(doc).ok_or_else(|| ConvertError::NoFrame.to_string())?;
                let first = &laid.frames[0];
                return Ok(Self {
                    title: REFERENCE_NAME.to_owned(),
                    layer: layer_name(REFERENCE_NAME),
                    size: (first.width, first.height),
                    frames: laid.frames,
                    durations: laid.durations,
                    area: Some(laid.area),
                });
            }
            WorkshopSource::File { name, frames } => {
                let stem = std::path::Path::new(&name)
                    .file_stem()
                    .map_or_else(|| name.clone(), |stem| stem.to_string_lossy().into_owned());
                (name, stem, frames)
            }
            WorkshopSource::Pasted { frames } => {
                (PASTED_NAME.to_owned(), PASTED_NAME.to_owned(), frames)
            }
        };
        let first = frames
            .first()
            .ok_or_else(|| ConvertError::NoFrame.to_string())?;
        let size = (first.width, first.height);
        let (drawing_w, drawing_h) =
            CellGeometry::of(&doc.font, doc.cell_shape()).image_size(doc.cols(), doc.rows());
        let (x, y, width, height) = asciitect_core::fitted_rect(
            size.0,
            size.1,
            u32::try_from(drawing_w).unwrap_or(u32::MAX),
            u32::try_from(drawing_h).unwrap_or(u32::MAX),
        );
        Ok(Self {
            title,
            layer: layer_name(&layer),
            size,
            durations: frames.iter().map(|frame| frame.duration_ms).collect(),
            frames: frames
                .into_iter()
                .map(|frame| Source {
                    width: frame.width,
                    height: frame.height,
                    rgba: frame.rgba,
                })
                .collect(),
            area: Some(Area {
                x,
                y,
                width,
                height,
            }),
        })
    }

    /// The engine that converts this picture over `doc`.
    ///
    /// # Errors
    /// What to tell the person when the engine refuses: a drawing too large says how many
    /// cells it may have at its pitch.
    pub fn engine(&self, doc: &Document) -> Result<Engine, String> {
        let area = self.area.ok_or_else(|| ConvertError::NoFrame.to_string())?;
        let input = drawing_input(doc, self.frames.clone(), area);
        Engine::new(input).map_err(|error| match error {
            ConvertError::TooLarge => {
                let geometry = CellGeometry::of(&doc.font, doc.cell_shape());
                let most = most_cells(geometry.cell_w, geometry.cell_h, self.frames.len());
                format!(
                    "This drawing is too large to convert (at most {most} cells at this pitch)."
                )
            }
            error => error.to_string(),
        })
    }
}
