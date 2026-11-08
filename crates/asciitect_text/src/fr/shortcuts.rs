//! French names of the shortcut actions and of the keys.

use std::borrow::Cow;

use crate::ShortcutText;

pub(crate) fn shortcuts(t: &ShortcutText) -> Cow<'static, str> {
    use ShortcutText as S;
    Cow::Borrowed(match t {
        S::ActionNew => "Nouveau",
        S::ActionOpen => "Ouvrir",
        S::ActionSave => "Enregistrer",
        S::ActionSaveAs => "Enregistrer sous",
        S::ActionExport => "Exporter…",
        S::ActionUndo => "Annuler",
        S::ActionRedo => "Rétablir",
        S::ActionCut => "Couper",
        S::ActionCopy => "Copier",
        S::ActionPaste => "Coller",
        S::ActionDelete => "Supprimer la sélection",
        S::ActionSelectAll => "Tout sélectionner",
        S::ActionDeselect => "Désélectionner",
        S::ActionZoomIn => "Zoom avant",
        S::ActionZoomOut => "Zoom arrière",
        S::ActionZoomFit => "Ajuster à la fenêtre",
        S::ActionPencil => "Crayon",
        S::ActionEraser => "Gomme",
        S::ActionLine => "Ligne",
        S::ActionRect => "Rectangle",
        S::ActionBox => "Cadre",
        S::ActionEllipse => "Ellipse",
        S::ActionFill => "Remplissage",
        S::ActionGradient => "Dégradé",
        S::ActionPicker => "Pipette",
        S::ActionSelect => "Sélection rectangulaire",
        S::ActionLasso => "Lasso",
        S::ActionWand => "Baguette magique",
        S::ActionText => "Texte",
        S::ActionBigLetters => "Grandes lettres",
        S::ActionBigPixels => "Gros pixels",
        S::ActionReferenceTool => "Outil de référence",
        S::ActionSwapColors => "Échanger les couleurs",
        S::ActionScreenPicker => "Prélever une couleur à l'écran",
        S::ActionColorToGlyph => "Envoyer la couleur sur le glyphe",
        S::ActionColorToBackground => "Envoyer la couleur sur le fond",
        S::ActionToggleReference => "Afficher ou masquer la référence",
        S::ActionFlipHorizontal => "Retourner horizontalement",
        S::ActionFlipVertical => "Retourner verticalement",
        S::ActionRotateRight => "Pivoter à droite",
        S::ActionRotateLeft => "Pivoter à gauche",
        S::ActionHelp => "Raccourcis et crédits",
        S::ActionSettings => "Réglages",
        S::ModCmd => "Cmd+",
        S::ModCtrl => "Ctrl+",
        S::ModShift => "Maj+",
        S::KeyEnter => "Entrée",
        S::KeyEsc => "Échap",
    })
}
