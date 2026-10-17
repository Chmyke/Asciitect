# Timeline — refonte de l'ergonomie, avec le lot « timeline » (9 b)

Date : 2026-10-17. Demande de Mickaël : auditer toute la timeline, remplacer un maximum de
boutons par des icônes parlantes (s'inspirer d'Aseprite et des logiciels de timeline), supprimer
tout décalage quand un bouton change d'état (Play/Pause), ajouter des traits et des repères pour
qu'on comprenne la grille. Sa conclusion : « toute la partie timeline est à refaire au niveau de
l'ergonomie ».

Maquette vue par Mickaël : `docs/maquettes/timeline/timeline-proposition.png` (source
`timeline.html`, l'état d'avant dans `avant.png`). Ses choix (questions à choix, 2026-10-17) :

| Question | Choix |
|---|---|
| Où placer les actions sur les images et les calques | **A1** : près de ce qu'elles touchent (images dans la barre du haut, calques au-dessus des calques), **et** les mêmes actions au clic droit |
| Ce que montre une case de la grille | **A1** : point plein si la case contient un dessin, rond vide sinon (comme Aseprite) |
| Ampleur du lot | **A1** : la refonte, le glisser-déposer des images et des calques, **et** le lot « timeline » décidé le même jour (`CLAUDE.md` point 9 b) |

Ce document remplace le point 9 b de `CLAUDE.md` : ce lot l'absorbe. Il précise la section
« Atelier Animation » de `docs/superpowers/specs/2026-10-03-atelier-evolution.md`, sans en
défaire les décisions (onglets à droite, calques à gauche de la timeline en bas, hauteur
réglable, lecture qui suspend l'édition, boucle de lecture distincte de celle de l'export).

---

## 1. Intention

La timeline est l'endroit où l'on fabrique une animation. Aujourd'hui, elle se lit comme un
formulaire : des mots partout, des boutons loin de ce qu'ils modifient, une grille qui ne dit
pas où l'on a dessiné. On veut qu'un artiste, débutant ou habitué d'Aseprite, comprenne d'un
coup d'œil :

- quelle image est affichée et quel calque reçoit le dessin ;
- où il y a déjà du dessin ;
- ce que fait chaque bouton, sans lire de longs libellés ;
- et que rien ne saute quand il clique, survole ou lance la lecture.

L'angle du logiciel (spec principale) est « une timeline à la Aseprite, des glyphes en direct,
de la couleur libre et le GIF ». La timeline doit donc tenir la comparaison avec Aseprite.

## 2. Audit de l'existant (constaté le 2026-10-17 sur `19a72ee`)

Code : `crates/asciitect_app/src/animation.rs` (`show_timeline`). Rendu réel :
`docs/maquettes/timeline/avant.png`.

1. **Tout est écrit en toutes lettres.** On compte quinze boutons de texte sur trois rangées
   (`horizontal_wrapped`). La première regroupe le titre « Timeline », Play, Previous frame,
   Next frame et les cases « Loop playback » et « Onion skin », puis Duration. La deuxième
   porte cinq actions sur les images, la troisième cinq actions sur les calques. Ces boutons
   sont loin de ce qu'ils touchent : « Layer up » est à l'opposé des noms de calques.
2. **Décalages.** Play/Pause garde une largeur fixe depuis `b1b500d` (`widgets::steady_button`).
   Il reste un saut : « Rename layer » ajoute un champ et un bouton « Apply name » en fin de
   rangée. Dans une fenêtre étroite, la rangée passe à la ligne et pousse la grille vers le
   bas.
3. **Les cases affichent « L1 · F1 ».** Ce sont leurs coordonnées : elles ne disent pas si la
   case contient un dessin.
4. **Colonnes d'environ 100 px.** Elles sont faites pour contenir « Frame 9999 », « 99999 ms »
   et « L99 · F9999 ». On voit une dizaine d'images, ce qui est ingérable avec 1 000.
5. **Peu de repères.** Seule la case choisie est surlignée. Ni la colonne de l'image affichée,
   ni la ligne du calque en cours ne ressortent. Aucun trait ne sépare les calques des
   images.
6. **Visible et verrouillé** sont deux cases à cocher avec leur libellé, répétées à chaque
   calque.
7. **Renommer** demande trois gestes : le bouton, le champ, puis « Apply name ».
8. **La grille entière est construite à chaque image de l'écran**, pour toutes les images et
   tous les calques, même hors de vue. Ça ne tiendra pas 1 000 images.

Inspirations retenues :
- **Aseprite** : lecture en haut à gauche, œil et cadenas devant chaque calque, point plein ou
  vide par case, colonnes étroites numérotées, clic droit, glisser pour déplacer.
- **Pixelorama** : actions sur les images au-dessus des images, actions sur les calques
  au-dessus des calques.
- **Krita** : boutons « première image » et « dernière image ».

## 3. Objectifs, non-objectifs, anti-objectifs

**Objectifs**
- Une barre de lecture et d'actions en icônes de taille fixe, groupées et séparées par des
  traits.
- Une colonne des calques avec ses actions en tête, l'œil et le cadenas en icônes, le
  renommage par double-clic.
- Une grille d'images étroite, avec numéro et durée en tête, un point par case, et des repères
  pour l'image affichée, le calque en cours et la case en cours.
- Clic droit sur une tête d'image et sur un nom de calque, avec les mêmes actions que les
  icônes.
- Glisser-déposer pour déplacer une image (ou un groupe d'images) et un calque.
- Lot 9 b : sélectionner plusieurs images d'affilée et agir sur toutes (durée, dupliquer,
  supprimer, déplacer), afficher les durées aussi en images par seconde, régler la pelure
  d'oignon (nombre d'images avant et après), tenir 1 000 images sans ramer.

**Non-objectifs** (pas dans ce lot)
- Raccourcis clavier de la timeline (lecture, image suivante et précédente). Ils sont prévus
  avec le lot 5 d (`CLAUDE.md`, point 9, « proposé par moi »).
- Lire seulement une partie de l'animation, lecture aller-retour.
- Sélection de plusieurs calques, groupes de calques, cases liées, vignettes, éditeur de tags
  (retiré de la v1 le 2026-10-10).
- Copier-coller d'images entre documents.
- Saisir une durée directement en images par seconde (on l'affiche seulement).
- Pelure d'oignon qui reboucle de la dernière image à la première.
- Traduction de l'interface : c'est un lot à part. Les bulles d'aide restent en anglais comme
  le reste de l'interface, sans ajouter de long texte en dur.
- Clic droit sur une case de la grille.

**Anti-objectifs** (ce qui ferait échouer le lot même si tout « marche »)
- Un élément qui bouge quand un autre change d'état ou est survolé (règle « rien ne bouge »,
  section 9).
- Une action qu'on ne trouve qu'au clic droit : toute action du menu existe aussi en icône.
  Seul le renommage fait exception : il passe par le double-clic et par le menu.
- Une timeline qui rame avec 1 000 images.
- Une timeline plus haute qu'aujourd'hui par défaut, qui volerait de la place au dessin.

## 4. Disposition

Le panneau reste en bas, sur toute la largeur. Sa hauteur reste réglable (150 px au minimum,
210 px au départ, hauteur mémorisée comme aujourd'hui). De haut en bas :

### 4.1 Barre de lecture et d'actions (une seule rangée, qui ne passe jamais à la ligne)

Les groupes vont de gauche à droite, séparés par un trait vertical :

1. **Lecture** : première image, image précédente, Lecture/Pause, image suivante, dernière
   image. Lecture et Pause occupent le même bouton, et seule l'icône change. Précédente et
   suivante rebouclent, comme aujourd'hui.
2. **Affichage** : boucle de lecture et pelure d'oignon, deux interrupteurs (fond et icône en
   bleu quand ils sont allumés). Juste après la pelure vient un petit bouton à chevron, qui
   ouvre ses réglages (section 7).
3. **Durée** : une icône d'horloge, purement décorative. Puis le champ de durée en ms (largeur
   fixe, comme aujourd'hui) et la même durée en images par seconde (section 8).
4. **Images** : la petite étiquette « Frames », puis ajouter, dupliquer, supprimer, déplacer à
   gauche, déplacer à droite.

Le titre « Timeline » disparaît : la barre suffit à dire ce qu'est la zone.

### 4.2 Colonne des calques (largeur fixe, à gauche)

- **En tête** : la petite étiquette « Layers », puis ajouter un calque, supprimer, monter,
  descendre.
- **Une ligne par calque**, le plus haut en premier comme aujourd'hui. On y trouve l'œil
  (visible ou caché), le cadenas (verrouillé ou libre), puis le nom. Un nom trop long est
  coupé par « … » et s'affiche en entier au survol (`widgets::fixed_selectable`).

### 4.3 Grille des images (à droite, défile)

- **Tête de colonne** : le numéro de l'image (à partir de 1) et, dessous, sa durée en ms, en
  petit et en gris, sans l'unité.
- **Une case par calque et par image**, avec un point plein si la case contient au moins une
  cellule non vide, un rond vide sinon.
- **Colonnes étroites de largeur fixe** : elles tiennent « 9999 » et « 99999 ». Toutes les
  lignes ont la même hauteur.

### 4.4 Défilement

- La ligne des têtes reste en place quand on fait défiler les calques vers le bas. La colonne
  des calques reste en place quand on fait défiler les images vers la droite. Têtes, noms et
  cases restent alignés.
- Les barres de défilement ont leur propre couloir (`theme::scroll_in_lane`). Elles ne cachent
  rien et ne déplacent rien en apparaissant.
- Quand l'image affichée change sans clic dans la grille (boutons, lecture, première ou
  dernière image, annulation), la grille défile juste assez pour la montrer.

## 5. Repères visuels

Couleurs du thème (`theme.rs`), comme sur la maquette :

- **Image affichée** : sa colonne est teintée sur toutes les lignes. Sa tête porte un trait
  bleu en haut, et son numéro est en bleu et en gras.
- **Autres images sélectionnées** (section 6.3) : leur tête et leur colonne sont teintées en
  bleu léger. On distingue d'un coup d'œil l'image affichée, les autres images sélectionnées
  et le reste.
- **Calque en cours** : sa ligne est teintée, dans la colonne des calques comme dans la
  grille, et son nom est en bleu.
- **Case en cours** : un cadre bleu arrondi.
- **Calque caché** : œil barré, nom et points en gris.
- **Calque verrouillé** : cadenas fermé et plein. Un calque libre a un cadenas ouvert et pâle.
- **Traits** : un trait fin sépare les lignes. Un trait plus discret sépare les colonnes. Un
  trait net passe sous la ligne des têtes et entre la colonne des calques et la grille.
- **Survol** : le style de survol du thème, sans aucun changement de taille.
- **Glisser-déposer** : une ligne d'insertion bleue montre où l'élément va atterrir (section
  6.4).

## 6. Gestes

Toute action arrête la lecture, comme aujourd'hui. Toute modification du document s'annule en
une seule étape.

### 6.1 Images

- **Clic sur une tête ou une case** : cette image devient l'image affichée, et la sélection se
  réduit à elle. Un clic sur une case choisit aussi son calque.
- **Maj + clic sur une tête** : sélectionne toutes les images d'affilée entre le point de départ
  et celle-ci. Le point de départ est l'image choisie par le dernier clic simple (ou par
  première/dernière image, ajouter…) ; il ne bouge pas d'un Maj + clic à l'autre (3 affichée,
  Maj + clic sur 8 → 3 à 8, puis Maj + clic sur 6 → 3 à 6). L'image cliquée devient l'image
  affichée. La sélection est toujours d'un seul tenant.
- **Première / dernière image** : va à la première ou à la dernière image. La sélection se
  réduit à cette image.
- **Ajouter** : insère une image vide après l'image affichée, avec la même durée (comme
  aujourd'hui). Elle devient l'image affichée.

### 6.2 Calques

- **Clic sur un nom** : ce calque devient le calque en cours.
- **Double-clic sur un nom** : un champ remplace le nom, à la même place et à la même taille.
  Entrée ou un clic ailleurs valide ; Échap annule. Un nom vide est refusé, l'ancien nom
  reste.
- **Clic sur l'œil ou le cadenas** : bascule l'état de ce calque, **sans changer de calque en
  cours** (aujourd'hui, cocher une case change aussi le calque en cours).
- **Supprimer** : grisé s'il ne reste qu'un calque ou si le calque est verrouillé, comme
  aujourd'hui. La bulle d'aide dit pourquoi.
- **Monter / descendre** : grisés en haut et en bas de la pile.

### 6.3 Plusieurs images à la fois (lot 9 b)

Quand plusieurs images d'affilée sont sélectionnées :

- **Durée** : le champ montre la durée de l'image affichée. Une nouvelle valeur s'applique à
  toutes les images sélectionnées, en une seule étape d'annulation. Sa bulle d'aide dit à
  combien d'images elle s'applique.
- **Dupliquer** : copie le groupe et insère la copie juste après lui. La copie devient la
  sélection, et sa première image devient l'image affichée.
- **Supprimer** : supprime tout le groupe. Le bouton est grisé si le groupe couvre toutes les
  images, car il en reste toujours au moins une. L'image affichée devient celle qui suit le
  groupe, ou la dernière.
- **Déplacer à gauche ou à droite** : décale le groupe d'une place, et le groupe reste
  sélectionné. Les boutons sont grisés au bord.
- **Ajouter, Lecture, première et dernière image** : la sélection se réduit à une seule image.

La sélection est un état d'affichage, qui n'est pas enregistré dans le fichier. Elle se réduit
à l'image affichée dans deux cas : quand l'image affichée change par un autre moyen que Maj +
clic, et quand on annule ou rétablit. Les tags d'animation présents dans un fichier restent
valides après chacune de ces actions, comme pour les actions sur une seule image.

### 6.4 Glisser-déposer

- **Images** : on appuie sur une tête et on glisse vers la gauche ou la droite. Une ligne
  bleue verticale, entre deux colonnes, montre où l'image atterrira. Au relâchement, l'image
  est déplacée et reste l'image affichée. Si la tête saisie appartient à la sélection, tout le
  groupe se déplace.
- **Calques** : on appuie sur un nom et on glisse vers le haut ou le bas. Une ligne bleue
  horizontale montre la place d'arrivée.
- La grille défile toute seule quand on approche du bord pendant un glissement.
- Un simple clic ne déclenche jamais de glissement (seuil d'egui). Relâcher au point de
  départ ne change rien. Échap annule le glissement.

### 6.5 Clic droit

- **Sur une tête d'image** : ajouter, dupliquer, supprimer, déplacer à gauche, déplacer à
  droite. Si la tête n'est pas dans la sélection, elle devient d'abord l'image affichée et la
  seule sélectionnée. Si elle y est, le menu agit sur toute la sélection.
- **Sur un nom de calque** : ajouter, supprimer, monter, descendre, renommer. Le calque devient
  d'abord le calque en cours.
- Une action impossible est grisée, comme son icône.

## 7. Pelure d'oignon réglable (lot 9 b)

La pelure d'oignon montre en transparence les images voisines de l'image affichée, pour
dessiner le mouvement. Aujourd'hui, elle montre toujours une image avant (en bleu) et une
après (en orange).

- Le chevron à côté de l'icône ouvre une petite fenêtre volante. Elle contient deux valeurs :
  **Before** et **After**, chacune de 0 à 5, toutes deux à 1 par défaut (le comportement
  d'aujourd'hui). Un clic ailleurs la ferme.
- Le changement se voit tout de suite sur le dessin, sans bouton Appliquer : c'est un
  affichage, pas une modification du document.
- Plus une image est loin, plus sa teinte est pâle. Les couleurs ne changent pas : bleu avant,
  orange après. La pelure ne reboucle pas. Elle compare toujours l'image entière (tous les
  calques visibles), comme aujourd'hui ; quand plusieurs voisines touchent le même pixel, la
  plus proche l'emporte.
- Les deux valeurs sont enregistrées dans les préférences, comme l'interrupteur de la pelure
  (`preferences.rs`). Un fichier de préférences sans elles donne 1 et 1.
- La pelure reste absente du document et de tous les exports, comme aujourd'hui.

## 8. Durées en images par seconde (lot 9 b)

À côté du champ en ms, la même durée s'affiche en images par seconde : `1000 / ms`, sur trois
chiffres significatifs au plus, sans zéro inutile. Exemples : 100 ms donne « 10 fps », 80 ms
« 12.5 fps », 30 ms « 33.3 fps », 3000 ms « 0.333 fps », 1 ms « 1000 fps ». La largeur est
fixe : celle du texte le plus long possible. L'affichage est en lecture seule.

## 9. Rien ne bouge

Règle de Mickaël (2026-10-17) : aucun survol, aucun bouton, aucune animation, aucun changement
d'état ne déplace un autre élément ou le dessin, sauf un geste voulu. Pour la timeline :

- Toutes les icônes ont une taille fixe. Lecture et Pause partagent la même boîte.
- La barre tient sur une seule rangée dans la plus petite fenêtre (880 × 560). Elle ne passe
  jamais à la ligne.
- Le champ de renommage prend exactement la place du nom.
- Les têtes ont une largeur fixe, quelle que soit la durée : une durée plus longue que prévu
  est coupée, elle ne fait pas grandir la colonne.
- Le texte des images par seconde a une largeur fixe.
- Les éléments suivants ne déplacent rien : sélectionner plusieurs images, passer un bouton de
  grisé à actif, ouvrir la fenêtre de la pelure (elle flotte par-dessus), afficher la ligne
  d'insertion d'un glissement (dessinée par-dessus).
- Mouvements voulus, et seulement ceux-là. Ajouter ou supprimer une image décale les colonnes
  qui suivent. Ajouter ou supprimer un calque décale les lignes. Déplacer une image ou un
  calque les échange.

Chaque point a son test dans `crates/asciitect_app/tests/ui/steady.rs`, avec les aides
existantes (`change_moves`, `change_moves_in_every_frame`, `hover_moves_except`), et passe à la
taille habituelle comme à la plus petite.

## 10. Icônes

Elles sont dessinées par le code dans `crates/asciitect_app/src/icons.rs`, dans le style des
icônes existantes (trait de 1,5, monochrome, sans police d'icônes ni fichier image), et
s'inspirent de la maquette. Celles de la barre et de la tête des calques font 32 × 32 comme
celles des outils ; l'œil et le cadenas des lignes sont plus petits.

Les icônes à créer :
- **Lecture** : première image, image précédente, lecture, pause, image suivante, dernière
  image.
- **Affichage** : boucle, pelure d'oignon, chevron, horloge.
- **Images** : ajouter, dupliquer, corbeille (partagée avec le calque), déplacer à gauche,
  déplacer à droite.
- **Calques** : ajouter, monter, descendre, œil ouvert, œil barré, cadenas fermé, cadenas
  ouvert.

Le test `every_icon_draws_something` les couvre par `Icon::ALL`. Chaque icône a une bulle
d'aide : le nom de l'action. Une icône grisée dit en plus pourquoi, quand ce n'est pas évident
(« Layer is locked », « A drawing keeps at least one frame »).

## 11. Noms accessibles

Les tests et le tournage du site trouvent les éléments par leur nom
(`get_by_label`). Les icônes gardent le nom de l'action qu'elles remplacent quand c'est la même
(« Play » / « Pause », « Previous frame », « Next frame », « Loop playback », « Onion skin »,
« Add frame », « Duplicate frame », « Delete frame », « Move frame left », « Move frame
right », « Add layer », « Delete layer »). Les nouvelles prennent un nom du même genre
(« First frame », « Last frame », « Onion skin settings », « Move layer up », « Move layer
down »). Une tête d'image, une case, l'œil et le cadenas d'un calque ont chacun un nom unique,
qui dit de quelle image ou de quel calque il s'agit. Les tests et `film.rs` (scène `frames`)
suivent les nouveaux noms.

## 12. 1 000 images sans ramer (lot 9 b)

- La grille ne construit que les colonnes et les lignes visibles, plus une petite marge. Le
  coût d'une image de l'écran ne dépend pas du nombre total d'images.
- Savoir si une case est vide ne passe pas en revue tout le document à chaque image de
  l'écran. Le résultat est gardé et recalculé seulement pour les cases qui ont changé.
- Les autres coûts par image de l'écran qui parcourent toutes les images (la lecture fait la
  somme des durées) restent négligeables à 1 000 ; le constructeur le vérifie.
- **Critère vérifiable** : avec un document de 1 000 images et 10 calques, à la taille
  habituelle de la fenêtre, le nombre d'éléments construits par la grille reste celui d'une
  vue visible. Aller à la dernière image la montre. La lecture parcourt toutes les images.
  Ajouter, dupliquer, supprimer et déplacer restent instantanés.

## 13. Ce qui disparaît

Le titre « Timeline », les trois rangées de boutons de texte, « Rename layer » et « Apply
name », les cases à cocher « Visible » et « Locked », la case d'angle « Layers / Frames », le
texte « L1 · F1 » des cases, les têtes sur deux lignes « Frame N / N ms », et les constantes
de largeur qui allaient avec (`LONGEST_FRAME_CELLS`).

## 14. Aide (F1)

Les gestes cachés de la timeline sont listés dans la fenêtre d'aide, comme ceux du canevas
(`c2569b3`) : Maj + clic, double-clic pour renommer, glisser pour déplacer, clic droit.

## 15. Vérification sans Mickaël

Tout est rattaché à `verify.ps1` :
- **Cœur** (`crates/asciitect_core/tests/animation.rs`) : actions sur un groupe d'images
  (durée, dupliquer, supprimer, déplacer), une seule étape d'annulation chacune, tags
  préservés, au moins une image gardée ; changement de l'œil et du cadenas d'un calque qui
  n'est pas le calque en cours.
- **Interface** (`tests/ui/animation.rs`, `playback.rs`, `onion.rs`, `steady.rs`) : chaque
  icône fait son action ; Maj + clic ; double-clic pour renommer, Entrée et Échap ; clic
  droit ; glisser-déposer d'une image, d'un groupe et d'un calque ; défilement qui suit
  l'image affichée ; pelure réglée sur 2 avant et 3 après, visible sur le dessin ; le critère
  des 1 000 images (section 12) ; tous les points de la section 9.
- **Préférences** : les deux valeurs de la pelure font l'aller-retour, et un ancien fichier
  donne 1 et 1.
- **Icônes** : `every_icon_draws_something`.
- **Tournage** : la scène `frames` de `film.rs` tourne avec les nouveaux noms
  (`film_is_deterministic` doit passer).

À voir sur le PC Windows, car on ne peut pas le prouver par un test : l'allure générale, la
sensation de fluidité à 1 000 images, et le clic droit dans la version en ligne (Edge).

## 16. Laissé au constructeur

Tailles exactes en pixels, teintes et transparences, dessin précis des icônes (dans l'esprit
de la maquette), découpage en composants, façon de synchroniser les défilements, structure du
cache des cases vides, noms des fonctions de `Session` pour les actions sur un groupe, façon
de compter les éléments construits dans le test des 1 000 images.

## 17. Décisions prises par moi, à réviser si besoin

| Choix | Raison | Pour annuler |
|---|---|---|
| L'œil et le cadenas ne changent pas le calque en cours | C'est ce que fait Aseprite. Changer de calque en cachant un autre calque surprend | Revenir à `set_layer` avant `update_layer` |
| La sélection d'images est d'un seul tenant, par Maj + clic (pas de Ctrl + clic) | Une durée commune ou un déplacement de bloc n'ont de sens que sur des images qui se suivent | Ajouter Ctrl + clic plus tard |
| Maj + clic garde un point de départ fixe | C'est l'usage d'Aseprite et des explorateurs de fichiers ; on corrige une sélection sans la recommencer | Faire du point de départ l'image affichée |
| La copie d'un groupe va juste après lui | Même règle qu'une image seule, qui se duplique juste après elle | Changer l'indice d'insertion |
| Pelure de 0 à 5 images de chaque côté, enregistrée dans les préférences | Au-delà de 5, on ne lit plus rien. C'est un réglage de la personne, pas du dessin, comme l'interrupteur | Changer la borne, ou passer le réglage au fichier |
| Petites étiquettes « Frames » et « Layers » gardées | Elles disent tout de suite à quoi s'appliquent deux groupes d'icônes semblables | Les retirer, les bulles d'aide restent |
| Bulles d'aide en anglais | Toute l'interface est en anglais en attendant le lot de traduction | Elles passeront par les clés de traduction |
| Pas de clic droit sur une case de la grille | Le menu d'Aseprite y met des actions qui ne sont pas en v1 (cases liées) | L'ajouter avec ces actions |

## 18. Suites, hors de ce lot

- Refaire le tournage de la vitrine (`packaging/site/film.ps1`) : `frames.gif` montre
  l'ancienne timeline. C'est une publication, Mickaël décide quand.
- Raccourcis clavier de la timeline, avec le lot 5 d.
