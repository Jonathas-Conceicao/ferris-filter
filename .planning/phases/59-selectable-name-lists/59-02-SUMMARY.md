---
phase: 59-selectable-name-lists
plan: 02
subsystem: overlay
tags: [egui, selectable-text, clipboard]
requires: ["59-01"]
provides:
  - selectable leftover classes in class_picker
  - rule-level proof that selecting edits nothing
key-files:
  modified: [src/overlay/body.rs, src/overlay/rule_list.rs, CLAUDE.md]
requirements-completed: [UI-01]
completed: 2026-12-11
---

# Phase 59 Plan 02: Selectable leftover classes Summary

Classes outside the catalog groups are now drag-selectable and Ctrl+C copyable, in editable and read-only (economy) rules, and tests prove selecting never edits, dirties or focuses anything.

## Commits
- eece022 feat(59-02): selectable leftover classes
- 757b30a test(59-02): selecting list entries never edits a rule
- CLAUDE.md edit (three sentences: quoted-list entries, leftover classes, economy-row exception) is committed with this summary.

## What changed
- `class_picker` builds the galley (`layout_no_wrap`, regular(15.0), `pal::MUTED`), allocates its rect in the wrapped line and draws it through `widgets::selectable_text`. The tooltip "Not in config.json's class list; kept as written." is attached only when the Ui was enabled, so read-only rows gain none. The remove X is unchanged.
- Tests: `leftover_classes_selectable`, `leftover_classes_selectable_read_only`, `selecting_a_list_entry_does_not_edit` (body.rs), `economy_entry_is_selectable` (rule_list.rs). All assert copied text, no actions, text byte-identical, not dirty, no focus (and no popup for economy).

## Deviations
- The leftover-line test checks both labels sit within 6pt vertically instead of equal `min.y`: the first widget of an egui wrapped line is placed before the line grows to the X button's height, exactly as the old `ui.label` was.
- Clippy: the repo has many pre-existing findings in these files (`field_reassign_with_default` in older tests, `body.rs:213`, `rule_list.rs:1348`, `widgets.rs:1472`). The new code adds none; the new test uses struct init. Not fixed elsewhere (out of scope).

## Verification
`cargo test --locked` all pass (2160 lib tests), `cargo fmt --check` clean.

## Manual checks (human_needed)
1. In a user rule with a BaseType list, drag across an entry: I-beam over the text, gold selection highlight like the text fields.
2. Ctrl+C, then click the list's + Add field and Ctrl+V: the copied name lands in the field.
3. Same drag + Ctrl+C on an entry inside an expanded FF Economy Section rule: it copies, and the entry text looks as dim as before.
4. In that economy rule, every other control still does nothing (clicks, drags, keys, no picker or popup).
5. Selecting never turns on the Unapplied changes indicator nor adds ` *` to a tab.
6. With a selection alive and no text field focused, Ctrl+V with item text on the clipboard still opens the item picker.
7. The remove X next to an entry still removes it in a user rule, and shows the arrow cursor, not the I-beam.
8. (Added) A Class condition holding a class outside the groups (e.g. `Shields`): the name drags and copies the same way, its X still removes it, and its hover tooltip shows in a user rule only.

## Self-Check: PASSED
