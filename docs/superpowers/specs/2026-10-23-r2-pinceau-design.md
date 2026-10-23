# R2 : taille et forme du pinceau

Date : 2026-10-23. Feuille de route : `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`
(lot R2). Source : point 4 de `research_notes/Audit concurrentiel éditeurs ASCII/ascii_motion.md`.
Maquette : `docs/maquettes/r2/maquette-r2.png` (page `index.html` à côté), montrée à Mickaël,
sans objection.

## Intention

Aujourd'hui le crayon et la gomme touchent une case par point (`session.rs`, `stroke_brush`,
`stroke_erase`). Tout éditeur d'image a un pinceau réglable ; Aseprite et Ascii-Motion l'ont, on
nous le reprocherait. Le lot donne au crayon et à la gomme une taille et une forme, chacun les
siennes, visibles au survol, sans rien casser de ce qui compose déjà avec eux : masques,
symétrie, clic droit, annulation d'un trait en une fois.

## Décisions de Mickaël (2026-10-23, questions à choix)

1. **Forme vue à l'écran** : le rond et le carré sont corrigés selon le pas du dessin (natif ou
   carré, `CellGeometry`) pour paraître ronds et carrés. En cases carrées, rien à corriger.
2. **Crayon et gomme seulement.** L'épaisseur des lignes, rectangles et ellipses n'est pas dans
   ce lot (à proposer avec R3).
3. **Retenus dans les préférences**, chaque outil les siens, comme l'outil du clic droit
   aujourd'hui. Rien dans le fichier du dessin.

## Ce qui se voit

- **Bouton du pinceau** en tête de la ligne des réglages au-dessus du dessin (`tool_options.rs`),
  avant « Writes » : il montre l'icône de la forme et la taille (« ● 7 »), sa largeur ne change
  pas de 1 à 20. Un clic ouvre un petit menu : les quatre formes (Round, Square, Horizontal
  line, Vertical line) et `[-] N [+]`. La molette sur le bouton change la taille sans l'ouvrir.
  Décision de Mickaël (2026-10-23, deux questions à choix, A1 chaque fois), qui remplace la
  maquette : quatre interrupteurs puis `[-] N [+]` faisaient passer la ligne de 2 à 3 rangées à
  880x560 (dessin de 97 à 55 pt), et un groupe compact (bouton de forme puis `[-] N [+]`,
  79 pt) n'y tenait toujours pas (11 pt de trop).
- Toujours présent ; grisé (avec infobulle) quand ni le bouton gauche ni le bouton droit n'a le
  crayon ou la gomme. Règle « rien ne bouge » : choisir un outil, survoler, griser ne déplacent
  rien (`steady.rs`).
- **Quels réglages le groupe montre** : ceux de l'outil du bouton gauche s'il est crayon ou
  gomme ; sinon ceux de l'outil du bouton droit s'il l'est ; sinon ceux du crayon, grisés.
  Les touches `[` (plus petit) et `]` (plus grand) agissent sur ces mêmes réglages.
- `-` et `+` se comportent comme la barre de taille du canevas de R1 : grisés à 1 et à 20 avec
  infobulle, appui maintenu qui répète (400 ms, puis 10 par seconde), nombre tapé puis Entrée,
  Échap rend l'ancienne valeur, nombre hors bornes ramené dans 1 à 20.
- **Au survol** du dessin, l'empreinte entière (et ses copies de symétrie) se voit avant le clic,
  pour le crayon et la gomme, comme la case unique aujourd'hui (`hover_copies`,
  `canvas_overlay.rs`, `gesture`).
- `[` et `]` entrent dans la table des raccourcis (`shortcuts.rs`, `Action`), donc dans F1 et sa
  recherche, et sont modifiables comme les autres.
- Textes : clés `asciitect_text`, table anglaise (comme R0 et R1) ; jamais de tiret long.

## Règles

**Taille.** Entier de 1 à 20, défaut 1 ; forme par défaut : rond. Taille 1 = une case, quelle
que soit la forme.

**Empreinte** (fonction pure du cœur, testée sans interface) : `(forme, taille, géométrie de
case) -> ensemble de décalages (dx, dy)` autour de la case visée.

- La taille N est le **plus grand nombre de cases que l'empreinte traverse**, en largeur ou en
  hauteur.
- **Trait horizontal** : N cases sur la ligne. **Trait vertical** : N cases sur la colonne. Pas
  de correction (un trait se compte en cases).
- **Carré** : un rectangle de cases dont les côtés en pixels sont le plus proches possible
  d'égaux. Sur l'axe où les cases sont les plus petites en pixels, N cases ; sur l'autre,
  `max(1, arrondi(N × petit côté / grand côté))`. Exemple 8x16, N = 7 : 7 colonnes, 4 lignes.
  Cases carrées : N × N.
- **Rond** : l'ellipse inscrite dans ce même rectangle, mesurée en pixels ; une case en fait
  partie si au moins la moitié de sa surface est dedans. L'empreinte est symétrique gauche-droite
  et haut-bas, jamais vide, et contient toujours la case visée.
- Taille paire : la case en plus va à droite et en bas de la case visée (convention fixe,
  testée).
- La géométrie est celle du pas montré (`editor.shown_shape()`, donc natif ou carré). Changer de
  police ou de pas change l'empreinte suivante, jamais un trait déjà fait.

**Trait.** L'empreinte est posée sur chaque case du chemin déjà calculé entre deux points du
glissement (`line_cells`), puis passe par le chemin actuel : symétrie (`stroke_writes`, avant
`mirror.copies`), masques (`painted`, `erased`), règle des glyphes reflétés. Pas de case en
double dans une même opération (voir les précisions plus bas). Un trait entier reste **une seule étape d'annulation**, quelle que
soit la taille (attention au point relevé : `one_step` ferme et rouvre le groupe d'un trait si
une autre édition survient au milieu ; le comportement actuel ne doit pas empirer).

**Bords.** Les cases de l'empreinte hors du canevas sont ignorées ; un trait qui déborde écrit
ce qui est dedans.

**Gomme.** Ses propres forme et taille. Elle efface ce que les masques permettent, comme
aujourd'hui ; avec « Color » seul, même refus et même message qu'aujourd'hui, quelle que soit
la taille.

**Clic droit.** L'outil du clic droit (gomme par défaut) peint avec les réglages de cet outil :
crayon à droite = réglages du crayon, gomme à droite = réglages de la gomme.

**Symétrie.** L'empreinte entière est reflétée. La règle de partage des cases communes entre
copies (`mirrored_writes`, clé sur le point d'appui et `Drag.owned`) reste celle d'aujourd'hui ;
une empreinte large près d'un axe la sollicite beaucoup : à tester explicitement.

**Préférences.** Deux lignes dans le fichier de préférences existant (`preferences.rs`), une par
outil, forme et taille. Une valeur absente ou illisible donne le défaut sans erreur ; un ancien
fichier s'ouvre sans perte. Bureau et version web (même code de préférences).

## Hors du lot (non-objectifs)

Épaisseur des lignes, rectangles et ellipses ; aérographe, pression, formes de pinceau
personnalisées ; taille pour le remplissage, la pipette ou la sélection ; quoi que ce soit dans
le format de fichier. Pas de nouvelle dépendance.

## Anti-objectifs

- Une empreinte qui « sautille » au survol ou un aperçu qui ne correspond pas aux cases écrites.
- Un rond qui ne paraît pas rond sur une police 8x16.
- Un trait de taille 20 qui demande plusieurs Ctrl+Z, ou qui ralentit visiblement le dessin
  (20 × 20 cases par point de glissement, en symétrie quadruple : à mesurer).
- Un bouton qui bouge quand on change d'outil.

## Vérification sans moi

- Cœur : tests de l'empreinte (chaque forme, tailles 1, 2, 7, 20, en 8x16, 16x8 et carré ;
  symétries de l'ensemble ; case visée incluse ; bornes), du trait (une étape d'annulation,
  chaque case une fois, bords, masques, gomme « Color » seul), de la symétrie avec une empreinte
  à cheval sur l'axe, du clic droit avec chacun des deux outils.
- Préférences : écriture, relecture, valeurs illisibles, ancien fichier.
- Interface (kittest) : le groupe, les quatre formes, `-` `+` (bornes, répétition, saisie),
  `[` `]`, le choix de l'outil dont les réglages sont montrés, l'aperçu au survol égal aux cases
  écrites, `steady.rs`.
- Banc Edge (`packaging/test-web.ps1`) : un trait de taille plus grande que 1 dans la version web ;
  les coordonnées de clic du banc qui visent la ligne des réglages sont à recaler si le nouveau
  groupe les déplace.
- `verify.ps1` : PASS.

## Précisions tranchées par moi (relecture du constructeur, à réviser si besoin)

- **« Une fois par trait »** veut dire : pas de doublon dans une même opération (les empreintes de
  deux points voisins se recouvrent). Un segment suivant du même glissement peut réécrire une
  case, comme aujourd'hui ; pas de nouvel ensemble des cases visitées.
- **Symétrie** : la copie reflétée est le reflet de l'empreinte (la case en plus d'une taille
  paire passe donc à gauche ou en haut dans la copie). Le propriétaire d'une case commune reste
  calculé depuis le point d'appui, comme aujourd'hui ; l'aperçu au survol passe par la même
  fonction que l'écriture.
- **Rond, cas limite** : surface mesurée par 4 × 4 points d'échantillon au centre de sous-cases ;
  la case est gardée si 8 points ou plus sont dans l'ellipse (bornes comprises).
- **`[` et `]`** : liés comme les autres raccourcis de la table ; s'ils ne se tapent qu'avec
  AltGr (AZERTY), le caractère tapé `[` ou `]` est accepté aussi. Une taille changée pendant un
  glissement s'applique au point suivant ; le trait reste une étape d'annulation. Avec le crayon
  à gauche et la gomme à droite, `[` et `]` règlent le crayon ; pour régler la gomme, on la
  choisit.
- **Taille 1** : exactement le chemin d'aujourd'hui (mêmes opérations, même historique).
- **Préférences** : `pencil-brush <forme> <taille>` et `eraser-brush <forme> <taille>`, formes
  `round`, `square`, `horizontal`, `vertical`. Taille hors bornes ramenée dans 1 à 20 ; forme
  inconnue ou ligne illisible : la ligne entière prend le défaut.
- **Vitesse** : l'empreinte est calculée une fois par changement de réglage ou de géométrie, pas
  à chaque point. Seuil : un segment de glissement de taille 20 en symétrie quadruple se calcule
  en moins de 4 ms en build release (test chronométré tolérant, ou mesure notée dans l'État du
  plan si un test serait instable).

## Laissé au constructeur

L'emplacement exact des types du cœur (nouveau `brush_shape.rs` ou dans `session`), le dessin
des quatre icônes (dans `icons.rs`, à la manière des autres), les noms des clés de texte, la
façon de partager le comportement `-` `+` avec la barre de taille de R1 (réutiliser plutôt que
copier).
