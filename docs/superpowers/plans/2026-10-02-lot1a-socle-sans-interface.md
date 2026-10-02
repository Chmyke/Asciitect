# Lot 1a — Socle sans interface : plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Livrer tout le socle d'Asciitect qui ne dépend pas de l'interface : le document, les outils de dessin, le rendu, le format de fichier, l'export PNG, la sauvegarde sûre et une ligne de commande, le tout vérifié par une seule commande.

**Architecture:** Un workspace Rust de quatre crates. `asciitect_core` porte le document, les opérations annulables et une `Session` qui traduit des gestes (appui, glisser, relâcher, frappe) en opérations ; `asciitect_render` transforme une frame en pixels ; `asciitect_io` lit et écrit les fichiers et exporte en PNG ; `asciitect_cli` expose le tout sans interface. L'application egui (lot 1b, plan séparé) ne fera qu'afficher une `Session` et lui transmettre des gestes.

**Tech Stack:** Rust 1.98, édition 2024. `asciitect_core` et `asciitect_render` sans dépendance externe. `asciitect_io` : `png 0.18.1`. Dépendances de développement seulement : `tempfile 3`, `font8x8 0.3.1`.

**Spec:** `docs/superpowers/specs/2026-10-02-asciitect-design.md`

Le lot 1 de la spec est coupé en deux plans : 1a (ce plan, sans interface) et 1b (l'application egui), écrit une fois 1a livré pour s'appuyer sur des interfaces réelles.

## Global Constraints

- Rust 1.98, `edition = "2024"`, `resolver = "3"`.
- `asciitect_core` n'a aucune dépendance, ne lit ni n'écrit de fichier, ne connaît pas egui.
- Aucune règle métier hors de `asciitect_core`.
- Dépendances de production autorisées dans ce plan : `png = "0.18.1"` uniquement. Toute autre dépendance de production se demande à Mickaël.
- `cargo` se lance depuis PowerShell, jamais depuis Git Bash (son `link.exe` masque celui de MSVC). Chaque commande commence par `. .\scripts\toolchain.ps1;`.
- Les fichiers `.ps1` sont en ASCII pur.
- Fichiers `.asciitect` et `.asciifont` : UTF-8 sans BOM à l'écriture, fins de ligne LF.
- Code et commentaires en anglais ; documentation en français.
- Limites : canevas de 1 à 1024 cellules par côté, cellule de 1 à 64 pixels par côté, image rendue de 67 108 864 pixels au plus.
- Aucun accès réseau dans le code produit.
- Le rendu est déterministe : une même entrée donne la même image, au pixel près.
- Les messages de commit sont en anglais et se terminent par la ligne d'attribution imposée par la session.
- `verify.ps1` est la seule commande de vérification qui fait autorité ; chaque tâche se termine par son verdict.

## Review Focus

1. **Fichier passé par un outil Windows** (fins de ligne CRLF, BOM UTF-8 en tête) : il s'ouvre comme un fichier normal. Test dans la tâche 10.
2. **Fichier retouché à la main** qui désigne un glyphe ou une couleur absents : erreur avec le numéro de ligne, jamais de panique. Test dans la tâche 10.
3. **Fichier vide, tronqué ou d'un autre type** : message clair, rien n'est écrit. Tests dans les tâches 10 et 13.
4. **Tailles démesurées** (canevas déclaré à des millions de cellules, rendu trop grand) : refus net, sans allocation géante. Tests dans les tâches 8 et 10.
5. **Gestes qui sortent du canevas** (glisser hors limites, coordonnées négatives, coller ou déplacer à cheval sur le bord) : le geste est rogné, sans panique. Tests dans les tâches 6 et 7.

## Structure des fichiers

```
.gitattributes                      line endings per file type
.gitignore
Cargo.toml                          workspace
verify.ps1                          the single verification command
scripts/toolchain.ps1               puts the MSVC linker on PATH
crates/asciitect_core/src/
  lib.rs                            re-exports
  color.rs                          Rgb, ColorId, Palette
  font.rs                           Glyph, GlyphId, Font
  grid.rs                           Ink, Cell, Grid
  document.rs                       Layer, Frame, Tag, Document, flatten, validate
  op.rs                             Op, apply, Dirty
  history.rs                        undo/redo with stroke groups
  shape.rs                          line, rectangle, flood fill as cell lists
  session.rs                        gestures -> operations (tools, selection, text)
crates/asciitect_render/src/lib.rs  Image, render_grid, render_frame
crates/asciitect_io/
  src/lib.rs                        re-exports
  src/text.rs                       FormatError, line cursor, file header
  src/fontblock.rs                  the `font` block shared by both file types
  src/fontfile.rs                   .asciifont
  src/builtin.rs                    embedded default font
  src/project.rs                    .asciitect
  src/png.rs                        PNG export
  src/save.rs                       atomic save, recovery slots (native only)
  assets/default.asciifont          generated once, committed
  assets/CREDITS.md                 font origin and licence
  examples/gen_default_font.rs      one-off generator
  tests/golden.rs                   pixel-exact reference image
  tests/golden/sample.png
crates/asciitect_cli/
  src/main.rs                       `check`, `render`
  tests/cli.rs
```

---

### Task 1: Workspace, vérification et couleurs

**Files:**
- Create: `.gitattributes`, `.gitignore`, `Cargo.toml`, `verify.ps1`, `scripts/toolchain.ps1`
- Create: `crates/asciitect_core/Cargo.toml`, `crates/asciitect_core/src/lib.rs`, `crates/asciitect_core/src/color.rs`

**Interfaces:**
- Produces: `Rgb { r, g, b }`, `Rgb::new(r, g, b)`, `Rgb::from_hex(&str) -> Option<Rgb>`, `Rgb::to_hex(self) -> String`, `ColorId(pub u32)`, `Palette` avec `new()`, `from_colors(Vec<Rgb>)`, `default_16()`, `len()`, `is_empty()`, `colors() -> &[Rgb]`, `get(ColorId) -> Option<Rgb>`, `contains(ColorId) -> bool`, `push(Rgb) -> ColorId`, `set(ColorId, Rgb) -> Option<Rgb>` (renvoie l'ancienne couleur), `find(Rgb) -> Option<ColorId>`, `find_or_push(Rgb) -> ColorId`.

- [ ] **Step 1: Installer la cible web**

Run (PowerShell): `rustup target add wasm32-unknown-unknown`
Expected: `info: component 'rust-std' for target 'wasm32-unknown-unknown' is up to date` ou son installation.

- [ ] **Step 2: Créer les fichiers du workspace**

`.gitattributes`:
```
* text=auto
*.rs text eol=lf
*.toml text eol=lf
*.md text eol=lf
*.asciitect text eol=lf
*.asciifont text eol=lf
*.png binary
```

`.gitignore`:
```
/target
```

`Cargo.toml`:
```toml
[workspace]
members = ["crates/*"]
resolver = "3"

[workspace.package]
version = "0.1.0"
edition = "2024"
publish = false

[profile.release]
lto = "thin"
codegen-units = 1
```

`scripts/toolchain.ps1` (repris de Sortypix, ASCII pur):
```powershell
$ErrorActionPreference = 'Stop'
if (-not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
    $locator = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
    $studio = & $locator -latest -products '*' -property installationPath
    if (-not $studio) { throw 'Visual Studio C++ tools are required.' }
    & (Join-Path $studio 'Common7/Tools/Launch-VsDevShell.ps1') -Arch amd64 -HostArch amd64 -SkipAutomaticLocation | Out-Null
    if (-not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
        $installed = Get-ChildItem (Join-Path $studio 'VC/Tools/MSVC') -Directory |
            Where-Object { Test-Path (Join-Path $_.FullName 'bin/HostX64/x64/link.exe') } |
            Sort-Object Name -Descending | Select-Object -First 1
        if (-not $installed) { throw 'No x64 MSVC linker found.' }
        $env:PATH = (Join-Path $installed.FullName 'bin/HostX64/x64') + ';' + $env:PATH
        $env:LIB = (Join-Path $installed.FullName 'lib/x64') + ';' + $env:LIB
    }
}
```

`verify.ps1` (ASCII pur):
```powershell
# Single authoritative verification command for Asciitect.
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    # PITFALL: never run cargo from Git Bash on Windows; its link.exe shadows MSVC.
    . (Join-Path $PSScriptRoot 'scripts/toolchain.ps1')
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { exit 1 }
    cargo clippy --workspace --all-targets --locked -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit 1 }
    cargo test --workspace --locked
    if ($LASTEXITCODE -ne 0) { exit 1 }
    # The headless crates must stay portable to the browser.
    cargo build --locked --target wasm32-unknown-unknown -p asciitect_core
    if ($LASTEXITCODE -ne 0) { exit 1 }
    Write-Output 'PASS'
} finally { Pop-Location }
```

`crates/asciitect_core/Cargo.toml`:
```toml
[package]
name = "asciitect_core"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
```

`crates/asciitect_core/src/lib.rs`:
```rust
//! Document model and editing operations. No I/O, no UI.

mod color;

pub use color::{ColorId, Palette, Rgb};
```

- [ ] **Step 3: Écrire les tests qui échouent**

`crates/asciitect_core/src/color.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let rgb = Rgb::from_hex("58a6ff").unwrap();
        assert_eq!(rgb, Rgb::new(0x58, 0xa6, 0xff));
        assert_eq!(rgb.to_hex(), "58a6ff");
    }

    #[test]
    fn from_hex_rejects_bad_input() {
        for bad in ["", "58a6f", "58a6ff0", "gggggg", "+8a6ff", "#58a6f"] {
            assert_eq!(Rgb::from_hex(bad), None, "{bad}");
        }
    }

    #[test]
    fn push_returns_sequential_ids() {
        let mut palette = Palette::new();
        assert!(palette.is_empty());
        assert_eq!(palette.push(Rgb::new(1, 2, 3)), ColorId(0));
        assert_eq!(palette.push(Rgb::new(4, 5, 6)), ColorId(1));
        assert_eq!(palette.len(), 2);
        assert_eq!(palette.get(ColorId(1)), Some(Rgb::new(4, 5, 6)));
        assert_eq!(palette.get(ColorId(2)), None);
    }

    #[test]
    fn find_or_push_reuses_existing() {
        let mut palette = Palette::default_16();
        assert_eq!(palette.len(), 16);
        let white = palette.find_or_push(Rgb::new(255, 255, 255));
        assert_eq!(white, ColorId(15));
        assert_eq!(palette.find_or_push(Rgb::new(1, 2, 3)), ColorId(16));
        assert_eq!(palette.len(), 17);
    }

    #[test]
    fn set_returns_previous_and_rejects_unknown() {
        let mut palette = Palette::from_colors(vec![Rgb::new(0, 0, 0)]);
        assert_eq!(palette.set(ColorId(0), Rgb::new(9, 9, 9)), Some(Rgb::new(0, 0, 0)));
        assert_eq!(palette.get(ColorId(0)), Some(Rgb::new(9, 9, 9)));
        assert_eq!(palette.set(ColorId(5), Rgb::new(1, 1, 1)), None);
        assert!(!palette.contains(ColorId(5)));
    }
}
```

- [ ] **Step 4: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core`
Expected: échec de compilation, `cannot find type 'Rgb'` (ou `unresolved import`).

- [ ] **Step 5: Écrire l'implémentation**

En tête de `crates/asciitect_core/src/color.rs`, au-dessus du module de tests:
```rust
/// An opaque 24-bit color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parses exactly six hexadecimal digits, e.g. `58a6ff`.
    pub fn from_hex(text: &str) -> Option<Self> {
        if text.len() != 6 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let value = u32::from_str_radix(text, 16).ok()?;
        Some(Self::new((value >> 16) as u8, (value >> 8) as u8, value as u8))
    }

    pub fn to_hex(self) -> String {
        format!("{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }
}

/// Index of a color in the document palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ColorId(pub u32);

/// The document colors. Entries are appended and edited, never removed,
/// so a `ColorId` stays valid for the life of the document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Palette {
    colors: Vec<Rgb>,
}

const DEFAULT_16: [(u8, u8, u8); 16] = [
    (0x00, 0x00, 0x00),
    (0x00, 0x00, 0xaa),
    (0x00, 0xaa, 0x00),
    (0x00, 0xaa, 0xaa),
    (0xaa, 0x00, 0x00),
    (0xaa, 0x00, 0xaa),
    (0xaa, 0x55, 0x00),
    (0xaa, 0xaa, 0xaa),
    (0x55, 0x55, 0x55),
    (0x55, 0x55, 0xff),
    (0x55, 0xff, 0x55),
    (0x55, 0xff, 0xff),
    (0xff, 0x55, 0x55),
    (0xff, 0x55, 0xff),
    (0xff, 0xff, 0x55),
    (0xff, 0xff, 0xff),
];

impl Palette {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_colors(colors: Vec<Rgb>) -> Self {
        Self { colors }
    }

    /// The classic 16 text-mode colors, black first and white last.
    pub fn default_16() -> Self {
        Self::from_colors(DEFAULT_16.iter().map(|&(r, g, b)| Rgb::new(r, g, b)).collect())
    }

    pub fn len(&self) -> usize {
        self.colors.len()
    }

    pub fn is_empty(&self) -> bool {
        self.colors.is_empty()
    }

    pub fn colors(&self) -> &[Rgb] {
        &self.colors
    }

    pub fn get(&self, id: ColorId) -> Option<Rgb> {
        self.colors.get(id.0 as usize).copied()
    }

    pub fn contains(&self, id: ColorId) -> bool {
        (id.0 as usize) < self.colors.len()
    }

    pub fn push(&mut self, rgb: Rgb) -> ColorId {
        self.colors.push(rgb);
        ColorId(self.colors.len() as u32 - 1)
    }

    /// Replaces an entry and returns the previous color, or `None` if `id` is unknown.
    pub fn set(&mut self, id: ColorId, rgb: Rgb) -> Option<Rgb> {
        let slot = self.colors.get_mut(id.0 as usize)?;
        Some(std::mem::replace(slot, rgb))
    }

    pub fn find(&self, rgb: Rgb) -> Option<ColorId> {
        self.colors.iter().position(|&c| c == rgb).map(|i| ColorId(i as u32))
    }

    pub fn find_or_push(&mut self, rgb: Rgb) -> ColorId {
        self.find(rgb).unwrap_or_else(|| self.push(rgb))
    }
}
```

- [ ] **Step 6: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core`
Expected: `test result: ok. 5 passed`.

- [ ] **Step 7: Vérification complète**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: dernière ligne `PASS`.

- [ ] **Step 8: Commit**

```bash
git add .gitattributes .gitignore Cargo.toml Cargo.lock verify.ps1 scripts crates/asciitect_core
git commit -m "feat(core): workspace, verification command, colors and palette"
```

---

### Task 2: Police et glyphes

**Files:**
- Create: `crates/asciitect_core/src/font.rs`
- Modify: `crates/asciitect_core/src/lib.rs`

**Interfaces:**
- Produces: `MAX_CELL_SIZE: u32 = 64`, `GlyphId(pub u32)`, `Glyph` avec `id()`, `ch() -> Option<char>`, `bits() -> &[bool]` (ligne par ligne, `cell_w * cell_h` éléments), `FontError { BadCellSize, BadBitmapSize, DuplicateId(GlyphId) }`, `Font` avec `new(cell_w, cell_h) -> Result<Font, FontError>`, `cell_w()`, `cell_h()`, `glyphs() -> &[Glyph]`, `get(GlyphId) -> Option<&Glyph>`, `contains(GlyphId) -> bool`, `by_char(char) -> Option<GlyphId>`, `insert(GlyphId, Option<char>, Vec<bool>) -> Result<(), FontError>`, `push(Option<char>, Vec<bool>) -> Result<GlyphId, FontError>`, `pixel(GlyphId, x: u32, y: u32) -> bool`.

- [ ] **Step 1: Écrire les tests qui échouent**

`crates/asciitect_core/src/font.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_rejects_bad_cell_sizes() {
        assert_eq!(Font::new(0, 8).unwrap_err(), FontError::BadCellSize);
        assert_eq!(Font::new(8, MAX_CELL_SIZE + 1).unwrap_err(), FontError::BadCellSize);
        assert!(Font::new(1, MAX_CELL_SIZE).is_ok());
    }

    #[test]
    fn insert_checks_bitmap_size_and_duplicates() {
        let mut font = Font::new(2, 2).unwrap();
        assert_eq!(font.insert(GlyphId(1), None, vec![true; 3]), Err(FontError::BadBitmapSize));
        assert_eq!(font.insert(GlyphId(1), None, vec![true; 4]), Ok(()));
        assert_eq!(
            font.insert(GlyphId(1), None, vec![false; 4]),
            Err(FontError::DuplicateId(GlyphId(1)))
        );
        assert_eq!(font.glyphs().len(), 1);
    }

    #[test]
    fn push_assigns_the_next_free_id() {
        let mut font = Font::new(1, 1).unwrap();
        assert_eq!(font.push(None, vec![true]), Ok(GlyphId(0)));
        font.insert(GlyphId(40), Some('('), vec![true]).unwrap();
        assert_eq!(font.push(Some('x'), vec![false]), Ok(GlyphId(41)));
    }

    #[test]
    fn lookups() {
        let mut font = Font::new(2, 2).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true, false, false, true]).unwrap();
        assert_eq!(font.by_char('#'), Some(GlyphId(35)));
        assert_eq!(font.by_char('?'), None);
        assert!(font.contains(GlyphId(35)));
        assert_eq!(font.get(GlyphId(35)).unwrap().ch(), Some('#'));
        assert!(font.pixel(GlyphId(35), 0, 0));
        assert!(!font.pixel(GlyphId(35), 1, 0));
        assert!(font.pixel(GlyphId(35), 1, 1));
        assert!(!font.pixel(GlyphId(35), 2, 0), "out of the cell");
        assert!(!font.pixel(GlyphId(99), 0, 0), "unknown glyph");
    }
}
```

Dans `crates/asciitect_core/src/lib.rs`, ajouter après `mod color;`:
```rust
mod font;
```
et après la ligne `pub use color::...`:
```rust
pub use font::{Font, FontError, Glyph, GlyphId, MAX_CELL_SIZE};
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core font`
Expected: échec de compilation, `cannot find type 'Font'`.

- [ ] **Step 3: Écrire l'implémentation**

En tête de `crates/asciitect_core/src/font.rs`:
```rust
use std::fmt;

/// Largest glyph cell, in pixels per side.
pub const MAX_CELL_SIZE: u32 = 64;

/// Stable identifier of a glyph inside a font. Cells refer to glyphs by id,
/// so reordering the sheet never changes a drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GlyphId(pub u32);

/// A one-bit mask tinted by the cell's foreground color.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Glyph {
    id: GlyphId,
    ch: Option<char>,
    bits: Vec<bool>,
}

impl Glyph {
    pub fn id(&self) -> GlyphId {
        self.id
    }

    /// The character this glyph stands for, when it has one.
    pub fn ch(&self) -> Option<char> {
        self.ch
    }

    /// Row-major pixels, `cell_w * cell_h` long.
    pub fn bits(&self) -> &[bool] {
        &self.bits
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontError {
    BadCellSize,
    BadBitmapSize,
    DuplicateId(GlyphId),
}

impl fmt::Display for FontError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadCellSize => write!(f, "cell size must be 1 to {MAX_CELL_SIZE} pixels per side"),
            Self::BadBitmapSize => write!(f, "glyph bitmap does not match the cell size"),
            Self::DuplicateId(id) => write!(f, "glyph {} is defined twice", id.0),
        }
    }
}

impl std::error::Error for FontError {}

/// A sheet of glyphs sharing one cell size. Sheet order is display order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Font {
    cell_w: u32,
    cell_h: u32,
    glyphs: Vec<Glyph>,
}

impl Font {
    pub fn new(cell_w: u32, cell_h: u32) -> Result<Self, FontError> {
        let valid = 1..=MAX_CELL_SIZE;
        if !valid.contains(&cell_w) || !valid.contains(&cell_h) {
            return Err(FontError::BadCellSize);
        }
        Ok(Self { cell_w, cell_h, glyphs: Vec::new() })
    }

    pub fn cell_w(&self) -> u32 {
        self.cell_w
    }

    pub fn cell_h(&self) -> u32 {
        self.cell_h
    }

    pub fn glyphs(&self) -> &[Glyph] {
        &self.glyphs
    }

    pub fn get(&self, id: GlyphId) -> Option<&Glyph> {
        self.glyphs.iter().find(|g| g.id == id)
    }

    pub fn contains(&self, id: GlyphId) -> bool {
        self.get(id).is_some()
    }

    /// The first glyph standing for `ch`.
    pub fn by_char(&self, ch: char) -> Option<GlyphId> {
        self.glyphs.iter().find(|g| g.ch == Some(ch)).map(|g| g.id)
    }

    /// Adds a glyph with a caller-chosen id (used when reading files).
    pub fn insert(&mut self, id: GlyphId, ch: Option<char>, bits: Vec<bool>) -> Result<(), FontError> {
        if bits.len() != (self.cell_w * self.cell_h) as usize {
            return Err(FontError::BadBitmapSize);
        }
        if self.contains(id) {
            return Err(FontError::DuplicateId(id));
        }
        self.glyphs.push(Glyph { id, ch, bits });
        Ok(())
    }

    /// Adds a glyph with the next free id.
    pub fn push(&mut self, ch: Option<char>, bits: Vec<bool>) -> Result<GlyphId, FontError> {
        let next = self.glyphs.iter().map(|g| g.id.0.saturating_add(1)).max().unwrap_or(0);
        self.insert(GlyphId(next), ch, bits)?;
        Ok(GlyphId(next))
    }

    /// Whether a glyph pixel is lit. Unknown glyphs and out-of-cell pixels are unlit.
    pub fn pixel(&self, id: GlyphId, x: u32, y: u32) -> bool {
        if x >= self.cell_w || y >= self.cell_h {
            return false;
        }
        self.get(id).is_some_and(|g| g.bits[(y * self.cell_w + x) as usize])
    }
}
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core font`
Expected: `test result: ok. 4 passed`.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_core
git commit -m "feat(core): bitmap font and glyphs"
```

---

### Task 3: Grille, document et aplatissement

**Files:**
- Create: `crates/asciitect_core/src/grid.rs`, `crates/asciitect_core/src/document.rs`
- Modify: `crates/asciitect_core/src/lib.rs`

**Interfaces:**
- Consumes: `Palette`, `ColorId`, `Font`, `GlyphId` (tâches 1 et 2).
- Produces:
  - `MAX_CANVAS: u32 = 1024`
  - `Ink { glyph: GlyphId, fg: ColorId }`, `Cell { ink: Option<Ink>, bg: Option<ColorId> }`, `Cell::EMPTY`, `Cell::is_empty(self)`
  - `Grid` avec `new(cols, rows)`, `cols()`, `rows()`, `cells() -> &[Cell]`, `in_bounds(x: i32, y: i32) -> bool`, `get(x: i32, y: i32) -> Option<Cell>`, `set(x: i32, y: i32, Cell) -> Option<Cell>` (renvoie l'ancienne cellule, `None` hors limites)
  - `Layer { name: String, visible: bool, locked: bool }`, `Frame { duration_ms: u32 }`, `Tag { name: String, from: usize, to: usize }`
  - `DocError { BadCanvasSize, NoLayer, NoFrame, CelCount, CelSize, UnknownGlyph(GlyphId), UnknownColor(ColorId), BadTag(usize) }`
  - `DocumentParts { cols, rows, palette, font, layers, frames, cels, tags }`
  - `Document` avec champs publics `palette`, `font`, `tags`, et `new(cols, rows, Font) -> Result<Document, DocError>`, `from_parts(DocumentParts) -> Result<Document, DocError>`, `cols()`, `rows()`, `layers() -> &[Layer]`, `layer_mut(usize) -> Option<&mut Layer>`, `frames() -> &[Frame]`, `cel(layer, frame) -> Option<&Grid>`, `cel_mut(layer, frame) -> Option<&mut Grid>`, `add_layer(&str) -> usize`, `add_frame(u32) -> usize`, `flatten(frame) -> Option<Grid>`, `validate() -> Result<(), DocError>`
  - Ordre des cels : `cels[frame * layers.len() + layer]`, calque 0 en bas.

- [ ] **Step 1: Écrire les tests qui échouent**

`crates/asciitect_core/src/grid.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ColorId, GlyphId};

    #[test]
    fn get_and_set_respect_bounds() {
        let mut grid = Grid::new(3, 2);
        let cell = Cell { ink: Some(Ink { glyph: GlyphId(1), fg: ColorId(0) }), bg: None };
        assert_eq!(grid.set(2, 1, cell), Some(Cell::EMPTY));
        assert_eq!(grid.get(2, 1), Some(cell));
        assert_eq!(grid.set(2, 1, Cell::EMPTY), Some(cell));
        for (x, y) in [(-1, 0), (0, -1), (3, 0), (0, 2)] {
            assert!(!grid.in_bounds(x, y));
            assert_eq!(grid.get(x, y), None);
            assert_eq!(grid.set(x, y, cell), None);
        }
        assert!(grid.cells().iter().all(|c| c.is_empty()));
    }
}
```

`crates/asciitect_core/src/document.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Ink;

    fn font() -> Font {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(1), Some('a'), vec![true]).unwrap();
        font.insert(GlyphId(2), Some('b'), vec![true]).unwrap();
        font
    }

    fn ink(glyph: u32) -> Option<Ink> {
        Some(Ink { glyph: GlyphId(glyph), fg: ColorId(15) })
    }

    #[test]
    fn new_document_has_one_layer_and_one_frame() {
        let doc = Document::new(4, 3, font()).unwrap();
        assert_eq!((doc.cols(), doc.rows()), (4, 3));
        assert_eq!(doc.layers().len(), 1);
        assert_eq!(doc.frames(), &[Frame { duration_ms: 100 }]);
        assert_eq!(doc.palette.len(), 16);
        assert!(doc.cel(0, 0).is_some());
        assert!(doc.cel(1, 0).is_none());
        assert_eq!(doc.validate(), Ok(()));
    }

    #[test]
    fn new_rejects_bad_canvas_sizes() {
        assert_eq!(Document::new(0, 3, font()).unwrap_err(), DocError::BadCanvasSize);
        assert_eq!(Document::new(3, MAX_CANVAS + 1, font()).unwrap_err(), DocError::BadCanvasSize);
    }

    #[test]
    fn add_layer_keeps_existing_cels_in_place() {
        let mut doc = Document::new(2, 1, font()).unwrap();
        doc.add_frame(50);
        let marked = Cell { ink: ink(1), bg: None };
        doc.cel_mut(0, 1).unwrap().set(1, 0, marked);
        assert_eq!(doc.add_layer("Top"), 1);
        assert_eq!(doc.cel(0, 1).unwrap().get(1, 0), Some(marked));
        assert_eq!(doc.cel(1, 1).unwrap().get(1, 0), Some(Cell::EMPTY));
        assert_eq!(doc.validate(), Ok(()));
    }

    #[test]
    fn flatten_takes_the_top_glyph_and_the_first_background() {
        let mut doc = Document::new(1, 1, font()).unwrap();
        doc.add_layer("Top");
        doc.cel_mut(0, 0).unwrap().set(0, 0, Cell { ink: ink(1), bg: Some(ColorId(4)) });
        doc.cel_mut(1, 0).unwrap().set(0, 0, Cell { ink: ink(2), bg: None });
        let flat = doc.flatten(0).unwrap();
        assert_eq!(flat.get(0, 0), Some(Cell { ink: ink(2), bg: Some(ColorId(4)) }));
    }

    #[test]
    fn flatten_hides_glyphs_under_an_opaque_background() {
        let mut doc = Document::new(1, 1, font()).unwrap();
        doc.add_layer("Top");
        doc.cel_mut(0, 0).unwrap().set(0, 0, Cell { ink: ink(1), bg: None });
        doc.cel_mut(1, 0).unwrap().set(0, 0, Cell { ink: None, bg: Some(ColorId(2)) });
        let flat = doc.flatten(0).unwrap();
        assert_eq!(flat.get(0, 0), Some(Cell { ink: None, bg: Some(ColorId(2)) }));
    }

    #[test]
    fn flatten_skips_hidden_layers_and_unknown_frames() {
        let mut doc = Document::new(1, 1, font()).unwrap();
        doc.add_layer("Top");
        doc.cel_mut(0, 0).unwrap().set(0, 0, Cell { ink: ink(1), bg: None });
        doc.cel_mut(1, 0).unwrap().set(0, 0, Cell { ink: ink(2), bg: None });
        doc.layer_mut(1).unwrap().visible = false;
        assert_eq!(doc.flatten(0).unwrap().get(0, 0), Some(Cell { ink: ink(1), bg: None }));
        assert!(doc.flatten(1).is_none());
    }

    #[test]
    fn validate_catches_dangling_references_and_bad_tags() {
        let mut doc = Document::new(1, 1, font()).unwrap();
        doc.cel_mut(0, 0).unwrap().set(0, 0, Cell { ink: ink(9), bg: None });
        assert_eq!(doc.validate(), Err(DocError::UnknownGlyph(GlyphId(9))));
        doc.cel_mut(0, 0).unwrap().set(0, 0, Cell { ink: None, bg: Some(ColorId(99)) });
        assert_eq!(doc.validate(), Err(DocError::UnknownColor(ColorId(99))));
        doc.cel_mut(0, 0).unwrap().set(0, 0, Cell::EMPTY);
        doc.tags.push(Tag { name: "idle".into(), from: 0, to: 3 });
        assert_eq!(doc.validate(), Err(DocError::BadTag(0)));
    }
}
```

Dans `crates/asciitect_core/src/lib.rs`, ajouter les modules `document` et `grid` et leurs exports:
```rust
mod document;
mod grid;

pub use document::{DocError, Document, DocumentParts, Frame, Layer, Tag};
pub use grid::{Cell, Grid, Ink, MAX_CANVAS};
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core`
Expected: échec de compilation, `cannot find type 'Grid'`.

- [ ] **Step 3: Écrire l'implémentation de la grille**

En tête de `crates/asciitect_core/src/grid.rs`:
```rust
use crate::{ColorId, GlyphId};

/// Largest canvas, in cells per side.
pub const MAX_CANVAS: u32 = 1024;

/// A glyph and the color that tints it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ink {
    pub glyph: GlyphId,
    pub fg: ColorId,
}

/// One canvas cell. `bg: None` is a transparent background.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cell {
    pub ink: Option<Ink>,
    pub bg: Option<ColorId>,
}

impl Cell {
    pub const EMPTY: Cell = Cell { ink: None, bg: None };

    pub fn is_empty(self) -> bool {
        self == Self::EMPTY
    }
}

/// A rectangle of cells. Coordinates are signed so callers can pass
/// positions outside the canvas and get `None` back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    cols: u32,
    rows: u32,
    cells: Vec<Cell>,
}

impl Grid {
    pub fn new(cols: u32, rows: u32) -> Self {
        Self { cols, rows, cells: vec![Cell::EMPTY; cols as usize * rows as usize] }
    }

    pub fn cols(&self) -> u32 {
        self.cols
    }

    pub fn rows(&self) -> u32 {
        self.rows
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u32) < self.cols && (y as u32) < self.rows
    }

    pub fn get(&self, x: i32, y: i32) -> Option<Cell> {
        self.in_bounds(x, y).then(|| self.cells[self.index(x, y)])
    }

    /// Writes a cell and returns the previous one, or `None` when out of bounds.
    pub fn set(&mut self, x: i32, y: i32, cell: Cell) -> Option<Cell> {
        if !self.in_bounds(x, y) {
            return None;
        }
        let index = self.index(x, y);
        Some(std::mem::replace(&mut self.cells[index], cell))
    }

    fn index(&self, x: i32, y: i32) -> usize {
        y as usize * self.cols as usize + x as usize
    }
}
```

- [ ] **Step 4: Écrire l'implémentation du document**

En tête de `crates/asciitect_core/src/document.rs`:
```rust
use std::fmt;

use crate::{Cell, ColorId, Font, GlyphId, Grid, MAX_CANVAS, Palette};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub locked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub duration_ms: u32,
}

/// A named range of frames, both ends included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    pub name: String,
    pub from: usize,
    pub to: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocError {
    BadCanvasSize,
    NoLayer,
    NoFrame,
    CelCount,
    CelSize,
    UnknownGlyph(GlyphId),
    UnknownColor(ColorId),
    BadTag(usize),
}

impl fmt::Display for DocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadCanvasSize => write!(f, "canvas must be 1 to {MAX_CANVAS} cells per side"),
            Self::NoLayer => write!(f, "a document needs at least one layer"),
            Self::NoFrame => write!(f, "a document needs at least one frame"),
            Self::CelCount => write!(f, "expected one cel per layer and frame"),
            Self::CelSize => write!(f, "a cel does not match the canvas size"),
            Self::UnknownGlyph(id) => write!(f, "unknown glyph {}", id.0),
            Self::UnknownColor(id) => write!(f, "unknown color {}", id.0),
            Self::BadTag(index) => write!(f, "tag {index} does not fit the frames"),
        }
    }
}

impl std::error::Error for DocError {}

/// Everything needed to rebuild a document, e.g. from a file.
pub struct DocumentParts {
    pub cols: u32,
    pub rows: u32,
    pub palette: Palette,
    pub font: Font,
    pub layers: Vec<Layer>,
    pub frames: Vec<Frame>,
    /// `cels[frame * layers.len() + layer]`
    pub cels: Vec<Grid>,
    pub tags: Vec<Tag>,
}

/// A drawing: one grid of cells per layer and frame, one font, one palette.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Document {
    cols: u32,
    rows: u32,
    pub palette: Palette,
    pub font: Font,
    /// Bottom layer first.
    layers: Vec<Layer>,
    frames: Vec<Frame>,
    /// `cels[frame * layers.len() + layer]`
    cels: Vec<Grid>,
    pub tags: Vec<Tag>,
}

impl Document {
    /// A blank document: one layer, one 100 ms frame, the default 16 colors.
    pub fn new(cols: u32, rows: u32, font: Font) -> Result<Self, DocError> {
        let valid = 1..=MAX_CANVAS;
        if !valid.contains(&cols) || !valid.contains(&rows) {
            return Err(DocError::BadCanvasSize);
        }
        Ok(Self {
            cols,
            rows,
            palette: Palette::default_16(),
            font,
            layers: vec![Layer { name: "Layer 1".to_owned(), visible: true, locked: false }],
            frames: vec![Frame { duration_ms: 100 }],
            cels: vec![Grid::new(cols, rows)],
            tags: Vec::new(),
        })
    }

    pub fn from_parts(parts: DocumentParts) -> Result<Self, DocError> {
        let doc = Self {
            cols: parts.cols,
            rows: parts.rows,
            palette: parts.palette,
            font: parts.font,
            layers: parts.layers,
            frames: parts.frames,
            cels: parts.cels,
            tags: parts.tags,
        };
        doc.validate()?;
        Ok(doc)
    }

    pub fn cols(&self) -> u32 {
        self.cols
    }

    pub fn rows(&self) -> u32 {
        self.rows
    }

    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    pub fn layer_mut(&mut self, layer: usize) -> Option<&mut Layer> {
        self.layers.get_mut(layer)
    }

    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    pub fn cel(&self, layer: usize, frame: usize) -> Option<&Grid> {
        self.cel_index(layer, frame).map(|i| &self.cels[i])
    }

    pub fn cel_mut(&mut self, layer: usize, frame: usize) -> Option<&mut Grid> {
        self.cel_index(layer, frame).map(|i| &mut self.cels[i])
    }

    fn cel_index(&self, layer: usize, frame: usize) -> Option<usize> {
        (layer < self.layers.len() && frame < self.frames.len())
            .then(|| frame * self.layers.len() + layer)
    }

    /// Adds an empty layer on top and returns its index.
    pub fn add_layer(&mut self, name: &str) -> usize {
        let old = self.layers.len();
        let mut cels = Vec::with_capacity(self.cels.len() + self.frames.len());
        for (index, grid) in std::mem::take(&mut self.cels).into_iter().enumerate() {
            cels.push(grid);
            if index % old == old - 1 {
                cels.push(Grid::new(self.cols, self.rows));
            }
        }
        self.cels = cels;
        self.layers.push(Layer { name: name.to_owned(), visible: true, locked: false });
        old
    }

    /// Appends an empty frame and returns its index.
    pub fn add_frame(&mut self, duration_ms: u32) -> usize {
        for _ in 0..self.layers.len() {
            self.cels.push(Grid::new(self.cols, self.rows));
        }
        self.frames.push(Frame { duration_ms });
        self.frames.len() - 1
    }

    /// Merges the visible layers of a frame into one grid of cells.
    ///
    /// Going down from the top layer, each case keeps the first glyph met and
    /// stops at the first opaque background: a background hides what is below it.
    pub fn flatten(&self, frame: usize) -> Option<Grid> {
        if frame >= self.frames.len() {
            return None;
        }
        let mut out = Grid::new(self.cols, self.rows);
        for y in 0..self.rows as i32 {
            for x in 0..self.cols as i32 {
                let mut cell = Cell::EMPTY;
                for layer in (0..self.layers.len()).rev() {
                    if !self.layers[layer].visible {
                        continue;
                    }
                    let below = self.cel(layer, frame)?.get(x, y)?;
                    if cell.ink.is_none() {
                        cell.ink = below.ink;
                    }
                    if below.bg.is_some() {
                        cell.bg = below.bg;
                        break;
                    }
                }
                out.set(x, y, cell);
            }
        }
        Some(out)
    }

    /// Checks every structural invariant and every glyph and color reference.
    pub fn validate(&self) -> Result<(), DocError> {
        let valid = 1..=MAX_CANVAS;
        if !valid.contains(&self.cols) || !valid.contains(&self.rows) {
            return Err(DocError::BadCanvasSize);
        }
        if self.layers.is_empty() {
            return Err(DocError::NoLayer);
        }
        if self.frames.is_empty() {
            return Err(DocError::NoFrame);
        }
        if self.cels.len() != self.layers.len() * self.frames.len() {
            return Err(DocError::CelCount);
        }
        for grid in &self.cels {
            if grid.cols() != self.cols || grid.rows() != self.rows {
                return Err(DocError::CelSize);
            }
            for cell in grid.cells() {
                if let Some(ink) = cell.ink {
                    if !self.font.contains(ink.glyph) {
                        return Err(DocError::UnknownGlyph(ink.glyph));
                    }
                    if !self.palette.contains(ink.fg) {
                        return Err(DocError::UnknownColor(ink.fg));
                    }
                }
                if let Some(bg) = cell.bg
                    && !self.palette.contains(bg)
                {
                    return Err(DocError::UnknownColor(bg));
                }
            }
        }
        for (index, tag) in self.tags.iter().enumerate() {
            if tag.from > tag.to || tag.to >= self.frames.len() {
                return Err(DocError::BadTag(index));
            }
        }
        Ok(())
    }
}
```

- [ ] **Step 5: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core`
Expected: `test result: ok. 17 passed`.

- [ ] **Step 6: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_core
git commit -m "feat(core): grid, document, layer flattening and validation"
```

---

### Task 4: Opérations et historique

**Files:**
- Create: `crates/asciitect_core/src/op.rs`, `crates/asciitect_core/src/history.rs`
- Modify: `crates/asciitect_core/src/lib.rs`

**Interfaces:**
- Consumes: `Document`, `Cell`, `ColorId`, `GlyphId`, `Rgb`.
- Produces:
  - `CellChange { x: u32, y: u32, cell: Cell }`
  - `Op::SetCells { layer: usize, frame: usize, changes: Vec<CellChange> }`, `Op::SetPaletteColor { id: ColorId, rgb: Rgb }`
  - `CellRect { x: u32, y: u32, w: u32, h: u32 }`
  - `Dirty { None, Cells(CellRect), All }`, `Dirty::union(self, Dirty) -> Dirty`
  - `OpError { NoSuchCel, OutOfBounds, UnknownGlyph(GlyphId), UnknownColor(ColorId) }`
  - `Applied { inverse: Op, dirty: Dirty }`, `apply(&mut Document, &Op) -> Result<Applied, OpError>` — une opération refusée ne modifie rien.
  - `History` avec `new()`, `begin_group()`, `end_group()`, `apply(&mut Document, &Op) -> Result<Dirty, OpError>`, `undo(&mut Document) -> Dirty`, `redo(&mut Document) -> Dirty`, `can_undo()`, `can_redo()`.

- [ ] **Step 1: Écrire les tests qui échouent**

`crates/asciitect_core/src/op.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Font, Ink};

    fn doc() -> Document {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(1), Some('a'), vec![true]).unwrap();
        Document::new(3, 2, font).unwrap()
    }

    fn cell(glyph: u32) -> Cell {
        Cell { ink: Some(Ink { glyph: GlyphId(glyph), fg: ColorId(15) }), bg: None }
    }

    fn set(changes: Vec<CellChange>) -> Op {
        Op::SetCells { layer: 0, frame: 0, changes }
    }

    #[test]
    fn set_cells_returns_an_inverse_that_restores_the_document() {
        let mut doc = doc();
        let original = doc.clone();
        let op = set(vec![
            CellChange { x: 0, y: 0, cell: cell(1) },
            CellChange { x: 2, y: 1, cell: cell(1) },
        ]);
        let applied = apply(&mut doc, &op).unwrap();
        assert_eq!(doc.cel(0, 0).unwrap().get(2, 1), Some(cell(1)));
        assert_eq!(applied.dirty, Dirty::Cells(CellRect { x: 0, y: 0, w: 3, h: 2 }));
        apply(&mut doc, &applied.inverse).unwrap();
        assert_eq!(doc, original);
    }

    #[test]
    fn a_cell_changed_twice_in_one_op_is_restored() {
        let mut doc = doc();
        let original = doc.clone();
        let bg_only = Cell { ink: None, bg: Some(ColorId(1)) };
        let op = set(vec![
            CellChange { x: 1, y: 0, cell: cell(1) },
            CellChange { x: 1, y: 0, cell: bg_only },
        ]);
        let applied = apply(&mut doc, &op).unwrap();
        assert_eq!(doc.cel(0, 0).unwrap().get(1, 0), Some(bg_only));
        apply(&mut doc, &applied.inverse).unwrap();
        assert_eq!(doc, original);
    }

    #[test]
    fn a_rejected_op_changes_nothing() {
        let mut doc = doc();
        let original = doc.clone();
        let cases = [
            (set(vec![CellChange { x: 0, y: 0, cell: cell(1) }, CellChange { x: 3, y: 0, cell: cell(1) }]), OpError::OutOfBounds),
            (set(vec![CellChange { x: 0, y: 0, cell: cell(7) }]), OpError::UnknownGlyph(GlyphId(7))),
            (set(vec![CellChange { x: 0, y: 0, cell: Cell { ink: None, bg: Some(ColorId(99)) } }]), OpError::UnknownColor(ColorId(99))),
            (Op::SetCells { layer: 4, frame: 0, changes: Vec::new() }, OpError::NoSuchCel),
            (Op::SetPaletteColor { id: ColorId(99), rgb: Rgb::new(1, 2, 3) }, OpError::UnknownColor(ColorId(99))),
        ];
        for (op, expected) in cases {
            assert_eq!(apply(&mut doc, &op).unwrap_err(), expected);
            assert_eq!(doc, original);
        }
    }

    #[test]
    fn set_palette_color_dirties_everything_and_is_reversible() {
        let mut doc = doc();
        let original = doc.clone();
        let applied = apply(&mut doc, &Op::SetPaletteColor { id: ColorId(0), rgb: Rgb::new(9, 9, 9) }).unwrap();
        assert_eq!(doc.palette.get(ColorId(0)), Some(Rgb::new(9, 9, 9)));
        assert_eq!(applied.dirty, Dirty::All);
        apply(&mut doc, &applied.inverse).unwrap();
        assert_eq!(doc, original);
    }

    #[test]
    fn dirty_union() {
        let a = Dirty::Cells(CellRect { x: 1, y: 1, w: 1, h: 1 });
        let b = Dirty::Cells(CellRect { x: 3, y: 0, w: 2, h: 1 });
        assert_eq!(a.union(Dirty::None), a);
        assert_eq!(Dirty::None.union(b), b);
        assert_eq!(a.union(b), Dirty::Cells(CellRect { x: 1, y: 0, w: 4, h: 2 }));
        assert_eq!(a.union(Dirty::All), Dirty::All);
    }

    #[test]
    fn an_empty_change_list_is_not_dirty() {
        let mut doc = doc();
        assert_eq!(apply(&mut doc, &set(Vec::new())).unwrap().dirty, Dirty::None);
    }
}
```

`crates/asciitect_core/src/history.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, CellChange, ColorId, Font, GlyphId, Ink};

    fn doc() -> Document {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(1), Some('a'), vec![true]).unwrap();
        Document::new(3, 1, font).unwrap()
    }

    fn put(x: u32) -> Op {
        let cell = Cell { ink: Some(Ink { glyph: GlyphId(1), fg: ColorId(15) }), bg: None };
        Op::SetCells { layer: 0, frame: 0, changes: vec![CellChange { x, y: 0, cell }] }
    }

    #[test]
    fn undo_and_redo_walk_the_same_states() {
        let mut doc = doc();
        let mut history = History::new();
        let blank = doc.clone();
        history.apply(&mut doc, &put(0)).unwrap();
        let one = doc.clone();
        history.apply(&mut doc, &put(1)).unwrap();
        let two = doc.clone();

        assert_ne!(history.undo(&mut doc), Dirty::None);
        assert_eq!(doc, one);
        history.undo(&mut doc);
        assert_eq!(doc, blank);
        assert!(!history.can_undo());
        assert_eq!(history.undo(&mut doc), Dirty::None);

        history.redo(&mut doc);
        assert_eq!(doc, one);
        history.redo(&mut doc);
        assert_eq!(doc, two);
        assert!(!history.can_redo());
    }

    #[test]
    fn a_group_is_undone_and_redone_as_one_step() {
        let mut doc = doc();
        let mut history = History::new();
        let blank = doc.clone();
        history.begin_group();
        history.apply(&mut doc, &put(0)).unwrap();
        history.apply(&mut doc, &put(1)).unwrap();
        history.apply(&mut doc, &put(2)).unwrap();
        history.end_group();
        let full = doc.clone();

        history.undo(&mut doc);
        assert_eq!(doc, blank);
        history.redo(&mut doc);
        assert_eq!(doc, full);
        history.undo(&mut doc);
        assert_eq!(doc, blank);
    }

    #[test]
    fn a_new_edit_clears_redo_and_noops_are_not_recorded() {
        let mut doc = doc();
        let mut history = History::new();
        history.apply(&mut doc, &put(0)).unwrap();
        history.undo(&mut doc);
        assert!(history.can_redo());
        history.apply(&mut doc, &put(1)).unwrap();
        assert!(!history.can_redo());

        let mut fresh = History::new();
        let empty = Op::SetCells { layer: 0, frame: 0, changes: Vec::new() };
        assert_eq!(fresh.apply(&mut doc, &empty), Ok(Dirty::None));
        assert!(!fresh.can_undo());
        fresh.begin_group();
        fresh.end_group();
        assert!(!fresh.can_undo());
    }

    #[test]
    fn a_failed_op_is_not_recorded() {
        let mut doc = doc();
        let mut history = History::new();
        assert!(history.apply(&mut doc, &put(9)).is_err());
        assert!(!history.can_undo());
    }
}
```

Dans `crates/asciitect_core/src/lib.rs`, ajouter:
```rust
mod history;
mod op;

pub use history::History;
pub use op::{Applied, CellChange, CellRect, Dirty, Op, OpError, apply};
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core`
Expected: échec de compilation, `cannot find function 'apply'`.

- [ ] **Step 3: Écrire l'implémentation des opérations**

En tête de `crates/asciitect_core/src/op.rs`:
```rust
use std::fmt;

use crate::{Cell, ColorId, Document, GlyphId, Rgb};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellChange {
    pub x: u32,
    pub y: u32,
    pub cell: Cell,
}

/// An edit to a document. Every edit goes through an `Op`, so every edit can be undone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    /// Writes cells in order; a later change to the same cell wins.
    SetCells { layer: usize, frame: usize, changes: Vec<CellChange> },
    /// Replaces a palette entry, recoloring every cell that refers to it.
    SetPaletteColor { id: ColorId, rgb: Rgb },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

/// The part of the canvas an edit touched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dirty {
    None,
    Cells(CellRect),
    All,
}

impl Dirty {
    pub fn union(self, other: Dirty) -> Dirty {
        match (self, other) {
            (Dirty::None, dirty) | (dirty, Dirty::None) => dirty,
            (Dirty::All, _) | (_, Dirty::All) => Dirty::All,
            (Dirty::Cells(a), Dirty::Cells(b)) => {
                let x = a.x.min(b.x);
                let y = a.y.min(b.y);
                let right = (a.x + a.w).max(b.x + b.w);
                let bottom = (a.y + a.h).max(b.y + b.h);
                Dirty::Cells(CellRect { x, y, w: right - x, h: bottom - y })
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpError {
    NoSuchCel,
    OutOfBounds,
    UnknownGlyph(GlyphId),
    UnknownColor(ColorId),
}

impl fmt::Display for OpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchCel => write!(f, "no such layer or frame"),
            Self::OutOfBounds => write!(f, "cell outside the canvas"),
            Self::UnknownGlyph(id) => write!(f, "unknown glyph {}", id.0),
            Self::UnknownColor(id) => write!(f, "unknown color {}", id.0),
        }
    }
}

impl std::error::Error for OpError {}

#[derive(Debug)]
pub struct Applied {
    /// Applying this restores the document to its state before the edit.
    pub inverse: Op,
    pub dirty: Dirty,
}

/// Applies an edit. A rejected edit leaves the document untouched.
pub fn apply(doc: &mut Document, op: &Op) -> Result<Applied, OpError> {
    match op {
        Op::SetCells { layer, frame, changes } => {
            let grid = doc.cel(*layer, *frame).ok_or(OpError::NoSuchCel)?;
            for change in changes {
                if !grid.in_bounds(change.x as i32, change.y as i32) {
                    return Err(OpError::OutOfBounds);
                }
                if let Some(ink) = change.cell.ink {
                    if !doc.font.contains(ink.glyph) {
                        return Err(OpError::UnknownGlyph(ink.glyph));
                    }
                    if !doc.palette.contains(ink.fg) {
                        return Err(OpError::UnknownColor(ink.fg));
                    }
                }
                if let Some(bg) = change.cell.bg
                    && !doc.palette.contains(bg)
                {
                    return Err(OpError::UnknownColor(bg));
                }
            }
            let grid = doc.cel_mut(*layer, *frame).ok_or(OpError::NoSuchCel)?;
            let mut inverse = Vec::with_capacity(changes.len());
            let mut dirty = Dirty::None;
            for change in changes {
                let previous = grid
                    .set(change.x as i32, change.y as i32, change.cell)
                    .unwrap_or(Cell::EMPTY);
                inverse.push(CellChange { cell: previous, ..*change });
                dirty = dirty.union(Dirty::Cells(CellRect { x: change.x, y: change.y, w: 1, h: 1 }));
            }
            // Undo in reverse so a cell changed twice gets its first value back.
            inverse.reverse();
            Ok(Applied {
                inverse: Op::SetCells { layer: *layer, frame: *frame, changes: inverse },
                dirty,
            })
        }
        Op::SetPaletteColor { id, rgb } => {
            let previous = doc.palette.set(*id, *rgb).ok_or(OpError::UnknownColor(*id))?;
            Ok(Applied {
                inverse: Op::SetPaletteColor { id: *id, rgb: previous },
                dirty: Dirty::All,
            })
        }
    }
}
```

- [ ] **Step 4: Écrire l'implémentation de l'historique**

En tête de `crates/asciitect_core/src/history.rs`:
```rust
use crate::{Dirty, Document, Op, OpError, apply};

/// Linear undo/redo. Edits made between `begin_group` and `end_group`
/// (one pencil stroke, for instance) undo as a single step.
#[derive(Default)]
pub struct History {
    undo: Vec<Vec<Op>>,
    redo: Vec<Vec<Op>>,
    open: Option<Vec<Op>>,
}

impl History {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn begin_group(&mut self) {
        if self.open.is_none() {
            self.open = Some(Vec::new());
        }
    }

    pub fn end_group(&mut self) {
        if let Some(group) = self.open.take()
            && !group.is_empty()
        {
            self.undo.push(group);
        }
    }

    /// Applies an edit and records how to undo it. Edits that change nothing are not recorded.
    pub fn apply(&mut self, doc: &mut Document, op: &Op) -> Result<Dirty, OpError> {
        let applied = apply(doc, op)?;
        if applied.dirty == Dirty::None {
            return Ok(Dirty::None);
        }
        self.redo.clear();
        match &mut self.open {
            Some(group) => group.push(applied.inverse),
            None => self.undo.push(vec![applied.inverse]),
        }
        Ok(applied.dirty)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || self.open.as_ref().is_some_and(|group| !group.is_empty())
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self, doc: &mut Document) -> Dirty {
        self.end_group();
        Self::replay(&mut self.undo, &mut self.redo, doc)
    }

    pub fn redo(&mut self, doc: &mut Document) -> Dirty {
        self.end_group();
        Self::replay(&mut self.redo, &mut self.undo, doc)
    }

    /// Pops a group from `from`, applies it last-edit-first, and pushes the
    /// group that reverses it onto `to`.
    fn replay(from: &mut Vec<Vec<Op>>, to: &mut Vec<Vec<Op>>, doc: &mut Document) -> Dirty {
        let Some(group) = from.pop() else {
            return Dirty::None;
        };
        let mut dirty = Dirty::None;
        let mut reverse = Vec::with_capacity(group.len());
        for op in group.iter().rev() {
            // Recorded inverses were produced by `apply`, so they fit the state they restore.
            if let Ok(applied) = apply(doc, op) {
                dirty = dirty.union(applied.dirty);
                reverse.push(applied.inverse);
            }
        }
        to.push(reverse);
        dirty
    }
}
```

- [ ] **Step 5: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core`
Expected: `test result: ok. 27 passed`.

- [ ] **Step 6: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_core
git commit -m "feat(core): reversible operations and grouped undo history"
```

---

### Task 5: Formes (ligne, rectangle, remplissage)

**Files:**
- Create: `crates/asciitect_core/src/shape.rs`
- Modify: `crates/asciitect_core/src/lib.rs`

**Interfaces:**
- Consumes: `Grid`.
- Produces: `line_cells(from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)>` (extrémités incluses, de `from` vers `to`), `rect_cells(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)>` (contour, sans doublon), `flood_cells(&Grid, start: (i32, i32)) -> Vec<(i32, i32)>` (cellules identiques à celle de départ, reliées par les quatre côtés ; vide si le départ est hors grille).

- [ ] **Step 1: Écrire les tests qui échouent**

`crates/asciitect_core/src/shape.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cell, ColorId};

    #[test]
    fn line_includes_both_ends_in_order() {
        assert_eq!(line_cells((0, 0), (3, 0)), vec![(0, 0), (1, 0), (2, 0), (3, 0)]);
        assert_eq!(line_cells((2, 2), (0, 0)), vec![(2, 2), (1, 1), (0, 0)]);
        assert_eq!(line_cells((5, 5), (5, 5)), vec![(5, 5)]);
    }

    #[test]
    fn steep_line_has_one_cell_per_row() {
        let cells = line_cells((0, 0), (1, 4));
        assert_eq!(cells.len(), 5);
        assert_eq!(cells.first(), Some(&(0, 0)));
        assert_eq!(cells.last(), Some(&(1, 4)));
        for (row, cell) in cells.iter().enumerate() {
            assert_eq!(cell.1, row as i32);
        }
    }

    #[test]
    fn rect_is_an_outline_without_duplicates() {
        let mut cells = rect_cells((2, 2), (0, 0));
        cells.sort_unstable();
        assert_eq!(
            cells,
            vec![(0, 0), (0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1), (2, 2)]
        );
        assert_eq!(rect_cells((1, 1), (1, 1)), vec![(1, 1)]);
        assert_eq!(rect_cells((0, 0), (0, 2)).len(), 3);
        assert_eq!(rect_cells((0, 0), (2, 0)).len(), 3);
    }

    #[test]
    fn flood_stops_at_different_cells() {
        // . . X .
        // . X . .
        let wall = Cell { ink: None, bg: Some(ColorId(1)) };
        let mut grid = Grid::new(4, 2);
        grid.set(2, 0, wall);
        grid.set(1, 1, wall);
        let mut region = flood_cells(&grid, (0, 0));
        region.sort_unstable();
        assert_eq!(region, vec![(0, 0), (0, 1), (1, 0)]);
        let mut walls = flood_cells(&grid, (2, 0));
        walls.sort_unstable();
        assert_eq!(walls, vec![(2, 0)], "diagonal neighbors are not connected");
    }

    #[test]
    fn flood_from_outside_is_empty() {
        assert!(flood_cells(&Grid::new(2, 2), (-1, 0)).is_empty());
        assert!(flood_cells(&Grid::new(2, 2), (0, 2)).is_empty());
    }
}
```

Dans `crates/asciitect_core/src/lib.rs`, ajouter:
```rust
mod shape;

pub use shape::{flood_cells, line_cells, rect_cells};
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core shape`
Expected: échec de compilation, `cannot find function 'line_cells'`.

- [ ] **Step 3: Écrire l'implémentation**

En tête de `crates/asciitect_core/src/shape.rs`:
```rust
use crate::Grid;

/// Cells of a straight line, both ends included, ordered from `from` to `to` (Bresenham).
pub fn line_cells(from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
    let (mut x, mut y) = from;
    let dx = (to.0 - x).abs();
    let dy = -(to.1 - y).abs();
    let step_x = if x < to.0 { 1 } else { -1 };
    let step_y = if y < to.1 { 1 } else { -1 };
    let mut error = dx + dy;
    let mut cells = Vec::new();
    loop {
        cells.push((x, y));
        if (x, y) == to {
            break;
        }
        let doubled = 2 * error;
        if doubled >= dy {
            error += dy;
            x += step_x;
        }
        if doubled <= dx {
            error += dx;
            y += step_y;
        }
    }
    cells
}

/// Outline of the rectangle spanned by two corners, each cell once.
pub fn rect_cells(a: (i32, i32), b: (i32, i32)) -> Vec<(i32, i32)> {
    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
    let mut cells = Vec::new();
    for x in x0..=x1 {
        cells.push((x, y0));
        if y1 != y0 {
            cells.push((x, y1));
        }
    }
    for y in (y0 + 1)..y1 {
        cells.push((x0, y));
        if x1 != x0 {
            cells.push((x1, y));
        }
    }
    cells
}

/// Cells equal to the start cell and connected to it by their sides.
pub fn flood_cells(grid: &Grid, start: (i32, i32)) -> Vec<(i32, i32)> {
    let Some(target) = grid.get(start.0, start.1) else {
        return Vec::new();
    };
    let cols = grid.cols() as usize;
    let mut seen = vec![false; cols * grid.rows() as usize];
    let mut region = Vec::new();
    let mut pending = vec![start];
    seen[start.1 as usize * cols + start.0 as usize] = true;
    while let Some((x, y)) = pending.pop() {
        region.push((x, y));
        for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if grid.get(nx, ny) != Some(target) {
                continue;
            }
            let index = ny as usize * cols + nx as usize;
            if !seen[index] {
                seen[index] = true;
                pending.push((nx, ny));
            }
        }
    }
    region
}
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core shape`
Expected: `test result: ok. 5 passed`.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_core
git commit -m "feat(core): line, rectangle and flood fill shapes"
```

---

### Task 6: Session — outils de peinture

**Files:**
- Create: `crates/asciitect_core/src/session.rs`
- Modify: `crates/asciitect_core/src/lib.rs`

**Interfaces:**
- Consumes: `Document`, `History`, `Op`, `Dirty`, `Cell`, `Ink`, `CellChange`, `ColorId`, `GlyphId`, `Rgb`, `line_cells`, `rect_cells`, `flood_cells`.
- Produces:
  - `Tool { Pencil, Eraser, Line, Rect, Fill, Picker, Select, Text }`
  - `Brush { glyph: Option<GlyphId>, fg: ColorId, bg: Option<ColorId> }`, `Brush::cell(self) -> Cell`
  - `Session` avec champs publics `tool: Tool`, `brush: Brush`, et `new(Document) -> Session`, `doc() -> &Document`, `into_document(self) -> Document`, `revision() -> u64` (augmente à chaque modification du document), `layer()`, `frame()`, `set_layer(usize) -> bool`, `set_frame(usize) -> bool`, `pointer_down(x: i32, y: i32)`, `pointer_drag(x, y)`, `pointer_up(x, y)`, `preview() -> Vec<(i32, i32)>` (cellules que la ligne ou le rectangle en cours peindrait), `undo()`, `redo()`, `can_undo()`, `can_redo()`, `add_color(Rgb) -> ColorId`, `set_palette_color(ColorId, Rgb)`.
  - Pinceau initial : glyphe `#` s'il existe (sinon le premier de la police), couleur de trait = dernière entrée de la palette, fond transparent.
  - Les coordonnées sont en cellules ; elles peuvent sortir du canevas.

- [ ] **Step 1: Écrire les tests qui échouent**

`crates/asciitect_core/src/session.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Font;

    fn document() -> Document {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
        font.insert(GlyphId(65), Some('A'), vec![true]).unwrap();
        Document::new(6, 4, font).unwrap()
    }

    fn session() -> Session {
        Session::new(document())
    }

    fn at(session: &Session, x: i32, y: i32) -> Cell {
        session.doc().cel(0, 0).unwrap().get(x, y).unwrap()
    }

    fn click(session: &mut Session, x: i32, y: i32) {
        session.pointer_down(x, y);
        session.pointer_up(x, y);
    }

    fn drag(session: &mut Session, from: (i32, i32), to: (i32, i32)) {
        session.pointer_down(from.0, from.1);
        session.pointer_drag(to.0, to.1);
        session.pointer_up(to.0, to.1);
    }

    fn painted(session: &Session) -> usize {
        session.doc().cel(0, 0).unwrap().cells().iter().filter(|c| !c.is_empty()).count()
    }

    #[test]
    fn the_initial_brush_is_usable() {
        let s = session();
        assert_eq!(s.brush.glyph, Some(GlyphId(35)));
        assert_eq!(s.brush.fg, ColorId(15));
        assert_eq!(s.brush.bg, None);
        assert_eq!(s.tool, Tool::Pencil);
    }

    #[test]
    fn pencil_paints_the_brush_cell() {
        let mut s = session();
        s.brush.bg = Some(ColorId(1));
        click(&mut s, 2, 1);
        let expected = Cell { ink: Some(Ink { glyph: GlyphId(35), fg: ColorId(15) }), bg: Some(ColorId(1)) };
        assert_eq!(at(&s, 2, 1), expected);
        assert_eq!(s.revision(), 1);
    }

    #[test]
    fn a_pencil_stroke_has_no_gaps_and_undoes_as_one_step() {
        let mut s = session();
        drag(&mut s, (0, 0), (5, 0));
        assert_eq!(painted(&s), 6);
        s.undo();
        assert_eq!(painted(&s), 0);
        assert!(!s.can_undo());
        s.redo();
        assert_eq!(painted(&s), 6);
    }

    #[test]
    fn eraser_clears_cells() {
        let mut s = session();
        drag(&mut s, (0, 0), (5, 0));
        s.tool = Tool::Eraser;
        drag(&mut s, (1, 0), (2, 0));
        assert_eq!(painted(&s), 4);
        assert!(at(&s, 1, 0).is_empty());
    }

    #[test]
    fn line_previews_while_dragging_and_commits_on_release() {
        let mut s = session();
        s.tool = Tool::Line;
        s.pointer_down(0, 0);
        s.pointer_drag(3, 3);
        assert_eq!(s.preview(), vec![(0, 0), (1, 1), (2, 2), (3, 3)]);
        assert_eq!(painted(&s), 0, "nothing is written before release");
        s.pointer_up(3, 3);
        assert_eq!(painted(&s), 4);
        assert!(s.preview().is_empty());
        s.undo();
        assert_eq!(painted(&s), 0);
    }

    #[test]
    fn rect_draws_an_outline() {
        let mut s = session();
        s.tool = Tool::Rect;
        drag(&mut s, (1, 0), (4, 3));
        assert_eq!(painted(&s), 12);
        assert!(at(&s, 2, 1).is_empty());
    }

    #[test]
    fn fill_replaces_the_connected_region() {
        let mut s = session();
        s.tool = Tool::Rect;
        drag(&mut s, (0, 0), (3, 3));
        s.tool = Tool::Fill;
        s.brush.glyph = Some(GlyphId(65));
        click(&mut s, 1, 1);
        assert_eq!(at(&s, 1, 1).ink.unwrap().glyph, GlyphId(65));
        assert_eq!(at(&s, 2, 2).ink.unwrap().glyph, GlyphId(65));
        assert_eq!(at(&s, 0, 0).ink.unwrap().glyph, GlyphId(35), "the outline is untouched");
        assert!(at(&s, 5, 0).is_empty(), "outside the outline is untouched");
    }

    #[test]
    fn picker_loads_the_brush_from_a_cell() {
        let mut s = session();
        s.brush = Brush { glyph: Some(GlyphId(65)), fg: ColorId(4), bg: Some(ColorId(2)) };
        click(&mut s, 0, 0);
        s.brush = Brush { glyph: Some(GlyphId(35)), fg: ColorId(15), bg: None };
        s.tool = Tool::Picker;
        click(&mut s, 3, 3);
        assert_eq!(s.brush.glyph, Some(GlyphId(35)), "an empty cell leaves the brush alone");
        click(&mut s, 0, 0);
        assert_eq!(s.brush, Brush { glyph: Some(GlyphId(65)), fg: ColorId(4), bg: Some(ColorId(2)) });
    }

    #[test]
    fn a_locked_layer_ignores_painting() {
        let mut doc = document();
        doc.layer_mut(0).unwrap().locked = true;
        let mut s = Session::new(doc);
        drag(&mut s, (0, 0), (5, 0));
        s.tool = Tool::Fill;
        click(&mut s, 0, 0);
        assert_eq!(painted(&s), 0);
        assert_eq!(s.revision(), 0);
        assert!(!s.can_undo());
    }

    #[test]
    fn gestures_outside_the_canvas_are_clipped() {
        let mut s = session();
        drag(&mut s, (-3, 1), (9, 1));
        assert_eq!(painted(&s), 6);
        s.tool = Tool::Line;
        drag(&mut s, (i32::MIN, i32::MIN), (i32::MAX, i32::MAX));
        s.tool = Tool::Rect;
        drag(&mut s, (-100, -100), (100, 100));
        s.tool = Tool::Fill;
        click(&mut s, -1, -1);
        s.tool = Tool::Picker;
        click(&mut s, 99, 99);
        s.pointer_drag(1, 1);
        s.pointer_up(1, 1);
    }

    #[test]
    fn an_invalid_brush_paints_nothing() {
        let mut s = session();
        s.brush.glyph = Some(GlyphId(999));
        click(&mut s, 0, 0);
        assert_eq!(painted(&s), 0);
        assert_eq!(s.revision(), 0);
    }

    #[test]
    fn palette_edits_are_undoable_and_added_colors_are_reused() {
        let mut s = session();
        let id = s.add_color(Rgb::new(1, 2, 3));
        assert_eq!(id, ColorId(16));
        assert_eq!(s.add_color(Rgb::new(1, 2, 3)), id);
        s.set_palette_color(id, Rgb::new(9, 9, 9));
        assert_eq!(s.doc().palette.get(id), Some(Rgb::new(9, 9, 9)));
        s.undo();
        assert_eq!(s.doc().palette.get(id), Some(Rgb::new(1, 2, 3)));
    }

    #[test]
    fn layer_and_frame_selection_is_validated() {
        let mut doc = document();
        doc.add_layer("Top");
        let mut s = Session::new(doc);
        assert!(s.set_layer(1));
        assert!(!s.set_layer(2));
        assert!(!s.set_frame(1));
        assert_eq!((s.layer(), s.frame()), (1, 0));
        click(&mut s, 0, 0);
        assert!(s.doc().cel(0, 0).unwrap().get(0, 0).unwrap().is_empty());
        assert!(!s.doc().cel(1, 0).unwrap().get(0, 0).unwrap().is_empty());
    }
}
```

Dans `crates/asciitect_core/src/lib.rs`, ajouter:
```rust
mod session;

pub use session::{Brush, Session, Tool};
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core session`
Expected: échec de compilation, `cannot find type 'Session'`.

- [ ] **Step 3: Écrire l'implémentation**

En tête de `crates/asciitect_core/src/session.rs`:
```rust
use std::collections::BTreeMap;

use crate::{
    Cell, CellChange, ColorId, Dirty, Document, GlyphId, History, Ink, Op, Rgb, flood_cells,
    line_cells, rect_cells,
};

/// Pointer coordinates are clamped to this range so shapes stay bounded.
const POINTER_LIMIT: i32 = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Pencil,
    Eraser,
    Line,
    Rect,
    Fill,
    Picker,
    Select,
    Text,
}

/// What the painting tools write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brush {
    pub glyph: Option<GlyphId>,
    pub fg: ColorId,
    pub bg: Option<ColorId>,
}

impl Brush {
    pub fn cell(self) -> Cell {
        Cell { ink: self.glyph.map(|glyph| Ink { glyph, fg: self.fg }), bg: self.bg }
    }
}

struct Drag {
    start: (i32, i32),
    last: (i32, i32),
}

/// An editing session: a document, its undo history and the tool state.
/// The interface only forwards gestures here; every rule lives on this side.
pub struct Session {
    doc: Document,
    history: History,
    pub tool: Tool,
    pub brush: Brush,
    layer: usize,
    frame: usize,
    drag: Option<Drag>,
    revision: u64,
}

fn clamp(x: i32, y: i32) -> (i32, i32) {
    (x.clamp(-POINTER_LIMIT, POINTER_LIMIT), y.clamp(-POINTER_LIMIT, POINTER_LIMIT))
}

impl Session {
    pub fn new(mut doc: Document) -> Self {
        let fg = match doc.palette.len() {
            0 => doc.palette.push(Rgb::new(255, 255, 255)),
            count => ColorId(count as u32 - 1),
        };
        let glyph = doc.font.by_char('#').or_else(|| doc.font.glyphs().first().map(|g| g.id()));
        Self {
            doc,
            history: History::new(),
            tool: Tool::Pencil,
            brush: Brush { glyph, fg, bg: None },
            layer: 0,
            frame: 0,
            drag: None,
            revision: 0,
        }
    }

    pub fn doc(&self) -> &Document {
        &self.doc
    }

    pub fn into_document(self) -> Document {
        self.doc
    }

    /// Grows by one each time the document changes.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn layer(&self) -> usize {
        self.layer
    }

    pub fn frame(&self) -> usize {
        self.frame
    }

    pub fn set_layer(&mut self, layer: usize) -> bool {
        let valid = layer < self.doc.layers().len();
        if valid {
            self.layer = layer;
        }
        valid
    }

    pub fn set_frame(&mut self, frame: usize) -> bool {
        let valid = frame < self.doc.frames().len();
        if valid {
            self.frame = frame;
        }
        valid
    }

    pub fn pointer_down(&mut self, x: i32, y: i32) {
        let point = clamp(x, y);
        self.drag = Some(Drag { start: point, last: point });
        match self.tool {
            Tool::Pencil => {
                self.history.begin_group();
                self.paint(&[point], self.brush.cell());
            }
            Tool::Eraser => {
                self.history.begin_group();
                self.paint(&[point], Cell::EMPTY);
            }
            Tool::Fill => self.fill(point),
            Tool::Picker => self.pick(point),
            Tool::Line | Tool::Rect | Tool::Select | Tool::Text => {}
        }
    }

    pub fn pointer_drag(&mut self, x: i32, y: i32) {
        let point = clamp(x, y);
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        let previous = std::mem::replace(&mut drag.last, point);
        match self.tool {
            Tool::Pencil => self.paint(&line_cells(previous, point), self.brush.cell()),
            Tool::Eraser => self.paint(&line_cells(previous, point), Cell::EMPTY),
            _ => {}
        }
    }

    pub fn pointer_up(&mut self, x: i32, y: i32) {
        let point = clamp(x, y);
        let Some(drag) = self.drag.take() else {
            return;
        };
        match self.tool {
            Tool::Pencil | Tool::Eraser => self.history.end_group(),
            Tool::Line => self.paint(&line_cells(drag.start, point), self.brush.cell()),
            Tool::Rect => self.paint(&rect_cells(drag.start, point), self.brush.cell()),
            _ => {}
        }
    }

    /// Cells the line or rectangle being dragged would paint on release.
    pub fn preview(&self) -> Vec<(i32, i32)> {
        match (&self.drag, self.tool) {
            (Some(drag), Tool::Line) => line_cells(drag.start, drag.last),
            (Some(drag), Tool::Rect) => rect_cells(drag.start, drag.last),
            _ => Vec::new(),
        }
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    pub fn undo(&mut self) {
        if self.history.undo(&mut self.doc) != Dirty::None {
            self.revision += 1;
        }
    }

    pub fn redo(&mut self) {
        if self.history.redo(&mut self.doc) != Dirty::None {
            self.revision += 1;
        }
    }

    /// Returns the palette entry for a color, adding it if needed.
    /// Growing the palette is not an undo step: an unused entry is harmless.
    pub fn add_color(&mut self, rgb: Rgb) -> ColorId {
        let before = self.doc.palette.len();
        let id = self.doc.palette.find_or_push(rgb);
        if self.doc.palette.len() != before {
            self.revision += 1;
        }
        id
    }

    /// Recolors every cell that refers to `id`.
    pub fn set_palette_color(&mut self, id: ColorId, rgb: Rgb) {
        self.commit(&Op::SetPaletteColor { id, rgb });
    }

    fn locked(&self) -> bool {
        self.doc.layers()[self.layer].locked
    }

    fn commit(&mut self, op: &Op) {
        if let Ok(dirty) = self.history.apply(&mut self.doc, op)
            && dirty != Dirty::None
        {
            self.revision += 1;
        }
    }

    /// Writes cells on the current layer and frame as one edit.
    /// Out-of-canvas positions are dropped; a later change to the same cell wins.
    fn write(&mut self, changes: impl IntoIterator<Item = (i32, i32, Cell)>) {
        if self.locked() {
            return;
        }
        let Some(grid) = self.doc.cel(self.layer, self.frame) else {
            return;
        };
        let mut merged: BTreeMap<(u32, u32), Cell> = BTreeMap::new();
        for (x, y, cell) in changes {
            if grid.in_bounds(x, y) {
                merged.insert((y as u32, x as u32), cell);
            }
        }
        let changes: Vec<CellChange> = merged
            .into_iter()
            .filter(|&((y, x), cell)| grid.get(x as i32, y as i32) != Some(cell))
            .map(|((y, x), cell)| CellChange { x, y, cell })
            .collect();
        if changes.is_empty() {
            return;
        }
        self.commit(&Op::SetCells { layer: self.layer, frame: self.frame, changes });
    }

    fn paint(&mut self, points: &[(i32, i32)], cell: Cell) {
        self.write(points.iter().map(|&(x, y)| (x, y, cell)));
    }

    fn fill(&mut self, point: (i32, i32)) {
        let Some(grid) = self.doc.cel(self.layer, self.frame) else {
            return;
        };
        let region = flood_cells(grid, point);
        self.paint(&region, self.brush.cell());
    }

    fn pick(&mut self, point: (i32, i32)) {
        let cell = self.doc.cel(self.layer, self.frame).and_then(|grid| grid.get(point.0, point.1));
        let Some(cell) = cell.filter(|cell| !cell.is_empty()) else {
            return;
        };
        if let Some(ink) = cell.ink {
            self.brush.glyph = Some(ink.glyph);
            self.brush.fg = ink.fg;
        } else {
            self.brush.glyph = None;
        }
        self.brush.bg = cell.bg;
    }
}
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core session`
Expected: `test result: ok. 13 passed`.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_core
git commit -m "feat(core): editing session with painting tools"
```

---

### Task 7: Session — sélection, presse-papiers et texte

**Files:**
- Modify: `crates/asciitect_core/src/session.rs`, `crates/asciitect_core/src/lib.rs`

**Interfaces:**
- Consumes: la `Session` de la tâche 6, `CellRect`.
- Produces (méthodes ajoutées à `Session`): `selection() -> Option<CellRect>`, `select_all()`, `clear_selection()`, `copy()`, `cut()`, `delete_selection()`, `paste(x: i32, y: i32)` (coin haut-gauche ; les cellules vides du presse-papiers n'effacent rien ; la sélection devient le bloc collé), `move_selection(dx: i32, dy: i32)`, `text_cursor() -> Option<TextCursor>`, `type_char(char)`, `text_newline()`, `text_backspace()`. Type `TextCursor { pub x: i32, pub y: i32, .. }`.
- Comportement des gestes : avec `Tool::Select`, glisser hors de la sélection en trace une nouvelle (rognée au canevas) ; glisser depuis l'intérieur de la sélection la déplace. Avec `Tool::Text`, un appui dans le canevas pose le curseur ; un appui dehors le retire.

- [ ] **Step 1: Écrire les tests qui échouent**

Dans le module `tests` de `crates/asciitect_core/src/session.rs`, ajouter à la fin du module (`CellRect` y sera visible par `use super::*;` une fois importé par l'implémentation de l'étape 3):
```rust
    fn put(session: &mut Session, x: i32, y: i32, glyph: u32) {
        session.tool = Tool::Pencil;
        session.brush.glyph = Some(GlyphId(glyph));
        click(session, x, y);
    }

    fn glyph_at(session: &Session, x: i32, y: i32) -> Option<u32> {
        at(session, x, y).ink.map(|ink| ink.glyph.0)
    }

    fn select(session: &mut Session, from: (i32, i32), to: (i32, i32)) {
        session.tool = Tool::Select;
        drag(session, from, to);
    }

    #[test]
    fn select_drag_gives_a_normalized_clipped_rect() {
        let mut s = session();
        select(&mut s, (4, 3), (1, 1));
        assert_eq!(s.selection(), Some(CellRect { x: 1, y: 1, w: 4, h: 3 }));
        select(&mut s, (5, 0), (20, 20));
        assert_eq!(s.selection(), Some(CellRect { x: 5, y: 0, w: 1, h: 4 }));
        select(&mut s, (-5, -5), (-1, -1));
        assert_eq!(s.selection(), None);
        s.select_all();
        assert_eq!(s.selection(), Some(CellRect { x: 0, y: 0, w: 6, h: 4 }));
        s.clear_selection();
        assert_eq!(s.selection(), None);
    }

    #[test]
    fn copy_and_paste_duplicate_a_block_and_skip_empty_cells() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 1, 65);
        put(&mut s, 4, 0, 65);
        select(&mut s, (0, 0), (1, 1));
        s.copy();
        s.paste(3, 0);
        assert_eq!(glyph_at(&s, 3, 0), Some(35));
        assert_eq!(glyph_at(&s, 4, 1), Some(65));
        assert_eq!(glyph_at(&s, 4, 0), Some(65), "empty clipboard cells do not erase");
        assert_eq!(glyph_at(&s, 0, 0), Some(35), "the source is kept");
        assert_eq!(s.selection(), Some(CellRect { x: 3, y: 0, w: 2, h: 2 }));
    }

    #[test]
    fn cut_and_delete_clear_the_selected_cells() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (0, 0));
        s.cut();
        assert_eq!(glyph_at(&s, 0, 0), None);
        s.paste(5, 3);
        assert_eq!(glyph_at(&s, 5, 3), Some(35));
        select(&mut s, (1, 0), (1, 0));
        s.delete_selection();
        assert_eq!(glyph_at(&s, 1, 0), None);
    }

    #[test]
    fn paste_across_the_edge_is_clipped() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (1, 0));
        s.copy();
        s.paste(5, 3);
        assert_eq!(glyph_at(&s, 5, 3), Some(35));
        assert_eq!(s.selection(), Some(CellRect { x: 5, y: 3, w: 1, h: 1 }));
        s.paste(-1, 0);
        assert_eq!(glyph_at(&s, 0, 0), Some(65));
        s.paste(50, 50);
        assert_eq!(s.selection(), None);
    }

    #[test]
    fn move_selection_moves_cells_and_undoes_as_one_step() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (1, 0));
        s.move_selection(1, 2);
        assert_eq!(glyph_at(&s, 0, 0), None);
        assert_eq!(glyph_at(&s, 1, 2), Some(35));
        assert_eq!(glyph_at(&s, 2, 2), Some(65));
        assert_eq!(s.selection(), Some(CellRect { x: 1, y: 2, w: 2, h: 1 }));
        s.undo();
        assert_eq!(glyph_at(&s, 0, 0), Some(35));
        assert_eq!(glyph_at(&s, 1, 0), Some(65));
        assert_eq!(glyph_at(&s, 1, 2), None);
    }

    #[test]
    fn moving_onto_its_own_cells_keeps_every_cell() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        put(&mut s, 1, 0, 65);
        select(&mut s, (0, 0), (1, 0));
        s.move_selection(1, 0);
        assert_eq!(glyph_at(&s, 0, 0), None);
        assert_eq!(glyph_at(&s, 1, 0), Some(35));
        assert_eq!(glyph_at(&s, 2, 0), Some(65));
    }

    #[test]
    fn dragging_inside_the_selection_moves_it() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        select(&mut s, (0, 0), (1, 1));
        drag(&mut s, (1, 1), (3, 2));
        assert_eq!(glyph_at(&s, 0, 0), None);
        assert_eq!(glyph_at(&s, 2, 1), Some(35));
        assert_eq!(s.selection(), Some(CellRect { x: 2, y: 1, w: 2, h: 2 }));
    }

    #[test]
    fn moving_off_the_canvas_drops_the_cells_and_the_selection() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        select(&mut s, (0, 0), (0, 0));
        s.move_selection(-3, 0);
        assert_eq!(painted(&s), 0);
        assert_eq!(s.selection(), None);
    }

    #[test]
    fn a_locked_layer_ignores_selection_edits() {
        let mut s = session();
        put(&mut s, 0, 0, 35);
        let mut doc = s.into_document();
        doc.layer_mut(0).unwrap().locked = true;
        let mut s = Session::new(doc);
        select(&mut s, (0, 0), (0, 0));
        s.move_selection(1, 0);
        assert_eq!(s.selection(), Some(CellRect { x: 0, y: 0, w: 1, h: 1 }));
        s.delete_selection();
        s.cut();
        s.paste(2, 2);
        s.tool = Tool::Text;
        click(&mut s, 3, 3);
        s.type_char('A');
        assert_eq!(glyph_at(&s, 0, 0), Some(35));
        assert_eq!(painted(&s), 1);
    }

    #[test]
    fn typing_writes_glyphs_and_moves_the_cursor() {
        let mut s = session();
        s.brush.fg = ColorId(4);
        s.tool = Tool::Text;
        click(&mut s, 1, 1);
        assert_eq!(s.text_cursor().map(|c| (c.x, c.y)), Some((1, 1)));
        s.type_char('A');
        s.type_char('#');
        s.type_char('?');
        assert_eq!(glyph_at(&s, 1, 1), Some(65));
        assert_eq!(glyph_at(&s, 2, 1), Some(35));
        assert_eq!(at(&s, 1, 1).ink.unwrap().fg, ColorId(4));
        assert_eq!(s.text_cursor().map(|c| (c.x, c.y)), Some((3, 1)), "unknown characters are skipped");
        s.text_newline();
        s.type_char('A');
        assert_eq!(glyph_at(&s, 1, 2), Some(65));
        s.text_backspace();
        assert_eq!(glyph_at(&s, 1, 2), None);
        s.text_backspace();
        assert_eq!(s.text_cursor().map(|c| (c.x, c.y)), Some((1, 2)), "backspace stops at the line start");
    }

    #[test]
    fn typing_past_the_edge_or_without_a_cursor_is_harmless() {
        let mut s = session();
        s.type_char('A');
        s.text_newline();
        s.text_backspace();
        assert_eq!(painted(&s), 0);
        s.tool = Tool::Text;
        click(&mut s, 5, 0);
        s.type_char('A');
        s.type_char('A');
        assert_eq!(painted(&s), 1);
        assert_eq!(s.text_cursor().map(|c| c.x), Some(7));
        click(&mut s, -1, 0);
        assert_eq!(s.text_cursor(), None);
    }
```

Dans `crates/asciitect_core/src/lib.rs`, remplacer `pub use session::{Brush, Session, Tool};` par:
```rust
pub use session::{Brush, Session, TextCursor, Tool};
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core session`
Expected: échec de compilation, `no method named 'selection' found`.

- [ ] **Step 3: Écrire l'implémentation**

Dans `crates/asciitect_core/src/session.rs`:

Ajouter `CellRect` à l'import `use crate::{...}`.

Remplacer la définition de `Drag` par:
```rust
struct Drag {
    start: (i32, i32),
    last: (i32, i32),
    /// The drag started inside the selection and moves it.
    moving: bool,
}

struct Clip {
    w: u32,
    h: u32,
    cells: Vec<Cell>,
}

/// Where the next typed character goes. `home_x` is the column a new line returns to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextCursor {
    pub x: i32,
    pub y: i32,
    home_x: i32,
}

fn rect_points(rect: CellRect) -> impl Iterator<Item = (i32, i32)> {
    (rect.y..rect.y + rect.h)
        .flat_map(move |y| (rect.x..rect.x + rect.w).map(move |x| (x as i32, y as i32)))
}

fn rect_contains(rect: CellRect, point: (i32, i32)) -> bool {
    let (x, y) = (i64::from(point.0), i64::from(point.1));
    let (left, top) = (i64::from(rect.x), i64::from(rect.y));
    x >= left && x < left + i64::from(rect.w) && y >= top && y < top + i64::from(rect.h)
}
```

Dans `struct Session`, ajouter après `drag: Option<Drag>,`:
```rust
    selection: Option<CellRect>,
    clipboard: Option<Clip>,
    text_cursor: Option<TextCursor>,
```
et dans `Session::new`, après `drag: None,`:
```rust
            selection: None,
            clipboard: None,
            text_cursor: None,
```

Dans `pointer_down`, remplacer la ligne `self.drag = Some(Drag { start: point, last: point });` par:
```rust
        let moving = self.tool == Tool::Select
            && self.selection.is_some_and(|rect| rect_contains(rect, point));
        self.drag = Some(Drag { start: point, last: point, moving });
```
et remplacer le bras `Tool::Line | Tool::Rect | Tool::Select | Tool::Text => {}` par:
```rust
            Tool::Select => {
                if !moving {
                    self.selection = None;
                }
            }
            Tool::Text => {
                let inside = self
                    .doc
                    .cel(self.layer, self.frame)
                    .is_some_and(|grid| grid.in_bounds(point.0, point.1));
                self.text_cursor =
                    inside.then_some(TextCursor { x: point.0, y: point.1, home_x: point.0 });
            }
            Tool::Line | Tool::Rect => {}
```

Dans `pointer_up`, ajouter avant le bras `_ => {}`:
```rust
            Tool::Select => {
                if drag.moving {
                    self.move_selection(point.0 - drag.start.0, point.1 - drag.start.1);
                } else {
                    self.selection = self.clip_rect(drag.start, point);
                }
            }
```

Ajouter dans `impl Session`, avant `fn locked`:
```rust
    pub fn selection(&self) -> Option<CellRect> {
        self.selection
    }

    pub fn select_all(&mut self) {
        self.selection =
            Some(CellRect { x: 0, y: 0, w: self.doc.cols(), h: self.doc.rows() });
    }

    pub fn clear_selection(&mut self) {
        self.selection = None;
    }

    pub fn copy(&mut self) {
        let (Some(rect), Some(grid)) = (self.selection, self.doc.cel(self.layer, self.frame))
        else {
            return;
        };
        let cells =
            rect_points(rect).map(|(x, y)| grid.get(x, y).unwrap_or(Cell::EMPTY)).collect();
        self.clipboard = Some(Clip { w: rect.w, h: rect.h, cells });
    }

    pub fn cut(&mut self) {
        self.copy();
        self.delete_selection();
    }

    pub fn delete_selection(&mut self) {
        let Some(rect) = self.selection else {
            return;
        };
        self.write(rect_points(rect).map(|(x, y)| (x, y, Cell::EMPTY)));
    }

    /// Pastes the clipboard with its top-left corner at `(x, y)`.
    /// Empty clipboard cells leave the canvas untouched.
    pub fn paste(&mut self, x: i32, y: i32) {
        let Some(clip) = self.clipboard.take() else {
            return;
        };
        let (x, y) = clamp(x, y);
        let changes: Vec<(i32, i32, Cell)> = clip
            .cells
            .iter()
            .enumerate()
            .filter(|(_, cell)| !cell.is_empty())
            .map(|(index, &cell)| {
                let (column, row) = (index as u32 % clip.w, index as u32 / clip.w);
                (x + column as i32, y + row as i32, cell)
            })
            .collect();
        self.write(changes);
        self.selection = self.clip_rect((x, y), (x + clip.w as i32 - 1, y + clip.h as i32 - 1));
        self.clipboard = Some(clip);
    }

    /// Moves the selected cells; what they leave behind becomes empty.
    pub fn move_selection(&mut self, dx: i32, dy: i32) {
        if self.locked() || (dx == 0 && dy == 0) {
            return;
        }
        let (Some(rect), Some(grid)) = (self.selection, self.doc.cel(self.layer, self.frame))
        else {
            return;
        };
        let (dx, dy) = clamp(dx, dy);
        let mut changes = Vec::new();
        let mut moved = Vec::new();
        for (x, y) in rect_points(rect) {
            changes.push((x, y, Cell::EMPTY));
            let cell = grid.get(x, y).unwrap_or(Cell::EMPTY);
            if !cell.is_empty() {
                moved.push((x + dx, y + dy, cell));
            }
        }
        // Moved cells come last so they win over the cleared source cells.
        changes.extend(moved);
        self.write(changes);
        let (x, y) = (rect.x as i32 + dx, rect.y as i32 + dy);
        self.selection = self.clip_rect((x, y), (x + rect.w as i32 - 1, y + rect.h as i32 - 1));
    }

    pub fn text_cursor(&self) -> Option<TextCursor> {
        self.text_cursor
    }

    /// Writes the glyph standing for `ch` at the cursor and advances.
    /// Characters the font does not have are skipped.
    pub fn type_char(&mut self, ch: char) {
        let Some(cursor) = self.text_cursor else {
            return;
        };
        let Some(glyph) = self.doc.font.by_char(ch) else {
            return;
        };
        let cell = Cell { ink: Some(Ink { glyph, fg: self.brush.fg }), bg: self.brush.bg };
        self.write([(cursor.x, cursor.y, cell)]);
        self.text_cursor = Some(TextCursor { x: cursor.x.saturating_add(1), ..cursor });
    }

    pub fn text_newline(&mut self) {
        if let Some(cursor) = self.text_cursor.as_mut() {
            cursor.x = cursor.home_x;
            cursor.y = cursor.y.saturating_add(1);
        }
    }

    pub fn text_backspace(&mut self) {
        let Some(cursor) = self.text_cursor else {
            return;
        };
        if cursor.x <= cursor.home_x {
            return;
        }
        let cursor = TextCursor { x: cursor.x - 1, ..cursor };
        self.write([(cursor.x, cursor.y, Cell::EMPTY)]);
        self.text_cursor = Some(cursor);
    }

    /// The rectangle spanned by two corners, clipped to the canvas.
    fn clip_rect(&self, a: (i32, i32), b: (i32, i32)) -> Option<CellRect> {
        let left = a.0.min(b.0).max(0);
        let top = a.1.min(b.1).max(0);
        let right = a.0.max(b.0).min(self.doc.cols() as i32 - 1);
        let bottom = a.1.max(b.1).min(self.doc.rows() as i32 - 1);
        (left <= right && top <= bottom).then(|| CellRect {
            x: left as u32,
            y: top as u32,
            w: (right - left + 1) as u32,
            h: (bottom - top + 1) as u32,
        })
    }
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core session`
Expected: `test result: ok. 24 passed`.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_core
git commit -m "feat(core): selection, clipboard and text entry"
```

---

### Task 8: Rendu

**Files:**
- Create: `crates/asciitect_render/Cargo.toml`, `crates/asciitect_render/src/lib.rs`
- Modify: `verify.ps1`

**Interfaces:**
- Consumes: `Document::flatten`, `Grid::cells`, `Font::get`, `Glyph::bits`, `Palette::get`.
- Produces: `MAX_PIXELS: u64 = 1 << 26`, `MAX_SCALE: u32 = 64`, `Image { width: u32, height: u32, rgba: Vec<u8> }` (4 octets par pixel, ligne par ligne), `render_grid(&Grid, &Font, &Palette, scale: u32) -> Option<Image>`, `render_frame(&Document, frame: usize, scale: u32) -> Option<Image>`. `None` si l'échelle n'est pas entre 1 et 64, si la frame n'existe pas ou si l'image dépasse `MAX_PIXELS`. Un fond transparent donne des pixels d'alpha 0.

- [ ] **Step 1: Créer la crate et écrire les tests qui échouent**

`crates/asciitect_render/Cargo.toml`:
```toml
[package]
name = "asciitect_render"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
asciitect_core = { path = "../asciitect_core" }
```

`crates/asciitect_render/src/lib.rs`:
```rust
//! Turns a frame into pixels. Deterministic: the same input gives the same image.

#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::{Cell, ColorId, GlyphId, Ink};

    const RED: [u8; 4] = [255, 0, 0, 255];
    const BLUE: [u8; 4] = [0, 0, 255, 255];
    const CLEAR: [u8; 4] = [0, 0, 0, 0];

    /// A 2x2 font whose only glyph lights the top-left and bottom-right pixels.
    fn font() -> Font {
        let mut font = Font::new(2, 2).unwrap();
        font.insert(GlyphId(1), None, vec![true, false, false, true]).unwrap();
        font
    }

    fn palette() -> Palette {
        Palette::from_colors(vec![Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)])
    }

    fn ink(glyph: u32, fg: u32) -> Option<Ink> {
        Some(Ink { glyph: GlyphId(glyph), fg: ColorId(fg) })
    }

    fn pixels(image: &Image) -> Vec<[u8; 4]> {
        image.rgba.chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]).collect()
    }

    fn one_cell(cell: Cell, scale: u32) -> Option<Image> {
        let mut grid = Grid::new(1, 1);
        grid.set(0, 0, cell);
        render_grid(&grid, &font(), &palette(), scale)
    }

    #[test]
    fn lit_pixels_take_the_foreground_color() {
        let image = one_cell(Cell { ink: ink(1, 0), bg: None }, 1).unwrap();
        assert_eq!((image.width, image.height), (2, 2));
        assert_eq!(pixels(&image), vec![RED, CLEAR, CLEAR, RED]);
    }

    #[test]
    fn the_background_fills_unlit_pixels() {
        let image = one_cell(Cell { ink: ink(1, 0), bg: Some(ColorId(1)) }, 1).unwrap();
        assert_eq!(pixels(&image), vec![RED, BLUE, BLUE, RED]);
        let image = one_cell(Cell { ink: None, bg: Some(ColorId(1)) }, 1).unwrap();
        assert_eq!(pixels(&image), vec![BLUE; 4]);
    }

    #[test]
    fn cells_land_at_their_own_position() {
        let mut grid = Grid::new(2, 1);
        grid.set(1, 0, Cell { ink: ink(1, 0), bg: None });
        let image = render_grid(&grid, &font(), &palette(), 1).unwrap();
        assert_eq!((image.width, image.height), (4, 2));
        assert_eq!(
            pixels(&image),
            vec![CLEAR, CLEAR, RED, CLEAR, CLEAR, CLEAR, CLEAR, RED]
        );
    }

    #[test]
    fn scale_repeats_each_pixel() {
        let image = one_cell(Cell { ink: ink(1, 0), bg: None }, 2).unwrap();
        assert_eq!((image.width, image.height), (4, 4));
        let (r, c) = (RED, CLEAR);
        assert_eq!(
            pixels(&image),
            vec![r, r, c, c, r, r, c, c, c, c, r, r, c, c, r, r]
        );
    }

    #[test]
    fn bad_scales_and_oversized_images_are_refused() {
        assert!(one_cell(Cell::EMPTY, 0).is_none());
        assert!(one_cell(Cell::EMPTY, MAX_SCALE + 1).is_none());
        assert!(one_cell(Cell::EMPTY, u32::MAX).is_none());
        let big_font = Font::new(64, 64).unwrap();
        assert!(render_grid(&Grid::new(1024, 1024), &big_font, &palette(), 1).is_none());
    }

    #[test]
    fn dangling_references_render_as_nothing() {
        let image = one_cell(Cell { ink: ink(99, 0), bg: None }, 1).unwrap();
        assert_eq!(pixels(&image), vec![CLEAR; 4]);
        let image = one_cell(Cell { ink: ink(1, 9), bg: Some(ColorId(9)) }, 1).unwrap();
        assert_eq!(pixels(&image), vec![CLEAR; 4]);
    }

    #[test]
    fn render_frame_flattens_the_layers() {
        let mut doc = Document::new(1, 1, font()).unwrap();
        doc.add_layer("Top");
        doc.cel_mut(0, 0).unwrap().set(0, 0, Cell { ink: None, bg: Some(ColorId(1)) });
        doc.cel_mut(1, 0).unwrap().set(0, 0, Cell { ink: ink(1, 15), bg: None });
        let white = [255, 255, 255, 255];
        let navy = [0, 0, 170, 255];
        let image = render_frame(&doc, 0, 1).unwrap();
        assert_eq!(pixels(&image), vec![white, navy, navy, white]);
        assert!(render_frame(&doc, 5, 1).is_none());
    }
}
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_render`
Expected: échec de compilation, `cannot find function 'render_grid'`.

- [ ] **Step 3: Écrire l'implémentation**

Dans `crates/asciitect_render/src/lib.rs`, entre le commentaire de tête et le module de tests:
```rust
use asciitect_core::{Document, Font, Grid, Palette, Rgb};

/// Largest image the renderer will allocate, in pixels.
pub const MAX_PIXELS: u64 = 1 << 26;

/// Largest integer zoom.
pub const MAX_SCALE: u32 = 64;

/// RGBA pixels, row by row, four bytes each.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Renders one frame with its visible layers merged.
pub fn render_frame(doc: &Document, frame: usize, scale: u32) -> Option<Image> {
    render_grid(&doc.flatten(frame)?, &doc.font, &doc.palette, scale)
}

/// Renders a grid of cells. Transparent backgrounds give alpha 0;
/// glyphs or colors that do not exist render as nothing.
pub fn render_grid(grid: &Grid, font: &Font, palette: &Palette, scale: u32) -> Option<Image> {
    if !(1..=MAX_SCALE).contains(&scale) {
        return None;
    }
    let width = u64::from(grid.cols()) * u64::from(font.cell_w()) * u64::from(scale);
    let height = u64::from(grid.rows()) * u64::from(font.cell_h()) * u64::from(scale);
    if width == 0 || height == 0 || width * height > MAX_PIXELS {
        return None;
    }
    let (width, height, scale) = (width as usize, height as usize, scale as usize);
    let (glyph_w, glyph_h) = (font.cell_w() as usize, font.cell_h() as usize);
    let cols = grid.cols() as usize;
    let mut rgba = vec![0u8; width * height * 4];
    for (index, cell) in grid.cells().iter().enumerate() {
        let bg = cell.bg.and_then(|id| palette.get(id));
        let ink = cell.ink.and_then(|ink| Some((font.get(ink.glyph)?, palette.get(ink.fg)?)));
        if bg.is_none() && ink.is_none() {
            continue;
        }
        let left = (index % cols) * glyph_w * scale;
        let top = (index / cols) * glyph_h * scale;
        for gy in 0..glyph_h {
            for gx in 0..glyph_w {
                let lit = ink.filter(|(glyph, _)| glyph.bits()[gy * glyph_w + gx]);
                let Some(rgb) = lit.map(|(_, rgb)| rgb).or(bg) else {
                    continue;
                };
                fill(&mut rgba, width, left + gx * scale, top + gy * scale, scale, rgb);
            }
        }
    }
    Some(Image { width: width as u32, height: height as u32, rgba })
}

/// Paints an opaque `size` x `size` square.
fn fill(rgba: &mut [u8], width: usize, left: usize, top: usize, size: usize, rgb: Rgb) {
    for y in top..top + size {
        let start = (y * width + left) * 4;
        for pixel in rgba[start..start + size * 4].chunks_exact_mut(4) {
            pixel.copy_from_slice(&[rgb.r, rgb.g, rgb.b, 255]);
        }
    }
}
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_render`
Expected: `test result: ok. 7 passed`.

- [ ] **Step 5: Étendre la vérification web, vérifier, commit**

Dans `verify.ps1`, remplacer `-p asciitect_core` par `-p asciitect_core -p asciitect_render`.

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add Cargo.lock verify.ps1 crates/asciitect_render
git commit -m "feat(render): deterministic CPU rendering of a frame"
```

---

### Task 9: Fichiers de police et police intégrée

**Files:**
- Create: `crates/asciitect_io/Cargo.toml`, `crates/asciitect_io/src/lib.rs`, `crates/asciitect_io/src/text.rs`, `crates/asciitect_io/src/fontblock.rs`, `crates/asciitect_io/src/fontfile.rs`, `crates/asciitect_io/src/builtin.rs`
- Create: `crates/asciitect_io/examples/gen_default_font.rs`, `crates/asciitect_io/assets/default.asciifont` (généré), `crates/asciitect_io/assets/CREDITS.md`
- Modify: `verify.ps1`

**Interfaces:**
- Consumes: `Font`, `GlyphId`.
- Produces:
  - `FormatError { line: usize, message: String }` (affiché `line N: message`)
  - internes à la crate : `Lines<'a>` avec `new(&'a str)`, `next_line() -> Result<&'a str, FormatError>`, `fields(keyword, count) -> Result<Vec<&'a str>, FormatError>`, `number::<T>(&str) -> Result<T, FormatError>`, `error(message) -> FormatError`, `expect_end() -> Result<(), FormatError>` ; `header(&mut Lines, magic, kind) -> Result<(), FormatError>` ; `write_font(&mut String, &Font)` ; `read_font(&mut Lines) -> Result<Font, FormatError>`
  - `write_font_file(&Font) -> String`, `read_font_file(&str) -> Result<Font, FormatError>`
  - `default_font() -> Font` : 8×8, 95 glyphes, identifiant = code ASCII (32 à 126).
- Format d'un fichier `.asciifont` :
  ```
  asciifont 1
  font <cell_w> <cell_h> <count>
  glyph <id> <U+XXXX|->
    <cell_h lines of cell_w characters, `#` lit and `.` unlit>
  ```

- [ ] **Step 1: Créer la crate et écrire les tests qui échouent**

`crates/asciitect_io/Cargo.toml`:
```toml
[package]
name = "asciitect_io"
version.workspace = true
edition.workspace = true
publish.workspace = true

[dependencies]
asciitect_core = { path = "../asciitect_core" }

[dev-dependencies]
font8x8 = "0.3.1"
```

`crates/asciitect_io/src/lib.rs`:
```rust
//! Reading and writing Asciitect files, and exporting images.

mod fontblock;
mod fontfile;
mod text;

pub use fontfile::{read_font_file, write_font_file};
pub use text::FormatError;
```

`crates/asciitect_io/src/fontfile.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::GlyphId;

    const SAMPLE: &str =
        "asciifont 1\nfont 2 2 2\nglyph 35 U+0023\n  #.\n  .#\nglyph 300 -\n  ..\n  ##\n";

    fn sample() -> Font {
        let mut font = Font::new(2, 2).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true, false, false, true]).unwrap();
        font.insert(GlyphId(300), None, vec![false, false, true, true]).unwrap();
        font
    }

    #[test]
    fn writes_the_documented_text() {
        assert_eq!(write_font_file(&sample()), SAMPLE);
    }

    #[test]
    fn reads_what_it_writes() {
        assert_eq!(read_font_file(SAMPLE), Ok(sample()));
    }

    #[test]
    fn accepts_windows_line_endings_and_a_bom() {
        let windows = format!("\u{feff}{}", SAMPLE.replace('\n', "\r\n"));
        assert_eq!(read_font_file(&windows), Ok(sample()));
    }

    #[test]
    fn rejects_bad_files_with_the_line_number() {
        let cases = [
            ("", 1, "not an Asciitect font file"),
            ("asciitect 1\n", 1, "not an Asciitect font file"),
            ("asciifont 2\n", 1, "newer version"),
            ("asciifont 1\nfont 0 2 0\n", 2, "cell size"),
            ("asciifont 1\nfont 2 2 1\nglyph 1 -\n  #.", 5, "unexpected end of file"),
            ("asciifont 1\nfont 2 2 1\nglyph 1 -\n  #x\n  ..\n", 4, "glyph row"),
            ("asciifont 1\nfont 2 2 1\nglyph 1 -\n  #\n  ..\n", 4, "glyph row"),
            ("asciifont 1\nfont 2 2 2\nglyph 1 -\n  ..\n  ..\nglyph 1 -\n  ..\n  ..\n", 6, "defined twice"),
            ("asciifont 1\nfont 2 2 1\nglyph 1 U+110000\n  ..\n  ..\n", 3, "not a valid character"),
            ("asciifont 1\nfont 2 2 1\nglyph x -\n  ..\n  ..\n", 3, "not a valid number"),
            ("asciifont 1\nfont 2 2 0\nextra\n", 3, "unexpected content"),
        ];
        for (text, line, needle) in cases {
            let error = read_font_file(text).unwrap_err();
            assert_eq!(error.line, line, "{text:?}");
            assert!(error.message.contains(needle), "{text:?} gave {error}");
        }
    }
}
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_io`
Expected: échec de compilation, `file not found for module 'fontblock'`.

- [ ] **Step 3: Écrire le lecteur de lignes**

`crates/asciitect_io/src/text.rs`:
```rust
use std::fmt;
use std::str::FromStr;

/// Why a file could not be read, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormatError {
    /// One-based line number.
    pub line: usize,
    pub message: String,
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for FormatError {}

/// A cursor over the lines of a file. Accepts a UTF-8 BOM and CRLF line endings,
/// which Windows tools add.
pub(crate) struct Lines<'a> {
    lines: Vec<&'a str>,
    next: usize,
}

impl<'a> Lines<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let lines = text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line)).collect();
        Self { lines, next: 0 }
    }

    pub(crate) fn next_line(&mut self) -> Result<&'a str, FormatError> {
        let line = self.lines.get(self.next).copied();
        self.next += 1;
        line.ok_or_else(|| self.error("unexpected end of file"))
    }

    /// An error located at the line most recently read.
    pub(crate) fn error(&self, message: impl Into<String>) -> FormatError {
        FormatError { line: self.next.max(1), message: message.into() }
    }

    /// Reads `keyword a b c` and returns exactly `count` values.
    pub(crate) fn fields(&mut self, keyword: &str, count: usize) -> Result<Vec<&'a str>, FormatError> {
        let line = self.next_line()?;
        let mut parts = line.split_whitespace();
        if parts.next() != Some(keyword) {
            return Err(self.error(format!("expected `{keyword}`")));
        }
        let fields: Vec<&str> = parts.collect();
        if fields.len() != count {
            return Err(self.error(format!("`{keyword}` takes {count} value(s)")));
        }
        Ok(fields)
    }

    pub(crate) fn number<T: FromStr>(&self, text: &str) -> Result<T, FormatError> {
        text.parse().map_err(|_| self.error(format!("`{text}` is not a valid number")))
    }

    /// Fails if anything but blank lines remains.
    pub(crate) fn expect_end(&mut self) -> Result<(), FormatError> {
        while self.next < self.lines.len() {
            let line = self.lines[self.next];
            self.next += 1;
            if !line.trim().is_empty() {
                return Err(self.error("unexpected content at the end of the file"));
            }
        }
        Ok(())
    }
}

/// Reads the `<magic> <version>` first line. Only format 1 exists so far.
pub(crate) fn header(lines: &mut Lines, magic: &str, kind: &str) -> Result<(), FormatError> {
    let line = lines.next_line()?;
    let mut parts = line.split_whitespace();
    let version = match (parts.next(), parts.next().and_then(|v| v.parse::<u32>().ok())) {
        (Some(found), Some(version)) if found == magic && version >= 1 => version,
        _ => return Err(lines.error(format!("not an Asciitect {kind} file"))),
    };
    if version > 1 {
        return Err(lines.error(format!(
            "this {kind} file needs a newer version of Asciitect (format {version})"
        )));
    }
    Ok(())
}
```

- [ ] **Step 4: Écrire le bloc police et le fichier de police**

`crates/asciitect_io/src/fontblock.rs`:
```rust
use asciitect_core::{Font, GlyphId};

use crate::text::{FormatError, Lines};

/// Writes the `font` block shared by project and font files.
pub(crate) fn write_font(out: &mut String, font: &Font) {
    out.push_str(&format!("font {} {} {}\n", font.cell_w(), font.cell_h(), font.glyphs().len()));
    for glyph in font.glyphs() {
        match glyph.ch() {
            Some(ch) => out.push_str(&format!("glyph {} U+{:04X}\n", glyph.id().0, ch as u32)),
            None => out.push_str(&format!("glyph {} -\n", glyph.id().0)),
        }
        for row in glyph.bits().chunks(font.cell_w() as usize) {
            out.push_str("  ");
            out.extend(row.iter().map(|&lit| if lit { '#' } else { '.' }));
            out.push('\n');
        }
    }
}

pub(crate) fn read_font(lines: &mut Lines) -> Result<Font, FormatError> {
    let fields = lines.fields("font", 3)?;
    let cell_w: u32 = lines.number(fields[0])?;
    let cell_h: u32 = lines.number(fields[1])?;
    let count: usize = lines.number(fields[2])?;
    let mut font = Font::new(cell_w, cell_h).map_err(|e| lines.error(e.to_string()))?;
    for _ in 0..count {
        let fields = lines.fields("glyph", 2)?;
        let id = GlyphId(lines.number(fields[0])?);
        if font.contains(id) {
            return Err(lines.error(format!("glyph {} is defined twice", id.0)));
        }
        let ch = match fields[1] {
            "-" => None,
            text => Some(
                parse_char(text)
                    .ok_or_else(|| lines.error(format!("`{text}` is not a valid character")))?,
            ),
        };
        let mut bits = Vec::with_capacity((cell_w * cell_h) as usize);
        for _ in 0..cell_h {
            let row = lines.next_line()?.trim();
            if row.len() != cell_w as usize || !row.bytes().all(|b| b == b'.' || b == b'#') {
                return Err(lines.error(format!(
                    "a glyph row must be {cell_w} characters of `.` or `#`"
                )));
            }
            bits.extend(row.bytes().map(|b| b == b'#'));
        }
        font.insert(id, ch, bits).map_err(|e| lines.error(e.to_string()))?;
    }
    Ok(font)
}

/// Parses `U+0041`.
fn parse_char(text: &str) -> Option<char> {
    char::from_u32(u32::from_str_radix(text.strip_prefix("U+")?, 16).ok()?)
}
```

En tête de `crates/asciitect_io/src/fontfile.rs`:
```rust
use asciitect_core::Font;

use crate::fontblock::{read_font, write_font};
use crate::text::{FormatError, Lines, header};

/// Serializes a font as a standalone `.asciifont` file.
pub fn write_font_file(font: &Font) -> String {
    let mut out = String::from("asciifont 1\n");
    write_font(&mut out, font);
    out
}

pub fn read_font_file(text: &str) -> Result<Font, FormatError> {
    let mut lines = Lines::new(text);
    header(&mut lines, "asciifont", "font")?;
    let font = read_font(&mut lines)?;
    lines.expect_end()?;
    Ok(font)
}
```

- [ ] **Step 5: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_io`
Expected: `test result: ok. 4 passed`.

- [ ] **Step 6: Générer la police intégrée**

`crates/asciitect_io/examples/gen_default_font.rs`:
```rust
//! One-off generator for `assets/default.asciifont`.
//! Glyph data comes from the public-domain font8x8 set (see assets/CREDITS.md).

use asciitect_core::{Font, GlyphId};

fn main() {
    let path = std::env::args().nth(1).expect("usage: gen_default_font <output path>");
    let mut font = Font::new(8, 8).expect("valid cell size");
    for code in 0x20u32..=0x7e {
        let rows = font8x8::legacy::BASIC_LEGACY[code as usize];
        // In font8x8, bit 0 of each row is the leftmost pixel.
        let bits = rows.iter().flat_map(|row| (0..8).map(move |bit| row & (1 << bit) != 0)).collect();
        font.insert(GlyphId(code), char::from_u32(code), bits).expect("unique glyph id");
    }
    std::fs::write(&path, asciitect_io::write_font_file(&font)).expect("write the font file");
}
```

Run: `. .\scripts\toolchain.ps1; cargo run -p asciitect_io --example gen_default_font -- crates/asciitect_io/assets/default.asciifont`
(Créer d'abord le dossier `crates/asciitect_io/assets`.)
Expected: le fichier existe, commence par `asciifont 1` puis `font 8 8 95`, et fait 857 lignes (2 + 95 × 9).

`crates/asciitect_io/assets/CREDITS.md`:
```markdown
# Polices fournies avec Asciitect

## default.asciifont

- Origine : jeu de glyphes 8×8 « font8x8 » de Daniel Hepper, d'après les polices VGA d'IBM
  et le travail de Marcel Sondaar.
- Licence des glyphes : domaine public (mention « License: Public Domain » dans le fichier
  d'origine, https://github.com/dhepper/font8x8).
- Conversion : `examples/gen_default_font.rs`, à partir de la crate Rust `font8x8` 0.3.1
  (licence MIT), utilisée seulement pour générer ce fichier.
- Redistribution et modification : autorisées sans condition.
```

- [ ] **Step 7: Écrire les tests de la police intégrée, constater l'échec**

`crates/asciitect_io/src/builtin.rs`:
```rust
#[cfg(test)]
mod tests {
    use std::ops::Range;

    use super::*;
    use asciitect_core::GlyphId;

    #[test]
    fn covers_printable_ascii_with_ids_equal_to_codes() {
        let font = default_font();
        assert_eq!((font.cell_w(), font.cell_h()), (8, 8));
        assert_eq!(font.glyphs().len(), 95);
        for code in 0x20u8..=0x7e {
            assert_eq!(font.by_char(code as char), Some(GlyphId(u32::from(code))));
        }
    }

    #[test]
    fn glyphs_are_upright_and_not_mirrored() {
        let font = default_font();
        let lit = |ch: char, xs: Range<u32>, ys: Range<u32>| {
            let id = font.by_char(ch).unwrap();
            ys.flat_map(|y| xs.clone().map(move |x| (x, y)))
                .filter(|&(x, y)| font.pixel(id, x, y))
                .count()
        };
        assert!(lit('L', 0..4, 0..8) > lit('L', 4..8, 0..8), "L is heavier on its left");
        assert!(lit('_', 0..8, 4..8) > 0, "underscore sits in the bottom half");
        assert_eq!(lit('_', 0..8, 0..4), 0);
        assert_eq!(lit(' ', 0..8, 0..8), 0);
    }
}
```

Dans `crates/asciitect_io/src/lib.rs`, ajouter `mod builtin;` et `pub use builtin::default_font;`.

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_io builtin`
Expected: échec de compilation, `cannot find function 'default_font'`.

- [ ] **Step 8: Écrire l'implémentation, constater le succès**

En tête de `crates/asciitect_io/src/builtin.rs`:
```rust
use asciitect_core::Font;

use crate::fontfile::read_font_file;

const DEFAULT_FONT: &str = include_str!("../assets/default.asciifont");

/// The font every new document starts with: 8x8, printable ASCII.
pub fn default_font() -> Font {
    read_font_file(DEFAULT_FONT).expect("the built-in font is valid")
}
```

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_io`
Expected: `test result: ok. 6 passed`.

- [ ] **Step 9: Étendre la vérification web, vérifier, commit**

Dans `verify.ps1`, remplacer `-p asciitect_core -p asciitect_render` par `-p asciitect_core -p asciitect_render -p asciitect_io`.

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add Cargo.lock verify.ps1 crates/asciitect_io
git commit -m "feat(io): font files and built-in default font"
```

---

### Task 10: Fichier de projet

**Files:**
- Create: `crates/asciitect_io/src/project.rs`
- Modify: `crates/asciitect_io/src/lib.rs`

**Interfaces:**
- Consumes: `Lines`, `header`, `write_font`, `read_font`, `FormatError` (tâche 9) ; `Document`, `DocumentParts`, `Layer`, `Frame`, `Tag`, `Grid`, `Cell`, `Ink`, `Palette`, `Rgb`, `ColorId`, `GlyphId`, `MAX_CANVAS`.
- Produces: `write_project(&Document) -> String`, `read_project(&str) -> Result<Document, FormatError>`. Garantie : `read_project(&write_project(&doc)) == Ok(doc)` pour tout document dont les noms ne contiennent pas de saut de ligne.
- Grammaire d'un fichier `.asciitect` (version 1) :
  ```
  asciitect 1
  canvas <cols> <rows>
  palette <count>
    <rrggbb>                              one line per color
  font <cell_w> <cell_h> <count>          then the glyphs, as in a font file
  layers <count>
  layer <visible|hidden> <unlocked|locked> <name, rest of the line>
  frames <count>
  frame <duration_ms>
  tags <count>
  tag <from> <to> <name, rest of the line>
  cel <layer> <frame>                     for each frame, for each layer
    <cols cells separated by spaces>      one line per row
  ```
  Une cellule s'écrit `.` si elle est vide, sinon `<glyph>:<fg>:<bg>` en nombres décimaux, avec `-` pour une valeur absente : `35:15:-` (glyphe sans fond), `-:-:4` (fond seul).

- [ ] **Step 1: Écrire les tests qui échouent**

`crates/asciitect_io/src/project.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    const TINY: &str = "asciitect 1\ncanvas 2 1\npalette 2\n  000000\n  ffffff\nfont 2 2 1\nglyph 35 U+0023\n  #.\n  .#\nlayers 1\nlayer visible unlocked Layer 1\nframes 1\nframe 100\ntags 0\ncel 0 0\n  35:1:- -:-:0\n";

    fn tiny() -> Document {
        let mut font = Font::new(2, 2).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true, false, false, true]).unwrap();
        let mut grid = Grid::new(2, 1);
        grid.set(0, 0, Cell { ink: Some(Ink { glyph: GlyphId(35), fg: ColorId(1) }), bg: None });
        grid.set(1, 0, Cell { ink: None, bg: Some(ColorId(0)) });
        Document::from_parts(DocumentParts {
            cols: 2,
            rows: 1,
            palette: Palette::from_colors(vec![Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)]),
            font,
            layers: vec![Layer { name: "Layer 1".to_owned(), visible: true, locked: false }],
            frames: vec![Frame { duration_ms: 100 }],
            cels: vec![grid],
            tags: Vec::new(),
        })
        .unwrap()
    }

    #[test]
    fn writes_the_documented_text() {
        assert_eq!(write_project(&tiny()), TINY);
    }

    #[test]
    fn reads_the_documented_text() {
        assert_eq!(read_project(TINY), Ok(tiny()));
    }

    #[test]
    fn round_trips_layers_frames_tags_and_odd_names() {
        let mut doc = tiny();
        doc.add_layer(" Shadow  layer ");
        doc.add_frame(250);
        let top = doc.layer_mut(1).unwrap();
        top.visible = false;
        top.locked = true;
        let full = Cell { ink: Some(Ink { glyph: GlyphId(35), fg: ColorId(0) }), bg: Some(ColorId(1)) };
        doc.cel_mut(1, 1).unwrap().set(1, 0, full);
        doc.tags.push(Tag { name: "walk cycle".to_owned(), from: 0, to: 1 });
        doc.tags.push(Tag { name: String::new(), from: 1, to: 1 });
        assert_eq!(read_project(&write_project(&doc)), Ok(doc));
    }

    #[test]
    fn accepts_windows_line_endings_and_a_bom() {
        let windows = format!("\u{feff}{}", TINY.replace('\n', "\r\n"));
        assert_eq!(read_project(&windows), Ok(tiny()));
    }

    #[test]
    fn rejects_bad_files_with_the_line_number() {
        let cases: Vec<(String, Option<usize>, &str)> = vec![
            (String::new(), Some(1), "not an Asciitect project file"),
            ("hello world\n".to_owned(), Some(1), "not an Asciitect project file"),
            ("asciitect 1".to_owned(), Some(2), "unexpected end of file"),
            (TINY.replace("asciitect 1", "asciitect 2"), Some(1), "newer version"),
            (TINY.replace("canvas 2 1", "canvas 999999999 999999999"), Some(2), "canvas must be"),
            (TINY.replace("canvas 2 1", "canvas 0 1"), Some(2), "canvas must be"),
            (TINY.replace("  ffffff", "  fffffg"), Some(5), "is not a color"),
            (TINY.replace("layer visible", "layer shown"), Some(11), "expected `layer"),
            (TINY.split("frames").next().unwrap().to_owned(), Some(12), "expected `frames`"),
            (TINY.replace("cel 0 0", "cel 1 0"), Some(15), "expected `cel 0 0`"),
            (TINY.replace("35:1:-", "36:1:-"), Some(16), "unknown glyph 36"),
            (TINY.replace("35:1:-", "35:7:-"), Some(16), "unknown color 7"),
            (TINY.replace("-:-:0", "-:-:9"), Some(16), "unknown color 9"),
            (TINY.replace(" -:-:0", ""), Some(16), "expected 2 cells, found 1"),
            (TINY.replace("35:1:-", "35:1"), Some(16), "bad cell"),
            (TINY.replace("35:1:-", "-:1:-"), Some(16), "bad cell"),
            (format!("{TINY}junk\n"), Some(17), "unexpected content"),
            (TINY.replace("tags 0", "tags 1\ntag 0 5 idle"), None, "tag 0 does not fit"),
            // Without layers no cel is expected, so the leftover `cel 0 0` line is extra content.
            (TINY.replace("layers 1\nlayer visible unlocked Layer 1\n", "layers 0\n"), None, "unexpected content"),
        ];
        for (text, line, needle) in cases {
            let error = read_project(&text).unwrap_err();
            if let Some(line) = line {
                assert_eq!(error.line, line, "{text:?} gave {error}");
            }
            assert!(error.message.contains(needle), "{text:?} gave {error}");
        }
    }
}
```

Dans `crates/asciitect_io/src/lib.rs`, ajouter `mod project;` et `pub use project::{read_project, write_project};`.

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_io project`
Expected: échec de compilation, `cannot find function 'write_project'`.

- [ ] **Step 3: Écrire l'implémentation**

En tête de `crates/asciitect_io/src/project.rs`:
```rust
use asciitect_core::{
    Cell, ColorId, Document, DocumentParts, Font, Frame, GlyphId, Grid, Ink, Layer, MAX_CANVAS,
    Palette, Rgb, Tag,
};

use crate::fontblock::{read_font, write_font};
use crate::text::{FormatError, Lines, header};

/// Serializes a document as a `.asciitect` file: readable text, LF line endings.
pub fn write_project(doc: &Document) -> String {
    let mut out = String::from("asciitect 1\n");
    out.push_str(&format!("canvas {} {}\n", doc.cols(), doc.rows()));
    out.push_str(&format!("palette {}\n", doc.palette.len()));
    for rgb in doc.palette.colors() {
        out.push_str(&format!("  {}\n", rgb.to_hex()));
    }
    write_font(&mut out, &doc.font);
    out.push_str(&format!("layers {}\n", doc.layers().len()));
    for layer in doc.layers() {
        let visible = if layer.visible { "visible" } else { "hidden" };
        let locked = if layer.locked { "locked" } else { "unlocked" };
        out.push_str(&format!("layer {visible} {locked} {}\n", one_line(&layer.name)));
    }
    out.push_str(&format!("frames {}\n", doc.frames().len()));
    for frame in doc.frames() {
        out.push_str(&format!("frame {}\n", frame.duration_ms));
    }
    out.push_str(&format!("tags {}\n", doc.tags.len()));
    for tag in &doc.tags {
        out.push_str(&format!("tag {} {} {}\n", tag.from, tag.to, one_line(&tag.name)));
    }
    for frame in 0..doc.frames().len() {
        for layer in 0..doc.layers().len() {
            out.push_str(&format!("cel {layer} {frame}\n"));
            let grid = doc.cel(layer, frame).expect("a cel exists for every layer and frame");
            for row in grid.cells().chunks(doc.cols() as usize) {
                out.push(' ');
                for &cell in row {
                    out.push(' ');
                    write_cell(&mut out, cell);
                }
                out.push('\n');
            }
        }
    }
    out
}

/// Names live on one line of the file.
fn one_line(name: &str) -> String {
    name.replace(['\n', '\r'], " ")
}

fn write_cell(out: &mut String, cell: Cell) {
    if cell.is_empty() {
        out.push('.');
        return;
    }
    match cell.ink {
        Some(ink) => out.push_str(&format!("{}:{}:", ink.glyph.0, ink.fg.0)),
        None => out.push_str("-:-:"),
    }
    match cell.bg {
        Some(bg) => out.push_str(&bg.0.to_string()),
        None => out.push('-'),
    }
}

pub fn read_project(text: &str) -> Result<Document, FormatError> {
    let mut lines = Lines::new(text);
    header(&mut lines, "asciitect", "project")?;

    let fields = lines.fields("canvas", 2)?;
    let cols: u32 = lines.number(fields[0])?;
    let rows: u32 = lines.number(fields[1])?;
    let valid = 1..=MAX_CANVAS;
    if !valid.contains(&cols) || !valid.contains(&rows) {
        return Err(lines.error(format!("canvas must be 1 to {MAX_CANVAS} cells per side")));
    }

    let mut palette = Palette::new();
    for _ in 0..count(&mut lines, "palette")? {
        let text = lines.next_line()?.trim();
        let rgb =
            Rgb::from_hex(text).ok_or_else(|| lines.error(format!("`{text}` is not a color")))?;
        palette.push(rgb);
    }

    let font = read_font(&mut lines)?;

    let mut layers = Vec::new();
    for _ in 0..count(&mut lines, "layers")? {
        const EXPECTED: &str = "expected `layer <visible|hidden> <unlocked|locked> <name>`";
        let line = lines.next_line()?;
        let mut parts = line.splitn(4, ' ');
        let visible = match (parts.next(), parts.next()) {
            (Some("layer"), Some("visible")) => true,
            (Some("layer"), Some("hidden")) => false,
            _ => return Err(lines.error(EXPECTED)),
        };
        let locked = match parts.next() {
            Some("locked") => true,
            Some("unlocked") => false,
            _ => return Err(lines.error(EXPECTED)),
        };
        layers.push(Layer { name: parts.next().unwrap_or("").to_owned(), visible, locked });
    }

    let mut frames = Vec::new();
    for _ in 0..count(&mut lines, "frames")? {
        let fields = lines.fields("frame", 1)?;
        frames.push(Frame { duration_ms: lines.number(fields[0])? });
    }

    let mut tags = Vec::new();
    for _ in 0..count(&mut lines, "tags")? {
        let line = lines.next_line()?;
        let mut parts = line.splitn(4, ' ');
        if parts.next() != Some("tag") {
            return Err(lines.error("expected `tag <from> <to> <name>`"));
        }
        let from = lines.number(parts.next().unwrap_or(""))?;
        let to = lines.number(parts.next().unwrap_or(""))?;
        tags.push(Tag { name: parts.next().unwrap_or("").to_owned(), from, to });
    }

    let mut cels = Vec::new();
    for frame in 0..frames.len() {
        for layer in 0..layers.len() {
            let fields = lines.fields("cel", 2)?;
            if lines.number::<usize>(fields[0])? != layer
                || lines.number::<usize>(fields[1])? != frame
            {
                return Err(lines.error(format!("expected `cel {layer} {frame}`")));
            }
            let mut grid = Grid::new(cols, rows);
            for y in 0..rows as i32 {
                let tokens: Vec<&str> = lines.next_line()?.split_whitespace().collect();
                if tokens.len() != cols as usize {
                    return Err(lines.error(format!(
                        "expected {cols} cells, found {}",
                        tokens.len()
                    )));
                }
                for (x, token) in tokens.into_iter().enumerate() {
                    grid.set(x as i32, y, read_cell(token, &font, &palette, &lines)?);
                }
            }
            cels.push(grid);
        }
    }
    lines.expect_end()?;

    Document::from_parts(DocumentParts { cols, rows, palette, font, layers, frames, cels, tags })
        .map_err(|e| lines.error(e.to_string()))
}

/// Reads `<keyword> <count>`. Nothing is allocated from the count: a huge
/// number just runs into the end of the file.
fn count(lines: &mut Lines, keyword: &str) -> Result<usize, FormatError> {
    let fields = lines.fields(keyword, 1)?;
    lines.number(fields[0])
}

fn read_cell(token: &str, font: &Font, palette: &Palette, lines: &Lines) -> Result<Cell, FormatError> {
    if token == "." {
        return Ok(Cell::EMPTY);
    }
    let bad = || lines.error(format!("bad cell `{token}`"));
    let parts: Vec<&str> = token.split(':').collect();
    let [glyph, fg, bg] = parts[..] else {
        return Err(bad());
    };
    let color = |text: &str| -> Result<ColorId, FormatError> {
        let id = ColorId(lines.number(text)?);
        if !palette.contains(id) {
            return Err(lines.error(format!("unknown color {}", id.0)));
        }
        Ok(id)
    };
    let ink = match (glyph, fg) {
        ("-", "-") => None,
        ("-", _) | (_, "-") => return Err(bad()),
        _ => {
            let glyph = GlyphId(lines.number(glyph)?);
            if !font.contains(glyph) {
                return Err(lines.error(format!("unknown glyph {}", glyph.0)));
            }
            Some(Ink { glyph, fg: color(fg)? })
        }
    };
    let bg = if bg == "-" { None } else { Some(color(bg)?) };
    Ok(Cell { ink, bg })
}
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_io project`
Expected: `test result: ok. 5 passed`.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_io
git commit -m "feat(io): readable .asciitect project format"
```

---

### Task 11: Export PNG et image de référence

**Files:**
- Create: `crates/asciitect_io/src/export.rs`, `crates/asciitect_io/tests/golden.rs`, `crates/asciitect_io/tests/golden/sample.png` (généré)
- Modify: `crates/asciitect_io/Cargo.toml`, `crates/asciitect_io/src/lib.rs`

**Interfaces:**
- Consumes: `render_frame`, `Image`, `MAX_SCALE` (tâche 8) ; `Session`, `Tool` (tâches 6 et 7) ; `default_font` (tâche 9).
- Produces: `ExportError { NoSuchFrame, BadScale, TooLarge, Encode(String) }`, `encode_png(&Image) -> Result<Vec<u8>, ExportError>`, `export_png(&Document, frame: usize, scale: u32) -> Result<Vec<u8>, ExportError>`.

- [ ] **Step 1: Ajouter les dépendances et écrire les tests qui échouent**

Dans `crates/asciitect_io/Cargo.toml`, la section `[dependencies]` devient:
```toml
[dependencies]
asciitect_core = { path = "../asciitect_core" }
asciitect_render = { path = "../asciitect_render" }
png = "0.18.1"
```

`crates/asciitect_io/src/export.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::default_font;

    fn decode(bytes: &[u8]) -> Image {
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
        let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut rgba).unwrap();
        rgba.truncate(info.buffer_size());
        Image { width: info.width, height: info.height, rgba }
    }

    #[test]
    fn a_png_decodes_back_to_the_same_pixels() {
        let image = Image { width: 2, height: 1, rgba: vec![255, 0, 0, 255, 0, 0, 0, 0] };
        let bytes = encode_png(&image).unwrap();
        assert_eq!(&bytes[..4], &[0x89, b'P', b'N', b'G']);
        assert_eq!(decode(&bytes), image);
    }

    #[test]
    fn export_reports_what_cannot_be_rendered() {
        let doc = Document::new(2, 2, default_font()).unwrap();
        assert_eq!(decode(&export_png(&doc, 0, 3).unwrap()).width, 48);
        assert_eq!(export_png(&doc, 1, 1).unwrap_err(), ExportError::NoSuchFrame);
        assert_eq!(export_png(&doc, 0, 0).unwrap_err(), ExportError::BadScale);
        assert_eq!(export_png(&doc, 0, 65).unwrap_err(), ExportError::BadScale);
        let huge = Document::new(1024, 1024, default_font()).unwrap();
        assert_eq!(export_png(&huge, 0, 2).unwrap_err(), ExportError::TooLarge);
    }
}
```

Si le compilateur indique que `output_buffer_size()` renvoie un `usize` et non un `Option<usize>` dans la version de `png` installée, retirer le `.unwrap()` qui le suit (ici et dans `tests/golden.rs`).

`crates/asciitect_io/tests/golden.rs`:
```rust
//! Pixel-exact reference image. Regenerate with ASCIITECT_BLESS=1 after an
//! intended rendering change, then look at the image before committing it.

use std::path::Path;

use asciitect_core::{ColorId, Document, Session, Tool};
use asciitect_io::{default_font, export_png};

/// A blue band on the bottom layer, yellow text on the top layer.
fn sample() -> Document {
    let mut doc = Document::new(8, 3, default_font()).unwrap();
    doc.add_layer("Text");
    let mut session = Session::new(doc);

    session.tool = Tool::Line;
    session.brush.glyph = None;
    session.brush.bg = Some(ColorId(1));
    session.pointer_down(0, 1);
    session.pointer_drag(7, 1);
    session.pointer_up(7, 1);

    assert!(session.set_layer(1));
    session.brush.fg = ColorId(14);
    session.brush.bg = None;
    session.tool = Tool::Text;
    session.pointer_down(1, 1);
    session.pointer_up(1, 1);
    for ch in "ASCII!".chars() {
        session.type_char(ch);
    }
    session.into_document()
}

fn decode(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    rgba.truncate(info.buffer_size());
    (info.width, info.height, rgba)
}

#[test]
fn sample_matches_the_reference_image() {
    let rendered = export_png(&sample(), 0, 4).unwrap();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/sample.png");
    if std::env::var_os("ASCIITECT_BLESS").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &rendered).unwrap();
    }
    let reference = std::fs::read(&path).expect("no reference image: run once with ASCIITECT_BLESS=1");
    assert_eq!(decode(&rendered).0, 256);
    assert_eq!(decode(&rendered).1, 96);
    assert!(decode(&rendered) == decode(&reference), "rendering differs from tests/golden/sample.png");
}
```

Le test `golden` utilise `png` et `asciitect_core` : ce sont déjà des dépendances de la crate, rien à ajouter.

Dans `crates/asciitect_io/src/lib.rs`, ajouter `mod export;` et `pub use export::{ExportError, encode_png, export_png};`.

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_io`
Expected: échec de compilation, `cannot find function 'encode_png'`.

- [ ] **Step 3: Écrire l'implémentation**

En tête de `crates/asciitect_io/src/export.rs`:
```rust
use std::fmt;

use asciitect_core::Document;
use asciitect_render::{Image, MAX_SCALE, render_frame};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportError {
    NoSuchFrame,
    BadScale,
    TooLarge,
    Encode(String),
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSuchFrame => write!(f, "no such frame"),
            Self::BadScale => write!(f, "scale must be 1 to {MAX_SCALE}"),
            Self::TooLarge => write!(f, "the image would be too large; lower the scale"),
            Self::Encode(message) => write!(f, "PNG encoding failed: {message}"),
        }
    }
}

impl std::error::Error for ExportError {}

/// Encodes RGBA pixels as a PNG file.
pub fn encode_png(image: &Image) -> Result<Vec<u8>, ExportError> {
    let encode = |e: png::EncodingError| ExportError::Encode(e.to_string());
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, image.width, image.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(encode)?;
    writer.write_image_data(&image.rgba).map_err(encode)?;
    writer.finish().map_err(encode)?;
    Ok(bytes)
}

/// Renders one frame, layers merged, as a PNG file. Transparent backgrounds stay transparent.
pub fn export_png(doc: &Document, frame: usize, scale: u32) -> Result<Vec<u8>, ExportError> {
    if frame >= doc.frames().len() {
        return Err(ExportError::NoSuchFrame);
    }
    if !(1..=MAX_SCALE).contains(&scale) {
        return Err(ExportError::BadScale);
    }
    let image = render_frame(doc, frame, scale).ok_or(ExportError::TooLarge)?;
    encode_png(&image)
}
```

- [ ] **Step 4: Créer l'image de référence et la regarder**

Run: `. .\scripts\toolchain.ps1; $env:ASCIITECT_BLESS = '1'; cargo test -p asciitect_io --test golden; Remove-Item Env:ASCIITECT_BLESS`
Expected: `test result: ok. 1 passed` et le fichier `crates/asciitect_io/tests/golden/sample.png` créé.

Ouvrir `crates/asciitect_io/tests/golden/sample.png` et confirmer à l'œil : image de 256 × 96 pixels, une bande bleu foncé sur la ligne du milieu, le texte `ASCII!` en jaune sur cette bande à partir de la deuxième colonne, lettres à l'endroit et non inversées, le reste transparent. C'est le seul contrôle visuel de ce plan ; si l'image ne correspond pas, corriger avant de la commiter.

- [ ] **Step 5: Lancer tous les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_io`
Expected: tous les tests passent (13 tests unitaires, 1 test `golden`).

- [ ] **Step 6: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add Cargo.lock crates/asciitect_io
git commit -m "feat(io): PNG export with a pixel-exact reference image"
```

---

### Task 12: Enregistrement sûr et récupération

**Files:**
- Create: `crates/asciitect_io/src/save.rs`
- Modify: `crates/asciitect_io/Cargo.toml`, `crates/asciitect_io/src/lib.rs`

**Interfaces:**
- Produces (hors cible web) : `save_atomic(&Path, &str) -> io::Result<()>` (écrit `<path>.tmp` puis remplace `<path>` ; en cas d'échec le fichier d'origine est intact et le temporaire supprimé), `Recovery` avec `new(dir) -> Recovery`, `store(name, text) -> io::Result<()>`, `list() -> Vec<PathBuf>` (triée ; vide si le dossier n'existe pas), `clear(name) -> io::Result<()>` (sans erreur si absent). Un nom de récupération ne contient que des lettres ASCII, des chiffres, `-` et `_`.

- [ ] **Step 1: Ajouter la dépendance de test et écrire les tests qui échouent**

Dans `crates/asciitect_io/Cargo.toml`, ajouter à `[dev-dependencies]`:
```toml
tempfile = "3"
```

`crates/asciitect_io/src/save.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn entries(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn save_replaces_the_file_and_leaves_no_temporary() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        save_atomic(&path, "first").unwrap();
        save_atomic(&path, "second").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "second");
        assert_eq!(entries(dir.path()), vec!["art.asciitect"]);
    }

    #[test]
    fn a_failed_save_keeps_what_was_there() {
        let dir = tempfile::tempdir().unwrap();
        // A non-empty directory cannot be replaced by a file.
        let target = dir.path().join("occupied");
        fs::create_dir(&target).unwrap();
        fs::write(target.join("keep.txt"), "kept").unwrap();
        assert!(save_atomic(&target, "new").is_err());
        assert_eq!(fs::read_to_string(target.join("keep.txt")).unwrap(), "kept");
        assert_eq!(entries(dir.path()), vec!["occupied"], "the temporary file is removed");
    }

    #[test]
    fn saving_into_a_missing_folder_fails_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("missing").join("art.asciitect");
        assert!(save_atomic(&path, "text").is_err());
        assert!(entries(dir.path()).is_empty());
    }

    #[test]
    fn recovery_stores_lists_and_clears() {
        let dir = tempfile::tempdir().unwrap();
        let recovery = Recovery::new(dir.path().join("recover"));
        assert!(recovery.list().is_empty(), "a missing folder lists nothing");
        recovery.store("untitled-2", "two").unwrap();
        recovery.store("untitled-1", "one").unwrap();
        recovery.store("untitled-1", "one again").unwrap();
        let files = recovery.list();
        assert_eq!(files.len(), 2);
        assert!(files[0].ends_with("untitled-1.asciitect"));
        assert_eq!(fs::read_to_string(&files[0]).unwrap(), "one again");
        recovery.clear("untitled-1").unwrap();
        recovery.clear("untitled-1").unwrap();
        assert_eq!(recovery.list().len(), 1);
    }

    #[test]
    fn recovery_lists_only_project_files() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("notes.txt"), "x").unwrap();
        fs::write(dir.path().join("a.asciitect.tmp"), "x").unwrap();
        let recovery = Recovery::new(dir.path());
        recovery.store("a", "x").unwrap();
        assert_eq!(recovery.list().len(), 1);
    }

    #[test]
    fn recovery_rejects_names_that_could_leave_its_folder() {
        let dir = tempfile::tempdir().unwrap();
        let recovery = Recovery::new(dir.path().join("recover"));
        for name in ["", "../escape", "a/b", "a\\b", "c:evil", "dot.name"] {
            let error = recovery.store(name, "x").unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput, "{name:?}");
            assert!(recovery.clear(name).is_err(), "{name:?}");
        }
        assert_eq!(entries(dir.path()), Vec::<String>::new());
    }
}
```

Dans `crates/asciitect_io/src/lib.rs`, ajouter:
```rust
#[cfg(not(target_arch = "wasm32"))]
mod save;

#[cfg(not(target_arch = "wasm32"))]
pub use save::{Recovery, save_atomic};
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_io save`
Expected: échec de compilation, `cannot find function 'save_atomic'`.

- [ ] **Step 3: Écrire l'implémentation**

En tête de `crates/asciitect_io/src/save.rs`:
```rust
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Writes a file without ever leaving it half-written: the text goes to
/// `<path>.tmp` first, then replaces `path` in one step.
pub fn save_atomic(path: &Path, text: &str) -> io::Result<()> {
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    let saved = write_synced(&temporary, text).and_then(|()| fs::rename(&temporary, path));
    if saved.is_err() {
        // Best effort: the original file is what matters, and it is untouched.
        let _ = fs::remove_file(&temporary);
    }
    saved
}

fn write_synced(path: &Path, text: &str) -> io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

/// A folder of automatic backups, one file per open document.
pub struct Recovery {
    dir: PathBuf,
}

impl Recovery {
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    pub fn store(&self, name: &str, text: &str) -> io::Result<()> {
        let path = self.path(name)?;
        fs::create_dir_all(&self.dir)?;
        save_atomic(&path, text)
    }

    /// Backups left by a previous run, sorted by name.
    pub fn list(&self) -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return Vec::new();
        };
        let mut files: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "asciitect"))
            .collect();
        files.sort();
        files
    }

    /// Removes a backup. A backup that is already gone is not an error.
    pub fn clear(&self, name: &str) -> io::Result<()> {
        match fs::remove_file(self.path(name)?) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    fn path(&self, name: &str) -> io::Result<PathBuf> {
        let safe = !name.is_empty()
            && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !safe {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "recovery names use letters, digits, `-` and `_`",
            ));
        }
        Ok(self.dir.join(format!("{name}.asciitect")))
    }
}
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_io save`
Expected: `test result: ok. 6 passed`.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS` (la compilation web de `asciitect_io` réussit : `save` en est exclu).

```bash
git add Cargo.lock crates/asciitect_io
git commit -m "feat(io): atomic save and recovery backups"
```

---

### Task 13: Ligne de commande

**Files:**
- Create: `crates/asciitect_cli/Cargo.toml`, `crates/asciitect_cli/src/main.rs`, `crates/asciitect_cli/tests/cli.rs`

**Interfaces:**
- Consumes: `read_project`, `write_project`, `export_png`, `default_font`, `Document`.
- Produces: l'exécutable `asciitect-cli`.
  - `asciitect-cli check <file.asciitect>` : écrit `ok: <cols>x<rows> cells, N layer(s), N frame(s), N glyph(s), N color(s)` et sort avec 0.
  - `asciitect-cli render <file.asciitect> <out.png> [--frame N] [--scale N]` : écrit le PNG, affiche `wrote <out.png>`, sort avec 0.
  - Toute erreur : message `error: ...` sur la sortie d'erreur, code de sortie 1, aucun fichier écrit.

- [ ] **Step 1: Créer la crate et écrire les tests qui échouent**

`crates/asciitect_cli/Cargo.toml`:
```toml
[package]
name = "asciitect_cli"
version.workspace = true
edition.workspace = true
publish.workspace = true

[[bin]]
name = "asciitect-cli"
path = "src/main.rs"

[dependencies]
asciitect_core = { path = "../asciitect_core" }
asciitect_io = { path = "../asciitect_io" }

[dev-dependencies]
tempfile = "3"
```

`crates/asciitect_cli/src/main.rs`:
```rust
//! Headless access to Asciitect: validate a project, render a frame to PNG.

fn main() {}
```

`crates/asciitect_cli/tests/cli.rs`:
```rust
use std::path::Path;
use std::process::{Command, Output};

use asciitect_core::Document;
use asciitect_io::{default_font, write_project};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_asciitect-cli")).args(args).output().unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn project(dir: &Path) -> String {
    let doc = Document::new(4, 2, default_font()).unwrap();
    let path = dir.join("art.asciitect");
    std::fs::write(&path, write_project(&doc)).unwrap();
    path.to_str().unwrap().to_owned()
}

#[test]
fn check_describes_a_valid_project() {
    let dir = tempfile::tempdir().unwrap();
    let output = cli(&["check", &project(dir.path())]);
    assert!(output.status.success(), "{}", stderr(&output));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.trim(), "ok: 4x2 cells, 1 layer(s), 1 frame(s), 95 glyph(s), 16 color(s)");
}

#[test]
fn check_reports_the_line_of_a_broken_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("broken.asciitect");
    std::fs::write(&path, "asciitect 1\ncanvas x 2\n").unwrap();
    let output = cli(&["check", path.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).starts_with("error: "));
    assert!(stderr(&output).contains("line 2"), "{}", stderr(&output));
}

#[test]
fn check_rejects_missing_files_and_other_file_types() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("nope.asciitect");
    let output = cli(&["check", missing.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("nope.asciitect"));

    let binary = dir.path().join("image.png");
    std::fs::write(&binary, [0x89, b'P', b'N', b'G', 0xff, 0x00]).unwrap();
    let output = cli(&["check", binary.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).starts_with("error: "));
}

#[test]
fn render_writes_a_png() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.png");
    let output = cli(&["render", &project(dir.path()), out.to_str().unwrap(), "--scale", "2"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(&bytes[..4], &[0x89, b'P', b'N', b'G']);
}

#[test]
fn render_failures_write_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let file = project(dir.path());
    let out = dir.path().join("out.png");
    let out = out.to_str().unwrap();
    for (options, needle) in [
        (vec!["--frame", "7"], "no such frame"),
        (vec!["--scale", "0"], "scale must be"),
        (vec!["--scale", "big"], "is not a number"),
        (vec!["--scale"], "needs a value"),
        (vec!["--bogus", "1"], "usage:"),
    ] {
        let mut args = vec!["render", file.as_str(), out];
        args.extend(options);
        let output = cli(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert!(stderr(&output).contains(needle), "{args:?} gave {}", stderr(&output));
        assert!(!Path::new(out).exists(), "{args:?}");
    }
}

#[test]
fn bad_usage_prints_the_usage() {
    for args in [vec![], vec!["check"], vec!["render", "only-one"], vec!["dance"]] {
        let output = cli(&args);
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert!(stderr(&output).contains("usage:"), "{args:?}");
    }
}
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_cli`
Expected: les six tests échouent (l'exécutable ne fait rien : code de sortie 0, sorties vides).

- [ ] **Step 3: Écrire l'implémentation**

Remplacer le contenu de `crates/asciitect_cli/src/main.rs` par:
```rust
//! Headless access to Asciitect: validate a project, render a frame to PNG.

use std::process::ExitCode;

use asciitect_core::Document;
use asciitect_io::{export_png, read_project};

const USAGE: &str = "usage:
  asciitect-cli check <file.asciitect>
  asciitect-cli render <file.asciitect> <out.png> [--frame N] [--scale N]";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<String, String> {
    match args {
        [command, file] if command == "check" => check(file),
        [command, file, out, options @ ..] if command == "render" => render(file, out, options),
        _ => Err(USAGE.to_owned()),
    }
}

fn load(file: &str) -> Result<Document, String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    read_project(&text).map_err(|e| format!("{file}: {e}"))
}

fn check(file: &str) -> Result<String, String> {
    let doc = load(file)?;
    Ok(format!(
        "ok: {}x{} cells, {} layer(s), {} frame(s), {} glyph(s), {} color(s)",
        doc.cols(),
        doc.rows(),
        doc.layers().len(),
        doc.frames().len(),
        doc.font.glyphs().len(),
        doc.palette.len(),
    ))
}

fn render(file: &str, out: &str, options: &[String]) -> Result<String, String> {
    let mut frame = 0usize;
    let mut scale = 1u32;
    let mut options = options.iter();
    while let Some(option) = options.next() {
        let value = options.next().ok_or_else(|| format!("{option} needs a value"))?;
        let not_a_number = || format!("{option}: `{value}` is not a number");
        match option.as_str() {
            "--frame" => frame = value.parse().map_err(|_| not_a_number())?,
            "--scale" => scale = value.parse().map_err(|_| not_a_number())?,
            _ => return Err(USAGE.to_owned()),
        }
    }
    let doc = load(file)?;
    let png = export_png(&doc, frame, scale).map_err(|e| e.to_string())?;
    std::fs::write(out, png).map_err(|e| format!("{out}: {e}"))?;
    Ok(format!("wrote {out}"))
}
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_cli`
Expected: `test result: ok. 6 passed`.

- [ ] **Step 5: Vérification complète**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`. C'est le verdict du lot 1a.

- [ ] **Step 6: Commit**

```bash
git add Cargo.lock crates/asciitect_cli
git commit -m "feat(cli): check and render commands"
```

---

## Ce que ce plan ne couvre pas

- L'application egui (canevas, outils, palette, planche de glyphes, ouverture et enregistrement, récupération au lancement, compilation web de l'application) : plan du lot 1b, écrit une fois ce plan livré.
- La migration d'anciens formats : seule la version 1 existe. Le refus d'une version plus récente est en place.
- L'annulation des ajouts de calques et de frames : ces opérations arrivent avec leur interface, au lot 3.
