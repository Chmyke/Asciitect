# Installateur Windows — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** un fichier `Asciitect-Setup-<version>.exe` fabriqué par commande, qui installe
Asciitect sans droits d'administrateur, fait s'ouvrir les dessins `.asciitect` d'un
double-clic, et se désinstalle sans laisser de trace — le tout vérifié sans intervention
humaine.

**Architecture :** le seul changement du logiciel est l'ouverture du fichier tendu au
lancement : une fonction pure lit les arguments (`startup.rs`), `App::with_document` passe par
le même chemin que Fichier → Ouvrir, et une file d'attente d'un dialogue garantit qu'une
erreur de lancement ne masque pas la proposition de récupération. Le reste est de
l'outillage : identité Windows du programme dans `build.rs`, licence MIT, liste des crédits
fabriquée par `scripts/notices.ps1`, recette Inno Setup et ses deux commandes dans
`packaging/`, le tout rattaché à `verify.ps1`.

**Outils :** Rust 1.98, egui/eframe 0.36.2, egui_kittest 0.36.2, winresource 0.1 (déjà
dépendance de construction), Inno Setup 6 (déjà installé dans
`%LOCALAPPDATA%\Programs\Inno Setup 6`), Windows PowerShell 5.1. Aucune nouvelle dépendance.

**Spec :** `docs/superpowers/specs/2026-10-02-asciitect-design.md`, section « Détail du lot
5 a — installateur ». La lire avant de commencer une tâche.

**Branche :** `lot5-installateur`.

## Contraintes globales

- Aucune nouvelle dépendance, aucun changement des formats `.asciitect` et `.asciifont`.
- Tout doit compiler pour `wasm32-unknown-unknown` ; ce qui touche au disque ou aux arguments
  du lancement reste sous `#[cfg(not(target_arch = "wasm32"))]` côté `App` et `main.rs`.
- Interface et installateur en anglais ; documentation en français ; code et commentaires en
  anglais. Commenter comme le code voisin : une phrase de rôle par fonction publique.
- Les fichiers `.ps1` et `.iss` sont en **ASCII pur** (pas d'accent, pas de tiret long : un
  caractère hors ASCII s'écrit `[char]0xE9`). Ne jamais lire ni écrire un fichier source avec
  une cmdlet de texte (`Get-Content`, `Set-Content`) : passer par `[IO.File]` en UTF-8 sans
  BOM.
- L'identifiant d'application de l'installateur est `8E78C804-0DA3-4825-955A-31A31D18B12E`,
  fixé pour toujours. Le type de fichier s'appelle `Asciitect.Drawing`.
- La version vient du seul `Cargo.toml` du workspace (`0.1.0` aujourd'hui).
- Les commits n'ajoutent que des chemins nommés (`git add <fichiers>`), jamais `git add -A` :
  une autre session écrit dans `docs/maquettes/`, qui n'est pas suivi.
- `cargo` ne se lance jamais depuis Git Bash, et jamais directement depuis l'outil
  PowerShell. Toujours par cette forme, depuis l'outil PowerShell, à la racine du dépôt :

  ```powershell
  cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -Command "". .\scripts\toolchain.ps1; cargo test -p asciitect_app --locked startup"" > %TEMP%\asciitect-test.txt 2>&1"; Get-Content "$env:TEMP\asciitect-test.txt" -Tail 25
  ```

  Seule la partie `cargo …` change d'une étape à l'autre ; les étapes ci-dessous ne donnent
  que cette partie. Un script `.ps1` du dépôt se lance de la même façon, avec
  `-File <script>` à la place de `-Command …`. Avant chaque commit qui touche du Rust :
  `cargo fmt --all` puis
  `cargo clippy -p asciitect_app --all-targets --locked -- -D warnings`.

## Ce qui a été essayé en écrivant ce plan, et ce qui ne l'a pas été

- **Essayé pour de vrai** (2026-10-11) : `scripts/notices.ps1` tel qu'écrit en tâche 3
  (148 crates, fichier de 1,4 Mo, `-Check` passe sur un fichier frais et échoue sur un fichier
  retouché) ; la recette `.iss` de la tâche 4 **compile** avec Inno Setup et refuse l'absence
  de version.
- **Pas essayé** : l'installation, l'association, le lancement et la désinstallation
  (`packaging/test-installer.ps1`). Écrire ce test n'est pas le réussir : la tâche 4 le lance,
  et c'est lui qui tranche. Deux points à surveiller : l'ordre d'effacement des clés de
  registre vides à la désinstallation, et le titre de fenêtre lu par PowerShell.
- Le code Rust de la tâche 1 a été écrit en lisant `app.rs`, `files.rs`, `recovery.rs` et les
  tests voisins, pas compilé.

## Points de relecture

Entrées que la spec ne détaille pas et qui feraient mal à l'usage, de la plus probable à la
moins probable. Chacune a son test dans la tâche indiquée.

1. Un fichier qui n'est pas un projet tendu au lancement (une image glissée sur l'icône, un
   dossier) : dessin vide, erreur qui nomme le fichier, rien n'est marqué modifié, le dossier
   des dialogues ne bouge pas (tâche 1).
2. Un chemin avec espaces et accents : le dessin s'ouvre et le titre porte son nom exact
   (tâche 1 par l'interface, tâche 4 par le programme installé).
3. Un argument vide (`""`, raccourci retouché à la main) : comme sans argument (tâche 1).
4. Installer une seconde fois par-dessus la première : une seule association, la même
   commande, et la désinstallation ne laisse toujours rien (tâche 4).
5. Ouvrir un dessin par double-clic puis ne rien changer : aucune sauvegarde de secours n'est
   créée, donc rien n'est proposé au lancement suivant (tâche 1).

---

### Task 1: ouvrir le projet tendu au lancement

**Files:**
- Create: `crates/asciitect_app/src/startup.rs`
- Create: `crates/asciitect_app/tests/startup.rs`
- Modify: `crates/asciitect_app/src/lib.rs` (liste des modules)
- Modify: `crates/asciitect_app/src/app.rs` (champ `queued`, `fail`, `show`, `with_recovery`,
  `open`, nouveau `open_path`, nouveau `with_document`)
- Modify: `crates/asciitect_app/src/main.rs`

**Interfaces:**
- Consumes: `Editor::open(path: &Path) -> Result<Editor, String>` (`files.rs`),
  `Picker::remember_directory(&self, dir: &Path)` et `Picker::directory(&self) ->
  Option<PathBuf>`, `App::with_preferences`, `App::with_recovery(dir: PathBuf)`,
  `App::window_title(&self) -> &str`, `Dialog::{Error(String), Recover(Vec<PathBuf>)}`.
- Produces: `asciitect_app::startup::document(args: impl IntoIterator<Item = OsString>, cwd:
  &Path) -> Option<PathBuf>` ; `App::with_document(self, path: &Path) -> Self` (bureau
  seulement). La tâche 4 s'appuie sur le fait que `asciitect.exe <chemin>` affiche le titre
  `<nom> — Asciitect`.

- [ ] **Step 1: écrire les tests de la lecture des arguments**

Créer `crates/asciitect_app/src/startup.rs` avec les tests seulement et une fonction qui ne
fait rien encore :

```rust
//! What the command line asks of a launch: the project to open, if any.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// The project named after the program name: the first argument, made absolute from `cwd`.
/// Later arguments are ignored, and there are no options.
pub fn document(args: impl IntoIterator<Item = OsString>, cwd: &Path) -> Option<PathBuf> {
    let _ = (args.into_iter().next(), cwd);
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(|arg| OsString::from(*arg)).collect()
    }

    #[test]
    fn no_argument_asks_for_nothing() {
        assert_eq!(document(args(&[]), Path::new("here")), None);
    }

    #[test]
    fn the_first_argument_is_the_project() {
        let path = std::env::temp_dir().join("art.asciitect");
        assert_eq!(
            document(vec![path.clone().into_os_string()], Path::new("elsewhere")),
            Some(path)
        );
    }

    #[test]
    fn a_relative_path_starts_from_the_working_directory() {
        let cwd = std::env::temp_dir();
        assert_eq!(
            document(args(&["drawings/art.asciitect"]), &cwd),
            Some(cwd.join("drawings/art.asciitect"))
        );
    }

    #[test]
    fn later_arguments_are_ignored() {
        let cwd = std::env::temp_dir();
        assert_eq!(
            document(args(&["a.asciitect", "b.asciitect", "--flag"]), &cwd),
            Some(cwd.join("a.asciitect"))
        );
    }

    #[test]
    fn an_empty_argument_asks_for_nothing() {
        assert_eq!(document(args(&[""]), &std::env::temp_dir()), None);
    }

    #[cfg(windows)]
    #[test]
    fn a_name_that_is_not_valid_unicode_is_kept_whole() {
        use std::os::windows::ffi::OsStringExt;
        let odd = OsString::from_wide(&[0x61, 0xD800, 0x62]);
        let cwd = std::env::temp_dir();
        assert_eq!(document(vec![odd.clone()], &cwd), Some(cwd.join(odd)));
    }
}
```

Dans `crates/asciitect_app/src/lib.rs`, ajouter après `pub mod shortcuts;` :

```rust
pub mod startup;
```

- [ ] **Step 2: les lancer pour les voir échouer**

Run: `cargo test -p asciitect_app --locked --lib startup`
Expected: 4 échecs (`the_first_argument…`, `a_relative_path…`, `later_arguments…`,
`a_name_that_is_not_valid_unicode…`), 2 réussites.

- [ ] **Step 3: écrire la fonction**

Remplacer le corps de `document` :

```rust
pub fn document(args: impl IntoIterator<Item = OsString>, cwd: &Path) -> Option<PathBuf> {
    let first = args.into_iter().next()?;
    if first.is_empty() {
        return None;
    }
    // Joining an absolute path gives that path back.
    Some(cwd.join(first))
}
```

- [ ] **Step 4: les relancer**

Run: `cargo test -p asciitect_app --locked --lib startup`
Expected: 6 réussites.

- [ ] **Step 5: écrire les tests par l'interface**

Créer `crates/asciitect_app/tests/startup.rs` :

```rust
//! Launching with a project: what a double-click on a drawing does.
mod common;

use std::path::Path;

use asciitect_app::App;
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_app::preferences::{self, Preferences};
use asciitect_io::{Recovery, write_project};
use common::*;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

/// Frames of a bit more than one backup interval (10 s) at the harness's 60 frames a second.
const PAST_INTERVAL: usize = 660;

/// Saves a 5 x 2 drawing with one painted cell at `path`, and returns its document.
fn saved_drawing(path: &Path) -> asciitect_core::Document {
    let mut editor = Editor::blank(5, 2).unwrap();
    editor.session.pointer_down(3, 1);
    editor.session.pointer_up(3, 1);
    editor.save(path).unwrap();
    editor.session.into_document()
}

/// Leaves a backup in `dir` as a run that crashed would, and returns its document.
fn crashed_run(dir: &Path) -> asciitect_core::Document {
    let mut editor = Editor::blank(7, 3).unwrap();
    editor.session.pointer_down(1, 1);
    editor.session.pointer_up(1, 1);
    let doc = editor.session.into_document();
    Recovery::new(dir)
        .store("session-crashed", &write_project(&doc))
        .unwrap();
    doc
}

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn error_message(window: &Window) -> String {
    match &window.state().dialog {
        Some(Dialog::Error(message)) => message.clone(),
        _ => panic!("expected an error message"),
    }
}

#[test]
fn a_project_handed_over_at_launch_is_shown() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("dessin été.asciitect");
    let saved = saved_drawing(&path);
    let window = window_of(App::new().with_document(&path));
    let app = window.state();
    assert!(app.dialog.is_none());
    assert_eq!(app.editor.session.doc(), &saved);
    assert_eq!(app.editor.path.as_deref(), Some(path.as_path()));
    assert_eq!(
        app.editor.title(),
        "dessin été",
        "nothing is marked as changed"
    );
    assert_eq!(app.window_title(), "dessin été — Asciitect");
}

#[test]
fn the_dialogs_then_open_next_to_the_drawing() {
    let dir = tempfile::tempdir().unwrap();
    let drawings = dir.path().join("drawings");
    std::fs::create_dir(&drawings).unwrap();
    let path = drawings.join("art.asciitect");
    saved_drawing(&path);
    let file = dir.path().join("preferences.txt");
    let prefs = Preferences {
        last_dir: Some(dir.path().join("elsewhere")),
        ..Preferences::default()
    };
    let app = App::new()
        .with_preferences(prefs, Some(file.clone()))
        .with_document(&path);
    assert_eq!(app.picker.directory(), Some(drawings.clone()));
    let mut window = window_of(app);
    // A second and a half at 60 Hz: the settings settle, then are written.
    for _ in 0..90 {
        window.step();
    }
    assert_eq!(preferences::load(&file).last_dir, Some(drawings));
}

#[test]
fn a_file_that_is_not_a_project_leaves_a_blank_drawing_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("photo.png");
    std::fs::write(&path, "not a project").unwrap();
    let mut window = window_of(App::new().with_document(&path));
    assert!(error_message(&window).contains("photo.png"));
    assert_eq!(window.state().editor.title(), "Untitled");
    assert_eq!(
        window.state().picker.directory(),
        None,
        "a failed launch moves no folder"
    );
    press(&mut window, "OK");
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_missing_file_or_a_folder_says_which_one() {
    let dir = tempfile::tempdir().unwrap();
    let window = window_of(App::new().with_document(&dir.path().join("gone.asciitect")));
    assert!(error_message(&window).contains("gone.asciitect"));
    assert_eq!(window.state().editor.title(), "Untitled");
    let folder = dir.path().join("a folder");
    std::fs::create_dir(&folder).unwrap();
    let window = window_of(App::new().with_document(&folder));
    assert!(error_message(&window).contains("a folder"));
}

#[test]
fn waiting_backups_are_offered_over_the_opened_drawing() {
    let dir = tempfile::tempdir().unwrap();
    let backups = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.asciitect");
    let saved = saved_drawing(&path);
    crashed_run(backups.path());
    let app = App::new()
        .with_document(&path)
        .with_recovery(backups.path().to_owned());
    let mut window = window_of(app);
    assert!(matches!(window.state().dialog, Some(Dialog::Recover(_))));
    press(&mut window, "Later");
    assert!(window.state().dialog.is_none());
    assert_eq!(window.state().editor.session.doc(), &saved);
    assert_eq!(window.state().editor.title(), "art");
}

#[test]
fn a_recovered_backup_replaces_the_opened_drawing() {
    let dir = tempfile::tempdir().unwrap();
    let backups = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.asciitect");
    saved_drawing(&path);
    let lost = crashed_run(backups.path());
    let app = App::new()
        .with_document(&path)
        .with_recovery(backups.path().to_owned());
    let mut window = window_of(app);
    press(&mut window, "Recover");
    assert!(window.state().dialog.is_none());
    assert_eq!(window.state().editor.session.doc(), &lost);
    assert_eq!(window.state().editor.title(), "Untitled *");
}

#[test]
fn an_unreadable_file_and_waiting_backups_both_get_their_say() {
    // Whichever is set up first, the recovery offer shows first and the error after it.
    for recovery_first in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let backups = tempfile::tempdir().unwrap();
        let path = dir.path().join("broken.asciitect");
        std::fs::write(&path, "not a project").unwrap();
        crashed_run(backups.path());
        let app = if recovery_first {
            App::new()
                .with_recovery(backups.path().to_owned())
                .with_document(&path)
        } else {
            App::new()
                .with_document(&path)
                .with_recovery(backups.path().to_owned())
        };
        let mut window = window_of(app);
        assert!(
            matches!(window.state().dialog, Some(Dialog::Recover(_))),
            "the recovery offer comes first"
        );
        press(&mut window, "Later");
        assert!(error_message(&window).contains("broken.asciitect"));
        press(&mut window, "OK");
        assert!(window.state().dialog.is_none());
    }
}

#[test]
fn the_launch_error_still_shows_after_recovering() {
    let dir = tempfile::tempdir().unwrap();
    let backups = tempfile::tempdir().unwrap();
    let path = dir.path().join("broken.asciitect");
    std::fs::write(&path, "not a project").unwrap();
    let lost = crashed_run(backups.path());
    let app = App::new()
        .with_document(&path)
        .with_recovery(backups.path().to_owned());
    let mut window = window_of(app);
    press(&mut window, "Recover");
    assert!(error_message(&window).contains("broken.asciitect"));
    assert_eq!(window.state().editor.session.doc(), &lost);
}

#[test]
fn opening_without_changing_anything_leaves_no_backup() {
    let dir = tempfile::tempdir().unwrap();
    let backups = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.asciitect");
    saved_drawing(&path);
    let app = App::new()
        .with_document(&path)
        .with_recovery(backups.path().to_owned());
    let mut window = window_of(app);
    window.run_steps(PAST_INTERVAL);
    assert!(Recovery::new(backups.path()).list().is_empty());
}
```

- [ ] **Step 6: les lancer pour les voir échouer**

Run: `cargo test -p asciitect_app --locked --test startup`
Expected: échec de compilation, `no method named with_document found for struct App`.

- [ ] **Step 7: brancher l'ouverture dans `App`**

Dans `crates/asciitect_app/src/app.rs` :

a) Dans `pub struct App`, après le champ `dialog` :

```rust
    /// A dialog waiting for the open one to be answered: a launch error behind a recovery
    /// offer.
    queued: Option<Dialog>,
```

et dans `impl Default for App`, après `dialog: None,` :

```rust
            queued: None,
```

b) Dans `show`, le bloc qui traite la réponse d'un dialogue devient :

```rust
            if let Some(answer) = answer {
                self.dialog = None;
                self.answer(answer);
                if self.dialog.is_none() {
                    self.dialog = self.queued.take();
                }
            }
```

c) `fail` ne remplace plus un dialogue ouvert :

```rust
    /// Says what went wrong, after the dialog already open if there is one.
    fn fail(&mut self, message: String) {
        let error = Dialog::Error(message);
        match self.dialog {
            Some(_) => self.queued = Some(error),
            None => self.dialog = Some(error),
        }
    }
```

d) Dans `with_recovery`, la proposition de récupération passe devant ce qui est déjà affiché :

```rust
        if !leftovers.is_empty() {
            // Unsaved work is offered first; a launch error waits behind it.
            let waiting = self.dialog.replace(Dialog::Recover(leftovers));
            self.queued = waiting.or(self.queued.take());
        }
```

e) Dans le même bloc `#[cfg(not(target_arch = "wasm32"))] impl App`, `open` passe par une
fonction que le lancement partage, et `with_document` s'ajoute juste après `with_recovery` :

```rust
    /// Opens the project handed over at launch, as File → Open does; the dialogs then open
    /// in its folder. A file that cannot be read leaves the blank document and says why.
    pub fn with_document(mut self, path: &std::path::Path) -> Self {
        if self.open_path(path)
            && let Some(dir) = path.parent().filter(|dir| !dir.as_os_str().is_empty())
        {
            self.picker.remember_directory(dir);
        }
        self
    }
```

```rust
    fn open(&mut self) {
        if let Some(path) = self.picker.open_project() {
            self.open_path(&path);
        }
    }

    /// Shows the project at `path`, or says why it cannot be read. Returns whether it opened.
    fn open_path(&mut self, path: &std::path::Path) -> bool {
        match Editor::open(path) {
            Ok(editor) => {
                self.replace_editor(editor);
                true
            }
            Err(message) => {
                self.fail(message);
                false
            }
        }
    }
```

- [ ] **Step 8: relancer les tests de lancement, puis toute la crate**

Run: `cargo test -p asciitect_app --locked --test startup`
Expected: 9 réussites.

Run: `cargo test -p asciitect_app --locked`
Expected: aucun échec (le changement de `fail` ne doit rien casser : `tests/files.rs` et
`tests/recovery.rs` vérifient les erreurs d'ouverture et la récupération).

- [ ] **Step 9: lire les arguments dans `main.rs`**

Dans `crates/asciitect_app/src/main.rs`, après la ligne `let placement = prefs.window;` :

```rust
    let document = asciitect_app::startup::document(
        std::env::args_os().skip(1),
        &std::env::current_dir().unwrap_or_default(),
    );
```

et dans la fermeture de `run_native`, entre `with_preferences` et la récupération :

```rust
            let app = asciitect_app::App::new().with_preferences(prefs, file);
            // After the preferences: the folder of a drawing opened this way wins.
            let app = match &document {
                Some(path) => app.with_document(path),
                None => app,
            };
```

- [ ] **Step 10: vérifier la compilation des deux cibles**

Run: `cargo build -p asciitect_app --locked`
Expected: `Finished`.

Run: `cargo build --locked --target wasm32-unknown-unknown -p asciitect_app`
Expected: `Finished`, sans avertissement.

- [ ] **Step 11: commit**

```bash
git add crates/asciitect_app/src/startup.rs crates/asciitect_app/src/lib.rs crates/asciitect_app/src/app.rs crates/asciitect_app/src/main.rs crates/asciitect_app/tests/startup.rs
git commit -m "feat(app): open the project handed over at launch"
```

---

### Task 2: licence MIT et identité Windows du programme

**Files:**
- Create: `LICENSE`
- Create: `scripts/check-identity.ps1`
- Modify: `Cargo.toml` (racine), `crates/asciitect_app/Cargo.toml`,
  `crates/asciitect_cli/Cargo.toml`, `crates/asciitect_core/Cargo.toml`,
  `crates/asciitect_io/Cargo.toml`, `crates/asciitect_render/Cargo.toml`
- Modify: `crates/asciitect_app/build.rs`
- Modify: `verify.ps1`

**Interfaces:**
- Consumes: rien des autres tâches.
- Produces: `scripts/check-identity.ps1 -Path <exe>` (échoue par `throw` si Windows ne
  présente pas le programme comme « Asciitect », « Mickael Mancini », à la version du dépôt) ;
  `LICENSE` à la racine. La tâche 4 utilise les deux.

- [ ] **Step 1: écrire le contrôle d'identité**

Créer `scripts/check-identity.ps1` :

```powershell
# Fails unless Windows presents the program at -Path as Asciitect, with its publisher and the
# workspace version.
param([Parameter(Mandatory = $true)][string]$Path)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = [regex]::Match([IO.File]::ReadAllText((Join-Path $root 'Cargo.toml')), '(?m)^version = "([^"]+)"').Groups[1].Value
if (-not $version) { throw 'No version found in Cargo.toml' }
$info = (Get-Item -LiteralPath $Path).VersionInfo
$expected = [ordered]@{
    FileDescription = 'Asciitect'
    ProductName     = 'Asciitect'
    CompanyName     = 'Mickael Mancini'
    ProductVersion  = $version
}
foreach ($field in $expected.Keys) {
    if ($info.$field -cne $expected[$field]) { throw "$field is '$($info.$field)', expected '$($expected[$field])': $Path" }
}
Write-Output "Program identity: Asciitect $version, Mickael Mancini"
```

- [ ] **Step 2: le lancer pour le voir échouer**

Run: `cargo build -p asciitect_app --locked`, puis le script avec
`-File .\scripts\check-identity.ps1 -Path .\target\debug\asciitect.exe`
Expected: `FileDescription is 'asciitect_app', expected 'Asciitect'`.

- [ ] **Step 3: donner son identité au programme**

Dans `crates/asciitect_app/build.rs`, remplacer la chaîne d'appels :

```rust
        winresource::WindowsResource::new()
            .set_icon("assets/asciitect.ico")
            // Windows shows the description as the program's name: task manager, "Open with".
            .set("FileDescription", "Asciitect")
            .set("ProductName", "Asciitect")
            .set("CompanyName", "Mickael Mancini")
            .set("LegalCopyright", "Copyright (c) 2026 Mickael Mancini")
            .compile()
            .expect("the icon is embedded in the executable");
```

Mettre à jour la première ligne du fichier :

```rust
//! Embeds the application icon and its name in the Windows executable.
```

- [ ] **Step 4: relancer le contrôle**

Run: `cargo build -p asciitect_app --locked`, puis le script comme au step 2.
Expected: `Program identity: Asciitect 0.1.0, Mickael Mancini`.

- [ ] **Step 5: ajouter la licence**

Créer `LICENSE` à la racine :

```text
MIT License

Copyright (c) 2026 Mickael Mancini

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

Dans `Cargo.toml` (racine), sous `[workspace.package]`, après `publish = false` :

```toml
license = "MIT"
```

Dans chacun des cinq `crates/*/Cargo.toml`, après `publish.workspace = true` :

```toml
license.workspace = true
```

- [ ] **Step 6: rattacher le contrôle à `verify.ps1`**

Dans `verify.ps1`, juste après le bloc `cargo test --workspace --locked` et son
`if ($LASTEXITCODE -ne 0) { exit 1 }` :

```powershell
    # What Windows shows for the program, read on the binary the tests just built.
    & (Join-Path $PSScriptRoot 'scripts/check-identity.ps1') -Path (Join-Path $PSScriptRoot 'target/debug/asciitect.exe')
```

- [ ] **Step 7: vérifier que rien n'a bougé ailleurs**

Run: `cargo build --workspace --locked`
Expected: `Finished` (`--locked` prouve que `Cargo.lock` n'a pas changé).

- [ ] **Step 8: commit**

```bash
git add LICENSE Cargo.toml crates/asciitect_app/Cargo.toml crates/asciitect_cli/Cargo.toml crates/asciitect_core/Cargo.toml crates/asciitect_io/Cargo.toml crates/asciitect_render/Cargo.toml crates/asciitect_app/build.rs scripts/check-identity.ps1 verify.ps1
git commit -m "chore: MIT licence, and the program names itself Asciitect to Windows"
```

---

### Task 3: la liste des crédits

**Files:**
- Create: `scripts/notices.ps1`
- Create: `packaging/THIRD-PARTY-NOTICES.txt` (fabriqué par le script)
- Modify: `.gitattributes`
- Modify: `verify.ps1`

**Interfaces:**
- Consumes: rien des autres tâches.
- Produces: `scripts/notices.ps1` (écrit le fichier) et `scripts/notices.ps1 -Check` (échoue
  par `throw` si le fichier suivi n'est pas à jour ou si une licence n'a pas son texte) ;
  `packaging/THIRD-PARTY-NOTICES.txt`, que la tâche 4 pose à côté du programme.

Ce script a été essayé tel quel le 2026-10-11. Trois choses qu'il fait et qui ne se devinent
pas : il accepte une licence au choix (`Apache-2.0 OR GPL-2.0-only` : c'est le cas de
`self_cell`) en s'appuyant sur l'option non réciproque ; il cherche les textes dans toute la
crate, parce que les polices d'egui rangent les leurs dans `fonts/` ; son contrôle porte sur
le fichier entier (13 crates, dont egui, ne livrent aucun texte : le texte MIT ou Apache
qu'elles déclarent est présent grâce aux autres).

- [ ] **Step 1: figer les fins de ligne du fichier fabriqué**

Dans `.gitattributes`, après la ligne `*.asciifont text eol=lf` :

```text
packaging/THIRD-PARTY-NOTICES.txt text eol=lf
```

Sans cette ligne, git rend le fichier avec des fins de ligne Windows et la comparaison du
contrôle échoue sur une copie fraîche du dépôt.

- [ ] **Step 2: écrire le script**

Créer `scripts/notices.ps1` :

```powershell
# Builds packaging/THIRD-PARTY-NOTICES.txt from what the Windows program embeds.
# With -Check, writes nothing and fails when the committed file is out of date.
param([switch]$Check)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$target = Join-Path $root 'packaging/THIRD-PARTY-NOTICES.txt'
$utf8 = New-Object Text.UTF8Encoding($false)
# Words the text of each license always contains. A license missing here is never relied on:
# someone has to read it before it ships.
$markers = [ordered]@{
    'MIT'             = 'Permission is hereby granted'
    'Apache-2.0'      = 'Apache License'
    'BSD-2-Clause'    = 'Redistributions of source code'
    'BSD-3-Clause'    = 'Redistributions of source code'
    'ISC'             = 'Permission to use, copy, modify'
    'Zlib'            = 'This software is provided ''as-is'''
    'BSL-1.0'         = 'Boost Software License'
    'Unicode-3.0'     = 'UNICODE LICENSE V3'
    'OFL-1.1'         = 'SIL OPEN FONT LICENSE'
    'Ubuntu-font-1.0' = 'UBUNTU FONT LICENCE'
    'Unlicense'       = 'This is free and unencumbered software'
    'CC0-1.0'         = 'CC0 1.0 Universal'
    'MIT-0'           = 'MIT No Attribution'
    '0BSD'            = 'Permission to use, copy, modify'
}
# Whether the notices hold the texts a license expression asks for: every term of an AND,
# one term of an OR. AND binds tighter than OR, "X WITH exception" counts as X, and a
# reciprocal or unknown license is never the one relied on.
function Test-Term {
    $token = $script:tokens[$script:at]
    $script:at++
    if ($token -eq '(') {
        $ok = Test-Or
        $script:at++
    } else {
        $ok = $token -notmatch 'GPL' -and $markers.Contains($token) -and
            $script:notices.IndexOf($markers[$token], [StringComparison]::OrdinalIgnoreCase) -ge 0
    }
    if ($script:at -lt $script:tokens.Count -and $script:tokens[$script:at] -eq 'WITH') { $script:at += 2 }
    $ok
}
function Test-And {
    $ok = Test-Term
    while ($script:at -lt $script:tokens.Count -and $script:tokens[$script:at] -eq 'AND') {
        $script:at++
        $next = Test-Term
        $ok = $ok -and $next
    }
    $ok
}
function Test-Or {
    $ok = Test-And
    while ($script:at -lt $script:tokens.Count -and $script:tokens[$script:at] -eq 'OR') {
        $script:at++
        $next = Test-And
        $ok = $ok -or $next
    }
    $ok
}
Push-Location $root
try {
    $metadata = cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect dependency licenses' }
    $packages = @{}
    $nodes = @{}
    foreach ($package in $metadata.packages) { $packages[$package.id] = $package }
    foreach ($node in $metadata.resolve.nodes) { $nodes[$node.id] = $node }
    $entry = $metadata.packages | Where-Object { $_.name -eq 'asciitect_app' }
    $queue = New-Object 'System.Collections.Generic.Queue[string]'
    $queue.Enqueue($entry.id)
    $visited = New-Object 'System.Collections.Generic.HashSet[string]'
    while ($queue.Count -gt 0) {
        $id = $queue.Dequeue()
        if (-not $visited.Add($id)) { continue }
        foreach ($dep in $nodes[$id].deps) {
            if (@($dep.dep_kinds | Where-Object { $_.kind -ne 'dev' }).Count -gt 0) { $queue.Enqueue($dep.pkg) }
        }
    }
    $text = New-Object Text.StringBuilder
    [void]$text.Append("Asciitect - third-party notices`n`n")
    [void]$text.Append("Bundled resources`n`n")
    [void]$text.Append("- Built-in 8x8 font: font8x8 by Daniel Hepper, after the IBM VGA fonts and the work of`n")
    [void]$text.Append("  Marcel Sondaar. Public domain. https://github.com/dhepper/font8x8`n")
    [void]$text.Append("- Default palette: Resurrect 64 by Kerrie Lake. Free to use.`n")
    [void]$text.Append("  https://lospec.com/palette-list/resurrect-64`n`n")
    [void]$text.Append("Rust crates built into the Windows program`n")
    $ordered = $visited | ForEach-Object { $packages[$_] } | Where-Object { $_.source } | Sort-Object -Property @{ Expression = { $_.name + ' ' + $_.version } }
    foreach ($p in $ordered) {
        if (-not $p.license) { throw "No license declared: $($p.name) $($p.version)" }
        [void]$text.Append("`n=== $($p.name) $($p.version) - $($p.license) ===`n")
        if ($p.repository) { [void]$text.Append("$($p.repository)`n") }
        $directory = Split-Path -Parent $p.manifest_path
        $files = Get-ChildItem -LiteralPath $directory -File -Recurse
        # License texts are not always at the crate root: fonts keep theirs next to the font.
        $fontFolders = @($files | Where-Object { $_.Extension -in @('.ttf', '.otf') } | ForEach-Object { $_.DirectoryName } | Sort-Object -Unique)
        $licenses = $files | Where-Object {
            $_.Name -match '^((UN)?LICEN[CS]E|COPYING|NOTICE|OFL|UFL)' -or ($_.Extension -eq '.txt' -and $_.DirectoryName -in $fontFolders)
        }
        $relative = @($licenses | ForEach-Object { $_.FullName.Substring($directory.Length + 1).Replace('\', '/') })
        [Array]::Sort($relative, [StringComparer]::Ordinal)
        foreach ($name in $relative) {
            $body = [IO.File]::ReadAllText((Join-Path $directory $name)).Replace("`r`n", "`n").TrimEnd()
            [void]$text.Append("`n--- $name ---`n$body`n")
        }
    }
    $script:notices = $text.ToString()
    foreach ($p in $ordered) {
        # Legacy manifests write "MIT/Apache-2.0" for a choice.
        $script:tokens = @([regex]::Matches($p.license.Replace('/', ' OR '), '\(|\)|[^\s()]+') | ForEach-Object { $_.Value })
        $script:at = 0
        if (-not (Test-Or)) { throw "License text missing or license to review: $($p.name) $($p.version) - $($p.license)" }
    }
    if ($Check) {
        if (-not (Test-Path -LiteralPath $target) -or [IO.File]::ReadAllText($target) -cne $script:notices) {
            throw 'packaging/THIRD-PARTY-NOTICES.txt is out of date: run scripts/notices.ps1 and commit the result.'
        }
        Write-Output "Third-party notices are current: $(@($ordered).Count) crates"
    } else {
        [void](New-Item -ItemType Directory -Force (Split-Path -Parent $target))
        [IO.File]::WriteAllText($target, $script:notices, $utf8)
        Write-Output "Third-party notices written: $(@($ordered).Count) crates"
    }
} finally { Pop-Location }
```

- [ ] **Step 3: lancer le contrôle pour le voir échouer**

Run: le script avec `-File .\scripts\notices.ps1 -Check`
Expected: `packaging/THIRD-PARTY-NOTICES.txt is out of date` (le fichier n'existe pas encore).

- [ ] **Step 4: fabriquer le fichier, puis relancer le contrôle**

Run: le script avec `-File .\scripts\notices.ps1`
Expected: `Third-party notices written: 148 crates` (le nombre suit `Cargo.lock`).

Run: le script avec `-File .\scripts\notices.ps1 -Check`
Expected: `Third-party notices are current: 148 crates`.

- [ ] **Step 5: vérifier que les licences des polices de l'interface y sont**

Avec l'outil de recherche, dans `packaging/THIRD-PARTY-NOTICES.txt`, chercher chacune de ces
quatre chaînes ; chacune doit avoir au moins une occurrence :

```text
--- fonts/OFL.txt ---
--- fonts/UFL.txt ---
--- fonts/Hack-Regular.txt ---
--- fonts/emoji-icon-font-mit-license.txt ---
```

- [ ] **Step 6: prouver que le contrôle mord**

Ajouter à la main un caractère à la fin de `packaging/THIRD-PARTY-NOTICES.txt`, relancer
`-Check` : il doit échouer avec `is out of date`. Refabriquer le fichier (step 4) pour le
remettre en état, et relancer `-Check` : il doit passer.

- [ ] **Step 7: rattacher le contrôle à `verify.ps1`**

Dans `verify.ps1`, juste après la ligne `check-identity.ps1` ajoutée en tâche 2 :

```powershell
    # The credits shipped with the program follow Cargo.lock.
    & (Join-Path $PSScriptRoot 'scripts/notices.ps1') -Check
```

- [ ] **Step 8: commit**

```bash
git add .gitattributes scripts/notices.ps1 packaging/THIRD-PARTY-NOTICES.txt verify.ps1
git commit -m "chore: third-party notices built from the dependency tree, checked by verify"
```

---

### Task 4: la recette de l'installateur, sa fabrication et son test

**Files:**
- Create: `packaging/asciitect.iss`
- Create: `packaging/build-installer.ps1`
- Create: `packaging/test-installer.ps1`
- Create: `packaging/sample.asciitect` (copie du coucher de soleil validé par Mickaël)
- Modify: `crates/asciitect_app/tests/startup.rs` (un test)
- Modify: `.gitignore`
- Modify: `verify.ps1`

**Interfaces:**
- Consumes: `asciitect.exe <chemin>` affiche le titre `<nom> — Asciitect` (tâche 1) ;
  `scripts/check-identity.ps1 -Path <exe>` et `LICENSE` (tâche 2) ;
  `packaging/THIRD-PARTY-NOTICES.txt` (tâche 3).
- Produces: `verify.ps1 -Installer`, qui laisse `packaging/out/Asciitect-Setup-<version>.exe`
  et `packaging/out/SHA256.txt`.

**Avant de commencer :** le test d'installation refuse de tourner si Asciitect est installé
sur la machine, si l'association `.asciitect` existe, ou si un raccourci `Asciitect.lnk` est
déjà sur le bureau ou dans le menu Démarrer. Il installe pour de vrai, pour l'utilisateur
courant, puis désinstalle. Il lui faut une session avec un bureau : une fenêtre d'Asciitect
apparaît quelques secondes.

- [ ] **Step 1: le projet d'essai et son test**

Copier le dessin, octet pour octet (outil Bash, pas une cmdlet de texte) :

```bash
mkdir -p packaging && cp /c/Users/micka/Desktop/Asciitect/docs/maquettes/site/campfire.asciitect packaging/sample.asciitect
```

Ajouter à la fin de `crates/asciitect_app/tests/startup.rs` :

```rust
#[test]
fn the_installer_sample_is_a_project_this_version_opens() {
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/sample.asciitect");
    if let Err(message) = Editor::open(&sample) {
        panic!("{message}");
    }
}
```

Run: `cargo test -p asciitect_app --locked --test startup the_installer_sample`
Expected: 1 réussite. (Si le fichier source manque, s'arrêter et le dire : ne pas inventer un
autre dessin.)

- [ ] **Step 2: ignorer la sortie**

Dans `.gitignore`, ajouter :

```text
/packaging/out/
```

- [ ] **Step 3: écrire la recette**

Créer `packaging/asciitect.iss` (cette recette compile, essayée le 2026-10-11) :

```ini
#ifndef AppVersion
  #error AppVersion is missing: build with packaging/build-installer.ps1
#endif
[Setup]
AppId={{8E78C804-0DA3-4825-955A-31A31D18B12E}
AppName=Asciitect
AppVersion={#AppVersion}
AppPublisher=Mickael Mancini
DefaultDirName={localappdata}\Programs\Asciitect
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
DisableReadyPage=yes
SetupIconFile=..\crates\asciitect_app\assets\asciitect.ico
UninstallDisplayIcon={app}\asciitect.exe
Compression=lzma2
SolidCompression=yes
OutputDir=out
OutputBaseFilename=Asciitect-Setup-{#AppVersion}
WizardStyle=modern
CloseApplications=yes
RestartApplications=no
ChangesAssociations=yes
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
[Files]
Source: "..\target\release\asciitect.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{autoprograms}\Asciitect"; Filename: "{app}\asciitect.exe"
Name: "{autodesktop}\Asciitect"; Filename: "{app}\asciitect.exe"
[Registry]
Root: HKCU; Subkey: "Software\Classes\.asciitect"; Flags: uninsdeletekeyifempty
Root: HKCU; Subkey: "Software\Classes\.asciitect\OpenWithProgids"; Flags: uninsdeletekeyifempty
Root: HKCU; Subkey: "Software\Classes\.asciitect"; ValueType: string; ValueName: ""; ValueData: "Asciitect.Drawing"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.asciitect\OpenWithProgids"; ValueType: string; ValueName: "Asciitect.Drawing"; ValueData: ""; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\Asciitect.Drawing"; ValueType: string; ValueName: ""; ValueData: "Asciitect drawing"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Asciitect.Drawing\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\asciitect.exe,0"
Root: HKCU; Subkey: "Software\Classes\Asciitect.Drawing\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\asciitect.exe"" ""%1"""
[Run]
Filename: "{app}\asciitect.exe"; Description: "Launch Asciitect"; Flags: nowait postinstall skipifsilent
```

`CloseApplications=yes` (et non `force`) : l'installateur demande de fermer Asciitect, il ne
tue jamais une fenêtre qui a un travail en cours. Aucune section `[UninstallDelete]` : la
désinstallation ne connaît pas `%APPDATA%\Asciitect`.

- [ ] **Step 4: écrire la commande de fabrication**

Créer `packaging/build-installer.ps1` :

```powershell
# Builds packaging/out/Asciitect-Setup-<version>.exe from the release program that
# verify.ps1 -Installer just approved.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# Untracked files do not count: only what git follows goes into the program.
if (git -C $root status --porcelain --untracked-files=no) { throw 'Commit source changes before building the deliverable.' }
$version = [regex]::Match([IO.File]::ReadAllText((Join-Path $root 'Cargo.toml')), '(?m)^version = "([^"]+)"').Groups[1].Value
if (-not $version) { throw 'No version found in Cargo.toml' }
$exe = Join-Path $root 'target/release/asciitect.exe'
$verified = Join-Path $root 'target/reports/verified-sha256.txt'
if (-not (Test-Path -LiteralPath $exe) -or -not (Test-Path -LiteralPath $verified) -or
    (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne ([IO.File]::ReadAllText($verified)).Trim()) {
    throw 'This release program was not approved: run verify.ps1 -Installer.'
}
$compiler = Join-Path $env:LOCALAPPDATA 'Programs/Inno Setup 6/ISCC.exe'
if (-not (Test-Path -LiteralPath $compiler)) {
    $found = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if (-not $found) { throw 'Inno Setup 6 is required: install it from https://jrsoftware.org/isdl.php' }
    $compiler = $found.Source
}
& $compiler /Q "/DAppVersion=$version" (Join-Path $PSScriptRoot 'asciitect.iss')
if ($LASTEXITCODE -ne 0) { throw 'Installer compilation failed' }
$name = "Asciitect-Setup-$version.exe"
$hash = (Get-FileHash -LiteralPath (Join-Path $PSScriptRoot "out/$name") -Algorithm SHA256).Hash
[IO.File]::WriteAllText((Join-Path $PSScriptRoot 'out/SHA256.txt'), "$hash  $name`n", (New-Object Text.UTF8Encoding($false)))
Write-Output "Installer: packaging/out/$name"
Write-Output "SHA256: $hash"
```

- [ ] **Step 5: écrire le test d'installation**

Créer `packaging/test-installer.ps1` :

```powershell
# Installs the built installer silently, twice, opens a drawing through its association,
# uninstalls, and fails on anything left behind. Needs a desktop session. The program it
# launches gets its own data folder: the real %APPDATA%\Asciitect must come out unchanged.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = [regex]::Match([IO.File]::ReadAllText((Join-Path $root 'Cargo.toml')), '(?m)^version = "([^"]+)"').Groups[1].Value
$setup = Join-Path $PSScriptRoot "out/Asciitect-Setup-$version.exe"
$classes = 'HKCU:\Software\Classes'
$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{8E78C804-0DA3-4825-955A-31A31D18B12E}_is1'
$startMenu = Join-Path ([Environment]::GetFolderPath('Programs')) 'Asciitect.lnk'
$desktop = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'Asciitect.lnk'
$realAppData = $env:APPDATA
$realData = Join-Path $realAppData 'Asciitect'
$traces = @((Join-Path $env:LOCALAPPDATA 'Programs/Asciitect/asciitect.exe'), $uninstallKey, "$classes\.asciitect", "$classes\Asciitect.Drawing", $startMenu, $desktop)
foreach ($trace in $traces) {
    if (Test-Path -LiteralPath $trace) { throw "This test needs a machine without Asciitect. Found: $trace" }
}
# Every file of the real data folder with its hash, to prove the test left it alone.
function Get-DataState {
    if (-not (Test-Path -LiteralPath $realData)) { return '' }
    (Get-ChildItem -LiteralPath $realData -File -Recurse | Sort-Object FullName |
        ForEach-Object { $_.FullName + ' ' + (Get-FileHash -LiteralPath $_.FullName).Hash }) -join "`n"
}
$before = Get-DataState
$accent = [char]0xE9
$work = Join-Path $root 'target/installer-test'
if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
$appDir = Join-Path $work ("Asciitect espace $accent")
$exe = Join-Path $appDir 'asciitect.exe'
$uninstaller = Join-Path $appDir 'unins000.exe'
$silent = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')
try {
    foreach ($pass in 'First install', 'Install over itself') {
        $p = Start-Process -FilePath $setup -ArgumentList ($silent + ('/DIR="' + $appDir + '"')) -PassThru -Wait
        if ($p.ExitCode -ne 0) { throw "$pass failed: $($p.ExitCode)" }
    }
    if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath (Join-Path $root 'target/release/asciitect.exe') -Algorithm SHA256).Hash) {
        throw 'The installed program is not the verified one'
    }
    & (Join-Path $root 'scripts/check-identity.ps1') -Path $exe
    foreach ($file in 'LICENSE.txt', 'THIRD-PARTY-NOTICES.txt') {
        if (-not (Test-Path -LiteralPath (Join-Path $appDir $file))) { throw "Not installed: $file" }
    }
    if ((Get-Item -LiteralPath "$classes\.asciitect").GetValue('') -cne 'Asciitect.Drawing') { throw 'The .asciitect extension is not associated' }
    $command = (Get-Item -LiteralPath "$classes\Asciitect.Drawing\shell\open\command").GetValue('')
    if ($command -cne ('"' + $exe + '" "%1"')) { throw "Association command mismatch: $command" }
    foreach ($shortcut in $startMenu, $desktop) {
        if (-not (Test-Path -LiteralPath $shortcut)) { throw "Missing shortcut: $shortcut" }
    }

    # Open a drawing the way a double-click does, in a folder with a space and an accent.
    $stem = 'feu ' + $accent + 't' + $accent
    $drawings = Join-Path $work ("dessins espace $accent")
    [void](New-Item -ItemType Directory -Force $drawings)
    $drawing = Join-Path $drawings ($stem + '.asciitect')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'sample.asciitect') -Destination $drawing
    $title = $stem + ' ' + [char]0x2014 + ' Asciitect'
    $fakeAppData = Join-Path $work 'appdata'
    [void](New-Item -ItemType Directory -Force $fakeAppData)
    $env:APPDATA = $fakeAppData
    try { Start-Process -FilePath $drawing } finally { $env:APPDATA = $realAppData }
    $deadline = (Get-Date).AddSeconds(30)
    $window = $null
    do {
        Start-Sleep -Milliseconds 250
        $window = Get-Process -Name asciitect -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Select-Object -First 1
    } until (($window -and $window.MainWindowTitle -ceq $title) -or (Get-Date) -gt $deadline)
    if (-not $window) { throw 'Opening the drawing did not start the installed program' }
    $seen = $window.MainWindowTitle
    if ($seen -cne $title) {
        Stop-Process -Id $window.Id -Force
        throw "Window title is '$seen', expected '$title'"
    }
    [void]$window.CloseMainWindow()
    if (-not $window.WaitForExit(15000)) {
        Stop-Process -Id $window.Id -Force
        throw 'The installed program did not close'
    }

    $p = Start-Process -FilePath $uninstaller -ArgumentList $silent -PassThru -Wait
    if ($p.ExitCode -ne 0) { throw "Uninstall failed: $($p.ExitCode)" }
    foreach ($trace in @($exe) + $traces) {
        if (Test-Path -LiteralPath $trace) { throw "Left behind after uninstall: $trace" }
    }
    if ((Get-DataState) -cne $before) { throw "The test changed the real data folder: $realData" }
} finally {
    # A failed run must not block the next one: take the installation away again.
    if (Test-Path -LiteralPath $uninstaller) { Start-Process -FilePath $uninstaller -ArgumentList $silent -Wait }
}
Remove-Item -LiteralPath $work -Recurse -Force
Write-Output 'Installer: install, reinstall, association, drawing opened by its file, uninstall: PASS'
```

- [ ] **Step 6: rattacher à `verify.ps1`**

Tout en haut de `verify.ps1`, avant `$ErrorActionPreference = 'Stop'`, sous la ligne de
commentaire existante :

```powershell
# With -Installer, also builds the release program and its installer, and tests it for real.
param([switch]$Installer)
```

Juste avant `Write-Output 'PASS'` :

```powershell
    if ($Installer) {
        cargo build --release --locked -p asciitect_app
        if ($LASTEXITCODE -ne 0) { exit 1 }
        $reports = Join-Path $PSScriptRoot 'target/reports'
        [void](New-Item -ItemType Directory -Force $reports)
        $hash = (Get-FileHash -LiteralPath (Join-Path $PSScriptRoot 'target/release/asciitect.exe') -Algorithm SHA256).Hash
        [IO.File]::WriteAllText((Join-Path $reports 'verified-sha256.txt'), $hash, (New-Object Text.UTF8Encoding($false)))
        & (Join-Path $PSScriptRoot 'packaging/build-installer.ps1')
        & (Join-Path $PSScriptRoot 'packaging/test-installer.ps1')
    }
```

- [ ] **Step 7: commit de la recette avant de la lancer**

`build-installer.ps1` refuse un arbre modifié : commiter d'abord.

```bash
git add packaging/asciitect.iss packaging/build-installer.ps1 packaging/test-installer.ps1 packaging/sample.asciitect crates/asciitect_app/tests/startup.rs .gitignore verify.ps1
git commit -m "feat(packaging): Windows installer, built and tested by verify.ps1 -Installer"
```

- [ ] **Step 8: lancer la vérification avec l'installateur**

Depuis l'outil PowerShell (compter ~10 min) :

```powershell
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\micka\Desktop\Asciitect\verify.ps1 -Installer > %TEMP%\asciitect-verify.txt 2>&1"; Get-Content "$env:TEMP\asciitect-verify.txt" -Tail 30
```

Expected : les deux dernières lignes sont
`Installer: install, reinstall, association, drawing opened by its file, uninstall: PASS`
puis `PASS`.

Si le test d'installation échoue, lire son message, corriger la recette ou le test,
recommiter, relancer. Les deux échecs les plus probables, et où regarder :

- `Left behind after uninstall: HKCU:\Software\Classes\.asciitect` : Inno Setup défait les
  entrées `[Registry]` dans l'ordre inverse ; les deux lignes `uninsdeletekeyifempty` doivent
  donc rester **avant** les lignes de valeurs. Si la clé reste quand même, vérifier ce qu'elle
  contient encore (`Get-Item`), et retirer cette valeur par son propre drapeau.
- `Window title is '…'` : comparer octet par octet le titre lu et le titre attendu ; le tiret
  est U+2014, entouré d'espaces ordinaires.
- `Opening the drawing did not start the installed program` : si un autre programme s'est
  ouvert à la place, Windows garde un choix « Toujours ouvrir avec » fait à la main pour
  `.asciitect` (clé `HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.asciitect\UserChoice`).
  Ne pas y toucher : s'arrêter et le dire à Mickaël, c'est son réglage.

Ne jamais « réparer » en affaiblissant une vérification : si un contrôle ne peut pas tenir,
s'arrêter et le dire.

- [ ] **Step 9: prouver que le test mord**

Retirer temporairement la ligne `Root: HKCU; Subkey: "Software\Classes\Asciitect.Drawing\shell\open\command"…`
de la recette, commiter, relancer le step 8 : l'attendu est un échec du test d'installation
(pas de commande d'association), et une machine laissée propre (relancer aussitôt ne doit pas
buter sur `This test needs a machine without Asciitect`). Remettre la ligne par
`git revert --no-edit HEAD`, relancer : `PASS`.

---

### Task 5: vérification du lot et compte rendu

**Files:**
- Modify: `docs/superpowers/plans/2026-10-11-installateur.md` (section « État »)

- [ ] **Step 1: la commande qui fait autorité, sans l'installateur**

```powershell
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\micka\Desktop\Asciitect\verify.ps1 > %TEMP%\asciitect-verify.txt 2>&1"; Get-Content "$env:TEMP\asciitect-verify.txt" -Tail 30
```

Expected : `Program identity: Asciitect 0.1.0, Mickael Mancini`, `Third-party notices are
current: … crates`, puis `PASS`. Relever le nombre de tests réussis (514 avant ce lot).

- [ ] **Step 2: la même avec l'installateur**

Relancer le step 8 de la tâche 4 sur le dernier commit. Expected : `PASS`. Relever
l'empreinte écrite dans `packaging/out/SHA256.txt`.

- [ ] **Step 3: écrire la section « État »**

Ajouter à la fin de ce plan une section `## État` sur le modèle des plans précédents : date,
commits, verdicts observés (nombre de tests, `PASS` avec et sans `-Installer`), ce que les
relectures ont changé, un tableau des arbitrages (arbitrage · raison · coût si c'est faux),
ce qui est reporté, et la liste « À regarder à l'œil par Mickaël » :

- lancer `packaging/out/Asciitect-Setup-0.1.0.exe` à la main : l'avertissement de Windows,
  les deux écrans, la case de lancement ;
- l'icône des fichiers `.asciitect` dans l'Explorateur et le double-clic sur un vrai dessin ;
- le nom « Asciitect » dans le gestionnaire des tâches et dans « Ouvrir avec » ;
- la désinstallation depuis les Paramètres de Windows.

- [ ] **Step 4: commit**

```bash
git add docs/superpowers/plans/2026-10-11-installateur.md
git commit -m "docs: record the installer lot verdict"
```

## État

2026-10-11 : les quatre tâches de code sont livrées sur la branche `lot5-installateur`
(`258cafa`, `2828a87`, `bc59f37`, `b930b93`, `d9abd0a`, `f4ec097`, `6507841`), chacune relue
par un relecteur indépendant (deux rondes de correction pour la tâche 3, une pour la tâche 4),
puis la branche relue d'ensemble et corrigée en une vague (`3056f32`), re-relue.
`verify.ps1 -Installer` → **PASS** observé par le contrôleur sur `3056f32` : 530 tests réussis
(514 avant le lot), aucun échec, aucun ignoré, aucun avertissement, compilation
`wasm32-unknown-unknown` comprise, installateur fabriqué puis installé, réinstallé, ouvert sur
un dessin par son fichier et désinstallé. 47 secondes avec les caches chauds.
`packaging/out/Asciitect-Setup-0.1.0.exe` : 4 736 604 octets, SHA-256
`E1ED13C816361A5D048991895396A0B99B27B1753DDA53F8100FBB6806D02321`. Après le test, la machine
n'a ni dossier d'installation, ni raccourci, ni association.

**Ce que les relectures ont changé.**

- Tâche 3 : le script des crédits écrit dans ce plan avait deux défauts. L'ordre des crates
  suivait la langue de la machine (`bitflags` avant `bit-set`) : la comparaison octet par octet
  aurait échoué à tort ailleurs ; tri ordinal. Le contrôle des licences cherchait chaque texte
  dans le fichier entier : le texte d'une crate couvrait celui d'une autre ; chaque crate est
  maintenant jugée sur ses propres textes, les 13 crates qui n'en livrent aucun sont nommées
  dans une liste (une absente de la liste, ou une entrée devenue inutile, arrête la commande),
  une expression mal formée est refusée, et une table de 23 cas éprouve l'évaluateur à chaque
  lancement. Seconde ronde : une clause `WITH` avalait une parenthèse.
- Tâche 4 : le compilateur d'Inno Setup n'était cherché que dans le dossier de l'utilisateur ;
  une installation pour tous les utilisateurs aurait été déclarée absente. Le test arrête son
  propre programme avant de nettoyer, et une clé manquante donne son message à lui.
- Relecture d'ensemble : le test annonçait « aucune trace » sans vérifier que le dossier
  d'installation avait disparu, ni l'icône des fichiers, ni le nom du type ; ajoutés. Il prouve
  maintenant que le programme lancé a bien écrit dans son dossier de données d'essai, ce qui
  donne son sens à la comparaison des vraies données avant et après. `MinVersion=10.0` : un
  programme Rust 1.98 ne démarre pas sous Windows 7 ou 8.

**Arbitrages pris en route.**

| Arbitrage | Raison | Coût si c'est faux |
|---|---|---|
| La preuve que le test mord (étape 9) reste dans l'historique : un commit qui casse la recette, un commit qui l'annule | La fabrication refuse un arbre modifié ; prouver l'échec demande donc un commit | Deux commits de bruit, à fondre avant fusion si l'historique propre compte |
| Cette preuve relance la fabrication et le test seuls, pas toute la vérification deux fois | Le programme et son empreinte ne changent pas quand seule la recette change | Rien : la vérification complète a tourné sur le dernier commit |
| La vérification finale et cette section viennent après la relecture d'ensemble, pas avant | La vague de correction change le dernier commit | Rien |
| Le contrôle « arbre propre » et la recherche d'Inno Setup restent après la construction du programme final | Une minute d'attente avant un refus, contre un contrôle écrit deux fois | Une minute perdue sur un refus |
| Les deux correctifs mineurs du test (arrêt du programme, messages) sont passés avec le correctif important | Le test d'installation ne devait retourner sur la machine qu'une fois | Rien |
| Les lignes de co-auteur des commits nomment le modèle qui a écrit ; `258cafa` et `2828a87` portent « Opus » à tort, et `efde032` n'en a pas | Consigne corrigée en cours de route ; l'historique n'a pas été réécrit | Une attribution inexacte sur trois commits |
| Sonnet pour réaliser et relire (relecture d'ensemble comprise), haiku pour les re-relectures | Consigne de Mickaël pour ce projet | Une relecture d'ensemble moins fine |
| Travail dans l'arbre principal sur la branche, commits à chemins nommés | Une autre session écrit dans `docs/maquettes/` | Aucun fichier étranger n'a été ajouté |

**À régler avant la mise en ligne (morceau 5 c).**

- Les 13 crates qui ne livrent aucun texte de licence (egui, eframe, epaint, accesskit…)
  figurent dans les crédits avec leur nom, leur licence et leur adresse, sans ligne de
  copyright. Les licences MIT et Apache demandent que la mention voyage avec le programme :
  ajouter les auteurs déclarés ou le texte du dépôt d'origine avant le premier téléchargement
  public.
- Rendre le dépôt public est un geste de Mickaël, à ce moment-là.
- Un programme qui ne peut pas ouvrir sa fenêtre (machine sans OpenGL 2, bureau à distance) ne
  montre rien : comportement antérieur à ce lot, que l'installateur rend visible aux premiers
  utilisateurs.

**Reporté, sans urgence.**

- Trois tests de sauvegarde de secours (`recovery::tests`, attente de 3 s d'un fil de travail)
  ont échoué une fois sous charge pendant ce lot, puis réussi seuls et aux deux lancements
  complets suivants. Antérieurs à ce lot, non corrigés.
- `queued` ne retient qu'un dialogue : un second `fail` pendant qu'un premier attend
  l'écraserait (inatteignable aujourd'hui). Pas de test de `with_document` sur un nom de
  fichier nu.
- `check-identity.ps1` ne contrôle pas `LegalCopyright` ; `verify.ps1` suppose `target/debug`.
- Crédits : les crates de construction sont listées aussi ; `-Check` ne dit pas ce qui
  diffère ; coût du contrôle à chaque `verify.ps1` non mesuré à froid.
- Test d'installation : la lecture de `.Path` et l'attente dans le nettoyage ne sont pas
  gardées ; `git status` en échec vaut « arbre propre » ; la version du `Cargo.toml` est lue
  par la même expression dans trois scripts ; l'identifiant et le type sont écrits dans la
  recette et dans le test.
- Le contrôle du dossier de données d'essai dépend du nom `session-*.lock` du code de
  récupération : s'il change, le test doit suivre.

**Limite d'usage à connaître.** Dès qu'Asciitect est installé pour de bon sur cette machine,
`verify.ps1 -Installer` refuse de tourner (« This test needs a machine without Asciitect ») :
c'est voulu, il ne doit pas abîmer une vraie installation. Le désinstaller avant une sortie.
`verify.ps1` sans option n'est pas concerné.

**À regarder à l'œil par Mickaël** (seuls contrôles non automatisés) :

- lancer `packaging/out/Asciitect-Setup-0.1.0.exe` à la main : l'avertissement de Windows, les
  deux écrans en anglais, la case de lancement ;
- l'icône des fichiers `.asciitect` dans l'Explorateur, le double-clic sur un vrai dessin, puis
  sur un second (seconde fenêtre) ;
- le nom « Asciitect » dans le gestionnaire des tâches et dans « Ouvrir avec » ;
- relancer l'installateur pendant qu'Asciitect est ouvert : il demande de le fermer, sans
  forcer ;
- la désinstallation depuis les Paramètres de Windows.
