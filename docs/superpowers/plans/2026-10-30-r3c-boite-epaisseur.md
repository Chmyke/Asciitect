# R3c : boîte à jonctions et épaisseur des formes, plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Le bouton Rectangle gagne la variante « boîte » en cinq styles qui se raccordent tout seuls aux traits de boîte déjà là, limités aux styles que la police du document sait montrer ; Ligne, Rectangle et Ellipse gagnent une épaisseur commune de 1 à 20.

**Architecture:** Un module pur `asciitect_core::boxes` calcule les bras d'une boîte et le caractère d'une case raccordée (il partage la table des bras de `turn.rs`). Deux fonctions pures de `shape.rs` donnent les contours épais. La session garde trois réglages (variante du bouton Rectangle, style, épaisseur) et donne un glyphe par case à l'aperçu et au relâchement. L'application ouvre le menu des variantes de Rectangle, fait suivre l'outil au groupe Brush et retient les réglages dans les préférences.

**Tech Stack:** Rust 2024, egui/eframe 0.36, egui_kittest, `verify.ps1`, banc Edge (`packaging/test-web.ps1`).

**Spec:** `docs/superpowers/specs/2026-10-30-r3c-boite-epaisseur-design.md`. La lire avant toute tâche : ses règles (bras, raccords, repli, épaisseur) font foi, ce plan ne les recopie pas.

## Global Constraints

- **Épaisseur 1 et rectangle ordinaire = exactement aujourd'hui** : aucun test existant ne change d'intention.
- **Rien ne bouge** : ouvrir le menu, changer de variante ou d'outil ne déplace aucun bouton ni le dessin (`tests/ui/steady.rs`, `styled_window`) ; le groupe Brush garde sa largeur.
- **Jamais un caractère absent de la police** : la boîte n'écrit que des glyphes que `Font::by_char` trouve.
- Pas de changement de format de fichier (format 6), pas de nouvelle dépendance. Trois préférences nouvelles : variante du bouton Rectangle, style de boîte, épaisseur.
- **Textes** : tout texte visible passe par `asciitect_text` (clé dans `keys/tools.rs`, anglais dans `en/tools.rs`) ; contrôle `tests/raw_text.rs` (`// text-ok` pour une donnée, par exemple les caractères d'un style) ; jamais de tiret long (`scripts/check-dashes.ps1`).
- Bureau et version web : clippy wasm propre, banc Edge vert.
- Code et commentaires en anglais, style des fichiers voisins (en-tête `//! ROLE:` / `INVARIANTS:` pour un nouveau module, doc comments complets), fins de ligne LF.
- Cargo : **jamais depuis Git Bash** (son `link.exe` masque MSVC). Depuis l'outil PowerShell : `cmd /c "powershell -NoProfile -Command "". C:\Users\micka\Desktop\Asciitect\.claude\worktrees\r3c\scripts\toolchain.ps1; Set-Location C:\Users\micka\Desktop\Asciitect\.claude\worktrees\r3c; cargo …"" > %TEMP%\r3c-out.txt 2>&1"` puis lire le fichier. `verify.ps1` : `cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\micka\Desktop\Asciitect\.claude\worktrees\r3c\verify.ps1 > %TEMP%\r3c-verify.txt 2>&1"`, environ 6 min, en arrière-plan ; **ne rien compiler pendant qu'il tourne**.
- Travailler dans `C:\Users\micka\Desktop\Asciitect\.claude\worktrees\r3c` (branche `r3c-boite`), jamais dans le dossier principal.

## Review Focus

1. **Boîte tirée sur une boîte d'un autre style sans caractère mixte dans la police** (épais sur double, simple sur double avec une police sans `╪`) : le repli donne un caractère de la police, jamais un absent ni une panique (Task 2).
2. **Boîte qui dépasse du dessin** : bords droits jusqu'au bord, pas de coin ou de bout parasite sur la dernière colonne visible ; aperçu = relâchement (Task 3).
3. **Police changée pendant que la boîte est en force** vers une police du PC (VGA) : style Heavy ou Rounded replié sur Single, menu grisé et info-bulle juste ; annuler le changement de police ne casse rien (Task 3).
4. **Épaisseur plus grande que la forme** (rectangle 3×3 épaisseur 20, ellipse plate d'une ligne) : forme pleine, aucune case hors du rectangle tiré (Task 1).
5. **Symétrie avec une boîte** qui touche son reflet sur l'axe : les deux copies se raccordent sur l'état d'avant le tracé, le résultat ne dépend pas de l'ordre des copies (Task 3).

---

### Task 1: Épaisseur dans le cœur

**Files:**
- Modify: `crates/asciitect_core/src/shape.rs`, `crates/asciitect_core/src/brush_tip.rs` (`corrected_extent` en `pub(crate)`), `crates/asciitect_core/src/session.rs` (`shape_cells`, `shape_writes`, réglage)
- Test: unitaires dans `shape.rs` ; `crates/asciitect_core/tests/thickness.rs` (nouveau)

**Interfaces:**
- Produces :
  - `pub fn thick_rect_cells(a: (i32, i32), b: (i32, i32), cols: u32, rows: u32) -> Vec<(i32, i32)>` : anneau de `cols` colonnes sur les côtés gauche et droit, `rows` lignes en haut et en bas ; `cols = rows = 1` donne `rect_cells(a, b)` (même ensemble).
  - `pub fn thick_ellipse_cells(a: (i32, i32), b: (i32, i32), cols: u32, rows: u32) -> Vec<(i32, i32)>` : ellipse pleine moins l'ellipse pleine intérieure réduite (spec) ; `1, 1` donne `ellipse_cells(a, b)`.
  - `pub(crate) fn corrected_extent(size: u32, geometry: CellGeometry) -> (u32, u32)` (existant, rendu visible).
  - `Session::thickness(&self) -> u8`, `Session::set_thickness(&mut self, t: u8)` (ramené dans `MIN_SIZE..=MAX_SIZE`, réglage hors annulation) ; défaut 1.
  - `Session::shape_tool(&self) -> Option<Tool>` : l'outil dont le groupe Brush montre l'épaisseur (gauche s'il est Line, Rect ou Ellipse et que le gauche n'est ni crayon ni gomme, sinon droit), à côté de `tip_tool`. La boîte compte comme Rect ici ; l'application grise elle-même.

- [ ] **Step 1: Tests** (`shape.rs` et `tests/thickness.rs`) :
  - `thick_rect_of_one_is_the_outline`, `thick_ellipse_of_one_is_the_outline` (pour plusieurs tailles, dont 1×1, 1×5, 7×3).
  - `thick_rect_ring` : (0,0)-(5,4), `cols = 2, rows = 1` → les cases attendues écrites en dur.
  - `too_thick_is_filled` : (0,0)-(2,2) épaisseur 20 → les 9 cases ; ellipse plate (0,0)-(9,0) → les cases de l'ellipse pleine ; aucune case hors du rectangle tiré.
  - Session, cellules 8×16 : rectangle épaisseur 3 donne `corrected_extent(3)` = (3, 2) ; cellules 8×8 : (3, 3).
  - Ligne épaisseur 3 : ensemble = union de `footprint(Round, 3)` sur `line_cells`.
  - `filled_ignores_thickness` ; `thickness_one_changes_nothing` (Rect, Ellipse, Line, avec symétrie) ; `thickness_is_not_an_undo_step` ; aperçu = relâchement.
- [ ] **Step 2: Les lancer, voir l'échec** (`cargo test -p asciitect_core thick`).
- [ ] **Step 3: Implémenter** ; `shape_cells` applique Maj (`square_corner`) avant l'épaisseur.
- [ ] **Step 4: Tests verts**, puis tout `asciitect_core`.
- [ ] **Step 5: Commit** `feat(r3c): shape thickness in the core`.

### Task 2: Le module `boxes`

**Files:**
- Create: `crates/asciitect_core/src/boxes.rs` (+ `mod`, réexports dans `lib.rs`)
- Modify: `crates/asciitect_core/src/turn.rs` (`Arm`, la table des bras, `arms_of(char)`, `char_of_arms`, `turned_arms` en `pub(crate)`)
- Test: unitaires dans `boxes.rs`

**Interfaces:**
- Produces :
  - `pub enum BoxStyle { Single, Double, Heavy, Rounded, Ascii }` (`Clone, Copy, Debug, Default = Single, PartialEq, Eq`), `BoxStyle::ALL` dans l'ordre du menu.
  - `pub fn style_chars(style: BoxStyle) -> &'static [char]` : le jeu exigé de la spec.
  - `pub fn missing_chars(style: BoxStyle, font: &Font) -> Vec<char>` : les caractères du jeu que `font.by_char` ne trouve pas, dans l'ordre du jeu.
  - `pub(crate) fn box_arms(a: (i32, i32), b: (i32, i32)) -> Vec<((i32, i32), Sides)>` : chaque case du contour avec ses directions (`Sides` = quatre booléens haut, droite, bas, gauche, ou l'équivalent), règles de la spec (une ligne, une colonne, une case).
  - `pub(crate) fn joined(existing: Option<char>, sides: Sides, style: BoxStyle, has: impl Fn(char) -> bool) -> char` : le caractère à écrire (raccord, mélange si `has`, sinon repli au style ; Rounded ; ASCII), règles de la spec.
  - `pub(crate) fn mirrored_sides(sides: Sides, turns: &[Turn]) -> Sides` (par `turned_arms`).

- [ ] **Step 1: Tests** :
  - `arms_of_a_box` : (0,0)-(3,2) → coins à deux bras, bords droits, intérieur absent ; une ligne (0,0)-(4,0) → toutes `left|right` ; une colonne ; une case → `left|right`.
  - `joined_on_empty` : chaque style, coin haut gauche → `┌ ╔ ┏ ╭ +`.
  - `t_and_cross` : `│` existant + bras gauche et droit en Single → `┼` ; `─` + coin haut gauche → `┬` ; `┐` + coin haut gauche à sa place → `┬`.
  - `mixed_if_the_font_has_it` : `║` + `─` gauche droite, `has` = tout → `╫` ; `has` sans `╫` → repli Single `┼`.
  - `heavy_over_double_falls_back` : `═` + bras haut bas Heavy → `╋`.
  - `rounded_corner_and_join` : vide + coin → `╭` ; `│` + coin → `├` ; `╭` existant + bras gauche → `┬`.
  - `ascii_rules` : vide + coin → `+`, `-` + bras haut bas → `+`, `|` sur bord vertical → `|` ; `┼` existant écrasé en ASCII ; `+` existant écrasé par Single.
  - `letters_are_overwritten` : `A` + coin → `┌`.
  - `missing_chars_of_a_pc_font` : une `Font` de test qui n'a que le jeu du PC (`PC_SET` de `asciitect_io::builtin` recopié dans le test) → Heavy et Rounded manquent leurs caractères, Single, Double et ASCII rien.
  - `every_fallback_is_in_the_style_set` : pour chaque style, chaque jeu de 2 à 4 bras, chaque existant de la table, `joined(.., has = jeu du style seul)` est dans `style_chars(style)`.
- [ ] **Step 2: Échec**, **Step 3: Implémenter**, **Step 4: Verts** (`cargo test -p asciitect_core boxes` puis `turn`).
- [ ] **Step 5: Commit** `feat(r3c): box arms and junctions`.

### Task 3: La boîte dans la session

**Files:**
- Modify: `crates/asciitect_core/src/session.rs` (réglages, `shape_writes`, `painted_preview`, relâchement, repli à un changement de police), `crates/asciitect_core/src/session/fonts.rs` si le changement de police y passe
- Test: `crates/asciitect_core/tests/boxes.rs` (nouveau)

**Interfaces:**
- Consumes : Task 1 (`thickness`), Task 2 (`box_arms`, `joined`, `mirrored_sides`, `missing_chars`).
- Produces :
  - `pub enum RectShape { Plain, Box }` (défaut `Plain`) ; `Session::rect_shape()`, `set_rect_shape(RectShape)` ; `Session::box_style()`, `set_box_style(BoxStyle) -> bool` (false, rien changé, si le style a des caractères absents) ; `Session::box_offered(style) -> Result<(), Vec<char>>` (les absents).
  - `Session::boxing(&self, tool: Tool) -> bool` : `tool == Rect && rect_shape == Box`.
  - `Session::painted_preview` donne pour une case de boîte le glyphe raccordé (même calcul que le relâchement, une seule fonction privée qui rend `((i32, i32), Reflection, Option<GlyphId>)` ou équivalent ; `preview()` garde sa signature si possible, sinon l'adapter dans `canvas_overlay.rs`).
  - Repli (spec) : après tout changement de police du document (y compris annuler et rétablir), si le style en force a des absents → Single, sinon ASCII, sinon `RectShape::Plain`.

- [ ] **Step 1: Tests** (`tests/boxes.rs`, police par défaut sauf mention) :
  - `a_box_draws_its_frame` : boîte (1,1)-(4,3) → cases lues en caractères (`┌──┐` / `│  │` / `└──┘`), intérieur intact.
  - `two_boxes_make_a_table` : deux boîtes qui partagent un bord, puis une troisième dessous → `├ ┤ ┬ ┴ ┼` aux bonnes places (grille écrite en dur).
  - `preview_equals_release` (Single et Double, avec symétrie verticale).
  - `box_past_the_edge` : (−2,1)-(3,3) → la colonne 0 porte `─` et pas de coin.
  - `mirror_joins_on_the_state_before` : axe vertical, boîte qui touche son reflet → même résultat que deux tracés successifs sans symétrie, quel que soit l'ordre.
  - `masks` : Writes sans Glyph → seules les couleurs changent ; `filled_box` → intérieur au glyphe courant, cadre en boîte ; `shift_squares_the_box` ; `one_undo_step`.
  - `pc_font_greys_heavy` : police VGA 8×16 (`asciitect_io::builtin`, ou une police de test au jeu du PC) → `set_box_style(Heavy) == false`, `box_offered(Heavy)` liste les absents.
  - `font_change_falls_back` : Heavy en force, police remplacée par une police du PC → Single ; annuler → la police revient, le style reste Single (pas de retour automatique, écrit dans le test comme comportement voulu).
  - `plain_rect_unchanged` : `RectShape::Plain` écrit le glyphe courant comme avant.
- [ ] **Step 2: Échec**, **Step 3: Implémenter**, **Step 4: Verts** (tout `asciitect_core`).
- [ ] **Step 5: Commit** `feat(r3c): the box in the session`.

### Task 4: Interface, touches, préférences

**Files:**
- Modify: `crates/asciitect_app/src/tools.rs` (variantes généralisées : Select et Rectangle ; `shown`, `tool_tip`, menu), `crates/asciitect_app/src/shortcuts.rs` (`Action::BoxTool`, touche `K` si libre partout, sinon une autre libre), `crates/asciitect_app/src/tool_options.rs` (groupe Brush qui suit `tip_tool` puis `shape_tool`), `crates/asciitect_app/src/icons.rs` (icône d'épaisseur, icône de boîte), `crates/asciitect_app/src/preferences.rs` (trois clés), `crates/asciitect_text/src/keys/tools.rs`, `crates/asciitect_text/src/en/tools.rs`, `crates/asciitect_app/src/canvas_overlay.rs` si `preview()` a changé
- Test: `crates/asciitect_app/tests/ui/boxes.rs` (nouveau, déclaré dans `ui/main.rs`), `ui/steady.rs`, `ui/preferences.rs`, `ui/brush_tip.rs`, `ui/layout.rs`

**Interfaces:**
- Consumes : Task 3 (`rect_shape`, `box_style`, `box_offered`, `boxing`), Task 1 (`thickness`, `shape_tool`).
- Produces : rien pour les tâches suivantes, sauf les noms accesskit lus par le banc Edge (Task 5) : le bouton Rectangle et les lignes du menu ont des noms stables pris dans `asciitect_text`.

- [ ] **Step 1: Tests UI** (kittest) :
  - Clic sur Rectangle choisi → menu de six lignes ; choisir Double → bouton montre la boîte, `session.box_style() == Double` ; Échap et clic dehors ferment ; `U` → Plain, `K` → Box au dernier style.
  - Police de test au jeu du PC → lignes Heavy et Rounded désactivées, info-bulle qui contient les caractères absents (`┏` pour Heavy).
  - Chaque ligne du menu peint le petit cadre avec la police du document (le test lit les glyphes peints ou, à défaut, les `GlyphId` demandés à la planche).
  - Groupe Brush : crayon → pointe ; Ligne → épaisseur (pas de liste de formes dans son menu) ; boîte → grisé et info-bulle de la spec ; `[` `]` et la molette changent l'épaisseur pour Line, Rect, Ellipse.
  - Info-bulle de Select inchangée ; celle de Rectangle nomme la boîte.
  - `steady.rs` : ouvrir le menu, passer Plain ↔ Box, crayon ↔ ligne ne bouge rien ; menu entier dans 880x560 (`layout.rs`).
  - Préférences : variante, style et épaisseur relus ; épaisseur 0 ou 99 ramenée ; style inconnu → Single.
- [ ] **Step 2: Échec**, **Step 3: Implémenter**, **Step 4: Verts** (`cargo test -p asciitect_app`, `tests/raw_text.rs`).
- [ ] **Step 5: Commit** `feat(r3c): box variant menu, thickness in the brush group`.

### Task 5: Banc Edge, journal, fin du lot

**Files:**
- Modify: `packaging/web-bench` (scénario boîte), `changelog.json` (entrée **0.1.8**, en tête), `Cargo.toml` (version 0.1.8), `CHANGELOG.md` (par `node scripts/changelog.mjs write`), ce plan (section État), la feuille de route (ligne datée)
- [ ] **Step 1:** Banc Edge : `K`, une boîte tirée, une deuxième qui croise la première ; lire les cases du dessin, attendre `┼` au croisement.
- [ ] **Step 2:** Journal 0.1.8, `en` et `fr`, une phrase par point, ton détendu, sans tiret long : la boîte qui raccorde ses traits toute seule, et l'épaisseur des lignes, rectangles et ellipses.
- [ ] **Step 3:** `verify.ps1` en arrière-plan ; attendre PASS ; noter tests, taille du wasm et marge sous 12 Mio dans l'État.
- [ ] **Step 4: Commit** `release: 0.1.8, box with junctions and shape thickness`.

## État

2026-10-30 : lot fait sur la branche `r3c-boite` (Tasks 1 à 5), relu par un relecteur indépendant
(branche entière, aucun défaut sûr), version 0.1.8.

- **Cœur** : `thick_rect_cells`, `thick_ellipse_cells` ; module `boxes` (`BoxStyle`, `RectShape`,
  `style_chars`, `missing_chars`, bras et raccords sur la table de `turn.rs`) ; dans `Session`,
  `thickness`, `shape_tool`, `rect_shape`, `box_style`, `box_offered`, `boxing`, `preview_cells`,
  `painted_preview_with`. 744 tests du cœur.
- **Interface** : menu des variantes généralisé (`Variant`), six lignes pour Rectangle, chaque
  style dessiné avec la police du document, grisé avec la liste des absents ; touche `K`
  (`Action::BoxTool`) ; le groupe Brush suit l'outil gauche puis le droit (pointe, épaisseur, grisé
  pour la boîte) ; aperçu de la boîte raccordé ; préférences `rect-shape`, `box-style`,
  `shape-thickness`.
- **Banc Edge** : scénario « a box drawn across another joins their lines into crosses » vert ;
  wasm 8 601 614 octets, marge 3 981 298 sous 12 Mio.
- **Écart à la spec** : changer la police du document ne fait jamais perdre de caractère
  (`adapted()` garde tous les glyphes de l'ancienne), donc le repli du style ne joue qu'au
  lancement, à un nouveau dessin, ou quand l'historique retire un glyphe (annuler un ajout). Le
  test `font_change_falls_back` couvre ce chemin.
- **Décisions des constructeurs** : variante et style lus à l'appui, épaisseur au relâchement ;
  en symétrie, une case reçoit l'union des bras de toutes les copies ; `│` existant croisé par un
  bord haut donne `┼` (son bras du haut est gardé) ; intérieur plein seulement dès 3×3 ; `[`, `]`
  et la molette ne font rien quand la boîte est le sujet du groupe ; les réglages passent à un
  nouveau dessin (`adopt_tool_settings`) ; le menu de Brush se ferme quand le groupe passe d'une
  pointe à une épaisseur.
- **Relecture** : signalé et corrigé, la réservation d'avance d'un trait épais (`widened`) ;
  laissé tel quel, une boîte simple posée sur un arc `╭` le remplace par `┌` (le style du nouveau
  trait l'emporte, conforme à la spec).
- `verify.ps1` PASS (2 835 tests, banc Edge compris) au second passage ; le premier a échoué sur trois scénarios web de la copie de secours (« WebGL isn't supported », machine chargée), verts relancés seuls.

### À regarder à l'œil

Le menu de Rectangle (six lignes, petits cadres dans la police du dessin) à 880x560 et en grand ;
un style grisé avec une police VGA et son info-bulle ; un tableau fait de boîtes qui se touchent ;
l'épaisseur 20 sur une longue ligne (fluidité) ; le groupe Brush qui passe de la pointe à
l'épaisseur sans que rien ne bouge.
