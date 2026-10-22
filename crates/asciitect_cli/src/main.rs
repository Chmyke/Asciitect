//! Headless access to Asciitect: validate a project, render a frame to PNG, export a GIF or
//! the text of a frame, convert an outline font. Every export goes through the same functions
//! as the application, so a file made here is the file the application makes.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::process::ExitCode;

use asciitect_convert::{
    ConvertError, REFERENCE_NAME, Recipe, Settings, convert_to_layer, reference_input,
};
use asciitect_core::{Document, NO_CHARACTER, NewLayer};
use asciitect_io::{
    GifOptions, ImportError, ImportOptions, MAX_IMPORT_BYTES, export_gif, export_png, export_text,
    import_ttf, is_project_path, read_project, save_atomic, save_bytes_atomic, write_font_file,
    write_project,
};

const USAGE: &str = "usage:
  asciitect-cli check <file.asciitect>
  asciitect-cli render <file.asciitect> <out.png> [--frame N] [--scale N]
  asciitect-cli export-gif <file.asciitect> <out.gif> [--scale N] [--loop on|off]
  asciitect-cli export-text <file.asciitect> <out.txt> [--frame N]
  asciitect-cli import-font <font.ttf|font.otf> <out.asciifont> [--cell-w N] [--cell-h N] [--size PX] [--threshold N]
  asciitect-cli convert-reference <in.asciitect> <out.asciitect> [--seed N]
  asciitect-cli --help
defaults: render --frame 0 --scale 4; export-gif --scale 4 --loop on; export-text --frame 0;
  import-font --cell-w 8 --cell-h 16 --size 14 --threshold 128; convert-reference --seed 0
no command writes over the project it reads, and only convert-reference writes a project.";

/// The scale the PNG export of the application opens with.
const PNG_SCALE: u32 = 4;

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
            // The file is written: a standard output that cannot take the report (full, or
            // closed) does not undo it.
            let _ = writeln!(std::io::stdout(), "{message}");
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
        [command, file, out, options @ ..] if command == "convert-reference" => {
            convert_reference(file, out, options)
        }
        [flag] if flag == "--help" || flag == "-h" => Ok(USAGE.to_owned()),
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

/// Writing must never replace a project, as in the application, nor the file it reads; `what`
/// names that file in the message.
fn refuse_to_overwrite_input(file: &str, out: &str, what: &str) -> Result<(), String> {
    if is_project_path(Path::new(out)) {
        return Err(format!("{out}: refusing to overwrite a project"));
    }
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
/// whether it knows the name; an unknown name prints the usage, with or without a value.
fn each_option(
    options: &[String],
    mut apply: impl FnMut(&str, &str) -> Result<bool, String>,
) -> Result<(), String> {
    let mut options = options.iter();
    while let Some(option) = options.next() {
        match options.next() {
            Some(value) => {
                if !apply(option, value)? {
                    return Err(USAGE.to_owned());
                }
            }
            // Asked with an empty value only to learn whether the name is known.
            None => match apply(option, "") {
                Ok(false) => return Err(USAGE.to_owned()),
                _ => return Err(format!("{option} needs a value")),
            },
        }
    }
    Ok(())
}

/// The value of `option` as a whole number: digits that do not fit the setting are out of
/// range, not "not a number".
fn number<T: TryFrom<i128>>(option: &str, value: &str) -> Result<T, String> {
    let digits = value.strip_prefix(['+', '-']).unwrap_or(value);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{option}: `{value}` is not a number"));
    }
    value
        .parse::<i128>()
        .ok()
        .and_then(|wide| T::try_from(wide).ok())
        .ok_or_else(|| format!("{option}: `{value}` is out of range"))
}

/// The value of `option` as a decimal number.
fn decimal(option: &str, value: &str) -> Result<f32, String> {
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
    let mut scale = PNG_SCALE;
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
    let report = write(out, &export.bytes)?;
    // What the export dialog says beside its preview.
    Ok(if export.timing_adjusted {
        format!("{report} (timing adjusted to GIF's 10 ms steps, minimum 20 ms)")
    } else {
        report
    })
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
    let report = write(out, export.text.as_bytes())?;
    // What the export dialog says above its preview.
    Ok(match export.without_character {
        0 => report,
        n => format!("{report} ({n} cell(s) without a character, written as {NO_CHARACTER})"),
    })
}

/// The bytes of `path`, at most `limit + 1` of them: the one past the limit is how a caller
/// learns the file is too large, without the file ever being read in full into memory.
fn read_at_most(path: &str, limit: usize) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take((limit as u64).saturating_add(1))
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// The reference of a project converted to a new layer with the default settings, as the
/// workshop of the application does when it opens on the reference with nothing remembered and
/// Apply is pressed: the same engine, the same effort, the same area. The project is written,
/// with the layer, to `out`.
fn convert_reference(file: &str, out: &str, options: &[String]) -> Result<String, String> {
    let mut settings = Settings::default();
    each_option(options, |option, value| {
        match option {
            "--seed" => settings.seed = number(option, value)?,
            _ => return Ok(false),
        }
        Ok(true)
    })?;
    let doc = load(file)?;
    if matches!(
        (std::fs::canonicalize(file), std::fs::canonicalize(out)),
        (Ok(input), Ok(output)) if input == output
    ) {
        return Err(format!("{out}: refusing to overwrite the input project"));
    }
    let layer = reference_layer(&doc, settings).map_err(|e| e.to_string())?;
    let converted = doc.with_new_layer(&layer).map_err(|e| e.to_string())?;
    written(out, save_atomic(Path::new(out), &write_project(&converted)))
}

/// Why a reference could not be converted.
enum ReferenceError {
    NoReference,
    Convert(ConvertError),
}

impl std::fmt::Display for ReferenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoReference => f.write_str("the project has no reference image"),
            Self::Convert(error) => error.fmt(f),
        }
    }
}

/// The layer the default conversion of the reference of `doc` makes, with `settings`: the
/// reference is the one image, laid where it lies on the drawing, converted in every cell it
/// covers, in every frame of the drawing.
fn reference_layer(doc: &Document, settings: Settings) -> Result<NewLayer, ReferenceError> {
    let laid = reference_input(doc).ok_or(ReferenceError::NoReference)?;
    let recipe = Recipe {
        settings,
        ..Recipe::default()
    };
    convert_to_layer(
        doc,
        laid.frames,
        &laid.durations,
        laid.area,
        REFERENCE_NAME,
        &recipe,
    )
    .map_err(ReferenceError::Convert)
}

/// An outline font converted as the font panel of the application converts it, written as an
/// `.asciifont`.
fn font(file: &str, out: &str, options: &[String]) -> Result<String, String> {
    let mut settings = ImportOptions::default();
    each_option(options, |option, value| {
        match option {
            "--cell-w" => settings.cell_w = number(option, value)?,
            "--cell-h" => settings.cell_h = number(option, value)?,
            "--size" => settings.pixel_height = decimal(option, value)?,
            "--threshold" => settings.threshold = number(option, value)?,
            _ => return Ok(false),
        }
        Ok(true)
    })?;
    let bytes = read_at_most(file, MAX_IMPORT_BYTES).map_err(|e| format!("{file}: {e}"))?;
    refuse_to_overwrite_input(file, out, "font")?;
    let font = import_ttf(&bytes, settings).map_err(|e| match e {
        // The settings are at fault, not the font.
        ImportError::InvalidOptions => format!("import settings: {e}"),
        _ => format!("{file}: {e}"),
    })?;
    // The font file goes through the writer of the application's font export.
    written(out, save_atomic(Path::new(out), &write_font_file(&font)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_at_most_stops_one_byte_past_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hundred.bin");
        std::fs::write(&path, [7u8; 100]).unwrap();
        let path = path.to_str().unwrap();
        // Past the limit, one byte more than it is read: enough to tell the file is too large.
        assert_eq!(read_at_most(path, 10).unwrap(), [7u8; 11]);
        assert_eq!(read_at_most(path, 0).unwrap(), [7u8; 1]);
        // At or under it, the whole file is read.
        for limit in [99, 100, 101, 1_000_000] {
            assert_eq!(read_at_most(path, limit).unwrap(), [7u8; 100], "{limit}");
        }
        assert!(read_at_most(&format!("{path}.missing"), 10).is_err());
    }
}
