---
phase: 53-pick-hotkey-and-capture
fixed_at: 2026-12-06T00:00:00Z
review_path: .planning/phases/53-pick-hotkey-and-capture/53-REVIEW.md
iteration: 1
findings_in_scope: 6
fixed: 6
skipped: 0
status: all_fixed
---

# Phase 53: Code Review Fix Report

**Fixed at:** 2026-12-06
**Source review:** .planning/phases/53-pick-hotkey-and-capture/53-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 6 (CR-01, WR-01..WR-05)
- Fixed: 6
- Skipped: 0
- Info items fixed in addition (cheap and safe): IN-01, IN-04, IN-05.
  IN-02 and IN-03 were left as they are (out of scope).

Gate: `cargo fmt --check` passes and the full `cargo test --locked`
passes (lib: 2000 tests).

## Fixed Issues

### CR-01: The pick restore guard compares against a sequence value read before the clipboard text

**Files modified:** `src/overlay/chat.rs`
**Commit:** 82c5481
**Applied fix:** `AwaitCopy` now reads the sequence again after the
clipboard text and stores that value as `ours`. A new pure
`classify_read(baseline, before, after, text)` accepts the text only
when the sequence did not move during the read. A read that the
clipboard moved under counts as `Waiting`, so polling continues. Test:
`copy_classification` covers stable reads and reads that moved. Status:
fixed, requires human verification, because `WinSink` cannot be
exercised in tests and the race needs a manual check.

### WR-01: Pressing the capturing row's own live chord skips the "Same as …" check

**Files modified:** `src/overlay/app.rs`
**Commit:** 35e79a2
**Applied fix:** `capture_live_press` now sends both branches through
`commit_captured`, so the capturing row's own live chord is refused
when it equals the other row's effective chord. New test:
`the_capturing_rows_own_live_chord_is_refused_when_the_other_row_took_it`.
It covers both rows.

### WR-02: Apply can save `hotkey` and `pick_hotkey` as the same chord

**Files modified:** `src/overlay/apply_all.rs`, `src/settings.rs`,
`src/overlay/app.rs`
**Commit:** 0702519 (CLAUDE.md note in 21995a6)
**Applied fix:**
- New `settings::saved_chords(bytes)` reads the two chords back the way
  the next launch would.
- New `Prepared::keep_saved_chords_apart(toggle_shown, pick_shown)`:
  when the rendered file would hold equal chords (one key pending, the
  other key's stale saved text equal to it), it also writes that other
  key as the chord its row shows.
- `apply_everything` calls it with the runtime's shown chords.

Only the bytes change; registration is unaffected. New test:
`a_pending_chord_equal_to_the_other_keys_stale_text_also_writes_the_other_key`.
It covers both directions and the case with no collision.

### WR-03: A failed rollback re-registration is ignored

**Files modified:** `src/overlay/hotkey.rs`, `src/overlay/app.rs`
**Commit:** f4358b9
**Applied fix:**
- New `HotkeyRuntime::restore_freed`: re-registers the chords an
  exchange freed. A chord it cannot take back loses `live` in its slot,
  and the slot's `failure` is set to the reason.
- The refusal path in `begin_swap_all` no longer says "<old> still
  works" when the old chord was lost. The message gains
  "<chord> could not be registered again."
- `abort_swap_all` now returns that sentence, and `apply_everything`
  appends it to the failure message.
- `run_apply` refreshes the tray whenever the tooltip changed across an
  Apply, refusals included. This replaces the success-only refresh.

New test:
`swap_all_rollback_that_cannot_retake_a_chord_stops_reporting_it_live`.
It covers both the refusal path and the abort path.

### WR-04: "Quit without applying" exits while a pick is still in flight

**Files modified:** `src/overlay/app.rs`
**Commit:** 9b613d1
**Applied fix:** The `quit_next_frame` branch now calls the new
`run_quit_next_frame`. While `keys_in_flight()` is true, it sets
`quit_after_apply`, so `run_deferred_quit` shuts down once the worker
has finished, without asking again. With nothing in flight it shuts
down at once, as before. New test:
`quit_without_applying_waits_for_a_running_pick`.

### WR-05: A saved `hotkey` of Ctrl+Shift+F silently disables the pick

**Files modified:** `src/overlay/hotkey.rs`, `src/overlay/app.rs`,
`CLAUDE.md`
**Commit:** 21995a6
**Applied fix:**
- `place` now returns a status-line warning when the slot's default is
  the other slot's chord: "`pick_hotkey` has no free chord: Ctrl+Shift+F
  is the show / hide chord; pick another in Config".
- `slot_row_view` now shows the Pick item row as `Same as Show / hide`
  in the reject colour while its chord equals the effective Show / hide
  chord. The row shows its chord again once Show / hide moves.
- CLAUDE.md (`ff-settings.json` row) documents this and the WR-02
  behaviour.

Tests: the updated `startup_both_pick_default_equal_to_toggle_has_no_live_pick`
and the new `a_pick_row_left_on_the_show_hide_chord_reads_same_as_show_hide`.

## Info Items Fixed (outside scope)

### IN-01: A pick in flight makes Apply report "a reload is already in progress"

**Commit:** 7237ce8. `REASON_BUSY` now reads "keys are already being
sent to the game". The CLAUDE.md reason list is updated, and the
`SkipReason` test pins the new text.

### IN-04: Unreachable fallback in `run_pick` maps to a misleading `Failed`

**Commit:** 2a76bc2. `run_pick` now uses
`.ok_or(PickFailure::NothingCopied)`. No test: the branch is
unreachable, and `run_pick` needs a real `WinSink`.

### IN-05: `pick_button_rect` is never cleared

**Commit:** 200c86a. `show_overlay` now sets `cfg.pick_button_rect =
None` when there is no pick row. New test:
`a_frame_without_the_pick_row_forgets_its_rect`.

## Not Fixed

- **IN-02** ("Load a filter first" takes precedence over "not in front")
  and **IN-03** (a Busy press is dropped silently): Info items outside
  the `critical_warning` scope. Both change user-facing press feedback
  and are left for the author to decide.
- A pre-existing dead-code warning (`hotkey_retry_possible`, test-only)
  is unchanged.

---

_Fixed: 2026-12-06_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_
