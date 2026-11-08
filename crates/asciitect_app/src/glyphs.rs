//! ROLE: Display every document glyph and the brush preview through lazy atlas pages.
//! OWNER: The application owns the sheet and its GPU cache.
//! INVARIANTS: Only requested pages are rasterized; stale pages expire after one frame.

use asciitect_core::{
    ColorId, Font, Glyph, GlyphCategory, GlyphId, Grid, Ink, Palette, Rgb, categories, category,
};
use asciitect_render::render_grid;
use eframe::egui::{
    self, Color32, CursorIcon, Rect, Sense, StrokeKind, TextureHandle, TextureId, TextureOptions,
    Ui, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use asciitect_text::{FontsText, Phrase};

use crate::editor::{Editor, FontMark};
use crate::{icons, theme, view, widgets};

/// Each page stays small even when the device supports much larger textures.
const ATLAS_COLUMNS: u32 = 16;
const ATLAS_ROWS: u32 = 16;

/// Room around a glyph inside its button, on each side, in points.
const PAD: f32 = 2.0;

/// The smallest glyph height, in points, the sheet still calls readable: its most zoomed out.
const READABLE: f32 = 8.0;

/// The largest glyph side, in points, the sheet zooms in to.
const LARGEST: f32 = 64.0;

/// Side of the zoom buttons of the sheet, in points: as small as an icon allows.
const ZOOM_BUTTON: f32 = 22.0;

/// Space between two glyph buttons, in points.
const GAP: f32 = 2.0;

/// Height of a tab, in points: room for a glyph of the font.
const TAB_HEIGHT: f32 = 22.0;

/// The widest a tab gets; narrower when the font offers more tabs than the row holds at this
/// width, so that the tabs always take one row.
const TAB_WIDTH: f32 = 22.0;

/// The name of a glyph button: its character when it has one, else its id.
pub fn glyph_name(glyph: &Glyph) -> String {
    FontsText::GlyphName {
        label: glyph_label(glyph),
    }
    .to_string()
}

/// The short text standing for a glyph: its character, else `#` and its id.
fn glyph_label(glyph: &Glyph) -> String {
    match glyph.ch() {
        Some(ch) => ch.to_string(),
        None => format!("#{}", glyph.id().0),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct AtlasLayout {
    columns: u32,
    rows: u32,
}

impl AtlasLayout {
    fn new(font: &Font, max_side: u32) -> Option<Self> {
        let columns = ATLAS_COLUMNS.min(max_side / font.cell_w());
        let rows = ATLAS_ROWS.min(max_side / font.cell_h());
        (columns > 0 && rows > 0).then_some(Self { columns, rows })
    }

    fn capacity(self) -> usize {
        (self.columns * self.rows) as usize
    }

    fn glyphs(self, font: &Font, page: usize) -> &[Glyph] {
        let start = (page * self.capacity()).min(font.glyphs().len());
        let end = (start + self.capacity()).min(font.glyphs().len());
        &font.glyphs()[start..end]
    }

    fn uv(self, index: usize) -> Rect {
        let local = (index % self.capacity()) as u32;
        Rect::from_min_size(
            pos2(
                (local % self.columns) as f32 / self.columns as f32,
                (local / self.columns) as f32 / self.rows as f32,
            ),
            vec2(1.0 / self.columns as f32, 1.0 / self.rows as f32),
        )
    }
}

struct AtlasPage {
    texture: Option<TextureHandle>,
    labels: Vec<(String, String)>,
    last_frame: u64,
}

impl AtlasPage {
    fn refresh(&mut self, cached: &Font, font: &Font, layout: AtlasLayout, number: usize) -> bool {
        let old = layout.glyphs(cached, number);
        let new = layout.glyphs(font, number);
        if new.is_empty() {
            return false;
        }
        if old != new {
            let mut changes = old.iter().zip(new).enumerate().filter(|(_, (a, b))| a != b);
            let single = changes
                .next()
                .filter(|_| old.len() == new.len() && changes.next().is_none());
            if let (Some(texture), Some((index, (_, glyph)))) = (&mut self.texture, single) {
                let pixels = glyph
                    .bits()
                    .iter()
                    .map(|&lit| {
                        if lit {
                            Color32::WHITE
                        } else {
                            Color32::TRANSPARENT
                        }
                    })
                    .collect();
                let image =
                    egui::ColorImage::new([font.cell_w() as usize, font.cell_h() as usize], pixels);
                let origin = [
                    index % layout.columns as usize * font.cell_w() as usize,
                    index / layout.columns as usize * font.cell_h() as usize,
                ];
                texture.set_partial(origin, image, TextureOptions::NEAREST);
            } else {
                self.texture = None;
            }
            if !old
                .iter()
                .map(|g| (g.id(), g.ch()))
                .eq(new.iter().map(|g| (g.id(), g.ch())))
            {
                self.labels = labels(new);
            }
        }
        true
    }
}

/// Bitmap pages and labels for the current and previous frame, independent of font size.
#[derive(Default)]
pub struct GlyphSheet {
    font: Option<Font>,
    layout: Option<AtlasLayout>,
    pages: BTreeMap<usize, AtlasPage>,
    frame: u64,
}

impl GlyphSheet {
    fn sync(&mut self, ctx: &egui::Context, font: &Font) {
        let frame = ctx.cumulative_frame_nr();
        if self.frame != frame {
            self.frame = frame;
            self.pages
                .retain(|_, page| page.last_frame >= frame.saturating_sub(1));
        }
        let changed = !self
            .font
            .as_ref()
            .is_some_and(|cached| cached.same_data(font));
        let max_side = u32::try_from(ctx.input(|i| i.max_texture_side)).unwrap_or(u32::MAX);
        let layout = AtlasLayout::new(font, max_side);
        let resized = self.font.as_ref().is_none_or(|cached| {
            cached.cell_w() != font.cell_w() || cached.cell_h() != font.cell_h()
        });
        if resized || self.layout != layout {
            self.pages.clear();
            self.layout = layout;
        } else if changed && let (Some(cached), Some(layout)) = (&self.font, layout) {
            self.pages
                .retain(|&index, page| page.refresh(cached, font, layout, index));
        }
        if changed {
            self.font = Some(font.clone());
        }
    }

    fn glyph_texture(
        &mut self,
        ctx: &egui::Context,
        font: &Font,
        index: usize,
    ) -> Option<(TextureId, Rect)> {
        self.sync(ctx, font);
        let layout = self.layout?;
        font.glyphs().get(index)?;
        let number = index / layout.capacity();
        let page = self.pages.entry(number).or_insert_with(|| AtlasPage {
            texture: None,
            labels: labels(layout.glyphs(font, number)),
            last_frame: self.frame,
        });
        page.last_frame = self.frame;
        if page.texture.is_none() {
            let image = atlas(font, layout, number)?;
            let size = [image.width as usize, image.height as usize];
            let image = egui::ColorImage::from_rgba_unmultiplied(size, &image.rgba);
            page.texture = Some(ctx.load_texture("glyphs", image, TextureOptions::NEAREST)); // text-ok: a texture name
        }
        Some((page.texture.as_ref()?.id(), layout.uv(index)))
    }

    fn glyph_labels(&self, index: usize) -> Option<&(String, String)> {
        let capacity = self.layout?.capacity();
        self.pages
            .get(&(index / capacity))?
            .labels
            .get(index % capacity)
    }
}

fn labels(glyphs: &[Glyph]) -> Vec<(String, String)> {
    glyphs
        .iter()
        .map(|glyph| (glyph_name(glyph), glyph_label(glyph)))
        .collect()
}

fn atlas(font: &Font, layout: AtlasLayout, page: usize) -> Option<asciitect_render::Image> {
    let mut grid = Grid::new(layout.columns, layout.rows);
    for (index, glyph) in layout.glyphs(font, page).iter().enumerate() {
        let (x, y) = (index as u32 % layout.columns, index as u32 / layout.columns);
        let ink = Some(Ink {
            glyph: glyph.id(),
            fg: ColorId(0),
        });
        grid.set(x as i32, y as i32, asciitect_core::Cell { ink, bg: None });
    }
    // Pure white, so that tinting the image gives the exact color asked for.
    let palette = Palette::from_colors(vec![Rgb::new(255, 255, 255)]);
    render_grid(&grid, font, asciitect_core::CellShape::Native, &palette, 1).ok()
}

/// Paints one glyph of `font` centered in `rect`, as large as whole screen pixels allow,
/// tinted with `tint`. Paints nothing when the font has no such glyph or no atlas.
pub fn paint_glyph(
    ui: &Ui,
    sheet: &mut GlyphSheet,
    font: &Font,
    id: GlyphId,
    rect: Rect,
    tint: Color32,
) {
    let Some(index) = font.glyph_index(id) else {
        return;
    };
    let Some((texture, uv)) = sheet.glyph_texture(ui.ctx(), font, index) else {
        return;
    };
    paint_atlas_glyph(ui, texture, font, uv, rect, tint);
}

/// Slack on the whole-pixel count of a glyph, in screen pixels per glyph pixel. A box made for
/// exactly N of them comes back from the float arithmetic as N or a hair less; without it, the
/// glyph would be drawn with N - 1.
const FIT_TOLERANCE: f32 = 1e-3;

/// The size, in points, at which a glyph of `font` is drawn in a box of `within` points: whole
/// screen pixels per glyph pixel when there is room for one, shrunk to fit otherwise.
pub fn drawn_size(font: &Font, within: Vec2, pixels_per_point: f32) -> Vec2 {
    let (cell_w, cell_h) = (font.cell_w() as f32, font.cell_h() as f32);
    let scale = screen_scale(vec2(cell_w, cell_h), within, pixels_per_point);
    vec2(cell_w * scale, cell_h * scale) / pixels_per_point
}

/// Screen pixels per image pixel at which an image of `pixels` fits in a box of `within`
/// points: a whole number when there is room for one, shrunk to fit otherwise.
pub fn screen_scale(pixels: Vec2, within: Vec2, pixels_per_point: f32) -> f32 {
    let fit = (within.x / pixels.x).min(within.y / pixels.y) * pixels_per_point;
    let whole = (fit + FIT_TOLERANCE).floor();
    if whole >= 1.0 { whole } else { fit }
}

/// Paints the atlas region `uv` centered in `rect`.
fn paint_atlas_glyph(
    ui: &Ui,
    texture: TextureId,
    font: &Font,
    uv: Rect,
    rect: Rect,
    tint: Color32,
) {
    let size = drawn_size(font, rect.size(), ui.ctx().pixels_per_point());
    ui.painter().image(
        texture,
        Rect::from_center_size(rect.center(), size),
        uv,
        tint,
    );
}

/// The zooms the sheet offers for cells of `cell` pixels, in screen pixels per glyph pixel. Whole
/// numbers only: a glyph drawn smaller than its own pixels loses some of them. From the smallest
/// that keeps a glyph `READABLE`, its default, to the largest that keeps it within `LARGEST`;
/// always one at least.
pub fn zoom_steps(cell: (u32, u32), pixels_per_point: f32) -> RangeInclusive<u32> {
    let (w, h) = (cell.0 as f32, cell.1 as f32);
    let smallest = ((READABLE * pixels_per_point / h - FIT_TOLERANCE).ceil() as u32).max(1);
    let largest =
        ((LARGEST * pixels_per_point / w.max(h) + FIT_TOLERANCE).floor() as u32).max(smallest);
    smallest..=largest
}

/// The side, in points, of a glyph button at `zoom`: the glyph and its room. Square, so that the
/// sheet lines up whatever the shape of the cells.
pub fn tile_side(cell: (u32, u32), zoom: u32, pixels_per_point: f32) -> f32 {
    cell.0.max(cell.1) as f32 * zoom as f32 / pixels_per_point + 2.0 * PAD
}

/// What a zoom of the sheet is kept for: the font as the editor marks it (a font applied, another
/// document) and the size of its cells (an undone font).
pub type FontKey = (FontMark, (u32, u32));

/// One tab of the glyph sheet: the glyphs used lately, one category of the font, or every glyph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Recent,
    Category(GlyphCategory),
    All,
}

impl Tab {
    fn name(self) -> String {
        match self {
            Self::Recent => FontsText::TabRecent,
            Self::Category(GlyphCategory::Letters) => FontsText::TabLetters,
            Self::Category(GlyphCategory::Digits) => FontsText::TabDigits,
            Self::Category(GlyphCategory::Punctuation) => FontsText::TabPunctuation,
            Self::Category(GlyphCategory::Math) => FontsText::TabMath,
            Self::Category(GlyphCategory::Arrows) => FontsText::TabArrows,
            Self::Category(GlyphCategory::Lines) => FontsText::TabLines,
            Self::Category(GlyphCategory::Blocks) => FontsText::TabBlocks,
            Self::Category(GlyphCategory::Geometric) => FontsText::TabGeometric,
            Self::Category(GlyphCategory::Braille) => FontsText::TabBraille,
            Self::Category(GlyphCategory::Other) => FontsText::TabOther,
            Self::Category(GlyphCategory::Mine) => FontsText::TabMine,
            Self::All => FontsText::TabAll,
        }
        .to_string()
    }
}

/// The glyphs of a font by category, as `categories` gives them.
type Categories = Vec<(GlyphCategory, Vec<GlyphId>)>;

/// The tab a sheet shows and its zoom, kept from one frame to the next. Each place that shows the
/// sheet (the Typographer panel, the character window) has its own, so each remembers its own.
#[derive(Default)]
pub struct GlyphTabs {
    selected: Option<Tab>,
    /// The zoom chosen, for the font it was chosen on; another font starts from the default.
    zoom: Option<(FontKey, u32)>,
    /// The categories of the font, kept while its glyphs (ids and characters) are the same: a stroke
    /// in the glyph editor changes the font's data, not its categories.
    sorted: Option<(Vec<GlyphKey>, Categories)>,
}

/// What decides the category of a glyph and the order of the groups.
type GlyphKey = (GlyphId, Option<char>);

impl GlyphTabs {
    /// The tab last shown; `None` until the sheet was drawn once.
    pub fn selected(&self) -> Option<Tab> {
        self.selected
    }

    /// The zoom to show `key` at: the one chosen for it, within `steps`, else the most zoomed out.
    pub fn zoom(&self, key: FontKey, steps: &RangeInclusive<u32>) -> u32 {
        self.zoom
            .filter(|(kept, _)| *kept == key)
            .map_or(*steps.start(), |(_, zoom)| {
                zoom.clamp(*steps.start(), *steps.end())
            })
    }

    /// Keeps `zoom` for `key` until another font comes.
    pub fn set_zoom(&mut self, key: FontKey, zoom: u32) {
        self.zoom = Some((key, zoom));
    }

    /// Whether the categories kept no longer describe `font`.
    fn stale(&self, font: &Font) -> bool {
        self.sorted.as_ref().is_none_or(|(known, _)| {
            known.len() != font.glyphs().len()
                || !known
                    .iter()
                    .zip(font.glyphs())
                    .all(|(&(id, ch), glyph)| id == glyph.id() && ch == glyph.ch())
        })
    }

    fn refresh(&mut self, font: &Font) {
        if self.stale(font) {
            let key = font.glyphs().iter().map(|g| (g.id(), g.ch())).collect();
            self.sorted = Some((key, categories(font)));
        }
    }

    fn groups(&self) -> &[(GlyphCategory, Vec<GlyphId>)] {
        self.sorted.as_ref().map_or(&[], |(_, groups)| groups)
    }

    /// The tabs the font offers: Recent (always, so that no tab shifts when the first glyph is
    /// picked), the categories it has, then All.
    fn available(&self) -> Vec<Tab> {
        let mut tabs = vec![Tab::Recent];
        tabs.extend(self.groups().iter().map(|(kind, _)| Tab::Category(*kind)));
        tabs.push(Tab::All);
        tabs
    }

    /// The tab to show: the one kept if the font still offers it, else the one holding the
    /// brush glyph, else All. Kept from then on, so that picking a glyph never changes the tab.
    fn resolve(&mut self, available: &[Tab], font: &Font, brush: Option<GlyphId>) -> Tab {
        let kept = self.selected.filter(|tab| available.contains(tab));
        let tab = kept.unwrap_or_else(|| {
            let home = brush
                .and_then(|id| font.get(id))
                .map(|glyph| Tab::Category(category(glyph.ch())));
            home.filter(|tab| available.contains(tab))
                .unwrap_or(Tab::All)
        });
        self.selected = Some(tab);
        tab
    }

    /// The glyphs of a category, in the order the sheet shows them.
    fn group(&self, kind: GlyphCategory) -> &[GlyphId] {
        self.groups()
            .iter()
            .find(|(known, _)| *known == kind)
            .map_or(&[][..], |(_, ids)| ids)
    }

    /// How many glyphs `tab` holds, `recent` being how many were used lately.
    fn count(&self, tab: Tab, font: &Font, recent: usize) -> usize {
        match tab {
            Tab::Recent => recent,
            Tab::Category(kind) => self.group(kind).len(),
            Tab::All => font.glyphs().len(),
        }
    }
}

/// The glyph a category's tab shows, as its position in the font: the character that tells the
/// category best when the font has it there, else its first glyph with ink, else its first.
fn sample(kind: GlyphCategory, ids: &[GlyphId], font: &Font) -> Option<usize> {
    let telling = match kind {
        GlyphCategory::Letters => Some('A'),
        GlyphCategory::Digits => Some('1'),
        GlyphCategory::Punctuation => Some('?'),
        GlyphCategory::Math => Some('+'),
        GlyphCategory::Arrows => Some('→'),
        GlyphCategory::Lines => Some('┼'),
        GlyphCategory::Blocks => Some('█'),
        GlyphCategory::Geometric => Some('●'),
        GlyphCategory::Braille => Some('⠿'),
        GlyphCategory::Other | GlyphCategory::Mine => None,
    };
    let glyphs = || ids.iter().filter_map(|&id| font.get(id));
    let chosen = telling
        .and_then(|ch| glyphs().find(|glyph| glyph.ch() == Some(ch)))
        .or_else(|| glyphs().find(|glyph| glyph.bits().contains(&true)))
        .or_else(|| glyphs().next())?;
    font.glyph_index(chosen.id())
}

/// The row of tabs, always one row: each tab a glyph of its category drawn in the document's
/// font (a clock for Recent, a grid for All), named by its tooltip and to assistive technology.
/// Returns the tab shown, `tab` unless another was clicked.
fn tab_row(
    ui: &mut Ui,
    sheet: &mut GlyphSheet,
    font: &Font,
    tabs: &mut GlyphTabs,
    available: &[Tab],
    tab: Tab,
    recent: usize,
) -> Tab {
    let mut shown = tab;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        let count = available.len() as f32;
        let room = (ui.available_width() - GAP * (count - 1.0)) / count;
        let size = vec2(room.min(TAB_WIDTH).floor(), TAB_HEIGHT);
        for &candidate in available {
            let enabled = candidate != Tab::Recent || recent > 0;
            let response = tab_button(
                ui,
                sheet,
                font,
                tabs,
                candidate,
                candidate == tab,
                enabled,
                size,
            );
            let response = if enabled {
                let name = candidate.name();
                let count = tabs.count(candidate, font, recent);
                response.on_hover_text(FontsText::TabTip { name, count }.to_string())
            } else {
                response.on_hover_text(FontsText::TabRecentNone.to_string())
            };
            if response.clicked() {
                shown = candidate;
                tabs.selected = Some(candidate);
            }
        }
    });
    shown
}

/// One tab of `size`, framed like a glyph of the sheet: lit when shown, its glyph or icon inside.
#[allow(clippy::too_many_arguments)]
fn tab_button(
    ui: &mut Ui,
    sheet: &mut GlyphSheet,
    font: &Font,
    tabs: &GlyphTabs,
    tab: Tab,
    selected: bool,
    enabled: bool,
    size: Vec2,
) -> egui::Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let name = tab.name();
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, enabled, selected, &name));
    // A tab to assistive technology, so that a tab and a button of the same name (Blocks) are
    // told apart.
    ui.ctx().accesskit_node_builder(response.id, |node| {
        node.set_role(egui::accesskit::Role::Tab);
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let lit = selected || response.hovered() || response.has_focus();
        painter.rect_filled(rect, 3.0, if lit { theme::CARD2 } else { theme::CARD });
        if selected {
            painter.rect_stroke(rect, 3.0, (1.5, theme::BLUE), StrokeKind::Inside);
        }
        let ink = if !enabled {
            theme::LINE
        } else if selected {
            theme::TEXT
        } else {
            theme::DIM
        };
        let inside = rect.shrink(3.0);
        match tab {
            Tab::Recent => icons::paint(painter, inside, icons::Icon::Clock, ink),
            Tab::All => icons::paint(painter, inside, icons::Icon::Grid, ink),
            Tab::Category(kind) => {
                if let Some(index) = sample(kind, tabs.group(kind), font)
                    && let Some((texture, uv)) = sheet.glyph_texture(ui.ctx(), font, index)
                {
                    paint_atlas_glyph(ui, texture, font, uv, inside, ink);
                }
            }
        }
    }
    if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    }
}

/// What a tab shows: every glyph of the font, or some of them by id.
enum Listing<'a> {
    All,
    Ids(Cow<'a, [GlyphId]>),
}

impl Listing<'_> {
    fn len(&self, font: &Font) -> usize {
        match self {
            Self::All => font.glyphs().len(),
            Self::Ids(ids) => ids.len(),
        }
    }

    /// The position in the font of the `n`th glyph.
    fn index(&self, font: &Font, n: usize) -> Option<usize> {
        match self {
            Self::All => (n < font.glyphs().len()).then_some(n),
            Self::Ids(ids) => font.glyph_index(*ids.get(n)?),
        }
    }
}

/// A key that drives the sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavKey {
    Left,
    Right,
    Up,
    Down,
    Enter,
}

/// A highlight on the sheet moved by the keys, for a sheet driven from the keyboard. The item
/// numbers are those of the sheet: 0 is "No glyph", then the glyphs of the tab.
#[derive(Default)]
pub struct SheetNav {
    pending: Vec<NavKey>,
    at: Option<usize>,
    top_row: usize,
    scroll_to: bool,
}

impl SheetNav {
    /// The highlighted item, once a key has moved it.
    pub fn at(&self) -> Option<usize> {
        self.at
    }

    /// Queues a key for the next drawing of the sheet, which knows its columns.
    pub fn push(&mut self, key: NavKey) {
        self.pending.push(key);
    }

    /// Forgets the highlight: the next key starts from the glyph of the brush.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Runs the queued keys over a sheet of `count` items in `columns` columns, `rows_in_sight`
    /// of them showing, starting from item `start` when there is no highlight yet. Returns the
    /// item Enter chose, if it was pressed.
    fn apply(
        &mut self,
        start: usize,
        columns: usize,
        count: usize,
        rows_in_sight: usize,
    ) -> Option<usize> {
        let mut chosen = None;
        for key in std::mem::take(&mut self.pending) {
            let at = self.at.unwrap_or(start).min(count.saturating_sub(1));
            let wanted = match key {
                NavKey::Enter => {
                    chosen = Some(at);
                    self.at = Some(at);
                    break;
                }
                NavKey::Left => at.checked_sub(1),
                NavKey::Right => Some(at + 1),
                NavKey::Up => at.checked_sub(columns),
                NavKey::Down => Some(at + columns),
            };
            self.at = Some(wanted.filter(|&to| to < count).unwrap_or(at));
            let row = self.at.unwrap_or(0) / columns;
            if row < self.top_row {
                self.top_row = row;
            } else if row >= self.top_row + rows_in_sight {
                self.top_row = row + 1 - rows_in_sight;
            }
            self.scroll_to = true;
        }
        chosen
    }
}

/// The sheet under its tabs. A click on a glyph puts it on the brush; "No glyph" paints
/// backgrounds only. With `nav`, the keys move a highlight over the tiles and Enter puts the
/// highlighted one on the brush. Returns whether a glyph was double-clicked, which asks for it
/// to be opened in the glyph editor.
pub fn show(
    ui: &mut Ui,
    editor: &mut Editor,
    sheet: &mut GlyphSheet,
    tabs: &mut GlyphTabs,
    mut nav: Option<&mut SheetNav>,
    lead: impl FnOnce(&mut Ui),
) -> bool {
    let font = &editor.session.doc().font;
    sheet.sync(ui.ctx(), font);
    let cell = (font.cell_w(), font.cell_h());
    let ppp = ui.ctx().pixels_per_point();
    let key = (editor.font_mark(), cell);
    let steps = zoom_steps(cell, ppp);
    tabs.refresh(font);
    let recent = editor.session.recent_glyphs();
    let available = tabs.available();
    let current = editor.session.brush.glyph;
    // Recent can only be shown once a glyph was used.
    let usable: Vec<Tab> = available
        .iter()
        .copied()
        .filter(|tab| *tab != Tab::Recent || !recent.is_empty())
        .collect();
    let tab = tabs.resolve(&usable, font, current);
    let heading = FontsText::GlyphsHeading {
        tab: tab.name(),
        count: tabs.count(tab, font, recent.len()),
        width: font.cell_w(),
        height: font.cell_h(),
    }
    .to_string();
    let zoom = zoom_row(ui, lead, &heading, tabs.zoom(key, &steps), &steps);
    tabs.set_zoom(key, zoom);
    let tab = tab_row(ui, sheet, font, tabs, &available, tab, recent.len());
    let listing = match tab {
        Tab::All => Listing::All,
        Tab::Recent => Listing::Ids(Cow::Owned(recent)),
        Tab::Category(kind) => Listing::Ids(Cow::Borrowed(tabs.group(kind))),
    };
    let size = tile_side(cell, zoom, ppp);
    // `Some(None)` is a click on "No glyph".
    let mut chosen = None;
    let mut opened = false;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        // A font rarely fits the sheet: its bar stays drawn, so the glyphs below are never a
        // secret.
        theme::lane_scroll_bar(ui);
        // The bar takes its own lane: the columns fit beside it.
        let width = ui.available_width() - ui.spacing().scroll.allocated_width();
        let columns = ((width + GAP) / (size + GAP)).floor().max(1.0) as usize;
        let count = listing.len(font) + 1;
        let mut scroll_to = None;
        if let Some(nav) = nav.as_deref_mut() {
            let start = (0..listing.len(font))
                .find(|&n| {
                    listing
                        .index(font, n)
                        .is_some_and(|index| Some(font.glyphs()[index].id()) == current)
                })
                .map_or(0, |n| n + 1);
            let in_sight = (((ui.available_height() + GAP) / (size + GAP)).floor() as usize).max(1);
            if let Some(item) = nav.apply(start, columns, count, in_sight) {
                chosen = Some(match item.checked_sub(1) {
                    None => None,
                    Some(n) => listing
                        .index(font, n)
                        .map(|index| font.glyphs()[index].id()),
                });
            }
            if std::mem::take(&mut nav.scroll_to) {
                scroll_to = Some(nav.top_row as f32 * (size + GAP));
            }
        }
        let highlight = nav.as_deref().and_then(|nav| nav.at);
        // The sheet keeps its height when every row fits, so a new glyph never moves the
        // glyph editor below it.
        let mut area = egui::ScrollArea::vertical()
            .max_height(ui.available_height())
            .auto_shrink([true, false]);
        if let Some(offset) = scroll_to {
            area = area.vertical_scroll_offset(offset);
        }
        area.show_rows(ui, size, count.div_ceil(columns), |ui, rows| {
            for row in rows {
                ui.horizontal(|ui| {
                    for item in row * columns..((row + 1) * columns).min(count) {
                        ui.push_id(item, |ui| {
                            if item == 0 {
                                let (rect, response) = tile(
                                    ui,
                                    &FontsText::NoGlyph.to_string(),
                                    current.is_none(),
                                    size,
                                );
                                mark_highlight(ui, rect, highlight == Some(item));
                                let mark = rect.shrink(size * 0.25);
                                ui.painter().line_segment(
                                    [mark.left_bottom(), mark.right_top()],
                                    (1.5, theme::DIM),
                                );
                                if response
                                    .on_hover_text(FontsText::NoGlyphHint.to_string())
                                    .clicked()
                                {
                                    chosen = Some(None);
                                }
                            } else if let Some(index) = listing.index(font, item - 1) {
                                let id = font.glyphs()[index].id();
                                let texture = sheet.glyph_texture(ui.ctx(), font, index);
                                let fallback;
                                let (name, label) = if let Some(labels) = sheet.glyph_labels(index)
                                {
                                    labels
                                } else {
                                    fallback = (
                                        glyph_name(&font.glyphs()[index]),
                                        glyph_label(&font.glyphs()[index]),
                                    );
                                    &fallback
                                };
                                let (rect, response) = tile(ui, name, current == Some(id), size);
                                mark_highlight(ui, rect, highlight == Some(item));
                                if let Some((texture, uv)) = texture {
                                    paint_atlas_glyph(
                                        ui,
                                        texture,
                                        font,
                                        uv,
                                        rect.shrink(PAD),
                                        theme::TEXT,
                                    );
                                } else {
                                    ui.painter().text(
                                        rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        label,
                                        egui::FontId::monospace(11.0_f32.min(size * 0.8)),
                                        theme::TEXT,
                                    );
                                }
                                let response = response.on_hover_text(name);
                                if response.clicked() {
                                    chosen = Some(Some(id));
                                    opened |= response.double_clicked();
                                }
                            }
                        });
                    }
                });
            }
        });
    });
    if let Some(glyph) = chosen {
        editor.session.use_glyph(glyph);
    }
    opened
}

/// The heading of the sheet, with the zoom at the end of its row: smaller, the zoom, bigger.
/// Returns the zoom, changed by a click.
fn zoom_row(
    ui: &mut Ui,
    lead: impl FnOnce(&mut Ui),
    heading: &str,
    zoom: u32,
    steps: &RangeInclusive<u32>,
) -> u32 {
    let mut zoom = zoom;
    ui.horizontal(|ui| {
        // `lead` goes first on the line, like the Fonts button of the right column.
        lead(ui);
        ui.weak(heading);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            let bigger = FontsText::SheetZoomIn.to_string();
            let enabled = zoom < *steps.end();
            if icons::button_sized(
                ui,
                icons::Icon::ZoomIn,
                ZOOM_BUTTON,
                &bigger,
                &crate::shortcuts::tip(&bigger, &FontsText::WhatSheetZoomIn.show(), None),
                false,
                enabled,
            )
            .clicked()
            {
                zoom += 1;
            }
            // As wide as the widest zoom, so that the button left of it never moves.
            let labels: Vec<String> = steps.clone().map(|z| view::zoom_label(z as f32)).collect();
            widgets::steady_label(ui, &view::zoom_label(zoom as f32), &labels);
            let smaller = FontsText::SheetZoomOut.to_string();
            let enabled = zoom > *steps.start();
            if icons::button_sized(
                ui,
                icons::Icon::ZoomOut,
                ZOOM_BUTTON,
                &smaller,
                &crate::shortcuts::tip(&smaller, &FontsText::WhatSheetZoomOut.show(), None),
                false,
                enabled,
            )
            .clicked()
            {
                zoom -= 1;
            }
        });
    });
    zoom
}

/// A square button; the selected one gets the accent outline.
/// The outline of the tile the keys are on.
fn mark_highlight(ui: &Ui, rect: Rect, on: bool) {
    if on {
        let corner = (rect.width() * 0.1).min(3.0);
        ui.painter()
            .rect_stroke(rect, corner, (1.5, theme::TEXT), StrokeKind::Inside);
    }
}

fn tile(ui: &mut Ui, name: &str, selected: bool, size: f32) -> (Rect, egui::Response) {
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let fill = if selected || response.hovered() {
            theme::CARD2
        } else {
            theme::CARD
        };
        let corner = (size * 0.1).min(3.0);
        painter.rect_filled(rect, corner, fill);
        if selected {
            painter.rect_stroke(rect, corner, (1.5, theme::BLUE), StrokeKind::Inside);
        }
    }
    (rect, response.on_hover_cursor(CursorIcon::PointingHand))
}

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_io::default_font;

    #[test]
    fn the_categories_are_kept_for_the_same_glyphs_and_redone_for_other_ones() {
        let build = |extra: bool| {
            let mut font = Font::new(2, 2).unwrap();
            for ch in ['a', '1', '-'] {
                font.push(Some(ch), vec![true; 4]).unwrap();
            }
            if extra {
                font.push(Some('b'), vec![false; 4]).unwrap();
            }
            font
        };
        let font = build(false);
        let mut tabs = GlyphTabs::default();
        assert!(tabs.stale(&font), "nothing kept yet");
        tabs.refresh(&font);
        assert!(!tabs.stale(&font));
        // Same glyphs in other data, as after a stroke in the glyph editor.
        let rebuilt = build(false);
        assert!(!font.same_data(&rebuilt));
        assert!(
            !tabs.stale(&rebuilt),
            "the data changed, the glyphs did not"
        );
        assert!(tabs.stale(&build(true)), "a glyph was added");
    }

    #[test]
    fn a_glyph_is_drawn_in_whole_screen_pixels_and_shrunk_only_below_one() {
        let font = Font::new(8, 16).unwrap();
        // 8 x 16 points at 150 %: 12 x 24 screen pixels for 8 x 16, one each.
        assert_eq!(
            drawn_size(&font, vec2(8.0, 16.0), 1.5),
            vec2(8.0, 16.0) / 1.5
        );
        // 20 points tall at 125 %: 25 screen pixels for 16 rows, still one each.
        assert_eq!(drawn_size(&font, vec2(99.0, 20.0), 1.25), vec2(6.4, 12.8));
        // Room for two and a half: two.
        assert_eq!(drawn_size(&font, vec2(99.0, 40.0), 1.0), vec2(16.0, 32.0));
        // A box made for exactly three, as the float arithmetic hands it back, still gets three.
        let exact = vec2(8.0, 16.0) * 3.0 / 1.5;
        assert_eq!(drawn_size(&font, exact * 0.999_999, 1.5), exact);
        // Less than one screen pixel per glyph pixel: shrunk to fit.
        assert_eq!(drawn_size(&font, vec2(4.0, 8.0), 1.0), vec2(4.0, 8.0));
    }

    #[test]
    fn a_glyph_beyond_one_texture_is_still_painted() {
        let ctx = egui::Context::default();
        let mut font = Font::new(64, 64).unwrap();
        for _ in 0..600 {
            font.push(None, vec![true; 64 * 64]).unwrap();
        }
        let mut sheet = GlyphSheet::default();
        let output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.ctx().input_mut(|input| input.max_texture_side = 2048);
            paint_glyph(
                ui,
                &mut sheet,
                &font,
                GlyphId(599),
                Rect::from_min_size(pos2(10.0, 10.0), vec2(32.0, 32.0)),
                Color32::WHITE,
            );
        });
        let painted = output.shapes.iter().any(|shape| {
            matches!(&shape.shape, egui::Shape::Mesh(mesh) if mesh.texture_id != TextureId::default())
        });
        output.drop_without_applying_deltas();
        assert!(
            painted,
            "a valid glyph must remain visible when the complete font exceeds the device texture limit"
        );
        assert_eq!(sheet.pages.len(), 1, "unrequested pages stay unallocated");
    }

    #[test]
    fn a_cached_font_retries_when_texture_capacity_changes() {
        let ctx = egui::Context::default();
        let font = default_font();
        let mut sheet = GlyphSheet::default();
        ctx.input_mut(|input| input.max_texture_side = 4);
        assert!(sheet.glyph_texture(&ctx, &font, 0).is_none());
        ctx.input_mut(|input| input.max_texture_side = 64);
        assert!(
            sheet.glyph_texture(&ctx, &font, 0).is_some(),
            "a failed atlas must not remain cached after the device capacity changes"
        );
        assert_eq!(sheet.pages[&0].texture.as_ref().unwrap().size(), [64, 64]);
        ctx.input_mut(|input| input.max_texture_side = 32);
        assert!(sheet.glyph_texture(&ctx, &font, 0).is_some());
        assert_eq!(sheet.pages[&0].texture.as_ref().unwrap().size(), [32, 32]);
    }

    #[test]
    fn cached_atlases_follow_font_changes_but_reuse_unchanged_snapshots() {
        let ctx = egui::Context::default();
        let mut first = Font::new(1, 1).unwrap();
        first.insert(GlyphId(9), None, vec![true]).unwrap();
        let mut second = Font::new(1, 1).unwrap();
        second.insert(GlyphId(9), None, vec![false]).unwrap();
        let mut sheet = GlyphSheet::default();
        let first_texture = sheet.glyph_texture(&ctx, &first, 0).unwrap().0;
        assert_eq!(
            sheet.glyph_texture(&ctx, &first.clone(), 0).unwrap().0,
            first_texture
        );
        assert!(first.insert(GlyphId(9), None, vec![false]).is_err());
        assert_eq!(
            sheet.glyph_texture(&ctx, &first, 0).unwrap().0,
            first_texture
        );
        let second_texture = sheet.glyph_texture(&ctx, &second, 0).unwrap().0;
        assert_eq!(
            second_texture, first_texture,
            "single glyph changes update the existing texture"
        );
        second.insert(GlyphId(3), None, vec![true]).unwrap();
        assert_ne!(
            sheet.glyph_texture(&ctx, &second, 0).unwrap().0,
            second_texture
        );
    }

    #[test]
    fn atlas_pages_preserve_pixels_and_page_local_coordinates() {
        let mut font = Font::new(2, 1).unwrap();
        for index in 0..600 {
            font.push(None, vec![index == 256, index == 599]).unwrap();
        }
        let layout = AtlasLayout::new(&font, 64).unwrap();
        let second_page = atlas(&font, layout, 1).unwrap();
        assert_eq!((second_page.width, second_page.height), (32, 16));
        assert_eq!(&second_page.rgba[..8], &[255, 255, 255, 255, 0, 0, 0, 0]);
        assert_eq!(
            layout.uv(256),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(0.0625, 0.0625))
        );
        let final_page = atlas(&font, layout, 2).unwrap();
        // Glyph 599 is cell (7, 5) in page 2; its right pixel is lit.
        let pixel = (5 * 32 + 15) * 4;
        assert_eq!(&final_page.rgba[pixel..pixel + 4], &[255, 255, 255, 255]);
        assert!(final_page.rgba[pixel + 4..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn the_atlas_keeps_the_font_size() {
        let mut font = Font::new(8, 16).unwrap();
        font.push(None, vec![true; 8 * 16]).unwrap();
        let layout = AtlasLayout::new(&font, 2048).unwrap();
        let page = atlas(&font, layout, 0).unwrap();
        assert_eq!(page.width, layout.columns * 8);
        assert_eq!(page.height, layout.rows * 16);
    }

    #[test]
    fn bitmap_changes_reuse_other_pages_and_existing_labels() {
        let ctx = egui::Context::default();
        let mut original = Font::new(1, 1).unwrap();
        let mut edited = Font::new(1, 1).unwrap();
        for index in 0..600 {
            original.push(None, vec![false]).unwrap();
            edited.push(None, vec![index == 300]).unwrap();
        }
        let mut sheet = GlyphSheet::default();
        let unchanged = sheet.glyph_texture(&ctx, &original, 0).unwrap().0;
        let changed = sheet.glyph_texture(&ctx, &original, 300).unwrap().0;
        let labels = sheet.glyph_labels(300).unwrap().0.as_ptr();
        assert_eq!(sheet.glyph_texture(&ctx, &edited, 300).unwrap().0, changed);
        assert_eq!(sheet.glyph_texture(&ctx, &edited, 0).unwrap().0, unchanged);
        assert_eq!(sheet.glyph_labels(300).unwrap().0.as_ptr(), labels);
        assert_eq!(sheet.pages.len(), 2);
    }

    #[test]
    fn a_single_pixel_edit_only_uploads_the_changed_glyph() {
        let ctx = egui::Context::default();
        let mut original = Font::new(2, 1).unwrap();
        let mut edited = Font::new(2, 1).unwrap();
        for index in 0..300 {
            original.push(None, vec![false, false]).unwrap();
            edited.push(None, vec![false, index == 270]).unwrap();
        }
        let mut sheet = GlyphSheet::default();
        sheet.glyph_texture(&ctx, &original, 270).unwrap();
        ctx.tex_manager().write().take_delta().clear();
        sheet.glyph_texture(&ctx, &edited, 270).unwrap();
        let mut delta = ctx.tex_manager().write().take_delta();
        let uploads = delta
            .set
            .values()
            .flatten()
            .map(|image| (image.pos, image.image.size()))
            .collect::<Vec<_>>();
        delta.clear();
        assert_eq!(uploads, vec![(Some([28, 0]), [2, 1])]);
    }

    #[test]
    fn browsing_pages_releases_textures_that_are_no_longer_used() {
        let ctx = egui::Context::default();
        let mut font = Font::new(1, 1).unwrap();
        for _ in 0..2048 {
            font.push(None, vec![true]).unwrap();
        }
        let mut sheet = GlyphSheet::default();
        for index in (0..2048).step_by(256) {
            let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                assert!(sheet.glyph_texture(ui.ctx(), &font, index).is_some());
            });
            output.drop_without_applying_deltas();
            assert!(
                sheet.pages.len() <= 2,
                "scrolling must not retain every visited page"
            );
        }
    }

    #[test]
    fn the_sheet_zooms_out_to_the_smallest_readable_glyph() {
        // An 8-pixel glyph is readable as it is, on a screen of one pixel per point.
        assert_eq!(zoom_steps((8, 8), 1.0), 1..=8);
        // Twice as many pixels per point: twice its pixels, so that it keeps its size in points.
        assert_eq!(zoom_steps((8, 8), 2.0), 2..=16);
        // A tiny font is enlarged until it is readable; a tall one sets the smallest zoom.
        assert_eq!(zoom_steps((4, 6), 1.0), 2..=10);
        assert_eq!(zoom_steps((8, 16), 1.0), 1..=4);
        // A font larger than the largest glyph still offers its own size.
        assert_eq!(zoom_steps((64, 64), 1.0), 1..=1);
        assert_eq!(zoom_steps((1, 1), 1.25), 10..=80);
    }

    #[test]
    fn a_glyph_button_holds_its_glyph_at_the_zoom_and_its_room() {
        assert_eq!(tile_side((8, 8), 1, 1.0), 12.0);
        assert_eq!(tile_side((8, 16), 2, 1.0), 36.0);
        assert_eq!(tile_side((8, 8), 2, 2.0), 12.0);
        // Drawn in the button less its room, the glyph gets exactly the zoom asked.
        let font = default_font();
        for zoom in 1..=8 {
            let side = tile_side((font.cell_w(), font.cell_h()), zoom, 1.25) - 2.0 * PAD;
            let drawn = drawn_size(&font, vec2(side, side), 1.25);
            assert!((drawn.y * 1.25 - (font.cell_h() * zoom) as f32).abs() < 1e-3);
        }
    }

    #[test]
    fn the_zoom_is_kept_for_its_font_only() {
        let mark = crate::editor::Editor::blank(1, 1).unwrap().font_mark();
        let other = crate::editor::Editor::blank(1, 1).unwrap().font_mark();
        let steps = zoom_steps((8, 8), 1.0);
        let mut tabs = GlyphTabs::default();
        assert_eq!(tabs.zoom((mark, (8, 8)), &steps), 1);
        tabs.set_zoom((mark, (8, 8)), 3);
        assert_eq!(tabs.zoom((mark, (8, 8)), &steps), 3);
        // Another document, or another font applied, or the same mark on cells of another size.
        assert_eq!(tabs.zoom((other, (8, 8)), &steps), 1);
        assert_eq!(tabs.zoom((mark, (8, 16)), &zoom_steps((8, 16), 1.0)), 1);
        // A screen of more pixels per point keeps the zoom when it can.
        assert_eq!(tabs.zoom((mark, (8, 8)), &zoom_steps((8, 8), 2.0)), 3);
        assert_eq!(tabs.zoom((mark, (8, 8)), &(4..=16)), 4);
    }

    #[test]
    fn glyphs_are_named_by_their_character_or_their_id() {
        let mut font = Font::new(1, 1).unwrap();
        let letter = font.push(Some('a'), vec![true]).unwrap();
        let shape = font.push(None, vec![true]).unwrap();
        assert_eq!(glyph_name(font.get(letter).unwrap()), "Glyph a");
        assert_eq!(
            glyph_name(font.get(shape).unwrap()),
            format!("Glyph #{}", shape.0)
        );
    }
}
