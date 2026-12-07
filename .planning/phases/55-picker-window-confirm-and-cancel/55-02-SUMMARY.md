---
phase: 55-picker-window-confirm-and-cancel
plan: 02
subsystem: overlay
tags: [win32, picker-window, rule-list]
requires: []
provides:
  - "win::PickerWindow, show_tool_noactivate, hide_window"
  - "foreground_is_game_or_overlay(overlay, picker)"
  - "ListUi.locked, scroll_to, last_scroll_y; locked_body"
affects: [55-03, 55-05]
key-files:
  modified:
    - src/overlay/win.rs
    - src/overlay/mod.rs
    - src/overlay/rule_list.rs
    - src/overlay/rules.rs
    - src/overlay/app.rs
    - src/skin/window.rs
    - .planning/phases/51-spikes-and-item-sample-corpus/51-SPIKE.md
  deleted:
    - src/overlay/spike_picker.rs
key-decisions:
  - "locked_body wraps economy_body (same disabled-Ui drawing) instead of a copy"
  - "A locked row keeps its drag handle drawn but disabled; the row click no longer toggles expansion"
requirements-completed: [PWIN-01, PWIN-02]
duration: ~45min
completed: 2026-12-06
---

# Phase 55 Plan 02: Picker window wrappers and locked rule row Summary

The Phase 51 spike's Win32 wrappers are now permanent picker names in `win.rs` (with stubs), the spike is deleted, and the rule list can show a read-only picked row and restore a saved scroll offset.

## Tasks

1. Win32 promotion and spike removal: commit bf1245d. `ChildWindow` became `PickerWindow`, `prepare_tool_topmost` became `show_tool_noactivate`, `hide_window` added, the chord gate takes an optional picker handle (app passes `None` until Plan 05). `foreground_raw`, `window_dpi`, `overlay_is_visible` removed with their only caller.
2. Locked row, scroll memory, action filter: commit 6c4997c. Tests: locked row takes no clicks or drags (with unlocked control), scroll restore is one-shot and remembered, `clear_ids` keeps `locked`, `run_row_actions` drops actions aimed at the locked rule.

## Deviations from Plan

- The plan's acceptance `grep -rn -i spike src tests` cannot print nothing: unrelated hits remain (`src/sync/league.rs` and `src/sync/models.rs` mention "SPIKE" in poe.ninja test-fixture comments, `tests/fixtures/item-text/README.md` references 51-SPIKE.md). Every picker-spike reference is gone; the unrelated ones were left alone.
- Locked row: the drag handle is drawn disabled rather than omitted (the layout reserves its width); the disabled handle yields no drag.

## Known Stubs

None. `hide_window` and the picker gate argument are unused by callers until Plan 05.

## Self-Check: PASSED

Full `cargo test --locked` passes (2086 lib tests plus integration), `cargo fmt --check` clean, both commits present, `spike_picker.rs` gone.
