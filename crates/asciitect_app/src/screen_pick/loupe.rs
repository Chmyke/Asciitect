//! The loupe of the screen eyedropper, as Shotoshot has it: the exact pixels around the pointer,
//! ten times larger, the one picked outlined, then the swatch and the code of its color and the
//! lines that say how to pick. Pure, so tests check it without a screen: this module places the
//! loupe and paints its pixels; the platform writes its texts where `Layout` says.

use asciitect_core::Rgb;

/// Pixels per side of the magnified square; odd, so one is in the middle.
pub const CELLS: i32 = 11;
/// Side of one magnified pixel, in pixels at scale 1.
const ZOOM: i32 = 10;
/// Inner margin of the loupe, at scale 1.
const MARGIN: i32 = 8;
/// Side of the swatch of the picked color, at scale 1.
const SWATCH: i32 = 16;
/// Gap between the parts of the loupe, at scale 1.
const GAP: i32 = 8;
/// How far from the pointer the loupe stands, at scale 1.
const OFFSET: i32 = 24;

/// The background of the loupe.
pub const BACKGROUND: Rgb = Rgb::new(25, 25, 25);
/// The color code.
pub const CODE_INK: Rgb = Rgb::new(250, 250, 250);
/// The lines that say how to pick.
pub const HINT_INK: Rgb = Rgb::new(190, 190, 190);

/// A rectangle of whole pixels, its right and bottom edges excluded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Area {
    pub fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

/// A picture of the screen: `0x00RRGGBB` per pixel, rows from the top, as a Windows bitmap of
/// 32 bits holds it.
pub struct Shot {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<u32>,
}

impl Shot {
    /// The color at (`x`, `y`); `None` off the picture.
    pub fn rgb(&self, x: i32, y: i32) -> Option<Rgb> {
        if x < 0 || y < 0 || x >= self.width || y >= self.height {
            return None;
        }
        let pixel = self.pixels[(y * self.width + x) as usize];
        Some(Rgb::new(
            (pixel >> 16) as u8,
            (pixel >> 8) as u8,
            pixel as u8,
        ))
    }
}

/// The size of the texts, measured by the platform in the fonts it writes them with.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Texts {
    /// Width and height of the color code.
    pub code: (i32, i32),
    /// Width and height of each line that says how to pick.
    pub hints: Vec<(i32, i32)>,
}

/// Where the parts of the loupe are, in pixels of the picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout {
    pub bounds: Area,
    /// The magnified square.
    pub grid: Area,
    /// Side of one magnified pixel.
    pub zoom: i32,
    pub swatch: Area,
    /// Top-left corner of the color code.
    pub code: (i32, i32),
    /// Top-left corner of each line that says how to pick.
    pub hints: Vec<(i32, i32)>,
}

/// `value` pixels at scale 1, at `scale`, never under one pixel.
fn at(value: i32, scale: f32) -> i32 {
    ((value as f32 * scale).round() as i32).max(1)
}

/// The loupe beside `pointer`, on the other side near an edge, and always inside `screen`; wide
/// enough for its texts, which it never cuts.
pub fn layout(pointer: (i32, i32), screen: (i32, i32), scale: f32, texts: &Texts) -> Layout {
    let s = |value| at(value, scale);
    let zoom = s(ZOOM);
    let (margin, gap, swatch) = (s(MARGIN), s(GAP), s(SWATCH));
    let grid_side = zoom * CELLS;
    let code_row = swatch.max(texts.code.1);
    let width = [
        grid_side + 2 * margin,
        margin + swatch + gap + texts.code.0 + margin,
    ]
    .into_iter()
    .chain(texts.hints.iter().map(|(w, _)| w + 2 * margin))
    .max()
    .unwrap_or(0);
    let hints_height: i32 = texts.hints.iter().map(|(_, h)| h).sum();
    let height = margin + grid_side + gap + code_row + gap + hints_height + margin;
    let place = |p: i32, size: i32, screen: i32| {
        let preferred = if p + s(OFFSET) + size <= screen {
            p + s(OFFSET)
        } else {
            p - s(OFFSET) - size
        };
        preferred.clamp(0, (screen - size).max(0))
    };
    let (x, y) = (
        place(pointer.0, width, screen.0),
        place(pointer.1, height, screen.1),
    );
    let grid = Area {
        x: x + (width - grid_side) / 2,
        y: y + margin,
        w: grid_side,
        h: grid_side,
    };
    let row = grid.y + grid_side + gap;
    let swatch_area = Area {
        x: x + margin,
        y: row + (code_row - swatch) / 2,
        w: swatch,
        h: swatch,
    };
    let code = (
        swatch_area.x + swatch + gap,
        row + (code_row - texts.code.1) / 2,
    );
    let mut line = row + code_row + gap;
    let hints = texts
        .hints
        .iter()
        .map(|(_, h)| {
            let top = (x + margin, line);
            line += h;
            top
        })
        .collect();
    Layout {
        bounds: Area {
            x,
            y,
            w: width,
            h: height,
        },
        grid,
        zoom,
        swatch: swatch_area,
        code,
        hints,
    }
}

/// The pixel the loupe picks at `pointer`: the nearest one of the picture.
pub fn picked(shot: &Shot, pointer: (i32, i32)) -> Rgb {
    let x = pointer.0.clamp(0, shot.width - 1);
    let y = pointer.1.clamp(0, shot.height - 1);
    shot.rgb(x, y).unwrap_or(BACKGROUND)
}

/// The pixels of the loupe without its texts, `bounds` wide, rows from the top, in the format of
/// `Shot`.
pub fn paint(shot: &Shot, pointer: (i32, i32), layout: &Layout) -> Vec<u32> {
    let pack = |rgb: Rgb| (u32::from(rgb.r) << 16) | (u32::from(rgb.g) << 8) | u32::from(rgb.b);
    // A line a quarter of the way to black: the grid between the magnified pixels.
    let shade = |rgb: Rgb| {
        let dim = |c: u8| (u32::from(c) * 3 / 4) as u8;
        Rgb::new(dim(rgb.r), dim(rgb.g), dim(rgb.b))
    };
    let Layout {
        bounds,
        grid,
        zoom,
        swatch,
        ..
    } = *layout;
    let center = (
        pointer.0.clamp(0, shot.width - 1),
        pointer.1.clamp(0, shot.height - 1),
    );
    let middle = Area {
        x: grid.x + CELLS / 2 * zoom,
        y: grid.y + CELLS / 2 * zoom,
        w: zoom,
        h: zoom,
    };
    let ring = (zoom / 10).max(1);
    let mut pixels = vec![pack(BACKGROUND); (bounds.w * bounds.h) as usize];
    for row in 0..bounds.h {
        for column in 0..bounds.w {
            let (x, y) = (bounds.x + column, bounds.y + row);
            let rgb = if grid.contains(x, y) {
                let (cx, cy) = ((x - grid.x) / zoom, (y - grid.y) / zoom);
                let (ix, iy) = ((x - grid.x) % zoom, (y - grid.y) % zoom);
                let source = shot.rgb(center.0 + cx - CELLS / 2, center.1 + cy - CELLS / 2);
                let rgb = source.unwrap_or(BACKGROUND);
                if (cx, cy) == (CELLS / 2, CELLS / 2) {
                    // The pixel picked: a white ring inside its square.
                    let edge = ix < ring || iy < ring || ix >= zoom - ring || iy >= zoom - ring;
                    if edge { CODE_INK } else { rgb }
                } else if middle.contains(x + ring, y)
                    || middle.contains(x - ring, y)
                    || middle.contains(x, y + ring)
                    || middle.contains(x, y - ring)
                {
                    // A dark ring around it, so the white one shows on a light picture too.
                    BACKGROUND
                } else if ix == zoom - 1 || iy == zoom - 1 {
                    shade(rgb)
                } else {
                    rgb
                }
            } else if swatch.contains(x, y) {
                picked(shot, pointer)
            } else {
                BACKGROUND
            };
            pixels[(row * bounds.w + column) as usize] = pack(rgb);
        }
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture whose every pixel tells where it is.
    fn shot(width: i32, height: i32) -> Shot {
        let pixels = (0..height)
            .flat_map(|y| {
                (0..width).map(move |x| {
                    ((x as u32 % 256) << 16) | ((y as u32 % 256) << 8) | ((x + y) as u32 % 256)
                })
            })
            .collect();
        Shot {
            width,
            height,
            pixels,
        }
    }

    fn texts() -> Texts {
        Texts {
            code: (60, 16),
            hints: vec![(110, 13), (60, 13)],
        }
    }

    #[test]
    fn the_loupe_shows_the_exact_pixels_around_the_pointer() {
        let shot = shot(400, 300);
        let pointer = (120, 100);
        for scale in [1.0, 1.5, 2.0] {
            let layout = layout(pointer, (400, 300), scale, &texts());
            let pixels = paint(&shot, pointer, &layout);
            let pixel = |x: i32, y: i32| {
                let (x, y) = (x - layout.bounds.x, y - layout.bounds.y);
                pixels[(y * layout.bounds.w + x) as usize]
            };
            for (dx, dy) in [(-5, -5), (-1, 0), (1, 2), (5, 5), (4, -3)] {
                let (cx, cy) = (dx + CELLS / 2, dy + CELLS / 2);
                // The middle of a magnified pixel, away from the lines and the rings.
                let (x, y) = (
                    layout.grid.x + cx * layout.zoom + layout.zoom / 2,
                    layout.grid.y + cy * layout.zoom + layout.zoom / 2,
                );
                let source = shot.pixels[((pointer.1 + dy) * 400 + pointer.0 + dx) as usize];
                assert_eq!(pixel(x, y), source, "scale {scale}, pixel {dx} {dy}");
            }
            let middle = (
                layout.grid.x + CELLS / 2 * layout.zoom + layout.zoom / 2,
                layout.grid.y + CELLS / 2 * layout.zoom + layout.zoom / 2,
            );
            let center = shot.pixels[(pointer.1 * 400 + pointer.0) as usize];
            assert_eq!(pixel(middle.0, middle.1), center, "scale {scale}");
            let swatch = (layout.swatch.x + 1, layout.swatch.y + 1);
            assert_eq!(
                pixel(swatch.0, swatch.1),
                center,
                "the swatch, scale {scale}"
            );
            assert_eq!(picked(&shot, pointer), shot.rgb(120, 100).unwrap());
        }
    }

    #[test]
    fn the_loupe_stays_on_the_screen_and_off_the_pointer() {
        let screen = (400, 300);
        for pointer in [(0, 0), (399, 0), (0, 299), (399, 299), (200, 150)] {
            let layout = layout(pointer, screen, 1.0, &texts());
            let b = layout.bounds;
            assert!(
                b.x >= 0 && b.y >= 0 && b.x + b.w <= 400 && b.y + b.h <= 300,
                "{b:?}"
            );
            assert!(!b.contains(pointer.0, pointer.1), "{pointer:?} under {b:?}");
        }
    }

    #[test]
    fn the_loupe_widens_for_a_long_line_and_never_cuts_it() {
        let short = layout((10, 10), (2000, 1000), 1.0, &texts());
        assert_eq!(short.bounds.w, CELLS * ZOOM + 2 * MARGIN);
        let long = Texts {
            code: (60, 16),
            hints: vec![(300, 13)],
        };
        let wide = layout((10, 10), (2000, 1000), 1.0, &long);
        assert_eq!(wide.bounds.w, 300 + 2 * MARGIN);
        let (x, _) = wide.hints[0];
        assert!(x + 300 <= wide.bounds.x + wide.bounds.w);
        // The lines follow each other below the code, inside the loupe.
        let two = layout((10, 10), (2000, 1000), 1.0, &texts());
        assert_eq!(two.hints[1].1, two.hints[0].1 + 13);
        assert!(two.hints[1].1 + 13 <= two.bounds.y + two.bounds.h);
    }

    #[test]
    fn off_the_picture_the_loupe_is_dark_and_the_pick_is_the_nearest_pixel() {
        let shot = shot(50, 40);
        let layout = layout((0, 0), (50, 40), 1.0, &texts());
        let pixels = paint(&shot, (0, 0), &layout);
        let top_left = (
            layout.grid.x - layout.bounds.x + 2,
            layout.grid.y - layout.bounds.y + 2,
        );
        assert_eq!(
            pixels[(top_left.1 * layout.bounds.w + top_left.0) as usize],
            0x191919
        );
        assert_eq!(picked(&shot, (-3, 99)), shot.rgb(0, 39).unwrap());
        assert_eq!(
            super::super::color_code(Rgb::new(0xab, 0x0c, 0xff)),
            "#AB0CFF"
        );
    }
}
