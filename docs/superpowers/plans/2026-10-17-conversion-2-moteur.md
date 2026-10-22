# Conversion d'image, morceau 2 : le moteur — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** une crate pure, `asciitect_convert`, transforme des images RGBA en cases : glyphe,
couleur de trait, couleur de fond. Elle calcule sur la police du dessin et au pas du dessin, natif
ou carré. Elle offre quatre méthodes (Shape, Density, Edges, Blocks), les réglages de la spec, les
couleurs de la palette ou tirées de l'image, une trame entre cases, des variantes tirées par une
graine, les glyphes interdits ou favoris et les règles de remplacement. Le calcul avance pas à pas,
sans horloge ni fil ; à mêmes entrées, il donne les mêmes cases sur le bureau et dans le
navigateur. Ce morceau n'a pas d'interface ; l'atelier (morceau 3) le branchera.

**Architecture :**
- `crates/asciitect_convert`, qui ne dépend que de `asciitect_core`. Il ne lit aucun fichier et ne
  connaît pas egui. Il reçoit les images déjà décodées (`Source`, indépendant du `Picture` du
  morceau 1 : les deux morceaux se construisent l'un sans l'autre).
- Une chaîne d'étages mis en cache (recherche 8.3) : E1 échantillonnage → E2 réglages d'image
  (OKLab) → couleurs → E4 classement (les 8 meilleurs candidats par case) → sélection et règles.
  `Engine::set` ne refait que les étages dont une entrée a changé. La sélection est synchrone et
  bon marché ; le reste avance par `Engine::step`, dont l'application fera un `Job`.
- Calculs en `f32`, dans un ordre fixe, avec seulement `+ − × ÷` et `sqrt`, qui sont exacts au
  sens IEEE sur x86_64 comme en wasm32. Les puissances et la racine cubique sont écrites à la main
  (spec 6, déterminisme). Aucune table de hachage.

**Outils :** Rust 1.98. Aucune dépendance de production. En dev : `asciitect_core` (feature
`testing`), `asciitect_render` (rendus des tests d'aller-retour), `asciitect_io` (police VGA 8×16
de la bibliothèque, pour la sonde).

**Spec :** `docs/superpowers/specs/2026-10-17-conversion-image-design.md`, parties 5.2, 5.3, 6 et 7
(points 1 à 6 et 9). Recherche : `research_notes/Conversion image vers ASCII/recherche.md`,
parties 4, 8 et 9.

**Branche :** `conversion-image`, worktree
`C:\Users\micka\Desktop\Asciitect\.claude\worktrees\conversion-image`. Mêmes règles que le
morceau 1 : ne jamais toucher au dépôt principal, ne rien pousser ni fusionner. Ce morceau ne
touche que `crates/asciitect_convert`, `Cargo.lock` (le paquet nouveau) et ce plan.

## Global Constraints

- **Frontières** : `asciitect_convert` dépend de `asciitect_core` seul. Aucune entrée-sortie,
  aucun fil, aucune horloge, aucune `HashMap`/`HashSet` (`BTreeMap`/`BTreeSet` ou vecteurs triés).
- **Déterminisme** : pas de `powf`, `powi`, `exp`, `ln`, `cbrt`, `mul_add`, ni d'intrinsèque ;
  `sqrt` est permis. Sommes dans un ordre fixe (pixels dans l'ordre des lignes). Tout ex aequo
  se départage par un ordre total écrit (coût, puis rang du glyphe, puis fg, puis bg).
- **Couleurs** : moyennes en lumière linéaire (sRGB → linéaire par table de 256), comparaisons en
  OKLab. Une couleur générée se ramène en sRGB 8 bits par la table inverse.
- **Pas** : la case comparée est celle de `CellGeometry::of(font, shape)` ; en carré, le masque
  est complété de fond par `CellGeometry::glyph_pixel`, **exactement** la règle du rendu.
- **Case vide** : une case dont la couverture moyenne (alpha × part couverte par l'image) est
  sous 0,5 reste vide (`None`). Toute case non vide a un fond : `Cell { ink, bg: Some(_) }`.
- **Candidats** : chaque case garde ses 8 meilleurs candidats (`TOP = 8`), plus le meilleur de
  chaque glyphe favori. Le candidat « aplat » (pas de glyphe, fond seul) est toujours évalué. En
  Shape, Blocks et Edges, les glyphes au masque vide ou plein (dans la case complétée) ne sont pas
  candidats : ils doublent l'aplat.
- **Réglages et défauts** (spec 5.2, recherche 9.3) :

  | Réglage | Champ | Bornes | Défaut |
  |---|---|---|---|
  | Méthode | `method` | Shape, Density, Edges, Blocks | Shape |
  | Luminosité | `brightness: i8` | −100..=100 | 0 |
  | Contraste | `contrast: i8` | −100..=100 | 0 |
  | Gamma (dixièmes) | `gamma: u8` | 2..=50 | 10 |
  | Netteté | `sharpen: u8` | 0..=100 | 0 |
  | Détail ↔ Texture | `texture: u8` | 0..=100 | 50 |
  | Couleurs | `colours` | `Drawing`, `FromImage(n)` avec n de 2 à 64 | `FromImage(16)` |
  | Trame | `dither: u8` | 0..=100 | 0 |
  | Variantes | `variants: u8` | 0..=100 | 0 |
  | Seuil des contours | `edge_threshold: u8` | 0..=100 | 30 |
  | Graine | `seed: u32` | tout | 0 |

- **Cadenas** : par section, comme la maquette : Method (méthode et seuil des contours), Image
  (luminosité, contraste, gamma, netteté, détail ↔ texture), Colours, Dither (trame et
  variantes). Le dé tire les sections non verrouillées.
- **« From image »** : au plus n couleurs, rangées par clarté OKLab croissante ; une règle désigne
  une couleur par ce rang. À la sortie, seules les couleurs **utilisées** et **absentes** de la
  palette du dessin s'ajoutent, dans cet ordre : jamais plus de n entrées (spec 7, point 6).
- **Unités de coût** : calibrées par la sonde (tâche 4) pour qu'un million d'unités prenne
  environ 8,5 ms sur le bureau, comme le reste du projet (`work.rs`). `STEP_UNITS = 600_000` :
  un pas s'arrête dès qu'il l'atteint, donc un pas coûte au plus `STEP_UNITS` plus le coût d'une
  seule case.
- Code et commentaires en anglais (`//! ROLE:`, `WHY:`), documentation en français. Cargo
  depuis l'outil PowerShell seulement. Un commit par tâche, terminé par
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. `cargo fmt --all` et
  `cargo clippy --workspace --all-targets -- -D warnings` propres à chaque commit.

## Review Focus

1. **Une image entièrement transparente, ou plus petite qu'une case** : aucune case, aucune
   couleur, aucune division par zéro, aucune panique. Tâches 2 et 5.
2. **Une police dont aucun glyphe n'est utilisable** (tous vides ou pleins) ou **sans glyphe de
   bloc** pour Blocks : le résultat n'a que des aplats ; `has_blocks()` le dit. Tâches 3 et 5.
3. **Une palette du dessin d'une seule couleur, ou de milliers** : la liste courte de couleurs
   d'une case reste correcte ; le temps reste borné (la sonde mesure 1 000 couleurs). Tâches 3
   et 4.
4. **Une case de couleur unie au milieu d'un dégradé** (le piège des aplats et des bandes) :
   les tests de la tâche 3 et de la tâche 6 le fixent.
5. **Un GIF de nombreuses images avec « From image »** : une seule palette pour toutes les
   images, et une case identique dans deux images reçoit la même nuance. Tâches 5 et 8.

---

### Tâche 1 : la crate, les maths déterministes et l'échantillonnage

**Files:**
- Create: `crates/asciitect_convert/Cargo.toml`, `src/lib.rs`, `src/math.rs`, `src/sample.rs`
- Modify: `Cargo.lock` (le paquet nouveau)
- Test: modules `tests` de `math.rs` et `sample.rs`

**Interfaces:**
- Produces :
  ```rust
  // math.rs (pub(crate) sauf mention)
  pub fn srgb_to_linear(v: u8) -> f32;               // table de 256, construite avec `pow`
  pub fn linear_to_srgb(v: f32) -> u8;               // inverse exacte sur la table (recherche dichotomique des milieux)
  pub fn pow(x: f32, y: f32) -> f32;                 // x ≥ 0 ; exp2(y·log2 x) écrits à la main
  pub fn cbrt(x: f32) -> f32;                        // signe gardé ; estimation par les bits puis Newton
  pub fn to_oklab(linear: [f32; 3]) -> [f32; 3];
  pub fn from_oklab(lab: [f32; 3]) -> [f32; 3];      // vers linéaire, non borné
  // sample.rs
  #[derive(Clone)] pub struct Source { pub width: u32, pub height: u32, pub rgba: std::sync::Arc<[u8]> }
  /// Where a source lies over the drawing, in drawing pixels.
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Area { pub x: i32, pub y: i32, pub width: u32, pub height: u32 }
  pub(crate) struct Samples { pub cols: u32, pub rows: u32, pub cell_w: u32, pub cell_h: u32,
      /// Straight linear RGB per drawing pixel, row-major over the whole drawing.
      pub linear: Vec<[f32; 3]>, pub alpha: Vec<f32> }
  pub(crate) fn sample(source: &Source, area: Area, cols: u32, rows: u32, cell_w: u32, cell_h: u32) -> Samples;
  ```

- [ ] **Step 1 : écrire les tests qui échouent**
  - `math.rs` : `pow_matches_the_standard_library` (x de 0 à 1 par 1/1000, y ∈ {0,1 ; 0,4167 ;
    1 ; 2,4 ; 5} : écart ≤ 2e-6 en relatif, `pow(0, y) == 0`) ;
    `cbrt_matches_the_standard_library` (−8 à 8, écart ≤ 1e-6 relatif) ;
    `srgb_round_trips_exactly` (`linear_to_srgb(srgb_to_linear(v)) == v` pour les 256 valeurs) ;
    `oklab_matches_the_reference_values` (blanc → (1, 0, 0) à 1e-4 ; les valeurs publiées
    d'Ottosson pour le rouge, le vert et le bleu sRGB purs à 1e-3) ;
    `oklab_round_trips` (`from_oklab(to_oklab(c))` à 1e-5 sur 1 000 couleurs).
  - `sample.rs` : `a_one_to_one_area_copies_the_pixels` (source 16×16, aire (0, 0, 16, 16),
    2×1 cases de 8×16 → linéaire égal à `srgb_to_linear` de chaque pixel, à 1 ulp) ;
    `pixels_outside_the_picture_are_transparent` (aire décalée de (8, 0)) ;
    `a_halved_picture_averages_four_pixels_in_linear_light` ;
    `a_transparent_pixel_does_not_tint_its_neighbours` (moyenne pondérée par alpha) ;
    `an_area_of_any_size_or_place_never_panics` (aires de largeur 1, très grandes, négatives).

- [ ] **Step 2 : lancer et voir échouer** — `cargo test -p asciitect_convert`.

- [ ] **Step 3 : écrire la crate**
  - `Cargo.toml` : `[dependencies] asciitect_core = { path = "../asciitect_core" }` ; dev :
    `asciitect_core` (feature `testing`), `asciitect_render`, `asciitect_io`.
  - `log2` : mantisse et exposant tirés des bits (`to_bits`), polynôme sur [1, 2) ; `exp2` :
    partie entière par les bits, polynôme sur [0, 1). Degrés choisis pour tenir 2e-6.
  - Échantillonnage séparable, filtre « boîte » exact : pour chaque colonne du dessin, la liste
    des colonnes de la source qu'elle recouvre avec leur poids, en entiers (`u64`) ; idem pour
    les lignes. Couleur = Σ w·a·lin / Σ w·a ; alpha = Σ w·a / Σ w ; hors de l'image, poids nul.

- [ ] **Step 4 : lancer et voir passer** — `cargo test -p asciitect_convert`.

- [ ] **Step 5 : commit** — `feat(convert): a pure crate samples a picture over the drawing in linear light, with deterministic color math`

---

### Tâche 2 : la table des glyphes et les réglages d'image (E2)

**Files:**
- Create: `crates/asciitect_convert/src/glyphs.rs`, `src/adjust.rs`, `src/settings.rs`
- Test: leurs modules `tests`

**Interfaces:**
- Consumes: tâche 1.
- Produces :
  ```rust
  // glyphs.rs
  #[derive(Clone, Debug, PartialEq, Eq)] pub struct GlyphInfo { pub id: GlyphId, pub ch: Option<char>, /** Lit pixels in the cell. */ pub ink: u32 }
  pub(crate) struct GlyphTable { /* cell_w, cell_h, pixels, words, entries */ }
  impl GlyphTable {
      pub fn new(font: &Font, shape: CellShape) -> Self;   // tous les glyphes, dans l'ordre de la police
      pub fn infos(&self) -> &[GlyphInfo];
      pub fn bits(&self, index: usize) -> &[u64];           // masque complété, ligne par ligne
      pub fn quarter_cover(&self, index: usize) -> [f32; 4];// part allumée de chaque quart
      pub fn quarter_pixels(&self) -> [u32; 4];
      pub fn is_block(&self, index: usize) -> bool;         // `ch` dans BLOCK_CHARS
  }
  pub const BLOCK_CHARS: &str = "█▀▄▌▐▖▗▘▙▚▛▜▝▞▟";
  // settings.rs
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Method { Shape, Density, Edges, Blocks }
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum ColourSource { Drawing, FromImage(u8) }
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Settings { pub method: Method, pub brightness: i8,
      pub contrast: i8, pub gamma: u8, pub sharpen: u8, pub texture: u8, pub colours: ColourSource,
      pub dither: u8, pub variants: u8, pub edge_threshold: u8, pub seed: u32 }
  impl Default for Settings  // la table des Global Constraints
  impl Settings { /** Clamps every field to its bounds. */ pub fn clamped(self) -> Self; }
  #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub struct Locks { pub method: bool, pub image: bool, pub colours: bool, pub dither: bool }
  // adjust.rs
  pub(crate) struct Adjusted { pub lab: Vec<[f32; 3]>, pub alpha: Vec<f32> }   // même découpage que Samples
  pub(crate) fn adjust(samples: &Samples, settings: &Settings) -> Adjusted;
  ```
  Quarts : colonnes `[0, cell_w/2)` et `[cell_w/2, cell_w)`, lignes de même ; ordre haut-gauche,
  haut-droit, bas-gauche, bas-droit.

- [ ] **Step 1 : écrire les tests qui échouent**
  - `glyphs.rs` : `a_native_mask_is_the_glyph` ; `a_square_mask_is_padded_like_the_render`
    (police 7×16 → case 16×16, colonnes 0 à 3 et 11 à 15 éteintes, comme
    `CellGeometry::glyph_pixel`) ; `quarters_cover_what_they_hold` (`▀` en 8×16 →
    `[1, 1, 0, 0]`) ; `block_glyphs_are_found_by_their_character`.
  - `adjust.rs` : `neutral_settings_change_nothing` (L, a, b égaux à `to_oklab` des pixels) ;
    `brightness_moves_lightness` (+100 → L + 0,5, borné à 1) ;
    `contrast_spreads_around_the_middle` ; `gamma_brightens_above_one`
    (gamma 20 → `L' = pow(L, 0.5)`) ; `sharpen_raises_an_edge` (un échelon gagne en écart
    après netteté 100).
  - `settings.rs` : `defaults_are_those_of_the_spec` ; `clamped_keeps_every_field_in_bounds`.

- [ ] **Step 2 : lancer et voir échouer** — `cargo test -p asciitect_convert`.

- [ ] **Step 3 : écrire les trois modules**
  - Ordre des réglages, sur L seulement (a et b inchangés) : netteté
    `L' = L + (sharpen/100)·1,5·(L − moyenne 3×3 de L)` (bords répétés, sur toute l'image du
    dessin), puis luminosité `L += brightness/200`, contraste `L = 0,5 + (L − 0,5)·(1 +
    contrast/100)`, gamma `L = pow(L, 10/gamma)`, chaque fois borné à [0, 1].

- [ ] **Step 4 : lancer et voir passer**.

- [ ] **Step 5 : commit** — `feat(convert): the glyph table follows the cell pitch and image settings act on OKLab lightness`

---

### Tâche 3 : le classement Shape, en formule fermée

**Files:**
- Create: `crates/asciitect_convert/src/colours.rs` (type `Colours`, palette du dessin,
  recherches du plus proche), `src/rank.rs` (statistiques de case, coût, classement)
- Create: `crates/asciitect_convert/tests/round_trip.rs`
- Test: modules `tests` de `rank.rs`

**Interfaces:**
- Consumes: tâches 1 et 2.
- Produces :
  ```rust
  // colours.rs
  #[derive(Clone, Debug, PartialEq)] pub struct Colours { /* rgb: Vec<Rgb>, lab: Vec<[f32; 3]> */ }
  impl Colours {
      pub fn drawing(palette: &[Rgb]) -> Self;
      pub fn rgb(&self) -> &[Rgb];
      pub fn len(&self) -> usize;
      /// The `count` entries nearest to entry `of` in OKLab, `of` first.
      pub fn nearest_to(&self, of: u16, count: usize) -> Vec<u16>;
  }
  // rank.rs
  #[derive(Clone, Copy, Debug, PartialEq)] pub struct Candidate {
      /// `None` is the flat candidate: no glyph, background only (then `fg == bg`).
      pub glyph: Option<GlyphId>, pub fg: u16, pub bg: u16, pub cost: f32 }
  pub const TOP: usize = 8;
  pub(crate) struct CellRank { pub candidates: Vec<Candidate> /* best first */, pub flat: u16 }
  pub(crate) fn rank_cell_shape(cell: &CellPixels, table: &GlyphTable, glyphs: &[usize],
      favourites: &[usize], colours: &Colours, texture: u8) -> CellRank;
  pub(crate) fn direct_cost(cell: &CellPixels, mask: &[bool], fg: [f32; 3], bg: [f32; 3], texture: u8) -> f32; // tests seulement
  ```
  `CellPixels` : les pixels OKLab d'une case, en ordre de lignes, et ses quarts.

- [ ] **Step 1 : écrire les tests qui échouent**
  - `rank.rs`, `the_closed_form_cost_is_the_direct_cost` (spec 7, point 2) : 200 tirages (case
    8×16 et 16×16 aléatoires, glyphe aléatoire, deux couleurs, texture 0, 50, 100) → le coût du
    classement égale `direct_cost` à 1e-4 près en relatif.
  - `the_free_colours_are_the_best_ones` : pour 200 tirages, écarter l'optimum libre F* ou B* de
    ±0,01 sur l'un des trois axes n'abaisse jamais `direct_cost`.
  - `round_trip.rs`, `a_rendered_drawing_converts_back_to_the_same_pixels` (spec 7, point 1) :
    polices inventées 8×16 et 7×9 (masques aléatoires, glyphes doubles et complémentaires
    compris), dessin 12×6 aléatoire dont chaque case a un fond, palette du dessin de 6 couleurs,
    natif puis carré ; `asciitect_render::render_grid` → `Source` ; aire 1:1 ; classement de
    tous les glyphes, texture 50 ; meilleur candidat de chaque case → grille → `render_grid` →
    **mêmes octets RGBA**.
  - `a_gradient_is_drawn_with_letters_not_flats` (anti-but « aplats ») : dégradé horizontal
    noir → blanc sur 40×4 cases 8×16, palette du dessin `[noir, blanc]`, texture 50 : dans les 20
    colonnes du milieu, moins de 20 % d'aplats ; à texture 0, plus de 80 % (c'est la raison du
    curseur).
  - `a_one_colour_palette_gives_flats_only` et `a_font_without_usable_glyph_gives_flats_only`.

- [ ] **Step 2 : lancer et voir échouer**.

- [ ] **Step 3 : écrire le classement**

  Pour une case de N pixels `x_i` (OKLab), quarts `Q_k` de `n_k` pixels, `τ = texture/100`,
  `wd = 1 − τ`, `wt = τ` :
  ```
  S = Σx_i ; Qs = Σ|x_i|² ; S_k = Σ_{i∈Q_k} x_i ; μ = S/N
  coût(F, B) = [ wd·Σ_i |x_i − (B + (F−B)·m_i)|² + wt·Σ_k n_k·|S_k/n_k − (B + (F−B)·p_k)|² ] / N
  ```
  C'est un problème de moindres carrés en (F, B), le même pour chaque canal :
  ```
  a11 = wd·n_m + wt·Σ n_k p_k²      a12 = wt·Σ n_k p_k (1−p_k)      a22 = wd·(N−n_m) + wt·Σ n_k (1−p_k)²
  S_m = Σ_{m_i=1} x_i  (seule somme qui dépend du glyphe et des pixels)
  T_F = Σ_k p_k·S_k     b_F = wd·S_m + wt·T_F     b_B = wd·(S − S_m) + wt·(S − T_F)
  c   = wd·Qs + wt·Σ_k |S_k|²/n_k
  coût(F, B) = ( Σ_canaux [a11·F² + 2·a12·F·B + a22·B² − 2·(b_F·F + b_B·B)] + c ) / N
  optimum libre : det = a11·a22 − a12² ; si det ≤ 1e-9·(a11+a22)², F* = B* = μ ;
                  sinon F* = (a22·b_F − a12·b_B)/det, B* = (a11·b_B − a12·b_F)/det
  ```
  - Liste courte de la case : sépare les pixels en deux groupes (pixel le plus loin de `x_0`,
    puis le plus loin de celui-là : chaque pixel va au plus proche des deux) ; liste = 4 couleurs
    les plus proches de μ ∪ 2 les plus proches de la moyenne de chaque groupe, sans doublon.
  - Pour chaque glyphe : F ∈ les 2 couleurs de la liste les plus proches de F*, B ∈ les 2 les
    plus proches de B* ; garder la paire de coût le plus bas. Si F = B, le candidat devient
    l'aplat de cette couleur. `flat` = la couleur la plus proche de μ.
  - Candidats triés par (coût, rang du glyphe, aplat d'abord, fg, bg) ; garder `TOP`, plus le
    meilleur de chaque favori absent.
  - Somme masquée par les bits allumés (`trailing_zeros` sur les mots), trois canaux.

- [ ] **Step 4 : lancer et voir passer** — `cargo test -p asciitect_convert`.

- [ ] **Step 5 : commit** — `feat(convert): the Shape ranking weighs detail and texture in closed form and converts a rendering back exactly`

---

### Tâche 4 : la sonde de mesure et la présélection

**Files:**
- Create: `crates/asciitect_convert/examples/probe.rs`
- Create: `crates/asciitect_convert/src/preselect.rs`
- Modify: `crates/asciitect_convert/src/rank.rs` (unités de coût), ce plan (section « État » :
  les mesures et les valeurs retenues)

**Interfaces:**
- Consumes: tâches 1 à 3.
- Produces :
  ```rust
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Effort { Preview, Full }
  pub const PREVIEW_GLYPHS: usize;          // décidé par la sonde
  pub const FULL_GLYPHS: Option<usize>;     // None = tous les glyphes ; décidé par la sonde
  pub(crate) fn preselect(cell: &CellPixels, table: &GlyphTable, allowed: &[usize], colours: &Colours, texture: u8, keep: usize) -> Vec<usize>;
  /// Units charged for one cell ranked with `glyphs` glyphs, of which `exact` are evaluated
  /// exactly; calibrated by the probe.
  pub(crate) fn cell_units(pixels: u32, glyphs: usize, exact: usize) -> u64;
  ```

- [ ] **Step 1 : écrire la sonde** `examples/probe.rs` : police « VGA 8×16 » de
  `asciitect_io::builtin_fonts()`, image synthétique 960×960 déterministe (dégradés, disques,
  bruit d'un LCG), 120×60 cases. Elle imprime, en millisecondes, la médiane de 5 passages :
  échantillonnage, réglages, k-means 16 (tâche 5 : laisser la ligne vide d'ici là),
  classement avec 8, 16, 32, 64 glyphes exacts présélectionnés, classement de tous les glyphes,
  et classement de tous les glyphes avec une palette du dessin de 1 000 couleurs.
- [ ] **Step 2 : lancer** `cargo run --release -p asciitect_convert --example probe` et recopier
  les mesures dans « État ».
- [ ] **Step 3 : fixer les valeurs**, et les écrire dans « État » avec leur raison :
  - `PREVIEW_GLYPHS` : le plus grand de 8, 16, 32 dont le classement tient en 15 ms ;
  - `FULL_GLYPHS` : `None` si le classement de tous les glyphes tient en 120 ms, sinon le plus
    grand de 32, 64, 128 qui y tient ;
  - `cell_units` : coefficients tels qu'un million d'unités dure 8,5 ms (± 30 %) sur les mesures.
- [ ] **Step 4 : écrire les tests qui échouent** :
  - `preselection_keeps_the_glyph_of_a_rendered_cell` : sur le dessin aléatoire du test
    d'aller-retour, `preselect(.., keep = PREVIEW_GLYPHS)` contient un glyphe de même rendu que
    celui d'origine, dans chaque case non unie.
  - `the_round_trip_holds_with_the_full_effort` : `round_trip.rs` refait avec `Effort::Full`.
  - `cell_units_grow_with_the_work`.
- [ ] **Step 5 : écrire `preselect.rs`** : bits de la case = groupe de chaque pixel (la séparation
  en deux groupes de la tâche 3) ; `forme = min(h, N − h)/N` avec `h = popcount(bits XOR
  masque)` ; `densité = min(|p_g − t|, |p_g − (1 − t)|)` avec `p_g = ink/N` et `t` la position de
  μ entre ses deux couleurs les plus proches (projection bornée à [0, 1]) ; score `wd·forme +
  wt·densité` ; garder les `keep` plus bas (ex aequo par rang du glyphe).
- [ ] **Step 6 : lancer et voir passer**, puis commit — `perf(convert): a measured preselection keeps the live preview within its budget`

---

### Tâche 5 : couleurs tirées de l'image et méthodes Density, Edges, Blocks

**Files:**
- Modify: `crates/asciitect_convert/src/colours.rs` (k-means)
- Create: `crates/asciitect_convert/src/methods.rs` (Density, Edges ; Blocks est Shape restreint)
- Modify: `examples/probe.rs` (ligne k-means)
- Test: modules `tests`

**Interfaces:**
- Consumes: tâches 1 à 4.
- Produces :
  ```rust
  impl Colours {
      /// At most `n` colours drawn from the opaque pixels of every frame, sorted by OKLab
      /// lightness (then a, then b), no two equal once in sRGB.
      pub(crate) fn from_image(frames: &[&Adjusted], n: u8) -> Self;
  }
  pub(crate) fn rank_cell_density(cell: &CellPixels, ramp: &[usize], table: &GlyphTable, colours: &Colours) -> CellRank;
  pub(crate) fn rank_cell_edges(cell: &CellPixels, edges: &[f32], threshold: u8, table: &GlyphTable, glyphs: &[usize], colours: &Colours) -> CellRank;
  pub(crate) fn edge_map(adjusted: &Adjusted, width: u32, height: u32) -> Vec<f32>;
  ```

- [ ] **Step 1 : écrire les tests qui échouent**
  - `from_image_never_gives_more_than_n_colours` (spec 7, point 6 ; n = 2, 16, 64 ; image de 3
    couleurs → 3 couleurs pour n = 16) ; `from_image_is_sorted_by_lightness` ;
    `a_transparent_image_gives_no_colour` ; `the_colours_of_an_animation_come_from_all_its_frames`
    (deux images, l'une rouge, l'autre bleue, n = 2 → rouge et bleu).
  - `density_inks_more_as_the_image_lightens` (spec 7, point 5) : dégradé horizontal → encre du
    glyphe choisi non décroissante le long de la ligne.
  - `edges_draw_a_vertical_line_with_a_vertical_glyph` : trait vertical clair sur fond sombre,
    police VGA 8×16 → le glyphe choisi sur le trait a son encre dans une seule colonne de
    largeur ≤ 2 ; les cases sans bord sont des aplats de la couleur la plus sombre.
  - `blocks_only_use_block_glyphs` et `blocks_are_unavailable_without_block_glyphs`.
- [ ] **Step 2 : lancer et voir échouer**.
- [ ] **Step 3 : écrire**
  - k-means en OKLab : échantillons = pixels d'alpha ≥ 0,5 de toutes les images, un sur
    `ceil(total / 65 536)` dans l'ordre (image, ligne, colonne) ; départ = échantillons triés par
    L (stable) pris aux rangs `⌊(j + 0,5)·len/n⌋` ; 12 itérations de Lloyd, sommes en `f64`,
    ex aequo vers l'indice le plus bas, un groupe vide garde son centre ; puis conversion en
    sRGB, doublons retirés (le premier reste), tri par clarté.
  - Density : rampe = glyphes permis triés par encre croissante (aplat en tête) ; fond = la
    couleur la plus sombre ; trait = la plus proche de μ ; rang visé
    `round(clamp((L_μ − L_fond)/(1 − L_fond)) × (len − 1))` ; candidats = les 8 glyphes de la
    rampe les plus proches de ce rang, coût = écart d'encre au rang visé.
  - Edges : Sobel sur L (bords répétés), `e = clamp(|∇L| / 0,25, 0, 1)` ; case dont le max de `e`
    est sous `threshold/100` → aplat de la couleur la plus sombre ; sinon coût
    `Σ (e_i − m_i)²` (même somme masquée, un canal), trait = couleur la plus proche de la moyenne
    des pixels pondérée par `e`, fond = la plus sombre.
  - Blocks : Shape sur les seuls glyphes `is_block`.
- [ ] **Step 4 : lancer et voir passer** ; relancer la sonde et noter la ligne k-means dans
  « État ».
- [ ] **Step 5 : commit** — `feat(convert): colors drawn from the image and the Density, Edges and Blocks methods`

---

### Tâche 6 : la trame entre cases, les variantes et le dé

**Files:**
- Create: `crates/asciitect_convert/src/dither.rs`, `src/seed.rs`
- Modify: `crates/asciitect_convert/src/settings.rs` (`shuffled`)
- Test: modules `tests`

**Interfaces:**
- Produces :
  ```rust
  /// Lightness added to every pixel of cell (x, y) before it is ranked: an ordered 4×4 Bayer
  /// pattern, the same in every frame of an animation.
  pub(crate) fn offset(dither: u8, x: u32, y: u32) -> f32;   // (dither/100)·0,12·((B4[y&3][x&3] + 0,5)/16 − 0,5)
  pub(crate) struct SplitMix64(u64);                          // next_u64, below(n)
  pub(crate) fn cell_hash(seed: u32, x: u32, y: u32) -> u64;
  impl Settings {
      /// Draws every section not locked from `seed`; locked sections keep their values. Each
      /// section is drawn even when locked, so a lock never changes what the others get.
      pub fn shuffled(&self, seed: u32, locks: Locks, has_blocks: bool) -> Settings;
  }
  ```
  Tirages, dans cet ordre : méthode (uniforme parmi celles offertes) et seuil des contours
  10..=60 ; luminosité −30..=30, contraste −20..=60, gamma 7..=15, netteté 0..=60, texture
  20..=90 ; couleurs : `Drawing` une fois sur quatre, sinon `FromImage(n)` avec n parmi
  4, 6, 8, 12, 16, 24, 32 ; trame 0..=100, variantes 0..=50. `seed` reçoit la graine.

- [ ] **Step 1 : écrire les tests qui échouent**
  - `the_same_seed_draws_the_same_settings` et `a_lock_keeps_its_section_and_leaves_the_others_as_drawn`
    (mêmes valeurs pour les sections libres avec et sans le cadenas d'une autre).
  - `the_dither_offset_averages_to_zero_over_a_tile` et `the_dither_is_the_same_in_every_frame`.
  - `dither_breaks_the_bands_of_a_gradient` (anti-but « bandes ») : une ligne de 64 cases en
    dégradé lent, palette `[noir, gris, blanc]`, Shape : à trame 100, la plus longue suite de
    nuances identiques est plus courte qu'à trame 0, et la clarté moyenne par groupe de 8 cases
    suit mieux le dégradé.
  - `cell_hash_is_stable` (valeurs fixées par le test pour trois entrées).
- [ ] **Step 2 : lancer et voir échouer**.
- [ ] **Step 3 : écrire** ; la trame s'applique aux statistiques de la case (L de S, S_k, S_m
  décalés de `n·δ`, Qs de `2δ·S_L + N·δ²`), sans recopier les pixels.
- [ ] **Step 4 : lancer et voir passer**.
- [ ] **Step 5 : commit** — `feat(convert): an ordered dither between cells, seeded variants and a dice with locks`

---

### Tâche 7 : la sélection, les glyphes interdits ou favoris et les règles

**Files:**
- Create: `crates/asciitect_convert/src/select.rs`, `src/output.rs`
- Test: modules `tests`

**Interfaces:**
- Consumes: tâches 3, 5, 6.
- Produces :
  ```rust
  #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
  pub struct Shade { pub glyph: Option<GlyphId>, pub fg: u16, pub bg: u16 }  // aplat : glyph None et fg == bg
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Rule { pub from: Shade, pub to: Shade }
  #[derive(Clone, Debug, Default, PartialEq, Eq)] pub struct GlyphChoices { /* banned, favourite: BTreeSet<GlyphId> */ }
  impl GlyphChoices { pub fn ban(&mut self, id: GlyphId); pub fn favour(&mut self, id: GlyphId);
      pub fn allow(&mut self, id: GlyphId); pub fn is_banned(&self, id: GlyphId) -> bool; pub fn is_favourite(&self, id: GlyphId) -> bool; }
  pub struct Choices<'a> { pub glyphs: &'a GlyphChoices, pub rules: &'a [Rule], pub variants: u8, pub seed: u32 }
  pub const FAVOURITE_TOLERANCE: f32 = 0.15;
  pub struct Ranked { /* cols, rows, cells: Vec<Option<CellRank>> */ }
  impl Ranked { pub fn candidates(&self, x: u32, y: u32) -> &[Candidate]; }
  pub struct Selection { /* cols, rows, shades: Vec<Option<Shade>>, rule_cells: Vec<u32> */ }
  impl Selection {
      pub fn shade(&self, x: u32, y: u32) -> Option<Shade>;
      pub fn cells_with(&self, shade: Shade) -> Vec<(u32, u32)>;
      /// Cells each rule changed, in the order of the rules.
      pub fn rule_cells(&self) -> &[u32];
  }
  pub fn select(ranked: &Ranked, choices: &Choices) -> Selection;
  /// A rule list where `rule` replaces any rule with the same `from`.
  pub fn with_rule(rules: &[Rule], rule: Rule) -> Vec<Rule>;
  pub struct Converted { pub colors: Vec<Rgb>, pub grids: Vec<Grid> }
  /// One grid per selection; colours of `colours` used and absent from `palette` are
  /// appended after it, in the order of `colours`.
  pub fn converted(selections: &[&Selection], colours: &Colours, palette: &[Rgb]) -> Converted;
  ```

- [ ] **Step 1 : écrire les tests qui échouent**
  - `a_banned_glyph_gives_way_to_the_next_candidate` et
    `a_cell_whose_candidates_are_all_banned_becomes_its_flat`.
  - `banning_then_allowing_gives_the_first_result_back` et
    `adding_then_removing_a_rule_gives_the_first_result_back` (spec 7, point 4, côté sélection).
  - `a_favourite_wins_when_nearly_as_good` (coût ≤ meilleur × 1,15 → choisi ; au-delà → non).
  - `variants_zero_takes_the_best_and_a_seed_always_gives_the_same_variants`.
  - `a_rule_replaces_its_shade_everywhere_and_counts_its_cells` ; `a_new_rule_for_the_same_shade_replaces_the_old`.
  - `converted_appends_only_the_colours_used_and_missing` (une couleur déjà dans la palette du
    dessin n'est pas ajoutée ; ordre gardé) ; `every_filled_cell_has_a_background`.
- [ ] **Step 2 : lancer et voir échouer**.
- [ ] **Step 3 : écrire** : pour chaque case, candidats sans les glyphes interdits ; aucun →
  aplat `flat` ; favori de coût ≤ `meilleur × (1 + FAVOURITE_TOLERANCE) + 1e-4` → le moins cher
  de ces favoris ; sinon, avec `v = variants/100`, éligibles = coût ≤ `meilleur × (1 + 0,5·v) +
  1e-3·v`, choisi = `éligibles[cell_hash(seed, x, y) % len]` ; puis la règle dont `from` est la
  nuance obtenue, s'il y en a une.
- [ ] **Step 4 : lancer et voir passer**.
- [ ] **Step 5 : commit** — `feat(convert): selection with banned and favourite glyphs, seeded variants and replacement rules`

---

### Tâche 8 : le moteur pas à pas

**Files:**
- Create: `crates/asciitect_convert/src/engine.rs`
- Modify: `crates/asciitect_convert/src/lib.rs` (API publique finale, exports)
- Test: `crates/asciitect_convert/tests/engine.rs`

**Interfaces:**
- Consumes: tout le morceau.
- Produces (ce que le morceau 3 utilisera) :
  ```rust
  pub struct Input { pub frames: Vec<Source>, pub area: Area, pub cols: u32, pub rows: u32,
      pub font: Font, pub shape: CellShape, pub palette: Vec<Rgb> }
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Frames { One(usize), All }
  #[derive(Clone, Debug, PartialEq)] pub struct Plan { pub settings: Settings, pub glyphs: GlyphChoices, pub effort: Effort, pub frames: Frames }
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Stepped { pub cost: u64, pub done: bool }
  #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum ConvertError { NoFrame, FrameSize, EmptyGrid }
  pub const STEP_UNITS: u64 = 600_000;
  pub struct Engine { /* … */ }   // Send
  impl Engine {
      pub fn new(input: Input) -> Result<Self, ConvertError>;
      pub fn glyphs(&self) -> &[GlyphInfo];
      pub fn has_blocks(&self) -> bool;
      pub fn frame_count(&self) -> usize;
      /// What to compute next; every stage whose inputs are unchanged is kept.
      pub fn set(&mut self, plan: &Plan);
      pub fn step(&mut self) -> Stepped;
      /// Work done and to do, in steps, for the plan in force.
      pub fn progress(&self) -> (u32, u32);
      /// The latest complete ranking of `frame` and the colours it uses; it may be that of an
      /// earlier plan while `step` catches up.
      pub fn ranked(&self, frame: usize) -> Option<(&Ranked, &Colours)>;
  }
  ```
  Étages et clés : échantillons (par image, une fois) ; réglages d'image (par image ; luminosité,
  contraste, gamma, netteté) ; couleurs (source des couleurs + clé des réglages ; toujours sur
  **toutes** les images) ; classement (par image ; méthode, texture, trame, seuil, effort, choix
  des glyphes, couleurs). `set` avec `Frames::One(i)` ne classe que l'image i ; `Frames::All`
  les classe toutes (Apply).

- [ ] **Step 1 : écrire les tests qui échouent** (`tests/engine.rs`)
  - `the_same_inputs_and_seed_give_the_same_cells` (spec 7, point 3) : deux moteurs, même plan →
    `select` identique.
  - `the_pace_changes_nothing` : avancer pas à pas jusqu'au bout, ou par paquets de 1 et de
    `u64::MAX` unités avec `step` en boucle → `Ranked` identiques (règle « la façon du navigateur
    est compilée partout »).
  - `no_step_costs_more_than_its_share` (spec 7, point 9) : sur 120×60 cases VGA 8×16, chaque
    `Stepped::cost` ≤ `STEP_UNITS` + le coût d'une case (`cell_units` de la plus chère), et chaque
    pas avance `progress`.
  - `a_slider_change_keeps_the_stages_before_it` : changer `dither` ne refait ni échantillons ni
    réglages ni couleurs (compteur interne exposé en `cfg(test)`) ; changer `brightness` refait
    tout sauf les échantillons.
  - `banning_then_allowing_ranks_back_to_the_same_result` (spec 7, point 4, côté classement).
  - `a_cell_that_does_not_change_between_frames_keeps_its_shade` (deux images identiques sauf un
    coin → mêmes nuances hors du coin, palette « From image » commune).
  - `an_empty_or_transparent_input_gives_empty_cells` ; `new` refuse une image dont `rgba.len()`
    ne vaut pas `width × height × 4` (`FrameSize`) et une liste vide (`NoFrame`).
- [ ] **Step 2 : lancer et voir échouer**.
- [ ] **Step 3 : écrire `engine.rs`** : une file de travaux (réglages d'une image par bandes de
  lignes, une itération de k-means, un paquet de cases à classer), chacun coûté en unités ; un
  pas enchaîne les travaux jusqu'à `STEP_UNITS`. Une case se classe entièrement dans un pas.
- [ ] **Step 4 : lancer et voir passer** ; `cargo test --workspace` ; clippy wasm32 :
  `cargo clippy --locked --target wasm32-unknown-unknown -p asciitect_convert -- -D warnings`.
- [ ] **Step 5 : vérification complète** (`verify.ps1`, commande du morceau 1), fin du fichier :
  `PASS`. Remplir « État » : verdict, nombre de tests, mesures, valeurs retenues, écarts, et les
  décisions prises seul.
- [ ] **Step 6 : commit** — `feat(convert): the engine computes step by step and keeps what a change leaves valid`

---

## État

(À remplir à l'exécution. Les tâches suivantes complètent cette section.)

### Tâche 4 : la sonde, la présélection et les unités de coût (2026-10-17)

**Verdict.** `cargo test -p asciitect_convert` : 65 tests de bibliothèque et 3 d'aller-retour, tous
verts. `cargo clippy -p asciitect_convert --all-targets --locked -- -D warnings` propre, comme la
cible `wasm32-unknown-unknown` et l'espace de travail entier. `verify.ps1` n'est pas lancé : c'est
le bilan de la tâche 8.

**Conditions de mesure.** AMD Ryzen 9 7950X3D, Windows 11, un seul fil, profil `release` du dépôt,
sans `target-cpu` : le code x86_64 de base n'a donc pas l'instruction POPCNT. Image synthétique
960×960 (dégradé, 40 disques, bruit croissant), police VGA 8×16 (754 glyphes), 120×60 cases de 128
pixels, texture 50, palette du dessin de 16 couleurs (EGA) sauf mention. Chaque mesure est la
médiane de 5 passes après une passe d'échauffement ; les tableaux donnent la médiane de 5 lancements
de la sonde (`cargo run --release -p asciitect_convert --example probe`). Un lancement isolé varie
d'au moins un dixième, la machine servant à autre chose : sur les cinq lancements, quatre ont
toutes leurs lignes de prédit/mesuré entre 0,74 et 1,29, un a une ligne à 1,52.

| Étape (120×60 cases) | ms |
|---|---|
| Échantillonnage | 11,5 |
| Réglages d'image (neutres) | 18,4 |
| k-means 16 | 12,1 |
| Lire les 7 200 cases | 6,0 |
| Les lire et les séparer en deux tons | 14,9 |

| Glyphes exacts | Présélection + classement (ms) | Dont présélection seule (ms) | Surcoût du meilleur coût | Prédit par `cell_units` (ms) |
|---|---|---|---|---|
| 8 | 87,3 | 75,7 | +6,0 % | 91,0 |
| 16 | 99,4 | 77,3 | +5,0 % | 102,8 |
| 32 | 124,1 | 82,9 | +4,1 % | 126,4 |
| 64 | 166,4 | 94,2 | +3,3 % | 173,5 |
| 128 | 241,5 | 111,3 | +2,4 % | 267,7 |
| Tous (754), sans présélection | 720,2 | sans objet | 0 (référence) | 676,4 |

La présélection seule comprend la lecture des cases, leur séparation en deux tons, la recherche des
couleurs proches et la notation de chacun des 754 glyphes. Le surcoût est celui de la somme des
meilleurs coûts de case, face au classement exact de tous les glyphes.

Grandes palettes du dessin (couleurs tirées au hasard). La liste courte de couleurs d'une case
cherche dans toute la palette (trois recherches par case, partagées entre la présélection et le
classement) : le coût suit la taille de la palette.

| Palette | Glyphes exacts | Présélection + classement (ms) | Prédit par `cell_units` (ms) |
|---|---|---|---|
| 16 couleurs | 8 | 87,3 | 91,0 |
| 1 000 couleurs | 8 | 123,0 | 121,1 |
| 1 000 couleurs | 16 | 138,3 | 132,9 |
| 1 000 couleurs | tous (754) | 840,9 | 706,5 |
| 10 000 couleurs | 8 | 396,4 | 396,5 |
| 10 000 couleurs | 16 | 419,5 | 408,3 |
| 65 536 couleurs (le maximum) | 8 | 2 075,9 | 2 096,0 |

Du plus petit au plus grand, le temps de l'aperçu à 8 glyphes passe de 87 ms à 2,1 s : la palette
pèse, à 65 536 couleurs, plus de vingt fois le reste. Sans elle dans les unités, un pas de
`STEP_UNITS` (environ 400 cases) aurait duré 120 ms au lieu de 5 ms.

| Police | Pixels | Glyphes | 16 exacts (µs/case) | 64 exacts (µs/case) | Présélection seule, 8 (µs/case) |
|---|---|---|---|---|---|
| CGA Thin 8×8 | 64 | 754 | 11,6 | 20,2 | 7,8 |
| EGA 8×14 | 112 | 754 | 13,4 | 22,7 | 9,7 |
| VGA 8×16 | 128 | 754 | 13,9 | 23,5 | 9,8 |
| VGA 9×16 | 144 | 754 | 15,5 | 25,5 | 11,6 |
| Spleen 12×24 | 288 | 925 | 21,2 | 32,2 | 16,3 |

**Valeurs retenues.**
- `PREVIEW_GLYPHS = 8`. La règle (le plus grand de 8, 16, 32 dont le classement tient en 15 ms) n'a
  pas de solution : 87, 99 et 124 ms. Aucune valeur ne peut en avoir : lire les cases et les
  séparer en deux tons coûte déjà 15 ms, avant tout glyphe. On prend le plus petit, le plus proche
  du budget. Il vaut `TOP` : le classement exact garde au plus 8 candidats par case.
- `FULL_GLYPHS = Some(32)`. Tous les glyphes prennent 720 ms, donc pas `None` (budget : 120 ms). Le
  plus grand de 32, 64, 128 qui tienne en 120 ms n'existe pas non plus : 124, 166 et 241 ms. On
  prend 32, le plus proche (3 % au-dessus). Le surcoût est de 4,1 % sur le coût moyen des
  meilleurs candidats. Pour un résultat qu'on attend une fois, `None` (0,7 s sur 120×60 cases, un
  fil) reste possible en changeant une constante : c'est à Mickaël de trancher.
- `cell_units(pixels, glyphs, exact, colours)`, en centièmes d'unité : `25 000 + 150·pixels +
  50·colours`, plus `exact·(1 150 + 2·pixels)` pour le classement exact. Si `exact < glyphs` (une
  présélection a lieu), plus `exact·1 000` (un glyphe gardé est un bon candidat, il prend souvent
  une place parmi les meilleurs) et `glyphs·(60 + 26·mots)` pour noter chaque glyphe, un mot étant
  64 pixels de masque. Total arrondi à l'unité supérieure. Un million d'unités dure 8,5 ms : sur les
  22 lignes mesurées, prédit/mesuré va de 0,84 à 1,15 (médianes de 5 lancements). La palette vaut
  0,5 unité par couleur, mesurée à 1 000, 10 000 et 65 536 couleurs : une case à 65 536 couleurs
  vaut environ 34 000 unités, soit un dix-huitième de pas ; un pas ne dépasse donc `STEP_UNITS`
  que d'une case. **Signature étendue** : la tâche 8 appelle `cell_units` avec la taille de la palette.

**Écarts à la lettre du plan, décidés seul** (choix · raison · comment annuler).
- Le `t` de la densité est la position de μ entre les couleurs de la palette les plus proches des
  **deux tons** de la case (moyennes des deux groupes), et non entre les deux plus proches de μ ;
  quand les deux tons ont la même couleur la plus proche (case d'un seul ton), on retombe sur les
  deux plus proches de μ. Raison : avec la formule du plan, le test de la tâche
  (`preselection_keeps_the_glyph_of_a_rendered_cell`) échouait, un glyphe dessiné par deux couleurs
  de la palette arrivant 22e sur 23 dès qu'une troisième couleur se trouvait près de μ. Annuler :
  dans `preselect.rs`, `mix_position` ne garde que la branche des deux plus proches de μ.
- La présélection garde les `keep` meilleurs par sélection au seuil (`select_nth_unstable_by` toutes
  les 2·`keep` entrées) plutôt que par insertion triée : à 128 glyphes gardés, l'insertion coûtait
  environ 340 ms au lieu de 250 ms (deux passes isolées de la sonde). Même résultat, ordre total
  écrit (score, puis rang du glyphe).
- Les scores de la présélection sont en pixels (N fois la part du plan), ce qui évite deux
  divisions par glyphe ; l'ordre est le même.
- La séparation en deux tons d'une case et les couleurs de la palette les plus proches de sa
  moyenne et de chaque ton sont cherchées une fois par case (`CellPixels::groups` et
  `CellPixels::nearest_colours`, dans des `OnceLock`), car la présélection et la liste courte de
  couleurs les lisent toutes deux : cinq ou six parcours de la palette deviennent trois. La case
  retient l'empreinte de la palette (`Colours::fingerprint`, un FNV-1a des couleurs dans l'ordre)
  de la première recherche ; interrogée sur une autre palette, elle cherche de nouveau et ne
  retient rien, donc la réponse est toujours celle de la palette donnée. `OnceLock` et non
  `OnceCell` : `CellPixels` reste `Send + Sync` (test), sans raison de s'en priver. Mêmes
  résultats : les tests d'aller-retour et de présélection n'ont pas changé.
- Les trois corrections de la revue de la tâche 3 : le déterminant se calcule par l'identité de
  Lagrange (exactement 0 quand tous les quarts sont éclairés pareil, test à 8×14 avec 1 à 27
  pixels allumés par quart) ; un favori garde sa meilleure paire de deux couleurs différentes, même
  si sa meilleure paire est un aplat (la liste de candidats est alors triée en entier, car cette
  paire peut coûter moins que le dernier des 8) ; `rank_cell_shape` refuse une palette vide par un
  `debug_assert!`.
- La sonde passe par un petit étage visible des tests (`testing::Stages`), sous la fonctionnalité
  `testing` : une sonde est un exemple et ne voit que l'API publique.

**À savoir pour la suite.** Les budgets de 15 et 120 ms du plan (et les « 10 à 30 ms » de la spec,
partie 6) ne tiennent pas sur 120×60 cases : l'aperçu dure environ 87 ms, soit une quinzaine de pas
de `STEP_UNITS`. Pistes, non faites : un aperçu sur une grille réduite, ou le calcul par étapes de
la tâche 8 qui rend la main entre deux pas ; `-C target-cpu=x86-64-v2` ôterait un quart du temps de
la présélection (mesuré avant d'alléger la sélection : 78 ms contre 58) mais change la chaîne de
compilation. Le temps du web (wasm32) n'est pas mesuré : la sonde tourne sur le bureau seulement.

### Tâche 8 : le moteur pas à pas (2026-10-18)

**Verdict.** `verify.ps1` (commande du morceau 1, sans `-Installer`) : **PASS**, fin du journal `ALL CHECKS PASSED`, `Browser bench: passed`, `PASS` ; 1 332 tests verts dans l'espace de travail. `cargo test -p asciitect_convert` : 180 tests de bibliothèque (plus
1 ignoré, la faiblesse connue d'Edges sur les traits fins), 10 du moteur (`tests/engine.rs`) et 3
d'aller-retour, tous verts. `cargo clippy -p asciitect_convert --all-targets -- -D warnings` et
`cargo clippy --target wasm32-unknown-unknown -p asciitect_convert -- -D warnings` propres. Plus
aucun `expect(dead_code)` dans la crate.

**Ce qui est livré.** `Engine` (dans `engine.rs`) : `new` refuse une entrée sans image
(`NoFrame`), une image dont le tampon n'a pas `largeur × hauteur × 4` octets (`FrameSize`), un
dessin sans case (`EmptyGrid`) et, nouveau, un dessin de plus de `MAX_CANVAS` cases de côté ou de
plus de `MAX_PIXELS` = 2²⁶ pixels (`TooLarge`, produit vérifié en `u64`). `set` ne calcule rien ;
`step` avance le plan en force ; `ranked(i)` rend le dernier classement complet de l'image i et ses
couleurs, celui d'un plan précédent tant que `step` rattrape. Chaque étage est gardé tant que sa
clé ne change pas : échantillons une fois par image ; image réglée (et sa carte des contours) par
image, selon luminosité, contraste, gamma et netteté ; couleurs selon leur source (« From image » :
nombre et clé des réglages, toujours sur toutes les images) ; classement par image selon tout ce
qu'il lit. La racine de la crate exporte l'API finale (moteur, réglages, sélection, sortie).

**Mesures** (mêmes conditions que la tâche 4 ; médiane de 3 lancements de la sonde, chacun médiane
de 5 passes). « Prédit » est ce que le moteur facture, au taux d'un million d'unités pour 8,5 ms.

| Étape (120×60 cases VGA 8×16, 960×960 pixels) | Mesuré (ms) | Prédit (ms) | Prédit / mesuré |
|---|---|---|---|
| Échantillonnage 1:1 | 12,8 | 13,2 | 1,04 |
| Échantillonnage 2:1 (source 1 920×1 920) | 17,7 | 17,7 | 1,00 |
| Réglages d'image neutres | 18,0 | 18,0 | 1,00 |
| Luminosité et contraste | 19,4 | 18,8 | 0,97 |
| Gamma | 43,5 | 43,1 | 0,99 |
| Netteté | 24,9 | 25,1 | 1,01 |
| k-means 16 couleurs | 13,8 | 13,6 | 0,99 |
| k-means 64 couleurs | 38,1 | 37,7 | 0,99 |
| Carte des contours | 7,5 | 7,4 | 1,00 |
| Classement seul, Density | 11,8 | 13,0 | 1,10 |
| Classement seul, Edges (seuil 30) | 30,4 | 30,4 | 1,00 |
| Classement seul, Edges, toutes les cases (seuil 0) | 158,6 | 153,3 | 0,97 |
| Idem, CGA Thin 8×8 (120×120 cases) | 223,2 | 225,5 | 1,01 |
| Idem, Spleen 12×24 (80×40 cases) | 137,8 | 123,1 | 0,89 |
| Classement seul, Blocks | 21,2 | 31,0 | 1,46 |
| Classement seul, Shape Preview | 55,0 | 85,7 | 1,56 |
| Classement seul, Shape Full | 83,9 | 121,1 | 1,44 |
| **Conversion entière par le moteur, Full** (33 pas) | **129,7** | 166,1 | 1,28 |
| **Conversion entière par le moteur, Preview** (27 pas) | **101,5** | 130,7 | 1,29 |

La conversion entière va de `Engine::new` au dernier pas, palette « From image » de 16 couleurs :
échantillonnage, réglages, k-means, puis classement. Les pas sont pleins : 33 pas pour 19,5
millions d'unités facturées.

**Valeurs retenues** (en centièmes d'unité, tirées des mesures ci-dessus).
- Échantillonnage : 150 par pixel de dessin atteint, plus 19 par pixel de source lu ; 10 par pixel
  hors de l'image ; mise en place 10 par ligne et par colonne.
- Réglages d'image : 230 par pixel couvert (OKLab), plus 10 si luminosité ou contraste, 320 si
  gamma, 90 si netteté ; 10 par pixel nu.
- k-means : 15 par pixel lu (deux lectures : compter, puis prélever) ; tri des échantillons
  30 × échantillons × ⌈log₂⌉ (61 440 échantillons : 295 000 unités, une seule pièce) ; 12 par
  échantillon et par itération, plus 8 par centre ; 100 par fin de phase.
- Carte des contours : 95 par pixel couvert.
- Density : 12 000 par case, plus 70 par pixel, plus 17 par couleur de la palette.
- Edges : 500 par case, plus 125 par pixel (lecture et contours), plus 17 par couleur, 180 par
  glyphe et 5 par pixel allumé des glyphes (VGA : 677 glyphes, 22 370 pixels allumés). Une case
  sans contour assez fort ne paie que sa lecture.
- Shape et Blocks : `cell_units` de la tâche 4, inchangé, plus le classement exact de chaque favori.
- Case vide : 70 par pixel (sa lecture). Listes de glyphes d'un classement : estimées, non mesurées
  (VGA : 9 000 unités, une fois par plan).

**Écarts à la lettre du plan, décidés seul** (choix · raison · comment annuler).
- **Règle du pas** : un pas ne commence pas une pièce qui le ferait dépasser `STEP_UNITS`, sauf sa
  toute première, au lieu de s'arrêter dès qu'il l'atteint. Raison : un pas coûte alors au plus
  `STEP_UNITS`, ou une seule pièce plus chère, ce qui laisse des pièces plus grosses qu'une case (le
  tri du k-means, les listes de glyphes) sans casser la borne du test. Chaque pièce est facturée
  avant d'être faite ; une case vide ou sans contour rend la différence. Annuler : dans
  `budget.rs`, `take` accepte toute pièce tant que le budget n'est pas épuisé.
- **Granularité** : le pixel pour l'échantillonnage, les réglages, la carte des contours et la
  lecture des images par le k-means ; l'échantillon pour une itération du k-means ; la case pour le
  classement. Les sommes partielles restent dans l'étage entre deux pas : le résultat ne dépend pas
  du rythme (test à un pas de 1 unité, de 600 000 et d'une infinité). La netteté se fait en place
  avec deux lignes de halo (la ligne au-dessus et la ligne en cours, avant retouche). Annuler : sans
  objet (c'est la décision 2 du contrôleur).
- **Clés normalisées** : un réglage qu'une méthode ne lit pas n'entre pas dans sa clé (Shape et
  Blocks lisent texture, trame et favoris, Shape l'effort ; Density la trame ; Edges son seuil, sans
  trame). Bouger le seuil des contours en Shape ne refait donc rien. Annuler : `RankKey::of` copie
  tous les champs.
- **Couleurs « Drawing »** : leur clé ne contient pas les réglages d'image, puisque la palette du
  dessin n'en dépend pas ; elles sont calculées une fois, dans `new`. Les dernières couleurs tirées
  de l'image sont gardées à côté du calcul en cours. Annuler : `ColoursKey::Drawing` porterait une
  `ImageKey`.
- **Mémoire** : quand une image est réglée de nouveau, l'ancienne image réglée et sa carte des
  contours sont jetées au départ du calcul, pas gardées à côté. Annuler : garder l'`Adjusted`
  précédent dans `Frame` jusqu'à la fin du nouveau.
- **Crochets de test** sous la fonctionnalité `testing` (pas `cfg(test)`, que les tests
  d'intégration ne voient pas) : `Engine::step_within(unités)` et `Engine::starts()` (combien de
  fois chaque étage a démarré). La fonctionnalité `testing` reste : la sonde et l'aller-retour qui
  classe tous les glyphes (le moteur ne l'offre pas, `FULL_GLYPHS = Some(32)`) en ont besoin ;
  l'aller-retour passe en plus par le moteur public (`a_rendered_drawing_converts_back_through_the_engine`).
- **Progression** : `progress()` rend (pas faits depuis le plan, pas faits + pas restants
  estimés) ; l'estimation est exacte pour un étage en cours quand elle le peut, sinon compte chaque
  pixel comme couvert et chaque itération du k-means comme faite. Elle se remet à zéro quand un
  `set` change ce qui est à calculer, pas pour la graine ni les variantes.
- `MAX_PIXELS` (2²⁶, la valeur de `asciitect_render::MAX_PIXELS`) est exporté, pour que l'atelier
  puisse vérifier avant de créer le moteur.

**Preuve des tests.** Les tests du moteur ont été écrits après une première version du moteur ;
pour vérifier qu'ils mordent, quatre défauts ont été injectés un à un puis retirés : une image
réglée qui ignore sa clé (`a_slider_change_keeps_the_stages_before_it` échoue), un k-means qui perd
un indicateur entre deux pas (`the_pace_changes_nothing` échoue sur Shape), un budget qui ne
s'arrête jamais (`no_step_costs_more_than_its_share` échoue à 20 143 412 unités pour un pas), des
listes qui ignorent les interdits (`banning_then_allowing_ranks_back_to_the_same_result` échoue).
Les étages découpés ont chacun un test d'égalité au calcul d'un bloc (pixel par pixel contre une
fois, netteté comprise contre l'algorithme d'avant), et les 172 tests d'avant passent sans retouche.

**À savoir pour la suite.**
- `cell_units` (Shape, tâche 4) facture aujourd'hui 1,4 à 1,7 fois le temps mesuré dès qu'il y a
  présélection (8 glyphes, 16 couleurs : 57 ms mesurées, 91 prédites), alors que la tâche 4
  mesurait 0,84 à 1,15 ; le classement de tous les glyphes reste juste (1,04 à 1 000 couleurs). La
  présélection est devenue plus rapide depuis (87 ms à la tâche 4). Conséquence : un pas de Shape
  dure environ 3,5 ms au lieu de 5, sans risque pour la fluidité. Non corrigé ici (la tâche ne
  calibre que ce qui ne l'était pas) : il suffirait de refaire `SCORE_CENTI`, `SCORE_WORD_CENTI`
  et `KEPT_GLYPH_CENTI` sur la sonde.
- Mémoire : le moteur garde 32 octets par pixel de dessin et par image (échantillons et image
  réglée), plus 4 pour la carte des contours. 120×60 cases VGA : 33 Mo par image. Depuis la
  revue, `new` refuse ce qu'il ne peut pas tenir (voir ci-dessous) : 16 images de cette taille au
  plus.
- Une première conversion d'un GIF en « From image » règle toutes les images avant le premier
  aperçu, puisque la palette est commune.
- Le temps d'une conversion entière (130 ms en Full, 101 ms en Preview sur 120×60 cases) dépasse
  toujours les budgets de 15 et 120 ms ; le moteur rend la main tous les 5 ms environ.

**Correctifs de la revue de la tâche 8 (2026-10-18).**
- Borne de mémoire, décision du contrôleur : `MAX_ENGINE_BYTES` = 512 Mio. `Engine::new` rend
  `TooLarge` quand les plans d'image que le moteur garde (36 octets par pixel de dessin et par
  image, pour toutes les images, en `u64` vérifié) la dépassent : une seule image de `MAX_PIXELS`
  pixels demandait 2,4 Go, et sur wasm32 l'allocation arrête la page au lieu d'échouer. Le
  commentaire de `MAX_PIXELS` le dit : cette borne garde les produits des tailles dans un `usize`,
  elle ne borne pas la mémoire. Test : `an_input_over_the_memory_limit_is_refused` (16 images de
  120×60 cases passent, 17 non). La suite libérera les plans d'une image une fois classée et
  relâchera cette borne.
- Deux tests changent le plan pendant qu'un étage est en cours :
  `a_plan_changed_mid_computation_ends_as_the_last_plan_alone` (A arrêté au milieu du k-means, B
  au milieu de la carte des contours de son image, C mené au bout : mêmes classements que C seul)
  et `a_plan_left_and_taken_up_again_ends_as_that_plan_alone` (A arrêté au milieu du classement
  de sa première image, B au milieu de son propre k-means, puis A : mêmes classements que A seul,
  échantillons jamais refaits, couleurs de A gardées, classement repris où il était). Retirer
  l'abandon de la carte des contours quand l'image est réglée de nouveau fait échouer le premier,
  par le compteur des étages comme par la comparaison des classements (image 1, case (0, 0)).
- La progression est vérifiée sur ce qui compte : l'estimation totale ne dépasse jamais deux fois
  la première et finit sur le nombre de pas réellement faits ; l'encre totale de la police est
  calculée une fois, dans `new`, et non à chaque appel de `progress`.

### Correctifs de la revue finale (2026-10-18)

**Verdict.** `verify.ps1` (sans `-Installer`) : **PASS**, fin du journal `ALL CHECKS PASSED`,
`Browser bench: passed`, `PASS` ; 1 349 tests verts dans l'espace de travail.
`cargo test -p asciitect_convert` : 189 tests de bibliothèque (plus 1 ignoré), 17 du moteur, 1 de
mémoire et 3 d'aller-retour. Clippy propre sur l'hôte et sur wasm32.

**Valeurs et règles changées** (décisions du contrôleur).
- `STEP_UNITS = 100 000` (au lieu de 600 000, valeur des Global Constraints qu'elle remplace).
  Dans le navigateur, le lanceur de l'application (`asciitect_app::work`, `FRAME_BUDGET` = 650 000)
  fait un pas, puis d'autres tant que l'image d'écran a dépensé moins que son budget : à 600 000,
  chaque image faisait deux pas, 1,2 million d'unités. À 100 000, une image dépense au plus
  750 000 unités (15,4 % de plus que son budget). Test : `a_browser_frame_spends_little_more_than_its_budget`
  mène une conversion entière par `asciitect_io::advance`. Mesuré à la sonde : la conversion
  entière (120×60 cases, Full) dure 128,5 ms en 198 pas, contre 129,7 ms en 33 : le coût d'un pas
  ne se voit pas.
- **Échelle de Density éditable** : `Plan::ramp: Option<Vec<GlyphId>>`. `None` garde l'échelle
  automatique (tous les glyphes que la police dessine). `Some` donne exactement ces glyphes,
  dans n'importe quel ordre : les vides, les interdits et ceux que la police n'a pas sont ôtés,
  un seul par masque (le plus bas dans la police), rangés par encre ; l'aplat de l'encre finit
  toujours l'échelle. Seul Density la lit : elle n'entre que dans sa clé de classement, comme un
  ensemble (ordre et doublons sans effet), et Shape ne reclasse jamais pour elle.
- **`with_rule`** : la nouvelle règle va **à la fin**, les anciennes restent. Un clic choisit une
  nuance que les cases montrent une fois toutes les règles passées ; à la fin, la règle change
  exactement ces cases et aucune autre (test de propriété sur des classements et des suites de
  clics tirés au hasard). Une règle qui remplace une nuance par elle-même n'est pas ajoutée, et
  une telle règle déjà dans une liste ne compte aucune case ; la dernière règle refaite à
  l'identique n'est pas ajoutée deux fois.

**Écarts décidés seul** (choix · raison · comment annuler).
- **Le tri du k-means est découpé** en pièces : des séries de 4 096 échantillons triées une à une,
  puis fusionnées deux à deux, une paire par pièce (au plus 20 000 unités). En une pièce, il coûtait
  295 000 unités pour 61 440 échantillons : trois pas d'un coup, et le test des pas échouait avec
  le nouveau `STEP_UNITS`. Même ordre qu'un tri stable, donc mêmes couleurs (test d'égalité au tri
  de la bibliothèque, et les couleurs épinglées ci-dessous n'ont pas bougé). Prix : celui du tri
  par série, plus `SORT_CENTI` par échantillon et par passe de fusion ; la sonde mesure le k-means
  16 à 14,2 ms pour 13,8 prédites (0,97), le k-means 64 à 38,6 pour 37,9. Annuler : revenir au tri
  d'un bloc dans `KMeans::place` et garder `STEP_UNITS` assez grand pour lui.
- **Trame** : une case entre deux tons n'est jamais lue au-delà de l'un d'eux (le décalage est
  borné par les deux tons qui l'encadrent). Avec des écarts inégaux (tons 0, 0,5965 et 1), une case
  juste sous le gris se lisait plus près du blanc. Conséquence : la trame n'est plus de moyenne
  nulle pour une case proche d'un ton, qui reste sur ce ton. Annuler : `dither::offset` rend le
  décalage sans la borne de `Colours::tones_around`.

**Autres correctifs.** Une couleur tenue deux fois dans la palette du dessin ne fait plus d'un
glyphe un trait de la couleur de son fond (les paires comparent les couleurs, plus les places) ;
un favori dont les deux couleurs les plus proches sont une même couleur tenue deux fois n'a alors
pas de candidat propre. `Engine::ranked` rend des `Arc` (l'atelier garde sa copie) ;
`GlyphChoices::banned` et `favourites` ; `TOP` exporté ; `ConvertError` s'affiche en anglais et
est une `std::error::Error`. Une source illisible (largeur 2³⁰, hauteur 0) n'est plus mesurée, ce
qui débordait sur wasm32. L'ancienne image réglée est libérée avant d'allouer la nouvelle (test
par un allocateur qui compte, `tests/memory.rs`). Les couleurs « From image » sont épinglées sur
une petite animation de trois images et sur trois images de 74 003 pixels couverts (un sur deux,
le pas courant d'une image à l'autre), avant que le morceau suivant ne change la lecture des
images par le k-means.

### Bilan du morceau (2026-10-18)

Les huit tâches sont faites, chacune relue ; la relecture finale de la branche a demandé onze
corrections, faites et relues. `verify.ps1` PASS sur le dernier commit du code (1 349 tests).

**Décisions prises en route, que Mickaël peut vouloir revoir** (choix · raison · comment annuler) :
- Cadenas par section (Method, Image, Colours, Dither), pas par curseur · la maquette validée le
  montre ainsi et le dé ne touche ni la taille ni les glyphes · ajouter des champs à `Locks`.
- `FULL_GLYPHS = Some(32)` · l'aperçu au relâchement doit être ce qu'Apply écrit, et tous les
  glyphes coûteraient 0,7 s par réglage (environ 2 à 3 s en ligne) · mettre `None`.
- L'aperçu suit avec environ 0,1 s de retard sur le bureau · le calcul tourne hors du fil de
  l'interface, rien ne se fige · une passe d'optimisation mesurée par la sonde.
- Trame : un pas de ton de la palette autour de chaque case, bornée aux deux tons voisins · une
  amplitude fixe ne cassait pas les bandes à 2 ou 3 couleurs et piquait les aplats à 16 · à pleine
  force, un aplat posé sur une couleur prend un peu de texture (texture par défaut) ; régler
  100 % sur un demi-pas.
- Edges trace le contour des formes (Sobel) : un trait fin de 1 à 2 pixels donne un double
  contour, clair sur le fond le plus sombre · c'est le sens de « tracer les contours », et Shape
  rend mieux les traits eux-mêmes · un test ignoré garde le cas ; une carte des bords centrée sur
  les traits si l'œil le demande.
- Les règles de remplacement s'enchaînent dans l'ordre des clics · un clic sur une case déjà
  remplacée doit la remplacer encore (« remplace la nuance partout ») · une seule fonction.
- L'échelle de Density s'édite à part (`Plan.ramp`) · la spec la veut éditable et interdire un
  glyphe l'aurait retiré de Shape aussi · utiliser les seuls glyphes interdits.
- Plafond de mémoire du moteur, 512 Mio : environ 116 000 cases VGA 8×16 en natif (58 000 en
  carré) et, avant la tâche 0 du morceau 3, 16 images d'une animation de 120 × 60 cases · un refus
  vaut mieux qu'un plantage · relever `MAX_ENGINE_BYTES`.
- Pas d'invalidation glyphe par glyphe pour le Typographe · l'atelier est modal, la police ne
  change pas pendant qu'il est ouvert · à faire si l'atelier devient non modal.
- Pas de niveaux automatiques · luminosité et contraste les couvrent · un réglage de plus.
