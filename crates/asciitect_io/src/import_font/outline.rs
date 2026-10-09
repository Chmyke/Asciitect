//! ROLE: Collect bounded outline commands and draw them after validating their scale.

use ab_glyph_rasterizer::{Point, Rasterizer, point};
use ttf_parser::OutlineBuilder;

use super::{ImportError, MAX_OUTLINE_COMMANDS, MAX_RASTER_SIDE};

#[derive(Default)]
pub(super) struct Outline {
    commands: Vec<Command>,
    exceeded: bool,
}

enum Command {
    Move(Point),
    Line(Point),
    Quad(Point, Point),
    Cubic(Point, Point, Point),
    Close,
}

impl Outline {
    pub(super) fn command_count(&self) -> usize {
        self.commands.len()
    }

    pub(super) fn exceeded(&self) -> bool {
        self.exceeded
    }

    fn push(&mut self, command: Command) {
        if self.commands.len() < MAX_OUTLINE_COMMANDS {
            self.commands.push(command);
        } else {
            self.exceeded = true;
        }
    }

    pub(super) fn draw(
        &self,
        raster: &mut Rasterizer,
        scale: f32,
        offset: Point,
    ) -> Result<(), ImportError> {
        let transform = |p: Point| -> Result<Point, ImportError> {
            let result = point(p.x * scale + offset.x, -p.y * scale + offset.y);
            if !result.x.is_finite()
                || !result.y.is_finite()
                || result.x.abs() > MAX_RASTER_SIDE as f32
                || result.y.abs() > MAX_RASTER_SIDE as f32
            {
                return Err(ImportError::ResourceLimit);
            }
            Ok(result)
        };
        let mut start = point(0.0, 0.0);
        let mut current = start;
        for command in &self.commands {
            match *command {
                Command::Move(p) => {
                    current = transform(p)?;
                    start = current;
                }
                Command::Line(p) => {
                    let end = transform(p)?;
                    raster.draw_line(current, end);
                    current = end;
                }
                Command::Quad(p, q) => {
                    let end = transform(q)?;
                    raster.draw_quad(current, transform(p)?, end);
                    current = end;
                }
                Command::Cubic(p, q, r) => {
                    let end = transform(r)?;
                    raster.draw_cubic(current, transform(p)?, transform(q)?, end);
                    current = end;
                }
                Command::Close => {
                    raster.draw_line(current, start);
                    current = start;
                }
            }
        }
        Ok(())
    }
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.push(Command::Move(point(x, y)));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.push(Command::Line(point(x, y)));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.push(Command::Quad(point(x1, y1), point(x, y)));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.push(Command::Cubic(point(x1, y1), point(x2, y2), point(x, y)));
    }
    fn close(&mut self) {
        self.push(Command::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_storage_stops_growing_at_its_limit() {
        let mut outline = Outline::default();
        for _ in 0..=MAX_OUTLINE_COMMANDS {
            outline.line_to(0.0, 0.0);
        }
        assert!(outline.exceeded());
        assert_eq!(outline.command_count(), MAX_OUTLINE_COMMANDS);
    }
}
