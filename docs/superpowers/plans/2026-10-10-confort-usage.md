# Confort d'usage — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** trois fonctions indépendantes qui rendent l'usage quotidien plus confortable avant
la publication : dézoomer sous ×1 (crans ½ et ¼, lissé), mémoriser les préférences d'un
lancement à l'autre dans un fichier texte, et fournir blocs, cadres et accents dans la police
intégrée.

**Architecture :** l'échelle des crans de zoom est une géométrie pure dans `view.rs`, et le
lissage un seul réglage de texture dans `canvas.rs`. Les préférences sont un module pur
(`preferences.rs` : valeurs ↔ texte, lecture et écriture de fichier) que `App` applique au
lancement et relit chaque image pour écrire ce qui a changé ; `main.rs` lit le fichier avant
d'ouvrir la fenêtre. La police intégrée est régénérée par l'exemple existant à partir des
jeux Unicode de la crate `font8x8`, déjà dépendance de développement.

**Outils :** Rust 1.98, egui/eframe 0.36.2, egui_kittest 0.36.2, font8x8 0.3.1 (dev-dependency
existante, pour la génération seulement). Aucune nouvelle dépendance.

**Spec :** `docs/superpowers/specs/2026-10-02-asciitect-design.md`, section « Détail du lot 4
bis — confort d'usage ». La lire avant de commencer une tâche.

**Branche :** `confort-usage`.

## Contraintes globales

- Aucune nouvelle dépendance, aucun changement des formats `.asciitect` et `.asciifont`
  (seul le contenu de `default.asciifont` change).
- Interface en anglais ; documentation en français ; code et commentaires en anglais.
- Tout doit compiler pour `wasm32-unknown-unknown` ; le fichier de préférences n'existe que
  sur le bureau (`#[cfg(not(target_arch = "wasm32"))]` sur ce qui touche au disque).
- Le fichier de préférences est en UTF-8 sans BOM, fins de ligne LF, première ligne
  `asciitect-preferences 1`, une ligne `clé valeur` par réglage.
- Les crans de zoom sont exactement ¼, ½, 1, 2, 3 … 32. La barre affiche `½×` et `¼×`
  (U+00BD, U+00BC, puis `×` U+00D7 comme aujourd'hui).
- Commenter comme le code voisin : une phrase de rôle par fonction publique, rien de plus.
- Les commits n'ajoutent que des chemins nommés (`git add <fichiers>`), jamais `git add -A` :
  une autre session écrit dans `docs/maquettes/`, qui n'est pas suivi.
- `cargo` ne se lance jamais depuis Git Bash, et jamais directement depuis l'outil
  PowerShell. Toujours par cette forme, depuis l'outil PowerShell, à la racine du dépôt :

  ```powershell
  cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -Command "". .\scripts\toolchain.ps1; cargo test -p asciitect_app --locked view::"" > %TEMP%\asciitect-test.txt 2>&1"; Get-Content "$env:TEMP\asciitect-test.txt" -Tail 25
  ```

  Seule la partie `cargo …` change d'une étape à l'autre ; les étapes ci-dessous ne donnent
  que cette partie. Avant chaque commit : `cargo fmt --all` puis
  `cargo clippy -p asciitect_app -p asciitect_io --all-targets --locked -- -D warnings`.

## Points de relecture

Entrées que la spec ne détaille pas et qui feraient mal à l'usage, de la plus probable à la
moins probable. Chacune a son test dans la tâche indiquée.

1. Un fichier de préférences écrit par une version future, ou retouché à la main avec une
   valeur absurde (`export-scale 0`, `timeline-height -5`, `export-format bmp`) : le logiciel
   démarre avec les valeurs par défaut pour ce qui n'est pas lisible, sans message (tâche 3).
2. Une taille de fenêtre mémorisée plus petite que le minimum (`MIN_WINDOW`) ou une position
   négative (écran à gauche de l'écran principal) : la taille est ramenée au minimum, la
   position négative est conservée (tâche 3).
3. Une fenêtre fermée maximisée : la prochaine ouverture est maximisée, et dé-maximiser rend
   la dernière taille normale, pas la taille de l'écran (tâche 3, `observe`).
4. Un dessin qui déborde encore à ¼ dans la plus petite fenêtre : Ajuster donne ¼, le canevas
   s'affiche quand même, zoomer remonte à ½ (tâche 2).
5. Un coup de molette qui vaut beaucoup de crans d'un seul coup (pavé tactile) : la boucle de
   pas s'arrête aux bornes, ¼ en bas et 32 en haut (tâches 1 et 2).

---

### Task 1: l'échelle des crans de zoom dans `view.rs`

**Fichiers :**
- Modifier : `crates/asciitect_app/src/view.rs` (tout le fichier : `zoom` devient `f32`)
- Modifier : `crates/asciitect_app/src/app.rs:216-219` (actions `ZoomIn` / `ZoomOut`)
- Modifier : `crates/asciitect_app/src/canvas.rs:192-197` (molette)
- Modifier : `crates/asciitect_app/src/bars.rs:69` (libellé)
- Modifier : `crates/asciitect_app/tests/canvas.rs:134,171`, `crates/asciitect_app/tests/commands.rs:174-181`, `crates/asciitect_app/tests/resize.rs:177,299-330`

**Interfaces :**
- Consomme : `View`, `view::fit`, `view::cell_at`, `view::cells_rect` existants.
- Produit : `view::MIN_ZOOM: f32 = 0.25`, `view::MAX_ZOOM: f32 = 32.0`, `View.zoom: f32`,
  `view::snap(zoom: f32) -> f32`, `view::zoom_in(zoom: f32) -> f32`,
  `view::zoom_out(zoom: f32) -> f32`, `view::zoom_label(zoom: f32) -> String`,
  `view::fit(area: Vec2, image_px: Vec2, pixels_per_point: f32) -> f32`,
  `View::zoom_to(&mut self, zoom: f32, anchor: Pos2, area: Rect)`,
  `View::zoom_centered(&mut self, zoom: f32)`.

- [ ] **Étape 1 : écrire les tests de l'échelle, encore en échec**

Dans le module `tests` de `crates/asciitect_app/src/view.rs`, ajouter :

```rust
    #[test]
    fn the_zoom_scale_halves_below_one_and_counts_by_one_above() {
        assert_eq!(zoom_in(MIN_ZOOM), 0.5);
        assert_eq!(zoom_in(0.5), 1.0);
        assert_eq!(zoom_in(1.0), 2.0);
        assert_eq!(zoom_in(MAX_ZOOM), MAX_ZOOM);
        assert_eq!(zoom_out(3.0), 2.0);
        assert_eq!(zoom_out(1.0), 0.5);
        assert_eq!(zoom_out(0.5), MIN_ZOOM);
        assert_eq!(zoom_out(MIN_ZOOM), MIN_ZOOM);
        let mut zoom = 5.0;
        for _ in 0..100 {
            zoom = zoom_out(zoom);
        }
        assert_eq!(zoom, MIN_ZOOM, "many steps at once stop at the floor");
    }

    #[test]
    fn an_off_scale_zoom_snaps_to_the_nearest_step() {
        assert_eq!(snap(2.4), 2.0);
        assert_eq!(snap(2.6), 3.0);
        assert_eq!(snap(0.7), 0.5);
        assert_eq!(snap(0.3), MIN_ZOOM);
        assert_eq!(snap(0.0), MIN_ZOOM);
        assert_eq!(snap(99.0), MAX_ZOOM);
    }

    #[test]
    fn fit_goes_below_one_for_a_large_image() {
        let area = Vec2::new(700.0, 500.0);
        assert_eq!(fit(area, Vec2::new(100.0, 50.0), 1.0), 7.0);
        assert_eq!(fit(area, Vec2::new(1200.0, 80.0), 1.0), 0.5);
        assert_eq!(fit(area, Vec2::new(2400.0, 80.0), 1.0), MIN_ZOOM);
        assert_eq!(
            fit(area, Vec2::new(9000.0, 80.0), 1.0),
            MIN_ZOOM,
            "the floor even when the image still overflows"
        );
    }

    #[test]
    fn the_label_names_the_fractions() {
        assert_eq!(zoom_label(MIN_ZOOM), "¼×");
        assert_eq!(zoom_label(0.5), "½×");
        assert_eq!(zoom_label(1.0), "1×");
        assert_eq!(zoom_label(12.0), "12×");
    }
```

Adapter les tests existants du même module à `f32` : chaque littéral entier de zoom prend un
`.0` (`assert_eq!(view.zoom, 8)` devient `assert_eq!(view.zoom, 8.0)`, `View { zoom: 4, .. }`
devient `View { zoom: 4.0, .. }`, `zoom_to(8, …)` devient `zoom_to(8.0, …)`). Dans
`the_zoom_stays_within_its_limits`, la borne basse devient `MIN_ZOOM` : un `zoom_to(0, …)`
ou `zoom_centered(0)` existant devient `zoom_to(0.0, …)` et attend `MIN_ZOOM` (et non plus
`1`). Dans `fit_is_the_largest_zoom_that_shows_everything`, remplacer toute attente « au
moins 1 » pour une grande image par la valeur de l'échelle (`0.5` ou `MIN_ZOOM`) que donne la
règle ci-dessous ; les cas où l'image tient à ×1 ou plus gardent leur valeur entière en `f32`.

- [ ] **Étape 2 : lancer les tests du module, vérifier l'échec**

`cargo test -p asciitect_app --locked view::`

Attendu : erreurs de compilation (`zoom_in`, `snap`, `zoom_label` inconnus ; `f32` contre
`u32`).

- [ ] **Étape 3 : réécrire l'échelle dans `view.rs`**

Remplacer les constantes, le champ et les fonctions concernées (le reste du fichier,
`cell_at` et `cells_rect` compris, ne change pas) :

```rust
/// Smallest zoom, in screen pixels per image pixel: a quarter of the real size.
pub const MIN_ZOOM: f32 = 0.25;

/// Largest zoom, in screen pixels per image pixel.
pub const MAX_ZOOM: f32 = 32.0;

/// How much of the image panning must leave in sight, in points.
const KEEP_VISIBLE: f32 = 32.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Screen pixels per image pixel: `MIN_ZOOM`, a half, then whole numbers up to `MAX_ZOOM`.
    pub zoom: f32,
    /// Offset of the image center from the center of the canvas area, in points.
    pub pan: Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::ZERO,
        }
    }
}

impl View {
    /// Where the image is drawn. `image_px` is its size in image pixels.
    pub fn image_rect(&self, area: Rect, image_px: Vec2, pixels_per_point: f32) -> Rect {
        let size = image_px * (self.zoom / pixels_per_point);
        let min = area.center() + self.pan - size * 0.5;
        // Snapped to a screen pixel so the nearest-neighbor image stays crisp.
        let snap = |value: f32| (value * pixels_per_point).round() / pixels_per_point;
        Rect::from_min_size(Pos2::new(snap(min.x), snap(min.y)), size)
    }

    /// Changes the zoom and keeps the image point under `anchor` where it is.
    pub fn zoom_to(&mut self, zoom: f32, anchor: Pos2, area: Rect) {
        let zoom = snap(zoom);
        let ratio = zoom / self.zoom;
        let from_center = anchor - area.center();
        self.pan = from_center - (from_center - self.pan) * ratio;
        self.zoom = zoom;
    }

    /// Changes the zoom around the center of the canvas area.
    pub fn zoom_centered(&mut self, zoom: f32) {
        let zoom = snap(zoom);
        self.pan *= zoom / self.zoom;
        self.zoom = zoom;
    }

    /// Keeps part of the image in sight.
    pub fn clamp_pan(&mut self, area: Vec2, image_px: Vec2, pixels_per_point: f32) {
        let size = image_px * (self.zoom / pixels_per_point);
        let bound = ((size + area) * 0.5 - Vec2::splat(KEEP_VISIBLE)).max(Vec2::ZERO);
        self.pan = self.pan.clamp(-bound, bound);
    }
}

/// The nearest step of the zoom scale: a quarter, a half, then whole numbers.
pub fn snap(zoom: f32) -> f32 {
    let zoom = zoom.clamp(MIN_ZOOM, MAX_ZOOM);
    if zoom >= 1.0 {
        zoom.round()
    } else if zoom >= 0.375 {
        0.5
    } else {
        MIN_ZOOM
    }
}

/// The next step up: doubling below 1, then one more screen pixel per image pixel.
pub fn zoom_in(zoom: f32) -> f32 {
    let zoom = snap(zoom);
    if zoom < 1.0 {
        zoom * 2.0
    } else {
        (zoom + 1.0).min(MAX_ZOOM)
    }
}

/// The next step down: one screen pixel less per image pixel, then halving below 1.
pub fn zoom_out(zoom: f32) -> f32 {
    let zoom = snap(zoom);
    if zoom > 1.0 {
        zoom - 1.0
    } else {
        (zoom / 2.0).max(MIN_ZOOM)
    }
}

/// The zoom as the bar shows it: `¼×`, `½×`, then `3×`.
pub fn zoom_label(zoom: f32) -> String {
    if zoom == MIN_ZOOM {
        "¼×".into()
    } else if zoom == 0.5 {
        "½×".into()
    } else {
        format!("{zoom}×")
    }
}

/// The largest zoom step that shows the whole image: whole numbers down to 1, then a half,
/// then a quarter even when the image still overflows.
pub fn fit(area: Vec2, image_px: Vec2, pixels_per_point: f32) -> f32 {
    let raw = (area.x * pixels_per_point / image_px.x).min(area.y * pixels_per_point / image_px.y);
    if raw >= 1.0 {
        raw.floor().min(MAX_ZOOM)
    } else if raw >= 0.5 {
        0.5
    } else {
        MIN_ZOOM
    }
}
```

`format!("{zoom}×")` écrit `1×` pour `1.0` et `12×` pour `12.0` : l'affichage d'un `f32`
entier n'a pas de décimale. Si clippy signalait les comparaisons `==` de `zoom_label`, les
remplacer par `(zoom - 0.5).abs() < f32::EPSILON`, sans changer les tests.

- [ ] **Étape 4 : mettre les appelants à l'échelle**

`crates/asciitect_app/src/app.rs`, lignes 216-219, remplacer les deux bras par :

```rust
            Action::ZoomIn => editor
                .view
                .zoom_centered(crate::view::zoom_in(editor.view.zoom)),
            Action::ZoomOut => editor
                .view
                .zoom_centered(crate::view::zoom_out(editor.view.zoom)),
```

`crates/asciitect_app/src/canvas.rs`, dans `zoom_and_pan` (lignes 192-197), remplacer le
bloc `if steps != 0 { … }` par :

```rust
        if steps != 0 {
            let mut zoom = editor.view.zoom;
            for _ in 0..steps.unsigned_abs() {
                zoom = if steps > 0 {
                    view::zoom_in(zoom)
                } else {
                    view::zoom_out(zoom)
                };
            }
            editor.view.zoom_to(zoom, pointer, area);
        }
```

`crates/asciitect_app/src/bars.rs`, ligne 69 :

```rust
            ui.label(crate::view::zoom_label(editor.view.zoom));
```

- [ ] **Étape 5 : adapter les tests d'interface existants**

- `crates/asciitect_app/tests/canvas.rs` : ligne 134, `zoom + 1` devient `zoom + 1.0` ;
  ligne 171, `zoom + 1,` devient `zoom + 1.0,`. Le document de 16 × 8 tient à un zoom entier,
  le cran suivant est donc bien `+ 1.0`.
- `crates/asciitect_app/tests/commands.rs`, test `the_zoom_follows_its_buttons_and_keys` :
  `fitted + 1` devient `fitted + 1.0` (ligne 176).
- `crates/asciitect_app/tests/resize.rs` : ligne 177, `view.zoom = 2` devient
  `view.zoom = 2.0`. Ajouter `use asciitect_app::view::MIN_ZOOM;` aux imports. Remplacer le
  test `every_handle_exists_at_the_fit_zoom` (lignes 299-330) par :

```rust
#[test]
fn every_handle_exists_at_the_fit_zoom() {
    let mut fitting = 0;
    let windows = [vec2(1240.0, 820.0), vec2(MIN_WINDOW[0], MIN_WINDOW[1])];
    let mut documents = vec![(80, 25), (16, 8), (10, 40), (150, 20), (150, 10), (300, 10)];
    // Widths for which the image comes within a handle of the edge of the canvas area.
    documents.extend((20..=100).step_by(2).map(|cols| (cols, 10)));
    for size in windows {
        for &(cols, rows) in &documents {
            let mut app = App::new();
            app.editor = Editor::blank(cols, rows).unwrap();
            let mut window = window_sized(app, size);
            press(&mut window, Action::ZoomFit.label());
            let area = window.get_by_label("Canvas").rect();
            // The zoom stops at a quarter: an image wider than the area even then has no
            // room for the handles on that axis, and panning brings them back.
            let cell = Vec2::splat(8.0);
            let at_min = vec2(cols as f32, rows as f32) * cell * MIN_ZOOM
                + Vec2::splat(2.0 * HANDLE_GUTTER);
            if at_min.x <= area.width() && at_min.y <= area.height() {
                fitting += 1;
                assert_eq!(
                    handles_shown(&window),
                    8,
                    "{cols} x {rows} in {size:?}: zoom {}",
                    window.state().editor.view.zoom
                );
            }
        }
    }
    assert!(fitting >= 40, "the check covers many documents: {fitting}");
}
```

- [ ] **Étape 6 : lancer les tests, vérifier qu'ils passent**

`cargo test -p asciitect_app --locked view::` puis
`cargo test -p asciitect_app --locked --test canvas --test commands --test resize`

Attendu : tout passe, aucun test ignoré.

- [ ] **Étape 7 : commit**

```bash
git add crates/asciitect_app/src/view.rs crates/asciitect_app/src/app.rs crates/asciitect_app/src/canvas.rs crates/asciitect_app/src/bars.rs crates/asciitect_app/tests/canvas.rs crates/asciitect_app/tests/commands.rs crates/asciitect_app/tests/resize.rs
git commit -m "feat(app): zoom steps of a half and a quarter below real size"
```

---

### Task 2: lissage sous ×1 et grands dessins dans la fenêtre

**Fichiers :**
- Modifier : `crates/asciitect_app/src/canvas.rs` (options de texture, lignes 58, 67, 70, 77, 86 ; module de tests)
- Modifier : `crates/asciitect_app/tests/commands.rs`, `crates/asciitect_app/tests/canvas.rs`, `crates/asciitect_app/tests/resize.rs`

**Interfaces :**
- Consomme : `view::MIN_ZOOM`, `view::zoom_out`, `view::zoom_label` (tâche 1), `canvas::TOO_LARGE`,
  `layout::MIN_WINDOW`, les aides `window`, `window_of`, `window_sized`, `send`, `cell_center`
  de `tests/common/mod.rs` et `press`, `key` définies dans `tests/commands.rs` et `tests/resize.rs`.
- Produit : `canvas::CANVAS_TEXTURE: TextureOptions`.

- [ ] **Étape 1 : écrire les tests, encore en échec**

Dans `crates/asciitect_app/src/canvas.rs`, module `tests` (en créer un en fin de fichier s'il
n'existe pas, avec `use super::*;`) :

```rust
    #[test]
    fn the_canvas_is_crisp_when_enlarged_and_smooth_when_reduced() {
        use eframe::egui::TextureFilter;
        assert_eq!(CANVAS_TEXTURE.magnification, TextureFilter::Nearest);
        assert_eq!(CANVAS_TEXTURE.minification, TextureFilter::Linear);
        assert!(
            CANVAS_TEXTURE.mipmap_mode.is_some(),
            "a quarter-size view averages four pixels per side, not two"
        );
    }
```

Dans `crates/asciitect_app/tests/commands.rs` (ajouter les `use` manquants :
`asciitect_app::App`, `asciitect_app::editor::Editor`, `asciitect_app::view::MIN_ZOOM`) :

```rust
#[test]
fn fit_goes_below_one_for_a_wide_drawing_and_the_bar_names_the_fraction() {
    for (cols, expected, label) in [(150, 0.5, "½×"), (300, MIN_ZOOM, "¼×")] {
        let mut app = App::new();
        app.editor = Editor::blank(cols, 10).unwrap();
        let mut window = window_of(app);
        press(&mut window, "Fit to window");
        assert_eq!(window.state().editor.view.zoom, expected, "{cols} columns");
        window.get_by_label(label);
    }
}

#[test]
fn zooming_in_from_a_quarter_climbs_through_a_half_to_one() {
    let mut app = App::new();
    app.editor = Editor::blank(300, 10).unwrap();
    let mut window = window_of(app);
    press(&mut window, "Fit to window");
    press(&mut window, "Zoom in");
    assert_eq!(window.state().editor.view.zoom, 0.5);
    press(&mut window, "Zoom in");
    assert_eq!(window.state().editor.view.zoom, 1.0);
    window.get_by_label("1×");
    key(&mut window, Key::Minus);
    assert_eq!(window.state().editor.view.zoom, 0.5);
}
```

Les largeurs viennent de la géométrie de la fenêtre d'essai : 1240 points moins les panneaux
(48 + 164 + 280) laissent 748 points de canevas, moins deux fois `HANDLE_GUTTER` (14) : 720.
150 colonnes de 8 pixels font 1200 pixels, qui tiennent à ½ (600) ; 300 colonnes font 2400,
qui ne tiennent qu'à ¼ (600).

Dans `crates/asciitect_app/tests/canvas.rs` (ajouter `use asciitect_app::view;`) :

```rust
#[test]
fn the_wheel_zooms_out_below_one_and_stops_at_a_quarter() {
    let mut window = window();
    let pos = cell_center(&window, 3, 2);
    send(&mut window, [Event::PointerMoved(pos)]);
    let mut expected = window.state().editor.view.zoom;
    for _ in 0..40 {
        let wheel = Event::MouseWheel {
            unit: MouseWheelUnit::Line,
            delta: vec2(0.0, -1.0),
            phase: TouchPhase::Move,
            modifiers: Modifiers::NONE,
        };
        send(&mut window, [wheel]);
        expected = view::zoom_out(expected);
        assert_eq!(window.state().editor.view.zoom, expected);
    }
    assert_eq!(window.state().editor.view.zoom, view::MIN_ZOOM);
}
```

Dans `crates/asciitect_app/tests/resize.rs` :

```rust
#[test]
fn a_drawing_that_overflows_even_at_a_quarter_still_shows_and_zooms() {
    let mut app = App::new();
    // 1600 pixels wide: more than four times the smallest canvas area.
    app.editor = Editor::blank(200, 10).unwrap();
    let mut window = window_sized(app, vec2(MIN_WINDOW[0], MIN_WINDOW[1]));
    press(&mut window, Action::ZoomFit.label());
    assert_eq!(window.state().editor.view.zoom, MIN_ZOOM);
    assert!(window.query_by_label(TOO_LARGE).is_none());
    press(&mut window, Action::ZoomIn.label());
    assert_eq!(window.state().editor.view.zoom, 0.5);
}
```

- [ ] **Étape 2 : lancer les tests, vérifier l'échec**

`cargo test -p asciitect_app --locked --test commands --test canvas --test resize` et
`cargo test -p asciitect_app --locked canvas::`

Attendu : le test unitaire ne compile pas (`CANVAS_TEXTURE` inconnu) ; les tests d'interface
passent déjà pour la plupart, puisque l'échelle vient de la tâche 1. C'est attendu : ils
épinglent la géométrie de la fenêtre réelle, que la tâche 1 ne testait qu'en unitaire.

- [ ] **Étape 3 : un seul réglage de texture pour le canevas**

Dans `crates/asciitect_app/src/canvas.rs`, ajouter l'import `TextureFilter, TextureWrapMode`
à la liste `use eframe::egui::{…}` existante, puis près du haut du fichier :

```rust
/// Crisp pixels when the image is enlarged, averaged pixels when it is reduced below 1:1.
pub const CANVAS_TEXTURE: TextureOptions = TextureOptions {
    magnification: TextureFilter::Nearest,
    minification: TextureFilter::Linear,
    wrap_mode: TextureWrapMode::ClampToEdge,
    mipmap_mode: Some(TextureFilter::Linear),
};
```

Remplacer `TextureOptions::NEAREST` par `CANVAS_TEXTURE` aux cinq endroits de ce fichier
(texture du canevas et texture de la pelure d'oignon : `load_texture`, `set`, `set_partial`).
Ne pas toucher à `glyphs.rs` : la planche garde ses vignettes nettes.

- [ ] **Étape 4 : lancer les tests, vérifier qu'ils passent**

`cargo test -p asciitect_app --locked`

Attendu : tout passe.

- [ ] **Étape 5 : commit**

```bash
git add crates/asciitect_app/src/canvas.rs crates/asciitect_app/tests/commands.rs crates/asciitect_app/tests/canvas.rs crates/asciitect_app/tests/resize.rs
git commit -m "feat(app): smooth the canvas below real size and pin large drawings fitting"
```

---

### Task 3: le module `preferences` — valeurs, texte et fichier

**Fichiers :**
- Créer : `crates/asciitect_app/src/preferences.rs`
- Modifier : `crates/asciitect_app/src/lib.rs` (ajouter `pub mod preferences;` entre `picker` et `recovery`)

**Interfaces :**
- Consomme : `crate::dialogs::ExportFormat` (`Png`, `Gif`, `Text`), `crate::layout::MIN_WINDOW`,
  `crate::recovery::data_dir`, `asciitect_render::MAX_SCALE` (64), `asciitect_io::save_atomic`.
- Produit : `preferences::Preferences` (champs publics ci-dessous, `Default`, `Clone`,
  `PartialEq`, `Debug`), `preferences::WindowPlacement { size: [f32; 2], position: Option<[f32; 2]>, maximized: bool }`,
  `preferences::DEFAULT_WINDOW_SIZE: [f32; 2]`, `preferences::DEFAULT_TIMELINE_HEIGHT: f32`,
  `Preferences::to_text(&self) -> String`, `Preferences::from_text(text: &str) -> Preferences`,
  `preferences::observe(last: Option<WindowPlacement>, minimized: bool, maximized: bool, size: Option<[f32; 2]>, position: Option<[f32; 2]>) -> Option<WindowPlacement>`,
  `preferences::file() -> Option<PathBuf>`, `preferences::load(path: &Path) -> Preferences`,
  `preferences::store(path: &Path, prefs: &Preferences) -> io::Result<()>` (les trois
  dernières hors `wasm32`).

- [ ] **Étape 1 : écrire le module avec ses tests et des fonctions encore fausses**

Créer `crates/asciitect_app/src/preferences.rs` :

```rust
//! What the editor remembers from one launch to the next: the window, the display toggles,
//! the folder of the file dialogs and the export settings. Never anything of a document.

use std::path::PathBuf;

use crate::dialogs::ExportFormat;

/// First line of the file. A newer version is read as if the file were absent.
const HEADER: &str = "asciitect-preferences 1";

/// Window size of a first launch, in points.
pub const DEFAULT_WINDOW_SIZE: [f32; 2] = [1240.0, 820.0];

/// Height the timeline starts with, in points.
pub const DEFAULT_TIMELINE_HEIGHT: f32 = 210.0;

/// Where the window was last seen, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowPlacement {
    pub size: [f32; 2],
    pub position: Option<[f32; 2]>,
    pub maximized: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Preferences {
    pub window: Option<WindowPlacement>,
    pub grid: bool,
    pub transparency: bool,
    pub onion: bool,
    pub looping: bool,
    /// The right panel shows Animation rather than Typographer.
    pub animation_tab: bool,
    pub timeline_height: f32,
    /// Where the file dialogs open.
    pub last_dir: Option<PathBuf>,
    pub export_format: ExportFormat,
    pub export_scale: u32,
    pub export_loop: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            window: None,
            grid: false,
            transparency: false,
            onion: false,
            looping: true,
            animation_tab: false,
            timeline_height: DEFAULT_TIMELINE_HEIGHT,
            last_dir: None,
            export_format: ExportFormat::Png,
            export_scale: 4,
            export_loop: true,
        }
    }
}

impl Preferences {
    /// The file text: the header, then one `key value` line per setting.
    pub fn to_text(&self) -> String {
        String::new()
    }

    /// The settings a file text holds. Whatever cannot be read keeps its default: a missing
    /// or newer header, an unknown key, a malformed or out-of-range value.
    pub fn from_text(_text: &str) -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn remembered() -> Preferences {
        Preferences {
            window: Some(WindowPlacement {
                size: [1000.0, 700.0],
                position: Some([-1900.0, 40.0]),
                maximized: false,
            }),
            grid: true,
            transparency: true,
            onion: true,
            looping: false,
            animation_tab: true,
            timeline_height: 260.5,
            last_dir: Some(PathBuf::from("C:/My drawings/ascii art")),
            export_format: ExportFormat::Gif,
            export_scale: 2,
            export_loop: false,
        }
    }

    const REMEMBERED: &str = "asciitect-preferences 1\n\
        window-size 1000 700\n\
        window-position -1900 40\n\
        window-maximized 0\n\
        grid 1\n\
        transparency 1\n\
        onion 1\n\
        looping 0\n\
        animation-tab 1\n\
        timeline-height 260.5\n\
        last-dir C:/My drawings/ascii art\n\
        export-format gif\n\
        export-scale 2\n\
        export-loop 0\n";

    #[test]
    fn writes_the_documented_text() {
        assert_eq!(remembered().to_text(), REMEMBERED);
    }

    #[test]
    fn reads_what_it_writes() {
        assert_eq!(Preferences::from_text(REMEMBERED), remembered());
        let defaults = Preferences::default();
        assert_eq!(Preferences::from_text(&defaults.to_text()), defaults);
    }

    #[test]
    fn a_maximized_window_keeps_its_normal_size_and_position() {
        let mut prefs = remembered();
        prefs.window.as_mut().unwrap().maximized = true;
        assert_eq!(Preferences::from_text(&prefs.to_text()), prefs);
    }

    #[test]
    fn an_unreadable_file_gives_the_defaults() {
        for text in ["", "garbage\ngrid 1\n", "asciitect-preferences 2\ngrid 1\n", "asciifont 1\n"] {
            assert_eq!(Preferences::from_text(text), Preferences::default(), "{text:?}");
        }
    }

    #[test]
    fn unknown_keys_and_bad_values_keep_the_defaults() {
        let text = "asciitect-preferences 1\n\
            colour 3\n\
            grid maybe\n\
            onion\n\
            export-scale 0\n\
            export-scale 999\n\
            export-scale three\n\
            timeline-height -5\n\
            timeline-height NaN\n\
            export-format bmp\n\
            window-size 10 abc\n\
            window-position 5 5\n\
            last-dir \n";
        assert_eq!(Preferences::from_text(text), Preferences::default());
    }

    #[test]
    fn accepts_windows_line_endings_and_a_bom() {
        let windows = format!("\u{feff}{}", REMEMBERED.replace('\n', "\r\n"));
        assert_eq!(Preferences::from_text(&windows), remembered());
    }

    #[test]
    fn a_window_smaller_than_the_minimum_grows_to_it() {
        let text = "asciitect-preferences 1\nwindow-size 200 100\n";
        let window = Preferences::from_text(text).window.unwrap();
        assert_eq!(window.size, crate::layout::MIN_WINDOW);
        assert_eq!(window.position, None);
        assert!(!window.maximized);
    }

    #[test]
    fn a_position_without_a_size_places_nothing() {
        let text = "asciitect-preferences 1\nwindow-position 10 10\nwindow-maximized 1\n";
        assert_eq!(Preferences::from_text(text).window, None);
    }

    #[test]
    fn a_maximized_or_minimized_window_keeps_the_last_normal_placement() {
        let normal = WindowPlacement {
            size: [1000.0, 700.0],
            position: Some([20.0, 30.0]),
            maximized: false,
        };
        let screen = (Some([2560.0, 1400.0]), Some([0.0, 0.0]));
        assert_eq!(
            observe(Some(normal), false, true, screen.0, screen.1),
            Some(WindowPlacement {
                maximized: true,
                ..normal
            }),
            "maximized: the screen-sized rects are not the ones to come back to"
        );
        assert_eq!(
            observe(Some(normal), true, false, Some([0.0, 0.0]), None),
            Some(normal),
            "minimized: nothing changes"
        );
        assert_eq!(
            observe(None, false, true, screen.0, screen.1),
            Some(WindowPlacement {
                size: DEFAULT_WINDOW_SIZE,
                position: None,
                maximized: true,
            }),
            "maximized since the first launch: the default size, once restored"
        );
        assert_eq!(
            observe(Some(normal), false, false, Some([900.0, 600.0]), Some([5.0, 6.0])),
            Some(WindowPlacement {
                size: [900.0, 600.0],
                position: Some([5.0, 6.0]),
                maximized: false,
            }),
            "a normal window is remembered as seen"
        );
        assert_eq!(
            observe(Some(normal), false, false, None, None),
            Some(normal),
            "nothing seen yet"
        );
        assert_eq!(observe(None, false, false, None, None), None);
    }
}
```

Dans `crates/asciitect_app/src/lib.rs`, ajouter `pub mod preferences;` après `pub mod picker;`.

- [ ] **Étape 2 : lancer les tests du module, vérifier l'échec**

`cargo test -p asciitect_app --locked preferences::`

Attendu : erreur de compilation (`observe` inconnu). Pour voir les échecs eux-mêmes, on peut
ajouter provisoirement `pub fn observe(…) -> Option<WindowPlacement> { None }` : alors
`writes_the_documented_text`, `reads_what_it_writes`,
`a_maximized_window_keeps_its_normal_size_and_position`, `accepts_windows_line_endings_and_a_bom`,
`a_window_smaller_than_the_minimum_grows_to_it` et
`a_maximized_or_minimized_window_keeps_the_last_normal_placement` échouent ; les tests de
valeurs par défaut passent déjà.

- [ ] **Étape 3 : écrire la conversion dans les deux sens**

Remplacer les deux méthodes et ajouter les aides, au-dessus du module de tests :

```rust
impl Preferences {
    /// The file text: the header, then one `key value` line per setting.
    pub fn to_text(&self) -> String {
        let mut out = format!("{HEADER}\n");
        if let Some(window) = &self.window {
            out.push_str(&format!("window-size {} {}\n", window.size[0], window.size[1]));
            if let Some([x, y]) = window.position {
                out.push_str(&format!("window-position {x} {y}\n"));
            }
            out.push_str(&format!("window-maximized {}\n", flag(window.maximized)));
        }
        out.push_str(&format!("grid {}\n", flag(self.grid)));
        out.push_str(&format!("transparency {}\n", flag(self.transparency)));
        out.push_str(&format!("onion {}\n", flag(self.onion)));
        out.push_str(&format!("looping {}\n", flag(self.looping)));
        out.push_str(&format!("animation-tab {}\n", flag(self.animation_tab)));
        out.push_str(&format!("timeline-height {}\n", self.timeline_height));
        if let Some(dir) = &self.last_dir {
            out.push_str(&format!("last-dir {}\n", dir.display()));
        }
        out.push_str(&format!("export-format {}\n", format_name(self.export_format)));
        out.push_str(&format!("export-scale {}\n", self.export_scale));
        out.push_str(&format!("export-loop {}\n", flag(self.export_loop)));
        out
    }

    /// The settings a file text holds. Whatever cannot be read keeps its default: a missing
    /// or newer header, an unknown key, a malformed or out-of-range value.
    pub fn from_text(text: &str) -> Self {
        let mut prefs = Self::default();
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut lines = text.lines().map(str::trim_end);
        if lines.next() != Some(HEADER) {
            return prefs;
        }
        let (mut size, mut position, mut maximized) = (None, None, false);
        for line in lines {
            let Some((key, value)) = line.split_once(' ') else {
                continue;
            };
            match key {
                "window-size" => size = pair(value),
                "window-position" => position = pair(value),
                "window-maximized" => maximized = flag_of(value).unwrap_or(false),
                "grid" => keep(&mut prefs.grid, flag_of(value)),
                "transparency" => keep(&mut prefs.transparency, flag_of(value)),
                "onion" => keep(&mut prefs.onion, flag_of(value)),
                "looping" => keep(&mut prefs.looping, flag_of(value)),
                "animation-tab" => keep(&mut prefs.animation_tab, flag_of(value)),
                "timeline-height" => keep(
                    &mut prefs.timeline_height,
                    number(value).filter(|height| *height >= 0.0),
                ),
                "last-dir" if !value.is_empty() => prefs.last_dir = Some(PathBuf::from(value)),
                "export-format" => keep(&mut prefs.export_format, format_of(value)),
                "export-scale" => keep(
                    &mut prefs.export_scale,
                    value
                        .parse()
                        .ok()
                        .filter(|scale| (1..=asciitect_render::MAX_SCALE).contains(scale)),
                ),
                "export-loop" => keep(&mut prefs.export_loop, flag_of(value)),
                _ => {}
            }
        }
        if let Some(size) = size {
            let min = crate::layout::MIN_WINDOW;
            prefs.window = Some(WindowPlacement {
                size: [size[0].max(min[0]), size[1].max(min[1])],
                position,
                maximized,
            });
        }
        prefs
    }
}

/// The placement to remember after seeing the window. Minimized or maximized, the rects are
/// not the ones to come back to: the last normal placement stays, flagged maximized or not.
pub fn observe(
    last: Option<WindowPlacement>,
    minimized: bool,
    maximized: bool,
    size: Option<[f32; 2]>,
    position: Option<[f32; 2]>,
) -> Option<WindowPlacement> {
    if minimized {
        last
    } else if maximized {
        let normal = last.unwrap_or(WindowPlacement {
            size: DEFAULT_WINDOW_SIZE,
            position: None,
            maximized: true,
        });
        Some(WindowPlacement {
            maximized: true,
            ..normal
        })
    } else if let Some(size) = size {
        Some(WindowPlacement {
            size,
            position,
            maximized: false,
        })
    } else {
        last
    }
}

/// Stores `value` when it was readable.
fn keep<T>(slot: &mut T, value: Option<T>) {
    if let Some(value) = value {
        *slot = value;
    }
}

fn flag(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

fn flag_of(value: &str) -> Option<bool> {
    match value {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// A finite number.
fn number(value: &str) -> Option<f32> {
    value.parse::<f32>().ok().filter(|number| number.is_finite())
}

/// Two finite numbers separated by a space.
fn pair(value: &str) -> Option<[f32; 2]> {
    let (a, b) = value.split_once(' ')?;
    Some([number(a)?, number(b)?])
}

fn format_name(format: ExportFormat) -> &'static str {
    match format {
        ExportFormat::Png => "png",
        ExportFormat::Gif => "gif",
        ExportFormat::Text => "txt",
    }
}

fn format_of(value: &str) -> Option<ExportFormat> {
    match value {
        "png" => Some(ExportFormat::Png),
        "gif" => Some(ExportFormat::Gif),
        "txt" => Some(ExportFormat::Text),
        _ => None,
    }
}
```

`asciitect_render` est déjà une dépendance de `asciitect_app`. Si `number` ou `pair` restent
inutilisés par clippy sur une cible, c'est qu'un bras du `match` manque : ne pas les retirer.

- [ ] **Étape 4 : lancer les tests du module, vérifier qu'ils passent**

`cargo test -p asciitect_app --locked preferences::`

Attendu : tout passe.

- [ ] **Étape 5 : écrire les tests du fichier, encore en échec**

Ajouter au module `tests` de `preferences.rs` :

```rust
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn a_missing_file_gives_the_defaults_and_a_stored_one_comes_back() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("deeper").join("preferences.txt");
        assert_eq!(load(&path), Preferences::default());
        store(&path, &remembered()).unwrap();
        assert_eq!(load(&path), remembered());
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(HEADER), "no BOM, documented header");
        assert!(!text.contains('\r'));
        let leftovers: Vec<_> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(leftovers, ["preferences.txt"], "no temporary file remains");
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_file_lives_in_the_data_folder_next_to_recovery() {
        let file = file_in(|name| match name {
            "APPDATA" => Some("C:/Users/someone/AppData/Roaming".into()),
            "HOME" => Some("/home/someone".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(file.file_name().unwrap(), "preferences.txt");
        let recovery = crate::recovery::data_dir(|name| match name {
            "APPDATA" => Some("C:/Users/someone/AppData/Roaming".into()),
            "HOME" => Some("/home/someone".into()),
            _ => None,
        })
        .unwrap()
        .join("recovery");
        assert_eq!(file.parent(), recovery.parent());
    }
```

- [ ] **Étape 6 : lancer les tests, vérifier l'échec**

`cargo test -p asciitect_app --locked preferences::`

Attendu : erreurs de compilation (`load`, `store`, `file_in` inconnus).

- [ ] **Étape 7 : écrire la lecture et l'écriture du fichier**

Ajouter avant le module de tests (et `use std::path::Path;` à côté de `PathBuf`) :

```rust
/// The preferences file of this user, next to the recovery folder.
#[cfg(not(target_arch = "wasm32"))]
pub fn file() -> Option<PathBuf> {
    file_in(|name| std::env::var(name).ok())
}

/// The preferences file for an environment, so tests can give their own.
#[cfg(not(target_arch = "wasm32"))]
fn file_in(var: impl Fn(&str) -> Option<String>) -> Option<PathBuf> {
    crate::recovery::data_dir(var).map(|dir| dir.join("preferences.txt"))
}

/// The settings stored at `path`; the defaults when there is no readable file.
#[cfg(not(target_arch = "wasm32"))]
pub fn load(path: &Path) -> Preferences {
    std::fs::read_to_string(path)
        .map(|text| Preferences::from_text(&text))
        .unwrap_or_default()
}

/// Stores `prefs` at `path` through a temporary file, creating the folder if needed.
#[cfg(not(target_arch = "wasm32"))]
pub fn store(path: &Path, prefs: &Preferences) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    asciitect_io::save_atomic(path, &prefs.to_text())
}
```

- [ ] **Étape 8 : lancer les tests, vérifier qu'ils passent**

`cargo test -p asciitect_app --locked preferences::` puis
`cargo build --locked --target wasm32-unknown-unknown -p asciitect_app`

Attendu : tout passe ; la cible web compile (le `Path` importé doit rester utilisé hors
`wasm32` seulement : mettre le `use std::path::Path;` sous le même `cfg` si clippy se plaint).

- [ ] **Étape 9 : commit**

```bash
git add crates/asciitect_app/src/preferences.rs crates/asciitect_app/src/lib.rs
git commit -m "feat(app): preferences as a plain text file, read and written on their own"
```

---

### Task 4: brancher les préférences dans la fenêtre

**Fichiers :**
- Modifier : `crates/asciitect_app/src/dialogs.rs` (`ExportSettings`, `Dialog::export_with`, `Dialog::export_settings`)
- Modifier : `crates/asciitect_app/src/files.rs` (`Picker::directory`, `Picker::remember_directory`, `NativePicker` avec dossier)
- Modifier : `crates/asciitect_app/src/layout.rs` (`TimelineHeight`, hauteur de la timeline relue chaque image)
- Modifier : `crates/asciitect_app/src/app.rs` (champs, `with_preferences`, `current_preferences`, `remember`, ouverture du dialogue d'export)
- Modifier : `crates/asciitect_app/src/main.rs` (lecture du fichier, fenêtre, `with_preferences`)
- Créer : `crates/asciitect_app/tests/preferences.rs`

**Interfaces :**
- Consomme : `preferences::{Preferences, DEFAULT_WINDOW_SIZE, DEFAULT_TIMELINE_HEIGHT, observe, file, load, store}`
  (tâche 3), `GifExportDialog.looping` (public, relu à chaque image par le dialogue),
  `Surface.grid` / `Surface.transparency`, `AnimationPanel.{onion, looping, active_tab}`.
- Produit : `dialogs::ExportSettings { format: ExportFormat, scale: u32, looping: bool }`
  (`Default` = Png, 4, true), `Dialog::export_with(doc: &Document, frame: usize, settings: ExportSettings) -> Dialog`,
  `Dialog::export_settings(&self) -> Option<ExportSettings>`,
  `Picker::directory(&self) -> Option<PathBuf>` et `Picker::remember_directory(&self, dir: &Path)`
  (défauts : `None` et rien), `layout::TimelineHeight(pub f32)` (`Default` = 210),
  `Panels.timeline_height: TimelineHeight`, `App::with_preferences(self, prefs: Preferences, file: Option<PathBuf>) -> App`,
  `App.export_settings: ExportSettings` (public).

- [ ] **Étape 1 : écrire les tests d'interface, encore en échec**

Créer `crates/asciitect_app/tests/preferences.rs` :

```rust
//! The settings come back at the next launch and are written when they change.

mod common;

use asciitect_app::App;
use asciitect_app::dialogs::{Dialog, ExportFormat};
use asciitect_app::editor::Editor;
use asciitect_app::preferences::{self, Preferences};
use common::*;
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::Queryable;

fn press(window: &mut Window, label: &str) {
    window.get_by_role_and_label(Role::Button, label).click();
    window.run();
}

fn remembered() -> Preferences {
    Preferences {
        grid: true,
        onion: true,
        animation_tab: true,
        timeline_height: 300.0,
        export_format: ExportFormat::Gif,
        export_scale: 2,
        export_loop: false,
        ..Preferences::default()
    }
}

/// Enough frames for the settings to settle and be written: a second and a half at 60 Hz.
fn wait_for_the_write(window: &mut Window) {
    for _ in 0..90 {
        window.step();
    }
}

#[test]
fn the_window_starts_with_the_remembered_settings() {
    let mut app = App::new().with_preferences(remembered(), None);
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    let panels = &window.state().panels;
    assert!(panels.surface.grid);
    assert!(!panels.surface.transparency);
    assert!(panels.animation.onion);
    assert!(panels.animation.active_tab);
    assert!(
        (panels.timeline_height.0 - 300.0).abs() <= 1.0,
        "timeline height {}",
        panels.timeline_height.0
    );
    press(&mut window, "Export…");
    match &window.state().dialog {
        Some(Dialog::Export {
            format, scale, gif, ..
        }) => {
            assert_eq!(*format, ExportFormat::Gif);
            assert_eq!(*scale, 2);
            assert!(!gif.looping);
        }
        _ => panic!("the export dialog should be open"),
    }
}

#[test]
fn a_changed_setting_is_written_once_it_settles() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("deeper").join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    window.get_by_label("Grid").click();
    window.run();
    wait_for_the_write(&mut window);
    let stored = preferences::load(&file);
    assert!(stored.grid, "{}", std::fs::read_to_string(&file).unwrap_or_default());
    assert_eq!(stored.timeline_height, window.state().panels.timeline_height.0);
}

#[test]
fn the_export_choices_are_remembered_after_the_dialog_closes() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("preferences.txt");
    let mut app = App::new().with_preferences(Preferences::default(), Some(file.clone()));
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    press(&mut window, "Export…");
    if let Some(Dialog::Export { format, scale, .. }) = &mut window.state_mut().dialog {
        *format = ExportFormat::Text;
        *scale = 3;
    } else {
        panic!("the export dialog should be open");
    }
    window.run();
    press(&mut window, "Cancel");
    assert!(window.state().dialog.is_none());
    wait_for_the_write(&mut window);
    let stored = preferences::load(&file);
    assert_eq!(stored.export_format, ExportFormat::Text);
    assert_eq!(stored.export_scale, 3);
}

#[test]
fn nothing_is_written_without_a_file() {
    let mut app = App::new().with_preferences(Preferences::default(), None);
    app.editor = Editor::blank(16, 8).unwrap();
    let mut window = window_of(app);
    window.get_by_label("Grid").click();
    window.run();
    wait_for_the_write(&mut window);
    assert!(window.state().panels.surface.grid, "the toggle itself still works");
}
```

Le bouton du dialogue d'export qui le ferme sans exporter s'appelle `Cancel`
(`dialogs.rs`, ligne 240).

Ajouter au module `tests` de `crates/asciitect_app/src/files.rs` :

```rust
    #[test]
    fn the_picker_remembers_the_folder_of_the_last_chosen_file() {
        let picker = NativePicker::default();
        assert_eq!(picker.directory(), None);
        assert_eq!(picker.noted(None), None);
        assert_eq!(picker.directory(), None, "a cancelled dialog changes nothing");
        let chosen = PathBuf::from("art").join("fire.asciitect");
        assert_eq!(picker.noted(Some(chosen.clone())), Some(chosen.clone()));
        assert_eq!(picker.directory().as_deref(), chosen.parent());
        picker.remember_directory(Path::new("elsewhere"));
        assert_eq!(picker.directory().as_deref(), Some(Path::new("elsewhere")));
        let bare = PathBuf::from("bare.png");
        assert_eq!(picker.noted(Some(bare.clone())), Some(bare));
        assert_eq!(
            picker.directory().as_deref(),
            Some(Path::new("elsewhere")),
            "a bare name has no folder"
        );
    }
```

- [ ] **Étape 2 : lancer les tests, vérifier l'échec**

`cargo test -p asciitect_app --locked --test preferences` et
`cargo test -p asciitect_app --locked files::`

Attendu : erreurs de compilation (`with_preferences`, `timeline_height`, `noted`,
`directory` inconnus).

- [ ] **Étape 3 : les réglages d'export du dialogue**

Dans `crates/asciitect_app/src/dialogs.rs`, après `ExportFormat` :

```rust
/// What the export dialog opens with, remembered from one export to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExportSettings {
    pub format: ExportFormat,
    pub scale: u32,
    pub looping: bool,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            format: ExportFormat::Png,
            scale: 4,
            looping: true,
        }
    }
}
```

Dans `impl Dialog`, remplacer `export_frame` par :

```rust
    pub fn export_frame(doc: &Document, frame: usize) -> Self {
        Self::export_with(doc, frame, ExportSettings::default())
    }

    /// The export dialog opened on `settings` rather than the defaults.
    pub fn export_with(doc: &Document, frame: usize, settings: ExportSettings) -> Self {
        let mut gif = GifExportDialog::new(doc);
        gif.looping = settings.looping;
        Self::Export {
            format: settings.format,
            scale: settings.scale,
            frame_px: (
                doc.cols() * doc.font.cell_w(),
                doc.rows() * doc.font.cell_h(),
            ),
            preview: ExportPreview::new(doc, frame),
            gif: Box::new(gif),
            text: TextExportDialog::new(doc, frame),
        }
    }

    /// The export dialog's current choices; `None` for any other dialog.
    pub fn export_settings(&self) -> Option<ExportSettings> {
        match self {
            Self::Export {
                format, scale, gif, ..
            } => Some(ExportSettings {
                format: *format,
                scale: *scale,
                looping: gif.looping,
            }),
            _ => None,
        }
    }
```

- [ ] **Étape 4 : le dossier des dialogues de fichiers**

Dans `crates/asciitect_app/src/files.rs`, ajouter au trait `Picker` deux méthodes à défaut
(les implémentations des tests n'ont rien à faire) :

```rust
    /// The folder the dialogs open in, when one is remembered.
    fn directory(&self) -> Option<PathBuf> {
        None
    }
    /// Opens the next dialogs in `dir`.
    fn remember_directory(&self, _dir: &Path) {}
```

Remplacer `pub struct NativePicker;` et son `impl Picker` par :

```rust
/// The system file dialogs, opened in the folder of the last chosen file.
#[derive(Default)]
pub struct NativePicker {
    dir: std::cell::RefCell<Option<PathBuf>>,
}

impl NativePicker {
    /// A dialog that opens in the remembered folder.
    fn dialog(&self) -> rfd::FileDialog {
        match self.dir.borrow().as_ref() {
            Some(dir) => rfd::FileDialog::new().set_directory(dir),
            None => rfd::FileDialog::new(),
        }
    }

    /// Remembers the folder of a chosen file, and hands the choice back.
    fn noted(&self, picked: Option<PathBuf>) -> Option<PathBuf> {
        if let Some(parent) = picked.as_deref().and_then(Path::parent)
            && !parent.as_os_str().is_empty()
        {
            *self.dir.borrow_mut() = Some(parent.to_path_buf());
        }
        picked
    }
}

impl Picker for NativePicker {
    fn directory(&self) -> Option<PathBuf> {
        self.dir.borrow().clone()
    }

    fn remember_directory(&self, dir: &Path) {
        *self.dir.borrow_mut() = Some(dir.to_path_buf());
    }

    fn save_gif(&self, suggested_name: &str) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .set_file_name(format!("{suggested_name}.gif"))
                .add_filter("GIF animation", &["gif"])
                .save_file(),
        )
    }

    fn open_font(&self) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .add_filter("Asciitect font", &["asciifont"])
                .pick_file(),
        )
    }

    fn import_font(&self) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .add_filter("Outline font", &["ttf", "otf"])
                .pick_file(),
        )
    }

    fn save_font(&self, suggested_name: &str) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .set_file_name(format!("{suggested_name}.asciifont"))
                .add_filter("Asciitect font", &["asciifont"])
                .save_file(),
        )
    }

    fn open_project(&self) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .add_filter("Asciitect project", &[PROJECT_EXTENSION])
                .pick_file(),
        )
    }

    fn save_project(&self, suggested_name: &str) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .set_file_name(format!("{suggested_name}.{PROJECT_EXTENSION}"))
                .add_filter("Asciitect project", &[PROJECT_EXTENSION])
                .save_file(),
        )
    }

    fn save_png(&self, suggested_name: &str) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .set_file_name(format!("{suggested_name}.{PNG_EXTENSION}"))
                .add_filter("PNG image", &[PNG_EXTENSION])
                .save_file(),
        )
    }

    fn save_text(&self, suggested_name: &str) -> Option<PathBuf> {
        self.noted(
            self.dialog()
                .set_file_name(format!("{suggested_name}.{TEXT_EXTENSION}"))
                .add_filter("Plain text", &[TEXT_EXTENSION])
                .save_file(),
        )
    }
}
```

Dans `app.rs`, `Default for App` : `picker: Box::new(NativePicker)` devient
`picker: Box::new(NativePicker::default())`.

- [ ] **Étape 5 : la hauteur de la timeline relue chaque image**

Dans `crates/asciitect_app/src/layout.rs`, avant `Panels` :

```rust
/// The timeline's height in points, as the person last left it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimelineHeight(pub f32);

impl Default for TimelineHeight {
    fn default() -> Self {
        Self(crate::preferences::DEFAULT_TIMELINE_HEIGHT)
    }
}
```

Ajouter à `Panels` le champ `pub timeline_height: TimelineHeight,`. Dans `show`, remplacer le
bloc du panneau `timeline` par :

```rust
    let timeline = egui::Panel::bottom("timeline")
        .default_size(panels.timeline_height.0)
        .min_size(150.0)
        .max_size((ui.available_height() * 0.45).max(150.0))
        .resizable(true)
        .show(ui, |ui| {
            panels.animation.show_timeline(ui, editor);
        });
    panels.timeline_height = TimelineHeight(timeline.response.rect.height());
```

`default_size` ne sert qu'avant que egui ait mémorisé une taille : fixer
`panels.timeline_height` avant la première image (ce que fait `with_preferences`) suffit à
rouvrir la timeline à la hauteur voulue.

- [ ] **Étape 6 : `App` applique, observe et écrit**

Dans `crates/asciitect_app/src/app.rs`, ajouter les imports
`use crate::dialogs::ExportSettings;`, `use crate::layout::TimelineHeight;`,
`use crate::preferences::{self, Preferences};` et `use std::time::Duration;` (à côté des imports existants), puis la constante :

```rust
/// Seconds without a change before the settings are written: a window being dragged is not
/// written sixty times a second.
const PREFERENCES_SETTLE: f64 = 1.0;
```

Ajouter à `struct App` (et à `Default for App`) :

```rust
    /// The settings last applied or written; compared each frame to notice a change.
    prefs: Preferences,
    /// Where the settings are written; `None` in tests and in the browser.
    prefs_file: Option<PathBuf>,
    /// When the settings changed and are not written yet, in `ctx.input().time` seconds.
    prefs_changed_at: Option<f64>,
    /// What the export dialog opens with.
    pub export_settings: ExportSettings,
```

avec, dans `Default` : `prefs: Preferences::default()`, `prefs_file: None`,
`prefs_changed_at: None`, `export_settings: ExportSettings::default()`.

Dans `impl App` (le bloc sans `cfg`), ajouter :

```rust
    /// Starts from `prefs`, and keeps `file` current with the person's settings.
    pub fn with_preferences(mut self, prefs: Preferences, file: Option<PathBuf>) -> Self {
        self.panels.surface.grid = prefs.grid;
        self.panels.surface.transparency = prefs.transparency;
        self.panels.animation.onion = prefs.onion;
        self.panels.animation.looping = prefs.looping;
        self.panels.animation.active_tab = prefs.animation_tab;
        self.panels.timeline_height = TimelineHeight(prefs.timeline_height);
        self.export_settings = ExportSettings {
            format: prefs.export_format,
            scale: prefs.export_scale,
            looping: prefs.export_loop,
        };
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(dir) = &prefs.last_dir {
            self.picker.remember_directory(dir);
        }
        self.prefs = prefs;
        self.prefs_file = file;
        self
    }

    /// The settings as they are now, the window included.
    fn current_preferences(&self, ctx: &egui::Context) -> Preferences {
        let (minimized, maximized, size, position) = ctx.input(|i| {
            let viewport = i.viewport();
            (
                viewport.minimized.unwrap_or(false),
                viewport.maximized.unwrap_or(false),
                viewport.inner_rect.map(|rect| [rect.width(), rect.height()]),
                viewport.outer_rect.map(|rect| [rect.min.x, rect.min.y]),
            )
        });
        let window = preferences::observe(self.prefs.window, minimized, maximized, size, position);
        #[cfg(not(target_arch = "wasm32"))]
        let last_dir = self.picker.directory();
        #[cfg(target_arch = "wasm32")]
        let last_dir = None;
        Preferences {
            window,
            grid: self.panels.surface.grid,
            transparency: self.panels.surface.transparency,
            onion: self.panels.animation.onion,
            looping: self.panels.animation.looping,
            animation_tab: self.panels.animation.active_tab,
            timeline_height: self.panels.timeline_height.0,
            last_dir,
            export_format: self.export_settings.format,
            export_scale: self.export_settings.scale,
            export_loop: self.export_settings.looping,
        }
    }

    /// Writes the settings a second after they last changed, and at once when the window
    /// closes. A write that fails is retried at the next change: nobody is interrupted for
    /// a convenience file.
    fn remember(&mut self, ctx: &egui::Context) {
        if let Some(settings) = self.dialog.as_ref().and_then(Dialog::export_settings) {
            self.export_settings = settings;
        }
        let now = ctx.input(|i| i.time);
        let current = self.current_preferences(ctx);
        if current != self.prefs {
            self.prefs = current;
            self.prefs_changed_at.get_or_insert(now);
        }
        let Some(changed_at) = self.prefs_changed_at else {
            return;
        };
        let closing = self.quit || ctx.input(|i| i.viewport().close_requested());
        if now - changed_at < PREFERENCES_SETTLE && !closing {
            ctx.request_repaint_after(Duration::from_secs_f64(PREFERENCES_SETTLE));
            return;
        }
        self.prefs_changed_at = None;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(file) = &self.prefs_file {
            let _ = preferences::store(file, &self.prefs);
        }
    }
```

Appeler `self.remember(ui.ctx());` en dernière ligne de `App::show`. Dans `perform`, bras
`Action::Export`, remplacer `Dialog::export_frame(…)` par :

```rust
                self.dialog = Some(Dialog::export_with(
                    self.editor.session.doc(),
                    self.editor.session.frame(),
                    self.export_settings,
                ));
```

Sur la cible web, `prefs_file` peut rester inutilisé : si la compilation `wasm32` l'avertit,
annoter le champ de `#[cfg_attr(target_arch = "wasm32", allow(dead_code))]`. Le module
`preferences` reste importé sur les deux cibles puisque `observe` sert partout.

- [ ] **Étape 7 : `main.rs` lit le fichier avant d'ouvrir la fenêtre**

Remplacer le `main` de bureau de `crates/asciitect_app/src/main.rs` par :

```rust
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    use asciitect_app::preferences::{self, DEFAULT_WINDOW_SIZE};
    let file = preferences::file();
    let prefs = file.as_deref().map(preferences::load).unwrap_or_default();
    let placement = prefs.window;
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Asciitect")
        .with_icon(std::sync::Arc::new(eframe::egui::IconData {
            rgba: asciitect_app::icon::rgba(256),
            width: 256,
            height: 256,
        }))
        .with_inner_size(placement.map_or(DEFAULT_WINDOW_SIZE, |placement| placement.size))
        .with_min_inner_size(asciitect_app::layout::MIN_WINDOW);
    if let Some(placement) = placement {
        if let Some(position) = placement.position {
            viewport = viewport.with_position(position);
        }
        viewport = viewport.with_maximized(placement.maximized);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Asciitect",
        options,
        Box::new(move |cc| {
            asciitect_app::theme::apply(&cc.egui_ctx);
            let app = asciitect_app::App::new().with_preferences(prefs, file);
            let app = match asciitect_app::recovery::recovery_dir() {
                Some(dir) => app.with_recovery(dir),
                None => app,
            };
            Ok(Box::new(app))
        }),
    )
}
```

- [ ] **Étape 8 : lancer les tests, vérifier qu'ils passent**

`cargo test -p asciitect_app --locked` puis
`cargo build --locked --target wasm32-unknown-unknown -p asciitect_app`

Attendu : tout passe, la cible web compile. Si `the_window_starts_with_the_remembered_settings`
échoue sur la hauteur de la timeline de plus d'un point, lire la hauteur que egui a retenue
(`timeline.response.rect.height()`) et celle demandée, et corriger la mesure relue (pas
l'attente du test) pour que les deux coïncident à un point près : c'est ce qui évite qu'une
hauteur dérive d'un lancement à l'autre.

- [ ] **Étape 9 : commit**

```bash
git add crates/asciitect_app/src/dialogs.rs crates/asciitect_app/src/files.rs crates/asciitect_app/src/layout.rs crates/asciitect_app/src/app.rs crates/asciitect_app/src/main.rs crates/asciitect_app/tests/preferences.rs
git commit -m "feat(app): remember the window, display toggles, dialog folder and export settings"
```

---

### Task 5: blocs, cadres et accents dans la police intégrée

**Fichiers :**
- Modifier : `crates/asciitect_io/examples/gen_default_font.rs`
- Régénérer : `crates/asciitect_io/assets/default.asciifont`
- Modifier : `crates/asciitect_io/src/builtin.rs` (tests)
- Modifier : `crates/asciitect_io/assets/CREDITS.md` (section `default.asciifont`)

**Interfaces :**
- Consomme : `font8x8::{BLOCK_UNICODE, BOX_UNICODE, FontUnicode, LATIN_UNICODE}`,
  `font8x8::legacy::BASIC_LEGACY` (dev-dependency existante de `asciitect_io`),
  `asciitect_core::{Font, GlyphId, Session, cell_char}`.
- Produit : `default_font()` à 351 glyphes, identifiants égaux aux points de code ; rien
  d'autre ne change de signature.

- [ ] **Étape 1 : écrire les tests, encore en échec**

Dans `crates/asciitect_io/src/builtin.rs`, remplacer `covers_printable_ascii_with_ids_equal_to_codes`
par les tests suivants, et ajouter les deux autres :

```rust
    #[test]
    fn covers_ascii_latin_box_and_block_with_ids_equal_to_codes() {
        let font = default_font();
        assert_eq!((font.cell_w(), font.cell_h()), (8, 8));
        let ranges = [0x20..=0x7eu32, 0xa0..=0xff, 0x2500..=0x257f, 0x2580..=0x259f];
        let expected: usize = ranges.iter().map(|range| range.clone().count()).sum();
        assert_eq!(font.glyphs().len(), expected, "351 glyphs");
        for code in ranges.into_iter().flatten() {
            let ch = char::from_u32(code).unwrap();
            assert_eq!(font.by_char(ch), Some(GlyphId(code)), "U+{code:04X}");
        }
    }

    #[test]
    fn the_drawing_glyphs_look_like_what_they_name() {
        let font = default_font();
        let lit = |ch: char| {
            let id = font.by_char(ch).unwrap();
            (0..8)
                .flat_map(|y| (0..8).map(move |x| (x, y)))
                .filter(|&(x, y)| font.pixel(id, x, y))
                .count()
        };
        assert_eq!(lit('█'), 64, "full block");
        assert_eq!(lit('▀'), 32, "upper half block");
        assert!(lit('░') < lit('▒') && lit('▒') < lit('▓'), "shades get denser");
        let line = font.by_char('─').unwrap();
        assert!(
            (0..8).all(|x| (0..8).any(|y| font.pixel(line, x, y))),
            "a horizontal line spans the cell"
        );
        let accent = |ch: char| {
            let id = font.by_char(ch).unwrap();
            (0..2).any(|y| (0..8).any(|x| font.pixel(id, x, y)))
        };
        assert!(accent('é') && !accent('e'), "the accent sits in the top rows");
    }

    #[test]
    fn reapplying_the_built_in_font_keeps_the_letters_of_an_older_drawing() {
        use asciitect_core::{Cell, ColorId, Document, Ink, Session, cell_char};
        // The font a project made before this lot carries: printable ASCII only.
        let mut older = Font::new(8, 8).unwrap();
        for glyph in default_font().glyphs().iter().filter(|g| g.id().0 <= 0x7e) {
            older.insert(glyph.id(), glyph.ch(), glyph.bits().to_vec()).unwrap();
        }
        assert_eq!(older.glyphs().len(), 95);
        let a = older.by_char('A').unwrap();
        let mut doc = Document::new(4, 1, older).unwrap();
        let cell = Cell {
            ink: Some(Ink {
                glyph: a,
                fg: ColorId(0),
            }),
            bg: None,
        };
        doc.cel_mut(0, 0).unwrap().set(0, 0, cell);
        let mut session = Session::new(doc);
        session.use_font(default_font()).unwrap();
        let doc = session.doc();
        let relit = doc.flatten_cell(0, 0, 0).unwrap();
        assert_eq!(cell_char(&doc.font, relit), Some('A'));
        assert!(doc.font.by_char('█').is_some(), "the blocks are now available");
    }
```

`Ink`, `Cell`, `ColorId`, `Session` et `cell_char` sont exportés par `asciitect_core`
(`Ink { glyph, fg }` comme dans les tests de `crates/asciitect_core/src/plain_text.rs`) ;
`Document::cel_mut(layer, frame)` donne la grille, `Grid::set(x, y, cell)` pose la case,
`Document::flatten_cell(frame, x, y)` la relit.

- [ ] **Étape 2 : lancer les tests, vérifier l'échec**

`cargo test -p asciitect_io --locked builtin::`

Attendu : `covers_ascii_latin_box_and_block_with_ids_equal_to_codes` échoue sur le nombre
de glyphes (95) ; `the_drawing_glyphs_look_like_what_they_name` panique sur `by_char('█')` ;
le dernier échoue sur `by_char('█')` aussi.

- [ ] **Étape 3 : étendre le générateur et régénérer la police**

Remplacer `crates/asciitect_io/examples/gen_default_font.rs` par :

```rust
//! One-off generator for `assets/default.asciifont`.
//! Glyph data comes from the public-domain font8x8 set (see assets/CREDITS.md).

use asciitect_core::{Font, GlyphId};
use font8x8::{BLOCK_UNICODE, BOX_UNICODE, FontUnicode, LATIN_UNICODE};

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: gen_default_font <output path>");
    let mut font = Font::new(8, 8).expect("valid cell size");
    let ascii = (0x20u32..=0x7e).map(|code| {
        let ch = char::from_u32(code).expect("printable ASCII");
        FontUnicode(ch, font8x8::legacy::BASIC_LEGACY[code as usize])
    });
    // Ascending code points: letters, accented Latin, box drawing, then block elements.
    let sets = ascii
        .chain(LATIN_UNICODE)
        .chain(BOX_UNICODE)
        .chain(BLOCK_UNICODE);
    for FontUnicode(ch, rows) in sets {
        // In font8x8, bit 0 of each row is the leftmost pixel.
        let bits = rows
            .iter()
            .flat_map(|row| (0..8).map(move |bit| row & (1 << bit) != 0))
            .collect();
        font.insert(GlyphId(ch as u32), Some(ch), bits)
            .expect("unique glyph id");
    }
    std::fs::write(&path, asciitect_io::write_font_file(&font)).expect("write the font file");
}
```

Régénérer le fichier :

`cargo run -p asciitect_io --locked --example gen_default_font -- crates/asciitect_io/assets/default.asciifont`

Vérifier avec `git diff --stat crates/asciitect_io/assets/default.asciifont` que seules des
lignes sont ajoutées (la deuxième ligne devient `font 8 8 351`, les 95 glyphes ASCII sont
inchangés : `git diff` ne doit montrer aucune ligne `-` autre que l'en-tête).

- [ ] **Étape 4 : lancer les tests, vérifier qu'ils passent**

`cargo test -p asciitect_io --locked` puis `cargo test -p asciitect_app --locked`

Attendu : tout passe, y compris le test d'image de référence de `asciitect_io/tests/golden.rs`
(il ne rend que des caractères ASCII, dont les pixels n'ont pas changé) et la planche de
glyphes de l'application.

- [ ] **Étape 5 : mettre les crédits à jour**

Dans `crates/asciitect_io/assets/CREDITS.md`, section `## default.asciifont`, ajouter après la
puce « Origine » :

```markdown
- Contenu : ASCII imprimable (U+0020–U+007E), latin-1 (U+00A0–U+00FF), filets de boîte
  (U+2500–U+257F) et blocs (U+2580–U+259F), soit 351 glyphes tirés des jeux `basic`, `latin`,
  `box` et `block` de font8x8 ; l'identifiant de chaque glyphe est son point de code.
```

- [ ] **Étape 6 : commit**

```bash
git add crates/asciitect_io/examples/gen_default_font.rs crates/asciitect_io/assets/default.asciifont crates/asciitect_io/src/builtin.rs crates/asciitect_io/assets/CREDITS.md
git commit -m "feat(io): built-in font gains Latin-1, box drawing and block elements"
```

---

### Task 6: vérification du lot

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
nombre de tests (477 avant le lot), les arbitrages pris en route et ce qui reste à regarder à
l'œil par Mickaël : le rendu lissé à ½ et ¼ sur un vrai dessin (un trait fin reste visible),
la grille à ¼, la fenêtre qui revient à sa place après fermeture (y compris maximisée), la
planche de 351 glyphes et ses infobulles pour les caractères que la police de l'interface
peut ne pas avoir.

- [x] **Étape 3 : commit**

```bash
git add docs/superpowers/plans/2026-10-10-confort-usage.md
git commit -m "docs: record the comfort lot verdict"
```

## État

2026-10-10 (soir) : les cinq tâches de code sont livrées sur la branche `confort-usage`
(`5cb528d`, `043af1a`, `72fb382`, `31eea30`, `ff5d061`, `d1d5913`, `a6cd592`), chacune relue par
un relecteur indépendant (deux rondes de correction, tâches 1 et 4), puis la branche relue
d'ensemble et corrigée en une vague (`388bcfd`), re-relue. `verify.ps1` → **PASS** observé par
le contrôleur sur `388bcfd` : 514 tests réussis (477 avant le lot), aucun échec, aucun ignoré,
aucun avertissement, compilation `wasm32-unknown-unknown` comprise.

**Ce que les relectures ont changé.**

- Tâche 1 : le rappel au cran le plus proche oubliait l'intervalle [0,75 ; 1) (le code du plan
  était faux : 0,9 donnait ½) ; corrigé et épinglé. La boucle de la molette est bornée (un
  delta saturé aurait tourné ~9·10¹⁸ fois) ; un test d'interface le pince.
- Tâche 4 : le délai d'écriture était compté depuis le premier changement non écrit, pas le
  dernier (code du plan faux) ; corrigé, test à deux changements. Les choix du dialogue d'export
  sont copiés avant la fermeture du dialogue. La hauteur de timeline n'est pas relue quand la
  fenêtre est réduite. Test d'écriture immédiate à la fermeture.
- Relecture d'ensemble : **défaut transversal** — Nouveau, Ouvrir et Récupérer reconstruisaient
  le panneau Animation et remettaient à zéro pelure d'oignon, boucle et onglet, puis
  l'écrivaient dans le fichier. `AnimationPanel::for_new_document` conserve les trois ;
  `replace_editor` n'a plus qu'une copie. Ajoutés : tests de bout en bout de la fenêtre
  (rects → fichier), du dossier des dialogues (dans les deux sens), des options de texture à
  chaque envoi ; le facteur de zoom d'interface (Ctrl + / −) est appliqué à la taille et à la
  position mémorisées ; orientation des demi-blocs épinglée ; un projet à 95 glyphes relu
  garde sa police.

**Arbitrages pris en route.**

| Arbitrage | Raison | Coût si c'est faux |
|---|---|---|
| Les dessins de 300 colonnes des tests deviennent 250 colonnes | 2 400 px dépassent la limite de texture du harnais (2 048) ; 2 000 px forcent toujours le cran ¼ | Le plancher est couvert par un dessin un peu plus petit |
| Police : les points de code latin-1 viennent de la position dans la table, pas de l'étiquette | font8x8 0.3.1 étiquette trois entrées U+00B2 (il faut B2, B3, B4) ; les tables cadres et blocs sont justes | Un futur font8x8 corrigé rendrait le contournement inutile, pas faux |
| Le test CLI lit le nombre de glyphes depuis `default_font()` | Il codait « 95 glyph(s) » en dur | Il ne détecte plus un mauvais compte ; `builtin.rs` le fait |
| Garde « réduite » sur la hauteur de timeline conservée | Lecture d'egui-winit : une vraie réduction ne rétrécit sans doute pas le panneau ; la garde ne coûte qu'une condition | Une branche morte |
| Dernier résidu parqué : pas de test du rect de fenêtre mémorisé pendant la réduction | La règle `observe` a son test unitaire et le test de timeline exerce la même lecture de `minimized` | Un champ interverti à `app.rs` passerait inaperçu jusqu'à la recette à l'œil |
| Écriture des préférences silencieuse en cas d'échec, retentée au prochain changement | Fichier de confort : personne n'est interrompu | Un dossier illisible n'est jamais signalé |
| Sonnet pour réaliser et relire (relecture d'ensemble comprise), haiku pour les re-relectures | Consigne de Mickaël pour ce projet | Une relecture d'ensemble moins fine |
| Travail dans l'arbre principal sur la branche, commits à chemins nommés | Une autre session écrit dans `docs/maquettes/` | Aucun fichier étranger n'a été ajouté |

**Reporté, sans urgence** (détail dans le registre SDD, supprimé après fusion).

- Cycle de dépendance `layout` ↔ `preferences` et valeurs par défaut d'export en double : à
  résoudre quand le lot 5 extraira la logique d'attente d'écriture de `App` vers un type pur,
  partagé avec la mémoire du navigateur.
- `wheel_steps` additionne des `i64` saturés : deux événements saturés dans une image débordent
  (panique en debug) ; cas pathologique.
- Tests : `run()` non bornés dans le test à deux changements (marges tenues) ; `run_steps(3)` ;
  la fermeture `snap` masque `pub fn snap` ; `==` flottant dans `zoom_label` ; quelques sondes
  manquantes du fichier de préférences (clés mélangées, bornes 1 et 64, octets non UTF-8).
- U+00A0 et U+00AD sont des tuiles vides de la planche ; l'export texte les écrirait tels quels.
- La grille se cache sous 6 points par case : le bouton Grid ne fait rien à ½ et ¼.
- Coût de la régénération des mipmaps à chaque trait : non mesuré.
- Version web (lot 5) : WebGL1 n'accepte pas `generate_mipmap` sur une texture de taille
  quelconque ; à cadrer avec le repli de contexte.

**Décision de Mickaël (2026-10-10, après la relecture d'ensemble).** Une position de fenêtre
mémorisée sur un écran débranché rouvrirait la fenêtre hors de tout écran, seul remède :
supprimer `preferences.txt`. Choix A1 : le lancement ne restaure que la taille et l'état
maximisé ; la position reste notée dans le fichier (`window-position`) pour une restauration
sécurisée plus tard. Appliqué dans `main.rs` après le verdict ci-dessus, re-vérifié.

**À regarder à l'œil par Mickaël** (seul contrôle non automatisé) : le lissage à ½ et ¼ sur son
vrai dessin et la netteté à 1× ; la fenêtre qui revient à sa place, sa taille et son état
maximisé après fermeture (puis réduite et restaurée : la timeline garde sa hauteur) ; le dossier
des dialogues ; la planche de 351 glyphes, ses infobulles pour les caractères que la police de
l'interface n'a pas, la saisie directe de `é` ; Fonts → Font8x8 → Apply font sur son dessin du
2026-10-10 pour y gagner les blocs ; la fluidité d'un grand canevas pendant un trait (mipmaps).
