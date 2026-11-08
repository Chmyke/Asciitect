//! A key of the table, of one of three kinds, and how it is written.

use asciitect_text::ShortcutText;
use eframe::egui::Key;

use super::Keyboard;

/// A key of the table. The kind says how a press is recognised, so that it works on a QWERTY
/// keyboard as on an AZERTY one (see the shortcut spec, section 4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Binding {
    /// A letter, a named key or any Ctrl combination: by the key, with Ctrl (Cmd on a Mac) and
    /// Shift.
    Key {
        key: Key,
        command: bool,
        shift: bool,
    },
    /// A digit: by the position of the key on the top row, or on the keypad, with or without
    /// Shift.
    Digit { digit: u8, shift: bool },
    /// A sign: by the character typed, whatever combination of keys produced it.
    Char(char),
}

impl Binding {
    /// The same key with Shift held, for a key that Shift does not already change.
    pub const fn shifted(self) -> Option<Binding> {
        match self {
            Self::Key {
                key,
                command,
                shift: false,
            } => Some(Self::Key {
                key,
                command,
                shift: true,
            }),
            _ => None,
        }
    }
}

// The forms of the preferences file.
const CTRL: &str = "ctrl+"; // text-ok
const SHIFT: &str = "shift+"; // text-ok
const DIGIT: &str = "digit:"; // text-ok
const CHAR: &str = "char:"; // text-ok

// A sign the file cannot hold as it is (a space is trimmed away, a bar separates the two slots)
// is written by name.
const SIGN_NAMES: [(char, &str); 2] = [(' ', "space"), ('|', "bar")]; // text-ok

fn sign_name(sign: char) -> String {
    match SIGN_NAMES.iter().find(|(named, _)| *named == sign) {
        Some((_, name)) => (*name).to_owned(),
        None => sign.to_string(),
    }
}

impl Binding {
    /// How the binding is stored in the preferences: "ctrl+shift+s", "f2", "digit:3",
    /// "shift+digit:3", "char:#".
    pub fn to_text(self) -> String {
        match self {
            Self::Key {
                key,
                command,
                shift,
            } => {
                let command = if command { CTRL } else { "" }; // text-ok
                let shift = if shift { SHIFT } else { "" }; // text-ok
                format!("{command}{shift}{}", key.name().to_lowercase())
            }
            Self::Digit { digit, shift } => {
                let shift = if shift { SHIFT } else { "" }; // text-ok
                format!("{shift}{DIGIT}{digit}")
            }
            Self::Char(sign) => format!("{CHAR}{}", sign_name(sign)),
        }
    }

    /// The binding a stored text stands for; `None` for a text that names no key.
    pub fn from_text(text: &str) -> Option<Binding> {
        if let Some(sign) = text.strip_prefix(CHAR) {
            let mut chars = sign.chars();
            return match (chars.next()?, chars.next()) {
                (sign, None) if !matches!(sign, ' ' | '|') => Some(Self::Char(sign)),
                _ => SIGN_NAMES
                    .iter()
                    .find(|(_, name)| *name == sign)
                    .map(|(sign, _)| Self::Char(*sign)),
            };
        }
        let (command, rest) = match text.strip_prefix(CTRL) {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        let (shift, rest) = match rest.strip_prefix(SHIFT) {
            Some(rest) => (true, rest),
            None => (false, rest),
        };
        if let Some(digit) = rest.strip_prefix(DIGIT) {
            let digit = digit.parse::<u8>().ok().filter(|digit| *digit <= 9)?;
            // A digit is written as its own number, without a sign or a leading zero.
            return (!command && digit.to_string() == rest[DIGIT.len()..])
                .then_some(Self::Digit { digit, shift });
        }
        let key = Key::ALL
            .iter()
            .copied()
            .find(|key| key.name().to_lowercase() == rest)?;
        Some(Self::Key {
            key,
            command,
            shift,
        })
    }
}

pub(super) const fn plain(key: Key) -> Option<Binding> {
    Some(Binding::Key {
        key,
        command: false,
        shift: false,
    })
}

pub(super) const fn ctrl(key: Key) -> Option<Binding> {
    Some(Binding::Key {
        key,
        command: true,
        shift: false,
    })
}

pub(super) const fn ctrl_shift(key: Key) -> Option<Binding> {
    Some(Binding::Key {
        key,
        command: true,
        shift: true,
    })
}

pub(super) const fn shift(key: Key) -> Option<Binding> {
    Some(Binding::Key {
        key,
        command: false,
        shift: true,
    })
}

pub(super) const fn digit(digit: u8, shift: bool) -> Option<Binding> {
    Some(Binding::Digit { digit, shift })
}

pub(super) const fn character(sign: char) -> Option<Binding> {
    Some(Binding::Char(sign))
}

impl Keyboard {
    /// How a binding is written in tooltips, e.g. "Ctrl+Shift+S", or "Cmd+Shift+S" on a Mac;
    /// "1" and "Shift+1" for a digit, the character itself for a sign.
    pub fn describe(self, binding: Binding) -> String {
        let shift_text = ShortcutText::ModShift.to_string();
        match binding {
            Binding::Key {
                key,
                command,
                shift,
            } => {
                let mut text = String::new();
                if command {
                    text.push_str(
                        &if self.mac {
                            ShortcutText::ModCmd
                        } else {
                            ShortcutText::ModCtrl
                        }
                        .to_string(),
                    );
                }
                if shift {
                    text.push_str(&shift_text);
                }
                text.push_str(&key_name(key));
                text
            }
            Binding::Digit { digit, shift } => {
                let prefix = if shift { shift_text } else { String::new() };
                format!("{prefix}{digit}")
            }
            Binding::Char(sign) => sign.to_string(),
        }
    }
}

/// How a key is written: in words in the language for the named keys a tooltip shows, the
/// arrows as arrows, else egui's own symbol or name ("F1", "=").
pub fn key_name(key: Key) -> String {
    let named = match key {
        Key::Enter => ShortcutText::KeyEnter,
        Key::Escape => ShortcutText::KeyEsc,
        Key::Space => ShortcutText::KeySpace,
        Key::Home => ShortcutText::KeyHome,
        Key::End => ShortcutText::KeyEnd,
        Key::PageUp => ShortcutText::KeyPageUp,
        Key::PageDown => ShortcutText::KeyPageDown,
        Key::Delete => ShortcutText::KeyDelete,
        Key::ArrowLeft => ShortcutText::KeyLeft,
        Key::ArrowRight => ShortcutText::KeyRight,
        Key::ArrowUp => ShortcutText::KeyUp,
        Key::ArrowDown => ShortcutText::KeyDown,
        // text-ok: egui names the other keys ("F1", "=")
        _ => return key.symbol_or_name().to_owned(),
    };
    named.to_string()
}
