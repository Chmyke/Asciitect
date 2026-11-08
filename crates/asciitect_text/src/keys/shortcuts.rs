//! Texts of the keyboard shortcuts: the name of each action, and the names of the keys and
//! modifiers that tooltips and the help write.

use std::borrow::Cow;

use crate::{Lang, Phrase, en, fr};

/// A text of the shortcut table or of the keys it shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutText {
    // The name of each action, as tooltips and the help list it.
    ActionNew,
    ActionOpen,
    ActionSave,
    ActionSaveAs,
    ActionExport,
    ActionUndo,
    ActionRedo,
    ActionCut,
    ActionCopy,
    ActionPaste,
    ActionDelete,
    ActionSelectAll,
    ActionDeselect,
    ActionZoomIn,
    ActionZoomOut,
    ActionZoomFit,
    ActionPencil,
    ActionEraser,
    ActionLine,
    ActionRect,
    ActionBox,
    ActionEllipse,
    ActionFill,
    ActionGradient,
    ActionPicker,
    ActionSelect,
    ActionLasso,
    ActionWand,
    ActionText,
    ActionBigLetters,
    ActionBigPixels,
    ActionReferenceTool,
    ActionSwapColors,
    ActionToggleReference,
    ActionFlipHorizontal,
    ActionFlipVertical,
    ActionRotateRight,
    ActionRotateLeft,
    ActionHelp,
    ActionSettings,
    // The entries of the help menu.
    ActionShortcuts,
    ActionWhatsNew,
    ActionWebsite,
    ActionAbout,
    // Modifiers, written with the plus that joins them to the key.
    ModCmd,
    ModCtrl,
    ModShift,
    // Keys that a tooltip names in words.
    KeyEnter,
    KeyEsc,
}

impl Phrase for ShortcutText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::shortcuts(self),
            Lang::Fr => fr::shortcuts(self),
        }
    }
}

crate::phrase_display!(ShortcutText);
