# Ascii-Motion : étude complète et ce qu'Asciitect peut reprendre

Date : 2026-10-22. Version étudiée : Ascii-Motion 2.2.9 (dépôt public MIT `CameronFoxly/Ascii-Motion`)
et son serveur MCP (`CameronFoxly/ascii-motion-mcp`), plus l'application en ligne
`https://ascii-motion.app`.

- Code cloné hors du dépôt : `C:\Users\micka\Desktop\Veille-Ascii-Motion\app` et `...\mcp`.
- Captures (1600 × 1000) : `C:\Users\micka\Desktop\Veille-Ascii-Motion\captures\`.
- Non lu : les sous-modules propriétaires `packages/premium` (comptes, cloud, galerie, paiement) et
  `packages/web` (site marketing). Ce qui les concerne est déduit des appels et des docs.

**Axe retenu pour juger chaque point** (`CLAUDE.md`, point 10, 2026-10-22) : « l'Aseprite du texte,
où la police est la matière » ; image par image, glyphes retouchés en direct, GIF exact, bureau sans
compte. Ascii-Motion suit le modèle d'After Effects (images clés, effets, shaders, export en code).
« ASCII-13 » n'a été retrouvé nulle part sous ce nom : c'est ce point 10 qui sert d'étalon ici.

Légende de l'angle :
- **Sert notre différence** : renforce « la police est la matière » ou le GIF exact.
- **Attendu** : neutre ; tout éditeur sérieux l'a (Aseprite compris), son absence nous coûte.
- **Rapproche du clone** : c'est leur signature ; le reprendre nous rend comparables sur leur terrain.

Effort : **S** (un à deux jours), **M** (un petit lot), **L** (un lot entier), **XL** (plusieurs lots).

**Correction du même jour** : la colonne « Nous » a d'abord été relevée sur la branche
`lot5-sites`, en retard de 281 commits. Relevé refait sur `main` (`abee33b`, 0.1.3) : les masques
glyphe, couleur, fond, le clic droit à outil propre, le remplissage « partout » et « toutes les
images », l'ellipse, les formes pleines, la symétrie, retourner et pivoter une sélection, le collage
d'ASCII venu d'ailleurs, le pas carré, l'image de référence et la conversion d'image (atelier) sont
**déjà livrés**. Les points ci-dessous en tiennent compte.

**Décisions de Mickaël du 2026-10-22, après lecture** : tout reprendre, sauf les comptes, le cloud
et la galerie, et sauf la plume de Bézier. Les exports en code restent. Shaders : un interrupteur
« aperçu du GIF » (A3). Images clés : le **modèle complet** (A3), blocs de dessin étirables dans le
temps ; cela revient sur « image par image » du point 10. Ordre : `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`.

---

## 1. Ce qu'ils sont, en bref

**Fonctions** : 17 outils (pinceau à forme réglable, gomme, plume de Bézier, texte en zone,
remplissage, dégradé tramé, rectangle, ellipse, boîte ASCII à jonctions automatiques, texte FIGlet
avec ~280 polices, sélection rectangle, lasso, baguette magique, pipette, retourner H et V,
transformation de calque). Interrupteurs « Affects » (glyphe, couleur, fond) communs à tous les
outils. Timeline à calques (opacité, solo, groupes) et blocs de contenu étirables ; 7 propriétés
animables par images clés avec courbes (position, échelle, rotation, ancre). 8 effets par case
(niveaux, teinte, remappage de couleurs ou de caractères, dispersion, traînées, vague, tremblement),
6 générateurs (ondes, bruit, particules, pluie, pluie « Matrix », texte animé), 5 shaders WebGL
(flou, bloom, aberration chromatique, pixellisation, distorsion d'écran). Tout effet, shader et
générateur est animable dans la timeline. Import d'image et de vidéo vers ASCII. Exports : PNG, JPG,
SVG, suite d'images, MP4, WebM, HTML, React, Ink, OpenTUI, Bubbletea, ANSI, JSON, texte, projet.
Comptes et cloud (3 projets gratuits, 5 calques gratuits), galerie communautaire avec remix.

**Leurs manques, qui sont nos arguments** :
- **Aucun export GIF** (le mot existe dans le code, aucune bibliothèque derrière).
- **Aucun import de police ni retouche de glyphe** : 14 polices figées, en ajouter une demande de
  modifier le code.
- Canevas plafonné à 200 × 100 cases (le nôtre : 1 024).
- Historique limité à 50 actions.
- Pas de bureau ; le calque gratuit est bridé à 5.

**Architecture** (React 19, TypeScript, Zustand, WebGL2, Supabase) :
- Bon : trois registres de greffons (effets, shaders, générateurs) décrits par des paramètres
  déclaratifs (min, max, pas, « visible si ») ; l'interface et l'animation en sont tirées toutes
  seules. Un seul système d'images clés pour tout. Format `.asciimtn` versionné avec migrations
  testées. Contrat MCP généré et vérifié en CI. Le code privé est remplacé par une souche à la
  compilation, l'application libre tourne sans lui.
- Faible : deux magasins géants (4 360 et 1 407 lignes), ancienne et nouvelle API qui coexistent,
  fichiers `_backup` et `_new` laissés dans le dépôt, annulation par un `switch` d'environ 70 cas,
  tests étroits, aucun test de bout en bout. Le projet se dit lui-même largement « vibe-codé ».

---

## 2. La liste, par priorité

### Priorité 1 : petits gains d'ergonomie, sans risque pour l'angle

#### 1. Couleurs du glyphe et du fond en une seule icône
- **Eux** : deux carrés superposés à la Photoshop (glyphe devant, fond derrière, fond « transparent »
  hachuré), une flèche d'échange et un bouton de remise à zéro (capture `10-ecran-principal.png`).
- **Nous** : deux lignes séparées, « Glyph » et « Background » (`colors.rs`, `well_row`), plus un
  aperçu du pinceau de 48 pt ; la touche X échange déjà.
- **Proposition** : fusionner en une icône à deux carrés superposés, clic sur l'un ou l'autre pour
  le modifier, flèche d'échange et remise à zéro à côté (le bouton d'échange `Icon::Swap` existe
  déjà). Mieux qu'eux, et dans notre angle :
  dessiner le glyphe courant **dans** le carré avant, avec sa vraie couleur sur le vrai fond, pour
  que l'icône soit l'aperçu du pinceau (une seule pièce au lieu de trois). Respecter « rien ne
  bouge » (taille fixe).
- **Effort** : S. **Angle** : attendu (convention Aseprite et Photoshop).

#### 2. Bouton du caractère cliquable et glyphes rangés par catégories
- **Eux** : un grand bouton qui montre le caractère courant ; un clic ouvre une fenêtre à 8
  catégories (texte, ponctuation, maths, lignes, blocs, flèches, géométrie, divers) et un champ
  « caractère personnalisé » (capture `20-picker-caractere.png`). Plus des « palettes de
  caractères » courtes qu'on fait défiler avec Ctrl+[ et ] (capture `21-palette-caracteres.png`).
- **Nous** : une seule grille de tous les glyphes de la police, sans catégorie ni recherche
  (`glyphs.rs`).
- **Proposition** : catégories **calculées depuis la police du document** (blocs Unicode des
  glyphes qu'elle contient vraiment), donc jamais de case vide ni de glyphe absent, et un onglet
  « Récents ». Le bouton du caractère ouvre la grille ; un double-clic sur un glyphe ouvre sa
  retouche dans l'éditeur de glyphes. Ce dernier geste est ce qu'ils ne peuvent pas offrir.
  Ctrl+[ et ] pour passer au glyphe voisin de la catégorie, en option.
- **Effort** : M. **Angle** : attendu pour le rangement ; **sert notre différence** par le lien
  vers la retouche du glyphe.

#### 3. Taille du canevas lisible en cases ou en pixels, avec + et -
- **Eux** : deux champs (largeur, hauteur) toujours visibles dans la barre, un + et un - sur chacun,
  un bouton qui bascule l'unité entre « char » et « px » (capture `35-taille-px.png`) ; 5 tailles
  toutes prêtes ; ancrage à 9 points.
- **Nous** : un bouton « 80 × 25 » qui ouvre un volet Columns et Rows, plus 8 poignées à glisser
  (`resize.rs`). En cases seulement.
- **Proposition** : garder les cases comme unité de travail, ajouter + et - à côté de chaque
  nombre, et afficher la taille en pixels **en lecture seule** à côté (« 640 × 400 px »), calculée
  depuis la police et le pas du dessin : c'est la taille exacte du GIF, notre promesse. **Attention** :
  l'ergonomie du 2026-10-03 a écarté la saisie en pixels ; cette proposition ne la rouvre pas (on
  lit les pixels, on ne les saisit pas). Si tu veux la saisie en pixels, c'est une décision à
  reprendre.
- **Effort** : S. **Angle** : attendu ; la lecture en pixels **sert le GIF exact**.

#### 4. Forme et taille du pinceau
- **Eux** : taille de 1 à 20 (curseur, + et -, touches [ et ]), quatre formes (rond, carré, ligne
  horizontale, ligne verticale), rond corrigé selon la proportion des cases, aperçu au survol
  (capture `33-forme-pinceau.png`). Gomme réglée à part.
- **Nous** : rien, le crayon écrit une case à la fois (`session.rs`, `Brush`).
- **Proposition** : la même chose, la correction du rond suivant le **pas du dessin** (natif ou
  carré, point 8a), et la taille de la gomme réglée à part. Le pinceau doit composer avec ce qui
  existe déjà : masques, symétrie, clic droit.
- **Effort** : M. **Angle** : attendu (Aseprite l'a, on nous le reprochera).

#### 5. Fenêtre d'accueil avec « Don't show again »
- **Eux** : une fenêtre à onglets (accueil, dessiner, convertir, animer, générer, exporter, cloud,
  communauté, code libre), un bouton principal « Start Creating », une case « Don't show again »
  gardée dans le navigateur, réaffichée à chaque nouvelle version majeure (capture
  `01-accueil-dialogue.png` et `02` à `07`).
- **Nous** : rien ; F1 ouvre les raccourcis et les crédits.
- **Proposition** : trois ou quatre cartes courtes, chacune avec une petite animation faite dans
  Asciitect : dessiner, animer, **retoucher un glyphe pendant que l'animation tourne** (notre démo
  phare), exporter en GIF. Bouton « Open the sample » qui ouvre un dessin d'exemple. Même fenêtre en
  ligne et au bureau, case « Don't show again » (réglage local au bureau, stockage du navigateur en
  ligne), rouvrable depuis l'aide. Textes en clés traduites (point 6 de `CLAUDE.md`).
- **Effort** : S à M (M si les animations sont faites pour l'occasion). **Angle** : **sert notre
  différence** si la démo phare y est.

### Priorité 2 : sert directement notre différence

#### 6. Connexion MCP (piloter Asciitect depuis Claude ou un autre assistant)
- **Eux** : un programme Node séparé, parlé en stdio par l'assistant. Sans l'application, il édite
  un projet en mémoire ; avec `--live`, il ouvre un WebSocket local (`127.0.0.1:9876`, jeton à
  coller dans l'application, une seule fenêtre propriétaire) et c'est l'application qui fait foi.
  Environ 106 opérations générées depuis un contrat unique, dont un hachage est vérifié à la
  connexion et en CI ; chaque écriture porte la révision attendue (refus en cas d'écart) ; lots
  atomiques de 100 opérations au plus, annulés en une fois ; les gros résultats deviennent des
  fichiers lus par pages. Pas de test de bout en bout avec la vraie application.
- **Nous** : une ligne de commande (`asciitect_cli` : `check`, `render`, `export-gif`,
  `export-text`, `import-font`). Aucun MCP, les scripts étaient « hors v1 ».
- **Proposition** : en deux marches.
  1. **Sans fenêtre** : un exécutable `asciitect-mcp` (stdio) qui ouvre et écrit des fichiers
     `.asciitect` à travers `asciitect_core`, avec une quinzaine d'outils : résumé du document,
     lire et écrire des cases, remplir, placer du texte, calques, images et durées, annuler et
     refaire, lot atomique, export PNG et GIF, aperçu en image. **Et nos outils à nous** : lire et
     retoucher les pixels d'un glyphe, importer une police TTF. « L'assistant retouche la police »
     est impossible chez eux.
  2. **En direct** avec l'application de bureau (socket locale à jeton, révision attendue), puis
     la version web par un petit pont local, comme eux.
  Les opérations du MCP doivent être les mêmes commandes que l'interface (une seule source), avec un
  test qui vérifie la parité.
- **Effort** : L pour la marche 1, L de plus pour le direct. **Angle** : attendu pour le dessin ;
  **sert notre différence** par les outils de police.

#### 7. Exports supplémentaires, choisis pour notre angle
- **Eux** : image (PNG, JPG, SVG avec texte en contours), suite d'images, MP4 et WebM, HTML,
  composants React, Ink, OpenTUI et Bubbletea, ANSI, JSON, texte, projet (capture
  `31-menu-export.png`). Pas de GIF.
- **Nous** : PNG, GIF exact, texte d'une image (`dialogs.rs`, `ExportFormat`).
- **Proposition**, du plus utile au moins utile :
  - **Suite de PNG et feuille de sprites** (avec un JSON des durées, comme Aseprite) : le public
    des jeux vidéo en a besoin. Effort S. Attendu.
  - **SVG fidèle à la police** : chaque glyphe bitmap devient des carrés vectoriels, donc la police
    retouchée est conservée à n'importe quelle taille. Effort M. **Sert notre différence.**
  - **ANSI et HTML** : utiles aux gens du terminal, mais ils perdent notre police (le terminal
    choisit la sienne). La spec les met hors v1. Effort M. Rapproche du clone.
  - **MP4 et WebM** : hors v1 par ta décision du 2026-10-22, à garder ainsi.
  - **Composants de code (React, Ink…)** : leur public de développeurs, pas le nôtre. À écarter.
- **Angle** : voir chaque ligne.

#### 8. Dégradé tramé, calculé sur la densité des glyphes de la police
- **Eux** : outil dégradé linéaire ou radial, qui peut faire varier séparément le caractère, la
  couleur et le fond, avec trame de Bayer ou bruit et un nombre de paliers.
- **Nous** : rien.
- **Proposition** : le même outil, mais l'échelle des caractères est **mesurée sur les masques de la
  police du document** (noirceur réelle de chaque glyphe), comme le prévoit déjà la conversion
  d'image. Une police retouchée change le dégradé. Partage son calcul avec la conversion (8b).
- **Effort** : M (S si fait après la conversion). **Angle** : **sert notre différence.**

#### 9. Boîte ASCII à jonctions automatiques
- **Eux** : un outil qui trace des cadres et des tableaux en traits simples, doubles, épais,
  arrondis ou ASCII, et raccorde tout seul les croisements (┼, ├, ╦…).
- **Nous** : un rectangle de contour avec un seul glyphe.
- **Proposition** : le même outil, limité aux styles dont **la police du document** a tous les
  glyphes (les autres grisés avec la raison), relié à l'affichage « glyphe absent » décidé le
  2026-10-22.
- **Effort** : M. **Angle** : attendu chez les amateurs d'ASCII ; le lien à la police en fait un
  outil à nous.

#### 10. Titre animé de l'application et du site
- **Eux** : vérifié dans le code, le logo « ASCII MOTION » est **une animation ASCII faite avec leur
  propre outil**, exportée en composant React et rejouée au chargement et au survol
  (`AsciiMotionLogo.tsx`) ; la fenêtre d'accueil montre aussi un grand titre en blocs violet et
  turquoise. L'effet « métallique » que tu as vu est ce reflet qui passe ; je n'ai pas trouvé
  d'autre effet de métal dans le code libre (le site marketing est dans un module privé).
- **Nous** : en ligne, un bandeau fixe « Asciitect ONLINE » ; sur la vitrine, un titre en glyphes
  de la police.
- **Proposition** : un titre animé **fait dans Asciitect, avec notre police**, exporté en GIF, joué
  au chargement et au survol, en ligne, sur la vitrine et dans la fenêtre d'accueil (point 5). Un
  reflet qui passe sur les lettres reste possible, en glyphes, selon la règle « art en glyphes ».
- **Effort** : S. **Angle** : **sert notre différence** (c'est la preuve par l'exemple).

### Priorité 3 : confort attendu, à placer quand un lot s'y prête

#### 11. Lasso et baguette magique
- **Eux** : sélection libre et sélection des cases semblables (selon glyphe, couleur, fond).
- **Nous** : sélection rectangulaire (retourner, pivoter et coller sont faits).
- **Proposition** : les deux, la baguette réglée par les masques du lot 7a.
- **Effort** : M. **Angle** : attendu.

#### 12. Texte en grandes lettres (FIGlet)
- **Eux** : ~280 polices FIGlet en 17 catégories, aperçu déplaçable.
- **Nous** : un outil Texte case par case.
- **Proposition** : une sélection de polices FIGlet libres, avec un tri par licence avant de les
  livrer (les licences FIGlet varient). Variante plus à nous, plus tard : agrandir un texte en
  dessinant chaque pixel des glyphes de **notre** police avec un glyphe choisi.
- **Effort** : M. **Angle** : attendu ; la variante sert notre différence.

#### 13. Filtres appliqués à l'image (teinte, niveaux, remplacer un glyphe partout)
- **Eux** : 8 effets non destructifs, animables, dans la timeline.
- **Nous** : rien ; « remplacer partout » est prévu dans le remplissage du lot 7a.
- **Proposition** : à la manière d'Aseprite, des **filtres appliqués** (destructifs, annulables) à
  la sélection, à l'image ou à toutes les images : teinte et saturation, remplacer une couleur,
  remplacer un glyphe. Les effets vivants dans la timeline viennent avec les images clés (17).
  « Remplacer partout » existe déjà dans le remplissage (`FillMode`).
- **Effort** : M. **Angle** : attendu.

#### 14. Thème clair et thème sombre
- **Eux** : un bouton soleil ou lune dans la barre du haut, choix gardé (capture
  `40-theme-clair.png`). En clair, seul l'habillage change : le dessin garde son fond noir.
- **Nous** : sombre seulement, écrit tel quel dans la spec principale (section 7) ; palette reprise
  de Sortypix.
- **Proposition** : possible, mais c'est revenir sur une décision de la spec, et chaque élément
  dessiné à la main (timeline, grille, poignées) doit recevoir ses deux jeux de couleurs, avec un
  contrôle de contraste automatique. Plus tard, et le fond du **dessin** reste celui du document.
- **Effort** : M à L. **Angle** : attendu, faible valeur pour notre public (les éditeurs de pixel
  art sont sombres).

#### 15. Recherche dans la liste des raccourcis
- **Eux** : fenêtre des raccourcis avec un champ de recherche.
- **Nous** : F1 sans recherche ; raccourcis déjà modifiables.
- **Proposition** : ajouter le champ.
- **Effort** : S. **Angle** : attendu.

### Priorité 4 : à décider en connaissance de cause (gros, et proche de leur signature)

#### 16. Shaders (bloom, distorsion d'écran) et leur animation
- **Eux** : 5 shaders WebGL appliqués après le rendu, chacun réglable et animable : bloom
  (intensité, rayon, seuil, mode de fusion, couleur), distorsion (tonneau, coussinet, vague),
  aberration chromatique, flou, pixellisation (captures `51` et `52`). Pas de lignes de balayage ni
  de vignette, malgré l'allure « CRT ».
- **Nous** : rendu sur le processeur, déterministe, au pixel près ; c'est ce qui rend le GIF
  exact.
- **Le vrai problème** : un bloom crée des milliers de teintes ; un GIF n'en a que 256 par image.
  Soit le GIF ne ressemble plus à l'aperçu (on casse notre promesse), soit l'aperçu montre déjà le
  résultat réduit à 256 couleurs (honnête, mais moins joli que chez eux). Les animer suppose en plus
  le système d'images clés du point 17.
- **Proposition** : si tu le veux, une **finition d'export fixe** (pas animée) : lueur et écran
  courbe avec lignes de balayage, calculées sur le processeur, identiques à l'aperçu, la palette du
  GIF calculée sur le résultat et un avertissement si la réduction se voit. C'est notre manière de
  le faire, sans entrer dans leur modèle.
- **Effort** : L (finition fixe), XL (animable). **Angle** : **rapproche du clone** ; c'est le cœur
  de leur positionnement « After Effects ».

#### 17. Timeline qui anime effets et shaders par images clés
- **Eux** : chaque calque, effet, shader et générateur a des pistes d'images clés avec courbes
  d'accélération ; c'est leur modèle de base.
- **Nous** : image par image, chaque image est un dessin complet (modèle d'Aseprite).
- **Proposition** : ne pas le faire en v1 : c'est exactement ce qui les distingue de nous, et ta
  décision du 2026-10-22 nous place sur l'image par image. Ce qui va dans notre sens à la place : les
  images intermédiaires entre deux dessins par glyphes de forme voisine (point 7b, déjà décidé
  après la première version publique).
- **Effort** : XL. **Angle** : **rapproche du clone.**

#### 18. Générateurs procéduraux (pluie, « Matrix », particules, ondes)
- **Eux** : 6 calques qui se dessinent tout seuls, réglables et animables.
- **Nous** : rien.
- **Proposition** : à écarter en v1. Si un jour, en « pinceaux animés » qui écrivent de vraies
  images dans la timeline (donc modifiables à la main), pas en calques vivants.
- **Effort** : L. **Angle** : **rapproche du clone.**

#### 19. Calques : opacité et solo
- **Eux** : opacité de 0 à 100, solo, groupes.
- **Nous** : visible et verrouillé ; l'opacité est hors v1 dans la spec.
- **Proposition** : le solo (S) est petit et utile ; l'opacité attend la décision de la spec.
- **Effort** : S (solo), M (opacité). **Angle** : attendu.

### À écarter

- **Comptes, cloud et galerie communautaire** : contraire à « bureau sans compte ».
- **Plume de Bézier** : forte complexité pour un usage rare en art en cases.
- **Exports en composants de code** (React, Ink, OpenTUI, Bubbletea) : un autre public.

### Déjà livré chez nous (0.1.3), conforté par l'étude

- **Masques glyphe, couleur, fond** (leurs « Affects ») : lot 7a.
- **Image de référence** (leur « image trace ») et **conversion d'image** avec atelier.
- **Ellipse, formes pleines, symétrie, retourner et pivoter** : lot 7a.
- Reste prévu : la **conversion vidéo** (8c) ; leur écran d'import de média (capture
  `36-image-trace.png`) est un bon modèle de densité.

---

## 3. Leçons d'architecture à garder pour nous

- **Paramètres déclaratifs** : si on fait des filtres (13) ou une finition (16), chaque réglage se
  décrit une fois (nom, bornes, pas) et l'interface s'en déduit, plutôt qu'un panneau écrit à la
  main par filtre.
- **Une seule liste de commandes** pour l'interface, le MCP et la ligne de commande, avec un test
  de parité ; c'est ce qui rend leur MCP fiable.
- **Format de fichier versionné avec migrations testées** : à vérifier chez nous avant d'ajouter
  des champs (pas du dessin, réglages d'accueil).
- **À éviter** : les magasins géants, les doubles API en transition, l'annulation par un grand
  `switch`, les fichiers de sauvegarde laissés dans le dépôt.

## 4. Rappel de communication

Selon ta décision du 2026-10-22 : ne pas nommer Ascii-Motion, ni dans un post ni sur le site.
