# R5c, effets de mouvement : plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** quatre effets vivants de plus (Wave, Jitter, Scatter, Trails) qui déplacent les cases d'un calque sans toucher au dessin, rejouables au bit près, visibles partout où le dessin se voit.

**Architecture:** un effet de mouvement transforme la grille d'un calque à une image (`Grid -> Grid`), là où un effet de R5b transforme une case. Le cœur évalue la pile entière d'un calque une fois par composition et range la grille obtenue dans `Placed.moved` ; tous les lecteurs d'une composition lisent cette grille au lieu du dessin. Un calque sans effet de mouvement allumé garde le chemin d'aujourd'hui (`Placed.effects`, chaîne par case), inchangé.

**Tech Stack:** Rust (crates `asciitect_core`, `asciitect_io`, `asciitect_render`, `asciitect_app`, `asciitect_text`), egui, banc Edge (`packaging/web-bench`), `verify.ps1`.

**Spec:** `docs/superpowers/specs/2026-11-11-r5c-effets-de-mouvement-design.md` (la section « Précisions » l'emporte sur le reste). Socle : `docs/superpowers/specs/2026-10-30-r5b-effets-vivants-design.md`.

## Global Constraints

- Branche `r5c-mouvement`, worktree `.claude/worktrees/r5c` (rien de non commité dans le dossier principal). Fusion dans `main` en fin de lot, après `verify.ps1` PASS sur le résultat ; pas de push.
- Tout le calcul d'un effet de mouvement est **entier** : aucun `f32`/`f64`, aucune fonction mathématique de la machine, dans `noise.rs`, `effects/moving.rs`, `effects/trails.rs`.
- `f` est l'indice d'image **à partir de 0**.
- Arrondi partout : au plus proche, la demie s'éloignant de zéro (`noise::scaled`).
- Les valeurs gelées (tirage, table de sinus) ne se « mettent à jour » jamais une fois écrites.
- Ids stables : `wave`, `jitter`, `scatter`, `trails`. Format de fichier **8** seulement si un effet de mouvement est présent.
- Aucun texte en dur : clés `asciitect_text` (anglais et français dans le même lot), aucun tiret long, chaîne non affichée marquée `text-ok`.
- Rien ne bouge (`steady.rs`), section utilisable à 880x560.
- Code et commentaires en anglais, docs en français. Commits fréquents, un par étape verte.
- Version du lot : **0.1.23** (`Cargo.toml` est à 0.1.22) ; entrée dans `changelog.json`, puis `node scripts/changelog.mjs write`.
- Vérification qui fait autorité : `powershell -NoProfile -ExecutionPolicy Bypass -File verify.ps1`.

## Review Focus

1. Grille minuscule (1x1, une ligne, une colonne) ou calque entièrement vide sous chacun des quatre effets : pas de panique, résultat de même taille. Test en tâche 3 et 4.
2. Grandes valeurs : image 999, Speed à -400 ou 400 animé, Wavelength 2 et 200, coordonnées 199 : pas de débordement (somme et phase en `i64`, division vers le bas pour les négatifs). Test en tâche 3.
3. Animation d'une seule image, ou image 0, avec Trails Length 8 : rien avant l'image 0, pas de lecture hors bornes. Test en tâche 4.
4. Deux Trails dans la même pile, ou Trails dans la pile d'un groupe et dans celle d'un calque : coût borné, pas de récursion sans fin. Test en tâche 5.
5. Changer la taille du canevas, dupliquer ou supprimer une image, annuler un Apply sur un calque qui porte un effet de mouvement : le rendu suit, aucune grille périmée affichée. Test en tâche 5 (taille, images) et 6 (annulation).

## Fichiers

| Fichier | Rôle |
|---|---|
| `crates/asciitect_core/src/noise.rs` (nouveau) | tirage entier gelé, table de sinus, arrondi |
| `crates/asciitect_core/src/density.rs` | expose la trame Bayer entière |
| `crates/asciitect_core/src/effects.rs` | quatre effets au registre, marque « paliers » d'un nombre, `Effect::moves` |
| `crates/asciitect_core/src/effects/moving.rs` (nouveau) | Wave, Jitter, Scatter : `Grid -> Grid` |
| `crates/asciitect_core/src/effects/trails.rs` (nouveau) | Trails |
| `crates/asciitect_core/src/effects/stack.rs` (nouveau) | évaluation d'une pile mêlée (couleur et mouvement) à une image |
| `crates/asciitect_core/src/effects/live.rs` | nombre en paliers, `LiveEffect::travel` |
| `crates/asciitect_core/src/document/compose.rs`, `document.rs` | `Placed.moved`, lecture unique de la grille d'un calque placé |
| `crates/asciitect_core/src/session/effects.rs` | Apply d'un effet de mouvement |
| `crates/asciitect_core/src/session/*` (salissure) | calque entier sali sous un effet de mouvement |
| `crates/asciitect_render/src/*` | lit la grille placée (vignettes, strates, réduit) |
| `crates/asciitect_io/src/effectblock.rs`, `project.rs` | format 8 |
| `crates/asciitect_text/src/{keys,en,fr}/effects.rs` | textes |
| `crates/asciitect_app/src/effects_panel.rs`, `filters.rs`, `animation/grid/keys.rs`, toile | liste en deux groupes, exclusion de Filters, graine sans courbe, geste sans mouvement |

---

### Task 1 : hasard gelé, sinus entier, trame exposée

**Files:**
- Create: `crates/asciitect_core/src/noise.rs` ; Modify: `crates/asciitect_core/src/lib.rs` (`pub mod noise;`), `crates/asciitect_core/src/density.rs`

**Interfaces (Produces):**
- `pub fn draw(seed: u32, x: i32, y: i32, step: u32, channel: u8) -> i32` : fraction de -1000 à 1000 compris.
- `pub fn sine(phase: u8) -> i32` : `1024 x sin(2 pi phase / 256)`, lu dans `static SINE: [i16; 256]`.
- `pub fn scaled(num: i64, den: i64) -> i32` : `num / den` arrondi au plus proche, demie loin de zéro (`den > 0`).
- `pub fn bayer(x: u32, y: u32) -> u8` dans `density.rs` : `BAYER[(y & 3)][(x & 3)]` ; `swing` l'appelle.

- [ ] **Step 1 : tests qui échouent** (module `tests` de `noise.rs`)

```rust
#[test] fn sine_hits_the_quarter_turns() {
    assert_eq!([sine(0), sine(64), sine(128), sine(192)], [0, 1024, 0, -1024]);
    assert_eq!(sine(32), 724);
    for p in 0..=255u8 { assert_eq!(sine(p), -sine(p.wrapping_add(128))); }
}
#[test] fn scaled_rounds_half_away_from_zero() {
    assert_eq!([scaled(1, 2), scaled(-1, 2), scaled(3, 2), scaled(-3, 2), scaled(1, 3), scaled(0, 5)], [1, -1, 2, -2, 0, 0]);
}
#[test] fn a_draw_stays_in_its_bounds_and_depends_on_every_input() {
    // 10 000 draws over seeds, cells, steps, channels: all within -1000..=1000, both signs seen,
    // and changing any one input alone changes at least one draw of a row of 64.
}
#[test] fn the_draws_are_frozen() {
    // WHY: saved animations replay these numbers; never update this test.
    assert_eq!(FROZEN, [draw(0,0,0,0,0), draw(1,0,0,0,0), draw(0,1,0,0,0), draw(0,0,1,0,0),
                        draw(0,0,0,1,0), draw(0,0,0,0,1), draw(999,199,99,499,1), draw(7,-3,-5,2,0)]);
}
```

- [ ] **Step 2 :** `cargo test -p asciitect_core noise` : échec de compilation.
- [ ] **Step 3 : écrire `noise.rs`.** Tirage : mélange entier 32 bits sans état (les cinq entrées repliées une à une par multiplication par une constante impaire, rotation et xor, puis un mélange final), ramené par `(h % 2001) as i32 - 1000`. `SINE` : 256 littéraux engendrés une fois par un script hors dépôt (`round(1024*sin(2*pi*i/256))`) et collés ; aucun flottant à l'exécution. `FROZEN` : lancer une fois, coller les huit valeurs obtenues en littéraux, ne plus y toucher.
- [ ] **Step 4 :** `cargo test -p asciitect_core noise density` : PASS.
- [ ] **Step 5 :** commit `feat(core): frozen integer noise, sine table and bayer level`.

### Task 2 : les quatre effets au registre, textes, nombre en paliers

**Files:**
- Modify: `crates/asciitect_core/src/effects.rs`, `effects/live.rs`, `crates/asciitect_text/src/keys/effects.rs`, `en/effects.rs`, `fr/effects.rs`, `crates/asciitect_app/src/animation/grid/keys.rs` (menu de courbe)
- Test: modules `tests` de `effects.rs` et `live.rs`

**Interfaces (Produces):**
- `Effect::{Wave, Jitter, Scatter, Trails}` après les quatre existants ; `Effect::ALL: [Effect; 8]` ; `REGISTRY: [EffectDecl; 8]`.
- `pub fn moves(self) -> bool` sur `Effect` (vrai pour les quatre nouveaux).
- `Param::Number` gagne `held: bool` (faux sur les nombres existants) ; `Param::is_held(&self) -> bool` (vrai aussi pour toute sorte autre que nombre).
- Indices des réglages (constantes `pub` dans `effects.rs`, module `at`) :
  `wave::{DIRECTION, AMPLITUDE, WAVELENGTH, SPEED}` = 0..3 ; `jitter::{UNIT, AMOUNT, HOLD, SEED}` = 0..3 ; `scatter::{AMOUNT, DISTANCE, DIRECTION, SEED}` = 0..3 ; `trails::{LENGTH, FADE}` = 0..1.

Déclarations (ordre = ordre dans le fichier, valeurs de la spec) :

| Effet | Réglage | Sorte | min | max | pas | défaut | unité |
|---|---|---|---|---|---|---|---|
| wave | Direction | Choice [Rows, Columns] | | | | 0 | |
| wave | Amplitude | Number | 0 | 16 | 1 | 2 | Plain |
| wave | Wavelength | Number | 2 | 200 | 1 | 12 | Plain |
| wave | Speed | Number | -400 | 400 | 1 | 50 | Hundredths |
| jitter | Unit | Choice [Layer, Rows, Cells] | | | | 0 | |
| jitter | Amount | Number | 0 | 8 | 1 | 1 | Plain |
| jitter | Hold | Number, `held` | 1 | 20 | 1 | 2 | Plain |
| jitter | Seed | Number, `held` | 0 | 999 | 1 | 0 | Plain |
| scatter | Amount | Number | 0 | 100 | 1 | 50 | Percent |
| scatter | Distance | Number | 1 | 64 | 1 | 12 | Plain |
| scatter | Direction | Choice [All, Up, Down, Left, Right] | | | | 0 | |
| scatter | Seed | Number, `held` | 0 | 999 | 1 | 0 | Plain |
| trails | Length | Number, `held` | 1 | 8 | 1 | 3 | Plain |
| trails | Fade | Choice [Solid, Thin out] | | | | 1 | |

(Hold et Length en paliers : un nombre d'images n'a pas de valeur intermédiaire utile ; décision de plan. Vérifier dans `effect_fields.rs` que `Unit::Percent` affiche 50 comme « 50 % » ; sinon prendre l'unité qui le fait.)

Textes (clé `EffectText`, anglais, français) ; réutiliser une clé existante quand la phrase y est déjà (règle « sans doublon ») :

| Clé | en | fr |
|---|---|---|
| GroupColour | Color and glyph | Couleur et glyphe |
| GroupMotion | Motion | Mouvement |
| Wave / Jitter / Scatter / Trails | Wave / Jitter / Scatter / Trails | Vague / Tremblement / Dispersion / Traînées |
| Direction, Rows, Columns | Direction, Rows, Columns | Direction, Lignes, Colonnes |
| Amplitude, Wavelength, Speed | Amplitude, Wavelength, Speed | Amplitude, Longueur d'onde, Vitesse |
| Moves, WholeLayer, Cells | Unit, Layer, Cells | Unité, Calque, Cases |
| Amount, Hold, Seed, Distance | Amount, Hold, Seed, Distance | Force, Tenue, Graine, Distance |
| All, Up, Down, Left, Right | All, Up, Down, Left, Right | Toutes, Haut, Bas, Gauche, Droite |
| Length, Fade, Solid, ThinOut | Length, Fade, Solid, Thin out | Longueur, Estompe, Plein, Troué |

- [ ] **Step 1 : tests qui échouent**

```rust
#[test] fn the_registry_holds_the_four_motion_effects() {
    let ids: Vec<_> = registry().iter().map(|d| d.id).collect();
    assert_eq!(ids, ["hue","levels","replace-color","replace-glyph","wave","jitter","scatter","trails"]);
    assert!(Effect::ALL.iter().all(|e| e.decl().effect == *e));
    assert_eq!(Effect::ALL.iter().filter(|e| e.moves()).count(), 4);
}
#[test] fn the_motion_defaults_are_the_ones_of_the_spec() { /* one assert per row of the table above, through decl().defaults() */ }
// live.rs
#[test] fn a_held_number_keeps_its_last_key() {
    // jitter Seed keyed 0 at frame 0 and 10 at frame 10 with Ease::Linear: value_at(SEED, 5) == Number(0)
}
```

- [ ] **Step 2 :** lancer, voir l'échec.
- [ ] **Step 3 :** enum, registre, `moves`, `held` (dans `value_of` : un nombre `held` prend `track.held(frame)` puis `fit`), textes en et fr. Dans la timeline (`animation/grid/keys.rs`), le menu de courbe d'une clé se ferme sur `Param::is_held` au lieu de « n'est pas un nombre ». `prepare` rend l'identité pour un effet qui `moves` (il ne passe jamais par la chaîne par case).
- [ ] **Step 4 :** `cargo test -p asciitect_core effects && cargo test -p asciitect_text && cargo test -p asciitect_app --test raw_text` : PASS (le contrôle de traduction voit les nouvelles clés dans les deux langues).
- [ ] **Step 5 :** commit `feat(effects): declare wave, jitter, scatter and trails`.

### Task 3 : Wave, Jitter, Scatter

**Files:**
- Create: `crates/asciitect_core/src/effects/moving.rs` ; Modify: `effects.rs` (`mod moving;`), `effects/live.rs`
- Test: `crates/asciitect_core/tests/motion_effects.rs` (nouveau)

**Interfaces:**
- Consumes: `noise::{draw, sine, scaled}`, indices `at::*`.
- Produces:
  - `pub fn moved(effect: Effect, settings: &Settings, frame: usize, travel: i64, grid: &Grid) -> Grid` (`effect` parmi Wave, Jitter, Scatter ; tout autre : copie).
  - `pub fn stays(effect: Effect, settings: &Settings) -> bool` : vrai quand l'effet ne déplace rien quel que soit le dessin (Amplitude 0, Amount 0).
  - `LiveEffect::travel(&self, frame: usize) -> i64` : somme de Speed aux images `0..frame` pour Wave, 0 sinon.

Règles fixées ici (elles complètent la spec) :
- Écriture **vers l'avant** : la sortie part vide ; on parcourt les cases d'origine ligne par ligne du haut, de gauche à droite, et chaque case non vide s'écrit à sa destination si elle est dans la grille ; une écriture plus tardive remplace la précédente (c'est la règle « origine la plus basse puis la plus à droite gagne »).
- Wave, ligne `y` (Rows) : `phase = (((y*100 - travel) * 256).div_euclid(100 * wavelength)).rem_euclid(256)`, en `i64` ; `dx = scaled(amplitude * sine(phase), 1024)` ; Columns : même chose avec `x`, et `dy`.
- Jitter : `step = frame / hold` ; position de tirage `(0,0)` Layer, `(0,y)` Rows, `(x,y)` Cells ; `dx = scaled(draw(seed, px, py, step, 0) * amount, 1000)`, `dy` de même avec le canal 1 ; en Rows `dy = 0`.
- Scatter : `step = 0` ; `fx = draw(seed, x, y, 0, 0)`, `fy = draw(seed, x, y, 0, 1)` ; All : `dx = scaled(fx * distance * amount, 100_000)`, `dy` de même ; Up, Down, Left, Right : une seule fraction `m = 1 + |f| * 999 / 1000` (de 1 à 1000 ; `f` vaut `fy` pour Up et Down, `fx` pour Left et Right), et le déplacement sur cet axe vaut `scaled(sens * m * distance * amount, 100_000)` (`sens` : -1 pour Up et Left, +1 pour Down et Right) ; l'autre axe à 0.

- [ ] **Step 1 : tests qui échouent** (`tests/motion_effects.rs`, avec une aide `grid(rows: &[&str]) -> Grid` : un caractère par case, `.` vide, et `rows(&Grid) -> Vec<String>`)

```rust
#[test] fn a_wave_slides_each_row_by_its_sine() {
    // Amplitude 2, Wavelength 4, Speed 0, frame 0, 4 rows of "..ab..": offsets 0, +2, 0, -2
    assert_eq!(rows(&wave(2, 4, 0, 0, &g)), ["..ab..", "....ab", "..ab..", "ab...."]);
}
#[test] fn a_wave_travels_towards_growing_rows() {
    // same, travel 100 (Speed 100, frame 1): offsets -2, 0, +2, 0
}
#[test] fn a_wave_by_columns_slides_columns() { /* transpose of the first case */ }
#[test] fn a_cell_pushed_out_of_the_grid_is_gone_and_nothing_wraps() { /* "ab" at the right edge, offset +2: row empty */ }
#[test] fn zero_amplitude_or_amount_leaves_the_grid_as_it_is() { /* the three effects; stays() is true */ }
#[test] fn a_jitter_holds_its_draw_for_hold_frames_and_stays_within_amount() {
    // Unit Layer, Amount 3, Hold 4: frames 0..=3 equal, the shift between source and result is one
    // (dx, dy) with |dx| <= 3 and |dy| <= 3; over frames 0..40 at least two different shifts.
}
#[test] fn a_jitter_by_rows_never_moves_a_cell_up_or_down() {}
#[test] fn a_jitter_scales_a_held_draw_with_the_amount() { /* Amount 2 then 4 at the same step: the shift doubles, to the rounding */ }
#[test] fn a_scatter_moves_each_cell_along_a_straight_line() {
    // one cell, Distance 20, All: positions at Amount 0, 25, 50, 75, 100 are origin + scaled(f * 20 * a, 100_000)
    // for the frozen draw f; successive positions never step back on either axis.
}
#[test] fn a_scatter_up_keeps_the_column_and_never_goes_down() {}
#[test] fn of_two_cells_landing_on_one_the_lower_then_righter_origin_wins() {
    // found by scanning seeds 0..1000 on a full 8x8 grid for a collision; asserts the winner.
}
#[test] fn a_cell_keeps_its_glyph_colour_and_background_together() {}
#[test] fn tiny_and_empty_grids_come_out_the_same_size() { /* 1x1, 1xN, Nx1, all empty; the three effects */ }
#[test] fn far_frames_and_extreme_speeds_do_not_overflow() { /* frame 999, travel +-400*999, Wavelength 2 and 200, 200x100 */ }
#[test] fn travel_sums_the_speed_of_the_frames_before() {
    // Speed keyed 0 at frame 0, 100 at frame 10, linear: travel(0) == 0, travel(3) == value(0)+value(1)+value(2)
}
#[test] fn the_moved_grids_are_frozen() { /* one small golden grid per effect, written once after the first run */ }
```

- [ ] **Step 2 :** `cargo test -p asciitect_core --test motion_effects` : échec.
- [ ] **Step 3 :** écrire `moving.rs` et `LiveEffect::travel`.
- [ ] **Step 4 :** PASS ; `grep -n "f32\|f64" crates/asciitect_core/src/effects/moving.rs crates/asciitect_core/src/noise.rs` ne rend rien.
- [ ] **Step 5 :** commit `feat(effects): wave, jitter and scatter move the cells of a grid`.

### Task 4 : Trails

**Files:**
- Create: `crates/asciitect_core/src/effects/trails.rs` ; Test: `crates/asciitect_core/tests/motion_effects.rs`

**Interfaces (Produces):**
- `pub fn trailed(now: &Grid, earlier: &[Grid], settings: &Settings) -> Grid` : `earlier[0]` est l'image précédente, `earlier[k-1]` l'image d'âge `k` ; la tranche peut être plus courte que Length (début de l'animation). Les grilles ont la taille de `now`.

Règle : pour chaque case `Cell::EMPTY` de `now`, première case non vide en remontant `k = 1..=min(length, earlier.len())` ; Solid : on la prend ; Thin out : on la prend si `bayer(x, y) as u32 * (length + 1) >= 16 * k`, sinon la case reste vide (on ne cherche pas plus loin).

- [ ] **Step 1 : tests qui échouent**

```rust
#[test] fn a_trail_shows_earlier_frames_only_where_now_is_empty() {
    // now "..c.", earlier ["a...", ".b.."], Length 2, Solid: column 0 from age 1, column 1 from age 2
    assert_eq!(rows(&trailed(&now, &earlier, &solid(2))), ["abc."]);
}
#[test] fn the_nearest_earlier_frame_wins() { /* both earlier frames have a cell at the same place: age 1 shows */ }
#[test] fn a_trail_is_no_longer_than_its_length() { /* Length 1, cell only at age 2: empty */ }
#[test] fn nothing_trails_before_the_first_frame() { /* earlier empty slice: result == now */ }
#[test] fn a_background_only_cell_is_not_empty() { /* now has a bg-only cell: the trail does not replace it */ }
#[test] fn thin_out_holes_grow_with_age() {
    // Length 3, full earlier grids: at (0,0) (level 0) nothing at any age; at (1,0) (level 8) ages 1 and 2 show, age 3 does not;
    // at (0,3) (level 15) ages 1, 2, 3 show.
}
#[test] fn a_thinned_cell_does_not_let_an_older_one_through() {}
```

- [ ] **Step 2 à 4 :** échec, écrire `trails.rs`, PASS.
- [ ] **Step 5 :** commit `feat(effects): trails of the frames before`.

### Task 5 : la pile mêlée, et sa place dans la composition

**Files:**
- Create: `crates/asciitect_core/src/effects/stack.rs`
- Modify: `crates/asciitect_core/src/document/compose.rs` (`Placed`, `effects_below`, `placed_only`), `document.rs` (`compose_cell`, `merge`), tous les lecteurs de `self.cel(placed.layer, frame)` (`compose.rs:462`, `document.rs:714`, `document.rs:764`), `crates/asciitect_render/src/` (`thumbnail.rs`, `reduced.rs`, strates : tout ce qui lit le dessin d'un `Placed`)
- Test: `crates/asciitect_core/tests/motion_stack.rs` (nouveau), `crates/asciitect_io/tests/live_effects.rs`

**Interfaces:**
- Consumes: `moving::{moved, stays}`, `trails::trailed`, `LiveEffect::{settings_at, travel}`, `Chain`.
- Produces:
  - `pub fn shown(stack: &[&LiveEffect], frame: usize, cel_at: &dyn Fn(usize) -> Option<&Grid>, palette: &Palette, font: &Font) -> Option<Grid>` : la grille du calque à `frame` après toute la pile (effets de couleur compris), ou `None` quand aucun effet de mouvement allumé n'y déplace rien (`stays`) : l'appelant garde alors le chemin par case.
  - `Placed.moved: Option<Arc<Grid>>` ; quand il est `Some`, la grille est finale et `Placed.effects` ne s'applique plus à elle (il reste la chaîne de couleur seule, pour une case d'aperçu remplacée).
  - `Document::placed_grid<'a>(&'a self, placed: &'a Placed, frame: usize) -> Option<&'a Grid>` : `moved` sinon `cel`. **Seul** accès au dessin d'un calque placé ; `posed_cell` reçoit `effects: None` quand `moved` est là.
  - `Document::moves(&self, layer: usize) -> bool` : un effet de mouvement allumé dans la pile du calque ou de ses groupes.
  - `Document::placed_still(&self, frame: usize, only: Option<usize>, still: Option<usize>) -> Vec<Placed>` : comme `placed_only`, le calque `still` (et lui seul) étant lu sans effet de mouvement, ni les siens ni ceux de ses groupes (pour la tâche 8) ; `placed_only` l'appelle avec `None`.
  - `#[cfg(any(test, feature = "testing"))] pub fn shown_builds() -> usize` : compteur, comme `chain_builds`.

Règles fixées ici :
- `shown` lit la pile de haut en bas (effets du calque, puis des groupes, du plus proche au plus lointain : l'ordre de `effects_below`). Les effets de couleur consécutifs se replient en une `Chain` appliquée à toute la grille ; un effet de mouvement transforme la grille.
- Trails à l'indice `i` : « la grille à l'image `f-k` » est `shown` de la pile `stack[..i]` à `f-k`, **les Trails de ce préfixe sautés** (deux Trails ne s'empilent pas dans le passé : coût au plus `(1 + 8)` évaluations par Trails) ; si ce préfixe ne change rien, c'est le dessin `cel_at(f-k)`. `k` s'arrête à l'image 0.
- Aucun cache entre compositions dans ce lot : une composition évalue `shown` une fois par calque. Le test de compte ci-dessous le tient ; la mesure de la tâche 10 dit si un cache devient nécessaire.

- [ ] **Step 1 : tests qui échouent** (`tests/motion_stack.rs`)

```rust
#[test] fn a_stack_reads_top_to_bottom_whatever_the_mix() {
    // hue, wave, replace-glyph, scatter on one layer: flatten(frame) equals the naive evaluation
    // (each effect applied to the whole grid in turn, colour effects through apply_cell).
}
#[test] fn a_layer_without_a_motion_effect_keeps_the_cell_path() { /* placed.moved is None; shown_builds() unchanged */ }
#[test] fn a_motion_effect_switched_off_or_at_zero_is_skipped() { /* moved is None */ }
#[test] fn a_group_effect_moves_each_of_its_layers_alike() { /* two layers, same cell: both land on the same cell */ }
#[test] fn a_pose_comes_after_the_motion_effects() { /* layer offset by its pose + wave: wave in the layer's own grid, then offset */ }
#[test] fn settings_follow_their_keys() { /* scatter Amount keyed 0 -> 100: frame 0 intact, last frame scattered */ }
#[test] fn trails_read_the_effects_before_them_at_the_earlier_frames() { /* [wave, trails]: trail of frame f-1 is the waved grid of f-1 */ }
#[test] fn trails_alone_leave_nothing_on_a_stretched_block() {}
#[test] fn two_trails_do_not_feed_each_other_in_the_past() { /* result as specified; shown_builds bounded by 1 + 9 + 9 */ }
#[test] fn one_composition_evaluates_a_layer_once() { /* composition + full merge of a 40x20 canvas: shown_builds grows by 1 per moving layer */ }
#[test] fn every_reader_shows_the_same_cells() {
    // flatten, flatten_rect of two rectangles, composed_cell of every cell, flatten_rect_only (solo): all equal
}
#[test] fn the_render_follows_resize_and_frame_edits() { /* resize canvas, duplicate and delete a frame: flatten equals a fresh evaluation */ }
```

Dans `crates/asciitect_io/tests/live_effects.rs` :

```rust
#[test] fn motion_effects_render_the_same_everywhere() { /* render_frame pixels, thumbnail, onion reduced render and GIF frame agree with flatten */ }
#[test] fn two_gif_exports_of_a_moving_drawing_are_the_same_bytes() {}
```

- [ ] **Step 2 :** lancer, voir l'échec.
- [ ] **Step 3 :** écrire `stack.rs` ; ajouter `moved` à `Placed` (rempli là où `effects` l'est) ; passer chaque lecteur par `placed_grid`. Le chemin rapide de `merge` reste pris pour les calques sans pose, avec ou sans `moved`.
- [ ] **Step 4 :** `cargo test -p asciitect_core && cargo test -p asciitect_render && cargo test -p asciitect_io` : PASS, tests de R5b compris (aucun chiffre de `chain_builds` ne change).
- [ ] **Step 5 :** commit `feat(compose): a layer's motion effects give the grid every reader shows`.

### Task 6 : Apply fige un effet de mouvement

**Files:**
- Modify: `crates/asciitect_core/src/session/effects.rs` (`applied_runs`) ; Test: `crates/asciitect_core/tests/apply_effect.rs`

**Interfaces:**
- Consumes: `effects::stack::shown`, `Effect::moves`.
- `applied_runs(&self, layer, live)` garde sa signature ; pour un effet qui `moves`, il parcourt **toutes les images** du calque dans l'ordre, calcule `shown(&[live], f, ..)` (ou le dessin quand `None`), et ouvre un nouveau `Run` seulement quand la grille diffère de la précédente du même bloc d'origine ; un bloc dont toutes les grilles égalent le dessin n'est pas écrit. Il ne garde en mémoire que la grille précédente et les `Run` produits. Trails lit les dessins **d'avant Apply** (les edits sont rassemblés avant d'être rejoués, comme aujourd'hui).

- [ ] **Step 1 : tests qui échouent**

```rust
#[test] fn applying_each_motion_effect_keeps_every_frame_as_it_looked() {
    // for wave, jitter, scatter (Amount keyed), trails: flatten of every frame before == after; the effect is gone; one undo step restores stack and cells
}
#[test] fn applying_on_a_group_writes_each_layer_of_the_group() {}
#[test] fn a_block_is_cut_only_where_the_result_changes() {
    // jitter Hold 4 on a block of 8 frames -> 2 runs; scatter at a fixed Amount -> the block stays whole
}
#[test] fn a_cell_gone_from_the_grid_is_gone_after_apply_and_back_after_undo() {}
#[test] fn undo_and_redo_of_an_apply_leave_no_stale_render() {}
#[test] fn the_refusals_of_r5b_hold_for_motion_effects() { /* locked, off, not first, group with effects */ }
```

- [ ] **Step 2 à 4 :** échec, écrire, `cargo test -p asciitect_core --test apply_effect` PASS.
- [ ] **Step 5 :** commit `feat(effects): apply writes a motion effect into the cells`.

### Task 7 : format de fichier 8

**Files:**
- Modify: `crates/asciitect_io/src/effectblock.rs`, `project.rs` ; Test: tests de `project.rs`, `crates/asciitect_io/tests/golden.rs` et ses données si le lot en ajoute

**Interfaces (Produces):** `pub(crate) fn needs_format_8(motion: &Motion) -> bool` (un `LiveEffect` dont l'effet `moves`, allumé ou non) ; l'écriture choisit 8 dans ce cas, le lecteur accepte jusqu'à 8 ; le refus d'un id inconnu annonce `version: 8`.

- [ ] **Step 1 : tests qui échouent**

```rust
#[test] fn a_drawing_with_a_motion_effect_round_trips_in_format_8() { /* the four effects, constants, keys, off, on a group; first line says format 8 */ }
#[test] fn a_drawing_without_a_motion_effect_keeps_its_format() { /* hue only -> 7; none -> as before */ }
#[test] fn formats_1_to_7_still_open() {}
#[test] fn format_9_and_an_unknown_effect_are_refused_as_newer() {
    // message: "this project file needs a newer version of Asciitect (format 8)" for the unknown id
}
#[test] fn a_motion_value_out_of_bounds_is_brought_within() { /* wave Amplitude 99 -> 16 */ }
```

- [ ] **Step 2 à 4 :** échec, écrire (le test existant qui attend « (format 7) » pour un id inconnu passe à 8), `cargo test -p asciitect_io` PASS.
- [ ] **Step 5 :** commit `feat(io): project format 8 for motion effects`.

### Task 8 : toile, geste sans mouvement, salissure, vignettes

**Files:**
- Modify: la salissure du cœur (`crates/asciitect_core/src/dirty.rs` et l'endroit de `session` qui marque les cases éditées), la toile de l'application (là où elle bâtit sa composition : chercher `placed_only`, `composition(`, `canvas_overlay.rs:326-345`), le cache des vignettes et de la pelure d'oignon (`animation/`, `onion.rs`)
- Test: `crates/asciitect_core/tests/dirty.rs`, `crates/asciitect_app/tests/ui/canvas.rs`, `tests/ui/onion.rs`

**Interfaces:**
- Consumes: `Document::moves`, `Document::placed_still`.
- Produces: `Session::holding(&self) -> bool` (un geste d'outil est en cours : bouton enfoncé sur la toile, ou sélection flottante en cours de pose ; réutiliser l'état existant s'il porte déjà ce sens) ; la toile bâtit sa composition avec `still = Some(session.layer())` tant que `holding()` et que `doc.moves(layer)`.

Règles : pendant le geste, le calque courant se voit sans effet de mouvement (les siens et ceux de ses groupes), les effets de couleur restent ; le trait, son aperçu et la sélection sont à la case cliquée. Hors geste, l'aperçu de survol reste à la case pointée. Jamais dans un export ni une vignette. Passer de l'un à l'autre salit toute la toile. Une édition de cases sur un calque qui `moves` salit toute la toile ; si sa pile porte un Trails allumé, les vignettes et la pelure des 8 images suivantes sont refaites.

- [ ] **Step 1 : tests qui échouent**

```rust
// core tests/dirty.rs
#[test] fn an_edit_under_a_motion_effect_dirties_the_whole_canvas() {}
#[test] fn an_edit_without_a_motion_effect_dirties_only_its_cells() { /* unchanged from today */ }
// app tests/ui/canvas.rs
#[test] fn while_a_stroke_is_held_the_layer_shows_without_its_motion_effects() {
    // wave on the layer: press on a cell, drag: the screen shows the stroke at the pressed cells and the layer unwaved;
    // release: the layer is waved again and the written cells are at the pressed cells in the document.
}
#[test] fn a_floating_selection_is_placed_where_it_is_seen() {}
#[test] fn colour_effects_stay_visible_during_a_stroke() {}
// app tests/ui/onion.rs
#[test] fn an_edit_under_trails_refreshes_the_thumbnails_of_the_next_frames() {}
```

- [ ] **Step 2 à 4 :** échec, écrire, `cargo test -p asciitect_core --test dirty && cargo test -p asciitect_app --test ui canvas onion` PASS.
- [ ] **Step 5 :** commit `feat(canvas): a gesture shows the layer without its motion effects`.

### Task 9 : interface (liste en deux groupes, Filters, écrans)

**Files:**
- Modify: `crates/asciitect_app/src/effects_panel.rs` (`add_button`), `filters.rs` (liste)
- Test: `crates/asciitect_app/tests/ui/effects_panel.rs`, `filters.rs`, `steady.rs`, `french.rs`, `layouts.rs`

Règles : dans la liste Add effect, un titre non cliquable `GroupColour`, les quatre effets de R5b, un titre `GroupMotion`, les quatre nouveaux (`Effect::moves`) ; même popup, même place. La liste de Filters saute les effets qui `moves`. Rien d'autre à écrire : lignes, réglages, losanges et pistes viennent de la déclaration.

- [ ] **Step 1 : tests qui échouent**

```rust
#[test] fn add_effect_lists_two_titled_groups() { /* accesskit order: Color and glyph, 4 buttons, Motion, Wave, Jitter, Scatter, Trails */ }
#[test] fn each_motion_effect_is_added_set_keyed_switched_off_and_applied_from_the_panel() {}
#[test] fn a_held_number_has_no_curve_menu() { /* Seed key in the timeline */ }
#[test] fn filters_do_not_list_the_motion_effects() {}
// steady.rs: opening the list, unfolding each motion effect, changing a choice: nothing moves
// layouts.rs: the section with Scatter unfolded (4 settings) is usable at 880x560 (it scrolls in its own area)
// french.rs: the list and each effect unfolded, in French, no clipped text
```

- [ ] **Step 2 à 4 :** échec, écrire, `cargo test -p asciitect_app --test ui effects_panel filters steady french layouts` PASS ; `cargo test -p asciitect_app --test raw_text` PASS.
- [ ] **Step 5 :** commit `feat(ui): motion effects in the Add effect list, out of Filters`.

### Task 10 : mesures, banc Edge, livraison

**Files:**
- Modify: `crates/asciitect_io/tests/live_effects_timing.rs`, `packaging/web-bench/` (scénario), `Cargo.toml` (0.1.23), `changelog.json`, `CHANGELOG.md` et `release_notes.rs` (par `node scripts/changelog.mjs write`), ce plan (section État), `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md`, `CLAUDE.md` (si une règle durable en sort)

- [ ] **Step 1 : mesures** (sur le modèle des seuils de R5b dans `live_effects_timing.rs`)

```rust
#[test] fn the_motion_reference_exports_in_bounded_time() {
    // 200x100, 100 frames, two layers each with wave, scatter (keyed) and trails Length 8 -> GIF; threshold noted in État
}
#[test] fn the_r5b_reference_is_not_slower() { /* its existing threshold still holds, unchanged */ }
#[test] fn applying_a_scatter_over_1000_frames_is_bounded() { /* 200x100, Amount keyed 0 -> 100 */ }
```

Si un seuil ne tient pas : cache `(calque, image) -> Arc<Grid>` porté par l'appelant de l'export (pas par `Document`), décision à noter dans l'État.

- [ ] **Step 2 : banc Edge** : poser Wave, enregistrer, rouvrir, lire le rendu de deux images et le comparer à `asciitect-cli` (même octets) ; Apply puis lire les cases ; les valeurs gelées de `noise` sorties du wasm égalent celles du natif.
- [ ] **Step 3 : journal** : entrée 0.1.23 dans `changelog.json` (en et fr, une phrase par point, ton détendu, sans tiret long) : les quatre effets de mouvement. Puis `node scripts/changelog.mjs write`.
- [ ] **Step 4 :** `powershell -NoProfile -ExecutionPolicy Bypass -File verify.ps1` : PASS ; noter le nombre de tests, la taille du wasm et la marge sous 12 Mio.
- [ ] **Step 5 :** remplir l'État ci-dessous (verdict, seuils mesurés, écarts au plan, liste « à regarder à l'œil »), une ligne dans la feuille de route (R5c fait, R5 complet, prochain lot R6 à cadrer). Commit `docs(r5c): state and roadmap`.
- [ ] **Step 6 :** relecture de toute la branche par un relecteur neuf, corrections, puis fusion de `main` dans la branche, `verify.ps1` PASS sur le résultat, fusion dans `main`, suppression du worktree. Pas de push.

## État

2026-11-12 : **fait**, tâches 1 à 10 et corrections de la relecture de toute la branche, sur la
branche `r5c-mouvement`, version **0.1.24** (`main` a publié la 0.1.23, sélection qui se
transforme, pendant le lot ; `main` a été fusionnée dans la branche). `verify.ps1` PASS sur le
dernier commit de code : 3 472 tests Rust (les mesures chronométrées restent ignorées hors
release et se lancent à part), banc Edge de 57 scénarios et 505 contrôles
(608 s pour le banc entier). Wasm 9 674 528 octets (marge 2 908 384 sous 12 582 912).

Mesures en release (`live_effects_timing.rs`, export, prises avant la relecture finale) :
- animation de référence de R5c (200x100 cases, 100 images, deux calques portant chacun Wave,
  Scatter à Amount animé de 0 à 100 et Trails Length 8), export GIF : **3,1 s, seuil 6 s** ;
  4,7 s avant le cache décrit plus bas ;
- animation de référence de R5b (quatre effets de couleur animés) : **2,5 s, seuil 5 s
  inchangé** (2,4 s à la livraison de R5b) : pas plus lente ;
- Apply d'un Scatter à Amount animé de 0 à 100 sur 1 000 images de 200x100 (un seul bloc) :
  **0,32 s, seuil 1 s**.

Coût de la toile sur la même référence (relecture finale ; budget 40 ms par image dans Edge) :
| Cas | Natif avant | Natif après (seuil) | Edge après (médiane) |
|---|---|---|---|
| une image de lecture | 13 ms | 6 ms (12 ms) | 23 à 25 ms |
| un segment de trait sur un calque en mouvement, pelure d'oignon à 5 | 144 ms | 0,3 ms (5 ms) | 25 à 27 ms |
| un segment de trait sur un calque immobile au-dessus, pelure à 5 | 98 ms | 1,6 ms (5 ms) | 33 à 36 ms |

Natif : `crates/asciitect_app/tests/canvas_timing.rs` (passe par `Surface::sync`, l'envoi à la
carte graphique mis à part). Edge : scénario « the motion reference plays and takes strokes within
40 ms a frame » du banc, qui écrit la référence (trois calques, une trentaine de Mo, vérifiée par
`asciitect-cli check`) et chronomètre chaque image de la page dans `requestAnimationFrame`. Une image
où rien ne change coûte déjà 15 ms dans Edge ; le relâcher d'un trait sur un calque en mouvement
(toile et pelure refaites en entier) coûte 56 ms en natif et autour de 300 ms dans Edge, une fois.
Hors budget, noté : passer à une autre image avec la pelure à 5 coûte 99 ms en natif (onze images
dessinées en entier ; la lecture masque la pelure).

Remèdes, décidés seul dans le cadre donné par le contrôleur :
- **cache de mouvement de la toile** : `Surface` garde un `MotionCache` partagé par la toile et
  la pelure d'oignon, d'une mise à jour et d'une image de lecture à l'autre. Il repart à zéro quand
  `Session::motion_revision` change (toute modification, sauf des cases écrites sur un calque que
  rien ne fait bouger ; jamais le même numéro dans deux sessions), ou quand la palette ou la police
  changent (un aperçu ne change aucune révision). Le cache garde les images à 13 au plus de la
  dernière lue, des deux côtés, et reprend la grille d'une image avant son premier Trails quand il
  l'a. La pelure lit ses images dans l'ordre (même calque, priorité par pixel). Identique sans cache :
  test de `canvas.rs` qui compare toile et pelure à un rendu neuf en lecture, pendant et après deux
  traits ;
- **trait sur un calque tenu immobile** : la toile ne refait que les cases écrites
  (`op::still_dirty`), les autres vues reçoivent toujours tout ; la pelure d'oignon attend le
  relâcher pour se refaire en entier, sauf si sa portée, le calque en solo ou l'allure changent
  pendant le geste (seconde relecture, plus bas).
Pour les annuler : dans `Surface::sync`, passer `None` comme cache et prendre les changements de
la pelure à chaque image ; dans `Session::record`, ne plus lire `still_dirty`.

Écart au plan, décidé seul avant la relecture : **cache de mouvement porté par l'export**
(`MotionCache`, dans `effects/stack.rs`). Le premier export de la référence prenait 4,7 s pour un
seuil de 5 s : chaque Trails réévaluait ses 8 images précédentes, et l'export GIF lit chaque image
deux fois. Le `GifJob` garde les grilles que les effets placés avant un Trails ont montrées ; lues
dans l'ordre, chaque calque en mouvement est évalué une fois par image. Ce qui garde le cache est le
test qui compte les évaluations (`shown_builds`, `motion_stack.rs`), pas le seuil de 6 s, que
l'export sans cache (4,7 s) passerait aussi. Pour l'annuler : `render` de `gif_export.rs` revient
à `render_frame`. Le cache n'est jamais dans `Document`. La somme de `travel` (Wave) reste
recalculée à chaque appel (O(image)) : aucune mesure ne la désigne.

Corrections de la relecture de toute la branche (registre du contrôleur) :
- **Wavelength de Wave en paliers** : une longueur d'onde entière animée par courbe ferait sauter
  les lignes du bas à chaque pas ; une clé posée devient `hold` (test). Pour l'annuler : `held` à
  faux dans la déclaration, tant qu'aucun fichier n'existe ;
- **Scatter tire sur les canaux 2 et 3** (Jitter garde 0 et 1) : avec la même graine, Jitter par
  case et Scatter ne poussent plus les cases de la même façon (test) ; grilles dorées de Scatter
  reprises une fois, avant toute publication ;
- **table de sinus gelée en entier** : trois sommes de contrôle sur les 256 entrées, plus la
  symétrie d'un quart de tour ;
- **budget de la toile** : mesuré, remèdes ci-dessus ;
- `moves_below` unique pour `Document::moves` et `moved_below`, sans changement de comportement ;
- petites retouches : lignes trop longues, commentaire de `Unit::Percent`, commentaire sur
  `max(|f|, 1)` dans Scatter, test du cache sur un groupe portant Trails, test de la pelure d'oignon
  d'un dessin en mouvement contre ses images aplaties (le rendu réduit l'était déjà).

Corrections de la seconde relecture (après le cache de la toile) :
- **toile fausse après un clic bref** (important) : un appui et un relâcher entre deux mises à jour
  de la toile (clic rapide, Entrée avec un outil d'un coup comme Fill, image lente dans le
  navigateur) ne donnaient à la toile que les cases écrites, et elle ne voyait jamais le calque
  tenu, donc ne se refaisait jamais en entier. Désormais `Session` retient le calque pour lequel
  elle a resserré la salissure de la toile (`still_narrowed`) ; dès que ce calque n'est plus tenu
  immobile, `take_dirty` rend tout, une seule fois, qu'une mise à jour ait eu lieu pendant le geste
  ou non (relâcher, annulation, autre image). Le test `dirty.rs` (appui et relâcher sans mise à
  jour) attend de nouveau toute la toile. Tests : `session.rs` (trois fins de geste, une seule
  fois), `canvas.rs` (clics dans une seule image, Entrée avec Fill, trait coupé par une autre
  image, trait annulé : la toile égale un rendu neuf) ;
- **pelure d'oignon figée pendant tout le geste** : elle se refait si sa portée, le solo ou
  l'allure changent pendant qu'un calque est tenu (test `canvas.rs`) ;
- **mesures de la toile rattachées** : `canvas_timing.rs` tourne avec `verify.ps1 -Installer`, à
  côté de la construction release du programme. Sur une exécution simple, il coûterait quelque
  trois minutes de construction release après chaque modification (mesuré : 3 min 18 s après une
  retouche du cœur). Les autres mesures chronométrées (`live_effects_timing.rs` et celles du cœur)
  ne sont toujours rattachées nulle part ;
- **portée de la pelure en une constante** : `OnionSpan::MAX` lit `MAX_ONION_SPAN` du cœur, que
  `REACH` du cache ajoute au plus long sillage, au lieu de recopier 5 ;
- commentaire en double retiré du banc (`files.mjs`).
Pour annuler le premier point : retirer `still_narrowed` de `Session` (la toile se refait alors en
entier seulement si elle a vu le calque tenu).
`verify.ps1` PASS sur `e96651a` (dernier commit de code), 2026-11-12 : 3 475 tests Rust (22 ignorés),
banc Edge de 57 scénarios et 505 contrôles. Scénario des 40 ms : lecture médiane 17,4 ms, trait sur
le calque immobile au-dessus 27,2 ms, trait sur un calque en mouvement 20,8 ms. Les deux passages
précédents ont échoué dans le banc sur d'autres scénarios (import TTF « picture still changing »,
copie de secours, « Edge did not open a debugging port ») pendant qu'un autre banc Edge tournait sur
la machine ; les contrôles des 40 ms y passaient.

Fusion de `main` dans la branche : conflits dans le journal (l'entrée 0.1.23 de `main` reste telle
quelle, celle du lot passe en tête en 0.1.24, `CHANGELOG.md` et `release_notes.rs` régénérés), dans
les imports de `canvas.rs` et dans le banc (l'aide `readable()` de `main` gardée, la reprise de la
branche retirée). Nouveau test d'interface : une sélection transformée par ses poignées sur un
calque en mouvement montre le calque immobile jusqu'à sa pose, puis en mouvement. Les coordonnées
du banc (Add effect, Wave, Hue) ont été revérifiées par le banc complet de `verify.ps1`.

Journal : entrée 0.1.24 (deux points, ceux du contrôleur) ; le français dit « Appliquer », le nom
du bouton dans l'interface française.

Décisions prises en cours de lot (registre du contrôleur) :
- l'exclusion des effets de mouvement de Filters est passée de la tâche 9 à la tâche 2, avec son
  test, pour que chaque tâche reste livrable ;
- Hold et Length restent en paliers, comme le plan le dit, et Wavelength les rejoint ; pour
  l'annuler : `held` dans la déclaration ;
- une clé posée sur un nombre en paliers est enregistrée et écrite en `hold` (une courbe lue sur
  un tel nombre devient `hold`) ;
- Scatter dans une seule direction garde la formule de la spec `1 + |f| x 999 / 1000`, qui vaut
  `max(|f|, 1)` (commentaire dans le code) ;
- `Document::one_frame` fige la grille montrée de chaque calque en mouvement et retire les effets
  déjà dedans : l'atelier de conversion montre l'image telle qu'elle se voit ;
- taper du texte et poser de grandes lettres comptent comme un geste ;
- retoucher un glyphe redessine toute la toile dès qu'un calque porte un effet de mouvement
  allumé (exact et prudent ; à resserrer aux calques qui portent ce glyphe si c'est lent).

Petits points laissés : Trails compte toujours comme « en mouvement » ; une vignette avec fondu
évalue deux fois les calques en mouvement ; le test `count >= 400` du tirage est toujours vrai ; un
bras inatteignable de `prepare` se tait ; un décalage vers la gauche peut tomber hors de la grille
dans la recherche de graine d'un test ; le test « une case éclaircie ne laisse pas passer une plus
ancienne » ne peut pas échouer ; deux cas d'imbrication manquent au test de `one_frame` ; le
`moving` d'`applied_runs` est testé dans la boucle des images ; pas de test d'une limite de palier
hors d'une limite de bloc ; pas de fichier doré du format 8 (l'aller-retour le couvre) ;
`set_layer` garde un curseur de texte ouvert ; Wave, Jitter et Trails dépliés ne sont pas survolés
dans les tests, ni les noms de réglage français mesurés ; passer d'une image à l'autre avec la
pelure à 5 sur un grand dessin reste lent (voir les mesures).

## À regarder à l'œil (à compléter en fin de lot)

- Les quatre effets en lecture sur un vrai dessin, valeurs de départ : est-ce que chacun « se voit » sans réglage ?
- Le petit saut au début et à la fin d'un trait sur un calque en vague : gênant ou non ?
- Le sillage troué (Thin out) sur un objet rapide et sur un objet lent.
- La liste Add effect à deux groupes, en français, à la plus petite fenêtre.
- La lecture d'un grand dessin (200x100) avec Wave, Scatter et Trails 8 sur deux calques, sur le
  bureau et dans Edge : sans saccade ? (6 ms par image en natif, 23 ms dans Edge.)
- La pelure d'oignon qui attend le relâcher pendant un trait sur un calque en mouvement : gênant ?
- La liste Add effect qui s'ouvre vers le haut, à la plus petite fenêtre.
- Les libellés « Tenue » (Hold) et « Troué » (Thin out) en français.
