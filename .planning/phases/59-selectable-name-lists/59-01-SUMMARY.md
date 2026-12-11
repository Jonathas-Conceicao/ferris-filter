---
phase: 59-selectable-name-lists
plan: 01
subsystem: overlay
tags: [egui, selectable-text, clipboard]
requires: []
provides:
  - widgets::selectable_text helper (pub(crate))
  - cfg(test) SELECTABLE_RECTS recorder for plan 02
affects: [src/overlay/widgets.rs, src/overlay/rule_list.rs]
key-files:
  modified: [src/overlay/widgets.rs, src/overlay/rule_list.rs]
requirements-completed: [UI-01]
duration: 40min
completed: 2026-12-11
---

# Phase 59 Plan 01: Selectable quoted-list entries Summary

Quoted-list entries drawn by `string_list` are now drag-selectable and Ctrl+C copyable, in editable rules and in read-only economy rules, through one helper `selectable_text`.

## Commits
- d4de508 test(59-01): failing selection tests
- feat(59-01): selectable quoted-list entries 8e3b758

## Decisions and findings
- Read-only case: `selectable_text` builds a fresh enabled `egui::Ui` in the parent's layer (clip rect copied, opacity set to `disabled_alpha`), so `ui.disable()` on the economy body is untouched. The spike test confirms a plain selectable Label in a disabled Ui copies nothing.
- Context menu: egui 0.36.1 has no built-in right-click Copy menu for label selection; none hand-rolled. Ctrl+C is the contract.
- Assumption A1 (cut entry copies full name): true. A 120-char entry copies in full.
- Tooltip owner: the label (`on_hover_text`), not the row, since the label sits on top of the row. The row response is no longer used.
- Multi-entry selection: egui defaults left untouched; no `selectable_labels` / `multi_widget_text_select` settings added.
- Label rect ends before the remove X (tested); the X keeps its clicks.
- `economy_browse::Report` gained `selectable_in_body` (enabled, drag-sensing, non-focusable widgets); the test expects 12 (10 base types + "Stackable Currency" + "Body Armours"), and `enabled_in_body` stays empty.

## Deviations from Plan
None in behaviour. Note: the in-test X id for the disabled scope must be salted inside the scope (done).

## Verification
- `cargo test --locked`: all pass. `cargo fmt --check`: clean.
- `cargo clippy --locked --all-targets -- -D warnings` fails with 129 pre-existing errors (floating nightly lints) in many files; none are in `widgets.rs` or `rule_list.rs`, and CI does not run clippy. Out of scope, not fixed.

## Self-Check: PASSED
