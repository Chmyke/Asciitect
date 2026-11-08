//! The one table of keyboard shortcuts. Key dispatch, tooltips and, in a page, the key listener
//! that takes keys back from the browser all read it.
//!
//! Every action has a stable id, a group, maybe an icon and two slots for keys. A key is a
//! `Binding` of one of three kinds (a key, a digit by position, a typed sign) and sits in one
//! slot of the whole table at most.

mod action;
mod binding;
mod table;
#[cfg(test)]
mod tests;

pub use action::{Action, Group};
pub use binding::{Binding, key_name};
pub use table::{
    Overrides, Taken, apply, assign, holder, is_default, overrides, reset, reset_bindings, take,
};

use asciitect_text::ShortcutText;
use eframe::egui::{Context, Id, Key, Modifiers};

/// How the one table of shortcuts reads where it is used. A page cannot take Ctrl+N and
/// Ctrl+Shift+S from the browser, so it offers neither: New has no key there, and Save as does
/// not exist (the window that asks for a name replaces it). A Mac writes Cmd where the table
/// says Ctrl.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keyboard {
    /// The window is a page: the browser keeps Ctrl+N and Ctrl+Shift+S.
    pub browser: bool,
    /// The command key is written Cmd, not Ctrl.
    pub mac: bool,
}

/// The keys a browser keeps for itself, whatever the page does: Ctrl+N opens a window, Ctrl+T
/// a tab, Ctrl+W closes one, Ctrl+Tab goes to the next, Ctrl+Shift+N a private window,
/// Ctrl+Shift+Delete its history, F11 the full screen. A page gives them to no action.
fn browser_keeps(binding: Binding) -> bool {
    match binding {
        Binding::Key { key: Key::F11, .. } => true,
        Binding::Key {
            key,
            command: true,
            shift,
        } => match key {
            Key::N | Key::T | Key::W | Key::Tab => true,
            Key::S | Key::Delete => shift,
            _ => false,
        },
        _ => false,
    }
}

/// Where `Keyboard::publish` leaves the page flag in the context.
fn page_flag() -> Id {
    Id::new("asciitect-keyboard-in-page")
}

impl Keyboard {
    /// The table as the desktop app writes it, on a PC.
    pub const DESKTOP: Self = Self {
        browser: false,
        mac: false,
    };
    /// The table as a page offers it, on a PC.
    pub const BROWSER: Self = Self {
        browser: true,
        mac: false,
    };

    /// Where the window drawn in `ctx` lives: the operating system `ctx` was told about, and
    /// whether the window said it is a page (`publish`).
    pub fn of(ctx: &Context) -> Self {
        Self {
            browser: ctx
                .data(|data| data.get_temp::<bool>(page_flag()))
                .unwrap_or(false),
            mac: ctx.os().is_mac(),
        }
    }

    /// Tells everything drawn in `ctx` whether the window is a page.
    pub fn publish(ctx: &Context, browser: bool) {
        ctx.data_mut(|data| data.insert_temp(page_flag(), browser));
    }

    /// Whether `action` exists here.
    pub fn offers(self, action: Action) -> bool {
        !(self.browser && action == Action::SaveAs)
    }

    /// The actions of the table that exist here, in the table's order.
    pub fn actions(self) -> impl Iterator<Item = Action> {
        Action::ALL
            .into_iter()
            .filter(move |action| self.offers(*action))
    }

    /// The two keys of `action` here; a slot is `None` when it is empty or when the browser
    /// keeps that key.
    pub fn keys(self, action: Action) -> [Option<Binding>; 2] {
        if !self.offers(action) {
            return [None, None];
        }
        action
            .keys()
            .map(|key| key.filter(|key| !(self.browser && browser_keeps(*key))))
    }

    /// The first key of `action` here, the one a tooltip tells; `None` when it has none.
    pub fn first_key(self, action: Action) -> Option<Binding> {
        self.keys(action).into_iter().flatten().next()
    }

    /// "Label: what it does (Shortcut)", without the key when the action has none here.
    pub fn tip(self, action: Action) -> String {
        self.tip_as(action, &action.label(), &action.what())
    }

    /// How the keys of two actions that do the two halves of a thing are written: "[ / ]".
    pub fn pair(self, first: Action, second: Action) -> Option<String> {
        let first = self.describe(self.first_key(first)?);
        let second = self.describe(self.first_key(second)?);
        Some(ShortcutText::KeyPair { first, second }.to_string())
    }

    /// The name of `action` and its key, "Lasso (Q)", or the name alone when it has none here.
    pub fn named(self, action: Action) -> String {
        match self.first_key(action) {
            Some(binding) => ShortcutText::NameKey {
                name: action.label(),
                key: self.describe(binding),
            }
            .to_string(),
            None => action.label(),
        }
    }

    /// The tooltip of a button that says `name` and `what` in its own words for `action`, with
    /// the key of the action: Play and Pause share one key, say.
    pub fn tip_as(self, action: Action, name: &str, what: &str) -> String {
        let key = self.first_key(action).map(|binding| self.describe(binding));
        tip(name, what, key.as_deref())
    }

    /// The action bound to a key press here, by the key. Ctrl and Shift must match exactly; Alt
    /// never matches. A bare Backspace that has no action of its own does what the Delete key
    /// does: the key a Mac calls "delete" sends Backspace, and a Mac has no other Delete.
    pub fn resolve(self, key: Key, modifiers: Modifiers) -> Option<Action> {
        if modifiers.alt {
            return None;
        }
        let action_of = |key| {
            let pressed = Some(Binding::Key {
                key,
                command: modifiers.command,
                shift: modifiers.shift,
            });
            Action::ALL
                .into_iter()
                .find(|action| self.keys(*action).contains(&pressed))
        };
        action_of(key)
            .or_else(|| {
                if key == Key::Backspace && !modifiers.any() {
                    action_of(Key::Delete)
                } else {
                    None
                }
            })
            .or_else(|| self.typed_by_key(key, modifiers))
    }

    /// The action holding the sign a bare key types (`[` on its key, `,`, `.`). A stopgap until
    /// the dispatch reads the typed character and the key position apart: it keeps a press
    /// alone, with no text event after it (a page), acting like the sign.
    fn typed_by_key(self, key: Key, modifiers: Modifiers) -> Option<Action> {
        if modifiers.command || modifiers.ctrl || modifiers.alt {
            return None;
        }
        self.typed(key.symbol_or_name())
    }

    /// The action a typed text stands for here: a single character that a sign binding holds.
    pub fn typed(self, text: &str) -> Option<Action> {
        let mut chars = text.chars();
        let sign = Some(Binding::Char(chars.next()?));
        if chars.next().is_some() {
            return None;
        }
        Action::ALL
            .into_iter()
            .find(|action| self.keys(*action).contains(&sign))
    }
}

/// A tooltip: "Name: what it does (Key)", without the key when there is none. Every button
/// says it this way, an action of the table or not (Enter for Apply, Esc for Cancel).
pub fn tip(name: &str, what: &str, key: Option<&str>) -> String {
    let (name, what) = (name.to_owned(), what.to_owned());
    match key {
        Some(key) => ShortcutText::Tip {
            name,
            what,
            key: key.to_owned(),
        },
        None => ShortcutText::TipNoKey { name, what },
    }
    .to_string()
}

/// How a binding is written in tooltips on the desktop, e.g. "Ctrl+Shift+S".
pub fn describe(binding: Binding) -> String {
    Keyboard::DESKTOP.describe(binding)
}

/// The action bound to a key press on the desktop.
pub fn resolve(key: Key, modifiers: Modifiers) -> Option<Action> {
    Keyboard::DESKTOP.resolve(key, modifiers)
}

/// Whether the browser must be kept from acting on this key press: the table owns the key and
/// the browser has no business with it (F1 opens its help, Ctrl+E searches from the address bar).
/// Ctrl+N and Ctrl+Shift+S are not in the page's table: the browser keeps them.
///
/// Copy, cut and paste stay with the browser: it turns them into the clipboard events that
/// carry the text. A plain character key stays with it too: stopping its default action would
/// also stop the text the browser derives from it, which a text field needs. `names_a_character`
/// tells those keys (`"e"`) from the named ones (`"F1"`, `"Delete"`).
pub fn belongs_to_page(key: Key, modifiers: Modifiers, names_a_character: bool) -> bool {
    match Keyboard::BROWSER.resolve(key, modifiers) {
        None | Some(Action::Cut | Action::Copy | Action::Paste) => false,
        Some(_) => modifiers.command || !names_a_character,
    }
}
