# Phase 53: Pick Hotkey and Capture - Pattern Map

**Mapped:** 2026-12-06
**Files analyzed:** 13 new/modified (plus CLAUDE.md)
**Analogs found:** 13 / 13 (all are same-file extensions or clones of an in-tree analog)

Line numbers are valid at commit 24760a3 (same tree as 53-RESEARCH.md, which holds the full
file:line map; this file adds the concrete excerpts to copy). All paths relative to repo root.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|-------------------|------|-----------|----------------|---------------|
| `src/overlay/app/picker_glue.rs` (NEW) | glue / state | event-driven + request-response | `src/overlay/app/throttle_glue.rs` (child module, `impl super::OverlayApp`) | role-match |
| `src/overlay/chat.rs` (`Key::C`, new `Step`s, `pick_steps()`, `PickJob`, `WinSink` pick arms) | service (step plan + worker) | event-driven (worker + result channel) | same file: `reload_steps()`, `execute()`, `ReloadSend`, `WinSink` | exact |
| `src/overlay/hotkey.rs` (Slot enum, two-slot runtime, two-chord swap) | service | event-driven | same file: `HotkeyRuntime` `startup` / `begin_swap` / `finish_swap` / `abort_swap` / `release` | exact |
| `src/overlay/chord.rs` (`ChordKey::vk()`, `RejectReason::SameAs*`) | utility / model | transform | same file: `RejectReason`, `ChordKey::code()` | exact |
| `src/overlay/win.rs` (`foreground_game()`, `pub keys_down`, stubs) | utility (Win32 wrapper) | request-response | same file: `modifiers_held`, `key_down`, `game_is_foreground`, stub twin :895-1062 | exact |
| `src/overlay/config_view.rs` (2nd keybind row, actions, tooltips) | component | request-response | same file: `show_overlay` (:445-505) | exact |
| `src/overlay/config_state.rs` (`pick_pending`) | model / store | CRUD (pending edit) | same file: `hotkey_pending/set_hotkey/hotkey_dirty/clear_hotkey` (:494-512) | exact |
| `src/overlay/apply_all.rs` (`SettingsPart` carries both chords) | service | batch (all-or-none write) | same file: step 4 (:308-330), `Prepared::hotkey()` | exact |
| `src/overlay/app.rs` (11-point edit list in RESEARCH) | controller / event loop | event-driven | same file: hotkey drain (:3917-3941), reload poll (:4121), `chat::decide` call (:2257), `capture_live_hotkey` (:3028) | exact |
| `src/settings.rs` (`pick_hotkey`, `render_chords`) | model / config | file-I/O | same file: `hotkey`, `usable_hotkey`, `BAD_HOTKEY`, `render_hotkey` (:176-210, :540-560) | exact |
| `src/overlay/screenshot.rs` (`--pick-hotkey`, `--capture-pick-hotkey`) | config (debug CLI) | request-response | same file: `--hotkey` / `--capture-hotkey` (:113-117, :303-310, :335, test :660) | exact |
| `src/overlay/mod.rs` (start-up registers both chords) | config / bootstrap | request-response | same file: :100-115 (`saved_hotkey` -> `HotkeyRuntime::startup` -> `tray::build`) | exact |
| `src/overlay/tray.rs` (combined tooltip) | component | event-driven | same file: `set_hotkey_state` (:138) | exact |
| `CLAUDE.md` (sentence updates) | docs | n/a | list in RESEARCH "CLAUDE.md sentences to update" | n/a |

## Pattern Assignments

### `src/overlay/app/picker_glue.rs` (glue, event-driven) NEW

**Analog:** `src/overlay/app/throttle_glue.rs` (the only existing `impl super::OverlayApp` glue child).

**Module shape** (throttle_glue.rs lines 1-35): doc comment of purpose, `use` of sibling types, a
`pub(super)` state struct with `#[derive(Default)]`, then `impl super::OverlayApp { pub(super) fn ... }`.
Child modules see private `OverlayApp` fields, so no new accessors are needed.
```rust
use super::economy;

#[derive(Default)]
pub(super) struct PendingReal { sync: Option<PendingSync>, leagues: bool, update: bool }

impl super::OverlayApp {
    pub(super) fn start_sync_gated(&mut self, root: PathBuf, league: String, now: u64) { ... }
```
Register with `mod picker_glue;` beside `mod throttle_glue;` (app.rs:66). One field
`pick: picker_glue::PickState` beside `reload` (~app.rs:204) and its `Default` in the literal (~:1692).

**One-in-flight start + notify repaint** (copy from app.rs:2250-2275, the reload start):
```rust
let repaint = ctx.clone();
let started = self.reload.start(
    move || {
        let mut sink = chat::WinSink::new(game, owner);
        chat::execute(&mut sink, &chat::reload_steps())
    },
    move || repaint.request_repaint(),
);
```
Pick: same shape with `PickJob::start`, `WinSink::with_pick_chord(vk)`, `execute(&mut sink, &chat::pick_steps())`,
then `sink.take_captured()` for the result. Owner: `chat::with_owner(.., self.window.as_ref().map(win::clipboard_owner))`
(no cached overlay window = no clipboard owner = refuse, same as reload).

**Gate** (derive; accessors named in RESEARCH "Gate"): `self.working.is_none()`, `self.pick.is_running()`,
`self.reload.is_running()`, `self.capture.is_some()`, `self.list.drag`, `self.config_ui.drag`,
`self.folder_pick.is_open()`, `shell::active_popup(self.popup_flags(false))`. Busy = drop silently; no filter = `Load a filter first` once.

**Result poll + message** (copy placement and idiom from app.rs:4121-4137: poll AFTER the conceal block so
a result and a hide in one frame cannot clear it; write through `apply_message`):
```rust
if let Some(result) = self.reload.poll() {
    ...
    self.apply_message = Some((msg, w::StatusKind::Warning));   // or applied_message(msg) for ok
    ui.ctx().request_repaint();
}
```
Call `self.poll_pick(ui.ctx());` right after it. Immediate refusals are stored in a `pending_notice`
field and flushed in the same poll function (Pitfall 2). Reveal when hidden and game foreground:
`if self.visibility == Visibility::Hidden { self.toggle_requested = true; }` (never for "isn't in front").

**Tests:** build apps with `OverlayApp::build` on a temp home (like `hotkey_app`, app.rs:9203); assert the
fake starter closure is not called for each refusal; map every `PickFailure` to the UI-SPEC text and kind.

---

### `src/overlay/chat.rs` (step plan + worker, event-driven)

**Analog:** same file (`reload_steps` :109, `execute` :136, `ReloadSend` :240-289, `WinSink` :312-400, tests :519-545, :802).

**Key table** (chat.rs:48-63): add one variant.
```rust
pub enum Key { Enter, Ctrl, V }          // add C
pub fn vk(self) -> u16 { match self { Key::Enter => 0x0D, Key::Ctrl => 0x11, Key::V => 0x56 } }   // C => 0x43
```

**Step plan** (copy the convention of `reload_steps()`: a constant `Vec<Step>`, foreground check before each key group):
```rust
pub fn pick_steps() -> Vec<Step> {
    vec![
        Step::WaitChordUp { max_ms: CHORD_UP_MAX_MS },   // 700, 25 ms poll; main-key vk lives in the sink
        Step::VerifyForeground,
        Step::SaveClipboard,                              // also records baseline sequence
        Step::VerifyForeground,
        Step::VerifyModifiersStillUp,
        Step::Chord(Key::Ctrl, Key::C),                   // exactly one
        Step::AwaitCopy { poll_ms: 48, max_ms: 800 },
        Step::RestorePickClipboard,
    ]
}
```
No `FocusGame`, `Tap`, `SetClipboard` or `Wait` before the copy. Reuse `execute()` unchanged only if
`RestorePickClipboard` is a no-op when `ours` is `None` (execute() restores a saved clipboard on error
via `Step::RestoreClipboard` at :150-175, which is the reload variant and would clear the clipboard; the
pick must not reuse that arm: give `execute` a way to restore with the pick variant, or add `execute_pick`).

**Worker** (copy `ReloadSend` :240-289 generically over the result type, or a `PickJob` twin): `start(work, notify) -> bool`
guards one in flight; `poll()` maps `TryRecvError::Disconnected` to a stopped-worker error. Result type `Result<String, PickFailure>`.

**Sink arms to copy** (WinSink::run, chat.rs:345-395): `VerifyForeground`, `VerifyModifiersStillUp`, `SaveClipboard`, `Chord(m,k) => win::send_chord(m.vk(), k.vk())`.
Restore guard to adapt (:379-395): keep `ours == win::clipboard_sequence()` but write only for `Some(Some(text))`, never `clear_clipboard`:
```rust
if ours == Some(win::clipboard_sequence()) {
    match saved {
        Some(Some(text)) => { win::write_clipboard_text(self.owner, &text).map_err(|e| e.message)?; }
        Some(None) => win::clear_clipboard(self.owner)?,   // reload only; PICK MUST NOT DO THIS
        None => {}
    }
}
```
Pure helpers for tests (Wave 0): `classify_copy(baseline, seq_now, text)`, `should_restore(saved, ours, now_seq)`.
Item text check: `text.starts_with("Item Class:") || text.starts_with("Rarity: Gem")` (raw text is CRLF).

**Test doubles to copy** (chat.rs:519-545, settle :802):
```rust
#[derive(Default)] struct RecordingSink { calls: Vec<Step> }
impl InputSink for RecordingSink { fn run(&mut self, step:&Step)->Result<(),String>{ self.calls.push(step.clone()); Ok(()) } }
```
Required test: exactly one `Step::Chord(Key::Ctrl, Key::C)` per `execute(&mut sink, &pick_steps())`, and no `Tap`/`SetClipboard`/`FocusGame`;
a `FailingSink` run executes the plan once (no retry).

---

### `src/overlay/hotkey.rs` (two-slot runtime, event-driven)

**Analog:** same file. Keep every single-slot method as a `Slot::Toggle` wrapper so the ~30 existing tests stay green.

**Existing struct to generalise** (hotkey.rs:60-66): `registrar`, `live: Option<Chord>`, `shown: Chord`, `failure: Option<String>`
become per-slot `[SlotState; 2]` behind `Slot { Toggle, Pick }` plus `slot_for_id(id) -> Option<Slot>` comparing `Chord::id()`.

**Start-up fallback with warning text to mirror** (hotkey.rs:107-121): register `saved.unwrap_or(DEFAULT)`; on failure of a non-default,
register DEFAULT and return ``"`hotkey` {wanted} is in use by another app, so {DEFAULT} is used"``. For the pick slot the warning
names `pick_hotkey`. Register toggle first; a pick equal to the toggle falls back to its default with a warning (Pitfall 6).

**Swap transaction to extend** (hotkey.rs:168-217):
```rust
pub fn begin_swap(&mut self, new: Chord) -> Result<(), String> {
    if self.live == Some(new) { return Ok(()); }                       // no-op rule: no registrar call
    ...
    (Err(RegisterError::InUse), Some(old)) => Err(format!(
        "{new} is in use by another app. {old} still works; nothing was applied."))
```
New `begin_swap_all(toggle: Option<Chord>, pick: Option<Chord>)`: register each changed new chord, unregister the first on the
second failure (rollback); `finish_swap_all` unregisters olds; `abort_swap_all` unregisters news. A<->B swap case: when a new
chord equals the other slot's live chord and that slot is changing away, unregister that old first, re-register on later failure.
`release()` (:222) must unregister both. Test via `FakeRegistrar` logs (`register <chord>` / `unregister <chord>`, hotkey.rs:262).

---

### `src/overlay/chord.rs` (utility)

**Analog:** same file. `ChordKey` (:42) has no VK mapping; add `ChordKey::vk() -> u16` (letters ASCII, digits 0x30+n, F1-F24 0x6F+n,
named keys explicit; OEM keys the US codes `code()` already uses at :407-428). Add an exhaustive test over the existing `all_keys()` helper (chord.rs tests ~:749).
`RejectReason` (:604, `caption()` :614) gains `SameAsShowHide` (`Same as Show / hide`) and `SameAsPickItem` (`Same as Pick item`), refused against the other row's
effective chord (pending, else shown). `CaptureInput` (:634, built at app.rs:3003 and in tests) may need a field for the other row's chord.

---

### `src/overlay/win.rs` (Win32 wrapper)

**Analog:** same file; every new fn needs a Windows impl in `mod imp` and a stub twin (:895-1062).
```rust
pub fn game_is_foreground(game: &GameWindow) -> bool { unsafe { GetForegroundWindow() == game.0 } }
fn key_down(vk: u16) -> bool { let state = unsafe { GetAsyncKeyState(vk as i32) }; (state as u16) & 0x8000 != 0 }
```
Add `pub fn keys_down(vks: &[u16]) -> bool` (any down, built on private `key_down`) and
`pub fn foreground_game() -> Option<GameWindow>` = `find_game_window().filter(game_is_foreground)`; stub returns `None`.
Do not use `foreground_is_game_or_overlay` (title-only, true for the overlay).

---

### `src/overlay/config_view.rs` (component, request-response)

**Analog:** `show_overlay` (:445-505), clone the row. Excerpt to copy for row 2 (inside the same `ROW_EVEN` frame, directly under row 1):
```rust
crate::skin::widgets::ff_row(ui, 0, "Show / hide overlay", |ui| {
    ui.spacing_mut().item_spacing.x = crate::skin::widgets::FIELD_GAP;
    let colour = match view.caption_kind {
        HotkeyCaption::Rest => pal::VALUE, HotkeyCaption::Capturing => pal::HEADING, HotkeyCaption::Rejected => pal::WARN };
    let width = ui.available_width();
    let button = match ctx.skin {
        Some(skin) => crate::skin::widgets::ff_keybind_button(ui, skin, &label, &view.caption, colour, width, view.capturing, true),
        None => ui.add_sized(vec2(width, crate::skin::widgets::KEYBIND_HEIGHT), small_button(&view.caption)),
    };
    cfg.hotkey_button_rect = Some(button.rect);
    ...
    actions.push(if view.capturing { ConfigAction::CancelHotkeyCapture } else { ConfigAction::StartHotkeyCapture });
```
Row 2: label `Pick item`, accessible label `Pick item: <chord>`, `cfg.pick_button_rect`, actions `StartPickCapture` / `CancelPickCapture`,
tooltip `System-wide while FerrisFilter runs, so other apps lose this chord. Click, then press a new combination.` at rest, `HOTKEY_CAPTURE_TIP` while capturing.
Factor a helper (`keybind_row(ui, cfg, ctx, view, label, rect_slot, start, cancel, tip)`) rather than copying twice. `ConfigViewCtx.hotkey` (:284) gets a sibling
`pick_hotkey`; the section is drawn only when row views exist (:400). Reset button (`heading_reset_button`, :455) is shared: enabled when either row is not default;
`HOTKEY_RESET_TIP` becomes `Reset to Ctrl+Shift+Z and Ctrl+Shift+F`; `ResetHotkey` sets both pending chords.
Test helpers to extend: `rest_row` / `click_hotkey_row` (:1705-1740), constructor literal `hotkey: None` (:1701).

---

### `src/overlay/config_state.rs` (pending-edit model)

**Analog:** same file, `hotkey_pending: Option<Chord>` (:116) and `hotkey_pending/set_hotkey/hotkey_dirty/clear_hotkey` (:494-512).
Add `pick_pending` with the identical four accessors; update `dirty_count` (:490, count each pending chord as 1), `revert` (:800), `revert_scope(Styles)` (:809),
`scope_dirty_count(Styles)` (:831), and `reloaded` (:515, keeps the pending chord). One Reset sets both as one revertible action.

---

### `src/overlay/apply_all.rs` (batch write, all-or-none)

**Analog:** step 4 (:308-330) quoted in RESEARCH; copy the whole shape:
```rust
let settings_part = match config.and_then(ConfigState::hotkey_pending) {
    Some(chord) => {
        let path = settings::path(root);
        let guard = match fs::read(&path) { Ok(b) => Some(b),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(_) => return Err(ApplyAllError::Invalid(SETTINGS_UNUSABLE.to_string())) };
        let new = settings::render_hotkey(guard.as_deref(), &chord.text())
            .map_err(|()| ApplyAllError::Invalid(SETTINGS_UNUSABLE.to_string()))?;
        Some(SettingsPart { path, guard, new, chord })
```
Change: condition is `hotkey_pending.or(pick_pending)`; `SettingsPart` holds `chord: Option<Chord>` and `pick: Option<Chord>`; render once with `render_chords`
(both keys in one write). Add `Prepared::pick_hotkey()` beside `hotkey()` (:135), `Committed.pick_saved` beside `hotkey_saved` (:167), clear after commit (:484-489).
In `app.rs::apply_everything` (:663, swap at :712-741, extras ` Show / hide is now {}.` at :783) add ` Pick item is now {}.`; `hotkey_only()` (:549) counts a pick-only Apply as chord-only (no in-game reload);
`run_apply` (:2204-2251) updates `self.settings.pick_hotkey` and tray state.

---

### `src/overlay/app.rs` (event loop edits)

**Analog:** the existing blocks. Replace the single `try_recv` (:3920-3941, excerpt shown in picker_glue section above and in RESEARCH "Slot dispatch") with a
`while let Ok(event)` drain that acts only on `HotKeyState::Pressed` and dispatches `slot_for_id`; the Toggle arm keeps the existing body verbatim
(`capture_live_hotkey()` else `win::foreground_is_game_or_overlay(self.window.as_ref())` -> `toggle_requested = true`).
`capture_live_hotkey` (:3028-3037) generalise:
```rust
fn capture_live_hotkey(&mut self) -> bool {
    if self.capture.is_none() { return false; }
    self.capture = None;
    if let Some(live) = self.hotkey.live() { self.pick_hotkey(live); }   // NAME COLLISION: pick_hotkey is the TOGGLE's setter
    true
}
```
Name the new slot setter differently (e.g. `pick_slot_chord`), see Pitfall 7. `chat::decide(.., self.reload.is_running(), ..)` (:2257) and the quit checks (:2782, :2808)
use a shared `keys_in_flight()` = reload OR pick. `capture_frame` (:2957) compares the pointer to the capturing row's rect. `hotkey_row_view(held)` (:3052) takes a slot.
Also the stale / retry helpers (:2866-2936) are parameterised by slot, not copied. Existing tests (:9225-9700) must pass unchanged.

---

### `src/settings.rs` (config, file-I/O)

**Analog:** `hotkey` handling. Four touches per key: field + `_invalid` flag (:61-65), salvage path (:353-361) and literal (:365-377), typed-path validation + warning (:406-421), serialisation.
```rust
pub fn saved_hotkey(&self) -> Option<Chord> { self.hotkey.as_deref().and_then(usable_hotkey) }
const BAD_HOTKEY: &str = "`hotkey` is not a usable key combination, so Ctrl+Shift+Z is used";
fn usable_hotkey(text: &str) -> Option<Chord> { Chord::parse(text).ok().filter(Chord::is_bindable) }
```
Add `pick_hotkey`, `pick_hotkey_invalid`, `saved_pick_hotkey()`, `BAD_PICK_HOTKEY` naming `pick_hotkey` and `Ctrl+Shift+F`, and treat equal-to-`hotkey` as invalid.
Extend `reload_hotkey_warning` (:187) for the new sentence. Generalise `render_hotkey` (:545-557; returns `Err(())` for non-object bytes, inserts only its key, keeps every other key)
to `render_chords(existing, hotkey: Option<&str>, pick: Option<&str>)`; keep `render_hotkey` as a wrapper (used by `new_screenshot`). Tests extend the block at :1351-1535
(valid, invalid, wrong type, reserved, no modifier, equal to `hotkey`, unknown-key preservation, non-object bytes).

---

### `src/overlay/screenshot.rs`, `src/overlay/mod.rs`, `src/overlay/tray.rs`

- screenshot.rs: add `pick_hotkey` / `capture_pick_hotkey` next to `ShotArgs.hotkey` / `capture_hotkey` (:113-117), parse at :303-310, literal :335-336, extend test `hotkey_flags_are_read` (:660); both capture flags together is a parse error. `new_screenshot` (app.rs:1359-1410) writes `pick_hotkey` via `render_chords`, builds `HotkeyRuntime::inert` per slot.
- mod.rs:100-115: load both saved chords, build the two-slot `startup`, join the second warning into `hotkey_warning` (app.rs:1735-1737), pass the combined tooltip/failure line to `tray::build`.
- tray.rs `set_hotkey_state` (:138): single `status_item`; fold both chords into one line, e.g. `FerrisFilter — Ctrl+Shift+Z to toggle, Ctrl+Shift+F to pick`; failure lines joined with `; `.

## Shared Patterns

### Foreground and held-key discipline
**Source:** `src/overlay/chat.rs` `reload_steps()` (:109) and `WinSink` arms (`VerifyForeground`, `VerifyModifiersStillUp`)
**Apply to:** `pick_steps()`, `picker_glue.rs` gate. Check foreground before every key group; never synthesise a key-up; one `send_chord` batch only; no retry.

### Clipboard guard
**Source:** `chat.rs` `ours_after_write` (:257) and the `ours == clipboard_sequence()` restore guard (:379-395)
**Apply to:** `RestorePickClipboard`. Saved text is never logged or persisted; picked text stays in memory; status shows only the class.

### Status messages
**Source:** `apply_message: Option<(String, w::StatusKind)>` (app.rs:178), written as at app.rs:4121-4137
**Apply to:** every pick outcome (no `shell::event_from` change). UI-SPEC wording verbatim; hover text constants for `Nothing copied`, `Not an item`, `Release the pick keys, then press again`.

### Thread affinity
**Source:** hotkey.rs header (:6-10)
**Apply to:** `register` / `unregister` stay on the UI thread; the worker never touches the registrar.

### Fakes only in tests
**Source:** `FakeRegistrar` (hotkey.rs:262), `RecordingSink` / `FailingSink` (chat.rs:519-545), `hotkey_app` (app.rs:9203), `tests/isolation_guard.rs`
**Apply to:** all new tests. No real hotkey, `SendInput` or clipboard; any new spawn pins `FERRISFILTER_HOME` and `FERRISFILTER_GAME_DIR`.

## No Analog Found

| File / piece | Role | Data Flow | Reason |
|--------------|------|-----------|--------|
| `AwaitCopy` polling step and `classify_copy` | utility | polling | No existing step polls the clipboard sequence; build from `win::clipboard_sequence` / `read_clipboard_text` with the `modifiers` poll loop (`Step::VerifyModifiersUp`, chat.rs `MODIFIER_POLLS` / `MODIFIER_POLL_MS`) as the loop idiom |
| `WaitChordUp` step | utility | polling | Same: copy the `VerifyModifiersUp` poll loop and add the main-key check via `win::keys_down` |
| Two-chord A<->B swap path | service | transaction | Single-slot swap has no equivalent; follow RESEARCH Pattern 2 |

## Metadata

**Analog search scope:** `src/overlay/` (chat, hotkey, chord, win, config_view, config_state, apply_all, app, app/throttle_glue, screenshot, mod, tray), `src/settings.rs`
**Files scanned:** about 14 (targeted reads; line map reused from 53-RESEARCH.md)
**Pattern extraction date:** 2026-12-06
