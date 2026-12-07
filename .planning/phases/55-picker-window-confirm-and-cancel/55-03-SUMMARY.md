---
phase: 55-picker-window-confirm-and-cancel
plan: 03
subsystem: overlay
tags: [picker, pick-flow, confirm, cancel]
requires: [55-01, 55-02]
provides:
  - "PickFlow, Restore, PickEdit, ConfirmView, confirm_view"
  - "OverlayApp::{open_pick_text, open_pick, pick_edit, pick_cancel, pick_confirm, pick_frame_check, note_pick_applied, pick_confirm_view, pick_other_changes, pick_open}"
  - "OverlayApp.icons, OverlayApp.icon_cache"
affects: [55-04, 55-05]
key-files:
  modified:
    - src/overlay/app/picker_glue.rs
    - src/overlay/app.rs
key-decisions:
  - "pick_other_changes counts one per pending area (rules, styles, tiers, chords, staged economy op, source switch); no per-edit counter exists"
  - "A flow end by dead session posts list_status `Pick ended`; Apply ends it silently via note_pick_applied in run_apply"
  - "Confirm never has its own Apply path: it calls run_apply(ctx, false) and turns a refusal into `Not applied: <reason>`"
requirements-completed: [PWIN-01, PWIN-02, PWIN-03, PWIN-04, PWIN-05]
completed: 2026-12-06
---

# Phase 55 Plan 03: Headless pick flow Summary

A successful pick now parses the copied text (dropped at once), writes the pending `Picked: <base>` rule as the first row, locks and expands it, and every chip, rarity, style or name edit rewrites it through one sync choke point; Cancel, Confirm and liveness are methods on `OverlayApp`, fully tested without a window.

## Tasks

Both tasks landed in one commit, d2c0e47 (they share one file and one test module; splitting would have meant an intermediate commit with half the tests). 20 `picker_glue` tests pass; full `cargo test --locked` (2100 lib tests plus integration) passed before the last cosmetic `allow(dead_code)` edit, and the picker_glue tests were re-run after it. `cargo fmt --check` clean.

## Deviations from Plan

- **Grouped-pick test replaced.** The plan asked for a Defences chip advanced to a multi-block stage. The Defences ladder has a single stage, so a pick never writes a `# ff:group` run. Instead `every_corpus_item_cancels_byte_exact` opens every corpus item, edits chip and style, cancels, and checks byte equality (the group-aware cancel itself is covered by Phase 52's session tests).
- **Divine Orb second-pick test** asserts the item name and no Defences chip rather than a Stack size chip, which that item does not get.
- **`outcome_message`** now takes `&PickFailure` (the Ok branch is gone with `copied_summary`).
- `#[allow(dead_code)]` on `PickEdit`, `Restore`, `PickFlow` and `icon_cache`: no non-test caller until Plans 04/05.

## Known Stubs

None. `icon_cache`, `PickEdit::RarityValue` and the flow's draw-side fields are unused until Plan 04.

## Self-Check: PASSED

Commit d2c0e47 present; both files modified; tests green.
