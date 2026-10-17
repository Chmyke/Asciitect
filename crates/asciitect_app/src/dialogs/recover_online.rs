//! The window of the browser version that offers the copies of drawings which tabs now gone left
//! in the browser. It is the twin of the desktop's recovery window, in the same words, with a
//! second step that asks before the copies are deleted. Both steps are the same size, and nothing
//! in the window moves from one to the other.

use eframe::egui::{Color32, Key, Modifiers, TextStyle, Ui};

use super::{Answer, buttons};
use crate::browser::EarlierBackup;

/// The width of the window's text, in points, in both steps.
const WIDTH: f32 = 480.0;

/// What one step of the window says.
struct Words {
    title: String,
    /// The sentences under the title, one under the other: the first is shown as it is, the
    /// others as asides. In the offer the first says what the browser kept; in the question it
    /// says what deleting costs.
    lines: Vec<String>,
}

/// The words of the offer, or of the question that comes before the copies are deleted, for
/// `count` copies.
fn words(count: usize, confirming: bool) -> Words {
    let one = count == 1;
    if confirming {
        Words {
            title: if one {
                "Discard the backup?".to_owned()
            } else {
                format!("Discard {count} backups?")
            },
            lines: vec![
                if one {
                    "It cannot be recovered afterwards."
                } else {
                    "They cannot be recovered afterwards."
                }
                .to_owned(),
            ],
        }
    } else {
        Words {
            title: "Recover unsaved work".to_owned(),
            lines: vec![
                if one {
                    "This browser kept a backup of a drawing that was not downloaded.".to_owned()
                } else {
                    format!(
                        "This browser kept {count} backups of drawings that were not downloaded; \
                         the most recent opens, the others wait."
                    )
                },
                "A backup is a safety net, not a file: download the drawing to keep it.".to_owned(),
            ],
        }
    }
}

/// The height the sentences of `words` take when wrapped to `width`, one under the other.
fn text_height(ui: &Ui, words: &Words, width: f32) -> f32 {
    let font = TextStyle::Body.resolve(ui.style());
    let lines: f32 = words
        .lines
        .iter()
        .map(|line| {
            ui.painter()
                .layout(line.clone(), font.clone(), Color32::PLACEHOLDER, width)
                .size()
                .y
        })
        .sum();
    lines + ui.spacing().item_spacing.y * words.lines.len().saturating_sub(1) as f32
}

/// Shows the offer, or, when `confirming`, the question before the copies are deleted. Recover
/// opens the most recent copy, the last of `backups`.
pub(super) fn show(
    ui: &mut Ui,
    backups: &[EarlierBackup],
    confirming: &mut bool,
) -> Option<Answer> {
    // Escape goes back from the question to the offer. The window would close on it otherwise.
    if *confirming && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        *confirming = false;
    }
    let width = WIDTH.min(ui.ctx().content_rect().width() * 0.8);
    ui.set_width(width);
    let offer = words(backups.len(), false);
    let question = words(backups.len(), true);
    // Both steps take the room of the taller one, so the window keeps its size and its place.
    let height = text_height(ui, &offer, width).max(text_height(ui, &question, width));
    let shown = if *confirming { &question } else { &offer };
    ui.heading(&shown.title);
    ui.scope(|ui| {
        ui.set_min_height(height);
        for (at, line) in shown.lines.iter().enumerate() {
            if at == 0 {
                ui.label(line);
            } else {
                ui.weak(line);
            }
        }
    });
    if *confirming {
        match buttons(ui, &["Discard backups", "Back"])? {
            "Discard backups" => Some(Answer::DiscardOnlineBackups(
                backups.iter().map(|backup| backup.id.clone()).collect(),
            )),
            _ => {
                *confirming = false;
                None
            }
        }
    } else {
        match buttons(ui, &["Recover", "Discard backups", "Later"])? {
            "Recover" => backups
                .last()
                .map(|backup| Answer::RecoverOnline(backup.id.clone())),
            "Discard backups" => {
                *confirming = true;
                None
            }
            _ => Some(Answer::Cancel),
        }
    }
}
