---
phase: 55-picker-window-confirm-and-cancel
verified: 2026-12-07T00:00:00Z
status: passed
score: 5/5 must-haves verified (code level)
overrides_applied: 0
human_verification:
  - test: "Placement, focus, taskbar/Alt+Tab, DPI 100-200%, second monitor, small monitor"
    expected: "See 55-HUMAN-UAT.md tests 1, 2, 15, 18"
    why_human: "Live viewport over the game cannot be checked headless"
  - test: "In-game reload on Confirm, chord with picker focused, tray Quit, Alt+F4 cancel, WR-02 overlap"
    expected: "See 55-HUMAN-UAT.md tests 6-8, 11-13 and 55-REVIEW-FIX.md notes"
    why_human: "Needs the running game and OS-level input"
---

# Phase 55: Picker Window, Confirm and Cancel - Verification

**Goal:** The user picks an item and confirms or cancels a filter rule built from it, in one flow.
**Status:** human_needed (code delivers the goal; live-game behaviour is deferred to 55-HUMAN-UAT.md)
**Author UAT:** the author's UAT (55-HUMAN-UAT.md) passed on 2026-12-07 (skipped: items 18, second monitor, and 19, Alt+F4).

## Observable Truths

| # | Truth (ROADMAP SC) | Status | Evidence |
|---|---|---|---|
| 1 | A pick reveals RULES with a pending `Picked:` rule at top and a picker with icon, name, chips, summary | VERIFIED | `picker_glue.rs::open_pick`/`open_pick_text`; `picker_view.rs`; screenshot `55-pick-armour.png` shows icon, name in rarity colour, base, chip rows, Style, Name `Picked: Soldier Cuirass`, one-line summary, Confirm/Cancel, with RULES tab ("Rules *") behind |
| 2 | Chip click advances stage and rule changes at once; session closes on Revert/Reload/filter switch/row delete | VERIFIED | `PickEdit::Advance` path in picker_glue; `a_pick_after_a_revert_or_reload_opens_normally`, session-liveness tests pass |
| 3 | Confirm applies all pending edits (+ reload); disabled with reason; refused Apply keeps picker open | VERIFIED (code) / human for in-game reload | `confirm_view` precedence, `confirm_applies_and_ends_the_pick_silently`, `confirm_after_a_refused_edit_in_the_same_frame_does_nothing`; reload needs UAT 6-8 |
| 4 | Cancel (button/Escape/close) removes only the picked rule, byte-identical document, other edits untouched | VERIFIED | `cancel_is_byte_exact_and_restores_the_view`, `cancel_keeps_edits_made_before_and_during_the_pick`, WR-03/WR-05 fixes; viewport close answered with CancelClose then Cancel |
| 5 | New pick replaces in one step; Unapplied popup/tray Quit count it; screenshot mode renders picker from injected text | VERIFIED (code) | `a_second_pick_replaces_the_pending_rule`; pending rule lives in the working filter so it counts as rule edits; `--picker`-item screenshot path in `screenshot.rs` (`pick_item`, `open_pick_text`) produced the five committed PNGs; tray Quit itself is a UAT item (13) |

**Score:** 5/5 verified at code level.

## Requirements Coverage

| ID | Status | Evidence |
|---|---|---|
| PWIN-01 | SATISFIED | Truth 1; panel mode and viewport host (`picker_host.rs`); placement needs UAT |
| PWIN-02 | SATISFIED | Truth 2 |
| PWIN-03 | SATISFIED (reload: UAT) | Truth 3 |
| PWIN-04 | SATISFIED | Truth 4 |
| PWIN-05 | SATISFIED | Truth 5 |
| PWIN-06 | SATISFIED | Screenshot flags + five PNGs |

All six IDs appear in plan frontmatter and REQUIREMENTS.md; none orphaned. (REQUIREMENTS.md traceability table still lists them as "Pending" while the checklist boxes are ticked; update at close-out.)

## Checks Run

- `cargo test --locked` (CARGO_TARGET_DIR temp): lib 2123 passed, 0 failed, 1 ignored; all integration suites pass.
- `--spike-picker` / `spike_picker` no longer present in `src/` (CONTEXT addendum satisfied).
- Screenshot `55-pick-armour.png` inspected: layout as specified.
- No uncommitted tracked changes.

## Anti-Patterns

None blocking found. Noted pre-existing `dead_code` warning (`hotkey_retry_possible`).

## Known Accepted Deviation

WR-02 (picker centred on the game overlaps the 660pt dock at 125%+ DPI; root click may raise above picker) intentionally left per locked CONTEXT decision; a UAT item.

## Human Verification Required

18 items in `55-HUMAN-UAT.md` (placement/focus per DPI, first-frame flash, key handling when unfocused, Confirm + in-game reload, refused Confirm popup order, chord with picker open, tray Quit, Alt+F4, Name-field Escape, small/second monitor, smoothness), plus WR-02 overlap.

## Gaps Summary

No code gaps. Status human_needed solely because the live-game behaviour cannot be checked here.

_Verifier: Claude (gsd-verifier)_
