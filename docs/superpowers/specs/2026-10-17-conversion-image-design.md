# Asciitect — calque de référence et conversion d'image

Spec du lot, issue du brainstorm du 2026-10-17 avec Mickaël, **validée par lui le 2026-10-17**,
choix marqués [mon choix] compris. Elle complète la spec principale
(`2026-10-02-asciitect-design.md`) : la conversion d'image y était hors de la première version
(section 3) ; Mickaël l'y a fait entrer le 2026-10-17 (`CLAUDE.md`, point 8 b).

Sources du lot :
- recherche : `research_notes/Conversion image vers ASCII/recherche.md` (algorithmes, coûts,
  outils existants, sources) ;
- maquette validée : `docs/maquettes/conversion/atelier.png` (page `atelier.html` à côté). Son
  aperçu est une vraie conversion calculée dans la page, avec la méthode décrite en partie 5.

Légende : **[Mickaël]** = décidé par lui (questions à choix du 2026-10-17) ; **[mon choix]** =
décidé en écrivant, à réviser s'il le souhaite ; **[constructeur]** = laissé à celui qui planifie.

## 1. Intention

Deux fonctions « très importantes » pour Asciitect, selon Mickaël :

1. **Décalquer** : poser une vraie image sous le dessin et dessiner par-dessus.
2. **Convertir** : transformer une image en cases (glyphe, couleur de trait, couleur de fond),
   avec plusieurs méthodes et beaucoup de réglages en direct, puis retravailler le résultat avec
   tous les outils du logiciel.

Ce qui doit marquer : la conversion se calcule **sur la police du document**, au pixel près.
Les convertisseurs pour terminal devinent la « densité » d'une lettre ; Asciitect connaît le
masque exact de chaque glyphe, glyphes inventés compris. C'est l'avantage à exploiter.

Mickaël veut pouvoir corriger le résultat **très vite** : « pour telle nuance il a mis un A
rouge, je préfère un V rouge, ou un A orange ». Le but est quelque chose de très soigné.

## 2. Décisions

| Sujet | Décision | Source |
|---|---|---|
| Place dans la première version | Dedans | [Mickaël] `CLAUDE.md` 8 b |
| Ordre | Après le lot d'outils et le pas carré (`CLAUDE.md` 7 a et 8 a), avant les deux sites | [Mickaël] |
| Résultat | Un atelier de conversion avec aperçu ; « Apply » pose des **cases ordinaires** sur un nouveau calque. La conversion ne reste pas vivante | [Mickaël] |
| Couleurs | Au choix à chaque conversion : la palette du document, ou N couleurs tirées de l'image (16 par défaut), ajoutées à la palette | [Mickaël] |
| Référence | **Incorporée** dans le fichier `.asciitect` | [Mickaël] |
| Place de la référence | Toujours sous tous les calques ; opacité, déplacement et agrandissement à la souris, raccourci pour la masquer | [Mickaël] |
| Formats d'image | PNG, JPEG, GIF, et une image collée depuis le presse-papiers | [Mickaël] |
| Animation | Référence fixe pour tout le dessin. Convertir un GIF animé crée une frame par image, avec ses durées | [Mickaël] |
| Graine | Le dé tire un jeu de réglages ; un cadenas par réglage le protège ; le numéro de graine ramène un tirage | [Mickaël] |
| Disposition de l'atelier | Celle de la maquette, mais l'aperçu se fait **sur le vrai dessin** : réglages dans un panneau collé à gauche, nuance et remplacements dans un panneau collé à droite, Cancel et Apply en bas (2026-10-17, question à choix, après sa règle d'aperçu en direct des polices) | [Mickaël] |
| Forme et ton | Un curseur « Détail ↔ Texture » | [Mickaël] |
| Bandes dans les dégradés | Trame entre cases réglable, plus variantes tirées par la graine | [Mickaël] |
| Image trop grande pour le fichier | Réduite à l'import, proportions gardées, avec un message ; le fichier d'origine n'est pas touché (2026-10-17, question à choix) | [Mickaël] |
| Couleurs à l'annulation | Annuler une conversion retire aussi les couleurs qu'elle a ajoutées à la palette (2026-10-17, question à choix) | [Mickaël] |
| Cadrage | Par la référence : on la place et l'agrandit sur le dessin, puis « Convert reference » convertit ce qui est sous le dessin. Pas d'outil de cadrage dans l'atelier | [Mickaël] |

## 3. Buts, non-buts, anti-buts

**Buts**
- Une image se décalque sans quitter Asciitect, dans la fenêtre et dans la version web.
- Une image se convertit en un dessin ordinaire, entièrement retouchable, en quelques secondes.
- Chaque réglage montre son effet dans l'aperçu sans attente perceptible sur le bureau.
- Corriger une nuance (glyphe ou couleur) prend un clic sur l'aperçu et un clic sur le choix.
- Un GIF animé devient une animation Asciitect.

**Non-buts de ce lot**
- Une conversion « vivante » qu'on re-règle après Apply.
- Une référence par frame (rotoscopie).
- La vidéo, le WebP, une suite d'images numérotées.
- « Affiner » : un calcul itératif de plusieurs minutes pour la qualité maximale (recherche,
  9.1). Il pourra venir après la première version.
- Les méthodes apprises (réseaux de neurones) et structurelles lentes (recherche, partie 2).

**Anti-buts** : ce qui ferait échouer le lot même s'il marche techniquement
- Un résultat en **aplats façon pixel art** au lieu de lettres. C'est arrivé au premier rendu
  de la maquette, en comparant la forme seule : c'est la raison du curseur Détail ↔ Texture.
- Une **palette qui explose** en milliers d'entrées : la recoloration par la palette deviendrait
  impossible.
- Des curseurs qui **saccadent** ou un aperçu qui se fige.
- Des **bandes** de lettres identiques dans les dégradés.
- Un résultat qui dépend de la machine : même image, mêmes réglages et même graine doivent
  donner les mêmes cases, sur le bureau comme sur le web.

## 4. Le calque de référence

**Ce que c'est.** Une image unique par dessin, affichée sous tous les calques de cases, qui sert à
décalquer. Elle ne fait pas partie du dessin : elle ne sort jamais à l'export (PNG, GIF, TXT) et
aucun outil de dessin ne la modifie.

**Gestes.**
- Importer : un fichier PNG, JPEG ou GIF (première image), ou coller une image du
  presse-papiers. Une nouvelle référence remplace l'ancienne, de façon annulable.
- Opacité (0 à 100 %) et œil (masquer, aussi par un raccourci de la table des raccourcis).
- Déplacer et agrandir à la souris, proportions gardées, avec un outil dédié.
- Retirer la référence.
- « Convert reference… » ouvre l'atelier sur la partie de la référence qui est sous le dessin,
  telle qu'elle y est placée. La référence est **le seul outil de cadrage** [Mickaël] : pour
  recadrer une photo ou zoomer sur un visage, on déplace et agrandit la référence, puis on
  convertit. Ce qui dépasse du dessin est ignoré ; [mon choix] les cases que la référence ne
  couvre pas restent vides.

[mon choix] Ces réglages (position, échelle, opacité, visibilité) sont des opérations du
document, donc annulables, et enregistrées dans le fichier. Le positionnement est ancré en
pixels du dessin rendu, pour que le décalque reste juste quand le pas passe de natif à carré.

[constructeur] Où se trouvent les commandes : menu, barre d'icônes, panneau des calques. Elles
suivent les principes de l'interface (icônes au trait, infobulle « action · raccourci »).

**Fichier.** [Mickaël] l'image est incorporée. [mon choix] Elle est enregistrée comme un PNG en
base64 dans un bloc à part, quel que soit son format d'origine : le fichier reste du texte, un
seul format à relire, et la règle « écrire puis relire redonne exactement le même document »
tient. La version du format augmente ; un ancien fichier s'ouvre sans référence. [fusion dans
`main`, 2026-10-22] C'est le **format 4** : le format 3, pris entre-temps par les axes de symétrie
(lot 7a, morceau 4), est le format 4 sans l'image. Un dessin qui a une référence s'écrit donc avec
sa ligne `mirror` (`mirror - -` sans axe), puis le bloc de l'image après les cels. [R4a,
2026-10-28] Le **format 5** est le format 4 avec les blocs de dessin : une case qui continue le
bloc de l'image d'avant s'écrit `same <calque> <image>` au lieu de `cel` et de ses lignes ; l'image
de référence, s'il y en a une, suit les cases, sinon le fichier s'arrête là. Un dessin sans bloc
s'écrit toujours en format 1 à 4, octet pour octet. Une image très
grande alourdit le fichier et les copies de secours. [constructeur] Fixer une taille maximale
claire (un message, rien d'écrasé), cohérente avec la limite de 16 Mio des polices. [Mickaël,
2026-10-17] Une image qui dépasse est **réduite** à l'import, avec un message, plutôt que
refusée. [Mickaël, 2026-10-22] La limite du PNG rangé passe de 16 à **32 Mio**, pour qu'une
photo de 12 Mpx soit gardée entière et importée sans attente. Un projet peut alors peser
environ 45 Mo de plus que son dessin.

## 5. L'atelier de conversion

### 5.1 Entrée

- Depuis une image (PNG, JPEG, GIF), depuis le presse-papiers, ou depuis la référence.
- [Mickaël, 2026-10-17] L'atelier ne cache pas le dessin. Deux panneaux s'ouvrent, collés aux
  bords du canevas comme celui des polices : réglages à gauche, nuance choisie et remplacements à
  droite ; Cancel et Apply en bas. Le résultat s'affiche **sur le vrai dessin**, comme un calque
  posé au-dessus des autres, avec le zoom et le défilement habituels ; la vue se recale dans la
  partie que les panneaux laissent visible. C'est la règle de Mickaël pour tout réglage qui change
  l'allure du dessin : aperçu en direct sur le dessin, une seule étape d'annulation, rien
  d'enregistré ni d'exporté tant que ce n'est pas validé (la copie de secours non plus).
- L'aperçu est donc rendu avec la **police du document** et au **pas du dessin** (natif ou
  carré), exactement comme les cases apparaîtront.
- Écarts assumés avec la maquette, qui précède ces décisions : pas de champs de taille (partie
  5.2, point 2), pas de curseur « Edges » dans Image (la méthode Edges en tient lieu), un curseur
  Détail ↔ Texture et une section Trame en plus.

### 5.2 Réglages

Chaque réglage a un **cadenas**. Le **dé** (Shuffle) tire au hasard tous les réglages non
verrouillés ; le **numéro de graine** est affiché et modifiable, et redonne exactement le même
tirage.

1. **Méthode** : Shape (par défaut), Density, Edges, Blocks.
2. **Taille** : le résultat couvre toujours le dessin courant, sans l'agrandir ; il n'y a pas de
   taille à régler dans l'atelier. Depuis la référence, il couvre ce qu'elle cache, à sa place.
   Depuis une image importée directement, [mon choix] l'image est ajustée au dessin en gardant
   ses proportions et centrée ; les bandes non couvertes restent vides. Le nombre de cases
   découle du pas (recherche, 8.6 : en natif 8×16, une image carrée sur 120 colonnes occupe 60
   lignes ; en carré, 120). Pour un résultat plus fin, on agrandit le dessin avant (outil
   existant).
3. **Image** : luminosité, contraste, netteté, gamma, et le curseur **Détail ↔ Texture**.
4. **Glyphes** : la planche de la police avec, pour chaque glyphe, permis, interdit ou favori.
   [mon choix] Un favori l'emporte sur le meilleur glyphe quand son coût en est proche (une
   tolérance fixe, la même partout), et il passe en tête des propositions du remplacement
   rapide.
5. **Couleurs** : palette du document, ou « From image » avec un nombre (16 par défaut).
6. **Trame** : intensité de 0 à 100, et **variantes** (part de hasard, tirée par la graine,
   entre des glyphes presque aussi bons).

**Mémoire.** [mon choix] L'atelier retient ses derniers réglages, cadenas, graine et choix de
glyphes (par caractère) dans les préférences existantes, pas dans le fichier du dessin : aucun
changement de format pour cela.

[constructeur] La liste exacte des réglages secondaires et leurs bornes. La recherche (9.2 et
9.3) en propose une base : seuil de transparence, niveaux automatiques, effort de
présélection…

### 5.3 Les méthodes

Le détail et les sources sont dans la recherche (parties 2, 3 et 9). L'essentiel :

- **Shape.** Pour chaque case, on essaie les glyphes permis. Pour un glyphe donné, les meilleures
  couleurs se calculent directement : la couleur de trait est la moyenne des pixels sous le
  masque, la couleur de fond la moyenne des autres. La couleur retenue est ensuite celle de la
  palette la plus proche. La comparaison mêle deux mesures, dosées par **Détail ↔ Texture** :
  - **le détail** : l'écart pixel à pixel entre le bloc d'image et la case rendue ;
  - **la texture** : l'écart de **ton** par morceaux de case (la maquette compare par quarts),
    qui laisse une lettre plus ou moins remplie rendre un mélange de deux couleurs.

  Le détail seul donne des aplats (constaté sur la maquette) ; la texture seule perd les
  contours.
- **Density.** La luminosité de la case choisit une lettre dans une échelle éditable, rangée par
  quantité d'encre mesurée sur les vrais masques.
- **Edges.** Une carte des bords de l'image passe par le même moteur, pour tracer les contours
  avec `/ | \ _` et les filets.
- **Blocks.** Un préréglage de Shape limité aux glyphes de blocs (`█ ▀ ▄ ▌ ▐`, quadrants) que la
  police contient.

Chaque case garde ses **8 meilleurs candidats**, avec leurs couleurs : c'est ce qui rend
instantanés le remplacement rapide, les glyphes interdits et les variantes.

**Trame entre cases.** L'écart de ton d'une case se reporte sur ses voisines, comme le tramage
d'un GIF. [constructeur] Le motif (diffusion d'erreur ou trame ordonnée) se choisit sur des
essais ; il doit rester stable d'une image à l'autre d'une animation (recherche, 4.5).

**Couleurs.** Calculs en lumière linéaire, comparaison en OKLab (recherche, partie 4). « From
image » tire N couleurs de l'image (k-means en OKLab). À Apply, elles **s'ajoutent** à la palette
du document. [mon choix] Une couleur déjà présente n'est pas ajoutée deux fois. [mon choix]
Les N couleurs se recalculent quand un réglage d'image change ; elles sont **rangées par
clarté**, et les règles du remplacement rapide désignent une couleur par sa **place** dans ce
rang, pour qu'une correction tienne quand un curseur bouge. Avec la palette du document, une
règle désigne l'entrée de la palette.

### 5.4 Le remplacement rapide

- Un clic sur une case de l'aperçu choisit sa **nuance** : même glyphe, même trait, même fond.
  [mon choix] Toutes les cases du résultat qui portent ce trio s'allument.
- À droite : les 8 glyphes les plus ressemblants pour cette nuance (le plus proche d'abord), et
  les couleurs de la palette les plus proches du trait et du fond.
- Un clic remplace la nuance partout. Le remplacement devient une **règle** de la liste, qui
  indique le nombre de cases touchées, et chaque règle s'annule seule par sa croix.
- [mon choix] Une règle s'applique au trio, pas à des cases précises : si un curseur bouge, elle
  continue de s'appliquer aux cases qui portent ce trio.
- Interdire un glyphe ou le mettre en favori se fait aussi depuis cette zone.
- « Hold to compare » montre l'image d'origine à la place de l'aperçu, sur le dessin, tant qu'on
  appuie.
- Un clic sur le canevas pendant que l'atelier est ouvert choisit une nuance ; il ne dessine pas.

### 5.5 Apply

- Le résultat devient des cases ordinaires sur un **nouveau calque** nommé d'après l'image. Les
  nouvelles couleurs entrent dans la palette.
- Le tout forme **une seule étape d'annulation**, couleurs comprises : annuler retire le calque
  et les couleurs ajoutées [Mickaël, 2026-10-17].
- Cancel ne change rien au document.
- L'atelier ne se rouvre pas sur une conversion appliquée : on reconvertit, à partir de la
  référence si on l'a gardée.

### 5.6 GIF animé

Convertir un GIF animé crée une frame par image du GIF, avec ses durées.
[mon choix] Le nouveau calque reçoit l'image i du GIF dans la frame i. Les frames manquantes
sont créées avec la durée de l'image du GIF ; les frames existantes gardent leur durée. Tous les
réglages et règles valent pour toutes les images. L'aperçu de l'atelier montre une image du GIF,
avec un choix de l'image montrée.

## 6. Contraintes

- **Dépend du pas carré.** Ce lot se construit sur le code du lot d'outils et du pas carré
  (`CLAUDE.md` 7 a et 8 a), déjà fusionné : il reprend son modèle de pas et sa règle d'arrondi,
  sans les redéfinir. Si ce lot n'est pas fusionné, celui-ci attend.
- **Pas de cellule.** La conversion découpe l'image selon le pas du dessin. En carré, chaque case
  est comparée au masque centré et complété par du fond, avec **exactement** la règle d'arrondi
  du rendu. La recherche (8.6) détaille les conséquences : en carré, la forme pèse moitié moins
  et le fond porte le ton. [mon choix] L'atelier affiche le pas utilisé.
- **Architecture.** Le moteur ne lit ni n'écrit de fichier et ne connaît pas egui : il reçoit une
  image déjà décodée, la police, la palette, le pas et les réglages, et rend des cases. Le décodage
  va dans `asciitect_io`. [constructeur] Nouveau crate ou module : les deux respectent les règles
  de frontière de la spec principale (section 5).
- **Dépendances.** PNG et GIF sont déjà lus par le projet (`png`, `gif`). JPEG passe par
  `zune-jpeg`, déjà présent dans `Cargo.lock` (amené par le presse-papiers) mais jamais déclaré
  directement. Le déclarer n'ajoute aucun paquet ; il entre en revanche dans la version web, qui
  ne le contient pas aujourd'hui, et ses crédits doivent y suivre. Aucune autre dépendance de
  production sans demander.
- **Calcul long.** La conversion est un calcul pas à pas, comme l'export GIF : un fil de travail
  sur le bureau, un découpage dans l'affichage sur le web (`work::Runner`, budget d'un pas).
  [mon choix] L'aperçu est à deux vitesses : un calcul allégé pendant qu'un curseur glisse, le
  calcul complet au relâchement. Ordres de grandeur estimés, non mesurés : 10 à 30 ms sur le
  bureau et 30 à 60 ms sur le web pour 120 × 60 cases et 256 glyphes, avec présélection
  (recherche, 8.1). Une sonde doit les mesurer avant le plan.
- **Cache.** Les données précalculées par glyphe dépendent de la police et du pas ; retoucher un
  glyphe dans le Typographe ne recalcule que ce glyphe (recherche, 8.2 et 8.3).
- **Déterminisme.** Mêmes entrées, mêmes réglages et même graine donnent les mêmes cases, sur le
  bureau comme sur le web. [mon choix] Les fonctions qui peuvent différer d'une plateforme à
  l'autre (puissances du gamma, racine cubique d'OKLab) sont écrites à la main avec des
  opérations de base (tables, itérations de Newton), sans nouvelle dépendance, et testées contre
  la bibliothèque standard.
- **Textes.** L'interface est en anglais. Si le lot de traduction (`CLAUDE.md`, point 6) est
  passé avant, tous les textes du lot passent par ses clés et sont traduits dans le même lot.
- **Ne jamais perdre un travail.** Une image illisible ou trop grande donne un message clair et ne
  modifie rien.

## 7. Vérification sans intervention humaine

Tout est rattaché à `verify.ps1`. La recherche (8.5) en donne la base :

1. **Aller-retour** : un dessin aléatoire rendu avec sa police, puis converti en Shape avec
   couleurs libres et sans prétraitement, redonne **le même rendu au pixel près**. Le test se fait
   au pas natif et au pas carré, avec des glyphes inventés.
2. **Formule fermée** : le coût calculé directement égale le coût par force brute.
3. **Déterminisme** : mêmes entrées et même graine, mêmes cases ; la même chose sur le chemin du
   navigateur, compilé partout.
4. **Incrémental** : interdire un glyphe puis le réautoriser redonne exactement le résultat
   d'origine ; une règle annulée aussi.
5. **Échelle de densité** : un dégradé donne des glyphes de plus en plus encrés.
6. **Palette** : « From image » à N couleurs n'ajoute jamais plus de N entrées.
7. **Fichier** : écrire puis relire un dessin avec référence redonne exactement le même document ;
   un ancien fichier s'ouvre sans référence ; une image trop grande est refusée sans rien écraser.
8. **GIF animé** : les frames créées et leurs durées correspondent au GIF.
9. **Budget** : aucun pas ne dépasse son coût annoncé.
10. **Banc Edge** : importer une image, convertir, appliquer ; la référence se charge et ne sort
    pas à l'export.

Reste à juger à l'œil par Mickaël : la beauté du résultat sur ses propres images, et la fluidité
des curseurs.

## 8. Laissé au constructeur

- Le découpage en plans et en tâches ; une sonde de mesure en premier (partie 6).
- Les réglages secondaires, leurs bornes et leurs défauts, à partir de la recherche (9.2, 9.3).
- Le motif de trame et la forme exacte du mélange détail et texture, choisis sur des essais
  rattachés à des tests.
- La place des commandes de la référence dans l'interface.
- La taille maximale d'une image incorporée.
