//! The shortcut editor: every action with its two keys, to change, clear or reset. Each change
//! takes effect at once (the table is the one the window and the page's key listener read, and
//! the preferences keep what differs from the defaults).
//!
//! The window has a size of its own and never changes it: the search and the chips above, the
//! list that scrolls in a region of fixed size, the footer below. What comes and goes (the line
//! that offers a taken key, the question before "Reset all", a refusal) takes a place that is
//! kept for it or lies inside the list.

use asciitect_text::{CommonText, Phrase, ShortcutText};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Event, EventFilter, FontId, Id, Key, Layout, Modifiers,
    Pos2, Rect, Response, RichText, ScrollArea, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui,
    UiBuilder, WidgetInfo, WidgetType, vec2,
};

use crate::dialogs::{Answer, shortcut_matches};
use crate::icons::{self, Icon};
use crate::shortcuts::{
    Action, Binding, Group, Keyboard, Taken, assign, digit_of, in_the_way, is_default, reset,
    reset_bindings, take,
};
use crate::theme;
use crate::widgets;

/// The width of the content of the window, in points.
const WIDTH: f32 = 780.0;
/// The height of the list that scrolls, in points.
const LIST_HEIGHT: f32 = 320.0;
/// The height of the line of column titles, in points.
const HEADER_HEIGHT: f32 = 26.0;
/// The height of a row of an action, and of the title of a group, in points.
const ROW_HEIGHT: f32 = 30.0;
/// The lines that offer a taken key: a sentence for each holder of the key, then the buttons.
const CONFLICT_LINE: f32 = 22.0;
const CONFLICT_BUTTONS: f32 = 38.0;
const CONFLICT_PAD: f32 = 6.0;
/// The width of the column of icons, of each of the two columns of keys, and of the one of the
/// button that restores an action, in points.
const ICON_WIDTH: f32 = 30.0;
const KEY_WIDTH: f32 = 170.0;
const RESET_WIDTH: f32 = 36.0;

const CONFLICT_FILL: Color32 = Color32::from_rgb(48, 15, 18);

/// Which actions the list shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Filter {
    All,
    /// The actions whose keys are not the ones they come with.
    Changed,
    /// The actions that have no key at all.
    NoKey,
}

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
    fn text(self) -> String {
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

/// A sign key: the character it types is what a shortcut on it means, whatever produced it.
fn sign_of(key: Key) -> Option<char> {
    Some(match key {
        Key::Colon => ':',
        Key::Comma => ',',
        Key::Minus => '-',
        Key::Period => '.',
        Key::Plus => '+',
        Key::Equals => '=',
        Key::Semicolon => ';',
        Key::Backslash => '\\',
        Key::Slash => '/',
        Key::Pipe => '|',
        Key::Questionmark => '?',
        Key::Exclamationmark => '!',
        Key::OpenBracket => '[',
        Key::CloseBracket => ']',
        Key::OpenCurlyBracket => '{',
        Key::CloseCurlyBracket => '}',
        Key::Backtick => '`',
        Key::Quote => '\'',
        _ => return None,
    })
}

/// The one character a text of the frame holds, when it is a sign worth keeping.
fn typed_sign(text: &str) -> Option<char> {
    let mut chars = text.chars();
    let sign = chars.next()?;
    (chars.next().is_none() && !sign.is_control() && !sign.is_whitespace()).then_some(sign)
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
    let shift = modifiers.shift;
    if !modifiers.command
        && let Some(digit) = digit_of(physical.unwrap_or(key))
    {
        return finish(Binding::Digit { digit, shift }, keys);
    }
    let is_letter = key.name().len() == 1 && key.name().bytes().all(|b| b.is_ascii_alphabetic());
    if !modifiers.command
        && !is_letter
        && sign_of(key).is_some()
        && let Some(sign) = text.or(sign_of(key))
    {
        return finish(Binding::Char(sign), keys);
    }
    finish(
        Binding::Key {
            key,
            command: modifiers.command,
            shift,
        },
        keys,
    )
}

/// What a key taken from other actions costs them, one sentence for each holder: who holds the
/// key and, for the Shift variant of a key, that using it removes that key from its action.
pub fn conflict_sentences(keys: Keyboard, binding: Binding, blockers: &[Taken]) -> Vec<String> {
    blockers
        .iter()
        .map(|taken| {
            let action = taken.action.label();
            // The key the holder has in its slot; what is taken is that key, or its Shift variant.
            let held = taken.action.keys()[taken.slot].unwrap_or(binding);
            if taken.derived {
                ShortcutText::ShiftVariantTakes {
                    key: keys.describe(held.shifted().unwrap_or(binding)),
                    action,
                    base: keys.describe(held),
                }
            } else {
                ShortcutText::UsedBy {
                    key: keys.describe(held),
                    action,
                }
            }
            .to_string()
        })
        .collect()
}

/// The state of the editor between two frames.
#[derive(Debug)]
pub struct ShortcutEditor {
    query: String,
    filter: Filter,
    /// The slot (0 or 1) of an action that waits for its key.
    capture: Option<(Action, usize)>,
    /// A key another action holds: the slot it was meant for, the key and who holds it. Nothing
    /// changes until the person chooses.
    conflict: Option<(Action, usize, Binding, Vec<Taken>)>,
    /// "Reset all" asked, and not yet confirmed.
    confirm_reset: bool,
    refusal: Option<Refusal>,
    /// Not shown yet: the first frame gives the search field the focus.
    fresh: bool,
    /// The conflict line was just opened: it scrolls into view and takes the focus.
    reveal: bool,
    /// The slot to give the focus back to, once the line that had it is gone.
    refocus: Option<Id>,
}

impl Default for ShortcutEditor {
    fn default() -> Self {
        Self::new()
    }
}

/// The actions the editor lists here: a page has neither New (the browser keeps Ctrl+N) nor
/// Save as (a window asks for the name instead).
fn listed(keys: Keyboard) -> impl Iterator<Item = Action> {
    keys.actions()
        .filter(move |action| !(keys.browser && *action == Action::New))
}

fn has_no_key(keys: Keyboard, action: Action) -> bool {
    keys.keys(action) == [None, None]
}

fn slot_id(action: Action, slot: usize) -> Id {
    Id::new(("shortcut-slot", action as usize, slot)) // text-ok
}

impl ShortcutEditor {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            filter: Filter::All,
            capture: None,
            conflict: None,
            confirm_reset: false,
            refusal: None,
            fresh: true,
            reveal: false,
            refocus: None,
        }
    }

    /// Whether `action` shows under the search and the filter.
    fn shows(&self, keys: Keyboard, action: Action) -> bool {
        let keep = match self.filter {
            Filter::All => true,
            Filter::Changed => !is_default(action),
            Filter::NoKey => has_no_key(keys, action),
        };
        let [first, second] = keys
            .keys(action)
            .map(|key| key.map(|key| keys.describe(key)));
        keep && (shortcut_matches(&self.query, &action.label(), &first.unwrap_or_default())
            || shortcut_matches(&self.query, "", &second.unwrap_or_default()))
    }

    /// The window. Returns `Answer::Cancel` once it is done with.
    pub fn show(&mut self, ui: &mut Ui, keys: Keyboard) -> Option<Answer> {
        ui.set_width(WIDTH);
        self.read_keys(ui, keys);
        ui.heading(ShortcutText::EditorTitle.show());
        self.search_and_filters(ui, keys);
        self.list(ui, keys);
        self.footer(ui)
    }

    /// Takes the keys of the frame that are the editor's: the one a slot waits for, Escape that
    /// cancels the line or the question that is open instead of closing the window.
    fn read_keys(&mut self, ui: &mut Ui, keys: Keyboard) {
        if let Some((action, slot)) = self.capture {
            let events = ui.input(|input| input.events.clone());
            // Escape cancels the capture, never the window.
            ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
            let captured = capture(&events, keys);
            if captured != Captured::Wait {
                // What was pressed is the slot's: the focused button must not act on it.
                ui.input_mut(|input| {
                    input
                        .events
                        .retain(|event| !matches!(event, Event::Key { .. } | Event::Text(_)));
                });
            }
            match captured {
                Captured::Wait => {}
                Captured::Cancel => {
                    self.capture = None;
                    self.refusal = None;
                }
                Captured::Clear => {
                    let _ = assign(action, slot, None);
                    self.capture = None;
                    self.refusal = None;
                }
                Captured::Got(binding) => {
                    self.capture = None;
                    self.refusal = None;
                    let blockers = in_the_way(action, slot, binding);
                    if blockers.is_empty() {
                        let _ = assign(action, slot, Some(binding));
                    } else {
                        self.conflict = Some((action, slot, binding, blockers));
                        self.reveal = true;
                    }
                }
                Captured::Refused(refusal) => self.refusal = Some(refusal),
            }
        } else if (self.conflict.is_some() || self.confirm_reset)
            && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape))
        {
            if let Some((action, slot, ..)) = self.conflict.take() {
                self.refocus = Some(slot_id(action, slot));
            }
            self.confirm_reset = false;
        }
    }

    fn search_and_filters(&mut self, ui: &mut Ui, keys: Keyboard) {
        let counts = {
            let mut changed = 0;
            let mut without = 0;
            for action in listed(keys) {
                changed += usize::from(!is_default(action));
                without += usize::from(has_no_key(keys, action));
            }
            [None, Some(changed), Some(without)]
        };
        ui.add_space(2.0);
        widgets::row(ui, |ui| {
            let hint = ShortcutText::EditorSearch.show().into_owned();
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text(hint.as_str())
                    .desired_width(300.0),
            );
            field.widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, true, hint.as_str()));
            if std::mem::take(&mut self.fresh) {
                field.request_focus();
            }
            let chips = [
                (Filter::All, ShortcutText::FilterAll),
                (Filter::Changed, ShortcutText::FilterChanged),
                (Filter::NoKey, ShortcutText::NoKey),
            ];
            for ((filter, label), count) in chips.into_iter().zip(counts) {
                if chip(ui, &label.show(), count, self.filter == filter) {
                    self.filter = filter;
                }
            }
        });
        ui.add_space(2.0);
    }

    fn list(&mut self, ui: &mut Ui, keys: Keyboard) {
        let size = vec2(WIDTH, HEADER_HEIGHT + LIST_HEIGHT);
        let (frame, _) = ui.allocate_exact_size(size, Sense::hover());
        ui.painter().rect_stroke(
            frame,
            CornerRadius::same(4),
            Stroke::new(1.0, theme::LINE),
            StrokeKind::Inside,
        );
        let inner = frame.shrink(1.0);
        let mut region = ui.new_child(
            UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::top_down(Align::Min)),
        );
        region.set_clip_rect(inner.intersect(ui.clip_rect()));
        let ui = &mut region;
        ui.spacing_mut().item_spacing.y = 0.0;
        // The bar of the list takes room of its own: the titles stand over the same columns.
        let width = inner.width() - ui.spacing().scroll.allocated_width();
        self.titles(ui, width);
        ScrollArea::vertical()
            .id_salt("shortcut-list") // text-ok
            .auto_shrink(false)
            .max_height(LIST_HEIGHT - 2.0)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let mut any = false;
                // The rows in the order they are listed: the arrows go from one to the next.
                let order: Vec<Action> = Group::ALL
                    .into_iter()
                    .flat_map(|group| {
                        listed(keys)
                            .filter(|action| action.group() == group)
                            .collect::<Vec<_>>()
                    })
                    .filter(|action| self.shows(keys, *action))
                    .collect();
                for group in Group::ALL {
                    let actions: Vec<Action> = listed(keys)
                        .filter(|action| action.group() == group && self.shows(keys, *action))
                        .collect();
                    if actions.is_empty() {
                        continue;
                    }
                    any = true;
                    group_title(ui, width, &group.label());
                    for action in actions {
                        self.row(ui, keys, action, width, &order);
                    }
                }
                if !any {
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        ui.weak(ShortcutText::NoActionMatches.show());
                    });
                }
            });
    }

    /// The titles of the columns.
    fn titles(&self, ui: &mut Ui, width: f32) {
        let (rect, _) = ui.allocate_exact_size(vec2(width, HEADER_HEIGHT), Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::ZERO, theme::CARD2);
        let columns = Columns::new(rect);
        let font = TextStyle::Body.resolve(ui.style());
        for (at, text) in [
            (columns.name.left(), ShortcutText::ColAction),
            (columns.keys[0].left() + 8.0, ShortcutText::ColKey),
            (columns.keys[1].left() + 8.0, ShortcutText::ColOtherKey),
        ] {
            ui.painter().text(
                Pos2::new(at, rect.center().y),
                egui::Align2::LEFT_CENTER,
                text.show(),
                font.clone(),
                theme::DIM,
            );
        }
    }

    fn row(&mut self, ui: &mut Ui, keys: Keyboard, action: Action, width: f32, order: &[Action]) {
        ui.push_id(action.id(), |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_HEIGHT), Sense::hover());
            let columns = Columns::new(rect);
            let waiting = self.capture.map(|(a, slot)| (a == action).then_some(slot));
            let refused = self
                .conflict
                .as_ref()
                .map(|(a, slot, ..)| (*a == action).then_some(*slot));
            let pointed = ui.rect_contains_pointer(rect);
            if pointed || waiting.flatten().is_some() || refused.flatten().is_some() {
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::ZERO,
                    theme::CARD2.gamma_multiply(0.6),
                );
            }
            if let Some(icon) = action.icon() {
                icons::paint(ui.painter(), columns.icon, icon, theme::TEXT);
            }
            let name = ui
                .scope_builder(
                    UiBuilder::new()
                        .max_rect(columns.name)
                        .layout(Layout::left_to_right(Align::Center)),
                    |ui| ui.label(action.label()),
                )
                .inner;
            if !is_default(action) {
                let dot = Pos2::new(name.rect.right() + 9.0, rect.center().y);
                ui.painter().circle_filled(dot, 3.0, theme::AMBER);
            }
            let bare = has_no_key(keys, action);
            let slots = keys.keys(action);
            for (slot, binding) in slots.into_iter().enumerate() {
                let state = if waiting.flatten() == Some(slot) {
                    SlotState::Waiting
                } else if refused.flatten() == Some(slot) {
                    SlotState::Refused
                } else {
                    SlotState::Resting
                };
                let shown = match (&self.conflict, state) {
                    (Some((_, _, binding, _)), SlotState::Refused) => Some(*binding),
                    _ => binding,
                };
                let response = key_slot(
                    ui,
                    columns.keys[slot],
                    SlotView {
                        action,
                        slot,
                        label: keys.describe_opt(shown),
                        bare: bare && slot == 0,
                        state,
                    },
                );
                if self.refocus == Some(response.id) {
                    response.request_focus();
                    response.scroll_to_me(None);
                    self.refocus = None;
                }
                // Up and down go to the same column of the row before or after, which the row
                // then scrolls into view; egui's own move between widgets is not used.
                if response.has_focus() && state != SlotState::Waiting {
                    ui.memory_mut(|memory| {
                        memory.set_focus_lock_filter(
                            response.id,
                            EventFilter {
                                vertical_arrows: true,
                                ..EventFilter::default()
                            },
                        );
                    });
                    let step = ui.input_mut(|input| {
                        if input.consume_key(Modifiers::NONE, Key::ArrowDown) {
                            Some(1)
                        } else if input.consume_key(Modifiers::NONE, Key::ArrowUp) {
                            Some(-1)
                        } else {
                            None
                        }
                    });
                    let here = order.iter().position(|other| *other == action);
                    if let (Some(step), Some(here)) = (step, here)
                        && let Some(next) =
                            here.checked_add_signed(step).and_then(|at| order.get(at))
                    {
                        self.refocus = Some(slot_id(*next, slot));
                        ui.ctx().request_repaint();
                    }
                }
                if response.clicked() {
                    response.request_focus();
                    self.capture = Some((action, slot));
                    self.conflict = None;
                    self.refusal = None;
                    self.confirm_reset = false;
                }
                if state == SlotState::Waiting {
                    ui.memory_mut(|memory| {
                        memory.set_focus_lock_filter(
                            response.id,
                            EventFilter {
                                tab: true,
                                horizontal_arrows: true,
                                vertical_arrows: true,
                                escape: true,
                            },
                        );
                    });
                }
            }
            let restore = {
                let name = format!("{}: {}", ShortcutText::Reset.show(), action.label());
                let tip = crate::shortcuts::tip(
                    &ShortcutText::Reset.show(),
                    &ShortcutText::WhatResetOne.show(),
                    None,
                );
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(columns.reset)
                        .layout(Layout::centered_and_justified(egui::Direction::TopDown)),
                    |ui| {
                        icons::button_sized(
                            ui,
                            Icon::Reset,
                            24.0,
                            &name,
                            &tip,
                            false,
                            !is_default(action),
                        )
                    },
                )
                .inner
            };
            if restore.clicked() {
                reset(action);
                self.conflict = None;
            }
        });
        if let Some((target, slot, binding, blockers)) = self.conflict.clone()
            && target == action
        {
            self.conflict_line(ui, keys, (action, slot), binding, &blockers, width);
        }
    }

    /// The lines under the row of a slot that was given a key other actions hold: one sentence
    /// for each, then the choice.
    fn conflict_line(
        &mut self,
        ui: &mut Ui,
        keys: Keyboard,
        (action, slot): (Action, usize),
        binding: Binding,
        blockers: &[Taken],
        width: f32,
    ) {
        let sentences = conflict_sentences(keys, binding, blockers);
        let height = 2.0 * CONFLICT_PAD + CONFLICT_LINE * sentences.len() as f32 + CONFLICT_BUTTONS;
        let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::ZERO, CONFLICT_FILL);
        painter.hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, theme::RED));
        // A warning sign: a triangle with its mark.
        let sign = Rect::from_center_size(
            Pos2::new(
                rect.left() + 20.0 + ICON_WIDTH / 2.0,
                rect.top() + CONFLICT_PAD + CONFLICT_LINE / 2.0,
            ),
            vec2(16.0, 14.0),
        );
        painter.add(Shape::closed_line(
            vec![sign.center_top(), sign.right_bottom(), sign.left_bottom()],
            Stroke::new(1.5, theme::RED),
        ));
        painter.text(
            sign.center() + vec2(0.0, 2.0),
            egui::Align2::CENTER_CENTER,
            "!",
            FontId::proportional(10.0),
            theme::RED,
        );
        let mut chosen = None;
        let text_left = rect.left() + 20.0 + ICON_WIDTH + 4.0;
        for (at, sentence) in sentences.iter().enumerate() {
            let top = rect.top() + CONFLICT_PAD + CONFLICT_LINE * at as f32;
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(Rect::from_min_max(
                        Pos2::new(text_left, top),
                        Pos2::new(rect.right() - 8.0, top + CONFLICT_LINE),
                    ))
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| ui.label(sentence.as_str()),
            );
        }
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(Rect::from_min_max(
                    Pos2::new(
                        rect.left() + 8.0,
                        rect.bottom() - CONFLICT_BUTTONS - CONFLICT_PAD,
                    ),
                    Pos2::new(rect.right() - 8.0, rect.bottom() - CONFLICT_PAD),
                ))
                .layout(Layout::right_to_left(Align::Center)),
            |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if ui.button(CommonText::Cancel.show()).clicked() {
                    chosen = Some(false);
                }
                let here = ui.button(ShortcutText::UseItHere.show());
                if std::mem::take(&mut self.reveal) {
                    here.request_focus();
                    here.scroll_to_me(None);
                }
                if here.clicked() {
                    chosen = Some(true);
                }
            },
        );
        match chosen {
            Some(true) => {
                take(action, slot, binding);
                self.conflict = None;
                self.refocus = Some(slot_id(action, slot));
            }
            Some(false) => {
                self.conflict = None;
                self.refocus = Some(slot_id(action, slot));
            }
            None => {}
        }
    }

    fn footer(&mut self, ui: &mut Ui) -> Option<Answer> {
        ui.add_space(6.0);
        let reset_all = ShortcutText::ResetAll.show().into_owned();
        let confirm = ShortcutText::Reset.show().into_owned();
        let cancel = CommonText::Cancel.show().into_owned();
        let done = ShortcutText::EditorDone.show().into_owned();
        let spacing = ui.spacing().item_spacing.x;
        let done_size = widgets::button_size(ui, &[done.as_str()]);
        let all_size = widgets::button_size(ui, &[reset_all.as_str()]);
        let confirm_size = widgets::button_size(ui, &[confirm.as_str()]);
        let cancel_size = widgets::button_size(ui, &[cancel.as_str()]);
        // Reset all and its question share a place, so that Done never moves.
        let cluster = all_size.x.max(confirm_size.x + spacing + cancel_size.x);
        let height = done_size.y;
        let hint_width = WIDTH - done_size.x - cluster - 2.0 * spacing;
        let mut answer = None;
        ui.allocate_ui_with_layout(
            vec2(WIDTH, height),
            Layout::right_to_left(Align::Center),
            |ui| {
                if ui
                    .add_sized(done_size, egui::Button::new(done.as_str()))
                    .clicked()
                {
                    answer = Some(Answer::Cancel);
                }
                ui.allocate_ui_with_layout(
                    vec2(cluster, height),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        if self.confirm_reset {
                            if ui
                                .add_sized(cancel_size, egui::Button::new(cancel.as_str()))
                                .clicked()
                            {
                                self.confirm_reset = false;
                            }
                            if ui
                                .add_sized(confirm_size, egui::Button::new(confirm.as_str()))
                                .clicked()
                            {
                                reset_bindings();
                                self.confirm_reset = false;
                                self.conflict = None;
                                self.capture = None;
                                self.refusal = None;
                            }
                        } else {
                            let tip = crate::shortcuts::tip(
                                &reset_all,
                                &ShortcutText::WhatResetAll.show(),
                                None,
                            );
                            let button = ui
                                .add_sized(all_size, egui::Button::new(reset_all.as_str()))
                                .on_hover_text(tip);
                            if button.clicked() {
                                self.confirm_reset = true;
                                self.capture = None;
                                self.conflict = None;
                            }
                        }
                    },
                );
                ui.allocate_ui_with_layout(
                    vec2(hint_width, height),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        if self.confirm_reset {
                            ui.label(ShortcutText::ConfirmResetAll.show());
                        } else if let Some(refusal) = self.refusal {
                            ui.label(RichText::new(refusal.text()).color(theme::AMBER));
                        } else {
                            ui.weak(ShortcutText::EditorHint.show());
                        }
                    },
                );
            },
        );
        answer
    }
}

/// Where the parts of a row stand in `rect`.
struct Columns {
    icon: Rect,
    name: Rect,
    keys: [Rect; 2],
    reset: Rect,
}

impl Columns {
    fn new(rect: Rect) -> Self {
        let reset = Rect::from_min_max(
            Pos2::new(rect.right() - RESET_WIDTH, rect.top()),
            rect.right_bottom(),
        );
        let second = Rect::from_min_max(
            Pos2::new(reset.left() - KEY_WIDTH, rect.top()),
            Pos2::new(reset.left() - 8.0, rect.bottom()),
        );
        let first = second.translate(vec2(-(KEY_WIDTH + 8.0), 0.0));
        let icon = Rect::from_min_size(rect.min + vec2(8.0, 0.0), vec2(ICON_WIDTH, rect.height()));
        let name = Rect::from_min_max(
            Pos2::new(icon.right() + 4.0, rect.top()),
            Pos2::new(first.left() - 8.0, rect.bottom()),
        );
        Self {
            icon,
            name,
            keys: [first, second],
            reset,
        }
    }
}

/// The title of a group of actions.
fn group_title(ui: &mut Ui, width: f32, title: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, ROW_HEIGHT), Sense::hover());
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect.with_min_x(rect.left() + 12.0))
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.label(
                RichText::new(title.to_uppercase())
                    .color(theme::BLUE)
                    .strong(),
            )
        },
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SlotState {
    Resting,
    /// "Press a key…"
    Waiting,
    /// The key it was given is held by another action.
    Refused,
}

struct SlotView {
    action: Action,
    slot: usize,
    /// The key written, `None` for an empty slot.
    label: Option<String>,
    /// The action has no key at all, and this is its first slot.
    bare: bool,
    state: SlotState,
}

/// A slot of the row: a key cap, "Add key", "No key", "Press a key…" or the key that was
/// refused, in red.
fn key_slot(ui: &mut Ui, rect: Rect, view: SlotView) -> Response {
    let rect = Rect::from_center_size(rect.center(), vec2(rect.width(), ROW_HEIGHT - 6.0));
    let response = ui.interact(rect, slot_id(view.action, view.slot), Sense::click());
    let which = if view.slot == 0 {
        ShortcutText::ColKey
    } else {
        ShortcutText::ColOtherKey
    };
    response.widget_info(|| {
        let mut info = WidgetInfo::labeled(
            WidgetType::Button,
            true,
            format!("{}: {}", view.action.label(), which.show()),
        );
        info.current_text_value = Some(view.label.clone().unwrap_or_default());
        info
    });
    let painter = ui.painter();
    let focused = response.has_focus();
    let outline = match view.state {
        SlotState::Waiting => Some(theme::BLUE),
        SlotState::Refused => Some(theme::RED),
        SlotState::Resting if focused || response.hovered() => Some(theme::LINE),
        SlotState::Resting => None,
    };
    if let Some(color) = outline {
        painter.rect_stroke(
            rect,
            CornerRadius::same(4),
            Stroke::new(1.0, if focused { theme::BLUE } else { color }),
            StrokeKind::Inside,
        );
    }
    let at = Pos2::new(rect.left() + 8.0, rect.center().y);
    let body = TextStyle::Body.resolve(ui.style());
    match (view.state, &view.label) {
        (SlotState::Waiting, _) => {
            painter.text(
                at,
                egui::Align2::LEFT_CENTER,
                ShortcutText::PressAKey.show(),
                body,
                theme::BLUE,
            );
        }
        (_, Some(text)) => {
            let font = TextStyle::Monospace.resolve(ui.style());
            let galley = painter.layout_no_wrap(text.clone(), font, theme::TEXT);
            let cap = Rect::from_min_size(
                Pos2::new(at.x, rect.center().y - galley.size().y / 2.0 - 2.0),
                galley.size() + vec2(10.0, 4.0),
            );
            painter.rect_filled(cap, CornerRadius::same(3), theme::CARD2);
            painter.rect_stroke(
                cap,
                CornerRadius::same(3),
                Stroke::new(1.0, theme::DIM),
                StrokeKind::Inside,
            );
            painter.galley(cap.min + vec2(5.0, 2.0), galley, theme::TEXT);
        }
        (_, None) if view.bare => {
            painter.text(
                at,
                egui::Align2::LEFT_CENTER,
                ShortcutText::NoKey.show(),
                body,
                theme::AMBER,
            );
        }
        (_, None) => {
            painter.text(
                at,
                egui::Align2::LEFT_CENTER,
                ShortcutText::AddKey.show(),
                body,
                theme::DIM.gamma_multiply(0.7),
            );
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A filter: its name and, when it counts something, the count in a mark of the width of three
/// digits, so that a count that grows moves nothing. Returns whether it was clicked.
fn chip(ui: &mut Ui, name: &str, count: Option<usize>, selected: bool) -> bool {
    let font = TextStyle::Body.resolve(ui.style());
    let text = ui
        .painter()
        .layout_no_wrap(name.to_owned(), font.clone(), theme::TEXT);
    let badge = ui
        .painter()
        .layout_no_wrap("000".to_owned(), font.clone(), theme::BG)
        .size();
    let pad = 14.0;
    let badge_room = count.map_or(0.0, |_| 8.0 + badge.x + 8.0);
    let size = vec2(
        pad + text.size().x + badge_room + pad,
        ui.spacing().interact_size.y.max(text.size().y + 12.0),
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        let mut info = WidgetInfo::selected(WidgetType::Button, true, selected, name);
        info.current_text_value = count.map(|count| count.to_string());
        info
    });
    let hot = selected || response.hovered() || response.has_focus();
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius::same(255),
        if selected { theme::CARD2 } else { theme::BG },
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(255),
        Stroke::new(1.0, if hot { theme::BLUE } else { theme::LINE }),
        StrokeKind::Inside,
    );
    painter.galley(
        Pos2::new(rect.left() + pad, rect.center().y - text.size().y / 2.0),
        text.clone(),
        theme::TEXT,
    );
    if let Some(count) = count {
        let center = Pos2::new(
            rect.left() + pad + text.size().x + 8.0 + badge.x / 2.0,
            rect.center().y,
        );
        let mark = Rect::from_center_size(center, vec2(badge.x + 4.0, badge.y.max(18.0)));
        painter.rect_filled(mark, CornerRadius::same(255), theme::AMBER);
        painter.text(
            center,
            egui::Align2::CENTER_CENTER,
            count.to_string(),
            font,
            theme::BG,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

impl Keyboard {
    /// How a key is written, or `None` for no key.
    fn describe_opt(self, binding: Option<Binding>) -> Option<String> {
        binding.map(|binding| self.describe(binding))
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
    fn the_sentences_name_each_holder_and_what_it_loses() {
        use crate::shortcuts::in_the_way;
        // Shift+Right is the Shift variant of the key of Cursor right, which would lose Right.
        let shift_right = Binding::Key {
            key: Key::ArrowRight,
            command: false,
            shift: true,
        };
        let blockers = in_the_way(Action::Pencil, 1, shift_right);
        assert_eq!(
            conflict_sentences(PC, shift_right, &blockers),
            ["Shift+→ comes with Cursor right (→). Using it here removes → from Cursor right."]
        );
        // A key and its Shift variant held by two actions: one sentence for each.
        let f9 = Binding::Key {
            key: Key::F9,
            command: false,
            shift: false,
        };
        crate::shortcuts::take(Action::Eraser, 0, f9);
        crate::shortcuts::take(Action::Fill, 0, f9.shifted().unwrap());
        let blockers = in_the_way(Action::CursorLeft, 1, f9);
        assert_eq!(
            conflict_sentences(PC, f9, &blockers),
            ["F9 is used by Eraser.", "Shift+F9 is used by Fill."]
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
}
