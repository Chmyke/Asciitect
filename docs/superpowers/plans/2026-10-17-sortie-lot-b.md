# Lot B de la sortie propre — plan d'exécution

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal :** corriger tout ce que l'audit de pré-sortie confie à l'application de bureau (interface,
plate-forme, code Linux) et à `crates/asciitect_io/src/save.rs`, chaque correction prouvée par un
test qui échouait avant elle.

**Architecture :** dix tâches indépendantes par leur test, enchaînées dans l'ordre (plusieurs
touchent `app.rs`, `app/desktop.rs`, `files.rs`). Les nouveaux dialogues vont dans de nouveaux
fichiers (`dialogs/confirm.rs`, `dialogs/choosing.rs`), les options des outils dans
`tool_options.rs` (déjà posé à l'étape 0).

**Tech Stack :** Rust 2024, eframe/egui 0.36 (glow), egui_kittest pour les tests de fenêtre,
rfd 0.17 pour les dialogues de fichiers.

**Spec :** `docs/superpowers/plans/2026-10-17-sortie-propre.md` (« Règles communes », « Lot B ») et
`docs/sante/2026-10-17-audit-sortie.md` (constats I3, I4, I5, I7, I8, I9, M1, M3, M5, M6, M8, M9,
M10, M14). Mémoire « rien ne bouge » : aucun survol ni changement d'état ne déplace d'autres
boutons ni le dessin ; `crates/asciitect_app/tests/ui/steady.rs` garde cette règle.

## Global Constraints

- Fichiers du lot : tout `crates/asciitect_app` **sauf** `web_browser.rs`, `web_keys.rs`, le code
  `wasm32` d'`app.rs` (lot C) et les appels qui affichent les refus du lot A ; plus
  `crates/asciitect_io/src/save.rs`. `Cargo.lock` change seulement par les dépendances de la
  tâche 9 et de la tâche 7 (raw-window-handle en dev). Tout autre besoin : le noter dans la
  section « État », sans toucher au fichier.
- Test d'abord : chaque correction a un test qui échoue avant elle (le lancer, voir l'échec).
- **Jamais cargo depuis Git Bash.** Toujours par l'outil PowerShell, avec l'aide
  `scratchpad\cargo.ps1` (même chaîne que `verify.ps1`, même cache) :
  `cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File <scratchpad>\cargo.ps1 test -p asciitect_app --test ui -- <filtre> > %TEMP%\lotb-<nom>.txt 2>&1"`, puis lire le fichier.
- **Aucun test ne doit ouvrir un vrai dialogue de Windows** : `App::new()` porte le
  `NativePicker` ; tout test qui atteint un choix de fichier pose d'abord un `Picker` de test.
- Le banc Edge ne doit jamais envoyer Ctrl+C/V. Aucun `rm` hors de ses propres dossiers.
- Textes de l'interface en anglais, doc en français, code et commentaires en anglais ; les
  commentaires suivent le style du fichier (phrases complètes, le pourquoi).
- Ne rien fusionner dans `main`, ne rien pousser.
- `cargo fmt --all` avant chaque commit ; `cargo clippy --workspace --all-targets -- -D warnings`
  doit rester propre ; pour du code propre à Linux, aussi
  `cargo clippy -p asciitect_app --all-targets --target x86_64-unknown-linux-gnu -- -D warnings`.
- Tests propres à Linux : `#[cfg(target_os = "linux")]`. Ils ne tournent pas ici ; le lot C les
  lance sur le Raspberry. Ils doivent au moins compiler (clippy Linux ci-dessus).
- Fin de lot : `verify.ps1` complet PASS
  (`cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File <copie>\verify.ps1 > %TEMP%\verify-lot-b.txt 2>&1"`, ~8 min).

## Décisions de Mickaël appliquées

- **Ctrl+S sur un fichier changé sur le disque** depuis le dernier enregistrement ou ouverture :
  dialogue « The file changed on disk », boutons **Replace / Save as… / Cancel**.
- **Writes et Fill sur une ligne au-dessus du dessin** (A1, 2026-10-17, avec image) : la colonne
  ne garde que les couleurs ; Fill toujours là, grisé hors remplissage. Fait à l'étape 0.
- **Barre GNOME avec titre** sous Linux (A1, 2026-10-17) : feature `wayland-csd-adwaita` de winit
  (7 crates, police Cantarell sous licence OFL à créditer — crédits = lot C).
- La virtualisation de la timeline n'est pas dans ce lot (lot 9 b).

## Review Focus

1. Un dialogue de fichier Linux resté ouvert pendant que la personne veut fermer la fenêtre ou
   continuer à dessiner : la fenêtre doit attendre (« Waiting for the file dialog… »), rien ne
   s'écrit, et la réponse tardive va au bon usage (tâche 7, test « the drawing waits for the file
   dialog »).
2. Un enregistrement en place dont le fichier a disparu du disque : pas de dialogue, le fichier
   est recréé (tâche 8, test `a_file_removed_from_the_disk_is_saved_again_without_asking`).
3. Un fichier seulement « touché » (date changée, même contenu, par OneDrive) : pas de dialogue
   (tâche 8, `a_touched_file_with_the_same_bytes_has_not_changed`).
4. Un clic droit réglé sur Fill pendant qu'une couleur partagée est éditée, puis Échap : rien ne
   bouge et l'édition s'annule seule (tâche 1, test steady).
5. Un nom de police ou de dessin « con », « Nul.txt », « COM¹ » sous Windows : refusé avec une
   phrase claire, rien d'écrit (tâche 3).

---

## Étape 0 — Fusion de `lot5-sites` (faite par le contrôleur)

- [x] Fusion des commits de `lot5-sites` (« rien ne bouge », aide des gestes, colonne des couleurs
  immobile, timeline à colonnes fixes, dialogues de taille fixe).
- [x] Conflit `colors.rs` : colonne stable de `lot5-sites` (`theme::scroll_in_lane`, `edit_row`),
  défilement vers la zone d'édition d'une couleur venu de `main` gardé.
- [x] Conflit `dialogs.rs` : une seule section « Mouse and canvas » (`MOUSE_HELP` puis
  `canvas::GESTURES`), test `the_mouse_and_the_gestures_share_one_section_of_the_help`.
- [x] Writes et Fill déplacés dans `tool_options.rs`, sur une ligne sous Grid / Transparency
  (décision A1) ; Fill toujours là, grisé hors remplissage ; colonne resserrée (écart 8 pt) pour
  tenir entière dans la fenêtre par défaut. Tests : `writes_and_fill_sit_above_the_canvas_in_every_window`,
  `the_fill_choices_stay_and_are_greyed_until_fill_is_on_a_button`,
  `making_fill_the_right_click_tool_moves_nothing`,
  `the_color_column_has_nothing_to_scroll_in_the_usual_window`.
- [x] La fenêtre Recover gardait deux largeurs (phrase longue) : largeur fixe ; test étendu
  `a_dialog_holds_still_from_the_first_frame_it_shows` (Recover, Error, Unsaved).
- [x] Aide aux tests : `window_sized` oublie les tailles de fenêtres calculées sous le thème
  d'egui avant le thème du programme (`reset_areas`).
- [x] Timelapse filmé en 1280 × 834 (la ligne d'options prend 34 points ; l'étang garde son ×2).
- [x] `verify.ps1` PASS (1009 tests), commit de fusion `3ab9c28`.
- [x] Remise à jour sur `main` (`c45fdc6`, cases carrées) : un conflit d'imports dans
  `tests/ui/common/mod.rs`.

---

### Task 1 : barre d'état et nom du document immobiles (I3, M10)

**Files:**
- Modify: `crates/asciitect_app/src/bars.rs` (`status`, la ligne du nom dans la barre du haut)
- Test: `crates/asciitect_app/tests/ui/steady.rs`, `crates/asciitect_app/tests/ui/layout.rs`

**Interfaces:**
- Produces: `pub const NAME_WIDTH: f32` dans `bars.rs` (largeur réservée au nom du document).

Ordre voulu de la barre d'état : le nombre de cases, **puis les coordonnées**, puis les rappels
(`reminders`), « Cropped », l'édition d'une couleur (ambre), `ERASES_NOTHING`, l'avis rouge. Le
nombre de cases et les coordonnées ont chacun une place fixe (`widgets::steady_label`) : le
nombre aussi large que `"{MAX_CANVAS} × {MAX_CANVAS} cells"`, les coordonnées aussi larges que
`"-{MAX_CANVAS}, -{MAX_CANVAS}"`, texte vide quand le pointeur n'est pas sur le canevas. Le nom du
document tient dans `NAME_WIDTH` (220 pt) : coupé avec « … », le nom entier au survol, le `*`
toujours juste après la place réservée.

- [ ] **Step 1 : tests qui échouent** (dans `steady.rs`)
  - `the_coordinates_hold_still_while_reminders_come_and_go` : pointeur posé sur la case (5, 5)
    (`Event::PointerMoved` au centre de la case, voir `cell_center` de `common`) ; relever
    `places` ; couper Writes glyph (`session.toggle_channel(Channel::Glyph)`), passer à Fill
    (`perform(Action::Fill)`), régler Everywhere ; à chaque fois `assert_still` sur ce qui a
    bougé (le libellé des coordonnées garde le même texte, donc il est suivi).
  - `moving_the_pointer_from_cell_to_cell_moves_nothing_in_the_status_bar` : rappels présents
    (Writes glyph coupé), pointeur de (5, 5) à (12, 5) puis hors du canevas ; rien ne bouge
    (exclure le libellé des coordonnées lui-même, dont le texte change).
  - `editing_a_swatch_by_double_click_and_picker_moves_nothing` : double-clic sur une pastille,
    glisser dans le carré « Saturation and value », taper un hex, puis Done : `assert_still` à
    chaque étape (exclure les nœuds du sélecteur dont seul le marqueur bouge s'il y en a ; aucun
    autre widget ne doit bouger).
  - Dans `layout.rs`, `a_long_document_name_is_cut_and_moves_nothing` : `mark_saved` sur un nom
    de 200 caractères ; le libellé du nom fait au plus `NAME_WIDTH` de large, le bouton de taille
    (`resize::size_button`) est au même endroit qu'avec le nom « castle » ; l'infobulle montre
    le nom entier.
- [ ] **Step 2 :** lancer `steady:: layout::` et voir les nouveaux tests échouer.
- [ ] **Step 3 :** réordonner `status` et poser les places fixes ; nom coupé dans `NAME_WIDTH`
  (`widgets::fixed_selectable` n'est pas un bouton : utiliser `ui.add_sized` d'un
  `egui::Label::new(..).truncate()` ou un équivalent qui coupe avec « … »).
- [ ] **Step 4 :** relancer `steady:: layout:: masks::` : tout passe.
- [ ] **Step 5 : commit** `fix(app): the status bar and the document name keep their places`

### Task 2 : raccourcis après Tab, Retour arrière efface (I4, M10)

**Files:**
- Modify: `crates/asciitect_app/src/app/keyboard.rs:29`, `crates/asciitect_app/src/shortcuts.rs` (`Keyboard::resolve`)
- Test: `crates/asciitect_app/tests/ui/commands.rs` (ou le fichier des raccourcis existant), `shortcuts.rs` (tests unitaires)

`egui_wants_keyboard_input()` est vrai dès qu'**un bouton** a le focus (egui 0.36.2,
`context.rs:2986`). Remplacer par `ctx.text_edit_focused()`. Quand un widget qui n'est pas un champ
texte a le focus (`ctx.memory(|m| m.focused()).is_some()`), Entrée et Espace restent à ce widget :
la fenêtre ne les traite pas (ni validation de la sélection flottante, ni déplacement de la vue).
Retour arrière sans modificateur, hors frappe de texte, fait ce que fait Suppr (la touche
« delete » d'un Mac est un Retour arrière) : `resolve` réessaie `Key::Delete` quand rien ne
correspond à `Key::Backspace` sans Ctrl/Cmd ni Maj.

- [ ] **Step 1 : tests qui échouent**
  - `after_tab_gives_a_button_the_focus_the_shortcuts_still_work` : Tab jusqu'à ce que
    `memory.focused()` soit `Some` (au plus 5 Tab), puis `G` → l'outil est Fill ; `P` → Pencil.
  - `enter_on_a_focused_button_does_not_apply_a_floating_selection` : une sélection flottante
    (`float_a_paste` de `steady.rs` ou équivalent), un bouton focalisé par Tab, Entrée → la
    sélection flotte encore.
  - `typing_in_a_layer_name_fires_no_shortcut` (s'il n'existe pas déjà) : focus dans le champ de
    renommage, taper `g` → l'outil n'a pas changé.
  - Unitaire dans `shortcuts.rs` : `backspace_resolves_to_delete_when_nothing_else_uses_it` pour
    les quatre `Keyboard { browser, mac }` ; `Ctrl+Backspace` ne devient pas Delete.
  - Fenêtre : `backspace_erases_the_selection` (une case peinte, sélectionnée, Retour arrière →
    vide) ; et la frappe de texte garde son Retour arrière (`tests/ui/text.rs` existant passe).
- [ ] **Step 2 :** les lancer, voir l'échec.
- [ ] **Step 3 :** implémenter.
- [ ] **Step 4 :** `commands:: text:: web_shortcuts:: keyboard` + tests unitaires de `shortcuts` : tout passe.
- [ ] **Step 5 : commit** `fix(app): shortcuts work after Tab, and Backspace erases like Delete`

### Task 3 : collage dans la marge, Lecture sur une image, noms réservés, version (M5, M6, M3, I8)

**Files:**
- Modify: `crates/asciitect_app/src/app.rs` (`Action::Paste`, ~l. 305), `crates/asciitect_app/src/animation.rs` (bouton Play), `crates/asciitect_app/src/animation/playback.rs`, `crates/asciitect_app/src/exchange.rs` (`file_name_problem`, `FILE_NAME_PROBLEMS`), `crates/asciitect_app/src/fonts.rs` (`save_library_font`), `crates/asciitect_app/src/dialogs.rs` (`help`, section Credits)
- Test: `tests/ui/selection.rs`, `tests/ui/playback.rs`, `exchange.rs` et `fonts.rs` (unitaires), `dialogs.rs` (unitaire)

**Interfaces:**
- Produces: `pub fn reserved_on_windows(stem: &str) -> bool` dans `exchange.rs`.

Décisions :
- **M5** : la position de collage est la case survolée **ramenée dans l'image**
  (`x.clamp(0, cols - 1)`, `y.clamp(0, rows - 1)`) ; sans case survolée, l'ancienne règle
  (sélection, puis 0, 0). Ne pas toucher d'éventuel message de refus du lot A sur ce chemin.
- **M6** : avec une seule image, Play est grisé (même taille : `add_enabled_ui` autour du
  `steady_button`) et `Playback::start` sur moins de deux images ne lance rien.
- **M3** : `reserved_on_windows` prend la partie avant le premier `.`, retire espaces et points
  de fin, compare sans casse à CON, PRN, AUX, NUL, COM0–COM9, LPT0–LPT9 et aux variantes ¹ ² ³.
  `file_name_problem` renvoie une troisième raison, ajoutée à `FILE_NAME_PROBLEMS` :
  `"This name is reserved by Windows: choose another."` ; `save_library_font` la refuse avec le
  même texte. Vaut pour toutes les plates-formes (un fichier peut voyager).
- **I8** : la section Credits commence par `concat!("Asciitect ", env!("CARGO_PKG_VERSION"))`.

- [ ] **Step 1 : tests qui échouent**
  - `pasting_with_the_pointer_in_the_margin_pastes_inside_the_image` : zoom arrière pour avoir
    une marge, pointeur à gauche et au-dessus de l'image (`PointerMoved`), Ctrl+V après une copie
    → l'origine de la sélection flottante (`selection_outline`) est dans l'image.
  - `play_is_greyed_with_one_frame_and_the_canvas_stays_editable` : document d'une image ; le
    nœud Play est désactivé ; `Playback::start` (unitaire, `playback.rs`) sur une image laisse
    `!is_playing()` ; un clic sur le canevas peint (`painted == 1`).
  - `steady.rs` : `adding_a_second_frame_moves_nothing` (Play passe de grisé à actif sans bouger).
  - `exchange.rs` : `reserved_windows_names_are_refused` pour `["CON","con","Nul","COM1","lpt9","COM¹","aux.v2","nul "]` ;
    acceptés : `["CONSOLE","com10","NULL","Common","console.txt"]`.
  - `fonts.rs` : `a_reserved_font_name_is_refused_and_nothing_is_written` (dossier temporaire vide après).
  - `dialogs.rs` : `the_credits_tell_the_version` (`Harness` sur `Dialog::Help`,
    `get_by_label(concat!("Asciitect ", env!("CARGO_PKG_VERSION")))`).
- [ ] **Step 2 :** les lancer, voir l'échec.
- [ ] **Step 3 :** implémenter.
- [ ] **Step 4 :** relancer ces tests et `steady::` : tout passe.
- [ ] **Step 5 : commit** `fix(app): paste lands in the image, Play waits for two frames, Windows names are refused, the credits tell the version`

### Task 4 : retouche d'un glyphe et texture du canevas (I5)

**Files:**
- Modify: `crates/asciitect_app/src/glyph_editor.rs` (cache d'usage, ~l. 19 et 43), `crates/asciitect_app/src/canvas.rs` (`CANVAS_TEXTURE`, `Surface::sync`)
- Test: tests unitaires de `glyph_editor.rs` et `canvas.rs` (aides `deltas`/`uploads` existantes)

**Interfaces:**
- Produces: `fn canvas_texture(zoom: f32, step: u32) -> TextureOptions` dans `canvas.rs`.

Décisions :
- **Compteur d'usage du glyphe** : il se recalcule seulement quand les **cases** ont changé, pas
  à chaque pixel de glyphe. Clé du cache : l'identifiant du glyphe et un instantané
  `Vec<Grid>` de `doc.cels()` (copie qui ne fait que compter des références) ; la valeur reste
  valable tant que chaque grille `shares_cells_with` la sienne. Pour ne pas forcer une copie des
  cases au prochain coup de crayon, l'instantané n'est gardé que pendant un trait de glyphe
  (`self.stroke.is_some()`) ; hors trait, la clé reste la révision comme aujourd'hui.
  `glyph_dirty` du cœur (`op.rs:260`) reste au lot A : le noter.
- **Mipmaps** : seulement quand l'image est réduite (`zoom * step < 1`) ; sinon
  `mipmap_mode: None`. Changer d'options force un envoi entier de la texture (une fois, au
  passage de ×1). `sync` lit le zoom de l'image précédente : demander un repaint si les options
  changent.

- [ ] **Step 1 : tests qui échouent**
  - `glyph_editor.rs` : `a_glyph_stroke_counts_the_usage_once` — un compteur de recomptes
    (`#[cfg(test)]` dans le cache, ou une fonction pure qui dit « recompté ou pas ») : début de
    trait, 20 pas, un seul comptage ; puis une case peinte → recompté, nouvelle valeur juste.
  - `canvas.rs` : `at_one_to_one_a_painted_cell_uploads_without_mipmaps` (patch avec
    `mipmap_mode == None`) ; `below_one_to_one_the_texture_has_mipmaps_after_one_full_upload`
    (zoom 0.5, aucun trait : exactement un envoi entier avec `Some(Linear)`) ; mettre à jour les
    assertions existantes qui attendaient `Some(Linear)` partout.
- [ ] **Step 2 :** voir l'échec.
- [ ] **Step 3 :** implémenter.
- [ ] **Step 4 :** tests unitaires d'`asciitect_app` + `tests/ui` `canvas:: glyphs:: typographer::` : tout passe.
- [ ] **Step 5 : commit** `perf(app): a glyph stroke counts the glyph's usage once, and mipmaps only below 1:1`

### Task 5 : damier en une forme, sélection flottante rendue une fois (I5)

**Files:**
- Modify: `crates/asciitect_app/src/canvas_overlay.rs` (`checkerboard`, rendu de la sélection flottante)
- Test: unitaires dans `canvas_overlay.rs`, `tests/ui/selection.rs`

**Interfaces:**
- Produces: `fn checker_uv(rect: Rect) -> Rect` (pure) ; un cache de texture de la sélection flottante, clé `FloatingKey` (dérive `PartialEq`).

Décisions :
- **Damier** : une texture 2 × 2 (`CARD`, `CARD2`) en `TextureOptions::NEAREST_REPEAT`, chargée une
  fois (mémoire temporaire du contexte), dessinée en **une** image par rectangle avec des UV qui
  gardent la grille de 8 points alignée sur l'écran comme aujourd'hui (même parité de case,
  coordonnées négatives comprises).
- **Sélection flottante** : rendue dans une texture par le moteur de rendu (même géométrie de case
  que le canevas, cases carrées comprises : `CellGeometry::of(&doc.font, editor.shown_shape())`,
  et la réduction `frame::display(.., step)` du canevas), puis une seule image ; on ne la refait que si la clé
  change : contour de la sélection, contour de la source, plage visible, calque, image, fond
  transparent, police de la sélection (`Font::same_data`) et changements signalés par la session
  pour cette vue (`take_changes` avec un `ViewId` neuf). Le damier sous ses cases transparentes
  passe par la même texture de damier.

- [ ] **Step 1 : tests qui échouent**
  - `the_checkerboard_is_one_shape` : `checkerboard` sur 1200 × 1200 → `output.shapes.len() == 1`
    (aujourd'hui ~22 500), sur le modèle de `icons.rs:280-296`.
  - `checker_uv_keeps_the_parity_of_the_old_tiles` : points d'échantillon (négatifs compris),
    la couleur lue par les UV égale l'ancienne règle `(x + y) % 2`.
  - `a_floating_selection_is_rendered_once_until_it_changes` : coller, 5 images → 1 rendu ;
    déplacer d'une case → 2 ; le nombre de formes dans le rectangle de la sélection ne dépend
    pas de sa taille (2 cases ou 200 : même nombre).
  - Les tests existants (`a_floating_selection_puts_its_glyphs_where_the_render_does`,
    `square_cells.rs`) et ceux de la sélection flottante, de l'aperçu et du rendu à l'écran passent
    (même aspect : comparer les pixels d'un rendu `render_grid` de référence si un test le fait
    déjà ; sinon un test qui compare les couleurs de la texture aux cases).
- [ ] **Step 2 :** voir l'échec.
- [ ] **Step 3 :** implémenter.
- [ ] **Step 4 :** `canvas_overlay` unitaires + `selection:: canvas:: steady:: square_cells::` : tout passe.
- [ ] **Step 5 : commit** `perf(app): the checkerboard is one shape and a floating selection is rendered once`

### Task 6 : enregistrement patient sous Windows, ménage par le nom (I7, M1)

**Files:**
- Modify: `crates/asciitect_io/src/save.rs` (seul fichier d'`asciitect_io` du lot B ; ne pas toucher à `lib.rs`, au lot A)
- Test: `crates/asciitect_io/src/save.rs` (module de tests)

**Interfaces:**
- Produces:
  - `PreparedSave::commit_patiently(self) -> io::Result<()>` : comme `commit`, mais sous Windows
    réessaie le renommage quand l'erreur brute est 5, 32 ou 33 (refus, partage, verrou), avec
    attentes 10, 20, 40, 80, 100, 100, 100 ms (≈ 0,45 s au total). `save_bytes_atomic` l'utilise ;
    `commit` (sous le verrou de la copie de secours) reste d'un seul essai.
- `remove_orphans` regarde le **nom** avant de demander la date : une fonction
  `fn is_orphan(name: &OsStr, age: impl FnOnce() -> Option<Duration>) -> bool` qui n'appelle `age`
  que pour un nom à nous.

- [ ] **Step 1 : tests qui échouent**
  - `a_file_held_for_a_moment_is_still_replaced` (`#[cfg(windows)]`) : un fil ouvre la cible avec
    `OpenOptionsExt::share_mode(0)`, prévient, garde 100 ms puis lâche ; `save_atomic` → `Ok`,
    contenu neuf, aucun `.tmp` restant.
  - `a_file_held_for_long_fails_and_keeps_what_was_there` (`#[cfg(windows)]`) : tenue 3 s →
    `Err`, ancien contenu, aucun `.tmp`.
  - `only_our_temporaries_are_asked_their_age` : `is_orphan` avec un compteur ; `age` jamais
    appelé pour `notes.tmp`, `art.asciitect`, `.asciitect-x.txt` ; appelé pour
    `.asciitect-0000abcd-0.tmp`.
- [ ] **Step 2 :** `cargo test -p asciitect_io save::` — voir l'échec.
- [ ] **Step 3 :** implémenter.
- [ ] **Step 4 :** `cargo test -p asciitect_io` : tout passe.
- [ ] **Step 5 : commit** `fix(io): a save waits a moment for a held file and tidies by name`

### Task 7 : choix de fichier hors du fil de la fenêtre, attaché à la fenêtre (I9, I7)

**Files:**
- Modify: `crates/asciitect_app/src/files.rs` (trait `Picker`, `NativePicker`), `crates/asciitect_app/src/app/desktop.rs`, `crates/asciitect_app/src/app.rs` (parties non `wasm32` seulement), `crates/asciitect_app/src/dialogs.rs` (variante, réponse), `crates/asciitect_app/src/main.rs` (parent)
- Create: `crates/asciitect_app/src/dialogs/choosing.rs` (la fenêtre d'attente)
- Test: `crates/asciitect_app/tests/ui/files.rs`, unitaires de `files.rs`

**Interfaces:**
- Produces (dans `files.rs`) :
  - `pub enum Ask { OpenProject, SaveProject(String), SavePng(String), SaveGif(String), SaveText(String), OpenFont, SaveFont(String) }` (`Clone, Debug, PartialEq, Eq`), la chaîne étant le nom proposé.
  - `pub fn answer_now(picker: &dyn Picker, ask: &Ask) -> Option<PathBuf>` : appelle la méthode
    du trait qui correspond.
  - Méthode fournie du trait : `fn ask_apart(&self, _ask: &Ask) -> Option<std::sync::mpsc::Receiver<Option<PathBuf>>> { None }` ;
    `NativePicker` la donne **sous Linux seulement** : il prépare le `rfd::FileDialog` (dossier
    retenu, filtres, nom, parent) sur le fil de la fenêtre puis l'ouvre dans un fil à part.
  - `NativePicker::with_parent(window: &(impl HasWindowHandle + HasDisplayHandle)) -> NativePicker` :
    chaque dialogue est attaché à la fenêtre (`rfd::FileDialog::set_parent`), sur toutes les
    plates-formes ; `main.rs` le crée depuis le `CreationContext`.
- Produces (dans l'app) :
  - `pub enum Purpose { OpenProject, SaveProject { then: Option<Pending> }, ExportPng { scale: u32 }, ExportGif(Arc<[u8]>), ExportText(Arc<str>), OpenFont, SaveFont }` (`Debug, PartialEq, Eq`) dans `dialogs.rs`.
  - `Dialog::Choosing(Box<choosing::Choosing>)` : affiche « Waiting for the file dialog… »,
    sans bouton, interroge le récepteur à chaque image (`request_repaint_after` 50 ms) et répond
    `Answer::Chosen { purpose: Purpose, path: Option<PathBuf> }` à l'arrivée ; un fil qui meurt
    sans répondre vaut `None`.
  - `App::choose(&mut self, purpose: Purpose)` : construit l'`Ask` (nom proposé =
    `editor.name()`), passe par `ask_apart` sinon `answer_now`, puis `App::chosen(purpose, path)`.
  - `App::chosen(&mut self, purpose: Purpose, path: Option<PathBuf>)` : ce que font aujourd'hui
    `open_with_picker`, la seconde moitié de `save_with_picker`, `export_*_to_disk` et
    `font_request_with_picker` après le dialogue ; retient le dossier choisi
    (`picker.remember_directory`). Pour `SaveProject { then }` : après un enregistrement réussi,
    `proceed(then)`.
  - `save_with_picker(choose, then: Option<Pending>) -> bool` : vrai seulement pour un
    enregistrement en place fait tout de suite ; avec un dialogue, `false`, et la suite part de
    `chosen` (comme le chemin du navigateur, `ask_for_name`). `begin_save` lui passe `then`.

- [ ] **Step 1 : tests qui échouent** (`tests/ui/files.rs`, un `Picker` de test dont
  `ask_apart` rend un récepteur que le test tient)
  - `the_drawing_waits_for_the_file_dialog` : Ctrl+Maj+S → `Dialog::Choosing`, le texte
    « Waiting for the file dialog… » est là, un clic sur le canevas ne peint rien, Ctrl+Z ne fait
    rien ; envoyer `Some(dir/art)` → fichier écrit, titre sans `*`, plus de dialogue.
  - `a_dialog_that_answers_later_goes_on_with_what_was_asked` : Ctrl+N sur un dessin modifié →
    Unsaved → « Save changes » → Choosing ; la réponse arrive → enregistré, puis le dialogue
    « New document » s'ouvre.
  - `a_dialog_closed_without_a_choice_changes_nothing` : réponse `None` → rien d'écrit, toujours
    modifié, pas d'erreur.
  - `a_dialog_whose_thread_died_counts_as_cancelled` : on lâche l'émetteur → pareil.
  - Exports PNG, GIF, texte, ouverture de projet, police ouverte et enregistrée : un test chacun
    qui passe par `ask_apart` et vérifie le fichier écrit ou lu (regrouper en une table si clair).
  - Unitaire : `a_native_picker_has_its_window_as_parent` — un faux type qui implémente
    `HasWindowHandle + HasDisplayHandle` (handle Win32 factice ; `raw-window-handle = "0.6"` en
    dépendance de développement, déjà dans `Cargo.lock`) ; `format!("{:?}", picker.dialog())`
    contient `parent: Some(` ; `NativePicker::default()` donne `parent: None`.
  - `#[cfg(target_os = "linux")]` : `the_native_picker_asks_apart_on_linux` — avec une
    fonction pure `fn asks_apart() -> bool` (`cfg!(target_os = "linux")`) vraie ;
    `#[cfg(windows)]` : fausse.
  - Les tests existants (pickers qui répondent tout de suite) passent sans changement.
- [ ] **Step 2 :** voir l'échec.
- [ ] **Step 3 :** implémenter. Le dialogue d'attente vit dans `dialogs/choosing.rs` ; ne pas
  toucher au code `wasm32` d'`app.rs`.
- [ ] **Step 4 :** `files:: acceptance:: gif_export:: text_export:: typographer:: preferences:: recovery:: selection::` + clippy Linux : tout passe.
- [ ] **Step 5 : commit** `feat(app): file dialogs are parented to the window and, on Linux, run beside it`

### Task 8 : trois confirmations (I7, I9, M8)

**Files:**
- Create: `crates/asciitect_app/src/dialogs/confirm.rs`, `crates/asciitect_app/src/disk_stamp.rs` (bureau seulement)
- Modify: `crates/asciitect_app/src/lib.rs` (module), `crates/asciitect_app/src/dialogs.rs` (variantes, réponses), `crates/asciitect_app/src/app.rs` (non `wasm32`), `crates/asciitect_app/src/app/desktop.rs`, `crates/asciitect_app/src/editor.rs` (empreinte), `crates/asciitect_app/src/files.rs` (`with_extension`), `crates/asciitect_app/src/dialogs/working.rs` (`Work::Open` porte l'empreinte)
- Test: `tests/ui/files.rs`, `tests/ui/recovery.rs`, `tests/ui/steady.rs`, unitaires de `files.rs`

**Interfaces:**
- Consumes: `Purpose`, `App::choose`, `App::chosen` (tâche 7).
- Produces:
  - `disk_stamp.rs` : `pub struct DiskStamp` (`Clone, Copy, Debug, PartialEq, Eq`) ;
    `DiskStamp::of(path: &Path, bytes: &[u8]) -> DiskStamp` (longueur, date de modification lue
    sur le disque, empreinte des octets par `std::hash::DefaultHasher`) ;
    `DiskStamp::changed(&self, path: &Path) -> bool` : faux si le fichier a disparu ; faux si
    longueur et date égales ; sinon relit et compare l'empreinte.
  - `Editor.disk: Option<DiskStamp>` ; posé par `Editor::open`, `Editor::save` et l'ouverture pas
    à pas (`start_open` calcule l'empreinte du texte lu, `Work::Open` et `Answer::Opened` la
    portent) ; `mark_saved` le remet à `None` ; `Editor::changed_on_disk(&self) -> bool`.
  - `files::with_extension(path, ext) -> (PathBuf, bool)` : le booléen dit si l'extension a été
    ajoutée.
  - Dialogues (textes exacts) :
    - `Dialog::ChangedOnDisk { name: String, then: Option<Pending> }` — titre
      **« The file changed on disk »**, phrase `"Another program changed {name} after Asciitect last opened or saved it."`,
      boutons **Replace**, **Save as…**, **Cancel**. Replace → enregistre en place sans
      redemander, puis `proceed(then)` ; Save as… → `choose(Purpose::SaveProject { then })` ;
      Cancel → rien (la suite est abandonnée, une fermeture est annulée).
    - `Dialog::ReplaceExisting { path: PathBuf, purpose: Purpose }` — titre
      `"Replace {file name}?"`, phrase `"A file with this name already exists in this folder."`,
      boutons **Replace**, **Cancel** ; seulement quand l'application a ajouté l'extension et
      que le fichier final existe (sous Windows le dialogue système a déjà demandé).
    - `Dialog::ConfirmDiscard(Vec<PathBuf>)` — titre `"Discard {n} backups?"` (`"Discard the backup?"`
      pour une seule), phrase `"They cannot be recovered afterwards."` (`"It cannot be recovered afterwards."`
      pour une seule), boutons **Discard backups**, **Back** ; Back et Échap rouvrent
      `Dialog::Recover(files)`. Le lot C reprend ces mots pour la copie de secours en ligne.
  - Les trois gardent leur largeur (`steady` de `dialogs::show`) et tiennent dès la première image.

- [ ] **Step 1 : tests qui échouent**
  - `ctrl_s_on_a_file_changed_on_disk_asks_first` : enregistrer `dir/art`, dessiner, réécrire le
    fichier avec d'autres octets et une date à +10 s ; Ctrl+S → `ChangedOnDisk` ; Cancel →
    octets étrangers intacts, titre avec `*` ; Ctrl+S puis Replace → le fichier contient le
    projet ; refaire puis Save as… vers `dir/other` → `other` écrit, l'original intact,
    `editor.path == other`.
  - `a_touched_file_saves_without_asking` (même octets, date changée) et
    `a_file_removed_from_the_disk_is_saved_again_without_asking`.
  - `closing_with_a_file_changed_on_disk_asks_and_cancel_keeps_the_window` : Unsaved (Close) →
    Save changes → ChangedOnDisk → Cancel → la fenêtre ne se ferme pas.
  - `a_project_opened_step_by_step_knows_its_file` : un gros projet ouvert par `Work::Open`
    puis changé dehors → Ctrl+S demande.
  - `a_name_typed_without_extension_asks_before_replacing` : picker qui rend `dir/castle`, alors
    que `dir/castle.asciitect` existe → `ReplaceExisting` ; Cancel → octets intacts ; Replace →
    écrit. Même chose pour un export PNG (`castle` → `castle.png`). Avec `castle.asciitect` tapé
    en entier, ou un nom neuf : aucune question.
  - `recovery.rs` : `backups_can_be_discarded` passe par la confirmation (deux fichiers restent
    après le premier clic, vides après « Discard backups ») ; `back_keeps_the_backups` ;
    `a_backup_that_cannot_be_discarded_says_so` mis à jour (un clic de plus).
  - `steady.rs` : `a_dialog_holds_still_from_the_first_frame_it_shows` étendu aux trois.
  - Unitaire : `with_extension_says_whether_it_added_one`.
  - Unitaires de `disk_stamp.rs` : `a_disk_stamp_sees_another_program_s_change` ;
    `a_touched_file_with_the_same_bytes_has_not_changed` (mêmes octets, date avancée de 10 s par
    `File::set_modified`) ; `a_removed_file_has_not_changed`.
- [ ] **Step 2 :** voir l'échec.
- [ ] **Step 3 :** implémenter (rendu des trois dans `dialogs/confirm.rs`).
- [ ] **Step 4 :** `files:: recovery:: steady:: acceptance::` : tout passe.
- [ ] **Step 5 : commit** `feat(app): ask before replacing a file changed on disk or one named without its extension, and before discarding backups`

### Task 9 : Linux (I9)

**Files:**
- Modify: `crates/asciitect_app/src/main.rs`, `crates/asciitect_app/src/startup.rs`, `crates/asciitect_app/src/failure.rs`, `crates/asciitect_app/src/recovery.rs` (`data_dir`), `crates/asciitect_app/src/files.rs` (repérage « aucun dialogue »), `crates/asciitect_app/Cargo.toml`, `Cargo.lock`
- Test: unitaires de `startup.rs`, `failure.rs`, `recovery/tests.rs`, `files.rs` ; `tests/ui/startup.rs`

**Interfaces:**
- Produces:
  - `startup::viewport(placement: Option<Placement>, hidden: bool) -> egui::ViewportBuilder`
    (le constructeur de `main.rs`, déplacé dans la bibliothèque) avec `.with_app_id("asciitect")`
    (identifiant = nom du futur `.desktop`, lot C).
  - `pub enum Launch { Open(Option<PathBuf>), Help, Version, Unknown(String) }` et
    `startup::parse(args, cwd) -> Launch` (remplace `startup::document`) : `--help`/`-h`,
    `--version`/`-V`, toute autre option `-…` → `Unknown` ; un argument `file://` (hôte vide ou
    `localhost`, décodage des `%XX` écrit ici, octets non UTF-8 acceptés sous Unix) → son
    chemin ; sinon chemin relatif au dossier courant. `main` traite Help/Version/Unknown **avant**
    `failure::supervise` : texte sur la sortie standard (Unknown : sur l'erreur, code 2).
    Texte d'aide : `"Usage: asciitect [FILE]\nOpens FILE, an .asciitect drawing, or a blank drawing.\n  -h, --help     show this help\n  -V, --version  show the version"`. Version : `concat!("asciitect ", env!("CARGO_PKG_VERSION"))`.
  - `failure::startup_message_for(error, os: egui::os::OperatingSystem) -> Message` ; sous Linux
    (`Nix`), le texte parle d'une session graphique (`WAYLAND_DISPLAY`/`DISPLAY`), des pilotes
    Mesa/OpenGL 2.0 et du lancement par SSH ; `startup_message` passe le vrai système.
  - `recovery::data_dir` : sous Linux et macOS, une variable vide ou relative
    (`XDG_DATA_HOME`, `HOME`) est ignorée, comme le veut la spécification XDG ; sous Windows, un
    `APPDATA` vide aussi. La logique devient testable sur tout système :
    `data_dir_for(os, var)`.
  - Repérage « aucun dialogue » (Linux) : un petit `log::Log` installé par `main` qui lève un
    drapeau quand un message de niveau `Error` vient d'une cible commençant par `rfd` ;
    `files::dialog_failed() -> bool` lit et remet à zéro (toujours faux hors Linux). Quand un choix
    arrive vide et que le drapeau est levé : `Dialog::Error("No file dialog could open. Install xdg-desktop-portal or zenity, then try again.")`.
    Dépendance : `log = "0.4"` sous `cfg(target_os = "linux")` (déjà dans `Cargo.lock`).
  - `Cargo.toml` : sous `[target.'cfg(target_os = "linux")'.dependencies]`,
    `winit = { version = "0.30.13", default-features = false, features = ["wayland-csd-adwaita"] }`
    (l'unification des features l'active dans le winit d'eframe). `Cargo.lock` régénéré et
    commité (7 crates Linux : sctk-adwaita, ab_glyph, owned_ttf_parser, tiny-skia,
    tiny-skia-path, arrayref, strict-num).

- [ ] **Step 1 : tests qui échouent**
  - `startup.rs` : table `parse` — `--help`, `-h`, `--version`, `-V`, `-x` (Unknown), `castle`
    (relatif), `file:///tmp/a%20b.asciitect` → `/tmp/a b.asciitect` (`cfg(unix)`),
    `file://localhost/tmp/x.asciitect`, `file://otherhost/x` → traité comme Unknown,
    `%G1` mal formé → Unknown ; `#[cfg(target_os = "linux")]` `%E9` → octet non UTF-8 ;
    `#[cfg(windows)]` `file:///C:/a%20b.asciitect` → `C:\a b.asciitect`.
  - `the_viewport_names_the_application` : `viewport(None, false).app_id == Some("asciitect".into())`.
  - `failure.rs` : `on_linux_a_window_that_cannot_open_speaks_of_the_session_and_the_drivers`
    (tout système, via `os`) ; `#[cfg(target_os = "linux")]` le vrai `startup_message` donne ce
    texte.
  - `recovery/tests.rs` : `an_empty_or_relative_xdg_data_home_is_ignored`,
    `a_relative_home_gives_no_folder` (via `data_dir_for(Nix, …)`), et
    `#[cfg(target_os = "linux")]` la même chose avec le vrai système.
  - `files.rs` : `an_error_of_the_file_dialog_is_noticed_once` (envoyer
    `log::error!(target: "rfd::backend::xdg_desktop_portal", …)` au journal installé, puis
    `dialog_failed()` vrai une fois) — `#[cfg(target_os = "linux")]`.
  - `tests/ui/startup.rs` : `help_and_version_answer_without_a_window` — lancer le binaire
    (`CARGO_BIN_EXE_asciitect`) avec `--version` : sortie `asciitect 0.1.0`, code 0, en moins de
    5 s ; `--help` contient `Usage: asciitect`.
- [ ] **Step 2 :** voir l'échec (et l'échec de compilation des tests Linux sous clippy Linux).
- [ ] **Step 3 :** implémenter ; régénérer `Cargo.lock` (une commande cargo sans `--locked`).
- [ ] **Step 4 :** tests Windows de ces fichiers + `cargo clippy -p asciitect_app --all-targets --target x86_64-unknown-linux-gnu -- -D warnings` propre.
- [ ] **Step 5 : commit** `feat(app): Linux gets its app id, GNOME decorations, its own messages, XDG folders done right, --help, --version and file:// arguments`

### Task 10 : hygiène des tests (M9, M14)

**Files:**
- Modify: `crates/asciitect_app/src/fonts.rs` (dossier de la bibliothèque injecté), `crates/asciitect_app/src/app.rs` / `app/desktop.rs` (`with_font_library`), `crates/asciitect_app/src/main.rs`, `crates/asciitect_app/src/failure.rs`, `crates/asciitect_app/tests/ui/failure.rs`, `crates/asciitect_app/tests/ui/font_library.rs`, `crates/asciitect_app/src/dialogs/gif_export.rs`, `crates/asciitect_app/Cargo.toml`
- Test: les fichiers ci-dessus

**Interfaces:**
- Produces:
  - `FontPanel.library_dir: Option<PathBuf>` ; `App::with_font_library(self, dir: PathBuf) -> Self`
    (bureau) ; `main.rs` passe `recovery::data_dir(..).join("fonts")`. Sans dossier : ni lecture
    du disque, ni section « Your fonts », ni bouton d'ajout. `App::new()` n'en a pas.
  - Feature `test-hooks = []` d'`asciitect_app` et dépendance de développement sur soi-même
    `asciitect_app = { path = ".", features = ["test-hooks"] }` : `ASCIITECT_TEST_CRASH`,
    `ASCIITECT_TEST_REPORT`, `write_report`, `TestCrash`, `PanicsAtFirstFrame` n'existent qu'avec
    elle. Vérifier que `cargo test` construit le binaire avec, et que
    `cargo build --release -p asciitect_app` donne un binaire où la chaîne
    `ASCIITECT_TEST_CRASH` n'apparaît pas (le constater une fois, le noter ; le contrôle
    permanent est demandé au lot C dans `verify.ps1 -Installer`).
  - `tests/ui/failure.rs` : `fn no_window(report: &str, required: bool) -> bool` ; ne saute que
    sur le texte d'un pilote graphique ou d'une session sans affichage ; si
    `ASCIITECT_REQUIRE_WINDOW=1`, un saut devient un échec (la variable est posée par le lot C).
  - `gif_export.rs` : plus de `cfg(test)` dans le code de production — une seule `prepare`, la
    porte de test (`gate: Option<Arc<Gate>>`) et le compteur `started` toujours compilés, vides
    en production.

- [ ] **Step 1 : tests qui échouent**
  - `a_window_without_a_font_folder_never_reads_the_disk` : `window()` ouvre Fonts… → pas de
    section « Your fonts », aucun appel au disque (dossier injecté absent).
  - `font_library.rs` réécrit avec un dossier temporaire injecté (sans relancer le programme) :
    une police rangée là apparaît.
  - `no_window_is_a_failure_when_a_window_is_required` (pure) ; `no_window` ne saute plus pour une
    erreur de création de l'application.
  - Les tests de porte de `gif_export.rs` passent sur le code de production.
- [ ] **Step 2 :** voir l'échec.
- [ ] **Step 3 :** implémenter ; mettre à jour les tests qui ouvraient Fonts… et comptaient sur
  le vrai dossier (`typographer.rs`, `steady.rs`, unitaires de `fonts.rs`) : ils n'en ont plus.
- [ ] **Step 4 :** suite `asciitect_app` complète (unitaires + `tests/ui`) : tout passe.
- [ ] **Step 5 : commit** `test(app): the font folder is given, test hooks stay out of the shipped program, crash tests can fail`

---

## Relecture d'ensemble et vérification finale

- [ ] Relecture d'ensemble de la branche (sonnet), même si chaque tâche est approuvée.
- [ ] Corriger ce qu'elle trouve (une vague), re-relecture ciblée.
- [ ] Se remettre à jour sur `main` si `main` a bougé, puis `verify.ps1` complet : PASS.
- [ ] Compte rendu ci-dessous.

## État

### Verdict

- **`verify.ps1` PASS** sur `f8f4ad5` (2026-10-18) : 1404 tests, banc Edge complet.
- **Relecture d'ensemble** en trois parties (interface et étape 0 ; fichiers et plates-formes ;
  fusion de `main`) : « prête à fusionner », aucun point critique ni important. Une vague de
  correction des mineurs utiles, relue : tout est corrigé.
- Branche `claude/laughing-wright-c60ff4`, à jour sur `main` (`3e29f8b`). Rien fusionné dans
  `main`, rien poussé. `verify.ps1 -Installer` non lancé.

### Fait

- **Étape 0** : fusion de `lot5-sites` (« rien ne bouge », aide des gestes, colonne des couleurs,
  timeline à colonnes fixes, dialogues de taille fixe) ; Writes et Fill sur une ligne au-dessus
  du dessin (ton choix A1) ; une seule section « Mouse and canvas » dans l'aide.
- **I3** (rien ne bouge) : Fill toujours là, grisé hors remplissage ; barre d'état dans l'ordre
  nombre de cases, coordonnées, rappels, avec des places fixes ; nom du document dans une place
  fixe coupée par « … » ; fenêtre Recover immobile ; tests du remplissage, du clic droit en
  remplissage et de l'édition d'une couleur ; la ligne Writes/Fill passe à la ligne par groupes
  dans une fenêtre étroite (elle débordait sous la colonne des glyphes sous ~1130 points).
- **I4** raccourcis après Tab (le canevas ne prend plus le focus clavier) ; **M10** Retour arrière
  efface comme Suppr, nom long coupé.
- **I5** (partie interface) : compteur d'usage du glyphe compté une fois par trait ; mipmaps
  seulement quand l'image est réduite ; damier en une seule forme ; sélection flottante rendue une
  fois dans une texture, même aspect qu'avant (cases carrées, pelure d'oignon, retourner/pivoter).
- **I7** : nouvel essai du renommage sous Windows (≈ 0,45 s) ; « The file changed on disk »
  (Replace / Save as… / Cancel, ta décision) ; dialogues de fichiers rattachés à la fenêtre.
  **M1** : le ménage du dossier ne regarde que nos fichiers temporaires.
- **I8** (partie app) : « Asciitect 0.1.0 » dans l'aide, toujours visible au-dessus de Close.
- **I9** (Linux) : « Replace {fichier}? » quand l'application a ajouté l'extension ; dialogues de
  fichiers dans un fil à part avec une fenêtre d'attente ; message quand ni portail ni `zenity` ;
  message de démarrage propre à Linux ; `app_id` « asciitect » et barre GNOME avec titre (ton choix
  A1) ; `XDG_DATA_HOME` vide ou relatif ignoré ; `--help`, `--version`, arguments `file://`.
- **M3** noms réservés de Windows refusés ; **M5** collage dans l'image ; **M6** Lecture grisé sur
  une seule image ; **M8** « Discard backups? » avant d'effacer les copies de secours ; **M9** dossier
  de polices donné à la fenêtre (les tests ne lisent plus ton vrai dossier), tests de plantage qui
  échouent quand on exige une fenêtre ; **M14** crochets de test absents du programme livré
  (vérifié sur l'exe de sortie), plus de `cfg(test)` dans l'export GIF.

### À vérifier sur ton PC Windows (impossible ici)

1. Ctrl+S sur un fichier tenu un instant par OneDrive ou l'antivirus : l'enregistrement passe.
2. Les fenêtres Ouvrir / Enregistrer sont rattachées à la fenêtre d'Asciitect (on ne peut plus
   cliquer derrière).
3. Le damier de transparence aux zooms 1, 2 et 3, et en déplaçant une sélection flottante : cases
   de 8 points, alignées entre le dessin et la sélection.
4. La ligne Writes / Fill entre 900 et 1100 pixels de large : elle passe à la ligne proprement.
5. Navigation au clavier (Tab, puis G, Entrée, flèches) : les raccourcis répondent.
6. `verify.ps1 -Installer` (après la fusion de A, B, C).

### À vérifier sous Linux (lot C, sur le Raspberry)

Les tests `cfg(target_os = "linux")` (démarrage, échec, dossiers, journal des dialogues) ; une
vraie fenêtre GNOME (barre avec titre) ; le dialogue du portail qui ne fige pas la fenêtre ; un
portail qui ne répond jamais laisse la fenêtre d'attente sans issue (la fermeture attend).

### Questions pour toi (comportement visible)

- **Plus petite fenêtre (880 × 560)** : le dessin n'a plus que 109 points de haut (deux lignes de
  bande d'outils, puis la ligne Writes / Fill, puis la timeline). Faut-il agrandir la hauteur
  minimale de la fenêtre ?
- **Essai d'une police** (fonction venue de `main`) : pendant l'essai, l'éditeur de glyphe à droite
  et les poignées du dessin changent de taille. Est-ce voulu, ou doivent-ils rester immobiles ?

### Décisions prises seul (choix · raison · comment annuler)

| Choix | Raison | Comment l'annuler |
|---|---|---|
| L'empreinte du fichier (`DiskStamp`) vit dans l'application | `lib.rs` d'`asciitect_io` est au lot A | La déplacer dans `asciitect_io` avec un ré-export |
| `raw-window-handle` déclaré en dépendance directe | Nécessaire au parent des dialogues ; déjà compilé dans le programme | Prendre le `CreationContext` concret |
| L'aide aux tests oublie les tailles calculées avant le thème | La fenêtre Recover sautait d'un cran au démarrage des tests | Passer par `build_eframe` |
| Nom, nombre de cases et coordonnées alignés à gauche | Centrés, ils laissaient des trous | Recentrer dans `bars.rs` |
| Coordonnées masquées au-delà de ±1024 cases | Leur place fixe tient toujours | Retirer le filtre dans `bars.rs` |
| Sélection flottante : ordre d'affichage d'origine gardé | Tâche de vitesse seulement, même aspect | — |
| Timelapse filmé en 1280 × 834 | La ligne Writes/Fill prend 34 points ; l'étang garde son ×2 | Revenir à 800 et accepter ×1 |
| Colonne des couleurs resserrée (écart 8 points) ; Recover de largeur fixe | Tenir entière dans la fenêtre par défaut ; ne pas trembler | Écart 10 dans `colors.rs` |
| Entrée, Espace et flèches restent au bouton qui a le focus ; le canevas ne prend plus le focus | Sinon un appui agissait deux fois, ou Entrée se perdait | `keyboard.rs`, `Sense::drag()` |
| Retour arrière = Suppr seulement sans aucun modificateur | Ctrl/Cmd+Retour arrière ont d'autres sens | `shortcuts.rs` |
| Fenêtre d'attente du dialogue : pas d'Échap, la fermeture l'attend | Elle n'a pas d'autre issue ; le dialogue système resterait orphelin | `dialogs/choosing.rs` |
| « The file changed on disk » nomme le fichier avec son extension | « changed castle after… » se lit mal | `editor.name()` dans `save_with_picker` |
| Une cible refusée (projet) reçoit son refus sans « Replace? » | La question serait trompeuse | `chosen` dans `app/desktop.rs` |
| Erreur de dialogue Linux repérée sur la seule cible `rfd::backend::xdg_desktop_portal` | Un `zenity` annulé ne doit pas dire « aucun dialogue » | Revenir au préfixe `rfd` |
| Sans dossier de polices, le champ Name est masqué aussi | Pas de bouton qui échoue | `fonts.rs` |
| Fusion de `main` : panneau des polices de `main` (à gauche) avec les régions fixes du lot B ; la clé de la sélection flottante suit `floating_revision` ; le collage se ramène dans l'image aussi pour un dessin venu d'un autre programme | Garder les deux intentions | Rapport de fusion, commit `e6dfbd7` |
| Mipmaps : formule inchangée (`zoom × step < 1`) | Le zoom est déjà en pixels de l'écran | — |
| Reste de `lot5-sites` (timeline, lot 9 b) non fusionné | Hors du périmètre du lot B | Le fusionner dans `main` après B (session timeline) |

### Pour les autres lots et sessions

- **Lot A** : `glyph_dirty` (`asciitect_core/src/op.rs:260`) balaie encore toutes les cases à chaque
  pixel de glyphe ; les deux tests de vitesse de `asciitect_core/tests/selection.rs` ne peuvent pas
  échouer ; sa ligne `crate::refusals::show(ui, &editor.session)` va en dernier dans `bars::status`,
  après la notice rouge ; `tool_options.rs` lit `session.fill.everywhere` / `all_frames` (à adapter
  quand `FillMode` deviendra une énumération).
- **Lot C** : crédits Linux (7 crates de la barre GNOME et la police Cantarell, licence OFL) ;
  `ASCIITECT_REQUIRE_WINDOW=1` dans `verify.ps1` sur le PC ; refuser `ASCIITECT_TEST_CRASH` dans
  l'exe de sortie juste après sa construction (`-Installer`) et y ajouter un clippy sans
  `--all-targets` (le programme livré sans crochets n'est sinon pas analysé) ; l'exécutable doit
  rester nommé `asciitect` (sous X11, `WM_CLASS` vient de son nom) ; `App::open_file` (pas encore
  appelé) devra attendre derrière `Dialog::is_waiting`.
- **Session timeline** (« Timeline ergonomie vérification et corrections ») : lui envoyer le
  commit quand B entre dans `main` ; elle fusionnera ensuite le lot 9 b (conflits attendus dans
  `animation.rs`, `canvas.rs`, `canvas_overlay.rs`, `bars.rs`).
- **Hors de mes fichiers** : seul `Cargo.lock` a changé (barre GNOME, `raw-window-handle`, la
  dépendance de test sur soi-même).

### Mineurs laissés (relectures)

Autres zones focalisables par Tab (poignées, éditeur de glyphe, sélecteur) qui gardent Entrée et
les flèches ; Maj+flèche sans effet quand un bouton a le focus ; la bannière ambre décale
`ERASES_NOTHING` et la notice rouge quand elle apparaît ; `file:/x` et `file:x` pris pour des
chemins relatifs, pas de `--` ; `--help` muet dans un terminal sous Windows (programme fenêtré) ;
`tests/ui/files.rs` long (~1400 lignes) ; des `cfg(test)` restent dans `dialogs.rs`,
`glyph_editor.rs`, `recovery.rs` ; l'assistant `vertical_lines` en double dans `tests/ui/turn.rs`.
