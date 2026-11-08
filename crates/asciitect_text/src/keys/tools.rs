//! Texts of the canvas and its tools: the color column and picker, the options of the painting
//! tools, the size panel, the mirror axes and the reference image.

use std::borrow::Cow;

use crate::{Lang, Phrase, en, fr};

/// A text of the canvas and its tools.
#[derive(Debug, Clone, PartialEq)]
pub enum ToolText {
    // The canvas.
    CannotDisplay,
    Canvas,
    CanvasSize,
    GestureZoom,
    GestureZoomHow,
    GesturePan,
    GesturePanHow,
    GestureMoveSelection,
    GestureMoveSelectionHow,
    GestureAddToSelection,
    GestureAddToSelectionHow,
    GestureRemoveFromSelection,
    GestureRemoveFromSelectionHow,
    GestureStraightLine,
    GestureStraightLineHow,
    GestureStraightStroke,
    GestureStraightStrokeHow,
    GestureSquareShape,
    GestureSquareShapeHow,
    GestureCancel,
    GestureCancelHow,
    GestureNewLine,
    GestureNewLineHow,
    GestureStopTyping,
    GestureStopTypingHow,
    // The color column.
    Glyph,
    WellGlyph,
    WellBackground,
    WellTip {
        name: String,
    },
    NoBackground,
    BrushGlyph,
    ResetColors,
    HexField,
    AddColor,
    EditSwatch,
    EditDone,
    EditBanner,
    EditBannerUsage {
        count: usize,
    },
    SwatchName {
        id: u32,
    },
    SwatchTip {
        hex: String,
    },
    // The loupe of the screen eyedropper: how to pick, and the key that sends the color to a
    // well, one line each.
    ScreenPickHint {
        esc: String,
    },
    ScreenPickToWell {
        key: String,
        well: String,
    },
    // The color picker.
    SaturationAndValue,
    Hue,
    // The brush group: the shape and the size of the pencil and the eraser.
    BrushShape {
        name: String,
        size: u8,
    },
    BrushRound,
    BrushSquare,
    BrushHorizontal,
    BrushVertical,
    BrushSmaller,
    BrushLarger,
    BrushSizeField,
    BrushSmallest,
    BrushLargest,
    TipBrushGreyed,
    // The same group for Rectangle and Ellipse: their thickness.
    Thickness {
        size: u8,
    },
    ThicknessThinner,
    ThicknessThicker,
    ThicknessField,
    ThicknessThinnest,
    ThicknessThickest,
    TipBoxThickness,
    // The box, the variant of the Rectangle button, and its styles.
    BoxSingle,
    BoxDouble,
    BoxHeavy,
    BoxRounded,
    BoxAscii,
    /// A style of box as the tooltip of the Rectangle button names it.
    BoxStyleNamed {
        name: String,
    },
    /// The characters the drawing's font lacks: those of a box style, which grey it, or those of
    /// the ramp of the gradient, which are struck through.
    FontLacks {
        chars: Vec<char>,
    },
    // The gradient group: the shape, the dither and the characters of the gradient.
    /// The name of the Gradient button of the tool options, with the shape it spreads in.
    GradientNamed {
        shape: String,
    },
    GradientLinear,
    GradientRadial,
    GradientDither,
    GradientDitherField,
    DitherLess,
    DitherMore,
    DitherNone,
    DitherFull,
    GradientRamp,
    GradientRampField,
    GradientReset,
    GradientResetTip,
    /// The ramp as the drawing's font ranks it, from light to full.
    GradientRampShown {
        chars: String,
    },
    GradientTooFew,
    // The options of the painting tools.
    Writes,
    Color,
    BackgroundShort,
    FillTouchingShort,
    FillEverywhereShort,
    FillAllFramesShort,
    Fill,
    Filled,
    MirrorLeftRight,
    MirrorTopBottom,
    WritesGlyph,
    WritesColor,
    WritesBackground,
    FillTouching,
    FillEverywhere,
    FillAllFrames,
    TipGlyph,
    TipColor,
    TipBackground,
    TipFillGreyed,
    TipFramesWand,
    TipFramesGradient,
    TipFilled,
    TipFilledGreyed,
    // The tool buttons and the right-click tool.
    RightBadge,
    RightTipSet,
    /// The lines of the tooltips of the pencil and the eraser that tell how Shift draws straight.
    StraightTip,
    RightTipIs,
    RightTipNever,
    /// The line of the tooltip of a button with variants that names all the others, each with
    /// its key when it has one: a second click on the button offers them.
    ClickAgain {
        others: Vec<String>,
    },
    RightBadgeLetter,
    /// The accessible name of the bar that floats by the selection.
    SelectionBar,
    // The panel of big letters and big pixels, variants of the Text button.
    BigTextField,
    BigTextHint,
    BigFonts,
    BigPixelInk,
    BigPixelInkTip,
    BigPlace,
    BigPlaceTip,
    // The size panel, its handles and the shape of the cells.
    SquareCells,
    AlreadySquare,
    BorderHint,
    SquareCellsTip,
    // The size bar: step buttons, the pixel readout and the way to the cell shape.
    AddColumn,
    RemoveColumn,
    AddRow,
    RemoveRow,
    HoldToRepeat,
    WhatBigCancel,
    WhatImportImage,
    WhatPasteImage,
    WhatRemoveReference,
    WhatConvertReference,
    WhatConvertImage,
    WhatConvertPasted,
    WhatBrushMenu,
    WhatThicknessMenu,
    WhatGradientMenu,
    WhatMirrorLeftRight,
    WhatMirrorTopBottom,
    WhatAddColor,
    WhatNoBackground,
    WhatBrushGlyph,
    WhatEditSwatch,
    WhatEditDone,
    WhatEditCancel,
    ColumnsField,
    RowsField,
    SizeCells,
    SizeTimes,
    SizePixels {
        w: u64,
        h: u64,
    },
    CellShape,
    CellShapeTip,
    SizeAtLeast,
    SizeAtMost {
        max: u32,
    },
    SizeAtLimit {
        limit: u64,
    },
    SizeLabel {
        cols: u32,
        rows: u32,
    },
    EachCell {
        w: u32,
        h: u32,
    },
    EachCellSquare {
        w: u32,
        h: u32,
        glyph_w: u32,
        glyph_h: u32,
    },
    HandleLeft,
    HandleRight,
    HandleTop,
    HandleBottom,
    HandleTopLeft,
    HandleTopRight,
    HandleBottomLeft,
    HandleBottomRight,
    // The mirror axes.
    DragAxisTip,
    MirrorAxisLeftRight,
    MirrorAxisTopBottom,
    // The reference image and the conversions.
    ReferenceImage,
    Convert,
    ConvertReference,
    ConvertImage,
    ConvertPasted,
    ImportImage,
    PasteImage,
    Opacity,
    Visible,
    RemoveReference,
    NoClipboardImage,
    PressToPaste,
    ImportingImage,
    ImageReduced {
        width: u32,
        height: u32,
    },
}

impl Phrase for ToolText {
    fn in_lang(&self, lang: Lang) -> Cow<'static, str> {
        match lang {
            Lang::En => en::tools(self),
            Lang::Fr => fr::tools(self),
        }
    }
}

crate::phrase_display!(ToolText);
