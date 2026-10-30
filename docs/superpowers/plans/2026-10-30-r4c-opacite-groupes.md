# R4c : opacité et groupes (plan)

Date : 2026-10-30. Spec : `docs/superpowers/specs/2026-10-28-r4-timeline-complete-design.md`
(sections 3.3, 4.1, 5.1, 5.4, 6, 7). Branche `r4c-opacite-groupes`, tirée de `main` `1b67f11`.
Demande de Mickaël (2026-10-30) : faire tous les chantiers déjà décidés, à commencer par celui-ci.

## Ce que le lot livre

1. **Opacité** de 0 à 100 par calque et par groupe, animable comme les autres propriétés : une
   cinquième piste, « Opacity », dans le panneau Layer et sous le calque dans la timeline.
2. **Fondu par pixels** (décision de Mickaël, 5.4) : un calque translucide est rendu à part puis
   fondu sur l'image du dessous. Écran, pelure d'oignon, vignettes, PNG, GIF, CLI et version web
   passent par le même calcul.
3. **Groupes** : une ligne de la colonne des calques avec un triangle, qui contient des calques
   (et d'autres groupes). Œil, verrou, solo, opacité et transformation du groupe valent pour tout
   son contenu. Clic droit sur un calque : « Group layer » ; sur un groupe : « Ungroup ». Un
   calque glissé sur un groupe y entre ; glissé hors de lui, il en sort.
4. **Format 6**, écrit seulement si le dessin a une opacité non neutre ou un groupe ; sinon le
   format le plus bas, octet pour octet comme avant.

## Modèle (asciitect_core)

- `Property::Opacity`, piste `Track<i32>` bornée à `OPACITY = 0..=100`, neutre à 100. Elle suit
  tout le moteur de R4b (clés, courbes, décalage des images, Move layer ne la touche pas).
- `Layer` gagne `group: Option<Group>` (`Group { open: bool }`) et `depth: u8`. Les calques
  restent une liste, bas en premier ; un groupe est **au-dessus** de son contenu : les calques qui
  le suivent vers le bas avec une profondeur plus grande sont à lui. Règle vérifiée par
  `validate` : de haut en bas, la profondeur ne monte que d'un, et seulement juste sous un groupe.
  Un groupe a des blocs vides et refuse le dessin (comme un calque verrouillé).
- `Placed` gagne `opacity: u8` (la sienne multipliée par celles de ses groupes, arrondie),
  `unit` (le calque ou groupe translucide le plus haut qui le contient, pour ranger les couches),
  et ses poses deviennent une chaîne (celles des groupes d'abord). Une case du canevas se lit en
  remontant la chaîne : pose du groupe, puis pose du calque, quarts de tour additionnés. C'est
  exactement « une pile à l'intérieur, puis un seul calque à l'extérieur » (5.1) pour les
  transformations. Un calque est montré si lui et tous ses groupes ont l'œil ouvert et une
  opacité au-dessus de 0.
- `Document::strata_rect(frame, rect, only) -> Vec<Stratum { grid, opacity }>` : les couches à
  fondre, de bas en haut. Deux calques voisins de même opacité et de même `unit` s'empilent case
  par case (règle d'aujourd'hui) ; une couche nouvelle commence à chaque changement. Sans rien de
  translucide, une seule couche à 100 : le rendu est **le même octet pour octet**.
- Solo d'un groupe : tout son contenu. Verrou d'un groupe : tout son contenu.
- `TimelineEdit::Restack { order, depths, groups }` (en boîte) : réordonne tous les calques et
  fixe profondeurs et groupes en une seule opération, son inverse est la permutation inverse.
  Grouper = insérer le groupe + `Restack` ; dégrouper = `Restack` + retirer le groupe ; entrer ou
  sortir d'un groupe, déplacer un groupe entier = `Restack`. Un geste, une étape d'annulation.

## Rendu (asciitect_render)

- `render_region_only`, `render_frame`, `render_reduced_only`, `render_thumbnail` lisent les
  couches. Une seule couche opaque : chemin d'aujourd'hui. Sinon chaque couche est rendue puis
  fondue (« over » en alpha non prémultiplié, entiers, arrondi au plus proche) sur l'image du
  dessous.
- Le GIF reçoit des couleurs hors palette : l'encodeur exact les accepte tant qu'une image tient
  dans 256 couleurs ; au-delà, son message actuel. La réduction automatique viendra avec
  l'interrupteur « aperçu du GIF » de R6.
- L'export texte garde la règle d'aujourd'hui (le glyphe du haut gagne) ; un calque à 0 % n'y
  est pas, comme un calque caché.

## Fichier (asciitect_io)

- `value opacity N` et `key opacity F N courbe`, avec les autres lignes de mouvement.
- Après la ligne `layer` : `group open` ou `group closed` pour un groupe, `depth N` hors de 0.
- Format 6 = format 5 plus ces lignes. Un format 5 ou plus bas ne les contient jamais ; un
  logiciel plus ancien refuse un format 6 par son message « format plus récent ».

## Interface (asciitect_app)

- Timeline : la colonne des noms décale chaque calque selon sa profondeur ; un groupe a un
  triangle d'ouverture (en plus de celui des pistes) et une barre grise pleine longueur à la
  place des blocs ; un groupe fermé cache son contenu. Œil, verrou et solo comme un calque.
- Glisser un calque : la ligne de dépôt dit où il tombe ; sur la moitié basse d'un groupe ouvert,
  il y entre. Glisser un groupe déplace tout son contenu.
- Menu du calque : « Group layer », « Ungroup ».
- Panneau Layer : ligne « Opacity » en pour cent, avec son losange.
- Textes : clés neuves en anglais et en français.

## Vérification sans intervention

- core : opacité tenue, clés et courbes ; couches (voisins opaques fusionnés, groupe translucide
  en une couche, 0 % absent) ; chaîne de poses d'un groupe tourné égale au calque aplati puis
  tourné ; validité de l'arbre ; `Restack` et son inverse, aller-retour aléatoire ; verrou et solo
  hérités ; dessin refusé sur un groupe.
- render : une couche opaque donne les mêmes octets ; fondu 50 % d'un blanc sur un noir ; rendu
  réduit et vignette cohérents.
- io : format 6 aller-retour, le plus bas format gardé, lignes refusées dans un format 5, fuzz.
- app : `tests/ui` pour grouper, dégrouper, entrer et sortir ; `steady.rs` (rien ne bouge en
  dépliant un groupe) ; textes (`raw_text.rs`), tirets.
- golden : un GIF avec un calque à 50 %.
- `verify.ps1` PASS, banc Edge compris.

## Choix de Claude, à réviser au besoin

| Choix | Raison | Comment l'annuler |
|---|---|---|
| Format 6 plutôt qu'élargir le 5 | le 5 est sorti (0.1.5, 0.1.6) : un ancien logiciel doit refuser clairement plutôt que se tromper | lire ces lignes dans un format 5 |
| Couches : voisins de même opacité empilés case par case, fondu par pixels entre couches | sans translucidité, le rendu reste identique octet pour octet | fondre chaque calque à part, même opaque |
| Groupe translucide qui contient lui-même un calque translucide : chaque couche fondue avec l'opacité multipliée | rare, et évite un rendu intermédiaire en pixels transformé ensuite | rendre le groupe en pixels puis le fondre |
| Calque à 0 % absent partout, export texte compris | il ne se voit pas ; le garder dans le texte surprendrait | le garder dans l'export texte |
| Un groupe garde des blocs vides | le magasin de dessins ne change pas | magasin sans blocs pour un groupe |

## État

- 2026-10-30 : R4c fait (opacité animable, fondu par pixels, groupes, format 6, version 0.1.7),
  relu par un relecteur indépendant (branche entière), `verify.ps1` PASS (2 766 tests, banc Edge
  compris), wasm 8 560 858 octets (marge 4 022 054 sous 12 Mio), fusionné dans `main` en avance
  rapide, pas poussé.
- Ce que la relecture a corrigé : le verrou d'un groupe ne protégeait ni les images clés ni Move
  layer de son contenu ; les boutons Delete, Up et Down de la barre restaient actifs pour un geste
  refusé ; deux calques translucides dans un groupe translucide se fondaient ensemble ; les clés
  d'opacité n'étaient pas comptées dans la mémoire d'annulation ; un dépôt pouvait tomber dans un
  groupe fermé.
- Écarts au plan : Up et Down font marcher le calque d'une ligne en entrant et sortant des groupes
  (même placement que le glisser) ; le panneau Layer resserre ses lignes de 2 points pour loger
  la cinquième (Opacity) dans la plus petite fenêtre ; le français des textes n'existe pas encore
  dans `asciitect_text` (seul l'anglais est en place), les clés neuves sont donc en anglais seul.
- Laissé : l'aperçu au survol du crayon traite un calque à 0 % comme opaque (sans effet sur le
  dessin) ; Move layer sur un calque d'un groupe tourné tire dans les axes de l'écran.
- À regarder à l'œil : un calque à 50 % sur un autre (écran, vignette, GIF) ; grouper, plier,
  déplier, isoler un groupe ; glisser un calque dans un groupe et l'en sortir par la gauche ;
  le panneau Layer à la plus petite fenêtre avec ses cinq lignes ; un groupe tourné.
