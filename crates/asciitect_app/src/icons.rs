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
    Fit,
    Pencil,
    Eraser,
    Line,
    Rect,
    Ellipse,
    Fill,
    Picker,
    Select,
    Text,
    Keyboard,
    Swap,
    FlipHorizontal,
    FlipVertical,
    RotateRight,
    RotateLeft,
    MirrorLeftRight,
    MirrorTopBottom,
    Filled,
}

impl Icon {
    pub const ALL: [Icon; 27] = [
        Self::New,
        Self::Open,
        Self::Save,
        Self::Export,
        Self::Undo,
        Self::Redo,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::Fit,
        Self::Pencil,
        Self::Eraser,
        Self::Line,
        Self::Rect,
        Self::Ellipse,
        Self::Fill,
        Self::Picker,
        Self::Select,
        Self::Text,
        Self::Keyboard,
        Self::Swap,
        Self::FlipHorizontal,
        Self::FlipVertical,
        Self::RotateRight,
        Self::RotateLeft,
        Self::MirrorLeftRight,
        Self::MirrorTopBottom,
        Self::Filled,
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
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(BUTTON, BUTTON), sense);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
    if ui.is_rect_visible(rect) {
        if selected || response.hovered() {
            ui.painter().rect_filled(rect, 6.0, theme::CARD2);
        }
        let color = if !enabled {
            theme::DIM.linear_multiply(0.4)
        } else if selected || response.hovered() {
            theme::BLUE
        } else {
            theme::TEXT
        };
        paint(ui.painter(), rect, icon, color);
    }
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    response.on_hover_text(tip)
}

/// Draws an icon centered in `rect`, within about 10 points of the center.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let center = rect.center();
    let stroke = Stroke::new(1.5, color);
    let at = |x: f32, y: f32| center + vec2(x, y);
    let line = |points: &[(f32, f32)]| {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| at(x, y)).collect();
        painter.add(egui::Shape::line(points, stroke));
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
            line(&[(0.0, -9.0), (0.0, 4.0)]);
            line(&[(-4.0, 0.0), (0.0, 4.0), (4.0, 0.0)]);
            line(&[(-8.0, 2.0), (-8.0, 8.0), (8.0, 8.0), (8.0, 2.0)]);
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
        Icon::Fit => {
            line(&[(-8.0, -4.0), (-8.0, -8.0), (-4.0, -8.0)]);
            line(&[(4.0, -8.0), (8.0, -8.0), (8.0, -4.0)]);
            line(&[(8.0, 4.0), (8.0, 8.0), (4.0, 8.0)]);
            line(&[(-4.0, 8.0), (-8.0, 8.0), (-8.0, 4.0)]);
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
            line(&[
                (-3.0, 8.0),
                (-8.0, 3.0),
                (2.0, -7.0),
                (7.0, -2.0),
                (-3.0, 8.0),
            ]);
            line(&[(-4.0, -1.0), (1.0, 4.0)]);
            line(&[(-3.0, 8.0), (8.0, 8.0)]);
        }
        Icon::Line => {
            line(&[(-7.0, 7.0), (7.0, -7.0)]);
            painter.circle_filled(at(-7.0, 7.0), 2.0, color);
            painter.circle_filled(at(7.0, -7.0), 2.0, color);
        }
        Icon::Rect => {
            let square = Rect::from_center_size(center, vec2(16.0, 12.0));
            painter.rect_stroke(square, 1.0, stroke, StrokeKind::Middle);
        }
        Icon::Ellipse => {
            painter.add(egui::epaint::EllipseShape::stroke(
                center,
                vec2(8.0, 6.0),
                stroke,
            ));
        }
        Icon::Fill => {
            line(&[
                (-8.0, 0.0),
                (-1.0, -7.0),
                (6.0, 0.0),
                (-1.0, 7.0),
                (-8.0, 0.0),
            ]);
            line(&[(-4.0, -4.0), (-7.0, -7.0)]);
            painter.circle_filled(at(8.0, 6.0), 1.8, color);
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
        Icon::Keyboard => {
            let body = Rect::from_center_size(center, vec2(22.0, 16.0));
            painter.rect_stroke(body, 3.0, stroke, StrokeKind::Inside);
            for x in [-6.0, -2.0, 2.0, 6.0] {
                for y in [-3.0, 1.0] {
                    painter.circle_filled(at(x, y), 0.8, color);
                }
            }
            line(&[(-5.0, 5.0), (5.0, 5.0)]);
        }
        Icon::Swap => {
            line(&[(-8.0, -3.0), (8.0, -3.0)]);
            line(&[(4.0, -7.0), (8.0, -3.0), (4.0, 1.0)]);
            line(&[(8.0, 4.0), (-8.0, 4.0)]);
            line(&[(-4.0, 0.0), (-8.0, 4.0), (-4.0, 8.0)]);
        }
        Icon::Text => {
            line(&[(-7.0, -6.0), (-7.0, -8.0), (7.0, -8.0), (7.0, -6.0)]);
            line(&[(0.0, -8.0), (0.0, 8.0)]);
            line(&[(-3.0, 8.0), (3.0, 8.0)]);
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
        Icon::Filled => {
            // A filled rectangle with a filled ellipse overlapping its corner.
            painter.rect_filled(
                Rect::from_center_size(at(-3.0, 2.0), vec2(12.0, 9.0)),
                1.0,
                color,
            );
            painter.add(egui::epaint::EllipseShape::filled(
                at(4.0, -2.0),
                vec2(6.0, 5.0),
                color,
            ));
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
    }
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
}
