//! The shortcuts window (F1): every action with its icon and its keys, in four columns, all
//! visible at once. It is generated from the table of shortcuts, so it shows the keys the
//! person has now; only the pairing of sibling actions on one line (`Series`) is written here.
//!
//! The sheet never scrolls. When a language or a set of keys needs more room, the window's text
//! gets smaller, from `SIZES[0]` down to `SIZES[last]` points, and the first size that fits the
//! window is the one used. Searching dims the rows that do not match; nothing moves.

use asciitect_text::{CommonText, DialogText, Phrase, ShortcutText, ToolText};
use eframe::egui::{
    self, Align, Color32, CornerRadius, FontId, Key, Layout, Margin, RichText, Sense, Stroke,
    TextStyle, TextWrapMode, Ui, UiBuilder, WidgetInfo, WidgetType, vec2,
};

use crate::dialogs::shortcut_matches;
use crate::icons::{self, Icon};
use crate::shortcuts::{Action, Binding, Group, Keyboard};
use crate::theme;

/// The sizes of text the sheet tries, in points, the largest first. The smallest is the least
/// that stays readable.
pub const SIZES: [f32; 5] = [13.0, 12.5, 12.0, 11.5, 11.0];
/// The side of the icon of a row, in points.
const ICON: f32 = 16.0;
/// The room between the icon and the keys, between the keys and the name, between two keys.
const AFTER_ICON: f32 = 5.0;
const BEFORE_NAME: f32 = 8.0;
const BETWEEN_KEYS: f32 = 3.0;
/// The room between two columns, in points.
const COLUMN_GAP: f32 = 14.0;
/// The room kept around the window, in points.
const WINDOW_MARGIN: f32 = 12.0;
/// The height of the line of the title, in points.
const TITLE_HEIGHT: f32 = 34.0;
/// The width of the search field, in points.
const SEARCH_WIDTH: f32 = 150.0;
/// The padding of a key cap: inside, then its border, in points.
const CAP_PADDING_X: f32 = 4.0;
const CAP_PADDING_Y: f32 = 1.0;
const CAP_BORDER: f32 = 1.0;

/// What the person asked of the window this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Customize,
    Mouse,
    Close,
}

/// Sibling actions that share one line of the sheet, in the order of the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Series {
    GlyphColors,
    Backgrounds,
    PreviousNextColor,
    Writes,
    Brush,
    Cursor,
    Frames,
    Ends,
    MoveFrame,
    MoveLayer,
    Layers,
    Again,
    Flips,
    Turns,
    LayerVia,
}

impl Series {
    const ALL: [Series; 15] = [
        Self::GlyphColors,
        Self::Backgrounds,
        Self::PreviousNextColor,
        Self::Writes,
        Self::Brush,
        Self::Cursor,
        Self::Frames,
        Self::Ends,
        Self::MoveFrame,
        Self::MoveLayer,
        Self::Layers,
        Self::Again,
        Self::Flips,
        Self::Turns,
        Self::LayerVia,
    ];

    fn members(self) -> &'static [Action] {
        match self {
            Self::GlyphColors => &Action::GLYPH_COLORS,
            Self::Backgrounds => &Action::BACKGROUND_COLORS,
            Self::PreviousNextColor => &[Action::PreviousColor, Action::NextColor],
            Self::Writes => &[
                Action::WriteGlyph,
                Action::WriteColor,
                Action::WriteBackground,
            ],
            Self::Brush => &[Action::SmallerBrush, Action::LargerBrush],
            Self::Cursor => &[
                Action::CursorLeft,
                Action::CursorRight,
                Action::CursorUp,
                Action::CursorDown,
            ],
            Self::Frames => &[Action::PreviousFrame, Action::NextFrame],
            Self::Ends => &[Action::FirstFrame, Action::LastFrame],
            Self::MoveFrame => &[Action::MoveFrameLeft, Action::MoveFrameRight],
            Self::MoveLayer => &[Action::MoveLayerUp, Action::MoveLayerDown],
            Self::Layers => &[Action::LayerAbove, Action::LayerBelow],
            Self::Again => &[Action::Reselect, Action::InvertSelection],
            Self::Flips => &[Action::FlipHorizontal, Action::FlipVertical],
            Self::Turns => &[Action::RotateRight, Action::RotateLeft],
            Self::LayerVia => &[Action::LayerViaCopy, Action::LayerViaCut],
        }
    }

    fn label(self) -> ShortcutText {
        match self {
            Self::GlyphColors => ShortcutText::SeriesGlyphColors,
            Self::Backgrounds => ShortcutText::SeriesBackgrounds,
            Self::PreviousNextColor => ShortcutText::SeriesPrevNextColor,
            Self::Writes => ShortcutText::SeriesWrites,
            Self::Brush => ShortcutText::SeriesBrush,
            Self::Cursor => ShortcutText::SeriesCursor,
            Self::Frames => ShortcutText::SeriesFrames,
            Self::Ends => ShortcutText::SeriesEnds,
            Self::MoveFrame => ShortcutText::SeriesMoveFrame,
            Self::MoveLayer => ShortcutText::SeriesMoveLayer,
            Self::Layers => ShortcutText::SeriesLayers,
            Self::Again => ShortcutText::SeriesAgain,
            Self::Flips => ShortcutText::SeriesFlips,
            Self::Turns => ShortcutText::SeriesTurns,
            Self::LayerVia => ShortcutText::SeriesLayerVia,
        }
    }

    /// The nine keys of a row of digits are one key cap, "1…9".
    fn collapses(self) -> bool {
        matches!(self, Self::GlyphColors | Self::Backgrounds)
    }

    fn of(action: Action) -> Option<Series> {
        Self::ALL
            .into_iter()
            .find(|series| series.members().contains(&action))
    }
}

/// One line of the sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The actions the line stands for; none for a line of the mouse.
    pub actions: Vec<Action>,
    pub icon: Option<Icon>,
    /// The key caps. None when the action has no key: the line then shows a lone dash.
    pub caps: Vec<String>,
    pub label: String,
    /// What a search looks at: the names, and every key of every action of the line.
    names: String,
    keys: String,
}

impl Row {
    /// Whether the line answers `query` (an empty query answers every line).
    pub fn matches(&self, query: &str) -> bool {
        shortcut_matches(query, &self.names, &self.keys)
    }
}

/// How the keys of a series of digits are written: one cap "1…9" or "Shift+1…9" while they are
/// the digits in a row with the same Shift, else a cap for each key that stands alone and one
/// "4…9" for each run of three or more, so that a rebound member shows its real key and the row
/// stays short. An unbound member is a dash.
fn digit_caps(keys: Keyboard, members: &[Action]) -> Vec<String> {
    let mut caps = Vec::new();
    let mut run: Vec<Binding> = Vec::new();
    let flush = |run: &mut Vec<Binding>, caps: &mut Vec<String>| {
        match (run.first().copied(), run.last().copied()) {
            (Some(first), Some(Binding::Digit { digit: last, .. })) if run.len() >= 3 => {
                caps.push(format!("{}…{last}", keys.describe(first)));
            }
            _ => caps.extend(run.iter().map(|binding| keys.describe(*binding))),
        }
        run.clear();
    };
    for action in members {
        match keys.first_key(*action) {
            Some(binding @ Binding::Digit { digit, shift }) => {
                let continues = matches!(
                    run.last(),
                    Some(Binding::Digit { digit: before, shift: same })
                        if *same == shift && *before + 1 == digit
                );
                if !continues {
                    flush(&mut run, &mut caps);
                }
                run.push(binding);
            }
            Some(binding) => {
                flush(&mut run, &mut caps);
                caps.push(cap_text(keys, binding));
            }
            None => {
                flush(&mut run, &mut caps);
                caps.push("-".to_owned());
            }
        }
    }
    flush(&mut run, &mut caps);
    if caps.iter().all(|cap| cap == "-") {
        caps.clear();
    }
    caps
}

/// The longest key the names of a column are lined up behind: Shift and a named key. A line with
/// longer keys pushes its own name further.
fn typical_key() -> String {
    Keyboard::DESKTOP.describe(Binding::Key {
        key: eframe::egui::Key::Space,
        command: false,
        shift: true,
    })
}

/// How a key is written on a cap: Page Up and Page Down are abbreviated, as on a keyboard.
fn cap_text(keys: Keyboard, binding: Binding) -> String {
    match binding {
        Binding::Key {
            key: Key::PageUp,
            command: false,
            shift: false,
        } => ShortcutText::SheetPageUp.to_string(),
        Binding::Key {
            key: Key::PageDown,
            command: false,
            shift: false,
        } => ShortcutText::SheetPageDown.to_string(),
        _ => keys.describe(binding),
    }
}

/// A shorter name for an action whose own is too long for a column of the sheet.
fn short(action: Action) -> Option<ShortcutText> {
    match action {
        Action::ScreenPicker => Some(ShortcutText::ShortScreenPicker),
        Action::ColorToGlyph => Some(ShortcutText::ShortColorToGlyph),
        Action::ColorToBackground => Some(ShortcutText::ShortColorToBackground),
        Action::FlipHorizontal => Some(ShortcutText::ShortFlipHorizontal),
        Action::FlipVertical => Some(ShortcutText::ShortFlipVertical),
        Action::SelectionMenu => Some(ShortcutText::ShortSelectionMenu),
        Action::ToggleReference => Some(ShortcutText::ShortToggleReference),
        Action::Shortcuts => Some(ShortcutText::ShortShortcuts),
        Action::CustomizeShortcuts => Some(ShortcutText::ShortCustomizeShortcuts),
        _ => None,
    }
}

/// The key caps of the actions of a series: the keys that share their modifiers say them once,
/// "Ctrl+Shift+←/→".
fn series_caps(keys: Keyboard, actions: &[Action]) -> Vec<String> {
    if actions
        .iter()
        .all(|action| keys.first_key(*action).is_none())
    {
        return Vec::new();
    }
    let caps: Vec<String> = actions
        .iter()
        .map(|action| {
            keys.first_key(*action)
                .map_or_else(|| "-".to_owned(), |binding| cap_text(keys, binding))
        })
        .collect();
    let prefix_of = |cap: &str| {
        cap.rfind('+')
            .filter(|at| *at + 1 < cap.len())
            .map(|at| cap[..=at].to_owned())
    };
    let common = caps.first().and_then(|cap| prefix_of(cap));
    match common {
        Some(prefix)
            if caps.len() > 1
                && caps
                    .iter()
                    .all(|cap| prefix_of(cap).as_deref() == Some(prefix.as_str())) =>
        {
            let tails: Vec<&str> = caps.iter().map(|cap| &cap[prefix.len()..]).collect();
            vec![format!("{prefix}{}", tails.join("/"))]
        }
        _ => caps,
    }
}

fn row_of(keys: Keyboard, actions: Vec<Action>, series: Option<Series>) -> Row {
    let described = |action: Action| -> Vec<String> {
        keys.keys(action)
            .into_iter()
            .flatten()
            .map(|binding| keys.describe(binding))
            .collect()
    };
    let caps = match series {
        Some(series) if series.collapses() => digit_caps(keys, &actions),
        Some(_) => series_caps(keys, &actions),
        None => keys
            .keys(actions[0])
            .into_iter()
            .flatten()
            .map(|binding| cap_text(keys, binding))
            .collect(),
    };
    let label = match series {
        Some(series) => series.label().to_string(),
        None => short(actions[0]).map_or_else(|| actions[0].label(), |text| text.to_string()),
    };
    let names = std::iter::once(label.clone())
        .chain(actions.iter().map(|action| action.label()))
        .collect::<Vec<_>>()
        .join("|");
    let all_keys = actions
        .iter()
        .flat_map(|action| described(*action))
        .collect::<Vec<_>>()
        .join("|");
    Row {
        icon: actions[0].icon(),
        actions,
        caps,
        label,
        names,
        keys: all_keys,
    }
}

/// The lines of one group of actions: the actions that exist here, in the order of the table,
/// the sibling ones sharing a line. An entry of a menu (help, selection) with no key is not
/// listed: the menu is where it is reached, and it joins the sheet the day it is given a key.
pub fn rows(keys: Keyboard, group: Group) -> Vec<Row> {
    keys.actions()
        .filter(|action| action.group() == group)
        .filter(|action| {
            let in_a_menu = crate::help_menu::ENTRIES.contains(action)
                || crate::selection_menu::ENTRIES.contains(action);
            !(in_a_menu && keys.first_key(*action).is_none())
        })
        .filter_map(|action| match Series::of(action) {
            Some(series) if series.members()[0] != action => None,
            Some(series) => Some(row_of(keys, series.members().to_vec(), Some(series))),
            None => Some(row_of(keys, vec![action], None)),
        })
        .collect()
}

/// What the mouse does that has no action: the two gestures a keyboard has no word for.
fn mouse_rows() -> Vec<Row> {
    [
        (ToolText::GestureZoom.to_string(), ShortcutText::SheetWheel),
        (
            ToolText::GesturePan.to_string(),
            ShortcutText::SheetSpaceDrag,
        ),
    ]
    .into_iter()
    .map(|(label, how)| {
        let how = how.to_string();
        Row {
            actions: Vec::new(),
            icon: None,
            caps: vec![how.clone()],
            names: label.clone(),
            label,
            keys: how,
        }
    })
    .collect()
}

/// A part of a column: a title and its lines, and maybe a note under them.
struct Section {
    title: String,
    rows: Vec<Row>,
    note: Option<String>,
}

fn section(keys: Keyboard, group: Group) -> Section {
    Section {
        title: group.label(),
        rows: rows(keys, group),
        note: (group == Group::Tools).then(|| ShortcutText::SheetSameKey.to_string()),
    }
}

/// The four columns of the board: what each holds, from the top.
fn columns(keys: Keyboard) -> [Vec<Section>; 4] {
    [
        vec![section(keys, Group::Tools)],
        vec![
            section(keys, Group::GlyphColor),
            section(keys, Group::DrawWithKeys),
        ],
        vec![
            section(keys, Group::Selection),
            section(keys, Group::Animation),
        ],
        vec![
            section(keys, Group::FileEdit),
            section(keys, Group::View),
            Section {
                title: ShortcutText::SheetMouse.to_string(),
                rows: mouse_rows(),
                note: None,
            },
        ],
    ]
}

/// The lines that do not answer `query`, for the tests.
pub fn dimmed(keys: Keyboard, query: &str) -> Vec<Row> {
    columns(keys)
        .into_iter()
        .flatten()
        .flat_map(|section| section.rows)
        .filter(|row| !row.matches(query))
        .collect()
}

/// The sizes of everything for one size of text.
struct Metrics {
    font: f32,
    cap_font: f32,
    row_height: f32,
    /// Where the names of each column start, after its icon and keys, and the width of each
    /// column.
    cells: [f32; 4],
    widths: [f32; 4],
    height: f32,
}

impl Metrics {
    fn cap_height(ui: &Ui, cap_font: f32) -> f32 {
        let font = FontId::monospace(cap_font);
        ui.painter()
            .layout_no_wrap("Ag".to_owned(), font, Color32::WHITE) // text-ok: only measured
            .size()
            .y
            + 2.0 * (CAP_PADDING_Y + CAP_BORDER)
    }

    fn cap_width(ui: &Ui, cap_font: f32, text: &str) -> f32 {
        let font = FontId::monospace(cap_font);
        ui.painter()
            .layout_no_wrap(text.to_owned(), font, Color32::WHITE)
            .size()
            .x
            + 2.0 * (CAP_PADDING_X + CAP_BORDER)
    }

    fn text_width(ui: &Ui, font: f32, text: &str) -> f32 {
        ui.painter()
            .layout_no_wrap(text.to_owned(), FontId::proportional(font), Color32::WHITE)
            .size()
            .x
    }

    /// The width of the key caps of a line, a lone dash if it has none.
    fn keys_width(ui: &Ui, cap_font: f32, row: &Row) -> f32 {
        if row.caps.is_empty() {
            return Self::cap_width(ui, cap_font, "-");
        }
        row.caps
            .iter()
            .map(|cap| Self::cap_width(ui, cap_font, cap))
            .sum::<f32>()
            + BETWEEN_KEYS * (row.caps.len() - 1) as f32
    }

    fn of(ui: &Ui, font: f32, columns: &[Vec<Section>; 4]) -> Self {
        let cap_font = (font - 1.0).max(10.0);
        let row_height = ICON.max(Self::cap_height(ui, cap_font)).ceil() + 2.0;
        let mut cells = [0.0_f32; 4];
        let mut widths = [0.0_f32; 4];
        let mut height = 0.0_f32;
        for (at, sections) in columns.iter().enumerate() {
            // The names of a column start at one place, after the widest line of one key; a
            // line of several keys pushes its own name further.
            cells[at] = sections
                .iter()
                .flat_map(|section| &section.rows)
                .filter(|row| row.caps.len() <= 1)
                .map(|row| Self::keys_width(ui, cap_font, row))
                .fold(0.0, f32::max)
                .min(Self::cap_width(ui, cap_font, &typical_key()));
            let mut column_height = 0.0_f32;
            for section in sections {
                let mut needs = Self::text_width(ui, font, &section.title);
                for row in &section.rows {
                    let keys = Self::keys_width(ui, cap_font, row).max(cells[at]);
                    needs = needs.max(
                        ICON + AFTER_ICON
                            + keys
                            + BEFORE_NAME
                            + Self::text_width(ui, font, &row.label),
                    );
                }
                if let Some(note) = &section.note {
                    needs = needs.max(ICON + AFTER_ICON + Self::text_width(ui, font, note));
                }
                widths[at] = widths[at].max(needs);
                let lines = section.rows.len() + usize::from(section.note.is_some());
                column_height += row_height * (lines + 1) as f32 + SECTION_GAP;
            }
            height = height.max(column_height);
        }
        Self {
            font,
            cap_font,
            row_height,
            cells,
            widths,
            height,
        }
    }

    fn width(&self) -> f32 {
        self.widths.iter().sum::<f32>() + 3.0 * COLUMN_GAP
    }

    /// The height of everything: title, columns, the line that says nothing matched.
    fn total_height(&self) -> f32 {
        TITLE_HEIGHT + self.height + self.row_height
    }
}

/// The room between two sections of a column, in points.
const SECTION_GAP: f32 = 8.0;

/// The largest size of text at which the four columns fit in `room`; the smallest if none does.
fn fit(ui: &Ui, columns: &[Vec<Section>; 4], room: egui::Vec2) -> Metrics {
    let mut last = None;
    for font in SIZES {
        let metrics = Metrics::of(ui, font, columns);
        if metrics.width() <= room.x && metrics.total_height() <= room.y {
            return metrics;
        }
        last = Some(metrics);
    }
    last.unwrap_or_else(|| Metrics::of(ui, SIZES[SIZES.len() - 1], columns))
}

/// The window. `query` is the search field, `fresh` true until the field takes the focus.
pub fn show(ui: &mut Ui, keys: Keyboard, query: &mut String, fresh: &mut bool) -> Option<Request> {
    let columns = columns(keys);
    let room = ui.ctx().content_rect().size() - vec2(2.0 * WINDOW_MARGIN, 2.0 * WINDOW_MARGIN);
    let metrics = fit(ui, &columns, room);
    let width = metrics.width();
    ui.set_width(width);
    // The window is as high as the sheet needs from its first frame, whatever the first, sizing
    // frame of the window lays out: it does not settle in later.
    ui.set_min_height(metrics.total_height());
    ui.spacing_mut().item_spacing.y = 0.0;
    let mut request = None;
    ui.allocate_ui_with_layout(
        vec2(width, TITLE_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| request = title(ui, query, fresh),
    );
    let top = ui.cursor().min;
    let (region, _) = ui.allocate_exact_size(vec2(width, metrics.height), Sense::hover());
    let mut left = region.left();
    for (at, sections) in columns.iter().enumerate() {
        let rect = egui::Rect::from_min_size(
            egui::pos2(left, top.y),
            vec2(metrics.widths[at], metrics.height),
        );
        left += metrics.widths[at] + COLUMN_GAP;
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                for section in sections {
                    column_section(ui, section, &metrics, at, query);
                }
            },
        );
    }
    // The line that says nothing matched has its place whatever the query leaves.
    let nothing = !query.is_empty()
        && columns
            .iter()
            .flatten()
            .flat_map(|section| &section.rows)
            .all(|row| !row.matches(query));
    // Drawn inside a place of its own height, so that the label never makes the line taller.
    let (line, _) = ui.allocate_exact_size(vec2(width, metrics.row_height), Sense::hover());
    if nothing {
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(line)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.label(DialogText::NoShortcutMatches.show());
            },
        );
    }
    request
}

/// The title, the sentence, the search and the buttons.
fn title(ui: &mut Ui, query: &mut String, fresh: &mut bool) -> Option<Request> {
    let mut request = None;
    ui.heading(DialogText::Shortcuts.show());
    ui.weak(ShortcutText::SheetSubtitle.show());
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let close = icons::button_sized(
            ui,
            Icon::Cancel,
            28.0,
            &CommonText::Close.show(),
            &crate::shortcuts::tip(
                &CommonText::Close.show(),
                &DialogText::WhatClose.show(),
                Some(&crate::shortcuts::key_name(egui::Key::Escape)),
            ),
            false,
            true,
        );
        if close.clicked() {
            request = Some(Request::Close);
        }
        // Lit when the search answers a gesture, which the Mouse page holds.
        let mouse = ShortcutText::SheetMouse.show();
        let tip = crate::shortcuts::tip(&mouse, &ShortcutText::SheetWhatMouse.show(), None);
        let lit = crate::dialogs::gesture_matches(query);
        if ui
            .add(egui::Button::new(mouse.as_ref()).selected(lit))
            .on_hover_text(tip)
            .clicked()
        {
            request = Some(Request::Mouse);
        }
        let customize = ShortcutText::SheetCustomize.show();
        let tip = crate::shortcuts::tip(
            &customize,
            &ShortcutText::WhatCustomizeShortcuts.show(),
            None,
        );
        if ui.button(customize.as_ref()).on_hover_text(tip).clicked() {
            request = Some(Request::Customize);
        }
        let hint = DialogText::SearchShortcuts.show().into_owned();
        let field = ui.add(
            egui::TextEdit::singleline(query)
                .hint_text(hint.as_str())
                .desired_width(SEARCH_WIDTH),
        );
        field.widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, true, hint.as_str()));
        if std::mem::take(fresh) {
            field.request_focus();
        }
    });
    request
}

fn column_section(ui: &mut Ui, section: &Section, metrics: &Metrics, at: usize, query: &str) {
    let width = metrics.widths[at];
    let (title, _) = ui.allocate_exact_size(vec2(width, metrics.row_height), Sense::hover());
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(title)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.label(
                RichText::new(section.title.to_uppercase())
                    .size(metrics.font)
                    .color(theme::BLUE)
                    .strong(),
            );
        },
    );
    ui.painter().hline(
        title.x_range(),
        title.bottom() - 1.0,
        Stroke::new(1.0, theme::LINE),
    );
    for row in &section.rows {
        line(ui, row, metrics, at, query);
    }
    if let Some(note) = &section.note {
        let (rect, _) = ui.allocate_exact_size(vec2(width, metrics.row_height), Sense::hover());
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(rect.with_min_x(rect.left() + ICON + AFTER_ICON))
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(note.as_str())
                            .size(metrics.font)
                            .color(theme::DIM),
                    )
                    .wrap_mode(TextWrapMode::Extend),
                );
            },
        );
    }
    ui.add_space(SECTION_GAP);
}

/// One line: the icon, the key caps, the name. A line that does not answer the search is dim.
fn line(ui: &mut Ui, row: &Row, metrics: &Metrics, at: usize, query: &str) {
    let dim = !row.matches(query);
    let fade = |color: Color32| {
        if dim {
            color.gamma_multiply(0.3)
        } else {
            color
        }
    };
    let (rect, _) =
        ui.allocate_exact_size(vec2(metrics.widths[at], metrics.row_height), Sense::hover());
    let icon = egui::Rect::from_center_size(
        egui::pos2(rect.left() + ICON / 2.0, rect.center().y),
        vec2(ICON, ICON),
    );
    if let Some(shape) = row.icon {
        icons::paint(ui.painter(), icon, shape, fade(theme::TEXT));
    }
    let keys_width = Metrics::keys_width(ui, metrics.cap_font, row).max(metrics.cells[at]);
    let keys_rect = egui::Rect::from_min_size(
        egui::pos2(icon.right() + AFTER_ICON, rect.top()),
        vec2(keys_width, rect.height()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(keys_rect)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing = vec2(BETWEEN_KEYS, 0.0);
            if row.caps.is_empty() {
                // text-ok: a lone dash says the action has no key
                cap(ui, "-", metrics, fade);
            }
            for text in &row.caps {
                cap(ui, text, metrics, fade);
            }
        },
    );
    let name = egui::Rect::from_min_max(
        egui::pos2(keys_rect.right() + BEFORE_NAME, rect.top()),
        rect.right_bottom(),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(name)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(row.label.as_str())
                        .size(metrics.font)
                        .color(fade(theme::TEXT)),
                )
                .wrap_mode(TextWrapMode::Extend),
            );
        },
    );
}

/// A key cap.
fn cap(ui: &mut Ui, text: &str, metrics: &Metrics, fade: impl Fn(Color32) -> Color32) {
    egui::Frame::new()
        .fill(fade(theme::CARD2))
        .stroke(Stroke::new(CAP_BORDER, fade(theme::DIM)))
        .corner_radius(CornerRadius::same(3))
        .inner_margin(Margin::symmetric(CAP_PADDING_X as i8, CAP_PADDING_Y as i8))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(text)
                        .text_style(TextStyle::Monospace)
                        .size(metrics.cap_font)
                        .color(fade(theme::TEXT)),
                )
                .wrap_mode(TextWrapMode::Extend),
            );
        });
}
