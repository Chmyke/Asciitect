//! ROLE: The settings of the workshop's left column: the seed and Shuffle, then the sections
//! METHOD, SIZE, IMAGE, GLYPHS, COLOURS and DITHER, each control editing the `Tuning`.
//! INVARIANTS: Every control is always in its place: one that does not apply is greyed, never
//! hidden, and no value, method or hover moves another. The dice draw every section whose lock
//! is open; SIZE and GLYPHS have no lock, for the dice never touch them. What this column edits
//! it says back (`Edited`), and the workshop computes again from it.

use asciitect_convert::{ColourSource, Method, Settings};
use asciitect_core::{CellGeometry, CellShape, Document};
use eframe::egui::{
    self, Button, DragValue, Label, Rect, Response, RichText, Sense, Slider, Ui, Vec2, WidgetInfo,
    WidgetType, emath::Numeric, vec2,
};

use super::Tuning;
use super::glyph_sheet::{self, Sheet};
use crate::theme;

/// The name of the seed field.
pub const SEED: &str = "Seed";
/// The button that throws the dice.
pub const SHUFFLE: &str = "Shuffle";
/// The tooltip of a section's lock.
pub const LOCK_TIP: &str = "Lock this section against Shuffle";
/// The tooltip of Blocks when the font has nothing to draw blocks with.
pub const NO_BLOCKS: &str = "This font has no block glyphs.";
/// The button that opens the glyph sheet.
pub const EDIT_GLYPHS: &str = "Edit…";

/// The names before a slider or a field: the column of names is as wide as the widest, so
/// that none is cut.
const NAMES: [&str; 9] = [
    "Edge threshold",
    "Brightness",
    "Contrast",
    "Gamma",
    "Sharpen",
    "Detail ↔ Texture",
    "Count",
    "Dither",
    "Variants",
];
/// The width kept for the value after a slider, in points.
const VALUE_WIDTH: f32 = 44.0;
/// The side of a lock, in points.
const LOCK: f32 = 18.0;

/// The methods, in the order of their buttons.
const METHODS: [(Method, &str); 4] = [
    (Method::Shape, "Shape"),
    (Method::Density, "Density"),
    (Method::Edges, "Edges"),
    (Method::Blocks, "Blocks"),
];

/// What a frame of the column did to the tuning.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edited {
    /// Something changed: the workshop computes again.
    pub changed: bool,
    /// A button is held on a slider or a field: the workshop computes quickly meanwhile.
    pub held: bool,
}

impl Edited {
    /// Takes in what `response` did.
    fn follow(&mut self, response: &Response) {
        self.changed |= response.changed();
        self.held |= response.is_pointer_button_down_on();
    }
}

/// The settings column, between two frames.
pub struct SettingsPanel {
    /// Whether the font has a block glyph: without one, Blocks is greyed.
    has_blocks: bool,
    /// The count of colours drawn from the picture, kept while the drawing's palette is used.
    count: u8,
    sheet: Sheet,
}

impl SettingsPanel {
    /// The column of a workshop whose font has block glyphs or not (`has_blocks`), starting
    /// from `settings`.
    pub fn new(has_blocks: bool, settings: &Settings) -> Self {
        Self {
            has_blocks,
            count: match settings.colours {
                ColourSource::FromImage(count) => count,
                ColourSource::Drawing => default_count(),
            },
            sheet: Sheet::default(),
        }
    }

    /// The controls, top to bottom, editing `tuning` for the drawing `doc`.
    pub fn show(&mut self, ui: &mut Ui, doc: &Document, tuning: &mut Tuning) -> Edited {
        let mut edited = Edited::default();
        if let ColourSource::FromImage(count) = tuning.recipe.settings.colours {
            self.count = count;
        }
        self.seed(ui, tuning, &mut edited);
        let Tuning { recipe, locks, .. } = tuning;
        let settings = &mut recipe.settings;

        section(ui, "METHOD", Some(&mut locks.method));
        self.methods(ui, settings, &mut edited);
        let edges = settings.method == Method::Edges;
        slider(
            ui,
            "Edge threshold",
            &mut settings.edge_threshold,
            0..=100,
            edges,
            &mut edited,
        );

        section(ui, "SIZE", None);
        line(ui, &size_line(doc));

        section(ui, "IMAGE", Some(&mut locks.image));
        slider(
            ui,
            "Brightness",
            &mut settings.brightness,
            -100..=100,
            true,
            &mut edited,
        );
        slider(
            ui,
            "Contrast",
            &mut settings.contrast,
            -100..=100,
            true,
            &mut edited,
        );
        gamma(ui, &mut settings.gamma, &mut edited);
        slider(
            ui,
            "Sharpen",
            &mut settings.sharpen,
            0..=100,
            true,
            &mut edited,
        );
        slider(
            ui,
            "Detail ↔ Texture",
            &mut settings.texture,
            0..=100,
            true,
            &mut edited,
        );

        // Edit… takes the place a lock has in the other headings: the line below has the whole
        // width, and its length never moves the button.
        let heading = section(ui, "GLYPHS", None);
        let edit = at_the_right(ui, heading, |ui| ui.button(EDIT_GLYPHS));
        let density = settings.method == Method::Density;
        line(ui, &glyph_sheet::summary(&doc.font, recipe, density));
        if edit.clicked() {
            self.sheet.toggle();
        }
        // The sheet is a popup, outside this column: a column made still (while Apply runs)
        // does not show it.
        if ui.is_enabled() {
            edited.changed |= self.sheet.show(&edit, &doc.font, recipe, density);
        }
        let settings = &mut recipe.settings;

        section(ui, "COLOURS", Some(&mut locks.colours));
        self.colours(ui, settings, &mut edited);

        section(ui, "DITHER", Some(&mut locks.dither));
        slider(
            ui,
            "Dither",
            &mut settings.dither,
            0..=100,
            true,
            &mut edited,
        );
        slider(
            ui,
            "Variants",
            &mut settings.variants,
            0..=100,
            true,
            &mut edited,
        );
        edited
    }

    /// The seed, which brings its draw back when typed in, and Shuffle, which draws anew.
    fn seed(&mut self, ui: &mut Ui, tuning: &mut Tuning, edited: &mut Edited) {
        let settings = &mut tuning.recipe.settings;
        let mut seed = settings.seed;
        let mut shuffled = false;
        ui.horizontal(|ui| {
            let label = ui.label(SEED);
            // As wide as the largest seed, typed or not: Shuffle never moves.
            let width = text_width(ui, &u32::MAX.to_string(), &egui::TextStyle::Body)
                + 2.0 * ui.spacing().button_padding.x
                + 8.0;
            let height = ui.spacing().interact_size.y;
            let field = ui
                .add_sized(
                    vec2(width, height),
                    DragValue::new(&mut seed)
                        .range(0..=u32::MAX)
                        .update_while_editing(false),
                )
                .labelled_by(label.id);
            edited.held |= field.is_pointer_button_down_on();
            if field.changed() {
                shuffled = true;
            }
            if ui.button(SHUFFLE).clicked() {
                seed = next_seed(settings.seed, ui.input(|input| input.time));
                shuffled = true;
            }
        });
        if shuffled {
            *settings = settings.shuffled(seed, tuning.locks, self.has_blocks);
            edited.changed = true;
        }
        ui.separator();
    }

    /// The buttons of the methods, of one width; Blocks is greyed without block glyphs.
    fn methods(&self, ui: &mut Ui, settings: &mut Settings, edited: &mut Edited) {
        let height = ui.spacing().interact_size.y;
        let spacing = ui.spacing().item_spacing.x;
        let width = (ui.available_width() - 3.0 * spacing) / 4.0;
        ui.horizontal(|ui| {
            for (method, name) in METHODS {
                let enabled = method != Method::Blocks || self.has_blocks;
                let button = Button::new(name).selected(settings.method == method);
                let response = ui
                    .add_enabled_ui(enabled, |ui| ui.add_sized(vec2(width, height), button))
                    .inner
                    .on_disabled_hover_text(NO_BLOCKS);
                if response.clicked() && settings.method != method {
                    settings.method = method;
                    edited.changed = true;
                }
            }
        });
    }

    /// Where the colours come from, and how many the picture gives.
    fn colours(&mut self, ui: &mut Ui, settings: &mut Settings, edited: &mut Edited) {
        let height = ui.spacing().interact_size.y;
        let spacing = ui.spacing().item_spacing.x;
        let width = (ui.available_width() - spacing) / 2.0;
        let from_image = matches!(settings.colours, ColourSource::FromImage(_));
        ui.horizontal(|ui| {
            for (source, name) in [
                (ColourSource::Drawing, "Drawing palette"),
                (ColourSource::FromImage(self.count), "From image"),
            ] {
                let selected = from_image == matches!(source, ColourSource::FromImage(_));
                let button = Button::new(name).selected(selected);
                if ui.add_sized(vec2(width, height), button).clicked() && !selected {
                    settings.colours = source;
                    edited.changed = true;
                }
            }
        });
        let mut count = self.count;
        let field = named(ui, "Count", |ui| {
            ui.add_enabled(
                from_image,
                DragValue::new(&mut count)
                    .range(2..=64)
                    .update_while_editing(false),
            )
        });
        edited.held |= field.is_pointer_button_down_on();
        if field.changed() && count != self.count {
            self.count = count;
            settings.colours = ColourSource::FromImage(count);
            edited.changed = true;
        }
    }
}

/// The count of colours of the default settings: the one From image starts at.
fn default_count() -> u8 {
    match Settings::default().colours {
        ColourSource::FromImage(count) => count,
        ColourSource::Drawing => 16,
    }
}

/// What the SIZE section says: the cells the result covers and the pitch they are drawn at.
pub fn size_line(doc: &Document) -> String {
    let shape = doc.cell_shape();
    let cell = CellGeometry::of(&doc.font, shape);
    let pitch = match shape {
        CellShape::Native => "native",
        CellShape::Square => "square",
    };
    format!(
        "{} × {} cells · pitch {pitch} {}×{}",
        doc.cols(),
        doc.rows(),
        cell.cell_w,
        cell.cell_h
    )
}

/// The seed Shuffle draws after `seed`, mixed with the clock of the interface (`time`, in
/// seconds), so that two workshops draw apart; never `seed` itself.
fn next_seed(seed: u32, time: f64) -> u32 {
    // SplitMix64's finaliser: every bit of the input moves every bit of the output.
    let mut mixed = (u64::from(seed) ^ time.to_bits()).wrapping_add(0x9E37_79B9_7F4A_7C15);
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    mixed ^= mixed >> 31;
    let next = (mixed >> 32) as u32;
    if next == seed {
        next.wrapping_add(1)
    } else {
        next
    }
}

/// The heading of a section, with its lock at the right when it has one; one height either way.
/// Returns the row, whose right end a heading without a lock may give a button.
fn section(ui: &mut Ui, name: &str, lock: Option<&mut bool>) -> Rect {
    ui.separator();
    let height = ui.spacing().interact_size.y.max(LOCK);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    ui.put(
        rect,
        Label::new(RichText::new(name).small().color(theme::DIM)),
    );
    if let Some(locked) = lock {
        let at = Rect::from_min_size(
            egui::pos2(rect.right() - LOCK, rect.center().y - LOCK / 2.0),
            Vec2::splat(LOCK),
        );
        lock_button(ui, at, name, locked);
    }
    rect
}

/// The control `add` makes, at the right end of `row`.
fn at_the_right(ui: &mut Ui, row: Rect, add: impl FnOnce(&mut Ui) -> Response) -> Response {
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(row)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
        add,
    )
    .inner
}

/// The width of `text` on one line in `style`, in points.
fn text_width(ui: &Ui, text: &str, style: &egui::TextStyle) -> f32 {
    let font = style.resolve(ui.style());
    ui.ctx().fonts_mut(|fonts| {
        fonts
            .layout_no_wrap(text.to_owned(), font, egui::Color32::PLACEHOLDER)
            .size()
            .x
    })
}

/// The lock of section `name` at `rect`: a click closes or opens it.
fn lock_button(ui: &mut Ui, rect: Rect, name: &str, locked: &mut bool) {
    let response = ui.interact(rect, ui.id().with(("lock", name)), Sense::click());
    let label = format!("Lock {name}");
    let is_locked = *locked;
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, is_locked, &label));
    if response.clicked() {
        *locked = !*locked;
    }
    let color = if *locked {
        theme::BLUE
    } else if response.hovered() {
        theme::TEXT
    } else {
        theme::DIM
    };
    paint_lock(ui, rect, *locked, color);
    response.on_hover_text(LOCK_TIP);
}

/// A padlock in lines, its shackle open when it is not `locked`.
fn paint_lock(ui: &Ui, rect: Rect, locked: bool, color: egui::Color32) {
    let painter = ui.painter();
    let stroke = egui::Stroke::new(1.5, color);
    let center = rect.center();
    let body = Rect::from_center_size(center + vec2(0.0, 3.0), vec2(10.0, 7.0));
    painter.rect_stroke(body, 1.0, stroke, egui::StrokeKind::Inside);
    // The shackle: up from the body's left, over, and down to it on the right when locked.
    let (left, right) = (body.left() + 2.5, body.right() - 2.5);
    let top = body.top() - 5.0;
    let right_end = if locked { body.top() } else { body.top() - 3.0 };
    painter.add(egui::Shape::line(
        vec![
            egui::pos2(left, body.top()),
            egui::pos2(left, top + 1.5),
            egui::pos2(left + 1.5, top),
            egui::pos2(right - 1.5, top),
            egui::pos2(right, top + 1.5),
            egui::pos2(right, right_end),
        ],
        stroke,
    ));
}

/// A slider named `name` over `range`, greyed unless `enabled`.
fn slider<N: Numeric>(
    ui: &mut Ui,
    name: &str,
    value: &mut N,
    range: std::ops::RangeInclusive<N>,
    enabled: bool,
    edited: &mut Edited,
) {
    let response = named(ui, name, |ui| {
        ui.add_enabled(
            enabled,
            Slider::new(value, range).update_while_editing(false),
        )
    });
    edited.follow(&response);
}

/// The gamma slider: stored in tenths, shown as the power it raises to.
fn gamma(ui: &mut Ui, gamma: &mut u8, edited: &mut Edited) {
    let response = named(ui, "Gamma", |ui| {
        ui.add(
            Slider::new(gamma, 2..=50)
                .custom_formatter(|value, _| format!("{:.1}", value / 10.0))
                .custom_parser(|text| text.trim().parse::<f64>().ok().map(|v| (v * 10.0).round()))
                .update_while_editing(false),
        )
    });
    edited.follow(&response);
}

/// A row with `name` in the width of the widest of `NAMES`, then the control `add` makes,
/// named by it.
fn named(ui: &mut Ui, name: &str, add: impl FnOnce(&mut Ui) -> Response) -> Response {
    let names = NAMES
        .iter()
        .map(|name| text_width(ui, name, &egui::TextStyle::Body))
        .fold(0.0, f32::max);
    ui.horizontal(|ui| {
        let height = ui.spacing().interact_size.y;
        let (rect, _) = ui.allocate_exact_size(vec2(names.ceil(), height), Sense::hover());
        // WHY: the box fits every name, so nothing is ever cut; `truncate` keeps a name that
        // did not fit off the slider, and lets the test of the column see it.
        let label = ui.put(rect, Label::new(name).truncate());
        ui.spacing_mut().slider_width =
            (ui.available_width() - VALUE_WIDTH - ui.spacing().item_spacing.x).max(40.0);
        add(ui).labelled_by(label.id)
    })
    .inner
}

/// A line of `text`, whole: never cut (it would wrap rather, which no line of the column needs
/// at the narrowest column).
fn line(ui: &mut Ui, text: &str) {
    ui.add(Label::new(text).wrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shuffle_always_draws_another_seed() {
        for seed in [0, 1, 48_213, u32::MAX] {
            for time in [0.0, 0.5, 12.25] {
                assert_ne!(next_seed(seed, time), seed);
            }
        }
        assert_ne!(next_seed(0, 0.0), next_seed(0, 1.0 / 60.0));
    }
}
