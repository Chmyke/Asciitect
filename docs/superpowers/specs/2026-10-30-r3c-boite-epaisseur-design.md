# R3c : boîte à jonctions et épaisseur des formes

Date : 2026-10-30. Feuille de route : `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`
(lot R3). Cadre : `docs/superpowers/specs/2026-10-23-r3-outils-design.md` (décisions 1 et 2), point 9
de `research_notes/Audit concurrentiel éditeurs ASCII/ascii_motion.md`. Mécanisme des variantes :
`docs/superpowers/specs/2026-10-23-r3b-selection-libre-design.md`.

## Intention

Tracer des cadres et des tableaux en vrais caractères de dessin (`┌─┐`, `╔═╗`…) sans chercher les
raccords à la main : quand deux boîtes se touchent ou se croisent, l'outil pose tout seul `├`, `┼`,
`╦`. La police est la matière : un style n'est offert que si la police du document a tous ses
caractères. En plus, la ligne, le rectangle et l'ellipse gagnent une épaisseur, écartée de R2.

## Constat (mesuré le 2026-10-30 sur `main` `79f2d4f`)

- Rectangle et Ellipse écrivent un seul glyphe (le glyphe courant) sur leur contour
  (`asciitect_core::shape`, `Session::shape_cells`), pleins avec « Filled », carrés en tenant Maj
  (`square_shapes`). Ligne, Rectangle et Ellipse font toujours une case d'épaisseur.
- Seuls le crayon et la gomme ont une pointe (`BrushTip`, `footprint`, groupe Brush de la ligne des
  réglages, touches `[` et `]`).
- Les variantes n'existent que sur Select (`tools.rs`, `SELECT_VARIANTS`, `SelectShape`) ; l'info-bulle
  suppose exactement deux autres variantes (`ClickAgain { first, second }`).
- `asciitect_core::turn` connaît déjà les bras de chaque caractère de dessin U+2500..U+257F (haut,
  droite, bas, gauche ; aucun, fin, épais, double) et retrouve le caractère d'un jeu de bras.
- Polices fournies : sept ont tout U+2500..U+259F ; VGA 8×16, VGA 9×16, EGA 8×14 et CGA Thin n'ont que
  le jeu du PC (simple, double, mélanges simple et double ; ni épais ni arrondi).

## Décisions de Mickaël (2026-10-30, questions à choix, A1 chaque fois)

1. **La boîte est une variante du seul Rectangle.** Les tableaux se font en posant des rectangles qui
   se touchent ; pas de ligne de boîte, pas de bouton à part.
2. **Une épaisseur commune** à Ligne, Rectangle et Ellipse, de 1 à 20 cases. Le cadre grandit vers
   l'intérieur (la forme reste où on l'a tirée) ; la ligne prend une pointe ronde, ronde à l'écran.
   La boîte reste fine : le réglage est grisé, avec la raison.
3. **Style grisé si la police n'a pas tous ses caractères** ; l'info-bulle nomme les absents. On ne
   dessine jamais un caractère que la police n'a pas.

## Ce qui se voit

### La boîte

- Le bouton Rectangle porte le petit triangle des variantes. Recliquer sur Rectangle déjà choisi
  ouvre son menu : **Rectangle**, puis les cinq styles de boîte **Single** `┌─┐`, **Double** `╔═╗`,
  **Heavy** `┏━┓`, **Rounded** `╭─╮`, **ASCII** `+-+`. Chaque ligne du menu montre un petit cadre
  dessiné **avec la police du document** (son vrai rendu, pas une icône). Le bouton montre la
  variante en force.
- Touches : `U` reste Rectangle (le rectangle ordinaire) ; une touche libre (`K` proposé) prend la
  boîte dans son dernier style. Comme Select, la variante vaut pour le bouton, donc pour les deux
  boutons de la souris quand Rectangle est aussi l'outil du clic droit.
- Un style dont la police n'a pas tous les caractères est grisé dans le menu ; son info-bulle dit
  « This font has no ┏ ┓ ┗ ┛ ━ ┃ … » (la liste des absents). Si la police du document perd le style
  en force (changer de police garde tous les glyphes de l'ancienne : cela n'arrive qu'au lancement,
  à un nouveau dessin, ou quand l'historique retire un glyphe), la boîte se replie sur Single, sinon sur ASCII, sinon sur le Rectangle
  ordinaire, sans message ; le menu montre pourquoi.
- Tirer une boîte trace son cadre en caractères du style. **L'aperçu montre déjà les raccords**
  (règle de l'aperçu en direct), tels que le relâchement les écrira.
- « Filled » vaut pour la boîte : l'intérieur prend le glyphe courant, comme un rectangle plein
  (il écrase ce qui était là, sans raccord). Maj (forme carrée, `square_shapes` et `square_corner`)
  s'applique avant tout, comme aujourd'hui ; le pas carré du document change seulement la
  géométrie des cases. La symétrie vaut aussi.

### L'épaisseur

- Le groupe Brush de la ligne des réglages suit l'outil : crayon ou gomme, sa pointe comme
  aujourd'hui ; Ligne, Rectangle ou Ellipse, le bouton montre une icône d'épaisseur et le nombre,
  et son menu n'a que le compteur (pas de forme). Avec la boîte, le groupe est grisé, info-bulle
  « Box lines are one cell thick ». Aucun autre bouton ne bouge, la largeur du groupe ne change pas.
- `[` et `]` et la molette sur le bouton changent l'épaisseur quand l'outil des formes est le sujet
  du groupe. Ordre pour choisir ce sujet : outil gauche s'il est crayon, gomme, ligne, rectangle ou
  ellipse ; sinon l'outil droit s'il en est un.
- L'épaisseur se retient dans les préférences, comme la pointe ; rien ne change dans le fichier.

## Règles

### Bras et raccords

- Chaque case du contour d'une boîte reçoit des **bras** dans son style : vers ses voisines du
  contour (un coin en a deux, un bord deux en ligne droite). Une boîte d'une seule ligne ou d'une
  seule colonne est un trait droit (`─` ou `│`) d'un bout à l'autre ; une seule case donne `─`.
- Le raccord se fait avec la case **déjà présente sur le calque et l'image où l'on dessine** :
  si c'est un caractère de dessin à bras (table de `turn.rs`, arcs comptés comme coins simples),
  ses bras sont gardés dans les directions où la boîte n'en met pas ; dans celles où elle en met,
  le bras de la boîte l'emporte. Toute autre case (lettre, espace, bloc, case vide) est écrasée.
- Le caractère écrit est celui qui a exactement ces bras, **s'il existe et que la police l'a**.
  Sinon, tous les bras prennent le style de la boîte (même directions) : ce caractère-là existe
  toujours pour Single, Heavy et Double dès deux bras, et la police l'a puisque le style n'est pas
  grisé. Exemple : un cadre épais qui croise un double donne `╋`.
- **Rounded** : les coins seuls sont des arcs (`╭╮╯╰`) ; une case à trois ou quatre bras est simple
  (`├`, `┼`).
- **ASCII** : `-` pour un bord horizontal, `|` pour un vertical, `+` aux coins ; une case déjà `-`,
  `|` ou `+` croisée à angle droit devient `+`. Les caractères Unicode de dessin rencontrés par une
  boîte ASCII sont écrasés, et `- | +` rencontrés par une boîte Unicode aussi (ils n'ont pas de bras
  sûrs : `+` peut être un plus).
- Hors du dessin : les bras se calculent sur la forme entière (une boîte qui dépasse garde ses bords
  droits) ; seules les cases dans le dessin sont lues et écrites, comme aujourd'hui. L'aperçu fait
  le même calcul que le relâchement.
- Plusieurs cases du même tracé ne se raccordent qu'avec ce qui était là avant le tracé (le tracé
  se calcule d'un coup, sur l'état d'avant).
- Symétrie : chaque copie reflétée reçoit les bras reflétés (`turned_arms` de `turn.rs`), puis se
  raccorde comme ci-dessus avec sa case d'arrivée.
- Masques : la boîte écrit le glyphe calculé sur le canal Glyphe, les couleurs courantes sur Couleur
  et Fond, selon les interrupteurs Writes, comme Rectangle.
- Annuler et rétablir : un tracé de boîte est une étape, comme un rectangle.

### Jeu de caractères de chaque style (ce que la police doit avoir)

- Single : `─ │ ┌ ┐ └ ┘ ├ ┤ ┬ ┴ ┼`. Double : `═ ║ ╔ ╗ ╚ ╝ ╠ ╣ ╦ ╩ ╬`.
  Heavy : `━ ┃ ┏ ┓ ┗ ┛ ┣ ┫ ┳ ┻ ╋`. Rounded : le jeu Single plus `╭ ╮ ╯ ╰`. ASCII : `- | +`.
- Les mélanges (`╒`, `┝`…) ne sont pas exigés : utilisés si la police les a, sinon la règle de repli.

### Épaisseur

- Un nombre `thickness` de 1 à 20, commun aux trois formes, dans `Session` (comme les pointes) ; un
  réglage, pas une étape d'annulation. Un tracé en cours le prend au relâchement, comme l'aperçu.
- Épaisseur `t` comptée comme une pointe carrée de taille `t` : sur le côté long de la case `t`
  cases, sur l'autre la même distance à l'écran (`corrected_extent`). Cela donne `tc` colonnes et
  `tr` lignes.
- **Rectangle** : les cases à moins de `tc` colonnes d'un bord gauche ou droit, ou de `tr` lignes
  d'un bord haut ou bas, du rectangle tiré. Plus épais que la moitié : plein.
- **Ellipse** : les cases de l'ellipse pleine tirée moins celles de l'ellipse pleine intérieure,
  réduite de `tc` colonnes de chaque côté et de `tr` lignes en haut et en bas. Intérieur vide ou
  dégénéré : pleine.
- **Ligne** : la pointe ronde de taille `t` (`footprint`, `TipShape::Round`) posée sur chaque case de
  `line_cells`, comme un trait de crayon.
- « Filled » avec une épaisseur : plein, l'épaisseur ne change rien.
- Épaisseur 1 : exactement les cases d'aujourd'hui (aucun test existant ne change).

### Texte

Clés et anglais dans `asciitect_text`, au bon domaine (`keys/tools.rs`) ; aucun tiret long ; noms
accesskit pour le menu, chaque style, le bouton d'épaisseur et son compteur. L'info-bulle des boutons
à variantes nomme toutes les autres variantes, quel que soit leur nombre.

## Hors du lot

- Ligne de boîte, outil Boîte à part (décision 1) ; épaisseur des boîtes (décision 2).
- Styles en tirets (`┄ ┆`) ; affichage « glyphe absent » (pointillés, décidé le 2026-10-22, à son lot).
- Raccord avec d'autres calques que celui où l'on dessine.
- Épaisseur pour Fill, Texte ou la gomme (la gomme a déjà sa pointe).

## Vérification sans moi

- Cœur (`asciitect_core`, tests d'abord) : bras d'une boîte (coins, bords, une ligne, une colonne,
  une case) ; deux boîtes qui se touchent (`├ ┤ ┬ ┴`), qui se croisent (`┼`), tableau 3×3 fait de
  rectangles ; mélange qui existe (`╪`) et repli (épais sur double, police sans mélanges) ; Rounded
  (coins en arcs, jonctions simples) ; ASCII (`+` au croisement, `+` d'un plus écrasé par Unicode) ;
  lettre écrasée ; aperçu identique au relâchement ; symétrie (bras reflétés) ; masques ; Filled ;
  pas carré ; une étape d'annulation ; style grisé pour une police sans un caractère, liste des
  absents juste ; repli du style en force quand la police change. Épaisseur : rectangle, ellipse et
  ligne pour 1, 2, 3 et 20, cellules 8×8 et 8×16 ; épaisseur 1 identique à aujourd'hui ; trop
  épais = plein ; symétrie.
- Polices fournies : pour chacune des dix, les styles offerts (sept : tous ; quatre du PC : Single,
  Double, ASCII).
- UI (kittest) : clic sur Rectangle choisi ouvre le menu, choix d'un style, Échap, clic dehors ;
  touche de la boîte ; style grisé et son info-bulle ; bouton montré selon la variante ; groupe Brush
  qui suit l'outil (pointe, épaisseur, grisé pour la boîte), `[` `]` et molette ; rien ne bouge
  (`steady.rs`) ; menu entier dans la fenêtre à 880x560 ; info-bulle des variantes de Select et de
  Rectangle.
- Préférences : épaisseur et dernier style relus au lancement ; valeur hors bornes ramenée.
- Banc Edge : une boîte tirée sur une autre donne la jonction attendue (cases lues par le banc).
- `verify.ps1` : PASS, taille du wasm et marge notées dans l'État.

### Représentation

- Dans `Session`, à côté de `select_shape` : la variante du bouton Rectangle (rectangle ordinaire ou
  boîte), le style de boîte, l'épaisseur. Trois réglages retenus dans les préférences, aucun dans le
  fichier (le format 6 ne change pas).
- Deux actions seulement : `Rect` (`U`, rectangle ordinaire) et la boîte (`K`, dernier style). Les
  styles sont des lignes du menu, pas des actions.
- `corrected_extent` (`brush_tip.rs`) et `turned_arms` (`turn.rs`) passent en `pub(crate)` pour être
  partagés.

## Laissé au constructeur

Les noms des types et des fonctions (`RectShape`, `BoxStyle`…), la touche libre exacte de la boîte,
l'icône d'épaisseur (dans le style de `icons.rs`), le dessin du petit cadre de chaque ligne du menu
(trois cases sur deux suffisent), le texte exact des info-bulles, l'endroit du code des raccords (un
module du cœur à côté de `turn.rs`, qui partage sa table des bras).

## Décisions prises seul (à revoir si besoin)

- Choix du style dans le menu des variantes, pas dans la ligne des réglages : aucune place prise,
  rien ne bouge ; annulable en ajoutant un groupe à la ligne.
- Le nouveau style l'emporte au croisement sans caractère mixte ; « Filled » remplit l'intérieur
  avec le glyphe courant ; `- | +` ne se raccordent qu'entre eux.
- Épaisseur comptée comme la pointe carrée (même allure à l'écran dans les deux sens).
