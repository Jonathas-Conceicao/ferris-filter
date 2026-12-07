# Phase 53: Pick Hotkey and Capture - Research

**Researched:** 2026-12-06
**Domain:** Rust / egui overlay on Windows: a second global hotkey (`global-hotkey` 0.8), safe single `Ctrl+C` capture over `SendInput`, Win32 clipboard save/restore, CONFIG keybind row, `ff-settings.json` key
**Confidence:** HIGH for the existing-code map (read from this tree, line numbers valid at commit 8a5bc69); MEDIUM for in-game behaviour of plain Ctrl+C (unverified in PoE2, see A1)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions

**Registration and gate**
- Registered system-wide like show / hide (always while `ff` runs), but it ACTS only when PoE2 itself is the foreground window (title AND `PathOfExile*` process image, `find_game_window` + `game_is_foreground`), checked in the handler and again right before the keys go out. Pressed elsewhere it sends no key and the status line says why.
- Pressed while the overlay (or picker) is in front: no key; status `Hover an item in game, then press <chord>`.
- The keybind row's tooltip says the chord is taken system-wide while ff runs (e.g. Find in Files in editors) and can be changed.
- One registrar with slots (`toggle`, `pick`) generalising `HotkeyRuntime`; drain the receiver and dispatch by id. Apply registers both new chords first, all or none, with rollback; the two chords must differ (`Same as Show / hide` refusal on the button); Quit releases both.
- While a keybind row is capturing, a press of either live chord is taken as the captured chord.

**CONFIG and settings**
- Second row in the Overlay section, `Pick item` (label at planner's discretion, short), same game keybind button, capture flow, refusal labels, reserved list.
- The Overlay heading's single Reset to defaults restores BOTH chords as one pending edit (greyed only when both are already default).
- `pick_hotkey` key in `ff-settings.json`, same validation / start-up fallback / warning / unknown-key preservation / "unusable settings file refuses an Apply with a chord edit" rules as `hotkey`. Debug screenshot gets `--pick-hotkey <chord>` alongside `--hotkey`.

**Capture**
- Own step plan beside `reload_steps()` in `chat.rs` (not a reuse of it): wait (about 600-800 ms max) for the chord's keys to be physically released (never synthesise key-ups); re-check foreground; save clipboard text + `clipboard_sequence()`; send one `Chord(Ctrl, C)` (never Ctrl+Alt+C); poll every ~48 ms up to ~800 ms until the sequence changed AND the text starts with `Item Class:` (or a gem's `Rarity: Gem`); restore the saved text only when there was saved text and the sequence still equals the post-copy value; a pick that copied nothing never touches the clipboard. No retry.
- Test: exactly one `Chord(Ctrl, C)` per press, with the fake `InputSink`.
- `can_start_pick()` refuses before any key while a popup, a drag, a keybind capture, an Apply / in-game reload, another pick or no loaded filter is active; one pick in flight, extra presses dropped.
- Status messages for: not in game, keys still held (`Release the pick keys, then press again`), nothing copied (no item under the cursor, chat open, or an elevated game), non-English / not an item.
- Worker thread; result polled on the UI thread next to the reload poll; glue in its own file (e.g. `src/overlay/app/picker_glue.rs`) to keep `app.rs` merges small.
- Until Phase 55: a successful pick shows a short parsed summary in the status line (temporary). If Phase 52's parser is not merged yet (parallel worktrees), show `Copied <Item Class> item` from the first lines; Phase 55 wires the real parser.

### Claude's Discretion
- Exact timings within the ranges, message wording (short, game-like), row label.

### Deferred Ideas (OUT OF SCOPE)
- Registering the pick chord only while the game is in front (Future).
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| PICK-01 | `Ctrl+Shift+F` (default) with PoE2 itself foreground picks the hovered item; elsewhere no key and the status line says why | Slot dispatch of `GlobalHotKeyEvent` (sec. Dispatch), `win::foreground_game()` helper, gate order, status via `apply_message` (sec. Status) |
| PICK-02 | Second keybind row, same capture / reserved / in-use checks, chords differ, saved as `pick_hotkey` by Apply (registered first, all or none), Reset restores both as one edit | `HotkeyRuntime` slots + two-chord swap, `ConfigState.pick_pending`, `RejectReason::{SameAsShowHide,SameAsPickItem}`, `settings.rs` key + `render_chords`, `apply_all.rs` `SettingsPart` |
| PICK-03 | Wait for chord release, exactly one Ctrl+C (never Ctrl+Alt+C, never a synthesised key-up), accept only when sequence changed and text is item text, no retry | `pick_steps()` plan, new `Step` variants, `WinSink` pick mode, chord-key VK table (sec. Capture) |
| PICK-04 | Clipboard text restored unless something else copied meanwhile; nothing copied never touches clipboard | Reuse of `ours` / `clipboard_sequence` guard, `RestoreClipboard` variant that never clears (sec. Clipboard) |
| PICK-05 | Refused before any key while popup / drag / capture / Apply-reload / other pick / no filter; every failure shows a message | `can_start_pick()` (sec. Gate) and the failure-message table |
</phase_requirements>

## Summary

Everything the phase needs already exists in a reusable form, and the existing design is strongly single-slot, so the work is "generalise to two slots, add one new worker plan, add one row". The show / hide chord lives in `HotkeyRuntime` (`src/overlay/hotkey.rs:60`), one `live`/`shown` chord, a register-new-then-unregister-old swap (`begin_swap`/`finish_swap`/`abort_swap`, hotkey.rs:168-217) and one `GlobalHotKeyEvent` `try_recv` per frame (`app.rs:3920`). The reload worker (`chat::ReloadSend` + `WinSink`, chat.rs:240/312) already gives the exact patterns the pick needs: a fake-able `InputSink`, foreground re-checks before each key group, clipboard save with a sequence-number guard, and a result polled on the UI thread (`app.rs:4121`).

The three real design risks are not in the Win32 calls but in the glue: (1) a pick's failure messages land in a window that is usually hidden, so the user may never see "the clear reason why not" unless the glue reveals the overlay (recommended, see D3); (2) the single-slot hotkey state machine in `app.rs` (stale saved chord, retry-with-no-live-chord, `hotkey_base`, `pick_hotkey` naming collision) has many tests that must keep passing while a second slot is added; (3) swapping the two chords in one Apply (A,B to B,A) makes the new toggle chord equal the pick's still-registered chord, which the OS (and `global-hotkey`) refuses as `AlreadyRegistered`, so the all-or-none swap needs a two-phase path for that one case.

**Primary recommendation:** Generalise `HotkeyRuntime` with a `Slot { Toggle, Pick }` enum and keep every existing single-slot method working on `Slot::Toggle` (so existing tests stay green); add the capture as new `Step` variants plus `pick_steps()` in `chat.rs` run by an extended `WinSink`; put all pick state, gate, dispatch and result polling in `src/overlay/app/picker_glue.rs` (same `impl super::OverlayApp` pattern as `throttle_glue.rs`); write pick messages through the existing `apply_message` event slot so no `shell::event_from` / `StatusInputs` signature changes.

## Project Constraints (from CLAUDE.md)

- Milestone rules: agents add **no changelog entries** during a milestone; a bug introduced and fixed in-milestone is never mentioned outside `.planning/`. README/CHANGELOG are hand-written by the author (wrap at 70 chars if touched; do not touch).
- CLAUDE.md "Everything from Repository layout down is that reference — keep it accurate": the plan must list and update the sentences this phase invalidates (see "CLAUDE.md sentences to update").
- Tests pin `FERRISFILTER_HOME` / `FERRISFILTER_GAME_DIR` on every spawn (`tests/isolation_guard.rs`); lib tests never resolve the real folder; only `src/locations.rs` asks the OS. No test may register a real global hotkey or touch the real clipboard / `SendInput` (the `FakeRegistrar` and fake `InputSink` exist for this).
- Overlay UI "not texty": explanations are tooltips, status is one line.
- Debug-only screenshot mode is compiled out of release; new screenshot flags follow the same rules (temp-folder pin, never applies/syncs/reloads).
- Hotkey registration must stay on the thread that created `GlobalHotKeyManager` (main/UI thread): never move `register`/`unregister` to the pick worker.
- Windows-only code lives in `win.rs` `mod imp` with a stub twin (win.rs:895-1062); every new `win::` function needs both.
- Nightly toolchain, `cargo test --locked` is the CI command (`ci.yml`).

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Global chord registration, id to slot dispatch | OS hotkey service (`hotkey.rs`, UI thread) | App event loop (`app.rs` drain) | Thread affinity of the hidden hotkey window |
| Pick gate (`can_start_pick`) | UI thread glue (`picker_glue.rs`) | `win.rs` foreground queries | Needs UI state (popups, drag, capture) |
| Wait-for-release, Ctrl+C, poll clipboard, restore | Worker thread (`chat.rs` plan + `WinSink`) | `win.rs` wrappers | Blocking waits must not stall egui; same as reload |
| Result to status message | UI thread (`picker_glue.rs` poll) | `shell::status_for` event slot | Only the UI thread owns `OverlayApp` |
| Chord capture, refusal captions | UI (`app.rs` `capture_frame`, `chord.rs`) | `config_view.rs` draw | Existing capture runs first thing in `ui()` |
| Chord persistence | `ff-settings.json` via `apply_all.rs` + `settings.rs` | `config_state.rs` pending edit | Chord is not in styles/tiers files |

## Standard Stack

No new crates. Everything is already in `Cargo.toml` [VERIFIED: Cargo.toml:46,52].

| Library | Version | Purpose | Why |
|---------|---------|---------|-----|
| `global-hotkey` | 0.8 (0.8.0 in cargo registry) | `RegisterHotKey` wrapper, `GlobalHotKeyEvent` channel | Already used; `HotKey::id()` is derived from modifiers+code so each chord has a distinct event id [VERIFIED: registry source `src/lib.rs`, `platform_impl/windows/mod.rs`] |
| `windows-sys` | 0.61 | `SendInput`, `GetAsyncKeyState`, clipboard | Features needed are already enabled (`Win32_UI_Input_KeyboardAndMouse`, `Win32_System_DataExchange`); **no Cargo.toml change** |
| `egui` / `eframe` | 0.36 line | UI | Existing |
| `tempfile` | existing dev use | Temp homes in app tests | Existing |

No `npm`/`pip` packages are involved, so the Package Legitimacy Audit is not applicable: **no external packages are installed by this phase** (slopcheck not run; nothing to verify).

## Existing Code Map (with file:line)

All paths relative to repo root; lines at commit 8a5bc69.

### Hotkey registration - `src/overlay/hotkey.rs`
- `HotkeyRegistrar` trait (`register`/`unregister`, hotkey.rs:28-32); real impl on `GlobalHotKeyManager` maps `global_hotkey::Error::AlreadyRegistered` to `RegisterError::InUse` (hotkey.rs:34-50). `FakeRegistrar` (`#[cfg(test)]`, :262) logs `register <chord>` / `unregister <chord>` and refuses chords in `taken`.
- `HotkeyRuntime` (:60): `registrar: Option<Box<dyn HotkeyRegistrar>>`, `live: Option<Chord>`, `shown: Chord`, `failure: Option<String>`. `startup(registrar, saved)` (:83) registers `saved.unwrap_or(DEFAULT)`; if a non-default saved chord fails it registers `DEFAULT` and returns the warning ``"`hotkey` {wanted} is in use by another app, so {DEFAULT} is used"`` (:107-121); if the default itself fails the runtime holds no live chord and `failure_line()` is shown by the tray (:240). `inert(shown, reason)` (:135) for screenshot mode / tests.
- Swap: `begin_swap(new)` (:168) is a no-op when `new == live`, else registers `new` and returns the finished status sentence on refusal (`"<new> is in use by another app. <old> still works; nothing was applied."`); `finish_swap` (:196) unregisters old and makes `new` live; `abort_swap` (:210) unregisters only `new`. `release()` (:222) unregisters the live chord and drops the registrar (Quit). `tooltip()` (:232) = `FerrisFilter — <chord> to toggle`.
- `live_id()` (:156) is the single id the event loop compares against.
- Header close tooltip uses `self.hotkey.shown().text()` (`app.rs:4246`); tray uses `hotkey.tooltip()` / `failure_line()` at launch (`mod.rs:115`) and after Apply (`app.rs:2239`, `TrayHandles::set_hotkey_state` tray.rs:138).

### Chord model - `src/overlay/chord.rs`
- `Chord { ctrl, shift, alt, key: ChordKey }` (:33), `DEFAULT` = `Ctrl+Shift+Z` (:77), `RESERVED` list (:96, includes `Ctrl+C`; **`Ctrl+Shift+F` is not reserved**), `parse` (:354), `is_bindable` (:402), `modifiers()` / `code()` / `id()` (:407-428). `ChordKey` (:42) has **no virtual-key mapping**; the file's doc says `VK_OEM_*` come from a fixed US table only for registration names (lines 14-16). A pick-release check therefore needs a new `ChordKey::vk() -> u16` (letters = ASCII, digits = 0x30+n, F1-F24 = 0x6F+n, named keys explicit; OEM keys the US codes used by `code()`).
- Capture: `RejectReason` (:604, four variants, `caption()` :614), `CaptureState { rejected, last_held }` (:626), `CaptureInput` (:634, struct literal built in `app.rs:3003` and in chord tests), `CaptureStep::{Continue,Cancel,Commit(Chord)}` (:651), `capture_step` (:663), `held_caption` (:587).

### Win32 wrappers - `src/overlay/win.rs` (Windows mod `imp` starts :95; stub twin :895-1062)
- Process/title gate: `is_game_title` / `is_game_exe` / `is_game_window` (:44-57), `GameWindow(HWND)` is `Send` (:345-349), `find_game_window()` (:418: `EnumWindows`, visible, title contains "path of exile", process image starts with `pathofexile`, own pid skipped), `game_is_foreground(&GameWindow)` (:615: `GetForegroundWindow() == game.0`). **There is no single "is the game foreground" call**: `foreground_is_game_or_overlay` (:320) matches title only and is true for the overlay too, so the pick must use `find_game_window()` then `game_is_foreground()` (a new `win::foreground_game() -> Option<GameWindow>` helper wrapping both is recommended, with a stub returning `None`).
- Input: `modifiers_held()` (:622, Ctrl/Shift/Alt only), private `key_down(vk)` (:631; **make a `pub fn keys_down(vks: &[u16]) -> bool`** for the chord's main key), `send_tap` / `send_chord(modifier, vk)` (:698/:703; one atomic `SendInput` batch `mod down, key down, key up, mod up`; a short count is the only reported failure, UIPI blocking is **not** detectable, see win.rs:672-678), `focus_game` (:594, **not used by the pick**: the game is already foreground).
- Clipboard: `ClipboardOwner(HWND)` from the cached overlay window (`clipboard_owner`, :732), `open_clipboard` retries 5x10 ms (:748), `read_clipboard_text` (:766; `Ok(None)` = no text, `Err` = advertised but unreadable), `write_clipboard_text` -> sequence after write (:800), `clear_clipboard` (:847), `clipboard_sequence()` (:857).

### Reload step plan and sinks - `src/overlay/chat.rs`
- `Key {Enter, Ctrl, V}` with `vk()` (:48-63; **add `Key::C = 0x43`**), `Step` enum (:67-90), `InputSink::run(&Step) -> Result<(), String>` (:93), `reload_steps()` (:109), `execute(sink, steps)` (:136: stops at first error, restores clipboard once if it was saved and not yet restored, a failed final restore never fails the run), `ReloadSend::{start, is_running, poll}` (:240-289; `start` returns false if one is in flight and spawns a thread that sends one result then calls `notify`), `MODIFIER_HELD` / `WORKER_STOPPED` (:235/:238), `WinSink` (:312; `saved: Option<Option<String>>`, `ours: Option<u32>`; `RestoreClipboard` (:379-395) restores only when `ours == Some(clipboard_sequence())`, and clears the clipboard when the saved state was "no text"). Test doubles: `RecordingSink`, `FailingSink` (chat.rs:519-545), `settle()` for workers (:802).
- **Consequence for the pick:** the existing `RestoreClipboard` arm clears the clipboard when there was no saved text (`Some(None) => clear_clipboard`). CONTEXT says restore **only when there was saved text**, so the pick needs its own restore behaviour (a `Step::RestorePickClipboard` variant, or a sink flag). Do not reuse the arm as is.

### Settings - `src/settings.rs`
- `Settings.hotkey: Option<String>` + `hotkey_invalid: bool` (settings.rs:61-65), `saved_hotkey()` (:176), `usable_hotkey` = `Chord::parse(..).filter(is_bindable)` (:202), warning constant `BAD_HOTKEY` (:182), `reload_hotkey_warning` (:187), salvage load path pulls `hotkey` out of `extra` (:353-361) and the literal `Settings { ... hotkey, hotkey_invalid, extra }` (:365-377), typed path post-validation (:406-411) and warning composition (:413-421), `render_hotkey(existing, chord_text)` (:545: keeps every other key, `Err(())` for non-object bytes).
- `hotkey_invalid` is read only at `app.rs:2238/2894`. Adding `pick_hotkey` / `pick_hotkey_invalid` needs the same four touches (field, salvage, post-validation + warning, serialisation) and a test per path in settings.rs's existing test block (:1351-1535).

### Apply path - `src/overlay/apply_all.rs` and `app.rs`
- `SettingsPart { path, guard, new, chord }` (apply_all.rs:111) built in `prepare` step 4 from `ConfigState::hotkey_pending` (:310-330: unusable file -> `SETTINGS_UNUSABLE` refusal, :33); `Prepared::hotkey()` (:135); `Committed.hotkey_saved` (:167); after commit `state.clear_hotkey()` (:484-489).
- `apply_everything` (`app.rs:663`): `prepared.hotkey()` then `hotkey.begin_swap(new)` before `commit` (:712-717), `abort_swap` on a commit error (:725), `finish_swap` when `committed.hotkey_saved == Some(new)` (:733-741), extras ` Show / hide is now {}.` (:783). `AllResult.hotkey_saved` / `hotkey_only()` (:528, :549: a chord-only Apply skips the in-game reload). `run_apply` consumes it at `app.rs:2204-2251` (updates `self.settings.hotkey`, tray state, then the `hotkey_only` branch).
- Reload / follow-disk paths keep the pending chord: `ConfigState::reloaded` (config_state.rs:515) and the changed-on-disk reload (`app.rs:596`).

### Config model and view
- `ConfigState.hotkey_pending: Option<Chord>` (config_state.rs:116); `dirty_count` (:490), `hotkey_pending/set_hotkey/hotkey_dirty/clear_hotkey` (:494-512), `revert` / `revert_scope(Styles)` clear it (:800/:809), `scope_dirty_count(Styles)` adds `hotkey_dirty()` (:831).
- `config_view.rs`: `ConfigAction::{StartHotkeyCapture, CancelHotkeyCapture, ResetHotkey}` (:95-99), `HotkeyCaption`, `HotkeyRowView` (:104-122), tooltips `HOTKEY_TIP` / `HOTKEY_CAPTURE_TIP` / `HOTKEY_RESET_TIP` / `AT_DEFAULTS_TIP` (:124-131), `ConfigUi.hotkey_button_rect` / `hotkey_reset_rect` (:166-168), `ConfigViewCtx.hotkey` (:284), `show_sections` draws the Overlay section only when `ctx.hotkey.is_some()` (:400), `show_overlay` (:445-505: one `ff_row`, `ff_keybind_button` with caption colour by `HotkeyCaption`, accessible label `Show / hide overlay: <chord>`; `heading_reset_button` at :455), constructor literal `hotkey: None` in tests (:1701), row helpers `rest_row` / `click_hotkey_row` (:1705-1740).
- `app.rs` view glue: `hotkey_row_view(held)` (:3052, computes `reset_enabled` from `chord != default || saved_hotkey_stale() && pending != Some(default) || hotkey_retry_possible() && pending.is_none()`), the `ConfigViewCtx` fill (:3706), actions (:3580-3585).

### Event loop - `src/overlay/app.rs` (`impl eframe::App for OverlayApp::ui`, :3886)
- `capture_frame` first (:3889), then the global-hotkey drain at **:3920** (`try_recv()` **once** per frame, id must equal `hotkey.live_id()`, `state == Pressed`; while capturing `capture_live_hotkey()` (:3028) takes the press as the live chord; else if `win::foreground_is_game_or_overlay` sets `toggle_requested`), tray events :3945, tray menu :3987, instance show request ~:4040, `visibility::advance` + reveal/conceal (:4062-4115; conceal calls `clear_events_on_conceal` :4107-4112), then the **reload poll at :4121** (comment explains why it runs after the conceal), `request_repaint_after(50 ms)` :4144.
- Drag state: `self.list.drag` (rule list, `ListUi`) and `self.config_ui.drag` (style rows), cancelled at conceal (:4086-4087). Popups: `popup_flags(quit_requested)` (:2497) + `shell::active_popup(..)`; the folder dialog (`self.folder_pick.is_open()`, :3900/:4057) also suppresses the toggle. Reload in flight: `self.reload.is_running()` (:2257, :2782, :2808).
- Status: event messages are `apply_message: Option<(String, StatusKind)>` (:178; ranks first inside `shell::other_event`, shell.rs ~:265; second only to the update message), cleared by `clear_events_on_edit` (:2435) and `clear_events_on_conceal` (:2366). `status_for` priority (shell.rs:157): root error, event, grammar gate, filter error, ...
- Construction: `OverlayApp::build` (:1608) and the field literal (:1644-1735; `hotkey`, `capture`, `capture_was_focused`, `reload`, `reload_pending`). `OverlayApp::new` is called from `mod.rs:131`. Start-up: `mod.rs:100-110` loads `saved_hotkey()`, builds the manager (`GlobalHotKeyManager::new().ok()`), `HotkeyRuntime::startup(registrar, saved)`, then `tray::build(&hotkey.tooltip(), hotkey.failure_line())`. The start-up warning joins the settings warning at `app.rs:1735-1737`.
- Pattern for new glue: `mod throttle_glue;` (:66) with `impl super::OverlayApp` in `src/overlay/app/throttle_glue.rs` (child module sees private fields). A new `mod picker_glue;` line is the only mandatory structural `app.rs` edit besides call sites listed below.

### Screenshot mode
- `ShotArgs.hotkey` / `capture_hotkey` (screenshot.rs:113-117), flags `--hotkey` / `--capture-hotkey` parsed at :303-310, struct literal :335-336, test `hotkey_flags_are_read` (:660); `new_screenshot` (`app.rs:1359-1410`) writes `hotkey` via `settings::render_hotkey` into the temp home, computes `shown` from `settings::load(..).saved_hotkey()`, builds with `HotkeyRuntime::inert(shown, "screenshot mode")` and starts a capture when `capture_hotkey`.

### Test layout
- Unit tests live in-file (`#[cfg(test)] mod tests`): hotkey.rs :283, chat.rs :400, chord.rs :744, config_view.rs :1690+, settings.rs, and ~10k lines in `app.rs`. App-level helpers: `hotkey_app(settings, runtime, warning)` (`app.rs:9203`, builds `OverlayApp::build` on a temp home with an absent game folder), `fake_runtime(taken, saved)` (:9037-9065), `popup_app(RULES)`, `capture_frame_with` / `capture_input` / `capturing_app` (:9308-9380), `FakeRegistrar` + `SharedTakenRegistrar` (:9655). Tests of a child module can call private `OverlayApp::build` and private fields, so `picker_glue.rs` tests do not need helpers from `app::tests`.
- Integration tests: `tests/isolation_guard.rs` (source scan; any new spawn of a folder-resolving binary must pin both env vars).

## Architecture Patterns

### System Architecture Diagram

```
 OS: WM_HOTKEY (RegisterHotKey, hidden window on the UI thread)
        |  GlobalHotKeyEvent{id, Pressed|Released} -> one global crossbeam channel
        v
 app.rs ui(): drain loop (while let Ok(ev)) ──> filter state==Pressed
        |  slot = hotkey.slot_for_id(ev.id)
        |-- Toggle --> (existing) capture_live_hotkey? else foreground_is_game_or_overlay -> toggle_requested
        |-- Pick   --> picker_glue::on_pick_pressed(ctx)
                         1. capturing?        -> take as captured chord (either slot)
                         2. can_start_pick()? no -> drop silently (no filter -> "Load a filter first")
                         3. foreground_game()?
                              None + overlay in front -> info "Hover an item in game, then press <chord>"
                              None otherwise          -> warn "Path of Exile 2 isn't in front"
                              Some(game)              -> clipboard owner present? -> spawn worker
                                                              |
                                  worker thread (PickJob, like ReloadSend):  pick_steps() via WinSink
                                  WaitChordUp(<=700ms) -> VerifyForeground -> SaveClipboard(+baseline seq)
                                  -> VerifyModifiersStillUp -> Chord(Ctrl,C)  [exactly one]
                                  -> AwaitCopy(poll 48ms, <=800ms) -> RestorePick
                                  result: Result<String /*item text*/, PickFailure>
                                                              |
 app.rs ui(), after the conceal block (next to reload poll :4121):
        picker_glue::poll_pick(): PickJob::poll() -> status text/kind -> apply_message
                                  (+ reveal overlay if hidden, see D3) -> request_repaint
```

### Recommended Project Structure
```
src/overlay/
├── hotkey.rs            # Slot enum; two-slot HotkeyRuntime; two-chord swap transaction
├── chord.rs             # ChordKey::vk(); RejectReason::SameAsShowHide / SameAsPickItem
├── chat.rs              # Key::C; new Step variants; pick_steps(); WinSink pick mode; PickJob
├── win.rs               # foreground_game(); pub keys_down(); (+ stubs)
├── config_state.rs      # pick_pending beside hotkey_pending
├── config_view.rs       # second HotkeyRowView, StartPickCapture/CancelPickCapture, ConfigUi.pick_button_rect
├── apply_all.rs         # SettingsPart carries both chords
├── screenshot.rs        # --pick-hotkey, --capture-pick-hotkey
└── app/
    └── picker_glue.rs   # NEW: pick state, can_start_pick, dispatch, poll, status text, capture-target glue
src/settings.rs          # pick_hotkey key + render_chords
```

### Pattern 1: Slot dispatch (generalising `live_id`)
**What:** `HotkeyRuntime` keeps `[SlotState; 2]` (`live`, `shown`, `failure`) behind `Slot::{Toggle, Pick}`; `slot_for_id(id) -> Option<Slot>` compares the event id to each live chord's `Chord::id()`. Keep `live()`, `shown()`, `live_id()`, `begin_swap/finish_swap/abort_swap`, `tooltip()`, `failure_line()` working on `Slot::Toggle` (thin wrappers) so the ~30 existing hotkey and app tests need no edit; add `*_slot(slot, ..)` forms and `live_of(slot)`.
**Why ids work:** `GlobalHotKeyEvent.id == HotKey::id()`, which `Chord::id()` already reproduces (chord.rs:427; hotkey tests assert `rt.live_id() == Some(DEFAULT.id())`). Two different chords have different ids (hash of modifiers+code) [VERIFIED: global-hotkey 0.8 `src/hotkey.rs:103`, `platform_impl/windows/mod.rs:152-170`]. One registrar, two registrations; **one global event channel** carries both.
**Drain:** replace the single `try_recv` with `while let Ok(event) = receiver().try_recv()`. Windows global-hotkey sends a `Pressed` immediately and a `Released` from a polling thread (~50 ms) for **every** press (`platform_impl/windows/mod.rs:152-170`), so with two chords the one-per-frame drain at ~10-20 Hz can lag; a stale queued `Pressed` would replay a pick seconds late. Process every event in the loop, act only on `Pressed`.

### Pattern 2: Two-chord Apply swap (all or none, with rollback)
Add `HotkeyRuntime::begin_swap_all(toggle: Option<Chord>, pick: Option<Chord>) -> Result<(), String>` registering each changed new chord, and on the second failure unregistering the first (rollback). `finish_swap_all` unregisters the olds; `abort_swap_all` unregisters the news. Error sentences keep the existing wording and name the chord that failed (`"<new> is in use by another app. <old> still works; nothing was applied."`); for the pick slot the `<old>` is the pick's live chord. `apply_everything` (`app.rs:712`) takes `prepared.hotkey()` (toggle) and a new `prepared.pick_hotkey()`; success text appends `" Show / hide is now {}."` then `" Pick item is now {}."`; `hotkey_only()` must count a pick-only Apply as chord-only (no in-game reload).
**Swap-of-the-two case:** new toggle == pick's live chord (or the reverse). `register` of an already-owned chord returns `AlreadyRegistered` (hotkey.rs:34-41 maps it to `InUse`), so a pure "register first" order refuses a legal A<->B swap. Handle it explicitly: when a new chord equals the other slot's live chord and that slot is itself changing away, unregister that other old chord first and re-register it on any later failure. Cover with FakeRegistrar log tests (see Validation).
**No-op rule:** a slot whose new chord equals its own live chord makes no registrar call (existing behaviour, hotkey.rs:169-171, tested at :457).

### Pattern 3: Capture step plan (own plan in `chat.rs`)
Add to `Key`: `C` (vk 0x43). Add `Step` variants (both match arms in `WinSink::run` need them; the test sinks only record):
- `WaitChordUp { max_ms: u64 }`: poll every ~25 ms until `!win::modifiers_held() && !win::keys_down(&[chord main key vk])`, else `Err(CHORD_HELD)` where `CHORD_HELD = "the pick keys were still down"`; ~700 ms max (CONTEXT range 600-800). The main-key vk is data carried by the sink (`WinSink::with_pick_chord(vk)`), not in the step, so `pick_steps()` stays a constant list like `reload_steps()` and the plan test can pin it exactly.
- `AwaitCopy { poll_ms: u64, max_ms: u64 }`: loop `clipboard_sequence() != baseline` first (cheap, no clipboard open), only then `read_clipboard_text`; accept when `is_item_text(text)`; remember the post-copy sequence in `ours` and the text in `captured`; a read `Err` or non-item text means keep polling (the game does Empty then Set, so the sequence can change twice, and a clipboard manager may hold the clipboard open). On timeout set a failure kind (`NothingCopied` if the sequence never changed, `NotAnItem` if it changed but never held item text).
- Plan (exact, recommended): `WaitChordUp`, `VerifyForeground`, `SaveClipboard` (also records `baseline = clipboard_sequence()` **after** the read), `VerifyForeground`, `VerifyModifiersStillUp`, `Chord(Ctrl, C)`, `AwaitCopy`, `RestorePickClipboard`. There is no `FocusGame`, no `Tap`, no `SetClipboard`, no `Wait` before the copy. Exactly one `Chord` in the plan; a test asserts it equals `Chord(Ctrl, C)` and that `Key::Alt` does not exist.
- `is_item_text(text)`: `text.starts_with("Item Class:") || text.starts_with("Rarity: Gem")`. The corpus has gem samples that start with `Rarity: Gem` and no `Item Class:` line (`tests/fixtures/item-text/meta-gem-mirage-archer.txt`), while skill gems start `Item Class: Skill Gems` [VERIFIED: fixtures]. Compare on the raw text, which is CRLF; use `lines()` for the summary. Do not use the Phase 52 parser.
- Failure of any step before the copy never touches the clipboard beyond the read; `execute()`'s "restore if saved and not restored" is wrong for the pick (nothing was written by us). Either give the pick its own `execute_pick` or make `RestorePickClipboard` a no-op unless `ours` is set; recommended: reuse `execute()` unchanged and make the new restore variant safe when `ours` is `None`.

### Pattern 4: Restore semantics for the pick
`RestorePickClipboard` (new, in the `WinSink` match): `if let (Some(Some(text)), Some(ours)) = (&saved, ours) && ours == win::clipboard_sequence() { write_clipboard_text(owner, text) }`, otherwise nothing (saved `None` or `Some(None)` leaves the item text on the clipboard as CONTEXT decided; `ours` unset means nothing was copied, so the clipboard is not touched). A failed restore never fails the pick (same as `execute`'s final-restore rule). Reading the picked text out of the sink: add `captured: Option<String>` and `take_captured()`; the worker closure returns `Result<String, PickFailure>`.
**Tradeoffs to keep (documented in CLAUDE.md for reload already):** non-text clipboard content (image, files) is replaced by the game's copy and cannot be restored; a clipboard-history tool (Win+V) records the item text.

### Anti-Patterns to Avoid
- **Sending key-ups or `Ctrl` release to "unstick" held keys:** CONTEXT bans it; the wait plus abort is the only mechanism.
- **Running `register`/`unregister` on the worker:** thread affinity (hotkey.rs:6-10).
- **Reusing `reload_steps()` with a different command:** it has Enter/paste keys the pick must never send.
- **Using `foreground_is_game_or_overlay` for the pick gate:** title-only, and true for the overlay.
- **Reading the clipboard before the sequence changes:** wakes clipboard managers and can contend with the game's own `OpenClipboard`.
- **`SetClipboard` of a sentinel to detect copy:** unnecessary and would destroy the user's non-text clipboard; the sequence number alone proves a change.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Key injection | New `SendInput` code | `win::send_chord(Key::Ctrl.vk(), Key::C.vk())` | One atomic batch, scan codes, short-count detection already done |
| Clipboard text read / write / sequence | New clipboard code | `win::read_clipboard_text`, `write_clipboard_text`, `clipboard_sequence` | Retries, ownership, `ClipboardWriteError` semantics (review WR-02/05) |
| Worker + result channel | New thread plumbing | Copy `ReloadSend` (`start`/`poll`, `WORKER_STOPPED` on panic) generically over a result type (a `PickJob` twin, or make `ReloadSend` generic) | Already handles one-in-flight and a dead worker |
| Game window identity | New title match | `find_game_window` (title + `PathOfExile*` image) | Excludes browser tabs and Exiled Exchange 2 |
| Chord parsing / reserved list / captions | New parser | `Chord::parse`, `RESERVED`, `RejectReason`, `capture_step`, `held_caption` | Same checks required for both rows |
| Settings key writing | Whole-file rewrite | generalise `render_hotkey` to `render_chords` (map of the one or two keys), keep other keys byte-for-byte | Unknown-key preservation and "damaged file is never replaced" |
| Fake input in tests | Mocking Win32 | `InputSink` fakes (`RecordingSink`/`FailingSink` pattern) and `FakeRegistrar` | Tests must never register real hotkeys or inject keys |

## Common Pitfalls

### Pitfall 1: Failure messages land in a hidden window (HIGH)
**What goes wrong:** the pick runs while the game is in front, the overlay is almost always `Hidden` (or `ShownUnfocused`), and `status_for` only draws in the window. PICK-01/05 say "the status line says why", but the user would see nothing until the next summon. The reload outcome has the same limitation by design.
**How to avoid:** on a pick outcome message set while `visibility == Hidden`, request a reveal using the existing pattern (`if self.visibility == Visibility::Hidden { self.toggle_requested = true; }`, as the second-launch show request does at app.rs ~:4042; `toggle_requested` flips, so only set it when hidden). Do **not** reveal for "isn't in front" (the user is in another app); there the message is stored for the next summon. See D3. Reveal is `SW_SHOWNOACTIVATE`, so the game keeps focus.
**Warning signs:** a manual test where the message is only visible after pressing the show chord.

### Pitfall 2: Message set before the conceal block is wiped (MEDIUM)
`clear_events_on_conceal` (app.rs:2366) runs when the frame's visibility transition is Shown->Hidden. A message written in the hotkey drain (top of `ui()`) in the same frame the window is click-away-hidden is lost. Worker results are polled after the conceal (placed beside the reload poll, :4121) so they survive; immediate refusals set in the drain can still be cleared by that frame's conceal. Acceptable (that frame means the window was already going away), but call it out in a test comment, and write immediate refusals after the conceal block too: store them in a `picker_glue` field (`pending_notice`) and flush it in the same poll function.

### Pitfall 3: Stale item text on the clipboard (MEDIUM)
If the clipboard already holds item text (user copied one earlier, or a previous pick was not restored), a text-only check accepts it. The sequence-number comparison against a baseline taken **right after** `SaveClipboard` is what prevents it; test it with a fake that returns item text with an unchanged sequence ("Nothing copied").

### Pitfall 4: Physical keys still held (HIGH)
`RegisterHotKey` consumes the main key but the modifiers are delivered to the game. `send_chord` ends with a Ctrl key-up; with the user's Ctrl still down that releases it in the game's view, and a held Shift/Alt turns the copy into Ctrl+Shift+C / Ctrl+Alt+C (the advanced-description variant CONTEXT forbids). `modifiers_held()` covers Ctrl/Shift/Alt but **not the chord's main key** (F): without it `Ctrl+F`-style chords could still be mid-press. The chord's main key vk must be part of `WaitChordUp`; this needs `ChordKey::vk()` and a `pub keys_down`. Windows key excluded by chord rules. Use `GetAsyncKeyState` high bit only (as `key_down` does).

### Pitfall 5: Swapping chords between slots in one Apply (HIGH)
See Pattern 2. Also the *capture* refusal compares against the other row's **effective** chord (pending, else shown). A pending edit on the other row that equals the newly captured chord is also "same". And Reset restores both defaults: `Ctrl+Shift+Z` + `Ctrl+Shift+F` never collide, so reset is always valid.

### Pitfall 6: Default pick chord collides with a saved toggle chord (MEDIUM)
A user who saved `hotkey = Ctrl+Shift+F` (no pick saved) gets a default pick equal to their toggle. Start-up must register the toggle first; the pick then fails as `InUse` (own manager) and falls into the existing "default failed" path (no live chord, tray failure line, Apply can retry). Rule for start-up with both saved: `pick == toggle` -> pick falls back to its default with a warning naming `pick_hotkey` (CONTEXT/UI-SPEC "equal to `hotkey`"); if that default also equals the toggle, no live pick chord and the failure line says so.

### Pitfall 7: Single-slot app state machine (`hotkey_base`, stale, retry) (MEDIUM)
`pick_hotkey(chord)` already **names the toggle's method** (app.rs:2912): the new slot's method needs a different name (e.g. `pick_chord_for(slot, chord)`; rename the existing one to `set_toggle_chord` only if the diff stays small, otherwise leave it and add `pick_slot_chord`). The stale-saved / retry logic (`saved_hotkey_stale`, `no_live_chord`, `hotkey_retry_possible`, :2866-2936) must be parameterised by slot, not copied, or the two will drift. Existing tests `a_stale_saved_chord_can_be_reset...`, `a_default_that_failed_at_start_up_can_be_retried...` (app.rs:9225-9700) pin the toggle behaviour: keep them passing unchanged.

### Pitfall 8: Capture keeps eating the pick trigger (HIGH, existing pitfall E)
While either row captures, `capture_live_hotkey` must take a press of **either** live chord as that chord (CONTEXT). The capturing row's own live chord -> `pick_slot_chord(row, live)` (clears the edit, as today); the other row's live chord -> captured as that chord, which immediately hits the `Same as ...` refusal (keep capturing, caption warn). `capture_frame`'s "pointer press outside the button cancels" uses `config_ui.hotkey_button_rect`; with two rows it must compare against the **capturing** row's rect.

### Pitfall 9: Apply / reload while a pick is in flight and Quit (MEDIUM)
`chat::decide(.., in_flight = self.reload.is_running(), ..)` (app.rs:2257) must also be true while a pick runs (both own the clipboard and `SendInput`; an Apply-reload during a pick would interleave keys). `request_quit` / `run_deferred_quit` (:2782, :2808) wait for `reload.is_running()` so the clipboard restore is not cut off: include the pick job there too (one `keys_in_flight()` helper). `begin_shutdown` releases both chords (`hotkey.release()` must unregister both).

### Pitfall 10: egui frame cadence while hidden (LOW)
A hidden window runs `ui()` at roughly 10 Hz (eframe heartbeat; `request_repaint_after(50 ms)` is already there). The press-to-handler latency is therefore up to ~100 ms, and the worker's `notify` closure must call `ctx.request_repaint()` (as the reload does at :2269-2275) so the result is polled promptly. Phase 51 spike: a hidden root repaints slowly (8 frames/s); fine for a status message, and one more reason to reveal via the existing path rather than rely on a picker window here.

### Pitfall 11: Elevated game / UIPI (known, document only)
`SendInput` into an elevated game is dropped silently (win.rs:672-678). The visible symptom is "sequence unchanged": `Nothing copied`, whose hover text already names administrator. No detection is possible.

### Pitfall 12: `try_recv` of events not meant for us (LOW)
The global channel also carries Released events and any other registration's events; ids not matching a slot are ignored. Do not call `GlobalHotKeyEvent::set_event_handler` (it would stop channel delivery).

## Code Examples

### Slot dispatch in the drain (replaces app.rs:3917-3941)
```rust
// Source: pattern from this repo (app.rs:3920) + global-hotkey 0.8 channel semantics
while let Ok(event) = global_hotkey::GlobalHotKeyEvent::receiver().try_recv() {
    if event.state != global_hotkey::HotKeyState::Pressed {
        continue;
    }
    match self.hotkey.slot_for_id(event.id) {
        Some(Slot::Toggle) => { /* existing body, unchanged */ }
        Some(Slot::Pick) => self.on_pick_pressed(ui.ctx()),
        None => {}
    }
}
```

### The pick plan (chat.rs, beside `reload_steps`)
```rust
// Source: this repo's reload_steps() conventions (chat.rs:109)
pub fn pick_steps() -> Vec<Step> {
    vec![
        Step::WaitChordUp { max_ms: CHORD_UP_MAX_MS },     // 700, polls every 25 ms
        Step::VerifyForeground,
        Step::SaveClipboard,                                // also records the baseline sequence
        Step::VerifyForeground,
        Step::VerifyModifiersStillUp,
        Step::Chord(Key::Ctrl, Key::C),                     // the only key group, exactly once
        Step::AwaitCopy { poll_ms: 48, max_ms: 800 },
        Step::RestorePickClipboard,
    ]
}
```

### Gate (picker_glue.rs)
```rust
// Source: derived from CONTEXT "can_start_pick" + existing popup/drag accessors
pub(super) fn can_start_pick(&self) -> PickGate {
    if self.working.is_none() { return PickGate::NoFilter; }          // message once
    let busy = self.pick.is_running()
        || self.reload.is_running()
        || self.capture.is_some() || self.pick_capture.is_some()
        || self.list.drag.is_some() || self.config_ui.drag.is_some()
        || self.folder_pick.is_open()
        || shell::active_popup(self.popup_flags(false)).is_some();
    if busy { PickGate::Silent } else { PickGate::Go }
}
```
(`popup_flags(quit_requested)` is private to `app.rs`, reachable from a child module. `self.working` is `None` when no filter loaded; `self.filter` being `Err` also means none.)

### Test: exactly one Ctrl+C (chat.rs tests)
```rust
#[test]
fn a_pick_sends_exactly_one_ctrl_c() {
    let mut sink = RecordingSink::default();
    assert_eq!(execute(&mut sink, &pick_steps()), Ok(()));
    let chords: Vec<_> = sink.calls.iter().filter(|s| matches!(s, Step::Chord(..))).collect();
    assert_eq!(chords, [&Step::Chord(Key::Ctrl, Key::C)]);
    assert!(!sink.calls.iter().any(|s| matches!(s, Step::Tap(_) | Step::SetClipboard(_) | Step::FocusGame)));
}
```

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| One `try_recv` per frame | Drain loop | this phase | Two chords + per-press `Released` events |
| `HotkeyRuntime` single chord | Slot-based runtime | this phase | One registrar, two chords |
| Reload-only `WinSink` | Reload + pick mode | this phase | Same sink type, new steps |

**Deprecated/outdated:** `.planning/research/*.md` in this tree are the **v0.7.2** milestone research (ARCHITECTURE section 6 "Customizable global hotkey"); they predate the shipped chord/runtime design and contain no v0.8 pick research, so the "pitfalls #1-7, 14, 27" the brief cites are **not in this branch** (only the v0.7.2 numbering exists). This document replaces them for Phase 53.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | PoE2 plain `Ctrl+C` over a hovered item copies a text starting `Item Class:` (inventory, stash, tooltips); ground labels unverified (51-SPIKE.md "unknown", D-09) | Capture | If plain Ctrl+C omits something or ground items copy nothing, picks fail with `Nothing copied`; the corpus plain samples are reconstructions. Web results are user-reported only (forum threads, Exiled Exchange 2 docs): community reports that Ctrl+C copies the item under the cursor and that Ctrl+Alt+C adds the advanced description [CITED: kvan7.github.io/Exiled-Exchange-2/quick-start; pathofexile.com/forum/view-thread/3545023]. Needs the author's in-game check (HUMAN-UAT) |
| A2 | `Ctrl+Shift+F` is acceptable as the default despite editor conflicts | Registration | Start-up in-use handled by the existing fallback path; tooltip tells the user |
| A3 | Recommended reveal-on-failure (D3) is acceptable to the author | Pitfall 1 | If not, failure text is only readable on next summon; one-line change to drop |
| A4 | Timing values (chord-up 700 ms / 25 ms poll, copy poll 48 ms / 800 ms) | Capture | Within CONTEXT ranges; tune at the game |
| A5 | Pick status text goes through `apply_message` (no `shell::event_from` change) | Status | If the author wants a distinct kind of event, `event_from` + `StatusInputs` and tests at app.rs:4412/6589/8943 must change |

## Open Questions (RESOLVED)

1. **Reveal the overlay on in-game failures?** What we know: CONTEXT says only "status line says why"; the overlay is usually hidden; reload outcomes already show on next reveal. Unclear: whether the author wants the window to appear on failure. Recommendation (decided here, see D3): reveal when hidden for failures where the game is foreground and for the temporary success line; never for "isn't in front". Reversible by deleting one call.
2. **Tray tooltip wording for two chords.** UI-SPEC: "Tray tooltip names both live chords". Recommendation: `FerrisFilter — Ctrl+Shift+Z to toggle, Ctrl+Shift+F to pick`; the failure line keeps its existing form for the first failing slot (toggle first) and `Pick item` failures add one more line is not possible with the single `status_item` (tray.rs:138): fold both into one disabled line separated by `; `.
3. **Meta gem with no `Item Class:` line.** The temporary success text `Copied <Item Class> item` has no class: use the first line's rarity word (`Copied Gem item`) or the item's second line; recommendation: `Copied Gem item` for `Rarity: Gem`, generic `Copied item` otherwise.
4. **Dirty count for one Reset covering two chords.** UI-SPEC says "one pending edit"; `scope_dirty_count`/`dirty_count` currently add `usize::from(hotkey_dirty())`. Recommendation: count each pending chord as 1 (a count of differing items, like styles); "one edit" means one Revert undoes it. Tests that assert counts with one chord pending are unchanged.

## Decisions Made (autonomous)

- **D1 Slot API on `HotkeyRuntime`:** add `Slot { Toggle, Pick }`; the old single-slot methods stay as `Toggle` wrappers so existing tests are untouched.
- **D2 Pick message channel:** reuse `apply_message` (event slot, cleared by edits and conceal, replaced by the next Apply). Pick is refused while a reload is in flight, so it cannot overwrite a reload interim line (`PendingReload` matches by text, app.rs:1299).
- **D3 Reveal:** on a pick outcome set while the overlay is hidden and the game is foreground (failures and the temporary success), set `toggle_requested` so the message is readable; not for "isn't in front". (A3.)
- **D4 Own file:** `src/overlay/app/picker_glue.rs` with `impl super::OverlayApp`; `app.rs` edits limited to the list below.
- **D5 Hotkey events by id, not by `foreground_is_game_or_overlay`:** the pick gate uses `win::foreground_game()` (title + process), never the title-only check.
- **D6 Restore:** only when saved text exists and `ours == clipboard_sequence()`; `Some(None)` never clears the clipboard (differs from reload).
- **D7 Message wording** is the UI-SPEC table verbatim; hover text for `Nothing copied`, `Not an item`, `Release the pick keys, then press again` as given.
- **D8 Failure kinds** (worker result): `NotInFront`, `KeysHeld`, `NothingCopied`, `NotAnItem`, `Failed(String)` (SendInput short count, clipboard unreadable). `Failed` text: `Could not copy: <reason>` warning (not in UI-SPEC; short).

## Minimal `app.rs` edit list (to keep merges small)

1. `mod picker_glue;` beside `mod throttle_glue;` (:66).
2. Field(s): `pick: picker_glue::PickState` (job, pending notice, capture target) in the struct (~:204, beside `reload`) and its `Default` in the literal (~:1692).
3. Replace the drain block (:3917-3941) with the loop; delegate the Pick arm to `on_pick_pressed`.
4. One call after the reload poll (~:4136): `self.poll_pick(ui.ctx());`
5. `chat::decide(.., self.reload.is_running() || self.pick.is_running(), ..)` (:2257) and the two quit checks (:2782, :2808) via a `keys_in_flight()` helper.
6. `capture` generalisation: `capture_frame` (:2957) compares the press against the capturing row's rect and commits to the capturing row; `capture_live_hotkey` (:3028) handles both slots; `end_interrupted_capture` (:3040) unchanged (clears whichever is active); `hotkey_row_view` (:3052) gets a `slot` parameter; action arms (:3580-3585) add `StartPickCapture` / `CancelPickCapture` and `ResetHotkey` sets both chords.
7. `apply_everything` (:663) / `run_apply` (:2204-2251): pass both chords, extras sentence, `settings.pick_hotkey` update, tray state refresh, `hotkey_only`.
8. `ConfigViewCtx` fill (:3706) adds the second row view; `styles_dirty` marker (:4177) includes the pick edit (use `c.hotkey_dirty()` extended to cover both, or add `c.chords_dirty()`).
9. `begin_shutdown` (:3088): `release()` unregisters both (no app.rs change if done inside `HotkeyRuntime`).
10. Screenshot: `new_screenshot` (:1359-1410) writes `pick_hotkey` and starts the right capture.
11. Start-up: `mod.rs:100-115` loads both saved chords and calls the two-slot `startup`; the second warning joins `hotkey_warning` (app.rs:1735-1737).

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| Rust nightly + cargo | build/test | yes | cargo 1.100.0-nightly (2026-09-02) [VERIFIED: `cargo --version`] | none needed |
| Windows desktop session | real hotkey / SendInput | n/a for tests | - | tests use `FakeRegistrar` and fake sinks |
| PoE2 install + game running | manual verification of Ctrl+C | not testable here | - | HUMAN-UAT checklist (numbered list, per memory note) |
| `ctx7` / network search | docs | not needed (all APIs read from local source) | - | - |

**Missing dependencies with no fallback:** none for automated work. The in-game copy, ground-label behaviour (A1) and elevated-game behaviour need the author at the game: put them in a numbered manual checklist (project preference).

## Validation Architecture

(`workflow.nyquist_validation` is `false` in `.planning/config.json`, so this section is optional by config; it is included because the brief requires it.)

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in `#[test]` (unit, in-file) + `assert_cmd` / `insta` for CLI (not needed here) |
| Config file | none; `Cargo.toml` dev-dependencies; `rust-toolchain.toml` (nightly) |
| Quick run command | `cargo test --lib overlay::chat overlay::hotkey overlay::chord overlay::config_ overlay::app::picker` (adjust filters; run one filter per invocation: `cargo test --lib overlay::hotkey`) |
| Full suite command | `cargo test --locked` |

### Phase Requirements to Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| PICK-01 | Pick id dispatches to the pick slot, not the toggle; toggle behaviour unchanged | unit (`hotkey.rs`) | `cargo test --lib overlay::hotkey` | extend |
| PICK-01 | Not-in-front / overlay-in-front / game-in-front gate chooses the message and sends no key (pure gate fn over booleans) | unit (`picker_glue.rs`) | `cargo test --lib overlay::app::picker_glue` | Wave 0 |
| PICK-01 | Drain loop acts only on `Pressed`, ignores `Released` and unknown ids | unit (pure helper) | `cargo test --lib overlay::app::picker_glue` | Wave 0 |
| PICK-02 | `pick_hotkey` load: valid, invalid text, wrong type, reserved, no modifier, equal to `hotkey`; warning text names `pick_hotkey`; unknown keys preserved | unit (`settings.rs`) | `cargo test --lib settings::` | extend |
| PICK-02 | `render_chords` writes one or both keys, keeps all others, refuses non-object bytes | unit | `cargo test --lib settings::` | extend |
| PICK-02 | Two-chord swap: both register first, rollback on second failure, A<->B swap path, no-op for unchanged slot, `abort` releases only new, `release` unregisters both | unit (`hotkey.rs` FakeRegistrar log) | `cargo test --lib overlay::hotkey` | extend |
| PICK-02 | Apply writes both keys in one `ff-settings.json` write; unusable file refuses a pick-only edit; `hotkey_saved`/`pick_saved`; chord-only Apply skips reload | unit (`apply_all.rs`, `app.rs` rig) | `cargo test --lib overlay::apply_all` / `overlay::app` | extend |
| PICK-02 | Capture: `Same as Show / hide` / `Same as Pick item` refusal keeps capturing, caption is warn; live-chord press while capturing is taken as that chord for either row; starting one row cancels the other; pointer-outside uses the capturing row's rect | unit (`chord.rs`, `app.rs` capture helpers) | `cargo test --lib overlay::chord` / `overlay::app::tests::capture` | extend |
| PICK-02 | Reset to defaults restores both as one pending edit; greyed only when both are default; Revert clears both; `Reload` keeps pending pick edit | unit (`config_state.rs`, `app.rs`) | `cargo test --lib overlay::config_state` | extend |
| PICK-02 | View: second row drawn, rects remembered, click actions emitted (`StartPickCapture`/`CancelPickCapture`), tooltips | unit (`config_view.rs` headless like `click_hotkey_row`) | `cargo test --lib overlay::config_view` | extend |
| PICK-02 | `--pick-hotkey` / `--capture-pick-hotkey` parse; both capture flags together is an error | unit (`screenshot.rs`) | `cargo test --lib overlay::screenshot` | extend |
| PICK-03 | `pick_steps()` exact list; exactly one `Chord(Ctrl, C)`; no Tap/SetClipboard/FocusGame/Alt; `Key::C.vk() == 0x43` | unit (`chat.rs`) | `cargo test --lib overlay::chat` | extend |
| PICK-03 | `WaitChordUp` failure (held) sends nothing and does not touch the clipboard; chord-key VK table covers every `ChordKey` (letters, digits, F1-F24, named) | unit (`chord.rs`, `chat.rs`) | `cargo test --lib overlay::chord` | extend |
| PICK-03 | Copy detection logic as a pure function `classify_copy(baseline, seq_now, text)` -> `Waiting / Item / NotAnItem`: unchanged seq never accepts (stale item text), changed seq + non-item = not an item at timeout, `Item Class:` and `Rarity: Gem` accepted, CRLF text | unit (pure, no clipboard) | `cargo test --lib overlay::chat` | Wave 0 |
| PICK-03 | No retry: a failing run executes the plan once (`FailingSink` call counts) | unit | `cargo test --lib overlay::chat` | extend |
| PICK-04 | Restore logic pure function `should_restore(saved, ours, now_seq)`: restores only with saved text and equal sequence; nothing-copied (`ours None`) never writes/clears; `Some(None)` never clears | unit | `cargo test --lib overlay::chat` | Wave 0 |
| PICK-04 | Failure after a copy still restores once; restore failure never fails the pick | unit (fake sink) | `cargo test --lib overlay::chat` | extend |
| PICK-05 | `can_start_pick`: each of popup, drag (rules and styles), rule capture, pick capture, reload in flight, pick in flight, folder dialog, no filter yields refusal with no job started (assert via a fake starter closure not called); no-filter message appears once | unit (`picker_glue.rs` on `OverlayApp::build` temp home) | `cargo test --lib overlay::app::picker_glue` | Wave 0 |
| PICK-05 | Every `PickFailure` maps to the exact UI-SPEC text and `StatusKind`; hover text constants | unit | `cargo test --lib overlay::app::picker_glue` | Wave 0 |
| PICK-05 | Apply during a pick gets `Busy` skip; quit waits for the pick | unit (`app.rs` rig, like `app.rs:8077-8122` reload tests) | `cargo test --lib overlay::app` | extend |
| all | `isolation_guard`, `artifact_guard` still green (no folder touched, no fixture byte changes) | integration | `cargo test --locked` | existing |

### Sampling Rate
- **Per task commit:** the single-module filter of the touched file (`cargo test --lib overlay::hotkey`, etc.)
- **Per wave merge:** `cargo test --lib` (all overlay unit tests)
- **Phase gate:** `cargo test --locked` plus `cargo clippy --locked --all-targets` and `cargo fmt --check` green before `/gsd-verify-work`

### Wave 0 Gaps
- [ ] `src/overlay/app/picker_glue.rs` with its `#[cfg(test)] mod tests` (gate, messages, dispatch helpers); builds test apps via `OverlayApp::build` like `hotkey_app`
- [ ] Pure helpers to make PICK-03/04 testable without Win32: `classify_copy`, `should_restore`, `chord_up_ok(held_flags)`
- [ ] `ChordKey::vk()` + an exhaustive test over the same key list `all_keys()` in chord.rs tests (:749)
- [ ] Framework install: none

### Manual checklist (numbered, answerable per item; needs the author at the game, A1)
1. With PoE2 foreground and the pointer on an inventory item, press `Ctrl+Shift+F`: the status line reads `Copied <class> item`, and the clipboard text from before is back (paste into Notepad).
2. Same on a stash item, a tooltip, a currency stack, a skill gem, and a **ground label** (record whether Ctrl+C copies on the ground).
3. Press the chord over empty space: `Nothing copied`; clipboard unchanged (Notepad paste).
4. Press it with chat open: `Nothing copied`, and no stray chat message.
5. Press it in a browser: no key sent (type test), `Path of Exile 2 isn't in front`.
6. Press it with the overlay in front: `Hover an item in game, then press Ctrl+Shift+F`.
7. Hold the keys down past the wait: `Release the pick keys, then press again`; nothing typed.
8. Run the game elevated, ff not: `Nothing copied` (documented limitation).
9. Change the pick chord on CONFIG, Apply, restart: still saved; set it equal to show / hide: `Same as Show / hide`; swap the two chords in one Apply: both work; Reset to defaults restores both.
10. Non-English client: `Not an item`.

## Security Domain

`security_enforcement` is not set to false, so included. This is a local desktop tool; the surface is input injection, clipboard handling and file writes.

### Applicable ASVS Categories

| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V2 Authentication | no | - |
| V3 Session Management | no | - |
| V4 Access Control | no | - |
| V5 Input Validation | yes | `Chord::parse` + `is_bindable` for `pick_hotkey`; item text is treated as untrusted (length-bounded, `starts_with` check only, never executed or written to disk or logs) |
| V6 Cryptography | no | - |
| V7/V8 Data handling | yes | The user's saved clipboard text is never logged or persisted (the reload code already guarantees this; keep the same rule); picked text lives only in memory and the status line shows only the class |
| V12 Files | yes | `pick_hotkey` written only by Apply through the guarded `render_*` path; a damaged `ff-settings.json` is never replaced |

### Known Threat Patterns

| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Keys injected into the wrong app | Tampering | Foreground check in the handler and again as `VerifyForeground` before the key group; `find_game_window` requires title and `PathOfExile*` image |
| Held-modifier mis-injection (Ctrl+Alt+C, stuck Ctrl) | Tampering | `WaitChordUp`, `VerifyModifiersStillUp`, never synthesise key-ups |
| Clipboard clobbering / loss of user data | Information loss | Sequence-guarded restore, no write when nothing copied, `ours` guard |
| Clipboard secret exposure (previous clipboard contents) | Information disclosure | Never log or store saved text; message shows only the item class |
| Hotkey hijack of other apps' shortcuts | Denial of service (to user) | System-wide registration is by design; tooltip says so; reserved list; user-changeable; start-up fallback |
| Unbounded clipboard text | DoS | `read_clipboard_text` is bounded by `GlobalSize`; keep the pick text in memory only, truncate any text shown in the status line to the class word |

## CLAUDE.md sentences to update (list for the plan's last task)

- `ff-settings.json` row: add `pick_hotkey` (same validation/fallback/warning/preservation; default `Ctrl+Shift+F`; also invalid when equal to `hotkey`; `Reload never re-registers`; Apply writes both with `hotkey`).
- Overlay shell notes: "show / hide hotkey (default Ctrl+Shift+Z) ... only while Path of Exile 2 or the overlay window is the foreground window" gains the pick chord, which acts only with the game itself in front; the tray tooltip "names the live chord" -> both chords.
- Config tab note: "**Overlay** has one row" -> two rows; Reset to defaults restores both; the `Same as ...` refusal captions; "`Reset to Ctrl+Shift+Z`" tooltip text.
- Debug screenshot flags in the `ff` binary row: add `--pick-hotkey <chord>` and `--capture-pick-hotkey`.
- `chord::RESERVED` sentence unchanged. The "In-game reload" section: add that a pick and a reload never run at once.
- Do not add a CHANGELOG/README entry (milestone rule).

## Sources

### Primary (HIGH confidence)
- This repository at commit 8a5bc69: `src/overlay/{hotkey,chord,chat,win,config_view,config_state,apply_all,app,mod,screenshot,visibility,shell,tray}.rs`, `src/overlay/app/throttle_glue.rs`, `src/settings.rs`, `Cargo.toml`, `tests/isolation_guard.rs`, `tests/fixtures/item-text/*`
- `global-hotkey` 0.8.0 source in the local cargo registry: `src/lib.rs` (channel, `receiver()`), `src/platform_impl/windows/mod.rs` (`AlreadyRegistered`, `WM_HOTKEY` Pressed + polled Released), `src/hotkey.rs` (`id()`)
- `.planning/phases/53-.../53-CONTEXT.md`, `53-UI-SPEC.md`; `.planning/phases/51-.../51-SPIKE.md` (hidden-root repaint rate, picker notes, ground-label status unknown)
- `v080-REQUIREMENTS.md`, `v080-ROADMAP.md` (scratchpad): PICK-01..05 and Phase 53 success criteria

### Secondary (MEDIUM confidence)
- [Exiled Exchange 2 quick start](https://kvan7.github.io/Exiled-Exchange-2/quick-start) and [PoE forum thread 3545023](https://pathofexile.com/forum/view-thread/3545023) (WebSearch, user-reported: plain Ctrl+C copies the hovered item text; Ctrl+Alt+C adds the advanced description)

### Tertiary (LOW confidence)
- None relied upon beyond A1.

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH, no new dependencies, all APIs read from local source
- Architecture / code map: HIGH, read directly with line numbers
- Pitfalls: HIGH for code-derived (swap, drain, restore, capture), MEDIUM for in-game behaviour (A1, UIPI)

**Research date:** 2026-12-06
**Valid until:** 2027-01-05 or until `hotkey.rs`/`app.rs` hotkey regions change (Phase 52 is parallel but touches the parser, not these files; Phase 55 will touch `picker_glue.rs`'s result handling)

## Orchestrator decisions on the open questions (2026-12-06, author unavailable)

- D-A3: accepted. In-game pick failures (keys held, nothing copied, not an item) and the temporary
  success line reveal the overlay so the message is seen; "Path of Exile 2 isn't in front" does not
  reveal (the chord was pressed in another app). Phase 55 replaces the success reveal with the picker.
- Tray tooltip / start-up failure: one combined line naming both chords.
- A gem with no `Item Class:` line: temporary success reads `Copied Gem item`.
- Dirty count: each pending chord counts as one edit; a two-chord Reset is one revertible action.
- The v0.8 milestone research (pitfalls #1-7, 14, 27) lives on `milestone/v0.8.0-milestone`;
  this document stands in for it on this branch.
