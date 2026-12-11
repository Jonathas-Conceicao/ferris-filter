---
phase: 59-selectable-name-lists
fixed_at: 2026-12-11T00:00:00Z
review_path: .planning/phases/59-selectable-name-lists/59-REVIEW.md
iteration: 1
findings_in_scope: 6
fixed: 6
skipped: 0
status: all_fixed
---

# Phase 59: Code Review Fix Report

**Fixed at:** 2026-12-11
**Source review:** .planning/phases/59-selectable-name-lists/59-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 6 (CR-01, WR-01..WR-05)
- Fixed: 6
- Skipped: 0
- Info folded in: IN-01 (with CR-01), IN-02 (with WR-02). IN-03 and IN-04 were not touched.

Fixes were committed directly on `milestone/v0.8.1-new-1-0-item-classes`. No worktree or
temp branch was used, because the orchestrator said not to create branches. Each regression
test was checked to fail against the pre-fix code. `cargo test --locked` passes,
`cargo fmt --check` is clean, and clippy reports nothing on the changed lines.

## Fixed Issues

### CR-01: Leftover-class line drifts downward one step per entry

**Files modified:** `src/overlay/widgets.rs`, `src/overlay/body.rs`
**Commit:** f444a85
**Applied fix:** The enabled branch of `selectable_text` now draws into
`ui.new_child(UiBuilder::new().id_salt(id).max_rect(rect))`. That child does not advance the
parent cursor, so the wrapped row is no longer restarted for each entry. This also folds in
IN-01: `id` is now used in both branches. With only `new_child`, the first entry still sat
3pt higher than the rest: its row was 18pt tall when it was placed, and the 24pt X then grew
the row. To fix that, each leftover slot is allocated at `max(text height, 24)` (the X's
height) and the text is centred in it, so every entry shares one centre line. This shifts
the first entry down about 3pt to line up with its X. The test `leftover_selection` now uses
four leftover entries and asserts equal centre y (< 0.5pt), editable and read-only.
**Status:** fixed: requires human verification (layout logic; check a rule with several
leftover classes in the overlay)

### WR-01: A cut quoted-list entry shows its tooltip twice

**Files modified:** `src/overlay/widgets.rs`
**Commit:** f22a10e
**Applied fix:** `.show_tooltip_when_elided(false)` on the selectable label, because the
caller owns the tooltip. New test `string_list_cut_entry_shows_one_tooltip` hovers a cut
entry on a 460pt screen, editable and read-only, and asserts exactly one `Order::Tooltip`
layer. Without the fix it gives 2.

### WR-02: The fresh root `Ui` in read-only bodies drops the parent's opacity, visibility, sizing pass and local style

**Files modified:** `src/overlay/widgets.rs`
**Commit:** 070ea47
**Applied fix:** An invisible or sizing-pass parent now takes the inheriting `new_child`
path (non-interactive, and it does not advance the cursor). The read-only root Ui now gets
`.style(ui.style().clone())`, `.accessibility_parent(ui.unique_id())` (IN-02) and
`set_opacity(ui.opacity())`, instead of `disabled_alpha()`. Today's economy body has a
single disable at 0.6, so its look is unchanged. New test
`selectable_text_in_invisible_ui_is_inert`.

### WR-03: Leftover-class label ids can collide

**Files modified:** `src/overlay/body.rs`
**Commit:** 7482148
**Applied fix:** The label id is now `egui::Id::new(("ff-leftover-class", salt, i))`, using
the card salt and the entry's index, so a repeated class gets distinct ids.

### WR-04: Leftover classes no longer wrap; a long name overflows and is clipped

**Files modified:** `src/overlay/body.rs`
**Commit:** a648584
**Applied fix:** This restores the pre-phase wrap behaviour; no tooltip was added. Each
leftover class is laid out with `LayoutJob::simple` wrapped at the line width minus the
remove X and the spacing. A long name moves to its own row, wraps inside the card with its
X beside it, and still selects and copies whole. New test
`leftover_long_class_wraps_and_copies_whole`.
**Status:** fixed: requires human verification (layout; check a long hand-written class)

### WR-05: The read-only guard in `economy_browse` was loosened to a sense-based exemption

**Files modified:** `src/overlay/rule_list.rs`
**Commit:** 35cc017
**Applied fix:** `SELECTABLE_RECTS` is now cleared per economy row. An enabled body widget
is counted as selectable only when its rect is one that `selectable_text` registered for
that row. Any other enabled widget is a violation. The count is still 12.

---

_Fixed: 2026-12-11_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_
