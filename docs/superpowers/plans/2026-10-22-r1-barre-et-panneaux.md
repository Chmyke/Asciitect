# R1 : barre et panneaux, plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Le pinceau se montre avec le vrai glyphe et deux carrés de couleur, une fenêtre range les glyphes par catégories, la taille du canevas se règle à + et −, un calque peut passer en solo, et F1 se filtre.

**Architecture:** Les règles vont dans `asciitect_core` (catégories des glyphes, glyphes récents, remise des couleurs, solo), testées sans interface ; `asciitect_app` les affiche. Le solo ne touche que l'affichage du canevas, jamais le rendu d'export. Tous les textes passent par `asciitect_text`.

**Tech Stack:** Rust 2024 (1.98), egui/eframe 0.36, egui_kittest, `verify.ps1`, banc Edge (`packaging/test-web.ps1`).

**Spec:** `docs/superpowers/specs/2026-10-22-r1-barre-et-panneaux-design.md` (maquette `docs/maquettes/r1/maquette-r1.png`).

## Global Constraints

- **Rien ne bouge** : aucun survol ni changement d'état (carré actif, solo, bouton grisé, onglet, fenêtre ouverte) ne déplace d'autres boutons ou le dessin. Tests dans `crates/asciitect_app/tests/ui/steady.rs` avec `styled_window`.
- **Textes** : tout texte visible passe par `asciitect_text` (clé + table `en`), anglais seul ; contrôle `tests/raw_text.rs` ; jamais de tiret long.
- Bureau et version web : clippy wasm propre, banc Edge vert.
- Pas de changement de format de fichier ; l'export (PNG, GIF, texte), son aperçu et l'enregistrement ignorent le solo.
- Code et commentaires en anglais, style des fichiers voisins, fins de ligne LF.
- Cargo : depuis l'outil PowerShell, `cmd /c "powershell -NoProfile -Command "". <worktree>\scripts\toolchain.ps1; Set-Location <worktree>; cargo …"" > %TEMP%\r1-out.txt 2>&1"` (l'outil Bash ne lie pas). `verify.ps1` : `cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File <worktree>\verify.ps1 > %TEMP%\asciitect-verify.txt 2>&1"`, ~6 min.

## Review Focus

1. **Police changée** pendant que la fenêtre des caractères est ouverte ou que des récents existent : pas de glyphe absent affiché, pas de panique, onglet de repli correct.
2. **Calques réordonnés, supprimés, annulés** avec un solo actif : le solo suit le bon calque ou disparaît, jamais un mauvais calque montré.
3. **Bornes du canevas** (1, `MAX_CANVAS`, limite web) avec + et − maintenus : pas de dépassement, bouton grisé, une étape d'annulation par appui.
4. **Pas carré** : la taille en pixels égale celle d'un vrai export PNG à l'échelle 1.
5. **Recherche F1** avec majuscules, `+`, espaces, ou aucun résultat : filtre correct, rien ne bouge.

---

### Task 1: Le cœur : catégories, récents, remise des couleurs

**Files:**
- Create: `crates/asciitect_core/src/glyph_category.rs` (+ `lib.rs`)
- Modify: `crates/asciitect_core/src/session/colors.rs`, `crates/asciitect_core/src/session.rs` (ou un nouveau `session/glyphs.rs`)
- Modify: les écritures directes `session.brush.glyph = …` de l'application (`glyphs.rs:385`, `glyph_editor.rs:211,251`, `fonts.rs:1882`, `canvas_overlay.rs:502`, `canvas_overlay/floating.rs:535`) passent par la nouvelle méthode quand c'est un choix de l'utilisateur.

**Interfaces:**
- Produces :
  - `pub enum GlyphCategory { Letters, Digits, Punctuation, Math, Arrows, Lines, Blocks, Geometric, Braille, Other, Mine }` et `pub fn category(ch: Option<char>) -> GlyphCategory`, ordre et plages exacts de la spec (partie 2).
  - `pub fn categories(font: &Font) -> Vec<(GlyphCategory, Vec<GlyphId>)>` : catégories non vides, dans l'ordre de l'enum, glyphes dans l'ordre de la police.
  - `Session::use_glyph(&mut self, glyph: Option<GlyphId>)` : met au pinceau et, si `Some`, place le glyphe en tête des récents (sans doublon, 24 au plus).
  - `Session::recent_glyphs(&self) -> Vec<GlyphId>` : les récents encore présents dans la police courante, du plus récent au plus ancien.
  - `Session::reset_brush_colors(&mut self)` : glyphe = premier blanc de la palette, sinon blanc libre (sans l'ajouter à la palette) ; fond = transparent. Même statut d'annulation que `swap_brush_colors`.

- [ ] **Step 1: Tests** (`glyph_category.rs`) : un cas par catégorie et par borne de plage (`'\u{2500}'` → Lines, `'\u{257F}'` → Lines, `'\u{2580}'` → Blocks, `'+'` → Math, `'×'` → Math, `'7'` → Digits, `'é'` → Letters, `'!'` → Punctuation, `'\u{2014}'` → Punctuation, `'\u{2603}'` → Other, `None` → Mine) ; `categories` sur une petite police : pas de catégorie vide, chaque glyphe une fois.
- [ ] **Step 2: Tests** (session) : `use_glyph` pousse en tête, sans doublon, plafonne à 24 ; `use_glyph(None)` ne touche pas aux récents ; `recent_glyphs` oublie un glyphe absent de la police après `use_font` ; `reset_brush_colors` avec et sans blanc dans la palette (la palette ne grandit pas) ; fond transparent.
- [ ] **Step 3:** Les lancer : FAIL. Écrire le code. PASS.
- [ ] **Step 4:** Remplacer les écritures directes du glyphe du pinceau par `use_glyph` là où l'utilisateur choisit un glyphe ; laisser les écritures internes (outils, sélection) si elles ne sont pas un choix. `cargo test --workspace`, clippy, clippy wasm : PASS.
- [ ] **Step 5:** Commit `feat(core): glyph categories, recent glyphs and a brush colour reset`.

### Task 2: Le solo de calque

**Files:**
- Modify: `crates/asciitect_core/src/session.rs` (ou `session/solo.rs`), l'affichage du canevas (`crates/asciitect_app/src/canvas.rs:~254`, là où le dessin est aplati pour l'écran), `crates/asciitect_app/src/animation/grid.rs` (`names`, `layer_toggle`), `asciitect_text` (clés), tests UI.

**Interfaces:**
- Produces : `Session::solo(&self) -> Option<usize>` ; `Session::toggle_solo(&mut self, layer: usize)` (S sur un autre calque déplace, sur le même enlève ; rend le calque actif) ; un aplatissement pour l'écran qui ne garde que le calque en solo (montré même si son œil est fermé). Le solo n'est pas une `Op` et n'entre pas dans l'historique.

- [ ] **Step 1: Tests** (session) : toggle sur, déplace, enlève ; le calque solo devient actif ; insertion d'un calque avant lui, déplacement (`MoveLayer`), suppression du calque solo (le solo part), annulation et rétablissement de ces éditions : le solo suit toujours le même calque ; l'aplatissement d'export (`Document::flatten`) est inchangé avec un solo actif.
- [ ] **Step 2: Tests UI** : le bouton S existe pour chaque calque, porte un nom accessible (« Layer {n} solo »), estompe les autres lignes ; le canevas ne montre que le calque solo (lecture d'un pixel) ; un export PNG ou GIF avec solo actif contient tous les calques visibles ; `steady.rs` : basculer le solo ne bouge rien.
- [ ] **Step 3:** FAIL, code, PASS ; clippy, clippy wasm.
- [ ] **Step 4:** Commit `feat(timeline): solo a layer on screen only`.

### Task 3: Le bloc du pinceau

**Files:**
- Modify: `crates/asciitect_app/src/colors.rs` (`brush_preview`, `well_row`, `show`), `asciitect_text` (clés), tests UI (`colors.rs`, `steady.rs` et ceux qui cherchent « Glyph » / « Background »).

**Interfaces:**
- Consumes : `Session::reset_brush_colors`, `swap_brush_colors`, `Well`.
- Produces : un bouton du caractère (nom accessible « Brush glyph ») qui expose un signal « ouvrir la fenêtre des caractères » utilisé par la Task 4 ; deux carrés (« Glyph color », « Background color »), boutons « Swap colors » et « Reset colors », ligne de lecture « Glyph #RRGGBB · Background #RRGGBB » (ou « transparent »).

- [ ] **Step 1: Tests UI** : cliquer le carré arrière rend le fond actif (la palette règle alors le fond) ; cliquer le carré avant rend le glyphe actif ; Swap et la touche X échangent ; Reset donne blanc sur transparent sans toucher au glyphe ; le bouton du caractère est dessiné avec la couleur du glyphe sur celle du fond (lecture de pixels) ; damier quand le fond est transparent ; « No background » et « Edit shared swatch » marchent comme avant ; `steady.rs` : changer de carré actif, survoler, échanger ne bougent rien.
- [ ] **Step 2:** FAIL, code selon la maquette (partie 1), PASS ; clippy, clippy wasm.
- [ ] **Step 3:** Commit `feat(ui): the brush shows its glyph, its colours as two squares`.

### Task 4: La fenêtre des caractères et les onglets du Typographer

**Files:**
- Modify: `crates/asciitect_app/src/glyphs.rs` (grille et `GlyphSheet`), le bloc du pinceau (ouverture), `asciitect_text`, tests UI (`glyphs`, `steady.rs`).

**Interfaces:**
- Consumes : `categories`, `GlyphCategory`, `Session::use_glyph`, `Session::recent_glyphs`, le signal d'ouverture de la Task 3.
- Produces : un composant de grille à onglets partagé par la fenêtre flottante et le panneau Typographer ; chacun garde son onglet.

- [ ] **Step 1: Tests UI** : la fenêtre s'ouvre au clic du bouton du caractère, près de lui ; onglets = catégories non vides + Recent (si non vide) + All ; un clic met au pinceau et laisse la fenêtre ouverte ; un double-clic ouvre le glyphe dans l'éditeur (onglet Typographer) et ferme la fenêtre ; Échap, clic dehors et × ferment ; réouverture sur le dernier onglet ; police changée : repli sur l'onglet du glyphe du pinceau, aucun glyphe absent ; le panneau Typographer a les mêmes onglets ; `steady.rs` : ouvrir, changer d'onglet, survoler ne bougent rien hors de la fenêtre.
- [ ] **Step 2:** FAIL, code, PASS ; clippy, clippy wasm.
- [ ] **Step 3:** Commit `feat(ui): glyphs sorted by category, in a window by the brush and in the Typographer`.

### Task 5: La barre de taille du canevas

**Files:**
- Modify: `crates/asciitect_app/src/resize.rs` (`size_button`, `size_label`, `ResizePanel`), `asciitect_text`, tests UI (`resize`, `steady.rs`), banc Edge (`packaging/web-bench/*.mjs`) si un repère d'écran change.

**Interfaces:**
- Consumes : `Session::resize_canvas` (existant), la taille du pas (natif ou carré) existante.
- Produces : barre `[+/−] cols × rows [+/−] cells · W × H px` ; accès à « Square cells » depuis la barre.

- [ ] **Step 1: Tests** : + ajoute une colonne à droite, − en retire une (le contenu ne bouge pas) ; idem lignes en bas ; à 1 et à `MAX_CANVAS` (et à la limite web dans la version web) le bouton est grisé avec son info-bulle ; un appui maintenu répète après 400 ms à 10 par seconde et ne fait qu'une étape d'annulation ; un nombre tapé puis Entrée redimensionne, Échap rend l'ancienne valeur ; la taille en pixels égale celle de `export_png` à l'échelle 1, en natif et en carré ; « Square cells » reste joignable ; `steady.rs` : taper, survoler, griser ne bougent rien.
- [ ] **Step 2:** FAIL, code, PASS ; clippy, clippy wasm ; banc Edge si touché.
- [ ] **Step 3:** Commit `feat(ui): the canvas size grows and shrinks by one, and reads in pixels`.

### Task 6: La recherche dans F1

**Files:**
- Modify: `crates/asciitect_app/src/dialogs.rs` (`help`, état de `Dialog::Help`), `crates/asciitect_app/src/shortcuts.rs` si besoin, `asciitect_text`, tests UI.

**Interfaces:**
- Produces : `fn shortcut_matches(query: &str, name: &str, keys: &str) -> bool` (pure, testée) : sans majuscules, espaces ignorés, sous-chaîne du nom ou des touches.

- [ ] **Step 1: Tests** : `shortcut_matches` (« sel » trouve « Flip selection » ; « ctrl+z » trouve « Ctrl+Z » ; « CTRL + Z » aussi ; vide trouve tout) ; UI : le champ a le focus à l'ouverture, filtre la liste, « No shortcut matches » sans résultat ; le changement de raccourci, s'il est dans cette fenêtre, suit le filtre ; `steady.rs`.
- [ ] **Step 2:** FAIL, code, PASS ; clippy, clippy wasm.
- [ ] **Step 3:** Commit `feat(ui): search the shortcuts`.

### Task 7: Fin du lot

- [ ] **Step 1:** `verify.ps1` : PASS (nombre de tests noté).
- [ ] **Step 2:** Section État de ce plan (décisions prises en route, reports, liste « à regarder à l'œil » sur le PC) et une ligne dans l'État de la feuille de route. Documentation en français, sans tiret long.
- [ ] **Step 3:** Commit `docs: R1 done`.

## État

- 2026-10-22 : plan écrit.
- 2026-10-22 : lot R1 fait sur la branche `reprises-ascii-motion` (commits `785b158` à `8d57cc6`, depuis `731cc28`), pas encore fusionné. `verify.ps1` : ALL CHECKS PASSED, 2 360 tests, banc Edge compris. Le banc a demandé un réglage : le glyphe « / » du panneau n'est plus au même endroit depuis le tri par catégorie, donc le clic du scénario du miroir (`CLICKS` dans `packaging/web-bench/files.mjs`) est passé de (1022, 259) à (1215, 273). Une exécution a vu échouer une fois « Escape closes it » (scénario des raccourcis, F1) puis passer trois fois seul et à la reprise complète : sans doute un aléa de timing, à surveiller.
- 2026-10-23 : correctifs de la revue finale de R1 (tests : 2 363 attendus, vus par `verify.ps1`) :
  - Banc Edge, « Escape closes it » : le scénario attend maintenant que le focus passe au champ caché d'eframe après F1 et revienne au canvas après Échap, puis compare l'image avec `still()` (600 ms de calme) ; il est déplacé après `fileScenarios` pour l'utiliser. En cas d'échec il note le focus, l'état de la page et le nombre d'images.
  - La fenêtre des glyphes se ferme quand un dialogue ou une autre fenêtre s'ouvre (`modal_open()`) : test `a_dialog_takes_the_window_s_place_and_the_escape_key` (F1 puis Échap ferme l'aide).
  - Le « × » de fermeture vient de la table de textes (`CommonText::CloseMark`).
  - Le bouton « Brush glyph » referme la fenêtre ouverte ; test `a_click_inside_keeps_the_window_open_and_a_click_on_the_button_closes_it`.
  - Test `the_help_closes_inside_the_smallest_window` : « Close » reste dans la fenêtre à 880x560.
  - Commentaires de `bars.rs` et `colors.rs` recoupés et rendus exacts.
  - Les catégories du Typographe ne sont plus recalculées à chaque trait de l'éditeur de glyphes : le cache est indexé sur la liste (identifiant, caractère) ; test `the_categories_are_kept_for_the_same_glyphs_and_redone_for_other_ones`.
- Décisions prises en route (choix · raison · comment annuler) :
  - Les glyphes récents ne sont pas oubliés par `use_font` (les identifiants sont gardés) : le cas du plan est remplacé par des tests d'annulation et de rétablissement. Rien à annuler.
  - Le suivi du solo reste dans l'historique, seul point de passage des modifications de calques ; à déplacer dans la session si besoin.
  - `toggle_solo` garde `Dirty::All` (une fois par clic, la prévisualisation du collage flottant en a besoin) : coût d'un rendu en plus par clic.
  - L'onglet « Récents » est toujours là, grisé tant qu'aucun glyphe n'a servi : la règle « rien ne bouge » l'emporte sur « Récents si non vide » de la spec. Un onglet grisé de plus au départ.
  - Le nom du document reste visible à 880 pt, coupé par une pointe de suspension (environ 70 pt au minimum), et sa largeur est prise sur la barre (la forme de case devient un bouton d'icône) : un « * » seul ne dit pas quel fichier est ouvert. Nom un peu plus étroit si on revient en arrière.
  - `glyph_category.rs:117` porte `// dash-ok` : c'est une donnée de test (U+2014), le contrôle des tirets l'aurait rejetée.
- Reports (mineurs, non traités) :
  - Un identifiant de glyphe réutilisé après une annulation peut apparaître dans « Récents » ; les symboles de maths `< = > ^ | ~ ±` ne sont pas testés un à un ; U+00A1 à U+00BF vont en « Ponctuation » (lecture de la spec).
  - Pas de test de pixels de la ligne de calque atténuée ; le banc Edge a décalé la position de la timeline (+26), vérifié par `verify.ps1`.
  - Ligne de doc longue dans `colors.rs` (`show()`) ; la boîte de lecture pourrait déborder à 3 lignes dans une autre langue ; le test de teinte du glyphe est lâche.
  - La grille du Typographe fait environ 64 pt à la fenêtre minimale 880x560 (piste : un menu d'onglets sur une ligne sous une hauteur seuil, avec un test plancher dans `steady.rs`) ; « × » écrit en dur pour fermer ; le bouton glyphe ne referme pas la fenêtre ; `layout.rs:36` dépend du libellé « Glyph # » ; `Listing::len` compte les identifiants sautés.
  - Boutons +/- de 18x13 pt (petites cibles) ; la taille du canevas est affichée dans la barre du haut et la barre d'état.
  - Le test de budget `steady` ne passe pas par la transition vers le grisé ; le test de saisie `steady` ne vérifie pas les chiffres tapés ; le commentaire de `bars.rs` sur les 70 pt est devenu approximatif ; la marque pourrait déborder si la place est inférieure à sa largeur (inatteignable).
  - Pas de test kittest que « Close » reste visible à 880x560 (estimé vers 500/560 pt) ; `HELP_WIDTH` 560 réglée sur l'anglais ; double `.response` ; rien ne vérifie que des lettres tapées ne changent pas d'outil.
- À regarder à l'œil sur le PC (fenêtre 880x560, puis plus grande) :
  - La barre du haut : la barre de taille (+ et - , nombres, lecture en pixels) et le nom du document coupé par une pointe de suspension, sans que rien ne bouge au survol.
  - La fenêtre des glyphes (bouton à côté du pinceau) et ses onglets, dont « Récents » grisé au départ.
  - La hauteur de la grille du Typographe à la fenêtre minimale (environ 64 pt : assez ?).
  - Le bloc du pinceau : le glyphe, les deux carrés de couleur, la remise à zéro.
  - Le solo d'un calque : l'atténuation des autres, et que l'export reste complet.
  - La même chose dans Edge (version web).
