//! Which language the interface speaks at start: the one stored in the preferences, else the
//! one chosen in the installer, else the system's, else English. The answer is then stored, so
//! a change of the system later moves nothing: only the Settings panel changes it.

use asciitect_text::Lang;

/// The language to speak. `stored` is the code of the preferences as written (a code this
/// version does not know, from a later one, gives English and is not replaced); `installer` the
/// choice made at installation; `system` the locale of the system or the browser.
pub fn resolve(stored: Option<&str>, installer: Option<Lang>, system: Option<&str>) -> Lang {
    match stored {
        Some(code) => Lang::from_code(code).unwrap_or(Lang::En),
        None => installer
            .or_else(|| system.map(Lang::from_locale))
            .unwrap_or(Lang::En),
    }
}

/// Resolves the language of a launch from the stored preferences and makes it the language of
/// the process. Called before the editor is built, so that what it creates (the first layer's
/// name) already speaks it; `App::speaking` then has it stored.
pub fn start(prefs: &crate::preferences::Preferences) -> Lang {
    let lang = resolve(
        prefs.language.as_deref(),
        installer_hint(),
        system().as_deref(),
    );
    asciitect_text::set_lang(lang);
    lang
}

/// The name of the file the installer leaves beside the program, holding the code it chose.
pub const INSTALLER_FILE: &str = "language.txt"; // text-ok

/// The language chosen in the installer: the code in `language.txt` beside the program.
#[cfg(not(target_arch = "wasm32"))]
pub fn installer_hint() -> Option<Lang> {
    let exe = std::env::current_exe().ok()?;
    let text = std::fs::read_to_string(exe.parent()?.join(INSTALLER_FILE)).ok()?;
    hint_of(&text)
}

/// No installer in a browser.
#[cfg(target_arch = "wasm32")]
pub fn installer_hint() -> Option<Lang> {
    None
}

/// The language a `language.txt` names (a byte-order mark and spaces around are allowed).
pub fn hint_of(text: &str) -> Option<Lang> {
    Lang::from_code(text.trim_start_matches('\u{feff}').trim())
}

/// The locale of the person's system: on Windows, the one of their account.
#[cfg(windows)]
pub fn system() -> Option<String> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        // https://learn.microsoft.com/windows/win32/api/winnls/nf-winnls-getuserdefaultlocalename
        fn GetUserDefaultLocaleName(name: *mut u16, size: i32) -> i32;
    }
    // LOCALE_NAME_MAX_LENGTH, terminating zero included.
    let mut name = [0u16; 85];
    // SAFETY: the buffer is writable and as long as the size given; the call writes at most
    // that many characters and returns how many, zero included, or 0 on failure.
    let written = unsafe { GetUserDefaultLocaleName(name.as_mut_ptr(), name.len() as i32) };
    let written = usize::try_from(written).ok().filter(|&n| n > 1)?;
    String::from_utf16(&name[..written - 1]).ok()
}

/// The locale of the person's system: on Linux and the like, the variables of the environment.
#[cfg(all(not(windows), not(target_arch = "wasm32")))]
pub fn system() -> Option<String> {
    locale_of_env(|name| std::env::var(name).ok())
}

/// The first locale of the browser's list, else its one language.
#[cfg(target_arch = "wasm32")]
pub fn system() -> Option<String> {
    let navigator = web_sys::window()?.navigator();
    navigator
        .languages()
        .get(0)
        .as_string()
        .filter(|code| !code.is_empty())
        .or_else(|| navigator.language())
}

/// The locale the environment names, in the order POSIX reads them: `LC_ALL`, `LC_MESSAGES`,
/// `LANG`. An empty value, `C` or `POSIX` names none.
#[cfg_attr(windows, allow(dead_code))]
pub fn locale_of_env(var: impl Fn(&str) -> Option<String>) -> Option<String> {
    ["LC_ALL", "LC_MESSAGES", "LANG"] // text-ok
        .into_iter()
        .filter_map(var)
        .find(|value| !value.is_empty() && value != "C" && value != "POSIX") // text-ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stored_language_comes_first() {
        assert_eq!(resolve(Some("fr"), Some(Lang::En), Some("en-US")), Lang::Fr);
        assert_eq!(resolve(Some("en"), Some(Lang::Fr), Some("fr-FR")), Lang::En);
    }

    #[test]
    fn a_code_from_a_later_version_gives_english() {
        assert_eq!(resolve(Some("de"), Some(Lang::Fr), Some("fr-FR")), Lang::En);
    }

    #[test]
    fn the_installer_comes_before_the_system() {
        assert_eq!(resolve(None, Some(Lang::Fr), Some("en-US")), Lang::Fr);
        assert_eq!(resolve(None, Some(Lang::En), Some("fr-FR")), Lang::En);
    }

    #[test]
    fn the_system_comes_next_and_english_last() {
        assert_eq!(resolve(None, None, Some("fr-BE")), Lang::Fr);
        assert_eq!(resolve(None, None, Some("ja-JP")), Lang::En);
        assert_eq!(resolve(None, None, None), Lang::En);
    }

    #[test]
    fn the_installer_file_names_a_code() {
        assert_eq!(hint_of("fr\r\n"), Some(Lang::Fr));
        assert_eq!(hint_of("\u{feff}en"), Some(Lang::En));
        assert_eq!(hint_of("french"), None);
        assert_eq!(hint_of(""), None);
    }

    #[test]
    fn the_environment_is_read_in_the_posix_order() {
        let env = |pairs: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                pairs
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, value)| (*value).to_owned())
            }
        };
        let both: &[(&str, &str)] = &[("LANG", "en_US.UTF-8"), ("LC_MESSAGES", "fr_FR.UTF-8")];
        assert_eq!(locale_of_env(env(both)).as_deref(), Some("fr_FR.UTF-8"));
        let all: &[(&str, &str)] = &[("LC_ALL", "C"), ("LANG", "fr_CA.UTF-8")];
        assert_eq!(locale_of_env(env(all)).as_deref(), Some("fr_CA.UTF-8"));
        assert_eq!(locale_of_env(env(&[("LANG", "")])), None);
    }

    #[test]
    fn an_unknown_code_is_written_back_as_it_was() {
        let text = crate::preferences::Preferences::default().to_text() + "language de\n";
        let prefs = crate::preferences::Preferences::from_text(&text);
        assert_eq!(prefs.language.as_deref(), Some("de"));
        assert!(prefs.to_text().contains("\nlanguage de\n"));
    }
}
