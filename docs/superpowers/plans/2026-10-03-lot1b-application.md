# Lot 1b — L'application : plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Livrer l'éditeur Asciitect pour le bureau : on dessine une image fixe en couleurs avec la police intégrée, on l'enregistre, on la rouvre, on l'exporte en PNG, et un arrêt brutal ne perd pas le travail.

**Architecture:** Une cinquième crate, `asciitect_app`, affiche une `Session` du socle et lui transmet des gestes ; elle ne porte aucune règle de dessin. Deux tâches de socle ouvrent le plan : la `Session` dit quelle zone redessiner et quel contour de sélection tracer, et le rendu sait produire une seule région. L'application ne renvoie ainsi à la carte graphique que les pixels qu'un geste a changés. Toute l'interface est dessinée par `App::show(ui)`, que les tests pilotent sans fenêtre ni carte graphique grâce à `egui_kittest`.

**Tech Stack:** Rust 1.98, édition 2024. `eframe`/`egui` 0.36.2 (rendu OpenGL `glow`), `rfd` 0.17.2 pour les fenêtres de fichiers du bureau. Tests d'interface : `egui_kittest` 0.36.2.

**Spec:** `docs/superpowers/specs/2026-10-02-asciitect-design.md`. Suites du lot 1a : `docs/superpowers/plans/2026-10-03-lot1a-suites.md`.

**Vérification préalable.** Le code de ce plan a été exécuté tâche par tâche dans une copie du dépôt avant d'être écrit : chaque tâche y passe `verify.ps1` (lint sans avertissement, tous les tests, compilation web), et l'application a été lancée et tient ouverte. Un prototype jetable a d'abord établi les API d'egui 0.36.2 et confirmé le point ouvert de la spec (section 9) : l'outil de test d'egui pilote bien les enchaînements de gestes sur le canevas.

## Global Constraints

- Rust 1.98, `edition = "2024"`, `resolver = "3"`, `rust-version = "1.98"` (ajouté par la tâche 3).
- `asciitect_core` n'a aucune dépendance, ne lit ni n'écrit de fichier, ne connaît pas egui.
- Aucune règle métier hors de `asciitect_core` : `asciitect_app` traduit des gestes en appels à la `Session` et affiche.
- Dépendances de production autorisées : `png = "0.18.1"` (lot 1a) ; `eframe = "0.36.2"` sans ses options par défaut, avec `default_fonts` et `glow`, plus `x11` et `wayland` sous Linux ; `rfd = "0.17.2"` hors cible web. Toute autre dépendance de production se demande à Mickaël.
- Dépendances de test seulement : `egui_kittest = "0.36.2"`, `tempfile = "3"`, `png = "0.18.1"` (pour relire un export).
- `cargo` se lance depuis PowerShell, jamais depuis Git Bash (son `link.exe` masque celui de MSVC). Chaque commande commence par `. .\scripts\toolchain.ps1;`.
- Les fichiers `.ps1` sont en ASCII pur.
- Fichiers `.asciitect` et `.asciifont` : UTF-8 sans BOM à l'écriture, fins de ligne LF.
- Code et commentaires en anglais ; documentation en français ; **interface en anglais**.
- Identité Sortypix : thème sombre recopié de Sortypix (`#0d1117`, `#161b22`, `#1c232c`, `#283039`, texte `#e6edf3`, texte discret `#8b98a5`, accent `#58a6ff`) ; vert et rouge réservés au sens ; icônes monochromes dessinées par code au trait de 1,5 point, accent au survol et à la sélection.
- Une infobulle « action · raccourci » par bouton ; raccourcis définis dans une seule table ; aucun message en cas de succès ; aucun accès réseau.
- Limites : canevas de 1 à 1024 cellules par côté, cellule de 1 à 64 pixels par côté, image rendue de 67 108 864 pixels au plus.
- `asciitect_core`, `asciitect_render`, `asciitect_io` et `asciitect_app` compilent pour `wasm32-unknown-unknown`. Les fichiers, la récupération et le point d'entrée web attendent le lot 5 ; le code propre au bureau est derrière `#[cfg(not(target_arch = "wasm32"))]`.
- Le rendu est déterministe : une même entrée donne la même image, au pixel près.
- Les messages de commit sont en anglais et se terminent par la ligne d'attribution imposée par la session.
- `verify.ps1` est la seule commande de vérification qui fait autorité ; chaque tâche se termine par son verdict. Seule l'apparence reste à juger à l'œil.

## Review Focus

1. **Modifications non enregistrées** au moment de créer, d'ouvrir ou de fermer la fenêtre : une question d'abord, rien n'est perdu sans accord. Tests dans la tâche 8.
2. **Fichier illisible ouvert depuis l'application** (autre format, ligne fautive, fichier absent) : message qui nomme le fichier et la ligne, document en cours intact. Tests dans la tâche 8.
3. **Touches qui ne doivent pas être des raccourcis** : texte tapé avec l'outil Texte, touches pressées derrière une fenêtre modale. Tests dans les tâches 6 et 7.
4. **Gestes au bord** : glisser hors du canevas, appui et relâchement dans la même image, appui hors du canevas. Le geste est rogné, sans panique, et reste une seule étape d'annulation. Tests dans la tâche 5.
5. **Tailles démesurées** : canevas trop grand pour la carte graphique, export trop grand. Message clair, aucune allocation géante, rien d'écrit. Tests dans les tâches 5 et 8.

## Choix visibles à valider

Ces choix ne sont pas fixés par la spec ; le plan les prend, Mickaël les confirme ou les change avant l'exécution.

| Sujet | Choix du plan |
|---|---|
| Raccourcis | Outils B, E, L, U, G, I, M, T (comme Aseprite) ; Ctrl+N, O, S, Maj+S, E pour les fichiers ; Ctrl+Z / Ctrl+Y ; Ctrl+A, Suppr, Échap ; `=` et `-` pour le zoom, F pour ajuster ; F1 pour l'aide |
| Nouveau document | 80 × 25 cellules par défaut, taille demandée à chaque fois |
| Zoom | Entier, de 1 à 32 ; la molette avance d'un cran autour du pointeur ; ajusté à la fenêtre à l'ouverture |
| Déplacer la vue | Bouton du milieu, ou Espace avec le bouton gauche |
| Couleurs | Clic : couleur de trait ; clic droit : fond ; double-clic : modifier l'entrée (sélecteur et code hexadécimal), en une étape d'annulation ; « + » ajoute ; « None » rend le fond transparent |
| Glyphes | Planche de vignettes à droite ; « No glyph » peint seulement le fond |
| Coller | Sous le pointeur, sinon à la place de la sélection |
| Sélection déplacée | Le contour suit le pointeur ; les cellules bougent au relâchement |
| Saisie de texte | Chaque caractère est une étape d'annulation (comportement du socle inchangé) |
| Sauvegarde automatique | Toutes les 10 secondes quand le document a changé ; au lancement suivant, « Recover » ouvre la plus récente, « Later » les garde |
| Export PNG | Échelle 4 par défaut |
| Timeline | Absente du lot 1b : elle arrive au lot 3 avec les calques et les frames |

## Structure des fichiers

```
Cargo.toml                         + rust-version
verify.ps1                         + web build of asciitect_app, missing-target check
crates/asciitect_core/src/
  grid.rs                          + CellRect (moved from op.rs)
  document.rs                      + flatten_rect
  session.rs                       + take_dirty, Outline, selection_outline, accepts_text, end_text
crates/asciitect_render/src/lib.rs + render_region
crates/asciitect_io/src/builtin.rs + DEFAULT_FONT_CREDIT
crates/asciitect_app/
  Cargo.toml
  src/main.rs                      desktop entry point
  src/lib.rs                       modules
  src/app.rs                       App: layout, actions, dialogs, keys
  src/theme.rs                     copied from Sortypix
  src/view.rs                      zoom, pan, cell under the pointer (pure geometry)
  src/editor.rs                    Editor: the session plus file name, view, saved state
  src/frame.rs                     what to upload after an edit: whole frame or a patch
  src/canvas.rs                    Surface (texture) and the canvas widget
  src/icons.rs                     code-drawn icons, icon buttons
  src/shortcuts.rs                 the one table of shortcuts
  src/bars.rs                      top bar, status bar
  src/tools.rs                     tool buttons
  src/colors.rs                    brush colors and palette
  src/glyphs.rs                    glyph sheet
  src/dialogs.rs                   modal dialogs and their answers
  src/files.rs                     open, save, export; file pickers (desktop)
  src/recovery.rs                  automatic backups (desktop)
  tests/common/mod.rs              a window driven without a screen
  tests/theme.rs  tests/canvas.rs  tests/commands.rs  tests/colors.rs
  tests/files.rs  tests/recovery.rs  tests/acceptance.rs
```

## Comment lire les tâches de l'application

- Un bloc `rust` sous un nom de fichier est le contenu exact à écrire. Quand une étape dit « en tête de », le code se place au-dessus du module `#[cfg(test)]` déjà écrit.
- Un bloc `diff` décrit une modification d'un fichier existant : les lignes `-` partent, les lignes `+` arrivent, les autres situent l'endroit. `git apply` n'est pas nécessaire ; la modification se fait à la main ou à l'outil d'édition.
- Les tests d'interface vivent dans `crates/asciitect_app/tests/`. Ils construisent la fenêtre avec `egui_kittest` et la pilotent par des événements souris et clavier. Chaque test lance en quelques centièmes de seconde.
- `cargo fmt --all` est la référence de mise en forme : le code de ce plan en sort déjà.

---

### Task 1: La session dit ce qui a changé et ce que le geste montre

L'application n'aura aucune règle à elle : elle demande à la `Session` quelle zone redessiner, quel
contour de sélection tracer et si les touches vont au canevas.

**Files:**
- Modify: `crates/asciitect_core/src/session.rs`, `crates/asciitect_core/src/lib.rs`

**Interfaces:**
- Consumes: `Dirty`, `CellRect`, `History::{apply, undo, redo}` (qui rendent déjà un `Dirty`).
- Produces:
  - `Session::take_dirty(&mut self) -> Dirty` : la zone modifiée depuis le dernier appel, puis remise à `Dirty::None`. Une session neuve rend `Dirty::All` au premier appel. Changer de frame rend `Dirty::All`.
  - `Outline { pub x: i32, pub y: i32, pub w: u32, pub h: u32 }` (`Clone, Copy, Debug, PartialEq, Eq`), `impl From<CellRect> for Outline`.
  - `Session::selection_outline(&self) -> Option<Outline>` : le rectangle de sélection à tracer maintenant (en cours de tracé : rogné au canevas ; en cours de déplacement : décalé, peut sortir du canevas ; au repos : la sélection).
  - `Session::accepts_text(&self) -> bool` : vrai quand l'outil est `Tool::Text` et qu'un curseur de texte existe.
  - `Session::end_text(&mut self)` : retire le curseur de texte (touche Échap).

- [ ] **Step 1: Écrire les tests qui échouent**

Dans `crates/asciitect_core/src/session.rs`, à la fin du module `tests` (avant son accolade fermante), ajouter:
```rust
    #[test]
    fn take_dirty_reports_what_changed_since_the_last_call() {
        let mut s = session();
        assert_eq!(s.take_dirty(), Dirty::All, "a new session needs a full draw");
        assert_eq!(s.take_dirty(), Dirty::None);
        click(&mut s, 2, 1);
        drag(&mut s, (4, 3), (5, 3));
        let both = CellRect { x: 2, y: 1, w: 4, h: 3 };
        assert_eq!(s.take_dirty(), Dirty::Cells(both));
        assert_eq!(s.take_dirty(), Dirty::None);
        let stroke = CellRect { x: 4, y: 3, w: 2, h: 1 };
        s.undo();
        assert_eq!(s.take_dirty(), Dirty::Cells(stroke));
        s.redo();
        assert_eq!(s.take_dirty(), Dirty::Cells(stroke));
        s.set_palette_color(ColorId(0), Rgb::new(1, 2, 3));
        assert_eq!(s.take_dirty(), Dirty::All);
    }

    #[test]
    fn changing_frame_asks_for_a_full_redraw() {
        let mut doc = document();
        doc.add_frame(100);
        let mut s = Session::new(doc);
        s.take_dirty();
        assert!(s.set_frame(1));
        assert_eq!(s.take_dirty(), Dirty::All);
        assert!(s.set_frame(1));
        assert_eq!(s.take_dirty(), Dirty::None, "same frame: nothing to redraw");
        assert!(!s.set_frame(9));
        assert_eq!(s.take_dirty(), Dirty::None);
    }

    #[test]
    fn the_selection_outline_follows_the_gesture() {
        let mut s = session();
        s.tool = Tool::Select;
        assert_eq!(s.selection_outline(), None);
        s.pointer_down(1, 1);
        s.pointer_drag(9, 2);
        let dragging = Outline { x: 1, y: 1, w: 5, h: 2 };
        assert_eq!(s.selection_outline(), Some(dragging), "clipped while it is drawn");
        s.pointer_up(3, 2);
        let resting = Outline { x: 1, y: 1, w: 3, h: 2 };
        assert_eq!(s.selection_outline(), Some(resting));
        s.pointer_down(2, 1);
        s.pointer_drag(0, 0);
        let moving = Outline { x: -1, y: 0, w: 3, h: 2 };
        assert_eq!(s.selection_outline(), Some(moving), "may leave the canvas while it moves");
        let unmoved = CellRect { x: 1, y: 1, w: 3, h: 2 };
        assert_eq!(s.selection(), Some(unmoved), "nothing moves before release");
        s.pointer_up(0, 0);
        let dropped = Outline { x: 0, y: 0, w: 2, h: 2 };
        assert_eq!(s.selection_outline(), Some(dropped));
    }

    #[test]
    fn text_goes_to_the_canvas_only_with_the_text_tool_and_a_cursor() {
        let mut s = session();
        assert!(!s.accepts_text());
        s.tool = Tool::Text;
        assert!(!s.accepts_text(), "no cursor yet");
        click(&mut s, 1, 1);
        assert!(s.accepts_text());
        s.tool = Tool::Pencil;
        assert!(!s.accepts_text());
        s.tool = Tool::Text;
        assert!(s.accepts_text(), "the cursor survives a tool change");
        s.end_text();
        assert!(!s.accepts_text());
        assert_eq!(s.text_cursor(), None);
    }
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core session`
Expected: échec de compilation, `no method named 'take_dirty'` et `cannot find struct 'Outline'`.

- [ ] **Step 3: Écrire l'implémentation**

Dans `crates/asciitect_core/src/session.rs` :

Après la définition de `TextCursor`, ajouter:
```rust
/// A rectangle of cells that may reach past the canvas, e.g. a selection being moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outline {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl From<CellRect> for Outline {
    fn from(rect: CellRect) -> Self {
        Self {
            x: rect.x as i32,
            y: rect.y as i32,
            w: rect.w,
            h: rect.h,
        }
    }
}
```

Dans `struct Session`, ajouter après le champ `revision: u64,`:
```rust
    /// What changed since the interface last asked.
    dirty: Dirty,
```
et dans `Session::new`, après `revision: 0,`:
```rust
            dirty: Dirty::All,
```

Remplacer `set_frame` par:
```rust
    pub fn set_frame(&mut self, frame: usize) -> bool {
        let valid = frame < self.doc.frames().len();
        if valid && frame != self.frame {
            self.frame = frame;
            self.dirty = Dirty::All;
        }
        valid
    }
```

Remplacer `undo` et `redo` par:
```rust
    pub fn undo(&mut self) {
        let dirty = self.history.undo(&mut self.doc);
        self.changed(dirty);
    }

    pub fn redo(&mut self) {
        let dirty = self.history.redo(&mut self.doc);
        self.changed(dirty);
    }

    /// The part of the canvas changed since the last call: what the interface must redraw.
    pub fn take_dirty(&mut self) -> Dirty {
        std::mem::replace(&mut self.dirty, Dirty::None)
    }
```

Après `clear_selection`, ajouter:
```rust
    /// The selection as it should be drawn right now: the rectangle being dragged out,
    /// the selection following the pointer while it moves, or the selection at rest.
    pub fn selection_outline(&self) -> Option<Outline> {
        match &self.drag {
            Some(drag) if drag.tool == Tool::Select && drag.moving => {
                let rect = self.selection?;
                Some(Outline {
                    x: rect.x as i32 + (drag.last.0 - drag.start.0),
                    y: rect.y as i32 + (drag.last.1 - drag.start.1),
                    w: rect.w,
                    h: rect.h,
                })
            }
            Some(drag) if drag.tool == Tool::Select => {
                self.clip_rect(drag.start, drag.last).map(Outline::from)
            }
            _ => self.selection.map(Outline::from),
        }
    }
```

Après `text_cursor`, ajouter:
```rust
    /// True when typed characters go to the canvas rather than to shortcuts.
    pub fn accepts_text(&self) -> bool {
        self.tool == Tool::Text && self.text_cursor.is_some()
    }

    /// Stops text entry: the cursor goes away until the next click with the text tool.
    pub fn end_text(&mut self) {
        self.text_cursor = None;
    }
```

Remplacer `commit` par:
```rust
    fn commit(&mut self, op: &Op) {
        if let Ok(dirty) = self.history.apply(&mut self.doc, op) {
            self.changed(dirty);
        }
    }

    fn changed(&mut self, dirty: Dirty) {
        if dirty != Dirty::None {
            self.revision += 1;
            self.dirty = self.dirty.union(dirty);
        }
    }
```

Dans `crates/asciitect_core/src/lib.rs`, remplacer la ligne `pub use session::...` par:
```rust
pub use session::{Brush, Outline, Session, TextCursor, Tool};
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core session`
Expected: tous les tests de `session` passent, dont les quatre nouveaux.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_core
git commit -m "feat(core): session reports the dirty area and the selection outline"
```

---

### Task 2: Aplatir et rendre une région

Redessiner seulement la zone qu'un geste a touchée demande d'aplatir et de rendre un rectangle de
cellules, pas toute la frame.

**Files:**
- Modify: `crates/asciitect_core/src/grid.rs`, `crates/asciitect_core/src/op.rs`, `crates/asciitect_core/src/document.rs`, `crates/asciitect_core/src/lib.rs`, `crates/asciitect_render/src/lib.rs`

**Interfaces:**
- Consumes: `Document::flatten`, `render_grid`.
- Produces:
  - `CellRect` déménage de `op.rs` vers `grid.rs` ; il reste exporté sous `asciitect_core::CellRect`, rien ne change pour ses utilisateurs.
  - `Document::flatten_rect(&self, frame: usize, rect: CellRect) -> Option<Grid>` : `None` si la frame n'existe pas, si le rectangle est vide ou s'il dépasse du canevas. `flatten` devient un appel à `flatten_rect` sur tout le canevas.
  - `asciitect_render::render_region(doc: &Document, frame: usize, rect: CellRect, scale: u32) -> Option<Image>`.

- [ ] **Step 1: Écrire les tests qui échouent**

Dans `crates/asciitect_core/src/document.rs`, à la fin du module `tests`, ajouter:
```rust
    #[test]
    fn flatten_rect_matches_the_same_part_of_the_full_flatten() {
        let mut doc = Document::new(4, 3, font()).unwrap();
        doc.add_layer("Top");
        for (layer, x, y, glyph, bg) in [
            (0, 1, 1, 1, Some(4)),
            (1, 2, 1, 2, None),
            (0, 2, 1, 1, Some(2)),
            (1, 3, 2, 2, Some(5)),
        ] {
            let cell = Cell {
                ink: ink(glyph),
                bg: bg.map(ColorId),
            };
            doc.cel_mut(layer, 0).unwrap().set(x, y, cell);
        }
        let full = doc.flatten(0).unwrap();
        let rect = CellRect { x: 1, y: 1, w: 3, h: 2 };
        let part = doc.flatten_rect(0, rect).unwrap();
        assert_eq!((part.cols(), part.rows()), (3, 2));
        for y in 0..2 {
            for x in 0..3 {
                assert_eq!(part.get(x, y), full.get(x + 1, y + 1), "({x}, {y})");
            }
        }
        let merged = Cell {
            ink: ink(2),
            bg: Some(ColorId(2)),
        };
        assert_eq!(part.get(1, 0), Some(merged), "top glyph over the lower background");
    }

    #[test]
    fn flatten_rect_refuses_what_is_not_on_the_canvas() {
        let doc = Document::new(4, 3, font()).unwrap();
        let one = CellRect { x: 0, y: 0, w: 1, h: 1 };
        assert!(doc.flatten_rect(1, one).is_none(), "no such frame");
        for rect in [
            CellRect { x: 0, y: 0, w: 0, h: 1 },
            CellRect { x: 0, y: 0, w: 1, h: 0 },
            CellRect { x: 3, y: 0, w: 2, h: 1 },
            CellRect { x: 0, y: 2, w: 1, h: 2 },
            CellRect { x: u32::MAX, y: 0, w: 2, h: 1 },
        ] {
            assert!(doc.flatten_rect(0, rect).is_none(), "{rect:?}");
        }
        let corner = CellRect { x: 3, y: 2, w: 1, h: 1 };
        assert!(doc.flatten_rect(0, corner).is_some());
    }
```

Dans `crates/asciitect_render/src/lib.rs`, à la fin du module `tests`, ajouter:
```rust
    fn crop(image: &Image, left: u32, top: u32, width: u32, height: u32) -> Image {
        let mut rgba = Vec::new();
        for y in top..top + height {
            let start = ((y * image.width + left) * 4) as usize;
            rgba.extend_from_slice(&image.rgba[start..start + (width * 4) as usize]);
        }
        Image {
            width,
            height,
            rgba,
        }
    }

    #[test]
    fn a_region_is_the_same_pixels_as_that_part_of_the_frame() {
        let mut doc = Document::new(3, 2, font()).unwrap();
        let framed = Cell {
            ink: ink(1, 12),
            bg: Some(ColorId(1)),
        };
        doc.cel_mut(0, 0).unwrap().set(1, 0, framed);
        let bare = Cell {
            ink: ink(1, 14),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(2, 1, bare);
        let full = render_frame(&doc, 0, 3).unwrap();
        let rect = CellRect { x: 1, y: 0, w: 2, h: 2 };
        let region = render_region(&doc, 0, rect, 3).unwrap();
        assert_eq!((region.width, region.height), (12, 12));
        assert_eq!(region, crop(&full, 6, 0, 12, 12));
        let outside = CellRect { x: 2, y: 0, w: 2, h: 1 };
        assert!(render_region(&doc, 0, outside, 1).is_none(), "outside the canvas");
        assert!(render_region(&doc, 1, rect, 1).is_none(), "no such frame");
    }
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core -p asciitect_render`
Expected: échec de compilation, `no method named 'flatten_rect'` et `cannot find function 'render_region'`.

- [ ] **Step 3: Déménager `CellRect`**

Dans `crates/asciitect_core/src/op.rs`, supprimer ce bloc:
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}
```
et remplacer la ligne `use crate::{Cell, ColorId, Document, GlyphId, Rgb};` par:
```rust
use crate::{Cell, CellRect, ColorId, Document, GlyphId, Rgb};
```

Dans `crates/asciitect_core/src/grid.rs`, juste avant le commentaire `/// A rectangle of cells. Coordinates are signed...` qui précède `pub struct Grid`, ajouter:
```rust
/// A rectangle of the canvas, in cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellRect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

```

Dans `crates/asciitect_core/src/lib.rs`, remplacer les lignes `pub use grid::...` et `pub use op::...` par:
```rust
pub use grid::{Cell, CellRect, Grid, Ink, MAX_CANVAS};
```
```rust
pub use op::{Applied, CellChange, Dirty, Op, OpError, apply};
```

- [ ] **Step 4: Écrire `flatten_rect` et `render_region`**

Dans `crates/asciitect_core/src/document.rs`, remplacer la ligne `use crate::{Cell, ColorId, Font, GlyphId, Grid, MAX_CANVAS, Palette};` par:
```rust
use crate::{Cell, CellRect, ColorId, Font, GlyphId, Grid, MAX_CANVAS, Palette};
```
puis remplacer toute la fonction `flatten` (son commentaire compris) par:
```rust
    /// Merges the visible layers of a frame into one grid of cells.
    ///
    /// Going down from the top layer, each case keeps the first glyph met and
    /// stops at the first opaque background: a background hides what is below it.
    pub fn flatten(&self, frame: usize) -> Option<Grid> {
        let canvas = CellRect {
            x: 0,
            y: 0,
            w: self.cols,
            h: self.rows,
        };
        self.flatten_rect(frame, canvas)
    }

    /// `flatten` for one rectangle of the canvas. `None` when the frame does not
    /// exist, or the rectangle is empty or reaches outside the canvas.
    pub fn flatten_rect(&self, frame: usize, rect: CellRect) -> Option<Grid> {
        let inside = rect.w > 0
            && rect.h > 0
            && u64::from(rect.x) + u64::from(rect.w) <= u64::from(self.cols)
            && u64::from(rect.y) + u64::from(rect.h) <= u64::from(self.rows);
        if frame >= self.frames.len() || !inside {
            return None;
        }
        let mut out = Grid::new(rect.w, rect.h);
        for y in 0..rect.h as i32 {
            for x in 0..rect.w as i32 {
                let (source_x, source_y) = (rect.x as i32 + x, rect.y as i32 + y);
                let mut cell = Cell::EMPTY;
                for layer in (0..self.layers.len()).rev() {
                    if !self.layers[layer].visible {
                        continue;
                    }
                    let below = self.cel(layer, frame)?.get(source_x, source_y)?;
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
```

Dans `crates/asciitect_render/src/lib.rs`, remplacer la ligne `use asciitect_core::{Document, Font, Grid, Palette, Rgb};` par:
```rust
use asciitect_core::{CellRect, Document, Font, Grid, Palette, Rgb};
```
et ajouter après `render_frame`:
```rust
/// Renders one rectangle of a frame, layers merged: what an edit touched, not the whole canvas.
pub fn render_region(doc: &Document, frame: usize, rect: CellRect, scale: u32) -> Option<Image> {
    render_grid(
        &doc.flatten_rect(frame, rect)?,
        &doc.font,
        &doc.palette,
        scale,
    )
}
```

- [ ] **Step 5: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core -p asciitect_render`
Expected: tous les tests passent, dont les trois nouveaux.

- [ ] **Step 6: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_core crates/asciitect_render
git commit -m "feat(render): flatten and render one region of a frame"
```

---
### Task 3: La crate de l'application, son thème et la géométrie de la vue

Le squelette de la fenêtre, le thème recopié de Sortypix, et toute l'arithmétique qui relie
l'écran aux cellules, dans un module sans dessin ni saisie, testé comme des fonctions pures.

**Files:**
- Create: `crates/asciitect_app/Cargo.toml`, `crates/asciitect_app/src/main.rs`, `crates/asciitect_app/src/lib.rs`, `crates/asciitect_app/src/app.rs`, `crates/asciitect_app/src/theme.rs`, `crates/asciitect_app/src/view.rs`, `crates/asciitect_app/tests/theme.rs`
- Modify: `Cargo.toml`, `crates/asciitect_core/Cargo.toml`, `crates/asciitect_render/Cargo.toml`, `crates/asciitect_io/Cargo.toml`, `crates/asciitect_cli/Cargo.toml`, `verify.ps1`

**Interfaces:**
- Consumes: rien des tâches précédentes.
- Produces:
  - `asciitect_app::App` : `App::new()`, `App::show(&mut self, ui: &mut egui::Ui)` qui dessine toute la fenêtre, et `impl eframe::App` qui appelle `show`.
  - `asciitect_app::theme` : `apply(ctx: &egui::Context)` et les couleurs `BG`, `CARD`, `CARD2`, `LINE`, `SLIDER_TRACK`, `TEXT`, `DIM`, `BLUE`, `GREEN`, `RED`, `AMBER`.
  - `asciitect_app::view` : `MAX_ZOOM = 32` ; `View { pub zoom: u32, pub pan: Vec2 }` (`Default` : zoom 1, pan nul) avec `image_rect(&self, area: Rect, image_px: Vec2, pixels_per_point: f32) -> Rect`, `zoom_to(&mut self, zoom: u32, anchor: Pos2, area: Rect)`, `clamp_pan(&mut self, area: Vec2, image_px: Vec2, pixels_per_point: f32)` ; `fit(area: Vec2, image_px: Vec2, pixels_per_point: f32) -> u32` ; `cell_at(image: Rect, cols: u32, rows: u32, pos: Pos2) -> (i32, i32)` ; `cells_rect(image: Rect, cols: u32, rows: u32, x: i32, y: i32, w: u32, h: u32) -> Rect`.
  - L'exécutable `asciitect` (bureau).

- [ ] **Step 1: Déclarer la version de Rust et créer la crate**

Dans `Cargo.toml` (racine):
```diff
@@ -5,6 +5,7 @@ resolver = "3"
 [workspace.package]
 version = "0.1.0"
 edition = "2024"
+rust-version = "1.98"
 publish = false
 
 [profile.release]
```

Dans chacun des fichiers `crates/asciitect_core/Cargo.toml`, `crates/asciitect_render/Cargo.toml`, `crates/asciitect_io/Cargo.toml` et `crates/asciitect_cli/Cargo.toml`, ajouter la ligne `rust-version.workspace = true` juste après `edition.workspace = true`.

`crates/asciitect_app/Cargo.toml`:
```toml
[package]
name = "asciitect_app"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
publish.workspace = true

[[bin]]
name = "asciitect"
path = "src/main.rs"

[dependencies]
asciitect_core = { path = "../asciitect_core" }
asciitect_render = { path = "../asciitect_render" }
asciitect_io = { path = "../asciitect_io" }
eframe = { version = "0.36.2", default-features = false, features = ["default_fonts", "glow"] }

# Without its default features, eframe needs a window system named on Linux.
[target.'cfg(target_os = "linux")'.dependencies]
eframe = { version = "0.36.2", default-features = false, features = ["x11", "wayland"] }
```

`crates/asciitect_app/src/main.rs`:
```rust
//! The Asciitect desktop editor.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Asciitect")
            .with_inner_size([1240.0, 820.0])
            .with_min_inner_size([820.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Asciitect",
        options,
        Box::new(|cc| {
            asciitect_app::theme::apply(&cc.egui_ctx);
            Ok(Box::new(asciitect_app::App::new()))
        }),
    )
}

/// The browser build gets its entry point with the web release (lot 5).
#[cfg(target_arch = "wasm32")]
fn main() {}
```

`crates/asciitect_app/src/lib.rs`:
```rust
//! The Asciitect editor window. Every editing rule lives in `asciitect_core`:
//! this crate turns gestures into session calls and shows the result.

mod app;
pub mod theme;
pub mod view;

pub use app::App;
```

`crates/asciitect_app/src/app.rs`:
```rust
//! The editor window: panels around the canvas.

use eframe::egui::{self, Ui};

/// Width of the tools and colors panel, in points.
const TOOLS_WIDTH: f32 = 184.0;

/// Starting width of the glyph panel, in points.
const GLYPHS_WIDTH: f32 = 220.0;

/// The editor window. `show` draws all of it, so tests drive it without a window.
#[derive(Default)]
pub struct App {}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut Ui) {
        egui::Panel::top("top_bar").show(ui, |_ui| {});
        egui::Panel::bottom("status_bar").show(ui, |_ui| {});
        egui::Panel::left("tools")
            .exact_size(TOOLS_WIDTH)
            .resizable(false)
            .show(ui, |_ui| {});
        egui::Panel::right("glyphs")
            .default_size(GLYPHS_WIDTH)
            .show(ui, |_ui| {});
        egui::CentralPanel::default().show(ui, |_ui| {});
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
```

`crates/asciitect_app/src/theme.rs` est la copie de `C:\Users\micka\Desktop\Sortypix\crates\sortypix-ui\src\theme.rs`, dont seule la première ligne change. Contenu exact:
```rust
//! Dark theme copied from Sortypix: same palette, same widget styling, no shared code.
use eframe::egui::{self, Color32, Stroke};
pub const BG: Color32 = Color32::from_rgb(13, 17, 23);
pub const CARD: Color32 = Color32::from_rgb(22, 27, 34);
pub const CARD2: Color32 = Color32::from_rgb(28, 35, 44);
pub const LINE: Color32 = Color32::from_rgb(40, 48, 57);
pub const SLIDER_TRACK: Color32 = Color32::from_rgb(61, 72, 86);
pub const TEXT: Color32 = Color32::from_rgb(230, 237, 243);
pub const DIM: Color32 = Color32::from_rgb(139, 152, 165);
pub const BLUE: Color32 = Color32::from_rgb(88, 166, 255);
pub const GREEN: Color32 = Color32::from_rgb(63, 185, 80);
pub const RED: Color32 = Color32::from_rgb(248, 81, 73);
pub const AMBER: Color32 = Color32::from_rgb(210, 153, 34);
pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style_of(egui::Theme::Dark)).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BG;
    style.visuals.window_fill = CARD;
    style.visuals.extreme_bg_color = BG;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.weak_text_color = Some(DIM);
    style.visuals.selection.bg_fill = CARD2;
    style.visuals.selection.stroke = Stroke::new(1., BLUE);
    style.visuals.hyperlink_color = BLUE;
    for widget in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.noninteractive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
        &mut style.visuals.widgets.open,
    ] {
        widget.bg_fill = CARD2;
        widget.weak_bg_fill = CARD2;
        widget.bg_stroke = Stroke::new(1., LINE);
        widget.fg_stroke = Stroke::new(1., TEXT);
        widget.expansion = 0.;
    }
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1., BLUE);
    style.visuals.widgets.active.bg_stroke = Stroke::new(1., BLUE);
    style.spacing.item_spacing = egui::vec2(12., 10.);
    style.spacing.button_padding = egui::vec2(14., 9.);
    ctx.set_style_of(egui::Theme::Dark, style);
}
```

- [ ] **Step 2: Écrire les tests**

`crates/asciitect_app/src/view.rs` (le module de tests seul pour l'instant):
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{pos2, vec2};

    fn area() -> Rect {
        Rect::from_min_size(pos2(100.0, 50.0), vec2(400.0, 300.0))
    }

    const IMAGE: Vec2 = vec2(64.0, 32.0);

    #[test]
    fn the_image_is_centered_and_scaled_by_the_zoom() {
        let view = View {
            zoom: 2,
            pan: Vec2::ZERO,
        };
        let rect = view.image_rect(area(), IMAGE, 1.0);
        assert_eq!(
            rect,
            Rect::from_min_size(pos2(236.0, 168.0), vec2(128.0, 64.0))
        );
        let moved = View {
            zoom: 2,
            pan: vec2(10.0, -4.0),
        };
        assert_eq!(moved.image_rect(area(), IMAGE, 1.0).min, pos2(246.0, 164.0));
    }

    #[test]
    fn a_dense_screen_keeps_one_image_pixel_on_whole_screen_pixels() {
        let view = View {
            zoom: 3,
            pan: vec2(0.3, 0.3),
        };
        let rect = view.image_rect(area(), IMAGE, 2.0);
        assert_eq!(
            rect.size(),
            vec2(96.0, 48.0),
            "3 screen pixels are 1.5 points"
        );
        assert_eq!((rect.min.x * 2.0).fract(), 0.0, "snapped to a screen pixel");
        assert_eq!((rect.min.y * 2.0).fract(), 0.0);
    }

    #[test]
    fn positions_map_to_cells_even_outside_the_image() {
        let image = Rect::from_min_size(pos2(236.0, 168.0), vec2(128.0, 64.0));
        // 8 x 4 cells of 16 points.
        assert_eq!(cell_at(image, 8, 4, pos2(236.0, 168.0)), (0, 0));
        assert_eq!(cell_at(image, 8, 4, pos2(251.9, 183.9)), (0, 0));
        assert_eq!(cell_at(image, 8, 4, pos2(252.0, 184.0)), (1, 1));
        assert_eq!(cell_at(image, 8, 4, pos2(363.9, 231.9)), (7, 3));
        assert_eq!(cell_at(image, 8, 4, pos2(235.0, 167.0)), (-1, -1));
        assert_eq!(cell_at(image, 8, 4, pos2(364.0, 232.0)), (8, 4));
    }

    #[test]
    fn a_block_of_cells_has_a_screen_rectangle() {
        let image = Rect::from_min_size(pos2(236.0, 168.0), vec2(128.0, 64.0));
        let rect = cells_rect(image, 8, 4, 1, 2, 3, 1);
        assert_eq!(
            rect,
            Rect::from_min_size(pos2(252.0, 200.0), vec2(48.0, 16.0))
        );
        let outside = cells_rect(image, 8, 4, -1, 0, 1, 1);
        assert_eq!(outside.min, pos2(220.0, 168.0));
    }

    /// The image point, in image pixels, under a screen position.
    fn image_point(view: &View, pos: Pos2) -> Vec2 {
        (pos - view.image_rect(area(), IMAGE, 1.0).min) / view.zoom as f32
    }

    #[test]
    fn zooming_keeps_the_point_under_the_anchor() {
        let mut view = View {
            zoom: 2,
            pan: vec2(10.0, -6.0),
        };
        let anchor = pos2(180.0, 120.0);
        let before = image_point(&view, anchor);
        view.zoom_to(8, anchor, area());
        assert_eq!(view.zoom, 8);
        let after = image_point(&view, anchor);
        assert!(
            (after - before).length() < 0.51,
            "{before:?} became {after:?}"
        );
    }

    #[test]
    fn the_zoom_stays_within_its_limits() {
        let mut view = View::default();
        view.zoom_to(0, pos2(300.0, 200.0), area());
        assert_eq!(view.zoom, 1);
        view.zoom_to(99, pos2(300.0, 200.0), area());
        assert_eq!(view.zoom, MAX_ZOOM);
    }

    #[test]
    fn fit_is_the_largest_zoom_that_shows_everything() {
        assert_eq!(fit(vec2(400.0, 300.0), IMAGE, 1.0), 6);
        assert_eq!(fit(vec2(400.0, 300.0), IMAGE, 2.0), 12);
        assert_eq!(fit(vec2(400.0, 300.0), vec2(4000.0, 100.0), 1.0), 1);
        assert_eq!(fit(vec2(400.0, 300.0), vec2(8.0, 8.0), 1.0), MAX_ZOOM);
        assert_eq!(fit(vec2(0.0, 0.0), IMAGE, 1.0), 1);
    }

    #[test]
    fn panning_cannot_lose_the_image() {
        let mut view = View {
            zoom: 1,
            pan: vec2(1000.0, -1000.0),
        };
        view.clamp_pan(vec2(400.0, 300.0), IMAGE, 1.0);
        assert_eq!(view.pan, vec2(200.0, -134.0));
    }
}
```

`crates/asciitect_app/tests/theme.rs`:
```rust
use asciitect_app::theme;
use eframe::egui;

#[test]
fn the_theme_is_dark_with_the_blue_accent() {
    let ctx = egui::Context::default();
    theme::apply(&ctx);
    assert_eq!(ctx.theme(), egui::Theme::Dark);
    let style = ctx.style_of(egui::Theme::Dark);
    assert_eq!(style.visuals.panel_fill, theme::BG);
    assert_eq!(style.visuals.override_text_color, Some(theme::TEXT));
    assert_eq!(style.visuals.selection.stroke.color, theme::BLUE);
    assert_eq!(style.visuals.widgets.hovered.bg_stroke.color, theme::BLUE);
}
```

- [ ] **Step 3: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: échec de compilation, `cannot find type 'View'` (la première compilation d'eframe prend environ une minute).

- [ ] **Step 4: Écrire la géométrie de la vue**

En tête de `crates/asciitect_app/src/view.rs`:
```rust
//! Where the canvas sits on screen. Pure geometry: no drawing, no input.

use eframe::egui::{Pos2, Rect, Vec2};

/// Largest zoom, in screen pixels per image pixel.
pub const MAX_ZOOM: u32 = 32;

/// How much of the image panning must leave in sight, in points.
const KEEP_VISIBLE: f32 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Screen pixels per image pixel, 1 to `MAX_ZOOM`.
    pub zoom: u32,
    /// Offset of the image center from the center of the canvas area, in points.
    pub pan: Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1,
            pan: Vec2::ZERO,
        }
    }
}

impl View {
    /// Where the image is drawn. `image_px` is its size in image pixels.
    pub fn image_rect(&self, area: Rect, image_px: Vec2, pixels_per_point: f32) -> Rect {
        let size = image_px * (self.zoom as f32 / pixels_per_point);
        let min = area.center() + self.pan - size * 0.5;
        // Snapped to a screen pixel so the nearest-neighbor image stays crisp.
        let snap = |value: f32| (value * pixels_per_point).round() / pixels_per_point;
        Rect::from_min_size(Pos2::new(snap(min.x), snap(min.y)), size)
    }

    /// Changes the zoom and keeps the image point under `anchor` where it is.
    pub fn zoom_to(&mut self, zoom: u32, anchor: Pos2, area: Rect) {
        let zoom = zoom.clamp(1, MAX_ZOOM);
        let ratio = zoom as f32 / self.zoom as f32;
        let from_center = anchor - area.center();
        self.pan = from_center - (from_center - self.pan) * ratio;
        self.zoom = zoom;
    }

    /// Keeps part of the image in sight.
    pub fn clamp_pan(&mut self, area: Vec2, image_px: Vec2, pixels_per_point: f32) {
        let size = image_px * (self.zoom as f32 / pixels_per_point);
        let bound = ((size + area) * 0.5 - Vec2::splat(KEEP_VISIBLE)).max(Vec2::ZERO);
        self.pan = self.pan.clamp(-bound, bound);
    }
}

/// The largest zoom that shows the whole image, at least 1.
pub fn fit(area: Vec2, image_px: Vec2, pixels_per_point: f32) -> u32 {
    let zoom = (area.x * pixels_per_point / image_px.x).min(area.y * pixels_per_point / image_px.y);
    (zoom.floor() as u32).clamp(1, MAX_ZOOM)
}

/// The cell under a screen position. Outside the image it is negative or past the last cell.
pub fn cell_at(image: Rect, cols: u32, rows: u32, pos: Pos2) -> (i32, i32) {
    let x = (pos.x - image.min.x) / (image.width() / cols as f32);
    let y = (pos.y - image.min.y) / (image.height() / rows as f32);
    (x.floor() as i32, y.floor() as i32)
}

/// The screen rectangle of a block of cells.
pub fn cells_rect(image: Rect, cols: u32, rows: u32, x: i32, y: i32, w: u32, h: u32) -> Rect {
    let cell = Vec2::new(image.width() / cols as f32, image.height() / rows as f32);
    Rect::from_min_size(
        image.min + Vec2::new(x as f32 * cell.x, y as f32 * cell.y),
        Vec2::new(w as f32 * cell.x, h as f32 * cell.y),
    )
}
```

- [ ] **Step 5: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: 8 tests unitaires et le test `theme` passent.

- [ ] **Step 6: Étendre la vérification au web et vérifier**

Dans `verify.ps1`, l'application rejoint la compilation web, et l'absence de la cible web donne un message clair:
```diff
@@ -12,8 +12,12 @@ try {
     if ($LASTEXITCODE -ne 0) { exit 1 }
     cargo test --workspace --locked
     if ($LASTEXITCODE -ne 0) { exit 1 }
-    # The headless crates must stay portable to the browser.
-    cargo build --locked --target wasm32-unknown-unknown -p asciitect_core -p asciitect_render -p asciitect_io
+    # Everything but the command line must stay portable to the browser.
+    $targets = rustup target list --installed
+    if ($targets -notcontains 'wasm32-unknown-unknown') {
+        throw 'Missing Rust target: run rustup target add wasm32-unknown-unknown'
+    }
+    cargo build --locked --target wasm32-unknown-unknown -p asciitect_core -p asciitect_render -p asciitect_io -p asciitect_app
     if ($LASTEXITCODE -ne 0) { exit 1 }
     Write-Output 'PASS'
 } finally { Pop-Location }
```

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`. Ne pas lancer l'application ici : elle ouvre une fenêtre qui attend d'être fermée.

```bash
git add Cargo.toml Cargo.lock verify.ps1 crates
git commit -m "feat(app): window skeleton, Sortypix theme and view geometry"
```

---
### Task 4: L'état de l'éditeur et les mises à jour de l'image

Ce que la fenêtre sait du document en plus du dessin (fichier, enregistré ou non, vue,
cellule survolée), et la règle qui décide quoi renvoyer à l'écran après un geste : toute
l'image ou seulement un morceau. Deux modules purs, sans egui.

**Files:**
- Create: `crates/asciitect_app/src/editor.rs`, `crates/asciitect_app/src/frame.rs`
- Modify: `crates/asciitect_app/src/lib.rs`

**Interfaces:**
- Consumes: `Session::{take_dirty, revision, frame}` (tâche 1), `render_region` (tâche 2), `render_frame`, `MAX_PIXELS`, `Image` (lot 1a), `View` (tâche 3).
- Produces:
  - `editor::NEW_SIZE: (u32, u32) = (80, 25)`.
  - `editor::Editor { pub session: Session, pub view: View, pub path: Option<PathBuf>, pub hover: Option<(i32, i32)>, pub fit_pending: bool }` (plus un champ privé) avec `new(doc)`, `blank(cols, rows) -> Result<Self, DocError>`, `recovered(doc)`, `is_modified()`, `mark_saved(path)`, `name()`, `title()` ; `Default` donne un document vierge de `NEW_SIZE`.
  - `frame::Update { Nothing, Full(Image), Patch { x: u32, y: u32, image: Image } }`, `frame::frame_size(doc, max_side: u32) -> Option<(u32, u32)>`, `frame::update_for(doc, frame: usize, dirty: Dirty) -> Option<Update>`.

- [ ] **Step 1: Écrire les tests qui échouent**

`crates/asciitect_app/src/editor.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_document_is_saved_until_it_changes() {
        let mut editor = Editor::blank(8, 4).unwrap();
        assert!(!editor.is_modified());
        assert_eq!(editor.title(), "Untitled");
        editor.session.pointer_down(0, 0);
        editor.session.pointer_up(0, 0);
        assert!(editor.is_modified());
        assert_eq!(editor.title(), "Untitled *");
        editor.mark_saved(PathBuf::from("art/castle.asciitect"));
        assert!(!editor.is_modified());
        assert_eq!(editor.title(), "castle");
    }

    #[test]
    fn blank_refuses_sizes_outside_the_limits() {
        assert!(Editor::blank(0, 4).is_err());
        assert!(Editor::blank(4, 1025).is_err());
        assert!(Editor::blank(1024, 1).is_ok());
    }

    #[test]
    fn a_recovered_document_has_unsaved_changes() {
        let doc = Document::new(4, 4, default_font()).unwrap();
        let editor = Editor::recovered(doc);
        assert!(editor.is_modified());
        assert_eq!(editor.title(), "Untitled *");
    }

    #[test]
    fn the_default_document_has_the_new_document_size() {
        let editor = Editor::default();
        let doc = editor.session.doc();
        assert_eq!((doc.cols(), doc.rows()), NEW_SIZE);
    }
}
```

`crates/asciitect_app/src/frame.rs`:
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_core::{ColorId, Font, Rgb, Session, Tool};
    use asciitect_io::default_font;

    fn session() -> Session {
        Session::new(Document::new(6, 4, default_font()).unwrap())
    }

    /// Applies an update to a copy of the screen, the way the texture does.
    fn apply(screen: &mut Image, update: Update) {
        match update {
            Update::Nothing => {}
            Update::Full(image) => *screen = image,
            Update::Patch { x, y, image } => {
                let row = image.width as usize * 4;
                for line in 0..image.height as usize {
                    let to = ((y as usize + line) * screen.width as usize + x as usize) * 4;
                    let from = line * row;
                    screen.rgba[to..to + row].copy_from_slice(&image.rgba[from..from + row]);
                }
            }
        }
    }

    /// Sends the session's pending changes to `screen` and checks it against a full render.
    fn refresh(session: &mut Session, screen: &mut Image) {
        let dirty = session.take_dirty();
        let update = update_for(session.doc(), session.frame(), dirty).unwrap();
        apply(screen, update);
        assert_eq!(*screen, render_frame(session.doc(), 0, 1).unwrap());
    }

    fn stroke(session: &mut Session, from: (i32, i32), to: (i32, i32)) {
        session.pointer_down(from.0, from.1);
        session.pointer_drag(to.0, to.1);
        session.pointer_up(to.0, to.1);
    }

    #[test]
    fn updates_keep_the_screen_equal_to_a_full_render() {
        let mut s = session();
        let mut screen = Image {
            width: 0,
            height: 0,
            rgba: Vec::new(),
        };
        refresh(&mut s, &mut screen);
        assert_eq!((screen.width, screen.height), (48, 32));
        stroke(&mut s, (1, 1), (4, 2));
        refresh(&mut s, &mut screen);
        s.tool = Tool::Line;
        s.brush.bg = Some(ColorId(1));
        stroke(&mut s, (0, 3), (5, 0));
        refresh(&mut s, &mut screen);
        s.undo();
        refresh(&mut s, &mut screen);
        s.set_palette_color(ColorId(15), Rgb::new(255, 0, 0));
        refresh(&mut s, &mut screen);
        s.tool = Tool::Fill;
        stroke(&mut s, (0, 0), (0, 0));
        refresh(&mut s, &mut screen);
        refresh(&mut s, &mut screen);
    }

    #[test]
    fn a_patch_covers_only_the_touched_cells() {
        let mut s = session();
        s.take_dirty();
        stroke(&mut s, (2, 1), (2, 1));
        let dirty = s.take_dirty();
        let update = update_for(s.doc(), 0, dirty).unwrap();
        let Update::Patch { x, y, image } = update else {
            panic!("expected a patch, got {update:?}");
        };
        assert_eq!((x, y, image.width, image.height), (16, 8, 8, 8));
    }

    #[test]
    fn frames_too_large_to_show_are_refused() {
        let small = Document::new(6, 4, default_font()).unwrap();
        assert_eq!(frame_size(&small, 8192), Some((48, 32)));
        assert_eq!(
            frame_size(&small, 40),
            None,
            "wider than the largest texture"
        );
        let largest = Document::new(1024, 1024, default_font()).unwrap();
        assert_eq!(frame_size(&largest, 8192), Some((8192, 8192)));
        let coarse = Document::new(1024, 1024, Font::new(16, 16).unwrap()).unwrap();
        assert_eq!(
            frame_size(&coarse, u32::MAX),
            None,
            "more pixels than allowed"
        );
    }
}
```

Dans `crates/asciitect_app/src/lib.rs`:
```diff
@@ -2,6 +2,8 @@
 //! this crate turns gestures into session calls and shows the result.
 
 mod app;
+pub mod editor;
+pub mod frame;
 pub mod theme;
 pub mod view;
 
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app --lib`
Expected: échec de compilation, `cannot find type 'Editor'` et `cannot find type 'Update'`.

- [ ] **Step 3: Écrire l'implémentation**

En tête de `crates/asciitect_app/src/editor.rs`:
```rust
//! The open document, and what the window knows about it besides the drawing.

use std::path::PathBuf;

use asciitect_core::{DocError, Document, Session};
use asciitect_io::default_font;

use crate::view::View;

/// Size of a new document, in cells.
pub const NEW_SIZE: (u32, u32) = (80, 25);

pub struct Editor {
    pub session: Session,
    pub view: View,
    /// The file the document was opened from or last saved to.
    pub path: Option<PathBuf>,
    /// `session.revision()` when the document was last saved; `None` if it never was.
    saved_revision: Option<u64>,
    /// The cell under the pointer while it is over the canvas.
    pub hover: Option<(i32, i32)>,
    /// Fit the zoom to the canvas area on the next frame.
    pub fit_pending: bool,
}

impl Editor {
    /// A document as it is on disk: nothing to save yet.
    pub fn new(doc: Document) -> Self {
        let session = Session::new(doc);
        let saved_revision = Some(session.revision());
        Self {
            session,
            view: View::default(),
            path: None,
            saved_revision,
            hover: None,
            fit_pending: true,
        }
    }

    /// An empty document with the built-in font.
    pub fn blank(cols: u32, rows: u32) -> Result<Self, DocError> {
        Ok(Self::new(Document::new(cols, rows, default_font())?))
    }

    /// A document restored from a backup: it has never been saved.
    pub fn recovered(doc: Document) -> Self {
        Self {
            saved_revision: None,
            ..Self::new(doc)
        }
    }

    pub fn is_modified(&self) -> bool {
        self.saved_revision != Some(self.session.revision())
    }

    /// Records that the document now matches the file at `path`.
    pub fn mark_saved(&mut self, path: PathBuf) {
        self.path = Some(path);
        self.saved_revision = Some(self.session.revision());
    }

    /// The file name without its extension, or "Untitled".
    pub fn name(&self) -> String {
        self.path
            .as_deref()
            .and_then(|path| path.file_stem())
            .map_or_else(
                || "Untitled".to_owned(),
                |stem| stem.to_string_lossy().into_owned(),
            )
    }

    /// The name, followed by a star while there are unsaved changes.
    pub fn title(&self) -> String {
        if self.is_modified() {
            format!("{} *", self.name())
        } else {
            self.name()
        }
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::blank(NEW_SIZE.0, NEW_SIZE.1).expect("the default size is valid")
    }
}
```

En tête de `crates/asciitect_app/src/frame.rs`:
```rust
//! What to send to the screen after an edit: the whole frame, or only what changed.

use asciitect_core::{Dirty, Document};
use asciitect_render::{Image, MAX_PIXELS, render_frame, render_region};

#[derive(Debug, PartialEq, Eq)]
pub enum Update {
    Nothing,
    /// Replaces the whole image.
    Full(Image),
    /// Replaces the pixels whose top-left corner is at `(x, y)`.
    Patch {
        x: u32,
        y: u32,
        image: Image,
    },
}

/// Size of a frame in pixels at scale 1, or `None` when it cannot be shown: more
/// pixels than the renderer allows, or a side longer than the largest texture.
pub fn frame_size(doc: &Document, max_side: u32) -> Option<(u32, u32)> {
    let width = u64::from(doc.cols()) * u64::from(doc.font.cell_w());
    let height = u64::from(doc.rows()) * u64::from(doc.font.cell_h());
    let fits = width <= u64::from(max_side)
        && height <= u64::from(max_side)
        && width * height <= MAX_PIXELS;
    fits.then_some((width as u32, height as u32))
}

/// The pixels to refresh for `dirty`, or `None` when the frame cannot be rendered.
pub fn update_for(doc: &Document, frame: usize, dirty: Dirty) -> Option<Update> {
    match dirty {
        Dirty::None => Some(Update::Nothing),
        Dirty::All => render_frame(doc, frame, 1).map(Update::Full),
        Dirty::Cells(rect) => Some(Update::Patch {
            x: rect.x * doc.font.cell_w(),
            y: rect.y * doc.font.cell_h(),
            image: render_region(doc, frame, rect, 1)?,
        }),
    }
}
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app --lib`
Expected: `test result: ok. 15 passed`. Le test `updates_keep_the_screen_equal_to_a_full_render` prouve que la somme des morceaux redonne exactement l'image complète, après traits, ligne, annulation, couleur de palette modifiée et remplissage.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_app
git commit -m "feat(app): editor state and partial screen updates"
```

---
### Task 5: Le canevas

La zone de dessin : la frame vit dans une texture que l'on ne met à jour que là où un geste
a changé quelque chose ; les gestes de la souris deviennent des appels à la `Session` ; la
molette zoome autour du pointeur ; le bouton du milieu, ou Espace avec le bouton gauche,
déplace la vue. Les tests pilotent la vraie fenêtre, sans écran.

**Files:**
- Create: `crates/asciitect_app/src/canvas.rs`, `crates/asciitect_app/tests/common/mod.rs`, `crates/asciitect_app/tests/canvas.rs`
- Modify: `crates/asciitect_app/Cargo.toml`, `crates/asciitect_app/src/lib.rs`, `crates/asciitect_app/src/app.rs`

**Interfaces:**
- Consumes: `Editor`, `frame_size`, `update_for`, `Update` (tâche 4) ; `View`, `fit`, `cell_at`, `cells_rect` (tâche 3) ; `Session::{pointer_down, pointer_drag, pointer_up, preview, selection_outline, accepts_text, text_cursor}`.
- Produces:
  - `canvas::TOO_LARGE: &str`, `canvas::Surface` (`Default`) avec `sync(&mut self, ctx, editor: &mut Editor) -> Option<(u32, u32)>`, et `canvas::show(ui, editor: &mut Editor, surface: &mut Surface)`.
  - Le canevas s'annonce aux tests sous le nom `"Canvas"`.
  - `App { pub editor: Editor, .. }` : les tests remplacent le document par ce champ.
  - Aides de test dans `tests/common/mod.rs` : `Window`, `window()`, `send`, `button`, `cell_center`, `drag`, `drag_points`, `click`, `char_at`, `painted`. Les tâches suivantes s'en servent.

Deux comportements d'egui 0.36.2 guident ce code ; ils viennent du prototype :
- `Sense::drag()` et non `Sense::click_and_drag()` : ce dernier ne déclare un glisser qu'après quelques points de mouvement et ne donne pour un simple clic qu'un `clicked`. Un appui et un relâchement arrivés dans la même image ne produisent aucun événement de glisser : le code les rattrape à part.
- Les panneaux prennent leur taille pendant la première passe ; l'ajustement du zoom attend donc la deuxième.

- [ ] **Step 1: Préparer les tests d'interface**

Dans `crates/asciitect_app/Cargo.toml`:
```diff
@@ -18,3 +18,6 @@ eframe = { version = "0.36.2", default-features = false, features = ["default_fo
 # Without its default features, eframe needs a window system named on Linux.
 [target.'cfg(target_os = "linux")'.dependencies]
 eframe = { version = "0.36.2", default-features = false, features = ["x11", "wayland"] }
+
+[dev-dependencies]
+egui_kittest = "0.36.2"
```

`crates/asciitect_app/tests/common/mod.rs`:
```rust
//! Drives the editor window without a screen: egui_kittest feeds it input events.
// Each test file uses its own subset of these helpers.
#![allow(dead_code)]

use asciitect_app::App;
use asciitect_app::editor::Editor;
use asciitect_app::view;
use eframe::egui::{Event, Modifiers, PointerButton, Pos2, Vec2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

pub type Window = Harness<'static, App>;

/// The window at its usual size, showing a blank 16 x 8 document.
pub fn window() -> Window {
    let mut app = App::new();
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = Harness::builder()
        .with_size(vec2(1240.0, 820.0))
        // Frames of a real screen, so two quick clicks make a double-click.
        .with_step_dt(1.0 / 60.0)
        // Animations, like smooth wheel scrolling, take a few frames to settle.
        .with_max_steps(60)
        .build_ui_state(|ui, app: &mut App| app.show(ui), app);
    window.run();
    window
}

/// Queues events, one frame each like a real mouse, and runs until the window is idle.
pub fn send(window: &mut Window, events: impl IntoIterator<Item = Event>) {
    for event in events {
        window.event(event);
    }
    window.run();
}

pub fn button(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// Screen center of a cell, from where the window drew the canvas.
pub fn cell_center(window: &Window, x: i32, y: i32) -> Pos2 {
    let area = window.get_by_label("Canvas").rect();
    let editor = &window.state().editor;
    let doc = editor.session.doc();
    let image_px = Vec2::new(
        (doc.cols() * doc.font.cell_w()) as f32,
        (doc.rows() * doc.font.cell_h()) as f32,
    );
    let image = editor
        .view
        .image_rect(area, image_px, window.ctx.pixels_per_point());
    view::cells_rect(image, doc.cols(), doc.rows(), x, y, 1, 1).center()
}

/// Presses the left button on the first cell, moves through the others, releases on the last.
pub fn drag(window: &mut Window, path: &[(i32, i32)]) {
    let points: Vec<Pos2> = path
        .iter()
        .map(|&(x, y)| cell_center(window, x, y))
        .collect();
    drag_points(window, &points);
}

/// The same gesture with screen positions, which may lie outside the canvas.
pub fn drag_points(window: &mut Window, points: &[Pos2]) {
    let (first, last) = (points[0], points[points.len() - 1]);
    let mut events = vec![
        Event::PointerMoved(first),
        button(first, PointerButton::Primary, true),
    ];
    events.extend(points[1..].iter().map(|&pos| Event::PointerMoved(pos)));
    events.push(button(last, PointerButton::Primary, false));
    send(window, events);
}

pub fn click(window: &mut Window, x: i32, y: i32) {
    drag(window, &[(x, y)]);
}

/// The character of the glyph drawn in a cell of the first layer and frame.
pub fn char_at(window: &Window, x: i32, y: i32) -> Option<char> {
    let doc = window.state().editor.session.doc();
    let ink = doc.cel(0, 0).unwrap().get(x, y)?.ink?;
    doc.font.get(ink.glyph)?.ch()
}

/// How many cells of the first layer and frame are not empty.
pub fn painted(window: &Window) -> usize {
    let doc = window.state().editor.session.doc();
    let cells = doc.cel(0, 0).unwrap().cells();
    cells.iter().filter(|cell| !cell.is_empty()).count()
}
```

`crates/asciitect_app/tests/canvas.rs`:
```rust
mod common;

use asciitect_app::canvas::TOO_LARGE;
use asciitect_app::editor::Editor;
use asciitect_core::{Document, Font, Tool};
use common::*;
use eframe::egui::{Event, Modifiers, MouseWheelUnit, PointerButton, TouchPhase, pos2, vec2};
use egui_kittest::kittest::Queryable;

#[test]
fn a_pencil_stroke_paints_every_cell_it_crosses_and_undoes_in_one_step() {
    let mut window = window();
    drag(&mut window, &[(2, 3), (3, 3), (6, 3)]);
    for x in 2..=6 {
        assert_eq!(char_at(&window, x, 3), Some('#'), "cell {x}, 3");
    }
    assert_eq!(painted(&window), 5);
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 0);
}

#[test]
fn a_click_paints_one_cell() {
    let mut window = window();
    click(&mut window, 6, 2);
    assert_eq!(painted(&window), 1);
    assert_eq!(char_at(&window, 6, 2), Some('#'));
}

#[test]
fn a_press_and_release_in_the_same_frame_still_paints() {
    let mut window = window();
    let pos = cell_center(&window, 7, 4);
    send(&mut window, [Event::PointerMoved(pos)]);
    window
        .input_mut()
        .events
        .push(button(pos, PointerButton::Primary, true));
    window
        .input_mut()
        .events
        .push(button(pos, PointerButton::Primary, false));
    window.step();
    assert_eq!(char_at(&window, 7, 4), Some('#'));
}

#[test]
fn the_line_tool_previews_while_dragging_and_draws_on_release() {
    let mut window = window();
    window.state_mut().editor.session.tool = Tool::Line;
    let (from, to) = (cell_center(&window, 1, 1), cell_center(&window, 5, 1));
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Primary, true),
            Event::PointerMoved(to),
        ],
    );
    assert_eq!(window.state().editor.session.preview().len(), 5);
    assert_eq!(painted(&window), 0, "nothing is drawn before release");
    send(&mut window, [button(to, PointerButton::Primary, false)]);
    assert_eq!(painted(&window), 5);
    assert!(window.state().editor.session.preview().is_empty());
}

#[test]
fn gestures_that_leave_the_canvas_are_clipped() {
    let mut window = window();
    let inside = cell_center(&window, 14, 6);
    drag_points(&mut window, &[inside, pos2(1235.0, 815.0)]);
    assert!(painted(&window) >= 1, "the stroke runs to the edge");
    window.state_mut().editor.session.undo();
    window.run();
    assert_eq!(painted(&window), 0, "the clipped stroke is one undo step");
    drag_points(&mut window, &[pos2(5.0, 5.0), pos2(8.0, 9.0)]);
    assert_eq!(
        painted(&window),
        0,
        "a press outside the canvas paints nothing"
    );
}

#[test]
fn the_wheel_zooms_around_the_pointer() {
    let mut window = window();
    let zoom = window.state().editor.view.zoom;
    let pos = cell_center(&window, 3, 2);
    let wheel = Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, 1.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
    };
    send(&mut window, [Event::PointerMoved(pos), wheel]);
    assert_eq!(window.state().editor.view.zoom, zoom + 1);
    assert_eq!(
        window.state().editor.hover,
        Some((3, 2)),
        "same cell under the pointer"
    );
}

#[test]
fn the_middle_button_pans() {
    let mut window = window();
    let from = cell_center(&window, 8, 4);
    let to = from + vec2(-40.0, 25.0);
    send(
        &mut window,
        [
            Event::PointerMoved(from),
            button(from, PointerButton::Middle, true),
            Event::PointerMoved(to),
            button(to, PointerButton::Middle, false),
        ],
    );
    assert_eq!(window.state().editor.view.pan, vec2(-40.0, 25.0));
    assert_eq!(painted(&window), 0, "panning does not paint");
}

#[test]
fn a_canvas_too_large_to_display_says_so() {
    let mut window = window();
    let doc = Document::new(1024, 1024, Font::new(16, 16).unwrap()).unwrap();
    window.state_mut().editor = Editor::new(doc);
    window.run();
    window.get_by_label(TOO_LARGE);
    drag_points(&mut window, &[pos2(600.0, 400.0), pos2(650.0, 420.0)]);
    assert_eq!(painted(&window), 0);
}
```

`crates/asciitect_app/src/canvas.rs` (le module de tests seul pour l'instant):
```rust
#[cfg(test)]
mod tests {
    use super::*;

    /// Takes the canvas texture changes egui would send to the graphics card.
    fn uploads(ctx: &egui::Context) -> Vec<(Option<[usize; 2]>, [usize; 2])> {
        let mut delta = ctx.tex_manager().write().take_delta();
        let found = delta
            .set
            .iter()
            // The default texture holds egui's own font.
            .filter(|(id, _)| **id != egui::TextureId::default())
            .flat_map(|(_, images)| images.iter())
            .map(|image| (image.pos, image.image.size()))
            .collect();
        delta.clear();
        found
    }

    #[test]
    fn the_texture_gets_the_whole_frame_then_only_what_changed() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        let mut surface = Surface::default();
        assert_eq!(surface.sync(&ctx, &mut editor), Some((48, 32)));
        assert_eq!(uploads(&ctx), vec![(None, [48, 32])]);
        editor.session.pointer_down(2, 1);
        editor.session.pointer_up(2, 1);
        surface.sync(&ctx, &mut editor);
        assert_eq!(uploads(&ctx), vec![(Some([16, 8]), [8, 8])]);
        surface.sync(&ctx, &mut editor);
        assert_eq!(uploads(&ctx), vec![], "nothing changed");
    }

    #[test]
    fn a_new_document_replaces_the_whole_texture() {
        let ctx = egui::Context::default();
        let mut editor = Editor::blank(6, 4).unwrap();
        let mut surface = Surface::default();
        surface.sync(&ctx, &mut editor);
        uploads(&ctx);
        editor = Editor::blank(3, 2).unwrap();
        assert_eq!(surface.sync(&ctx, &mut editor), Some((24, 16)));
        assert_eq!(uploads(&ctx), vec![(None, [24, 16])]);
    }

    #[test]
    fn a_frame_too_large_for_the_graphics_card_is_not_uploaded() {
        let ctx = egui::Context::default();
        // 2048 x 2048 is the largest texture egui assumes before a window reports its own.
        let mut editor = Editor::blank(257, 1).unwrap();
        let mut surface = Surface::default();
        assert_eq!(surface.sync(&ctx, &mut editor), None);
        assert_eq!(uploads(&ctx), vec![]);
    }
}
```

Dans `crates/asciitect_app/src/lib.rs`:
```diff
@@ -2,6 +2,7 @@
 //! this crate turns gestures into session calls and shows the result.
 
 mod app;
+pub mod canvas;
 pub mod editor;
 pub mod frame;
 pub mod theme;
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: échec de compilation, `cannot find type 'Surface'` et `no field 'editor' on type 'App'`.

- [ ] **Step 3: Écrire le canevas**

En tête de `crates/asciitect_app/src/canvas.rs`:
```rust
//! The drawing area: shows the current frame and turns pointer gestures into session calls.

use asciitect_core::Dirty;
use asciitect_render::Image;
use eframe::egui::{
    self, Color32, CursorIcon, Event, Key, PointerButton, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, TextureHandle, TextureOptions, Ui, Vec2, WidgetInfo, WidgetType, pos2,
};

use crate::editor::Editor;
use crate::frame::{Update, frame_size, update_for};
use crate::theme;
use crate::view::{self, View};

/// Shown instead of a canvas whose image would not fit on the graphics card.
pub const TOO_LARGE: &str = "This canvas is too large to display. It can still be saved.";

/// The current frame as a texture, kept in step with the session.
#[derive(Default)]
pub struct Surface {
    texture: Option<TextureHandle>,
    /// Image size in pixels when the texture was last filled.
    size: Option<(u32, u32)>,
}

impl Surface {
    /// Uploads what changed since the last call. Returns the image size in pixels,
    /// or `None` when the frame is too large to display.
    pub fn sync(&mut self, ctx: &egui::Context, editor: &mut Editor) -> Option<(u32, u32)> {
        let max_side = u32::try_from(ctx.input(|i| i.max_texture_side)).unwrap_or(u32::MAX);
        let dirty = editor.session.take_dirty();
        let doc = editor.session.doc();
        let Some(size) = frame_size(doc, max_side) else {
            self.texture = None;
            self.size = None;
            return None;
        };
        // A first texture, or a canvas of another size, needs the whole image.
        let dirty = if self.texture.is_none() || self.size != Some(size) {
            Dirty::All
        } else {
            dirty
        };
        self.size = Some(size);
        match update_for(doc, editor.session.frame(), dirty) {
            Some(Update::Full(image)) => match &mut self.texture {
                Some(texture) => texture.set(color_image(&image), TextureOptions::NEAREST),
                None => {
                    let image = color_image(&image);
                    let texture = ctx.load_texture("canvas", image, TextureOptions::NEAREST);
                    self.texture = Some(texture);
                }
            },
            Some(Update::Patch { x, y, image }) => {
                if let Some(texture) = &mut self.texture {
                    let at = [x as usize, y as usize];
                    texture.set_partial(at, color_image(&image), TextureOptions::NEAREST);
                }
            }
            Some(Update::Nothing) | None => {}
        }
        Some(size)
    }
}

fn color_image(image: &Image) -> egui::ColorImage {
    let size = [image.width as usize, image.height as usize];
    egui::ColorImage::from_rgba_unmultiplied(size, &image.rgba)
}

/// Shows the canvas in the rest of `ui` and forwards gestures to the session.
pub fn show(ui: &mut Ui, editor: &mut Editor, surface: &mut Surface) {
    let Some((width, height)) = surface.sync(ui.ctx(), editor) else {
        editor.hover = None;
        ui.centered_and_justified(|ui| ui.label(TOO_LARGE));
        return;
    };
    let (area, response) = ui.allocate_exact_size(ui.available_size(), Sense::drag());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, "Canvas"));
    let ppp = ui.ctx().pixels_per_point();
    let image_px = Vec2::new(width as f32, height as f32);
    // Panels settle their sizes during the first pass: fit once the canvas area is final.
    if editor.fit_pending && ui.ctx().cumulative_pass_nr() > 0 {
        editor.view = View {
            zoom: view::fit(area.size(), image_px, ppp),
            pan: Vec2::ZERO,
        };
        editor.fit_pending = false;
    }
    let panning = zoom_and_pan(ui, &response, editor, area, image_px, ppp);
    let image = editor.view.image_rect(area, image_px, ppp);
    let (cols, rows) = (editor.session.doc().cols(), editor.session.doc().rows());
    editor.hover = response
        .hover_pos()
        .map(|pos| view::cell_at(image, cols, rows, pos));
    if !panning {
        gestures(ui, &response, editor, image);
    }
    if response.hovered() {
        let icon = if panning {
            CursorIcon::Grabbing
        } else {
            CursorIcon::Crosshair
        };
        ui.ctx().set_cursor_icon(icon);
    }
    paint(&ui.painter_at(area), area, image, editor, surface);
}

/// Wheel zoom around the pointer; middle-button drag, or Space with the left button, pans.
/// Returns whether the pointer is panning.
fn zoom_and_pan(
    ui: &Ui,
    response: &Response,
    editor: &mut Editor,
    area: Rect,
    image_px: Vec2,
    ppp: f32,
) -> bool {
    if let Some(pointer) = response.hover_pos() {
        let steps: f32 = ui.input(|i| {
            i.events
                .iter()
                .map(|event| match event {
                    Event::MouseWheel { delta, .. } => delta.y.signum(),
                    _ => 0.0,
                })
                .sum()
        });
        if steps != 0.0 {
            let zoom = (i64::from(editor.view.zoom) + steps as i64).max(1);
            let zoom = u32::try_from(zoom).unwrap_or(u32::MAX);
            editor.view.zoom_to(zoom, pointer, area);
        }
    }
    let space = ui.input(|i| i.key_down(Key::Space)) && !editor.session.accepts_text();
    let panning = response.dragged_by(PointerButton::Middle)
        || (space && response.dragged_by(PointerButton::Primary));
    if panning {
        editor.view.pan += response.drag_delta();
    }
    editor.view.clamp_pan(area.size(), image_px, ppp);
    panning
}

/// Left-button press, drag and release become `pointer_down`, `pointer_drag` and `pointer_up`.
fn gestures(ui: &Ui, response: &Response, editor: &mut Editor, image: Rect) {
    let pos: Option<Pos2> = response
        .interact_pointer_pos()
        .or_else(|| ui.input(|i| i.pointer.latest_pos()));
    let Some(pos) = pos else {
        return;
    };
    let doc = editor.session.doc();
    let (x, y) = view::cell_at(image, doc.cols(), doc.rows(), pos);
    let session = &mut editor.session;
    if response.drag_started_by(PointerButton::Primary) {
        session.pointer_down(x, y);
    } else if response.dragged_by(PointerButton::Primary) {
        session.pointer_drag(x, y);
    }
    if response.drag_stopped_by(PointerButton::Primary) {
        session.pointer_up(x, y);
    } else if response.hovered()
        && ui.input(|i| i.pointer.primary_pressed() && i.pointer.primary_released())
    {
        // A press and release inside one frame: egui reports no drag at all.
        session.pointer_down(x, y);
        session.pointer_up(x, y);
    }
}

fn paint(painter: &egui::Painter, area: Rect, image: Rect, editor: &Editor, surface: &Surface) {
    painter.rect_filled(area, 0.0, theme::BG);
    // Transparent cells show the card color.
    painter.rect_filled(image, 0.0, theme::CARD);
    if let Some(texture) = &surface.texture {
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.image(texture.id(), image, uv, Color32::WHITE);
    }
    painter.rect_stroke(
        image,
        0.0,
        Stroke::new(1.0, theme::LINE),
        StrokeKind::Outside,
    );
    let session = &editor.session;
    let (cols, rows) = (session.doc().cols(), session.doc().rows());
    let cells = |x, y, w, h| view::cells_rect(image, cols, rows, x, y, w, h);
    for (x, y) in session.preview() {
        painter.rect_filled(cells(x, y, 1, 1), 0.0, theme::BLUE.gamma_multiply(0.5));
    }
    if let Some(outline) = session.selection_outline() {
        let rect = cells(outline.x, outline.y, outline.w, outline.h);
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, theme::BLUE),
            StrokeKind::Outside,
        );
    }
    if let Some(cursor) = session.text_cursor().filter(|_| session.accepts_text()) {
        let rect = cells(cursor.x, cursor.y, 1, 1);
        painter.rect_stroke(rect, 0.0, Stroke::new(2.0, theme::BLUE), StrokeKind::Inside);
    }
    if let Some((x, y)) = editor.hover {
        let rect = cells(x, y, 1, 1);
        painter.rect_stroke(rect, 0.0, Stroke::new(1.0, theme::DIM), StrokeKind::Inside);
    }
}
```

Dans `crates/asciitect_app/src/app.rs`, la fenêtre porte l'éditeur et montre le canevas au centre:
```diff
@@ -2,6 +2,9 @@
 
 use eframe::egui::{self, Ui};
 
+use crate::canvas::{self, Surface};
+use crate::editor::Editor;
+
 /// Width of the tools and colors panel, in points.
 const TOOLS_WIDTH: f32 = 184.0;
 
@@ -10,7 +13,10 @@ const GLYPHS_WIDTH: f32 = 220.0;
 
 /// The editor window. `show` draws all of it, so tests drive it without a window.
 #[derive(Default)]
-pub struct App {}
+pub struct App {
+    pub editor: Editor,
+    surface: Surface,
+}
 
 impl App {
     pub fn new() -> Self {
@@ -27,7 +33,9 @@ impl App {
         egui::Panel::right("glyphs")
             .default_size(GLYPHS_WIDTH)
             .show(ui, |_ui| {});
-        egui::CentralPanel::default().show(ui, |_ui| {});
+        egui::CentralPanel::no_frame().show(ui, |ui| {
+            canvas::show(ui, &mut self.editor, &mut self.surface);
+        });
     }
 }
 
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: 18 tests unitaires, 8 tests `canvas` et le test `theme` passent.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add Cargo.lock crates/asciitect_app
git commit -m "feat(app): canvas with partial redraw, gestures, zoom and pan"
```

---
### Task 6: Icônes, raccourcis, barres et clavier

La table unique des raccourcis (elle sert au clavier et aux infobulles), les icônes dessinées
par code, la barre du haut (annuler, rétablir, nom du document, zoom), les boutons d'outils,
la barre d'état, et le routage du clavier : avec l'outil Texte et un curseur, les touches
écrivent dans le canevas ; sinon ce sont des raccourcis.

**Files:**
- Create: `crates/asciitect_app/src/shortcuts.rs`, `crates/asciitect_app/src/icons.rs`, `crates/asciitect_app/src/bars.rs`, `crates/asciitect_app/src/tools.rs`, `crates/asciitect_app/tests/commands.rs`
- Modify: `crates/asciitect_app/src/lib.rs`, `crates/asciitect_app/src/view.rs`, `crates/asciitect_app/src/app.rs`

**Interfaces:**
- Consumes: `Editor` (tâche 4), `canvas::show` (tâche 5), `Session::{undo, redo, cut, copy, paste, delete_selection, select_all, clear_selection, accepts_text, type_char, text_newline, text_backspace, end_text}`.
- Produces:
  - `shortcuts::Action` (19 actions, `Action::ALL`), `Action::{label, binding, tool, tip}`, `shortcuts::Binding { key, command, shift }`, `shortcuts::describe(binding) -> String`, `shortcuts::resolve(key, modifiers) -> Option<Action>`.
  - `icons::Icon` (`Icon::ALL`), `icons::button(ui, icon, name, tip, selected, enabled) -> Response`, `icons::paint(painter, rect, icon, color)`.
  - `bars::action_button`, `bars::top(ui, editor) -> Option<Action>`, `bars::status(ui, editor)`, `tools::show(ui, editor) -> Option<Action>` (privés à la crate).
  - `View::zoom_centered(&mut self, zoom: u32)`.
  - `App::perform(&mut self, action: Action)`.
  - Les boutons s'annoncent aux tests sous le libellé de leur action (`"Undo"`, `"Eraser"`, `"Zoom in"`…).

egui 0.36.2 envoie Ctrl+C, Ctrl+X et Ctrl+V sous forme d'événements `Copy`, `Cut` et `Paste`, sans événement de touche : le clavier les traite à part. Un vrai Ctrl allume à la fois `ctrl` et `command` ; la table compare `command`, qui vaut Cmd sur Mac.

- [ ] **Step 1: Écrire les tests qui échouent**

`crates/asciitect_app/src/shortcuts.rs` (le module de tests seul pour l'instant):
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_actions_share_a_key() {
        for (index, action) in Action::ALL.iter().enumerate() {
            for other in &Action::ALL[index + 1..] {
                let same = action.binding().is_some() && action.binding() == other.binding();
                assert!(!same, "{action:?} and {other:?}");
            }
        }
    }

    #[test]
    fn every_tool_has_an_action() {
        let tools: Vec<Tool> = Action::ALL.iter().filter_map(|a| a.tool()).collect();
        for tool in [
            Tool::Pencil,
            Tool::Eraser,
            Tool::Line,
            Tool::Rect,
            Tool::Fill,
            Tool::Picker,
            Tool::Select,
            Tool::Text,
        ] {
            assert!(tools.contains(&tool), "{tool:?}");
        }
    }

    #[test]
    fn modifiers_must_match_exactly() {
        assert_eq!(resolve(Key::Z, Modifiers::COMMAND), Some(Action::Undo));
        assert_eq!(resolve(Key::Z, Modifiers::NONE), None);
        assert_eq!(resolve(Key::B, Modifiers::NONE), Some(Action::Pencil));
        assert_eq!(resolve(Key::B, Modifiers::COMMAND), None);
        assert_eq!(resolve(Key::B, Modifiers::SHIFT), None);
        assert_eq!(resolve(Key::B, Modifiers::ALT), None);
        let real_ctrl = Modifiers::CTRL | Modifiers::COMMAND;
        assert_eq!(resolve(Key::Y, real_ctrl), Some(Action::Redo));
    }

    #[test]
    fn tooltips_name_the_action_and_its_key() {
        assert_eq!(Action::Undo.tip(), "Undo · Ctrl+Z");
        assert_eq!(Action::Pencil.tip(), "Pencil · B");
        assert_eq!(Action::ZoomIn.tip(), "Zoom in · =");
        let save_as = Binding {
            key: Key::S,
            command: true,
            shift: true,
        };
        assert_eq!(describe(save_as), "Ctrl+Shift+S");
    }
}
```

`crates/asciitect_app/src/icons.rs` (le module de tests seul pour l'instant):
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_draws_something() {
        for icon in Icon::ALL {
            let ctx = egui::Context::default();
            let output = ctx.run_ui(egui::RawInput::default(), |ui| {
                paint(
                    ui.painter(),
                    Rect::from_min_size(Pos2::ZERO, vec2(32.0, 32.0)),
                    icon,
                    theme::TEXT,
                );
            });
            let drawn = output.shapes.len();
            // Nothing goes to a graphics card here: drop the texture changes explicitly.
            output.drop_without_applying_deltas();
            assert!(drawn > 0, "{icon:?} is blank");
        }
    }
}
```

`crates/asciitect_app/tests/commands.rs`:
```rust
mod common;

use asciitect_core::Tool;
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn key(window: &mut Window, key: Key) {
    window.key_press(key);
    window.run();
}

fn ctrl(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::COMMAND, key);
    window.run();
}

fn tool(window: &Window) -> Tool {
    window.state().editor.session.tool
}

#[test]
fn tool_buttons_and_keys_choose_the_tool() {
    let mut window = window();
    press(&mut window, "Eraser");
    assert_eq!(tool(&window), Tool::Eraser);
    press(&mut window, "Rectangle");
    assert_eq!(tool(&window), Tool::Rect);
    key(&mut window, Key::G);
    assert_eq!(tool(&window), Tool::Fill);
    key(&mut window, Key::B);
    assert_eq!(tool(&window), Tool::Pencil);
}

#[test]
fn undo_and_redo_work_from_buttons_and_keys() {
    let mut window = window();
    click(&mut window, 2, 2);
    press(&mut window, "Undo");
    assert_eq!(painted(&window), 0);
    ctrl(&mut window, Key::Y);
    assert_eq!(painted(&window), 1);
    ctrl(&mut window, Key::Z);
    assert_eq!(painted(&window), 0);
    press(&mut window, "Redo");
    assert_eq!(painted(&window), 1);
}

#[test]
fn typed_text_goes_to_the_canvas_not_to_the_shortcuts() {
    let mut window = window();
    key(&mut window, Key::T);
    click(&mut window, 1, 1);
    // A real key press sends both the key and the character it types.
    window.key_press(Key::B);
    send(&mut window, [Event::Text("b".into())]);
    assert_eq!(
        tool(&window),
        Tool::Text,
        "B typed a letter, it did not pick the pencil"
    );
    assert_eq!(char_at(&window, 1, 1), Some('b'));
    key(&mut window, Key::Enter);
    let cursor = window.state().editor.session.text_cursor().unwrap();
    assert_eq!((cursor.x, cursor.y), (1, 2));
    key(&mut window, Key::Escape);
    assert!(!window.state().editor.session.accepts_text());
    key(&mut window, Key::B);
    assert_eq!(
        tool(&window),
        Tool::Pencil,
        "after Escape, keys are shortcuts again"
    );
}

#[test]
fn copy_and_paste_follow_the_pointer() {
    let mut window = window();
    click(&mut window, 1, 1);
    ctrl(&mut window, Key::A);
    send(&mut window, [Event::Copy]);
    let target = cell_center(&window, 5, 3);
    send(
        &mut window,
        [Event::PointerMoved(target), Event::Paste(String::new())],
    );
    assert_eq!(
        char_at(&window, 6, 4),
        Some('#'),
        "the copy lands under the pointer"
    );
    assert_eq!(painted(&window), 2);
}

#[test]
fn delete_and_escape_act_on_the_selection() {
    let mut window = window();
    click(&mut window, 1, 1);
    ctrl(&mut window, Key::A);
    key(&mut window, Key::Delete);
    assert_eq!(painted(&window), 0);
    assert!(window.state().editor.session.selection().is_some());
    key(&mut window, Key::Escape);
    assert!(window.state().editor.session.selection().is_none());
}

#[test]
fn the_zoom_follows_its_buttons_and_keys() {
    let mut window = window();
    let fitted = window.state().editor.view.zoom;
    press(&mut window, "Zoom in");
    assert_eq!(window.state().editor.view.zoom, fitted + 1);
    key(&mut window, Key::Minus);
    assert_eq!(window.state().editor.view.zoom, fitted);
    key(&mut window, Key::Equals);
    press(&mut window, "Fit to window");
    assert_eq!(window.state().editor.view.zoom, fitted);
}

#[test]
fn the_status_bar_shows_the_size_and_the_cell_under_the_pointer() {
    let mut window = window();
    window.get_by_label("16 × 8 cells");
    let pos = cell_center(&window, 3, 2);
    send(&mut window, [Event::PointerMoved(pos)]);
    window.get_by_label("3, 2");
}
```

Dans `crates/asciitect_app/src/view.rs`, la méthode et son test (la méthode est utilisée dès l'étape 3):
```diff
@@ -44,6 +44,13 @@ impl View {
         self.zoom = zoom;
     }
 
+    /// Changes the zoom around the center of the canvas area.
+    pub fn zoom_centered(&mut self, zoom: u32) {
+        let zoom = zoom.clamp(1, MAX_ZOOM);
+        self.pan *= zoom as f32 / self.zoom as f32;
+        self.zoom = zoom;
+    }
+
     /// Keeps part of the image in sight.
     pub fn clamp_pan(&mut self, area: Vec2, image_px: Vec2, pixels_per_point: f32) {
         let size = image_px * (self.zoom as f32 / pixels_per_point);
@@ -174,6 +181,30 @@ mod tests {
         assert_eq!(view.zoom, MAX_ZOOM);
     }
 
+    #[test]
+    fn zooming_from_the_buttons_keeps_the_center() {
+        let mut view = View {
+            zoom: 2,
+            pan: vec2(10.0, -6.0),
+        };
+        view.zoom_centered(4);
+        assert_eq!(
+            view,
+            View {
+                zoom: 4,
+                pan: vec2(20.0, -12.0)
+            }
+        );
+        view.zoom_centered(0);
+        assert_eq!(
+            view,
+            View {
+                zoom: 1,
+                pan: vec2(5.0, -3.0)
+            }
+        );
+    }
+
     #[test]
     fn fit_is_the_largest_zoom_that_shows_everything() {
         assert_eq!(fit(vec2(400.0, 300.0), IMAGE, 1.0), 6);
```

Dans `crates/asciitect_app/src/lib.rs`:
```diff
@@ -2,10 +2,14 @@
 //! this crate turns gestures into session calls and shows the result.
 
 mod app;
+mod bars;
 pub mod canvas;
 pub mod editor;
 pub mod frame;
+pub mod icons;
+pub mod shortcuts;
 pub mod theme;
+mod tools;
 pub mod view;
 
 pub use app::App;
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: échec de compilation, `cannot find type 'Action'`, `cannot find type 'Icon'` et modules `bars`, `tools` introuvables.

- [ ] **Step 3: Écrire la table, les icônes, les barres et le clavier**

En tête de `crates/asciitect_app/src/shortcuts.rs`:
```rust
//! The one table of keyboard shortcuts. Key dispatch and tooltips both read it.

use asciitect_core::Tool;
use eframe::egui::{Key, Modifiers};

/// Everything a button or a key can ask the window to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Delete,
    SelectAll,
    Deselect,
    ZoomIn,
    ZoomOut,
    ZoomFit,
    Pencil,
    Eraser,
    Line,
    Rect,
    Fill,
    Picker,
    Select,
    Text,
}

/// A key, with or without Ctrl (Cmd on a Mac) and Shift.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub key: Key,
    pub command: bool,
    pub shift: bool,
}

const fn plain(key: Key) -> Option<Binding> {
    Some(Binding {
        key,
        command: false,
        shift: false,
    })
}

const fn ctrl(key: Key) -> Option<Binding> {
    Some(Binding {
        key,
        command: true,
        shift: false,
    })
}

impl Action {
    pub const ALL: [Action; 19] = [
        Self::Undo,
        Self::Redo,
        Self::Cut,
        Self::Copy,
        Self::Paste,
        Self::Delete,
        Self::SelectAll,
        Self::Deselect,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::ZoomFit,
        Self::Pencil,
        Self::Eraser,
        Self::Line,
        Self::Rect,
        Self::Fill,
        Self::Picker,
        Self::Select,
        Self::Text,
    ];

    /// The name shown in tooltips; buttons are found by it in tests.
    pub fn label(self) -> &'static str {
        match self {
            Self::Undo => "Undo",
            Self::Redo => "Redo",
            Self::Cut => "Cut",
            Self::Copy => "Copy",
            Self::Paste => "Paste",
            Self::Delete => "Delete selection",
            Self::SelectAll => "Select all",
            Self::Deselect => "Deselect",
            Self::ZoomIn => "Zoom in",
            Self::ZoomOut => "Zoom out",
            Self::ZoomFit => "Fit to window",
            Self::Pencil => "Pencil",
            Self::Eraser => "Eraser",
            Self::Line => "Line",
            Self::Rect => "Rectangle",
            Self::Fill => "Fill",
            Self::Picker => "Color picker",
            Self::Select => "Select",
            Self::Text => "Text",
        }
    }

    pub fn binding(self) -> Option<Binding> {
        match self {
            Self::Undo => ctrl(Key::Z),
            Self::Redo => ctrl(Key::Y),
            Self::Cut => ctrl(Key::X),
            Self::Copy => ctrl(Key::C),
            Self::Paste => ctrl(Key::V),
            Self::Delete => plain(Key::Delete),
            Self::SelectAll => ctrl(Key::A),
            Self::Deselect => plain(Key::Escape),
            Self::ZoomIn => plain(Key::Equals),
            Self::ZoomOut => plain(Key::Minus),
            Self::ZoomFit => plain(Key::F),
            Self::Pencil => plain(Key::B),
            Self::Eraser => plain(Key::E),
            Self::Line => plain(Key::L),
            Self::Rect => plain(Key::U),
            Self::Fill => plain(Key::G),
            Self::Picker => plain(Key::I),
            Self::Select => plain(Key::M),
            Self::Text => plain(Key::T),
        }
    }

    pub fn tool(self) -> Option<Tool> {
        match self {
            Self::Pencil => Some(Tool::Pencil),
            Self::Eraser => Some(Tool::Eraser),
            Self::Line => Some(Tool::Line),
            Self::Rect => Some(Tool::Rect),
            Self::Fill => Some(Tool::Fill),
            Self::Picker => Some(Tool::Picker),
            Self::Select => Some(Tool::Select),
            Self::Text => Some(Tool::Text),
            _ => None,
        }
    }

    /// "Label · Shortcut", or just the label when the action has no key.
    pub fn tip(self) -> String {
        match self.binding() {
            Some(binding) => format!("{} · {}", self.label(), describe(binding)),
            None => self.label().to_owned(),
        }
    }
}

/// How a binding is written in tooltips, e.g. "Ctrl+Shift+S".
pub fn describe(binding: Binding) -> String {
    let mut text = String::new();
    if binding.command {
        text.push_str("Ctrl+");
    }
    if binding.shift {
        text.push_str("Shift+");
    }
    text.push_str(binding.key.symbol_or_name());
    text
}

/// The action bound to a key press. Ctrl and Shift must match exactly; Alt never matches.
pub fn resolve(key: Key, modifiers: Modifiers) -> Option<Action> {
    if modifiers.alt {
        return None;
    }
    let pressed = Binding {
        key,
        command: modifiers.command,
        shift: modifiers.shift,
    };
    Action::ALL
        .into_iter()
        .find(|action| action.binding() == Some(pressed))
}
```

En tête de `crates/asciitect_app/src/icons.rs`:
```rust
//! Monochrome icons drawn by code with 1.5-point strokes: no icon font, no image file.

use eframe::egui::{
    self, Color32, CursorIcon, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, WidgetType, vec2,
};

use crate::theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Undo,
    Redo,
    ZoomIn,
    ZoomOut,
    Fit,
    Pencil,
    Eraser,
    Line,
    Rect,
    Fill,
    Picker,
    Select,
    Text,
}

impl Icon {
    pub const ALL: [Icon; 13] = [
        Self::Undo,
        Self::Redo,
        Self::ZoomIn,
        Self::ZoomOut,
        Self::Fit,
        Self::Pencil,
        Self::Eraser,
        Self::Line,
        Self::Rect,
        Self::Fill,
        Self::Picker,
        Self::Select,
        Self::Text,
    ];
}

/// A 32 x 32 icon button. `name` is its accessible name, `tip` its tooltip.
/// The accent marks the hovered and the selected button.
pub fn button(
    ui: &mut Ui,
    icon: Icon,
    name: &str,
    tip: &str,
    selected: bool,
    enabled: bool,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(32.0, 32.0), sense);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, name));
    if ui.is_rect_visible(rect) {
        if selected || response.hovered() {
            ui.painter().rect_filled(rect, 6.0, theme::CARD2);
        }
        let color = if !enabled {
            theme::DIM.linear_multiply(0.4)
        } else if selected || response.hovered() {
            theme::BLUE
        } else {
            theme::TEXT
        };
        paint(ui.painter(), rect, icon, color);
    }
    let response = if enabled {
        response.on_hover_cursor(CursorIcon::PointingHand)
    } else {
        response
    };
    response.on_hover_text(tip)
}

/// Draws an icon centered in `rect`, within about 10 points of the center.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let center = rect.center();
    let stroke = Stroke::new(1.5, color);
    let at = |x: f32, y: f32| center + vec2(x, y);
    let line = |points: &[(f32, f32)]| {
        let points: Vec<Pos2> = points.iter().map(|&(x, y)| at(x, y)).collect();
        painter.add(egui::Shape::line(points, stroke));
    };
    match icon {
        Icon::Undo => {
            line(&[(-4.0, -7.0), (-9.0, -2.0), (-4.0, 3.0)]);
            line(&[
                (-9.0, -2.0),
                (3.0, -2.0),
                (7.0, 1.0),
                (7.0, 5.0),
                (4.0, 8.0),
                (-1.0, 8.0),
            ]);
        }
        Icon::Redo => {
            line(&[(4.0, -7.0), (9.0, -2.0), (4.0, 3.0)]);
            line(&[
                (9.0, -2.0),
                (-3.0, -2.0),
                (-7.0, 1.0),
                (-7.0, 5.0),
                (-4.0, 8.0),
                (1.0, 8.0),
            ]);
        }
        Icon::ZoomIn | Icon::ZoomOut => {
            painter.circle_stroke(at(-2.0, -2.0), 6.5, stroke);
            line(&[(3.0, 3.0), (8.0, 8.0)]);
            line(&[(-5.0, -2.0), (1.0, -2.0)]);
            if icon == Icon::ZoomIn {
                line(&[(-2.0, -5.0), (-2.0, 1.0)]);
            }
        }
        Icon::Fit => {
            line(&[(-8.0, -4.0), (-8.0, -8.0), (-4.0, -8.0)]);
            line(&[(4.0, -8.0), (8.0, -8.0), (8.0, -4.0)]);
            line(&[(8.0, 4.0), (8.0, 8.0), (4.0, 8.0)]);
            line(&[(-4.0, 8.0), (-8.0, 8.0), (-8.0, 4.0)]);
        }
        Icon::Pencil => {
            line(&[
                (-8.0, 8.0),
                (-7.0, 3.0),
                (4.0, -8.0),
                (8.0, -4.0),
                (-3.0, 7.0),
                (-8.0, 8.0),
            ]);
            line(&[(1.0, -5.0), (5.0, -1.0)]);
        }
        Icon::Eraser => {
            line(&[
                (-3.0, 8.0),
                (-8.0, 3.0),
                (2.0, -7.0),
                (7.0, -2.0),
                (-3.0, 8.0),
            ]);
            line(&[(-4.0, -1.0), (1.0, 4.0)]);
            line(&[(-3.0, 8.0), (8.0, 8.0)]);
        }
        Icon::Line => {
            line(&[(-7.0, 7.0), (7.0, -7.0)]);
            painter.circle_filled(at(-7.0, 7.0), 2.0, color);
            painter.circle_filled(at(7.0, -7.0), 2.0, color);
        }
        Icon::Rect => {
            let square = Rect::from_center_size(center, vec2(16.0, 12.0));
            painter.rect_stroke(square, 1.0, stroke, StrokeKind::Middle);
        }
        Icon::Fill => {
            line(&[
                (-8.0, 0.0),
                (-1.0, -7.0),
                (6.0, 0.0),
                (-1.0, 7.0),
                (-8.0, 0.0),
            ]);
            line(&[(-4.0, -4.0), (-7.0, -7.0)]);
            painter.circle_filled(at(8.0, 6.0), 1.8, color);
        }
        Icon::Picker => {
            line(&[
                (-8.0, 8.0),
                (-8.0, 5.0),
                (2.0, -5.0),
                (5.0, -2.0),
                (-5.0, 8.0),
                (-8.0, 8.0),
            ]);
            line(&[(0.0, -7.0), (7.0, 0.0)]);
            painter.circle_stroke(at(5.5, -5.5), 2.5, stroke);
        }
        Icon::Select => {
            let (left, top, right, bottom) = (-8.0, -6.0, 8.0, 6.0);
            let mut x = left;
            while x < right {
                let end = (x + 3.0_f32).min(right);
                line(&[(x, top), (end, top)]);
                line(&[(x, bottom), (end, bottom)]);
                x += 5.0;
            }
            let mut y = top;
            while y < bottom {
                let end = (y + 3.0_f32).min(bottom);
                line(&[(left, y), (left, end)]);
                line(&[(right, y), (right, end)]);
                y += 5.0;
            }
        }
        Icon::Text => {
            line(&[(-7.0, -6.0), (-7.0, -8.0), (7.0, -8.0), (7.0, -6.0)]);
            line(&[(0.0, -8.0), (0.0, 8.0)]);
            line(&[(-3.0, 8.0), (3.0, 8.0)]);
        }
    }
}
```

`crates/asciitect_app/src/bars.rs`:
```rust
//! The bar above the canvas and the status line below it.

use eframe::egui::{self, Ui};

use crate::editor::Editor;
use crate::icons::{self, Icon};
use crate::shortcuts::Action;

/// An icon button for an action: named by the action's label, with its shortcut in the tooltip.
pub fn action_button(
    ui: &mut Ui,
    icon: Icon,
    action: Action,
    selected: bool,
    enabled: bool,
) -> bool {
    icons::button(ui, icon, action.label(), &action.tip(), selected, enabled).clicked()
}

/// Undo and redo, the document name, then the zoom on the right. Returns the clicked action.
pub fn top(ui: &mut Ui, editor: &Editor) -> Option<Action> {
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let session = &editor.session;
        for (icon, action, enabled) in [
            (Icon::Undo, Action::Undo, session.can_undo()),
            (Icon::Redo, Action::Redo, session.can_redo()),
        ] {
            if action_button(ui, icon, action, false, enabled) {
                clicked = Some(action);
            }
        }
        ui.separator();
        ui.label(egui::RichText::new(editor.title()).strong());
        // Right to left: the first button added is the rightmost.
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for (icon, action) in [(Icon::Fit, Action::ZoomFit), (Icon::ZoomIn, Action::ZoomIn)] {
                if action_button(ui, icon, action, false, true) {
                    clicked = Some(action);
                }
            }
            ui.label(format!("{}×", editor.view.zoom));
            if action_button(ui, Icon::ZoomOut, Action::ZoomOut, false, true) {
                clicked = Some(Action::ZoomOut);
            }
        });
    });
    clicked
}

/// Canvas size and the cell under the pointer.
pub fn status(ui: &mut Ui, editor: &Editor) {
    ui.horizontal(|ui| {
        let doc = editor.session.doc();
        ui.weak(format!("{} × {} cells", doc.cols(), doc.rows()));
        if let Some((x, y)) = editor.hover {
            ui.separator();
            ui.weak(format!("{x}, {y}"));
        }
    });
}
```

`crates/asciitect_app/src/tools.rs`:
```rust
//! The tool buttons.

use eframe::egui::{self, Ui};

use crate::bars::action_button;
use crate::editor::Editor;
use crate::icons::Icon;
use crate::shortcuts::Action;

const TOOLS: [(Icon, Action); 8] = [
    (Icon::Pencil, Action::Pencil),
    (Icon::Eraser, Action::Eraser),
    (Icon::Line, Action::Line),
    (Icon::Rect, Action::Rect),
    (Icon::Fill, Action::Fill),
    (Icon::Picker, Action::Picker),
    (Icon::Select, Action::Select),
    (Icon::Text, Action::Text),
];

/// Four tools per row; the current one is highlighted. Returns the clicked tool's action.
pub fn show(ui: &mut Ui, editor: &Editor) -> Option<Action> {
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
        for (icon, action) in TOOLS {
            let selected = action.tool() == Some(editor.session.tool);
            if action_button(ui, icon, action, selected, true) {
                clicked = Some(action);
            }
        }
    });
    clicked
}
```

`crates/asciitect_app/src/app.rs` en entier:
```rust
//! The editor window: panels around the canvas, and what buttons and keys do.

use eframe::egui::{self, Event, Key, Ui};

use crate::canvas::{self, Surface};
use crate::editor::Editor;
use crate::shortcuts::{self, Action};
use crate::{bars, tools};

/// Width of the tools and colors panel, in points.
const TOOLS_WIDTH: f32 = 184.0;

/// Starting width of the glyph panel, in points.
const GLYPHS_WIDTH: f32 = 220.0;

/// The editor window. `show` draws all of it, so tests drive it without a window.
#[derive(Default)]
pub struct App {
    pub editor: Editor,
    surface: Surface,
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.keyboard(ui.ctx());
        let mut clicked = None;
        egui::Panel::top("top_bar").show(ui, |ui| {
            clicked = clicked.or(bars::top(ui, &self.editor));
        });
        egui::Panel::bottom("status_bar").show(ui, |ui| bars::status(ui, &self.editor));
        egui::Panel::left("tools")
            .exact_size(TOOLS_WIDTH)
            .resizable(false)
            .show(ui, |ui| {
                clicked = clicked.or(tools::show(ui, &self.editor));
            });
        egui::Panel::right("glyphs")
            .default_size(GLYPHS_WIDTH)
            .show(ui, |_ui| {});
        egui::CentralPanel::no_frame().show(ui, |ui| {
            canvas::show(ui, &mut self.editor, &mut self.surface);
        });
        if let Some(action) = clicked {
            self.perform(action);
        }
    }

    /// Does what a button or a shortcut asks.
    pub fn perform(&mut self, action: Action) {
        let editor = &mut self.editor;
        if let Some(tool) = action.tool() {
            editor.session.tool = tool;
            return;
        }
        let session = &mut editor.session;
        match action {
            Action::Undo => session.undo(),
            Action::Redo => session.redo(),
            Action::Cut => session.cut(),
            Action::Copy => session.copy(),
            Action::Paste => {
                // Under the pointer, else where the selection is, else the top-left corner.
                let at = editor
                    .hover
                    .or_else(|| {
                        session
                            .selection()
                            .map(|rect| (rect.x as i32, rect.y as i32))
                    })
                    .unwrap_or((0, 0));
                session.paste(at.0, at.1);
            }
            Action::Delete => session.delete_selection(),
            Action::SelectAll => session.select_all(),
            Action::Deselect => session.clear_selection(),
            Action::ZoomIn => editor.view.zoom_centered(editor.view.zoom + 1),
            Action::ZoomOut => editor
                .view
                .zoom_centered(editor.view.zoom.saturating_sub(1)),
            Action::ZoomFit => editor.fit_pending = true,
            Action::Pencil
            | Action::Eraser
            | Action::Line
            | Action::Rect
            | Action::Fill
            | Action::Picker
            | Action::Select
            | Action::Text => {} // Chosen above.
        }
    }

    /// Typed text goes to the canvas while the text tool has a cursor; other keys are shortcuts.
    fn keyboard(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for event in events {
            let typing = self.editor.session.accepts_text();
            match event {
                Event::Copy => self.perform(Action::Copy),
                Event::Cut => self.perform(Action::Cut),
                Event::Paste(_) => self.perform(Action::Paste),
                Event::Text(text) if typing => {
                    for ch in text.chars() {
                        self.editor.session.type_char(ch);
                    }
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if typing && !modifiers.command {
                        let session = &mut self.editor.session;
                        match key {
                            Key::Enter => session.text_newline(),
                            Key::Backspace => session.text_backspace(),
                            Key::Escape => session.end_text(),
                            _ => {}
                        }
                    } else if let Some(action) = shortcuts::resolve(key, modifiers) {
                        self.perform(action);
                    }
                }
                _ => {}
            }
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: 24 tests unitaires, 7 tests `commands`, 8 tests `canvas` et le test `theme` passent.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_app
git commit -m "feat(app): shortcut table, icons, bars and keyboard routing"
```

---
### Task 7: La palette et la planche de glyphes

Sous les outils, la couleur de trait et de fond du pinceau puis la palette du document :
clic pour le trait, clic droit pour le fond, double-clic pour modifier l'entrée, « + » pour
ajouter une couleur libre. À droite, la planche de glyphes : un clic met le glyphe sur le
pinceau. Modifier une entrée de palette recolore tout le dessin en une étape d'annulation.

**Files:**
- Create: `crates/asciitect_app/src/colors.rs`, `crates/asciitect_app/src/glyphs.rs`, `crates/asciitect_app/src/dialogs.rs`, `crates/asciitect_app/tests/colors.rs`
- Modify: `crates/asciitect_app/src/lib.rs`, `crates/asciitect_app/src/app.rs`

**Interfaces:**
- Consumes: `Session::{brush, add_color, set_palette_color}`, `Palette::{get, colors, len}`, `Font::{glyphs, cell_w, cell_h}`, `render_grid` (lot 1a) ; aides de `tests/common` (tâche 5).
- Produces:
  - `colors::ColorRequest { Edit(ColorId), Add }`, `colors::swatch_name(id) -> String` (`"Color 4"`), `colors::show(ui, editor) -> Option<ColorRequest>`.
  - `glyphs::NO_GLYPH`, `glyphs::glyph_name(glyph) -> String` (`"Glyph A"`), `glyphs::GlyphSheet` (`Default`), `glyphs::show(ui, editor, sheet)`.
  - `dialogs::Dialog::Color { target, color, hex }`, `Dialog::color(target, rgb)`, `dialogs::Answer { Cancel, Color { target, rgb } }`, `dialogs::show(ctx, dialog) -> Option<Answer>`.
  - `App { pub dialog: Option<Dialog>, .. }` : tant qu'un dialogue est ouvert, la fenêtre derrière ignore le clavier.

Deux détails d'egui 0.36.2 :
- `TexturesDelta` panique s'il est abandonné sans être appliqué ; le test des icônes le jette explicitement.
- Deux clics rapides peu après un autre comptent comme un triple-clic : le double-clic sur une couleur accepte les deux. Les aides de test simulent des images de 1/60 s, comme un vrai écran, pour que deux clics fassent un double-clic.

- [ ] **Step 1: Écrire les tests qui échouent**

`crates/asciitect_app/tests/colors.rs`:
```rust
mod common;

use asciitect_app::colors::swatch_name;
use asciitect_app::glyphs::NO_GLYPH;
use asciitect_core::{ColorId, Rgb, Tool};
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, PointerButton};
use egui_kittest::kittest::Queryable;

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn right_click(window: &mut Window, label: &str) {
    let pos = window.get_by_label(label).rect().center();
    send(
        window,
        [
            Event::PointerMoved(pos),
            button(pos, PointerButton::Secondary, true),
            button(pos, PointerButton::Secondary, false),
        ],
    );
}

fn double_click(window: &mut Window, label: &str) {
    let pos = window.get_by_label(label).rect().center();
    send(
        window,
        [
            Event::PointerMoved(pos),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
            button(pos, PointerButton::Primary, true),
            button(pos, PointerButton::Primary, false),
        ],
    );
}

/// Types into the dialog's hex field and confirms.
fn choose_hex(window: &mut Window, hex: &str) {
    window.get_by_role(Role::TextInput).click();
    window.run();
    window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::A);
    send(window, [Event::Text(hex.into())]);
    press(window, "OK");
}

fn color(window: &Window, id: u32) -> Rgb {
    let doc = window.state().editor.session.doc();
    doc.palette.get(ColorId(id)).unwrap()
}

#[test]
fn palette_clicks_choose_the_ink_and_the_background() {
    let mut window = window();
    press(&mut window, &swatch_name(ColorId(4)));
    assert_eq!(window.state().editor.session.brush.fg, ColorId(4));
    right_click(&mut window, &swatch_name(ColorId(1)));
    assert_eq!(window.state().editor.session.brush.bg, Some(ColorId(1)));
    press(&mut window, "None");
    assert_eq!(window.state().editor.session.brush.bg, None);
}

#[test]
fn editing_a_palette_color_recolors_the_drawing_in_one_undo_step() {
    let mut window = window();
    let ink = window.state().editor.session.brush.fg;
    click(&mut window, 2, 2);
    double_click(&mut window, &swatch_name(ink));
    assert!(window.state().dialog.is_some());
    choose_hex(&mut window, "ff0000");
    assert!(window.state().dialog.is_none());
    assert_eq!(color(&window, ink.0), Rgb::new(255, 0, 0));
    window.state_mut().editor.session.undo();
    assert_eq!(color(&window, ink.0), Rgb::new(255, 255, 255));
    assert_eq!(
        painted(&window),
        1,
        "the cell stays, only its color changed"
    );
}

#[test]
fn a_new_color_joins_the_palette_and_becomes_the_ink() {
    let mut window = window();
    press(&mut window, "+");
    choose_hex(&mut window, "#123456");
    let session = &window.state().editor.session;
    assert_eq!(session.doc().palette.len(), 17);
    assert_eq!(session.brush.fg, ColorId(16));
    assert_eq!(color(&window, 16), Rgb::new(0x12, 0x34, 0x56));
}

#[test]
fn cancel_leaves_the_palette_alone_and_keys_wait_for_the_dialog() {
    let mut window = window();
    press(&mut window, "+");
    window.key_press(Key::E);
    window.run();
    assert_eq!(
        window.state().editor.session.tool,
        Tool::Pencil,
        "shortcuts do not reach the window behind a dialog"
    );
    press(&mut window, "Cancel");
    assert!(window.state().dialog.is_none());
    assert_eq!(window.state().editor.session.doc().palette.len(), 16);
}

#[test]
fn the_glyph_sheet_puts_a_glyph_on_the_brush() {
    let mut window = window();
    press(&mut window, "Glyph A");
    click(&mut window, 3, 1);
    assert_eq!(char_at(&window, 3, 1), Some('A'));
    press(&mut window, NO_GLYPH);
    right_click(&mut window, &swatch_name(ColorId(2)));
    click(&mut window, 4, 1);
    let cell = window
        .state()
        .editor
        .session
        .doc()
        .cel(0, 0)
        .unwrap()
        .get(4, 1)
        .unwrap();
    assert_eq!(
        (cell.ink, cell.bg),
        (None, Some(ColorId(2))),
        "a background without a glyph"
    );
}
```

`crates/asciitect_app/src/glyphs.rs` (le module de tests seul pour l'instant):
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use asciitect_io::default_font;

    #[test]
    fn the_atlas_holds_every_glyph_in_rows_of_sixteen() {
        let font = default_font();
        let image = atlas(&font).unwrap();
        let rows = (font.glyphs().len() as u32).div_ceil(ATLAS_COLUMNS);
        assert_eq!((image.width, image.height), (16 * 8, rows * 8));
    }

    #[test]
    fn glyphs_are_named_by_their_character_or_their_id() {
        let mut font = Font::new(1, 1).unwrap();
        let letter = font.push(Some('a'), vec![true]).unwrap();
        let shape = font.push(None, vec![true]).unwrap();
        assert_eq!(glyph_name(font.get(letter).unwrap()), "Glyph a");
        assert_eq!(
            glyph_name(font.get(shape).unwrap()),
            format!("Glyph #{}", shape.0)
        );
    }
}
```

Dans `crates/asciitect_app/src/lib.rs`:
```diff
@@ -4,8 +4,11 @@
 mod app;
 mod bars;
 pub mod canvas;
+pub mod colors;
+pub mod dialogs;
 pub mod editor;
 pub mod frame;
+pub mod glyphs;
 pub mod icons;
 pub mod shortcuts;
 pub mod theme;
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: échec de compilation, modules `colors` et `dialogs` introuvables, `cannot find type 'GlyphSheet'`.

- [ ] **Step 3: Écrire la palette, la planche et le dialogue de couleur**

`crates/asciitect_app/src/colors.rs`:
```rust
//! The brush colors and the document palette.

use asciitect_core::{ColorId, Rgb};
use eframe::egui::{
    self, Color32, CursorIcon, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo, WidgetType,
    vec2,
};

use crate::editor::Editor;
use crate::theme;

/// Side of a palette swatch, in points.
const SWATCH: f32 = 20.0;

/// A request for the color dialog.
#[derive(Debug, PartialEq, Eq)]
pub enum ColorRequest {
    Edit(ColorId),
    Add,
}

/// The name of a palette swatch; tests find swatches by it.
pub fn swatch_name(id: ColorId) -> String {
    format!("Color {}", id.0)
}

/// Ink and background of the brush, then the palette: click for ink, right-click
/// for background, double-click to edit. Returns a request for the color dialog.
pub fn show(ui: &mut Ui, editor: &mut Editor) -> Option<ColorRequest> {
    let mut request = None;
    let palette = editor.session.doc().palette.clone();
    let brush = &mut editor.session.brush;
    ui.weak("Colors");
    ui.horizontal(|ui| {
        let plain = Stroke::new(1.0, theme::LINE);
        let ink = palette.get(brush.fg);
        swatch(ui, ink, "Ink", plain, Sense::hover()).on_hover_text("Ink color");
        let background = brush.bg.and_then(|id| palette.get(id));
        swatch(ui, background, "Background", plain, Sense::hover())
            .on_hover_text("Background color");
        if ui
            .small_button("None")
            .on_hover_text("Transparent background")
            .clicked()
        {
            brush.bg = None;
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for (index, &rgb) in palette.colors().iter().enumerate() {
            let id = ColorId(index as u32);
            let outline = if brush.fg == id {
                Stroke::new(2.0, theme::BLUE)
            } else if brush.bg == Some(id) {
                Stroke::new(2.0, theme::TEXT)
            } else {
                Stroke::new(1.0, theme::LINE)
            };
            let response = swatch(ui, Some(rgb), &swatch_name(id), outline, Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let tip = format!(
                "#{} · click: ink · right-click: background · double-click: edit",
                rgb.to_hex()
            );
            let response = response.on_hover_text(tip);
            // Two quick clicks soon after another one count as three for egui.
            if response.double_clicked() || response.triple_clicked() {
                request = Some(ColorRequest::Edit(id));
            } else if response.clicked() {
                brush.fg = id;
            } else if response.secondary_clicked() {
                brush.bg = Some(id);
            }
        }
        if ui
            .add_sized(vec2(SWATCH, SWATCH), egui::Button::new("+"))
            .on_hover_text("Add color")
            .clicked()
        {
            request = Some(ColorRequest::Add);
        }
    });
    request
}

/// A color square; `None` is the transparent background, drawn as a crossed square.
fn swatch(ui: &mut Ui, rgb: Option<Rgb>, name: &str, outline: Stroke, sense: Sense) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(SWATCH, SWATCH), sense);
    let clickable = sense.senses_click();
    response.widget_info(|| {
        let kind = if clickable {
            WidgetType::Button
        } else {
            WidgetType::Other
        };
        WidgetInfo::labeled(kind, true, name)
    });
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if let Some(rgb) = rgb {
            painter.rect_filled(rect, 3.0, Color32::from_rgb(rgb.r, rgb.g, rgb.b));
        } else {
            painter.rect_filled(rect, 3.0, theme::CARD);
            let slash = Stroke::new(1.5, theme::DIM);
            painter.line_segment([rect.left_bottom(), rect.right_top()], slash);
        }
        painter.rect_stroke(rect, 3.0, outline, StrokeKind::Outside);
    }
    response
}
```

`crates/asciitect_app/src/dialogs.rs`:
```rust
//! Modal dialogs. A dialog only collects an answer; the window acts on it.

use asciitect_core::{ColorId, Rgb};
use eframe::egui::{self, Color32, Id, color_picker};

pub enum Dialog {
    /// Edits a palette entry, or adds one when `target` is `None`.
    Color {
        target: Option<ColorId>,
        color: Color32,
        hex: String,
    },
}

impl Dialog {
    pub fn color(target: Option<ColorId>, rgb: Rgb) -> Self {
        Self::Color {
            target,
            color: Color32::from_rgb(rgb.r, rgb.g, rgb.b),
            hex: rgb.to_hex(),
        }
    }
}

/// What the person chose in a dialog.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Cancel,
    Color { target: Option<ColorId>, rgb: Rgb },
}

/// Shows the dialog; returns the answer once a button is pressed or the dialog is dismissed.
pub fn show(ctx: &egui::Context, dialog: &mut Dialog) -> Option<Answer> {
    let mut answer = None;
    let response = egui::Modal::new(Id::new("dialog")).show(ctx, |ui| match dialog {
        Dialog::Color { target, color, hex } => {
            ui.heading(if target.is_some() {
                "Edit color"
            } else {
                "New color"
            });
            if color_picker::color_picker_color32(ui, color, color_picker::Alpha::Opaque) {
                *hex = to_rgb(*color).to_hex();
            }
            ui.horizontal(|ui| {
                let label = ui.label("Hex");
                let field = ui.text_edit_singleline(hex).labelled_by(label.id);
                if field.changed()
                    && let Some(rgb) = Rgb::from_hex(hex.trim().trim_start_matches('#'))
                {
                    *color = Color32::from_rgb(rgb.r, rgb.g, rgb.b);
                }
            });
            ui.horizontal(|ui| {
                if ui.button("OK").clicked() {
                    answer = Some(Answer::Color {
                        target: *target,
                        rgb: to_rgb(*color),
                    });
                }
                if ui.button("Cancel").clicked() {
                    answer = Some(Answer::Cancel);
                }
            });
        }
    });
    if answer.is_none() && response.should_close() {
        answer = Some(Answer::Cancel);
    }
    answer
}

fn to_rgb(color: Color32) -> Rgb {
    Rgb::new(color.r(), color.g(), color.b())
}
```

En tête de `crates/asciitect_app/src/glyphs.rs`:
```rust
//! The glyph sheet: every glyph of the document font; a click puts it on the brush.

use asciitect_core::{ColorId, Font, Glyph, Grid, Ink, Palette, Rgb};
use asciitect_render::render_grid;
use eframe::egui::{
    self, Color32, CursorIcon, Rect, Sense, StrokeKind, TextureHandle, TextureOptions, Ui,
    WidgetInfo, WidgetType, pos2, vec2,
};

use crate::editor::Editor;
use crate::theme;

/// Glyphs per row in the texture that holds them all.
const ATLAS_COLUMNS: u32 = 16;

/// Side of a glyph button, in points.
const TILE: f32 = 26.0;

/// Name of the button that clears the brush glyph.
pub const NO_GLYPH: &str = "No glyph";

/// The name of a glyph button: its character when it has one, else its id.
pub fn glyph_name(glyph: &Glyph) -> String {
    match glyph.ch() {
        Some(ch) => format!("Glyph {ch}"),
        None => format!("Glyph #{}", glyph.id().0),
    }
}

/// Every glyph of a font drawn once, in rows of `ATLAS_COLUMNS`, light on transparent.
#[derive(Default)]
pub struct GlyphSheet {
    texture: Option<TextureHandle>,
    /// The font the texture was drawn from.
    font: Option<Font>,
}

impl GlyphSheet {
    /// Redraws the texture when the document font changed. `None` when it is too large.
    fn sync(&mut self, ctx: &egui::Context, font: &Font) -> Option<&TextureHandle> {
        if self.font.as_ref() != Some(font) {
            self.font = Some(font.clone());
            self.texture = atlas(font).map(|image| {
                let size = [image.width as usize, image.height as usize];
                let image = egui::ColorImage::from_rgba_unmultiplied(size, &image.rgba);
                ctx.load_texture("glyphs", image, TextureOptions::NEAREST)
            });
        }
        self.texture.as_ref()
    }
}

fn atlas(font: &Font) -> Option<asciitect_render::Image> {
    let count = font.glyphs().len() as u32;
    let rows = count.div_ceil(ATLAS_COLUMNS).max(1);
    let mut grid = Grid::new(ATLAS_COLUMNS, rows);
    for (index, glyph) in font.glyphs().iter().enumerate() {
        let (x, y) = (index as u32 % ATLAS_COLUMNS, index as u32 / ATLAS_COLUMNS);
        let ink = Some(Ink {
            glyph: glyph.id(),
            fg: ColorId(0),
        });
        grid.set(x as i32, y as i32, asciitect_core::Cell { ink, bg: None });
    }
    let text = theme::TEXT;
    let palette = Palette::from_colors(vec![Rgb::new(text.r(), text.g(), text.b())]);
    render_grid(&grid, font, &palette, 1)
}

/// The sheet. A click on a glyph puts it on the brush; "No glyph" paints backgrounds only.
pub fn show(ui: &mut Ui, editor: &mut Editor, sheet: &mut GlyphSheet) {
    let font = &editor.session.doc().font;
    let (cell_w, cell_h) = (font.cell_w() as f32, font.cell_h() as f32);
    let count = font.glyphs().len();
    ui.weak(format!("Glyphs · {count} · {cell_w}×{cell_h}"));
    let glyphs: Vec<(asciitect_core::GlyphId, String)> = font
        .glyphs()
        .iter()
        .map(|glyph| (glyph.id(), glyph_name(glyph)))
        .collect();
    let texture = sheet.sync(ui.ctx(), font).map(|texture| texture.id());
    // Whole screen pixels per glyph pixel when the glyph is small, shrunk to fit otherwise.
    let fit = (TILE - 6.0) / cell_w.max(cell_h);
    let scale = if fit >= 1.0 { fit.floor() } else { fit };
    let brush = &mut editor.session.brush;
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
            let (rect, response) = tile(ui, NO_GLYPH, brush.glyph.is_none());
            ui.painter().line_segment(
                [rect.shrink(7.0).left_bottom(), rect.shrink(7.0).right_top()],
                (1.5, theme::DIM),
            );
            if response
                .on_hover_text("No glyph: paint backgrounds only")
                .clicked()
            {
                brush.glyph = None;
            }
            for (index, (id, name)) in glyphs.iter().enumerate() {
                let (rect, response) = tile(ui, name, brush.glyph == Some(*id));
                if let Some(texture) = texture {
                    let (column, row) =
                        (index as u32 % ATLAS_COLUMNS, index as u32 / ATLAS_COLUMNS);
                    let rows = (glyphs.len() as u32).div_ceil(ATLAS_COLUMNS).max(1);
                    let uv = Rect::from_min_size(
                        pos2(
                            column as f32 / ATLAS_COLUMNS as f32,
                            row as f32 / rows as f32,
                        ),
                        vec2(1.0 / ATLAS_COLUMNS as f32, 1.0 / rows as f32),
                    );
                    let size = vec2(cell_w * scale, cell_h * scale) / ui.ctx().pixels_per_point();
                    let image = Rect::from_center_size(rect.center(), size);
                    ui.painter().image(texture, image, uv, Color32::WHITE);
                }
                if response.on_hover_text(name.as_str()).clicked() {
                    brush.glyph = Some(*id);
                }
            }
        });
    });
}

/// A square button; the selected one gets the accent outline.
fn tile(ui: &mut Ui, name: &str, selected: bool) -> (Rect, egui::Response) {
    let (rect, response) = ui.allocate_exact_size(vec2(TILE, TILE), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let fill = if selected || response.hovered() {
            theme::CARD2
        } else {
            theme::CARD
        };
        painter.rect_filled(rect, 3.0, fill);
        if selected {
            painter.rect_stroke(rect, 3.0, (1.5, theme::BLUE), StrokeKind::Inside);
        }
    }
    (rect, response.on_hover_cursor(CursorIcon::PointingHand))
}
```

Dans `crates/asciitect_app/src/app.rs`:
```diff
@@ -1,9 +1,13 @@
 //! The editor window: panels around the canvas, and what buttons and keys do.
 
+use asciitect_core::Rgb;
 use eframe::egui::{self, Event, Key, Ui};
 
 use crate::canvas::{self, Surface};
+use crate::colors::{self, ColorRequest};
+use crate::dialogs::{self, Answer, Dialog};
 use crate::editor::Editor;
+use crate::glyphs::{self, GlyphSheet};
 use crate::shortcuts::{self, Action};
 use crate::{bars, tools};
 
@@ -17,7 +21,10 @@ const GLYPHS_WIDTH: f32 = 220.0;
 #[derive(Default)]
 pub struct App {
     pub editor: Editor,
+    /// The open dialog; while there is one, the window behind it ignores keys.
+    pub dialog: Option<Dialog>,
     surface: Surface,
+    glyph_sheet: GlyphSheet,
 }
 
 impl App {
@@ -28,6 +35,7 @@ impl App {
     pub fn show(&mut self, ui: &mut Ui) {
         self.keyboard(ui.ctx());
         let mut clicked = None;
+        let mut color_request = None;
         egui::Panel::top("top_bar").show(ui, |ui| {
             clicked = clicked.or(bars::top(ui, &self.editor));
         });
@@ -37,16 +45,55 @@ impl App {
             .resizable(false)
             .show(ui, |ui| {
                 clicked = clicked.or(tools::show(ui, &self.editor));
+                ui.separator();
+                color_request = colors::show(ui, &mut self.editor);
             });
         egui::Panel::right("glyphs")
             .default_size(GLYPHS_WIDTH)
-            .show(ui, |_ui| {});
+            .show(ui, |ui| {
+                glyphs::show(ui, &mut self.editor, &mut self.glyph_sheet)
+            });
         egui::CentralPanel::no_frame().show(ui, |ui| {
             canvas::show(ui, &mut self.editor, &mut self.surface);
         });
         if let Some(action) = clicked {
             self.perform(action);
         }
+        if let Some(request) = color_request {
+            self.dialog = Some(self.color_dialog(request));
+        }
+        if let Some(dialog) = &mut self.dialog
+            && let Some(answer) = dialogs::show(ui.ctx(), dialog)
+        {
+            self.dialog = None;
+            self.answer(answer);
+        }
+    }
+
+    fn color_dialog(&self, request: ColorRequest) -> Dialog {
+        let session = &self.editor.session;
+        let palette = &session.doc().palette;
+        let (target, id) = match request {
+            ColorRequest::Edit(id) => (Some(id), id),
+            ColorRequest::Add => (None, session.brush.fg),
+        };
+        let rgb = palette.get(id).unwrap_or(Rgb::new(255, 255, 255));
+        Dialog::color(target, rgb)
+    }
+
+    /// Acts on what was chosen in a dialog.
+    fn answer(&mut self, answer: Answer) {
+        let session = &mut self.editor.session;
+        match answer {
+            Answer::Cancel => {}
+            Answer::Color {
+                target: Some(id),
+                rgb,
+            } => session.set_palette_color(id, rgb),
+            Answer::Color { target: None, rgb } => {
+                session.brush.fg = session.add_color(rgb);
+            }
+        }
     }
 
     /// Does what a button or a shortcut asks.
@@ -95,7 +142,7 @@ impl App {
 
     /// Typed text goes to the canvas while the text tool has a cursor; other keys are shortcuts.
     fn keyboard(&mut self, ctx: &egui::Context) {
-        if ctx.egui_wants_keyboard_input() {
+        if self.dialog.is_some() || ctx.egui_wants_keyboard_input() {
             return;
         }
         let events = ctx.input(|i| i.events.clone());
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: 26 tests unitaires, 5 tests `colors`, 7 `commands`, 8 `canvas` et le test `theme` passent.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_app
git commit -m "feat(app): palette, color dialog and glyph sheet"
```

---
### Task 8: Ouvrir, enregistrer, exporter

Les fichiers du bureau : nouveau document, ouvrir, enregistrer, enregistrer sous, exporter
en PNG. Avant de remplacer le document ou de fermer la fenêtre, une question si des
modifications ne sont pas enregistrées. Un échec donne un message qui nomme le fichier, et
ne change rien. Les fenêtres de choix de fichier passent par un trait `Picker` : le bureau
utilise celles du système, les tests répondent eux-mêmes.

**Files:**
- Create: `crates/asciitect_app/src/files.rs`, `crates/asciitect_app/tests/files.rs`
- Modify: `crates/asciitect_app/Cargo.toml`, `crates/asciitect_app/src/lib.rs`, `crates/asciitect_app/src/shortcuts.rs`, `crates/asciitect_app/src/icons.rs`, `crates/asciitect_app/src/bars.rs`, `crates/asciitect_app/src/dialogs.rs`, `crates/asciitect_app/src/app.rs`

**Interfaces:**
- Consumes: `read_project`, `write_project`, `save_atomic`, `export_png` (lot 1a) ; `Editor::{mark_saved, name, title, is_modified}` (tâche 4).
- Produces:
  - `files::Picker` (`open_project`, `save_project(suggested_name)`, `save_png(suggested_name)`), `files::NativePicker`, `files::with_extension(path, extension)`, `files::PROJECT_EXTENSION`, `files::PNG_EXTENSION` ; `Editor::open(path) -> Result<Editor, String>`, `Editor::save(&mut self, path) -> Result<(), String>`, `Editor::export_png(&self, path, scale) -> Result<(), String>`. Tout cela hors cible web.
  - Actions `New`, `Open`, `Save`, `SaveAs`, `Export` ; icônes `New`, `Open`, `Save`, `Export`.
  - `dialogs::Pending { New, Open, Close }` ; dialogues `NewDocument`, `Export`, `Unsaved`, `Error` ; réponses `Create`, `Export`, `Save(Pending)`, `Discard(Pending)`.
  - `App { pub picker: Box<dyn Picker>, .. }` (hors web), `App::window_title(&self) -> &str`.

Pour fermer, egui envoie une demande que l'application peut refuser (`ViewportCommand::CancelClose`) ; une fois les changements enregistrés ou abandonnés, elle envoie elle-même `ViewportCommand::Close`.

- [ ] **Step 1: Écrire les tests qui échouent**

Dans `crates/asciitect_app/Cargo.toml`:
```diff
@@ -19,5 +19,11 @@ eframe = { version = "0.36.2", default-features = false, features = ["default_fo
 [target.'cfg(target_os = "linux")'.dependencies]
 eframe = { version = "0.36.2", default-features = false, features = ["x11", "wayland"] }
 
+# Native file dialogs; the browser build has none (lot 5).
+[target.'cfg(not(target_arch = "wasm32"))'.dependencies]
+rfd = "0.17.2"
+
 [dev-dependencies]
 egui_kittest = "0.36.2"
+png = "0.18.1"
+tempfile = "3"
```

`crates/asciitect_app/tests/files.rs`:
```rust
mod common;

use std::path::{Path, PathBuf};

use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_app::files::Picker;
use asciitect_io::{read_project, write_project};
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Key, Modifiers, ViewportCommand, ViewportEvent, ViewportId};
use egui_kittest::kittest::Queryable;

/// Answers file dialogs with paths chosen by the test; `None` is a cancelled dialog.
#[derive(Clone, Default)]
struct Answers {
    open: Option<PathBuf>,
    save: Option<PathBuf>,
    png: Option<PathBuf>,
}

impl Picker for Answers {
    fn open_project(&self) -> Option<PathBuf> {
        self.open.clone()
    }

    fn save_project(&self, _suggested_name: &str) -> Option<PathBuf> {
        self.save.clone()
    }

    fn save_png(&self, _suggested_name: &str) -> Option<PathBuf> {
        self.png.clone()
    }
}

fn answer_with(window: &mut Window, answers: Answers) {
    window.state_mut().picker = Box::new(answers);
}

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn ctrl(window: &mut Window, key: Key) {
    window.key_press_modifiers(Modifiers::COMMAND, key);
    window.run();
}

fn dialog_is(window: &Window, expected: fn(&Dialog) -> bool) -> bool {
    window.state().dialog.as_ref().is_some_and(expected)
}

fn project(path: &Path) -> asciitect_core::Document {
    read_project(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn save_asks_for_a_file_once_then_saves_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("art");
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            save: Some(path.clone()),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    press(&mut window, "Save");
    let saved = dir.path().join("art.asciitect");
    assert_eq!(
        &project(&saved),
        window.state().editor.session.doc(),
        "the extension is added"
    );
    assert_eq!(window.state().editor.title(), "art");
    answer_with(&mut window, Answers::default());
    click(&mut window, 3, 2);
    assert_eq!(window.state().editor.title(), "art *");
    ctrl(&mut window, Key::S);
    assert_eq!(
        project(&saved)
            .cel(0, 0)
            .unwrap()
            .cells()
            .iter()
            .filter(|c| !c.is_empty())
            .count(),
        2
    );
    assert!(!window.state().editor.is_modified());
}

#[test]
fn open_replaces_the_document() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("small.asciitect");
    let mut other = Editor::blank(4, 3).unwrap();
    other.session.pointer_down(1, 1);
    other.session.pointer_up(1, 1);
    std::fs::write(&path, write_project(other.session.doc())).unwrap();
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            open: Some(path.clone()),
            ..Answers::default()
        },
    );
    ctrl(&mut window, Key::O);
    let editor = &window.state().editor;
    assert_eq!(editor.session.doc(), other.session.doc());
    assert_eq!(editor.path.as_deref(), Some(path.as_path()));
    window.get_by_label("4 × 3 cells");
}

#[test]
fn a_broken_file_shows_a_message_and_keeps_the_document() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("broken.asciitect");
    std::fs::write(&path, "asciitect 1\ncanvas x 2\n").unwrap();
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            open: Some(path),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    window
        .state_mut()
        .editor
        .mark_saved(PathBuf::from("drawing.asciitect"));
    ctrl(&mut window, Key::O);
    match &window.state().dialog {
        Some(Dialog::Error(message)) => {
            assert!(message.contains("broken.asciitect"), "{message}");
            assert!(message.contains("line 2"), "{message}");
        }
        _ => panic!("expected an error message"),
    }
    press(&mut window, "OK");
    assert!(window.state().dialog.is_none());
    assert_eq!(painted(&window), 1, "the open document is untouched");
}

#[test]
fn unsaved_changes_are_confirmed_before_a_new_document() {
    let mut window = window();
    click(&mut window, 2, 2);
    press(&mut window, "New");
    assert!(dialog_is(&window, |d| matches!(d, Dialog::Unsaved { .. })));
    press(&mut window, "Cancel");
    assert_eq!(painted(&window), 1);
    press(&mut window, "New");
    press(&mut window, "Discard changes");
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::NewDocument { .. }
    )));
    press(&mut window, "Create");
    let doc = window.state().editor.session.doc();
    assert_eq!((doc.cols(), doc.rows()), (80, 25));
    assert_eq!(painted(&window), 0);
}

#[test]
fn save_first_keeps_the_work_then_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kept.asciitect");
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            save: Some(path.clone()),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    press(&mut window, "New");
    press(&mut window, "Save changes");
    assert!(path.exists());
    assert!(dialog_is(&window, |d| matches!(
        d,
        Dialog::NewDocument { .. }
    )));
}

#[test]
fn a_cancelled_save_does_not_go_on() {
    let mut window = window();
    click(&mut window, 2, 2);
    press(&mut window, "New");
    answer_with(&mut window, Answers::default());
    press(&mut window, "Save");
    assert!(
        window.state().dialog.is_none(),
        "nothing was saved, nothing replaced"
    );
    assert_eq!(painted(&window), 1);
}

#[test]
fn export_writes_the_frame_at_the_chosen_scale() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("frame.png");
    let mut window = window();
    answer_with(
        &mut window,
        Answers {
            png: Some(png.clone()),
            ..Answers::default()
        },
    );
    click(&mut window, 2, 2);
    press(&mut window, "Export PNG");
    window.get_by_label("512 × 256 pixels");
    press(&mut window, "Export");
    let bytes = std::fs::read(&png).unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let info = decoder.read_info().unwrap();
    assert_eq!((info.info().width, info.info().height), (512, 256));
}

#[test]
fn an_export_too_large_explains_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let png = dir.path().join("huge.png");
    let mut window = window();
    window.state_mut().editor = Editor::blank(1024, 1024).unwrap();
    answer_with(
        &mut window,
        Answers {
            png: Some(png.clone()),
            ..Answers::default()
        },
    );
    press(&mut window, "Export PNG");
    press(&mut window, "Export");
    assert!(dialog_is(
        &window,
        |d| matches!(d, Dialog::Error(m) if m.contains("too large"))
    ));
    assert!(!png.exists());
}

/// Asks the window to close, as the system close button does.
fn close_button(window: &mut Window) {
    let input = window.input_mut();
    input
        .viewports
        .entry(ViewportId::ROOT)
        .or_default()
        .events
        .push(ViewportEvent::Close);
    window.step();
    // The request lasts one frame, as with a real window.
    let root = window.input_mut().viewports.get_mut(&ViewportId::ROOT);
    root.unwrap().events.clear();
    window.run();
}

fn sent(window: &Window, command: &ViewportCommand) -> bool {
    window.output().viewport_output[&ViewportId::ROOT]
        .commands
        .contains(command)
}

#[test]
fn closing_with_unsaved_changes_asks_first() {
    let mut window = window();
    click(&mut window, 2, 2);
    close_button(&mut window);
    assert!(dialog_is(&window, |d| matches!(d, Dialog::Unsaved { .. })));
    assert!(
        window.state().editor.is_modified(),
        "the window stayed open"
    );
    window
        .get_by_role_and_label(Role::Button, "Discard changes")
        .click();
    // From now on every frame asks the window to close: step rather than wait for calm.
    window.step();
    window.step();
    assert!(sent(&window, &ViewportCommand::Close));
}

#[test]
fn the_window_title_names_the_document() {
    let mut window = window();
    click(&mut window, 2, 2);
    window
        .state_mut()
        .editor
        .mark_saved(PathBuf::from("castle.asciitect"));
    window.run();
    assert_eq!(window.state().window_title(), "castle — Asciitect");
    click(&mut window, 3, 2);
    assert_eq!(window.state().window_title(), "castle * — Asciitect");
}
```

`crates/asciitect_app/src/files.rs` (le module de tests seul pour l'instant):
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_project_opens_as_the_same_document() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        let mut editor = Editor::blank(5, 3).unwrap();
        editor.session.pointer_down(1, 1);
        editor.session.pointer_up(1, 1);
        editor.save(&path).unwrap();
        assert!(!editor.is_modified());
        let opened = Editor::open(&path).unwrap();
        assert_eq!(opened.session.doc(), editor.session.doc());
        assert_eq!(opened.path.as_deref(), Some(path.as_path()));
        assert!(!opened.is_modified());
    }

    #[test]
    fn a_file_that_is_not_a_project_gives_a_message_with_its_name() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("notes.asciitect");
        std::fs::write(&path, "hello\n").unwrap();
        let error = Editor::open(&path).err().unwrap();
        assert!(error.contains("notes.asciitect"), "{error}");
        assert!(error.contains("line 1"), "{error}");
        let missing = dir.path().join("missing.asciitect");
        assert!(
            Editor::open(&missing)
                .err()
                .unwrap()
                .contains("missing.asciitect")
        );
    }

    #[test]
    fn export_refuses_to_replace_the_project() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("art.asciitect");
        let mut editor = Editor::blank(5, 3).unwrap();
        editor.save(&path).unwrap();
        let error = editor.export_png(&path, 2).unwrap_err();
        assert!(error.contains("refusing"), "{error}");
        assert!(
            std::fs::read_to_string(&path)
                .unwrap()
                .starts_with("asciitect 1")
        );
    }

    #[test]
    fn names_without_an_extension_get_one() {
        assert_eq!(
            with_extension(PathBuf::from("a/art"), PROJECT_EXTENSION),
            PathBuf::from("a/art.asciitect")
        );
        assert_eq!(
            with_extension(PathBuf::from("a/art.txt"), PROJECT_EXTENSION),
            PathBuf::from("a/art.txt")
        );
    }
}
```

Dans `crates/asciitect_app/src/lib.rs`:
```diff
@@ -7,6 +7,8 @@ pub mod canvas;
 pub mod colors;
 pub mod dialogs;
 pub mod editor;
+#[cfg(not(target_arch = "wasm32"))]
+pub mod files;
 pub mod frame;
 pub mod glyphs;
 pub mod icons;
```

Dans `crates/asciitect_app/src/shortcuts.rs`, les cinq actions de fichier et leurs tests:
```diff
@@ -6,6 +6,11 @@ use eframe::egui::{Key, Modifiers};
 /// Everything a button or a key can ask the window to do.
 #[derive(Clone, Copy, Debug, PartialEq, Eq)]
 pub enum Action {
+    New,
+    Open,
+    Save,
+    SaveAs,
+    Export,
     Undo,
     Redo,
     Cut,
@@ -52,7 +57,12 @@ const fn ctrl(key: Key) -> Option<Binding> {
 }
 
 impl Action {
-    pub const ALL: [Action; 19] = [
+    pub const ALL: [Action; 24] = [
+        Self::New,
+        Self::Open,
+        Self::Save,
+        Self::SaveAs,
+        Self::Export,
         Self::Undo,
         Self::Redo,
         Self::Cut,
@@ -77,6 +87,11 @@ impl Action {
     /// The name shown in tooltips; buttons are found by it in tests.
     pub fn label(self) -> &'static str {
         match self {
+            Self::New => "New",
+            Self::Open => "Open",
+            Self::Save => "Save",
+            Self::SaveAs => "Save as",
+            Self::Export => "Export PNG",
             Self::Undo => "Undo",
             Self::Redo => "Redo",
             Self::Cut => "Cut",
@@ -101,6 +116,15 @@ impl Action {
 
     pub fn binding(self) -> Option<Binding> {
         match self {
+            Self::New => ctrl(Key::N),
+            Self::Open => ctrl(Key::O),
+            Self::Save => ctrl(Key::S),
+            Self::SaveAs => Some(Binding {
+                key: Key::S,
+                command: true,
+                shift: true,
+            }),
+            Self::Export => ctrl(Key::E),
             Self::Undo => ctrl(Key::Z),
             Self::Redo => ctrl(Key::Y),
             Self::Cut => ctrl(Key::X),
@@ -213,6 +237,9 @@ mod tests {
         assert_eq!(resolve(Key::B, Modifiers::COMMAND), None);
         assert_eq!(resolve(Key::B, Modifiers::SHIFT), None);
         assert_eq!(resolve(Key::B, Modifiers::ALT), None);
+        assert_eq!(resolve(Key::S, Modifiers::COMMAND), Some(Action::Save));
+        let shift = Modifiers::COMMAND | Modifiers::SHIFT;
+        assert_eq!(resolve(Key::S, shift), Some(Action::SaveAs));
         let real_ctrl = Modifiers::CTRL | Modifiers::COMMAND;
         assert_eq!(resolve(Key::Y, real_ctrl), Some(Action::Redo));
     }
@@ -228,5 +255,6 @@ mod tests {
             shift: true,
         };
         assert_eq!(describe(save_as), "Ctrl+Shift+S");
+        assert_eq!(Action::SaveAs.tip(), "Save as · Ctrl+Shift+S");
     }
 }
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: échec de compilation, `cannot find trait 'Picker'`, `no field 'picker' on type 'App'`, et `non-exhaustive patterns` dans `App::perform` pour les nouvelles actions.

- [ ] **Step 3: Écrire les fichiers, les dialogues et la garde de fermeture**

En tête de `crates/asciitect_app/src/files.rs`:
```rust
//! Opening, saving and exporting the document. Desktop only: the browser build
//! gets file access with the web release (lot 5).

use std::path::{Path, PathBuf};

use asciitect_io::{export_png, read_project, save_atomic, write_project};

use crate::editor::Editor;

pub const PROJECT_EXTENSION: &str = "asciitect";
pub const PNG_EXTENSION: &str = "png";

/// Where files are chosen. The desktop asks with system dialogs; tests answer directly.
pub trait Picker {
    fn open_project(&self) -> Option<PathBuf>;
    fn save_project(&self, suggested_name: &str) -> Option<PathBuf>;
    fn save_png(&self, suggested_name: &str) -> Option<PathBuf>;
}

/// The system file dialogs.
pub struct NativePicker;

impl Picker for NativePicker {
    fn open_project(&self) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .add_filter("Asciitect project", &[PROJECT_EXTENSION])
            .pick_file()
    }

    fn save_project(&self, suggested_name: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_file_name(format!("{suggested_name}.{PROJECT_EXTENSION}"))
            .add_filter("Asciitect project", &[PROJECT_EXTENSION])
            .save_file()
    }

    fn save_png(&self, suggested_name: &str) -> Option<PathBuf> {
        rfd::FileDialog::new()
            .set_file_name(format!("{suggested_name}.{PNG_EXTENSION}"))
            .add_filter("PNG image", &[PNG_EXTENSION])
            .save_file()
    }
}

/// Adds `extension` when the chosen name has none.
pub fn with_extension(mut path: PathBuf, extension: &str) -> PathBuf {
    if path.extension().is_none() {
        path.set_extension(extension);
    }
    path
}

/// Error messages name the file they are about.
fn about(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", path.display())
}

impl Editor {
    /// Reads a project. A file that cannot be read leaves nothing changed.
    pub fn open(path: &Path) -> Result<Editor, String> {
        let text = std::fs::read_to_string(path).map_err(|e| about(path, e))?;
        let doc = read_project(&text).map_err(|e| about(path, e))?;
        let mut editor = Editor::new(doc);
        editor.mark_saved(path.to_owned());
        Ok(editor)
    }

    /// Writes the project; the previous file stays whole if writing fails.
    pub fn save(&mut self, path: &Path) -> Result<(), String> {
        let text = write_project(self.session.doc());
        save_atomic(path, &text).map_err(|e| about(path, e))?;
        self.mark_saved(path.to_owned());
        Ok(())
    }

    /// Writes the current frame as a PNG. Never writes over the project itself.
    pub fn export_png(&self, path: &Path, scale: u32) -> Result<(), String> {
        if let Some(project) = &self.path
            && let (Ok(a), Ok(b)) = (path.canonicalize(), project.canonicalize())
            && a == b
        {
            return Err(about(path, "refusing to overwrite the project"));
        }
        let doc = self.session.doc();
        let png = export_png(doc, self.session.frame(), scale).map_err(|e| e.to_string())?;
        std::fs::write(path, png).map_err(|e| about(path, e))
    }
}
```

Dans `crates/asciitect_app/src/icons.rs`:
```diff
@@ -9,6 +9,10 @@ use crate::theme;
 
 #[derive(Clone, Copy, Debug, PartialEq, Eq)]
 pub enum Icon {
+    New,
+    Open,
+    Save,
+    Export,
     Undo,
     Redo,
     ZoomIn,
@@ -25,7 +29,11 @@ pub enum Icon {
 }
 
 impl Icon {
-    pub const ALL: [Icon; 13] = [
+    pub const ALL: [Icon; 17] = [
+        Self::New,
+        Self::Open,
+        Self::Save,
+        Self::Export,
         Self::Undo,
         Self::Redo,
         Self::ZoomIn,
@@ -90,6 +98,45 @@ pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
         painter.add(egui::Shape::line(points, stroke));
     };
     match icon {
+        Icon::New => {
+            line(&[
+                (-6.0, -9.0),
+                (3.0, -9.0),
+                (7.0, -5.0),
+                (7.0, 9.0),
+                (-6.0, 9.0),
+                (-6.0, -9.0),
+            ]);
+            line(&[(3.0, -9.0), (3.0, -5.0), (7.0, -5.0)]);
+        }
+        Icon::Open => {
+            line(&[
+                (-9.0, -6.0),
+                (-3.0, -6.0),
+                (-1.0, -4.0),
+                (9.0, -4.0),
+                (9.0, 8.0),
+                (-9.0, 8.0),
+                (-9.0, -6.0),
+            ]);
+            line(&[(-9.0, -1.0), (9.0, -1.0)]);
+        }
+        Icon::Save => {
+            line(&[(0.0, -9.0), (0.0, 4.0)]);
+            line(&[(-4.0, 0.0), (0.0, 4.0), (4.0, 0.0)]);
+            line(&[(-8.0, 2.0), (-8.0, 8.0), (8.0, 8.0), (8.0, 2.0)]);
+        }
+        Icon::Export => {
+            line(&[
+                (1.0, -8.0),
+                (-8.0, -8.0),
+                (-8.0, 8.0),
+                (8.0, 8.0),
+                (8.0, -1.0),
+            ]);
+            line(&[(-1.0, 1.0), (9.0, -9.0)]);
+            line(&[(3.0, -9.0), (9.0, -9.0), (9.0, -3.0)]);
+        }
         Icon::Undo => {
             line(&[(-4.0, -7.0), (-9.0, -2.0), (-4.0, 3.0)]);
             line(&[
```

Dans `crates/asciitect_app/src/bars.rs`:
```diff
@@ -17,11 +17,30 @@ pub fn action_button(
     icons::button(ui, icon, action.label(), &action.tip(), selected, enabled).clicked()
 }
 
-/// Undo and redo, the document name, then the zoom on the right. Returns the clicked action.
+/// File buttons; the browser build only creates documents until the web release (lot 5).
+const FILES: &[(Icon, Action)] = if cfg!(target_arch = "wasm32") {
+    &[(Icon::New, Action::New)]
+} else {
+    &[
+        (Icon::New, Action::New),
+        (Icon::Open, Action::Open),
+        (Icon::Save, Action::Save),
+        (Icon::Export, Action::Export),
+    ]
+};
+
+/// Files, undo and redo, the document name, then the zoom on the right.
+/// Returns the clicked action.
 pub fn top(ui: &mut Ui, editor: &Editor) -> Option<Action> {
     let mut clicked = None;
     ui.horizontal(|ui| {
         ui.spacing_mut().item_spacing.x = 6.0;
+        for &(icon, action) in FILES {
+            if action_button(ui, icon, action, false, true) {
+                clicked = Some(action);
+            }
+        }
+        ui.separator();
         let session = &editor.session;
         for (icon, action, enabled) in [
             (Icon::Undo, Action::Undo, session.can_undo()),
```

`crates/asciitect_app/src/dialogs.rs` en entier:
```rust
//! Modal dialogs. A dialog only collects an answer; the window acts on it.

use asciitect_core::{ColorId, Document, MAX_CANVAS, Rgb};
use asciitect_render::MAX_SCALE;
use eframe::egui::{self, Color32, DragValue, Id, Ui, color_picker};

use crate::editor::NEW_SIZE;

/// What to do once unsaved changes are saved or discarded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    New,
    Open,
    Close,
}

pub enum Dialog {
    /// Edits a palette entry, or adds one when `target` is `None`.
    Color {
        target: Option<ColorId>,
        color: Color32,
        hex: String,
    },
    NewDocument {
        cols: u32,
        rows: u32,
    },
    /// `frame_px` is the frame size in pixels at scale 1.
    Export {
        scale: u32,
        frame_px: (u32, u32),
    },
    Unsaved {
        name: String,
        then: Pending,
    },
    Error(String),
}

impl Dialog {
    pub fn color(target: Option<ColorId>, rgb: Rgb) -> Self {
        Self::Color {
            target,
            color: Color32::from_rgb(rgb.r, rgb.g, rgb.b),
            hex: rgb.to_hex(),
        }
    }

    pub fn new_document() -> Self {
        Self::NewDocument {
            cols: NEW_SIZE.0,
            rows: NEW_SIZE.1,
        }
    }

    pub fn export(doc: &Document) -> Self {
        Self::Export {
            scale: 4,
            frame_px: (
                doc.cols() * doc.font.cell_w(),
                doc.rows() * doc.font.cell_h(),
            ),
        }
    }
}

/// What the person chose in a dialog.
#[derive(Debug, PartialEq, Eq)]
pub enum Answer {
    Cancel,
    Color { target: Option<ColorId>, rgb: Rgb },
    Create { cols: u32, rows: u32 },
    Export { scale: u32 },
    Save(Pending),
    Discard(Pending),
}

/// Shows the dialog; returns the answer once a button is pressed or the dialog is dismissed.
pub fn show(ctx: &egui::Context, dialog: &mut Dialog) -> Option<Answer> {
    let mut answer = None;
    let response = egui::Modal::new(Id::new("dialog")).show(ctx, |ui| {
        answer = match dialog {
            Dialog::Color { target, color, hex } => color_dialog(ui, *target, color, hex),
            Dialog::NewDocument { cols, rows } => new_document(ui, cols, rows),
            Dialog::Export { scale, frame_px } => export(ui, scale, *frame_px),
            Dialog::Unsaved { name, then } => unsaved(ui, name, *then),
            Dialog::Error(message) => error(ui, message),
        };
    });
    if answer.is_none() && response.should_close() {
        answer = Some(Answer::Cancel);
    }
    answer
}

/// A row of buttons; returns the label of the one pressed.
fn buttons(ui: &mut Ui, labels: &[&'static str]) -> Option<&'static str> {
    let mut pressed = None;
    ui.horizontal(|ui| {
        for &label in labels {
            if ui.button(label).clicked() {
                pressed = Some(label);
            }
        }
    });
    pressed
}

/// A whole number from 1 to `max`, with its label as accessible name.
fn number(ui: &mut Ui, name: &str, value: &mut u32, max: u32) {
    ui.horizontal(|ui| {
        let label = ui.label(name);
        ui.add(DragValue::new(value).range(1..=max))
            .labelled_by(label.id);
    });
}

fn color_dialog(
    ui: &mut Ui,
    target: Option<ColorId>,
    color: &mut Color32,
    hex: &mut String,
) -> Option<Answer> {
    ui.heading(if target.is_some() {
        "Edit color"
    } else {
        "New color"
    });
    if color_picker::color_picker_color32(ui, color, color_picker::Alpha::Opaque) {
        *hex = to_rgb(*color).to_hex();
    }
    ui.horizontal(|ui| {
        let label = ui.label("Hex");
        let field = ui.text_edit_singleline(hex).labelled_by(label.id);
        if field.changed()
            && let Some(rgb) = Rgb::from_hex(hex.trim().trim_start_matches('#'))
        {
            *color = Color32::from_rgb(rgb.r, rgb.g, rgb.b);
        }
    });
    match buttons(ui, &["OK", "Cancel"])? {
        "OK" => Some(Answer::Color {
            target,
            rgb: to_rgb(*color),
        }),
        _ => Some(Answer::Cancel),
    }
}

fn new_document(ui: &mut Ui, cols: &mut u32, rows: &mut u32) -> Option<Answer> {
    ui.heading("New document");
    number(ui, "Columns", cols, MAX_CANVAS);
    number(ui, "Rows", rows, MAX_CANVAS);
    match buttons(ui, &["Create", "Cancel"])? {
        "Create" => Some(Answer::Create {
            cols: *cols,
            rows: *rows,
        }),
        _ => Some(Answer::Cancel),
    }
}

fn export(ui: &mut Ui, scale: &mut u32, frame_px: (u32, u32)) -> Option<Answer> {
    ui.heading("Export PNG");
    number(ui, "Scale", scale, MAX_SCALE);
    let (width, height) = (
        u64::from(frame_px.0) * u64::from(*scale),
        u64::from(frame_px.1) * u64::from(*scale),
    );
    ui.weak(format!("{width} × {height} pixels"));
    match buttons(ui, &["Export", "Cancel"])? {
        "Export" => Some(Answer::Export { scale: *scale }),
        _ => Some(Answer::Cancel),
    }
}

fn unsaved(ui: &mut Ui, name: &str, then: Pending) -> Option<Answer> {
    ui.heading("Unsaved changes");
    ui.label(format!("Save the changes to \u{201c}{name}\u{201d} first?"));
    match buttons(ui, &["Save changes", "Discard changes", "Cancel"])? {
        "Save changes" => Some(Answer::Save(then)),
        "Discard changes" => Some(Answer::Discard(then)),
        _ => Some(Answer::Cancel),
    }
}

fn error(ui: &mut Ui, message: &str) -> Option<Answer> {
    ui.heading("Something went wrong");
    ui.label(message);
    buttons(ui, &["OK"]).map(|_| Answer::Cancel)
}

fn to_rgb(color: Color32) -> Rgb {
    Rgb::new(color.r(), color.g(), color.b())
}
```

`crates/asciitect_app/src/app.rs` en entier:
```rust
//! The editor window: panels around the canvas, and what buttons, keys and dialogs do.

use asciitect_core::Rgb;
use eframe::egui::{self, Event, Key, Ui, ViewportCommand};

use crate::canvas::{self, Surface};
use crate::colors::{self, ColorRequest};
use crate::dialogs::{self, Answer, Dialog, Pending};
use crate::editor::Editor;
#[cfg(not(target_arch = "wasm32"))]
use crate::files::{self, NativePicker, Picker};
use crate::glyphs::{self, GlyphSheet};
use crate::shortcuts::{self, Action};
use crate::{bars, tools};

/// Width of the tools and colors panel, in points.
const TOOLS_WIDTH: f32 = 184.0;

/// Starting width of the glyph panel, in points.
const GLYPHS_WIDTH: f32 = 220.0;

/// The editor window. `show` draws all of it, so tests drive it without a window.
pub struct App {
    pub editor: Editor,
    /// The open dialog; while there is one, the window behind it ignores keys.
    pub dialog: Option<Dialog>,
    /// Where files are chosen; tests put their own here.
    #[cfg(not(target_arch = "wasm32"))]
    pub picker: Box<dyn Picker>,
    surface: Surface,
    glyph_sheet: GlyphSheet,
    /// The window may close: the changes were saved or discarded.
    quit: bool,
    window_title: String,
}

impl Default for App {
    fn default() -> Self {
        Self {
            editor: Editor::default(),
            dialog: None,
            #[cfg(not(target_arch = "wasm32"))]
            picker: Box::new(NativePicker),
            surface: Surface::default(),
            glyph_sheet: GlyphSheet::default(),
            quit: false,
            window_title: String::new(),
        }
    }
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.window(ui.ctx());
        self.keyboard(ui.ctx());
        let mut clicked = None;
        let mut color_request = None;
        egui::Panel::top("top_bar").show(ui, |ui| {
            clicked = clicked.or(bars::top(ui, &self.editor));
        });
        egui::Panel::bottom("status_bar").show(ui, |ui| bars::status(ui, &self.editor));
        egui::Panel::left("tools")
            .exact_size(TOOLS_WIDTH)
            .resizable(false)
            .show(ui, |ui| {
                clicked = clicked.or(tools::show(ui, &self.editor));
                ui.separator();
                color_request = colors::show(ui, &mut self.editor);
            });
        egui::Panel::right("glyphs")
            .default_size(GLYPHS_WIDTH)
            .show(ui, |ui| {
                glyphs::show(ui, &mut self.editor, &mut self.glyph_sheet)
            });
        egui::CentralPanel::no_frame().show(ui, |ui| {
            canvas::show(ui, &mut self.editor, &mut self.surface);
        });
        if let Some(action) = clicked {
            self.perform(action);
        }
        if let Some(request) = color_request {
            self.dialog = Some(self.color_dialog(request));
        }
        if let Some(dialog) = &mut self.dialog
            && let Some(answer) = dialogs::show(ui.ctx(), dialog)
        {
            self.dialog = None;
            self.answer(answer);
        }
    }

    /// The title last given to the window.
    pub fn window_title(&self) -> &str {
        &self.window_title
    }

    /// Keeps the window title current and asks before closing with unsaved changes.
    fn window(&mut self, ctx: &egui::Context) {
        let title = format!("{} — Asciitect", self.editor.title());
        if title != self.window_title {
            ctx.send_viewport_cmd(ViewportCommand::Title(title.clone()));
            self.window_title = title;
        }
        if self.quit {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else if ctx.input(|i| i.viewport().close_requested()) && self.editor.is_modified() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            if self.dialog.is_none() {
                self.dialog = Some(self.unsaved(Pending::Close));
            }
        }
    }

    /// Does what a button or a shortcut asks.
    pub fn perform(&mut self, action: Action) {
        if let Some(tool) = action.tool() {
            self.editor.session.tool = tool;
            return;
        }
        match action {
            Action::New => self.request(Pending::New),
            Action::Open => self.request(Pending::Open),
            Action::Save => {
                self.save(false);
            }
            Action::SaveAs => {
                self.save(true);
            }
            Action::Export => self.dialog = Some(Dialog::export(self.editor.session.doc())),
            _ => self.edit(action),
        }
    }

    /// The actions that change the drawing, the selection or the view.
    fn edit(&mut self, action: Action) {
        let editor = &mut self.editor;
        let session = &mut editor.session;
        match action {
            Action::Undo => session.undo(),
            Action::Redo => session.redo(),
            Action::Cut => session.cut(),
            Action::Copy => session.copy(),
            Action::Paste => {
                // Under the pointer, else where the selection is, else the top-left corner.
                let at = editor
                    .hover
                    .or_else(|| {
                        session
                            .selection()
                            .map(|rect| (rect.x as i32, rect.y as i32))
                    })
                    .unwrap_or((0, 0));
                session.paste(at.0, at.1);
            }
            Action::Delete => session.delete_selection(),
            Action::SelectAll => session.select_all(),
            Action::Deselect => session.clear_selection(),
            Action::ZoomIn => editor.view.zoom_centered(editor.view.zoom + 1),
            Action::ZoomOut => editor
                .view
                .zoom_centered(editor.view.zoom.saturating_sub(1)),
            Action::ZoomFit => editor.fit_pending = true,
            // Files and tools are handled by `perform`.
            Action::New
            | Action::Open
            | Action::Save
            | Action::SaveAs
            | Action::Export
            | Action::Pencil
            | Action::Eraser
            | Action::Line
            | Action::Rect
            | Action::Fill
            | Action::Picker
            | Action::Select
            | Action::Text => {}
        }
    }

    fn color_dialog(&self, request: ColorRequest) -> Dialog {
        let session = &self.editor.session;
        let palette = &session.doc().palette;
        let (target, id) = match request {
            ColorRequest::Edit(id) => (Some(id), id),
            ColorRequest::Add => (None, session.brush.fg),
        };
        let rgb = palette.get(id).unwrap_or(Rgb::new(255, 255, 255));
        Dialog::color(target, rgb)
    }

    fn unsaved(&self, then: Pending) -> Dialog {
        Dialog::Unsaved {
            name: self.editor.name(),
            then,
        }
    }

    /// Acts on what was chosen in a dialog.
    fn answer(&mut self, answer: Answer) {
        let session = &mut self.editor.session;
        match answer {
            Answer::Cancel => {}
            Answer::Color {
                target: Some(id),
                rgb,
            } => session.set_palette_color(id, rgb),
            Answer::Color { target: None, rgb } => {
                session.brush.fg = session.add_color(rgb);
            }
            Answer::Create { cols, rows } => match Editor::blank(cols, rows) {
                Ok(editor) => self.editor = editor,
                Err(error) => self.fail(error.to_string()),
            },
            Answer::Export { scale } => self.export(scale),
            Answer::Save(then) => {
                if self.save(false) {
                    self.proceed(then);
                }
            }
            Answer::Discard(then) => self.proceed(then),
        }
    }

    /// Asks about unsaved changes before replacing the document or closing.
    fn request(&mut self, then: Pending) {
        if self.editor.is_modified() {
            self.dialog = Some(self.unsaved(then));
        } else {
            self.proceed(then);
        }
    }

    /// Goes on once the changes are saved or may be lost.
    fn proceed(&mut self, then: Pending) {
        match then {
            Pending::New => self.dialog = Some(Dialog::new_document()),
            Pending::Open => self.open(),
            Pending::Close => self.quit = true,
        }
    }

    fn fail(&mut self, message: String) {
        self.dialog = Some(Dialog::Error(message));
    }

    /// Typed text goes to the canvas while the text tool has a cursor; other keys are shortcuts.
    fn keyboard(&mut self, ctx: &egui::Context) {
        if self.dialog.is_some() || ctx.egui_wants_keyboard_input() {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for event in events {
            let typing = self.editor.session.accepts_text();
            match event {
                Event::Copy => self.perform(Action::Copy),
                Event::Cut => self.perform(Action::Cut),
                Event::Paste(_) => self.perform(Action::Paste),
                Event::Text(text) if typing => {
                    for ch in text.chars() {
                        self.editor.session.type_char(ch);
                    }
                }
                Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    if typing && !modifiers.command {
                        let session = &mut self.editor.session;
                        match key {
                            Key::Enter => session.text_newline(),
                            Key::Backspace => session.text_backspace(),
                            Key::Escape => session.end_text(),
                            _ => {}
                        }
                    } else if let Some(action) = shortcuts::resolve(key, modifiers) {
                        self.perform(action);
                    }
                }
                _ => {}
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl App {
    fn open(&mut self) {
        let Some(path) = self.picker.open_project() else {
            return;
        };
        match Editor::open(&path) {
            Ok(editor) => self.editor = editor,
            Err(message) => self.fail(message),
        }
    }

    /// Saves to the document's file, asking for one when `choose` or when it has none.
    /// Returns whether the document is now saved.
    fn save(&mut self, choose: bool) -> bool {
        let path = match &self.editor.path {
            Some(path) if !choose => path.clone(),
            _ => match self.picker.save_project(&self.editor.name()) {
                Some(path) => files::with_extension(path, files::PROJECT_EXTENSION),
                None => return false,
            },
        };
        match self.editor.save(&path) {
            Ok(()) => true,
            Err(message) => {
                self.fail(message);
                false
            }
        }
    }

    fn export(&mut self, scale: u32) {
        let Some(path) = self.picker.save_png(&self.editor.name()) else {
            return;
        };
        let path = files::with_extension(path, files::PNG_EXTENSION);
        if let Err(message) = self.editor.export_png(&path, scale) {
            self.fail(message);
        }
    }
}

/// The browser build gets file access with the web release (lot 5).
#[cfg(target_arch = "wasm32")]
impl App {
    fn open(&mut self) {}

    fn save(&mut self, _choose: bool) -> bool {
        false
    }

    fn export(&mut self, _scale: u32) {}
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: 30 tests unitaires, 10 tests `files` et tous les tests d'interface précédents passent.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS` (la compilation web passe sans `rfd` ni `files`).

```bash
git add Cargo.lock crates/asciitect_app
git commit -m "feat(app): open, save and export with unsaved-changes checks"
```

---
### Task 9: Ne jamais perdre un travail

Toutes les 10 secondes, un document modifié est sauvegardé dans le dossier de récupération ;
la sauvegarde disparaît une fois le document enregistré, ou quand on ferme en abandonnant
les changements. Au lancement suivant un arrêt brutal, l'application propose de reprendre
le travail. Une sauvegarde qui échoue s'affiche dans la barre d'état et n'arrête pas le
dessin.

**Files:**
- Create: `crates/asciitect_app/src/recovery.rs`, `crates/asciitect_app/tests/recovery.rs`
- Modify: `crates/asciitect_app/src/lib.rs`, `crates/asciitect_app/src/main.rs`, `crates/asciitect_app/src/app.rs`, `crates/asciitect_app/src/bars.rs`, `crates/asciitect_app/src/dialogs.rs`, `crates/asciitect_app/tests/common/mod.rs`

**Interfaces:**
- Consumes: `Recovery::{new, store, list, clear}`, `read_project`, `write_project` (lot 1a) ; `Editor::{recovered, is_modified}` (tâche 4).
- Produces (hors cible web) :
  - `recovery::INTERVAL = 10.0`, `recovery::data_dir(var) -> Option<PathBuf>`, `recovery::recovery_dir() -> Option<PathBuf>`.
  - `recovery::Autosave` : `new(dir)`, `named(dir, name)`, `leftovers()`, `tick(now, editor) -> io::Result<f64>`, `clear()`, `recover(path) -> Result<Editor, String>`, `discard(paths)`.
  - `App::with_recovery(self, dir: PathBuf) -> Self`.
  - Dialogue `Recover(Vec<PathBuf>)`, réponses `Recover(PathBuf)` et `DiscardBackups(Vec<PathBuf>)`.
  - `bars::status(ui, editor, notice: Option<&str>)`.
  - Aide de test `window_of(app: App) -> Window`.

Le dossier de récupération ne passe pas par l'option `persistence` d'eframe, qui ajouterait `serde` et `ron` : `data_dir` suit les conventions de chaque système à partir des variables d'environnement, et se teste avec des variables simulées. Le nom de chaque sauvegarde porte l'heure de lancement et le numéro du processus, pour que deux fenêtres ne partagent jamais un fichier. Une sauvegarde reprise devient tout de suite celle du lancement en cours, puis l'ancien fichier disparaît : le travail a toujours une copie sur le disque.

- [ ] **Step 1: Écrire les tests qui échouent**

Dans `crates/asciitect_app/tests/common/mod.rs`:
```diff
@@ -15,6 +15,11 @@ pub type Window = Harness<'static, App>;
 pub fn window() -> Window {
     let mut app = App::new();
     app.editor = Editor::blank(16, 8).unwrap();
+    window_of(app)
+}
+
+/// The window at its usual size, showing `app`.
+pub fn window_of(app: App) -> Window {
     let mut window = Harness::builder()
         .with_size(vec2(1240.0, 820.0))
         // Frames of a real screen, so two quick clicks make a double-click.
```

`crates/asciitect_app/tests/recovery.rs`:
```rust
mod common;

use std::path::Path;

use asciitect_app::App;
use asciitect_app::dialogs::Dialog;
use asciitect_app::editor::Editor;
use asciitect_io::{Recovery, write_project};
use common::*;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

/// Leaves a backup in `dir` as a run that crashed would, and returns its document.
fn crashed_run(dir: &Path, name: &str) -> asciitect_core::Document {
    let mut editor = Editor::blank(5, 2).unwrap();
    editor.session.pointer_down(3, 1);
    editor.session.pointer_up(3, 1);
    let doc = editor.session.into_document();
    Recovery::new(dir)
        .store(name, &write_project(&doc))
        .unwrap();
    doc
}

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn files(dir: &Path) -> Vec<String> {
    Recovery::new(dir)
        .list()
        .iter()
        .map(|path| path.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn work_left_by_a_crash_is_offered_and_recovered() {
    let dir = tempfile::tempdir().unwrap();
    let lost = crashed_run(dir.path(), "session-crashed");
    let mut window = window_of(App::new().with_recovery(dir.path().to_owned()));
    assert!(matches!(window.state().dialog, Some(Dialog::Recover(_))));
    press(&mut window, "Recover");
    let editor = &window.state().editor;
    assert_eq!(editor.session.doc(), &lost);
    assert_eq!(
        editor.title(),
        "Untitled *",
        "recovered work still needs saving"
    );
    let left = files(dir.path());
    assert_eq!(left.len(), 1);
    assert_ne!(
        left[0], "session-crashed.asciitect",
        "the backup now belongs to this run"
    );
}

#[test]
fn backups_can_be_discarded() {
    let dir = tempfile::tempdir().unwrap();
    crashed_run(dir.path(), "session-one");
    crashed_run(dir.path(), "session-two");
    let mut window = window_of(App::new().with_recovery(dir.path().to_owned()));
    window.get_by_label("2 backups were found; the most recent opens, the others wait.");
    press(&mut window, "Discard backups");
    assert!(window.state().dialog.is_none());
    assert!(files(dir.path()).is_empty());
}

#[test]
fn later_keeps_the_backups_for_the_next_launch() {
    let dir = tempfile::tempdir().unwrap();
    crashed_run(dir.path(), "session-one");
    let mut window = window_of(App::new().with_recovery(dir.path().to_owned()));
    press(&mut window, "Later");
    assert!(window.state().dialog.is_none());
    assert_eq!(files(dir.path()), vec!["session-one.asciitect"]);
}

#[test]
fn without_backups_nothing_is_asked() {
    let dir = tempfile::tempdir().unwrap();
    let window = window_of(App::new().with_recovery(dir.path().to_owned()));
    assert!(window.state().dialog.is_none());
}

#[test]
fn an_unreadable_backup_says_so_and_stays() {
    let dir = tempfile::tempdir().unwrap();
    Recovery::new(dir.path())
        .store("session-broken", "not a project")
        .unwrap();
    let mut window = window_of(App::new().with_recovery(dir.path().to_owned()));
    press(&mut window, "Recover");
    assert!(matches!(window.state().dialog, Some(Dialog::Error(_))));
    assert_eq!(files(dir.path()), vec!["session-broken.asciitect"]);
}
```

`crates/asciitect_app/src/recovery.rs` (le module de tests seul pour l'instant):
```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn edited() -> Editor {
        let mut editor = Editor::blank(4, 3).unwrap();
        editor.session.pointer_down(1, 1);
        editor.session.pointer_up(1, 1);
        editor
    }

    fn backups(dir: &Path) -> Vec<PathBuf> {
        Recovery::new(dir).list()
    }

    #[test]
    fn a_changed_document_is_backed_up_after_the_interval() {
        let dir = tempfile::tempdir().unwrap();
        let mut autosave = Autosave::new(dir.path().to_owned());
        let editor = edited();
        assert_eq!(autosave.tick(1.0, &editor).unwrap(), INTERVAL - 1.0);
        assert!(backups(dir.path()).is_empty(), "too early");
        autosave.tick(INTERVAL, &editor).unwrap();
        let files = backups(dir.path());
        assert_eq!(files.len(), 1);
        let text = std::fs::read_to_string(&files[0]).unwrap();
        assert_eq!(&read_project(&text).unwrap(), editor.session.doc());
    }

    #[test]
    fn a_saved_document_needs_no_backup() {
        let dir = tempfile::tempdir().unwrap();
        let mut autosave = Autosave::new(dir.path().to_owned());
        let mut editor = edited();
        autosave.tick(INTERVAL, &editor).unwrap();
        editor.mark_saved(dir.path().join("art.asciitect"));
        autosave.tick(2.0 * INTERVAL, &editor).unwrap();
        assert!(backups(dir.path()).is_empty());
        let blank = Editor::blank(4, 3).unwrap();
        autosave.tick(3.0 * INTERVAL, &blank).unwrap();
        assert!(
            backups(dir.path()).is_empty(),
            "an untouched document has nothing to keep"
        );
    }

    #[test]
    fn a_backup_from_an_earlier_run_is_recovered_without_a_gap() {
        let dir = tempfile::tempdir().unwrap();
        let editor = edited();
        let mut crashed = Autosave::named(dir.path().to_owned(), "session-crashed".to_owned());
        crashed.tick(INTERVAL, &editor).unwrap();
        let mut next = Autosave::named(dir.path().to_owned(), "session-next".to_owned());
        let leftovers = next.leftovers();
        assert_eq!(leftovers.len(), 1);
        let recovered = next.recover(&leftovers[0]).unwrap();
        assert_eq!(recovered.session.doc(), editor.session.doc());
        assert!(recovered.is_modified());
        let files = backups(dir.path());
        assert_eq!(files.len(), 1, "the old file went once the new one existed");
        assert!(files[0].ends_with("session-next.asciitect"));
        assert!(
            next.leftovers().is_empty(),
            "this run's own backup is not a leftover"
        );
    }

    #[test]
    fn a_failed_backup_is_reported_and_the_work_goes_on() {
        let dir = tempfile::tempdir().unwrap();
        let blocked = dir.path().join("not-a-folder");
        std::fs::write(&blocked, "x").unwrap();
        let mut autosave = Autosave::new(blocked);
        let mut editor = edited();
        assert!(autosave.tick(INTERVAL, &editor).is_err());
        editor.session.pointer_down(2, 2);
        editor.session.pointer_up(2, 2);
        assert!(
            autosave.tick(2.0 * INTERVAL, &editor).is_err(),
            "it keeps trying"
        );
    }

    #[test]
    fn the_data_folder_follows_the_system_conventions() {
        let vars = |name: &str| match name {
            "APPDATA" => Some("C:/Users/ada/AppData/Roaming".to_owned()),
            "HOME" => Some("/home/ada".to_owned()),
            _ => None,
        };
        let expected = if cfg!(windows) {
            PathBuf::from("C:/Users/ada/AppData/Roaming/Asciitect")
        } else if cfg!(target_os = "macos") {
            PathBuf::from("/home/ada/Library/Application Support/Asciitect")
        } else {
            PathBuf::from("/home/ada/.local/share/asciitect")
        };
        assert_eq!(data_dir(vars), Some(expected));
        assert_eq!(data_dir(|_| None), None);
    }
}
```

Dans `crates/asciitect_app/src/lib.rs`:
```diff
@@ -12,6 +12,8 @@ pub mod files;
 pub mod frame;
 pub mod glyphs;
 pub mod icons;
+#[cfg(not(target_arch = "wasm32"))]
+pub mod recovery;
 pub mod shortcuts;
 pub mod theme;
 mod tools;
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: échec de compilation, `cannot find type 'Autosave'` et `no method named 'with_recovery'`.

- [ ] **Step 3: Écrire la récupération**

En tête de `crates/asciitect_app/src/recovery.rs`:
```rust
//! Automatic backups of unsaved work, offered again after a crash. Desktop only.

use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use asciitect_io::{Recovery, read_project, write_project};

use crate::editor::Editor;

/// Seconds between two backups of a changed document.
pub const INTERVAL: f64 = 10.0;

/// Where Asciitect keeps its own files: `%APPDATA%\Asciitect` on Windows,
/// `~/Library/Application Support/Asciitect` on macOS, `~/.local/share/asciitect` elsewhere.
pub fn data_dir(var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if cfg!(windows) {
        var("APPDATA").map(|dir| PathBuf::from(dir).join("Asciitect"))
    } else if cfg!(target_os = "macos") {
        let home = PathBuf::from(var("HOME")?);
        Some(home.join("Library/Application Support/Asciitect"))
    } else {
        let data = var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| var("HOME").map(|home| PathBuf::from(home).join(".local/share")))?;
        Some(data.join("asciitect"))
    }
}

/// The backup folder of this user, from the real environment.
pub fn recovery_dir() -> Option<PathBuf> {
    data_dir(|name| std::env::var(name).ok()).map(|dir| dir.join("recovery"))
}

/// Backs up the open document every `INTERVAL` seconds while it has unsaved changes.
pub struct Autosave {
    recovery: Recovery,
    /// This launch's backup name, so two windows never share a file.
    name: String,
    /// The revision in the backup file, `None` when there is no file.
    stored: Option<u64>,
    next_at: f64,
}

impl Autosave {
    /// Backups named after this launch: its start time and process.
    pub fn new(dir: PathBuf) -> Self {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_millis());
        Self::named(dir, format!("session-{millis:016}-{}", std::process::id()))
    }

    /// `name` uses letters, digits, `-` and `_` only.
    pub fn named(dir: PathBuf, name: String) -> Self {
        Self {
            recovery: Recovery::new(dir),
            name,
            stored: None,
            next_at: INTERVAL,
        }
    }

    /// Backups left by earlier runs, oldest first.
    pub fn leftovers(&self) -> Vec<PathBuf> {
        let own = format!("{}.asciitect", self.name);
        self.recovery
            .list()
            .into_iter()
            .filter(|path| path.file_name().is_none_or(|name| *name != *own))
            .collect()
    }

    /// Called every frame with the time in seconds. Backs up a changed document once
    /// the interval has passed, removes the backup once the document is saved.
    /// Returns the seconds until the next check.
    pub fn tick(&mut self, now: f64, editor: &Editor) -> io::Result<f64> {
        if now < self.next_at {
            return Ok(self.next_at - now);
        }
        self.next_at = now + INTERVAL;
        if !editor.is_modified() {
            self.clear()?;
        } else if self.stored != Some(editor.session.revision()) {
            self.store(editor)?;
        }
        Ok(INTERVAL)
    }

    fn store(&mut self, editor: &Editor) -> io::Result<()> {
        let text = write_project(editor.session.doc());
        self.recovery.store(&self.name, &text)?;
        self.stored = Some(editor.session.revision());
        Ok(())
    }

    /// Removes this run's backup: the work is saved, or it was deliberately dropped.
    pub fn clear(&mut self) -> io::Result<()> {
        if self.stored.take().is_some() {
            self.recovery.clear(&self.name)?;
        }
        Ok(())
    }

    /// Opens a backup left by an earlier run. It becomes this run's backup at once,
    /// then the old file goes: the work is never without a copy on disk.
    pub fn recover(&mut self, path: &Path) -> Result<Editor, String> {
        let about = |error: &dyn std::fmt::Display| format!("{}: {error}", path.display());
        let text = std::fs::read_to_string(path).map_err(|e| about(&e))?;
        let doc = read_project(&text).map_err(|e| about(&e))?;
        let editor = Editor::recovered(doc);
        self.store(&editor).map_err(|e| about(&e))?;
        std::fs::remove_file(path).map_err(|e| about(&e))?;
        Ok(editor)
    }

    /// Deletes backups of earlier runs.
    pub fn discard(&self, paths: &[PathBuf]) -> io::Result<()> {
        for path in paths {
            std::fs::remove_file(path)?;
        }
        Ok(())
    }
}
```

Dans `crates/asciitect_app/src/dialogs.rs`:
```diff
@@ -1,5 +1,7 @@
 //! Modal dialogs. A dialog only collects an answer; the window acts on it.
 
+use std::path::PathBuf;
+
 use asciitect_core::{ColorId, Document, MAX_CANVAS, Rgb};
 use asciitect_render::MAX_SCALE;
 use eframe::egui::{self, Color32, DragValue, Id, Ui, color_picker};
@@ -35,6 +37,8 @@ pub enum Dialog {
         then: Pending,
     },
     Error(String),
+    /// Backups left by a run that ended before its work was saved, oldest first.
+    Recover(Vec<PathBuf>),
 }
 
 impl Dialog {
@@ -68,11 +72,22 @@ impl Dialog {
 #[derive(Debug, PartialEq, Eq)]
 pub enum Answer {
     Cancel,
-    Color { target: Option<ColorId>, rgb: Rgb },
-    Create { cols: u32, rows: u32 },
-    Export { scale: u32 },
+    Color {
+        target: Option<ColorId>,
+        rgb: Rgb,
+    },
+    Create {
+        cols: u32,
+        rows: u32,
+    },
+    Export {
+        scale: u32,
+    },
     Save(Pending),
     Discard(Pending),
+    /// Opens this backup.
+    Recover(PathBuf),
+    DiscardBackups(Vec<PathBuf>),
 }
 
 /// Shows the dialog; returns the answer once a button is pressed or the dialog is dismissed.
@@ -85,6 +100,7 @@ pub fn show(ctx: &egui::Context, dialog: &mut Dialog) -> Option<Answer> {
             Dialog::Export { scale, frame_px } => export(ui, scale, *frame_px),
             Dialog::Unsaved { name, then } => unsaved(ui, name, *then),
             Dialog::Error(message) => error(ui, message),
+            Dialog::Recover(files) => recover(ui, files),
         };
     });
     if answer.is_none() && response.should_close() {
@@ -190,6 +206,22 @@ fn error(ui: &mut Ui, message: &str) -> Option<Answer> {
     buttons(ui, &["OK"]).map(|_| Answer::Cancel)
 }
 
+fn recover(ui: &mut Ui, files: &[PathBuf]) -> Option<Answer> {
+    ui.heading("Recover unsaved work");
+    ui.label("Asciitect closed before this work was saved.");
+    if files.len() > 1 {
+        ui.weak(format!(
+            "{} backups were found; the most recent opens, the others wait.",
+            files.len()
+        ));
+    }
+    match buttons(ui, &["Recover", "Discard backups", "Later"])? {
+        "Recover" => files.last().cloned().map(Answer::Recover),
+        "Discard backups" => Some(Answer::DiscardBackups(files.to_vec())),
+        _ => Some(Answer::Cancel),
+    }
+}
+
 fn to_rgb(color: Color32) -> Rgb {
     Rgb::new(color.r(), color.g(), color.b())
 }
```

Dans `crates/asciitect_app/src/bars.rs`:
```diff
@@ -5,6 +5,7 @@ use eframe::egui::{self, Ui};
 use crate::editor::Editor;
 use crate::icons::{self, Icon};
 use crate::shortcuts::Action;
+use crate::theme;
 
 /// An icon button for an action: named by the action's label, with its shortcut in the tooltip.
 pub fn action_button(
@@ -68,8 +69,8 @@ pub fn top(ui: &mut Ui, editor: &Editor) -> Option<Action> {
     clicked
 }
 
-/// Canvas size and the cell under the pointer.
-pub fn status(ui: &mut Ui, editor: &Editor) {
+/// Canvas size, the cell under the pointer, and a problem worth knowing, if any.
+pub fn status(ui: &mut Ui, editor: &Editor, notice: Option<&str>) {
     ui.horizontal(|ui| {
         let doc = editor.session.doc();
         ui.weak(format!("{} × {} cells", doc.cols(), doc.rows()));
@@ -77,5 +78,9 @@ pub fn status(ui: &mut Ui, editor: &Editor) {
             ui.separator();
             ui.weak(format!("{x}, {y}"));
         }
+        if let Some(notice) = notice {
+            ui.separator();
+            ui.colored_label(theme::RED, notice);
+        }
     });
 }
```

Dans `crates/asciitect_app/src/app.rs`:
```diff
@@ -1,6 +1,8 @@
 //! The editor window: panels around the canvas, and what buttons, keys and dialogs do.
 
 use asciitect_core::Rgb;
+use std::path::PathBuf;
+
 use eframe::egui::{self, Event, Key, Ui, ViewportCommand};
 
 use crate::canvas::{self, Surface};
@@ -10,6 +12,8 @@ use crate::editor::Editor;
 #[cfg(not(target_arch = "wasm32"))]
 use crate::files::{self, NativePicker, Picker};
 use crate::glyphs::{self, GlyphSheet};
+#[cfg(not(target_arch = "wasm32"))]
+use crate::recovery::Autosave;
 use crate::shortcuts::{self, Action};
 use crate::{bars, tools};
 
@@ -27,6 +31,10 @@ pub struct App {
     /// Where files are chosen; tests put their own here.
     #[cfg(not(target_arch = "wasm32"))]
     pub picker: Box<dyn Picker>,
+    #[cfg(not(target_arch = "wasm32"))]
+    autosave: Option<Autosave>,
+    /// A problem shown in the status bar, such as a failed backup.
+    notice: Option<String>,
     surface: Surface,
     glyph_sheet: GlyphSheet,
     /// The window may close: the changes were saved or discarded.
@@ -41,6 +49,9 @@ impl Default for App {
             dialog: None,
             #[cfg(not(target_arch = "wasm32"))]
             picker: Box::new(NativePicker),
+            #[cfg(not(target_arch = "wasm32"))]
+            autosave: None,
+            notice: None,
             surface: Surface::default(),
             glyph_sheet: GlyphSheet::default(),
             quit: false,
@@ -56,13 +67,16 @@ impl App {
 
     pub fn show(&mut self, ui: &mut Ui) {
         self.window(ui.ctx());
+        self.backup(ui.ctx());
         self.keyboard(ui.ctx());
         let mut clicked = None;
         let mut color_request = None;
         egui::Panel::top("top_bar").show(ui, |ui| {
             clicked = clicked.or(bars::top(ui, &self.editor));
         });
-        egui::Panel::bottom("status_bar").show(ui, |ui| bars::status(ui, &self.editor));
+        egui::Panel::bottom("status_bar").show(ui, |ui| {
+            bars::status(ui, &self.editor, self.notice.as_deref());
+        });
         egui::Panel::left("tools")
             .exact_size(TOOLS_WIDTH)
             .resizable(false)
@@ -222,6 +236,8 @@ impl App {
                 }
             }
             Answer::Discard(then) => self.proceed(then),
+            Answer::Recover(path) => self.recover(&path),
+            Answer::DiscardBackups(paths) => self.discard_backups(&paths),
         }
     }
 
@@ -239,7 +255,10 @@ impl App {
         match then {
             Pending::New => self.dialog = Some(Dialog::new_document()),
             Pending::Open => self.open(),
-            Pending::Close => self.quit = true,
+            Pending::Close => {
+                self.quit = true;
+                self.forget_backup();
+            }
         }
     }
 
@@ -290,6 +309,60 @@ impl App {
 
 #[cfg(not(target_arch = "wasm32"))]
 impl App {
+    /// Backs up unsaved work in `dir`, and offers the backups an earlier run left there.
+    pub fn with_recovery(mut self, dir: PathBuf) -> Self {
+        let autosave = Autosave::new(dir);
+        let leftovers = autosave.leftovers();
+        if !leftovers.is_empty() {
+            self.dialog = Some(Dialog::Recover(leftovers));
+        }
+        self.autosave = Some(autosave);
+        self
+    }
+
+    fn backup(&mut self, ctx: &egui::Context) {
+        let Some(autosave) = &mut self.autosave else {
+            return;
+        };
+        let wait = match autosave.tick(ctx.input(|i| i.time), &self.editor) {
+            Ok(wait) => {
+                self.notice = None;
+                wait
+            }
+            Err(error) => {
+                self.notice = Some(format!("Automatic backup failed: {error}"));
+                crate::recovery::INTERVAL
+            }
+        };
+        // Wake up for the next backup even if nothing else happens.
+        ctx.request_repaint_after(std::time::Duration::from_secs_f64(wait));
+    }
+
+    fn forget_backup(&mut self) {
+        if let Some(autosave) = &mut self.autosave {
+            // Closing anyway: a backup that cannot be removed is offered next time.
+            let _ = autosave.clear();
+        }
+    }
+
+    fn recover(&mut self, path: &std::path::Path) {
+        let Some(autosave) = &mut self.autosave else {
+            return;
+        };
+        match autosave.recover(path) {
+            Ok(editor) => self.editor = editor,
+            Err(message) => self.fail(message),
+        }
+    }
+
+    fn discard_backups(&mut self, paths: &[PathBuf]) {
+        if let Some(autosave) = &self.autosave
+            && let Err(error) = autosave.discard(paths)
+        {
+            self.fail(format!("Could not remove a backup: {error}"));
+        }
+    }
+
     fn open(&mut self) {
         let Some(path) = self.picker.open_project() else {
             return;
@@ -333,6 +406,14 @@ impl App {
 /// The browser build gets file access with the web release (lot 5).
 #[cfg(target_arch = "wasm32")]
 impl App {
+    fn backup(&mut self, _ctx: &egui::Context) {}
+
+    fn forget_backup(&mut self) {}
+
+    fn recover(&mut self, _path: &std::path::Path) {}
+
+    fn discard_backups(&mut self, _paths: &[PathBuf]) {}
+
     fn open(&mut self) {}
 
     fn save(&mut self, _choose: bool) -> bool {
```

Dans `crates/asciitect_app/src/main.rs`:
```diff
@@ -15,7 +15,12 @@ fn main() -> eframe::Result {
         options,
         Box::new(|cc| {
             asciitect_app::theme::apply(&cc.egui_ctx);
-            Ok(Box::new(asciitect_app::App::new()))
+            let app = asciitect_app::App::new();
+            let app = match asciitect_app::recovery::recovery_dir() {
+                Some(dir) => app.with_recovery(dir),
+                None => app,
+            };
+            Ok(Box::new(app))
         }),
     )
 }
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app`
Expected: 35 tests unitaires, 5 tests `recovery` et tous les tests d'interface précédents passent.

- [ ] **Step 5: Vérification complète et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`.

```bash
git add crates/asciitect_app
git commit -m "feat(app): automatic backups and recovery after a crash"
```

---
### Task 10: Aide, crédits de la police et parcours complet du lot 1

La touche F1 et un bouton ouvrent la liste de tous les raccourcis, lue dans la table, et les
crédits de la police intégrée, que la spec demande d'afficher dans le logiciel. Le test
d'acceptation rejoue, par la fenêtre seule, la définition de « terminé » du lot 1 : dessiner
une image fixe en couleurs avec la police intégrée, l'enregistrer, la rouvrir, l'exporter en
PNG, et retrouver dans le PNG le dessin au pixel près.

**Files:**
- Create: `crates/asciitect_app/tests/acceptance.rs`
- Modify: `crates/asciitect_io/src/builtin.rs`, `crates/asciitect_io/src/lib.rs`, `crates/asciitect_app/src/shortcuts.rs`, `crates/asciitect_app/src/icons.rs`, `crates/asciitect_app/src/bars.rs`, `crates/asciitect_app/src/dialogs.rs`, `crates/asciitect_app/src/app.rs`

**Interfaces:**
- Consumes: tout ce qui précède ; `render_frame` pour comparer l'export.
- Produces:
  - `asciitect_io::DEFAULT_FONT_CREDIT: &str`, en anglais comme l'interface.
  - Action `Help` (F1), icône `Keyboard` (reprise de Sortypix), dialogue `Help`.

- [ ] **Step 1: Écrire les tests qui échouent**

`crates/asciitect_app/tests/acceptance.rs`:
```rust
//! Lot 1 is done when a person draws a still image in color with a built-in font,
//! saves it, opens it again and exports it as PNG. This test does exactly that,
//! through the window only.

mod common;

use std::path::PathBuf;

use asciitect_app::colors::swatch_name;
use asciitect_app::files::Picker;
use asciitect_core::ColorId;
use asciitect_io::DEFAULT_FONT_CREDIT;
use asciitect_render::render_frame;
use common::*;
use eframe::egui::accesskit::Role;
use eframe::egui::{Event, Key, Modifiers, PointerButton};
use egui_kittest::kittest::Queryable;

struct Files {
    project: PathBuf,
    png: PathBuf,
}

impl Picker for Files {
    fn open_project(&self) -> Option<PathBuf> {
        Some(self.project.clone())
    }

    fn save_project(&self, _suggested_name: &str) -> Option<PathBuf> {
        Some(self.project.clone())
    }

    fn save_png(&self, _suggested_name: &str) -> Option<PathBuf> {
        Some(self.png.clone())
    }
}

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn key(window: &mut Window, modifiers: Modifiers, key: Key) {
    window.key_press_modifiers(modifiers, key);
    window.run();
}

fn right_click(window: &mut Window, label: &str) {
    let pos = window.get_by_label(label).rect().center();
    send(
        window,
        [
            Event::PointerMoved(pos),
            button(pos, PointerButton::Secondary, true),
            button(pos, PointerButton::Secondary, false),
        ],
    );
}

#[test]
fn draw_save_reopen_and_export() {
    let dir = tempfile::tempdir().unwrap();
    let files = Files {
        project: dir.path().join("sprite.asciitect"),
        png: dir.path().join("sprite.png"),
    };
    let (project, png) = (files.project.clone(), files.png.clone());
    let mut window = window();
    window.state_mut().picker = Box::new(files);

    // A yellow "@" outline on a blue background, then a red "A".
    press(&mut window, "Glyph @");
    press(&mut window, &swatch_name(ColorId(14)));
    right_click(&mut window, &swatch_name(ColorId(1)));
    key(&mut window, Modifiers::NONE, Key::U);
    drag(&mut window, &[(1, 1), (6, 4)]);
    press(&mut window, "Glyph A");
    press(&mut window, &swatch_name(ColorId(12)));
    press(&mut window, "None");
    key(&mut window, Modifiers::NONE, Key::B);
    click(&mut window, 3, 2);
    assert_eq!(char_at(&window, 1, 1), Some('@'));
    assert_eq!(char_at(&window, 3, 2), Some('A'));
    let drawn = window.state().editor.session.doc().clone();

    key(&mut window, Modifiers::COMMAND, Key::S);
    assert_eq!(window.state().editor.title(), "sprite");

    key(&mut window, Modifiers::COMMAND, Key::N);
    press(&mut window, "Create");
    assert_eq!(painted(&window), 0);

    key(&mut window, Modifiers::COMMAND, Key::O);
    assert_eq!(window.state().editor.session.doc(), &drawn);

    key(&mut window, Modifiers::COMMAND, Key::E);
    press(&mut window, "Export");
    let bytes = std::fs::read(&png).unwrap();
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    rgba.truncate(info.buffer_size());
    let expected = render_frame(&drawn, 0, 4).unwrap();
    assert_eq!((info.width, info.height), (expected.width, expected.height));
    assert!(
        rgba == expected.rgba,
        "the PNG holds the drawing, pixel for pixel"
    );
    assert!(project.exists());
}

#[test]
fn help_lists_the_shortcuts_and_credits_the_font() {
    let mut window = window();
    key(&mut window, Modifiers::NONE, Key::F1);
    window.get_by_label("Ctrl+Shift+S");
    window.get_by_label(DEFAULT_FONT_CREDIT);
    press(&mut window, "Close");
    assert!(window.state().dialog.is_none());
}
```

Dans `crates/asciitect_io/src/builtin.rs`, la constante et son test:
```diff
@@ -4,6 +4,9 @@ use crate::fontfile::read_font_file;
 
 const DEFAULT_FONT: &str = include_str!("../assets/default.asciifont");
 
+/// Where the built-in font comes from, as the window shows it.
+pub const DEFAULT_FONT_CREDIT: &str = "The built-in 8×8 font comes from font8x8 by Daniel Hepper, after the IBM VGA fonts and the work of Marcel Sondaar. Its glyphs are in the public domain.";
+
 /// The font every new document starts with: 8x8, printable ASCII.
 pub fn default_font() -> Font {
     read_font_file(DEFAULT_FONT).expect("the built-in font is valid")
@@ -16,6 +19,12 @@ mod tests {
     use super::*;
     use asciitect_core::GlyphId;
 
+    #[test]
+    fn the_credit_names_the_source_of_the_font() {
+        assert!(DEFAULT_FONT_CREDIT.contains("font8x8"));
+        assert!(DEFAULT_FONT_CREDIT.contains("public domain"));
+    }
+
     #[test]
     fn covers_printable_ascii_with_ids_equal_to_codes() {
         let font = default_font();
```

Dans `crates/asciitect_io/src/lib.rs`:
```diff
@@ -7,7 +7,7 @@ mod fontfile;
 mod project;
 mod text;
 
-pub use builtin::default_font;
+pub use builtin::{DEFAULT_FONT_CREDIT, default_font};
 pub use export::{ExportError, encode_png, export_png};
 pub use fontfile::{read_font_file, write_font_file};
 pub use project::{read_project, write_project};
```

- [ ] **Step 2: Lancer les tests, constater l'échec**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app --test acceptance`
Expected: le test `help_lists_the_shortcuts_and_credits_the_font` échoue (aucun libellé `Ctrl+Shift+S` : F1 ne fait rien encore). Le test `draw_save_reopen_and_export` passe déjà : il confirme que les tâches 3 à 9 livrent le lot.

- [ ] **Step 3: Écrire l'aide**

Dans `crates/asciitect_app/src/shortcuts.rs`:
```diff
@@ -30,6 +30,7 @@ pub enum Action {
     Picker,
     Select,
     Text,
+    Help,
 }
 
 /// A key, with or without Ctrl (Cmd on a Mac) and Shift.
@@ -57,7 +58,7 @@ const fn ctrl(key: Key) -> Option<Binding> {
 }
 
 impl Action {
-    pub const ALL: [Action; 24] = [
+    pub const ALL: [Action; 25] = [
         Self::New,
         Self::Open,
         Self::Save,
@@ -82,6 +83,7 @@ impl Action {
         Self::Picker,
         Self::Select,
         Self::Text,
+        Self::Help,
     ];
 
     /// The name shown in tooltips; buttons are found by it in tests.
@@ -111,6 +113,7 @@ impl Action {
             Self::Picker => "Color picker",
             Self::Select => "Select",
             Self::Text => "Text",
+            Self::Help => "Shortcuts and credits",
         }
     }
 
@@ -144,6 +147,7 @@ impl Action {
             Self::Picker => plain(Key::I),
             Self::Select => plain(Key::M),
             Self::Text => plain(Key::T),
+            Self::Help => plain(Key::F1),
         }
     }
 
```

Dans `crates/asciitect_app/src/icons.rs`:
```diff
@@ -26,10 +26,11 @@ pub enum Icon {
     Picker,
     Select,
     Text,
+    Keyboard,
 }
 
 impl Icon {
-    pub const ALL: [Icon; 17] = [
+    pub const ALL: [Icon; 18] = [
         Self::New,
         Self::Open,
         Self::Save,
@@ -47,6 +48,7 @@ impl Icon {
         Self::Picker,
         Self::Select,
         Self::Text,
+        Self::Keyboard,
     ];
 }
 
@@ -244,6 +246,16 @@ pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32) {
                 y += 5.0;
             }
         }
+        Icon::Keyboard => {
+            let body = Rect::from_center_size(center, vec2(22.0, 16.0));
+            painter.rect_stroke(body, 3.0, stroke, StrokeKind::Inside);
+            for x in [-6.0, -2.0, 2.0, 6.0] {
+                for y in [-3.0, 1.0] {
+                    painter.circle_filled(at(x, y), 0.8, color);
+                }
+            }
+            line(&[(-5.0, 5.0), (5.0, 5.0)]);
+        }
         Icon::Text => {
             line(&[(-7.0, -6.0), (-7.0, -8.0), (7.0, -8.0), (7.0, -6.0)]);
             line(&[(0.0, -8.0), (0.0, 8.0)]);
```

Dans `crates/asciitect_app/src/bars.rs`:
```diff
@@ -55,7 +55,11 @@ pub fn top(ui: &mut Ui, editor: &Editor) -> Option<Action> {
         ui.label(egui::RichText::new(editor.title()).strong());
         // Right to left: the first button added is the rightmost.
         ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
-            for (icon, action) in [(Icon::Fit, Action::ZoomFit), (Icon::ZoomIn, Action::ZoomIn)] {
+            for (icon, action) in [
+                (Icon::Keyboard, Action::Help),
+                (Icon::Fit, Action::ZoomFit),
+                (Icon::ZoomIn, Action::ZoomIn),
+            ] {
                 if action_button(ui, icon, action, false, true) {
                     clicked = Some(action);
                 }
```

Dans `crates/asciitect_app/src/dialogs.rs`:
```diff
@@ -3,10 +3,12 @@
 use std::path::PathBuf;
 
 use asciitect_core::{ColorId, Document, MAX_CANVAS, Rgb};
+use asciitect_io::DEFAULT_FONT_CREDIT;
 use asciitect_render::MAX_SCALE;
 use eframe::egui::{self, Color32, DragValue, Id, Ui, color_picker};
 
 use crate::editor::NEW_SIZE;
+use crate::shortcuts::{Action, describe};
 
 /// What to do once unsaved changes are saved or discarded.
 #[derive(Clone, Copy, Debug, PartialEq, Eq)]
@@ -39,6 +41,8 @@ pub enum Dialog {
     Error(String),
     /// Backups left by a run that ended before its work was saved, oldest first.
     Recover(Vec<PathBuf>),
+    /// Every shortcut, and where the built-in font comes from.
+    Help,
 }
 
 impl Dialog {
@@ -101,6 +105,7 @@ pub fn show(ctx: &egui::Context, dialog: &mut Dialog) -> Option<Answer> {
             Dialog::Unsaved { name, then } => unsaved(ui, name, *then),
             Dialog::Error(message) => error(ui, message),
             Dialog::Recover(files) => recover(ui, files),
+            Dialog::Help => help(ui),
         };
     });
     if answer.is_none() && response.should_close() {
@@ -222,6 +227,21 @@ fn recover(ui: &mut Ui, files: &[PathBuf]) -> Option<Answer> {
     }
 }
 
+fn help(ui: &mut Ui) -> Option<Answer> {
+    ui.heading("Shortcuts");
+    egui::Grid::new("shortcuts").striped(true).show(ui, |ui| {
+        for action in Action::ALL {
+            ui.label(action.label());
+            ui.weak(action.binding().map(describe).unwrap_or_default());
+            ui.end_row();
+        }
+    });
+    ui.separator();
+    ui.heading("Credits");
+    ui.label(DEFAULT_FONT_CREDIT);
+    buttons(ui, &["Close"]).map(|_| Answer::Cancel)
+}
+
 fn to_rgb(color: Color32) -> Rgb {
     Rgb::new(color.r(), color.g(), color.b())
 }
```

Dans `crates/asciitect_app/src/app.rs`:
```diff
@@ -145,6 +145,7 @@ impl App {
                 self.save(true);
             }
             Action::Export => self.dialog = Some(Dialog::export(self.editor.session.doc())),
+            Action::Help => self.dialog = Some(Dialog::Help),
             _ => self.edit(action),
         }
     }
@@ -178,12 +179,13 @@ impl App {
                 .view
                 .zoom_centered(editor.view.zoom.saturating_sub(1)),
             Action::ZoomFit => editor.fit_pending = true,
-            // Files and tools are handled by `perform`.
+            // Files, help and tools are handled by `perform`.
             Action::New
             | Action::Open
             | Action::Save
             | Action::SaveAs
             | Action::Export
+            | Action::Help
             | Action::Pencil
             | Action::Eraser
             | Action::Line
```

- [ ] **Step 4: Lancer les tests, constater le succès**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app --test acceptance`
Expected: `test result: ok. 2 passed`.

- [ ] **Step 5: Vérification complète, verdict du lot 1b et commit**

Run: `. .\scripts\toolchain.ps1; cargo fmt --all; .\verify.ps1`
Expected: `PASS`. C'est le verdict du lot 1b.

```bash
git add crates/asciitect_io crates/asciitect_app
git commit -m "feat(app): shortcuts and credits window, lot 1 acceptance test"
```

- [ ] **Step 6: Contrôle à l'œil (contrôleur ou Mickaël, pas un sous-agent)**

Lancer `. .\scripts\toolchain.ps1; cargo run -p asciitect_app --release`, dessiner quelques cellules, ouvrir l'aide, puis fermer en abandonnant les changements. C'est le seul contrôle visuel du lot : couleurs du thème, lisibilité des icônes, netteté du canevas zoomé.

---

## Ce que ce plan ne couvre pas

- Les calques, les frames, la timeline et la lecture d'animation dans l'interface : lot 3. Le modèle les porte déjà.
- L'éditeur de glyphes, l'import TTF et les polices réutilisables : lot 2.
- Le point d'entrée web, l'ouverture et l'enregistrement par téléchargement : lot 5. Ce plan vérifie seulement que l'application compile pour le web.
- L'édition des raccourcis : lot 5. La table unique la rend possible sans refonte.
- Les reports mineurs du lot 1a qui ne touchent pas l'application restent listés dans `docs/superpowers/plans/2026-10-03-lot1a-suites.md`.
