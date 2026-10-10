# Export texte brut — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** exporter l'image courante en fichier `.txt` depuis le dialogue d'export, en disant
ce qui est perdu, et faire passer PNG, GIF et texte par une seule écriture protégée.

**Architecture :** la règle « une case → un caractère » vit dans `asciitect_core` et sert à
la fois à la copie de sélection et à l'export. `asciitect_io` assemble le texte d'une frame.
`asciitect_app` l'affiche dans le dialogue et l'enregistre par la même fonction que le PNG
et le GIF.

**Outils :** Rust 1.98, egui/eframe 0.36.2, egui_kittest 0.36.2. Aucune nouvelle dépendance.

**Spec :** `docs/superpowers/specs/2026-10-02-asciitect-design.md`, section « Détail du lot 4
— export texte ». La lire avant de commencer une tâche.

**Branche :** `lot4-export-texte`.

## Contraintes globales

- Aucune nouvelle dépendance, aucun changement du format de projet ni de `.asciifont`.
- Interface en anglais ; documentation en français ; code et commentaires en anglais.
- Le fichier écrit est en UTF-8 sans BOM, fins de ligne LF, un saut de ligne final.
- Un glyphe sans caractère utilisable s'écrit `?`.
- Le format s'appelle `TXT` dans le dialogue ; l'action de la barre s'appelle `Export…`
  (un seul caractère `…`, U+2026).
- Tout doit compiler pour `wasm32-unknown-unknown` ; l'écriture de fichier reste réservée
  au bureau.
- Commenter comme le code voisin : une phrase de rôle par fonction publique, rien de plus.
- `cargo` ne se lance jamais depuis Git Bash, et jamais directement depuis l'outil
  PowerShell. Toujours par cette forme, depuis l'outil PowerShell, à la racine du dépôt :

  ```powershell
  cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -Command "". .\scripts\toolchain.ps1; cargo test -p asciitect_core --locked plain_text"" > %TEMP%\asciitect-test.txt 2>&1"; Get-Content "$env:TEMP\asciitect-test.txt" -Tail 25
  ```

  Seule la partie `cargo …` change d'une étape à l'autre ; les étapes ci-dessous ne donnent
  que cette partie.

## Points de relecture

Entrées que la spec ne détaille pas et qui feraient mal à l'usage, de la plus probable à la
moins probable. Chacune a son test dans la tâche indiquée.

1. La personne annule le choix du fichier : rien n'est écrit, aucune erreur, le dialogue se
   ferme (tâche 4).
2. La destination ne peut pas être écrite (dossier disparu) : un message nomme le fichier,
   aucun fichier partiel ni temporaire ne reste (tâches 3 et 4).
3. Aller-retour PNG → TXT → GIF → PNG : chaque aperçu revient, l'échelle est conservée
   (tâche 4).
4. Un dessin bien plus grand que le dialogue, jusqu'à 1024 × 1024 : l'export aboutit, seules
   les lignes visibles sont construites, les boutons restent dans la plus petite fenêtre
   (tâches 2 et 4).
5. Une police dont un glyphe déclare un saut de ligne ou une tabulation comme caractère
   (fichier `.asciifont` retouché à la main) : écrit `?` et compté, la grille reste entière
   (tâches 1 et 2).

---

### Task 1: la règle « une case → un caractère » dans le noyau

**Fichiers :**
- Créer : `crates/asciitect_core/src/plain_text.rs`
- Modifier : `crates/asciitect_core/src/lib.rs` (liste des modules et des exports)
- Modifier : `crates/asciitect_core/src/session/selection.rs` (`clipboard_text`, vers la ligne 352)

**Interfaces :**
- Consomme : `Cell`, `Font`, `Glyph::ch()` existants.
- Produit : `asciitect_core::cell_char(font: &Font, cell: Cell) -> Option<char>` et
  `asciitect_core::NO_CHARACTER: char` (`'?'`).

- [ ] **Étape 1 : écrire le module avec ses tests et une fonction encore fausse**

Créer `crates/asciitect_core/src/plain_text.rs` :

```rust
//! Cells read as plain characters, for the clipboard and the text export.

use crate::{Cell, Font};

/// Written in place of a glyph that has no usable character.
pub const NO_CHARACTER: char = '?';

/// The character a cell reads as: a space without ink, otherwise its glyph's character.
/// `None` when the glyph has no character, or one that would break a line of text.
pub fn cell_char(_font: &Font, _cell: Cell) -> Option<char> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ColorId, GlyphId, Ink};

    fn inked(glyph: GlyphId) -> Cell {
        Cell {
            ink: Some(Ink {
                glyph,
                fg: ColorId(0),
            }),
            bg: None,
        }
    }

    #[test]
    fn a_cell_reads_as_a_space_its_character_or_nothing() {
        let mut font = Font::new(1, 1).unwrap();
        let a = font.push(Some('A'), vec![true]).unwrap();
        let invented = font.push(None, vec![true]).unwrap();
        assert_eq!(cell_char(&font, Cell::EMPTY), Some(' '));
        assert_eq!(cell_char(&font, inked(a)), Some('A'));
        assert_eq!(cell_char(&font, inked(invented)), None);
        assert_eq!(cell_char(&font, inked(GlyphId(99))), None, "not in the font");
    }

    #[test]
    fn a_background_alone_reads_as_a_space() {
        let font = Font::new(1, 1).unwrap();
        let cell = Cell {
            ink: None,
            bg: Some(ColorId(1)),
        };
        assert_eq!(cell_char(&font, cell), Some(' '));
    }

    #[test]
    fn a_control_character_counts_as_no_character() {
        let mut font = Font::new(1, 1).unwrap();
        let newline = font.push(Some('\n'), vec![true]).unwrap();
        let tab = font.push(Some('\t'), vec![true]).unwrap();
        assert_eq!(cell_char(&font, inked(newline)), None);
        assert_eq!(cell_char(&font, inked(tab)), None);
    }
}
```

Dans `crates/asciitect_core/src/lib.rs`, ajouter `mod plain_text;` après `mod op;`, et
`pub use plain_text::{NO_CHARACTER, cell_char};` après la ligne `pub use op::…`.

- [ ] **Étape 2 : lancer les tests et les voir échouer**

`cargo test -p asciitect_core --locked plain_text`
Attendu : `a_cell_reads_as_a_space_its_character_or_nothing` et
`a_background_alone_reads_as_a_space` échouent (`left: None`) ; le troisième passe déjà.

- [ ] **Étape 3 : écrire la vraie fonction**

Remplacer le corps de `cell_char` :

```rust
pub fn cell_char(font: &Font, cell: Cell) -> Option<char> {
    let Some(ink) = cell.ink else {
        return Some(' ');
    };
    font.get(ink.glyph)?.ch().filter(|ch| !ch.is_control())
}
```

- [ ] **Étape 4 : faire lire le presse-papiers par la même règle**

Dans `crates/asciitect_core/src/session/selection.rs`, remplacer `clipboard_text` et son
commentaire par :

```rust
    /// The clipboard as text, one line per row, each cell read by `cell_char`; a glyph
    /// without a usable character shows as `NO_CHARACTER`. `None` when it is empty.
    pub fn clipboard_text(&self) -> Option<String> {
        let clip = self.clipboard.as_ref()?;
        let rows: Vec<String> = clip
            .cells
            .chunks((clip.w as usize).max(1))
            .map(|row| {
                row.iter()
                    .map(|&cell| crate::cell_char(&clip.font, cell).unwrap_or(crate::NO_CHARACTER))
                    .collect()
            })
            .collect();
        Some(rows.join("\n"))
    }
```

- [ ] **Étape 5 : lancer tout le noyau**

`cargo test -p asciitect_core --locked`
Attendu : tout passe, dont les tests existants du presse-papiers
(`session.rs`, `tests/clipboard_glyphs.rs`), inchangés.

- [ ] **Étape 6 : commit**

```bash
git add crates/asciitect_core/src/plain_text.rs crates/asciitect_core/src/lib.rs crates/asciitect_core/src/session/selection.rs
git commit -m "feat(core): one rule reads a cell as a plain character"
```

---

### Task 2: le texte d'une frame dans `asciitect_io`

**Fichiers :**
- Créer : `crates/asciitect_io/src/export_text.rs`
- Modifier : `crates/asciitect_io/src/lib.rs`
- Créer : `crates/asciitect_io/tests/text_export.rs`

**Interfaces :**
- Consomme : `asciitect_core::{cell_char, NO_CHARACTER}` (tâche 1), `Document::flatten(frame)
  -> Option<Grid>`, `ExportError::NoSuchFrame` existant.
- Produit : `asciitect_io::export_text(doc: &Document, frame: usize) -> Result<TextExport,
  ExportError>` et `asciitect_io::TextExport { pub text: String, pub without_character: usize }`.

- [ ] **Étape 1 : écrire les tests**

Créer `crates/asciitect_io/tests/text_export.rs` :

```rust
//! The plain text export: characters only, one line per row.

use asciitect_core::{Cell, ColorId, Document, Font, GlyphId, Ink, Session};
use asciitect_io::{ExportError, export_text};

/// A 1 x 1 pixel font with a few characters and one invented glyph without a character.
fn font() -> (Font, GlyphId) {
    let mut font = Font::new(1, 1).unwrap();
    for ch in ['A', 'B', '?', 'é', '█'] {
        font.push(Some(ch), vec![true]).unwrap();
    }
    let invented = font.push(None, vec![true]).unwrap();
    (font, invented)
}

fn glyph(id: GlyphId) -> Cell {
    Cell {
        ink: Some(Ink {
            glyph: id,
            fg: ColorId(0),
        }),
        bg: None,
    }
}

fn ink(doc: &Document, ch: char) -> Cell {
    glyph(doc.font.by_char(ch).unwrap())
}

fn put(doc: &mut Document, layer: usize, frame: usize, x: i32, y: i32, cell: Cell) {
    doc.cel_mut(layer, frame).unwrap().set(x, y, cell).unwrap();
}

#[test]
fn a_cell_is_written_as_a_space_its_character_or_a_question_mark() {
    let (font, invented) = font();
    let mut doc = Document::new(4, 1, font).unwrap();
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, 0, 2, 0, glyph(invented));
    put(&mut doc, 0, 0, 3, 0, b);
    let export = export_text(&doc, 0).unwrap();
    assert_eq!(export.text, "A ?B\n");
    assert_eq!(export.without_character, 1);
}

#[test]
fn a_real_question_mark_is_not_counted() {
    let (font, _) = font();
    let mut doc = Document::new(2, 1, font).unwrap();
    let (a, question) = (ink(&doc, 'A'), ink(&doc, '?'));
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, 0, 1, 0, question);
    let export = export_text(&doc, 0).unwrap();
    assert_eq!(export.text, "A?\n");
    assert_eq!(export.without_character, 0);
}

#[test]
fn a_glyph_without_a_character_at_the_end_of_a_line_is_kept() {
    let (font, invented) = font();
    let mut doc = Document::new(3, 1, font).unwrap();
    let a = ink(&doc, 'A');
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, 0, 1, 0, glyph(invented));
    assert_eq!(export_text(&doc, 0).unwrap().text, "A?\n");
}

#[test]
fn a_control_character_is_written_as_a_question_mark_and_counted() {
    let (mut font, _) = font();
    let newline = font.push(Some('\n'), vec![true]).unwrap();
    let mut doc = Document::new(3, 1, font).unwrap();
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, 0, 1, 0, glyph(newline));
    put(&mut doc, 0, 0, 2, 0, b);
    let export = export_text(&doc, 0).unwrap();
    assert_eq!(export.text, "A?B\n");
    assert_eq!(export.without_character, 1);
}

#[test]
fn the_top_glyph_wins_and_a_background_hides_what_is_below() {
    let (font, _) = font();
    let mut doc = Document::new(3, 1, font).unwrap();
    let top = doc.add_layer("Top");
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    for x in 0..3 {
        put(&mut doc, 0, 0, x, 0, a);
    }
    put(&mut doc, top, 0, 0, 0, b);
    let background = Cell {
        ink: None,
        bg: Some(ColorId(1)),
    };
    put(&mut doc, top, 0, 1, 0, background);
    assert_eq!(export_text(&doc, 0).unwrap().text, "B A\n");
}

#[test]
fn a_hidden_layer_is_not_written() {
    let (font, _) = font();
    let mut doc = Document::new(2, 1, font).unwrap();
    let top = doc.add_layer("Top");
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    put(&mut doc, 0, 0, 1, 0, a);
    put(&mut doc, top, 0, 0, 0, b);
    doc.layer_mut(top).unwrap().visible = false;
    assert_eq!(export_text(&doc, 0).unwrap().text, " A\n");
}

#[test]
fn the_requested_frame_is_written() {
    let (font, _) = font();
    let mut doc = Document::new(1, 1, font).unwrap();
    let second = doc.add_frame(100);
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, second, 0, 0, b);
    assert_eq!(export_text(&doc, second).unwrap().text, "B\n");
    assert_eq!(export_text(&doc, 2), Err(ExportError::NoSuchFrame));
}

#[test]
fn trailing_blanks_go_and_leading_blanks_stay() {
    let (font, _) = font();
    let mut doc = Document::new(4, 5, font).unwrap();
    let (a, b) = (ink(&doc, 'A'), ink(&doc, 'B'));
    put(&mut doc, 0, 0, 1, 1, a);
    put(&mut doc, 0, 0, 0, 3, b);
    assert_eq!(export_text(&doc, 0).unwrap().text, "\n A\n\nB\n");
}

#[test]
fn an_empty_drawing_gives_an_empty_text() {
    let (font, _) = font();
    let doc = Document::new(3, 2, font).unwrap();
    let export = export_text(&doc, 0).unwrap();
    assert_eq!(export.text, "");
    assert_eq!(export.without_character, 0);
}

#[test]
fn the_text_is_utf8_with_line_feeds_only() {
    let (font, _) = font();
    let mut doc = Document::new(2, 2, font).unwrap();
    let cells = [ink(&doc, 'é'), ink(&doc, '█'), ink(&doc, 'A'), ink(&doc, 'B')];
    for (index, cell) in cells.into_iter().enumerate() {
        put(&mut doc, 0, 0, index as i32 % 2, index as i32 / 2, cell);
    }
    let text = export_text(&doc, 0).unwrap().text;
    assert_eq!(text.as_bytes(), "é█\nAB\n".as_bytes());
    assert!(!text.contains('\r'));
    assert!(!text.starts_with('\u{feff}'));
    assert!(text.ends_with('\n') && !text.ends_with("\n\n"));
}

#[test]
fn copying_everything_gives_the_same_text_as_the_export() {
    let (font, invented) = font();
    let mut doc = Document::new(2, 2, font).unwrap();
    let cells = [ink(&doc, 'A'), glyph(invented), ink(&doc, '?'), ink(&doc, 'B')];
    for (index, cell) in cells.into_iter().enumerate() {
        put(&mut doc, 0, 0, index as i32 % 2, index as i32 / 2, cell);
    }
    let mut session = Session::new(doc.clone());
    session.select_all();
    session.copy();
    let copied = session.clipboard_text().unwrap();
    assert_eq!(copied, "A?\n?B");
    assert_eq!(export_text(&doc, 0).unwrap().text, format!("{copied}\n"));
}

#[test]
fn the_largest_canvas_exports_every_row() {
    let (font, _) = font();
    let mut doc = Document::new(1024, 1024, font).unwrap();
    let a = ink(&doc, 'A');
    put(&mut doc, 0, 0, 0, 0, a);
    put(&mut doc, 0, 0, 1023, 1023, a);
    let text = export_text(&doc, 0).unwrap().text;
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 1024);
    assert_eq!(lines[0], "A");
    assert_eq!(lines[1023].len(), 1024);
    assert!(lines[1023].ends_with('A'));
}
```

- [ ] **Étape 2 : les voir échouer**

`cargo test -p asciitect_io --locked --test text_export`
Attendu : erreur de compilation, `export_text` introuvable dans `asciitect_io`.

- [ ] **Étape 3 : écrire l'export**

Créer `crates/asciitect_io/src/export_text.rs` :

```rust
//! One frame as plain text: characters only, without colors or glyph drawings.

use asciitect_core::{Document, NO_CHARACTER, cell_char};

use crate::ExportError;

/// The text of a frame, and how much of the drawing it could not carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextExport {
    /// One line per row, `\n` after every line; empty for an empty drawing.
    pub text: String,
    /// Cells whose glyph has no usable character, written as `NO_CHARACTER`.
    pub without_character: usize,
}

/// Writes one frame, visible layers merged, as lines of characters.
///
/// Spaces at the end of a line and empty lines at the end are dropped; those at the
/// start stay, since they place the drawing.
pub fn export_text(doc: &Document, frame: usize) -> Result<TextExport, ExportError> {
    let grid = doc.flatten(frame).ok_or(ExportError::NoSuchFrame)?;
    let mut without_character = 0;
    let mut lines: Vec<String> = grid
        .cells()
        .chunks(grid.cols() as usize)
        .map(|row| {
            let line: String = row
                .iter()
                .map(|&cell| {
                    cell_char(&doc.font, cell).unwrap_or_else(|| {
                        without_character += 1;
                        NO_CHARACTER
                    })
                })
                .collect();
            line.trim_end_matches(' ').to_owned()
        })
        .collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    let mut text = lines.join("\n");
    if !text.is_empty() {
        text.push('\n');
    }
    Ok(TextExport {
        text,
        without_character,
    })
}
```

Dans `crates/asciitect_io/src/lib.rs`, ajouter `mod export_text;` après `mod export;`, et
`pub use export_text::{TextExport, export_text};` après la ligne `pub use export::…`.

- [ ] **Étape 4 : les voir passer**

`cargo test -p asciitect_io --locked --test text_export`
Attendu : 12 tests réussis.

- [ ] **Étape 5 : commit**

```bash
git add crates/asciitect_io/src/export_text.rs crates/asciitect_io/src/lib.rs crates/asciitect_io/tests/text_export.rs
git commit -m "feat(io): export one frame as plain text"
```

---

### Task 3: une seule écriture protégée pour les trois formats

**Fichiers :**
- Modifier : `crates/asciitect_app/src/files.rs`
- Modifier : `crates/asciitect_app/src/shortcuts.rs` (ligne 98, le libellé de `Action::Export`)
- Modifier : `crates/asciitect_app/tests/files.rs` (lignes 219 et 242)

**Interfaces :**
- Consomme : `asciitect_io::save_bytes_atomic(path: &Path, bytes: &[u8]) -> io::Result<()>`.
- Produit : `Editor::export_text(&self, path: &Path, text: &str) -> Result<(), String>`,
  `files::TEXT_EXTENSION: &str` (`"txt"`), `Picker::save_text(&self, suggested_name: &str)
  -> Option<PathBuf>` (rend `None` par défaut), le libellé `Action::Export.label() == "Export…"`.
  `Editor::export_png` et `Editor::export_gif_bytes` gardent leur signature.

- [ ] **Étape 1 : écrire les tests de l'écriture**

Dans le module `tests` de `crates/asciitect_app/src/files.rs`, ajouter :

```rust
    #[test]
    fn no_export_writes_over_a_project() {
        let dir = tempfile::tempdir().unwrap();
        let other = dir.path().join("other.asciitect");
        std::fs::write(&other, "original").unwrap();
        let editor = Editor::blank(5, 3).unwrap();
        for result in [
            editor.export_png(&other, 1),
            editor.export_gif_bytes(&other, b"GIF89a"),
            editor.export_text(&other, "A\n"),
        ] {
            let error = result.unwrap_err();
            assert!(error.contains("refusing"), "{error}");
            assert!(error.contains("other.asciitect"), "{error}");
        }
        assert_eq!(std::fs::read(&other).unwrap(), b"original");
    }

    #[test]
    fn an_export_replaces_an_existing_file_whole() {
        let dir = tempfile::tempdir().unwrap();
        let editor = Editor::blank(5, 3).unwrap();
        let png = dir.path().join("frame.png");
        std::fs::write(&png, vec![7u8; 100_000]).unwrap();
        editor.export_png(&png, 2).unwrap();
        let expected = export_png(editor.session.doc(), 0, 2).unwrap();
        assert_eq!(std::fs::read(&png).unwrap(), expected);
        let text = dir.path().join("frame.txt");
        std::fs::write(&text, "a much longer text than the new one").unwrap();
        editor.export_text(&text, "A\n").unwrap();
        assert_eq!(std::fs::read(&text).unwrap(), b"A\n");
    }

    #[test]
    fn an_export_that_cannot_be_written_names_the_file_and_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let editor = Editor::blank(5, 3).unwrap();
        let path = dir.path().join("missing").join("art.txt");
        let error = editor.export_text(&path, "A\n").unwrap_err();
        assert!(error.contains("art.txt"), "{error}");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
```

Dans `crates/asciitect_app/tests/files.rs`, remplacer les deux `press(&mut window, "Export PNG");`
par `press(&mut window, "Export…");`.

- [ ] **Étape 2 : les voir échouer**

`cargo test -p asciitect_app --locked --lib files`
Attendu : erreur de compilation, `export_text` introuvable sur `Editor`.

- [ ] **Étape 3 : écrire l'écriture commune**

Dans `crates/asciitect_app/src/files.rs` :

1. Remplacer l'import par
   `use asciitect_io::{export_png, read_project, save_atomic, save_bytes_atomic, write_project};`
2. Ajouter sous `PNG_EXTENSION` : `pub const TEXT_EXTENSION: &str = "txt";`
3. Dans le trait `Picker`, après `save_gif` :

```rust
    fn save_text(&self, _suggested_name: &str) -> Option<PathBuf> {
        None
    }
```

4. Dans `impl Picker for NativePicker`, après `save_png` :

```rust
    fn save_text(&self, suggested_name: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_file_name(format!("{suggested_name}.{TEXT_EXTENSION}"))
            .add_filter("Plain text", &[TEXT_EXTENSION])
            .save_file()
    }
```

5. Remplacer `export_gif_bytes` et `export_png` (le reste de `impl Editor` ne change pas) par :

```rust
    /// Writes an export through a temporary file. Never writes over a project.
    fn write_export(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        let is_project = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case(PROJECT_EXTENSION));
        let is_current = self.path.as_ref().is_some_and(|project| {
            matches!((path.canonicalize(), project.canonicalize()), (Ok(a), Ok(b)) if a == b)
        });
        if is_project || is_current {
            return Err(about(path, "refusing to overwrite a project"));
        }
        save_bytes_atomic(path, bytes).map_err(|error| about(path, error))
    }

    /// Saves the bytes used by the GIF preview without re-encoding the document.
    pub fn export_gif_bytes(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        self.write_export(path, bytes)
    }

    /// Saves the text shown by the export preview.
    pub fn export_text(&self, path: &Path, text: &str) -> Result<(), String> {
        self.write_export(path, text.as_bytes())
    }

    /// Writes the current frame as a PNG.
    pub fn export_png(&self, path: &Path, scale: u32) -> Result<(), String> {
        let doc = self.session.doc();
        let png = export_png(doc, self.session.frame(), scale).map_err(|e| e.to_string())?;
        self.write_export(path, &png)
    }
```

`export_gif_bytes` reste avant `open`, `export_text` et `export_png` après `save`, comme
aujourd'hui.

- [ ] **Étape 4 : renommer l'action**

Dans `crates/asciitect_app/src/shortcuts.rs`, remplacer `Self::Export => "Export PNG",` par
`Self::Export => "Export…",`.

- [ ] **Étape 5 : lancer les tests du crate**

`cargo test -p asciitect_app --locked`
Attendu : tout passe, dont `export_refuses_to_replace_the_project`,
`export_writes_the_frame_at_the_chosen_scale`, `an_export_too_large_explains_and_writes_nothing`
et `prepared_gif_cannot_overwrite_a_project_even_when_untitled`.

- [ ] **Étape 6 : commit**

```bash
git add crates/asciitect_app/src/files.rs crates/asciitect_app/src/shortcuts.rs crates/asciitect_app/tests/files.rs
git commit -m "fix(app): every export writes through the protected path"
```

---

### Task 4: le format TXT dans le dialogue d'export

**Fichiers :**
- Créer : `crates/asciitect_app/src/dialogs/text_export.rs`
- Modifier : `crates/asciitect_app/src/dialogs.rs` (`Dialog::Export`, `Answer`, `show`, `export`)
- Modifier : `crates/asciitect_app/src/dialogs/gif_export.rs` (retirer le champ `enabled`)
- Modifier : `crates/asciitect_app/src/app.rs` (`answer`, `export_text` bureau et web)
- Modifier : `crates/asciitect_app/tests/gif_export.rs` (ligne 79)
- Créer : `crates/asciitect_app/tests/text_export.rs`

**Interfaces :**
- Consomme : `asciitect_io::export_text` et `TextExport` (tâche 2) ; `Editor::export_text`,
  `Picker::save_text`, `files::TEXT_EXTENSION` (tâche 3).
- Produit : `dialogs::ExportFormat { Png, Gif, Text }` ; `Dialog::Export { format, scale,
  frame_px, preview, gif, text }` ; `dialogs::TextExportDialog` avec
  `prepared_text(&self) -> Option<&str>` ; `Answer::ExportText { text: Arc<str> }`.

- [ ] **Étape 1 : écrire les tests d'interface**

Créer `crates/asciitect_app/tests/text_export.rs` :

```rust
mod common;

use std::path::PathBuf;

use asciitect_app::dialogs::{Dialog, ExportFormat};
use asciitect_app::{App, editor::Editor, files::Picker, shortcuts::Action};
use asciitect_core::{Cell, ColorId, Document, Ink};
use asciitect_io::default_font;
use common::*;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

/// Answers the text file dialog; `None` is a cancelled dialog.
struct Destination(Option<PathBuf>);
impl Picker for Destination {
    fn open_project(&self) -> Option<PathBuf> {
        None
    }
    fn save_project(&self, _: &str) -> Option<PathBuf> {
        None
    }
    fn save_png(&self, _: &str) -> Option<PathBuf> {
        None
    }
    fn save_text(&self, _: &str) -> Option<PathBuf> {
        self.0.clone()
    }
}

/// Writes `text` on one row of the first layer and frame.
fn write(doc: &mut Document, x: i32, y: i32, text: &str) {
    for (offset, ch) in text.chars().enumerate() {
        let cell = Cell {
            ink: Some(Ink {
                glyph: doc.font.by_char(ch).unwrap(),
                fg: ColorId(0),
            }),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(x + offset as i32, y, cell);
    }
}

/// "Hi!" on the first row and "ok" on the third.
fn greeting() -> Document {
    let mut doc = Document::new(6, 4, default_font()).unwrap();
    write(&mut doc, 0, 0, "Hi!");
    write(&mut doc, 0, 2, "ok");
    doc
}

fn window_exporting(doc: Document, destination: Option<PathBuf>) -> Window {
    let mut app = App::new();
    app.editor = Editor::new(doc);
    app.picker = Box::new(Destination(destination));
    let mut window = window_of(app);
    window.state_mut().perform(Action::Export);
    window.run();
    window
}

fn choose(window: &mut Window, format: &str) {
    window.get_by_role_and_label(Role::Button, format).click();
    window.run_steps(3);
}

fn prepared(window: &Window) -> String {
    let Some(Dialog::Export { text, .. }) = &window.state().dialog else {
        panic!("export dialog missing");
    };
    text.prepared_text().unwrap().to_owned()
}

#[test]
fn the_text_format_previews_and_saves_the_same_text() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.txt");
    let mut window = window_exporting(greeting(), Some(path.clone()));
    assert!(window.query_all_by_label("Scale").count() > 0);
    choose(&mut window, "TXT");
    assert!(matches!(
        &window.state().dialog,
        Some(Dialog::Export {
            format: ExportFormat::Text,
            ..
        })
    ));
    assert_eq!(window.query_all_by_label("Scale").count(), 0);
    window.get_by_label("Hi!");
    window.get_by_label("ok");
    window.get_by_label_contains("Characters only");
    window.get_by_label("8 bytes");
    assert_eq!(window.query_all_by_label_contains("written as").count(), 0);
    let shown = prepared(&window);
    assert_eq!(shown, "Hi!\n\nok\n");
    choose(&mut window, "Export");
    assert!(window.state().dialog.is_none());
    assert_eq!(std::fs::read(&path).unwrap(), shown.as_bytes());
}

#[test]
fn glyphs_without_a_character_are_counted_and_written_as_question_marks() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("art.txt");
    let mut doc = Document::new(3, 1, default_font()).unwrap();
    write(&mut doc, 0, 0, "A");
    write(&mut doc, 2, 0, "?");
    let bits = vec![true; (doc.font.cell_w() * doc.font.cell_h()) as usize];
    let invented = doc.font.push(None, bits).unwrap();
    let cell = Cell {
        ink: Some(Ink {
            glyph: invented,
            fg: ColorId(0),
        }),
        bg: None,
    };
    doc.cel_mut(0, 0).unwrap().set(1, 0, cell);
    let mut window = window_exporting(doc, Some(path.clone()));
    choose(&mut window, "TXT");
    window.get_by_label("Glyphs without a character: 1 cell(s), written as ?");
    choose(&mut window, "Export");
    assert_eq!(std::fs::read(&path).unwrap(), b"A??\n");
}

#[test]
fn an_extension_is_added_to_a_bare_name() {
    let dir = tempfile::tempdir().unwrap();
    let mut window = window_exporting(greeting(), Some(dir.path().join("art")));
    choose(&mut window, "TXT");
    choose(&mut window, "Export");
    assert_eq!(
        std::fs::read(dir.path().join("art.txt")).unwrap(),
        b"Hi!\n\nok\n"
    );
}

#[test]
fn cancelling_the_file_dialog_writes_nothing_and_shows_no_error() {
    let mut window = window_exporting(greeting(), None);
    choose(&mut window, "TXT");
    choose(&mut window, "Export");
    assert!(window.state().dialog.is_none());
}

#[test]
fn a_destination_that_cannot_be_written_shows_an_error_naming_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing").join("art.txt");
    let mut window = window_exporting(greeting(), Some(path));
    choose(&mut window, "TXT");
    choose(&mut window, "Export");
    assert!(matches!(
        &window.state().dialog,
        Some(Dialog::Error(message)) if message.contains("art.txt")
    ));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn an_empty_frame_says_the_file_will_be_empty() {
    let doc = Document::new(6, 4, default_font()).unwrap();
    let mut window = window_exporting(doc, None);
    choose(&mut window, "TXT");
    window.get_by_label_contains("frame is empty");
    window.get_by_label("0 bytes");
}

#[test]
fn switching_formats_keeps_each_preview_and_the_scale() {
    let mut window = window_exporting(greeting(), None);
    if let Some(Dialog::Export { scale, .. }) = &mut window.state_mut().dialog {
        *scale = 2;
    }
    window.run();
    choose(&mut window, "TXT");
    window.get_by_label("Hi!");
    assert!(window.query_by_label("PNG preview").is_none());
    choose(&mut window, "GIF");
    assert_eq!(window.query_all_by_label("Hi!").count(), 0);
    choose(&mut window, "PNG");
    assert!(window.query_by_label("PNG preview").is_some());
    assert!(matches!(
        &window.state().dialog,
        Some(Dialog::Export {
            format: ExportFormat::Png,
            scale: 2,
            ..
        })
    ));
    choose(&mut window, "TXT");
    window.get_by_label("Hi!");
}

#[test]
fn only_the_visible_lines_of_a_tall_drawing_are_built() {
    let mut doc = Document::new(4, 400, default_font()).unwrap();
    for y in 0..400 {
        write(&mut doc, 0, y, &format!("r{y:03}"));
    }
    let mut window = window_exporting(doc, None);
    choose(&mut window, "TXT");
    assert_eq!(window.query_all_by_label("r000").count(), 1);
    assert_eq!(window.query_all_by_label("r399").count(), 0);
    assert!(prepared(&window).ends_with("r399\n"));
}

#[test]
fn the_text_format_fits_the_smallest_window() {
    use asciitect_app::layout::MIN_WINDOW;
    use eframe::egui::vec2;
    let mut doc = Document::new(300, 100, default_font()).unwrap();
    for y in 0..100 {
        write(&mut doc, 0, y, &"x".repeat(300));
    }
    let mut app = App::new();
    app.editor = Editor::new(doc);
    let mut window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    window.state_mut().perform(Action::Export);
    window.run();
    choose(&mut window, "TXT");
    for label in ["TXT", "Export", "Cancel"] {
        let rect = window.get_by_role_and_label(Role::Button, label).rect();
        assert!(
            rect.min.x >= 0.0
                && rect.min.y >= 0.0
                && rect.max.x <= MIN_WINDOW[0]
                && rect.max.y <= MIN_WINDOW[1],
            "{label}: {rect:?}"
        );
    }
}
```

Dans `crates/asciitect_app/tests/gif_export.rs`, remplacer la ligne 79 par :

```rust
    assert!(matches!(
        &window.state().dialog,
        Some(Dialog::Export {
            format: asciitect_app::dialogs::ExportFormat::Gif,
            ..
        })
    ));
```

- [ ] **Étape 2 : les voir échouer**

`cargo test -p asciitect_app --locked --test text_export`
Attendu : erreur de compilation, `ExportFormat` introuvable dans `asciitect_app::dialogs`.

- [ ] **Étape 3 : écrire le volet texte du dialogue**

Créer `crates/asciitect_app/src/dialogs/text_export.rs` :

```rust
//! ROLE: Hold the plain text of one export dialog and show it as it will be written.
//! INVARIANTS: The text is prepared once; Export saves these same bytes.

use std::ops::Range;
use std::sync::Arc;

use asciitect_core::{Document, NO_CHARACTER};
use asciitect_io::export_text;
use eframe::egui::{Label, RichText, ScrollArea, TextStyle, TextWrapMode, Ui};

/// Size, in points, the scrolling preview may take.
const PREVIEW: (f32, f32) = (420.0, 200.0);

pub struct TextExportDialog {
    prepared: Result<Prepared, String>,
}

struct Prepared {
    text: Arc<str>,
    /// Where each line sits in `text`, without its line break.
    lines: Vec<Range<usize>>,
    without_character: usize,
}

impl TextExportDialog {
    pub(super) fn new(doc: &Document, frame: usize) -> Self {
        let prepared = export_text(doc, frame)
            .map(|export| {
                let mut lines = Vec::new();
                let mut start = 0;
                for line in export.text.lines() {
                    lines.push(start..start + line.len());
                    start += line.len() + 1;
                }
                Prepared {
                    text: Arc::from(export.text),
                    lines,
                    without_character: export.without_character,
                }
            })
            .map_err(|error| error.to_string());
        Self { prepared }
    }

    /// The text Export saves, when it could be prepared.
    pub fn prepared_text(&self) -> Option<&str> {
        self.prepared.as_ref().ok().map(|ready| ready.text.as_ref())
    }

    pub(super) fn text(&self) -> Option<Arc<str>> {
        self.prepared.as_ref().ok().map(|ready| ready.text.clone())
    }

    /// Files are written by the desktop app only (lot 5 brings them to the browser).
    pub(super) fn can_save(&self) -> bool {
        self.prepared.is_ok() && cfg!(not(target_arch = "wasm32"))
    }

    pub(super) fn show(&self, ui: &mut Ui) {
        let ready = match &self.prepared {
            Ok(ready) => ready,
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        ui.label("Characters only: colors and glyph drawings are not exported.");
        ui.label("Readers see it in their own font.");
        if ready.without_character > 0 {
            ui.label(format!(
                "Glyphs without a character: {} cell(s), written as {NO_CHARACTER}",
                ready.without_character
            ));
        }
        if ready.lines.is_empty() {
            ui.weak("The frame is empty: the file will be empty.");
        } else {
            let row_height = ui.text_style_height(&TextStyle::Monospace);
            ScrollArea::both()
                .id_salt("text-export-preview")
                .max_width(PREVIEW.0)
                .max_height(PREVIEW.1)
                .show_rows(ui, row_height, ready.lines.len(), |ui, rows| {
                    for row in rows {
                        let line = &ready.text[ready.lines[row].clone()];
                        // An empty label has no height: a space keeps every row the same.
                        let shown = if line.is_empty() { " " } else { line };
                        ui.add(
                            Label::new(RichText::new(shown).monospace())
                                .wrap_mode(TextWrapMode::Extend),
                        );
                    }
                });
        }
        ui.label(format!("{} bytes", ready.text.len()));
        if cfg!(target_arch = "wasm32") {
            ui.label("File export is available in the desktop app.");
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::dialogs::Dialog;
    use asciitect_core::{Cell, ColorId, Document, Font, Ink};

    #[test]
    fn the_dialog_prepares_the_text_of_the_requested_frame() {
        let mut font = Font::new(1, 1).unwrap();
        let a = font.push(Some('A'), vec![true]).unwrap();
        let b = font.push(Some('B'), vec![true]).unwrap();
        let mut doc = Document::new(1, 1, font).unwrap();
        doc.add_frame(100);
        for (frame, glyph) in [(0, a), (1, b)] {
            let cell = Cell {
                ink: Some(Ink {
                    glyph,
                    fg: ColorId(0),
                }),
                bg: None,
            };
            doc.cel_mut(0, frame).unwrap().set(0, 0, cell);
        }
        let Dialog::Export { text, .. } = Dialog::export_frame(&doc, 1) else {
            panic!("export dialog missing");
        };
        assert_eq!(text.prepared_text(), Some("B\n"));
        let Dialog::Export { text, .. } = Dialog::export(&doc) else {
            panic!("export dialog missing");
        };
        assert_eq!(text.prepared_text(), Some("A\n"));
    }
}
```

- [ ] **Étape 4 : brancher le format dans `dialogs.rs`**

1. Sous `mod gif_preview;`, ajouter `mod text_export;` ; sous
   `pub use gif_export::GifExportDialog;`, ajouter `pub use text_export::TextExportDialog;`.
2. Avant `pub enum Dialog`, ajouter :

```rust
/// The file format chosen in the export dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportFormat {
    Png,
    Gif,
    Text,
}
```

3. Remplacer la variante `Export` de `Dialog` par :

```rust
    /// `frame_px` is the frame size in pixels at scale 1.
    Export {
        format: ExportFormat,
        scale: u32,
        frame_px: (u32, u32),
        preview: ExportPreview,
        gif: Box<GifExportDialog>,
        text: TextExportDialog,
    },
```

4. Dans `export_frame`, ajouter `format: ExportFormat::Png,` en premier champ et
   `text: TextExportDialog::new(doc, frame),` en dernier.
5. Dans `Answer`, après `ExportGif`, ajouter :

```rust
    ExportText {
        text: std::sync::Arc<str>,
    },
```

6. Dans `show`, remplacer le bras `Dialog::Export` par :

```rust
            Dialog::Export {
                format,
                scale,
                frame_px,
                preview,
                gif,
                text,
            } => export(ui, format, scale, *frame_px, preview, gif, text),
```

7. Remplacer toute la fonction `export` par :

```rust
fn export(
    ui: &mut Ui,
    format: &mut ExportFormat,
    scale: &mut u32,
    frame_px: (u32, u32),
    preview: &mut ExportPreview,
    gif: &mut GifExportDialog,
    text: &TextExportDialog,
) -> Option<Answer> {
    ui.heading(match *format {
        ExportFormat::Png => "Export PNG",
        ExportFormat::Gif => "Export GIF",
        ExportFormat::Text => "Export text",
    });
    ui.horizontal(|ui| {
        for (choice, label) in [
            (ExportFormat::Png, "PNG"),
            (ExportFormat::Gif, "GIF"),
            (ExportFormat::Text, "TXT"),
        ] {
            if ui.selectable_label(*format == choice, label).clicked() && *format != choice {
                if *format == ExportFormat::Gif {
                    gif.deactivate();
                }
                *format = choice;
            }
        }
    });
    let can_export = match *format {
        ExportFormat::Text => {
            text.show(ui);
            text.can_save()
        }
        ExportFormat::Png | ExportFormat::Gif => {
            number(ui, "Scale", scale, MAX_SCALE);
            let (width, height) = (
                u64::from(frame_px.0) * u64::from(*scale),
                u64::from(frame_px.1) * u64::from(*scale),
            );
            ui.weak(format!("{width} × {height} pixels"));
            if *format == ExportFormat::Gif {
                gif.show(ui, *scale);
                gif.prepared_bytes().is_some()
            } else {
                preview.show(ui, *scale);
                let fits = width * height <= asciitect_render::MAX_PIXELS;
                if !fits {
                    ui.label("This image is too large. Reduce the scale or canvas size.");
                }
                fits
            }
        }
    };
    ui.horizontal(|ui| {
        if ui
            .add_enabled(can_export, egui::Button::new("Export"))
            .clicked()
        {
            match *format {
                ExportFormat::Png => Some(Answer::Export { scale: *scale }),
                ExportFormat::Gif => gif.bytes().map(|bytes| Answer::ExportGif { bytes }),
                ExportFormat::Text => text.text().map(|text| Answer::ExportText { text }),
            }
        } else if ui.button("Cancel").clicked() {
            Some(Answer::Cancel)
        } else {
            None
        }
    })
    .inner
}
```

8. Dans `crates/asciitect_app/src/dialogs/gif_export.rs`, retirer le champ `pub enabled: bool,`
   de `GifExportDialog` et la ligne `enabled: false,` de `new`.

- [ ] **Étape 5 : faire agir la fenêtre sur la réponse**

Dans `crates/asciitect_app/src/app.rs` :

1. Dans `answer`, après le bras `Answer::ExportGif` :

```rust
            Answer::ExportText { text } => self.export_text(&text),
```

2. Dans le bloc bureau (`#[cfg(not(target_arch = "wasm32"))] impl App`), après `export_gif` :

```rust
    fn export_text(&mut self, text: &str) {
        let Some(path) = self.picker.save_text(&self.editor.name()) else {
            return;
        };
        let path = files::with_extension(path, files::TEXT_EXTENSION);
        if let Err(message) = self.editor.export_text(&path, text) {
            self.fail(message);
        }
    }
```

3. Dans le bloc web (`#[cfg(target_arch = "wasm32")] impl App`), après `export_gif` :

```rust
    fn export_text(&mut self, _text: &str) {}
```

- [ ] **Étape 6 : lancer les tests du crate**

`cargo test -p asciitect_app --locked`
Attendu : tout passe, dont les 9 tests de `tests/text_export.rs`, le test du module
`text_export` et tous ceux de `tests/gif_export.rs` et `tests/files.rs`.

Si `choose(&mut window, "TXT")` ou `choose(&mut window, "Export")` signale plusieurs boutons
de même nom, ne pas changer un libellé de l'interface : lire le message, puis restreindre la
recherche dans le test.

- [ ] **Étape 7 : commit**

```bash
git add crates/asciitect_app/src/dialogs.rs crates/asciitect_app/src/dialogs/text_export.rs crates/asciitect_app/src/dialogs/gif_export.rs crates/asciitect_app/src/app.rs crates/asciitect_app/tests/text_export.rs crates/asciitect_app/tests/gif_export.rs
git commit -m "feat(app): plain text format in the export dialog"
```

---

### Task 5: vérification du lot

**Fichiers :**
- Modifier : ce plan (section « État »).

- [x] **Étape 1 : lancer la commande qui fait autorité**

Depuis l'outil PowerShell :

```powershell
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\micka\Desktop\Asciitect\verify.ps1 > %TEMP%\asciitect-verify.txt 2>&1"; Get-Content "$env:TEMP\asciitect-verify.txt" -Tail 12
```

Attendu : la dernière ligne est `PASS`. Compter environ six minutes. Si le formatage échoue,
lancer `cargo fmt --all` par la forme de commande des contraintes globales, puis relancer.

- [x] **Étape 2 : noter le verdict**

Ajouter à la fin de ce plan une section `## État` : la date, le verdict de `verify.ps1`, le
nombre de tests, les arbitrages pris en route et ce qui reste à regarder à l'œil par Mickaël
(l'aperçu du texte et ses avis dans la vraie fenêtre).

- [x] **Étape 3 : commit**

```bash
git add docs/superpowers/plans/2026-10-10-export-texte.md
git commit -m "docs: record the plain text export verdict"
```

## État

2026-10-10 : les quatre tâches de code sont livrées sur la branche `lot4-export-texte`
(`35c226f`, `4a00972`, `4d3134d`, `9f3ceb7`, `60a6d94`, `4fdced0`), chacune relue par un
relecteur indépendant, puis la branche relue d'ensemble. `verify.ps1` → **PASS** sur
`4fdced0` : 477 tests réussis (443 avant le lot), aucun échec, aucun ignoré, aucun
avertissement, compilation `wasm32-unknown-unknown` comprise.

**Ce que les relectures ont changé.**

- Tâche 3 : le plan ne testait plus le refus d'écraser le projet ouvert quand celui-ci ne
  s'appelle pas `.asciitect` (le contrôle d'extension passait avant). Un test l'épingle
  désormais, et échoue si l'on retire la garde.
- Relecture d'ensemble : aucun défaut bloquant. Quatre points mineurs corrigés dans
  `4fdced0` : l'aperçu garde une largeur fixe de 420 points et défile jusqu'à la ligne la
  plus large de tout le texte ; un dialogue rouvert repart du coin haut gauche ; l'avis
  d'image sans caractère dit « No characters: the file will be empty. » (une image qui n'a
  que des fonds de couleur n'est pas « vide ») ; le repérage des lignes ne dépend plus de
  l'absence de retour chariot.

**Arbitrages pris en route.**

| Arbitrage | Raison | Coût si c'est faux |
|---|---|---|
| Travail dans l'arbre principal, sur la branche, sans arbre de travail séparé | `verify.ps1` et les commandes du plan supposent la racine du dépôt ; pas de recompilation complète | Une autre session écrivait dans `docs/maquettes/` : les commits n'ajoutent que des chemins nommés |
| La tâche 5 est faite par le contrôleur | Son contenu est cette section | Une tâche sans relecture propre ; la relecture d'ensemble a vu le reste |
| Sonnet pour réaliser et relire, y compris la relecture d'ensemble ; haiku pour les re-relectures | Consigne de Mickaël pour ce projet | Une relecture d'ensemble moins fine qu'avec le modèle le plus capable |
| Le commentaire de `export_text` garde ses deux paragraphes | Le second énonce la règle de retrait, invisible dans la signature | Un commentaire plus long que « une phrase de rôle » |
| Le titre du dialogue reste « Export text » | Anglais courant ; la collision à éviter portait sur le choix de format, qui s'appelle `TXT` | Une chaîne visible à changer |
| Le bras `Png \| Gif` du dialogue reteste le format | Les deux formats partagent l'échelle et la ligne de dimensions | Un `match` un peu moins plat |
| Une vague de correction après une relecture d'ensemble déjà favorable | Quatre points peu coûteux, dont trois se seraient vus à l'œil | Un commit de plus |
| L'aperçu fait toujours 420 points de large (`min_scrolled_width`) | Sans cela le dialogue gardait la largeur étroite de la vue PNG et l'avis se repliait sur une colonne de 100 points | Un dialogue plus large que nécessaire pour un très petit dessin |

**Reporté, sans urgence.**

- La ligne la plus large est choisie au nombre de caractères, pas à la largeur mesurée : avec
  des glyphes de repli plus larges, le défilement horizontal peut s'arrêter un peu court.
- Le texte est préparé à chaque ouverture du dialogue, même pour un PNG ; non mesuré sur
  1024 × 1024.
- U+2028, U+2029 et U+FEFF ne comptent pas comme « sans caractère utilisable » ; il faut
  une police retouchée à la main pour y arriver.
- Le test d'aller-retour entre formats n'affirme rien de positif sur la vue GIF ; pas de
  test de la branche d'erreur du volet texte (inatteignable depuis l'interface).
- `export_png` encode l'image avant de vérifier la destination ; `"gif"` reste un littéral
  là où PNG et texte ont une constante ; trois commentaires courts en plus de la règle.

**À regarder à l'œil par Mickaël** (seul contrôle non automatisé) : dans la vraie fenêtre,
Export… puis TXT — l'allure de l'aperçu et de ses avis, le défilement dans les deux sens
sur un grand dessin, et l'affichage de caractères hors ASCII (`█`, filets de boîte, Braille)
que la police de l'interface peut ne pas avoir alors que le fichier est juste.
