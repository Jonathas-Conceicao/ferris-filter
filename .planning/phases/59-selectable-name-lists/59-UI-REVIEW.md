# Phase 59 — UI Review

**Audited:** 2026-12-11
**Baseline:** 59-UI-SPEC.md (approved design contract)
**Screenshots:** not captured (code-only audit; the selection state cannot be shown in a screenshot, and the layout change is covered by headless egui tests)

---

## Pillar Scores

| Pillar | Score | Key Finding |
|--------|-------|-------------|
| 1. Copywriting | 4/4 | No new copy; existing tooltips preserved, the leftover-class tooltip is still editable-only |
| 2. Visuals | 3/4 | Leftover-class slots grew to 24pt and shifted ~3pt down; cursor and selection unverified visually |
| 3. Color | 3/4 | Text colours unchanged; selection uses the skin Visuals by inheritance, not asserted by any test |
| 4. Typography | 4/4 | `regular(15.0)`, `pal::VALUE` / `pal::MUTED` and the one-row cut are all unchanged |
| 5. Spacing | 3/4 | `ROW_H`, the 8pt inset and the X rect are kept; the leftover line gains an unspecified 24pt slot and wrap width |
| 6. Experience Design | 3/4 | Inert read-only guard and no-edit tests are strong; the I-beam/arrow cursor contract, the multi-entry rule and Ctrl+V gating are untested |

**Overall: 20/24**

---

## Top 3 Priority Fixes

1. **The cursor contract is not verified** (WARNING) — the spec requires an I-beam over entry text and leftover classes and an arrow over the X and free row space. No test asserts `CursorIcon::Text`, and the read-only branch builds a fresh `Ui`, so the cursor behaviour there depends on egui internals. Fix: add a headless test that hovers the label, the X and the row gap, in editable and read-only rules, and checks `platform_output.cursor_icon`. Otherwise, make it a named manual check.
2. **The leftover-class layout changed beyond the contract** (WARNING) — the spec says the `horizontal_wrapped` line with `item_spacing (4,4)` is kept. The fixes (CR-01, WR-04) added a 24pt-tall slot, a text-centring offset and a wrap width of `width - 24 - spacing`. The result is that each leftover chip row is about 3pt taller and the first entry sits about 3pt lower than before, which contradicts "visual result identical apart from cursor and selection". Fix: confirm this visually with `--screenshot --expand` on a rule with 3 or more leftover classes (the REVIEW-FIX report itself flags it as needing human verification). Then either accept it and amend the UI-SPEC, or tighten the slot to the text height and put the X on the text baseline.
3. **Selection is never checked against the skin colours, and the read-only dimming is unchecked** (WARNING) — the fresh read-only `Ui` copies the style and opacity, so the selection highlight and dimming should match, but no test or screenshot proves it. Fix: do the manual checks 1 and 3 from 59-02-SUMMARY, and add a pixel or colour assertion for the selection `bg_fill` (200,162,90,70) if cheap.

---

## Detailed Findings

### Pillar 1: Copywriting (4/4)
- No new strings were added. In `src/overlay/body.rs` (`class_picker`), the leftover-class tooltip "Not in config.json's class list; kept as written." is attached only when `ui.is_enabled()`, so read-only rows get no new tooltip. This matches the spec.
- `string_list` keeps `on_hover_text(item)`. WR-01 removed the duplicate egui elided tooltip (`show_tooltip_when_elided(false)`), and `string_list_cut_entry_shows_one_tooltip` proves exactly one tooltip.
- The previous `on_disabled_hover_text` is gone, because the label is in an enabled `Ui` in the read-only case. The test confirms the full name still shows there.

### Pillar 2: Visuals (3/4)
- Good: the label rect ends before the remove X (tested), so the X keeps its clicks. A plain click does nothing (`selecting_a_list_entry_does_not_edit`). The drag handle and scroll are unaffected.
- Good: CR-01 fixed the per-entry downward drift. `leftover_selection` asserts a shared centre line (under 0.5pt) over 4 entries, both editable and read-only.
- Finding: the fix moves the first entry about 3pt down and makes every slot at least 24pt tall (`body.rs` ~2215). This is a visible change that the spec disallowed. It is not a blocker, but it needs a visual check.
- Finding: the I-beam cursor is unverified. The Label inherits egui's selectable-label cursor, but the read-only child is a hand-built `egui::Ui`, so the cursor behaviour there is not guaranteed.
- Not captured: no screenshot evidence for gold selection or dimmed economy text.

### Pillar 3: Color (3/4)
- Text colours are unchanged: `pal::VALUE` for entries (via the galley colour) and `pal::MUTED` for leftover classes (`LayoutJob::simple`).
- Selection colour is inherited from the skin Visuals (`src/skin/widgets.rs:1953-1954`), with no custom colour added, as the spec requires.
- Risk: in the read-only branch the galley colour is baked in and `set_opacity(ui.opacity())` applies the 0.6 dimming. This should look as dim as before, but nothing verifies it (spec: dimming "not added or removed"). No hard-coded colours were added.

### Pillar 4: Typography (4/4)
- The sizes are unchanged: `regular(15.0)`. The entries keep `max_rows = 1` and `break_anywhere`. WR-04 restores the pre-phase wrapping for leftover names. No new sizes or weights.

### Pillar 5: Spacing (3/4)
- Kept as the spec requires: `ROW_H 28`, the 8pt text inset, the 24x24 X, `item_spacing.y = 0`, and the leftover line's `(4,4)` spacing.
- Deviation: the leftover slot is `max(text h, 24)` and the wrap width is `ui.max_rect().width() - 24 - item_spacing.x`. This is reasonable, but it is not in the contract. On a very narrow card `.max(20.0)` clamps the width, which could cause overflow. No test covers that edge.

### Pillar 6: Experience Design (3/4)
- Strong: read-only integrity. `economy_browse` now counts only rects that `selectable_text` registered as selectable (WR-05, 12 expected) and flags any other enabled widget. `economy_entry_is_selectable` proves a copy with no actions, no popup, no focus and no dirty state. `selectable_text_in_invisible_ui_is_inert` covers the sizing and invisible passes (WR-02).
- Strong: the spike test shows a plain selectable Label in a disabled `Ui` copies nothing, so the design choice is justified.
- Gap: Ctrl+V gating. The spec says a selection must not count as a focused text field. The tests assert `memory.focused() == None`. There is no end-to-end test that Ctrl+V still opens the picker with a live selection (manual check 6 in 59-02-SUMMARY).
- Gap: egui 0.36.1 has no built-in right-click Copy menu, so the spec's "context menu Copy" is satisfied by Ctrl+C only. Discoverability is limited, and the summary records this as a decision.
- Gap: the spec's multi-entry selection is left at egui defaults and is untested. This is acceptable, since the spec says "only if free".
- No BLOCKER-class defects found.

---

## Files Audited
- src/overlay/widgets.rs (`selectable_text`, `string_list`, test helpers)
- src/overlay/body.rs (`class_picker` leftover classes and tests)
- src/overlay/rule_list.rs (`economy_browse` guard, `economy_entry_is_selectable`)
- src/skin/widgets.rs (selection Visuals, lines 1944-1954)
- 59-UI-SPEC.md, 59-01/02-SUMMARY.md, 59-REVIEW-FIX.md

Registry audit: not applicable (no shadcn).
