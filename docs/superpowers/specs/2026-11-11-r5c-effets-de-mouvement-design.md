# R5c : effets de mouvement (vague, tremblement, dispersion, traînées)

Date : 2026-11-11. Cadre commun : `docs/superpowers/specs/2026-10-30-r5-effets-design.md` (R5,
décisions de Mickaël 1 à 3). Socle : R5b
(`docs/superpowers/specs/2026-10-30-r5b-effets-vivants-design.md`), dont toutes les règles restent
vraies sauf mention contraire ici. Feuille de route :
`docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md` (lot R5, dernier morceau).

## Intention

Faire bouger un dessin **sans le redessiner image par image**. Quatre effets vivants de plus, posés
sur un calque ou un groupe comme ceux de R5b, qui déplacent les cases au lieu de les recolorer :

- **Wave** (vague) : les lignes ou les colonnes glissent en ondulant (un drapeau, de l'eau) ;
- **Jitter** (tremblement) : le dessin vibre au hasard (un choc, un vieux film) ;
- **Scatter** (dispersion) : les cases s'éparpillent, et se regroupent quand on anime le réglage
  vers zéro (un logo qui part en poussière) ;
- **Trails** (traînées) : ce qui bouge laisse un sillage des images précédentes (une comète).

Les cases du dessin ne changent pas ; l'effet se voit partout où le dessin se voit, s'éteint, se
retire, s'anime et se fige (Apply) comme en R5b. Le GIF reste exact et **identique à chaque
export** : aucun hasard qui ne soit pas rejouable, aucune couleur hors palette.

## Décisions de Mickaël

- 2026-10-30 (R5) : les cases déplacées restent dans la grille ; tremblement et dispersion
  déterministes, graine enregistrée ; les traînées lisent les images précédentes.
- 2026-11-11 (questions à choix) : **les quatre effets à égalité, dans un seul lot** ; le reste du
  cadrage est **décidé par Claude et relu par Mickaël** (tout ce qui suit est donc un choix de
  Claude, résumé en fin de document avec la façon de l'annuler).

## Constat (2026-11-11, `main` à `11f8436`)

- Registre : `asciitect_core/src/effects.rs` (`Effect`, `EffectDecl`, `Param` à cinq sortes, `Unit`,
  `REGISTRY`). `EffectContext { palette, font, x, y, frame }` existe, mais `x`, `y` et `frame` ne
  sont lus par personne.
- Pile : `Motion.effects: Vec<LiveEffect>` (`motion.rs`, `effects/live.rs`, `MAX_EFFECTS = 8`), une
  piste par réglage, `settings_at(frame)`.
- Application : `effects/chain.rs` (`Chain::of`, `Chain::apply(cell)`) travaille **sur une case
  seule**, sans position, voisines, grille ni image précédente. La chaîne passe avant la pose
  (`document/compose.rs`, `posed_cell`, `Posing::source_cell`, `Placed.effects`) ; le chemin rapide
  `merge` (`document.rs`) l'applique par indice. Seule la pose (R4) déplace des cases aujourd'hui.
- Toile, vignettes, pelure d'oignon, GIF, PNG et export texte passent tous par ce chemin.
- Format 7 : `asciitect_io/src/effectblock.rs` (`effect <id> on|off`, `param <i> value|key ...`) ;
  un id inconnu ou un format plus récent donnent `FileNeedsNewer`.
- Aucun générateur de hasard dans le cœur (seulement la trame `BAYER` 4x4 de `density.rs`).
- Liste « Add effect » : `asciitect_app/src/effects_panel.rs`, liste plate, sans catégories.
  Filters (R5a) lit le même registre.

## Ce qui se voit

### Liste Add effect

- La liste montre deux groupes, chacun sous un petit titre : les quatre effets de R5b, puis
  **Motion** avec Wave, Jitter, Scatter, Trails. Elle reste une liste qui s'ouvre au même endroit.
- Les effets de mouvement **n'apparaissent pas dans Filters** (R5a) : un filtre s'écrit une fois sur
  une image, un mouvement n'a de sens que dans le temps. Pour l'écrire dans les cases, on le pose
  puis on le fige par Apply.
- Tout le reste de la section Effects (ligne, œil, ranger, retirer, Apply, réglages construits
  depuis la déclaration, losanges, pistes dans la timeline, limite de 8) est celui de R5b, sans
  code par effet.

### Les quatre effets et leurs réglages

Tous les nombres sont animables (courbes), les choix et la graine tiennent en paliers, comme R5b.
Les valeurs par défaut sont choisies pour que l'effet se voie dès qu'on le pose et qu'on lance la
lecture.

**Wave**
| Réglage | Valeurs | Défaut | Sens |
|---|---|---|---|
| Direction | Rows, Columns | Rows | Rows : chaque ligne glisse à gauche ou à droite ; Columns : chaque colonne monte ou descend |
| Amplitude | 0 à 16 cases | 2 | écart le plus grand |
| Wavelength | 2 à 200 cases | 12 | longueur d'une ondulation ; animée par paliers (elle change à chaque clé, sans courbe) |
| Speed | -400 à 400 centièmes de case par image | 50 | avance de l'onde ; 0 la fige, négatif l'inverse |

**Jitter**
| Réglage | Valeurs | Défaut | Sens |
|---|---|---|---|
| Unit | Layer, Rows, Cells | Layer | ce qui tremble d'un bloc : tout le calque, chaque ligne, chaque case |
| Amount | 0 à 8 cases | 1 | écart le plus grand, dans les deux sens |
| Hold | 1 à 20 images | 2 | nombre d'images pendant lesquelles un tirage tient |
| Seed | 0 à 999 | 0 | autre valeur, autre tirage |

**Scatter**
| Réglage | Valeurs | Défaut | Sens |
|---|---|---|---|
| Amount | 0 à 100 % | 50 | 0 : dessin intact ; 100 : chaque case à sa place la plus lointaine |
| Distance | 1 à 64 cases | 12 | éloignement le plus grand à 100 % |
| Direction | All, Up, Down, Left, Right | All | vers où partent les cases |
| Seed | 0 à 999 | 0 | autre valeur, autre tirage |

L'usage type : une clé Amount à 0, une clé à 100 plus loin, et le dessin se défait ; l'inverse le
rassemble. À Amount fixe, rien ne bouge d'une image à l'autre (c'est Jitter qui vibre).

**Trails**
| Réglage | Valeurs | Défaut | Sens |
|---|---|---|---|
| Length | 1 à 8 images | 3 | combien d'images précédentes restent visibles |
| Fade | Solid, Thin out | Thin out | Solid : sillage plein ; Thin out : le sillage se troue de plus en plus en vieillissant |

Le sillage ne s'affiche que là où l'image courante est vide : il ne recouvre jamais le dessin du
moment. Il n'invente ni couleur ni glyphe : une case de sillage est la case d'une image précédente,
telle quelle, ou rien.

## Règles

### Un effet de mouvement transforme la grille d'un calque

- Un effet de R5b transforme **une case** ; un effet de mouvement transforme **la grille du calque à
  une image donnée** en une autre grille de même taille. La pile se lit de haut en bas : chaque
  effet reçoit ce que le précédent a produit. Comme un effet de couleur ne dépend pas de la
  position, le constructeur peut regrouper les effets de couleur en chaînes par case entre deux
  effets de mouvement, tant que le résultat est celui de la lecture de haut en bas.
- Ordre d'ensemble inchangé : effets du calque, puis de son groupe, puis des groupes plus
  extérieurs ; ensuite la pose (R4), puis l'opacité.
- **Sur un groupe**, un effet de mouvement s'applique à chaque calque du groupe, séparément, avec
  les mêmes réglages et la même graine : deux cases superposées de deux calques bougent ensemble.
- **Les cases restent dans la grille** : une case qui sortirait du calque disparaît pour cette
  image (elle n'est pas perdue, le dessin n'est pas touché). Rien ne s'enroule d'un bord à l'autre.
- Une case vide ne se déplace pas et ne cache rien. Une case garde ses trois canaux ensemble
  (glyphe, couleur, fond) : on ne sépare pas un glyphe de son fond.
- **Collision** : quand deux cases arrivent au même endroit (Scatter, Jitter par case), celle qui
  vient de la position d'origine la plus basse puis la plus à droite gagne. La règle est fixe, donc
  rejouable.

### Calcul exact et rejouable

- Tout se calcule **en entiers** : pas de nombre à virgule, pas de fonction mathématique de la
  machine. L'onde de Wave lit une table de sinus entière posée dans le cœur. Le même fichier donne
  les mêmes cases sur Windows, Linux et dans le navigateur, aujourd'hui et dans dix versions.
- Le hasard vient d'une seule fonction du cœur (nouveau module, par exemple
  `asciitect_core::noise`) : un mélange entier de `(graine, x, y, pas)` qui rend un nombre. Pas
  d'état, pas d'horloge. **Sa sortie est gelée par un test à valeurs écrites en dur** : la changer
  casserait les animations déjà enregistrées, donc ce test ne se « met à jour » jamais ; un nouveau
  tirage serait un nouvel effet ou un nouveau réglage.
- **Wave** : le décalage d'une ligne `y` à l'image `f` vaut l'arrondi de
  `Amplitude x sinus((y / Wavelength) + f x Speed)`, en cases entières (en colonnes : `x` à la place
  de `y`). La phase part de zéro à l'image 1.
- **Jitter** : le pas vaut `(f - 1) / Hold` (division entière) ; chaque unité (le calque, la ligne
  `y`, ou la case `x, y`) tire un décalage `(dx, dy)` entre `-Amount` et `+Amount` pour ce pas. En
  Rows, seule la ligne glisse (`dy = 0`).
- **Scatter** : chaque case tire une fois, d'après sa position d'origine et la graine, une
  destination lointaine dans la limite de Distance (dans la direction choisie ; All : toutes) ; sa
  place à l'image `f` est à `Amount %` du chemin, arrondie à la case. Le tirage ne dépend pas de
  l'image : animer Amount fait donc glisser chaque case sur une ligne droite, sans saut.
- **Trails** : à l'image `f`, pour chaque case vide de la grille reçue, on regarde la même case aux
  images `f-1`, `f-2`, jusqu'à `f-Length`, et on prend la première non vide. « La grille à l'image
  `f-k` » est celle que les effets **placés avant Trails dans la pile** produisent à cette image,
  avec leurs réglages de cette image ; les traînées d'une image ne se nourrissent pas des traînées
  de la précédente (pas d'accumulation, donc un coût borné). Avant l'image 1 il n'y a rien : une
  animation en boucle ne reprend pas le sillage de sa dernière image. Thin out : une case d'âge `k`
  ne s'affiche que si la trame `BAYER` de sa position dépasse `k / (Length + 1)` ; la trame est
  celle de `density.rs`, pas une seconde.
- Une traînée placée sur un groupe lit, pour chaque calque, ses propres images précédentes.
- La pose du calque (position, échelle, rotation de R4) passe après : un calque qui se déplace par
  sa pose ne laisse pas de traînée (la traînée voit les cases avant la pose). C'est une limite
  connue, notée dans « Hors de R5c ».

### Ce que R5b disait et qui tient

- Partout pareil : toile, aperçu de la timeline, pelure d'oignon, vignettes, GIF, PNG, export texte,
  version web ; une seule évaluation dans le cœur.
- **Les outils lisent et écrivent les cases du dessin, à leur vraie place**, pas là où l'effet les
  montre. Pendant un geste, la toile montre le calque sans ses effets de mouvement (voir les
  précisions).
- Annulation, duplication, copie de calque, verrouillage, limite de 8 : inchangés.
- **Apply** fige un effet de mouvement comme les autres : il écrit, pour chaque image, la grille
  produite, puis retire l'effet ; mêmes conditions (en tête de pile, allumé, pas de calque
  verrouillé) ; le rendu est le même avant et après, à la case près. Un bloc étiré sur plusieurs
  images est coupé là où le résultat change d'une image à l'autre. Une case sortie de la grille au
  moment d'Apply est perdue pour de bon sur cette image : c'est ce qu'on voyait, et l'annulation la
  rend.
- Changer de police, de palette, de taille de canevas : rien de propre aux effets de mouvement, ils
  ne portent ni couleur ni glyphe. Après un changement de taille, un effet repart des nouvelles
  positions.

### Performances

- La grille d'un calque après ses effets se calcule **une fois par calque et par image**, puis sert
  à toutes les lectures de cette image (toile, export) ; le cache est au choix du constructeur.
  Trails demande au plus `Length` grilles d'images précédentes, qui viennent du même cache.
- Un calque qui porte un effet de mouvement allumé salit toutes ses tuiles à chaque changement
  d'image ou de réglage ; un calque sans effet de mouvement garde le chemin d'aujourd'hui, sans
  coût nouveau (à mesurer : l'export de référence de R5b ne ralentit pas).
- Mesure à tenir : une animation de 200x100 cases sur 100 images, avec deux calques portant chacun
  Wave, Scatter et Trails (Length 8), s'exporte en GIF en temps borné (seuil noté dans l'État) et se
  lit sans saccade à la plus petite fenêtre.

## Précisions (relecture d'un constructeur, 2026-11-11)

Elles l'emportent sur les formules en mots des sections précédentes. Dans les formules, `f` est
l'indice de l'image **à partir de 0** (la première image vaut 0), comme dans le code.

- **Tirage** : la fonction prend `(graine, x, y, pas, canal)` ; le canal sépare les tirages d'une
  même case et deux effets : Jitter tire sur 0 (horizontale) et 1 (verticale), Scatter sur 2
  (horizontale) et 3 (verticale), pour qu'avec la même graine ils ne poussent pas les cases de la
  même façon. Elle rend une fraction en millièmes, de
  -1000 à 1000. Un déplacement vaut toujours `arrondi(fraction x étendue / 1000)`, l'étendue étant
  le réglage du moment (Amount de Jitter, Distance x Amount / 100 de Scatter). Animer un réglage
  nombre ne refait donc jamais de tirage : les cases glissent, sans saut. Arrondi : au plus proche,
  la demie s'éloignant de zéro, partout dans ce lot.
- **Wave** : table de sinus de 256 entrées par tour, valeurs sur 1024, gelée par test. Chemin
  parcouru par l'onde : `t(f)` = somme des Speed des images 0 à `f-1` (0 à la première image ;
  sommes gardées en cache), ce qui évite tout saut quand Speed est animé. Phase d'une ligne `y` :
  `((y x 100 - t(f)) x 256) / (100 x Wavelength)`, division entière vers le bas, modulo 256
  (Wavelength du moment). Décalage : `arrondi(Amplitude x sinus[phase] / 1024)` ; positif vers la
  droite (Rows) ou vers le bas (Columns). Une Speed positive fait avancer l'onde vers les `y`
  croissants.
- **Jitter** : pas `f / Hold` (division entière, Hold du moment). Positions données au tirage :
  `(0, 0)` pour Layer, `(0, y)` pour Rows, `(x, y)` pour Cells. La fraction tient pendant le pas ;
  elle est multipliée par l'Amount du moment.
- **Scatter** : pas 0 toujours, canaux 2 et 3. All : les deux fractions, tirées à part (un carré,
  pas un disque).
  Up, Down, Left, Right : une seule fraction, ramenée à 1 à 1000 millièmes dans le sens choisi,
  l'autre axe à zéro (ligne droite). Changer Direction ou Seed en cours d'animation fait sauter les
  cases : c'est un palier, assumé.
- **Trails** : « vide » veut dire la case entièrement vide (`Cell::EMPTY`) ; une case qui n'a qu'un
  fond n'est pas vide. Une case de sillage est une case comme une autre : elle cache les calques du
  dessous. Thin out : une case d'âge `k` (1 pour l'image précédente) s'affiche si
  `BAYER[y % 4][x % 4] x (Length + 1) >= 16 x k`, sur la trame entière de `density.rs` exposée telle
  quelle. On prend la première case non vide en remontant ; si la trame l'écarte, rien ne s'affiche
  (les plus anciennes seraient écartées aussi).
- **Trails et bloc étiré** : un bloc étiré montre le même dessin sur toutes ses images, donc Trails
  seul n'y laisse rien ; il laisse un sillage dès qu'un effet placé avant lui (Wave, Jitter,
  Scatter animé) ou un changement de bloc fait différer les images. C'est voulu.
- **Groupe et pose** : la pile passe avant la pose de chaque calque. « Bougent ensemble » vaut donc
  pour des calques sans pose propre ; deux calques posés différemment reçoivent le même
  déplacement dans leur propre grille, puis chacun sa pose.
- **Graine en paliers** : le réglage nombre gagne une marque « paliers seulement » (forme au choix
  du constructeur, sans nouvelle sorte visible) ; Seed la porte, sa piste n'a pas de menu de courbe.
- **Entiers** : les réglages nombre sont arrondis à leur pas, comme en R5b (courbes de R4 comprises,
  déjà présentes dans les GIF d'aujourd'hui) ; à partir de là, tout le calcul de l'effet est entier.
- **Gestes d'outil** : pendant un geste sur un calque (bouton enfoncé, sélection flottante en
  cours de pose), **la toile montre ce calque sans ses effets de mouvement**, ni ceux de ses
  groupes : le trait, son aperçu et la sélection sont là où on clique. Au relâcher, les effets
  reviennent. Les effets de couleur restent visibles. Cela ne touche que la toile, jamais un
  export, et pas la lecture (un geste arrête déjà la lecture). Le survol sans geste montre la case
  à sa vraie place.
- **Tuiles sales** : toute édition de cases d'un calque qui porte un effet de mouvement allumé
  salit le calque entier sur la toile ; avec Trails, les vignettes et la pelure d'oignon des 8
  images suivantes sont refaites.
  Exception (relecture finale, mesure du coût de la toile) : pendant un geste, la toile montre le
  calque immobile, donc ne refait que les cases écrites ; la pelure d'oignon attend le relâcher
  pour se refaire en entier.
- **Apply** : le constructeur réécrit le découpage en blocs pour les effets de mouvement : grille
  calculée image par image, comparée à la précédente, sans garder plus que le nécessaire en
  mémoire. Borne à tenir et à noter dans l'État : figer Scatter animé sur 1 000 images de 200x100.
- Le refus d'un id inconnu annonce désormais le format 8 (`effectblock.rs`).

## Format de fichier 8

- Les quatre effets prennent les ids stables `wave`, `jitter`, `scatter`, `trails`, et s'écrivent
  avec les lignes `effect` et `param` de R5b, sans rien de nouveau dans la grammaire.
- Un fichier qui porte au moins un effet de mouvement s'enregistre en **format 8**, pour qu'une
  version plus ancienne dise clairement qu'il lui faut une version plus récente. Sans effet de
  mouvement, le fichier garde le plus petit format qui le décrit, comme aujourd'hui.
- Les formats 1 à 7 s'ouvrent sans changement. Format 9 et id inconnu : refusés (`FileNeedsNewer`).
  Valeur hors bornes : ramenée (`fit`).

## Hors de R5c

Shaders (R6), générateurs (R7), traînée d'un calque déplacé par sa pose, traînée qui s'estompe par
la couleur, sillage qui boucle de la dernière image à la première, effet sur une partie d'un calque,
outils qui dessinent « à travers » un effet, effets de mouvement dans Filters, mise de la liste Add
effect à la règle des menus (reste noté au chantier 14 de `CLAUDE.md`, avec deux autres listes).

## Vérification sans moi

- Cœur, hasard : valeurs écrites en dur pour la fonction de tirage et la table de sinus (test gelé) ;
  même sortie en natif et en wasm (banc Edge).
- Cœur, chaque effet : grille attendue écrite à la main sur un petit dessin, pour chaque réglage et
  ses bornes ; Amount, Amplitude ou Length à zéro ou au minimum laissent le dessin intact quand
  c'est leur sens ; sortie de grille ; collision ; case vide ; canaux gardés ensemble ; Scatter en
  ligne droite sans saut quand Amount monte ; Jitter qui tient `Hold` images ; Trails sans
  accumulation, vide avant l'image 1, Thin out selon l'âge.
- Pile : ordre de haut en bas avec des effets de couleur mêlés (même résultat que l'évaluation
  naïve) ; groupe (mêmes déplacements pour tous ses calques) ; effet éteint sauté ; réglages animés.
- Rendu identique entre `flatten`, `render_frame`, vignette, pelure d'oignon et export GIF sur un
  dessin à effets de mouvement ; deux exports GIF du même fichier identiques octet pour octet.
- Apply : rendu identique avant et après pour chacun des quatre, sur calque et sur groupe ; une
  étape ; blocs coupés seulement où il faut.
- Format : aller-retour format 8 ; fichier sans effet de mouvement resté en 7 ou moins ; formats 1 à
  7 ouverts ; format 9 et id inconnu refusés ; valeur hors bornes ramenée.
- Mesure : export de référence en temps borné, et celui de R5b pas plus lent (seuils dans l'État).
- UI : liste Add effect à deux groupes ; les quatre effets posés, réglés, animés, éteints, figés ;
  absents de Filters ; rien ne bouge (`steady.rs`) ; section utilisable à 880x560 ; écrans français.
- Banc Edge : poser Wave, enregistrer, rouvrir, lire le rendu de deux images ; Apply puis lire les
  cases.
- Textes : clés, anglais et français dans le même lot (`asciitect_text`, `raw_text.rs`, contrôle de
  traduction), aucun tiret long.
- `verify.ps1` PASS, taille du wasm et marge notées ; journal des versions (prochain numéro).

## Laissé au constructeur

Noms internes ; forme du cache ; façon de mêler chaînes par case et effets de grille ; taille de la
table de sinus ; formule exacte du mélange du tirage (tant qu'elle est entière et gelée par test) ;
dessin des titres de groupe dans la liste ; découpage du travail (suggestion : socle de grille avec
Wave et Jitter, puis Scatter, puis Trails, chacun vérifié avant le suivant, une seule livraison).

## Décisions prises seul (à relire par Mickaël)

| Choix | Raison | Pour l'annuler |
|---|---|---|
| Noms anglais Wave, Jitter, Scatter, Trails ; français Vague, Tremblement, Dispersion, Traînées | mots courts et courants | changer les textes |
| Réglages et valeurs par défaut des tableaux ci-dessus | l'effet se voit dès la pose | changer la déclaration |
| Pas d'effet de mouvement dans Filters | un mouvement n'a pas de sens sur une image seule ; Apply couvre le besoin | les y montrer |
| Les outils écrivent à la vraie place des cases ; pendant un geste, la toile montre le calque sans ses effets de mouvement | on dessine là où on clique ; le petit saut à l'appui et au relâcher vaut mieux qu'un trait décalé | laisser les effets visibles pendant le geste (trait décalé) |
| Un effet de groupe passe avant la pose de chaque calque | ordre posé par R5b | un lot à part |
| Une case qui sort de la grille disparaît, rien ne s'enroule | décision R5 « restent dans la grille » lue au plus simple | réglage Wrap par effet |
| Sillage seulement dans les cases vides, estompé en se trouant (trame), jamais par la couleur | GIF exact, aucune couleur nouvelle, dessin du moment toujours lisible | ajouter un fondu par couleur la plus proche |
| Pas d'accumulation des traînées, pas de boucle fin vers début | coût borné, résultat prévisible | réglage Loop plus tard |
| La pose du calque ne laisse pas de traînée | la pile passe avant la pose depuis R5b | un lot à part qui fait passer Trails après la pose |
| Format 8 seulement quand un effet de mouvement est là | message clair pour une ancienne version, anciens fichiers inchangés | garder 7 et compter sur le refus de l'id inconnu |
| Calcul tout en entiers, tirage gelé par test | même GIF partout et pour toujours | aucun retour souhaitable |
| Liste Add effect en deux groupes titrés, pas encore pilotée au clavier | huit entrées se lisent mieux groupées ; la mise au clavier est un reste déjà noté pour trois listes | la traiter dans ce lot |
| Wavelength animée par paliers, comme Hold, Length et Seed (décidé à la relecture finale) | une longueur d'onde entière qui suivrait une courbe ferait sauter les lignes du bas à chaque pas entier | passer `held` à faux dans la déclaration de Wave (rendus déjà enregistrés inchangés) |
| Pendant un geste sur un calque en mouvement, la pelure d'oignon se met à jour au relâcher, et la toile garde un cache des grilles lues par Trails (décidé à la relecture finale) | un segment de trait refaisait toute la toile et la pelure à chaque image (144 ms en natif sur la référence) ; mesuré dans Edge sous 40 ms | `Surface::sync` (toile) : prendre les changements de la pelure à chaque image et passer `None` comme cache |
