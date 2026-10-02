//! Headless access to Asciitect: validate a project, render a frame to PNG.

use std::process::ExitCode;

use asciitect_core::Document;
use asciitect_io::{export_png, read_project};

const USAGE: &str = "usage:
  asciitect-cli check <file.asciitect>
  asciitect-cli render <file.asciitect> <out.png> [--frame N] [--scale N]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    match args {
        [command, file] if command == "check" => check(file),
        [command, file, out, options @ ..] if command == "render" => render(file, out, options),
        _ => Err(USAGE.to_owned()),
    }
}

fn load(file: &str) -> Result<Document, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    read_project(&text).map_err(|e| format!("{file}: {e}"))
}

fn check(file: &str) -> Result<String, String> {
    let doc = load(file)?;
    Ok(format!(
        "ok: {}x{} cells, {} layer(s), {} frame(s), {} glyph(s), {} color(s)",
        doc.cols(),
        doc.rows(),
        doc.layers().len(),
        doc.frames().len(),
        doc.font.glyphs().len(),
        doc.palette.len(),
    ))
}

/// Rendering must never replace the project it reads.
fn refuse_to_overwrite_input(file: &str, out: &str) -> Result<(), String> {
    let same = match (std::fs::canonicalize(file), std::fs::canonicalize(out)) {
        (Ok(input), Ok(output)) => input == output,
        // `out` does not exist yet (or cannot be resolved): it cannot be the input.
        _ => false,
    };
    if same {
        return Err(format!("{out}: refusing to overwrite the input project"));
    }
    Ok(())
}

fn render(file: &str, out: &str, options: &[String]) -> Result<String, String> {
    let mut frame = 0usize;
    let mut scale = 1u32;
    let mut options = options.iter();
    while let Some(option) = options.next() {
        let value = options
            .next()
            .ok_or_else(|| format!("{option} needs a value"))?;
        let not_a_number = || format!("{option}: `{value}` is not a number");
        match option.as_str() {
            "--frame" => frame = value.parse().map_err(|_| not_a_number())?,
            "--scale" => scale = value.parse().map_err(|_| not_a_number())?,
            _ => return Err(USAGE.to_owned()),
        }
    }
    let doc = load(file)?;
    refuse_to_overwrite_input(file, out)?;
    let png = export_png(&doc, frame, scale).map_err(|e| e.to_string())?;
    std::fs::write(out, png).map_err(|e| format!("{out}: {e}"))?;
    Ok(format!("wrote {out}"))
}
