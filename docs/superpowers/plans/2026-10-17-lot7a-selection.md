# Lot 7 a, morceau 3 : retourner, pivoter, coller un dessin venu d'ailleurs — plan de réalisation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**But :** une sélection se retourne (gauche-droite, haut-bas) et pivote d'un quart de tour (à
droite, à gauche), caractères compris (`/` devient `\`, `┌` devient `┐`) ; un dessin ASCII copié
dans un autre programme se colle par Ctrl+V comme un collage flottant ; Ctrl+Z remet aussi le
rectangle de sélection ; en ligne, Ctrl+X et Ctrl+V cessent d'agir deux fois.

**Architecture :**
- Deux fonctions pures dans `asciitect_core` :
  - `turned_char(ch, turn)`, la table des correspondances (`turn.rs`) ;
  - `read_text_art(text, font, fg)`, la lecture d'un texte collé (`text_art.rs`).
- La session (`session/selection.rs`) s'en sert :
  - une sélection posée devient un `Floating` provisoire, transformé, posé aussitôt, comme le
    font déjà les flèches ;
  - un collage flottant est transformé sur place.
- L'historique (`history.rs`) garde, pour chaque étape qui pose un contenu, le rectangle de
  sélection d'avant et d'après, comme il garde déjà sa « home ».
- L'application n'ajoute que le câblage :
  - quatre actions dans la table des raccourcis ;
  - quatre icônes dans la bande au-dessus du dessin ;
  - Apply et Cancel toujours présents ;
  - l'aiguillage de `Event::Paste` ;
  - la phrase de la barre d'état.

**Outils :** Rust 1.98, egui/eframe 0.36.2, egui_kittest 0.36.2, Node 22+, Microsoft Edge,
Windows PowerShell 5.1. Aucun paquet nouveau.

**Spec :** `docs/superpowers/specs/2026-10-17-lot-7a-outils-design.md`, **section 5** (validée par
Mickaël le 2026-10-17). Maquette : `docs/maquettes/7a/selection/maquette-selection.png`.
Lire la section 5 en entier avant chaque tâche.

**Branche :** `lot7a-selection`, dans le worktree
`C:\Users\micka\Desktop\Asciitect\.claude\worktrees\lot7a-selection`, partie de `main` `c45fdc6`.
- Ne jamais toucher au dépôt principal `C:\Users\micka\Desktop\Asciitect`, ni aux autres
  worktrees : d'autres sessions y travaillent.
- Ne jamais pousser.

Les signatures viennent de la lecture du code sur `c45fdc6`. Si l'une s'avère fausse à
l'exécution, garder l'intention de la tâche, adapter le minimum, et le noter dans « État ».

## Global Constraints

- **Tables (spec 5.6)** :
  - Aucune lettre ni aucun chiffre (`char::is_alphanumeric`) n'entre dans une table, ni comme
    source ni comme image.
  - Signes, gauche-droite : `/`↔`\`, `(`↔`)`, `[`↔`]`, `{`↔`}`, `<`↔`>`, `«`↔`»`, `` ` ``↔`´`.
  - Signes, haut-bas : `/`↔`\`, `_`↔`¯`, `!`↔`¡`.
  - Signes, quart de tour (à droite comme à gauche) : `-`↔`|`, `/`↔`\`.
  - Cadres (U+2500–257F) :
    - quatre bras (haut, droite, bas, gauche), chacun absent, fin, épais ou double ;
    - les pointillés passent de l'horizontale à la verticale au quart de tour ;
    - les coins arrondis `╭╮╯╰` se comportent comme les coins droits ;
    - `╱`↔`╲` sous les quatre transformations, et `╳` reste.
  - Blocs (U+2580–259F) :
    - quatre quarts (`▘▝▖▗▀▄▌▐▚▞▙▛▜▟█`) ;
    - huitièmes : `▁`↔`▔` (haut-bas), `▏`↔`▕` (gauche-droite), et `▁`→`▏`→`▔`→`▕`→`▁` au quart
      de tour à droite ;
    - le reste ne change pas.
  - Un caractère dont l'image n'existe pas reste, et tout son cycle avec lui.
- **Glyphes (spec 5.6)** : une case change de glyphe seulement si les trois conditions sont
  réunies :
  - son glyphe a un caractère ;
  - ce glyphe est celui que `by_char` rend pour ce caractère ;
  - l'image de ce caractère a un glyphe dans la police du contenu transformé.

  Couleur et fond suivent la case.
- **Positions (spec 5.5)** :
  - un retournement garde le rectangle ;
  - un quart de tour d'un bloc W × H en (x, y) donne H × W en
    `(x + (W − H) / 2, y + (H − W) / 2)`, en division entière Rust (`i32`, tronquée vers zéro).
- **Comportement (spec 5.5)** :
  - **Sélection posée** : une étape d'annulation par commande. La zone laissée est vidée, les
    cases vides du bloc sont transparentes, ce qui sort est coupé, et la sélection devient le
    rectangle posé.
  - **Collage flottant** : transformé sans étape.
  - **Sans effet** :
    - sans sélection ;
    - sur un calque verrouillé ;
    - pendant un geste de la souris (`Gesture::Pointer`) ;
    - pendant la saisie de texte (`accepts_text`) ;
    - pendant la lecture de l'animation (côté application).
- **Annulation (spec 5.5, décision 11)** : toute étape posée par `commit_floating` garde le
  rectangle d'avant et d'après. Cela couvre les quatre commandes, les flèches, le glissement à
  la souris et la pose d'un collage. Ctrl+Z rend celui d'avant, Ctrl+Y celui d'après.
- **Lecture du texte (spec 5.7)** :
  - fins de ligne : `\r\n`, `\n`, `\r` ;
  - tabulation : jusqu'à la colonne multiple de 8 suivante ;
  - retirés sans prendre de case : `ESC [` … jusqu'à l'octet final (`'@'..='~'`), les autres
    `char::is_control`, et `U+FEFF` ;
  - `char::is_whitespace` (espace insécable comprise) → case vide ;
  - caractère trouvé par `by_char` → ce glyphe, `fg` donné, fond `None` ;
  - caractère absent → case vide, compté dans `missing` ;
  - recadrage sur les cases non vides, puis coupe à `MAX_CANVAS` (1 024) colonnes et lignes
    (`cut`).
- **Quel contenu coller (spec 5.7)** : on colle le clip interne si `clipboard_text()`, normalisé,
  est égal au texte reçu normalisé. Normaliser, c'est ramener `\r\n` et `\r` à `\n` puis retirer
  les `\n` finaux. Sinon on colle le texte. Le clip interne n'est pas remplacé.
- **Presse-papiers (spec 5.7)** : dans `App::keyboard`, une action Cut, Copy ou Paste rendue par
  `Keyboard::resolve` à partir d'une touche est ignorée. Ces trois actions ne viennent que de
  `Event::Cut`, `Event::Copy` et `Event::Paste`.
- **Textes exacts** (constantes ou fonctions nommées, en anglais) :
  - libellés des actions : `Flip horizontally`, `Flip vertically`, `Rotate right`,
    `Rotate left` ;
  - touches : Shift+H, Shift+V, Shift+R, Shift+L ;
  - boutons `Apply` et `Cancel`, infobulles `Enter` et `Esc` ;
  - barre d'état :
    - `1 character not in the font: left empty` ;
    - `{n} characters not in the font: left empty` ;
    - `Cut to 1024 × 1024` ;
    - les deux joints par ` · ` ;
    - `Nothing to paste from this text`.
- **Bande au-dessus du dessin (spec 5.8)** :
  - ordre : `Grid`, `Transparency`, séparateur, les quatre boutons dans l'ordre de la table,
    séparateur, `Apply`, `Cancel` ;
  - tout est toujours présent ;
  - les boutons sont grisés quand leur commande est sans effet, Apply et Cancel hors collage ;
  - un seul `horizontal_wrapped`, qui passe à la ligne selon la largeur seule ;
  - le nom de l'outil en tête de bande est retiré (règle de Mickaël du 2026-10-17, déjà
    appliquée sur `lot5-sites`) ;
  - la rangée « Floating selection » disparaît.
- Aucune dépendance nouvelle. Aucun changement de format de fichier. Textes de l'interface en
  anglais, en phrases entières. Documentation en français ; code, noms de tests, commits et
  commentaires en anglais ; une phrase de rôle par élément public, comme le code voisin. Tout
  compile pour `wasm32-unknown-unknown`.
- **Lancer cargo** : jamais depuis Git Bash (son `link.exe` masque celui de MSVC), ni
  directement dans l'outil PowerShell. Toujours cette forme, depuis l'outil PowerShell ; seule la
  partie `cargo …` change, et les étapes ne donnent qu'elle :

  ```powershell
  cmd /c "cd /d C:\Users\micka\Desktop\Asciitect\.claude\worktrees\lot7a-selection && powershell -NoProfile -ExecutionPolicy Bypass -Command "". .\scripts\toolchain.ps1; cargo test -p asciitect_core --locked --test turn"" > %TEMP%\asciitect-7a3.txt 2>&1"; Get-Content "$env:TEMP\asciitect-7a3.txt" -Tail 25
  ```

- **Avant chaque commit** : `cargo fmt --all`, puis
  `cargo clippy --workspace --all-targets --locked -- -D warnings`, puis
  `cargo clippy -p asciitect_app --target wasm32-unknown-unknown --locked -- -D warnings`.
- **Commits** : n'ajouter que des chemins nommés (`git add <fichiers>`), jamais `git add -A`.
  Chaque message finit par la ligne `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- **Presse-papiers réel** :
  - le banc Edge n'envoie jamais Ctrl+C, Ctrl+X ni Ctrl+V, car un Edge sans fenêtre écrit dans
    le vrai presse-papiers de Windows ;
  - les tests d'interface envoient `Event::Paste`, `Event::Copy` et `Event::Cut`, et lisent
    `OutputCommand::CopyText`.
- Ne jamais effacer de fichier hors du worktree (pas de `rm` dans `%TEMP%` ni `/tmp`).
- Les tests d'interface sur `main` n'ont pas le vrai thème par défaut. Un test qui mesure la
  bande appelle `asciitect_app::theme::apply(&window.ctx)` puis `window.run()`, comme
  `tests/ui/typographer.rs:105`.
- **Fichiers à ne pas toucher** (le lot B les réécrit en parallèle) : `colors.rs`, `dialogs.rs`
  (sauf si un test de l'aide doit compter quatre actions de plus), `files.rs`, `save.rs`,
  `animation*`.

## Review Focus

Ces entrées découlent de la spec sans qu'elle les nomme, et elles mordraient à l'usage. Elles
vont de la plus probable à la moins probable ; chacune a son test dans la tâche indiquée.

1. **Un texte copié dans le Bloc-notes, un terminal ou une page web.** Il arrive avec des
   `\r\n`, une fin de ligne finale, des espaces en fin de ligne, des tabulations et des espaces
   insécables. On attend le dessin sans marge invisible, chaque ligne à sa colonne. Tests aux
   tâches 4 et 5.
2. **Une copie faite dans Asciitect qui revient par le presse-papiers.** Windows ou la page
   peuvent l'avoir changée en `\r\n` avec une fin de ligne finale. Elle doit être reconnue et
   garder couleurs et fonds. Tests aux tâches 4 et 5.
3. **Pivoter au bord du canevas, annuler, pivoter encore.** Le premier quart de tour coupe le
   bloc. Ctrl+Z rend tout, rectangle compris. Le second quart de tour donne exactement le même
   résultat que le premier. Test à la tâche 3.
4. **Retourner un collage flottant à l'écran.** Le contour ne change pas, mais ce qui est peint
   doit changer, aujourd'hui comme après le cache du lot B. Test à la tâche 6.
5. **Coller un très gros texte** (un fichier entier, 2 000 lignes de 2 000 caractères). Il est
   coupé à 1 024 × 1 024, sans panique, et la barre d'état le dit. Tests aux tâches 4 et 5.

---

### Task 1: la table des correspondances

**Files:**
- Create: `crates/asciitect_core/src/turn.rs`
- Modify: `crates/asciitect_core/src/lib.rs` (`mod turn;`, `pub use turn::{Turn, turned_char};`)
- Test: `crates/asciitect_core/tests/turn.rs`, `crates/asciitect_io/tests/turn_pixels.rs`

**Interfaces:**
- Produces :
  ```rust
  #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
  pub enum Turn { FlipHorizontal, FlipVertical, RotateRight, RotateLeft }
  impl Turn {
      pub const ALL: [Turn; 4];
      /// The turn that undoes this one: a flip undoes itself, right and left undo each other.
      pub fn inverse(self) -> Turn;
      /// Whether the turn swaps width and height (the quarter turns).
      pub fn swaps_sides(self) -> bool;
  }
  /// The character that stands for `ch` once turned; `ch` itself when it has none.
  pub fn turned_char(ch: char, turn: Turn) -> char;
  ```

- [ ] **Step 1 : tests qui échouent, dans `crates/asciitect_core/tests/turn.rs`.**
  Écrire `fn covered() -> impl Iterator<Item = char>` (U+0020–007E, U+00A0–00FF,
  U+2500–259F) et `use Turn::*`. Abréviations : H, V, R et L pour les quatre transformations.
  - `flips_undo_themselves` : pour tout c couvert, H(H(c)) = c et V(V(c)) = c.
  - `a_quarter_turn_and_its_inverse_cancel_out_and_four_make_a_full_turn` : L(R(c)) = c,
    R(L(c)) = c et R(R(R(R(c)))) = c.
  - `two_quarter_turns_are_both_flips_for_frames_and_blocks` : pour U+2500–259F,
    R(R(c)) = H(V(c)).
  - `no_letter_or_digit_turns_or_appears` : si `c.is_alphanumeric()`, alors l'image vaut c pour
    les quatre transformations ; et une image différente de c n'est jamais alphanumérique.
  - `frames_turn_into_frames_and_blocks_into_blocks` : l'image d'un U+2500–257F reste dans
    U+2500–257F, celle d'un U+2580–259F dans U+2580–259F.
  - `the_pairs_written_by_hand_hold` : chaque triplet `(source, turn, attendu)` donne
    `turned_char(source, turn) == attendu`.
    ```rust
    const PAIRS: &[(char, Turn, char)] = &[
        ('/', FlipHorizontal, '\\'), ('(', FlipHorizontal, ')'), ('[', FlipHorizontal, ']'),
        ('{', FlipHorizontal, '}'), ('<', FlipHorizontal, '>'), ('«', FlipHorizontal, '»'),
        ('`', FlipHorizontal, '´'), ('/', FlipVertical, '\\'), ('_', FlipVertical, '¯'),
        ('!', FlipVertical, '¡'), ('-', RotateRight, '|'), ('|', RotateLeft, '-'),
        ('/', RotateRight, '\\'), ('┌', FlipHorizontal, '┐'), ('╒', FlipHorizontal, '╕'),
        ('├', FlipHorizontal, '┤'), ('┌', FlipVertical, '└'), ('┌', RotateRight, '┐'),
        ('┐', RotateRight, '┘'), ('┘', RotateRight, '└'), ('└', RotateRight, '┌'),
        ('━', RotateRight, '┃'), ('╞', RotateRight, '╥'), ('╼', RotateRight, '╽'),
        ('╭', FlipHorizontal, '╮'), ('╭', RotateRight, '╮'), ('╱', FlipHorizontal, '╲'),
        ('╱', RotateRight, '╲'), ('╳', FlipVertical, '╳'), ('┄', RotateRight, '┆'),
        ('┄', FlipHorizontal, '┄'), ('▌', FlipHorizontal, '▐'), ('▀', FlipVertical, '▄'),
        ('▀', RotateRight, '▐'), ('▐', RotateRight, '▄'), ('▄', RotateRight, '▌'),
        ('▌', RotateRight, '▀'), ('▖', FlipHorizontal, '▗'), ('▘', RotateRight, '▝'),
        ('▚', FlipHorizontal, '▞'), ('▙', FlipHorizontal, '▟'), ('▁', FlipVertical, '▔'),
        ('▏', FlipHorizontal, '▕'), ('▁', RotateRight, '▏'), ('▏', RotateRight, '▔'),
        ('▔', RotateRight, '▕'), ('▕', RotateRight, '▁'),
        // Unchanged: no counterpart, a letter, or a cycle that would need a letter.
        ('<', RotateRight, '<'), ('^', RotateRight, '^'), ('^', FlipVertical, '^'),
        ('(', RotateRight, '('), ('_', RotateRight, '_'), ('▂', RotateRight, '▂'),
        ('░', FlipHorizontal, '░'), ('º', FlipHorizontal, 'º'), ('b', FlipHorizontal, 'b'),
        ('R', FlipHorizontal, 'R'), ('v', FlipVertical, 'v'), ('x', RotateRight, 'x'),
    ];
    ```
- [ ] **Step 2 : test de pixels qui échoue, dans `crates/asciitect_io/tests/turn_pixels.rs`.**
  La police intégrée 8 × 8 (`asciitect_io::builtin_fonts().remove(0).1`) sert d'oracle pour les
  cadres et les blocs.
  - `fn edges(bits: &[bool], w: usize, h: usize) -> [Vec<usize>; 4]` rend, pour le haut, la
    droite, le bas et la gauche, les longueurs des suites de pixels allumés sur ce bord. Le haut
    et le bas se lisent de gauche à droite, la gauche et la droite de haut en bas.
  - `fn turned_edges(e: [Vec<usize>; 4], t: Turn) -> [Vec<usize>; 4]`, où `rev` renverse une
    liste :
    - H : `[rev(top), left, rev(bottom), right]` ;
    - V : `[bottom, rev(right), top, rev(left)]` ;
    - R : `[rev(left), top, rev(right), bottom]` ;
    - L : `[right, rev(bottom), left, rev(top)]`.
  - `turned_frames_and_blocks_have_the_turned_edges_of_the_font` vérifie, pour chaque c de
    U+2500–259F et chaque transformation t telle que c et d = `turned_char(c, t)` aient un glyphe,
    que d ≠ c, et que c ne soit pas dans `EXCEPTIONS` :
    `edges(d) == turned_edges(edges(c), t)`.
    - Il exige aussi plus de 250 couples vérifiés.
    - `EXCEPTIONS: &[(char, &str)]` part vide. Un caractère n'y entre que si son échec vient du
      dessin de font8x8 et non de la table, avec la raison en une ligne ; le relecteur juge
      chaque entrée.
- [ ] **Step 3 : lancer** `cargo test -p asciitect_core --locked --test turn` et
  `cargo test -p asciitect_io --locked --test turn_pixels` : échec de compilation (`Turn`
  inconnu).
- [ ] **Step 4 : écrire `turn.rs`.**
  - Signes : de petites tables de paires.
  - Cadres : une table `(char, [Arm; 4])` pour les caractères à bras (U+2500–2503,
    U+250C–254B, U+2550–256C, U+2574–257F), avec `enum Arm { None, Light, Heavy, Double }` lu
    dans les noms Unicode. Ensuite :
    - transformer les bras : H échange droite et gauche, V échange haut et bas, R fait passer
      haut → droite → bas → gauche → haut ;
    - chercher le caractère qui a ces bras, et garder c s'il n'y en a pas ;
    - les pointillés (U+2504–250B, U+254C–254F), les arrondis (U+256D–2570) et les diagonales
      (U+2571–2573) ont chacun leur petite table.
  - Blocs : quatre bits de quarts, plus le cycle des huitièmes.
  - Pas d'allocation à chaque appel : des tableaux `const` ou un `match`.
- [ ] **Step 5 : relancer** les deux tests : PASS. Puis `cargo test -p asciitect_core --locked`
  en entier.
- [ ] **Step 6 : commit** `feat(core): the table that turns characters with a flip or a quarter turn`

### Task 2: l'annulation remet le rectangle de sélection

**Files:**
- Modify: `crates/asciitect_core/src/history.rs` (`Group`, `replay`, trois fonctions)
- Modify: `crates/asciitect_core/src/session.rs` (`undo`, `redo`)
- Modify: `crates/asciitect_core/src/session/selection.rs` (`commit_floating`)
- Test: `crates/asciitect_core/tests/undo_selection.rs`

**Interfaces:**
- Produces (dans `history.rs`, visibilité `pub(crate)`) :
  ```rust
  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  pub(crate) struct Selections { pub before: Option<CellRect>, pub after: Option<CellRect> }
  impl History {
      /// Notes the selection before and after the open group; nothing without an open group.
      pub(crate) fn set_selections(&mut self, selections: Selections);
      /// The selection `undo` would bring back, if the step it reverts noted one.
      pub(crate) fn undo_selection(&self) -> Option<Option<CellRect>>;
      /// The selection `redo` would bring back, if the step it reapplies noted one.
      pub(crate) fn redo_selection(&self) -> Option<Option<CellRect>>;
  }
  ```
  - `Group` gagne `selections: Option<Selections>`, recopié par `replay` comme `home`.
  - `undo_selection` lit `before` sur `undo.back()`, `redo_selection` lit `after` sur
    `redo.back()`.

- [ ] **Step 1 : tests qui échouent.** Mettre en place une session 6 × 4 avec une police 1 × 1
  (`'A'` = `GlyphId(1)`), les cases (0,0) et (1,0) peintes, l'outil Select, et la sélection
  (0,0)–(1,0) tracée par `pointer_down(0,0)` puis `pointer_up(1,0)`.
  - `undoing_an_arrow_move_puts_the_selection_back` :
    - `move_selection(1, 1)` ;
    - `undo()` → `selection()` vaut celle d'avant, et le document aussi ;
    - `redo()` → la sélection déplacée.
  - `undoing_a_mouse_move_puts_the_selection_back` : la même chose avec `pointer_down(0,0)`,
    `pointer_drag(2,2)` et `pointer_up(2,2)`.
  - `undoing_a_laid_paste_puts_back_the_selection_from_before_the_paste` :
    - `copy()`, puis tracer la sélection (4,3)–(5,3) ;
    - `paste(2, 2)`, puis `commit_floating()` → la sélection est (2,2) 2 × 1 ;
    - `undo()` → (4,3)–(5,3) ;
    - `redo()` → (2,2) 2 × 1.
  - `undoing_a_pencil_stroke_leaves_the_selection_where_it_is` :
    - outil Pencil, un clic en (5,3) ;
    - outil Select, tracer (3,0)–(4,1) ;
    - `undo()` → la case (5,3) est vide, et la sélection est toujours (3,0)–(4,1).
- [ ] **Step 2 : lancer** `cargo test -p asciitect_core --locked --test undo_selection` :
  les trois premiers échouent.
- [ ] **Step 3 : écrire le code.**
  - `history.rs` comme dans Interfaces.
  - `commit_floating` calcule le rectangle d'après avant `one_step`, appelle
    `self.history.set_selections(…)` dans la fermeture de `one_step`, puis pose `self.selection`
    comme aujourd'hui.
  - `Session::undo` et `redo` lisent `undo_selection()` (ou `redo_selection()`) avant
    `history.undo` (ou `redo`). Après `go_to(spot)`, s'il y en a une, ils posent
    `self.selection` dessus : `go_to` peut avoir changé de calque, ce qui efface la sélection.
- [ ] **Step 4 : relancer** ce test, puis `cargo test -p asciitect_core --locked` : PASS.
- [ ] **Step 5 : commit** `feat(core): undo and redo bring back the selection of a step that lays cells`

### Task 3: retourner et pivoter une sélection

**Files:**
- Modify: `crates/asciitect_core/src/session/selection.rs`
- Modify: `crates/asciitect_core/src/session.rs` (champ `floating_revision: u64`)
- Test: `crates/asciitect_core/tests/turn_selection.rs`

**Interfaces:**
- Consumes : `Turn`, `turned_char` (tâche 1) ; `set_selections` (tâche 2, déjà appelé par
  `commit_floating`).
- Produces :
  ```rust
  impl Session {
      /// Whether `turn_selection` would act: a selection or a floating paste, on an unlocked
      /// layer, with no pointer gesture under way and no text being typed.
      pub fn can_turn_selection(&self) -> bool;
      /// Flips or turns the selected cells: a floating paste in place, without an undo step;
      /// cells of the layer by lifting and laying them back at once, as one undo step.
      pub fn turn_selection(&mut self, turn: Turn);
      /// Counts the changes of the floating content (a new paste, a lift, a turn), so that a
      /// view keeping a picture of it knows when to draw it again.
      pub fn floating_revision(&self) -> u64;
  }
  ```

- [ ] **Step 1 : tests qui échouent.** Mettre en place une police 1 × 2, dont les dessins sont
  tous différents :
  - `SLASH` = `GlyphId(1)`, `'/'` ;
  - `BACK` = `GlyphId(2)`, `'\\'` ;
  - `A` = `GlyphId(3)`, `'A'` ;
  - `OPEN` = `GlyphId(4)`, `'('`, sans `')'` dans la police ;
  - `BLANK` = `GlyphId(5)`, sans caractère ;
  - `SLASH2` = `GlyphId(6)`, `'/'` aussi, insérée après `SLASH`.

  Écrire aussi trois aides : `fn ink(g: GlyphId, fg: u16) -> Cell`, `fn session(cols, rows,
  cells: &[(i32, i32, Cell)]) -> Session` (outil Select) et `fn select(s, x0, y0, x1, y1)`.
  - `flipping_mirrors_the_cells_and_their_glyphs` :
    - départ : (0,0) `SLASH` fg 1 avec fond `ColorId(7)`, (1,0) `A` fg 2, (2,0) vide ;
    - sélection (0,0)–(2,0), puis `FlipHorizontal` ;
    - résultat : (0,0) vide, (1,0) `A` fg 2, (2,0) `BACK` fg 1 avec son fond 7 ;
    - `undo()` → le document de départ.
  - `rotating_keeps_the_centre_with_division_towards_zero` : sur un canevas 8 × 8, pour chaque
    ligne de `[((1,1,3,2), (1,1,2,3)), ((1,1,2,3), (1,1,3,2)), ((1,1,4,1), (2,0,1,4)),
    ((2,2,1,1), (2,2,1,1))]` (x, y, w, h avant puis après) : sélectionner le rectangle de
    gauche, `RotateRight` → `selection()` est le rectangle de droite.
  - `the_cells_left_behind_are_emptied` : un bloc 3 × 2 tout en `A` en (1,1), sur un canevas
    6 × 5, puis `RotateRight`. Il reste 6 cases peintes, toutes dans (1..=2, 1..=3), et (3,1) et
    (3,2) sont vides. C'est le défaut de `placement_changes`.
  - `two_flips_four_quarter_turns_and_right_then_left_give_back_the_document` :
    - un bloc 4 × 3 en (1,0) mêlant `SLASH`, `BACK`, `A`, `OPEN`, `BLANK` et des cases vides,
      sur un canevas 7 × 6 ;
    - pour chacune des suites `[H, H]`, `[V, V]`, `[R, L]`, `[L, R]` et `[R, R, R, R]`, partant
      à chaque fois du même document et de la même sélection : document et `selection()`
      identiques au départ.
  - `at_the_edge_the_block_is_cut_and_undo_brings_it_all_back` (Review Focus 3) :
    - canevas 6 × 2, un bloc 4 × 1 de `A` en (2,1) ;
    - `RotateRight` → 2 cases peintes, en (3,0) et (3,1), et la sélection (3,0) 1 × 2 ;
    - `undo()` → le document de départ et la sélection (2,1) 4 × 1 ;
    - `RotateRight` à nouveau → le même document qu'après le premier.
  - `glyphs_without_a_counterpart_stay` : `OPEN`, `BLANK` et `A` gardent leur identifiant
    après `FlipHorizontal` ; seule leur place change.
  - `only_the_first_glyph_of_a_character_turns` : `SLASH2` seul en (0,0), sélectionné. Après
    `FlipHorizontal`, la case garde `SLASH2`. Après un second `FlipHorizontal`, le document est
    celui de départ.
  - `nothing_turns_without_a_selection_on_a_locked_layer_during_a_gesture_or_while_typing`.
    Dans chacun des quatre cas, `can_turn_selection()` est faux et `turn_selection` ne change
    ni le document ni `state_id()` :
    - aucune sélection ;
    - calque verrouillé, posé avant `Session::new` par `doc.layer_mut(0).unwrap().locked = true` ;
    - outil Pencil avec `pointer_down` sans `pointer_up` ;
    - outil Text, avec un curseur posé par un clic.
  - `a_floating_paste_turns_without_a_step_and_lands_in_one` :
    - copier `[SLASH, A]`, puis `paste(3, 2)` ;
    - noter `state_id()` et `floating_revision()` ;
    - `FlipHorizontal` → `state_id()` n'a pas changé, `floating_revision()` a augmenté,
      `selection_preview_at(3,2)` montre `A` et `(4,2)` montre `BACK` ;
    - `commit_floating()`, puis un seul `undo()` → le document de départ.
  - `undo_after_a_turn_puts_the_selection_back` : un bloc 3 × 2 en (1,1), `RotateRight`, puis
    `undo()` → `selection()` vaut (1,1) 3 × 2.
- [ ] **Step 2 : lancer** `cargo test -p asciitect_core --locked --test turn_selection` :
  échec de compilation.
- [ ] **Step 3 : écrire le code.**
  - **`Clip::turned(&self, turn: Turn) -> Clip`** (privé) :
    - Places, avec (w, h) la taille d'avant et (x′, y′) une case du résultat :
      - H : `old(w-1-x′, y′)` ;
      - V : `old(x′, h-1-y′)` ;
      - R : le résultat fait h × w et vaut `old(y′, h-1-x′)` ;
      - L : le résultat fait h × w et vaut `old(w-1-y′, x′)`.
    - Glyphes : règle des Global Constraints, sur `self.font`, qui pour un collage contient les
      glyphes en attente.
  - **`turn_selection`** :
    - **Collage flottant** : remplacer son clip, déplacer `at` par la règle des positions
      (bornée par `clamp`), puis `floating_revision += 1`.
    - **Sélection posée** : `selected_clip`, `turned`, un `Floating { source: Some(rect),
      pending_font: None, .. }` à la position calculée, puis `commit_floating()`.
  - **`placement_changes`** vide toutes les cases du rectangle `source` (`rect_points`) au lieu
    de suivre les indices du clip.
  - **`floating_revision`** augmente aussi dans `paste` et dans `begin_selection_move` quand
    il soulève.
- [ ] **Step 4 : relancer** ce test, puis `cargo test -p asciitect_core --locked` : PASS.
- [ ] **Step 5 : commit** `feat(core): flip and turn a selection, its characters following`

### Task 4: lire un dessin collé depuis ailleurs

**Files:**
- Create: `crates/asciitect_core/src/text_art.rs`
- Modify: `crates/asciitect_core/src/lib.rs` (`mod text_art;`, `pub use text_art::{TextArt, read_text_art};`, `PasteNotice` dans le `pub use session::{…}`)
- Modify: `crates/asciitect_core/src/session.rs` (champ `paste_notice: Option<PasteNotice>`, son effacement dans `pointer_down_by`)
- Modify: `crates/asciitect_core/src/session/selection.rs` (`paste_system_text`, `float_clip`)
- Test: `crates/asciitect_core/tests/text_art.rs`, `crates/asciitect_core/tests/paste_text.rs`

**Interfaces:**
- Produces :
  ```rust
  /// A text read as cells: `w` × `h` cells, row by row, cropped to what it draws.
  #[derive(Clone, Debug, PartialEq, Eq)]
  pub struct TextArt { pub w: u32, pub h: u32, pub cells: Vec<Cell>, pub missing: usize, pub cut: bool }
  /// Reads `text` as a drawing in `font`: each character a cell of color `fg` without background.
  pub fn read_text_art(text: &str, font: &Font, fg: ColorId) -> TextArt;

  #[derive(Clone, Copy, Debug, PartialEq, Eq)]
  pub enum PasteNotice { Lost { missing: usize, cut: bool }, Nothing }
  impl Session {
      /// Pastes the text of the system clipboard: the clipboard of this session when the text
      /// is its own, else the text read as a drawing; either floats at (`x`, `y`).
      pub fn paste_system_text(&mut self, text: &str, x: i32, y: i32);
      /// What the status bar says about the last paste of a text, while it matters.
      pub fn paste_notice(&self) -> Option<PasteNotice>;
  }
  ```

- [ ] **Step 1 : tests qui échouent, dans `tests/text_art.rs`.** Police 1 × 1 :
  `'/'` = `GlyphId(3)` (l'identifiant n'est pas le point de code), `'\\'` = `GlyphId(4)`,
  `'_'` = `GlyphId(5)`, `' '` = `GlyphId(6)` ; `fg` = `ColorId(2)`. On écrit `G` pour une case
  peinte et `E` pour `Cell::EMPTY`.
  - `lines_end_with_crlf_lf_or_cr` : `"/\\\r\n_\rx"`, où `x` est absent de la police → trois
    lignes lues. La troisième n'a que la case vide de `x`, et le recadrage la retire : `w = 2`,
    `h = 2`, cellules `[G/, G\, G_, E]`, `missing = 1`.
  - `a_tab_goes_to_the_next_multiple_of_eight` : `"/\n\t/"` → `w = 9`, `h = 2` ; `'/'` en
    (0,0) et en (8,1).
  - `spaces_and_no_break_spaces_are_transparent` : `" /\u{a0}/  "` → `w = 3`, `[G/, E, G/]`.
    La police a pourtant un glyphe pour `' '`.
  - `escape_sequences_controls_and_byte_order_marks_take_no_cell` :
    `"\u{feff}\u{1b}[31m/\u{1b}[0m\u{7}"` → `w = 1`, `h = 1`, `missing = 0`.
  - `missing_characters_leave_an_empty_cell_and_are_counted` : `"/é😀/"` → `w = 4`,
    `[G/, E, E, G/]`, `missing = 2`.
  - `cells_take_the_colour_given_without_background` : chaque case peinte a `ink.fg = fg`,
    `bg = None`, et le glyphe que donne `by_char` (`GlyphId(3)` pour `'/'`).
  - `the_drawing_is_cropped_to_what_it_draws` : `"\n\n   /\n  \n"` → `w = 1`, `h = 1`.
  - `a_text_wider_or_taller_than_the_largest_canvas_is_cut` (Review Focus 5) :
    - 2 000 lignes de 2 000 `'/'` → `w = 1024`, `h = 1024`, `cut = true` ;
    - `"/"` → `cut = false`.
  - `a_text_with_nothing_to_draw_is_empty` : `""`, `"   \n"` et `"é"` → `w = 0`, `h = 0`,
    `cells` vide ; `missing` vaut 0, 0 et 1.
- [ ] **Step 2 : tests qui échouent, dans `tests/paste_text.rs`.** Session 6 × 4, police
  comme ci-dessus plus `'A'` = `GlyphId(7)`. Les cases (0,0) et (1,0) sont en `A`, avec fg
  `ColorId(1)` et fond `ColorId(4)`. Outil Select, (0,0)–(1,0) sélectionné, puis `copy()`.
  - `a_text_from_elsewhere_floats_where_asked_and_lands_in_one_step` :
    - `paste_system_text("/\\\r\n_\r\n", 2, 1)` → `has_floating_selection()`, l'outil est
      Select, et `selection_outline()` vaut (2,1) 2 × 2 ;
    - le document n'a pas changé ;
    - `commit_floating()` → `'/'` en (2,1), `'\\'` en (3,1) et `'_'` en (2,2), de la couleur
      `brush.fg` et sans fond ;
    - un seul `undo()` → le document de départ.
  - `a_copy_made_here_comes_back_with_its_colours_even_with_crlf` (Review Focus 2) :
    - le texte reçu est `clipboard_text()` avec `\n` remplacé par `\r\n` et `"\r\n"` ajouté ;
    - `paste_system_text(texte, 2, 2)`, puis `commit_floating()` → (2,2) et (3,2) en `A`, avec
      fg `ColorId(1)` et fond `ColorId(4)`.
  - `a_colour_not_yet_in_the_palette_joins_it_for_the_paste` :
    - `set_free_color(Well::Glyph, Rgb(1, 2, 3))`, puis `paste_system_text("/", 0, 3)` et
      `commit_floating()` ;
    - la case (0,3) a un fg dont la couleur dans la palette est `Rgb(1, 2, 3)`.
  - `the_notice_says_what_was_lost_while_the_paste_floats` :
    - `paste_system_text("/é😀", 0, 2)` → `paste_notice() == Some(Lost { missing: 2, cut: false })` ;
    - `commit_floating()` → `None` ;
    - recoller, puis `clear_selection()` (Échap) → `None`.
  - `a_text_with_nothing_to_draw_floats_nothing_and_says_so` :
    - `paste_system_text("é", 0, 0)` → pas de flottant, `paste_notice() == Some(Nothing)`, et
      `state_id()` inchangé ;
    - `pointer_down(5,3)` → `None`.
  - `nothing_is_pasted_on_a_locked_layer` : pas de flottant, et document inchangé.
- [ ] **Step 3 : lancer** `cargo test -p asciitect_core --locked --test text_art --test paste_text` :
  échec de compilation.
- [ ] **Step 4 : écrire le code.**
  - **`read_text_art`** suit les Global Constraints : lecture en lignes de cases, recadrage,
    puis coupe.
  - **`float_clip(&mut self, clip: Clip, x: i32, y: i32, pending_font: Option<Font>)`** reprend
    la seconde moitié de `paste` (privé, partagé par les deux collages) : annuler le geste, finir
    la saisie, passer à Select, poser `floating`, et `floating_revision += 1`.
  - **`paste_system_text`** :
    - commence par `paste_notice = None` ;
    - si le texte est celui du clip (règle des Global Constraints), appelle `paste(x, y)` ;
    - sur un calque verrouillé, s'arrête ;
    - sinon lit le texte avec `brush.fg` ;
    - si rien ne reste, pose `Nothing` et s'arrête ;
    - sinon appelle `resolve_free_colors(true, false)`, puis remet `ink.fg = brush.fg` sur
      chaque case peinte (la couleur libre a pu recevoir une place dans la palette) ;
    - fait flotter un `Clip` avec la police du document, et `pending_font: None` ;
    - pose enfin `Lost { missing, cut }` si `missing > 0` ou `cut`.
  - **Effacement de la note** : `commit_floating` et `cancel_selection_gesture` (quand un
    flottant existait) l'effacent ; `pointer_down_by` n'efface que `Nothing`.
- [ ] **Step 5 : relancer** ces tests, puis `cargo test -p asciitect_core --locked` : PASS.
- [ ] **Step 6 : commit** `feat(core): read a text from another program as a drawing to paste`

### Task 5: coller depuis le presse-papiers dans la fenêtre et dans la page

**Files:**
- Modify: `crates/asciitect_app/src/app.rs` (`fn paste_point(&self) -> (i32, i32)`, utilisé par `Action::Paste`)
- Modify: `crates/asciitect_app/src/app/keyboard.rs`
- Modify: `crates/asciitect_app/src/bars.rs` (`paste_notice_text`, et la ligne de `status`)
- Modify: `crates/asciitect_app/tests/ui/commands.rs` (les deux `Event::Paste("x")`, lignes 113 et 243)
- Create: `crates/asciitect_app/tests/ui/paste_text.rs` (et `mod paste_text;` dans `tests/ui/main.rs`)

**Interfaces:**
- Consumes : `paste_system_text`, `paste_notice`, `PasteNotice` (tâche 4).
- Produces : `pub fn paste_notice_text(notice: PasteNotice) -> String` dans `bars.rs`.

- [ ] **Step 1 : tests unitaires qui échouent, dans `bars.rs`.**
  `the_paste_notice_says_what_was_lost` vérifie ces textes, au caractère près :
  - `Lost { missing: 1, cut: false }` → `"1 character not in the font: left empty"` ;
  - `Lost { missing: 3, cut: false }` → `"3 characters not in the font: left empty"` ;
  - `Lost { missing: 0, cut: true }` → `"Cut to 1024 × 1024"` ;
  - `Lost { missing: 2, cut: true }` → `"2 characters not in the font: left empty · Cut to 1024 × 1024"` ;
  - `Nothing` → `"Nothing to paste from this text"`.
- [ ] **Step 2 : tests d'interface qui échouent, dans `tests/ui/paste_text.rs`.** Fenêtre
  `window()` (16 × 8, police intégrée).
  - `a_text_from_another_program_floats_under_the_pointer_and_enter_lays_it` :
    - `send` de `Event::PointerMoved(cell_center(&w, 2, 1))` et `Event::Paste("/\\\r\n_".into())` ;
    - un flottant existe ;
    - `key_press(Key::Enter)` → `char_at` vaut `'/'` en (2,1), `'\\'` en (3,1) et `'_'` en
      (2,2).
  - `a_copy_made_here_comes_back_with_its_colours` :
    - peindre (0,0) avec un fond choisi, sélectionner la case, `send` `Event::Copy` ;
    - lire le texte de `OutputCommand::CopyText` dans la sortie de la fenêtre, comme
      `commands.rs:126-158` ;
    - pointeur sur (5,5), `Event::Paste(texte + "\r\n")`, puis Entrée → (5,5) a le même fond que
      (0,0).
  - `the_status_bar_says_what_was_lost_until_the_paste_is_laid` :
    - `Event::Paste("/😀".into())` → `query_by_label("1 character not in the font: left empty")`
      existe ;
    - Entrée → il n'existe plus.
  - `in_a_page_the_paste_key_then_the_paste_event_paste_once`. Dans une page, la touche arrive
    avant l'événement ; on le simule dans la fenêtre :
    - copier `'A'` d'abord, pour que le clip interne existe ;
    - `send` de `Event::Key { key: Key::V, physical_key: None, pressed: true, repeat: false,
      modifiers: Modifiers::COMMAND }` puis `Event::Paste("/".into())`, pointeur sur (6,6) ;
    - Entrée → `'/'` en (6,6), et aucun `'A'` hors de (0,0).
  - `in_a_page_cut_keeps_what_it_cut` :
    - `'A'` en (0,0) sélectionné ;
    - la touche Ctrl+X puis `Event::Cut` → la case est vide, et le dernier `CopyText` vaut `"A"` ;
    - `Event::Paste("A")` sur (4,4), puis Entrée → `'A'` en (4,4).
  - `in_a_page_the_text_tool_types_a_pasted_text` :
    - outil Text, clic en (1,1) ;
    - la touche Ctrl+V puis `Event::Paste("ab".into())` → `'a'` en (1,1) et `'b'` en (2,1), et
      aucun flottant.
  - Dans `commands.rs`, les deux tests envoient désormais le texte que leur copie a produit, au
    lieu de `"x"`, et gardent leurs assertions.
- [ ] **Step 3 : lancer**
  `cargo test -p asciitect_app --locked --test ui -- paste_text:: commands::` et
  `cargo test -p asciitect_app --locked --lib bars::` : échecs.
- [ ] **Step 4 : écrire le code.**
  - **`keyboard.rs`** :
    - `Event::Paste(text)` : avec `typing`, `paste_text`, comme aujourd'hui ; sinon, avec
      `let (x, y) = self.paste_point();`, appeler `self.editor.session.paste_system_text(&text, x, y)` ;
    - la branche `Keyboard::of(ctx).resolve(…)` ignore `Action::Cut | Action::Copy |
      Action::Paste`, avec une phrase de commentaire qui dit pourquoi (la page envoie la touche
      puis l'événement).
  - **`app.rs`** : `paste_point` reprend la règle actuelle de `Action::Paste` (sous le pointeur,
    sinon le coin de la sélection, sinon (0, 0)), et `Action::Paste` l'utilise.
  - **`bars::status`** : après l'avis de la gomme, s'il y a une note, un séparateur puis
    `ui.weak(paste_notice_text(notice))`.
- [ ] **Step 5 : relancer** ces tests, puis `cargo test -p asciitect_app --locked` en entier :
  PASS.
- [ ] **Step 6 : commit** `feat(app): paste a drawing copied from another program; in a page, cut, copy and paste act once`

### Task 6: les quatre boutons, les touches et la bande au-dessus du dessin

**Files:**
- Modify: `crates/asciitect_app/src/shortcuts.rs` (quatre `Action`, `ALL` passe de 26 à 30, `label`, `default_binding`, `fn turn(self) -> Option<Turn>`)
- Modify: `crates/asciitect_app/src/icons.rs` (quatre `Icon`, `ALL` passe de 19 à 23, leur dessin)
- Modify: `crates/asciitect_app/src/app.rs` (`perform`, `edit`)
- Modify: `crates/asciitect_app/src/layout.rs` (la bande)
- Modify: `crates/asciitect_app/src/canvas_overlay.rs` (un test unitaire)
- Modify: `crates/asciitect_app/tests/ui/selection.rs:154`, `crates/asciitect_app/tests/ui/typographer.rs:97` (libellés `Apply`, `Cancel`)
- Create: `crates/asciitect_app/tests/ui/turn.rs` (et `mod turn;` dans `tests/ui/main.rs`)

**Interfaces:**
- Consumes : `Turn`, `can_turn_selection`, `turn_selection`, `floating_revision` (tâches 1 et 3).
- Produces : `Action::{FlipHorizontal, FlipVertical, RotateRight, RotateLeft}`, placées dans
  `ALL` juste avant `Help` ; `Icon::{FlipHorizontal, FlipVertical, RotateRight, RotateLeft}`.

- [ ] **Step 1 : tests unitaires qui échouent.**
  - `shortcuts.rs`, `the_turns_take_shift_and_leave_the_plain_letters_alone` :
    - `resolve(Key::H, Modifiers::SHIFT)` → `FlipHorizontal`, de même V, R et L ;
    - `resolve(Key::L, Modifiers::NONE)` → `Line` ;
    - `resolve(Key::R, Modifiers::NONE)` → `None` ;
    - `Action::FlipHorizontal.tip()` → `"Flip horizontally · Shift+H"` ;
    - `Action::RotateLeft.turn()` → `Some(Turn::RotateLeft)`, et `Action::Copy.turn()` → `None`.
    - Le test existant des touches de page (`:535-553`) passe sans changement : ce sont des
      lettres, que la page laisse au navigateur.
  - `canvas_overlay.rs`, `turning_a_floating_paste_changes_what_is_painted` (Review Focus 4) :
    - un `Editor` 4 × 2 avec la police intégrée, `'/'` peint en (0,0) ;
    - sélectionner (0,0)–(1,0), copier, `paste(0, 1)` ;
    - `painted_glyph_boxes` → une seule boîte ;
    - `turn_selection(FlipHorizontal)` → toujours une boîte, plus à droite (`min.x` plus grand),
      à la même hauteur.
- [ ] **Step 2 : tests d'interface qui échouent, dans `tests/ui/turn.rs`.**
  - `the_four_buttons_are_greyed_without_a_selection_and_a_click_flips` :
    - sans sélection, le nœud `"Flip horizontally"` a `accesskit_node().is_disabled()` ;
    - `'/'` en (0,0) et `'A'` en (1,0), sélection (0,0)–(1,0) → le nœud est actif ;
    - `.click()` → `'A'` en (0,0) et `'\\'` en (1,0).
  - `apply_and_cancel_are_greyed_until_a_paste_floats` : `"Apply"` et `"Cancel"` sont désactivés
    au départ, actifs après `perform(Action::Paste)` d'une copie, et un clic sur `Apply` pose le
    collage.
  - `shift_l_turns_left_and_keeps_the_tool` : outil Select, sélection 2 × 1, puis
    `key_press_modifiers(Modifiers::SHIFT, Key::L)` → l'outil est toujours Select et la sélection
    fait 1 × 2.
  - `while_typing_shift_h_types_an_h` :
    - une sélection (3,3)–(4,3) avec `'/'` en (3,3) ;
    - outil Text, clic en (1,1) ;
    - `send` de `Event::Key { key: Key::H, modifiers: Modifiers::SHIFT, .. }` et
      `Event::Text("H")` → `'H'` en (1,1), et `'/'` toujours en (3,3).
  - `the_strip_takes_two_lines_when_narrow_and_one_when_wide` : `window_sized` à 880 × 560 puis
    à 1 280 × 800, `theme::apply`, `run()` :
    - à 880, le `rect().top()` de `"Cancel"` est plus bas que celui de `"Grid"` ;
    - à 1 280, ils sont égaux.
  - `nothing_moves_when_a_selection_comes_floats_and_goes`, aux deux tailles. Relever les
    `rect()` de `"Grid"`, `"Transparency"`, des quatre boutons, de `"Apply"` et `"Cancel"`, et
    `cell_rect(&w, 0, 0)`, à quatre moments :
    1. sans sélection ;
    2. avec une sélection tracée ;
    3. pendant un collage flottant ;
    4. après Échap.

    Les quatre relevés sont égaux.
- [ ] **Step 3 : lancer**
  `cargo test -p asciitect_app --locked --test ui -- turn:: selection:: typographer::` et
  `cargo test -p asciitect_app --locked --lib shortcuts:: canvas_overlay::` : échecs.
- [ ] **Step 4 : écrire le code.**
  - **`shortcuts.rs`** : libellés et touches des Global Constraints (`Binding { key, command:
    false, shift: true }`).
  - **`icons.rs`** : deux triangles de part et d'autre d'un axe en pointillé, l'un plein (axe
    vertical pour H, horizontal pour V) ; une flèche en arc (sens horaire pour R, l'autre pour L).
    Même trait que les icônes voisines, dans la boîte d'environ 10 points autour du centre.
  - **`app.rs`, `perform`** :
    - avant `playback.stop()`, ajouter
      `if let Some(turn) = action.turn() { if !self.panels.animation.playback.is_playing() { self.editor.session.turn_selection(turn); } return; }` ;
    - dans `edit`, mettre les quatre actions dans le bras « handled by `perform` ».
  - **`layout.rs`**, la bande : un seul `horizontal_wrapped`, dans l'ordre des Global
    Constraints :
    - les quatre boutons par `bars::action_button(ui, icon, action, false, enabled)`, avec
      `enabled = session.can_turn_selection() && !playing`, et l'action cliquée rendue par `show`
      (`asked`), pour que `perform` l'exécute ;
    - `Apply` et `Cancel` par `ui.add_enabled(floating, egui::Button::new("Apply"))`, avec
      `.on_hover_text("Enter")` et `.on_disabled_hover_text("Enter")`, de même `"Esc"` ;
    - plus de nom d'outil, plus de rangée « Floating selection ».
  - **Tests à mettre à jour** : `selection.rs:154` cherche `"Apply"`, `typographer.rs:97`
    `"Cancel"`. Si un test de l'aide compte les lignes, il en compte quatre de plus.
- [ ] **Step 5 : relancer** ces tests, puis `cargo test -p asciitect_app --locked` en entier :
  PASS.
- [ ] **Step 6 : commit** `feat(app): four buttons and Shift keys flip and turn the selection; Apply and Cancel keep their place`

### Task 7: le banc Edge colle, pose et retourne

**Files:**
- Modify: `packaging/web-bench/files.mjs` (un scénario de plus dans `fileScenarios`)

**Interfaces:**
- Consumes : le programme des tâches 1 à 6, et les aides du banc (`press`, `letter`, `ctrl`,
  `enter`, `run`, `page.download`, `silent`, `park`).

- [ ] **Step 1 : écrire le scénario**
  `'a text pasted from elsewhere is laid, flipped with Shift+H and saved as drawn'`. Partir
  d'un dessin neuf (« Untitled »), comme les autres scénarios.
  1. `park(b)` d'abord, pour que le pointeur ne soit pas sur une case près du bord : le collage
     arrive alors au coin de la sélection ou en (0, 0). Puis coller, sans toucher au
     presse-papiers de Windows :
     ```js
     await b.eval(`(() => { const dt = new DataTransfer(); dt.setData('text/plain', '/(\\r\\n[_');
       document.dispatchEvent(new ClipboardEvent('paste', { clipboardData: dt, bubbles: true, cancelable: true }));
       return true; })()`);
     ```
     eframe écoute « paste » sur `document`, et seulement quand la page a le focus : un clic sur
     le canevas, ou le trait des autres scénarios, le lui donne avant.
  2. Entrée pose le collage, Ctrl+A sélectionne tout, puis Shift+H : `press(b, 'H', 'KeyH', 72, 8)`,
     8 étant Maj dans CDP.
  3. Ctrl+S puis Entrée → `page.download('Untitled.asciitect')`. Prendre le nom réel si la page
     en propose un autre.
  4. `run('export-text', fichier, sortie, '--frame', '0')`, puis lire la sortie et en garder les
     lignes non vides, sans leurs espaces de bout.
  5. Vérifier qu'il reste exactement `[')\\', '_]']` : le retournement de tout le canevas déplace
     le bloc, mais garde ses lignes alignées.
  6. Vérifier que la console est muette (`silent(b)`).
- [ ] **Step 2 : lancer le banc seul** (il faut le dossier web fabriqué) :
  ```powershell
  cmd /c "cd /d C:\Users\micka\Desktop\Asciitect\.claude\worktrees\lot7a-selection && powershell -NoProfile -ExecutionPolicy Bypass -Command "". .\scripts\toolchain.ps1; .\packaging\build-web.ps1; .\packaging\test-web.ps1"" > %TEMP%\asciitect-7a3-web.txt 2>&1"; Get-Content "$env:TEMP\asciitect-7a3-web.txt" -Tail 40
  ```
  Attendu : `ALL CHECKS PASSED`, avec les nouvelles lignes PASS du scénario. Vérifier aussi qu'il
  échoue quand on casse le programme exprès, par exemple en commentant l'appel à
  `paste_system_text`. Remettre le code ensuite.
- [ ] **Step 3 : commit** `test(web): a pasted text is laid, flipped and saved as drawn in Edge`

### Task 8: vérification et compte rendu

**Files:**
- Modify: `docs/superpowers/specs/2026-10-17-lot-7a-outils-design.md` (tableau de la section 1 :
  morceau 3 « codé (section 5) »)
- Modify: `docs/superpowers/plans/2026-10-17-lot7a-selection.md` (section « État »)

- [ ] **Step 1 : lancer `verify.ps1`** comme le dit la mémoire du projet :
  ```powershell
  cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File C:\Users\micka\Desktop\Asciitect\.claude\worktrees\lot7a-selection\verify.ps1 > %TEMP%\asciitect-7a3-verify.txt 2>&1"; Get-Content "$env:TEMP\asciitect-7a3-verify.txt" -Tail 15
  ```
  Attendu : `PASS`, avec plus de 1 050 tests et le banc Edge entièrement vert.
- [ ] **Step 2 : écrire la section « État »** : verdict, déroulé, arbitrages pris en route,
  reports, et ce que Mickaël doit regarder à l'œil :
  - les quatre icônes ;
  - un collage depuis le Bloc-notes ;
  - un collage dans Edge depuis une autre page ;
  - la bande sur deux lignes dans une fenêtre étroite.
- [ ] **Step 3 : commit** `docs(plan): record the verdict of lot 7a piece 3`

## Remise à jour sur `main` et fusion (contrôleur, après la tâche 8)

D'autres sessions avancent `main`, en particulier le lot B du plan de sortie (son plan est sur la
branche `claude/laughing-wright-c60ff4`). Avant toute fusion :
1. Remettre la branche à jour sur `main`. Si le worktree a été créé par l'application, utiliser
   `sync_with_base_branch` ; sinon `git merge main`. Résoudre les conflits ainsi :
   - **`layout.rs`** (bande) : garder la bande de cette branche. Si `lot5-sites` est arrivé, il a
     déjà retiré le nom de l'outil, et ses Apply et Cancel conditionnels cèdent la place aux
     boutons toujours présents. Ajouter les cas de `nothing_moves_when_a_selection_comes_floats_and_goes`
     à `tests/ui/steady.rs` s'il existe, avec ses aides.
   - **`app.rs`**, `Action::Paste` et `paste_point` : garder la règle du lot B (tâche 3, M5 : la
     case survolée ramenée dans l'image) dans `paste_point`, qui sert aux deux collages.
   - **`keyboard.rs`** : garder les deux changements (le lot B, tâche 2, touche aux raccourcis
     après Tab).
   - **`canvas_overlay.rs`** : si le lot B a mis en cache l'image du flottant (tâche 5,
     `FloatingKey`), ajouter `session.floating_revision()` à la clé. Le test
     `turning_a_floating_paste_changes_what_is_painted` doit passer, adapté au nouveau rendu si
     besoin, sans perdre ce qu'il prouve.
2. Relancer `verify.ps1` sur l'arbre fusionné : `PASS`.
3. Demander à Mickaël avant d'avancer `main` et avant de pousser.

## État

**Verdict, 2026-10-17 :** `verify.ps1` passe sur `a88fe1d`, c'est-à-dire la branche remise à jour
sur `main` `21c0705` (bibliothèque de polices, travaux des sites) :
- 1 223 tests, aucun échec ;
- banc Edge entièrement vert, 197 contrôles, dont le nouveau scénario du collage.

`main` n'avait pas bougé depuis la remise à jour au moment du verdict.

**Déroulé :**
- Sept tâches de code, chacune faite puis relue par un sous-agent (sonnet), les re-relectures
  ciblées par haiku.
- Rondes de correction :
  - tâche 3, une ronde : aucun test ne fixait le sens du quart de tour ;
  - tâche 4, une ronde : le message « Nothing » doit durer jusqu'au geste suivant, et un texte
    dont tout le dessin tombe hors de la limite ne doit rien faire flotter ;
  - tâche 6, deux rondes : les quatre boutons ne se séparent plus en passant à la ligne, et le
    passage à la ligne ne dépend plus que de la largeur, jamais d'un survol.
- Relecture d'ensemble : « prête avec corrections ». Une vague de cinq retouches, relue.
- Remise à jour sur `main` : deux conflits d'imports seulement. Le test de pixels lit désormais
  Font8x8 par `default_font()`, car `builtin_fonts()` a changé de forme avec la bibliothèque.
- La tâche 8 (ce compte rendu et `verify.ps1`) a été faite après la relecture d'ensemble, pour
  que le verdict porte sur le code final.

**Arbitrages pris en route** (chacun : le choix, la raison, ce qu'il coûte s'il est faux) :
- **La bande définitive tout de suite.** Plus de nom d'outil, Apply et Cancel dans la même rangée,
  toujours présents. La spec 5.8 décrivait l'ancienne bande de `main` comme un état d'attente ;
  `lot5-sites` fait le même retrait. Coût : le nom de l'outil quitte `main` un peu plus tôt.
- **Passage à la ligne par groupes.** À 880 px, la première ligne a Grid et Transparency, la
  seconde les quatre boutons puis Apply et Cancel, comme la maquette les groupe. Coût : une autre
  coupure, une fonction de `layout.rs` (`group_breaks`).
- **Le survol ne décide d'aucune ligne.** Un interrupteur éteint (Grid, Transparency) grandit
  de 2 points au survol ; c'est le défaut que tu avais vu, déjà corrigé sur `lot5-sites`. Cette
  branche ne retouche pas les interrupteurs : elle calcule seulement ses coupures sur la largeur,
  pour qu'un survol ne fasse jamais sauter un groupe de ligne. Le décalage horizontal de 2 points
  reste jusqu'à la fusion des sites.
- **Pivoter une zone entièrement vide ne crée pas d'étape d'annulation**, comme déplacer une
  zone vide aujourd'hui : l'historique ne garde pas une étape qui ne change aucune case. Coût :
  après avoir pivoté une zone vide, Ctrl+Z annule la modification d'avant (Ctrl+Y la rend).
- **Une couleur libre rejoint la palette au collage d'un texte**, même si le collage est ensuite
  annulé, comme pour le crayon et l'outil texte.
- **Un collage refusé ne touche à rien.** Un texte sans rien à dessiner, ou un calque verrouillé,
  laisse en place le collage qui flotte déjà et son message.
- **Le test « un seul collage » en ligne vérifie aussi que le compteur du flottant n'avance que
  d'un**, sans quoi il ne prouvait rien.
- **Les commits des sous-agents portent la ligne Co-Authored-By du modèle qui les a écrits**
  (Sonnet ou Haiku 5.5), et non celle d'Opus que demandait le plan.

**Reports, sans gravité, relevés par les relectures :**
- Le message d'un texte collé compte aussi les caractères absents que le recadrage ou la coupe
  ont retirés : il peut en annoncer plus qu'il n'en manque dans ce qui flotte.
- La table met en exception quatre pointillés (`┈┉┊┋`) pour le test de pixels, parce que
  font8x8 décale leurs tirets. Les paires sont justes et testées par ailleurs.
- Quelques trous de tests sans risque à l'usage :
  - l'effacement d'un message vide dans la barre d'état ;
  - le refus d'un texte étranger sur calque verrouillé pendant un collage ;
  - un balayage de la bande à 125 % et 150 % d'échelle d'écran ;
  - le survol dans le test « rien ne bouge ».
- Le test de la lecture pendant l'animation lit des libellés du panneau Animation, que le lot B
  réécrit : à relancer après sa fusion.
- `layout.rs` porte maintenant la bande (environ 110 lignes) ; la sortir dans un `strip.rs`
  réduirait les conflits avec `lot5-sites` et le lot B.
- Quatorze fichiers de tests passent par l'aide `live_button`, parce qu'Apply et Cancel sont
  toujours présents. Deux d'entre eux (`colors.rs`, `files.rs`) seront aussi touchés par le
  lot B : petit conflit possible.

**À regarder à l'œil par Mickaël :**
- Les quatre icônes de la bande, grisées sans sélection, puis actives.
- Un dessin copié dans le Bloc-notes, collé par Ctrl+V, retourné par Shift+H, posé par Entrée.
- Le même collage dans Edge, depuis une autre page.
- La bande sur deux lignes dans une fenêtre étroite, sur une seule en plein écran.
- Ctrl+Z après un quart de tour : les cases et le rectangle reviennent.
