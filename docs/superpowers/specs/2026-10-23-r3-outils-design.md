# R3 : outils (lasso, baguette, boîte, dégradé, grandes lettres)

Date : 2026-10-23. Feuille de route : `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`
(lot R3). Source : points 8, 9, 11 et 12 de
`research_notes/Audit concurrentiel éditeurs ASCII/ascii_motion.md`. Maquette :
`docs/maquettes/r3/maquette-r3.png` (page `index.html` à côté).

## Constat (mesuré le 2026-10-23 sur `main` `455b5de`)

- **Colonne des outils coupée** : à 880x560, la colonne s'arrête au-dessus de la timeline (de
  y = 47 à y = 319, environ 272 pt). Elle n'a la place que de 7 boutons de 32 pt (écart 6) sur 10 :
  Select est rogné, Text et Reference sont invisibles. À 1280x800 tout tient, avec la place de 3
  boutons de plus. Le seul test de hauteur (`tests/ui/layout.rs`, bas du dernier outil sous 560)
  date d'avant la timeline et ne voit pas le rognage.
- **Version web** : `packaging/build-web.ps1` refuse un wasm au-delà de 8 Mio ; le build release
  fait 8 182 842 octets (205 766 de marge, 2,5 %). Il pesait 6,14 Mo le 2026-10-17 : la conversion
  d'image surtout, puis R0 à R2, ont ajouté environ 2 Mo de code maison (aucune nouvelle dépendance
  dans le wasm).

## Décisions de Mickaël (2026-10-23, questions à choix, A1 chaque fois)

1. **Colonne pleine hauteur et variantes.** La colonne des outils descend jusqu'à la barre d'état,
   la timeline commence à sa droite (48 pt plus étroite) : 12 boutons à 880x560. Les nouveaux
   outils sont des **variantes** d'un outil existant : lasso et baguette dans Select, boîte dans
   Rectangle, grandes lettres dans Texte. Seul le dégradé a son propre bouton. Un petit triangle
   marque un bouton à variantes ; un clic sur l'outil déjà choisi ouvre ses variantes ; le clic
   droit garde son rôle (outil du clic droit).
2. **Cinq petits lots**, chacun cadré (questions sur son détail), vérifié et fusionné à part :
   - **R3a** placement : colonne pleine hauteur, limite web ;
   - **R3b** sélection libre : mécanisme des variantes, lasso, baguette magique ;
   - **R3c** boîte à jonctions ;
   - **R3d** dégradé tramé sur la densité de la police ;
   - **R3e** grandes lettres FIGlet, licences triées.
   L'épaisseur des lignes, rectangles et ellipses, écartée de R2, est à proposer au cadrage de R3c.
3. **Limite web relevée à 12 Mio.** Le visiteur télécharge le fichier compressé (environ 2 Mio) ;
   la limite reste une alarme, et chaque lot note la taille et la marge dans son État.

## R3a : placement

### Ce qui se voit

- La colonne des outils va du bas de la barre du haut au haut de la barre d'état, dans toutes les
  fenêtres. La timeline et son bloc (calques, images, boutons de lecture) commencent à droite de la
  colonne ; elle perd la largeur de la colonne (48 pt).
- À 880x560, les 10 boutons sont entiers et visibles, avec la place d'au moins 2 de plus.
- Rien d'autre ne change de place : barre du haut, ligne des réglages, dessin, panneaux de droite
  gardent leurs positions et tailles (le dessin garde ses 98 pt de haut à 880x560).

### Règles

- Ordre des panneaux d'egui à revoir dans `crates/asciitect_app/src/layout.rs` : le panneau gauche
  des outils est posé avant le panneau du bas (timeline), après la barre d'état.
- Si un jour la colonne n'a plus la place de tous ses boutons, rien n'est rogné en silence : un
  test l'interdit (voir la vérification). Pas de défilement à prévoir dans ce lot.
- `packaging/build-web.ps1` : limite à 12 Mio (12 582 912 octets) ; le script affiche la taille et
  la marge à chaque fabrication.

### Hors du lot

Les variantes et leur menu (R3b), tout nouvel outil, la timeline elle-même (contenu, hauteur).

### Vérification sans moi

- Test UI à 880x560, à 1280x800 et à une taille intermédiaire : chaque bouton d'outil est entier
  dans la fenêtre et ne touche ni la timeline, ni la barre d'état ; la hauteur libre de la colonne
  à 880x560 accueille au moins 12 boutons (garde pour R3b à R3e).
- Tests existants de la timeline (largeurs, clics, glisser-déposer) et `steady.rs` verts, recalés
  sur le décalage de 48 pt là où ils visent des coordonnées.
- Banc Edge : coordonnées de clic de la timeline (`packaging/web-bench`) recalées ; vert.
- `verify.ps1` : PASS, taille du wasm et marge notées.

### Laissé au constructeur

La façon exacte de poser les panneaux dans egui 0.36 (`egui::Panel`), du moment que les mesures
ci-dessus tiennent ; la forme du message de taille dans `build-web.ps1`.
