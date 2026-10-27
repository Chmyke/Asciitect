//! The folder of kept fonts: one `.asciifont` file per font, named after the font.

#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};

#[cfg(not(target_arch = "wasm32"))]
use asciitect_core::Font;
use asciitect_text::FontsText;

/// The longest name of a kept font, in bytes: it is also the name of its file.
const MAX_NAME_BYTES: usize = 100;

/// A font of the folder, with what reading its file gave: one broken file is shown as such and
/// does not hide the others.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug)]
pub struct KeptFont {
    pub name: String,
    pub path: PathBuf,
    pub font: Result<Font, String>,
}

/// The fonts a person keeps on this computer. The folder is made at the first font kept.
#[cfg(not(target_arch = "wasm32"))]
pub struct Library {
    dir: PathBuf,
}

#[cfg(not(target_arch = "wasm32"))]
impl Library {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// The file of the font kept as `name`.
    pub fn file(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{name}.asciifont")) // text-ok: a file name
    }

    /// Every font of the folder, by name. A folder not made yet is an empty list, and stays so.
    pub fn list(&self) -> Result<Vec<KeptFont>, String> {
        let entries = match std::fs::read_dir(&self.dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(format!("{}: {error}", self.dir.display())),
        };
        let mut fonts = Vec::new();
        for entry in entries {
            let path = entry
                .map_err(|error| {
                    FontsText::CouldNotReadLibrary {
                        error: error.to_string(),
                    }
                    .to_string()
                })?
                .path();
            let is_font = path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case(crate::exchange::FONT_EXTENSION));
            if !is_font || !path.is_file() {
                continue;
            }
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let font = read_font(&path, &name);
            fonts.push(KeptFont { name, path, font });
        }
        fonts.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(fonts)
    }

    /// Keeps `font` under `wanted`, or under the first free `wanted 2`, `wanted 3`... so an
    /// earlier font is never overwritten. Gives the name it was kept under.
    pub fn keep(&self, wanted: &str, font: &Font) -> Result<String, String> {
        let name = checked_name(wanted)?;
        std::fs::create_dir_all(&self.dir).map_err(|e| e.to_string())?;
        let text = asciitect_io::write_font_file(font);
        // Reserving the file name also handles simultaneous windows.
        for index in 1..=10000 {
            let kept = if index == 1 {
                name.clone()
            } else {
                // The version number must not push the name past the limit.
                let suffix = format!(" {index}");
                let mut end = name.len().min(MAX_NAME_BYTES - suffix.len());
                while !name.is_char_boundary(end) {
                    end -= 1;
                }
                format!("{}{suffix}", name[..end].trim_end())
            };
            let path = self.file(&kept);
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(file) => {
                    drop(file);
                    if let Err(error) = asciitect_io::save_atomic(&path, &text) {
                        let _ = std::fs::remove_file(&path);
                        return Err(error.to_string());
                    }
                    return Ok(kept);
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.to_string()),
            }
        }
        Err(FontsText::ChooseDifferentName.to_string())
    }

    /// Keeps a font that came from a file called `file_stem`, under that name made valid.
    pub fn import(&self, file_stem: &str, font: &Font) -> Result<String, String> {
        self.keep(&clean_name(file_stem), font)
    }

    /// Rewrites the file `path` of a kept font, which must exist. The path is the one the list
    /// gave: a file copied by hand may carry a name this library would not choose.
    pub fn replace(&self, path: &Path, font: &Font) -> Result<(), String> {
        if !path.is_file() {
            return Err(FontsText::FontNotInLibrary.to_string());
        }
        asciitect_io::save_atomic(path, &asciitect_io::write_font_file(font))
            .map_err(|e| e.to_string())
    }

    /// Renames the font kept in the file `from` to `to`. A name another font has is refused.
    /// Gives the new name. Only the new name follows the naming rules.
    pub fn rename(&self, from: &Path, to: &str) -> Result<String, String> {
        let to = checked_name(to)?;
        let to_path = self.file(&to);
        if to_path == from {
            return Ok(to);
        }
        // On a case-insensitive disk `a` and `A` are one file, and renaming it is allowed; on
        // another, they are two fonts and the second must not be overwritten.
        if to_path.exists() && !same_file(from, &to_path) {
            return Err(FontsText::ChooseDifferentName.to_string());
        }
        std::fs::rename(from, &to_path).map_err(|e| e.to_string())?;
        Ok(to)
    }

    /// Erases the file `path` of a kept font.
    pub fn delete(&self, path: &Path) -> Result<(), String> {
        std::fs::remove_file(path).map_err(|e| e.to_string())
    }
}

/// Whether both paths lead to one file, whatever the way each one is spelled.
#[cfg(not(target_arch = "wasm32"))]
fn same_file(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

#[cfg(not(target_arch = "wasm32"))]
fn read_font(path: &Path, name: &str) -> Result<Font, String> {
    let bytes = super::read_bounded(path, name)?;
    let text = String::from_utf8(bytes).map_err(|e| e.to_string())?;
    asciitect_io::read_font_file(&text).map_err(|e| e.to_string())
}

/// `name` trimmed, if a file can carry it on every system: letters, digits, spaces, `-` and
/// `_`, not a name Windows reserves, at most [`MAX_NAME_BYTES`] long. A font kept in memory
/// follows the same rule: it may be exported, and its name is that of the file.
pub fn checked_name(name: &str) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty()
        || name.len() > MAX_NAME_BYTES
        || !name
            .chars()
            .all(|ch| ch.is_alphanumeric() || matches!(ch, ' ' | '-' | '_'))
    {
        return Err(FontsText::BadFontName.to_string());
    }
    // The font file is named after the font, and a file can travel to Windows.
    if crate::exchange::reserved_on_windows(name) {
        return Err(asciitect_text::FileText::NameReservedByWindows.to_string());
    }
    Ok(name.to_owned())
}

/// A valid name made from a file name: what a name cannot hold becomes a space.
pub fn clean_name(stem: &str) -> String {
    let spaced: String = stem
        .chars()
        .map(|ch| {
            if ch.is_alphanumeric() || matches!(ch, '-' | '_') {
                ch
            } else {
                ' '
            }
        })
        .collect();
    let mut name = spaced.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.len() > MAX_NAME_BYTES {
        let mut end = MAX_NAME_BYTES;
        while !name.is_char_boundary(end) {
            end -= 1;
        }
        name.truncate(end);
        name.truncate(name.trim_end().len());
    }
    if name.is_empty() {
        return FontsText::DefaultFontName.to_string();
    }
    if crate::exchange::reserved_on_windows(&name) {
        name.push_str(&FontsText::ReservedNameSuffix.to_string());
    }
    name
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    fn font(width: u32, height: u32) -> Font {
        Font::new(width, height).unwrap()
    }

    fn library(dir: &tempfile::TempDir) -> Library {
        Library::new(dir.path().to_owned())
    }

    fn files(dir: &tempfile::TempDir) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn clean_name_turns_what_a_name_cannot_hold_into_spaces() {
        assert_eq!(clean_name("JetBrainsMono[wght]"), "JetBrainsMono wght");
        assert_eq!(clean_name("font.v2"), "font v2");
        assert_eq!(clean_name("Segoe UI Variable (1)"), "Segoe UI Variable 1");
        assert_eq!(clean_name("..."), "My font");
        assert_eq!(clean_name("CON"), "CON font");
        assert!(clean_name(&"é".repeat(80)).len() <= 100);
    }

    #[test]
    fn a_cleaned_name_is_always_one_the_library_accepts() {
        let dir = tempfile::tempdir().unwrap();
        for stem in [
            "a/b\\c",
            "COM¹",
            &"é".repeat(80),
            &"x ".repeat(80),
            "  ",
            "NUL.txt",
        ] {
            assert!(library(&dir).import(stem, &font(1, 1)).is_ok(), "{stem:?}");
        }
    }

    #[test]
    fn library_versions_never_overwrite_an_earlier_font() {
        let dir = tempfile::tempdir().unwrap();
        let font = asciitect_io::default_font();
        let library = library(&dir);
        library.keep("My font", &font).unwrap();
        library.keep("My font", &Font::new(1, 1).unwrap()).unwrap();
        let first = std::fs::read_to_string(dir.path().join("My font.asciifont")).unwrap();
        assert_eq!(asciitect_io::read_font_file(&first).unwrap(), font);
        assert!(dir.path().join("My font 2.asciifont").exists());
        // A name that is not a plain name is refused, and nothing lands beside the folder.
        assert_eq!(
            library.keep("../outside", &font),
            Err(FontsText::BadFontName.to_string())
        );
        assert!(!dir.path().join("../outside.asciifont").exists());
    }

    #[test]
    fn a_name_whose_every_version_is_taken_asks_for_another_name() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Full.asciifont"), "").unwrap();
        for index in 2..=10000 {
            std::fs::write(dir.path().join(format!("Full {index}.asciifont")), "").unwrap();
        }
        let font = asciitect_io::default_font();
        assert_eq!(
            library(&dir).keep("Full", &font),
            Err("Choose a different name for this font.".into())
        );
        assert!(library(&dir).keep("Other", &font).is_ok());
    }

    #[test]
    fn a_reserved_font_name_is_refused_and_nothing_is_written() {
        let dir = tempfile::tempdir().unwrap();
        let font = asciitect_io::default_font();
        // Windows cannot create a file under these names; `COM¹` passes the letters-and-numbers
        // rule, since `¹` is a digit for `char::is_alphanumeric`.
        for reserved in ["CON", "nul", " Aux ", "LPT3", "COM¹"] {
            assert_eq!(
                library(&dir).keep(reserved, &font),
                Err(asciitect_text::FileText::NameReservedByWindows.to_string()),
                "{reserved:?}"
            );
        }
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        assert!(library(&dir).keep("Console", &font).is_ok());
    }

    #[test]
    fn importing_the_same_file_twice_keeps_both_under_two_names() {
        let dir = tempfile::tempdir().unwrap();
        let library = library(&dir);
        let f = font(8, 16);
        assert_eq!(library.import("Consolas", &f).unwrap(), "Consolas");
        let first = std::fs::read(dir.path().join("Consolas.asciifont")).unwrap();
        assert_eq!(library.import("Consolas", &f).unwrap(), "Consolas 2");
        assert_eq!(files(&dir), ["Consolas 2.asciifont", "Consolas.asciifont"]);
        assert_eq!(
            std::fs::read(dir.path().join("Consolas.asciifont")).unwrap(),
            first
        );
    }

    #[test]
    fn the_list_gives_name_cell_and_glyphs_sorted_and_an_unreadable_file_as_such() {
        let dir = tempfile::tempdir().unwrap();
        let library = library(&dir);
        library.keep("Zed", &font(8, 16)).unwrap();
        library.keep("Alpha", &font(6, 12)).unwrap();
        std::fs::write(dir.path().join("Broken.asciifont"), "not a font").unwrap();
        std::fs::write(dir.path().join("notes.txt"), "ignored").unwrap();
        let listed = library.list().unwrap();
        let names: Vec<&str> = listed.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["Alpha", "Broken", "Zed"]);
        assert_eq!(listed[0].font.as_ref().unwrap(), &font(6, 12));
        assert!(listed[1].font.is_err());
        assert_eq!(listed[2].font.as_ref().unwrap(), &font(8, 16));
        assert_eq!(listed[0].path, dir.path().join("Alpha.asciifont"));
    }

    #[test]
    fn a_folder_not_made_yet_lists_empty_and_is_not_made() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("fonts");
        let library = Library::new(missing.clone());
        assert!(library.list().unwrap().is_empty());
        assert!(!missing.exists());
        assert_eq!(library.dir(), missing);
    }

    #[test]
    fn renaming_refuses_a_bad_or_taken_name_and_touches_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let library = library(&dir);
        library.keep("A", &font(1, 1)).unwrap();
        library.keep("B", &font(2, 2)).unwrap();
        assert_eq!(
            library.rename(&library.file("A"), "B/C"),
            Err(FontsText::BadFontName.to_string())
        );
        assert_eq!(
            library.rename(&library.file("A"), "B"),
            Err(FontsText::ChooseDifferentName.to_string())
        );
        assert_eq!(files(&dir), ["A.asciifont", "B.asciifont"]);
        let listed = library.list().unwrap();
        assert_eq!(listed[0].font.as_ref().unwrap(), &font(1, 1));
        assert_eq!(listed[1].font.as_ref().unwrap(), &font(2, 2));
        assert_eq!(library.rename(&library.file("A"), "A").unwrap(), "A");
        assert_eq!(library.rename(&library.file("A"), " Z ").unwrap(), "Z");
        assert_eq!(files(&dir), ["B.asciifont", "Z.asciifont"]);
    }

    #[test]
    fn two_paths_are_one_file_only_when_they_lead_to_the_same_file() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (
            dir.path().join("a.asciifont"),
            dir.path().join("b.asciifont"),
        );
        std::fs::write(&a, "1").unwrap();
        std::fs::write(&b, "2").unwrap();
        assert!(same_file(&a, &a));
        assert!(same_file(&a, &dir.path().join(".").join("a.asciifont")));
        assert!(!same_file(&a, &b));
        assert!(!same_file(&a, &dir.path().join("missing.asciifont")));
    }

    #[test]
    fn a_case_only_rename_works_where_the_disk_ignores_case_and_never_overwrites_elsewhere() {
        let dir = tempfile::tempdir().unwrap();
        let library = library(&dir);
        library.keep("a", &font(1, 1)).unwrap();
        let insensitive = dir.path().join("A.asciifont").exists();
        if insensitive {
            assert_eq!(library.rename(&library.file("a"), "A").unwrap(), "A");
            assert_eq!(files(&dir), ["A.asciifont"]);
        } else {
            library.keep("A", &font(2, 2)).unwrap();
            assert_eq!(
                library.rename(&library.file("a"), "A"),
                Err(FontsText::ChooseDifferentName.to_string())
            );
            assert_eq!(files(&dir), ["A.asciifont", "a.asciifont"]);
        }
    }

    #[test]
    fn deleting_removes_that_font_and_no_other() {
        let dir = tempfile::tempdir().unwrap();
        let library = library(&dir);
        library.keep("A", &font(1, 1)).unwrap();
        library.keep("B", &font(2, 2)).unwrap();
        library.delete(&library.file("A")).unwrap();
        assert_eq!(files(&dir), ["B.asciifont"]);
        assert!(library.delete(&library.file("Missing")).is_err());
        assert_eq!(files(&dir), ["B.asciifont"]);
    }

    #[test]
    fn replacing_rewrites_the_same_file() {
        let dir = tempfile::tempdir().unwrap();
        let library = library(&dir);
        library.keep("Consolas", &font(8, 16)).unwrap();
        library
            .replace(&library.file("Consolas"), &font(5, 9))
            .unwrap();
        let listed = library.list().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "Consolas");
        assert_eq!(listed[0].font.as_ref().unwrap(), &font(5, 9));
        assert!(
            library
                .replace(&library.file("Missing"), &font(1, 1))
                .is_err()
        );
        assert_eq!(files(&dir), ["Consolas.asciifont"]);
    }

    #[test]
    fn a_font_copied_by_hand_under_any_stem_is_deleted_and_renamed_by_its_path() {
        let dir = tempfile::tempdir().unwrap();
        let library = library(&dir);
        let text = asciitect_io::write_font_file(&font(1, 1));
        let mut stems = vec!["a.b.asciifont", "Consolas (1).asciifont"];
        stems.push("X.ASCIIFONT");
        for file in &stems {
            std::fs::write(dir.path().join(file), &text).unwrap();
        }
        let listed = library.list().unwrap();
        assert_eq!(listed.len(), stems.len());
        for kept in &listed {
            let renamed = library.rename(&kept.path, "Fresh").unwrap();
            assert_eq!(renamed, "Fresh");
            library.delete(&library.file("Fresh")).unwrap();
        }
        assert!(files(&dir).is_empty());
        for file in &stems {
            std::fs::write(dir.path().join(file), &text).unwrap();
        }
        for kept in library.list().unwrap() {
            library.replace(&kept.path, &font(2, 2)).unwrap();
            library.delete(&kept.path).unwrap();
        }
        assert!(files(&dir).is_empty());
    }

    #[test]
    fn a_hundred_byte_name_imported_twice_can_be_renamed_and_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let library = library(&dir);
        let stem = "é".repeat(50);
        assert_eq!(stem.len(), 100);
        let first = library.import(&stem, &font(1, 1)).unwrap();
        let second = library.import(&stem, &font(1, 1)).unwrap();
        assert_ne!(first, second);
        assert!(second.len() <= 100, "{}", second.len());
        let path = library.file(&second);
        let renamed = library.rename(&path, "Second").unwrap();
        assert_eq!(renamed, "Second");
        library.delete(&library.file("Second")).unwrap();
        assert_eq!(files(&dir), [format!("{first}.asciifont")]);
    }
}
