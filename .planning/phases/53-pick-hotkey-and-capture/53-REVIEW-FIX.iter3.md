---
phase: 53-pick-hotkey-and-capture
fixed_at: 2026-12-06T00:00:00Z
review_path: .planning/phases/53-pick-hotkey-and-capture/53-REVIEW.md
iteration: 2
findings_in_scope: 2
fixed: 2
skipped: 0
status: all_fixed
---

# Phase 53: Code Review Fix Report

**Fixed at:** 2026-12-06
**Source review:** .planning/phases/53-pick-hotkey-and-capture/53-REVIEW.md
**Iteration:** 2

**Summary:**
- Findings in scope: 2 (WR-01, WR-02 of the re-review)
- Fixed: 2
- Skipped: 0
- Info item also fixed (simple and safe): IN-01. IN-02 needs no
  change (the reviewer says so).

Gate: `cargo fmt --check` passes and the full `cargo test --locked`
passes (lib: 2005 tests).

## Fixed Issues (iteration 2)

### WR-01: The WR-02 fix is undone by the next whole-file settings save

**Files modified:** `src/overlay/apply_all.rs`, `src/overlay/app.rs`
**Commit:** 75e9b7e
**Applied fix:**
- `Committed` gains `saved_pair`: the usable `hotkey` / `pick_hotkey`
  chords of the settings bytes the commit wrote
  (`settings::saved_chords`). This includes a key written only by
  `keep_saved_chords_apart`.
- `AllResult` carries it to `run_apply`. On success, every chord key
  that is present is adopted into `self.settings`, and its `*_invalid`
  flag is cleared. `hotkey_saved` / `pick_saved` are unchanged, so
  `finish_swap_all` still works as before.

New app-level test:
`a_later_settings_save_keeps_the_chord_key_apply_wrote_to_keep_them_apart`.
It sets up a stale saved `hotkey` Ctrl+Alt+K, sets Pick item to
Ctrl+Alt+K, and applies. It then checks the in-memory text, checks
that `saved_chord_stale(Toggle)` is false, calls
`set_reload_after_apply(false)`, and checks that the file still holds
(Ctrl+Shift+Z, Ctrl+Alt+K).

### WR-02: After Show / hide moves off Ctrl+Shift+F, the pick chord stays unregistered

**Files modified:** `src/overlay/hotkey.rs`, `src/overlay/app.rs`,
`CLAUDE.md`
**Commit:** 4a6ac2d
**Applied fix:** I added `HotkeyRuntime::retake_pick`. After a
finished swap, a pick slot with no live chord whose failure is "the
same as show / hide" registers its shown chord, provided Show / hide
no longer holds it.
- On success the chord becomes live and the failure is cleared.
- On failure the slot keeps the reason (for example "in use by another
  app"), so the tray and the failure line stay truthful, and a status
  sentence is returned.

`apply_everything` calls it right after `finish_swap_all`. It appends
" Pick item is now Ctrl+Shift+F." or the failure sentence to the
outcome. The tray refreshes through the existing tooltip-changed
check in `run_apply`.

This retry is best effort. It never refuses or rolls back the user's
Show / hide edit. `pick_hotkey` stays absent, which already means
Ctrl+Shift+F. The CLAUDE.md `ff-settings.json` row notes the behaviour.

Tests:
- `moving_show_hide_off_the_pick_chord_registers_it_for_the_pick`:
  checks the register / unregister order, the tooltip, and that a
  second call does nothing.
- `a_retaken_pick_chord_grabbed_by_another_app_names_the_reason`
- `applying_show_hide_off_the_pick_chord_makes_the_pick_row_work` (app
  level): checks the live chords, the row caption, the outcome text,
  and that the file holds only `hotkey`.

Status: fixed, requires human verification. This is state-handling
logic, and the real `global-hotkey` registrar is only exercised
manually.

## Info Item Fixed (outside scope)

### IN-01: A tray Quit during the WR-04 wait cannot be cancelled

**Files modified:** `src/overlay/app.rs`
**Commit:** c54ee5e
**Applied fix:** The Quit popup's `CloseConfirm` arm now clears
`quit_after_apply` as well. A Cancel on a popup reopened while a
"Quit without applying" waits for a pick now really cancels. New test:
`cancel_on_a_second_quit_popup_drops_a_quit_waiting_for_a_pick`.

## Iteration 1 (summary)

All six in-scope findings were fixed. Three Info items were fixed in
addition.

| ID | Commit | Fix |
|----|--------|-----|
| CR-01 | 82c5481 | `AwaitCopy` reads the clipboard sequence before and after the text. It accepts the text only when the sequence did not move (`classify_read`). |
| WR-01 | 35e79a2 | The capturing row's own live chord goes through `commit_captured` (the "Same as …" check). |
| WR-02 | 0702519 | `keep_saved_chords_apart` writes the other key when its stale text equals the pending chord. In iteration 2 the in-memory settings follow it (WR-01 above). |
| WR-03 | f4358b9 | `restore_freed` drops a chord it cannot retake from `live`. The refusal no longer says it "still works", and the tray refreshes on refusals. |
| WR-04 | 9b613d1 | "Quit without applying" waits for a pick in flight (`run_quit_next_frame`). |
| WR-05 | 21995a6 | Start-up warns when the pick has no free chord, and the row reads `Same as Show / hide`. In iteration 2 an Apply that moves Show / hide off the chord registers the pick (WR-02 above). |
| IN-01 | 7237ce8 | The busy reload reason also covers a pick in flight. |
| IN-04 | 2a76bc2 | `run_pick` maps a missing text to `NothingCopied`. |
| IN-05 | 200c86a | The pick button rect is forgotten when the row is not drawn. |

IN-02 and IN-03 of the first review were left for the author, as
decided then.

---

_Fixed: 2026-12-06_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 2_
