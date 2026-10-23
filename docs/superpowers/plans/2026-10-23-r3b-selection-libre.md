# R3b : sélection libre (variantes, lasso, baguette), plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** La sélection devient une forme libre de cases ; le bouton Select porte trois variantes (rectangle, lasso, baguette) ouvertes par un second clic ou par M, Q, W ; Maj ajoute, Alt retire ; la baguette prend les cases que Fill peindrait.

**Architecture:** Un type pur `Region` dans `asciitect_core` (rectangle englobant, bits tassés partagés, rectangle plein sans bits) remplace `Option<CellRect>` dans la session, l'historique, la sélection flottante et le presse-papiers. La variante est un réglage de l'outil `Select` (`SelectShape`), la combinaison un état lu à l'appui (`Combine`, comme `set_square_shapes`). `asciitect_app` peint le contour en segments mis en cache, ouvre le menu des variantes et passe les modificateurs.

**Tech Stack:** Rust 2024 (1.98), egui/eframe 0.36, egui_kittest, `verify.ps1`, banc Edge (`packaging/test-web.ps1`).

**Spec:** `docs/superpowers/specs/2026-10-23-r3b-selection-libre-design.md` (maquette `docs/maquettes/r3b/maquette-r3b.png`). La lire avant toute tâche.

## Global Constraints

- **Un rectangle se comporte exactement comme aujourd'hui** : tous les tests existants de sélection, presse-papiers, retournement, annulation passent ; seuls leurs types changent (`CellRect` vers `Region`), jamais leur intention.
- **Rien ne bouge** : ouvrir le menu, changer de variante, allumer Writes et Fill pour la baguette ne déplacent aucun bouton ni le dessin (`tests/ui/steady.rs`, `styled_window`).
- **Mémoire** : une sélection rectangulaire ne porte pas de bits ; une forme libre porte 1 bit par case de son rectangle englobant, dans un `Arc` (cloner pour l'historique ne copie pas). Une sélection de toute une image de 50 millions de cases ne doit ni geler ni multiplier la mémoire par le nombre d'étapes d'annulation.
- **Textes** : tout texte visible passe par `asciitect_text` (clé + table `en`) ; contrôle `tests/raw_text.rs` (`// text-ok` pour une donnée) ; jamais de tiret long.
- Pas de changement de format de fichier, pas de nouvelle dépendance, pas de nouvelle préférence.
- Bureau et version web : clippy wasm propre, banc Edge vert.
- Code et commentaires en anglais, style des fichiers voisins (doc comments complets), fins de ligne LF.
- Cargo : depuis l'outil PowerShell, `cmd /c "powershell -NoProfile -Command "". C:\Users\micka\Desktop\Asciitect\.claude\worktrees\reprises\scripts\toolchain.ps1; Set-Location C:\Users\micka\Desktop\Asciitect\.claude\worktrees\reprises; cargo …"" > %TEMP%\r3b-out.txt 2>&1"` puis lire le fichier (l'outil Bash ne lie pas : son `link.exe` masque MSVC). `verify.ps1` : `cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\micka\Desktop\Asciitect\.claude\worktrees\reprises\verify.ps1 > %TEMP%\asciitect-verify.txt 2>&1"`, environ 6 min.
- Travailler dans `C:\Users\micka\Desktop\Asciitect\.claude\worktrees\reprises` (branche `reprises-ascii-motion`), jamais dans le dossier principal. Ne jamais effacer de fichiers hors du dépôt ; le banc Edge n'envoie jamais Ctrl+C/V.

## Review Focus

1. **Forme qui sort du dessin** pendant un déplacement ou après une rotation près d'un bord : au dépôt, la sélection garde seulement les cases dans le dessin, ou disparaît si aucune n'y reste ; pas de panique (Task 2).
2. **Sélection flottante d'un lasso posée sur des cases pleines** : les cases hors forme du rectangle englobant laissent le dessin intact ; les cases vides dans la forme restent transparentes, comme aujourd'hui (Task 2).
3. **Annuler et rétablir** après un déplacement, une rotation, un effacement de forme libre : la forme revient exacte, trous compris (Task 2).
4. **Alt qui retire tout** puis Maj qui ajoute sur une sélection vide ; appui avec Maj dans la sélection : nouvelle forme, pas de déplacement (Task 3).
5. **Lasso qui se croise, qui sort du dessin, clic sans glisser** (Task 3).
6. **Alt dans Edge** : le navigateur ne prend pas le focus après un Alt-glisser (Task 6).
7. **Sélection de 50 millions de cases** : contour calculé une fois, peint en 4 segments pour un rectangle ; aucune allocation par image proportionnelle au dessin (Tasks 1, 5).

### Task 1: Le type `Region`

**Files:**
- Create: `crates/asciitect_core/src/region.rs` (+ `mod` et réexport dans `lib.rs`)
- Test: tests unitaires dans le même fichier (style de `brush_tip.rs`, `cell_shape.rs`)

**Interfaces:**
- Produces :
  - `pub struct Region` (`Clone`, `Debug`, `PartialEq`, `Eq`) : origine `x, y: i32` (peut sortir du dessin pendant un déplacement), taille `w, h: u32` (au moins 1), et des bits optionnels `Option<Arc<[u64]>>` tassés ligne par ligne (`None` = rectangle plein). Invariants : jamais vide ; le rectangle englobant est serré (première et dernière ligne et colonne ont au moins une case) ; une forme dont toutes les cases sont prises est normalisée en `None`, de sorte que deux régions égales en cases sont `==`.
  - `Region::rect(x: i32, y: i32, w: u32, h: u32) -> Option<Region>` (`None` si `w` ou `h` vaut 0) ; `impl From<CellRect> for Region` (le `CellRect` n'est jamais vide dans le code appelant ; sinon `debug_assert`).
  - `Region::from_cells(cells: impl IntoIterator<Item = (i32, i32)>) -> Option<Region>` (doublons permis, `None` si vide).
  - `bounds(&self) -> Outline` (l'`Outline` existant de `session.rs`, déplacé dans `region.rs` ou réexporté sans changer son chemin public `asciitect_core::Outline`) ; `is_rect(&self) -> bool` ; `contains(&self, (x, y)) -> bool` ; `cells(&self) -> impl Iterator<Item = (i32, i32)>` ligne par ligne ; `len(&self) -> u64`.
  - `union(&self, other: &Region) -> Region` ; `minus(&self, other: &Region) -> Option<Region>` ; `clipped(&self, cols: u32, rows: u32) -> Option<Region>` (cases dans `0..cols`, `0..rows`).
  - `translated(&self, dx: i32, dy: i32) -> Region` (les bits sont partagés, seul l'origine change) ; `at(&self, x: i32, y: i32) -> Region` (même forme, origine donnée).
  - `turned(&self, turn: Turn) -> Region` : la forme tournée dans son propre rectangle, origine inchangée (la session place l'origine avec `turned_origin`), même convention d'indices que `Clip::turned`.
  - `edges(&self) -> Vec<Edge>` : les bords entre une case prise et une case non prise (ou l'extérieur), en coordonnées de coins de cases **relatives à l'origine**, fusionnés en segments maximaux. `pub enum Edge { Horizontal { y: u32, x0: u32, x1: u32 }, Vertical { x: u32, y0: u32, y1: u32 } }` (ou une forme équivalente). Un rectangle donne exactement 4 segments.

- [ ] **Step 1: Tests** :
  - `a_rectangle_has_no_bits_and_four_edges` ; `from_cells_of_a_full_block_is_the_rectangle` (`==` à `Region::rect`).
  - `from_cells_keeps_a_tight_box` : cases (5, 3) et (7, 4) → origine (5, 3), 3 × 2, 2 cases, `contains((6, 3)) == false`.
  - `union_and_minus` : deux rectangles qui se chevauchent ; un rectangle moins son centre a un trou (8 cases sur 9, `edges` donne 8 segments : 4 dehors, 4 autour du trou) ; moins lui-même → `None`.
  - `turned_matches_the_clip_convention` : une forme en L de 3 × 2 tournée à droite, à gauche, retournée horizontalement et verticalement, comparée case par case à la formule de `Clip::turned`.
  - `clipped_drops_what_is_outside` : origine (-2, -1) ; `clipped` garde les cases à `x >= 0`, `y >= 0` ; tout dehors → `None`.
  - `translated_shares_the_bits` (`Arc::ptr_eq` par un accesseur de test ou en comparant les pointeurs).
  - `edges_of_a_staircase` : une diagonale de 3 cases donne les segments attendus (écrits en dur).
  - `a_whole_large_picture_stays_cheap` : `Region::rect(0, 0, 10_000, 5_000)` : `edges().len() == 4`, `len() == 50_000_000`, `clone()` ne copie rien (pas de bits). Une forme libre de 7 000 × 7 000 (rectangle moins une case) : `edges` en temps linéaire, mesuré en release (`#[cfg_attr(debug_assertions, ignore)]`, moins de 1 s), noter la mesure dans l'État.
- [ ] **Step 2:** FAIL, code, PASS. `cargo clippy -p asciitect_core --all-targets` propre, clippy wasm.
- [ ] **Step 3:** Commit `feat(core): a free-form region of cells, rectangles without bits`.

### Task 2: La session sélectionne des `Region`

**Files:**
- Modify: `crates/asciitect_core/src/session.rs` (champ `selection`, `Drag::selection_before`, `Clip` gagne `shape: Region` relative à (0, 0), `clip_rect` peut rester pour le rectangle tiré), `crates/asciitect_core/src/session/selection.rs` (toutes les opérations), `crates/asciitect_core/src/history.rs` (`Selections` en `Option<Region>`, `Clone` au lieu de `Copy`), `session/animation.rs`, `session/resize.rs`, `crates/asciitect_app/src/app.rs` (`paste_point` : coin du rectangle englobant), `crates/asciitect_app/src/canvas.rs` et `canvas_overlay/floating.rs` (compilation seulement : peindre `bounds()` en attendant la Task 5).
- Test: `crates/asciitect_core/tests/selection_shape.rs` (nouveau), tests existants adaptés au type.

**Interfaces:**
- Consumes : `Region` (Task 1).
- Produces :
  - `Session::selection(&self) -> Option<&Region>` ; `selection_outline(&self) -> Option<Region>` (forme dessinée maintenant : flottante à sa place, rectangle en cours de tirage, sélection qui suit le pointeur, ou au repos) ; `selection_source_outline(&self) -> Option<Region>` ; `selection_revision(&self) -> u64` qui augmente quand la **forme** de `selection_outline` change (pas quand elle seulement se déplace : un déplacement ne change que l'origine).
  - `pub(crate) fn set_selection(&mut self, region: Option<Region>)` utilisé par la Task 3 (augmente la révision, coupe au dessin).
  - Floating : `source: Option<Region>` ; la forme flottante est `clip.shape.at(at.0, at.1)`.
  - Règles :
    - Lever une sélection (`selected_clip`) : rectangle englobant, cases hors forme vides dans le clip, `shape` = la forme relative.
    - `placement_changes` : vide les cases de la **source** (forme) ; écrit les cases non vides du clip **dans la forme** ; les cases hors forme du clip ne s'écrivent jamais.
    - `selection_preview_at` : même règle (hors forme : le dessin d'origine, sauf si la case est dans la source).
    - `commit_floating` : sélection = forme posée, coupée au dessin (`clipped`), `None` si plus rien.
    - `begin_selection_move` : appui « dans » = dans la forme (pas dans le rectangle englobant) ; sur une sélection flottante, l'ancien comportement (appui hors du rectangle flottant : elle saute au point).
    - `delete_selection`, `copy`, `cut`, `turn_selection`, `move_selection` : sur la forme. `turn_selection` tourne aussi la forme (`Region::turned`) et place l'origine par `turned_origin`.
    - Presse-papiers : le clip garde sa forme ; `paste` fait flotter la forme ; `clipboard_text` écrit une espace pour les cases hors forme ; un texte collé (`paste_system_text`) a la forme de tout son rectangle.
    - `select_all` : `Region::rect(0, 0, cols, rows)`.
    - Historique : `Selections { before, after }` en `Option<Region>` ; `restore_selection` inchangé dans son principe.

- [ ] **Step 1: Tests** (`tests/selection_shape.rs`, session 8x16, dessin de 12 × 6 rempli de glyphes distincts par case) ; pour fabriquer une forme sans la Task 3, un accesseur de test `#[doc(hidden)] pub fn select_region(&mut self, Region)` est permis s'il appelle `set_selection` :
  - `moving_an_l_shape_moves_only_its_cells` : forme en L, `move_selection(3, 0)` : les cases du L sont parties et reposées 3 plus loin, les cases du rectangle englobant hors L sont intactes aux deux endroits ; la sélection est le L décalé.
  - `delete_empties_only_the_shape` ; `cut_then_paste_keeps_the_shape` (`selection_outline` après `paste` = même forme) ; `clipboard_text_writes_spaces_outside_the_shape`.
  - `turning_an_l_turns_its_shape` : `turn_selection(RotateRight)` : cases et forme tournées, origine par `turned_origin`.
  - `a_shape_dropped_half_outside_is_clipped` : forme déplacée à cheval sur le bord gauche, déposée : sélection = cases dans le dessin ; entièrement dehors : `None`, sans panique.
  - `undo_and_redo_bring_back_the_shape` : forme à trou, déplacement, `undo` : grille et forme d'avant (trou compris) ; `redo` : celles d'après.
  - `the_revision_moves_with_the_shape_not_the_place` : déplacer une flottante ne change pas `selection_revision`, la tourner la change.
  - Les tests existants (`tests/selection.rs`, `turn_selection.rs`, `undo_selection.rs`, `clipboard_glyphs.rs`, `paste_text.rs`, tests de `session.rs`, tests UI qui lisent `selection()`) : verts après adaptation de type seulement.
- [ ] **Step 2:** FAIL, code, PASS. `cargo test --workspace`, clippy, clippy wasm.
- [ ] **Step 3:** Commit `feat(core): the selection is a free-form region; move, copy, turn and undo keep its shape`.

### Task 3: Variantes, lasso, baguette, Maj et Alt dans la session

**Files:**
- Modify: `crates/asciitect_core/src/session.rs` (`Drag` gagne `combine` et `path`, `pointer_down_by`, `pointer_drag`, `pointer_up_by`, `selection_outline`), `session/selection.rs`, `lib.rs` (réexports).
- Test: `crates/asciitect_core/tests/free_selection.rs` (nouveau).

**Interfaces:**
- Consumes : `Region`, `set_selection`, `flood_cells`, `matching_cells`, `line_cells`, `self.mask`, le réglage Local / All du remplissage (`FillMode::everywhere`).
- Produces :
  - `pub enum SelectShape { Rect, Lasso, Wand }` (`Copy`, `Eq`, `Debug`, `Default` = `Rect`), `SelectShape::ALL` dans cet ordre ; `Session::select_shape()`, `Session::set_select_shape(shape)` (annule un geste de sélection en cours comme un changement d'outil ; pas dans l'historique ; non enregistré).
  - `pub enum Combine { Replace, Add, Remove }` (`Default` = `Replace`) ; `Session::set_combine(combine)` appelé à chaque image par l'interface (comme `set_square_shapes`) ; la valeur est **figée dans le `Drag` à l'appui**.
  - `Session::lasso_path(&self) -> Option<&[(i32, i32)]>` : les cases traversées par le lasso en cours, pour l'aperçu.
  - Règles :
    - À l'appui avec `Select` : `moving` seulement si `combine == Replace` et (flottante, ou point dans la forme). Sinon, avec `Replace`, la sélection disparaît à l'appui (comme aujourd'hui) ; avec `Add` / `Remove`, elle reste.
    - Rectangle : au lâcher, forme = rectangle tiré (`clip_rect`). Pendant le tirage, `selection_outline` montre le résultat combiné.
    - Lasso : `path` reçoit les cases de `line_cells(précédent, point)` à chaque `pointer_drag` (points hors dessin bornés par `clamp` comme les autres gestes). Au lâcher : forme = cases du chemin ∪ cases dont le centre est dans le polygone des centres du chemin fermé, règle « non nul » ; puis coupée au dessin. Clic sans glisser : la case cliquée (si elle est dans le dessin).
    - Baguette : à l'appui, si la case est dans le dessin, forme = `matching_cells(grid, cell, mask)` si Local / All est sur « All », sinon `flood_cells(grid, point, mask)`, sur le calque et l'image courants ; glisser ne fait rien ; hors du dessin, forme vide. Le résultat s'applique à l'appui (le lâcher ne change rien).
    - Combinaison : `Replace` → la forme (ou `None` si vide) ; `Add` → union avec la sélection d'avant ; `Remove` → différence, `None` si vide.
    - Annuler le geste (Échap pendant le glissement) rend `selection_before`, pour les trois variantes.
    - Le bouton droit ne peut toujours pas porter Select (inchangé).

- [ ] **Step 1: Tests** (`tests/free_selection.rs`, dessin 20 × 10) :
  - `the_rectangle_variant_is_unchanged` : sans `set_select_shape`, tirer un rectangle donne le même résultat qu'avant.
  - `a_lasso_loop_takes_its_path_and_inside` : boucle carrée par 4 coins (2, 2) (8, 2) (8, 6) (2, 6) et retour : sélection = rectangle 2..=8 × 2..=6 ; un triangle : les cases attendues écrites en dur.
  - `a_crossing_lasso_takes_all_it_surrounds` : un huit ; les deux boucles sont prises (non nul).
  - `a_lasso_click_takes_one_cell` ; `a_lasso_past_the_edge_is_clipped`.
  - `the_wand_takes_what_fill_would_paint` : pour un dessin donné, mêmes cases que `flood_cells` et `matching_cells` ; changer les interrupteurs Writes (glyphe seul, couleur seule) change la forme ; « All » prend aussi les îlots non voisins.
  - `the_wand_outside_the_picture_takes_nothing`.
  - `shift_adds_and_alt_removes` : pour chaque variante : `Add` ajoute, `Remove` retire, retirer tout donne `None`, `Add` sur `None` donne la forme.
  - `with_shift_a_press_inside_starts_a_new_shape` : pas de déplacement, la grille ne change pas.
  - `the_combine_is_read_at_the_press` : `set_combine(Add)` après l'appui ne change pas un geste commencé en `Replace`.
  - `escape_brings_back_the_selection_before` pour les trois variantes.
  - `changing_the_variant_cancels_a_selection_gesture`.
- [ ] **Step 2:** FAIL, code, PASS ; `cargo test --workspace`, clippy, clippy wasm.
- [ ] **Step 3:** Commit `feat(core): lasso and magic wand selections, Shift adds and Alt removes`.

### Task 4: Le bouton à variantes, son menu et les touches

**Files:**
- Modify: `crates/asciitect_app/src/tools.rs` (icône de la variante, triangle, menu par `egui::Popup` comme le menu du pinceau dans `tool_options.rs`), `crates/asciitect_app/src/icons.rs` (`Icon::Lasso`, `Icon::Wand`, dessinées dans le style des voisines ; `Icon::Select` reste le rectangle), `crates/asciitect_app/src/shortcuts.rs` (`Action::Lasso` touche Q, `Action::Wand` touche W ; `Action::Select` choisit aussi la variante rectangle ; ordre de `ALL`, aide, recherche), `crates/asciitect_app/src/app/keyboard.rs` (exécution), `crates/asciitect_app/src/editor.rs` ou l'état qui garde le menu ouvert (Échap ferme seulement le menu, comme `BrushMenu::is_open`), `asciitect_text` (`keys/tools.rs`, `en/tools.rs`, `keys/shortcuts.rs`, `en/shortcuts.rs`).
- Test: `crates/asciitect_app/tests/ui/free_selection.rs` (nouveau module de `tests/ui/main.rs`), `steady.rs`, tests de `shortcuts.rs` et `tools.rs`.

**Interfaces:**
- Consumes : `SelectShape`, `select_shape`, `set_select_shape` (Task 3).
- Produces : noms accessibles « Rectangle selection », « Lasso », « Magic wand » (lignes du menu, boutons) ; le bouton Select a pour nom accessible le nom de sa variante courante (le test de R3a `every_tool_button_is_whole_beside_the_timeline` cherche les boutons par `Action::label()` : l'adapter pour qu'il trouve toujours le bouton Select, quelle que soit la variante) ; infobulle : « <variante> · <touche> », puis une ligne « Click again: Lasso, Magic wand » (les deux autres variantes avec leurs touches), puis la ligne du clic droit inchangée.
- Règles :
  - Clic sur Select alors que Select est l'outil du clic gauche : ouvre le menu (bascule). Sinon : choisit Select, menu fermé.
  - Un choix dans le menu : `set_select_shape`, outil Select, menu fermé.
  - Échap avec le menu ouvert : ferme le menu, ne désélectionne pas ; un second Échap fait ce qu'il fait aujourd'hui.
  - Triangle : petit triangle plein dans un coin du bouton qui ne recouvre pas `badge_rect` (le badge du clic droit), même couleur que l'icône ; seul Select en porte un dans ce lot (une liste ou un `fn has_variants(action)` prête pour R3c).
  - Q et W : comme M, ne valent pas pendant la saisie d'un texte ou dans un champ (même garde que les autres touches d'outil).
- [ ] **Step 1: Tests UI** :
  - clic sur Select (autre outil choisi) : Select choisi, pas de menu ; second clic : menu avec les trois lignes ; clic sur « Lasso » : variante lasso, menu fermé, icône et nom accessible du bouton = « Lasso » ; Échap avec le menu ouvert : menu fermé, sélection gardée ; clic dehors : menu fermé.
  - Q : outil Select, variante lasso ; W : baguette ; M : rectangle ; pendant la saisie d'un texte, Q s'écrit.
  - l'infobulle selon la variante ; F1 liste « Lasso » et « Magic wand », la recherche « wand » les trouve.
  - `steady.rs` : ouvrir et fermer le menu, changer de variante ne déplacent ni les autres outils, ni la ligne des réglages, ni le dessin, à 880x560 et 1280x800.
  - le triangle ne touche pas `badge_rect` (test de géométrie dans `tools.rs`).
- [ ] **Step 2:** FAIL, code, PASS ; clippy, clippy wasm.
- [ ] **Step 3:** Commit `feat(ui): the Select button holds Rectangle, Lasso and Magic wand, M Q W`.

### Task 5: Le dessin : contour, lasso, Maj et Alt, réglages de la baguette

**Files:**
- Modify: `crates/asciitect_app/src/canvas.rs` (passer `Combine` depuis `ui.input(|i| i.modifiers)` à côté de `set_square_shapes` : Maj → `Add`, Alt → `Remove`, les deux → `Remove`, rien → `Replace` ; peindre `selection_outline()` par ses `edges()` en cache ; peindre `lasso_path()` en pointillé bleu ; `GESTURES` gagne deux lignes « Shift + drag with Select : add to the selection », « Alt + drag with Select : remove from it »), `crates/asciitect_app/src/canvas_overlay/floating.rs` (contour de la source et de la flottante par la forme), `crates/asciitect_app/src/tool_options.rs` (Writes et Fill allumés quand l'outil gauche est Select en baguette ; « Frames » grisé dans ce cas, avec infobulle ; texte `TipFillGreyed` qui cite la baguette), `asciitect_text`.
- Test: `crates/asciitect_app/tests/ui/free_selection.rs`, `steady.rs`, tests du module `canvas.rs`.

**Interfaces:**
- Consumes : `selection_outline`, `selection_source_outline`, `selection_revision`, `lasso_path`, `set_combine`, `Region::edges` (Tasks 1 à 3).
- Règles :
  - Cache : le canvas garde `(revision, Vec<Edge>)` et ne recalcule `edges()` que si `selection_revision()` change ; à chaque image il translate les segments par l'origine courante de la forme et ne peint que ceux qui coupent la zone visible. Trait 1 pt, `theme::BLUE`, à l'extérieur des cases comme aujourd'hui pour un rectangle (le rendu d'un rectangle ne change pas au pixel près : test de pixels existant inchangé).
  - Ne rien allouer par image en proportion du dessin.
- [ ] **Step 1: Tests** :
  - Maj tenu à l'appui (événements kittest avec modificateurs) ajoute, Alt retire ; Maj relâché pendant le geste ne change rien.
  - un lasso tiré à la souris dans la fenêtre donne la sélection attendue ; pendant le geste, le chemin est peint (pixels bleus sur les cases du chemin).
  - le contour d'une forme en L est peint en escalier (lecture de pixels, comme les tests de contour voisins) ; un rectangle est peint comme avant.
  - choisir la baguette (W) : les groupes Writes et Fill sont actifs, « Frames » grisé avec son infobulle ; repasser au rectangle : Fill grisé comme avant ; `steady.rs` : rien ne bouge.
  - la recherche de l'aide trouve « Shift » et « Alt ».
- [ ] **Step 2:** FAIL, code, PASS ; clippy, clippy wasm.
- [ ] **Step 3:** Commit `feat(ui): free-form outlines, the lasso path, Shift and Alt, wand options`.

### Task 6: Banc Edge et fin du lot

**Files:**
- Modify: `packaging/web-bench/*.mjs` (scénario « sélection libre »).

- [ ] **Step 1:** Scénario Edge : `Q`, un lasso tiré sur le dessin d'exemple, puis Alt enfoncé, un glissement qui retire une partie, Alt relâché ; vérifier la forme (par l'état exposé au banc s'il existe, sinon par les pixels du contour) ; puis une touche d'outil (`B`) arrive encore à l'application (le navigateur n'a pas pris le focus sur Alt). Lancer `packaging/test-web.ps1` : PASS.
- [ ] **Step 2:** `verify.ps1` : PASS (nombre de tests, taille du wasm et marge sous 12 Mio notés).
- [ ] **Step 3:** Section État de ce plan (décisions prises en route, reports, liste « à regarder à l'œil » sur le PC) et une ligne dans l'État de la feuille de route. Documentation en français, sans tiret long.
- [ ] **Step 4:** Commit `docs: R3b done`.

## État

- 2026-10-23 : plan écrit.
- 2026-10-23 : lot R3b fait sur la branche `reprises-ascii-motion` (commits `8b935d5` à `9f590ac`, depuis `3d7bc09`). Six tâches relues une à une (une correction : la baguette construisait une liste de toutes les cases), relecture d'ensemble, une vague de correction re-relue. `verify.ps1` : ALL CHECKS PASSED (2 490 tests, banc Edge compris). Banc Edge : 372 vérifications, toutes vertes. Wasm 8 234 247 octets, marge 4 348 665 octets sous 12 Mio.
- Mesures (release) : contour d'une forme libre de 7 000 x 7 000 calculé en 124 ms (seuil 1 s) ; baguette sur la plus grande image (1 024 x 1 024, `MAX_CANVAS`) en 5,5 ms (Local) et 2,5 ms (All). Une image fait au plus 1 024 x 1 024 cases ; les 50 millions de la spec valent pour tout le dessin (calques et images) : la sélection d'une image reste donc petite. Pire cas du dessin du contour (baguette « All » sur un damier de 1 024 x 1 024, environ 2 millions de bords) : 440 ms par image avant garde-fou, 0,12 ms après ; au-delà de 10 000 bords visibles, le contour devient le cadre de la forme (illisible case à case à cette densité). Ce damier garde environ 40 Mo de bords en mémoire et 23 à 45 ms de calcul à chaque changement de forme (pas à chaque image).
- Décisions prises en route (choix · raison · comment annuler) :
  - Changer de variante garde une copie collée qui flotte (seul un geste de sélection en cours est annulé) · perdre un collage sans prévenir serait pire · une ligne dans `set_select_shape`.
  - Avec Maj ou Alt, un appui pendant qu'une copie flotte la pose d'abord, puis commence la nouvelle forme ; Échap ne la relève pas · comme un clic ailleurs aujourd'hui · une condition dans `pointer_down_by`.
  - La baguette, appuyée dans la sélection sans touche, la déplace (spec : « quelle que soit la variante ») · Photoshop ferait une nouvelle sélection · une condition.
  - Lasso : règle « non nul » sur le polygone des centres des cases du tracé, plus les cases du tracé et du trait de fermeture.
  - Le triangle des boutons à variantes est en bas à gauche (le badge du clic droit est en bas à droite, utile pour Rectangle en R3c) ; la maquette le montrait en bas à droite.
  - Un rectangle garde exactement l'ancien trait d'egui ; une forme libre est peinte en bandes (mêmes pixels à 100 % et 200 %, un ton plus clair à 125 %) · aucun changement visible pour le rectangle · retirer une branche dans `SelectionOutline::paint`.
  - Textes visibles, gardés tels quels par Mickaël (2026-10-23) : l'action M s'appelle « Rectangle selection » (aide et bouton) ; infobulle « Click again: Lasso · Q, Magic wand · W » ; ligne d'aide « Remove from the selection » ; infobulle de Fill grisé « ...or the Magic wand, to change how far they reach ».
  - Pas de nombre de cases choisies dans la barre d'état (montré par la maquette, écarté par la spec).
- Reports (mineurs, non traités) : `union`, `minus`, `clipped` parcourent tout le rectangle englobant (au plus 1 million de cases) ; `selection_revision` monte parfois sans changement de forme (un recalcul de plus) ; `Clip` garde `w` et `h` à côté de sa forme sans vérification ; la phrase « Click again » prend exactement deux noms (à revoir en R3c) ; une aide de test en double (`menu_row`) ; la règle des sommets du trait de fermeture du lasso n'a pas de test ; un tracé Maj ou Alt sur une très grande forme libre recombine à chaque case du pointeur (non mesuré).
- À regarder à l'œil sur le PC (fenêtre 880x560, puis plus grande, puis dans Edge) :
  - Les icônes du lasso et de la baguette, et le petit triangle du bouton Select : lisibles, bien placés.
  - Un second clic sur Select ouvre le menu à droite du bouton ; Échap le ferme sans désélectionner ; Q, W, M.
  - Un lasso à main levée, une boucle qui se croise ; la baguette en Local puis All, avec Writes sur glyphe seul.
  - Maj ajoute, Alt retire ; sur le bureau Windows, un appui seul sur Alt pendant le dessin n'ouvre pas le menu système de la fenêtre.
  - Déplacer, copier-coller, retourner et pivoter une forme en L : les cases hors forme ne bougent pas.
  - Le contour en escalier à plusieurs zooms, et en Edge à 125 %.
