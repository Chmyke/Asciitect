# Timeline Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the text-button timeline with an icon timeline à la Aseprite (fixed-size icon bar, layer column with eye/lock, narrow frame grid with a dot per cel, highlights, double-click rename, right-click menus, drag and drop) and ship lot 9 b with it (frame groups, fps, adjustable onion skin, 1 000 frames).

**Architecture:** The core `Session` gains group operations on frames and a per-index layer update, each one undo step built from the existing single-frame edits inside `one_step`. The app's `animation` module splits into a transport bar (`animation/transport.rs`), a grid (`animation/grid.rs`) and small pure parts (frame selection, fps text, cel marks) that are unit-tested; `AnimationPanel` keeps the transient state. The grid paints only what is visible and keeps one scroll offset shared by the header row, the layer column and the cels.

**Tech Stack:** Rust, eframe/egui 0.36.2, egui_kittest (UI tests), `verify.ps1`.

**Spec:** `docs/superpowers/specs/2026-10-17-timeline-ergonomie-design.md` (French). Mockup: `docs/maquettes/timeline/timeline-proposition.png`.

## Global Constraints

- One verification command: `verify.ps1`. Run it from **PowerShell** only (`cmd /c "powershell -NoProfile -ExecutionPolicy Bypass -File <worktree>\verify.ps1 > %TEMP%\asciitect-verify.txt 2>&1"`, then read the end of the file for `PASS`). Never run cargo from Git Bash (its `link.exe` shadows MSVC); in PowerShell, dot-source `scripts/toolchain.ps1` before any `cargo` command.
- Work only in the worktree `C:\Users\micka\Desktop\Asciitect\.claude\worktrees\timeline-ergonomie` (branch `timeline-ergonomie`): another agent commits in the main checkout.
- Code and comments in English; docs in French. Comment density and idiom of the surrounding code (doc comments that say why).
- No new dependency. No change to the project file format. Preferences gain two keys only: `onion-before`, `onion-after`.
- « Rien ne bouge »: nothing moves on hover, toggle, state change; every new widget whose text, presence or size varies keeps its place (`widgets::steady_*`, fixed sizes). Wanted moves only: adding/deleting a frame shifts the columns after it, adding/deleting a layer shifts the rows, moving swaps.
- Smallest window `layout::MIN_WINDOW` = 880 × 560; usual test size `USUAL_SIZE` = 1240 × 820. The bar never wraps at 880.
- Accessible names (English, used by tests and `film.rs`): `Play`/`Pause` (one button), `First frame`, `Previous frame`, `Next frame`, `Last frame`, `Loop playback`, `Onion skin`, `Onion skin settings`, `Add frame`, `Duplicate frame`, `Delete frame`, `Move frame left`, `Move frame right`, `Add layer`, `Delete layer`, `Move layer up`, `Move layer down`; frame header `Frame {n}`; cel `Layer {l}, frame {n}`; eye `Layer {l} visible`; lock `Layer {l} locked`; a layer's name cell is the layer's name. `{n}`, `{l}` are 1-based indices.
- Onion span: `before` and `after` in `0..=5`, default 1 and 1; tint alphas by distance 1..=5: `[88, 72, 56, 40, 24]`; blue before `[88, 166, 255]`, orange after `[255, 180, 84]`; nearest wins, at equal distance after wins (as today).
- fps text: `1000 / ms`, at most 3 significant digits, no useless zeros; below 0.01 → `< 0.01 fps`.

## Review Focus

1. Undo or redo right after a group action (duplicate 3 frames, then Ctrl+Z): the selection must fall back to the single current frame, never point past the last frame. → test in Task 4 (`undo_after_a_group_action_leaves_a_single_valid_frame`).
2. A drop released outside the grid (over the canvas): nothing moves and nothing is drawn. → test in Task 6 (`a_drop_outside_the_grid_changes_nothing`).
3. Name field open, then another layer's eye or an undo changes the layers: the field closes without renaming another layer. → test in Task 4 (`the_name_field_never_renames_another_layer`).
4. A huge duration typed (4 000 000 000 ms): header cut, fps `< 0.01 fps`, nothing widens. → test in Task 7 (`a_huge_duration_moves_nothing`).
5. A drawing with a single frame: delete and both moves are greyed, first/last/prev/next do nothing harmful. → test in Task 5 (`one_frame_greys_what_cannot_be_done`).

---

### Task 1: Core — group actions on frames, layer flags by index

**Files:**
- Modify: `crates/asciitect_core/src/session/animation.rs`
- Test: `crates/asciitect_core/tests/animation.rs`

**Interfaces:**
- Produces (all on `Session`, each one undo step, each ends cel edits like the single versions, ranges are `std::ops::RangeInclusive<usize>` of frame indices):
  - `pub fn set_frames_duration(&mut self, frames: RangeInclusive<usize>, ms: u32)` — no-op when `ms == 0`, the range is out of bounds, or every frame already has `ms`; joins an open `begin_duration_edit` run like today. `set_frame_duration(ms)` becomes `set_frames_duration(self.frame..=self.frame, ms)`.
  - `pub fn duplicate_frames(&mut self, frames: RangeInclusive<usize>)` — copies inserted right after `frames.end()`, in order; current frame = first copy.
  - `pub fn delete_frames(&mut self, frames: RangeInclusive<usize>)` — no-op if out of bounds or the range covers every frame; current = `start.min(len_after - 1)`.
  - `pub fn move_frames(&mut self, frames: RangeInclusive<usize>, to: usize)` — moves the block so its first frame lands at index `to` (`to <= len - block_len`); no-op if out of bounds or `to == start`; the current frame keeps its offset inside the block if it was in it.
  - `pub fn update_layer_at(&mut self, index: usize, value: Layer)` — like `update_layer`, on `index`, without changing the current layer. `update_layer(value)` delegates with `self.layer`.

- [ ] **Step 1: Write the failing tests** in `crates/asciitect_core/tests/animation.rs`, with a helper `marked(frames: usize) -> Session` (a 3 × 2 document whose frame `f` holds glyph 1 at cell `(f % 3, f / 3)`, built on `Document` with `add_frame(100)` and `cel_mut`, so each frame is recognizable) and `order(s: &Session) -> Vec<usize>` (for each frame, the index of the cell that holds the glyph):

```rust
#[test]
fn a_group_of_frames_takes_one_duration_in_one_undo_step() {
    let mut s = marked(4);
    s.set_frames_duration(1..=2, 250);
    let ms: Vec<u32> = s.doc().frames().iter().map(|f| f.duration_ms).collect();
    assert_eq!(ms, [100, 250, 250, 100]);
    s.undo();
    assert!(s.doc().frames().iter().all(|f| f.duration_ms == 100));
    s.begin_duration_edit();
    s.set_frames_duration(0..=3, 120);
    s.set_frames_duration(0..=3, 130);
    s.finish_duration_edit();
    s.undo();
    assert!(s.doc().frames().iter().all(|f| f.duration_ms == 100), "one step for the run");
}

#[test]
fn duplicating_a_group_inserts_the_copies_after_it() {
    let mut s = marked(4);
    let before = s.doc().clone();
    s.duplicate_frames(1..=2);
    assert_eq!(order(&s), [0, 1, 2, 1, 2, 3]);
    assert_eq!(s.frame(), 3);
    s.undo();
    assert_eq!(s.doc(), &before);
}

#[test]
fn deleting_a_group_keeps_at_least_one_frame() {
    let mut s = marked(4);
    let before = s.doc().clone();
    s.delete_frames(0..=3);
    assert_eq!(s.doc(), &before, "every frame: refused");
    s.set_frame(2);
    s.delete_frames(1..=2);
    assert_eq!(order(&s), [0, 3]);
    assert_eq!(s.frame(), 1);
    s.undo();
    assert_eq!(s.doc(), &before);
}

#[test]
fn moving_a_group_keeps_its_order_and_the_current_frame_in_it() {
    let mut s = marked(5);
    let before = s.doc().clone();
    s.set_frame(2);
    s.move_frames(1..=2, 3);
    assert_eq!(order(&s), [0, 3, 4, 1, 2]);
    assert_eq!(s.frame(), 4);
    s.undo();
    assert_eq!(s.doc(), &before);
    s.move_frames(1..=2, 4);
    assert_eq!(s.doc(), &before, "a block that would not fit: refused");
}

#[test]
fn group_edits_keep_tags_valid_and_undo_restores_them() {
    // `tagged` already exists: three frames, a tag on from..=to.
    for edit in 0..3 {
        let mut s = tagged(1, 2);
        let before = s.doc().clone();
        match edit {
            0 => s.duplicate_frames(0..=1),
            1 => s.delete_frames(0..=1),
            _ => s.move_frames(1..=2, 0),
        }
        assert!(s.doc().validate().is_ok(), "edit {edit}");
        s.undo();
        assert_eq!(s.doc(), &before, "edit {edit}");
    }
}

#[test]
fn a_layer_changes_its_flags_without_becoming_current() {
    let mut s = session();
    s.insert_layer();
    let mut bottom = s.doc().layers()[0].clone();
    bottom.visible = false;
    s.update_layer_at(0, bottom);
    assert_eq!(s.layer(), 1);
    assert!(!s.doc().layers()[0].visible);
    s.undo();
    assert!(s.doc().layers()[0].visible);
}
```

- [ ] **Step 2: Run them to see them fail**

Run (PowerShell, worktree root): `. .\scripts\toolchain.ps1; cargo test -p asciitect_core --test animation`
Expected: compile errors, the new methods do not exist.

- [ ] **Step 3: Implement** in `session/animation.rs`. Extract from today's bodies three private helpers that commit one edit with the tag rules already written: `fn insert_frame_at(&mut self, index: usize, value: Frame, cels: Vec<Grid>)`, `fn remove_frame_at(&mut self, index: usize)`, `fn move_frame_from(&mut self, from: usize, to: usize)`. `insert_frame`, `delete_frame`, `move_frame` keep their behaviour through them. The group methods wrap the helpers in `self.one_step(|s| …)`: duplicate inserts copies at `end + 1 + i`; delete removes `start` `len` times; move calls `move_frame_from` once per frame of the block (left: from `start` upward; right: from `end` downward). `set_frames_duration` records one `TimelineEdit::Duration` per changed frame, inside the open durations run or one `one_step`.

- [ ] **Step 4: Run the tests**

Run: `. .\scripts\toolchain.ps1; cargo test -p asciitect_core`
Expected: PASS, the old tests included.

- [ ] **Step 5: Commit** — `feat(core): frames act as a group, layer flags change by index`

---

### Task 2: Icons of the timeline

**Files:**
- Modify: `crates/asciitect_app/src/icons.rs`

**Interfaces:**
- Produces: new `Icon` variants `FirstFrame, PreviousFrame, Play, Pause, NextFrame, LastFrame, Loop, Onion, Chevron, Clock, AddFrame, DuplicateFrame, Trash, MoveFrameLeft, MoveFrameRight, AddLayer, MoveLayerUp, MoveLayerDown, Eye, EyeClosed, Lock, Unlock`, all listed in `Icon::ALL`; `pub fn button_sized(ui: &mut Ui, icon: Icon, size: f32, name: &str, tip: &str, selected: bool, enabled: bool) -> Response` (square `size`; `button` calls it with `32.0`); `paint` unchanged in signature.

- [ ] **Step 1: Write the failing test** — extend the existing test module:

```rust
#[test]
fn a_sized_button_takes_exactly_its_size() {
    let ctx = egui::Context::default();
    let mut rect = Rect::NOTHING;
    let output = ctx.run_ui(egui::RawInput::default(), |ui| {
        rect = button_sized(ui, Icon::Eye, 24.0, "Eye", "Eye", false, true).rect;
    });
    output.drop_without_applying_deltas();
    assert_eq!(rect.size(), vec2(24.0, 24.0));
}
```

`every_icon_draws_something` covers the new variants once they are in `ALL`.

- [ ] **Step 2: Run** `. .\scripts\toolchain.ps1; cargo test -p asciitect_app --lib icons` — Expected: FAIL (no `button_sized`, no variants).
- [ ] **Step 3: Implement** the drawings after the mockup `docs/maquettes/timeline/timeline.html` (same coordinates, ±10 points around the center, 1.5 strokes; `Play`, `FirstFrame`, `LastFrame` and the closed lock body filled). `Unlock` is the open shackle; its paleness is the caller's colour.
- [ ] **Step 4: Run** the same command — Expected: PASS.
- [ ] **Step 5: Commit** — `feat(app): icons for the timeline`

---

### Task 3: Adjustable onion skin

**Files:**
- Modify: `crates/asciitect_app/src/animation/onion.rs`, `crates/asciitect_app/src/animation.rs` (field), `crates/asciitect_app/src/canvas.rs` (`Surface`), `crates/asciitect_app/src/layout.rs:166`, `crates/asciitect_app/src/preferences.rs`, `crates/asciitect_app/src/app/settings.rs`
- Test: `crates/asciitect_app/tests/ui/onion.rs`, unit tests in `preferences.rs`

**Interfaces:**
- Produces: `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct OnionSpan { pub before: u8, pub after: u8 }` with `Default` = 1/1 and `pub const MAX: u8 = 5`, re-exported from `animation`; `onion_image(doc, frame, step, span: OnionSpan)` and `onion_region(doc, frame, rect, step, span: OnionSpan)`; `AnimationPanel.onion_span: OnionSpan` (kept by `for_new_document`); `Surface.onion: Option<OnionSpan>` (`None` = off) — the texture is rebuilt when the span changes; `Preferences { onion_before: u8, onion_after: u8, .. }` written as `onion-before N` / `onion-after N`, a missing or invalid value (not a number, above 5) keeps the default 1.

- [ ] **Step 1: Write the failing tests**

In `tests/ui/onion.rs` (5 frames in one row of 5 cells; frame `f` has a glyph at `x = f` only):
```rust
#[test]
fn the_span_shows_farther_frames_fainter_and_the_nearest_wins() {
    let doc = /* five frames, glyph at x = f in frame f */;
    let span = OnionSpan { before: 2, after: 2 };
    let ghost = onion_image(&doc, 2, 1, span).unwrap();
    let alpha = |x: usize| ghost.rgba[x * 4 + 3];
    assert_eq!([alpha(0), alpha(1), alpha(2), alpha(3), alpha(4)], [72, 88, 0, 88, 72]);
    let none = onion_image(&doc, 2, 1, OnionSpan { before: 0, after: 0 }).unwrap();
    assert!(none.rgba.iter().all(|&b| b == 0));
}
```
(1 pixel per cell font, so pixel `x` is cell `x`; the existing two tests pass `OnionSpan::default()`.)

In `preferences.rs` tests: `onion_spans_round_trip_and_old_files_give_one_and_one` — a `Preferences` with 2/3 written then read gives 2/3; reading text without the keys gives 1/1; `onion-before 9` and `onion-after x` give 1/1.

- [ ] **Step 2: Run** `. .\scripts\toolchain.ps1; cargo test -p asciitect_app --test ui onion; cargo test -p asciitect_app --lib preferences` — Expected: FAIL.
- [ ] **Step 3: Implement.** In `onion_region`, for `d` from the farthest distance down to 1: tint pixels of frame `frame - d` (blue) then `frame + d` (orange) where the neighbour shows a pixel the current frame does not, with alpha `[88, 72, 56, 40, 24][d - 1]`; neighbours outside the document are skipped. `layout.rs` sets `surface.onion = (animation.onion && !playing).then_some(animation.onion_span)`. Wire the two preference fields both ways in `settings.rs`.
- [ ] **Step 4: Run** the same commands plus `cargo test -p asciitect_app --test ui preferences` — Expected: PASS.
- [ ] **Step 5: Commit** — `feat(app): the onion skin shows up to five frames on each side`

---

### Task 4: The grid — layer column, frame headers, cels

Replaces the `ScrollArea` + `egui::Grid` part of `show_timeline` and the third row of text buttons (layer actions move to the column header). The first two rows stay until Task 5.

**Files:**
- Create: `crates/asciitect_app/src/animation/grid.rs` (drawing and input of the grid), `crates/asciitect_app/src/animation/selection.rs` (`FrameSelection`), `crates/asciitect_app/src/animation/marks.rs` (`CelMarks`)
- Modify: `crates/asciitect_app/src/animation.rs`
- Test: `crates/asciitect_app/tests/ui/animation.rs`, `tests/ui/steady.rs` (helpers that used removed widgets), unit tests in `selection.rs` and `marks.rs`, `tests/ui/film.rs:259` (`"Frame {number}\n"` → exact `"Frame {number}"`)

**Interfaces:**
- Consumes: Task 1 (`update_layer_at`), Task 2 (`icons::button_sized`, `icons::paint`, `Icon::{AddLayer, Trash, MoveLayerUp, MoveLayerDown, Eye, EyeClosed, Lock, Unlock}`).
- Produces:
  - `pub struct FrameSelection` with `pub fn single() -> Self`, `pub fn extend(&mut self, anchor_if_none: usize, to: usize, revision: u64)` (keeps an existing anchor; records `to` as focus and `revision`), `pub fn set(&mut self, frames: RangeInclusive<usize>, focus: usize, revision: u64)`, `pub fn frames(&self, current: usize, revision: u64, count: usize) -> RangeInclusive<usize>` — the stored range only while `current == focus`, `revision` matches and it fits in `count`; otherwise `current..=current`.
  - `pub struct CelMarks` with `pub fn drawn(&mut self, doc: &Document, layer: usize, frame: usize) -> bool` — true when the cel holds a non-empty `Cell`; cached by the cel's grid identity so a cel is scanned again only after it changed (the grids share their cells through `Arc` until written: compare the cells' pointer, `Grid::cells().as_ptr()`, plus the cel's index).
  - `AnimationPanel.selection: FrameSelection` (pub, tests read it through `frames(..)`).
  - `pub(crate) fn show(ui, editor, panel)` in `grid.rs`; column width fits `"9999"` (body) and `"99999"` (small) plus padding; one row height for all rows; names column width 240.

- [ ] **Step 1: Write the failing tests**

Unit (`selection.rs`): `a_shift_range_keeps_its_anchor` — from `single()`, `extend(3, 8, r)` then `extend(0, 6, r)` → `frames(6, r, 10) == 3..=6`; `frames(5, r, 10) == 5..=5` (the current frame moved elsewhere); `frames(6, r + 1, 10) == 6..=6` (the document changed); after `set(3..=8, 4, r)`, `frames(4, r, 5) == 4..=4` (the range no longer fits).
Unit (`marks.rs`): `a_cel_is_drawn_once_it_holds_a_cell` — empty doc → `false`; a cell with only a background → `true`; after clearing the cell → `false`.

UI (`tests/ui/animation.rs`):
```rust
#[test]
fn the_grid_marks_drawn_cels_and_names_each_one() {
    let mut w = window();
    click(&mut w, 1, 1);
    assert!(w.get_by_label("Layer 1, frame 1").accesskit_node().is_selected().unwrap_or(false));
    // the mark: the test reads it from the cel's description, "drawn" or "empty"
    assert_eq!(w.get_by_label("Layer 1, frame 1").accesskit_node().value().as_deref(), Some("drawn"));
    w.get_by_label("Add frame").click();
    w.run();
    assert_eq!(w.get_by_label("Layer 1, frame 2").accesskit_node().value().as_deref(), Some("empty"));
}

#[test]
fn a_double_click_renames_a_layer_in_place() { /* double-click "Layer 1" (two clicks, as common::click does on the canvas), Ctrl+A, type "Sky", Enter → name "Sky"; again with Esc → unchanged; a field emptied then Enter → unchanged */ }

#[test]
fn the_eye_and_the_lock_leave_the_current_layer_alone() { /* add layer (current = 1); click "Layer 1 visible" → layers[0].visible false, layer() == 1; click "Layer 1 locked" → layers[0].locked true; Delete layer is greyed when the current layer is locked */ }

#[test]
fn the_name_field_never_renames_another_layer() { /* Review Focus 3: add layer, double-click "Layer 2", click "Layer 1 visible", type "X", Enter → layers[0].name == "Layer 1"; double-click "Layer 2", Ctrl+Z → no layer named "X" */ }

#[test]
fn shift_click_selects_frames_in_a_row() { /* 10 frames; click "Frame 3"; shift-click "Frame 8" → selection.frames(..) == 2..=7, frame() == 7; shift-click "Frame 6" → 2..=5 */ }

#[test]
fn undo_after_a_group_action_leaves_a_single_valid_frame() { /* Review Focus 1: 6 frames, select 3..=5 (0-based 2..=4) by shift-click, session.duplicate_frames(2..=4) through the panel, then Ctrl+Z → frames().len() == 6, selection.frames(..) == frame()..=frame(), frame() < 6 */ }

#[test]
fn a_thousand_frames_build_only_the_visible_columns() {
    let mut doc = /* 24 × 14 doc, default font */;
    for _ in 1..1000 { doc.add_frame(100); }
    for l in 1..10 { doc.add_layer(&format!("Layer {}", l + 1)); }
    let mut app = App::new();
    app.editor = Editor::new(doc);
    let mut w = window_of(app);
    let headers = w.query_all(By::new().label_contains("Frame ")).filter(|n| n.accesskit_node().role() != Role::SpinButton).count();
    assert!(headers < 60, "{headers} headers built");
    w.get_by_label("Last frame").click(); // Task 5 brings the button: until then, set_frame(999) and run
    w.run();
    assert!(w.query_by_label("Frame 1000").is_some());
    assert!(w.query_by_label("Frame 1").is_none());
}
```
(The last test calls `session.set_frame(999)` until Task 5 adds the button; Task 5 switches it to the click.)

Update the tests that used removed widgets: `changing_visibility_during_rename_never_renames_a_different_layer`, `a_layer_takes_the_name_typed_for_it`, `drawing_while_a_layer_is_renamed_closes_the_name_field` (double-click instead of `Rename layer`, Enter instead of `Apply name`), `a_typed_duration_applies…` (`Frame 1` header, duration read from the document), `steady.rs::rename_layer`, `ten_layers_move_nothing` (`Layer 10, frame 2`), `a_long_layer_name_moves_nothing`, `a_cut_layer_name_shows_whole_on_hover`.

- [ ] **Step 2: Run** `. .\scripts\toolchain.ps1; cargo test -p asciitect_app --lib animation; cargo test -p asciitect_app --test ui animation` — Expected: FAIL.
- [ ] **Step 3: Implement.** Layout in `grid.rs`: header strip (names header with the four layer icons at 32, then the frame headers), then the names column and the cels side by side. One offset `panel.scroll: Vec2`: the cels area is a `ScrollArea::both()` shown with `show_viewport` inside `theme::scroll_in_lane` (bars in their lane), whose resulting offset is stored; the frame headers and the names column are drawn with the same offset, clipped, with no scroll of their own (wheel over them scrolls the cels area). Only the columns and rows that intersect the viewport, plus one on each side, get `ui.interact` + `widget_info` (`WidgetType::SelectableLabel`, cels with a value `"drawn"`/`"empty"`). Painting follows spec section 5 (tints from `theme`, blue 3-point bar on the current header, blue rounded frame on the current cel, lines). Clicks: header → `set_frame` and `selection = single()`; Shift+click header → `selection.extend(current, clicked, revision)` then `set_frame(clicked)`; cel → `set_layer` + `set_frame`; name → `set_layer`; double-click name → `panel.rename = Some(..)` with a `TextEdit` in the name's rect (`ui.put`), focus requested, Enter or focus lost validates, Esc cancels, an empty name is ignored; the field closes when the layer count, the current layer or the revision change (today's rule). Eye/lock → `update_layer_at(l, flipped)`. When `session.frame()` differs from the frame seen last time and the change did not come from a grid click, adjust `panel.scroll.x` so the column is in view.
- [ ] **Step 4: Run** `cargo test -p asciitect_app` — Expected: PASS (film tests are ignored; they build).
- [ ] **Step 5: Commit** — `feat(app): the timeline grid marks drawn cels and highlights the current frame and layer`

---

### Task 5: The transport bar

Replaces the two remaining rows of text buttons by one row of icons (spec 4.1), with the group actions of spec 6.3.

**Files:**
- Create: `crates/asciitect_app/src/animation/transport.rs`
- Modify: `crates/asciitect_app/src/animation.rs` (remove `LONGEST_FRAME_CELLS`, the rows, the `Timeline` title)
- Test: `crates/asciitect_app/tests/ui/animation.rs`, `tests/ui/steady.rs::duration_field`, unit tests in `transport.rs`, `tests/ui/film.rs` (`Previous frame`, `Onion skin`, `Play`/`Pause` keep their names)

**Interfaces:**
- Consumes: Task 1 group methods, Task 2 icons, Task 3 `OnionSpan`, Task 4 `FrameSelection`.
- Produces: `pub fn fps_text(ms: u32) -> String`; `pub(crate) fn show(ui, editor, panel)`; the onion popup (`egui::Popup` from the chevron's response) with two `widgets::steady_value` fields named `Onion frames before` and `Onion frames after`, range `0..=OnionSpan::MAX`.

- [ ] **Step 1: Write the failing tests**

Unit (`transport.rs`):
```rust
#[test]
fn fps_has_three_significant_digits_at_most() {
    let cases = [(100, "10 fps"), (80, "12.5 fps"), (30, "33.3 fps"), (3000, "0.333 fps"),
                 (1, "1000 fps"), (7, "143 fps"), (99_999, "0.01 fps"), (200_000, "< 0.01 fps")];
    for (ms, text) in cases { assert_eq!(fps_text(ms), text, "{ms} ms"); }
}
```
UI (`tests/ui/animation.rs`): `play_and_pause_share_one_button` (rect of `Play` == rect of `Pause` after the click); `first_and_last_frame_go_to_the_ends` (3 frames: `Last frame` → 2, `First frame` → 0, selection single); `a_new_duration_applies_to_every_selected_frame` (4 frames, shift-select frames 2–3, type 250 in the field → durations `[100, 250, 250, 100]`, one Ctrl+Z → all 100; the label `4 fps` shows); `group_actions_follow_the_selection` (6 frames, select frames 2–3, i.e. `1..=2`: `Duplicate frame` → 8 frames, selection `3..=4`, `frame() == 3`; `Move frame left` → block one place left, still selected; `Delete frame` → back to 6); `one_frame_greys_what_cannot_be_done` (Review Focus 5: one frame — `Delete frame`, `Move frame left`, `Move frame right` disabled in accesskit; `First frame`, `Last frame`, `Previous frame`, `Next frame` leave frame 0); `the_onion_settings_change_the_canvas_at_once` (open `Onion skin settings`, set `Onion frames before` to 2 → `panels.animation.onion_span.before == 2` with no other click); `timeline_is_usable_at_the_minimum_window_size` extended to every name of the bar (all inside 880 × 560, all with the same `top()`).

- [ ] **Step 2: Run** `cargo test -p asciitect_app --lib transport; cargo test -p asciitect_app --test ui animation` — Expected: FAIL.
- [ ] **Step 3: Implement** one non-wrapping row (`widgets::row`), icons at 32 via `icons::button_sized`, `ui.separator()` between groups, dim labels `Frames`, the clock painted (no interaction), the ms field as today (`steady` width of `"99999 ms"`, truncate beyond) and `widgets::steady_label(fps_text(ms), &["1000 fps", "0.0123 fps", "< 0.01 fps"])`. Every action stops playback (today's rule). Group actions use `panel.selection.frames(..)` and set the selection afterwards with `selection.set(new_range, new_current, session.revision())`. `fps_text`: `if fps < 0.01 { "< 0.01 fps" } else { decimals = max(0, 2 - floor(log10(fps))); format with that many decimals, strip trailing zeros and dot }`. Tooltips: the action's name; a greyed delete says `A drawing keeps at least one frame` or `Layer is locked`.
- [ ] **Step 4: Run** `cargo test -p asciitect_app` — Expected: PASS.
- [ ] **Step 5: Commit** — `feat(app): the timeline bar turns into fixed icons and acts on a group of frames`

---

### Task 6: Right-click menus and drag and drop

**Files:**
- Modify: `crates/asciitect_app/src/animation/grid.rs`
- Test: `crates/asciitect_app/tests/ui/animation.rs`

**Interfaces:**
- Consumes: Task 1 (`move_frames`, `move_layer`), Task 4 selection, Task 5 actions (reuse the same functions for the menu entries: put each action in one `fn` of `transport.rs`, `pub(super)`, called by the icon and by the menu).
- Produces: menu entries named like the icons (`Add frame`, …, `Rename layer`).

- [ ] **Step 1: Write the failing tests** — `a_right_click_on_a_frame_offers_its_actions` (secondary click on `Frame 2` → `Duplicate frame` menu item exists; click it → 3 frames, frame() == 2); `a_right_click_on_a_layer_offers_rename` (menu `Rename layer` → a text field holds the name); `dragging_a_frame_moves_it` (4 marked frames, press on `Frame 1`, glide to the right half of `Frame 3`, release → order changed as `move_frames(0..=0, 2)` would, one undo restores); `dragging_a_selected_frame_moves_the_group`; `dragging_a_layer_moves_it`; `esc_cancels_a_drag` ; `a_drop_outside_the_grid_changes_nothing` (Review Focus 2: drag `Frame 1` and release over the canvas → document unchanged, no cell drawn). Pointer sequences with `common::button`, `Event::PointerMoved`, `send`.
- [ ] **Step 2: Run** `cargo test -p asciitect_app --test ui animation` — Expected: FAIL.
- [ ] **Step 3: Implement** with `Response::context_menu` (header: frame menu, the header becomes current unless it is in the selection; name: layer menu, the layer becomes current) and egui's drag and drop (`dnd_set_drag_payload` on header/name responses with a payload `FrameDrag { frames: RangeInclusive<usize> }` / `LayerDrag(usize)`; the insertion index from the pointer over the cels area; the blue insertion line painted on a foreground layer; on release over the grid, `move_frames` / `move_layer`; Esc → `egui::DragAndDrop::clear_payload`). While dragging within 24 points of the cels area's left or right edge (top or bottom for layers), scroll by 8 points per frame and request a repaint.
- [ ] **Step 4: Run** `cargo test -p asciitect_app` — Expected: PASS.
- [ ] **Step 5: Commit** — `feat(app): frames and layers move by drag and drop, with menus on right click`

---

### Task 7: Rien ne bouge, help, documents

**Files:**
- Modify: `crates/asciitect_app/tests/ui/steady.rs`, `crates/asciitect_app/src/animation.rs` (`pub const GESTURES`), `crates/asciitect_app/src/dialogs.rs:482` (`help`), `docs/superpowers/specs/2026-10-03-atelier-evolution.md` (one line pointing to the new spec), `CLAUDE.md` (point 9 b: absorbed by this lot, see the spec)

**Interfaces:**
- Produces: `pub const GESTURES: [(&str, &str); 4]` in `animation.rs` = `[("Select frames in a row", "Shift + click a frame number"), ("Rename a layer", "Double-click its name"), ("Move a frame or a layer", "Drag it"), ("More actions", "Right-click a frame number or a layer name")]`, shown by `help` after the canvas gestures under the title `Timeline`.

- [ ] **Step 1: Write the failing tests** in `steady.rs`, each over `both_sizes()`: `toggling_loop_and_onion_moves_nothing`, `opening_the_onion_settings_moves_nothing` (`change_moves_in_every_frame`), `selecting_frames_moves_nothing`, `a_greyed_button_turning_active_moves_nothing` (first frame → second frame: `Move frame left` turns active), `a_drag_in_progress_moves_nothing`, `hovering_the_timeline_moves_nothing` (`hover_moves` on a window with 3 frames and 3 layers, Animation tab shown), `a_huge_duration_moves_nothing` (Review Focus 4: set 4 000 000 000 ms; `fps` shows `< 0.01 fps`; nothing moved); `playing_moves_nothing` and `renaming_a_layer_moves_nothing` already exist and must still pass. In `tests/ui/animation.rs`: `the_help_lists_the_timeline_gestures` (F1 → `Double-click its name` is shown).
- [ ] **Step 2: Run** `cargo test -p asciitect_app --test ui steady` — Expected: the new tests fail where something moves; fix the widget at fault (fixed size, overlay) until they pass.
- [ ] **Step 3: Implement** `GESTURES` and the help rows; update the two documents.
- [ ] **Step 4: Run** `cargo test -p asciitect_app` — Expected: PASS.
- [ ] **Step 5: Commit** — `test(app): the new timeline moves nothing; the help tells its gestures`

---

### Task 8: Whole verification

- [ ] **Step 1:** Run `verify.ps1` from PowerShell as in Global Constraints. Expected: last line `PASS`.
- [ ] **Step 2:** Run the film determinism test, which needs a graphics adapter: `. .\scripts\toolchain.ps1; cargo test -p asciitect_app --test ui film::film_is_deterministic -- --ignored`. Expected: PASS.
- [ ] **Step 3:** Render the new timeline off screen (`$env:ASCIITECT_FILM_OUT` = a scratch folder, `film::film_the_frames`), crop one image to the timeline, and compare it to the mockup by eye before reporting.
- [ ] **Step 4:** Commit any fix; report the verdict of `verify.ps1` and what remains to see on the Windows PC (feel at 1 000 frames, right click in the online version in Edge).
