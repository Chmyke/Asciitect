# Atelier Animation — implementation plan

> **For agentic workers:** Use superpowers:executing-plans. Track completion here.

**Goal:** Draw several poses, edit their timing and layers, play them, and export through the existing GIF dialog.
**Architecture:** Reversible structural operations in core; session owns gesture boundaries and active cel; app owns playback clock, preview and timeline. Existing renderer and file format remain authoritative.
**Tech Stack:** Rust, existing egui and renderer. No new dependency.
**Spec:** `docs/superpowers/specs/2026-10-02-asciitect-design.md`, `2026-10-03-atelier-evolution.md`; interactive mockup approved A1 on 2026-10-10.

## Approved scope and constraints

- Layers at the left of the bottom timeline; Typographer/Animation tabs on the right (A1).
- Add/duplicate/delete/reorder frames; duration in milliseconds; play/pause, loop, previous/next; onion skin and dedicated preview.
- Add/rename/delete/reorder/show/hide/lock layers. Keep at least one layer and frame.
- Exact pixels; wasm32; no new dependencies; reversible document edits; no history truncation.
- Existing tags must survive edits with valid bounds; a tag editor and tag export remain a separate increment.
- Work on the existing branch. No worktree or branch creation.

## Review focus

Lost pointer releases during a frame switch; undo after removing the active layer/frame; locked layer with floating content; long pauses during playback; large documents and minimum window dimensions.

### Task 1: Reversible timeline model

Files: core `document/timeline.rs`, `session/animation.rs`, `op.rs`, `session.rs`, tests `animation.rs`.
Interfaces: session `insert_frame(duplicate: bool)`, `delete_frame()`, `move_frame(to)`, `set_frame_duration(ms)`, `insert_layer()`, `delete_layer()`, `move_layer(to)`, `update_layer(Layer)`.

- [x] Add tests for duplication across all layers, deletion undo/redo, last-item protection, reorder, metadata, gesture boundary and tag preservation; run `cargo test -p asciitect_core --test animation` (missing methods expected).
- [x] Implement owned inverse operations retaining only inserted/deleted cels, metadata operations without copying drawings, and session boundaries.
- [x] Run core tests; preserve valid active indices after undo/redo.

### Task 2: Playback, timeline and preview

Files: app `animation.rs`, `animation/playback.rs`, `animation/preview.rs`, `layout.rs`, `canvas.rs`, `app.rs`, tests `animation.rs`.
Interfaces: `AnimationPanel::show_timeline`, `show_preview`, `tick`; nearest-neighbor preview; onion overlay in canvas only.

- [x] Add integration tests navigating tabs, duplicating poses, layer commands and minimum-size layout; playback tests use explicit times with variable durations, wrap and long suspension.
- [x] Add timeline and right tabs; finish pending edits before structural changes, stop playback before editing and modal actions. Keep preview state out of the document.
- [x] Verify UI tests and render invalidation, including undo and same-sized document replacement.

### Task 3: Final verification

- [x] Run `verify.ps1`, locked native build and wasm checks; independent review, fix confirmed important findings with regression tests.
- [x] Update durable documentation, record decisions and commit targeted files.

## Execution ledger

- A1 user approval recorded; execution continues in this session without another approval request.
- Technical decision: retain only changed cels in structural history, not snapshots of the whole document, to avoid multiplying animation memory for every edit.
- Ruling: switching cels cancels floating placement, preserving the existing selection contract; an initial commit-on-switch implementation was rejected by the existing regression test and corrected.
- Ruling: existing tags move with their frames; reordering preserves a contiguous envelope of the original members, deletion removes singleton tags only when their sole frame disappears. Undo restores exact original ranges. Cost: moving part of a tagged interval can include intermediate frames; future tag editing can adjust this explicitly.
- Task 1: core animation tests RED (missing methods), then GREEN with reversible operations. Duration gestures grouped into one undo step.
- Task 2: egui controls, playback and onion tests RED then GREEN. Project serialization and GIF decoded pixels verified from a document built through the timeline.
- Initial full verification: 440 tests, Clippy, formatting, wasm32 and locked native build passed.
- Independent read-only review: three important findings reproduced by tests (RED): structural undo retaining a pointer gesture; preview not invalidated by transient palette changes; rename draft following a different active layer. Fixed gesture cancellation before replay, read-only dirty inspection for preview, and a rename draft bound to layer and document revision.
- Final: minor (deferred): the timeline creates widgets for all frames/layers, including off-screen ones; virtualization is not implemented. No large-document latency measurement supports a performance claim.
- Final: Ruling: GPU visual review remains a manual acceptance step; automated tests cover layout geometry, exact renderer/GIF output and nearest-neighbor texture configuration, but cannot substitute for inspecting the native window.
- Final verification: `verify.ps1` PASS, **443 tests**, Clippy, formatting, wasm32. The minimum-window integration test also passes with the actual product theme. Locked native build PASS; `target/debug/asciitect.exe` updated. Three review findings each RED→GREEN; complete suite green after fixes. Logs under `target/verify-animation-final.log` and `target/build-animation-final.log`.
- Finalization: keep branch `lot1c-ergonomie`, targeted local commit; no merge, push or new dependency. Manual acceptance: create three poses, change durations, reorder/hide/lock layers, undo/redo, play with onion skin, inspect preview, save/reopen and GIF export.
