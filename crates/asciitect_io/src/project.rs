use asciitect_core::{
    Cell, CellShape, ColorId, DocError, Document, DocumentParts, Font, Frame, GlyphId, Grid, Ink,
    Layer, MAX_CANVAS, Palette, Rgb, Tag,
};

use std::fmt::Write as _;
use std::path::Path;

use crate::fontblock::{FontRead, write_font};
use crate::referenceblock::{ReferenceRead, write_reference};
use crate::text::{FormatError, LineIndex, Lines, header};

/// The extension of a project file.
pub const PROJECT_EXTENSION: &str = "asciitect";

/// Whether writing at `path` would write a project file: its extension is `.asciitect` in any
/// letter case, once the dots and spaces Windows drops from the end of a name are dropped;
/// and the same for the file a link at `path` leads to, or the long name of a short one, since
/// a save writes there. An export never writes there.
pub fn is_project_path(path: &Path) -> bool {
    named_like_a_project(path)
        || std::fs::canonicalize(path).is_ok_and(|end| named_like_a_project(&end))
}

fn named_like_a_project(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let name = name.trim_end_matches(['.', ' ']);
    Path::new(name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(PROJECT_EXTENSION))
}

/// Serializes a document as a `.asciitect` file: readable text, LF line endings. Only a drawing
/// with a reference picture is written in format 3, which has the `cells` line and, after the
/// cels, the picture; any other with square cells is written in format 2, with its `cells` line;
/// any other is written in format 1, byte for byte as it always was.
pub fn write_project(doc: &Document) -> String {
    let format = match (doc.reference(), doc.cell_shape()) {
        (Some(_), _) => 3,
        (None, CellShape::Square) => 2,
        (None, CellShape::Native) => 1,
    };
    let mut out = format!("asciitect {format}\n");
    out.push_str(&format!("canvas {} {}\n", doc.cols(), doc.rows()));
    if format >= 2 {
        let cells = match doc.cell_shape() {
            CellShape::Native => "native",
            CellShape::Square => "square",
        };
        out.push_str(&format!("cells {cells}\n"));
    }
    out.push_str(&format!("palette {}\n", doc.palette.len()));
    for rgb in doc.palette.colors() {
        out.push_str(&format!("  {}\n", rgb.to_hex()));
    }
    write_font(&mut out, &doc.font);
    out.push_str(&format!("layers {}\n", doc.layers().len()));
    for layer in doc.layers() {
        let visible = if layer.visible { "visible" } else { "hidden" };
        let locked = if layer.locked { "locked" } else { "unlocked" };
        out.push_str(&format!(
            "layer {visible} {locked} {}\n",
            one_line(&layer.name)
        ));
    }
    out.push_str(&format!("frames {}\n", doc.frames().len()));
    for frame in doc.frames() {
        out.push_str(&format!("frame {}\n", frame.duration_ms));
    }
    out.push_str(&format!("tags {}\n", doc.tags.len()));
    for tag in &doc.tags {
        out.push_str(&format!(
            "tag {} {} {}\n",
            tag.from,
            tag.to,
            one_line(&tag.name)
        ));
    }
    for frame in 0..doc.frames().len() {
        for layer in 0..doc.layers().len() {
            out.push_str(&format!("cel {layer} {frame}\n"));
            let grid = doc
                .cel(layer, frame)
                .expect("a cel exists for every layer and frame");
            for row in grid.cells().chunks(doc.cols() as usize) {
                out.push(' ');
                for &cell in row {
                    out.push(' ');
                    write_cell(&mut out, cell);
                }
                out.push('\n');
            }
        }
    }
    if let Some(reference) = doc.reference() {
        write_reference(&mut out, reference);
    }
    out
}

/// Names live on one line of the file. The reader applies it too, so a stray `\r` that
/// survived the line split reads as the space it will be saved as.
fn one_line(name: &str) -> String {
    name.replace(['\n', '\r'], " ")
}

fn write_cell(out: &mut String, cell: Cell) {
    if cell.is_empty() {
        out.push('.');
        return;
    }
    // Written in place: a canvas holds millions of cells, and a String apiece adds up.
    match cell.ink {
        Some(ink) => {
            let _ = write!(out, "{}:{}:", ink.glyph.0, ink.fg.0);
        }
        None => out.push_str("-:-:"),
    }
    match cell.bg {
        Some(bg) => {
            let _ = write!(out, "{}", bg.0);
        }
        None => out.push('-'),
    }
}

/// Parses a `.asciitect` file as written by `write_project`; a document that fails
/// `Document::validate` is an error too.
pub fn read_project(text: &str) -> Result<Document, FormatError> {
    let index = LineIndex::new(text);
    let mut lines = Lines::at(text, &index, 0);
    let mut read = ProjectRead::default();
    loop {
        if let Some(doc) = read.read(&mut lines, usize::MAX)? {
            return Ok(doc);
        }
    }
}

/// A project being read a slice of the file at a time: the start up to the font, the glyphs
/// of the font, then the layers, frames and tags, then the cels row by row, then, in format 3,
/// the reference picture.
#[derive(Default)]
pub(crate) struct ProjectRead {
    stage: Stage,
    /// The work units the last call to `read` spent on anything but text: the rows of a
    /// picture it decoded.
    work: u64,
}

#[derive(Default)]
enum Stage {
    #[default]
    Start,
    Glyphs {
        start: Start,
        font: FontRead,
    },
    Cels(Box<Cels>),
    Reference(Box<Referenced>),
    Finished,
}

/// What comes before the font.
struct Start {
    format: u32,
    cols: u32,
    rows: u32,
    cell_shape: CellShape,
    palette: Palette,
}

/// Everything but the cels, and the cels read so far.
struct Cels {
    start: Start,
    font: Font,
    layers: Vec<Layer>,
    frames: Vec<Frame>,
    tags: Vec<Tag>,
    cels: Vec<Grid>,
    /// The cel being read and the next row of it, once its `cel` line is read.
    open: Option<(Grid, u32)>,
}

/// A format 3 file whose drawing is read, and the reference picture being read.
struct Referenced {
    parts: DocumentParts,
    block: ReferenceRead,
}

impl ProjectRead {
    /// Reads on until the text up to byte `until` is read, or the end; returns the document
    /// once its last line is read. After the document or an error, the reading is over.
    pub(crate) fn read(
        &mut self,
        lines: &mut Lines,
        until: usize,
    ) -> Result<Option<Document>, FormatError> {
        self.work = 0;
        let read = self.read_on(lines, until);
        if !matches!(read, Ok(None)) {
            self.stage = Stage::Finished;
        }
        read
    }

    /// The work units, other than reading text, the last call to `read` spent.
    pub(crate) fn work(&self) -> u64 {
        self.work
    }

    fn read_on(
        &mut self,
        lines: &mut Lines,
        until: usize,
    ) -> Result<Option<Document>, FormatError> {
        loop {
            match std::mem::take(&mut self.stage) {
                Stage::Start => {
                    let start = read_start(lines)?;
                    let font = FontRead::begin(lines)?;
                    self.stage = Stage::Glyphs { start, font };
                }
                Stage::Glyphs { start, mut font } => {
                    if !font.glyphs(lines, until)? {
                        self.stage = Stage::Glyphs { start, font };
                        return Ok(None);
                    }
                    let cels = read_timeline(lines, start, font.font)?;
                    self.stage = Stage::Cels(Box::new(cels));
                }
                Stage::Cels(mut cels) => {
                    if !cels.read(lines, until)? {
                        self.stage = Stage::Cels(cels);
                        return Ok(None);
                    }
                    let Cels {
                        start,
                        font,
                        layers,
                        frames,
                        tags,
                        cels,
                        ..
                    } = *cels;
                    let parts = DocumentParts {
                        cols: start.cols,
                        rows: start.rows,
                        palette: start.palette,
                        font,
                        cell_shape: start.cell_shape,
                        layers,
                        frames,
                        cels,
                        tags,
                    };
                    if start.format < 3 {
                        lines.expect_end()?;
                        return Document::from_parts(parts)
                            .map(Some)
                            .map_err(|e| lines.error(e.to_string()));
                    }
                    let block = ReferenceRead::begin(lines)?;
                    self.stage = Stage::Reference(Box::new(Referenced { parts, block }));
                }
                Stage::Reference(mut open) => {
                    let Some(reference) = open.block.read(lines, until, &mut self.work)? else {
                        self.stage = Stage::Reference(open);
                        return Ok(None);
                    };
                    lines.expect_end()?;
                    return Document::from_parts(open.parts)
                        .and_then(|doc| doc.with_reference(Some(reference)))
                        .map(Some)
                        .map_err(|e| lines.error(e.to_string()));
                }
                Stage::Finished => {
                    return Err(lines.error("the project was already read"));
                }
            }
        }
    }
}

/// The header, the canvas, the shape of the cells and the palette.
fn read_start(lines: &mut Lines) -> Result<Start, FormatError> {
    let format = header(lines, "asciitect", "project", 3)?;

    let fields = lines.fields("canvas", 2)?;
    let cols: u32 = lines.number(fields[0])?;
    let rows: u32 = lines.number(fields[1])?;
    let valid = 1..=MAX_CANVAS;
    if !valid.contains(&cols) || !valid.contains(&rows) {
        return Err(lines.error(format!("canvas must be 1 to {MAX_CANVAS} cells per side")));
    }
    // Format 1 has no `cells` line, and its drawings have native cells; formats 2 and 3 have it.
    let cell_shape = if format >= 2 {
        read_cell_shape(lines)?
    } else {
        CellShape::Native
    };

    let mut palette = Palette::new();
    for _ in 0..count(lines, "palette")? {
        let text = lines.next_line()?.trim();
        let rgb =
            Rgb::from_hex(text).ok_or_else(|| lines.error(format!("`{text}` is not a color")))?;
        palette.push(rgb);
    }
    Ok(Start {
        format,
        cols,
        rows,
        cell_shape,
        palette,
    })
}

/// Reads the `cells <native|square>` line that a format 2 file has after its canvas.
fn read_cell_shape(lines: &mut Lines) -> Result<CellShape, FormatError> {
    match lines.fields("cells", 1)?[0] {
        "native" => Ok(CellShape::Native),
        "square" => Ok(CellShape::Square),
        other => Err(lines.error(format!(
            "unknown cell shape \"{other}\": expected native or square"
        ))),
    }
}

/// The layers, the frames and the tags, after the font.
fn read_timeline(lines: &mut Lines, start: Start, font: Font) -> Result<Cels, FormatError> {
    let mut layers = Vec::new();
    let layer_count = count(lines, "layers")?;
    if layer_count == 0 {
        return Err(lines.error(DocError::NoLayer.to_string()));
    }
    for _ in 0..layer_count {
        const EXPECTED: &str = "expected `layer <visible|hidden> <unlocked|locked> <name>`";
        let line = lines.next_line()?;
        let mut parts = line.splitn(4, ' ');
        let visible = match (parts.next(), parts.next()) {
            (Some("layer"), Some("visible")) => true,
            (Some("layer"), Some("hidden")) => false,
            _ => return Err(lines.error(EXPECTED)),
        };
        let locked = match parts.next() {
            Some("locked") => true,
            Some("unlocked") => false,
            _ => return Err(lines.error(EXPECTED)),
        };
        layers.push(Layer {
            name: one_line(parts.next().unwrap_or("")),
            visible,
            locked,
        });
    }

    let mut frames = Vec::new();
    let frame_count = count(lines, "frames")?;
    if frame_count == 0 {
        return Err(lines.error(DocError::NoFrame.to_string()));
    }
    for _ in 0..frame_count {
        let fields = lines.fields("frame", 1)?;
        frames.push(Frame {
            duration_ms: lines.number(fields[0])?,
        });
    }

    let mut tags = Vec::new();
    for _ in 0..count(lines, "tags")? {
        let line = lines.next_line()?;
        let mut parts = line.splitn(4, ' ');
        if parts.next() != Some("tag") {
            return Err(lines.error("expected `tag <from> <to> <name>`"));
        }
        let from = lines.number(parts.next().unwrap_or(""))?;
        let to = lines.number(parts.next().unwrap_or(""))?;
        if from > to || to >= frames.len() {
            return Err(lines.error(DocError::BadTag(tags.len()).to_string()));
        }
        tags.push(Tag {
            name: one_line(parts.next().unwrap_or("")),
            from,
            to,
        });
    }
    Ok(Cels {
        start,
        font,
        layers,
        frames,
        tags,
        cels: Vec::new(),
        open: None,
    })
}

impl Cels {
    /// Reads cels, frame by frame and layer by layer, row by row, until all are read or the
    /// text up to byte `until` is. Returns whether all are read.
    fn read(&mut self, lines: &mut Lines, until: usize) -> Result<bool, FormatError> {
        let (cols, rows) = (self.start.cols, self.start.rows);
        let total = self.layers.len() * self.frames.len();
        while self.cels.len() < total && lines.offset() < until {
            let (mut grid, y) = match self.open.take() {
                Some(open) => open,
                None => {
                    let (layer, frame) = (
                        self.cels.len() % self.layers.len(),
                        self.cels.len() / self.layers.len(),
                    );
                    let fields = lines.fields("cel", 2)?;
                    if lines.number::<usize>(fields[0])? != layer
                        || lines.number::<usize>(fields[1])? != frame
                    {
                        return Err(lines.error(format!("expected `cel {layer} {frame}`")));
                    }
                    (Grid::new(cols, rows), 0)
                }
            };
            let tokens: Vec<&str> = lines.next_line()?.split_whitespace().collect();
            if tokens.len() != cols as usize {
                return Err(lines.error(format!("expected {cols} cells, found {}", tokens.len())));
            }
            for (x, token) in tokens.into_iter().enumerate() {
                let cell = read_cell(token, &self.font, &self.start.palette, lines)?;
                grid.set(x as i32, y as i32, cell);
            }
            if y + 1 == rows {
                self.cels.push(grid);
            } else {
                self.open = Some((grid, y + 1));
            }
        }
        Ok(self.cels.len() == total)
    }
}

/// Reads `<keyword> <count>`. Nothing is allocated from the count: a huge
/// number just runs into the end of the file.
fn count(lines: &mut Lines, keyword: &str) -> Result<usize, FormatError> {
    let fields = lines.fields(keyword, 1)?;
    lines.number(fields[0])
}

fn read_cell(
    token: &str,
    font: &Font,
    palette: &Palette,
    lines: &Lines,
) -> Result<Cell, FormatError> {
    if token == "." {
        return Ok(Cell::EMPTY);
    }
    let bad = || lines.error(format!("bad cell `{token}`"));
    let parts: Vec<&str> = token.split(':').collect();
    let [glyph, fg, bg] = parts[..] else {
        return Err(bad());
    };
    let color = |text: &str| -> Result<ColorId, FormatError> {
        let id = ColorId(lines.number(text)?);
        if !palette.contains(id) {
            return Err(lines.error(format!("unknown color {}", id.0)));
        }
        Ok(id)
    };
    let ink = match (glyph, fg) {
        ("-", "-") => None,
        ("-", _) | (_, "-") => return Err(bad()),
        _ => {
            let glyph = GlyphId(lines.number(glyph)?);
            if !font.contains(glyph) {
                return Err(lines.error(format!("unknown glyph {}", glyph.0)));
            }
            Some(Ink {
                glyph,
                fg: color(fg)?,
            })
        }
    };
    let bg = if bg == "-" { None } else { Some(color(bg)?) };
    Ok(Cell { ink, bg })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::{MAX_PICTURE_PNG_BYTES, noisy_rgba};
    use crate::{base64, picture_from_rgba};
    use asciitect_core::{Placement, Reference};

    const TINY: &str = "asciitect 1\ncanvas 2 1\npalette 2\n  000000\n  ffffff\nfont 2 2 1\nglyph 35 U+0023\n  #.\n  .#\nlayers 1\nlayer visible unlocked Layer 1\nframes 1\nframe 100\ntags 0\ncel 0 0\n  35:1:- -:-:0\n";

    /// A font of `w` by `h` pixels holding the one glyph `TINY` draws; at 2 by 2 it is the font
    /// of `TINY`.
    fn font_of(w: u32, h: u32) -> Font {
        let mut font = Font::new(w, h).unwrap();
        let bits = (0..w * h).map(|bit| bit % 3 == 0).collect();
        font.insert(GlyphId(35), Some('#'), bits).unwrap();
        font
    }

    fn tiny() -> Document {
        drawn(font_of(2, 2), CellShape::Native)
    }

    /// The document of `TINY` with another font, and cells of another shape.
    fn drawn(font: Font, cell_shape: CellShape) -> Document {
        let mut grid = Grid::new(2, 1);
        grid.set(
            0,
            0,
            Cell {
                ink: Some(Ink {
                    glyph: GlyphId(35),
                    fg: ColorId(1),
                }),
                bg: None,
            },
        );
        grid.set(
            1,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(0)),
            },
        );
        Document::from_parts(DocumentParts {
            cols: 2,
            rows: 1,
            palette: Palette::from_colors(vec![Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)]),
            font,
            cell_shape,
            layers: vec![Layer {
                name: "Layer 1".to_owned(),
                visible: true,
                locked: false,
            }],
            frames: vec![Frame { duration_ms: 100 }],
            cels: vec![grid],
            tags: Vec::new(),
        })
        .unwrap()
    }

    #[test]
    fn writes_the_documented_text() {
        assert_eq!(write_project(&tiny()), TINY);
    }

    #[test]
    fn reads_the_documented_text() {
        assert_eq!(read_project(TINY), Ok(tiny()));
    }

    /// `TINY` as a format 2 file, whose `cells` line says `value`.
    fn format_2(value: &str) -> String {
        TINY.replace(
            "asciitect 1\ncanvas 2 1\n",
            &format!("asciitect 2\ncanvas 2 1\ncells {value}\n"),
        )
    }

    #[test]
    fn a_native_drawing_is_written_as_before() {
        // Whatever the font: format 1, and no line more than before this setting existed.
        let text = write_project(&drawn(font_of(2, 4), CellShape::Native));
        assert!(
            text.starts_with("asciitect 1\ncanvas 2 1\npalette "),
            "{text}"
        );
        assert!(!text.contains("cells"), "{text}");
    }

    #[test]
    fn a_square_drawing_is_written_in_format_2() {
        let text = write_project(&drawn(font_of(2, 4), CellShape::Square));
        assert!(
            text.starts_with("asciitect 2\ncanvas 2 1\ncells square\npalette "),
            "{text}"
        );
    }

    #[test]
    fn a_square_drawing_reads_back_identical() {
        let doc = drawn(font_of(2, 4), CellShape::Square);
        let read = read_project(&write_project(&doc)).unwrap();
        assert_eq!(read.cell_shape(), CellShape::Square);
        assert_eq!(read, doc);
    }

    #[test]
    fn a_square_drawing_with_a_square_font_stays_square() {
        // The font may be given back its tall cells later: the setting is kept as it is.
        let doc = drawn(font_of(8, 8), CellShape::Square);
        let text = write_project(&doc);
        assert!(text.starts_with("asciitect 2\ncanvas 2 1\ncells square\n"));
        let read = read_project(&text).unwrap();
        assert_eq!(read.cell_shape(), CellShape::Square);
        assert_eq!(read, doc);
    }

    #[test]
    fn format_1_reads_native() {
        assert_eq!(read_project(TINY).unwrap().cell_shape(), CellShape::Native);
    }

    #[test]
    fn format_2_reads_native_and_square() {
        for (value, shape) in [("native", CellShape::Native), ("square", CellShape::Square)] {
            let read = read_project(&format_2(value)).unwrap();
            assert_eq!(read.cell_shape(), shape, "cells {value}");
            assert_eq!(read, drawn(font_of(2, 2), shape), "cells {value}");
        }
    }

    #[test]
    fn format_2_needs_the_cells_line() {
        let error = read_project(&TINY.replace("asciitect 1", "asciitect 2")).unwrap_err();
        assert_eq!(error.line, 3, "{error}");
        assert!(error.message.contains("cells"), "{error}");
    }

    #[test]
    fn an_unknown_cell_shape_is_refused() {
        let error = read_project(&format_2("round")).unwrap_err();
        assert_eq!(error.line, 3, "{error}");
        assert!(error.message.contains("round"), "{error}");
        assert!(error.message.contains("native or square"), "{error}");
    }

    #[test]
    fn round_trips_layers_frames_tags_and_odd_names() {
        let mut doc = tiny();
        doc.add_layer(" Shadow  layer ");
        doc.add_frame(250);
        let top = doc.layer_mut(1).unwrap();
        top.visible = false;
        top.locked = true;
        let full = Cell {
            ink: Some(Ink {
                glyph: GlyphId(35),
                fg: ColorId(0),
            }),
            bg: Some(ColorId(1)),
        };
        doc.cel_mut(1, 1).unwrap().set(1, 0, full);
        doc.tags.push(Tag {
            name: "walk cycle".to_owned(),
            from: 0,
            to: 1,
        });
        doc.tags.push(Tag {
            name: String::new(),
            from: 1,
            to: 1,
        });
        assert_eq!(read_project(&write_project(&doc)), Ok(doc));
    }

    #[test]
    fn a_name_with_a_stray_carriage_return_reads_as_it_will_be_saved() {
        // Only `\n` ends a line and only one `\r` before it is dropped; any other `\r` stays
        // in the name, which the writer turns into a space.
        let text = TINY
            .replace("Layer 1", "a\rb")
            .replace("tags 0", "tags 1\ntag 0 0 c\rd\r");
        let doc = read_project(&text.replace('\n', "\r\n")).unwrap();
        assert_eq!(doc.layers()[0].name, "a b");
        assert_eq!(doc.tags[0].name, "c d ");
        assert_eq!(read_project(&write_project(&doc)), Ok(doc));
    }

    #[test]
    fn accepts_windows_line_endings_and_a_bom() {
        let windows = format!("\u{feff}{}", TINY.replace('\n', "\r\n"));
        assert_eq!(read_project(&windows), Ok(tiny()));
    }

    #[test]
    fn a_project_path_is_known_by_its_extension_as_windows_reads_it() {
        for name in [
            "a.asciitect",
            "A.ASCIITECT",
            "dir/a.AsciiTect",
            "a.asciitect.",
            "a.asciitect ",
            "a.asciitect. .",
        ] {
            assert!(is_project_path(Path::new(name)), "{name:?}");
        }
        for name in [
            "a.txt",
            "asciitect",
            "a.asciitect.txt",
            ".asciitect",
            "a.asciitec",
            "",
        ] {
            assert!(!is_project_path(Path::new(name)), "{name:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_a_project_is_a_project_path() {
        let dir = tempfile::tempdir().unwrap();
        let project = dir.path().join("other.asciitect");
        std::fs::write(&project, "asciitect 1\n").unwrap();
        let link = dir.path().join("out.png");
        std::os::unix::fs::symlink(&project, &link).unwrap();
        assert!(is_project_path(&link));
        assert!(!is_project_path(&dir.path().join("plain.png")));
    }

    /// A reference to a `width` by `height` picture of noise, placed as the test asks.
    fn reference_of(width: u32, height: u32, placement: Placement) -> Reference {
        let picture = picture_from_rgba(width, height, noisy_rgba(width, height, 5)).unwrap();
        Reference { picture, placement }
    }

    const PLACED: Placement = Placement {
        x: 3,
        y: -4,
        width: 7,
        opacity: 50,
        visible: true,
    };

    /// `drawn` with a reference.
    fn referenced(font: Font, cell_shape: CellShape, reference: Reference) -> Document {
        drawn(font, cell_shape)
            .with_reference(Some(reference))
            .unwrap()
    }

    /// A valid format 3 file of a one pixel reference, and the number from 0 of its `png` line.
    fn format_3() -> (String, usize) {
        let doc = referenced(font_of(2, 2), CellShape::Native, reference_of(1, 1, PLACED));
        let text = write_project(&doc);
        let png_line = text.lines().position(|l| l.starts_with("png ")).unwrap();
        (text, png_line)
    }

    /// The file `text` with everything from its `png` line on replaced by `png`.
    fn with_png(text: &str, png: &[u8]) -> String {
        let cut = text.find("\npng ").unwrap() + 1;
        let lines: String = png
            .chunks(768)
            .map(|chunk| format!("  {}\n", base64::encode(chunk)))
            .collect();
        format!("{}png {}\n{lines}", &text[..cut], png.len())
    }

    /// An 8-bit PNG of `width` by `height` clear pixels, of the color type given.
    fn plain_png(width: u32, height: u32, color: png::ColorType) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, width, height);
        encoder.set_color(color);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        let row = width as usize * color.samples();
        writer
            .write_image_data(&vec![0; row * height as usize])
            .unwrap();
        writer.finish().unwrap();
        bytes
    }

    #[test]
    fn a_drawing_with_a_reference_is_written_in_format_3() {
        let reference = reference_of(1, 1, PLACED);
        let png = reference.picture.png().clone();
        let doc = referenced(font_of(2, 2), CellShape::Native, reference);
        // Format 3 always has its `cells` line, then the block after the last cel.
        let expected = format!(
            "{}reference 3 -4 7 50 visible\npng {}\n  {}\n",
            TINY.replace(
                "asciitect 1\ncanvas 2 1\n",
                "asciitect 3\ncanvas 2 1\ncells native\n"
            ),
            png.len(),
            base64::encode(&png)
        );
        assert_eq!(write_project(&doc), expected);
        // The picture is stored as it is, not encoded again.
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]);
        let square = referenced(font_of(2, 4), CellShape::Square, reference_of(1, 1, PLACED));
        let text = write_project(&square);
        assert!(
            text.starts_with("asciitect 3\ncanvas 2 1\ncells square\npalette "),
            "{text}"
        );
    }

    #[test]
    fn the_base64_of_a_picture_is_cut_in_lines_of_1024_characters() {
        let reference = reference_of(60, 50, PLACED);
        let png = reference.picture.png().clone();
        assert!(
            png.len() > 2 * 768 && !png.len().is_multiple_of(768),
            "{} bytes",
            png.len()
        );
        let text = write_project(&referenced(font_of(2, 2), CellShape::Native, reference));
        let (_, block) = text.split_once("\npng ").unwrap();
        let mut lines = block.lines();
        assert_eq!(lines.next(), Some(png.len().to_string().as_str()));
        let data: Vec<&str> = lines.collect();
        assert_eq!(data.len(), png.len().div_ceil(768));
        let (last, full) = data.split_last().unwrap();
        for line in full {
            assert_eq!(line.len(), 2 + 1024);
            assert!(line.starts_with("  "));
        }
        assert!(last.len() < 2 + 1024, "{last:?}");
        assert!(text.ends_with('\n'), "a file ends with its last line");
    }

    #[test]
    fn a_reference_reads_back_identical() {
        let hidden = Placement {
            x: -1_048_576,
            y: 1_048_576,
            width: 65_536,
            opacity: 0,
            visible: false,
        };
        let opaque = Placement {
            opacity: 100,
            ..PLACED
        };
        for placement in [PLACED, hidden, opaque] {
            for (font, shape) in [
                (font_of(2, 2), CellShape::Native),
                (font_of(2, 4), CellShape::Square),
            ] {
                for (w, h) in [(1, 1), (40, 30), (3, 400)] {
                    let doc = referenced(font.clone(), shape, reference_of(w, h, placement));
                    let read = read_project(&write_project(&doc)).unwrap();
                    assert_eq!(read.cell_shape(), shape);
                    assert_eq!(read.reference(), doc.reference());
                    assert_eq!(read, doc);
                }
            }
        }
    }

    #[test]
    fn what_is_read_is_written_back_byte_for_byte() {
        // No encoding again of the picture, to change a file that was only opened and saved.
        let reference = reference_of(40, 30, PLACED);
        let text = write_project(&referenced(font_of(2, 2), CellShape::Native, reference));
        let read = read_project(&text).unwrap();
        assert_eq!(write_project(&read), text);
    }

    #[test]
    fn a_drawing_without_a_reference_is_written_as_before() {
        // Without a reference, formats 1 and 2 are the very text they always were.
        assert_eq!(write_project(&tiny()), TINY);
        let native = referenced(font_of(2, 2), CellShape::Native, reference_of(2, 2, PLACED));
        assert_eq!(write_project(&native.with_reference(None).unwrap()), TINY);
        let square = referenced(font_of(2, 4), CellShape::Square, reference_of(2, 2, PLACED));
        let text = write_project(&square.with_reference(None).unwrap());
        assert!(text.starts_with("asciitect 2\ncanvas 2 1\ncells square\n"));
        assert!(
            !text.contains("reference") && !text.contains("png"),
            "{text}"
        );
    }

    #[test]
    fn format_3_has_its_cells_line() {
        let (text, _) = format_3();
        let error = read_project(&text.replace("cells native\n", "")).unwrap_err();
        assert_eq!(error.line, 3, "{error}");
        assert!(error.message.contains("cells"), "{error}");
        let square = text.replace("cells native", "cells square");
        assert_eq!(
            read_project(&square).unwrap().cell_shape(),
            CellShape::Square
        );
    }

    #[test]
    fn format_3_needs_its_reference() {
        // The file ends where the block should begin: the empty line after the last newline is
        // the line that does not say `reference`.
        let (text, png_line) = format_3();
        let reference_line = png_line - 1;
        let without = &text[..text.find("reference 3").unwrap()];
        let error = read_project(without).unwrap_err();
        assert_eq!(error.line, without.matches('\n').count() + 1, "{error}");
        assert_eq!(error.line, reference_line + 1, "{error}");
        assert!(error.message.contains("expected `reference`"), "{error}");
        // The `png` line is as necessary.
        let lines: Vec<&str> = text.lines().collect();
        let only_placement = format!("{}\n", lines[..png_line].join("\n"));
        let error = read_project(&only_placement).unwrap_err();
        assert_eq!(error.line, png_line + 1, "{error}");
        assert!(error.message.contains("expected `png`"), "{error}");
    }

    #[test]
    fn formats_1_and_2_have_no_reference() {
        // A block after the cels of an older format is content the format does not have.
        let (text, _) = format_3();
        let older = [
            text.replace("asciitect 3", "asciitect 2"),
            text.replace(
                "asciitect 3\ncanvas 2 1\ncells native\n",
                "asciitect 1\ncanvas 2 1\n",
            ),
        ];
        for text in older {
            let error = read_project(&text).unwrap_err();
            let block = text
                .lines()
                .position(|l| l.starts_with("reference"))
                .unwrap();
            assert_eq!(error.line, block + 1, "{error}");
            assert!(error.message.contains("unexpected content"), "{error}");
        }
    }

    #[test]
    fn a_broken_reference_block_is_refused_on_its_line() {
        let (text, png_line) = format_3();
        let lines: Vec<String> = text.lines().map(str::to_owned).collect();
        let reference_line = png_line - 1;
        let change = |at: usize, line: &str| {
            let mut edited = lines.clone();
            edited[at] = line.to_owned();
            format!("{}\n", edited.join("\n"))
        };
        let data = lines[png_line + 1].clone();
        let bytes: usize = lines[png_line]
            .strip_prefix("png ")
            .unwrap()
            .parse()
            .unwrap();
        let last_line = text.matches('\n').count() + 1;
        let on_reference = reference_line + 1;
        let on_png = png_line + 1;
        let on_data = png_line + 2;
        let cases: Vec<(String, usize, &str)> = vec![
            (
                change(reference_line, "reference 3 -4 7 50"),
                on_reference,
                "`reference` takes 5 value(s)",
            ),
            (
                change(reference_line, "reference 3 -4 7 50 shown"),
                on_reference,
                "visible or hidden",
            ),
            (
                change(reference_line, "reference 3 -4 7 101 visible"),
                on_reference,
                "opacity",
            ),
            (
                change(reference_line, "reference 3 -4 7 -1 visible"),
                on_reference,
                "not a valid number",
            ),
            (
                change(reference_line, "reference 3 -4 0 50 visible"),
                on_reference,
                "width",
            ),
            (
                change(reference_line, "reference 3 -4 65537 50 visible"),
                on_reference,
                "width",
            ),
            (
                change(reference_line, "reference 1048577 -4 7 50 visible"),
                on_reference,
                "position",
            ),
            (
                change(reference_line, "reference 3 -1048577 7 50 visible"),
                on_reference,
                "position",
            ),
            (
                change(reference_line, "reference 3 -4.5 7 50 visible"),
                on_reference,
                "not a valid number",
            ),
            (
                change(png_line, &format!("png {}", bytes - 1)),
                on_data,
                "longer than",
            ),
            (change(png_line, "png many"), on_png, "not a valid number"),
            (change(png_line, "pnk 10"), on_png, "expected `png`"),
            (
                change(png_line + 1, &format!("{}!", &data[..data.len() - 1])),
                on_data,
                "expected a line of base64",
            ),
            (
                change(png_line + 1, &data[..data.len() - 1]),
                on_data,
                "expected a line of base64",
            ),
            (
                change(png_line + 1, ""),
                on_data,
                "expected a line of base64",
            ),
            (format!("{text}junk\n"), last_line, "unexpected content"),
        ];
        for (broken, line, needle) in cases {
            let error = read_project(&broken).unwrap_err();
            assert_eq!(error.line, line, "{broken:?} gave {error}");
            assert!(error.message.contains(needle), "{broken:?} gave {error}");
        }
        // Trailing blank lines are as harmless after the block as after the cels.
        assert!(read_project(&format!("{text}\n\n")).is_ok());
    }

    #[test]
    fn a_padded_line_must_end_the_picture() {
        // `=` only ever ends the whole picture: the writer pads nothing before that.
        let (text, png_line) = format_3();
        let png = reference_of(1, 1, PLACED).picture.png().clone();
        let split = text.replace(
            &base64::encode(&png),
            &format!(
                "{}\n  {}",
                base64::encode(&png[..4]),
                base64::encode(&png[4..])
            ),
        );
        assert_ne!(split, text);
        let error = read_project(&split).unwrap_err();
        assert_eq!(error.line, png_line + 2, "{error}");
        assert!(error.message.contains("last line"), "{error}");
    }

    #[test]
    fn a_reference_that_is_not_an_rgba_png_is_refused() {
        let (text, png_line) = format_3();
        let gray = plain_png(2, 2, png::ColorType::Grayscale);
        let error = read_project(&with_png(&text, &gray)).unwrap_err();
        assert_eq!(error.line, png_line + 1, "the line of `png`: {error}");
        assert_eq!(
            error.message,
            "the reference image must be an 8-bit RGBA PNG"
        );
        // Nor is what is no image at all, or nothing.
        for bytes in [&b"not a picture"[..], &b""[..]] {
            let error = read_project(&with_png(&text, bytes)).unwrap_err();
            assert_eq!(error.line, png_line + 1, "{error}");
            assert_eq!(
                error.message,
                "the reference image must be an 8-bit RGBA PNG"
            );
        }
    }

    #[test]
    fn a_reference_larger_than_a_limit_of_a_picture_is_refused() {
        // Wider than a picture may be: a small file, since the pixels are all alike.
        let (text, png_line) = format_3();
        let wide = plain_png(8193, 1, png::ColorType::Rgba);
        let error = read_project(&with_png(&text, &wide)).unwrap_err();
        assert_eq!(error.line, png_line + 1, "{error}");
        assert!(error.message.contains("larger than 8192 pixels"), "{error}");
    }

    #[test]
    fn a_damaged_png_is_refused_on_its_png_line() {
        let (text, png_line) = format_3();
        let picture = reference_of(40, 30, PLACED).picture;
        let png = picture.png();
        let error = read_project(&with_png(&text, &png[..png.len() / 2])).unwrap_err();
        assert_eq!(error.line, png_line + 1, "{error}");
        assert!(
            error
                .message
                .starts_with("the reference image is damaged: "),
            "{error}"
        );
    }

    #[test]
    fn a_reference_larger_than_the_limit_is_refused_before_reading_it() {
        let (text, png_line) = format_3();
        let limit = MAX_PICTURE_PNG_BYTES;
        let before = &text[..text.find("\npng ").unwrap() + 1];
        // One byte too many, and not a line of base64 to follow.
        let error = read_project(&format!("{before}png {}\n", limit + 1)).unwrap_err();
        assert_eq!(error.line, png_line + 1, "{error}");
        assert_eq!(error.message, "the reference image is larger than 16 MiB");
        // At the limit it is read: here, until the file ends, for the lines are not there.
        let error = read_project(&format!("{before}png {limit}\n")).unwrap_err();
        assert!(!error.message.contains("larger than"), "{error}");
        assert!(error.line > png_line + 1, "{error}");
        // A number past what a size can hold is not a number.
        let error = read_project(&format!("{before}png 99999999999999999999\n")).unwrap_err();
        assert!(error.message.contains("not a valid number"), "{error}");
    }

    #[test]
    fn rejects_bad_files_with_the_line_number() {
        let cases: Vec<(String, Option<usize>, &str)> = vec![
            (String::new(), Some(1), "not an Asciitect project file"),
            (
                "hello world\n".to_owned(),
                Some(1),
                "not an Asciitect project file",
            ),
            ("asciitect 1".to_owned(), Some(2), "unexpected end of file"),
            (
                TINY.replace("asciitect 1", "asciitect 4"),
                Some(1),
                "this project file needs a newer version of Asciitect (format 4)",
            ),
            // Format 1 has no `cells` line.
            (
                TINY.replace("canvas 2 1\n", "canvas 2 1\ncells square\n"),
                Some(3),
                "expected `palette`",
            ),
            (
                TINY.replace("asciitect 1", "asciitect 0"),
                Some(1),
                "not an Asciitect project file",
            ),
            (
                TINY.replace("tags 0", "tags 1\ntog 0 0 idle"),
                Some(15),
                "expected `tag",
            ),
            (
                TINY.replace("canvas 2 1", "canvas 999999999 999999999"),
                Some(2),
                "canvas must be",
            ),
            (
                TINY.replace("canvas 2 1", "canvas 0 1"),
                Some(2),
                "canvas must be",
            ),
            (
                TINY.replace("  ffffff", "  fffffg"),
                Some(5),
                "is not a color",
            ),
            (
                TINY.replace("layer visible", "layer shown"),
                Some(11),
                "expected `layer",
            ),
            (
                TINY.split("frames").next().unwrap().to_owned(),
                Some(12),
                "expected `frames`",
            ),
            (
                TINY.replace("cel 0 0", "cel 1 0"),
                Some(15),
                "expected `cel 0 0`",
            ),
            (
                TINY.replace("35:1:-", "36:1:-"),
                Some(16),
                "unknown glyph 36",
            ),
            (
                TINY.replace("35:1:-", "35:7:-"),
                Some(16),
                "unknown color 7",
            ),
            (TINY.replace("-:-:0", "-:-:9"), Some(16), "unknown color 9"),
            (
                TINY.replace(" -:-:0", ""),
                Some(16),
                "expected 2 cells, found 1",
            ),
            (TINY.replace("35:1:-", "35:1"), Some(16), "bad cell"),
            (TINY.replace("35:1:-", "-:1:-"), Some(16), "bad cell"),
            (format!("{TINY}junk\n"), Some(17), "unexpected content"),
            // A rule of the document is reported on the line that breaks it.
            (
                TINY.replace("tags 0", "tags 2\ntag 0 0 idle\ntag 0 5 run"),
                Some(16),
                "tag 1 does not fit",
            ),
            (
                TINY.replace("tags 0", "tags 1\ntag 1 0 idle"),
                Some(15),
                "tag 0 does not fit",
            ),
            (
                TINY.replace("layers 1\nlayer visible unlocked Layer 1\n", "layers 0\n"),
                Some(10),
                "needs at least one layer",
            ),
            (
                TINY.replace("frames 1\nframe 100\n", "frames 0\n"),
                Some(12),
                "needs at least one frame",
            ),
        ];
        for (text, line, needle) in cases {
            let error = read_project(&text).unwrap_err();
            if let Some(line) = line {
                assert_eq!(error.line, line, "{text:?} gave {error}");
            }
            assert!(error.message.contains(needle), "{text:?} gave {error}");
        }
    }
}
