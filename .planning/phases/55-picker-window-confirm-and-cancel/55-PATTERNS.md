# Phase 55: Picker Window, Confirm and Cancel - Pattern Map

**Mapped:** 2026-12-06
**Files analyzed:** 15 new/modified (plus tests)
**Analogs found:** 14 / 15 (the picker viewport host has only the spike, which is deleted)

Line numbers are from the working tree on `milestone/v0.8.0-item-picker`. app.rs is about 10.7k lines, so
anchor on the fn names as well as the numbers.

## File Classification

| New/Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---|---|---|---|---|
| `src/overlay/app/picker_glue.rs` (add `PickFlow`, open / replace / cancel / confirm, liveness) | service (flow state machine on `OverlayApp`) | event-driven | same file (Phase 53 `poll_pick`, `GateFlags`) + `src/picker/session.rs` | exact |
| `src/overlay/picker_view.rs` (new, `fn(&mut Ui, ..) -> PickerOutput`) | component (view) | request-response (deferred actions) | `src/overlay/icon_gallery.rs` (host-agnostic `&mut Ui` view) + `config_view.rs` (`ConfigAction`) + `shell::EconomyClicks` | role-match |
| `src/overlay/win.rs` + non-Windows stubs (promote spike wrappers, add `hide_window`, extend `foreground_is_game_or_overlay`) | utility (Win32) | file-I/O / OS calls | itself: `find_own_window_by_title`, `prepare_tool_topmost` | exact |
| `src/overlay/spike_picker.rs` removal, `mod.rs` lines 36-37 and 73-80 | config (deletion) | n/a | n/a | n/a |
| `src/overlay/rule_list.rs` (`ListUi.locked`, `scroll_to` one-shot, locked body, restore scroll) | component | CRUD (view state) | `economy_body` (1251-1285) and the `scroll_top` one-shot (92, 155, 539) | exact |
| `src/overlay/app.rs` `ui()` hooks: `visibility::advance` focus input, host call, popup raw-hide, `run_apply` success hook, `revert()` | controller | event-driven | `folder_dialog::keep_visible` call (4300-4321) | exact |
| `src/overlay/shell.rs` `bar_state` reuse for Confirm preflight | utility | request-response | `app.rs` 4629-4648 (`shell::bar_state` call) | exact |
| `src/overlay/visibility.rs` (no change to `advance`; caller changes) | utility (pure) | transform | itself | exact |
| `src/overlay/screenshot.rs` (`--pick-item`, `--pick-stage`, ...) + `app.rs::new_screenshot` | config (debug CLI) | request-response | `--icon-gallery` / `--pick-hotkey` / `--expand-style` flags | exact |
| `src/picker/session.rs` (`others_touched` accessor) | model | CRUD | its own private `untouched` (247) | exact |
| item-icons -> `BaseDictionary` adapter (`IconDictionary`) | service (adapter) | transform | `SeedDictionary` in `src/picker/dictionary.rs`; `ItemIcons::lookup` | role-match |
| `src/skin/item_icon.rs` (call only, maybe a size helper) | utility | transform | `icon_gallery.rs::real_cell` (68) | exact |
| `src/skin/palette.rs` (`pal::RARITY_*`) | config | n/a | existing `pal::` consts | exact |
| `src/overlay/chord`/hotkey gate: `foreground_is_game_or_overlay` call at app.rs 4180 | middleware (gate) | event-driven | app.rs 4180 | exact |
| tests (headless `OverlayApp` rigs, `tests/picker_common`, view tests) | test | n/a | `picker_glue.rs` `mod tests` (236+), `rule_list.rs` rig (3696-3764) | exact |

## Pattern Assignments

### `src/overlay/app/picker_glue.rs` (flow state machine)

**Analog:** same file (Phase 53) plus `PickSession` API.

**Imports + state struct** (lines 10-36): add `PickFlow` as a field of `PickState`, exactly as `job`/`notice` sit now.
```rust
use crate::overlay::chat::{self, PickFailure};
use crate::overlay::visibility::Visibility;
use crate::overlay::{shell, win};
use crate::skin::widgets as w;

#[derive(Default)]
pub(super) struct PickState {
    job: chat::PickJob,
    notice: Option<(String, w::StatusKind, bool)>,
}
```

**Gate pattern** (lines 49-84): `GateFlags` / `gate_from` is a pure fn with a test per flag (`gate_each_flag_alone`, line 246). A flow open must not add a flag (new pick replaces). To treat "picker focused" as overlay-in-front, change the `overlay_focused` argument at line 185 (`self.visibility == Visibility::ShownFocused`) to `|| flow.host.focused`.

**Poll pattern to replace (Ok arm only)** (lines 219-232):
```rust
pub(super) fn poll_pick(&mut self, ctx: &egui::Context) {
    let mut shown = self.pick.notice.take();
    if let Some(r) = self.pick.job.poll() {
        let (text, kind, reveal) = outcome_message(&r);   // keep for Err arms
        shown = Some((text, kind, reveal));
    }
    if let Some((text, kind, reveal)) = shown {
        self.apply_message = Some((text, kind));
        if reveal && self.visibility == Visibility::Hidden {
            self.toggle_requested = true;                   // reveal-first rule (51 addendum)
        }
        ctx.request_repaint();
    }
}
```
Ok arm becomes: parse_item with `ChainDictionary(vec![Box::new(IconDictionary(icons.clone())), Box::new(SeedDictionary::builtin()?)])`, `PickerState::new(&item, &Ctx{classes})`, then `PickSession::start` (no flow) or `session.sync` (flow open). Drop the text immediately after parsing. Keep `copied_summary` out of use (delete or `#[cfg(test)]`). `ClassCatalog` is `Result<_, String>` on the app: on `Err` show status `Class list unavailable`, do not invent a catalog.

**Session sync choke point** (research code example, session.rs 171-274): `PickSession::{start, sync, cancel, is_live, id, spec}`; `sync` returns `Err` and leaves the old rule when `gate()` fails. After each `Rewritten` set `list.expanded` and `list.locked` to `session.id()` in the same method; `confirmable = last_sync_error.is_none() && state.rule_spec() == *session.spec() && preflight ok`.

**Status-line convention for refusals:** `self.apply_message = Some((text, w::StatusKind::Warning))` (as in `poll_pick`); `self.list_status = Some(..)` for "Pick ended" (as `revert()` does at app.rs 3364).

**Tests:** follow `mod tests` style (line 236+): pure fns tested directly; flow tests use `WorkingFilter::from_text` plus `tests/picker_common::corpus_dictionary()` and `tests/fixtures/item-text/*.txt`.

---

### `src/overlay/win.rs` + stubs (Win32 picker window wrappers)

**Analog:** itself. Promote, do not rewrite.

**Keep and rename away from "spike"/"child"** (doc at 441 says "the picker spike's second window"):
```rust
// win.rs 441-448
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChildWindow(HWND);
// SAFETY: same argument as `OverlayWindow`: an opaque handle value, only ever passed back to user32 ...
unsafe impl Send for ChildWindow {}
```
`find_own_window_by_title` (480-494), `window_ex_style` (497), `prepare_tool_topmost` (505-540: SW_HIDE, set `WS_EX_TOOLWINDOW | WS_EX_TOPMOST`, clear `WS_EX_APPWINDOW`, `SetWindowPos` twice, `SW_SHOWNOACTIVATE`), `window_rect_px`, `window_is_visible`, `foreground_is` (575). Remove `foreground_raw` (581), `window_dpi` (587), `overlay_is_visible` (569) once the spike is gone (check `win.rs` tests at 1153-1159 that call them).

**New `hide_window` shape** (copy the SAFETY style of lines 506-510):
```rust
pub fn hide_window(w: &ChildWindow) {
    // SAFETY: `w.0` was found by own pid + exact title; hiding only changes visibility.
    unsafe { ShowWindow(w.0, SW_HIDE); }
}
```
**Gate extension** (line 320-342): add the picker handle next to the existing overlay check:
```rust
pub fn foreground_is_game_or_overlay(overlay: Option<&OverlayWindow>, picker: Option<&ChildWindow>) -> bool {
    ...
    if let Some(w) = overlay { if fg == w.0 { return true; } }
    if let Some(p) = picker { if fg == p.0 { return true; } }   // new
```
**Non-Windows stubs** (lines 902-1000): every Windows fn has a stub with unused-underscore params; mirror each addition and change the `foreground_is_game_or_overlay(_overlay)` stub at 945 to take `_picker` too, returning `true`. The `ChildWindow` stub is a unit struct (959). The compile-time guard at 434-439 must stay.

**Placement helpers already exist** (used by the spike, spike_picker.rs 220-237): `win::target_monitor()`, `win::monitor_work_area_px(&m)`, `win::monitor_scale(&m)`, `skin::window::center_rect_px(work, scale, vec2(w, h))`, then `win::prepare_tool_topmost(&h, expected)`. Update the doc comment at `src/skin/window.rs:12` ("the picker spike, Phase 51" -> "the picker").

---

### `src/overlay/spike_picker.rs` removal

Checklist (verified by grep; only these hits in `src/`):
- delete `src/overlay/spike_picker.rs`
- `src/overlay/mod.rs:36-37`: delete `#[cfg(debug_assertions)] pub(crate) mod spike_picker;`
- `src/overlay/mod.rs:73-80`: delete the whole `// Debug builds only: ff --spike-picker ...` block
- `src/overlay/win.rs:441` doc comment mentions it; `src/skin/window.rs:12` same
- Host recipe to absorb (spike_picker.rs 479-495):
```rust
let builder = egui::ViewportBuilder::default()
    .with_title(PICKER_TITLE)            // "Pick item"; must not contain "path of exile"
    .with_always_on_top()
    .with_decorations(false)
    .with_resizable(false)
    .with_taskbar(false)
    .with_active(false)
    .with_inner_size([520.0, 560.0]);
ctx.show_viewport_immediate(picker_id(), builder, move |ui, class| { ... });
// next frames: win::find_own_window_by_title(TITLE) -> cache -> place -> prepare_tool_topmost
```
- Also add a one-line "removed in Phase 55" to `.planning/phases/51-*/51-SPIKE.md` (planning doc only).

---

### `src/overlay/picker_view.rs` (new view, `&mut Ui`)

**Analog:** `src/overlay/icon_gallery.rs` (self-contained view struct with `IconCache`, heading/caption helpers, `paint_item_icon` call) and `ff_row` / `ff_field_row` for rows.

**Imports** (icon_gallery.rs 4-11):
```rust
use egui::{Align2, Rect, Sense, Ui, vec2};
use crate::item_icons::ItemIcons;
use crate::skin::fonts::{regular, small_caps};
use crate::skin::item_icon::{FALLBACK_CELLS, IconCache, item_icon_size, paint_item_fallback, paint_item_icon};
use crate::skin::palette as pal;
```
**Icon call** (icon_gallery.rs 63-68; header uses a 64x64 aspect-fit rect):
```rust
paint_item_icon(ui, r, &self.icons, &mut self.cache, base, None);
// picker: paint_item_icon(ui, rect64, &icons, &mut cache, item.display_base().unwrap_or(""), item.filter_class.as_deref())
```
**Row + control widgets (skin):**
- Row: `ff_row(ui, index, label, |ui| ..)` (widgets.rs 460) with `ROW_HEIGHT = 34.0`, `CONTROL_WIDTH = 252.0`, `LABEL_COL_W = 128.0` (505), `ROW_PAD = 10.0`.
- Chip look: `ff_keybind_button(ui, skin, label, caption, caption_color, width, lit, enabled)` (1230; `KEYBIND_HEIGHT = 30.0`, honours a disabled `Ui`). Left click = `resp.clicked()`, right click = `resp.secondary_clicked()`; button senses only `Sense::click()` (line 1241), so confirm in the widget that secondary clicks are reported or use `ui.interact` with `Sense::click()` (egui reports `secondary_clicked` on any click-sense response).
- Dropdowns: `ff_dropdown(ui, skin, id_salt, &mut selected_idx, &[&str], width)` (799) for rarity op / value / style; `ff_dropdown_ex` for a coloured caption.
- Name: `ff_text_field_id(ui, id, &mut text, hint, width)` (1509).
- Buttons: `ff_button_ex(ui, skin, text, min_width, enabled, danger)` (1148); tooltip with `.on_disabled_hover_text(reason)` / `.on_hover_text` on the response.
- Close: `ff_close(ui, skin, center, size)` (181). Frame: `ff_frame(painter, skin, outer)` (80). Body scroll: `ff_scroll_area_viewport(ui, skin, id_salt, offset: Option<f32>, |ui, viewport| ..)` (1845).
- Status line colouring in the footer: `w::StatusKind` (`ff_status`, 1751).

**Output pattern (deferred actions)**, same rule `ui()` follows (collect, apply once). Model on `shell::EconomyClicks` / `ConfigAction`:
```rust
pub(crate) struct PickerOutput {
    pub advance: Option<EntryId>, pub retreat: Option<EntryId>,
    pub rarity_op: Option<Option<RarityOp>>, pub rarity_value: Option<ItemRarity>,
    pub style: Option<String>, pub name: Option<String>,
    pub confirm: bool, pub cancel: bool,
}
```
**Keys:** read `Escape`/`Enter` only from `ui.ctx().input(..)` inside the picker closure and only when `i.viewport().focused == Some(true)`; evaluate `egui::Popup::is_any_open(ctx)` before drawing dropdowns (research Pitfall 5).

---

### `src/overlay/rule_list.rs` (locked row, scroll one-shots)

**Analog:** `economy_body` (1251-1285) for the read-only body; the `scroll_top` flag for the scroll one-shot.

**Disabled body to copy** (1251-1285):
```rust
fn economy_body(ui, working, classes, row, list) -> Vec<RowAction> {
    let mut scratch = list.clone();
    let mut sink: Vec<RowAction> = Vec::new();
    ui.scope(|ui| {
        ui.visuals_mut().disabled_alpha = ECONOMY_BODY_ALPHA;   // 0.6, line 1242
        ui.disable();
        if let Some(name) = &row.name { ... ff_field_row(ui, 0, "Name", None, |ui| ff_text_field_id(..)) }
        let entries = working.body_view(row.id);
        let bctx = BodyCtx { row, entries: &entries, editable: working.body_editable(row.id), classes, working };
        body::conditions_group(ui, &bctx, &mut scratch, &mut sink);
        ui.add_space(16.0);
        body::style_section(ui, &bctx, &mut scratch, &mut sink);
        ui.add_space(8.0);
    });
    sink
}
```
**Hook point** (user-row expanded branch, 1558-1578): wrap rather than edit `expanded_body` (two tests at ~2985 and ~3044 read its source text):
```rust
if is_expanded {
    let body = egui::Frame::new().fill(pal::ROW_EVEN).inner_margin(egui::Margin::symmetric(0, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if list.locked == Some(row.id) { /* locked_body: economy_body shape + discard sink */ }
            else { expanded_body(ui, working, classes, row, list, actions); }
        });
    ... list.expanded_h bookkeeping unchanged
```
**`ListUi` additions:** new `pub locked: Option<BlockId>` and `pub scroll_to: Option<f32>` need entries in the struct (39-95) AND `Default` (131-159). `clear_ids` (164) must not clear `locked` (see research Pattern 4); `clear_ids_resets_every_id_keyed_field` (test at 2893) enumerates the fields, so extend it deliberately.
**Scroll one-shot** (539-546) : add next to `scroll_top`:
```rust
let mut offset = None;
if std::mem::take(&mut list.scroll_top) { offset = Some(0.0); }
// new: if let Some(y) = list.scroll_to.take() { offset = Some(y); }
if let Some(target) = list.pending_scroll.take() && let Some(vi) = pos_of(target) { offset = Some(scroll_offset_for(&offsets, vi, ui.available_height())); }
```
Current scroll is available as `ListFrame.scroll_y` (253; set at 613: `frame.scroll_y = viewport.min.y`), so record it every frame in the app for Cancel's restore.
**Safety net:** drop any `RowAction` aimed at `locked` in `run_row_actions` (make `rules::action_target` `pub(crate)`).
**Tests:** copy the rule-list rig (3696-3764, `scroll_y` bookkeeping) and the economy no-click tests (assert the returned sink is empty).

---

### `src/overlay/app.rs` frame hooks

**Analog:** the focus/visibility block at 4300-4338.

**Focus input to change** (4300-4321):
```rust
let real_focus = ui.ctx().input(|i| i.viewport().focused).unwrap_or(false);
...
let focused = super::folder_dialog::keep_visible(
    real_focus, self.folder_pick.is_open(), self.folder_pick.since_close());
let toggle = self.toggle_requested && !self.folder_pick.is_open();
let next = if self.is_shot() { Visibility::ShownFocused }
           else { visibility::advance(self.visibility, focused, toggle) };
```
Add the picker the same way `keep_visible` does: `let focused = focused || self.pick.flow_keeps_visible();` (flow open or picker focused). `visibility::advance` (visibility.rs 70-101) itself is unchanged; its tests stay valid. The Conceal arm (4330-4335) also raw-hides the picker (`win::hide_window`), the Reveal arm re-places it with `prepare_tool_topmost` (re-applies the tool style every show).

**Chord gate** (4180): `win::foreground_is_game_or_overlay(self.window.as_ref())` gains the picker handle argument.

**Apply hook:** `run_apply` (2256-2330) returns `false` on refusal after setting `apply_message` (Error) and `changed_popup`; on success it rekeys the list. Confirm calls `self.run_apply(ctx, false)` after the picker closure returns (needs `&mut self`); on `true` close the flow silently, on `false` keep it and show `apply_message` inline. Add a `note_applied()` call in the success path so a bottom-bar Apply also ends the flow without "Pick ended".

**Revert** (3353-3372) is the model for post-Cancel state recompute:
```rust
working.revert_rules();
let still_dirty = working.is_dirty();
self.list.clear_ids();
self.apply_state = apply::state_after_revert(self.applied_this_session, config_dirty || still_dirty || self.source_pending());
```
Cancel `Deleted` recomputes `apply_state` the same way. Revert/Reload/switch end the flow through the per-frame `session.is_live(working)` check, never by deleting.

**Order of work in `ui()`** (research): hotkey drain -> tray -> visibility::advance -> `poll_pick` -> `shot_step` -> model sync -> tab body (`rules_content`, 3970) -> `bar_state` (4629) -> deferred actions -> picker host (after `bar_state`, before popups at 4855) -> popups -> quit.

**Preflight (Confirm)** (reuse 4629-4648 verbatim shape, forcing `ShellTab::Rules`):
```rust
let bar_state = shell::bar_state(
    self.tab, actions,
    ConfigBarInputs {
        styles_dirty, tiers_dirty, economy_staged,
        apply_enabled: config_footer.apply_enabled,
        tier_errors: self.config.as_ref().is_ok_and(|c| c.has_tier_errors()),
        load_error: self.config.is_err() || self.config.as_ref().is_ok_and(|c| c.styles_error().is_some() || c.tiers_error().is_some()),
        rules_blocking: blocking > 0,
        damaged: state == FilterState::Damaged,
        config_invalid: self.config_invalid(),
    },
    changed,
);
```
Confirm disabled when `!slot.enabled || slot.overwrite`, reason `slot.tip`.

**Popup raw-hide:** `shell::active_popup(self.popup_flags(quit_requested)).is_some()` is already used at 3251 and 4855; compute it once before the host and hide/show the picker window on flips.

---

### `src/overlay/screenshot.rs` + `new_screenshot` (`--pick-item` etc.)

**Analog:** `--icon-gallery` (bool flag, `ShotArgs.icon_gallery`, `IconGallery::new` at app.rs 1602) for a feature-specific debug view; `--tier-text` (249-257) for `KEY=VALUE`; `--expand-style` (214) for a plain value.

**Flag parse pattern** (161-168, 235-241):
```rust
let mut value = |name: &str| args.next().ok_or_else(|| format!("{name} needs a value"));
match arg.as_str() {
    "--tier-text" => {
        let t = value("--tier-text")?;
        tier_text = match t.split_once('=') {
            Some((tier, text)) if !tier.is_empty() => Some((tier.to_string(), text.to_string())),
            _ => return Err(format!("--tier-text needs TIER=TEXT, got `{t}`")),
        };
    }
```
Note `--picker` is taken by the colour picker (line 235): use `--pick-item <file>`, `--pick-stage ENTRY=n` (repeatable: push to `Vec<(EntryId, usize)>`), `--pick-style`, `--pick-name`, `--pick-error`. Add each to the `ShotArgs` struct (69-124; derives `Debug, Clone, PartialEq`), the local `let mut` list (134-158), and the final `Ok(Some(ShotArgs{..}))`; extend the parse tests (`p(&[...])` helper near 540-800: missing value is `Err`, unknown entry name is `Err`).
**Safety:** `guard_env()` (428) already runs before the app starts; the item file goes through the same `parse_item`.
**Host in screenshots:** the root PNG only, so draw the picker as an in-root `egui::Area::new(id).order(Foreground).fixed_pos(centre)` calling the same `picker_view`. Chip stages: call `PickerState::advance(id)` n times (no `set_stage`).

---

### `src/picker/session.rs` (`others_touched`)

**Analog:** private `untouched` at line 247 (next to `is_live` 253, `id` 259, `spec` 263). Add `pub fn others_touched(&self, wf: &WorkingFilter) -> bool { !self.untouched(wf) }`. Read `wf.rules_edited()` BEFORE `start` for `started_with_rules_edited`.

---

### Dictionary adapter (`IconDictionary`)

**Analogs:** `BaseDictionary` trait and `BaseInfo` (picker/dictionary.rs 18-37); `SeedDictionary` (77-80, `builtin() -> Result<Self, String>`); `ItemIcons::lookup` (fuzzy) with `format::DEF_*` bits.
```rust
struct IconDictionary(Arc<ItemIcons>);
impl BaseDictionary for IconDictionary {
    fn lookup(&self, name: &str) -> Option<BaseInfo> {
        let i = self.0.lookup(name)?;
        let b = i.defences;
        Some(BaseInfo {
            name: name.to_string(),                       // the QUERIED name; lookup() is fuzzy
            class: i.class.map(str::to_string),
            defences: (b != 0).then_some(DefenceBits { armour: b & format::DEF_ARMOUR != 0,
                evasion: b & format::DEF_EVASION != 0, energy_shield: b & format::DEF_ENERGY_SHIELD != 0 }),
        })
    }
}
```
Place beside `src/item_icons` or in `src/picker/`. Chain `[IconDictionary, SeedDictionary::builtin()]` in a `ChainDictionary(Vec<Box<dyn BaseDictionary>>)` (`'static`, so the adapter owns an `Arc`). Add a real-pack test (see `tests/item_icons_pack.rs`) that `Soldier Cuirass` yields a class accepted by `group_of`.

---

## Shared Patterns

### Raw Win32 only through `win.rs`, with SAFETY comments
**Source:** `src/overlay/win.rs` 481-494, 505-540. Apply to every new `unsafe`; handles only come from own-pid + exact-title lookup. Never `ViewportCommand::Visible/Close/Focus` on the picker (tool style lost).

### Deferred actions, applied once after the view returns
**Source:** `ui()` in app.rs (collect `actions`, `ConfigAction`, `EconomyClicks`, then mutate). Apply to `picker_view` and the host.

### Read-only body = disabled `Ui` + throwaway state
**Source:** `rule_list.rs::economy_body` 1251-1285. Apply to the locked picked row.

### One-shot view requests on `ListUi`
**Source:** `scroll_top` (92/155/539), `pending_scroll`, `focus_name`. Apply to `scroll_to`.

### Status line messages
**Source:** `self.apply_message = Some((text, StatusKind::X))`, `self.list_status = Some(..)`, `clear_events_on_edit()`. Apply to open/refusal/"Pick ended".

### Confirm = the existing Apply, never a second path
**Source:** `run_apply` (app.rs 2256) + `shell::bar_state` (4629). The picked rule is a normal rule edit, so `is_dirty()`, `rules_edited()`, the Unapplied popup and tray Quit already count it.

### Pure logic gets unit tests next to it
**Source:** `picker_glue.rs` tests (`gate_each_flag_alone`, `decisions`, `outcomes`); `visibility.rs` pure `advance` tests. Apply to flow rules (replace, refusal desync, cancel byte-exact, Apply ends silently).

## No Analog Found

| File | Role | Data Flow | Reason |
|---|---|---|---|
| Picker viewport host driver (the `show_viewport_immediate` call in `ui()`, handle cache, raw show/hide on popup/chord) | host | event-driven | The only analog is the deleted spike (`spike_picker.rs` 479-537, 220-238). Port its proven sequence; no production second-window code exists. |

## Metadata

**Analog search scope:** `src/overlay/`, `src/overlay/app/`, `src/picker/`, `src/skin/`
**Files scanned:** about 20 (picker_glue, win, spike_picker, rule_list, visibility, app.rs sections, screenshot, icon_gallery, mod, session, dictionary, item_icon, widgets)
**Pattern extraction date:** 2026-12-06
