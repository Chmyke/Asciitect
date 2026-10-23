# R3b : sélection libre (variantes, lasso, baguette magique)

Date : 2026-10-23. Lot R3b de la spec `2026-10-23-r3-outils-design.md` (décision 1 : variantes
d'outils ; décision 2 : cinq petits lots). Maquette : `docs/maquettes/r3b/maquette-r3b.png` (page
`index.html` à côté), montrée à Mickaël.

## Constat (mesuré le 2026-10-23 sur `main` `7f150c2`, fenêtre 880x560)

- Bouton Select de y = 313 à y = 345 (8e des 10 outils, colonne de 16 à 48 pt).
- Ligne des réglages en 2 rangées : Pinceau et Writes (fin à x = 570), puis Fill, Filled, Mirror
  (fin à x = 579) ; le dessin va de x = 225 à x = 592, 98 pt de haut. Il reste 22 pt au bout de la
  1re rangée, 13 pt au bout de la 2e : un groupe de réglages en plus ouvre une 3e rangée et le
  dessin tombe vers 55 pt.
- La sélection est un rectangle (`Option<CellRect>` dans `Session`) ; le déplacement, la copie, la
  coupe, l'effacement, le retournement et la rotation travaillent sur ce rectangle. Le remplissage
  compare les cases selon les interrupteurs Writes (`flood_cells`, `matching_cells`, `Mask`), en
  « Local » (cases qui se touchent) ou « All » (partout dans l'image).
- Les outils de dessin ne sont pas bornés par la sélection.

## Décisions de Mickaël (2026-10-23, questions à choix, A1 chaque fois)

1. **Combiner** : Maj pendant le geste **ajoute** à la sélection, Alt **retire** ; sans touche, la
   nouvelle sélection remplace l'ancienne. Vaut pour les trois variantes.
2. **Baguette** : elle prend **les cases que le remplissage peindrait** au même endroit : Writes dit
   ce qui est comparé, Local / All si les cases doivent se toucher. Aucun réglage ne s'ajoute.
3. **Lasso à main levée** : on glisse autour, le tracé se ferme au lâcher.

## Ce qui se voit

### Le bouton à variantes

- Le bouton Select montre l'icône de la variante choisie (rectangle en pointillé, lasso, baguette)
  et un petit triangle dans un coin, marque d'un bouton à variantes.
- Un clic sur Select **déjà choisi** ouvre un menu sous le pointeur, à droite de la colonne :
  « Rectangle selection · M », « Lasso · Q », « Magic wand · W », la variante choisie en surbrillance.
  Un choix ferme le menu et choisit l'outil ; Échap ou un clic dehors le ferme sans rien changer
  (Échap ne désélectionne pas, comme le menu du pinceau).
- Un clic sur Select quand un autre outil est choisi choisit Select avec sa variante courante, sans
  ouvrir le menu.
- Touches : **M** rectangle, **Q** lasso, **W** baguette ; chacune choisit Select et sa variante.
  Elles apparaissent dans l'aide des raccourcis (et sa recherche).
- L'infobulle du bouton donne le nom et la touche de la variante courante, puis « Click again for
  Lasso and Magic wand » (selon la variante), puis la ligne du clic droit (inchangée : Select ne
  peut pas être l'outil du clic droit).
- La variante n'est pas enregistrée : au lancement, Select est en rectangle.

### Les trois variantes

- **Rectangle** : comme aujourd'hui.
- **Lasso** : on glisse ; le tracé suivi par le pointeur s'affiche (cases traversées entourées en
  pointillé bleu). Au lâcher, sont prises les cases traversées par le tracé et celles qu'il entoure,
  le tracé étant fermé par un trait droit vers le départ ; une boucle qui se croise prend tout ce
  qu'elle entoure. Un clic sans glisser prend la case cliquée.
- **Baguette** : au clic, prend les cases que Fill peindrait depuis la case cliquée, avec les mêmes
  interrupteurs Writes et Local / All. Glisser ne change rien. Un clic hors du dessin ne prend rien
  (et, sans touche, efface la sélection, comme un clic du rectangle).
- Quand la baguette est la variante de Select et que Select est l'outil du clic gauche, les groupes
  Writes et Fill s'allument dans la ligne des réglages ; « Frames » reste grisé avec son infobulle
  (une sélection vaut pour une image). L'infobulle de Fill grisé cite aussi la baguette. Rien ne
  bouge dans la ligne.

### Ajouter et retirer

- Maj ou Alt est lu **au moment de l'appui**. Maj : la forme obtenue s'ajoute à la sélection. Alt :
  elle s'en retire. Sans touche : elle remplace.
- Avec Maj ou Alt, un appui dans la sélection commence une nouvelle forme au lieu de déplacer.
- Une sélection vidée par un retrait disparaît.
- Pendant le geste, le contour montre déjà le résultat (ancienne sélection combinée avec la forme en
  cours) pour le rectangle ; pour le lasso, le tracé s'affiche par-dessus le contour de l'ancienne
  sélection.
- Maj garde son rôle pour Rectangle et Ellipse (carré, cercle) : il ne concerne que Select.

### Une sélection de n'importe quelle forme

- Le contour bleu (1 pt, comme aujourd'hui) suit les bords des cases choisies, trous compris ; un
  rectangle se dessine comme aujourd'hui.
- Appuyer dans une case choisie (sans Maj ni Alt) déplace la sélection, quelle que soit la variante.
- Déplacer (souris, flèches), copier, couper, effacer, retourner, pivoter : seules les cases
  choisies sont prises ; les autres ne bougent pas et restent telles quelles sous la sélection
  flottante. La forme suit le retournement et la rotation.
- Le presse-papiers garde la forme : coller une copie faite au lasso montre le même contour.
  Copier en texte écrit des espaces pour les cases hors de la forme.
- Coller, « Select all », Échap, l'annulation et le rétablissement gardent leur comportement :
  annuler une modification ramène la sélection qu'elle avait notée, de n'importe quelle forme.

## Règles

- Le cœur (`asciitect_core`) porte un type de sélection en forme libre : un rectangle englobant
  serré et un bit par case, avec appartenance, union, différence, parcours des cases, translation et
  rotation. Il remplace `Option<CellRect>` dans `Session`, l'historique (`Selections`) et la sélection
  flottante (source et forme du presse-papiers). Un rectangle n'est qu'un cas de ce type.
- Les trois variantes sont un réglage de l'outil Select (`Tool` ne change pas) : le clic droit, les
  gestes, le déplacement restent ceux de Select.
- La baguette réutilise `flood_cells` et `matching_cells` avec le masque et le réglage Local / All
  du remplissage : une seule règle, testée une fois.
- Le lasso ne garde que des cases (le pointeur arrive en cases) : cases traversées entre deux points
  successifs (`line_cells`), puis remplissage de l'intérieur par la règle « non nul » sur le polygone
  des centres de cases.
- Le contour se calcule une fois par changement de sélection (compteur de révision), en segments
  fusionnés (un rectangle donne 4 segments), et ne se peint que dans la partie visible. Une sélection
  de toute une image de 50 millions de cases reste utilisable : le calcul est en temps linéaire et
  n'est pas refait à chaque image.
- Texte : clés et anglais dans `asciitect_text` (la seule langue de la table aujourd'hui) ; aucun
  tiret long.

## Hors du lot

- Borner le dessin à la sélection (peindre seulement dedans) : à proposer plus tard.
- Lasso polygonal (par clics), tolérance de la baguette, intersection de sélections.
- Boîte, dégradé, grandes lettres (R3c à R3e) : ce lot pose seulement le mécanisme des variantes
  qu'ils réutiliseront.
- Compter les cases choisies dans la barre d'état (montré par la maquette, non demandé ; écarté pour
  garder le lot petit).

## Vérification sans moi

- Cœur : tests du type de sélection (union, différence, trous, translation, rotation, contour en
  segments fusionnés, sélection vide) ; lasso (boucle, boucle croisée, clic seul, tracé hors du
  dessin) ; baguette (Local, All, chaque interrupteur Writes, clic hors du dessin) ; Maj et Alt pour
  les trois variantes ; déplacer, copier, coller, couper, effacer, retourner, pivoter une forme non
  rectangulaire (les cases hors forme intactes) ; annuler et rétablir ramènent la forme ; contour
  d'une sélection de 50 millions de cases calculé en temps borné (mesure notée dans l'État).
- UI (kittest) : clic sur Select choisi ouvre le menu, choix, Échap, clic dehors ; Q et W ; icône
  et infobulle selon la variante ; groupes Writes et Fill allumés pour la baguette, rien ne bouge
  (`steady.rs`) ; Maj et Alt lus depuis les modificateurs d'egui ; contour peint en escalier ;
  bouton entier à 880x560 (test de R3a).
- Banc Edge : Q, un lasso tiré, Alt-glisser retire, puis une touche arrive encore au dessin (le
  navigateur ne prend pas la main sur Alt).
- `verify.ps1` : PASS, taille du wasm et marge notées dans l'État.

## Laissé au constructeur

Le nom des types et des fonctions, la forme exacte de l'icône du lasso et de la baguette (dans le
style de `icons.rs`), le coin du triangle (il ne doit pas cacher le badge du clic droit, utile pour
Rectangle en R3c), la place exacte du menu tant qu'il ne sort pas de la fenêtre à 880x560.
