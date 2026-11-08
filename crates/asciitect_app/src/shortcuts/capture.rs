//! What the keys of a frame give a slot of the shortcut editor that waits for its key. The
//! pure half of the editor: the rule that reads a press is `classify` (`binding.rs`), shared
//! with the key dispatch.

use asciitect_text::ShortcutText;
use eframe::egui::{Event, Key, Modifiers};

use super::Keyboard;
use super::binding::{Binding, classify, typed_sign};

/// Why a key cannot be given to an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Alt belongs to no shortcut (AltGr is Ctrl+Alt, and the browser takes Alt).
    Alt,
    /// Tab moves between the controls.
    Tab,
    /// The browser never gives the page this key.
    Browser,
}

impl Refusal {
    pub(crate) fn text(self) -> String {
        match self {
            Self::Alt => ShortcutText::RefusedAlt,
            Self::Tab => ShortcutText::RefusedTab,
            Self::Browser => ShortcutText::RefusedBrowser,
        }
        .to_string()
    }
}

/// What the keys of a frame say while a slot waits for its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Captured {
    /// Nothing decisive yet: no key, or a modifier alone.
    Wait,
    /// Escape: leave the slot as it was.
    Cancel,
    /// Backspace: empty the slot.
    Clear,
    /// The key to give the slot.
    Got(Binding),
    /// A key that cannot be given; the slot keeps waiting.
    Refused(Refusal),
}

/// What one frame's events give a slot that waits for a key, by the rule of the table
/// (spec 4.1): a letter, a named key or a combination with Ctrl is a key; a key of the top row
/// or of the keypad is a digit by its position; the rest is the character typed. Escape cancels,
/// Backspace alone empties; Alt (but AltGr, which types a character), Tab and the keys the
/// browser keeps are refused.
pub fn capture(events: &[Event], keys: Keyboard) -> Captured {
    let text = events.iter().find_map(|event| match event {
        Event::Text(text) => typed_sign(text),
        _ => None,
    });
    for event in events {
        let Event::Key {
            key,
            physical_key,
            pressed: true,
            repeat: false,
            modifiers,
        } = event
        else {
            continue;
        };
        return press(*key, *physical_key, *modifiers, text, keys);
    }
    // A character that came without a key (a page does not always send one).
    match text {
        Some(sign) => finish(Binding::Char(sign), keys),
        None => Captured::Wait,
    }
}

fn finish(binding: Binding, keys: Keyboard) -> Captured {
    if keys.keeps(binding) {
        Captured::Refused(Refusal::Browser)
    } else {
        Captured::Got(binding)
    }
}

fn press(
    key: Key,
    physical: Option<Key>,
    modifiers: Modifiers,
    text: Option<char>,
    keys: Keyboard,
) -> Captured {
    if key == Key::Escape {
        return Captured::Cancel;
    }
    if key == Key::Backspace && !modifiers.any() {
        return Captured::Clear;
    }
    if modifiers.alt {
        // AltGr is Ctrl+Alt on Windows: what it typed is the sign.
        return match text {
            Some(sign) if modifiers.ctrl => finish(Binding::Char(sign), keys),
            _ => Captured::Refused(Refusal::Alt),
        };
    }
    if key == Key::Tab {
        return Captured::Refused(Refusal::Tab);
    }
    match classify(key, physical, modifiers, text) {
        Some(binding) => finish(binding, keys),
        None => Captured::Wait,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(key: Key, physical: Option<Key>, modifiers: Modifiers) -> Event {
        Event::Key {
            key,
            physical_key: physical,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    fn plain(key: Key) -> Event {
        self::key(key, Some(key), Modifiers::NONE)
    }

    const PC: Keyboard = Keyboard::DESKTOP;

    #[test]
    fn capture_waits_for_a_key_after_a_modifier() {
        assert_eq!(capture(&[], PC), Captured::Wait);
        // A press of Ctrl or Shift alone sends no key at all; a key released is nothing.
        let released = Event::Key {
            key: Key::A,
            physical_key: Some(Key::A),
            pressed: false,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        assert_eq!(capture(&[released], PC), Captured::Wait);
        assert_eq!(
            capture(&[Event::Text(" ".to_owned())], PC),
            Captured::Wait,
            "a space of text is not a sign"
        );
        assert_eq!(
            capture(&[key(Key::Z, Some(Key::Z), Modifiers::COMMAND)], PC),
            Captured::Got(Binding::Key {
                key: Key::Z,
                command: true,
                shift: false
            })
        );
    }

    #[test]
    fn capture_cancels_and_clears() {
        assert_eq!(capture(&[plain(Key::Escape)], PC), Captured::Cancel);
        assert_eq!(capture(&[plain(Key::Backspace)], PC), Captured::Clear);
        // Backspace with a modifier is a key like another.
        assert_eq!(
            capture(&[key(Key::Backspace, None, Modifiers::COMMAND)], PC),
            Captured::Got(Binding::Key {
                key: Key::Backspace,
                command: true,
                shift: false
            })
        );
    }

    #[test]
    fn capture_refuses_alt_tab_and_browser_keys() {
        let alt = Modifiers {
            alt: true,
            ..Modifiers::NONE
        };
        assert_eq!(
            capture(&[key(Key::G, None, alt)], PC),
            Captured::Refused(Refusal::Alt)
        );
        assert_eq!(
            capture(&[plain(Key::Tab)], PC),
            Captured::Refused(Refusal::Tab)
        );
        let new = [key(Key::N, Some(Key::N), Modifiers::COMMAND)];
        assert!(matches!(capture(&new, PC), Captured::Got(_)));
        assert_eq!(
            capture(&new, Keyboard::BROWSER),
            Captured::Refused(Refusal::Browser)
        );
        let f11 = [plain(Key::F11)];
        assert_eq!(
            capture(&f11, Keyboard::BROWSER),
            Captured::Refused(Refusal::Browser)
        );
        assert!(matches!(capture(&f11, PC), Captured::Got(_)));
        let reopen = [key(
            Key::T,
            Some(Key::T),
            Modifiers::COMMAND | Modifiers::SHIFT,
        )];
        assert_eq!(
            capture(&reopen, Keyboard::BROWSER),
            Captured::Refused(Refusal::Browser)
        );
    }

    #[test]
    fn capture_records_digits_by_position_and_signs_by_character() {
        // AZERTY: the top-row key 1 types "&", the position says digit 1; with Shift, "1".
        let azerty = [
            key(Key::Num1, Some(Key::Num1), Modifiers::NONE),
            Event::Text("&".to_owned()),
        ];
        assert_eq!(
            capture(&azerty, PC),
            Captured::Got(Binding::Digit {
                digit: 1,
                shift: false
            })
        );
        // QWERTY Shift+3 types "#": still the digit by position, with Shift.
        let shifted = [
            key(Key::Num3, Some(Key::Num3), Modifiers::SHIFT),
            Event::Text("#".to_owned()),
        ];
        assert_eq!(
            capture(&shifted, PC),
            Captured::Got(Binding::Digit {
                digit: 3,
                shift: true
            })
        );
        // The keypad is a digit as well.
        assert_eq!(
            capture(&[key(Key::Num7, Some(Key::Num7), Modifiers::NONE)], PC),
            Captured::Got(Binding::Digit {
                digit: 7,
                shift: false
            })
        );
        // A sign is the character typed, with or without a key behind it.
        let comma = [
            key(Key::Comma, Some(Key::Comma), Modifiers::NONE),
            Event::Text(",".to_owned()),
        ];
        assert_eq!(capture(&comma, PC), Captured::Got(Binding::Char(',')));
        let question = [
            key(Key::Questionmark, Some(Key::Slash), Modifiers::SHIFT),
            Event::Text("?".to_owned()),
        ];
        assert_eq!(capture(&question, PC), Captured::Got(Binding::Char('?')));
        assert_eq!(
            capture(&[Event::Text("#".to_owned())], PC),
            Captured::Got(Binding::Char('#'))
        );
        // AltGr (Ctrl+Alt) that typed a sign is that sign; with Ctrl a sign is a key.
        let altgr = Modifiers {
            alt: true,
            ctrl: true,
            command: true,
            ..Modifiers::NONE
        };
        let sharp = [
            key(Key::Num3, Some(Key::Num3), altgr),
            Event::Text("#".to_owned()),
        ];
        assert_eq!(capture(&sharp, PC), Captured::Got(Binding::Char('#')));
        assert_eq!(
            capture(&[key(Key::Comma, Some(Key::Comma), Modifiers::COMMAND)], PC),
            Captured::Got(Binding::Key {
                key: Key::Comma,
                command: true,
                shift: false
            })
        );
        // A letter with Shift is a key with Shift.
        assert_eq!(
            capture(&[key(Key::D, Some(Key::D), Modifiers::SHIFT)], PC),
            Captured::Got(Binding::Key {
                key: Key::D,
                command: false,
                shift: true
            })
        );
    }

    #[test]
    fn capture_records_a_keypad_navigation_key_as_the_key() {
        // NumLock off: the logical key is ArrowUp, the physical one the keypad's 8.
        assert_eq!(
            capture(&[key(Key::ArrowUp, Some(Key::Num8), Modifiers::NONE)], PC),
            Captured::Got(Binding::Key {
                key: Key::ArrowUp,
                command: false,
                shift: false
            })
        );
    }
}
