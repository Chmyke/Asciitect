use std::path::Path;
use std::process::{Command, Output};

use asciitect_core::Document;
use asciitect_io::{default_font, write_project};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_asciitect-cli"))
        .args(args)
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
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
