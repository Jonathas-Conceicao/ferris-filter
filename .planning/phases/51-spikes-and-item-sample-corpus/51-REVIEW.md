---
phase: 51-spikes-and-item-sample-corpus
reviewed: 2026-12-06T00:00:00Z
depth: standard
files_reviewed: 6
files_reviewed_list:
  - src/overlay/spike_picker.rs
  - src/overlay/win.rs
  - src/skin/window.rs
  - src/overlay/mod.rs
  - tests/item_corpus.rs
  - .gitattributes
findings:
  critical: 0
  warning: 3
  info: 5
  total: 8
status: issues_found
---

# Phase 51: Code Review Report

**Reviewed:** 2026-12-06
**Depth:** standard
**Files Reviewed:** 6
**Status:** issues_found

## Narrative Findings (AI reviewer)

## Summary

Reviewed `git diff ec4d570..HEAD` for the six listed files. The debug-only gating is
correct: `spike_picker` is `#[cfg(debug_assertions)]` both as a module and at its call
site in `launch()`, the spike has no `unsafe`, and it touches neither the FerrisFilter
folder nor the game folder. The Win32 wrappers carry SAFETY comments, the non-Windows
stubs match the Windows signatures, and the compile-time `const _: () = assert!(...)`
pins the `EX_*` constants to the OS values. `center_rect_px` is correct for
integer-aligned physical rects, and its tests cover negative origins and clamping.

The main problems are in what the spike measures. The recorded GO verdict feeds Phase
55, but two of its hard checks pass because of what the spike itself did, not because
the property holds: the `no-taskbar` and `topmost` checks read back style bits that
`prepare_tool_topmost` just wrote, and `repaints` can only fail if the root stops
painting. winit also rewrites `GWL_EXSTYLE` from its own flags on the next flag change,
which removes the hand-written `WS_EX_TOOLWINDOW`. Separately, `tests/item_corpus.rs` is
the only file in the repo that fails `cargo fmt --check`.

## Warnings

### WR-01: `WS_EX_TOOLWINDOW` is set behind winit's back, and the next winit flag change removes it; the `no-taskbar` and `topmost` checks only read back the bits the spike wrote

**File:** `src/overlay/win.rs:505-512`, `src/overlay/spike_picker.rs:187-203`
**Issue:** `prepare_tool_topmost` ORs `WS_EX_TOOLWINDOW | WS_EX_TOPMOST` into
`GWL_EXSTYLE` directly. winit 0.30.13 (`platform_impl/windows/window_state.rs`,
`WindowFlags::apply_diff` at line 317 and lines 403-408) rebuilds the extended style
from its own `WindowFlags` through `to_window_styles()` and calls
`SetWindowLongW(GWL_EXSTYLE, ...)` on **any** flag change, such as visibility (the
`ViewportCommand::Visible` show/hide Phase 55 will need), minimize, maximize,
decorations or always-on-top. `to_window_styles()` never sets `WS_EX_TOOLWINDOW`, so the
first such change drops it. The window then shows in Alt+Tab again. winit's
`with_taskbar(false)` only removes the taskbar tab through `ITaskbarList`, which does
not cover Alt+Tab.

The spike reads the style about 35 frames after writing it and never lets winit change a
flag, so it cannot see this. Its `no-taskbar` check
(`EX_TOOLWINDOW != 0 && EX_APPWINDOW == 0`) and its `topmost` check read back bits that
`prepare_tool_topmost` itself just wrote. These two hard checks therefore always pass
and do not support the GO verdict for these properties.
**Fix:** Before Phase 55 relies on the verdict, extend the spike so it hides and
re-shows the picker through egui
(`ctx.send_viewport_cmd_to(id, ViewportCommand::Visible(false))`, then `true`) and
re-reads the style afterwards. Alternatively, re-apply the tool style after every winit
visibility change, or set it at creation time. Also check whether Alt+Tab is affected,
not just the style bit:
```rust
// after a Visible(false)/Visible(true) round trip driven by egui:
let ex = win::window_ex_style(&h);
self.push("toolwindow-survives-winit", ex & win::EX_TOOLWINDOW != 0, true, format!("{ex:#010x}"));
```

### WR-02: The `repaints` check can only fail if the root stops painting, and the hidden-root case is never tested

**File:** `src/overlay/spike_picker.rs:222-227`, `300-312`, `341-345`
**Issue:** An immediate viewport's callback runs synchronously inside the root's `ui()`
call to `show_viewport_immediate`. As a result `child_frames` grows by at least one for
every root frame. Over `MEASURE_FRAMES = 30` root frames it always passes
`MIN_ADVANCE = 20`, so the check can only fail if the root stops painting. The real
risk for the picker is when the overlay root is hidden (`conceal` / `SW_HIDE`) or not
painting while the picker is open. Windows sends no `WM_PAINT` to hidden windows, so the
root's `ui()` stops and the immediate child freezes with it. The spike requires the root
to be visible (`root-shown` is a hard check) and never tests the root-hidden case.
**Fix:** Add a phase that hides the root (`win::conceal` or
`ViewportCommand::Visible(false)` on `ViewportId::ROOT`) while measuring child frames
against wall-clock time (e.g. at least N frames in 500 ms). Or document in the verdict
that the picker requires a visible, painting root.

### WR-03: `tests/item_corpus.rs` is not rustfmt-clean

**File:** `tests/item_corpus.rs:39, 124-125, 128, 140, 169, 174, 179, 231`
**Issue:** `cargo fmt --check` reports diffs in this file, and it is the only failing
file in the repository. The toolchain ships rustfmt (`rust-toolchain.toml`), and the
rest of the tree is formatted. This file breaks that.
**Fix:** Run `cargo fmt -- tests/item_corpus.rs`.

## Info

### IN-01: The `center_rect_px` doc comment says the odd pixel goes to the top-left, but it goes to the bottom-right

**File:** `src/skin/window.rs:55-56, 64-65`
**Issue:** `(tw - w) / 2` rounds down, so with an odd leftover the extra pixel ends up in
the right or bottom gap. Example: 1080 - 525 = 555 gives y = 277, a top gap of 277 and a
bottom gap of 278. The comment "an odd leftover goes to the top-left" reads as the
opposite. The rect also rounds `min` and `width` separately, so for a fractional rect
`round(min) + round(width)` can differ from `round(max)` by 1. Physical work areas are
integers, so this does not happen in practice.
**Fix:** Reword the comment: "an odd leftover pixel lands on the right/bottom gap".

### IN-02: `ff --spike-picker` in a release build silently starts the normal overlay

**File:** `src/overlay/mod.rs:73-78`
**Issue:** The flag is compiled out, so a release `ff --spike-picker` ignores the flag
and starts the full overlay (instance guard, hotkey, tray). This is harmless, but it can
confuse anyone who expects exit code 2.
**Fix:** Optional. In release builds, print a notice and exit, or accept the current
behaviour and note it in the module doc.

### IN-03: A poisoned report mutex shows up as "window closed before a verdict"

**File:** `src/overlay/spike_picker.rs:132-134, 377-380`
**Issue:** `finish` silently skips storing the report when `lock()` fails, and `run`
then reports exit 2 with a misleading reason.
**Fix:** Use `self.out.lock().unwrap_or_else(|p| p.into_inner())` in both places.

### IN-04: The `target` info line can name a different monitor than the one used

**File:** `src/overlay/spike_picker.rs:150-164`
**Issue:** `target_monitor()` and the `find_game_window()` call that picks the
"game monitor" / "primary monitor" label are two separate lookups. If the game starts or
exits between them, the label is wrong. This affects an info line only.
**Fix:** Derive the label from the same lookup that `target_monitor` uses, or label it
"game running: {bool}".

### IN-05: The `item_level` comparison passes when the sample has a malformed level but the sidecar says null

**File:** `tests/item_corpus.rs:237-241`
**Issue:** `value("Item Level:").and_then(|v| v.parse::<i64>().ok())` turns an
unparseable `Item Level: 8a` into `None`, which then equals a `null` sidecar. A
mis-copied sample with a broken level line passes.
**Fix:** If an `Item Level:` line exists, require it to parse:
`value("Item Level:").map(|v| v.parse::<i64>().unwrap_or_else(|_| panic!("{rel}: bad Item Level `{v}`")))`.

---

_Reviewed: 2026-12-06_
_Reviewer: Claude (gsd-code-reviewer)_
_Depth: standard_
