---
phase: 53-pick-hotkey-and-capture
plan: 01
subsystem: overlay
tags: [clipboard, sendinput, win32, worker]
requires: []
provides:
  - pick step plan (pick_steps, execute_pick) and pure copy/restore/failure helpers
  - WinSink pick mode, run_pick worker body, one-in-flight PickJob
  - win::keys_down and win::foreground_game
affects: [53-04]
tech-stack:
  added: []
  patterns: [step plan + sink double, sequence-guarded clipboard restore]
key-files:
  created: []
  modified: [src/overlay/chat.rs, src/overlay/win.rs]
key-decisions:
  - "Pick restore never clears the clipboard; only saved text is written back when the sequence still equals the post-copy value"
  - "ours tracks the latest changed sequence seen in AwaitCopy, so a non-item copy is also restored over"
requirements-completed: [PICK-03, PICK-04]
duration: 25min
completed: 2026-12-06
---

# Phase 53 Plan 01: Pick Capture Worker Summary

Capture worker for the pick chord: a plan that waits for the chord to be released, sends exactly one Ctrl+C, accepts only a sequence-changed clipboard holding item text, and restores the user's text under a sequence guard.

## Tasks

1. Win32 helpers and pure pick plan (commit 5ffaa6c): `Key::C`, `Step::{WaitChordUp, AwaitCopy, RestorePickClipboard}`, `pick_steps()`, `execute_pick()`, `is_item_text`, `classify_copy`, `should_restore_pick`, `PickFailure`/`pick_failure`, error-text constants, `win::keys_down`, `win::foreground_game` (with stub twins).
2. WinSink pick mode and PickJob (commit f220656): real arms for the three steps, `WinSink::for_pick` / `take_captured`, `PickJob`, `run_pick`.

Tests: 26 in `overlay::chat` pass (exact plan, one Ctrl+C, failure at each step with no retry, fixture corpus for `is_item_text`, `classify_copy`, restore guard, failure mapping, PickJob one-in-flight / notify once / panic). `plan_is_exact` for reload is unchanged. `cargo fmt --check` and clippy clean for the touched files.

## Deviations from Plan

- The corpus test skips `negative-truncated-header.txt` (not named in the plan's refusal list); the three named negatives are asserted refused.
- No changes to STATE.md / ROADMAP.md, per the orchestrator.

## Known Stubs

None. The `WinSink` arms are exercised only by manual verification in Plan 04 (no Win32 in tests).

## Self-Check: PASSED

Commits 5ffaa6c and f220656 exist; `src/overlay/chat.rs` and `src/overlay/win.rs` modified as described.
