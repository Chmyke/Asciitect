//! The person's settings: what the window starts from, and keeping them current.

use asciitect_core::Tool;
use eframe::egui;

use super::App;
use crate::dialogs::ExportSettings;
use crate::layout::{LayersHeight, TimelineHeight};
use crate::preferences::{self, Keeper, Preferences};

impl App {
    /// Starts from `prefs`, and keeps `store` current with the person's settings.
    pub(super) fn remembering(
        mut self,
        prefs: Preferences,
        store: Option<Box<dyn preferences::PreferencesStore>>,
    ) -> Self {
        self.panels.surface.grid = prefs.grid;
        self.panels.surface.transparency = prefs.transparency;
        self.panels.animation.onion = prefs.onion;
        self.panels.animation.onion_span = crate::animation::OnionSpan {
            before: prefs.onion_before,
            after: prefs.onion_after,
        };
        self.panels.animation.looping = prefs.looping;
        self.panels.animation.duration_unit = prefs.duration_unit;
        self.panels.timeline_height = TimelineHeight(prefs.timeline_height);
        self.panels.layers_height = LayersHeight(prefs.layers_height);
        self.export_settings = ExportSettings {
            format: prefs.export_format,
            scale: prefs.export_scale,
            looping: prefs.export_loop,
        };
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(dir) = &prefs.last_dir {
            self.picker.remember_directory(dir);
        }
        // A tool the preferences cannot name leaves the session's own right-click tool.
        self.editor.session.set_right_tool(prefs.right_tool);
        self.editor.session.set_tip(Tool::Pencil, prefs.pencil_tip);
        self.editor.session.set_tip(Tool::Eraser, prefs.eraser_tip);
        self.editor.session.set_thickness(prefs.thickness);
        // A style the drawing's font cannot draw leaves the session's own.
        self.editor.session.set_box_style(prefs.box_style);
        self.editor.session.set_rect_shape(prefs.rect_shape);
        let gradient = &prefs.gradient;
        self.editor.session.set_gradient_shape(gradient.shape);
        self.editor.session.set_gradient_dither(gradient.dither);
        self.editor.session.set_gradient_chars(&gradient.chars);
        self.editor.session.set_text_shape(prefs.text_shape);
        self.editor.session.set_pixel_ink(prefs.pixel_ink);
        self.panels.big_text.set_font(&prefs.big_font);
        self.panels.workshop.remember(prefs.convert.clone());
        self.panels.filters.remember(prefs.filters.clone());
        self.language = prefs.language.clone();
        crate::shortcuts::apply(&prefs.shortcuts);
        self.keeper = Keeper::new(prefs, store);
        self
    }

    /// Speaks `lang`, found by `language::start` at launch: when the preferences held no
    /// language, it is stored with the next write of the settings, so that a later change of
    /// the system moves nothing.
    pub fn speaking(mut self, lang: asciitect_text::Lang) -> Self {
        self.language.get_or_insert_with(|| lang.code().to_owned());
        self
    }

    /// The settings as they are now, the window included.
    pub(super) fn current_preferences(&self, ctx: &egui::Context) -> Preferences {
        // The system reports the window in points scaled by the interface zoom; the next launch
        // asks for it in points at the native scale.
        let zoom = ctx.zoom_factor();
        let (minimized, maximized, size, position) = ctx.input(|i| {
            let viewport = i.viewport();
            (
                viewport.minimized.unwrap_or(false),
                viewport.maximized.unwrap_or(false),
                viewport
                    .inner_rect
                    .map(|rect| [rect.width() * zoom, rect.height() * zoom]),
                viewport
                    .outer_rect
                    .map(|rect| [rect.min.x * zoom, rect.min.y * zoom]),
            )
        });
        // A page has no window of its own and no folder to remember.
        let in_page = self.browser.is_some();
        let window = if in_page {
            None
        } else {
            preferences::observe(
                self.keeper.seen().window,
                minimized,
                maximized,
                size,
                position,
            )
        };
        #[cfg(not(target_arch = "wasm32"))]
        let last_dir = self.picker.directory().filter(|_| !in_page);
        #[cfg(target_arch = "wasm32")]
        let last_dir = None;
        Preferences {
            window,
            grid: self.panels.surface.grid,
            transparency: self.panels.surface.transparency,
            onion: self.panels.animation.onion,
            onion_before: self.panels.animation.onion_span.before,
            onion_after: self.panels.animation.onion_span.after,
            looping: self.panels.animation.looping,
            // A collapsed window squeezes the band: its height is not the person's choice.
            timeline_height: if minimized {
                self.keeper.seen().timeline_height
            } else {
                self.panels.timeline_height.0
            },
            layers_height: if minimized {
                self.keeper.seen().layers_height
            } else {
                self.panels.layers_height.0
            },
            right_tool: self.editor.session.right_tool(),
            pencil_tip: self.editor.session.tip(Tool::Pencil).unwrap_or_default(),
            eraser_tip: self.editor.session.tip(Tool::Eraser).unwrap_or_default(),
            rect_shape: self.editor.session.rect_shape(),
            box_style: self.editor.session.box_style(),
            thickness: self.editor.session.thickness(),
            gradient: self.editor.session.tool_settings().gradient,
            text_shape: self.editor.session.text_shape(),
            big_font: self.panels.big_text.font_name().to_owned(),
            pixel_ink: self.editor.session.chosen_pixel_ink(),
            last_dir,
            export_format: self.export_settings.format,
            export_scale: self.export_settings.scale,
            export_loop: self.export_settings.looping,
            duration_unit: self.panels.animation.duration_unit,
            convert: self
                .panels
                .workshop
                .remembered_now(&self.editor.session.doc().font),
            filters: self.panels.filters.kept().clone(),
            language: self.language.clone(),
            shortcuts: crate::shortcuts::overrides(),
        }
    }

    /// Writes the settings a second after they last changed, and at once when the window
    /// closes.
    pub(super) fn remember(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let current = self.current_preferences(ctx);
        let closing = self.quit || ctx.input(|i| i.viewport().close_requested());
        if let Some(wait) = self.keeper.note(now, current, closing) {
            ctx.request_repaint_after(wait);
        }
    }
}
