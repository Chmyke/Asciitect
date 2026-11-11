# One brush set per mouse button: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** each mouse button carries its own brush set (glyph, glyph color, background); the
right-click tool becomes "same tool" by default.

**Architecture:** the core `Session` holds two `BrushSet`s indexed by the existing `Button` enum
and an active set; every brush method takes the side explicitly, painting reads the side of the
gesture's button (left when there is no gesture). The right-click tool becomes
`RightTool::{Same, Tool(Tool)}`, resolved at the press. The app's brush block is redrawn as two
Photoshop-style two-square icons (piste A1).

**Tech Stack:** Rust workspace (`asciitect_core`, `asciitect_app` on egui/eframe, `egui_kittest`
UI tests), `asciitect_text` key tables (en, fr).

**Spec:** `docs/superpowers/specs/2026-11-08-deux-jeux-de-pinceau-design.md` (French). Mockup:
`docs/maquettes/bloc-pinceau/planche.png` (piste A1).

## Global Constraints

- Branch `deux-jeux-de-pinceau` from `main` (in a worktree); merge into `main` at the end and
  verify there.
- Never run cargo from Git Bash: PowerShell with `scripts/toolchain.ps1`. Before any cargo or
  `verify.ps1` run, check no other heavy build is running and wait if one is.
- Single verification command: from the PowerShell tool,
  `cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File <worktree>\verify.ps1 > %TEMP%\asciitect-verify.txt 2>&1"`,
  then read the end of the file: last line `PASS` (about 6 min).
- Every displayed string goes through an `asciitect_text` key, with en and fr text in the same
  task; non-displayed strings carry `text-ok` (checked by `tests/raw_text.rs`).
- No long dash in any visible text (`scripts/check-dashes.ps1`).
- Nothing moves on hover (`tests/ui/steady.rs`); English is the length gauge, no text cut, in
  English and French, at the smallest window (880 wide).
- The color column stays 144 points wide (8 blocks of 18).
- File format unchanged; both sets live in the session only, never in the file nor in the
  preferences.
- No new dependency.
- Code and comments in English, docs in French.

## Review Focus

1. A right gesture started with "same tool" while the current tool is Select, Text, Reference or
   Move layer: nothing happens on the canvas, no gesture is left half open (test in Task 2).
2. Switching tool in the middle of a right drag: the gesture keeps the tool and the set it
   started with (test in Task 2).
3. An undo that removes a palette color used only by the right set: the right set turns it into
   a free color of the same look, like the left one does today (test in Task 1).
4. Font change or glyph deletion while the right set holds that glyph: the right set's glyph is
   validated like the left one (test in Task 1).
5. Old preferences file with `right-tool eraser` then a save then a reload: the person who has
   since chosen the eraser again keeps it (test in Task 2).

---

### Task 1: Two brush sets in the core

**Files:**
- Create: `crates/asciitect_core/src/session/brush_set.rs`
- Modify: `crates/asciitect_core/src/session.rs` (field `brush`, `free_fg`, `free_bg`, `pick`,
  `brush_rule`, `brush_changes`, `painted_preview_with`, `stroke_brush` and the fill path),
  `session/colors.rs`, `session/glyphs.rs`, `session/fonts.rs` (`validate_brush_glyph`),
  `session/conversion.rs` (`brush_colors`, `forget_removed_colors`), `session/gradient.rs`,
  `session/big_text.rs`, `session/selection.rs`, `lib.rs` (exports)
- Modify (mechanical, left side everywhere, behavior unchanged): every app and test call site
  of `session.brush`, `brush_rgb`, `brush_entry`, `set_brush_color`, `set_free_color`,
  `clear_background`, `swap_brush_colors`, `reset_brush_colors`, `set_brush_glyph`
- Test: `crates/asciitect_core/tests/brush_sets.rs`

**Interfaces:**
- Produces, in `asciitect_core`:
  - `pub struct BrushSet { pub brush: Brush, free_fg: Option<Rgb>, free_bg: Option<Rgb> }`
    (free colors private: written colors lose to a pending free color, as today)
  - `Session::brush(&self, side: Button) -> Brush`
  - `Session::brush_mut(&mut self, side: Button) -> &mut Brush`
  - `Session::active_set(&self) -> Button`, `Session::set_active_set(&mut self, side: Button)`
  - side-first versions of the existing methods, same names:
    `brush_rgb(side, well)`, `brush_entry(side, well)`, `set_brush_color(side, well, id) -> bool`,
    `set_free_color(side, well, rgb)`, `clear_background(side)`, `swap_brush_colors(side)`
    (glyph color and background inside one set), `reset_brush_colors(side)`,
    `set_brush_glyph(side, glyph)`
  - `Session::swap_sets(&mut self)`: exchanges the two whole sets, free colors included; the
    active set stays the same side
  - `Button` gains `#[derive(Hash)]` if needed and a `pub fn index(self) -> usize` (0 left, 1 right)

- [ ] **Step 1: Write the failing tests** in `crates/asciitect_core/tests/brush_sets.rs`, on the
  `session()` fixture of `tests/right_button.rs` (copy it), with the right-click tool set to
  `Tool::Pencil` for now (Task 2 changes the default):
  - `a_new_session_has_an_empty_right_set`: `brush(Right).glyph == None`,
    `brush(Right).bg == None`, `brush_rgb(Right, Glyph) == Some(white)`; `active_set() == Left`.
  - `the_right_button_paints_the_right_set`: right set `{glyph: LETTER, fg: 2, bg: Some(3)}`;
    right drag (1,0)→(3,0) with the pencil; cells 1..=3 hold `LETTER` fg 2 bg 3; left set unchanged.
  - `every_painting_tool_takes_the_set_of_its_button`: for Line, Rect, Ellipse, Fill, Gradient,
    one right gesture writes the right glyph, one left gesture the left glyph.
  - `the_mirror_turns_the_glyph_of_the_right_set`: with a vertical mirror axis and a right set
    glyph that has a mirrored partner, the reflected cell holds the partner.
  - `the_picker_fills_the_set_of_its_button`: right press with the picker on a cell fills the
    right set (glyph, fg, bg) and forgets the right set's free colors only.
  - `free_colors_belong_to_their_set`: `set_free_color(Right, Glyph, rgb)`; a left stroke adds
    nothing to the palette; a right stroke adds `rgb`.
  - `swap_sets_exchanges_whole_sets`: sets and free colors exchanged, `active_set` unchanged.
  - `reset_right_set_empties_its_glyph`: `reset_brush_colors(Right)` gives no glyph, white, no
    background; `reset_brush_colors(Left)` keeps the left glyph (today's behavior).
  - `an_undo_that_removes_a_color_of_the_right_set_keeps_its_look` (Review Focus 3).
  - `a_font_change_validates_the_glyph_of_both_sets` (Review Focus 4).
  - `typing_and_big_letters_use_the_left_set`: Text tool typing writes the left fg.

- [ ] **Step 2: Run** `cargo test -p asciitect_core --test brush_sets` → fails to compile
  (`brush`, `BrushSet` missing).

- [ ] **Step 3: Implement** `BrushSet` in `session/brush_set.rs`; `Session` holds
  `sets: [BrushSet; 2]` and `active_set: Button`. Painting reads
  `fn painting_side(&self) -> Button` (the drag's button, else `Left`): `brush_rule`,
  `brush_changes`, `resolve_brush`, `pick` and the gradient go through it. Hover previews without a
  gesture read the left set. `validate_brush_glyph` and `forget_removed_colors` loop over both
  sets (`BrushColors` becomes per side). Text, big letters, keyboard fills and conversion read
  `Left`. Then migrate every call site in core tests and in `asciitect_app` (src and tests) to
  the side-first API with `Button::Left`; the app's palette, picker and glyph sheet keep their
  current behavior for now.

- [ ] **Step 4: Run** `cargo test -p asciitect_core` and `cargo test -p asciitect_app` → all PASS
  (existing tests unchanged in meaning).

- [ ] **Step 5: Commit** `feat(core): one brush set per mouse button`.

### Task 2: The right-click tool defaults to "same tool"

**Files:**
- Modify: `crates/asciitect_core/src/session.rs` (`Button` docs, `ToolSettings.right_tool`,
  `EraseRefusal.right_tool`, `pointer_down_by`, `right_tool`, `set_right_tool`, `tip_tool`,
  `shape_tool`, `adopt_tool_settings`), `crates/asciitect_app/src/preferences.rs`,
  `src/tools.rs` (badge, right-click on a tool button, tooltips), `src/key_cursor.rs`,
  `src/bars.rs`, `src/app/settings.rs`, `crates/asciitect_text` (tool tooltips, en and fr)
- Test: `crates/asciitect_core/tests/right_button.rs`, `crates/asciitect_core/tests/brush_sets.rs`,
  `crates/asciitect_app/tests/ui/right_click.rs`, `tests/ui/preferences.rs`

**Interfaces:**
- Consumes: Task 1's sets (a right gesture already paints the right set).
- Produces:
  - `pub enum RightTool { Same, Tool(Tool) }`, `Default` = `Same`
  - `Session::right_tool(&self) -> RightTool`
  - `Session::set_right_tool(&mut self, right: RightTool) -> bool` (false, nothing changed, for
    `Tool(Select | Text | Reference | MoveLayer)`)
  - `Session::right_click_tool(&self) -> Option<Tool>`: `Same` gives the current tool unless it is
    Select, Text, Reference or Move layer (then `None`); `Tool(t)` gives `t`
  - `ToolSettings.right_tool: RightTool`
  - preferences: key `right-click`, values `same` or a tool file name; the old key `right-tool`
    is read only: `eraser` becomes `Same`, any other valid tool stays; only `right-click` is
    written

- [ ] **Step 1: Write the failing tests.**
  - Core, `brush_sets.rs`: `same_tool_is_the_default` (`right_tool() == RightTool::Same`);
    `a_right_drag_with_same_tool_uses_the_current_tool_and_the_right_set` (current tool Line,
    right drag paints a line of the right glyph);
    `same_tool_does_nothing_with_select_text_reference_or_move_layer` (for each: right press,
    move, release; document unchanged, `gesture_button() == None`) (Review Focus 1);
    `a_tool_change_mid_right_drag_keeps_the_gesture_tool_and_set` (Review Focus 2);
    `a_chosen_right_tool_paints_with_the_right_set` (`Tool(Rect)`, current tool Pencil).
  - Core, `right_button.rs`: the fixture sets `RightTool::Tool(Tool::Eraser)` where a test is
    about the eraser; other tests keep passing (a right drag with the empty right set and the
    pencil empties cells like the eraser).
  - `tip_tool` and `shape_tool` with `Same` resolve the current tool.
  - Preferences: `right-click same` reads `Same`; `right-click fill` reads `Tool(Fill)`;
    `right-tool eraser` reads `Same`; `right-tool fill` reads `Tool(Fill)`; writing gives a
    `right-click` line and no `right-tool` line; `right-tool eraser` then `set Tool(Eraser)`,
    write, read back gives `Tool(Eraser)` (Review Focus 5).
  - UI, `right_click.rs`: `a_right_click_on_a_tool_button_sets_then_clears_the_badge` (badge
    accesskit node present after one right-click on Eraser, absent after the second, and
    `right_tool()` back to `Same`); `no_badge_with_same_tool`; the tooltip of a tool button in
    `Same` says it gives the tool to the right button, and on the badged one that a right-click
    gives back the same tool.

- [ ] **Step 2: Run** `cargo test -p asciitect_core` and
  `cargo test -p asciitect_app --test ui right_click preferences` → new tests FAIL.

- [ ] **Step 3: Implement.** `pointer_down_by(Right, …)` resolves `right_click_tool()` and returns
  at once on `None`. `key_cursor::press` and `bars::reminders` use `right_click_tool()`. In
  `tools.rs` a right-click on a button: if `right_tool() == Tool(this)` set `Same`, else
  `Tool(this)`; the badge is drawn only for `Tool(t)`. Tooltip texts (en, fr) for the two cases.

- [ ] **Step 4: Run** the same commands → PASS; then `cargo test -p asciitect_app` → PASS.

- [ ] **Step 5: Commit** `feat: the right-click tool is the same tool unless one is chosen`.

### Task 3: Keys, active set and glyph editor

**Files:**
- Modify: `crates/asciitect_app/src/shortcuts/action.rs` (new action), `src/app.rs` (actions
  that touch the brush), `src/glyph_editor.rs`, `src/colors.rs` (`screen_pick` target),
  `crates/asciitect_text` (shortcut names and "what" lines, en and fr)
- Test: `crates/asciitect_app/src/shortcuts/tests.rs`, `tests/ui/key_actions.rs`,
  `tests/ui/glyph_bubble.rs`, `src/glyph_editor.rs` tests

**Interfaces:**
- Consumes: `swap_sets`, `active_set`, side-first brush API (Task 1).
- Produces: `Action::SwapSets` (file name `swap-sets`, default `[plain(Key::X), None]`,
  icon `Icon::Swap`); `Action::SwapColors` keeps its file name `swap-colors`, now defaults to
  `[None, None]` and acts on the active set.

- [ ] **Step 1: Write the failing tests.**
  - `swap_sets_is_on_x_and_swap_colors_has_no_default_key`, and the default table has no conflict.
  - `x_swaps_the_two_sets` (UI: press X, left and right sets exchanged).
  - `color_keys_no_background_reset_and_glyph_key_act_on_the_active_set`: with
    `set_active_set(Right)`, a glyph color key, a background color key, No background (Shift+0),
    Reset colors and the glyph bubble (C then a character) change the right set only. **(builder
    choice recorded in the plan: keyboard brush actions follow the active set)**
  - `the_screen_picker_fills_the_active_set`.
  - `the_glyph_editor_edits_the_glyph_of_the_active_set` (right set holds `A`, left `#`, active
    Right: the editor shows `A`).

- [ ] **Step 2: Run** `cargo test -p asciitect_app` → new tests FAIL.

- [ ] **Step 3: Implement**: the app's brush actions pass `session.active_set()`; the glyph editor
  reads `brush(active_set()).glyph`; new texts in `asciitect_text` (en, fr): name of `SwapSets`
  ("Swap left and right sets" / « Échanger les jeux gauche et droit », shorter if the sheet
  cuts it), new "what" line of `SwapColors` saying it acts on the active set.

- [ ] **Step 4: Run** `cargo test -p asciitect_app` → PASS.

- [ ] **Step 5: Commit** `feat(keys): X swaps the brush sets; brush keys follow the active set`.

### Task 4: The brush block, palette and glyph sheet (piste A1)

**Files:**
- Modify: `crates/asciitect_app/src/colors.rs` (`brush_block`, `glyph_button`, `color_squares`,
  `palette`, `swatch`, `choose`, the reading), `src/glyphs.rs` (sheet clicks and markers),
  `src/glyph_window.rs` (target set), `src/icons.rs` if a mouse glyph is needed,
  `crates/asciitect_text` (accesskit names and tooltips, en and fr)
- Test: `crates/asciitect_app/tests/ui/brush_sets.rs` (create), `tests/ui/colors.rs`,
  `tests/ui/glyph_window.rs`, `tests/ui/main.rs` (register the module)

**Interfaces:**
- Consumes: Tasks 1 to 3.
- Produces: `ColorPanel.active: Well` stays (the channel of the active square); the set of the
  active square is `session.active_set()`.

Layout (from the spec, section 3.3, and the mockup): two icons side by side in the 144-point
column, left set on the left, each a back square (background) and a front square that is the
cell preview (glyph in its color on its background, real cell proportions through
`colors::brush_cell`, square only with Square cells). The active square has a blue ring on the
left set, amber on the right set. Swap (inside the set) and reset at the icon corners; the
sets swap button ⇄ between the icons; No background reachable for each set. Exact sizes and
places are the builder's, as long as everything fits the column untouched by hover.

- [ ] **Step 1: Write the failing tests** in `tests/ui/brush_sets.rs`:
  - `clicking_a_square_makes_it_active` (each of the four squares: `active_set()` and
    `panel.active` follow).
  - `clicking_the_active_front_square_or_double_clicking_opens_the_glyph_window_for_its_set`;
    a glyph then clicked in that window lands in that set.
  - `palette_left_click_fills_the_left_set_and_right_click_the_right_set_on_the_active_channel`
    (active Background: right-click sets the right background).
  - `palette_markers_follow_the_active_set`.
  - `glyph_sheet_left_click_fills_left_and_right_click_fills_right`, `No glyph` likewise.
  - `the_right_glyph_has_its_own_marker_on_the_sheet` (accesskit or painter check, the builder's
    choice of probe).
  - `the_picker_and_hex_follow_the_active_set`.
  - `every_element_of_the_block_names_its_button` (accesskit labels of the eight controls contain
    the left or right wording, en and fr).
  - `the_block_fits_the_column_at_the_smallest_window` (880 wide, en and fr: every control rect
    inside the column rect, no text clipped).
  - Update `tests/ui/colors.rs` where it asserted that a right-click on the palette sets the
    background.

- [ ] **Step 2: Run** `cargo test -p asciitect_app --test ui brush_sets colors glyph_window` → FAIL.

- [ ] **Step 3: Implement** the block, the palette's left/right routing (`response.clicked()` →
  `Left`, `secondary_clicked()` → `Right`, both on `panel.active`), the glyph sheet and window
  routing, the amber marker, texts in en and fr.

- [ ] **Step 4: Run** `cargo test -p asciitect_app` → PASS; add the block to `tests/ui/steady.rs`
  (hover over each square and button, nothing moves) and to `tests/ui/french.rs` → PASS.

- [ ] **Step 5: Commit** `feat(app): two brush sets in the color column`.

### Task 5: Web check, changelog, version, merge

**Files:**
- Modify: `changelog.json`, `CHANGELOG.md` (generated), `Cargo.toml` (version), `CLAUDE.md`
  (chantier 13 marked done with the commit), this plan (section « État » at the end)

- [ ] **Step 1:** In the web build, check that the browser's context menu stays blocked on the
  color column and on the glyph sheet (find how the canvas already blocks it; extend it to the
  whole app surface if it is per area) and that a right drag paints the right set. Record the
  result in « État ».
- [ ] **Step 2:** Next version number after `main`'s (0.1.21 today: 0.1.22 unless another lot
  took it); `changelog.json` entry, en and fr, one relaxed sentence each, no long dash (e.g.
  "Your right mouse button now carries its own glyph and colors, like a second brush in your
  other hand."); `node scripts/changelog.mjs write`.
- [ ] **Step 3:** `verify.ps1` on the branch → `PASS`.
- [ ] **Step 4:** Merge `main` into the branch, then the branch into `main`; `verify.ps1` on
  `main` → `PASS`. Do not push (Mickaël pushes).
- [ ] **Step 5:** Write « État » in this plan: what was done, choices made alone (choice, reason,
  how to undo), list to look at by eye (the block at his window size and at 880, both icons in
  dark theme, a right drag with each painting tool). Commit `docs: brush sets done, verified`.
