//! ROLE: The picture a drawing holds under its cells to trace over: its pixels, and where, how
//! large, how opaque and whether shown. No cell, export or render reads any of it.
//! INVARIANTS: A picture has at least one pixel and four bytes for each; a placement made here
//! (`fitted`, `moved`, `scaled`) is always valid, whatever it is asked; no float.

use std::fmt;
use std::sync::Arc;

use crate::DocError;

/// The widest a reference is shown, in pixels of the rendered drawing: a drawing is at most
/// `MAX_CANVAS` cells of `MAX_CELL_SIZE` pixels across, which is exactly this.
pub const MAX_REFERENCE_WIDTH: u32 = 65_536;

/// The farthest a reference's top left corner lies from the drawing's, in pixels, on each axis.
/// WHY: with the width limit it keeps every sum of a position and a size far from overflowing.
pub const MAX_REFERENCE_OFFSET: i32 = 1 << 20;

/// Straight-alpha sRGB pixels, row-major, and the PNG they were read from or written to.
/// The core never reads the PNG; it only carries it, so the file can store it as it is.
/// Cloning shares both buffers.
#[derive(Clone, PartialEq, Eq)]
pub struct Picture {
    width: u32,
    height: u32,
    rgba: Arc<[u8]>,
    png: Arc<[u8]>,
}

impl Picture {
    /// `rgba.len() == width * height * 4`, both sides at least 1; `png` is opaque here.
    pub fn new(width: u32, height: u32, rgba: Arc<[u8]>, png: Arc<[u8]>) -> Result<Self, DocError> {
        // WHY: u128 holds the area of any two `u32` sides times four, so a huge claim cannot wrap
        // around into a length that happens to match.
        let bytes = u128::from(width) * u128::from(height) * 4;
        if width == 0 || height == 0 || bytes != rgba.len() as u128 {
            return Err(DocError::BadPicture);
        }
        Ok(Self {
            width,
            height,
            rgba,
            png,
        })
    }

    /// Width, in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height, in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Red, green, blue, alpha of each pixel, row by row, 8 bits each.
    pub fn rgba(&self) -> &Arc<[u8]> {
        &self.rgba
    }

    /// The picture as a PNG file.
    pub fn png(&self) -> &Arc<[u8]> {
        &self.png
    }

    /// Whether both hold the very same pixel buffer (texture caches).
    pub fn same_pixels(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.rgba, &other.rgba)
    }

    /// What an undo step holds to bring this picture back. Clones share their buffers, so a
    /// picture kept by several steps is counted by each.
    pub(crate) fn retained_bytes(&self) -> usize {
        self.rgba.len() + self.png.len()
    }
}

/// WHY: a derived `Debug` would print every byte, and a failed comparison of two documents
/// would then print megabytes.
impl fmt::Debug for Picture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Picture")
            .field("width", &self.width)
            .field("height", &self.height)
            .field("rgba_bytes", &self.rgba.len())
            .field("png_bytes", &self.png.len())
            .finish()
    }
}

/// Where a reference lies over the drawing and how it shows. Lengths are in pixels of the
/// rendered drawing (`CellGeometry::image_size`), so a change of cell shape does not move it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    /// Distance from the left of the drawing to the left of the reference; negative when it
    /// starts outside.
    pub x: i32,
    /// Distance from the top of the drawing to the top of the reference.
    pub y: i32,
    /// Width, from 1 to `MAX_REFERENCE_WIDTH`. The height follows from the picture.
    pub width: u32,
    /// How much of the reference shows through, from 0 (nothing) to 100 (as it is).
    pub opacity: u8,
    /// Whether the reference is shown at all.
    pub visible: bool,
}

impl Placement {
    /// Whether every field is within its limits.
    pub(crate) fn is_valid(&self) -> bool {
        let offsets = -MAX_REFERENCE_OFFSET..=MAX_REFERENCE_OFFSET;
        self.opacity <= 100
            && (1..=MAX_REFERENCE_WIDTH).contains(&self.width)
            && offsets.contains(&self.x)
            && offsets.contains(&self.y)
    }
}

/// A corner of the rectangle a reference covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

/// A picture laid under the drawing, with its placement.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub picture: Picture,
    pub placement: Placement,
}

impl Reference {
    /// Fitted into a drawing of `drawing_w` by `drawing_h` pixels, centered, at 50 %, visible.
    /// The picture keeps its proportions and is enlarged or reduced until it meets the drawing's
    /// sides on the axis where it is tighter; the other axis is centered. Rounding can leave it
    /// a pixel larger than the drawing, and a sliver cannot be narrower than one pixel.
    pub fn fitted(picture: Picture, drawing_w: u32, drawing_h: u32) -> Self {
        let (x, y, width, _) = fitted_rect(picture.width, picture.height, drawing_w, drawing_h);
        let placement = Placement {
            x,
            y,
            width,
            opacity: 50,
            visible: true,
        };
        Self { picture, placement }
    }

    /// The displayed height: the width times the picture's proportions, rounded to the nearest
    /// pixel, and at least 1. It saturates at `u32::MAX`, which no picture within the limits
    /// of the file reaches.
    pub fn height(&self) -> u32 {
        height_at(&self.picture, self.placement.width)
    }

    /// x, y, width, height in drawing pixels.
    pub fn rect(&self) -> (i32, i32, u32, u32) {
        let Placement { x, y, width, .. } = self.placement;
        (x, y, width, self.height())
    }

    /// The placement shifted by `dx` and `dy` pixels, kept within `MAX_REFERENCE_OFFSET`.
    pub fn moved(&self, dx: i32, dy: i32) -> Placement {
        Placement {
            x: offset(i64::from(self.placement.x) + i64::from(dx)),
            y: offset(i64::from(self.placement.y) + i64::from(dy)),
            ..self.placement
        }
    }

    /// The corner opposite `corner` stays put; the size follows `to` keeping proportions.
    /// `to` is where the pointer holds `corner`, in drawing pixels. Each axis asks for a width
    /// that would bring `corner` to `to`; the larger request wins, so the pointer never ends
    /// up inside the rectangle on both axes. The width is at least 1 and at most
    /// `MAX_REFERENCE_WIDTH`.
    pub fn scaled(&self, corner: Corner, to: (i32, i32)) -> Placement {
        let (x, y, width, height) = self.rect();
        let (right, bottom) = (
            i64::from(x) + i64::from(width),
            i64::from(y) + i64::from(height),
        );
        let left_side = matches!(corner, Corner::TopLeft | Corner::BottomLeft);
        let top_side = matches!(corner, Corner::TopLeft | Corner::TopRight);
        // The corner that does not move, and how far the pointer is from it, positive when it
        // lies on the side that makes the reference larger.
        let (anchor_x, wanted_x) = if left_side {
            (right, right - i64::from(to.0))
        } else {
            (i64::from(x), i64::from(to.0) - i64::from(x))
        };
        let (anchor_y, wanted_y) = if top_side {
            (bottom, bottom - i64::from(to.1))
        } else {
            (i64::from(y), i64::from(to.1) - i64::from(y))
        };
        // WHY: the vertical request is turned into a width with the rectangle as it is shown
        // (its rounded height), not with the picture's own proportions: the pointer holds the
        // corner that is drawn, so a corner dragged to where it already is asks for the width it
        // already has.
        let from_height = rounded_div(
            u128::from(wanted_y.max(0).unsigned_abs()) * u128::from(width),
            u128::from(height),
        );
        let wanted = u128::from(wanted_x.max(0).unsigned_abs()).max(from_height);
        let new_width = u32::try_from(wanted.clamp(1, u128::from(MAX_REFERENCE_WIDTH)))
            .unwrap_or(MAX_REFERENCE_WIDTH);
        // The new height, so that the corner that stays put stays on its pixel at the bottom.
        let new_height = height_at(&self.picture, new_width);
        Placement {
            x: offset(if left_side {
                anchor_x - i64::from(new_width)
            } else {
                anchor_x
            }),
            y: offset(if top_side {
                anchor_y - i64::from(new_height)
            } else {
                anchor_y
            }),
            width: new_width,
            ..self.placement
        }
    }
}

/// `numerator / denominator` rounded to the nearest integer, halves going up.
fn rounded_div(numerator: u128, denominator: u128) -> u128 {
    (numerator + denominator / 2) / denominator
}

/// Where a picture of `picture_w` by `picture_h` pixels lies once fitted into a drawing of
/// `drawing_w` by `drawing_h` pixels, as `Reference::fitted` places it: x, y, width and height in
/// drawing pixels. A side of 0 is taken as 1. What a conversion of an imported or pasted
/// picture covers: the size alone decides, so no `Picture` (and no PNG) is needed.
pub fn fitted_rect(
    picture_w: u32,
    picture_h: u32,
    drawing_w: u32,
    drawing_h: u32,
) -> (i32, i32, u32, u32) {
    let (drawing_w, drawing_h) = (drawing_w.max(1), drawing_h.max(1));
    let (picture_w, picture_h) = (picture_w.max(1), picture_h.max(1));
    let (wide_w, wide_h) = (u128::from(picture_w), u128::from(picture_h));
    // The picture is at least as wide for its height as the drawing exactly when
    // `picture_w / picture_h >= drawing_w / drawing_h`; then the widths decide.
    let width = if wide_w * u128::from(drawing_h) >= wide_h * u128::from(drawing_w) {
        u128::from(drawing_w)
    } else {
        rounded_div(u128::from(drawing_h) * wide_w, wide_h)
    };
    let width = u32::try_from(width.clamp(1, u128::from(MAX_REFERENCE_WIDTH)))
        .unwrap_or(MAX_REFERENCE_WIDTH);
    let height = height_of(picture_w, picture_h, width);
    // WHY: the difference is divided as a signed number, so a picture that is a pixel too
    // large sits a pixel off center rather than wrapping around.
    let center = |drawing: u32, size: u32| offset((i64::from(drawing) - i64::from(size)) / 2);
    (
        center(drawing_w, width),
        center(drawing_h, height),
        width,
        height,
    )
}

/// The height of `picture` shown `width` pixels wide: `max(1, (width * h + w / 2) / w)`.
fn height_at(picture: &Picture, width: u32) -> u32 {
    height_of(picture.width, picture.height, width)
}

/// The height of a picture of `picture_w` by `picture_h` pixels shown `width` pixels wide.
fn height_of(picture_w: u32, picture_h: u32, width: u32) -> u32 {
    let height = rounded_div(
        u128::from(width) * u128::from(picture_h),
        u128::from(picture_w.max(1)),
    );
    u32::try_from(height.max(1)).unwrap_or(u32::MAX)
}

/// `value` brought within `MAX_REFERENCE_OFFSET` of zero.
fn offset(value: i64) -> i32 {
    let limit = i64::from(MAX_REFERENCE_OFFSET);
    // WHY: the limit is far inside the range of `i32`, so the clamped value always fits.
    value.clamp(-limit, limit) as i32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Op, OpError};

    /// A picture of `width` by `height` pixels, all black and clear, with a PNG stand-in.
    fn picture(width: u32, height: u32) -> Picture {
        let rgba: Arc<[u8]> = vec![0; width as usize * height as usize * 4].into();
        Picture::new(width, height, rgba, vec![0x89, b'P', b'N', b'G'].into()).unwrap()
    }

    /// A reference to a `picture_w` by `picture_h` picture, `width` pixels wide at (`x`, `y`).
    fn placed(picture_w: u32, picture_h: u32, width: u32, x: i32, y: i32) -> Reference {
        Reference {
            picture: picture(picture_w, picture_h),
            placement: Placement {
                x,
                y,
                width,
                opacity: 50,
                visible: true,
            },
        }
    }

    #[test]
    fn the_fit_of_a_picture_is_centered_and_keeps_its_proportions() {
        let wide = Reference::fitted(picture(400, 200), 160, 160);
        assert_eq!(wide.rect(), (0, 40, 160, 80));
        assert_eq!(wide.placement.opacity, 50);
        assert!(wide.placement.visible);
        // Bound by the height: 160 * 100 / 300 = 53.3 rounds to 53; the height follows from the
        // width (53 * 300 / 100 = 159), and (160 - 53) / 2 = 53.
        let tall = Reference::fitted(picture(100, 300), 160, 160);
        assert_eq!(tall.rect(), (53, 0, 53, 159));
        assert_eq!(tall.placement.opacity, 50);
        assert!(tall.placement.visible);
    }

    #[test]
    fn the_fitted_rectangle_of_a_size_is_that_of_the_fitted_reference() {
        for (picture_w, picture_h, drawing_w, drawing_h) in [
            (4, 4, 160, 160),
            (16, 9, 320, 180),
            (1920, 1280, 640, 400),
            (3, 1000, 640, 400),
            (1, 1, 7, 3),
            (5000, 2, 128, 64),
        ] {
            assert_eq!(
                fitted_rect(picture_w, picture_h, drawing_w, drawing_h),
                Reference::fitted(picture(picture_w, picture_h), drawing_w, drawing_h).rect(),
                "{picture_w} × {picture_h} in {drawing_w} × {drawing_h}"
            );
        }
    }

    #[test]
    fn a_picture_is_fitted_up_as_well_as_down() {
        // Smaller than the drawing, it is enlarged to fill it; of the same proportions, it fills
        // it exactly; in a drawing that is not square, the tighter side decides.
        assert_eq!(
            Reference::fitted(picture(4, 4), 160, 160).rect(),
            (0, 0, 160, 160)
        );
        assert_eq!(
            Reference::fitted(picture(16, 9), 320, 180).rect(),
            (0, 0, 320, 180)
        );
        assert_eq!(
            Reference::fitted(picture(100, 100), 300, 100).rect(),
            (100, 0, 100, 100)
        );
        assert_eq!(
            Reference::fitted(picture(100, 100), 100, 300).rect(),
            (0, 100, 100, 100)
        );
    }

    #[test]
    fn the_fit_of_an_extreme_picture_or_drawing_stays_in_bounds() {
        // A sliver cannot be narrower than one pixel, and a huge drawing cannot be wider than
        // the limit: the placement is still one the document accepts.
        let sliver = Reference::fitted(picture(1, 5000), 160, 160);
        assert_eq!(sliver.placement.width, 1);
        assert!(sliver.placement.is_valid());
        let huge = Reference::fitted(picture(2, 1), u32::MAX, u32::MAX);
        assert_eq!(huge.placement.width, MAX_REFERENCE_WIDTH);
        assert!(huge.placement.is_valid());
        let empty = Reference::fitted(picture(2, 1), 0, 0);
        assert!(empty.placement.is_valid());
    }

    #[test]
    fn the_height_follows_the_width_by_rounding_to_the_nearest_pixel() {
        let at = |picture_w, picture_h, width| placed(picture_w, picture_h, width, 0, 0).height();
        assert_eq!(at(100, 300, 53), 159);
        assert_eq!(at(100, 300, 54), 162);
        assert_eq!(at(2, 1, 3), 2, "1.5 rounds up");
        assert_eq!(at(3, 1, 4), 1, "1.33 rounds down");
        assert_eq!(at(1000, 1, 10), 1, "a reference is never flat");
        assert_eq!(at(1, 1, MAX_REFERENCE_WIDTH), MAX_REFERENCE_WIDTH);
        let tall = placed(1, 4096, MAX_REFERENCE_WIDTH, 0, 0);
        assert_eq!(tall.height(), MAX_REFERENCE_WIDTH * 4096);
        assert_eq!(
            tall.rect(),
            (0, 0, MAX_REFERENCE_WIDTH, MAX_REFERENCE_WIDTH * 4096)
        );
    }

    #[test]
    fn scaling_from_a_corner_keeps_the_opposite_corner_and_the_proportions() {
        let reference = placed(200, 100, 200, 10, 20);
        assert_eq!(reference.rect(), (10, 20, 200, 100));
        // Dragging the bottom right corner: the top left corner stays at (10, 20).
        let dragged = reference.scaled(Corner::BottomRight, (110, 70));
        assert_eq!((dragged.x, dragged.y, dragged.width), (10, 20, 100));
        let after = Reference {
            placement: dragged,
            ..reference.clone()
        };
        assert_eq!(after.height(), 50);
        // Dragging the top left corner: the bottom right corner stays at (210, 120).
        let dragged = reference.scaled(Corner::TopLeft, (110, 70));
        let after = Reference {
            placement: dragged,
            ..reference.clone()
        };
        assert_eq!(dragged.width, 100);
        assert_eq!(after.rect(), (110, 70, 100, 50));
        let (x, y, w, h) = after.rect();
        assert_eq!((x + w as i32, y + h as i32), (210, 120));
    }

    #[test]
    fn scaling_from_the_other_two_corners_keeps_their_opposite_corners() {
        let reference = placed(200, 100, 200, 10, 20);
        let scaled = |corner, to| {
            Reference {
                placement: reference.scaled(corner, to),
                ..reference.clone()
            }
            .rect()
        };
        // Top right: the bottom left corner stays at (10, 120). The pointer asks for 100 pixels
        // across and 150 up, that is 300 across at this shape: the larger request wins.
        assert_eq!(scaled(Corner::TopRight, (110, -30)), (10, -30, 300, 150));
        // Bottom left: the top right corner stays at (210, 20).
        assert_eq!(scaled(Corner::BottomLeft, (60, 90)), (60, 20, 150, 75));
        // Each corner, dragged to where it already is, leaves the reference as it is.
        for (corner, at) in [
            (Corner::TopLeft, (10, 20)),
            (Corner::TopRight, (210, 20)),
            (Corner::BottomLeft, (10, 120)),
            (Corner::BottomRight, (210, 120)),
        ] {
            assert_eq!(scaled(corner, at), (10, 20, 200, 100), "{corner:?}");
        }
    }

    #[test]
    fn the_width_follows_the_larger_of_the_two_requests_and_is_at_least_one() {
        let reference = placed(200, 100, 200, 10, 20);
        // 40 across but 180 down: the vertical request, 360 across, wins.
        assert_eq!(
            reference.scaled(Corner::BottomRight, (50, 200)).width,
            360,
            "the height asks for more"
        );
        // 190 across but 10 down: the horizontal request wins.
        assert_eq!(
            reference.scaled(Corner::BottomRight, (200, 30)).width,
            190,
            "the width asks for more"
        );
        // Dragged past the opposite corner, or onto it, it shrinks to a pixel, not to nothing.
        for to in [(0, 0), (10, 20), (-500, 5), (5, -500)] {
            assert_eq!(reference.scaled(Corner::BottomRight, to).width, 1, "{to:?}");
        }
        // The size is the only thing a scale changes besides the position.
        let scaled = reference.scaled(Corner::BottomRight, (110, 70));
        assert_eq!(
            (scaled.opacity, scaled.visible),
            (reference.placement.opacity, reference.placement.visible)
        );
    }

    #[test]
    fn grabbing_a_corner_of_a_rounded_reference_and_not_moving_changes_nothing() {
        // The shown height is rounded: 4000 x 200 at 410 wide is 20.5, shown 21; 3000 x 2000 at
        // 301 is 200.67, shown 201. The pointer sits on the corner that is drawn, so the width
        // asked for is the width shown, whichever corner is held.
        let shapes = [
            (4000, 200, 410),
            (3000, 2000, 301),
            (100, 300, 53),
            (7, 3, 100),
        ];
        for (picture_w, picture_h, width) in shapes {
            let reference = placed(picture_w, picture_h, width, -15, 40);
            let (x, y, w, h) = reference.rect();
            let (right, bottom) = (x + w as i32, y + h as i32);
            for (corner, at) in [
                (Corner::TopLeft, (x, y)),
                (Corner::TopRight, (right, y)),
                (Corner::BottomLeft, (x, bottom)),
                (Corner::BottomRight, (right, bottom)),
            ] {
                let scaled = Reference {
                    placement: reference.scaled(corner, at),
                    ..reference.clone()
                };
                assert_eq!(
                    scaled.rect(),
                    reference.rect(),
                    "{picture_w}x{picture_h} at {width}, {corner:?}"
                );
            }
        }
    }

    #[test]
    fn moving_shifts_the_position_and_nothing_else() {
        let reference = placed(200, 100, 200, 10, 20);
        let moved = reference.moved(-30, 5);
        assert_eq!(
            moved,
            Placement {
                x: -20,
                y: 25,
                ..reference.placement
            }
        );
        assert_eq!(reference.moved(0, 0), reference.placement);
    }

    #[test]
    fn a_reference_stays_within_its_bounds() {
        let reference = placed(200, 100, 200, 10, 20);
        let moved = reference.moved(i32::MAX, i32::MIN);
        assert_eq!(
            (moved.x, moved.y),
            (MAX_REFERENCE_OFFSET, -MAX_REFERENCE_OFFSET)
        );
        assert!(moved.is_valid());
        // From the limit, further is still the limit, whichever way it is pushed.
        let at_limit = Reference {
            placement: moved,
            ..reference.clone()
        };
        let again = at_limit.moved(i32::MAX, i32::MIN);
        assert_eq!(
            (again.x, again.y),
            (MAX_REFERENCE_OFFSET, -MAX_REFERENCE_OFFSET)
        );
        let back = at_limit.moved(i32::MIN, i32::MAX);
        assert!(back.is_valid());
        // Scaled toward the far ends of the plane, from each corner, from a reference that
        // already sits at an extreme: the width stays within its limit, nothing overflows.
        let extremes = [
            i32::MIN,
            -MAX_REFERENCE_OFFSET,
            0,
            MAX_REFERENCE_OFFSET,
            i32::MAX,
        ];
        for start in [reference.clone(), at_limit.clone()] {
            for corner in [
                Corner::TopLeft,
                Corner::TopRight,
                Corner::BottomLeft,
                Corner::BottomRight,
            ] {
                for x in extremes {
                    for y in extremes {
                        let scaled = start.scaled(corner, (x, y));
                        assert!(scaled.width <= MAX_REFERENCE_WIDTH, "{corner:?} ({x}, {y})");
                        assert!(scaled.is_valid(), "{corner:?} ({x}, {y}): {scaled:?}");
                    }
                }
            }
        }
        let huge = reference.scaled(Corner::BottomRight, (i32::MAX, i32::MAX));
        assert_eq!(huge.width, MAX_REFERENCE_WIDTH);
    }

    #[test]
    fn a_very_flat_or_very_tall_picture_scales_without_overflow() {
        // 1 x 4096 and 4096 x 1: the request from the other axis is multiplied by the ratio.
        for (picture_w, picture_h) in [(1, 4096), (4096, 1)] {
            let reference = placed(picture_w, picture_h, 100, 0, 0);
            for corner in [Corner::TopLeft, Corner::BottomRight] {
                for to in [(i32::MAX, i32::MAX), (i32::MIN, i32::MIN), (7, -7)] {
                    assert!(reference.scaled(corner, to).is_valid(), "{corner:?} {to:?}");
                }
            }
        }
    }

    #[test]
    fn a_placement_is_valid_only_within_its_limits() {
        let good = Placement {
            x: 0,
            y: 0,
            width: 1,
            opacity: 0,
            visible: false,
        };
        assert!(good.is_valid());
        let edge = Placement {
            x: MAX_REFERENCE_OFFSET,
            y: -MAX_REFERENCE_OFFSET,
            width: MAX_REFERENCE_WIDTH,
            opacity: 100,
            ..good
        };
        assert!(edge.is_valid());
        let refused = [
            Placement {
                opacity: 101,
                ..good
            },
            Placement { width: 0, ..good },
            Placement {
                width: MAX_REFERENCE_WIDTH + 1,
                ..good
            },
            Placement {
                x: MAX_REFERENCE_OFFSET + 1,
                ..good
            },
            Placement {
                x: -MAX_REFERENCE_OFFSET - 1,
                ..good
            },
            Placement {
                y: MAX_REFERENCE_OFFSET + 1,
                ..good
            },
            Placement {
                y: i32::MIN,
                ..good
            },
        ];
        for placement in refused {
            assert!(!placement.is_valid(), "{placement:?}");
        }
    }

    #[test]
    fn a_picture_refuses_pixels_that_do_not_match_its_size() {
        let png: Arc<[u8]> = vec![1, 2, 3].into();
        let with = |width, height, bytes: usize| {
            Picture::new(width, height, vec![0; bytes].into(), png.clone())
        };
        assert_eq!(with(2, 2, 15).unwrap_err(), DocError::BadPicture);
        assert_eq!(with(2, 2, 17).unwrap_err(), DocError::BadPicture);
        assert_eq!(with(2, 2, 0).unwrap_err(), DocError::BadPicture);
        assert_eq!(with(0, 2, 0).unwrap_err(), DocError::BadPicture);
        assert_eq!(with(2, 0, 16).unwrap_err(), DocError::BadPicture);
        // Sides whose area overflows every integer type are refused, not wrapped.
        assert_eq!(
            with(u32::MAX, u32::MAX, 16).unwrap_err(),
            DocError::BadPicture
        );
        let ok = with(2, 2, 16).unwrap();
        assert_eq!((ok.width(), ok.height()), (2, 2));
        assert_eq!(ok.rgba().len(), 16);
        assert_eq!(&ok.png()[..], &[1, 2, 3]);
    }

    #[test]
    fn two_pictures_share_pixels_only_when_they_share_the_buffer() {
        let one = picture(4, 4);
        let shared = one.clone();
        let rebuilt = picture(4, 4);
        assert!(one.same_pixels(&shared));
        assert!(!one.same_pixels(&rebuilt));
        assert_eq!(one, rebuilt, "equal in content all the same");
        assert_ne!(one, picture(4, 3));
    }

    #[test]
    fn a_picture_prints_its_size_and_not_its_pixels() {
        let text = format!("{:?}", picture(512, 512));
        assert!(text.len() < 200, "{} characters", text.len());
        assert!(text.contains("512"), "{text}");
    }

    #[test]
    fn placing_the_reference_holds_no_picture_in_the_history() {
        let reference = placed(40, 20, 40, 0, 0);
        let pictures = reference.picture.rgba().len() + reference.picture.png().len();
        assert_eq!(pictures, 40 * 20 * 4 + 4);
        let place = Op::PlaceReference {
            placement: reference.placement,
        };
        assert_eq!(place.retained_bytes(), 0);
        let set = Op::SetReference {
            reference: Some(reference),
        };
        assert_eq!(set.retained_bytes(), pictures);
        let remove = Op::SetReference { reference: None };
        assert_eq!(remove.retained_bytes(), 0);
    }

    #[test]
    fn the_errors_of_a_reference_explain_themselves() {
        assert_eq!(
            DocError::BadPicture.to_string(),
            "a picture is at least 1 by 1 pixel and holds 4 bytes per pixel"
        );
        assert_eq!(
            DocError::BadPlacement.to_string(),
            "a reference needs an opacity of 0 to 100, a width of 1 to 65536 pixels \
             and a position within 1048576 pixels of the corner"
        );
        assert_eq!(
            OpError::NoReference.to_string(),
            "the drawing has no reference"
        );
    }
}
