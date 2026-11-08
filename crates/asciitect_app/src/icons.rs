//! Monochrome icons drawn by code with 1.5-point strokes: no icon font, no image file.

use eframe::egui::{
    self, Color32, CursorIcon, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, WidgetType, vec2,
};

use crate::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    New,
    Open,
    Save,
    Export,
    Undo,
    Redo,
    ZoomIn,
    ZoomOut,
    /// The lines between the cells, shown or hidden.
    Grid,
    /// The checkerboard under the transparent cells, shown or hidden.
    Checker,
    Pencil,
    Eraser,
    Rect,
    Box,
    Ellipse,
    Fill,
    Gradient,
    Picker,
    Select,
    Lasso,
    Wand,
    Text,
    BigLetters,
    BigPixels,
    Reference,
    Filters,
    MoveTool,
    Settings,
    Help,
    Swap,
    Reset,
    FlipHorizontal,
    FlipVertical,
    RotateRight,
    RotateLeft,
    MirrorLeftRight,
    MirrorTopBottom,
    Filled,
    FirstFrame,
    PreviousFrame,
    Play,
    Pause,
    NextFrame,
    LastFrame,
    Loop,
    Onion,
    Chevron,
    Clock,
    AddFrame,
    DuplicateFrame,
    Trash,
    MoveFrameLeft,
    MoveFrameRight,
    AddLayer,
    MoveLayerUp,
    MoveLayerDown,
    Eye,
    EyeClosed,
    Lock,
    Unlock,
    CellShape,
    BrushRound,
    BrushSquare,
    BrushHorizontal,
    BrushVertical,
    Thickness,
    GradientLinear,
    GradientRadial,
    /// Three dots: the button of a menu of more actions.
    More,
    Apply,
    Cancel,
    Import,
    Paste,
    Fonts,
    Plus,
    Ban,
    Favourite,
    Shuffle,
    Compare,
    Convert,
}

impl Icon {
    pub const ALL: [Icon; 80] = [
        Self::New,
        Self::Open,
        Self::Save,
        Self::Export,
        Self::Undo,
        Self::Redo,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::Grid,
        Self::Checker,
        Self::Pencil,
        Self::Eraser,
        Self::Rect,
        Self::Box,
        Self::Ellipse,
        Self::Fill,
        Self::Gradient,
        Self::Picker,
        Self::Select,
        Self::Lasso,
        Self::Wand,
        Self::Text,
        Self::BigLetters,
        Self::BigPixels,
        Self::Reference,
        Self::Filters,
        Self::MoveTool,
        Self::Settings,
        Self::Help,
        Self::Swap,
        Self::Reset,
        Self::FlipHorizontal,
        Self::FlipVertical,
        Self::RotateRight,
        Self::RotateLeft,
        Self::MirrorLeftRight,
        Self::MirrorTopBottom,
        Self::Filled,
        Self::FirstFrame,
        Self::PreviousFrame,
        Self::Play,
        Self::Pause,
        Self::NextFrame,
        Self::LastFrame,
        Self::Loop,
        Self::Onion,
        Self::Chevron,
        Self::Clock,
        Self::AddFrame,
        Self::DuplicateFrame,
        Self::Trash,
        Self::MoveFrameLeft,
        Self::MoveFrameRight,
        Self::AddLayer,
        Self::MoveLayerUp,
        Self::MoveLayerDown,
        Self::Eye,
        Self::EyeClosed,
        Self::Lock,
        Self::Unlock,
        Self::CellShape,
        Self::BrushRound,
        Self::BrushSquare,
        Self::BrushHorizontal,
        Self::BrushVertical,
        Self::Thickness,
        Self::GradientLinear,
        Self::GradientRadial,
        Self::More,
        Self::Apply,
        Self::Cancel,
        Self::Import,
        Self::Paste,
        Self::Fonts,
        Self::Plus,
        Self::Ban,
        Self::Favourite,
        Self::Shuffle,
        Self::Compare,
        Self::Convert,
    ];
}

/// The side of an icon button, in points.
pub const BUTTON: f32 = 32.0;

/// A square icon button of `BUTTON` points. `name` is its accessible name, `tip` its tooltip.
/// The accent marks the hovered and the selected button.
pub fn button(
    ui: &mut Ui,
    icon: Icon,
    name: &str,
    tip: &str,
    selected: bool,
    enabled: bool,
) -> Response {
    button_sized(ui, icon, 32.0, name, tip, selected, enabled)
}

/// `button` in a square of `size` points, like the smaller buttons of a timeline row. The
/// icon keeps its own size: below about 24 points it would touch the edges.
pub fn button_sized(
    ui: &mut Ui,
    icon: Icon,
    size: f32,
    name: &str,
    tip: &str,
    selected: bool,
    enabled: bool,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), sense);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
    if ui.is_rect_visible(rect) {
        // The keyboard focus shows as the pointer does: Tab must be seen to move.
        let lit = selected || response.hovered() || response.has_focus();
        if lit {
            ui.painter().rect_filled(rect, 6.0, theme::CARD2);
        }
        paint(ui.painter(), rect, icon, ink(lit, enabled));
    }
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    response.on_hover_text(tip)
}

/// A framed button with its icon before its words, for an action that its icon alone would not
/// name clearly. `text` is its accessible name too, `tip` its tooltip. As tall as a button of
/// words beside it, and hardly wider: it takes the place of one without moving anything.
pub fn labeled(ui: &mut Ui, icon: Icon, text: &str, tip: &str, enabled: bool) -> Response {
    // Rounded up as a button of words lays its text out on whole pixels.
    let height = (ui.text_style_height(&egui::TextStyle::Button)
        + 2.0 * ui.spacing().button_padding.y)
        .ceil()
        .max(ui.spacing().interact_size.y)
        .max(LABELED_ICON);
    labeled_sized(ui, icon, text, tip, enabled, height)
}

/// `labeled` `height` points high, in a row of smaller buttons; the icon is no taller.
/// How much wider a `labeled` button is than a button of the same words alone, in points.
pub fn labeled_extra(ui: &Ui) -> f32 {
    let padding = ui.spacing().button_padding.x;
    padding.min(LABELED_LEFT) + LABELED_ICON + LABELED_GAP + padding.min(LABELED_RIGHT)
        - 2.0 * padding
}

pub fn labeled_sized(
    ui: &mut Ui,
    icon: Icon,
    text: &str,
    tip: &str,
    enabled: bool,
    height: f32,
) -> Response {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, Color32::PLACEHOLDER);
    let padding = ui.spacing().button_padding;
    // The icon's square has a margin of its own: the button's padding around it would be wide.
    let (left, right) = (padding.x.min(LABELED_LEFT), padding.x.min(LABELED_RIGHT));
    let side = LABELED_ICON.min(height);
    let size = vec2(left + side + LABELED_GAP + galley.size().x + right, height);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text));
    if ui.is_rect_visible(rect) {
        let visuals = if enabled {
            ui.style().interact(&response)
        } else {
            &ui.style().visuals.widgets.noninteractive
        };
        ui.painter().rect(
            rect,
            visuals.corner_radius,
            visuals.weak_bg_fill,
            visuals.bg_stroke,
            StrokeKind::Inside,
        );
        let ink = if enabled {
            visuals.text_color()
        } else {
            ink(false, false)
        };
        let slot = Rect::from_min_size(
            rect.min + vec2(left, (height - side) / 2.0),
            vec2(side, side),
        );
        paint(ui.painter(), slot, icon, ink);
        ui.painter().galley(
            egui::pos2(
                slot.right() + LABELED_GAP,
                rect.center().y - galley.size().y / 2.0,
            ),
            galley,
            ink,
        );
    }
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    response.on_hover_text(tip)
}

/// The square an icon takes in a `labeled` button, in points.
const LABELED_ICON: f32 = 22.0;
/// The most room before the icon of a `labeled` button, between its icon and its words, and
/// after its words, in points.
const LABELED_LEFT: f32 = 6.0;
const LABELED_GAP: f32 = 3.0;
const LABELED_RIGHT: f32 = 12.0;
/// `button_sized` for a setting that is on or off: lit while on, and named as pressed or not to
/// assistive technologies. Returns whether it was clicked.
pub fn toggle_sized(ui: &mut Ui, icon: Icon, size: f32, name: &str, tip: &str, on: bool) -> bool {
    let response = button_sized(ui, icon, size, name, tip, on, true);
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, on, name));
    response.clicked()
}

/// The color of the icon of a button: the accent when it is lit (hovered or selected), dim when
/// it is greyed. A mark drawn on the button beside its icon takes the same color.
pub fn ink(lit: bool, enabled: bool) -> Color32 {
    if !enabled {
        theme::DIM.linear_multiply(0.4)
    } else if lit {
        theme::BLUE
    } else {
        theme::TEXT
    }
}

/// A row of a menu opened by a button: an icon, a name and, at the right, a key, lit when it is
/// the current choice or hovered. `size` is the row's, the same for every row of the menu; the
/// icon takes a square as high as the row. `name` alone is its accessible name. Returns whether
/// it was clicked.
pub fn menu_row(
    ui: &mut Ui,
    size: egui::Vec2,
    icon: Icon,
    name: &str,
    key: Option<&str>,
    current: bool,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, current, name));
    if ui.is_rect_visible(rect) {
        let lit = current || response.hovered();
        if lit {
            ui.painter().rect_filled(rect, 3.0, theme::CARD2);
        }
        let color = if lit { theme::TEXT } else { theme::DIM };
        let icon_rect = Rect::from_min_size(rect.min, vec2(rect.height(), rect.height()));
        paint(ui.painter(), icon_rect, icon, color);
        let font = egui::TextStyle::Body.resolve(ui.style());
        ui.painter().text(
            egui::pos2(icon_rect.right() + MENU_GAP, rect.center().y),
            egui::Align2::LEFT_CENTER,
            name,
            font.clone(),
            color,
        );
        if let Some(key) = key {
            ui.painter().text(
                egui::pos2(rect.right() - MENU_PAD, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                key,
                font,
                theme::DIM,
            );
        }
    }
    response.on_hover_cursor(CursorIcon::PointingHand).clicked()
}

/// The gap between the icon and the name of a menu row, in points.
pub const MENU_GAP: f32 = 3.0;

/// The room after the last word of a menu row, in points.
pub const MENU_PAD: f32 = 12.0;

/// Draws an icon centered in `rect`, within about 10 points of the center.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let center = rect.center();
    let stroke = Stroke::new(1.5, color);
    let at = |x: f32, y: f32| center + vec2(x, y);
    let line = |points: &[(f32, f32)]| {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| at(x, y)).collect();
        painter.add(egui::Shape::line(points, stroke));
    };
    let fill = |points: &[(f32, f32)]| {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| at(x, y)).collect();
        painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
    };
    match icon {
        Icon::New => {
            line(&[
                (-6.0, -9.0),
                (3.0, -9.0),
                (7.0, -5.0),
                (7.0, 9.0),
                (-6.0, 9.0),
                (-6.0, -9.0),
            ]);
            line(&[(3.0, -9.0), (3.0, -5.0), (7.0, -5.0)]);
        }
        Icon::Open => {
            line(&[
                (-9.0, -6.0),
                (-3.0, -6.0),
                (-1.0, -4.0),
                (9.0, -4.0),
                (9.0, 8.0),
                (-9.0, 8.0),
                (-9.0, -6.0),
            ]);
            line(&[(-9.0, -1.0), (9.0, -1.0)]);
        }
        Icon::Save => {
            // A floppy disk: a body with a cut corner, its shutter at the top and its label
            // at the bottom, the save sign every program shares.
            line(&[
                (-8.0, -8.0),
                (5.0, -8.0),
                (8.0, -5.0),
                (8.0, 8.0),
                (-8.0, 8.0),
                (-8.0, -8.0),
            ]);
            line(&[(-4.5, -8.0), (-4.5, -3.5), (3.5, -3.5), (3.5, -8.0)]);
            line(&[(-5.0, 8.0), (-5.0, 2.0), (5.0, 2.0), (5.0, 8.0)]);
        }
        Icon::Export => {
            line(&[
                (1.0, -8.0),
                (-8.0, -8.0),
                (-8.0, 8.0),
                (8.0, 8.0),
                (8.0, -1.0),
            ]);
            line(&[(-1.0, 1.0), (9.0, -9.0)]);
            line(&[(3.0, -9.0), (9.0, -9.0), (9.0, -3.0)]);
        }
        Icon::Undo => {
            line(&[(-4.0, -7.0), (-9.0, -2.0), (-4.0, 3.0)]);
            line(&[
                (-9.0, -2.0),
                (3.0, -2.0),
                (7.0, 1.0),
                (7.0, 5.0),
                (4.0, 8.0),
                (-1.0, 8.0),
            ]);
        }
        Icon::Redo => {
            line(&[(4.0, -7.0), (9.0, -2.0), (4.0, 3.0)]);
            line(&[
                (9.0, -2.0),
                (-3.0, -2.0),
                (-7.0, 1.0),
                (-7.0, 5.0),
                (-4.0, 8.0),
                (1.0, 8.0),
            ]);
        }
        Icon::ZoomIn | Icon::ZoomOut => {
            painter.circle_stroke(at(-2.0, -2.0), 6.5, stroke);
            line(&[(3.0, 3.0), (8.0, 8.0)]);
            line(&[(-5.0, -2.0), (1.0, -2.0)]);
            if icon == Icon::ZoomIn {
                line(&[(-2.0, -5.0), (-2.0, 1.0)]);
            }
        }
        Icon::Grid => {
            for at in [-8.0, -2.7, 2.7, 8.0] {
                line(&[(at, -8.0), (at, 8.0)]);
                line(&[(-8.0, at), (8.0, at)]);
            }
        }
        Icon::Checker => {
            line(&[
                (-8.0, -8.0),
                (8.0, -8.0),
                (8.0, 8.0),
                (-8.0, 8.0),
                (-8.0, -8.0),
            ]);
            fill(&[(-8.0, -8.0), (0.0, -8.0), (0.0, 0.0), (-8.0, 0.0)]);
            fill(&[(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)]);
        }
        Icon::Pencil => {
            line(&[
                (-8.0, 8.0),
                (-7.0, 3.0),
                (4.0, -8.0),
                (8.0, -4.0),
                (-3.0, 7.0),
                (-8.0, 8.0),
            ]);
            line(&[(1.0, -5.0), (5.0, -1.0)]);
        }
        Icon::Eraser => {
            // A tilted block, sleeve filled and rubber hollow, rubbing out a line: crumbs
            // behind it, the line still whole ahead.
            let (l, t, r, b) = (-4.0, -5.0, 9.0, 2.0);
            let sleeve = l + (r - l) * 0.45;
            let turn = |points: Vec<(f32, f32)>| -> Vec<Pos2> {
                let (sin, cos) = (-45.0_f32).to_radians().sin_cos();
                let pivot = (2.5, -1.5);
                points
                    .into_iter()
                    .map(|(x, y)| {
                        let (dx, dy) = (x - pivot.0, y - pivot.1);
                        at(pivot.0 + dx * cos - dy * sin, pivot.1 + dx * sin + dy * cos)
                    })
                    .collect()
            };
            painter.add(egui::Shape::convex_polygon(
                turn(rounded(sleeve, t, r, b, 1.8, false)),
                color,
                Stroke::NONE,
            ));
            painter.add(egui::Shape::closed_line(
                turn(rounded(l, t, r, b, 1.8, true)),
                stroke,
            ));
            let crumbs = Stroke::new(1.5, color.gamma_multiply(0.35));
            painter.line_segment([at(-9.0, 8.5), at(-7.0, 8.5)], crumbs);
            painter.line_segment([at(-5.0, 8.5), at(-3.0, 8.5)], crumbs);
            line(&[(2.0, 8.5), (9.0, 8.5)]);
        }
        Icon::Rect => {
            let square = Rect::from_center_size(center, vec2(16.0, 12.0));
            painter.rect_stroke(square, 1.0, stroke, StrokeKind::Middle);
        }
        Icon::Box => {
            // A frame split in two by a line that joins it: a box and its junctions.
            let square = Rect::from_center_size(center, vec2(16.0, 12.0));
            painter.rect_stroke(square, 0.0, stroke, StrokeKind::Middle);
            line(&[(0.0, -6.0), (0.0, 6.0)]);
            line(&[(0.0, 0.0), (8.0, 0.0)]);
        }
        Icon::Thickness => {
            // Three strokes, thin to thick: the thickness of a line.
            for (y, width) in [(-6.0, 1.0), (-1.0, 2.5), (5.0, 4.5)] {
                painter.line_segment([at(-8.0, y), at(8.0, y)], Stroke::new(width, color));
            }
        }
        Icon::Ellipse => {
            painter.add(egui::epaint::EllipseShape::stroke(
                center,
                vec2(8.0, 6.0),
                stroke,
            ));
        }
        Icon::Fill => {
            // A tilted bucket, half full, with its handle and the drop it pours.
            fill(&[(-8.0, 1.0), (6.0, 1.0), (-1.0, 8.0)]);
            line(&[
                (-8.0, 1.0),
                (-1.0, -6.0),
                (6.0, 1.0),
                (-1.0, 8.0),
                (-8.0, 1.0),
            ]);
            line(&[(-1.0, -6.0), (-4.0, -9.0)]);
            painter.add(egui::epaint::EllipseShape::filled(
                at(7.5, 6.5),
                vec2(1.8, 2.4),
                color,
            ));
        }
        Icon::Apply => line(&[(-7.0, 0.0), (-2.5, 5.5), (7.5, -6.0)]),
        Icon::Cancel => {
            line(&[(-6.0, -6.0), (6.0, 6.0)]);
            line(&[(6.0, -6.0), (-6.0, 6.0)]);
        }
        Icon::Import => {
            // An arrow coming down into a tray.
            line(&[(0.0, -9.0), (0.0, 4.0)]);
            line(&[(-4.0, 0.0), (0.0, 4.0), (4.0, 0.0)]);
            line(&[(-8.0, 2.0), (-8.0, 8.0), (8.0, 8.0), (8.0, 2.0)]);
        }
        Icon::Paste => {
            // A clipboard: a board with its clip and two lines of what it holds.
            line(&[
                (-3.5, -6.5),
                (-7.0, -6.5),
                (-7.0, 9.0),
                (7.0, 9.0),
                (7.0, -6.5),
                (3.5, -6.5),
            ]);
            let clip = Rect::from_min_max(at(-3.5, -9.0), at(3.5, -4.5));
            painter.rect_stroke(clip, 1.0, stroke, StrokeKind::Middle);
            line(&[(-3.5, 0.0), (3.5, 0.0)]);
            line(&[(-3.5, 4.0), (3.5, 4.0)]);
        }
        Icon::Fonts => {
            // "Aa": a capital and a small letter, the sign of the fonts.
            line(&[(-9.0, 8.0), (-4.0, -8.0), (1.0, 8.0)]);
            line(&[(-7.2, 2.5), (-0.8, 2.5)]);
            painter.circle_stroke(at(5.0, 4.5), 3.2, stroke);
            line(&[(8.2, 0.5), (8.2, 8.0)]);
        }
        Icon::Plus => {
            line(&[(-7.0, 0.0), (7.0, 0.0)]);
            line(&[(0.0, -7.0), (0.0, 7.0)]);
        }
        Icon::Ban => {
            painter.circle_stroke(center, 8.0, stroke);
            line(&[(-5.7, -5.7), (5.7, 5.7)]);
        }
        Icon::Favourite => {
            // A five-pointed star.
            let star: Vec<Pos2> = (0..10)
                .map(|step| {
                    let radius = if step % 2 == 0 { 9.0 } else { 3.8 };
                    let (sin, cos) = (-90.0 + 36.0 * step as f32).to_radians().sin_cos();
                    at(radius * cos, radius * sin + 0.8)
                })
                .collect();
            painter.add(egui::Shape::closed_line(star, stroke));
        }
        Icon::Shuffle => {
            // Two crossing arrows.
            line(&[(-8.0, -5.0), (-4.0, -5.0), (3.0, 5.0), (8.0, 5.0)]);
            line(&[(-8.0, 5.0), (-4.0, 5.0), (3.0, -5.0), (8.0, -5.0)]);
            line(&[(5.0, -8.0), (8.0, -5.0), (5.0, -2.0)]);
            line(&[(5.0, 2.0), (8.0, 5.0), (5.0, 8.0)]);
        }
        Icon::Compare => {
            // A frame split down the middle, one half solid: before and after.
            let frame = Rect::from_center_size(center, vec2(16.0, 14.0));
            painter.rect_filled(
                Rect::from_min_max(frame.min, egui::pos2(center.x, frame.max.y)),
                1.0,
                color,
            );
            painter.rect_stroke(frame, 1.0, stroke, StrokeKind::Middle);
            line(&[(0.0, -9.0), (0.0, 9.0)]);
        }
        Icon::Convert => {
            // A picture turning into a letter.
            let frame = Rect::from_min_max(at(-9.0, -5.0), at(-1.5, 5.0));
            painter.rect_stroke(frame, 1.0, stroke, StrokeKind::Middle);
            line(&[(-9.0, 3.0), (-6.0, -1.0), (-3.5, 1.5)]);
            line(&[(0.0, 0.0), (3.0, 0.0)]);
            line(&[(1.8, -1.6), (3.4, 0.0), (1.8, 1.6)]);
            line(&[(4.0, 5.0), (6.5, -5.0), (9.0, 5.0)]);
            line(&[(4.8, 2.0), (8.2, 2.0)]);
        }
        Icon::Gradient => {
            // A frame that darkens from left to right: a few dots, a hatch, then solid.
            let frame = Rect::from_center_size(center, vec2(18.0, 12.0));
            painter.rect_stroke(frame, 1.0, stroke, StrokeKind::Middle);
            for (x, y) in [(-6.0, -3.0), (-6.0, 3.0), (-3.5, 0.0)] {
                painter.circle_filled(at(x, y), 0.9, color);
            }
            for x in [-0.5, 2.0] {
                line(&[(x, -5.0), (x, 5.0)]);
            }
            painter.rect_filled(Rect::from_min_max(at(4.0, -6.0), at(9.0, 6.0)), 0.0, color);
        }
        Icon::GradientLinear => {
            // Dots that grow along a line: a gradient that runs straight.
            for (x, r) in [(-7.5, 1.0), (-3.0, 1.6), (1.5, 2.3), (6.5, 3.0)] {
                painter.circle_filled(at(x, 0.0), r, color);
            }
        }
        Icon::GradientRadial => {
            // A dot and the rings around it: a gradient that spreads in circles.
            painter.circle_filled(center, 2.0, color);
            for radius in [5.0, 8.5] {
                painter.circle_stroke(center, radius, stroke);
            }
        }
        Icon::Picker => {
            line(&[
                (-8.0, 8.0),
                (-8.0, 5.0),
                (2.0, -5.0),
                (5.0, -2.0),
                (-5.0, 8.0),
                (-8.0, 8.0),
            ]);
            line(&[(0.0, -7.0), (7.0, 0.0)]);
            painter.circle_stroke(at(5.5, -5.5), 2.5, stroke);
        }
        Icon::Select => {
            let (left, top, right, bottom) = (-8.0, -6.0, 8.0, 6.0);
            let mut x = left;
            while x < right {
                let end = (x + 3.0_f32).min(right);
                line(&[(x, top), (end, top)]);
                line(&[(x, bottom), (end, bottom)]);
                x += 5.0;
            }
            let mut y = top;
            while y < bottom {
                let end = (y + 3.0_f32).min(bottom);
                line(&[(left, y), (left, end)]);
                line(&[(right, y), (right, end)]);
                y += 5.0;
            }
        }
        Icon::Lasso => {
            // A loop of rope, its end hanging down at the left.
            painter.add(egui::epaint::EllipseShape::stroke(
                at(1.0, -3.0),
                vec2(8.0, 5.0),
                stroke,
            ));
            line(&quad((-4.0, 1.5), (-8.0, 4.0), (-5.0, 9.0)));
        }
        Icon::Wand => {
            // A stick with a spark at its tip.
            line(&[(-8.0, 8.0), (1.0, -1.0)]);
            line(&[(5.0, -10.0), (5.0, -2.0)]);
            line(&[(1.0, -6.0), (9.0, -6.0)]);
            line(&[(3.3, -7.7), (6.7, -4.3)]);
            line(&[(3.3, -4.3), (6.7, -7.7)]);
        }
        Icon::Settings => {
            // A cog: one outline of eight square teeth around a hole.
            let polar = |radius: f32, degrees: f32| {
                let (sin, cos) = degrees.to_radians().sin_cos();
                at(radius * cos, radius * sin)
            };
            let teeth: Vec<Pos2> = (0..8)
                .flat_map(|step| {
                    let a = step as f32 * 45.0;
                    [
                        polar(6.0, a - 15.0),
                        polar(8.5, a - 9.0),
                        polar(8.5, a + 9.0),
                        polar(6.0, a + 15.0),
                    ]
                })
                .collect();
            painter.add(egui::Shape::closed_line(teeth, stroke));
            painter.circle_stroke(center, 2.5, stroke);
        }
        Icon::Help => {
            // A question mark: a hook that curls down to a short stem, and a dot below.
            let hook: Vec<(f32, f32)> = (0..=8)
                .map(|step| {
                    let angle = (-200.0_f32 + 250.0 * step as f32 / 8.0).to_radians();
                    (4.5 * angle.cos(), -4.0 + 4.5 * angle.sin())
                })
                .collect();
            line(&hook);
            let (end_x, end_y) = hook[hook.len() - 1];
            line(&[(end_x, end_y), (0.0, 1.5), (0.0, 3.5)]);
            painter.circle_filled(at(0.0, 7.5), 1.3, color);
        }
        Icon::Swap => {
            line(&[(-8.0, -3.0), (8.0, -3.0)]);
            line(&[(4.0, -7.0), (8.0, -3.0), (4.0, 1.0)]);
            line(&[(8.0, 4.0), (-8.0, 4.0)]);
            line(&[(-4.0, 0.0), (-8.0, 4.0), (-4.0, 8.0)]);
        }
        Icon::Reset => {
            // An open circle turning back: the arrow sits at the start of the arc.
            let arc: Vec<(f32, f32)> = (0..=10)
                .map(|step| {
                    let angle = (-60.0_f32 + 300.0 * step as f32 / 10.0).to_radians();
                    (7.0 * angle.cos(), 7.0 * angle.sin())
                })
                .collect();
            line(&arc);
            line(&[(3.0, -8.0), (3.5, -4.0), (7.5, -4.5)]);
        }
        Icon::Text => {
            line(&[(-7.0, -6.0), (-7.0, -8.0), (7.0, -8.0), (7.0, -6.0)]);
            line(&[(0.0, -8.0), (0.0, 8.0)]);
            line(&[(-3.0, 8.0), (3.0, 8.0)]);
        }
        Icon::BigLetters => {
            // A tall letter A drawn in outline: a letter made of strokes.
            line(&[
                (-9.0, 9.0),
                (-2.0, -9.0),
                (2.0, -9.0),
                (9.0, 9.0),
                (5.0, 9.0),
            ]);
            line(&[
                (5.0, 9.0),
                (3.4, 4.5),
                (-3.4, 4.5),
                (-5.0, 9.0),
                (-9.0, 9.0),
            ]);
            line(&[(-2.0, 0.5), (0.0, -5.0), (2.0, 0.5), (-2.0, 0.5)]);
        }
        Icon::BigPixels => {
            // A letter T made of square pixels: a glyph made big.
            for (x, y) in [(-1, -1), (0, -1), (1, -1), (0, 0), (0, 1)] {
                let pixel =
                    Rect::from_center_size(at(x as f32 * 6.0, y as f32 * 6.0), vec2(5.0, 5.0));
                painter.rect_filled(pixel, 0.0, color);
            }
        }
        Icon::FlipHorizontal | Icon::FlipVertical => {
            // A dotted axis with a triangle on each side of it, the second one filled.
            let across = icon == Icon::FlipHorizontal;
            let on_axis = |along: f32, across_axis: f32| {
                if across {
                    (across_axis, along)
                } else {
                    (along, across_axis)
                }
            };
            let mut along = -9.0;
            while along < 9.0 {
                let end = (along + 3.0_f32).min(9.0);
                line(&[on_axis(along, 0.0), on_axis(end, 0.0)]);
                along += 5.0;
            }
            let triangle = |side: f32| -> Vec<Pos2> {
                [(-6.0, 3.0), (6.0, 3.0), (-6.0, 9.0)]
                    .into_iter()
                    .map(|(along, far)| {
                        let (x, y) = on_axis(along, side * far);
                        at(x, y)
                    })
                    .collect()
            };
            let mut outline = triangle(-1.0);
            outline.push(outline[0]);
            painter.add(egui::Shape::line(outline, stroke));
            painter.add(egui::Shape::convex_polygon(triangle(1.0), color, stroke));
        }
        Icon::BrushRound => {
            painter.circle_filled(at(0.0, 0.0), 6.0, color);
        }
        Icon::BrushSquare => {
            painter.rect_filled(
                Rect::from_center_size(at(0.0, 0.0), vec2(11.0, 11.0)),
                1.0,
                color,
            );
        }
        Icon::BrushHorizontal => {
            painter.rect_filled(
                Rect::from_center_size(at(0.0, 0.0), vec2(16.0, 5.0)),
                1.0,
                color,
            );
        }
        Icon::BrushVertical => {
            painter.rect_filled(
                Rect::from_center_size(at(0.0, 0.0), vec2(5.0, 16.0)),
                1.0,
                color,
            );
        }
        Icon::Filled => {
            // The shape of the Rect tool, filled: shapes drawn solid.
            painter.rect_filled(Rect::from_center_size(center, vec2(16.0, 12.0)), 1.0, color);
        }
        Icon::MirrorLeftRight | Icon::MirrorTopBottom => {
            // A dashed axis with an arc on each side of it, one the mirror image of the other.
            let across = icon == Icon::MirrorLeftRight;
            let on_axis = |along: f32, across_axis: f32| {
                if across {
                    (across_axis, along)
                } else {
                    (along, across_axis)
                }
            };
            let mut along = -9.0;
            while along < 9.0 {
                let end = (along + 3.0_f32).min(9.0);
                line(&[on_axis(along, 0.0), on_axis(end, 0.0)]);
                along += 5.0;
            }
            for side in [-1.0_f32, 1.0] {
                let arc: Vec<(f32, f32)> = (0..=8)
                    .map(|step| {
                        let angle = (step as f32 * 22.5).to_radians();
                        on_axis(-6.0 * angle.cos(), side * (3.0 + 5.0 * angle.sin()))
                    })
                    .collect();
                line(&arc);
            }
        }
        Icon::RotateRight | Icon::RotateLeft => {
            // An arc that turns clockwise and ends in an arrow head; the other way is its mirror
            // image.
            let side = if icon == Icon::RotateRight { 1.0 } else { -1.0 };
            let arc: Vec<(f32, f32)> = (0..=18)
                .map(|step| {
                    let angle = (90.0_f32 + step as f32 * 15.0).to_radians();
                    (side * 6.5 * angle.cos(), 6.5 * angle.sin())
                })
                .collect();
            line(&arc);
            line(&[(side * 3.0, -3.5), (side * 6.5, 0.0), (side * 10.0, -3.5)]);
        }
        // Playback: a filled triangle plays, an outlined one steps by one frame.
        Icon::FirstFrame => {
            line(&[(-7.0, -7.0), (-7.0, 7.0)]);
            fill(&[(6.0, -7.0), (-4.0, 0.0), (6.0, 7.0)]);
        }
        Icon::PreviousFrame => {
            line(&[(4.0, -7.0), (-6.0, 0.0), (4.0, 7.0), (4.0, -7.0)]);
            line(&[(8.0, -7.0), (8.0, 7.0)]);
        }
        Icon::Play => fill(&[(-5.0, -8.0), (8.0, 0.0), (-5.0, 8.0)]),
        Icon::Pause => {
            for x in [-6.0, 2.0] {
                let bar = Rect::from_min_size(at(x, -7.0), vec2(4.0, 14.0));
                painter.rect_filled(bar, 1.0, color);
            }
        }
        Icon::NextFrame => {
            line(&[(-4.0, -7.0), (6.0, 0.0), (-4.0, 7.0), (-4.0, -7.0)]);
            line(&[(-8.0, -7.0), (-8.0, 7.0)]);
        }
        Icon::LastFrame => {
            line(&[(7.0, -7.0), (7.0, 7.0)]);
            fill(&[(-6.0, -7.0), (4.0, 0.0), (-6.0, 7.0)]);
        }
        Icon::Loop => {
            let mut top = quad((-8.0, -2.0), (-8.0, -5.0), (-5.0, -5.0));
            top.insert(0, (-8.0, 2.0));
            top.push((7.0, -5.0));
            line(&top);
            line(&[(4.0, -8.0), (7.0, -5.0), (4.0, -2.0)]);
            let mut bottom = quad((8.0, 2.0), (8.0, 5.0), (5.0, 5.0));
            bottom.insert(0, (8.0, -2.0));
            bottom.push((-7.0, 5.0));
            line(&bottom);
            line(&[(-4.0, 8.0), (-7.0, 5.0), (-4.0, 2.0)]);
        }
        Icon::Onion => {
            // The frame behind shows through, dashed; the current one stands in front.
            let behind = [
                at(-9.0, -9.0),
                at(3.0, -9.0),
                at(3.0, 3.0),
                at(-9.0, 3.0),
                at(-9.0, -9.0),
            ];
            painter.extend(egui::Shape::dashed_line(&behind, stroke, 2.5, 2.0));
            let front = Rect::from_min_size(at(-3.0, -3.0), vec2(12.0, 12.0));
            painter.rect_stroke(front, 2.0, stroke, StrokeKind::Middle);
        }
        Icon::Chevron => line(&[(-3.0, -1.5), (0.0, 1.5), (3.0, -1.5)]),
        Icon::More => {
            for x in [-5.0, 0.0, 5.0] {
                painter.circle_filled(at(x, 0.0), 1.6, color);
            }
        }
        Icon::Clock => {
            painter.circle_stroke(center, 8.5, stroke);
            line(&[(0.0, -5.0), (0.0, 0.0), (4.0, 3.0)]);
        }
        Icon::AddFrame => {
            let frame = Rect::from_min_size(at(-9.0, -8.0), vec2(11.0, 15.0));
            painter.rect_stroke(frame, 1.5, stroke, StrokeKind::Middle);
            line(&[(6.0, -4.0), (6.0, 4.0)]);
            line(&[(2.0, 0.0), (10.0, 0.0)]);
        }
        Icon::DuplicateFrame => {
            // The copy behind, hidden where the one in front covers it.
            line(&[
                (-3.0, 4.0),
                (-8.0, 4.0),
                (-8.0, -9.0),
                (2.0, -9.0),
                (2.0, -4.0),
            ]);
            let front = Rect::from_min_size(at(-3.0, -4.0), vec2(10.0, 13.0));
            painter.rect_stroke(front, 1.5, stroke, StrokeKind::Middle);
        }
        Icon::Trash => {
            line(&[(-8.0, -5.0), (8.0, -5.0)]);
            line(&[(-3.0, -5.0), (-3.0, -8.0), (3.0, -8.0), (3.0, -5.0)]);
            line(&[(-6.0, -5.0), (-5.0, 8.0), (5.0, 8.0), (6.0, -5.0)]);
            line(&[(-2.0, -1.0), (-2.0, 5.0)]);
            line(&[(2.0, -1.0), (2.0, 5.0)]);
        }
        Icon::MoveFrameLeft | Icon::MoveFrameRight => {
            // Drawn for the right, mirrored for the left.
            let side = if icon == Icon::MoveFrameRight {
                1.0
            } else {
                -1.0
            };
            let (a, b) = (center.x - side * 9.0, center.x - side * 1.0);
            let frame = Rect::from_x_y_ranges(a.min(b)..=a.max(b), center.y - 7.0..=center.y + 7.0);
            painter.rect_stroke(frame, 1.5, stroke, StrokeKind::Middle);
            line(&[(side * 3.0, 0.0), (side * 10.0, 0.0)]);
            line(&[(side * 7.0, -3.0), (side * 10.0, 0.0), (side * 7.0, 3.0)]);
        }
        Icon::AddLayer => {
            line(&[
                (-9.0, -2.0),
                (-2.0, -6.0),
                (5.0, -2.0),
                (-2.0, 2.0),
                (-9.0, -2.0),
            ]);
            line(&[(-9.0, 3.0), (-2.0, 7.0), (5.0, 3.0)]);
            line(&[(7.0, -9.0), (7.0, -3.0)]);
            line(&[(4.0, -6.0), (10.0, -6.0)]);
        }
        Icon::MoveLayerUp => {
            line(&[(0.0, 8.0), (0.0, -8.0)]);
            line(&[(-5.0, -3.0), (0.0, -8.0), (5.0, -3.0)]);
        }
        Icon::MoveLayerDown => {
            line(&[(0.0, -8.0), (0.0, 8.0)]);
            line(&[(-5.0, 3.0), (0.0, 8.0), (5.0, 3.0)]);
        }
        Icon::Eye | Icon::EyeClosed => {
            let mut almond = quad((-10.0, 0.0), (0.0, -9.0), (10.0, 0.0));
            almond.extend(
                quad((10.0, 0.0), (0.0, 9.0), (-10.0, 0.0))
                    .into_iter()
                    .skip(1),
            );
            line(&almond);
            if icon == Icon::Eye {
                painter.circle_stroke(center, 3.0, stroke);
            } else {
                line(&[(-8.0, 8.0), (8.0, -8.0)]);
            }
        }
        Icon::Lock => {
            let body = Rect::from_min_size(at(-6.0, -1.0), vec2(12.0, 9.0));
            painter.rect_filled(body, 1.5, color);
            line(&[
                (-3.5, -1.0),
                (-3.5, -4.0),
                (-2.5, -6.6),
                (0.0, -8.0),
                (2.5, -6.6),
                (3.5, -4.0),
                (3.5, -1.0),
            ]);
        }
        Icon::Unlock => {
            let body = Rect::from_min_size(at(-6.0, -1.0), vec2(12.0, 9.0));
            painter.rect_stroke(body, 1.5, stroke, StrokeKind::Middle);
            line(&[
                (-3.5, -1.0),
                (-3.5, -4.0),
                (-2.5, -6.6),
                (0.0, -8.0),
                (2.5, -6.6),
                (3.5, -5.0),
            ]);
        }
        Icon::CellShape => {
            // A tall cell and a square one: the shape of the cells.
            painter.rect_stroke(
                Rect::from_min_size(at(-9.0, -8.0), vec2(8.0, 16.0)),
                1.5,
                stroke,
                StrokeKind::Middle,
            );
            painter.rect_stroke(
                Rect::from_min_size(at(2.0, -4.0), vec2(8.0, 8.0)),
                1.5,
                stroke,
                StrokeKind::Middle,
            );
        }
        Icon::Reference => {
            // A picture: its frame, a mountain range along the bottom and a sun above it.
            let frame = Rect::from_center_size(center, vec2(20.0, 16.0));
            painter.rect_stroke(frame, 1.5, stroke, StrokeKind::Middle);
            line(&[
                (-10.0, 6.0),
                (-4.0, -1.0),
                (0.0, 3.0),
                (3.0, 0.0),
                (10.0, 6.0),
            ]);
            painter.circle_stroke(at(4.5, -4.0), 2.0, stroke);
        }
        Icon::Filters => {
            // Three sliders, their knobs at different places: settings to tune.
            for (y, knob) in [(-6.0, -4.0), (0.0, 4.0), (6.0, -1.0)] {
                line(&[(-10.0, y), (10.0, y)]);
                painter.circle_filled(at(knob, y), 2.5, color);
            }
        }
        Icon::MoveTool => {
            // A cross of two lines with an arrowhead at each end: a layer that goes any way.
            line(&[(-10.0, 0.0), (10.0, 0.0)]);
            line(&[(0.0, -10.0), (0.0, 10.0)]);
            line(&[(-7.0, -3.0), (-10.0, 0.0), (-7.0, 3.0)]);
            line(&[(7.0, -3.0), (10.0, 0.0), (7.0, 3.0)]);
            line(&[(-3.0, -7.0), (0.0, -10.0), (3.0, -7.0)]);
            line(&[(-3.0, 7.0), (0.0, 10.0), (3.0, 7.0)]);
        }
    }
}

/// The outline of the rectangle from (`l`, `t`) to (`r`, `b`) with its right corners rounded
/// by `radius`, and its left ones too when `round_left`, clockwise from the top left.
fn rounded(l: f32, t: f32, r: f32, b: f32, radius: f32, round_left: bool) -> Vec<(f32, f32)> {
    let corner = |cx: f32, cy: f32, from: f32| -> Vec<(f32, f32)> {
        (0..=3)
            .map(|i| {
                let (sin, cos) = (from + 30.0 * i as f32).to_radians().sin_cos();
                (cx + radius * cos, cy + radius * sin)
            })
            .collect()
    };
    let mut points = vec![];
    if round_left {
        points.extend(corner(l + radius, t + radius, 180.0));
    } else {
        points.push((l, t));
    }
    points.extend(corner(r - radius, t + radius, 270.0));
    points.extend(corner(r - radius, b - radius, 0.0));
    if round_left {
        points.extend(corner(l + radius, b - radius, 90.0));
    } else {
        points.push((l, b));
    }
    points
}

/// Points along the quadratic curve from `a` to `b` pulled toward `control`, both ends
/// included: enough of them for a smooth line at icon size.
fn quad(a: (f32, f32), control: (f32, f32), b: (f32, f32)) -> Vec<(f32, f32)> {
    const STEPS: usize = 8;
    (0..=STEPS)
        .map(|i| {
            let t = i as f32 / STEPS as f32;
            let u = 1.0 - t;
            (
                u * u * a.0 + 2.0 * u * t * control.0 + t * t * b.0,
                u * u * a.1 + 2.0 * u * t * control.1 + t * t * b.1,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_draws_something() {
        for icon in Icon::ALL {
            let ctx = egui::Context::default();
            let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                paint(
                    ui.painter(),
                    Rect::from_min_size(Pos2::ZERO, vec2(32.0, 32.0)),
                    icon,
                    theme::TEXT,
                );
            });
            let drawn = output.shapes.len();
            // Nothing goes to a graphics card here: drop the texture changes explicitly.
            output.drop_without_applying_deltas();
            assert!(drawn > 0, "{icon:?} is blank");
        }
    }

    /// The area an icon covers, drawn in a 32-point square at the origin.
    fn covered(icon: Icon) -> Rect {
        let ctx = egui::Context::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            paint(
                ui.painter(),
                Rect::from_min_size(Pos2::ZERO, vec2(32.0, 32.0)),
                icon,
                theme::TEXT,
            );
        });
        let area = output
            .shapes
            .iter()
            .map(|shape| shape.shape.visual_bounding_rect())
            .fold(Rect::NOTHING, |all, one| all.union(one));
        output.drop_without_applying_deltas();
        area
    }

    #[test]
    fn mirrored_icons_cover_mirrored_areas() {
        for (left, right) in [
            (Icon::MoveFrameLeft, Icon::MoveFrameRight),
            (Icon::PreviousFrame, Icon::NextFrame),
            (Icon::FirstFrame, Icon::LastFrame),
        ] {
            let (left, right) = (covered(left), covered(right));
            assert!(
                (left.width() - right.width()).abs() < 0.5,
                "{left:?} {right:?}"
            );
            assert!(
                (left.left() - (32.0 - right.right())).abs() < 0.5,
                "{left:?} {right:?}"
            );
        }
    }

    #[test]
    fn a_sized_button_takes_exactly_its_size() {
        let ctx = egui::Context::default();
        let mut rect = Rect::NOTHING;
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            rect = button_sized(ui, Icon::Eye, 24.0, "Eye", "Eye", false, true).rect;
        });
        output.drop_without_applying_deltas();
        assert_eq!(rect.size(), vec2(24.0, 24.0));
    }
}
