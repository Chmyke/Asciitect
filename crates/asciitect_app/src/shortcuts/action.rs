//! Everything a button or a key can ask the window to do: the actions, their stable ids, groups,
//! icons, names and the keys they come with.

use asciitect_core::{RectShape, SelectShape, TextShape, Tool, Turn};
use asciitect_text::{LayerText, ShortcutText, ToolText};
use eframe::egui::Key;

use super::binding::{Binding, character, ctrl, ctrl_shift, digit, plain, shift};
use super::{Keyboard, table};
use crate::icons::Icon;

/// The section of the shortcut window and editor an action stands in, in their order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Tools,
    GlyphColor,
    DrawWithKeys,
    Selection,
    Animation,
    FileEdit,
    View,
}

impl Group {
    pub const ALL: [Group; 7] = [
        Self::Tools,
        Self::GlyphColor,
        Self::DrawWithKeys,
        Self::Selection,
        Self::Animation,
        Self::FileEdit,
        Self::View,
    ];

    /// The title of the section, in the current language.
    pub fn label(self) -> String {
        match self {
            Self::Tools => ShortcutText::GroupTools,
            Self::GlyphColor => ShortcutText::GroupGlyphColor,
            Self::DrawWithKeys => ShortcutText::GroupDrawWithKeys,
            Self::Selection => ShortcutText::GroupSelection,
            Self::Animation => ShortcutText::GroupAnimation,
            Self::FileEdit => ShortcutText::GroupFileEdit,
            Self::View => ShortcutText::GroupView,
        }
        .to_string()
    }
}

/// Everything a button or a key can ask the window to do. The order of the variants is the
/// order of `Action::ALL` (the window and the editor list them so) and the index in the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Pencil,
    Eraser,
    Rect,
    BoxTool,
    Ellipse,
    Fill,
    Gradient,
    Picker,
    Select,
    Lasso,
    Wand,
    Text,
    BigLetters,
    BigPixels,
    ReferenceTool,
    MoveLayerTool,
    ScreenPicker,
    PickGlyph,
    GlyphWindow,
    GlyphColor1,
    GlyphColor2,
    GlyphColor3,
    GlyphColor4,
    GlyphColor5,
    GlyphColor6,
    GlyphColor7,
    GlyphColor8,
    GlyphColor9,
    BackgroundColor1,
    BackgroundColor2,
    BackgroundColor3,
    BackgroundColor4,
    BackgroundColor5,
    BackgroundColor6,
    BackgroundColor7,
    BackgroundColor8,
    BackgroundColor9,
    NoBackground,
    PreviousColor,
    NextColor,
    SwapColors,
    ColorToGlyph,
    ColorToBackground,
    ResetColors,
    WriteGlyph,
    WriteColor,
    WriteBackground,
    SmallerBrush,
    LargerBrush,
    CursorLeft,
    CursorRight,
    CursorUp,
    CursorDown,
    PressRelease,
    SelectAll,
    Deselect,
    Delete,
    Cut,
    Copy,
    Paste,
    FlipHorizontal,
    FlipVertical,
    RotateRight,
    RotateLeft,
    /// Brings back the last selection dropped.
    Reselect,
    /// Selects what the selection leaves out.
    InvertSelection,
    /// Paints the brush over the selection.
    FillSelection,
    /// Copies the selection to a new layer.
    LayerViaCopy,
    /// Moves the selection to a new layer.
    LayerViaCut,
    /// Opens the menu of the selection.
    SelectionMenu,
    PreviousFrame,
    NextFrame,
    FirstFrame,
    LastFrame,
    PlayPause,
    LoopPlayback,
    NewFrame,
    DuplicateFrame,
    DeleteFrame,
    MoveFrameLeft,
    MoveFrameRight,
    NewLayer,
    DeleteLayer,
    MoveLayerUp,
    MoveLayerDown,
    LayerAbove,
    LayerBelow,
    OnionSkin,
    /// Opens the timeline, or folds it to the layers.
    ToggleTimeline,
    New,
    Open,
    Save,
    SaveAs,
    Export,
    Undo,
    Redo,
    ZoomIn,
    ZoomOut,
    ZoomFit,
    ToggleGrid,
    Transparency,
    ToggleReference,
    ReferencePanel,
    Fonts,
    Filters,
    /// Opens the help menu.
    Help,
    Settings,
    // The entries of the help menu: each one an action, so a key can reach it directly.
    Shortcuts,
    WhatsNew,
    Website,
    About,
    CustomizeShortcuts,
}

impl Action {
    pub const ALL: [Action; 112] = [
        Self::Pencil,
        Self::Eraser,
        Self::Rect,
        Self::BoxTool,
        Self::Ellipse,
        Self::Fill,
        Self::Gradient,
        Self::Picker,
        Self::Select,
        Self::Lasso,
        Self::Wand,
        Self::Text,
        Self::BigLetters,
        Self::BigPixels,
        Self::ReferenceTool,
        Self::MoveLayerTool,
        Self::ScreenPicker,
        Self::PickGlyph,
        Self::GlyphWindow,
        Self::GlyphColor1,
        Self::GlyphColor2,
        Self::GlyphColor3,
        Self::GlyphColor4,
        Self::GlyphColor5,
        Self::GlyphColor6,
        Self::GlyphColor7,
        Self::GlyphColor8,
        Self::GlyphColor9,
        Self::BackgroundColor1,
        Self::BackgroundColor2,
        Self::BackgroundColor3,
        Self::BackgroundColor4,
        Self::BackgroundColor5,
        Self::BackgroundColor6,
        Self::BackgroundColor7,
        Self::BackgroundColor8,
        Self::BackgroundColor9,
        Self::NoBackground,
        Self::PreviousColor,
        Self::NextColor,
        Self::SwapColors,
        Self::ColorToGlyph,
        Self::ColorToBackground,
        Self::ResetColors,
        Self::WriteGlyph,
        Self::WriteColor,
        Self::WriteBackground,
        Self::SmallerBrush,
        Self::LargerBrush,
        Self::CursorLeft,
        Self::CursorRight,
        Self::CursorUp,
        Self::CursorDown,
        Self::PressRelease,
        Self::SelectAll,
        Self::Deselect,
        Self::Delete,
        Self::Cut,
        Self::Copy,
        Self::Paste,
        Self::FlipHorizontal,
        Self::FlipVertical,
        Self::RotateRight,
        Self::RotateLeft,
        Self::Reselect,
        Self::InvertSelection,
        Self::FillSelection,
        Self::LayerViaCopy,
        Self::LayerViaCut,
        Self::SelectionMenu,
        Self::PreviousFrame,
        Self::NextFrame,
        Self::FirstFrame,
        Self::LastFrame,
        Self::PlayPause,
        Self::LoopPlayback,
        Self::NewFrame,
        Self::DuplicateFrame,
        Self::DeleteFrame,
        Self::MoveFrameLeft,
        Self::MoveFrameRight,
        Self::NewLayer,
        Self::DeleteLayer,
        Self::MoveLayerUp,
        Self::MoveLayerDown,
        Self::LayerAbove,
        Self::LayerBelow,
        Self::OnionSkin,
        Self::ToggleTimeline,
        Self::New,
        Self::Open,
        Self::Save,
        Self::SaveAs,
        Self::Export,
        Self::Undo,
        Self::Redo,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::ZoomFit,
        Self::ToggleGrid,
        Self::Transparency,
        Self::ToggleReference,
        Self::ReferencePanel,
        Self::Fonts,
        Self::Filters,
        Self::Help,
        Self::Settings,
        Self::Shortcuts,
        Self::WhatsNew,
        Self::Website,
        Self::About,
        Self::CustomizeShortcuts,
    ];

    /// Glyph color 1 to 9 of the palette, in order.
    pub const GLYPH_COLORS: [Action; 9] = [
        Self::GlyphColor1,
        Self::GlyphColor2,
        Self::GlyphColor3,
        Self::GlyphColor4,
        Self::GlyphColor5,
        Self::GlyphColor6,
        Self::GlyphColor7,
        Self::GlyphColor8,
        Self::GlyphColor9,
    ];

    /// Background color 1 to 9 of the palette, in order.
    pub const BACKGROUND_COLORS: [Action; 9] = [
        Self::BackgroundColor1,
        Self::BackgroundColor2,
        Self::BackgroundColor3,
        Self::BackgroundColor4,
        Self::BackgroundColor5,
        Self::BackgroundColor6,
        Self::BackgroundColor7,
        Self::BackgroundColor8,
        Self::BackgroundColor9,
    ];

    /// The stable name the preferences file knows the action by: independent of the order of
    /// the table, never changed once released.
    pub const fn id(self) -> &'static str {
        match self {
            Self::Pencil => "pencil",                          // text-ok
            Self::Eraser => "eraser",                          // text-ok
            Self::Rect => "rect",                              // text-ok
            Self::BoxTool => "box",                            // text-ok
            Self::Ellipse => "ellipse",                        // text-ok
            Self::Fill => "fill",                              // text-ok
            Self::Gradient => "gradient",                      // text-ok
            Self::Picker => "picker",                          // text-ok
            Self::Select => "select",                          // text-ok
            Self::Lasso => "lasso",                            // text-ok
            Self::Wand => "wand",                              // text-ok
            Self::Text => "text",                              // text-ok
            Self::BigLetters => "big-letters",                 // text-ok
            Self::BigPixels => "big-pixels",                   // text-ok
            Self::ReferenceTool => "reference-tool",           // text-ok
            Self::MoveLayerTool => "move-layer-tool",          // text-ok
            Self::PickGlyph => "pick-glyph",                   // text-ok
            Self::GlyphWindow => "glyph-window",               // text-ok
            Self::GlyphColor1 => "glyph-color-1",              // text-ok
            Self::GlyphColor2 => "glyph-color-2",              // text-ok
            Self::GlyphColor3 => "glyph-color-3",              // text-ok
            Self::GlyphColor4 => "glyph-color-4",              // text-ok
            Self::GlyphColor5 => "glyph-color-5",              // text-ok
            Self::GlyphColor6 => "glyph-color-6",              // text-ok
            Self::GlyphColor7 => "glyph-color-7",              // text-ok
            Self::GlyphColor8 => "glyph-color-8",              // text-ok
            Self::GlyphColor9 => "glyph-color-9",              // text-ok
            Self::BackgroundColor1 => "background-color-1",    // text-ok
            Self::BackgroundColor2 => "background-color-2",    // text-ok
            Self::BackgroundColor3 => "background-color-3",    // text-ok
            Self::BackgroundColor4 => "background-color-4",    // text-ok
            Self::BackgroundColor5 => "background-color-5",    // text-ok
            Self::BackgroundColor6 => "background-color-6",    // text-ok
            Self::BackgroundColor7 => "background-color-7",    // text-ok
            Self::BackgroundColor8 => "background-color-8",    // text-ok
            Self::BackgroundColor9 => "background-color-9",    // text-ok
            Self::NoBackground => "no-background",             // text-ok
            Self::PreviousColor => "previous-color",           // text-ok
            Self::NextColor => "next-color",                   // text-ok
            Self::SwapColors => "swap-colors",                 // text-ok
            Self::ScreenPicker => "screen-picker",             // text-ok
            Self::ColorToGlyph => "color-to-glyph",            // text-ok
            Self::ColorToBackground => "color-to-background",  // text-ok
            Self::ResetColors => "reset-colors",               // text-ok
            Self::WriteGlyph => "write-glyph",                 // text-ok
            Self::WriteColor => "write-color",                 // text-ok
            Self::WriteBackground => "write-background",       // text-ok
            Self::SmallerBrush => "smaller-brush",             // text-ok
            Self::LargerBrush => "larger-brush",               // text-ok
            Self::CursorLeft => "cursor-left",                 // text-ok
            Self::CursorRight => "cursor-right",               // text-ok
            Self::CursorUp => "cursor-up",                     // text-ok
            Self::CursorDown => "cursor-down",                 // text-ok
            Self::PressRelease => "press-release",             // text-ok
            Self::SelectAll => "select-all",                   // text-ok
            Self::Deselect => "deselect",                      // text-ok
            Self::Delete => "delete",                          // text-ok
            Self::Cut => "cut",                                // text-ok
            Self::Copy => "copy",                              // text-ok
            Self::Paste => "paste",                            // text-ok
            Self::FlipHorizontal => "flip-horizontal",         // text-ok
            Self::FlipVertical => "flip-vertical",             // text-ok
            Self::RotateRight => "rotate-right",               // text-ok
            Self::RotateLeft => "rotate-left",                 // text-ok
            Self::Reselect => "reselect",                      // text-ok
            Self::InvertSelection => "invert-selection",       // text-ok
            Self::FillSelection => "fill-selection",           // text-ok
            Self::LayerViaCopy => "layer-via-copy",            // text-ok
            Self::LayerViaCut => "layer-via-cut",              // text-ok
            Self::SelectionMenu => "selection-menu",           // text-ok
            Self::PreviousFrame => "previous-frame",           // text-ok
            Self::NextFrame => "next-frame",                   // text-ok
            Self::FirstFrame => "first-frame",                 // text-ok
            Self::LastFrame => "last-frame",                   // text-ok
            Self::PlayPause => "play-pause",                   // text-ok
            Self::LoopPlayback => "loop-playback",             // text-ok
            Self::NewFrame => "new-frame",                     // text-ok
            Self::DuplicateFrame => "duplicate-frame",         // text-ok
            Self::DeleteFrame => "delete-frame",               // text-ok
            Self::MoveFrameLeft => "move-frame-left",          // text-ok
            Self::MoveFrameRight => "move-frame-right",        // text-ok
            Self::NewLayer => "new-layer",                     // text-ok
            Self::DeleteLayer => "delete-layer",               // text-ok
            Self::MoveLayerUp => "move-layer-up",              // text-ok
            Self::MoveLayerDown => "move-layer-down",          // text-ok
            Self::LayerAbove => "layer-above",                 // text-ok
            Self::LayerBelow => "layer-below",                 // text-ok
            Self::OnionSkin => "onion-skin",                   // text-ok
            Self::New => "new",                                // text-ok
            Self::Open => "open",                              // text-ok
            Self::Save => "save",                              // text-ok
            Self::SaveAs => "save-as",                         // text-ok
            Self::Export => "export",                          // text-ok
            Self::Undo => "undo",                              // text-ok
            Self::Redo => "redo",                              // text-ok
            Self::ZoomIn => "zoom-in",                         // text-ok
            Self::ZoomOut => "zoom-out",                       // text-ok
            Self::ZoomFit => "zoom-fit",                       // text-ok
            Self::ToggleGrid => "toggle-grid",                 // text-ok
            Self::Transparency => "transparency",              // text-ok
            Self::ToggleReference => "toggle-reference",       // text-ok
            Self::ReferencePanel => "reference-panel",         // text-ok
            Self::Fonts => "fonts",                            // text-ok
            Self::Filters => "filters",                        // text-ok
            Self::Help => "help",                              // text-ok
            Self::Settings => "settings",                      // text-ok
            Self::Shortcuts => "shortcuts",                    // text-ok
            Self::WhatsNew => "whats-new",                     // text-ok
            Self::Website => "website",                        // text-ok
            Self::About => "about",                            // text-ok
            Self::CustomizeShortcuts => "customize-shortcuts", // text-ok
            Self::ToggleTimeline => "toggle-timeline",         // text-ok
        }
    }

    /// The action a stored id names, if any.
    pub fn of_id(id: &str) -> Option<Action> {
        Self::ALL.into_iter().find(|action| action.id() == id)
    }

    /// The section of the window and of the editor the action stands in.
    pub const fn group(self) -> Group {
        match self {
            Self::Pencil
            | Self::Eraser
            | Self::Rect
            | Self::BoxTool
            | Self::Ellipse
            | Self::Fill
            | Self::Gradient
            | Self::Picker
            | Self::Select
            | Self::Lasso
            | Self::Wand
            | Self::Text
            | Self::BigLetters
            | Self::BigPixels
            | Self::ReferenceTool
            | Self::ScreenPicker
            | Self::MoveLayerTool => Group::Tools,
            Self::PickGlyph
            | Self::GlyphWindow
            | Self::GlyphColor1
            | Self::GlyphColor2
            | Self::GlyphColor3
            | Self::GlyphColor4
            | Self::GlyphColor5
            | Self::GlyphColor6
            | Self::GlyphColor7
            | Self::GlyphColor8
            | Self::GlyphColor9
            | Self::BackgroundColor1
            | Self::BackgroundColor2
            | Self::BackgroundColor3
            | Self::BackgroundColor4
            | Self::BackgroundColor5
            | Self::BackgroundColor6
            | Self::BackgroundColor7
            | Self::BackgroundColor8
            | Self::BackgroundColor9
            | Self::NoBackground
            | Self::PreviousColor
            | Self::NextColor
            | Self::SwapColors
            | Self::ColorToGlyph
            | Self::ColorToBackground
            | Self::ResetColors
            | Self::WriteGlyph
            | Self::WriteColor
            | Self::WriteBackground
            | Self::SmallerBrush
            | Self::LargerBrush => Group::GlyphColor,
            Self::CursorLeft
            | Self::CursorRight
            | Self::CursorUp
            | Self::CursorDown
            | Self::PressRelease => Group::DrawWithKeys,
            Self::SelectAll
            | Self::Deselect
            | Self::Delete
            | Self::Cut
            | Self::Copy
            | Self::Paste
            | Self::FlipHorizontal
            | Self::FlipVertical
            | Self::RotateRight
            | Self::RotateLeft
            | Self::Reselect
            | Self::InvertSelection
            | Self::FillSelection
            | Self::LayerViaCopy
            | Self::LayerViaCut
            | Self::SelectionMenu => Group::Selection,
            Self::PreviousFrame
            | Self::NextFrame
            | Self::FirstFrame
            | Self::LastFrame
            | Self::PlayPause
            | Self::LoopPlayback
            | Self::NewFrame
            | Self::DuplicateFrame
            | Self::DeleteFrame
            | Self::MoveFrameLeft
            | Self::MoveFrameRight
            | Self::NewLayer
            | Self::DeleteLayer
            | Self::MoveLayerUp
            | Self::MoveLayerDown
            | Self::LayerAbove
            | Self::LayerBelow
            | Self::OnionSkin
            | Self::ToggleTimeline => Group::Animation,
            Self::New
            | Self::Open
            | Self::Save
            | Self::SaveAs
            | Self::Export
            | Self::Undo
            | Self::Redo => Group::FileEdit,
            Self::ZoomIn
            | Self::ZoomOut
            | Self::ZoomFit
            | Self::ToggleGrid
            | Self::Transparency
            | Self::ToggleReference
            | Self::ReferencePanel
            | Self::Fonts
            | Self::Filters
            | Self::Help
            | Self::Settings
            | Self::Shortcuts
            | Self::WhatsNew
            | Self::Website
            | Self::About
            | Self::CustomizeShortcuts => Group::View,
        }
    }

    /// The icon of the action, for the actions that have one.
    pub const fn icon(self) -> Option<Icon> {
        match self {
            Self::Pencil => Some(Icon::Pencil),
            Self::Eraser => Some(Icon::Eraser),
            Self::Rect => Some(Icon::Rect),
            Self::BoxTool => Some(Icon::Box),
            Self::Ellipse => Some(Icon::Ellipse),
            Self::Fill => Some(Icon::Fill),
            Self::Gradient => Some(Icon::Gradient),
            Self::Picker => Some(Icon::Picker),
            Self::Select => Some(Icon::Select),
            Self::Lasso => Some(Icon::Lasso),
            Self::Wand => Some(Icon::Wand),
            Self::Text => Some(Icon::Text),
            Self::BigLetters => Some(Icon::BigLetters),
            Self::BigPixels => Some(Icon::BigPixels),
            Self::ReferenceTool => Some(Icon::Reference),
            Self::MoveLayerTool => Some(Icon::MoveTool),
            Self::SwapColors => Some(Icon::Swap),
            Self::ScreenPicker => Some(Icon::Picker),
            Self::ResetColors => Some(Icon::Reset),
            Self::Paste => Some(Icon::Paste),
            Self::FlipHorizontal => Some(Icon::FlipHorizontal),
            Self::FlipVertical => Some(Icon::FlipVertical),
            Self::RotateRight => Some(Icon::RotateRight),
            Self::RotateLeft => Some(Icon::RotateLeft),
            Self::PreviousFrame => Some(Icon::PreviousFrame),
            Self::NextFrame => Some(Icon::NextFrame),
            Self::FirstFrame => Some(Icon::FirstFrame),
            Self::LastFrame => Some(Icon::LastFrame),
            Self::PlayPause => Some(Icon::Play),
            Self::LoopPlayback => Some(Icon::Loop),
            Self::NewFrame => Some(Icon::AddFrame),
            Self::DuplicateFrame => Some(Icon::DuplicateFrame),
            Self::DeleteFrame => Some(Icon::Trash),
            Self::MoveFrameLeft => Some(Icon::MoveFrameLeft),
            Self::MoveFrameRight => Some(Icon::MoveFrameRight),
            Self::NewLayer => Some(Icon::AddLayer),
            Self::DeleteLayer => Some(Icon::Trash),
            Self::MoveLayerUp => Some(Icon::MoveLayerUp),
            Self::MoveLayerDown => Some(Icon::MoveLayerDown),
            Self::OnionSkin => Some(Icon::Onion),
            Self::New => Some(Icon::New),
            Self::Open => Some(Icon::Open),
            Self::Save => Some(Icon::Save),
            Self::SaveAs => Some(Icon::Save),
            Self::Export => Some(Icon::Export),
            Self::Undo => Some(Icon::Undo),
            Self::Redo => Some(Icon::Redo),
            Self::ZoomIn => Some(Icon::ZoomIn),
            Self::ZoomOut => Some(Icon::ZoomOut),
            Self::ToggleGrid => Some(Icon::Grid),
            Self::Transparency => Some(Icon::Checker),
            Self::ReferencePanel => Some(Icon::Reference),
            Self::Fonts => Some(Icon::Fonts),
            Self::Filters => Some(Icon::Filters),
            Self::Settings => Some(Icon::Settings),
            _ => None,
        }
    }

    /// The name shown in tooltips; buttons are found by it in tests.
    pub fn label(self) -> String {
        let name = match self {
            Self::Pencil => ShortcutText::ActionPencil,
            Self::Eraser => ShortcutText::ActionEraser,
            Self::Rect => ShortcutText::ActionRect,
            Self::BoxTool => ShortcutText::ActionBox,
            Self::Ellipse => ShortcutText::ActionEllipse,
            Self::Fill => ShortcutText::ActionFill,
            Self::Gradient => ShortcutText::ActionGradient,
            Self::Picker => ShortcutText::ActionPicker,
            Self::Select => ShortcutText::ActionSelect,
            Self::Lasso => ShortcutText::ActionLasso,
            Self::Wand => ShortcutText::ActionWand,
            Self::Text => ShortcutText::ActionText,
            Self::BigLetters => ShortcutText::ActionBigLetters,
            Self::BigPixels => ShortcutText::ActionBigPixels,
            Self::ReferenceTool => ShortcutText::ActionReferenceTool,
            Self::MoveLayerTool => return LayerText::ToolMoveLayer.to_string(),
            Self::PickGlyph => ShortcutText::ActionPickGlyph,
            Self::GlyphWindow => ShortcutText::ActionGlyphWindow,
            Self::GlyphColor1 => ShortcutText::ActionGlyphColor { n: 1 },
            Self::GlyphColor2 => ShortcutText::ActionGlyphColor { n: 2 },
            Self::GlyphColor3 => ShortcutText::ActionGlyphColor { n: 3 },
            Self::GlyphColor4 => ShortcutText::ActionGlyphColor { n: 4 },
            Self::GlyphColor5 => ShortcutText::ActionGlyphColor { n: 5 },
            Self::GlyphColor6 => ShortcutText::ActionGlyphColor { n: 6 },
            Self::GlyphColor7 => ShortcutText::ActionGlyphColor { n: 7 },
            Self::GlyphColor8 => ShortcutText::ActionGlyphColor { n: 8 },
            Self::GlyphColor9 => ShortcutText::ActionGlyphColor { n: 9 },
            Self::BackgroundColor1 => ShortcutText::ActionBackgroundColor { n: 1 },
            Self::BackgroundColor2 => ShortcutText::ActionBackgroundColor { n: 2 },
            Self::BackgroundColor3 => ShortcutText::ActionBackgroundColor { n: 3 },
            Self::BackgroundColor4 => ShortcutText::ActionBackgroundColor { n: 4 },
            Self::BackgroundColor5 => ShortcutText::ActionBackgroundColor { n: 5 },
            Self::BackgroundColor6 => ShortcutText::ActionBackgroundColor { n: 6 },
            Self::BackgroundColor7 => ShortcutText::ActionBackgroundColor { n: 7 },
            Self::BackgroundColor8 => ShortcutText::ActionBackgroundColor { n: 8 },
            Self::BackgroundColor9 => ShortcutText::ActionBackgroundColor { n: 9 },
            Self::NoBackground => ShortcutText::ActionNoBackground,
            Self::PreviousColor => ShortcutText::ActionPreviousColor,
            Self::NextColor => ShortcutText::ActionNextColor,
            Self::SwapColors => ShortcutText::ActionSwapColors,
            Self::ScreenPicker => ShortcutText::ActionScreenPicker,
            Self::ColorToGlyph => ShortcutText::ActionColorToGlyph,
            Self::ColorToBackground => ShortcutText::ActionColorToBackground,
            Self::ResetColors => ShortcutText::ActionResetColors,
            Self::WriteGlyph => ShortcutText::ActionWriteGlyph,
            Self::WriteColor => ShortcutText::ActionWriteColor,
            Self::WriteBackground => ShortcutText::ActionWriteBackground,
            Self::SmallerBrush => return ToolText::BrushSmaller.to_string(),
            Self::LargerBrush => return ToolText::BrushLarger.to_string(),
            Self::CursorLeft => ShortcutText::ActionCursorLeft,
            Self::CursorRight => ShortcutText::ActionCursorRight,
            Self::CursorUp => ShortcutText::ActionCursorUp,
            Self::CursorDown => ShortcutText::ActionCursorDown,
            Self::PressRelease => ShortcutText::ActionPressRelease,
            Self::SelectAll => ShortcutText::ActionSelectAll,
            Self::Deselect => ShortcutText::ActionDeselect,
            Self::Delete => ShortcutText::ActionDelete,
            Self::Cut => ShortcutText::ActionCut,
            Self::Copy => ShortcutText::ActionCopy,
            Self::Paste => ShortcutText::ActionPaste,
            Self::FlipHorizontal => ShortcutText::ActionFlipHorizontal,
            Self::FlipVertical => ShortcutText::ActionFlipVertical,
            Self::RotateRight => ShortcutText::ActionRotateRight,
            Self::RotateLeft => ShortcutText::ActionRotateLeft,
            Self::Reselect => ShortcutText::ActionReselect,
            Self::InvertSelection => ShortcutText::ActionInvertSelection,
            Self::FillSelection => ShortcutText::ActionFillSelection,
            Self::LayerViaCopy => ShortcutText::ActionLayerViaCopy,
            Self::LayerViaCut => ShortcutText::ActionLayerViaCut,
            Self::SelectionMenu => ShortcutText::ActionSelectionMenu,
            Self::PreviousFrame => ShortcutText::ActionPreviousFrame,
            Self::NextFrame => ShortcutText::ActionNextFrame,
            Self::FirstFrame => ShortcutText::ActionFirstFrame,
            Self::LastFrame => ShortcutText::ActionLastFrame,
            Self::PlayPause => ShortcutText::ActionPlayPause,
            Self::LoopPlayback => ShortcutText::ActionLoopPlayback,
            Self::NewFrame => ShortcutText::ActionAddFrame,
            Self::DuplicateFrame => ShortcutText::ActionDuplicateFrame,
            Self::DeleteFrame => ShortcutText::ActionDeleteFrame,
            Self::MoveFrameLeft => ShortcutText::ActionMoveFrameLeft,
            Self::MoveFrameRight => ShortcutText::ActionMoveFrameRight,
            Self::NewLayer => ShortcutText::ActionAddLayer,
            Self::DeleteLayer => ShortcutText::ActionDeleteLayer,
            Self::MoveLayerUp => ShortcutText::ActionMoveLayerUp,
            Self::MoveLayerDown => ShortcutText::ActionMoveLayerDown,
            Self::LayerAbove => ShortcutText::ActionLayerAbove,
            Self::LayerBelow => ShortcutText::ActionLayerBelow,
            Self::OnionSkin => ShortcutText::ActionOnionSkin,
            Self::New => ShortcutText::ActionNew,
            Self::Open => ShortcutText::ActionOpen,
            Self::Save => ShortcutText::ActionSave,
            Self::SaveAs => ShortcutText::ActionSaveAs,
            Self::Export => ShortcutText::ActionExport,
            Self::Undo => ShortcutText::ActionUndo,
            Self::Redo => ShortcutText::ActionRedo,
            Self::ZoomIn => ShortcutText::ActionZoomIn,
            Self::ZoomOut => ShortcutText::ActionZoomOut,
            Self::ZoomFit => ShortcutText::ActionZoomFit,
            Self::ToggleGrid => ShortcutText::ActionGrid,
            Self::Transparency => ShortcutText::ActionTransparency,
            Self::ToggleReference => ShortcutText::ActionToggleReference,
            Self::ReferencePanel => ShortcutText::ActionReferencePanel,
            Self::Fonts => ShortcutText::ActionFonts,
            Self::Filters => ShortcutText::ActionFilters,
            Self::Help => ShortcutText::ActionHelp,
            Self::Settings => ShortcutText::ActionSettings,
            Self::Shortcuts => ShortcutText::ActionShortcuts,
            Self::WhatsNew => ShortcutText::ActionWhatsNew,
            Self::Website => ShortcutText::ActionWebsite,
            Self::About => ShortcutText::ActionAbout,
            Self::CustomizeShortcuts => ShortcutText::ActionCustomizeShortcuts,
            Self::ToggleTimeline => ShortcutText::ActionToggleTimeline,
        };
        name.to_string()
    }

    /// What the action does, as a tooltip says it after the name.
    pub fn what(self) -> String {
        match self {
            Self::Pencil => ShortcutText::WhatPencil,
            Self::Eraser => ShortcutText::WhatEraser,
            Self::Rect => ShortcutText::WhatRect,
            Self::BoxTool => ShortcutText::WhatBoxTool,
            Self::Ellipse => ShortcutText::WhatEllipse,
            Self::Fill => ShortcutText::WhatFill,
            Self::Gradient => ShortcutText::WhatGradient,
            Self::Picker => ShortcutText::WhatPicker,
            Self::Select => ShortcutText::WhatSelect,
            Self::Lasso => ShortcutText::WhatLasso,
            Self::Wand => ShortcutText::WhatWand,
            Self::Text => ShortcutText::WhatText,
            Self::BigLetters => ShortcutText::WhatBigLetters,
            Self::BigPixels => ShortcutText::WhatBigPixels,
            Self::ReferenceTool => ShortcutText::WhatReferenceTool,
            Self::MoveLayerTool => ShortcutText::WhatMoveLayerTool,
            Self::PickGlyph => ShortcutText::WhatPickGlyph,
            Self::GlyphWindow => ShortcutText::WhatGlyphWindow,
            Self::GlyphColor1 => ShortcutText::WhatGlyphColor { n: 1 },
            Self::GlyphColor2 => ShortcutText::WhatGlyphColor { n: 2 },
            Self::GlyphColor3 => ShortcutText::WhatGlyphColor { n: 3 },
            Self::GlyphColor4 => ShortcutText::WhatGlyphColor { n: 4 },
            Self::GlyphColor5 => ShortcutText::WhatGlyphColor { n: 5 },
            Self::GlyphColor6 => ShortcutText::WhatGlyphColor { n: 6 },
            Self::GlyphColor7 => ShortcutText::WhatGlyphColor { n: 7 },
            Self::GlyphColor8 => ShortcutText::WhatGlyphColor { n: 8 },
            Self::GlyphColor9 => ShortcutText::WhatGlyphColor { n: 9 },
            Self::BackgroundColor1 => ShortcutText::WhatBackgroundColor { n: 1 },
            Self::BackgroundColor2 => ShortcutText::WhatBackgroundColor { n: 2 },
            Self::BackgroundColor3 => ShortcutText::WhatBackgroundColor { n: 3 },
            Self::BackgroundColor4 => ShortcutText::WhatBackgroundColor { n: 4 },
            Self::BackgroundColor5 => ShortcutText::WhatBackgroundColor { n: 5 },
            Self::BackgroundColor6 => ShortcutText::WhatBackgroundColor { n: 6 },
            Self::BackgroundColor7 => ShortcutText::WhatBackgroundColor { n: 7 },
            Self::BackgroundColor8 => ShortcutText::WhatBackgroundColor { n: 8 },
            Self::BackgroundColor9 => ShortcutText::WhatBackgroundColor { n: 9 },
            Self::NoBackground => ShortcutText::WhatNoBackground,
            Self::PreviousColor => ShortcutText::WhatPreviousColor,
            Self::NextColor => ShortcutText::WhatNextColor,
            Self::SwapColors => ShortcutText::WhatSwapColors,
            Self::ScreenPicker => ShortcutText::WhatScreenPicker,
            Self::ColorToGlyph => ShortcutText::WhatColorToGlyph,
            Self::ColorToBackground => ShortcutText::WhatColorToBackground,
            Self::ResetColors => ShortcutText::WhatResetColors,
            Self::WriteGlyph => ShortcutText::WhatWriteGlyph,
            Self::WriteColor => ShortcutText::WhatWriteColor,
            Self::WriteBackground => ShortcutText::WhatWriteBackground,
            Self::SmallerBrush => ShortcutText::WhatSmallerBrush,
            Self::LargerBrush => ShortcutText::WhatLargerBrush,
            Self::CursorLeft => ShortcutText::WhatCursorLeft,
            Self::CursorRight => ShortcutText::WhatCursorRight,
            Self::CursorUp => ShortcutText::WhatCursorUp,
            Self::CursorDown => ShortcutText::WhatCursorDown,
            Self::PressRelease => ShortcutText::WhatPressRelease,
            Self::SelectAll => ShortcutText::WhatSelectAll,
            Self::Deselect => ShortcutText::WhatDeselect,
            Self::Delete => ShortcutText::WhatDelete,
            Self::Cut => ShortcutText::WhatCut,
            Self::Copy => ShortcutText::WhatCopy,
            Self::Paste => ShortcutText::WhatPaste,
            Self::FlipHorizontal => ShortcutText::WhatFlipHorizontal,
            Self::FlipVertical => ShortcutText::WhatFlipVertical,
            Self::RotateRight => ShortcutText::WhatRotateRight,
            Self::RotateLeft => ShortcutText::WhatRotateLeft,
            Self::Reselect => ShortcutText::WhatReselect,
            Self::InvertSelection => ShortcutText::WhatInvertSelection,
            Self::FillSelection => ShortcutText::WhatFillSelection,
            Self::LayerViaCopy => ShortcutText::WhatLayerViaCopy,
            Self::LayerViaCut => ShortcutText::WhatLayerViaCut,
            Self::SelectionMenu => ShortcutText::WhatSelectionMenu,
            Self::PreviousFrame => ShortcutText::WhatPreviousFrame,
            Self::NextFrame => ShortcutText::WhatNextFrame,
            Self::FirstFrame => ShortcutText::WhatFirstFrame,
            Self::LastFrame => ShortcutText::WhatLastFrame,
            Self::PlayPause => ShortcutText::WhatPlayPause,
            Self::LoopPlayback => ShortcutText::WhatLoopPlayback,
            Self::NewFrame => ShortcutText::WhatAddFrame,
            Self::DuplicateFrame => ShortcutText::WhatDuplicateFrame,
            Self::DeleteFrame => ShortcutText::WhatDeleteFrame,
            Self::MoveFrameLeft => ShortcutText::WhatMoveFrameLeft,
            Self::MoveFrameRight => ShortcutText::WhatMoveFrameRight,
            Self::NewLayer => ShortcutText::WhatAddLayer,
            Self::DeleteLayer => ShortcutText::WhatDeleteLayer,
            Self::MoveLayerUp => ShortcutText::WhatMoveLayerUp,
            Self::MoveLayerDown => ShortcutText::WhatMoveLayerDown,
            Self::LayerAbove => ShortcutText::WhatLayerAbove,
            Self::LayerBelow => ShortcutText::WhatLayerBelow,
            Self::OnionSkin => ShortcutText::WhatOnionSkin,
            Self::New => ShortcutText::WhatNew,
            Self::Open => ShortcutText::WhatOpen,
            Self::Save => ShortcutText::WhatSave,
            Self::SaveAs => ShortcutText::WhatSaveAs,
            Self::Export => ShortcutText::WhatExport,
            Self::Undo => ShortcutText::WhatUndo,
            Self::Redo => ShortcutText::WhatRedo,
            Self::ZoomIn => ShortcutText::WhatZoomIn,
            Self::ZoomOut => ShortcutText::WhatZoomOut,
            Self::ZoomFit => ShortcutText::WhatZoomFit,
            Self::ToggleGrid => ShortcutText::WhatGrid,
            Self::Transparency => ShortcutText::WhatTransparency,
            Self::ToggleReference => ShortcutText::WhatToggleReference,
            Self::ReferencePanel => ShortcutText::WhatReferencePanel,
            Self::Fonts => ShortcutText::WhatFonts,
            Self::Filters => ShortcutText::WhatFilters,
            Self::Help => ShortcutText::WhatHelp,
            Self::Settings => ShortcutText::WhatSettings,
            Self::Shortcuts => ShortcutText::WhatShortcuts,
            Self::WhatsNew => ShortcutText::WhatWhatsNew,
            Self::Website => ShortcutText::WhatWebsite,
            Self::About => ShortcutText::WhatAbout,
            Self::CustomizeShortcuts => ShortcutText::WhatCustomizeShortcuts,
            Self::ToggleTimeline => ShortcutText::WhatToggleTimeline,
        }
        .to_string()
    }

    /// The keys the action comes with, in its two slots.
    pub const fn default_keys(self) -> [Option<Binding>; 2] {
        match self {
            Self::Pencil => [plain(Key::B), None],
            Self::Eraser => [plain(Key::E), None],
            Self::Rect => [plain(Key::U), None],
            Self::BoxTool => [plain(Key::K), None],
            Self::Ellipse => [plain(Key::O), None],
            Self::Fill => [plain(Key::G), None],
            Self::Gradient => [plain(Key::D), None],
            Self::Picker => [plain(Key::I), None],
            Self::Select => [plain(Key::M), None],
            Self::Lasso => [plain(Key::Q), None],
            Self::Wand => [plain(Key::W), None],
            Self::Text => [plain(Key::T), None],
            Self::BigLetters => [plain(Key::J), None],
            Self::BigPixels => [None, None],
            Self::ReferenceTool => [plain(Key::P), None],
            Self::MoveLayerTool => [plain(Key::V), None],
            Self::PickGlyph => [plain(Key::C), None],
            Self::GlyphWindow => [shift(Key::K), None],
            Self::GlyphColor1 => [digit(1, false), None],
            Self::GlyphColor2 => [digit(2, false), None],
            Self::GlyphColor3 => [digit(3, false), None],
            Self::GlyphColor4 => [digit(4, false), None],
            Self::GlyphColor5 => [digit(5, false), None],
            Self::GlyphColor6 => [digit(6, false), None],
            Self::GlyphColor7 => [digit(7, false), None],
            Self::GlyphColor8 => [digit(8, false), None],
            Self::GlyphColor9 => [digit(9, false), None],
            Self::BackgroundColor1 => [digit(1, true), None],
            Self::BackgroundColor2 => [digit(2, true), None],
            Self::BackgroundColor3 => [digit(3, true), None],
            Self::BackgroundColor4 => [digit(4, true), None],
            Self::BackgroundColor5 => [digit(5, true), None],
            Self::BackgroundColor6 => [digit(6, true), None],
            Self::BackgroundColor7 => [digit(7, true), None],
            Self::BackgroundColor8 => [digit(8, true), None],
            Self::BackgroundColor9 => [digit(9, true), None],
            Self::NoBackground => [digit(0, true), None],
            Self::PreviousColor => [character('<'), None],
            Self::NextColor => [character('>'), None],
            Self::SwapColors => [plain(Key::X), None],
            Self::ScreenPicker => [ctrl(Key::I), None],
            Self::ColorToGlyph => [shift(Key::C), None],
            Self::ColorToBackground => [shift(Key::B), None],
            Self::ResetColors => [shift(Key::X), None],
            Self::WriteGlyph => [plain(Key::F2), None],
            Self::WriteColor => [plain(Key::F3), None],
            Self::WriteBackground => [plain(Key::F4), None],
            Self::SmallerBrush => [character('['), None],
            Self::LargerBrush => [character(']'), None],
            Self::CursorLeft => [plain(Key::ArrowLeft), None],
            Self::CursorRight => [plain(Key::ArrowRight), None],
            Self::CursorUp => [plain(Key::ArrowUp), None],
            Self::CursorDown => [plain(Key::ArrowDown), None],
            Self::PressRelease => [plain(Key::Enter), None],
            Self::SelectAll => [ctrl(Key::A), None],
            Self::Deselect => [plain(Key::Escape), ctrl(Key::D)],
            Self::Delete => [plain(Key::Delete), None],
            Self::Cut => [ctrl(Key::X), None],
            Self::Copy => [ctrl(Key::C), None],
            Self::Paste => [ctrl(Key::V), None],
            Self::FlipHorizontal => [shift(Key::H), None],
            Self::FlipVertical => [shift(Key::V), None],
            Self::RotateRight => [shift(Key::R), None],
            Self::RotateLeft => [shift(Key::L), None],
            Self::Reselect => [ctrl_shift(Key::D), None],
            Self::InvertSelection => [ctrl_shift(Key::I), None],
            Self::FillSelection => [None, None],
            Self::LayerViaCopy => [ctrl(Key::J), None],
            Self::LayerViaCut => [ctrl_shift(Key::J), None],
            Self::SelectionMenu => [shift(Key::F10), None],
            Self::PreviousFrame => [character(','), None],
            Self::NextFrame => [character('.'), None],
            Self::FirstFrame => [plain(Key::Home), None],
            Self::LastFrame => [plain(Key::End), None],
            Self::PlayPause => [shift(Key::Space), None],
            Self::LoopPlayback => [shift(Key::P), None],
            Self::NewFrame => [plain(Key::N), None],
            Self::DuplicateFrame => [shift(Key::D), None],
            Self::DeleteFrame => [shift(Key::Delete), None],
            Self::MoveFrameLeft => [ctrl_shift(Key::ArrowLeft), None],
            Self::MoveFrameRight => [ctrl_shift(Key::ArrowRight), None],
            Self::NewLayer => [shift(Key::N), None],
            Self::DeleteLayer => [ctrl_shift(Key::Delete), None],
            Self::MoveLayerUp => [ctrl(Key::CloseBracket), None],
            Self::MoveLayerDown => [ctrl(Key::OpenBracket), None],
            Self::LayerAbove => [plain(Key::PageUp), None],
            Self::LayerBelow => [plain(Key::PageDown), None],
            Self::OnionSkin => [shift(Key::O), None],
            Self::New => [ctrl(Key::N), None],
            Self::Open => [ctrl(Key::O), None],
            Self::Save => [ctrl(Key::S), None],
            Self::SaveAs => [ctrl_shift(Key::S), None],
            Self::Export => [ctrl(Key::E), None],
            Self::Undo => [ctrl(Key::Z), None],
            Self::Redo => [ctrl(Key::Y), ctrl_shift(Key::Z)],
            Self::ZoomIn => [plain(Key::Equals), character('+')],
            Self::ZoomOut => [plain(Key::Minus), None],
            Self::ZoomFit => [plain(Key::F), None],
            Self::ToggleGrid => [shift(Key::G), None],
            Self::Transparency => [shift(Key::T), None],
            Self::ToggleReference => [plain(Key::H), None],
            Self::ReferencePanel => [shift(Key::I), None],
            Self::Fonts => [ctrl(Key::T), None],
            Self::Filters => [shift(Key::F), None],
            Self::Help => [plain(Key::F1), None],
            Self::Settings => [ctrl(Key::Comma), None],
            Self::Shortcuts => [character('?'), None],
            Self::WhatsNew | Self::Website | Self::About => [None, None],
            Self::CustomizeShortcuts => [None, None],
            Self::ToggleTimeline => [plain(Key::A), None],
        }
    }
    /// The keys of the action in the table in force (see `assign`).
    pub fn keys(self) -> [Option<Binding>; 2] {
        table::keys(self)
    }

    /// Whether the Shift variant of each key of the action is the action done by eight: the four
    /// cursor keys move the cell cursor by eight with Shift, and Enter presses with the right
    /// button. These variants are not in the table; they belong to the action all the same.
    pub const fn derives_shift(self) -> bool {
        matches!(
            self,
            Self::CursorLeft
                | Self::CursorRight
                | Self::CursorUp
                | Self::CursorDown
                | Self::PressRelease
        )
    }

    /// The tool the action chooses. Select, Lasso and Wand all choose the Select tool, each
    /// with its variant (`select_shape`); Rect and BoxTool both choose Rectangle (`rect_shape`);
    /// Text, BigLetters and BigPixels choose Text (`text_shape`).
    pub fn tool(self) -> Option<Tool> {
        match self {
            Self::Pencil => Some(Tool::Pencil),
            Self::Eraser => Some(Tool::Eraser),
            Self::Rect | Self::BoxTool => Some(Tool::Rect),
            Self::Ellipse => Some(Tool::Ellipse),
            Self::Fill => Some(Tool::Fill),
            Self::Gradient => Some(Tool::Gradient),
            Self::Picker => Some(Tool::Picker),
            Self::Select | Self::Lasso | Self::Wand => Some(Tool::Select),
            Self::Text | Self::BigLetters | Self::BigPixels => Some(Tool::Text),
            Self::ReferenceTool => Some(Tool::Reference),
            Self::MoveLayerTool => Some(Tool::MoveLayer),
            _ => None,
        }
    }

    /// The variant of the Select tool the action chooses with it.
    pub fn select_shape(self) -> Option<SelectShape> {
        match self {
            Self::Select => Some(SelectShape::Rect),
            Self::Lasso => Some(SelectShape::Lasso),
            Self::Wand => Some(SelectShape::Wand),
            _ => None,
        }
    }

    /// The action that chooses the Select tool with `shape`.
    pub fn of_select_shape(shape: SelectShape) -> Self {
        match shape {
            SelectShape::Rect => Self::Select,
            SelectShape::Lasso => Self::Lasso,
            SelectShape::Wand => Self::Wand,
        }
    }

    /// The variant of the Rectangle tool the action chooses with it: the box comes in its last
    /// style.
    pub fn rect_shape(self) -> Option<RectShape> {
        match self {
            Self::Rect => Some(RectShape::Plain),
            Self::BoxTool => Some(RectShape::Box),
            _ => None,
        }
    }

    /// The variant of the Text tool the action chooses with it.
    pub fn text_shape(self) -> Option<TextShape> {
        match self {
            Self::Text => Some(TextShape::Cells),
            Self::BigLetters => Some(TextShape::Big),
            Self::BigPixels => Some(TextShape::Pixels),
            _ => None,
        }
    }

    /// The action that chooses the Text tool with `shape`.
    pub fn of_text_shape(shape: TextShape) -> Self {
        match shape {
            TextShape::Cells => Self::Text,
            TextShape::Big => Self::BigLetters,
            TextShape::Pixels => Self::BigPixels,
        }
    }

    /// How much the action changes the brush size: -1 to shrink it, 1 to grow it.
    pub fn brush_step(self) -> Option<i8> {
        match self {
            Self::SmallerBrush => Some(-1),
            Self::LargerBrush => Some(1),
            _ => None,
        }
    }

    /// The flip or quarter turn of the selection the action asks for.
    pub fn turn(self) -> Option<Turn> {
        match self {
            Self::FlipHorizontal => Some(Turn::FlipHorizontal),
            Self::FlipVertical => Some(Turn::FlipVertical),
            Self::RotateRight => Some(Turn::RotateRight),
            Self::RotateLeft => Some(Turn::RotateLeft),
            _ => None,
        }
    }

    /// "Label: what it does (Shortcut)" on the desktop, without the key when it has none.
    pub fn tip(self) -> String {
        Keyboard::DESKTOP.tip(self)
    }
}
