//! ROLE: A frame of the document as its visible layers, each with the pose its motion gives it
//! there, and the cell a posed layer shows at each cell of the canvas.
//! INVARIANTS: The identity pose shows a layer as drawn. A pose moves by whole cells; scale and
//! rotation copy whole cells (glyph, colors) from the drawing, read at the middle of each cell of
//! the canvas in pixels, so that cells keep their proportions; the glyph is turned to the nearest
//! quarter. What comes from outside the drawing is transparent; what leaves the canvas is cut.

use super::Document;
use crate::turn::turned_glyph;
use crate::{Cell, CellGeometry, CellPoint, Grid, Property, Turn};

/// Where and how a layer is shown at one frame: its motion resolved, positions in whole cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// How far the layer is moved, in cells.
    pub offset: CellPoint,
    /// The size factor, 1 as drawn.
    pub scale: f64,
    /// The turn, in degrees, clockwise.
    pub degrees: f64,
    /// The pivot of scale and rotation, in cells from the middle of the canvas.
    pub anchor: CellPoint,
}

/// How far a source point may fall short of a cell edge, in cells, and still count in the cell
/// past that edge.
/// WHY: away from the quarters, the middle of a cell turned back can come out a hair under the
/// edge it lies on.
const EDGE: f64 = 1e-9;

/// `sin` and `cos` of `degrees`, exact on the quarters so that a quarter turn moves cells exactly.
fn sin_cos(degrees: f64) -> (f64, f64) {
    let quarters = degrees / 90.0;
    if (quarters - quarters.round()).abs() < 1e-12 {
        match (quarters.round() as i64).rem_euclid(4) {
            0 => (0.0, 1.0),
            1 => (1.0, 0.0),
            2 => (0.0, -1.0),
            _ => (-1.0, 0.0),
        }
    } else {
        degrees.to_radians().sin_cos()
    }
}

/// The index of the cell that coordinate `at` (in cells) falls in, if one of `0..len` does.
fn cell_index(at: f64, len: u32) -> Option<u32> {
    let index = (at + EDGE).floor();
    (index >= 0.0 && index < f64::from(len)).then_some(index as u32)
}

impl Pose {
    /// The layer as drawn.
    pub const IDENTITY: Pose = Pose {
        offset: (0, 0),
        scale: 1.0,
        degrees: 0.0,
        anchor: (0, 0),
    };

    /// Whether the pose only moves the layer: no scale, and no turn but whole turns.
    pub fn is_translation(&self) -> bool {
        self.scale == 1.0 && self.degrees % 360.0 == 0.0
    }

    /// Whether the pose shows the layer as drawn.
    pub fn is_identity(&self) -> bool {
        self.is_translation() && self.offset == (0, 0)
    }

    /// The quarter turns the glyphs take, clockwise, from 0 to 3: the nearest to `degrees`.
    pub fn quarter(&self) -> u8 {
        ((self.degrees / 90.0).round() as i64).rem_euclid(4) as u8
    }

    /// The turns that take a glyph through `quarter` quarters.
    fn turns(&self) -> &'static [Turn] {
        match self.quarter() {
            0 => &[],
            1 => &[Turn::RotateRight],
            2 => &[Turn::RotateRight, Turn::RotateRight],
            _ => &[Turn::RotateLeft],
        }
    }

    /// The cell of a `cols` by `rows` drawing that cell (`x`, `y`) of the canvas shows under this
    /// pose, with cells of `geo`; `None` when it comes from outside the drawing.
    pub fn source_cell(
        &self,
        geo: &CellGeometry,
        cols: u32,
        rows: u32,
        x: i32,
        y: i32,
    ) -> Option<(u32, u32)> {
        if self.is_translation() {
            let sx = i64::from(x) - i64::from(self.offset.0);
            let sy = i64::from(y) - i64::from(self.offset.1);
            let inside = (0..i64::from(cols)).contains(&sx) && (0..i64::from(rows)).contains(&sy);
            return inside.then_some((sx as u32, sy as u32));
        }
        if self.scale <= 0.0 {
            return None;
        }
        let (cw, ch) = (f64::from(geo.cell_w), f64::from(geo.cell_h));
        // In pixels, y down: the middle of the canvas cell, less the offset, about the pivot.
        let pivot_x = (f64::from(cols) / 2.0 + f64::from(self.anchor.0)) * cw;
        let pivot_y = (f64::from(rows) / 2.0 + f64::from(self.anchor.1)) * ch;
        let dx = (f64::from(x) + 0.5 - f64::from(self.offset.0)) * cw - pivot_x;
        let dy = (f64::from(y) + 0.5 - f64::from(self.offset.1)) * ch - pivot_y;
        // Turned back by `degrees` (clockwise, y down), then shrunk back by the scale.
        let (sin, cos) = sin_cos(self.degrees);
        let qx = (dx * cos + dy * sin) / self.scale;
        let qy = (dy * cos - dx * sin) / self.scale;
        Some((
            cell_index((qx + pivot_x) / cw, cols)?,
            cell_index((qy + pivot_y) / ch, rows)?,
        ))
    }
}

/// One layer of a composition, with its pose at the composition's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    /// Index of the layer, bottom first.
    pub layer: usize,
    pub pose: Pose,
}

/// A frame as its visible layers, posed.
#[derive(Clone, Debug, PartialEq)]
pub struct Composition {
    pub frame: usize,
    /// The visible layers, top layer first, as `flatten` stacks them.
    pub layers: Vec<Placed>,
}

impl Document {
    /// The pose of layer `layer` at frame `frame`: its motion there, position and anchor rounded
    /// to the nearest cell. The identity for a layer that does not exist or does not move.
    pub fn pose(&self, layer: usize, frame: usize) -> Pose {
        let Some(motion) = self.layers.get(layer).map(|layer| &*layer.motion) else {
            return Pose::IDENTITY;
        };
        if motion.is_neutral() {
            return Pose::IDENTITY;
        }
        let at = frame as f64;
        let point = |property| {
            let [x, y] = motion.value_at(property, at);
            (x.round() as i32, y.round() as i32)
        };
        Pose {
            offset: point(Property::Position),
            anchor: point(Property::Anchor),
            scale: motion.value_at(Property::Scale, at)[0] / 100.0,
            degrees: motion.value_at(Property::Rotation, at)[0],
        }
    }

    /// The visible layers of frame `frame`, top first, each with its pose there.
    pub(super) fn placed(&self, frame: usize) -> impl Iterator<Item = Placed> + '_ {
        (0..self.layers.len())
            .rev()
            .filter(|&layer| self.layers[layer].visible)
            .map(move |layer| Placed {
                layer,
                pose: self.pose(layer, frame),
            })
    }

    /// Frame `frame` as its visible layers, posed; `None` when the frame does not exist.
    pub fn evaluate(&self, frame: usize) -> Option<Composition> {
        (frame < self.frames.len()).then(|| Composition {
            frame,
            layers: self.placed(frame).collect(),
        })
    }

    /// What layer `placed.layer` shows at cell (`x`, `y`) of the canvas in frame `frame`: the
    /// cell of its drawing that the pose brings there, glyph turned by the pose's quarter, or an
    /// empty cell when the pose brings nothing. `None` when the layer has no drawing at that
    /// frame or the cell is off the canvas.
    pub fn placed_cell(&self, placed: &Placed, frame: usize, x: i32, y: i32) -> Option<Cell> {
        let inside = (0..i64::from(self.cols)).contains(&i64::from(x))
            && (0..i64::from(self.rows)).contains(&i64::from(y));
        if !inside {
            return None;
        }
        let grid = self.cel(placed.layer, frame)?;
        self.posed_cell(grid, &placed.pose, &self.geometry(), x, y)
    }

    /// What `grid`, posed by `pose`, shows at cell (`x`, `y`) of the canvas, with cells of
    /// `geo`; `None` only when `grid` lacks the cell the pose reads.
    pub(super) fn posed_cell(
        &self,
        grid: &Grid,
        pose: &Pose,
        geo: &CellGeometry,
        x: i32,
        y: i32,
    ) -> Option<Cell> {
        if pose.is_identity() {
            return grid.get(x, y);
        }
        let Some((sx, sy)) = pose.source_cell(geo, self.cols, self.rows, x, y) else {
            return Some(Cell::EMPTY);
        };
        let mut cell = grid.get(sx as i32, sy as i32)?;
        if let Some(ink) = &mut cell.ink {
            for &turn in pose.turns() {
                ink.glyph = turned_glyph(&self.font, ink.glyph, turn);
            }
        }
        Some(cell)
    }
}

#[cfg(test)]
mod tests {
    use super::super::stack;
    use super::*;
    use crate::{ColorId, Font, GlyphId, Ink, Op, Property, Value, apply};
    use std::collections::BTreeSet;

    const A: GlyphId = GlyphId(1);
    const HORIZONTAL: GlyphId = GlyphId(2);
    const VERTICAL: GlyphId = GlyphId(3);

    fn font(w: u32, h: u32) -> Font {
        let mut font = Font::new(w, h).unwrap();
        let bits = || vec![true; (w * h) as usize];
        font.insert(A, Some('a'), bits()).unwrap();
        font.insert(HORIZONTAL, Some('─'), bits()).unwrap();
        font.insert(VERTICAL, Some('│'), bits()).unwrap();
        font
    }

    fn inked(glyph: GlyphId) -> Cell {
        Cell {
            ink: Some(Ink {
                glyph,
                fg: ColorId(15),
            }),
            bg: None,
        }
    }

    fn draw(doc: &mut Document, layer: usize, frame: usize, cells: &[(i32, i32)], glyph: GlyphId) {
        let grid = doc.cel_mut(layer, frame).unwrap();
        for &(x, y) in cells {
            grid.set(x, y, inked(glyph)).unwrap();
        }
    }

    fn key(doc: &mut Document, layer: usize, property: Property, frame: usize, value: Value) {
        let motion = &mut doc.layer_mut(layer).unwrap().motion;
        assert!(motion.set(property, Some(frame), value));
    }

    /// The cells of frame 0 that hold a glyph, with the glyph.
    fn glyphs(doc: &Document) -> BTreeSet<(i32, i32, GlyphId)> {
        let grid = doc.flatten(0).unwrap();
        let mut out = BTreeSet::new();
        for y in 0..grid.rows() as i32 {
            for x in 0..grid.cols() as i32 {
                if let Some(ink) = grid.get(x, y).unwrap().ink {
                    out.insert((x, y, ink.glyph));
                }
            }
        }
        out
    }

    fn places(doc: &Document) -> BTreeSet<(i32, i32)> {
        glyphs(doc).into_iter().map(|(x, y, _)| (x, y)).collect()
    }

    #[test]
    fn identity_pose_renders_as_before() {
        let mut doc = Document::new(6, 4, font(8, 8)).unwrap();
        doc.add_layer("middle");
        doc.add_layer("top");
        draw(&mut doc, 0, 0, &[(0, 0), (1, 1), (5, 3)], A);
        draw(&mut doc, 1, 0, &[(1, 1), (2, 2)], HORIZONTAL);
        doc.cel_mut(1, 0).unwrap().set(
            3,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(4)),
            },
        );
        draw(&mut doc, 2, 0, &[(3, 0), (4, 3)], VERTICAL);
        // A motion keyed to the neutral values is still the identity.
        key(&mut doc, 2, Property::Position, 0, Value::Point((0, 0)));
        assert!(doc.pose(2, 0).is_identity());

        let mut expected = Grid::new(6, 4);
        for y in 0..4 {
            for x in 0..6 {
                let cell = stack(
                    (0..3)
                        .rev()
                        .map(|layer| doc.cel(layer, 0).unwrap().get(x, y)),
                );
                expected.set(x, y, cell.unwrap());
            }
        }
        assert_eq!(doc.flatten(0), Some(expected.clone()));
        for y in 0..4 {
            for x in 0..6 {
                assert_eq!(doc.flatten_cell(0, x, y), expected.get(x, y), "({x}, {y})");
            }
        }
    }

    #[test]
    fn position_moves_by_whole_cells() {
        let mut doc = Document::new(12, 12, font(8, 8)).unwrap();
        draw(&mut doc, 0, 0, &[(5, 5)], A);
        key(&mut doc, 0, Property::Position, 0, Value::Point((3, -2)));
        assert_eq!(places(&doc), BTreeSet::from([(8, 3)]));
        assert_eq!(doc.flatten_cell(0, 8, 3), Some(inked(A)));
        assert_eq!(doc.flatten_cell(0, 5, 5), Some(Cell::EMPTY));
    }

    #[test]
    fn position_between_keys_rounds_to_nearest() {
        let mut doc = Document::new(8, 8, font(8, 8)).unwrap();
        for _ in 0..4 {
            doc.add_frame(100);
        }
        key(&mut doc, 0, Property::Position, 0, Value::Point((0, 0)));
        key(&mut doc, 0, Property::Position, 4, Value::Point((3, -3)));
        let offsets: Vec<_> = (0..5).map(|frame| doc.pose(0, frame).offset).collect();
        // 0.75 -> 1, 1.5 -> 2, 2.25 -> 2.
        assert_eq!(offsets, [(0, 0), (1, -1), (2, -2), (2, -2), (3, -3)]);
    }

    #[test]
    fn scale_two_covers_two_by_two() {
        let mut doc = Document::new(10, 10, font(8, 8)).unwrap();
        draw(&mut doc, 0, 0, &[(5, 5)], A);
        key(&mut doc, 0, Property::Scale, 0, Value::Number(200));
        assert_eq!(
            places(&doc),
            BTreeSet::from([(5, 5), (6, 5), (5, 6), (6, 6)])
        );
    }

    #[test]
    fn quarter_turn_turns_the_glyph() {
        // An odd canvas: the pivot is the middle of cell (4, 4), which stays in place.
        let mut doc = Document::new(9, 9, font(8, 8)).unwrap();
        draw(&mut doc, 0, 0, &[(4, 4)], HORIZONTAL);
        for (degrees, glyph) in [(90, VERTICAL), (30, HORIZONTAL), (60, VERTICAL)] {
            key(&mut doc, 0, Property::Rotation, 0, Value::Number(degrees));
            let shown = glyphs(&doc);
            assert!(shown.contains(&(4, 4, glyph)), "{degrees}: {shown:?}");
            assert!(shown.iter().all(|&(_, _, g)| g == glyph), "{degrees}");
        }
        assert_eq!(doc.pose(0, 0).quarter(), 1);
    }

    #[test]
    fn quarter_turn_keeps_proportions_in_8x16() {
        let mut doc = Document::new(10, 10, font(8, 16)).unwrap();
        draw(&mut doc, 0, 0, &[(5, 4), (6, 4)], A);
        key(&mut doc, 0, Property::Rotation, 0, Value::Number(90));
        // 16 by 16 pixels on either side of the pivot's column: two cells wide, one tall,
        // turned down under the pivot. A turn of cells rather than pixels would stand it up.
        assert_eq!(places(&doc), BTreeSet::from([(5, 5), (6, 5)]));
    }

    #[test]
    fn what_leaves_the_canvas_is_cut() {
        let mut doc = Document::new(10, 10, font(8, 8)).unwrap();
        let full = Cell {
            ink: Some(Ink {
                glyph: A,
                fg: ColorId(15),
            }),
            bg: Some(ColorId(2)),
        };
        for y in 0..10 {
            for x in 0..10 {
                doc.cel_mut(0, 0).unwrap().set(x, y, full);
            }
        }
        key(&mut doc, 0, Property::Rotation, 0, Value::Number(45));
        let grid = doc.flatten(0).unwrap();
        for corner in [(0, 0), (9, 0), (0, 9), (9, 9)] {
            assert_eq!(
                grid.get(corner.0, corner.1),
                Some(Cell::EMPTY),
                "{corner:?}"
            );
        }
        assert_eq!(grid.get(5, 5), Some(full));
        // Far off to the side, every way.
        key(
            &mut doc,
            0,
            Property::Position,
            0,
            Value::Point((4096, -4096)),
        );
        assert!(doc.flatten(0).unwrap().cells().iter().all(|c| c.is_empty()));
    }

    #[test]
    fn extreme_scales_do_not_panic() {
        let mut doc = Document::new(200, 100, font(8, 8)).unwrap();
        for y in 0..100 {
            for x in 0..200 {
                doc.cel_mut(0, 0).unwrap().set(x, y, inked(A));
            }
        }
        key(&mut doc, 0, Property::Rotation, 0, Value::Number(17));
        key(&mut doc, 0, Property::Scale, 0, Value::Number(1));
        let tiny = places(&doc).len();
        assert!((1..=4).contains(&tiny), "{tiny}");
        key(&mut doc, 0, Property::Scale, 0, Value::Number(1600));
        assert_eq!(places(&doc).len(), 200 * 100);
    }

    #[test]
    fn square_cells_change_the_render_not_the_pose() {
        let mut doc = Document::new(10, 10, font(8, 16)).unwrap();
        draw(&mut doc, 0, 0, &[(5, 4), (6, 4)], A);
        key(&mut doc, 0, Property::Rotation, 0, Value::Number(90));
        let pose = doc.pose(0, 0);
        assert_eq!(places(&doc), BTreeSet::from([(5, 5), (6, 5)]));

        apply(
            &mut doc,
            &Op::SetCellShape {
                shape: crate::CellShape::Square,
            },
        )
        .unwrap();
        assert_eq!(doc.pose(0, 0), pose);
        // In square cells a quarter turn is a turn of the cells: the pair stands up.
        assert_eq!(places(&doc), BTreeSet::from([(5, 5), (5, 6)]));
    }

    #[test]
    fn hidden_layers_are_not_composed() {
        let mut doc = Document::new(6, 6, font(8, 8)).unwrap();
        doc.add_layer("middle");
        doc.add_layer("top");
        draw(&mut doc, 1, 0, &[(1, 1)], A);
        key(&mut doc, 1, Property::Position, 0, Value::Point((2, 0)));
        doc.layer_mut(1).unwrap().visible = false;
        let composition = doc.evaluate(0).unwrap();
        assert_eq!(composition.frame, 0);
        let layers: Vec<_> = composition.layers.iter().map(|p| p.layer).collect();
        assert_eq!(layers, [2, 0]);
        assert!(places(&doc).is_empty());
        assert!(doc.evaluate(1).is_none());
        // In solo the hidden layer shows, posed.
        let solo = doc
            .flatten_rect_only(
                0,
                crate::CellRect {
                    x: 0,
                    y: 0,
                    w: 6,
                    h: 6,
                },
                Some(1),
            )
            .unwrap();
        assert_eq!(solo.get(3, 1), Some(inked(A)));
    }

    #[test]
    fn placed_cell_reads_the_turned_source() {
        let mut doc = Document::new(9, 9, font(8, 8)).unwrap();
        draw(&mut doc, 0, 0, &[(4, 4)], HORIZONTAL);
        key(&mut doc, 0, Property::Rotation, 0, Value::Number(180));
        let placed = Placed {
            layer: 0,
            pose: doc.pose(0, 0),
        };
        assert_eq!(placed.pose.quarter(), 2);
        assert_eq!(doc.placed_cell(&placed, 0, 4, 4), Some(inked(HORIZONTAL)));
        assert_eq!(doc.placed_cell(&placed, 0, 0, 0), Some(Cell::EMPTY));
        assert_eq!(doc.placed_cell(&placed, 3, 4, 4), None);
        assert_eq!(doc.placed_cell(&placed, 0, 9, 4), None);
    }

    #[test]
    fn source_cell_follows_the_formula() {
        let geo = CellGeometry::new(8, 8, crate::CellShape::Native);
        let turn = Pose {
            degrees: 90.0,
            ..Pose::IDENTITY
        };
        // Clockwise about the middle of a 9 by 9 canvas: what is right of the middle shows below it.
        assert_eq!(turn.source_cell(&geo, 9, 9, 4, 6), Some((6, 4)));
        assert_eq!(turn.source_cell(&geo, 9, 9, 2, 4), Some((4, 6)));
        let anchored = Pose {
            anchor: (-4, -4),
            ..turn
        };
        // Pivot on the middle of cell (0, 0).
        assert_eq!(anchored.source_cell(&geo, 9, 9, 0, 2), Some((2, 0)));
        assert_eq!(anchored.source_cell(&geo, 9, 9, 2, 0), None);
        assert_eq!(Pose::IDENTITY.source_cell(&geo, 9, 9, 9, 0), None);
        assert_eq!(Pose::IDENTITY.source_cell(&geo, 9, 9, -1, 0), None);
        assert_eq!(
            Pose {
                degrees: -90.0,
                ..Pose::IDENTITY
            }
            .quarter(),
            3
        );
        assert!(
            Pose {
                offset: (1, 0),
                degrees: 720.0,
                ..Pose::IDENTITY
            }
            .is_translation()
        );
    }
}
