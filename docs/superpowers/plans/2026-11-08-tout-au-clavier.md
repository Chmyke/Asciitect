# Tout au clavier : plan d'implémentation

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Every shortcut can be changed (two keys per action, saved), the F1 window shows them all
at once Piskel-style, and a drawing can be made without the mouse (cell cursor, Enter to press,
C to pick a glyph by typing it, digits for colours, keys for frames, layers, grid, masks).

**Architecture:** `shortcuts.rs` becomes a module: a `Binding` enum (key, digit position, typed
character), an action table with stable ids, groups, icons and two slots, a frame resolver that
applies the precedence rule, and an overrides list stored in the preferences file. The app's
`keyboard()` uses the resolver; a new `key_cursor` module drives the session's pointer API from
the keyboard; a glyph bubble, a shortcut editor and a rebuilt help window sit on the same table.

**Tech Stack:** Rust 2024, egui/eframe 0.36, egui_kittest, Node bench driving headless Edge.

**Spec:** `docs/superpowers/specs/2026-11-08-tout-au-clavier-design.md` (read it first; section
numbers below refer to it). Board: `docs/maquettes/raccourcis/sheet.png`, `editor.png`.

## Global Constraints

- Every visible text goes through an `asciitect_text` key, in `en` and `fr`, in the right domain,
  with no duplicate of an existing phrase; non-displayed literals end with `// text-ok`
  (checked by `crates/asciitect_app/tests/raw_text.rs`).
- No long dash in any visible text (`scripts/check-dashes.ps1`).
- Nothing moves on hover, capture, filter or state change ("rien ne bouge"): use
  `widgets::steady_button`, `steady_label`, `steady_modal`, `fixed_region`; add cases to
  `tests/ui/steady.rs`.
- Smallest window 880 × 560 (`MIN_WINDOW`); no French text cut where English is not
  (`tests/ui/french.rs`).
- Menu rule (`CLAUDE.md`): the glyph bubble and the glyph window open, move, choose and close by
  keyboard only, with a test.
- No new dependency. Preferences: lines added only; an old file reads as before.
- Never run cargo from Git Bash; use PowerShell with `scripts/toolchain.ps1`. Before any cargo or
  `verify.ps1` run, check no other heavy build is running on the machine and wait if one is.
- `colors.rs` and `glyphs.rs` are also touched by chantier 13 (brush sets): update from `main`
  before touching them; until chantier 13 lands, "left set" in the spec means `session.brush`.
- Never send Ctrl+C/X/V from the Edge bench (it writes to the real clipboard).
- Single verification command: `verify.ps1` (PowerShell, see `CLAUDE.md` memory for the cmd
  wrapper). Every task ends with its own tests green; the last task runs `verify.ps1`.

## Review Focus

1. Typing with the Text tool while digits, `,` `.` `<` `>` `?` are bound: none of them may fire;
   the characters go to the canvas. Test in Task 3.
2. AZERTY: key with `physical_key = Num1` typing `&` gives glyph colour 1; the key typing `-`
   at position 6 gives colour 6 and does not zoom out; keypad `-` still zooms out. Test in Task 3.
3. Cursor-left rebound to J: J moves the cursor, nudges a selection with the Select tool and
   moves the text caret; Shift+J is reported taken in the editor. Tests in Tasks 1 and 3.
4. Palette shorter than the digit pressed (palette of 4 colours, key 9): nothing changes, no
   panic. Test in Task 4.
5. Preferences with a shortcut line that would duplicate a key already held, an unknown id, or a
   garbled binding: the line is ignored and the action keeps its default; a file without any
   shortcut line gives the defaults. Test in Task 2.

---

### Task 1: Table of actions, bindings with three kinds, two slots

**Files:**
- Delete: `crates/asciitect_app/src/shortcuts.rs`
- Create: `crates/asciitect_app/src/shortcuts/mod.rs` (Keyboard, resolve, belongs_to_page,
  re-exports), `shortcuts/binding.rs` (Binding, describe, text form), `shortcuts/action.rs`
  (Action, ALL, id, group, icon, label, defaults, tool mapping), `shortcuts/table.rs` (live slots,
  assign, take, reset, holder, overrides), `shortcuts/tests.rs`
- Modify: `crates/asciitect_text/src/keys/shortcuts.rs`, `en/shortcuts.rs`, `fr/shortcuts.rs`
- Modify every caller of `Binding { key, command, shift }`, `Action::binding()`,
  `Keyboard::binding()`, `rebind`, `reset_bindings` (compiler-led; includes
  `tests/ui/commands.rs`, `tests/ui/web_shortcuts.rs`, `tests/ui/brush_tip.rs`)

**Interfaces (Produces):**
```rust
pub enum Binding {
    Key { key: egui::Key, command: bool, shift: bool }, // letters, named keys, any Ctrl combo
    Digit { digit: u8, shift: bool },                    // top row by position, or keypad
    Char(char),                                          // a typed sign, any modifiers
}
pub enum Group { Tools, GlyphColor, DrawWithKeys, Selection, Animation, FileEdit, View }
impl Action {
    pub const ALL: [Action; N];               // order = window and editor order (spec §5)
    pub fn id(self) -> &'static str;          // stable, kebab-case, e.g. "glyph-color-3" // text-ok
    pub fn of_id(id: &str) -> Option<Action>;
    pub fn group(self) -> Group;
    pub fn icon(self) -> Option<crate::icons::Icon>;
    pub fn label(self) -> String;
    pub const fn default_keys(self) -> [Option<Binding>; 2];
    pub fn keys(self) -> [Option<Binding>; 2];               // live table
    pub fn derives_shift(self) -> bool;       // CursorLeft/Right/Up/Down and PressRelease
}
pub struct Taken { pub action: Action, pub slot: usize, pub derived: bool }
pub fn holder(binding: Binding) -> Option<Taken>;            // derived Shift variants count
pub fn assign(action: Action, slot: usize, binding: Option<Binding>) -> Result<(), Taken>;
pub fn take(action: Action, slot: usize, binding: Binding);  // "Use it here": clears the holder
pub fn reset(action: Action);
pub fn reset_bindings();
pub fn is_default(action: Action) -> bool;
```
New actions (ids in brackets), defaults from spec §5: `PickGlyph` [pick-glyph] C;
`GlyphWindow` [glyph-window] Shift+C; `GlyphColor1..9` [glyph-color-N] `Digit{N,false}`;
`BackgroundColor1..9` [background-color-N] `Digit{N,true}`; `NoBackground` [no-background]
`Digit{0,true}`; `PreviousColor` [previous-color] `Char('<')`; `NextColor` [next-color]
`Char('>')`; `WriteGlyph`/`WriteColor`/`WriteBackground` F2/F3/F4; `CursorLeft/Right/Up/Down`
arrows; `PressRelease` Enter; `PreviousFrame`/`NextFrame` `Char(',')`/`Char('.')`;
`FirstFrame`/`LastFrame` Home/End; `PlayPause` Shift+Space; `NewFrame` N; `NewLayer` Shift+N;
`OnionSkin` Shift+O; `LayerAbove`/`LayerBelow` PageUp/PageDown; `ToggleGrid` Ctrl+G;
`CustomizeShortcuts` none. Second keys: Redo `Ctrl+Shift+Z`, Help `Char('?')`, ZoomIn
`Char('+')`, ZoomOut keypad minus (`Key::Minus` is shared by both minus keys in egui: store
ZoomOut as `[Key Minus, None]` and rely on Task 3's position rule so that AZERTY's top-row 6
resolves to a digit first), Settings `Ctrl+Comma`. Brackets become `Char('[')`/`Char(']')`.

- [ ] **Step 1: Write the failing tests** in `shortcuts/tests.rs`:
  - `every_action_has_a_unique_id_and_reads_back`: for all `a`, `Action::of_id(a.id()) == Some(a)`; ids unique.
  - `no_two_default_keys_collide`: every default binding, plus the Shift variant of every
    `derives_shift` action's `Key` binding, appears once.
  - `assign_refuses_a_held_key_and_names_its_holder`: `assign(Fill, 0, G)` →
    `Err(Taken{action: Fill, slot: 0, derived: false})` when assigning G to `ToggleGrid`.
  - `take_moves_the_key_and_leaves_the_holder_without_it`: after `take(ToggleGrid, 0, G)`,
    `Fill.keys() == [None, None]`, `ToggleGrid.keys()[0] == Some(G)`.
  - `a_derived_shift_key_is_taken`: after `assign(CursorRight, 0, Key D)`,
    `holder(Key{D, shift: true}) == Some(Taken{action: CursorRight, slot: 0, derived: true})`.
  - `reset_gives_one_action_back_its_defaults` and `reset_bindings_gives_all_back`.
  - `redo_has_two_keys`: `Redo.default_keys() == [Ctrl+Y, Ctrl+Shift+Z]`.
- [ ] **Step 2: Run** `cargo test -p asciitect_app --lib shortcuts` → FAIL (does not compile).
- [ ] **Step 3: Implement** the module split and the interfaces above. The live table stays a
  `thread_local!` `Cell<[[Option<Binding>; 2]; N]>` (same reasons as today). `Keyboard` keeps
  `offers`, `actions`, gains `keys(self, action) -> [Option<Binding>; 2]` (None/None for New in a
  page) and `describe(self, binding) -> String` (Digit: "1", Shift+digit: "Shift+1"; Char: the
  character; named keys through new `ShortcutText` key names with French forms: Maj, Espace,
  Entrée, Échap, Début, Fin, Page préc., Page suiv., Suppr). `tip` uses the first present key.
  Add every new action's label key in `en` and `fr`.
- [ ] **Step 4: Run** `cargo test -p asciitect_app --lib shortcuts` and
  `cargo test -p asciitect_app --test ui commands web_shortcuts brush_tip` → PASS.
- [ ] **Step 5: Commit** `feat(shortcuts): two keys per action, ids, groups, digit and character bindings`.

### Task 2: Saving changed shortcuts in the preferences

**Files:**
- Modify: `crates/asciitect_app/src/shortcuts/binding.rs` (text form),
  `shortcuts/table.rs` (overrides), `crates/asciitect_app/src/preferences.rs`,
  `crates/asciitect_app/src/app/settings.rs`
- Test: `preferences.rs` tests module, `shortcuts/tests.rs`

**Interfaces:**
- Consumes: Task 1 table.
- Produces:
```rust
impl Binding { pub fn to_text(self) -> String; pub fn from_text(s: &str) -> Option<Binding>; }
// forms: "ctrl+shift+s", "f2", "pageup", "digit:3", "shift+digit:3", "char:#"  // text-ok
pub struct Overrides(pub Vec<(Action, [Option<Binding>; 2])>);
pub fn overrides() -> Overrides;            // actions whose keys differ from defaults
pub fn apply(overrides: &Overrides);        // reset_bindings(), then each line in order,
                                            // skipping a line whose key is already held
// Preferences gains `pub shortcuts: Overrides`; line: "shortcut <id> <slot0>|<slot1>",
// an empty slot written "-".                                                  // text-ok
```
- [ ] **Step 1: Failing tests:**
  - `binding_text_round_trips` for one of each kind, Ctrl+Shift, keypad and `char:|`.
  - `shortcut_lines_round_trip`: prefs with `ToggleGrid → [Key F9, None]` and
    `Redo → [None, Ctrl+Shift+Z]`; `from_text(to_text())` equal.
  - `bad_shortcut_lines_are_ignored`: lines `shortcut nope f9|-`, `shortcut redo ??|-`, and a line
    giving `fill` the key of `pencil` (B): after `apply`, Fill keeps G, Pencil keeps B.
  - `a_file_without_shortcuts_gives_the_defaults`.
- [ ] **Step 2: Run** `cargo test -p asciitect_app --lib preferences shortcuts` → FAIL.
- [ ] **Step 3: Implement.** `remembering` calls `shortcuts::apply(&prefs.shortcuts)`;
  `current_preferences` fills `shortcuts: shortcuts::overrides()`, so the existing `Keeper` writes
  them (desktop and page alike).
- [ ] **Step 4: Run** the same → PASS.
- [ ] **Step 5: Commit** `feat(preferences): remember changed shortcuts`.

### Task 3: Key dispatch with the precedence rule, context uses follow the table

**Files:**
- Modify: `crates/asciitect_app/src/shortcuts/mod.rs` (resolver),
  `crates/asciitect_app/src/app/keyboard.rs`, `crates/asciitect_app/src/web_keys.rs`
- Test: `shortcuts/tests.rs`, `crates/asciitect_app/tests/ui/commands.rs`, new
  `tests/ui/layouts.rs` (AZERTY and QWERTY simulation; add `mod layouts;` to `tests/ui/main.rs`)

**Interfaces:**
- Produces:
```rust
pub struct Hit { pub action: Action, pub shifted: bool, pub event: usize }
impl Keyboard {
    /// One frame's events → the actions they run, in order. Rule (spec §4.1): a pressed key
    /// resolves first as `Binding::Key` (Alt never), then, if its `physical_key` is Num0..Num9
    /// and Ctrl is up, as `Binding::Digit`; a derived Shift hit sets `shifted`. Each press that
    /// resolved without Ctrl swallows one `Event::Text` of the frame (the character it typed).
    /// Remaining `Event::Text` characters resolve as `Binding::Char`.
    pub fn hits(self, events: &[egui::Event]) -> Vec<Hit>;
}
```
- [ ] **Step 1: Failing tests:**
  - unit `shift_3_is_background_3_not_grid`: events `Key{Num3, shift, physical Num3}` + `Text("#")`
    → one hit `BackgroundColor3`.
  - unit `azerty_ampersand_is_glyph_color_1`: `Key{key: None-mapped, physical Num1}` + `Text("&")`
    (build the key event with whatever `key` egui gives for `&`; physical `Num1`) → `GlyphColor1`.
  - unit `azerty_six_is_color_6_not_zoom_out`: `Key{Minus, physical Num6}` + `Text("-")` →
    `GlyphColor6`; `Key{Minus, physical None}` (keypad) → `ZoomOut`.
  - unit `a_bound_sign_alone_resolves_by_its_character`: `Key{Comma, shift}` + `Text("<")` →
    `PreviousColor`; `Key{Comma}` + `Text(",")` → `PreviousFrame` (by character).
  - unit `ctrl_comma_is_settings`: `Key{Comma, command}` → `Settings`.
  - UI `typing_text_fires_no_shortcut`: Text tool with a caret, type `1<,.?b` → those six cells
    hold the glyphs of `1<,.?b`; palette selection, frame and tool unchanged.
  - UI `rebound_cursor_left_moves_selection_and_caret`: rebind `CursorLeft` to J; Select tool with
    a selection, J → selection moved one cell left; Text tool with caret, J → caret left.
- [ ] **Step 2: Run** `cargo test -p asciitect_app --lib shortcuts` and
  `cargo test -p asciitect_app --test ui commands layouts` → FAIL.
- [ ] **Step 3: Implement** `hits`; rewrite `App::keyboard` on it, keeping today's guards
  (modal, text field focus, focused widget owns Enter/Space/arrows, Escape taken, Escape cancels a
  gesture). Text tool typing keeps Enter, Backspace, Home, End, Escape fixed; the four cursor
  actions move the caret, nudge the selection (Select tool, `shifted` → 8 cells) or move the key
  cursor (Task 5 hook: call `self.key_cursor_step(dx, dy, shifted)`, a no-op stub here);
  `PressRelease` commits a floating selection when there is one, else calls
  `self.key_press(shifted)` (stub). Remove `typed_action`/`typed_key_presses` (superseded).
  `belongs_to_page` uses the same table (a `Char` binding never takes a key from the browser).
- [ ] **Step 4: Run** the same → PASS; plus `cargo test -p asciitect_app --test ui` (whole UI suite).
- [ ] **Step 5: Commit** `feat(keyboard): one press runs one action, by key, then digit position, then character`.

### Task 4: The new actions do their work

**Files:**
- Modify: `crates/asciitect_app/src/app.rs` (`perform`, `edit`),
  `crates/asciitect_app/src/animation/transport.rs` (make `go_to` `pub(crate)`, extract
  `pub(crate) fn toggle_play(editor: &mut Editor, panel: &mut AnimationPanel, now: f64)` and
  `pub(crate) fn toggle_onion(panel: &mut AnimationPanel)` from the inline button code and call
  them from the buttons), `crates/asciitect_app/src/colors.rs` (`pub fn open_glyph_window(&mut self)`
  that opens, never toggles)
- Test: new `tests/ui/key_actions.rs` (+ `mod key_actions;`)

**Interfaces:**
- Consumes: Task 1 actions; session APIs `set_brush_color(Well, ColorId)`, `clear_background()`,
  `brush_entry(Well)`, `toggle_channel(Channel)`, `set_frame`, `set_layer`, `insert_frame(false)`,
  `insert_layer()`, `set_select_shape`, `set_rect_shape`, `set_text_shape`.
- Behaviour: `GlyphColorN`/`BackgroundColorN` → `set_brush_color(well, ColorId(N - 1))` when
  `N - 1 < palette.len()`; `PreviousColor`/`NextColor` step the glyph well's `ColorId` by ∓1 within
  the palette, no wrap; `Write*` → `toggle_channel`; frames: `go_to`, stopping at the ends;
  `LayerAbove`/`LayerBelow` → `set_layer(layer ± 1)` (higher index is above); `NewFrame` →
  `transport::add_frame`; `NewLayer` → stop playback, `insert_layer()`; `ToggleGrid` →
  `panels.surface.grid ^= true`; `GlyphWindow` → `open_glyph_window()`; `CustomizeShortcuts` →
  `Dialog::shortcuts()` (Task 7; a placeholder variant here is fine if Task 7 adds it).
  **Variant cycling** (spec §5): when `action` is `Select`, `Rect` or `Text` and the current tool
  is that tool, choose the next shape of `SelectShape::ALL` / `[Plain, Box]` / `TextShape::ALL`
  in a loop instead of the action's own shape. `Lasso`, `Wand`, `BoxTool`, `BigLetters`,
  `BigPixels` keep choosing their own shape.
- [ ] **Step 1: Failing tests** (each presses the default key, never calls `perform`):
  `digit_2_sets_glyph_color_2`, `shift_2_sets_background_2`, `shift_0_clears_background`,
  `digit_9_with_a_four_color_palette_changes_nothing`, `angle_brackets_step_the_color_without_wrapping`,
  `f2_f3_f4_toggle_the_writes_but_never_the_last`, `comma_and_period_step_frames_and_stop_at_the_ends`,
  `home_end_first_last_frame`, `shift_space_plays_then_pauses`, `n_adds_a_frame`,
  `shift_n_adds_a_layer_above`, `shift_o_toggles_onion`, `page_up_down_change_the_current_layer`,
  `ctrl_g_toggles_the_grid`, `shift_c_opens_the_glyph_window`, `ctrl_shift_z_redoes`,
  `question_mark_opens_the_shortcuts`, `m_cycles_select_lasso_wand`, `q_keeps_lasso`,
  `t_cycles_text_big_letters_big_pixels`.
- [ ] **Step 2: Run** `cargo test -p asciitect_app --test ui key_actions` → FAIL.
- [ ] **Step 3: Implement** as above.
- [ ] **Step 4: Run** the same, plus `--test ui animation commands` → PASS.
- [ ] **Step 5: Commit** `feat(keyboard): keys for colours, writes, frames, layers, grid, variants`.

### Task 5: Drawing with the cell cursor

**Files:**
- Create: `crates/asciitect_app/src/key_cursor.rs`
- Modify: `crates/asciitect_app/src/editor.rs` (or wherever `Editor` is defined: add
  `pub key_cursor: KeyCursor`), `app/keyboard.rs` (replace the Task 3 stubs), `canvas.rs`
  (outline, hover, mouse takes over), `view.rs`
- Test: `key_cursor.rs` unit tests, new `tests/ui/key_drawing.rs` (+ `mod key_drawing;`)

**Interfaces:**
```rust
pub struct KeyCursor { pub at: Option<(i32, i32)>, pub pressed: Option<asciitect_core::Button> }
impl KeyCursor {
    /// First step: start at `hover` if Some, else `center`; later steps move by (dx, dy)
    /// (× 8 when `far`), clamped to 0..cols, 0..rows.
    pub fn step(&mut self, hover: Option<(i32, i32)>, center: (i32, i32), dx: i32, dy: i32, far: bool, cols: u32, rows: u32);
    /// Enter (Left) or Shift+Enter (Right) at the cursor. One-shot tools (Fill, Picker, Select
    /// with the Wand shape) and Text press and release at once; others toggle a held press.
    pub fn press(&mut self, session: &mut Session, button: Button);
    /// Ends a held press (a real mouse press calls this first).
    pub fn release(&mut self, session: &mut Session);
    pub fn hide(&mut self);   // mouse moved over the drawing
}
// view.rs
pub fn reveal(view: &mut View, area: Rect, image_px: Vec2, ppp: f32, cell: Rect);
```
Behaviour: while `at` is Some, `editor.hover` is that cell, so the existing previews show there;
the outline is drawn in `theme::BLUE` over the hover outline; each step while pressed calls
`session.pointer_drag(x, y)`; Escape during a held press uses `cancel_pointer_gesture()` and
clears `pressed`; the view `reveal`s the cell after each step; a pointer move on the canvas calls
`hide()`.
- [ ] **Step 1: Failing tests:**
  - unit `first_step_starts_at_the_mouse_else_the_center`, `steps_clamp_to_the_drawing`,
    `shift_steps_eight_cells`.
  - UI `enter_arrows_enter_draws_a_rectangle`: Rectangle tool, arrows to (2,2), Enter, Right ×3,
    Down ×2, Enter → the rectangle's border cells hold the brush glyph.
  - UI `fill_acts_on_the_first_enter`, `shift_enter_uses_the_right_button`
    (`gesture_button()` is `Some(Right)` between the two presses for Pencil),
    `escape_cancels_a_held_press`, `a_mouse_press_releases_the_key_press`,
    `enter_with_text_places_the_caret_then_typing_writes`,
    `the_view_follows_the_cursor` (zoom in, step past the visible edge → the cell is inside
    `canvas_area`).
- [ ] **Step 2: Run** `cargo test -p asciitect_app --lib key_cursor` and `--test ui key_drawing` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same, plus `--test ui steady` → PASS.
- [ ] **Step 5: Commit** `feat(canvas): draw with the keyboard through a cell cursor`.

### Task 6: Picking a glyph by typing (C), glyph window by keyboard

**Files:**
- Create: `crates/asciitect_app/src/glyph_bubble.rs`
- Modify: `crates/asciitect_app/src/colors.rs` (record `pub brush_rect: Option<Rect>` of the brush
  block each frame), `glyph_window.rs` (highlight, arrows, Enter), `app/keyboard.rs` (an open
  bubble takes the frame's key and text events first), `app.rs` (`PickGlyph` opens it),
  `escape_is_taken` (bubble open counts), text keys (new domain entries in an existing glyph
  domain: "Type a glyph", "No glyph for “{c}” in this font.")
- Test: `tests/ui/glyph_bubble.rs` (+ `mod glyph_bubble;`), `tests/ui/steady.rs`

**Interfaces:**
```rust
pub struct GlyphBubble { open: bool, highlight: Option<GlyphId>, missing: Option<char> }
impl GlyphBubble {
    pub fn open(&mut self, current: Option<GlyphId>);
    pub fn is_open(&self) -> bool;
    /// Handles one frame's events while open; returns the glyph chosen, if any.
    pub fn keys(&mut self, events: &[egui::Event], font: &Font, columns: usize) -> Option<GlyphId>;
    pub fn show(&mut self, ctx: &egui::Context, anchor: Rect, font: &Font, sheet: &mut GlyphSheet);
}
```
Behaviour (spec §6): anchored above `brush_rect`; grid of the font's glyphs in id order,
`columns` fixed (16); a typed character with `font.by_char(c)` → `use_glyph(Some(id))` and close;
without a glyph → `missing = Some(c)`, message shown in a reserved line; arrows move the highlight
(clamped), Enter chooses it, Escape closes. Glyph window: same arrows, Enter, Escape on its sheet.
- [ ] **Step 1: Failing tests:** `c_then_hash_picks_the_hash_glyph`,
  `c_then_a_missing_character_says_so_and_stays_open`, `c_arrows_enter_picks_the_highlighted_glyph`,
  `c_escape_changes_nothing`, `the_bubble_moves_nothing` (steady),
  `the_glyph_window_works_by_keyboard_only` (Shift+C, arrows, Enter → brush glyph changed, window
  closed or kept per its current rule; Escape closes).
- [ ] **Step 2: Run** `cargo test -p asciitect_app --test ui glyph_bubble steady` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same → PASS.
- [ ] **Step 5: Commit** `feat(glyphs): pick a glyph by typing it after C`.

### Task 7: The shortcut editor

**Files:**
- Create: `crates/asciitect_app/src/shortcut_editor.rs`
- Modify: `crates/asciitect_app/src/dialogs.rs` (`Dialog::Shortcuts(ShortcutEditor)`,
  `pub fn shortcuts() -> Dialog`, Settings gains a "Customize shortcuts…" button next to Help),
  `app.rs` (answer handling), text keys (domain `ShortcutText`)
- Test: `tests/ui/shortcut_editor.rs` (+ `mod shortcut_editor;`), `steady.rs`, `french.rs`
  (add the editor screen, with a conflict line open)

**Interfaces:**
```rust
pub enum Filter { All, Changed, NoKey }
pub struct ShortcutEditor {
    query: String, filter: Filter,
    capture: Option<(Action, usize)>,
    conflict: Option<(Action, usize, Binding, Taken)>,
    confirm_reset: bool, refusal: Option<Refusal>, fresh: bool,
}
pub enum Refusal { Alt, Tab, Browser }
/// Pure capture rule (spec §4.1): None while only modifiers are down; Esc → Cancel;
/// Backspace → Clear; otherwise the binding, or a refusal.
pub enum Captured { Wait, Cancel, Clear, Got(Binding), Refused(Refusal) }
pub fn capture(events: &[egui::Event], keys: Keyboard) -> Captured;
impl ShortcutEditor { pub fn show(&mut self, ui: &mut Ui, keys: Keyboard) -> Option<Answer>; }
```
Layout and copy from spec §8 and `editor.png`: fixed-size modal; search (focus on open, same
match as `shortcut_matches`); chips with counts in reserved width; grouped list in a
`fixed_region` scroll; columns icon, action, Key, Other key, ↺ (always present, disabled when
`is_default`); amber dot after a changed name; "No key" in amber; conflict line under the row
with "Use it here" (→ `take`) and "Cancel"; footer hint, "Reset all" with inline confirmation,
"Done". Every change takes effect at once (the preferences pick it up through Task 2).
In a page, `Keyboard::BROWSER` hides New and Save as and refuses the browser-kept keys (list in
spec §4.4, added to `Keyboard`).
- [ ] **Step 1: Failing tests:** unit `capture_waits_for_a_key_after_a_modifier`,
  `capture_refuses_alt_tab_and_browser_keys`, `capture_records_digits_by_position_and_signs_by_character`;
  UI `clicking_a_key_then_pressing_one_changes_it`, `escape_cancels_backspace_clears`,
  `a_taken_key_offers_use_it_here_and_cancel`, `use_it_here_leaves_the_holder_without_the_key`,
  `filters_count_changed_and_no_key`, `reset_one_and_reset_all`,
  `search_finds_by_name_and_by_key`, `in_a_page_new_and_save_as_are_absent`,
  `the_editor_moves_nothing` (steady: hover, capture, conflict line), French fit screen.
- [ ] **Step 2: Run** `cargo test -p asciitect_app --lib shortcut_editor` and
  `--test ui shortcut_editor steady french` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same → PASS.
- [ ] **Step 5: Commit** `feat(shortcuts): an editor to change, clear and reset every key`.

### Task 8: The shortcuts window in four columns

**Files:**
- Modify: `crates/asciitect_app/src/dialogs.rs` (`fn help` rebuilt; `Dialog::Help { query,
  fresh, credits: bool }`; credits and version move behind the "Credits" button), text keys
- Test: `tests/ui/help_search.rs` (adapt), new `tests/ui/shortcut_sheet.rs`
  (+ `mod shortcut_sheet;`), `steady.rs`, `french.rs`

Layout from spec §9 and `sheet.png`: title, "Every key can be changed.", search field in the
title row, "Customize…" (→ `Dialog::shortcuts()`), "Credits", ✕; four columns filled by `Group`
in the board's order (Tools | Glyph and color + Draw with keys | Selection + Animation | File and
edit + View + Mouse); each row: `icons::paint` of `action.icon()` (16 pt), key caps of the live
keys, label; sibling pairs on one line as on the board (1…9, Shift+1…9, `<` `>`, F2 F3 F4,
`,` `.`, Home End, PgUp PgDn, `[` `]`, `=` `-`); an action without key shows a lone "-"; the
line "Same key again: next variant" under Tools. Search dims non-matching rows (no row moves or
disappears). Fit rule: shorter word, then pairs, then window font down to 11 pt minimum, never a
scroll.
- [ ] **Step 1: Failing tests:** `the_sheet_shows_every_offered_action_once`,
  `the_sheet_fits_at_the_smallest_window_without_scrolling` (English and French: every row's rect
  inside the window, no ScrollArea), `the_sheet_shows_the_live_keys` (rebind Pencil to Y → "Y"
  in its row), `search_dims_without_moving` (steady), `credits_button_shows_the_credits`,
  `customize_opens_the_editor`; adapt `help_search.rs` to dimming.
- [ ] **Step 2: Run** `cargo test -p asciitect_app --test ui shortcut_sheet help_search steady french` → FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the same → PASS.
- [ ] **Step 5: Commit** `feat(help): the shortcuts window shows every key at once, with tool icons`.

### Task 9: In the page, the bench, the scenario without mouse, the version

**Files:**
- Modify: `packaging/web-bench/bench.mjs` (one scenario), `changelog.json`, `CHANGELOG.md` (by
  `node scripts/changelog.mjs write`), `Cargo.toml` (version: next number after the newest
  `changelog.json` entry), `docs/superpowers/plans/2026-11-08-tout-au-clavier.md` (State section),
  `CLAUDE.md` (chantier 15: done, link to the State section)
- Test: new `tests/ui/no_mouse.rs` (+ `mod no_mouse;`)

- [ ] **Step 1: Write** `a_drawing_made_without_the_mouse`: keys only (no pointer event at all):
  U; C then `#`; `2`; Shift+3; arrows to (1,1); Enter; Right ×4; Down ×2; Enter; N. Assert:
  two frames, current frame 1; on frame 0 the border cells of the rectangle (1,1)–(5,3) hold
  glyph `#`, glyph colour `ColorId(1)`, background `ColorId(2)`; its inside cells are unchanged.
- [ ] **Step 2: Add the bench scenario** `'a changed shortcut survives a reload'`: open the editor
  with the keyboard (F1, then Tab to "Customize…", Enter, per the bench's focus convention),
  change Pencil to Y, close, reload, press Y, read that the Pencil tool button is selected
  (existing bench helpers). No Ctrl+C/X/V.
- [ ] **Step 3: Run** `cargo test -p asciitect_app --test ui no_mouse` → PASS; then, after
  checking no other build runs, `verify.ps1` through the cmd wrapper → last line `PASS`, bench
  green.
- [ ] **Step 4: Changelog** entry (`en`, `fr`, relaxed tone, no long dash): the keyboard does
  everything now (cell cursor, C to pick a glyph, keys for colours and frames); shortcuts can be
  changed, with two keys each; the shortcuts window shows everything at once.
  `node scripts/changelog.mjs write`; bump `Cargo.toml`; `verify.ps1` again → PASS.
- [ ] **Step 5: Write the State section** (verdict, calls made, list "à regarder à l'œil": the
  sheet and editor at 880 × 560 in both languages, C bubble, drawing a rectangle with Enter on
  AZERTY, a changed key after restart, the page) and update `CLAUDE.md`; commit
  `feat: everything by keyboard (0.1.x)`.

## État

**Fait le 2026-11-08**, version 0.1.22 (renumérotée : la 0.1.21 publiée porte les GIF des koïs), branche `tout-au-clavier` (main fusionné deux fois : menu d'aide, puis mode dessin). Verdict : `verify.ps1` PASS (tous les tests, clippy, contrôles du projet, banc Edge « ALL CHECKS PASSED » ; Linux non lancé, c'est `-Linux` sur le Pi). Premier passage : seul le nouveau scénario du banc échouait (il rechargeait avant l'écriture des réglages, une seconde après le changement) ; corrigé en attendant l'écriture.

Ce qui existe : table de raccourcis à deux touches par action (trois sortes de liaison), enregistrée dans les préférences ; curseur de case aux flèches, Entrée appuie et relâche ; bulle de glyphe sur C ; touches de couleurs, d'images et de calques ; éditeur de raccourcis (touche prise : prévenir et proposer) ; feuille F1 à quatre colonnes avec page Souris ; test `no_mouse` (un dessin sans aucun événement de souris) et scénario du banc `a changed shortcut survives a reload`.

### Décisions prises seul (choix, raison, comment annuler)

- Défauts de ZoomOut `[Moins, aucune]` : la règle des chiffres par position garde le 6 de l'AZERTY comme couleur, et le moins du pavé envoie déjà Moins. Coût si faux : un défaut à ajouter.
- `CustomizeShortcuts` reste une branche vide jusqu'à la tâche 7, qui l'ouvre. Coût : aucun.
- LoopPlayback prend Maj+P (Maj+Espace va à Lecture) : un test exige une touche sur chaque bouton, et P seul est l'outil de référence. Coût : un défaut à changer.
- Les boutons Image précédente et suivante s'arrêtent aux bouts (grisés), comme les touches : une action, un comportement. Coût : Mickaël perd le bouclage sur les boutons, à rétablir en ne limitant que les touches.
- Main fusionné avant la tâche 6 (colors.rs et glyphs.rs avaient bougé). Coût : aucun.
- Les A1 de Mickaël sur main l'emportent sur mes choix de spec : ColorToGlyph Maj+C, ColorToBackground Maj+B, ScreenPicker Ctrl+I, ToggleGrid Maj+G (Ctrl+G dans la spec), ReferencePanel Maj+I ; l'outil Ligne a disparu. Coût : des défauts à remettre.
- GlyphWindow vaut Maj+K (Maj+T est à Transparence, aucune mnémonique libre) ; la bulle C reste le chemin principal. Coût : un défaut.
- Lecture reste Maj+Espace et images `,` `.` (spec validée) plutôt que Espace et Ctrl+flèches de main : Espace seul sert aussi au déplacement. Coût : des défauts à changer.
- La boucle de U suit l'ordre du bouton des formes : Rectangle, Ellipse, Boîte (main a fait de l'Ellipse une variante de ce bouton). Coût : une boucle à changer.
- Un conflit dérivé garde « Use it here », mais la ligne nomme chaque touche reprise et à qui. Coût : refuser les conflits dérivés.
- Flèches haut et bas de l'éditeur déplacent le focus entre les lignes (même colonne) : sans cela, environ 120 arrêts de Tab. Coût : un peu de code en moins.
- Après la fusion 2, F1 ouvre le menu d'aide de main et `?` ouvre directement la feuille ; la feuille perd son bouton Crédits (ils sont dans À propos). Coût : un défaut et un bouton.
- La feuille cache les entrées du menu d'aide sans touche (quatre lignes sans touche débordaient la feuille sans défilement à 880 x 560) ; elles reviennent dès qu'elles ont une touche. Coût : retirer le filtre et réduire la feuille.
- Fusion 2 sans revue de tâche propre : la revue finale couvre la fusion. Coût : un défaut de fusion trouvé plus tard.
- Les gestes de souris (canevas, calque, timeline, clic droit) ont leur page « Souris » derrière un bouton de la ligne de titre, et restent cherchables. Coût : un bouton à retirer.
- La ligne de conflit s'ouvre sous la ligne et pousse les suivantes (geste de l'utilisateur, pas un survol), comme sur la planche validée. Coût : une place réservée à ajouter.
- La grille de la bulle suit l'ordre de la planche de la police du document, pas l'ordre des identifiants. Coût : l'ordre de la grille.
- Pendant la saisie de l'outil Texte, une touche imprimable réaffectée à un déplacement de curseur écrit son caractère ; seules les touches sans texte déplacent le curseur de texte. Coût : qui met ses déplacements sur des lettres ne les a pas pour déplacer le texte.
- Les commits des sous-agents portent la ligne Co-Authored-By de leur propre modèle. Coût : le libellé.

### Petits défauts connus, à ne pas oublier

- Les infobulles n'affichent que la première touche présente d'une action.
- Une touche de blanc (tabulation, U+00A0) liée comme caractère peut encore être rognée au rechargement.
- Le décompte des touches « avalées » compte aussi les touches sans texte (flèches, Entrée) : un caractère tapé dans la même image qu'une flèche peut se perdre ; de même une flèche dans l'image d'un caractère ne déplace pas le curseur de texte.
- Sur une page sans événement Text, une touche imprimable liée à un déplacement de curseur déplace le curseur de texte pendant la frappe.
- Le curseur de case n'est pas recadré après un redimensionnement ou son annulation ; la vue le suit avec l'image précédente, donc un défilement peut manquer d'une image en répétition de touche.
- Un contour bleu reste pendant que les flèches déplacent le curseur de texte.
- Entrée sans curseur le pose et appuie aussitôt (nécessaire au Texte) ; Maj+Entrée rend Rectangle et Ellipse carrés.
- Maj+0 (sans fond) arrête la lecture, pas Maj+1 à 9 ; Page haut et bas peuvent tomber sur une ligne de groupe.
- Maj+Espace (lecture) se tait si un focus de Tab traîne.
- Aucun test que la ligne focalisée de l'éditeur défile dans la vue ; la longue phrase de conflit française peut passer sur deux lignes (pas de test d'une ligne) ; la ligne « G is used by Fill. » ne dit pas que Fill perd G (comme la planche validée).
- La page Souris n'a ni recherche propre ni cas steady ou french.
- Les réglages (dont les touches changées) s'écrivent une seconde après le dernier changement ; sur la page, une fermeture dans cette seconde peut perdre la touche (le banc attend l'écriture avant de recharger).
- Commentaire de `next_variant` trop long et qui cite encore la boîte parmi les choix propres.

### À regarder à l'œil

- La feuille F1 et l'éditeur à 880 x 560, en anglais et en français : rien coupé, rien qui bouge au survol.
- La bulle de C : la grille, la touche sans caractère, le caractère absent de la police.
- Un rectangle dessiné avec Entrée sur un clavier AZERTY (chiffres de la rangée du haut, Maj+chiffre pour les fonds).
- Une touche changée dans l'éditeur, puis le logiciel relancé : elle est toujours là.
- La page web : le même changement de touche, puis un rechargement (le banc le vérifie par l'image, pas à l'œil).
