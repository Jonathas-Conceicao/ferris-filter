---
phase: 51-spikes-and-item-sample-corpus
plan: 01
subsystem: overlay
tags: [overlay, viewport, win32, spike, debug-only]
requires: []
provides:
  - center_rect_px (pure physical-pixel centring)
  - win.rs ChildWindow wrappers (reusable in Phase 55)
  - "ff --spike-picker" debug-only window spike (run in 51-03)
affects: [51-03, 55]
tech-stack:
  added: []
  patterns: [own-pid + exact-title EnumWindows lookup, physical SetWindowPos placement]
key-files:
  created: [src/overlay/spike_picker.rs]
  modified: [src/skin/window.rs, src/overlay/win.rs, src/overlay/mod.rs]
key-decisions:
  - "Spike module doc avoids naming the folder resolver: tests/isolation_guard.rs from_env_call_sites flags any mention"
duration: ~40min
completed: 2026-12-06
---

# Phase 51 Plan 01: Window spike harness Summary

`center_rect_px` plus a debug-only `ff --spike-picker` harness that opens a second immediate-viewport window, centres it on the game's (else primary) monitor, self-checks and exits 0 (GO) / 1 (NO-GO) / 2 (could not run).

## Tasks

| Task | Commit | Notes |
|------|--------|-------|
| 1 center_rect_px + 9 tests | 40efc18 | 100/125/150/200%, negative origin, taskbar monitor, clamp, bad scale, property loop |
| 2 win.rs wrappers | 893d25c | ChildWindow, find_own_window_by_title, prepare_tool_topmost, readbacks, EX_* consts, non-Windows stubs, 2 smoke tests |
| 3 spike_picker.rs + dispatch | 50e1ff9 | 8 hard checks, 5 info lines, 3 verdict unit tests; `--spike-picker` handled before `instance::acquire` |

## Deviations from Plan

- **[Rule 1 - Bug]** The first spike_picker module doc named `locations::from_env`, which `tests/isolation_guard.rs::from_env_call_sites` treats as a resolver call site. Reworded the doc; guard passes. The no-resolver intent holds (no such call in the code).
- Ran `cargo fmt` on the touched files; it also reflowed a few lines in `win.rs` (formatting only).

## Notes

- The spike was NOT run (51-03 does that). Release build (`cargo build --release --bin ff`) succeeds without spike code; no `unsafe` in spike_picker.rs; no Cargo.toml/Cargo.lock change; clippy shows nothing on the three touched files.
- `cargo test --locked`: one full run had two flaky failures in `overlay::app::tests` (`a_captured_chord_becomes_the_pending_hotkey`, `a_refused_press_keeps_capturing_with_its_caption`), both green when run alone and in a second full run; unrelated to this plan (hotkey capture tests, likely global-state/timing). A later full run's only failure was the isolation guard above, fixed; that test file passes now (6/6).
- STATE.md and ROADMAP.md left untouched per the orchestrator instruction.

## Known Stubs

None.

## Self-Check: PASSED

Files exist (spike_picker.rs, edited window.rs/win.rs/mod.rs) and commits 40efc18, 893d25c, 50e1ff9 are in the log.
