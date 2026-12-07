# Phase 51: Picker Window Spike

**Verdict:** GO

Phase 55 hosts the picker as an immediate viewport centred on the game's monitor, shown without activation, with no taskbar entry, re-applying the tool style after every show and keeping the root shown while the picker is open (see Review follow-up). Either way the picker view is written against `&mut Ui` so it can be re-hosted as a centred panel inside the docked window if a human check fails (D-04).

## Run

- Command: `FERRISFILTER_HOME=%TEMP%f51-home-* FERRISFILTER_GAME_DIR=%TEMP%f51-game-* cargo run --locked --bin ff -- --spike-picker` (fresh empty temp folders, deleted afterwards).
- Date: 2026-12-06, re-run after the code review fixes (WR-01, WR-02 follow-up steps). Attempt 2 of at most 3; attempt 1 ran the same steps one commit earlier (before the visible-rate figure and the poisoned-lock fix) and gave the same hard results, toolwindow lost, topmost kept and 22 root-hidden frames. The first, pre-review run (also exit 0, the same eight PASS lines) is superseded by this one.
- Machine: one 1920x1080 monitor reported (work area 1920x1032), scale 1.00, window DPI 96. The game was not found (target = primary monitor), so the game-monitor path was not exercised live.
- Exit code: 0.

```text
ff: spike: PASS immediate-class: immediate seen true, embedded seen false
ff: spike: PASS window-exists: visible true
ff: spike: PASS topmost: ex style 0x00000198
ff: spike: PASS no-taskbar: toolwindow true, appwindow false
ff: spike: PASS not-foreground: picker is foreground false
ff: spike: PASS centred: actual DockPx { x: 700, y: 306, w: 520, h: 420 }, expected DockPx { x: 700, y: 306, w: 520, h: 420 }
ff: spike: PASS repaints: child frames 6 -> 36
ff: spike: PASS root-shown: root handle true, visible true
ff: spike: INFO noactivate-style: clear (expected clear by design)
ff: spike: INFO dpi: window dpi 96, monitor scale 1.00
ff: spike: INFO foreground-unchanged: before 0x12062a, after 0x12062a
ff: spike: INFO target: work area [[0.0 0.0] - [1920.0 1032.0]], scale 1.00, primary monitor
ff: spike: INFO placement-calls: both SetWindowPos ok true
ff: spike: INFO toolwindow-after-reshow: no (ex style 0x00040118, hidden true, shown again true, same hwnd)
ff: spike: INFO topmost-after-reshow: yes (ex style 0x00040118, hidden true, shown again true, same hwnd)
ff: spike: INFO foreground-after-reshow: picker is foreground no
ff: spike: INFO repaints-root-hidden: no (8 frames in 1000 ms, root hidden true; 61 frames/s with the root visible)
ff: spike: verdict GO
```

## Checks

| Check | Kind | Result | Measured by |
|-------|------|--------|-------------|
| immediate-class | hard | pass | the child closure saw `ViewportClass::Immediate`, never the embedded fallback |
| window-exists | hard | pass | own-pid, exact-title EnumWindows lookup finds the HWND and it is visible |
| topmost | hard | pass | `WS_EX_TOPMOST` read back from the extended style |
| no-taskbar | hard | pass | `WS_EX_TOOLWINDOW` set and `WS_EX_APPWINDOW` clear |
| not-foreground | hard | pass | the picker HWND is not the foreground window |
| centred | hard | pass | window rect equals `center_rect_px` within 1 px (measured exact) |
| repaints | hard | pass | child frame counter advanced by at least 20 |
| root-shown | hard | pass | the root window handle exists and is visible |
| noactivate-style | info | clear | `WS_EX_NOACTIVATE` read back |
| dpi, target, placement-calls | info | recorded | window DPI, target work area, both SetWindowPos results |
| foreground-unchanged | info | same | foreground HWND before and after the picker appeared |
| toolwindow-after-reshow | info | no | after the hard checks, the picker is hidden and re-shown through egui (`ViewportCommand::Visible(false)` then `Visible(true)`) without re-applying the style; `WS_EX_TOOLWINDOW` set and `WS_EX_APPWINDOW` clear afterwards |
| topmost-after-reshow | info | yes | `WS_EX_TOPMOST` after the same round trip |
| foreground-after-reshow | info | not foreground | the picker HWND is not the foreground window after the round trip |
| repaints-root-hidden | info | no (8 frames) | the root hidden through `ViewportCommand::Visible(false)` for 1000 ms; picker frames counted by a timer thread, which then re-shows the root; yes at 10 or more |

### Review follow-up

The code review (51-REVIEW.md WR-01, WR-02) pointed out that two hard checks prove less than their names say. `topmost` and `no-taskbar` read back the `WS_EX_TOPMOST` / `WS_EX_TOOLWINDOW` / `WS_EX_APPWINDOW` bits that the spike itself had just written with `prepare_tool_topmost`, so they always pass. `repaints` runs with the root visible and painting, so it can only fail if the root stops. The hard checks are unchanged (CONTEXT-locked); two info-only steps were added after them, and they do not change the exit code.

- **Style after an egui hide / re-show:** the route tested is `ViewportCommand::Visible(false)` then `Visible(true)` on the picker's viewport id, which is how Phase 55 would hide the picker without destroying it (not showing the viewport in a pass destroys it and gives a new HWND, which needs the style again anyway). The HWND stayed the same and the picker did not take the foreground, but winit rewrote the extended style from its own flags: `WS_EX_TOOLWINDOW` was gone and `WS_EX_APPWINDOW` was set (`0x00040118`), so the picker would show in Alt+Tab and may get a taskbar button. `WS_EX_TOPMOST` survived, because winit's own always-on-top flag sets it. **Phase 55:** never show / hide the picker with egui visibility commands (use the raw `SW_HIDE` / `SW_SHOWNOACTIVATE` wrappers, as the notes below already say), and re-apply `WS_EX_TOOLWINDOW` / clear `WS_EX_APPWINDOW` after every show and after any other winit flag change (always-on-top, decorations, minimize), or on every new HWND.
- **Picker with the root hidden:** with the root hidden through `ViewportCommand::Visible(false)` the picker kept running but slowly: 8 frames in one second (22 in attempt 1) against 61 frames per second with the root visible. eframe runs a hidden root's UI only because the picker is a visible descendant (`is_viewport_or_descendant_visible`), and the low rate is presumably Windows delivering few redraws to a hidden window. That is too slow for a text field. **Phase 55:** keep the root shown while the picker is open. This matters for Phase 53: if its hotkey opens the picker while the overlay is hidden, show the root first (or move the picker into a root that stays shown); do not rely on a hidden root repainting.

## Decisions

- **OD-1 (no-activate):** "no-activate" means the foreground window did not change to the picker (not-foreground is a hard check, foreground-unchanged is recorded). `WS_EX_NOACTIVATE` is reported as info only and not required, because Phase 55's name field needs keyboard input and the style forbids that (win.rs). Topmost and toolwindow are set by the spike and read back. `ViewportClass::Immediate` is asserted so the embedded fallback cannot pass. This deviates deliberately from CONTEXT's "no-activate" wording and is listed for the author's nod in 51-HUMAN-UAT.md.
- **OD-2 (centre target):** the work area of the monitor the game is on, else the primary monitor's work area. `center_rect_px` is pure and unit-tested at 100/125/150/200% and negative origins.
- **OD-3:** the executor ran the spike itself, not a cargo test, with both folder variables pinned to fresh temp folders. The spike reads neither.
- Only the machine's current DPI (100%) was exercised live; 125/150/200% are covered by unit tests only.

## Ground-label Ctrl+C

Status: **unknown** (D-09 / OD-5). It cannot be checked without the author at the game. Phase 56 docs say picking works from inventory, stash and item tooltips, with ground labels to be confirmed. See the HUMAN-UAT item.

## Notes for Phases 53 and 55

- The child closure runs once per root frame, so the root must keep repainting, and it must stay shown: with the root hidden the picker dropped to about 8-22 frames a second (see Review follow-up).
- A viewport not shown in a pass is destroyed and recreated with a new HWND: re-place whenever the HWND changes.
- A visible child keeps the root's `ui()` running, so the show / hide chord must conceal the picker HWND with the root (raw SW_HIDE / SW_SHOWNOACTIVATE, never egui visibility commands).
- Place with physical `SetWindowPos` twice (WM_DPICHANGED).
- `with_taskbar(false)` is DeleteTab only, so set WS_EX_TOOLWINDOW / clear WS_EX_APPWINDOW on a hidden window, and set them again after every show: an egui `Visible` round trip removed WS_EX_TOOLWINDOW and set WS_EX_APPWINDOW (see Review follow-up).
- Reusable `win.rs` wrappers: `ChildWindow`, `find_own_window_by_title`, `prepare_tool_topmost`, `window_ex_style`, `window_rect_px`, `window_is_visible`, `foreground_is`, `foreground_raw`, `window_dpi`, the `EX_*` constants.
- `spike_picker.rs`, its mod line and the dispatch in the `ff` binary are removed in Phase 55.

## Corpus

`tests/fixtures/item-text/README.md` lists 36 CRLF samples: 21 verified (Exiled Exchange 2 exports), 8 category reconstructions, 3 plain-Ctrl+C reconstructions and 4 negatives. The plain Ctrl+C shape is unverified until captured in game.

The `--spike-picker` flag and `spike_picker.rs` were removed in Phase 55; the wrappers live on in `win.rs` (`PickerWindow`, `show_tool_noactivate`, `hide_window`).
