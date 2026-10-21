# Lot A — moteur et fichiers : plan d'exécution

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking. Implémenteurs et relecteurs : modèle sonnet (consigne
> de Mickaël).

**But :** corriger, avant la première version publique, les défauts du moteur et des fichiers
relevés par l'audit du 2026-10-17 (C2, I1, I5 cœur, M2, M4, M7, M15, M16).

**Architecture :** chaque garde vit là où la règle vit. La police CFF est mise à prix avant que
ttf-parser la parcoure, par un miroir de son interpréteur (comme `components.rs` pour les
composites TTF). Le budget de cases est une constante du cœur, vérifiée par la session (ajouts,
redimensionnement), par le lecteur de projet (avant toute allocation) et par `Document::validate`.
Un refus de la session reste lisible tant que le dessin ne change pas, comme l'avis de la gomme.

**Tech :** Rust 2024, ttf-parser `=0.25.1` (sans `variable-fonts`), egui 0.36 (seulement pour
afficher les refus), aucune nouvelle dépendance.

**Sources :** plan directeur `docs/superpowers/plans/2026-10-17-sortie-propre.md` (section
« Lot A ») et audit `docs/sante/2026-10-17-audit-sortie.md` (C2, I1, I5, M2, M4, M7, M15, M16).

## Contraintes communes

- Fichiers du lot : `crates/asciitect_core`, `crates/asciitect_io` sauf `save.rs`,
  `crates/asciitect_render`, `crates/asciitect_cli`. Dans `crates/asciitect_app`, seulement les
  appels qui montrent les nouveaux refus (tâche 7, au plus petit). Tout autre besoin : le noter
  dans le compte rendu.
- Aucune nouvelle dépendance. ttf-parser reste `=0.25.1`, sans patch.
- Test d'abord : chaque correction a un test qui échoue avant elle (le lancer et le voir échouer).
- Code et commentaires en anglais, dans le style des fichiers voisins (`//! ROLE:`, `WHY:`,
  phrases complètes). Documentation en français.
- Textes visibles en anglais (l'interface est en anglais pour l'instant), exactement ceux de ce
  plan.
- Cargo : jamais depuis Git Bash. Depuis l'outil PowerShell : `cargo test -p <crate> <filtre>`.
  Pour la vérification complète :
  `cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File <copie>\verify.ps1 > %TEMP%\verify-lot-a.txt 2>&1"`
  puis lire la fin du fichier.
- Jamais de `rm` hors de ses propres dossiers temporaires. Pas de `git stash` nu.
- Un commit par tâche, message en anglais, terminé par
  `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`. Ne rien pousser, ne rien fusionner.
- `cargo fmt --all` et `cargo clippy --workspace --all-targets -- -D warnings` propres à chaque
  commit.

## Points à surveiller (Review Focus)

1. **Un miroir CFF qui s'arrête plus tôt que ttf-parser** : il sous-estimerait le travail et
   laisserait passer un piège. Toute divergence doit aller dans le sens « le miroir continue ou
   compte plus ». Tâches 1 à 3 ; la propriété différentielle de la tâche 3 le vérifie.
2. **Une police OTF ordinaire refusée** par la nouvelle limite (gros CJK, glyphes très
   subroutinés). Tâche 1 : test qu'une police CFF ordinaire et la police de test cubique
   s'importent comme avant ; limites dimensionnées sur les limites de commandes existantes.
3. **Un refus du budget qui change quand même quelque chose** (sélection flottante validée,
   geste fermé, révision augmentée) avant de refuser. Tâche 4 : le test compare l'état de la
   session avant et après le refus.
4. **Un fichier refusé après allocation** : le lecteur doit refuser à la ligne `frames`, avant la
   première grille. Tâche 5 : test du fichier « 65 536 calques × 65 536 images » (celui qui donne
   0 en wasm), qui doit répondre vite et sans allouer.
5. **Une durée ou un nom de calque qui ne redessine plus ce qui devait l'être** (aperçu, pelure
   d'oignon, timeline). Tâche 8 : vérifier chaque lecteur de `take_changes` / `take_dirty` /
   `needs_redraw` dans l'application et le dire dans le rapport de tâche.

---

### Tâche 1 : C2 — mise à prix des polices CFF (polices SID)

Le piège : un `.otf` de quelques centaines d'octets dont chaque sous-programme appelle le
suivant 100 fois, sur 10 niveaux, sans tracer un trait. ttf-parser borne la profondeur (10),
pas le nombre d'appels : 100^10 visites, l'import ne finit jamais.

**Fichiers :**
- Créer : `crates/asciitect_io/src/import_font/charstrings.rs` (le miroir)
- Créer : `crates/asciitect_io/src/import_font/test_fonts.rs` (`#[cfg(test)]`, constructeurs de
  polices de test)
- Modifier : `crates/asciitect_io/src/import_font.rs` (limites, `rasterize`, `Budget`, message)
- Modifier : `crates/asciitect_io/src/import_font/components.rs` (`table` devient `pub(super)` ;
  ses constructeurs de test déménagent dans `test_fonts.rs`)

**Interfaces :**
- Produit (`charstrings.rs`) :
  - `pub(super) struct Charstrings<'a>` : la table `CFF ` telle que ttf-parser 0.25.1 la lit.
  - `pub(super) fn Charstrings::new(face: &Face<'a>) -> Option<Self>` : `None` quand la police a
    une table `glyf` lue par ttf-parser (`face.tables().glyf.is_some()` : ttf-parser trace alors
    les contours TrueType, `lib.rs`, `Face::outline_glyph`), quand elle n'a pas de table `CFF `,
    ou quand le miroir ne sait pas la lire.
  - `pub(super) fn Charstrings::walk(&self, id: ttf_parser::GlyphId, limit: usize) -> Walk`
  - `pub(super) struct Walk { pub cost: usize, pub end: End }`
  - `pub(super) enum End { Finished, Failed, OverLimit }` — `Finished` : la chaîne de la glyphe
    se termine sans erreur de contrôle que ttf-parser relèverait ; `Failed` : ttf-parser
    s'arrête sur une erreur ; `OverLimit` : compté jusqu'à dépasser `limit`, puis arrêté.
- Produit (`test_fonts.rs`) : les constructeurs `word`, `long`, `sfnt`, `font`,
  `font_listed`, `number`, `cff_font` actuels (déplacés de `components.rs`, inchangés), plus :
  - `pub(super) struct Cff { pub charstrings: Vec<Vec<u8>>, pub global_subrs: Vec<Vec<u8>>,
    pub local_subrs: Option<Vec<Vec<u8>>>, pub charset: Option<Vec<u16>>, pub cid: Option<FdSelect> }`
    et `pub(super) enum FdSelect { Format0, Format3 }` (le CID sert à la tâche 2 ; ici,
    `cid: None`).
  - `pub(super) fn Cff::otf(&self, map: &[(char, u16)]) -> Vec<u8>` : une police OpenType
    `OTTO` complète.
  - `pub(super) fn biased(index: usize, count: usize) -> i32` : le numéro à empiler pour appeler
    le sous-programme `index` d'un INDEX de `count` éléments (biais 107, 1131 ou 32768 selon
    `calc_subroutine_bias`).
  - `pub(super) fn within<T: Send + 'static>(seconds: u64, work: impl FnOnce() -> T + Send + 'static) -> T` :
    lance `work` sur son propre fil et échoue (« did not finish within N s ») s'il n'a pas
    répondu à temps. Sert aux tâches 1 à 3 : un piège mal gardé fait échouer le test au lieu de
    le bloquer.

**Règle du miroir (à écrire en tête de `charstrings.rs`)** : pour chaque octet que ttf-parser
lit sans échouer, le miroir fait le même pas : même pile (valeurs et longueur), même drapeau
« largeur vue », même nombre de tiges, mêmes drapeaux `endchar` et `seac`, même profondeur,
mêmes sous-programmes locaux. Là où ttf-parser échoue, le miroir peut s'arrêter ou continuer.
Les opérateurs de tracé (moveto, lineto, courbes, flex) ne sont pas vérifiés : quand ils
réussissent, ils laissent la pile vide ; le miroir la vide. Ainsi le chemin du miroir commence
par celui de ttf-parser, et son compte n'est jamais plus petit.

**À reproduire, dans ttf-parser 0.25.1** (`~/.cargo/registry/src/*/ttf-parser-0.25.1/src/`) :
- `tables/cff/cff1.rs` : `Table::parse` (en-tête, Name INDEX sauté, Top DICT, String INDEX,
  Global Subr INDEX, CharStrings, charset, SID ou CID), `parse_top_dict` (opérateurs 15, 16, 17,
  18, 1230, 1236, 1237), `parse_private_dict` (opérateur 19), `parse_font_dict`,
  `parse_cid_local_subrs`, `parse_sid_metadata`, `parse_cid_metadata`, `FDSelect`
  (`font_dict_index`, formats 0 et 3), `parse_char_string`, `_parse_char_string`,
  `seac_code_to_glyph_id`.
- `tables/cff/index.rs` (`parse_index`, `skip_index`, `VarOffsets::get`, `Index::get`),
  `dict.rs` (`parse_next`, `parse_operands`, `parse_offset`, `parse_range`, `parse_number`,
  `parse_float`, `skip_number`), `charset.rs` (`parse_charset`, `sid_to_gid`),
  `encoding.rs` (`STANDARD_ENCODING`, à recopier), `mod.rs` (`conv_subroutine_index`,
  `calc_subroutine_bias`), `argstack.rs` (pile de 48), `parser.rs` (`Fixed`, `TryNumFrom<f32>`,
  `Stream::advance` qui peut dépasser la fin).
- Ce qui ne fait qu'échouer la lecture côté ttf-parser (Encoding, matrice, charset prédéfini
  interdit en CID) peut être sauté : sauter une vérification qui échoue, c'est continuer.
- Unité de compte : un par tour de la boucle de `_parse_char_string` (chaque opérateur ou
  opérande lu), plus un par chaîne entrée (glyphe, sous-programme, base et accent d'un `seac`).

**Limites (dans `import_font.rs`)** :
- `const MAX_CFF_GLYPH_WALK: usize = 8 * MAX_OUTLINE_COMMANDS;` (64 Ki)
- `const MAX_CFF_TOTAL_WALK: usize = 8 * MAX_TOTAL_COMMANDS;` (32 Mi)
- WHY à écrire : une courbe CFF coûte environ sept tours (six opérandes et sa part
  d'opérateur) ; huit fois les limites de commandes ne refuse que ce qu'elles laisseraient
  passer.
- `Budget.walk` part de `MAX_TOTAL_WALK` pour une police TrueType et de `MAX_CFF_TOTAL_WALK`
  pour une police CFF (`source.tables().glyf.is_none()`), à la création de `Draw`.
- Dans `rasterize` : si `components` est là, rien ne change ; sinon, si
  `source.tables().cff.is_some()` : sans `Charstrings`, refuser (`ResourceLimit`, on ne sait pas
  mettre à prix) ; avec, `walk.cost > MAX_CFF_GLYPH_WALK` → `ResourceLimit`, sinon retirer
  `walk.cost` de `budget.walk` (`checked_sub`, `ResourceLimit` en cas de manque) — toujours
  **avant** `outline_glyph`. `Charstrings::new` est appelé une fois par pas, comme
  `Components::new`, et passé à `rasterize`.
- Message `ResourceLimit`, exactement :
  `Font exceeds an import resource limit (64 Mi pixels, 1024 pixels per raster side, 8192 outline commands per glyph, 4 Mi commands in total, 32 Ki glyph parts walked per glyph, 16 Mi in total, 64 Ki charstring operations per glyph, 32 Mi in total, or 64 character maps). Try smaller cells or a smaller pixel height.`

**Constructeur `Cff::otf`** : en-tête `[1, 0, 4, 1]`, Name INDEX vide, Top DICT, String INDEX
vide, Global Subr INDEX, puis les autres blocs ; INDEX en décalages de 4 octets ; dans les DICT,
**tout décalage et toute taille en entier de 5 octets (opérateur 29)** pour que la mise en page
ne dépende pas des valeurs. Private DICT (opérateur 18 dans le Top DICT) seulement si
`local_subrs` est donné, avec l'opérateur 19 vers ses sous-programmes. `charset` : format 0
(SID des glyphes 1 et suivants) quand donné, sinon absent (ISOAdobe par défaut).

- [ ] **Étape 1 : déplacer les constructeurs de test** de `components.rs` vers `test_fonts.rs`
  (`mod test_fonts;` sous `#[cfg(test)]` dans `import_font.rs`) ; les tests de `components.rs`
  les importent. `cargo test -p asciitect_io import_font` : tout passe, même nombre de tests.

- [ ] **Étape 2 : écrire les tests qui échouent** (dans `charstrings.rs`, module `tests`) :

```rust
#[test]
fn global_subroutines_that_multiply_are_refused_although_they_draw_nothing() {
    // Global subroutine k (k < 9) calls subroutine k + 1 a hundred times, then returns;
    // subroutine 9 only returns. The glyph calls subroutine 0 and ends: 100^9 calls.
    let bytes = /* Cff { global_subrs: tower, charstrings: [notdef, glyph], .. }.otf(&[('A', 1)]) */;
    assert!(bytes.len() < 4096);
    let result = within(10, move || import_ttf(&bytes, options()));
    assert_eq!(result, Err(ImportError::ResourceLimit));
}

#[test]
fn local_subroutines_that_multiply_are_refused_although_they_draw_nothing() { /* même tour en local_subrs */ }

#[test]
fn the_walk_counts_every_operation_of_the_glyph_and_its_subroutines() {
    // A glyph `rmoveto`, `callgsubr` (a subroutine of one `rlineto` and `return`), `endchar`:
    // exact cost, End::Finished; and the same glyph imports with ink.
}

#[test]
fn a_hint_mask_skips_the_bytes_ttf_parser_skips_even_inside_a_subroutine() {
    // `hstem` with two stems in the glyph, then a subroutine whose `hintmask` mask byte is 10
    // (callsubr): read as an operator it would fail. Walk ends Finished, ttf-parser draws it.
}

#[test]
fn the_walk_of_a_seac_glyph_counts_its_base_and_its_accent() {
    // Custom charset: glyph 1 has the SID STANDARD_ENCODING gives code 65 ('A'), glyph 2 the
    // one it gives code 194 (acute). Glyph 3 is `0 0 65 194 endchar`: its walk is at least
    // the walks of glyphs 1 and 2, and it imports with the ink of both.
}

#[test]
fn ordinary_cff_glyphs_import_as_before() {
    // The cubic test font of `components.rs` imports unchanged (same bits as today).
}

#[test]
fn a_font_with_only_cff2_outlines_is_refused_before_the_first_step() {
    // A `CFF2` table and no `glyf` nor `CFF `: ttf-parser without `variable-fonts` never reads
    // CFF2, so the job refuses the font as InvalidFont.
}
```

  Et dans `import_font.rs` : `each_import_error_tells_the_user_what_was_wrong` reçoit le
  nouveau message et les deux nouvelles limites (`MAX_CFF_GLYPH_WALK >> 10 == 64`,
  `MAX_CFF_TOTAL_WALK >> 20 == 32`).

- [ ] **Étape 3 : les lancer** — `cargo test -p asciitect_io charstrings` : les deux pièges
  échouent par le délai de 10 s (« did not finish »), les autres échouent faute de code.

- [ ] **Étape 4 : écrire `charstrings.rs`** selon la règle du miroir, puis brancher `rasterize`,
  `Budget` et le message.

- [ ] **Étape 5 : relancer** `cargo test -p asciitect_io` : tout passe, dont
  `the_font_file_is_the_one_the_one_shot_import_used_to_write` (Abel est TrueType, inchangé).

- [ ] **Étape 6 : commit** `fix(fonts): price the CFF charstring walk before ttf-parser makes it`

### Tâche 2 : C2 — polices CID (FDArray, FDSelect)

Une police CID trouve ses sous-programmes locaux par glyphe : FDSelect → FDArray → Font DICT →
Private DICT → Local Subrs. Le même piège y passe s'il n'est pas lu.

**Fichiers :** `charstrings.rs`, `test_fonts.rs` (le champ `cid` de `Cff`).

**Interfaces :** consomme la tâche 1 sans changer ses signatures. `Cff { cid: Some(..) }`
écrit : opérateur ROS (12 30, trois opérandes), un charset format 0 obligatoire (identité si
`charset` est `None`), FDArray (12 36) d'un seul Font DICT dont le Private DICT porte
`local_subrs`, FDSelect (12 37) au format demandé (format 3 : une plage, la sentinelle).

- [ ] **Étape 1 : tests qui échouent** :
  `cid_local_subroutines_that_multiply_are_refused` (FDSelect 0 et 3, `within(10, ..)`,
  `Err(ResourceLimit)`) et `an_ordinary_cid_glyph_that_calls_a_local_subroutine_imports_with_ink`
  (FDSelect 0 et 3 ; walk `Finished`, l'import a de l'encre).
- [ ] **Étape 2 : les lancer** : le piège CID dépasse le délai ; l'autre échoue (si le miroir
  refuse une police CID qu'il ne sait pas lire, l'import répond `ResourceLimit` au lieu
  d'encre : c'est l'échec attendu).
- [ ] **Étape 3 : lire FDArray et FDSelect comme ttf-parser** (résolution paresseuse au premier
  `callsubr`, retentée tant qu'elle échoue, comme `ctx.local_subrs`).
- [ ] **Étape 4 : `cargo test -p asciitect_io`** : tout passe.
- [ ] **Étape 5 : commit** `fix(fonts): price the walk of CID-keyed CFF fonts too`

### Tâche 3 : C2 — fuzzing maison des polices TTF et OTF

**Fichiers :** créer `crates/asciitect_io/src/import_font/fuzz.rs` (`#[cfg(test)] mod fuzz;`
dans `import_font.rs`). Un module de tests unitaires et non `tests/fuzz.rs`, parce que la
propriété différentielle a besoin du miroir, privé.

**Interfaces :** consomme `Charstrings`, `Walk`, `End`, `Components`, `rasterize`, `Budget`,
`test_fonts::Cff`. Générateur : le même xorshift que `tests/fuzz.rs` (`Rng(u64)`, `below`),
recopié (six lignes), graines fixes.

- [ ] **Étape 1 : écrire les deux tests**, chacun dans `within(120, ..)` :
  - `damaged_truetype_fonts_are_refused_or_drawn_without_panicking` : `Abel-Regular.ttf`,
    64 coupures régulièrement espacées et 300 copies de 1 à 4 bits inversés (graine
    `0x5eed_0004`). Pour chaque cas que `Face::parse` accepte : chaque glyphe (au plus 300) passe
    par `rasterize` avec un `Budget` neuf, sous `catch_unwind` ; une panique échoue en montrant
    le cas. Plus `import_ttf` entier sur 20 cas.
  - `damaged_opentype_fonts_are_refused_or_drawn_as_the_walk_predicts` : une police `Cff` de
    base qui utilise un sous-programme global, un local, un appel de second niveau, `hstem` puis
    `hintmask`, et un `seac` (au moins deux caractères avec encre) ; toutes ses coupures, puis
    3 000 copies de 1 à 4 retouches (bit inversé, ou octet remplacé par l'un de
    `[10, 11, 12, 14, 19, 20, 28, 29, 139, 255]`, graine `0x5eed_0005`). Pour chaque cas que
    `Face::parse` accepte, sans `glyf` :
    1. `Charstrings::new(&face).is_some() == face.tables().cff.is_some()` ;
    2. pour chaque glyphe : `walk = charstrings.walk(id, MAX_CFF_GLYPH_WALK)` ; si
       `walk.end != End::OverLimit`, tracer avec ttf-parser dans un `Outline` ; si le tracé
       rend `Some`, alors `walk.end == End::Finished` et
       `outline.command_count() <= walk.cost` ;
    3. aucune panique (`catch_unwind`).
- [ ] **Étape 2 : les lancer** (`cargo test -p asciitect_io fuzz`). S'ils trouvent un défaut du
  miroir : le corriger, test d'abord (le cas réduit devient un test de `charstrings.rs`). S'ils
  trouvent une panique **dans ttf-parser** : regarder si elle existe aussi en version de sortie
  (dépassement d'entier vérifié seulement en debug, `debug_assert`) ; si oui, la garde va dans
  notre code avant l'appel ; sinon, noter le cas dans le rapport de tâche et l'exclure du fuzz
  par une condition nommée et commentée. Ne jamais attraper une panique dans le code livré.
- [ ] **Étape 3 : durée** : les deux tests ensemble sous 60 s en debug ; sinon réduire le nombre
  de cas et le dire.
- [ ] **Étape 4 : commit** `test(fonts): fuzz TrueType and OpenType imports against the walk`

### Tâche 4 : I1 — budget de cases dans le cœur

**Fichiers :**
- Créer : `crates/asciitect_core/src/cells.rs` (budget et compte)
- Modifier : `crates/asciitect_core/src/lib.rs` (exports), `document.rs` (`DocError`,
  `validate`, `cel_index`), `session.rs` (champ, `Refused`, `refused()`),
  `session/animation.rs`, `session/resize.rs`
- Tests : `crates/asciitect_core/tests/budget.rs` (nouveau), tests unitaires de `cells.rs`

**Interfaces :**
- `pub const DESKTOP_MAX_CELLS: u64 = 50_000_000;`
- `pub const WEB_MAX_CELLS: u64 = 20_000_000;`
- `pub const MAX_CELLS: u64` = `WEB_MAX_CELLS` si `cfg!(target_arch = "wasm32")`, sinon
  `DESKTOP_MAX_CELLS` — doc : « Most cells a drawing may hold, layers × frames × columns × rows:
  50 million on the desktop, 20 million in the browser. »
- `pub fn cell_count(layers: usize, frames: usize, cols: u32, rows: u32) -> u64` : produit
  saturé à `u64::MAX`.
- `pub fn check_cells(layers: usize, frames: usize, cols: u32, rows: u32, limit: u64) -> Result<(), DocError>`
- `DocError::TooManyCells { cells: u64, limit: u64 }`
- `pub enum Refused { TooManyCells { cells: u64, limit: u64 }, LayerLocked }` (`Clone, Copy,
  Debug, PartialEq, Eq`, `Display`) — `LayerLocked` sert à la tâche 12.
- `Session::insert_frame(&mut self, duplicate: bool) -> Result<(), DocError>`
- `Session::insert_layer(&mut self) -> Result<(), DocError>`
- `Session::resize_canvas` garde sa signature et refuse aussi par le budget.
- `pub fn Session::refused(&self) -> Option<Refused>` : le dernier refus, tant que la révision
  n'a pas changé.
- `#[cfg(any(test, feature = "testing"))] pub fn Session::set_cell_budget(&mut self, cells: u64)`
- Le struct privé `Refusal` (refus de la gomme) est renommé `EraseRefusal` pour libérer le nom.

**Textes, exactement** (nombres groupés par virgules, `52,428,800`) :
- `DocError::TooManyCells` :
  `too many cells: {cells} is over the limit of {limit} (layers × frames × width × height)`
- `Refused::TooManyCells` : la même phrase commençant par `Too many cells: `.
- Quand `limit == WEB_MAX_CELLS`, les deux ajoutent `; the desktop app allows 50,000,000`.
- `Refused::LayerLocked` : `Layer locked: unlock it to type`.

**Règles :**
- `Document::validate` : `cels.len()` comparé à `layers.len().checked_mul(frames.len())`
  (`CelCount` si débordement), puis `check_cells(.., MAX_CELLS)` **avant** de parcourir les
  cases. `cel_index` en arithmétique vérifiée.
- Session : `cell_budget: u64` (= `MAX_CELLS` à la création). Le budget est vérifié **en
  premier**, avant `finish_cel_edit` ou tout autre effet : un refus ne change rien d'autre
  (même révision, même sélection flottante, même geste), il note seulement le refus.
- Le collage ne fait jamais grossir le dessin (les cases flottantes tombent dans une image
  existante) : rien à refuser, un test l'épingle.

- [ ] **Étape 1 : tests qui échouent** (`tests/budget.rs` et `cells.rs`) :
  - `the_budget_is_fifty_million_cells_on_the_desktop_and_twenty_in_the_browser` (constantes ;
    `MAX_CELLS == DESKTOP_MAX_CELLS` hors wasm).
  - `cells_are_counted_without_overflow` (`cell_count(usize::MAX, 2, 1024, 1024) == u64::MAX` ;
    `check_cells` accepte 50 000 000 tout juste, refuse 50 000 001).
  - `each_refusal_says_how_many_cells_and_the_limit` (les trois textes ci-dessus, dont le
    suffixe web).
  - `a_frame_past_the_budget_is_refused_and_nothing_else_changes` : budget = cases actuelles ;
    une sélection flottante en cours ; `insert_frame(false)` → `Err(TooManyCells { .. })`,
    même nombre d'images, même révision, toujours flottante, `refused()` donne le refus ; une
    modification suivante l'efface.
  - même chose pour `insert_frame(true)`, `insert_layer()` et `resize_canvas` qui agrandit ;
    rétrécir reste permis ; atteindre le budget exactement est permis.
  - `the_desktop_budget_holds_47_frames_of_1024_by_1024` : document 1024 × 1024,
    `insert_frame(true)` 46 fois → 47 images ; la 48e est refusée (50 331 648 cases). (Les
    copies partagent leurs cases : quelques dizaines de Mo.)
  - `pasting_never_grows_the_drawing` : copier, coller, valider : `cell_count` inchangé.
  - `validate_refuses_a_document_over_the_budget_before_reading_its_cells` (unitaire,
    `document.rs`, avec des grilles partagées).
- [ ] **Étape 2 : les lancer**, les voir échouer.
- [ ] **Étape 3 : implémenter.** Adapter les appelants du cœur et des tests existants à la
  nouvelle signature (`insert_frame(..).unwrap()` dans les tests). Dans `crates/asciitect_app`,
  les trois appels (`animation.rs:131,135,167`) deviennent `.ok();` pour compiler — la tâche 7
  y branche l'affichage.
- [ ] **Étape 4 : `cargo test --workspace`** : tout passe.
- [ ] **Étape 5 : commit** `feat(core): refuse drawings over the cell budget`

### Tâche 5 : I1 — le lecteur de projet refuse avant d'allouer

**Fichiers :** `crates/asciitect_io/src/project.rs` (`read_timeline`, `Cels::read`).

**Interfaces :** consomme `check_cells`, `MAX_CELLS`, `DocError::TooManyCells` (tâche 4).

- [ ] **Étape 1 : tests qui échouent** (module `tests` de `project.rs`) :
  - `a_file_over_the_budget_is_refused_at_its_frames_line` : `canvas 1024 1024`, 48 calques,
    `frames 1` → erreur à la ligne de `frames`, message de `DocError::TooManyCells`
    (`too many cells: 50,331,648 is over the limit of 50,000,000 …`).
  - `a_file_whose_counts_multiply_past_the_address_space_is_refused_quickly` : `canvas 1 1`,
    65 536 lignes `layer`, 65 536 lignes `frame` (le fichier d'environ 2 Mo qui donne 0 case en
    wasm) → refusé à la ligne `frames`, `too many cells: 4,294,967,296 …`.
  - `an_absurd_layer_count_is_refused_before_its_lines_are_read` : `layers 18446744073709551615`
    → refusé à la ligne `layers`.
- [ ] **Étape 2 : les lancer**, les voir échouer (le premier lirait jusqu'à la fin du fichier).
- [ ] **Étape 3 : implémenter** : `check_cells(layer_count, 1, cols, rows, MAX_CELLS)` après
  `layers N`, `check_cells(layer_count, frame_count, cols, rows, MAX_CELLS)` après `frames N`,
  erreur `lines.error(e.to_string())` ; `Cels::read` calcule `total` en `checked_mul`.
- [ ] **Étape 4 : `cargo test -p asciitect_io`** : tout passe.
- [ ] **Étape 5 : commit** `fix(io): refuse a project over the cell budget before allocating it`

### Tâche 6 : I1 — allocations faillibles du rendu

**Fichiers :** `crates/asciitect_render/src/lib.rs`, `thumbnail.rs`, `reduced.rs` ; les
`match` exhaustifs sur `RenderError` ailleurs (le compilateur les montre ; dans
`crates/asciitect_app`, seulement s'il y en a, pour montrer le nouveau refus).

**Interfaces :**
- `RenderError::OutOfMemory`, texte `not enough memory for the image`.
- `pub(crate) fn transparent_pixels(bytes: usize) -> Result<Vec<u8>, RenderError>` :
  `try_reserve_exact` puis `resize(bytes, 0)` ; `OutOfMemory` en cas d'échec. Remplace les trois
  `vec![0; …]` des images.
- Les grilles de `flatten` (au plus 1 Mi cases, 20 Mo) restent infaillibles : borne connue.

- [ ] **Étape 1 : tests qui échouent** : `an_image_that_cannot_be_allocated_is_refused`
  (`transparent_pixels(usize::MAX)` → `Err(OutOfMemory)` ; `transparent_pixels(8)` → huit
  zéros) et le texte dans `each_render_error_says_what_went_wrong`.
- [ ] **Étape 2 : les lancer** (échec de compilation attendu).
- [ ] **Étape 3 : implémenter**, puis adapter les `match`.
- [ ] **Étape 4 : `cargo test --workspace`**.
- [ ] **Étape 5 : commit** `fix(render): refuse an image that cannot be allocated`

### Tâche 7 : I1 — montrer les refus dans l'application

**Fichiers :** créer `crates/asciitect_app/src/refusals.rs` (tout l'affichage ; `mod refusals;`
dans `lib.rs`) ; `crates/asciitect_app/src/bars.rs` : **une seule ligne** dans `status`,
`crate::refusals::show(ui, &editor.session);`, tout à la fin de la fermeture
`ui.horizontal(|ui| { ... })`, juste après le bloc de la notice rouge (ligne annoncée au lot B,
qui réordonne cette fonction : ne rien y changer d'autre) ; `crates/asciitect_app/src/animation.rs`
(les trois appels) ; `crates/asciitect_app/src/resize.rs` (aucun changement attendu :
`editor.resize(..).ok()` laisse déjà la session noter le refus) ; test :
`crates/asciitect_app/tests/ui/animation.rs`.

**Interfaces :** consomme `Session::refused()`, `Refused` (Display), `set_cell_budget`.
Produit `pub fn refusals::show(ui: &mut egui::Ui, session: &Session)` : s'il y a un refus,
`ui.separator()` puis `ui.colored_label(theme::RED, refused.to_string())`, sinon rien.

- [ ] **Étape 1 : test qui échoue** :
  `adding_a_frame_past_the_budget_says_so_in_the_status_bar` — fenêtre de test, budget de la
  session réglé à ses cases actuelles, clic sur « Add frame » : toujours une image, et la barre
  d'état montre `Too many cells: …` (texte exact attendu calculé depuis le document). Après un
  trait de crayon, le texte a disparu.
- [ ] **Étape 2 : le lancer**, le voir échouer.
- [ ] **Étape 3 : implémenter** `refusals.rs` et la ligne de `status`. L'ouverture d'un fichier
  trop gros passe déjà par le message d'erreur du lecteur (tâche 5) : rien à faire.
- [ ] **Étape 4 : `cargo test -p asciitect_app`**.
- [ ] **Étape 5 : commit** `feat(app): show the cell-budget refusals in the status bar`

### Tâche 8 : I5 cœur — retouche de glyphe et timeline sans balayage inutile

Aujourd'hui chaque pixel de glyphe retouché balaie toutes les cases de toutes les images
(`op.rs`, `glyph_dirty`), et une durée ou un nom de calque redessine tout le canevas
(`timeline.rs`, fin de `apply`).

**Fichiers :** `crates/asciitect_core/src/op.rs`, `session/fonts.rs`,
`document/timeline.rs` ; tests unitaires de `op.rs` et `crates/asciitect_core/tests/dirty.rs`.

**Interfaces :**
- `Op::SetGlyphPixels { id, changes, footprint: Option<Dirty> }` — doc : « Where the cells that
  show the glyph lie, when already known. The edit leaves every cell alone, and history replays
  edits in order, so the inverse, undo and redo keep it. »
- À l'application : `dirty = footprint.unwrap_or_else(|| glyph_dirty(doc, id))` ; l'inverse
  porte `Some(dirty)`. `glyph_dirty` devient `pub(crate)`.
- `GlyphStroke` garde `footprint: Dirty`, calculé une fois dans `begin_glyph_stroke` ; chaque
  segment le passe.
- Timeline : `Duration` → `Dirty::None` ; `LayerProperties` → `Dirty::All` seulement si
  `visible` change, sinon `Dirty::None` ; le reste inchangé. `changed` ne bouge pas (la révision
  avance toujours : l'enregistrement le voit).

- [ ] **Étape 1 : tests qui échouent** :
  - `a_glyph_edit_uses_the_footprint_it_carries` : glyphe présent ailleurs, `footprint:
    Some(Dirty::Cells(r))` → `applied.dirty == Dirty::Cells(r)` et l'inverse porte
    `Some(Dirty::Cells(r))`.
  - `a_glyph_stroke_and_its_undo_redraw_every_cell_that_shows_the_glyph` : deux images, deux
    calques, glyphe à trois endroits ; trait de deux segments puis annulation : `take_dirty()`
    couvre les trois cases à chaque fois.
  - `durations_and_layer_names_do_not_redraw_the_canvas` : `set_frame_duration` →
    `take_dirty() == Dirty::None` et la révision a augmenté ; renommer ou verrouiller → `None` ;
    masquer → `All`.
- [ ] **Étape 2 : les lancer**, les voir échouer.
- [ ] **Étape 3 : implémenter.**
- [ ] **Étape 4 : vérifier les lecteurs dans l'application** : chaque appel de `take_changes`,
  `take_dirty`, `needs_redraw` dans `crates/asciitect_app` ; dire dans le rapport de tâche
  qu'aucun ne dépend d'une durée ou d'un nom (aperçu, pelure d'oignon, timeline), ou lequel et
  pourquoi.
- [ ] **Étape 5 : `cargo test --workspace`**.
- [ ] **Étape 6 : commit** `perf(core): price a glyph's footprint once per stroke; durations and names redraw nothing`

### Tâche 9 : M16 — export GIF d'un long film

**Fichiers :** `crates/asciitect_io/src/gif_export/frames.rs`, `gif_export/palette.rs`.

**Interfaces :**
- `fn worth_trying_whole(region: (u32, u32, u32, u32), whole: (u32, u32, u32, u32)) -> bool` :
  vrai quand la zone changée couvre plus de la moitié de l'image (`2 × aire > aire entière`).
  L'image entière n'est codée en plus de la zone que dans ce cas.
- `Colors` : la `BTreeMap<[u8; 3], u8>` devient une table à adressage ouvert de 512 cases
  (clé `u32` = rgb avec un bit de présence, valeur `u8`, hachage multiplicatif), mêmes
  méthodes, même ordre d'indices (ordre d'apparition).

- [ ] **Étape 1 : tests qui échouent** : `worth_trying_whole` aux bornes (moitié exacte → faux,
  un pixel de plus → vrai, zone = image → ne pas coder deux fois) ; `Colors` : chaque couleur
  retrouvée à son indice d'insertion, 256 couleurs acceptées, la 257e refusée, l'entrée
  transparente.
- [ ] **Étape 2 : les lancer.**
- [ ] **Étape 3 : implémenter.**
- [ ] **Étape 4 : `cargo test -p asciitect_io`** : les tests d'octets exacts du GIF
  (`tests/gif_export.rs`, `tests/golden.rs`) passent sans être modifiés. Si l'un d'eux change,
  s'arrêter et le rapporter (cela voudrait dire que l'image entière gagnait sur une petite zone).
- [ ] **Étape 5 : commit** `perf(gif): encode the whole image only when the change covers most of it`

### Tâche 10 : M16 — fin de lecture d'un gros projet, historique qui échoue

**Fichiers :** `crates/asciitect_core/src/document.rs`, `history.rs`,
`crates/asciitect_io/src/project.rs`.

**Interfaces :**
- `pub fn Document::from_checked_cells(parts: DocumentParts) -> Result<Self, DocError>` — doc :
  « For a reader that checked every cell against the font and the palette while it built the
  grids: checks everything else (sizes, counts, tags, the cell budget). » Contient
  `debug_assert!(doc.validate().is_ok())`. Le lecteur l'appelle à la place de `from_parts`.
- `Document::validate` se découpe en `validate_structure` (privée) et le parcours des cases.
- `History::replay` : quand un inverse ne s'applique plus, plus de `debug_assert` : il vide les
  piles d'annulation et de rétablissement (et le groupe ouvert), termine le reste du groupe
  comme aujourd'hui et rend `Dirty::All`. Même comportement en debug et en sortie.

- [ ] **Étape 1 : tests qui échouent** :
  - `from_checked_cells_refuses_each_broken_structure` (les cas de
    `from_parts_refuses_each_broken_structure`, plus le budget).
  - `an_inverse_that_no_longer_applies_empties_the_history` : appliquer une case par
    l'historique, rétrécir le document hors historique (`apply` direct d'un `ReplaceCanvas`),
    `undo` → pas de panique, `can_undo() == false`, `can_redo() == false`, document valide.
- [ ] **Étape 2 : les lancer** (le second panique aujourd'hui en debug).
- [ ] **Étape 3 : implémenter.**
- [ ] **Étape 4 : `cargo test --workspace`** : les tests de lecture (erreurs à la bonne ligne)
  passent sans changement.
- [ ] **Étape 5 : commit** `fix(core): read a big project without checking its cells twice; empty a broken history`

### Tâche 11 : M2 et M4 — nom non UTF-8, ligne de commande

**Fichiers :** `crates/asciitect_io/src/project.rs` (`named_like_a_project`),
`crates/asciitect_cli/src/main.rs`, `crates/asciitect_cli/tests/cli.rs`.

**Interfaces / textes :**
- M2 : `named_like_a_project` lit le nom par `to_string_lossy()` (l'extension est ASCII et
  survit) au lieu de `to_str()`.
- M4, sorties exactes sur la sortie standard :
  - GIF dont une durée a changé : `wrote {out} (timing adjusted to GIF's 10 ms steps, minimum 20 ms)`
  - texte avec des glyphes sans caractère : `wrote {out} ({n} cell(s) without a character, written as ?)`
  - police : `fn read_at_most(path: &str, limit: usize) -> std::io::Result<Vec<u8>>` lit au plus
    `limit + 1` octets (`File::open`, `take`, `read_to_end`) ; `font` l'appelle avec
    `MAX_IMPORT_BYTES`, et `import_ttf` répond déjà `FileTooLarge` au-delà.

- [ ] **Étape 1 : tests qui échouent** :
  - `#[cfg(unix)] a_project_named_in_bytes_that_are_not_utf8_is_still_a_project`
    (`OsStr::from_bytes(b"caf\xe9.asciitect")`) et
    `#[cfg(windows)] a_project_named_with_an_unpaired_surrogate_is_still_a_project`
    (`OsString::from_wide(&[0xD800, ..".asciitect"])`).
  - CLI : `export_gif_says_when_timing_was_adjusted` (une image de 15 ms),
    `export_text_says_how_many_cells_had_no_character`, `a_font_file_over_16_mib_is_refused`
    (fichier de 16 Mio + 1 octet → `{file}: Font file exceeds the 16 MiB import limit.`, texte
    de `ImportError::FileTooLarge`), et `read_at_most` (fichier de 100 octets, limite 10 → 11
    octets).
- [ ] **Étape 2 : les lancer.**
- [ ] **Étape 3 : implémenter.**
- [ ] **Étape 4 : `cargo test -p asciitect_io -p asciitect_cli`**.
- [ ] **Étape 5 : commit** `fix(cli): report GIF and text export warnings, bound the font read`

### Tâche 12 : M7 — texte sur un calque verrouillé

**Fichiers :** `crates/asciitect_core/src/session/text.rs`,
`crates/asciitect_core/tests/text.rs`.

**Interfaces :** consomme `Refused::LayerLocked` et `refused()` (tâche 4) ; l'affichage est
déjà branché par la tâche 7.

- Sur un calque verrouillé : `type_char` n'écrit rien et **le curseur ne bouge pas** ;
  `text_backspace` ne recule pas ; `paste_text` ne fait rien ; les trois notent
  `Refused::LayerLocked`.

- [ ] **Étape 1 : test qui échoue** : `typing_on_a_locked_layer_moves_nothing_and_says_why`
  (curseur immobile, aucune case écrite, `refused() == Some(Refused::LayerLocked)` ; après
  déverrouillage et une frappe, le refus disparaît).
- [ ] **Étape 2 : le lancer.**
- [ ] **Étape 3 : implémenter.**
- [ ] **Étape 4 : `cargo test --workspace`**.
- [ ] **Étape 5 : commit** `fix(core): typing on a locked layer stays put and says why`

### Tâche 13 : M15 — un seul rapprochement des polices

Décision de la session mère (2026-10-17, A2) : le lot A ne fait que la partie cœur de M15.
`Session.tool` et `FillMode` restent tels quels ; ce nettoyage d'API se fera après la fusion
de A et B dans `main` (le lot B réécrit le bloc Fill de `colors.rs`). À noter en « reste ».

**Fichiers :** `crates/asciitect_core/src/session/fonts.rs`, `session/selection.rs`.

**Interfaces :** `use_font` et `Clip::remap_font` partagent un seul index « glyphe cible par
(caractère, dessin à la taille cible) » et un seul ré-échantillonnage ; comportement inchangé.

- [ ] **Étape 1 : test d'épinglage** : un même cas (glyphe nommé et glyphe anonyme, tailles
  différentes) passé par `use_font` puis par un collage entre deux polices ; noter ce que chacun
  retrouve aujourd'hui, et l'épingler.
- [ ] **Étape 2 : le lancer** : il passe (épinglage avant refactorisation).
- [ ] **Étape 3 : factoriser** sans changer ce que chacun retrouve.
- [ ] **Étape 4 : `cargo test --workspace`** : les tests existants de `use_font` et du collage
  entre polices passent sans modification.
- [ ] **Étape 5 : commit** `refactor(core): one font matcher for font replacement and paste`

### Tâche 14 : relecture d'ensemble et vérification

- [ ] **Étape 1 : relecture d'ensemble** (sous-agent sonnet) de toute la branche depuis
  `f234ed6` : la règle du miroir CFF tenue partout, aucun refus qui change l'état, textes
  exacts, fichiers hors lot.
- [ ] **Étape 2 : corrections** de la relecture, test d'abord, relues.
- [ ] **Étape 3 : `verify.ps1`** (commande des contraintes communes, ~8 min) : lire la fin du
  fichier ; `PASS` attendu.
- [ ] **Étape 4 : compte rendu** dans la section « État » ci-dessous.

---

## État

### Verdict (2026-10-17)

**`verify.ps1` : PASS** sur `f5bedf2` (branche `claude/mystifying-bartik-50d6f1`, partie de `main`
`f234ed6`) : 1 062 tests, 4 ignorés comme avant (969 tests avant le lot), clippy natif et wasm
propres, banc Edge complet (« ALL CHECKS PASSED »). Rien n'est fusionné ni poussé.

**Remise à jour sur `main` (2026-10-21)** : `main` fusionné deux fois dans la branche (`929fee5`
jusqu'à `3e29f8b`, puis `4b19138` jusqu'à `79fac75`). Six conflits d'imports et d'ajouts
voisins (cases carrées, collage de texte), les deux côtés gardés ; un test de collage de `main`
traite maintenant le refus de `insert_frame`. **`verify.ps1` : PASS** sur `4b19138` : 1 315 tests,
5 ignorés (comme `main`), banc Edge complet.

Exécution : 13 tâches, chacune relue (spec et qualité), quatre tours de correction (tâches 3, 9,
10, 13), relecture d'ensemble « prête à fusionner » sans défaut critique ni important, une vague
de finitions relue. Implémenteurs et relecteurs sonnet, re-relectures ciblées haiku.

### Fait

- **C2** : une police CFF est mise à prix avant que ttf-parser la parcoure, par un miroir de son
  interpréteur (`import_font/charstrings.rs`) et de sa lecture de la table
  (`import_font/cff_table.rs`), polices SID et CID. Le piège (sous-programmes qui s'appellent
  100 fois sur 10 niveaux) est refusé en quelques millisecondes au lieu de geler. Limites :
  64 Ki opérations par glyphe, 32 Mi par import. Les 8 polices CJK CID trouvées sur ce PC
  passent à 18–44 % de la limite totale. Une police CFF2 seule reste refusée (ttf-parser la
  lit sans `variable-fonts` : jamais). Fuzzing maison des polices TTF et OTF (13 polices de base,
  ~100 000 cas), avec une propriété différentielle miroir ↔ ttf-parser ; aucun défaut trouvé,
  25 casses volontaires du miroir toutes attrapées.
- **I1** : budget de cases (calques × images × largeur × hauteur) de 50 M sur le bureau, 20 M en
  ligne (`asciitect_core::cells`). Refusé par `Document::validate`, par l'ajout ou la copie
  d'image, l'ajout de calque, le redimensionnement (le refus ne change rien d'autre), et par le
  lecteur de projet à la ligne `layers` ou `frames`, avant toute grille (le fichier « 65 536 ×
  65 536 » qui donnait 0 case en wasm est refusé). Produits calques × images vérifiés partout.
  Images du rendu allouées sans faire planter (`RenderError::OutOfMemory`). La barre d'état
  montre le refus (« Too many cells: 52,428,800 is over the limit of 50,000,000 (layers × frames
  × width × height) ») jusqu'au prochain changement du dessin, du calque ou de l'image. Le
  collage ne fait jamais grossir le dessin : rien à refuser, un test l'épingle.
- **I5, cœur** : l'empreinte d'un glyphe est calculée une fois par trait et portée par l'édition
  et son inverse (annuler ne rebalaie plus) ; durées, noms et verrou ne redessinent plus le
  canevas (le masquage, si).
- **M16** : export GIF d'un long film 5 à 9 fois plus rapide (300 images, petite retouche :
  0,87 s → 0,17 s), fichiers identiques à l'octet ; message lisible si la mémoire manque ; un gros
  projet ne revérifie plus chaque case à la fin de sa lecture ; un historique dont un inverse ne
  s'applique plus est vidé (plus de saut silencieux), le dessin compte alors comme non enregistré.
- **M2** : un projet au nom non UTF-8 reste protégé contre l'écrasement.
- **M4** : la ligne de commande dit quand les durées GIF ont été arrondies et combien de cases
  n'ont pas de caractère ; elle ne lit qu'au plus 16 Mio + 1 octet d'une police.
- **M7** : taper, effacer ou coller du texte sur un calque verrouillé ne bouge plus le curseur et
  affiche « Layer locked: unlock it to type ».
- **M15, cœur** : terminé en test d'épinglage des deux règles de rapprochement des polices ; la
  factorisation essayée a été annulée (elle partageait trois lignes et multipliait par dix la
  mémoire d'un collage sur une police de 65 536 glyphes).

### Reste et besoins hors lot

- **M15, API** (décision de la session mère) : `Session.tool` privé et `FillMode` en enum, après
  la fusion de A et B. Le nouveau `tool_options.rs` du lot B lit `session.fill.everywhere` /
  `all_frames`.
- **Lot B** : ses nouveaux appels de `insert_frame`, `insert_layer`, `resize_canvas` doivent
  traiter le `Result` (`.ok()` suffit : la session note le refus) ; garder
  `crate::refusals::show(ui, &editor.session);` en dernière ligne de `bars::status` (accord du
  lot B) ; l'affichage du canevas, de la pelure d'oignon et de l'aperçu d'export jette les erreurs
  de rendu (`.ok()`) : une image refusée faute de mémoire manque sans avis ; un long refus en
  ligne pourrait déborder de la barre d'état (non mesuré).
- **Préexistant, vu en passant** : crayon et gomme sur un calque verrouillé ne disent rien ; avec
  le masque « Color » seul, la gomme affiche « Color alone erases nothing » au lieu du verrou.
- **Documentation** : `docs/sante/architecture.md` (lignes 33, 74, 75) ne connaît pas
  `charstrings.rs`, `cff_table.rs`, `cells.rs`, `refusals.rs` ni les nouvelles gardes.
- **À vérifier sur ton PC Windows** : importer une vraie police CJK OTF (CID) dans l'application
  (les tests CFF sont synthétiques ; la mesure sur polices réelles était une sonde jetable).
- **Linux (lot C, Pi)** : le test `cfg(unix)` de M2 (nom non UTF-8) n'a été que compilé.
- **Question pour toi, sans urgence** : remplacer la police reprend le *dernier* de deux glyphes
  anonymes identiques, un collage le *premier* ; c'est peut-être un hasard de code, et cela
  décide l'ordre visible de la planche de glyphes.
- Petites remarques non bloquantes des relectures (tests de couverture, commentaires) : dans le
  registre d'exécution `.superpowers/sdd/2026-10-17-sortie-lot-a/progress.md` (ignoré par git, à
  supprimer après la fusion), triées « peuvent rester » par la relecture d'ensemble.

### Décisions prises seul (révisables)

| Choix | Raison | Comment l'annuler |
|---|---|---|
| Garde CFF par un miroir exact de ttf-parser 0.25.1 (pas de patch, pas de borne statique) | Une borne statique refuserait les polices ordinaires (masques d'indices, sous-programmes) ; le miroir compte exactement et ne s'arrête jamais avant ttf-parser | Supprimer `charstrings.rs` et `cff_table.rs` et leur appel dans `rasterize` |
| Limites CFF : 64 Ki opérations par glyphe, 32 Mi par import | Huit fois les limites de commandes existantes ; les polices CJK réelles mesurées passent à 18–44 % | Une constante chacune dans `import_font.rs` |
| Un `seac` et la recherche des sous-programmes locaux d'une police CID sont comptés dans le prix | Sans cela, un arbre de `seac` ou un gros Private DICT relu par chaque glyphe ferait un autre piège | Retirer ces deux comptes dans `charstrings.rs` / `cff_table.rs` |
| Texte des refus : « Too many cells: N is over the limit of L (layers × frames × width × height) », plus « ; the desktop app allows 50,000,000 » en ligne ; « Layer locked: unlock it to type » ; « GIF: not enough memory; reduce the scale or canvas size » | Dire le nombre, la limite et ce qui compte ; même style que les messages voisins | Les chaînes de `cells.rs`, `session.rs`, `gif_export.rs` |
| Le refus dure jusqu'au prochain changement du dessin, du calque ou de l'image | Comme l'avis de la gomme ; un « Layer locked » resté après un changement de calque tromperait | `refused()` et les deux réglages dans `session.rs` |
| GIF : l'image entière n'est essayée que si la retouche couvre au moins la moitié | Gain de vitesse sans changer un seul octet des fichiers de référence (à la moitié exacte, l'ancien choix est gardé) | `worth_trying_whole` dans `gif_export/frames.rs` |
| Un historique cassé est vidé et le dessin compte comme non enregistré | Son état est incertain : demander d'enregistrer est le côté prudent | Deux lignes dans `History::forget_every_step` |
| `Document::add_frame` réservé aux tests (comme `add_layer`) | Il contournait le budget ; seuls les tests l'appelaient | Retirer le `cfg` dans `document.rs` (et la ligne `testing` ajoutée aux dépendances de test du CLI) |
| M15 cœur réduit à un test d'épinglage | Rien ne valait d'être partagé sans coût (KISS) | Reprendre le commit annulé `4dc5f6b` |
| Fuzzing : 8 imports entiers de polices TrueType au lieu de 20 | Ils faisaient 80 % du temps ; chaque glyphe de chaque cas est déjà tracé | Une constante dans `import_font/fuzz.rs` |
