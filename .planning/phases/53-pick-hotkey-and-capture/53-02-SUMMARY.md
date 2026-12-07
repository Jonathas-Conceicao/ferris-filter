---
phase: 53-pick-hotkey-and-capture
plan: 02
subsystem: overlay
tags: [hotkey, settings, chord]
requires: []
provides:
  - chord::PICK_DEFAULT, ChordKey::vk(), RejectReason::{SameAsShowHide, SameAsPickItem}
  - Settings.pick_hotkey / pick_hotkey_invalid, saved_pick_hotkey(), render_chords(), reload_pick_hotkey_warning()
  - hotkey::Slot, HotkeyRuntime::{startup_both, inert_both, slot_for_id, live_of, shown_of, has_pick, begin_swap_all, finish_swap_all, abort_swap_all}
affects: [53-03, 53-04]
key-files:
  created: []
  modified: [src/overlay/chord.rs, src/settings.rs, src/overlay/hotkey.rs, src/overlay/mod.rs]
key-decisions:
  - "Existing single-slot HotkeyRuntime methods are kept as toggle-slot code, so app.rs is untouched"
  - "A pick default equal to the show / hide chord leaves the pick unregistered with a failure line and no warning"
requirements-completed: [PICK-01, PICK-02]
completed: 2026-12-06
---

# Phase 53 Plan 02: Two-Slot Hotkey and pick_hotkey Summary

The runtime now registers the show / hide and pick chords with one registrar, tells presses apart by event id, swaps both chords all or none (exchange included), and `ff-settings.json` carries a validated `pick_hotkey`.

## Tasks

1. Chord additions and `pick_hotkey` setting (commit be35cef): `PICK_DEFAULT`, `ChordKey::vk()`, the two refusal captions; `pick_hotkey` loads on both the typed and salvage paths, is dropped with a warning when unusable or equal to the effective `hotkey`, and warnings compose after the `hotkey` one. `render_chords` (and `render_hotkey` delegating to it), `reload_pick_hotkey_warning`.
2. Two-slot HotkeyRuntime and start-up (commit a8a3ca3): `Slot`, `startup_both`, `inert_both`, `slot_for_id`, `begin/finish/abort_swap_all` with up-front release of exchanged chords and rollback, two-chord `release`, `tooltip`, `failure_line`; `overlay::launch` loads `saved_pick_hotkey()` and calls `startup_both`.

## Deviations from Plan

- **FakeRegistrar not changed.** Adding a field would break the struct literals in `app.rs` tests (the plan forbids app.rs edits). The exchange test uses a test-local `Strict` registrar that refuses double registration, like the OS.
- When both swap targets are equal, the refusal names the Pick item chord when the toggle is changing, else the Show / hide chord (the plan covers only the other-slot-not-moving case).
- No STATE.md / ROADMAP.md changes, per the orchestrator.

## Known Stubs

None. Pick presses are still ignored by `app.rs` until Plan 04 (their id differs from `live_id()`).

## Self-Check: PASSED

Full `cargo test --locked` and `cargo fmt --check` run at the end of the plan.
