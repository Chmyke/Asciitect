//! The brush colors and the document palette.

use asciitect_core::{ColorId, Rgb};
use eframe::egui::{
    self, Color32, CursorIcon, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo, WidgetType,
    vec2,
};

use crate::editor::Editor;
use crate::theme;

/// Side of a palette swatch, in points.
const SWATCH: f32 = 20.0;

/// A request for the color dialog.
#[derive(Debug, PartialEq, Eq)]
pub enum ColorRequest {
    Edit(ColorId),
    Add,
}

/// The name of a palette swatch; tests find swatches by it.
pub fn swatch_name(id: ColorId) -> String {
    format!("Color {}", id.0)
}

/// Ink and background of the brush, then the palette: click for ink, right-click
/// for background, double-click to edit. Returns a request for the color dialog.
pub fn show(ui: &mut Ui, editor: &mut Editor) -> Option<ColorRequest> {
    let mut request = None;
    let palette = editor.session.doc().palette.clone();
    let brush = &mut editor.session.brush;
    ui.weak("Colors");
    ui.horizontal(|ui| {
        let plain = Stroke::new(1.0, theme::LINE);
        let ink = palette.get(brush.fg);
        swatch(ui, ink, "Ink", plain, Sense::hover()).on_hover_text("Ink color");
        let background = brush.bg.and_then(|id| palette.get(id));
        swatch(ui, background, "Background", plain, Sense::hover())
            .on_hover_text("Background color");
        if ui
            .small_button("None")
            .on_hover_text("Transparent background")
            .clicked()
        {
            brush.bg = None;
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for (index, &rgb) in palette.colors().iter().enumerate() {
            let id = ColorId(index as u32);
            let outline = if brush.fg == id {
                Stroke::new(2.0, theme::BLUE)
            } else if brush.bg == Some(id) {
                Stroke::new(2.0, theme::TEXT)
            } else {
                Stroke::new(1.0, theme::LINE)
            };
            let response = swatch(ui, Some(rgb), &swatch_name(id), outline, Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let tip = format!(
                "#{} · click: ink · right-click: background · double-click: edit",
                rgb.to_hex()
            );
            let response = response.on_hover_text(tip);
            // Two quick clicks soon after another one count as three for egui.
            if response.double_clicked() || response.triple_clicked() {
                request = Some(ColorRequest::Edit(id));
            } else if response.clicked() {
                brush.fg = id;
            } else if response.secondary_clicked() {
                brush.bg = Some(id);
            }
        }
        if ui
            .add_sized(vec2(SWATCH, SWATCH), egui::Button::new("+"))
            .on_hover_text("Add color")
            .clicked()
        {
            request = Some(ColorRequest::Add);
        }
    });
    request
}

/// A color square; `None` is the transparent background, drawn as a crossed square.
fn swatch(ui: &mut Ui, rgb: Option<Rgb>, name: &str, outline: Stroke, sense: Sense) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(SWATCH, SWATCH), sense);
    let clickable = sense.senses_click();
    response.widget_info(|| {
        let kind = if clickable {
            WidgetType::Button
        } else {
            WidgetType::Other
        };
        WidgetInfo::labeled(kind, true, name)
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if let Some(rgb) = rgb {
            painter.rect_filled(rect, 3.0, Color32::from_rgb(rgb.r, rgb.g, rgb.b));
        } else {
            painter.rect_filled(rect, 3.0, theme::CARD);
            let slash = Stroke::new(1.5, theme::DIM);
            painter.line_segment([rect.left_bottom(), rect.right_top()], slash);
        }
        painter.rect_stroke(rect, 3.0, outline, StrokeKind::Outside);
    }
    response
}
