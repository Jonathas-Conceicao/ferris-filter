---
phase: 53-pick-hotkey-and-capture
reviewed: 2026-12-06T00:00:00Z
depth: standard
files_reviewed: 12
files_reviewed_list:
  - src/overlay/app.rs
  - src/overlay/app/picker_glue.rs
  - src/overlay/apply_all.rs
  - src/overlay/chat.rs
  - src/overlay/chord.rs
  - src/overlay/config_state.rs
  - src/overlay/config_view.rs
  - src/overlay/hotkey.rs
  - src/overlay/mod.rs
  - src/overlay/screenshot.rs
  - src/overlay/win.rs
  - src/settings.rs
findings:
  critical: 1
  warning: 5
  info: 5
  total: 11
status: issues_found
---

# Phase 53: Code Review Report

**Reviewed:** 2026-12-06
**Depth:** standard (diff against `2eaa35a`)
**Files Reviewed:** 12
**Status:** issues_found

## Summary

I reviewed the pick chord end to end: the capture plan and `WinSink` arms in `chat.rs`, the
two-slot `HotkeyRuntime` (startup, `begin/finish/abort_swap_all`, `release`), the pending pick
chord in `ConfigState` / `apply_all`, the `pick_hotkey` settings validation, the slot-aware
capture state machine in `app.rs`, the drain and dispatch, and `picker_glue.rs`.

These parts hold up:
- **One Ctrl+C per press.** `pick_steps()` holds exactly one `Chord(Ctrl, C)`, and
  `execute_pick` never retries.
- **No synthetic key-ups.** `WaitChordUp` only polls `GetAsyncKeyState`.
- **Exchanging the two chords.** The swap frees the old chords before registering, and
  `finish_swap_all` skips the ones it freed, so it does not unregister the chord that was just
  taken over.
- **Quit releases both chords**, and a clean quit or Apply & quit waits for a pick in flight.
- **Event drain.** The receiver is fully drained, and only `Pressed` events of a live chord's
  id do anything.

Defects remain in four places:
- **Clipboard restore race (CR-01).** The "post-copy" sequence value used by the restore guard
  is read before the clipboard text. A copy that lands across that read leaves the user's
  clipboard holding the item text, which the restore was meant to prevent.
- **Duplicate pending chords (WR-01).** Pressing the capturing row's own live chord skips the
  duplicate check. Both rows can then hold the same pending chord, and Apply is refused.
- **Settings write (WR-02).** Apply can write a settings file that the next launch rejects
  with a warning.
- **Quit path (WR-04).** One quit path does not wait for a pick in flight.

## Critical Issues

### CR-01: The pick restore guard compares against a sequence value read before the clipboard text

**File:** `src/overlay/chat.rs:613-636` (the `Step::AwaitCopy` arm of `WinSink::run`)

**Issue:** Each poll does three things in this order:
1. Reads `seq = clipboard_sequence()`.
2. Sets `self.ours = Some(seq)`.
3. Opens the clipboard and reads the text.

The game's copy is `OpenClipboard` / `EmptyClipboard` / one or more `SetClipboardData` /
`CloseClipboard`, and every empty or set increments the sequence. Step 1 can read the sequence
part-way through that write, for example right after `EmptyClipboard`. The game then finishes
and closes the clipboard. Our `OpenClipboard` in step 3 succeeds and reads the complete item
text, so the pick succeeds with `ours` holding the intermediate value.

`RestorePickClipboard` then sees `ours != clipboard_sequence()`. `should_restore_pick` returns
`None`, and the user's text is never put back: their clipboard silently keeps the item text.
This breaks the locked decision "restore the saved text only when … the sequence still equals
the post-copy value". The value used is not the post-copy value.

The window is small, but each press runs about 16 polls against a writer that runs at the same
time. When the race is hit, the user's clipboard content is lost.

**Fix:** Take the sequence after a successful read, and accept the text only when the sequence
did not move during the read:

```rust
let seq = win::clipboard_sequence();
if seq != baseline {
    let text = win::read_clipboard_text(self.owner).ok().flatten();
    let after = win::clipboard_sequence();
    self.ours = Some(after);
    if after == seq && classify_copy(baseline, after, text.as_deref()) == CopyState::Item {
        self.captured = text;
        return Ok(());
    }
    // otherwise keep polling: the clipboard moved while we read it
}
```

## Warnings

### WR-01: Pressing the capturing row's own live chord skips the "Same as …" check and can leave both rows on one chord

**File:** `src/overlay/app.rs:3168-3183` (`capture_live_press`)

**Issue:** If the press is for the slot being captured, the code calls
`set_slot_chord(slot, live)` directly. It does not go through `commit_captured`, so the
duplicate check is skipped. Example:

1. Show / hide is set to `Ctrl+Alt+P`; the Pick item row is still at its default.
2. The Pick item row captures `Ctrl+Shift+Z`. This is allowed, because the effective Show /
   hide chord is now `Ctrl+Alt+P`.
3. The Show / hide row captures again, and the user presses its live `Ctrl+Shift+Z`. The OS
   swallows that key, so it comes in through `capture_live_press(Toggle)`.
4. The Show / hide edit clears, and both rows now show `Ctrl+Shift+Z`.

The same happens in mirror image on the Pick item row. Apply then refuses the whole Apply in
`begin_swap_all` ("… is already the Pick item chord; nothing was applied."), rule edits
included. The `Same as …` caption, which should have caught this at capture time, never
appears.

**Fix:** Send the same-slot path through the same check, for example by calling
`commit_captured(live)` for both branches. `commit_captured` already compares against the
other row's effective chord, then calls `set_slot_chord`, which clears the edit when the chord
equals the base.

### WR-02: Apply can save `hotkey` and `pick_hotkey` as the same chord

**File:** `src/overlay/apply_all.rs:321-345`, `src/settings.rs:470-486`

**Issue:** `render_chords` writes only the slots that have a pending edit and keeps the other
key's bytes as they are. The capture check compares against the other slot's *effective* chord
(pending, else shown). It does not compare against the other slot's *saved* text.

When the other slot's saved chord is stale, the two can collide. Example:
1. The saved `hotkey` `Ctrl+Alt+K` was in use at start-up, so Show / hide runs on
   Ctrl+Shift+Z and the saved `hotkey` stays `Ctrl+Alt+K`.
2. The user sets Pick item to `Ctrl+Alt+K`. This is allowed (shown Show / hide is
   Ctrl+Shift+Z), and it registers if the other app has since let go of it.
3. Apply writes `{"hotkey":"Ctrl+Alt+K","pick_hotkey":"Ctrl+Alt+K"}`.

On the next launch, the load drops `pick_hotkey` with the `is the same as hotkey` warning. The
pick chord the user just applied is silently replaced by Ctrl+Shift+F.

**Fix:** In `prepare`, when one chord is pending and the other slot's saved text equals it,
also write the other slot's current live (or shown) chord. Otherwise, refuse the edit with the
existing `Same as …` caption by comparing against the saved value too.

### WR-03: A failed rollback re-registration is ignored, so the runtime still reports the chord as live

**File:** `src/overlay/hotkey.rs:500-502`, `src/overlay/hotkey.rs:544-553`

**Issue:** During an exchange, `begin_swap_all` unregisters the old chords up front. It
re-registers them on refusal (line 501) and in `abort_swap_all` (line 551), using
`let _ = reg.register(*c)`.

If that re-registration fails, for example because another app grabbed the chord in the
moment it was free, `toggle.live` / `pick.live` still name the chord:
- `slot_for_id` keeps listening for an id that will never fire.
- The tray tooltip says `<chord> to toggle`.
- `failure_line()` reports nothing.

The user is left with no working show / hide chord, and the UI says it works.

**Fix:** When a rollback registration fails, clear that slot's `live`, set
`failure = Some(reason(&err))`, and refresh the tray via `failure_line()`. The overlay can
also add a note to the refusal message, such as "… could not be restored".

### WR-04: "Quit without applying" exits while a pick is still in flight

**File:** `src/overlay/app.rs:4195-4201` (`quit_next_frame`), `src/overlay/app.rs:3248`
(`begin_shutdown`)

**Issue:** `request_quit` and `run_deferred_quit` now wait on `keys_in_flight()`. The
`quit_next_frame` path ("Quit without applying" in the Unapplied changes popup) does not: it
calls `begin_shutdown()` at once.

The popup can open after a pick has started, because the gate only blocks the start. A tray
Quit with edits pending does this. If the user then quits during the roughly 1.5 s that a pick
lasts, the process exits while the worker is between `Chord(Ctrl, C)` and
`RestorePickClipboard`. The user's clipboard is left holding the item text.

This gap already existed for the in-game reload, but the pick makes it newly reachable from a
global hotkey.

**Fix:** In the `quit_next_frame` branch, defer when `self.keys_in_flight()`: set a flag that
`run_deferred_quit` honours, as it already does for `quit_after_apply`.

### WR-05: A saved `hotkey` of Ctrl+Shift+F silently disables the pick, and both rows show the same chord

**File:** `src/overlay/hotkey.rs:172-176` (`place`), `src/overlay/app/picker_glue.rs:181`

**Issue:** A user upgrading with `"hotkey":"Ctrl+Shift+F"` has no `pick_hotkey` key. In
`place`, `wanted == default == other`, so the pick slot gets `failure = SAME_AS_TOGGLE` and
**no warning** is returned. As a result:
- Nothing shows on the status line.
- The Pick item row shows `Ctrl+Shift+F`, the same text as the Show / hide row.
- Every press of the pick chord toggles the overlay instead.

The only clue is the tray tooltip's `unavailable` part. The summary records "no warning" as
deliberate, but the user cannot see that picking is off.

**Fix:** Return a warning for this case, for example "`pick_hotkey` has no free default
(Ctrl+Shift+F is the show / hide chord); pick another in Config", so it reaches the status
line. Also show the Pick item row as unset (its caption, or the reject colour) rather than
repeating the Show / hide chord.

## Info

### IN-01: A pick in flight makes Apply report "a reload is already in progress"

**File:** `src/overlay/app.rs:2311`, `src/overlay/apply.rs:87`

**Issue:** `chat::decide` now receives `keys_in_flight()`. An Apply made during a pick
therefore skips the in-game reload with `REASON_BUSY`, which says "a reload is already in
progress". No reload is running.

**Fix:** Pass a separate reason, or reword it to something like "keys are already being sent
to the game".

### IN-02: "Load a filter first" takes precedence over "not in front"

**File:** `src/overlay/app/picker_glue.rs:100-104`

**Issue:** With no filter loaded, a press from a browser or editor reports `Load a filter first`
rather than `Path of Exile 2 isn't in front`. The decision says a press made elsewhere should
explain that the game is not in front.

**Fix:** Check `game_in_front` / `overlay_in_front` before the `NoFilter` arm, or only report
`NoFilter` when the game is in front.

### IN-03: A Busy press is dropped silently, even while the overlay is hidden

**File:** `src/overlay/app/picker_glue.rs:101`

**Issue:** A popup stays open while the window is hidden. In that state every pick press with
the game in front does nothing, and nothing tells the user why. This follows the locked
decision ("refuses before any key"), but there is no feedback at all.

**Fix:** For `popup` or `folder_dialog`, consider a short notice such as "Close the FerrisFilter
popup first" that reveals the window. Keep the silent drop only for `pick_running`.

### IN-04: Unreachable fallback in `run_pick` maps to a misleading `Failed`

**File:** `src/overlay/chat.rs:482-486`

**Issue:** `take_captured()` returning `None` after `Ok(())` would show
`Could not copy: nothing was copied` instead of the `NothingCopied` notice. It is unreachable
today, because `AwaitCopy` only returns `Ok` after setting `captured`, but it is the wrong
variant.

**Fix:** Use `.ok_or(PickFailure::NothingCopied)`.

### IN-05: `pick_button_rect` is never cleared

**File:** `src/overlay/config_view.rs` (`show_overlay`), `src/overlay/app.rs` (`capture_frame`)

**Issue:** `cfg.pick_button_rect` is only ever set. If a later frame does not draw the row
(`pick_hotkey: None`), the rect from the last drawn frame stays. `capture_frame` then treats a
click in that area as a click on the button. This cannot happen today, because `has_pick()`
does not change during a run.

**Fix:** Set `cfg.pick_button_rect = None` when `pick` is `None`.

---

_Reviewed: 2026-12-06_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
