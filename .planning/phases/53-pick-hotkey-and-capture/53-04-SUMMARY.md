---
phase: 53-pick-hotkey-and-capture
plan: 04
subsystem: overlay
tags: [hotkey, pick, status-line, screenshot]
requires: [53-01, 53-02, 53-03]
provides:
  - picker_glue.rs (PickState, gate_from, press_decision, outcome_message, copied_summary, pick_tip, on_pick_pressed, poll_pick, keys_in_flight)
  - hotkey drain dispatched by slot (pressed_slot), poll_pick per frame
  - screenshot flags --pick-hotkey and --capture-pick-hotkey
  - CLAUDE.md pick chord documentation
affects: [55]
key-files:
  created: [src/overlay/app/picker_glue.rs]
  modified: [src/overlay/app.rs, src/overlay/screenshot.rs, CLAUDE.md]
requirements-completed: [PICK-01, PICK-03, PICK-04, PICK-05]
completed: 2026-12-06
---

# Phase 53 Plan 04: Pick press wiring Summary

The pick chord now runs end to end: a press is gated, starts the Plan 01 worker only with Path of Exile 2 in front, and every outcome lands as one status line (`Copied <class> item`, `Release the pick keys, then press again`, `Nothing copied`, `Not an item`, `Path of Exile 2 isn't in front`, `Load a filter first`, `Hover an item in game, then press <chord>`), with hover tips on the three warnings. Pick and in-game reload exclude each other (`keys_in_flight()` in `chat::decide`, `request_quit`, `run_deferred_quit`).

## Commits

- 5a9c452 picker_glue.rs + app.rs wiring (Tasks 1 and 2 share app.rs; one commit)
- screenshot flags + both keybind rows in `new_screenshot` (Task 3)
- CLAUDE.md update
- a small `ChordSetters` type alias in app.rs to clear a clippy `type_complexity` warning left by Plan 03

## Screenshots checked (Read tool)

- `C:/Users/jonat/AppData/Local/Temp/ff53-shot/config.png`: Overlay section has `Show / hide overlay` Ctrl+Shift+Z and `Pick item` Ctrl+Shift+F; same button, width and right edge.
- `.../config-pick.png` (`--pick-hotkey Ctrl+Alt+P`): second row reads Ctrl+Alt+P, heading Reset enabled; layout identical.
- `.../config-capture.png` (`--capture-pick-hotkey`): Pick item button reads `Press a key…`, other row unchanged.

No layout defect found.

## Deviations from Plan

- Tasks 1 and 2 committed together (both edit app.rs).
- Test hook `PickState::start_for_test` (cfg(test)) lets app.rs tests start a blocking pick worker.
- "No filter" in tests is forced via `working = None`: an absent filter file still yields an empty new document, which counts as loaded (Apply creates it).
- Pre-existing clippy warnings in compile.rs, body.rs and app.rs (tray / visibility collapsible ifs) left alone as out of scope.

## Known Stubs

None. A successful pick shows only the class until Phase 55's picker window.

## Deferred human checks (non-blocking)

1. With PoE2 in front and the pointer on an inventory item, press Ctrl+Shift+F: overlay appears with `Copied <class> item`; pasting in Notepad gives the text copied before the pick.
2. Repeat on a stash item, a currency stack, a skill gem and a ground label; note whether the ground label copies.
3. Press over empty space: `Nothing copied`; clipboard unchanged.
4. Press with chat open: `Nothing copied`, no stray chat message.
5. Press in a browser: nothing typed there; next summon shows `Path of Exile 2 isn't in front`.
6. Press with the overlay focused: `Hover an item in game, then press Ctrl+Shift+F`.
7. Hold the keys for a second: `Release the pick keys, then press again`; nothing typed in game.
8. Game as administrator, ff not: `Nothing copied` (documented limitation).
9. CONFIG: pick chord Ctrl+Shift+Z gives `Same as Show / hide`; set another chord, Apply, restart: kept; swap both chords in one Apply: both work; Reset to defaults restores both.
10. Non-English client: `Not an item`.

## Self-Check: PASSED

picker_glue.rs, this SUMMARY and the three screenshots exist; commits exist; fmt, clippy (no new warnings in touched files) and the full test suite run at the end.
