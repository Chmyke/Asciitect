# Ressources fournies avec Asciitect

## Palette par défaut

- Resurrect 64, par Kerrie Lake (https://lospec.com/palette-list/resurrect-64).
- Utilisation libre ; l'autrice est citée ici et dans la fenêtre des crédits.
- Valeurs recopiées dans `crates/asciitect_core/src/color.rs`.

## default.asciifont

- Origine : jeu de glyphes 8×8 « font8x8 » de Daniel Hepper, d'après les polices VGA d'IBM
  et le travail de Marcel Sondaar.
- Licence des glyphes : domaine public (mention « License: Public Domain » dans le fichier
  d'origine, https://github.com/dhepper/font8x8).
- Conversion : `examples/gen_default_font.rs`, à partir de la crate Rust `font8x8` 0.3.1
  (licence MIT), utilisée seulement pour générer ce fichier.
- Redistribution et modification : autorisées sans condition.
