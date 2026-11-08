//! A number with a `-` and a `+` beside it: the buttons that repeat while held, the number
//! that can be typed. The size bar and the brush group are both made of these parts; what a
//! press changes, and the limits, are theirs.

use std::ops::RangeInclusive;
use std::time::Duration;

use eframe::egui::{
    self, Key, Response, Sense, Stroke, TextEdit, TextStyle, Ui, Vec2, WidgetInfo, WidgetType, vec2,
};

use crate::theme;
use crate::widgets;
use asciitect_text::ToolText;

/// How long a step button must be held before it repeats, in seconds.
const FIRST_REPEAT: f64 = 0.4;

/// Then how long between two repeats, in seconds: ten a second.
const REPEAT_EVERY: f64 = 0.1;

/// How many times a step button has acted once it has been held `held` seconds: once at the
/// press, then once after 400 ms, then ten more a second.
pub fn steps_after(held: f64) -> u32 {
    let ms = (held * 1000.0).round() as i64 - (FIRST_REPEAT * 1000.0) as i64;
    if ms < 0 {
        1
    } else {
        2 + (ms / (REPEAT_EVERY * 1000.0) as i64) as u32
    }
}

/// One step button, drawn as a plus or a minus, `size` points big. Returns whether it is
/// pressed right now, and whether it was clicked. A button that cannot act (`why_not` is its
/// reason) is greyed and says why.
pub fn step_button(
    ui: &mut Ui,
    size: Vec2,
    name: &str,
    grow: bool,
    why_not: Option<String>,
    key: Option<String>,
    held: bool,
) -> (bool, bool) {
    let enabled = why_not.is_none();
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
    // One rule, whatever the time: pressed from the press until the button is let go or the
    // pointer leaves it. (egui stops telling that a press is down on a widget after a long
    // press, so the state is read off the pointer.) A focused button is pressed likewise from
    // the key going down until it goes up: a key that repeats is no new press.
    let (pointer_started, pointer_down, key_started, key_down) = ui.input(|i| {
        let keys = [Key::Enter, Key::Space];
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.events.iter().any(|event| {
                matches!(event, egui::Event::Key { key, pressed: true, repeat: false, .. } if keys.contains(key))
            }),
            keys.iter().any(|key| i.key_down(*key)),
        )
    });
    let by_pointer = response.contains_pointer() && pointer_down && (held || pointer_started);
    let by_key = response.has_focus() && key_down && (held || key_started);
    let pressed = enabled && (by_pointer || by_key);
    if ui.is_rect_visible(rect) {
        let lit = enabled && (response.hovered() || pressed);
        let painter = ui.painter();
        painter.rect_filled(rect, 3.0, if lit { theme::CARD2 } else { theme::CARD });
        let color = if !enabled {
            theme::DIM.linear_multiply(0.4)
        } else if lit {
            theme::BLUE
        } else {
            theme::TEXT
        };
        let stroke = Stroke::new(1.5, color);
        let center = rect.center();
        painter.line_segment([center - vec2(3.5, 0.0), center + vec2(3.5, 0.0)], stroke);
        if grow {
            painter.line_segment([center - vec2(0.0, 3.5), center + vec2(0.0, 3.5)], stroke);
        }
    }
    let what = why_not.unwrap_or_else(|| ToolText::HoldToRepeat.to_string());
    let tip = crate::shortcuts::tip(name, &what, key.as_deref());
    let response = response.on_hover_text(tip);
    // A click that is not the end of a press this button saw begin: a quick tap, or the keyboard.
    let tapped = enabled && response.clicked() && (pointer_started || key_started);
    (pressed, tapped)
}

/// How wide the field of a number of `digits` digits is, in points: room for the most digits,
/// whatever is typed in it.
fn field_width(ui: &Ui, digits: usize) -> f32 {
    widgets::widest(ui, &["0".repeat(digits)], TextStyle::Body).x + 2.0
}

/// The field of a number, `shown` when it is not being typed (`typing` holds what is typed).
/// Returns the number asked for once Enter was pressed or the field was left, brought within
/// `range`; Escape gives the typing up.
pub fn number_field(
    ui: &mut Ui,
    typing: &mut Option<String>,
    name: String,
    digits: usize,
    shown: u32,
    range: &RangeInclusive<u32>,
) -> Option<u32> {
    let width = field_width(ui, digits);
    let mut text = typing.clone().unwrap_or_else(|| shown.to_string());
    let output = TextEdit::singleline(&mut text)
        .desired_width(width)
        .margin(vec2(2.0, 2.0))
        .horizontal_align(egui::Align::Center)
        .char_limit(digits)
        .show(ui);
    let response: Response = output.response.response;
    ui.ctx().accesskit_node_builder(response.id, |node| {
        // A number, as the drag values this replaces were.
        node.set_role(egui::accesskit::Role::SpinButton);
        node.set_label(name);
    });
    if response.gained_focus() {
        // Typing replaces the number.
        let all = egui::text::CCursorRange::two(
            egui::text::CCursor::new(0),
            egui::text::CCursor::new(text.chars().count()),
        );
        if let Some(mut state) = TextEdit::load_state(ui.ctx(), response.id) {
            state.cursor.set_char_range(Some(all));
            state.store(ui.ctx(), response.id);
        }
        *typing = Some(text.clone());
    }
    if response.changed() {
        text.retain(|c| c.is_ascii_digit());
        *typing = Some(text);
        return None;
    }
    if !response.lost_focus() {
        return None;
    }
    let typed = typing.take();
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        return None;
    }
    let value: u32 = typed?.parse().ok()?;
    (value >= *range.start()).then_some(value.min(*range.end()))
}

/// What a stepper keeps between frames: the number being typed and the button being held.
#[derive(Default)]
pub struct StepperState {
    typing: Option<String>,
    hold: Option<Hold>,
    /// The wheel travel, in notches, not yet worth a step (see `notches`).
    wheel_rest: f32,
}

impl StepperState {
    /// Gives up the number being typed: for a stepper that is no longer drawn, whose field cannot
    /// say it lost focus.
    pub fn forget_typing(&mut self) {
        self.typing = None;
    }
}

/// A button held down: where the number was at the press, and when that was.
#[derive(Clone, Copy, Debug)]
struct Hold {
    grow: bool,
    /// The time of the press, in seconds of the window's clock.
    since: f64,
    from: u32,
    /// The number this hold last asked for: another number means someone else changed it.
    last: u32,
}

/// Wheel travel, in points, that makes one notch on smooth wheels, trackpads and browsers,
/// which report a notch as 100 points.
const POINTS_PER_NOTCH: f32 = 100.0;

/// The whole notches the wheel events of a frame turned, up being positive. A line or a page is
/// one notch, 100 points is one; what is left of a notch stays in `rest` for the next events.
/// Events without vertical travel, or with a travel that is not finite, count for nothing.
fn notches(events: &[egui::Event], rest: &mut f32) -> i64 {
    let mut steps: i64 = 0;
    for event in events {
        let egui::Event::MouseWheel { unit, delta, .. } = event else {
            continue;
        };
        if delta.y == 0.0 || !delta.y.is_finite() {
            continue;
        }
        *rest += match unit {
            egui::MouseWheelUnit::Point => delta.y / POINTS_PER_NOTCH,
            egui::MouseWheelUnit::Line | egui::MouseWheelUnit::Page => delta.y,
        };
        let whole = rest.trunc();
        *rest -= whole;
        // Two travels near the largest float add up past it.
        if !rest.is_finite() {
            *rest = 0.0;
        }
        steps = steps.saturating_add(whole as i64);
    }
    steps
}

/// The number `value` after the wheel turned over `hovered` this frame, within `range`: one
/// step a notch, up for wheel up. The wheel is taken, so nothing else scrolls with it. Returns
/// the number when it changed.
pub fn wheel(
    ui: &Ui,
    state: &mut StepperState,
    hovered: bool,
    value: u32,
    range: &RangeInclusive<u32>,
) -> Option<u32> {
    if !hovered {
        state.wheel_rest = 0.0;
        return None;
    }
    let steps = ui.input(|i| notches(&i.events, &mut state.wheel_rest));
    ui.input_mut(|i| i.smooth_scroll_delta = Vec2::ZERO);
    let target =
        (i64::from(value) + steps).clamp(i64::from(*range.start()), i64::from(*range.end())) as u32;
    (target != value).then_some(target)
}

/// What a stepper says: the names of its parts and its reasons for refusing.
pub struct Names {
    pub smaller: String,
    pub larger: String,
    pub field: String,
    /// Why the smaller button cannot act at the bottom of the range.
    pub smallest: String,
    /// Why the larger button cannot act at the top of the range.
    pub largest: String,
    /// The keys of the smaller and the larger button, if they have one.
    pub keys: [Option<String>; 2],
}

/// The size of a stepper's `-` and `+` buttons, in points: narrow, so that they sit close either
/// side of the number field in the row of the brush menu.
const BUTTON_SIZE: Vec2 = vec2(14.0, 22.0);

/// The gap between the parts of a stepper, in points.
const GAP: f32 = 2.0;

/// A number with a `-` before it and a `+` after, in the row it is called in. A press changes
/// the number at once, then again after 400 ms, then ten more a second; a number typed is
/// taken at Enter. Returns the number when it changed, within `range`.
pub fn show(
    ui: &mut Ui,
    state: &mut StepperState,
    value: u32,
    range: &RangeInclusive<u32>,
    digits: usize,
    names: &Names,
) -> Option<u32> {
    let (least, most) = (*range.start(), *range.end());
    let held = state.hold.map(|hold| hold.grow);
    ui.spacing_mut().item_spacing.x = GAP;
    let smaller = step_button(
        ui,
        BUTTON_SIZE,
        &names.smaller,
        false,
        (value <= least).then(|| names.smallest.clone()),
        names.keys[0].clone(),
        held == Some(false),
    );
    let typed = number_field(
        ui,
        &mut state.typing,
        names.field.clone(),
        digits,
        value,
        range,
    );
    let larger = step_button(
        ui,
        BUTTON_SIZE,
        &names.larger,
        true,
        (value >= most).then(|| names.largest.clone()),
        names.keys[1].clone(),
        held == Some(true),
    );
    let which = |smaller: bool, larger: bool| {
        [(smaller, false), (larger, true)]
            .into_iter()
            .find_map(|(yes, grow)| yes.then_some(grow))
    };
    let down = which(smaller.0, larger.0);
    let tapped = which(smaller.1, larger.1);
    let now = ui.input(|i| i.time);
    let toward = |grow: bool, from: u32, times: u32| {
        if grow {
            from.saturating_add(times).min(most)
        } else {
            from.saturating_sub(times).max(least)
        }
    };
    // A number changed from outside (a key, a typed value) ends the hold.
    if state.hold.is_some_and(|hold| hold.last != value) {
        state.hold = None;
    }
    let mut asked = typed;
    match (down, state.hold) {
        (Some(grow), Some(hold)) if hold.grow == grow => {
            let target = toward(grow, hold.from, steps_after(now - hold.since));
            state.hold = Some(Hold {
                last: target,
                ..hold
            });
            asked = Some(target);
        }
        (Some(grow), _) => {
            let target = toward(grow, value, 1);
            state.hold = Some(Hold {
                grow,
                since: now,
                from: value,
                last: target,
            });
            asked = Some(target);
        }
        (None, Some(_)) => state.hold = None,
        // A click that was no press: the keyboard.
        (None, None) => asked = asked.or(tapped.map(|grow| toward(grow, value, 1))),
    }
    if state.hold.is_some() {
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }
    asked.filter(|asked| *asked != value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_button_acts_at_the_press_then_after_400_ms_then_ten_a_second() {
        assert_eq!(steps_after(0.0), 1);
        assert_eq!(steps_after(0.399), 1);
        assert_eq!(steps_after(0.4), 2);
        assert_eq!(steps_after(0.499), 2);
        assert_eq!(steps_after(0.5), 3);
        assert_eq!(steps_after(1.4), 12);
        assert_eq!(steps_after(2.4), 22);
    }

    fn wheel(unit: egui::MouseWheelUnit, y: f32) -> egui::Event {
        egui::Event::MouseWheel {
            unit,
            delta: vec2(0.0, y),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        }
    }

    #[test]
    fn a_notch_is_one_step_whether_the_wheel_counts_in_lines_or_in_points() {
        use egui::MouseWheelUnit::{Line, Page, Point};
        let mut rest = 0.0;
        assert_eq!(notches(&[wheel(Line, 1.0)], &mut rest), 1);
        assert_eq!(notches(&[wheel(Page, -1.0)], &mut rest), -1);
        // A Chrome notch is 100 points.
        assert_eq!(notches(&[wheel(Point, 100.0)], &mut rest), 1);
        assert_eq!(notches(&[wheel(Point, -100.0)], &mut rest), -1);
        // Smooth travel adds up to a step, and the rest is kept.
        let smooth = [wheel(Point, 40.0), wheel(Point, 40.0)];
        assert_eq!(notches(&smooth, &mut rest), 0);
        assert_eq!(notches(&[wheel(Point, 40.0)], &mut rest), 1);
        assert_eq!(notches(&[wheel(Point, 100.0)], &mut rest), 1);
        // Nothing for a sideways swipe or an infinite travel; a huge one keeps `rest` sound.
        let mut rest = 0.0;
        let nothing = [wheel(Line, 0.0), wheel(Line, f32::INFINITY)];
        assert_eq!(notches(&nothing, &mut rest), 0);
        notches(&[wheel(Line, f32::MAX), wheel(Line, f32::MAX)], &mut rest);
        assert!(rest.is_finite());
    }
}
