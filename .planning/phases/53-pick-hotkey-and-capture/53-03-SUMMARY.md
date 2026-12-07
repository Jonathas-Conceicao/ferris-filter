---
phase: 53-pick-hotkey-and-capture
plan: 03
subsystem: overlay
tags: [hotkey, config, capture, apply]
requires: [53-02]
provides:
  - ConfigState pending pick chord (pick_hotkey_pending, set_pick_hotkey, chords_dirty)
  - Prepared::pick_hotkey, Committed.pick_saved, one render_chords write
  - app.rs slot-aware chord state machine (set_slot_chord, capture_slot, commit_captured, capture_live_press(Slot))
  - CONFIG Overlay section second row "Pick item"
affects: [53-04]
key-files:
  modified: [src/overlay/config_state.rs, src/overlay/apply_all.rs, src/overlay/app.rs, src/overlay/config_view.rs]
key-decisions:
  - "Each pending chord counts as one CONFIG edit (both pending = 2)"
  - "Old toggle method names kept as one-line wrappers; those unused outside tests are cfg(test)"
requirements-completed: [PICK-02]
completed: 2026-12-06
---

# Phase 53 Plan 03: Pick Item Row and Two-Chord Apply Summary

The CONFIG Overlay section has a second `Pick item` keybind row sharing the capture flow, the `Same as Show / hide` / `Same as Pick item` refusal and a Reset that restores both chords; Apply registers both changed chords first (all or none) and writes `hotkey` and `pick_hotkey` in one `ff-settings.json` write.

## Tasks

1. Pending pick chord and two-chord settings write (c638810): `pick_pending` in `ConfigState` (counted, reverted, kept across `reloaded`); `SettingsPart` carries both chords, `prepare` renders once with `render_chords` and keeps the `SETTINGS_UNUSABLE` refusal; `Committed.pick_saved`.
2. and 3. Slot-aware state machine, Apply swap and the second row (56c2eda, one commit because both tasks edit `app.rs` and `config_view.rs` interdependently): `chord_base` / `no_live_chord_of` / `retry_possible_of` / `saved_chord_stale` / `set_slot_chord` / `slot_row_view`, `begin/finish/abort_swap_all` in `apply_everything`, ` Pick item is now <chord>.`, chord-only Apply skips the in-game reload for either chord, `capture_slot`, `start_capture_slot`, `commit_captured`, `capture_live_press(slot)`, `ConfigAction::{StartPickCapture, CancelPickCapture}`, `ConfigUi.pick_button_rect`, `ConfigViewCtx.pick_hotkey`, the heading Reset enabled by either row with tooltip `Reset to Ctrl+Shift+Z and Ctrl+Shift+F`.

## Deviations from Plan

- Tasks 2 and 3 landed in one commit (shared files, one build state).
- `hotkey_base`, `hotkey_retry_possible` and `saved_hotkey_stale` are `#[cfg(test)]` wrappers (only existing tests use them) to avoid dead-code warnings.
- The Config tab marker uses `chords_dirty()` at the single call site; no separate render test, covered by a model-level test.
- No STATE.md / ROADMAP.md changes, per the orchestrator.

## Known Stubs

None. The pick press itself (drain loop, worker) is Plan 04; `capture_live_press(Slot::Pick)` is ready for it.

## Self-Check: PASSED

Commits c638810 and 56c2eda exist; `cargo fmt --check` clean; `cargo test --locked` run at the end.
