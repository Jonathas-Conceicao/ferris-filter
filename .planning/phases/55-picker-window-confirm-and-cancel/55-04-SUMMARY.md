---
phase: 55-picker-window-confirm-and-cancel
plan: 04
subsystem: overlay
tags: [picker, view, egui]
requires: [55-01, 55-02]
provides:
  - "overlay::picker_view::{PICKER_SIZE, PICKER_TITLE, PickerViewIn, PickerViewState, PickerOutput, picker_view}"
  - "pure helpers rarity_colour, chip_caption, chip_enabled, body_rows, op_index, op_from_index, base_line"
affects: [55-05]
key-files:
  created:
    - src/overlay/picker_view.rs
  modified:
    - src/overlay/mod.rs
key-decisions:
  - "The view is written against `&mut Ui` with `ui.max_rect()` as the whole window; rows use ff_field_row, the summary/inline slot uses ff_status"
  - "Name draft follows the model whenever the field is not focused, so a new pick or a cleaned name shows at once"
  - "Enter confirms only when keys_live, confirm enabled, no popup open and the name field did not have focus at frame start"
requirements-completed: [PWIN-01, PWIN-02, PWIN-03, PWIN-04]
completed: 2026-12-06
---

# Phase 55 Plan 04: Picker view Summary

One host-agnostic `picker_view(ui, &mut PickerViewIn, &mut PickerViewState) -> PickerOutput` draws the icon header, chip rows, rarity row and style/name/summary/Confirm/Cancel footer, and returns deferred actions without touching the model.

## Tasks

Both tasks landed in one commit, 49fda79 (one new file, tests written alongside). 12 `picker_view` tests pass; full `cargo test --locked` green; `cargo fmt --check` clean; no clippy warnings in the new file.

## Deviations from Plan / UI-SPEC (existing skin code wins)

- Padding and region gap are 12pt, not 16pt: `ff_frame`'s content rect already loses about 60pt top and 80pt bottom at 520pt wide, leaving about 420pt of the 560pt window.
- Body rows touch (no gap) so the alternating stripes read as one table; they use `ff_field_row` (128pt label column) rather than a hand-built row frame. Chip plate width is `min(available, 252)` (about 224pt in the real layout).
- Rarity dropdowns are 76pt (operator) and 124pt (value), not 88/140, so the pair plus the 12pt gap fits the 224pt control column without wrapping.
- Summary / inline line uses `ff_status` (Fontin Regular 15), not 14.
- Close button is a 24pt `ff_close` at the header's top right (not the header-art close).
- Tests need the real skin (`skin::install`): the light test skin has 2x2 frame art, which makes `ff_frame`'s scale absurd. Each harness loads it (about 0.1 s).

## Follow-ups for Plan 05

- Only about 3.5 chip rows are visible at 520x560 before the body scrolls; judge on the screenshot and raise `PICKER_SIZE` height if needed (the constant is the single source).
- The `#[allow(dead_code)]` on `picker_view` in `overlay/mod.rs`, and those on `PickEdit` / `Restore` / `PickFlow` / `icon_cache` in `picker_glue.rs`, stay until Plan 05 hosts the view and maps `PickerOutput` to `PickEdit`.

## Known Stubs

None.

## Self-Check: PASSED

Commit 49fda79 present; `src/overlay/picker_view.rs` exists; tests green.
