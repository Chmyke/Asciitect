use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::common::*;
use asciitect_app::{App, dialogs::Dialog, editor::Editor, files::Picker, shortcuts::Action};
use asciitect_core::{Cell, ColorId, Document, Font};
use asciitect_io::GifPlayback;
use egui_kittest::kittest::{NodeT, Queryable};

struct Destination(PathBuf);
impl Picker for Destination {
    fn open_project(&self) -> Option<PathBuf> {
        None
    }
    fn save_project(&self, _: &str) -> Option<PathBuf> {
        None
    }
    fn save_png(&self, _: &str) -> Option<PathBuf> {
        None
    }
    fn save_gif(&self, _: &str) -> Option<PathBuf> {
        Some(self.0.clone())
    }
}

fn animation() -> Document {
    let mut doc = Document::new(3, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.add_frame(125);
    doc.cel_mut(0, 0).unwrap().set(
        0,
        0,
        Cell {
            ink: None,
            bg: Some(ColorId(1)),
        },
    );
    doc.cel_mut(0, 1).unwrap().set(
        2,
        0,
        Cell {
            ink: None,
            bg: Some(ColorId(2)),
        },
    );
    doc
}

/// How long a test waits for the export thread before it calls it a failure: far above any
/// machine. Only a failure waits that long.
const PATIENCE: Duration = Duration::from_secs(20);

fn wait_ready(window: &mut Window) {
    let deadline = Instant::now() + PATIENCE;
    loop {
        window.step();
        if let Some(Dialog::Export { gif, .. }) = &window.state().dialog
            && gif.prepared_bytes().is_some()
        {
            break;
        }
        assert!(Instant::now() < deadline, "GIF preparation did not finish");
        std::thread::sleep(Duration::from_millis(2));
    }
    // The frame that first shows the animation still places the dialog at its former size: the
    // next one centres it again, lower buttons included. A click aimed before then misses, so
    // the dialog must have settled first, however late the worker finished.
    window.run();
}

#[test]
fn export_saves_the_previewed_animation_bytes_and_exact_size() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("animation.gif");
    let mut app = App::new();
    let doc = animation();
    app.editor = Editor::new(doc.clone());
    app.picker = Box::new(Destination(path.clone()));
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    window.get_by_label("GIF").click();
    window.step();
    window.step();
    assert!(matches!(
        &window.state().dialog,
        Some(Dialog::Export {
            format: asciitect_app::dialogs::ExportFormat::Gif,
            ..
        })
    ));
    wait_ready(&mut window);
    let Some(Dialog::Export { gif, .. }) = &window.state().dialog else {
        panic!()
    };
    let prepared = gif.prepared_bytes().unwrap().to_vec();
    assert!(
        window
            .query_by_label(&format!("{} bytes", prepared.len()))
            .is_some()
    );
    window.get_by_label("Export").click();
    window.step();
    assert_eq!(std::fs::read(&path).unwrap(), prepared);
    let mut playback = GifPlayback::new(Arc::from(prepared)).unwrap();
    for index in [0, 1, 0] {
        assert!(playback.advance().unwrap());
        assert_eq!(
            playback.image(),
            &asciitect_render::render_frame(&doc, index, 4).unwrap()
        );
    }
}

#[test]
fn prepared_gif_cannot_overwrite_a_project_even_when_untitled() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("other.asciitect");
    std::fs::write(&path, "original").unwrap();
    let editor = Editor::new(animation());
    assert!(editor.export_gif_bytes(&path, b"GIF89a").is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"original");
}

#[test]
fn unrepresentable_colors_show_an_error_and_disable_export() {
    use asciitect_core::{Palette, Rgb};
    let mut doc = Document::new(257, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.palette = Palette::from_colors(
        (0..257u16)
            .map(|n| Rgb::new((n >> 8) as u8, n as u8, 0))
            .collect(),
    );
    for x in 0..257 {
        doc.cel_mut(0, 0).unwrap().set(
            x,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(x as u32)),
            },
        );
    }
    let mut app = App::new();
    app.editor = Editor::new(doc);
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    window.get_by_label("GIF").click();
    let deadline = Instant::now() + PATIENCE;
    loop {
        window.step();
        if window
            .query_by_label("GIF: too many colors for exact export: at most 256 colors per image")
            .is_some()
        {
            break;
        }
        assert!(Instant::now() < deadline, "missing color error");
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(window.get_by_label("Export").accesskit_node().is_disabled());
}

#[test]
fn gif_controls_fit_the_smallest_window_and_new_settings_replace_the_bytes() {
    use asciitect_app::layout::MIN_WINDOW;
    use eframe::egui::vec2;
    let mut app = App::new();
    app.editor = Editor::new(animation());
    let mut window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    window.state_mut().perform(Action::Export);
    window.run();
    window.get_by_label("GIF").click();
    wait_ready(&mut window);
    window.run_steps(2);
    for label in ["Loop", "1:1", "Restart", "Export", "Cancel"] {
        let rect = window.get_by_label(label).rect();
        assert!(
            rect.min.x >= 0.0
                && rect.min.y >= 0.0
                && rect.max.x <= MIN_WINDOW[0]
                && rect.max.y <= MIN_WINDOW[1],
            "{label}: {rect:?}"
        );
    }
    window.get_by_label("Pause").click();
    window.run_steps(2);
    window.get_by_label("1:1").click();
    window.run_steps(2);
    assert!(window.query_by_label("GIF preview").is_some());
    if let Some(Dialog::Export { scale, gif, .. }) = &mut window.state_mut().dialog {
        *scale = 2;
        gif.looping = false;
    }
    wait_ready(&mut window);
    let Some(Dialog::Export { gif, .. }) = &window.state().dialog else {
        panic!()
    };
    let mut playback = GifPlayback::new(Arc::from(gif.prepared_bytes().unwrap())).unwrap();
    playback.advance().unwrap();
    assert_eq!(playback.image().width, 6);
    assert!(!playback.looping());
    window.get_by_label("Restart").click();
    window.run_steps(2);
    window.get_by_label("PNG").click();
    window.run_steps(2);
    assert!(window.query_by_label("PNG preview").is_some());
}

// ---- The same dialog with the work advanced between two displays, as in the browser. ----
//
// The tests above run the default pilot of the platform: on the desktop, a worker thread. The
// ones below force `Pilot::InFrame` so that the path the browser takes is replayed here, and
// their frame counts do not depend on the speed of the machine.

use asciitect_app::work::{FRAME_BUDGET, Pilot};

/// Interface frames after which a preparation of the tests' small drawings must be over, at
/// any budget: a budget of one unit takes one frame per step, and a drawing has fewer than ten.
const READY_FRAMES: usize = 30;

/// Runs interface frames until the dialog holds the bytes and returns how many it took: the
/// budget is the only thing that decides.
fn frames_until_ready(window: &mut Window, limit: usize) -> usize {
    for frame in 1..=limit {
        window.step();
        if let Some(Dialog::Export { gif, .. }) = &window.state().dialog
            && gif.prepared_bytes().is_some()
        {
            return frame;
        }
    }
    panic!("GIF preparation did not finish in {limit} frames");
}

/// The window on the GIF page of the export dialog, working `budget` units per frame.
fn in_frames_window(doc: Document, budget: u64) -> Window {
    let mut app = App::new();
    app.editor = Editor::new(doc);
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    if let Some(Dialog::Export { gif, .. }) = &mut window.state_mut().dialog {
        gif.set_pilot(Pilot::InFrame { budget });
    }
    window.get_by_label("GIF").click();
    window
}

/// The bytes the dialog holds.
fn prepared(window: &Window) -> Vec<u8> {
    let Some(Dialog::Export { gif, .. }) = &window.state().dialog else {
        panic!("the export dialog is closed");
    };
    gif.prepared_bytes().expect("bytes are ready").to_vec()
}

/// The `done` of the "Preparing GIF… done / total" text on screen, if it shows that total.
fn shown_done(window: &Window, total: u32) -> Option<u32> {
    (0..=total).find(|done| {
        window
            .query_by_label(&format!("Preparing GIF… {done} / {total}"))
            .is_some()
    })
}

/// A drawing that takes several frames at the normal budget: 8 images of 320 x 160 pixels at
/// the dialog's scale of 4, each written image costing about 1 000 000 units.
fn large_animation() -> Document {
    let mut doc = Document::new(40, 20, Font::new(8, 8).unwrap()).unwrap();
    for frame in 1..8 {
        doc.add_frame(100 + 10 * frame);
    }
    for frame in 0..8 {
        doc.cel_mut(0, frame as usize).unwrap().set(
            frame,
            frame,
            Cell {
                ink: None,
                bg: Some(ColorId(1 + frame as u32 % 3)),
            },
        );
    }
    doc
}

#[test]
fn in_frames_the_pace_of_the_work_sets_the_number_of_frames_and_never_the_bytes() {
    let mut frames = Vec::new();
    let mut files = Vec::new();
    for budget in [1, FRAME_BUDGET, u64::MAX] {
        let mut window = in_frames_window(animation(), budget);
        frames.push(frames_until_ready(&mut window, READY_FRAMES));
        files.push(prepared(&window));
    }
    assert_eq!(files[0], files[1]);
    assert_eq!(files[1], files[2]);
    let direct = asciitect_io::export_gif(
        &animation(),
        asciitect_io::GifOptions {
            scale: 4,
            looping: true,
        },
    )
    .unwrap();
    assert_eq!(files[0], direct.bytes);
    // At one unit a frame the work takes one frame per step (2 scans, 2 encodings, the last
    // write and the preview); a normal or an unlimited budget does them all in one frame.
    assert_eq!(frames[0], frames[1] + 5, "{frames:?}");
    assert_eq!(frames[1], frames[2], "{frames:?}");
}

#[test]
fn in_frames_a_larger_drawing_takes_a_number_of_frames_that_only_the_budget_decides() {
    let mut runs = Vec::new();
    for budget in [1, FRAME_BUDGET, FRAME_BUDGET, 10 * FRAME_BUDGET, u64::MAX] {
        let mut window = in_frames_window(large_animation(), budget);
        let frames = frames_until_ready(&mut window, 100);
        runs.push((budget, frames, prepared(&window)));
    }
    // The same budget gives the same number of frames, and every budget the same file.
    assert_eq!(runs[1].1, runs[2].1, "same budget, same frames");
    assert!(runs.iter().all(|run| run.2 == runs[0].2));
    // More budget never takes more frames, and these budgets are not all alike.
    assert!(runs[0].1 > runs[1].1 && runs[1].1 > runs[3].1 && runs[3].1 >= runs[4].1);
    assert_eq!(
        runs[4].1, 2,
        "a budget nothing can exceed: the settings, then everything"
    );
}

#[test]
fn in_frames_the_progress_on_screen_climbs_one_step_a_frame_to_the_last_step() {
    // 2 images: 2 scans, 2 encodings, the last write, and the preview: 6 steps in all.
    let mut window = in_frames_window(animation(), 1);
    let mut shown = Vec::new();
    for _ in 0..READY_FRAMES {
        window.step();
        if let Some(Dialog::Export { gif, .. }) = &window.state().dialog
            && gif.prepared_bytes().is_some()
        {
            break;
        }
        // One progress text at a time, always the one with the numbers.
        assert_eq!(
            window.query_all_by_label_contains("Preparing GIF…").count(),
            1
        );
        shown.push(shown_done(&window, 6));
    }
    // The frame that makes the work shows 0; each next frame runs one step more.
    assert_eq!(
        shown,
        [Some(0), Some(1), Some(2), Some(3), Some(4), Some(5)],
        "the last step hands the preview over, so the text gives way to it"
    );
    assert!(window.query_by_label_contains("Preparing GIF…").is_none());
    assert!(window.query_by_label("Export").is_some());
}

#[test]
fn in_frames_the_progress_never_goes_back_and_its_total_is_the_same_all_along() {
    let mut window = in_frames_window(large_animation(), FRAME_BUDGET);
    // 8 images: 8 scans, 8 encodings, the last write, the preview.
    let total = 2 * 8 + 1 + 1;
    let mut last = 0;
    let mut seen = 0;
    for _ in 0..100 {
        window.step();
        if let Some(Dialog::Export { gif, .. }) = &window.state().dialog
            && gif.prepared_bytes().is_some()
        {
            break;
        }
        // The first settings start at once, so the count is there from the first frame, and it
        // always has the same total.
        let done = shown_done(&window, total).expect("a count out of the total on screen");
        assert!(done >= last, "{done} after {last}");
        assert!(done < total);
        last = done;
        seen += 1;
    }
    assert!(
        seen >= 2,
        "a drawing this large is not prepared in one frame"
    );
    assert!(
        last >= total - 3,
        "the last numbers shown were close to the end: {last}"
    );
}

#[test]
fn in_frames_a_setting_changed_in_the_middle_of_the_work_restarts_from_that_setting() {
    let mut window = in_frames_window(animation(), 1);
    window.run_steps(3);
    assert!(window.query_by_label_contains("Preparing GIF…").is_some());
    if let Some(Dialog::Export { scale, .. }) = &mut window.state_mut().dialog {
        *scale = 2;
    }
    // The frame of the change drops the old work and waits for the value to hold for a frame:
    // the count of the old work is gone, and the bare text says that a preparation is wanted.
    window.step();
    assert!(window.query_by_label("Preparing GIF…").is_some());
    assert_eq!(
        window.query_all_by_label_contains("Preparing GIF…").count(),
        1,
        "the bare text alone, not the old count"
    );
    // The next frame makes the new work.
    window.step();
    assert!(
        window.query_by_label("Preparing GIF… 0 / 6").is_some(),
        "nothing of the old setting may be shown as ready, and the count starts over"
    );
    frames_until_ready(&mut window, READY_FRAMES);
    let mut playback = GifPlayback::new(Arc::from(prepared(&window))).unwrap();
    playback.advance().unwrap();
    assert_eq!(playback.image().width, 6, "3 cells at the new scale of 2");
}

#[test]
fn in_frames_closing_the_dialog_in_the_middle_of_the_work_leaves_nothing_to_finish() {
    let mut window = in_frames_window(animation(), 1);
    window.run_steps(3);
    assert!(window.query_by_label_contains("Preparing GIF…").is_some());
    window.get_by_label("Cancel").click();
    // `run` fails if the window still asks for frames after 60 of them.
    window.run();
    assert!(window.state().dialog.is_none());
    window.run_steps(5);
    assert!(window.state().dialog.is_none());
}

#[test]
fn in_frames_export_saves_exactly_the_bytes_that_were_previewed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("animation.gif");
    let mut app = App::new();
    app.editor = Editor::new(animation());
    app.picker = Box::new(Destination(path.clone()));
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    if let Some(Dialog::Export { gif, .. }) = &mut window.state_mut().dialog {
        gif.set_pilot(Pilot::InFrame { budget: 1 });
    }
    window.get_by_label("GIF").click();
    window.run_steps(2);
    assert!(
        window.get_by_label("Export").accesskit_node().is_disabled(),
        "nothing to save before the end"
    );
    frames_until_ready(&mut window, READY_FRAMES);
    window.step();
    let previewed = prepared(&window);
    window.get_by_label("Export").click();
    window.step();
    assert_eq!(std::fs::read(&path).unwrap(), previewed);
}

#[test]
fn in_frames_unrepresentable_colors_show_an_error_and_disable_export() {
    use asciitect_core::{Palette, Rgb};
    let mut doc = Document::new(257, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.palette = Palette::from_colors(
        (0..257u16)
            .map(|n| Rgb::new((n >> 8) as u8, n as u8, 0))
            .collect(),
    );
    for x in 0..257 {
        doc.cel_mut(0, 0).unwrap().set(
            x,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(x as u32)),
            },
        );
    }
    let mut window = in_frames_window(doc, 1);
    let message = "GIF: too many colors for exact export: at most 256 colors per image";
    let mut frames = 0;
    while window.query_by_label(message).is_none() {
        frames += 1;
        assert!(frames <= READY_FRAMES, "missing color error");
        window.step();
    }
    assert!(window.get_by_label("Export").accesskit_node().is_disabled());
    // The failure ends the work: the window goes idle.
    window.run();
}

#[test]
fn a_worker_and_the_frames_prepare_the_same_bytes() {
    let mut window = in_frames_window(large_animation(), 1);
    let expected = {
        frames_until_ready(&mut window, 100);
        prepared(&window)
    };
    let mut app = App::new();
    app.editor = Editor::new(large_animation());
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    window.get_by_label("GIF").click();
    // The worker does not wait for frames: whatever the interface draws, it ends.
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        window.step();
        if let Some(Dialog::Export { gif, .. }) = &window.state().dialog {
            if gif.prepared_bytes().is_some() {
                break;
            }
            // The first settings start the worker at once: while it runs, the count out of the
            // total of the work is on screen (the bare text is for a wait, which there is none).
            assert!(
                shown_done(&window, 18).is_some(),
                "no count out of 18 while the worker runs"
            );
        }
        assert!(Instant::now() < deadline, "the worker did not finish");
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(prepared(&window), expected);
}

#[test]
fn closing_the_dialog_while_a_worker_runs_leaves_the_window_idle() {
    let mut app = App::new();
    app.editor = Editor::new(large_animation());
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    window.get_by_label("GIF").click();
    window.run_steps(3);
    // Escape, not a click on Cancel: the worker may end in any of these frames, and the preview
    // it brings moves Cancel away from where a click was aimed.
    window.key_press(eframe::egui::Key::Escape);
    // `run` fails if the window still asks for frames after 60 of them.
    window.run();
    assert!(window.state().dialog.is_none());
    std::thread::sleep(Duration::from_millis(50));
    window.run_steps(3);
    assert!(window.state().dialog.is_none());
}

/// Answers every file dialog as cancelled.
struct Nowhere;
impl Picker for Nowhere {
    fn open_project(&self) -> Option<PathBuf> {
        None
    }
    fn save_project(&self, _: &str) -> Option<PathBuf> {
        None
    }
    fn save_png(&self, _: &str) -> Option<PathBuf> {
        None
    }
}

/// The export dialog on the GIF of `animation()`, prepared, its file dialog answered by `picker`.
fn prepared_gif(picker: impl Picker + 'static) -> Window {
    let mut app = App::new();
    app.editor = Editor::new(animation());
    app.picker = Box::new(picker);
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    window.get_by_label("GIF").click();
    window.step();
    window.step();
    assert!(matches!(
        &window.state().dialog,
        Some(Dialog::Export {
            format: asciitect_app::dialogs::ExportFormat::Gif,
            ..
        })
    ));
    wait_ready(&mut window);
    window
}

#[test]
fn a_cancelled_gif_export_closes_the_dialog_without_a_word() {
    let mut window = prepared_gif(Nowhere);
    window.get_by_label("Export").click();
    window.step();
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_gif_export_that_cannot_be_written_names_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing").join("animation.gif");
    let mut window = prepared_gif(Destination(path.clone()));
    window.get_by_label("Export").click();
    window.run();
    match &window.state().dialog {
        Some(Dialog::Error(message)) => assert!(message.contains("animation.gif"), "{message}"),
        _ => panic!("expected an error dialog"),
    }
    assert!(!path.exists());
}
