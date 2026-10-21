//! ROLE: The Reference image button of the top bar and the panel it opens: an image imported from
//! a file or pasted, its opacity, whether it shows, and taking it away; and the job that reads an
//! image into the reference.
//! INVARIANTS: Every control of the panel is always in its place, greyed without a reference, so
//! that nothing moves when one arrives or goes; a whole drag of the opacity is one undo step, and
//! lasts only while the session keeps it: an undo or H ends it, and the rest of the drag changes
//! nothing; an image is read by a job, never on the interface thread directly.

use std::sync::Arc;

use asciitect_core::{Placement, Session};
use asciitect_io::{ImageError, Imported, Job, Progress, Step};
use eframe::egui::{
    self, Button, Checkbox, Id, LayerId, Popup, PopupCloseBehavior, Rect, Response, Slider, Ui,
};

use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::shortcuts::{Action, Keyboard};

/// Name of the button of the top bar.
pub const BUTTON: &str = "Reference image";
/// Tooltip of the button of the top bar: its panel also converts.
pub const BUTTON_TIP: &str = "Reference and conversion";
/// The heading of the panel's conversions.
pub const CONVERT: &str = "Convert";
/// The panel's way to the conversion workshop, on the reference.
pub const CONVERT_REFERENCE: &str = "Convert reference…";
/// The panel's way to an image file.
pub const IMPORT: &str = "Import image…";
/// The panel's way to the clipboard's image.
pub const PASTE: &str = "Paste image";
/// The name beside the opacity slider.
pub const OPACITY: &str = "Opacity";
/// The box that shows or hides the reference.
pub const VISIBLE: &str = "Visible";
/// The button that takes the reference away.
pub const REMOVE: &str = "Remove reference";
/// What a paste on the desktop says when the clipboard has no image to give.
pub const NO_CLIPBOARD_IMAGE: &str = "The clipboard holds no image.";
/// What a page says while it waits for the person to paste an image.
pub const PRESS_TO_PASTE: &str = "Press Ctrl+V to paste the image.";
/// The heading of the dialog shown while an image is read.
pub const IMPORTING: &str = "Importing image…";

/// What the window says when an image cannot be read: `name`, the file's, then why, as for a
/// project; a pasted image has no name, and then only why.
pub fn import_failure(name: Option<&str>, error: &ImageError) -> String {
    match name {
        Some(name) => format!("{name}: {error}"),
        None => error.to_string(),
    }
}

/// What the window says once an image too large for a drawing file became a picture of `width`
/// by `height` pixels.
pub fn reduction_notice(width: u32, height: u32) -> String {
    format!("The image was reduced to {width} × {height} to fit in the drawing file.")
}

/// The opacity the greyed slider shows without a reference: the one an imported image starts at.
const NO_REFERENCE_OPACITY: u8 = 50;

/// What the panel asks the window for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceRequest {
    /// An image file, chosen by the person.
    Import,
    /// The image of the clipboard.
    Paste,
    /// The conversion workshop, on the reference.
    ConvertReference,
}

/// Where a drag of the opacity slider stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Slide {
    #[default]
    Idle,
    /// A button is held on the slider, and the session keeps the drag as one undo step.
    Held,
    /// The session ended the drag (an undo, H, another command): the rest of it changes nothing.
    Dropped,
}

/// What the panel keeps between frames: whether it is open, where its button is, and the opacity
/// drag in progress.
#[derive(Default)]
pub struct ReferencePanel {
    pub open: bool,
    /// The button's rectangle and layer in this frame: the panel opens under it.
    anchor: Option<(Rect, LayerId)>,
    slide: Slide,
}

impl ReferencePanel {
    /// The button of the top bar; a click opens or closes the panel under it.
    pub fn button(&mut self, ui: &mut Ui) {
        let response = icons::button(ui, Icon::Reference, BUTTON, BUTTON_TIP, self.open, true);
        if response.clicked() {
            self.open = !self.open;
        }
        self.anchor = Some((response.rect, response.layer_id));
    }

    /// The popup under the button; its opacity drag is one reference gesture. Returns what it asks
    /// the window for, which closes it. A drag that the popup no longer shows ends.
    pub fn show(&mut self, ctx: &egui::Context, editor: &mut Editor) -> Option<ReferenceRequest> {
        let mut request = None;
        let mut shown = false;
        if let Some((rect, layer)) = self.anchor.take() {
            let slide = &mut self.slide;
            Popup::new(Id::new("reference_panel"), ctx.clone(), rect, layer)
                .open_bool(&mut self.open)
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .show(|ui| {
                    shown = true;
                    request = controls(ui, editor, slide);
                });
        }
        if !shown {
            release(&mut editor.session, &mut self.slide);
        }
        if request.is_some() {
            self.open = false;
        }
        request
    }
}

/// The panel's controls, top to bottom. Returns what the person asked the window for.
fn controls(ui: &mut Ui, editor: &mut Editor, slide: &mut Slide) -> Option<ReferenceRequest> {
    let mut request = None;
    ui.horizontal(|ui| {
        if ui.button(IMPORT).clicked() {
            request = Some(ReferenceRequest::Import);
        }
        if ui.button(PASTE).clicked() {
            request = Some(ReferenceRequest::Paste);
        }
    });
    ui.separator();
    let placement = editor
        .session
        .reference()
        .map(|reference| reference.placement);
    let enabled = placement.is_some();
    let mut opacity = placement.map_or(NO_REFERENCE_OPACITY, |placement| placement.opacity);
    let slider = ui
        .horizontal(|ui| {
            // WHY: the name goes before the slider, not after its value as `Slider::text` puts
            // it, where it would move each time the value gains or loses a digit.
            let label = ui.label(OPACITY);
            let slider = Slider::new(&mut opacity, 0..=100)
                .suffix(" %")
                .update_while_editing(false);
            ui.add_enabled(enabled, slider).labelled_by(label.id)
        })
        .inner;
    follow_opacity(&mut editor.session, &slider, placement, opacity, slide);
    let mut visible = placement.is_none_or(|placement| placement.visible);
    // The box does what H does, and says so as the tool buttons do.
    let tip = Keyboard::of(ui.ctx()).tip(Action::ToggleReference);
    if ui
        .add_enabled(enabled, Checkbox::new(&mut visible, VISIBLE))
        .on_hover_text(tip)
        .changed()
    {
        editor.session.toggle_reference();
    }
    if ui.add_enabled(enabled, Button::new(REMOVE)).clicked() {
        editor.session.remove_reference();
    }
    ui.separator();
    ui.strong(CONVERT);
    if ui
        .add_enabled(enabled, Button::new(CONVERT_REFERENCE))
        .clicked()
    {
        request = Some(ReferenceRequest::ConvertReference);
    }
    request
}

/// Gives the reference the `opacity` the slider shows. A button held on the slider makes one
/// undo step of everything it does until it is let go; a value typed in, or a key, is a step of
/// its own.
fn follow_opacity(
    session: &mut Session,
    slider: &Response,
    placement: Option<Placement>,
    opacity: u8,
    slide: &mut Slide,
) {
    let held = slider.is_pointer_button_down_on();
    if held && *slide == Slide::Idle {
        session.begin_reference_gesture();
        *slide = Slide::Held;
    }
    if *slide == Slide::Held && !session.reference_gesture() {
        *slide = Slide::Dropped;
    }
    if slider.changed()
        && *slide != Slide::Dropped
        && let Some(placement) = placement
    {
        session.place_reference(Placement {
            opacity,
            ..placement
        });
    }
    if !held {
        release(session, slide);
    }
}

/// Ends the opacity drag in progress, what it did staying one undo step.
fn release(session: &mut Session, slide: &mut Slide) {
    if *slide == Slide::Held {
        session.end_reference_gesture();
    }
    *slide = Slide::Idle;
}

/// What an import reads.
enum Source {
    /// The bytes of an image file.
    File(Arc<[u8]>),
    /// The pixels the clipboard held, straight RGBA.
    Pixels {
        width: u32,
        height: u32,
        rgba: Vec<u8>,
    },
}

/// Reads an image into a picture that fits a drawing file, in one step: `import_picture` of a
/// file's bytes, or `import_rgba` of the clipboard's pixels. Either can take about a second for a
/// large photograph, so the window runs it through `work::Runner`.
pub struct ImportPictureJob {
    /// What is left to read; `None` once the step has run.
    source: Option<Source>,
    progress: Progress,
}

impl ImportPictureJob {
    /// The job that reads the image file whose content is `bytes`.
    pub fn file(bytes: Arc<[u8]>) -> Self {
        Self::of(Source::File(bytes))
    }

    /// The job that makes a picture of `width` by `height` straight RGBA pixels.
    pub fn pixels(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        Self::of(Source::Pixels {
            width,
            height,
            rgba,
        })
    }

    fn of(source: Source) -> Self {
        Self {
            source: Some(source),
            progress: Progress { done: 0, total: 1 },
        }
    }
}

impl Job for ImportPictureJob {
    type Output = Imported;
    type Error = ImageError;

    fn step(&mut self) -> Result<Step<Imported>, ImageError> {
        let imported = match self.source.take() {
            Some(Source::File(bytes)) => asciitect_io::import_picture(&bytes)?,
            Some(Source::Pixels {
                width,
                height,
                rgba,
            }) => asciitect_io::import_rgba(width, height, rgba)?,
            None => {
                return Err(ImageError::Unreadable("it was read already".to_owned()));
            }
        };
        self.progress.done = 1;
        Ok(Step::Done {
            cost: 1,
            output: imported,
        })
    }

    fn progress(&self) -> Progress {
        self.progress
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: [u8; 4] = [255, 0, 0, 255];

    #[test]
    fn the_job_reads_a_file_or_pixels_in_one_step_then_refuses_more() {
        let png = asciitect_io::picture_from_rgba(3, 2, RED.repeat(6))
            .unwrap()
            .png()
            .clone();
        for mut job in [
            ImportPictureJob::file(png),
            ImportPictureJob::pixels(3, 2, RED.repeat(6)),
        ] {
            assert_eq!(job.progress(), Progress { done: 0, total: 1 });
            let Ok(Step::Done { output, .. }) = job.step() else {
                panic!("one step reads it");
            };
            assert_eq!((output.picture.width(), output.picture.height()), (3, 2));
            assert_eq!(output.reduced_from, None);
            assert_eq!(job.progress(), Progress { done: 1, total: 1 });
            assert!(job.step().is_err(), "a finished job refuses more steps");
            assert_eq!(job.progress(), Progress { done: 1, total: 1 });
        }
    }

    #[test]
    fn a_failed_read_says_why_and_counts_no_step() {
        let mut job = ImportPictureJob::file(Arc::from(&b"hello"[..]));
        assert_eq!(job.step().err(), Some(ImageError::NotAnImage));
        assert_eq!(job.progress(), Progress { done: 0, total: 1 });
        assert_eq!(
            ImageError::NotAnImage.to_string(),
            "This file is not a PNG, JPEG or GIF image."
        );
    }

    #[test]
    fn a_failed_import_names_the_file_it_read_and_nothing_for_a_paste() {
        let error = ImageError::NotAnImage;
        assert_eq!(
            import_failure(Some("notes.txt"), &error),
            "notes.txt: This file is not a PNG, JPEG or GIF image."
        );
        assert_eq!(
            import_failure(None, &error),
            "This file is not a PNG, JPEG or GIF image."
        );
    }

    #[test]
    fn the_reduction_notice_names_the_size_kept() {
        assert_eq!(
            reduction_notice(8192, 9),
            "The image was reduced to 8192 × 9 to fit in the drawing file."
        );
    }
}
