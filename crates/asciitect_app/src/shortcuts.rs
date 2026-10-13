//! The one table of keyboard shortcuts. Key dispatch and tooltips both read it.

use asciitect_core::Tool;
use eframe::egui::{Key, Modifiers};

/// Everything a button or a key can ask the window to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    New,
    Open,
    Save,
    SaveAs,
    Export,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
    Deselect,
    ZoomIn,
    ZoomOut,
    ZoomFit,
    Pencil,
    Eraser,
    Line,
    Rect,
    Fill,
    Picker,
    Select,
    Text,
    SwapColors,
    Help,
}

/// A key, with or without Ctrl (Cmd on a Mac) and Shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub key: Key,
    pub command: bool,
    pub shift: bool,
}

const fn plain(key: Key) -> Option<Binding> {
    Some(Binding {
        key,
        command: false,
        shift: false,
    })
}

const fn ctrl(key: Key) -> Option<Binding> {
    Some(Binding {
        key,
        command: true,
        shift: false,
    })
}

impl Action {
    pub const ALL: [Action; 26] = [
        Self::New,
        Self::Open,
        Self::Save,
        Self::SaveAs,
        Self::Export,
        Self::Undo,
        Self::Redo,
        Self::Cut,
        Self::Copy,
        Self::Paste,
        Self::Delete,
        Self::SelectAll,
        Self::Deselect,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::ZoomFit,
        Self::Pencil,
        Self::Eraser,
        Self::Line,
        Self::Rect,
        Self::Fill,
        Self::Picker,
        Self::Select,
        Self::Text,
        Self::SwapColors,
        Self::Help,
    ];

    /// The name shown in tooltips; buttons are found by it in tests.
    pub fn label(self) -> &'static str {
        match self {
            Self::New => "New",
            Self::Open => "Open",
            Self::Save => "Save",
            Self::SaveAs => "Save as",
            Self::Export => "Export…",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::Cut => "Cut",
            Self::Copy => "Copy",
            Self::Paste => "Paste",
            Self::Delete => "Delete selection",
            Self::SelectAll => "Select all",
            Self::Deselect => "Deselect",
            Self::ZoomIn => "Zoom in",
            Self::ZoomOut => "Zoom out",
            Self::ZoomFit => "Fit to window",
            Self::Pencil => "Pencil",
            Self::Eraser => "Eraser",
            Self::Line => "Line",
            Self::Rect => "Rectangle",
            Self::Fill => "Fill",
            Self::Picker => "Color picker",
            Self::Select => "Select",
            Self::Text => "Text",
            Self::SwapColors => "Swap colors",
            Self::Help => "Shortcuts and credits",
        }
    }

    pub fn binding(self) -> Option<Binding> {
        match self {
            Self::New => ctrl(Key::N),
            Self::Open => ctrl(Key::O),
            Self::Save => ctrl(Key::S),
            Self::SaveAs => Some(Binding {
                key: Key::S,
                command: true,
                shift: true,
            }),
            Self::Export => ctrl(Key::E),
            Self::Undo => ctrl(Key::Z),
            Self::Redo => ctrl(Key::Y),
            Self::Cut => ctrl(Key::X),
            Self::Copy => ctrl(Key::C),
            Self::Paste => ctrl(Key::V),
            Self::Delete => plain(Key::Delete),
            Self::SelectAll => ctrl(Key::A),
            Self::Deselect => plain(Key::Escape),
            Self::ZoomIn => plain(Key::Equals),
            Self::ZoomOut => plain(Key::Minus),
            Self::ZoomFit => plain(Key::F),
            Self::Pencil => plain(Key::B),
            Self::Eraser => plain(Key::E),
            Self::Line => plain(Key::L),
            Self::Rect => plain(Key::U),
            Self::Fill => plain(Key::G),
            Self::Picker => plain(Key::I),
            Self::Select => plain(Key::M),
            Self::Text => plain(Key::T),
            Self::SwapColors => plain(Key::X),
            Self::Help => plain(Key::F1),
        }
    }

    pub fn tool(self) -> Option<Tool> {
        match self {
            Self::Pencil => Some(Tool::Pencil),
            Self::Eraser => Some(Tool::Eraser),
            Self::Line => Some(Tool::Line),
            Self::Rect => Some(Tool::Rect),
            Self::Fill => Some(Tool::Fill),
            Self::Picker => Some(Tool::Picker),
            Self::Select => Some(Tool::Select),
            Self::Text => Some(Tool::Text),
            _ => None,
        }
    }

    /// "Label · Shortcut", or just the label when the action has no key.
    pub fn tip(self) -> String {
        match self.binding() {
            Some(binding) => format!("{} · {}", self.label(), describe(binding)),
            None => self.label().to_owned(),
        }
    }
}

/// How a binding is written in tooltips, e.g. "Ctrl+Shift+S".
pub fn describe(binding: Binding) -> String {
    let mut text = String::new();
    if binding.command {
        text.push_str("Ctrl+");
    }
    if binding.shift {
        text.push_str("Shift+");
    }
    text.push_str(binding.key.symbol_or_name());
    text
}

/// The action bound to a key press. Ctrl and Shift must match exactly; Alt never matches.
pub fn resolve(key: Key, modifiers: Modifiers) -> Option<Action> {
    if modifiers.alt {
        return None;
    }
    let pressed = Binding {
        key,
        command: modifiers.command,
        shift: modifiers.shift,
    };
    Action::ALL
        .into_iter()
        .find(|action| action.binding() == Some(pressed))
}

/// Whether the browser must be kept from acting on this key press: the table owns the key and
/// the browser has no business with it (F1 opens its help, Ctrl+E searches from the address bar).
///
/// Copy, cut and paste stay with the browser: it turns them into the clipboard events that
/// carry the text. A plain character key stays with it too: stopping its default action would
/// also stop the text the browser derives from it, which a text field needs. `names_a_character`
/// tells those keys (`"e"`) from the named ones (`"F1"`, `"Delete"`).
pub fn belongs_to_page(key: Key, modifiers: Modifiers, names_a_character: bool) -> bool {
    match resolve(key, modifiers) {
        None | Some(Action::Cut | Action::Copy | Action::Paste) => false,
        Some(_) => modifiers.command || !names_a_character,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_actions_share_a_key() {
        for (index, action) in Action::ALL.iter().enumerate() {
            for other in &Action::ALL[index + 1..] {
                let same = action.binding().is_some() && action.binding() == other.binding();
                assert!(!same, "{action:?} and {other:?}");
            }
        }
    }

    #[test]
    fn every_tool_has_an_action() {
        let tools: Vec<Tool> = Action::ALL.iter().filter_map(|a| a.tool()).collect();
        for tool in [
            Tool::Pencil,
            Tool::Eraser,
            Tool::Line,
            Tool::Rect,
            Tool::Fill,
            Tool::Picker,
            Tool::Select,
            Tool::Text,
        ] {
            assert!(tools.contains(&tool), "{tool:?}");
        }
    }

    #[test]
    fn modifiers_must_match_exactly() {
        assert_eq!(resolve(Key::Z, Modifiers::COMMAND), Some(Action::Undo));
        assert_eq!(resolve(Key::Z, Modifiers::NONE), None);
        assert_eq!(resolve(Key::B, Modifiers::NONE), Some(Action::Pencil));
        assert_eq!(resolve(Key::B, Modifiers::COMMAND), None);
        assert_eq!(resolve(Key::B, Modifiers::SHIFT), None);
        assert_eq!(resolve(Key::B, Modifiers::ALT), None);
        assert_eq!(resolve(Key::S, Modifiers::COMMAND), Some(Action::Save));
        let shift = Modifiers::COMMAND | Modifiers::SHIFT;
        assert_eq!(resolve(Key::S, shift), Some(Action::SaveAs));
        let real_ctrl = Modifiers::CTRL | Modifiers::COMMAND;
        assert_eq!(resolve(Key::Y, real_ctrl), Some(Action::Redo));
        assert_eq!(resolve(Key::X, Modifiers::NONE), Some(Action::SwapColors));
        assert_eq!(resolve(Key::X, Modifiers::COMMAND), Some(Action::Cut));
    }

    #[test]
    fn tooltips_name_the_action_and_its_key() {
        assert_eq!(Action::Undo.tip(), "Undo · Ctrl+Z");
        assert_eq!(Action::Pencil.tip(), "Pencil · B");
        assert_eq!(Action::ZoomIn.tip(), "Zoom in · =");
        let save_as = Binding {
            key: Key::S,
            command: true,
            shift: true,
        };
        assert_eq!(describe(save_as), "Ctrl+Shift+S");
        assert_eq!(Action::SaveAs.tip(), "Save as · Ctrl+Shift+S");
    }

    #[test]
    fn the_page_keeps_its_shortcuts_from_the_browser() {
        // F1 and Ctrl+E are the browser's own (help site, address-bar search).
        assert!(belongs_to_page(Key::F1, Modifiers::NONE, false));
        assert!(belongs_to_page(Key::E, Modifiers::COMMAND, true));
        assert!(belongs_to_page(Key::Z, Modifiers::COMMAND, true));
        assert!(belongs_to_page(
            Key::S,
            Modifiers::COMMAND | Modifiers::SHIFT,
            true
        ));
        // Named keys of the table without a modifier.
        assert!(belongs_to_page(Key::Delete, Modifiers::NONE, false));
        assert!(belongs_to_page(Key::Escape, Modifiers::NONE, false));
        // Clipboard keys stay with the browser so that copy, cut and paste events are born.
        for key in [Key::C, Key::X, Key::V] {
            assert!(!belongs_to_page(key, Modifiers::COMMAND, true), "{key:?}");
        }
        // Plain characters stay with the browser: a text field needs the text they produce.
        for key in [Key::B, Key::E, Key::L, Key::X, Key::Equals, Key::Minus] {
            assert!(!belongs_to_page(key, Modifiers::NONE, true), "{key:?}");
        }
        // Keys outside the table are never taken.
        assert!(!belongs_to_page(Key::Q, Modifiers::COMMAND, true));
        assert!(!belongs_to_page(Key::F5, Modifiers::NONE, false));
        assert!(!belongs_to_page(Key::F1, Modifiers::ALT, false));
    }
}
