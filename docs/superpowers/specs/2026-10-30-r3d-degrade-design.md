# R3d : dégradé tramé sur la densité de la police

Date : 2026-10-30. Feuille de route : `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`
(lot R3). Cadre : `docs/superpowers/specs/2026-10-23-r3-outils-design.md` (décisions 1 et 2 : le
dégradé a son propre bouton). Source : point 8 de
`research_notes/Audit concurrentiel éditeurs ASCII/ascii_motion.md`.

## Intention

On tire un trait sur le dessin, et les cases passent d'un caractère clair à un caractère « plein »
le long de ce trait. L'ordre des caractères est **mesuré sur la police du document** (pixels allumés
de chaque glyphe) : une police retouchée change le dégradé. Une trame ordonnée (Bayer) mêle deux
caractères voisins là où le dégradé hésite, pour éviter les bandes. C'est la police comme matière,
au cœur de notre différence.

## Constat (mesuré le 2026-10-30 sur `r3c-boite`)

- `asciitect_convert` dépend de `asciitect_core` (pas l'inverse). Il a la rampe de densité
  (`methods::density_ramp` sur `GlyphTable`, `GlyphInfo::ink` = pixels allumés) et la trame de Bayer
  4×4 (`dither.rs`, `BAYER`, `swing`), toutes deux privées au crate.
- Le cœur a le remplissage : `shape::flood_region` (zone touchant le point, en bits),
  `shape::matching_cells` (« partout »), réglages `Session::fill` (`everywhere`, `all_frames`) et le
  masque des canaux (Writes). La sélection est une `Region` (`Session::selection`).
- La colonne des outils a 11 boutons et la place de 12 à 880x560 (garde de R3a).
- Touches libres : `D`, `J`.

## Décisions de Mickaël (2026-10-30, questions à choix, A1 chaque fois)

1. **Une courte liste de caractères modifiable**, par défaut ` .:-=+*#%@`, rangée selon la vraie
   noirceur de chaque caractère dans la police du document.
2. **Les caractères seuls varient** : les couleurs sont celles du pinceau ; la palette ne gagne
   aucune couleur.
3. **Zone** : la sélection s'il y en a une ; sinon la zone que Fill remplirait au point de départ
   (mêmes réglages Touching ou Everywhere).

## Ce qui se voit

- Un bouton **Gradient** dans la colonne des outils, après Fill (touche `D`). Il peut être l'outil
  du clic droit, comme Fill.
- On appuie, on tire, on relâche. Le point d'appui reçoit le premier caractère de la rampe (le plus
  clair), le point de relâche le dernier ; au-delà, les cases gardent le caractère du bout. Tirer
  dans l'autre sens inverse le dégradé. **L'aperçu se voit en direct** pendant qu'on tire, sur la
  zone entière, tel que le relâchement l'écrira. Échap pendant le geste annule.
- Un groupe **Gradient** dans la ligne des réglages : un bouton à largeur fixe (comme Brush) qui
  montre la forme et ouvre un menu :
  - forme **Linear** (le long du trait) ou **Radial** (en cercle autour du point d'appui) ;
  - **Dither**, force de 0 à 100 (défaut 100), même compteur que la taille du pinceau ;
  - **Ramp**, le champ de la liste de caractères, et sous lui la rampe telle que la police la range,
    dessinée avec la police du document (les caractères absents de la police sont barrés, avec une
    info-bulle qui les nomme ; deux caractères de même noirceur restent dans l'ordre tapé). Un
    bouton **Reset** remet la liste par défaut.
  Le groupe est grisé tant que Gradient n'est sur aucun bouton de la souris ; rien ne bouge.
- Le groupe Fill s'allume aussi pour Gradient (Touching ou Everywhere), sauf « All frames », grisé
  avec la raison : le dégradé ne touche que l'image courante.

## Règles

### Rampe

- La rampe se calcule sur la police du document (`drawing_font`, jamais une police seulement
  essayée) : chaque caractère de la liste, s'il est dans la police, donne son glyphe et son encre
  (nombre de pixels allumés) ; tri stable par encre croissante ; un caractère tapé deux fois ne compte
  qu'une fois. Les caractères absents sont ignorés pour le tracé.
- Moins de deux caractères utilisables : l'outil ne trace rien, et le groupe le dit (info-bulle).
- La liste se retient dans les préférences (avec la forme et la force) ; rien dans le fichier. Une
  liste de plus de 64 caractères est coupée à 64.
- **Partage avec la conversion** : la mesure de l'encre d'un glyphe et la matrice de Bayer passent
  dans le cœur (`asciitect_core::density`), et `asciitect_convert` les y prend ; un test vérifie que
  la conversion range ses glyphes comme avant (aucun changement de sortie de la conversion :
  ses tests d'images de référence restent verts).

### Valeur d'une case

- Pour chaque case, `t` entre 0 et 1, mesuré **à l'écran** (géométrie des cases du document, pas
  carré compris) depuis le centre de la case d'appui :
  - Linear : projection du centre de la case sur le trait, divisée par la longueur du trait ;
  - Radial : distance au point d'appui divisée par la longueur du trait.
  `t` est ramené dans [0, 1]. Un trait de longueur nulle (clic sans tirer) : toute la zone prend le
  premier caractère.
- Rang dans la rampe de `n` caractères : `r = t * (n - 1) + force/100 * swing(x, y)`, arrondi au
  plus proche puis ramené dans `0..n`, où `swing` est le décalage de Bayer de la case (de -15/32 à
  15/32), calé sur les **coordonnées du dessin** : deux images d'une animation tramées pareil.
- La case reçoit le glyphe du rang par le masque des canaux, avec les couleurs du pinceau, comme
  Fill (Writes sans Glyphe : seules les couleurs changent).

### Zone et geste

- La zone se fixe **à l'appui** : la sélection si elle existe (même si l'appui est hors d'elle),
  sinon la zone de Fill au point d'appui (Touching : `flood_region` ; Everywhere : toutes les cases
  pareilles dans l'image courante). Appui hors du dessin sans sélection : rien.
- Symétrie : comme Fill (chaque copie reflétée reçoit la valeur de la case dont elle est le reflet).
- Calque verrouillé ou caché : rien, comme Fill. Une étape d'annulation par tracé.
- **Coût** : la zone est calculée une fois à l'appui ; l'aperçu ne calcule que les cases visibles à
  l'écran à chaque image ; le relâchement calcule toute la zone une fois. Une zone de 50 millions
  de cases reste utilisable (mesure dans l'État).

### Texte

Clés et anglais dans `asciitect_text` (domaine `tools`) ; aucun tiret long ; noms accesskit pour le
bouton, le menu, le champ, la rampe dessinée.

## Hors du lot

Dégradé de couleur ou de fond (décision 2) ; trame par bruit ; nombre de paliers ; plusieurs
images d'un coup ; formes autres que linéaire et radiale.

## Vérification sans moi

- Cœur (tests d'abord) : rampe d'une police de test (ordre par encre, égalités dans l'ordre tapé,
  doublons, absents ignorés, moins de deux) ; rampe de la police par défaut pour la liste par
  défaut (ordre attendu écrit en dur) ; glyphe retouché qui change l'ordre ; `t` linéaire et radial
  sur cellules 8×8 et 8×16 (un cercle rond à l'écran) ; force 0 = paliers nets, force 100 = trame
  attendue sur une zone de 8×4 (écrite en dur) ; zone : sélection, Touching, Everywhere, hors du
  dessin ; masques ; symétrie ; calque verrouillé ; une étape ; aperçu = relâchement ; clic sans
  tirer ; zone de 50 millions de cases en temps borné (release, ignoré en debug).
- Conversion : ses tests existants verts sans changement de valeur attendue.
- UI (kittest) : bouton et touche `D` ; groupe Gradient (forme, force, champ, Reset, rampe dessinée,
  absents barrés et info-bulle) ; groupe Fill allumé pour Gradient, All frames grisé ; rien ne bouge
  (`steady.rs`) ; colonne entière à 880x560 (12 boutons) ; préférences relues.
- Banc Edge : `D`, un dégradé tiré sur un dessin vide ; lire les cases : premier caractère au
  départ, dernier à l'arrivée.
- `verify.ps1` : PASS, taille du wasm et marge notées.

## Laissé au constructeur

Noms des types et des fonctions, icône du dégradé (style de `icons.rs`), dessin exact de la rampe
dans le menu, place de `swing` et de l'encre dans `density`, façon de ne calculer que les cases
visibles pour l'aperçu.

## Décisions prises seul (à revoir si besoin)

- Réglages dans un menu derrière un bouton à largeur fixe, pas dans la ligne : rien ne bouge et la
  ligne ne s'allonge pas.
- Force de trame par défaut 100 ; trame calée sur le dessin, pas sur le trait.
- Touche `D`. Zone fixée à l'appui. All frames grisé pour le dégradé.
