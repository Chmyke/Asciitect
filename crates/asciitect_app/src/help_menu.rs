//! The help menu: a short list that opens under the "?" button of the top bar. Like every menu
//! of the program (rule of 2026-11-08), the keyboard reaches all of it: the Help shortcut opens
//! it, the arrows move, Enter chooses, Escape closes; each entry is an action of the shortcut
//! table, so a key can also reach it directly.

use eframe::egui::{self, Context, Id, Rect, pos2};

use crate::action_menu::{self, Menu, Place};

use crate::dialogs::Answer;
use crate::shortcuts::Action;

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

/// Shows the menu with the row `selected` highlighted, under the "?" button; returns the answer
/// once an entry is chosen or the menu is dismissed (see `action_menu::show`).
pub fn show(ctx: &Context, selected: &mut usize, fresh: bool) -> Option<Answer> {
    let screen = ctx.content_rect();
    let button = ctx
        .data(|data| data.get_temp::<Rect>(anchor_id()))
        .unwrap_or(Rect::from_min_size(screen.right_top(), egui::Vec2::ZERO));
    // Under the button, its right edge on the button's: the menu never spills out of the window.
    let menu = Menu {
        id: "help_menu", // text-ok: an id
        entries: &ENTRIES,
        opener: Action::Help,
        place: Place::RightTop(pos2(button.right(), button.bottom() + 4.0)),
    };
    action_menu::show(ctx, &menu, selected, fresh)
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
    fn every_entry_is_an_action_with_a_name() {
        for action in ENTRIES {
            assert!(Action::ALL.contains(&action));
            assert!(!action.label().is_empty());
        }
    }
}
