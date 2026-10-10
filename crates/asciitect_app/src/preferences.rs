//! What the editor remembers from one launch to the next: the window, the display toggles,
//! the folder of the file dialogs and the export settings. Never anything of a document.

#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;
use std::path::PathBuf;

use crate::dialogs::ExportFormat;

/// First line of the file. A newer version is read as if the file were absent.
const HEADER: &str = "asciitect-preferences 1";

/// Window size of a first launch, in points.
pub const DEFAULT_WINDOW_SIZE: [f32; 2] = [1240.0, 820.0];

/// Height the timeline starts with, in points.
pub const DEFAULT_TIMELINE_HEIGHT: f32 = 210.0;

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
    pub looping: bool,
    /// The right panel shows Animation rather than Typographer.
    pub animation_tab: bool,
    pub timeline_height: f32,
    /// Where the file dialogs open.
    pub last_dir: Option<PathBuf>,
    pub export_format: ExportFormat,
    pub export_scale: u32,
    pub export_loop: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            window: None,
            grid: false,
            transparency: false,
            onion: false,
            looping: true,
            animation_tab: false,
            timeline_height: DEFAULT_TIMELINE_HEIGHT,
            last_dir: None,
            export_format: ExportFormat::Png,
            export_scale: 4,
            export_loop: true,
        }
    }
}

impl Preferences {
    /// The file text: the header, then one `key value` line per setting.
    pub fn to_text(&self) -> String {
        let mut out = format!("{HEADER}\n");
        if let Some(window) = &self.window {
            out.push_str(&format!(
                "window-size {} {}\n",
                window.size[0], window.size[1]
            ));
            if let Some([x, y]) = window.position {
                out.push_str(&format!("window-position {x} {y}\n"));
            }
            out.push_str(&format!("window-maximized {}\n", flag(window.maximized)));
        }
        out.push_str(&format!("grid {}\n", flag(self.grid)));
        out.push_str(&format!("transparency {}\n", flag(self.transparency)));
        out.push_str(&format!("onion {}\n", flag(self.onion)));
        out.push_str(&format!("looping {}\n", flag(self.looping)));
        out.push_str(&format!("animation-tab {}\n", flag(self.animation_tab)));
        out.push_str(&format!("timeline-height {}\n", self.timeline_height));
        if let Some(dir) = &self.last_dir {
            out.push_str(&format!("last-dir {}\n", dir.display()));
        }
        out.push_str(&format!(
            "export-format {}\n",
            format_name(self.export_format)
        ));
        out.push_str(&format!("export-scale {}\n", self.export_scale));
        out.push_str(&format!("export-loop {}\n", flag(self.export_loop)));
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
                "window-size" => size = pair(value),
                "window-position" => position = pair(value),
                "window-maximized" => maximized = flag_of(value).unwrap_or(false),
                "grid" => keep(&mut prefs.grid, flag_of(value)),
                "transparency" => keep(&mut prefs.transparency, flag_of(value)),
                "onion" => keep(&mut prefs.onion, flag_of(value)),
                "looping" => keep(&mut prefs.looping, flag_of(value)),
                "animation-tab" => keep(&mut prefs.animation_tab, flag_of(value)),
                "timeline-height" => keep(
                    &mut prefs.timeline_height,
                    number(value).filter(|height| *height >= 0.0),
                ),
                "last-dir" if !value.is_empty() => prefs.last_dir = Some(PathBuf::from(value)),
                "export-format" => keep(&mut prefs.export_format, format_of(value)),
                "export-scale" => keep(
                    &mut prefs.export_scale,
                    value
                        .parse()
                        .ok()
                        .filter(|scale| (1..=asciitect_render::MAX_SCALE).contains(scale)),
                ),
                "export-loop" => keep(&mut prefs.export_loop, flag_of(value)),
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

/// Stores `value` when it was readable.
fn keep<T>(slot: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *slot = value;
    }
}

fn flag(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

fn flag_of(value: &str) -> Option<bool> {
    match value {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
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

fn format_name(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Png => "png",
        ExportFormat::Gif => "gif",
        ExportFormat::Text => "txt",
    }
}

fn format_of(value: &str) -> Option<ExportFormat> {
    match value {
        "png" => Some(ExportFormat::Png),
        "gif" => Some(ExportFormat::Gif),
        "txt" => Some(ExportFormat::Text),
        _ => None,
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
    crate::recovery::data_dir(var).map(|dir| dir.join("preferences.txt"))
}

/// The settings stored at `path`; the defaults when there is no readable file.
#[cfg(not(target_arch = "wasm32"))]
pub fn load(path: &Path) -> Preferences {
    std::fs::read_to_string(path)
        .map(|text| Preferences::from_text(&text))
        .unwrap_or_default()
}

/// Stores `prefs` at `path` through a temporary file, creating the folder if needed.
#[cfg(not(target_arch = "wasm32"))]
pub fn store(path: &Path, prefs: &Preferences) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    asciitect_io::save_atomic(path, &prefs.to_text())
}

#[cfg(test)]
mod tests {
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
            looping: false,
            animation_tab: true,
            timeline_height: 260.5,
            last_dir: Some(PathBuf::from("C:/My drawings/ascii art")),
            export_format: ExportFormat::Gif,
            export_scale: 2,
            export_loop: false,
        }
    }

    const REMEMBERED: &str = "asciitect-preferences 1\n\
        window-size 1000 700\n\
        window-position -1900 40\n\
        window-maximized 0\n\
        grid 1\n\
        transparency 1\n\
        onion 1\n\
        looping 0\n\
        animation-tab 1\n\
        timeline-height 260.5\n\
        last-dir C:/My drawings/ascii art\n\
        export-format gif\n\
        export-scale 2\n\
        export-loop 0\n";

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
            export-format bmp\n\
            window-size 10 abc\n\
            window-position 5 5\n\
            last-dir \n";
        assert_eq!(Preferences::from_text(text), Preferences::default());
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
}
