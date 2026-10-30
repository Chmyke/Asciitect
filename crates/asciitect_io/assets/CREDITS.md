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

## Bibliothèque de polices

Dix polices sont proposées sans fichier (`builtin_fonts()`, `crates/asciitect_io/src/builtin.rs`).
Neuf d'entre elles sont des fichiers `.asciifont` du dossier `library/` ; Font8x8 est
`default.asciifont`. Tous sont embarqués dans le programme. Les polices sont converties au moment
du développement, jamais à l'exécution.

- **Conversion** : `cargo run -p asciitect_io --example gen_library` relit les sources de
  `library-src/` et réécrit les neuf fichiers de `library/` (les mêmes octets à chaque exécution).
  Les tests de cet exemple vérifient que les fichiers livrés sont ceux que les sources donnent et
  que des glyphes connus sortent pixel pour pixel. Font8x8 est à part : `default.asciifont`
  (voir plus haut), inchangé.
- **Sources** : lues le 2026-10-17 aux adresses officielles et gardées dans `library-src/`, avec
  leur licence. Chaque fichier du dépôt est identique, octet pour octet, au fichier téléchargé.
- **Crédits** : la phrase de chaque police est dans `builtin.rs` et s'affiche dans la fenêtre
  d'aide. `library/NOTICES.txt` la reprend avec l'adresse de la source et les textes de licence ;
  `scripts/notices.ps1` recopie ce fichier dans `packaging/THIRD-PARTY-NOTICES.txt`. Un test de
  `builtin.rs` échoue si une phrase manque dans `NOTICES.txt`, si les textes de licence de
  Cozette et de Spleen n'y sont pas recopiés tels quels, ou si une police est ajoutée sans
  crédit qui la nomme.

### Unscii 8 et Unscii 16

- Auteur : viznut (Ville-Matias Heikkilä), Unscii 2.1. Source : http://viznut.fi/unscii/ ;
  fichiers `unscii-8.hex` et `unscii-16.hex` de cette page.
- Licence : domaine public. La page dit que « unscii-16-full » est sous GPL à cause d'Unifont et que
  les autres variantes sont dans le domaine public ; cette variante n'est **pas** dans le dépôt.
- Cases 8×8 (850 glyphes) et 8×16 (847 glyphes), sans la zone d'usage privé (sous-ensemble
  `SUBSET` de `gen_library`).
- SHA-256 de `library-src/unscii/unscii-8.hex` :
  `03094f7fbab7085cf6a6b624cee61e47e71ce5d0c2f308c2f4436afdc17f776c`.
- SHA-256 de `library-src/unscii/unscii-16.hex` :
  `2642c8b748fa81f24d76772d70c55faa720d98fadfec8133daf89136c5c8bfb1`.

### Fixed 5×8

- Police « misc-fixed » de X11, dont l'extension Unicode est coordonnée par Markus Kuhn
  (université de Cambridge). Les créateurs d'origine ne sont pas documentés.
- Source : page https://www.cl.cam.ac.uk/~mgk25/ucs-fonts.html ; archive
  https://www.cl.cam.ac.uk/~mgk25/download/ucs-fonts.tar.gz (880 848 octets, SHA-256
  `702fd1cdef9123e1871622a897727977c0933a420c50c94198f5bb22de8f0f8a`), dont seul `5x8.bdf` est
  gardé (version `5x8.bdf,v 1.32 2006-01-05`).
- Licence : domaine public. Le fichier porte `COPYRIGHT "Public domain font.  Share and enjoy."` ;
  le générateur refuse de convertir si cette mention disparaît.
- Case 5×8, 1 425 glyphes (tous ceux du BDF, sauf le caractère de contrôle U+0000).
- SHA-256 de `library-src/fixed/5x8.bdf` :
  `a126e263c6ee843e8725fa3ad630879e74d3294493ce7a00f9a9a21ae10fc2f3`.

### CGA Thin 8×8, EGA 8×14, VGA 8×16 et VGA 9×16

- Auteur : VileR, « The Ultimate Oldschool PC Font Pack » v2.2 (2020-11-21), d'après les polices des
  PC d'IBM. Mention de copyright : « (c) 2016-2020 VileR ». Source :
  https://int10h.org/oldschool-pc-fonts/ (téléchargement de `oldschool_pc_font_pack_v2.2_FULL.zip`,
  20 363 861 octets, SHA-256 `21b3c0a3770ef0afc46564760613d7b078f4fcc9ed93db4b829a440b68822e08`,
  MD5 `95561227c894f874127e3776284a0c16`, égal à celui qu'affiche la page).
- Licence : Creative Commons Attribution-ShareAlike 4.0 International,
  https://creativecommons.org/licenses/by-sa/4.0/. `LICENSE.TXT` de l'archive est le texte juridique
  générique, sans nom d'auteur ; le nom et les années viennent de `README.TXT` de l'archive (non
  versionné, SHA-256 `02c3ff012a36c9c220678a515998ebea8b7cbe053d7e1c45003019f01d70b83e`).
- Fichiers du dossier `otb - Bm (linux bitmap)/`, jeu « Plus » (`BmPlus_…`). Chaque police garde
  tous ses glyphes (754, sans les caractères de contrôle) ; aucun glyphe n'est retouché, coupé ni
  redessiné : changer de format n'est pas une adaptation, mais retoucher un glyphe en serait une.
  Un glyphe qui ne tiendrait pas dans la case serait écarté, jamais coupé (aucun n'est dans ce
  cas).
- Cases : 8×8 (CGA Thin), 8×14 (EGA), 8×16 (VGA), 9×16 (VGA 9×16). La hauteur de la case vient des
  métriques de la police, pas de la taille des bitmaps.
- SHA-256 de `library-src/viler/` :
  `BmPlus_IBM_CGAthin.otb` `81606f6fb86678937abadad7ff4dfcd641381029cb94c64b0cc96c19970938c9`,
  `BmPlus_IBM_EGA_8x14.otb` `a6e7954db580d0adb054d7497098021e638df4fdf7738251f4e371d95c635a7e`,
  `BmPlus_IBM_VGA_8x16.otb` `c0dd65b2a3cf60f018b185b608d95f460278f39ed2362c5db9809680cc886f8e`,
  `BmPlus_IBM_VGA_9x16.otb` `968712552431087ba9e2d5942e2de46e1f79f8b367fa28ebb852cd9d00f8992b`,
  `LICENSE.TXT` `9348ddfd44da5a127c59141981954746a860ec8e03e0412cf3af7134af0f97e2`.
- À trancher avant Steam (spec `2026-10-17-polices-fournies-design.md`, partie 4) : la licence
  interdit toute protection technique qui empêcherait de copier la police.

### Cozette

- Auteur : Ines, version 1.30.0. Source : https://github.com/the-moonwitch/Cozette ; fichiers
  `cozette.bdf` et `LICENSE` de la publication `v.1.30.0`.
- Licence : MIT. Titulaire, d'après le fichier `LICENSE` : « Copyright (c) 2020, Ines
  <ines@moonwit.ch> » (l'en-tête du BDF dit « (c) 2020-2025 Ines »). Le texte est recopié dans
  `NOTICES.txt`.
- Case 6×13, 977 glyphes des 6 046 du BDF : sous-ensemble `SUBSET`, sans les caractères de double
  largeur ni la zone d'usage privé. Un glyphe qui dépasse la case d'une seule colonne à droite
  (233 glyphes du sous-ensemble, dont `█`, `4` et `q`) est coupé à cette colonne ; un glyphe qui
  dépasse davantage, ou ailleurs qu'à droite, est écarté. La licence MIT permet cette modification.
- SHA-256 de `library-src/cozette/cozette.bdf` :
  `8d740166af3a14053773ac7a8846bf288c8818a44f73ab28d4725d91b03a5639`.
- SHA-256 de `library-src/cozette/LICENSE` :
  `5d7f0dad37ceef2dc1e9c23e85fbf18629c4eaffe9a919fa4f5b618b46766d23`.

### Spleen 12×24

- Auteur : Frederic Cambus, version 2.2.0. Source : https://github.com/fcambus/spleen ;
  archive https://github.com/fcambus/spleen/releases/download/2.2.0/spleen-2.2.0.tar.gz
  (660 902 octets, SHA-256 `ec42925c6b56d2138c862b2f97147c872e472f674bf03423417d827a08d69a89`),
  dont `spleen-12x24.bdf` et `LICENSE` sont gardés.
- Licence : BSD 2-Clause, « Copyright (c) 2018-2026, Frederic Cambus ». Le texte est recopié dans
  `NOTICES.txt`.
- Case 12×24, 925 glyphes (tous ceux du BDF, sauf le caractère de contrôle U+0000).
- SHA-256 de `library-src/spleen/spleen-12x24.bdf` :
  `181989f2c5f47b34c2474cd424b387b0002aa77fc970e59ee31e16733af24687`.
- SHA-256 de `library-src/spleen/LICENSE` :
  `f33fe8679d5b2abecc4f1313ce6c6bfa58262964de5f7bca146596a7318047af`.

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

## Polices FIGlet et TOIlet (grandes lettres)

Dix-huit polices servent aux grandes lettres de l'outil Texte (`figlet::bundled()`,
`crates/asciitect_io/src/figlet.rs`). Elles sont embarquées dans le programme, bureau et web
(307 735 octets en tout), et rangées dans `figlet/`, **identiques octet pour octet** aux
fichiers téléchargés le 2026-10-30 aux adresses du tableau (en-têtes et commentaires intacts).
`.gitattributes` les marque `-text` : git ne touche jamais à leurs fins de ligne. Recherche des
licences : `research_notes/Polices FIGlet/licences.md`.

- **FIGlet 2.2.5**, quinze polices : dépôt https://github.com/cmatsuoka/figlet, dossier `fonts/`
  (pas les copies de figlet.js, qui diffèrent). Licence BSD 3-Clause de la distribution (adoptée
  à la 2.2.3, « as agreed by FIGlet authors ») ; Debian range les polices sous cette licence. Les
  polices de Glenn Chappell ajoutent : « Permission is hereby given to modify this font, as long
  as the modifier's name is placed on a comment line. » Banner (Ryan Youck) ne porte aucune
  permission : la licence de la distribution la couvre. Obligations : garder les commentaires
  des fichiers, reproduire la notice ci-dessous avec le programme (fait dans
  `library/NOTICES.txt`, que `scripts/notices.ps1` recopie dans
  `packaging/THIRD-PARTY-NOTICES.txt`), ne pas se servir du nom des auteurs pour promouvoir
  Asciitect.
- **TOIlet**, trois polices : dépôt https://github.com/cacalabs/toilet, dossier `fonts/`. Chaque
  en-tête donne la WTFPL version 2 (Sam Hocevar ; Pagga avec pagga). Les trois fichiers sont du
  texte UTF-8 à la source, non compressés : aucun n'a eu besoin d'être décompressé.
- Contrôle : `tests/figlet.rs` échoue si une police de `bundled()` n'a pas ici sa ligne, son
  adresse, sa licence et une empreinte SHA-256 égale à ses octets, ou si les deux textes de
  licence manquent ici ou dans `NOTICES.txt`.

| Police | Fichier | Octets | Source | Licence | SHA-256 |
|---|---|---|---|---|---|
| Standard | `standard.flf` | 28 521 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/standard.flf | BSD-3-Clause | `42df7980ad15f73699b0272633882811e3b6b79699e67cd79f40893d2fe310c1` |
| Big | `big.flf` | 26 384 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/big.flf | BSD-3-Clause | `0065328daf2a6eb49ff274f8d27a195e7b748cb51cad992b0aa96839ccb5169d` |
| Slant | `slant.flf` | 15 520 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/slant.flf | BSD-3-Clause | `776d70bf97e03e5753690bad342eb02f989b12571b018fa87dd3a67c8d16dc42` |
| Small | `small.flf` | 12 235 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/small.flf | BSD-3-Clause | `c275f3cf053af2eec87804fe60ad5cc865dbb25ea65d5cbbe09a27f332c714f0` |
| Block | `block.flf` | 24 438 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/block.flf | BSD-3-Clause | `4e9d3c11d20dd8ad25f7eef6e150670f4fdfe080a3946b4a87c32ee83a68241a` |
| Banner | `banner.flf` | 31 897 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/banner.flf | BSD-3-Clause | `7312d534e44dbc1d5768ea34e588a8c58aad1842faa9bd721a472db561cb2522` |
| Lean | `lean.flf` | 28 596 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/lean.flf | BSD-3-Clause | `eb1e27c93b5824e913ee2b1f8f1dc2d611227b47af471b50430c4b6060995fb2` |
| Shadow | `shadow.flf` | 13 365 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/shadow.flf | BSD-3-Clause | `4e541014c689d8f4b2e380054bcedb2236a0c975af37b4989147e773301e342f` |
| Small Slant | `smslant.flf` | 12 226 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/smslant.flf | BSD-3-Clause | `e12d429773ee1be01617ba0b11c368c5be90fb84770616827a6f9e385119dfc0` |
| Small Shadow | `smshadow.flf` | 10 832 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/smshadow.flf | BSD-3-Clause | `ed037c8cec54ba091db1de4cc5fca79f3ed093ac419f373fb1631d0ed60d0cbf` |
| Script | `script.flf` | 15 371 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/script.flf | BSD-3-Clause | `2cdabe1d9f8951d1e4678e9dc32a6f004f7e0098351cbe388fb149a2825bd586` |
| Small Script | `smscript.flf` | 11 274 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/smscript.flf | BSD-3-Clause | `72c57c300800e778185cd107f3f8447f78763057bf4b4063abea5494ee1d8ee0` |
| Mini | `mini.flf` | 9 102 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/mini.flf | BSD-3-Clause | `b5d0194157641407cb0d513f9fab2abf0c4b2c436f8c238a34d718b3911fa54b` |
| Bubble | `bubble.flf` | 19 926 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/bubble.flf | BSD-3-Clause | `3e28f6fdc97e4e296de1b6fb08566c782f978c5912d6e53a957fa92ac8519c13` |
| Digital | `digital.flf` | 15 139 | https://raw.githubusercontent.com/cmatsuoka/figlet/master/fonts/digital.flf | BSD-3-Clause | `dd3c2688add36c72f179778032a48a32b5c5b6fef65013bc1cb6fb6383d1bcbd` |
| Future | `future.tlf` | 6 136 | https://raw.githubusercontent.com/cacalabs/toilet/master/fonts/future.tlf | WTFPL | `d3f82bef2625e99b750e81f230d5f4d2b122eb621250e94d2c5317da3e039682` |
| Pagga | `pagga.tlf` | 9 825 | https://raw.githubusercontent.com/cacalabs/toilet/master/fonts/pagga.tlf | WTFPL | `ac5693a0d48e73bc0ef816755fcb0ff04631fcc0a40ed35f22e21dfdafbbede2` |
| Small Block | `smblock.tlf` | 16 948 | https://raw.githubusercontent.com/cacalabs/toilet/master/fonts/smblock.tlf | WTFPL | `53f60d05c830b49ec2b9efcf58ec83bc1e8df075ef9f9416ab4896136d93ef9c` |

Notice de FIGlet (fichier `LICENSE` du dépôt) :

```text
Copyright (C) 1991, 1993, 1994 Glenn Chappell and Ian Chai
Copyright (C) 1996, 1997, 1998, 1999, 2000, 2001 John Cowan
Copyright (C) 2002 Christiaan Keet
Copyright (C) 2011 Claudio Matsuoka
All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:

1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.
3. Neither the name of the copyright holders nor the names of their
   contributors may be used to endorse or promote products derived
   from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS
FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE
COPYRIGHT HOLDERS OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING,
BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS
OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR
TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE
USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

Texte de la WTFPL (fichier `COPYING` du dépôt de TOIlet) :

```text
            DO WHAT THE FUCK YOU WANT TO PUBLIC LICENSE
                    Version 2, December 2004

 Copyright (C) 2004 Sam Hocevar <sam@hocevar.net>

 Everyone is permitted to copy and distribute verbatim or modified
 copies of this license document, and changing it is allowed as long
 as the name is changed.

            DO WHAT THE FUCK YOU WANT TO PUBLIC LICENSE
   TERMS AND CONDITIONS FOR COPYING, DISTRIBUTION AND MODIFICATION

  0. You just DO WHAT THE FUCK YOU WANT TO.
```
