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

- [ ] **Step 1:** Supprimer `PENDING` ; `no_raw_text_outside_pending_files` devient `no_raw_text_in_the_app` : PASS.
- [ ] **Step 2: Contrôle d'identité (aide à la relecture, pas un test permanent)** : extraire les chaînes à lettres de `crates/asciitect_app/src` (hors tests) sur `main` `abee33b`, et vérifier que chacune se retrouve à l'identique soit dans `crates/asciitect_text/src/en/` (aux variables `{…}` près), soit encore dans l'application avec `text-ok`. Lister les écarts dans la section État et les justifier ou les corriger.
- [ ] **Step 3:** Ajouter dans `CLAUDE.md`, section « Règle permanente », une règle courte : tout texte visible passe par `asciitect_text` ; une chaîne non affichée porte `text-ok` ; contrôle : `tests/raw_text.rs`.
- [ ] **Step 4:** `verify.ps1` : PASS. Noter le nombre de tests dans les sections État.
- [ ] **Step 5:** Commit `docs: R0 done, the rule of the text keys`.

## État

- 2026-10-22 : plan écrit.
