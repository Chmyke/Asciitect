# Polices fournies — candidats, licences, couverture

Date : 2026-10-17. Recherche pour la spec `docs/superpowers/specs/2026-10-17-polices-fournies-design.md`
(partie 4, « Les polices »). Amiga, C64 et Atari exclus d'office (décision de Mickaël).

**Légende** : **[vérifié]** = lu à la source (fichier de licence ou page officielle de la police) ;
**[déduit]** = conclu de faits vérifiés ; **[secondaire]** = lu ailleurs qu'à la source (paquet de
distribution, catalogue) ; **[non établi]** = pas trouvé. Aucune police ni archive n'a été
téléchargée : seuls des fichiers de licence, des README et des pages web ont été lus.

---

## 1. Résumé

### La liste proposée (10 polices)

| # | Police | Case | Licence | Cadres / blocs | Pourquoi |
|---|---|---|---|---|---|
| 1 | **Font8x8** (actuelle) | 8×8 | Domaine public | Oui, complets | Police par défaut, inchangée (décision de la spec) |
| 2 | **Unscii 8** (viznut) | 8×8 | Domaine public | Oui, complets [déduit] + PETSCII, télétexte, « legacy computing » | Conçue pour l'art en caractères ; le jeu graphique le plus riche |
| 3 | **IBM CGA** (VileR, jeu « Plus ») | 8×8 | CC BY-SA 4.0 | **Partiels** : jeu du PC | Le 8×8 épais des écrans CGA, bien distinct de Font8x8 |
| 4 | **Fixed 5×8** (X11, M. Kuhn) | 5×8 | Domaine public | **Partiels** : jeu du PC [déduit] | La toute petite |
| 5 | **Cozette** | 6×13 | MIT | Oui, complets + legacy computing [vérifié] | Petite, arrondie, moderne |
| 6 | **IBM EGA 8×14** (VileR, Plus) | 8×14 | CC BY-SA 4.0 | **Partiels** : jeu du PC | L'EGA, la hauteur intermédiaire |
| 7 | **Unscii 16** (viznut) | 8×16 | Domaine public | Oui, complets [déduit] + mêmes extras qu'Unscii 8 | Le 8×16 moderne et net, avec tous les graphismes |
| 8 | **IBM VGA 8×16** (VileR, Plus) | 8×16 | CC BY-SA 4.0 | **Partiels** : jeu du PC | LA police de l'art ANSI et du DOS |
| 9 | **IBM VGA 9×16** (VileR, Plus) | 9×16 | CC BY-SA 4.0 | **Partiels** : jeu du PC | Le vrai mode texte VGA : cadres raccordés sur 9 points |
| 10 | **Spleen 12×24** | 12×24 | BSD-2-Clause | Oui (déclaré par le README) | La grande, style terminal net |

Variété obtenue : sept tailles de case (5×8, 6×13, 8×8, 8×14, 8×16, 9×16, 12×24) et cinq allures
(PC rétro ×4, terminal net, arrondie, graphique riche, toute petite).

**« Partiels : jeu du PC »** veut dire : les filets et blocs de la page de code 437 / WGL4, soit
40 des 128 filets (`─│┌┐└┘├┤┬┴┼`, doubles `═║╔╗╚╝╠╣╦╩╬`, mixtes `╒╓╕╖╘╙╛╜╞╟╡╢╤╥╧╨╪╫`) et 8 des 32
blocs (`▀▄█▌▐░▒▓`). Manquent : coins arrondis `╭╮╯╰`, traits gras `━┃`, pointillés, quarts de case
`▖▗▘▝▚▞`, huitièmes `▁▂▃▅▆▇`. La ligne d'aperçu prévue par la spec, `┌─┬─┐ ╔═╗ ░▒▓█ ▀▄▌▐ éàçü`,
tient **entièrement** dans ce jeu. Mais le test prévu en partie 6 de la spec (« U+2500–U+257F et
U+2580–U+259F » entiers) échouerait pour ces cinq polices : il faut une troisième catégorie
« cadres et blocs du PC » (voir questions ouvertes, Q1).

### Nombre de glyphes et poids

| Police | Glyphes, jeu entier | Avec sous-ensemble conseillé |
|---|---|---|
| Font8x8 | 351 [vérifié, projet] | 351 |
| Unscii 8 | ~3 000 (famille : ~3 240 [secondaire]) | ~900 |
| IBM CGA Plus | 782 [vérifié] | 782 |
| Fixed 5×8 | ~1 000 [non établi] | ~1 000 |
| Cozette | ~5 000 à 6 000 [estimation grossière d'après la table officielle] | ~900 |
| IBM EGA 8×14 Plus | 782 | 782 |
| Unscii 16 | ~3 000 | ~900 |
| IBM VGA 8×16 Plus | 782 | 782 |
| IBM VGA 9×16 Plus | 782 | 782 |
| Spleen 12×24 | 450 à 1 000 [secondaire] | ~1 000 |
| **Total** | **~17 000** | **~8 000** |

Poids, mesuré sur l'existant : `default.asciifont` (351 glyphes 8×8, format texte) fait
36 972 octets, **3 867 octets en gzip -9** (≈ 11 octets par glyphe 8×8), 2 779 en brotli. En
extrapolant à la surface des cases (estimation grossière, à remplacer par le test de poids) :
**~290 Ko compressés pour la liste entière, ~165 Ko avec sous-ensembles.** La borne de la spec est
~300 Ko : le jeu entier passerait de justesse, le sous-ensemble laisse de la marge. **Conseil :
sous-ensemble pour Unscii 8, Unscii 16 et Cozette** (ASCII, latin-1, latin étendu A, filets,
blocs, formes géométriques U+25A0–U+25FF, « Symbols for Legacy Computing » U+1FB00–U+1FBFF ;
sans la zone d'usage privé ni les icônes Nerd Font). Les polices VileR (782) et Spleen restent
entières.

### Avertissements de licence à retenir

1. **CC BY-SA 4.0 (les quatre polices IBM de VileR).** Convertir le format **n'est pas** une
   adaptation (licence, §2(a)(4) ; FAQ Creative Commons) : il suffit de créditer. Retoucher des
   glyphes en fait une adaptation : **le fichier de police modifié** doit rester sous CC BY-SA, **pas
   le programme**. Point à trancher : l'interdiction des « mesures techniques » (§2(a)(5)(C)) si
   la version Steam utilise la protection DRM de Steam (Q2).
2. **MIT (Cozette) et BSD-2 (Spleen)** : recopier la notice de copyright et le texte de licence
   dans `THIRD-PARTY-NOTICES.txt`.
3. **Domaine public (Font8x8, Unscii, Fixed)** : aucune obligation ; crédit par courtoisie.
4. Hors liste mais à savoir : **Terminus** (OFL avec nom réservé « Terminus Font ») devrait être
   **renommée** une fois convertie ; **Unscii-16-full** est GPL, à ne pas confondre avec Unscii 16.

---

## 2. La liste en détail

### 2.1 Font8x8 — 8×8 (déjà livrée)

- **Auteur** : Daniel Hepper, d'après les polices VGA d'IBM et le travail de Marcel Sondaar.
- **Licence** : domaine public, déjà vérifiée et documentée dans
  `crates/asciitect_io/assets/CREDITS.md` (source : https://github.com/dhepper/font8x8).
- **Couverture** : 351 glyphes, ASCII, latin-1, filets U+2500–U+257F et blocs U+2580–U+259F complets.
- **Note** : reste la police d'un nouveau dessin. Elle ressemble beaucoup à la police 8×8 du BIOS
  IBM : c'est pourquoi « IBM BIOS » de VileR n'est **pas** proposée (doublon) et qu'IBM CGA
  (traits épais) la remplace.

### 2.2 Unscii 8 et Unscii 16 — 8×8 et 8×16

- **Auteur** : viznut (Ville-Matias Heikkilä). Version courante 2.1 (sources `unscii-2.1-src.tar.gz`).
- **Licence** [vérifié, http://viznut.fi/unscii/] : « unscii-16-full » est sous GPL à cause
  d'Unifont ; **toutes les autres variantes sont dans le domaine public** (texte de la page).
- **Obligations** : aucune. Crédit conseillé : « Unscii by viznut, public domain,
  http://viznut.fi/unscii/ ».
- **Formats** [vérifié] : bitmap **.hex** (format d'Unifont : une ligne par glyphe, trivial à lire
  au moment de la génération) et PCF (sans les caractères au-delà de U+FFFF) ; vectoriel TTF,
  OTF, WOFF. Pas de BDF mentionné.
- **Variantes** [vérifié] : unscii-8, unscii-16, unscii-8-tall (8×16 doublé), unscii-8-thin
  (traits d'un pixel), unscii-8-alt, unscii-8-mcr (rétrofuturiste), unscii-8-fantasy, et
  unscii-16-full (GPL, **à exclure**).
- **Couverture** :
  - « Symbols for Legacy Computing » (U+1FB00…) [vérifié] : viznut a fait partie de ceux qui ont
    obtenu l'ajout de 214 caractères graphiques dans Unicode 13 ; Unscii les dessine.
  - Zone d'usage privé [vérifié] : U+E080–E0FF mosaïques télétexte, U+E100… PETSCII, mosaïques
    lisses, trames, coins arrondis ; U+E800… jonctions et motifs ; U+EC00… petits dessins.
  - Filets et blocs : présents sur l'image de démonstration de la page ; complétude **[déduit]**,
    très probable vu l'objet de la police. Latin-1 : **[déduit]**. À confirmer par le test de
    couverture au moment de la conversion.
  - Nombre : ~3 240 glyphes pour la famille [secondaire : vignette du paquet R « lofifonts »].
- **Allure** : neutre, lisible, pensée pour l'art en caractères et les terminaux ; les formes de
  la version 8 s'inspirent de nombreuses machines 8 bits (dont Amiga, C64, Atari, PC IBM), celles
  de la version 16 de Fixedsys, VGA, X11, Monaco, VT420. **Mérite sa place** : c'est la police
  « faite pour Asciitect », avec le plus grand choix de signes graphiques.
- **Sous-ensemble conseillé** : voir le résumé ; la zone d'usage privé serait invisible dans un
  texte exporté hors d'Asciitect (Q3).

### 2.3 Les polices IBM de VileR — CGA 8×8, EGA 8×14, VGA 8×16, VGA 9×16

- **Source** : « The Ultimate Oldschool PC Font Pack », VileR, https://int10h.org/oldschool-pc-fonts/
  (licence lue sur https://int10h.org/oldschool-pc-fonts/readme/, section « Legal Stuff »,
  signée « VileR, 2020-07 »).
- **Licence** [vérifié] : « The font files in this pack (TTF and FON remakes and enhancements) are
  my own work », sous **Creative Commons Attribution-ShareAlike 4.0 International**. VileR précise
  qu'il **ne revendique aucun droit sur les données bitmap d'origine** (« I do not claim any
  rights to the original raster binary data charsets ») et que, selon lui, les dessins bitmap
  bruts ne sont pas protégeables aux États-Unis, contrairement aux fichiers .fon ou TrueType.
- **Pas de FAQ sur l'usage dans un logiciel** [vérifié] : la page n'a que neuf questions ; aucune
  ne parle de jeux, d'applications ni d'usage commercial. Le résumé de VileR dit : partage et
  adaptation libres « for any purpose » ; crédit obligatoire (« my handle "VileR" and a link to
  this site's Home page ») ; adaptations diffusées sous une licence compatible ; aucune garantie.
- **Ce que CC BY-SA 4.0 oblige ici** (texte de la licence lu sur
  https://creativecommons.org/licenses/by-sa/4.0/legalcode.en, et FAQ
  https://creativecommons.org/faq/) :
  - **Conversion de format seule = pas une adaptation.** §2(a)(4) : la licence autorise l'usage
    « in all media and formats » et les modifications techniques nécessaires, et précise que ces
    modifications ne produisent **jamais** de « Adapted Material ». La FAQ CC le redit : changer
    de format n'est pas une adaptation. → Convertir en `.asciifont` sans toucher aux glyphes
    n'entraîne **que** l'obligation de crédit (§3(a)) : nom de l'auteur, mention de copyright,
    renvoi à la licence (nom + lien), renvoi à l'absence de garantie, lien vers la source,
    et indication si le matériau a été modifié. Le §3(a)(2) permet de le faire « in any reasonable
    manner » (fenêtre des crédits + `THIRD-PARTY-NOTICES.txt` suffisent).
  - **Garder un sous-ensemble** (retirer des glyphes) : la licence autorise le partage « en tout
    ou en partie » ; à signaler dans le crédit. Inutile ici : on garde les 782 glyphes.
  - **Retoucher ou ajouter des glyphes** (par exemple compléter `╭╮━▖`) = adaptation. Le
    partage impose alors (§3(b)) que **la police modifiée** soit sous CC BY-SA 4.0 (ou licence
    compatible, GPLv3 dans un seul sens), avec mention des changements. **Le programme n'est pas
    touché** : la FAQ CC dit que le partage à l'identique ne s'applique qu'à l'œuvre modifiée,
    pas à la compilation ou à l'ensemble qui la contient ; Asciitect n'est pas dérivé de la
    police, il la transporte. En pratique : publier le `.asciifont` modifié sous CC BY-SA
    (dossier de l'installation, dépôt ou site), avec son crédit.
  - **Pas de restriction en aval** (§2(a)(5)(C)) : on ne peut ni ajouter de conditions ni
    appliquer de « mesure technique efficace » qui empêche le destinataire d'exercer ses droits
    sur la police. La FAQ CC précise que mettre l'œuvre dans un format peu accessible n'est pas
    une violation, mais qu'une plateforme à DRM qui restreint la copie en est une sans accord de
    l'auteur. → Voir Q2 (DRM Steam, conditions d'utilisation Steam).
  - **Crédit proposé** : « IBM VGA 8×16 — d'après The Ultimate Oldschool PC Font Pack de VileR
    (https://int10h.org/oldschool-pc-fonts/), licence CC BY-SA 4.0
    (https://creativecommons.org/licenses/by-sa/4.0/), sans garantie. Converti au format
    Asciitect sans modification des glyphes. Dessin d'origine : IBM. »
- **Formats** [vérifié] : TrueType « Px » (contours qui suivent la grille de pixels, pixels
  carrés), « Mx » (TTF avec bitmaps intégrés), « Ac » (rapport d'aspect d'origine, pixels non
  carrés), « Bm » bitmap : **.fon** (Windows, jeu 437 seulement) et **.otb** (Bm437 et BmPlus),
  « Web » WOFF. **Pour Asciitect** : Px (pixels carrés) ou BmPlus (.otb). La conversion des Px par
  l'import TTF existant (ttf-parser + rasterisation) à la taille native devrait rendre les pixels
  exacts **[déduit, à vérifier par un test au moment de la génération]**. Les « Ac » ne servent à
  rien : Asciitect a des pixels carrés.
- **Jeux de caractères** [vérifié] : « 437 » = les 256 caractères de la page de code 437 ;
  « Plus » = 782 caractères, toute la plage WGL4 (latin étendu, grec, cyrillique, hébreu,
  symboles). Les quatre polices proposées existent en Plus [vérifié, liste des polices
  https://int10h.org/oldschool-pc-fonts/fontlist/]. **Prendre Plus** : la page 437 n'a pas
  `À Â Ê Î Ô Û È Ë Ï Œ`, Plus a tout le latin-1. (Plus déplace quelques glyphes grecs et
  mathématiques de la page 437 vers d'autres points de code ; sans effet chez nous, puisque tout
  est indexé par point de code.)
- **Filets et blocs** : jeu du PC (437/WGL4) **[déduit]** ; Plus en ajoute peut-être quelques-uns
  **[non établi]**.
- **Les quatre retenues** [vérifié, tailles] :
  - **IBM CGA** 8×8 : la police épaisse (traits doubles) de la carte CGA. Distincte de Font8x8.
  - **IBM EGA 8×14** : la hauteur EGA, entre 8×8 et 8×16.
  - **IBM VGA 8×16** : la référence de l'art ANSI (visionneuses, BBS).
  - **IBM VGA 9×16** : le vrai mode texte 80 colonnes ; la 9ᵉ colonne prolonge les filets
    (raccord continu des cadres) **[déduit de la conception du VGA, à vérifier sur les glyphes]**.
- **Autres en réserve** : IBM MDA 9×14 (texte vert des PC monochromes), IBM VGA 8×14,
  IBM CGAthin 8×8, IBM BIOS 8×8 (doublon de Font8x8), IBM XGA-AI 12×20 (Plus). Les variantes
  « -2x » (VGA 8×16-2x = 16×16) ne sont que des agrandissements.

### 2.4 Fixed 5×8 — 5×8 (polices « misc-fixed » de X11)

- **Auteur** : créateurs d'origine non documentés ; extension Unicode coordonnée par Markus Kuhn.
- **Licence** [vérifié, https://www.cl.cam.ac.uk/~mgk25/ucs-fonts.html] : la plupart des fichiers
  BDF d'origine portent `COPYRIGHT "Public domain font.  Share and enjoy."` ; les contributeurs
  de l'extension ont accepté de ne pas changer ces mentions. → domaine public. **Précaution** : le
  générateur doit vérifier la propriété `COPYRIGHT` du fichier `5x8.bdf` réellement utilisé
  (la page dit « la plupart »).
- **Obligations** : aucune.
- **Format** : BDF (texte). Tailles : 5×7, 5×8, 6×9, 6×10, 6×12, 6×13, 7×13, 7×14, 8×13, 9×15,
  9×18, 10×20 (plus gras et obliques pour certaines) [vérifié].
- **Couverture** [vérifié] : toutes les tailles couvrent ISO 8859-1 à 5, 7 à 10, 13 à 15, les pages
  de code 437, 850, 1251, 1252, WGL4, KOI8-R et les graphismes VT100 ; 6×13, 8×13, 9×15, 9×18 et
  10×20 couvrent beaucoup plus. → latin-1 complet, filets et blocs du jeu PC **[déduit]**.
  Nombre de glyphes du 5×8 **[non établi]**, de l'ordre du millier.
- **Allure** : sobre, très dense ; la seule vraiment minuscule de la liste avec des cadres et des
  blocs (Spleen 5×8 n'a pas de blocs, voir 3.1). Alternative de même licence : Fixed 6×10.

### 2.5 Cozette — 6×13

- **Autrice** : Samhain (slavfox), dépôt aujourd'hui https://github.com/the-moonwitch/Cozette
  (l'ancienne adresse slavfox/Cozette y renvoie).
- **Licence** [vérifié, fichier LICENSE] : **MIT**, « Copyright (c) 2020 Samhain
  <samhain@moonwit.ch> & contributors ».
- **Obligations** : inclure la notice de copyright et le texte de la licence dans toute copie ou
  partie substantielle → `THIRD-PARTY-NOTICES.txt` et fenêtre des crédits.
- **Formats** [vérifié, README] : BDF, OTB, PSF, FNT (normal et HiDPI ×2), TTF vectoriel,
  .dfont.
- **Case** [vérifié] : boîte de 6×13 (chasse moyenne 5 px). Version HiDPI ×2 (12×26 [déduit]).
- **Couverture** [vérifié, table `img/charmap.txt`] : filets U+2500–257F quasi complets, blocs
  U+2580–259F complets, latin-1 complet, « legacy computing » ~250 sur 256 ; plus braille,
  Powerline, icônes Nerd Font. Total estimé à ~5 000–6 000 (lecture grossière de la table).
- **Allure** : petite, ronde et douce, très lisible ; la plus « mignonne » de la liste.
  **Mérite sa place** ; sous-ensemble conseillé (les icônes ne servent pas à l'art ASCII).

### 2.6 Spleen 12×24 — 12×24

- **Auteur** : Frederic Cambus, https://github.com/fcambus/spleen.
- **Licence** [vérifié, fichier LICENSE] : **BSD-2-Clause**, « Copyright (c) 2018-2026, Frederic
  Cambus ».
- **Obligations** : une redistribution sous forme binaire doit reproduire la notice, les deux
  conditions et l'avertissement dans la documentation ou les documents fournis →
  `THIRD-PARTY-NOTICES.txt`.
- **Formats** [vérifié] : BDF (source de chaque taille) ; les archives de version ajoutent PCF,
  PSF, OTB, OTF, WOFF, WOFF2, .dfont, .fon.
- **Tailles** [vérifié] : 5×8, 6×12, 8×16, 12×24, 16×32, 32×64.
- **Couverture** [vérifié, README] : toutes les tailles sauf 5×8 et 6×12 ont latin-1, latin
  étendu A, **Box Drawing, Block Elements**, braille ; la page de code 437 complète est annoncée
  pour 8×16, 16×32 et 32×64 (rien de précis pour 12×24). Nombre : 450 à 1 000 selon la taille
  [secondaire].
- **Allure** : terminal moderne, net et anguleux. **Mérite sa place** comme grande case.
  Variantes possibles : Spleen 16×32 (437 complète confirmée) si l'on veut plus grand, ou Spleen
  8×16 si l'on préfère un « terminal net » en 8×16.

---

## 3. En réserve (licence vérifiée et correcte, non retenues pour l'instant)

### 3.1 Spleen 5×8 et 6×12
Même licence BSD-2 [vérifié]. **Sans blocs** : 5×8 = ASCII, braille, filets fins seulement ;
6×12 = la même chose plus latin-1 [vérifié, README]. À éviter dans une liste qui promet les blocs.

### 3.2 Leggie — 6×12, 9×14, 9×16, 9×18, 12×24
- Wiktor Kerr, © 2012-2018, version 3.2. **Licence CC BY 4.0** [vérifié,
  https://memleek.org/leggie/].
- Obligations : crédit, lien vers la licence, mention des modifications ; même clause sur les
  mesures techniques que CC BY-SA (Q2), mais **pas** de partage à l'identique.
- Formats : BDF, PSF, jeux EGA/VGA. 9×14 et 9×16 en gras seulement.
- Couverture [vérifié] : ASCII, ISO 8859 (1 à 16 sauf 6, 11, 12), graphismes VT100, « common
  block drawing graphics », symboles de la page 437 et de WGL4, braille, Powerline → jeu du PC au
  moins [déduit]. Nombre [non établi].
- Allure : bitmap soigné, lisible. Bonne remplaçante de Fixed 5×8 ou de Cozette pour une 6×12.

### 3.3 Terminus — 6×12 à 16×32
- Dimitar Toshkov Zhekov. **SIL OFL 1.1** [vérifié, https://terminus-font.sourceforge.net/] avec
  **nom réservé « Terminus Font »** [vérifié dans la copie de la licence amont reproduite par Debian,
  https://metadata.ftp-master.debian.org/changelogs//main/x/xfonts-terminus/xfonts-terminus_4.48-3_copyright ;
  la page officielle n'en parle pas]. Version 4.49.1.
- **Ce que l'OFL oblige** (FAQ officielle https://openfontlicense.org/ofl-faq/) : un programme
  commercial peut embarquer la police sans devenir OFL (FAQ 1.3, 1.4) ; **un changement de format
  est normalement une modification** et un nom réservé ne peut alors plus servir à présenter la
  police (FAQ 2.2, 5.3) → **à renommer** dans la liste (le crédit peut dire d'où elle vient), ou
  demander la permission écrite à l'auteur (FAQ 5.8) ; copyright, notice et texte de licence
  joints (FAQ 1.20) ; jamais vendue seule (FAQ 1.5, 3.3).
- Tailles 6×12, 8×14, 8×16, 10×18, 10×20, 11×22, 12×24, 14×28, 16×32 ; 1 356 caractères ;
  pseudographismes VGA, vt100 et xterm, cadres arrondis et gras [vérifié] ; blocs : au moins le
  jeu PC [déduit]. Formats BDF, PSF, .fon, OTB.
- Pourquoi en réserve : Spleen tient le même rôle sans contrainte de nom.

### 3.4 Departure Mono — ≈ 7×11
- Helena Zhang. **SIL OFL 1.1, sans nom réservé** [vérifié, `public/assets/LICENSE` du dépôt
  https://github.com/rektdeckard/departure-mono : « Copyright 2022–2024 Helena Zhang »].
- Version 1.500 : **1 186 glyphes**, latin-1, latin étendu A, cyrillique, grec, filets nombreux
  (dont arrondis et gras), blocs partiels, quelques « legacy computing » [vérifié, README du
  paquet]. Présence de `▀▄█░▒▓` [non établi].
- **Seulement en OTF / WOFF** (police pixel dessinée sur grille, nette par multiples de 11 px) :
  conversion par l'import TTF existant à 11 px. Largeur de case [non établi, ≈ 7 px].
- Allure : « lo-fi technique », science-fiction, très à la mode. Bonne candidate si l'on veut une
  touche contemporaine ; écartée de la liste parce que la spec a écarté les polices vectorielles
  (elle n'en est une que par son format).

### 3.5 Fairfax — 6×12
- Kreative Software (Rebecca Bettencourt). **SIL OFL 1.1, sans nom réservé** [vérifié, `Fairfax/OFL.txt`
  du dépôt https://github.com/kreativekorp/open-relay : « Copyright (c) 2008-2020 Kreative
  Software »].
- Formats : `.kbitx` (format bitmap XML de Kreative, lisible au moment de la génération) et TTF.
- Couverture : « a large number of Unicode blocks », pseudographismes et semigraphismes [vérifié,
  README] → filets et blocs très probables [déduit] ; nombre [non établi], sans doute des milliers
  → sous-ensemble. Remplacée par Fairfax HD (vectorielle) mais toujours entretenue.

### 3.6 GNU Unifont — 8×16 et 16×16
- **GPL 2 ou ultérieure avec exception d'incorporation des polices, et double licence SIL OFL 1.1
  depuis la version 13.0.04** [vérifié, https://unifoundry.com/unifont/index.html] ; aucun nom
  réservé mentionné. Version 18.0.01 du 2026-09-16.
- Tout le plan multilingue de base (≈ 57 000 glyphes ; ~113 000 avec le plan 1 [secondaire]).
  Formats HEX, BDF, PCF, PSF, OTF.
- Pas pour la liste (allure utilitaire, poids énorme) ; utile un jour comme réserve de glyphes
  manquants, sous OFL.

### 3.7 Écartées pour la couverture ou l'allure (licence correcte)
| Police | Licence [vérifié] | Raison |
|---|---|---|
| Gohufont (Hugo Chargois), 11 et 14 px (≈ 6×11, 8×14 [déduit]) | WTFPL v2 (fichier `COPYING-LICENSE`, https://github.com/hchargois/gohufont ; page https://font.gohu.org/) | Police de programmation ; filets et blocs [non établi] ; proche de Spleen |
| Tamzen (S. Kurapati) / Tamsyn (S. Fial), 5×9 à 10×20 | Libre : « Tamsyn font is free. You are hereby granted permission to use, copy, modify, and distribute it as you see fit. » (https://github.com/sunaku/tamzen-font, fichier LICENSE) | ~180 glyphes [secondaire] : ni filets ni blocs [déduit] |
| ProggyClean (Tristan Grimmer), ≈ 7×13 [déduit] | MIT, « Copyright (c) 2004, 2005 Tristan Grimmer » (https://github.com/bluescan/proggyfonts, LICENSE ; le fichier ne nomme pas les polices) | Police de programmation, latin-1 ; filets et blocs [non établi] |
| Scientifica (Akshay Oppiliappan), ≈ 5×11 [déduit] | SIL OFL 1.1, « Copyright (c) 2020 », sans nom réservé (https://github.com/oppiliappan/scientifica) | Filets oui, blocs non mentionnés ; très fine, plutôt pour terminal |
| Creep (Romeo Van Snick), 4 px de chasse | MIT, « Copyright (c) 2014 Romeo Van Snick » (https://github.com/romeovs/creep) | Plus entretenue (l'auteur renvoie vers Cozette, Spleen) ; blocs non mentionnés |
| UW ttyp0 (Uwe Waldmann), 6×11 à 18×40, ~3 800 caractères | **[non établi]** : la page officielle (https://people.mpi-inf.mpg.de/~uwe/misc/uw-ttyp0/) ne donne pas la licence, elle est dans l'archive | À reprendre si besoin, en lisant la licence dans l'archive |

---

## 4. Rejetées pour la licence

| Police | Raison |
|---|---|
| **Fixedsys Excelsior** (Darien Valentine) | Pas de licence écrite. Le site officiel (fixedsysexcelsior.com) ne répond plus ; le README de ReactOS cite la FAQ de l'auteur : la police est « free », un don bienvenu mais pas obligatoire. Le « domaine public » vient seulement de Wikipédia (« appears to have been released… into the public domain »). Elle est en outre dérivée du Fixedsys de Microsoft. Conditions floues → rejet. |
| **Boxxy** (« caffeinebasedlifeform ») | Aucun fichier de licence dans le seul dépôt trouvé (https://github.com/Tecate/bitmap-fonts, dont l'auteur dit ne pas avoir créé les polices) ; le paquet AUR indique « GPL2, custom » [secondaire, page bloquée par un anti-robot] ; auteur introuvable. → rejet. |
| **Kitchen Sink** (Retroshark et Polyducks), 6×8, 256 caractères | **Licence non lisible à la source** : la page itch.io répond 403 aux outils, et le `license.txt` n'est que dans l'archive (prix libre). D'après des sources secondaires, un avenant pour les éditeurs exige que **le crédit soit visible dans l'éditeur** et que la licence accompagne le fichier. Faite pour l'art en mode texte, donc tentante : à revoir seulement si Mickaël télécharge l'archive et transmet `license.txt` (Q6). |
| **Unscii-16-full** | GPL « à cause d'Unifont » [vérifié] ; la page ne dit pas si l'exception d'incorporation des polices suit. Inutile : Unscii 16 (domaine public) suffit. |

---

## 5. Questions ouvertes

**Q1. Les cinq polices à cadres et blocs « du PC »** (IBM ×4, Fixed 5×8). (a) Les garder telles
quelles et ajouter au test de la spec une troisième catégorie, « cadres et blocs du PC » (les 40
filets et 8 blocs de la page 437), avec une mention visible dans la liste ; (b) compléter les
glyphes manquants au moment de la génération (dessin calculé à partir de l'épaisseur des traits) :
pour les polices VileR, c'est une **adaptation**, donc la police modifiée doit rester CC BY-SA et
être publiée ; (c) les écarter. Ma préférence : (a), c'est authentique et l'aperçu de la spec
tient dans ce jeu.

**Q2. DRM Steam et licences Creative Commons.** CC BY-SA et CC BY interdisent d'appliquer une
mesure technique qui restreint les droits du destinataire sur la police. L'enveloppe DRM de
Steamworks est facultative. Si Asciitect l'utilise, il faut livrer en plus les polices CC sous
forme de fichiers lisibles. Le format `.asciifont` est du texte, et l'application sait déjà
exporter la police d'un dessin ; il faut aussi écrire dans les mentions que ces polices restent
sous leur licence, quelles que soient les conditions de vente. Sans DRM, l'intégration au
programme ne pose pas de problème (la FAQ CC : un format peu accessible n'est pas une violation).
À trancher avant la publication sur Steam.

**Q3. Zone d'usage privé d'Unscii** (PETSCII, télétexte, motifs) : précieuse pour le dessin, mais
ces points de code ne s'affichent nulle part ailleurs dans un export texte. Je conseille de la
laisser de côté au départ (sous-ensemble standard seulement) et de l'ajouter plus tard si besoin.

**Q4. « IBM » dans les noms.** VileR l'utilise ; c'est une marque, citée ici pour dire d'où vient
le dessin. Garder « IBM VGA 8×16 » ou dire « VGA 8×16 (IBM PC) » ? Risque faible, mais c'est un
choix visible.

**Q5. Une case 16×16 ?** Aucune police pixel à case carrée 16×16 sérieuse n'a été trouvée pour
l'ASCII (Unifont 16×16 sert aux idéogrammes ; Kreative Square est vectorielle, sa grille n'est
pas établie ; VGA 8×16-2x n'est qu'un agrandissement). Le réglage « pas carré » du lot 7a
(8×16 affiché dans 16×16) répond déjà à ce besoin : je propose de ne pas en ajouter.

**Q6. Kitchen Sink** : si Mickaël la veut (police 6×8 faite pour l'art en mode texte), il faut
qu'il la télécharge lui-même sur itch.io (prix libre) et me transmette `license.txt`. Le crédit
devra sans doute être visible dans l'éditeur.

**Q7. Remplaçantes possibles** : Leggie 6×12 (CC BY) à la place de Fixed 5×8 si la 5×8 paraît
trop sommaire ; Departure Mono pour une allure contemporaine ; Spleen 8×16 ou 16×32 à la place de
12×24.

**Remarques mineures.** (1) Une déclaration « domaine public » sans licence de repli (de type CC0)
est juridiquement fragile dans certains pays, dont la France (droit moral), mais elle est
universellement acceptée pour ces polices ; aucun geste requis. (2) Unscii 8 s'inspire en partie
des polices Amiga, C64 et Atari, mais c'est un dessin original déclaré domaine public par son
auteur : l'exclusion de la spec visait les polices des constructeurs elles-mêmes. (3) Piste non
vérifiée : « Bongo-8 » (8×8, annoncée CC0 sur itch.io, page inaccessible aux outils).
