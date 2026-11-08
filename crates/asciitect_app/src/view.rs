//! Where the canvas sits on screen. Pure geometry: no drawing, no input.

use eframe::egui::{Pos2, Rect, Vec2};

/// Smallest zoom, in screen pixels per image pixel: a quarter of the real size.
pub const MIN_ZOOM: f32 = 0.25;

/// Largest zoom, in screen pixels per image pixel.
pub const MAX_ZOOM: f32 = 32.0;

/// How much of the image panning must leave in sight, in points.
const KEEP_VISIBLE: f32 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Screen pixels per image pixel: `MIN_ZOOM`, a half, then whole numbers up to `MAX_ZOOM`.
    pub zoom: f32,
    /// Offset of the image center from the center of the canvas area, in points.
    pub pan: Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::ZERO,
        }
    }
}

impl View {
    /// Where the image is drawn. `image_px` is its size in image pixels.
    pub fn image_rect(&self, area: Rect, image_px: Vec2, pixels_per_point: f32) -> Rect {
        let size = image_px * (self.zoom / pixels_per_point);
        let min = area.center() + self.pan - size * 0.5;
        // Snapped to a screen pixel so the nearest-neighbor image stays crisp.
        let snap = |value: f32| (value * pixels_per_point).round() / pixels_per_point;
        Rect::from_min_size(Pos2::new(snap(min.x), snap(min.y)), size)
    }

    /// Changes the zoom and keeps the image point under `anchor` where it is.
    pub fn zoom_to(&mut self, zoom: f32, anchor: Pos2, area: Rect) {
        let zoom = snap(zoom);
        let ratio = zoom / self.zoom;
        let from_center = anchor - area.center();
        self.pan = from_center - (from_center - self.pan) * ratio;
        self.zoom = zoom;
    }

    /// Changes the zoom around the center of the canvas area.
    pub fn zoom_centered(&mut self, zoom: f32) {
        let zoom = snap(zoom);
        self.pan *= zoom / self.zoom;
        self.zoom = zoom;
    }

    /// Keeps part of the image in sight.
    pub fn clamp_pan(&mut self, area: Vec2, image_px: Vec2, pixels_per_point: f32) {
        let size = image_px * (self.zoom / pixels_per_point);
        let bound = ((size + area) * 0.5 - Vec2::splat(KEEP_VISIBLE)).max(Vec2::ZERO);
        self.pan = self.pan.clamp(-bound, bound);
    }
}

/// Scrolls the view just enough for `cell`, a screen rectangle of the drawing as it lies now,
/// to be inside `area`; a cell larger than the area shows its top left corner.
pub fn reveal(view: &mut View, area: Rect, image_px: Vec2, pixels_per_point: f32, cell: Rect) {
    let shift = |low: f32, high: f32, area_low: f32, area_high: f32| {
        if low < area_low {
            area_low - low
        } else if high > area_high {
            -(high - area_high).min(low - area_low)
        } else {
            0.0
        }
    };
    view.pan += Vec2::new(
        shift(cell.min.x, cell.max.x, area.min.x, area.max.x),
        shift(cell.min.y, cell.max.y, area.min.y, area.max.y),
    );
    view.clamp_pan(area.size(), image_px, pixels_per_point);
}

/// The nearest step of the zoom scale: a quarter, a half, then whole numbers.
pub fn snap(zoom: f32) -> f32 {
    let zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
    if zoom >= 1.0 {
        zoom.round()
    } else if zoom >= 0.75 {
        1.0
    } else if zoom >= 0.375 {
        0.5
    } else {
        MIN_ZOOM
    }
}

/// The next step up: doubling below 1, then one more screen pixel per image pixel.
pub fn zoom_in(zoom: f32) -> f32 {
    let zoom = snap(zoom);
    if zoom < 1.0 {
        zoom * 2.0
    } else {
        (zoom + 1.0).min(MAX_ZOOM)
    }
}

/// The next step down: one screen pixel less per image pixel, then halving below 1.
pub fn zoom_out(zoom: f32) -> f32 {
    let zoom = snap(zoom);
    if zoom > 1.0 {
        zoom - 1.0
    } else {
        (zoom / 2.0).max(MIN_ZOOM)
    }
}

/// Every step of the zoom scale, from `MIN_ZOOM` to `MAX_ZOOM`.
pub fn zoom_steps() -> impl Iterator<Item = f32> {
    std::iter::successors(Some(MIN_ZOOM), |&zoom| {
        (zoom < MAX_ZOOM).then(|| zoom_in(zoom))
    })
}

/// The zoom as the bar shows it: `¼×`, `½×`, then `3×`.
pub fn zoom_label(zoom: f32) -> String {
    if zoom == MIN_ZOOM {
        "¼×".into()
    } else if zoom == 0.5 {
        "½×".into()
    } else {
        format!("{zoom}×")
    }
}

/// The least width a panel over the canvas must leave for the drawing to be fitted beside it;
/// with less, the drawing keeps the whole canvas area.
const MIN_UNCOVERED: f32 = 96.0;

/// The part of the canvas `area` left visible by a panel lying over its left side up to
/// `cover_right` and one lying over its right side from `cover_left`; when that part is
/// narrower than `MIN_UNCOVERED`, the whole area.
pub fn uncovered(area: Rect, cover_right: Option<f32>, cover_left: Option<f32>) -> Rect {
    let left = cover_right.map_or(area.min.x, |right| right.max(area.min.x));
    let right = cover_left.map_or(area.max.x, |left| left.min(area.max.x));
    if right - left >= MIN_UNCOVERED {
        Rect::from_min_max(Pos2::new(left, area.min.y), Pos2::new(right, area.max.y))
    } else {
        area
    }
}

/// The largest zoom step that shows the whole image: whole numbers down to 1, then a half,
/// then a quarter even when the image still overflows.
pub fn fit(area: Vec2, image_px: Vec2, pixels_per_point: f32) -> f32 {
    let raw = (area.x * pixels_per_point / image_px.x).min(area.y * pixels_per_point / image_px.y);
    if raw >= 1.0 {
        raw.floor().min(MAX_ZOOM)
    } else if raw >= 0.5 {
        0.5
    } else {
        MIN_ZOOM
    }
}

/// The cell under a screen position. Outside the image it is negative or past the last cell.
pub fn cell_at(image: Rect, cols: u32, rows: u32, pos: Pos2) -> (i32, i32) {
    let x = (pos.x - image.min.x) / (image.width() / cols as f32);
    let y = (pos.y - image.min.y) / (image.height() / rows as f32);
    (x.floor() as i32, y.floor() as i32)
}

/// The position under a screen position in cells with a fraction: `cell_at` is its floor.
pub fn cell_pos(image: Rect, cols: u32, rows: u32, pos: Pos2) -> (f32, f32) {
    (
        (pos.x - image.min.x) / (image.width() / cols as f32),
        (pos.y - image.min.y) / (image.height() / rows as f32),
    )
}

/// The screen rectangle of a block of cells.
pub fn cells_rect(image: Rect, cols: u32, rows: u32, x: i32, y: i32, w: u32, h: u32) -> Rect {
    let cell = Vec2::new(image.width() / cols as f32, image.height() / rows as f32);
    Rect::from_min_size(
        image.min + Vec2::new(x as f32 * cell.x, y as f32 * cell.y),
        Vec2::new(w as f32 * cell.x, h as f32 * cell.y),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{pos2, vec2};

    fn area() -> Rect {
        Rect::from_min_size(pos2(100.0, 50.0), vec2(400.0, 300.0))
    }

    const IMAGE: Vec2 = vec2(64.0, 32.0);

    #[test]
    fn the_zoom_steps_run_from_a_quarter_to_the_largest() {
        let steps: Vec<f32> = zoom_steps().collect();
        assert_eq!(steps[..4], [MIN_ZOOM, 0.5, 1.0, 2.0]);
        assert_eq!(steps.last(), Some(&MAX_ZOOM));
        assert_eq!(steps.len(), 2 + MAX_ZOOM as usize);
    }

    #[test]
    fn what_a_panel_over_the_canvas_leaves_visible_is_the_part_right_of_it() {
        let area = Rect::from_min_max(pos2(200.0, 50.0), pos2(1000.0, 700.0));
        assert_eq!(uncovered(area, None, None), area);
        assert_eq!(
            uncovered(area, Some(150.0), None),
            area,
            "a panel left of the canvas hides none of it"
        );
        assert_eq!(
            uncovered(area, Some(480.0), None),
            Rect::from_min_max(pos2(480.0, 50.0), pos2(1000.0, 700.0))
        );
        assert_eq!(
            uncovered(area, Some(990.0), None),
            area,
            "too little is left: the drawing keeps the whole area"
        );
    }

    #[test]
    fn what_two_panels_leave_visible_is_the_part_between_them() {
        let area = Rect::from_min_max(pos2(200.0, 50.0), pos2(1000.0, 700.0));
        assert_eq!(
            uncovered(area, None, Some(760.0)),
            Rect::from_min_max(pos2(200.0, 50.0), pos2(760.0, 700.0)),
            "a panel over the right side"
        );
        assert_eq!(
            uncovered(area, None, Some(1100.0)),
            area,
            "a panel right of the canvas hides none of it"
        );
        assert_eq!(
            uncovered(area, Some(480.0), Some(760.0)),
            Rect::from_min_max(pos2(480.0, 50.0), pos2(760.0, 700.0))
        );
        assert_eq!(
            uncovered(area, Some(480.0), Some(540.0)),
            area,
            "too little is left between them: the drawing keeps the whole area"
        );
    }

    #[test]
    fn the_image_is_centered_and_scaled_by_the_zoom() {
        let view = View {
            zoom: 2.0,
            pan: Vec2::ZERO,
        };
        let rect = view.image_rect(area(), IMAGE, 1.0);
        assert_eq!(
            rect,
            Rect::from_min_size(pos2(236.0, 168.0), vec2(128.0, 64.0))
        );
        let moved = View {
            zoom: 2.0,
            pan: vec2(10.0, -4.0),
        };
        assert_eq!(moved.image_rect(area(), IMAGE, 1.0).min, pos2(246.0, 164.0));
    }

    #[test]
    fn a_dense_screen_keeps_one_image_pixel_on_whole_screen_pixels() {
        let view = View {
            zoom: 3.0,
            pan: vec2(0.3, 0.3),
        };
        let rect = view.image_rect(area(), IMAGE, 2.0);
        assert_eq!(
            rect.size(),
            vec2(96.0, 48.0),
            "3 screen pixels are 1.5 points"
        );
        assert_eq!((rect.min.x * 2.0).fract(), 0.0, "snapped to a screen pixel");
        assert_eq!((rect.min.y * 2.0).fract(), 0.0);
    }

    #[test]
    fn positions_map_to_cells_even_outside_the_image() {
        let image = Rect::from_min_size(pos2(236.0, 168.0), vec2(128.0, 64.0));
        // 8 x 4 cells of 16 points.
        assert_eq!(cell_at(image, 8, 4, pos2(236.0, 168.0)), (0, 0));
        assert_eq!(cell_at(image, 8, 4, pos2(251.9, 183.9)), (0, 0));
        assert_eq!(cell_at(image, 8, 4, pos2(252.0, 184.0)), (1, 1));
        assert_eq!(cell_at(image, 8, 4, pos2(363.9, 231.9)), (7, 3));
        assert_eq!(cell_at(image, 8, 4, pos2(235.0, 167.0)), (-1, -1));
        assert_eq!(cell_at(image, 8, 4, pos2(364.0, 232.0)), (8, 4));
    }

    #[test]
    fn a_block_of_cells_has_a_screen_rectangle() {
        let image = Rect::from_min_size(pos2(236.0, 168.0), vec2(128.0, 64.0));
        let rect = cells_rect(image, 8, 4, 1, 2, 3, 1);
        assert_eq!(
            rect,
            Rect::from_min_size(pos2(252.0, 200.0), vec2(48.0, 16.0))
        );
        let outside = cells_rect(image, 8, 4, -1, 0, 1, 1);
        assert_eq!(outside.min, pos2(220.0, 168.0));
    }

    /// The image point, in image pixels, under a screen position.
    fn image_point(view: &View, pos: Pos2) -> Vec2 {
        (pos - view.image_rect(area(), IMAGE, 1.0).min) / view.zoom
    }

    #[test]
    fn zooming_keeps_the_point_under_the_anchor() {
        let mut view = View {
            zoom: 2.0,
            pan: vec2(10.0, -6.0),
        };
        let anchor = pos2(180.0, 120.0);
        let before = image_point(&view, anchor);
        view.zoom_to(8.0, anchor, area());
        assert_eq!(view.zoom, 8.0);
        let after = image_point(&view, anchor);
        assert!(
            (after - before).length() < 0.51,
            "{before:?} became {after:?}"
        );
    }

    #[test]
    fn the_zoom_stays_within_its_limits() {
        let mut view = View::default();
        view.zoom_to(0.0, pos2(300.0, 200.0), area());
        assert_eq!(view.zoom, MIN_ZOOM);
        view.zoom_to(99.0, pos2(300.0, 200.0), area());
        assert_eq!(view.zoom, MAX_ZOOM);
    }

    #[test]
    fn zooming_from_the_buttons_keeps_the_center() {
        let mut view = View {
            zoom: 2.0,
            pan: vec2(10.0, -6.0),
        };
        view.zoom_centered(4.0);
        assert_eq!(
            view,
            View {
                zoom: 4.0,
                pan: vec2(20.0, -12.0)
            }
        );
        view.zoom_centered(0.0);
        assert_eq!(
            view,
            View {
                zoom: MIN_ZOOM,
                pan: vec2(1.25, -0.75)
            }
        );
    }

    #[test]
    fn fit_is_the_largest_zoom_that_shows_everything() {
        assert_eq!(fit(vec2(400.0, 300.0), IMAGE, 1.0), 6.0);
        assert_eq!(fit(vec2(400.0, 300.0), IMAGE, 2.0), 12.0);
        assert_eq!(
            fit(vec2(400.0, 300.0), vec2(4000.0, 100.0), 1.0),
            MIN_ZOOM,
            "an image ten times wider than the area goes to the floor"
        );
        assert_eq!(fit(vec2(400.0, 300.0), vec2(8.0, 8.0), 1.0), MAX_ZOOM);
        assert_eq!(fit(vec2(0.0, 0.0), IMAGE, 1.0), MIN_ZOOM);
    }

    #[test]
    fn the_zoom_scale_halves_below_one_and_counts_by_one_above() {
        assert_eq!(zoom_in(MIN_ZOOM), 0.5);
        assert_eq!(zoom_in(0.5), 1.0);
        assert_eq!(zoom_in(1.0), 2.0);
        assert_eq!(zoom_in(MAX_ZOOM), MAX_ZOOM);
        assert_eq!(zoom_out(3.0), 2.0);
        assert_eq!(zoom_out(1.0), 0.5);
        assert_eq!(zoom_out(0.5), MIN_ZOOM);
        assert_eq!(zoom_out(MIN_ZOOM), MIN_ZOOM);
        let mut zoom = 5.0;
        for _ in 0..100 {
            zoom = zoom_out(zoom);
        }
        assert_eq!(zoom, MIN_ZOOM, "many steps at once stop at the floor");
    }

    #[test]
    fn an_off_scale_zoom_snaps_to_the_nearest_step() {
        assert_eq!(snap(2.4), 2.0);
        assert_eq!(snap(2.6), 3.0);
        assert_eq!(snap(0.7), 0.5);
        assert_eq!(snap(0.74), 0.5);
        assert_eq!(snap(0.8), 1.0);
        assert_eq!(snap(0.3), MIN_ZOOM);
        assert_eq!(snap(0.0), MIN_ZOOM);
        assert_eq!(snap(99.0), MAX_ZOOM);
    }

    #[test]
    fn fit_goes_below_one_for_a_large_image() {
        let area = Vec2::new(700.0, 500.0);
        assert_eq!(fit(area, Vec2::new(100.0, 50.0), 1.0), 7.0);
        assert_eq!(fit(area, Vec2::new(1200.0, 80.0), 1.0), 0.5);
        assert_eq!(fit(area, Vec2::new(2400.0, 80.0), 1.0), MIN_ZOOM);
        assert_eq!(
            fit(area, Vec2::new(9000.0, 80.0), 1.0),
            MIN_ZOOM,
            "the floor even when the image still overflows"
        );
    }

    #[test]
    fn the_label_names_the_fractions() {
        assert_eq!(zoom_label(MIN_ZOOM), "¼×");
        assert_eq!(zoom_label(0.5), "½×");
        assert_eq!(zoom_label(1.0), "1×");
        assert_eq!(zoom_label(12.0), "12×");
    }

    #[test]
    fn revealing_a_cell_scrolls_just_enough() {
        let mut view = View {
            zoom: 8.0,
            pan: Vec2::ZERO,
        };
        let cell = |x: f32, y: f32| Rect::from_min_size(pos2(x, y), vec2(8.0, 16.0));
        // Inside: nothing moves.
        view.reveal_for_test(cell(150.0, 100.0));
        assert_eq!(view.pan, Vec2::ZERO);
        // Past the right and bottom edges (area is 100..500 x 50..350).
        view.reveal_for_test(cell(496.0, 340.0));
        assert_eq!(view.pan, vec2(-4.0, -6.0));
        // Past the left and top edges.
        let mut view = View {
            zoom: 8.0,
            pan: Vec2::ZERO,
        };
        view.reveal_for_test(cell(90.0, 40.0));
        assert_eq!(view.pan, vec2(10.0, 10.0));
    }

    impl View {
        fn reveal_for_test(&mut self, cell: Rect) {
            reveal(self, area(), vec2(64.0, 32.0), 1.0, cell);
        }
    }

    #[test]
    fn panning_cannot_lose_the_image() {
        let mut view = View {
            zoom: 1.0,
            pan: vec2(1000.0, -1000.0),
        };
        view.clamp_pan(vec2(400.0, 300.0), IMAGE, 1.0);
        assert_eq!(view.pan, vec2(200.0, -134.0));
    }
}
