---
phase: 59-selectable-name-lists
reviewed: 2026-12-11T00:00:00Z
depth: standard
files_reviewed: 3
files_reviewed_list:
  - src/overlay/widgets.rs
  - src/overlay/body.rs
  - src/overlay/rule_list.rs
findings:
  critical: 0
  warning: 0
  info: 5
  total: 5
status: issues_found
---

# Phase 59: Code Review Report (re-review after fixes)

**Reviewed:** 2026-12-11
**Depth:** standard
**Files Reviewed:** 3
**Status:** issues_found (Info only)

## Summary

This review covers the whole phase diff `3dee8a6..HEAD -- src/`, with most attention on the
fix commits `f444a85..35cc017`, which address CR-01 and WR-01..05 from the previous review
(`59-REVIEW.iter2.md`). I checked each fix against the egui 0.36.1 code it relies on:
`Ui::new_child` and how it sets `id_source` and `enabled`, `Ui::disable` (which multiplies
the painter opacity by `disabled_alpha`), `Ui::is_visible` (which also covers
`will_discard`), `UiBuilder::id_salt` vs `UiBuilder::id`, and the early return in `Label`
for a pre-built galley. I also ran the phase tests (`cargo test --lib -- leftover tooltip
selectable economy_entry`): all 16 pass.

Each previous finding, checked:

- **CR-01 (fixed).** `new_child` does not advance the parent cursor, so the wrapped row no
  longer restarts at each entry. Each slot is now `max(text height, 24)` tall, the same as
  the X, so every item on a row has the same height and they share one centre line in the
  `Align::Center` wrapping layout. `Label` uses a pre-built galley as-is (`label.rs:171`), so
  the inherited wrapping layout does not lay the text out again. The test now uses four
  entries and allows less than 0.5pt of difference, editable and read-only.
- **WR-01 (fixed).** `.show_tooltip_when_elided(false)` is set, so the caller's
  `.on_hover_text` is the only tooltip.
- **WR-02 (fixed).** An invisible parent, a sizing-pass parent or a `will_discard` pass now
  goes through `new_child`. The child inherits the parent's invisible painter and
  `enabled = false`, so it gets no interactive label. The root Ui now gets the parent's
  style, its accessibility parent and `ui.opacity()`. `ui.opacity()` already includes every
  `disabled_alpha` multiplied in by `disable()`, so nested disables and fades carry over.
- **WR-03 (fixed).** `Id::new(("ff-leftover-class", salt, i))`: the salt contains the
  `BlockId` and the entry ordinal, and `i` is the entry's position, so a repeated class gets
  a distinct id.
- **WR-04 (fixed).** A long name wraps at `max_rect().width() - 24 - spacing`, so the name
  plus its X fit on one line. The default `LayoutJob` wrap breaks anywhere when there is no
  space, so a single long token also wraps.
- **WR-05 (fixed).** Only rects that `selectable_text` registered for this row are exempt.
  `SELECTABLE_RECTS` is cleared per row.

The fixes add no new correctness or security problems. What remains is Info only: IN-01 was
only partly fixed, two small gaps in the new tests and guard, and the two Info items that
were deliberately left (IN-03, IN-04 from the previous review, now IN-04 and IN-05).

## Info

### IN-01: The enabled branch's label id still depends on the parent's auto-id counter

**File:** `src/overlay/widgets.rs:508`
**Issue:** The fix report says IN-01 is folded in ("`id` is now used in both branches").
`UiBuilder::id_salt(id)` creates `IdSource::Child`. egui then sets
`unique_id = parent.id.with(id).with(parent.next_auto_id_salt)` (`ui.rs:254-255`), and the
label's widget id comes from that unique id. In editable rules the label id therefore still
depends on how many widgets the parent created before it, and it differs from the
read-only branch's id (`Ui::new(.., id, ..)`). The effect is small: a text selection is
keyed on label ids, so removing an entry above shifts the ids of the entries below it.
Every caller already passes an absolute, unique id.
**Fix:** Use the explicit form, so that both branches use the given id and nothing else:
```rust
let mut child = ui.new_child(egui::UiBuilder::new().id(id).max_rect(rect));
```

### IN-02: The read-only guard exempts a widget by rect equality alone

**File:** `src/overlay/rule_list.rs:2072`
**Issue:** `selectable.contains(&w.rect)` exempts *any* enabled interactive widget whose
rect matches a registered selectable rect. That includes a focusable control drawn exactly
over the text, which would break the `focused().is_none()` Ctrl+V gate. This is much
tighter than the old sense-only exemption, but the guard no longer checks that the exempt
widget cannot take focus.
**Fix:** Check both conditions:
`if w.enabled && selectable.contains(&w.rect) && !w.sense.is_focusable() { .. }`. Or record
`response.id` in `SELECTABLE_RECTS` and match on `w.id`.

### IN-03: The "entry is cut" assertion in the WR-01 regression test does not prove the cut

**File:** `src/overlay/widgets.rs:1905`
**Issue:** `string_list_cut_entry_shows_one_tooltip` asserts
`label.width() < 460.0, "entry is cut"`. Any label inside a 460pt screen passes this
check. If the entry were ever *not* elided, egui would add no tooltip of its own, so the
"exactly one tooltip" assertion would pass without testing the double-tooltip case. Today
the 120-character string is certainly cut, so this is a robustness gap, not a false pass.
**Fix:** Compare with the uncut width, for example
`assert!(label.width() < ui.fonts(|f| f.layout_no_wrap(long.clone(), regular(15.0), pal::VALUE)).size().x)`.
Or, simpler, assert `label.max.x <= 460.0 - 24.0 - 12.0` (the text width `string_list`
reserves).

### IN-04: Tooltip hover target shrank from the whole row to the text (carried over, deliberately left)

**File:** `src/overlay/widgets.rs:570-571`
**Issue:** This is still the case. The full-name tooltip is on the label's text rect only,
so hovering the empty space between a short entry and its X shows no tooltip. The row
used to show the tooltip on its whole 28pt height. The label now also takes clicks (its
`click_and_drag` sense).
**Fix:** Note the behaviour change in the phase summary, or also attach the tooltip to the
row's `allocate_exact_size(.., Sense::hover())` response.

### IN-05: The drag/copy test helper exists three times (carried over, deliberately left)

**File:** `src/overlay/widgets.rs:1666` (`drag_copy`), `src/overlay/body.rs:4196`
(`drag_copy_with`), `src/overlay/rule_list.rs:3620` (inline loop in
`economy_entry_is_selectable`)
**Issue:** This is still the case. The same press / drag / release / Copy sequence is copied
three times.
**Fix:** Move it to one `#[cfg(test)] pub(crate)` helper in `widgets.rs`.

---

_Reviewed: 2026-12-11_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
