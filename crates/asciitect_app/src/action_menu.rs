//! A menu of actions, as every menu of the program is (rule of 2026-11-08): the keyboard reaches
//! all of it. A shortcut opens it, the arrows move, Enter chooses, Escape closes; each entry is an
//! action of the shortcut table, so a key can also reach it directly. The help menu and the menu
//! of the selection are made of it.

use eframe::egui::{self, Align2, Button, Color32, Context, Id, Key, Pos2, Ui, vec2};

use crate::dialogs::Answer;
use crate::shortcuts::{Action, Keyboard};

/// Where a menu opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// Its top right corner at this point: under a button at the right of the window.
    RightTop(Pos2),
    /// Its top left corner at this point: where the pointer was.
    LeftTop(Pos2),
}

/// A menu being shown: its id, its entries and the action whose key opens and closes it.
pub struct Menu<'a> {
    pub id: &'a str,
    pub entries: &'a [Action],
    pub opener: Action,
    pub place: Place,
}

/// The row a key press moves the highlight to, from `selected`, round the ends of `count` rows.
pub fn moved(selected: usize, count: usize, down: bool) -> usize {
    if down {
        (selected + 1) % count
    } else {
        (selected + count - 1) % count
    }
}

/// Shows `menu` with the row `selected` highlighted; returns the answer once an entry is chosen
/// or the menu is dismissed (Escape, its key again, a click outside). `fresh` says the menu opens
/// in this frame: the key press that opened it is not read again.
pub fn show(ctx: &Context, menu: &Menu<'_>, selected: &mut usize, fresh: bool) -> Option<Answer> {
    let keys = Keyboard::of(ctx);
    let count = menu.entries.len();
    *selected = (*selected).min(count.saturating_sub(1));
    let (down, up, choose, again) = if fresh {
        (false, false, false, false)
    } else {
        ctx.input_mut(|input| {
            // The key that opened the menu closes it, whatever it was changed to.
            let again = input.events.iter().any(|event| {
                matches!(event, egui::Event::Key { key, pressed: true, modifiers, .. }
                if keys.resolve(*key, *modifiers) == Some(menu.opener))
            });
            (
                input.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                input.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
                input.consume_key(egui::Modifiers::NONE, Key::Enter)
                    || input.consume_key(egui::Modifiers::NONE, Key::Space),
                again,
            )
        })
    };
    if down {
        *selected = moved(*selected, count, true);
    }
    if up {
        *selected = moved(*selected, count, false);
    }
    if again {
        return Some(Answer::Cancel);
    }
    if choose {
        return Some(Answer::Perform(menu.entries[*selected]));
    }
    let screen = ctx.content_rect();
    let area = egui::Modal::default_area(Id::new(menu.id));
    let area = match menu.place {
        Place::RightTop(at) => area.anchor(
            Align2::RIGHT_TOP,
            vec2(at.x - screen.right(), at.y - screen.top()),
        ),
        // `constrain` keeps a menu opened near an edge inside the window.
        Place::LeftTop(at) => area.fixed_pos(at).constrain(true),
    };
    let response = egui::Modal::new(Id::new(menu.id))
        .area(area)
        // Nothing dims: a menu is not a question that stops the work.
        .backdrop_color(Color32::TRANSPARENT)
        .show(ctx, |ui| rows(ui, keys, menu.entries, selected));
    let mut answer = response.inner.map(Answer::Perform);
    if answer.is_none() && response.should_close() {
        answer = Some(Answer::Cancel);
    }
    answer
}

/// The rows, each with the key that reaches its entry directly; the one under the pointer
/// becomes the highlighted one. Returns the entry clicked.
fn rows(ui: &mut Ui, keys: Keyboard, entries: &[Action], selected: &mut usize) -> Option<Action> {
    let mut clicked = None;
    let labels: Vec<String> = entries.iter().map(|action| action.label()).collect();
    let shortcuts: Vec<String> = entries
        .iter()
        .map(|&action| {
            keys.first_key(action)
                .map(crate::shortcuts::describe)
                .unwrap_or_default()
        })
        .collect();
    // The widest name, a gap and the widest key: the menu keeps its width whatever the row.
    let style = egui::TextStyle::Button;
    let width = crate::widgets::widest(ui, &labels, style.clone()).x
        + crate::icons::MENU_PAD
        + crate::widgets::widest(ui, &shortcuts, style).x
        + 2.0 * ui.spacing().button_padding.x;
    ui.set_width(width);
    for (index, (&action, (label, shortcut))) in entries
        .iter()
        .zip(labels.iter().zip(&shortcuts))
        .enumerate()
    {
        let mut button =
            Button::selectable(index == *selected, label.as_str()).min_size(vec2(width, 0.0));
        // No empty key text: it would end the row's accessible name with a space.
        if !shortcut.is_empty() {
            button = button.shortcut_text(shortcut.as_str());
        }
        // Like every button: what the entry does, and its key.
        let row = ui.add(button).on_hover_text(keys.tip(action));
        // A pointer at rest under a menu that opens takes nothing from the keyboard: only a
        // pointer that moves onto a row highlights it.
        if row.hovered() && ui.input(|input| input.pointer.is_moving()) {
            *selected = index;
        }
        if row.clicked() {
            clicked = Some(action);
        }
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrows_go_round_the_ends() {
        assert_eq!(moved(0, 4, true), 1);
        assert_eq!(moved(3, 4, true), 0);
        assert_eq!(moved(0, 4, false), 3);
    }
}
