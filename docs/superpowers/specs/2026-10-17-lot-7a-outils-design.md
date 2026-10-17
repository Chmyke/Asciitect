# Lot 7 a — outils : découpage, morceau 5 (message d'échec), morceau 1 (masques, clic droit, remplissage) et morceau 2 (cases carrées)

Date : 2026-10-17. Décisions de Mickaël par questions à choix, dans la session de veille des
reproches d'utilisateurs. Sources : `CLAUDE.md` points 7 a, 8 a et 9 c ;
`research_notes/Audit concurrentiel éditeurs ASCII/thaum_painter.md` (l'idée vient de Thaum
Painter) ; `reports/Reproches utilisateurs ASCII et pixel art.md` (les retours qui la
soutiennent, identifiants `Rxxxx` de la base `reports/… base.xlsx`).

Les morceaux 3 et 4 seront cadrés plus tard, chacun dans sa propre section ajoutée à ce
document.

---

## 1. Découpage et ordre (décidé)

Le lot 7 a élargi réunit cinq morceaux presque indépendants. Ils sont cadrés, codés et vérifiés
l'un après l'autre, comme le lot 5. Ordre choisi par Mickaël : **5 → 1 → 2 → 3 → 4**.

| Morceau | Contenu | État |
|---|---|---|
| 5 | Message quand la fenêtre ne peut pas s'ouvrir, ou quand le programme plante | codé (section 2) |
| 1 | Masques de canaux, outil du clic droit, remplissage enrichi | codé (section 3) |
| 2 | Pas carré (`CLAUDE.md` 8 a) | cadré ici (section 4) |
| 3 | Sélection : retourner, pivoter avec correspondance des glyphes, coller un dessin ASCII venu d'ailleurs | à cadrer |
| 4 | Ellipse, rectangle plein, symétrie avec axe visible | à cadrer |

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
