//! ROLE: What the workshop shows over the canvas: the drawing as Apply would make it, rendered
//! by the canvas's own functions, and the cells of the picked shade lit up; or, while Hold to
//! compare is held, the source picture where it lies, painted as the reference is.
//! INVARIANTS: Nothing enters the session: the drawing shown is the frame shown of the drawing
//! with the layer (`asciitect_convert::previewed_frame`, one frame however long the animation),
//! rendered with `frame::display` and `frame::update_for`, so a texture never exceeds the largest
//! the graphics card takes (a large drawing is shown reduced, as on the canvas), and the pixels
//! are those the canvas shows of that frame once the layer is applied.

use asciitect_core::{CellShape, Dirty, Document};
#[cfg(feature = "testing")]
use asciitect_render::Image;
use eframe::egui::{
    self, Color32, ColorImage, Painter, Rect, TextureFilter, TextureHandle, TextureOptions,
    TextureWrapMode, pos2,
};

use crate::canvas::PICTURE_TEXTURE;
use crate::frame::color_image;
use crate::frame::{self, Display, Update};
use crate::reference::ReferenceTexture;

/// The light laid over the cells of the picked shade.
const HIGHLIGHT: Color32 = Color32::from_rgba_premultiplied(60, 90, 140, 110);

/// The highlight texture holds one pixel a cell: shown crisp, whatever the zoom.
const CELL_TEXTURE: TextureOptions = TextureOptions {
    magnification: TextureFilter::Nearest,
    minification: TextureFilter::Nearest,
    wrap_mode: TextureWrapMode::ClampToEdge,
    mipmap_mode: None,
};

/// The textures painted over the canvas while the workshop is open.
#[derive(Default)]
pub struct Preview {
    /// The frame shown as Apply would make it, and how it was rendered.
    drawing: Option<(TextureHandle, Display)>,
    /// The cells of the picked shade, one pixel a cell.
    highlight: Option<TextureHandle>,
    /// The source picture, as Hold to compare shows it: painted as the reference is.
    source: ReferenceTexture,
    /// What the tests read of the drawing shown: its pixels, as the texture holds them, and its
    /// count of cels.
    #[cfg(feature = "testing")]
    seen: Option<(Image, usize)>,
}

impl Preview {
    /// Shows `previewed`, a drawing of one frame (`asciitect_convert::previewed_frame`), its
    /// cells of `shape`.
    ///
    /// # Errors
    /// When the frame cannot be rendered; what was shown stays.
    pub fn show_frame(
        &mut self,
        ctx: &egui::Context,
        previewed: &Document,
        shape: CellShape,
    ) -> Result<(), String> {
        let max_side = u32::try_from(ctx.input(|i| i.max_texture_side)).unwrap_or(u32::MAX);
        let display = frame::display(previewed, shape, max_side);
        let Some(Update::Full(image)) =
            frame::update_for(previewed, shape, 0, Dirty::All, display.step)
        else {
            return Err(asciitect_text::ToolText::CannotDisplay.to_string());
        };
        let pixels = color_image(&image);
        let texture = match self.drawing.take() {
            Some((mut texture, _)) => {
                texture.set(pixels, PICTURE_TEXTURE);
                texture
            }
            // text-ok: texture name
            None => ctx.load_texture("workshop-preview", pixels, PICTURE_TEXTURE),
        };
        self.drawing = Some((texture, display));
        #[cfg(feature = "testing")]
        {
            self.seen = Some((image, previewed.cels().len()));
        }
        Ok(())
    }

    /// Puts the light out: no cell is lit.
    pub fn unlight(&mut self) {
        self.highlight = None;
    }

    /// Lights up `cells` of a drawing of `cols` by `rows` cells; none puts the light out.
    pub fn highlight(&mut self, ctx: &egui::Context, cells: &[(u32, u32)], cols: u32, rows: u32) {
        if cells.is_empty() {
            self.highlight = None;
            return;
        }
        let mut mask = ColorImage::filled([cols as usize, rows as usize], Color32::TRANSPARENT);
        for &(x, y) in cells {
            mask[(x as usize, y as usize)] = HIGHLIGHT;
        }
        match &mut self.highlight {
            Some(texture) => texture.set(mask, CELL_TEXTURE),
            // text-ok: texture name
            None => self.highlight = Some(ctx.load_texture("workshop-shade", mask, CELL_TEXTURE)),
        }
    }

    /// Paints what is shown over the drawing lying at `image` on screen.
    pub fn paint(&self, painter: &Painter, image: Rect) {
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        if let Some((texture, _)) = &self.drawing {
            painter.image(texture.id(), image, uv, Color32::WHITE);
        }
        if let Some(texture) = &self.highlight {
            painter.image(texture.id(), image, uv, Color32::WHITE);
        }
    }

    /// Paints `picture`, the source of the conversion, where it lies over the drawing at
    /// `image`, in place of the result: what Hold to compare shows. Returns where it lies on
    /// screen; `None` when it lies beside the drawing.
    pub fn paint_source(
        &mut self,
        painter: &Painter,
        picture: &asciitect_core::Picture,
        rect: (i32, i32, u32, u32),
        image: Rect,
        editor: &crate::editor::Editor,
    ) -> Option<Rect> {
        let shown = self
            .source
            .picture_shown(painter.ctx(), picture, rect, image, editor)?;
        shown.paint(painter, image);
        Some(shown.rect())
    }

    /// How the drawing shown was rendered: its size and its reduction.
    pub fn display(&self) -> Option<Display> {
        self.drawing.as_ref().map(|(_, display)| *display)
    }

    /// The pixels of the drawing shown, as the texture holds them.
    #[cfg(feature = "testing")]
    pub fn image(&self) -> Option<&Image> {
        self.seen.as_ref().map(|(image, _)| image)
    }

    /// How many cels the drawing shown holds: those of its one frame.
    #[cfg(feature = "testing")]
    pub fn cels(&self) -> Option<usize> {
        self.seen.as_ref().map(|(_, cels)| *cels)
    }
}
