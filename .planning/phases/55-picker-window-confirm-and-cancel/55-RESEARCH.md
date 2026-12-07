# Phase 55: Picker Window, Confirm and Cancel - Research

**Researched:** 2026-12-06
**Domain:** Rust / egui 0.36 + eframe 0.36 (wgpu) desktop overlay, Win32 window management (windows-sys 0.61), existing in-repo rule model
**Confidence:** HIGH (everything below was read from the code on this branch; the Win32 / live-game behaviour is MEDIUM until the deferred human checks run)

## Summary

Phase 55 is almost entirely wiring. The pure model (Phase 52 `ferrisfilter::picker`), the capture (Phase 53 `poll_pick`), the icons (Phase 54 `ItemIcons` / `IconCache` / `paint_item_icon`) and the Win32 spike (Phase 51, verdict GO) all exist. The work is: (1) a flow object in the overlay that owns `Item` + `PickerState` + `PickSession`; (2) a host-agnostic view `fn(&mut Ui, ...)`; (3) an immediate-viewport host plus the Win32 placement / tool-style / raw show-hide wrappers promoted out of the spike; (4) gating the existing visibility, hotkey, popup, Revert / Reload / switch, Apply and Quit paths around the open session; (5) a read-only "locked" body for the picked row; (6) `--pick-item` screenshot flags; (7) deleting the spike; (8) a concise CLAUDE.md update and HUMAN-UAT.

Four findings change the shape of the plan and are NOT in CONTEXT / UI-SPEC (details in Pitfalls):

1. `PickSession::sync` REFUSES (returns `Err`, document untouched, old rule stays) whenever the new spec fails `gate()` (no conditions, bad name, Defences without Base). The chips can therefore show a state the RULES row does not have. Confirm MUST be disabled whenever `state.rule_spec() != *session.spec()`, and the inline reason shown is the sync error.
2. The root window hides itself when it loses focus (`visibility::advance`: `ShownFocused` + unfocused = `Hidden`). A click into the picker viewport unfocuses the root, so the overlay would hide while picking, and a hidden root drops the picker to about 8 fps (spike). The focus input to `visibility::advance` must be `real_focus || picker_focused || picker_open`, and the show / hide chord's foreground gate (`win::foreground_is_game_or_overlay`) must accept the picker's HWND.
3. The root window's skinned popups (File changed on disk, Unapplied changes) are drawn in the ROOT viewport; the picker is a separate topmost OS window, so it can cover them (on a 1366 px wide monitor the 520 pt picker overlaps the 660 pt dock). "Popup above the picker" is only achievable by raw-hiding the picker while a root popup is active and raw-showing it again after.
4. Confirm's refusal handling is already available without new validation code: `shell::bar_state(ShellTab::Rules, actions, ConfigBarInputs{..}, changed)` yields `apply.enabled` / `apply.tip` / `apply.overwrite`, and `run_apply` returns `false` with the reason in `apply_message`. Preflight = reuse that, evaluated for the RULES tab regardless of the current tab.

**Primary recommendation:** Add one `PickFlow` (state machine in `src/overlay/app/picker_glue.rs`, headless-testable on `OverlayApp`) and one `src/overlay/picker_view.rs` (pure `&mut Ui` view returning a `PickerOutput` of deferred actions); host it with `ctx.show_viewport_immediate` using the spike's exact, proven sequence; keep the picked row locked via a new `ListUi.locked` id; reuse `run_apply` unchanged for Confirm; test the whole flow headlessly with `OverlayApp` rigs and the item-text corpus; delete `spike_picker.rs` after absorbing the six Win32 helpers it needs.

## User Constraints (from CONTEXT.md)

### Locked Decisions

**Host**
- Per `51-SPIKE.md`: GO -> immediate viewport centred on the game (physical-pixel `SetWindowPos`), shown without activation, no taskbar entry, overlay revealed first; NO-GO -> a centred panel inside the docked window. The view is written against `&mut Ui` either way.
- Escape / Enter act only while the picker has focus. The window's close = Cancel.

**Layout**
- Header: the item icon (fallback icon when missing) at the left, then the item name in its rarity colour and the base below it.
- Body: one row per applicable entry, `Label   current stage`; left-click = one stage looser, right-click = one stage stricter (Phase 52 model). Rarity row = operator dropdown + rarity dropdown (default `==` + the item's rarity).
- Bottom: the style picker (all `styles.json` styles in file order, default `unchanged`), the editable name (`Picked: <base>`), a one-line plain-English summary of the rule, then Confirm and Cancel.
- Game skin throughout (`src/skin/`), no walls of text (standing explanations are tooltips).

**RULES list during a pick**
- The overlay shows the RULES tab scrolled to the top; the picked rule is the first row and is EXPANDED (author), every other rule collapsed. While the picker is open the rule's controls are read-only (the picker owns them), like the economy rows' disabled body.
- Cancel restores the previous tab, expansion and scroll position.

**Confirm / Cancel / interplay**
- Confirm closes the picker and runs the existing `run_apply` (all pending edits, all or none) + the in-game reload under the existing setting. Disabled with the reason (tooltip) for a rule with no conditions or when Apply would be refused (preflight on open and on each change). Its tooltip names other pending edits (`Also applies 3 other changes`). A refused Apply keeps the picker open with the reason; the File changed on disk popup sits above the picker.
- Cancel (button, Escape, close) deletes only the picked rule (whole `# ff:group` run); document byte-identical to before the pick; other pending edits untouched.
- Show / hide chord while picking hides both windows and keeps the pick; showing brings the picker back. Only Cancel / Escape / close drop it.
- A new pick while one is open replaces the pending rule in one step. Revert, Reload, a filter switch or deleting the row end the session (no delete). Tray Quit and the Unapplied changes popup count the pending rule.
- Phase 53's temporary status-line summary is replaced by the picker.

**Screenshot mode**
- `--picker <item-text-file>` (with the fixture icon pack via `FF_ITEM_ICONS` or the repo pack) renders the picker (and the RULES preview behind it); flags to set chip stages if cheap. Used for tests and README screenshots, and to show the fallback icon (an item whose base is not in the pack). (UI-SPEC overrides the flag name to `--pick-item`, because `--picker` is the colour-picker flag; the orchestrator confirmed `--pick-item`.)

**Addendum from Phase 51 (spike verdict GO)**
- Re-apply the tool-window (no taskbar / no Alt+Tab) extended style after EVERY show of the picker viewport; an egui `Visible(false)` / `Visible(true)` cycle drops `WS_EX_TOOLWINDOW` and sets `WS_EX_APPWINDOW`. Prefer never hiding / showing the picker through egui commands.
- Keep the root (docked) window shown while the picker is open: with the root hidden the picker repaints at ~8 fps (vs ~61). A pick that arrives while the overlay is hidden reveals the root first.
- Remove the debug `--spike-picker` flag (or absorb its useful Win32 wrappers) in this phase.

### Claude's Discretion
- Exact sizes, spacing, chip widget form (consistent with existing skin widgets), summary wording.

### Deferred Ideas (OUT OF SCOPE)
- None.

### Project Constraints (from CLAUDE.md and the orchestrator)
- `cargo test --locked` and `cargo fmt --check` green. Tests never touch real folders: `FERRISFILTER_HOME` / `FERRISFILTER_GAME_DIR` temp dirs whose paths contain `Temp` (`tests/isolation_guard.rs` enforces it on every spawn; lib tests never resolve the real folder, only `src/locations.rs` asks the OS). Build with `CARGO_TARGET_DIR=%TEMP%\ff-target-55`.
- Concise CLAUDE.md update only (overlay notes + `src/overlay` rows; do not touch README.md / CHANGELOG.md; agents add no changelog entries). Docs wrapped at 70 chars apply to README / CHANGELOG only.
- A bug introduced and fixed inside the milestone is never mentioned outside `.planning/` (no comments or commit messages on `main` about it).
- Live-game checks become deferred `55-HUMAN-UAT.md` items (numbered list, answerable per item). The author is not available: no questions, recommend and decide.
- Overlay UI is not texty (explanations are tooltips). No new Win32 `unsafe` without a `// SAFETY:` comment (house style in `win.rs`).

## Phase Requirements

<phase_requirements>

| ID | Description | Research Support |
|----|-------------|------------------|
| PWIN-01 | A pick reveals the overlay on RULES with the pending `Picked:` rule at the top and opens the picker | `poll_pick` Ok arm -> `parse_item` -> `PickerState::new` -> `PickSession::start`; set `tab = Rules`, `query.clear()`, `list.scroll_top`, `list.expanded = Some(session.id())`; reveal via existing `toggle_requested`; host section |
| PWIN-02 | Chip click advances / retreats and the pending rule updates at once; session ends on Revert / Reload / switch / row delete | `PickerState::advance/retreat` + `PickSession::sync` in the same frame; per-frame `is_live` check; sync-refusal pitfall |
| PWIN-03 | Confirm = normal Apply + in-game reload; disabled with reason; refused Apply keeps picker open | `run_apply(ctx, false)` unchanged; preflight from `shell::bar_state`; `state.rule_spec() == session.spec()` check |
| PWIN-04 | Cancel (button, Escape, close) removes only the picked rule, byte-exact | `PickSession::cancel` (snapshot restore when untouched, else Delete); restore tab / expansion / scroll |
| PWIN-05 | New pick replaces the pending rule in one step; Unapplied popup / Quit count it | `PickSession::sync` with the new item's spec; the rule is in `WorkingFilter`, so `is_dirty()` / `rules_edited()` / `quit_dirty()` already count it |
| PWIN-06 | Screenshot mode renders the picker from injected item text | `--pick-item <file>` + docked-panel host (the screenshot captures the root viewport only) |

</phase_requirements>

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Item text -> `Item`, chips, `RuleSpec` | Pure model (`src/picker/`) | - | Already built and tested; UI-free by design |
| Pending-rule insert / rewrite / cancel | Rule model (`WorkingFilter` via `PickSession`) | - | The rule is an ordinary block in the working document, so dirty / quit / revert already see it |
| Flow state (item, chips, session, restore data, inline error) | Overlay app (`OverlayApp`, `app/picker_glue.rs`) | - | Needs `working`, `list`, `tab`, `classes`, Apply; headless-testable |
| Picker drawing (header, chip rows, footer) | Skin / view (`src/overlay/picker_view.rs`, `&mut Ui`) | `src/skin/` widgets | Host-agnostic: viewport in the game, panel in screenshots / tests |
| Second OS window (placement, tool style, topmost, raw show/hide) | Win32 layer (`src/overlay/win.rs`) | `src/skin/window.rs` (`center_rect_px`) | All raw HWND work stays in `win.rs`, never mixed with egui visibility commands |
| Locked picked row in RULES | Rule list view (`rule_list.rs`) | `ListUi` | Same pattern as `economy_body` (disabled `Ui`) |
| Confirm / refusal | Existing `run_apply` + `shell::bar_state` | - | "Never write a second apply path for the picker" (PITFALLS 13) |
| Screenshot mode | `overlay/screenshot.rs` + `app.rs::new_screenshot` | - | Debug-only, compiled out of release |

## Standard Stack

### Core (no new dependencies)
| Library | Version | Purpose | Why Standard |
|---------|---------|---------|--------------|
| egui / eframe | 0.36 (registry: 0.36.1) | UI, `show_viewport_immediate`, `Popup::is_any_open` | Already the overlay stack; spike proved immediate viewports on this eframe [VERIFIED: Cargo.toml, ~/.cargo/registry egui-0.36.1 source, 51-SPIKE.md] |
| windows-sys | 0.61 | `SetWindowPos`, `ShowWindow`, `Get/SetWindowLongPtrW`, `GetForegroundWindow` | Already enabled with the needed features (`Win32_UI_WindowsAndMessaging`, `Win32_Graphics_Gdi`, `Win32_UI_HiDpi`) [VERIFIED: Cargo.toml, `win.rs` imports] |
| `ferrisfilter::picker` | in-repo | Parser, chips, spec, session | Phase 52 |
| `ferrisfilter::item_icons` + `skin::item_icon` | in-repo | `ItemIcons`, `IconCache`, `paint_item_icon` | Phase 54 |

### Alternatives Considered
| Instead of | Could Use | Tradeoff |
|------------|-----------|----------|
| Immediate viewport | Docked-panel host | Spike verdict is GO, so the viewport is the product host; the panel host is kept only for screenshot mode and tests (and as a NO-GO escape hatch because the view is `&mut Ui`) |
| New picker module tree | Everything in `app.rs` (10.7k lines) | No: `app/picker_glue.rs` already exists for exactly this; put logic there and the view in its own file |

**Installation:** none. No package is added or changed in this phase.

## Package Legitimacy Audit

No external packages are installed or upgraded in this phase (everything above is already in `Cargo.toml` / `Cargo.lock`). slopcheck not applicable. **Packages removed: none. Flagged: none.**

## Architecture Patterns

### System Architecture Diagram

```
 Ctrl+Shift+F (game in front)
        |
        v
 on_pick_pressed --can_start_pick()--> PickJob worker (Ctrl+C, clipboard)    [Phase 53]
        |                                         |
        |                                         v  Ok(text)
        |                     poll_pick: parse_item(text, ChainDictionary[IconDictionary, Seed])
        |                          | Err(ParseError) -> status line warning (reason), picker (if open) stays
        |                          v Ok(Item)
        |        PickerState::new(&item,&Ctx{classes}) -> spec
        |                          |
        |   no flow open --------- PickSession::start(&mut working, &spec)   (Err -> status, nothing changed)
        |   flow open   ---------- session.sync(&mut working, &spec)        (the "one step" replace)
        |                          |
        |       tab=Rules, query.clear, list.scroll_top, list.expanded=session.id, list.locked=session.id
        |       reveal root (toggle_requested if Hidden)
        v                          v
 ui() frame (root viewport) ------------------------------------------------------------
   top of frame:  liveness check  session.is_live(working)?  no -> close flow silently
   visibility::advance(focused = real_focus || picker_open)   (root never hides on focus loss while open)
   RULES tab: show_list -> picked row expanded + LOCKED (disabled body, no check/drag/delete)
   bottom bar status + bar_state(Rules) ---> preflight { enabled, reason }
   picker host:  ctx.show_viewport_immediate("Pick item", builder, |ui,_| picker_view(ui,&mut view) -> PickerOutput)
        |   (first frame: find HWND by title, prepare_tool_topmost + centre, remember HWND)
        v
   PickerOutput { chip clicks, rarity op/value, style, name, Confirm, Cancel(esc/close/button) }  [deferred actions]
        |
        +--> state.advance/retreat/set_*  -> spec = state.rule_spec()
        |       session.sync(spec): Ok -> row re-expanded by session.id(); Err(reason) -> keep rule, show reason, Confirm off
        +--> Confirm: run_apply(ctx,false)
        |       true  -> close flow (session ended by the Apply epoch change; no "Pick ended")
        |       false -> flow stays; inline "Not applied: <apply_message>"; changed-on-disk popup opens in root
        +--> Cancel: session.cancel(&mut working); restore tab / expanded / scroll; close flow
   popups (root): while any is active -> raw SW_HIDE the picker window; SW_SHOWNOACTIVATE + tool style after
```

### Recommended Project Structure
```
src/overlay/
├── app/picker_glue.rs      # + PickFlow, open/replace/cancel/confirm, per-frame liveness, host driver, tests
├── picker_view.rs  (new)   # pure view: fn picker_view(ui, &PickerViewIn, &mut PickerViewState) -> PickerOutput
├── win.rs                  # + picker window wrappers (promoted from spike), stubs for non-Windows
├── rule_list.rs            # + ListUi.locked, locked expanded body, scroll restore one-shot
├── screenshot.rs           # + --pick-item / --pick-stage / --pick-style / --pick-name / --pick-error
├── spike_picker.rs         # DELETE (and mod.rs lines for `mod spike_picker` + the `--spike-picker` dispatch)
src/picker/icon_dictionary.rs (new, or in src/item_icons) # BaseDictionary adapter over Arc<ItemIcons>
src/skin/palette.rs         # + pal::RARITY_* (UI-SPEC colours)
```

### Pattern 1: The flow object (all rules in one place)
**What:** `PickFlow { item: Item, state: PickerState, session: PickSession, restore: Restore { tab, expanded, scroll_y }, last_sync_error: Option<String>, confirm_error: Option<(String, StatusKind)>, others_at_start: bool, host: HostState }`, stored as `Option<PickFlow>` in `PickState` (`self.pick`). Everything the UI-SPEC says about open / replace / cancel / confirm / end is a method on it taking `&mut WorkingFilter` so it is unit-testable with `WorkingFilter::from_text` and the corpus, no egui.
**Rules that must hold (each with a test):**
- open: `PickSession::start` Err -> no flow, status warning with the error text, document byte-identical.
- replace: new item -> new `PickerState` -> `session.sync(wf, &spec)`; on `Err` keep the old flow and show the error as a status (old item stays). Chips reset to defaults (new `PickerState`), style / name reset (UI-SPEC "chips reset to their defaults").
- every chip / dropdown / name / style change: recompute `spec = state.rule_spec()`, call `sync`; `Rewritten` -> `list.expanded = Some(session.id())` and `list.locked = Some(session.id())` (ids change on every rewrite; also `list.pending_scroll`/scroll top is not needed because the row is first), `Unchanged` -> nothing; `Err(e)` -> `last_sync_error = Some(e)`.
- `confirmable` = `last_sync_error.is_none() && state.rule_spec() == *session.spec() && spec.confirmable().is_ok() && preflight.is_ok()`.
- liveness: top of each frame `if !session.is_live(working) -> end()`; `end()` never deletes. Message: `list_status = Some("Pick ended")` (Info) unless the end was caused by a successful `run_apply` (then keep the Apply outcome; set a `confirmed`/`applied` flag in `run_apply` success so a bottom-bar Apply made while the picker is open also closes it silently).
- cancel: `session.cancel(wf)`: `Deleted` -> restore `tab`, `list.expanded` (only if `wf.row(id)` still exists), scroll; `Ended` -> just close; `Refused(reason)` -> keep flow open, show reason (rule still there).
**Source:** `src/picker/session.rs` (read in full), `src/overlay/rules.rs` snapshot / epoch API.

### Pattern 2: View returns deferred actions (house rule)
`picker_view(ui, &PickerViewIn, &mut PickerViewState) -> PickerOutput`. `PickerViewIn` borrows: `&Item`, `&PickerState`, style names (`working.style_names()`), `spec.summary()`, confirm state `{enabled, reason, other_pending}`, inline error `Option<(String, StatusKind)>`, `&ItemIcons`, `&mut IconCache`, `&Skin`. `PickerOutput { advance: Option<EntryId>, retreat: Option<EntryId>, rarity_op: Option<Option<RarityOp>>, rarity_value: Option<ItemRarity>, style: Option<String>, name: Option<String>, confirm: bool, cancel: bool }`. The app applies them after the view returns (same "collect, then apply once" rule `ui()` already follows). View-local state (name draft, dropdown selected indices, scroll) lives in `PickerViewState`. Mirrors `shell::EconomyClicks` / `ConfigAction`.

### Pattern 3: Host = spike's proven sequence, nothing cleverer
```rust
// Source: src/overlay/spike_picker.rs (Phase 51, verdict GO) + egui-0.36.1 show_viewport_immediate
let builder = egui::ViewportBuilder::default()
    .with_title("Pick item")            // must NOT contain "path of exile" (game-title matcher)
    .with_always_on_top().with_decorations(false).with_resizable(false)
    .with_taskbar(false).with_active(false)
    .with_inner_size([520.0, 560.0]);
let out = ctx.show_viewport_immediate(PICKER_ID, builder, |ui, _class| {
    focused = ui.ctx().input(|i| i.viewport().focused).unwrap_or(false);
    close = ui.ctx().input(|i| i.viewport().close_requested());
    picker_view(ui, &view_in, &mut view_state)
});
// Next frame(s): win::find_own_window_by_title("Pick item") -> cache ChildWindow;
// first time (every NEW hwnd): win::prepare_tool_topmost(&h, center_rect_px(work, scale, vec2(520,560)))
```
- To close the viewport: simply stop calling `show_viewport_immediate` (egui destroys a viewport not shown in a pass). A NEW HWND on the next pick means re-find, re-style, re-place. Never use `ViewportCommand::Visible/Close` for hide/show (51 addendum).
- Keep calling `show_viewport_immediate` every frame while the flow is open, even while the window is raw-hidden (chord hide, popup hide), or egui will destroy it and lose the HWND / text-field focus.
- Placement: `win::target_monitor()` (game monitor, else primary) -> `monitor_work_area_px` -> `monitor_scale` -> `skin::window::center_rect_px(work, scale, vec2(520.0, 560.0))` (already clamps to the work area, negative origins, odd pixels). On a short monitor the 560 pt height clamps and the body scrolls (UI-SPEC overflow rule).
- Re-place on every re-show (chord reveal): the game may have moved monitors. `prepare_tool_topmost` already does hide, restyle, `SetWindowPos` twice, `SW_SHOWNOACTIVATE`.
- Screenshot / test host: `egui::Area::new(id).order(Foreground).fixed_pos(centre)` in the root, same `picker_view`, size `min(520, win_w) x min(560, win_h)`.

### Pattern 4: Locked row (copy `economy_body`)
Add `pub locked: Option<BlockId>` to `ListUi` (`Clone`/`Default` derive already exist; check `clear_ids` must NOT clear it, or the Revert path will ghost it; the flow end clears it). In `draw_row`'s expanded branch, if `list.locked == Some(row.id)` run the body inside `ui.scope(|ui| { ui.visuals_mut().disabled_alpha = ECONOMY_BODY_ALPHA; ui.disable(); ... })` against a scratch `ListUi` + sink and omit the `Section above / Duplicate / Delete` row (reuse the economy body fn shape; the picked body shows Name, Conditions, Style as the economy body does). Also suppress the row's enable check and drag handle for that row (check how `draw_row` builds them), or simpler and sufficient as a safety net: in `run_row_actions` drop every action whose target is `locked` (`rules::action_target` is private: make it `pub(crate)`). The two unit tests that read `expanded_body`'s source text (`rule_list.rs` ~lines 2985 and 3044) assert ordering inside that function: if you wrap rather than edit `expanded_body`, they stay green.
- "The rest of the list stays usable": expansion of OTHER rows is allowed by CONTEXT ("other rule collapsed" is the initial state only). If another row is expanded, `list.expanded` moves off the picked row; the picked row then collapses. Decision: acceptable; do not re-force it (the picked rule is first and its summary line still shows). Re-expand only on open, replace and each rewrite when the picked row WAS the expanded one (prevents a rewrite from silently moving expansion).

### Anti-Patterns to Avoid
- **Binding Cancel / Confirm to a row index or name:** use `session.id()` re-read after every sync (PITFALLS 10). Never cache a `BlockId` across frames in the view.
- **A second Apply path or a custom validator for Confirm:** call `run_apply`. Preflight reuses `bar_state`.
- **egui `ViewportCommand::Visible/Close/Focus` on the picker:** drops `WS_EX_TOOLWINDOW`, may activate and steal focus from the game.
- **Hiding the root while the picker is open:** 8 fps picker; suppress focus-loss concealment instead.
- **Reading the clipboard text twice or keeping it:** parse in `poll_pick`, drop the string (Phase 53 contract: not stored, not logged). Keep only `Item`.
- **Using `Picked:` name text to find the rule:** the name is editable and cosmetic.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Insert / rewrite / delete the pending rule, byte-exact Cancel, groups | Own diffing / row bookkeeping | `PickSession::{start, sync, cancel, is_live, id}` | Handles snapshots, groups, epochs, refused deletes (review iterations 1-3 already fixed the traps) |
| Confirm preflight | A new "would Apply be refused" validator | `shell::bar_state(ShellTab::Rules, footer_actions_combined(...), ConfigBarInputs{...}, changed)` -> `apply.enabled/tip/overwrite` | Exactly the bottom bar's decision; includes tier errors, grammar gate, damaged markers, load errors |
| Apply + in-game reload | A picker-specific write | `OverlayApp::run_apply(ctx, false)` | All-or-none, changed-on-disk guard, chord swap, reload decision, status |
| Monitor / DPI centring | Manual `ViewportCommand::OuterPosition` | `win::target_monitor` / `monitor_work_area_px` / `monitor_scale` + `skin::window::center_rect_px` | Mixed logical / physical coordinates is the dock's known bug class; `center_rect_px` has unit tests for 100-200 % and negative origins |
| Item icon + fallback | Own texture cache / placeholder art | `paint_item_icon(ui, rect, &ItemIcons, &mut IconCache, base, class)` | LRU of 64, remembers failures, never panics, fallback frame sized from class cells |
| Dropdowns, buttons, text field, scroll, frame, close | New widgets | `ff_dropdown`, `ff_button_ex`, `ff_text_field_ex`, `ff_scroll_area_viewport`, `ff_frame`, `ff_close`, `ff_keybind_button` look for chips | Skin consistency; `ff_button_ex` already honours a disabled `Ui` |
| Read-only editor body | New disabled variants | `ui.disable()` + `disabled_alpha` as in `economy_body` | Proven, tested no-click contract |
| Base-name -> class / defences | A second dictionary | Adapter over `ItemIcons` + `SeedDictionary::builtin()` in `ChainDictionary` (Phase 52 design) | One pack index |

**Key insight:** every hard problem here (rule bookkeeping, Apply guarding, DPI placement, icon caching, focus model) already has a tested owner. The risk is in the seams (focus, popups, sync refusal), not in the pieces.

## Exact API Surface (read from the code)

### Phase 52 `ferrisfilter::picker`
- `parse::parse_item(text: &str, dict: &dyn BaseDictionary) -> Result<Item, ParseError>`; `ParseError { kind: ParseErrorKind, reason: String }` (`reason` is the user-facing sentence: `Nothing was copied...`, `The copied text is too long...`, `...looks localised...`, `...not PoE2 item text.`, `...truncated...`).
- `trait BaseDictionary { fn lookup(&self, name: &str) -> Option<BaseInfo>; fn longest_base_in(..) default }`; `BaseInfo { name: String, class: Option<String>, defences: Option<DefenceBits> }` (owned strings); `ChainDictionary(pub Vec<Box<dyn BaseDictionary>>)` (boxed, so `'static`: the adapter must own an `Arc<ItemIcons>`); `SeedDictionary::builtin() -> Result<Self, String>` (embedded `prices-fallback.json`, `defences: None`); `EmptyDictionary`.
- `Item` (all `pub`): `item_class`, `filter_class`, `rarity: ItemRarity`, `name`, `base_line`, `base_type`, `base_recovery`, `item_level`, `quality`, `rune_sockets`, `stack_size`, `unidentified`, `unidentified_tier`, `waystone_tier`, `corrupted`, `gem_level`, `defences`, `defences_source`, `unrecognised_lines`; `Item::display_base() -> Option<&str>` (base_type, else filter_class). `ItemRarity::{FILTER_RARITIES: [ItemRarity;4], filter_word(), label()}`.
- `entries::{Ctx { classes: &ClassCatalog }, ENTRIES, EntryId {Base, ItemLevel, Quality, Sockets, StackSize, UnidentifiedTier, WaystoneTier, Corrupted, Defences}, Stage {Lines{label,lines}, Defences{label,mask}, Off}, Stage::{is_off, label}}`. `Ctx` needs a `&ClassCatalog`; the app holds `classes: Result<ClassCatalog, String>`: on `Err` refuse the pick with a status (`Class list unavailable`), do not invent an empty catalog.
- `state::{PickerState::new(&Item,&Ctx), chips()->&[Chip{id,label,stages,at}], chip(id), advance(id)->bool, retreat(id)->bool, rarity_available(), rarity_op()->Option<RarityOp>, rarity_value()->Option<ItemRarity>, set_rarity_op(Option<RarityOp>), set_rarity_value(ItemRarity)->bool, rarity_line(), name(), set_name(&str), style(), set_style(&str), rule_spec()->RuleSpec}`; `Chip::stage()`; `RarityOp::{Eq,Ge,Le}`, `RARITY_OPS`, `symbol()`. There is no `set_stage(n)`: the screenshot `--pick-stage ENTRY=n` is `n` repeated `advance` calls.
- `spec::{RuleSpec{name,condition_lines,defence_mask,style}, confirmable()->Result<(),String>, summary()->String, DEFAULT_STYLE="unchanged", NO_CONDITIONS_REASON}`.
- `session::{PickSession::start(&mut WorkingFilter,&RuleSpec)->Result<PickSession,String>, sync(&mut wf,&spec)->Result<SyncOutcome{Unchanged,Rewritten},String>, cancel(&mut wf)->CancelOutcome{Deleted,Ended,Refused(String)}, is_live(&wf)->bool, id()->BlockId, spec()->&RuleSpec, gate(&RuleSpec)->Result<(),String>, SESSION_ENDED_REASON, BAD_NAME_REASON, DEFENCES_NEED_CLASS_REASON}`. `sync` is a no-op (`Unchanged`) when the spec equals the last written one. `gate()` (pub) can be called from the view-model to preview a refusal without touching the document.

### Phase 53 capture (`src/overlay/app/picker_glue.rs`)
- `OverlayApp::on_pick_pressed(&mut self, ctx)`, `can_start_pick() -> PickGate{Go,Busy,NoFilter}` (flags: `filter_loaded, pick_running, reload_running, capturing, rule_drag, style_drag, folder_dialog, popup`), `poll_pick(&mut self, ctx)` (the Ok arm today: `outcome_message(&r)` -> `copied_summary(text)` into `apply_message`; replace). `outcome_message` returns `(text, kind, reveal)`; keep it for the Err arms, change only Ok. `press_decision(gate, game_in_front, overlay_in_front, chord)`.
- `PickState { job: chat::PickJob, notice }` is where the flow field goes; `chat::PickFailure::{KeysHeld, NothingCopied, NotAnItem, NotInFront, Failed(String)}`.
- With a flow open, `can_start_pick` must still return `Go` (new pick replaces). `popup: shell::active_popup(...)` already makes it `Busy` while a root popup is up: good. Also treat "picker focused" as overlay-in-front for `press_decision` (otherwise a pick pressed while the picker has focus reads `Path of Exile 2 isn't in front`).

### Phase 54 icons
- `ItemIcons::from_env()` (lazy, does no I/O at construction; `Send + Sync`), `from_dirs(Vec<PathBuf>)`, `lookup(&str)->Option<item_icons::BaseInfo<'_>{name,id,icon,class:Option<&str>,cells,defences:u8}>` (FUZZY: exact, then ` (Level N)` stripped, then `<name> (Tier 1)`), `base_names()`, `contains_base`, `class_default_cells`, `rgba`, `take_warning`, `source`. `format::{DEF_ARMOUR=1, DEF_EVASION=2, DEF_ENERGY_SHIELD=4}`.
- `skin::item_icon::{IconCache::new(), paint_item_icon(ui:&Ui, rect, &ItemIcons, &mut IconCache, base:&str, class:Option<&str>)->bool, paint_item_fallback(painter, rect, cells), item_icon_size, fallback_cells, FALLBACK_CELLS=(2,2), ICON_CACHE_CAP=64}`.
- Adapter to write (new, ~30 lines + tests): `struct IconDictionary(Arc<ItemIcons>)`; `lookup(name)` -> `icons.lookup(name).map(|i| BaseInfo { name: name.to_string() /* the QUERIED name, not i.name */, class: i.class.map(str::to_string), defences: bits(i.defences) })` where `bits` maps `DEF_ARMOUR/EVASION/ENERGY_SHIELD` to `DefenceBits`, and `0 -> None`. Returning the queried name matters because `lookup` is fuzzy (`Waystone` finds `Waystone (Tier 1)`; the parser wants the filter BaseType it asked for). Chain order `[IconDictionary, SeedDictionary::builtin()]` (CONTEXT / Phase 52 design). Add a test over the REAL committed pack (`assets/poe2/items`, like `tests/item_icons_pack.rs`): `Soldier Cuirass` gives a class that `group_of(classes, class)` accepts (the pack's class naming vs the filter class naming is unverified: A1).
- App holds ONE `icons: Arc<ItemIcons>` and ONE `icon_cache: IconCache` (never per frame). `OverlayApp::build` constructs `ItemIcons::from_env()`; tests overwrite the field with `from_dirs(tests/fixtures/item-icons)` or `from_dirs(vec![])`.
- Icon call: `paint_item_icon(ui, rect64, &icons, &mut cache, item.display_base().unwrap_or(""), item.filter_class.as_deref())`.

### Rule model / list (`src/overlay/rules.rs`, `rule_list.rs`, `app.rs`)
- `WorkingFilter`: `row(id)`, `rows()`, `epoch()`, `generation()`, `is_dirty()`, `rules_edited()`, `text()`, `style_names()`, `apply_action(RowAction)`, `revert_rules()`, `snapshot()/restore_snapshot()/rollback_snapshot()` (crate-only). `Revert` = `revert_rules()` (new epoch), `Reload`/switch = `reset_filter_state()` (new `working`), Apply success = `on_applied()` (new epoch): `is_live` is false after each.
- `ListUi` (pub fields): `expanded: Option<BlockId>`, `pending_scroll`, `scroll_top: bool`, `focus_name`, `drag`, `confirm_delete`, ... `show_list` returns `ListFrame { actions, toggled, scroll_y }`; `ff_scroll_area_viewport(ui, skin, id, offset: Option<f32>, ..)` takes a one-shot offset. No field remembers the scroll offset across frames: to restore it on Cancel, record `frame.scroll_y` from `rules_content` each frame (new `ListUi.scroll_y` or a field in `Restore`) and add a one-shot `scroll_to: Option<f32>` next to `scroll_top`.
- How `+ Add rule` sets view state (`apply_row_actions_folding`): `query.clear()`, `list.expanded = Some(focus)`, `list.pending_scroll = Some(focus)`, `list.focus_name`, status `RULE_ADDED_MESSAGE`. The picker does NOT go through that path (it calls `PickSession::start` directly), so set the view state itself: `query.clear()`, `list.scroll_top = true`, `list.expanded = Some(id)`, no `focus_name`, no `RULE_ADDED_MESSAGE`, and call `clear_events_on_edit()` (the Add path does this via `run_row_actions`). The per-frame `combined_dirty -> apply_state = Unapplied` already handles the indicator; verify by test that Cancel with nothing else pending leaves `working.is_dirty() == false` (restore path) and the indicator back (set `apply_state` via `apply::state_after_revert(applied_this_session, other_dirty)` as `revert()` does).
- `run_apply(&mut self, ctx, overwrite) -> bool`: `false` on refusal with `self.apply_message = Some((msg, Error))` and, for changed-on-disk, `self.changed_on_disk` + `self.changed_popup = true`. On success it rekeys the list (`rekey_after_apply`) and sets `applied_this_session`. Confirm = call it from the deferred-action section of `ui()`, after the picker closure returned (it needs `&mut self`).
- `ui()` order that matters: hotkey drain -> tray -> `visibility::advance(... focused ...)` -> `poll_pick` -> `shot_step` -> per-frame model sync -> shell + tab body (`rules_content`) -> `bar_state` / `status` / `bottom_bar` -> deferred actions -> popups (`shell::active_popup(self.popup_flags(...))`, `ff_modal`) -> quit. Place `show_picker_host` after `bar_state` is computed (needs the preflight) and before the popup block, and compute `popup_active` first so the host can raw-hide.
- Preflight inputs already local in `ui()`: `actions` (`footer_actions_combined`), `config_footer`, `blocking`, `state`, `changed`. Build a second `shell::bar_state(ShellTab::Rules, actions, ConfigBarInputs{ tier_errors, load_error, rules_blocking, damaged, config_invalid, ..}, changed)` for the picker even if the visible tab is Config (the user can switch tabs while the picker is open; the real bar then shows the config Apply decision, but Confirm runs `run_apply` which applies everything either way). Confirm disabled when `!slot.enabled || slot.overwrite`; reason = `slot.tip.unwrap_or(APPLY_NOTHING_TIP)`... NB `APPLY_NOTHING_TIP` ("nothing to apply") cannot appear because the picked rule makes `rules_dirty` true.
- Popups: `shell::active_popup(flags)`; `dispatch_popup`; `PopupFlags.discard_rules` (Revert), `.switch`, `.quit`, `.changed`. Revert click with a pick open opens `Discard rule changes?` (the picked rule is a rule edit, so Revert is live) and its Discard ends the session via epoch; fine, no special-casing beyond the per-frame liveness check.

### Win32 (`src/overlay/win.rs`, `src/skin/window.rs`)
Keep (promote from spike, rename away from "spike/child"): `find_own_window_by_title` (+ `ChildWindow`), `prepare_tool_topmost(&ChildWindow, DockPx) -> bool`, `window_ex_style`, `window_rect_px`, `window_is_visible`, `foreground_is(&ChildWindow)`, and `EX_*` constants with the compile-time guard. Add: `hide_window(&ChildWindow)` (`ShowWindow(SW_HIDE)`), `show_noactivate(&ChildWindow, DockPx)` (= `prepare_tool_topmost`, which already hides, restyles, positions twice and `SW_SHOWNOACTIVATE`), and extend `foreground_is_game_or_overlay(overlay, picker: Option<&ChildWindow>)`. Remove (spike-only, no remaining caller): `foreground_raw`, `window_dpi` (unless used by a test), `overlay_is_visible` (only the spike's root-shown check; keep if a debug assertion uses it). Every Windows fn has a non-Windows stub in the `#[cfg(not(windows))]` block (lines ~905-1085): mirror each addition. `center_rect_px` in `src/skin/window.rs` stays (doc comment "the picker spike, Phase 51" -> "the picker").
Spike removal checklist: delete `src/overlay/spike_picker.rs`; in `src/overlay/mod.rs` delete `pub(crate) mod spike_picker;` (line 37) and the `#[cfg(debug_assertions)]` `--spike-picker` block (lines ~73-80); grep for stragglers (`rg -i spike src tests`; only `.claude/worktrees/**` and `.planning/**` mention it, both are not part of the build). `51-SPIKE.md` keeps its historical `--spike-picker` run line (planning doc; do not rewrite history, add one line "removed in Phase 55").

### Screenshot mode (`src/overlay/screenshot.rs`, `app.rs::new_screenshot`, `shot_step`)
- Debug-only (`#[cfg(debug_assertions)]`), `parse()` returns `ShotArgs` with a flag-per-field pattern (`value("--flag")?` closure, validation, `Err(String)`); `guard_env()` requires `FERRISFILTER_HOME` and `FERRISFILTER_GAME_DIR` under a Temp-like folder; `stage_filter` stages `--filter`; `run_screenshot` -> `OverlayApp::new_screenshot(skin, shot)`; `shot_step` requests `ViewportCommand::Screenshot` after >= 20 frames once docked and saves the PNG of the ROOT viewport only. A second OS window is not captured, so the screenshot host MUST be the in-root panel (UI-SPEC agrees).
- Add to `ShotArgs`: `pick_item: Option<PathBuf>`, `pick_stage: Vec<(EntryId, usize)>` (repeatable `--pick-stage base=2`; entry names = lower-cased `EntryId` variants; unknown name = `Err`), `pick_style`, `pick_name`, `pick_error: Option<String>`. Read the file with `std::fs::read_to_string` (CRLF ok, size-capped by `MAX_INPUT_BYTES` inside `parse_item`; print an error and exit 0 like the other flags on failure).
- In `new_screenshot`: build the dictionary chain, parse, build state, apply the stage flags (`advance` n times), `PickSession::start` on the staged filter's `working`, set `tab = Rules`, `list.expanded`, `list.locked`, store the flow with `host = Panel`. `--pick-error` sets `confirm_error` so the inline line renders. Refusals print to stderr and fall back to a normal RULES screenshot.
- Fixture icon pack: `FF_ITEM_ICONS` env (`locations::item_icon_dirs`), else exe dir, else (debug) `assets/poe2/items`. For the README / fallback-icon shot use a base absent from the real pack.

### Item-text corpus samples to use (`tests/fixtures/item-text/`)
| Need | File | Notes |
|------|------|-------|
| Rare armour with defences | `rare-body-armour-sockets.txt` ("Hate Pelt" / `Soldier Cuirass`, Armour 3075, 3 sockets, ilvl 80, quality 20) | `Soldier Cuirass` is in the real pack (checked) -> real icon; not in the 5-base fixture pack -> fallback icon unless `corpus_dictionary` / seed knows it (`tests/picker_common::corpus_dictionary()` adds it for tests) |
| Rare with defences, other types | `unidentified-rare-boots.txt`, `normal-helmet-superior.txt`, `normal-shield.txt` | Defences chip variety |
| Currency stack | `currency-divine-orb.txt` ("Divine Orb", Stack Size 1/10) | `Divine Orb` in real pack; fixture pack has `Test Orb` only |
| Waystone | `waystone-rare-t14.txt`, `waystone-rare-t16-corrupted.txt` | base `Waystone`; icon lookup falls through to `Waystone (Tier 1)` (present in both packs) |
| Unidentified | `unidentified-magic-ring-tier4.txt`, `unidentified-rare-wand.txt`, `unidentified-rare-boots.txt` | Unidentified-tier chip |
| Base NOT in the pack (fallback icon) | `relic.txt` ("Ancient Relic", class `Relics`, deliberately absent from `corpus_dictionary`, not in the real pack: checked `Relic` / `Waystone` absent, `Soldier Cuirass`, `Divine Orb`, `Iron Rune`, `Soul Core of Tacati`, `Sapphire Ring` present) | Also works for the "no usable pack" case with `FF_ITEM_ICONS=<empty dir>` |
| No Rarity pickers | `quest-item.txt` (`Quest Items`) | `rarity_available() == false` row absent |
| Gems / sockets / runes | `uncut-skill-gem-l19.txt`, `rune-iron.txt`, `soul-core.txt` (`Socketables`, Currency rarity: Rarity row available? `filter_word()` is None for Currency / Gem so no Rarity row) | Verify header layout for no-rarity |
| Refusals | `negative-*.txt` | status-line path, no picker |

## Common Pitfalls

### Pitfall 1: `sync` refusal desynchronises chips and the RULES row
**What goes wrong:** User sets every chip Off (or Defences with Base off after a name edit with control chars): `PickSession::sync` returns `Err` and leaves the old rule. The chip state now differs from the document; Confirm would apply the OLD conditions.
**Why:** `sync` runs `gate(spec)` first and rolls back on any refusal (by design, 52-REVIEW).
**How to avoid:** `confirmable` includes `state.rule_spec() == *session.spec()`; keep `last_sync_error` and show it as the reason on the disabled Confirm (UI-SPEC copy `NO_CONDITIONS_REASON`). Test: all chips off -> Confirm disabled, document unchanged; one chip back on -> synced, Confirm enabled.
**Warning signs:** Confirm enabled while the summary line reads `Matches every item`.

### Pitfall 2: Root hides itself when the picker takes focus (and the chord stops working)
**What goes wrong:** `visibility::advance` hides on focused -> unfocused. Clicking the picker (needed for the name field) makes the ROOT unfocused: overlay hides, picker drops to ~8 fps; the show / hide chord is ignored because `foreground_is_game_or_overlay` does not know the picker HWND.
**How to avoid:** feed `advance` with `real_focus || picker_focused || flow_open` (while open, the root never concealed by focus loss; only the chord, the header close, Cancel and quit end visibility). Pass the cached picker `ChildWindow` into `foreground_is_game_or_overlay`. `picker_focused` is read inside the viewport closure (`ui.ctx().input(|i| i.viewport().focused)`), stored in the flow, used next frame.
**Decision (documented, flagged for UAT):** the root header close (X) while a pick is open behaves like the chord (hides both, keeps the pick), per CONTEXT; PITFALLS 12 suggested Cancel, CONTEXT governs.

### Pitfall 3: Root popups hidden behind the topmost picker
**What goes wrong:** Refused Apply -> `changed_popup` opens in the root; the picker (clicked last, topmost) covers it on small monitors.
**How to avoid:** `popup_active = shell::active_popup(self.popup_flags(quit_requested)).is_some()`; when it flips true call `win::hide_window(picker)` (raw), when it flips false `win::show_noactivate` (re-places and re-applies the tool style). Keep calling `show_viewport_immediate` meanwhile. Popup choices: Reload / Overwrite / Discard end the session through the liveness check; Keep editing returns to the picker.

### Pitfall 4: Tool style lost on every show
**What goes wrong:** `WS_EX_TOOLWINDOW` dropped / `WS_EX_APPWINDOW` set by winit after a visibility cycle: taskbar button and Alt+Tab entry appear.
**How to avoid:** all show paths go through one function that re-applies the style (`prepare_tool_topmost`); never `ViewportCommand::Visible`. A unit test can only cover the pure parts (state machine of when to call show / hide); the style itself is a HUMAN-UAT item.

### Pitfall 5: Keys reach the wrong window
**What goes wrong:** Escape / Enter handled from the root's input, or the picker unfocused so keys reach the game (Escape opens the game menu).
**How to avoid:** read keys only inside the picker closure (`ui.ctx().input` there is the picker viewport's input) and only when `viewport().focused == Some(true)`. Escape: Cancel only if no dropdown popup is open (`egui::Popup::is_any_open(ctx)` is a context-wide check in 0.36.1; evaluate it BEFORE drawing the dropdowns this frame) [CITED: egui-0.36.1 src/containers/popup.rs `is_any_open`]. Enter: Confirm only when `confirmable` and the Name field neither has focus nor lost it this frame. [ASSUMED] egui's `TextEdit` surrenders focus on Escape; if so a first Escape in the Name field may only blur it; either behaviour is acceptable, record in UAT.
**Also:** Enter from a physically held modifier fails the in-game reload's modifier check (PITFALLS 13): the existing reload path reports it; nothing to add.

### Pitfall 6: New HWND, stale cached handle
**What goes wrong:** After close and a later pick a new HWND exists; a cached `ChildWindow` points at a dead handle.
**How to avoid:** clear the cached handle when the flow ends; `find_own_window_by_title` again on open; guard each Win32 call path with `IsWindow` semantics (the wrappers already treat failures as `false`). Title is unique ("Pick item"); do not include "path of exile".

### Pitfall 7: Id churn after every sync
**What goes wrong:** the expanded / locked state points at the old id; the rule renders collapsed or editable.
**How to avoid:** after each `Rewritten`, set `list.expanded = Some(session.id())` and `list.locked = Some(session.id())`. Do both in the same method that calls `sync` (single choke point), never in the view.

### Pitfall 8: "Pick ended" misfires after Confirm
**What goes wrong:** successful `run_apply` bumps the epoch; the liveness check reports the session lost and overwrites the Apply outcome with `Pick ended`.
**How to avoid:** `run_apply` success calls `self.pick.note_applied()` (or Confirm sets `confirming` before calling and the liveness check ignores one epoch change); in both Confirm and a bottom-bar Apply the flow closes silently and the Apply outcome stays on the status line. Test both.

### Pitfall 9: Cancel must restore, not "Delete + approximate"
**What goes wrong:** `+ Add rule` style separators or ids differ after a plain Delete; indicator stays "Unapplied".
**How to avoid:** call `session.cancel` and nothing else to remove the rule (it restores the snapshot when only the session touched the document). After `Deleted`, recompute `apply_state` like `revert()` does. Test: open, change chips twice, cancel, `working.text()` == pre-pick bytes and `!working.is_dirty()`; with another pending rule edit made BEFORE the pick the text equals the pre-pick bytes (that edit survives); with another edit made DURING the pick the edit survives (Delete path).

### Pitfall 10: Drag, popup, capture at pick time
`can_start_pick` already gates these; additionally call `list.cancel_drag(ctx)`-style cleanup is unnecessary because a drag makes the gate `Busy` (no pick). When the pick lands later (worker result) while a popup is open: the result arrives via `poll_pick` regardless of the gate (the gate is checked at press time). Decide: if `popup_flags` active at landing, still open the picker (the picker is hidden while a popup is active, see Pitfall 3). Test: result lands with `discard_rules` armed.

### Pitfall 11: DPI / first-frame flash
First frame of an immediate viewport appears at the builder default before `prepare_tool_topmost` repositions it (51-HUMAN-UAT 5). Mitigation within the spike-proven recipe: none required; keep `with_active(false)`. Do NOT switch to `with_visible(false)` + raw show without a live check (egui may not render a hidden viewport; [ASSUMED]). Deferred to HUMAN-UAT.

### Pitfall 12: Group runs and Simple Defences
`PickSession` already owns `# ff:group` rows; the locked row for a grouped pick is ONE `RuleRow` (group_size n). Nothing to special-case in the view; add one test with the Defences chip at a multi-block pick (e.g. `Full AR + Full ES`) to prove Cancel restores byte-exact.

## Code Examples

### Open (flow method, headless)
```rust
// Source: this research, using src/picker/session.rs and state.rs
fn open(&mut self, wf: &mut WorkingFilter, item: Item, ctx: &Ctx, list: &mut ListUi, tab: ShellTab) -> Result<(), String> {
    let state = PickerState::new(&item, ctx);
    let spec = state.rule_spec();
    let session = PickSession::start(wf, &spec)?;          // Err: nothing changed, byte for byte
    list.expanded = Some(session.id());
    list.locked = Some(session.id());
    list.scroll_top = true;
    // keep `restore` from BEFORE the mutation above
    self.flow = Some(PickFlow { item, state, session, /* restore, ... */ });
    Ok(())
}
```

### Change -> sync (the one choke point)
```rust
fn changed(&mut self, wf: &mut WorkingFilter, list: &mut ListUi) {
    let spec = self.state.rule_spec();
    match self.session.sync(wf, &spec) {
        Ok(SyncOutcome::Rewritten) => { list.expanded = Some(self.session.id()); list.locked = Some(self.session.id()); self.last_sync_error = None; }
        Ok(SyncOutcome::Unchanged) => self.last_sync_error = None,
        Err(e) => self.last_sync_error = Some(e),          // chips differ from the document: Confirm off
    }
}
```

### Dictionary adapter
```rust
// Source: src/picker/dictionary.rs trait + src/item_icons/mod.rs lookup + format::DEF_*
struct IconDictionary(Arc<ItemIcons>);
impl BaseDictionary for IconDictionary {
    fn lookup(&self, name: &str) -> Option<BaseInfo> {
        let i = self.0.lookup(name)?;
        let b = i.defences;
        Some(BaseInfo {
            name: name.to_string(),                    // the queried name; lookup() is fuzzy
            class: i.class.map(str::to_string),
            defences: (b != 0).then_some(DefenceBits {
                armour: b & format::DEF_ARMOUR != 0,
                evasion: b & format::DEF_EVASION != 0,
                energy_shield: b & format::DEF_ENERGY_SHIELD != 0,
            }),
        })
    }
}
```

### Preflight for Confirm
```rust
// Source: src/overlay/shell.rs bar_state, src/overlay/app.rs ui()
let rules_bar = shell::bar_state(ShellTab::Rules, actions, ConfigBarInputs { tier_errors, load_error, rules_blocking: blocking > 0, damaged: state == FilterState::Damaged, config_invalid: self.config_invalid(), ..Default::default() }, changed);
let preflight: Result<(), &'static str> = if rules_bar.apply.enabled && !rules_bar.apply.overwrite { Ok(()) } else { Err(rules_bar.apply.tip.unwrap_or("Apply is blocked")) };
```
(`ConfigBarInputs` has `Default` — used as `..ConfigBarInputs::default()` at app.rs 2591.)

### Tooltip "also applies" count
No rule-edit counter exists. Recommended: `N = config.scope_dirty_count(Styles) + scope_dirty_count(Tiers) + usize::from(economy_staged) + usize::from(source_pending) + usize::from(other_rules_edited)` where `other_rules_edited = started_with_rules_edited || wf.text() != session.last_text` (add a `PickSession::others_touched(&WorkingFilter) -> bool` accessor over the existing private `untouched`; `started_with_rules_edited = wf.rules_edited()` read BEFORE `start`). Show `Also applies N other change(s)` when `N > 0`. This keeps UI-SPEC's wording with a cheap, honest count (rule edits count as one).

## State of the Art

| Old Approach | Current Approach | When Changed | Impact |
|--------------|------------------|--------------|--------|
| egui `ViewportCommand::Visible` for show / hide | raw `ShowWindow` via `win.rs` | v0.4 overlay (winit latches activate flag) | picker must follow the same rule (spike confirmed tool style is lost otherwise) |
| `eframe::App::update(ctx, frame)` | `eframe::App::ui(&mut self, ui, frame)` (0.36) | eframe 0.34+ | viewport callbacks are `FnMut(&mut Ui, ViewportClass) -> T`; use `ui.ctx()` for context |

**Deprecated / outdated:** `CONTEXT.md` says the screenshot flag is `--picker`; UI-SPEC and the orchestrator say `--pick-item`. Use `--pick-item`. REQUIREMENTS CHIP-03's "Rarity ladder" wording is stale (Phase 52 made Rarity an operator + value picker).

## Runtime State Inventory

Not a rename / refactor / migration phase. Omitted. (The only persisted state touched is none: the picker writes no settings. `ff-settings.json` gains no key; collapse state of sections is read only.)

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | The pack's class strings (`item_icons::BaseInfo.class`) equal the filter `Class` names that `ClassCatalog` / `group_of` expect (e.g. `Body Armours`) | Dictionary adapter | Chips for Base / Class may degrade for pack-only bases; mitigated by the real-pack test recommended above |
| A2 | egui `TextEdit` gives up focus on Escape, so Escape in the Name field blurs first | Pitfall 5 | Escape in Name may Cancel immediately (acceptable) |
| A3 | egui does not render a viewport created `with_visible(false)` until shown | Pitfall 11 | Only matters if someone "optimises" the first frame; we keep the spike recipe |
| A4 | A topmost non-activated picker, once clicked, sits above a root popup that opens later (z-order among topmost windows follows last activation) | Pitfall 3 | If wrong, popups would be visible anyway; the raw hide is then merely redundant |
| A5 | Root header-close while a pick is open should hide both and keep the pick (CONTEXT chord rule), not Cancel (PITFALLS 12) | Pitfall 2 | Author may prefer Cancel; one UAT line |
| A6 | `Egui::Popup::is_any_open` also sees popups of the root viewport (shared memory), which can only make Escape more conservative | Pitfall 5 | An unrelated open root dropdown could suppress one Cancel Escape |
| A7 | Moving the picker view's `Escape` handling inside the viewport closure sees only that viewport's events | Pitfall 5 | Documented egui per-viewport input; if wrong, Escape in the root would also cancel |

## Open Questions

1. **Tooltip count wording vs available data.** What we know: no rule-edit counter. Recommendation: the count recipe above; fall back to the bool wording `Also applies other pending changes` if the planner prefers fewer touches to `PickSession`.
2. **Where does the picked row's `Picked:` header render when the document starts with a user banner?** `+ Add rule` inserts above everything, including a leading banner; the picked rule is therefore above all sections. No action; mention in UAT.
3. **Does a bottom-bar Apply (not Confirm) while the picker is open close the picker?** Recommend yes, silently (the session is gone after the epoch change); document in CLAUDE.md notes.
4. **Tab switching while a pick is open.** Tabs stay clickable (CONTEXT does not lock them). Recommend no tab lock; the picker stays open and Cancel restores the tab recorded at open. If the user is on another tab when Confirm runs, `run_apply` applies everything regardless.

## Environment Availability

| Dependency | Required By | Available | Version | Fallback |
|------------|------------|-----------|---------|----------|
| Rust nightly + cargo (rustfmt, clippy) | build / tests | assumed present (previous phases built on this machine, `rust-toolchain.toml`) | floating nightly | - |
| Path of Exile 2 running | live viewport / hotkey checks | not available to the autonomous run | - | deferred HUMAN-UAT items |
| Windows GUI session | viewport actually opening | not available to `cargo test` | - | headless egui `Context::run_ui` tests + docked-panel screenshot |
| Real icon pack | screenshots | yes, `assets/poe2/items/` committed (10.9 MB) | 4637 bases | `FF_ITEM_ICONS=tests/fixtures/item-icons` (5 bases) or an empty folder for the all-fallback shot |

**Missing with no fallback:** none. Everything live is deferred, not blocking.

## Security Domain

### Applicable ASVS Categories
| ASVS Category | Applies | Standard Control |
|---------------|---------|-----------------|
| V5 Input Validation | yes | The clipboard text is untrusted: `parse_item` caps size (`MAX_INPUT_BYTES`), `quote_value` rejects quotes / control chars, `clean_name` strips control chars and caps the name; the editable Name field goes through `PickerState::set_name`; `PickSession::gate` re-checks names (`BAD_NAME_REASON`). The screenshot `--pick-item` file goes through the same `parse_item` |
| V4 Access Control / file safety | yes (debug flag) | `--pick-*` runs only after `guard_env()` (temp home and game dirs); reading the item-text file is read-only |
| V2, V3, V6 | no | no auth / session / crypto |

### Known Threat Patterns
| Pattern | STRIDE | Standard Mitigation |
|---------|--------|---------------------|
| Hostile item text injects filter syntax through a base or name (`"`, newline, `#`) | Tampering | Phase 52 `quote_value` + name cleaning; do not build condition strings in the view; rule text only comes from `RuleSpec` through `PickSession` |
| Picker keys sent to the game when unfocused | Elevation / Tampering | keys only read inside the picker viewport when focused; no synthetic input added in this phase |
| Raw Win32 handle misuse | Tampering | handles only obtained by own-pid + exact-title lookup (`find_own_window_by_title`), `// SAFETY:` comments on each new `unsafe` |
| Item text kept in memory or logs | Information disclosure | drop the clipboard string after parsing; no `eprintln!` of text; keep only `Item` (no raw lines) |

## Sources

### Primary (HIGH confidence)
- Repo code read in full or in the relevant parts: `src/picker/{mod,session,spec,state,entries,dictionary,item}.rs`, `src/overlay/app/picker_glue.rs`, `src/overlay/app.rs` (struct, `run_apply`, `ui()`, popups, revert / reload, `apply_row_actions_folding`, `new_screenshot`, `shot_step`), `src/overlay/{rule_list,rules,shell,visibility,win,screenshot,folder_dialog,icon_gallery,spike_picker,mod}.rs`, `src/skin/{item_icon,window,popup,widgets,palette}.rs`, `src/item_icons/mod.rs`, `src/locations.rs`, `Cargo.toml`.
- `.planning/phases/51-*/51-SPIKE.md`, `51-HUMAN-UAT.md`; `52-VERIFICATION.md`, `52-HUMAN-UAT.md`; `53-VERIFICATION.md`, `53-HUMAN-UAT.md`; `54-VERIFICATION.md`, `54-HUMAN-UAT.md`; `.planning/research/PITFALLS.md` (#10, 12, 13, 14, 20, 22, 29); `55-CONTEXT.md`, `55-UI-SPEC.md`; ROADMAP / REQUIREMENTS PWIN.
- `~/.cargo/registry/src/*/egui-0.36.1/src/context.rs` (`show_viewport_immediate` signature) and `containers/popup.rs` (`Popup::is_any_open`).
- `assets/poe2/items/item-icons.json` (checked presence of `Soldier Cuirass`, `Divine Orb`, `Waystone (Tier 1)`, `Iron Rune`, `Soul Core of Tacati`, `Sapphire Ring`; absence of `Relic`, `Waystone`), `tests/fixtures/item-icons/item-icons.json` (5 bases).

### Secondary / Tertiary
- none (no web sources were needed; no external library is introduced).

## Metadata

**Confidence breakdown:**
- Standard stack: HIGH - no new dependencies; all APIs read from source.
- Architecture: HIGH for flow / model / list / Apply seams (read in code); MEDIUM for Win32 z-order and focus interplay (spike-backed but not exercised with popups).
- Pitfalls: HIGH for the code-derived ones (1, 2, 7, 8, 9); MEDIUM for 3, 5 (egui focus / popup behaviour), flagged in the Assumptions Log.

**Research date:** 2026-12-06
**Valid until:** 2026-01-05 (stable in-repo code; revisit if eframe is bumped past 0.36)

## Suggested Plan Slicing (for the planner)

1. **55-01 Foundations (no UI):** `IconDictionary` adapter + tests (real pack); `pal::RARITY_*`; `win.rs` promoted wrappers + non-Windows stubs; `ListUi.locked` / `scroll_to` / locked expanded body; `PickSession::others_touched`; delete the spike (compile stays green).
2. **55-02 Flow (headless):** `PickFlow` in `picker_glue.rs` (open / replace / change-sync / confirmable / cancel / liveness / note_applied), `OverlayApp` fields (`icons`, `icon_cache`), `poll_pick` Ok arm replaced, `can_start_pick` / `press_decision` tweaks; tests on `OverlayApp` with corpus text (open, chips, refusal desync, replace, cancel byte-exact incl. other pending edits before / during, Revert / Reload / switch end, Apply ends silently, Unapplied / quit counts).
3. **55-03 View + host:** `picker_view.rs` (+ `--pick-item` screenshot flags and the panel host), viewport host in `ui()`, visibility / chord gates, raw hide for popups, Escape / Enter rules, `egui` headless view tests (disabled Confirm with reason, chip click outputs, rarity row absent for quest items, long caption cut).
4. **55-04 Docs and UAT:** concise CLAUDE.md update (overlay note + `src/overlay/` rows, spike removal, `--pick-item` flags in the `ff` row); `55-HUMAN-UAT.md` numbered list: viewport over live game (no taskbar / Alt+Tab, focus kept, Escape / Enter only when focused, centred at 125 / 150 / 200 %, first-frame flash), root header-close semantics (A5), popup-over-picker on a small monitor (A4), Name-field Escape (A2), a real pick of each corpus kind end to end, Confirm with in-game reload, Cancel restores scroll / expansion, new pick replaces, chord hides both and restores, tray Quit counts the pending rule, real-pack class names (A1).
