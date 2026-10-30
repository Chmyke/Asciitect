//! ROLE: The Gradient tool in the session: its settings, the zone a gesture fixes at the press,
//! the cells its preview shows and the step its release writes.
//! INVARIANTS: The ramp is measured on the drawing's own font, never on one being tried. The
//! zone is found once, at the press; the preview works out only the cells of the rectangle it
//! is given, and the release the cells of the canvas, by the same function, so the preview is
//! what the release writes. A copy of the mirror writes the value of the cell it reflects.

use crate::density::{DEFAULT_RAMP, MAX_RAMP_CHARS, Ramp};
use crate::gradient::{dithered_rank, gradient_t};
use crate::shape::{flood_region, matching_region};
use crate::{Brush, CellRect, GlyphId, GradientShape, Mirror, Reflection, Region};

use super::{Drag, Session, ShapeWrite, painted};

/// The settings of the gradient: they follow the person from one drawing to the next.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GradientSettings {
    /// How the gradient spreads from the press to the release.
    pub shape: GradientShape,
    /// How strongly neighbouring steps mix, from 0 (sharp steps) to 100.
    pub dither: u8,
    /// The characters of the ramp, at most `MAX_RAMP_CHARS`, in the order typed.
    pub chars: String,
}

impl Default for GradientSettings {
    fn default() -> Self {
        Self {
            shape: GradientShape::default(),
            dither: 100,
            chars: DEFAULT_RAMP.to_owned(),
        }
    }
}

/// The cells a Gradient gesture paints, found at the press: for each copy of the mirror, in the
/// place of `Reflection::ALL`, the cells it reaches.
pub(super) struct Zone {
    copies: [Option<Region>; 4],
    /// The box that holds every copy: its first column and row, and the ones past its last.
    bounds: (i64, i64, i64, i64),
}

impl Zone {
    /// The zone of `copies`; `None` when there are none.
    fn new(copies: Vec<(Reflection, Region)>) -> Option<Zone> {
        if copies.is_empty() {
            return None;
        }
        let mut zone = Zone {
            copies: [None, None, None, None],
            bounds: (i64::MAX, i64::MAX, i64::MIN, i64::MIN),
        };
        for (reflection, region) in copies {
            let b = region.bounds();
            let (x, y) = (i64::from(b.x), i64::from(b.y));
            zone.bounds = (
                zone.bounds.0.min(x),
                zone.bounds.1.min(y),
                zone.bounds.2.max(x + i64::from(b.w)),
                zone.bounds.3.max(y + i64::from(b.h)),
            );
            zone.copies[reflection.index()] = Some(region);
        }
        Some(zone)
    }

    /// Whether the copy `reflection` reaches `cell`.
    fn reaches(&self, reflection: Reflection, cell: (i32, i32)) -> bool {
        self.copies[reflection.index()]
            .as_ref()
            .is_some_and(|region| region.contains(cell))
    }
}

/// `region` as the copy `reflection` of `mirror` lands it.
fn reflected(mirror: Mirror, reflection: Reflection, region: &Region) -> Region {
    if reflection == Reflection::Itself {
        return region.clone();
    }
    let b = region.bounds();
    let a = mirror.reflect(reflection, (b.x, b.y));
    let c = mirror.reflect(reflection, (b.x + b.w as i32 - 1, b.y + b.h as i32 - 1));
    Region::from_predicate(a.0.min(c.0), a.1.min(c.1), b.w, b.h, |x, y| {
        region.contains(mirror.reflect(reflection, (x, y)))
    })
    .expect("a reflection holds every cell of the region")
}

impl Session {
    /// How the gradient spreads from the press to the release.
    pub fn gradient_shape(&self) -> GradientShape {
        self.gradient.shape
    }

    /// Makes the gradient spread as `shape`. A setting: it joins no undo step, and a gradient in
    /// progress takes it, as its preview shows.
    pub fn set_gradient_shape(&mut self, shape: GradientShape) {
        self.gradient.shape = shape;
    }

    /// How strongly the gradient mixes neighbouring steps, from 0 to 100.
    pub fn gradient_dither(&self) -> u8 {
        self.gradient.dither
    }

    /// Makes the gradient dither at `dither`, brought back to 100 at most.
    pub fn set_gradient_dither(&mut self, dither: u8) {
        self.gradient.dither = dither.min(100);
    }

    /// The characters of the ramp, in the order typed.
    pub fn gradient_chars(&self) -> &str {
        &self.gradient.chars
    }

    /// Makes `chars`, cut to its first `MAX_RAMP_CHARS` characters, the characters of the ramp.
    pub fn set_gradient_chars(&mut self, chars: &str) {
        self.gradient.chars = chars.chars().take(MAX_RAMP_CHARS).collect();
    }

    /// The characters of the ramp as the drawing's font ranks them, from light to full.
    pub fn gradient_ramp(&self) -> Ramp {
        crate::density::ramp(self.drawing_font(), &self.gradient.chars)
    }

    /// The cells of `visible` the gradient being dragged writes, with the copy that writes each
    /// and the glyph it takes, as the release would write them if it came now: show them with
    /// `painted_preview_with`. Nothing outside a Gradient gesture.
    ///
    /// WHY: a rectangle, not the whole zone, which may be the whole picture: the preview is
    /// worked out at every frame, for the cells on screen alone.
    pub fn gradient_preview(&self, visible: CellRect) -> Vec<ShapeWrite> {
        match self.drag() {
            Some(Drag {
                zone: Some(zone),
                start,
                last,
                ..
            }) => self.gradient_writes(zone, *start, *last, visible),
            _ => Vec::new(),
        }
    }

    /// The zone of a Gradient gesture pressed at `point`: the selection when there is one,
    /// wherever the press is; else, for a press on the canvas, the cells the fill would paint
    /// from it in the current frame, touching or everywhere as the fill is set (never in the
    /// other frames). Each copy of the mirror reaches the selection reflected, or what the fill
    /// takes from its reflected press. `None` on a locked layer, and for a press off the canvas
    /// without a selection.
    pub(super) fn gradient_zone(&self, point: (i32, i32)) -> Option<Zone> {
        if self.locked() {
            return None;
        }
        let grid = self.doc.cel(self.layer, self.frame)?;
        let mirror = self.doc.mirror();
        let reflections = mirror.reflections().into_iter();
        let copies = match &self.selection {
            Some(selection) => reflections
                .map(|reflection| (reflection, reflected(mirror, reflection, selection)))
                .collect(),
            None if grid.in_bounds(point.0, point.1) => reflections
                .filter_map(|reflection| {
                    let at = mirror.reflect(reflection, point);
                    let model = grid.get(at.0, at.1)?;
                    let region = if self.fill.everywhere {
                        matching_region(grid, model, self.mask)
                    } else {
                        flood_region(grid, at, self.mask)
                    };
                    Some((reflection, region?))
                })
                .collect(),
            None => return None,
        };
        Zone::new(copies)
    }

    /// The cells of `within` on the canvas that the gradient dragged from `start` to `end` over
    /// `zone` writes, row by row, each with the copy that writes it (by the shared-cell rule of
    /// `mirrored_writes`) and the glyph of its step, turned for that copy. A copy writes the
    /// value of the cell it reflects, dithered on that cell. Nothing when the ramp has fewer
    /// than two steps.
    fn gradient_writes(
        &self,
        zone: &Zone,
        start: (i32, i32),
        end: (i32, i32),
        within: CellRect,
    ) -> Vec<ShapeWrite> {
        let ramp = self.gradient_ramp();
        let steps = ramp.steps.len();
        if steps < 2 {
            return Vec::new();
        }
        let mirror = self.doc.mirror();
        let geometry = self.doc.geometry();
        let (shape, dither) = (self.gradient.shape, self.gradient.dither);
        let glyphs: [Vec<GlyphId>; 4] = Reflection::ALL.map(|reflection| {
            ramp.steps
                .iter()
                .map(|step| {
                    self.reflected_glyph(Some(step.glyph), reflection)
                        .unwrap_or(step.glyph)
                })
                .collect()
        });
        let x0 = i64::from(within.x).max(zone.bounds.0).max(0);
        let y0 = i64::from(within.y).max(zone.bounds.1).max(0);
        let x1 = (i64::from(within.x) + i64::from(within.w))
            .min(i64::from(self.doc.cols()))
            .min(zone.bounds.2);
        let y1 = (i64::from(within.y) + i64::from(within.h))
            .min(i64::from(self.doc.rows()))
            .min(zone.bounds.3);
        let mut writes = Vec::new();
        // Inside the canvas, which holds at most `MAX_CANVAS` cells a side.
        for y in y0..y1 {
            for x in x0..x1 {
                let cell = (x as i32, y as i32);
                let Some(writer) = mirror.writer(start, cell, |r| zone.reaches(r, cell)) else {
                    continue;
                };
                let source = mirror.reflect(writer, cell);
                let t = gradient_t(shape, start, end, source, geometry);
                // A cell left of or above the canvas wraps round the tile like any other.
                let rank = dithered_rank(t, steps, dither, source.0 as u32, source.1 as u32);
                writes.push((cell, writer, Some(glyphs[writer.index()][rank])));
            }
        }
        writes
    }

    /// Writes the gradient of `drag` released at `end` through the mask, with the colors of the
    /// brush, as one undo step; its free colors join the palette only when a cell takes them.
    pub(super) fn paint_gradient(&mut self, drag: &Drag, end: (i32, i32)) {
        let Some(zone) = &drag.zone else {
            return;
        };
        let canvas = CellRect {
            x: 0,
            y: 0,
            w: self.doc.cols(),
            h: self.doc.rows(),
        };
        let writes = self.gradient_writes(zone, drag.start, end, canvas);
        let Some(&(_, _, glyph)) = writes.first() else {
            return;
        };
        let points: Vec<(i32, i32)> = writes.iter().map(|&(cell, _, _)| cell).collect();
        // Every cell has a glyph: which one does not change the colors a cell takes.
        let brush = self.resolve_brush(&points, glyph);
        let mask = self.mask;
        let op = {
            let Some(grid) = self.doc.cel(self.layer, self.frame) else {
                return;
            };
            self.cell_edit(
                self.frame,
                writes.iter().filter_map(|&((x, y), _, glyph)| {
                    let target = grid.get(x, y)?;
                    Some((x, y, painted(mask, Brush { glyph, ..brush })(target)))
                }),
            )
        };
        if let Some(op) = op {
            self.commit(op);
        }
    }
}
