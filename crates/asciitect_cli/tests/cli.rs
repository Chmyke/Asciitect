use std::path::Path;
use std::process::{Command, Output};

use asciitect_core::{Cell, ColorId, Document, DocumentParts, Font, Ink, Reference};
use asciitect_io::{
    GifOptions, ImportOptions, MAX_IMPORT_BYTES, default_font, export_gif, export_png, export_text,
    import_ttf, picture_from_rgba, read_project, write_font_file, write_project,
};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_asciitect-cli"))
        .args(args)
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The report of a command, without the line ending.
fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_owned()
}

fn project(dir: &Path) -> String {
    let doc = Document::new(4, 2, default_font()).unwrap();
    let path = dir.join("art.asciitect");
    std::fs::write(&path, write_project(&doc)).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn check_describes_a_valid_project() {
    let dir = tempfile::tempdir().unwrap();
    let output = cli(&["check", &project(dir.path())]);
    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = String::from_utf8_lossy(&output.stdout);
    let glyphs = default_font().glyphs().len();
    assert_eq!(
        stdout.trim(),
        format!("ok: 4x2 cells, 1 layer(s), 1 frame(s), {glyphs} glyph(s), 64 color(s)")
    );
}

/// The same drawing with one private copy per layer and image.
fn dense_twin(doc: &Document) -> Document {
    let layers = doc.layers().len();
    let cels = (0..doc.frames().len() * layers)
        .map(|case| doc.cel(case % layers, case / layers).unwrap().clone())
        .collect();
    Document::from_parts(DocumentParts {
        cols: doc.cols(),
        rows: doc.rows(),
        palette: doc.palette.clone(),
        font: doc.font.clone(),
        cell_shape: doc.cell_shape(),
        mirror: doc.mirror(),
        layers: doc.layers().to_vec(),
        frames: doc.frames().to_vec(),
        cels,
        slots: None,
        tags: doc.tags.clone(),
    })
    .unwrap()
}

#[test]
fn check_describes_a_block_file_like_its_dense_twin() {
    // `check` is the command that reports layer and frame counts (there is no `info`).
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("../asciitect_io/tests/golden");
    let block_path = golden.join("block.asciitect");
    let doc = read_project(&std::fs::read_to_string(&block_path).unwrap()).unwrap();
    assert!(!doc.is_dense());
    let dir = tempfile::tempdir().unwrap();
    let dense_path = dir.path().join("dense.asciitect");
    std::fs::write(&dense_path, write_project(&dense_twin(&doc))).unwrap();

    let block = cli(&["check", block_path.to_str().unwrap()]);
    let dense = cli(&["check", dense_path.to_str().unwrap()]);
    assert!(block.status.success(), "{}", stderr(&block));
    assert!(dense.status.success(), "{}", stderr(&dense));
    assert_eq!(stdout(&block), stdout(&dense));
    assert!(
        stdout(&block).contains("8x4 cells, 2 layer(s), 4 frame(s)"),
        "{}",
        stdout(&block)
    );
}

#[test]
fn check_reports_the_line_of_a_broken_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("broken.asciitect");
    std::fs::write(&path, "asciitect 1\ncanvas x 2\n").unwrap();
    let output = cli(&["check", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).starts_with("error: "));
    assert!(stderr(&output).contains("line 2"), "{}", stderr(&output));
}

#[test]
fn check_rejects_missing_files_and_other_file_types() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("nope.asciitect");
    let output = cli(&["check", missing.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("nope.asciitect"));

    let binary = dir.path().join("image.png");
    std::fs::write(&binary, [0x89, b'P', b'N', b'G', 0xff, 0x00]).unwrap();
    let output = cli(&["check", binary.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).starts_with("error: "));
}

#[test]
fn render_writes_a_png() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.png");
    let output = cli(&[
        "render",
        &project(dir.path()),
        out.to_str().unwrap(),
        "--scale",
        "2",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(&bytes[..4], &[0x89, b'P', b'N', b'G']);
}

#[test]
fn render_failures_write_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = project(dir.path());
    let out = dir.path().join("out.png");
    let out = out.to_str().unwrap();
    for (options, needle) in [
        (vec!["--frame", "7"], "no such frame"),
        (vec!["--scale", "0"], "scale must be"),
        (vec!["--scale", "big"], "is not a number"),
        (vec!["--scale"], "needs a value"),
        (vec!["--bogus", "1"], "usage:"),
        (vec!["--bogus"], "usage:"),
        (vec!["--frame", "-1"], "out of range"),
        (vec!["--scale", "4294967296"], "out of range"),
        (
            vec!["--scale", "99999999999999999999999999999999999999999"],
            "out of range",
        ),
        (vec!["--scale", "-"], "is not a number"),
    ] {
        let mut args = vec!["render", file.as_str(), out];
        args.extend(options);
        let output = cli(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert!(
            stderr(&output).contains(needle),
            "{args:?} gave {}",
            stderr(&output)
        );
        assert!(!Path::new(out).exists(), "{args:?}");
    }
}

#[test]
fn render_uses_the_scale_of_the_png_export_dialog_by_default() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.png");
    let output = cli(&["render", &project(dir.path()), out.to_str().unwrap()]);
    assert!(output.status.success(), "{}", stderr(&output));
    let doc = Document::new(4, 2, default_font()).unwrap();
    assert_eq!(
        std::fs::read(&out).unwrap(),
        export_png(&doc, 0, 4).unwrap()
    );
    let help = cli(&["--help"]);
    assert!(
        String::from_utf8_lossy(&help.stdout).contains("render --frame 0 --scale 4"),
        "the usage says so"
    );
}

#[test]
fn help_prints_the_usage_and_succeeds() {
    for flag in ["--help", "-h"] {
        let output = cli(&[flag]);
        assert!(output.status.success(), "{flag}: {}", stderr(&output));
        assert!(String::from_utf8_lossy(&output.stdout).starts_with("usage:"));
        assert!(stderr(&output).is_empty(), "{flag}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_standard_output_does_not_turn_a_written_file_into_a_crash() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.png");
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_asciitect-cli"))
        .args(["render", &project(dir.path()), out.to_str().unwrap()])
        .stdout(full)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(out.exists());
}

#[test]
fn bad_usage_prints_the_usage() {
    for args in [
        vec![],
        vec!["check"],
        vec!["render", "only-one"],
        vec!["dance"],
    ] {
        let output = cli(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert!(stderr(&output).contains("usage:"), "{args:?}");
    }
}

#[cfg(unix)]
#[test]
fn an_argument_that_is_not_unicode_is_an_error_not_a_crash() {
    use std::os::unix::ffi::OsStringExt;
    let name = std::ffi::OsString::from_vec(b"art\xff.asciitect".to_vec());
    let output = Command::new(env!("CARGO_BIN_EXE_asciitect-cli"))
        .arg("check")
        .arg(name)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).starts_with("error: "),
        "{}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("not valid Unicode"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn render_refuses_to_overwrite_its_input() {
    let dir = tempfile::tempdir().unwrap();
    let file = project(dir.path());
    let output = cli(&["render", &file, &file]);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("refusing to overwrite"),
        "{}",
        stderr(&output)
    );
    let text = std::fs::read_to_string(&file).unwrap();
    assert!(text.starts_with("asciitect 1"), "the project is untouched");
}

/// "Hi" on the first row of the first frame (100 ms) and "ok" on the first row of a second one,
/// which lasts 125 ms.
fn animation(dir: &Path) -> (Document, String) {
    animation_lasting(dir, 125)
}

/// The same drawing, with the second frame lasting `second_ms`.
fn animation_lasting(dir: &Path, second_ms: u32) -> (Document, String) {
    let mut doc = Document::new(6, 3, default_font()).unwrap();
    doc.add_frame(second_ms);
    for (frame, word) in [(0, "Hi"), (1, "ok")] {
        for (x, ch) in word.chars().enumerate() {
            let cell = Cell {
                ink: Some(Ink {
                    glyph: doc.font.by_char(ch).unwrap(),
                    fg: ColorId(0),
                }),
                bg: None,
            };
            doc.cel_mut(0, frame).unwrap().set(x as i32, 0, cell);
        }
    }
    let path = dir.join("anim.asciitect");
    std::fs::write(&path, write_project(&doc)).unwrap();
    (doc, path.to_str().unwrap().to_owned())
}

fn abel() -> (std::path::PathBuf, Vec<u8>) {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../asciitect_io/assets/Abel-Regular.ttf");
    let bytes = std::fs::read(&path).unwrap();
    (path, bytes)
}

#[test]
fn export_gif_writes_the_bytes_of_the_export_function_with_the_settings_given() {
    let dir = tempfile::tempdir().unwrap();
    let (doc, file) = animation(dir.path());
    let out = dir.path().join("out.gif");
    let out_arg = out.to_str().unwrap();
    // The defaults are the export dialog's: scale 4, looping.
    let output = cli(&["export-gif", &file, out_arg]);
    assert!(output.status.success(), "{}", stderr(&output));
    let by_default = export_gif(&doc, GifOptions::default()).unwrap().bytes;
    assert_eq!(std::fs::read(&out).unwrap(), by_default);
    // The file is written through a temporary one that is gone: only the project and the GIF remain.
    let mut names: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["anim.asciitect", "out.gif"]);
    // Other settings give other bytes, still those of the function.
    let output = cli(&[
        "export-gif",
        &file,
        out_arg,
        "--scale",
        "2",
        "--loop",
        "off",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let once = export_gif(
        &doc,
        GifOptions {
            scale: 2,
            looping: false,
        },
    )
    .unwrap()
    .bytes;
    assert_eq!(std::fs::read(&out).unwrap(), once);
    assert_ne!(once, by_default);
}

#[test]
fn export_text_writes_the_text_of_the_frame_asked_for() {
    let dir = tempfile::tempdir().unwrap();
    let (doc, file) = animation(dir.path());
    let out = dir.path().join("out.txt");
    let out_arg = out.to_str().unwrap();
    for (options, frame) in [(vec![], 0), (vec!["--frame", "1"], 1)] {
        let mut args = vec!["export-text", file.as_str(), out_arg];
        args.extend(options);
        let output = cli(&args);
        assert!(output.status.success(), "{}", stderr(&output));
        let expected = export_text(&doc, frame).unwrap().text;
        assert_eq!(std::fs::read_to_string(&out).unwrap(), expected);
    }
    assert_ne!(
        export_text(&doc, 0).unwrap().text,
        export_text(&doc, 1).unwrap().text,
        "the two frames differ"
    );
}

#[test]
fn export_gif_says_when_timing_was_adjusted() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.gif");
    let out = out.to_str().unwrap();
    // A frame of 15 ms is no multiple of the GIF's 10 ms step, and no delay under 20 ms is
    // written: the export tells it, as the export dialog does.
    let (_, file) = animation_lasting(dir.path(), 15);
    let output = cli(&["export-gif", &file, out]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!("wrote {out} (timing adjusted to GIF's 10 ms steps, minimum 20 ms)")
    );
    // Durations the GIF keeps exactly are reported with no remark.
    let (_, file) = animation_lasting(dir.path(), 120);
    let output = cli(&["export-gif", &file, out]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), format!("wrote {out}"));
}

#[test]
fn export_text_says_how_many_cells_had_no_character() {
    let dir = tempfile::tempdir().unwrap();
    // "A", then two glyphs drawn without a character around a blank cell.
    let mut font = Font::new(1, 1).unwrap();
    let a = font.push(Some('A'), vec![true]).unwrap();
    let invented = font.push(None, vec![true]).unwrap();
    let mut doc = Document::new(4, 1, font).unwrap();
    for (x, glyph) in [(0, a), (1, invented), (3, invented)] {
        let cell = Cell {
            ink: Some(Ink {
                glyph,
                fg: ColorId(0),
            }),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(x, 0, cell);
    }
    let file = dir.path().join("invented.asciitect");
    std::fs::write(&file, write_project(&doc)).unwrap();
    let out = dir.path().join("out.txt");
    let out = out.to_str().unwrap();
    let output = cli(&["export-text", file.to_str().unwrap(), out]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        format!("wrote {out} (2 cell(s) without a character, written as ?)")
    );
    assert_eq!(std::fs::read_to_string(out).unwrap(), "A? ?\n");
    // Every cell has its character: no remark.
    let (_, file) = animation(dir.path());
    let output = cli(&["export-text", &file, out]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(stdout(&output), format!("wrote {out}"));
}

#[test]
fn a_font_file_over_16_mib_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let sparse = |name: &str, len: usize| {
        let path = dir.path().join(name);
        let file = std::fs::File::create(&path).unwrap();
        file.set_len(len as u64).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let out = dir.path().join("out.asciifont");
    let out = out.to_str().unwrap();
    let big = sparse("big.ttf", MAX_IMPORT_BYTES + 1);
    let output = cli(&["import-font", &big, out]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stderr(&output).trim_end(),
        format!("error: {big}: Font file exceeds the 16 MiB import limit.")
    );
    assert!(!Path::new(out).exists());
    // The limit itself is read in full and judged by its content, not by its size.
    let limit = sparse("limit.ttf", MAX_IMPORT_BYTES);
    let output = cli(&["import-font", &limit, out]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stderr(&output).trim_end(),
        format!("error: {limit}: This file is not a valid supported outline font.")
    );
    assert!(!Path::new(out).exists());
}

#[test]
fn import_font_writes_the_font_file_the_font_panel_would_convert() {
    let dir = tempfile::tempdir().unwrap();
    let (path, bytes) = abel();
    let ttf = path.to_str().unwrap();
    let out = dir.path().join("abel.asciifont");
    let out_arg = out.to_str().unwrap();
    let output = cli(&["import-font", ttf, out_arg]);
    assert!(output.status.success(), "{}", stderr(&output));
    let by_default = write_font_file(&import_ttf(&bytes, ImportOptions::default()).unwrap());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), by_default);
    let output = cli(&[
        "import-font",
        ttf,
        out_arg,
        "--cell-w",
        "9",
        "--cell-h",
        "18",
        "--size",
        "12",
        "--threshold",
        "100",
    ]);
    assert!(output.status.success(), "{}", stderr(&output));
    let custom = ImportOptions {
        cell_w: 9,
        cell_h: 18,
        pixel_height: 12.0,
        threshold: 100,
    };
    let converted = write_font_file(&import_ttf(&bytes, custom).unwrap());
    assert_eq!(std::fs::read_to_string(&out).unwrap(), converted);
    assert_ne!(converted, by_default);
}

#[test]
fn the_new_commands_fail_without_writing_anything() {
    let dir = tempfile::tempdir().unwrap();
    let (_, file) = animation(dir.path());
    let (ttf, _) = abel();
    let ttf = ttf.to_str().unwrap().to_owned();
    let out = dir.path().join("out.bin");
    let out = out.to_str().unwrap();
    let junk = dir.path().join("junk.ttf");
    std::fs::write(&junk, "not a font").unwrap();
    let junk = junk.to_str().unwrap().to_owned();
    for (args, needle) in [
        (
            vec!["export-gif", &file, out, "--scale", "big"],
            "is not a number",
        ),
        (
            vec!["export-gif", &file, out, "--loop", "maybe"],
            "is not on or off",
        ),
        (vec!["export-gif", &file, out, "--scale"], "needs a value"),
        (vec!["export-gif", &file, out, "--bogus", "1"], "usage:"),
        (
            vec!["export-gif", &file, out, "--scale", "0"],
            "scale must be 1 to",
        ),
        (
            vec!["export-text", &file, out, "--frame", "9"],
            "no such frame",
        ),
        (vec!["export-text", &file, out, "--scale", "2"], "usage:"),
        (
            vec!["import-font", &ttf, out, "--threshold", "0"],
            "a threshold from 1 to 255",
        ),
        (
            vec!["import-font", &ttf, out, "--size", "tall"],
            "is not a number",
        ),
        (
            vec!["import-font", &junk, out],
            "not a valid supported outline font",
        ),
        (
            vec!["import-font", &ttf, out, "--cell-w", "0"],
            "Use cells from 1 to",
        ),
        (vec!["import-font", &ttf, out, "--bogus", "1"], "usage:"),
        (vec!["import-font", &ttf, out, "--size"], "needs a value"),
    ] {
        let output = cli(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert!(
            stderr(&output).contains(needle),
            "{args:?} gave {}",
            stderr(&output)
        );
        assert!(!Path::new(out).exists(), "{args:?}");
    }
}

#[test]
fn the_new_commands_refuse_to_overwrite_their_input() {
    let dir = tempfile::tempdir().unwrap();
    let (_, file) = animation(dir.path());
    for command in ["export-gif", "export-text"] {
        let output = cli(&[command, &file, &file]);
        assert_eq!(output.status.code(), Some(1), "{command}");
        assert!(
            stderr(&output).contains("refusing to overwrite"),
            "{command}"
        );
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(
            text.starts_with("asciitect 1"),
            "{command}: the project is untouched"
        );
    }
    let copy = dir.path().join("copy.ttf");
    std::fs::copy(abel().0, &copy).unwrap();
    let copy = copy.to_str().unwrap();
    let output = cli(&["import-font", copy, copy]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("refusing to overwrite"));
    assert_eq!(
        std::fs::read(copy).unwrap(),
        abel().1,
        "the font is untouched"
    );
}

#[test]
fn a_bad_import_setting_is_not_blamed_on_the_font() {
    let dir = tempfile::tempdir().unwrap();
    let (ttf, _) = abel();
    let out = dir.path().join("out.asciifont");
    let output = cli(&[
        "import-font",
        ttf.to_str().unwrap(),
        out.to_str().unwrap(),
        "--cell-h",
        "65",
    ]);
    assert_eq!(output.status.code(), Some(1));
    let error = stderr(&output);
    assert!(
        error.starts_with("error: import settings: Use cells"),
        "{error}"
    );
    assert!(!error.contains("Abel"), "{error}");
}

#[test]
fn no_command_writes_over_a_project() {
    let dir = tempfile::tempdir().unwrap();
    let (_, file) = animation(dir.path());
    let (ttf, _) = abel();
    let ttf = ttf.to_str().unwrap().to_owned();
    let other = dir.path().join("other.asciitect");
    let kept = "asciitect 1\nnot really\n";
    std::fs::write(&other, kept).unwrap();
    // Windows drops the dots and spaces that end a name: those write `.asciitect` too.
    for name in [
        "other.asciitect",
        "OTHER.ASCIITECT",
        "new.AsciiTect",
        "other.asciitect.",
        "other.asciitect ",
    ] {
        let target = dir.path().join(name);
        let target = target.to_str().unwrap();
        for args in [
            vec!["render", &file, target],
            vec!["export-gif", &file, target],
            vec!["export-text", &file, target],
            vec!["import-font", &ttf, target],
        ] {
            let output = cli(&args);
            assert_eq!(output.status.code(), Some(1), "{args:?}");
            assert!(
                stderr(&output).contains(&format!("{target}: refusing to overwrite a project")),
                "{args:?} gave {}",
                stderr(&output)
            );
        }
    }
    assert_eq!(std::fs::read_to_string(&other).unwrap(), kept);
    assert!(
        !dir.path().join("new.AsciiTect").exists(),
        "nothing is created"
    );
}

/// A 16 by 8 cells project whose reference is a picture of the size of the drawing, a red to
/// blue gradient with a bright disc; none when `reference` is false.
fn project_with_reference(dir: &Path, reference: bool) -> String {
    let mut doc = Document::new(16, 8, default_font()).unwrap();
    if reference {
        let (width, height) = doc.geometry().image_size(doc.cols(), doc.rows());
        let (width, height) = (width as u32, height as u32);
        let mut rgba = Vec::new();
        for y in 0..height {
            for x in 0..width {
                let inside = (x.abs_diff(width / 2)).pow(2) + (y.abs_diff(height / 2)).pow(2) < 400;
                let (r, g, b) = if inside {
                    (250, 240, 120)
                } else {
                    ((x * 255 / width) as u8, 40, 255 - (y * 255 / height) as u8)
                };
                rgba.extend_from_slice(&[r, g, b, 255]);
            }
        }
        let picture = picture_from_rgba(width, height, rgba).unwrap();
        let reference = Reference::fitted(picture, width, height);
        doc = doc.with_reference(Some(reference)).unwrap();
    }
    let path = dir.join("traced.asciitect");
    std::fs::write(&path, write_project(&doc)).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn convert_reference_writes_the_layer_and_is_the_same_twice() {
    let dir = tempfile::tempdir().unwrap();
    let file = project_with_reference(dir.path(), true);
    let before = read_project(&std::fs::read_to_string(&file).unwrap()).unwrap();
    let (first, second) = (
        dir.path().join("a.asciitect"),
        dir.path().join("b.asciitect"),
    );
    for out in [&first, &second] {
        let output = cli(&["convert-reference", &file, out.to_str().unwrap()]);
        assert!(output.status.success(), "{}", stderr(&output));
    }
    let bytes = std::fs::read(&first).unwrap();
    assert_eq!(bytes, std::fs::read(&second).unwrap(), "the same bytes");
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        write_project(&before),
        "the input is untouched"
    );

    let doc = read_project(&String::from_utf8(bytes).unwrap()).unwrap();
    assert_eq!(doc.layers().len(), before.layers().len() + 1);
    let layer = doc.layers().last().unwrap();
    assert_eq!(layer.name, "Reference");
    assert!(layer.visible && !layer.locked);
    assert!(
        doc.palette.len() > before.palette.len(),
        "colours are added"
    );
    assert_eq!(doc.reference(), before.reference(), "the reference stays");
    let cel = doc.cel(doc.layers().len() - 1, 0).unwrap();
    let painted = cel.cells().iter().filter(|cell| cell.bg.is_some()).count();
    assert_eq!(
        painted,
        (doc.cols() * doc.rows()) as usize,
        "the picture covers the drawing: every cell has a background"
    );
    // The layers below are what they were.
    assert_eq!(doc.cel(0, 0), before.cel(0, 0));
}

#[test]
fn convert_reference_fills_every_frame_of_an_animation() {
    let dir = tempfile::tempdir().unwrap();
    let file = project_with_reference(dir.path(), true);
    let mut doc = read_project(&std::fs::read_to_string(&file).unwrap()).unwrap();
    for index in 1..3 {
        let frame = asciitect_core::Op::Timeline(asciitect_core::TimelineEdit::Frame {
            index,
            value: Some(asciitect_core::Frame { duration_ms: 80 }),
            cels: vec![asciitect_core::FrameCel::Own(asciitect_core::Grid::new(
                doc.cols(),
                doc.rows(),
            ))],
            tags: Box::default(),
            motions: None,
        });
        asciitect_core::apply(&mut doc, &frame).unwrap();
    }
    std::fs::write(&file, write_project(&doc)).unwrap();
    let out = dir.path().join("out.asciitect");
    let output = cli(&["convert-reference", &file, out.to_str().unwrap()]);
    assert!(output.status.success(), "{}", stderr(&output));
    let converted = read_project(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(converted.frames().len(), 3, "no frame is added");
    let layer = converted.layers().len() - 1;
    let first = converted.cel(layer, 0).unwrap();
    assert!(first.cells().iter().any(|cell| !cell.is_empty()));
    for frame in 1..3 {
        assert_eq!(
            converted.cel(layer, frame),
            Some(first),
            "the still reference is a backdrop in frame {frame} too"
        );
    }
}

#[test]
fn convert_reference_seeds_with_zero_unless_told_otherwise() {
    let dir = tempfile::tempdir().unwrap();
    let file = project_with_reference(dir.path(), true);
    let out = |name: &str| dir.path().join(name).to_str().unwrap().to_owned();
    let (plain, zero, other) = (out("p.asciitect"), out("z.asciitect"), out("o.asciitect"));
    for args in [
        vec!["convert-reference", &file, &plain],
        vec!["convert-reference", &file, &zero, "--seed", "0"],
        vec!["convert-reference", &file, &other, "--seed", "7"],
    ] {
        let output = cli(&args);
        assert!(output.status.success(), "{args:?}: {}", stderr(&output));
    }
    assert_eq!(
        std::fs::read(&plain).unwrap(),
        std::fs::read(&zero).unwrap(),
        "the default seed is 0"
    );
    // With no variants the seed reaches nothing but the dice: the layer is still sound.
    let doc = read_project(&std::fs::read_to_string(&other).unwrap()).unwrap();
    assert_eq!(doc.layers().len(), 2);
}

#[test]
fn convert_reference_fails_without_writing_anything() {
    let dir = tempfile::tempdir().unwrap();
    let bare = project_with_reference(dir.path(), false);
    let out = dir.path().join("out.asciitect");
    let out = out.to_str().unwrap();
    let output = cli(&["convert-reference", &bare, out]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stderr(&output).trim(),
        "error: the project has no reference image"
    );
    let file = project_with_reference(dir.path(), true);
    for (args, needle) in [
        (vec!["--seed", "x"], "is not a number"),
        (vec!["--seed", "-1"], "out of range"),
        (vec!["--seed"], "needs a value"),
        (vec!["--bogus", "1"], "usage:"),
    ] {
        let mut all = vec!["convert-reference", file.as_str(), out];
        all.extend(args);
        let output = cli(&all);
        assert_eq!(output.status.code(), Some(1), "{all:?}");
        assert!(
            stderr(&output).contains(needle),
            "{all:?}: {}",
            stderr(&output)
        );
    }
    // It never writes over the project it reads.
    let before = std::fs::read(&file).unwrap();
    let output = cli(&["convert-reference", &file, &file]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("refusing to overwrite the input"));
    assert_eq!(std::fs::read(&file).unwrap(), before);
    assert!(!Path::new(out).exists());
}

#[test]
fn the_usage_lists_every_command() {
    let output = cli(&[]);
    for command in [
        "check",
        "render",
        "export-gif",
        "export-text",
        "import-font",
        "convert-reference",
    ] {
        assert!(
            stderr(&output).contains(&format!("asciitect-cli {command} ")),
            "{command}"
        );
    }
}

#[cfg(unix)]
#[test]
fn an_export_through_a_link_to_a_project_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let file = project(dir.path());
    let other = dir.path().join("other.asciitect");
    std::fs::write(&other, "asciitect 1\nkept\n").unwrap();
    let link = dir.path().join("out.png");
    std::os::unix::fs::symlink(&other, &link).unwrap();
    let output = cli(&["render", &file, link.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("refusing to overwrite a project"));
    assert_eq!(
        std::fs::read_to_string(&other).unwrap(),
        "asciitect 1\nkept\n"
    );
}
