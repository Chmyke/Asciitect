//! The one table of keyboard shortcuts. Key dispatch, tooltips and, in a page, the key listener
//! that takes keys back from the browser all read it.

use std::cell::Cell;

use asciitect_core::{RectShape, SelectShape, TextShape, Tool, Turn};
use asciitect_text::{LayerText, ShortcutText, ToolText};
use eframe::egui::{Context, Id, Key, Modifiers};

/// Everything a button or a key can ask the window to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    New,
    Open,
    Save,
    SaveAs,
    Export,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
    Deselect,
    ZoomIn,
    ZoomOut,
    ZoomFit,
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
    SwapColors,
    ScreenPicker,
    ColorToGlyph,
    ColorToBackground,
    ToggleReference,
    SmallerBrush,
    LargerBrush,
    FlipHorizontal,
    FlipVertical,
    RotateRight,
    RotateLeft,
    /// Opens the help menu.
    Help,
    Settings,
    // The entries of the help menu: each one an action, so a key can reach it directly.
    Shortcuts,
    WhatsNew,
    Website,
    About,
    PlayPause,
    PreviousFrame,
    NextFrame,
    FirstFrame,
    LastFrame,
    LoopPlayback,
    OnionSkin,
    AddFrame,
    DuplicateFrame,
    DeleteFrame,
    MoveFrameLeft,
    MoveFrameRight,
    AddLayer,
    DeleteLayer,
    MoveLayerUp,
    MoveLayerDown,
    Grid,
    Transparency,
    Fonts,
    ReferencePanel,
    Filters,
    ResetColors,
    /// Opens the timeline, or folds it to the layers.
    ToggleTimeline,
}

/// A key, with or without Ctrl (Cmd on a Mac) and Shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub key: Key,
    pub command: bool,
    pub shift: bool,
}

const fn plain(key: Key) -> Option<Binding> {
    Some(Binding {
        key,
        command: false,
        shift: false,
    })
}

const fn ctrl(key: Key) -> Option<Binding> {
    Some(Binding {
        key,
        command: true,
        shift: false,
    })
}

const fn ctrl_shift(key: Key) -> Option<Binding> {
    Some(Binding {
        key,
        command: true,
        shift: true,
    })
}

const fn shift(key: Key) -> Option<Binding> {
    Some(Binding {
        key,
        command: false,
        shift: true,
    })
}

impl Action {
    pub const ALL: [Action; 72] = [
        Self::New,
        Self::Open,
        Self::Save,
        Self::SaveAs,
        Self::Export,
        Self::Undo,
        Self::Redo,
        Self::Cut,
        Self::Copy,
        Self::Paste,
        Self::Delete,
        Self::SelectAll,
        Self::Deselect,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::ZoomFit,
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
        Self::SwapColors,
        Self::ScreenPicker,
        Self::ColorToGlyph,
        Self::ColorToBackground,
        Self::ToggleReference,
        Self::SmallerBrush,
        Self::LargerBrush,
        Self::FlipHorizontal,
        Self::FlipVertical,
        Self::RotateRight,
        Self::RotateLeft,
        Self::Help,
        Self::Settings,
        Self::Shortcuts,
        Self::WhatsNew,
        Self::Website,
        Self::About,
        Self::PlayPause,
        Self::PreviousFrame,
        Self::NextFrame,
        Self::FirstFrame,
        Self::LastFrame,
        Self::LoopPlayback,
        Self::OnionSkin,
        Self::AddFrame,
        Self::DuplicateFrame,
        Self::DeleteFrame,
        Self::MoveFrameLeft,
        Self::MoveFrameRight,
        Self::AddLayer,
        Self::DeleteLayer,
        Self::MoveLayerUp,
        Self::MoveLayerDown,
        Self::Grid,
        Self::Transparency,
        Self::Fonts,
        Self::ReferencePanel,
        Self::Filters,
        Self::ResetColors,
        Self::ToggleTimeline,
    ];

    /// The name shown in tooltips; buttons are found by it in tests.
    pub fn label(self) -> String {
        let name = match self {
            Self::New => ShortcutText::ActionNew,
            Self::Open => ShortcutText::ActionOpen,
            Self::Save => ShortcutText::ActionSave,
            Self::SaveAs => ShortcutText::ActionSaveAs,
            Self::Export => ShortcutText::ActionExport,
            Self::Undo => ShortcutText::ActionUndo,
            Self::Redo => ShortcutText::ActionRedo,
            Self::Cut => ShortcutText::ActionCut,
            Self::Copy => ShortcutText::ActionCopy,
            Self::Paste => ShortcutText::ActionPaste,
            Self::Delete => ShortcutText::ActionDelete,
            Self::SelectAll => ShortcutText::ActionSelectAll,
            Self::Deselect => ShortcutText::ActionDeselect,
            Self::ZoomIn => ShortcutText::ActionZoomIn,
            Self::ZoomOut => ShortcutText::ActionZoomOut,
            Self::ZoomFit => ShortcutText::ActionZoomFit,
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
            Self::SwapColors => ShortcutText::ActionSwapColors,
            Self::ScreenPicker => ShortcutText::ActionScreenPicker,
            Self::ColorToGlyph => ShortcutText::ActionColorToGlyph,
            Self::ColorToBackground => ShortcutText::ActionColorToBackground,
            Self::ToggleReference => ShortcutText::ActionToggleReference,
            // The brush stepper of the tool options says the same words.
            Self::SmallerBrush => return ToolText::BrushSmaller.to_string(),
            Self::LargerBrush => return ToolText::BrushLarger.to_string(),
            Self::FlipHorizontal => ShortcutText::ActionFlipHorizontal,
            Self::FlipVertical => ShortcutText::ActionFlipVertical,
            Self::RotateRight => ShortcutText::ActionRotateRight,
            Self::RotateLeft => ShortcutText::ActionRotateLeft,
            Self::Help => ShortcutText::ActionHelp,
            Self::Settings => ShortcutText::ActionSettings,
            Self::Shortcuts => ShortcutText::ActionShortcuts,
            Self::WhatsNew => ShortcutText::ActionWhatsNew,
            Self::Website => ShortcutText::ActionWebsite,
            Self::About => ShortcutText::ActionAbout,
            Self::PlayPause => ShortcutText::ActionPlayPause,
            Self::PreviousFrame => ShortcutText::ActionPreviousFrame,
            Self::NextFrame => ShortcutText::ActionNextFrame,
            Self::FirstFrame => ShortcutText::ActionFirstFrame,
            Self::LastFrame => ShortcutText::ActionLastFrame,
            Self::LoopPlayback => ShortcutText::ActionLoopPlayback,
            Self::OnionSkin => ShortcutText::ActionOnionSkin,
            Self::AddFrame => ShortcutText::ActionAddFrame,
            Self::DuplicateFrame => ShortcutText::ActionDuplicateFrame,
            Self::DeleteFrame => ShortcutText::ActionDeleteFrame,
            Self::MoveFrameLeft => ShortcutText::ActionMoveFrameLeft,
            Self::MoveFrameRight => ShortcutText::ActionMoveFrameRight,
            Self::AddLayer => ShortcutText::ActionAddLayer,
            Self::DeleteLayer => ShortcutText::ActionDeleteLayer,
            Self::MoveLayerUp => ShortcutText::ActionMoveLayerUp,
            Self::MoveLayerDown => ShortcutText::ActionMoveLayerDown,
            Self::Grid => ShortcutText::ActionGrid,
            Self::Transparency => ShortcutText::ActionTransparency,
            Self::Fonts => ShortcutText::ActionFonts,
            Self::ReferencePanel => ShortcutText::ActionReferencePanel,
            Self::Filters => ShortcutText::ActionFilters,
            Self::ResetColors => ShortcutText::ActionResetColors,
            Self::ToggleTimeline => ShortcutText::ActionToggleTimeline,
        };
        name.to_string()
    }

    /// What the action does, as a tooltip says it after the name.
    pub fn what(self) -> String {
        match self {
            Self::New => ShortcutText::WhatNew,
            Self::Open => ShortcutText::WhatOpen,
            Self::Save => ShortcutText::WhatSave,
            Self::SaveAs => ShortcutText::WhatSaveAs,
            Self::Export => ShortcutText::WhatExport,
            Self::Undo => ShortcutText::WhatUndo,
            Self::Redo => ShortcutText::WhatRedo,
            Self::Cut => ShortcutText::WhatCut,
            Self::Copy => ShortcutText::WhatCopy,
            Self::Paste => ShortcutText::WhatPaste,
            Self::Delete => ShortcutText::WhatDelete,
            Self::SelectAll => ShortcutText::WhatSelectAll,
            Self::Deselect => ShortcutText::WhatDeselect,
            Self::ZoomIn => ShortcutText::WhatZoomIn,
            Self::ZoomOut => ShortcutText::WhatZoomOut,
            Self::ZoomFit => ShortcutText::WhatZoomFit,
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
            Self::SwapColors => ShortcutText::WhatSwapColors,
            Self::ScreenPicker => ShortcutText::WhatScreenPicker,
            Self::ColorToGlyph => ShortcutText::WhatColorToGlyph,
            Self::ColorToBackground => ShortcutText::WhatColorToBackground,
            Self::ToggleReference => ShortcutText::WhatToggleReference,
            Self::SmallerBrush => ShortcutText::WhatSmallerBrush,
            Self::LargerBrush => ShortcutText::WhatLargerBrush,
            Self::FlipHorizontal => ShortcutText::WhatFlipHorizontal,
            Self::FlipVertical => ShortcutText::WhatFlipVertical,
            Self::RotateRight => ShortcutText::WhatRotateRight,
            Self::RotateLeft => ShortcutText::WhatRotateLeft,
            Self::Help => ShortcutText::WhatHelp,
            Self::Settings => ShortcutText::WhatSettings,
            Self::Shortcuts => ShortcutText::WhatShortcuts,
            Self::WhatsNew => ShortcutText::WhatWhatsNew,
            Self::Website => ShortcutText::WhatWebsite,
            Self::About => ShortcutText::WhatAbout,
            Self::PlayPause => ShortcutText::WhatPlayPause,
            Self::PreviousFrame => ShortcutText::WhatPreviousFrame,
            Self::NextFrame => ShortcutText::WhatNextFrame,
            Self::FirstFrame => ShortcutText::WhatFirstFrame,
            Self::LastFrame => ShortcutText::WhatLastFrame,
            Self::LoopPlayback => ShortcutText::WhatLoopPlayback,
            Self::OnionSkin => ShortcutText::WhatOnionSkin,
            Self::AddFrame => ShortcutText::WhatAddFrame,
            Self::DuplicateFrame => ShortcutText::WhatDuplicateFrame,
            Self::DeleteFrame => ShortcutText::WhatDeleteFrame,
            Self::MoveFrameLeft => ShortcutText::WhatMoveFrameLeft,
            Self::MoveFrameRight => ShortcutText::WhatMoveFrameRight,
            Self::AddLayer => ShortcutText::WhatAddLayer,
            Self::DeleteLayer => ShortcutText::WhatDeleteLayer,
            Self::MoveLayerUp => ShortcutText::WhatMoveLayerUp,
            Self::MoveLayerDown => ShortcutText::WhatMoveLayerDown,
            Self::Grid => ShortcutText::WhatGrid,
            Self::Transparency => ShortcutText::WhatTransparency,
            Self::Fonts => ShortcutText::WhatFonts,
            Self::ReferencePanel => ShortcutText::WhatReferencePanel,
            Self::Filters => ShortcutText::WhatFilters,
            Self::ResetColors => ShortcutText::WhatResetColors,
            Self::ToggleTimeline => ShortcutText::WhatToggleTimeline,
        }
        .to_string()
    }

    /// The key of the action in the table in force (see `rebind`).
    pub fn binding(self) -> Option<Binding> {
        BINDINGS.with(|table| table.get()[self as usize])
    }

    /// The key the action comes with.
    pub const fn default_binding(self) -> Option<Binding> {
        match self {
            Self::New => ctrl(Key::N),
            Self::Open => ctrl(Key::O),
            Self::Save => ctrl(Key::S),
            Self::SaveAs => Some(Binding {
                key: Key::S,
                command: true,
                shift: true,
            }),
            Self::Export => ctrl(Key::E),
            Self::Undo => ctrl(Key::Z),
            Self::Redo => ctrl(Key::Y),
            Self::Cut => ctrl(Key::X),
            Self::Copy => ctrl(Key::C),
            Self::Paste => ctrl(Key::V),
            Self::Delete => plain(Key::Delete),
            Self::SelectAll => ctrl(Key::A),
            Self::Deselect => plain(Key::Escape),
            Self::ZoomIn => plain(Key::Equals),
            Self::ZoomOut => plain(Key::Minus),
            Self::ZoomFit => plain(Key::F),
            Self::Pencil => plain(Key::B),
            Self::Eraser => plain(Key::E),
            Self::Rect => plain(Key::U),
            Self::BoxTool => plain(Key::K),
            Self::Ellipse => plain(Key::O),
            Self::Fill => plain(Key::G),
            Self::Gradient => plain(Key::D),
            Self::Picker => plain(Key::I),
            Self::Select => plain(Key::M),
            Self::Lasso => plain(Key::Q),
            Self::Wand => plain(Key::W),
            Self::Text => plain(Key::T),
            Self::BigLetters => plain(Key::J),
            Self::BigPixels => None,
            Self::ReferenceTool => plain(Key::P),
            Self::MoveLayerTool => plain(Key::V),
            Self::SwapColors => plain(Key::X),
            // I picks in the drawing; with Ctrl, anywhere on the screen.
            Self::ScreenPicker => ctrl(Key::I),
            // C for the color of the glyph, B for the background.
            Self::ColorToGlyph => shift(Key::C),
            Self::ColorToBackground => shift(Key::B),
            Self::ToggleReference => plain(Key::H),
            Self::SmallerBrush => plain(Key::OpenBracket),
            Self::LargerBrush => plain(Key::CloseBracket),
            Self::FlipHorizontal => shift(Key::H),
            Self::FlipVertical => shift(Key::V),
            Self::RotateRight => shift(Key::R),
            Self::RotateLeft => shift(Key::L),
            Self::Help => plain(Key::F1),
            Self::Shortcuts | Self::WhatsNew | Self::Website | Self::About => None,
            Self::Settings => ctrl(Key::Comma),
            Self::PlayPause => plain(Key::Space),
            Self::PreviousFrame => ctrl(Key::ArrowLeft),
            Self::NextFrame => ctrl(Key::ArrowRight),
            Self::FirstFrame => plain(Key::Home),
            Self::LastFrame => plain(Key::End),
            Self::LoopPlayback => shift(Key::Space),
            Self::OnionSkin => shift(Key::O),
            Self::AddFrame => plain(Key::N),
            Self::DuplicateFrame => shift(Key::D),
            Self::DeleteFrame => shift(Key::Delete),
            Self::MoveFrameLeft => ctrl_shift(Key::ArrowLeft),
            Self::MoveFrameRight => ctrl_shift(Key::ArrowRight),
            Self::AddLayer => ctrl_shift(Key::N),
            Self::DeleteLayer => ctrl_shift(Key::Delete),
            Self::MoveLayerUp => ctrl(Key::CloseBracket),
            Self::MoveLayerDown => ctrl(Key::OpenBracket),
            Self::Grid => shift(Key::G),
            Self::Transparency => shift(Key::T),
            Self::Fonts => ctrl(Key::T),
            Self::ReferencePanel => shift(Key::I),
            Self::Filters => shift(Key::F),
            Self::ResetColors => shift(Key::X),
            Self::ToggleTimeline => plain(Key::A),
        }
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

/// How the one table of shortcuts reads where it is used. A page cannot take Ctrl+N and
/// Ctrl+Shift+S from the browser, so it offers neither: New has no key there, and Save as does
/// not exist (the window that asks for a name replaces it). A Mac writes Cmd where the table
/// says Ctrl.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Keyboard {
    /// The window is a page: the browser keeps Ctrl+N and Ctrl+Shift+S.
    pub browser: bool,
    /// The command key is written Cmd, not Ctrl.
    pub mac: bool,
}

/// The actions whose key a browser keeps for itself, whatever the page does: Ctrl+N opens a
/// window, Ctrl+T a tab, Ctrl+Shift+N a private window, Ctrl+Shift+Delete its history. A page
/// gives them no key.
const BROWSER_KEEPS: [Action; 4] = [
    Action::New,
    Action::Fonts,
    Action::AddLayer,
    Action::DeleteLayer,
];

/// Where `Keyboard::publish` leaves the page flag in the context.
fn page_flag() -> Id {
    Id::new("asciitect-keyboard-in-page")
}

impl Keyboard {
    /// The table as the desktop app writes it, on a PC.
    pub const DESKTOP: Self = Self {
        browser: false,
        mac: false,
    };
    /// The table as a page offers it, on a PC.
    pub const BROWSER: Self = Self {
        browser: true,
        mac: false,
    };

    /// Where the window drawn in `ctx` lives: the operating system `ctx` was told about, and
    /// whether the window said it is a page (`publish`).
    pub fn of(ctx: &Context) -> Self {
        Self {
            browser: ctx
                .data(|data| data.get_temp::<bool>(page_flag()))
                .unwrap_or(false),
            mac: ctx.os().is_mac(),
        }
    }

    /// Tells everything drawn in `ctx` whether the window is a page.
    pub fn publish(ctx: &Context, browser: bool) {
        ctx.data_mut(|data| data.insert_temp(page_flag(), browser));
    }

    /// Whether `action` exists here.
    pub fn offers(self, action: Action) -> bool {
        !(self.browser && action == Action::SaveAs)
    }

    /// The actions of the table that exist here, in the table's order.
    pub fn actions(self) -> impl Iterator<Item = Action> {
        Action::ALL
            .into_iter()
            .filter(move |action| self.offers(*action))
    }

    /// The key of `action` here; `None` when it has none.
    pub fn binding(self, action: Action) -> Option<Binding> {
        if !self.offers(action) || (self.browser && BROWSER_KEEPS.contains(&action)) {
            return None;
        }
        action.binding()
    }

    /// How a binding is written in tooltips, e.g. "Ctrl+Shift+S", or "Cmd+Shift+S" on a Mac.
    pub fn describe(self, binding: Binding) -> String {
        let mut text = String::new();
        if binding.command {
            text.push_str(
                &if self.mac {
                    ShortcutText::ModCmd
                } else {
                    ShortcutText::ModCtrl
                }
                .to_string(),
            );
        }
        if binding.shift {
            text.push_str(&ShortcutText::ModShift.to_string());
        }
        text.push_str(&key_name(binding.key));
        text
    }

    /// "Label: what it does (Shortcut)", without the key when the action has none here.
    pub fn tip(self, action: Action) -> String {
        self.tip_as(action, &action.label(), &action.what())
    }

    /// How the keys of two actions that do the two halves of a thing are written: "[ / ]".
    pub fn pair(self, first: Action, second: Action) -> Option<String> {
        let first = self.describe(self.binding(first)?);
        let second = self.describe(self.binding(second)?);
        Some(ShortcutText::KeyPair { first, second }.to_string())
    }

    /// The name of `action` and its key, "Lasso (Q)", or the name alone when it has none here.
    pub fn named(self, action: Action) -> String {
        match self.binding(action) {
            Some(binding) => ShortcutText::NameKey {
                name: action.label(),
                key: self.describe(binding),
            }
            .to_string(),
            None => action.label(),
        }
    }

    /// The tooltip of a button that says `name` and `what` in its own words for `action`, with
    /// the key of the action: Play and Pause share one key, say.
    pub fn tip_as(self, action: Action, name: &str, what: &str) -> String {
        let key = self.binding(action).map(|binding| self.describe(binding));
        tip(name, what, key.as_deref())
    }

    /// The action bound to a key press here. Ctrl and Shift must match exactly; Alt never
    /// matches. A bare Backspace that has no action of its own does what the Delete key does:
    /// the key a Mac calls "delete" sends Backspace, and a Mac has no other Delete.
    pub fn resolve(self, key: Key, modifiers: Modifiers) -> Option<Action> {
        if modifiers.alt {
            return None;
        }
        let action_of = |key| {
            let pressed = Binding {
                key,
                command: modifiers.command,
                shift: modifiers.shift,
            };
            Action::ALL
                .into_iter()
                .find(|action| self.binding(*action) == Some(pressed))
        };
        action_of(key).or_else(|| {
            if key == Key::Backspace && !modifiers.any() {
                action_of(Key::Delete)
            } else {
                None
            }
        })
    }
}

/// A tooltip: "Name: what it does (Key)", without the key when there is none. Every button
/// says it this way, an action of the table or not (Enter for Apply, Esc for Cancel).
pub fn tip(name: &str, what: &str, key: Option<&str>) -> String {
    let (name, what) = (name.to_owned(), what.to_owned());
    match key {
        Some(key) => ShortcutText::Tip {
            name,
            what,
            key: key.to_owned(),
        },
        None => ShortcutText::TipNoKey { name, what },
    }
    .to_string()
}

/// How a key is written: in words in the language for the named keys a tooltip shows, the
/// arrows as arrows, else egui's own symbol or name ("F1", "=").
pub fn key_name(key: Key) -> String {
    let named = match key {
        Key::Enter => ShortcutText::KeyEnter,
        Key::Escape => ShortcutText::KeyEsc,
        Key::Space => ShortcutText::KeySpace,
        Key::Home => ShortcutText::KeyHome,
        Key::End => ShortcutText::KeyEnd,
        Key::Delete => ShortcutText::KeyDelete,
        Key::ArrowLeft => ShortcutText::KeyLeft,
        Key::ArrowRight => ShortcutText::KeyRight,
        Key::ArrowUp => ShortcutText::KeyUp,
        Key::ArrowDown => ShortcutText::KeyDown,
        // text-ok: egui names the other keys ("F1", "=")
        _ => return key.symbol_or_name().to_owned(),
    };
    named.to_string()
}

/// The keys the actions come with, in `Action::ALL` order.
const DEFAULT_BINDINGS: [Option<Binding>; Action::ALL.len()] = {
    let mut table = [None; Action::ALL.len()];
    let mut index = 0;
    while index < table.len() {
        table[index] = Action::ALL[index].default_binding();
        index += 1;
    }
    table
};

thread_local! {
    /// The keys in force, in `Action::ALL` order: the defaults until one is changed. The window
    /// and the page's key listener (`web_keys.rs`) run on one thread and read this one table,
    /// so a changed key is both acted on and taken back from the browser. Each thread has its
    /// own, which keeps tests apart.
    static BINDINGS: Cell<[Option<Binding>; Action::ALL.len()]> =
        const { Cell::new(DEFAULT_BINDINGS) };
}

/// Gives `action` the key `binding`, or none. A key another action has is refused, and that
/// action is returned.
pub fn rebind(action: Action, binding: Option<Binding>) -> Result<(), Action> {
    let taken = Action::ALL
        .into_iter()
        .find(|other| *other != action && binding.is_some() && other.binding() == binding);
    if let Some(other) = taken {
        return Err(other);
    }
    BINDINGS.with(|table| {
        let mut keys = table.get();
        keys[action as usize] = binding;
        table.set(keys);
    });
    Ok(())
}

/// Gives every action back the key it comes with.
pub fn reset_bindings() {
    BINDINGS.with(|table| table.set(DEFAULT_BINDINGS));
}

/// How a binding is written in tooltips on the desktop, e.g. "Ctrl+Shift+S".
pub fn describe(binding: Binding) -> String {
    Keyboard::DESKTOP.describe(binding)
}

/// The action bound to a key press on the desktop.
pub fn resolve(key: Key, modifiers: Modifiers) -> Option<Action> {
    Keyboard::DESKTOP.resolve(key, modifiers)
}

/// Whether the browser must be kept from acting on this key press: the table owns the key and
/// the browser has no business with it (F1 opens its help, Ctrl+E searches from the address bar).
/// Ctrl+N and Ctrl+Shift+S are not in the page's table: the browser keeps them.
///
/// Copy, cut and paste stay with the browser: it turns them into the clipboard events that
/// carry the text. A plain character key stays with it too: stopping its default action would
/// also stop the text the browser derives from it, which a text field needs. `names_a_character`
/// tells those keys (`"e"`) from the named ones (`"F1"`, `"Delete"`).
pub fn belongs_to_page(key: Key, modifiers: Modifiers, names_a_character: bool) -> bool {
    match Keyboard::BROWSER.resolve(key, modifiers) {
        None | Some(Action::Cut | Action::Copy | Action::Paste) => false,
        Some(_) => modifiers.command || !names_a_character,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_in_the_order_of_the_actions() {
        for (index, action) in Action::ALL.iter().enumerate() {
            assert_eq!(*action as usize, index, "{action:?}");
            assert_eq!(action.binding(), action.default_binding());
        }
    }

    #[test]
    fn a_changed_key_is_acted_on_shown_and_taken_back_from_the_browser() {
        let f2 = plain(Key::F2);
        assert_eq!(rebind(Action::Help, f2), Ok(()));
        assert_eq!(resolve(Key::F2, Modifiers::NONE), Some(Action::Help));
        assert_eq!(resolve(Key::F1, Modifiers::NONE), None);
        assert_eq!(Action::Help.tip(), "Help: opens the help menu (F2)");
        assert!(belongs_to_page(Key::F2, Modifiers::NONE, false));
        assert!(!belongs_to_page(Key::F1, Modifiers::NONE, false));
        // A key another action has is refused; none at all is allowed.
        assert_eq!(rebind(Action::Help, ctrl(Key::S)), Err(Action::Save));
        assert_eq!(rebind(Action::Help, None), Ok(()));
        assert_eq!(Action::Help.tip(), "Help: opens the help menu");
        reset_bindings();
        assert_eq!(resolve(Key::F1, Modifiers::NONE), Some(Action::Help));
    }

    #[test]
    fn no_two_actions_share_a_key() {
        for (index, action) in Action::ALL.iter().enumerate() {
            for other in &Action::ALL[index + 1..] {
                let same = action.binding().is_some() && action.binding() == other.binding();
                assert!(!same, "{action:?} and {other:?}");
            }
        }
    }

    #[test]
    fn every_tool_has_an_action() {
        let tools: Vec<Tool> = Action::ALL.iter().filter_map(|a| a.tool()).collect();
        for tool in [
            Tool::Pencil,
            Tool::Eraser,
            Tool::Rect,
            Tool::Ellipse,
            Tool::Fill,
            Tool::Gradient,
            Tool::Picker,
            Tool::Select,
            Tool::Text,
            Tool::Reference,
            Tool::MoveLayer,
        ] {
            assert!(tools.contains(&tool), "{tool:?}");
        }
    }

    #[test]
    fn modifiers_must_match_exactly() {
        assert_eq!(resolve(Key::Z, Modifiers::COMMAND), Some(Action::Undo));
        assert_eq!(resolve(Key::Z, Modifiers::NONE), None);
        assert_eq!(resolve(Key::B, Modifiers::NONE), Some(Action::Pencil));
        assert_eq!(resolve(Key::B, Modifiers::COMMAND), None);
        assert_eq!(
            resolve(Key::B, Modifiers::SHIFT),
            Some(Action::ColorToBackground)
        );
        assert_eq!(resolve(Key::B, Modifiers::ALT), None);
        assert_eq!(resolve(Key::S, Modifiers::COMMAND), Some(Action::Save));
        let shift = Modifiers::COMMAND | Modifiers::SHIFT;
        assert_eq!(resolve(Key::S, shift), Some(Action::SaveAs));
        let real_ctrl = Modifiers::CTRL | Modifiers::COMMAND;
        assert_eq!(resolve(Key::Y, real_ctrl), Some(Action::Redo));
        assert_eq!(resolve(Key::X, Modifiers::NONE), Some(Action::SwapColors));
        assert_eq!(resolve(Key::X, Modifiers::COMMAND), Some(Action::Cut));
    }

    #[test]
    fn backspace_resolves_to_delete_when_nothing_else_uses_it() {
        for browser in [false, true] {
            for mac in [false, true] {
                let keyboard = Keyboard { browser, mac };
                assert_eq!(
                    keyboard.resolve(Key::Backspace, Modifiers::NONE),
                    Some(Action::Delete),
                    "{keyboard:?}"
                );
                // Only the bare key is the Delete key of a Mac; Ctrl+Backspace is not Delete.
                for modifiers in [
                    Modifiers::COMMAND,
                    // The real Ctrl key of a Mac, which `command` does not name there.
                    Modifiers::CTRL,
                    Modifiers::SHIFT,
                    Modifiers::COMMAND | Modifiers::SHIFT,
                    Modifiers::ALT,
                ] {
                    assert_eq!(
                        keyboard.resolve(Key::Backspace, modifiers),
                        None,
                        "{keyboard:?} {modifiers:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn backspace_follows_a_key_of_its_own_before_it_falls_back_to_delete() {
        assert_eq!(rebind(Action::Pencil, plain(Key::Backspace)), Ok(()));
        assert_eq!(
            resolve(Key::Backspace, Modifiers::NONE),
            Some(Action::Pencil)
        );
        assert_eq!(resolve(Key::Delete, Modifiers::NONE), Some(Action::Delete));
        reset_bindings();
        assert_eq!(
            resolve(Key::Backspace, Modifiers::NONE),
            Some(Action::Delete)
        );
    }

    #[test]
    fn tooltips_name_the_action_and_its_key() {
        assert_eq!(
            Action::Undo.tip(),
            "Undo: takes back the last change (Ctrl+Z)"
        );
        assert_eq!(
            Action::Pencil.tip(),
            "Pencil: paints the brush cell by cell (B)"
        );
        assert_eq!(Action::Ellipse.tip(), "Ellipse: draws an ellipse (O)");
        assert_eq!(
            Action::ZoomIn.tip(),
            "Zoom in: shows the drawing bigger (=)"
        );
        let save_as = Binding {
            key: Key::S,
            command: true,
            shift: true,
        };
        assert_eq!(describe(save_as), "Ctrl+Shift+S");
        assert_eq!(
            Action::SaveAs.tip(),
            "Save as: writes the drawing to a new file (Ctrl+Shift+S)"
        );
    }

    #[test]
    fn the_page_keeps_its_shortcuts_from_the_browser() {
        // F1 and Ctrl+E are the browser's own (help site, address-bar search).
        assert!(belongs_to_page(Key::F1, Modifiers::NONE, false));
        assert!(belongs_to_page(Key::E, Modifiers::COMMAND, true));
        assert!(belongs_to_page(Key::Z, Modifiers::COMMAND, true));
        // The browser keeps Ctrl+N and Ctrl+Shift+S, which a page cannot take.
        assert!(!belongs_to_page(Key::N, Modifiers::COMMAND, true));
        assert!(!belongs_to_page(
            Key::S,
            Modifiers::COMMAND | Modifiers::SHIFT,
            true
        ));
        // Named keys of the table without a modifier.
        assert!(belongs_to_page(Key::Delete, Modifiers::NONE, false));
        assert!(belongs_to_page(Key::Escape, Modifiers::NONE, false));
        // Backspace erases like Delete, so the browser does not also go back a page.
        assert!(belongs_to_page(Key::Backspace, Modifiers::NONE, false));
        assert!(!belongs_to_page(Key::Backspace, Modifiers::COMMAND, false));
        // Clipboard keys stay with the browser so that copy, cut and paste events are born.
        for key in [Key::C, Key::X, Key::V] {
            assert!(!belongs_to_page(key, Modifiers::COMMAND, true), "{key:?}");
        }
        // Plain characters stay with the browser: a text field needs the text they produce.
        for key in [Key::B, Key::E, Key::L, Key::X, Key::Equals, Key::Minus] {
            assert!(!belongs_to_page(key, Modifiers::NONE, true), "{key:?}");
        }
        // Keys outside the table are never taken.
        assert!(!belongs_to_page(Key::Q, Modifiers::COMMAND, true));
        assert!(!belongs_to_page(Key::F5, Modifiers::NONE, false));
        assert!(!belongs_to_page(Key::F1, Modifiers::ALT, false));
    }

    #[test]
    fn the_desktop_table_has_not_moved() {
        assert_eq!(Keyboard::DESKTOP.binding(Action::New), ctrl(Key::N));
        assert!(Keyboard::DESKTOP.offers(Action::SaveAs));
        assert_eq!(Keyboard::DESKTOP.actions().count(), Action::ALL.len());
        assert_eq!(
            Keyboard::DESKTOP.resolve(Key::N, Modifiers::COMMAND),
            Some(Action::New)
        );
        assert_eq!(Action::New.tip(), "New: starts a new drawing (Ctrl+N)");
        assert_eq!(
            Action::SaveAs.tip(),
            "Save as: writes the drawing to a new file (Ctrl+Shift+S)"
        );
    }

    #[test]
    fn in_a_page_new_has_no_key_and_save_as_does_not_exist() {
        let page = Keyboard::BROWSER;
        assert_eq!(page.binding(Action::New), None);
        assert_eq!(page.tip(Action::New), "New: starts a new drawing");
        assert!(!page.offers(Action::SaveAs));
        assert_eq!(page.binding(Action::SaveAs), None);
        assert!(!page.actions().any(|action| action == Action::SaveAs));
        assert!(page.actions().any(|action| action == Action::New));
        assert_eq!(page.actions().count(), Action::ALL.len() - 1);
        // The keys that are not offered resolve to nothing; the others still do.
        assert_eq!(page.resolve(Key::N, Modifiers::COMMAND), None);
        assert_eq!(
            page.resolve(Key::S, Modifiers::COMMAND | Modifiers::SHIFT),
            None
        );
        assert_eq!(page.resolve(Key::S, Modifiers::COMMAND), Some(Action::Save));
        assert_eq!(
            page.tip(Action::Save),
            "Save: writes the drawing to its file (Ctrl+S)"
        );
        // No two actions of the page share a key.
        let keys: Vec<Binding> = page.actions().filter_map(|a| page.binding(a)).collect();
        for (index, key) in keys.iter().enumerate() {
            assert!(!keys[index + 1..].contains(key), "{key:?}");
        }
    }

    #[test]
    fn on_a_mac_the_command_key_is_called_cmd() {
        let mac = Keyboard {
            browser: false,
            mac: true,
        };
        assert_eq!(
            mac.tip(Action::Undo),
            "Undo: takes back the last change (Cmd+Z)"
        );
        assert_eq!(
            mac.tip(Action::SaveAs),
            "Save as: writes the drawing to a new file (Cmd+Shift+S)"
        );
        assert_eq!(
            mac.tip(Action::Pencil),
            "Pencil: paints the brush cell by cell (B)",
            "no Ctrl to rename"
        );
        assert_eq!(mac.tip(Action::Help), "Help: opens the help menu (F1)");
        let page = Keyboard {
            browser: true,
            mac: true,
        };
        assert_eq!(
            page.tip(Action::Export),
            "Export…: makes a PNG, a GIF or a text file of the drawing (Cmd+E)"
        );
        assert_eq!(page.tip(Action::New), "New: starts a new drawing");
    }

    #[test]
    fn the_turns_take_shift_and_leave_the_plain_letters_alone() {
        for (key, action, turn) in [
            (Key::H, Action::FlipHorizontal, Turn::FlipHorizontal),
            (Key::V, Action::FlipVertical, Turn::FlipVertical),
            (Key::R, Action::RotateRight, Turn::RotateRight),
            (Key::L, Action::RotateLeft, Turn::RotateLeft),
        ] {
            assert_eq!(resolve(key, Modifiers::SHIFT), Some(action), "{key:?}");
            assert_eq!(action.turn(), Some(turn), "{action:?}");
        }
        // Shift+L turns; L and R alone are nothing.
        assert_eq!(resolve(Key::L, Modifiers::NONE), None);
        assert_eq!(resolve(Key::R, Modifiers::NONE), None);
        // H alone shows or hides the reference.
        assert_eq!(
            resolve(Key::H, Modifiers::NONE),
            Some(Action::ToggleReference)
        );
        assert_eq!(resolve(Key::H, Modifiers::COMMAND | Modifiers::SHIFT), None);
        assert_eq!(
            Action::FlipHorizontal.tip(),
            "Flip horizontally: mirrors the selection left to right (Shift+H)"
        );
        assert_eq!(
            Action::FlipVertical.tip(),
            "Flip vertically: mirrors the selection top to bottom (Shift+V)"
        );
        assert_eq!(
            Action::RotateRight.tip(),
            "Rotate right: turns the selection a quarter clockwise (Shift+R)"
        );
        assert_eq!(
            Action::RotateLeft.tip(),
            "Rotate left: turns the selection a quarter counterclockwise (Shift+L)"
        );
        assert_eq!(Action::Copy.turn(), None);
        // A page leaves a Shift+letter to the browser, like every plain character.
        assert!(!belongs_to_page(Key::H, Modifiers::SHIFT, true));
    }

    #[test]
    fn the_brackets_shrink_and_grow_the_brush_and_name_it_in_the_tooltips() {
        assert_eq!(
            resolve(Key::OpenBracket, Modifiers::NONE),
            Some(Action::SmallerBrush)
        );
        assert_eq!(
            resolve(Key::CloseBracket, Modifiers::NONE),
            Some(Action::LargerBrush)
        );
        // With Ctrl, the brackets move the layer: never the brush.
        assert_eq!(
            resolve(Key::OpenBracket, Modifiers::COMMAND),
            Some(Action::MoveLayerDown)
        );
        assert_eq!(Action::SmallerBrush.brush_step(), Some(-1));
        assert_eq!(Action::LargerBrush.brush_step(), Some(1));
        assert_eq!(Action::Pencil.brush_step(), None);
        assert_eq!(
            Action::SmallerBrush.tip(),
            "Smaller brush: shrinks the brush or the line by one ([)"
        );
        assert_eq!(
            Action::LargerBrush.tip(),
            "Larger brush: grows the brush or the line by one (])"
        );
        // A page leaves a plain character to the browser, which a text field needs.
        assert!(!belongs_to_page(Key::OpenBracket, Modifiers::NONE, true));
    }

    #[test]
    fn the_four_turns_come_in_the_order_of_the_core_and_just_before_help() {
        let turns: Vec<Turn> = Action::ALL.iter().filter_map(|a| a.turn()).collect();
        assert_eq!(turns, Turn::ALL);
        let position = |action| Action::ALL.iter().position(|a| *a == action).unwrap();
        assert_eq!(
            position(Action::FlipHorizontal) + 4,
            position(Action::Help),
            "the four turns stand right before Help"
        );
        assert_eq!(Action::ALL.len(), 71);
    }

    #[test]
    fn m_q_and_w_choose_select_with_one_of_its_variants() {
        for (key, action, shape, tip) in [
            (
                Key::M,
                Action::Select,
                SelectShape::Rect,
                "Rectangle selection: picks a rectangle of cells (M)",
            ),
            (
                Key::Q,
                Action::Lasso,
                SelectShape::Lasso,
                "Lasso: picks the cells inside a free outline (Q)",
            ),
            (
                Key::W,
                Action::Wand,
                SelectShape::Wand,
                "Magic wand: picks the like cells that touch (W)",
            ),
        ] {
            assert_eq!(resolve(key, Modifiers::NONE), Some(action), "{key:?}");
            assert_eq!(action.tool(), Some(Tool::Select), "{action:?}");
            assert_eq!(action.select_shape(), Some(shape), "{action:?}");
            assert_eq!(Action::of_select_shape(shape), action);
            assert_eq!(action.tip(), tip);
        }
        assert_eq!(Action::Pencil.select_shape(), None);
        // The three stand together, in the order of the menu, where Select stood.
        let position = |action| Action::ALL.iter().position(|a| *a == action).unwrap();
        assert_eq!(position(Action::Select) + 1, position(Action::Lasso));
        assert_eq!(position(Action::Lasso) + 1, position(Action::Wand));
        assert_eq!(position(Action::Wand) + 1, position(Action::Text));
        // A page leaves the plain letters to the browser, which a text field needs.
        assert!(!belongs_to_page(Key::Q, Modifiers::NONE, true));
        assert!(!belongs_to_page(Key::W, Modifiers::NONE, true));
    }

    #[test]
    fn u_chooses_the_plain_rectangle_and_k_the_box() {
        assert_eq!(resolve(Key::U, Modifiers::NONE), Some(Action::Rect));
        assert_eq!(resolve(Key::K, Modifiers::NONE), Some(Action::BoxTool));
        for (action, shape) in [
            (Action::Rect, RectShape::Plain),
            (Action::BoxTool, RectShape::Box),
        ] {
            assert_eq!(action.tool(), Some(Tool::Rect), "{action:?}");
            assert_eq!(action.rect_shape(), Some(shape), "{action:?}");
        }
        assert_eq!(Action::Ellipse.rect_shape(), None);
        assert_eq!(
            Action::BoxTool.tip(),
            "Box: draws a frame in box-drawing glyphs (K)"
        );
        // A page leaves the plain letter to the browser, which a text field needs.
        assert!(!belongs_to_page(Key::K, Modifiers::NONE, true));
    }

    #[test]
    fn t_chooses_text_in_cells_and_j_big_letters() {
        assert_eq!(resolve(Key::T, Modifiers::NONE), Some(Action::Text));
        assert_eq!(resolve(Key::J, Modifiers::NONE), Some(Action::BigLetters));
        for (action, shape) in [
            (Action::Text, TextShape::Cells),
            (Action::BigLetters, TextShape::Big),
            (Action::BigPixels, TextShape::Pixels),
        ] {
            assert_eq!(action.tool(), Some(Tool::Text), "{action:?}");
            assert_eq!(action.text_shape(), Some(shape), "{action:?}");
            assert_eq!(Action::of_text_shape(shape), action);
        }
        assert_eq!(Action::Pencil.text_shape(), None);
        assert_eq!(
            Action::BigLetters.tip(),
            "Big letters: writes big letters in a FIGlet font (J)"
        );
        assert_eq!(
            Action::BigPixels.tip(),
            "Big pixels: writes big letters made of blocks"
        );
        // The three stand together, in the order of the menu, where Text stood.
        let position = |action| Action::ALL.iter().position(|a| *a == action).unwrap();
        assert_eq!(position(Action::Text) + 1, position(Action::BigLetters));
        assert_eq!(
            position(Action::BigLetters) + 1,
            position(Action::BigPixels)
        );
        // A page leaves the plain letter to the browser, which a text field needs.
        assert!(!belongs_to_page(Key::J, Modifiers::NONE, true));
    }

    #[test]
    fn d_chooses_the_gradient() {
        assert_eq!(resolve(Key::D, Modifiers::NONE), Some(Action::Gradient));
        assert_eq!(resolve(Key::D, Modifiers::COMMAND), None);
        assert_eq!(Action::Gradient.tool(), Some(Tool::Gradient));
        assert_eq!(
            Action::Gradient.tip(),
            "Gradient: paints a ramp of glyphs (D)"
        );
        // A page leaves the plain letter to the browser, which a text field needs.
        assert!(!belongs_to_page(Key::D, Modifiers::NONE, true));
    }

    #[test]
    fn the_page_takes_a_key_from_the_browser_exactly_when_its_own_table_owns_it() {
        for action in Action::ALL {
            let Some(binding) = action.binding() else {
                continue;
            };
            let modifiers = Modifiers {
                command: binding.command,
                shift: binding.shift,
                ..Modifiers::NONE
            };
            // F1, Delete and Escape are named keys; every other key of the table is a character.
            let character = !matches!(binding.key, Key::F1 | Key::Delete | Key::Escape);
            let clipboard = matches!(action, Action::Cut | Action::Copy | Action::Paste);
            let in_page_table = Keyboard::BROWSER.binding(action).is_some();
            let expected = in_page_table && !clipboard && (binding.command || !character);
            assert_eq!(
                belongs_to_page(binding.key, modifiers, character),
                expected,
                "{action:?}"
            );
        }
    }
}
