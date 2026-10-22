# R0 : clés de texte, plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Chaque texte visible d'Asciitect passe par une clé typée et une table anglaise, sans qu'un seul caractère affiché change.

**Architecture:** Nouvelle crate sans dépendance `asciitect_text` : un enum de clés par domaine (`src/keys/<domaine>.rs`), une table par langue (`src/en/<domaine>.rs`, `match` exhaustif), un trait `Phrase` commun et une langue courante globale. Les erreurs des crates basses tirent leur `Display` de la table. Un test dans `asciitect_app` refuse toute chaîne qui ressemble à un texte affiché ; une liste de fichiers « pas encore migrés » se vide tâche après tâche.

**Tech Stack:** Rust 2024 (1.98), egui/eframe 0.36, egui_kittest, `verify.ps1`.

**Spec:** `docs/superpowers/specs/2026-10-22-r0-cles-de-texte-design.md`

## Global Constraints

- Aucune dépendance dans `asciitect_text` (`[dependencies]` vide).
- Une seule langue : `Lang::En`. Aucune phrase française, aucun réglage de langue.
- **Ce que l'utilisateur voit est identique au caractère près** (libellés, info-bulles, noms
  accesskit, titres de fenêtre, messages d'erreur).
- Le journal des versions (`changelog.json` et son affichage), la ligne de commande, l'installateur,
  le site et `packaging/web/index.html` restent hors du système.
- Texte visible : jamais de tiret long (`scripts/check-dashes.ps1` scanne déjà tout `.rs`).
- Code et commentaires en anglais ; style du code voisin (commentaires sobres, noms parlants).
- Lancer `verify.ps1` depuis l'outil PowerShell :
  `cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File <worktree>\verify.ps1 > %TEMP%\asciitect-verify.txt 2>&1"`, puis lire la fin du fichier (`PASS`). Compter ~6 min.
  Pour une tâche : `cargo test -p <crate>` et `cargo clippy --workspace --all-targets -- -D warnings`
  suffisent ; la version web se contrôle avec
  `cargo clippy -p asciitect_app --target wasm32-unknown-unknown -- -D warnings`.

## Review Focus

1. **Textes formatés** (`format!("{fps:.decimals$} fps")`, nombres, unités, « · ») : le rendu doit
   rester identique ; la variante porte les valeurs, la table fait le `format!`.
2. **Code propre au navigateur** (`#[cfg(target_arch = "wasm32")]`) : ses textes sont migrés aussi ;
   le scanner lit tous les fichiers, quelle que soit la cible.
3. **Pluriels et textes choisis par condition** (« 1 frame » / « 3 frames ») : la condition reste
   dans la table (une variante, un `match` sur le nombre), pas dans l'écran.
4. **Textes de mesure** (`LONGEST_*`, règle « rien ne bouge ») : un texte qui sert à réserver une
   largeur et qui contient des lettres passe aussi par la table, pour que la mesure suive la langue.
5. **Noms accesskit et info-bulles** : ce sont des textes visibles ; les tests d'interface qui les
   lisent doivent passer sans changer leurs chaînes attendues.

---

### Task 1: La crate `asciitect_text` et le contrôle des chaînes

**Files:**
- Create: `crates/asciitect_text/Cargo.toml`, `src/lib.rs`, `src/keys/mod.rs`, `src/keys/common.rs`, `src/en/mod.rs`, `src/en/common.rs`
- Create: `crates/asciitect_app/tests/raw_text.rs` (scanner + test)
- Modify: `crates/asciitect_app/Cargo.toml` (dépendance `asciitect_text`)

**Interfaces:**
- Produces :
  - `pub enum Lang { En }` ; `pub fn lang() -> Lang` ; `pub fn set_lang(lang: Lang)` (un `AtomicU8`, `En` par défaut).
  - `pub trait Phrase { fn in_lang(&self, lang: Lang) -> Cow<'static, str>; fn show(&self) -> Cow<'static, str> { self.in_lang(lang()) } }`
  - Macro `phrase_display!(Type)` qui implémente `fmt::Display` via `show()`.
  - Un domaine = `keys/<d>.rs` (`pub enum <D>Text { ... }`, réexporté à la racine) + `en/<d>.rs` (`pub(crate) fn <d>(t: &<D>Text) -> Cow<'static, str>`, `match` exhaustif sans `_`). `impl Phrase for <D>Text` dans `keys/<d>.rs` : `match lang { Lang::En => en::<d>(self) }`.
  - Premier domaine `CommonText` (textes partagés : `Apply`, `Cancel`, `Ok`, `Close`…, à remplir par les tâches suivantes).
  - Dans `raw_text.rs` : `const PENDING: &[&str]` (chemins relatifs à `crates/asciitect_app/src` pas encore migrés ; au départ, **tous** les fichiers qui ont au moins une chaîne signalée).

- [ ] **Step 1: Tests de la crate** (`crates/asciitect_text/src/lib.rs`, `#[cfg(test)]`) :
  `english_is_the_default` (`lang() == Lang::En`), `show_uses_the_current_language`
  (`CommonText::Cancel.show() == "Cancel"`), `display_matches_show`
  (`CommonText::Cancel.to_string() == "Cancel"`).
- [ ] **Step 2:** `cargo test -p asciitect_text` : échoue (crate absente).
- [ ] **Step 3:** Écrire la crate selon les interfaces ci-dessus.
- [ ] **Step 4: Tests du scanner** (`raw_text.rs`) sur des sources en mémoire :
  - signale `ui.label("Apply font")` ; ne signale pas `ui.label("99")`, `"{n}"`, `"{name} · {ms}"` (lettres seulement dans les accolades) ;
  - ignore les commentaires `//`, les attributs `#[...]`, les lignes qui portent `text-ok` ;
  - ignore les arguments de `Id::new(`, `id_salt(`, `expect(`, `panic!(`, `unreachable!(`, `debug_assert…`, `assert…`, `log::…`, `env!(`, `include_bytes!(`, `include_str!(`, `concat!(` ;
  - lit les chaînes brutes `r"…"`, `r#"…"#`, les échappements `\"`, et ne confond pas une durée de vie `'a` avec un caractère ;
  - s'arrête à la ligne `#[cfg(test)]` (tests en bas de fichier) et saute les fichiers `tests.rs`, `*_tests.rs`, `test_fonts.rs`.
- [ ] **Step 5: Test principal** `no_raw_text_outside_pending_files` : parcourt `crates/asciitect_app/src`, échoue en listant `fichier:ligne: "chaîne"` pour tout fichier signalé qui n'est pas dans `PENDING` ; échoue aussi si un fichier de `PENDING` n'a plus rien à signaler (la liste ne garde pas de fichier fini).
- [ ] **Step 6:** `cargo test -p asciitect_text` et `cargo test -p asciitect_app --test raw_text` : PASS.
- [ ] **Step 7:** Commit `feat(text): a key and an English table for every visible text, and a check`.

### Task 2: Les erreurs des crates basses passent par la table

**Files:**
- Create: `crates/asciitect_text/src/keys/errors.rs`, `src/en/errors.rs`
- Modify: `Display` de `DocError`, `FontError`, `OpError`, `Refused` (`asciitect_core`), `ExportError`, `GifError`, `Overflow`, `ImportError`, `ImageError`, `FormatError` (`asciitect_io`), `ConvertError` (`asciitect_convert`), `RenderError` (`asciitect_render`) ; leurs `Cargo.toml`.
- Hors tâche : `import_font/fuzz.rs` (`Case`, outil de test).

**Interfaces:**
- Consumes : `Phrase`, `phrase_display!` (Task 1).
- Produces : `pub enum ErrorText { ... }` ; sur chaque type d'erreur, `pub fn text(&self) -> ErrorText`, et `Display` = `self.text().show()`.

- [ ] **Step 1: Test** dans `asciitect_text` : `error_phrases_are_the_former_ones`, une assertion par variante avec la phrase anglaise actuelle (copiée des `Display` d'aujourd'hui, par exemple `ErrorText::UnknownGlyph { id: 7 }` → `"unknown glyph 7"`).
- [ ] **Step 2:** Le test échoue (variantes absentes).
- [ ] **Step 3:** Écrire `ErrorText` et sa table ; brancher chaque `Display` sur `text()`.
- [ ] **Step 4:** `cargo test --workspace` : PASS (les tests existants qui comparent des messages d'erreur ne changent pas).
- [ ] **Step 5:** Commit `refactor(text): the errors of core, io, convert and render read the table`.

### Tasks 3 à 7: Migrer les textes de l'application, domaine par domaine

Même déroulé pour chaque tâche ; seul le lot de fichiers change. Chaque tâche crée son domaine
(`keys/<d>.rs`, `en/<d>.rs`), y range les textes de ses fichiers, remplace les littéraux par des
clés (`ui.button(FontsText::ApplyFont.show())` ou `.to_string()` selon ce qu'egui accepte), met
`// text-ok` sur les chaînes qui ne s'affichent pas (clés de préférences, extensions, noms
d'événements du navigateur, identifiants), puis **retire ses fichiers de `PENDING`**. Un texte déjà
présent dans un autre domaine ou dans `CommonText` réutilise sa clé (une phrase n'existe qu'une
fois). Les `pub const` de textes (par exemple `bars::ERASES_NOTHING`) deviennent des clés ; les
tests qui les importaient lisent la clé (`BarText::ErasesNothing.to_string()`).

- [ ] **Step 1:** Retirer les fichiers de la tâche de `PENDING`, lancer `cargo test -p asciitect_app --test raw_text` : FAIL, avec la liste des chaînes à migrer.
- [ ] **Step 2:** Migrer jusqu'à ce que ce test passe.
- [ ] **Step 3:** `cargo test -p asciitect_app` (tests d'interface compris, libellés attendus inchangés), `cargo clippy --workspace --all-targets -- -D warnings`, clippy wasm : PASS.
- [ ] **Step 4:** Commit `refactor(text): <domaine> reads its texts from the table`.

| Tâche | Domaine | Fichiers (`crates/asciitect_app/src/`) |
|---|---|---|
| 3 | `FontsText` | `fonts.rs`, `glyphs.rs`, `glyph_editor.rs`, `test_fonts.rs` si signalé |
| 4 | `FileText` | `exchange.rs`, `files.rs`, `browser.rs`, `browser/*`, `web_browser.rs`, `web_keys.rs`, `startup.rs`, `main.rs`, `app.rs`, `app/*`, `lib.rs`, `failure.rs`, `work.rs`, `recovery.rs`, `recovery/worker.rs`, `preferences.rs`, `disk_stamp.rs` |
| 5 | `DialogText`, `ShortcutText` | `dialogs.rs`, `dialogs/*`, `shortcuts.rs`, `bars.rs`, `layout.rs`, `editor.rs`, `icon.rs`, `icons.rs`, `widgets.rs` |
| 6 | `TimelineText`, `ToolText` | `animation.rs`, `animation/*`, `colors.rs`, `picker.rs`, `tool_options.rs`, `tools.rs`, `resize.rs`, `canvas.rs`, `canvas_overlay.rs`, `canvas_overlay/*`, `mirror_axis.rs`, `reference.rs`, `reference_panel.rs`, `view.rs`, `frame.rs`, `refusals.rs`, `theme.rs` |
| 7 | `WorkshopText` | `workshop/*` |

Pour le point 3 du Review Focus (pluriels), la tâche qui rencontre un texte choisi par condition
ajoute un test dans `asciitect_text` qui couvre les deux formes. Pour le point 1 (formats), un test
par texte formaté non trivial (décimales, unités).

### Task 8: Fin du lot

**Files:**
- Modify: `crates/asciitect_app/tests/raw_text.rs` (supprimer `PENDING` : plus aucun fichier en attente), `CLAUDE.md`, `docs/superpowers/plans/2026-10-22-feuille-de-route-reprises.md` (section État), ce plan (section État).

- [x] **Step 1:** Supprimer `PENDING` ; `no_raw_text_outside_pending_files` devient `no_raw_text_in_the_app` : PASS.
- [x] **Step 2: Contrôle d'identité (aide à la relecture, pas un test permanent)** : extraire les chaînes à lettres de `crates/asciitect_app/src` (hors tests) sur `main` `abee33b`, et vérifier que chacune se retrouve à l'identique soit dans `crates/asciitect_text/src/en/` (aux variables `{…}` près), soit encore dans l'application avec `text-ok`. Lister les écarts dans la section État et les justifier ou les corriger.
- [x] **Step 3:** Ajouter dans `CLAUDE.md`, section « Règle permanente », une règle courte : tout texte visible passe par `asciitect_text` ; une chaîne non affichée porte `text-ok` ; contrôle : `tests/raw_text.rs`.
- [x] **Step 4:** `verify.ps1` : PASS. Noter le nombre de tests dans les sections État.
- [x] **Step 5:** Commit `docs: R0 done, the rule of the text keys`.

## État

- 2026-10-22 : plan écrit.
- 2026-10-22 : lot fait, branche `reprises-ascii-motion`, commits de `cbc9819` à la fin du lot (pas encore fusionné dans `main`). Plus aucun fichier en attente : `PENDING` est supprimé, le test s'appelle `no_raw_text_in_the_app`. Règle ajoutée dans `CLAUDE.md`.
- Contrôle d'identité (script jetable, non gardé) : 839 chaînes à lettres de `crates/asciitect_app/src` sur `abee33b` (hors tests et attributs), toutes retrouvées dans `crates/asciitect_text/src/en/` ou encore dans l'application, sauf 4 écarts, tous justifiés, aucune dérive :
  - `animation/transport.rs` : « 1000 fps » et « 0.0123 fps » (textes de mesure) sont maintenant construits par `Fps { text }` (`"{text} fps"`) à partir de « 1000 » et « 0.0123 » : même rendu.
  - `workshop/shade_panel.rs` : « “#65535” on #ffffff » et « ink #ffffff · 4294967295 cells » sont maintenant les gabarits `ShadeOn` et `ShadeInk` remplis avec les valeurs les plus larges : même rendu.
  - Limite du contrôle : il compare des morceaux de texte, pas l'écran ; les tests d'interface, inchangés, couvrent le reste.
- `verify.ps1` : PASS (ALL CHECKS PASSED, banc navigateur passé, Linux non lancé). 2253 tests Rust passés (somme des lignes « test result »).
- Décisions prises seul : `Display` d'une phrase utilise la langue courante (la ligne de commande n'appelle jamais `set_lang`, donc reste en anglais) ; `.to_string()` aux points d'appel est accepté (egui garde une `String` de toute façon) ; `BarText` est un troisième domaine (barres, disposition, éditeur) ; une même phrase anglaise peut exister dans deux clés quand le rôle diffère (nom d'action et mot d'outil, titre et option), car une traduction peut demander des mots ou des longueurs différents ; `test_fonts.rs` n'a rien à faire (la règle du scanner l'emporte).
- Mineurs reportés : les tests d'erreur vérifient la table, pas que chaque type passe la bonne constante ; `FontsText::Name` double « Name » de `dialogs.rs` (à ranger dans `CommonText`) et les clés jumelles « px » (`Pixels`, `PixelsSuffix`) à lier par un commentaire ; une quarantaine de marques `text-ok` en fin de ligne dans `preferences.rs` et `recovery.rs`, une dizaine dans `icon.rs`, une cinquantaine dans `memory.rs` (des constantes nommées seraient plus propres) ; le scanner exempte aussi la ligne suivant un commentaire `text-ok` (testé) ; nom `BarText` un peu lâche ; `Action::label` alloue à chaque image ; plusieurs tests d'interface trouvent leurs widgets par clé et non par texte anglais brut ; `DurationSuffix` et `LongestDuration` sont deux sources ; la clé `EditBanner` ne sert qu'aux tests ; `named()` refait neuf chaînes par image.
- Correctifs de la relecture finale (2026-10-22), branche `reprises-ascii-motion`, `verify.ps1` : ALL CHECKS PASSED, 2256 tests Rust passés (2253 avant, plus les tests de variantes d'erreur, de portée de `text-ok`, d'accolades et de `concat!`) :
  - Messages de lecture de fichier : chacun est maintenant une variante d'`ErrorText` qui porte ses valeurs (`FormatLine` porte une clé, plus un texte ; lignes de fichier, lecture d'image, image de référence, défauts GIF en énumération fermée `GifDefect`) ; `FormatError.message` et `ImageError::Unreadable` portent une clé. Seuls les mots d'une bibliothèque tierce (`png`, `gif`) restent tels quels (`ReadCodec`, `ReferenceDamaged`). Texte identique au caractère près (tests de `asciitect_text` et d'`asciitect_io` inchangés dans leurs attentes).
  - `concat!` n'est plus exempté du scanner : `startup.rs` (`--version`, ligne de commande) porte `text-ok` ; la ligne de `dialogs.rs` est dans un module de test.
  - `text-ok` ne compte plus que dans le commentaire `//` qui termine la ligne (ou une ligne de commentaire seule juste au-dessus) : plus dans un littéral ni dans un commentaire de bloc.
  - `{{` et `}}` sont des accolades à afficher, et une `{` sans placeholder ne cache plus les lettres qui suivent.
  - `FileTooLarge` porte la clé du nom (`Box<FileText>`), `Fps` porte la valeur et les décimales (la table coupe le zéro final), `LockSection` porte la clé de la section.
  - Commentaire en double de `lang()` : un seul reste. `set_lang` dit que les tests ne l'appellent pas (ils utilisent `in_lang`).
  - Cases de la Task 8 cochées ; `CLAUDE.md` dit où vivent les domaines (`crates/asciitect_text/src/keys/`).
