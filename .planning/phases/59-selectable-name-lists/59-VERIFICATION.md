---
phase: 59-selectable-name-lists
verified: 2026-12-11T00:00:00Z
status: human_needed
score: 4/4 must-haves verified (automated); live behaviour pending human check
human_verification:
  - test: "Select and copy a quoted-list entry in the real overlay"
    expected: "Drag over a BaseType/mod entry in an editable rule highlights it; Ctrl+C puts the full name on the clipboard; the rule is not edited and nothing becomes unapplied"
    why_human: "Real selection look, I-beam cursor and OS clipboard cannot be checked headlessly"
  - test: "Same in an expanded read-only economy rule"
    expected: "Entries select and copy; clicks elsewhere in the row stay inert"
    why_human: "Live interaction"
  - test: "Leftover classes line layout"
    expected: "Classes outside the groups sit on one line with their remove X, long names wrap, selectable and copyable"
    why_human: "Visual layout"
  - test: "Ctrl+V picker gate"
    expected: "With text selected/copied, Ctrl+V behaviour in the shown overlay is unchanged (no stray picker or edit)"
    why_human: "Real clipboard and key routing"
  - test: "Long-name wrapping and tooltip"
    expected: "A cut entry shows its full name in one tooltip, editable or read-only"
    why_human: "Visual"
---

# Phase 59: Selectable name lists Verification Report

**Goal:** Users can copy names the overlay lists, such as base types and mod names.
**Status:** human_needed (no gaps found)

## Observable Truths

| # | Truth | Status | Evidence |
|---|-------|--------|----------|
| 1 | Quoted-list entry and leftover-class line selectable by drag, copied with Ctrl+C (egui 0.36.1 has no right-click Copy for labels; "or" in the criterion) | VERIFIED | `widgets::selectable_text` (widgets.rs) used by `string_list` and `class_picker` leftover loop (body.rs). Tests `string_list_entry_is_selectable`, `leftover_classes_selectable`, `string_list_long_entry_copies_full_name`, `leftover_long_class_wraps_and_copies_whole` pass and assert the CopyText output |
| 2 | Same in a read-only economy rule | VERIFIED | `selectable_text` draws a fresh enabled Ui in the same layer when the parent is disabled. Tests `string_list_entry_is_selectable_read_only`, `leftover_classes_selectable_read_only`, `economy_entry_is_selectable` pass |
| 3 | Selecting never edits or marks unapplied; economy rows accept nothing else | VERIFIED | `economy_entry_is_selectable` asserts no actions, no popup, no focus, `wf.text()` unchanged, `!is_dirty()`. `browsing_economy_rules_changes_nothing` asserts zero other enabled widgets and 12 selectable ones. `string_list_read_only_controls_stay_inert` and `selectable_text_in_invisible_ui_is_inert` pass |
| 4 | No copy button | VERIFIED | Diff of src/ shows no copy button/"Copy" widget added |

**Score:** 4/4

## Requirements Coverage

| ID | Source | Status | Evidence |
|----|--------|--------|----------|
| UI-01 | 59-01-PLAN, 59-02-PLAN | SATISFIED (automated) | Truths 1-4. REQUIREMENTS.md still lists it as Pending / unchecked; bookkeeping to update at phase close. No orphaned requirements |

## Anti-Patterns

No TBD/FIXME/XXX/TODO added in the phase diff. CLAUDE.md updated to describe the behaviour. Targeted tests re-run (selectable, leftover, economy_) all green.

## Human Verification Required

1. Select and copy a quoted-list entry in the real overlay (look, I-beam, real clipboard, rule not edited).
2. Same in an expanded read-only economy rule; other clicks stay inert.
3. Leftover classes line layout (one line, X placement, long names wrap).
4. Ctrl+V picker gate unaffected by selection/copy.
5. Long-name wrapping and a single tooltip on a cut entry.

## Gaps Summary

None. Remaining items are live visual/interaction checks.

_Verifier: Claude (gsd-verifier)_
