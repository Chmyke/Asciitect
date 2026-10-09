//! ROLE: Own a GIF export snapshot and serialize background preparation requests.
//! INVARIANTS: Only current settings can publish bytes; closing cancels pending work.

use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver},
};

use asciitect_core::Document;
use asciitect_io::{GifOptions, gif_dimensions};
#[cfg(not(target_arch = "wasm32"))]
use asciitect_io::{GifPlayback, export_gif_cancellable};
use eframe::egui::{Context, Ui};

use super::gif_preview::GifPreview;

pub struct GifExportDialog {
    pub enabled: bool,
    pub looping: bool,
    doc: Arc<Document>,
    wanted: Option<GifOptions>,
    attempted: Option<GifOptions>,
    ready: Option<Prepared>,
    error: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    worker: Option<Worker>,
}

struct Prepared {
    bytes: Arc<[u8]>,
    preview: GifPreview,
    timing_adjusted: bool,
}

#[cfg(not(target_arch = "wasm32"))]
struct Worker {
    options: GifOptions,
    cancel: Arc<AtomicBool>,
    receiver: Receiver<Result<Prepared, String>>,
}

impl GifExportDialog {
    pub(super) fn new(doc: &Document) -> Self {
        Self {
            enabled: false,
            looping: true,
            doc: Arc::new(doc.clone()),
            wanted: None,
            attempted: None,
            ready: None,
            error: None,
            #[cfg(not(target_arch = "wasm32"))]
            worker: None,
        }
    }

    pub fn prepared_bytes(&self) -> Option<&[u8]> {
        self.ready.as_ref().map(|ready| ready.bytes.as_ref())
    }

    pub(super) fn bytes(&self) -> Option<Arc<[u8]>> {
        self.ready.as_ref().map(|ready| ready.bytes.clone())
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
        } else if self.ready.is_none() {
            ui.label("Preparing GIF…");
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(40));
        }
    }

    fn request(&mut self, options: GifOptions) {
        if self.wanted == Some(options) {
            return;
        }
        self.wanted = Some(options);
        self.attempted = None;
        self.ready = None;
        self.error = None;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(worker) = &self.worker {
            worker.cancel.store(true, Ordering::Relaxed);
        }
    }

    pub(super) fn deactivate(&mut self) {
        self.wanted = None;
        self.ready = None;
        self.attempted = None;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(worker) = &self.worker {
            worker.cancel.store(true, Ordering::Relaxed);
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn poll(&mut self, _ctx: &Context) {
        if let Some(worker) = &self.worker {
            match worker.receiver.try_recv() {
                Ok(result) => {
                    if self.wanted == Some(worker.options) && !worker.cancel.load(Ordering::Relaxed)
                    {
                        match result {
                            Ok(ready) => self.ready = Some(ready),
                            Err(error) => self.error = Some(error),
                        }
                    }
                    self.worker = None;
                }
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.worker = None;
                    self.error = Some("GIF preparation could not finish.".into());
                }
            }
        }
        let Some(options) = self.wanted else {
            return;
        };
        if self.attempted == Some(options) {
            return;
        }
        self.attempted = Some(options);
        if let Err(error) = gif_dimensions(&self.doc, options.scale) {
            self.error = Some(error.to_string());
            return;
        }
        let doc = self.doc.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let cancelled = cancel.clone();
        let (sender, receiver) = mpsc::channel();
        match std::thread::Builder::new()
            .name("gif-export".into())
            .spawn(move || {
                let result = prepare(&doc, options, &cancelled);
                let _ = sender.send(result);
            }) {
            Ok(_) => {
                self.worker = Some(Worker {
                    options,
                    cancel,
                    receiver,
                })
            }
            Err(error) => self.error = Some(format!("Could not start GIF export: {error}")),
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn poll(&mut self, _ctx: &Context) {
        if let Some(options) = self.wanted {
            self.attempted = Some(options);
            self.error = Some(match gif_dimensions(&self.doc, options.scale) {
                Err(error) => error.to_string(),
                Ok(_) => "File export is available in the desktop app.".into(),
            });
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn prepare(doc: &Document, options: GifOptions, cancel: &AtomicBool) -> Result<Prepared, String> {
    let encoded = export_gif_cancellable(doc, options, || cancel.load(Ordering::Relaxed))
        .map_err(|error| error.to_string())?;
    let bytes: Arc<[u8]> = Arc::from(encoded.bytes);
    let mut playback = GifPlayback::new(bytes.clone()).map_err(|error| error.to_string())?;
    playback.advance().map_err(|error| error.to_string())?;
    Ok(Prepared {
        bytes,
        preview: GifPreview::new(playback),
        timing_adjusted: encoded.timing_adjusted,
    })
}

impl Drop for GifExportDialog {
    fn drop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(worker) = &self.worker {
            worker.cancel.store(true, Ordering::Relaxed);
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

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
}
