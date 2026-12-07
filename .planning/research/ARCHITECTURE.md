# Architecture Patterns: v0.8.0 Item Picker

**Domain:** item-under-cursor to filter rule, inside an existing egui/eframe overlay (~92k LOC Rust)
**Researched:** 2026-12-06
**Overall confidence:** MEDIUM-HIGH for integration points (read from this repo), MEDIUM for the
egui child-viewport behaviour, LOW for the PoE2 item-text format and the game data tables (need
real samples and a spike; flagged below).

The old v0.7-era research is archived in `.planning/research/_archive-pre-v0.8/`.

## Recommended Architecture (one paragraph)

The picker is a **transient front-end over an ordinary pending rule**. A second global hotkey
fires a worker thread that sends Ctrl+C to the game and reads/restores the clipboard (modelled
on `chat.rs`). The text goes through a pure parser (`src/item_text.rs`) and a pure picker model
(data-driven entry table, strictness stages to condition lines). A session object inserts a
normal rule at the top of the RULES list through the existing `RowAction` path, rewrites it on
every chip change, and ends in either the existing `run_apply` (Confirm) or a `Delete` of that
one rule (Cancel). The picker window is a second OS window (egui child viewport) whose view code
takes a plain `&mut Ui`, so it can be re-hosted inside the docked window if the viewport spike
fails. Icons come from a lazily loaded atlas file beside `ff.exe`, with a fallback icon.

```
 global hotkey (pick chord)            worker thread (never the UI thread)
 app.rs:3917 poll, dispatch by id ---> PickSend::start(steps)
        |  foreground gate               VerifyModifiersUp -> VerifyForeground -> SaveClipboard
        |  (game or overlay)             -> SetClipboard(sentinel) -> Ctrl+C -> WaitClipboardChange
        |                                -> Capture text -> RestoreClipboard
        v                                         |
 UI thread polls (next to app.rs:4121)  <---------+  Result<String,String>
        |
 item_text::parse(text) -> Item  (pure)
        |
 picker::model::build(&Item, &ClassCatalog, &StyleSet) -> PickModel  (pure; entries table)
        |
 PickerSession { block_id, model, choices, auto_name }
        |  every chip change:  Delete(old) + AddRule + SetName + lines + SetDefenceSelection + ApplyStyle
        |                      (one batch through run_row_actions, rules.rs:1759 path)
        +--> Confirm: close viewport, run_apply(ctx,false) (app.rs:2179) -> chat::decide -> reload
        +--> Cancel/Escape: RowAction::Delete(block_id), focus game (no keys)
```

## Question 1: Hotkey, capture flow, threading

### Where the pick hotkey registers

- Today there is exactly one chord: `HotkeyRuntime` (`src/overlay/hotkey.rs:60`) owns one
  `Box<dyn HotkeyRegistrar>` (a `GlobalHotKeyManager`), one `live` chord, one `shown` chord.
  `OverlayApp.hotkey` (`app.rs:98-102`) is polled at `app.rs:3920-3941`: **one**
  `GlobalHotKeyEvent::receiver().try_recv()` per frame, compared with `hotkey.live_id()`.
  With two hotkeys this must become a drain loop that dispatches by id, otherwise the pick
  event is consumed and dropped by the toggle comparison (existing code drains without keeping
  non-matching events).
- **Recommendation:** keep `HotkeyRuntime` as is (it is well tested: swap, fallback, release) and
  create a **second instance** for the pick chord, with its own `GlobalHotKeyManager`, built in
  `overlay::launch()` on the main thread (hotkey.rs:6-10 requires registration on the thread that
  created the manager; never register on a worker). Wrap both in a small `Hotkeys { toggle, pick }`
  struct with a `HotkeySlot { Toggle, Pick }` enum so `apply_everything`
  (`app.rs:666`, `apply_all.rs`), `begin_shutdown` (`app.rs:3088`, `release()` both) and the tray
  tooltip stay a single seam. Event ids are `Chord::id()` (chord.rs:427), unique per chord.
- Defaults: add `chord::DEFAULT_PICK` = `Ctrl+Shift+F` next to `DEFAULT` (chord.rs:77). It is not
  in `RESERVED` (chord.rs:96). Add a check that the two slots never hold the same chord (in
  `ConfigState::set_hotkey` and again in `begin_swap`); the OS would also refuse the second
  registration (`AlreadyRegistered` -> `InUse`), but a clear message is better.
- Settings: `ff-settings.json` gets `pick_hotkey` beside `hotkey` (settings.rs:56-65, 176, 201,
  539 `render_hotkey` -> generalise to write both keys in one render, other keys kept, unknown keys
  preserved). Same invalid-value fallback + warning pattern as `hotkey`.
- CONFIG: `config_view.rs:283` (`hotkey: Option<HotkeyRowView>`) becomes a list of rows (Show /
  hide overlay, Pick item); `ConfigState.hotkey_pending` (config_state.rs:111, 490-511, 800-831)
  becomes per slot; `AllResult.hotkey_saved` (app.rs:527, apply_all.rs:167) becomes per slot; the
  register-new-before-unregister-old swap (app.rs:712-795) runs per slot, all-or-none. Keep the
  existing single **Reset to defaults** on the Overlay heading but make it reset both rows (one
  pending edit); a per-row reset is not worth the layout work. Decision flag for the author.
- Capture: `capture_live_hotkey()` (app.rs:3936) must treat a press of **either** live chord as the
  captured chord while the CONFIG row is capturing.

### Foreground gate

Reuse `win::foreground_is_game_or_overlay` (win.rs:311) for the pick press, same as toggle. When
the overlay is foreground the capture plan still starts with `FocusGame`, so Ctrl+C goes to the
game, but the cursor is wherever it was; this is harmless and matches the requirement text. If
the author prefers game-only gating, it is a one-line difference
(`win::game_is_foreground(&find_game_window()?)`).

### Capture plan (clone the `chat.rs` pattern, do not fork it)

`chat.rs` already has the exact seam: `Step` enum (chat.rs:67), `reload_steps()` (109),
`execute()` (136, restores the clipboard exactly once on failure), `WinSink` (312) over `win.rs`
wrappers, and `ReloadSend` (242, one worker, `mpsc`, repaint notify).

Add, as a new `pick_steps()` in `chat.rs` (or a sibling `item_copy.rs` reusing `Step`/`execute`):

1. `VerifyModifiersUp` (the user is still holding Ctrl+Shift+F; it polls 12 x 25 ms already, so
   a late release is tolerated; Ctrl+C with Shift still down would be Ctrl+Shift+C).
2. `VerifyForeground` (game) - keys go nowhere else. `FocusGame` first only if the overlay was
   the foreground.
3. `SaveClipboard`, then `SetClipboard(<sentinel>)`. The sentinel is what makes "Ctrl+C produced
   nothing" detectable (hovering empty ground, chat open, game ignoring the key). Record
   `win::clipboard_sequence()` (win.rs:689) after our own write.
4. `VerifyModifiersStillUp`, `Chord(Key::Ctrl, Key::C)` - add `Key::C` (vk 0x43) to `Key`
   (chat.rs:48).
5. New `Step::WaitClipboardChange(timeout_ms)`: poll `clipboard_sequence()` every ~10 ms up to
   ~500 ms; if unchanged -> `Err("nothing was copied (is the cursor over an item?)")`.
6. New `Step::CaptureClipboard`: `win::read_clipboard_text(owner)` (win.rs:598) into a field of the
   sink; the worker returns it. The text is never logged (same rule as chat.rs).
7. `RestoreClipboard` (existing, guarded by the sequence-number check so a user copy in the
   meantime is not clobbered).

`InputSink::run` returns `Result<(), String>`; keep that and give `WinSink` a
`take_captured() -> Option<String>`. The worker is
`move || { let mut s = WinSink::new(game, owner); chat::execute(&mut s, &pick_steps())?; s.take_captured().ok_or(..) }`.
Generalise `ReloadSend` to a small `OneShot<T>` (or add `PickSend` with `Result<String,String>`)
so the same "one in flight, never queued" rule holds.

### Threading

- Worker thread only for steps 1-7 (they sleep and call Win32). The UI thread polls the result
  next to `self.reload.poll()` (app.rs:4121) and `request_repaint()` is called by the worker's
  notify closure (as at app.rs:2275), because the overlay may have no input events.
- Mutual exclusion: ignore a pick press while `self.reload.is_running()`, while a pick worker is in
  flight, or while the folder dialog is open (`app.rs:4069` pattern). A press while the picker is
  already open **re-picks** (Cancel the old pending rule, open the new one); this is the natural
  behaviour when the player hovers another item with the picker still up.
- Clipboard owner: `win::clipboard_owner(&self.window)` exactly as the reload does (app.rs:2263);
  no cached window -> skip with a reason, never an ownerless clipboard write.
- Risk (LOW confidence, verify in the first manual UAT): PoE2 honours Ctrl+C on hover for
  inventory/stash/ground items. Exiled Exchange 2 and Awakened PoE Trade rely on the same key,
  so the mechanism is established; ground labels need a manual check.

## Question 2: New modules

| Module | New/Mod | Responsibility | Depends on |
|--------|---------|----------------|------------|
| `src/item_text.rs` | NEW, pure, lib-level | `parse(&str) -> Result<Item, ParseError>`; no egui, no Win32. | nothing |
| `src/overlay/picker/mod.rs` | NEW | `PickerSession` (block id, model, choices, auto-name), pure transitions: `cycle(entry)`, `set_style`, `lines()`. | item_text, model |
| `src/overlay/picker/entries.rs` | NEW | The **data-driven entry table** (below). | item_text |
| `src/overlay/picker/model.rs` | NEW, pure | `build(&Item, &ClassCatalog, &BaseIndex) -> PickModel`; `PickModel::rule_spec(&choices) -> RuleSpec { name, condition_lines, defence_mask, style }`. | entries, classes.rs |
| `src/overlay/picker/view.rs` | NEW | `show(ui, &mut PickerSession, &AtlasView, &Skin) -> PickerAction { None, Confirm, Cancel }`, takes `&mut Ui` so any host works. | skin::editor/widgets |
| `src/overlay/picker/atlas.rs` | NEW | Lazy loader, `IconRef::{Cell(uv), Fallback}`. | image, locations |
| `src/overlay/app/picker_glue.rs` | NEW | The thin `impl OverlayApp` glue (hotkey dispatch, result poll, session start/finish, viewport host). `app.rs` is already 9,860 lines; `app/throttle_glue.rs` is the precedent. | all above |
| `src/overlay/chat.rs` | MOD | `Key::C`, `pick_steps()`, two new `Step`s, `take_captured`, generalised one-shot worker. | |
| `src/overlay/hotkey.rs` | MOD | `Hotkeys { toggle, pick }`, slot enum. | |
| `src/overlay/chord.rs`, `settings.rs`, `config_state.rs`, `config_view.rs`, `apply_all.rs`, `app.rs` | MOD | Second hotkey slot end to end (see Q1). | |
| `src/overlay/rules.rs` | MOD (small) | Optional `RowAction::SetPicked` (below); otherwise none. | |
| `src/overlay/screenshot.rs` | MOD | Picker flags (Q4). | |
| `src/locations.rs` | MOD (small) | `exe_dir()` + atlas lookup; the only place that asks the OS for a folder (CLAUDE.md rule, `tests/isolation_guard.rs`). | |

### The parser (`item_text.rs`)

PoE2's Ctrl+C text is sections separated by a line of `--------`; section 1 is
`Item Class: <c>` / `Rarity: <r>` / name / (base for Magic? no: Magic has a single line that
embeds the base; Rare and Unique have name then base; Normal has the base only). Expected fields:
`Item Level`, `Quality: +N%`, `Sockets: S S` (count tokens), `Armour/Evasion/Energy Shield`
lines (rolled values), `Waystone Tier`, `Stack Size: n/m`, `Corrupted`, an `Unidentified`
marker, requirements. Design rules:

- Tolerant line scanner, `key: value` with unknown lines ignored (new league lines must not
  break picking). Output `Item { class, rarity, name, base: Option<String>, item_level,
  quality, sockets, corrupted, unidentified, unid_tier, waystone_tier, stack, has_armour,
  has_evasion, has_es }`, every numeric `Option`.
- Magic items embed the base in the name ("Sturdy Iron Ring of the Whale"). Resolve with a base-name
  dictionary (longest base name contained in the name). The dictionary is the atlas index
  (Q5), so the parser takes `&dyn Fn(&str) -> Option<&str>` or the model does the resolution; the
  parser itself stays dictionary-free. Unresolvable -> `base: None`, the Base chip is simply
  omitted (the picker still works).
- **Defence presence** from rolled item text is not the base value (a local flat mod, quality
  or an implicit can change the numbers; a base with `BaseEvasion 0` could in theory show
  Evasion from a mod). Prefer **base facts from the atlas index** (Q5 stores per-base defence
  bits), falling back to item text only when the base is unknown. Flag for the author.
- Confidence: LOW on exact line spellings for unidentified items (`UnidentifiedItemTier` has no
  obvious text line), waystones, gems and currency. **First task of the milestone: collect 15-20
  real Ctrl+C samples** (one per category, unidentified rare/magic, waystone, currency stack,
  unique, corrupted, socketed, flask, charm, jewel) from the author into
  `tests/fixtures/item-text/*.txt`; the parser is table-tested against them.

### The picker entry table (data-driven)

Everything the author may add or remove is one row in a `const`/static slice:

```rust
pub struct EntrySpec {
    pub id: &'static str,                 // stable key, also used by tests and settings
    pub label: &'static str,              // chip title
    pub applies: fn(&Item, &PickCtx) -> bool,
    pub stages: fn(&Item, &PickCtx) -> Vec<Stage>,   // strictest first; last stage is "off"
}
pub struct Stage {
    pub caption: String,                  // "Exact base", "Same class", "Weapons", "Off"
    pub lines: Vec<String>,               // filter condition lines, e.g. `BaseType == "Sapphire Ring"`
    pub defences: Option<u8>,             // Simple Defences mask (group::COMBOS bits), see Q3
}
pub const ENTRIES: &[EntrySpec] = &[BASE, RARITY, ITEM_LEVEL, UNID_TIER, QUALITY,
    SOCKETS, CORRUPTED, DEFENCES, WAYSTONE_TIER, STACK_SIZE];
```

`PickCtx` carries `&ClassCatalog` (classes.rs:15, built from `config.json`, so the "class group"
stage is data, not a literal), the base index and the style set. A chip state is
`choices: Vec<usize>` (stage index per applicable entry, default 0 = strictest). Adding an
entry = one function pair + one table row; removing = delete the row. The strictness stages
required by the milestone map as:

- Base: `BaseType == "<base>"` -> `Class == "<class>"` -> `Class == <class group list>` -> off.
- Rarity: `Rarity == X` -> ordered forms `Rarity >= X` / `Rarity <= X` over the known rarities
  (Normal < Magic < Rare < Unique) -> off.
- Numeric entries (item level, unidentified tier, quality, sockets, waystone tier, stack size):
  `== n` -> `>= n` -> off (use `>=`/`<=` only; `Between` stays in the rule editor).
- Corrupted: `Corrupted True/False` (bare boolean, no operator, as `generate` does) -> off.
- Defences: stage lines empty, `defences: Some(mask)` for the item's base type, -> off (mask 0).
- AreaLevel is deliberately absent.

Every produced line must pass the existing grammar gate (`overlay/grammar.rs`); add a model test
that runs each stage of each entry for each fixture through it. Output lines use the same
spellings the overlay writes (`==` exact, quoted lists) so the rule editor round-trips them.

## Question 3: The pending `Picked: <base>` rule

### Reuse, do not reinvent

`RowAction::AddRule` (rules.rs:129) calls `doc.insert_rule_at_top(vec!["Show"])`
(rules.rs:1759, filter/structure.rs:200) and returns the new `BlockId` as `ActionOutcome.focus`.
`run_row_actions` (app.rs:2328) batches actions, sets `ApplyState::Unapplied` when the document is
dirty, and clears event messages. Everything else the rule needs already exists as an action:
`SetName` (writes `# ff:name`), `ApplyStyle(id, name)` (writes `# ff:style <id> <name>` + actions),
`AddLine`/`EditLine`/`RemoveLine`, and `SetDefenceSelection { id, mask }` (rules.rs:169, which
creates the `# ff:group <id> <k>/<n>` run for n > 1 blocks and keeps copies identical).

### Lifecycle

1. **Open** (pick result arrives): if a session exists, run its Cancel first. Compute
   `RuleSpec`, then in one batch: `AddRule` -> take the id from `ActionOutcome.focus` ->
   `SetName("Picked: <base>")` -> one `AddLine` per condition line -> `SetDefenceSelection` when the
   defence stage is on -> `ApplyStyle`. The RULES list (docked window) shows the rule at the top
   immediately, which is the live preview. `run_row_actions` collapses all of this into one
   pending edit; Revert (`Discard rule changes?`) already undoes it with everything else.
2. **Chip change**: the simplest robust rewrite is **delete + recreate at the top** in one batch
   (`Delete(old_id)` then the open sequence). Block ids are not stable across it, so the session
   stores the new id from `focus`. This avoids a bespoke line differ and gets group handling for free
   (`Delete` removes the whole `# ff:group`). Only the lines owned by the picker change; other
   pending edits are untouched because the rule is always the first block. Optional later
   optimisation (not for the POC): a `RowAction::SetPicked { id, lines }` calling
   `doc.replace_block_lines` (filter/edit.rs:290) for the non-group case.
3. **Name is editable**: the session keeps `auto_name`. A rewrite re-applies the name only when
   the rule's current `# ff:name` still equals `auto_name` (read via `WorkingFilter::row(id)`,
   rules.rs:1259); an edited name survives chip clicks.
4. **Manual edits to conditions while the picker is open**: the picker owns the rule's condition
   lines; the next chip click overwrites them. Accept and document; the picker window is the
   focus of attention. (Alternative if the author dislikes it: disable the rule's expand in the
   list while a session is open.)
5. **Confirm**: close the viewport first (so it cannot hold focus or draw during the reload), then
   call `run_apply(ctx, false)` (app.rs:2179). That already does: validate all pending edits
   (all or none), write, `chat::decide` + `with_owner` + `reload.start` (app.rs:2254-2290) which
   focuses the game itself. Nothing new in the reload path. Confirm applies **all** pending
   edits, as the requirements say; the status line (shared) reports the result.
6. **Refused Apply** (grammar error elsewhere, changed on disk, tier errors): `run_apply`
   returns `false` and opens the existing popups/status in the main window. Close the picker
   anyway and keep the rule as an ordinary pending rule. The user fixes the problem in the main
   window; no new state machine.
7. **Cancel / Escape / window X**: `Delete(session.block_id)` through `run_row_actions`; then
   `win::focus_game` (no keys sent) so the game gets focus back. Other pending edits are untouched
   (the delete is the exact inverse of the insert at the top).
8. **Session invalidated** (user hit Revert, Reload, switched filter, deleted the rule in the list,
   or the id no longer resolves): each frame `working.row(block_id).is_none()` -> drop the session
   and close the window without any delete. Same for hiding by tray Quit (`request_quit`
   app.rs: the Unapplied-changes popup counts the pending rule like any edit).
9. **No filter loaded** (`self.working` is `None`, folder missing): the pick press shows the
   status message and does nothing; do not open the picker.

### Defences and groups: one caveat

`SetDefenceSelection` can turn the pick into 2-4 blocks. `ActionOutcome.focus` then points at the
first block of the group; `Delete(id)` and the style/name actions operate on the group as one rule
(rules.rs documents this). Add a test that Cancel after a multi-block pick restores the document
bytes exactly.

## Question 4: Second OS window vs a modal in the docked window

### Facts in this repo that constrain the choice

- The window is one `eframe::run_native` root viewport (mod.rs `native_options`, undecorated,
  always on top, `with_active(false)`), docked by raw Win32 `SetWindowPos` in physical pixels
  (`win::dock_left`, win.rs:253; `skin/window.rs:16,40`), because egui's logical-point
  `OuterPosition` is wrong across DPI. It shows via `SW_SHOWNOACTIVATE` and **hides itself when it
  loses focus** (`visibility::advance`, app.rs:4054-4092). The game taking focus after the reload
  is that same click-away.
- Everything keyed to "the window" is single-HWND: `self.window` (from `win::from_frame`,
  app.rs:3892), clipboard owner, `foreground_is_game_or_overlay`, instance guard.
- Screenshot mode renders the root viewport once and saves the PNG.

### Recommendation: second window as an **immediate child viewport**, hosted behind a thin seam

Why a real second window: the milestone asks for it, it must be centred over the game (the docked
window is 660 pt at the left edge and cannot be centred), and it must be visible *together with* the
docked RULES list so the live preview is visible. A modal in the docked window would dim that very
preview, be 660 pt wide, and not be "over the game".

Why immediate (`ctx.show_viewport_immediate`) and not deferred: the picker view needs `&mut` access
to the session, atlas and skin; deferred viewports require `Send + Sync` shared state (Arc<Mutex>).
An immediate viewport runs its callback inside the parent frame, so it borrows `self` normally. The
skin (`skin::install(&ctx)`, fonts, textures) is Context-wide, so it is shared.

Required handling (each is a known integration point, none exists today):

| Concern | Handling |
|---------|----------|
| Window handle | `Frame` only exposes the root HWND. Find the child by title (own PID, e.g. "FerrisFilter Picker") with `EnumWindows`, once; cache as `picker_window`. |
| Centring | New `win::center_on_game(&hwnd, w_pt, h_pt)` mirroring `dock_left` (same `target_monitor`/`monitor_work_area_px`/`monitor_scale`, win.rs:208-250) using `SetWindowPos` in physical pixels; add a pure `skin::window::center_rect_px` beside `dock_rect_px` (unit-tested, DPI 100-200%). Do not use egui `OuterPosition`. |
| Auto-hide of the main window | While a session is open, pass `focused = true` into `visibility::advance` the way `folder_dialog::keep_visible` (app.rs:4060) does for the folder dialog; add `picker::keep_visible(real_focus, picker_open, picker_focused)`. Treat `viewport().focused` of **either** viewport as focus. The main window must not conceal while the picker is up, and must still be shown (reveal) when a session opens. |
| Foreground gate | `foreground_is_game_or_overlay` (win.rs:311) must also accept the picker HWND, or the show/hide hotkey and pick hotkey stop working while the picker is focused. |
| Focus on open | Open with focus (so Escape and chips work); the capture worker has already finished by then, so nothing needs the game foreground. Confirm's reload does `FocusGame` itself; Cancel calls `focus_game`. |
| Hidden root | Root `SW_HIDE` via conceal must not kill the child; verify the repaint heartbeat (app.rs:4033 note) still drives it. A picker open forces the main window shown, so this should not arise. |
| Close request | `viewport().close_requested()` on the child = Cancel. The root's single Close site (app.rs:4622) is untouched. |
| Hotkey while open | Pick press re-picks; toggle press while the picker is open is ignored (do not hide). |
| Tray Quit while open | `begin_shutdown` closes the viewport; the pending rule goes through the normal Unapplied-changes popup. |

**Spike gate (do first in the picker phase, half a day):** a bare child viewport with
`always_on_top`, no decorations, no taskbar entry, centred by `SetWindowPos`, on a 125% and a
150% monitor, over a windowed-fullscreen PoE2; confirm focus, Escape, DPI, and that the main window
does not conceal. The exact `show_viewport_immediate` callback signature in egui 0.36 must be read
from the docs at that point (not verified here; LOW confidence on signature, MEDIUM that
immediate child viewports are supported by eframe 0.36 on Windows).

**Fallback if the spike fails** (stuck focus, flicker, DPI): host the same
`picker::view::show(ui, ...)` in an `egui::Modal`/`Window` in the root viewport, using the existing
popup style (`skin::popup::ff_modal`, popup.rs:48, as a pattern, not as a 2-button popup). The
docked window grows no wider; the preview is then the collapsed first row under the modal backdrop.
The view code is identical, which is why it must take `&mut Ui` and own no viewport logic.

### Screenshot mode (debug only)

`screenshot.rs` `ShotArgs`/`parse` (screenshot.rs:123) gains `--picker`, `--item <file>` (an item
text file; also `--item-sample <armour|waystone|currency|unidentified|unique|magic>` embedded
fixtures), `--picker-choices <entry=stage,...>` and `--atlas <dir>` (defaults to the repo's
committed atlas in debug). It builds the session straight from the text (no hotkey, no clipboard, no
game), opens the picker, and saves the PNG. For a child viewport, screenshot the child with
`send_viewport_cmd_to(child_id, Screenshot)`; if that proves awkward, render the picker view into
the root viewport in screenshot mode (the `&mut Ui` seam makes this a few lines). The temp-home
guard (`guard_env`, screenshot.rs:404) already covers it; stage a filter via `--filter` as today.
Add a `parse` test like `hotkey_flags_are_read` (screenshot.rs:660). Needed for the Release Review
README screenshots.

## Question 5: Atlas pipeline, format, location, notice

### ff-art

- `tools/ff-art/src/main.rs`: `open_game` (274), `read_dds` (280), `extract` (343) and
  `pack_atlas` (433) exist. `[[atlas]]` (manifest.toml:322) packs a **fixed grid** of equal cells
  from one sheet; item icons are separate DDS files of different sizes, so add a new manifest
  section and subcommand instead of bending `[[atlas]]`:

  ```toml
  [item_icons]
  out_dir = "items"            # under assets/poe2/
  cell_px = 48                 # px per inventory cell (w x h cells -> w*48 x h*48)
  max_sheet = 4096
  classes = ["..."]            # item classes worth a picker icon (equipment, flasks, charms,
                               # currency, gems, waystones, jewels, ...), data, not code
  ```
  Run as `cargo ff-art items` (kept out of the default `extract`, which stays fast; document in
  `tools/ff-art/README.md`; the default does not need to re-pack 1,500 icons for a UI art refresh).
- **Base type -> art path** (game data tables; LOW-MEDIUM confidence, needs a spike with the
  author's install): `BaseItemTypes` (name, class, width/height, defence refs) ->
  `ItemVisualIdentity.DDSFile` (e.g. `Art/2DItems/...dds`). `poe_data_tools` 4.0.1 has a `dat`
  module (docs list modules `dat`, `file_parsers`, `fs`, `hasher` only; table-reading API and whether
  it bundles the community `dat-schema` were **not verifiable** from docs.rs). Spike: read
  `BaseItemTypes.datc64` with the schema (commit a pinned `schema.min.json` under
  `tools/ff-art/schema/`; do not fetch at run time). If the crate cannot read tables, fall back to
  `poe_data_tools-cli` exporting JSON once, committed as `tools/ff-art/data/*.json`.
  Names must equal what filters match (`BaseType` text) - verify the special cases (uncut gems
  carry levels, waystones, stackable currency) against `config.json` / `mapping.json`.
- Render each DDS (via the existing `read_dds`/`image-extras`) fit into `w*cell_px x h*cell_px`
  with a shelf packer (rows sorted by height) into one sheet, `max_sheet` wide. Size budget:
  ~1,500 bases at 48 px/cell is roughly a 3,200 x 3,200 sheet (40 MB RGBA in memory, a few MB to
  ~10 MB PNG). Decide the budget at the spike; if too big, drop `cell_px` to 40 or exclude classes.
  **Do not** render at the game's native 78 px/cell.

### File format and index

Two files, always shipped and loaded together (a mismatch is impossible because they come from one
release; the loader validates `sheet.w/h` against the PNG):

- `item-icons.png` - the sheet (RGBA).
- `item-icons.json` - `{ "version": 1, "sheet": [w,h], "cell_px": 48,
  "bases": { "<BaseType>": { "r": [x,y,w,h], "class": "Rings", "def": 0b101 } } }`
  where `def` bits are the base's Armour / Evasion / Energy Shield presence from `BaseItemTypes`
  (so the picker's defences chip and its Simple Defences mask are exact), and `class` supports
  the magic-name base resolution and class chip. This is the "base type -> cell index" the
  milestone asks for, and it doubles as the base-name dictionary for the parser.

Alternative considered and **not** recommended for the POC: one container with a PNG per icon
(decode only the shown icon, ~KB instead of a 40 MB sheet). Better memory, but the milestone says
atlas, `skin::minimap` already paints atlas UVs, and a single texture + UV rect is the simplest
draw path. Revisit only if the sheet's memory is a problem at UAT.

### Where it lives and how everything finds it

- Committed source of truth: `assets/poe2/items/` (committed like the other extracted art, so the
  tag-triggered `release.yml` can package it with no game install; **note repo growth on every
  refresh**, a few MB of binary per game patch; Git LFS is optional and not recommended for a
  solo repo).
- At run time: `ff.exe`'s own folder (installed: `%LOCALAPPDATA%\Programs\FerrisFilter\`, zip:
  wherever it is extracted). This is deliberately **not** `%APPDATA%\FerrisFilter`: the atlas is
  versioned with the exe, and the v0.7 rule "no walk-up from the exe" (CLAUDE.md,
  `src/locations.rs`) is about user files, not shipped assets. Add `locations::exe_dir()` and
  `locations::item_atlas_dir() -> Vec<PathBuf>` (candidates in order):
  1. `FF_ITEM_ICONS` env var (dev/tests/screenshot override; must be an existing directory),
  2. the exe's folder,
  3. debug builds only (`cfg(debug_assertions)`): `<CARGO_MANIFEST_DIR>/assets/poe2/items`
     (so `cargo run` and screenshot mode work without copying files).
  `locations.rs` stays the only code that asks the OS; the loader itself takes a `&Path`, so lib
  tests never resolve a real folder (isolation guard) and use a tiny fixture atlas
  (`tests/fixtures/item-icons/` 2-3 icons, committed).
- Loader (`picker/atlas.rs`): state `NotLoaded -> Loading -> Ready(Arc<Atlas>) | Missing`.
  Started the first time a session opens (never at launch), decode PNG + parse JSON on a worker
  (clone of the `leagues`/`update_job` worker + poll pattern), upload one texture on the UI thread
  when ready, then paint a cell with `slice::box_uv`-style UVs. While `Loading`, `Missing`, or for a
  base absent from the index (new league items), draw the **fallback icon**: a small embedded PNG in
  `assets/custom/` or a painted placeholder (rounded rect + class letter), never an error. `Missing`
  logs one line to the status area only if the user opens About; the picker works without art.
  Everything about the pick works with `Missing` (the model needs the index only for the optional
  base facts; with no index it degrades to item-text defence presence).

### Packaging and the GGG notice

- `installer/ferrisfilter.iss` `[Files]` (line ~63): add
  `item-icons.png`, `item-icons.json` and `ITEM-ART-NOTICE.txt` to `{app}` beside `ff.exe`. Uninstall
  removes `{app}` contents automatically (only `%APPDATA%\FerrisFilter` is kept).
- `installer/package.sh`: copy the three files into `$stage` (line ~55-60) and add them to the
  explicit `tar` file list of the zip (line ~65, names are listed explicitly); fail fast with a clear
  message when they are missing (as it does for `ff.exe`). `release.yml`'s `ls dist | wc -l == 3`
  is unaffected (the files are inside the setup and the zip). Extend `installer/verify-exe.sh` or add
  a check that the zip and the installer manifest contain the atlas. Update
  `installer/portable-readme.txt` to mention the atlas files must stay next to `ff.exe`, and its
  hotkey line to add Ctrl+Shift+F.
- `check for updates` is unchanged: it installs the full setup, which carries the atlas (the
  "refresh after a game update = new release" decision holds with no extra code).
- Notice: `assets/poe2/items/ITEM-ART-NOTICE.txt` (committed, shipped): item art (c) Grinding Gear
  Games, extracted from the player's installed game by the author, not affiliated with or endorsed
  by GGG, will be removed on request. `README.md` Credits is the author's text; the agent only
  flags it for the Release Review. `LICENSE.txt` stays the GPL for code; make clear in the notice
  that the art is not GPL.
- The atlas is a **non-code asset**: CI `cargo test --locked` must not need it (tests use the
  fixture atlas); `build.rs` is untouched.

## Data Flow Changes (summary)

- New: pick hotkey -> worker -> clipboard text -> parser -> model -> pending rule at top ->
  (existing) RULES list preview -> Confirm = existing Apply + reload, or Cancel = delete one rule.
- New persisted state: `pick_hotkey` in `ff-settings.json` only. No new file in the FerrisFilter
  folder; no `ff-state.json` change; no network.
- New shipped files beside `ff.exe`: `item-icons.png`, `item-icons.json`, `ITEM-ART-NOTICE.txt`.
- Unchanged: `generate`, `sync`, `apply`, `styles.json`, `tiers.json`, the filter format, the
  economy section, every CLI binary (the picker is `ff`-only).

## Patterns to Follow

- **Pure core, thin view** (`visibility.rs`, `chord.rs`, `strictness.rs`): parser and model have no
  egui/Win32 in their signatures; `picker_glue.rs` and `view.rs` are the only impure files.
- **One worker, one result, repaint notify** (`ReloadSend`, `leagues`, `update_job`).
- **Seam traits for OS effects** (`InputSink`, `HotkeyRegistrar`, `UpdateHttp`): the pick plan runs
  against a fake sink in tests; no test touches the real clipboard or keyboard.
- **Stage-by-stage tests against fixtures** (`tests/fixtures/item-text/`): parser fixtures ->
  model snapshot of every stage's lines -> grammar gate.

## Anti-Patterns to Avoid

- **Parallel rule model.** Do not build the rule text in the picker and splice it into the file;
  go through `RowAction`s so groups, names, styles, dirty state and Revert behave as for any rule.
- **A second Apply path.** Confirm must call `run_apply`; no picker-specific write or reload.
- **Registering the pick hotkey off the main thread** or inside the worker (hotkey.rs:6-10).
- **Single `try_recv` for two hotkeys** (drops events by id mismatch).
- **Reading defence presence from rolled values** when the index can give base facts.
- **Egui `OuterPosition` for centring** (DPI-wrong across monitors, skin/window.rs:3-6).
- **Embedding the atlas** (`include_bytes!`): bloats the exe and the debug build; the decision is a
  file beside the exe.
- **Auto-opening or auto-confirming**: one press = one send sequence, never retried (ToS posture
  in chat.rs header); Confirm is always the user's click.

## Question 6: Suggested build order (phases) and parallelism

Phase numbering continues the repo's sequence; names are suggestions. The author reviews the POC
and adds/removes entries afterwards, so Phases A-C ship a minimal vertical slice first.

| # | Phase | Content | Depends on | Parallel with |
|---|-------|---------|------------|---------------|
| A | **Item text parser + sample corpus** | `item_text.rs`, `tests/fixtures/item-text/*.txt` (author provides real Ctrl+C samples first), tolerant parser, table tests. Human input needed on day one. | none | B, C |
| B | **Icon atlas pipeline (ff-art)** | `[item_icons]` manifest + `cargo ff-art items`, dat-table spike (go/no-go), sheet + index, `ITEM-ART-NOTICE.txt`, commit `assets/poe2/items/`. Needs the author's game install and nightly toolchain; run by the author. | none | A, C |
| C | **Second hotkey + capture worker** | `Hotkeys { toggle, pick }`, `ff-settings.json` `pick_hotkey`, CONFIG row, Apply swap, capture steps + worker, "clipboard text arrives in a status line" as the visible result (debug: shows the first lines). | none (needs only the item text type to hand off) | A, B (touches `app.rs`, `apply_all.rs`, `config_*`: do not run beside D) |
| D | **Picker model + pending rule session** | `picker/entries.rs`, `model.rs`, `mod.rs` session, `picker_glue.rs`: AddRule/Delete/Style/Defences rewrite, auto-name, Confirm/Cancel wiring to `run_apply`; picker view first hosted as an in-window modal for speed. Grammar-gate tests; Cancel byte-exact test. | A (types), C (trigger); B optional (index for base facts, otherwise item text) | none (shares `app.rs`) |
| E | **Picker window** | Viewport spike (go/no-go with fallback), `win::center_on_game`, visibility/foreground interplay, `view.rs` skin work (chips, icon, style picker), atlas loader with fallback icon, screenshot flags. | D, B | F |
| F | **Packaging** | `.iss`, `package.sh`, zip list, `portable-readme.txt`, release checks, dev/test atlas lookup (`FF_ITEM_ICONS`, `exe_dir`), README Credits flag for the author. | B (files exist) | E |
| G | **Release Review** | Per PROJECT.md Milestone Close-out (cleanup, screenshots with `--picker`, version 0.8.0, CHANGELOG draft, author review). | all | none |

Ordering rationale: the parser, the atlas data and the hotkey/capture plumbing have no mutual
dependency, so they are the parallel start (three worktrees). They must be merged in this order
for conflicts: A and B touch no shared files; C touches `app.rs` and config/settings, so it should
land before D and E (both live in `app.rs` glue). The v0.7.2 note in PROJECT.md says parallel
worktree merges needed hand fixes: keep `picker_glue.rs` as a separate file so D/E conflicts stay
small. E before F is not required; F only needs B's output.

## Research Flags for Phases

- **A (parser):** needs real Ctrl+C samples (unidentified tier line, waystones, stack size,
  sockets spelling, currency rarity). LOW confidence until fixtures exist. No library research.
- **B (ff-art):** needs a spike on `poe_data_tools` 4.0.1 table reading and the PoE2 dat schema
  (not verifiable from docs.rs). Go/no-go decided in the first plan. Sheet-size budget decision.
- **C (hotkey/capture):** standard patterns; clone `chat.rs`. Manual check: Ctrl+C on hover works for
  inventory, stash and ground labels in PoE2.
- **D (model/session):** standard; the only subtlety is multi-block Simple Defences groups and the
  delete+recreate rewrite.
- **E (window):** needs the viewport spike (focus, DPI, always-on-top over windowed fullscreen,
  main-window auto-hide). Highest uncertainty in the milestone.
- **F (packaging):** standard; Inno Setup and `tar` list edits only.

## Scalability Considerations

Not user-scaling; resource-scaling:

| Concern | Now | Risk | Approach |
|---------|-----|------|----------|
| Atlas memory | 0 until a pick | ~40 MB RGBA at 48 px/cell for ~1,500 bases | lazy load on first pick; drop the CPU copy after upload; cap `max_sheet` |
| Atlas repo size | n/a | a few MB binary per refresh | commit only on game patches; no LFS |
| Pick latency | n/a | ~600 ms worst case (modifier release + 500 ms clipboard wait) | worker thread; "Reading item..." status line |
| `app.rs` size | 9,860 lines | merge conflicts | glue in `app/picker_glue.rs` |

## Confidence Assessment

| Area | Confidence | Reason |
|------|------------|--------|
| Hotkey/capture integration | HIGH | direct read of hotkey.rs, chat.rs, app.rs, win.rs |
| Pending-rule integration | HIGH | direct read of rules.rs / structure.rs / run_apply; Defences group behaviour from CLAUDE.md |
| Child viewport behaviour | MEDIUM | egui feature exists; focus/DPI/Z-order interplay not tried; spike gate defined |
| Item text format | LOW | no official spec found (community parsers only); needs the author's samples |
| ff-art dat extraction | LOW | `poe_data_tools` table API not verifiable; spike gate defined |
| Packaging | HIGH | files read (`.iss`, `package.sh`, `release.yml`) |

## Sources

- Repo files cited inline (`src/overlay/*.rs`, `src/skin/*.rs`, `installer/*`, `tools/ff-art`,
  `assets/poe2/manifest.toml`, `.planning/PROJECT.md`, `CLAUDE.md`).
- poe_data_tools docs (module list only): https://docs.rs/poe_data_tools/4.0.1/poe_data_tools/
- Community item-text parsers and the PoE forum Ctrl+C example thread (format hints, not a spec):
  https://rust-digger.code-maven.com/crates/poe-item-parser,
  https://pathofexile.com/forum/view-thread/3361443
- Exiled Exchange 2 / Awakened PoE Trade (Ctrl+C-on-hover mechanism, already cited by chat.rs):
  https://snosme.github.io/awakened-poe-trade/quick-start
- dat schema (community table layouts): https://github.com/poe-tool-dev/dat-schema
