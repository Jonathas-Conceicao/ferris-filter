# Phase 51: Spikes and Item Sample Corpus - Research

**Researched:** 2026-12-06
**Domain:** egui/eframe 0.36.1 immediate viewports on Windows (winit 0.30.13, wgpu renderer) + PoE2 clipboard item-text corpus
**Confidence:** HIGH for the viewport mechanics and repo reuse (read from the crate sources and the repo); MEDIUM for the corpus (verbatim EE2 samples, but they are Ctrl+Alt+C-style text and plain Ctrl+C differs); LOW for ground-label Ctrl+C (unknown).

> NOTE on missing upstream research: `.planning/research/{STACK,ARCHITECTURE,PITFALLS,FEATURES}.md` are the old v0.7.2 files. Everything v0.8 that CONTEXT cites from them is re-derived below.

<user_constraints>
## User Constraints (from 51-CONTEXT.md)

### Locked Decisions
**Window spike: fully automated, no human in the loop**
- The author will NOT interact during the autonomous run. The spike must reach a go / no-go by itself. Anything only a human can see (the look over the live game, focus feel) goes to the end-of-milestone manual list, not into this phase's gate.
- Shape: a debug-only flag `ff --spike-picker` (compiled out of release, like `--screenshot`) that opens a bare immediate viewport (`show_viewport_immediate`), finds its HWND (EnumWindows by our pid + title), centres it with physical-pixel `SetWindowPos` on the target monitor, and then self-checks and exits with a report: window exists, extended styles (topmost, no-activate, tool window = no taskbar entry), the foreground window did not change to it, its rect is centred on the target rect within 1 px, it repaints (frame counter advances) while the root window is shown. Exit code 0 = go.
- Run the self-check at the machine's current DPI; the centring math is a pure function (`center_rect_px`) unit-tested for 100 / 125 / 150 / 200% and multi-monitor offsets.
- With the game not running, centre on the primary monitor's work area (same rule as the dock).
- Verdict recorded in `51-SPIKE.md`: GO (viewport) or NO-GO (draw the picker inside the docked window). Either way Phase 55 writes the picker view against `&mut Ui` so it can be re-hosted.
- If the viewport cannot be made to pass the automated checks within the phase, record NO-GO and move on; do not spend the phase fighting it.

**Item sample corpus**
- `tests/fixtures/item-text/*.txt`, one item per file, CRLF line endings kept (a `.gitattributes` entry so git never normalises them).
- Seeded from the Exiled Exchange 2 parser fixtures / samples (normal / magic / rare / unique gear, shield, unidentified rare, magic charm, waystone, tablet, uncut gem, meta gem) plus reconstructed ones for the categories without a verified sample.
- `tests/fixtures/item-text/README.md` lists each file as `verified (source)` or `reconstructed`, and lists the categories the author should capture in game (currency, rune, soul core, flask, jewel, relic, quest item, unidentified with and without a tier line, waystone, skill gem, uncut gem, socketed item, corrupted item), with how to capture (hover, Ctrl+C, paste into a file).
- Each sample has an expected-values sidecar (or a table in a test) so Phase 52 has an oracle.

**Ground-label Ctrl+C**
- Not checkable without the author. Record it as unknown in `51-SPIKE.md` and in the end-of-run manual list; the docs (Phase 56) say picking works from inventory, stash and item tooltips, with ground labels to be confirmed.

### Claude's Discretion
- Exact report format of the spike, file names of samples, the sidecar format.

### Deferred Ideas (OUT OF SCOPE)
- Visual check of the picker window over the live game (end-of-milestone manual list).
</user_constraints>

<phase_requirements>
## Phase Requirements

No requirement IDs exist yet (REQUIREMENTS.md / ROADMAP.md entries for v0.8.0 are not written). Plan from CONTEXT. The deliverables map as:

| Deliverable | Research support |
|-------------|------------------|
| `ff --spike-picker` + self-check + exit code | Sections "Viewport mechanics", "Spike design", "Code Examples" |
| `center_rect_px` + unit tests | "Pure centring function" |
| `51-SPIKE.md` verdict (+ ground-label unknown) | "Recommended plan split", "Ground-label Ctrl+C" |
| Corpus + README + sidecars + well-formedness test + `.gitattributes` | "Item text corpus", "Sidecar format", "CRLF and .gitattributes" |
</phase_requirements>

## Summary

**The viewport route is mechanically sound and no new dependency is needed.** eframe 0.36.1 (wgpu renderer, the default) creates a real second OS window for `Context::show_viewport_immediate`. winit 0.30.13 gives it `WS_EX_TOPMOST` (from `with_always_on_top`), shows it with `SW_SHOWNOACTIVATE` on its first show (from `with_active(false)`), and hides it from the taskbar via `ITaskbarList::DeleteTab` (from `with_taskbar(false)`), not via `WS_EX_TOOLWINDOW`. The immediate viewport has no repaint of its own: a redraw request on it is forwarded to the parent, and its UI closure runs only inside the parent's `ui()` call, once per root frame. The HWND of a child viewport is not exposed by egui/eframe (only the root's, via `eframe::Frame`), so EnumWindows by pid + a unique title is the right way, as CONTEXT says.

**Three things in CONTEXT need a decision from the planner** (details below): (1) "no-activate" must not be implemented as `WS_EX_NOACTIVATE` because Phase 55's picker has a text field that needs keyboard focus and `win.rs` already documents never setting that style; check "shown without taking foreground" instead. (2) "tool window = no taskbar entry": winit does not set `WS_EX_TOOLWINDOW`, so the spike must set it itself (and clear `WS_EX_APPWINDOW`) with a hide / set / show-no-activate sequence, or report the DeleteTab route as unverifiable by style bits. (3) The corpus samples that exist publicly are Ctrl+Alt+C style (they contain `{ Prefix Modifier ... }` lines and roll ranges); Phase 53 sends plain Ctrl+C, whose exact shape is not verified, so the corpus should carry both flavours and the README must ask the author for plain captures.

**Primary recommendation:** three plans: (A) spike flag + `center_rect_px` + Win32 wrappers + self-check, (B) corpus + sidecars + README + `.gitattributes` + well-formedness test (parallel with A, no file overlap), (C) run the spike and write `51-SPIKE.md` (needs A). Do not add an automated integration test that spawns the windowed spike.

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Centring maths (`center_rect_px`) | Library, pure (`src/skin/window.rs`) | - | Same home and style as `dock_rect_px`; unit-testable with no OS |
| HWND lookup, ex-style, `SetWindowPos`, foreground read | `src/overlay/win.rs` `imp` (raw Win32) | - | `win.rs` + `instance.rs` are the only overlay files allowed raw Win32 with `// SAFETY:` comments (T-13-09) |
| Spike orchestration + report + exit code | New debug-only `src/overlay/spike_picker.rs` | `src/overlay/mod.rs` `launch()` dispatch | Mirrors `screenshot.rs` (`#[cfg(debug_assertions)] pub(crate) mod`) |
| Item-text corpus + sidecars | `tests/fixtures/item-text/` | `tests/item_corpus.rs` | Test fixtures are committed oracles, as `tests/fixtures/parser/` |
| Verdict | `.planning/phases/51-.../51-SPIKE.md` | - | Consumed by Phases 53 and 55 |

## Standard Stack

No new crates. Everything is already in `Cargo.toml` / `Cargo.lock`.

### Core
| Library | Version | Purpose | Why |
|---------|---------|---------|-----|
| eframe / egui | 0.36.1 (Cargo.lock) | `show_viewport_immediate`, `ViewportBuilder`, `App::{logic,ui}`, `ViewportCommand::Close` | Already the app's UI stack [VERIFIED: Cargo.lock; crate sources under `~/.cargo/registry/src`] |
| winit | 0.30.13 | creates the second window; style flags | transitive via eframe [VERIFIED: Cargo.lock + source] |
| windows-sys | 0.61 (Cargo.toml, resolved 0.61.2) | `EnumWindows`, `GetWindowThreadProcessId`, `GetWindowTextW`, `GetWindowLongPtrW`, `SetWindowLongPtrW`, `SetWindowPos`, `GetWindowRect`, `GetForegroundWindow`, `IsWindowVisible`, `ShowWindow`, `GetDpiForWindow` | **The repo uses `windows-sys`, not the `windows` crate** (the `windows` 0.62.2 in Cargo.lock is not a direct dependency). Every function and constant needed is in the already enabled `Win32_UI_WindowsAndMessaging` / `Win32_UI_HiDpi` / `Win32_Graphics_Gdi` / `Win32_Foundation` features [VERIFIED: grep of windows-sys-0.61.2 sources: `GetWindowRect`, `GetWindowLongPtrW`, `SetWindowLongPtrW`, `GWL_EXSTYLE`, `WS_EX_{TOPMOST,TOOLWINDOW,APPWINDOW,NOACTIVATE}`, `GetDpiForWindow`] |
| serde_json | 1 | sidecar parsing in the corpus test | already a dependency |

**No Cargo.toml change is required.** `Win32_Graphics_Dwm` (extended frame bounds) is NOT enabled and is not needed: the window is undecorated, so `GetWindowRect` is the rect that was set.

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| EnumWindows by pid + title | `raw-window-handle` on the child | egui 0.36 exposes no window handle for child viewports (grep of egui: none); only `eframe::Frame` gives the root's. Not an option |
| Immediate viewport | Deferred viewport (`show_viewport_deferred`) | Deferred repaints independently but needs `Arc<Mutex<_>>` state and a `Send + Sync` callback; Phase 55 wants `&mut Ui` on app state, so immediate is the right fit and is what CONTEXT chose |

## Package Legitimacy Audit

No external packages are installed or added by this phase. Table not applicable. Packages removed: none. Packages flagged: none.

## Viewport mechanics (read from the crate sources)

All [VERIFIED: source of egui 0.36.1, egui-winit 0.36.1, eframe 0.36.1, winit 0.30.13 under `~/.cargo/registry/src`].

1. **Where the call lives.** `egui::Context::show_viewport_immediate(id, ViewportBuilder, |ui, class| ...)` (egui `context.rs`). It must be called every pass in which the window should exist, on the main thread. If the backend cannot make windows it embeds the content in an `egui::Window` and passes `ViewportClass::EmbeddedWindow`; eframe sets `embed_viewports = false`. **The spike must assert `class == ViewportClass::Immediate`**, otherwise it silently "passes" a window that is not an OS window.
2. **Drawn inside the parent's pass.** `eframe::native::wgpu_integration::render_immediate_viewport` runs the child's UI re-entrantly inside the parent's `ui()`, creates the window on first use (`initialize_window`), and paints it. The child closure therefore runs **exactly once per root frame**. A redraw request that arrives for the child's window is forwarded to the parent (`EventResult::RepaintNext(parent)`). Consequence: the child only animates while the root repaints. In the spike the root must call `ctx.request_repaint()` (or `request_repaint_after`) each frame; the real overlay already does `request_repaint_after(50ms)` (`app.rs:4144`).
3. **"Not shown in a frame = closed".** `remove_viewports_not_in` drops every viewport missing from the pass's `viewport_output`, which destroys its window. So `show_viewport_immediate` is the picker's open/close switch: Cancel/Confirm = stop calling it. A window destroyed this way is recreated (new HWND, default position) the next time it is called, so **position it every time its HWND is new**.
4. **Root hidden.** `App::logic()` runs every tick; `App::ui()` runs only when `show_ui = root visible || any descendant visible` (`is_viewport_or_descendant_visible`, based on `window.is_visible()` = `IsWindowVisible`). With the root concealed by `win::conceal` (raw `SW_HIDE`) and no visible child, no UI pass runs and the child is not called, but `remove_viewports_not_in` is not reached either (the early return skips it), so the child window persists unless something hides it. Phase 55's "chord hides both" must conceal the picker HWND (raw `SW_HIDE`) before/with the root, and reveal both with `SW_SHOWNOACTIVATE`; a visible picker under a hidden root keeps the root's `ui()` running. Pitfall for 55; the spike does not need to test it.
5. **Window attributes.** `egui_winit::create_winit_window_attributes`: `with_position` / `with_inner_size` become `LogicalPosition` / `LogicalSize` multiplied by the egui zoom factor only. They never see the target monitor's scale, so they are unusable for exact placement on a non-default-DPI monitor. Place with physical-pixel `SetWindowPos` after creation (as `win::dock_left` does).
6. **What winit sets on Windows** (`window_state.rs`, `window.rs`, `event_loop.rs`):
   - `with_always_on_top()` -> `WS_EX_TOPMOST` at creation. Good.
   - `with_active(false)` -> `MARKER_ACTIVATE` not set -> the first show is `SW_SHOWNOACTIVATE`. Foreground stays where it was. winit's later `set_visible(true)` uses plain `SW_SHOW` (activating), which is why `win.rs` drives visibility with raw `ShowWindow`. The spike must not issue egui visibility commands.
   - `with_taskbar(false)` -> `with_skip_taskbar(true)` -> `ITaskbarList::DeleteTab` only. **No `WS_EX_TOOLWINDOW`**, and winit also adds `WS_EX_APPWINDOW` (`ON_TASKBAR`) when the window has no owner. The style bits therefore do not prove "no taskbar entry".
   - `with_decorations(false)` -> undecorated, plus `with_undecorated_shadow(true)` on Windows (a 1 px DWM margin; `GetWindowRect` is unaffected).
   - Moving a window onto a monitor with another DPI makes winit answer `WM_DPICHANGED` with its own suggested rect. `win::dock_left` therefore calls `SetWindowPos` twice; do the same.
7. **Changing `WS_EX_TOOLWINDOW` / `WS_EX_APPWINDOW` after creation.** Microsoft's guidance is to change these on a hidden window (`SW_HIDE`, `SetWindowLongPtrW(GWL_EXSTYLE)`, `SetWindowPos(... SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE)`, `ShowWindow(SW_SHOWNOACTIVATE)`), otherwise the taskbar may not refresh [CITED: Microsoft Learn "Extended Window Styles" / `SetWindowLongPtr` remarks; ASSUMED from training that the taskbar caveat still holds on Windows 11, hence verify with `GetWindowLongPtrW` read-back, which is deterministic]. The hide/show happens on the first frames, so a one-frame flash is expected in the spike (visual, manual list).
8. **Close.** `ctx.send_viewport_cmd(ViewportCommand::Close)` from the root's `ui` closes the root; eframe 0.36 `run_native` returns (`run_and_return` defaults true, as noted at `overlay/mod.rs` after `run_native`). `std::process::exit(code)` after it returns gives the non-zero exit code; `launch()` returns `eframe::Result<()>` which only maps to 0/1.
9. **Mouse passthrough / transparency:** not used (`native_options()` documents the egui defects it avoids); the picker is opaque.

### Spike design

Module `src/overlay/spike_picker.rs`, `#[cfg(debug_assertions)] pub(crate) mod spike_picker;` in `overlay/mod.rs` and a dispatch in `launch()` placed **immediately after the `--screenshot` block and before `instance::acquire()`** (so no instance guard, hotkey or tray exist):

```rust
#[cfg(debug_assertions)]
if std::env::args().skip(1).any(|a| a == "--spike-picker") {
    return spike_picker::run();   // never returns normally: std::process::exit(code)
}
```

- **No environment guard is needed and none should be added**: the spike never calls `app::resolve_root`, `settings::load` or `locations::from_env`, so it touches neither the FerrisFilter folder nor the game folder. (Reusing `screenshot::guard_env` would only force the executor to set two env vars for nothing.) `find_game_window` / `target_monitor` are read-only. State this in the module doc; `isolation_guard.rs` is not affected (it scans `tests/` for spawns).
- **Root:** a `SpikeApp` implementing `eframe::App` (`fn ui(&mut self, ui, frame)`; note 0.36's trait is `ui` + optional `logic`, not `update`). Small borderless always-on-top root (e.g. 320x120, `with_active(false)`, `with_taskbar(false)`, title `"FerrisFilter spike root"`), so "root shown" holds.
- **Picker viewport:** `ViewportBuilder::default().with_title(SPIKE_TITLE).with_always_on_top().with_decorations(false).with_resizable(false).with_taskbar(false).with_active(false).with_inner_size([W_PT, H_PT])`, with `SPIKE_TITLE = "FerrisFilter picker spike"` (unique, distinct from the root's `"FerrisFilter"`).
- **State machine, advanced once per root frame:**
  1. frame 0: record `fg_before = GetForegroundWindow()`, root HWND (`win::from_frame`), start time; deadline 5-8 s overall.
  2. every frame: call `show_viewport_immediate`; inside it `counter += 1` and assert `class == Immediate`; poll `find_own_window(SPIKE_TITLE)` until found.
  3. when found: `prepare_picker_window` (hide, set `WS_EX_TOOLWINDOW`, clear `WS_EX_APPWINDOW`, keep `WS_EX_TOPMOST`, do **not** set `WS_EX_NOACTIVATE`; `SetWindowPos(HWND_TOPMOST, x, y, w, h, SWP_NOACTIVATE | SWP_FRAMECHANGED)` twice; `ShowWindow(SW_SHOWNOACTIVATE)`); target rect = `target_monitor()` work area, scale = `monitor_scale`, size via `center_rect_px`.
  4. wait ~5 settle frames, record `c0`, wait >= 30 more frames while the root requests repaints, record `c1`.
  5. evaluate and print one line per check (`PASS`/`FAIL name: detail`), then `ctx.send_viewport_cmd(ViewportCommand::Close)`; verdict in `Arc<Mutex<Option<Verdict>>>` (or a field read after `run_native` returns through a shared handle) and `std::process::exit(if all_pass {0} else {1})`.
  6. on timeout (window never appears, adapter missing, `run_native` returns `Err`): print `FAIL` with the reason and exit non-zero.
- **Checks (hard unless marked info):**
  | Check | How |
  |-------|-----|
  | immediate class | `ViewportClass::Immediate` seen in the callback |
  | window exists | `find_own_window` found + `IsWindowVisible` |
  | topmost | `GetWindowLongPtrW(GWL_EXSTYLE) & WS_EX_TOPMOST` |
  | no taskbar entry | `WS_EX_TOOLWINDOW` set and `WS_EX_APPWINDOW` clear (we set them; read-back proves the call took effect) |
  | not taken foreground | `GetForegroundWindow() != picker_hwnd` after the settle frames; info line also prints `fg_before == fg_after` |
  | centred within 1 px | `GetWindowRect` vs the `center_rect_px` expected rect, each of x, y, w, h within 1 |
  | repaints | `c1 >= c0 + 20` (counter advances while root shown) |
  | NOACTIVATE (info) | prints the bit; expected clear by design (see decision below) |
  | DPI (info) | prints `GetDpiForWindow(picker)` and the monitor scale used |
- **Exit hygiene:** a typo-safe parse (`--spike-picker` takes no value). A user clicking elsewhere during the ~2 s run changes the foreground; the hard check is "not the picker", so that cannot cause a false FAIL.

### Decision to confirm: NO-ACTIVATE vs typing

CONTEXT lists "extended styles (topmost, no-activate, tool window)". `WS_EX_NOACTIVATE` means a click never makes the window foreground, so egui would never receive keyboard input; Phase 55 has an editable name field and "Escape / Enter act only while the picker has focus". `win.rs` already states: never set the "never activate" extended style (it would break D-06). Recommendation: implement "no-activate" as **"creation/show does not take the foreground"** (`with_active(false)` + `SW_SHOWNOACTIVATE` + foreground check) and report `WS_EX_NOACTIVATE` as info only. This matches 55-CONTEXT ("shown without activation"). Flag to the author in the end-of-run list as a deliberate deviation.

### Environment caveats for running the spike
- Needs an interactive desktop session with a GPU or a WARP adapter for wgpu; the executor shell here is Git Bash on Windows 11 with two monitors detected (registry `AppliedDPI` 96). If window creation fails in the executor's session, that is "could not run", not "viewport does not work": record NO-GO per CONTEXT's rule but say plainly that the cause was the environment, and add "re-run `ff --spike-picker` on the author's desktop" to the manual list.
- Run `cargo run --bin ff -- --spike-picker` from the repo root (debug profile; `profile.dev.package."*"` is opt-level 2 so it starts fast). A window appears centred for roughly 1-3 s, then the process exits.
- Multi-DPI is only exercised if the target monitor differs in DPI from where winit first places the window; otherwise only the pure function covers 125/150/200%. Say so in `51-SPIKE.md`.

## Existing code to reuse

| Need | Existing | Note |
|------|----------|------|
| Debug-only flag pattern | `overlay/mod.rs` `#[cfg(debug_assertions)] pub(crate) mod screenshot;` and the `screenshot::parse` block at the top of `launch()` | add a sibling module and a 3-line dispatch |
| Target monitor + work area + scale | `win::target_monitor()` (game's monitor, else primary), `win::monitor_work_area_px(&m)`, `win::monitor_scale(&m)` | all re-exported from `win.rs`; non-Windows stubs exist, so new wrappers need stubs too (`mod imp` at `win.rs:724`) |
| Own HWND (root) | `win::from_frame(frame) -> Option<OverlayWindow>` | root only |
| Physical rect struct | `skin::window::DockPx { x, y, w, h: i32 }` and `dock_rect_px(work_area_px: Rect, scale: f32, width_pt: f32)` | add `center_rect_px` beside it, same style |
| Foreground read | `GetForegroundWindow` is already used in `win.rs` (`foreground_is_game_or_overlay`, `game_is_foreground`) | add a raw-HWND-returning wrapper for the spike |
| Game window | `win::find_game_window()` (skips own pid) | for an optional "centre on the game window" extension, add `GetWindowRect` on `GameWindow`; not needed for the spike per CONTEXT (monitor work area) |

**New wrappers to add in `win.rs` `imp` (with `// SAFETY:` comments, plus non-Windows stubs and `pub use` entries):**
`find_own_window_by_title(title) -> Option<RawHwnd>`, `window_ex_style(hwnd) -> u32`, `prepare_tool_topmost(hwnd) -> bool` (the hide / set style / show-no-activate sequence), `place_window_px(hwnd, DockPx) -> bool` (two-pass `SetWindowPos`, `HWND_TOPMOST`, `SWP_NOACTIVATE | SWP_FRAMECHANGED`), `window_rect_px(hwnd) -> Option<DockPx>`, `foreground_hwnd() -> isize`, `window_dpi(hwnd) -> u32`. Return handles as `isize` / a small `Send` newtype so `spike_picker.rs` itself contains no `unsafe`. Needed windows-sys items are all in already-enabled features.

### Pure centring function (`src/skin/window.rs`)

Signature in the dock's own idiom (physical `egui::Rect` target, scale, logical size), result `DockPx`:

```rust
/// A window `size_pt` points wide/high at `scale` (DPI / 96), centred on `target_px` (physical
/// pixels, any monitor, negative origins allowed). Never larger than the target; non-positive
/// scale counts as 1.0. Odd leftovers round toward the top-left (x = left + (free_w / 2)).
pub fn center_rect_px(target_px: Rect, scale: f32, size_pt: Vec2) -> DockPx {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let tw = target_px.width().round() as i32;
    let th = target_px.height().round() as i32;
    let w = ((size_pt.x * scale).round() as i32).clamp(1, tw.max(1));
    let h = ((size_pt.y * scale).round() as i32).clamp(1, th.max(1));
    DockPx {
        x: target_px.min.x.round() as i32 + (tw - w) / 2,
        y: target_px.min.y.round() as i32 + (th - h) / 2,
        w,
        h,
    }
}
```

Unit-test table (hand-computed; 520x420 pt window), all `(tw - w) >= 0` so `/ 2` equals floor:

| Target (physical) | Scale | Expected `DockPx` |
|---|---|---|
| (0,0)-(1920,1080) | 1.0 | x 700, y 330, w 520, h 420 |
| (0,0)-(1920,1080) | 1.25 | x 635, y 277, w 650, h 525 (277.5 floors) |
| (0,0)-(1920,1080) | 1.5 | x 570, y 225, w 780, h 630 |
| (0,0)-(1920,1080) | 2.0 | x 440, y 120, w 1040, h 840 |
| (-2560,0)-(0,1400) (left monitor, negative origin) | 2.0 | x -1800, y 280, w 1040, h 840 |
| (1920,0)-(3840,1032) (right monitor, taskbar) | 1.5 | x 2490, y 201, w 780, h 630 |
| (0,0)-(500,400) (smaller than the window) | 1.0 | x 0, y 0, w 500, h 400 (clamped) |
| any | 0.0 | same as 1.0 |

Add a property-style loop test: for each scale in {1.0, 1.25, 1.5, 2.0} and several targets, the result lies inside the target and the leftover margins differ by at most 1 px per axis.

## Item text corpus

### Format facts
- Sections are separated by a line of exactly `--------` (8 hyphens). EE2 splits on `/\r?\n/`, drops one trailing empty line, and filters empty sections [VERIFIED: EE2 `renderer/src/parser/Parser.ts` `itemTextToSections`, https://github.com/Kvan7/Exiled-Exchange-2/blob/dev/renderer/src/parser/Parser.ts]. It also strips `U+200B` (zero-width space), which the game emits for gem icons in copied text: **the Phase 52 parser must strip U+200B too**, and the corpus should contain at least one sample with it if the author can capture one (reconstructed sample would be invented; leave to the author list).
- Header: `Item Class: <plural class>` then `Rarity: <Normal|Magic|Rare|Unique|Currency|Gem>`. **Skill gems may have no `Item Class:` line** (the verified Meta gem sample starts at `Rarity: Gem`; EE2 has a special case `isItemMissingItemClass`). Uncut gems use `Rarity: Currency` with `Item Class: Uncut Skill Gems | Uncut Spirit Gems | Uncut Support Gems`. Waystones use `Item Class: Waystones` and carry the tier in the base line `Waystone (Tier 14)`.
- Name block: Normal/Magic = one line (`Superior Divine Crown` for a quality Normal item; magic = affixed name); Rare/Unique identified = name line + base line; **unidentified rare = base line only** (`Volatile Wand`); `Unidentified` or `Unidentified (Tier 4)` appears as its own section near the end.
- Quality `Quality: +9% (augmented)`; `Item Level: 81`; `Requires: Level 75, 67 (augmented) Str, 67 (augmented) Int` (also `(unmet)`, or `Requires: 113 Intelligence` unidentified, no level); rune sockets `Sockets: S S` (gems' own sockets use `G`); `Corrupted`, `Fractured Item`, `Note: ~b/o 5 exalted`, `Stack Size: 1/10`; mod suffixes `(implicit)`, `(enchant)`, `(rune)`, `(desecrated)`, `(fractured)`, and `{ Prefix Modifier "..." (Tier: N) - tags }` description lines (skip), with roll ranges like `Adds 1(1-4) to 50(46-66)`.
- Magic base recovery oracle (EE2 `magic-name.test.ts`): `Cultist Greathammer of Nourishment` -> `Cultist Greathammer`; `Pulsing Antler Focus` -> `Antler Focus`; `Reaver's Temple Maul of Stunning` -> `Temple Maul`; `Rattling Sceptre` -> `Rattling Sceptre`.
- CRLF: the Windows clipboard text uses CRLF. [ASSUMED for PoE2 specifically; consistent with EE2's `\r?\n` handling and with a third-party Rust parser's test constant that writes `\r\n` (dr-peste-redux `src/itemtext.rs`; its currency constant uses `\n`, so tests are inconsistent). The author can confirm by pasting a capture into a hex viewer; the parser must accept both, and the corpus should have a few LF-only and no-final-newline variants (Phase 52 can derive those in code from the CRLF files, so the corpus itself can stay CRLF-only).]

### Verified samples (verbatim, with source)

Source file for all: `renderer/specs/Parser/items.ts` of Kvan7/Exiled-Exchange-2, branch `dev`, repo head at research time `3a33b2b4...` — https://github.com/Kvan7/Exiled-Exchange-2/blob/dev/renderer/specs/Parser/items.ts [VERIFIED: fetched, 41 KB]. Caveats the README must state: (a) they are the contents of TypeScript template literals (LF in the repo, so CRLF must be applied when writing the files); (b) they include advanced-description lines, i.e. the Ctrl+Alt+C flavour; (c) a few are edited by EE2 authors for tests (e.g. `Note:` lines, `RareMapFakeAllProps` is literally named "fake all props", so its Waystone stat block is synthetic). Mark those `verified (EE2 items.ts, <export name>)` and add `synthetic-props` to the README note where relevant. The executor should re-fetch with `gh api repos/Kvan7/Exiled-Exchange-2/contents/renderer/specs/Parser/items.ts --jq .content | base64 -d` (or the raw URL) rather than retyping, and cut the template literals programmatically; I found no licence problem for test fixtures but the README should credit the source (EE2 is open source; confirm its licence file when writing the credit line [ASSUMED]).

| File name (proposed) | EE2 export | Covers (CONTEXT category) |
|---|---|---|
| `normal-helmet-superior.txt` | `NormalItem` | normal gear; `Superior ` strip; quality; AR/ES base (Divine Crown) |
| `magic-two-hand-mace.txt` | `MagicItem` | magic gear (base inside the name: `Temple Maul`) |
| `rare-bow.txt` | `RareItem` | rare gear |
| `unique-focus.txt` | `UniqueItem` | unique gear (name + base `Crystal Focus`) |
| `rare-ring-implicit.txt` | `RareWithImplicit` | rare jewellery with implicit |
| `normal-shield.txt` | `NormalShield` | shield (Armour + Evasion -> AR/EV), `Note:` line |
| `unidentified-rare-wand.txt` | `UnidentifiedBase` | unidentified rare, no tier line, base only |
| `unidentified-rare-boots.txt` | `RequiresOneAttribute` | unidentified rare, Energy Shield only (Full ES) |
| `unidentified-magic-ring-tier4.txt` | `UnidentifiedTier` | unidentified with `Unidentified (Tier 4)` |
| `magic-charm-quality.txt` | `CharmQuality` | magic charm with quality |
| `waystone-rare-t14.txt` | `RareMap` | waystone (tier from `Waystone (Tier 14)`) |
| `waystone-rare-t16-corrupted.txt` | `RareMapFakeAllProps` | waystone, corrupted (synthetic stat block) |
| `tablet-rare-corrupted.txt` | `TwoLineOneImplicitItem` | tablet, corrupted |
| `uncut-skill-gem-l19.txt` | `UncutSkillGem` | uncut gem (`(Level 19)` kept in BaseType) |
| `uncut-spirit-gem-l16.txt` | `UncutSpiritGem` | uncut gem |
| `uncut-support-gem-l5.txt` | `UncutSupportGem` | uncut gem |
| `meta-gem-mirage-archer.txt` | `MetaSkillGem` | meta gem (no `Item Class:`, `Rarity: Gem`, gem sockets `G`) |
| `rare-crossbow-runes-fractured.txt` | `HighDamageRareItem` | socketed item: `Sockets: S S`, `(rune)`, `Fractured Item`, 4-digit-ish defences |
| `rare-body-armour-sockets.txt` | `ArmourHighValueRareItem` | socketed body armour, Full AR, `(unmet)` requires |
| `rare-crossbow-corrupted-enchant.txt` | `ItemAllTheModifierTypes` | corrupted + enchant + rune + fractured |
| `rare-amulet-enchant.txt` | `NewExplicitTypeDefinitions` | enchant line, fractured/desecrated blocks |
| `rare-belt.txt`, `rare-wand-note.txt`, `rare-sceptre.txt`, `rare-bow-three-runes-corrupted.txt` | `TwoImplicitItem`, `WandRareItem`, `SpectreIncSpirit`, `BowThreeAugments` | optional extras (second implicit, wand with `Note:`, spirit sceptre, 3 sockets) |

Do not copy every export mechanically; the first 20 cover every CONTEXT category with a public sample. `HighCritWeapon`, `BloodMagicHelmet` and `FracturedItem(NoModMarked)` also exist if more are wanted.

### Reconstructed samples (no verified public sample found) [ASSUMED]

Searches for public PoE2 clipboard samples of **stackable currency, rune, soul core, flask, jewel, relic, quest item, skill gem (non-meta)** found no verbatim text (GitHub code search hit the rate limit; third-party tools only describe them). Reconstruct, mark `reconstructed`, and put each on the author's capture list. Drafts (shape from the verified samples; wording is invented):

```text
Item Class: Stackable Currency
Rarity: Currency
Divine Orb
--------
Stack Size: 1/10
--------
Randomises the numeric values of the random modifiers on an item
--------
Right click this item then left click a modifiable item to apply it.
```
(the first four lines match a third-party Rust test constant for a Divine Orb stack: `Item Class: Stackable Currency / Rarity: Currency / Divine Orb / -------- / Stack Size: 1/10`; the description sections are invented)

Others to reconstruct, one file each: `rune-greater-iron.txt` (`Item Class: Socketables`? class name unverified, use `Runes`/`Soul Cores` per Exile-UI's English client strings; confirm in-game), `soul-core.txt`, `flask-life-magic.txt` (`Item Class: Life Flasks`), `jewel-magic.txt` (`Item Class: Jewels`), `quest-item.txt`, `skill-gem.txt` (with `Item Class: Skill Gems` or none, unknown), `relic.txt`, and **plain Ctrl+C flavours** of `rare-bow`, `unique-focus`, `rare-ring-implicit` produced by mechanically stripping `{ ... }` lines and `(a-b)` roll ranges and keeping the `(implicit)` / `(rune)` suffix style. Class names for runes / soul cores / relics are the least certain: README must say "class string unverified". [ASSUMED]

### Plain Ctrl+C vs advanced copy

Phase 53 sends plain Ctrl+C. Sources agree that plain Ctrl+C omits "advanced item description (tier and implicit/explicit)" while Ctrl+Alt+C adds roll ranges [CITED: community report in https://www.pathofexile.com/forum/view-thread/3084078 and https://pathofexile.com/forum/view-thread/3545023, MEDIUM; GGG docs not found]. EE2's own quick start says only "When you press Ctrl + C Path of Exile 2 copies the item's text (under cursor, if any)" [CITED: https://kvan7.github.io/Exiled-Exchange-2/quick-start], yet its fixtures contain advanced lines, so the exact content of a plain copy in the current patch is **unverified** (LOW). Therefore: keep verbatim advanced samples (parser must skip `{...}`), add reconstructed plain variants, and make "capture with plain Ctrl+C" the first request in the README. Phase 52 should not depend on `(Tier: N)` or ranges anywhere.

### Sidecar format (proposal)

One `<name>.expected.json` per `<name>.txt`, flat JSON with snake_case keys, `null` for "absent". Plain data so Phase 52 maps it to its own types in a test and Phase 51 can validate it with `serde_json::Value` only. Keys:

```json
{
  "provenance": "verified",
  "source": "https://github.com/Kvan7/Exiled-Exchange-2/blob/dev/renderer/specs/Parser/items.ts#RareItem",
  "flavour": "advanced",
  "item_class": "Bows",
  "rarity": "Rare",
  "name": "Oblivion Strike",
  "base_line": "Rider Bow",
  "base_type": "Rider Bow",
  "base_recovery": "second-line",
  "item_level": 80,
  "quality": null,
  "rune_sockets": 0,
  "stack_size": null,
  "unidentified": false,
  "unidentified_tier": null,
  "waystone_tier": null,
  "corrupted": false,
  "gem_level": null,
  "defences": null,
  "refused": null
}
```
- `provenance`: `verified` | `reconstructed` (must equal the README's marker for the file). `source`: URL (+ `#ExportName`) or `reconstructed: <note>`. `flavour`: `advanced` | `plain` | `unknown`.
- `item_class`: text after `Item Class:` or `null` (meta gem). `rarity`: text after `Rarity:` (`Normal|Magic|Rare|Unique|Currency|Gem`).
- `base_type`: the base Phase 52 must recover (after `Superior ` strip; magic via dictionary; waystone -> `"Waystone"`; **uncut gem keeps `(Level N)`**; `null` = unknown base, class only). `base_recovery`: `second-line | single-line | magic-name | unidentified-base | waystone | uncut-gem | gem-name | class-only`, so the planner can see which cases need the dictionary.
- `quality`: number, `item_level`, `rune_sockets` (count of `S` only; gem `G` never counts), `stack_size` (current count), `waystone_tier` (from `Waystone (Tier N)` or a tier line), `gem_level` (from `Level:` for skill gems), `defences`: one of `Full AR | Full EV | Full ES | AR/EV | AR/ES | EV/ES | AR/EV/ES | null` as the final expected result (from the base's defence facts, e.g. Divine Crown = `AR/ES`, Polished Targe = `AR/EV`, Soldier Cuirass = `Full AR`, Dunerunner Sandals = `Full ES`).
- `refused`: `null` or a lowercase substring of the expected refusal reason, for negative cases. Add 3-4 negative files built from non-item text: empty, a plain sentence, a localised header (`Objektklasse: Helme` style, reconstructed), a truncated item (header only).
- Phase 52 may add keys; the Phase 51 test checks only the required set above so additions are safe.

**Why JSON sidecars rather than a table in a Rust test:** Phase 52, 54 and 55 (screenshot `--picker <file>`) all read the same fixtures; a data file is language-neutral and adding a sample is two files with no recompilation of a big table. Expected numbers for the verified samples can be read off the verbatim text (e.g. `RareItem`: ilvl 80; `NormalItem`: quality 9, ilvl 81; `HighDamageRareItem`: ilvl 82, quality 29, 2 rune sockets, corrupted false, base `Siege Crossbow`; `RareMap`: tier 14, ilvl 80).

### Corpus well-formedness test (`tests/item_corpus.rs`, no parser needed)

Pure `std` + `serde_json`, reads `CARGO_MANIFEST_DIR/tests/fixtures/item-text/`:
1. every `*.txt` contains `\r\n`, has **no bare `\n`** (count of `\n` equals count of `\r\n`), has no bare `\r`, and ends with a CRLF (decision: end with CRLF; note it unverified in-game, parser tolerates both);
2. every `*.txt` has a `<stem>.expected.json` and no sidecar is orphaned;
3. every sidecar parses, has all required keys, values of the right JSON type, enum values in range, `provenance` in {verified, reconstructed}, verified ones have an `https://` source;
4. `README.md` mentions every file name and, on the same line, `verified (` or `reconstructed`, matching the sidecar's `provenance`;
5. the first non-empty line of a non-negative sample starts with `Item Class:` or `Rarity:`, and the `rarity` / `item_class` / `item_level` / `Corrupted` in the sidecar agree with a trivial line scan of the text (cheap consistency oracle that catches mis-copied files; it is not a parser);
6. `.gitattributes` contains the `tests/fixtures/item-text/*.txt -text` line (guards a Linux checkout, where CRLF would otherwise be lost).
Spawns nothing, so `tests/isolation_guard.rs` is unaffected.

### CRLF and .gitattributes

The current `.gitattributes` has `* text=auto`, `*.md text`, and already keeps parser fixtures byte-exact with `-text` lines; `core.autocrlf` is `true` on this machine, so without an explicit rule git would convert the CRLF files to LF on `git add`. Add (after the existing parser lines; later patterns win):

```gitattributes
# Item-text samples keep the clipboard's exact bytes (CRLF); never renormalize.
tests/fixtures/item-text/*.txt -text
```
`.expected.json` and `README.md` stay normal text. Order of operations for the executor: **write `.gitattributes` first, then create the files, then `git add`**, and verify with `git ls-files --eol tests/fixtures/item-text` (expect `i/crlf w/crlf attr/-text`). `include_str!` and `fs::read_to_string` return the file's bytes unchanged (no newline normalisation), so tests see CRLF; `str::lines()` strips `\r\n`, so a parser written with `lines()` handles both. **The Write tool writes LF**: create the `.txt` files with a script that emits `\r\n` (e.g. fetch the TS literals and convert with `sed 's/$/\r/'` / a small Rust or Python helper run from a scratch dir), then check with `od -c | head`. Do not hand-type samples.

## Ground-label Ctrl+C

Nothing public found. EE2's quick start says Ctrl+C copies "the item's text (under cursor, if any)" and does not mention ground labels [CITED: https://kvan7.github.io/Exiled-Exchange-2/quick-start, fetched]; PoE2 hotkey guides found only describe Alt / Z for ground-label display [CITED: game8.co via search results, LOW]. Record in `51-SPIKE.md` as **unknown, needs the author** (hover a ground label with and without Alt held, Ctrl+C, paste), and keep the docs wording from CONTEXT. Do not spend more time: it is not verifiable without the game.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Child window HWND | a patched eframe / raw-window-handle plumbing | EnumWindows by own pid + unique title | egui exposes no child handle |
| Visibility of the picker | egui `ViewportCommand::Visible` | raw `ShowWindow` on the cached HWND (`win.rs` pattern) | winit's `MARKER_ACTIVATE` makes later egui shows activate |
| DPI placement | `with_position` / `with_inner_size` | `SetWindowPos` in physical px via `center_rect_px` + `monitor_scale` | builder values are logical x zoom only |
| Exit code from the windowed run | custom message loop | `std::process::exit` after `run_native` returns, verdict in shared state | simplest, no eframe internals |
| Sample text | retyping from memory / a crate | fetch EE2 `items.ts` and convert LF to CRLF by script | exactness is the point of a corpus |
| JSON sidecar parsing in test | a schema crate | `serde_json::Value` + explicit key checks | zero new deps |

## Common Pitfalls

### 1. Passing against the embedded fallback
**What goes wrong:** if the backend embeds viewports, the closure runs inside an `egui::Window` and every window check finds nothing (or finds the root).
**How to avoid:** assert `ViewportClass::Immediate` in the callback; EnumWindows title must match exactly and the pid must be ours.
### 2. Counting frames in the wrong place
The child closure runs once per root frame. Counting root frames proves nothing about the child; increment inside the child closure and also request root repaints, otherwise an idle root stops (the counter then stalls and the check fails for the wrong reason).
### 3. Placing before the window is real / DPI bounce
`SetWindowPos` before winit finishes creation or across a DPI change gets overridden by winit's `WM_DPICHANGED` suggested rect. Place after the HWND is found, twice, then wait a few frames before measuring (same as `dock_left`).
### 4. Style change on a visible window
Changing `WS_EX_TOOLWINDOW` / `WS_EX_APPWINDOW` without hide/show may leave a taskbar button until the next show. Hide, change, `SWP_FRAMECHANGED`, `SW_SHOWNOACTIVATE`. Never use egui's visibility command for this.
### 5. Treating "tool window" as proven by DeleteTab
winit's `with_taskbar(false)` is `ITaskbarList::DeleteTab`, which no style read-back can confirm. The spike's check is on bits it set itself; whether the taskbar really shows nothing is a visual item for the manual list.
### 6. Racing the user's foreground
Compare against the picker HWND, not only before/after; a user click during the run must not fail the spike.
### 7. Root hidden with the picker visible (Phase 55 note)
A visible child keeps the root's `ui()` running; a destroyed child (not called for one pass) is recreated at a default position. Phase 55 must re-run placement whenever the HWND changes and hide the picker HWND with the root.
### 8. CRLF loss
`core.autocrlf=true` + `* text=auto` silently converts committed CRLF samples. Write `.gitattributes` first; the test guards both the bytes and the attribute line.
### 9. Assuming a plain copy equals the EE2 samples
See "Plain Ctrl+C vs advanced copy". Do not let sidecars encode `(Tier: N)` or roll ranges as expected values.
### 10. Spike code leaking into release
`#[cfg(debug_assertions)]` on the module and on the dispatch block; new `win.rs` wrappers are plain `pub` (no dead-code warning in a lib) and are reusable by Phase 55, so they stay when the spike is removed. Remove only `spike_picker.rs`, its `mod` line and the dispatch in Phase 55.

## Code Examples

### Own-window lookup (pattern from `find_game_window`, in `win.rs` `imp`)
```rust
// Source: this repo's win.rs find_callback / find_game_window, adapted.
struct OwnCtx { pid: u32, title: Vec<u16>, found: HWND }
unsafe extern "system" fn own_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: lparam is the &mut OwnCtx kept alive by find_own_window_by_title for the whole call.
    let ctx = unsafe { &mut *(lparam as *mut OwnCtx) };
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    if pid != ctx.pid { return 1; }
    let mut buf = [0u16; 256];
    let n = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if n > 0 && buf[..n as usize] == ctx.title[..] { ctx.found = hwnd; return 0; }
    1
}
```

### Tool-window + topmost + placement (sequence, error handling elided)
```rust
// SAFETY comments required in the real code.
ShowWindow(h, SW_HIDE);
let ex = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32;
let ex = (ex | WS_EX_TOOLWINDOW | WS_EX_TOPMOST) & !WS_EX_APPWINDOW;   // never WS_EX_NOACTIVATE
SetWindowLongPtrW(h, GWL_EXSTYLE, ex as isize);
for _ in 0..2 {
    SetWindowPos(h, HWND_TOPMOST, d.x, d.y, d.w, d.h, SWP_NOACTIVATE | SWP_FRAMECHANGED);
}
ShowWindow(h, SW_SHOWNOACTIVATE);
```

### Spike root skeleton (eframe 0.36 trait: `ui`)
```rust
impl eframe::App for SpikeApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        ctx.request_repaint();
        let counter = self.counter.clone();
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("spike-picker"),
            picker_builder(),
            move |_ui, class| {
                self.saw_immediate |= class == egui::ViewportClass::Immediate; // via a Cell/atomic
                counter.fetch_add(1, Ordering::Relaxed);
            },
        );
        self.advance(frame, &ctx);      // state machine; on done: ctx.send_viewport_cmd(ViewportCommand::Close)
    }
}
// after eframe::run_native(...) returns: print report; std::process::exit(code);
```
(The closure borrows must be arranged with `Cell`/atomics because `self` is also used afterwards; keep the state machine out of the closure.)

### Source of the viewport API
`~/.cargo/registry/src/*/egui-0.36.1/src/context.rs` (`show_viewport_immediate`), `eframe-0.36.1/src/native/wgpu_integration.rs` (`render_immediate_viewport`, `remove_viewports_not_in`, `is_viewport_or_descendant_visible`), `egui-winit-0.36.1/src/lib.rs` (`create_winit_window_attributes`), `winit-0.30.13/src/platform_impl/windows/{window_state,window}.rs`.

## State of the Art

| Old / assumed | Current | Impact |
|---|---|---|
| eframe `App::update` | 0.36: `App::ui(&mut self, &mut Ui, &mut Frame)` + optional `logic` | the spike app must implement `ui`; `logic` runs even when hidden |
| egui `show_viewport_immediate` closure takes `&Context` (old) | takes `(&mut Ui, ViewportClass)` in 0.36 | write the picker view against `&mut Ui`, as CONTEXT says |
| "root hidden = child closed" | eframe 0.36 runs the root UI while a descendant is visible | see mechanics point 4 |

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Windows taskbar needs hide/show after changing `WS_EX_TOOLWINDOW` | Mechanics 7 | one extra visible flash or a stale taskbar button; read-back check still valid |
| A2 | PoE2 clipboard text uses CRLF | Corpus | parser tolerant anyway; only the fixture bytes differ |
| A3 | Plain Ctrl+C omits `{...}` advanced lines and ranges | Corpus | Phase 52 must still tolerate both; reconstructed plain samples could be wrong shape |
| A4 | Class strings for runes / soul cores / relics / skill gems / flasks / jewels | Reconstructed samples | sidecars for those are guesses; flagged in README, replaced by author captures |
| A5 | EE2 licence allows quoting its test text with credit | Corpus | replace with author captures; credit line in README |
| A6 | Gems emit U+200B in copied text | Format facts | harmless if absent (parser strips it anyway) |
| A7 | `WS_EX_NOACTIVATE` must not be set (typing needs focus) | Spike design | if the author wants a non-typing picker, add the bit and drop the name field |

## Open Questions

1. **No-activate semantics (A7).** Recommended: "does not take foreground on show", not `WS_EX_NOACTIVATE`. Needs the author's nod or a note in `51-SPIKE.md`; it does not block the phase.
2. **Centre on the game window or on the monitor work area?** CONTEXT's spike centres on the target monitor's work area; Phase 55 says "centred on the game". `center_rect_px` takes any rect, so Phase 55 can pass the game window's rect (needs a `GetWindowRect` wrapper for `GameWindow`; the one added for the picker can serve). The spike does not need it.
3. **Does a created-hidden viewport (`with_visible(false)` + raw show after placement) avoid the first-frame flash?** Unverified; try only if the flash matters, as a Phase 55 refinement. Visual, manual list.
4. **Plain Ctrl+C real shape and ground labels** need author captures (README capture list).

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| Rust nightly + cargo | build, tests | yes | rustc 1.100.0-nightly (2026-09-03) | - |
| Interactive Windows desktop + GPU/WARP | running `--spike-picker` | yes in the researcher's shell (two monitors detected); unverified for the executor | Windows 11 Pro | if window creation fails: record NO-GO "environment", add re-run to manual list |
| Path of Exile 2 running | game-monitor targeting | not needed | - | primary monitor work area (CONTEXT rule) |
| `gh` CLI (GitHub API) | fetching EE2 fixtures | yes, but the search API was rate-limited during research | - | `curl` raw.githubusercontent.com (no API limit) |
| Network to raw.githubusercontent.com | corpus seed | yes | - | copy from the scratch download kept by the planner if needed |

Nothing blocks execution.

## Validation Architecture

Skipped: `workflow.nyquist_validation` is `false` in `.planning/config.json`. (Test commands for the executor: `cargo test --locked` for the pure tests and the corpus test; `cargo run --bin ff -- --spike-picker` manually for the spike. Integration test spawning the windowed spike: **not recommended**. It would open a topmost window and initialise wgpu inside `cargo test` on the author's desktop and on the `windows-latest` CI runner (flaky adapter availability), and `isolation_guard.rs` would force two env pins that the spike does not even read. If wanted later, make it `#[ignore]` with the pins set to temp dirs.)

## Security Domain

`security_enforcement` is absent in config (treated as enabled); this phase has a small surface:

| ASVS Category | Applies | Control |
|---|---|---|
| V5 Input validation | marginal | corpus text is test data; the parser (Phase 52) owns validation |
| V12 Files | yes (tests) | corpus test reads only inside `CARGO_MANIFEST_DIR/tests/fixtures/item-text` |
| Others (auth, session, crypto) | no | - |

| Threat | Mitigation |
|---|---|
| Spike manipulating a foreign window | HWND lookup restricted to own pid + exact title; style/position calls only on that HWND (T-13-09 rule); no `SendInput`, no clipboard, no game focus changes |
| Spike touching real user files | spike calls no folder resolver; debug-only; documented in module doc |
| Unsafe Win32 | every `unsafe` in `win.rs` with `// SAFETY:`; none in `spike_picker.rs` |

## Recommended plan split

| Plan | Wave | Files | Content |
|------|------|-------|---------|
| 51-01 Spike harness | 1 | `src/skin/window.rs`, `src/overlay/win.rs` (+ non-Windows stubs, `pub use`), new `src/overlay/spike_picker.rs`, `src/overlay/mod.rs` | `center_rect_px` + the table-driven unit tests; Win32 wrappers; `SpikeApp` state machine; report lines; `--spike-picker` dispatch; exit code; run `cargo test --locked` + `cargo build` (debug) clean |
| 51-02 Item corpus | 1 (parallel; no file overlap with 51-01) | `.gitattributes`, `tests/fixtures/item-text/**`, `tests/item_corpus.rs`, one CLAUDE.md fixtures-table row (`tests/fixtures/item-text/`) | `.gitattributes` first; fetch + convert verified samples to CRLF; reconstructed samples + negatives; sidecars; README (verified/reconstructed list, author capture list with how-to, plain-vs-advanced note, credits); well-formedness test; `git ls-files --eol` check |
| 51-03 Run and verdict | 2 (needs 51-01) | `.planning/phases/51-.../51-SPIKE.md` | run `cargo run --bin ff -- --spike-picker` once (capture the printed report, monitor/DPI), write GO / NO-GO, the NOACTIVATE decision, ground-label = unknown, the end-of-milestone manual list (visual look over the live game, taskbar really empty, focus feel, multi-DPI monitors, flash), pointers for Phases 53 / 55 (re-place when HWND is new, hide picker with root, re-host via `&mut Ui` if NO-GO) |

CLAUDE.md: add the corpus row (permanent). Do not document `--spike-picker` there (it is removed in Phase 55); describe it in `51-SPIKE.md`. Do not touch README.md / CHANGELOG.md.

## Sources

### Primary (HIGH)
- Crate sources read directly: egui 0.36.1 `context.rs`, `viewport.rs`; eframe 0.36.1 `native/wgpu_integration.rs`, `run.rs`, `winit_integration.rs`, `epi.rs`; egui-winit 0.36.1 `lib.rs`; winit 0.30.13 `platform_impl/windows/{window_state,window,event_loop}.rs`; windows-sys 0.61.2 feature/symbol greps.
- Repo: `src/overlay/win.rs`, `src/overlay/mod.rs`, `src/overlay/screenshot.rs`, `src/skin/window.rs`, `tests/isolation_guard.rs`, `.gitattributes`, `Cargo.toml`, `Cargo.lock`.
- EE2 fixtures and parser: https://github.com/Kvan7/Exiled-Exchange-2/blob/dev/renderer/specs/Parser/items.ts , `.../renderer/specs/Parser/magic-name.test.ts`, `.../renderer/src/parser/Parser.ts`.

### Secondary (MEDIUM)
- https://kvan7.github.io/Exiled-Exchange-2/quick-start (Ctrl+C "under cursor, if any").
- https://www.pathofexile.com/forum/view-thread/3084078 , https://pathofexile.com/forum/view-thread/3545023 (plain vs advanced copy, via search summary; not read in full).
- Third-party tests with item text (not read in full, only snippets): https://github.com/intinig/dr-peste-redux (`src/itemtext.rs`), Exile-UI `data/english/client.txt` (class strings).

### Tertiary (LOW)
- Ground-label behaviour: no source; unknown.

## Metadata

**Confidence breakdown:**
- Viewport mechanics and Win32 recipe: HIGH (source-read), except taskbar-refresh behaviour (A1).
- Standard stack / reuse: HIGH.
- Corpus verbatim samples: HIGH for the text, MEDIUM for "is this what plain Ctrl+C gives".
- Reconstructed samples and class names: LOW (invented, flagged).
- Pitfalls: MEDIUM-HIGH.

**Research date:** 2026-12-06
**Valid until:** 2026-12-20 for corpus sources (EE2 `dev` moves); the crate-version facts are pinned by `Cargo.lock`.
