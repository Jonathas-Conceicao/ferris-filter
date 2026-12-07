---
phase: 55-picker-window-confirm-and-cancel
plan: 08
subsystem: overlay
tags: [tray, toast, win32, layered-window, uat-gap]
requires: [55-07]
provides:
  - "ff starts in the tray: a launch opens no window and nothing flashes"
  - "the 'FerrisFilter is running' toast over the game, on launch with the game up and on every game start"
  - "ff --screenshot <png> --toast"
affects: [55-HUMAN-UAT]
tech-stack:
  added:
    - "skrifa 0.44 and vello_cpu 0.1 as direct dependencies (already in Cargo.lock through epaint; no new package)"
  patterns:
    - "raw Win32 layered window (UpdateLayeredWindow, premultiplied DIB) for a fading plate that must live while the eframe root is hidden"
    - "CPU-composed plate in a pure module: nine-slice box art + logo with `image`, Fontin text via skrifa outlines filled by vello_cpu"
key-files:
  created:
    - src/overlay/toast.rs
    - .planning/phases/55-picker-window-confirm-and-cancel/55-toast.png
  modified:
    - src/overlay/win.rs
    - src/overlay/app.rs
    - src/overlay/app/picker_glue.rs
    - src/overlay/mod.rs
    - src/overlay/screenshot.rs
    - src/skin/fonts.rs
    - Cargo.toml
    - Cargo.lock
    - CLAUDE.md
key-decisions:
  - "Start hidden = off-screen creation + conceal on the first shown frame: eframe 0.36 always shows the root after its first painted frame (epi_integration post_rendering), whatever ViewportBuilder::with_visible says"
  - "The fade is driven by a SetTimer (16 ms) on the toast's own window, not by ui(): while the root is hidden eframe throttles frames to about 100 ms"
  - "Text via skrifa + vello_cpu without vello_cpu's `text` feature (the same outline-to-path fill epaint does), so no glifo build and no new package; unhinted, no kerning"
metrics:
  duration: "about 1h 45m"
  completed: 2026-12-07
---

# Phase 55 Plan 08: Start in the tray, and a running toast Summary

`ff` now starts in the tray with no window and no flash; when the game is running (at launch, or
each time it starts) a small game-style plate with the orange Ferris says `FerrisFilter is
running` and `Press <chord> to edit your filter`, fades in, holds 4 s and fades out, or fades at
once on right-click. It is a raw Win32 layered, topmost, no-activate tool window, composed on the
CPU by a pure, tested module.

## What was built

- **`src/overlay/toast.rs` (pure):** the alpha curve (`alpha(elapsed, dismissed_at)`, named
  constants `FADE_IN` 150 ms, `HOLD` 4 s, `FADE_OUT` 800 ms, `DISMISS_FADE` 150 ms), the content
  (`content(Some(chord))` / `content(None)` = `Open it from the tray icon`), the layout per scale,
  `compose` into a premultiplied RGBA image (box art nine-slice with 8pt corners as the popups
  draw it, the Ferris 64pt wide, title Fontin SmallCaps 21pt in the heading gold, line Fontin
  Regular 16pt muted with the chord in the bright value colour), `placement_px` (centred, top at
  12 % of the work area, kept on the monitor), and the game-watch edge `should_show`.
- **`win::show_toast` / `win::Toast` (Win32, non-Windows stub):** `WS_POPUP` +
  `WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`, the plate pushed with
  `UpdateLayeredWindow` from a 32-bit top-down DIB, the fade only changing
  `SourceConstantAlpha`. Its wndproc answers `WM_MOUSEACTIVATE` with `MA_NOACTIVATE`, starts the
  fast fade on `WM_RBUTTONUP`, steps the fade on its own `WM_TIMER`, and hides itself when done.
  Dropping the `Toast` kills the timer, clears the window's user data, destroys the window and
  frees the GDI objects.
- **App wiring:** `OverlayApp::new` starts `Hidden` with `start_hidden`; `native_options(true)`
  asks for an invisible window placed at (-16000, -16000) points; `ui()` conceals the root the
  first frame it is shown (unless something revealed it first) and only then docks it. The game
  watch (`watch_game`, every 1.5 s, `win::find_game_window`) shows the toast on first sight and
  on each not-running to running edge, only while the overlay is hidden, never in screenshot
  mode, while quitting, or while a pick / reload sends keys. The toast is dropped on every Reveal,
  on a pick start, in `begin_shutdown`, once it reports done, and whenever the overlay is shown.
- **Screenshot:** `ff --screenshot <png> --toast [--hotkey <chord>]` composes the plate at 100 %
  for the chord a real launch would register and saves it with transparency, opening no window
  (same temp-home guard). Stored as `55-toast.png`. The chord seeding of the screenshot mode moved
  into `screenshot::seed_chords`, shared with `new_screenshot`.

## Choices asked for

- **Fade driver:** `SetTimer` on the toast's own window, 16 ms. `ui()` is not usable: with the
  root hidden eframe only paints it about every 100 ms (`INVISIBLE_WINDOW_REPAINT_INTERVAL`), which
  would make the 150 ms fade in one or two steps. The timer message is dispatched by winit's
  message loop, which serves every window of the thread; `ui()` only polls `is_done()` and drops.
- **Text rendering:** `skrifa` outlines filled with `vello_cpu` (no `text` feature, so no `glifo`
  build), exactly the pair and pen epaint uses for its own glyph atlas. Cargo.lock changed by two
  dependency edges only; no new package, `cargo build --locked` works. GDI was not needed.

## Verification

- Unit tests (toast.rs, 8): fade curve incl. right-click during fade in / hold / fade out, content
  lines, layout at 1.0 / 1.5 / 2.0 (sizes scale, logo 64x34 and 128x67, corner 8 / 12 / 16 px),
  compose (size, transparent corners, opaque body, premultiplied invariant, logo orange, title
  pixels), BGRA / unpremultiply conversions, placement, game-watch edge. Plus the `--toast` flag
  parse test.
- Live check with a release build against the running game (temp `FERRISFILTER_HOME` /
  `FERRISFILTER_GAME_DIR`, own chords Ctrl+Alt+F11 / F12): at +0.3 s the root was hidden and
  off-screen, then hidden and docked at (0,0)-(660,1032); the toast window
  (`FerrisFilterToast`) was visible at (775,124)-(1146,204) on a 1920x1032 work area (centred,
  12 % down) and gone after about 5 s. A screen grab of it showed the plate exactly like the
  screenshot with `Ctrl+Alt+F11`. A posted `WM_RBUTTONUP` removed it within about 0.1 s. A second
  launch revealed the root docked and painted (RULES tab), removed the toast, and the foreground
  window did not change.
- `cargo test --locked`, `cargo clippy --locked --all-targets` and `cargo fmt` (see Deviations
  for the clean worktree).

## Deviations from Plan

### Auto-fixed Issues

**1. [Rule 3 - Blocking] `with_visible(false)` alone cannot start the root hidden**
- **Found during:** Task 3
- **Issue:** eframe 0.36 creates the root hidden itself and calls `window.set_visible(true)` after
  the first painted frame (`EpiIntegration::post_rendering`), ignoring the builder's visibility.
- **Fix:** the root is also created at (-16000, -16000) points; the app conceals it on the first
  frame it is shown and docks it afterwards (`start_hidden`). Nothing is seen and the show does not
  activate (`with_active(false)`).
- **Commit:** ca5c3e6

**2. [Rule 3 - Blocking] Tests run in a clean worktree**
- **Found during:** Task 4
- **Issue:** the main checkout had someone else's uncommitted edits (`src/picker/entries.rs`,
  `src/overlay/chat.rs`, `picker_view.rs`, `picker_host.rs`, part of `picker_glue.rs`); with them
  `picker::state::tests::only_applicable_lines_in_table_order` fails. They were left untouched and
  unstaged (only this plan's hunk of `picker_glue.rs` was committed).
- **Fix:** the full suite ran in a detached worktree of HEAD.

## Not verified here

- The pick before the root was ever shown was not exercised live (it would send Ctrl+C to the
  running game). It takes the same path as a pick with the overlay hidden to the tray: the reveal
  happens in the frame the pick lands, and the picker viewport is created on the next frame, which
  starts with the root on screen (`root_on_screen` guard). UAT 26 covers it.
- Per-monitor DPI other than the author's 100 % monitor, a second monitor, and an exclusive
  fullscreen game (the toast, like the overlay, cannot draw over it) are left to UAT.

## Known Stubs

None.

## Threat Flags

None: the toast window takes no input but a right-click, carries no data from outside, and its
text is the chord name.
