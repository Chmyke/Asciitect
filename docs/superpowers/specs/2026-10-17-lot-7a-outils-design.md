# Lot 7 a — outils : découpage, morceau 5 (message d'échec) et morceau 1 (masques, clic droit, remplissage)

Date : 2026-10-17. Décisions de Mickaël par questions à choix, dans la session de veille des
reproches d'utilisateurs. Sources : `CLAUDE.md` points 7 a, 8 a et 9 c ;
`research_notes/Audit concurrentiel éditeurs ASCII/thaum_painter.md` (l'idée vient de Thaum
Painter) ; `reports/Reproches utilisateurs ASCII et pixel art.md` (les retours qui la
soutiennent, identifiants `Rxxxx` de la base `reports/… base.xlsx`).

Les morceaux 2, 3 et 4 seront cadrés plus tard, chacun dans sa propre section ajoutée à ce
document.

---

## 1. Découpage et ordre (décidé)

Le lot 7 a élargi réunit cinq morceaux presque indépendants. Ils sont cadrés, codés et vérifiés
l'un après l'autre, comme le lot 5. Ordre choisi par Mickaël : **5 → 1 → 2 → 3 → 4**.

| Morceau | Contenu | État |
|---|---|---|
| 5 | Message quand la fenêtre ne peut pas s'ouvrir, ou quand le programme plante | codé (section 2) |
| 1 | Masques de canaux, outil du clic droit, remplissage enrichi | cadré ici (section 3) |
| 2 | Pas carré (`CLAUDE.md` 8 a) | à cadrer |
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
