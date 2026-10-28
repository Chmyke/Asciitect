# R4b : pistes et images clés (plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** un calque glisse, grossit et tourne entre deux images clés, sans être redessiné. On règle
ses valeurs dans un panneau « Layer » ou à la souris avec l'outil Move layer ; on voit et on tire
ses losanges dans la timeline ; on continue de peindre dessus même tourné.

**Architecture :** chaque `Layer` porte un `Motion` (quatre pistes : position, ancre, échelle,
rotation), en entiers pour rester `Eq` et s'écrire à l'octet près. `Document::evaluate(frame)` rend
une `Composition` (calques visibles, chacun avec sa `Pose` résolue) ; toutes les fonctions
`flatten*` passent par elle, donc écran, pelure d'oignon, vignettes, PNG, GIF, texte, CLI et web
suivent sans être touchés. Une pose identité garde le chemin rapide d'aujourd'hui. Les éditions de
pistes sont un nouveau `TimelineEdit::Motion` (le `Motion` entier d'un calque, son inverse est
l'ancien) ; les éditions d'images emportent les `Motion` décalés comme elles emportent les étiquettes.

**Tech :** Rust, egui/eframe, egui_kittest pour l'interface, `verify.ps1` à la racine.

**Spec :** `docs/superpowers/specs/2026-10-28-r4-timeline-complete-design.md` (sections 3.2, 4.2 à
4.5, 5.2, 5.3, 6, 7 pour R4b, 8). Plan précédent, pour les noms : `2026-10-28-r4a-blocs.md`.

## Contraintes globales

- Aucun texte visible en dur : une clé de `asciitect_text`. Menus et pistes de la timeline dans
  `TimelineText` (`keys/timeline.rs`, `en/timeline.rs`) ; panneau, outil et refus dans un nouveau
  domaine `LayerText` (`keys/layer.rs`, `en/layer.rs`, enregistré dans `keys/mod.rs`, `en/mod.rs`,
  `lib.rs`). Seule la table anglaise existe : chaque clé y reçoit son texte.
- Jamais de tiret long dans un texte visible (`scripts/check-dashes.ps1`).
- Un fichier sans piste animée ni valeur non neutre s'écrit **octet pour octet** comme aujourd'hui,
  au format le plus bas qui suffit (1 à 5).
- La grille reste la loi : position en cases entières, échelle et rotation rééchantillonnées case
  par case (glyphe, couleur, fond recopiés entiers), glyphe tourné au quart le plus proche.
- Chaque geste (tirer un champ, tirer à la souris, tirer un losange) est **une** étape d'annulation.
- « Rien ne bouge » : survoler un losange, un champ ou le triangle ne déplace rien ; déplier les
  pistes d'un calque ne déplace ni les lignes au-dessus, ni l'en-tête des images (`tests/ui/steady.rs`).
- Un calque verrouillé refuse toute édition de piste et l'outil Move layer.
- Banc des 1 000 images × 10 calques : pas plus lent qu'avant quand rien n'est animé.
- Commentaires et code en anglais, au style des fichiers voisins (`//! ROLE:`, `WHY:`).
- Commits fréquents, messages en anglais, terminés par
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.

## Écarts à la spec et choix laissés au plan (à déclarer en fin de lot)

1. **Pas de `LayerId` dans R4b.** La spec (4.1) le met dans `Layer`. Les pistes vivent dans le
   `Layer` et voyagent avec lui (`MoveLayer`, ajout, suppression) ; seul le parent d'un groupe en a
   besoin. Il naît avec R4c. Annuler : l'ajouter ici, sans effet sur le format avant R4c.
2. **Échelle uniforme**, en pour cent entiers de 1 à 1 600 (neutre 100). Pas d'échelle X et Y
   séparées ni de miroir par échelle négative. Annuler : deux pistes `scale_x`, `scale_y`.
3. **Rotation en degrés entiers**, de -36 000 à 36 000 (plusieurs tours permis pour une toupie),
   positive dans le sens des aiguilles d'une montre, comme After Effects.
4. **Ancre comptée depuis le centre du canevas**, en cases (neutre 0, 0). La spec dit « par défaut
   le centre du dessin » : le centre du contenu changerait d'une image à l'autre et à chaque coup de
   crayon, et une ancre absolue cesserait d'être neutre après un redimensionnement.
5. **Outils à aperçu refusés sur un calque tourné ou mis à l'échelle** : Line, Rect, Ellipse, Select
   et Text dessinent leur aperçu en cases d'écran ; sur un calque dont la pose n'est pas une simple
   translation à l'image courante, ils refusent avec une phrase (même canal que le refus d'un calque
   verrouillé). Crayon, gomme, remplissage, pipette et baguette passent par la transformation inverse
   (spec 4.4). Sur une simple translation, tous les outils marchent, leur aperçu décalé d'autant.
   Annuler : dessiner les aperçus à travers la pose.
6. **Le panneau « Layer » est une section de l'onglet Animation**, sous l'aperçu, et non un
   troisième onglet : c'est là que vit le temps. Repliable, replié par défaut.
7. **Raccourci de Move layer : V** (libre aujourd'hui, celui de Move dans la plupart des éditeurs).
   Onzième outil de la barre ; il restait la place d'un douzième à 880×560.
8. **Un losange tiré s'arrête contre un autre losange de la même piste**, comme un bloc contre un
   bloc ; jamais deux clés sur la même image d'une piste.
9. **Copy / Paste key** colle sur la même propriété, à l'image courante, de n'importe quel calque.

## Points à surveiller à la relecture

1. **Supprimer l'image qui porte la seule clé d'une piste**, puis annuler : la clé revient, même
   valeur, même courbe. Test en tâche 3.
2. **Un calque tourné qui dépasse du canevas** : ce qui sort est coupé, ce qui vient de hors du
   dessin source est transparent, jamais de panique. Test en tâche 2.
3. **Échelle 1 % et 1 600 %** sur un canevas de 200 × 100 : pas de panique, rendu en moins de
   50 ms par image en release. Test en tâche 2 (le temps en tâche 9, banc).
4. **Passer en cases carrées (lot 7a) ou changer de police** sur un calque tourné de 90° : la pose
   ne change pas, le rendu suit la nouvelle géométrie de case. Test en tâche 2.
5. **Coller une clé sur un calque verrouillé**, ou tirer avec Move layer sur un calque verrouillé :
   refusé, rien dans l'historique. Tests en tâches 6 et 8.

---

### Tâche 1 : courbes et pistes

**Fichiers :**
- Créer : `crates/asciitect_core/src/motion.rs` (tests dans `mod tests`)
- Modifier : `crates/asciitect_core/src/document.rs` (`Layer` gagne `pub motion: Motion`, défaut
  neutre partout où un `Layer` est construit)
- Modifier : `crates/asciitect_core/src/lib.rs` (exports)

**Interfaces :**
- Produit :
  - `pub struct Bezier { pub x1: i16, pub y1: i16, pub x2: i16, pub y2: i16 }` en millièmes ;
    `pub fn y_at(self, x: f64) -> f64`.
  - `pub enum Ease { Hold, Curve(Bezier) }`, constantes `Ease::LINEAR` (0, 0, 1000, 1000),
    `EASE_IN` (420, 0, 1000, 1000), `EASE_OUT` (0, 0, 580, 1000), `EASE_IN_OUT` (420, 0, 580, 1000)
    (valeurs CSS) ; `pub const PRESETS: [Ease; 5]` (Linear, Ease in, Ease out, Ease in-out, Hold) ;
    `pub fn progress(self, t: f64) -> f64`.
  - `pub struct Key<T> { pub frame: usize, pub value: T, pub ease: Ease }`.
  - `pub struct Track<T> { pub value: T, pub keys: Vec<Key<T>> }` (clés triées, une par image) ;
    `pub fn animated(&self) -> bool` ; `pub fn key_at(&self, frame) -> Option<&Key<T>>`.
  - `pub type CellPoint = (i32, i32)`.
  - `pub struct Motion { pub position: Track<CellPoint>, pub anchor: Track<CellPoint>, pub scale:
    Track<i32>, pub rotation: Track<i32> }`, `Default` neutre ((0,0), (0,0), 100, 0) ;
    `pub fn is_neutral(&self) -> bool`.
  - `pub enum Property { Position, Anchor, Scale, Rotation }` avec `ALL` ; `pub enum Value {
    Point(CellPoint), Number(i32) }` ; `Motion::value_at(&self, p: Property, frame: f64) -> [f64; 2]`
    (un seul élément utile pour les nombres) ; `Motion::get(p) / set(p, frame: Option<usize>, v:
    Value)` ; bornes `pub const SCALE: RangeInclusive<i32> = 1..=1600`, `ROTATION = -36000..=36000`,
    `CELLS = -4096..=4096`.
  - `Motion::shift_frames(&mut self, remap: impl Fn(usize) -> Option<usize>)` : déplace ou retire
    les clés (retire si `None`), pour les éditions d'images.

- [ ] **Étape 1 : tests qui échouent** dans `motion.rs` :
  `each_preset_at_zero_half_and_one` : `progress(0.0) == 0`, `progress(1.0) == 1` pour les cinq,
  et à ½ : Linear 0.5, Ease in 0.3153, Ease out 0.6847, Ease in-out 0.5, Hold 0.0 (à 1e-3 près).
  `a_track_holds_before_the_first_key_and_after_the_last` (clés en 10 et 20 de valeurs 0 et 100 :
  image 0 vaut 0, image 30 vaut 100, image 15 en Linear vaut 50).
  `a_track_without_keys_is_its_value` ; `hold_keeps_the_value_until_the_next_key` (image 19 vaut 0) ;
  `shift_frames_drops_and_moves_keys` ; `neutral_motion_is_default`.
- [x] **Étape 2 :** `cargo test -p asciitect_core motion` : échec de compilation.
- [ ] **Étape 3 : implémenter.** `Bezier::y_at` résout `x(t) = x` par Newton (8 pas) avec repli en
  dichotomie, puis rend `y(t)` ; la courbe d'une clé régit le segment qui la suit. `Layer` reste
  `Eq` (tout est entier).
- [x] **Étape 4 :** `cargo test -p asciitect_core` : PASS, y compris les tests existants.
- [ ] **Étape 5 : commit** `feat(core): tracks, keys and preset curves`.

### Tâche 2 : la pose, `evaluate` et le rendu

**Fichiers :**
- Créer : `crates/asciitect_core/src/document/compose.rs` (tests dans `mod tests`)
- Modifier : `crates/asciitect_core/src/document.rs` (`flatten`, `flatten_cell`, `compose_cell`,
  `flatten_rect`, `flatten_rect_only` passent par la composition)
- Modifier : `crates/asciitect_core/src/turn.rs` (y déplacer `turned_glyph`, aujourd'hui
  `pub(crate)` dans `session/selection.rs:59`, et l'y rendre `pub(crate)`)

**Interfaces :**
- Consomme : `Motion::value_at`, `CellGeometry` (`Document::geometry()`), `turned_glyph`.
- Produit :
  - `pub struct Pose { pub offset: CellPoint, pub scale: f64, pub degrees: f64, pub anchor:
    CellPoint }`, `Pose::IDENTITY`, `is_identity()`, `is_translation()`, `quarter(&self) -> u8`
    (0 à 3), `source_cell(&self, geo: &CellGeometry, cols: u32, rows: u32, x: i32, y: i32) ->
    Option<(u32, u32)>`.
  - `pub struct Placed { pub layer: usize, pub pose: Pose }`, `pub struct Composition { pub frame:
    usize, pub layers: Vec<Placed> }` (calques visibles, celui du haut en premier, ordre de `stack`).
  - `Document::pose(&self, layer, frame) -> Pose` ; `Document::evaluate(&self, frame) ->
    Option<Composition>` ; `Document::placed_cell(&self, placed: &Placed, frame, x, y) ->
    Option<Cell>` (la case source, glyphe tourné du quart de la pose).

`source_cell`, en pixels de case (`cw`, `ch` de la géométrie) :

```text
p     = ((x + 0.5) * cw, (y + 0.5) * ch)                 // centre de la case d'arrivée
pivot = (cols * cw / 2 + anchor.x * cw, rows * ch / 2 + anchor.y * ch)
q     = rotate(p - offset * (cw, ch) - pivot, -degrees) / (scale)   // y vers le bas, sens horaire
src   = q + pivot
sx, sy = floor(src.x / cw), floor(src.y / ch) ; None hors de [0, cols) × [0, rows)
```

Le quart : `round(degrees / 90)` modulo 4 ; 1 = `Turn::RotateRight`, 2 = deux fois, 3 =
`Turn::RotateLeft`.

- [ ] **Étape 1 : tests qui échouent** (`compose.rs`, cases carrées 8×8 sauf mention) :
  `identity_pose_renders_as_before` (un document de trois calques : `flatten` égal à la grille
  calculée case par case comme aujourd'hui) ; `position_moves_by_whole_cells` (clé (3, -2) :
  la case (5, 5) source paraît en (8, 3)) ; `position_between_keys_rounds_to_nearest` ;
  `scale_two_covers_two_by_two` ; `quarter_turn_turns_the_glyph` (`─` devient `│` à 90°, reste `─`
  à 30°, devient `│` à 60°) ; `quarter_turn_keeps_proportions_in_8x16` (un bloc de 2 × 1 cases en
  8×16 reste 2 × 1 après 90°) ; `what_leaves_the_canvas_is_cut` (rotation 45° d'un dessin plein :
  aucune panique, cases hors source transparentes) ; `extreme_scales_do_not_panic` (1 % et 1 600 %
  sur 200 × 100) ; `square_cells_change_the_render_not_the_pose` (même document, `SetCellShape`
  carré : `pose` identique, `flatten` recalculé sur la nouvelle géométrie) ;
  `hidden_layers_are_not_composed`.
- [x] **Étape 2 :** `cargo test -p asciitect_core compose` : échec.
- [ ] **Étape 3 : implémenter.** `flatten_rect_only` garde sa boucle actuelle quand toutes les
  poses de la composition sont l'identité ; sinon chaque case d'un calque posé est lue par
  `placed_cell`. Les appelants hors de `asciitect_core` ne changent pas.
- [x] **Étape 4 :** `cargo test --workspace` : PASS (golden compris, aucun fichier changé).
- [ ] **Étape 5 : commit** `feat(core): evaluate a frame into posed layers, cell by cell`.

### Tâche 3 : éditer les pistes, avec leur inverse

**Fichiers :**
- Modifier : `crates/asciitect_core/src/document/timeline.rs` (variante `Motion { layer, value:
  Motion }` ; `Frame` et `MoveFrame` gagnent `motions: Option<Vec<Motion>>`, `None` si aucun calque
  n'a de clé ; contrôle de validité à côté de `check_tags`)
- Modifier : `crates/asciitect_core/src/session/animation.rs` (`insert_frame_at`, `remove_frame_at`,
  `move_frame_from` calculent les `Motion` décalés par `shift_frames` avec la même règle que les
  étiquettes)
- Créer : `crates/asciitect_core/src/session/motion.rs` (API de session, tests dans `mod tests`)
- Modifier : `crates/asciitect_core/src/history.rs` (`Spot::Key { layer, frame, property }`,
  `written_spot`), `session.rs` (`Gesture::Motion`, regroupé dans `commit` comme `Durations`)
- Modifier : `crates/asciitect_core/src/op.rs` (zone de `SetCells` : décalée pour une translation,
  `Dirty::All` pour toute autre pose non identité)

**Interfaces :**
- Produit, sur `Session` (calque et image courants sauf mention ; `Err(Refused::LayerLocked)` comme les
  autres refus si le calque est verrouillé) :
  `set_value(property, Value)` (non animée : la valeur ; animée : pose ou modifie la clé de l'image
  courante, courbe gardée ou `LINEAR`) ; `set_animated(property, bool)` (allumer : une clé à l'image
  courante avec la valeur affichée ; éteindre : la valeur de l'image courante devient constante,
  clés retirées) ; `delete_key(layer, property, frame)` ; `move_key(layer, property, from, to)`
  (s'arrête contre la clé voisine, écart 8) ; `set_ease(layer, property, frame, Ease)` ;
  `paste_key(property, Key<Value>)`. `begin_gesture(Gesture::Motion)` / `end_gesture` autour d'un
  tir.

- [ ] **Étape 1 : tests qui échouent** (`session/motion.rs`) : un aller-retour par opération
  (appliquer, annuler, rétablir : documents égaux) ; `deleting_the_frame_of_the_only_key_then_undo`
  (Point 1) ; `inserting_a_frame_shifts_keys_like_tags` ; `moving_frames_moves_their_keys` ;
  `a_drag_of_the_scale_field_is_one_step` ; `a_locked_layer_refuses_every_motion_edit` ;
  `undo_goes_back_to_the_key` (`Spot::Key`) ; `painting_a_moved_layer_marks_the_moved_cells`.
- [x] **Étape 2 :** `cargo test -p asciitect_core motion` : échec.
- [ ] **Étape 3 : implémenter** les opérations ci-dessus sur un seul `TimelineEdit::Motion`.
- [x] **Étape 4 :** `cargo test -p asciitect_core` : PASS.
- [ ] **Étape 5 : commit** `feat(core): key, curve and value edits with their inverse`.

### Tâche 4 : format 5 pour les pistes, fichier de référence

**Fichiers :**
- Modifier : `crates/asciitect_io/src/project.rs` (choix du format : 5 aussi si un `Motion` n'est
  pas neutre ; lignes après chaque `layer`, lecture dans `read_timeline`)
- Modifier : `crates/asciitect_io/tests/fuzz.rs`, `tests/random_blocks.rs` (pistes aléatoires)
- Créer : `crates/asciitect_io/tests/golden/motion.asciitect`, `motion.gif` ; test dans
  `tests/golden.rs` à côté de celui des blocs (`ASCIITECT_BLESS=1` pour le produire une fois)

Lignes, juste après la ligne `layer` de leur calque, dans l'ordre position, anchor, scale,
rotation :

```text
value <propriété> <valeur>                         // non animée et non neutre
key <propriété> <image> <valeur> <courbe>          // une ligne par clé, images croissantes
```

`<propriété>` : `position`, `anchor`, `scale`, `rotation` ; `<valeur>` : `x y` pour un point, un
entier sinon ; `<courbe>` : `linear`, `ease-in`, `ease-out`, `ease-in-out`, `hold`.

- [ ] **Étape 1 : tests qui échouent** : `motion_round_trips_in_format_5` ;
  `a_neutral_motion_keeps_the_lowest_format` (les fichiers des formats 1 à 4 des tests existants
  se réécrivent octet pour octet) ; `bad_motion_lines_are_refused_with_their_line` (propriété
  inconnue, courbe inconnue, image hors bornes, deux clés sur une image, clés non triées, valeur hors
  bornes, `key` dans un fichier format 4, `key` avant toute ligne `layer`) ; le GIF de référence :
  un bloc de 12 images étiré, clé de position (0, 0) en 0 et (6, 0) en 11 en ease-in-out, rotation
  0 puis 90 en Linear, comparé octet pour octet.
- [x] **Étape 2 :** `cargo test -p asciitect_io` : échec.
- [ ] **Étape 3 : implémenter**, puis produire le GIF de référence une fois et le regarder
  (`ASCIITECT_BLESS=1`) ; étendre le fuzz au format 5 avec pistes.
- [x] **Étape 4 :** `cargo test --workspace` : PASS.
- [ ] **Étape 5 : commit** `feat(io): format 5 holds tracks and keys`.

### Tâche 5 : peindre sur un calque posé

**Fichiers :**
- Modifier : `crates/asciitect_core/src/session.rs` (`pointer_down_by`, `pointer_drag`,
  `pointer_up_by` : la case d'écran devient la case source par `Pose::source_cell` avant `clamp`)
- Modifier : `crates/asciitect_app/src/canvas.rs` (survol : le curseur montre la case d'écran ;
  aperçus des outils décalés de la translation)

**Interfaces :**
- Produit : `Session::source_cell(&self, x: i32, y: i32) -> Option<(i32, i32)>` ;
  `Refused::PosedLayer` (phrase `ErrorText::PosedLayer`, à côté de `ErrorText::LayerLocked`, écart 5).

- [ ] **Étape 1 : tests qui échouent** (core) : `pencil_on_a_moved_layer_writes_the_source_cell` ;
  `pencil_on_a_scaled_layer_shows_where_it_paints` (échelle 2 : un clic sur (11, 11) écrit la
  case source sous elle) ; `fill_picker_and_wand_read_the_source` ; `a_click_outside_the_source_does_nothing` ;
  `shape_select_and_text_refuse_a_turned_layer` ; `shape_tools_work_on_a_translated_layer`.
- [x] **Étape 2 :** échec. **Étape 3 :** implémenter. **Étape 4 :** `cargo test --workspace` : PASS.
- [ ] **Étape 5 : commit** `feat(core): tools paint a posed layer through its inverse`.

### Tâche 6 : l'outil Move layer

**Fichiers :**
- Modifier : `crates/asciitect_core/src/session.rs` (`Tool::MoveLayer`, son tir)
- Modifier : `crates/asciitect_app/src/shortcuts.rs` (`Action::MoveLayerTool`, touche `V`, dans
  `ALL` et l'aide F1), `tools.rs` (onzième entrée de `TOOLS`), icône à côté des autres
- Modifier : `crates/asciitect_app/src/canvas.rs` (modificateurs passés au cœur)

**Interfaces :**
- Produit : `pub enum LayerHandle { Move, Rotate, Scale }` ; `Session::set_layer_handle(LayerHandle)`
  appelé par la toile avant chaque tir (Maj : `Rotate`, Ctrl : `Scale`, sinon `Move`).
  Move : décalage en cases depuis l'appui ; Rotate : angle entre (appui - pivot) et (pointeur -
  pivot), en pixels, ajouté à la rotation de départ, arrondi au degré ; Scale : rapport des
  distances au pivot, multiplié par l'échelle de départ, borné à `SCALE`. Tout passe par
  `set_value`, un tir est une étape.

- [ ] **Étape 1 : tests qui échouent** (core puis `tests/ui/tools.rs` ou voisin) :
  `dragging_moves_the_layer_by_cells` ; `shift_drag_rotates_around_the_anchor` ;
  `ctrl_drag_scales` ; `on_an_animated_property_the_drag_sets_a_key` ;
  `a_locked_layer_refuses_move_layer` (Point 5) ; interface : `v_selects_move_layer`,
  `the_toolbar_still_fits_at_880x560` (`steady.rs`).
- [ ] **Étapes 2 à 4 :** échec, implémenter, `cargo test --workspace` : PASS.
- [ ] **Étape 5 : commit** `feat: the Move layer tool`.

### Tâche 7 : le panneau Layer

**Fichiers :**
- Créer : `crates/asciitect_app/src/layer_panel.rs` (au style de `reference_panel.rs`)
- Modifier : `crates/asciitect_app/src/layout.rs` (section repliable sous l'aperçu de l'onglet
  Animation, état dans `Panels`)
- Créer : `crates/asciitect_text/src/keys/layer.rs`, `src/en/layer.rs` (et leur enregistrement)

Contenu : nom du calque courant ; quatre lignes Position (X, Y), Anchor (X, Y), Scale (%),
Rotation (°), chacune avec son bouton losange (éteint : constante ; allumé : animée ; plein : une
clé à l'image courante) et ses champs `DragValue` bornés. Calque verrouillé : champs grisés.

- [ ] **Étape 1 : tests qui échouent** (`tests/ui/layer_panel.rs`) : `typing_a_value_moves_the_layer` ;
  `the_diamond_animates_then_freezes` ; `a_field_drag_is_one_undo_step` ;
  `values_follow_the_current_frame` ; `locked_layer_greys_the_fields` ;
  `steady.rs` : survoler un champ ou un losange ne déplace rien, ouvrir la section ne déplace pas
  l'aperçu ; la section se lit à 880×560.
- [ ] **Étapes 2 à 4 :** échec, implémenter, `cargo test --workspace` : PASS (dont `raw_text.rs`).
- [ ] **Étape 5 : commit** `feat(app): the Layer panel`.

### Tâche 8 : les pistes dans la timeline

**Fichiers :**
- Modifier : `crates/asciitect_app/src/animation/grid.rs` (`Placement` : une ligne est un calque ou
  une piste `(layer, Property)` ; triangle dans `names()`, état déplié par calque dans l'état de la
  vue, non enregistré)
- Créer : `crates/asciitect_app/src/animation/grid/keys.rs` (losanges, tir, menu)
- Modifier : `crates/asciitect_text/src/keys/timeline.rs`, `src/en/timeline.rs`

Une piste est une ligne de `ROW_HEIGHT` sous son calque, nom de la propriété dans la colonne des
noms. Un losange par clé, plein si c'est l'image courante. Clic : l'image devient courante. Tirer :
`move_key` (un tir, une étape). Clic droit : les cinq courbes (cochée celle de la clé), Delete key,
Copy key, Paste key (presse-papiers d'une clé dans l'état de l'application, collé sur la même
propriété du calque courant, écart 9).

- [ ] **Étape 1 : tests qui échouent** (`tests/ui/animation.rs`) : `the_triangle_unfolds_four_tracks` ;
  `a_key_shows_as_a_diamond_on_its_frame` ; `dragging_a_diamond_moves_the_key_and_stops_at_the_next` ;
  `the_curve_menu_sets_the_ease` ; `copy_then_paste_key_on_another_layer` ;
  `pasting_on_a_locked_layer_is_refused` (Point 5) ; `steady.rs` : déplier ne déplace ni l'en-tête
  ni les lignes du dessus, survoler un losange ne déplace rien ; `animation.rs` : le banc des
  1 000 images × 10 calques, une piste dépliée par calque, ne construit que les colonnes visibles.
- [ ] **Étapes 2 à 4 :** échec, implémenter, `cargo test --workspace` : PASS.
- [ ] **Étape 5 : commit** `feat(timeline): tracks unfold under their layer, diamonds drag`.

### Tâche 9 : version web, journal, vérification

**Fichiers :**
- Créer : `packaging/web-bench/motion.asciitect` (copie de `tests/golden/motion.asciitect`),
  contrôlé par `bench_fixtures.rs` comme `square.asciitect`
- Modifier : `packaging/web-bench/files.mjs` et le scénario qui exporte un GIF : la page ouvre
  `motion.asciitect` et exporte un GIF identique octet pour octet à `asciitect-cli`
- Modifier : `changelog.json` (version 0.1.6), `Cargo.toml` (0.1.6), puis
  `node scripts/changelog.mjs write`
- Modifier : ce plan (section « État »), `2026-10-22-feuille-de-route-reprises.md` (ligne d'état)

- [x] **Étape 1 :** test de banc qui échoue (`motion.asciitect` absent), puis l'ajouter.
- [x] **Étape 2 :** entrée 0.1.6 en anglais et en français, ton détendu, sans tiret long :
  calques qui glissent, grossissent et tournent entre deux images clés ; on peint dessus même tournés.
- [x] **Étape 3 :** `.\verify.ps1` : PASS (format, clippy, tests, wasm sous 12 Mio avec sa marge,
  banc Edge). Noter le nombre de tests, la taille du wasm et le temps de rendu d'une image à 1 600 %.
- [x] **Étape 4 :** écrire l'« État » : écarts, décisions prises pendant l'exécution (choix · raison
  · comment annuler), liste « à regarder à l'œil » (losanges et triangle à 880×560, un tir de
  rotation fluide, l'aperçu d'un calque à 1 600 %, le GIF de référence).
- [x] **Étape 5 : commit** `release: 0.1.6, layers that move between keys`, puis fusion dans `main`
  après la relecture de toute la branche et `verify.ps1` PASS sur le résultat.

## État

**2026-10-29 : R4b fait, relu sur toute la branche, fusionné dans `main` en avance rapide, pas
poussé.** Chiffres d'avant la vague de corrections de la relecture finale ci-dessous ; après elle :
2 740 tests (voir plus bas). `verify.ps1` : PASS (formatage, clippy, 2 732 tests,
wasm, banc Edge, dont le nouveau scénario du dessin animé). Wasm : 8 496 687 octets, marge de
4 086 225 octets sous 12 Mio. Version 0.1.6 au journal. Fichier de référence `motion.asciitect`
copié dans `packaging/web-bench/` (contrôlé par `bench_fixtures.rs` : copie exacte du fichier d'or
et ce que le programme écrit) ; la page l'ouvre, le réenregistre octet pour octet et exporte un GIF
identique à celui d'`asciitect-cli` et au GIF d'or `tests/golden/motion.gif` (5 906 octets).

**Temps de rendu** : une image d'un canevas de 200 x 100 à 1 600 % (avec 17 degrés de rotation, les
20 000 cases pleines) se compose en 0,38 ms en moyenne, 0,45 ms au pire sur 20 essais, en release
(mesuré par le test ignoré `motion_timing.rs` : `cargo test --release -p asciitect_io --test
motion_timing -- --ignored --nocapture`). Le seuil du plan est 50 ms. Banc des 1 000 images x 10
calques : les trois tests (`a_thousand_frames_build_only_the_visible_columns`, le bloc par calque
et les pistes dépliées sur chaque calque) passent en mode debug dans la suite de l'interface (829
tests, 55 s en tout) ; la comparaison chiffrée avec `main` est dans « Relecture finale de la
branche » ci-dessous.

### Relecture finale de la branche : corrections (2026-10-28)

Chaque correction a son test, vu rouge puis vert.

1. **Pelure d'oignon périmée après avoir peint un calque animé dont le dessin couvre plusieurs
   images.** `Op::SetCells` rend maintenant `Dirty::All` quand le calque a des clés et que le dessin
   touché sert à plus d'une image (les autres images le montrent ailleurs) ; sinon, la zone case par
   case reste. Le commentaire d'`onion_region` dit la nouvelle règle. Tests :
   `onion::painting_a_moving_drawing_mends_the_ghost_of_the_other_frames_of_its_block` (l'interface
   rapièce la pelure comme le canevas et la compare à une pelure neuve) et
   `blocks::painting_a_block_of_a_moving_layer_redraws_everything`.
2. **Aperçu de l'atelier de conversion : les autres calques posés à l'image 0.**
   `Document::one_frame` fige chaque piste à la valeur qu'elle a à cette image, sans clé : le
   document d'une image garde l'invariant `fits`. La valeur figée est arrondie à l'unité (pour cent,
   degré), comme le panneau l'affiche. Test :
   `conversion::one_frame_of_a_moving_layer_shows_it_where_that_frame_does`.
3. **`update_layer_at` comparait tout le calque, mouvement compris.** Il compare maintenant nom,
   visibilité et verrou seulement : une copie périmée qui ne change que le mouvement n'enregistre
   rien et laisse flotter le collage. Test :
   `animation::a_stale_copy_of_a_layer_with_the_same_flags_records_nothing`.
4. **Test ajouté** : déplacer une image hors d'un bloc d'un calque animé, puis annuler, refaire,
   annuler ; la clé suit son image et les documents sont égaux
   (`blocks::moving_a_frame_out_of_a_block_of_a_moving_layer_undoes_and_redoes_exactly`, vert du
   premier coup : rien à corriger).
5. **Calques dépliés indexés par numéro.** Les gestes de calque de la grille (ajout, suppression,
   monter, descendre, glisser) passent l'ensemble par `TimelineEdit::follow_layer`, rendu public :
   même calcul que l'historique. Test :
   `animation::the_tracks_of_a_layer_stay_open_when_it_moves_or_a_neighbour_goes`. L'annulation
   n'est pas suivie (voir plus haut).
6. **Un losange tiré suivait le pointeur au-dessus des noms.** Hors de la zone des cases, le
   pointeur est ignoré, comme pour le glisser d'images. Test :
   `animation::a_dragged_key_ignores_the_pointer_over_the_layer_names`.
7. **Les marques de glyphe absent ignoraient la pose.** `lacking_cells` demande à chaque case du
   canevas quelle case du dessin elle montre (`Pose::source_cell`) : déplacé, tourné ou agrandi, la
   marque est là où le glyphe se voit. Test :
   `canvas_overlay::tests::the_marks_of_a_moved_or_turned_layer_are_where_its_cells_show`.
8. **Journal 0.1.6** : le point 4 nomme les outils qui marchent sur un calque tourné (crayon, gomme,
   remplissage), en anglais et en français ; `CHANGELOG.md` refait.

**Banc des 1 000 images x 10 calques, rien d'animé, comparé à `main`** : nouveau test ignoré
`a_thousand_still_frames_of_ten_layers_compose_and_render` dans `motion_timing.rs` (canevas de
24 x 14, 14 cases par calque et par image ; on compose puis on rend les 1 000 images, cinq tours ;
`cargo test --release -p asciitect_io --test motion_timing -- --ignored --nocapture`). La même
fonction, copiée telle quelle dans un worktree de `main` (`102df75`, retiré ensuite), lancée en
alternance quatre fois de chaque côté. Meilleur tour, composition : branche 3,77 à 3,91 ms, `main`
3,65 à 3,83 ms ; rendu : branche 12,48 à 12,82 ms, `main` 12,38 à 12,78 ms. L'écart reste dans le
bruit de mesure (quelques pour cent au plus) : pas plus lent qu'avant quand rien n'est animé.

### Écarts à la spec (plan), tels qu'appliqués

1. Pas de `LayerId` (il naît avec R4c). Appliqué.
2. Échelle uniforme, pour cent entiers de 1 à 1 600. Appliqué.
3. Rotation en degrés entiers, de -36 000 à 36 000, sens des aiguilles d'une montre. Appliqué.
4. Ancre comptée depuis le centre du canevas, en cases. Appliqué.
5. Outils à aperçu refusés sur un calque tourné ou mis à l'échelle (voir la décision 5 ci-dessous
   pour la baguette). Appliqué.
6. Panneau « Layer » : section repliée de l'onglet Animation, sous l'aperçu. Appliqué.
7. Raccourci de Move layer : V, onzième outil. Appliqué.
8. Un losange tiré s'arrête contre un autre de la même piste. Appliqué.
9. Copy / Paste key colle sur la même propriété, à l'image courante, de n'importe quel calque.
   Appliqué.

### Décisions prises pendant l'exécution

1. **Les signatures de `Motion::get` et `Motion::set` sont typées par propriété**, avec une
   énumération `Value` à la frontière de la session. Raison : le plan ne fixait que `Property`,
   `Value` et `value_at`. Annuler : renommer, coût limité à la tâche 3.
2. **`Layer.motion` est un `Box<Motion>`** (et `TimelineEdit::Motion` porte aussi un
   `Box<Motion>`). Raison : garde `size_of::<Op>()` sous sa garde sans mettre `TimelineEdit` en
   boîte à une trentaine d'endroits. Annuler : retirer la boîte, au prix d'un `Op` plus gros.
3. **Les `tags` d'une image / d'un `MoveFrame` deviennent `Box<[Tag]>`, et les mouvements
   `Option<Box<Vec<Motion>>>`.** Raison : `Op` reste à 72 octets sous sa garde ; l'API publique de
   `TimelineEdit` n'est utilisée que par les tests du noyau et un test de la ligne de commande.
   Annuler : revenir aux types d'avant.
4. **Une ligne `value` est aussi écrite sous les clés quand la valeur de base de la piste n'est pas
   celle par défaut.** Raison : `read(write(doc)) == doc` doit tenir ; le lecteur accepte la
   grammaire plus étroite du plan. Annuler : normaliser la valeur de base morte dans le noyau et
   retirer la ligne.
5. **Sur une pose qui n'est pas une translation, toute forme de sélection est refusée, baguette
   comprise** (pas seulement le rectangle et le lasso), et le collage au clavier est refusé avec
   `Refused::PosedLayer`. Raison : l'aperçu de la baguette est un contour dessiné en cases d'écran,
   donc la raison de l'écart 5 s'y applique ; la spec (« on voit où l'on peint ») prime sur la liste
   du plan. Annuler : la baguette revient quand les contours se dessineront à travers la pose.
6. **Les outils de pinceau (crayon, gomme, remplissage, pipette) traitent une case d'écran hors du
   canevas comme `None` sur un calque posé**, comme sur un calque sans pose. Raison : même
   comportement qu'avant, rien de visible en plus. Annuler : sans objet.
7. **L'en-tête du panneau Layer est en bas de sa section, les lignes s'ouvrent vers le haut et
   l'aperçu rétrécit par le bas.** Raison : garder « rien ne bouge » (l'en-tête et le haut de
   l'aperçu restent fixes). Annuler : mettre l'en-tête au-dessus des lignes et accepter un saut.
8. **Plancher de l'aperçu à 48 pt (et non 120) à 880 x 560 quand la section Layer est ouverte.**
   Raison : la colonne mesure environ 220 pt et la section est repliée par défaut ; l'aperçu
   défile. Annuler : deux propriétés par ligne dans le panneau (à regarder à l'œil, voir la liste).

Points laissés à trier par la relecture finale (notés, pas corrigés) : l'ensemble des calques
dépliés suit maintenant les gestes de la grille (ajout, suppression, monter, descendre, glisser),
mais pas encore l'annulation d'un de ces gestes (un calque remis à sa place par Ctrl+Z peut
replier ou déplier un voisin, à régler avec `LayerId` en R4c) ; les cases de piste ignorent
l'atténuation « caché / solo » ; le panneau clone le `Motion` à chaque
repeinte quand il est ouvert et n'enregistre pas son état ouvert ; la puce de dépliage n'a pas de
nom pour les lecteurs d'écran ; `NAMES_WIDTH` a un commentaire périmé.

### À regarder à l'œil sur le PC

- Les losanges et le triangle de dépliage dans la timeline à 880 x 560 : rien ne bouge au survol,
  déplier ne déplace ni les lignes au-dessus ni l'en-tête des images.
- La section Layer ouverte à 880 x 560 : l'aperçu garde environ 48 pt et défile ; les champs X, Y,
  échelle et rotation restent lisibles et leurs noms sont annoncés.
- Des noms de calques longs à 880 x 560 : le triangle prend 14 pt, vérifier que le nom n'est pas
  coupé de façon gênante.
- Tirer une rotation (champ et outil Move layer) : le geste est fluide, tourne et grossit plus fin
  qu'une case, et ne fait qu'une étape d'annulation.
- L'aperçu d'un calque à 1 600 % : il reste net, sans saccade, et ce qui sort du canevas est coupé.
- Peindre sur un calque tourné (crayon, gomme, remplissage, pipette) : la case touchée est celle
  sous le pointeur ; Line, Rect, Ellipse, Select et Text refusent avec une phrase claire.
- Un calque verrouillé : champs, outil Move layer, losanges et collage de clé refusent.
- Supprimer l'image qui porte la seule clé d'une piste, puis annuler : la clé revient.
- Passer en cases carrées ou changer de police sur un calque tourné de 90 degrés : la pose ne
  change pas, le rendu suit.
- Le GIF de référence : ouvrir `crates/asciitect_io/tests/golden/motion.gif` et regarder le bloc
  glisser de six cases en accélérant puis freinant, en tournant d'un quart de tour.
- La version web (Edge) : ouvrir `packaging/web-bench/motion.asciitect`, lire l'animation, l'exporter
  en GIF.
