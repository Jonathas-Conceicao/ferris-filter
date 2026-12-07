# Phase 51: Spikes and Item Sample Corpus - Pattern Map

**Mapped:** 2026-12-06
**Files analyzed:** 10 new/modified (plus the corpus sample set)
**Analogs found:** 9 / 10 (the corpus .txt/.expected.json data files have no code analog; only the test and the attribute rule do)

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `src/skin/window.rs` (add `center_rect_px` + tests) | utility (pure math) | transform | `dock_rect_px` + its tests in the same file (lines 28-50, 109-171) | exact |
| `src/overlay/win.rs` (new wrappers in `imp`, stubs, `pub use`) | utility (raw Win32) | request-response | `dock_left`, `find_game_window`/`find_callback`, `foreground_is_game_or_overlay` in same file | exact |
| `src/overlay/spike_picker.rs` (new, debug-only) | debug harness / eframe App | event-driven (frame loop state machine) | `src/overlay/screenshot.rs` (module gating + doc) and `run_screenshot` in `mod.rs` | role-match |
| `src/overlay/mod.rs` (`mod` line + dispatch in `launch()`) | config / entry dispatch | request-response | `#[cfg(debug_assertions)] pub(crate) mod screenshot;` + `screenshot::parse` block | exact |
| `tests/item_corpus.rs` (new) | test | file-I/O | `tests/filter_roundtrip.rs` (fixture reads by `CARGO_MANIFEST_DIR`, `fs::read`) | role-match |
| `tests/fixtures/item-text/*.txt` | fixture | file-I/O | `tests/fixtures/parser/filterblade.filter` (byte-exact fixture) | role-match |
| `tests/fixtures/item-text/*.expected.json` | fixture (oracle sidecar) | file-I/O | `tests/fixtures/seed-prices.json` / `seed-styles.json` (frozen JSON oracles) | partial |
| `tests/fixtures/item-text/README.md` | doc | - | none in code; follow the RESEARCH checklist | none |
| `.gitattributes` | config | - | the `tests/fixtures/parser/*.filter -text` lines (line 8-9) | exact |
| `CLAUDE.md` (one fixtures-table row) | doc | - | the `tests/fixtures/seed-prices.json, ...` row (line 37) | exact |
| `.planning/phases/51-.../51-SPIKE.md` | doc (verdict) | - | none; planner follows CONTEXT/RESEARCH | none |

## Pattern Assignments

### `src/skin/window.rs` - add `center_rect_px` (utility, transform)

**Analog:** `dock_rect_px` in the same file. Put the new fn directly after it (after line 50), before the `#[cfg(windows)] primary_work_area_px`.

**Core pattern** (lines 28-50), reuse the `DockPx` struct as the return type and the scale guard idiom:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DockPx { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }

pub fn dock_rect_px(work_area_px: Rect, scale: f32, width_pt: f32) -> DockPx {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let work_w = work_area_px.width().round() as i32;
    let w = ((width_pt * scale).round() as i32).min(work_w);
    DockPx {
        x: work_area_px.min.x.round() as i32,
        y: work_area_px.min.y.round() as i32,
        w,
        h: work_area_px.height().round() as i32,
    }
}
```
Imports already present: `use egui::{Rect, pos2, vec2};` (line 12). The RESEARCH signature `center_rect_px(target_px: Rect, scale: f32, size_pt: Vec2) -> DockPx` needs `Vec2` added to that import (or take `(f32, f32)`).

**Test pattern** (lines 109-171): a local helper `wa(x0,y0,x1,y1) -> Rect` and one `#[test]` per case asserting a whole `DockPx { x, y, w, h }` with `assert_eq!`; names like `dock_px_second_monitor_150`, `dock_px_negative_origin_200`, `dock_px_clamps_to_narrow_work_area`, `dock_px_bad_scale_is_one`. Copy:
```rust
fn wa(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
    Rect::from_min_max(pos2(x0, y0), pos2(x1, y1))
}
#[test]
fn dock_px_negative_origin_200() {
    let d = dock_rect_px(wa(-2560.0, 0.0, 0.0, 1400.0), 2.0, 660.0);
    assert_eq!(d, DockPx { x: -2560, y: 0, w: 1320, h: 1400 });
}
```
Reuse the existing `wa` helper (do not redefine it). Add `center_px_*` tests for the RESEARCH table (100/125/150/200%, negative origin, right monitor with taskbar, clamp, bad scale). Update the module doc (lines 8-10) to mention the centring.

---

### `src/overlay/win.rs` - new Win32 wrappers (utility, request-response)

**Analog:** the existing `imp` module (cfg(windows) at line 88, cfg(not(windows)) stub at 723, `pub use imp::{...}` at 858-865). Three edits are needed for every new wrapper: real fn in the windows `imp`, stub in the non-Windows `imp`, name added to the `pub use` list (alphabetical, rustfmt-wrapped).

**Import block to extend** (lines 122-127). Add `GetWindowLongPtrW, SetWindowLongPtrW, GetWindowRect, GWL_EXSTYLE, WS_EX_TOPMOST, WS_EX_TOOLWINDOW, WS_EX_APPWINDOW, SWP_FRAMECHANGED`; `GetDpiForWindow` goes in the existing `windows_sys::Win32::UI::HiDpi` use (line 115). `HWND_TOPMOST`, `SW_HIDE`, `SW_SHOWNOACTIVATE`, `SWP_NOACTIVATE`, `ShowWindow`, `SetWindowPos`, `EnumWindows`, `GetWindowTextW`, `GetWindowThreadProcessId`, `GetForegroundWindow`, `IsWindowVisible`, `GetCurrentProcessId` are already imported.
```rust
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, HWND_TOPMOST,
    IsIconic, IsWindow, IsWindowVisible, SPI_GETWORKAREA, SW_HIDE, SW_RESTORE,
    SW_SHOWNOACTIVATE, SW_SHOWNORMAL, SWP_NOACTIVATE, SWP_NOOWNERZORDER, SetForegroundWindow,
    SetWindowPos, ShowWindow, SystemParametersInfoW,
};
```

**Handle newtype + `unsafe impl Send` with SAFETY comment** (lines 130-140, 200-205, 335-340). A raw-HWND handle returned to `spike_picker.rs` should be an `isize` or a small newtype following this shape so the spike module has no `unsafe`:
```rust
pub struct GameWindow(HWND);
// SAFETY: same argument as `OverlayWindow`: an opaque handle value ... only ever passed back to user32; no bytes behind it are dereferenced.
unsafe impl Send for GameWindow {}
```

**Placement pattern for `place_window_px`** (copy `dock_left`, lines 253-281): two-pass `SetWindowPos` with `HWND_TOPMOST`, comment about WM_DPICHANGED, result AND-accumulated. Add `SWP_FRAMECHANGED` to the flags per RESEARCH:
```rust
for _ in 0..2 {
    // SAFETY: `w.0` is our own window's HWND ...; SWP_NOACTIVATE keeps focus where it is ...
    let r = unsafe {
        SetWindowPos(w.0, HWND_TOPMOST, d.x, d.y, d.w, d.h, SWP_NOACTIVATE | SWP_NOOWNERZORDER)
    };
    ok &= r != 0;
}
```

**EnumWindows by pid + title pattern for `find_own_window_by_title`** (copy `FindCtx` + `find_callback` + `find_game_window`, lines 342-345, 372-422): a ctx struct on the caller's stack passed as `lparam`, callback casts `lparam as *mut Ctx`, `GetWindowThreadProcessId` for pid, `GetWindowTextW` into a `[0u16; 256]`, return 0 to stop / 1 to continue; `GetCurrentProcessId()` for own pid. Key excerpt:
```rust
unsafe extern "system" fn find_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
    // SAFETY: `lparam` is the pointer to the `FindCtx` ... kept alive on its stack for the whole `EnumWindows` call
    let ctx = unsafe { &mut *(lparam as *mut FindCtx) };
    let mut buf = [0u16; 256];
    // SAFETY: writes at most `buf.len()` units into a live local of that capacity.
    let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    ...
    ctx.found = hwnd; return 0;
}
// in find_game_window:
let own_pid = unsafe { GetCurrentProcessId() };
let mut ctx = FindCtx { own_pid, found: std::ptr::null_mut() };
unsafe { EnumWindows(Some(find_callback), &mut ctx as *mut FindCtx as LPARAM); }
(!ctx.found.is_null()).then_some(GameWindow(ctx.found))
```
Difference: the spike matches the own pid (`==`), where `find_callback` skips it, and compares the title exactly; do not filter by `IsWindowVisible` before the first show (the window may still be hidden mid-sequence).

**Foreground read** (lines 311-315, 447-452): `let fg = unsafe { GetForegroundWindow() };` with `// SAFETY: takes no arguments and returns a handle or null.` Wrap as `foreground_hwnd() -> isize`.

**Hide/show for style change** (lines 154-169): `ShowWindow(h, SW_SHOWNOACTIVATE)` / `SW_HIDE`; each `unsafe` block has a `// SAFETY:` line giving handle provenance. For the spike HWND the provenance is "found by own pid + exact title".

**Non-Windows stub pattern** (lines 723-856): every fn gets a no-op/`None`/`false`/`0` stub with `_`-prefixed parameters, and any handle type gets a unit-struct stand-in (`pub struct GameWindow;`).
```rust
pub fn dock_left(_w: &OverlayWindow, _width_pt: f32) -> bool { false }
```

**Re-export** (lines 858-865): add the new names into the sorted `pub use imp::{ ... }` list.

**Test pattern** (lines 912-960, `#[cfg(all(test, windows))] mod tests`): smoke tests that call the real API and assert plausibility (`target_monitor_has_a_plausible_work_area_and_scale`). Use it only for stateless wrappers (e.g. `foreground_hwnd` does not panic); window-mutating wrappers are covered only by the spike run.

---

### `src/overlay/mod.rs` - module line and dispatch (entry dispatch)

**Analog:** the screenshot gating in the same file.

**Module declaration** (lines 30-31), add a sibling in alphabetical position (after `shell`? the list is alphabetical: `screenshot`, `shell`, `sound_files`, `spike_picker` goes after `sound_files`):
```rust
#[cfg(debug_assertions)]
pub(crate) mod screenshot;
```

**Dispatch** (lines 57-67): placed before `instance::acquire()` (line 78) so no instance guard/hotkey/tray exists:
```rust
// Debug builds only: `ff --screenshot <png> ...` renders the shell from a temp home and
// exits, with no instance guard, hotkey or tray (see `screenshot`).
#[cfg(debug_assertions)]
match screenshot::parse(std::env::args().skip(1)) {
    Ok(Some(shot)) => return run_screenshot(shot),
    Ok(None) => {}
    Err(message) => { eprintln!("ff: {message}"); return Ok(()); }
}
```
Add the RESEARCH `if std::env::args().skip(1).any(|a| a == "--spike-picker") { return spike_picker::run(); }` block under the same `#[cfg(debug_assertions)]`, directly after it. Note the existing `#[cfg(debug_assertions)] match ...` form: an attribute on an `if` expression statement is fine, but wrap in a block or a `fn` if rustc objects.

**`run_native` call shape to copy for the spike root** (`run_screenshot`, lines 166-183, and `native_options`, 151-164):
```rust
eframe::run_native(
    "ferrisfilter-screenshot",
    native_options(),
    Box::new(move |cc| { let skin = crate::skin::install(&cc.egui_ctx); Ok(Box::new(app::OverlayApp::new_screenshot(skin, shot))) }),
)
```
The spike builds its own small `NativeOptions` with the same builder chain minus the size: `.with_title(..).with_always_on_top().with_decorations(false).with_resizable(false).with_taskbar(false).with_active(false)` (lines 152-159) and needs no skin install. After `run_native` returns, call `std::process::exit(code)` (see the `run_and_return` comment, lines 130-133).

---

### `src/overlay/spike_picker.rs` (debug harness, event-driven)

**Analog:** `src/overlay/screenshot.rs` for module shape; `src/overlay/app.rs` for the eframe 0.36 `App` trait use (`ui` + optional `logic`, `win::from_frame(frame)`, `request_repaint_after` at about line 4144).

**Module doc style** (screenshot.rs lines 1-15): a `//!` header naming the flag, saying the module is compiled out of release builds, and what it refuses to touch. For the spike, state that it never calls `app::resolve_root`, `settings::load` or `locations::from_env` (so no env guard is needed) and contains no `unsafe`.

**Imports shape** (screenshot.rs lines 17-19): `use std::...; use super::shell::...;`. For the spike: `use super::win;`, `use crate::skin::window::{center_rect_px, DockPx};`, `std::sync::atomic`, `std::sync::{Arc, Mutex}`.

**Core pattern (from RESEARCH, adapted to the repo):** `impl eframe::App for SpikeApp { fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) }`; call `ctx.show_viewport_immediate(ViewportId::from_hash_of("spike-picker"), builder, |_ui, class| ...)` every frame, `ctx.request_repaint()`, and verdict via shared state then `ctx.send_viewport_cmd(egui::ViewportCommand::Close)`. Target rect via the existing chain `win::target_monitor()` -> `win::monitor_work_area_px(&m)` + `win::monitor_scale(&m)` -> `center_rect_px`. Report format: one `PASS`/`FAIL name: detail` line per check on stderr (`eprintln!("ff: ...")` is the repo's console idiom in debug builds), exit code 0 = go.

**Pitfall to carry:** `screenshot.rs` is `pub(crate)` and gated with `#[cfg(debug_assertions)]` at the `mod` line only, not inside the file; do the same.

---

### `tests/item_corpus.rs` (test, file-I/O)

**Analog:** `tests/filter_roundtrip.rs` (fixtures read byte-exact, manifest-relative).

**Imports / helpers** (lines 1-13):
```rust
use std::fs;
use std::path::Path;

fn manifest() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}
```
**Byte-exact read** (lines 41-46): `fs::read(manifest().join("tests/fixtures/parser/filterblade.filter")).unwrap()`, "never normalized (no CRLF->LF)". Use `fs::read` for the `.txt` files to count `\r\n` vs bare `\n` and bare `\r`; use `fs::read_to_string` + `serde_json::from_str::<serde_json::Value>` for the sidecars (same call used in `tests/cli_errors.rs:244`).

**Diagnostic style** (lines 22-39): panics carry a label plus byte offset and an `escape_ascii()` window; copy the idea (file name + first offending offset) for the CRLF check.

**Directory walking** (`tests/isolation_guard.rs` lines 18-28, `rs_files`): `fs::read_dir(dir)`, `e.path()`, extension check `p.extension().is_some_and(|x| x == "rs")`. Adapt to `.txt`/`.json`, sorted for stable output. Also reuse its `rel()` idea (strip `ROOT`, replace `\\` with `/`) for messages.

**`.gitattributes` guard:** `fs::read_to_string(manifest().join(".gitattributes"))` and assert it contains the line `tests/fixtures/item-text/*.txt -text`. Normalise `\r\n` when comparing lines (`str::lines()`).

**Isolation:** the test spawns nothing, so `isolation_guard.rs` (which only inspects `cargo_bin(` spawns, lines 53-80) is unaffected. Do not use `assert_cmd` here.

---

### `tests/fixtures/item-text/*.txt` and `*.expected.json` (fixtures)

**Analog:** `tests/fixtures/parser/*.filter` (committed, `-text`, byte-exact) and `tests/fixtures/seed-prices.json` (frozen JSON oracle). No existing sidecar-per-sample convention; use the RESEARCH key list. Naming per RESEARCH table (`normal-helmet-superior.txt` etc., `<stem>.expected.json`). Files must be written with CRLF by a script (the Write tool emits LF) after `.gitattributes` is in place; verify with `git ls-files --eol tests/fixtures/item-text`.

---

### `.gitattributes` (config)

**Analog:** lines 7-9 of the file:
```gitattributes
# Parser fixtures must keep their exact bytes (CRLF/LF/no-final-newline); never renormalize.
tests/fixtures/parser/*.filter -text
tests/fixtures/v04-dynamic.filter -text
```
Add directly after, same comment style:
```gitattributes
# Item-text samples keep the clipboard's exact bytes (CRLF); never renormalize.
tests/fixtures/item-text/*.txt -text
```
The file already has `* text=auto` and `*.md text` (so README.md and the `.expected.json` stay normal text). Note there is no `*.txt` rule today; the `-text` line must come after `* text=auto` (it does).

---

### `CLAUDE.md` (docs, one row)

**Analog:** the fixtures row of the Repository layout table (line 37): `| \`tests/fixtures/seed-prices.json\`, ... | **Committed test fixtures** ... |`. Add one row in the same table, same bold lead, e.g. for `tests/fixtures/item-text/` (verified / reconstructed samples, CRLF kept via `.gitattributes`, `*.expected.json` oracles, read by `tests/item_corpus.rs`). Do not mention `--spike-picker` (removed in Phase 55). Keep README.md / CHANGELOG.md untouched (project rule).

---

## Shared Patterns

### Raw Win32 only in `win.rs`, every `unsafe` justified
**Source:** `src/overlay/win.rs` (module doc lines 1-5; every block has `// SAFETY:`)
**Apply to:** all new wrappers. `spike_picker.rs` and `src/skin/window.rs` callers contain no `unsafe` (note `src/skin/window.rs` has its own `primary_work_area_px` with SAFETY comments, but the new `center_rect_px` is pure).

### Never activate the window; visibility via raw `ShowWindow`
**Source:** `win.rs::reveal` (154-161), `dock_left` (`SWP_NOACTIVATE`, 264-279)
**Apply to:** spike placement/show sequence. Use `SW_SHOWNOACTIVATE`, never egui's visibility command, never `WS_EX_NOACTIVATE` (documented in win.rs; RESEARCH decision A7).

### Physical-pixel placement, two `SetWindowPos` passes
**Source:** `win.rs::dock_left` (262-279)
**Apply to:** `place_window_px`.

### Debug-only gating, compiled out of release
**Source:** `src/overlay/mod.rs` 30-31 and 57-67
**Apply to:** `spike_picker` mod line and dispatch. New `win.rs` wrappers are NOT gated (plain `pub`, reusable by Phase 55).

### Non-Windows stub parity
**Source:** `win.rs` `#[cfg(not(windows))] mod imp` (723-856) and `skin/window.rs::primary_work_area_px` stub (80-84)
**Apply to:** every new `win.rs` function.

### Byte-exact fixtures
**Source:** `.gitattributes` lines 7-9, `tests/filter_roundtrip.rs` header comment
**Apply to:** corpus `.txt` files and the corpus test (`fs::read`, no normalisation).

### Test isolation
**Source:** `tests/isolation_guard.rs` (spawn scan, lines 52-80; only `cargo_bin(` spawns are policed)
**Apply to:** do not add a test that spawns `ff --spike-picker` (RESEARCH recommends against; if ever added it needs both `FERRISFILTER_HOME` and `FERRISFILTER_GAME_DIR` pinned or the guard fails).

## No Analog Found

| File | Role | Data Flow | Reason |
|------|------|-----------|--------|
| `src/overlay/spike_picker.rs` second-window logic (`show_viewport_immediate`) | harness | event-driven | No code in the repo opens a second OS window / immediate viewport (`grep` shows only the single root window); use RESEARCH "Spike design" and "Code Examples" |
| `tests/fixtures/item-text/README.md` | doc | - | No fixture README exists; content dictated by CONTEXT (verified/reconstructed per file, author capture list, capture how-to) |
| `51-SPIKE.md` | doc | - | New artefact type |
| Sidecar JSON schema | fixture | - | No existing per-fixture expected-values files; use RESEARCH "Sidecar format" |

## Metadata

**Analog search scope:** `src/overlay/{mod,win,screenshot}.rs`, `src/skin/window.rs`, `src/bin/ff.rs`, `tests/*.rs` (filter_roundtrip, isolation_guard, cli_errors), `tests/fixtures/`, `.gitattributes`, `CLAUDE.md`
**Files scanned:** about 10 read or grepped
**Pattern extraction date:** 2026-12-06
