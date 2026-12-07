---
phase: 51-spikes-and-item-sample-corpus
fixed_at: 2026-12-06T22:00:00Z
review_path: .planning/phases/51-spikes-and-item-sample-corpus/51-REVIEW.md
iteration: 1
findings_in_scope: 3
fixed: 3
skipped: 0
status: all_fixed
---

# Phase 51: Code Review Fix Report

**Fixed at:** 2026-12-06T22:00:00Z
**Source review:** .planning/phases/51-spikes-and-item-sample-corpus/51-REVIEW.md
**Iteration:** 1

**Summary:**
- Findings in scope: 3 (WR-01, WR-02, WR-03; scope critical_warning)
- Fixed: 3
- Skipped: 0
- Also fixed outside the scope, because they were small: IN-01, IN-03. IN-02, IN-04
  and IN-05 were left as they are.

## Fixed Issues

### WR-01: `WS_EX_TOOLWINDOW` is set behind winit's back; `no-taskbar` / `topmost` only read back the spike's own bits

**Files modified:** `src/overlay/spike_picker.rs`
**Commit:** 165109f
**Applied fix:** The hard checks were not changed. After they are taken, the spike now
hides and re-shows the picker through egui (`ctx.send_viewport_cmd_to(picker_id(),
ViewportCommand::Visible(false))` then `Visible(true)`). It does not re-apply the tool
style. Then it reads `GWL_EXSTYLE` again and reports three info lines:
`toolwindow-after-reshow`, `topmost-after-reshow` and `foreground-after-reshow`. Each
line also says whether the window was hidden and whether it kept the same HWND. These
steps have their own 10 s time limit. Running out adds an info line and never changes the
verdict. Recorded run: the tool-window bit was lost and `WS_EX_APPWINDOW` was set
(`0x00040118`). Topmost survived. The picker did not take the foreground.
**Status:** fixed: requires human verification. The new steps are measurement logic, and
whether Alt+Tab actually lists the picker is human check 11 in 51-HUMAN-UAT.md.

### WR-02: The `repaints` check can only fail if the root stops painting; the hidden-root case is never tested

**Files modified:** `src/overlay/spike_picker.rs`
**Commit:** 0b77dc3
**Applied fix:** This is an info-only step after the reshow. The spike hides the root for
1000 ms with `ViewportCommand::Visible(false)` on `ViewportId::ROOT`. A timer thread counts
picker frames during that time (the frame counter is now an `Arc<AtomicU64>`). The thread
then re-shows the root with raw `SW_SHOWNOACTIVATE` (`win::reveal`) and calls
`request_repaint`. The UI thread then sends `Visible(true)` so that winit's own flag
agrees, and reports `repaints-root-hidden: yes|no (<n> frames in 1000 ms, root hidden
<bool>; <fps> frames/s with the root visible)`. The answer is yes at 10 or more frames.

The spike cannot hang:
- It stores a provisional report before it hides the root.
- A watchdog thread in `run()` prints the last stored report after 40 s and exits with
  its verdict code.

The exit code is unchanged. Recorded run: 8 frames while the root was hidden, against
61 fps with the root visible. Attempt 1 measured 22 frames.
**Status:** fixed: requires human verification (measurement logic).

### WR-03: `tests/item_corpus.rs` is not rustfmt-clean

**Files modified:** `tests/item_corpus.rs`
**Commit:** bada3f3
**Applied fix:** Ran rustfmt (edition 2024). `cargo fmt --check` is now clean for the
whole tree.

### IN-01 (out of scope, trivial): `center_rect_px` odd-pixel comment

**Files modified:** `src/skin/window.rs`
**Commit:** a900926
**Applied fix:** The comment now says "an odd leftover pixel lands on the right/bottom
gap".

### IN-03 (out of scope, trivial): poisoned report mutex read as "window closed"

**Files modified:** `src/overlay/spike_picker.rs`
**Commit:** 00167ee
**Applied fix:** New `store` / `take` helpers use
`lock().unwrap_or_else(PoisonError::into_inner)`. Every report access goes through them:
`finish`, the provisional report, the watchdog and the end of `run`.

## Documentation

**Commit:** c373a66 (`docs(51): ...`)

- **51-SPIKE.md:**
  - The verbatim report is replaced with the re-run (attempt 2, exit 0, verdict GO).
  - The four new info lines are added to the Checks table.
  - A new "Review follow-up" subsection says plainly that `topmost` / `no-taskbar` read
    back bits the spike set itself. It also gives the consequences for Phase 55:
    - Re-apply `WS_EX_TOOLWINDOW` and clear `WS_EX_APPWINDOW` after every show and after
      any winit flag change, and never show or hide the picker with egui `Visible`.
    - Keep the root shown while the picker is open, which matters for the Phase 53
      hotkey opening the picker while the overlay is hidden.
  - The verdict sentence and the Phase 53/55 notes are updated to match.
- **51-HUMAN-UAT.md:** new item 11, "No Alt+Tab entry".

## Verification

- `cargo test --locked` passed: all suites green, lib 1935 passed.
- `cargo fmt --check` is clean for the whole tree.
- `cargo build --locked --release --bin ff` builds. The spike is compiled out.
- The spike re-run used `FERRISFILTER_HOME` / `FERRISFILTER_GAME_DIR` pointed at fresh
  `%TEMP%\ff51-*` folders, deleted afterwards. The log is in the session scratchpad
  (`spike-run-2.log`).

---

_Fixed: 2026-12-06T22:00:00Z_
_Fixer: Claude (gsd-code-fixer)_
_Iteration: 1_
