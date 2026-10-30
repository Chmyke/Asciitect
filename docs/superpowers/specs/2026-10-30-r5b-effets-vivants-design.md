# R5b : effets vivants de couleur et de caractère

Date : 2026-10-30. Cadre commun : `docs/superpowers/specs/2026-10-30-r5-effets-design.md` (R5,
décisions de Mickaël 1 à 3, architecture posée par R5a). Socle d'animation : R4
(`docs/superpowers/specs/2026-10-28-r4-timeline-complete-design.md`). Branche
`r5b-effets-vivants`, worktree `.claude/worktrees/r5b`.

## Intention

Poser un effet sur un calque **sans toucher à ses cases**. Le dessin reste tel quel ; l'effet
s'applique à tout ce qui montre le dessin (toile, aperçu, pelure d'oignon, export GIF, PNG et
texte), on l'éteint, on le retire, on en empile plusieurs, et ses réglages s'animent comme
l'opacité : une teinte qui tourne de 0 à 360 sur deux secondes, un glyphe remplacé seulement à
partir de l'image 12. Posé sur un groupe, il touche tous les calques du groupe. Le GIF reste exact :
chaque couleur produite est la plus proche de la palette, image par image.

## Décisions de Mickaël (2026-10-30, questions à choix, A1 chaque fois)

1. **Section Effects à part**, de la même allure que Layer (une ligne par effet), qui ne déplace
   rien. Précisé après relecture : **deux onglets Layer | Effects** au même emplacement, en bas de
   la colonne de l'onglet Animation, à la même hauteur ; l'aperçu garde sa taille.
   **Onglet Animation seulement** : en Typographer, les effets se voient sur le dessin, et les
   filtres de R5a servent aux retouches ponctuelles.
2. **Figer** : un bouton **Apply** écrit l'effet dans les cases (comme un filtre de R5a, avec la
   valeur animée de chaque image), en une étape d'annulation, et le retire de la pile.
3. **La traduction (table française, choix de la langue) vient juste après R5b**, avant R5c.

Rappel des décisions R5 qui s'appliquent : effet accroché à un calque ou à un groupe, réglages
animables comme l'opacité, couleur la plus proche de la palette.

## Constat (2026-10-30, `main` à `92a00fe`)

- Registre : `asciitect_core/src/effects.rs` (`Effect`, `EffectDecl`, `Param`, `ParamValue`,
  `Settings`, `prepare` puis `Prepared::apply` par case, `apply_cell`). Quatre effets, ids stables
  `hue`, `levels`, `replace-color`, `replace-glyph`. Couleur la plus proche :
  `asciitect_core::nearest`.
- Animation : `asciitect_core/src/motion.rs` (`Track<T>`, `Key<T>`, `Ease`, `Property` à cinq
  valeurs fixes, `Motion` à un champ par piste). Un groupe est un calque avec `group: Some(..)` ;
  `document/compose.rs` pose un calque à travers ses groupes, du plus extérieur au sien.
- Timeline : `asciitect_app/src/animation/grid.rs` déplie un calque en une ligne par `Property`
  (`Line::Track`), un losange par clé ; glisser, copier et coller des clés dans `grid/keys.rs`.
- Panneau Layer : `asciitect_app/src/layer_panel.rs`, cinq lignes compactes plus l'en-tête, taillé
  pour la plus petite fenêtre (880x560).
- Format 6 : `asciitect_io/src/project.rs`, `motionblock.rs` ; un format plus récent est refusé
  (`FileNeedsNewer`).
- Filtres de R5a : bouton Filters, panneau collé à droite, aperçu en direct, portée, une étape.

## Ce qui se voit

### Section Effects

- L'en-tête de la section Layer devient deux onglets **Layer** et **Effects** (Effects montre le
  nombre d'effets du calque courant) ; le chevron replie l'onglet actif comme aujourd'hui. Les deux
  onglets ont la même hauteur une fois ouverts. Effects montre la pile du calque courant (ou du
  groupe courant), de haut en bas dans l'ordre d'application.
- Une ligne par effet : interrupteur (œil) qui l'éteint sans le retirer, nom, et un bouton qui
  déplie ses réglages. Un menu de la ligne (ou des boutons) : monter, descendre, retirer, **Apply**.
- Un bouton **Add effect** ouvre la liste des effets du registre (les mêmes noms que Filters).
- Réglages dépliés : une ligne par réglage, construite depuis la déclaration (`Param`), avec le
  losange qui anime ou fige ce réglage, exactement comme une ligne de Layer. Un nombre se règle en
  glissant ou en tapant ; une couleur par la palette ; un glyphe par la planche des glyphes ; un
  choix par une liste ; un interrupteur par une case.
- Calque verrouillé : tout est grisé, à sa place, avec la raison au survol.
- Rien ne bouge : changer d'onglet, déplier un effet, changer de calque ou d'image ne déplace ni
  l'aperçu ni le dessin (règle « rien ne bouge »). Quand la pile ou les réglages dépassent la
  place, l'onglet défile dans sa propre zone.
- Au plus **8 effets** par calque ; Add effect grisé au-delà, avec la raison.

### Timeline

- Un calque déplié montre, sous ses cinq pistes, une piste par réglage **animé** de ses effets
  (nom de l'effet et du réglage), avec ses losanges ; on les glisse, copie et colle comme ceux de
  l'opacité. Un réglage non animé n'a pas de piste.

### Apply (figer)

- Apply écrit l'effet dans les cases du calque, sur toutes ses images, avec la valeur du réglage à
  chaque image, puis le retire de la pile : **une étape** d'annulation, et le dessin ne change pas
  d'allure (même rendu avant et après, à la case près).
- Sur un groupe : l'effet s'écrit dans chaque calque du groupe (groupes imbriqués compris), puis
  quitte la pile du groupe. Un calque verrouillé dans le groupe grise Apply, avec la raison.
- Un effet éteint ne se fige pas (Apply grisé, avec la raison).
- On fige **un effet seul**, et seulement s'il est **le premier** de la pile (appliqué en premier),
  pour que l'allure ne change pas. Sinon Apply est grisé avec la raison (le monter en tête d'abord).
  Sur un groupe, il faut en plus que les calques du groupe n'aient pas d'effet allumé (leurs effets
  passent avant celui du groupe) ; sinon grisé avec la raison.
- Un bloc de dessin étiré sur plusieurs images (R4) dont l'effet varie pendant sa durée est coupé
  en blocs d'une image, chacun avec sa valeur ; un bloc où l'effet ne varie pas reste entier.

### Précisions (relecture du 2026-10-30)

- Les clés d'effet suivent toute édition de la timeline comme celles de l'opacité : insérer,
  supprimer, déplacer ou inverser des images les décale (`Motion::shift_frames`), et la validation
  du document les contrôle (`Motion::fits`).
- Un réglage autre qu'un nombre a des clés en palier seulement (pas de menu de courbe ; le fichier
  écrit `hold`). Coller une clé d'un type sur une piste d'un autre type est refusé.
- Le glyphe d'un réglage se choisit dans la planche contextuelle des filtres de R5a
  (`filters.rs`), la même.
- Sur un groupe, « pas d'effet allumé dans le groupe » compte aussi les groupes intermédiaires.
- Changer de police : un glyphe utilisé par un réglage d'effet compte comme utilisé, et son absence
  dans la nouvelle police est signalée comme celle d'un glyphe des cases.
- La pile vit dans le calque en boîte (comme `Motion`), pour ne pas grossir chaque étape
  d'historique ; le cache des effets préparés est au choix du constructeur, tant que `flatten`
  garde sa signature.

## Règles

- **Ordre d'application** d'une case : d'abord les effets du calque, de haut en bas de sa pile,
  puis ceux de son groupe, puis ceux des groupes plus extérieurs ; ensuite seulement la pose (R4) et
  l'opacité. Un effet éteint est sauté. Une case vide reste vide, un canal absent reste absent
  (comme R5a).
- **Valeurs animées** : un réglage nombre suit la courbe de ses clés (les `Ease` de R4) ; une
  couleur, un glyphe, un choix et un interrupteur tiennent la valeur de leur dernière clé jusqu'à la
  suivante. La valeur d'un nombre reste dans ses bornes et sur son pas.
- **Couleur la plus proche** à chaque image, comme R5a : un effet ne crée jamais de couleur, la
  palette ne change pas. Une couleur de la palette retirée ou un glyphe absent de la police :
  l'effet concerné laisse les cases telles quelles (comme R5a pour un glyphe non choisi).
- **Partout pareil** : toile, aperçu, pelure d'oignon, vignettes, export GIF et PNG, export texte
  (`flatten`), version web. Une seule fonction d'évaluation dans le cœur ; l'application n'en a pas
  de seconde.
- **Les outils lisent et écrivent les cases**, pas leur allure : la pipette prend la case du
  dessin, le remplissage compare les cases du dessin. On voit toujours le dessin avec ses effets.
- **Annulation** : ajouter, retirer, ranger, éteindre, chaque changement de réglage, chaque clé
  (pose, retrait, glissé) font chacun une étape ; un glissé entier ou une saisie entière d'un champ
  fait une étape.
- Un calque dupliqué, copié ou collé garde sa pile ; un calque supprimé l'emporte avec lui.
- **Performances** : l'effet se prépare une fois par image et par valeur de réglages (cache), puis
  s'applique case par case ; la toile ne recalcule que ses tuiles sales, et un changement de
  réglage salit les tuiles du calque (et de ses enfants pour un groupe). Une animation de
  200x100 cases sur 100 images, avec quatre effets animés sur deux calques, s'exporte en GIF en
  temps borné (mesure dans l'État) ; la lecture reste fluide sur la plus petite fenêtre.

## Format de fichier 7

- Le format 7 enregistre la pile de chaque calque : pour chaque effet, son id stable, s'il est
  allumé, et chaque réglage soit en valeur constante, soit en clés (image, valeur, courbe), sur le
  modèle des lignes `value` et `key` de `motionblock.rs`. Les réglages se rangent par leur place
  dans la déclaration.
- Un fichier sans effet s'enregistre dans le plus petit format qui le décrit (comme aujourd'hui) :
  rien ne change pour lui.
- Les formats 1 à 6 s'ouvrent avec des piles vides. Un format plus récent reste refusé
  (`FileNeedsNewer`) ; un id d'effet inconnu aussi, avec le même message (il vient d'une version
  plus récente). Une valeur hors bornes se ramène dans ses bornes (`fit`), comme les préférences de
  R5a.

## Hors de R5b

Effets de mouvement (R5c : dispersion, vague, tremblement, traînées, graine), shaders (R6),
nouveaux effets, effet sur une partie seulement d'un calque, mélange réglable d'un effet.

## Vérification sans moi

- Cœur : évaluation d'un réglage animé (nombre avec courbes, couleur et glyphe en paliers, bornes
  et pas) ; ordre d'application calque puis groupes ; effet éteint sauté ; case vide, canal absent ;
  couleur retirée ou glyphe absent ; rendu identique entre `flatten`, `render_frame` et l'export
  GIF pour un dessin avec effets ; Apply sur un calque puis sur un groupe : rendu identique avant et
  après, une étape, refus (verrouillé, éteint, pas en tête) ; limite de 8 ; duplication ;
  annulation de chaque édition.
- Format : aller-retour format 7 (constantes, clés, éteint, groupe) ; formats 1 à 6 ouverts avec
  des piles vides ; dessin sans effet toujours dans son ancien format ; id inconnu et format 8
  refusés ; valeur hors bornes ramenée.
- Mesure : export GIF de l'animation de référence en temps borné (test, seuil noté dans l'État).
- UI : section Effects (en-tête, Add effect, lignes, œil, ranger, retirer, Apply), réglages
  construits depuis la déclaration, losanges, pistes dans la timeline (glisser une clé d'effet) ;
  rien ne bouge (`steady.rs`) ; section entière utilisable à 880x560 ; grisés et raisons.
- Banc Edge : ajouter Hue sur un calque, l'animer, enregistrer, rouvrir, lire le rendu de deux
  images ; Apply puis lire les cases.
- Textes : clés et anglais dans `asciitect_text` (contrôle `raw_text.rs`), aucun tiret long.
- `verify.ps1` PASS, taille du wasm et marge notées ; journal 0.1.12.

## Laissé au constructeur

Noms internes, forme exacte de l'identité d'une piste d'effet dans la timeline et dans l'historique,
dessin des lignes, icônes, place exacte des boutons tant que rien ne bouge, structure du cache.

## Décisions prises seul (à revoir si besoin)

- Réglages nombre en courbes, autres réglages en paliers. Annuler : tout en paliers.
- On voit toujours le dessin avec ses effets ; outils sur les cases brutes. Annuler : un
  interrupteur « montrer les effets » à ajouter.
- L'export texte suit les effets (Replace glyph change le texte exporté). Annuler : `flatten` sans
  effets pour le texte.
- Apply seulement pour l'effet en tête de pile, et grisé s'il est éteint. Annuler : figer toute la
  pile jusqu'à l'effet choisi.
- 8 effets au plus par calque. Annuler : changer la constante.
- Id inconnu refusé comme un format plus récent. Annuler : ignorer l'effet avec un avertissement.
