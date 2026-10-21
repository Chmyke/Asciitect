# Lot 7 a, morceau 4 : ellipse, rectangle plein, symétrie avec axe visible — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** un outil Ellipse (touche O) ; une case « Filled » commune au rectangle et à l'ellipse ;
Maj qui donne un carré ou un cercle parfaits à l'écran ; une symétrie gauche-droite, haut-bas ou
les deux, avec des axes visibles, déplaçables par une poignée, caractères retournés, enregistrée
dans le fichier (format 3).

**Architecture :**
- `asciitect_core` porte tout le comportement, en fonctions pures testées sans interface :
  - `shape.rs` : les cases de l'ellipse, de l'ellipse pleine, du rectangle plein, et le coin
    contraint par Maj ;
  - `mirror.rs` (nouveau) : l'état `Mirror`, les reflets d'une case, la règle de la case
    partagée ;
  - le document garde un `Mirror`, changé par une opération de l'historique (`Op::SetMirror`),
    comme `CellShape` ;
  - la session applique les copies à chaque outil qui dessine, et l'aperçu passe par la même
    fonction.
- `asciitect_io` écrit et lit le format 3 (`project.rs`).
- `asciitect_app` n'ajoute que le câblage et l'affichage : le bouton et la touche, Maj lue sur
  le canevas, les groupes « Filled » et « Mirror » dans `tool_options.rs`, l'aperçu des reflets,
  et un module `mirror_axis.rs` qui peint les axes et fait glisser leurs poignées.

**Outils :** Rust 1.98, egui/eframe 0.36.2, egui_kittest 0.36.2, Node 22+, Microsoft Edge,
Windows PowerShell 5.1. Aucun paquet nouveau.

**Spec :** `docs/superpowers/specs/2026-10-17-lot-7a-outils-design.md`, **section 6** (validée par
Mickaël le 2026-10-21). Maquette : `docs/maquettes/7a/formes/maquette-formes.png`. Lire la
section 6 en entier avant chaque tâche.

**Branche :** `lot7a-formes`, dans le worktree
`C:\Users\micka\Desktop\Asciitect\.claude\worktrees\lot7a-formes`, partie de `main` et remise à
jour sur `main` `13e09a2` (lots A et B compris).
- Ne jamais toucher au dépôt principal `C:\Users\micka\Desktop\Asciitect`, ni aux autres
  worktrees : d'autres sessions y travaillent.
- Ne jamais pousser.

Les signatures viennent de la lecture du code sur `a77aed0`. Si l'une s'avère fausse à
l'exécution, garder l'intention de la tâche, adapter le minimum, et le noter dans « État ».

## Global Constraints

- **Ellipse (spec 6.5)** : cadre de la case de l'appui à la case du pointeur, bornes comprises.
  Contour : chaque case une fois ; toutes dans le cadre ; au moins une sur chaque côté ;
  symétrique gauche-droite et haut-bas dans le cadre ; chaque case touche la suivante (côté ou
  coin) et un cadre d'au moins 3 × 3 donne une boucle ; aucun carré 2 × 2 plein si le cadre a
  plus de 2 cases de large et de haut ; un cadre d'une ligne ou d'une colonne donne ce segment.
  Pleine : contour plus intérieur, chaque ligne continue. Rectangle plein : tout le cadre.
- **Maj (spec 6.6)** : Rectangle et Ellipse seulement. Le coin de l'appui reste ; la plus
  grande dimension tirée, **mesurée en pixels** (`colonnes × cell_w` contre `lignes × cell_h`),
  décide ; l'autre est arrondie au plus proche ; le sens du glissement est gardé. 8 × 16
  native : 6 colonnes × 4 lignes tirées → 8 × 4.
- **Axes (spec 6.7)** : place `P` en demi-cases, de 1 à `2 × n − 1` ; colonne `c` → `P − 1 − c`.
  Allumer un axe le met à `P = colonnes` (ou `lignes`). Copies dans l'ordre : le geste,
  gauche-droite, haut-bas, diagonale.
- **Case partagée (spec 6.7)** : la copie propriétaire du côté de la case gagne. Côté d'une
  colonne `c` : gauche si `2c + 1 < P`, sur l'axe si `= P`, droite si `> P`. Un appui sur l'axe
  compte à gauche (en haut). Une case sur l'axe appartient au côté de l'appui. Sinon, la première
  copie qui l'écrit, dans l'ordre. Pendant un trait de crayon ou de gomme, un reflet n'écrase
  jamais une case que sa propriétaire a écrite plus tôt dans le trait.
- **Glyphe d'une copie** : `turned_glyph` avec `Turn::FlipHorizontal`, `Turn::FlipVertical`, les
  deux pour la diagonale ; couleurs inchangées.
- **Fichier (spec 6.10)** : aucun axe → octet pour octet comme aujourd'hui (format 1 ou 2). Au
  moins un axe → `asciitect 3`, `canvas`, `cells native|square`, `mirror <v> <h>` (`-` pour un axe
  éteint). Format 4 et plus : « needs a newer version ». `.asciifont` reste au format 1.
- **Historique** : un geste et ses reflets = une étape ; allumer, éteindre, déplacer un axe = une
  étape (`Op::SetMirror`) qui marque le dessin modifié ; un changement de taille remet chaque axe
  allumé au milieu dans la même étape.
- **Textes exacts** (constantes nommées, en anglais) : `Ellipse` (action, touche O) ; `Filled` ;
  `Mirror` ; `Mirror left-right` ; `Mirror top-bottom` ; `Drag to move the axis` ; infobulle de
  « Filled » grisé : `Choose Rectangle or Ellipse, on either mouse button, to fill their inside`.
- **Disposition (spec 6.9, 6.13)** : bouton Ellipse juste après Rectangle ; dans
  `tool_options.rs`, après le groupe Fill, un groupe « Filled » puis un groupe « Mirror » (libellé
  et deux interrupteurs à icône), toujours présents, chacun gardé entier au passage à la ligne
  (`layout::group_breaks`). Axe et poignée : `theme::VIOLET` = `Color32::from_rgb(210, 168, 255)`.
- **Rien ne bouge** : allumer, éteindre, survoler, faire glisser ne déplace aucun widget ni le
  dessin, à 880 × 560 comme à 1 280 × 800 (`crates/asciitect_app/tests/ui/steady.rs`).
- Aucune dépendance nouvelle. Documentation en français ; code, noms de tests, commits et
  commentaires en anglais ; une phrase de rôle par élément public, comme le code voisin. Tout
  compile pour `wasm32-unknown-unknown`.
- **Lancer cargo** : jamais depuis Git Bash (son `link.exe` masque celui de MSVC), ni
  directement dans l'outil PowerShell. Toujours cette forme, depuis l'outil PowerShell ; seule la
  partie `cargo …` change, et les étapes ne donnent qu'elle :

  ```powershell
  cmd /c "cd /d C:\Users\micka\Desktop\Asciitect\.claude\worktrees\lot7a-formes && powershell -NoProfile -ExecutionPolicy Bypass -Command "". .\scripts\toolchain.ps1; cargo test -p asciitect_core --locked --lib shape"" > %TEMP%\asciitect-7a4.txt 2>&1"; Get-Content "$env:TEMP\asciitect-7a4.txt" -Tail 25
  ```

- **Avant chaque commit** : `cargo fmt --all`, puis
  `cargo clippy --workspace --all-targets --locked -- -D warnings`, puis
  `cargo clippy -p asciitect_app --target wasm32-unknown-unknown --locked -- -D warnings`.
- **Commits** : n'ajouter que des chemins nommés (`git add <fichiers>`), jamais `git add -A`.
  Chaque message finit par la ligne `Co-Authored-By: <le modèle qui a écrit> <noreply@anthropic.com>`.
- Ne jamais effacer de fichier hors du worktree.

## Review Focus

Entrées que la spec implique sans les nommer, de la plus probable à la moins probable ; chacune a
son test dans la tâche indiquée.

1. **Un trait de crayon qui va et vient par-dessus l'axe.** Chaque côté garde son glyphe : `/` à
   gauche, `\` à droite, quel que soit l'ordre de passage. Test à la tâche 4.
2. **Maj tirée vers le haut à gauche, et au bord de l'image.** Le cadre part de l'appui, couvre
   le pointeur, est coupé au bord sans panique. Tests aux tâches 1 et 2.
3. **Un dessin rouvert puis réenregistré.** Sans axe : octet pour octet ; axes éteints après
   ouverture d'un format 3 : réécrit en format 1 ou 2. Tests à la tâche 3.
4. **Un canevas d'une seule colonne ou d'une seule ligne, ou redimensionné à 1.** Un axe allumé
   y vaut `P = 1`, sans panique ni place refusée. Test à la tâche 3.
5. **Ctrl+Z ou Échap pendant le glissement d'une poignée, et Ctrl+Z juste après avoir allumé un
   axe.** Échap rend la place d'avant sans étape ; Ctrl+Z éteint l'axe. Tests aux tâches 3 et 6.

---

### Task 1: les formes pures

**Files:**
- Modify: `crates/asciitect_core/src/shape.rs` (fonctions et tests du module)
- Modify: `crates/asciitect_core/src/lib.rs` (réexports)

**Interfaces:**
- Produces :
  ```rust
  /// Outline of the ellipse inscribed in the box spanned by two corners, each cell once.
  pub fn ellipse_cells(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)>;
  /// The ellipse inscribed in the box, outline and inside.
  pub fn filled_ellipse_cells(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)>;
  /// Every cell of the box spanned by two corners.
  pub fn filled_rect_cells(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)>;
  /// The corner opposite `start` once the box toward `pointer` is made square on screen, for
  /// cells of `cell_w` by `cell_h` pixels: the longer side in pixels decides.
  pub fn square_corner(start: (i32, i32), pointer: (i32, i32), cell_w: u32, cell_h: u32) -> (i32, i32);
  ```

- [ ] **Step 1 : tests qui échouent** (module `tests` de `shape.rs`). Une aide
  `fn boxes() -> impl Iterator<Item = ((i32, i32), (i32, i32))>` donne tous les cadres de
  1 × 1 à 12 × 12 dans les quatre sens de tracé, plus `(0,0)–(79,24)` et `(0,0)–(200,3)`.
  - `an_ellipse_stays_in_its_box_and_touches_its_four_sides`
  - `an_ellipse_lists_each_cell_once`
  - `an_ellipse_is_symmetric_in_its_box`
  - `an_ellipse_is_a_closed_loop` : à partir de 3 × 3, le contour est d'un seul tenant (8
    directions) et chaque case y a au moins deux voisines.
  - `an_ellipse_has_no_full_two_by_two_block` quand le cadre a plus de 2 de large et de haut.
  - `a_one_line_box_gives_its_segment` : `ellipse_cells((2,5),(7,5))` = les 6 cases de la ligne ;
    `ellipse_cells((3,3),(3,3)) == vec![(3,3)]`.
  - `a_filled_ellipse_holds_its_outline_and_runs_without_gaps` : contient chaque case du contour,
    reste dans le cadre, chaque ligne est un seul intervalle.
  - `a_filled_rect_is_its_whole_box` : `filled_rect_cells((4,1),(1,3)).len() == 12`, toutes
    distinctes.
  - `square_corner_makes_a_square_on_screen` :
    ```rust
    assert_eq!(square_corner((0, 0), (5, 3), 8, 16), (7, 3)); // 6×4 cells: 48 < 64 px → 8×4
    assert_eq!(square_corner((0, 0), (9, 1), 8, 16), (9, 4)); // 10×2: 80 > 32 → 10×5
    assert_eq!(square_corner((10, 10), (7, 9), 8, 16), (7, 9)); // up-left: 4×2 → 32 = 32
    assert_eq!(square_corner((10, 10), (4, 10), 8, 16), (4, 13)); // 7×1 left: 56 → 7×4 (3.5 rounds up)
    assert_eq!(square_corner((0, 0), (3, 6), 8, 8), (6, 6));
    assert_eq!(square_corner((0, 0), (3, 6), 16, 16), (6, 6));
    assert_eq!(square_corner((0, 0), (2, 1), 16, 8), (2, 5)); // 3×2: 48 > 16 → 3×6
    assert_eq!(square_corner((5, 5), (5, 5), 8, 16), (6, 5)); // 1×1: 16 px → 2×1
    ```
    Arrondi : au plus proche, `.5` vers le haut, et jamais moins d'une case. Un écart nul va
    vers la droite ou vers le bas.
- [ ] **Step 2 : lancer** `cargo test -p asciitect_core --locked --lib shape` : échec de
  compilation.
- [ ] **Step 3 : écrire les quatre fonctions.** Pour le contour, l'algorithme d'ellipse inscrite
  dans un rectangle d'Alois Zingl (« plotEllipseRect », 2012) donne un tracé fin, symétrique, et
  gère les cadres de taille paire ; l'ellipse pleine remplit chaque ligne entre les extrêmes du
  contour. Sorties dédoublonnées.
- [ ] **Step 4 : relancer** le test : PASS ; puis `cargo test -p asciitect_core --locked`.
- [ ] **Step 5 : commit** `feat(core): ellipse, filled ellipse, filled rectangle and the square box of Shift`

### Task 2: l'outil Ellipse, « Filled » et Maj dans la session, le bouton et la touche

**Files:**
- Modify: `crates/asciitect_core/src/session.rs` (`Tool`, `ToolSettings`, champs, `pointer_up_by`,
  `preview`, `painted_preview`, tests)
- Modify: `crates/asciitect_core/tests/model.rs`, `crates/asciitect_core/tests/masks.rs`,
  `crates/asciitect_core/tests/right_button.rs`
- Modify: `crates/asciitect_app/src/preferences.rs`, `shortcuts.rs`, `tools.rs`, `icons.rs`
- Test: `crates/asciitect_app/tests/ui/commands.rs`, `crates/asciitect_app/tests/ui/preferences.rs`

**Interfaces:**
- Consumes : tâche 1.
- Produces :
  ```rust
  pub enum Tool { /* … */ Rect, Ellipse, /* … */ }   // Ellipse right after Rect
  pub struct ToolSettings { pub right_tool: Tool, pub mask: Mask, pub fill: FillMode, pub filled: bool }
  impl Session {
      pub filled: bool,                                // field, like `pub fill`
      /// Whether Rectangle and Ellipse make a square or a circle on screen (Shift held).
      pub fn set_square_shapes(&mut self, on: bool);
  }
  // asciitect_app
  pub enum Action { /* … */ Rect, Ellipse, /* … */ }   // label "Ellipse", key plain(Key::O)
  pub enum Icon { /* … */ Ellipse, /* … */ }
  ```
  - La forme d'un geste Rect ou Ellipse se calcule en un seul endroit, une fonction privée
    `fn shape_cells(&self, drag: &Drag, end: (i32, i32)) -> Vec<(i32, i32)>` qui applique
    `square_corner` (avec `self.doc.geometry()`) si Maj est tenue, puis la forme pleine ou en
    contour selon `self.filled` ; `preview()` et `pointer_up_by` l'appellent.

- [ ] **Step 1 : tests de session qui échouent** (`session.rs`, aides `drag` existantes).
  - `an_ellipse_paints_its_outline_on_release` : outil `Ellipse`, glissé `(0,0)→(6,4)` sur un
    canevas 10 × 8 : les cases peintes sont `ellipse_cells((0,0),(6,4))`, en une étape.
  - `filled_fills_rectangle_and_ellipse` : `filled = true` : `filled_rect_cells` et
    `filled_ellipse_cells`.
  - `shift_makes_the_box_square_on_screen` : police 8 × 16, `set_square_shapes(true)`, Rect glissé
    `(0,0)→(5,3)` : le bord peint est `rect_cells((0,0),(7,3))` ; `preview()` le montrait déjà.
  - `shift_released_before_the_release_is_not_square` : Maj tenue pendant le glissement, lâchée
    avant le relâchement → cadre tiré tel quel.
  - `an_ellipse_previews_and_escape_cancels_it`.
  - `shift_near_the_edge_is_cut_without_panic` : Maj, Ellipse tirée de `(8,6)` vers `(0,0)` sur
    un canevas 10 × 8 en 8 × 16, puis vers `(-50,-50)` : rien hors de l'image, aucune panique.
  - `the_right_button_carries_the_ellipse` (`right_button.rs`).
  - `filled_follows_the_tool_settings` : `tool_settings()` et `adopt_tool_settings` portent
    `filled`.
  - Étendre `every_writing_tool_respects_the_mask` et `the_preview_shows_what_will_be_written`
    (`masks.rs`) à `Ellipse` et à `filled`.
  - `core/tests/model.rs` : ajouter `Ellipse` et `filled` aux gestes au hasard.
- [ ] **Step 2 : tests d'interface qui échouent.**
  - `commands.rs` : la touche O choisit Ellipse ; le bouton « Ellipse » suit « Rectangle » dans la
    barre d'outils ; son infobulle est `Ellipse · O`.
  - `preferences.rs` : Ellipse sur le clic droit survit à un relancement (nom `ellipse`).
- [ ] **Step 3 : lancer** `cargo test -p asciitect_core --locked` et
  `cargo test -p asciitect_app --locked --test ui commands` : échecs attendus.
- [ ] **Step 4 : écrire.** `Tool::Ellipse` dans chaque `match` (le compilateur les montre) ;
  `painted_preview` le traite comme `Rect` ; `set_right_tool` l'accepte. Côté application :
  `Action::Ellipse`, `Icon::Ellipse` (une ellipse, même trait que `Rect`), une entrée dans
  `tools::TOOLS` après `Rect`, `tool_name`/`tool_of` en `"ellipse"`, la ligne de l'aide vient de la
  table des raccourcis.
- [ ] **Step 5 : relancer** les deux commandes : PASS.
- [ ] **Step 6 : commit** `feat: the Ellipse tool on O, Filled, and Shift for square shapes`

### Task 3: l'état de la symétrie, son historique et son fichier

**Files:**
- Create: `crates/asciitect_core/src/mirror.rs`
- Modify: `crates/asciitect_core/src/lib.rs`, `document.rs` (`Document`, `DocumentParts`),
  `op.rs` (`Op::SetMirror`), `session/resize.rs`
- Modify: `crates/asciitect_io/src/project.rs` (écriture, lecture, tests)
- Test: `crates/asciitect_core/tests/mirror.rs`, `crates/asciitect_core/tests/undo_steps.rs`

**Interfaces:**
- Produces :
  ```rust
  /// Where a drawing's mirror axes are, in half cells from the left or top edge; `None` is off.
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
  pub struct Mirror { pub vertical: Option<u32>, pub horizontal: Option<u32> }
  impl Mirror {
      pub const OFF: Mirror;
      pub fn is_on(self) -> bool;
      /// Whether each axis that is on lies within 1 ..= 2 × side − 1.
      pub fn fits(self, cols: u32, rows: u32) -> bool;
      /// Each axis that is on, back in the middle of a canvas of this size.
      pub fn centered(self, cols: u32, rows: u32) -> Mirror;
      /// The vertical axis on in the middle (`cols`), or off; the other axis unchanged.
      pub fn with_vertical(self, on: bool, cols: u32) -> Mirror;
      pub fn with_horizontal(self, on: bool, rows: u32) -> Mirror;
  }
  impl Document { pub fn mirror(&self) -> Mirror; }        // DocumentParts gets `pub mirror: Mirror`
  pub enum Op { /* … */ SetMirror { mirror: Mirror } }     // refused (OpError) when !fits
  impl Session {
      pub fn mirror(&self) -> Mirror;
      /// Sets the axes as one undo step; false, changing nothing, when unchanged or not fitting.
      pub fn set_mirror(&mut self, mirror: Mirror) -> bool;
  }
  ```

- [ ] **Step 1 : tests qui échouent.**
  - `crates/asciitect_core/tests/mirror.rs` : `turning_an_axis_on_puts_it_in_the_middle`
    (`Mirror::OFF.with_vertical(true, 80).vertical == Some(80)`, `with_horizontal(true, 25)` →
    `Some(25)`) ; `fits_keeps_axes_inside` (1 et `2n − 1` acceptés, 0 et `2n` refusés, un canevas
    d'une colonne n'accepte que 1) ; `a_one_cell_canvas_centers_at_one`.
  - `undo_steps.rs` : `setting_the_mirror_is_one_step_and_marks_the_drawing_changed`
    (`revision` avance ; Ctrl+Z éteint) ; `an_unchanged_mirror_adds_no_step` ;
    `a_resize_recenters_the_axes_and_undo_brings_both_back` (axe à 10 sur 40 colonnes,
    `resize_canvas(60, …)` → 60 ; undo → 40 colonnes et 10) ; idem `reshape_canvas`.
  - `project.rs` : `a_drawing_without_mirror_is_written_as_before` (tests existants inchangés) ;
    `a_mirrored_drawing_is_written_in_format_3` (début `asciitect 3\ncanvas 2 1\ncells native\nmirror 2 -\npalette `) ;
    `a_mirrored_square_drawing_round_trips` ; `format_3_reads_both_axes_and_none`
    (`mirror - -` → `Mirror::OFF`) ; `format_3_needs_the_mirror_line` ;
    `a_mirror_out_of_the_canvas_is_refused_by_name` (0, `2n`, `x`) ; `format_4_needs_a_newer_version` ;
    `axes_turned_off_write_format_1_or_2_again`.
- [ ] **Step 2 : lancer** `cargo test -p asciitect_core --locked` et
  `cargo test -p asciitect_io --locked project` : échecs attendus.
- [ ] **Step 3 : écrire.** `mirror.rs` (cet état seul ; la tâche 4 y ajoute les reflets) ;
  `Op::SetMirror` comme `SetCellShape` ; `resize_canvas` et `reshape_canvas` enveloppent leur
  écriture dans `one_step` et y ajoutent `Op::SetMirror { mirror: mirror.centered(cols, rows) }`
  quand un axe est allumé ; `project.rs` écrit le format le plus bas qui suffit et lit jusqu'au 3.
- [ ] **Step 4 : relancer** : PASS.
- [ ] **Step 5 : commit** `feat: a drawing keeps its mirror axes, undoably, in format 3`

### Task 4: les reflets à l'écriture et à l'aperçu

**Files:**
- Modify: `crates/asciitect_core/src/mirror.rs` (reflets, règle de la case partagée, tests)
- Modify: `crates/asciitect_core/src/session.rs` (`Drag`, écriture des outils, `fill`, `can_fill`,
  `preview`, `painted_preview`)
- Modify: `crates/asciitect_core/src/session/selection.rs` (`turned_glyph` en `pub(crate)`)
- Modify: `crates/asciitect_app/src/canvas_overlay.rs` (`gesture`)
- Test: `crates/asciitect_core/tests/mirror.rs`, `masks.rs`, `model.rs`, `undo_steps.rs`

**Interfaces:**
- Consumes : tâches 1 à 3.
- Produces :
  ```rust
  /// One copy of a gesture under the drawing's mirror.
  #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
  pub enum Reflection { Itself, LeftRight, TopBottom, Both }
  impl Reflection {
      /// The flips that turn the brush glyph for this copy.
      pub fn turns(self) -> &'static [Turn];
  }
  impl Mirror {
      /// The copies a gesture makes, `Itself` first, in the order of `Reflection`.
      pub fn reflections(self) -> Vec<Reflection>;
      pub fn reflect(self, reflection: Reflection, point: (i32, i32)) -> (i32, i32);
      /// The copy that owns `cell` for a gesture pressed at `press`.
      pub fn owner(self, press: (i32, i32), cell: (i32, i32)) -> Reflection;
  }
  /// The shared-cell rule: which copy writes each cell. `copies` gives each copy's cells;
  /// `owned` holds the cells their owner already wrote earlier in the same stroke, and gains
  /// the ones it writes now. Empty for a one-shot gesture.
  pub fn mirrored_writes(
      mirror: Mirror,
      press: (i32, i32),
      copies: &[(Reflection, Vec<(i32, i32)>)],
      owned: &mut std::collections::BTreeSet<(i32, i32)>,
  ) -> Vec<((i32, i32), Reflection)>;
  impl Session {
      /// Cells the gesture would write on release, with the copy that writes each.
      pub fn preview(&self) -> Vec<((i32, i32), Reflection)>;          // signature changes
      /// The hovered cell of a pencil or eraser and its reflections.
      pub fn hover_copies(&self, at: (i32, i32)) -> Vec<((i32, i32), Reflection)>;
      pub fn painted_preview(&self, tool: Tool, x: i32, y: i32, reflection: Reflection) -> Option<Look<Rgb>>;
  }
  ```
  - `Drag` gagne `owned: BTreeSet<(i32, i32)>`.
  - Une fonction privée construit l'`Op` d'écritures reflétées :
    `fn mirrored_edit(&self, frame: usize, writes: &[((i32, i32), Reflection)], rule: impl Fn(Reflection, Cell) -> Cell) -> Option<Op>`,
    sur le modèle de `rule_edit` ; le pinceau d'une copie est celui de `resolve_brush` avec son
    glyphe passé par `turned_glyph` pour chaque `turns()`.

- [ ] **Step 1 : tests purs qui échouent** (`tests/mirror.rs`).
  - `reflect_maps_columns_around_the_axis` : `P = 10` : 0→9, 4→5 ; `P = 9` : 4→4, 0→8 ;
    horizontal idem ; diagonale = les deux.
  - `owner_follows_the_side_of_the_press` : `P = 10`, appui `(2, 0)` : `owner((7,0)) == LeftRight`,
    `owner((3,0)) == Itself` ; `P = 9`, appui sur l'axe `(4, 0)` : compte à gauche ; case `(4, y)`
    → `Itself` ; deux axes : quatre quarts.
  - `a_line_across_the_axis_stays_symmetric` : `P = 12`, copies de `line_cells((2,0),(10,0))`
    → colonnes 2 à 5 `Itself`, 6 à 9 `LeftRight`, 10 `Itself`, 1 `LeftRight`.
  - `a_reflection_never_overwrites_what_its_owner_drew_in_the_stroke` : deux appels successifs
    avec le même `owned`, le second ne repassant que sur le reflet → la case de gauche reste
    `Itself`.
- [ ] **Step 2 : tests de session qui échouent.**
  - `a_mirrored_pencil_writes_turned_glyphs` : pinceau `/`, axe vertical au milieu, un clic à
    gauche → `\` en face.
  - `a_pencil_going_back_and_forth_across_the_axis_keeps_each_side` (Review Focus 1).
  - `four_reflections_with_both_axes` ; `letters_and_glyphs_without_mirror_stay`.
  - `a_mirrored_fill_everywhere_turns_the_counterpart` : `(` et `)` symétriques, pinceau `[`,
    « Everywhere » → `[` et `]` ; `a_mirrored_fill_acts_when_only_a_reflection_changes` ;
    `a_reflected_click_outside_the_canvas_does_nothing` ; « All frames » compris.
  - `a_gesture_and_its_reflections_are_one_step` (`undo_steps.rs`), crayon et rectangle.
  - `nothing_on_a_locked_layer` ; `masks.rs` : les reflets respectent le masque, et l'aperçu montre
    ce qui sera écrit, avec symétrie.
  - `model.rs` : axes au hasard ; sur un calque vide et un pinceau pris dans `/\()[]<>{}#`, après
    chaque geste, chaque case qui n'est ni sur un axe ni de reflet hors de l'image vaut le reflet
    tourné de sa case reflétée.
  - Pipette, sélection, texte, collage, retournements : inchangés par la symétrie (un test chacun
    pour pipette et texte).
- [ ] **Step 3 : lancer** `cargo test -p asciitect_core --locked` : échecs attendus.
- [ ] **Step 4 : écrire.** Toute écriture d'outil passe par les copies, même sans axe (une seule
  copie, `Itself`) ; crayon et gomme gardent `owned` dans le `Drag` ; `fill` calcule chaque zone
  sur l'image d'avant ; `can_fill` regarde la case de chaque copie. Dans `canvas_overlay::gesture`,
  peindre chaque couple de `preview()` (ou de `hover_copies`) avec sa `Reflection`.
- [ ] **Step 5 : relancer** `cargo test -p asciitect_core --locked` puis
  `cargo test -p asciitect_app --locked` : PASS.
- [ ] **Step 6 : commit** `feat(core): drawing tools write their reflections, glyphs turned, each side kept`

### Task 5: Maj sur le canevas, « Filled » et « Mirror » dans la ligne des options

**Files:**
- Modify: `crates/asciitect_app/src/canvas.rs` (`gestures`)
- Modify: `crates/asciitect_app/src/tool_options.rs`, `icons.rs`, `theme.rs`
- Test: `crates/asciitect_app/tests/ui/shapes.rs` (nouveau, déclaré dans `tests/ui/main.rs`),
  `crates/asciitect_app/tests/ui/steady.rs`

**Interfaces:**
- Consumes : `Session::set_square_shapes`, `filled`, `mirror`, `set_mirror`,
  `Mirror::with_vertical`, `with_horizontal`.
- Produces : `pub const FILLED: &str = "Filled"`, `MIRROR`, `MIRROR_LEFT_RIGHT`,
  `MIRROR_TOP_BOTTOM` dans `tool_options.rs` ; `Icon::MirrorLeftRight`, `Icon::MirrorTopBottom` ;
  `theme::VIOLET`.

- [ ] **Step 1 : tests qui échouent** (`shapes.rs`).
  - `shift_drag_writes_a_circle_on_tall_cells` : police 8 × 16, Ellipse, glissé avec Maj tenue
    (modificateurs de l'entrée egui sur chaque image du glissé) de `(0,0)` vers `(5,3)` : les cases
    écrites sont `ellipse_cells((0,0),(7,3))`.
  - `filled_is_greyed_until_rectangle_or_ellipse_is_on_a_button` : grisé avec le crayon, actif
    avec Rectangle à gauche ou Ellipse à droite ; son infobulle grisée est le texte exact.
  - `mirror_toggles_set_the_axes_in_the_middle` : cliquer `Mirror left-right` →
    `mirror().vertical == Some(cols)` ; recliquer → `None` ; Ctrl+Z le rallume.
  - `steady.rs` : allumer et éteindre chaque interrupteur, survoler « Filled » et « Mirror » ne
    déplace rien, aux deux tailles.
- [ ] **Step 2 : lancer** `cargo test -p asciitect_app --locked --test ui shapes` : échec.
- [ ] **Step 3 : écrire.** `gestures` appelle `set_square_shapes(ui.input(|i| i.modifiers.shift))`
  avant de transmettre le glissé et le relâchement. Les deux groupes suivent le modèle du groupe
  Fill (`group_breaks`, largeurs fixes, `steady_*`).
- [ ] **Step 4 : relancer** : PASS, puis `cargo test -p asciitect_app --locked`.
- [ ] **Step 5 : commit** `feat(app): Shift on the canvas, Filled and Mirror in the tool options`

### Task 6: les axes à l'écran et leurs poignées

**Files:**
- Create: `crates/asciitect_app/src/mirror_axis.rs`
- Modify: `crates/asciitect_app/src/canvas.rs` (appel avant/après `resize::handles` et
  `resize::paint_handles`), `editor.rs` (état du glissement), `resize.rs` (la bande cède la
  surface du triangle), `app/keyboard.rs` (Échap)
- Test: `crates/asciitect_app/tests/ui/mirror.rs` (nouveau), `steady.rs`

**Interfaces:**
- Consumes : `Session::mirror`, `set_mirror`, `Mirror::fits`.
- Produces :
  ```rust
  /// Which axis a handle moves.
  pub enum Axis { Vertical, Horizontal }
  /// The axis being dragged: where it was, and where the pointer has it now, in half cells.
  pub struct AxisDrag { pub axis: Axis, pub from: u32, pub at: u32 }
  // Editor gets `pub axis_drag: Option<AxisDrag>`.
  /// Where a handle sits around `image`, or `None` when that edge of the image is off `area`.
  pub fn handle_rect(axis: Axis, at: u32, area: Rect, image: Rect, cols: u32, rows: u32) -> Option<Rect>;
  /// Takes the pointer on the handles; returns the hovered one.
  pub fn handles(ui: &mut Ui, editor: &mut Editor, area: Rect, image: Rect) -> Option<Axis>;
  /// Paints each axis that is on, and its handle, over the cells and the grid.
  pub fn paint(painter: &Painter, editor: &Editor, area: Rect, image: Rect, hovered: Option<Axis>);
  ```
  - Pointillé de 1,5 point, `theme::VIOLET`, sur toute l'image ; triangle de la taille d'une
    poignée de taille (`HANDLE_SIZE`), centré à `HANDLE_OFFSET` de l'image, pointe vers elle.
  - Pendant le glissement, l'axe peint et les copies de l'aperçu suivent `at` ; `set_mirror` au
    relâchement si `at != from` ; Échap remet `from` sans étape.

- [ ] **Step 1 : tests qui échouent** (`mirror.rs`).
  - `an_axis_on_is_painted_where_it_lies` : P pair entre deux colonnes, P impair au milieu d'une
    colonne (pixel violet à l'endroit calculé par `cell_center`).
  - `dragging_the_handle_moves_the_axis_by_half_cells` ; `the_axis_stays_inside_the_image` ;
    `escape_puts_the_axis_back_without_a_step` ; `a_drag_that_ends_where_it_began_adds_no_step`.
  - `the_handle_takes_the_drag_over_the_middle_resize_grip` : axe au milieu, glisser depuis le
    triangle ne change pas la taille ; glisser la bande ailleurs la change.
  - `no_handle_when_its_edge_is_off_screen` (zoom avant).
  - `an_exported_png_has_no_axis` : l'export égale le rendu sans axe.
  - `steady.rs` : survoler, faire glisser une poignée ne déplace rien.
- [ ] **Step 2 : lancer** `cargo test -p asciitect_app --locked --test ui mirror` : échec.
- [ ] **Step 3 : écrire** `mirror_axis.rs` et le câblage.
- [ ] **Step 4 : relancer** : PASS, puis `cargo test -p asciitect_app --locked`.
- [ ] **Step 5 : commit** `feat(app): mirror axes show on the canvas and move by their handles`

### Task 7: le banc Edge dessine en miroir

**Files:**
- Modify: `packaging/web-bench/bench.mjs` (un `scenario`)

- [ ] **Step 1 : écrire le scénario** `draws in mirror and keeps the axis` : allumer
  `Mirror left-right`, choisir un pinceau `/`, tracer une ligne du côté gauche, enregistrer ; le
  fichier téléchargé commence par `asciitect 3`, contient une ligne `mirror <cols> -`, et la case
  reflétée porte le glyphe de `\` ; le rouvrir laisse l'interrupteur allumé.
- [ ] **Step 2 : lancer** `.\packaging\build-web.ps1` puis `.\packaging\test-web.ps1` (outil
  PowerShell) : scénario vert, tous les autres aussi.
- [ ] **Step 3 : commit** `test(web): Edge draws in mirror and keeps the axis in the file`

### Task 8: vérification et compte rendu

**Files:**
- Modify: `docs/superpowers/plans/2026-10-21-lot7a-formes.md` (section « État »)
- Modify: `docs/superpowers/specs/2026-10-17-lot-7a-outils-design.md` (tableau de la section 1 :
  morceau 4 « codé (section 6) »)

- [ ] **Step 1 : lancer** `.\verify.ps1` (outil PowerShell, à la racine du worktree) :
  `PASS`.
- [ ] **Step 2 : écrire la section « État »** : verdict, nombre de tests, déroulé, arbitrages pris
  en route, reports, et ce que Mickaël doit regarder à l'œil (au moins : dessiner un visage en
  miroir sur le bureau et dans Edge ; Maj + ellipse sur la police 8 × 16 ; la poignée au-dessus
  de celle du milieu ; la ligne des options dans une fenêtre étroite).
- [ ] **Step 3 : commit** `docs(plan): lot 7a piece 4 status`

## Remise à jour sur `main` et fusion (contrôleur, après la tâche 8)

1. `git merge main` dans le worktree (créé à la main, pas par l'application). Résoudre les
   conflits en gardant les deux intentions ; relancer les tests touchés.
2. Relancer `verify.ps1` sur l'arbre fusionné : `PASS`.
3. Demander à Mickaël avant d'avancer `main` et avant de pousser.

## État

**Verdict, 2026-10-22 :** `verify.ps1` passe sur `681c50a`, la branche remise à jour sur `main`
`095e90a` (lot C : copie de secours en ligne, archives Linux, journal des versions) :
- 1 632 tests, aucun échec (5 ignorés, ceux du film, comme avant) ;
- banc Edge entièrement vert, dont le nouveau scénario du dessin en miroir.

**Avant la fusion, 2026-10-22 :** `main` avait reçu la nouvelle timeline (`6403bd1`). Après la
remise à jour (conflits dans `icons.rs`, réunion des deux listes, et le seuil de 95 points dans
`animation.rs`), `verify.ps1` passe sur `c6eb4f1` : 1 679 tests, aucun échec, banc Edge vert.

**Déroulé :**
- Sept tâches de code, chacune faite puis relue par un sous-agent (sonnet ; opus pour les reflets
  et les poignées). Une ronde de correction à la tâche 4.
- Tâche 5 : la ligne des options passait sur trois rangées à 880 × 560 (dessin de 63 points de
  haut). **Décision de Mickaël (A1, ligne compacte)** : « Filled » en icône seule, « Mirror »
  réduit à ses deux icônes, mots de Fill raccourcis à l'écran (« Local », « All », « Frames » ;
  les noms complets restent dans les infobulles et l'accessibilité). Une rangée à 1 280 × 800
  (dessin de 415 points, comme avant), deux à 880 × 560.
- Relecture d'ensemble (opus) : « prête après corrections ». Une vague de huit corrections, relue :
  Ctrl+Z pendant le glissement d'un axe, aperçu du crayon qui repasse sur un reflet, garde de
  `ReplaceCanvas`, Ellipse dans les tests « rien ne bouge » aux deux tailles, nettoyages.
- Remise à jour sur `main` : un conflit dans `files.mjs` (le scénario et le `return` de `main`
  gardés tous les deux).

**Arbitrages pris en route** (chacun : le choix, la raison, ce qu'il coûte s'il est faux) :
- **Ordre de repli compté depuis la propriétaire** (spec 6.7 corrigée) : l'ordre fixe cassait la
  symétrie avec deux axes. Coût : aucun avec un seul axe.
- **Un clic de remplissage hors de l'image ne fait rien**, même si un reflet tomberait dedans : la
  bande du bord sert aux poignées. Le crayon, lui, peut peindre un reflet depuis l'extérieur.
- **Remplissage pas toujours symétrique** quand l'axe est décentré ou l'appui sur l'axe : la zone
  s'arrête au bord de l'image. Inhérent à la règle de la spec.
- **Formes pleines limitées à l'image et à ses reflets** : un glissement très loin aurait
  construit des millions de cases à chaque image.
- **Dessin de 97 points (et non 109) à 880 × 560** : les icônes de 30 points restent cliquables.
- **Pas d'aperçu des reflets pendant qu'on fait glisser un axe** ; **axes et poignées cachés quand
  le dessin n'est pas modifiable** (lecture, panneau de taille), comme les poignées de taille.
- **Un glissement d'axe s'arrête** dès que la symétrie ou la taille change sous lui (Ctrl+Z,
  ouverture d'un fichier) : rien n'est appliqué au relâchement.
- **Petites ellipses** : un cadre de 2 cases ou moins de large ou de haut est rempli en entier ;
  une ellipse de 4 lignes de haut (8 × 4) ressemble à un rectangle arrondi, seule forme possible
  sans bloc de 2 × 2.

**Reports, sans gravité :**
- Le banc Edge atteint l'interrupteur et le glyphe `/` par leur position à l'écran : à revoir si
  la ligne des options ou la liste des glyphes bougent. La poignée de l'axe n'y est pas exercée.
- La priorité de la poignée sur la bande de taille tient à l'ordre d'enregistrement egui (commenté).
- Pas de test d'interface qui lâche Maj au milieu d'un glissement (le cœur le couvre).

**À regarder à l'œil par Mickaël :**
- Dessiner un visage avec « Mirror left-right », puis les deux axes ; un trait qui traverse l'axe.
- Faire glisser une poignée, surtout celle posée sur la petite poignée de taille du milieu.
- Maj + Ellipse avec la police 8 × 16 : un cercle ; « Filled » sur le rectangle et l'ellipse.
- La ligne des options : icônes « Filled » et « Mirror », mots « Local / All / Frames », dans une
  fenêtre étroite et en plein écran.
- Le même dessin en miroir dans Edge, enregistré puis rouvert.
