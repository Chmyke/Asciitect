//! ROLE: Read a project or a font file a slice at a time, as a `Job`, so that a large file
//! does not freeze the window.
//! INVARIANTS: The same reader as `read_project` and `read_font_file`: the same document or
//! the same error, at the same line, whatever the pace.

use std::sync::Arc;

use asciitect_core::{Document, Font};
use asciitect_text::{ErrorText, FormatKind};

use crate::fontblock::FontRead;
use crate::project::ProjectRead;
use crate::text::{FormatError, LineIndex, Lines, header};
use crate::{Job, Progress, Step};

/// Bytes of the file a step reads, about. Measured on the desktop (release), a project is read
/// at about 55 MB/s: a step takes about 9 ms there.
pub(crate) const STEP_BYTES: usize = 512 * 1024;

/// Two work units per byte read: a million units take about 9 ms, as for the other jobs.
pub(crate) const UNITS_PER_BYTE: u64 = 2;

/// The text of a file, its lines, and where the reading stands.
struct Text {
    text: Arc<str>,
    index: LineIndex,
    next: usize,
    progress: Progress,
}

impl Text {
    fn new(text: Arc<str>) -> Self {
        let index = LineIndex::new(&text);
        // A lower bound: a step can stop short of its bytes at the end of a part of the file.
        let total = u32::try_from(text.len().div_ceil(STEP_BYTES).max(1)).unwrap_or(u32::MAX);
        Self {
            text,
            index,
            next: 0,
            progress: Progress { done: 0, total },
        }
    }

    /// Runs `read` over the next slice of the file and keeps where it stopped. Returns what it
    /// read, and the cost of reading it.
    fn step<T>(
        &mut self,
        read: impl FnOnce(&mut Lines, usize) -> Result<Option<T>, FormatError>,
    ) -> Result<Step<T>, FormatError> {
        let mut lines = Lines::at(&self.text, &self.index, self.next);
        let from = lines.offset();
        let result = read(&mut lines, from.saturating_add(STEP_BYTES));
        self.next = lines.position();
        let cost = ((lines.offset() - from) as u64 * UNITS_PER_BYTE).max(1);
        let step = match result? {
            Some(output) => Step::Done { cost, output },
            None => Step::Pending { cost },
        };
        self.progress.done += 1;
        if let Step::Done { .. } = step {
            self.progress.total = self.progress.done;
        } else {
            self.progress.total = self.progress.total.max(self.progress.done + 1);
        }
        Ok(step)
    }
}

/// A project read a slice at a time. Dropping it cancels the reading.
pub struct ProjectJob {
    text: Text,
    read: ProjectRead,
}

impl ProjectJob {
    pub fn new(text: Arc<str>) -> Self {
        Self {
            text: Text::new(text),
            read: ProjectRead::default(),
        }
    }
}

impl Job for ProjectJob {
    type Output = Document;
    type Error = FormatError;

    /// About `STEP_BYTES` of the file, or a few rows of the reference picture, which cost what
    /// they weigh. An error ends the job: `read_project` gives the same.
    fn step(&mut self) -> Result<Step<Document>, FormatError> {
        let read = &mut self.read;
        let step = self.text.step(|lines, until| read.read(lines, until))?;
        let work = self.read.work();
        Ok(match step {
            Step::Pending { cost } => Step::Pending {
                cost: cost.saturating_add(work),
            },
            Step::Done { cost, output } => Step::Done {
                cost: cost.saturating_add(work),
                output,
            },
        })
    }

    fn progress(&self) -> Progress {
        self.text.progress
    }
}

/// A font file read a slice at a time. Dropping it cancels the reading.
pub struct FontFileJob {
    text: Text,
    read: Option<FontRead>,
    over: bool,
}

impl FontFileJob {
    pub fn new(text: Arc<str>) -> Self {
        Self {
            text: Text::new(text),
            read: None,
            over: false,
        }
    }
}

impl Job for FontFileJob {
    type Output = Font;
    type Error = FormatError;

    /// About `STEP_BYTES` of the file. An error ends the job: `read_font_file` gives the same.
    fn step(&mut self) -> Result<Step<Font>, FormatError> {
        let (read, over) = (&mut self.read, &mut self.over);
        self.text.step(|lines, until| {
            if *over {
                return Err(lines.error(ErrorText::FileAlreadyRead {
                    kind: FormatKind::Font,
                }));
            }
            let result = (|| {
                if read.is_none() {
                    header(lines, "asciifont", FormatKind::Font, 1)?;
                    *read = Some(FontRead::begin(lines)?);
                }
                let font = read.as_mut().expect("the font block was begun");
                if !font.glyphs(lines, until)? {
                    return Ok(None);
                }
                lines.expect_end()?;
                Ok(read.take().map(|font| font.font))
            })();
            if !matches!(result, Ok(None)) {
                *over = true;
            }
            result
        })
    }

    fn progress(&self) -> Progress {
        self.text.progress
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture::{PNG_ROWS_PER_STEP, copying_units, decoding_units, noisy_rgba};
    use crate::{
        advance, picture_from_rgba, read_font_file, read_project, write_font_file, write_project,
    };
    use asciitect_core::{Cell, CellShape, ColorId, Ink, Placement, Reference, Session};

    /// A project of about 3 MB: several steps.
    fn big() -> Document {
        let mut doc = Document::new(500, 400, crate::default_font()).unwrap();
        doc.add_frame(100);
        let hash = doc.font.by_char('#').unwrap();
        for frame in 0..2 {
            for y in 0..400 {
                for x in 0..500 {
                    let ink = Some(Ink {
                        glyph: hash,
                        fg: ColorId(x as u32 % 7),
                    });
                    doc.cel_mut(0, frame)
                        .unwrap()
                        .set(x, y, Cell { ink, bg: None });
                }
            }
        }
        doc
    }

    fn run<J: Job>(mut job: J, budget: u64) -> (Result<J::Output, J::Error>, u32) {
        let mut calls = 0;
        loop {
            calls += 1;
            match advance(&mut job, budget) {
                Ok(Step::Pending { .. }) => {}
                Ok(Step::Done { output, .. }) => {
                    assert_eq!(job.progress().done, job.progress().total);
                    return (Ok(output), calls);
                }
                Err(error) => return (Err(error), calls),
            }
        }
    }

    #[test]
    fn a_project_read_step_by_step_is_the_project_read_at_once() {
        let text: Arc<str> = Arc::from(write_project(&big()));
        assert!(text.len() > 4 * STEP_BYTES);
        let (doc, calls) = run(ProjectJob::new(text.clone()), 0);
        assert!(calls > 4, "{calls} steps");
        assert_eq!(doc, read_project(&text));
        assert_eq!(doc.unwrap(), big());
        let (doc, calls) = run(ProjectJob::new(text.clone()), u64::MAX);
        assert_eq!(calls, 1);
        assert_eq!(doc, read_project(&text));
    }

    #[test]
    fn a_square_drawing_read_step_by_step_is_the_same_drawing() {
        // Cut after every byte of the file in turn: the setting read at the start must survive
        // each pause, the font, the timeline and the cels that follow.
        let tall = crate::builtin_fonts()
            .iter()
            .find(|entry| entry.name == "VGA 8×16")
            .expect("the library has the VGA 8×16 font")
            .font
            .clone();
        let mut doc = Document::new(6, 3, tall).unwrap();
        doc.add_layer("Shadow");
        doc.add_frame(250);
        let hash = doc.font.by_char('#').unwrap();
        for (layer, frame) in [(0, 0), (1, 1)] {
            let ink = Some(Ink {
                glyph: hash,
                fg: ColorId(1),
            });
            let cell = Cell {
                ink,
                bg: Some(ColorId(2)),
            };
            doc.cel_mut(layer, frame).unwrap().set(2, 1, cell);
        }
        let mut session = Session::new(doc);
        assert!(session.set_cell_shape(CellShape::Square));
        let doc = session.doc().clone();
        let text = write_project(&doc);
        assert!(text.starts_with("asciitect 2\ncanvas 6 3\ncells square\n"));

        let index = LineIndex::new(&text);
        let mut lines = Lines::at(&text, &index, 0);
        let mut read = ProjectRead::default();
        let mut pauses = 0;
        let stepped = loop {
            pauses += 1;
            assert!(pauses <= text.len() + 1, "the reading never ends");
            if let Some(doc) = read.read(&mut lines, pauses).unwrap() {
                break doc;
            }
        };
        assert!(pauses > text.len() / 2, "{pauses} pauses");
        assert_eq!(stepped.cell_shape(), CellShape::Square);
        assert_eq!(stepped, read_project(&text).unwrap());
        assert_eq!(stepped, doc);
    }

    /// A drawing with a reference picture of `width` by `height` noisy pixels, hidden, at the
    /// edge of what a placement allows.
    fn referenced(width: u32, height: u32) -> Document {
        let picture = picture_from_rgba(width, height, noisy_rgba(width, height, 11)).unwrap();
        let reference = Reference {
            picture,
            placement: Placement {
                x: -1_048_576,
                y: 7,
                width: 65_536,
                opacity: 35,
                visible: false,
            },
        };
        let mut doc = Document::new(6, 3, crate::default_font()).unwrap();
        let hash = doc.font.by_char('#').unwrap();
        let ink = Some(Ink {
            glyph: hash,
            fg: ColorId(1),
        });
        doc.cel_mut(0, 0).unwrap().set(2, 1, Cell { ink, bg: None });
        doc.with_reference(Some(reference)).unwrap()
    }

    #[test]
    fn a_drawing_with_a_reference_read_step_by_step_is_the_same_drawing() {
        // Cut after every byte of the file in turn: the placement, the base64 lines and the
        // rows of the picture must each survive every pause.
        let doc = referenced(40, 30);
        let text = write_project(&doc);
        assert!(text.contains("\nreference -1048576 7 65536 35 hidden\npng "));

        let index = LineIndex::new(&text);
        let mut lines = Lines::at(&text, &index, 0);
        let mut read = ProjectRead::default();
        let mut pauses = 0;
        let stepped = loop {
            pauses += 1;
            assert!(pauses <= text.len() + 1, "the reading never ends");
            if let Some(doc) = read.read(&mut lines, pauses).unwrap() {
                break doc;
            }
        };
        assert!(pauses > text.len() / 2, "{pauses} pauses");
        assert_eq!(stepped, read_project(&text).unwrap());
        assert_eq!(stepped, doc);
    }

    #[test]
    fn a_large_reference_is_read_in_steps_that_each_fit_a_budget() {
        // Noise does not compress: the PNG is about 4 MiB, the text about 5.6 MB, and 1024
        // rows of 4 KiB to decode.
        let doc = referenced(1024, 1024);
        let text: Arc<str> = Arc::from(write_project(&doc));
        let png_bytes = doc.reference().unwrap().picture.png().len();
        let text_steps = text.len().div_ceil(STEP_BYTES);
        let decode_steps = 1024usize.div_ceil(PNG_ROWS_PER_STEP as usize);
        assert!(text_steps > 8, "{text_steps} steps of text");
        assert!(png_bytes > 3 << 20, "{png_bytes} bytes of PNG");

        // A step reads a slice of text up to its end of line, or decodes rows, never both: the
        // most it costs is a step of text and the longest line of the file.
        let longest_line = text.lines().map(str::len).max().unwrap() as u64;
        let most = (STEP_BYTES as u64 + longest_line) * UNITS_PER_BYTE;
        let mut job = ProjectJob::new(text.clone());
        let mut steps = 0;
        let read = loop {
            steps += 1;
            match advance(&mut job, 0).unwrap() {
                Step::Pending { cost } => assert!(cost <= most, "step {steps} cost {cost}"),
                Step::Done { cost, output } => {
                    assert!(cost <= most, "last step cost {cost}");
                    break output;
                }
            }
        };
        // The text takes about `text_steps`; the 1024 rows take `decode_steps` more, and the
        // picture one step of its own.
        let expected = text_steps + decode_steps + 1;
        assert!(
            (expected..=expected + 2).contains(&steps),
            "{steps} steps, expected about {expected}"
        );
        assert_eq!(job.progress().done, job.progress().total);
        assert_eq!(read, doc);
    }

    #[test]
    fn a_step_that_decodes_rows_costs_what_it_decodes() {
        // After the text, each step is rows of pixels and costs what they weigh, so that a call
        // with a budget runs several of them and stops once the budget is spent.
        let doc = referenced(256, 256);
        let text: Arc<str> = Arc::from(write_project(&doc));
        let mut job = ProjectJob::new(text.clone());
        let mut costs = Vec::new();
        loop {
            match job.step().unwrap() {
                Step::Pending { cost } => costs.push(cost),
                Step::Done { cost, .. } => {
                    costs.push(cost);
                    break;
                }
            }
        }
        let rows_cost = decoding_units(u64::from(PNG_ROWS_PER_STEP) * 256 * 4);
        let decode_steps = 256usize.div_ceil(PNG_ROWS_PER_STEP as usize);
        let (last, decoding) = costs.split_last().unwrap();
        let decoding = &decoding[decoding.len() - decode_steps..];
        assert!(
            decoding
                .iter()
                .all(|&cost| cost > rows_cost && cost <= rows_cost + 1),
            "{decoding:?}"
        );
        // The step that gives the picture moves its pixels, and decodes nothing.
        let moved = copying_units(256 * 256 * 4);
        assert!((moved..=moved + 1).contains(last), "{last} for {moved}");

        let mut job = ProjectJob::new(text);
        let mut calls = 0;
        while let Step::Pending { .. } =
            advance(&mut job, STEP_BYTES as u64 * UNITS_PER_BYTE).unwrap()
        {
            calls += 1;
        }
        assert!(
            calls + 1 < costs.len(),
            "{calls} calls for {} steps",
            costs.len()
        );
    }

    #[test]
    fn a_broken_reference_fails_at_the_same_line_whatever_the_pace() {
        let text = write_project(&referenced(40, 30));
        let png_line = text
            .lines()
            .position(|line| line.starts_with("png "))
            .unwrap();
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        let base64_line = png_line + 1;
        // A character that is not base64, in the middle of the picture, then a picture cut
        // short, then a picture that is no RGBA PNG.
        let mut bad_character = lines.clone();
        bad_character[base64_line].replace_range(500..501, "!");
        let cut = &lines[base64_line][..300];
        let mut cut_short = lines.clone();
        cut_short[base64_line] = cut.to_owned();
        let gray = {
            let mut bytes = Vec::new();
            let mut encoder = png::Encoder::new(&mut bytes, 2, 2);
            encoder.set_color(png::ColorType::Grayscale);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().unwrap();
            writer.write_image_data(&[0, 1, 2, 3]).unwrap();
            writer.finish().unwrap();
            bytes
        };
        lines.truncate(png_line);
        lines.push(format!("png {}", gray.len()));
        lines.push(format!("  {}", crate::base64::encode(&gray)));
        for broken in [bad_character, cut_short, lines] {
            let broken = format!("{}\n", broken.join("\n"));
            let expected = read_project(&broken).unwrap_err();
            let (error, calls) = run(ProjectJob::new(Arc::from(broken.as_str())), 0);
            assert_eq!(error.unwrap_err(), expected);
            assert!(calls >= 1);
        }
    }

    #[test]
    fn a_project_job_can_move_to_another_thread() {
        fn is_send<T: Send>() {}
        is_send::<ProjectJob>();
    }

    #[test]
    fn a_broken_project_fails_at_the_same_line_whatever_the_pace() {
        let text = write_project(&big());
        let late = text.len() * 3 / 4;
        let cut = text[late..].find('\n').unwrap() + late + 1;
        let broken = format!("{}cel 9 9\n{}", &text[..cut], &text[cut..]);
        let expected = read_project(&broken).unwrap_err();
        let (error, _) = run(ProjectJob::new(Arc::from(broken.as_str())), 0);
        assert_eq!(error.unwrap_err(), expected);
        let mut job = ProjectJob::new(Arc::from(""));
        assert!(job.step().is_err());
        assert!(job.step().is_err(), "a failed job refuses more steps");
    }

    #[test]
    fn a_font_read_step_by_step_is_the_font_read_at_once() {
        let mut font = Font::new(16, 16).unwrap();
        for n in 0..6000u32 {
            let bits = (0..256).map(|bit| (bit * 7 + n) % 5 == 0).collect();
            font.push(char::from_u32(0x4E00 + n), bits).unwrap();
        }
        let text: Arc<str> = Arc::from(write_font_file(&font));
        let (read, calls) = run(FontFileJob::new(text.clone()), 0);
        assert!(calls > 2, "{calls} steps");
        assert_eq!(read.unwrap(), font);
        let broken: Arc<str> = Arc::from(format!("{text}junk\n"));
        let (error, _) = run(FontFileJob::new(broken.clone()), 0);
        assert_eq!(error.unwrap_err(), read_font_file(&broken).unwrap_err());
    }
}
