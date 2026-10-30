# R5b : effets vivants de couleur et de caractère, plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Une pile d'effets (Hue / Saturation, Levels, Replace color, Replace glyph) posée sur un calque ou un groupe sans toucher à ses cases, animable comme l'opacité, vue partout pareil (toile, aperçu, pelure, vignettes, GIF, PNG, texte), figée par Apply en une étape, enregistrée en format 7.

**Architecture:** La pile vit **dans `Motion`** (`Motion::effects`), déjà en boîte dans `Layer` : les éditions de la timeline la décalent (`shift_frames`), la validation la contrôle (`fits`), chaque édition est une `TimelineEdit::Motion`, et `LayerProperties` ne peut pas la défaire. Le cœur compose la pile d'un calque et de ses groupes en une `Chain` (tables de couleurs et remplacements de glyphes) portée par `Placed` : `posed_cell`, `merge` et `compose_cell` l'appliquent à la case lue avant la pose, donc `flatten`, `strata_rect`, `render_*` et l'export suivent sans seconde fonction. Les tables de couleurs calculées (Hue, Levels) passent par un cache borné. L'application lit la déclaration (`Param`) pour construire ses lignes et ses pistes.

**Tech Stack:** Rust 2024, egui/eframe 0.36, egui_kittest, `verify.ps1`, banc Edge.

**Spec:** `docs/superpowers/specs/2026-10-30-r5b-effets-vivants-design.md`, cadre commun `docs/superpowers/specs/2026-10-30-r5-effets-design.md`. Les lire avant toute tâche.

## Global Constraints

- **Aucune couleur créée** : toute couleur produite est la plus proche de la palette (`nearest`) ; la palette ne change pas.
- **Une seule évaluation** dans le cœur (`Document::effects_at` → `Chain`) ; l'application n'en a pas de seconde. `flatten` garde sa signature.
- **Ordre** : effets du calque (haut en bas de sa pile), puis de son groupe, puis des groupes plus extérieurs ; ensuite la pose et l'opacité. Effet éteint sauté. Case vide reste vide, canal absent reste absent.
- **Au plus 8 effets** par calque (`MAX_EFFECTS = 8`).
- **Rien ne bouge** (`steady.rs`) : aucun survol, onglet, dépliage, changement de calque ou d'image ne déplace d'autres contrôles, l'aperçu ou le dessin ; section entière utilisable à **880x560**.
- **Textes** : tout texte visible par une clé de `asciitect_text` (table anglaise seulement ; le français vient au lot suivant), rangée dans son domaine sans doublon (`EffectText` pour la section, `ErrorText` pour refus et fichiers) ; chaîne non affichée marquée `text-ok` (contrôle `crates/asciitect_app/tests/raw_text.rs`). **Jamais de tiret long** (« — », ni « – » entre espaces), contrôle `scripts/check-dashes.ps1`.
- Format : un dessin sans effet s'écrit **dans le même format qu'avant**, octet pour octet. Pas de nouvelle dépendance.
- Code et commentaires en anglais, densité voisine, en-têtes `//! ROLE:` / `INVARIANTS:` (et `WHY:` au besoin) pour tout fichier nouveau ; LF.
- Tests d'abord (échec constaté, puis code, puis vert).
- Cargo : **jamais depuis Git Bash**. Outil PowerShell : `cmd /c "powershell -NoProfile -Command "". C:\Users\micka\Desktop\Asciitect\.claude\worktrees\r5b\scripts\toolchain.ps1; Set-Location C:\Users\micka\Desktop\Asciitect\.claude\worktrees\r5b; cargo …"" > %TEMP%\r5b-out.txt 2>&1"` (puis lire le fichier). Les constructeurs de tâche ne lancent pas `verify.ps1`.
- Vérification qui fait autorité (Task 11 seulement) : depuis PowerShell, à la racine du worktree, `. ./scripts/toolchain.ps1; powershell -NoProfile -ExecutionPolicy Bypass -File verify.ps1` (le script est à la racine, pas dans `scripts/`).
- Travailler dans `C:\Users\micka\Desktop\Asciitect\.claude\worktrees\r5b` (branche `r5b-effets-vivants`). Ordre d'exécution : Tasks 1 à 7 (cœur et fichier), puis 8 à 11 (interface, banc, journal).

## Review Focus

1. **Couleur retirée de la palette** (annulation d'un ajout, `TruncatePalette`) alors qu'un Replace color la vise, ou glyphe absent de la police : l'effet laisse les cases, rien ne panique, le fichier se relit (Task 2, Task 7).
2. **Insérer, supprimer, déplacer ou inverser des images** sur un calque dont un effet a des clés : les clés suivent comme celles de l'opacité, l'annulation les remet, le document reste valide (Task 1).
3. **Solo d'un calque dans un groupe à effets** : comme pour la pose, les effets des groupes qui tiennent le calque en solo sont laissés de côté ; ceux de ses propres groupes intérieurs restent (Task 2).
4. **Apply sur un bloc de 10 images où un réglage en palier change une fois** : deux blocs, pas dix ; rendu identique à la case près sur chaque image (Task 5).
5. **Coller une clé d'opacité sur une piste de couleur** (ou l'inverse), ou une clé de choix sur un choix aux options moins nombreuses : refus ou valeur ramenée (`fit`), jamais une piste invalide (Task 4, Task 10).

---

### Task 1: Pistes de réglage et pile dans `Motion`

**Files:** Modify `crates/asciitect_core/src/motion.rs` ; Create `crates/asciitect_core/src/effects/live.rs` (déclaré par `effects.rs`, qui reste le registre) ; Modify `crates/asciitect_core/src/lib.rs` (exports), `crates/asciitect_core/src/document/timeline.rs` (rien à changer si `animated`/`fits` couvrent la pile : le vérifier par les tests).

**Interfaces:**
- Produces : `pub const MAX_EFFECTS: usize = 8;`
- `pub struct LiveEffect { pub effect: Effect, pub on: bool, pub params: Vec<Track<ParamValue>> }` (`Clone, Debug, PartialEq, Eq`), une piste par `Param` déclaré, dans l'ordre de la déclaration.
- `impl LiveEffect` : `pub fn new(effect: Effect) -> Self` (défauts, allumé, sans clé) ; `pub fn value_at(&self, param: usize, frame: usize) -> ParamValue` ; `pub fn settings_at(&self, frame: usize) -> Settings` ; `pub fn set(&mut self, param: usize, frame: Option<usize>, value: ParamValue) -> bool` (valeur ramenée par `Param::fit` ; type faux : `false`, rien ne change ; une clé neuve d'un réglage autre qu'un nombre prend `Ease::Hold`) ; `pub fn put_key(&mut self, param: usize, key: Key<ParamValue>) -> bool` (type faux : `false` ; courbe forcée à `Hold` hors nombre ; valeur `fit`) ; `pub fn is_animated(&self, param: usize) -> bool` ; `pub fn animated(&self) -> bool` ; `pub fn shift_frames(&mut self, remap: &impl Fn(usize) -> Option<usize>)` ; `pub fn fits(&self, frames: usize) -> bool` ; `pub fn glyphs(&self) -> impl Iterator<Item = GlyphId> + '_` (constantes et clés).
- `Motion` gagne `pub effects: Vec<LiveEffect>` (vide par défaut). `is_neutral` reste `*self == Self::default()` (donc faux avec une pile) ; `animated()` compte les clés d'effet ; `shift_frames` décale aussi les pistes d'effet ; `fits` exige en plus `effects.len() <= MAX_EFFECTS` et chaque `LiveEffect::fits` (autant de pistes que de réglages, valeurs qui vont à leur `Param`, clés triées avant `frames`, clés hors nombre en `Hold`).
- `Track<T>` : les méthodes qui ne mélangent pas (`key_at`, `set_key`, `shift_frames`, `remove_key`, `set_ease`, `move_key`, `holds`) passent de `T: Channels` à `T: Copy` ; `holds` prend `fits: impl Fn(T) -> bool`. `value_at`, `shown`, `freeze` gardent `Channels`.
- Évaluation d'un nombre (bloc à écrire tel quel, pas d'autre lecture) :

```rust
// Number: the curve of the keys (Track::value_at on the numbers), then on the step from min,
// then within the bounds. Anything else: the value of the last key at or before `frame`, the
// first key before it, the constant without keys.
let v = min as f64 + ((blended - min as f64) / step as f64).round() * step as f64;
ParamValue::Number((v as i32).clamp(min, max))
```

- [ ] **Step 1: Tests qui échouent** (`live.rs`, module `tests`) : `a_number_follows_its_curve` (Hue 0 à l'image 0, 180 à l'image 4 en `LINEAR` : 90 à l'image 2 ; en `EASE_IN` < 90) ; `a_number_stays_on_its_step_and_bounds` (Number de pas 5 fabriqué pour le test : 0→10 sur 4 images donne 0, 5, 5, 10, 10 ; clé posée à 999 ramenée à `max`) ; `a_colour_and_a_glyph_hold_until_the_next_key` (ReplaceColor `From` clé `ColorId(1)` image 0, `ColorId(3)` image 5 : 1 jusqu'à 4, 3 dès 5 ; avant la première clé, la première) ; `a_new_key_of_a_non_number_is_hold` ; `a_key_of_the_wrong_kind_is_refused` (`put_key(Number)` sur un `Color` : `false`, piste inchangée) ; `motion_shift_frames_moves_effect_keys` (suppression de l'image 1 : clé 3 → 2) ; `motion_fits_counts_effects` (9 effets : faux ; clé à `frames` : faux ; clé de couleur en `LINEAR` : faux) ; `motion_with_effects_is_animated_only_with_keys`.
- [ ] **Step 2: Tests de timeline** (`crates/asciitect_core/src/session/animation.rs` tests, ou `tests/effects.rs`) : `inserting_removing_moving_and_reversing_frames_shift_effect_keys` (une clé d'effet à l'image 2 suit chaque édition comme une clé d'opacité, l'annulation la remet ; `doc.validate()` passe après chaque étape) ; `shifted_motions_carry_a_stack_without_pose_keys` (calque sans clé de pose mais avec une clé d'effet : `shifted_motions` rend `Some`).
- [ ] **Step 3: Échec constaté** : `cargo test -p asciitect_core live` puis `cargo test -p asciitect_core shift_effect`.
- [ ] **Step 4: Implémenter** dans `live.rs` et `motion.rs` selon les interfaces.
- [ ] **Step 5: Verts** : `cargo test -p asciitect_core` (rien d'ancien ne change ; `op.rs` vérifie que la taille d'`Op` ne bouge pas).
- [ ] **Step 6: Commit** `feat(r5b): live effect stack and settings tracks in the motion`.

### Task 2: La chaîne d'effets, une seule évaluation

**Files:** Create `crates/asciitect_core/src/effects/chain.rs` ; Modify `crates/asciitect_core/src/effects.rs` (accès de `Prepared` pour la composition), `crates/asciitect_core/src/document/compose.rs` (`Placed`, `place`, `posed_cell`), `crates/asciitect_core/src/document.rs` (`merge`, `compose_cell`) ; Test `crates/asciitect_core/tests/live_effects.rs`.

**Interfaces:**
- Consumes : `LiveEffect::settings_at`, `prepare`, `Prepared::apply` (Task 1, R5a).
- Produces : `pub struct Chain { fg: Vec<ColorId>, bg: Vec<ColorId>, glyphs: Vec<(GlyphId, GlyphId)> }` (`Debug, PartialEq`) ; `Chain::apply(&self, cell: Cell) -> Cell` (`&self`, sans mémo : les tables couvrent la palette entière ; un id hors palette laissé tel quel ; glyphes remplacés dans l'ordre de la pile) ; `Chain::is_identity(&self) -> bool`.
- `impl Document { pub fn effects_at(&self, layer: usize, frame: usize) -> Option<Arc<Chain>> }` (`None` quand rien n'est allumé ou que tout est identité) et sa variante privée `effects_below(layer, frame, top: Option<usize>)` qui s'arrête au même `top` que `posing_below` (solo).
- `Placed` gagne `pub effects: Option<Arc<Chain>>` ; `place` le remplit ; `posed_cell(grid, posing, effects: Option<&Chain>, geo, x, y)` applique la chaîne à la case lue **avant** de tourner le glyphe ; le chemin rapide de `merge` (toutes poses identité) applique aussi la chaîne de chaque calque ; `compose_cell` applique la chaîne du calque remplacé à la case de l'aperçu.
- `pub fn placed_layer(&self, layer: usize, frame: usize) -> Placed` (pose et effets, opacité 100, sans fondu) pour les lectures d'un calque seul (pelure, surcouche de la toile).
- Cache : les tables de Hue et Levels (`Colours::Computed` de R5a) se calculent une fois par (`Transform`, empreinte de la palette : longueur et hachage de ses couleurs) dans un cache de processus borné (256 entrées, la plus ancienne sort), derrière un `Mutex` ; `Replace color` et `Replace glyph` ne passent pas par le cache.

- [ ] **Step 1: Tests qui échouent** : `a_chain_equals_the_effects_one_after_another` (pile Hue 120, Levels, Replace color, Replace glyph sur une palette de 6 couleurs : `Chain::apply` = `apply_cell` successifs, pour chaque couleur et chaque glyphe de la police) ; `an_effect_turned_off_is_skipped` ; `an_empty_cell_and_an_absent_channel_stay` ; `a_removed_colour_or_absent_glyph_changes_nothing` (Replace color vers `ColorId(9)` sur palette de 6 ; Replace glyph vers un glyphe retiré de la police) ; `the_layer_comes_before_its_groups` (calque Replace color rouge→vert, groupe Replace color vert→bleu, groupe extérieur bleu→jaune : jaune ; ordre inverse des piles : autre résultat écrit en dur) ; `a_solo_layer_leaves_out_the_groups_that_hold_it` (Review Focus 3) ; `effects_come_before_the_turn` (Replace glyph `-`→`|` sur un calque tourné de 90 : la case montre `turned_glyph` de `|`, pas `|` ni `-` tourné ; valeur écrite en dur).
- [ ] **Step 2: Tests d'égalité des chemins** (`tests/live_effects.rs`) : `flatten_render_frame_and_gif_agree_with_effects` (dessin 2 calques, groupe, Hue animé de -180 à 180 sur 4 images : pour chaque image, `render_frame` = `render_grid(flatten)` quand rien ne fond, et l'image décodée de `asciitect_io::export_gif` (palette exacte) = `render_frame` ; le test vit dans `crates/asciitect_io/tests/` s'il a besoin de l'export) ; `strata_rect_with_a_faded_layer_carries_its_effects` ; `flatten_cell_equals_flatten`.
- [ ] **Step 3: Échec constaté** : `cargo test -p asciitect_core --test live_effects`.
- [ ] **Step 4: Implémenter** `chain.rs`, `effects_at`, puis brancher `Placed` partout où il est construit (`canvas_overlay.rs:320` le construit à la main : passer par `placed_layer`, Task 3).
- [ ] **Step 5: Verts** : `cargo test -p asciitect_core -p asciitect_render -p asciitect_io` (rendu des dessins sans effet inchangé, octet pour octet).
- [ ] **Step 6: Commit** `feat(r5b): one chain of live effects in every composition`.

### Task 3: Toile, vignettes, pelure ; mesure

**Files:** Modify `crates/asciitect_app/src/canvas_overlay.rs` (lecture du calque courant et des autres par `placed_layer` et sa chaîne), `crates/asciitect_app/src/animation/grid/blocks.rs` (vignette d'un bloc : sa première image avec la chaîne), pelure d'oignon (là où elle lit une image) ; Test `crates/asciitect_io/tests/live_effects_timing.rs`, tests UI `crates/asciitect_app/tests/ui/canvas.rs`.

**Interfaces:** Consumes `Document::placed_layer`, `Placed::effects`, `Chain::apply` (Task 2). Les outils (crayon, remplissage, pipette, sélection) continuent de lire `doc.cel` : rien à changer, le vérifier par test. Une édition d'effet est une `TimelineEdit::Motion`, déjà `Dirty::All` : la toile redessine tout (décision, voir État) ; une case peinte sur un calque à effets reste `Dirty::Cells` (les effets ne dépendent pas de la place).

- [ ] **Step 1: Tests qui échouent** : UI `the_canvas_shows_the_drawing_with_its_effects` (Replace glyph `#`→`@` sur le calque courant : les pixels de la toile sont ceux de `render_region` du document, pas du `#` brut) ; `the_picker_reads_the_drawing_not_its_look` (pipette sur une case sous Replace color : la couleur brute) ; `the_fill_compares_the_drawing_cells` ; `onion_and_block_thumbnails_show_effects` ; cœur `painting_under_effects_dirties_the_cell_only`.
- [ ] **Step 2: Mesure** `a_reference_animation_with_live_effects_exports_in_bounded_time` (`#[cfg_attr(debug_assertions, ignore = "timed in release builds only")]`) : 200x100 cases, 100 images, deux calques pleins, quatre effets animés (Hue et Levels sur l'un, Replace color et Replace glyph en paliers sur l'autre), `export_gif` échelle 1 en moins de **5 s** ; durée mesurée notée dans l'État.
- [ ] **Step 3: Échec constaté, implémenter, verts** : `cargo test -p asciitect_app --test ui canvas` ; mesure : `cargo test --release -p asciitect_io --test live_effects_timing -- --nocapture`.
- [ ] **Step 4: Commit** `feat(r5b): the canvas, onion skin and thumbnails show live effects`.

### Task 4: Éditions de la pile dans la session

**Files:** Create `crates/asciitect_core/src/session/effects.rs` ; Modify `crates/asciitect_core/src/session.rs` (`Refused` : `EffectLimit` ; textes dans `asciitect_text` `ErrorText`), `crates/asciitect_core/src/session/motion.rs` (`edit_motion` réutilisé ; `take_track_to_show` rend un `TrackId`), `crates/asciitect_core/src/history.rs` (`Spot::Effect`) ; Test : module `tests` de `session/effects.rs`.

**Interfaces:**
- Produces : `pub enum TrackId { Pose(Property), Param { effect: usize, param: usize } }` (`Clone, Copy, Debug, PartialEq, Eq`) ; `Session::take_track_to_show(&mut self) -> Option<(usize, TrackId)>` (remplace le `Property` ; la grille de la Task 10 le consomme).
- `Spot::Effect { layer: usize, frame: usize, effect: usize }`.
- Sur le calque courant (`self.layer`, calque ou groupe) : `add_effect(&mut self, effect: Effect) -> Result<(), Refused>` (ajouté en bas de la pile, donc appliqué en dernier ; `Refused::EffectLimit` à 8) ; `add_effect_refusal(&self) -> Option<Refused>` (verrouillé, limite) ; `remove_effect(&mut self, index: usize) -> Result<(), Refused>` ; `move_effect(&mut self, index: usize, to: usize) -> Result<(), Refused>` ; `set_effect_on(&mut self, index: usize, on: bool) -> Result<(), Refused>` ; `set_effect_param(&mut self, index: usize, param: usize, value: ParamValue) -> Result<(), Refused>` (constante, ou clé à l'image courante si animé) ; `set_effect_param_animated(&mut self, index: usize, param: usize, animated: bool) -> Result<(), Refused>` (fige à la valeur montrée, comme `set_animated`) ; `paste_effect_key(&mut self, index: usize, param: usize, key: Key<ParamValue>) -> Result<(), Refused>`.
- Sur un calque nommé (la timeline) : `delete_effect_key(&mut self, layer, index, param, frame)`, `move_effect_key(&mut self, layer, index, param, from, to)` (borné à la dernière image), `set_effect_ease(&mut self, layer, index, param, frame, ease: Ease)` (rien pour un réglage hors nombre), tous `-> Result<(), Refused>`.
- Chaque édition passe par `edit_motion` (une étape, ou la course de `begin_motion_edit` / `finish_motion_edit` pour un glissé ou une saisie) ; un calque verrouillé refuse (`Refused::LayerLocked`) ; une édition qui ne change rien n'enregistre rien.

- [ ] **Step 1: Tests qui échouent** (avec l'aide `round_trip` de `session/motion.rs`) : `each_effect_edit_is_one_step` (ajouter, retirer, monter, descendre, éteindre, régler, animer, figer, poser, retirer et glisser une clé : chacun défait puis refait exactement) ; `a_drag_run_is_one_step` ; `the_ninth_effect_is_refused` ; `a_locked_layer_refuses_every_effect_edit` (et un calque dans un groupe verrouillé) ; `a_value_out_of_bounds_is_brought_within` ; `pasting_a_key_of_another_kind_is_refused` (Review Focus 5 ; clé de choix 2 sur un choix à 3 options gardée, sur un choix plus court ramenée par `fit`) ; `undo_of_an_effect_key_shows_its_track` (`take_track_to_show` = `(layer, TrackId::Param { .. })`) ; `grouping_restacking_and_deleting_keep_the_stack` (`group_layer`, `step_layer`, `delete_layer` puis annuler : la pile revient avec le calque) ; `layer_properties_cannot_undo_an_effect_edit` (copie de `Layer` prise avant, `update_layer` : la pile reste).
- [ ] **Step 2: Échec constaté, implémenter, verts** : `cargo test -p asciitect_core session::effects`, puis `cargo test -p asciitect_core`.
- [ ] **Step 3: Commit** `feat(r5b): edit the effect stack in the session, one undo step each`.

### Task 5: Apply (figer)

**Files:** Modify `crates/asciitect_core/src/session/effects.rs` ; `crates/asciitect_core/src/session.rs` (`Refused` : `ApplyEffectOff`, `ApplyEffectNotFirst`, `ApplyGroupHasEffects`, `ApplyLayerLocked`, avec leurs `ErrorText`) ; Test `crates/asciitect_core/tests/apply_effect.rs`.

**Interfaces:**
- Produces : `Session::apply_effect_refusal(&self, index: usize) -> Option<Refused>` ; `Session::apply_effect(&mut self, index: usize) -> Result<(), Refused>`.
- Refus, dans cet ordre : `ApplyLayerLocked` (le calque, ou pour un groupe tout calque de son `subtree`, `locked_in`) ; `ApplyEffectOff` ; `ApplyEffectNotFirst` (`index != 0`) ; `ApplyGroupHasEffects` (groupe dont un calque ou un groupe intermédiaire du `subtree`, hors lui, a un effet allumé).
- Algorithme : terminer ce qui est à moitié fait (comme `apply_filter`) ; cibles = le calque, ou chaque calque à dessin du `subtree` du groupe ; pour chaque bloc de chaque cible (`doc.block`), `settings_at(f)` pour chaque image du bloc ; les images consécutives aux réglages égaux forment un `Run` dont la grille est la grille du bloc passée par `prepare(..).apply` ; un bloc dont aucune case ne change n'est pas réécrit ; un bloc qui reste d'un seul tenant et change donne un seul `Run`. Puis la `TimelineEdit::Motion` qui retire l'effet de la pile. Le tout dans **un** `one_step`, foyer `Spot::Effect`, ops `TimelineEdit::Runs { layer, start, runs }` (bords de blocs).

- [ ] **Step 1: Tests qui échouent** : `applying_keeps_the_look_cell_for_cell` (calque de 6 images avec un bloc de 3, Hue animé : `flatten` de chaque image identique avant et après, l'effet a quitté la pile) ; `applying_is_one_step` (une annulation rend document et pile) ; `a_block_where_the_effect_varies_is_cut_where_it_changes` (bloc de 10 images, Replace color en palier qui change à l'image 4 : deux blocs 0..=3 et 4..=9 ; Review Focus 4) ; `a_block_where_the_effect_holds_stays_whole` ; `applying_on_a_group_writes_every_layer_inside` (groupes imbriqués, rendu identique, effet retiré du groupe seulement) ; refus : `an_effect_turned_off_is_not_applied`, `only_the_first_effect_is_applied`, `a_group_with_an_effect_on_inside_refuses` (y compris sur un groupe intermédiaire), `a_locked_layer_in_the_group_refuses` ; chaque refus n'écrit rien.
- [ ] **Step 2: Échec constaté, implémenter, verts** : `cargo test -p asciitect_core --test apply_effect`.
- [ ] **Step 3: Commit** `feat(r5b): apply a live effect into the cells, one step`.

### Task 6: Changer de police compte les glyphes des effets

**Files:** Modify `crates/asciitect_core/src/session/fonts.rs` (`lacking`, `replace_with_closest`) ; Test : module `tests` de `fonts.rs`.

**Interfaces:** Consumes `LiveEffect::glyphs` (Task 1). `fn lacking(cels: &[Grid], effect_glyphs: impl Iterator<Item = GlyphId>, original: &Font, font: &Font) -> BTreeMap<GlyphId, usize>` : chaque réglage (constante ou clé) qui nomme un glyphe absent compte **une** utilisation. `replace_with_closest` remplace aussi ces glyphes dans les piles (même étape).

- [ ] **Step 1: Tests qui échouent** : `a_glyph_only_an_effect_uses_is_reported_lacking` (aucune case ne l'a : la carte le contient, compte 1 par réglage) ; `replacing_with_the_closest_reaches_the_effects`.
- [ ] **Step 2: Échec constaté, implémenter, verts** : `cargo test -p asciitect_core fonts`.
- [ ] **Step 3: Commit** `feat(r5b): a font change counts the glyphs of the effects`.

### Task 7: Format 7

**Files:** Create `crates/asciitect_io/src/effectblock.rs` (`//! ROLE:` / `INVARIANTS:` comme `motionblock.rs`) ; Modify `crates/asciitect_io/src/project.rs` (choix du format, lecture après les lignes de motion, `header(.., 7)`, doc de `write_project`), `crates/asciitect_text` (`ErrorText::FileEffectLine { text }`, `FileEffectParam { text }`) ; Test : module `tests` de `project.rs` et `effectblock.rs`.

**Interfaces:**
- Lignes, après les lignes `value`/`key` d'un calque, pile de haut en bas :

```text
effect <id> <on|off>
param <index> value <token>
param <index> key <frame> <token> <curve>
```

  `<token>` : nombre entier ; couleur = id entier ; glyphe = id entier ou `-` (non choisi) ; choix = indice ; interrupteur `on`/`off`. Une ligne `value` seulement quand la constante diffère du défaut ; les `key` ensuite, images strictement croissantes ; courbe parmi `CURVES`, toujours `hold` hors nombre.
- `pub(crate) fn write_effects(out: &mut String, effects: &[LiveEffect])`, `pub(crate) fn needs_format_7(motion: &Motion) -> bool` (`!motion.effects.is_empty()`), `pub(crate) struct EffectsRead { pub effects: Vec<LiveEffect>, pub furthest: Vec<(usize, usize)> }` avec `fn line(&mut self, lines: &mut Lines) -> Result<(), FormatError>`.
- Format : 7 si une pile n'est pas vide, testé **avant** le 6 ; sinon la règle d'aujourd'hui (un dessin sans effet garde son format). Lecture : formats 1 à 6, piles vides ; id inconnu → `ErrorText::FileNeedsNewer { kind: Project, version: 7 }` (même message qu'un format plus récent) ; format 8 refusé ; valeur hors bornes ramenée (`Param::fit`) ; courbe autre que `hold` sur un réglage hors nombre lue comme `hold` ; indice de réglage inconnu ou jeton illisible → `FileEffectParam` ; plus de 8 effets → refus par la validation du document ; clé au-delà de la dernière image → `FileMotionFrame` (même chemin `furthest`).

- [ ] **Step 1: Tests qui échouent** : `format_7_round_trips_constants_keys_off_and_groups` (écrire, relire, `==`, réécrire octet pour octet) ; `formats_1_to_6_open_with_empty_stacks` (fichiers existants des tests) ; `a_drawing_without_effects_keeps_its_format` (format 1, 5, 6 inchangés) ; `an_unknown_effect_is_refused_as_newer` ; `format_8_is_refused` (remplace `format_7_is_refused` et la ligne « format 7 » de la table des erreurs, qui devient « format 8 ») ; `a_value_out_of_bounds_is_brought_within` ; `a_key_past_the_last_frame_is_refused` ; `a_glyph_or_colour_the_drawing_lacks_reads` (Review Focus 1).
- [ ] **Step 2: Échec constaté, implémenter, verts** : `cargo test -p asciitect_io`, puis `cargo test -p asciitect_cli` s'il lit les projets.
- [ ] **Step 3: Commit** `feat(r5b): format 7 keeps the effect stacks`.

### Task 8: Onglets Layer | Effects et lignes d'effet

**Files:** Modify `crates/asciitect_app/src/layer_panel.rs` (en-tête en deux onglets, même chevron, même hauteur ouverte) ; Create `crates/asciitect_app/src/effects_panel.rs` (pile du calque courant) ; Modify `crates/asciitect_app/src/layout.rs` (~285 : le `Panel::bottom("layer_panel")` reste, l'aperçu garde sa taille), `crates/asciitect_app/src/icons.rs` (œil, déplier, menu si absents), `crates/asciitect_text/src/keys/effects.rs` et `en/effects.rs` ; Test `crates/asciitect_app/tests/ui/effects_panel.rs` (déclaré dans `tests/ui/main.rs`), `tests/ui/steady.rs`.

**Interfaces:**
- `LayerPanel { pub open: bool, pub tab: SectionTab }`, `pub enum SectionTab { Layer, Effects }` ; l'onglet Effects affiche le nombre d'effets du calque courant (`EffectText::EffectsTab { count }`). Hauteur ouverte des deux onglets = celle des cinq lignes de Layer ; Effects défile dans sa zone (`ScrollArea`) au-delà.
- Une ligne par effet : œil (`set_effect_on`), nom (`decl().name`), bouton qui déplie ses réglages (état gardé par `(layer, index)` dans `EffectsPanel`), menu : monter, descendre, retirer, **Apply** (grisé avec la raison de `apply_effect_refusal`). **Add effect** ouvre la liste de `registry()` (mêmes noms que Filters), grisé avec la raison de `add_effect_refusal`. Calque verrouillé : tout grisé, à sa place, raison au survol. Onglet Animation seulement.
- Nouvelles clés (`EffectText`), sans doublon d'une phrase existante (réutiliser `LayerText::Section` pour « Layer », `EffectText` des noms d'effets, une phrase « Apply » ou « Move up » si un domaine l'a déjà) : `EffectsTab { count }`, `AddEffect`, `AddEffectTip`, `ShowEffect`, `HideEffect`, `UnfoldSettings`, `FoldSettings`, `EffectMenu`, `MoveUp`, `MoveDown`, `Remove`, `ApplyEffectTip` ; refus dans `ErrorText` (Tasks 4 et 5).

- [ ] **Step 1: Tests qui échouent** : `the_effects_tab_counts_the_stack` ; `add_effect_lists_the_registry_and_adds_one` ; `the_eye_turns_an_effect_off_and_on` ; `up_down_remove_and_apply_from_the_menu` (une étape chacun) ; `add_effect_is_greyed_at_eight_with_its_reason` ; `apply_is_greyed_with_its_reason` (éteint, pas en tête, groupe à effets) ; `a_locked_layer_greys_the_section_in_place` ; `the_whole_section_works_at_880_by_560` (huit effets, un déplié : chaque contrôle atteignable par défilement, rien hors de la fenêtre) ; `steady.rs` : `switching_section_tabs_moves_nothing`, `unfolding_an_effect_moves_nothing`, `changing_layer_or_frame_with_effects_moves_nothing`, `hovering_an_effect_row_moves_nothing`.
- [ ] **Step 2: Échec constaté, implémenter, verts** : `cargo test -p asciitect_app --test ui effects_panel`, `cargo test -p asciitect_app --test ui steady`, `cargo test -p asciitect_app --test raw_text`.
- [ ] **Step 3: Commit** `feat(r5b): Layer and Effects tabs, one row per effect`.

### Task 9: Réglages dépliés et losanges

**Files:** Create `crates/asciitect_app/src/effect_fields.rs` (les champs par `Param` sortis de `filters.rs` : nombre, couleur par la palette, glyphe par la planche des glyphes de R5a, choix, interrupteur) ; Modify `crates/asciitect_app/src/filters.rs` (les utilise, sans changement visible), `crates/asciitect_app/src/effects_panel.rs`, `crates/asciitect_app/src/layer_panel.rs` (`diamond`, `paint_diamond` partagés) ; Test `tests/ui/effects_panel.rs`, `tests/ui/filters.rs` (inchangé, doit rester vert).

**Interfaces:**
- `pub(crate) fn param_field(ui: &mut Ui, id: Id, param: &Param, value: ParamValue, palette: &Palette, font: &Font, enabled: bool) -> FieldChange` avec `pub(crate) enum FieldChange { None, Started, Value(ParamValue), Finished }` (début et fin d'un glissé ou d'une saisie pour `begin_motion_edit` / `finish_motion_edit`) ; un seul code pour tous les effets, construit depuis la déclaration.
- Une ligne par réglage : nom, champ, losange (vide : animer ; plein : figer ; clé à l'image courante : marqué, comme Layer, clés de `LayerText` réutilisées ou `EffectText::AnimateParam` / `FreezeParam` si la phrase diffère). Le champ montre `value_at(param, frame)` et écrit par `set_effect_param`.

- [ ] **Step 1: Tests qui échouent** : `unfolded_rows_come_from_the_declaration` (Hue : trois nombres et un choix ; Replace glyph : deux boutons de glyphe) ; `a_number_drag_is_one_undo_step` ; `typing_a_value_is_one_undo_step` ; `the_glyph_button_opens_the_filters_glyph_sheet` ; `the_diamond_animates_then_freezes_a_setting` ; `values_follow_the_current_frame` ; `filters_panel_unchanged` (tests de `filters.rs` existants verts).
- [ ] **Step 2: Échec constaté, implémenter, verts** : `cargo test -p asciitect_app --test ui effects_panel filters`.
- [ ] **Step 3: Commit** `feat(r5b): effect settings built from the declaration, with diamonds`.

### Task 10: Pistes d'effet dans la timeline

**Files:** Modify `crates/asciitect_app/src/animation/grid.rs` (`Line::Track(usize, TrackId)`, `lines`), `crates/asciitect_app/src/animation/grid/keys.rs` (nom de piste, losanges, glisser, menu, copier-coller) ; `asciitect_text` (`TimelineText::EffectTrack { effect: String, param: String }` ou dans `EffectText`) ; Test `tests/ui/animation.rs` et tests unitaires de `grid.rs`.

**Interfaces:**
- Consumes `TrackId` (Task 4), `delete_effect_key`, `move_effect_key`, `set_effect_ease`, `paste_effect_key`.
- Sous les cinq pistes de pose d'un calque déplié : une piste par réglage **animé** de ses effets, dans l'ordre de la pile puis de la déclaration, nommée « effet : réglage » ; un réglage non animé n'a pas de piste.
- `pub(super) enum CopiedKey { Pose(Property, Key<Value>), Param(Key<ParamValue>) }` ; coller une clé de pose sur une piste d'effet (ou l'inverse) est refusé (collage grisé) ; le menu de courbe n'existe que pour un réglage nombre.

- [ ] **Step 1: Tests qui échouent** : `an_unfolded_layer_lists_its_animated_effect_settings` (unitaire sur `lines`) ; `dragging_an_effect_key_moves_it_one_step` ; `copy_and_paste_an_effect_key` ; `a_pose_key_does_not_paste_on_an_effect_track` ; `a_non_number_track_has_no_curve_menu` ; `undo_unfolds_the_effect_track`.
- [ ] **Step 2: Échec constaté, implémenter, verts** : `cargo test -p asciitect_app --test ui animation`, `cargo test -p asciitect_app animation::grid`.
- [ ] **Step 3: Commit** `feat(r5b): effect settings as tracks in the timeline`.

### Task 11: Banc Edge, journal, vérification

**Files:** Modify `packaging/web-bench/files.mjs` (scénario au style de celui de R5a, `CLICKS` relus sur la page), ajouter `packaging/web-bench/effects.asciitect` (format 7) ; `changelog.json`, `CHANGELOG.md`, `Cargo.toml`, `Cargo.lock`.

- [ ] **Step 1: Banc** : (a) `a drawing with live effects is saved again byte for byte, its GIF export is that of asciitect-cli` (fichier `effects.asciitect` : Hue animé sur un calque, Replace glyph sur un groupe) ; (b) au clic, selon la spec : dessiner quelques `#`, onglet Animation, Effects, Add effect, Hue / Saturation, animer la teinte (-180 à l'image 0, 180 à la dernière), Ctrl+S, rouvrir, rendu de deux images par `asciitect-cli render` différent entre elles et égal à celui de la page ; puis Apply, enregistrer, `export-text` : les cases ont changé, la pile est vide (plus de ligne `effect`). Lancer le banc seul.
- [ ] **Step 2: Journal** `changelog.json` **0.1.12** (`en`, `fr`, ton détendu, sans jargon ni tiret long) : effets vivants posés sur un calque ou un groupe, animables, figés par Apply. `Cargo.toml` 0.1.12, `cargo update -w`, `node scripts/changelog.mjs write` puis `check`.
- [ ] **Step 3: Vérification** : `. ./scripts/toolchain.ps1; powershell -NoProfile -ExecutionPolicy Bypass -File verify.ps1` → PASS ; noter tests, taille du wasm et marge sous 12 Mio, mesure de la Task 3 dans l'État.
- [ ] **Step 4: Commit** `release: 0.1.12, live effects`.

## État

2026-10-30 : **fait**, tâches 1 à 11 sur la branche `r5b-effets-vivants`, version **0.1.12**.
`verify.ps1` PASS (3 099 tests, banc Edge compris : 512 s pour le banc entier), wasm 9 262 612
octets (marge 3 320 300 sous 12 Mio). Export GIF de l'animation de référence (200x100 cases,
100 images, quatre effets animés sur deux calques) : 2,4 s en release, seuil 5 s.

Relecture indépendante : sept défauts réels, tous corrigés avec un test vu en échec :
toile pas redessinée après la retouche d'un glyphe visé par Replace glyph (la démo phare) ou
après l'ajout ou le retrait d'une couleur ; collage flottant en solo montré sans les effets ;
chaîne d'effets construite case par case (désormais une fois par image, compteur
`effects::chain_builds()` contrôlé dans le cœur, le rendu et l'application) ; table de couleurs
en O(n²) remplacée par un calcul à la demande (65 536 couleurs : 2 entrées calculées) ; Apply
refusé pendant l'essai d'une police (`ApplyFontTrial`) ; menu d'une ligne caché par la barre de
défilement quand les réglages sont dépliés (`theme::scroll_in_lane`).

Défaut ancien trouvé en route et corrigé : à 880x560, l'aperçu de l'onglet Animation débordait
de 8 points sur la section du bas (hauteur minimale par défaut de la `ScrollArea`) ; les lignes de
Layer sont maintenant à leur vraie hauteur (2,5 points plus bas qu'avant, rien ne bouge à
l'usage).

Écarts au plan : l'interpolation par pas se teste sur 5 images ; un 9e effet dans un fichier est
refusé par la lecture (`EffectLimit`) ; clé `ErrorText::FileEffectOrder` ajoutée ; Apply joint
les images voisines dont le dessin écrit est identique ; les choix s'affichent en liste dans la
colonne étroite ; le banc anime la teinte sur trois images (-180 et 180 se ressemblent) et glisse
le curseur au-delà de ses bouts plutôt que de viser un pixel.

### À regarder à l'œil

- Onglets Layer | Effects à la taille de ta fenêtre et à 880x560 : rien ne bouge en changeant
  d'onglet, de calque ou d'image ; Add effect entier sous l'aperçu.
- Hue animé de -180 à 180 sur un dessin coloré, en lecture ; puis Apply : le dessin ne change pas.
- La démo phare : un Replace glyph allumé, retoucher le glyphe d'arrivée pendant la lecture.
- Un effet sur un groupe, puis éteint, rangé, retiré, chaque fois annulé.
- Les pistes d'effet dans la timeline : glisser une clé, copier, coller sur un autre réglage.
- Enregistrer, rouvrir, et ouvrir le fichier dans la version web (Edge).

### Décisions prises seul en écrivant ce plan (à revoir si besoin)

- **Pile dans `Motion`** (champ `effects`) plutôt qu'un champ de plus dans `Layer` : décalages, validation, étape d'historique et protection contre `LayerProperties` viennent seuls. Annuler : un `Box<Vec<LiveEffect>>` dans `Layer`, une `TimelineEdit::Effects` et des `Motions` élargies.
- **Toile entièrement redessinée** à chaque édition d'effet (`Dirty::All`, comme toute édition de mouvement) au lieu des seules tuiles du calque : exact et déjà en place ; à affiner si la mesure ou la lecture le demande.
- **Cache de processus** des tables de couleurs (Hue, Levels), borné à 256 entrées, plutôt qu'un cache dans `Document` : `Document` garde `Eq`, `Clone` et `flatten` sa signature.
- **Apply regroupe les images consécutives aux réglages égaux** en un bloc (la spec dit « blocs d'une image ») : même rendu, moins de dessins. Annuler : un bloc par image dès que l'effet varie.
- **Un id d'effet inconnu** donne le message de format plus récent avec « format 7 ». Annuler : une clé d'erreur qui nomme l'effet.
- **Une teinte qui fait un tour entier** s'anime de -180 à 180 : la borne de Hue reste celle de R5a (-180 à 180), la spec parle de « 0 à 360 ».
- **Glyphe d'effet absent de la nouvelle police** : compte une utilisation par réglage dans le message des caractères manquants, et « remplacer par le plus proche » l'atteint aussi.
