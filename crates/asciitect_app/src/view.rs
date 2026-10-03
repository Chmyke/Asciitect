//! Where the canvas sits on screen. Pure geometry: no drawing, no input.

use eframe::egui::{Pos2, Rect, Vec2};

/// Largest zoom, in screen pixels per image pixel.
pub const MAX_ZOOM: u32 = 32;

/// How much of the image panning must leave in sight, in points.
const KEEP_VISIBLE: f32 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Screen pixels per image pixel, 1 to `MAX_ZOOM`.
    pub zoom: u32,
    /// Offset of the image center from the center of the canvas area, in points.
    pub pan: Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1,
            pan: Vec2::ZERO,
        }
    }
}

impl View {
    /// Where the image is drawn. `image_px` is its size in image pixels.
    pub fn image_rect(&self, area: Rect, image_px: Vec2, pixels_per_point: f32) -> Rect {
        let size = image_px * (self.zoom as f32 / pixels_per_point);
        let min = area.center() + self.pan - size * 0.5;
        // Snapped to a screen pixel so the nearest-neighbor image stays crisp.
        let snap = |value: f32| (value * pixels_per_point).round() / pixels_per_point;
        Rect::from_min_size(Pos2::new(snap(min.x), snap(min.y)), size)
    }

    /// Changes the zoom and keeps the image point under `anchor` where it is.
    pub fn zoom_to(&mut self, zoom: u32, anchor: Pos2, area: Rect) {
        let zoom = zoom.clamp(1, MAX_ZOOM);
        let ratio = zoom as f32 / self.zoom as f32;
        let from_center = anchor - area.center();
        self.pan = from_center - (from_center - self.pan) * ratio;
        self.zoom = zoom;
    }

    /// Changes the zoom around the center of the canvas area.
    pub fn zoom_centered(&mut self, zoom: u32) {
        let zoom = zoom.clamp(1, MAX_ZOOM);
        self.pan *= zoom as f32 / self.zoom as f32;
        self.zoom = zoom;
    }

    /// Keeps part of the image in sight.
    pub fn clamp_pan(&mut self, area: Vec2, image_px: Vec2, pixels_per_point: f32) {
        let size = image_px * (self.zoom as f32 / pixels_per_point);
        let bound = ((size + area) * 0.5 - Vec2::splat(KEEP_VISIBLE)).max(Vec2::ZERO);
        self.pan = self.pan.clamp(-bound, bound);
    }
}

/// The largest zoom that shows the whole image, at least 1.
pub fn fit(area: Vec2, image_px: Vec2, pixels_per_point: f32) -> u32 {
    let zoom = (area.x * pixels_per_point / image_px.x).min(area.y * pixels_per_point / image_px.y);
    (zoom.floor() as u32).clamp(1, MAX_ZOOM)
}

/// The cell under a screen position. Outside the image it is negative or past the last cell.
pub fn cell_at(image: Rect, cols: u32, rows: u32, pos: Pos2) -> (i32, i32) {
    let x = (pos.x - image.min.x) / (image.width() / cols as f32);
    let y = (pos.y - image.min.y) / (image.height() / rows as f32);
    (x.floor() as i32, y.floor() as i32)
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
    fn the_image_is_centered_and_scaled_by_the_zoom() {
        let view = View {
            zoom: 2,
            pan: Vec2::ZERO,
        };
        let rect = view.image_rect(area(), IMAGE, 1.0);
        assert_eq!(
            rect,
            Rect::from_min_size(pos2(236.0, 168.0), vec2(128.0, 64.0))
        );
        let moved = View {
            zoom: 2,
            pan: vec2(10.0, -4.0),
        };
        assert_eq!(moved.image_rect(area(), IMAGE, 1.0).min, pos2(246.0, 164.0));
    }

    #[test]
    fn a_dense_screen_keeps_one_image_pixel_on_whole_screen_pixels() {
        let view = View {
            zoom: 3,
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
        (pos - view.image_rect(area(), IMAGE, 1.0).min) / view.zoom as f32
    }

    #[test]
    fn zooming_keeps_the_point_under_the_anchor() {
        let mut view = View {
            zoom: 2,
            pan: vec2(10.0, -6.0),
        };
        let anchor = pos2(180.0, 120.0);
        let before = image_point(&view, anchor);
        view.zoom_to(8, anchor, area());
        assert_eq!(view.zoom, 8);
        let after = image_point(&view, anchor);
        assert!(
            (after - before).length() < 0.51,
            "{before:?} became {after:?}"
        );
    }

    #[test]
    fn the_zoom_stays_within_its_limits() {
        let mut view = View::default();
        view.zoom_to(0, pos2(300.0, 200.0), area());
        assert_eq!(view.zoom, 1);
        view.zoom_to(99, pos2(300.0, 200.0), area());
        assert_eq!(view.zoom, MAX_ZOOM);
    }

    #[test]
    fn zooming_from_the_buttons_keeps_the_center() {
        let mut view = View {
            zoom: 2,
            pan: vec2(10.0, -6.0),
        };
        view.zoom_centered(4);
        assert_eq!(
            view,
            View {
                zoom: 4,
                pan: vec2(20.0, -12.0)
            }
        );
        view.zoom_centered(0);
        assert_eq!(
            view,
            View {
                zoom: 1,
                pan: vec2(5.0, -3.0)
            }
        );
    }

    #[test]
    fn fit_is_the_largest_zoom_that_shows_everything() {
        assert_eq!(fit(vec2(400.0, 300.0), IMAGE, 1.0), 6);
        assert_eq!(fit(vec2(400.0, 300.0), IMAGE, 2.0), 12);
        assert_eq!(fit(vec2(400.0, 300.0), vec2(4000.0, 100.0), 1.0), 1);
        assert_eq!(fit(vec2(400.0, 300.0), vec2(8.0, 8.0), 1.0), MAX_ZOOM);
        assert_eq!(fit(vec2(0.0, 0.0), IMAGE, 1.0), 1);
    }

    #[test]
    fn panning_cannot_lose_the_image() {
        let mut view = View {
            zoom: 1,
            pan: vec2(1000.0, -1000.0),
        };
        view.clamp_pan(vec2(400.0, 300.0), IMAGE, 1.0);
        assert_eq!(view.pan, vec2(200.0, -134.0));
    }
}
