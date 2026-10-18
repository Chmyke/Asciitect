# Conversion d'image, morceau 3 : l'atelier — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** on convertit une image (la référence, un fichier, une image collée, un GIF animé) en un
calque de cases ordinaires. Les réglages sont dans un panneau collé à gauche ; la nuance choisie,
ses remplacements et les règles sont dans un panneau collé à droite. Le résultat se voit **sur le
vrai dessin** pendant qu'on règle. « Apply » pose un nouveau calque en haut de la pile, avec ses
couleurs, en **une** étape d'annulation qui retire aussi les couleurs. « Cancel » ne change rien.

**Prérequis :** les morceaux 1 (`2026-10-17-conversion-1-reference.md` : `Picture`, `Reference`,
`import_picture`, `ReferenceTexture`, fenêtre « Reference image ») et 2
(`2026-10-17-conversion-2-moteur.md` : crate `asciitect_convert`) sont faits et sur la branche
`conversion-image`. Leurs sections « État » donnent les valeurs mesurées (`PREVIEW_GLYPHS`,
`FULL_GLYPHS`) et les écarts à leurs plans : les lire avant de commencer.

**Architecture :**
- **Cœur** : `Op::AppendColors` et son inverse `Op::TruncatePalette` ; `NewLayer` décrit le calque
  d'une conversion ; `Document::with_new_layer` calcule le dessin qu'Apply donnera, et
  `Session::apply_conversion` y arrive par des opérations, en un pas. Un test exige l'égalité des
  deux : l'aperçu montre exactement le résultat.
- **Aperçu sans essai dans la session** : contrairement à l'essai de police, rien n'entre dans le
  document avant Apply. L'atelier rend le dessin que donnerait Apply (`with_new_layer`) avec
  `asciitect_render`, comme le canevas, et le peint par-dessus le canevas. Rien ne peut donc être
  enregistré, exporté ou mis en copie de secours avant Apply (règle de Mickaël).
- **Application** : une fenêtre modale qui couvre toute la fenêtre, transparente au milieu (deux
  colonnes opaques, comme le panneau des polices). Le milieu reçoit le pointeur : un clic choisit
  une nuance, la molette zoome, le bouton du milieu et Espace font défiler. Le moteur tourne par
  `work::Runner`, un travail à la fois, le dernier réglage en attente.
- **Entrée** : `asciitect_io::decode_animation` lit toutes les images d'un GIF avec leurs durées.
  `asciitect-cli convert-reference` convertit la référence d'un projet avec les réglages par
  défaut : le banc Edge compare le résultat du navigateur à celui du bureau.

**Outils :** Rust 1.98, egui/eframe 0.36.2, egui_kittest 0.36.2, Node 22+, Microsoft Edge,
Windows PowerShell 5.1. Aucun paquet nouveau.

**Spec :** `docs/superpowers/specs/2026-10-17-conversion-image-design.md`, partie 5 en entier,
parties 6 et 7 (points 3, 8, 10). Maquette : `docs/maquettes/conversion/atelier.png`, avec les
écarts écrits en spec 5.1.

**Branche :** `conversion-image`, worktree
`C:\Users\micka\Desktop\Asciitect\.claude\worktrees\conversion-image`. Ne jamais toucher au dépôt
principal ; ne rien pousser ni fusionner. Lot B (`crates/asciitect_app`) et lot A (`core`,
`io/project.rs`) travaillent en parallèle : le neuf va dans des fichiers neufs
(`crates/asciitect_app/src/workshop/`), les retouches des fichiers existants restent petites.
**Quand le lot A sera dans `main`** : `apply_conversion` passera par son budget de cases (ajout de
calque et d'images) ; le noter à la fusion.

## Global Constraints

- **Une étape** : Apply = couleurs ajoutées + images manquantes + calque, dans un seul
  `one_step`. Un Ctrl+Z rend le dessin d'avant à l'identique (`==`), palette comprise ; Ctrl+Y le
  redonne.
- **Couleurs à l'annulation** [Mickaël, 2026-10-17] : `TruncatePalette` refuse si une case d'une
  cel désigne une couleur retirée. Après un retrait, une couleur du pinceau qui n'existe plus
  devient une couleur libre de même RGB (`free_fg`, `free_bg`), et le presse-papiers interne qui
  en désigne une est vidé.
- **Calque nouveau** : en haut de la pile, visible, déverrouillé, nommé d'après la source : nom de
  fichier sans extension, `Reference` pour la référence, `Pasted image` pour une image collée ;
  le nom est tronqué à 64 caractères.
- **GIF** (spec 5.6) : l'image i du GIF va dans l'image i du dessin ; les images manquantes sont
  ajoutées à la fin avec la durée de l'image du GIF ; les existantes gardent leur durée. Durée
  d'une image de GIF : `10 × délai`, et 100 ms quand le délai vaut 0 ou 1 (ce que jouent les
  navigateurs, étude P11). Au plus `MAX_ANIMATION_FRAMES = 1000` images et
  `MAX_ANIMATION_BYTES = 256 Mio` de pixels décodés, sinon `This GIF has too many images to
  convert (at most 1000).` ou `This GIF is too large to convert.`.
- **Aire convertie** : depuis la référence, son `rect()` tel quel ; depuis une image importée ou
  collée, `Reference::fitted(picture, w, h).rect()` (ajustée et centrée). Le moteur reçoit cette
  aire ; les cases que l'image ne couvre pas restent vides.
- **Deux vitesses** : `Effort::Preview` tant qu'un curseur est tenu, `Effort::Full` au
  relâchement et pour Apply. Mesures du morceau 2 (« État ») : sur le bureau, environ 0,09 s
  pour Preview et 0,13 s pour Full sur 120 × 60 cases ; le calcul tourne hors du fil de
  l'interface, l'aperçu suit avec ce retard sans que rien ne se fige.
- **API du moteur** : celle que `crates/asciitect_convert/src/lib.rs` réexporte (lire son en-tête
  et ses `pub use` avant la tâche 3) ; `Converted.colors` ne contient que les couleurs à
  **ajouter** à la palette. Points relevés par la relecture finale du morceau 2, à respecter :
  - `Engine::ranked()` donne des `Arc` : l'atelier garde sa copie du dernier classement pour les
    clics de nuance pendant qu'un calcul tourne ;
  - `start_apply` (tâche 0) garde une copie possédée des choix (`Choices` emprunte) ; `converted`
    prend `&[&Selection]` : adapter l'appel ;
  - `EngineJob::progress` respecte le contrat de `Job` (un total qui ne diminue pas) même si
    l'estimation du moteur baisse ;
  - les règles désignent les couleurs par leur place : quand la source des couleurs ou leur
    nombre change, l'atelier **vide** la liste des règles (elle ne désignerait plus les mêmes
    couleurs) ;
  - l'échelle de Density s'édite dans la planche des glyphes quand la méthode est Density
    (`Plan.ramp`), séparément des glyphes interdits de Shape ;
  - mesurer tôt, dans le banc Edge, le temps d'un aperçu dans le navigateur (jamais mesuré) et
    l'écrire dans « État ».
- **Textes exacts** (anglais) :
  - titre `Convert image`, suivi du nom de la source et de sa taille (`sunset.png · 1920 × 1280`) ;
  - `Seed`, `Shuffle` ; sections `METHOD`, `SIZE`, `IMAGE`, `GLYPHS`, `COLOURS`, `DITHER` ; un
    cadenas (infobulle `Lock this section against Shuffle`) sur METHOD, IMAGE, COLOURS et DITHER
    seulement : le dé ne touche ni à la taille ni aux choix de glyphes, un cadenas y serait sans
    effet (écart à la maquette, décision de la relecture finale du morceau 2) ;
  - refus du moteur pour un dessin trop grand : `This drawing is too large to convert (at most
    {n} cells at this pitch).`, où n découle de `MAX_ENGINE_BYTES` et de la taille d'une case ;
  - méthodes `Shape`, `Density`, `Edges`, `Blocks` ; `Edge threshold` ;
  - taille, en lecture seule : `{cols} × {rows} cells · pitch {native|square} {w}×{h}` ;
  - `Brightness`, `Contrast`, `Gamma`, `Sharpen`, `Detail ↔ Texture` ;
  - `{n} allowed · {m} banned · {f} favourite`, bouton `Edit…` ;
  - `Drawing palette`, `From image`, `Count` ;
  - `Dither`, `Variants` ;
  - `Hold to compare with the image` ; pour un GIF : `Image {i} of {n}` ;
  - à droite : `SELECTED SHADE`, `“{c}” on {#bg}` puis `ink {#fg} · {n} cells`,
    `GLYPH · BEST MATCHES FIRST`, `FOREGROUND · NEARBY COLOURS`, `BACKGROUND · NEARBY COLOURS`,
    `Ban glyph`, `Favourite glyph`, `REPLACEMENTS`, une règle `{n} cells`, le texte
    `Each one undoes on its own. They stay valid when sliders move.` ;
  - bas : `Result: a new layer “{name}”, {k} colours added to the palette`, `Cancel`, `Apply` ;
  - au clic sur le canevas : `Click a cell to replace every cell of the same shade` (aide) et
    `{n} cells share this shade` ;
  - pendant le calcul : `Converting… {done} / {total}` ; Blocks sans glyphe de bloc :
    `This font has no block glyphs.` ;
  - fenêtre « Reference image » : section `Convert` avec `Convert reference…`,
    `Convert image…`, `Convert pasted image` ; l'infobulle du bouton devient
    `Reference and conversion`.
- **Mémoire** : réglages, cadenas, graine et choix des glyphes (par caractère) dans les
  préférences, clés `convert-*` ; jamais dans le dessin.
- **Rien ne bouge** : aucun survol, choix de nuance, calcul ou changement de méthode ne déplace
  un bouton des deux panneaux (champs grisés plutôt qu'absents).
- Règles de code, de commit et de vérification du morceau 1 (Global Constraints).

## Review Focus

1. **Un réglage changé pendant qu'un calcul tourne** : le dernier réglage gagne, aucun résultat
   ancien ne s'affiche après un plus récent, un seul travail vit à la fois. Tâche 3.
2. **Fermer l'atelier (Cancel, Échap) pendant un calcul ou pendant Apply** : rien n'arrive au
   dessin plus tard. Tâches 3 et 5.
3. **Annuler une conversion après avoir copié des cases converties, ou avec une couleur
   convertie au pinceau** : pas de collage de couleurs absentes, pas de panique. Tâche 1.
4. **Une très grande toile** : le moteur refuse au-delà de `MAX_ENGINE_BYTES` (environ 116 000
   cases VGA 8×16 en natif, 58 000 en carré) ; l'atelier le dit avec le message des Global
   Constraints, sans rien changer. En deçà, l'aperçu passe par le rendu réduit du canevas, jamais
   une texture plus grande que `max_texture_side`. Tâche 3.
5. **Une règle sur une couleur « From image » quand le nombre de couleurs change** : la règle
   désigne un rang ; au-delà du nombre de couleurs, elle ne s'applique plus et le dit (`0 cells`)
   sans panique. Tâche 5.

---

### Tâche 0 : le moteur tient une animation en mémoire

Constaté à la tâche 8 du morceau 2 (« État » de son plan) : le moteur garde 32 octets par pixel du
dessin et par image, plus 4 pour la carte des bords. Un GIF de 100 images sur 120 × 60 cases VGA
demanderait environ 3 Go.

**Files:**
- Modify: `crates/asciitect_convert/src/engine.rs` (et les modules qu'il faut)
- Test: `crates/asciitect_convert/tests/engine.rs`

**Interfaces:**
- Produces :
  ```rust
  impl Engine {
      /// Ranks every frame with `plan` and keeps only each frame's selection under `choices`,
      /// freeing its image planes as soon as it is ranked; step by step like `step`.
      pub fn start_apply(&mut self, plan: &Plan, choices: &Choices);
      pub fn selections(&self) -> Option<&[Selection]>; // once the apply work is done
  }
  pub const MAX_ENGINE_BYTES: u64 = 512 * 1024 * 1024;
  ```
- [ ] **Step 1 : tests qui échouent** : `an_animation_keeps_the_planes_of_one_frame_at_a_time`
  (compteur d'octets exposé en `cfg(test)` : jamais plus de deux images de plans en même temps,
  sur 20 images) ; `the_colours_of_an_animation_need_no_whole_frame_kept` (« From image » sur 20
  images : mêmes couleurs qu'aujourd'hui, échantillons gardés ≤ 65 536) ;
  `apply_gives_the_selections_the_preview_gives` (pour l'image montrée, la sélection d'Apply égale
  `select(ranked(i), choices)`) ; `an_image_slider_does_not_adjust_whole_frames_for_the_colours`
  (« From image » tire ses échantillons, au plus 65 536, sans régler les images entières : le test
  doré des couleurs du morceau 2 reste vrai) ; `an_input_over_the_memory_limit_is_refused`
  (`ConvertError::TooLarge` quand les plans d'une image plus les sélections de toutes dépassent
  `MAX_ENGINE_BYTES`).
- [ ] **Step 2 à 4** ; **Step 5 : commit** — `perf(convert): an animation is converted one frame of planes at a time`

---

### Tâche 1 : Apply en une étape, couleurs comprises (cœur)

**Files:**
- Create: `crates/asciitect_core/src/session/conversion.rs`
- Modify: `crates/asciitect_core/src/op.rs` (`AppendColors`, `TruncatePalette`, `retained_bytes`),
  `crates/asciitect_core/src/color.rs` (`Palette::truncate`), `crates/asciitect_core/src/document.rs`
  (`NewLayer`, `with_new_layer`), `crates/asciitect_core/src/session.rs` (après `undo`/`redo` :
  couleurs du pinceau et presse-papiers), `crates/asciitect_core/src/lib.rs`
- Modify: `crates/asciitect_core/tests/model.rs` (opération aléatoire `apply_conversion`, liste
  `ONE_STEP`)
- Test: `crates/asciitect_core/tests/conversion.rs`

**Interfaces:**
- Produces :
  ```rust
  #[derive(Clone, Debug, PartialEq, Eq)]
  pub struct NewLayer { pub name: String, /** Appended to the palette, in order. */ pub colors: Vec<Rgb>,
      /** One grid per frame, frames that do not exist yet included. */ pub cels: Vec<Grid>,
      /** Durations of the frames to add at the end, in ms. */ pub new_frames: Vec<u32> }
  impl Document { pub fn with_new_layer(&self, layer: &NewLayer) -> Result<Document, DocError>; }
  impl Session { /** One undo step; refused, changing nothing, when the drawing changed since the
      layer was computed (palette length, size, frames). */
      pub fn apply_conversion(&mut self, layer: NewLayer) -> Result<(), DocError>; }
  Op::AppendColors { colors: Vec<Rgb> }   // inverse: TruncatePalette { len }
  Op::TruncatePalette { len: usize }      // inverse: AppendColors { removed colours }
  ```

- [ ] **Step 1 : écrire les tests qui échouent** (`tests/conversion.rs`)
  - `applying_gives_exactly_the_previewed_drawing` : `session.doc() == before.with_new_layer(&layer)`.
  - `one_undo_takes_back_the_layer_the_frames_and_the_colours` : `undo` → `doc() == before`
    (palette comprise) ; `redo` → le dessin appliqué.
  - `the_new_layer_is_on_top_visible_and_named` ; `missing_frames_are_added_with_their_durations`
    (dessin de 2 images de 100 ms, calque de 4 cels, `new_frames = [70, 30]`).
  - `a_layer_computed_for_another_drawing_is_refused` (palette changée entre-temps → `Err`, rien
    n'est enregistré).
  - `truncating_a_palette_still_in_use_is_refused` (op directe).
  - `after_an_undo_the_brush_keeps_its_look_with_free_colours` : pinceau sur une couleur ajoutée,
    `undo` → `brush.fg` valide et la couleur libre a le même RGB.
  - `after_an_undo_a_clip_with_removed_colours_is_dropped` : copier des cases converties, `undo`,
    `paste` → rien ne se colle, aucune panique.
  - `model.rs` : `apply_conversion` aléatoire dans les sessions aléatoires et dans `ONE_STEP` ; les
    deux tests du modèle passent.
- [ ] **Step 2 : lancer et voir échouer** — `cargo test -p asciitect_core conversion model`.
- [ ] **Step 3 : écrire** ; `apply_conversion` : `one_step` qui enregistre `AppendColors`, puis une
  `TimelineEdit::Frame` par image ajoutée (cels vides pour les calques existants), puis
  `TimelineEdit::Layer` à l'index `layers().len()`. Après chaque `undo`/`redo`, une fonction
  `validate_brush_colors` (même place que `validate_brush_glyph`) et le vidage du presse-papiers.
- [ ] **Step 4 : lancer et voir passer** — `cargo test -p asciitect_core` puis `cargo test -p asciitect_app --lib`.
- [ ] **Step 5 : commit** — `feat(core): a converted layer is applied with its colors as one undo step`

---

### Tâche 2 : les images d'un GIF et la conversion en ligne de commande

**Files:**
- Modify: `crates/asciitect_io/src/image_import.rs` (`decode_animation`)
- Modify: `crates/asciitect_cli/Cargo.toml` (dépendance `asciitect_convert`),
  `crates/asciitect_cli/src/main.rs` (`convert-reference`)
- Test: `crates/asciitect_io/tests/image_import.rs`, `crates/asciitect_cli/tests/` (test de la
  commande, comme les autres commandes du CLI)

**Interfaces:**
- Consumes: morceau 1 (`import_picture`, `ImageError`), morceau 2 (`Engine`, `Plan`, `select`,
  `converted`), tâche 1.
- Produces :
  ```rust
  pub struct AnimationFrame { pub picture: Picture, pub duration_ms: u32 }
  /// Every image of a GIF composed on its logical screen (disposal methods applied), with its
  /// duration; a PNG or JPEG gives one frame of 100 ms.
  pub fn decode_animation(bytes: &[u8]) -> Result<Vec<AnimationFrame>, ImageError>;
  ```
  `asciitect-cli convert-reference <in.asciitect> <out.asciitect> [--seed N]` : réglages par
  défaut, `Effort::Full`, couleurs `From image (16)`, calcul par `Engine::start_apply` (tâche 0),
  comme l'Apply de l'atelier ; écrit le projet avec le
  calque appliqué (`Document::with_new_layer`). Sans référence : `the project has no reference
  image`, code 1.
- [ ] **Step 1 : tests qui échouent** : `a_gif_gives_every_image_with_its_duration` (trois images,
  délais 0, 5, 20 → 100, 50, 200 ms) ; `disposal_methods_compose_the_images_as_browsers_do`
  (Keep, Background, Previous) ; `a_gif_with_too_many_images_is_refused` (1 001 images 1×1) ;
  CLI : `convert_reference_writes_the_layer_and_is_the_same_twice` (deux lancements → mêmes
  octets).
- [ ] **Step 2 : voir échouer** ; **Step 3 : écrire** ; **Step 4 : voir passer** (`cargo test -p asciitect_io -p asciitect_cli`).
- [ ] **Step 5 : commit** — `feat(io,cli): every image of a GIF is decoded, and the CLI converts a project's reference`

---

### Tâche 3 : l'atelier s'ouvre, calcule et montre le résultat sur le dessin

**Files:**
- Create: `crates/asciitect_app/src/workshop/mod.rs` (état, ouverture, fermeture, Apply/Cancel),
  `workshop/job.rs` (le `Job` du moteur), `workshop/preview.rs` (rendu du dessin d'Apply, texture,
  surlignage), `workshop/layout.rs` (fenêtre plein écran, deux colonnes, milieu interactif)
- Modify: `crates/asciitect_app/src/editor.rs` (`overlay_left: Option<f32>`, `canvas_area: Option<Rect>`),
  `crates/asciitect_app/src/view.rs` (`uncovered` reçoit aussi le bord gauche d'un panneau de
  droite), `crates/asciitect_app/src/canvas.rs` (retient sa zone ; `uncovered` à deux bords),
  `crates/asciitect_app/src/app.rs` (`Panels::workshop`, `modal_open`, requêtes),
  `crates/asciitect_app/src/reference_panel.rs` (section `Convert`), `crates/asciitect_app/Cargo.toml`
  (`asciitect_convert`)
- Test: `crates/asciitect_app/tests/ui/workshop.rs`

**Interfaces:**
- Produces :
  ```rust
  pub enum WorkshopSource { Reference, File { name: String, frames: Vec<AnimationFrame> }, Pasted { frames: Vec<AnimationFrame> } }
  #[derive(Default)] pub struct Workshop { pub is_open: bool /* … */ }
  impl Workshop {
      pub fn open(&mut self, editor: &mut Editor, source: WorkshopSource, remembered: &Remembered);
      pub fn show(&mut self, ctx: &egui::Context, editor: &mut Editor) -> Option<WorkshopEvent>;
      pub fn set_pilot(&mut self, pilot: Pilot);   // tests
  }
  pub enum WorkshopEvent { Applied, Closed }
  /// Moves the engine to a worker and back: its output is the engine itself.
  pub struct EngineJob { engine: Box<Engine> }
  impl asciitect_io::Job for EngineJob { type Output = Box<Engine>; type Error = std::convert::Infallible; }
  pub fn uncovered(area: Rect, cover_right: Option<f32>, cover_left: Option<f32>) -> Rect; // view.rs
  ```

- [ ] **Step 1 : tests qui échouent** (`tests/ui/workshop.rs`, pilote `InFrame { budget: u64::MAX }`)
  - `opening_on_the_reference_shows_the_result_on_the_drawing_and_cancel_changes_nothing` :
    pixels du canevas rendu (`window.render()`) différents avec l'atelier ouvert ; Cancel →
    `session.doc()` et `can_undo()` inchangés, rendu revenu.
  - `apply_is_one_undo_step_and_matches_the_preview` : la texture d'aperçu (exposée en test)
    égale le rendu de `doc()` après Apply ; Ctrl+Z → dessin d'avant.
  - `escape_closes_and_changes_nothing`.
  - `the_drawing_is_fitted_between_the_two_panels_and_the_view_comes_back` (comme le test du
    panneau des polices).
  - `the_latest_setting_wins_while_a_computation_runs` (pilote à petit budget, deux changements
    rapides → le résultat affiché est celui du second ; un seul `Runner` vivant).
  - `closing_during_a_computation_drops_it_and_nothing_lands_later`.
  - `a_drawing_too_large_to_convert_says_so_and_changes_nothing` (1024 × 1024 cases VGA) et
    `a_large_drawing_previews_through_a_reduced_texture` (la plus grande toile acceptée).
  - `a_click_on_the_drawing_picks_a_shade_and_draws_nothing` (`can_undo()` faux après le clic).
  - `view.rs` : `what_two_panels_leave_visible_is_the_part_between_them`.
- [ ] **Step 2 : voir échouer**.
- [ ] **Step 3 : écrire** : fenêtre `egui::Modal` à fond transparent couvrant tout l'écran ; deux
  `Frame` de `PANEL_WIDTH` (même largeur et mêmes marges que le panneau des polices) à gauche
  et à droite ; le milieu `ui.allocate_rect(milieu, Sense::click_and_drag())` gère clic, molette
  et défilement avec les fonctions de `view` (le code de `canvas::zoom_and_pan` est rendu
  partageable plutôt que copié). Aperçu : `with_new_layer` sur le dessin, rendu par les mêmes
  fonctions que `frame::display`/`render_region_as`/`render_reduced`, peint à
  `editor.view.image_rect(canvas_area, …)`. Un `Runner<EngineJob>` à la fois ; le plan suivant
  attend dans `pending`.
- [ ] **Step 4 : voir passer** ; **Step 5 : commit** — `feat(app): the conversion workshop shows its result on the drawing and applies it in one step`

---

### Tâche 4 : le panneau des réglages

**Files:**
- Create: `crates/asciitect_app/src/workshop/settings_panel.rs`, `workshop/glyph_sheet.rs`
  (planche des glyphes : clic = permis → interdit → favori → permis)
- Test: `crates/asciitect_app/tests/ui/workshop.rs`

**Interfaces:**
- Consumes: tâche 3 ; morceau 2 (`Settings`, `Locks`, `shuffled`, `GlyphChoices`, `Engine::glyphs`, `has_blocks`).
- [ ] **Step 1 : tests qui échouent** : `each_section_follows_its_setting` (chaque curseur change
  `Settings` et relance un calcul) ; `a_held_slider_previews_quickly_and_its_release_computes_fully`
  (`Effort::Preview` puis `Full`) ; `shuffle_draws_the_unlocked_sections_and_the_seed_brings_a_draw_back` ;
  `blocks_is_greyed_without_block_glyphs` (texte `This font has no block glyphs.` en infobulle) ;
  `the_glyph_sheet_bans_and_favours_by_click` ;
  `in_density_the_glyph_sheet_edits_the_ramp_and_leaves_the_bans_alone` (`Plan.ramp`) ;
  `changing_the_colour_source_or_count_clears_the_rules` ; `the_size_line_says_cells_and_pitch`
  (`120 × 60 cells · pitch native 8×16`).
- [ ] **Step 2 à 4** ; **Step 5 : commit** — `feat(app): the workshop's settings, seed, locks and glyph sheet`

---

### Tâche 5 : la nuance choisie, ses remplacements, les règles et la comparaison

**Files:**
- Create: `crates/asciitect_app/src/workshop/shade_panel.rs`
- Modify: `workshop/preview.rs` (surlignage des cases de la nuance, image d'origine en
  comparaison, avec la peinture d'image du morceau 1)
- Test: `crates/asciitect_app/tests/ui/workshop.rs`

**Interfaces:**
- Consumes: tâche 3 ; morceau 2 (`Ranked::candidates`, `Colours::nearest_to`, `Selection::cells_with`,
  `with_rule`, `Rule`, `Shade`, `rule_cells`).
- [ ] **Step 1 : tests qui échouent** : `picking_a_cell_shows_its_shade_and_lights_every_cell_that_shares_it` ;
  `a_glyph_tile_replaces_the_shade_everywhere_as_a_rule_with_its_count` ;
  `a_nearby_colour_replaces_the_foreground_or_the_background` ;
  `a_rule_cross_removes_it_and_gives_the_cells_back` ;
  `rules_stay_when_a_slider_moves` ; `a_rule_beyond_the_colour_count_counts_zero_cells` ;
  `ban_and_favourite_buttons_change_the_glyph_choices` ; `favourites_come_first_in_the_tiles` ;
  `holding_compare_shows_the_image_and_releasing_shows_the_result`.
- [ ] **Step 2 à 4** ; **Step 5 : commit** — `feat(app): the quick replacement of a shade, its rules and the hold-to-compare`

---

### Tâche 6 : GIF animé, entrées par fichier et presse-papiers, mémoire des réglages

**Files:**
- Modify: `workshop/mod.rs` (choix de l'image montrée, Apply sur toutes les images),
  `crates/asciitect_app/src/app.rs`, `app/desktop.rs`, `app/online.rs` (`Convert image…`,
  `Convert pasted image` par les chemins du morceau 1, avec `decode_animation`),
  `crates/asciitect_app/src/preferences.rs` (clés `convert-*`), `app/settings.rs`
- Test: `crates/asciitect_app/tests/ui/workshop.rs`, `preferences.rs` (tests en place)

- [ ] **Step 1 : tests qui échouent** : `a_gif_becomes_one_frame_per_image_with_its_durations`
  (spec 7, point 8) ; `the_footer_counts_the_colours_of_every_image_of_a_gif` (pas seulement de
  l'image montrée) ; `the_image_shown_can_be_chosen` ; `convert_image_reads_a_file_and_convert_pasted_image_reads_the_clipboard`
  (faux sélecteur, faux navigateur) ; `the_workshop_reopens_with_its_last_settings_locks_seed_and_glyph_choices` ;
  préférences : clés `convert-*` écrites et relues, valeurs fausses → défauts.
- [ ] **Step 2 à 4** ; **Step 5 : commit** — `feat(app): animated GIFs, conversion from a file or the clipboard, and remembered workshop settings`

---

### Tâche 7 : « rien ne bouge », banc Edge, vérification, compte rendu

**Files:**
- Modify: `crates/asciitect_app/tests/ui/workshop.rs` (stabilité), `packaging/web-bench/files.mjs`
  (un scénario), ce plan (« État »), `CLAUDE.md` (point 8 b : fait, où, ce qui reste à l'œil)

- [ ] **Step 1 : tests de stabilité** : `nothing_moves_in_the_panels_when_a_shade_is_picked_a_method_changes_or_a_computation_runs`
  (rects des boutons des deux panneaux égaux sur quatre images, comme les autres tests de
  stabilité du projet).
- [ ] **Step 2 : scénario Edge** `a reference is converted in the page exactly as asciitect-cli converts it` :
  ouvrir le projet du banc du morceau 1 (avec référence), `Convert reference…`, `Apply`, Ctrl+S ;
  le fichier téléchargé est identique, octet pour octet, à
  `asciitect-cli convert-reference <le projet> <sortie>` (spec 7, points 3 et 10 : même calcul
  dans le navigateur et sur le bureau).
- [ ] **Step 3 : vérification complète** : `PASS`.
- [ ] **Step 4 : « État »** et `CLAUDE.md`, puis **commit** — `test(web): a conversion in Edge gives the CLI's cells, byte for byte`

---

## État

(À remplir à l'exécution.)
