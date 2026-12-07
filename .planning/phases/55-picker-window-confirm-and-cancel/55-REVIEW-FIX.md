---
phase: 55-picker-window-confirm-and-cancel
fixed_at: 2026-12-07T02:28:00Z
review_path: .planning/phases/55-picker-window-confirm-and-cancel/55-REVIEW.md
iteration: 1
findings_in_scope: 9
fixed: 8
skipped: 1
status: partial
---

# Phase 55: Code Review Fix Report

**Fixed at:** 2026-12-07T02:28:00Z
**Source review:** .planning/phases/55-picker-window-confirm-and-cancel/55-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 9 (all; WR-02 excluded by instruction)
- Fixed: 8
- Skipped: 1 (WR-02, deliberately)

Worked in the main checkout on `milestone/v0.8.0-item-picker` (no worktree, as instructed).
`cargo fmt --check` and `cargo test --locked` green at the end. One formatting-only commit
(`d7da47b`, `style(55): cargo fmt the review fixes`) tidies the WR-01 / WR-03 / WR-04 edits.

## Fixed Issues

### WR-01: "Also applies N other changes" stops counting after a chip change

**Files modified:** `src/overlay/rules.rs`, `src/picker/session.rs`, `src/overlay/app/picker_glue.rs`, `tests/picker_session.rs`
**Commit:** 288f777
**Applied fix:** `PickSession::others_touched` replaced by `others_pending`: an edit since the
session's last write counts, otherwise the session's `before` snapshot (the document without
the picked rule, every other edit kept) is compared with the applied text through a new
`WorkingFilter::snapshot_edited`. `PickFlow::started_with_rules_edited` removed. The
integration test that locked in the reset now asserts the edit stays counted across syncs
(during and before the pick); the app test checks the count after a chip edit and that an
edit undone during the pick stops counting.

### WR-03: Escape while typing a rule name cancels the whole pick

**Files modified:** `src/overlay/picker_view.rs`, `CLAUDE.md`
**Commit:** 6a2b77e
**Applied fix:** egui drops focus on Escape in `begin_pass`, before the view runs, so
`has_focus` alone is false on that frame; the guard also checks
`had_focus_last_frame(name_id)`. Escape in the field now only leaves it; a second Escape
cancels. New test `escape_in_the_name_field_only_leaves_the_field` (verified to fail without
the fix). CLAUDE.md picker note updated: "in the Name field Enter does not confirm and Escape
only leaves the field".

### WR-04: A pick landing after Revert/Reload is refused

**Files modified:** `src/overlay/app/picker_glue.rs`
**Commit:** 5ff6013
**Applied fix:** `open_pick` ends a flow whose session is no longer live before choosing the
replace / open branch, so the new item opens a fresh picker with no warning. New test
`a_pick_after_a_revert_or_reload_opens_normally` (Revert and the real `reload()`), verified to
fail without the fix.

### WR-05: OS close of the picker viewport never cancelled; stale HWND

**Files modified:** `src/overlay/app/picker_host.rs`, `src/overlay/win.rs`
**Commit:** 27795df
**Applied fix:** inside the viewport closure a close request sends
`ViewportCommand::CancelClose` and still sets Cancel, so the pick flow decides (a refused
Cancel keeps the same window; a successful one ends the pick and the viewport goes away when
it is no longer shown). New `win::owns_window` (`IsWindow` plus own-process check);
`place_picker` drops a cached handle that fails it and re-finds / re-styles the window.
Not unit-testable headless (needs a real viewport); listed for human UAT below.

### IN-01: Confirm uses the gate computed before the same frame's edits

**Files modified:** `src/overlay/app/picker_host.rs`
**Commit:** d5fb69a
**Applied fix:** after applying the frame's edits, `apply_picker_output` recomputes the
picker-side verdict (`pick_confirm_view(Ok(()))`: sync error, spec match, confirmable) and
ANDs it with the earlier verdict (which carries the Apply preflight). New test
`confirm_after_a_refused_edit_in_the_same_frame_does_nothing`, verified to fail without the fix.

### IN-02: Dead state and dead Win32 helpers

**Files modified:** `src/overlay/app/picker_host.rs`, `src/overlay/win.rs`
**Commit:** dfb77d9
**Applied fix:** removed `PickerHost::focused`, `window_ex_style`, `window_rect_px`,
`window_is_visible`, `foreground_is` (both platform variants), plus the `EX_*` constants and
their compile-time guard, which existed only to read back `window_ex_style`.

### IN-03: A second pick does not bring back the RULES tab

**Files modified:** `src/overlay/app/picker_glue.rs`
**Commit:** 56c7b1e
**Applied fix:** the tab / search / scroll-to-top reset now runs for every pick; a replacing
pick keeps the first pick's restore point. `a_second_pick_replaces_the_pending_rule` extended.

### IN-04: Placeholder statements in tests

**Files modified:** `src/overlay/app/picker_glue.rs`, `src/overlay/app/picker_host.rs`
**Commit:** bb75cb3
**Applied fix:** dropped `let _ = ChordKey::Space;` / `let _ = EntryId::Base;` and the unused
imports; `open_creates_the_pending_rule_as_the_first_row` now asserts the text ends with the
original document and that Cancel returns it byte-for-byte.

## Skipped Issues

### WR-02: Picker centred on the monitor overlaps the docked overlay

**File:** `src/overlay/app/picker_host.rs:102-106`, `src/skin/window.rs:57-69`
**Reason:** not changed by instruction: centring on the game is a locked CONTEXT decision.
Left for human UAT (the overlap at 125%+ DPI and the root raising above the picker on click).
**Original issue:** the 520pt picker centred on the work area overlaps the 660pt left dock at
125%+ DPI, and a click on the root raises it above the unowned topmost picker.

## Notes for human UAT

1. WR-05: with a pick open and the picker focused, press Alt+F4: the pick is cancelled and the
   picker disappears (no orphan or restyled window with a taskbar entry).
2. WR-03: click into the picker's Name field, press Escape: the field loses focus and the pick
   stays; press Escape again: the pick is cancelled.
3. WR-02 (unchanged): check the picker's overlap with the docked overlay at 125% / 150% DPI.

Pre-existing, not touched: a `dead_code` warning for `OverlayApp::hotkey_retry_possible`
(`src/overlay/app.rs`) in the lib test build.

---

_Fixed: 2026-12-07T02:28:00Z_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_
