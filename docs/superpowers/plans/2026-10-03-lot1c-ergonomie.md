# Lot 1c — ergonomie : plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** rendre l'éditeur évident à l'usage : nouvelle disposition, couleurs lisibles et rapides à modifier, palette par défaut Resurrect 64, dessin redimensionnable, icône d'application.

**Architecture:** toute règle vit dans `asciitect_core` (`Session`) : redimensionnement par un `Op` annulable, couleur libre résolue au premier trait, modification de bloc en une étape. `asciitect_app` ne fait que disposer les panneaux et transmettre les gestes. Trois tâches de noyau d'abord, puis six tâches d'interface qui consomment leurs API.

**Tech Stack:** Rust 1.98 (édition 2024), egui/eframe 0.36.2, egui_kittest 0.36.2 pour les tests d'interface, `winresource` (compilation Windows seulement).

**Spec:** `docs/superpowers/specs/2026-10-03-ergonomie-design.md` (complète `2026-10-02-asciitect-design.md`).

## Global Constraints

- Vérification qui fait autorité : `./verify.ps1` à la racine, depuis **PowerShell**. Jamais `cargo` depuis Git Bash (le `link.exe` de Git masque celui de MSVC). Une tâche n'est finie que si `verify.ps1` affiche `PASS`.
- `verify.ps1` compile aussi en `wasm32-unknown-unknown` : aucun code natif hors `#[cfg(not(target_arch = "wasm32"))]`.
- `cargo ... --locked` partout : une dépendance ajoutée demande de régénérer `Cargo.lock` une fois sans `--locked`, puis de le commiter.
- Code, commentaires, noms et textes d'interface en anglais ; documents en français. Textes d'interface en casse de phrase (« Swap colors »).
- Densité de commentaires du code existant : un `///` par élément public, un commentaire seulement là où le pourquoi n'est pas évident.
- Ne jamais éditer un fichier source avec une cmdlet PowerShell de texte (`Get-Content`, `Set-Content`) : encodage et BOM cassés. Utiliser les outils d'édition.
- Ne pas régénérer l'image de référence `crates/asciitect_io/tests/golden/sample.png`.
- Pièges egui 0.36 : `App::ui` (pas `update`), `egui::Panel::left/right/top/bottom`, `Sense::drag()` pour peindre, `TexturesDelta` à vider dans les tests, kittest à `1/60` s par image. Avant d'utiliser une API egui incertaine, lire sa source dans `~/.cargo/registry/src/*/egui-0.36.2/src/`.
- Noms accessibles : chaque élément cliquable a un nom (`WidgetInfo::labeled`) ; les tests kittest trouvent les éléments par ces noms. Les constantes de nom sont publiques et les tests les importent.
- Commits : un par tâche au moins, message en anglais au format `feat(core): …` / `feat(app): …`, terminé par `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- Échecs préexistants : les signaler, ne pas les corriger.

## Review Focus

1. **Redimensionner pendant un geste** (trait en cours, curseur de texte, sélection plus grande que la nouvelle taille) : aucun panic, la sélection et le curseur disparaissent. → test en tâche 2.
2. **Palette très longue** (fichier ancien de 300 couleurs) : la colonne couleurs défile, les pastilles restent visibles. → test en tâche 5.
3. **Dessin trop grand pour s'afficher** (257 × 1) : le volet de taille marche encore et permet de le réduire. → test en tâche 7.
4. **Hex collé tel quel** (`#ABCDEF`, espaces autour, 3 chiffres, lettre hors hex) : les deux premiers passent, les autres rougissent le champ sans rien changer. → test en tâche 6.
5. **Poignée tirée au-delà des bornes** (au-delà du bord opposé, ou au-delà de 1024) : la taille est bornée à 1 et 1024, jamais d'erreur. → test en tâche 8.

## Structure des fichiers

| Fichier | Rôle | Tâche |
|---|---|---|
| `crates/asciitect_core/src/color.rs` | palettes `vga_16` et `resurrect_64`, crédit | 1 |
| `crates/asciitect_core/src/anchor.rs` (nouveau) | `Align`, `Anchor`, décalage du contenu | 2 |
| `crates/asciitect_core/src/session/resize.rs` (nouveau) | `Session::resize_canvas` | 2 |
| `crates/asciitect_core/src/session/colors.rs` (nouveau) | `Well`, couleur libre, échange, modification de bloc | 3 |
| `crates/asciitect_app/src/layout.rs` (nouveau) | panneaux autour du dessin, tailles | 4 |
| `crates/asciitect_app/src/colors.rs` | colonne couleurs | 5, 6 |
| `crates/asciitect_app/src/resize.rs` (nouveau) | volet de taille, poignées | 7, 8 |
| `crates/asciitect_app/src/icon.rs` (nouveau) | motif de l'icône, `.ico` | 9 |

`session.rs` fait déjà 1284 lignes : les nouvelles méthodes vont dans des sous-modules `session/*.rs` déclarés par `mod colors; mod resize;` en tête de `session.rs` (un sous-module voit les champs privés de son parent).

---

### Task 1: Palette par défaut Resurrect 64

**Files:**
- Modify: `crates/asciitect_core/src/color.rs`, `crates/asciitect_core/src/document.rs:83-92`, `crates/asciitect_core/src/session.rs:120-124`, `crates/asciitect_core/src/lib.rs`
- Modify: `crates/asciitect_io/tests/golden.rs`, `crates/asciitect_io/assets/CREDITS.md`, `crates/asciitect_app/src/dialogs.rs` (fonction `help`), `crates/asciitect_app/tests/colors.rs`

**Interfaces:**
- Produces: `Palette::resurrect_64() -> Palette`, `Palette::vga_16() -> Palette` (ancien `default_16`, renommé), `asciitect_core::DEFAULT_PALETTE_CREDIT: &str`. `Document::new` utilise `resurrect_64`. `Session::new` met la couleur de glyphe sur le blanc `#ffffff` s'il est dans la palette (indice 9 dans Resurrect 64), sinon sur la dernière entrée.

- [ ] **Step 1: écrire les tests qui échouent** dans `color.rs` (module `tests`) :

```rust
#[test]
fn resurrect_64_matches_the_published_palette() {
    let palette = Palette::resurrect_64();
    assert_eq!(palette.len(), 64);
    let hex = |i: u32| palette.get(ColorId(i)).unwrap().to_hex();
    assert_eq!(hex(0), "2e222f");
    assert_eq!(hex(9), "ffffff");
    assert_eq!(hex(31), "1ebc73");
    assert_eq!(hex(63), "fdcbb0");
    let mut unique = palette.colors().to_vec();
    unique.sort_by_key(|c| (c.r, c.g, c.b));
    unique.dedup();
    assert_eq!(unique.len(), 64, "no color appears twice");
}
```

dans `document.rs` (module `tests`, réutiliser sa fabrique de police existante) :

```rust
#[test]
fn a_new_document_uses_the_default_palette() {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('a'), vec![true]).unwrap();
    let doc = Document::new(2, 2, font).unwrap();
    assert_eq!(doc.palette, Palette::resurrect_64());
}
```

et dans `session.rs`, remplacer dans `the_initial_brush_is_usable` la ligne `assert_eq!(s.brush.fg, ColorId(15));` par :

```rust
        assert_eq!(s.doc().palette.get(s.brush.fg), Some(Rgb::new(255, 255, 255)));
```

puis ajouter :

```rust
    #[test]
    fn without_white_the_brush_takes_the_last_color() {
        let mut doc = document();
        doc.palette = Palette::from_colors(vec![Rgb::new(1, 2, 3), Rgb::new(4, 5, 6)]);
        assert_eq!(Session::new(doc).brush.fg, ColorId(1));
    }
```

(ajouter `Palette` aux imports du module de tests).

- [ ] **Step 2: lancer** `cargo test -p asciitect_core --locked` → échec de compilation (`resurrect_64` inconnu).

- [ ] **Step 3: implémenter.** Dans `color.rs`, renommer `DEFAULT_16` en `VGA_16` et `default_16` en `vga_16` (commentaire : `/// The classic 16 text-mode colors, black first and white last.`), puis ajouter :

```rust
/// Resurrect 64 by Kerrie Lake (lospec.com/palette-list/resurrect-64), in its published order.
const RESURRECT_64: [u32; 64] = [
    0x2e222f, 0x3e3546, 0x625565, 0x966c6c, 0xab947a, 0x694f62, 0x7f708a, 0x9babb2,
    0xc7dcd0, 0xffffff, 0x6e2727, 0xb33831, 0xea4f36, 0xf57d4a, 0xae2334, 0xe83b3b,
    0xfb6b1d, 0xf79617, 0xf9c22b, 0x7a3045, 0x9e4539, 0xcd683d, 0xe6904e, 0xfbb954,
    0x4c3e24, 0x676633, 0xa2a947, 0xd5e04b, 0xfbff86, 0x165a4c, 0x239063, 0x1ebc73,
    0x91db69, 0xcddf6c, 0x313638, 0x374e4a, 0x547e64, 0x92a984, 0xb2ba90, 0x0b5e65,
    0x0b8a8f, 0x0eaf9b, 0x30e1b9, 0x8ff8e2, 0x323353, 0x484a77, 0x4d65b4, 0x4d9be6,
    0x8fd3ff, 0x45293f, 0x6b3e75, 0x905ea9, 0xa884f3, 0xeaaded, 0x753c54, 0xa24b6f,
    0xcf657f, 0xed8099, 0x831c5d, 0xc32454, 0xf04f78, 0xf68181, 0xfca790, 0xfdcbb0,
];

/// Shown in the credits: where the palette of a new document comes from.
pub const DEFAULT_PALETTE_CREDIT: &str = "The default palette is Resurrect 64 by Kerrie Lake.";
```

```rust
    /// The palette of a new document.
    pub fn resurrect_64() -> Self {
        Self::from_colors(
            RESURRECT_64
                .iter()
                .map(|&v| Rgb::new((v >> 16) as u8, (v >> 8) as u8, v as u8))
                .collect(),
        )
    }
```

Exporter `DEFAULT_PALETTE_CREDIT` depuis `lib.rs`. Dans `document.rs`, `Document::new` : `palette: Palette::resurrect_64(),` et commentaire `/// A blank document: one layer, one 100 ms frame, the default palette.`. Dans `session.rs`, `Session::new` :

```rust
        let white = Rgb::new(255, 255, 255);
        let fg = match doc.palette.find(white) {
            Some(id) => id,
            None if doc.palette.is_empty() => doc.palette.push(white),
            None => ColorId(doc.palette.len() as u32 - 1),
        };
```

- [ ] **Step 4: réparer les usages.** Chercher `default_16` dans tout le dépôt et le remplacer par `vga_16`. Dans `crates/asciitect_io/tests/golden.rs`, juste après `Document::new(...)`, épingler l'ancienne palette pour que l'image de référence ne change pas : `doc.palette = Palette::vga_16();` (importer `Palette`). Lancer `cargo test --workspace --locked` : pour tout autre test dont l'attendu dépend des couleurs VGA, épingler `Palette::vga_16()` dans ce test ; pour ceux qui comptent les entrées (`crates/asciitect_app/tests/colors.rs` : `17`, `ColorId(16)`, `16`), remplacer par `65`, `ColorId(64)`, `64`.

- [ ] **Step 5: crédits.** Dans `CREDITS.md`, renommer le titre en `# Ressources fournies avec Asciitect` et ajouter :

```markdown
## Palette par défaut

- Resurrect 64, par Kerrie Lake (https://lospec.com/palette-list/resurrect-64).
- Utilisation libre ; l'autrice est citée ici et dans la fenêtre des crédits.
- Valeurs recopiées dans `crates/asciitect_core/src/color.rs`.
```

Dans `dialogs.rs`, fonction `help`, sous `ui.label(DEFAULT_FONT_CREDIT);` ajouter `ui.label(asciitect_core::DEFAULT_PALETTE_CREDIT);`.

- [ ] **Step 6: vérifier** `./verify.ps1` → `PASS`.

- [ ] **Step 7: commit** `feat(core): Resurrect 64 as the palette of new documents`.

---

### Task 2: Redimensionner le dessin (noyau)

**Files:**
- Create: `crates/asciitect_core/src/anchor.rs`, `crates/asciitect_core/src/session/resize.rs`, `crates/asciitect_core/tests/resize.rs`
- Modify: `crates/asciitect_core/src/grid.rs`, `document.rs`, `op.rs`, `session.rs` (déclaration `mod resize;`, `undo`, `redo`), `lib.rs`

**Interfaces:**
- Produces:
  - `pub enum Align { Start, Center, End }`, `pub struct Anchor { pub h: Align, pub v: Align }` (`Clone, Copy, Debug, PartialEq, Eq`, `Default` = centre), `Anchor::CENTER`, `Anchor::TOP_LEFT`, `Anchor::offsets(self, old: (u32, u32), new: (u32, u32)) -> (i32, i32)` (position de l'ancienne origine dans le nouveau dessin).
  - `Session::resize_canvas(&mut self, cols: u32, rows: u32, anchor: Anchor) -> Result<bool, DocError>` : `Err(DocError::BadCanvasSize)` hors de `1..=MAX_CANVAS` sans rien changer ; `Ok(true)` si du contenu a été coupé ; même taille → `Ok(false)` sans étape d'annulation.
  - `Op::ReplaceCanvas { cols: u32, rows: u32, cels: Vec<Grid> }`, `OpError::BadCanvas`, `Document::cels(&self) -> &[Grid]`, `Grid::resized(&self, cols: u32, rows: u32, dx: i32, dy: i32) -> Grid`.

- [ ] **Step 1: écrire les tests qui échouent.** `crates/asciitect_core/src/anchor.rs` :

```rust
//! Where the existing drawing stays when the canvas changes size.

/// A position along one axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Start,
    #[default]
    Center,
    End,
}

/// The part of the drawing that does not move: one of nine positions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Anchor {
    pub h: Align,
    pub v: Align,
}

impl Anchor {
    pub const CENTER: Anchor = Anchor {
        h: Align::Center,
        v: Align::Center,
    };
    pub const TOP_LEFT: Anchor = Anchor {
        h: Align::Start,
        v: Align::Start,
    };

    /// Where the old top-left cell lands in a canvas resized from `old` to `new`,
    /// both in columns and rows. Negative when that side is cut.
    pub fn offsets(self, old: (u32, u32), new: (u32, u32)) -> (i32, i32) {
        (offset(self.h, old.0, new.0), offset(self.v, old.1, new.1))
    }
}

fn offset(align: Align, old: u32, new: u32) -> i32 {
    let grow = new as i32 - old as i32;
    match align {
        Align::Start => 0,
        Align::Center => grow.div_euclid(2),
        Align::End => grow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offsets_follow_the_anchor() {
        let at = |h, v| Anchor { h, v }.offsets((4, 3), (8, 7));
        assert_eq!(at(Align::Start, Align::Start), (0, 0));
        assert_eq!(at(Align::Center, Align::Center), (2, 2));
        assert_eq!(at(Align::End, Align::End), (4, 4));
        let cut = Anchor::CENTER.offsets((8, 7), (5, 2));
        assert_eq!(cut, (-2, -3), "an odd cut takes the extra cell from the start");
    }
}
```

`crates/asciitect_core/tests/resize.rs` :

```rust
use asciitect_core::{
    Align, Anchor, DocError, Document, Font, GlyphId, MAX_CANVAS, Session, Tool,
};

fn document() -> Document {
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
    let mut doc = Document::new(4, 3, font).unwrap();
    doc.add_layer("Top");
    doc.add_frame(100);
    doc
}

/// A session with one cell painted at (`x`, `y`) on every layer and frame.
fn painted(x: i32, y: i32) -> Session {
    let mut session = Session::new(document());
    for frame in 0..2 {
        for layer in 0..2 {
            assert!(session.set_frame(frame) && session.set_layer(layer));
            session.pointer_down(x, y);
            session.pointer_up(x, y);
        }
    }
    session
}

fn has(session: &Session, layer: usize, frame: usize, x: i32, y: i32) -> bool {
    let cell = session.doc().cel(layer, frame).unwrap().get(x, y);
    cell.is_some_and(|cell| !cell.is_empty())
}

fn count(session: &Session) -> usize {
    let cels = session.doc().cels();
    cels.iter()
        .flat_map(|grid| grid.cells())
        .filter(|cell| !cell.is_empty())
        .count()
}

const ALIGNS: [Align; 3] = [Align::Start, Align::Center, Align::End];

#[test]
fn every_anchor_resizes_every_cel_and_undoes_exactly() {
    for h in ALIGNS {
        for v in ALIGNS {
            for (cols, rows) in [(7, 5), (2, 2), (7, 2)] {
                let mut session = painted(1, 1);
                let original = session.doc().clone();
                session.resize_canvas(cols, rows, Anchor { h, v }).unwrap();
                let doc = session.doc();
                assert_eq!((doc.cols(), doc.rows()), (cols, rows));
                assert_eq!(doc.cels().len(), 4);
                assert!(doc.cels().iter().all(|g| (g.cols(), g.rows()) == (cols, rows)));
                assert_eq!(doc.validate(), Ok(()));
                let resized = doc.clone();
                session.undo();
                assert_eq!(*session.doc(), original, "{h:?} {v:?} {cols}x{rows}");
                session.redo();
                assert_eq!(*session.doc(), resized);
            }
        }
    }
}

#[test]
fn the_anchor_says_where_the_drawing_stays() {
    for (anchor, at) in [
        (Anchor::TOP_LEFT, (1, 1)),
        (Anchor::CENTER, (3, 3)),
        (Anchor { h: Align::End, v: Align::End }, (5, 5)),
    ] {
        let mut session = painted(1, 1);
        assert_eq!(session.resize_canvas(8, 7, anchor), Ok(false));
        for frame in 0..2 {
            for layer in 0..2 {
                assert!(has(&session, layer, frame, at.0, at.1), "{anchor:?}");
            }
        }
        assert_eq!(count(&session), 4);
    }
}

#[test]
fn shrinking_reports_cut_content_and_undo_brings_it_back() {
    let mut session = painted(3, 2);
    assert_eq!(session.resize_canvas(2, 2, Anchor::TOP_LEFT), Ok(true));
    assert_eq!(count(&session), 0);
    session.undo();
    assert!(has(&session, 1, 1, 3, 2));
    let mut kept = painted(0, 0);
    assert_eq!(kept.resize_canvas(2, 2, Anchor::TOP_LEFT), Ok(false));
    assert_eq!(count(&kept), 4);
}

#[test]
fn sizes_outside_the_limits_are_refused_without_a_change() {
    let mut session = painted(1, 1);
    let (original, revision) = (session.doc().clone(), session.revision());
    for (cols, rows) in [(0, 3), (4, 0), (MAX_CANVAS + 1, 3), (4, MAX_CANVAS + 1)] {
        assert_eq!(
            session.resize_canvas(cols, rows, Anchor::CENTER),
            Err(DocError::BadCanvasSize)
        );
    }
    assert_eq!(*session.doc(), original);
    assert_eq!(session.revision(), revision);
    assert!(session.resize_canvas(MAX_CANVAS, 1, Anchor::CENTER).is_ok());
}

#[test]
fn the_same_size_is_not_an_undo_step() {
    let mut session = Session::new(document());
    assert_eq!(session.resize_canvas(4, 3, Anchor::CENTER), Ok(false));
    assert!(!session.can_undo());
    assert_eq!(session.revision(), 0);
}

#[test]
fn a_resize_drops_the_selection_the_text_cursor_and_a_running_stroke() {
    let mut session = Session::new(document());
    session.select_all();
    session.tool = Tool::Text;
    session.pointer_down(3, 2);
    session.pointer_up(3, 2);
    assert!(session.accepts_text());
    session.resize_canvas(2, 2, Anchor::TOP_LEFT).unwrap();
    assert_eq!(session.selection(), None);
    assert!(!session.accepts_text());

    let mut session = Session::new(document());
    let blank = session.doc().clone();
    session.pointer_down(0, 0);
    session.resize_canvas(6, 6, Anchor::TOP_LEFT).unwrap();
    session.pointer_drag(5, 5);
    assert_eq!(count(&session), 1, "the stroke ended with the resize");
    session.undo();
    session.undo();
    assert_eq!(*session.doc(), blank);
}

#[test]
fn undoing_a_resize_drops_a_selection_that_no_longer_fits() {
    let mut session = Session::new(document());
    session.resize_canvas(8, 7, Anchor::TOP_LEFT).unwrap();
    session.select_all();
    session.undo();
    assert_eq!(session.selection(), None);
}
```

Dans `op.rs`, ajouter au tableau `cases` de `a_rejected_op_changes_nothing` :

```rust
            (
                Op::ReplaceCanvas {
                    cols: 3,
                    rows: 2,
                    cels: Vec::new(),
                },
                OpError::BadCanvas,
            ),
            (
                Op::ReplaceCanvas {
                    cols: 4,
                    rows: 2,
                    cels: vec![Grid::new(3, 2)],
                },
                OpError::BadCanvas,
            ),
            (
                Op::ReplaceCanvas {
                    cols: 0,
                    rows: 2,
                    cels: vec![Grid::new(0, 2)],
                },
                OpError::BadCanvas,
            ),
```

(importer `Grid` dans le module de tests).

- [ ] **Step 2: lancer** `cargo test -p asciitect_core --locked` → échec de compilation.

- [ ] **Step 3: implémenter.**

`grid.rs` :

```rust
    /// A grid of another size holding these cells moved by (`dx`, `dy`).
    /// Cells that land outside are dropped.
    pub fn resized(&self, cols: u32, rows: u32, dx: i32, dy: i32) -> Grid {
        let mut out = Grid::new(cols, rows);
        for y in 0..self.rows as i32 {
            for x in 0..self.cols as i32 {
                let cell = self.cells[self.index(x, y)];
                if !cell.is_empty() {
                    out.set(x + dx, y + dy, cell);
                }
            }
        }
        out
    }
```

`document.rs` :

```rust
    /// Every cel: `cels()[frame * layers().len() + layer]`.
    pub fn cels(&self) -> &[Grid] {
        &self.cels
    }

    /// Swaps in a canvas of another size and returns the previous one. The caller
    /// guarantees one grid of `cols` by `rows` per layer and frame.
    pub(crate) fn replace_canvas(
        &mut self,
        cols: u32,
        rows: u32,
        cels: Vec<Grid>,
    ) -> (u32, u32, Vec<Grid>) {
        let previous = std::mem::replace(&mut self.cels, cels);
        let size = (self.cols, self.rows);
        self.cols = cols;
        self.rows = rows;
        (size.0, size.1, previous)
    }
```

`op.rs` : ajouter la variante

```rust
    /// Replaces the canvas: its size and every cel, in document order.
    /// A resize is done, and undone, this way.
    ReplaceCanvas {
        cols: u32,
        rows: u32,
        cels: Vec<Grid>,
    },
```

l'erreur `BadCanvas` (`"the canvas does not fit the document"`), extraire du bras `SetCells` la vérification d'une cellule dans

```rust
fn check_cell(doc: &Document, cell: Cell) -> Result<(), OpError> {
    if let Some(ink) = cell.ink {
        if !doc.font.contains(ink.glyph) {
            return Err(OpError::UnknownGlyph(ink.glyph));
        }
        if !doc.palette.contains(ink.fg) {
            return Err(OpError::UnknownColor(ink.fg));
        }
    }
    if let Some(bg) = cell.bg
        && !doc.palette.contains(bg)
    {
        return Err(OpError::UnknownColor(bg));
    }
    Ok(())
}
```

(le bras `SetCells` l'appelle), et le bras :

```rust
        Op::ReplaceCanvas { cols, rows, cels } => {
            let valid = 1..=MAX_CANVAS;
            let fits = valid.contains(cols)
                && valid.contains(rows)
                && cels.len() == doc.cels().len()
                && cels
                    .iter()
                    .all(|grid| grid.cols() == *cols && grid.rows() == *rows);
            if !fits {
                return Err(OpError::BadCanvas);
            }
            for grid in cels {
                for &cell in grid.cells() {
                    check_cell(doc, cell)?;
                }
            }
            let same = doc.cols() == *cols && doc.rows() == *rows && doc.cels() == cels.as_slice();
            let (old_cols, old_rows, old) = doc.replace_canvas(*cols, *rows, cels.clone());
            Ok(Applied {
                inverse: Op::ReplaceCanvas {
                    cols: old_cols,
                    rows: old_rows,
                    cels: old,
                },
                dirty: if same { Dirty::None } else { Dirty::All },
            })
        }
```

`session.rs` : `mod resize;` en tête, et dans `undo` / `redo`, oublier ce qui ne tient plus quand la taille a changé :

```rust
    pub fn undo(&mut self) {
        let size = (self.doc.cols(), self.doc.rows());
        let dirty = self.history.undo(&mut self.doc);
        self.changed(dirty);
        self.forget_if_resized(size);
    }
```

(idem `redo`), avec dans `session/resize.rs` :

```rust
//! Changing the canvas size.

use crate::{Anchor, DocError, Grid, MAX_CANVAS, Op};

use super::Session;

impl Session {
    /// Resizes the canvas of every layer and frame as one undo step. `anchor` says which
    /// part of the drawing stays put. Returns whether content was cut off.
    pub fn resize_canvas(
        &mut self,
        cols: u32,
        rows: u32,
        anchor: Anchor,
    ) -> Result<bool, DocError> {
        let valid = 1..=MAX_CANVAS;
        if !valid.contains(&cols) || !valid.contains(&rows) {
            return Err(DocError::BadCanvasSize);
        }
        let old = (self.doc.cols(), self.doc.rows());
        if old == (cols, rows) {
            return Ok(false);
        }
        // A stroke in progress ends here: its cells belong to the old canvas.
        if self.drag.take().is_some() {
            self.history.end_group();
        }
        self.text_cursor = None;
        self.selection = None;
        let (dx, dy) = anchor.offsets(old, (cols, rows));
        let filled = |cels: &[Grid]| -> usize {
            cels.iter()
                .flat_map(|grid| grid.cells())
                .filter(|cell| !cell.is_empty())
                .count()
        };
        let before = filled(self.doc.cels());
        let cels: Vec<Grid> = self
            .doc
            .cels()
            .iter()
            .map(|grid| grid.resized(cols, rows, dx, dy))
            .collect();
        let cropped = filled(&cels) < before;
        self.commit(&Op::ReplaceCanvas { cols, rows, cels });
        Ok(cropped)
    }

    /// After an undo or a redo: a selection and a text cursor do not survive a size change.
    pub(super) fn forget_if_resized(&mut self, previous: (u32, u32)) {
        if previous != (self.doc.cols(), self.doc.rows()) {
            self.selection = None;
            self.text_cursor = None;
        }
    }
}
```

`lib.rs` : `mod anchor;` et `pub use anchor::{Align, Anchor};`.

- [ ] **Step 4: lancer** `cargo test -p asciitect_core --locked` → tout passe.
- [ ] **Step 5: vérifier** `./verify.ps1` → `PASS`.
- [ ] **Step 6: commit** `feat(core): resize the canvas as an undoable edit`.

---

### Task 3: Couleurs du pinceau (noyau)

**Files:**
- Create: `crates/asciitect_core/src/session/colors.rs`
- Modify: `crates/asciitect_core/src/session.rs`, `op.rs` (bras `SetPaletteColor`), `lib.rs`

**Interfaces:**
- Produces (toutes sur `Session`, sauf `Well`) :
  - `pub enum Well { Glyph, Background }` (`Clone, Copy, Debug, Default, PartialEq, Eq`, défaut `Glyph`), exporté par `lib.rs`.
  - `brush_rgb(&self, well: Well) -> Option<Rgb>` : la couleur montrée (libre si elle existe, sinon l'entrée de palette ; `None` = pas de fond).
  - `brush_entry(&self, well: Well) -> Option<ColorId>` : l'entrée de palette du puits, `None` si la couleur est libre ou s'il n'y a pas de fond.
  - `set_brush_color(&mut self, well: Well, id: ColorId) -> bool` (`false` et rien ne change si `id` est inconnu).
  - `set_free_color(&mut self, well: Well, rgb: Rgb)` : entrée existante réutilisée, sinon couleur libre en attente.
  - `clear_background(&mut self)`, `swap_brush_colors(&mut self)` (sans fond : ne fait rien).
  - `begin_palette_edit(&mut self, id: ColorId) -> bool`, `preview_palette_edit(&mut self, rgb: Rgb)`, `finish_palette_edit(&mut self)`, `cancel_palette_edit(&mut self)`, `palette_edit(&self) -> Option<ColorId>`.
- Règle : une couleur libre entre dans la palette quand un outil qui peint s'applique (crayon, ligne, rectangle, remplissage, texte), pas avant.
- Règle : `Op::SetPaletteColor` avec la couleur déjà en place renvoie `Dirty::None`, donc ne crée pas d'étape d'annulation.

- [ ] **Step 1: écrire les tests qui échouent** en bas de `session/colors.rs` :

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Document, Font, GlyphId, Tool};

    const RED: Rgb = Rgb::new(250, 1, 2);
    const TEAL: Rgb = Rgb::new(3, 200, 190);

    fn session() -> Session {
        let mut font = Font::new(1, 1).unwrap();
        font.insert(GlyphId(35), Some('#'), vec![true]).unwrap();
        Session::new(Document::new(6, 4, font).unwrap())
    }

    fn click(session: &mut Session, x: i32, y: i32) {
        session.pointer_down(x, y);
        session.pointer_up(x, y);
    }

    fn colors(session: &Session) -> usize {
        session.doc().palette.len()
    }

    #[test]
    fn a_free_color_joins_the_palette_at_the_first_stroke() {
        let mut s = session();
        let before = colors(&s);
        s.set_free_color(Well::Glyph, RED);
        s.set_free_color(Well::Background, TEAL);
        assert_eq!(colors(&s), before, "trying colors does not grow the palette");
        assert_eq!(s.brush_rgb(Well::Glyph), Some(RED));
        assert_eq!(s.brush_rgb(Well::Background), Some(TEAL));
        assert_eq!(s.brush_entry(Well::Glyph), None);
        click(&mut s, 1, 1);
        assert_eq!(colors(&s), before + 2);
        let cell = s.doc().cel(0, 0).unwrap().get(1, 1).unwrap();
        assert_eq!(s.doc().palette.get(cell.ink.unwrap().fg), Some(RED));
        assert_eq!(s.doc().palette.get(cell.bg.unwrap()), Some(TEAL));
        assert_eq!(s.brush_entry(Well::Glyph), Some(cell.ink.unwrap().fg));
        click(&mut s, 2, 2);
        assert_eq!(colors(&s), before + 2, "the entry is reused");
    }

    #[test]
    fn a_color_already_in_the_palette_reuses_its_entry() {
        let mut s = session();
        let before = colors(&s);
        let existing = s.doc().palette.get(ColorId(3)).unwrap();
        s.set_free_color(Well::Background, existing);
        assert_eq!(s.brush_entry(Well::Background), Some(ColorId(3)));
        click(&mut s, 0, 0);
        assert_eq!(colors(&s), before);
    }

    #[test]
    fn every_painting_tool_resolves_a_free_color_and_the_eraser_does_not() {
        for tool in [Tool::Pencil, Tool::Line, Tool::Rect, Tool::Fill] {
            let mut s = session();
            let before = colors(&s);
            s.tool = tool;
            s.set_free_color(Well::Glyph, RED);
            click(&mut s, 1, 1);
            assert_eq!(colors(&s), before + 1, "{tool:?}");
        }
        let mut s = session();
        let before = colors(&s);
        s.set_free_color(Well::Glyph, RED);
        s.tool = Tool::Text;
        click(&mut s, 1, 1);
        assert_eq!(colors(&s), before, "placing the cursor paints nothing");
        s.type_char('#');
        assert_eq!(colors(&s), before + 1);
        let mut s = session();
        let before = colors(&s);
        s.set_free_color(Well::Glyph, RED);
        s.tool = Tool::Eraser;
        click(&mut s, 1, 1);
        assert_eq!(colors(&s), before);
    }

    #[test]
    fn choosing_an_entry_replaces_a_free_color() {
        let mut s = session();
        s.set_free_color(Well::Glyph, RED);
        assert!(s.set_brush_color(Well::Glyph, ColorId(4)));
        assert_eq!(s.brush_entry(Well::Glyph), Some(ColorId(4)));
        assert!(!s.set_brush_color(Well::Glyph, ColorId(9999)));
        assert_eq!(s.brush_entry(Well::Glyph), Some(ColorId(4)));
        assert!(s.set_brush_color(Well::Background, ColorId(2)));
        assert_eq!(s.brush.bg, Some(ColorId(2)));
        s.set_free_color(Well::Background, TEAL);
        s.clear_background();
        assert_eq!(s.brush_rgb(Well::Background), None);
        assert_eq!(s.brush.bg, None);
    }

    #[test]
    fn swap_exchanges_entries_and_free_colors() {
        let mut s = session();
        let glyph = s.brush_rgb(Well::Glyph);
        s.swap_brush_colors();
        assert_eq!(s.brush_rgb(Well::Glyph), glyph, "no background: nothing to swap");
        assert_eq!(s.brush_rgb(Well::Background), None);
        s.set_brush_color(Well::Glyph, ColorId(4));
        s.set_brush_color(Well::Background, ColorId(2));
        s.swap_brush_colors();
        assert_eq!(s.brush_entry(Well::Glyph), Some(ColorId(2)));
        assert_eq!(s.brush_entry(Well::Background), Some(ColorId(4)));
        s.set_free_color(Well::Glyph, RED);
        s.swap_brush_colors();
        assert_eq!(s.brush_rgb(Well::Background), Some(RED));
        assert_eq!(s.brush_entry(Well::Glyph), Some(ColorId(4)));
        s.set_free_color(Well::Glyph, TEAL);
        s.swap_brush_colors();
        assert_eq!(s.brush_rgb(Well::Glyph), Some(RED));
        assert_eq!(s.brush_rgb(Well::Background), Some(TEAL));
    }

    #[test]
    fn the_picker_tool_forgets_free_colors() {
        let mut s = session();
        s.set_brush_color(Well::Background, ColorId(2));
        click(&mut s, 1, 1);
        s.set_free_color(Well::Glyph, RED);
        s.set_free_color(Well::Background, TEAL);
        s.tool = Tool::Picker;
        click(&mut s, 1, 1);
        assert_eq!(s.brush_entry(Well::Background), Some(ColorId(2)));
        assert!(s.brush_entry(Well::Glyph).is_some());
    }

    #[test]
    fn a_palette_edit_previews_live_and_is_one_undo_step() {
        let mut s = session();
        let id = s.brush.fg;
        let original = s.doc().palette.get(id).unwrap();
        click(&mut s, 1, 1);
        assert!(s.begin_palette_edit(id));
        assert_eq!(s.palette_edit(), Some(id));
        let revision = s.revision();
        s.take_dirty();
        s.preview_palette_edit(RED);
        s.preview_palette_edit(TEAL);
        assert_eq!(s.doc().palette.get(id), Some(TEAL));
        assert_eq!(s.take_dirty(), Dirty::All);
        assert_eq!(s.revision(), revision, "a preview is not an edit yet");
        s.finish_palette_edit();
        assert_eq!(s.palette_edit(), None);
        assert_eq!(s.doc().palette.get(id), Some(TEAL));
        s.undo();
        assert_eq!(s.doc().palette.get(id), Some(original));
        assert!(s.can_undo(), "the painted cell is still there to undo");
        s.undo();
        assert!(!s.can_undo());
    }

    #[test]
    fn an_edit_without_a_change_or_cancelled_leaves_no_undo_step() {
        let mut s = session();
        let id = s.brush.fg;
        let original = s.doc().palette.get(id).unwrap();
        assert!(s.begin_palette_edit(id));
        s.finish_palette_edit();
        assert!(!s.can_undo());
        assert!(s.begin_palette_edit(id));
        s.preview_palette_edit(RED);
        s.preview_palette_edit(original);
        s.finish_palette_edit();
        assert!(!s.can_undo());
        assert!(s.begin_palette_edit(id));
        s.preview_palette_edit(RED);
        s.cancel_palette_edit();
        assert_eq!(s.doc().palette.get(id), Some(original));
        assert_eq!(s.palette_edit(), None);
        assert!(!s.can_undo());
        s.set_palette_color(id, original);
        assert!(!s.can_undo(), "setting the same color changes nothing");
        assert!(!s.begin_palette_edit(ColorId(9999)));
    }

    #[test]
    fn another_action_finishes_a_palette_edit_first() {
        let mut s = session();
        let id = s.brush.fg;
        let original = s.doc().palette.get(id).unwrap();
        s.begin_palette_edit(id);
        s.preview_palette_edit(RED);
        click(&mut s, 0, 0);
        assert_eq!(s.palette_edit(), None);
        assert_eq!(s.doc().palette.get(id), Some(RED));
        s.begin_palette_edit(id);
        s.preview_palette_edit(TEAL);
        s.undo();
        assert_eq!(s.doc().palette.get(id), Some(RED), "the edit was finished, then undone");
        s.undo();
        s.undo();
        assert_eq!(s.doc().palette.get(id), Some(original));
    }
}
```

- [ ] **Step 2: lancer** `cargo test -p asciitect_core --locked` → échec de compilation.

- [ ] **Step 3: implémenter.**

`op.rs`, bras `SetPaletteColor` : `dirty: if previous == *rgb { Dirty::None } else { Dirty::All },`.

`session.rs` : `mod colors;` et `pub use colors::Well;` (réexporter `Well` depuis `lib.rs`) ; trois champs privés dans `Session`, initialisés à `None` dans `new` :

```rust
    /// Colors chosen for the brush that are not in the palette yet.
    free_fg: Option<Rgb>,
    free_bg: Option<Rgb>,
    palette_edit: Option<colors::PaletteEdit>,
```

Commenter le champ `brush` : `/// Colors written here directly lose to a pending free color: use `set_brush_color`.`

Remplacer chaque `self.brush.cell()` de `session.rs` (crayon dans `pointer_down` et `pointer_drag`, ligne et rectangle dans `pointer_up`, `fill`) par un appel préalable `let cell = self.brush_cell();` puis l'usage de `cell` (ne pas écrire `self.paint(.., self.brush_cell())` : deux emprunts mutables). Dans `type_char`, appeler `self.brush_cell();` après les deux retours anticipés, avant de construire la cellule. Dans `pick`, ajouter en fin de fonction `self.free_fg = None; self.free_bg = None;` (seulement quand une cellule non vide a été prélevée). Appeler `self.finish_palette_edit();` en première ligne de `pointer_down`, `undo`, `redo`, de `resize_canvas` (dans `session/resize.rs`, après le contrôle des bornes) et de `into_document` (qui devient `pub fn into_document(mut self)`).

`session/colors.rs` :

```rust
//! The brush colors: palette entries, colors not in the palette yet, and editing an entry.

use crate::{Cell, ColorId, Dirty, Rgb};

use super::Session;

/// One of the two colors of the brush.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Well {
    #[default]
    Glyph,
    Background,
}

/// A palette entry being adjusted: the palette shows the new color, the history does not
/// know it yet.
pub(super) struct PaletteEdit {
    id: ColorId,
    original: Rgb,
}

impl Session {
    /// The color the brush shows for `well`; `None` is a transparent background.
    pub fn brush_rgb(&self, well: Well) -> Option<Rgb> {
        let (free, entry) = match well {
            Well::Glyph => (self.free_fg, Some(self.brush.fg)),
            Well::Background => (self.free_bg, self.brush.bg),
        };
        free.or_else(|| entry.and_then(|id| self.doc.palette.get(id)))
    }

    /// The palette entry `well` paints with; `None` for a free color or no background.
    pub fn brush_entry(&self, well: Well) -> Option<ColorId> {
        match well {
            Well::Glyph => self.free_fg.is_none().then_some(self.brush.fg),
            Well::Background => self.brush.bg.filter(|_| self.free_bg.is_none()),
        }
    }

    /// Paints `well` with a palette entry. Returns false, changing nothing, for an unknown one.
    pub fn set_brush_color(&mut self, well: Well, id: ColorId) -> bool {
        if !self.doc.palette.contains(id) {
            return false;
        }
        match well {
            Well::Glyph => {
                self.brush.fg = id;
                self.free_fg = None;
            }
            Well::Background => {
                self.brush.bg = Some(id);
                self.free_bg = None;
            }
        }
        true
    }

    /// Paints `well` with any color. One the palette lacks joins it at the first stroke,
    /// so trying colors does not fill the palette.
    pub fn set_free_color(&mut self, well: Well, rgb: Rgb) {
        if let Some(id) = self.doc.palette.find(rgb) {
            self.set_brush_color(well, id);
            return;
        }
        match well {
            Well::Glyph => self.free_fg = Some(rgb),
            Well::Background => self.free_bg = Some(rgb),
        }
    }

    pub fn clear_background(&mut self) {
        self.brush.bg = None;
        self.free_bg = None;
    }

    /// Exchanges the glyph and background colors. Without a background there is nothing
    /// to exchange.
    pub fn swap_brush_colors(&mut self) {
        if self.brush.bg.is_none() && self.free_bg.is_none() {
            return;
        }
        let (fg_id, fg_free) = (self.brush.fg, self.free_fg.take());
        let (bg_id, bg_free) = (self.brush.bg, self.free_bg.take());
        if let Some(id) = bg_id {
            self.brush.fg = id;
        }
        self.free_fg = bg_free;
        self.brush.bg = Some(fg_id);
        self.free_bg = fg_free;
    }

    /// What the painting tools write, once free colors have their palette entries.
    pub(super) fn brush_cell(&mut self) -> Cell {
        if let Some(rgb) = self.free_fg.take() {
            self.brush.fg = self.add_color(rgb);
        }
        if let Some(rgb) = self.free_bg.take() {
            self.brush.bg = Some(self.add_color(rgb));
        }
        self.brush.cell()
    }

    /// Starts adjusting a palette entry. Returns false for an unknown one.
    pub fn begin_palette_edit(&mut self, id: ColorId) -> bool {
        self.finish_palette_edit();
        let Some(original) = self.doc.palette.get(id) else {
            return false;
        };
        self.palette_edit = Some(PaletteEdit { id, original });
        true
    }

    /// The entry being adjusted.
    pub fn palette_edit(&self) -> Option<ColorId> {
        self.palette_edit.as_ref().map(|edit| edit.id)
    }

    /// Shows the entry being adjusted in another color, without recording an edit.
    pub fn preview_palette_edit(&mut self, rgb: Rgb) {
        let Some(edit) = &self.palette_edit else {
            return;
        };
        if self.doc.palette.set(edit.id, rgb) != Some(rgb) {
            self.dirty = Dirty::All;
        }
    }

    /// Keeps the adjusted color as one undo step; none when the color did not change.
    pub fn finish_palette_edit(&mut self) {
        let Some(edit) = self.palette_edit.take() else {
            return;
        };
        // Back to the original first, so the recorded edit goes from it to the new color.
        if let Some(current) = self.doc.palette.set(edit.id, edit.original) {
            self.set_palette_color(edit.id, current);
        }
    }

    /// Gives the entry its original color back.
    pub fn cancel_palette_edit(&mut self) {
        if let Some(edit) = self.palette_edit.take() {
            self.doc.palette.set(edit.id, edit.original);
            self.dirty = Dirty::All;
        }
    }
}
```

Attention : `set_palette_color` ne doit pas rappeler `finish_palette_edit` (récursion) ; il reste tel quel.

- [ ] **Step 4: lancer** `cargo test --workspace --locked` → tout passe (les tests existants de `session.rs` compris).
- [ ] **Step 5: vérifier** `./verify.ps1` → `PASS`.
- [ ] **Step 6: commit** `feat(core): free brush colors, color swap and one-step palette edits`.

---

### Task 4: Disposition

**Files:**
- Create: `crates/asciitect_app/src/layout.rs`, `crates/asciitect_app/tests/layout.rs`
- Modify: `crates/asciitect_app/src/app.rs`, `tools.rs`, `glyphs.rs` (constante `TILE`), `main.rs`, `lib.rs`, `tests/common/mod.rs`

**Interfaces:**
- Produces:
  - `pub mod layout` avec `TOOLS_WIDTH: f32 = 48.0`, `COLORS_WIDTH: f32 = 164.0`, `GLYPHS_WIDTH: f32 = 280.0`, `MIN_CANVAS_WIDTH: f32 = 320.0`, `MIN_WINDOW: [f32; 2] = [880.0, 560.0]`.
  - `#[derive(Default)] pub struct Panels { pub surface: Surface, pub glyph_sheet: GlyphSheet }` ; `App` a un champ `pub panels: Panels` qui remplace `surface` et `glyph_sheet`.
  - `pub struct Asked { pub action: Option<Action>, pub color: Option<ColorRequest> }` et `pub fn show(ui: &mut Ui, editor: &mut Editor, panels: &mut Panels, notice: Option<&str>) -> Asked` : dessine les cinq panneaux, ne décide de rien.
  - `tests/common/mod.rs` : `pub fn window_sized(app: App, size: Vec2) -> Window` ; `window_of` l'appelle avec `vec2(1240.0, 820.0)`.

- [ ] **Step 1: écrire les tests qui échouent** dans `crates/asciitect_app/tests/layout.rs` :

```rust
mod common;

use asciitect_app::App;
use asciitect_app::colors::swatch_name;
use asciitect_app::editor::Editor;
use asciitect_app::layout::{MIN_CANVAS_WIDTH, MIN_WINDOW};
use asciitect_app::shortcuts::Action;
use asciitect_core::ColorId;
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use egui_kittest::kittest::Queryable;

const TOOLS: [Action; 8] = [
    Action::Pencil,
    Action::Eraser,
    Action::Line,
    Action::Rect,
    Action::Fill,
    Action::Picker,
    Action::Select,
    Action::Text,
];

#[test]
fn the_panels_run_tools_colors_canvas_glyphs_from_left_to_right() {
    let window = window();
    let tools = TOOLS.map(|tool| {
        window
            .get_by_role_and_label(Role::Button, tool.label())
            .rect()
    });
    for pair in tools.windows(2) {
        assert!(
            (pair[0].center().x - pair[1].center().x).abs() < 0.5,
            "the tools make one column"
        );
        assert!(pair[0].bottom() <= pair[1].top());
    }
    let swatch = window.get_by_label(&swatch_name(ColorId(0))).rect();
    let canvas = window.get_by_label("Canvas").rect();
    let glyph = window.get_by_label("Glyph A").rect();
    assert!(tools[0].right() <= swatch.left());
    assert!(swatch.right() <= canvas.left());
    assert!(canvas.right() <= glyph.left());
    assert!(glyph.width() >= 24.0 && glyph.height() >= 24.0);
}

#[test]
fn the_smallest_window_keeps_a_usable_canvas() {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    let canvas = window.get_by_label("Canvas").rect();
    assert!(canvas.width() >= MIN_CANVAS_WIDTH, "{}", canvas.width());
    let last_tool = window
        .get_by_role_and_label(Role::Button, Action::Text.label())
        .rect();
    assert!(last_tool.bottom() <= MIN_WINDOW[1], "every tool fits the height");
}
```

- [ ] **Step 2: lancer** `cargo test -p asciitect_app --test layout --locked` → échec de compilation (`layout` inconnu).

- [ ] **Step 3: implémenter.** `layout.rs` reprend le corps des panneaux de `App::show` :

```rust
//! Where the panels go around the canvas. Deciding what a click does stays in `app`.

use eframe::egui::{self, Ui};

use crate::canvas::{self, Surface};
use crate::colors::{self, ColorRequest};
use crate::editor::Editor;
use crate::glyphs::{self, GlyphSheet};
use crate::shortcuts::Action;
use crate::{bars, tools};

/// Width of the tool column, in points: one 32-point button and its margins.
pub const TOOLS_WIDTH: f32 = 48.0;

/// Width of the color column, in points: eight palette blocks and its margins.
pub const COLORS_WIDTH: f32 = 164.0;

/// Width of the glyph panel, in points.
pub const GLYPHS_WIDTH: f32 = 280.0;

/// The canvas never gets narrower than this, in points.
pub const MIN_CANVAS_WIDTH: f32 = 320.0;

/// The smallest window: the side panels and a usable canvas.
pub const MIN_WINDOW: [f32; 2] = [880.0, 560.0];

/// What the panels keep from one frame to the next.
#[derive(Default)]
pub struct Panels {
    pub surface: Surface,
    pub glyph_sheet: GlyphSheet,
}

/// What the person asked for in the panels during this frame.
#[derive(Default)]
pub struct Asked {
    pub action: Option<Action>,
    pub color: Option<ColorRequest>,
}

/// Top bar, status bar, then tools, colors, canvas and glyphs from left to right.
pub fn show(ui: &mut Ui, editor: &mut Editor, panels: &mut Panels, notice: Option<&str>) -> Asked {
    let mut asked = Asked::default();
    egui::Panel::top("top_bar").show(ui, |ui| {
        asked.action = asked.action.or(bars::top(ui, editor));
    });
    egui::Panel::bottom("status_bar").show(ui, |ui| {
        bars::status(ui, editor, notice);
    });
    egui::Panel::left("tools")
        .exact_size(TOOLS_WIDTH)
        .resizable(false)
        .show(ui, |ui| {
            asked.action = asked.action.or(tools::show(ui, editor));
        });
    egui::Panel::left("colors")
        .exact_size(COLORS_WIDTH)
        .resizable(false)
        .show(ui, |ui| {
            asked.color = colors::show(ui, editor);
        });
    egui::Panel::right("glyphs")
        .exact_size(GLYPHS_WIDTH)
        .resizable(false)
        .show(ui, |ui| glyphs::show(ui, editor, &mut panels.glyph_sheet));
    egui::CentralPanel::no_frame().show(ui, |ui| {
        canvas::show(ui, editor, &mut panels.surface);
    });
    asked
}
```

`App::show` devient :

```rust
    pub fn show(&mut self, ui: &mut Ui) {
        self.window(ui.ctx());
        self.backup(ui.ctx());
        self.keyboard(ui.ctx());
        let notice = self.notice.as_deref();
        let asked = layout::show(ui, &mut self.editor, &mut self.panels, notice);
        if let Some(action) = asked.action {
            self.perform(action);
        }
        if let Some(request) = asked.color {
            self.dialog = Some(self.color_dialog(request));
        }
        if let Some(dialog) = &mut self.dialog
            && let Some(answer) = dialogs::show(ui.ctx(), dialog)
        {
            self.dialog = None;
            self.answer(answer);
        }
    }
```

Supprimer de `app.rs` les constantes `TOOLS_WIDTH` et `GLYPHS_WIDTH`, les champs `surface` et `glyph_sheet`, et les imports devenus inutiles. `tools.rs` : remplacer `ui.horizontal_wrapped` par `ui.vertical` et le commentaire par `/// One column of tools; the current one is highlighted. Returns the clicked tool's action.`. `glyphs.rs` : `const TILE: f32 = 30.0;`. `main.rs` : `.with_min_inner_size(asciitect_app::layout::MIN_WINDOW)`. `lib.rs` : `pub mod layout;`. `tests/common/mod.rs` : extraire `window_sized`.

Si le test de largeur minimale échoue à cause des marges des panneaux, ajuster `MIN_WINDOW[0]` (pas les largeurs de panneau) jusqu'à ce que le dessin garde 320 pt.

- [ ] **Step 4: lancer** `cargo test -p asciitect_app --locked` → tout passe ; adapter les tests existants qui accédaient à `app.surface` ou `app.glyph_sheet`.
- [ ] **Step 5: vérifier** `./verify.ps1` → `PASS`.
- [ ] **Step 6: commit** `feat(app): tools, colors, canvas, glyphs layout in its own module`.

---

### Task 5: Colonne couleurs — palette en tableau, case-pinceau, pastilles, échange

**Files:**
- Modify: `crates/asciitect_app/src/colors.rs` (réécriture), `glyphs.rs`, `icons.rs`, `shortcuts.rs`, `app.rs`, `layout.rs`, `tests/colors.rs`, `tests/commands.rs` si le nombre d'actions y est vérifié

**Interfaces:**
- Consumes: `Session::{brush_rgb, brush_entry, set_brush_color, clear_background, swap_brush_colors}`, `Well` (tâche 3) ; `layout::Panels` (tâche 4).
- Produces:
  - `colors.rs` : constantes de nom `WELL_GLYPH = "Glyph color"`, `WELL_BACKGROUND = "Background color"`, `NO_BACKGROUND = "No background"`, `BRUSH_PREVIEW = "Brush preview"` ; `#[derive(Default)] pub struct ColorPanel { pub active: Well }` ; `pub fn show(ui: &mut Ui, editor: &mut Editor, panel: &mut ColorPanel, sheet: &mut GlyphSheet) -> Option<ColorRequest>`.
  - `layout::Panels` gagne `pub colors: ColorPanel`.
  - `shortcuts::Action::SwapColors` : étiquette `"Swap colors"`, touche `X` seule ; `Action::ALL` passe à 26 entrées. `icons::Icon::Swap` (deux flèches opposées, au trait de 1,5 pt comme les autres) ; `Icon::ALL` passe à 19.
  - `glyphs.rs` : `pub fn paint_glyph(ui: &Ui, sheet: &mut GlyphSheet, font: &Font, id: GlyphId, rect: Rect, tint: Color32)` peint un glyphe centré dans `rect`, agrandi par pas entiers ; la planche l'utilise aussi avec `theme::TEXT`. L'atlas est désormais dessiné en blanc pur pour que `tint` donne la couleur exacte.

**Comportement (spec §4) :**
- De haut en bas : la palette, la case-pinceau avec le bouton d'échange à sa droite, la ligne « Glyph », la ligne « Background » avec le bloc « pas de fond » à droite.
- Palette : blocs jointifs de 18 pt (`item_spacing` nul) sur 8 colonnes, dans une `ScrollArea::vertical` de hauteur maximale 12 rangées (216 pt). Bloc de la couleur de glyphe : contour intérieur bleu de 2 pt ; bloc du fond : contour intérieur `theme::TEXT` de 2 pt. Les contours suivent `brush_entry` (pas de bloc cerné pour une couleur libre). Le bloc « + » reste en dernier et renvoie `ColorRequest::Add` (la tâche 6 le rebranche).
- Clic sur un bloc : `set_brush_color(panel.active, id)`. Clic droit : `set_brush_color(Well::Background, id)`. Double-clic : `ColorRequest::Edit(id)` (inchangé jusqu'à la tâche 6).
- Case-pinceau : carré de 48 pt nommé `BRUSH_PREVIEW`. Fond = `brush_rgb(Background)`, ou un damier 2 × 2 `theme::CARD` / `theme::CARD2` s'il n'y a pas de fond. Par-dessus, le glyphe du pinceau teinté par `brush_rgb(Glyph)` via `paint_glyph` ; rien si `brush.glyph` est `None`.
- Lignes « Glyph » et « Background » : un carré de 18 pt de la couleur (barré s'il n'y a pas de fond) suivi du mot ; toute la ligne est cliquable, nommée `WELL_GLYPH` / `WELL_BACKGROUND`, et rend ce puits actif. La ligne active a un contour bleu de 1 pt.
- Bloc `NO_BACKGROUND` : carré barré, `clear_background()`.
- `Action::SwapColors` : `session.swap_brush_colors()` dans `App::edit` ; bouton via `bars::action_button(ui, Icon::Swap, Action::SwapColors, false, true)`. `colors::show` ne peut pas appeler `App::perform` : il appelle directement `editor.session.swap_brush_colors()` quand le bouton est cliqué.

- [ ] **Step 1: écrire les tests qui échouent.** Dans `tests/colors.rs`, remplacer `palette_clicks_choose_the_ink_and_the_background` par :

```rust
fn click_label(window: &mut Window, label: &str) {
    window.get_by_label(label).click();
    window.run();
}

fn brush(window: &Window, well: Well) -> Option<ColorId> {
    window.state().editor.session.brush_entry(well)
}

#[test]
fn palette_clicks_color_the_active_well() {
    let mut window = window();
    press(&mut window, &swatch_name(ColorId(4)));
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(4)), "the glyph well starts active");
    click_label(&mut window, WELL_BACKGROUND);
    press(&mut window, &swatch_name(ColorId(12)));
    assert_eq!(brush(&window, Well::Background), Some(ColorId(12)));
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(4)));
    click_label(&mut window, WELL_GLYPH);
    right_click(&mut window, &swatch_name(ColorId(1)));
    assert_eq!(brush(&window, Well::Background), Some(ColorId(1)), "right-click is the background");
    click_label(&mut window, NO_BACKGROUND);
    assert_eq!(brush(&window, Well::Background), None);
}

#[test]
fn x_and_the_button_swap_the_colors() {
    let mut window = window();
    press(&mut window, &swatch_name(ColorId(4)));
    window.key_press(Key::X);
    window.run();
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(4)), "no background: nothing to swap");
    right_click(&mut window, &swatch_name(ColorId(1)));
    window.key_press(Key::X);
    window.run();
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(1)));
    assert_eq!(brush(&window, Well::Background), Some(ColorId(4)));
    press(&mut window, Action::SwapColors.label());
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(4)));
}

#[test]
fn x_is_a_letter_while_the_text_tool_types() {
    let mut window = window();
    right_click(&mut window, &swatch_name(ColorId(1)));
    let before = brush(&window, Well::Glyph);
    press(&mut window, Action::Text.label());
    click(&mut window, 2, 2);
    window.key_press(Key::X);
    send(&mut window, [Event::Text("x".into())]);
    assert_eq!(char_at(&window, 2, 2), Some('x'));
    assert_eq!(brush(&window, Well::Glyph), before, "typing does not swap");
}

#[test]
fn the_palette_is_a_table_of_eight_columns() {
    let window = window();
    let at = |id: u32| window.get_by_label(&swatch_name(ColorId(id))).rect();
    assert!((at(0).top() - at(7).top()).abs() < 0.5, "eight blocks share a row");
    assert!((at(0).left() - at(8).left()).abs() < 0.5, "the ninth starts the next row");
    assert!(at(8).top() > at(0).top());
    assert!((at(1).left() - at(0).right()).abs() < 0.5, "the blocks touch");
}

#[test]
fn a_long_palette_scrolls_and_keeps_the_wells_in_view() {
    let mut window = window();
    for value in 0..300u32 {
        let rgb = Rgb::new(1, (value >> 8) as u8, value as u8);
        window.state_mut().editor.session.add_color(rgb);
    }
    window.run();
    let well = window.get_by_label(WELL_GLYPH).rect();
    assert!(well.bottom() <= 820.0, "the wells stay on screen: {}", well.bottom());
    click_label(&mut window, WELL_BACKGROUND);
    assert_eq!(window.state().panels.colors.active, Well::Background);
}

#[test]
fn a_brush_without_a_glyph_still_shows_its_preview() {
    let mut window = window();
    press(&mut window, NO_GLYPH);
    right_click(&mut window, &swatch_name(ColorId(2)));
    assert!(window.query_by_label(BRUSH_PREVIEW).is_some());
}
```

Importer `Well`, `Action`, et les constantes de `colors`. Dans `the_glyph_sheet_puts_a_glyph_on_the_brush`, rien ne change. Dans `shortcuts.rs`, ajouter au test de la table : `assert_eq!(resolve(Key::X, Modifiers::NONE), Some(Action::SwapColors));` et `assert_eq!(resolve(Key::X, Modifiers::COMMAND), Some(Action::Cut));`.

- [ ] **Step 2: lancer** `cargo test -p asciitect_app --locked` → échec de compilation.

- [ ] **Step 3: implémenter** `Action::SwapColors` (table, étiquette, `App::edit`), `Icon::Swap`, `paint_glyph` et l'atlas blanc dans `glyphs.rs`, puis la nouvelle `colors::show` selon le comportement ci-dessus. `layout.rs` passe `&mut panels.colors` et `&mut panels.glyph_sheet` à `colors::show` (emprunts de champs distincts de `panels`). Supprimer le bouton « None » et les pastilles « Ink » / « Background » de l'ancienne version.

Squelette de `paint_glyph` :

```rust
/// Paints one glyph of `font` centered in `rect`, as large as whole screen pixels allow,
/// tinted with `tint`. Paints nothing when the font has no such glyph or no atlas.
pub fn paint_glyph(ui: &Ui, sheet: &mut GlyphSheet, font: &Font, id: GlyphId, rect: Rect, tint: Color32) {
    let Some(index) = font.glyphs().iter().position(|glyph| glyph.id() == id) else {
        return;
    };
    let Some(texture) = sheet.sync(ui.ctx(), font).map(|texture| texture.id()) else {
        return;
    };
    let (cell_w, cell_h) = (font.cell_w() as f32, font.cell_h() as f32);
    let ppp = ui.ctx().pixels_per_point();
    let fit = (rect.width().min(rect.height()) * ppp) / cell_w.max(cell_h);
    let scale = if fit >= 1.0 { fit.floor() } else { fit };
    let rows = (font.glyphs().len() as u32).div_ceil(ATLAS_COLUMNS).max(1);
    let (column, row) = (index as u32 % ATLAS_COLUMNS, index as u32 / ATLAS_COLUMNS);
    let uv = Rect::from_min_size(
        pos2(column as f32 / ATLAS_COLUMNS as f32, row as f32 / rows as f32),
        vec2(1.0 / ATLAS_COLUMNS as f32, 1.0 / rows as f32),
    );
    let size = vec2(cell_w * scale, cell_h * scale) / ppp;
    ui.painter()
        .image(texture, Rect::from_center_size(rect.center(), size), uv, tint);
}
```

La planche garde sa marge : elle appelle `paint_glyph` avec `rect.shrink(3.0)`.

- [ ] **Step 4: lancer** `cargo test -p asciitect_app --locked` → tout passe.
- [ ] **Step 5: vérifier** `./verify.ps1` → `PASS`.
- [ ] **Step 6: commit** `feat(app): palette table, brush preview, named wells and color swap`.

---

### Task 6: Sélecteur toujours visible, couleur libre, mode modification

**Files:**
- Modify: `crates/asciitect_app/src/colors.rs`, `dialogs.rs`, `app.rs`, `layout.rs`, `tests/colors.rs`

**Interfaces:**
- Consumes: `Session::{set_free_color, add_color, begin_palette_edit, preview_palette_edit, finish_palette_edit, cancel_palette_edit, palette_edit}` (tâche 3) ; `ColorPanel`, `colors::show` (tâche 5).
- Produces:
  - `ColorPanel` gagne `pub color: Color32`, `pub hex: String`, `pub hex_error: bool`, et un champ privé `synced: Option<Rgb>`.
  - `colors.rs` : `pub fn parse_hex(text: &str) -> Option<Rgb>` (espaces autour ignorés, un `#` initial accepté, six chiffres hexadécimaux, casse indifférente) ; constantes `HEX_FIELD = "Hex"`, `ADD_COLOR = "Add color"`, `EDIT_DONE = "Done"`, `EDIT_CANCEL = "Cancel"`, `EDIT_BANNER = "Editing swatch — every cell using it changes"`.
  - `colors::show` ne renvoie plus rien ; `ColorRequest`, `Dialog::Color`, `Answer::Color`, `dialogs::color_dialog`, `App::color_dialog` et `layout::Asked::color` sont supprimés.
  - `App::save` et `App::export` appellent `self.editor.session.finish_palette_edit()` en première ligne.

**Comportement (spec §4) :**
- Sous les pastilles : `color_picker::color_picker_color32(ui, &mut panel.color, color_picker::Alpha::Opaque)` avec `ui.spacing_mut().slider_width` réglé sur la largeur disponible, puis la ligne « Hex » (champ nommé `HEX_FIELD` par `labelled_by`, texte en `theme::RED` quand `hex_error`).
- Synchronisation, à chaque image avant de dessiner le sélecteur : `shown` = couleur du bloc en modification, sinon `brush_rgb(panel.active)`. Si `shown` est `Some` et différent de `panel.synced`, le sélecteur et le champ hex prennent cette couleur, `hex_error` retombe à `false`, `synced = shown`.
- Une couleur choisie (sélecteur changé, ou hex devenu valide) : `synced = Some(rgb)` ; en mode modification `preview_palette_edit(rgb)`, sinon `set_free_color(panel.active, rgb)`. Un hex invalide met `hex_error = true` et ne change rien d'autre.
- Bloc « + » (nommé `ADD_COLOR`) : `let id = session.add_color(rgb du sélecteur); session.set_brush_color(panel.active, id);`.
- Double-clic sur un bloc : `begin_palette_edit(id)`. Tant que `palette_edit()` est `Some` : bandeau `EDIT_BANNER` en `theme::AMBER` (texte à la ligne), boutons `EDIT_DONE` (`finish_palette_edit`) et `EDIT_CANCEL` (`cancel_palette_edit`) ; Échap annule aussi (`ui.input(|i| i.key_pressed(Key::Escape))`, lu dans `colors::show`). Un clic sur un autre bloc appelle `finish_palette_edit()` puis agit comme un clic normal.

- [ ] **Step 1: écrire les tests qui échouent.** Dans `tests/colors.rs`, supprimer `editing_a_palette_color_recolors_the_drawing_in_one_undo_step`, `a_new_color_joins_the_palette_and_becomes_the_ink`, `cancel_leaves_the_palette_alone_and_keys_wait_for_the_dialog` et `choose_hex`, puis ajouter :

```rust
/// Replaces the text of the hex field.
fn type_hex(window: &mut Window, hex: &str) {
    window.get_by_role(Role::TextInput).click();
    window.run();
    window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::A);
    send(window, [Event::Text(hex.into())]);
}

fn shown(window: &Window, well: Well) -> Option<Rgb> {
    window.state().editor.session.brush_rgb(well)
}

fn palette_len(window: &Window) -> usize {
    window.state().editor.session.doc().palette.len()
}

#[test]
fn the_picker_follows_the_active_well() {
    let mut window = window();
    assert_eq!(window.state().panels.colors.hex, "ffffff");
    right_click(&mut window, &swatch_name(ColorId(11)));
    click_label(&mut window, WELL_BACKGROUND);
    assert_eq!(window.state().panels.colors.hex, color(&window, 11).to_hex());
}

#[test]
fn a_picked_color_is_free_until_the_first_stroke() {
    let mut window = window();
    let before = palette_len(&window);
    type_hex(&mut window, "123456");
    assert_eq!(shown(&window, Well::Glyph), Some(Rgb::new(0x12, 0x34, 0x56)));
    assert_eq!(palette_len(&window), before, "trying a color does not grow the palette");
    click(&mut window, 2, 2);
    assert_eq!(palette_len(&window), before + 1);
    assert_eq!(color(&window, before as u32), Rgb::new(0x12, 0x34, 0x56));
}

#[test]
fn the_hex_field_takes_pasted_codes_and_flags_the_rest() {
    let mut window = window();
    for good in ["#ABCDEF", "  abcdef  "] {
        type_hex(&mut window, good);
        assert_eq!(shown(&window, Well::Glyph), Some(Rgb::new(0xab, 0xcd, 0xef)), "{good}");
        assert!(!window.state().panels.colors.hex_error);
        type_hex(&mut window, "000001");
    }
    for bad in ["abc", "12345g", "##abcdef"] {
        type_hex(&mut window, bad);
        assert!(window.state().panels.colors.hex_error, "{bad}");
        assert_eq!(shown(&window, Well::Glyph), Some(Rgb::new(0, 0, 1)), "{bad}");
    }
}

#[test]
fn plus_adds_the_picker_color_at_once() {
    let mut window = window();
    let before = palette_len(&window);
    type_hex(&mut window, "123456");
    click_label(&mut window, ADD_COLOR);
    assert_eq!(palette_len(&window), before + 1);
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(before as u32)));
}

#[test]
fn editing_a_swatch_recolors_live_and_is_one_undo_step() {
    let mut window = window();
    let white = brush(&window, Well::Glyph).unwrap();
    click(&mut window, 2, 2);
    double_click(&mut window, &swatch_name(white));
    assert_eq!(window.state().editor.session.palette_edit(), Some(white));
    assert!(window.query_by_label_contains("Editing swatch").is_some());
    type_hex(&mut window, "ff0000");
    assert_eq!(color(&window, white.0), Rgb::new(255, 0, 0), "live, before Done");
    press(&mut window, EDIT_DONE);
    assert_eq!(window.state().editor.session.palette_edit(), None);
    window.state_mut().editor.session.undo();
    assert_eq!(color(&window, white.0), Rgb::new(255, 255, 255));
    assert_eq!(painted(&window), 1, "the cell stays, only its color changed");
    window.state_mut().editor.session.undo();
    assert_eq!(painted(&window), 0);
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn done_without_a_change_cancel_and_escape_leave_no_undo_step() {
    let mut window = window();
    let white = brush(&window, Well::Glyph).unwrap();
    double_click(&mut window, &swatch_name(white));
    press(&mut window, EDIT_DONE);
    assert!(!window.state().editor.session.can_undo());
    double_click(&mut window, &swatch_name(white));
    type_hex(&mut window, "ff0000");
    press(&mut window, EDIT_CANCEL);
    assert_eq!(color(&window, white.0), Rgb::new(255, 255, 255));
    double_click(&mut window, &swatch_name(white));
    type_hex(&mut window, "00ff00");
    // The first Escape leaves the hex field, the second one cancels the edit.
    window.key_press(Key::Escape);
    window.run();
    window.key_press(Key::Escape);
    window.run();
    assert_eq!(window.state().editor.session.palette_edit(), None);
    assert_eq!(color(&window, white.0), Rgb::new(255, 255, 255));
    assert!(!window.state().editor.session.can_undo());
}

#[test]
fn clicking_another_swatch_keeps_the_edit_then_acts_as_a_click() {
    let mut window = window();
    let white = brush(&window, Well::Glyph).unwrap();
    double_click(&mut window, &swatch_name(white));
    type_hex(&mut window, "ff0000");
    press(&mut window, &swatch_name(ColorId(4)));
    assert_eq!(window.state().editor.session.palette_edit(), None);
    assert_eq!(color(&window, white.0), Rgb::new(255, 0, 0));
    assert_eq!(brush(&window, Well::Glyph), Some(ColorId(4)));
}
```

Si la première pression d'Échap suffit déjà à annuler (le champ hex n'ayant pas gardé le focus), garder les deux pressions : la seconde ne fait alors rien et le test reste vrai. Ajouter aussi dans `colors.rs` un test unitaire de `parse_hex` : `"#ABCDEF"`, `" abcdef "` → `Some` ; `"abc"`, `"##abcdef"`, `"12345g"`, `""` → `None`.

- [ ] **Step 2: lancer** `cargo test -p asciitect_app --locked` → échec de compilation.
- [ ] **Step 3: implémenter** selon le comportement ci-dessus ; supprimer la fenêtre modale de couleur et tout ce qui ne servait qu'à elle (`to_rgb` de `dialogs.rs` déménage dans `colors.rs`).
- [ ] **Step 4: lancer** `cargo test -p asciitect_app --locked` → tout passe.
- [ ] **Step 5: vérifier** `./verify.ps1` → `PASS`.
- [ ] **Step 6: commit** `feat(app): always-visible color picker, free colors and in-place swatch editing`.

---

### Task 7: Volet de taille

**Files:**
- Create: `crates/asciitect_app/src/resize.rs`, `crates/asciitect_app/tests/resize.rs`
- Modify: `crates/asciitect_app/src/bars.rs`, `editor.rs`, `canvas.rs` (fonction `paint`), `layout.rs`, `app.rs`, `lib.rs`

**Interfaces:**
- Consumes: `Session::resize_canvas`, `Anchor`, `Align` (tâche 2) ; `layout::Panels`, `layout::Asked` (tâche 4).
- Produces:
  - `editor.rs` : `pub struct ResizePreview { pub cols: u32, pub rows: u32, pub anchor: Anchor }` (`Clone, Copy, Debug, PartialEq, Eq`) ; champ `pub resize_preview: Option<ResizePreview>` ; champ privé `cropped_at: Option<u64>` ; `pub fn resize(&mut self, cols: u32, rows: u32, anchor: Anchor) -> Result<(), DocError>` (appelle `resize_canvas`, mémorise la révision si du contenu a été coupé) ; `pub fn crop_notice(&self) -> bool` (vrai tant que la révision n'a pas bougé depuis ce rognage).
  - `resize.rs` : `pub fn size_label(cols: u32, rows: u32) -> String` (`"80 × 25"`), `pub const APPLY: &str = "Apply"`, `pub fn anchor_name(anchor: Anchor) -> &'static str` (`"Anchor top left"`, `"Anchor top"`, `"Anchor top right"`, `"Anchor left"`, `"Anchor center"`, `"Anchor right"`, `"Anchor bottom left"`, `"Anchor bottom"`, `"Anchor bottom right"`), `#[derive(Default)] pub struct ResizePanel { pub open: bool, pub cols: u32, pub rows: u32, pub anchor: Anchor }`, `pub fn size_button(ui: &mut Ui, editor: &mut Editor, panel: &mut ResizePanel)`.
  - `layout::Panels` gagne `pub resize: ResizePanel` ; `bars::top` reçoit `&mut Editor` et `&mut ResizePanel`.

**Comportement (spec §5) :**
- `bars::top` : après le nom du document, `resize::size_button`. C'est un bouton dont le texte est `size_label(cols, rows)`, infobulle « Canvas size ».
- Un clic bascule `panel.open` ; à l'ouverture, `cols` et `rows` prennent la taille courante et `anchor` le centre. Le volet est un `egui::Popup` attaché au bouton (lire `egui-0.36.2/src/containers/popup.rs` pour l'API exacte ; fermeture au clic extérieur et à Échap, pas de fenêtre modale) : deux `DragValue` bornés `1..=MAX_CANVAS` nommés « Columns » et « Rows » (même fonction `number` que `dialogs.rs` : la rendre `pub(crate)`), une grille 3 × 3 de petits boutons nommés par `anchor_name` (l'ancre choisie est mise en évidence), un bouton `APPLY`.
- Tant que le volet est ouvert : `editor.resize_preview = Some(ResizePreview { cols, rows, anchor })` ; fermé : `None`.
- `APPLY` ou Entrée : `editor.resize(cols, rows, anchor)`, puis fermeture. Une erreur est impossible (champs bornés) : l'ignorer avec `.ok()`.
- `canvas::paint` : quand `editor.resize_preview` est `Some`, tracer en pointillé (`egui::Shape::dashed_line`, trait `theme::BLUE` de 1 pt, tirets de 4 pt) le rectangle `view::cells_rect(image, cols_actuels, rows_actuels, -dx, -dy, preview.cols, preview.rows)` où `(dx, dy) = preview.anchor.offsets(taille_actuelle, (preview.cols, preview.rows))`.
- `bars::status` : après la taille, si `editor.crop_notice()`, `ui.weak(format!("Cropped · {} restores", describe(binding de Action::Undo)))`.

- [ ] **Step 1: écrire les tests qui échouent** dans `crates/asciitect_app/tests/resize.rs` :

```rust
mod common;

use asciitect_app::App;
use asciitect_app::canvas::TOO_LARGE;
use asciitect_app::editor::Editor;
use asciitect_app::resize::{APPLY, anchor_name, size_label};
use asciitect_core::Anchor;
use common::*;
use eframe::egui::Key;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn size(window: &Window) -> (u32, u32) {
    let doc = window.state().editor.session.doc();
    (doc.cols(), doc.rows())
}

/// Opens the size panel and asks for `cols` by `rows`.
fn ask(window: &mut Window, cols: u32, rows: u32) {
    let (now_cols, now_rows) = size(window);
    press(window, &size_label(now_cols, now_rows));
    let panel = &mut window.state_mut().panels.resize;
    assert!(panel.open);
    panel.cols = cols;
    panel.rows = rows;
    window.run();
}

#[test]
fn the_size_button_opens_a_panel_that_resizes_in_one_undo_step() {
    let mut window = window();
    click(&mut window, 15, 7);
    ask(&mut window, 20, 10);
    let preview = window.state().editor.resize_preview.unwrap();
    assert_eq!((preview.cols, preview.rows, preview.anchor), (20, 10, Anchor::CENTER));
    press(&mut window, APPLY);
    assert_eq!(size(&window), (20, 10));
    assert!(!window.state().panels.resize.open);
    assert_eq!(window.state().editor.resize_preview, None);
    assert_eq!(painted(&window), 1);
    window.state_mut().editor.session.undo();
    assert_eq!(size(&window), (16, 8));
}

#[test]
fn the_anchor_buttons_choose_what_stays() {
    let mut window = window();
    click(&mut window, 0, 0);
    ask(&mut window, 4, 4);
    press(&mut window, anchor_name(Anchor::TOP_LEFT));
    press(&mut window, APPLY);
    assert_eq!(size(&window), (4, 4));
    assert_eq!(painted(&window), 1, "the top-left cell was kept");
}

#[test]
fn escape_closes_the_panel_without_resizing() {
    let mut window = window();
    ask(&mut window, 20, 10);
    window.key_press(Key::Escape);
    window.run();
    assert!(!window.state().panels.resize.open);
    assert_eq!(size(&window), (16, 8));
    assert_eq!(window.state().editor.resize_preview, None);
}

#[test]
fn cutting_content_says_so_until_the_next_edit() {
    let mut window = window();
    click(&mut window, 15, 7);
    ask(&mut window, 4, 4);
    press(&mut window, anchor_name(Anchor::TOP_LEFT));
    press(&mut window, APPLY);
    assert!(window.query_by_label_contains("Cropped").is_some());
    click(&mut window, 1, 1);
    assert!(window.query_by_label_contains("Cropped").is_none());
    let mut window = common::window();
    ask(&mut window, 20, 10);
    press(&mut window, APPLY);
    assert!(window.query_by_label_contains("Cropped").is_none(), "growing cuts nothing");
}

#[test]
fn a_canvas_too_large_to_display_can_still_be_shrunk() {
    let mut app = App::new();
    app.editor = Editor::blank(257, 1).unwrap();
    let mut window = window_of(app);
    assert!(window.query_by_label(TOO_LARGE).is_some());
    ask(&mut window, 100, 1);
    press(&mut window, APPLY);
    assert_eq!(size(&window), (100, 1));
    assert!(window.query_by_label("Canvas").is_some());
}
```

Et dans `editor.rs` (module `tests`) :

```rust
    #[test]
    fn the_crop_notice_lasts_until_the_next_edit() {
        let mut editor = Editor::blank(8, 4).unwrap();
        editor.session.pointer_down(7, 3);
        editor.session.pointer_up(7, 3);
        editor.resize(4, 4, Anchor::TOP_LEFT).unwrap();
        assert!(editor.crop_notice());
        editor.session.undo();
        assert!(!editor.crop_notice());
        editor.resize(12, 6, Anchor::TOP_LEFT).unwrap();
        assert!(!editor.crop_notice(), "growing cuts nothing");
        assert!(editor.resize(0, 6, Anchor::TOP_LEFT).is_err());
    }
```

- [ ] **Step 2: lancer** `cargo test -p asciitect_app --locked` → échec de compilation.
- [ ] **Step 3: implémenter** selon le comportement ci-dessus. `lib.rs` : `pub mod resize;`.
- [ ] **Step 4: lancer** `cargo test -p asciitect_app --locked` → tout passe.
- [ ] **Step 5: vérifier** `./verify.ps1` → `PASS`.
- [ ] **Step 6: commit** `feat(app): canvas size panel with anchor and live preview`.

---

### Task 8: Poignées de redimensionnement

**Files:**
- Modify: `crates/asciitect_app/src/resize.rs`, `canvas.rs`, `editor.rs`, `tests/resize.rs`

**Interfaces:**
- Consumes: `Editor::resize`, `Editor::resize_preview`, `ResizePreview` (tâche 7).
- Produces dans `resize.rs` :
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Handle { Left, Right, Top, Bottom, TopLeft, TopRight, BottomLeft, BottomRight }`, `Handle::ALL: [Handle; 8]`.
  - `Handle::name(self) -> &'static str` : `"Resize handle left"`, `"… right"`, `"… top"`, `"… bottom"`, `"… top left"`, `"… top right"`, `"… bottom left"`, `"… bottom right"`.
  - `Handle::anchor(self) -> Anchor` : le côté opposé reste fixe.
  - `Handle::dragged_size(self, size: (u32, u32), delta: (i32, i32)) -> (u32, u32)` : taille après un déplacement de `delta` cases, bornée à `1..=MAX_CANVAS`.
  - `pub fn handles(ui: &Ui, editor: &mut Editor, area: Rect, image: Rect)`, appelée par `canvas::show` après `gestures`.
  - `editor.rs` : `pub struct HandleDrag { pub handle: Handle, pub start: Pos2, pub cancelled: bool }`, champ `pub handle_drag: Option<HandleDrag>`.

**Comportement (spec §5) :**
- Chaque poignée est un carré de 10 pt dont le centre est à 9 pt **à l'extérieur** du rectangle `image` (milieux des bords et coins) : elle ne recouvre aucune case. Une poignée dont le centre sort de `area` n'est ni dessinée ni interactive.
- `ui.interact(rect, ui.id().with(handle.name()), Sense::drag())` plus `widget_info` nommé ; ces zones sont déclarées après la zone du dessin, donc prioritaires. Dessin avec `ui.painter_at(area)` : fond `theme::CARD2`, contour `theme::LINE`, contour `theme::BLUE` au survol ou pendant le geste. Curseurs : `ResizeHorizontal`, `ResizeVertical`, `ResizeNwSe` (haut-gauche, bas-droite), `ResizeNeSw`.
- Début du geste : `editor.handle_drag = Some(HandleDrag { handle, start: position du pointeur, cancelled: false })`.
- Pendant le geste : `delta = ((pos - start) / taille d'une case en points).round()` par axe (taille d'une case = `image.width() / cols`, `image.height() / rows`) ; `size = handle.dragged_size(taille actuelle, delta)` ; `editor.resize_preview = Some(ResizePreview { cols, rows, anchor: handle.anchor() })` ; la taille `size_label(cols, rows)` est écrite près du pointeur (`painter.text`, `theme::TEXT`, décalage de 14 pt). Échap : `cancelled = true` et `resize_preview = None` jusqu'à la fin du geste.
- Fin du geste : si non annulé et si la taille change, `editor.resize(cols, rows, handle.anchor()).ok()`. Dans tous les cas `handle_drag = None` et `resize_preview = None`.
- Le volet (tâche 7) ne doit pas écraser l'aperçu d'un geste : il n'écrit `resize_preview` que s'il est ouvert, et ne le remet à `None` que si `handle_drag` est `None`.

- [ ] **Step 1: écrire les tests qui échouent.** Dans `resize.rs` (module `tests`) :

```rust
    #[test]
    fn a_handle_moves_its_own_side_and_keeps_the_opposite_one() {
        let size = (10, 6);
        assert_eq!(Handle::Right.dragged_size(size, (3, 9)), (13, 6));
        assert_eq!(Handle::Left.dragged_size(size, (-3, 9)), (13, 6));
        assert_eq!(Handle::Left.dragged_size(size, (4, 0)), (6, 6));
        assert_eq!(Handle::Bottom.dragged_size(size, (9, -2)), (10, 4));
        assert_eq!(Handle::Top.dragged_size(size, (9, -2)), (10, 8));
        assert_eq!(Handle::TopLeft.dragged_size(size, (-1, -1)), (11, 7));
        assert_eq!(Handle::BottomRight.dragged_size(size, (2, 3)), (12, 9));
        let stays = |handle: Handle| (handle.anchor().h, handle.anchor().v);
        assert_eq!(stays(Handle::Right).0, Align::Start);
        assert_eq!(stays(Handle::Left).0, Align::End);
        assert_eq!(stays(Handle::Bottom).1, Align::Start);
        assert_eq!(stays(Handle::Top).1, Align::End);
        assert_eq!(stays(Handle::TopLeft), (Align::End, Align::End));
        assert_eq!(stays(Handle::BottomRight), (Align::Start, Align::Start));
        assert_eq!(stays(Handle::TopRight), (Align::Start, Align::End));
        assert_eq!(stays(Handle::BottomLeft), (Align::End, Align::Start));
    }

    #[test]
    fn a_dragged_size_stays_within_the_limits() {
        assert_eq!(Handle::Left.dragged_size((4, 3), (100, 0)), (1, 3));
        assert_eq!(Handle::Top.dragged_size((4, 3), (0, i32::MAX)), (4, 1));
        assert_eq!(Handle::Right.dragged_size((1000, 3), (5000, 0)), (MAX_CANVAS, 3));
        assert_eq!(
            Handle::BottomRight.dragged_size((4, 3), (i32::MAX, i32::MAX)),
            (MAX_CANVAS, MAX_CANVAS)
        );
        assert_eq!(Handle::Right.dragged_size((4, 3), (i32::MIN, 0)), (1, 3));
    }
```

Dans `tests/resize.rs` :

```rust
use asciitect_app::resize::Handle;
use eframe::egui::{Event, PointerButton, Pos2, vec2};

/// Width and height of one cell on screen, in points.
fn cell_size(window: &Window) -> eframe::egui::Vec2 {
    cell_center(window, 1, 1) - cell_center(window, 0, 0)
}

fn handle_center(window: &Window, handle: Handle) -> Pos2 {
    window.get_by_label(handle.name()).rect().center()
}

/// The usual window at a small zoom, so the handles stay in view while the canvas grows.
fn roomy() -> Window {
    let mut window = window();
    window.state_mut().editor.view.zoom = 2;
    window.run();
    window
}

#[test]
fn dragging_a_handle_resizes_from_that_side() {
    let mut window = roomy();
    click(&mut window, 0, 0);
    let cell = cell_size(&window);
    let from = handle_center(&window, Handle::Right);
    drag_points(&mut window, &[from, from + vec2(cell.x * 3.0, 0.0)]);
    assert_eq!(size(&window), (19, 8));
    assert_eq!(char_at(&window, 0, 0), Some('#'), "growing on the right moves nothing");

    let cell = cell_size(&window);
    let from = handle_center(&window, Handle::Left);
    drag_points(&mut window, &[from, from - vec2(cell.x * 2.0, 0.0)]);
    assert_eq!(size(&window), (21, 8));
    assert_eq!(char_at(&window, 2, 0), Some('#'), "growing on the left pushes the drawing right");

    window.state_mut().editor.session.undo();
    assert_eq!(size(&window), (19, 8), "one undo step per gesture");
    assert_eq!(window.state().editor.resize_preview, None);
}

#[test]
fn the_handles_sit_outside_the_drawing() {
    let window = roomy();
    let first = cell_center(&window, 0, 0);
    let last = cell_center(&window, 15, 7);
    let cell = cell_size(&window);
    let image = eframe::egui::Rect::from_min_max(first - cell / 2.0, last + cell / 2.0);
    for handle in Handle::ALL {
        let rect = window.get_by_label(handle.name()).rect();
        assert!(!image.intersects(rect), "{handle:?} covers a cell");
    }
}

#[test]
fn escape_during_a_handle_drag_cancels_it() {
    let mut window = roomy();
    let cell = cell_size(&window);
    let from = handle_center(&window, Handle::Bottom);
    let to = from + vec2(0.0, cell.y * 4.0);
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    let preview = window.state().editor.resize_preview.unwrap();
    assert_eq!((preview.cols, preview.rows), (16, 12));
    window.key_press(Key::Escape);
    window.run();
    assert_eq!(window.state().editor.resize_preview, None);
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_eq!(size(&window), (16, 8));
    assert!(!window.state().editor.session.can_undo());
}
```

- [ ] **Step 2: lancer** `cargo test -p asciitect_app --locked` → échec de compilation.

- [ ] **Step 3: implémenter.** Calcul borné :

```rust
    /// The canvas size once this handle moved by `delta` cells, kept within the limits.
    pub fn dragged_size(self, size: (u32, u32), delta: (i32, i32)) -> (u32, u32) {
        let (h, v) = self.pull();
        let side = |size: u32, pull: i64, delta: i32| {
            (i64::from(size) + pull * i64::from(delta)).clamp(1, i64::from(MAX_CANVAS)) as u32
        };
        (side(size.0, h, delta.0), side(size.1, v, delta.1))
    }

    /// How a move to the right, then downward, changes the width and the height:
    /// 1 grows, -1 shrinks, 0 leaves that side alone.
    fn pull(self) -> (i64, i64) {
        match self {
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
            Self::Top => (0, -1),
            Self::Bottom => (0, 1),
            Self::TopLeft => (-1, -1),
            Self::TopRight => (1, -1),
            Self::BottomLeft => (-1, 1),
            Self::BottomRight => (1, 1),
        }
    }
```

`anchor()` se déduit de `pull()` : un côté tiré vers la gauche ou le haut (`-1`) garde `Align::End`, sinon `Align::Start`. Puis `handles` selon le comportement ci-dessus, et l'appel depuis `canvas::show` (après `gestures`, avant `paint`, pour que l'aperçu soit peint dans la même image ; la taille près du pointeur est peinte par `handles`).

- [ ] **Step 4: lancer** `cargo test -p asciitect_app --locked` → tout passe.
- [ ] **Step 5: vérifier** `./verify.ps1` → `PASS`.
- [ ] **Step 6: commit** `feat(app): resize handles around the canvas`.

---

### Task 9: Icône de l'application

**Files:**
- Create: `crates/asciitect_app/src/icon.rs`, `crates/asciitect_app/examples/gen_icon.rs`, `crates/asciitect_app/assets/asciitect.ico`, `crates/asciitect_app/build.rs`
- Modify: `crates/asciitect_app/Cargo.toml`, `crates/asciitect_app/src/lib.rs`, `main.rs`, `Cargo.lock`, `.gitattributes`

**Interfaces:**
- Produces dans `icon.rs` : `pub const SIZES: [u32; 5] = [16, 24, 32, 48, 256]`, `pub fn rgba(size: u32) -> Vec<u8>` (RGBA non prémultiplié, `size * size * 4` octets), `pub fn ico() -> Vec<u8>` (fichier `.ico` complet).

**Motif (spec §6) :** carré de 16 × 16 unités aux coins arrondis ; fond `#0d1117`, liseré `#283039` d'une unité, lettre `#e6edf3`, barre `#58a6ff` ; le A de 10 × 10 commence à l'unité (3, 3).

- [ ] **Step 1: écrire les tests qui échouent** en bas de `icon.rs` :

```rust
#[cfg(test)]
mod tests {
    use super::*;

    /// The color at the center of a unit of the 16 x 16 design, at any size.
    fn unit(pixels: &[u8], size: u32, x: u32, y: u32) -> [u8; 4] {
        let at = |v: u32| (v * size + size / 2) / 16;
        let index = ((at(y) * size + at(x)) * 4) as usize;
        pixels[index..index + 4].try_into().unwrap()
    }

    #[test]
    fn the_design_reads_the_same_at_every_size() {
        for size in SIZES {
            let pixels = rgba(size);
            assert_eq!(pixels.len(), (size * size * 4) as usize);
            assert_eq!(pixels[3], 0, "the corner is transparent at {size}");
            assert_eq!(unit(&pixels, size, 7, 3), [0xe6, 0xed, 0xf3, 255], "top of the A at {size}");
            assert_eq!(unit(&pixels, size, 4, 8), [0x58, 0xa6, 0xff, 255], "bar of the A at {size}");
            assert_eq!(unit(&pixels, size, 8, 7), [0x0d, 0x11, 0x17, 255], "inside the A at {size}");
            assert_eq!(unit(&pixels, size, 8, 0), [0x28, 0x30, 0x39, 255], "border at {size}");
            assert_eq!(unit(&pixels, size, 8, 14), [0x0d, 0x11, 0x17, 255], "under the A at {size}");
        }
    }

    #[test]
    fn the_ico_lists_every_size() {
        let bytes = ico();
        assert_eq!(&bytes[..6], &[0, 0, 1, 0, 5, 0]);
        let widths: Vec<u8> = (0..5).map(|i| bytes[6 + i * 16]).collect();
        assert_eq!(widths, vec![16, 24, 32, 48, 0], "0 stands for 256");
        for entry in 0..5 {
            let at = 6 + entry * 16;
            let len = u32::from_le_bytes(bytes[at + 8..at + 12].try_into().unwrap()) as usize;
            let offset = u32::from_le_bytes(bytes[at + 12..at + 16].try_into().unwrap()) as usize;
            assert!(offset + len <= bytes.len(), "entry {entry} fits the file");
        }
    }

    #[test]
    fn the_versioned_icon_is_the_generated_one() {
        let versioned: &[u8] = include_bytes!("../assets/asciitect.ico");
        assert!(
            versioned == ico().as_slice(),
            "assets/asciitect.ico is stale: run `cargo run -p asciitect_app --example gen_icon`"
        );
    }
}
```

- [ ] **Step 2: implémenter `icon.rs`.**

```rust
//! The application icon: an A made of blocks, described once and drawn at any size.

use asciitect_render::Image;

/// The sizes a Windows icon file carries, in pixels.
pub const SIZES: [u32; 5] = [16, 24, 32, 48, 256];

/// The letter on a 10 x 10 grid: `X` is the letter, `B` its bar.
const LETTER: [&[u8; 10]; 10] = [
    b"...XXXX...",
    b"..XXXXXX..",
    b".XXX..XXX.",
    b".XX....XX.",
    b".XX....XX.",
    b".BBBBBBBB.",
    b".BBBBBBBB.",
    b".XX....XX.",
    b".XX....XX.",
    b".XX....XX.",
];

/// The design is 16 units wide; the letter starts 3 units from the top-left corner.
const UNITS: f64 = 16.0;
const LETTER_AT: f64 = 3.0;
const CORNER: f64 = 3.0;

const BACKGROUND: [u8; 4] = [0x0d, 0x11, 0x17, 255];
const BORDER: [u8; 4] = [0x28, 0x30, 0x39, 255];
const TEXT: [u8; 4] = [0xe6, 0xed, 0xf3, 255];
const BAR: [u8; 4] = [0x58, 0xa6, 0xff, 255];
const CLEAR: [u8; 4] = [0, 0, 0, 0];

/// Whether (`u`, `v`) is inside the square inset by `inset` units, its corners rounded
/// with `radius`.
fn inside(u: f64, v: f64, inset: f64, radius: f64) -> bool {
    let (low, high) = (inset, UNITS - inset);
    if u < low || u > high || v < low || v > high {
        return false;
    }
    // Distance to the nearest corner center, only where a corner is cut.
    let du = (low + radius - u).max(u - (high - radius)).max(0.0);
    let dv = (low + radius - v).max(v - (high - radius)).max(0.0);
    du * du + dv * dv <= radius * radius
}

fn color_at(u: f64, v: f64) -> [u8; 4] {
    if !inside(u, v, 0.0, CORNER) {
        return CLEAR;
    }
    if !inside(u, v, 1.0, CORNER - 1.0) {
        return BORDER;
    }
    let (column, row) = ((u - LETTER_AT).floor(), (v - LETTER_AT).floor());
    if (0.0..10.0).contains(&column) && (0.0..10.0).contains(&row) {
        match LETTER[row as usize][column as usize] {
            b'X' => return TEXT,
            b'B' => return BAR,
            _ => {}
        }
    }
    BACKGROUND
}

/// The icon as `size` x `size` RGBA pixels: each pixel takes the color under its center,
/// so the blocks stay sharp at every size.
pub fn rgba(size: u32) -> Vec<u8> {
    let mut pixels = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let unit = |p: u32| (f64::from(p) + 0.5) * UNITS / f64::from(size);
            pixels.extend_from_slice(&color_at(unit(x), unit(y)));
        }
    }
    pixels
}
```

Puis `ico()` : en-tête de 6 octets (`0,0, 1,0, nombre,0`), une entrée de 16 octets par taille (largeur, hauteur — `0` pour 256 —, `0`, `0`, plans `1,0`, bits `32,0`, longueur `u32` LE, décalage `u32` LE), puis les images. Tailles inférieures à 256 : image DIB — `BITMAPINFOHEADER` de 40 octets (`biSize = 40`, largeur, **hauteur doublée**, plans `1`, `32` bits, compression `0`, le reste à zéro), pixels **BGRA de bas en haut**, puis masque AND tout à zéro (une ligne = `size.div_ceil(32) * 4` octets, `size` lignes). Taille 256 : PNG par `asciitect_io::encode_png(&Image { width: 256, height: 256, rgba: rgba(256) })` ; l'encodage en mémoire ne peut pas échouer : `.expect("a 256 pixel icon encodes")`. Vérifier les champs exacts de `Image` dans `crates/asciitect_render/src/lib.rs:13`.

`lib.rs` : `pub mod icon;`.

- [ ] **Step 3: générer le fichier.** `crates/asciitect_app/examples/gen_icon.rs` :

```rust
//! Writes the application icon. Run after changing `icon.rs`:
//! `cargo run -p asciitect_app --example gen_icon`

fn main() -> std::io::Result<()> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/asciitect.ico");
    std::fs::write(path, asciitect_app::icon::ico())
}
```

Le test `the_versioned_icon_is_the_generated_one` a besoin que le fichier existe pour compiler : créer d'abord un fichier vide `assets/asciitect.ico`, lancer l'exemple, puis les tests. Ajouter `*.ico binary` à `.gitattributes` (suivre la ligne existante pour `*.png`).

- [ ] **Step 4: lancer** `cargo test -p asciitect_app --lib icon --locked` → les trois tests passent.

- [ ] **Step 5: brancher l'icône.** `main.rs` :

```rust
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Asciitect")
            .with_icon(std::sync::Arc::new(eframe::egui::IconData {
                rgba: asciitect_app::icon::rgba(256),
                width: 256,
                height: 256,
            }))
```

`Cargo.toml` de l'appli :

```toml
[build-dependencies]
winresource = "0.1"
```

`build.rs` :

```rust
//! Embeds the application icon in the Windows executable.

fn main() {
    println!("cargo:rerun-if-changed=assets/asciitect.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/asciitect.ico")
            .compile()
            .expect("the icon is embedded in the executable");
    }
}
```

Régénérer `Cargo.lock` une fois : `cargo build -p asciitect_app` (sans `--locked`).

- [ ] **Step 6: vérifier** `./verify.ps1` → `PASS` (la cible wasm doit toujours compiler : le script de compilation n'y embarque rien). Vérifier que l'exécutable porte l'icône : `cargo build -p asciitect_app --locked` puis, en PowerShell, `Add-Type -AssemblyName System.Drawing; [System.Drawing.Icon]::ExtractAssociatedIcon((Resolve-Path target/debug/asciitect.exe)).Size` doit afficher `32, 32` sans erreur.

- [ ] **Step 7: commit** `feat(app): application icon for the window and the executable`.
