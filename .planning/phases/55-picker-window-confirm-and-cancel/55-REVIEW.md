---
phase: 55-picker-window-confirm-and-cancel
reviewed: 2026-12-07T02:14:05Z
depth: standard
files_reviewed: 15
files_reviewed_list:
  - src/item_icons/base_dictionary.rs
  - src/item_icons/mod.rs
  - src/overlay/app.rs
  - src/overlay/app/picker_glue.rs
  - src/overlay/app/picker_host.rs
  - src/overlay/mod.rs
  - src/overlay/picker_view.rs
  - src/overlay/rule_list.rs
  - src/overlay/rules.rs
  - src/overlay/screenshot.rs
  - src/overlay/win.rs
  - src/picker/session.rs
  - src/skin/palette.rs
  - src/skin/window.rs
  - tests/picker_icon_dictionary.rs
  - tests/picker_session.rs
findings:
  critical: 0
  warning: 5
  info: 4
  total: 9
status: issues_found
---

# Phase 55: Code Review Report

**Reviewed:** 2026-12-07T02:14:05Z
**Depth:** standard
**Files Reviewed:** 15 (plus tests)
**Status:** issues_found

## Summary

Reviewed the diff `3732214..HEAD` for `src` and `tests`: the icon pack as base
dictionary, the picker flow glue (open / edit / cancel / confirm), the picker host
(immediate viewport + raw Win32 show/hide), the picker view, the locked rule row and
scroll memory, the Win32 wrapper rename, and the `--pick-*` screenshot flags.

The session/epoch model is careful and the cancel path is byte-exact. No blockers found.
The weak spots are where the flow trusts something that is not quite true. The "other
changes" count resets after any chip edit. The picker window can end up under the
docked overlay at common DPI. Escape in the name field drops the whole pick. A pick
that lands right after a Revert/Reload is refused instead of opening. An OS close of the
picker viewport is not cancelled, so the host can keep a stale handle.

## Warnings

### WR-01: "Also applies N other changes" stops counting edits made during the pick after the next chip change

**File:** `src/overlay/app/picker_glue.rs:537` (with `src/picker/session.rs:251-255`)
**Issue:** `pick_other_changes` counts rule edits as
`started_with_rules_edited || session.others_touched(working)`. `others_touched` is
`!untouched`, and `untouched` compares the document against `last_text` / `last_ids`.
Every successful `sync` (any chip, rarity, style or name edit) sets these again
(`session.rs:236-238`). So after the user edits another rule during the pick (for
example disabling it) and then changes a chip, `others_touched` is false again. The
Confirm tooltip then drops the "Also applies 1 other change" line, but Confirm still
writes that edit to disk. The new test `others_touched_mirrors_outside_edits` pins this
behaviour. The disclosure meant to warn that Confirm writes more than the pick is wrong
in the common case.
**Fix:** Count rule edits from what Confirm actually writes besides the pick. The
session's `before` snapshot already is "the document without the picked rule, every
other edit kept". Expose a check that compares it with the applied text:
```rust
// PickSession
pub fn others_pending(&self, wf: &WorkingFilter) -> bool {
    !self.untouched(wf) || self.before.doc.serialize() != wf.applied_text()
}
// picker_glue.rs
if flow.session.others_pending(working) { n += 1; }
```
This also makes `started_with_rules_edited` unnecessary. It now overcounts when the
pre-pick edits are undone during the pick.

### WR-02: Picker is centred on the monitor and overlaps the docked overlay at 125%+ DPI; a click on the overlay covers it

**File:** `src/overlay/app/picker_host.rs:102-106`, `src/skin/window.rs:57-69`
**Issue:** `placement()` centres the 520pt-wide picker on the work area. The root window
is docked flush left and is `shell::WIDTH` = 660pt wide. On a 1920px monitor at 125%
(1536pt wide) the picker starts at x = 508pt. At 150% it starts at x = 380pt. Both
windows are unowned `HWND_TOPMOST`. Clicking anywhere in the root window (the user is
encouraged to keep using the RULES tab, which shows the locked row) activates the root
and raises it above the picker. That hides the left part of the picker, including its
chip column. Nothing raises the picker again until a hide/show cycle.
**Fix:** Make the picker an owned window of the root (`SetWindowLongPtrW(GWLP_HWNDPARENT,
root)`), so Windows always keeps it above its owner. Or place it in the work area to the
right of the dock: centre it on the rect `[dock.right, work.right]` and fall back to the
whole work area only when it does not fit.

### WR-03: Escape while typing a rule name cancels the whole pick

**File:** `src/overlay/picker_view.rs:221-231`
**Issue:** Enter is ignored while the name field has focus (`!name_focused`), but Escape
is not. A user who presses Escape to leave the name field (the usual meaning in this UI,
since the RULES search box treats Escape as "clear") deletes the picked rule. That also
throws away every chip, rarity and style choice. The two keys are handled
inconsistently, and the destructive one has no guard.
**Fix:**
```rust
if esc && !popup_open && !name_focused {
    out.cancel = true;
}
```
With this, Escape in the field only leaves the field (egui's TextEdit drops focus), and a
second Escape cancels.

### WR-04: A pick landing in the frame after Revert/Reload is refused instead of opening

**File:** `src/overlay/app.rs:4437-4438`, `src/overlay/app/picker_glue.rs:354-368`
**Issue:** In each frame `poll_pick` runs before `pick_frame_check`. Revert, Reload,
Overwrite and filter switch all run later in the frame (UI / popups), so the flow they
kill is still `Some` at the start of the next frame. If a copy job lands in that frame,
`open_pick` takes the "replace" branch. `flow.session.sync` then returns
`SESSION_ENDED_REASON`, the new item is reported as a warning and dropped, and
`pick_frame_check` then ends the flow with "Pick ended". The user pressed the pick
hotkey on a fresh item and gets two failure messages and no picker. The copy worker
takes hundreds of milliseconds, so this window is reachable.
**Fix:** In `open_pick`, treat a dead session as no session:
```rust
if self.pick.flow.as_ref().is_some_and(|f| {
    !self.working.as_ref().is_some_and(|w| f.session.is_live(w))
}) {
    self.end_pick();
}
```
Or call `self.pick_frame_check()` before `self.poll_pick(..)`.

### WR-05: The picker viewport's OS close request is never cancelled; a refused Cancel leaves a stale HWND

**File:** `src/overlay/app/picker_host.rs:188-204`, `216-244`
**Issue:** `close_requested()` (Alt+F4 on the focused picker) is mapped to
`out.cancel` but no `ViewportCommand::CancelClose` is sent. If egui/eframe tears the
viewport down, the next `show_viewport_immediate` creates a new OS window, which egui
shows itself. `picker_host.window` still holds the destroyed HWND and `shown` is still
true. The new window never gets the tool/topmost style or placement from
`show_tool_noactivate`, and later `hide_window` calls go to a dead (possibly reused)
handle. The state ends up like this when `pick_cancel` returns
`CancelOutcome::Refused`: the flow stays open and the window is recreated. The module
doc says the viewport is "never ... closed with egui viewport commands", but nothing
here stops the OS from closing it.
**Fix:** Inside the viewport closure, when `close_requested()` is true, call
`ui.ctx().send_viewport_cmd(egui::ViewportCommand::CancelClose)` and let the
`out.cancel` path decide. Also re-validate the cached handle each frame, for example
with `IsWindow`, or re-find it by title when `window_is_visible` disagrees with `shown`.

## Info

### IN-01: Confirm uses the gate computed before the same frame's edits

**File:** `src/overlay/app/picker_host.rs:125`, `248-276`
**Issue:** `confirm` (enabled + spec match) is computed before the view runs.
`apply_picker_output` applies the frame's edits and then Confirm using that earlier
verdict. If one frame both changes a chip or style into a refused spec (`sync_error`
set) and presses Enter or Confirm, the Apply writes the last good rule, not what the
chips now show.
**Fix:** After the edits, recompute `self.pick_confirm_view(preflight)` and gate
`pick_confirm` on the fresh `enabled`.

### IN-02: Dead state and dead Win32 helpers

**File:** `src/overlay/app/picker_host.rs:55,210`, `src/overlay/win.rs:505,566,580,586`
**Issue:** `PickerHost::focused` is written every frame and read only by a test.
`window_ex_style`, `window_rect_px`, `window_is_visible` and `foreground_is` have no
caller outside `win.rs` now that the spike is gone. They are `pub`, so the compiler
does not flag them.
**Fix:** Remove them, or mark them `#[cfg(test)]` if tests need them.

### IN-03: A second pick does not bring back the RULES tab

**File:** `src/overlay/app/picker_glue.rs:354-368`
**Issue:** Only the first pick sets `self.tab = ShellTab::Rules` and clears the query. If
the user moved to Config or typed a search during the pick, a replacing pick leaves the
locked row off screen or filtered out.
**Fix:** Run the `tab` / `query` / `scroll_top` reset in both branches, but keep the
original `restore`.

### IN-04: Placeholder statements in tests to silence unused imports

**File:** `src/overlay/app/picker_glue.rs:633`, `src/overlay/app/picker_host.rs:398`
**Issue:** `let _ = ChordKey::Space;` and `let _ = EntryId::Base;` exist only to use an
import. The assertion in `open_creates_the_pending_rule_as_the_first_row`
(`text.ends_with(&before) || text.contains(before.trim())`) is also loose enough to
pass when the surrounding bytes are reshuffled.
**Fix:** Drop the unused imports. Assert the exact prefix layout, or that cancelling
returns `before`.

---

_Reviewed: 2026-12-07T02:14:05Z_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
