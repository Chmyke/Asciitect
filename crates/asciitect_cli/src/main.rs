//! Headless access to Asciitect: validate a project, render a frame to PNG, export a GIF or
//! the text of a frame, convert an outline font. Every export goes through the same functions
//! as the application, so a file made here is the file the application makes.

use std::path::Path;
use std::process::ExitCode;

use asciitect_core::Document;
use asciitect_io::{
    GifOptions, ImportOptions, export_gif, export_png, export_text, import_ttf, read_project,
    save_atomic, save_bytes_atomic, write_font_file,
};

const USAGE: &str = "usage:
  asciitect-cli check <file.asciitect>
  asciitect-cli render <file.asciitect> <out.png> [--frame N] [--scale N]
  asciitect-cli export-gif <file.asciitect> <out.gif> [--scale N] [--loop on|off]
  asciitect-cli export-text <file.asciitect> <out.txt> [--frame N]
  asciitect-cli import-font <font.ttf|font.otf> <out.asciifont> [--cell-w N] [--cell-h N] [--size PX] [--threshold N]
defaults: export-gif --scale 4 --loop on; import-font --cell-w 8 --cell-h 16 --size 14 --threshold 128";

fn main() -> ExitCode {
    // `std::env::args` panics on an argument that is not Unicode.
    let args: Result<Vec<String>, _> = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|arg| format!("{}: not valid Unicode", arg.to_string_lossy()))
        })
        .collect();
    match args.and_then(|args| run(&args)) {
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
        [command, file, out, options @ ..] if command == "export-gif" => gif(file, out, options),
        [command, file, out, options @ ..] if command == "export-text" => text(file, out, options),
        [command, file, out, options @ ..] if command == "import-font" => font(file, out, options),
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

/// Writing must never replace the file it reads; `what` names it in the message.
fn refuse_to_overwrite_input(file: &str, out: &str, what: &str) -> Result<(), String> {
    let same = match (std::fs::canonicalize(file), std::fs::canonicalize(out)) {
        (Ok(input), Ok(output)) => input == output,
        // `out` does not exist yet (or cannot be resolved): it cannot be the input.
        _ => false,
    };
    if same {
        return Err(format!("{out}: refusing to overwrite the input {what}"));
    }
    Ok(())
}

/// Reads the `--name value` pairs that follow the file names. `apply` takes one pair and says
/// whether it knows the name; an unknown name prints the usage.
fn each_option(
    options: &[String],
    mut apply: impl FnMut(&str, &str) -> Result<bool, String>,
) -> Result<(), String> {
    let mut options = options.iter();
    while let Some(option) = options.next() {
        let value = options
            .next()
            .ok_or_else(|| format!("{option} needs a value"))?;
        if !apply(option, value)? {
            return Err(USAGE.to_owned());
        }
    }
    Ok(())
}

/// The value of `option` as a number.
fn number<T: std::str::FromStr>(option: &str, value: &str) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("{option}: `{value}` is not a number"))
}

/// Reports the writing of `out` as the application does: the file's name before the error.
fn written(out: &str, result: std::io::Result<()>) -> Result<String, String> {
    result.map_err(|e| format!("{out}: {e}"))?;
    Ok(format!("wrote {out}"))
}

/// Writes `bytes` to `out` through a temporary file, as the application writes an export.
fn write(out: &str, bytes: &[u8]) -> Result<String, String> {
    written(out, save_bytes_atomic(Path::new(out), bytes))
}

fn render(file: &str, out: &str, options: &[String]) -> Result<String, String> {
    let mut frame = 0usize;
    let mut scale = 1u32;
    each_option(options, |option, value| {
        match option {
            "--frame" => frame = number(option, value)?,
            "--scale" => scale = number(option, value)?,
            _ => return Ok(false),
        }
        Ok(true)
    })?;
    let doc = load(file)?;
    refuse_to_overwrite_input(file, out, "project")?;
    let png = export_png(&doc, frame, scale).map_err(|e| e.to_string())?;
    write(out, &png)
}

/// The animation, as the export dialog of the application prepares it.
fn gif(file: &str, out: &str, options: &[String]) -> Result<String, String> {
    let mut gif = GifOptions::default();
    each_option(options, |option, value| {
        match option {
            "--scale" => gif.scale = number(option, value)?,
            "--loop" => {
                gif.looping = match value {
                    "on" => true,
                    "off" => false,
                    _ => return Err(format!("{option}: `{value}` is not on or off")),
                }
            }
            _ => return Ok(false),
        }
        Ok(true)
    })?;
    let doc = load(file)?;
    refuse_to_overwrite_input(file, out, "project")?;
    let export = export_gif(&doc, gif).map_err(|e| e.to_string())?;
    write(out, &export.bytes)
}

/// One frame as the text the application exports.
fn text(file: &str, out: &str, options: &[String]) -> Result<String, String> {
    let mut frame = 0usize;
    each_option(options, |option, value| {
        match option {
            "--frame" => frame = number(option, value)?,
            _ => return Ok(false),
        }
        Ok(true)
    })?;
    let doc = load(file)?;
    refuse_to_overwrite_input(file, out, "project")?;
    let export = export_text(&doc, frame).map_err(|e| e.to_string())?;
    write(out, export.text.as_bytes())
}

/// An outline font converted as the font panel of the application converts it, written as an
/// `.asciifont`.
fn font(file: &str, out: &str, options: &[String]) -> Result<String, String> {
    let mut settings = ImportOptions::default();
    each_option(options, |option, value| {
        match option {
            "--cell-w" => settings.cell_w = number(option, value)?,
            "--cell-h" => settings.cell_h = number(option, value)?,
            "--size" => settings.pixel_height = number(option, value)?,
            "--threshold" => settings.threshold = number(option, value)?,
            _ => return Ok(false),
        }
        Ok(true)
    })?;
    let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
    refuse_to_overwrite_input(file, out, "font")?;
    let font = import_ttf(&bytes, settings).map_err(|e| format!("{file}: {e}"))?;
    // The font file goes through the writer of the application's font export.
    written(out, save_atomic(Path::new(out), &write_font_file(&font)))
}
