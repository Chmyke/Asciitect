//! English names of the shortcut actions and of the keys.

use std::borrow::Cow;

use crate::ShortcutText;

pub(crate) fn shortcuts(t: &ShortcutText) -> Cow<'static, str> {
    use ShortcutText as S;
    Cow::Borrowed(match t {
        S::ActionNew => "New",
        S::ActionOpen => "Open",
        S::ActionSave => "Save",
        S::ActionSaveAs => "Save as",
        S::ActionExport => "Export…",
        S::ActionUndo => "Undo",
        S::ActionRedo => "Redo",
        S::ActionCut => "Cut",
        S::ActionCopy => "Copy",
        S::ActionPaste => "Paste",
        S::ActionDelete => "Delete selection",
        S::ActionSelectAll => "Select all",
        S::ActionDeselect => "Deselect",
        S::ActionZoomIn => "Zoom in",
        S::ActionZoomOut => "Zoom out",
        S::ActionZoomFit => "Fit to window",
        S::ActionPencil => "Pencil",
        S::ActionEraser => "Eraser",
        S::ActionLine => "Line",
        S::ActionRect => "Rectangle",
        S::ActionBox => "Box",
        S::ActionEllipse => "Ellipse",
        S::ActionFill => "Fill",
        S::ActionGradient => "Gradient",
        S::ActionPicker => "Color picker",
        S::ActionSelect => "Rectangle selection",
        S::ActionLasso => "Lasso",
        S::ActionWand => "Magic wand",
        S::ActionText => "Text",
        S::ActionBigLetters => "Big letters",
        S::ActionBigPixels => "Big pixels",
        S::ActionReferenceTool => "Reference tool",
        S::ActionSwapColors => "Swap colors",
        S::ActionScreenPicker => "Pick a color from the screen",
        S::ActionColorToGlyph => "Send the color to the glyph",
        S::ActionColorToBackground => "Send the color to the background",
        S::ActionToggleReference => "Show or hide the reference",
        S::ActionFlipHorizontal => "Flip horizontally",
        S::ActionFlipVertical => "Flip vertically",
        S::ActionRotateRight => "Rotate right",
        S::ActionRotateLeft => "Rotate left",
        S::ActionHelp => "Shortcuts and credits",
        S::ActionSettings => "Settings",
        S::ModCmd => "Cmd+",
        S::ModCtrl => "Ctrl+",
        S::ModShift => "Shift+",
        S::KeyEnter => "Enter",
        S::KeyEsc => "Esc",
    })
}
