# R4 : timeline complète (proposition)

État : **validé par Mickaël le 2026-10-28** (trois questions à choix, A1 chaque fois : opacité par
pixels, trois lots, préréglages de courbes). Il a choisi R4 avant R3c à R3e (A1) et demandé une
proposition plutôt que des questions. Le reste est le choix de Claude, à réviser au besoin
(section 10).

## 1. Pourquoi

Le modèle actuel est celui d'Aseprite : chaque calque a un dessin complet dans chaque image.
Décision de Mickaël du 2026-10-22 (feuille de route, « Images clés : modèle complet ») : un calque
porte des **blocs de dessin qui s'étirent dans le temps**, et ses réglages s'animent par **images
clés avec courbes**. Le dessin image par image reste possible : un bloc d'une image.

R4 est le socle de R5 (effets), R6 (shaders), R7 (générateurs) et R8 (exports) : tous lisent ce
modèle. Le faire d'abord évite de les reprendre.

## 2. Buts, non-buts, anti-buts

**Buts**
- Un dessin posé une fois tient sur 40 images sans être recopié 40 fois ; le retoucher le change
  partout où il apparaît.
- Faire glisser, grossir, tourner ou s'effacer un calque entre deux images clés, sans redessiner.
- Ranger les calques en groupes qui se déplacent et s'effacent ensemble.
- Les fichiers des formats 1 à 4 s'ouvrent à l'identique ; un dessin qui n'utilise rien de neuf
  s'enregistre octet pour octet comme avant.

**Non-buts (ce lot)**
- Animer autre chose que les calques et les groupes : effets et shaders arrivent avec R5 et R6,
  sur le même moteur d'images clés.
- Éditeur de courbes libre (voir 5.3).
- Déplacement plus fin que la case.

**Anti-buts** (échec même si ça marche)
- Perdre la sensation « Aseprite du texte » : dessiner image par image doit rester aussi direct
  qu'aujourd'hui, sans passer par un panneau de propriétés.
- Un glyphe flou, coupé ou entre deux cases : la grille reste la loi, la police reste la matière.
- La moindre perte en ouvrant un ancien fichier.
- Une timeline qui rame à 1 000 images × 10 calques (objectif déjà tenu, spec du 2026-10-17, §12).

## 3. Ce qui se voit

### 3.1 Blocs

- Dans la grille de la timeline, un bloc est une **barre** qui couvre ses images ; une case vide
  est une image sans dessin pour ce calque (aujourd'hui, un dessin vide existe quand même).
- Tirer le **bord droit ou gauche** d'un bloc l'allonge ou le raccourcit ; tirer son milieu le
  déplace ; Alt + tirer le duplique. Un bloc ne chevauche jamais un autre bloc du même calque :
  il s'arrête contre lui.
- Clic droit sur un bloc : « Split here » (couper à l'image courante, deux blocs indépendants),
  « Make unique » (la portion sous l'image courante devient un bloc à elle), « Delete block ».
- Dessiner sur une image vide crée un bloc d'une image (comme aujourd'hui, rien à apprendre).
- « Insert frame » et « Duplicate frame » gardent leur sens : dupliquer crée un nouveau bloc
  indépendant (copie), « Extend » (nouveau, raccourci à proposer au plan) allonge le bloc courant
  d'une image.
- Fonction « Merge identical frames » dans le menu d'un calque : les images consécutives
  identiques deviennent un seul bloc. Jamais faite d'office (voir 6).

### 3.2 Images clés

- Chaque calque a un petit triangle qui déplie ses **pistes** : Position, Scale, Rotation,
  Anchor, Opacity. Une image clé est un losange dans la colonne de son image.
- Un panneau « Layer » (dans la colonne de droite, comme les autres panneaux) montre les valeurs
  à l'image courante. Chaque propriété a un bouton losange : allumé, la propriété est animée.
- Propriété **non animée** : changer la valeur la change pour toute la durée.
  Propriété **animée** : changer la valeur crée ou modifie l'image clé de l'image courante
  (comportement d'After Effects).
- Sur le dessin, l'outil **Move layer** (variante de Move, mécanisme de R3b) fait glisser le
  calque à la souris ; avec Maj, tourne ; avec Ctrl, change l'échelle. Il écrit dans les mêmes
  propriétés.
- Clic droit sur un losange : courbe (voir 5.3), « Delete key », « Copy / Paste key ».
  Les losanges se tirent d'une image à l'autre.

### 3.3 Opacité et groupes

- Opacité de 0 à 100 par calque et par groupe, animable. Rendu : voir 5.4.
- Un **groupe** est une ligne de la colonne des calques avec un triangle ; il contient des
  calques, s'ouvre et se ferme, a œil, verrou, solo, opacité et transformation, qui s'appliquent
  à tout son contenu. On glisse un calque dedans ou dehors.

## 4. Modèle

### 4.1 Document

- `Layer` gagne : un identifiant stable (`LayerId`), `opacity` (piste), `transform` (pistes),
  et un parent optionnel (groupe). Un groupe est un `Layer` de type groupe, sans blocs.
- Les dessins ne sont plus dans `cels[frame * layers + layer]` mais dans une liste de **blocs**
  par calque : `Block { start, len, grid }`, triés, sans chevauchement. `Document::cel(layer,
  frame)` reste et rend le dessin du bloc qui couvre l'image, ou rien.
- Les images (`Frame { duration_ms }`) restent la base du temps : une image clé est attachée à un
  index d'image, et déplacer, insérer ou supprimer une image décale blocs et images clés, comme les
  étiquettes aujourd'hui.
- Budget de cases : il compte les **dessins stockés** (somme des blocs), plus les images × calques.
  Un bloc de 40 images coûte un dessin : la limite de 50 M (20 M en ligne) recule d'autant.

### 4.2 Pistes et évaluation

- `Track<T> { keys: Vec<Key<T>> }`, `Key { frame, value, ease }`. Une piste sans clé vaut sa
  valeur constante. Avant la première clé et après la dernière, la valeur reste tenue.
- `Document::evaluate(frame) -> Composition` calcule, pour une image, chaque calque visible avec
  sa transformation et son opacité finales (groupes compris : ils se composent). Tout le rendu
  passe par là : écran, pelure d'oignon, vignettes, PNG, GIF, texte, CLI, version web. C'est le
  point que R5 à R8 lisent ; aucun d'eux ne relit les pistes à sa façon.
- Ce module ignore egui et le disque : il se teste seul, au niveau de `asciitect_core`.

### 4.3 Transformations en cases

- Position en **cases entières** (arrondi au plus proche). Échelle et rotation libres, mais le
  résultat est rééchantillonné **case par case** : pour chaque case du résultat, on cherche la
  case source par la transformation inverse (au plus proche) et on la recopie entière (glyphe,
  couleur, fond). Aucun glyphe n'est déformé.
- Le calcul se fait dans l'espace des pixels de la case (largeur et hauteur réelles, pas natif ou
  carré, lot 7a) : une rotation de 90° d'un dessin en 8×16 garde ses proportions.
- Le **glyphe suit le quart de tour le plus proche** par la table de `turn.rs` (`─` devient `│` à
  90°) ; entre deux, il garde l'orientation du quart le plus proche.
- Ancre : un point en cases, par défaut le centre du dessin.

### 4.4 Peindre sur un calque transformé

L'outil travaille dans le dessin source par la transformation inverse : un clic sur une case à
l'écran touche la case source qui s'y affiche. Avec une échelle 2, une case source couvre 2×2 cases
à l'écran ; on voit donc où l'on peint. Le remplissage, la baguette, la pipette et la sélection
lisent le dessin source du bloc courant.

### 4.5 Historique

Nouvelles opérations, chacune avec son inverse et sa zone à redessiner, comme les autres :
blocs (créer, supprimer, déplacer, redimensionner, couper), clés (poser, modifier, supprimer,
déplacer, courbe), propriétés constantes, groupes (créer, dissoudre, ranger un calque). Un geste
reste une seule étape d'annulation. `Spot` gagne « clé de telle piste » pour que l'annulation
ramène là où l'on était.

## 5. Règles de rendu

### 5.1 Ordre

De haut en bas, comme aujourd'hui (`stack`), sur la composition évaluée. Un groupe se compose comme
une pile à l'intérieur, puis comme un seul calque à l'extérieur.

### 5.2 GIF exact et pelure d'oignon

Le GIF rend chaque image par `evaluate` ; la fusion des images consécutives identiques (déjà là)
reste. La pelure d'oignon montre les images voisines évaluées.

### 5.3 Courbes

Préréglages seulement dans ce lot : Linear, Ease in, Ease out, Ease in-out, Hold (marche). Écrits
en interne comme des courbes de Bézier cubiques (comme CSS), pour qu'un éditeur libre puisse venir
plus tard sans changer le format. **Décidé par Mickaël** (2026-10-28, A1).

### 5.4 Opacité

**Décidé par Mickaël** (2026-10-28, A1) : **par pixels**. Les deux lectures pesées :
- **Par pixels** (retenu) : chaque calque est rendu en pixels puis fondu sur ceux du dessous. Un glyphe à 50 %
  laisse voir le glyphe d'en dessous, mélangés dans la même case. Vrai fondu, joli dans un GIF.
  Les couleurs créées par le mélange ne sont pas dans la palette (l'aperçu du GIF les réduit,
  décision du 2026-10-22). L'export texte suit la règle d'aujourd'hui (le glyphe du haut gagne).
- **Par cases** (écarté) : les couleurs se mélangent, mais la case garde un seul glyphe, celui du haut tant
  que l'opacité est d'au moins 50 %, celui du dessous en dessous. Reste « une case, un glyphe »,
  mais un fondu saute d'un glyphe à l'autre à mi-chemin.

## 6. Fichier : format 5

- Écrit **seulement** si le dessin utilise du neuf : un bloc de plus d'une image, une image vide
  dans un calque, une piste animée ou une valeur non neutre, un groupe. Sinon, format le plus bas
  qui suffit, octet pour octet comme aujourd'hui (règle des formats 2 à 4).
- Ajouts dans le texte : par calque, son identifiant, son parent et ses pistes (une ligne par clé :
  `key <propriété> <image> <valeur> <courbe>`) ; les dessins s'écrivent par bloc
  (`block <calque> <début> <longueur>` puis ses lignes) au lieu de `cel L F`.
- Lecture des formats 1 à 4 : chaque `cel` devient un bloc d'une image ; aucune fusion d'office
  (le fichier doit se réécrire à l'identique tant qu'on n'a rien changé).
- La copie de secours (bureau et navigateur) et le CLI passent par le même lecteur et le même
  écrivain : rien à faire à part, mais testé.

## 7. Découpage en trois lots

Chacun cadré si besoin, test d'abord, `verify.ps1` PASS, fusionné dans `main`, traduit en anglais
et en français dans le même lot. **Décidé par Mickaël** (2026-10-28, A1).

| Lot | Contenu | Effort |
|---|---|---|
| **R4a** | Modèle des blocs, `evaluate` (sans pistes), format 5 pour les blocs, lecture 1 à 4, timeline : barres, étirer, déplacer, couper, unique, fusion des identiques ; budget recompté. | L |
| **R4b** | Pistes et images clés : position, échelle, rotation, ancre ; courbes ; panneau Layer ; outil Move layer ; peindre sur un calque transformé. | L |
| **R4c** | Opacité (règle de 5.4) et groupes ; solo et verrou des groupes. | M |

Ordre : R4a d'abord (tout le reste s'appuie sur les blocs), R4b, puis R4c. R5 (effets) suit et
réutilise les pistes de R4b.

## 8. Vérification sans intervention

- `asciitect_core` : tests d'`evaluate` (blocs, valeurs tenues avant et après les clés, chaque
  courbe à 0, ½ et 1, rotation de 90° avec la table de `turn.rs`, échelle 2 au plus proche,
  groupes imbriqués), tests d'aller-retour de chaque nouvelle opération par son inverse.
- `asciitect_io` : chaque fichier des formats 1 à 4 se relit et se réécrit octet pour octet ; un
  format 5 fait l'aller-retour ; le format reste le plus bas possible (même série de tests que
  pour 2 à 4) ; budget au chargement ; fuzz étendu au format 5.
- Fichiers de référence (`tests/golden/`) : un GIF de référence avec bloc étiré, clé de position et
  rotation, comparé octet pour octet.
- Interface : `tests/ui/animation.rs` pour étirer, déplacer, couper ; `steady.rs` pour « rien ne
  bouge » quand on déplie les pistes ou survole un bloc ; banc de 1 000 images × 10 calques.
- Version web : le banc Edge ouvre un format 5 et l'exporte comme `asciitect-cli`.

## 9. Laissé au plan

Raccourcis exacts, icônes, emplacement fin du panneau Layer, structures internes des pistes,
découpage en tâches de chaque lot.

## 10. Choix de Claude, à réviser au besoin

| Choix | Raison | Comment l'annuler |
|---|---|---|
| Position en cases entières, échelle et rotation rééchantillonnées case par case | la grille reste la loi, aucun glyphe déformé | autoriser le demi-pixel dans `evaluate` (format inchangé) |
| Glyphe tourné au quart le plus proche (`turn.rs`) | `─` devient `│` à 90°, comme pour une sélection | garder le glyphe droit à tout angle |
| Peindre sur un calque transformé par la transformation inverse | on voit où l'on peint, rien à basculer | montrer le bloc non transformé pendant l'édition |
| Propriété animée : changer la valeur pose une clé (After Effects) | geste connu, pas de mode « enregistrement » | un bouton d'enregistrement explicite |
| Pas de fusion d'office des images identiques à l'ouverture | un ancien fichier se réécrit à l'identique | fusion à l'ouverture, avec une question |
| Groupes imbriqués permis | même calcul récursif, pas plus cher | limiter à un niveau |
