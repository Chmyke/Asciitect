//! ROLE: Draw the borders of the selection, whatever its shape, and the path of a lasso being
//! dragged.
//! INVARIANTS: The borders are worked out again only when the session counts a change of the
//! shape (`selection_revision`) or shows another shape, never for a move that keeps it; a frame
//! finds the bands in sight line by line without walking the others, paints at most
//! `MOST_BANDS` of them (the box of the shape past that), and allocates nothing in proportion
//! to the drawing. A
//! rectangle is drawn as it always was, by egui's 1 pt blue stroke just outside its cells; the
//! bands of any other shape cover the pixels that stroke would, at whole pixels per point.

use std::ops::Range;

use asciitect_core::{Edge, Region, Session};
use eframe::egui::{Mesh, Painter, Rect, Shape, Stroke, StrokeKind, epaint::RectShape, pos2, vec2};

use crate::{theme, view};

/// One stretch of the outline: a band 1 pt thick along a border of the shape, on the side of
/// the cells that are not in it. Coordinates are corners relative to the origin of the shape.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Band {
    /// Along a corner row, or else along a corner column.
    horizontal: bool,
    /// The corner row (or column) of the border.
    at: u32,
    /// The columns (or rows) `from..to` it runs along.
    from: u32,
    to: u32,
    /// Whether the band lies above (or left of) the border, the shape being below (or right).
    before: bool,
    /// Whether it reaches 1 pt past its first and its last end, to close an outer corner. Only
    /// horizontal bands do: the vertical ones end at the corner rows.
    reach: (bool, bool),
}

/// The bands that outline `shape`, from its merged edges: each edge is cut where the side of
/// the shape changes (two cells touching by a corner), and a horizontal band reaches past an
/// end only where both cells beyond it are outside, an outer corner. The cost is linear in the
/// length of the borders.
fn bands(shape: &Region) -> Vec<Band> {
    let taken = |(x, y): (i64, i64)| {
        i32::try_from(x)
            .ok()
            .zip(i32::try_from(y).ok())
            .is_some_and(|cell| shape.contains(cell))
    };
    let origin = shape.bounds();
    let (ox, oy) = (i64::from(origin.x), i64::from(origin.y));
    let mut found = Vec::new();
    for edge in shape.edges() {
        let (horizontal, at, from, to) = match edge {
            Edge::Horizontal { y, x0, x1 } => (true, y, x0, x1),
            Edge::Vertical { x, y0, y1 } => (false, x, y0, y1),
        };
        // The cell before the border (above or left) and the one after, at `along`.
        let cells = |along: i64| {
            let at = i64::from(at);
            if horizontal {
                ((ox + along, oy + at - 1), (ox + along, oy + at))
            } else {
                ((ox + at - 1, oy + along), (ox + at, oy + along))
            }
        };
        let outside_before = |along: u32| !taken(cells(i64::from(along)).0);
        let beyond_free = |along: i64| {
            let (before, after) = cells(along);
            !taken(before) && !taken(after)
        };
        let mut start = from;
        while start < to {
            let before = outside_before(start);
            let mut end = start + 1;
            while end < to && outside_before(end) == before {
                end += 1;
            }
            let reach = if horizontal {
                (
                    beyond_free(i64::from(start) - 1),
                    beyond_free(i64::from(end)),
                )
            } else {
                (false, false)
            };
            found.push(Band {
                horizontal,
                at,
                from: start,
                to: end,
                before,
                reach,
            });
            start = end;
        }
    }
    found
}

/// The place on the screen of the band `band` of a shape whose origin is the cell `origin`, on
/// a canvas of `cols` by `rows` cells drawn in `image`, on a screen of `ppp` pixels per point.
/// As egui does for a stroke outside a rectangle, the borders of the cells are put on whole
/// pixels and the band is 1 pt beyond them, whole pixels or not.
fn band_rect(
    image: Rect,
    (cols, rows): (u32, u32),
    origin: (i32, i32),
    band: &Band,
    ppp: f32,
) -> Rect {
    let cell = vec2(image.width() / cols as f32, image.height() / rows as f32);
    // As `GuiRounding::round_to_pixels`, which egui puts the inside of such a stroke on.
    let corner =
        |start: f32, index: i64, step: f32| ((start + index as f32 * step) * ppp).round() / ppp;
    let corner_x = |x: u32| corner(image.min.x, i64::from(origin.0) + i64::from(x), cell.x);
    let corner_y = |y: u32| corner(image.min.y, i64::from(origin.1) + i64::from(y), cell.y);
    let side = |line: f32| {
        if band.before {
            (line - 1.0, line)
        } else {
            (line, line + 1.0)
        }
    };
    let reach = |on: bool| if on { 1.0 } else { 0.0 };
    if band.horizontal {
        let (top, bottom) = side(corner_y(band.at));
        Rect::from_min_max(
            pos2(corner_x(band.from) - reach(band.reach.0), top),
            pos2(corner_x(band.to) + reach(band.reach.1), bottom),
        )
    } else {
        let (left, right) = side(corner_x(band.at));
        Rect::from_min_max(
            pos2(left, corner_y(band.from)),
            pos2(right, corner_y(band.to)),
        )
    }
}

/// The most bands a frame paints. Past it, as with the wand taking every other cell of a large
/// picture, cells are a few pixels wide and their outline is unreadable: the box of the shape
/// is outlined instead, so that a frame stays short whatever the drawing. One band costs about
/// 0.2 microseconds to paint and tessellate (release build), so this many take about 2 ms.
const MOST_BANDS: usize = 10_000;

/// The bands of a shape, kept line by line so that a frame finds those in sight without
/// walking the others: horizontal ones by corner row then column, vertical ones by corner
/// column then row, the order `bands` gives them in.
struct Lines {
    /// The width and the height of the shape, in cells.
    size: (u32, u32),
    horizontal: Vec<Band>,
    vertical: Vec<Band>,
    /// Where the bands of each corner row start in `horizontal`, then where the last ends.
    row_starts: Vec<usize>,
    /// Where the bands of each corner column start in `vertical`, then where the last ends.
    col_starts: Vec<usize>,
}

impl Lines {
    /// The bands of `shape`, by line.
    fn of(shape: &Region) -> Self {
        let bounds = shape.bounds();
        let (horizontal, vertical): (Vec<Band>, Vec<Band>) =
            bands(shape).into_iter().partition(|band| band.horizontal);
        // The corner lines run from 0 to the side, both included.
        let starts = |found: &[Band], side: u32| -> Vec<usize> {
            (0..=side + 1)
                .map(|line| found.partition_point(|band| band.at < line))
                .collect()
        };
        Lines {
            size: (bounds.w, bounds.h),
            row_starts: starts(&horizontal, bounds.h),
            col_starts: starts(&vertical, bounds.w),
            horizontal,
            vertical,
        }
    }

    /// The bands of `found` on the corner lines `lines` that run over part of `along`, one
    /// slice per line, each found by halving: the cost follows the lines, not the bands.
    fn meeting<'a>(
        found: &'a [Band],
        starts: &'a [usize],
        lines: Range<u32>,
        along: Range<u32>,
    ) -> impl Iterator<Item = &'a [Band]> + Clone + 'a {
        lines.map(move |line| {
            let on = &found[starts[line as usize]..starts[line as usize + 1]];
            let first = on.partition_point(|band| band.to <= along.start);
            let last = on.partition_point(|band| band.from < along.end);
            &on[first..last.max(first)]
        })
    }
}

/// The corner lines along one axis of a shape `side` cells long whose origin is the cell
/// `origin`, on cells `step` points long from `start`, that may hold a band meeting `low..high`.
/// A band is 1 pt thick and may reach 1 pt past its end: a margin of 2 pt, and one more cell
/// for the rounding to pixels. The exact test is left to the painting.
fn lines_in_sight(
    start: f32,
    step: f32,
    origin: i32,
    side: u32,
    (low, high): (f32, f32),
) -> Range<u32> {
    let margin = (2.0 / step).ceil() + 1.0;
    let first = ((low - start) / step).floor() - margin - origin as f32;
    let last = ((high - start) / step).ceil() + margin - origin as f32;
    // An infinite sight saturates, and a NaN (no sight) gives nothing.
    let clamp = |line: f32| line.clamp(0.0, side as f32 + 1.0) as u32;
    clamp(first)..clamp(last)
}

/// Paints the bands of a shape whose origin is the cell `origin`, those in sight only; when
/// more than `MOST_BANDS` meet the sight, the box of the shape instead, as a rectangle.
fn paint_bands(
    painter: &Painter,
    image: Rect,
    size: (u32, u32),
    origin: (i32, i32),
    lines: &Lines,
    ants: bool,
) {
    let sight = painter.clip_rect();
    let ppp = painter.pixels_per_point();
    let cell = vec2(
        image.width() / size.0 as f32,
        image.height() / size.1 as f32,
    );
    let cols = lines_in_sight(
        image.min.x,
        cell.x,
        origin.0,
        lines.size.0,
        (sight.min.x, sight.max.x),
    );
    let rows = lines_in_sight(
        image.min.y,
        cell.y,
        origin.1,
        lines.size.1,
        (sight.min.y, sight.max.y),
    );
    let across = Lines::meeting(
        &lines.horizontal,
        &lines.row_starts,
        rows.clone(),
        cols.clone(),
    );
    let down = Lines::meeting(&lines.vertical, &lines.col_starts, cols, rows);
    let count: usize = across.clone().chain(down.clone()).map(<[Band]>::len).sum();
    if count > MOST_BANDS {
        let (w, h) = lines.size;
        let rect = view::cells_rect(image, size.0, size.1, origin.0, origin.1, w, h);
        paint_box(painter, rect);
        return;
    }
    let phase = ants.then(|| ants_phase(painter));
    let mut walk = Mesh::default();
    for band in across.chain(down).flatten() {
        let rect = band_rect(image, size, origin, band, ppp);
        if rect.intersects(sight) {
            // Already on the pixels it should be: rounding it again would move its outer side.
            painter.add(RectShape::filled(rect, 0.0, theme::BLUE).with_round_to_pixels(false));
            if let Some(phase) = phase {
                add_ants(&mut walk, rect.intersect(sight), phase);
            }
        }
    }
    paint_walk(painter, walk);
}

/// Paints the ants gathered in `walk` as one shape, however many they are.
fn paint_walk(painter: &Painter, walk: Mesh) {
    if !walk.is_empty() {
        painter.add(Shape::mesh(walk));
    }
}

/// Length of one dash of the marching ants, and of the gap after it, in points.
const ANT: f32 = 4.0;
/// How far the ants walk in a second, in points.
const ANT_SPEED: f32 = 16.0;
/// How often the ants take a step.
const ANT_STEP: std::time::Duration = std::time::Duration::from_millis(60);

/// Where the ants are along their path now; asks for the next step to be painted. With the
/// animations of egui turned off (`animation_time` of zero, as in the tests), they stand still.
fn ants_phase(painter: &Painter) -> f32 {
    let ctx = painter.ctx();
    if ctx.global_style().animation_time <= 0.0 {
        return 0.0;
    }
    ctx.request_repaint_after(ANT_STEP);
    let time = ctx.input(|input| input.time) as f32;
    (time * ANT_SPEED).rem_euclid(2.0 * ANT)
}

/// The dashes between `low` and `high` on a path whose dashes start every `2 * ANT` from
/// `-phase`: the parts of the line the light ants cover.
fn dashes(low: f32, high: f32, phase: f32) -> Vec<(f32, f32)> {
    let period = 2.0 * ANT;
    let mut start = low - (low + phase).rem_euclid(period);
    let mut out = Vec::new();
    while start < high {
        let (from, to) = (start.max(low), (start + ANT).min(high));
        if from < to {
            out.push((from, to));
        }
        start += period;
    }
    out
}

/// Adds to `walk` the light ants over the blue band `band`, along its long side: with the blue
/// between them, the dashed line of a selection, walking as `phase` grows.
fn add_ants(walk: &mut Mesh, band: Rect, phase: f32) {
    if !band.is_positive() {
        return;
    }
    let along_x = band.width() >= band.height();
    let (low, high) = if along_x {
        (band.min.x, band.max.x)
    } else {
        (band.min.y, band.max.y)
    };
    for (from, to) in dashes(low, high, phase) {
        let dash = if along_x {
            Rect::from_x_y_ranges(from..=to, band.y_range())
        } else {
            Rect::from_x_y_ranges(band.x_range(), from..=to)
        };
        walk.add_colored_rect(dash, theme::TEXT);
    }
}

/// The four sides of `rect` as bands one point wide, just outside it, as a stroke drawn outside.
fn sides(rect: Rect) -> [Rect; 4] {
    let outer = rect.expand(1.0);
    [
        Rect::from_min_max(outer.min, pos2(outer.max.x, rect.min.y)),
        Rect::from_min_max(pos2(outer.min.x, rect.max.y), outer.max),
        Rect::from_min_max(pos2(outer.min.x, rect.min.y), pos2(rect.min.x, rect.max.y)),
        Rect::from_min_max(pos2(rect.max.x, rect.min.y), pos2(outer.max.x, rect.max.y)),
    ]
}

/// The blue box `rect` with its ants walking around it.
fn paint_box(painter: &Painter, rect: Rect) {
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(1.0, theme::BLUE),
        StrokeKind::Outside,
    );
    let phase = ants_phase(painter);
    let sight = painter.clip_rect();
    let mut walk = Mesh::default();
    for side in sides(rect) {
        add_ants(&mut walk, side.intersect(sight), phase);
    }
    paint_walk(painter, walk);
}

/// The bands worked out for one shape.
struct Drawn {
    /// The session's count of changes of the shape when they were worked out.
    revision: u64,
    /// The shape they outline, at the origin: compared too, so that the count of another
    /// session (a drawing opened since) cannot pass for this one. Its cells are shared with the
    /// selection, so keeping it copies nothing.
    shape: Region,
    lines: Lines,
}

/// The outline of the selection, kept between frames: worked out again when the session says
/// the shape changed, and only moved when it did not.
#[derive(Default)]
pub struct SelectionOutline {
    drawn: Option<Drawn>,
}

impl SelectionOutline {
    /// Paints the borders of `session.selection_outline()` on the canvas drawn in `image`.
    pub fn paint(&mut self, painter: &Painter, image: Rect, session: &Session) {
        let Some(region) = session.selection_outline() else {
            return;
        };
        let bounds = region.bounds();
        let (x, y) = super::on_screen(session, (bounds.x, bounds.y));
        let (cols, rows) = (session.doc().cols(), session.doc().rows());
        if region.is_rect() {
            // egui's own stroke, as ever: the bands match it on whole pixels, but at a screen
            // density such as 125 % its blurred outer edge is a shade darker.
            let rect = view::cells_rect(image, cols, rows, x, y, bounds.w, bounds.h);
            paint_box(painter, rect);
            return;
        }
        let shape = region.at(0, 0);
        let revision = session.selection_revision();
        let fresh = self
            .drawn
            .as_ref()
            .is_some_and(|drawn| drawn.revision == revision && drawn.shape == shape);
        if !fresh {
            self.drawn = Some(Drawn {
                revision,
                lines: Lines::of(&shape),
                shape,
            });
        }
        let Some(drawn) = &self.drawn else {
            return;
        };
        paint_bands(painter, image, (cols, rows), (x, y), &drawn.lines, true);
    }

    /// The count of changes of the shape the bands were worked out at, for the tests.
    #[cfg(test)]
    fn revision(&self) -> Option<u64> {
        self.drawn.as_ref().map(|drawn| drawn.revision)
    }
}

/// The cells a lasso being dragged has gone through, each outlined in blue dots, those in sight
/// only. The path is the pointer's: a few cells, read again each frame.
pub fn lasso_path(painter: &Painter, image: Rect, session: &Session) {
    let Some(path) = session.lasso_path() else {
        return;
    };
    let (cols, rows) = (session.doc().cols(), session.doc().rows());
    let sight = painter.clip_rect();
    for &cell in path {
        let (x, y) = super::on_screen(session, cell);
        let rect = view::cells_rect(image, cols, rows, x, y, 1, 1);
        if rect.intersects(sight) {
            // Inside the cell, as the marks of the glyphs a font lacks.
            crate::fonts::dotted_outline(painter, rect.shrink(1.0), theme::BLUE);
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use asciitect_core::{Document, Tool};
    use eframe::egui;
    use egui_kittest::Harness;

    fn band(horizontal: bool, at: u32, (from, to): (u32, u32), before: bool) -> Band {
        Band {
            horizontal,
            at,
            from,
            to,
            before,
            reach: (false, false),
        }
    }

    #[test]
    fn a_rectangle_gives_four_bands_reaching_round_its_corners() {
        let found = bands(&Region::rect(3, 2, 4, 2).unwrap());
        let reaching = |band: Band| Band {
            reach: (true, true),
            ..band
        };
        assert_eq!(
            found,
            vec![
                reaching(band(true, 0, (0, 4), true)),
                reaching(band(true, 2, (0, 4), false)),
                band(false, 0, (0, 2), true),
                band(false, 4, (0, 2), false),
            ]
        );
    }

    #[test]
    fn an_l_reaches_round_its_outer_corners_only() {
        // A column of two and a foot right of its lower cell.
        let shape = Region::from_cells([(0, 0), (0, 1), (1, 1)]).unwrap();
        let found = bands(&shape);
        let top = Band {
            reach: (true, true),
            ..band(true, 0, (0, 1), true)
        };
        // Over the foot: an inner corner on the left, an outer one on the right.
        let step = Band {
            reach: (false, true),
            ..band(true, 1, (1, 2), true)
        };
        let bottom = Band {
            reach: (true, true),
            ..band(true, 2, (0, 2), false)
        };
        assert_eq!(found[..3], [top, step, bottom]);
        assert_eq!(
            found[3..],
            [
                band(false, 0, (0, 2), true),
                band(false, 1, (0, 1), false),
                band(false, 2, (1, 2), false),
            ]
        );
    }

    #[test]
    fn two_cells_touching_by_a_corner_are_outlined_each_on_its_own_side() {
        let shape = Region::from_cells([(0, 0), (1, 1)]).unwrap();
        let found = bands(&shape);
        // The middle row is one merged edge, cut where the side changes, with no reach into
        // the other cell.
        let middle: Vec<_> = found
            .iter()
            .filter(|band| band.horizontal && band.at == 1)
            .copied()
            .collect();
        assert_eq!(
            middle,
            vec![
                Band {
                    reach: (true, false),
                    ..band(true, 1, (0, 1), false)
                },
                Band {
                    reach: (false, true),
                    ..band(true, 1, (1, 2), true)
                },
            ]
        );
    }

    /// The pixels of a window of `size` points at `ppp` pixels per point where `paint` drew on
    /// the background of the canvas.
    fn rendered(ppp: f32, paint: impl Fn(&Painter) + 'static) -> image::RgbaImage {
        let mut harness = Harness::builder()
            .with_size(egui::vec2(120.0, 90.0))
            .with_pixels_per_point(ppp)
            .build_ui(move |ui| {
                let painter = ui.painter();
                painter.rect_filled(ui.max_rect().expand(20.0), 0.0, theme::BG);
                paint(painter);
            });
        harness.run();
        harness.render().expect("the window renders off screen")
    }

    #[test]
    fn the_bands_of_a_rectangle_cover_the_pixels_of_the_stroke_outside_its_cells() {
        // Cells that fall on whole pixels, and cells that do not, on whole pixels per point.
        // At 125 % the blurred outer edge of egui's stroke is a shade darker than the bands':
        // a rectangle keeps the stroke, so only other shapes show that shade.
        for (ppp, image) in [
            (1.0, Rect::from_min_size(pos2(10.0, 8.0), vec2(80.0, 64.0))),
            (1.0, Rect::from_min_size(pos2(10.3, 7.6), vec2(77.7, 61.3))),
            (2.0, Rect::from_min_size(pos2(9.7, 8.2), vec2(71.9, 58.7))),
        ] {
            let (cols, rows) = (10, 8);
            let (x, y, w, h) = (2, 1, 5, 4);
            let before = rendered(ppp, move |painter| {
                let rect = view::cells_rect(image, cols, rows, x, y, w, h);
                let stroke = Stroke::new(1.0, theme::BLUE);
                painter.rect_stroke(rect, 0.0, stroke, StrokeKind::Outside);
            });
            let now = rendered(ppp, move |painter| {
                let shape = Region::rect(0, 0, w, h).unwrap();
                paint_bands(
                    painter,
                    image,
                    (cols, rows),
                    (x, y),
                    &Lines::of(&shape),
                    false,
                );
            });
            let differ = before
                .enumerate_pixels()
                .zip(now.pixels())
                .filter(|((_, _, a), b)| a != b)
                .count();
            assert_eq!(differ, 0, "{ppp} {image:?}");
            let blue = theme::BLUE;
            assert!(
                before
                    .pixels()
                    .any(|p| p.0[..3] == [blue.r(), blue.g(), blue.b()])
            );
        }
    }

    fn session() -> Session {
        let mut session = Session::new(Document::new(8, 6, asciitect_io::default_font()).unwrap());
        session.tool = Tool::Select;
        session
    }

    /// How many blue rectangles a frame drew: the bands.
    #[test]
    fn the_ants_walk_along_the_line_and_stay_on_it() {
        assert_eq!(dashes(0.0, 16.0, 0.0), vec![(0.0, 4.0), (8.0, 12.0)]);
        assert_eq!(
            dashes(0.0, 16.0, 2.0),
            vec![(0.0, 2.0), (6.0, 10.0), (14.0, 16.0)]
        );
        assert_eq!(dashes(3.0, 5.0, 0.0), vec![(3.0, 4.0)]);
        assert!(dashes(5.0, 7.0, 0.0).is_empty(), "a gap");
    }

    fn blue_rects(output: &egui::FullOutput) -> usize {
        output
            .shapes
            .iter()
            .filter(|clipped| {
                matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == theme::BLUE)
            })
            .count()
    }

    /// Paints `outline` for `session` in a frame of its own, as the canvas would, and counts
    /// the bands it drew.
    fn paint(outline: &mut SelectionOutline, session: &Session) -> usize {
        let ctx = egui::Context::default();
        let image = Rect::from_min_size(pos2(0.0, 0.0), vec2(64.0, 48.0));
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            outline.paint(ui.painter(), image, session);
        });
        let found = blue_rects(&output);
        output.textures_delta.clear();
        found
    }

    #[test]
    fn the_outline_of_a_moved_layer_moves_with_it() {
        use asciitect_core::{Property, Value};
        let mut doc = Document::new(8, 6, asciitect_io::default_font()).unwrap();
        let moved = Value::Point((2, 1));
        assert!(
            doc.layer_mut(0)
                .unwrap()
                .motion
                .set(Property::Position, None, moved)
        );
        let mut session = Session::new(doc);
        session.select_region(Region::rect(0, 0, 1, 1).unwrap());
        let ctx = egui::Context::default();
        // Cells of 8 points: (0, 0) of the drawing shows at (2, 1), from (16, 8).
        let image = Rect::from_min_size(pos2(0.0, 0.0), vec2(64.0, 48.0));
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            SelectionOutline::default().paint(ui.painter(), image, &session);
        });
        let rects: Vec<Rect> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(shape) => Some(shape.rect),
                _ => None,
            })
            .collect();
        output.drop_without_applying_deltas();
        assert_eq!(
            rects,
            [Rect::from_min_size(pos2(16.0, 8.0), vec2(8.0, 8.0))]
        );
    }

    #[test]
    fn the_bands_are_worked_out_again_for_a_new_shape_only() {
        let mut outline = SelectionOutline::default();
        let mut session = session();
        session.select_region(Region::from_cells([(1, 1), (1, 2), (2, 2)]).unwrap());
        assert_eq!(paint(&mut outline, &session), 6);
        assert_eq!(outline.revision(), Some(session.selection_revision()));
        let bands_of =
            |outline: &SelectionOutline| outline.drawn.as_ref().unwrap().lines.horizontal.as_ptr();
        let l_bands = bands_of(&outline);
        // Another shape is worked out again.
        session.select_region(Region::from_cells([(0, 0), (1, 0), (0, 1)]).unwrap());
        assert_eq!(paint(&mut outline, &session), 6);
        assert_eq!(outline.revision(), Some(session.selection_revision()));
        assert_ne!(bands_of(&outline), l_bands);
        // A paste of it floats with the same shape; moving it only moves the same bands.
        session.tool = Tool::Pencil;
        for (x, y) in [(0, 0), (1, 0), (0, 1)] {
            session.pointer_down(x, y);
            session.pointer_up(x, y);
        }
        session.tool = Tool::Select;
        session.copy();
        session.paste(3, 2);
        assert!(session.has_floating_selection());
        assert_eq!(paint(&mut outline, &session), 6);
        let (pasted, kept) = (outline.revision(), bands_of(&outline));
        session.move_selection(1, 1);
        assert_eq!(paint(&mut outline, &session), 6);
        assert_eq!(outline.revision(), pasted);
        assert_eq!(bands_of(&outline), kept);
    }

    #[test]
    fn another_session_at_the_same_count_is_not_taken_for_the_last() {
        let mut outline = SelectionOutline::default();
        let mut one = session();
        one.select_region(Region::from_cells([(1, 1), (1, 2), (2, 2)]).unwrap());
        paint(&mut outline, &one);
        let mut other = session();
        other.select_region(Region::from_cells([(0, 0), (1, 1)]).unwrap());
        assert_eq!(one.selection_revision(), other.selection_revision());
        assert_eq!(paint(&mut outline, &other), 8);
    }

    #[test]
    fn only_the_bands_in_sight_are_painted() {
        let ctx = egui::Context::default();
        let image = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0));
        let shape = Region::from_cells([(0, 0), (99, 0)]).unwrap();
        assert_eq!(bands(&shape).len(), 8);
        let lines = Lines::of(&shape);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let painter = ui.painter_at(Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 40.0)));
            paint_bands(&painter, image, (100, 75), (0, 0), &lines, true);
        });
        output.textures_delta.clear();
        // The first cell's four, not the far one's.
        assert_eq!(blue_rects(&output), 4);
    }

    /// Every other cell of a square of `side` cells: what the wand with "All" takes on a
    /// checkerboard, the shape with the most bands for its size.
    fn checkerboard(side: i32) -> Region {
        Region::from_cells(
            (0..side)
                .flat_map(|y| (0..side).map(move |x| (x, y)))
                .filter(|(x, y)| (x + y) % 2 == 0),
        )
        .unwrap()
    }

    /// Paints the bands of `lines` for a shape at the origin of a canvas of `side` cells drawn
    /// in `image`, seen through `sight`, and gives the frame's output.
    fn paint_in_sight(lines: &Lines, side: u32, image: Rect, sight: Rect) -> egui::FullOutput {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 800.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            paint_bands(
                &ui.painter_at(sight),
                image,
                (side, side),
                (0, 0),
                lines,
                true,
            );
        });
        output.textures_delta.clear();
        output
    }

    /// The blue strokes of a frame: the box drawn in place of the bands.
    fn blue_strokes(output: &egui::FullOutput) -> Vec<Rect> {
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.stroke == Stroke::new(1.0, theme::BLUE) => {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn too_many_bands_in_sight_outline_the_box_of_the_shape() {
        let side = asciitect_core::MAX_CANVAS;
        let lines = Lines::of(&checkerboard(side as i32));
        // The whole picture in sight, as at fit zoom: two million bands, the box instead.
        let image = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 800.0));
        let output = paint_in_sight(&lines, side, image, image);
        assert_eq!(blue_rects(&output), 0);
        let strokes = blue_strokes(&output);
        assert_eq!(strokes.len(), 1);
        let whole = view::cells_rect(image, side, side, 0, 0, side, side);
        assert!(strokes[0].distance_to_pos(whole.min) < 1.0, "{strokes:?}");
        assert!(strokes[0].distance_to_pos(whole.max) < 1.0, "{strokes:?}");
        // Zoomed in on a corner, the few cells in sight are outlined each.
        let image = Rect::from_min_size(pos2(0.0, 0.0), vec2(8192.0, 8192.0));
        let corner = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 40.0));
        let output = paint_in_sight(&lines, side, image, corner);
        assert!(blue_strokes(&output).is_empty());
        let painted = blue_rects(&output);
        assert!((20..MOST_BANDS).contains(&painted), "{painted}");
    }

    #[test]
    fn an_l_is_still_outlined_as_a_staircase() {
        let shape = Region::from_cells([(0, 0), (0, 1), (1, 1)]).unwrap();
        let image = Rect::from_min_size(pos2(0.0, 0.0), vec2(80.0, 80.0));
        let output = paint_in_sight(&Lines::of(&shape), 10, image, image);
        assert!(blue_strokes(&output).is_empty());
        assert_eq!(blue_rects(&output), 6);
    }

    #[test]
    #[cfg_attr(debug_assertions, ignore)]
    fn a_frame_stays_short_whatever_the_bands() {
        // The largest picture at fit zoom, then a shape with nearly as many bands as are
        // painted, in sight.
        let image = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 800.0));
        for side in [asciitect_core::MAX_CANVAS, 70] {
            let started = std::time::Instant::now();
            let lines = Lines::of(&checkerboard(side as i32));
            let worked_out = started.elapsed();
            let count = lines.horizontal.len() + lines.vertical.len();
            let ctx = egui::Context::default();
            let input = || egui::RawInput {
                screen_rect: Some(image),
                ..Default::default()
            };
            let mut frame = std::time::Duration::MAX;
            for _ in 0..5 {
                let started = std::time::Instant::now();
                let output = ctx.run_ui(input(), |ui| {
                    paint_bands(ui.painter(), image, (side, side), (0, 0), &lines, true);
                });
                let meshes = ctx.tessellate(output.shapes, output.pixels_per_point);
                frame = frame.min(started.elapsed());
                std::hint::black_box(meshes);
            }
            eprintln!(
                "{side} x {side}: {count} bands, worked out in {worked_out:?}, a frame painted and tessellated in {frame:?}"
            );
            assert!(frame.as_micros() < 5_000, "{side}: {frame:?}");
        }
    }
}
