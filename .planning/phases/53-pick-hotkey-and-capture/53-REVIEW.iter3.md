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
  critical: 0
  warning: 2
  info: 2
  total: 4
status: issues_found
---

# Phase 53: Code Review Report (re-review after fixes)

**Reviewed:** 2026-12-06
**Depth:** standard (diff against `2eaa35a`; focus on fix commits `82c5481..7237ce8`)
**Files Reviewed:** 12
**Status:** issues_found

## Summary

I re-checked each fix from the previous review against the code it touches.

**Fixes that hold:**
- **CR-01.** `AwaitCopy` now reads the sequence before and after the clipboard text. It
  accepts the text only when the two match, and stores the post-read value as `ours`. A read
  taken part-way through the game's write is now `Waiting`. The timeout path still restores,
  because `ours` is set. `classify_read`'s `before == baseline` check is unreachable (see IN-02)
  but harmless.
- **WR-01.** Both branches of `capture_live_press` now go through `commit_captured`. Pressing
  the capturing row's own live chord with no conflict still clears the edit through
  `set_slot_chord`, as before.
- **WR-03.** `restore_freed` clears `live` and sets `failure` for each lost chord, and the
  refusal no longer claims a lost chord "still works". `run_apply` now refreshes the tray on
  refusals too.
- **WR-04.** `run_quit_next_frame` defers through `quit_after_apply`, and `run_deferred_quit`
  runs at the top of the next frames.
- **IN-01, IN-04, IN-05.** All three are correct. The CLAUDE.md reason text is updated.

**Fixes that are incomplete:**
- **WR-02.** The fix only reaches the bytes Apply writes. The in-memory `Settings` keeps the
  stale text, and the next whole-file settings save writes the collision back to disk.
- **WR-05.** The fix makes the dead pick chord visible at start-up. After Show / hide moves off
  Ctrl+Shift+F and is applied, the Pick item row looks normal, but no chord is registered.

IN-02 and IN-03 from the previous review were left as decided and are not raised again.

## Warnings

### WR-01: The WR-02 fix is undone by the next whole-file settings save

**File:** `src/overlay/app.rs:732`, `src/overlay/app.rs:2299-2308`, `src/settings.rs:544-553`
(callers `src/overlay/app.rs:1925`, `2068`, `2123`)

**Issue:** `keep_saved_chords_apart` rewrites the other key only in `Prepared`'s settings
bytes. `commit` still reports `hotkey_saved` / `pick_saved` from `s.chord` / `s.pick`, so the
extra key is never reported. As a result, `run_apply` updates only the pending key in
`self.settings`. The other key keeps its stale text, for example `hotkey: "Ctrl+Alt+K"`.

`settings::save` serialises the whole `Settings` struct, including `hotkey` and
`pick_hotkey`. It runs from `adopt_settings` (filter pick, Browse), `remember_open_filter` and
`save_view_setting` (the "Reload filter in game after Apply" toggle). This is the scenario from
the previous review:

1. Saved `hotkey` Ctrl+Alt+K was in use at start-up, so Show / hide runs on Ctrl+Shift+Z.
2. The user sets Pick item to Ctrl+Alt+K and applies.
3. Disk now holds `{"hotkey":"Ctrl+Shift+Z","pick_hotkey":"Ctrl+Alt+K"}`, which is correct.
   Memory still holds `hotkey = "Ctrl+Alt+K"`, `pick_hotkey = "Ctrl+Alt+K"`.
4. The user flips the reload toggle or picks another filter. `settings::save` writes
   `{"hotkey":"Ctrl+Alt+K","pick_hotkey":"Ctrl+Alt+K"}`.
5. On the next launch, load drops `pick_hotkey` with the `is the same as hotkey` warning. The
   pick chord the user applied is silently replaced by Ctrl+Shift+F.

This is the same outcome WR-02 was meant to prevent; it now just needs one ordinary click
first. The stale memory value also keeps `saved_chord_stale(Toggle)` true after the disk was
fixed, so Reset stays live for a reason that no longer holds.

The new test, `a_pending_chord_equal_to_the_other_keys_stale_text_also_writes_the_other_key`,
only reads the file right after `commit`, so it cannot catch this.

**Fix:** Report every chord key actually written, and adopt those keys into `self.settings`.
For example, have `Committed` carry the rendered pair:

```rust
// apply_all::commit, after the settings write
let saved_pair = settings_part.as_ref().map(|s| settings::saved_chords(&s.new));
// ... Committed { ..., saved_pair }

// app.rs run_apply, on success
if let Some((t, p)) = saved_pair {
    self.settings.hotkey = t.map(|c| c.text());
    self.settings.pick_hotkey = p.map(|c| c.text());
    self.settings.hotkey_invalid = false;
    self.settings.pick_hotkey_invalid = false;
}
```

Keep `hotkey_saved` / `pick_saved` as they are, because they drive `finish_swap_all`. Add an
app-level test that applies, then calls `set_reload_after_apply(false)`, then checks
`settings::saved_chords` on the file.

### WR-02: After Show / hide moves off Ctrl+Shift+F, the pick chord stays unregistered while its row looks normal

**File:** `src/overlay/hotkey.rs:172-180` (`place`), `src/overlay/hotkey.rs:458-466`
(`begin_swap_all`), `src/overlay/app.rs:3245-3256` (`slot_row_view`)

**Issue:** This starts from the WR-05 state: saved `hotkey` is Ctrl+Shift+F and there is no
`pick_hotkey`. The pick slot has `live = None`, `shown = Ctrl+Shift+F`, and
`failure = SAME_AS_TOGGLE`. The new warning tells the user to pick another chord in Config,
and the natural response is to move Show / hide instead, for example to Ctrl+Alt+K:

1. A Show / hide capture sets only the toggle's pending chord. The Pick item row now reads
   `Ctrl+Shift+F` in the Rest colour, because the same-as-toggle check compares against the
   effective toggle. The WR-05 test pins this: "gives the pick row its chord back".
2. On Apply, `prepared.pick_hotkey()` is `None`, so `begin_swap_all(Some(Ctrl+Alt+K), None)`
   registers only the toggle. `finish_swap_all` unregisters Ctrl+Shift+F, and nothing
   registers it for the pick.
3. The Pick item row keeps showing `Ctrl+Shift+F` as if it were live. A press of Ctrl+Shift+F
   does nothing, and the status line says nothing. The tray's failure line still says the
   chord is unavailable because it is the same as show / hide, which is now false.

Picking only starts working after a relaunch, or if the user happens to re-capture
Ctrl+Shift+F or press Reset on the Pick item row.

**Fix:** When an Apply moves the toggle off the pick slot's shown chord and the pick has no
live chord, also try to register the pick's shown chord in the same swap. For example, in
`apply_everything` before `begin_swap_all`:

```rust
let new_pick = new_pick.or_else(|| {
    let shown = hotkey.shown_of(Slot::Pick)?;
    (hotkey.live_of(Slot::Pick).is_none()
        && hotkey.live_of(Slot::Toggle) == Some(shown)
        && new_hotkey.is_some_and(|t| t != shown))
    .then_some(shown)
});
```

This makes the exchange path free and retake the chord. Write it only if the registration
succeeds, or leave `pick_hotkey` absent, since that already means Ctrl+Shift+F. If a retry is
not wanted, keep the row in the reject state while `hotkey.live_of(Slot::Pick)` is `None`
because of `SAME_AS_TOGGLE`, rather than switching it on the effective toggle.

## Info

### IN-01: A tray Quit during the WR-04 wait cannot be cancelled

**File:** `src/overlay/app.rs:2893-2903` (`run_quit_next_frame`), `src/overlay/app.rs:2843-2866`
(`request_quit`)

**Issue:** "Quit without applying" chosen during a pick sets `quit_after_apply` while the edits
are still unapplied. If another quit request arrives in that window of up to about 1.5 s (a
second tray Quit, or `ff --quit`), `request_quit` opens the Unapplied changes popup again. If
the user then picks **Cancel**, the `CloseConfirm` arm does not clear `quit_after_apply`, so the
process exits as soon as the pick lands. This is unlikely to happen, but a Cancel that does not
cancel is wrong.

**Fix:** Clear `quit_after_apply` in the `CloseConfirm` arm. Alternatively, have
`request_quit` return early when `quit_after_apply` is already set.

### IN-02: `classify_read`'s `before == baseline` arm is unreachable from `WinSink`

**File:** `src/overlay/chat.rs:241-246`, `src/overlay/chat.rs:628-639`

**Issue:** The only caller already checks `seq != baseline` before calling. The arm matters only
for direct calls such as the unit test. It is harmless; this note only exists so nobody relies
on the arm as the guard.

**Fix:** None needed. Optionally note in the doc comment that callers pre-check.

---

_Reviewed: 2026-12-06_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
