//! The help menu: a short list that opens under the "?" button of the top bar. Like every menu
//! of the program (rule of 2026-11-08), the keyboard reaches all of it: the Help shortcut opens
//! it, the arrows move, Enter chooses, Escape closes; each entry is an action of the shortcut
//! table, so a key can also reach it directly.

use eframe::egui::{self, Align2, Button, Color32, Context, Id, Key, Rect, Ui, vec2};

use crate::dialogs::Answer;
use crate::shortcuts::{Action, Keyboard};

/// The entries, in the order the menu lists them. Community links (Reddit, bug reports) and the
/// tutorials join when their page exists: the menu never leads to a page that is not there.
pub const ENTRIES: [Action; 4] = [
    Action::Shortcuts,
    Action::WhatsNew,
    Action::Website,
    Action::About,
];

/// The address of the program's page.
pub const WEBSITE: &str = "https://mickaelmancini.com/asciitect/"; // text-ok: an address

/// Where the "?" button last stood, which the menu opens under.
fn anchor_id() -> Id {
    Id::new("help_button") // text-ok: an id
}

/// Remembers where the "?" button stands this frame.
pub fn remember_anchor(ctx: &Context, button: Rect) {
    ctx.data_mut(|data| data.insert_temp(anchor_id(), button));
}

/// The row a key press moves the highlight to, from `selected`, round the ends.
fn moved(selected: usize, down: bool) -> usize {
    let count = ENTRIES.len();
    if down {
        (selected + 1) % count
    } else {
        (selected + count - 1) % count
    }
}

/// Shows the menu with the row `selected` highlighted; returns the answer once an entry is
/// chosen or the menu is dismissed (Escape, the Help shortcut again, a click outside). `fresh`
/// says the menu opens in this frame: the key press that opened it is not read again.
pub fn show(ctx: &Context, selected: &mut usize, fresh: bool) -> Option<Answer> {
    let keys = Keyboard::of(ctx);
    let mut answer = None;
    let (down, up, choose, again) = if fresh {
        (false, false, false, false)
    } else {
        ctx.input_mut(|input| {
            // The key that opened the menu closes it, whatever it was changed to.
            let again = input.events.iter().any(|event| {
                matches!(event, egui::Event::Key { key, pressed: true, modifiers, .. }
                if keys.resolve(*key, *modifiers) == Some(Action::Help))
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
        *selected = moved(*selected, true);
    }
    if up {
        *selected = moved(*selected, false);
    }
    if again {
        return Some(Answer::Cancel);
    }
    if choose {
        return Some(Answer::Perform(ENTRIES[*selected]));
    }
    let screen = ctx.content_rect();
    let button = ctx
        .data(|data| data.get_temp::<Rect>(anchor_id()))
        .unwrap_or(Rect::from_min_size(screen.right_top(), egui::Vec2::ZERO));
    // Under the button, its right edge on the button's: the menu never spills out of the window.
    let offset = vec2(
        button.right() - screen.right(),
        button.bottom() + 4.0 - screen.top(),
    );
    let area = egui::Modal::default_area(Id::new("help_menu")) // text-ok: an id
        .anchor(Align2::RIGHT_TOP, offset);
    let response = egui::Modal::new(Id::new("help_menu")) // text-ok: an id
        .area(area)
        // Nothing dims: a menu is not a question that stops the work.
        .backdrop_color(Color32::TRANSPARENT)
        .show(ctx, |ui| rows(ui, keys, selected));
    if let Some(action) = response.inner {
        answer = Some(Answer::Perform(action));
    }
    if answer.is_none() && response.should_close() {
        answer = Some(Answer::Cancel);
    }
    answer
}

/// The rows, each with the key that reaches its entry directly; the one under the pointer
/// becomes the highlighted one. Returns the entry clicked.
fn rows(ui: &mut Ui, keys: Keyboard, selected: &mut usize) -> Option<Action> {
    let mut clicked = None;
    let labels: Vec<String> = ENTRIES.iter().map(|action| action.label()).collect();
    let shortcuts: Vec<String> = ENTRIES
        .iter()
        .map(|&action| {
            keys.binding(action)
                .map(|binding| keys.describe(binding))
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
    for (index, (&action, (label, shortcut))) in ENTRIES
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
        if row.hovered() {
            *selected = index;
        }
        if row.clicked() {
            clicked = Some(action);
        }
    }
    clicked
}

/// Opens the program's page in the browser: in a page, the browser does it; on the desktop,
/// `follow` hands the address to the system.
pub fn open_website(ctx: &Context) {
    ctx.open_url(egui::OpenUrl::new_tab(WEBSITE));
}

/// Hands the addresses the frame asked to open to the system's browser. eframe does it only
/// with a dependency of its own (`webbrowser`), which the desktop does without: each system
/// has a command that opens an address.
#[cfg(not(target_arch = "wasm32"))]
pub fn follow(ctx: &Context) {
    let urls: Vec<String> = ctx.output_mut(|output| {
        let mut urls = Vec::new();
        output.commands.retain(|command| match command {
            egui::OutputCommand::OpenUrl(open) => {
                urls.push(open.url.clone());
                false
            }
            _ => true,
        });
        urls
    });
    for url in urls {
        // Only the program's own addresses go out: none comes from a file or the person.
        if url != WEBSITE {
            continue;
        }
        #[cfg(target_os = "windows")]
        let command = std::process::Command::new("rundll32") // text-ok: a command
            .args(["url.dll,FileProtocolHandler", &url]) // text-ok: its argument
            .spawn();
        #[cfg(target_os = "macos")]
        let command = std::process::Command::new("open").arg(&url).spawn(); // text-ok: a command
        #[cfg(all(unix, not(target_os = "macos")))]
        let command = std::process::Command::new("xdg-open").arg(&url).spawn(); // text-ok: a command
        if let Err(error) = command {
            eprintln!("could not open {url}: {error}"); // text-ok: a log line
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrows_go_round_the_ends() {
        assert_eq!(moved(0, true), 1);
        assert_eq!(moved(ENTRIES.len() - 1, true), 0);
        assert_eq!(moved(0, false), ENTRIES.len() - 1);
    }

    #[test]
    fn every_entry_is_an_action_with_a_name() {
        for action in ENTRIES {
            assert!(Action::ALL.contains(&action));
            assert!(!action.label().is_empty());
        }
    }
}
