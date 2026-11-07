# Traduction Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Asciitect speaks English and French (app, web, installer), picks the language at install or from the system, and changes it live in a new Settings panel.

**Architecture:** `asciitect_text` gains `Lang::Fr` and a `fr/` table mirroring `en/` domain by domain; a source-level parity test keeps both tables aligned. The app resolves the language at start (preferences, installer hint, system, English) and stores it in the preferences; a gear button opens a Settings panel that switches it live. A French screen check at 880 × 560 proves no French text is cut where English is not.

**Tech Stack:** Rust, egui/eframe 0.36, egui_kittest, wasm-bindgen/web-sys, Inno Setup 6, PowerShell (`verify.ps1`).

**Spec:** `docs/superpowers/specs/2026-11-07-traduction-design.md`

## Global Constraints

- Languages: `en`, `fr` only. Any locale code starting with `fr` gives French; anything else English.
- Order at start: stored preference, installer hint, system language, English. The resolved language is stored at once.
- Language names shown as « English », « Français » whatever the current language (not keys; `text-ok`).
- Live switch, no restart, not in undo.
- No visible text in code (`raw_text.rs`), no long dash (`check-dashes.ps1`), English is the length standard, never a cut text.
- One layout for both languages; an overflow widens the zone for both.
- File format unchanged. Default layer and group names take the language at creation.
- `asciitect_cli` stays English.
- No new crate in the dependency tree; `windows-sys` (already in `Cargo.lock`) may become a direct Windows-only dependency of `asciitect_app`.
- Version 0.1.13, changelog entry en + fr.

## Review Focus

1. A text produced on a worker thread (export, conversion, file load) must be in the chosen language: the current language is a process value; only tests override it per thread.
2. A preferences file written by a future version with an unknown language code opens in English and keeps the line.
3. A French text with a value (`{count}`, `{name}`) shows the same values as English (parity test, Task 1).
4. Switching language while a panel, tooltip or modal is open redraws it in the new language at the next frame, with no stale cached text (Task 6 test).
5. The web page shell (`index.html`) and the app inside it agree on the language when the person chose one in Settings, not only the browser default (Task 8 bench).

---

### Task 1: `Lang::Fr`, the French table scaffold and the parity test

**Files:**
- Modify: `crates/asciitect_text/src/lib.rs`, every `crates/asciitect_text/src/keys/*.rs` (`in_lang` gains `Lang::Fr => fr::<domain>(self)`)
- Create: `crates/asciitect_text/src/fr/mod.rs` and one `fr/<domain>.rs` per `en/<domain>.rs`
- Create: `crates/asciitect_text/tests/parity.rs`

**Interfaces:**
- Produces:
  - `pub enum Lang { En, Fr }`, `Lang::ALL: [Lang; 2]`, `Lang::code(self) -> &'static str` (`"en"`, `"fr"`), `Lang::from_code(&str) -> Option<Lang>` (exact code), `Lang::from_locale(&str) -> Lang` (prefix `fr`, case-insensitive, else `En`), `Lang::native_name(self) -> &'static str`.
  - `set_lang(Lang)` stays process-wide (atomic). New `pub fn with_lang<R>(lang: Lang, f: impl FnOnce() -> R) -> R`: a thread-local override for tests, restored on exit (also on panic, through a guard). `lang()` reads the override first, then the atomic.

- [ ] **Step 1: tests in `lib.rs`**: `from_locale("fr-CA") == Fr`, `from_locale("FR") == Fr`, `from_locale("en-US") == En`, `from_locale("") == En`, `from_code("de") == None`, `with_lang(Fr, || lang()) == Fr` and `lang() == En` afterwards, and a `std::thread::spawn` inside `with_lang` sees `En` (override is per thread).
- [ ] **Step 2: parity test `tests/parity.rs`** reading `src/en/*.rs` and `src/fr/*.rs` as text. For each domain file: split the top-level `match` into arms (an arm starts at the indentation of the first `Prefix::Variant` line after `match`, alternatives joined by `|`). Assert for each variant: present in both files; same bound field names; no `..` in a pattern; the set of `{ident}` / `{ident:…}` placeholders equal; and the French arm's string literals differ from the English ones unless `(domain, variant)` is in a declared `SAME_IN_BOTH` list with a reason comment. Run: `cargo test -p asciitect_text --test parity`. Expected first: FAIL (no `fr/`).
- [ ] **Step 3: scaffold**: `fr/<domain>.rs` copies each `en/<domain>.rs` (module doc in French-table wording) so it compiles; wire `Lang::Fr` in every `keys/*.rs`. Parity fails only on "identical to English": expected until Task 3.
- [ ] **Step 4:** `cargo test -p asciitect_text --lib` PASS; commit `feat(text): a French table beside the English one`.

### Task 2: Glossary

**Files:** Create `docs/traduction/glossaire.md`.

- [ ] One table: English term, French term, note. Covers every tool name, panel and tab name, the timeline vocabulary (frame, keyframe, onion skin, layer, group, effect), the font vocabulary (glyph, cell, swatch, palette), the conversion workshop, and the terms kept in English (GIF, PNG, FIGlet, Bayer, ANSI). Buttons in the infinitive (« Enregistrer »), messages use « vous ». Commit `docs: translation glossary`.

### Task 3: The French table

**Files:** Modify every `crates/asciitect_text/src/fr/<domain>.rs`; extend `SAME_IN_BOTH` in `tests/parity.rs` only for real equalities (« OK », « × », « Animation », « Position », « Rotation », « Opacité » is not equal…).

- [ ] Translate domain by domain following the glossary (independent files: can run in parallel). Meaning over words, shorter word first, plurals matched to the numbers as in English, no long dash.
- [ ] Run `cargo test -p asciitect_text` (parity PASS) and `scripts/check-dashes.ps1`. Commit per group of domains `feat(text): French texts of <domains>`.

### Task 4: Default names in the language of creation

**Files:** `crates/asciitect_text/src/keys/layer.rs` (+ `en/`, `fr/`), `crates/asciitect_core/src/document.rs:352`, `crates/asciitect_core/src/session/animation.rs:200`, `crates/asciitect_core/src/session/groups.rs:33`.

**Interfaces:** Produces `LayerText::DefaultLayer { n: usize }` (« Layer 1 » / « Calque 1 ») and `LayerText::DefaultGroup { n: usize }` (« Group 4 » / « Groupe 4 »).

- [ ] Test in `session/groups.rs`: `with_lang(Lang::Fr, ||` a new document and a new group are named « Calque 1 » and « Groupe N »`)`; existing English tests unchanged. Implement through `.show()`. Commit `feat(core): default names in the language of creation`.

### Task 5: Language at start and in the preferences

**Files:** `crates/asciitect_app/src/preferences.rs`, create `crates/asciitect_app/src/language.rs`, `crates/asciitect_app/src/main.rs`, `crates/asciitect_app/src/app.rs` (web start), `crates/asciitect_app/Cargo.toml` (Windows-only `windows-sys`, feature `Win32_Globalization`).

**Interfaces:**
- Produces: `Preferences::language: Option<Lang>`, written as `language <code>`; an unknown code reads as `None` but `to_text` writes back the raw unknown line (field `language_raw: Option<String>` kept private for that).
- `language::resolve(stored: Option<Lang>, installer: Option<Lang>, system: Option<String>) -> Lang` (pure).
- `language::system() -> Option<String>`: Windows `GetUserDefaultLocaleName`; Linux `LC_ALL`, `LC_MESSAGES`, `LANG` (first non-empty, not `C`/`POSIX`); wasm `navigator.languages[0]` then `navigator.language`.
- `language::installer_hint() -> Option<Lang>`: Windows only, reads `language.txt` beside the executable (`std::env::current_exe()`), trims, `Lang::from_code`.

- [ ] Tests: `resolve` order (four cases), unknown code round-trip keeps the line, `language fr` round-trip.
- [ ] Wire: `main.rs::run` and the web start resolve, call `set_lang`, and store the resolved language into the preferences if it was `None`. Commit `feat(app): the language comes from the settings, the installer or the system`.

### Task 6: Settings panel

**Files:** create `crates/asciitect_app/src/settings.rs`; `crates/asciitect_app/src/bars.rs` (gear button after the existing toggles), `crates/asciitect_app/src/icons.rs` (gear icon), keys in `crates/asciitect_text/src/keys/dialogs.rs` (`Settings`, `SettingsTip`, `Language`) with en and fr; test `crates/asciitect_app/tests/ui/settings.rs` (+ `main.rs` mod line).

**Interfaces:** `App` gains `settings_open: bool`; picking a language calls `asciitect_text::set_lang`, sets `prefs.language`, saves the preferences like other preference changes, and requests a repaint.

- [ ] Tests (run under `with_lang(Lang::En, …)` and restored): the gear opens a panel titled « Settings »; picking « Français » makes the bar's `Grid` read « Grille » at the next frame and the stored preference text holds `language fr`; Échap closes it; opening the panel and hovering the gear move nothing (`change_moves` / `assert_still` from `steady.rs`). The test must reset with `set_lang(Lang::En)` because the switch is process-wide: put these tests in their own test binary `tests/settings.rs` (single test function running the steps in order) so they cannot race the other UI tests.
- [ ] Commit `feat(app): a Settings panel with the language`.

### Task 7: French at the smallest window

**Files:** create `crates/asciitect_app/tests/ui/french.rs` (+ mod line); fixes wherever it fails (shorter French word first, else widen the zone for both languages).

- [ ] Helper `cut_texts(window) -> Vec<(usize, String)>`: for every accesskit node with a label and a non-empty rect, lay the label out in the button font wrapped at the node's width; report the node when the laid-out height exceeds the rect's height + 1 or a single word is wider than the rect.
- [ ] Test `no_french_text_is_cut_where_english_is_not`: for each screen (bar and tool column, each tool's options, Typographer, Animation with Layer and Effects tabs, timeline, fonts panel, conversion workshop, shortcuts dialog, Settings), build it at 880 × 560 under `with_lang(En)` then `with_lang(Fr)`; assert the French cut list ⊆ the English cut list (by node index and role). Fix every failure. Commit `test(app): French fits the smallest window` and the fixes.

### Task 8: Installer and web page

**Files:** `packaging/asciitect.iss`, `packaging/test-installer.ps1`, `packaging/web/index.html`, `packaging/web-bench/bench.mjs`.

- [ ] Installer: `[Languages]` adds `french` (`compiler:Languages\French.isl`), `ShowLanguageDialog=yes`, `LanguageDetectionMethod=uilanguage`; `[CustomMessages]` for « Launch Asciitect », « Asciitect drawing » and the uninstall message, in both languages, no long dash; `[INI]` or `[Code]` writes `{app}\language.txt` with `en` or `fr` (`ActiveLanguage`), removed at uninstall. `test-installer.ps1`: a silent install with `/LANG=french` leaves `language.txt` = `fr`.
- [ ] Web page: before choosing from `navigator.language`, read the language from the stored preferences (`localStorage`, same key as `web_browser.rs::PREFERENCES_KEY`, line `language <code>`). Bench: a stored `language fr` shows French page texts under an English browser.
- [ ] Commit `feat(packaging): the installer and the web page in French`.

### Task 9: Release and verification

- [ ] `Cargo.toml` 0.1.13, `changelog.json` entry (en, fr), `node scripts/changelog.mjs write`.
- [ ] `./verify.ps1` PASS (wasm size under 12 MiB noted). Write the « État » section of this plan with decisions, the list to check by eye in French, and update the roadmap's État. Merge into `main` fast-forward, run `verify.ps1` there.

## État

2026-11-07 : lot fait sur la branche `traduction`, exécuté par Claude (la table française par
quatre agents en parallèle sur le glossaire), relu (aucun défaut confirmé), version 0.1.13,
`verify.ps1` PASS (3 119 tests, banc Edge compris), wasm 9 327 271 octets (marge 3 255 641 sous
12 Mio), fusionné dans `main` en avance rapide, pas poussé. En passant : le banc Edge relit
désormais le fichier de port d'Edge tant qu'il est en cours d'écriture (course préexistante,
« EBUSY »), et le scénario « a text pasted from elsewhere » reste instable sous forte charge
(5 sur 5 seul, 1 échec en suite complète).

Fait : `Lang::Fr` et `with_lang` (langue propre au fil, pour les tests) ; table française
complète, glossaire `docs/traduction/glossaire.md` ; test de parité lu dans les sources (mêmes
clés, mêmes valeurs affichées, un texte français par clé sauf une liste de mots identiques
justifiés) ; langue au lancement (préférences, puis `language.txt` de l'installeur, puis système,
puis anglais), enregistrée au premier lancement ; panneau Settings (roue dentée à la place du
bouton clavier, décision de Mickaël A1 ; le panneau mène aux raccourcis ; langue appliquée tout
de suite) ; noms « Calque 1 », « Groupe 2 » dans la langue
de création ; test « aucun texte français coupé » à 880 × 560 sur 24 écrans (textes peints
mesurés : coupé par « … », débordant du widget ou du panneau, ou passé à la ligne), qui a fait
raccourcir un libellé ; installeur bilingue (dialogue de langue, `language.txt`, messages
traduits, testé dans les deux langues) ; page web qui lit la langue enregistrée et suit un
changement fait dans Settings (banc Edge).

Décisions prises seul, à revoir si besoin :
- Séparateur des milliers en français : espace insécable (« 52 428 800 ») ; le point décimal
  reste (« 12.5 i/s »), comme la spec le dit. Annuler : `grouped` de `fr/errors.rs`.
- « fps » devient « i/s » ; « Shade » devient « nuance », « Ink » « encre », onglets de glyphes
  « Traits », « Formes », polices « Fournies ».
- Bouton « Discard changes » : « Ne pas enregistrer » (tournure habituelle en français).
- Les mots-clés du format de fichier restent en anglais dans les messages d'erreur (ce sont des
  mots écrits tels quels dans le fichier).
- Settings est une action (sans raccourci) listée avec les raccourcis, nommée « Réglages ».
- Les tests qui lancent le vrai programme (plantage) lui donnent des préférences en anglais : il
  parle sinon la langue de Windows.

À regarder à l'œil en français (réglage Settings, ou Windows en français) : la barre du haut et
la roue dentée ; les options de chaque outil ; Typographer et Animation (onglets Layer et
Effects) ; la timeline et son menu de bloc ; le panneau des polices ; l'atelier de conversion ;
les fenêtres d'export, de nouveau dessin, de raccourcis ; les messages d'erreur d'un fichier
abîmé ; l'installeur en français (dialogue de langue, page de fin, message de désinstallation) ;
la version web avec un navigateur en français.
