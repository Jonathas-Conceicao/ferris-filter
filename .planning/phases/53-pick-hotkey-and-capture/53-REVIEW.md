---
phase: 53-pick-hotkey-and-capture
reviewed: 2026-12-06T00:00:00Z
depth: standard
files_reviewed: 8
files_reviewed_list:
  - src/overlay/app.rs
  - src/overlay/app/picker_glue.rs
  - src/overlay/apply_all.rs
  - src/overlay/chat.rs
  - src/overlay/config_state.rs
  - src/overlay/config_view.rs
  - src/overlay/hotkey.rs
  - src/settings.rs
findings:
  critical: 0
  warning: 0
  info: 2
  total: 2
status: clean
---

# Phase 53: Code Review Report (iteration 3, final re-review)

**Reviewed:** 2026-12-06
**Depth:** standard (diff against `2eaa35a`; focus on `75e9b7e`, `4a6ac2d`, `c54ee5e`)
**Files Reviewed:** 8
**Status:** clean

## Summary

I traced the three latest fixes through the Apply, rollback and quit paths. All three hold,
and none of them changes the two-chord swap or rollback behaviour. The related lib tests pass
(`cargo test --lib -- quit hotkey pick retake saved`: 219 passed).

**WR-01 (`saved_pair`) is correct.**
- `commit_with` computes `saved_pair` from `settings_part.new`. Those are the final bytes,
  after `keep_saved_chords_apart`. It does so only on the success path, after `write`
  returned `Ok`.
- `run_apply` adopts it only in the `Applied` arm, so a refusal or rollback never touches
  `self.settings`.
- A key that `keep_saved_chords_apart` wrote now reaches memory. The next `settings::save`
  (reload toggle, filter pick, Browse) therefore writes the separated pair. The new test pins
  this.
- I checked whether the adopted pair could ever hold `pick == hotkey`, which load would drop.
  It cannot. When both chords are pending, `begin_swap_all` refuses equal final chords before
  anything is written. When only one is pending, the capture check keeps it different from
  the other row's shown chord, and `keep_saved_chords_apart` writes that shown chord.
- A side effect is benign. A `pick_hotkey` that load dropped as the same as `hotkey` can
  become usable again once Show / hide moves. Memory now mirrors that key, and
  `saved_chord_stale(Pick)` stays true while the session runs on the fallback chord, which
  matches the start-up fallback state.

**WR-02 (`retake_pick`) is correct.**
- It runs only on the success branch, after `finish_swap_all`, so `abort_swap_all` never has
  to undo it.
- It does nothing in these cases:
  - the pick slot is live;
  - the pick slot's failure is anything other than `SAME_AS_TOGGLE`;
  - Show / hide still holds the chord;
  - there is no registrar (inert runtime, or after `release`).
- When the same Apply also carries a pick edit, `finish_swap_all` has already made the pick
  live and cleared the failure, so the call returns `None` and nothing is registered twice.
- The `place` path where a stale saved pick fails to register and falls back onto the toggle's
  chord also ends in `SAME_AS_TOGGLE`. It is retaken the same way and stays consistent with
  `saved_chord_stale`.
- The tray refresh in `run_apply` compares tooltips before and after, so it picks up the
  change.

**IN-01 (Cancel clears `quit_after_apply`) is correct.**
- `CloseConfirm` is reachable only while the popup is open.
- A pending Apply & quit with nothing dirty never reopens the popup, because `request_quit`
  goes to `QuitNow` and then `quit_after_reload`. So the new line cannot drop a quit the user
  still wants.
- Choosing Quit without applying or Apply & quit again re-arms the flag through
  `run_quit_next_frame` or `QuitWhenIdle`, as before.

No Critical or Warning findings remain. The earlier IN-02 (`classify_read`'s unreachable arm)
was left as decided and is not raised again.

## Info

### IN-01: The `saved_pair` adoption copies present keys only, not absent ones

**File:** `src/overlay/app.rs:2326-2337`
**Issue:** The previous review suggested mirroring the written pair exactly:
`self.settings.hotkey = t.map(|c| c.text())`. The fix copies only the keys that are present.
The only time memory can hold a valid key that the written bytes lack is when
`ff-settings.json` was hand-edited during the session, before the Apply's prepare. The next
whole-file save then writes the old key back. That is the existing "memory vs outside edit"
behaviour, not a regression.
**Fix:** Optional. Assign `t.map(|c| c.text())` / `p.map(|c| c.text())` unconditionally,
keeping the `*_invalid` flags as they are when the key is absent.

### IN-02: A failed retake is reported inside a success-coloured outcome

**File:** `src/overlay/app.rs:827-834`
**Issue:** When `retake_pick` returns `Err`, the sentence "Pick item Ctrl+Shift+F could not
be registered: …" is appended to `extras`. That text is shown through `applied_message`, in
the success style. The tray tooltip and the failure line do name the problem, so it is not
hidden, but the status line colour understates it.
**Fix:** Optional. When `retaken` is `Some(Err(_))`, show the outcome as a warning, as the
other "applied, but …" cases do.

---

_Reviewed: 2026-12-06_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
