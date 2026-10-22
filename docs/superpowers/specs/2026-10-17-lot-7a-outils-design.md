# Lot 7 a — outils : découpage, morceau 5 (message d'échec), morceau 1 (masques, clic droit, remplissage), morceau 2 (cases carrées), morceau 3 (retourner, pivoter, coller) et morceau 4 (ellipse, rectangle plein, symétrie)

Date : 2026-10-17 (morceau 4 : 2026-10-21). Décisions de Mickaël par questions à choix, dans la session de veille des
reproches d'utilisateurs. Sources : `CLAUDE.md` points 7 a, 8 a et 9 c ;
`research_notes/Audit concurrentiel éditeurs ASCII/thaum_painter.md` (l'idée vient de Thaum
Painter) ; `reports/Reproches utilisateurs ASCII et pixel art.md` (les retours qui la
soutiennent, identifiants `Rxxxx` de la base `reports/… base.xlsx`).

Le morceau 4 a été cadré le 2026-10-21, dans sa propre session (section 6).

---

## 1. Découpage et ordre (décidé)

Le lot 7 a élargi réunit cinq morceaux presque indépendants. Ils sont cadrés, codés et vérifiés
l'un après l'autre, comme le lot 5. Ordre choisi par Mickaël : **5 → 1 → 2 → 3 → 4**.

| Morceau | Contenu | État |
|---|---|---|
| 5 | Message quand la fenêtre ne peut pas s'ouvrir, ou quand le programme plante | codé (section 2) |
| 1 | Masques de canaux, outil du clic droit, remplissage enrichi | codé (section 3) |
| 2 | Pas carré (`CLAUDE.md` 8 a) | codé (section 4) |
| 3 | Sélection : retourner, pivoter avec correspondance des glyphes, coller un dessin ASCII venu d'ailleurs | codé (section 5) |
| 4 | Ellipse, rectangle plein, symétrie avec axe visible | codé (section 6) |

La conversion d'image (`docs/superpowers/specs/2026-10-17-conversion-image-design.md`) dépend des
morceaux 1 et 2 : son « remplacement rapide » s'appuie sur le remplissage « remplacer partout »
avec masques, et son découpage sur le pas carré.

---

## 2. Morceau 5 — message d'échec (cadré en conversation, codé)

Décrit et validé en conversation (petit changement). Résumé :
- **Démarrage impossible** (pas d'OpenGL 2.0, bureau à distance, pilote ancien) : une boîte
  Windows « Asciitect can't start » explique le besoin d'un pilote graphique et donne l'erreur
  technique. Avant, la version installée s'arrêtait sans rien montrer.
- **Plantage en cours d'usage** (panique du fil de la fenêtre, ou erreur d'eframe après la
  création de l'application) : boîte « Asciitect stopped », qui annonce la récupération du
  dessin au lancement suivant s'il avait des changements non enregistrés. Une panique d'un fil
  de travail déjà gérée par l'application n'affiche rien.
- La version navigateur garde son comportement (elle a déjà son message WebGL 2 et son état
  « stopped »).
- Aucune dépendance ajoutée (`rfd`, déjà présent). Module `crates/asciitect_app/src/failure.rs`.

---

## 3. Morceau 1 — masques, clic droit, remplissage

### 3.1 Intention

Aujourd'hui, chaque outil qui peint écrit **toute la case** : le caractère, sa couleur et le
fond. Pour recolorer un dessin sans toucher aux caractères, ou changer les caractères en gardant
les couleurs, il faut tout refaire. Pour effacer, il faut changer d'outil. Pour changer une
couleur partout, il faut remplir zone par zone.

Ce que les retours en disent : une brosse « couleur seule » et un chercher-remplacer sont
demandés (R1047, R0584) ; le clic droit qui gomme ou porte le fond est un geste attendu (R0978,
R0990). Le piège à éviter est un réglage partagé et invisible qui agit sans qu'on le voie
(R1086).

### 3.2 Décisions de Mickaël (2026-10-17)

1. **Un seul jeu de masques pour tous les outils qui écrivent, toujours visible.** Trois
   interrupteurs : **Glyph**, **Color** (la couleur du caractère), **Background**.
2. **Le clic droit a son propre outil, avec le même pinceau** (même glyphe, mêmes couleurs que le
   clic gauche). La gomme par défaut.
3. **On choisit l'outil du clic droit par un clic droit sur un bouton d'outil**, et un petit
   repère montre sur quel bouton il est.
4. **« Remplacer partout » agit sur l'image et le calque courants, avec une option « toutes les
   images »**.

### 3.3 Buts, non-buts, anti-buts

- **Buts** : recolorer sans toucher aux caractères ; changer les caractères sans toucher aux
  couleurs ; peindre ou effacer le fond seul ; dessiner au clic gauche et gommer au clic droit
  sans changer d'outil ; remplacer une case (ou un seul de ses canaux) partout dans l'image, ou
  dans toute l'animation, en un geste annulable.
- **Non-buts** (ce morceau) : un masque par outil ; deux pinceaux (un par bouton) ; un voisinage
  en diagonale (8 voisins) ; des raccourcis clavier pour les masques (le lot 5 d permettra d'en
  ajouter) ; des masques sur le collage d'une sélection ; une tolérance de couleur.
- **Anti-buts** : un réglage qui change ce qu'écrit un outil sans que ce soit visible au moment
  où l'on dessine ; un dessin modifié par erreur sur toute l'animation sans annulation en une
  étape ; un comportement différent entre bureau et navigateur ; le menu contextuel du navigateur
  qui s'ouvre sur le canevas au clic droit.

### 3.4 Le modèle, tel qu'il est (constaté dans le code le 2026-10-17)

- Une case : `Cell { ink: Option<Ink { glyph: GlyphId, fg: ColorId }>, bg: Option<ColorId> }`
  (`crates/asciitect_core/src/grid.rs`). La couleur du caractère n'existe que s'il y a un
  caractère.
- Le pinceau : `Brush { glyph: Option<GlyphId>, fg, bg: Option<ColorId> }`
  (`crates/asciitect_core/src/session.rs`). La tuile « No glyph » met `glyph = None` : le pinceau
  peint alors le fond et efface le caractère.
- Huit outils : Pencil, Eraser, Line, Rect, Fill, Picker, Select, Text. Les chemins d'écriture
  diffèrent : ligne, rectangle et remplissage passent par `brush_on` → `paint` → `write` ; le
  crayon par `stroke_brush` → `stroke` → `record` ; la gomme écrit `Cell::EMPTY` dans `stroke` ;
  le texte fabrique sa case dans `type_char`, et le retour arrière écrit `Cell::EMPTY`. Tous
  finissent en `cell_edit` → `Op::SetCells`. La règle d'écriture avec masques (3.5) a besoin de
  la case visée : elle se place là où la case visée est connue, pas dans `brush_cell`.
- Il n'existe aujourd'hui **ni ligne d'aide par outil, ni zone d'options d'outil** : la barre
  d'état montre la taille, la case survolée et un avis ; F1 ouvre les raccourcis et les crédits ;
  les infobulles disent « action · raccourci ».
- Le remplissage compare des cases strictement égales, 4 voisins, sur le cel du calque courant.
- Le clic droit ne fait rien sur le canevas. Ailleurs : clic droit sur une couleur de palette =
  couleur de fond (inchangé) ; éditeur de glyphe : droit éteint un pixel (inchangé).

### 3.5 Règle d'écriture avec masques

Un masque est un sous-ensemble non vide de {Glyph, Color, Background}. Pour une case visée `T`
et la case du pinceau `P`, la case écrite `R` se calcule canal par canal :

| Glyph | Color | Case visée a un caractère | Résultat pour le caractère et sa couleur |
|---|---|---|---|
| allumé | allumé | oui ou non | celui du pinceau (`P.ink`, donc aucun si « No glyph ») |
| allumé | éteint | oui | caractère du pinceau, **couleur de la case visée** |
| allumé | éteint | non | caractère et couleur du pinceau (un caractère a toujours une couleur) |
| éteint | allumé | oui | caractère de la case visée, couleur du pinceau |
| éteint | allumé | non | rien (pas de caractère à recolorer) |
| éteint | éteint | — | inchangé |

Avec « No glyph » et Glyph allumé, le caractère est effacé, que Color soit allumé ou non.

- **Background allumé** : `R.bg = P.bg` (y compris « aucun fond » si le pinceau n'en a pas).
- **Background éteint** : `R.bg = T.bg`.
- **Gomme** : Glyph allumé efface le caractère et sa couleur ; Background allumé efface le fond ;
  Color seul ne fait rien (une couleur sans caractère n'existe pas). Un geste de gomme avec Color
  seul affiche un avis dans la barre d'état (« Color alone erases nothing: turn on Glyph or
  Background »), à la manière des avis existants. *(Mon choix.)*
- **Texte** : le « caractère du pinceau » est le caractère tapé. Avec Glyph éteint et Color
  allumé, la frappe recolore la case sous le curseur puis avance, comme une frappe normale. Le
  retour arrière suit la règle de la gomme avec les mêmes masques. *(Mon choix : un seul jeu de
  masques pour tous les outils qui écrivent, sans exception.)*
- **Le dernier interrupteur allumé ne s'éteint pas** : un masque vide n'existe pas.
- **Au lancement, tout est allumé**. Les masques ne sont ni dans le fichier du dessin ni dans les
  préférences. *(Mon choix : éviter qu'un lancement commence en « couleur seule » sans qu'on s'en
  souvienne.)*

**Outils concernés** : crayon, gomme, ligne, rectangle, remplissage, texte (frappe et collage de
texte au curseur). Les aperçus pendant le geste (ligne, rectangle, survol, curseur) montrent le
résultat **après** masque, case par case, et non la case entière du pinceau.

**Non concernés** *(mon choix)* : la pipette copie toujours toute la case, pour rester
prévisible ; la sélection (déplacer, copier, couper, coller, supprimer) n'est pas touchée.

**Couleurs libres** : comme aujourd'hui, une couleur libre du pinceau n'entre dans la palette
que si elle est réellement écrite. Avec Color et Background éteints, aucune couleur n'est
ajoutée.

### 3.6 Le clic droit

- La session garde un **outil du clic droit**, la gomme par défaut. Il peut être : crayon, gomme,
  ligne, rectangle, remplissage, pipette. Pas la sélection ni le texte *(mon choix : ces deux
  outils ont un état propre, curseur ou contenu flottant, qui se mélangerait mal entre deux
  boutons)*.
- **Sur le canevas** : un geste commencé au bouton droit utilise l'outil du clic droit, avec le
  même pinceau, les mêmes masques, la même règle d'annulation (un geste égale une étape). Un geste
  en cours n'est pas interrompu par l'autre bouton : le premier bouton enfoncé mène le geste ;
  appui et relâchement de l'autre bouton pendant ce geste sont ignorés. Le rattrapage existant
  d'un relâchement perdu (`pointer_down` qui termine un geste resté ouvert) ne vaut que pour le
  bouton qui mène. Le bouton est donc porté jusqu'à la session. Bouton du milieu, Espace +
  glisser et molette inchangés.
- **Avec un état en cours** *(mon choix : ne jamais perdre un travail en cours par un clic
  droit)* : tant qu'un collage flotte ou qu'un geste de sélection est en cours, le clic droit
  sur le canevas ne fait rien. Si le curseur de l'outil Texte est actif, un clic droit le ferme
  (comme un clic ailleurs) puis fait son geste.
- **Choisir l'outil du clic droit** : clic droit sur un bouton d'outil. Sur Select ou Text, rien ne
  change, et l'infobulle dit que ces outils ne vont pas au clic droit. Un **repère** sur le bouton
  montre l'outil du clic droit (forme laissée au constructeur, dans le thème actuel ; il doit
  rester lisible sur le bouton actif). Les infobulles des boutons ajoutent « Right-click: set as
  right-click tool ».
- **Préférences** : l'outil du clic droit est retenu d'un lancement à l'autre, dans le fichier de
  préférences existant (une ligne de plus, lue avec la valeur par défaut si absente).
  *(Mon choix.)*
- **Aide** : F1 et les infobulles des boutons d'outil mentionnent le clic droit.
- **Navigateur** : le clic droit sur le canevas ne doit pas ouvrir le menu du navigateur. eframe
  0.36.2 bloque déjà l'événement `contextmenu` sur son canevas (`web/events.rs`) ; le banc Edge
  le constate (comparaison d'image après un clic droit gommant).
- **Stylet** : sous Windows, le bouton du stylet arrive comme un clic droit ; rien de spécial à
  faire.

### 3.7 Le remplissage

- **Comparaison selon les masques** : deux cases sont « pareilles » si elles sont égales sur les
  canaux allumés. Glyph : même caractère (deux cases sans caractère sont pareilles). Color : même
  couleur du caractère (deux cases sans caractère sont pareilles sur ce canal). Background : même
  fond (deux cases sans fond sont pareilles).
- **Zone** (par défaut) : les cases pareilles à la case cliquée qui la touchent **par un côté**,
  comme aujourd'hui (pas de diagonale).
- **Remplacer partout** : toutes les cases pareilles à la case cliquée dans le cel du calque
  courant, même séparées.
- **Toutes les images** (case à cocher, active seulement avec « Remplacer partout ») : la même
  opération sur le calque courant de **chaque image** de l'animation. La case cliquée sert de
  modèle, même si les autres images ne la contiennent pas au même endroit.
- **Où vivent ces deux réglages** (maquette validée par Mickaël le 2026-10-17) : dans la colonne
  des couleurs, sous les trois interrupteurs « Writes », un bloc « Fill » avec deux choix
  exclusifs « Touching cells » / « Everywhere » et une case « All frames ». Le bloc n'apparaît
  que si le remplissage est l'outil du clic gauche ou celui du clic droit. Ils ne sont pas enregistrés
  dans le dessin ; « Remplacer partout » et « Toutes les images » reviennent à éteints à chaque
  lancement *(mon choix, même raison que les masques)*.
- **Annulation** : un remplissage est une étape, même sur toutes les images. L'annulation ramène à
  l'image et au calque d'où le geste est parti.
- **Refus** : comme aujourd'hui, un remplissage qui ne changerait aucune case ne fait rien et
  n'ajoute aucune couleur libre ; un calque verrouillé ne change pas.

### 3.8 Contraintes

- Le cœur (règle d'écriture, comparaison, remplacer partout, toutes les images) va dans
  `asciitect_core`, en fonctions pures testées sans interface.
- Une seule règle d'écriture partagée par tous les outils et par les aperçus : pas de copie de la
  logique dans l'interface.
- Aucun changement du format de fichier du dessin.
- Aucune dépendance nouvelle.
- Textes de l'interface en anglais pour l'instant (la traduction est un lot à part) ; les écrire
  de façon à ce qu'ils passent sans effort dans la future table de traduction.
- Bureau et navigateur identiques.

### 3.9 Vérification sans intervention humaine

- **Table de vérité** de la règle d'écriture : les 7 masques non vides × case visée avec ou sans
  caractère × pinceau avec caractère ou « No glyph » × fond présent ou absent, résultats attendus
  écrits dans le test.
- **Chaque outil qui écrit** respecte le masque (crayon, gomme, ligne, rectangle, remplissage,
  texte), et son aperçu montre la même chose que ce qui sera écrit.
- **Remplissage** : comparaison par canal, zone 4 voisins, remplacer partout, toutes les images,
  une seule étape d'annulation, refus sans effet de bord.
- **Clic droit** (tests d'interface kittest) : un geste au bouton droit utilise l'outil du clic
  droit ; clic droit sur un bouton d'outil l'assigne ; Select et Text refusés ; préférence relue
  au lancement suivant ; le premier bouton mène le geste.
- **Navigateur** : un scénario du banc Edge fait un clic droit sur le canevas et vérifie qu'aucun
  menu ne s'ouvre et que la case est gommée.
- Tout est rattaché à `verify.ps1`.

### 3.10 Disposition (maquette validée par Mickaël le 2026-10-17)

Maquette : `docs/maquettes/7a/maquette-7a.png` (source `index.html` à côté).
- Sous les deux cases de couleur (Glyph, Background) de la colonne des couleurs : un libellé
  « Writes » et trois interrupteurs côte à côte, **Glyph**, **Color**, **Backgr.**, allumés en
  bleu, éteints en gris. Toujours visibles, quel que soit l'outil.
- Dessous, le bloc « Fill » de 3.7, seulement quand le remplissage est sur un bouton.
- Sur le bouton de l'outil du clic droit, un petit rond orange marqué « R » dans le coin bas à
  droite, lisible aussi sur le bouton actif.
- La colonne garde sa largeur (164 pt) ; la fenêtre minimale (880 × 560) doit tout montrer.
- **Rappel dans la barre d'état** (décision de Mickaël du 2026-10-17). À 880 × 560 la colonne
  défile déjà avant les cases de couleur (sonde du plan) : les interrupteurs « Writes » et le
  bloc « Fill » peuvent être hors de vue, et un réglage inhabituel resterait invisible pendant
  qu'on dessine (anti-but de 3.3). La barre d'état, toujours visible, affiche donc, en gris
  comme l'avis « Cropped », après la taille du dessin :
  - quand les trois canaux ne sont pas tous allumés, une phrase par masque : `Writes: Glyph
    only`, `Writes: Color only`, `Writes: Background only`, `Writes: Glyph and Color`,
    `Writes: Glyph and Background`, `Writes: Color and Background` ;
  - quand le remplissage est l'outil du clic gauche ou du clic droit et en mode « Everywhere » :
    `Fill: everywhere in this frame`, ou `Fill: everywhere in every frame` si « All frames » est
    coché (« All frames » ne compte qu'avec « Everywhere ») ;
  - rien avec les réglages d'origine. Avec l'avis de la gomme (`Color alone erases nothing: turn
    on Glyph or Background`), qui dit déjà « Color alone », le rappel `Writes: Color only` s'efface
    et le rappel du remplissage reste.
  La décision de quoi afficher est une fonction pure (`bars::reminders`), testée à part ; un test
  d'interface à 880 × 560 vérifie que les rappels tiennent dans la fenêtre.

### 3.11 Laissé au constructeur

- Le dessin exact du repère et des interrupteurs, dans le thème actuel, d'après la maquette.
- Le nom des types et la façon de faire passer le bouton jusqu'à la session.
- Le texte exact des infobulles et des lignes d'aide, dans le ton de l'existant.

---

## 4. Morceau 2 — cases carrées (pas carré)

### 4.1 Intention

Une case a aujourd'hui la forme de la police. Avec une police 8 × 16, chaque case est deux fois
plus haute que large : un rond tracé en cases sort ovale, une diagonale à 45° en cases monte à
63°. Le dessin en blocs, façon pixel art, en souffre ; la future conversion d'image aussi, qui
découpe l'image selon le pas du dessin (`CLAUDE.md` 8 b).

Le pas carré rend chaque case carrée **sans toucher à la police** : la lettre garde sa taille,
elle est centrée, et le fond de la case remplit l'espace ajouté.

### 4.2 Décisions de Mickaël

`CLAUDE.md` 8 a (2026-10-17, questions à choix) :
1. C'est un **réglage du dessin, enregistré dans le fichier** : « natif » (la case de la police)
   ou « carré ».
2. En carré, le glyphe **n'est pas étiré** : il est centré, on ajoute de l'espace sur le petit
   côté (8 × 16 devient 16 × 16, 16 × 8 aussi) ; **le fond de la case remplit l'espace ajouté**.
3. La police reste intacte et le réglage est réversible.
4. **Un ancien fichier s'ouvre en natif.**
5. Grille, outils, export PNG et GIF, version en ligne : **tout suit le pas.**
6. Écartés : transformer la police, ou laisser le choix à l'import TTF seulement.

Dans cette session (2026-10-17, questions à choix) :
7. **Le réglage vit dans le panneau de taille du canevas** (le bouton « 80 × 25 » de la barre du
   haut) : une case à cocher « Square cells » sous Columns et Rows, avec la taille de la case en
   pixels ; prévisualisée sur le canevas tant que le panneau est ouvert, appliquée par Apply
   comme la taille. Écartés : un interrupteur à côté de Grid et Transparency (il voisine avec
   des réglages d'affichage, ni enregistrés ni annulables), la fenêtre Fonts… (cachée, et laisse
   croire que la police change).
8. **Maquette validée telle quelle** (4.11) : rien d'autre n'affiche le mode, le canevas le
   montre.

### 4.3 Buts, non-buts, anti-buts

- **Buts** : dessiner en cases carrées avec une police haute ou large ; voir à l'écran
  exactement ce que donnent les exports ; revenir au natif sans rien perdre ; ouvrir tous les
  dessins existants sans changement.
- **Non-buts** (ce morceau) : un autre rapport que natif ou carré (pas libre, 2 : 1…) ; étirer
  le glyphe pour remplir la case ; un pas par calque ou par image ; le choix dans la fenêtre
  « New » (un nouveau dessin démarre en natif) ; un raccourci clavier (le lot 5 d permettra d'en
  ajouter) ; une commande du CLI pour changer le pas ; la conversion d'image (8 b).
- **Anti-buts** : un dessin natif dont le fichier change d'un seul octet ; une police modifiée ;
  un glyphe étiré ; une différence entre l'écran, l'aperçu d'un outil et l'export ; une
  différence entre bureau et navigateur ; pouvoir poser un réglage sans effet visible qui
  rendrait le fichier illisible par une ancienne version d'Asciitect.

### 4.4 Le code, tel qu'il est (constaté le 2026-10-17)

- La taille de la case **est** celle de la police : `Font::cell_w()`, `cell_h()`, de 1 à 64
  (`crates/asciitect_core/src/font.rs`). Rien d'autre ne décrit une case.
- Trois fonctions transforment des cases en pixels, et tout passe par elles (écran, PNG, GIF,
  CLI, pelure d'oignon, aperçus, vignettes) : `render_grid` (`crates/asciitect_render/src/lib.rs`,
  atteinte par `render_frame` et `render_region`), `render_reduced` (`reduced.rs`),
  `render_thumbnail` (`thumbnail.rs`).
- Il n'existe **pas de fonction centrale** de géométrie : neuf endroits multiplient eux-mêmes
  `cols * cell_w` — les trois rendus, `PngJob::new` (`asciitect_io/src/export.rs`), `dimensions`
  du GIF (`gif_export.rs`), `frame::display` et `frame::update_for`
  (`asciitect_app/src/frame.rs`), la taille affichée par le dialogue d'export
  (`dialogs.rs`, `export_with`), l'aide des tests d'interface (`tests/ui/common/mod.rs`).
- Les autres calculs de l'écran sont **proportionnels** à l'image (`view::cell_at`,
  `view::cells_rect`, la grille, les poignées de taille, l'ajustement, le zoom) : ils suivent
  d'eux-mêmes une image plus large.
- Les aperçus d'outils et la sélection flottante peignent le fond sur toute la case puis le
  glyphe **centré** par `glyphs::paint_glyph`, à un nombre entier de pixels d'écran par pixel de
  glyphe. Ce centre est flottant (`Rect::from_center_size`) : pour un écart impair (7 × 16), il
  tomberait à un demi-pixel de glyphe de la position du rendu. Les aperçus du canevas devront
  recevoir la position du glyphe donnée par la géométrie (4.5) ; les autres appelants (la case du
  pinceau dans `colors.rs`, par exemple) restent centrés.
- `render_grid` reçoit une `&Font`, pas un dessin. `render_reduced` et `render_thumbnail` font
  aussi le chemin inverse (pixel → case → pixel du glyphe, par `/` et `%` sur la taille de la
  police).
- Doivent **garder la taille de la police** : la planche de glyphes (`glyphs.rs`, son atlas
  passe par `render_grid` à l'échelle 1), les tuiles de la fenêtre Fonts…, l'éditeur de glyphe,
  le rééchantillonnage des glyphes (`resampled_bits`), le bloc `font` du fichier.
- Le fichier `.asciitect` commence par `asciitect 1`. La lecture est stricte et positionnelle :
  une ligne inconnue est une erreur. `text.rs` (`header`) refuse déjà une version plus grande
  avec « this project file needs a newer version of Asciitect (format N) ». La même fonction
  lit les fichiers `.asciifont` ; elle ne rend pas la version lue et refuse tout au-dessus de 1
  (un test refuse déjà `asciifont 2`, `fontfile.rs`).
- Le banc Edge réenregistre `packaging/sample.asciitect` et le compare **octet pour octet**
  (`packaging/web-bench/files.mjs`), puis compare son PNG au rendu du CLI.
- Le panneau de taille (`resize.rs`, `size_button`) prévisualise la taille demandée par
  `editor.resize_preview`, qui ne fait que **dessiner un contour pointillé** sur l'image
  inchangée (`canvas.rs`) : rien n'est recalculé. Il applique par `Editor::resize` →
  `Session::resize_canvas` (`Op::ReplaceCanvas`), qui **ne fait rien quand la taille ne change
  pas** : un Apply qui ne change que le pas a besoin de son propre chemin. L'historique sait
  grouper plusieurs opérations en un pas (`History::begin_group`, `end_group`).

### 4.5 Géométrie de la case

Une seule géométrie, dans `asciitect_core`, donne pour une police et un pas : la taille de la
case en pixels, la position du glyphe dans la case, et le chemin inverse (un pixel de l'image →
sa case, puis le pixel du glyphe qu'il montre, ou « espace ajouté »). Tous les endroits de 4.4
qui comptent en pixels passent par elle, rendus compris ; aucun ne refait le calcul. Les rendus
la reçoivent en argument ; l'atlas de la planche de glyphes passe le natif.

- **Natif** : case = police (`cell_w × cell_h`), glyphe en (0, 0). C'est le comportement
  d'aujourd'hui, au pixel près.
- **Carré** : côté = `max(cell_w, cell_h)` ; glyphe décalé de
  `((côté − cell_w) / 2, (côté − cell_h) / 2)`, **division entière** : quand l'écart est impair,
  le pixel de plus va à droite ou en bas. Exemples : 8 × 16 → 16 × 16, glyphe en (4, 0) ;
  16 × 8 → 16 × 16, glyphe en (0, 4) ; 7 × 16 → 16 × 16, glyphe en (4, 0) ; 8 × 8 → 8 × 8,
  glyphe en (0, 0).
- **Fond** : la couleur de fond de la case couvre toute la case, espace ajouté compris ; une
  case sans fond reste transparente partout. L'encre du glyphe ne déborde jamais de sa boîte.
- **Le nombre de cases ne change pas.** Passer en carré change la taille de l'image en pixels :
  80 × 25 cases en 8 × 16 font 640 × 400 pixels en natif, 1 280 × 400 en carré. Les limites
  existantes de taille (export, affichage réduit) s'appliquent à la nouvelle taille.

### 4.6 Le réglage dans le panneau de taille

- Sous Columns et Rows : une case à cocher **« Square cells »**, puis une ligne grise qui dit la
  case obtenue avec l'état coché ou non : `Each cell: 16 × 16 pixels (glyphs stay 8 × 16,
  centered)` en carré, `Each cell: 8 × 16 pixels` en natif.
- **Police déjà carrée** (8 × 8, par exemple) : la ligne dit `Your font's cells are already
  square`, et la case est grisée sur un dessin natif (on ne peut pas poser un réglage qui ne
  change rien, voir 4.7). Sur un dessin déjà en carré, elle reste active, pour pouvoir la
  décocher et la recocher sans rouvrir le panneau (précisé à l'exécution, 2026-10-17).
- **Prévisualisation** : tant que le panneau est ouvert, le canevas est **redessiné** avec le
  pas coché (pelure d'oignon comprise) ; la taille demandée garde son contour pointillé. C'est
  un mécanisme nouveau : aujourd'hui rien n'est recalculé pendant la prévisualisation. Fermer le
  panneau sans Apply (clic à côté, Échap) rend l'état d'avant, sans rien enregistrer.
- **Apply** applique la taille et le pas ensemble, en **un seul pas d'annulation** ; le titre
  prend l'astérisque. Un pas inchangé n'ajoute rien à l'historique. Ctrl+Z et Ctrl+Y défont et
  refont le changement de pas comme le reste.
- Après un Apply qui change le pas, la vue s'ajuste à la fenêtre, comme après « Apply font ».
  Ctrl+Z et Ctrl+Y ne réajustent pas la vue (comme pour la police).
- Les cases ne changent pas : la sélection et le curseur de texte survivent au changement de
  pas, et à son annulation.
- Le bouton garde son texte (`80 × 25`) : rien d'autre n'affiche le mode (décision 8).
- Changer de police ne touche pas au pas : un dessin carré reste carré avec la nouvelle police.

### 4.7 Le fichier

- **Un dessin natif s'écrit exactement comme aujourd'hui** (`asciitect 1`, aucune ligne de
  plus) : octet pour octet, le banc Edge le vérifie déjà.
- **Un dessin carré s'écrit en format 2** : première ligne `asciitect 2`, puis, juste après la
  ligne `canvas`, une ligne `cells square`. Le format 2 exige cette ligne (`cells native` ou
  `cells square`) ; toute autre valeur est refusée avec un message qui la nomme.
- Lecture : format 1 → natif ; format 2 → la ligne `cells` ; format 3 et plus → le message
  existant « needs a newer version ». Une version d'avant ce morceau refuse donc proprement un
  dessin carré (« needs a newer version of Asciitect (format 2) ») et lit tous les autres.
- Le format 2 est écrit dès que le réglage est « carré », **même si la police du moment est
  déjà carrée**. Ce cas n'arrive que si l'on donne une police carrée à un dessin déjà en carré
  (4.6 interdit de cocher la case avec une police carrée) ; garder le réglage tel quel garde un
  aller-retour exact du fichier et l'intention, si une police haute revient plus tard.
- La lecture de l'en-tête rend la version lue, avec un maximum par sorte de fichier : 2 pour un
  dessin, 1 pour une police `.asciifont` (qui reste au format 1 ; le refus d'`asciifont 2`
  reste).
- La copie de secours, l'enregistrement en ligne et le CLI passent par la même écriture.

### 4.8 Ce qui suit le pas, ce qui garde la police

| Suit le pas | Garde la taille de la police |
|---|---|
| Canevas, grille, survol, sélection, curseur de texte, poignées et aperçu de taille | Planche de glyphes et ses tuiles |
| Aperçus des outils et sélection flottante (même position du glyphe que le rendu) | Éditeur de glyphe (Typographe) |
| Pelure d'oignon, aperçu de l'animation et son « 1:N pixels » | Fenêtre Fonts… (« N glyphs · W × H pixels », échantillon) |
| Export PNG et GIF, leurs aperçus et la taille annoncée « W × H pixels » | Rééchantillonnage des glyphes, bloc `font` du fichier |
| CLI `render` et `export-gif` | Export texte (aucun pixel) |

Le collage d'une sélection entre deux dessins de pas différents ne change rien aux cases.

### 4.9 Contraintes

- Géométrie et lecture/écriture dans `asciitect_core` et `asciitect_io`, en fonctions pures
  testées sans interface.
- Une seule fonction de géométrie (4.5), partagée par les rendus, les exports, l'écran et l'aide
  des tests.
- Le changement de pas passe par une opération annulable de l'historique, comme toute édition.
- Aucune dépendance nouvelle. Textes de l'interface en anglais, en phrases entières, prêts pour
  la future table de traduction.
- Bureau et navigateur identiques.

### 4.10 Vérification sans intervention humaine

Tout est rattaché à `verify.ps1`.
- **Géométrie** : table des cas de 4.5 (natif, carré haut, carré large, écart impair, police
  carrée, extrêmes 1 × 64 et 64 × 1).
- **Rendu** : avec une petite police non carrée, `render_grid` en carré donne les pixels
  attendus (fond dans l'espace ajouté, glyphe décalé, transparence gardée) ; `render_reduced` à
  l'échelle 1 et `render_thumbnail` sont d'accord avec `render_grid` ; en natif, les tests et
  images de référence existants passent sans changement.
- **Fichier** : un dessin natif s'écrit à l'identique (tests existants inchangés) ; aller-retour
  d'un dessin carré ; format 1 lu en natif ; format 2 avec `cells native` et `cells square` ;
  ligne `cells` absente ou inconnue refusée ; format 3 refusé avec « newer version » ;
  `.asciifont` toujours en format 1 et `asciifont 2` toujours refusé ; un dessin carré à police
  carrée s'écrit en format 2 et se relit à l'identique.
- **Exports** : taille et pixels du PNG et du GIF d'un dessin carré égaux au rendu ; taille
  annoncée par le dialogue d'export.
- **Historique** : changer le pas puis Ctrl+Z et Ctrl+Y ; taille et pas changés par un même
  Apply défaits en un pas ; un pas inchangé n'ajoute rien.
- **Interface** (kittest) : cocher prévisualise sans changer le dessin ; Apply l'applique et
  marque le dessin modifié ; fermer sans Apply ne change rien ; texte de la ligne grise selon la
  police ; case grisée avec une police carrée ; un clic dans la moitié droite d'une case carrée
  touche cette case ; l'aperçu d'un outil place le glyphe là où le rendu le place ; la planche de
  glyphes garde sa taille.
- **Navigateur** : un scénario du banc Edge ouvre un dessin carré (police 8 × 16) et vérifie que
  le PNG téléchargé est identique au rendu du CLI.

### 4.11 Disposition (maquette validée par Mickaël le 2026-10-17)

Maquette : `docs/maquettes/7a/carre/maquette-carre.png` (source `index.html` à côté). Le panneau
de taille avec la case « Square cells » et sa ligne grise entre Rows et la phrase « Drag a canvas
border to resize one side. » ; à côté, le même dessin avec la police « Font8x8 Tall 8×16 », en
natif puis en carré (calculé avec la vraie police).

### 4.12 Choix faits par moi, à réviser si besoin

| Choix | Raison | Pour l'annuler |
|---|---|---|
| Le nombre de cases ne change pas ; l'image grandit | Le dessin reste intact ; c'est le sens de 8 a | Recadrer à la main, ou changer de décision |
| Format 2 seulement pour un dessin carré | Les dessins natifs restent lisibles par toutes les versions | Écrire le format 2 partout |
| Case grisée avec une police déjà carrée, sauf sur un dessin déjà en carré | Sinon un réglage sans effet visible rendrait le fichier illisible par une ancienne version | Laisser la case toujours active |
| Un dessin en carré qui reçoit une police carrée reste en carré, et en format 2 | Aller-retour exact du fichier ; l'intention survit si une police haute revient | Repasser en natif à l'« Apply font » d'une police carrée |
| La vue s'ajuste après un Apply qui change le pas, pas après Ctrl+Z | L'image change de largeur, comme après « Apply font » | Garder le zoom |
| Sélection et curseur de texte gardés | Les cases ne bougent pas | Les effacer comme au redimensionnement |
| Un nouveau dessin démarre en natif | Comportement d'aujourd'hui ; la police par défaut est carrée | Une préférence de plus |

### 4.13 Laissé au constructeur

- Le nom des types (par exemple `CellShape { Native, Square }`) et de la fonction de géométrie.
- La façon de faire passer le pas prévisualisé jusqu'au rendu de l'écran.
- Le scénario exact du banc Edge et le dessin d'essai carré.
- Le texte exact des infobulles, dans le ton de l'existant.

---

## 5. Morceau 3 — retourner, pivoter, coller un dessin venu d'ailleurs

### 5.1 Intention

Deux gestes courants du dessin manquent.

**Retourner et pivoter une partie du dessin.** Un personnage tourné vers la gauche doit pouvoir
regarder à droite en un geste. En ASCII, déplacer les cases ne suffit pas : les caractères
doivent suivre (`/` devient `\`, `┌` devient `┐`, `▌` devient `▐`), sinon le dessin retourné est
faux. C'est le premier ticket de Piskel (R0741) et un piège connu des éditeurs ASCII : Moebius
oublie une paire (R0952). Le rapport recommande une table de correspondance vérifiée paire par
paire (`reports/Reproches utilisateurs ASCII et pixel art.md`, parties 4 et 5, recommandation 10).

**Coller un dessin venu d'ailleurs.** Un dessin ASCII copié sur un site, dans le Bloc-notes ou
dans un terminal doit arriver dans Asciitect par Ctrl+V, comme une sélection flottante qu'on
place puis qu'on pose. Aujourd'hui ce texte est jeté, sauf dans l'outil texte (R1022, R1201 ;
recommandation 11).

### 5.2 Décisions de Mickaël (2026-10-17, questions à choix)

1. Retourner ou pivoter une sélection **s'applique tout de suite**, comme les flèches : un geste,
   une étape d'annulation. Sur un collage encore flottant, la transformation agit sur le contenu
   flottant, avant qu'on le pose. Écarté : la sélection reste flottante jusqu'à Entrée.
2. Un caractère **sans miroir reste tel quel**. Écartés : inverser le dessin du glyphe en
   ajoutant un glyphe à la police ; prendre le glyphe le plus ressemblant.
3. **Aucune lettre ni aucun chiffre ne change** : ni b↔d, ni p↔q. Seuls les signes, les traits
   de cadre et les blocs suivent. Écarté : b↔d et p↔q (vrais miroirs, utilisés pour les yeux et
   les pattes).
4. Les **espaces** d'un dessin collé sont **transparents** : il se pose par-dessus le dessin
   sans effacer ce qu'il y a autour des traits. Écarté : des espaces opaques.
5. Les caractères collés prennent la **couleur de glyphe choisie**, avec un **fond
   transparent**. Écarté : la couleur de fond choisie, comme l'outil texte (elle n'apparaîtrait
   que sous les traits, en taches).
6. **Quatre boutons dans la bande au-dessus du dessin, toujours là, grisés quand ils sont sans
   effet** (maquette 5.11). Écartés : boutons visibles seulement avec une sélection ; raccourcis
   seuls.
7. **Sans sélection, rien** : Ctrl+A puis retourner fait tout le calque. Écartés : tout le
   calque sans sélection ; tout le dessin (tous les calques, toutes les images, canevas pivoté).
8. Un caractère collé **absent de la police** donne une **case vide**, et la barre d'état dit
   combien manquent. Écartés : un « ? » visible ; refuser le collage.
9. Avec des **cases plus hautes que larges** (police 8 × 16 sans « Square cells »), **on pivote
   quand même** : les caractères suivent, les proportions s'étirent, et « Square cells » existe
   pour qui veut des proportions justes. Écarté : quart de tour grisé hors cases carrées.

Après la relecture de la spec (même jour, questions à choix) :

10. **Deux lignes si la fenêtre est étroite.** À 880 px de large, la bande au-dessus du dessin
    est déjà pleine. Sous environ 1 050 px, elle prend donc **toujours** deux lignes, sélection
    ou pas. Apply et Cancel restent toujours à leur place, grisés hors collage, pour que rien ne
    bouge quand une sélection ou un collage apparaît. Écarté : une petite barre qui flotte sur le
    dessin, contre la sélection.
11. **Ctrl+Z remet aussi le rectangle de sélection**, et Ctrl+Y le refait. Cela vaut pour les
    quatre commandes **et pour les flèches**, qui ont déjà ce défaut. Écarté : le rectangle reste
    où la transformation l'a mis (un deuxième geste prendrait alors la mauvaise zone).

### 5.3 Buts, non-buts, anti-buts

- **Buts** : retourner gauche-droite, retourner haut-bas, faire un quart de tour à droite ou à
  gauche une sélection du calque courant, caractères compris ; deux retournements identiques, un
  quart de tour puis son inverse, ou quatre quarts de tour rendent exactement le dessin de
  départ, à la même place ; coller par Ctrl+V un dessin ASCII venu de n'importe quel programme,
  sur le bureau comme dans le navigateur, puis le retourner, le placer et le poser.
- **Non-buts** (ce morceau) : transformer tout le dessin (tous les calques, toutes les images)
  ou le canevas ; un angle autre que le quart de tour ; inverser le dessin d'un glyphe ; trouver
  un miroir par ressemblance de pixels, y compris pour les glyphes sans caractère dessinés dans
  le Typographe ; importer les couleurs ANSI d'un texte collé ; importer un fichier `.txt` ;
  remplacer un caractère absent par un équivalent (guillemets courbes par des droits…) ; coller
  une image ; un menu contextuel ou une barre de menus ; un bouton Copier / Coller.
- **Anti-buts** : une lettre ou un chiffre qui change ; une transformation qui ne revient pas
  exactement en arrière, en contenu ou en position ; une copie faite dans Asciitect qui perd ses
  couleurs, ses fonds ou ses glyphes sans caractère parce que le collage passe désormais par le
  texte ; un widget de la bande au-dessus du dessin, ou le dessin lui-même, qui bouge quand une
  sélection apparaît, flotte ou disparaît (règle de Mickaël du 2026-10-17) ;
  le banc Edge qui touche au vrai presse-papiers de Windows.

### 5.4 Le code, tel qu'il est (constaté le 2026-10-17 sur `c45fdc6`)

- **La sélection** est un rectangle `Option<CellRect>` du calque et de l'image courants
  (`Session.selection`, `crates/asciitect_core/src/session.rs`). Son contenu se copie dans un
  `Clip { w, h, cells, font }` : les cases ligne par ligne, avec une copie de la police.
- **Le contenu flottant** est un `Floating { clip, at, source, pending_font }`
  (`crates/asciitect_core/src/session/selection.rs`). `source` vaut `Some(rect)` pour un
  déplacement (les cases d'origine seront vidées) et `None` pour un collage.
  - `commit_floating` pose le tout en **une** étape d'annulation (`one_step`), police comprise
    quand des glyphes collés doivent la rejoindre. Les cases vides du clip sont transparentes, ce
    qui sort du canevas est coupé, et le rectangle posé devient la sélection.
  - **Défaut à corriger dans ce morceau.** `placement_changes` retrouve les cases d'origine à
    vider à partir des indices du clip et de `clip.w`. C'est juste tant que le clip n'est ni
    retourné ni pivoté. Il faut vider tout le rectangle `source` : les cases déjà vides ne
    changent rien, puisque `retain` écarte ce qui ne change pas.
  - Un contenu flottant n'a de `source` que pendant un glissement à la souris : il est posé au
    relâchement (`session.rs`, `pointer_up`). Un collage qui flotte a donc toujours
    `source: None`.
- **Les flèches** (outil Select seulement, `crates/asciitect_app/src/app/keyboard.rs`) :
  - un collage flottant se déplace ;
  - sinon, chaque appui soulève, décale et pose (`move_selection`), une étape par appui.

  C'est le modèle à suivre pour les transformations : un `Floating` provisoire, avec sa
  `source`, posé aussitôt.
- **L'historique ne garde pas la sélection.** Annuler un déplacement par les flèches remet les
  cases, mais le rectangle reste à sa nouvelle place ; seul un redimensionnement du canevas
  l'efface (`session/resize.rs`).
- **Copier** : Ctrl+C et Ctrl+X mettent aussi le texte du clip dans le presse-papiers du système
  (`copy_out`, `clipboard_text`). Chaque case donne un caractère : `?` pour un glyphe sans
  caractère, espace pour une case vide.
- **Coller** (`Event::Paste(text)`) :
  - avec l'outil texte et son curseur, le texte est tapé (`paste_text`) ;
  - **sinon le texte est jeté**, et `Action::Paste` recolle le clip interne sous le pointeur,
    sinon au coin de la sélection, sinon en (0, 0) (`crates/asciitect_app/src/app.rs`, `edit`).
  - Sur le bureau, egui-winit n'envoie `Event::Paste` que si le presse-papiers contient du
    texte non vide, et Ctrl+C, Ctrl+X et Ctrl+V n'y arrivent jamais comme des touches.
  - **En ligne, chacune arrive deux fois.** eframe envoie d'abord la touche
    (`eframe-0.36.2/src/web/events.rs`, `on_keydown`), que `Keyboard::resolve` traduit en
    `Action::Paste`, `Copy` ou `Cut`. Il envoie ensuite l'événement « paste », « copy » ou « cut »
    de la page (`Event::Paste`, `Copy`, `Cut`). `shortcuts::belongs_to_page` laisse ces touches au
    navigateur, mais egui les reçoit quand même.
  - **Défaut existant, à corriger dans ce morceau.** En ligne, Ctrl+X coupe deux fois : le second
    passage recopie la zone déjà vidée, et ce qui a été coupé est perdu. Avec l'outil texte,
    Ctrl+V ne tape pas le texte : la touche colle le clip interne et ferme la saisie avant que
    le texte arrive. Le banc Edge ne l'a jamais vu, puisqu'il n'envoie pas ces touches.
  - Deux tests existants (`crates/asciitect_app/tests/ui/commands.rs`, vers les lignes 113 et
    243) copient `#` puis envoient `Event::Paste("x")`. Avec ce morceau, `x` devient un texte
    venu d'ailleurs : ces tests devront envoyer le texte copié.
- **Les glyphes** : `Glyph { id, ch: Option<char>, bits }`, et `Font::by_char` donne le glyphe
  d'un caractère.
  - Les identifiants **ne sont pas** des points de code en général : il faut toujours chercher
    par `by_char`.
  - La police intégrée font8x8 couvre U+0020–007E, U+00A0–00FF, U+2500–257F (cadres) et
    U+2580–259F (blocs).
- **Aucune transformation n'existe**, nulle part : ni retourner, ni pivoter.
- **Raccourcis** : une seule table (`crates/asciitect_app/src/shortcuts.rs` : `Action`, `ALL`,
  `default_binding`).
  - Shift+H, Shift+V, Shift+R et Shift+L sont libres.
  - `L` seul choisit la ligne, `R` seul ne fait rien.
  - L'aide (F1) liste toute la table.
- **La bande au-dessus du dessin** (`crates/asciitect_app/src/layout.rs`) :
  - Sur `main`, elle montre le nom de l'outil, Grid et Transparency, puis une seconde rangée
    « Floating selection · Apply · Cancel » pendant un collage.
  - La branche `lot5-sites`, que le lot B du plan `2026-10-17-sortie-propre.md` fusionne dans
    `main`, retire le nom de l'outil et met Apply et Cancel au bout de la même rangée, pour que
    rien ne bouge.
- **La barre d'état** : `bars::status`, et les rappels gris de `bars::reminders`, une fonction
  pure testée à part.

### 5.5 Retourner et pivoter

Quatre commandes, dans la table des raccourcis :

| Commande | Touche | Effet |
|---|---|---|
| Flip horizontally | Shift+H | miroir gauche-droite |
| Flip vertically | Shift+V | miroir haut-bas |
| Rotate right | Shift+R | quart de tour dans le sens des aiguilles d'une montre |
| Rotate left | Shift+L | quart de tour dans l'autre sens |

- **Quand elles agissent.** Il faut une sélection, posée ou collage flottant. Elles agissent
  alors quel que soit l'outil, sauf dans quatre cas : calque verrouillé, animation en lecture,
  geste de la souris en cours (un trait, une ligne, un rectangle tracé ou déplacé), saisie de
  texte en cours (Shift+H y tape « H »). Dans ces cas, et sans sélection, elles sont sans effet
  et les boutons sont grisés.
- **Sélection posée.** La commande soulève le contenu du calque courant dans la sélection, le
  transforme et le pose aussitôt, en **une** étape d'annulation.
  - Ce que la sélection laisse devient vide.
  - Les cases vides du bloc transformé sont transparentes, comme pour un déplacement.
  - Ce qui sort du canevas est coupé ; Ctrl+Z le rend.
  - La sélection devient le rectangle posé, coupé au canevas.
- **Annuler et refaire** (décision 11). L'étape d'annulation garde le rectangle de sélection
  d'avant et celui d'après : Ctrl+Z remet les cases **et** l'ancien rectangle, Ctrl+Y remet les
  deux nouveaux. Il en va de même pour toute étape qui pose un contenu soulevé ou collé : un
  déplacement par les flèches ou à la souris, et la pose d'un collage (Ctrl+Z remet la
  sélection d'avant le collage). Tracer un nouveau rectangle n'est pas une étape et ne change
  pas. Les étapes qui ne touchent pas la sélection (un trait de crayon…) la laissent comme elle
  est.
- **Collage flottant.** La commande transforme le contenu flottant sans ajouter d'étape
  d'annulation. Il reste flottant, et sa pose reste une seule étape.
- **Position.**
  - Retourner garde le rectangle.
  - Un quart de tour garde le centre : un bloc de W × H en (x, y) devient un bloc de H × W en
    (x + (W − H) / 2, y + (H − W) / 2), en division entière **tronquée vers zéro**.
  - Avec cette règle, deux quarts de tour à droite font un demi-tour, et droite puis gauche ou
    quatre quarts de tour reviennent exactement à la même place.
- **Couleurs.** Chaque case garde sa couleur et son fond ; seul son glyphe peut changer (5.6).

### 5.6 Correspondance des glyphes

Pour chaque case du bloc transformé, trois questions :
1. son glyphe a-t-il un caractère ?
2. ce caractère est-il dans la table de la transformation ?
3. le caractère correspondant est-il dans la police (`by_char`) ?

Si la réponse est oui aux trois, la case prend ce glyphe. Sinon, elle garde le sien.

La police à consulter est celle du contenu transformé : celle du document pour une sélection
posée, celle du clip (glyphes collés en attente compris) pour un collage flottant.

**Seul le glyphe attitré d'un caractère change.** Une police peut avoir deux glyphes pour le même
caractère : un collage venu d'un autre dessin peut en ajouter un, au dessin différent. `by_char`
n'en rend qu'un, le premier. Un glyphe ne prend part à la correspondance que s'il est celui que
`by_char` rend pour son caractère. Les autres restent tels quels. Sans cette règle, retourner deux
fois remplacerait un `/` de dessin différent par le `/` attitré.

Les tables sont des correspondances de caractères Unicode, indépendantes de la police. Elles
sont écrites dans le cœur, en fonctions pures.

**Signes.** Aucune lettre ni aucun chiffre (`char::is_alphanumeric`) n'entre dans une table.

| Transformation | Paires |
|---|---|
| Gauche-droite | `/`↔`\`, `(`↔`)`, `[`↔`]`, `{`↔`}`, `<`↔`>`, `«`↔`»`, `` ` ``↔`´` |
| Haut-bas | `/`↔`\`, `_`↔`¯`, `!`↔`¡` |
| Quart de tour | `-`↔`\|`, `/`↔`\` |

`<`, `>` et `^` ne pivotent pas : le quatrième de leur cycle serait `v`, une lettre. Le cycle
s'arrête donc, et les trois restent tels quels.

**Cadres (U+2500–257F).**
- Chaque caractère se décrit par ses quatre bras (haut, droite, bas, gauche). Chaque bras est
  absent, fin, épais ou double.
- Gauche-droite échange les bras droite et gauche, haut-bas échange haut et bas, et le quart de
  tour à droite fait passer haut → droite → bas → gauche → haut.
- Familles à part :
  - les pointillés (`┄┅┈┉╌╍` horizontaux, `┆┇┊┋╎╏` verticaux) passent de l'horizontale à la
    verticale au quart de tour, et restent tels quels au miroir ;
  - les coins arrondis `╭╮╯╰` se comportent comme les coins droits ;
  - `╱`↔`╲` sous les trois transformations ;
  - `╳` reste.

Exemples : `┌`↔`┐`, `╒`↔`╕`, `├`↔`┤` (gauche-droite) ; `┌` → `┐` → `┘` → `└` → `┌` (quart de
tour à droite).

**Blocs (U+2580–259F).**
- Les quadrants (`▘▝▖▗▀▄▌▐▚▞▙▛▜▟█`) se décrivent par leurs quatre quarts, qui se déplacent comme
  les bras des cadres. Par exemple, `▀` → `▐` → `▄` → `▌` au quart de tour à droite.
- Les huitièmes : `▁`↔`▔` (haut-bas), `▏`↔`▕` (gauche-droite), et `▁` → `▏` → `▔` → `▕` → `▁`
  (quart de tour à droite).
- Les autres (`▂▃▅▆▇▉▊▋▍▎░▒▓`) restent : leur image n'existe pas.

**Règle des cycles.** Un caractère dont l'image n'existe pas dans le bloc reste tel quel, et
tout son cycle reste avec lui. C'est ce qui garantit les propriétés ci-dessous.

**Propriétés vérifiées par les tests, pour tout caractère c :**
- H(H(c)) = c, V(V(c)) = c, L(R(c)) = c et R(R(R(R(c)))) = c ;
- pour les cadres et les blocs, R(R(c)) = H(V(c)), c'est-à-dire qu'un demi-tour est le même
  par deux quarts de tour ou par deux retournements. Pour les signes, ce n'est pas toujours
  vrai : `(` ne pivote pas mais se retourne ;
- l'image d'un cadre est un cadre, l'image d'un bloc est un bloc ;
- aucune lettre ni aucun chiffre, ni avant ni après.

La table n'est pas seulement vérifiée contre elle-même : une liste de paires écrite à la main,
qui contient au moins toutes les paires citées dans cette section, est vérifiée une à une.

### 5.7 Coller un dessin venu d'ailleurs

**Quel contenu coller.** Quand `Event::Paste(text)` arrive sans curseur de texte :
- Si le texte est celui de la dernière copie faite dans Asciitect, on colle le clip interne,
  comme aujourd'hui : couleurs, fonds et glyphes sans caractère sont gardés. La comparaison se
  fait sur `clipboard_text`, après avoir ramené `\r\n` et `\r` à `\n` et retiré les fins de ligne
  finales des deux côtés.
- Sinon, le texte devient un clip neuf. Il se colle comme le clip interne :
  - sous le pointeur, sinon au coin de la sélection, sinon en (0, 0) ;
  - il flotte et l'outil passe à Select ;
  - Entrée ou Apply le pose, en une étape ; Échap ou Cancel l'annule.

  Le clip interne n'est pas remplacé. Copier le collage flottant le met dans le clip interne,
  comme aujourd'hui.

**Lecture du texte.**
- Une ligne de texte donne une ligne de cases. Les fins de ligne `\r\n`, `\n` et `\r` comptent
  chacune pour une.
- Chaque caractère prend une case, avec quatre exceptions :
  - la tabulation avance jusqu'à la colonne multiple de 8 suivante ;
  - une séquence d'échappement ANSI (`ESC [` … lettre finale) est retirée sans prendre de case ;
  - les autres caractères de contrôle (`char::is_control`) sont retirés de la même façon ;
  - le U+FEFF (marque d'ordre des octets) aussi.
- Ce que devient chaque caractère :
  - **un espace**, c'est-à-dire tout `char::is_whitespace` hors fins de ligne et tabulation,
    espace insécable comprise : une case vide, donc transparente ;
  - **un caractère présent dans la police** (`by_char`) : ce glyphe, de la couleur de glyphe
    choisie (la case « Glyph » de la colonne des couleurs), sur un fond transparent ;
  - **un caractère absent** : une case vide, et il est compté.
- Le texte n'ajoute aucun glyphe à la police. Les masques « Writes » du morceau 1 ne
  s'appliquent pas au collage, comme aujourd'hui.

**Recadrage.**
- Le bloc est recadré sur ses cases non vides : les lignes vides du haut et du bas, et les
  colonnes vides de gauche et de droite, sont retirées. Le coin haut-gauche de ce qui reste
  arrive sous le pointeur.
- Le bloc garde au plus 1 024 colonnes et 1 024 lignes (`MAX_CANVAS`). Le reste, à droite et en
  bas, est coupé.
- Si rien ne reste, par exemple un texte fait seulement d'espaces ou de caractères absents, rien
  ne flotte, et la barre d'état dit pourquoi jusqu'au geste suivant.

**Ce que dit la barre d'état.** Tant que le collage flotte, elle dit en gris ce qui a été perdu,
par exemple `3 characters not in the font: left empty` et `Cut to 1024 × 1024`. Le message
disparaît quand le collage est posé ou annulé.

**Couper, copier, coller ne passent que par le presse-papiers.** Dans la fenêtre, les actions
Cut, Copy et Paste ne viennent plus que des événements `Event::Cut`, `Event::Copy` et
`Event::Paste`. Quand la table des raccourcis les rend à partir d'une touche, ce qui n'arrive
qu'en ligne, elles sont ignorées. C'est ce qui corrige le défaut de 5.4 : en ligne, Ctrl+X ne
coupe plus deux fois, et Ctrl+V tape bien le texte dans l'outil texte.

**Cas inchangés.**
- Avec l'outil texte et son curseur, le texte est tapé (`paste_text`), comme aujourd'hui.
- Sur un calque verrouillé, rien n'est collé.
- En ligne, le comportement est le même.

### 5.8 Les boutons

- **Place.** Dans la bande au-dessus du dessin, après Grid et Transparency : un séparateur, puis
  quatre boutons à icône dans l'ordre de 5.5, un séparateur, puis Apply et Cancel.
  - Si `lot5-sites` n'est pas encore dans `main` quand ce morceau se construit, la bande a encore
    le nom de l'outil en tête et Apply et Cancel sur une seconde rangée qui apparaît pendant un
    collage. Les quatre boutons vont alors au bout de la première rangée.
  - Le constructeur se remet à jour sur `main` avant la fusion (contrainte de Mickaël), et la
    disposition finale est celle de cette section.
- **Toujours présents**, grisés quand la commande est sans effet (5.5). **Apply et Cancel aussi**
  (décision 10) : toujours là, grisés hors collage.
- **Deux lignes si la fenêtre est étroite** (décision 10). La bande passe à la ligne quand la
  place manque, sous environ 1 050 px de large, et la seule chose qui en décide est la largeur
  de la fenêtre : jamais la sélection, le collage ou un survol. À 880 × 560, elle a donc toujours
  deux lignes ; à 1 280 de large, une seule.
- **Infobulle** : le nom et la touche, comme les autres boutons d'action (`Flip horizontally ·
  Shift+H`). Un bouton grisé garde la même infobulle.
- **Icônes** dessinées comme les autres (`crates/asciitect_app/src/icons.rs`) :
  - pour les retournements, deux triangles de part et d'autre d'un axe en pointillé, l'un plein ;
  - pour les quarts de tour, une flèche en arc.
- **Rien ne bouge.** Ni l'apparition, la disparition ou le flottement d'une sélection, ni un
  survol ne déplacent un widget de la bande ou le canevas (`crates/asciitect_app/tests/ui/steady.rs`
  quand il existe), à 880 × 560 comme à 1 280 × 800.
- **Aide.** L'aide (F1) liste les quatre commandes avec leurs touches, par la table des
  raccourcis.

### 5.9 Contraintes

- Aucune dépendance ajoutée, aucun changement de format de fichier : une transformation écrit des
  cases ordinaires.
- Les tables et la lecture du texte sont des fonctions pures d'`asciitect_core`, sans egui.
- **Le banc Edge ne touche jamais au vrai presse-papiers.** Il n'envoie ni Ctrl+C ni Ctrl+V. Un
  collage s'y essaie par un événement « paste » fabriqué dans la page (`ClipboardEvent` portant
  un `DataTransfer`).
- Les tests d'interface n'écrivent pas non plus dans le presse-papiers du système : ils envoient
  `Event::Paste` et lisent `OutputCommand::CopyText`, comme `tests/ui/commands.rs`.
- Les textes visibles sont en anglais, comme le reste de l'interface ; la traduction est un lot à
  part (`CLAUDE.md` point 6).
- **Travail parallèle.** Le lot B du plan de sortie touche les mêmes fichiers. Son plan,
  `docs/superpowers/plans/2026-10-17-sortie-lot-b.md`, n'est pas encore dans `main` : il est
  sur la branche `claude/laughing-wright-c60ff4`, où ses tâches sont numérotées.
  - Il fusionne `lot5-sites` : bande sans nom d'outil, `tests/ui/steady.rs`, fenêtres de test au
    vrai thème.
  - Il ramène dans l'image la position d'un collage (tâche 3).
  - Il garde en cache l'image d'une sélection flottante tant que sa clé ne change pas (tâche 5).

  Ce morceau part de `main` tel qu'il est et se remet à jour sur `main` avant la fusion. Il
  garde alors les règles du lot B, et ajoute ses cas à `steady.rs` s'il existe.
  **Retourner un collage flottant ne change pas son contour** : la transformation doit donc
  être signalée comme un changement à la vue, sinon un cache montrerait l'ancien contenu. Pour
  préparer cela sans attendre le lot B, le contenu flottant porte un compteur de versions, qui
  augmente à chaque changement de son contenu. Un test
  le prouve en regardant ce qui est peint à l'écran (coller, retourner : les cases affichées
  changent), et non l'état interne.
- Raccourcis :
  - Shift+L ne choisit pas la ligne, et aucune des quatre touches ne déclenche autre chose ;
  - pendant la saisie de texte, Shift+H tape « H » ;
  - `shortcuts::belongs_to_page` laisse ces touches au navigateur comme les autres lettres, et
    egui les reçoit quand même.

### 5.10 Vérification sans intervention humaine

Tout est rattaché à `verify.ps1`.

**Cœur, tables.**
- Les propriétés de 5.6 sur tous les caractères de U+0020–007E, U+00A0–00FF et U+2500–259F.
- La liste de paires écrite à la main.
- Aucune lettre ni aucun chiffre.

**Cœur, session.**
- Retourner deux fois, quatre quarts de tour, ou droite puis gauche rendent un document
  identique.
- Une étape d'annulation par commande. Ctrl+Z rend les cases **et** le rectangle de sélection
  d'avant, Ctrl+Y les deux d'après. Même chose pour un déplacement par les flèches, à la souris,
  et pour la pose d'un collage. Un trait de crayon annulé ne touche pas la sélection.
- La position du quart de tour sur des blocs de 3 × 2, 2 × 3, 4 × 1 et 1 × 1.
- Au bord du canevas, le bloc est coupé, puis Ctrl+Z rend tout.
- Un glyphe sans caractère, ou dont le correspondant manque à la police, reste tel quel.
- Un second glyphe `/` au dessin différent reste tel quel, et retourner deux fois rend le
  document identique.
- Couleurs et fonds suivent leur case.
- Sans effet : calque verrouillé, pas de sélection, geste de la souris en cours.
- Un collage flottant est transformé sans étape d'annulation, puis posé en une seule.
- **La source est entièrement vidée** après la transformation d'une sélection posée de 3 × 2 :
  c'est le défaut de `placement_changes` décrit en 5.4.

**Cœur, lecture du texte.**
- Fins de ligne `\r\n` et `\r`, tabulation.
- Espaces et espace insécable transparents.
- `ESC [ 31m` retiré.
- Recadrage.
- Caractères absents comptés.
- Un caractère présent est trouvé par `by_char` même quand l'identifiant de son glyphe n'est
  pas son point de code.
- Un bloc de 1 100 colonnes est coupé à 1 024.
- Un texte vide, ou fait seulement d'absents.

**Interface (kittest).**
- `Event::Paste` d'un texte venu d'ailleurs : il flotte au bon endroit, puis Entrée donne les
  cases attendues.
- `Event::Paste` du texte de la dernière copie : couleurs et fonds gardés.
- Le message de la barre d'état pendant le collage, puis disparu après Apply.
- Les quatre boutons grisés sans sélection, actifs avec ; un clic retourne. Apply et Cancel
  grisés hors collage, actifs pendant.
- À 880 × 560, la bande a deux lignes ; à 1 280 × 800, une seule.
- La version en ligne, simulée dans la fenêtre de test : la touche Ctrl+V puis `Event::Paste`
  ne collent qu'une fois ; la touche Ctrl+X puis `Event::Cut` laissent le contenu coupé dans le
  clip et dans `OutputCommand::CopyText` ; avec l'outil texte, la touche Ctrl+V puis
  `Event::Paste` tapent le texte.
- `commands.rs` : les deux tests qui collaient `"x"` collent le texte copié.
- Shift+H, Shift+V, Shift+R et Shift+L agissent ; Shift+L laisse l'outil courant.
- En saisie de texte, Shift+H tape « H ».
- Un collage flottant retourné : les cases peintes à l'écran changent (5.9, cache du lot B).
- La bande ne bouge pas quand une sélection apparaît, flotte ou disparaît : dans `steady.rs`
  s'il existe à ce moment, sinon par un test de position des widgets dans `selection.rs`.
- Tout tient à 880 × 560.

**Banc Edge.** Un scénario colle un petit dessin par un événement « paste » fabriqué, le pose,
le retourne, et vérifie le résultat.

### 5.11 Disposition (maquette validée par Mickaël le 2026-10-17)

Maquette : `docs/maquettes/7a/selection/maquette-selection.png` (source `index.html` à côté).
Elle montre quatre états de la bande au-dessus du dessin :
- **A.** Rien n'est sélectionné : les quatre boutons sont grisés, à leur place.
- **B.** Une zone est sélectionnée : les boutons s'allument, avec l'infobulle au survol.
- **C.** Après Shift+H : `><(((º>` devient `<º)))><`, et le `º`, sans miroir, reste tel quel.
- **D.** Un chat collé depuis le Bloc-notes flotte, ses espaces laissent voir le dessin dessous,
  et Apply et Cancel suivent les quatre boutons.

Mickaël a choisi « toujours là, grisés sinon » en la voyant. Les icônes de la maquette sont
indicatives. La maquette n'est pas à l'échelle : à la taille réelle, la bande tient sur une
ligne au-delà d'environ 1 050 px de large et passe sur deux lignes en dessous (décision 10).
Apply et Cancel y sont aussi toujours présents, grisés hors collage.

### 5.12 Choix faits par moi, à réviser si besoin

| Choix | Raison | Pour l'annuler |
|---|---|---|
| Contenu des tables de signes (5.6), dont `«`↔`»`, `` ` ``↔`´`, `_`↔`¯`, `!`↔`¡` | Vrais miroirs dans la police intégrée | Retirer la paire de la table et de la liste écrite à la main |
| Shift+H et Shift+V (comme Aseprite), Shift+R et Shift+L | Touches libres et faciles à retenir | Changer `default_binding` ; le lot 5 d les rendra modifiables |
| Pas de commande « demi-tour » | Deux quarts de tour la font | Une cinquième commande |
| Les commandes agissent avec n'importe quel outil dès qu'il y a une sélection | Les boutons disent déjà s'ils sont actifs | Les limiter à l'outil Select |
| Collage d'un texte : espace insécable transparente, tabulation à 8, séquences ANSI retirées | Convention des terminaux, d'où viennent la plupart des dessins ASCII | Changer la lecture du texte |
| Recadrage sur ce qui est dessiné | Le coin du dessin arrive sous le pointeur, sans marge invisible | Garder lignes et colonnes vides |
| Limite de 1 024 × 1 024 | Aucun canevas n'est plus grand | La relever |
| La copie faite dans Asciitect est reconnue en comparant son texte | Seul moyen de garder couleurs et glyphes : egui ne passe que du texte | Toujours coller le texte |
| Pas de remplacement d'un caractère absent par un équivalent | Règle simple ; la barre d'état dit ce qui manque | Ajouter une petite table d'équivalents |
| Seul le glyphe attitré d'un caractère (`by_char`) change | Retourner deux fois rend toujours le document identique | Faire changer tous les glyphes du caractère |
| Tout geste de la souris en cours bloque les commandes | Un seul geste à la fois | Ne bloquer que le geste de l'outil Select |
| En ligne, Cut, Copy et Paste venus d'une touche sont ignorés | Le navigateur envoie toujours l'événement du presse-papiers ensuite ; c'est ce qui corrige le défaut de 5.4 | Dédoublonner autrement les deux événements |
| Ctrl+Z remet aussi le rectangle après un glissement à la souris et la pose d'un collage, pas seulement après les flèches | Même règle pour tout ce qui pose un contenu ; Ctrl+Z rend exactement l'état d'avant | Limiter aux flèches et aux quatre commandes |
| Compteur de versions du contenu flottant | Prépare la clé du cache du lot B sans l'attendre | Le retirer si le lot B signale le changement autrement |

### 5.13 Laissé au constructeur

- Les noms des fonctions, des types et des modules.
- La forme des tables : `match`, tableaux, ou décomposition en bras calculée.
- Le texte exact des messages et des infobulles, dans le ton de l'existant.
- Le dessin des icônes.
- Le scénario exact du banc Edge, et la façon d'y lire le résultat.

---

## 6. Morceau 4 — ellipse, rectangle plein, symétrie avec axe visible

### 6.1 Intention

Trois gestes que les artistes réclament (reproches R1120, R1519, R0507 pour les formes ; R0910,
R0979, R0951 pour la symétrie) et qu'aucun éditeur ASCII étudié n'offre ensemble :
- **Rectangle plein** : aujourd'hui le rectangle ne trace que son bord ; plein, il remplit aussi
  l'intérieur avec le même pinceau.
- **Ellipse** : on tire un cadre comme pour le rectangle, l'ovale s'inscrit dedans. Un cadre
  carré à l'écran donne un cercle, même avec des cases deux fois plus hautes que larges.
- **Symétrie** : on dessine d'un côté d'un axe tracé sur l'image, le reflet se dessine en même
  temps de l'autre côté, caractères retournés (`/` devient `\`). Pour un visage, un vaisseau, un
  cadre décoratif. Aucun éditeur ASCII lu n'a de symétrie (`research_notes/Audit concurrentiel
  éditeurs ASCII/editeurs_bureau.md`, Q5) : c'est un trait distinctif, et la table des reflets
  du morceau 3 le rend propre à l'ASCII.

### 6.2 Décisions de Mickaël (2026-10-21, questions à choix, maquette vue)

1. **Contour ou plein** : deux outils, Rectangle et **Ellipse**, et une case **« Filled »**
   commune aux deux, dans la ligne des options des outils, toujours là, grisée hors de ces deux
   outils. Écarté : quatre outils séparés (comme Aseprite), une touche maintenue.
2. **Symétries** : **gauche-droite, haut-bas, ou les deux** (quatre reflets). Écarté :
   gauche-droite seulement ; diagonales et rotations.
3. **Place de l'axe** : **au milieu de l'image à l'activation, déplaçable** en le faisant
   glisser, par demi-case. Écarté : toujours au milieu ; posé d'un clic.
4. **Outils qui se reflètent** : **tous ceux qui dessinent** — crayon, gomme, ligne,
   rectangle, ellipse, remplissage. Pipette, sélection et texte non. Écarté : crayon et gomme
   seuls ; le texte aussi.
5. **Mémoire** : la symétrie et la place des axes sont **enregistrées dans le fichier**, comme
   les cases carrées. Un ancien fichier s'ouvre sans symétrie. Écarté : oubliées à la
   fermeture ; gardées par le programme pour tous les dessins.
6. **Maj** maintenue pendant le tracé d'un rectangle ou d'une ellipse donne un **carré ou un
   cercle parfait à l'écran**, cases hautes comprises. Écarté : pas de contrainte ; Maj et Alt
   (depuis le centre).
7. **Place des interrupteurs de symétrie** : dans la **ligne des options des outils** (celle du
   lot B), après Writes, Fill et Filled. Écarté : la bande près de Grid ; la barre d'outils.
8. **Déplacer un axe** : par sa **poignée**, un triangle **hors de l'image**, au bord. Écarté :
   attraper la ligne elle-même ; Alt + glisser.
9. **Maquette validée telle quelle** : bouton Ellipse sous Rectangle, **touche O**, « Filled »
   dans la ligne d'options, axe en pointillé violet. Écarté : l'ellipse sur Maj+U.

### 6.3 Buts, non-buts, anti-buts

- **Buts** : tracer une ellipse ou un cercle, en contour ou plein ; remplir un rectangle ;
  obtenir d'un geste un carré ou un cercle qui le sont à l'écran ; dessiner avec un, deux ou
  quatre reflets autour d'axes visibles et déplaçables, caractères retournés ; retrouver ses axes
  en rouvrant le dessin ; tout cela sur l'un ou l'autre bouton de la souris, à travers les
  masques Writes, sur le bureau comme dans le navigateur.
- **Non-buts** (ce morceau) : Maj sur la ligne (angles de 45°) ; tracer depuis le centre ; un
  contour d'une autre épaisseur, ou d'un autre glyphe que le remplissage ; des caractères
  choisis selon la pente (`-`, `/`, `|`) le long d'une ellipse ou d'une ligne ; des symétries
  en diagonale ou en rotation (mandala) ; un axe oblique ; refléter le texte, un collage, une
  sélection qui flotte, les retournements et quarts de tour ; une touche par défaut pour les
  interrupteurs de symétrie (le lot 5 d rendra les touches modifiables) ; montrer l'axe dans
  un export.
- **Anti-buts** : un geste avec symétrie qui laisse un dessin non symétrique là où il a écrit,
  hors des caractères sans reflet ; un aperçu qui montre autre chose que ce qui sera écrit ;
  une lettre ou un chiffre qui change dans un reflet ; un trait qui commence sur la poignée
  d'un axe et dessine, ou l'inverse ; un widget ou le dessin qui bouge quand on allume ou
  éteint la symétrie, survole ou fait glisser une poignée (règle de Mickaël du 2026-10-17) ;
  un dessin sans symétrie dont le fichier change d'un octet.

### 6.4 Le code, tel qu'il est (constaté le 2026-10-21 sur `d26b39f`, `main` `13e09a2` compris)

- **Outils** : `enum Tool { Pencil, Eraser, Line, Rect, Fill, Picker, Select, Text }`
  (`crates/asciitect_core/src/session.rs:27`). L'outil est fixé à l'appui (`Drag`, 122) ;
  `pointer_down_by` (441), `pointer_drag` (519), `pointer_up_by` (555). Au relâchement, Line et
  Rect écrivent `paint_brush(&line_cells(..))` ou `paint_brush(&rect_cells(..))` ; Échap annule
  (`cancel_pointer_gesture`, 537).
- **Formes** : `line_cells` (Bresenham) et `rect_cells` (bord seul, chaque case une fois) dans
  `crates/asciitect_core/src/shape.rs`, en coordonnées de cases, sans géométrie de pixels. Un
  seul glyphe, celui du pinceau ; aucune contrainte Maj ; `canvas.rs gestures()` (319) ne lit
  aucune touche de modification.
- **Écriture** : `paint_brush` (1059) → `resolve_brush` → `write_with` → `rule_edit` →
  `cell_edit` (999 : calque verrouillé ignoré, cases hors image retirées, doublons fondus, cases
  inchangées filtrées) → `commit` → `one_step`, une étape d'annulation. Crayon et gomme passent
  par `stroke_brush` et un groupe ouvert par `begin_gesture` / `end_gesture`. Masques :
  `Mask::paint` et `Mask::erase` (`mask.rs`). Remplissage : `FillMode { everywhere,
  all_frames }` ; l'appui ne fait rien si `can_fill` (1073) dit que la case pressée ne
  changerait pas.
- **Aperçu** : `Session::preview()` (585) rend les cases d'un tracé de Line ou Rect ;
  `canvas_overlay::gesture()` les peint par `painted_preview` (729), à travers le masque ;
  crayon et gomme montrent aussi la case survolée.
- **Clic droit** : `set_right_tool` refuse Select et Text ; `ToolSettings { right_tool, mask,
  fill }` (69) suit les nouveaux dessins en mémoire ; seul l'outil du clic droit survit à un
  relancement (`preferences.rs`, noms par `tool_name` / `tool_of`).
- **Reflets de caractères** : `Turn` et `turned_char` (`crates/asciitect_core/src/turn.rs`) ;
  `turned_glyph` (`session/selection.rs:35`) ne change que le glyphe attitré d'un caractère
  (`by_char`). Ces tables sont celles du morceau 3.
- **Géométrie d'une case** : `CellGeometry::of(font, shape)` (`cell_shape.rs:37`), `cell_w` et
  `cell_h` ; à l'écran, une case mesure `cell_w × cell_h` à l'échelle près.
- **Bord du canevas** : huit poignées carrées de 10 points, à 9 points de l'image
  (`crates/asciitect_app/src/resize.rs`), toujours là quand le dessin est modifiable ; **toute la
  bande du bord** se tire pour redimensionner (`hit_rect`) ; le canevas laisse cette marge
  (`HANDLE_GUTTER`, 14 points). La poignée du milieu de chaque côté tombe sur la place par
  défaut d'un axe.
- **Fichier** : texte strict, ligne à ligne (`crates/asciitect_io/src/project.rs`) :
  `asciitect 1` pour un dessin natif, `asciitect 2` + `cells square` pour un dessin carré,
  « needs a newer version » au-delà.
- **Ligne des options** : depuis le lot B (dans `main`), Writes et Fill sont sur une ligne à
  eux sous la bande (`crates/asciitect_app/src/tool_options.rs`) ; chaque groupe est toujours
  là, grisé quand il est sans effet, et la ligne passe à la ligne par groupes
  (`layout::group_breaks`). Les tests « rien ne bouge » sont dans
  `crates/asciitect_app/tests/ui/steady.rs`.
- **Barre d'outils** : `tools.rs TOOLS` (8 boutons), icônes dessinées en formes egui
  (`icons.rs`), noms et touches dans `shortcuts.rs` (Rect = U ; O seul est libre, Ctrl+O ouvre).
- **Listes de tous les outils** à compléter : `session.rs` (les `match` sur `Tool`), `preferences.rs`,
  `shortcuts.rs` (191 et son test), `tools::TOOLS`, `core/tests/model.rs`.

### 6.5 Ellipse et rectangle plein

- **Cadre** : de la case de l'appui à la case du pointeur, bornes comprises, comme le rectangle.
- **Ellipse en contour** : les cases de l'ellipse inscrite dans le cadre. Propriétés exigées :
  - chaque case une fois, toutes dans le cadre, et au moins une sur chacun des quatre côtés ;
  - symétrique gauche-droite et haut-bas dans son cadre ;
  - fermée et sans trou : chaque case touche la suivante (par un côté ou un coin), et un cadre
    d'au moins 3 × 3 donne une boucle ;
  - fine : aucun carré de 2 × 2 cases pleines, sauf quand le cadre a 2 cases ou moins de large
    ou de haut ;
  - un cadre d'une seule ligne ou d'une seule colonne donne ce segment ; 1 × 1, une case.
- **Ellipse pleine** : le contour et tout l'intérieur ; sur chaque ligne, ses cases se suivent
  sans trou.
- **Rectangle plein** : toutes les cases du cadre.
- **Pinceau** : contour et intérieur reçoivent le même glyphe et les mêmes couleurs, à travers
  les masques Writes, comme le rectangle aujourd'hui.
- **Geste** : aperçu pendant le glissement avec le vrai rendu (comme la ligne et le rectangle),
  Échap annule, écriture au relâchement en une étape d'annulation. Sur l'un ou l'autre bouton.

### 6.6 Maj : carré et cercle parfaits à l'écran

- Pour Rectangle et Ellipse seulement, pendant le glissement : l'aperçu suit Maj en direct, et
  l'état de Maj au relâchement décide.
- Le cadre garde son coin à la case de l'appui et s'étend vers le pointeur. Sa largeur et sa
  hauteur, en cases, sont choisies pour que `colonnes × cell_w` et `lignes × cell_h` soient les
  plus proches possible. La plus grande des deux dimensions tirées décide, **mesurée à l'écran**
  (en pixels, pas en cases) : le cadre couvre toujours le pointeur. Exemples : police 8 × 16
  native, un cadre de 4 lignes a 8 colonnes, et un glissement de 6 colonnes sur 4 lignes
  (48 contre 64 pixels) donne 8 × 4 ; police 8 × 8 ou cases carrées, autant de lignes que de
  colonnes.
- Ce qui sort de l'image est coupé, comme aujourd'hui.

### 6.7 La symétrie : règle d'écriture

- **État** : deux axes indépendants, chacun allumé ou éteint, avec une place :
  - l'axe **vertical** fait le reflet gauche-droite ; sa place `P` se compte en demi-cases depuis
    le bord gauche, de 1 à `2 × colonnes − 1` : `P` pair passe entre deux colonnes, `P` impair
    au milieu d'une colonne ;
  - la colonne `c` se reflète en `P − 1 − c` ; l'axe horizontal fait de même avec les lignes.
- **Copies d'un geste** : le geste lui-même, plus son reflet gauche-droite si l'axe vertical est
  allumé, son reflet haut-bas si l'axe horizontal l'est, et le reflet des deux (la diagonale)
  si les deux le sont : jusqu'à quatre copies.
- **Glyphe d'une copie** : celui du pinceau, retourné par la table du morceau 3
  (`Turn::FlipHorizontal`, `Turn::FlipVertical`, les deux pour la diagonale), par la même règle
  que `turned_glyph` : un caractère sans reflet, une lettre, un chiffre ou un glyphe sans
  caractère restent tels quels. Les couleurs ne changent pas. La gomme efface ses reflets.
- **Cases hors de l'image** : retirées.
- **Quand plusieurs copies tombent sur la même case**, celle qui « possède » ce côté de l'axe
  gagne : le geste lui-même du côté (ou dans le quart) où l'appui a commencé, chaque reflet du
  sien. Une case posée sur un axe (`P` impair) appartient au côté de l'appui : elle garde le
  glyphe du geste, même s'il a un reflet. Un appui posé sur un axe compte du côté gauche (ou
  du haut) ; au croisement des deux axes, dans le quart en haut à gauche. Si la copie
  propriétaire n'écrit pas cette case, la première qui l'écrit gagne, dans l'ordre compté depuis
  la propriétaire (pour la propriétaire « gauche-droite » : gauche-droite, le geste, diagonale,
  haut-bas) ; l'ordre fixe (le geste, gauche-droite, haut-bas, diagonale) cassait la symétrie
  avec deux axes (constaté à l'exécution, 2026-10-21). Conséquence : une ligne tirée par-dessus l'axe reste
  symétrique (`/` à gauche, `\` à droite), au lieu d'un mélange.
- **Crayon et gomme** : le côté de l'appui est fixé au début du trait, pour tout le trait, et
  la règle vaut pour tout le trait, pas seulement pour chaque bout : le trait retient, pour
  chaque case, si sa copie propriétaire l'a déjà écrite. Un reflet n'écrase jamais une case que
  sa propriétaire a écrite plus tôt dans le même trait ; la propriétaire, elle, écrase toujours.
  Exemple : un `/` posé à gauche reste `/` quand le crayon passe ensuite sur son reflet, à
  droite de l'axe.
- **Remplissage** : chaque copie agit comme un clic sur sa case reflétée, avec son glyphe
  retourné, en « Touching cells » comme en « Everywhere », et sur toutes les images si « All
  frames » est coché. Toutes les zones sont calculées sur l'image d'avant le clic, puis la
  règle de la case partagée s'applique. Exemple : sur un dessin symétrique, « Everywhere » sur
  un `(` avec un pinceau `[` change aussi les `)` en `]`. Le clic agit dès qu'une des copies
  change au moins une case, même si la case pressée ne change pas ; une copie dont la case
  reflétée sort de l'image ne fait rien.
- **Masques** : chaque copie écrit à travers les masques Writes, comme le geste.
- **Annulation** : un geste et ses reflets font une seule étape.
- **Aperçu** : la ligne, le rectangle et l'ellipse montrent toutes leurs copies pendant le
  glissement ; le crayon et la gomme montrent la case survolée et ses reflets. L'aperçu et
  l'écriture passent par la même fonction des copies.
- **Calque verrouillé** : rien, comme aujourd'hui.
- **Ne se reflètent pas** : pipette, sélection, texte, collage, sélection qui flotte,
  retournements et quarts de tour.

### 6.8 L'axe à l'écran et sa poignée

- **L'axe** : un trait en pointillé violet sur toute la hauteur (ou la largeur) de l'image, à
  sa place exacte, entre deux colonnes ou au milieu d'une colonne, par-dessus les cases et la
  grille. Il n'est dans aucun export, vignette, film ou rendu du CLI.
- **La poignée** : un petit triangle violet pointé vers l'image, dans la bande du bord, hors
  de l'image : au-dessus du bord haut pour l'axe vertical, à gauche du bord gauche pour l'axe
  horizontal. Elle n'est montrée que si ce bord de l'image est à l'écran, comme les poignées
  de taille.
- **Faire glisser** : sur la surface du triangle, la poignée de l'axe passe avant la bande de
  redimensionnement ; partout ailleurs, la bande redimensionne comme avant. L'axe suit le
  pointeur par demi-case, sans sortir de `1 … 2 × colonnes − 1`. Curseur de redimensionnement
  horizontal (ou vertical) au survol et pendant le glissement, infobulle « Drag to move the
  axis ». Échap pendant le glissement remet l'axe où il était. Le relâchement fait une étape
  d'annulation, sauf si l'axe n'a pas bougé.
- **La poignée du milieu du bord** : quand l'axe est au milieu, le triangle est dessiné
  par-dessus elle et prend le pointeur ; ce côté se redimensionne par le reste de la bande.
- **Rien ne bouge** : allumer ou éteindre un axe, survoler ou faire glisser sa poignée ne
  déplace ni un widget ni le dessin. La bande du bord a déjà sa place (`HANDLE_GUTTER`).

### 6.9 Les réglages : l'outil Ellipse, « Filled », « Mirror »

- **Outil Ellipse** : un bouton juste après Rectangle dans la barre d'outils ; touche **O** ;
  nom « Ellipse », infobulle « Ellipse · O » ; il peut aller sur le clic droit ; il s'enregistre
  dans les préférences comme outil du clic droit ; l'aide (F1) le liste par la table des
  raccourcis.
- **« Filled »** : un interrupteur dans la ligne des options, après le groupe Fill. Une seule
  valeur pour Rectangle et Ellipse. Toujours là, grisé quand ni Rectangle ni Ellipse n'est sur
  l'un des deux boutons, avec une infobulle qui dit pourquoi, comme Fill. Il vit avec les
  réglages des outils (`ToolSettings`) et se garde comme Fill : il suit un nouveau dessin, pas
  un relancement.
- **« Mirror »** : au bout de la ligne des options, un libellé « Mirror » puis deux
  interrupteurs à icône : « Mirror left-right » (axe vertical) et « Mirror top-bottom » (axe
  horizontal). Toujours actifs, quel que soit l'outil : ce sont des réglages du dessin.
  Allumer un axe le place au milieu de l'image (`P = colonnes`, ou `lignes`), à chaque fois.
- **Changer la symétrie** (allumer, éteindre, déplacer un axe) fait une étape d'annulation et
  marque le dessin modifié, comme le pas carré : c'est un réglage enregistré dans le fichier.
- **Taille du canevas** : quand le canevas change de taille, chaque axe allumé revient au milieu
  de la nouvelle image, dans la même étape d'annulation que le changement de taille. Ctrl+Z
  rend l'ancienne taille et l'ancienne place.
- **Place** : dans `tool_options.rs`, chacun comme un groupe de plus que la ligne garde entier
  quand elle passe à la ligne (`layout::group_breaks`).

### 6.10 Le fichier

- **Aucun axe allumé** : le dessin s'écrit exactement comme aujourd'hui (format 1, ou format 2
  s'il est carré), octet pour octet.
- **Au moins un axe allumé** : format 3. Première ligne `asciitect 3`, puis `canvas`, puis la
  ligne `cells native` ou `cells square` (obligatoire, comme en format 2), puis la ligne
  `mirror <v> <h>` (obligatoire en format 3) : `<v>` est la place de l'axe vertical en
  demi-cases, ou `-` s'il est éteint ; `<h>` de même pour l'axe horizontal. Exemple :
  `mirror 80 -` pour un canevas de 80 colonnes, reflet gauche-droite au milieu.
- **Lecture** : format 3 → `cells` puis `mirror` ; une place hors de `1 … 2 × n − 1`, ou une
  valeur qui n'est ni un nombre ni `-`, est refusée avec un message qui la nomme ; `mirror - -`
  est accepté (aucun axe). Format 4 et plus → « needs a newer version ». Une version d'avant ce
  morceau refuse proprement un dessin symétrique (« needs a newer version of Asciitect
  (format 3) ») et lit tous les autres.
- La lecture de l'en-tête passe à un maximum de 3 pour un dessin ; `.asciifont` reste au format 1.
  [fusion de la conversion d'image, 2026-10-22] Le format 4 est venu ensuite : le format 3 suivi,
  après les cels, de l'image de référence. La lecture va jusqu'à 4, et c'est le format 5 qui
  demande une version plus récente.
- La copie de secours, l'enregistrement en ligne et le CLI passent par la même écriture ; le
  rendu du CLI ignore la symétrie.

### 6.11 Contraintes

- Les formes (ellipse, rectangle plein), la contrainte de Maj, les copies d'un geste, la règle
  de la case partagée et la lecture/écriture vivent dans `asciitect_core` et `asciitect_io`, en
  fonctions pures testées sans interface.
- Une seule fonction donne les copies d'un geste, pour l'écriture et pour l'aperçu.
- Une seule fonction donne le cadre contraint par Maj, à partir de `CellGeometry`.
- Le changement de symétrie est une opération de l'historique, comme `SetCellShape`.
- Aucune dépendance nouvelle. Textes de l'interface en anglais, en phrases entières, prêts pour
  la future table de traduction.
- Bureau et navigateur identiques.
- Rien ne bouge : chaque nouvel élément réserve sa place (`widgets::steady_*`), testé dans
  `crates/asciitect_app/tests/ui/steady.rs`.

### 6.12 Vérification sans intervention humaine

Tout est rattaché à `verify.ps1`.
- **Formes** : pour tous les cadres jusqu'à 12 × 12, dans les quatre sens de tracé, et quelques
  grands, l'ellipse en contour vérifie chaque propriété de 6.5 ; l'ellipse pleine contient le
  contour, n'a pas de trou et ses lignes sont continues ; le rectangle plein donne tout le cadre.
- **Maj** : table de cadres contraints pour les géométries 8 × 16 native, 8 × 8, 8 × 16 en
  cases carrées et 16 × 8, dans les quatre sens.
- **Symétrie** : table des reflets d'une case pour `P` pair et impair, et au bord ; cases hors
  de l'image retirées ; exemples de la règle de la case partagée (ligne par-dessus l'axe,
  crayon qui traverse, quatre quarts) ; sessions au hasard (`core/tests/model.rs`) : sur un
  calque vide, après tout geste avec des axes au hasard et un pinceau pris parmi des
  caractères qui ont un reflet, le calque est égal à son propre reflet, hors des cases posées
  sur un axe et des cases dont le reflet sort de l'image ; un `/` posé puis repassé par un
  crayon qui traverse l'axe reste `/`.
- **Masques** : les reflets respectent les masques (`every_writing_tool_respects_the_mask`
  étendu à l'ellipse et à la symétrie) ; l'aperçu montre ce qui sera écrit
  (`the_preview_shows_what_will_be_written`, idem).
- **Historique** : un geste et ses reflets font une étape ; allumer, éteindre, déplacer un axe
  en font une ; une taille changée remet l'axe au milieu et Ctrl+Z rend les deux.
- **Fichier** : un dessin sans axe s'écrit à l'identique (tests existants inchangés) ;
  aller-retour en format 3, natif et carré ; places refusées au bord et au-delà ; `mirror - -`
  accepté ; format 4 refusé avec « newer version ».
- **Interface** (kittest) : bouton Ellipse et touche O ; « Filled » grisé ou actif selon l'outil
  de chaque bouton ; un interrupteur Mirror allumé peint l'axe à sa place ; glisser le triangle
  déplace l'axe par demi-case ; le triangle prend le glissement devant la poignée du milieu, et
  la bande redimensionne ailleurs ; Maj + glisser une ellipse écrit un cercle ; un export PNG
  ne contient pas l'axe ; rien ne bouge en allumant, survolant et faisant glisser, à 880 × 560
  comme à 1 280 × 800.
- **Navigateur** : un scénario du banc Edge allume « Mirror left-right », trace une ligne avec
  `/` du côté gauche, enregistre : le fichier est en format 3 avec sa ligne `mirror`, la case
  reflétée porte `\`, et le dessin rouvert garde son axe.

### 6.13 Disposition (maquette validée par Mickaël le 2026-10-21)

Maquette : `docs/maquettes/7a/formes/maquette-formes.png` (source `index.html` à côté). Quatre
états :
- **A.** Rectangle choisi, « Filled » allumé : le bouton Ellipse sous Rectangle, « Filled » et
  « Mirror » au bout de la ligne des options.
- **B.** Symétrie gauche-droite : l'axe violet et sa poignée au-dessus de l'image ; la moitié
  droite d'un vaisseau se dessine en reflet, `/` devenant `\`.
- **C.** Les deux axes : un coin dessiné, trois reflets ; infobulle de la poignée.
- **D.** Ellipse avec Maj sur des cases 8 × 16 : un cercle, puis le même plein.

Les icônes sont indicatives, et la maquette n'est pas à l'échelle. Elle ne montre pas les
poignées de taille du bord : le triangle passe devant celle du milieu (6.8).

### 6.14 Choix faits par moi, à réviser si besoin

| Choix | Raison | Pour l'annuler |
|---|---|---|
| Sur une case partagée, la copie du côté où elle tombe gagne | Le résultat reste symétrique, même pour un trait qui traverse l'axe | Faire toujours gagner le geste |
| Un clic de remplissage hors de l'image ne fait rien, même si un reflet tomberait dedans | La bande du bord sert aux poignées ; un clic là ne doit jamais peindre | Laisser agir le reflet |
| Changer la symétrie est une étape d'annulation et marque le dessin modifié | C'est enregistré dans le fichier, comme le pas carré ; un seul mécanisme | La sortir de l'historique |
| Allumer un axe le remet au milieu, à chaque fois | La décision 3 telle quelle ; simple à prévoir | Garder la dernière place tant que le dessin est ouvert |
| Une taille changée remet les axes au milieu | Règle prévisible, qui s'annule avec la taille | Garder la place comptée depuis le bord |
| Le triangle passe devant la poignée de taille du milieu | Toute la bande du bord redimensionne déjà | Déplacer l'une ou l'autre poignée |
| Pas de triangle quand son bord est hors de l'écran | Comme les poignées de taille ; il ne vole jamais un trait | Le coller au bord visible |
| « Filled » se garde comme Fill (nouveau dessin oui, relancement non) | Même règle pour toutes les options des outils | L'ajouter aux préférences |
| Le remplissage se reflète par clics reflétés, « Everywhere » compris | « Tout ce qui dessine se reflète » (décision 4), et l'exemple `(` / `)` le rend utile | Ignorer la symétrie pour Fill « Everywhere » |
| Violet pour l'axe | Distinct du bleu de la sélection et de l'orange du collage | Changer la couleur du thème |
| Maj se lit en direct et au relâchement | Comme les logiciels de dessin | Ne la lire qu'à l'appui |
| Avec Maj, la plus grande dimension se mesure à l'écran | Le cadre couvre toujours le pointeur | La mesurer en cases |
| Une case sur un axe garde le glyphe du geste ; un appui sur un axe compte à gauche (en haut) | On voit ce qu'on a posé ; une règle fixe | Ne rien écrire sur l'axe, ou n'y écrire que les glyphes sans reflet |
| Un trait de crayon retient ses cases pour toute sa durée | Le côté de l'appui reste maître pendant tout le trait | Appliquer la règle bout par bout |
| Un clic de remplissage agit si une seule copie change quelque chose | Sinon l'exemple `(` / `)` échouerait quand la case pressée a déjà le pinceau | Garder le refus sur la seule case pressée |

### 6.15 Laissé au constructeur

- Les noms des fonctions, des types et des modules.
- L'algorithme de l'ellipse, tant que les propriétés de 6.5 tiennent.
- Le dessin des icônes, la valeur exacte du violet et le motif du pointillé.
- Le texte exact des infobulles, dans le ton de l'existant.
- Le découpage en tâches, et le scénario exact du banc Edge.
