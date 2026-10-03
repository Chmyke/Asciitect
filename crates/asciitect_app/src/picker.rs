//! The color picker: a saturation and value square over a hue strip. The math is plain
//! functions; `show` only paints them and turns the pointer into a position.

use asciitect_core::Rgb;
use eframe::egui::{
    Color32, CursorIcon, Mesh, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
    WidgetInfo, WidgetType, lerp, pos2, remap_clamp, vec2,
};

use crate::theme;

/// Name of the square that picks saturation and value.
pub const SV_SQUARE: &str = "Saturation and value";

/// Name of the strip that picks the hue.
pub const HUE_STRIP: &str = "Hue";

/// Height of the saturation and value square, in points.
pub const SQUARE_HEIGHT: f32 = 120.0;

/// Height of the hue strip, in points.
pub const STRIP_HEIGHT: f32 = 14.0;

/// Cells per side of the square's gradient mesh: enough for it to look smooth.
const GRID: u32 = 24;

/// Radius of the ring that marks a position in the square, in points.
const RING_RADIUS: f32 = 5.0;

/// A color as hue, saturation and value, each from 0 to 1. The picker keeps this rather than
/// RGB: a grey or a black has no hue in RGB, and dragging through one must not lose it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hsv {
    pub h: f32,
    pub s: f32,
    pub v: f32,
}

impl Hsv {
    /// `rgb` as hue, saturation and value. A grey has no hue: it gets `grey_hue`.
    pub fn of(rgb: Rgb, grey_hue: f32) -> Self {
        let [r, g, b] = [rgb.r, rgb.g, rgb.b].map(|channel| f32::from(channel) / 255.0);
        let max = r.max(g).max(b);
        let delta = max - r.min(g).min(b);
        let h = if delta == 0.0 {
            grey_hue
        } else {
            let sixths = if max == r {
                ((g - b) / delta).rem_euclid(6.0)
            } else if max == g {
                (b - r) / delta + 2.0
            } else {
                (r - g) / delta + 4.0
            };
            sixths / 6.0
        };
        let s = if max == 0.0 { 0.0 } else { delta / max };
        Self { h, s, v: max }
    }

    pub fn to_rgb(self) -> Rgb {
        let (s, v) = (self.s.clamp(0.0, 1.0), self.v.clamp(0.0, 1.0));
        // A full turn is the start of the next one: red again.
        let sixths = self.h.rem_euclid(1.0) * 6.0;
        let (sector, fraction) = (sixths.floor(), sixths.fract());
        let low = v * (1.0 - s);
        let falling = v * (1.0 - s * fraction);
        let rising = v * (1.0 - s * (1.0 - fraction));
        let (r, g, b) = match sector as u8 {
            0 => (v, rising, low),
            1 => (falling, v, low),
            2 => (low, v, rising),
            3 => (low, falling, v),
            4 => (rising, low, v),
            _ => (v, low, falling),
        };
        let byte = |channel: f32| (channel * 255.0).round() as u8;
        Rgb::new(byte(r), byte(g), byte(b))
    }
}

/// Saturation and value under `pos` in the square `rect`, clamped to the square.
pub fn sv_at(rect: Rect, pos: Pos2) -> (f32, f32) {
    (
        remap_clamp(pos.x, rect.left()..=rect.right(), 0.0..=1.0),
        remap_clamp(pos.y, rect.bottom()..=rect.top(), 0.0..=1.0),
    )
}

/// Where saturation `s` and value `v` lie in the square `rect`.
pub fn sv_pos(rect: Rect, s: f32, v: f32) -> Pos2 {
    pos2(
        lerp(rect.left()..=rect.right(), s),
        lerp(rect.bottom()..=rect.top(), v),
    )
}

/// The hue under `pos` on the strip `rect`, clamped to the strip.
pub fn hue_at(rect: Rect, pos: Pos2) -> f32 {
    remap_clamp(pos.x, rect.left()..=rect.right(), 0.0..=1.0)
}

/// Where hue `h` lies along the strip `rect`.
pub fn hue_x(rect: Rect, h: f32) -> f32 {
    lerp(rect.left()..=rect.right(), h)
}

fn paint_color(hsv: Hsv) -> Color32 {
    let rgb = hsv.to_rgb();
    Color32::from_rgb(rgb.r, rgb.g, rgb.b)
}

/// The gradient of the square for `hue`: white to the pure hue along the top, darkening to
/// black downward. A grid of vertices, as a corner-to-corner blend would not follow the
/// product of saturation and value.
pub fn square_mesh(rect: Rect, hue: f32) -> Mesh {
    let mut mesh = Mesh::default();
    let side = GRID + 1;
    for row in 0..=GRID {
        for column in 0..=GRID {
            let (s, v) = (column as f32 / GRID as f32, 1.0 - row as f32 / GRID as f32);
            mesh.colored_vertex(sv_pos(rect, s, v), paint_color(Hsv { h: hue, s, v }));
            if row < GRID && column < GRID {
                let first = row * side + column;
                mesh.add_triangle(first, first + 1, first + side);
                mesh.add_triangle(first + 1, first + side, first + side + 1);
            }
        }
    }
    mesh
}

/// The gradient of the strip: the six segments of the hue circle.
pub fn strip_mesh(rect: Rect) -> Mesh {
    const SEGMENTS: u32 = 6;
    let mut mesh = Mesh::default();
    for segment in 0..=SEGMENTS {
        let h = segment as f32 / SEGMENTS as f32;
        let color = paint_color(Hsv { h, s: 1.0, v: 1.0 });
        let x = hue_x(rect, h);
        mesh.colored_vertex(pos2(x, rect.top()), color);
        mesh.colored_vertex(pos2(x, rect.bottom()), color);
        if segment < SEGMENTS {
            let first = 2 * segment;
            mesh.add_triangle(first, first + 1, first + 2);
            mesh.add_triangle(first + 1, first + 2, first + 3);
        }
    }
    mesh
}

/// Shows the square and the strip for `hsv`. Returns whether the pointer moved it.
pub fn show(ui: &mut Ui, hsv: &mut Hsv) -> bool {
    let width = ui.available_width();
    let mut moved = false;

    let (square, response) =
        ui.allocate_exact_size(vec2(width, SQUARE_HEIGHT), Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, SV_SQUARE));
    if let Some(pos) = response.interact_pointer_pos() {
        (hsv.s, hsv.v) = sv_at(square, pos);
        moved = true;
    }
    response.on_hover_cursor(CursorIcon::Crosshair);
    if ui.is_rect_visible(square) {
        paint_square(&ui.painter_at(square), square, *hsv);
    }

    let (strip, response) =
        ui.allocate_exact_size(vec2(width, STRIP_HEIGHT), Sense::click_and_drag());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, HUE_STRIP));
    if let Some(pos) = response.interact_pointer_pos() {
        hsv.h = hue_at(strip, pos);
        moved = true;
    }
    response.on_hover_cursor(CursorIcon::Crosshair);
    if ui.is_rect_visible(strip) {
        paint_strip(&ui.painter_at(strip), strip, *hsv);
    }
    moved
}

// The painters below are clipped to their widget: a marker on an edge is cut, not drawn
// over the neighbors.

fn paint_square(painter: &Painter, rect: Rect, hsv: Hsv) {
    painter.add(Shape::mesh(square_mesh(rect, hsv.h)));
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0, theme::LINE), StrokeKind::Inside);
    let center = sv_pos(rect, hsv.s, hsv.v);
    painter.circle_stroke(center, RING_RADIUS + 1.0, Stroke::new(1.0, Color32::BLACK));
    painter.circle_stroke(center, RING_RADIUS, Stroke::new(1.5, Color32::WHITE));
}

fn paint_strip(painter: &Painter, rect: Rect, hsv: Hsv) {
    painter.add(Shape::mesh(strip_mesh(rect)));
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0, theme::LINE), StrokeKind::Inside);
    let x = hue_x(rect, hsv.h);
    let line = [pos2(x, rect.top()), pos2(x, rect.bottom())];
    painter.line_segment(line, Stroke::new(3.5, Color32::BLACK));
    painter.line_segment(line, Stroke::new(1.5, Color32::WHITE));
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::Palette;
    use eframe::egui::{Context, RawInput, pos2, vec2};

    fn square() -> Rect {
        Rect::from_min_size(pos2(10.0, 20.0), vec2(148.0, SQUARE_HEIGHT))
    }

    fn strip() -> Rect {
        Rect::from_min_size(pos2(10.0, 150.0), vec2(148.0, STRIP_HEIGHT))
    }

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn the_palette_survives_a_trip_through_hsv() {
        for &rgb in Palette::resurrect_64().colors() {
            assert_eq!(Hsv::of(rgb, 0.0).to_rgb(), rgb, "{}", rgb.to_hex());
        }
    }

    #[test]
    fn every_sixteenth_color_survives_a_trip_through_hsv() {
        for r in (0..=255u8).step_by(15) {
            for g in (0..=255u8).step_by(15) {
                for b in (0..=255u8).step_by(15) {
                    let rgb = Rgb::new(r, g, b);
                    assert_eq!(Hsv::of(rgb, 0.0).to_rgb(), rgb, "{}", rgb.to_hex());
                }
            }
        }
    }

    #[test]
    fn a_grey_keeps_the_hue_it_is_given() {
        for grey in [
            Rgb::new(0, 0, 0),
            Rgb::new(128, 128, 128),
            Rgb::new(255, 255, 255),
        ] {
            assert_eq!(Hsv::of(grey, 0.6).h, 0.6, "{}", grey.to_hex());
        }
        let hsv = Hsv::of(Rgb::new(0, 255, 0), 0.6);
        assert!(near(hsv.h, 1.0 / 3.0), "a color has its own hue: {hsv:?}");
        assert!(near(hsv.s, 1.0) && near(hsv.v, 1.0));
    }

    #[test]
    fn a_hue_at_full_circle_is_red_again() {
        let red = Hsv {
            h: 1.0,
            s: 1.0,
            v: 1.0,
        };
        assert_eq!(red.to_rgb(), Rgb::new(255, 0, 0));
        let cyan = Hsv {
            h: 0.5,
            s: 1.0,
            v: 1.0,
        };
        assert_eq!(cyan.to_rgb(), Rgb::new(0, 255, 255));
    }

    #[test]
    fn the_corners_of_the_square_are_white_the_hue_and_black() {
        let rect = square();
        assert_eq!(sv_at(rect, rect.left_top()), (0.0, 1.0));
        assert_eq!(sv_at(rect, rect.right_top()), (1.0, 1.0));
        assert_eq!(sv_at(rect, rect.left_bottom()), (0.0, 0.0));
        assert_eq!(sv_at(rect, rect.right_bottom()), (1.0, 0.0));
        let hue = 0.5;
        let at = |s, v| Hsv { h: hue, s, v }.to_rgb();
        assert_eq!(at(0.0, 1.0), Rgb::new(255, 255, 255));
        assert_eq!(at(1.0, 1.0), Rgb::new(0, 255, 255));
        assert_eq!(at(0.0, 0.0), Rgb::new(0, 0, 0));
        assert_eq!(at(1.0, 0.0), Rgb::new(0, 0, 0));
    }

    #[test]
    fn the_square_mesh_paints_its_corners_with_those_colors() {
        let rect = square();
        let mesh = square_mesh(rect, 0.5);
        let color_at = |pos: Pos2| {
            let vertex = mesh.vertices.iter().find(|v| v.pos == pos).unwrap();
            Rgb::new(vertex.color.r(), vertex.color.g(), vertex.color.b())
        };
        assert_eq!(color_at(rect.left_top()), Rgb::new(255, 255, 255));
        assert_eq!(color_at(rect.right_top()), Rgb::new(0, 255, 255));
        assert_eq!(color_at(rect.left_bottom()), Rgb::new(0, 0, 0));
        assert_eq!(color_at(rect.right_bottom()), Rgb::new(0, 0, 0));
        assert!(
            mesh.vertices.iter().all(|v| rect.contains(v.pos)),
            "the gradient stays in the square"
        );
    }

    #[test]
    fn positions_outside_the_square_are_clamped_to_it() {
        let rect = square();
        assert_eq!(sv_at(rect, pos2(-50.0, 999.0)), (0.0, 0.0));
        assert_eq!(sv_at(rect, pos2(999.0, -50.0)), (1.0, 1.0));
        let (s, v) = sv_at(rect, rect.center());
        assert!(near(s, 0.5) && near(v, 0.5));
        let back = sv_pos(rect, 0.25, 0.75);
        let (s, v) = sv_at(rect, back);
        assert!(near(s, 0.25) && near(v, 0.75));
    }

    #[test]
    fn the_strip_runs_through_the_hue_circle() {
        let rect = strip();
        assert_eq!(hue_at(rect, rect.left_center()), 0.0);
        assert_eq!(hue_at(rect, rect.right_center()), 1.0);
        assert!(near(hue_at(rect, rect.center()), 0.5));
        assert_eq!(hue_at(rect, pos2(-9.0, 0.0)), 0.0);
        assert_eq!(hue_at(rect, pos2(999.0, 0.0)), 1.0);
        assert!(near(hue_x(rect, 0.25), rect.left() + rect.width() / 4.0));
        let mesh = strip_mesh(rect);
        let at = |t: f32| {
            let x = rect.left() + rect.width() * t;
            let vertex = mesh
                .vertices
                .iter()
                .find(|v| (v.pos.x - x).abs() < 1e-3)
                .unwrap();
            Rgb::new(vertex.color.r(), vertex.color.g(), vertex.color.b())
        };
        let segments = [
            (0.0, Rgb::new(255, 0, 0)),
            (1.0 / 6.0, Rgb::new(255, 255, 0)),
            (2.0 / 6.0, Rgb::new(0, 255, 0)),
            (3.0 / 6.0, Rgb::new(0, 255, 255)),
            (4.0 / 6.0, Rgb::new(0, 0, 255)),
            (5.0 / 6.0, Rgb::new(255, 0, 255)),
            (1.0, Rgb::new(255, 0, 0)),
        ];
        for (t, rgb) in segments {
            assert_eq!(at(t), rgb, "at {t}");
        }
    }

    /// Everything the picker paints, as (clip rectangle, shape) pairs, for the given color.
    fn painted(hsv: Hsv) -> (Rect, Vec<(Rect, Rect)>) {
        let ctx = Context::default();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(400.0, 400.0))),
            ..RawInput::default()
        };
        let mut hsv = hsv;
        let mut widget = Rect::NOTHING;
        let output = ctx.run_ui(input, |ui| {
            ui.set_max_width(148.0);
            show(ui, &mut hsv);
            widget = ui.min_rect();
        });
        let shapes = output
            .shapes
            .iter()
            .map(|clipped| (clipped.clip_rect, clipped.shape.visual_bounding_rect()))
            .collect();
        output.drop_without_applying_deltas();
        (widget, shapes)
    }

    #[test]
    fn nothing_is_painted_outside_the_widget_even_in_the_corners() {
        let corners = [
            Hsv {
                h: 0.0,
                s: 0.0,
                v: 1.0,
            },
            Hsv {
                h: 1.0,
                s: 1.0,
                v: 1.0,
            },
            Hsv {
                h: 0.5,
                s: 1.0,
                v: 0.0,
            },
            Hsv {
                h: 0.25,
                s: 0.0,
                v: 0.0,
            },
        ];
        for hsv in corners {
            let (widget, shapes) = painted(hsv);
            assert!(!shapes.is_empty(), "{hsv:?}");
            assert!(widget.width() >= 147.9, "{widget:?}");
            for (clip, bounds) in shapes {
                let seen = bounds.intersect(clip);
                assert!(
                    !seen.is_positive() || widget.expand(0.5).contains_rect(seen),
                    "{hsv:?}: {seen:?} leaves {widget:?}"
                );
            }
        }
    }
}
