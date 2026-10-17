# Lot 7 a, morceau 1 : masques, outil du clic droit, remplissage enrichi — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** un seul jeu de trois interrupteurs (Glyph, Color, Background) décide de ce qu'écrivent
tous les outils qui écrivent ; le bouton droit de la souris a son propre outil (la gomme au
départ), choisi par un clic droit sur un bouton d'outil et retenu d'un lancement à l'autre ; le
remplissage compare selon les masques et sait « remplacer partout », sur l'image ou sur toute
l'animation, en une étape d'annulation.

**Architecture :** la règle d'écriture est une fonction pure, générique sur le type de couleur
(`Mask::paint` / `Mask::erase` dans un nouveau `crates/asciitect_core/src/mask.rs`) : la session
l'applique avec des entrées de palette pour écrire, l'aperçu avec des couleurs d'écran pour
montrer, sans copie de la logique. La session porte le bouton qui mène un geste (`Button`),
l'outil du clic droit, les masques et le mode de remplissage ; l'interface ne fait que router.
Le canevas suit le bouton qui mène d'après l'état brut du pointeur, parce qu'egui arrête le
glissement d'un widget au relâchement de n'importe quel bouton (constaté par sonde, voir
« Sondes »). Les réglages d'outil passent d'un document au suivant dans `replace_editor`.

**Outils :** Rust 1.98, egui/eframe 0.36.2, egui_kittest 0.36.2, Node 22+, Microsoft Edge,
Windows PowerShell 5.1. Aucun paquet nouveau.

**Spec :** `docs/superpowers/specs/2026-10-17-lot-7a-outils-design.md`, section 3 (les sections 1
et 2 donnent le contexte). Maquette validée : `docs/maquettes/7a/maquette-7a.png`. Lire la
section 3 en entier avant chaque tâche.

**Branche :** `lot7a-masques` (worktree `C:\Users\micka\Desktop\Asciitect\.claude\worktrees\lot7a-masques`,
depuis `main` `0f78ec5`). Ne jamais toucher au dépôt principal `C:\Users\micka\Desktop\Asciitect`
(une autre session y travaille), ne jamais pousser.

## Sondes (faites en écrivant ce plan, puis effacées)

1. **Egui arrête le glissement au relâchement de n'importe quel bouton** (confirmé). Outil Ligne,
   gauche enfoncé en (1,1), glissé en (3,1), droit appuyé puis relâché, glissé en (5,1), gauche
   relâché : l'aperçu reste figé à `[(1,1),(2,1),(3,1)]` et **aucune case n'est dessinée**
   (`egui-0.36.2/src/interaction.rs` : tout `PointerEvent::Released` met `dragged = None`). Router
   le geste par `drag_stopped_by` / `dragged_by` perdrait donc le geste du bouton qui mène dès
   que l'autre bouton est relâché. La tâche 5 route par `pointer.button_down` /
   `button_released`.
2. **La règle d'écriture** (table de 3.5) vérifiée de façon exhaustive sur un petit domaine
   (6 318 paires) : elle est idempotente (`paint(paint(T)) == paint(T)`, donc un trait de crayon
   qui repasse sur ses propres cases ne change rien) ; « la case ne change pas » ne dépend que des
   canaux masqués, donc **si la case cliquée ne change pas, aucune case pareille ne change, sur
   aucune image** (le refus du remplissage se décide sur la seule case cliquée) ; avec les trois
   canaux, « pareilles » équivaut à l'égalité stricte (le remplissage par défaut ne change pas).
3. **`Brush<C = ColorId>` générique** : `cargo clippy --workspace --all-targets -D warnings`
   passe sans autre changement (aucun usage existant de `Brush` n'a besoin d'annotation de
   type).
4. **Largeur des libellés** (police Body 13 du thème) : « Backgr. » 41,9 pt, « Glyph » 33,0,
   « Color » 31,2, « Touching cells » 81,1. La colonne offre 147 pt de large utile : trois
   interrupteurs de (147 − 2 × 3) / 3 = 47 pt laissent 2,5 pt de marge à « Backgr. ».
5. **Hauteur de la colonne à 880 × 560** : la colonne s'arrête vers y = 320 (le canevas finit à
   319, la timeline prend le bas) ; la case Background est à 309–333. À cette taille, ce qui est
   sous les cases de couleur est déjà hors de vue (la colonne défile). À 1240 × 820, la colonne
   descend jusqu'à ~580. Voir la décision D3.
6. **eframe 0.36.2** bloque bien `contextmenu` sur son canevas (`web/events.rs:72-80`,
   `prevent_default` puis `stop_propagation`) : un écouteur posé en capture sur `window` voit
   l'événement et peut lire `defaultPrevented` après coup.

Mesures de départ (`cargo test -p asciitect_core -p asciitect_app --locked` sur `0f78ec5`) :
cœur 137 tests unitaires, intégration `animation` 10, `clipboard_glyphs` 9, `dirty` 6, `fill` 5,
`model` 2, `resize` 8, `selection` 11, `text` 4, `undo_steps` 4 ; application 232 unitaires,
296 d'interface (`tests/ui`).

## Global Constraints

- **Anti-buts (spec 3.3)** : pas de réglage qui change ce qu'écrit un outil sans être visible au
  moment où l'on dessine ; pas de dessin modifié par erreur sur toute l'animation sans annulation
  en une étape ; pas de comportement différent entre bureau et navigateur ; jamais le menu
  contextuel du navigateur au clic droit sur le canevas.
- **Non-buts (spec 3.3)** : pas de masque par outil, pas de deuxième pinceau, pas de 8 voisins,
  pas de raccourci clavier pour les masques, pas de masque sur le collage d'une sélection, pas de
  tolérance de couleur.
- **Règle d'écriture (spec 3.5)**, une seule, dans `asciitect_core`, utilisée par l'écriture et
  par les aperçus. Un masque n'est jamais vide : le dernier interrupteur allumé ne s'éteint pas.
  Au lancement tout est allumé ; les masques ne sont ni dans le fichier du dessin ni dans les
  préférences.
- **Mes choix de la spec, à respecter tels quels** : la gomme avec Color seul n'efface rien et
  la barre d'état dit exactement `Color alone erases nothing: turn on Glyph or Background` ; le
  texte suit les masques (la frappe avec Color seul recolore puis avance, le retour arrière suit
  la règle de la gomme) ; la pipette copie toujours toute la case ; la sélection (déplacer,
  copier, couper, coller, supprimer) n'est pas touchée ; l'outil du clic droit est l'un de
  Pencil, Eraser, Line, Rect, Fill, Picker, jamais Select ni Text ; tant qu'un collage flotte ou
  qu'un geste de sélection est en cours, le clic droit sur le canevas ne fait rien ; si le
  curseur Texte est actif, un clic droit le ferme puis fait son geste ; l'outil du clic droit est
  retenu dans le fichier de préférences existant (une ligne de plus, valeur par défaut si
  absente) ; « Everywhere » et « All frames » reviennent à éteints à chaque lancement.
- **Bouton qui mène (spec 3.6)** : le premier bouton enfoncé mène le geste ; appui et relâchement
  de l'autre bouton pendant ce geste sont ignorés ; le rattrapage d'un relâchement perdu
  (`pointer_down` qui termine un geste resté ouvert) ne vaut que pour le bouton qui mène. Bouton
  du milieu, Espace + glisser et molette inchangés.
- **Remplissage (spec 3.7)** : 4 voisins ; « pareilles » = égales sur les canaux allumés (deux
  cases sans caractère sont pareilles sur Glyph et sur Color ; deux cases sans fond sont pareilles
  sur Background) ; « All frames » n'agit qu'avec « Everywhere » ; un remplissage est une étape,
  même sur toutes les images, et l'annulation ramène à l'image et au calque de départ ; un
  remplissage qui ne changerait aucune case ne fait rien (ni étape, ni couleur libre ajoutée, le
  rétablir reste) ; un calque verrouillé ne change pas.
- **Couleurs libres** : une couleur libre du pinceau n'entre dans la palette que si une case
  l'écrit réellement.
- **Textes exacts (spec 3.10 et maquette)** : libellé `Writes` ; interrupteurs `Glyph`, `Color`,
  `Backgr.` (bleus allumés, gris éteints) ; bloc `Fill` avec `Touching cells` / `Everywhere`
  (exclusifs) et la case `All frames` ; infobulle des boutons d'outil
  `Right-click: set as right-click tool` ; repère : petit rond orange (`theme::AMBER`) marqué `R`
  dans le coin bas à droite du bouton, lisible sur le bouton actif. La colonne garde 164 pt.
- Aucun changement du format `.asciitect` ; le texte des préférences gagne une seule clé,
  `right-tool`, l'en-tête reste `asciitect-preferences 1`. Aucune dépendance nouvelle.
- Textes de l'interface en anglais, chacun dans une constante, en phrases entières (jamais de
  morceaux de phrase assemblés), pour la future table de traduction. Documentation en français ;
  code, noms de tests, messages de commit et commentaires en anglais ; une phrase de rôle par
  élément public, comme le code voisin.
- Tout compile pour `wasm32-unknown-unknown` (verify.ps1 le contrôle).
- `cargo` ne se lance **jamais depuis Git Bash** (son `link.exe` masque celui de MSVC) ni
  directement dans l'outil PowerShell. Toujours cette forme, depuis l'outil PowerShell ; seule la
  partie `cargo …` change d'une étape à l'autre, les étapes ne donnent qu'elle :

  ```powershell
  cmd /c "cd /d C:\Users\micka\Desktop\Asciitect\.claude\worktrees\lot7a-masques && powershell -NoProfile -ExecutionPolicy Bypass -Command "". .\scripts\toolchain.ps1; cargo test -p asciitect_core --locked --test masks"" > %TEMP%\asciitect-7a1.txt 2>&1"; Get-Content "$env:TEMP\asciitect-7a1.txt" -Tail 25
  ```

  Avant chaque commit : `cargo fmt --all` puis
  `cargo clippy --workspace --all-targets --locked -- -D warnings`.
- Les commits n'ajoutent que des chemins nommés (`git add <fichiers>`), jamais `git add -A`. Chaque
  message de commit finit par la ligne `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- **Le banc Edge n'envoie jamais Ctrl+C, Ctrl+X ni Ctrl+V** (`press()` les refuse : un Edge sans
  fenêtre écrit dans le vrai presse-papiers de Windows).
- Les tests d'interface tournent à 60 images par seconde (`common::window_sized` règle
  `with_step_dt(1/60)`) ; `common::send` passe un événement par image. Un test unitaire qui
  dessine avec `ctx.run_ui` finit par `output.drop_without_applying_deltas()` (sinon epaint
  panique, constaté par sonde).

## Review Focus

Entrées que la spec implique sans les nommer et qui mordraient à l'usage, de la plus probable à
la moins probable. Chacune a son test dans la tâche indiquée.

1. **Un appui-relâchement de l'autre bouton au milieu d'un geste** (un clic droit réflexe pendant
   un trait, ou le bouton du stylet effleuré) : egui arrête alors le glissement ; la personne
   attend que le trait continue et que la ligne se pose au relâchement du premier bouton. Test
   `a_tap_of_the_other_button_does_not_end_the_gesture` (tâche 5).
2. **Nouveau, Ouvrir ou Récupérer un dessin** : la personne attend que son outil du clic droit,
   ses masques et son mode de remplissage restent, et que le fichier de préférences garde son
   choix (le défaut de la dernière revue d'ensemble, un panneau remis à zéro par
   `replace_editor`, est de cette famille). Test `a_new_document_keeps_the_tool_settings`
   (tâche 7).
3. **Un nouvel appui après un relâchement perdu** (relâché pendant que le canevas ne prenait pas
   les gestes) : le routage par l'état brut du pointeur ne doit pas prolonger l'ancien trait
   jusqu'au point du nouvel appui avant de le terminer. Test
   `a_fresh_press_after_a_lost_release_draws_no_stray_segment` (tâche 5).
4. **L'aperçu pendant un geste du bouton droit** (gauche Crayon, droit Gomme) : la case survolée
   doit montrer l'effacement, pas le pinceau du crayon ; et avec un masque partiel, la case
   d'aperçu montre le résultat masqué. Tests `the_hover_preview_follows_the_gesture_in_progress`
   (tâche 5) et `the_preview_shows_what_will_be_written` (tâche 2).
5. **Une couleur libre qui n'est pas réellement écrite** (Glyph seul sur des cases qui ont déjà un
   caractère ; Color seul sur des cases vides ; Background éteint) : la palette ne peut pas
   rapetisser, elle ne doit pas grandir. Test `a_free_color_joins_the_palette_only_when_written`
   (tâche 2).

---

### Task 1: la règle d'écriture pure (`mask.rs`)

**Files:**
- Create: `crates/asciitect_core/src/mask.rs`
- Modify: `crates/asciitect_core/src/session.rs:43-62` (`Brush` devient générique)
- Modify: `crates/asciitect_core/src/lib.rs:3-24` (module et réexports)
- Test: unitaires dans `crates/asciitect_core/src/mask.rs`

**Interfaces:**
- Consumes: `Cell`, `Ink`, `ColorId`, `GlyphId` (`grid.rs`), `Rgb`.
- Produces (réexportés par `lib.rs`) :
  - `pub enum Channel { Glyph, Color, Background }` (`Clone, Copy, Debug, PartialEq, Eq`)
  - `pub struct Mask` (champs privés `glyph, color, background: bool`, `Clone, Copy, Debug,
    PartialEq, Eq`), jamais vide :
    - `pub const ALL: Mask`
    - `pub fn new(glyph: bool, color: bool, background: bool) -> Option<Mask>` (`None` si tout est éteint)
    - `pub fn has(self, channel: Channel) -> bool`
    - `pub fn toggled(self, channel: Channel) -> Option<Mask>` (`None` quand il ne resterait rien)
    - `pub fn erases_nothing(self) -> bool` (vrai pour Color seul)
    - `pub fn paint<C: Copy>(self, target: Look<C>, brush: Brush<C>) -> Look<C>`
    - `pub fn erase<C: Copy>(self, target: Look<C>) -> Look<C>`
    - `pub fn same(self, a: Cell, b: Cell) -> bool`
    - `pub fn takes_brush_fg(self, target: Cell, brush_glyph: bool) -> bool` (le résultat de
      `paint` porte la couleur de caractère du pinceau)
  - `pub struct Look<C> { pub ink: Option<(GlyphId, C)>, pub bg: Option<C> }` (`Clone, Copy,
    Debug, PartialEq, Eq`), avec `impl From<Cell> for Look<ColorId>` et
    `impl From<Look<ColorId>> for Cell`.
  - `pub struct Brush<C = ColorId> { pub glyph: Option<GlyphId>, pub fg: C, pub bg: Option<C> }`
    (même champs qu'aujourd'hui) ; `impl Brush<ColorId> { pub fn cell(self) -> Cell }` inchangé.

- [ ] **Step 1: Write the failing tests** (module `tests` de `mask.rs`)

Fixtures : `A`, `B` deux glyphes ; `RED`, `GREEN`, `TEAL`, `BLUE` quatre `ColorId`. Case visée
« avec caractère » `Look { ink: Some((A, RED)), bg: Some(TEAL) }`, « sans caractère »
`Look { ink: None, bg: Some(TEAL) }` ; pinceau `glyph: Some(B)` ou `None` (« No glyph »),
`fg: GREEN`, `bg: Some(BLUE)` ou `None`.

`the_write_rule_follows_its_truth_table` : les 7 masques non vides × case visée avec ou sans
caractère × pinceau avec caractère ou No glyph × fond du pinceau présent ou absent = 56 cas,
chacun comparé à une valeur **écrite en littéral** (pas recalculée par une seconde règle). Le
caractère attendu vient de cette table (spec 3.5), le fond de la règle Background :

| Glyph | Color | visée a un caractère | pinceau a un caractère | `ink` attendu |
|---|---|---|---|---|
| 1 | 1 | oui / non | oui | `(B, GREEN)` |
| 1 | 1 | oui / non | non | `None` |
| 1 | 0 | oui | oui | `(B, RED)` |
| 1 | 0 | non | oui | `(B, GREEN)` |
| 1 | 0 | oui / non | non | `None` |
| 0 | 1 | oui | oui / non | `(A, GREEN)` |
| 0 | 1 | non | oui / non | `None` |
| 0 | 0 | oui | — | `(A, RED)` |
| 0 | 0 | non | — | `None` |

Background allumé : `bg` = celui du pinceau (`Some(BLUE)` ou `None`) ; éteint : `Some(TEAL)`.

`the_eraser_rule_clears_only_the_masked_channels` : Glyph allumé → `ink: None` ; Background
allumé → `bg: None` ; Color seul → case inchangée (les 7 masques, case avec caractère et fond).

`painting_twice_changes_nothing_more` : pour tout masque, toute case d'un petit domaine (sans
caractère, `(A,RED)`, `(A,GREEN)`, `(B,RED)` × fond `None`, `TEAL`, `BLUE`) et tout pinceau
(`Some(A)`, `Some(B)`, `None` × `fg` `RED`/`GREEN` × `bg` `None`/`TEAL`/`BLUE`) :
`m.paint(m.paint(t, p), p) == m.paint(t, p)`.

`same_compares_only_the_masked_channels` : `Mask::ALL.same(a, b) == (a == b)` sur tout le
domaine ; Glyph seul : `(A,RED,TEAL)` pareille à `(A,GREEN,None)`, pas à `(B,RED,TEAL)` ni à une
case sans caractère ; Color seul : deux cases sans caractère pareilles quel que soit leur fond,
`(A,RED)` pareille à `(B,RED)`, pas à une case sans caractère ; Background seul : deux cases
sans fond pareilles, `TEAL` ≠ `BLUE`.

`an_unchanged_cell_means_every_same_cell_is_unchanged` : pour tout masque, tout pinceau et
toutes cases `t1`, `t2` du domaine avec `m.same(t1, t2)` :
`(m.paint(t1,p) == t1) == (m.paint(t2,p) == t2)` et
`m.takes_brush_fg(t1, g) == m.takes_brush_fg(t2, g)` (sonde 2 ; la tâche 3 s'appuie dessus).

`takes_brush_fg_says_when_the_brush_color_is_written` : sur tout le domaine, quand
`takes_brush_fg` est vrai, `paint` donne un `ink` dont la couleur est `p.fg` ; quand il est faux
et que la case visée a un caractère de couleur ≠ `p.fg`, le résultat ne porte pas `p.fg`.

`a_mask_is_never_empty` : `Mask::new(false,false,false) == None` ;
`Mask::new(false,true,false).unwrap().toggled(Channel::Color) == None` ;
`Mask::ALL.toggled(Channel::Glyph)` n'a plus Glyph ; `erases_nothing` vrai pour Color seul
uniquement.

`the_rule_works_on_screen_colors` : `Mask::new(false,true,false)` peint un `Look<Rgb>` avec un
`Brush<Rgb>` (même résultat que la table, en `Rgb`).

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p asciitect_core --locked --lib mask::`
Expected: FAIL à la compilation (`mask` n'existe pas).

- [ ] **Step 3: Implement** `mask.rs`, `Brush<C = ColorId>` (`impl Brush<ColorId>` pour `cell`),
  `pub mod`/`pub use` dans `lib.rs` (`pub use mask::{Channel, Look, Mask};`).

Formule de `takes_brush_fg` (vérifiée par la sonde 2) :
`(color && if glyph { brush_glyph } else { target.ink.is_some() }) || (glyph && !color && brush_glyph && target.ink.is_none())`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p asciitect_core --locked`
Expected: PASS, cœur unitaire 137 + 8 = 145, intégration inchangée.

- [ ] **Step 5: Commit**

```bash
git add crates/asciitect_core/src/mask.rs crates/asciitect_core/src/session.rs crates/asciitect_core/src/lib.rs
git commit -m "feat(core): the write rule of the channel masks, pure and generic over colors"
```

---

### Task 2: tous les outils qui écrivent passent par la règle

**Files:**
- Modify: `crates/asciitect_core/src/session.rs` (`Session` 163-187, `new` 199-234,
  `pointer_down` 302-352, `pointer_drag` 355-369, `pointer_up` 385-412, `cell_edit` 656-677,
  `paint`…`fill` 679-726)
- Modify: `crates/asciitect_core/src/session/colors.rs:104-143` (`brush_cell`,
  `existing_brush_cell`, `resolve_free_colors`)
- Modify: `crates/asciitect_core/src/session/text.rs:23-75` (`type_char`, `text_backspace`)
- Create: `crates/asciitect_core/tests/masks.rs`

**Interfaces:**
- Consumes: Task 1 (`Mask`, `Channel`, `Look`, `Brush<C>`).
- Produces (méthodes de `Session`) :
  - `pub fn mask(&self) -> Mask`
  - `pub fn toggle_channel(&mut self, channel: Channel) -> bool` (faux, rien ne change, quand ce
    serait le dernier allumé)
  - `pub fn erased_nothing(&self) -> bool` : un geste de gomme (ou un retour arrière) a été fait
    avec Color seul et rien n'a changé depuis ; vrai tant que le masque est encore Color seul et
    qu'aucun autre appui ni aucune frappe n'a eu lieu
  - `pub fn gesture_tool(&self) -> Option<Tool>` : l'outil du geste de pointeur en cours
  - `pub fn painted_preview(&self, tool: Tool, x: i32, y: i32) -> Option<Look<Rgb>>` : ce que
    deviendrait la case (x, y) du calque courant sous `tool`, en couleurs d'écran (une couleur
    libre se montre avant d'entrer dans la palette) ; `None` hors du canevas et pour Picker,
    Select, Text. Gomme : `mask.erase` ; Pencil, Line, Rect, Fill : `mask.paint` avec un
    `Brush<Rgb>` fait de `brush_rgb(Well::Glyph)` et `brush_rgb(Well::Background)`.

- [ ] **Step 1: Write the failing tests** (`tests/masks.rs`, document 6 × 4, police 1 × 1 avec
  `#` et `A`, une case (2,1) = `(A, couleur 1, fond 2)`, pinceau `(#, couleur 4, fond 5)`)

- `every_writing_tool_respects_the_mask` : pour chaque masque non vide et chaque outil Pencil,
  Line, Rect, Fill (clic sur (2,1)) et Text (clic en (2,1) puis `type_char('#')`), la case vaut
  `Cell::from(mask.paint(Look::from(avant), brush))` ; Eraser (clic) et `text_backspace` (curseur
  en (3,1)) donnent `mask.erase`.
- `the_preview_shows_what_will_be_written` : pour chaque masque, avec une couleur libre de
  caractère et une de fond : `painted_preview(Pencil|Eraser, 2, 1)` avant le clic, et pour Line
  et Rect `painted_preview(tool, 2, 1)` pendant le glisser (après `pointer_drag`), égale la case
  écrite après relâchement traduite en `Rgb` par la palette.
- `a_free_color_joins_the_palette_only_when_written` : couleur libre de caractère ; Glyph seul
  sur la case qui a un caractère → la palette ne grandit pas, la case prend `#` dans sa couleur 1 ;
  Glyph seul sur une case vide → +1 ; Color seul sur une case vide → +0 et révision inchangée ;
  couleur libre de fond avec Background éteint → +0.
- `color_alone_erases_nothing_and_says_so` : Color seul, gomme cliquée sur (2,1) → case et
  révision inchangées, `!can_undo()`, `erased_nothing()` vrai ; après
  `toggle_channel(Glyph)`, `erased_nothing()` est faux ; de nouveau Color seul et un geste de
  gomme : un appui au Crayon le remet à faux ; `text_backspace` avec Color seul le remet à vrai.
- `typing_with_color_alone_recolors_and_advances` : Color seul ; curseur en (2,1),
  `type_char('#')` → `(A, couleur 4)`, fond 2 conservé, curseur en (3,1) ; `type_char('#')` sur
  (3,1) vide → rien n'est écrit, le curseur avance en (4,1). `paste_text("##")` suit la même règle
  et reste une étape.
- `the_last_channel_stays_on` : éteindre Glyph puis Color réussit, éteindre Background ensuite
  renvoie faux et `mask()` garde Background ; `Session::new` donne `Mask::ALL`.

(Un trait qui repasse sur ses cases ne change rien de plus : c'est l'idempotence que
`painting_twice_changes_nothing_more` pince à la tâche 1 ; pas de second test ici, il ne
pourrait pas échouer.)

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p asciitect_core --locked --test masks`
Expected: FAIL à la compilation (`mask`, `toggle_channel` … inconnus).

- [ ] **Step 3: Implement** dans la session

Champs nouveaux : `mask: Mask` (`Mask::ALL` dans `new`), `erase_refused: bool`. La règle se
place là où la case visée est connue (spec 3.4) : un seul passage privé lit chaque case visée du
cel courant et y applique une fonction `Fn(Cell) -> Cell`, puis délègue à `cell_edit` (qui garde
la fusion par position et le filtre « inchangé »). Crayon, ligne, rectangle, remplissage et texte
y passent `|t| Cell::from(mask.paint(t.into(), brush))`, la gomme et le retour arrière
`|t| Cell::from(mask.erase(t.into()))`. La sélection (`delete_selection`, `place`) écrit toujours
ses cases telles quelles.

Couleurs libres : `resolve_free_colors(glyph: bool)` devient `resolve_free_colors(fg: bool,
bg: bool)` ; `fg` = au moins une case visée dans le canevas a `mask.takes_brush_fg(t,
brush.glyph.is_some())`, `bg` = `mask.has(Background)` et au moins une case visée dans le
canevas. `existing_brush_cell` disparaît : `can_fill(point)` répond « la case cliquée change »,
une couleur libre que le résultat prendrait comptant comme un changement (sinon le résultat est
calculé avec les entrées existantes et comparé à la case).

`pointer_down` : `erase_refused = false` à chaque appui qui n'est pas ignoré ; puis vrai si
l'outil du geste est Eraser et `mask.erases_nothing()`. `type_char` le remet à faux ;
`text_backspace` le met à vrai avec Color seul. `erased_nothing()` = `erase_refused &&
mask.erases_nothing()`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p asciitect_core --locked`
Expected: PASS ; `masks` 6, tous les anciens tests inchangés (avec `Mask::ALL`, rien ne change :
`fill` 5, `text` 4, `session::colors` compris).

- [ ] **Step 5: Commit**

```bash
git add crates/asciitect_core/src/session.rs crates/asciitect_core/src/session/colors.rs crates/asciitect_core/src/session/text.rs crates/asciitect_core/tests/masks.rs
git commit -m "feat(core): every writing tool and its preview follow the channel masks"
```

---

### Task 3: remplissage par masques, « partout » et « toutes les images »

**Files:**
- Modify: `crates/asciitect_core/src/shape.rs:50-74` (+ tests du module)
- Modify: `crates/asciitect_core/src/history.rs:42-97, 233-255` (+ tests du module)
- Modify: `crates/asciitect_core/src/session.rs` (`fill` 719-726, `cell_edit` 656-677, `Session`)
- Modify: `crates/asciitect_core/src/lib.rs:24`
- Test: `crates/asciitect_core/tests/fill.rs` (ajouts)

**Interfaces:**
- Consumes: Task 1 (`Mask::same`, `Mask::paint`), Task 2 (passage d'écriture masqué).
- Produces :
  - `pub fn flood_cells(grid: &Grid, start: (i32, i32), mask: Mask) -> Vec<(i32, i32)>` (la
    signature gagne `mask` ; `Mask::ALL` = comportement d'aujourd'hui)
  - `pub fn matching_cells(grid: &Grid, model: Cell, mask: Mask) -> Vec<(i32, i32)>` (toutes les
    cases pareilles à `model`, ordre ligne par ligne)
  - `#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] pub struct FillMode { pub everywhere: bool, pub all_frames: bool }`
    (`all_frames` n'agit qu'avec `everywhere`), réexporté ; champ `pub fill: FillMode` de
    `Session` (défaut : tout éteint)
  - `History::set_home(&mut self, spot: Spot)` (`pub(crate)`) : l'endroit que montre le groupe
    ouvert quand il est annulé ou rétabli ; sans groupe ouvert, rien.

- [ ] **Step 1: Write the failing tests**

Dans `shape.rs`, grille 4 × 1 sans fond : `(A,RED)`, `(A,GREEN)`, `(B,RED)`, `(A,RED)`.
`flood_compares_only_the_masked_channels` : depuis (0,0), régions triées — Glyph seul
`[(0,0),(1,0)]`, Color seul `[(0,0)]`, Background seul `[(0,0),(1,0),(2,0),(3,0)]`,
`Mask::ALL` `[(0,0)]`. `matching_cells_finds_cells_that_do_not_touch` : modèle (0,0), Glyph seul
`[(0,0),(1,0),(3,0)]`, Color seul `[(0,0),(2,0),(3,0)]`. Les tests existants passent `Mask::ALL`.

Dans `history.rs` : `a_group_shows_its_home_when_undone_and_redone` — groupe de deux
`SetCells` sur les frames 1 puis 0, `set_home(Spot::Cel { layer: 0, frame: 1 })` →
`undo_spot()` et, après `undo`, `redo_spot()` valent `Some(Spot::Cel { layer: 0, frame: 1 })` ;
un groupe sans `set_home` garde l'ancien calcul.

Dans `tests/fill.rs` (document 4 × 2, trois images, deux calques ; modèle `(#, couleur 1)` posé
en (0,0) et (3,1) de l'image 1 calque 1, et en (2,0) de l'image 0 calque 1) :
- `everywhere_replaces_matching_cells_that_do_not_touch` : `fill.everywhere`, clic (0,0) image
  1 → (0,0) et (3,1) changent, rien sur l'image 0.
- `all_frames_is_one_step_that_returns_to_its_frame_and_layer` : `everywhere` et `all_frames`,
  calque 1 image 1, clic (0,0) → (2,0) de l'image 0 change aussi (le modèle sert même absent à
  cet endroit), l'image 2 ne change pas ; `set_layer(0)`, `set_frame(2)` ; `undo()` →
  `(layer, frame) == (1, 1)`, les images 0 et 1 restaurées, `!can_undo()` ; `set_frame(0)` ;
  `redo()` → `(1, 1)` et les deux images refaites.
- `all_frames_counts_only_with_everywhere` : `all_frames` seul → seule la zone de l'image
  courante change.
- `a_fill_that_changes_nothing_does_nothing_on_any_frame` : une édition faite puis annulée (pour
  qu'il y ait un rétablir) ; Glyph seul, pinceau de caractère `#` (celui du modèle), couleur libre
  de fond, `everywhere` + `all_frames`, clic sur le modèle → révision, palette et `can_redo()`
  inchangés.
- `a_locked_layer_refuses_every_frame` : calque 1 verrouillé → aucun cel ne change, pas d'étape.
- `fill_compares_by_the_masked_channels` : Color seul, zone : deux cases voisines de même
  couleur et de caractères différents sont recolorées ensemble.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p asciitect_core --locked --test fill` puis `cargo test -p asciitect_core --locked --lib shape:: history::`
Expected: FAIL à la compilation (`FillMode`, `matching_cells`, `set_home` inconnus).

- [ ] **Step 3: Implement**

`Group` gagne `home: Option<Spot>` ; `spot()` rend `home` s'il existe ; `replay` recopie `home`
dans le groupe inverse (sinon le rétablir montrerait la première autre image écrite). `fill` :
le modèle est la case cliquée ; les régions viennent de `flood_cells` (zone) ou de
`matching_cells` (partout), avec `self.mask` ; les couleurs libres sont résolues une fois sur le
modèle (sonde 2 : toutes les cases touchées ont le même `takes_brush_fg`) ; avec `all_frames`,
tout se fait dans **un** `one_step` qui appelle `history.set_home(Spot::Cel { layer, frame })`
de départ puis écrit une `Op::SetCells` par image du calque courant (le refus se décide sur la
seule case cliquée, `can_fill`). `cell_edit` prend l'image en paramètre.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p asciitect_core --locked`
Expected: PASS ; `fill` 5 + 6 = 11 ; unitaires +3 (`shape` 2, `history` 1).

- [ ] **Step 5: Commit**

```bash
git add crates/asciitect_core/src/shape.rs crates/asciitect_core/src/history.rs crates/asciitect_core/src/session.rs crates/asciitect_core/src/lib.rs crates/asciitect_core/tests/fill.rs
git commit -m "feat(core): fill compares by mask, replaces everywhere and in every frame as one step"
```

---

### Task 4: le bouton qui mène et l'outil du clic droit, dans la session

**Files:**
- Modify: `crates/asciitect_core/src/session.rs` (`Drag` 86-94, `Session`, `new`,
  `pointer_down` 302-352, `pointer_up` 385-412)
- Modify: `crates/asciitect_core/src/lib.rs:23`
- Create: `crates/asciitect_core/tests/right_button.rs`

**Interfaces:**
- Consumes: Tasks 2 et 3 (`mask`, `fill`).
- Produces :
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Button { Left, Right }`
  - `pub fn pointer_down_by(&mut self, button: Button, x: i32, y: i32)` ;
    `pub fn pointer_up_by(&mut self, button: Button, x: i32, y: i32)` ; `pointer_down(x, y)` et
    `pointer_up(x, y)` restent, pour `Button::Left` (179 appels existants). `pointer_drag(x, y)`
    est inchangé : il continue le geste du bouton qui mène.
  - `pub fn gesture_button(&self) -> Option<Button>` (le bouton qui mène le geste de pointeur en
    cours)
  - `pub fn right_tool(&self) -> Tool` ; `pub fn set_right_tool(&mut self, tool: Tool) -> bool`
    (faux, rien ne change, pour Select et Text)
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct ToolSettings { pub right_tool: Tool, pub mask: Mask, pub fill: FillMode }`
    ; `pub fn tool_settings(&self) -> ToolSettings` ;
    `pub fn adopt_tool_settings(&mut self, settings: ToolSettings)` (l'outil passe par
    `set_right_tool`) — ce que la tâche 7 recopie d'un document au suivant.

- [ ] **Step 1: Write the failing tests** (`tests/right_button.rs`, document 6 × 4 à deux images)

- `the_right_tool_is_the_eraser_at_first_and_never_select_or_text` : `right_tool() == Eraser` ;
  `set_right_tool(Select)` et `(Text)` → faux, inchangé ; Pencil, Line, Rect, Fill, Picker → vrai.
- `a_right_gesture_uses_the_right_tool_with_the_same_brush_and_mask` : gauche Crayon trace
  (0..5, 0) ; `pointer_down_by(Right,1,0)`, `pointer_drag(3,0)`, `pointer_up_by(Right,3,0)` →
  (1..3,0) vides ; `session.tool` reste Pencil ; un `undo` ramène les trois cases. Droit = Fill
  avec Color seul recolore la zone avec le même pinceau ; droit = Picker charge le pinceau.
- `the_first_button_leads` : outil Ligne à gauche ; `pointer_down(1,1)`, `pointer_drag(3,1)`,
  `pointer_down_by(Right,3,1)`, `pointer_up_by(Right,3,1)` (ignorés : `gesture_button() ==
  Some(Left)`, rien écrit), `pointer_drag(5,1)`, `pointer_up(5,1)` → 5 cases, un seul `undo` les
  retire toutes. Miroir : droit = Line ; `pointer_down_by(Right,…)`, `pointer_down(…)` et
  `pointer_up(…)` ignorés, `pointer_up_by(Right,…)` pose la ligne.
- `a_lost_release_is_recovered_only_by_the_leading_button` : `pointer_down(0,0)`,
  `pointer_drag(2,0)` sans relâchement ; `pointer_down_by(Right,5,3)` ignoré (la case (5,3)
  reste vide, `gesture_button() == Some(Left)`) ; `pointer_down(4,3)` termine l'ancien trait et en
  commence un ; `undo` ne retire que (4,3).
- `a_right_click_does_nothing_while_a_paste_floats_or_a_selection_is_dragged` : un collage
  flottant → clic droit (`down_by` + `up_by`) sur une case dessinée : case, flottant et révision
  inchangés ; une sélection en cours de glisser (gauche Select enfoncé) → clic droit ignoré, la
  sélection se termine normalement.
- `a_right_click_ends_text_entry_then_erases` : outil Text, curseur en (1,1), `type_char('A')` ;
  clic droit en (1,1) → `text_cursor() == None`, `!accepts_text()`, (1,1) vide.
- `tool_settings_carry_over_and_stay_valid` : réglages modifiés (droit Fill, Color seul,
  `everywhere`) relus par `tool_settings()` et adoptés par une autre session à l'identique ; un
  `ToolSettings` portant `right_tool: Text` laisse l'outil du clic droit de la session cible.
- `the_gesture_tool_is_the_one_that_leads` : pendant un geste droit (gomme) avec Crayon à gauche,
  `gesture_tool() == Some(Eraser)` ; sans geste, `None`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p asciitect_core --locked --test right_button`
Expected: FAIL à la compilation (`Button`, `pointer_down_by` … inconnus).

- [ ] **Step 3: Implement**

`Drag` gagne `button: Button`. `pointer_down_by`, dans cet ordre, avant tout effet de bord :
(1) un geste de pointeur mené par l'autre bouton → retour, rien ne change ; (2) bouton droit :
un collage flotte → retour ; sinon `end_text()` et l'outil du geste est `right_tool`, à gauche
`self.tool` ; (3) le corps actuel de `pointer_down`, où chaque `self.tool` devient l'outil du
geste (y compris le test « flottant et pas Select » et le calcul de `moving`), le rattrapage
`end_gesture()` ne concernant alors que le même bouton. `pointer_up_by` ignore un bouton qui ne
mène pas. Le geste de sélection en cours est couvert par (1) : seul le gauche peut le mener.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p asciitect_core --locked`
Expected: PASS ; `right_button` 8 ; tout l'existant inchangé.

- [ ] **Step 5: Commit**

```bash
git add crates/asciitect_core/src/session.rs crates/asciitect_core/src/lib.rs crates/asciitect_core/tests/right_button.rs
git commit -m "feat(core): the right button has its own tool and the first button leads a gesture"
```

---

### Task 5: le canevas route les deux boutons ; les aperçus suivent le geste et le masque

**Files:**
- Modify: `crates/asciitect_app/src/canvas.rs:257-282` (`gestures`)
- Modify: `crates/asciitect_app/src/canvas_overlay.rs:93-133` (`gesture`), `:222-257`
  (`brush_composite`) et ses tests (`:265-349`)
- Modify: `crates/asciitect_app/tests/ui/common/mod.rs` (aides au bouton droit)
- Create: `crates/asciitect_app/tests/ui/right_click.rs` ; Modify: `crates/asciitect_app/tests/ui/main.rs`

**Interfaces:**
- Consumes: Task 4 (`Button`, `pointer_down_by`, `pointer_up_by`, `gesture_button`,
  `gesture_tool`), Task 2 (`painted_preview`).
- Produces : `fn brush_composite(session: &Session, tool: Tool, x: i32, y: i32) -> (Option<(GlyphId, Rgb)>, Option<Rgb>)`
  (privée, l'outil devient un paramètre) ; `fn preview_tool(session: &Session) -> Tool` (privée :
  `session.gesture_tool().unwrap_or(session.tool)`, l'outil dont `gesture` montre le point
  survolé) ; aides de test
  `pub fn drag_with(window: &mut Window, button: PointerButton, path: &[(i32, i32)])`,
  `pub fn right_click(window: &mut Window, x: i32, y: i32)` (`drag`/`drag_points` gardent leur
  sens pour le bouton gauche).

- [ ] **Step 1: Write the failing tests**

`tests/ui/right_click.rs` (ajouter `mod right_click;` à `main.rs`) :
- `a_right_drag_erases_with_the_default_right_tool` : trait gauche (2..6, 3) ; `drag_with`
  Secondary sur (3,3) → (5,3) → ces cases vides, (2,3) et (6,3) restent, l'outil reste Pencil ;
  `undo` ramène les trois cases.
- `a_quick_right_click_in_one_frame_still_erases` : comme
  `canvas::a_press_and_release_in_the_same_frame_still_paints`, avec `PointerButton::Secondary`
  sur une case dessinée → vide.
- `a_tap_of_the_other_button_does_not_end_the_gesture` (Review Focus 1, la sonde 1 rejouée) :
  outil Ligne ; gauche enfoncé en (1,1), glissé en (3,1), droit appuyé puis relâché en (3,1),
  glissé en (5,1), gauche relâché → les cases (1..5,1) portent `#`, un seul `undo` les retire
  toutes. Miroir : outil droit Crayon (`set_right_tool(Pencil)`), gauche Gomme ; droit enfoncé en
  (1,2), glissé en (3,2), gauche tapé, glissé en (6,2), droit relâché → (1..6,2) dessinées, rien
  effacé, un `undo` rend la ligne vide.
- `a_fresh_press_after_a_lost_release_draws_no_stray_segment` (Review Focus 3) :
  `session.pointer_down(1,1)` puis `session.pointer_drag(2,1)` directement (la session croit le
  trait ouvert, egui non) ; `click(6,4)` → exactement 3 cases peintes : (1,1), (2,1), (6,4).
- `a_right_click_ends_text_and_letters_are_shortcuts_again` : outil Text, clic (2,2), texte
  `"A"` ; clic droit en (2,2) → case vide ; touche B → l'outil devient Pencil (rien n'est tapé).
- `a_right_click_does_nothing_while_a_paste_floats` : une case dessinée, `select_all`, `copy`,
  `paste(3,2)` ; clic droit sur la case → révision inchangée, `has_floating_selection()`.

Dans `canvas_overlay.rs` (tests) :
- `the_hover_preview_follows_the_gesture_in_progress` (Review Focus 4) : gauche Crayon, cases
  (0..3, 0) dessinées ; `pointer_down_by(Right, 0, 0)` sans relâcher → `preview_tool(&session)
  == Tool::Eraser` et `brush_composite(&session, preview_tool(&session), 2, 0) == (None, None)`
  alors que (2,0) porte encore son caractère dans le document ; sans geste,
  `preview_tool(&session) == Tool::Pencil`.
- `a_masked_preview_keeps_the_channels_that_are_off` : Color seul, case `(A, couleur 1, fond 2)`
  → `brush_composite(.., Pencil, ..)` = `(Some((A, rgb de la couleur du pinceau)), rgb du fond 2)`.
- Les trois tests existants passent l'outil (`Tool::Pencil`, ou `Tool::Eraser` pour
  `the_eraser_shows_what_lies_under_the_cell_it_clears`).

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p asciitect_app --locked --test ui right_click::` puis `cargo test -p asciitect_app --locked --lib canvas_overlay::`
Expected: FAIL (`drag_with` absent ; puis, une fois les aides écrites, le clic droit n'efface
rien et `a_tap_of_the_other_button_does_not_end_the_gesture` peint 0 case).

- [ ] **Step 3: Implement** `gestures`, puis l'aperçu

Algorithme de `gestures` (non déterminé par les signatures ; c'est lui que les tests 1 à 3
pincent) :

```rust
let pointer = ui.input(|i| i.pointer.clone());
let pairs = [(PointerButton::Primary, Button::Left), (PointerButton::Secondary, Button::Right)];
// 1. The button that leads the gesture in progress, read from the pointer itself: egui ends a
//    widget drag when any button is released, so its drag state would lose the gesture.
//    A press of that same button in this frame means its release was lost: step 2 ends the
//    old gesture through pointer_down_by, without first stretching it to the new point.
if let Some(lead) = session.gesture_button() {
    let egui_button = if lead == Button::Left { PointerButton::Primary } else { PointerButton::Secondary };
    if !pointer.button_pressed(egui_button) {
        if pointer.button_released(egui_button) {
            session.pointer_up_by(lead, x, y);
        } else if pointer.button_down(egui_button) {
            session.pointer_drag(x, y);
        }
    }
}
// 2. A press on the canvas starts a gesture; the session ignores it while the other button leads.
for (egui_button, button) in pairs {
    if response.drag_started_by(egui_button) {
        session.pointer_down_by(button, x, y);
    } else if response.hovered()
        && pointer.button_pressed(egui_button)
        && pointer.button_released(egui_button)
    {
        // A press and release inside one frame: egui reports no drag at all.
        session.pointer_down_by(button, x, y);
        session.pointer_up_by(button, x, y);
    }
}
```

Mettre à jour le commentaire de rôle de `gestures`. L'aperçu : `gesture` prend
`preview_tool(session)` pour le point survolé (Crayon et Gomme, calque non verrouillé, comme
aujourd'hui) et pour les points de ligne et de rectangle, et le passe à `brush_composite`, qui prend
pour le calque courant `session.painted_preview(tool, x, y)` au lieu du pinceau entier (une case
hors canevas n'est pas dessinée).

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p asciitect_app --locked`
Expected: PASS ; interface 296 + 6 = 302 ; unitaires 232 + 2 = 234 ; `canvas::` inchangés
(dont `the_middle_button_pans`, `space_with_the_left_button_pans`).

- [ ] **Step 5: Commit**

```bash
git add crates/asciitect_app/src/canvas.rs crates/asciitect_app/src/canvas_overlay.rs crates/asciitect_app/tests/ui/common/mod.rs crates/asciitect_app/tests/ui/right_click.rs crates/asciitect_app/tests/ui/main.rs
git commit -m "feat(app): the canvas follows the leading button and previews the masked result"
```

---

### Task 6: les interrupteurs « Writes », le bloc « Fill », l'avis et la ligne d'aide

**Files:**
- Modify: `crates/asciitect_app/src/colors.rs:91-131` (`show`) et nouveaux widgets (+ tests)
- Modify: `crates/asciitect_app/src/bars.rs:76-98` (`status`)
- Modify: `crates/asciitect_app/src/canvas_overlay.rs:24-48` (`hint`) et ses tests `:351-404`
- Modify: `crates/asciitect_app/src/layout.rs:157-160`
- Create: `crates/asciitect_app/tests/ui/masks.rs` ; Modify: `crates/asciitect_app/tests/ui/main.rs`

**Interfaces:**
- Consumes: Task 2 (`mask`, `toggle_channel`, `erased_nothing`), Task 3 (`fill: FillMode`),
  Task 4 (`right_tool`).
- Produces :
  - dans `colors.rs` : `pub const WRITES: &str = "Writes"`, `pub const WRITES_GLYPH: &str =
    "Writes glyph"`, `pub const WRITES_COLOR: &str = "Writes color"`,
    `pub const WRITES_BACKGROUND: &str = "Writes background"` (noms accessibles ; textes visibles
    `Glyph`, `Color`, `Backgr.`), `pub const FILL_TOUCHING: &str = "Touching cells"`,
    `pub const FILL_EVERYWHERE: &str = "Everywhere"`, `pub const FILL_ALL_FRAMES: &str =
    "All frames"`, `const TOGGLE_GAP: f32 = 3.0`
  - dans `bars.rs` : `pub const ERASES_NOTHING: &str = "Color alone erases nothing: turn on Glyph or Background"`
  - `pub fn hint(tool: Tool, fill: FillMode, keys: Keyboard) -> String`

- [ ] **Step 1: Write the failing tests**

`tests/ui/masks.rs` (ajouter `mod masks;`) :
- `the_writes_toggles_change_the_mask_and_keep_one_on` : clic sur `WRITES_GLYPH` puis
  `WRITES_BACKGROUND` → `mask()` = Color seul ; clic sur `WRITES_COLOR` → toujours Color seul.
- `the_fill_block_shows_only_when_fill_is_on_a_button` : au départ `query_by_label(FILL_EVERYWHERE)`
  est `None` ; `perform(Action::Fill)` → présent ; retour au Crayon → absent ;
  `set_right_tool(Fill)` → présent.
- `everywhere_and_all_frames_drive_the_session_fill` : outil Fill ; `All frames` est désactivé
  (`accesskit_node().is_disabled()`) tant que `Everywhere` n'est pas choisi ; clic `Everywhere`
  → `fill.everywhere` ; clic `All frames` → `fill.all_frames` ; clic `Touching cells` →
  `!fill.everywhere`.
- `the_writes_and_fill_blocks_stay_inside_the_color_column` : à 1240 × 820, outil Fill : les
  rects de `WRITES_*`, `FILL_*` sont à droite du bouton `Pencil`, à gauche du `Canvas`, sous la
  case `Background color` et au-dessus du bas du `Canvas` (visibles sans défiler) ; à `MIN_WINDOW`
  les trois `WRITES_*` tiennent dans la largeur de la colonne (même bornes gauche-droite).
- `color_alone_on_the_eraser_says_so_in_the_status_bar` : Color seul, gomme, clic sur une case
  dessinée → `get_by_label(ERASES_NOTHING)` ; clic sur `WRITES_GLYPH` → plus d'avis.

Dans `colors.rs` (tests) : `the_writes_labels_fit_their_toggles` — pour `Glyph`, `Color`,
`Backgr.` en `TextStyle::Body` du thème, largeur du texte + 2 × 2 pt ≤ largeur d'un
interrupteur `(147.0 - 2.0 * TOGGLE_GAP) / 3.0` (147 pt = largeur utile mesurée de la colonne ;
finir par `drop_without_applying_deltas`).

Dans `canvas_overlay.rs` (tests) : `the_fill_hint_names_how_far_the_fill_goes` —
`FillMode::default()` → `Click to fill connected cells · Ctrl+Z undoes` (inchangé) ;
`everywhere` → `Click to replace every matching cell · Ctrl+Z undoes` ; `everywhere` +
`all_frames` → `Click to replace every matching cell in every frame · Ctrl+Z undoes` ; les deux
tests existants passent `FillMode::default()`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p asciitect_app --locked --test ui masks::` puis `cargo test -p asciitect_app --locked --lib colors:: canvas_overlay::`
Expected: FAIL (constantes et widgets absents).

- [ ] **Step 3: Implement**

Dans `colors::show`, juste après le bloc des deux cases de couleur (avant « Edit shared
swatch ») : un libellé faible `Writes`, puis une rangée de trois interrupteurs dessinés comme
`well_row` (largeur `(available - 2 * TOGGLE_GAP) / 3`, hauteur `ROW`, `TextStyle::Body`
centré ; allumé : fond `CARD2`, bord `BLUE`, texte `TEXT` ; éteint : fond `CARD`, bord `LINE`,
texte `DIM` ; `WidgetInfo::selected(WidgetType::Checkbox, true, on, name)` ; clic →
`toggle_channel` ; infobulle par interrupteur, en constante, qui dit ce qu'il écrit et qu'un
canal reste toujours allumé). Puis, si `session.tool == Fill || session.right_tool() == Fill`,
un libellé faible `Fill`, deux `radio` (`Touching cells`, `Everywhere`) et une `checkbox`
`All frames` grisée sans `Everywhere`, branchés sur `session.fill`. Dans `bars::status`, après la
case survolée : `if editor.session.erased_nothing() { ui.separator(); ui.weak(ERASES_NOTHING); }`.
`layout.rs` passe `editor.session.fill` à `hint`.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p asciitect_app --locked`
Expected: PASS ; interface 302 + 5 = 307 ; unitaires 234 + 2 = 236 ; `layout::` inchangés.

- [ ] **Step 5: Commit**

```bash
git add crates/asciitect_app/src/colors.rs crates/asciitect_app/src/bars.rs crates/asciitect_app/src/canvas_overlay.rs crates/asciitect_app/src/layout.rs crates/asciitect_app/tests/ui/masks.rs crates/asciitect_app/tests/ui/main.rs
git commit -m "feat(app): Writes toggles, the Fill block and the eraser notice in the color column"
```

---

### Task 7: choisir l'outil du clic droit, le repère R, l'aide, les préférences, Nouveau/Ouvrir

**Files:**
- Modify: `crates/asciitect_app/src/tools.rs` (tout le fichier, + tests)
- Modify: `crates/asciitect_app/src/layout.rs:82-87` (`tools::show` reçoit `&mut Editor`)
- Modify: `crates/asciitect_app/src/dialogs.rs:471-492` (`help`)
- Modify: `crates/asciitect_app/src/preferences.rs:35-152` et ses tests (`:378-411`, `:448-464`,
  `:741-761`)
- Modify: `crates/asciitect_app/src/app/settings.rs:12-89`
- Modify: `crates/asciitect_app/src/app.rs:530-540` (`replace_editor`)
- Test: `crates/asciitect_app/tests/ui/right_click.rs`, `crates/asciitect_app/tests/ui/preferences.rs`,
  `crates/asciitect_app/tests/ui/acceptance.rs`

**Interfaces:**
- Consumes: Task 4 (`right_tool`, `set_right_tool`, `tool_settings`, `adopt_tool_settings`).
- Produces :
  - `tools.rs` : `pub const RIGHT_BADGE: &str = "Right-click tool"` (nom accessible du repère) ;
    `pub const RIGHT_TIP_SET: &str = "Right-click: set as right-click tool"` ;
    `pub const RIGHT_TIP_IS: &str = "This is the right-click tool"` ;
    `pub const RIGHT_TIP_NEVER: &str = "Select and Text cannot be the right-click tool"` ;
    `pub fn tool_tip(keys: Keyboard, action: Action, right_tool: Tool) -> String` (=
    `keys.tip(action)`, un saut de ligne, puis l'une des trois phrases) ;
    `pub fn badge_rect(button: Rect) -> Rect` (rond de 12 pt dont le centre est à 7 pt des bords
    droit et bas) ; `pub fn show(ui: &mut Ui, editor: &mut Editor) -> Option<Action>`
  - `dialogs.rs` : `pub const MOUSE_HELP: [(&str, &str); 2] = [("Right button on the canvas",
    "Draws with the right-click tool (Eraser at first)"), ("Right-click on a tool", "Makes it the
    right-click tool (not Select or Text)")]`
  - `Preferences` gagne `pub right_tool: Tool` (défaut `Tool::Eraser`) ; ligne de fichier
    `right-tool <nom>` écrite juste après `timeline-height`, noms `pencil`, `eraser`, `line`,
    `rect`, `fill`, `picker` ; toute autre valeur (`select`, `text`, `brush`…) garde le défaut.

- [ ] **Step 1: Write the failing tests**

`preferences.rs` (tests) : `remembered()` prend `right_tool: Tool::Fill` et `REMEMBERED` la
ligne `right-tool fill` après `timeline-height 260.5` ; le texte des défauts de
`the_default_export_settings_are_those_of_the_export_dialog` gagne `right-tool eraser` après
`timeline-height 210` ; `unknown_keys_and_bad_values_keep_the_defaults` gagne
`right-tool select`, `right-tool text`, `right-tool brush`.

`tools.rs` (tests) : `the_tool_tips_say_what_a_right_click_does` — `tool_tip(DESKTOP, Pencil,
Eraser) == "Pencil · B\nRight-click: set as right-click tool"`, `tool_tip(DESKTOP, Eraser,
Eraser) == "Eraser · E\nThis is the right-click tool"`, `tool_tip(DESKTOP, Select, Eraser)` et
`(Text…)` finissent par `RIGHT_TIP_NEVER` ; `badge_rect` d'un bouton 32 × 32 est contenu dans
le bouton et touche son quart bas-droit.

Les boutons d'outil se trouvent par `get_by_role_and_label(Role::Button, …)` : dès que le
remplissage est sur un bouton, le titre `Fill` du bloc est un libellé de même nom.

`tests/ui/right_click.rs` :
- `right_clicking_a_tool_button_sets_the_right_click_tool` : `click_secondary` sur le bouton
  `Fill` → `right_tool() == Fill`, `tool` reste Pencil ; `click_secondary` sur `Select` puis
  `Text` → toujours Fill ; le nœud `RIGHT_BADGE` est dans le rect du bouton `Fill` (et n'est plus
  dans celui d'`Eraser`, où il était au départ).
- `the_badge_does_not_take_the_click_of_its_button` : `get_by_label(RIGHT_BADGE).click()` (il
  est sur `Eraser`) → `session.tool == Eraser`.

`tests/ui/preferences.rs` :
- `the_right_click_tool_is_remembered_from_one_launch_to_the_next` : fichier vide, fenêtre
  construite **éditeur d'abord** (`let mut app = App::new(); app.editor = Editor::blank(16,
  8)?; let app = app.with_preferences(Preferences::default(), Some(file))` — remplacer
  `app.editor` après `with_preferences` effacerait le réglage) ; `click_secondary` sur `Line` ;
  `wait_for_the_write` → `preferences::load(&file).right_tool == Line` ; une seconde fenêtre
  construite de même avec `preferences::load(&file)` → `right_tool() == Line`.
- `a_new_document_keeps_the_tool_settings` (Review Focus 2) : fenêtre avec fichier de
  préférences, construite éditeur d'abord ; droit Fill, Color seul, `fill.everywhere` ;
  `press("New")`, `press("Create")` → `tool_settings()` inchangés ; `wait_for_the_write` → le
  fichier dit `right-tool fill`.

`tests/ui/acceptance.rs` : `help_explains_the_right_click` — F1 → `get_by_label` des quatre
textes de `MOUSE_HELP` ; le bouton `Close` reste dans la fenêtre à 1240 × 820 et 820 × 560
(comme `help_lists_the_shortcuts_and_credits_the_font`).

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p asciitect_app --locked --lib preferences:: tools::` puis `cargo test -p asciitect_app --locked --test ui right_click:: preferences:: acceptance::`
Expected: FAIL (champ `right_tool`, constantes et clic droit absents).

- [ ] **Step 3: Implement**

`tools::show` dessine chaque bouton par `icons::button` (au lieu d'`action_button`) avec
`tool_tip(Keyboard::of(ctx), action, right_tool)` ; `response.secondary_clicked()` →
`editor.session.set_right_tool(tool)` ; sur le bouton de l'outil du clic droit, peindre le
repère dans `badge_rect` (rond `theme::AMBER`, `R` en `theme::BG`, `TextStyle::Small`) et poser
un nœud accessible `ui.interact(badge, Id::new("right-click-tool-badge"), Sense::hover())` +
`widget_info(WidgetType::Other, RIGHT_BADGE)` (il ne sent que le survol : le clic va au bouton,
le test `the_badge_does_not_take_the_click_of_its_button` le garde ; s'il échouait, retirer le
nœud et tester le repère par les formes peintes, comme `icons::every_icon_draws_something`).
`help` ajoute les deux lignes de `MOUSE_HELP` à la grille des raccourcis, dans la zone qui
défile. `remembering` appelle `editor.session.set_right_tool(prefs.right_tool)` ;
`current_preferences` lit `editor.session.right_tool()`. `replace_editor` recopie
`tool_settings()` de l'ancien éditeur dans le nouveau (`adopt_tool_settings`) avant toute autre
chose.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p asciitect_app --locked`
Expected: PASS ; interface 307 + 5 = 312 ; unitaires 236 + 1 = 237 (les tests de préférences
modifiés gardent leur nombre).

- [ ] **Step 5: Commit**

```bash
git add crates/asciitect_app/src/tools.rs crates/asciitect_app/src/layout.rs crates/asciitect_app/src/dialogs.rs crates/asciitect_app/src/preferences.rs crates/asciitect_app/src/app/settings.rs crates/asciitect_app/src/app.rs crates/asciitect_app/tests/ui/right_click.rs crates/asciitect_app/tests/ui/preferences.rs crates/asciitect_app/tests/ui/acceptance.rs
git commit -m "feat(app): right-click a tool to set the right-click tool, remembered across launches"
```

---

### Task 8: le banc Edge fait un clic droit sur le canevas

**Files:**
- Modify: `packaging/web-bench/bench.mjs` (nouveau scénario après « the shortcuts stay in the
  page », ligne ~325)

**Interfaces:**
- Consumes: le comportement des tâches 4 et 5 (outil du clic droit = gomme par défaut) et les
  aides existantes `scenario`, `waitState`, `settled`, `letter`, `strays`, `noisy`, `check`,
  `sleep`.
- Produces : le scénario `a right click erases and opens no menu`.

- [ ] **Step 1: Write the scenario**

Un recorder injecté avant le chargement, en capture sur `window` (eframe arrête la propagation
au canevas, sonde 6) :
`window.__menus = []; addEventListener('contextmenu', (e) => { const rec = {}; window.__menus.push(rec); setTimeout(() => { rec.prevented = e.defaultPrevented; }, 0); }, true);`

Déroulé, la souris restant au même point (330, 250) du début à la fin : `waitState(b,
'running')` ; `letter(b, 'l')` (Ligne : pas d'aperçu au survol) ; `mouseMoved` ; `settled` ;
`cellBlank` = empreinte sha1 d'une capture `clip: { x: 318, y: 238, width: 24, height: 24,
scale: 1 }` ; clic gauche (`mousePressed`/`mouseReleased`, `button: 'left'`, `buttons: 1`) ;
`settled` ; `cellDrawn` ; clic droit (`button: 'right'`, `buttons: 2`) ; `settled` ;
`cellErased`. Contrôles : `cellDrawn !== cellBlank` (le clic gauche dessine) ;
`cellErased === cellBlank` (le clic droit a gommé la case) ; `window.__menus` contient au moins
un événement et tous ont `prevented === true` ; `strays(b)` vide ; la console est silencieuse.
Aucun Ctrl+C, Ctrl+X, Ctrl+V.

- [ ] **Step 2: Run the bench alone on this scenario** (le site doit être construit : la commande
  le construit d'abord, comme `verify.ps1`)

Run, depuis l'outil PowerShell (la partie `cargo …` de la forme des contraintes devient
`cargo build -p asciitect_cli --locked; .\packaging\build-web.ps1`, qui construit
`target\debug\asciitect-cli.exe` et `packaging\out\web`), puis le banc seul (Node n'a pas
besoin de MSVC ; aucun autre scénario ne contient le mot `right`) :

```powershell
cmd /c "cd /d C:\Users\micka\Desktop\Asciitect\.claude\worktrees\lot7a-masques && node packaging\web-bench\bench.mjs packaging\out\web target\debug\asciitect-cli.exe --only right > %TEMP%\asciitect-bench-7a1.txt 2>&1"; Get-Content "$env:TEMP\asciitect-bench-7a1.txt" -Tail 20
```

Expected: `ALL CHECKS PASSED`. Si Edge sans fenêtre n'émet aucun `contextmenu` pour un clic droit
envoyé par `Input.dispatchMouseEvent`, ne pas affaiblir le contrôle en silence : ajouter un
`b.eval` qui envoie `new MouseEvent('contextmenu', { bubbles: true, cancelable: true })` au
canevas et vérifie que `dispatchEvent` rend `false`, et le noter dans « État ».

- [ ] **Step 3: Commit**

```bash
git add packaging/web-bench/bench.mjs
git commit -m "test(web): a right click on the canvas erases and opens no browser menu"
```

---

### Task 9: vérification du lot

**Files:**
- Modify: ce plan (section « État »).

- [ ] **Step 1: lancer la commande qui fait autorité**, depuis l'outil PowerShell (jamais depuis
  Bash) :

```powershell
cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\micka\Desktop\Asciitect\.claude\worktrees\lot7a-masques\verify.ps1 > %TEMP%\asciitect-verify-7a1.txt 2>&1"; Get-Content "$env:TEMP\asciitect-verify-7a1.txt" -Tail 15
```

Expected : la dernière ligne est `PASS` (compter plusieurs minutes : fmt, clippy, tests, wasm,
banc Edge). Si le formatage échoue, `cargo fmt --all` par la forme des contraintes, puis
relancer.

- [ ] **Step 2: noter le verdict** dans « État » : date, commit vérifié, verdict, nombre de tests
  (cœur, application, interface ; départ 137 / 232 / 296 + intégration du cœur 59), les
  arbitrages pris en route, et ce qui reste à voir à l'œil par Mickaël : le repère R sur le
  bouton actif, les interrupteurs bleus/gris, le bloc Fill dans la colonne, le bouton du stylet
  sous Windows, un clic droit dans Edge et dans Firefox.

- [ ] **Step 3: Commit**

```bash
git add docs/superpowers/plans/2026-10-17-lot7a-masques.md
git commit -m "docs: record the verdict of lot 7a piece 1"
```

---

## Décisions prises en écrivant ce plan (révisables par Mickaël)

- **D1. Les réglages d'outil passent d'un document au suivant.** Nouveau, Ouvrir et Récupérer
  gardent l'outil du clic droit, les masques et le mode de remplissage, dans le même lancement
  (seul le lancement remet masques et mode à leur défaut). Raison : sinon le choix du clic droit
  serait perdu et réécrit dans les préférences au premier Ouvrir. Pour annuler : ne recopier que
  `right_tool` dans `replace_editor`.
- **D2. Rétablir ramène aussi à l'image de départ** d'un remplissage sur toutes les images (la
  spec ne parle que d'annuler). Raison : sans cela, rétablir montrerait la première autre image
  écrite. Coût : un champ `home` dans les groupes d'historique. Pour annuler : enregistrer
  l'image de départ en dernier et retirer `set_home`.
- **D3. Contradiction de la spec : à 880 × 560, la colonne des couleurs défile déjà avant les
  cases de couleur** (sonde 5). « Writes » et « Fill » sont placés comme sur la maquette, visibles
  sans défiler à la taille par défaut (1240 × 820) ; à la taille minimale, ils tiennent en largeur
  mais demandent de faire défiler la colonne. Je lis « la fenêtre minimale doit tout montrer »
  comme « rien n'est coupé en largeur ». Autre choix possible : les mettre au-dessus de la
  palette. *Suite (revue finale, décision A1 de Mickaël du 2026-10-17) : un rappel dans la barre
  d'état, toujours visible, dit les réglages inhabituels (spec 3.10).*
- **D4. Contradiction de la spec (3.4) : une ligne d'aide par outil existe** (sous le titre du
  canevas, `canvas_overlay::hint`). Celle du remplissage suit désormais le mode (« Click to
  replace every matching cell… ») pour que « Everywhere » ne reste pas silencieux. Pour annuler :
  rendre l'ancienne phrase quel que soit le mode.
- **D5. « Curseur » dans « survol, curseur » (3.5) est lu comme le pointeur** : il n'existe pas
  d'aperçu de contenu sous le curseur Texte aujourd'hui, ce lot n'en ajoute pas.
- **D6. L'avis « Color alone erases nothing… » vaut aussi pour le retour arrière** avec Color seul
  ; il reste affiché jusqu'au prochain appui, à la prochaine frappe ou au changement de masque ;
  il est écrit en gris comme l'avis « Cropped » (pas en rouge, réservé aux problèmes).
- **D7. Relâchement perdu du bouton qui mène** : la session applique la spec à la lettre (un
  appui de l'autre bouton est ignoré tant que le geste du premier reste ouvert), mais, depuis la
  tâche 5, c'est le canevas qui termine seul un geste dont le relâchement lui a échappé : il lit
  l'état brut du pointeur, voit le bouton qui mène relevé et termine le geste (`pointer_up_by`
  à la case du pointeur, ce qui pose une ligne, un rectangle ou un déplacement en attente) ; un
  nouvel appui du même bouton dans la même image annule l'ancien geste. Un clic droit n'est donc
  plus bloqué par un geste gauche resté ouvert. Pour annuler : revenir à la lettre de la spec,
  sans la lecture de l'état brut dans le canevas.
- **D8. Textes choisis** (spec 3.11) : `This is the right-click tool`, `Select and Text cannot be
  the right-click tool`, les deux lignes de `MOUSE_HELP`, les phrases de la ligne d'aide du
  remplissage, les noms accessibles `Writes glyph` / `Writes color` / `Writes background` et
  `Right-click tool`.

## État

Verdict du lot (2026-10-17) : **le lot est livré et vérifié**.

- `verify.ps1` : PASS sur `e0fd3b9` (958 tests, banc Edge compris). Après la revue finale et
  ses corrections, `verify.ps1` rejoué sur `d60655d` : PASS (967 tests, banc Edge
  compris).
- Départ (`0f78ec5`) : cœur 137 unitaires, application 232 unitaires et 296 d'interface. Arrivée
  (`d60655d`) : cœur 148 unitaires, application 245 unitaires et 325 d'interface.
- Aucun changement du format `.asciitect` ; une seule clé de plus dans les préférences
  (`right-tool`) ; aucune dépendance nouvelle.

### Tâches et commits

| Tâche | Sujet | Commits |
|---|---|---|
| 1 | règle d'écriture pure (`mask.rs`) | `454c6f3..db0ae05` |
| 2 | tous les outils qui écrivent suivent la règle | `db0ae05..8cf11f4` |
| 3 | remplissage par masques, « partout », « toutes les images » | `8cf11f4..e8420e2` |
| 4 | bouton qui mène, outil du clic droit (session) | `e8420e2..d2212a8` |
| 5 | le canevas route les deux boutons, aperçus masqués | `d2212a8..abc29b6` (1 tour de correction) |
| 6 | interrupteurs « Writes », bloc « Fill », avis de la gomme | `abc29b6..6fd86a9` (1 tour de correction) |
| 7 | choisir l'outil du clic droit, repère R, aide, préférences | `6fd86a9..390f599` |
| 8 | banc Edge : clic droit sans menu | `390f599..e0fd3b9` |
| revue finale | rappel dans la barre d'état, constantes, test du remplissage, `RIGHT_BADGE`, D7 | `e0fd3b9..d60655d` |

### Arbitrages du contrôleur (journal `progress.md`)

- Les tâches 6 et 7 lancent le banc Edge une fois avant de valider : les nouveaux éléments
  focalisables pouvaient décaler la désignation des boutons par Tab ; un échec se corrige dans la
  tâche. Coût si faux : environ 3 minutes par tâche.
- D1 à D8 du plan tiennent : Mickaël a choisi d'exécuter le plan sans le relire. Coût si faux :
  reprise visible dans cette liste.
- Tâche 5 : un relâchement manqué par le canevas, sans nouvel appui, termine le geste avec
  `pointer_up_by` à la case du pointeur (pose la ligne, le rectangle ou le déplacement en attente)
  au lieu de l'abandonner, car l'abandon ferait aussi perdre un collage déplacé ; une forme
  inattendue est une étape annulable.
- Tâche 5 : un relâchement perdu suivi d'un appui du même bouton dans la même image annule
  l'ancien geste (`cancel_pointer_gesture`), ce qui abandonne un collage en cours de déplacement ;
  accepté comme rare (il faut d'abord un relâchement manqué), le presse-papiers garde le collage.
- Tâche 6 : le champ hexadécimal sortait de la vue pendant l'édition d'une couleur à
  1240 × 820 ; on garde la disposition de la maquette (libellé « Writes ») et on fait défiler la
  zone d'édition dans la vue quand l'édition commence, avec un test de visibilité à la taille par
  défaut. Coût si faux : la colonne saute au début d'une édition.
- Tâche 6 : l'avis de la gomme périmé est réglé dans le cœur par un cachet de refus (révision,
  calque, image, outils, masque) ; l'interface n'affiche que `session.erased_nothing()`. Petite
  modification du cœur hors de la liste de fichiers de la tâche.
- Revue finale (décision A1 de Mickaël, 2026-10-17) : à 880 × 560 « Writes » et « Fill » sont sous
  le pied visible de la colonne ; on ajoute un rappel dans la barre d'état (spec 3.10).

### Mineurs reportés, acceptés par la revue finale

- Tâche 1 : le test `takes_brush_fg` est faible dans sa branche `else` ; la table de vérité n'a
  pas « fond visé absent, fond du pinceau présent, Background éteint » ; `same` et `takes_brush_fg`
  prennent des `Cell` quand `paint` et `erase` prennent des `Look<C>` (mélange voulu par le plan).
- Tâche 2 : l'avis de la gomme est posé d'après le masque seul (calque verrouillé ou hors canevas,
  il accuse le masque) ; `mask.has(Background)` est répété dans `resolve_brush` et `can_fill` ;
  tests manquants (remplissage sans effet avec couleur libre en attente sous masque partiel,
  geste multi-cases en une étape sous masque partiel, calques verrouillés) ; un appui de
  remplissage sans effet laisse un avis précédent.
- Tâche 3 : le test du remplissage sans effet ne distingue pas `can_fill` de la branche
  `edits.is_empty()` ; commentaire « written alike » imprécis ; pas de test « Everywhere » avec
  Background seul sur cases vides.
- Tâche 4 : un test ne vérifie pas que les cases intermédiaires sont vides ; pas de test « appui
  droit avec curseur Texte actif et remplissage refusé ».
- Tâche 5 : un relâchement perdu pendant que le pointeur est hors de la fenêtre termine le geste à
  la rentrée (couvert par l'arbitrage).
- Tâche 6 : pendant l'édition d'un nuancier à 1240 × 820 la palette sort de la vue ; `session.tool`
  est public et une affectation directe contourne l'effacement du cachet (documenté) ; la zone
  d'édition peut dépasser la fenêtre petite et couper la bannière ; les boutons radio et la case du
  bloc « Fill » sont des widgets egui par défaut, non comparés à la maquette ; le refus du dernier
  interrupteur n'est dit que par l'infobulle.
- Tâche 7 : le repère utilise un identifiant global et pourrait voler l'infobulle du bouton dans
  son coin de 12 pt (non vérifié) ; `tool_name` range Select et Text sous la gomme sans le dire
  (inatteignable) ; l'infobulle n'est jamais survolée sur un vrai bouton ; le test d'aide utilise
  `get_by_label` ; pas de test « clic droit sur Select laisse la barre d'état intacte ».
- Tâche 8 : le contrôle `strays()` n'apporte rien sur le menu ; l'enregistreur ne capte pas
  `isTrusted` ni la cible ; le point fixe (330, 250) dépend de la disposition.

### À regarder à l'œil (Mickaël)

1. Le repère « R » orange sur le bouton d'outil actif : lisible, sans cacher l'icône.
2. Le bloc « Fill » : boutons radio et case « All frames » par rapport à la maquette
   (`docs/maquettes/7a/maquette-7a.png`).
3. Le rappel dans la barre d'état : éteindre un interrupteur, régler « Everywhere » avec le
   remplissage, rétrécir la fenêtre à 880 × 560 ; le texte reste visible et lisible, en gris.
4. Le clic droit dans Edge (et Firefox) : il gomme sans ouvrir le menu du navigateur ; le bouton
   du stylet sous Windows se comporte comme un clic droit.
