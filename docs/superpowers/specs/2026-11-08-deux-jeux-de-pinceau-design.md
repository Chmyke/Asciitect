# Deux jeux de pinceau, un par bouton de souris

Spec du 2026-11-08. Décisions de Mickaël du même jour (questions à choix sur planche), notées
au chantier 13 de `CLAUDE.md`. Ce qui est marqué **(mon choix)** n'a pas été demandé : à relire.

## 1. Intention

Comme dans Aseprite, chaque bouton de souris porte son propre pinceau. Aseprite donne une
couleur au clic gauche et une au clic droit (deux carrés superposés, X les échange), et tout
outil de dessin peint avec la couleur du bouton pressé. Chez nous une case a trois canaux, donc
chaque bouton porte un **jeu** complet : glyphe, couleur du glyphe, fond.

Objectifs :
- dessiner au clic gauche avec un jeu et au clic droit avec un autre, sans changer d'outil ;
- remplir le jeu droit aussi vite que le gauche (palette, planche des glyphes, pipette) ;
- garder l'outil du clic droit du lot 7a, mais en option.

Hors du lot : un jeu par outil, plus de deux jeux, un menu sur le canevas au clic droit.

À éviter : qu'un dessin change d'allure selon le jeu droit sans qu'on le voie ; qu'un ancien
habitué perde son « clic droit = gomme » sans équivalent.

## 2. Décisions de Mickaël

1. **Un jeu par bouton.** Deux blocs côte à côte dans la colonne des couleurs, chacun avec une
   petite souris dont le bouton concerné est allumé (bleu pour gauche, ambre pour droit), sa
   case de glyphe et ses deux carrés de couleur. Un bouton ⇄ entre les deux. Jeu droit de
   départ : case vide, fond transparent (planche du 2026-11-08).
2. **L'outil du clic droit reste, mais vaut « même outil » par défaut.** Le clic droit dessine
   alors avec l'outil courant et le jeu droit. Un clic droit sur un bouton d'outil y pose la
   pastille D (comme aujourd'hui) ; un second clic droit sur le même bouton l'enlève et rend
   « même outil ». Un outil choisi pour le clic droit peint avec le jeu droit.
3. **Clic droit sur la palette, la planche des glyphes, ou avec la pipette : remplit le jeu
   droit.** Aujourd'hui le clic droit sur la palette règle le fond : ce sens disparaît.

## 3. Comportement

### 3.1 Les deux jeux

- Un jeu = `Brush` actuel (glyphe optionnel, couleur du glyphe, fond optionnel) **plus ses
  propres couleurs libres** (`free_fg`, `free_bg`, couleurs choisies au sélecteur qui
  n'entrent dans la palette qu'à l'usage). Chaque jeu suit les règles actuelles : couleurs
  retirées de la palette oubliées, glyphe absent de la nouvelle police invalidé, etc.
- Jeu droit de départ et après « reset » du jeu droit : pas de glyphe, fond transparent, couleur
  du glyphe blanche (même règle que le reset actuel). Peint avec les masques, ce jeu vide la
  case comme la gomme, sauf masque « couleur seule » où il recolore en blanc **(constat, pas un
  choix)**.
- Les deux jeux vivent dans la session, comme le pinceau aujourd'hui : pas dans le fichier, pas
  dans les préférences. Format de fichier inchangé.

### 3.2 Sur le canevas

| Clic | Outil utilisé | Jeu utilisé |
|---|---|---|
| Gauche | outil courant | gauche |
| Droit, outil du clic droit = « même outil » | outil courant | droit |
| Droit, outil du clic droit = un outil précis (pastille D) | cet outil | droit |

- Tous les outils qui écrivent avec le pinceau (Crayon, Ligne, Rectangle, Ellipse, Remplissage,
  Dégradé si il lit le pinceau) prennent le jeu du bouton pressé, symétrie comprise (glyphe
  tourné calculé sur ce jeu). La gomme ignore les jeux.
- **Pipette** : clic gauche remplit le jeu gauche, clic droit le jeu droit (comme Aseprite).
- En « même outil », si l'outil courant ne peut pas servir au clic droit (Sélection, Texte,
  Référence, Déplacer le calque), le clic droit ne fait rien sur le canevas **(mon choix)**, comme
  aujourd'hui pour ces outils. Les règles actuelles restent : clic droit ignoré pendant un
  collage flottant, pas de geste à deux boutons.
- Ce qui n'est pas un geste de souris (texte tapé, grandes lettres, remplir ou effacer une
  sélection au clavier, conversion d'image) utilise le jeu gauche **(mon choix)**.
- Aperçu au survol (contour de pointe, aperçu de forme) : il montre le jeu du bouton du geste en
  cours ; sans geste, le jeu gauche **(mon choix)**.
- Rappels de la barre (`bars.rs`, ex. « remplir partout » actif sur l'outil du clic droit) et
  outil dont la pointe ou l'épaisseur s'affiche (`tip_tool`, `shape_tool`) : « même outil » se
  résout en l'outil courant.

### 3.3 Le bloc du pinceau (colonne des couleurs)

- Deux blocs côte à côte, **gauche à gauche**, d'après la planche : souris, case de glyphe (≈ 48
  points au lieu de 64, proportions réelles de la case gardées), deux carrés superposés dessous.
  La colonne fait 144 points (8 × 18) : les deux blocs et ⇄ doivent y tenir sans élargir la
  colonne. Les boutons « pas de fond » et « reset » restent présents pour chaque jeu ; leur place
  exacte est laissée au constructeur, dans la colonne, sans rien couper.
- **Forme de chaque jeu, piste A1 (décision de Mickaël, 2026-11-08, sur planche)** : la case de
  glyphe et le carré avant ne font plus qu'un. Chaque jeu est une icône à deux carrés superposés
  à la Photoshop : le carré avant montre le glyphe dans sa couleur sur son fond, aux proportions
  réelles de la case (12 × 24 reste 12 × 24, carrée seulement en « Square cells », comme
  `colors::brush_cell` depuis `432d5fd`), et règle la couleur du glyphe ; le carré arrière règle
  le fond. Clic sur un carré : il devient actif. Clic sur le carré avant déjà actif, ou
  double-clic : fenêtre des glyphes. Échange et remise à zéro aux coins de l'icône. Écartés : case
  et pastilles nommées (A2), une ligne à deux puits (A3), badges sur la case (A4), case coupée en
  deux zones (A5). Planche : `docs/maquettes/bloc-pinceau/planche.png`.
- **Carré actif** : un seul à la fois parmi les quatre (jeu × glyphe/fond), cerclé comme
  aujourd'hui (bleu pour le jeu gauche, ambre pour le jeu droit). Cliquer un carré le rend actif.
  Le sélecteur de couleur (roue, hex) et la lecture des couleurs sous le bloc suivent le jeu du
  carré actif **(mon choix)**.
- **Palette** : clic gauche met la couleur dans le carré « même canal que l'actif » du jeu gauche,
  clic droit dans celui du jeu droit (si le fond est actif, le clic droit règle le fond droit).
  Le double-clic édite la couleur, inchangé. Les repères sur les blocs de palette (contour de la
  couleur du glyphe et du fond) montrent le jeu du carré actif **(mon choix)**.
- **Planche des glyphes et fenêtre des glyphes** : clic gauche met le glyphe dans le jeu gauche,
  clic droit dans le jeu droit ; « No glyph » de même. La sélection affichée sur la planche
  suit le jeu gauche, avec un second repère ambre pour le glyphe droit **(mon choix)**. Cliquer
  l'une ou l'autre case de glyphe du bloc ouvre la fenêtre des glyphes.
- Accessibilité (noms accesskit) et info-bulles : chaque élément dit à quel bouton il appartient.
  Tous les textes passent par des clés `asciitect_text`, en anglais et en français, sans tiret
  long.

### 3.4 Outil du clic droit

- Le type devient « même outil » ou un outil précis (par ex. une énumération à deux cas).
- Pastille D : en « même outil », aucune pastille **(mon choix : rien ne marque « même outil »,
  c'est l'état normal ; l'info-bulle des boutons d'outil dit « clic droit : donner cet outil au
  clic droit »)**. Clic droit sur le bouton qui porte la pastille : retour à « même outil ».
- Préférences : « même outil » s'écrit `same`, valeur par défaut. Ancien `eraser` : voir 3.5.

### 3.5 Échanges, jeu actif et éditeur de glyphe

Décisions de Mickaël du 2026-11-08, après relecture de la spec (questions à choix, A1 partout) :

- **X échange les deux jeux** (comme Aseprite et le bouton ⇄). L'action garde sa place dans la
  table des raccourcis, modifiable ; son nom et son info-bulle changent.
- **Un seul bouton « échanger couleur du glyphe et fond »**, qui agit sur le **jeu actif** ;
  il n'a pas de raccourci par défaut (assignable dans les réglages).
- **Jeu actif** : le jeu du dernier carré de couleur ou de la dernière case de glyphe cliqués
  dans le bloc. Il vit dans la session (cœur, testable), plus seulement dans le panneau. Le
  sélecteur de couleur, la lecture des couleurs, les repères de palette et le bouton d'échange
  interne le suivent.
- **L'éditeur de glyphe en direct retouche le glyphe du jeu actif.** Cliquer la case de glyphe
  d'un jeu rend ce jeu actif et ouvre la fenêtre des glyphes pour lui.
- **Un ancien réglage `right-tool eraser` devient `same`** à la lecture des préférences (on ne
  distingue pas le choix du défaut). Les autres outils enregistrés restent. Un `eraser` écrit
  après la mise à jour se distingue par une version de préférences, ou par une nouvelle clé
  (`right-click`) qui remplace `right-tool` : au constructeur de choisir, testé dans les deux
  sens.

## 4. Questions ouvertes

Aucune.

## 5. Vérification sans intervention humaine

Tout rattaché à `verify.ps1` :
- tests du cœur (`asciitect_core`) : chaque outil qui peint, au bouton droit, écrit le jeu droit ;
  pipette gauche et droite ; « même outil » résout l'outil courant ; outils non admis ne font
  rien au clic droit ; échange des jeux ; couleurs libres de chaque jeu ; jeux mis à jour au
  retrait d'une couleur et au changement de police ;
- préférences : lecture de `same`, d'un outil, d'un ancien `eraser` devenu `same`, `eraser` écrit après la mise à jour gardé, écriture ;
- tests d'interface (`tests/ui`) : clic droit sur palette et planche des glyphes remplit le jeu
  droit ; clic droit sur un bouton d'outil pose puis enlève la pastille ; le bloc tient dans la
  colonne à la plus petite fenêtre (aucun texte coupé, anglais et français) ; rien ne bouge au
  survol (`steady.rs`) ;
- textes : clés présentes dans les deux langues, `raw_text.rs`, `check-dashes.ps1`.

## 6. Contraintes

- Une autre session a des changements non commités dans `colors.rs`, `glyphs.rs` et
  `session.rs` : coder seulement après leur commit, sur une branche à part.
- Version web : même application, rien de propre à prévoir sauf vérifier que le menu contextuel
  du navigateur reste bloqué sur la colonne des couleurs et la planche des glyphes.
- Journal des versions : une entrée (fonction visible), en anglais et en français.

## 7. Laissé au constructeur

Découpage du code (une structure « jeu » avec ses couleurs libres est attendue plutôt que des
champs doublés), place exacte des boutons « pas de fond » et « reset », taille exacte des cases
tant que tout tient sans coupure.
