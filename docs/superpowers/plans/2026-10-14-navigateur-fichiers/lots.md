# Les neuf lots du plan 3 (sonde 5)

Base : `main` au commit `d149fff` (596 tests). Arbre final : `1c994fb2650575e39935296b19d4652643d9975c`
(celui qui a passé `verify.ps1` : voir `verify-dev.txt`, et le même arbre est obtenu en posant les neuf
correctifs sur une copie neuve : voir `apply-fresh.log`).

Les correctifs sont dans `lots/lot-N.patch`, faits par `git diff <lot N-1> <lot N>` sur de vrais commits
successifs, après `cargo fmt --all`. `keep.diff` est le diff complet `main` → lot 9.

Commande de pose, depuis la racine d'une copie de `main` : `git apply docs/…/lots/lot-N.patch` (dans l'ordre).
Les quatre contrôles communs de chaque lot (tous passés, observés sur la copie neuve, `apply-fresh.log`) :

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets --locked -- -D warnings`
3. `cargo clippy --locked --target wasm32-unknown-unknown -p asciitect_app -- -D warnings`
4. `cargo test --workspace --locked`

Les commandes ci-dessous sont celles de `cargo` à lancer par la forme `cmd /c "powershell … . .\scripts\toolchain.ps1; cargo …"`.

| Lot | Titre | Total des tests après le lot |
|---|---|---|
| 1 | Sans disque : octets du projet et du PNG, attente des préférences | 607 |
| 2 | L'interface « ce que le navigateur sait faire », préférences et avertissement | 615 |
| 3 | Ouvrir par le sélecteur du navigateur | 623 |
| 4 | Enregistrer par téléchargement, fenêtre « Save drawing » | 634 |
| 5 | Exporter PNG, GIF et texte par téléchargement | 639 |
| 6 | Polices par le navigateur | 650 |
| 7 | Raccourcis annoncés et barre | 659 |
| 8 | La couche mince `web_browser` et son branchement | 659 |
| 9 | `asciitect-cli` : `export-gif`, `export-text`, `import-font` | 665 |

**Pourquoi cet ordre** : chaque lot ne dépend que des précédents et laisse l'arbre compilable et vert.
Le type des préférences (lot 1) est regroupé avec les fonctions sans disque : ce sont les deux
refontes sans changement de comportement du bureau, relues ensemble. L'interface et son faux
navigateur (lot 2) viennent avant tout enchaînement : ouvrir, enregistrer, exporter, polices
n'ont besoin que d'elle. Les raccourcis (lot 7) sont après les polices parce que l'aide F1 et la
barre n'ont de sens que quand les quatre boutons font quelque chose. La couche web (lot 8) est
après tout ce qu'elle sert, et c'est le seul lot à toucher `Cargo.toml`, `Cargo.lock`, `main.rs`
et le banc Edge. La commande du CLI (lot 9) est indépendante du reste et n'a été mise à la fin que
pour que le banc futur la trouve : elle pourrait passer en premier.

---

## Lot 1 — Sans disque

Fichiers : `crates/asciitect_app/src/exchange.rs` (nouveau), `files.rs`, `layout.rs`, `lib.rs`,
`preferences.rs`, `app.rs`.

Livre (publics) :

- `exchange::{PROJECT_EXTENSION, PNG_EXTENSION, TEXT_EXTENSION}` (déplacés ; `files::` les ré-exporte) ;
- `Editor::from_text(name: &str, text: &str) -> Result<Editor, String>` (le nom commence le message d'erreur) ;
- `Editor::from_bytes(name: &str, bytes: &[u8]) -> Result<Editor, String>` (mêmes mots que la lecture du bureau pour un fichier qui n'est pas du texte) ;
- `Editor::project_text(&mut self) -> String` ; `Editor::png_bytes(&self, scale: u32) -> Result<Vec<u8>, String>` ;
- `preferences::{SETTLE_SECONDS, PreferencesStore (read/write), FileStore, Keeper (new, seen, note)}`,
  `layout::DEFAULT_TIMELINE_HEIGHT` (la constante change de maison : `preferences` la ré-exporte) ;
- `Preferences::default()` lit les valeurs d'export de `ExportSettings::default()`.

Le bureau : `Editor::open`, `save`, `export_png` passent par ces fonctions ; `App::with_preferences(prefs, file)`
garde sa signature ; `App` ne porte plus que `keeper: Keeper` (plus `prefs`, `prefs_file`, `prefs_changed_at`).
Cycle `layout` ↔ `preferences` : `layout` n'importe plus `preferences` (`grep preferences layout.rs` : rien).

Tests (nouveaux : 11) — `cargo test -p asciitect_app --locked --lib exchange::` (4) et `--lib preferences::` (7 nouveaux) :
projet lu/écrit, message nommé, octets non texte (même message que `Editor::open`), PNG ; attente comptée depuis le
dernier changement, écriture à la fermeture, écriture refusée retentée au changement suivant seulement, sans magasin,
valeurs d'export par défaut = celles du dialogue + texte du fichier des valeurs par défaut figé, magasin fichier.

Total : **607**. Tests d'abord : sans objet (tests dans les fichiers de code).

## Lot 2 — L'interface et le faux navigateur

Fichiers : `src/browser.rs` (nouveau), `app.rs`, `lib.rs`, `tests/common/{mod.rs,fake_browser.rs}`, `tests/web_session.rs`.

Livre :

- `browser::{MAX_FILE_BYTES (64 Mio), FileKind (Project), PickedFile{name,bytes}, Arrival{File,TooLarge{name,size},Unreadable{name,reason}}, Browser, BrowserStore(pub Rc<dyn Browser>)}` ;
- le trait : `request_file(&self, kind, limit)`, `take_arrival(&self) -> Option<Arrival>`, `download(&self, name, bytes)`, `read_preferences(&self) -> Option<String>`, `write_preferences(&self, text) -> bool`, `warn_before_leaving(&self, warn: bool)` ;
- `App::with_browser(self, Rc<dyn Browser>) -> Self` : relit les préférences (sans fenêtre ni dossier), écrit le même texte que le bureau, lève/baisse le drapeau.

Tests : `--lib browser::` (2), `--test web_session` (6). Total : **615**.
Tests d'abord : `git apply --include=crates/asciitect_app/tests/web_session.rs --include=crates/asciitect_app/tests/common/fake_browser.rs --include=crates/asciitect_app/tests/common/mod.rs lots/lot-2.patch` puis `cargo test -p asciitect_app --locked --test web_session`. Observé : voir `apply-fresh.log` (erreur de compilation : `unresolved import asciitect_app::browser`).

## Lot 3 — Ouvrir

Fichiers : `src/app/online.rs` (nouveau), `app.rs`, `browser.rs`, `tests/web_open.rs`.
Livre : `FileKind::noun`, `App::open` (dispatcheur : navigateur ou sélecteur du bureau), `App::receive` (chaque image), `open_picked`. Messages : `{nom}: Project file exceeds the 64 MiB limit.` ; `{nom}: {raison}` pour un fichier que le navigateur n'a pas pu lire ; fichier non reconnu : les mots du bureau.
Tests : `--test web_open` (8). Total : **623**.
Tests d'abord : `--include=crates/asciitect_app/tests/web_open.rs`. Observé : voir `apply-fresh.log`.

## Lot 4 — Enregistrer

Fichiers : `app.rs`, `app/online.rs`, `dialogs.rs`, `exchange.rs`, `tests/web_save.rs`.
Livre : `Dialog::SaveDrawing{name, then, fresh}` + `Dialog::save_drawing(name, then)`, `Answer::Download{name, then}`, `exchange::{file_name_problem, file_name}`, `Editor::mark_saved_as(&str)`, `App::begin_save(choose, then)` (dispatcheur).
Tests : `--test web_save` (9) et `--lib exchange::` (+2). Total : **634**.
Tests d'abord : `--include=crates/asciitect_app/tests/web_save.rs`.

## Lot 5 — Exporter

Fichiers : `app.rs`, `app/online.rs`, `dialogs.rs`, `dialogs/gif_export.rs`, `dialogs/text_export.rs`, `exchange.rs`, `tests/web_export.rs`.
Livre : `Dialog::set_saves_files(&mut self, bool)` (le dialogue ne devine plus par `cfg!` : c'est la fenêtre qui le dit), `exchange::GIF_EXTENSION`, `App::export(Output)` (dispatcheur).
Tests : `--test web_export` (5). Total : **639**.
Tests d'abord : `--include=crates/asciitect_app/tests/web_export.rs`.

## Lot 6 — Polices

Fichiers : `app.rs`, `app/online.rs`, `browser.rs`, `exchange.rs`, `fonts.rs`, `tests/web_fonts.rs`.
Livre : `FileKind::{Font, OutlineFont}`, `FontPanel::set_browser(bool)`, `FontPanel::accept(label, bytes, outline) -> Result<(), String>` (partagé avec `load` du bureau), `exchange::FONT_EXTENSION`.
Tests : `--test web_fonts` (8), `--lib fonts::` (+3). Total : **650**.
Tests d'abord : `--include=crates/asciitect_app/tests/web_fonts.rs`.

## Lot 7 — Raccourcis et barre

Fichiers : `shortcuts.rs`, `bars.rs`, `dialogs.rs`, `app.rs`, `tests/web_shortcuts.rs`.
Livre : `shortcuts::Keyboard{browser, mac}` (`DESKTOP`, `BROWSER`, `of(ctx)`, `publish(ctx, bool)`, `offers`, `actions`, `binding`, `describe`, `tip`, `resolve`) ; `belongs_to_page` lit la table de la page ; `bars` : les quatre boutons de fichier sans `cfg`.
**Un test existant change** : `the_page_keeps_its_shortcuts_from_the_browser` affirmait que la page prend Ctrl+Maj+S ; il affirme maintenant que le navigateur le garde (et Ctrl+N), comme la spec le demande.
Tests : `--test web_shortcuts` (5), `--lib shortcuts::` (+4). Total : **659**.
Tests d'abord : `--include=crates/asciitect_app/tests/web_shortcuts.rs`.

## Lot 8 — La couche web

Fichiers : `Cargo.toml` (app), `Cargo.lock` (une ligne : `js-sys` dans les dépendances de `asciitect_app`, aucun paquet nouveau),
`src/web_browser.rs` (nouveau, cible web seulement), `lib.rs`, `main.rs` (branchement), `packaging/web-bench/bench.mjs` (une étape).
Livre : `web_browser::WebBrowser::new(ctx: egui::Context) -> Result<Self, JsValue>`, qui implémente `Browser`.
Aucun test automatique ne l'atteint : clippy `wasm32`, la fabrication, le banc existant, et les constats Edge de `probe5.mjs`.
**Le banc existant a dû changer d'une étape** : voir `NOTES5.md` (« Surprises »).
Total : **659** (inchangé). Tests d'abord : sans objet.

## Lot 9 — CLI

Fichiers : `crates/asciitect_cli/src/main.rs`, `tests/cli.rs`.
Livre : `export-gif <f> <out> [--scale N] [--loop on|off]`, `export-text <f> <out> [--frame N]`, `import-font <ttf|otf> <out> [--cell-w N] [--cell-h N] [--size PX] [--threshold N]` ; `render` passe sur la même lecture d'options (mêmes messages et même ordre d'erreurs).
Tests : `cargo test -p asciitect_cli --locked` (13 dont 6 nouveaux). Total : **665**.
Tests d'abord : `git apply --include=crates/asciitect_cli/tests/cli.rs lots/lot-9.patch` puis `cargo test -p asciitect_cli --locked`.

---

## Les tests d'abord, observés (copie neuve de `main`, avant le code de chaque lot)

Chaque ligne : on est sur l'arbre du lot précédent, on pose **seulement** les fichiers de test du lot
(`git apply --include=<fichier> … lots/lot-N.patch`), on lance la commande, on défait
(`git apply -R --include=…`), puis on pose le correctif entier. Sorties brutes : `apply-fresh.log`.

| Lot | Fichiers posés seuls | Commande | Observé |
|---|---|---|---|
| 1 | sans objet (tests dans le code) | | |
| 2 | `tests/web_session.rs`, `tests/common/fake_browser.rs`, `tests/common/mod.rs` | `cargo test -p asciitect_app --locked --test web_session` | **ne compile pas** : `unresolved import asciitect_app::browser` |
| 3 | `tests/web_open.rs` | `cargo test -p asciitect_app --locked --test web_open` | 8 tests : **6 échouent**, 2 réussissent sans le code (`a_file_nobody_asked_for_is_not_opened`, `a_modified_drawing_asks_before_the_chooser_and_cancelling_keeps_it` : elles gardent un négatif ; la première échoue si la fenêtre démarre en croyant qu'un projet a été demandé : M5 de `mutations.md`) |
| 4 | `tests/web_save.rs` | `cargo test -p asciitect_app --locked --test web_save` | **ne compile pas** : trois fois `no variant named SaveDrawing found for enum Dialog` |
| 5 | `tests/web_export.rs` | `cargo test -p asciitect_app --locked --test web_export` | 5 tests : **5 échouent** |
| 6 | `tests/web_fonts.rs` | `cargo test -p asciitect_app --locked --test web_fonts` | **ne compile pas** : `no variant … Font` et `OutlineFont` pour `FileKind` |
| 7 | `tests/web_shortcuts.rs` | `cargo test -p asciitect_app --locked --test web_shortcuts` | 5 tests : **4 échouent**, 1 réussit sans le code (`the_save_as_action_in_a_page_is_the_same_window_as_save` : la fenêtre existe depuis le lot 4) |
| 8 | sans objet (aucun test automatique) | | |
| 9 | `crates/asciitect_cli/tests/cli.rs` | `cargo test -p asciitect_cli --locked` | 13 tests : **6 nouveaux échouent** (`error: usage:`), les 7 anciens passent |

**Précaution de la mesure, lots 3 à 6** : sur le code d'avant, Ouvrir, Enregistrer, Exporter et les boutons de
police passent encore par le sélecteur du bureau (`rfd`) ; lancés tels quels, les tests ouvrent une vraie fenêtre
« Ouvrir » de Windows et attendent quelqu'un (c'est arrivé à la première tentative du lot 3 : le test est resté bloqué
jusqu'à ce que je le tue). La mesure ci-dessus a donc été faite avec un changement **provisoire**, hors de tous
les correctifs (`neutralize.py` : le sélecteur par défaut répond « annulé » à tout), défait par `git checkout`
avant la pose du lot. Le correctif du lot, lui, est posé sur l'arbre propre.
