//! What the editor remembers from one launch to the next: the window, the display toggles,
//! the folder of the file dialogs, the export settings and those of the conversion workshop
//! (`convert-*`, written by `workshop::Remembered`) and of the filters (`filter-*`, written by
//! `filters::Kept`). Never anything of a document.

#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::path::PathBuf;
use std::time::Duration;

use asciitect_core::{
    BoxStyle, BrushTip, GradientSettings, GradientShape, MAX_SIZE, MIN_SIZE, RectShape, TextShape,
    TipShape, Tool,
};

use crate::animation::{DurationUnit, OnionSpan};
use crate::dialogs::{ExportFormat, ExportSettings};
pub use crate::layout::{DEFAULT_LAYERS_HEIGHT, DEFAULT_TIMELINE_HEIGHT};
use crate::shortcuts::{Action, Binding, Overrides};
use crate::workshop::{Remembered, chars_of, code_points};

/// Seconds without a change before the settings are stored: a window being dragged is not
/// stored sixty times a second.
pub const SETTLE_SECONDS: f64 = 1.0;

/// First line of the file. A newer version is read as if the file were absent, and never
/// written over.
const HEADER: &str = "asciitect-preferences 1"; // text-ok

/// The version that `HEADER` names.
const VERSION: u64 = 1;

/// Window size of a first launch, in points.
pub const DEFAULT_WINDOW_SIZE: [f32; 2] = [1240.0, 820.0];

/// Where the window was last seen, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowPlacement {
    pub size: [f32; 2],
    /// Recorded for a later, guarded restore; the launch does not apply it.
    pub position: Option<[f32; 2]>,
    pub maximized: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Preferences {
    pub window: Option<WindowPlacement>,
    pub grid: bool,
    pub transparency: bool,
    pub onion: bool,
    /// How many frames the onion skin shows before the current one, and after it.
    pub onion_before: u8,
    pub onion_after: u8,
    pub looping: bool,
    /// The height of the bottom band with the timeline open, and with it folded to the layers.
    pub timeline_height: f32,
    pub layers_height: f32,
    /// The tool of the right mouse button: never Select, Text, Reference or Move layer.
    pub right_tool: Tool,
    /// The tips of the pencil and of the eraser: an outline and a size.
    pub pencil_tip: BrushTip,
    pub eraser_tip: BrushTip,
    /// What the Rectangle button draws, the style of its boxes, and how thick Line, Rectangle
    /// and Ellipse draw.
    pub rect_shape: RectShape,
    pub box_style: BoxStyle,
    pub thickness: u8,
    /// The shape, the dither and the characters of the gradient.
    pub gradient: GradientSettings,
    /// What the Text button writes, the FIGlet font of its big letters (the stem of its file
    /// name, one of the list) and the character of its big pixels (`None` for the default).
    pub text_shape: TextShape,
    pub big_font: String,
    pub pixel_ink: Option<char>,
    /// Where the file dialogs open.
    pub last_dir: Option<PathBuf>,
    pub export_format: ExportFormat,
    pub export_scale: u32,
    pub export_loop: bool,
    /// The unit the timeline shows and takes durations in.
    pub duration_unit: DurationUnit,
    /// Where the conversion workshop opens: its last settings, locks, seed and glyph choices.
    pub convert: Remembered,
    /// The settings each filter was last left with (`filter-*`).
    pub filters: crate::filters::Kept,
    /// The code of the language of the interface, as stored: `None` until one is chosen or
    /// found, and kept as written when a later version wrote a code this one does not know.
    pub language: Option<String>,
    /// The actions whose keys the person changed (`shortcut <id> <key>|<other key>`).
    pub shortcuts: Overrides,
}

impl Default for Preferences {
    fn default() -> Self {
        let export = ExportSettings::default();
        Self {
            window: None,
            grid: false,
            transparency: false,
            onion: false,
            onion_before: OnionSpan::default().before,
            onion_after: OnionSpan::default().after,
            looping: true,
            timeline_height: DEFAULT_TIMELINE_HEIGHT,
            layers_height: DEFAULT_LAYERS_HEIGHT,
            right_tool: Tool::Eraser,
            pencil_tip: BrushTip::default(),
            eraser_tip: BrushTip::default(),
            rect_shape: RectShape::default(),
            box_style: BoxStyle::default(),
            thickness: MIN_SIZE,
            gradient: GradientSettings::default(),
            text_shape: TextShape::default(),
            big_font: crate::big_text::DEFAULT_FONT.to_owned(),
            pixel_ink: None,
            last_dir: None,
            export_format: export.format,
            export_scale: export.scale,
            export_loop: export.looping,
            duration_unit: DurationUnit::default(),
            convert: Remembered::default(),
            filters: crate::filters::Kept::default(),
            language: None,
            shortcuts: Overrides::default(),
        }
    }
}

impl Preferences {
    /// The file text: the header, then one `key value` line per setting.
    pub fn to_text(&self) -> String {
        let mut out = format!("{HEADER}\n");
        if let Some(window) = &self.window {
            out.push_str(&format!(
                "window-size {} {}\n", // text-ok
                window.size[0], window.size[1]
            ));
            if let Some([x, y]) = window.position {
                out.push_str(&format!("window-position {x} {y}\n")); // text-ok
            }
            out.push_str(&format!("window-maximized {}\n", flag(window.maximized))); // text-ok
        }
        out.push_str(&format!("grid {}\n", flag(self.grid))); // text-ok
        out.push_str(&format!("transparency {}\n", flag(self.transparency))); // text-ok
        out.push_str(&format!("onion {}\n", flag(self.onion))); // text-ok
        out.push_str(&format!("onion-before {}\n", self.onion_before)); // text-ok
        out.push_str(&format!("onion-after {}\n", self.onion_after)); // text-ok
        out.push_str(&format!("looping {}\n", flag(self.looping))); // text-ok
        out.push_str(&format!("timeline-height {}\n", self.timeline_height)); // text-ok
        out.push_str(&format!("layers-height {}\n", self.layers_height)); // text-ok
        out.push_str(&format!("right-tool {}\n", tool_name(self.right_tool))); // text-ok
        out.push_str(&format!("pencil-brush {}\n", tip_text(self.pencil_tip))); // text-ok
        out.push_str(&format!("eraser-brush {}\n", tip_text(self.eraser_tip))); // text-ok
        let shape = rect_shape_name(self.rect_shape);
        out.push_str(&format!("rect-shape {shape}\n")); // text-ok
        out.push_str(&format!("box-style {}\n", box_style_name(self.box_style))); // text-ok
        out.push_str(&format!("shape-thickness {}\n", self.thickness)); // text-ok
        let gradient = &self.gradient;
        let shape = gradient_shape_name(gradient.shape);
        out.push_str(&format!("gradient-shape {shape}\n")); // text-ok
        out.push_str(&format!("gradient-dither {}\n", gradient.dither)); // text-ok
        let chars: Vec<char> = gradient.chars.chars().collect();
        out.push_str(&format!("gradient-chars {}\n", code_points(&chars))); // text-ok
        let shape = text_shape_name(self.text_shape);
        out.push_str(&format!("text-shape {shape}\n")); // text-ok
        out.push_str(&format!("big-font {}\n", self.big_font)); // text-ok
        if let Some(ink) = self.pixel_ink {
            out.push_str(&format!("pixel-ink {}\n", code_points(&[ink]))); // text-ok
        }
        if let Some(dir) = &self.last_dir {
            out.push_str(&format!("last-dir {}\n", dir.display())); // text-ok
        }
        out.push_str(&format!(
            "export-format {}\n", // text-ok
            format_name(self.export_format)
        ));
        out.push_str(&format!("export-scale {}\n", self.export_scale)); // text-ok
        out.push_str(&format!("export-loop {}\n", flag(self.export_loop))); // text-ok
        let unit = unit_name(self.duration_unit);
        out.push_str(&format!("duration-unit {unit}\n")); // text-ok
        self.convert.write(&mut out);
        self.filters.write(&mut out);
        if let Some(code) = &self.language {
            out.push_str(&format!("language {code}\n")); // text-ok
        }
        for (action, slots) in &self.shortcuts.0 {
            let [first, second] = slots.map(|slot| slot.map_or("-".to_owned(), Binding::to_text)); // text-ok
            out.push_str(&format!("shortcut {} {first}|{second}\n", action.id())); // text-ok
        }
        out
    }

    /// The settings a file text holds. Whatever cannot be read keeps its default: a missing
    /// or newer header, an unknown key, a malformed or out-of-range value.
    pub fn from_text(text: &str) -> Self {
        let mut prefs = Self::default();
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut lines = text.lines().map(str::trim_end);
        if lines.next() != Some(HEADER) {
            return prefs;
        }
        let (mut size, mut position, mut maximized) = (None, None, false);
        for line in lines {
            let Some((key, value)) = line.split_once(' ') else {
                continue;
            };
            match key {
                "window-size" => size = pair(value),         // text-ok
                "window-position" => position = pair(value), // text-ok
                "window-maximized" => maximized = flag_of(value).unwrap_or(false), // text-ok
                "grid" => keep(&mut prefs.grid, flag_of(value)), // text-ok
                "transparency" => keep(&mut prefs.transparency, flag_of(value)), // text-ok
                "onion" => keep(&mut prefs.onion, flag_of(value)), // text-ok
                "onion-before" => keep(&mut prefs.onion_before, onion_count(value)), // text-ok
                "onion-after" => keep(&mut prefs.onion_after, onion_count(value)), // text-ok
                "looping" => keep(&mut prefs.looping, flag_of(value)), // text-ok
                "timeline-height" => keep(&mut prefs.timeline_height, height_of(value)), // text-ok
                "layers-height" => keep(&mut prefs.layers_height, height_of(value)), // text-ok
                "right-tool" => keep(&mut prefs.right_tool, tool_of(value)), // text-ok
                "pencil-brush" => keep(&mut prefs.pencil_tip, tip_of(value)), // text-ok
                "eraser-brush" => keep(&mut prefs.eraser_tip, tip_of(value)), // text-ok
                "rect-shape" => keep(&mut prefs.rect_shape, rect_shape_of(value)), // text-ok
                "box-style" => keep(&mut prefs.box_style, box_style_of(value)), // text-ok
                "shape-thickness" => keep(&mut prefs.thickness, size_of(value)), // text-ok
                "gradient-shape" => keep(&mut prefs.gradient.shape, gradient_shape_of(value)), // text-ok
                "gradient-dither" => keep(&mut prefs.gradient.dither, dither_of(value)), // text-ok
                "gradient-chars" => keep(&mut prefs.gradient.chars, ramp_of(value)),     // text-ok
                "text-shape" => keep(&mut prefs.text_shape, text_shape_of(value)),       // text-ok
                "big-font" => keep(&mut prefs.big_font, big_font_of(value)),             // text-ok
                "pixel-ink" => prefs.pixel_ink = pixel_ink_of(value),                    // text-ok
                "last-dir" if !value.is_empty() => prefs.last_dir = Some(PathBuf::from(value)), // text-ok
                "export-format" => keep(&mut prefs.export_format, format_of(value)), // text-ok
                "export-scale" => keep(&mut prefs.export_scale, scale_of(value)),    // text-ok
                "export-loop" => keep(&mut prefs.export_loop, flag_of(value)),       // text-ok
                "duration-unit" => keep(&mut prefs.duration_unit, unit_of(value)),   // text-ok
                key if key.starts_with("convert-") => prefs.convert.read(key, value), // text-ok
                key if key.starts_with("filter-") => prefs.filters.read(key, value), // text-ok
                "shortcut" => prefs.shortcuts.0.extend(shortcut_of(value)),          // text-ok
                // text-ok: a key of the file
                "language" if !value.trim().is_empty() => {
                    prefs.language = Some(value.trim().to_owned());
                }
                _ => {}
            }
        }
        if let Some(size) = size {
            let min = crate::layout::MIN_WINDOW;
            prefs.window = Some(WindowPlacement {
                size: [size[0].max(min[0]), size[1].max(min[1])],
                position,
                maximized,
            });
        }
        prefs
    }
}

/// Whether `text` starts with the header of a later version of the file: an older Asciitect
/// (an earlier installer put back) must leave it as it is.
fn from_a_newer_version(text: &str) -> bool {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let header = text.lines().next().unwrap_or("").trim_end();
    header
        .strip_prefix("asciitect-preferences ") // text-ok
        .and_then(|version| version.parse::<u64>().ok())
        .is_some_and(|version| version > VERSION)
}

/// The placement to remember after seeing the window. Minimized or maximized, the rects are
/// not the ones to come back to: the last normal placement stays, flagged maximized or not.
pub fn observe(
    last: Option<WindowPlacement>,
    minimized: bool,
    maximized: bool,
    size: Option<[f32; 2]>,
    position: Option<[f32; 2]>,
) -> Option<WindowPlacement> {
    if minimized {
        last
    } else if maximized {
        let normal = last.unwrap_or(WindowPlacement {
            size: DEFAULT_WINDOW_SIZE,
            position: None,
            maximized: true,
        });
        Some(WindowPlacement {
            maximized: true,
            ..normal
        })
    } else if let Some(size) = size {
        Some(WindowPlacement {
            size,
            position,
            maximized: false,
        })
    } else {
        last
    }
}

/// An action and its two keys from `<id> <key>|<other key>`, an empty slot written "-".
fn shortcut_of(value: &str) -> Option<(Action, [Option<Binding>; 2])> {
    let (id, keys) = value.split_once(' ')?;
    let (first, second) = keys.trim().split_once('|')?;
    let slot = |text: &str| match text {
        "-" => Some(None), // text-ok
        text => Binding::from_text(text).map(Some),
    };
    Some((Action::of_id(id)?, [slot(first)?, slot(second)?]))
}

/// Stores `value` when it was readable.
fn keep<T>(slot: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *slot = value;
    }
}

fn flag(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

/// A count of onion skin frames, within what the timeline offers.
fn onion_count(value: &str) -> Option<u8> {
    value.parse().ok().filter(|count| *count <= OnionSpan::MAX)
}

fn unit_name(unit: DurationUnit) -> &'static str {
    match unit {
        DurationUnit::Milliseconds => "ms", // text-ok: a value of the file
        DurationUnit::FramesPerSecond => "fps", // text-ok: a value of the file
    }
}

fn unit_of(value: &str) -> Option<DurationUnit> {
    match value {
        "ms" => Some(DurationUnit::Milliseconds), // text-ok: a value of the file
        "fps" => Some(DurationUnit::FramesPerSecond), // text-ok: a value of the file
        _ => None,
    }
}

fn flag_of(value: &str) -> Option<bool> {
    match value {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// A height that is not negative.
fn height_of(value: &str) -> Option<f32> {
    number(value).filter(|height| *height >= 0.0)
}

/// A whole export scale the renderer takes.
fn scale_of(value: &str) -> Option<u32> {
    value
        .parse()
        .ok()
        .filter(|scale| (1..=asciitect_render::MAX_SCALE).contains(scale))
}

/// A finite number.
fn number(value: &str) -> Option<f32> {
    value
        .parse::<f32>()
        .ok()
        .filter(|number| number.is_finite())
}

/// Two finite numbers separated by a space.
fn pair(value: &str) -> Option<[f32; 2]> {
    let (a, b) = value.split_once(' ')?;
    Some([number(a)?, number(b)?])
}

/// The file name of a right-click tool. Select, Text, Reference and Move layer cannot be one and are never
/// stored.
fn tool_name(tool: Tool) -> &'static str {
    match tool {
        Tool::Pencil => "pencil", // text-ok
        Tool::Eraser | Tool::Select | Tool::Text | Tool::Reference | Tool::MoveLayer => {
            "eraser" // text-ok
        }
        Tool::Rect => "rect",         // text-ok
        Tool::Ellipse => "ellipse",   // text-ok
        Tool::Fill => "fill",         // text-ok
        Tool::Gradient => "gradient", // text-ok
        Tool::Picker => "picker",     // text-ok
    }
}

/// The right-click tool a file name designates; anything else, Select, Text and Reference
/// included, none.
fn tool_of(value: &str) -> Option<Tool> {
    match value {
        "pencil" => Some(Tool::Pencil),     // text-ok
        "eraser" => Some(Tool::Eraser),     // text-ok
        "rect" => Some(Tool::Rect),         // text-ok
        "ellipse" => Some(Tool::Ellipse),   // text-ok
        "fill" => Some(Tool::Fill),         // text-ok
        "gradient" => Some(Tool::Gradient), // text-ok
        "picker" => Some(Tool::Picker),     // text-ok
        _ => None,
    }
}

/// The `shape size` text of a brush tip.
fn tip_text(tip: BrushTip) -> String {
    let shape = match tip.shape {
        TipShape::Round => "round",           // text-ok
        TipShape::Square => "square",         // text-ok
        TipShape::Horizontal => "horizontal", // text-ok
        TipShape::Vertical => "vertical",     // text-ok
    };
    format!("{shape} {}", tip.size)
}

/// The brush tip a `shape size` text designates. A size out of range is brought back into
/// range; an unknown shape or a missing or unreadable size designates none.
fn tip_of(value: &str) -> Option<BrushTip> {
    let (shape, size) = value.split_once(' ')?;
    let shape = match shape {
        "round" => TipShape::Round,           // text-ok
        "square" => TipShape::Square,         // text-ok
        "horizontal" => TipShape::Horizontal, // text-ok
        "vertical" => TipShape::Vertical,     // text-ok
        _ => return None,
    };
    Some(BrushTip::new(shape, size_of(size)?))
}

/// A size of a tip or a thickness, brought back into `MIN_SIZE..=MAX_SIZE`; none when it is not
/// a whole number.
fn size_of(value: &str) -> Option<u8> {
    let size = value.trim().parse::<i64>().ok()?;
    let size = size.clamp(i64::from(MIN_SIZE), i64::from(MAX_SIZE));
    u8::try_from(size).ok()
}

/// The file name of what the Rectangle button draws.
fn rect_shape_name(shape: RectShape) -> &'static str {
    match shape {
        RectShape::Plain => "plain", // text-ok
        RectShape::Box => "box",     // text-ok
    }
}

/// What the Rectangle button draws, from its file name; anything else, none.
fn rect_shape_of(value: &str) -> Option<RectShape> {
    match value {
        "plain" => Some(RectShape::Plain), // text-ok
        "box" => Some(RectShape::Box),     // text-ok
        _ => None,
    }
}

/// The file name of a box style.
fn box_style_name(style: BoxStyle) -> &'static str {
    match style {
        BoxStyle::Single => "single",   // text-ok
        BoxStyle::Double => "double",   // text-ok
        BoxStyle::Heavy => "heavy",     // text-ok
        BoxStyle::Rounded => "rounded", // text-ok
        BoxStyle::Ascii => "ascii",     // text-ok
    }
}

/// The box style a file name designates; anything else, none.
fn box_style_of(value: &str) -> Option<BoxStyle> {
    BoxStyle::ALL
        .into_iter()
        .find(|style| box_style_name(*style) == value)
}

/// The file name of a shape of gradient.
fn gradient_shape_name(shape: GradientShape) -> &'static str {
    match shape {
        GradientShape::Linear => "linear", // text-ok
        GradientShape::Radial => "radial", // text-ok
    }
}

/// The shape of gradient a file name designates; anything else, none.
fn gradient_shape_of(value: &str) -> Option<GradientShape> {
    GradientShape::ALL
        .into_iter()
        .find(|shape| gradient_shape_name(*shape) == value)
}

/// A dither strength, brought back into 0..=100; none when it is not a whole number.
fn dither_of(value: &str) -> Option<u8> {
    let dither = value.trim().parse::<i64>().ok()?;
    u8::try_from(dither.clamp(0, 100)).ok()
}

/// The characters of a ramp, written as their code points, cut to the most a ramp reads.
/// The file name of what the Text button writes.
fn text_shape_name(shape: TextShape) -> &'static str {
    match shape {
        TextShape::Cells => "cells",   // text-ok
        TextShape::Big => "big",       // text-ok
        TextShape::Pixels => "pixels", // text-ok
    }
}

/// What the Text button writes, from its file name; anything else, none.
fn text_shape_of(value: &str) -> Option<TextShape> {
    TextShape::ALL
        .into_iter()
        .find(|shape| text_shape_name(*shape) == value)
}

/// A FIGlet font of the list, by the stem of its file name; anything else, none.
fn big_font_of(value: &str) -> Option<String> {
    crate::big_text::font_index(value).map(|_| value.to_owned())
}

/// The one character of big pixels a code point gives; a space, which lights nothing, or
/// anything else, none.
fn pixel_ink_of(value: &str) -> Option<char> {
    match chars_of(value)?.as_slice() {
        [ch] if !ch.is_whitespace() && !ch.is_control() => Some(*ch),
        _ => None,
    }
}

fn ramp_of(value: &str) -> Option<String> {
    let chars = chars_of(value)?;
    Some(
        chars
            .into_iter()
            .take(asciitect_core::density::MAX_RAMP_CHARS)
            .collect(),
    )
}

fn format_name(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Png => "png",  // text-ok
        ExportFormat::Gif => "gif",  // text-ok
        ExportFormat::Text => "txt", // text-ok
    }
}

fn format_of(value: &str) -> Option<ExportFormat> {
    match value {
        "png" => Some(ExportFormat::Png),  // text-ok
        "gif" => Some(ExportFormat::Gif),  // text-ok
        "txt" => Some(ExportFormat::Text), // text-ok
        _ => None,
    }
}

/// Where the text of the settings is kept between launches: a file on the desktop, the page's
/// memory in the browser.
pub trait PreferencesStore {
    /// The stored text, when something readable is stored.
    fn read(&self) -> Option<String>;
    /// Keeps `text`. Returns false when it could not be kept.
    fn write(&self, text: &str) -> bool;
}

/// The preferences file of the desktop.
#[cfg(not(target_arch = "wasm32"))]
pub struct FileStore(PathBuf);

#[cfg(not(target_arch = "wasm32"))]
impl FileStore {
    /// A store that reads and writes the preferences file at `path`.
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl PreferencesStore for FileStore {
    /// A byte that is not UTF-8 spoils the line it is on, not the whole file.
    fn read(&self) -> Option<String> {
        let bytes = std::fs::read(&self.0).ok()?;
        Some(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn write(&self, text: &str) -> bool {
        write_text(&self.0, text).is_ok()
    }
}

/// The settings as the window last showed them, and the wait before they are stored once they
/// stop changing. It owns no disk: the store behind it is a file or the browser's memory.
pub struct Keeper {
    seen: Preferences,
    /// When the settings last changed, if they are not stored yet, in seconds of the interface
    /// clock.
    changed_at: Option<f64>,
    store: Option<Box<dyn PreferencesStore>>,
}

impl Keeper {
    /// Starts from `seen`, which is taken as already stored.
    pub fn new(seen: Preferences, store: Option<Box<dyn PreferencesStore>>) -> Self {
        Self {
            seen,
            changed_at: None,
            store,
        }
    }

    /// The settings last applied or stored, to compare the next ones with.
    pub fn seen(&self) -> &Preferences {
        &self.seen
    }

    /// Looks at the settings `current` at time `now`. They are stored a second after they last
    /// changed, and at once when `closing`, unless the store holds the settings of a newer
    /// version. A store that fails is tried again at the next change: nobody is interrupted
    /// for a convenience. Returns how long to wait before looking again while a change is
    /// waiting to be stored.
    pub fn note(&mut self, now: f64, current: Preferences, closing: bool) -> Option<Duration> {
        if current != self.seen {
            self.seen = current;
            self.changed_at = Some(now);
        }
        let changed_at = self.changed_at?;
        if now - changed_at < SETTLE_SECONDS && !closing {
            return Some(Duration::from_secs_f64(SETTLE_SECONDS));
        }
        self.changed_at = None;
        if let Some(store) = &self.store
            && !store.read().is_some_and(|text| from_a_newer_version(&text))
        {
            store.write(&self.seen.to_text());
        }
        None
    }
}

/// The preferences file of this user, next to the recovery folder.
#[cfg(not(target_arch = "wasm32"))]
pub fn file() -> Option<PathBuf> {
    file_in(|name| std::env::var(name).ok())
}

/// The preferences file for an environment, so tests can give their own.
#[cfg(not(target_arch = "wasm32"))]
fn file_in(var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    crate::recovery::data_dir(var).map(|dir| dir.join("preferences.txt")) // text-ok
}

/// The settings stored at `path`; the defaults when there is no readable file.
#[cfg(not(target_arch = "wasm32"))]
pub fn load(path: &Path) -> Preferences {
    FileStore::new(path.to_owned())
        .read()
        .map(|text| Preferences::from_text(&text))
        .unwrap_or_default()
}

/// Stores `prefs` at `path` through a temporary file, creating the folder if needed; refuses
/// to write over the settings of a newer version.
#[cfg(not(target_arch = "wasm32"))]
pub fn store(path: &Path, prefs: &Preferences) -> std::io::Result<()> {
    let stored = FileStore::new(path.to_owned()).read();
    if stored.is_some_and(|text| from_a_newer_version(&text)) {
        return Err(std::io::Error::other(
            asciitect_text::FileText::SettingsFromNewerVersion.to_string(),
        ));
    }
    write_text(path, &prefs.to_text())
}

/// Writes `text` at `path` through a temporary file, creating the folder if needed.
#[cfg(not(target_arch = "wasm32"))]
fn write_text(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    asciitect_io::save_atomic(path, text)
}

#[cfg(test)]
mod tests {
    use asciitect_convert::{ColourSource, Locks, Method, Settings};

    use super::*;

    fn remembered() -> Preferences {
        Preferences {
            window: Some(WindowPlacement {
                size: [1000.0, 700.0],
                position: Some([-1900.0, 40.0]),
                maximized: false,
            }),
            grid: true,
            transparency: true,
            onion: true,
            onion_before: 2,
            onion_after: 3,
            looping: false,
            timeline_height: 260.5,
            layers_height: 95.5,
            right_tool: Tool::Fill,
            pencil_tip: BrushTip::new(TipShape::Vertical, 7),
            eraser_tip: BrushTip::new(TipShape::Square, 20),
            rect_shape: RectShape::Box,
            box_style: BoxStyle::Rounded,
            thickness: 4,
            gradient: GradientSettings {
                shape: GradientShape::Radial,
                dither: 40,
                chars: " .#".to_owned(),
            },
            text_shape: TextShape::Pixels,
            big_font: "slant".to_owned(),
            pixel_ink: Some('@'),
            last_dir: Some(PathBuf::from("C:/My drawings/ascii art")),
            export_format: ExportFormat::Gif,
            export_scale: 2,
            export_loop: false,
            duration_unit: DurationUnit::FramesPerSecond,
            convert: Remembered {
                settings: Settings {
                    method: Method::Density,
                    brightness: -20,
                    contrast: 35,
                    gamma: 14,
                    sharpen: 60,
                    texture: 80,
                    colours: ColourSource::Drawing,
                    dither: 45,
                    variants: 12,
                    edge_threshold: 25,
                    seed: 4_000_000_000,
                },
                locks: Locks {
                    method: true,
                    image: false,
                    colours: true,
                    dither: false,
                },
                count: 24,
                banned: vec!['A', ' '],
                favourite: vec!['█'],
                ramp: Some(vec![' ', '.', ':', '#']),
            },
            filters: {
                let mut kept = crate::filters::Kept::default();
                kept.read("filter-hue", "-30 0 0 1"); // text-ok: a line of the file
                kept
            },
            language: Some("fr".to_owned()),
            shortcuts: Overrides::default(),
        }
    }

    const REMEMBERED: &str = "asciitect-preferences 1\n\
        window-size 1000 700\n\
        window-position -1900 40\n\
        window-maximized 0\n\
        grid 1\n\
        transparency 1\n\
        onion 1\n\
        onion-before 2\n\
        onion-after 3\n\
        looping 0\n\
        timeline-height 260.5\n\
        layers-height 95.5\n\
        right-tool fill\n\
        pencil-brush vertical 7\n\
        eraser-brush square 20\n\
        rect-shape box\n\
        box-style rounded\n\
        shape-thickness 4\n\
        gradient-shape radial\n\
        gradient-dither 40\n\
        gradient-chars 20 2e 23\n\
        text-shape pixels\n\
        big-font slant\n\
        pixel-ink 40\n\
        last-dir C:/My drawings/ascii art\n\
        export-format gif\n\
        export-scale 2\n\
        export-loop 0\n\
        duration-unit fps\n\
        convert-method density\n\
        convert-edge-threshold 25\n\
        convert-brightness -20\n\
        convert-contrast 35\n\
        convert-gamma 14\n\
        convert-sharpen 60\n\
        convert-texture 80\n\
        convert-colours drawing\n\
        convert-count 24\n\
        convert-dither 45\n\
        convert-variants 12\n\
        convert-seed 4000000000\n\
        convert-lock-method 1\n\
        convert-lock-image 0\n\
        convert-lock-colours 1\n\
        convert-lock-dither 0\n\
        convert-banned 41 20\n\
        convert-favourite 2588\n\
        convert-ramp 20 2e 3a 23\n\
        filter-hue -30 0 0 1\n\
        language fr\n";

    #[test]
    fn an_onion_span_out_of_bounds_or_missing_gives_one_and_one() {
        for text in [
            "asciitect-preferences 1\nonion 1\n",
            "asciitect-preferences 1\nonion-before 9\nonion-after x\n",
            "asciitect-preferences 1\nonion-before -1\nonion-after 6\n",
        ] {
            let prefs = Preferences::from_text(text);
            assert_eq!((prefs.onion_before, prefs.onion_after), (1, 1), "{text}");
        }
    }

    #[test]
    fn writes_the_documented_text() {
        assert_eq!(remembered().to_text(), REMEMBERED);
    }

    #[test]
    fn reads_what_it_writes() {
        assert_eq!(Preferences::from_text(REMEMBERED), remembered());
        let defaults = Preferences::default();
        assert_eq!(Preferences::from_text(&defaults.to_text()), defaults);
    }

    #[test]
    fn a_maximized_window_keeps_its_normal_size_and_position() {
        let mut prefs = remembered();
        prefs.window.as_mut().unwrap().maximized = true;
        assert_eq!(Preferences::from_text(&prefs.to_text()), prefs);
    }

    #[test]
    fn an_unreadable_file_gives_the_defaults() {
        for text in [
            "",
            "garbage\ngrid 1\n",
            "asciitect-preferences 2\ngrid 1\n",
            "asciifont 1\n",
        ] {
            assert_eq!(
                Preferences::from_text(text),
                Preferences::default(),
                "{text:?}"
            );
        }
    }

    #[test]
    fn a_tip_size_out_of_range_is_brought_back_and_a_broken_tip_line_keeps_the_default() {
        let tips = |lines: &str| {
            let prefs = Preferences::from_text(&format!("asciitect-preferences 1\n{lines}"));
            (prefs.pencil_tip, prefs.eraser_tip)
        };
        let default = BrushTip::default();
        let round = |size| BrushTip::new(TipShape::Round, size);
        assert_eq!(tips("pencil-brush round 99\n").0, round(20));
        assert_eq!(tips("pencil-brush round 99999999999\n").0, round(20));
        assert_eq!(tips("pencil-brush round 0\n").0, round(1));
        assert_eq!(
            tips("eraser-brush horizontal -4\n").1,
            BrushTip::new(TipShape::Horizontal, 1)
        );
        assert_eq!(tips("eraser-brush blob 3\n").1, default);
        assert_eq!(tips("eraser-brush square\n").1, default);
        assert_eq!(tips("eraser-brush square x\n").1, default);
        assert_eq!(tips("pencil-brush\n"), (default, default));
        assert_eq!(tips(""), (default, default));
    }

    #[test]
    fn an_unknown_text_variant_figlet_font_or_pixel_character_keeps_the_default() {
        let read = |lines: &str| {
            let prefs = Preferences::from_text(&format!("asciitect-preferences 1\n{lines}"));
            (prefs.text_shape, prefs.big_font, prefs.pixel_ink)
        };
        let default = (TextShape::Cells, "standard".to_owned(), None);
        assert_eq!(read(""), default);
        assert_eq!(read("text-shape big\n").0, TextShape::Big);
        assert_eq!(read("text-shape huge\n").0, TextShape::Cells);
        assert_eq!(read("big-font banner\n").1, "banner");
        assert_eq!(
            read("big-font doom\n").1,
            "standard",
            "not a font of the list"
        );
        assert_eq!(read("pixel-ink 2588\n").2, Some('█'));
        assert_eq!(read("pixel-ink 20 23\n").2, None, "one character only");
        assert_eq!(read("pixel-ink 110000\n").2, None);
        assert_eq!(read("pixel-ink 20\n").2, None, "a space lights nothing");
    }

    #[test]
    fn a_thickness_out_of_range_is_brought_back_and_an_unknown_style_or_shape_keeps_the_default() {
        let read = |lines: &str| {
            let prefs = Preferences::from_text(&format!("asciitect-preferences 1\n{lines}"));
            (prefs.thickness, prefs.box_style, prefs.rect_shape)
        };
        assert_eq!(read("shape-thickness 0\n").0, 1);
        assert_eq!(read("shape-thickness 99\n").0, 20);
        assert_eq!(read("shape-thickness -3\n").0, 1);
        assert_eq!(read("shape-thickness 7\n").0, 7);
        assert_eq!(read("shape-thickness thick\n").0, 1);
        assert_eq!(read("box-style dashed\n").1, BoxStyle::Single);
        assert_eq!(read("box-style heavy\n").1, BoxStyle::Heavy);
        assert_eq!(read("rect-shape round\n").2, RectShape::Plain);
        assert_eq!(read(""), (1, BoxStyle::Single, RectShape::Plain));
    }

    #[test]
    fn a_dither_out_of_range_is_brought_back_and_a_bad_shape_or_ramp_keeps_the_default() {
        let read = |lines: &str| {
            Preferences::from_text(&format!("asciitect-preferences 1\n{lines}")).gradient
        };
        let default = GradientSettings::default();
        assert_eq!(read("gradient-dither 250\n").dither, 100);
        assert_eq!(read("gradient-dither -4\n").dither, 0);
        assert_eq!(read("gradient-dither 37\n").dither, 37);
        assert_eq!(read("gradient-dither much\n").dither, 100);
        assert_eq!(read("gradient-shape spiral\n").shape, GradientShape::Linear);
        assert_eq!(read("gradient-shape radial\n").shape, GradientShape::Radial);
        // The spaces of a ramp are kept, at its start and at its end.
        assert_eq!(read("gradient-chars 20 40 20\n").chars, " @ ");
        assert_eq!(read("gradient-chars 20 zz\n").chars, default.chars);
        assert_eq!(read("gradient-chars 110000\n").chars, default.chars);
        let long: String = (0..100).map(|_| "40 ").collect();
        assert_eq!(
            read(&format!("gradient-chars {}\n", long.trim_end()))
                .chars
                .chars()
                .count(),
            64
        );
        assert_eq!(read(""), default);
    }

    #[test]
    fn unknown_keys_and_bad_values_keep_the_defaults() {
        let text = "asciitect-preferences 1\n\
            colour 3\n\
            grid maybe\n\
            onion\n\
            export-scale 0\n\
            export-scale 999\n\
            export-scale three\n\
            timeline-height -5\n\
            timeline-height NaN\n\
            right-tool select\n\
            right-tool text\n\
            right-tool reference\n\
            right-tool brush\n\
            pencil-brush blob 3\n\
            eraser-brush square\n\
            pencil-brush round three\n\
            export-format bmp\n\
            window-size 10 abc\n\
            window-position 5 5\n\
            last-dir \n\
            convert-method blobs\n\
            convert-edge-threshold 101\n\
            convert-brightness -101\n\
            convert-contrast 7.5\n\
            convert-gamma 1\n\
            convert-gamma 51\n\
            convert-sharpen -1\n\
            convert-texture\n\
            convert-colours rainbow\n\
            convert-count 1\n\
            convert-count 65\n\
            convert-dither 300\n\
            convert-variants x\n\
            convert-seed -1\n\
            convert-seed 4294967296\n\
            convert-lock-method yes\n\
            convert-lock-image 2\n\
            convert-banned 41 zz\n\
            convert-favourite d800\n\
            convert-ramp 110000\n\
            convert-rules 1 2\n";
        assert_eq!(Preferences::from_text(text), Preferences::default());
    }

    #[test]
    fn the_conversion_settings_come_back_whatever_the_order_of_their_lines() {
        // The count before or after the source of the colours: From image takes it either way.
        for text in [
            "asciitect-preferences 1\nconvert-colours image\nconvert-count 40\n",
            "asciitect-preferences 1\nconvert-count 40\nconvert-colours image\n",
        ] {
            let convert = Preferences::from_text(text).convert;
            assert_eq!(convert.settings.colours, ColourSource::FromImage(40));
            assert_eq!(convert.count, 40);
        }
        // Each line on its own: a wrong one keeps its default, the others are read.
        let text =
            "asciitect-preferences 1\nconvert-seed 12\nconvert-dither 900\nconvert-variants 7\n";
        let convert = Preferences::from_text(text).convert;
        assert_eq!(convert.settings.seed, 12);
        assert_eq!(convert.settings.dither, Settings::default().dither);
        assert_eq!(convert.settings.variants, 7);
    }

    #[test]
    fn the_conversion_defaults_are_those_of_the_command_line() {
        let convert = Preferences::default().convert;
        assert_eq!(convert.settings, Settings::default());
        assert_eq!(convert.locks, Locks::default());
        assert!(convert.banned.is_empty() && convert.favourite.is_empty());
        assert_eq!(convert.ramp, None);
        assert_eq!(
            Preferences::from_text(&Preferences::default().to_text()).convert,
            convert
        );
    }

    #[test]
    fn the_export_scale_bounds_are_kept_and_keys_come_in_any_order() {
        for (scale, kept) in [(1, 1), (64, 64), (65, Preferences::default().export_scale)] {
            let text = format!("asciitect-preferences 1\nexport-scale {scale}\ngrid 1\n");
            let prefs = Preferences::from_text(&text);
            assert_eq!(prefs.export_scale, kept, "{scale}");
            assert!(prefs.grid);
        }
        let mut lines: Vec<&str> = REMEMBERED.lines().collect();
        let header = lines.remove(0);
        lines.reverse();
        let shuffled = format!("{header}\n{}\n", lines.join("\n"));
        assert_eq!(Preferences::from_text(&shuffled), remembered());
    }

    #[test]
    fn accepts_windows_line_endings_and_a_bom() {
        let windows = format!("\u{feff}{}", REMEMBERED.replace('\n', "\r\n"));
        assert_eq!(Preferences::from_text(&windows), remembered());
    }

    #[test]
    fn a_window_smaller_than_the_minimum_grows_to_it() {
        let text = "asciitect-preferences 1\nwindow-size 200 100\n";
        let window = Preferences::from_text(text).window.unwrap();
        assert_eq!(window.size, crate::layout::MIN_WINDOW);
        assert_eq!(window.position, None);
        assert!(!window.maximized);
    }

    #[test]
    fn a_position_without_a_size_places_nothing() {
        let text = "asciitect-preferences 1\nwindow-position 10 10\nwindow-maximized 1\n";
        assert_eq!(Preferences::from_text(text).window, None);
    }

    #[test]
    fn a_maximized_or_minimized_window_keeps_the_last_normal_placement() {
        let normal = WindowPlacement {
            size: [1000.0, 700.0],
            position: Some([20.0, 30.0]),
            maximized: false,
        };
        let screen = (Some([2560.0, 1400.0]), Some([0.0, 0.0]));
        assert_eq!(
            observe(Some(normal), false, true, screen.0, screen.1),
            Some(WindowPlacement {
                maximized: true,
                ..normal
            }),
            "maximized: the screen-sized rects are not the ones to come back to"
        );
        assert_eq!(
            observe(Some(normal), true, false, Some([0.0, 0.0]), None),
            Some(normal),
            "minimized: nothing changes"
        );
        assert_eq!(
            observe(None, false, true, screen.0, screen.1),
            Some(WindowPlacement {
                size: DEFAULT_WINDOW_SIZE,
                position: None,
                maximized: true,
            }),
            "maximized since the first launch: the default size, once restored"
        );
        assert_eq!(
            observe(
                Some(normal),
                false,
                false,
                Some([900.0, 600.0]),
                Some([5.0, 6.0])
            ),
            Some(WindowPlacement {
                size: [900.0, 600.0],
                position: Some([5.0, 6.0]),
                maximized: false,
            }),
            "a normal window is remembered as seen"
        );
        assert_eq!(
            observe(Some(normal), false, false, None, None),
            Some(normal),
            "nothing seen yet"
        );
        assert_eq!(observe(None, false, false, None, None), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_missing_file_gives_the_defaults_and_a_stored_one_comes_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("deeper").join("preferences.txt");
        assert_eq!(load(&path), Preferences::default());
        store(&path, &remembered()).unwrap();
        assert_eq!(load(&path), remembered());
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(HEADER), "no BOM, documented header");
        assert!(!text.contains('\r'));
        let leftovers: Vec<_> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(leftovers, ["preferences.txt"], "no temporary file remains");
        let newer = "asciitect-preferences 2\ngrid 1\n";
        std::fs::write(&path, newer).unwrap();
        assert!(store(&path, &remembered()).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), newer);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_file_lives_in_the_data_folder_next_to_recovery() {
        let file = file_in(|name| match name {
            "APPDATA" => Some("C:/Users/someone/AppData/Roaming".into()),
            "HOME" => Some("/home/someone".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(file.file_name().unwrap(), "preferences.txt");
        let recovery = crate::recovery::data_dir(|name| match name {
            "APPDATA" => Some("C:/Users/someone/AppData/Roaming".into()),
            "HOME" => Some("/home/someone".into()),
            _ => None,
        })
        .unwrap()
        .join("recovery");
        assert_eq!(file.parent(), recovery.parent());
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn this_users_file_sits_next_to_this_users_recovery_folder() {
        let folder_of = |path: PathBuf| path.parent().map(Path::to_path_buf);
        assert_eq!(
            file().and_then(folder_of),
            crate::recovery::recovery_dir().and_then(folder_of)
        );
        if let Some(file) = file() {
            assert_eq!(file.file_name().unwrap(), "preferences.txt");
        }
    }

    /// A store in memory: every write it was asked for, and whether it takes them.
    struct Memory {
        asked: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
        refuses: bool,
        stored: Option<String>,
    }

    impl PreferencesStore for Memory {
        fn read(&self) -> Option<String> {
            self.stored.clone()
        }

        fn write(&self, text: &str) -> bool {
            self.asked.borrow_mut().push(text.to_owned());
            !self.refuses
        }
    }

    fn keeper_with_memory(refuses: bool) -> (Keeper, std::rc::Rc<std::cell::RefCell<Vec<String>>>) {
        let asked = std::rc::Rc::default();
        let store = Memory {
            asked: std::rc::Rc::clone(&asked),
            refuses,
            stored: None,
        };
        (
            Keeper::new(Preferences::default(), Some(Box::new(store))),
            asked,
        )
    }

    fn with_grid(grid: bool) -> Preferences {
        Preferences {
            grid,
            ..Preferences::default()
        }
    }

    #[test]
    fn settings_that_do_not_change_are_never_stored() {
        let (mut keeper, asked) = keeper_with_memory(false);
        for now in [0.0, 1.0, 50.0] {
            assert_eq!(keeper.note(now, Preferences::default(), false), None);
        }
        assert!(asked.borrow().is_empty());
        assert_eq!(keeper.seen(), &Preferences::default());
    }

    #[test]
    fn a_change_is_stored_a_second_after_the_last_change_and_not_before() {
        let (mut keeper, asked) = keeper_with_memory(false);
        let wait = Some(Duration::from_secs_f64(SETTLE_SECONDS));
        assert_eq!(keeper.note(10.0, with_grid(true), false), wait);
        // Another change restarts the wait: it counts from this one, not from the first.
        let moved = Preferences {
            timeline_height: 300.0,
            ..with_grid(true)
        };
        assert_eq!(keeper.note(10.9, moved.clone(), false), wait);
        assert_eq!(keeper.note(11.5, moved.clone(), false), wait);
        assert!(asked.borrow().is_empty(), "0.6 s after the last change");
        assert_eq!(keeper.note(11.9, moved.clone(), false), None);
        assert_eq!(*asked.borrow(), [moved.to_text()]);
        // Stored once: nothing more is written while the settings stay as they are.
        assert_eq!(keeper.note(30.0, moved, false), None);
        assert_eq!(asked.borrow().len(), 1);
    }

    #[test]
    fn closing_stores_a_waiting_change_at_once() {
        let (mut keeper, asked) = keeper_with_memory(false);
        assert_eq!(keeper.note(5.0, with_grid(true), true), None);
        assert_eq!(*asked.borrow(), [with_grid(true).to_text()]);
    }

    #[test]
    fn a_refused_write_is_tried_again_at_the_next_change_and_not_before() {
        let (mut keeper, asked) = keeper_with_memory(true);
        keeper.note(0.0, with_grid(true), false);
        assert_eq!(keeper.note(2.0, with_grid(true), false), None);
        assert_eq!(asked.borrow().len(), 1, "tried once");
        assert_eq!(keeper.note(9.0, with_grid(true), false), None);
        assert_eq!(asked.borrow().len(), 1, "not tried again with nothing new");
        keeper.note(10.0, with_grid(false), false);
        keeper.note(12.0, with_grid(false), false);
        assert_eq!(asked.borrow().len(), 2, "tried again after a new change");
    }

    #[test]
    fn the_header_names_the_version() {
        assert_eq!(HEADER, format!("asciitect-preferences {VERSION}"));
    }

    #[test]
    fn the_settings_of_a_newer_version_are_never_written_over() {
        for (stored, written) in [
            ("asciitect-preferences 2\ngrid off\n", false),
            ("\u{feff}asciitect-preferences 10\r\n", false),
            ("asciitect-preferences 1\ngrid off\n", true),
            ("asciitect-preferences 0\n", true),
            ("asciitect-preferences two\n", true),
            ("something else\n", true),
            ("", true),
        ] {
            let asked = std::rc::Rc::default();
            let store = Memory {
                asked: std::rc::Rc::clone(&asked),
                refuses: false,
                stored: Some(stored.to_owned()),
            };
            let mut keeper = Keeper::new(Preferences::default(), Some(Box::new(store)));
            keeper.note(0.0, with_grid(true), true);
            assert_eq!(asked.borrow().len(), usize::from(written), "{stored:?}");
            assert_eq!(
                keeper.seen(),
                &with_grid(true),
                "the window still shows the change"
            );
        }
    }

    #[test]
    fn without_a_store_a_change_waits_its_second_and_then_is_forgotten() {
        let mut keeper = Keeper::new(Preferences::default(), None);
        assert!(keeper.note(0.0, with_grid(true), false).is_some());
        assert_eq!(keeper.note(2.0, with_grid(true), false), None);
        assert_eq!(keeper.note(3.0, with_grid(true), false), None);
        assert_eq!(keeper.seen(), &with_grid(true));
    }

    #[test]
    fn the_default_export_settings_are_those_of_the_export_dialog() {
        let defaults = Preferences::default();
        let dialog = ExportSettings::default();
        assert_eq!(defaults.export_format, dialog.format);
        assert_eq!(defaults.export_scale, dialog.scale);
        assert_eq!(defaults.export_loop, dialog.looping);
        assert_eq!(
            defaults.to_text(),
            "asciitect-preferences 1\n\
             grid 0\n\
             transparency 0\n\
             onion 0\n\
             onion-before 1\n\
             onion-after 1\n\
             looping 1\n\
             timeline-height 210\n\
             layers-height 112\n\
             right-tool eraser\n\
             pencil-brush round 1\n\
             eraser-brush round 1\n\
             rect-shape plain\n\
             box-style single\n\
             shape-thickness 1\n\
             gradient-shape linear\n\
             gradient-dither 100\n\
             gradient-chars 20 2e 3a 2d 3d 2b 2a 23 25 40\n\
             text-shape cells\n\
             big-font standard\n\
             export-format png\n\
             export-scale 4\n\
             export-loop 1\n\
             duration-unit ms\n\
             convert-method shape\n\
             convert-edge-threshold 30\n\
             convert-brightness 0\n\
             convert-contrast 0\n\
             convert-gamma 10\n\
             convert-sharpen 0\n\
             convert-texture 50\n\
             convert-colours image\n\
             convert-count 16\n\
             convert-dither 0\n\
             convert-variants 0\n\
             convert-seed 0\n\
             convert-lock-method 0\n\
             convert-lock-image 0\n\
             convert-lock-colours 0\n\
             convert-lock-dither 0\n",
            "the file text of the defaults has not moved"
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_file_store_creates_its_folder_and_says_when_it_cannot_write() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("deeper").join("preferences.txt");
        let store = FileStore::new(path.clone());
        assert_eq!(store.read(), None);
        assert!(store.write("text\n"));
        assert_eq!(store.read().as_deref(), Some("text\n"));
        let under_a_file = FileStore::new(path.join("nothing.txt"));
        assert!(!under_a_file.write("text\n"));
        assert_eq!(under_a_file.read(), None);
    }

    fn shortcut_prefs() -> Preferences {
        use crate::shortcuts::{Action, Binding};
        use eframe::egui::Key;
        Preferences {
            shortcuts: Overrides(vec![
                (
                    Action::ToggleGrid,
                    [
                        Some(Binding::Key {
                            key: Key::F9,
                            command: false,
                            shift: false,
                        }),
                        None,
                    ],
                ),
                (
                    Action::Redo,
                    [
                        None,
                        Some(Binding::Key {
                            key: Key::Z,
                            command: true,
                            shift: true,
                        }),
                    ],
                ),
            ]),
            ..Preferences::default()
        }
    }

    #[test]
    fn shortcut_lines_round_trip() {
        let prefs = shortcut_prefs();
        let text = prefs.to_text();
        assert!(text.contains("shortcut toggle-grid f9|-\n"), "{text}");
        assert!(text.contains("shortcut redo -|ctrl+shift+z\n"), "{text}");
        assert_eq!(Preferences::from_text(&text), prefs);
    }

    #[test]
    fn bar_and_space_signs_survive_the_file() {
        use crate::shortcuts::{Action, Binding};
        for sign in ['|', ' '] {
            for slots in [
                [Some(Binding::Char(sign)), None],
                [None, Some(Binding::Char(sign))],
                [Some(Binding::Char(sign)), Some(Binding::Char('#'))],
            ] {
                let prefs = Preferences {
                    shortcuts: Overrides(vec![(Action::ToggleGrid, slots)]),
                    ..Preferences::default()
                };
                let text = prefs.to_text();
                assert_eq!(Preferences::from_text(&text), prefs, "{text:?}");
            }
        }
        let ambiguous = "asciitect-preferences 1
shortcut toggle-grid f9|f8|f7
";
        assert!(Preferences::from_text(ambiguous).shortcuts.0.is_empty());
    }

    #[test]
    fn bad_shortcut_lines_are_ignored() {
        use crate::shortcuts::{self, Action};
        let text = "asciitect-preferences 1\n\
            shortcut nope f9|-\n\
            shortcut redo ??|-\n\
            shortcut redo f9\n\
            shortcut fill b|-\n";
        let prefs = Preferences::from_text(text);
        // Only the lines that parse are kept; the one that takes a held key is dropped by apply.
        assert_eq!(prefs.shortcuts.0.len(), 1);
        shortcuts::apply(&prefs.shortcuts);
        assert_eq!(Action::Fill.keys(), Action::Fill.default_keys());
        assert_eq!(Action::Pencil.keys(), Action::Pencil.default_keys());
        shortcuts::reset_bindings();
    }

    #[test]
    fn a_file_without_shortcuts_gives_the_defaults() {
        use crate::shortcuts;
        let prefs = Preferences::from_text("asciitect-preferences 1\ngrid 1\n");
        assert_eq!(prefs.shortcuts, Overrides::default());
        shortcuts::apply(&prefs.shortcuts);
        assert!(shortcuts::overrides().0.is_empty());
        assert_eq!(Preferences::default().shortcuts, Overrides::default());
    }

    #[test]
    fn the_animation_tab_of_an_older_file_is_read_as_nothing() {
        // The right column has no tab since 0.1.14: the line of an older file changes nothing.
        let text = "asciitect-preferences 1\nanimation-tab 1\ngrid 1\n"; // text-ok
        let expected = Preferences {
            grid: true,
            ..Preferences::default()
        };
        assert_eq!(Preferences::from_text(text), expected);
    }
}
