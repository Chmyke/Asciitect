# Conversion d'image, morceau 1 : le calque de référence — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** une image se pose sous le dessin pour être décalquée. On l'importe d'un fichier PNG, JPEG
ou GIF, ou on la colle depuis le presse-papiers. On règle son opacité, on la cache d'une touche, et
un outil la déplace et l'agrandit à la souris. Elle est rangée dans le fichier `.asciitect` et ne
sort jamais à l'export. Tout geste sur elle s'annule en un pas.

**Architecture :**
- `asciitect_core` porte le modèle : `Picture` (pixels RGBA et leur forme PNG, opaque pour le cœur),
  `Placement` (position, largeur, opacité, visibilité, en pixels du dessin rendu) et `Reference`.
  `Document::reference()` la donne. Deux opérations annulables la changent : `Op::SetReference`
  (importer, remplacer, retirer) et `Op::PlaceReference` (tout le reste). `Session` expose des
  commandes en un pas, un geste qui groupe un glissement, et l'outil `Tool::Reference`.
- `asciitect_render` ne change pas : la référence n'y entre jamais. C'est ce qui garantit qu'aucun
  export ne la contient.
- `asciitect_io` décode les images (PNG, JPEG par zune-jpeg, GIF), réduit celles qui dépassent les
  limites, encode le PNG rangé, et lit et écrit le format 3 du fichier. Il fournit aussi le base64,
  écrit à la main.
- `asciitect_app` peint la référence entre le fond du canevas et les cases. Il route les gestes de
  l'outil en pixels du dessin, et ajoute un bouton « Reference » dans la barre du haut, avec sa
  fenêtre. Sur le web, il ajoute un type de fichier et un écouteur de collage.

**Outils :** Rust 1.98, egui/eframe 0.36.2, egui_kittest 0.36.2, Node 22+, Microsoft Edge,
Windows PowerShell 5.1. Aucun paquet nouveau dans `Cargo.lock` : zune-jpeg 0.5.15 (et zune-core
0.5.3 s'il faut le nommer) et arboard 3.6.1 y sont déjà.

**Spec :** `docs/superpowers/specs/2026-10-17-conversion-image-design.md`, parties 1 à 4 et 6 à 7.
La partie 4 est celle de ce morceau. Recherche : `research_notes/Conversion image vers ASCII/recherche.md`,
partie 6 et 9.4.

**Branche :** `conversion-image`, worktree
`C:\Users\micka\Desktop\Asciitect\.claude\worktrees\conversion-image`, partie de `main` `8fea773`.
- Ne jamais toucher au dépôt principal `C:\Users\micka\Desktop\Asciitect` : d'autres sessions y
  travaillent.
- Ne jamais pousser, ne rien fusionner.
- D'autres lots changent les mêmes crates en parallèle : lot A (`core`, `io/project.rs`,
  `render`), lot B (`app`), lot 7 a morceau 3 (`session/selection.rs`, `shortcuts.rs`). Garder
  le neuf dans des fichiers neufs et les retouches des fichiers existants au plus petit.

Aucune sonde n'a été faite en écrivant ce plan. Les signatures existantes viennent de la lecture
du code sur `8fea773`. Si une signature s'avère fausse, garder l'intention de la tâche, adapter
le minimum, et le noter dans « État ».

## Global Constraints

- **Limites d'une image** (constantes publiques de `asciitect_io::picture`) :
  - `MAX_PICTURE_SIDE: u32 = 8192` ;
  - `MAX_PICTURE_PIXELS: u64 = 16_777_216` ;
  - `MAX_PICTURE_PNG_BYTES: usize = 16 * 1024 * 1024`, cohérent avec la limite des polices
    importées (`import_font::MAX_IMPORT_BYTES`) ;
  - un fichier image importé fait au plus `MAX_IMAGE_FILE_BYTES: usize = 64 * 1024 * 1024`
    (comme `MAX_FILE_BYTES` du navigateur).
- **Image trop grande** : réduite à l'import, proportions gardées, jusqu'à tenir dans les trois
  limites (côté, pixels, PNG rangé). La réduction est annoncée par un message. Un fichier
  `.asciitect` dont la référence dépasse une limite est refusé à la lecture, avec la ligne fautive.
- **Placement** : en pixels du dessin rendu (`CellGeometry::image_size`), ancré là, donc inchangé
  quand le pas passe de natif à carré (spec 4). À l'import : ajustée au dessin, proportions
  gardées, centrée (`Placement::fit`), **opacité 50 %**, visible. Largeur de 1 à
  `MAX_REFERENCE_WIDTH: u32 = 65_536` pixels ; position bornée à ±`MAX_REFERENCE_OFFSET: i32 =
  1 << 20`. La hauteur affichée se déduit : `max(1, (width × picture_h + picture_w / 2) /
  picture_w)`, en entiers sur `u64`.
- **Annulation** : importer, remplacer, retirer, basculer la visibilité, un glissement entier de
  l'outil, un glissement entier du curseur d'opacité : chacun est **un** pas. Un placement
  inchangé n'enregistre rien.
- **Fichier, format 3** : écrit **seulement** pour un dessin qui a une référence. Sans référence,
  les formats 1 et 2 restent octet pour octet. Le format 3 porte toujours la ligne `cells native`
  ou `cells square` (comme le format 2), puis, après la dernière ligne `cel` :
  ```
  reference <x> <y> <width> <opacity> visible|hidden
  png <nombre d'octets du PNG>
    <base64 standard avec remplissage `=`, 1024 caractères par ligne, la dernière plus courte>
  ```
  Le PNG rangé est RGBA 8 bits, non entrelacé, écrit par `asciitect_io` ; la lecture n'accepte que
  celui-là (« the reference image must be an 8-bit RGBA PNG »). Format 4 et plus : « this project
  file needs a newer version of Asciitect (format N) ».
- **Export** : aucune image exportée (PNG, GIF, TXT, police) ni aucun rendu de `asciitect_render`
  ne voit la référence.
- **Textes exacts** (interface en anglais) :
  - bouton de la barre du haut, infobulle : `Reference image` ;
  - fenêtre : `Import image…`, `Paste image`, `Opacity`, `Visible`, `Remove reference` ;
  - outil : nom `Reference`, action `Reference tool` (touche **P**) ;
  - action `Show or hide the reference` (touche **H**) ;
  - messages : `This file is not a PNG, JPEG or GIF image.` ; `The image could not be read: {détail}` ;
    `The clipboard holds no image.` ; `Press Ctrl+V to paste the image.` (web) ;
    `The image was reduced to {w} × {h} to fit in the drawing file.` ;
    `Importing image…` (pendant le travail).
- **Touches** : P et H sont libres sur `8fea773`. Le lot 7 a morceau 3 prend Maj+H, Maj+V, Maj+R,
  Maj+L et vérifie que R seul ne fait rien : ne pas prendre R.
- Code et commentaires en anglais, dans le style des fichiers voisins (`//! ROLE:`, `WHY:`,
  phrases complètes). Documentation en français.
- Cargo jamais depuis Git Bash. Depuis l'outil PowerShell : `cargo test -p <crate> <filtre>`.
  Vérification complète :
  `cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\micka\Desktop\Asciitect\.claude\worktrees\conversion-image\verify.ps1 > %TEMP%\asciitect-verify.txt 2>&1"`
  puis lire la fin du fichier (`PASS`).
- Un commit par tâche, message en anglais terminé par
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. `cargo fmt --all` et
  `cargo clippy --workspace --all-targets -- -D warnings` propres à chaque commit. Pas de
  `git stash` nu.

## Review Focus

1. **Une photo de téléphone en portrait arrive couchée** : le JPEG porte une orientation EXIF que
   zune-jpeg n'applique pas. Tâche 4 : l'orientation 6 (et 3, 8) est appliquée ; test sur une
   image témoin.
2. **Un GIF dont la première image ne couvre pas tout l'écran logique**, ou qui a de la
   transparence : la référence garde la taille de l'écran logique, transparente hors de l'image.
   Tâche 4.
3. **Un PNG en niveaux de gris, à palette, 16 bits ou entrelacé** : tous deviennent du RGBA 8
   bits. Tâche 4.
4. **Une référence étirée ou poussée très loin** : aucune addition ne déborde, la texture
   affichée ne dépasse pas `max_texture_side`. Tâches 1 et 5.
5. **Annuler l'import pendant que l'outil Reference est actif ou qu'un glissement est en cours** :
   l'outil ne fait plus rien, rien ne panique, le glissement est abandonné. Tâches 2 et 5.

---

### Tâche 1 : le modèle de la référence dans le cœur

**Files:**
- Create: `crates/asciitect_core/src/reference.rs`
- Modify: `crates/asciitect_core/src/document.rs` (champ `reference: Option<Reference>`,
  accesseur, `with_reference`, `validate`)
- Modify: `crates/asciitect_core/src/op.rs` (deux variantes, `apply_owned`, `retained_bytes`)
- Modify: `crates/asciitect_core/src/lib.rs` (exports)
- Test: `crates/asciitect_core/src/reference.rs` (module `tests`) et
  `crates/asciitect_core/tests/reference.rs`

**Interfaces:**
- Produces (dans `asciitect_core`) :
  ```rust
  pub const MAX_REFERENCE_WIDTH: u32 = 65_536;
  pub const MAX_REFERENCE_OFFSET: i32 = 1 << 20;
  /// Straight-alpha sRGB pixels, row-major, and the PNG they were read from or written to.
  #[derive(Clone, Debug, PartialEq, Eq)]
  pub struct Picture { /* width, height, rgba: Arc<[u8]>, png: Arc<[u8]> */ }
  impl Picture {
      /// `rgba.len() == width * height * 4`, both sides at least 1; `png` is opaque here.
      pub fn new(width: u32, height: u32, rgba: Arc<[u8]>, png: Arc<[u8]>) -> Result<Self, DocError>;
      pub fn width(&self) -> u32; pub fn height(&self) -> u32;
      pub fn rgba(&self) -> &Arc<[u8]>; pub fn png(&self) -> &Arc<[u8]>;
      /// Whether both hold the very same pixel buffer (texture caches).
      pub fn same_pixels(&self, other: &Self) -> bool;
  }
  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  pub struct Placement { pub x: i32, pub y: i32, pub width: u32, pub opacity: u8, pub visible: bool }
  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  pub enum Corner { TopLeft, TopRight, BottomLeft, BottomRight }
  #[derive(Clone, Debug, PartialEq, Eq)]
  pub struct Reference { pub picture: Picture, pub placement: Placement }
  impl Reference {
      /// Fitted into a drawing of `drawing_w` by `drawing_h` pixels, centered, at 50 %, visible.
      pub fn fitted(picture: Picture, drawing_w: u32, drawing_h: u32) -> Self;
      pub fn height(&self) -> u32;
      /// x, y, width, height in drawing pixels.
      pub fn rect(&self) -> (i32, i32, u32, u32);
      pub fn moved(&self, dx: i32, dy: i32) -> Placement;
      /// The corner opposite `corner` stays put; the size follows `to` keeping proportions.
      pub fn scaled(&self, corner: Corner, to: (i32, i32)) -> Placement;
  }
  // Document
  pub fn reference(&self) -> Option<&Reference>;
  pub fn with_reference(self, reference: Option<Reference>) -> Result<Self, DocError>;
  // Op
  Op::SetReference { reference: Option<Reference> }
  Op::PlaceReference { placement: Placement }
  ```

- [ ] **Step 1 : écrire les tests qui échouent**
  - `the_fit_of_a_picture_is_centered_and_keeps_its_proportions` : une image 400×200 dans un
    dessin 160×160 → `rect() == (0, 40, 160, 80)`, opacité 50, visible. Une image 100×300 dans
    160×160 → `(53, 0, 53, 159)` : la largeur `160×100/300` arrondie au plus proche, la hauteur
    déduite de la largeur par la règle des Global Constraints, x et y centrés par division
    entière.
  - `scaling_from_a_corner_keeps_the_opposite_corner_and_the_proportions` : référence 200×100 en
    (10, 20) ; `scaled(BottomRight, (110, 70))` → largeur 100, hauteur 50, x = 10, y = 20 ;
    `scaled(TopLeft, (110, 70))` → coin bas-droit resté en (210, 120), largeur 100.
    La largeur suit la plus grande des deux demandes (`dx` et `dy × w / h`), au moins 1.
  - `a_reference_stays_within_its_bounds` : `moved(i32::MAX, i32::MIN)` donne x et y bornés à
    ±`MAX_REFERENCE_OFFSET` ; `scaled` vers `(i32::MAX, i32::MAX)` donne une largeur ≤
    `MAX_REFERENCE_WIDTH`. Aucune panique en debug (débordements).
  - `a_picture_refuses_pixels_that_do_not_match_its_size` : `Picture::new(2, 2, 15 octets, ..)`
    → `Err`.
  - `tests/reference.rs`, `a_reference_is_set_placed_and_removed_and_each_is_undone_exactly` :
    `apply` de `SetReference(Some)`, `PlaceReference`, `SetReference(None)` puis des trois
    inverses redonne le document de départ (`==`).
  - `a_reference_is_never_part_of_a_flattened_frame` : `flatten(0)` du même dessin avec et sans
    référence est égal.
  - `placing_the_reference_holds_no_picture_in_the_history` :
    `Op::PlaceReference{..}.retained_bytes() == 0` et `Op::SetReference(Some(r))` compte
    `rgba.len() + png.len()`.
  - `a_document_with_an_invalid_placement_is_refused` : `with_reference` d'une opacité 101 ou
    d'une largeur 0 → `Err`.

- [ ] **Step 2 : lancer et voir échouer** — `cargo test -p asciitect_core reference` : erreurs de
  compilation (types absents).

- [ ] **Step 3 : écrire `reference.rs`, le champ du document et les deux opérations**
  - Calculs en `i64`/`u64` puis bornés ; aucun flottant (règle du cœur, `docs/sante/architecture.md`).
  - `Op::PlaceReference` sans référence → `OpError::NoSuchCel` n'est pas juste : ajouter
    `OpError::NoReference`. Placement invalide (opacité > 100, largeur 0 ou >
    `MAX_REFERENCE_WIDTH`, position hors bornes) → `OpError::OutOfBounds`.
  - `Applied::dirty` vaut `Dirty::None` : la référence n'est dans aucun rendu de cases.
    `changed` vaut `previous != new`.
  - `Document::validate` vérifie la même chose que `with_reference`.

- [ ] **Step 4 : lancer et voir passer** — `cargo test -p asciitect_core` : tout passe.

- [ ] **Step 5 : commit** — `feat(core): a drawing can hold one reference picture, placed and changed by undoable edits`

---

### Tâche 2 : les commandes de la session et l'outil Reference

**Files:**
- Create: `crates/asciitect_core/src/session/reference.rs`
- Modify: `crates/asciitect_core/src/session.rs` (`Tool::Reference`, `Gesture::Reference`,
  `undo`/`redo` abandonnent un glissement de référence ouvert, `set_right_tool` refuse
  `Reference`, les gestes de cases ignorent cet outil)
- Modify: `crates/asciitect_core/tests/model.rs` (opérations aléatoires, liste `ONE_STEP`)
- Modify (compilation seulement, le comportement vient en tâche 5) :
  `crates/asciitect_app/src/canvas_overlay.rs` (`tool_name`), `crates/asciitect_app/src/preferences.rs`
  (`tool_name`/`tool_of` : `Reference` n'est jamais un outil du clic droit)
- Test: `crates/asciitect_core/src/session/reference.rs` (module `tests`)

**Interfaces:**
- Consumes: tâche 1.
- Produces (sur `Session`) :
  ```rust
  pub fn reference(&self) -> Option<&Reference>;
  /// Replaces any reference with `picture`, fitted to the drawing; one undo step.
  pub fn set_reference(&mut self, picture: Picture);
  pub fn remove_reference(&mut self);              // one step; nothing without a reference
  pub fn toggle_reference(&mut self);              // one step; nothing without a reference
  pub fn begin_reference_gesture(&mut self);
  /// Inside a reference gesture, joins its step; outside, a step of its own. An unchanged
  /// placement records nothing.
  pub fn place_reference(&mut self, placement: Placement);
  pub fn end_reference_gesture(&mut self);
  pub fn reference_gesture(&self) -> bool;
  ```
  `Tool::Reference` : « Moves or scales the reference picture; writes no cell. »

- [ ] **Step 1 : écrire les tests qui échouent**
  - `setting_a_reference_is_one_undo_step_and_fits_it` : sur un dessin 20×10 en police 8×16
    (pixels 160×160), `set_reference(image 400×200)` → `rect() == (0, 40, 160, 80)` ; `undo` →
    pas de référence ; `redo` → la même.
  - `a_whole_reference_drag_is_one_undo_step` : `begin_reference_gesture`, trois
    `place_reference`, `end_reference_gesture` → un seul `undo` rend le placement de départ.
  - `an_unchanged_placement_records_nothing` : `place_reference(placement actuel)` →
    `can_undo()` inchangé et `revision()` inchangée.
  - `toggling_the_reference_is_one_undo_step` et `removing_the_reference_is_one_undo_step`.
  - `the_reference_tool_writes_no_cell` : `set_tool(Tool::Reference)`, `pointer_down_by`,
    `pointer_drag`, `pointer_up_by` → document inchangé, `can_undo()` faux.
  - `the_right_button_cannot_take_the_reference_tool` : `set_right_tool(Tool::Reference)` ne
    change pas l'outil droit.
  - `an_undo_during_a_reference_drag_ends_the_drag_first` : glissement ouvert,
    `undo` → le glissement est clos (`reference_gesture()` faux) et son pas annulé ; un
    `place_reference` suivant ne panique pas.
  - `model.rs` : ajouter aux sessions aléatoires `set_reference` (petite image), `place_reference`
    (avec et sans geste), `toggle_reference`, `remove_reference` ; ajouter `set_reference`,
    `toggle_reference`, `remove_reference` à `ONE_STEP`. Les deux tests existants
    (`random_sessions_keep_the_document_valid_and_undo_everything_exactly`,
    `a_one_step_action_is_undone_alone_whatever_gesture_is_open`) doivent passer.

- [ ] **Step 2 : lancer et voir échouer** — `cargo test -p asciitect_core reference model` :
  échecs de compilation.

- [ ] **Step 3 : écrire `session/reference.rs` et les retouches de `session.rs`**
  - Même schéma que `Gesture::Durations` : `Gesture::Reference` groupe ses `PlaceReference` en un
    pas ; `one_step`, `commit` et `record` restent les seules portes de l'historique.
  - `set_reference` passe par `one_step` et `record(Op::SetReference{..})`, avec
    `Reference::fitted(picture, w, h)` où `(w, h) = doc.geometry().image_size(cols, rows)`
    (convertis en `u32`, le canevas tenant dans `MAX_CANVAS × MAX_CELL_SIZE`).
  - Dans les `match` de l'application qui ne compilent plus, `Tool::Reference` prend le nom
    `"Reference"` ; `preferences::tool_of("reference")` rend `None`.

- [ ] **Step 4 : lancer et voir passer** — `cargo test -p asciitect_core` puis
  `cargo test -p asciitect_app --lib` : tout passe.

- [ ] **Step 5 : commit** — `feat(core): the session places, hides and removes the reference, one undo step each`

---

### Tâche 3 : le base64, le PNG rangé et le format 3

**Files:**
- Create: `crates/asciitect_io/src/base64.rs`
- Create: `crates/asciitect_io/src/picture.rs` (limites, `encode_png`, `decode_stored_png`, `reduced`)
- Modify: `crates/asciitect_io/src/project.rs` (écriture du format 3, lecture avec une étape
  `Stage::Reference`, `newest` passe à 3, le test qui refusait le format 3 refuse le format 4)
- Modify: `crates/asciitect_io/src/reading.rs` (tests au pas à pas)
- Modify: `crates/asciitect_io/src/lib.rs` (exports)
- Test: dans ces fichiers, et `crates/asciitect_io/tests/reference_export.rs`

**Interfaces:**
- Consumes: tâche 1 (`Picture`, `Reference`, `Placement`, `Document::with_reference`).
- Produces (dans `asciitect_io`) :
  ```rust
  pub mod base64 { pub fn encode(bytes: &[u8]) -> String; pub fn decode(text: &str) -> Option<Vec<u8>>; }
  pub const MAX_PICTURE_SIDE: u32; pub const MAX_PICTURE_PIXELS: u64; pub const MAX_PICTURE_PNG_BYTES: usize;
  /// Encodes straight RGBA as the 8-bit RGBA, non-interlaced PNG a project stores.
  pub fn picture_from_rgba(width: u32, height: u32, rgba: Vec<u8>) -> Result<Picture, ImageError>;
  /// The same picture at most `max_side` wide and high and `max_pixels` in all, by area
  /// averaging in straight alpha; the picture itself when it already fits.
  pub fn reduced_rgba(width: u32, height: u32, rgba: &[u8], max_side: u32, max_pixels: u64) -> (u32, u32, Vec<u8>);
  #[derive(Debug, Clone, PartialEq, Eq)]
  pub enum ImageError { NotAnImage, Unreadable(String), TooLarge }
  impl std::fmt::Display for ImageError  // les messages exacts des Global Constraints
  ```

- [ ] **Step 1 : écrire les tests qui échouent**
  - `base64.rs` : `encodes_the_rfc_4648_examples` (« », « f », « fo », « foo », « foob »,
    « fooba », « foobar » → `""`, `"Zg=="`, `"Zm8="`, `"Zm9v"`, `"Zm9vYg=="`, `"Zm9vYmE="`,
    `"Zm9vYmFy"`) ; `decodes_what_it_encodes` sur 0 à 300 octets pseudo-aléatoires ;
    `refuses_a_bad_character_or_length` (`"Zm9"`, `"Zm9v!"` → `None`).
  - `picture.rs` : `a_picture_round_trips_through_its_png` ; `a_reduced_picture_fits_and_keeps_its_proportions`
    (10 000×2 000 → côté ≤ 8192, proportions à un pixel près ; 5 000×5 000 → pixels ≤
    16 777 216) ; `averaging_a_uniform_picture_keeps_its_color`.
  - `project.rs` :
    - `a_drawing_with_a_reference_is_written_in_format_3` : texte attendu exact pour un dessin 1×1
      et une image 1×1 (ligne `asciitect 3`, `cells native`, puis après la cel :
      `reference 3 -4 7 50 visible`, `png N`, une ligne base64) ;
    - `a_reference_reads_back_identical` en natif et en carré (`read_project(write_project(d)) == d`) ;
    - `a_drawing_without_a_reference_is_written_as_before` : les tests existants
      `a_native_drawing_is_written_as_before` et `a_square_drawing_is_written_in_format_2` passent
      sans changement ;
    - `format_3_needs_its_reference` (format 3 sans bloc → erreur à la bonne ligne) ;
    - `rejects_bad_files_with_the_line_number` : le cas « format 3 » devient « format 4 » ;
    - `a_reference_that_is_not_an_rgba_png_is_refused` (un PNG gris 8 bits) ;
    - `a_reference_larger_than_the_limit_is_refused_before_reading_it` (`png 16777217`).
  - `reading.rs` : `a_drawing_with_a_reference_read_step_by_step_is_the_same_drawing` (coupé
    après chaque octet, sur une image 40×30) et une version à 512 Kio par pas sur une image de
    1 024×1 024 bruitée : aucun pas ne lit plus de `STEP_BYTES` de texte ni ne décode plus de
    `PNG_ROWS_PER_STEP` lignes de pixels.
  - `tests/reference_export.rs`, `a_reference_never_reaches_an_export` : `export_png`,
    `export_gif` et `export_text` d'un dessin avec référence égalent ceux du même dessin sans.

- [ ] **Step 2 : lancer et voir échouer** — `cargo test -p asciitect_io base64 picture project reading reference_export`.

- [ ] **Step 3 : écrire `base64.rs`, `picture.rs` et le bloc du fichier**
  - Base64 : alphabet standard, remplissage `=`, aucune dépendance.
  - `ImageError` : `NotAnImage` → `This file is not a PNG, JPEG or GIF image.` ;
    `Unreadable(d)` → `The image could not be read: {d}` ; `TooLarge` sert à la lecture d'un
    projet (`the reference image is larger than 16 MiB`).
  - Lecture au pas à pas : les lignes base64 se lisent comme les autres lignes, par tranches de
    `STEP_BYTES` ; le PNG se décode ensuite ligne par ligne (`png::Reader::next_row`), au plus
    `PNG_ROWS_PER_STEP` lignes par pas, nombre choisi pour qu'un pas coûte au plus `STEP_BYTES ×
    UNITS_PER_BYTE` unités. Le coût d'un pas reste compté en unités, comme le reste du lecteur.
  - Écriture : `format!` de la ligne `reference`, puis `png {len}`, puis le base64 coupé à 1024
    caractères, chaque ligne précédée de deux espaces. Le PNG écrit est `picture.png()` tel quel
    (aucun réencodage à l'enregistrement ni à la copie de secours).

- [ ] **Step 4 : lancer et voir passer** — `cargo test -p asciitect_io` puis
  `cargo test -p asciitect_cli` : tout passe, `bench_fixtures` compris.

- [ ] **Step 5 : commit** — `feat(io): a drawing with a reference is written in format 3, its picture as a base64 PNG`

---

### Tâche 4 : importer une image (PNG, JPEG, GIF)

**Files:**
- Create: `crates/asciitect_io/src/image_import.rs`
- Create: `crates/asciitect_io/tests/data/` : `orient6.jpg` (16×8 avant rotation, coin haut-gauche
  rouge pur, le reste blanc, orientation EXIF 6), `plain.jpg` (même image sans EXIF), produits par
  un script `crates/asciitect_io/tests/data/make_jpegs.py` (Python + Pillow, lancé une fois, son
  résultat commité)
- Modify: `crates/asciitect_io/Cargo.toml` (`zune-jpeg = "0.5.15"`, et `zune-core = "0.5.3"` si
  ses types ne sont pas réexportés)
- Modify: `Cargo.lock` (seulement la liste des dépendances de `asciitect_io`)
- Modify: `packaging/THIRD-PARTY-NOTICES.txt` (régénéré par `scripts/notices.ps1`)
- Modify: `crates/asciitect_io/src/lib.rs`
- Test: `crates/asciitect_io/tests/image_import.rs`

**Interfaces:**
- Consumes: tâche 3 (`picture_from_rgba`, `reduced_rgba`, `ImageError`, limites).
- Produces :
  ```rust
  pub const MAX_IMAGE_FILE_BYTES: usize = 64 * 1024 * 1024;
  pub struct Imported { pub picture: Picture, /** Size before reduction, if any. */ pub reduced_from: Option<(u32, u32)> }
  /// Reads a PNG, JPEG or GIF (its first image) into a picture that fits the limits.
  pub fn import_picture(bytes: &[u8]) -> Result<Imported, ImageError>;
  ```
  Reconnaissance par les premiers octets (`\x89PNG`, `\xFF\xD8\xFF`, `GIF87a`/`GIF89a`), jamais
  par l'extension.

- [ ] **Step 1 : écrire les tests qui échouent** (`tests/image_import.rs`)
  - `a_png_of_every_kind_becomes_rgba` : PNG écrits dans le test avec `png::Encoder` en gris 8
    bits, gris + alpha, palette avec `tRNS`, RGB 16 bits et entrelacé (Adam7) → mêmes pixels
    RGBA 8 bits attendus.
  - `a_jpeg_is_read` : `plain.jpg` → 16×8, coin haut-gauche à moins de 24 du rouge pur par
    composante, alpha 255 partout.
  - `a_jpeg_is_turned_as_its_exif_says` : `orient6.jpg` → 8×16, et le pixel rouge est en haut à
    droite (rotation de 90° dans le sens horaire).
  - `a_gif_gives_its_first_image_on_its_logical_screen` : GIF écrit dans le test avec le crate
    `gif` (écran 4×3, première image 2×2 en (1, 1), un index transparent) → image 4×3, alpha 0
    hors de l'image et sur l'index transparent.
  - `an_image_too_large_is_reduced_and_says_so` : PNG 9 000×10 → `reduced_from == Some((9000, 10))`,
    largeur ≤ 8 192.
  - `a_file_that_is_no_image_is_refused` : `b"hello"` → `NotAnImage` ; un PNG tronqué →
    `Unreadable(_)`, message commençant par `The image could not be read: `.
  - `a_file_over_the_import_limit_is_refused_before_decoding` : `MAX_IMAGE_FILE_BYTES + 1` octets
    commençant par `\x89PNG` → `Unreadable` avec « larger than 64 MiB » sans allocation de pixels.

- [ ] **Step 2 : lancer et voir échouer** — `cargo test -p asciitect_io --test image_import`.

- [ ] **Step 3 : écrire `image_import.rs`**
  - PNG : `png::Decoder` avec `Transformations::EXPAND | Transformations::STRIP_16` et
    `Limits { bytes: MAX_PICTURE_PIXELS as usize * 4 * 2 }`, puis gris et gris+alpha vers RGBA.
  - JPEG : zune-jpeg 0.5.15, sortie `ColorSpace::RGBA`, `set_max_width`/`set_max_height` à
    65 535. Orientation : lire le segment APP1 `Exif`, en-tête TIFF (II ou MM), IFD0, étiquette
    `0x0112` ; appliquer les huit cas (miroir et rotations) sur le RGBA décodé. Une EXIF
    illisible est ignorée (orientation 1).
  - GIF : crate `gif` déjà présent (`ColorOutput::RGBA`, `MemoryLimit`), première image posée sur
    un écran logique transparent.
  - Puis `reduced_rgba(.., MAX_PICTURE_SIDE, MAX_PICTURE_PIXELS)`, `picture_from_rgba`, et tant
    que le PNG dépasse `MAX_PICTURE_PNG_BYTES`, nouvelle réduction de moitié du côté le plus
    long. `reduced_from` porte la taille d'origine dès qu'une réduction a eu lieu.
  - Dépendance : ajouter zune-jpeg, lancer
    `cargo tree -p asciitect_app -e normal --target wasm32-unknown-unknown` et
    `--target x86_64-pc-windows-msvc` et vérifier qu'aucun paquet absent de `Cargo.lock` avant
    la tâche n'apparaît ; régénérer les crédits avec `scripts/notices.ps1` (deux entrées
    attendues : zune-core, zune-jpeg).

- [ ] **Step 4 : lancer et voir passer** — `cargo test -p asciitect_io` ; puis
  `powershell -NoProfile -File scripts/notices.ps1 -Check` : OK.

- [ ] **Step 5 : commit** — `feat(io): PNG, JPEG and GIF pictures are imported, turned as their EXIF says and reduced to fit a drawing file`

---

### Tâche 5 : la référence à l'écran, la touche H et l'outil P

**Files:**
- Create: `crates/asciitect_app/src/reference.rs` (cache de texture, peinture, gestes de l'outil)
- Modify: `crates/asciitect_app/src/canvas.rs` (dans `paint`, peindre la référence entre le damier
  et la texture des cases ; dans `show`, router les gestes quand l'outil est `Reference`)
- Modify: `crates/asciitect_app/src/shortcuts.rs` (`Action::ReferenceTool` → P,
  `Action::ToggleReference` → H ; `ALL` passe de 26 à 28 ; `label` ; `tool`)
- Modify: `crates/asciitect_app/src/app.rs` (`App::edit` : `ToggleReference` →
  `session.toggle_reference()`)
- Modify: `crates/asciitect_app/src/tools.rs` (`TOOLS` passe à 9 : Reference en dernier),
  `crates/asciitect_app/src/icons.rs` (`Icon::Reference`, dessin au trait : un cadre avec une
  montagne et un soleil ; `Icon::ALL` + 1)
- Modify: `crates/asciitect_app/tests/ui/layout.rs` (constante `TOOLS`)
- Test: `crates/asciitect_app/src/reference.rs` (module `tests`), `crates/asciitect_app/tests/ui/reference.rs`
  (déclaré dans `tests/ui/main.rs`)

**Interfaces:**
- Consumes: tâches 1 et 2.
- Produces :
  ```rust
  // reference.rs (app)
  #[derive(Default)] pub struct ReferenceTexture { /* the picture it shows, its texture */ }
  impl ReferenceTexture {
      /// Paints the visible reference of `editor` under the cells; `image` is the screen rect
      /// of the whole drawing. Uploads the texture again only when the picture changes,
      /// reduced to `max_texture_side` when larger.
      pub fn paint(&mut self, ctx: &egui::Context, painter: &egui::Painter, image: Rect, editor: &Editor);
  }
  /// Follows a press, drag and release of the Reference tool over the canvas. Returns whether
  /// it used the pointer this frame.
  pub fn gestures(ui: &Ui, response: &Response, editor: &mut Editor, image: Rect) -> bool;
  /// The screen rect of the reference, and the handle under `pos`, if any.
  pub fn screen_rect(editor: &Editor, image: Rect) -> Option<Rect>;
  pub fn corner_at(rect: Rect, pos: Pos2) -> Option<Corner>;
  pub const HANDLE: f32 = 8.0; // points, side of a corner handle
  ```
  `Surface` gagne un champ `reference: ReferenceTexture`.

- [ ] **Step 1 : écrire les tests qui échouent**
  - `reference.rs` : `a_screen_point_maps_to_drawing_pixels_at_any_zoom` (zoom ¼, 1, 3 ; la
    conversion inverse de celle de `View::image_rect`) ; `a_handle_is_found_at_each_corner_and_nowhere_else`.
  - `tests/ui/reference.rs` (harnais `common::window_sized`) :
    - `the_reference_shows_under_empty_cells_and_not_under_filled_ones` : dessin dont la case
      (0, 0) a un fond et la case (1, 0) est vide, référence rouge pur à 100 % ; `window.render()`
      → pixel au centre de (1, 0) rouge, pixel au centre de (0, 0) de la couleur de son fond ;
    - `h_hides_and_shows_the_reference_as_one_undo_step` : H → caché, Ctrl+Z → visible ;
    - `dragging_with_the_reference_tool_moves_it_as_one_undo_step` : P, glisser du centre de la
      référence de 40 points à zoom 2 → `x` augmenté de 20 pixels ; Ctrl+Z → position d'origine ;
    - `dragging_a_corner_scales_it_keeping_proportions` : glisser la poignée bas-droite →
      largeur et hauteur changent dans le rapport de l'image ;
    - `the_reference_tool_does_nothing_without_a_reference` : P, glisser → `can_undo()` faux ;
    - `undoing_the_import_during_a_drag_cancels_the_drag` : glissement en cours, Ctrl+Z →
      aucune panique, référence absente.
  - `shortcuts.rs` : les tests existants (`the_table_is_in_the_order_of_the_actions`,
    `no_two_actions_share_a_key`, `every_tool_has_an_action`) couvrent les deux actions
    nouvelles.

- [ ] **Step 2 : lancer et voir échouer** — `cargo test -p asciitect_app --lib reference` puis
  `cargo test -p asciitect_app --test ui reference`.

- [ ] **Step 3 : écrire `reference.rs` et brancher le canevas**
  - Peinture : `painter.image(texture, rect, uv, Color32::from_white_alpha(opacity × 255 / 100))`,
    `rect` déduit de `image` par le rapport `image.width() / largeur du dessin en pixels`.
  - Outil : appui dans une poignée → `Corner` ; ailleurs dans le rectangle → déplacement ; hors
    du rectangle → rien. `begin_reference_gesture` à l'appui, `place_reference` à chaque image
    (calculé depuis le placement de départ et le pointeur, en pixels du dessin arrondis au plus
    proche), `end_reference_gesture` au relâchement. Les poignées se dessinent seulement quand
    l'outil est actif.
  - Le pointeur garde le panoramique du bouton du milieu et d'Espace : `zoom_and_pan` passe
    avant.

- [ ] **Step 4 : lancer et voir passer** — `cargo test -p asciitect_app` : tout passe.

- [ ] **Step 5 : commit** — `feat(app): the reference shows under the cells, H hides it and the P tool moves and scales it`

---

### Tâche 6 : importer et coller depuis la barre du haut, sur le bureau et en ligne

**Files:**
- Create: `crates/asciitect_app/src/reference_panel.rs` (bouton, fenêtre surgissante, requêtes)
- Modify: `crates/asciitect_app/src/bars.rs` (`top` reçoit `&mut ReferencePanel` et pose le
  bouton après `resize::size_button`)
- Modify: `crates/asciitect_app/src/layout.rs` (`Panels::reference`)
- Modify: `crates/asciitect_app/src/app.rs` (`reference_request`, travail d'import par `Runner`,
  avis de réduction), `crates/asciitect_app/src/app/desktop.rs` (choix du fichier, presse-papiers
  par arboard), `crates/asciitect_app/src/app/online.rs` (`FileKind::Image`, image collée)
- Modify: `crates/asciitect_app/src/files.rs` (`Picker::pick_image`), `crates/asciitect_app/src/browser.rs`
  (`FileKind::Image`, `Arrival` d'une image collée), `crates/asciitect_app/src/web_browser.rs`
  (écouteur `paste`)
- Modify: `crates/asciitect_app/Cargo.toml` : bureau `arboard = { version = "3.6.1",
  default-features = false, features = ["image-data"] }` ; web, fonctions de `web-sys`
  `ClipboardEvent`, `DataTransfer`, `DataTransferItem`, `DataTransferItemList`
- Modify: `Cargo.lock` (listes de dépendances seulement), crédits si `notices.ps1 -Check` le
  demande
- Modify: `crates/asciitect_app/tests/ui/common/` (faux sélecteur et faux navigateur : livrer une
  image)
- Test: `crates/asciitect_app/tests/ui/reference.rs`

**Interfaces:**
- Consumes: tâches 2, 4, 5 ; `work::Runner`, `asciitect_io::Job`.
- Produces :
  ```rust
  pub enum ReferenceRequest { Import, Paste }
  #[derive(Default)] pub struct ReferencePanel { pub open: bool /* … */ }
  impl ReferencePanel {
      pub fn button(&mut self, ui: &mut Ui, editor: &Editor);
      /// The popup under the button; its opacity drag is one reference gesture.
      pub fn show(&mut self, ctx: &egui::Context, editor: &mut Editor) -> Option<ReferenceRequest>;
  }
  /// One step: `import_picture` of the bytes.
  pub struct ImportPictureJob { /* bytes: Arc<[u8]> */ }
  impl asciitect_io::Job for ImportPictureJob { type Output = Imported; type Error = ImageError; }
  // files.rs
  fn pick_image(&self, dir: Option<&Path>) -> Option<PathBuf>; // filter "Images" png, jpg, jpeg, gif
  // browser.rs
  FileKind::Image // accept ".png,.jpg,.jpeg,.gif,image/png,image/jpeg,image/gif", limit MAX_IMAGE_FILE_BYTES
  fn arm_paste(&self) // trait Browser: the next paste of an image arrives as a file of kind Image
  ```
  Le chemin de l'image n'est jamais retenu (ni dans le dessin, ni dans les préférences, hors
  `last_dir` du bureau).

- [ ] **Step 1 : écrire les tests qui échouent** (`tests/ui/reference.rs`)
  - `importing_an_image_puts_it_under_the_drawing_fitted` : faux sélecteur qui rend un PNG 400×200
    écrit dans un dossier temporaire ; clic sur `Reference image`, puis `Import image…` →
    `session.reference()` présente, `rect()` celui de `Reference::fitted`.
  - `a_broken_image_shows_its_message_and_changes_nothing` : fichier `hello` → dialogue d'erreur
    `This file is not a PNG, JPEG or GIF image.`, `can_undo()` faux.
  - `an_image_too_large_says_it_was_reduced` : PNG 9 000×10 → avis
    `The image was reduced to 8192 × 9 to fit in the drawing file.` (valeur issue de
    `reduced_rgba`, à recopier depuis le test de la tâche 4).
  - `the_opacity_drag_is_one_undo_step` : glisser le curseur `Opacity` → opacité changée ;
    Ctrl+Z → 50.
  - `remove_takes_the_reference_away_as_one_undo_step`.
  - `in_a_page_an_image_comes_through_the_file_chooser_and_through_a_paste` : `FakeBrowser`
    livre une image de type `Image`, puis `Paste image` montre `Press Ctrl+V to paste the image.`
    et une image collée livrée ensuite devient la référence ; une image collée sans demande est
    ignorée.
  - `the_popup_moves_nothing_when_a_reference_arrives` : rects des boutons de la fenêtre égaux
    avant et après l'import (règle « rien ne bouge » : `Opacity`, `Visible`, `Remove reference`
    sont toujours là, grisés sans référence).

- [ ] **Step 2 : lancer et voir échouer** — `cargo test -p asciitect_app --test ui reference`.

- [ ] **Step 3 : écrire `reference_panel.rs` et les chemins de fichier**
  - Bouton : `icons::button(ui, Icon::Reference, "Reference image", "Reference image", open, true)`.
  - Fenêtre : `egui::Popup` sous le bouton, comme `resize::size_button`. Le curseur `Opacity` est
    un `egui::Slider` de 0 à 100 avec le suffixe ` %` ; `begin_reference_gesture` quand il
    commence à glisser, `end_reference_gesture` au relâchement ; un clic simple est un pas.
  - Bureau : `pick_image` puis lecture bornée à `MAX_IMAGE_FILE_BYTES` ; `Paste` lit
    `arboard::Clipboard::get_image()` et passe par `picture_from_rgba` puis la même réduction
    (une erreur ou une absence d'image → `The clipboard holds no image.`).
  - Web : `ask_for_file(FileKind::Image)` ; `Paste` appelle `arm_paste` et montre l'avis
    `Press Ctrl+V to paste the image.` ; l'écouteur `paste` du document lit
    `clipboardData.items`, prend le premier fichier dont le type commence par `image/`, et le
    livre dans la boîte aux lettres existante ; sans demande armée, il ne fait rien.
  - L'import passe par `Runner::start(ImportPictureJob, self.pilot)` et `Dialog::Working` avec le
    texte `Importing image…`. À la fin : `session.set_reference(imported.picture)` et l'avis de
    réduction s'il y a lieu.

- [ ] **Step 4 : lancer et voir passer** — `cargo test -p asciitect_app` puis
  `cargo clippy --locked --target wasm32-unknown-unknown -p asciitect_app -- -D warnings`.

- [ ] **Step 5 : commit** — `feat(app): a reference is imported from a file or pasted, on the desktop and in a page`

---

### Tâche 7 : le banc Edge, la vérification complète et le compte rendu

**Files:**
- Modify: `packaging/web-bench/files.mjs` (un scénario), `packaging/web-bench/` (une image
  témoin `reference.png` 64×32, deux couleurs)
- Modify: `docs/superpowers/plans/2026-10-17-conversion-1-reference.md` (section « État »)

**Interfaces:**
- Consumes: tout le morceau.

- [ ] **Step 1 : écrire le scénario** `a reference image is imported under the drawing, saved in format 3 and never exported` :
  ouvrir `packaging/sample.asciitect` ; cliquer `Reference image` puis `Import image…` (coordonnées
  dans `CLICKS`, mesurées sur une capture comme les autres) et répondre au sélecteur par
  `reference.png` ; vérifier que la capture change sous les cases vides (`apart`) ; Ctrl+S →
  le fichier commence par `asciitect 3` ; l'exporter en PNG → identique à
  `asciitect-cli render <le fichier enregistré> --frame 0 --scale 4` et à celui du sample sans
  référence ; rouvrir le fichier enregistré → même capture (`still`).
- [ ] **Step 2 : lancer** `powershell -NoProfile -File packaging/test-web.ps1 --only reference` :
  le scénario passe.
- [ ] **Step 3 : vérification complète** (commande des Global Constraints), lire la fin du
  fichier : `PASS`.
- [ ] **Step 4 : écrire « État »** : verdict de `verify.ps1`, nombre de tests, écarts au plan,
  décisions prises seul, et ce que Mickaël doit regarder à l'œil (une photo à lui en référence,
  opacité, outil P).
- [ ] **Step 5 : commit** — `test(web): a reference image is imported in Edge, saved in format 3 and never exported`

---

## État

**Codé le 2026-10-18**, branche `claude/lucid-noyce-12606a` (worktree `lucid-noyce-12606a`), partie
de `conversion-image` `9a178fb`, et non de `8fea773` : en dehors de `crates/asciitect_convert`, les
deux ne diffèrent que par la documentation et une ligne de `Cargo.lock`. 16 commits, de `0c51657`
à `08b7a5f`. Rien n'est poussé ni fusionné. Exécution pilotée tâche par tâche : un implémenteur,
puis une relecture (conformité et qualité) par tâche, puis une relecture finale de toute la
branche et une vague de corrections relue à son tour.

**Verdict** : `verify.ps1` **PASS** sur `08b7a5f`.
- Cargo : 1 386 tests passent, aucun échec. 4 sont ignorés : ce sont les films `film::*`, qui
  demandent une carte graphique.
- Banc Edge : `ALL CHECKS PASSED`, 216 contrôles. Le nouveau scénario en compte 26.

### Écarts au plan

- **Tâche 1.**
  - `Picture` a un `Debug` écrit à la main, qui donne la taille sans les pixels.
  - Les produits qui peuvent déborder sont calculés en `u128`.
  - Le nom retenu est `Reference::fitted`, comme dans les Interfaces, et non `Placement::fit`.
  - `scaled` convertit la demande verticale avec le rectangle affiché, pour qu'un coin tiré sur
    lui-même ne change rien. Corrigé à la relecture.
- **Tâche 2.**
  - Avec l'outil Reference, les gestes de cases ne font rien du tout : ils ne retiennent pas le
    bouton, donc le clic droit reste libre.
  - `cancel_pointer_gesture` clôt aussi un glissement de référence. Annuler, refaire et Échap le
    ferment donc en gardant son pas.
- **Tâche 3.**
  - Un fichier de plus, `referenceblock.rs`, à l'image de `fontblock.rs`.
  - `PNG_ROWS_PER_STEP = 128`, déduit d'une mesure du décodage en release.
  - Les défauts du PNG rangé sont signalés sur la ligne `png`.
  - `TooLarge` désigne un PNG de plus de 16 Mio et rien d'autre.
  - `MAX_IMAGE_FILE_BYTES` est défini dans `picture.rs`.
- **Tâche 4.**
  - Le JPEG est décodé en RGB puis reçoit son alpha : zune-jpeg 0.5.15 rend des pixels faux pour un
    CMYK demandé en RGBA.
  - Deux témoins de plus, `gray.jpg` et `cmyk.jpg`, avec la règle `*.jpg binary` dans
    `.gitattributes`.
  - `zune-core` n'est pas déclaré, car `zune_jpeg` le réexporte.
  - Plafond de taille décodée (R5, ci-dessous).
  - Les tests d'endommagement octet par octet de `tests/fuzz.rs` couvrent désormais l'import. Ils ont
    trouvé un GIF qui faisait paniquer le programme, corrigé.
- **Tâche 5.**
  - Le test de pixels passe par un compositeur sur processeur, branché sur les textures gardées, et
    non par `window.render()` : les tests sur carte graphique sont ignorés dans ce dépôt. Il vérifie
    bien l'ordre de peinture.
  - Un seul peintre, `reference::Ground`, sert au dessin et aux aperçus, pour que le pinceau, les
    lignes et la sélection flottante ne cachent plus la référence.
  - Un glissement s'arrête dès que le canevas ne peut plus le suivre : un panoramique en cours de
    glissement le termine.
- **Tâche 6.**
  - Le bouton est posé avant le nom du dessin (R10).
  - L'avis de réduction et l'invite de collage en ligne sont de petits dialogues.
  - Signatures : `button(ui)` sans `editor`, `pick_image()` sans dossier.
  - Ajouts : `Picker::clipboard_image()` (pour tester le collage du bureau) et
    `asciitect_io::import_rgba`.
  - `fonts::read_up_to` passe en `pub(crate)`.
  - Le dialogue `Importing image…` attend la fin de son fondu avant la lecture.
- **Tâche 7.**
  - Le scénario dessine un trait sur un dessin neuf au lieu d'ouvrir `sample.asciitect`. Toutes les
    cases du sample ont un fond opaque, ce qui cachait la référence et rendait les contrôles vides de
    sens.
  - `packaging/test-web.ps1` transmet maintenant ses arguments au banc : `--only` était ignoré sans
    rien dire.
  - `--only reference` attrape aussi « a preference changed… ». C'est sans gravité.
- **Étapes 3 et 4 de la tâche 7** : la vérification complète et cette section ont été faites après la
  relecture finale, pour que `verify.ps1` passe sur le code définitif.
- **Après la relecture finale** :
  - un agrandissement ancré de la toile déplace la référence avec les cases (R12) ;
  - un collage en ligne sans image le dit (R13) ;
  - nouveau message pour une image trop grande (R14) ;
  - infobulle de `Visible`, nom du fichier dans les erreurs d'image, texte simple pour les erreurs
    JPEG (R15) ;
  - dans le dialogue de travail, un Cancel pressé dans l'image même où un travail finit l'emporte,
    pour les trois travaux (PNG, projet, image) ;
  - les tests manquants ont été ajoutés : Échap et changement d'outil en plein glissement, clic
    simple sur l'opacité, Cancel pendant l'import.

### Décisions prises seul (choix · raison · comment annuler)

- **R5, plafond de taille décodée** (à confirmer).
  - Choix : une image de plus de 64 Mi pixels (67 millions) est **refusée** avec
    `The image is too large: it has more than 67 million pixels. Reduce it first.` En dessous,
    l'image est réduite comme prévu.
  - Raison : sans plafond, un petit fichier pouvait demander des gigaoctets et faire tomber le
    programme. Les photos de 50 Mpx passent. Les modes 108 et 200 Mpx de certains téléphones sont
    refusés, ce qui s'écarte de « réduite plutôt que refusée ».
  - Annuler : changer `MAX_DECODED_PIXELS`, ou écrire plus tard un réducteur qui travaille au fil de
    la lecture.
- **R9, l'import en un seul pas.**
  - Choix : `ImportPictureJob` fait tout son travail en un pas. En ligne, la page reste figée pendant
    ce pas (mesures ci-dessous). Le dialogue est peint en entier avant.
  - Annuler : un import par étapes, dans un lot à part.
- **R10, place du bouton.**
  - Choix : `Reference image` est posé avant le nom du dessin, et non après le bouton de taille.
  - Raison : après le bouton de taille, il bougeait quand le nom gagnait « * » (« rien ne bouge »).
  - Annuler : déplacer un appel dans `bars.rs`.
- **R12, agrandir la toile.**
  - Choix : un agrandissement ancré (au centre ou par un bord) déplace la référence avec les cases,
    dans le même pas d'annulation.
  - Raison : la spec ancre la référence en pixels du dessin « pour que le décalque reste juste »,
    et le contenu se déplace avec l'ancre.
  - Annuler : retirer le `PlaceReference` décalé de `session/resize.rs`.
- **R13, collage sans image.**
  - Choix : sur les deux plateformes, un collage sans image affiche `The clipboard holds no image.`
    en simple avis, et non sous « Something went wrong ». Cancel de l'invite en ligne désarme
    l'écouteur de la page.
- **R14, texte du refus.**
  - Choix : le refus d'une image trop grande a son propre texte. L'ancien, « The image could not be
    read », trompait : le fichier se lit très bien.
  - Annuler : une chaîne à changer.
- **R6, deux textes rectifiés.**
  - L'infobulle dit `Select, Text and Reference cannot be the right-click tool`.
  - L'aide dit `(not Select, Text or Reference)`.
- **R15, infobulle de `Visible`.**
  - Choix : la case `Visible` montre l'action et sa touche (H).
  - Annuler : une ligne dans `reference_panel.rs`.
- **Cancel du dialogue de travail.**
  - Choix : dans l'image même où un travail finit, le bouton Cancel l'emporte, pour l'export PNG,
    l'ouverture d'un projet et l'import d'image.
  - Raison : « Cancel ne change rien ».
  - Annuler : relire Cancel après le `match` dans `dialogs/working.rs`.
- **Choix d'affichage.**
  - La référence est coupée au bord du dessin.
  - Agrandie, elle reste nette : même filtre que le canevas.
  - Une référence cachée ne se saisit pas avec l'outil P.
- **Message des JPEG.**
  - Choix : tout JPEG que zune-jpeg ne lit pas est dit `the JPEG data is damaged`, y compris un
    JPEG valide mais d'un type rare (arithmétique, sans perte, 12 bits). La bibliothèque ne
    distingue pas ces cas.

### Mesure : une grande photo (2026-10-18, ce PC, Edge sans fenêtre)

Photos d'essai faites pour la mesure : dégradés et bruit, qualité 90.

| Photo | Page : fichier choisi → référence posée | Page : pic du rendu | Bureau (release) |
|---|---|---|---|
| 12 Mpx (4000 × 3000) | 4,0 s | 140 → 359 Mio | 3,3 s, 160 Mio |
| 48 Mpx (8000 × 6000) | 9,0 s, réduite à 2364 × 1773 | 137 → 472 Mio | 7,5 s, 335 Mio |

Plus de 95 % de ce temps part dans l'**encodage du PNG rangé**. Il est fait deux fois quand le
premier dépasse 16 Mio. Le décodage du JPEG ne coûte que 35 à 141 ms. Sur le bureau, le travail se
fait à part et l'interface reste vivante. **En ligne, la page est figée pendant ces 4 à 9 s**, avec
« Importing image… » à l'écran. C'est le premier défaut à traiter dans un lot de suite : encoder plus
vite, et estimer la taille avant d'encoder.

### Import plus rapide (2026-10-21)

Branche `claude/charming-colden-0fd5c4`, partie de `e26ca01` : `8b3c153` (la sonde), `eb5ac3b`
(`BoundedWriter` retiré), `21586a6` (l'encodage). Rien n'est poussé ni fusionné.

**Verdict** : `verify.ps1` **PASS** sur `e7e959d`. Cargo : 1 391 tests passent (5 de plus), 4
ignorés (les films). Banc Edge : `ALL CHECKS PASSED`.

**Ce qui change** (`crates/asciitect_io/src/picture.rs`) :
- le PNG rangé est d'abord compressé en `Compression::Fast` de `png` (fdeflate, environ 50 fois plus
  rapide), puis en `Balanced` (zlib niveau 6, comme avant) seulement si le rapide dépasse 16 Mio ;
- avant de compresser toute l'image, chaque compression est essayée sur un échantillon (une bande de
  32 lignes toutes les 512, un seizième), dont la taille est mise à l'échelle. Si l'estimation
  dépasse la limite de plus de 5 %, ce PNG n'est pas fabriqué : l'image est réduite sans attendre.
  Mesurée sur les photos d'essai, l'estimation tombe à moins de 1 % du vrai PNG ;
- `BoundedWriter` disparaît : png 0.18.1 compresse toute l'image en mémoire avant d'écrire, il
  n'épargnait aucun travail. La longueur est comparée une fois le PNG fait.

L'image gardée a la même taille qu'avant dans tous les essais. Le PNG reste un PNG RGBA 8 bits non
entrelacé, relu à l'identique. Il est parfois plus gros, mais toujours sous 16 Mio. Il se décode
aussi vite (1,24 contre 1,31 ns par octet de pixels) : le budget de lecture d'un projet ne change
pas.

**Mesures** (ce PC, le 2026-10-21 ; « avant » est `e26ca01`, mesuré le même jour dans les mêmes
conditions ; mêmes photos que la mesure du 2026-10-18) :

| Photo | Edge : avant → après | Bureau (release) : avant → après |
|---|---|---|
| JPEG 48 Mpx, réduite à 2364 × 1773 | 9,2–9,4 s → **2,3–2,7 s** | 8,0 s → 1,3 s |
| JPEG 12 Mpx, gardée en 4000 × 3000 | 4,1–4,7 s → 4,5–4,9 s | 3,6 s → 3,8 s |
| synthétique 12 Mpx, réduite à 2000 × 1500 | non mesurée | 2,8 s → 0,2 s |
| synthétique 48 Mpx, réduite à 2364 × 1773 | non mesurée | 8,8 s → 1,0 s |

Mémoire de pointe de la page dans Edge, inchangée : 472 → 477 Mio (48 Mpx), 353 → 379 Mio
(12 Mpx). Aucune erreur en console. Dans Edge, le 48 Mpx reste deux fois plus lent que sur le
bureau ; la répartition de ces 2,4 s n'est pas mesurée (supposé : décodage JPEG sans SIMD,
réduction, échantillon zlib).

**Mesurer à nouveau** :
- bureau : `cargo run --release -p asciitect_io --example import_timing [photo.jpg ...]`. Sans
  fichier, la sonde fabrique deux images de type photo (12 et 48 Mpx) et chronomètre l'import,
  trois fois chacune ;
- Edge : même méthode que la mesure du 2026-10-18 (client CDP du banc, `DOM.setFileInputFiles`,
  temps jusqu'au changement du titre). Le script et les photos sont restés hors du dépôt.

**Ce qui reste lent : le JPEG de 12 Mpx.** Son PNG ne tient sous 16 Mio qu'au niveau 6
(16,55 Mio, à 1 % de la limite). Le niveau 6 est donc obligatoire, et les échantillons ajoutent
environ 5 %. En ligne, la page reste figée environ 4,5 s. Supposé, non mesuré sur une vraie photo :
une photo de téléphone de 12 Mpx dépasse en général 16 Mio même au niveau 6, comme la synthétique.
Elle est alors réduite de moitié, et c'est rapide. Le vrai frein, c'est la limite de 16 Mio face
aux photos de 12 Mpx. À trancher par Mickaël, par exemple : garder 16 Mio, ou la monter. À
32 Mio, la photo de 12 Mpx serait gardée en entier avec son PNG rapide (77 ms d'encodage), et le
48 Mpx en 4729 × 3547. En revanche, un fichier de projet pourrait peser environ 45 Mo. C'est une
limite du format 3, donc à fixer avant la première version publique. **Tranché le 2026-10-22 :
32 Mio** (section suivante).

**Décisions prises seul** (choix · raison · comment annuler) :
- **Le PNG rapide est gardé dès qu'il tient.** Raison : c'est lui qui rend l'import rapide.
  Contrepartie : le fichier du projet grossit, d'environ 12 % pour une photo réduite et jusqu'à
  3,6 fois pour une image à grands aplats (mais celle-ci reste petite). Annuler : mettre `Balanced`
  en premier dans `COMPRESSIONS`. L'estimation garde alors son effet : environ 2,5 s sur le bureau
  pour le 48 Mpx.
- **Marge de 5 % sur l'estimation** (`ESTIMATE_MARGIN`). Raison : une image dont le PNG tiendrait
  ne doit pas être réduite sur une estimation. Annuler : changer la constante.
- **Échantillon : un seizième, en bandes de 32 lignes** (`SAMPLE_BAND_ROWS`, `SAMPLE_STRIDE_ROWS`).
  Raison : avec des bandes de 8 lignes, la taille était surestimée jusqu'à 7 %. Avec 32 lignes,
  l'erreur reste sous 1 %, pour environ 5 % du temps d'un encodage complet.
- **Contrôles rattachés à `verify.ps1`** : ils portent sur les règles, pas sur des durées. Un test
  compte les PNG que l'encodage demande : un PNG que l'échantillon dit trop gros n'est jamais
  fabriqué. D'autres vérifient la place des bandes et la précision de l'estimation sur une image de
  type photo. Les durées sont lues avec la sonde.

### Limite du PNG rangé portée à 32 Mio (2026-10-22)

Décision de Mickaël, confirmée dans la session : `MAX_PICTURE_PNG_BYTES` passe de 16 à 32 Mio
(`63dded7`). La spec de la conversion le note (section « Fichier »). Le refus dit maintenant
`the reference image is larger than 32 MiB`. Les tests suivent : une image de bruit de
2200 × 2200 (PNG de 18 Mio) est gardée entière, et celle de 3200 × 3200 est réduite de moitié.
`verify.ps1` **PASS** sur `63dded7` : 1 392 tests, 4 ignorés (les films), banc Edge
`ALL CHECKS PASSED`.

| Photo | Edge : 16 Mio → 32 Mio | Bureau (release) : 16 Mio → 32 Mio |
|---|---|---|
| JPEG 12 Mpx | 4,5–4,9 s → **0,9–1,1 s**, gardée entière dans les deux cas | 3,8 s → 0,15 s |
| JPEG 48 Mpx | 2,3–2,7 s → 3,0–3,1 s, gardée en **4729 × 3547** au lieu de 2364 × 1773 | 1,3 s → 0,7 s |

Le 48 Mpx est un peu plus lent en ligne parce qu'on garde quatre fois plus de pixels. Pic du rendu :
524 Mio, contre 477 ; mémoire graphique : 225 Mio, contre 134. Pour le 12 Mpx : 388 Mio, contre
379. Le PNG rangé fait 23,4 Mo (12 Mpx) et 27,2 Mo (48 Mpx), compressé vite dans les deux cas.
Aucune erreur en console ; la capture montre la référence et l'avis de réduction.

**Conséquence à surveiller** : la version en ligne n'ouvre pas un projet de plus de 64 Mio
(`MAX_FILE_BYTES`). Une référence au plafond en prend environ 45 Mo en base64, ce qui laisse
moins de 20 Mio au dessin lui-même. Rien n'empêche aujourd'hui d'enregistrer un projet plus gros :
il s'ouvrirait sur le bureau, pas en ligne.

### Ce que Mickaël doit regarder à l'œil

- **Une photo à lui** (téléphone) en `Import image…`, sur le bureau puis dans Edge : le temps
  d'attente en ligne, l'avis de réduction (la plupart des photos de téléphone dépassent 16 Mio en
  PNG), le bon sens d'une photo prise en portrait.
- **L'opacité** : le curseur glisse sans à-coups. À 50 %, la référence se mêle au fond du canevas ;
  avec « Transparency », elle couvre le damier.
- **L'outil P** (touche P) :
  - déplacer, et agrandir par les quatre coins en gardant les proportions ;
  - l'allure des poignées et du contour sur une photo claire et sur une sombre ;
  - l'icône (un cadre, une montagne, un soleil) : est-elle lisible ?
- **H** cache et montre la référence, en un pas d'annulation.
- **La fenêtre du bouton** `Reference image` : alignement ; les commandes grisées sans
  référence ; la valeur « 50 % » au bout du curseur.
- **Le collage** :
  - sur le bureau, une capture d'écran (Win+Maj+S) puis `Paste image` ;
  - dans Edge, `Paste image` puis Ctrl+V d'une image copiée ailleurs ;
  - Cancel puis Ctrl+V ne doit rien faire ;
  - Ctrl+V d'un texte doit dire `The clipboard holds no image.`
- **Agrandir la toile** autour d'un décalque commencé : l'image reste sous les traits (R12).

### Restes connus, non bloquants

- En ligne, un collage qui échoue (fichier de plus de 64 Mio, lecture refusée par le navigateur)
  montre encore le nom inventé par le navigateur, `image.png: …`. C'est une correction de deux
  lignes dans `app/online.rs`.
- Le commentaire de `dialogs/working.rs:3` dit que « Cancel l'emporte ». C'est vrai pour le bouton,
  pas pour Échap ni pour un clic sur le fond.
- Une référence de 8 points de côté ou moins ne se déplace pas : ses poignées la couvrent. Il faut
  zoomer.
- Un coin de la référence qui tombe sous une poignée de redimensionnement de la toile ne se saisit
  pas à cet endroit.
- **Déjà là avant ce lot, contraire à « rien ne bouge »** : le nom de l'outil au-dessus du dessin
  change de largeur, si bien que choisir Reference décale Grid et Transparency, comme Selection le
  fait déjà ; la barre « Floating selection » pousse le dessin vers le bas pendant un déplacement.
- **Allègements possibles** :
  - ~~`BoundedWriter` n'arrête pas un encodage : il pourrait disparaître~~ : retiré le 2026-10-21
    (voir « Import plus rapide ») ;
  - la fin de la lecture d'un projet double la mémoire, au plus 2 × 64 Mio ;
  - `picture.rs` (870 lignes) et `app/src/reference.rs` (environ 750 lignes) pourraient être
    découpés au morceau 3.
- **À la fusion avec `main`**, conflits attendus, tous mécaniques, d'après un essai à blanc
  (`git merge-tree`) :
  - fichiers : `app.rs`, `canvas_overlay.rs`, `icons.rs`, `shortcuts.rs`, `core/src/session.rs` ;
  - `Action::ALL` passe à 31 et `Icon::ALL` à 24 ;
  - dans `pointer_down_by`, garder l'effacement de l'avis de collage de `main` avant le retour
    anticipé de l'outil Reference ;
  - H seul ne heurte pas Maj+H de `main`, car les modificateurs y sont comparés exactement.
