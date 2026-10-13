//! ROLE: Own a GIF export snapshot and prepare it while the interface stays alive.
//! INVARIANTS: Only current settings can publish bytes; closing or changing them drops the work.

use std::sync::Arc;

use asciitect_core::Document;
use asciitect_io::{GifExport, GifJob, GifOptions, GifPlayback, Job, Progress, Step};
use eframe::egui::{Context, Ui};

use super::gif_preview::GifPreview;
use crate::work::{Pilot, Poll, Runner};

pub struct GifExportDialog {
    pub looping: bool,
    doc: Arc<Document>,
    wanted: Option<GifOptions>,
    attempted: Option<GifOptions>,
    ready: Option<Prepared>,
    error: Option<String>,
    /// The preparation of `wanted`: dropped as soon as the settings or the dialog change.
    work: Option<Runner<Prepare>>,
    /// The wanted settings replaced earlier ones in this frame: they have not yet held for a
    /// whole frame.
    just_changed: bool,
    pilot: Pilot,
    /// Whether this build can write the file. Only the browser build cannot; tests set it.
    saves_files: bool,
    /// How many preparations were started, for the tests.
    #[cfg(test)]
    started: usize,
}

struct Prepared {
    bytes: Arc<[u8]>,
    preview: GifPreview,
    timing_adjusted: bool,
}

/// The export, then the first image of its preview: one step more than the export.
struct Prepare {
    stage: Stage,
    progress: Progress,
}

enum Stage {
    Encode(GifJob),
    Open(GifExport),
    Finished,
}

impl Prepare {
    fn new(job: GifJob) -> Self {
        let total = job.progress().total + 1;
        Self {
            stage: Stage::Encode(job),
            progress: Progress { done: 0, total },
        }
    }

    fn step_stage(&mut self) -> Result<Step<Prepared>, String> {
        match std::mem::replace(&mut self.stage, Stage::Finished) {
            Stage::Encode(mut job) => match job.step().map_err(|error| error.to_string())? {
                Step::Pending { cost } => {
                    self.stage = Stage::Encode(job);
                    Ok(Step::Pending { cost })
                }
                Step::Done { cost, output } => {
                    self.stage = Stage::Open(output);
                    Ok(Step::Pending { cost })
                }
            },
            Stage::Open(encoded) => {
                let bytes: Arc<[u8]> = Arc::from(encoded.bytes);
                let mut playback =
                    GifPlayback::new(bytes.clone()).map_err(|error| error.to_string())?;
                playback.advance().map_err(|error| error.to_string())?;
                // Decoding the first image costs about half a unit per pixel.
                let image = playback.image();
                let cost = u64::from(image.width) * u64::from(image.height) / 2;
                Ok(Step::Done {
                    cost,
                    output: Prepared {
                        bytes,
                        preview: GifPreview::new(playback),
                        timing_adjusted: encoded.timing_adjusted,
                    },
                })
            }
            Stage::Finished => Err("GIF preparation already finished".into()),
        }
    }
}

impl Job for Prepare {
    type Output = Prepared;
    type Error = String;

    fn step(&mut self) -> Result<Step<Prepared>, String> {
        let step = self.step_stage()?;
        self.progress.done += 1;
        Ok(step)
    }

    fn progress(&self) -> Progress {
        self.progress
    }
}

impl GifExportDialog {
    pub(super) fn new(doc: &Document) -> Self {
        Self {
            looping: true,
            doc: Arc::new(doc.clone()),
            wanted: None,
            attempted: None,
            ready: None,
            error: None,
            work: None,
            just_changed: false,
            pilot: Pilot::default(),
            saves_files: cfg!(not(target_arch = "wasm32")),
            #[cfg(test)]
            started: 0,
        }
    }

    /// How the next preparations advance. The bytes never depend on it.
    pub fn set_pilot(&mut self, pilot: Pilot) {
        self.pilot = pilot;
    }

    /// Makes this dialog behave as a build that cannot (or can) write files.
    #[cfg(test)]
    pub(super) fn set_saves_files(&mut self, saves_files: bool) {
        self.saves_files = saves_files;
    }

    pub fn prepared_bytes(&self) -> Option<&[u8]> {
        self.ready.as_ref().map(|ready| ready.bytes.as_ref())
    }

    pub(super) fn bytes(&self) -> Option<Arc<[u8]>> {
        self.ready.as_ref().map(|ready| ready.bytes.clone())
    }

    /// The Export button is enabled once the preview is ready, in a build that writes files:
    /// the browser build cannot yet (saving there comes with the plan for file access).
    pub(super) fn can_save(&self) -> bool {
        self.ready.is_some() && self.saves_files
    }

    pub(super) fn show(&mut self, ui: &mut Ui, scale: u32) {
        ui.checkbox(&mut self.looping, "Loop");
        self.request(GifOptions {
            scale,
            looping: self.looping,
        });
        self.poll(ui.ctx());
        if let Some(ready) = &mut self.ready {
            if let Err(error) = ready.preview.show(ui) {
                self.error = Some(error);
                self.ready = None;
            } else {
                ui.label(format!("{} bytes", ready.bytes.len()));
                ui.weak("Exact pixels · lossless optimization");
                if ready.timing_adjusted {
                    ui.label("Timing adjusted to GIF's 10 ms steps (minimum 10 ms).");
                }
            }
        }
        if let Some(error) = &self.error {
            ui.label(error);
        } else if let Some(work) = &self.work {
            let Progress { done, total } = work.progress();
            ui.label(format!("Preparing GIF… {done} / {total}"));
        }
        if !self.saves_files {
            ui.label("File export is available in the desktop app.");
        }
    }

    fn request(&mut self, options: GifOptions) {
        if self.wanted == Some(options) {
            return;
        }
        // Settings replacing others may be a value being dragged. The first ones, when the dialog
        // appears or comes back to this page, are not: they start at once.
        self.just_changed = self.wanted.is_some();
        self.wanted = Some(options);
        self.attempted = None;
        self.ready = None;
        self.error = None;
        self.work = None;
    }

    pub(super) fn deactivate(&mut self) {
        self.wanted = None;
        self.just_changed = false;
        self.ready = None;
        self.attempted = None;
        self.work = None;
    }

    /// Makes the work of the wanted settings once they have been the same for a whole frame,
    /// and takes no step in that frame; then looks at how it is doing. A value being dragged
    /// changes in every frame, so it starts nothing until it stops: one preparation then, instead
    /// of one per value passed. At most the preparation that ran before the drag began can still
    /// be finishing its last step (a worker looks at its flag between steps) when the new one
    /// starts; this is not a strict one-at-a-time.
    fn poll(&mut self, ctx: &Context) {
        let Some(options) = self.wanted else {
            return;
        };
        if self.attempted != Some(options) {
            if std::mem::take(&mut self.just_changed) {
                ctx.request_repaint();
                return;
            }
            self.attempted = Some(options);
            match GifJob::new(self.doc.clone(), options) {
                Ok(job) => match Runner::start(Prepare::new(job), self.pilot) {
                    Ok(work) => {
                        self.work = Some(work);
                        #[cfg(test)]
                        {
                            self.started += 1;
                        }
                        ctx.request_repaint();
                    }
                    Err(error) => self.error = Some(format!("Could not start GIF export: {error}")),
                },
                Err(error) => self.error = Some(error.to_string()),
            }
            return;
        }
        let Some(work) = &mut self.work else {
            return;
        };
        match work.poll(ctx) {
            Poll::Running => {}
            Poll::Done(ready) => {
                self.ready = Some(ready);
                self.work = None;
            }
            Poll::Failed(error) => {
                self.error = Some(error);
                self.work = None;
            }
            Poll::Lost => {
                self.error = Some("GIF preparation could not finish.".into());
                self.work = None;
            }
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::work::FRAME_BUDGET;

    fn animation() -> Document {
        let mut doc = Document::new(3, 1, asciitect_core::Font::new(1, 1).unwrap()).unwrap();
        doc.add_frame(125);
        for (frame, x, color) in [(0, 0, 1), (1, 2, 2)] {
            doc.cel_mut(0, frame).unwrap().set(
                x,
                0,
                asciitect_core::Cell {
                    ink: None,
                    bg: Some(asciitect_core::ColorId(color)),
                },
            );
        }
        doc
    }

    /// A dialog that runs its work in the frames, `budget` units at a time.
    fn in_frames(doc: &Document, budget: u64) -> GifExportDialog {
        let mut dialog = GifExportDialog::new(doc);
        dialog.set_pilot(Pilot::InFrame { budget });
        dialog
    }

    /// Frames until the dialog holds bytes; the budget is the only pace.
    fn frames_until_ready(dialog: &mut GifExportDialog, limit: usize) -> usize {
        let ctx = Context::default();
        for frame in 1..=limit {
            dialog.poll(&ctx);
            if dialog.prepared_bytes().is_some() {
                return frame;
            }
        }
        panic!("GIF preparation did not finish in {limit} frames");
    }

    fn settings(scale: u32, looping: bool) -> GifOptions {
        GifOptions { scale, looping }
    }

    #[test]
    fn changing_settings_and_returning_to_the_original_cannot_publish_stale_work() {
        let doc = Document::new(2, 1, asciitect_core::Font::new(1, 1).unwrap()).unwrap();
        let mut dialog = GifExportDialog::new(&doc);
        let original = GifOptions {
            scale: 1,
            looping: true,
        };
        let context = Context::default();
        dialog.request(original);
        dialog.poll(&context);
        dialog.request(GifOptions {
            scale: 2,
            looping: false,
        });
        assert!(dialog.prepared_bytes().is_none());
        dialog.request(original);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while dialog.prepared_bytes().is_none() && std::time::Instant::now() < deadline {
            dialog.poll(&context);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let bytes = dialog
            .bytes()
            .expect("latest settings must finish even after returning to the original");
        let mut playback = GifPlayback::new(bytes).unwrap();
        playback.advance().unwrap();
        assert_eq!(playback.image().width, 2);
        assert!(playback.looping());
        dialog.request(GifOptions {
            scale: 3,
            looping: false,
        });
        assert!(dialog.prepared_bytes().is_none());
    }

    #[test]
    fn in_frames_changing_settings_and_returning_to_the_original_cannot_publish_stale_work() {
        let doc = Document::new(2, 1, asciitect_core::Font::new(1, 1).unwrap()).unwrap();
        let mut dialog = in_frames(&doc, 1);
        let original = settings(1, true);
        let ctx = Context::default();
        dialog.request(original);
        dialog.poll(&ctx);
        dialog.poll(&ctx);
        dialog.poll(&ctx);
        assert!(dialog.work.is_some());
        dialog.request(settings(2, false));
        assert!(dialog.prepared_bytes().is_none());
        assert!(dialog.work.is_none(), "the old work is dropped at once");
        dialog.request(original);
        frames_until_ready(&mut dialog, 50);
        let bytes = dialog
            .bytes()
            .expect("latest settings must finish even after returning to the original");
        let mut playback = GifPlayback::new(bytes).unwrap();
        playback.advance().unwrap();
        assert_eq!(playback.image().width, 2);
        assert!(playback.looping());
        dialog.request(settings(3, false));
        assert!(dialog.prepared_bytes().is_none());
    }

    #[test]
    fn the_budget_sets_the_number_of_frames_never_the_bytes() {
        let doc = animation();
        let mut results = Vec::new();
        for budget in [1, FRAME_BUDGET, u64::MAX] {
            let mut dialog = in_frames(&doc, budget);
            dialog.request(settings(4, true));
            let frames = frames_until_ready(&mut dialog, 100);
            results.push((frames, dialog.prepared_bytes().unwrap().to_vec()));
        }
        assert_eq!(results[0].1, results[1].1);
        assert_eq!(results[1].1, results[2].1);
        // One frame to make the work, then one step per frame (2 scans, 2 encodings, the last
        // write, the preview) at a budget of 1; all of it in the next frame at a budget that
        // covers it.
        assert_eq!(results[0].0, 1 + 6);
        assert_eq!(results[1].0, 2);
        assert_eq!(results[2].0, 2);
        let direct = asciitect_io::export_gif(&doc, settings(4, true)).unwrap();
        assert_eq!(results[0].1, direct.bytes);
    }

    #[test]
    fn a_new_setting_restarts_from_that_setting_and_a_dragged_value_starts_nothing() {
        let doc = animation();
        let mut dialog = in_frames(&doc, 1);
        let ctx = Context::default();
        for scale in 1..=5 {
            dialog.request(settings(scale, true));
            dialog.poll(&ctx);
        }
        // Five values in five frames: no frame made any work, let alone took a step.
        assert!(dialog.prepared_bytes().is_none() && dialog.work.is_none());
        // The value stops: the next frame makes the work, and takes no step.
        dialog.poll(&ctx);
        assert_eq!(
            dialog.work.as_ref().map(|work| work.progress().done),
            Some(0)
        );
        frames_until_ready(&mut dialog, 50);
        let mut playback = GifPlayback::new(dialog.bytes().unwrap()).unwrap();
        playback.advance().unwrap();
        assert_eq!(playback.image().width, 15, "3 cells at scale 5");
        // A change in the middle of the work leaves nothing of the old one.
        dialog.request(settings(2, true));
        dialog.poll(&ctx);
        dialog.poll(&ctx);
        dialog.poll(&ctx);
        assert!(dialog.work.is_some());
        dialog.request(settings(3, true));
        assert!(dialog.work.is_none() && dialog.prepared_bytes().is_none());
        frames_until_ready(&mut dialog, 50);
        let mut playback = GifPlayback::new(dialog.bytes().unwrap()).unwrap();
        playback.advance().unwrap();
        assert_eq!(playback.image().width, 9);
    }

    #[test]
    fn closing_in_the_middle_leaves_nothing_running_or_holding_the_drawing() {
        let doc = animation();
        let mut dialog = in_frames(&doc, 1);
        let ctx = Context::default();
        let holder = Arc::downgrade(&dialog.doc);
        dialog.request(settings(1, true));
        for _ in 0..3 {
            dialog.poll(&ctx);
        }
        assert!(dialog.work.is_some());
        dialog.deactivate();
        assert!(dialog.work.is_none() && dialog.prepared_bytes().is_none());
        assert_eq!(Arc::strong_count(&dialog.doc), 1);
        dialog.poll(&ctx);
        assert!(dialog.work.is_none(), "a deactivated dialog starts nothing");
        dialog.request(settings(1, true));
        dialog.poll(&ctx);
        dialog.poll(&ctx);
        assert!(dialog.work.is_some());
        drop(dialog);
        assert!(
            holder.upgrade().is_none(),
            "no thread keeps the drawing alive"
        );
    }

    #[test]
    fn closing_while_a_worker_runs_publishes_nothing_and_the_worker_lets_go_of_the_drawing() {
        let doc = animation();
        let mut dialog = GifExportDialog::new(&doc);
        let ctx = Context::default();
        let holder = Arc::downgrade(&dialog.doc);
        dialog.request(settings(1, true));
        dialog.poll(&ctx);
        dialog.poll(&ctx);
        assert!(dialog.work.is_some() || dialog.prepared_bytes().is_some());
        dialog.deactivate();
        assert!(dialog.work.is_none() && dialog.prepared_bytes().is_none());
        dialog.poll(&ctx);
        assert!(dialog.prepared_bytes().is_none() && dialog.work.is_none());
        drop(dialog);
        let start = std::time::Instant::now();
        while holder.upgrade().is_some() {
            assert!(
                start.elapsed() < std::time::Duration::from_secs(20),
                "the worker kept the drawing"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    /// The drag of a value: `scales` one per frame, the dialog asked each frame as `show` does.
    fn drag(dialog: &mut GifExportDialog, ctx: &Context, scales: impl IntoIterator<Item = u32>) {
        for scale in scales {
            dialog.request(settings(scale, true));
            dialog.poll(ctx);
        }
    }

    #[test]
    fn a_value_dragged_for_a_worker_starts_nothing_until_it_stops() {
        let doc = animation();
        let mut dialog = GifExportDialog::new(&doc);
        assert_eq!(
            dialog.pilot,
            Pilot::Background,
            "this test is about workers"
        );
        let ctx = Context::default();
        // The first settings start a worker at once: nothing was being dragged.
        drag(&mut dialog, &ctx, [1, 1]);
        assert_eq!(dialog.started, 1);
        // Then a drag: the value changes in each of five frames.
        drag(&mut dialog, &ctx, 2..=6);
        assert_eq!(dialog.started, 1, "no worker for a value that moved");
        assert!(dialog.work.is_none() && dialog.prepared_bytes().is_none());
        // The value stops: the next frame starts exactly one worker, for the last value.
        drag(&mut dialog, &ctx, [6]);
        assert_eq!(dialog.started, 2);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while dialog.prepared_bytes().is_none() {
            assert!(
                std::time::Instant::now() < deadline,
                "the worker did not finish"
            );
            dialog.poll(&ctx);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert_eq!(dialog.started, 2);
        let mut playback = GifPlayback::new(dialog.bytes().unwrap()).unwrap();
        playback.advance().unwrap();
        assert_eq!(
            playback.image().width,
            18,
            "3 cells at the value it stopped on"
        );
    }

    #[test]
    fn a_value_dragged_in_frames_starts_nothing_until_it_stops() {
        let doc = animation();
        let mut dialog = in_frames(&doc, 1);
        let ctx = Context::default();
        drag(&mut dialog, &ctx, [1, 1]);
        assert_eq!(dialog.started, 1);
        assert_eq!(Arc::strong_count(&dialog.doc), 2, "a job holds the drawing");
        drag(&mut dialog, &ctx, 2..=6);
        assert_eq!(dialog.started, 1, "no job for a value that moved");
        assert!(dialog.work.is_none() && dialog.prepared_bytes().is_none());
        assert_eq!(
            Arc::strong_count(&dialog.doc),
            1,
            "nothing holds the drawing"
        );
        drag(&mut dialog, &ctx, [6]);
        assert_eq!(dialog.started, 2);
        assert_eq!(
            dialog.work.as_ref().map(|work| work.progress().done),
            Some(0)
        );
        frames_until_ready(&mut dialog, 50);
        assert_eq!(dialog.started, 2);
        let mut playback = GifPlayback::new(dialog.bytes().unwrap()).unwrap();
        playback.advance().unwrap();
        assert_eq!(
            playback.image().width,
            18,
            "3 cells at the value it stopped on"
        );
    }

    #[test]
    fn a_size_the_format_cannot_hold_is_reported_without_starting_anything() {
        let doc = Document::new(1024, 1, asciitect_core::Font::new(64, 1).unwrap()).unwrap();
        let mut dialog = GifExportDialog::new(&doc);
        dialog.request(settings(1, true));
        dialog.poll(&Context::default());
        assert!(dialog.work.is_none());
        assert!(dialog.error.as_deref().is_some_and(|e| e.contains("large")));
    }
}
