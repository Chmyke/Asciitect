use asciitect_core::{
    Cell, CellShape, ColorId, DocError, Document, DocumentParts, Font, Frame, GlyphId, Grid, Group,
    Ink, Layer, MAX_CANVAS, MAX_CELLS, MAX_DEPTH, Mirror, Palette, Rgb, Tag, cell_count,
    check_cells,
};

use std::fmt::Write as _;
use std::path::Path;

use crate::effectblock::{
    EffectsRead, is_effect_line, needs_format_7, needs_format_8, write_effects,
};
use crate::fontblock::{FontRead, write_font};
use crate::motionblock::{MotionRead, is_motion_line, needs_format_6, write_motion};
use crate::referenceblock::{ReferenceRead, write_reference};
use crate::text::{FormatError, LineIndex, Lines, header};
use asciitect_text::{ErrorText, FormatKind, MirrorAxis};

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
    let Some(name) = path.file_name() else {
        return false;
    };
    // WHY: a file name is not always text (bytes on Linux, 16-bit units on Windows). The lossy
    // reading replaces only what is not Unicode; the extension, the dots and the spaces are
    // ASCII and survive, so such a name is still recognized instead of escaping the refusal.
    let name = name.to_string_lossy();
    let name = name.trim_end_matches(['.', ' ']);
    Path::new(name)
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(PROJECT_EXTENSION))
}

/// Serializes a document as a `.asciitect` file: readable text, LF line endings. The lowest
/// format that holds the drawing is used: a drawing with a reference picture is written in
/// format 4, which is format 3 with the picture after the cels; a drawing where a layer shows one
/// drawing through several frames (a block) in format 5, which is format 4 where a cel that
/// continues the block of the frame before is the single line `same <layer> <frame>` and the
/// picture, if any, still follows the cels, and where the `value` and `key` lines of a layer's
/// motion follow its `layer` line, so a drawing with a motion is in format 5 too; a drawing with
/// an opacity that is not full or a group in format 6, which is format 5 where the motion lines
/// may also be of the opacity, and where a group has a `group <open|closed>` line and a layer in
/// a group a `depth <n>` line after its `layer` line; a drawing with live effects in format 7,
/// which is format 6 where the `effect` and `param` lines of a layer's stack follow its motion
/// lines; a drawing with a live effect that moves cells (Wave, Jitter, Scatter, Trails) in
/// format 8, which is format 7 where an older version has no such identifier; any other with a
/// mirror axis in
/// format 3, with its `cells` and `mirror` lines; any other with square cells in format 2, with
/// its `cells` line; any other in format 1, byte for byte as it always was.
pub fn write_project(doc: &Document) -> String {
    let cells = match doc.cell_shape() {
        CellShape::Native => "native",
        CellShape::Square => "square",
    };
    let mirror = doc.mirror();
    let moves = doc.layers().iter().any(|layer| !layer.motion.is_neutral());
    let fades = doc
        .layers()
        .iter()
        .any(|layer| needs_format_6(&layer.motion) || layer.group.is_some());
    let effects = doc
        .layers()
        .iter()
        .any(|layer| needs_format_7(&layer.motion));
    let motion_effects = doc
        .layers()
        .iter()
        .any(|layer| needs_format_8(&layer.motion));
    let format = if motion_effects {
        8
    } else if effects {
        7
    } else if fades {
        6
    } else if !doc.is_dense() || moves {
        5
    } else if doc.reference().is_some() {
        4
    } else if mirror.is_on() {
        3
    } else if doc.cell_shape() == CellShape::Square {
        2
    } else {
        1
    };
    let mut out = format!("asciitect {format}\n");
    out.push_str(&format!("canvas {} {}\n", doc.cols(), doc.rows()));
    if format >= 2 {
        out.push_str(&format!("cells {cells}\n"));
    }
    if format >= 3 {
        let axis = |place: Option<u32>| place.map_or_else(|| "-".to_owned(), |p| p.to_string());
        out.push_str(&format!(
            "mirror {} {}\n",
            axis(mirror.vertical),
            axis(mirror.horizontal)
        ));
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
        if let Some(group) = layer.group {
            out.push_str(if group.open {
                "group open\n"
            } else {
                "group closed\n"
            });
        }
        if layer.depth > 0 {
            out.push_str(&format!("depth {}\n", layer.depth));
        }
        write_motion(&mut out, &layer.motion);
        write_effects(&mut out, &layer.motion.effects);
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
    let layers = doc.layers().len();
    let slots = doc.cel_slots();
    for frame in 0..doc.frames().len() {
        for layer in 0..layers {
            // A drawing shared with the frame before is told by one line, written once above.
            if frame > 0 && slots[frame * layers + layer] == slots[(frame - 1) * layers + layer] {
                out.push_str(&format!("same {layer} {frame}\n"));
                continue;
            }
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
/// of the font, then the layers, frames and tags, then the cels row by row (in format 5, a `same`
/// line for a cel that continues the block before), then the reference picture: always in format
/// 4, if the file does not end there in format 5.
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
    mirror: Mirror,
    palette: Palette,
}

/// Everything but the cels, and the cels read so far.
struct Cels {
    start: Start,
    font: Font,
    layers: Vec<Layer>,
    frames: Vec<Frame>,
    tags: Vec<Tag>,
    /// Each drawing read, once, in the order the file gives them.
    cels: Vec<Grid>,
    /// The drawing, as an index in `cels`, of each cel read so far (a `same` line repeats one).
    slots: Vec<u32>,
    /// The cel being read and the next row of it, once its `cel` line is read.
    open: Option<(Grid, u32)>,
}

/// A format 4 file whose drawing is read, and the reference picture being read.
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
                        slots,
                        ..
                    } = *cels;
                    let parts = DocumentParts {
                        cols: start.cols,
                        rows: start.rows,
                        palette: start.palette,
                        font,
                        cell_shape: start.cell_shape,
                        mirror: start.mirror,
                        layers,
                        frames,
                        cels,
                        slots: (start.format >= 5).then_some(slots),
                        tags,
                    };
                    // Every cell was checked as it was read. Format 5 and later have a picture
                    // only if the file goes on after the cels.
                    if start.format < 4 || (start.format >= 5 && lines.at_end()) {
                        lines.expect_end()?;
                        return Document::from_checked_cells(parts)
                            .map(Some)
                            .map_err(|e| lines.error(e.text()));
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
                    return Document::from_checked_cells(open.parts)
                        .and_then(|doc| doc.with_reference(Some(reference)))
                        .map(Some)
                        .map_err(|e| lines.error(e.text()));
                }
                Stage::Finished => {
                    return Err(lines.error(ErrorText::FileAlreadyRead {
                        kind: FormatKind::Project,
                    }));
                }
            }
        }
    }
}

/// The header, the canvas, the shape of the cells, the mirror axes and the palette.
fn read_start(lines: &mut Lines) -> Result<Start, FormatError> {
    let format = header(lines, "asciitect", FormatKind::Project, 8)?;

    let fields = lines.fields("canvas", 2)?;
    let cols: u32 = lines.number(fields[0])?;
    let rows: u32 = lines.number(fields[1])?;
    let valid = 1..=MAX_CANVAS;
    if !valid.contains(&cols) || !valid.contains(&rows) {
        return Err(lines.error(DocError::BadCanvasSize.text()));
    }
    // Format 1 has no `cells` line, and its drawings have native cells; formats 2 and up have
    // it, and formats 3 and up a `mirror` line after it.
    let cell_shape = if format >= 2 {
        read_cell_shape(lines)?
    } else {
        CellShape::Native
    };
    let mirror = if format >= 3 {
        read_mirror(lines, cols, rows)?
    } else {
        Mirror::OFF
    };

    let mut palette = Palette::new();
    for _ in 0..count(lines, "palette")? {
        let text = lines.next_line()?.trim();
        let rgb = Rgb::from_hex(text).ok_or_else(|| {
            lines.error(ErrorText::FileBadColor {
                text: text.to_owned(),
            })
        })?;
        palette.push(rgb);
    }
    Ok(Start {
        format,
        cols,
        rows,
        cell_shape,
        mirror,
        palette,
    })
}

/// Reads the `group <open|closed>` and `depth <n>` lines that may follow a `layer` line in a
/// format 6 file: whether the layer is a group, and how many groups hold it.
fn read_group_lines(lines: &mut Lines, start: &Start) -> Result<(Option<Group>, u8), FormatError> {
    let next_is = |lines: &Lines, keyword: &str| {
        start.format >= 6
            && lines
                .peek_line()
                .is_some_and(|line| line.split_whitespace().next() == Some(keyword))
    };
    let mut group = None;
    if next_is(lines, "group") {
        let state = lines.fields("group", 1)?[0];
        let open = match state {
            "open" => true,
            "closed" => false,
            _ => {
                return Err(lines.error(ErrorText::FileGroupState {
                    text: state.to_owned(),
                }));
            }
        };
        group = Some(Group { open });
    }
    let mut depth = 0;
    if next_is(lines, "depth") {
        let text = lines.fields("depth", 1)?[0];
        depth = lines.number(text)?;
        if depth == 0 || depth > MAX_DEPTH {
            return Err(lines.error(DocError::BadGroups.text()));
        }
    }
    Ok((group, depth))
}

/// Reads the `cells <native|square>` line that a format 2 file has after its canvas.
fn read_cell_shape(lines: &mut Lines) -> Result<CellShape, FormatError> {
    match lines.fields("cells", 1)?[0] {
        "native" => Ok(CellShape::Native),
        "square" => Ok(CellShape::Square),
        other => Err(lines.error(ErrorText::FileCellShape {
            text: other.to_owned(),
        })),
    }
}

/// Reads the `mirror <vertical> <horizontal>` line that a file of format 3 or more has after its
/// `cells` line: a place in half cells, or `-` for an axis that is off. A place outside the
/// canvas is refused by name.
fn read_mirror(lines: &mut Lines, cols: u32, rows: u32) -> Result<Mirror, FormatError> {
    let fields = lines.fields("mirror", 2)?;
    let axis = |text: &str, side: u32, name: MirrorAxis| -> Result<Option<u32>, FormatError> {
        if text == "-" {
            return Ok(None);
        }
        let place: u32 = text.parse().map_err(|_| {
            lines.error(ErrorText::FileMirrorSyntax {
                axis: name,
                text: text.to_owned(),
            })
        })?;
        let in_canvas = (1..2 * side).contains(&place);
        if in_canvas {
            Ok(Some(place))
        } else {
            Err(lines.error(ErrorText::FileMirrorOutside {
                axis: name,
                place,
                max: 2 * side - 1,
            }))
        }
    };
    Ok(Mirror {
        vertical: axis(fields[0], cols, MirrorAxis::Vertical)?,
        horizontal: axis(fields[1], rows, MirrorAxis::Horizontal)?,
    })
}

/// The layers, the frames and the tags, after the font. A count that puts the drawing over the
/// cell budget is refused on its own line, before any line it announces is read and long before
/// the first grid is allocated.
fn read_timeline(lines: &mut Lines, start: Start, font: Font) -> Result<Cels, FormatError> {
    let mut layers = Vec::new();
    let layer_count = count(lines, "layers")?;
    if layer_count == 0 {
        return Err(lines.error(DocError::NoLayer.text()));
    }
    // One frame at least, so layers alone over the budget are refused here, not at `frames`.
    check_budget(lines, layer_count, 1, &start)?;
    // The furthest key of each layer and its line, checked once the frames are known.
    let mut furthest: Vec<(usize, usize)> = Vec::new();
    for index in 0..layer_count {
        let line = lines.next_line()?;
        let mut parts = line.splitn(4, ' ');
        let visible = match (parts.next(), parts.next()) {
            (Some("layer"), Some("visible")) => true,
            (Some("layer"), Some("hidden")) => false,
            _ => return Err(lines.error(ErrorText::FileExpectedLayer)),
        };
        let locked = match parts.next() {
            Some("locked") => true,
            Some("unlocked") => false,
            _ => return Err(lines.error(ErrorText::FileExpectedLayer)),
        };
        let name = one_line(parts.next().unwrap_or(""));
        let (group, depth) = read_group_lines(lines, &start)?;
        // Each layer must take a depth the one above allows: checked from below, pair by pair.
        let below_too_deep = layers
            .last()
            .is_some_and(|below: &Layer| below.depth > depth + u8::from(group.is_some()));
        if below_too_deep || (index + 1 == layer_count && depth > 0) {
            return Err(lines.error(DocError::BadGroups.text()));
        }
        let mut motion = MotionRead::default();
        // Format 5 only: in an older file such a line is not a layer line, and is refused as one.
        while start.format >= 5 && is_motion_line(lines) {
            motion.line(lines, start.format)?;
        }
        furthest.extend(motion.furthest);
        let mut effects = EffectsRead::default();
        // Format 7 only, after the motion lines.
        while start.format >= 7 && is_effect_line(lines) {
            effects.line(lines)?;
        }
        furthest.extend(effects.furthest);
        let mut motion = motion.motion;
        motion.effects = effects.effects;
        layers.push(Layer {
            name,
            visible,
            locked,
            motion: Box::new(motion),
            group,
            depth,
        });
    }

    let mut frames = Vec::new();
    let frame_count = count(lines, "frames")?;
    if frame_count == 0 {
        return Err(lines.error(DocError::NoFrame.text()));
    }
    check_budget(lines, layer_count, frame_count, &start)?;
    if let Some(&(frame, line)) = furthest.iter().find(|&&(frame, _)| frame >= frame_count) {
        return Err(FormatError {
            line,
            message: ErrorText::FileMotionFrame {
                frame,
                frames: frame_count,
            },
        });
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
            return Err(lines.error(ErrorText::FileExpectedTag));
        }
        let from = lines.number(parts.next().unwrap_or(""))?;
        let to = lines.number(parts.next().unwrap_or(""))?;
        if from > to || to >= frames.len() {
            return Err(lines.error(DocError::BadTag(tags.len()).text()));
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
        slots: Vec::new(),
        open: None,
    })
}

/// Refuses `layers` × `frames` cels of the canvas in `start` if they are over the cell budget,
/// as an error at the line last read.
fn check_budget(
    lines: &Lines,
    layers: usize,
    frames: usize,
    start: &Start,
) -> Result<(), FormatError> {
    check_cells(layers, frames, start.cols, start.rows, MAX_CELLS)
        .map_err(|e| lines.error(e.text()))
}

impl Cels {
    /// Reads cels, frame by frame and layer by layer, row by row, until all are read or the
    /// text up to byte `until` is. Returns whether all are read.
    fn read(&mut self, lines: &mut Lines, until: usize) -> Result<bool, FormatError> {
        let (cols, rows) = (self.start.cols, self.start.rows);
        // `read_timeline` kept the cels within the budget, so the product fits; it is still
        // checked, since a wrapped product would be 0 on a 32-bit target and end the reading
        // with no cel at all.
        let total = self
            .layers
            .len()
            .checked_mul(self.frames.len())
            .ok_or_else(|| {
                let cells = cell_count(self.layers.len(), self.frames.len(), cols, rows);
                let refusal = DocError::TooManyCells {
                    cells,
                    limit: MAX_CELLS,
                };
                lines.error(refusal.text())
            })?;
        while self.slots.len() < total && lines.offset() < until {
            let (mut grid, y) = match self.open.take() {
                Some(open) => open,
                None => {
                    let (layer, frame) = (
                        self.slots.len() % self.layers.len(),
                        self.slots.len() / self.layers.len(),
                    );
                    // WHY: `same` is told apart before it is read, so that in a file that
                    // cannot hold it the refusal is the one of a cel out of place.
                    let same = lines
                        .peek_line()
                        .is_some_and(|line| line.split_whitespace().next() == Some("same"));
                    let fields = lines.fields(if same { "same" } else { "cel" }, 2)?;
                    if lines.number::<usize>(fields[0])? != layer
                        || lines.number::<usize>(fields[1])? != frame
                        || (same && (self.start.format < 5 || frame == 0))
                    {
                        return Err(lines.error(ErrorText::FileExpectedCel { layer, frame }));
                    }
                    if same {
                        let before = self.slots[self.slots.len() - self.layers.len()];
                        self.slots.push(before);
                        continue;
                    }
                    (Grid::new(cols, rows), 0)
                }
            };
            let tokens: Vec<&str> = lines.next_line()?.split_whitespace().collect();
            if tokens.len() != cols as usize {
                return Err(lines.error(ErrorText::FileCellCount {
                    expected: cols as usize,
                    found: tokens.len(),
                }));
            }
            for (x, token) in tokens.into_iter().enumerate() {
                let cell = read_cell(token, &self.font, &self.start.palette, lines)?;
                grid.set(x as i32, y as i32, cell);
            }
            if y + 1 == rows {
                self.slots.push(self.cels.len() as u32);
                self.cels.push(grid);
            } else {
                self.open = Some((grid, y + 1));
            }
        }
        Ok(self.slots.len() == total)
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
    let bad = || {
        lines.error(ErrorText::FileBadCell {
            token: token.to_owned(),
        })
    };
    let parts: Vec<&str> = token.split(':').collect();
    let [glyph, fg, bg] = parts[..] else {
        return Err(bad());
    };
    let color = |text: &str| -> Result<ColorId, FormatError> {
        let id = ColorId(lines.number(text)?);
        if !palette.contains(id) {
            return Err(lines.error(ErrorText::UnknownColor { id: id.0 }));
        }
        Ok(id)
    };
    let ink = match (glyph, fg) {
        ("-", "-") => None,
        ("-", _) | (_, "-") => return Err(bad()),
        _ => {
            let glyph = GlyphId(lines.number(glyph)?);
            if !font.contains(glyph) {
                return Err(lines.error(ErrorText::UnknownGlyph { id: glyph.0 }));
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
        mirrored(font, cell_shape, Mirror::OFF)
    }

    /// `drawn` with mirror axes.
    fn mirrored(font: Font, cell_shape: CellShape, mirror: Mirror) -> Document {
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
            mirror,
            layers: vec![Layer {
                name: "Layer 1".to_owned(),
                visible: true,
                locked: false,
                group: None,
                depth: 0,
                motion: Box::default(),
            }],
            frames: vec![Frame { duration_ms: 100 }],
            cels: vec![grid],
            slots: None,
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
        assert!(error.message.to_string().contains("cells"), "{error}");
    }

    #[test]
    fn an_unknown_cell_shape_is_refused() {
        let error = read_project(&format_2("round")).unwrap_err();
        assert_eq!(error.line, 3, "{error}");
        assert!(error.message.to_string().contains("round"), "{error}");
        assert!(
            error.message.to_string().contains("native or square"),
            "{error}"
        );
    }

    /// `TINY` as a format 3 file, whose `mirror` line says `axes`.
    fn format_3(axes: &str) -> String {
        TINY.replace(
            "asciitect 1\ncanvas 2 1\n",
            &format!("asciitect 3\ncanvas 2 1\ncells native\nmirror {axes}\n"),
        )
    }

    fn axes(vertical: Option<u32>, horizontal: Option<u32>) -> Mirror {
        Mirror {
            vertical,
            horizontal,
        }
    }

    #[test]
    fn a_drawing_without_mirror_is_written_as_before() {
        for (shape, header) in [
            (CellShape::Native, "asciitect 1\n"),
            (CellShape::Square, "asciitect 2\n"),
        ] {
            let text = write_project(&mirrored(font_of(2, 4), shape, Mirror::OFF));
            assert!(!text.contains("mirror"), "{text}");
            assert!(text.starts_with(header), "{text}");
        }
    }

    #[test]
    fn a_mirrored_drawing_is_written_in_format_3() {
        let doc = mirrored(font_of(2, 4), CellShape::Native, axes(Some(2), None));
        let text = write_project(&doc);
        assert!(
            text.starts_with("asciitect 3\ncanvas 2 1\ncells native\nmirror 2 -\npalette "),
            "{text}"
        );
    }

    #[test]
    fn a_mirrored_square_drawing_round_trips() {
        let doc = mirrored(font_of(2, 4), CellShape::Square, axes(Some(1), Some(1)));
        let text = write_project(&doc);
        assert!(
            text.starts_with("asciitect 3\ncanvas 2 1\ncells square\nmirror 1 1\n"),
            "{text}"
        );
        let read = read_project(&text).unwrap();
        assert_eq!(read.mirror(), axes(Some(1), Some(1)));
        assert_eq!(read, doc);
    }

    #[test]
    fn format_3_reads_both_axes_and_none() {
        for (text, mirror) in [
            ("- -", Mirror::OFF),
            ("3 -", axes(Some(3), None)),
            ("- 1", axes(None, Some(1))),
            ("1 1", axes(Some(1), Some(1))),
        ] {
            let read = read_project(&format_3(text)).unwrap();
            assert_eq!(read.mirror(), mirror, "mirror {text}");
            assert_eq!(read, mirrored(font_of(2, 2), CellShape::Native, mirror));
        }
    }

    #[test]
    fn format_3_needs_the_mirror_line() {
        let text = TINY.replace(
            "asciitect 1\ncanvas 2 1\n",
            "asciitect 3\ncanvas 2 1\ncells native\n",
        );
        let error = read_project(&text).unwrap_err();
        assert_eq!(error.line, 4, "{error}");
        assert!(error.message.to_string().contains("mirror"), "{error}");
    }

    #[test]
    fn a_mirror_out_of_the_canvas_is_refused_by_name() {
        // The canvas is 2 by 1: a vertical axis may be 1 to 3, a horizontal one only 1.
        for (value, word) in [("0 -", "0"), ("4 -", "4"), ("x -", "x"), ("- 2", "2")] {
            let error = read_project(&format_3(value)).unwrap_err();
            assert_eq!(error.line, 4, "mirror {value}: {error}");
            assert!(error.message.to_string().contains("mirror"), "{error}");
            assert!(error.message.to_string().contains(word), "{error}");
        }
    }

    /// A grid of the canvas of `TINY` with `glyph` in its first cell.
    fn grid_with(glyph: Option<u32>) -> Grid {
        let mut grid = Grid::new(2, 1);
        if let Some(glyph) = glyph {
            let ink = Some(Ink {
                glyph: GlyphId(glyph),
                fg: ColorId(1),
            });
            grid.set(0, 0, Cell { ink, bg: None });
        }
        grid
    }

    /// One layer of `frames` frames showing a single drawing.
    fn one_block(frames: usize) -> Document {
        Document::from_parts(DocumentParts {
            layers: vec![Layer {
                name: "Layer 1".to_owned(),
                visible: true,
                locked: false,
                group: None,
                depth: 0,
                motion: Box::default(),
            }],
            frames: vec![Frame { duration_ms: 100 }; frames],
            cels: vec![grid_with(Some(35))],
            slots: Some(vec![0; frames]),
            ..parts_of(&tiny())
        })
        .unwrap()
    }

    /// The parts of `doc` (its drawings and slots included).
    fn parts_of(doc: &Document) -> DocumentParts {
        DocumentParts {
            cols: doc.cols(),
            rows: doc.rows(),
            palette: doc.palette.clone(),
            font: doc.font.clone(),
            cell_shape: doc.cell_shape(),
            mirror: doc.mirror(),
            layers: doc.layers().to_vec(),
            frames: doc.frames().to_vec(),
            cels: doc.cels().to_vec(),
            slots: Some(doc.cel_slots().to_vec()),
            tags: doc.tags.clone(),
        }
    }

    /// Two layers over three frames: the lower one shows one drawing throughout, the upper one a
    /// drawing per frame. The arena is in the order the file meets the drawings.
    fn two_layers_of_blocks(shape: CellShape, mirror: Mirror) -> Document {
        let layer = |name: &str| Layer {
            name: name.to_owned(),
            visible: true,
            locked: false,
            group: None,
            depth: 0,
            motion: Box::default(),
        };
        let mut backed = grid_with(Some(35));
        backed.set(
            1,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(0)),
            },
        );
        Document::from_parts(DocumentParts {
            cell_shape: shape,
            mirror,
            layers: vec![layer("Back"), layer("Front")],
            frames: vec![Frame { duration_ms: 100 }; 3],
            cels: vec![
                grid_with(Some(35)),
                grid_with(None),
                backed,
                grid_with(None),
            ],
            slots: Some(vec![0, 1, 0, 2, 0, 3]),
            ..parts_of(&drawn(font_of(2, 4), shape))
        })
        .unwrap()
    }

    #[test]
    fn a_block_is_written_in_format_5() {
        let doc = one_block(3);
        assert!(!doc.is_dense());
        let text = write_project(&doc);
        assert!(
            text.starts_with("asciitect 5\ncanvas 2 1\ncells native\nmirror - -\n"),
            "{text}"
        );
        assert!(text.contains("cel 0 0\n"), "{text}");
        assert!(text.contains("same 0 1\n"), "{text}");
        assert!(text.contains("same 0 2\n"), "{text}");
        assert_eq!(text.matches("35:1:-").count(), 1, "{text}");
        assert!(!text.contains("cel 0 1"), "{text}");
    }

    #[test]
    fn format_5_round_trips_blocks() {
        for shape in [CellShape::Native, CellShape::Square] {
            for mirror in [Mirror::OFF, axes(Some(1), Some(1))] {
                let doc = two_layers_of_blocks(shape, mirror);
                let text = write_project(&doc);
                assert!(text.starts_with("asciitect 5\n"), "{text}");
                let read = read_project(&text).unwrap();
                assert_eq!(read.cel_slots(), doc.cel_slots());
                assert_eq!(read, doc);
                // With a reference the block follows the cels, and it is still format 5.
                let with = doc
                    .with_reference(Some(reference_of(3, 2, PLACED)))
                    .unwrap();
                let text = write_project(&with);
                assert!(text.starts_with("asciitect 5\n"), "{text}");
                let read = read_project(&text).unwrap();
                assert_eq!(read.cel_slots(), with.cel_slots());
                assert_eq!(read, with);
            }
        }
    }

    #[test]
    fn a_document_edited_by_gestures_round_trips_equal() {
        use asciitect_core::{Session, Span};
        let mut doc = tiny();
        doc.add_layer("Front");
        for _ in 0..4 {
            doc.add_frame(100);
        }
        // A drawing on frame 0 of both layers; the other frames are blank.
        let ink = tiny().cel(0, 0).unwrap().clone();
        doc.cel_mut(0, 0).unwrap().clone_from(&ink);
        doc.cel_mut(1, 0).unwrap().clone_from(&ink);
        let mut session = Session::new(doc);
        let span = |start, len| Span { start, len };
        let check = |session: &Session, what: &str| {
            let doc = session.doc();
            let text = write_project(doc);
            let read = read_project(&text).unwrap();
            assert_eq!(&read, doc, "{what}\n{text}");
            assert_eq!(write_project(&read), text, "{what}");
        };
        // The upper layer holds a block that starts after the lower one is cut.
        assert!(session.resize_block(1, 0, span(0, 4)));
        check(&session, "stretch on the upper layer");
        assert!(session.resize_block(0, 0, span(0, 4)));
        check(&session, "stretch on the lower layer");
        assert!(session.split_block(0, 2));
        check(&session, "split on the lower layer");
        assert!(session.make_unique(1, 1));
        check(&session, "make unique on the upper layer");
        for (layer, from, to) in [(0, 0, 3), (1, 2, 4), (0, 2, 0)] {
            session.move_block(layer, from, to, true);
            check(&session, "copy of a block");
        }
        session.undo();
        check(&session, "undo");
        assert!(!session.doc().is_dense());
    }

    #[test]
    fn a_format_5_text_of_cels_only_reads_equal_to_the_dense_document() {
        let mut doc = tiny();
        doc.add_frame(100);
        let dense = write_project(&doc);
        let text = dense
            .replace("asciitect 1", "asciitect 5")
            .replace("canvas 2 1\n", "canvas 2 1\ncells native\nmirror - -\n");
        assert_ne!(text, dense);
        let read = read_project(&text).unwrap();
        assert_eq!(read, doc);
        assert_eq!(write_project(&read), dense);
    }

    #[test]
    fn a_block_text_is_written_back_byte_for_byte() {
        let doc = two_layers_of_blocks(CellShape::Square, axes(Some(2), None))
            .with_reference(Some(reference_of(40, 30, PLACED)))
            .unwrap();
        let text = write_project(&doc);
        assert!(text.contains("same 0 1\n"), "{text}");
        assert_eq!(write_project(&read_project(&text).unwrap()), text);
        let plain = write_project(&two_layers_of_blocks(CellShape::Native, Mirror::OFF));
        assert_eq!(write_project(&read_project(&plain).unwrap()), plain);
    }

    #[test]
    fn a_drawing_without_blocks_is_written_as_before() {
        // A copy of a drawing in the next frame is two drawings, not a block: formats 1 to 4.
        let mut doc = tiny();
        doc.add_frame(100);
        assert!(doc.is_dense());
        let text = write_project(&doc);
        assert!(text.starts_with("asciitect 1\n"), "{text}");
        assert!(!text.contains("same"), "{text}");
        let with = doc
            .with_reference(Some(reference_of(2, 2, PLACED)))
            .unwrap();
        assert!(write_project(&with).starts_with("asciitect 4\n"));
    }

    #[test]
    fn same_is_refused_before_format_5_and_at_frame_0() {
        let text = write_project(&one_block(2));
        // In a format 4 file.
        let older = text.replace("asciitect 5", "asciitect 4");
        let error = read_project(&older).unwrap_err();
        let line = older.lines().position(|l| l == "same 0 1").unwrap() + 1;
        assert_eq!(error.line, line, "{error}");
        assert_eq!(
            error.message,
            ErrorText::FileExpectedCel { layer: 0, frame: 1 }
        );
        // At the first frame, which has nothing to continue.
        let first = text.replace("cel 0 0", "same 0 0");
        let error = read_project(&first).unwrap_err();
        assert_eq!(
            error.message,
            ErrorText::FileExpectedCel { layer: 0, frame: 0 }
        );
        // For another layer or frame than the one expected.
        let wrong = text.replace("same 0 1", "same 1 1");
        assert!(read_project(&wrong).is_err());
    }

    #[test]
    fn format_5_ends_after_its_cels_or_has_a_reference() {
        let text = write_project(&one_block(2));
        assert!(read_project(&format!("{text}\n\n")).is_ok());
        let error = read_project(&format!("{text}junk\n")).unwrap_err();
        assert_eq!(error.line, text.matches('\n').count() + 1, "{error}");
    }

    #[test]
    fn format_9_is_refused() {
        let text = format_3("- -").replace("asciitect 3", "asciitect 9");
        let error = read_project(&text).unwrap_err();
        assert_eq!(error.line, 1, "{error}");
        assert!(
            error.message.to_string().contains("newer version"),
            "{error}"
        );
    }

    #[test]
    fn axes_turned_off_write_format_1_or_2_again() {
        let doc = read_project(&format_3("- -")).unwrap();
        assert_eq!(write_project(&doc), TINY);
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
    fn a_project_named_in_bytes_that_are_not_utf8_is_still_a_project() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        // A Linux file name is bytes: `café` in Latin-1 is not UTF-8, and it is still saved
        // as a project.
        for name in [
            &b"caf\xe9.asciitect"[..],
            b"caf\xe9.ASCIITECT",
            b"caf\xe9.asciitect. ",
            b"dir/\xff\xfe.AsciiTect",
        ] {
            assert!(
                is_project_path(Path::new(OsStr::from_bytes(name))),
                "{name:?}"
            );
        }
        for name in [&b"caf\xe9.txt"[..], b"caf\xe9.asciitect.txt", b"caf\xe9"] {
            assert!(
                !is_project_path(Path::new(OsStr::from_bytes(name))),
                "{name:?}"
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn a_project_named_with_an_unpaired_surrogate_is_still_a_project() {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;
        // A Windows file name is 16-bit units, and nothing forces them to pair up.
        let named = |units: &[u16], extension: &str| {
            let mut name = units.to_vec();
            name.extend(extension.encode_utf16());
            OsString::from_wide(&name)
        };
        for extension in [".asciitect", ".ASCIITECT", ".asciitect. "] {
            let name = named(&[0xD800], extension);
            assert!(is_project_path(Path::new(&name)), "{name:?}");
            let name = named(&[b'a' as u16, 0xDC00, b'b' as u16], extension);
            assert!(is_project_path(Path::new(&name)), "{name:?}");
        }
        for extension in [".txt", ".asciitect.txt", ""] {
            let name = named(&[0xD800], extension);
            assert!(!is_project_path(Path::new(&name)), "{name:?}");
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

    /// A valid format 4 file of a one pixel reference, and the number from 0 of its `png` line.
    fn format_4() -> (String, usize) {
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
    fn a_drawing_with_a_reference_is_written_in_format_4() {
        let reference = reference_of(1, 1, PLACED);
        let png = reference.picture.png().clone();
        let doc = referenced(font_of(2, 2), CellShape::Native, reference);
        // Format 4 always has its `cells` and `mirror` lines, then the block after the last cel.
        let expected = format!(
            "{}reference 3 -4 7 50 visible\npng {}\n  {}\n",
            TINY.replace(
                "asciitect 1\ncanvas 2 1\n",
                "asciitect 4\ncanvas 2 1\ncells native\nmirror - -\n"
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
            text.starts_with("asciitect 4\ncanvas 2 1\ncells square\nmirror - -\npalette "),
            "{text}"
        );
    }

    #[test]
    fn a_mirrored_drawing_with_a_reference_round_trips() {
        let doc = mirrored(font_of(2, 4), CellShape::Square, axes(Some(1), None))
            .with_reference(Some(reference_of(3, 2, PLACED)))
            .unwrap();
        let text = write_project(&doc);
        assert!(
            text.starts_with("asciitect 4\ncanvas 2 1\ncells square\nmirror 1 -\npalette "),
            "{text}"
        );
        let read = read_project(&text).unwrap();
        assert_eq!(read.mirror(), axes(Some(1), None));
        assert_eq!(read, doc);
        // Without its reference, the drawing goes back to format 3.
        let text = write_project(&doc.with_reference(None).unwrap());
        assert!(text.starts_with("asciitect 3\n"), "{text}");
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
    fn format_4_has_its_cells_and_mirror_lines() {
        let (text, _) = format_4();
        let error = read_project(&text.replace("cells native\n", "")).unwrap_err();
        assert_eq!(error.line, 3, "{error}");
        assert!(error.message.to_string().contains("cells"), "{error}");
        let error = read_project(&text.replace("mirror - -\n", "")).unwrap_err();
        assert_eq!(error.line, 4, "{error}");
        assert!(error.message.to_string().contains("mirror"), "{error}");
        let square = text.replace("cells native", "cells square");
        assert_eq!(
            read_project(&square).unwrap().cell_shape(),
            CellShape::Square
        );
    }

    #[test]
    fn format_4_needs_its_reference() {
        // The file ends where the block should begin: the empty line after the last newline is
        // the line that does not say `reference`.
        let (text, png_line) = format_4();
        let reference_line = png_line - 1;
        let without = &text[..text.find("reference 3").unwrap()];
        let error = read_project(without).unwrap_err();
        assert_eq!(error.line, without.matches('\n').count() + 1, "{error}");
        assert_eq!(error.line, reference_line + 1, "{error}");
        assert!(
            error.message.to_string().contains("expected `reference`"),
            "{error}"
        );
        // The `png` line is as necessary.
        let lines: Vec<&str> = text.lines().collect();
        let only_placement = format!("{}\n", lines[..png_line].join("\n"));
        let error = read_project(&only_placement).unwrap_err();
        assert_eq!(error.line, png_line + 1, "{error}");
        assert!(
            error.message.to_string().contains("expected `png`"),
            "{error}"
        );
    }

    #[test]
    fn formats_1_to_3_have_no_reference() {
        // A block after the cels of an older format is content the format does not have.
        let (text, _) = format_4();
        let older = [
            text.replace("asciitect 4", "asciitect 3"),
            text.replace(
                "asciitect 4\ncanvas 2 1\ncells native\nmirror - -\n",
                "asciitect 2\ncanvas 2 1\ncells native\n",
            ),
            text.replace(
                "asciitect 4\ncanvas 2 1\ncells native\nmirror - -\n",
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
            assert!(
                error.message.to_string().contains("unexpected content"),
                "{error}"
            );
        }
    }

    #[test]
    fn a_broken_reference_block_is_refused_on_its_line() {
        let (text, png_line) = format_4();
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
            assert!(
                error.message.to_string().contains(needle),
                "{broken:?} gave {error}"
            );
        }
        // Trailing blank lines are as harmless after the block as after the cels.
        assert!(read_project(&format!("{text}\n\n")).is_ok());
    }

    #[test]
    fn a_padded_line_must_end_the_picture() {
        // `=` only ever ends the whole picture: the writer pads nothing before that.
        let (text, png_line) = format_4();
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
        assert!(error.message.to_string().contains("last line"), "{error}");
    }

    #[test]
    fn a_reference_that_is_not_an_rgba_png_is_refused() {
        let (text, png_line) = format_4();
        let gray = plain_png(2, 2, png::ColorType::Grayscale);
        let error = read_project(&with_png(&text, &gray)).unwrap_err();
        assert_eq!(error.line, png_line + 1, "the line of `png`: {error}");
        assert_eq!(
            error.message.to_string(),
            "the reference image must be an 8-bit RGBA PNG"
        );
        // Nor is what is no image at all, or nothing.
        for bytes in [&b"not a picture"[..], &b""[..]] {
            let error = read_project(&with_png(&text, bytes)).unwrap_err();
            assert_eq!(error.line, png_line + 1, "{error}");
            assert_eq!(
                error.message.to_string(),
                "the reference image must be an 8-bit RGBA PNG"
            );
        }
    }

    #[test]
    fn a_reference_larger_than_a_limit_of_a_picture_is_refused() {
        // Wider than a picture may be: a small file, since the pixels are all alike.
        let (text, png_line) = format_4();
        let wide = plain_png(8193, 1, png::ColorType::Rgba);
        let error = read_project(&with_png(&text, &wide)).unwrap_err();
        assert_eq!(error.line, png_line + 1, "{error}");
        assert!(
            error
                .message
                .to_string()
                .contains("larger than 8192 pixels"),
            "{error}"
        );
    }

    #[test]
    fn a_damaged_png_is_refused_on_its_png_line() {
        let (text, png_line) = format_4();
        let picture = reference_of(40, 30, PLACED).picture;
        let png = picture.png();
        let error = read_project(&with_png(&text, &png[..png.len() / 2])).unwrap_err();
        assert_eq!(error.line, png_line + 1, "{error}");
        assert!(
            error
                .message
                .to_string()
                .starts_with("the reference image is damaged: "),
            "{error}"
        );
    }

    #[test]
    fn a_reference_larger_than_the_limit_is_refused_before_reading_it() {
        let (text, png_line) = format_4();
        let limit = MAX_PICTURE_PNG_BYTES;
        let before = &text[..text.find("\npng ").unwrap() + 1];
        // One byte too many, and not a line of base64 to follow.
        let error = read_project(&format!("{before}png {}\n", limit + 1)).unwrap_err();
        assert_eq!(error.line, png_line + 1, "{error}");
        assert_eq!(
            error.message.to_string(),
            "the reference image is larger than 32 MiB"
        );
        // At the limit it is read: here, until the file ends, for the lines are not there.
        let error = read_project(&format!("{before}png {limit}\n")).unwrap_err();
        assert!(
            !error.message.to_string().contains("larger than"),
            "{error}"
        );
        assert!(error.line > png_line + 1, "{error}");
        // A number past what a size can hold is not a number.
        let error = read_project(&format!("{before}png 99999999999999999999\n")).unwrap_err();
        assert!(
            error.message.to_string().contains("not a valid number"),
            "{error}"
        );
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
                TINY.replace("asciitect 1", "asciitect 9"),
                Some(1),
                "this project file needs a newer version of Asciitect (format 9)",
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
            assert!(
                error.message.to_string().contains(needle),
                "{text:?} gave {error}"
            );
        }
    }

    /// `TINY` up to its `layers` line, on a canvas of `cols` × `rows`, then `layers` and `frames`
    /// lines declaring these counts followed by that many layer and frame lines: the file a
    /// reader meets when the counts, not the cels, are what is large. It stops before the cels.
    fn declaring(cols: u32, rows: u32, layers: usize, frames: usize) -> String {
        let start = TINY.split("layers 1").next().unwrap();
        let mut text = start.replace("canvas 2 1", &format!("canvas {cols} {rows}"));
        text.push_str(&format!("layers {layers}\n"));
        text.push_str(&"layer visible unlocked L\n".repeat(layers));
        text.push_str(&format!("frames {frames}\n"));
        text.push_str(&"frame 100\n".repeat(frames));
        text.push_str("tags 0\n");
        text
    }

    /// The 1-based number of the `frames` line of a file made by `declaring`: the `layers`
    /// line is the 10th of `TINY`, then come the layer lines.
    fn frames_line(layers: usize) -> usize {
        10 + layers + 1
    }

    #[test]
    fn a_file_over_the_budget_is_refused_at_its_frames_line() {
        // 24 layers fit by themselves (25,165,824 cells); the second frame is what goes over.
        let text = declaring(1024, 1024, 24, 2);
        let error = read_project(&text).unwrap_err();
        assert_eq!(error.line, frames_line(24), "{error}");
        assert!(
            error
                .message
                .to_string()
                .starts_with("too many cells: 50,331,648 is over the limit of 50,000,000"),
            "{error}"
        );
    }

    #[test]
    fn layers_alone_over_the_budget_are_refused_at_their_own_line() {
        let text = declaring(1024, 1024, 48, 1);
        let error = read_project(&text).unwrap_err();
        assert_eq!(error.line, 10, "{error}");
        assert!(
            error
                .message
                .to_string()
                .starts_with("too many cells: 50,331,648 is over the limit of 50,000,000"),
            "{error}"
        );
    }

    #[test]
    fn a_file_whose_counts_multiply_past_the_address_space_is_refused_quickly() {
        // 65,536 layers × 65,536 frames is 2^32 cels: 0 once wrapped to 32 bits, so a browser
        // would have taken the file for an empty one. It is about 2 MB of text.
        let text = declaring(1, 1, 65_536, 65_536);
        assert!(text.len() > 2_000_000, "{}", text.len());
        let error = read_project(&text).unwrap_err();
        assert_eq!(error.line, frames_line(65_536), "{error}");
        assert!(
            error
                .message
                .to_string()
                .starts_with("too many cells: 4,294,967,296 is over the limit of 50,000,000"),
            "{error}"
        );
    }

    #[test]
    fn an_absurd_layer_count_is_refused_before_its_lines_are_read() {
        let start = TINY.split("layers 1").next().unwrap();
        let text = format!("{start}layers 18446744073709551615\n");
        let error = read_project(&text).unwrap_err();
        assert_eq!(error.line, 10, "{error}");
        assert!(
            error
                .message
                .to_string()
                .starts_with("too many cells: 18,446,744,073,709,551,615 is over the limit"),
            "{error}"
        );
    }

    #[test]
    fn counts_within_the_budget_go_on_to_the_cels() {
        // 4 layers × 5 frames × 5 × 5 is far under the budget, so the reader gets past the
        // counts and asks for the first cel, which this file does not have.
        let text = declaring(5, 5, 4, 5);
        let error = read_project(&text).unwrap_err();
        assert_eq!(error.message.to_string(), "expected `cel`", "{error}");
    }

    /// Two layers in a group over three frames, with live effects on a layer and on the group:
    /// constants, keys, an effect turned off.
    fn with_effects() -> Document {
        use asciitect_core::effects::{Effect, ParamValue};
        use asciitect_core::{Group, LiveEffect};
        let mut doc = two_layers_of_blocks(CellShape::Native, Mirror::OFF);
        let mut parts = parts_of(&doc);
        parts.layers[0].depth = 1;
        parts.layers.push(Layer {
            name: "Group".to_owned(),
            visible: true,
            locked: false,
            group: Some(Group { open: true }),
            depth: 0,
            motion: Box::default(),
        });
        parts.layers[1].depth = 1;
        parts.cels.push(grid_with(None));
        let slots = parts.slots.take().unwrap();
        parts.slots = Some(
            slots
                .chunks(2)
                .flat_map(|frame| [frame[0], frame[1], 4])
                .collect(),
        );
        doc = Document::from_parts(parts).unwrap();
        let mut hue = LiveEffect::new(Effect::Hue);
        assert!(hue.set(1, None, ParamValue::Number(-40)));
        assert!(hue.set(0, Some(0), ParamValue::Number(-180)));
        assert!(hue.set(0, Some(2), ParamValue::Number(180)));
        let mut off = LiveEffect::new(Effect::ReplaceColor);
        off.on = false;
        assert!(off.set(1, Some(1), ParamValue::Color(ColorId(1))));
        doc.layer_mut(0).unwrap().motion.effects = vec![hue, off];
        let mut glyph = LiveEffect::new(Effect::ReplaceGlyph);
        assert!(glyph.set(0, None, ParamValue::Glyph(Some(GlyphId(35)))));
        doc.layer_mut(2).unwrap().motion.effects = vec![glyph];
        doc.validate().unwrap();
        doc
    }

    #[test]
    fn format_7_round_trips_constants_keys_off_and_groups() {
        let doc = with_effects();
        let text = write_project(&doc);
        assert!(text.starts_with("asciitect 7\n"), "{text}");
        assert!(text.contains(
            "layer visible unlocked Back\ndepth 1\neffect hue on\nparam 0 key 0 -180 linear\n\
             param 0 key 2 180 linear\nparam 1 value -40\neffect replace-color off\n\
             param 1 key 1 1 hold\n"
        ));
        assert!(text.contains("group open\neffect replace-glyph on\nparam 0 value 35\n"));
        let read = read_project(&text).unwrap();
        assert_eq!(read, doc);
        assert_eq!(write_project(&read), text);
    }

    #[test]
    fn formats_1_to_6_open_with_empty_stacks() {
        let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
        let mut texts = vec![
            TINY.to_owned(),
            format_2("square"),
            format_3("1 -"),
            format_4().0,
            write_project(&one_block(2)),
        ];
        for name in ["block.asciitect", "motion.asciitect"] {
            texts.push(std::fs::read_to_string(golden.join(name)).unwrap());
        }
        let mut grouped = with_effects();
        for layer in 0..3 {
            grouped.layer_mut(layer).unwrap().motion.effects.clear();
        }
        texts.push(write_project(&grouped));
        let formats: Vec<&str> = texts.iter().map(|t| &t[..11]).collect();
        for format in 1..=6 {
            assert!(
                formats.contains(&format!("asciitect {format}").as_str()),
                "format {format}: {formats:?}"
            );
        }
        for text in &texts {
            let doc = read_project(text).unwrap();
            assert!(doc.layers().iter().all(|l| l.motion.effects.is_empty()));
        }
    }

    #[test]
    fn a_drawing_without_effects_keeps_its_format() {
        let mut grouped = with_effects();
        for layer in 0..3 {
            grouped.layer_mut(layer).unwrap().motion.effects.clear();
        }
        for (doc, format) in [(tiny(), 1), (one_block(2), 5), (grouped, 6)] {
            let text = write_project(&doc);
            assert!(text.starts_with(&format!("asciitect {format}\n")), "{text}");
            assert!(!text.contains("\neffect ") && !text.contains("\nparam "));
        }
    }

    #[test]
    fn an_unknown_effect_is_refused_as_newer() {
        let text = write_project(&with_effects()).replace("effect hue on", "effect sparkle on");
        let error = read_project(&text).unwrap_err();
        assert_eq!(
            error.message.to_string(),
            "this project file needs a newer version of Asciitect (format 8)"
        );
        assert!(error.line > 1);
    }

    #[test]
    fn a_value_out_of_bounds_is_brought_within() {
        use asciitect_core::effects::ParamValue;
        let text =
            write_project(&with_effects()).replace("param 1 value -40", "param 1 value -400");
        let doc = read_project(&text).unwrap();
        let hue = &doc.layers()[0].motion.effects[0];
        assert_eq!(hue.value_at(1, 0), ParamValue::Number(-100));
    }

    /// `with_effects` plus the four motion effects: Wave with constants on a layer, Jitter off
    /// with held keys, Trails, and Scatter on the group.
    fn with_motion_effects() -> Document {
        use asciitect_core::LiveEffect;
        use asciitect_core::effects::{Effect, ParamValue, at};
        let mut doc = with_effects();
        let mut wave = LiveEffect::new(Effect::Wave);
        assert!(wave.set(at::wave::DIRECTION, None, ParamValue::Choice(1)));
        assert!(wave.set(at::wave::AMPLITUDE, None, ParamValue::Number(5)));
        assert!(wave.set(at::wave::SPEED, Some(0), ParamValue::Number(-100)));
        assert!(wave.set(at::wave::SPEED, Some(2), ParamValue::Number(100)));
        let mut jitter = LiveEffect::new(Effect::Jitter);
        jitter.on = false;
        assert!(jitter.set(at::jitter::HOLD, Some(1), ParamValue::Number(7)));
        assert!(jitter.set(at::jitter::SEED, None, ParamValue::Number(42)));
        let mut trails = LiveEffect::new(Effect::Trails);
        assert!(trails.set(at::trails::LENGTH, None, ParamValue::Number(5)));
        let mut scatter = LiveEffect::new(Effect::Scatter);
        assert!(scatter.set(at::scatter::AMOUNT, None, ParamValue::Number(80)));
        assert!(scatter.set(at::scatter::SEED, None, ParamValue::Number(9)));
        doc.layer_mut(0)
            .unwrap()
            .motion
            .effects
            .extend([wave, jitter]);
        doc.layer_mut(1).unwrap().motion.effects.push(trails);
        doc.layer_mut(2).unwrap().motion.effects.push(scatter);
        doc.validate().unwrap();
        doc
    }

    #[test]
    fn a_drawing_with_a_motion_effect_round_trips_in_format_8() {
        let doc = with_motion_effects();
        let text = write_project(&doc);
        assert!(
            text.starts_with(
                "asciitect 8
"
            ),
            "{text}"
        );
        for line in [
            "effect wave on
",
            "param 0 value 1
",
            "param 1 value 5
",
            "param 3 key 0 -100 linear
",
            "effect jitter off
",
            "param 2 key 1 7 hold
",
            "param 3 value 42
",
            "effect trails on
",
            "param 0 value 5
",
            "param 0 value 35
effect scatter on
param 0 value 80
",
        ] {
            assert!(text.contains(line), "{line:?} in {text}");
        }
        let read = read_project(&text).unwrap();
        assert_eq!(read, doc);
        assert_eq!(write_project(&read), text);
    }

    #[test]
    fn one_motion_effect_on_one_layer_is_enough_for_format_8() {
        use asciitect_core::LiveEffect;
        use asciitect_core::effects::Effect;
        // Switched off, and alone on a drawing that is otherwise format 1.
        let mut doc = tiny();
        let mut wave = LiveEffect::new(Effect::Wave);
        wave.on = false;
        doc.layer_mut(0).unwrap().motion.effects.push(wave);
        let text = write_project(&doc);
        assert!(
            text.starts_with(
                "asciitect 8
"
            ),
            "{text}"
        );
        assert_eq!(read_project(&text).unwrap(), doc);
    }

    #[test]
    fn a_drawing_without_a_motion_effect_keeps_its_format() {
        // Colour effects only: still 7, and the golden files stay what they were.
        let text = write_project(&with_effects());
        assert!(
            text.starts_with(
                "asciitect 7
"
            ),
            "{text}"
        );
        let mut doc = with_motion_effects();
        for layer in 0..3 {
            doc.layer_mut(layer)
                .unwrap()
                .motion
                .effects
                .retain(|live| !live.effect.moves());
        }
        assert!(write_project(&doc).starts_with(
            "asciitect 7
"
        ));
        let golden = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
        for (name, format) in [("block.asciitect", 5), ("motion.asciitect", 5)] {
            let text = std::fs::read_to_string(golden.join(name)).unwrap();
            assert!(
                text.starts_with(&format!(
                    "asciitect {format}
"
                )),
                "{name}"
            );
            assert_eq!(write_project(&read_project(&text).unwrap()), text);
        }
    }

    #[test]
    fn formats_1_to_7_still_open() {
        // A format 7 file that holds a motion effect (made by hand) is read, not refused.
        let text = write_project(&with_motion_effects()).replacen("asciitect 8", "asciitect 7", 1);
        let doc = read_project(&text).unwrap();
        assert_eq!(doc, with_motion_effects());
        let colour = write_project(&with_effects());
        assert!(read_project(&colour).is_ok());
        for text in [
            TINY.to_owned(),
            format_2("square"),
            format_3("1 -"),
            format_4().0,
        ] {
            assert!(read_project(&text).is_ok());
        }
    }

    #[test]
    fn format_9_and_an_unknown_effect_are_refused_as_newer() {
        let text = write_project(&with_motion_effects());
        let error = read_project(&text.replacen("asciitect 8", "asciitect 9", 1)).unwrap_err();
        assert_eq!(
            error.message.to_string(),
            "this project file needs a newer version of Asciitect (format 9)"
        );
        assert_eq!(error.line, 1);
        let error = read_project(&text.replace("effect wave on", "effect ripple on")).unwrap_err();
        assert_eq!(
            error.message.to_string(),
            "this project file needs a newer version of Asciitect (format 8)"
        );
    }

    #[test]
    fn a_motion_value_out_of_bounds_is_brought_within() {
        use asciitect_core::effects::ParamValue;
        let text =
            write_project(&with_motion_effects()).replace("param 1 value 5", "param 1 value 99");
        let doc = read_project(&text).unwrap();
        let wave = &doc.layers()[0].motion.effects[2];
        assert_eq!(wave.value_at(1, 0), ParamValue::Number(16));
    }

    #[test]
    fn a_key_past_the_last_frame_is_refused() {
        let text = write_project(&with_effects());
        let text = text.replace("param 0 key 2 180 linear", "param 0 key 3 180 linear");
        let error = read_project(&text).unwrap_err();
        assert_eq!(
            error.message.to_string(),
            "a key on image 3, but the file has 3 images"
        );
        let line = text
            .lines()
            .position(|l| l == "param 0 key 3 180 linear")
            .unwrap();
        assert_eq!(error.line, line + 1);
    }

    #[test]
    fn a_glyph_or_colour_the_drawing_lacks_reads() {
        use asciitect_core::effects::ParamValue;
        let text = write_project(&with_effects())
            .replace("param 1 key 1 1 hold", "param 1 key 1 99 hold")
            .replace("param 0 value 35", "param 0 value 9999");
        let doc = read_project(&text).unwrap();
        let off = &doc.layers()[0].motion.effects[1];
        assert_eq!(off.value_at(1, 1), ParamValue::Color(ColorId(99)));
        let glyph = &doc.layers()[2].motion.effects[0];
        assert_eq!(glyph.value_at(0, 0), ParamValue::Glyph(Some(GlyphId(9999))));
        // The effects that name them change nothing, and nothing panics.
        assert_eq!(doc.flatten(1), {
            let mut plain = doc.clone();
            plain.layer_mut(0).unwrap().motion.effects.remove(1);
            plain.layer_mut(2).unwrap().motion.effects.clear();
            plain.flatten(1)
        });
        assert_eq!(write_project(&doc), text);
    }
}
