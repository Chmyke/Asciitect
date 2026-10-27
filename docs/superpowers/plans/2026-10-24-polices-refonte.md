# Refonte du panneau des polices : plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** remplacer le panneau « Fonts… » par un panneau à droite, une liste en trois parties (le dessin, fournies, les tiennes), l'import rangé d'office, des réglages d'import en direct et le rangement au clic droit.

**Architecture:** `crates/asciitect_app/src/fonts.rs` (2 179 lignes) devient un dossier `fonts/` : `mod.rs` (le panneau, l'orchestration), `library.rs` (le dossier des polices, sans egui), `settle.rs` (l'attente d'une demi-seconde, horloge en argument), `rows.rs` (le dessin d'une ligne de police). L'essai de police dans la session (`asciitect_core::session::fonts`) ne change pas. La mise en page garde la place de la colonne de droite et la donne au panneau.

**Tech Stack:** Rust, egui et eframe (versions du workspace), egui_kittest (tests d'interface, rendu wgpu), wasm (version en ligne), banc Edge (`packaging/web-bench`, Node + CDP).

**Spec:** `docs/superpowers/specs/2026-10-24-polices-refonte-design.md` (à lire en entier avant chaque tâche ; la maquette est `docs/maquettes/polices/maquette-polices.png`).

## Global Constraints

- Tous les textes visibles passent par des clés `FontsText` (`crates/asciitect_text/src/keys/fonts.rs`) et leur texte anglais (`crates/asciitect_text/src/en/fonts.rs`) ; aucun texte en dur (contrôle `crates/asciitect_app/tests/raw_text.rs`, exemption `// text-ok` réservée aux données).
- Jamais de tiret long (« — », ni « – » entre espaces) dans un texte visible ; `scripts/check-dashes.ps1`.
- Rien ne bouge : aucun survol, aucune partie qui paraît ou disparaît ne déplace un bouton ou le dessin (tests `crates/asciitect_app/tests/ui/steady.rs`, fenêtre stylée `window_sized`).
- Fenêtre minimale 880 x 560 (`layout::MIN_WINDOW`) ; colonne de droite `GLYPHS_WIDTH = 280.0` à toute taille.
- Aperçu en direct sur le dessin, une seule étape d'annulation pour Apply, rien d'écrit dans le dessin avant Apply.
- Attente des réglages : **0,5 s** après le dernier changement.
- Réglages d'import par défaut inchangés : case 8 × 16, taille 14, seuil 128 (`ImportOptions::default()`).
- Noms de la bibliothèque : validation stricte actuelle (lettres, chiffres, espace, `-`, `_`, au plus 100 octets, noms réservés de Windows refusés) ; versions « nom 2 », « nom 3 »… qui n'écrasent jamais.
- Cargo se lance depuis PowerShell après `. .\scripts\toolchain.ps1` (jamais depuis Git Bash : son `link.exe` masque celui de MSVC).
- Commande qui fait autorité : `.\verify.ps1` (à la fin, et `-Web` couvert par elle).
- Code et commentaires en anglais, dans le style des fichiers voisins (commentaires qui disent le pourquoi, noms longs de tests en phrases).

## Review Focus

- Dossier des polices où l'on ne peut pas écrire (droits, disque plein) au moment de l'import : la police reste montrée et applicable, le message dit pourquoi elle n'est pas rangée (test dans la tâche 4).
- Deux imports du même fichier (`Consolas.ttf` deux fois) : « Consolas » puis « Consolas 2 », jamais d'écrasement (test dans la tâche 1).
- Renommer ou supprimer la police montrée sur le dessin : la surbrillance suit le nouveau nom ; après suppression, « Document font » est montrée (tests dans la tâche 6).
- Fermer le panneau (Cancel, Échap) pendant une conversion d'import : rien n'est écrit, la ligne provisoire disparaît, la fenêtre redevient inactive (test dans la tâche 4).
- Police à très grande case (64 × 64) ou nom très long : la ligne reste dans la largeur du panneau, le nom coupé avec « … » (test dans la tâche 3).

---

### Task 1: Le dossier des polices (`fonts/library.rs`)

**Files:**
- Move: `crates/asciitect_app/src/fonts.rs` → `crates/asciitect_app/src/fonts/mod.rs` (`git mv`, sans autre changement dans ce pas)
- Create: `crates/asciitect_app/src/fonts/library.rs`
- Modify: `crates/asciitect_app/src/fonts/mod.rs` (`save_library_font`, `refresh_library`, `add_to_library` passent par `Library` ; leurs tests unitaires 1086-1113 déménagent dans `library.rs`)

**Interfaces:**
- Produces (desktop seulement, `#[cfg(not(target_arch = "wasm32"))]`) :
  - `pub struct KeptFont { pub name: String, pub path: PathBuf, pub font: Result<Font, String> }`
  - `pub struct Library { dir: PathBuf }` avec `pub fn new(dir: PathBuf) -> Self`, `pub fn dir(&self) -> &Path`
  - `pub fn list(&self) -> Result<Vec<KeptFont>, String>` : les `*.asciifont` du dossier, triés par nom ; dossier absent = liste vide sans le créer ; chaque fichier lu avec la limite de taille actuelle (`read_bounded`), illisible = `font: Err(message)`.
  - `pub fn keep(&self, wanted: &str, font: &Font) -> Result<String, String>` : ce que fait `save_library_font` aujourd'hui (validation stricte, versions), rend le nom écrit.
  - `pub fn import(&self, file_stem: &str, font: &Font) -> Result<String, String>` : `keep(&clean_name(file_stem), font)`.
  - `pub fn replace(&self, name: &str, font: &Font) -> Result<(), String>` : réécrit `name.asciifont` existant (écriture atomique).
  - `pub fn rename(&self, from: &str, to: &str) -> Result<String, String>` : validation stricte de `to` (rogné) ; nom pris par un autre fichier = `FontsText::ChooseDifferentName` ; même nom = rien ; rend le nom final.
  - `pub fn delete(&self, name: &str) -> Result<(), String>`.
  - `pub fn clean_name(stem: &str) -> String` (toutes cibles) : chaque caractère hors alphanumérique, espace, `-`, `_` devient une espace ; espaces répétées fondues ; rogné ; coupé à 100 octets sur une limite de caractère ; vide → `FontsText::DefaultFontName` (« My font ») ; nom réservé par Windows (même test que `save_library_font`) → suivi de « font » (« CON font »).

- [ ] **Step 1: Déplacer le fichier** : `git mv crates/asciitect_app/src/fonts.rs crates/asciitect_app/src/fonts/mod.rs` ; build et tests inchangés (`cargo test -p asciitect_app --lib fonts`). Commit `refactor(fonts): the panel moves into a folder`.
- [ ] **Step 2: Écrire les tests qui échouent** dans `library.rs` (dossier `tempfile::tempdir()`) :
  - `clean_name_turns_what_a_name_cannot_hold_into_spaces` : `clean_name("JetBrainsMono[wght]") == "JetBrainsMono wght"`, `clean_name("font.v2") == "font v2"`, `clean_name("Segoe UI Variable (1)") == "Segoe UI Variable 1"`, `clean_name("...") == "My font"`, `clean_name("CON") == "CON font"`, `clean_name(&"é".repeat(80)).len() <= 100`.
  - `importing_the_same_file_twice_keeps_both_under_two_names` : `import("Consolas", f)` → `"Consolas"`, encore → `"Consolas 2"` ; deux fichiers, le premier inchangé (octets).
  - `the_list_gives_name_cell_and_glyphs_sorted_and_an_unreadable_file_as_such` : trois fichiers dont un `"Broken.asciifont"` contenant `"not a font"` ; noms triés ; `font` de `Broken` est `Err`, les autres `Ok` avec la bonne case.
  - `a_folder_not_made_yet_lists_empty_and_is_not_made` (reprend le test existant du même sens).
  - `renaming_refuses_a_bad_or_taken_name_and_touches_nothing` : `rename("A", "B/C")` = `Err(BadFontName)`, `rename("A", "B")` quand `B` existe = `Err(ChooseDifferentName)` ; les deux fichiers intacts ; `rename("A", " Z ")` = `Ok("Z")`, `A.asciifont` absent, `Z.asciifont` présent.
  - `deleting_removes_that_font_and_no_other`.
  - `replacing_rewrites_the_same_file` : après `replace("Consolas", g)`, `list()` donne `g` sous « Consolas », un seul fichier.
  - Les trois tests existants (versions, nom épuisé, nom réservé) déplacés tels quels.
- [ ] **Step 3: Lancer** `cargo test -p asciitect_app --lib fonts::library` : échec (module absent).
- [ ] **Step 4: Écrire `library.rs`** avec les signatures ci-dessus ; `mod.rs` garde `library: Vec<(String, PathBuf)>` pour l'instant mais le remplit par `Library::list` et enregistre par `Library::keep` (comportement visible inchangé).
- [ ] **Step 5: Lancer** `cargo test -p asciitect_app --lib fonts` puis `cargo test -p asciitect_app --test ui font_library typographer` : PASS.
- [ ] **Step 6: Commit** `feat(fonts): a library of kept fonts that imports, renames, replaces and deletes`.

### Task 2: L'attente d'une demi-seconde (`fonts/settle.rs`)

**Files:**
- Create: `crates/asciitect_app/src/fonts/settle.rs`

**Interfaces:**
- Produces : `pub struct Settle<T> { pending: Option<(T, f64)> }` (dérive `Default`), `pub const SETTLE_DELAY: f64 = 0.5;`
  - `pub fn changed(&mut self, value: T, now: f64)` : retient la valeur et l'heure du dernier changement.
  - `pub fn due(&mut self, now: f64) -> Option<T>` : la valeur quand `now - dernier >= SETTLE_DELAY`, et l'oublie.
  - `pub fn waiting(&self) -> bool`, `pub fn left(&self, now: f64) -> Option<f64>` (temps restant, pour `request_repaint_after`), `pub fn clear(&mut self)`.

- [ ] **Step 1: Tests** : `three_changes_a_fifth_of_a_second_apart_give_one_value_half_a_second_after_the_last` (changements à 0.0, 0.2, 0.4 ; `due(0.85)` = None, `due(0.9)` = Some(dernière valeur), `due(1.5)` = None) ; `nothing_changed_is_never_due` ; `clear_forgets_the_waiting_value` ; `left_counts_down_to_zero`.
- [ ] **Step 2: Lancer** `cargo test -p asciitect_app --lib fonts::settle` : échec.
- [ ] **Step 3: Écrire** `settle.rs`.
- [ ] **Step 4: Lancer** : PASS.
- [ ] **Step 5: Commit** `feat(fonts): a value that settles half a second after its last change`.

### Task 3: La nouvelle liste et le bas du panneau (contenu, encore à gauche)

**Files:**
- Create: `crates/asciitect_app/src/fonts/rows.rs` (déménagent de `mod.rs` : `NAME_HEIGHT`, `ROW_PADDING`, `name_cell`, `name_boxes`, `library_row`, et leurs tests)
- Modify: `crates/asciitect_app/src/fonts/mod.rs`, `crates/asciitect_text/src/keys/fonts.rs`, `crates/asciitect_text/src/en/fonts.rs`
- Tests: unitaires de `mod.rs` et `rows.rs` ; `crates/asciitect_app/tests/ui/{typographer,font_library,font_change,files,steady,web_fonts}.rs` réécrits sur les nouveaux textes

**Interfaces:**
- Consumes : `Library`, `KeptFont` (tâche 1).
- Produces :
  - `enum Row { Drawing, Builtin(usize), Kept(usize) }` (privé à `fonts`), l'ordre de parcours de ↑ ↓ : `Drawing`, puis chaque `Builtin`, puis chaque `Kept`. Le panneau garde `shown: Row` à la place de la comparaison par `label`.
  - `kept: Vec<Kept>` dans `FontPanel`, où `struct Kept { name: String, font: Result<Font, String>, path: Option<PathBuf>, sheet: GlyphSheet }` (`path` vaut `None` pour une police gardée en mémoire : en ligne, ou sans dossier).
  - `pub(crate) const PANEL_WIDTH: f32 = layout::GLYPHS_WIDTH - 2.0 * (PANEL_MARGIN + PANEL_BORDER)` (le contenu tient dans la colonne de droite dès cette tâche).
  - `fn library_row(ui, name, font: Option<&Font>, sheet: Option<&mut GlyphSheet>, selected: bool, busy: bool) -> Response` : un nom plus large que la place est coupé au dernier caractère entier suivi de « … » (dessiné dans la police de l'interface), avec le nom entier en infobulle ; `font: None` = police illisible, nom dans la police de l'interface, en gris, erreur en infobulle ; `busy` = sablier et `FontsText::Converting` à la place du résumé.
  - Clés `FontsText` nouvelles (texte anglais exact) : `ThisDrawing` « This drawing », `BuiltIn` « Built-in », `Yours` « Yours », `NoneYetImport` « None yet. Import a font to keep it here. », `Import` « Import… », `Converting` « Converting… », `FromFile { file }` « From {file} », `Size` « Size », `Ink` « Ink », `Rename` « Rename », `Delete` « Delete », `KeepInMyFonts` « Keep in my fonts », `RemoveFromList` « Remove from list », `ConfirmDelete { name }` « Delete the font {name} from your fonts? Drawings that use it keep their copy. ». `LibraryRowSummary` devient « {w}×{h} · {glyphs} » avec `glyphs` groupé par milliers (`en::errors::grouped`, « 2 511 »). Apply du panneau = `CommonText::Apply`. Clés retirées (et leurs usages) : `BuiltInLibrary`, `YourFonts`, `NoneYet`, `SaveDocumentFont`, `AddToLibrary`, `OpenFont`, `ApplyFont`, `PreviewSummary`, `TypeSize`, `InkThreshold`, `UpdatePreview`, `UpdatePreviewHint`. `MatchingNote` devient l'infobulle d'Apply, `ImportNote` celle du titre « From … » (tâche 4).

- [ ] **Step 1: Tests qui échouent** (unitaires dans `mod.rs`, harnais `open_panel` existant) :
  - `the_list_has_three_parts_in_order` : les étiquettes lues de haut en bas sont « This drawing », « Document font », « Built-in », les 11 noms fournis, « Yours », puis les polices du dossier triées.
  - `an_empty_folder_says_how_to_fill_it` : « None yet. Import a font to keep it here. » sous « Yours ».
  - `the_arrows_walk_through_the_three_parts` : depuis la dernière fournie, ↓ montre la première des tiennes sur le dessin ; ↑ depuis la première des tiennes revient à la dernière fournie.
  - `a_kept_row_shows_its_cell_and_glyphs` : résumé « 8×16 · 2 511 » pour une police de 2 511 glyphes.
  - `a_long_name_is_cut_with_an_ellipsis_inside_the_row` (Review Focus) : police 64 × 64 nommée de 60 caractères : la ligne et ce qu'elle peint tiennent dans `PANEL_WIDTH` ; l'infobulle donne le nom entier.
  - `an_unreadable_kept_font_is_listed_greyed_and_cannot_be_shown` : clic dessus = rien sur le dessin, message d'erreur.
  - `import_apply_and_cancel_are_whole_without_scrolling_at_880_by_560`.
  - `no_part_of_the_old_panel_is_left` : aucun nœud « Built-in library », « Your fonts », « Open font… », « Save document font », « Add to library », « Update preview », « Apply font ».
- [ ] **Step 2: Lancer** `cargo test -p asciitect_app --lib fonts` : échecs attendus.
- [ ] **Step 3: Écrire** le contenu : titre, liste (une seule `ScrollArea`, petits titres gris, lignes de `rows.rs`), place réservée vide des réglages (remplie à la tâche 4), lignes « ce qui manque » (code existant `lacking_controls`), zone de message, boutons « Import… » à gauche, `CommonText::Apply` et `CommonText::Cancel` à droite. Les polices du dossier sont lues par `Library::list` à l'ouverture. « Import… » renvoie `Request::Open` comme « Open font… » aujourd'hui. Les contrôles d'enregistrement et l'échantillon disparaissent.
- [ ] **Step 4: Réécrire** les tests d'interface qui citaient les anciens textes, chacun gardant ce qu'il protège (liste dans la spec, partie Tests) ; `steady.rs` : `trying_a_font_on_the_drawing_moves_nothing_in_the_font_panel` et `a_label_sits_level_with_the_value_it_names` suivent les nouveaux noms.
- [ ] **Step 5: Lancer** `cargo test -p asciitect_app` (lib et `--test ui`) : PASS.
- [ ] **Step 6: Commit** `feat(fonts): one list in three parts, Import, Apply and Cancel always in view`.

### Task 4: L'import rangé d'office et les réglages en direct

**Files:**
- Modify: `crates/asciitect_app/src/fonts/mod.rs`, `crates/asciitect_app/src/app/desktop.rs` (rien si `load` suffit), `crates/asciitect_app/src/app/online.rs` (rien si `arrived` suffit)
- Tests: unitaires de `mod.rs` ; `crates/asciitect_app/tests/ui/typographer.rs`, `steady.rs`, `web_fonts.rs`

**Interfaces:**
- Consumes : `Library::{import, replace}`, `clean_name` (tâche 1) ; `Settle<ImportOptions>`, `SETTLE_DELAY` (tâche 2) ; `Row`, `Kept`, `library_row(.., busy)` (tâche 3).
- Produces :
  - `struct Tweakable { row: usize /* index in kept */, file: String /* "Consolas.ttf" */, bytes: Arc<[u8]>, done: ImportOptions /* options of the font saved */ }` ; `FontPanel { tweakable: Option<Tweakable>, settle: Settle<ImportOptions>, .. }`. Une seule police réglable (choix de la spec).
  - `fn incoming(&mut self, file: &str)` : ligne provisoire en tête de « Yours » (nom = `clean_name` du nom de fichier sans extension, `busy`), montrée.
  - `fn landed(&mut self, font: Font)` : desktop avec dossier → `Library::import`, la ligne prend le nom rendu et `path` ; sinon gardée en mémoire (`path: None`). Échec d'écriture → la police reste dans la liste en mémoire, montrée et applicable, et le message dit l'erreur.
  - Apply grisé quand `self.busy() || self.settle.waiting()`.

- [ ] **Step 1: Tests qui échouent** :
  - `an_imported_outline_font_lands_in_yours_named_after_its_file` (desktop, dossier temporaire, police Abel des tests) : après la conversion, ligne « Abel » montrée et surlignée, `Abel.asciifont` dans le dossier, réglages visibles avec « From Abel.ttf ».
  - `an_imported_asciifont_lands_in_yours_too`.
  - `while_it_converts_its_row_waits_at_the_top_of_yours_and_apply_is_greyed`.
  - `a_changed_size_converts_again_half_a_second_after_the_last_change` : harnais au pas de 1/60 s ; trois changements de Size espacés de 0,2 s ; aucune conversion avant 0,5 s après le dernier ; une seule ensuite ; le fichier `Abel.asciifont` est réécrit avec la nouvelle taille ; Apply grisé pendant l'attente.
  - `leaving_the_row_drops_the_waiting_settings_and_coming_back_shows_those_of_the_file`.
  - `cancel_during_an_import_writes_nothing_and_leaves_the_window_idle` (Review Focus).
  - `a_folder_that_cannot_be_written_keeps_the_font_shown_and_says_why` (Review Focus) : dossier remplacé par un fichier du même nom ; la police est montrée, Apply marche, le message contient l'erreur.
  - `apply_keeps_the_imported_font_in_one_undo_step_and_cancel_keeps_it_in_yours`.
  - En ligne (`web_fonts.rs`) : `an_imported_font_is_listed_in_yours_for_the_page_and_nothing_is_kept`.
- [ ] **Step 2: Lancer** : échecs attendus.
- [ ] **Step 3: Écrire** : `accept` appelle `incoming` ; la fin de lecture ou de conversion appelle `landed` ; les réglages (Cell largeur × hauteur, Size, Ink 1 à 255, valeurs `DragValue` et `Slider` actuelles, libellés `FontsText::{Cell, Size, Ink}`) dans la place réservée, `settle.changed(options, now)` à chaque image où elles diffèrent de `done` ou de la valeur en attente ; `settle.due(now)` lance la conversion ; `ctx.request_repaint_after` avec `settle.left(now)` ; à la fin, `Library::replace` (ou la copie en mémoire) puis aperçu. `UpdatePreview` et ses textes disparaissent.
- [ ] **Step 4: `steady.rs`** : `converting_a_font_moves_nothing_in_the_font_panel` couvre aussi l'apparition des réglages et de la ligne provisoire ; `a_changed_cell_size_moves_nothing_in_the_font_panel` suit le nouveau parcours.
- [ ] **Step 5: Lancer** `cargo test -p asciitect_app` : PASS.
- [ ] **Step 6: Commit** `feat(fonts): an imported font is kept at once and its settings apply live`.

### Task 5: Le panneau à la place de la colonne de droite

**Files:**
- Modify: `crates/asciitect_app/src/layout.rs`, `crates/asciitect_app/src/fonts/mod.rs`, `crates/asciitect_app/src/workshop/layout.rs` (ne dépend plus de `PANEL_RIGHT` : sa largeur de colonne garde sa valeur actuelle, 478, par une constante à lui), `crates/asciitect_app/src/app.rs` si `show` change de signature
- Tests: `crates/asciitect_app/tests/ui/typographer.rs`, `steady.rs`, `layout.rs` ; unitaires de `fonts/mod.rs` 2030-2124 (ajustement et recouvrement)

**Interfaces:**
- Produces :
  - `pub struct FontPlace(pub Rect)` gardé dans `Panels` (ou `FontPanel::place: Rect`), posé par `layout::show` à chaque image : gauche = bord gauche de la réponse de `Panel::right("glyphs")`, droite = bord droit de l'écran, haut = bas de la réponse de `Panel::top("top_bar")`, bas = haut de la réponse de `Panel::bottom("status_bar")`.
  - Panneau ouvert : la colonne `glyphs` garde sa taille (le dessin ne bouge pas) mais ne dessine rien ; `FontPanel::show` dessine un `egui::Modal` dont l'aire est fixée en `place.min`, de taille exacte `place.size()`, fond sans assombrissement (comme aujourd'hui).
  - `editor.overlay_left = Some(place.left())` à l'ouverture (`open` reçoit la place, ou la lit) et à chaque image ; `None` à la fermeture ; `overlay_right` n'est plus touché par le panneau. `PANEL_RIGHT` disparaît de `fonts`.

- [ ] **Step 1: Tests qui échouent** :
  - `the_font_panel_lies_exactly_on_the_right_column_down_to_the_status_bar` à 880 x 560 et 1280 x 800 : rect du panneau = (gauche de la colonne avant ouverture, bas de la barre du haut) → (bord droit, haut de la barre d'état), à 0,5 pt près.
  - `the_whole_drawing_is_shown_left_of_the_font_panel` (remplace la version « beside » qui lisait `overlay_right`) : à 880 x 560, le rect du dessin affiché est entièrement à gauche de `place.left()` et dans la zone du canevas.
  - `opening_the_font_panel_moves_neither_the_tools_nor_the_colors_nor_the_canvas` (`steady.rs`).
  - `nothing_of_the_typographer_column_can_be_clicked_under_the_panel`.
  - Les unitaires d'ajustement (2030-2124) relus avec `overlay_left`.
- [ ] **Step 2: Lancer** : échecs attendus.
- [ ] **Step 3: Écrire** la place dans `layout::show`, l'aire du modal, `overlay_left`, la constante propre à l'atelier.
- [ ] **Step 4: Lancer** `cargo test -p asciitect_app` : PASS.
- [ ] **Step 5: Commit** `feat(fonts): the font panel takes the place of the right column`.

### Task 6: Ranger au clic droit (renommer, exporter, supprimer, garder)

**Files:**
- Modify: `crates/asciitect_app/src/fonts/mod.rs`, `crates/asciitect_app/src/app/desktop.rs`, `crates/asciitect_app/src/app/online.rs`, `crates/asciitect_text/src/{keys,en}/fonts.rs` si une clé manque
- Tests: unitaires de `mod.rs` ; `crates/asciitect_app/tests/ui/{typographer,font_library,files,web_fonts,steady}.rs`

**Interfaces:**
- Consumes : `Library::{rename, delete, keep}` (tâche 1), `Row`, `Kept` (tâche 3).
- Produces :
  - `pub enum Request { Open, Export { font: Font, name: String } }` : `name` = nom de la police ; pour `Row::Drawing`, `name` = `editor.name()` et `font` = `editor.session.drawing_font().clone()` (après `finish_glyph_stroke`). Desktop : `Purpose::SaveFont` porte la police et le nom proposé ; `write_font(path, &font)` garde son refus d'écrire sur le projet ouvert. En ligne : téléchargement de `file_name(name, FONT_EXTENSION)`.
  - Renommage en place, sur le modèle de `animation/grid.rs` (`open_rename`, `commit_rename`, `name_field`) : `struct Renaming { row: usize, text: String }` ; double-clic sur une ligne de « Yours », F2 sur la ligne montrée, ou menu « Rename » ; Entrée garde (`Library::rename`, ou nom en mémoire en ligne), Échap ou clic ailleurs annule ; refus = champ ouvert et message. Le champ a la hauteur de la ligne.
  - Confirmation de suppression : `struct Deleting { row: usize }` qui montre `FontsText::ConfirmDelete { name }` avec `FontsText::Delete` et `CommonText::Cancel` dans le panneau, à la place de la zone de message et des boutons (même hauteur réservée, rien ne bouge).
  - Menus (`response.context_menu`, entrées grisées comme `layer_menu`) : « Yours » desktop = Rename (F2), Export .asciifont…, Delete ; « Yours » en ligne = Export .asciifont…, Remove from list ; « Document font » = Keep in my fonts (desktop avec dossier seulement), Export .asciifont… ; fournies = aucun menu.
  - « Keep in my fonts » : `Library::keep(DefaultFontName, drawing_font)` puis renommage ouvert sur la ligne créée (montrée).

- [ ] **Step 1: Tests qui échouent** :
  - `rename_from_the_menu_from_a_double_click_and_from_f2` ; `enter_keeps_the_name_escape_drops_it` ; `a_refused_name_keeps_the_field_open_and_says_why` ; `renaming_the_font_shown_keeps_it_shown_under_its_new_name` (Review Focus).
  - `delete_asks_first_then_removes_the_file` ; `deleting_the_font_shown_shows_the_document_font` (Review Focus) ; `cancel_in_the_question_deletes_nothing`.
  - `keep_in_my_fonts_saves_the_drawing_font_as_my_font_and_opens_its_name` (desktop) ; absent sans dossier et en ligne.
  - `export_from_a_kept_row_writes_that_font_not_the_drawings` ; `export_from_document_font_writes_the_drawings_own_font_even_while_another_is_tried` (reprend le test web existant du même sens) ; `a_font_is_never_exported_over_the_open_project_under_another_name` garde son sens.
  - `built_in_rows_have_no_menu`.
  - En ligne : `remove_from_list_drops_the_row_for_the_page`.
  - `steady.rs` : `opening_a_rename_or_the_delete_question_moves_nothing_in_the_font_panel`.
- [ ] **Step 2: Lancer** : échecs attendus.
- [ ] **Step 3: Écrire** menus, renommage, confirmation, `Request::Export { .. }` et ses deux chemins.
- [ ] **Step 4: Lancer** `cargo test -p asciitect_app` : PASS.
- [ ] **Step 5: Commit** `feat(fonts): rename, export, delete and keep from a right click`.

### Task 7: Banc Edge et vérification complète

**Files:**
- Modify: `packaging/web-bench/files.mjs` (carte des arrêts de tabulation `fonts` : « Import… », Apply, Cancel ; commentaire à jour ; `FONTS_BUTTON` ne bouge pas, le bouton reste au même endroit ; scénarios 829 et 972 sur les nouveaux libellés), `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md` (État : lot fait), ce plan (État en bas)

- [ ] **Step 1:** Adapter le banc ; lancer `.\verify.ps1` (il construit la version en ligne et passe le banc Edge). Attendu : `PASS`.
- [ ] **Step 2:** Si un contrôle échoue, corriger (test d'abord) et relancer jusqu'à `PASS`.
- [ ] **Step 3:** Noter dans l'État : nombre de tests, taille du wasm et marge sous 12 Mio, textes visibles ajoutés, liste « à regarder à l'œil » (panneau à 880 x 560 puis plus grand, import de Consolas et réglage de Size, renommage, suppression, version en ligne dans Edge).
- [ ] **Step 4: Commit** `docs: font panel redesign done`.

## État

2026-10-28 : lot fait, relu tâche par tâche puis en entier, `verify.ps1` PASS sur la branche à
jour de `main` (2 562 tests au passage précédent, 0 échec, banc Edge compris), wasm 8 298 421
octets (marge 4 284 491 sous 12 Mio). Fusionné dans `main` en avance rapide, pas poussé.

Ce qui change pour l'utilisateur : le panneau « Fonts… » s'ouvre à droite, à la place de la
colonne Typographer, et le dessin reste entier à sa gauche ; une liste en trois parties (This
drawing, Built-in, Yours), chaque police écrite avec elle-même ; « Import… », « Apply »,
« Cancel » toujours visibles ; une police importée entre d'office dans « Yours » ; ses réglages
(case, taille, encre) s'appliquent seuls une demi-seconde après le dernier changement ; clic droit
pour renommer (ou F2, double-clic), exporter, supprimer (avec question), garder la police du
dessin (« Keep in my fonts »).

Décisions prises en cours de route (à revoir si besoin) :
- Au moins **5** lignes de police entières à 880x560 (6 mesurées), au lieu de 7 estimées dans
  la spec : la liste défile.
- Un nom trop large est d'abord dessiné plus petit (moins de pixels d'écran par pixel de police),
  puis coupé avec « … ».
- Les flèches sautent une police illisible de « Yours ».
- La liste défile jusqu'à une police qu'on importe.
- En ligne : double-clic ou F2 renomment en mémoire ; « Remove from list » ne pose pas de
  question.
- Échap répond « non » à la question de suppression au lieu de fermer le panneau.
- Le résumé d'une ligne s'écrit à l'anglaise : « 8×16 · 2,511 ».

À regarder à l'œil sur le PC :
- Le panneau à 880x560, puis fenêtre agrandie, puis à 125 et 150 % d'affichage.
- Importer `test-asciitect\polices\consola.ttf`, changer Size et voir le dessin suivre sans
  bouton ; Apply, puis Ctrl+Z.
- Renommer (clic droit, F2, double-clic), supprimer, « Keep in my fonts » après avoir retouché un
  glyphe.
- La version en ligne dans Edge : Import…, Export depuis le clic droit.
