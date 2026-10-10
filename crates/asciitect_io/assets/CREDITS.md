# Ressources fournies avec Asciitect

## Palette par défaut

- Resurrect 64, par Kerrie Lake (https://lospec.com/palette-list/resurrect-64).
- Utilisation libre ; l'autrice est citée ici et dans la fenêtre des crédits.
- Valeurs recopiées dans `crates/asciitect_core/src/color.rs`.

## default.asciifont

- Origine : jeu de glyphes 8×8 « font8x8 » de Daniel Hepper, d'après les polices VGA d'IBM
  et le travail de Marcel Sondaar.
- Contenu : ASCII imprimable (U+0020–U+007E), latin-1 (U+00A0–U+00FF), filets de boîte
  (U+2500–U+257F) et blocs (U+2580–U+259F), soit 351 glyphes tirés des jeux `basic`, `latin`,
  `box` et `block` de font8x8 ; l'identifiant de chaque glyphe est son point de code.
- Licence des glyphes : domaine public (mention « License: Public Domain » dans le fichier
  d'origine, https://github.com/dhepper/font8x8).
- Conversion : `examples/gen_default_font.rs`, à partir de la crate Rust `font8x8` 0.3.1
  (licence MIT), utilisée seulement pour générer ce fichier.
- Redistribution et modification : autorisées sans condition.

## Bibliothèque Font8x8

- « Font8x8 8×8 » reprend `default.asciifont` sans modification.
- « Font8x8 Tall 8×16 » est une variante dérivée par duplication verticale de chaque ligne
  de pixels. Elle ne prétend pas reproduire une autre famille typographique.
- Ces deux variantes conservent le statut de domaine public des glyphes d'origine.

## Police de test Abel-Regular.ttf

- Abel Regular, © 2011 Matthew Desmond ; nom réservé « Abel ».
- Source : [Google Fonts, dossier Abel](https://github.com/google/fonts/tree/main/ofl/abel),
  fichier original téléchargé sans modification le 9 octobre 2026.
- Licence SIL Open Font License 1.1, reproduite intégralement dans `Abel-OFL.txt`.
  Redistribution autorisée avec cette licence ; les modifications ne doivent pas utiliser
  le nom réservé sans permission. La police n'est pas vendue seule.
- Cette ressource sert uniquement aux tests automatiques de l'import TTF ; elle n'est pas
  intégrée à la bibliothèque visible de l'application.
- SHA-256 : `8809dcad25318225052f88333e208c5aad4adcb7b2c934c135735ec19aa410b4`.

## Conversion des polices

- [ttf-parser 0.25.1](https://docs.rs/ttf-parser/0.25.1/ttf_parser/struct.Face.html) lit les
  tables et contours sans allocation ; [ab_glyph_rasterizer 0.1.10](https://docs.rs/ab_glyph_rasterizer/0.1.10/ab_glyph_rasterizer/struct.Rasterizer.html)
  convertit les contours en couverture. Ces bibliothèques Rust sont utilisables sans accès
  réseau ni police installée dans le système. Licences : MIT ou Apache-2.0 pour ttf-parser,
  Apache-2.0 pour ab_glyph_rasterizer.
- L'import conserve les caractères Unicode non contrôles mappés par la police, y compris
  leurs alias et les plans supplémentaires. Les glyphes sont classés par codepoint ; leur
  identifiant correspond à ce codepoint. La première face d'une collection est utilisée.
- Hauteur exprimée en pixels par em ; ligne de base commune, boîte ascendant/descendant
  centrée verticalement, avance centrée horizontalement. Les pixels débordants sont coupés.
- Limites explicites : fichier de 16 Mio, cellule de 1 à 64 pixels par côté, hauteur de
  rasterisation strictement positive et au plus 256, seuil de 1 à 255, 65 536 caractères,
  64 Mi pixels cumulés de sortie et de rasterisation, raster de 1 024 pixels par côté,
  8 192 commandes de contour par glyphe, 4 Mi commandes cumulées, 64 tables de caractères.
  Tout dépassement rejette l'import entier avec une erreur, sans changer le document.
