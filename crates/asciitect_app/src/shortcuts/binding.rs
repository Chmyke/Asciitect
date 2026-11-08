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
