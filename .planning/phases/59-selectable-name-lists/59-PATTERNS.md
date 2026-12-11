# Phase 59: Selectable Name Lists - Pattern Map

**Mapped:** 2026-12-11
**Files analyzed:** 4 modified (no new files)
**Analogs found:** 4 / 4 (in-file analogs; no cross-file analog exists for the read-only child Ui)

## File Classification

| Modified File | Role | Data Flow | Closest Analog | Match Quality |
|---------------|------|-----------|----------------|---------------|
| `src/overlay/widgets.rs` (`string_list` rows, new `selectable_text` helper) | widget | request-response (immediate-mode draw) | same fn, lines 514-547 (`scope_builder` + galley) | exact |
| `src/overlay/body.rs` (`class_picker` leftover line ~2194-2207) | widget | request-response | same block (`ui.label(RichText..).on_hover_text`) | exact |
| `src/overlay/rule_list.rs` (`economy_body` ~1265-1297) | component | request-response | none to change; only verified (disabled scope stays) | n/a, likely untouched |
| tests in `widgets.rs` (mod tests ~618, 1348-1421) and `body.rs` (~3764-3814) | test | event-driven (RawInput frames) | `string_list_one_row_per_entry_and_remove`, `frame_of`, `click_events` | exact |

## Pattern Assignments

### `src/overlay/widgets.rs` - `string_list` + helper (widget)

**Analog:** the current `string_list`, lines 509-550.

**Row skeleton to keep** (lines 514-531): row `allocate_exact_size(.., Sense::hover())`, `x_rect` 24x24 at `rect.max.x - 14.0`, `text_w = x_rect.min.x - rect.min.x - 12.0`, galley from `LayoutJob::simple(.., regular(15.0), pal::VALUE, text_w)` with `max_rows = 1`, `break_anywhere = true`.

**Replace** the painter call (lines 532-537):
```rust
let galley = ui.painter().layout_job(job);
ui.painter().galley(
    egui::pos2(rect.min.x + 8.0, rect.center().y - galley.size().y / 2.0),
    galley, pal::VALUE);
```
with a call to the new helper, text rect = `Rect::from_min_size(pos2(rect.min.x + 8.0, rect.center().y - galley.size().y/2.0), galley.size())`, id `id.with(("sel", index))`. Use `ui.painter().layout_job(job)` as today (galley is `Arc<Galley>`).

**Keep unchanged:** the hover tooltip line 540 (`row.on_hover_text(item).on_disabled_hover_text(item);`) and the remove X block (lines 541-546, `scope_builder(UiBuilder::new().max_rect(x_rect), ...)`, drawn AFTER the label so X wins). Decide tooltip owner in the spike (one owner only).

**Helper (new, in widgets.rs; sketch from RESEARCH, confirm names with compiler):**
```rust
pub fn selectable_text(ui: &mut egui::Ui, id: egui::Id, rect: egui::Rect,
                       galley: std::sync::Arc<egui::Galley>) -> egui::Response {
    let label = egui::Label::new(egui::WidgetText::Galley(galley)).selectable(true);
    if ui.is_enabled() {
        return ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| ui.add(label)).inner;
    }
    let alpha = ui.visuals().disabled_alpha();
    let mut child = egui::Ui::new(ui.ctx().clone(), id,
        egui::UiBuilder::new().layer_id(ui.layer_id()).max_rect(rect));
    child.set_clip_rect(ui.clip_rect());
    child.set_opacity(alpha);
    child.add(label)
}
```
The `ui.is_enabled()` branch signal is already used at widgets.rs:504 (`let max_rows = if ui.is_enabled() {..}`); no new parameter. Read-only dimming: `economy_body` sets `ui.visuals_mut().disabled_alpha = ECONOMY_BODY_ALPHA` (rule_list.rs:1275, const 0.6 at 1256) then `ui.disable()` (1276), so `ui.visuals().disabled_alpha()` in the child call picks up 0.6.

**Existing use of `Ui::new` / `layer_id` builders:** none in the repo (grep: no `Ui::new(` in src). Only `ui.new_child(UiBuilder::new().max_rect(area))` (body.rs:3809, tests) and `scope_builder(UiBuilder::new().max_rect(..))`. The read-only helper is therefore a No Analog item (use RESEARCH sketch + spike test).

---

### `src/overlay/body.rs` - leftover classes line (widget)

**Analog:** lines 2194-2207 in `class_picker`:
```rust
ui.horizontal_wrapped(|ui| {
    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
    for c in unknown {
        ui.label(RichText::new(c.as_str()).font(regular(15.0)).color(pal::MUTED))
            .on_hover_text("Not in config.json's class list; kept as written.");
        if widgets::remove_x_button(ui, &format!("Remove {c}")).clicked() {
            result = Some(class_toggle(selected, c, false));
        }
    }
});
```
Change: `ui.add(egui::Label::new(RichText..).selectable(true))` in the enabled case (wrapping layout is preserved). For the read-only case (`!ui.is_enabled()`) the label is flowed by `horizontal_wrapped`, so a fixed rect is not known up front: allocate via the wrapped layout first (e.g. `ui.label` for layout to get `response.rect`, then overlay `selectable_text` at that rect with the galley, or lay out a galley and `allocate_exact_size`). Planner: prefer allocate-then-overlay with the same `selectable_text` helper to keep a single mechanism. Keep the tooltip and X button as-is.

---

### `src/overlay/rule_list.rs` - `economy_body` (read-only scope)

**Do not replace** `ui.disable()` (lines 1274-1277, also 768 drag ghost and 1515 `left.disable()`): every other control must stay inert. No edit expected; only verify via tests that `economy_body` still returns empty actions (its doc, line 1264, says the tests hold that).

---

### Tests (widgets.rs and body.rs)

**Analog 1 - harness for one frame per event** (`widgets.rs:1348-1366`):
```rust
let ctx = headless_ctx();
ctx.run_ui(RawInput::default(), |ui| { string_list(ui, "list", &items, "hint", 7); })
    .drop_without_applying_deltas();
ctx.run_ui(click_at(rect.center()), |ui| { out = string_list(ui, "list", &items, "hint", 7); })
    .drop_without_applying_deltas();
```
Learn rects from a first frame (here via `X_RECTS` thread-local keyed by `salted_id(ui,"list").with(("x", 1usize))`); for entry text, the first row text starts at `rect.min.x + 8.0`, `ROW_H = 28.0`. Also the focus probe pattern at widgets.rs:1376 (`ui.memory_mut(|m| m.request_focus(..))`); for the new tests assert `ctx.memory(|m| m.focused()).is_none()` after selecting.

**Analog 2 - pointer events** (`body.rs:3770-3794`): `input(events)` builds `RawInput` with `screen_rect`; `click_events(pos)` emits `PointerMoved`, `PointerButton{pressed:true}`, `PointerButton{pressed:false}` with `Modifiers::default()`. For drag-select send press, then a separate frame with `PointerMoved(p1)`, then release (egui needs a frame between press and drag), then a frame with `Event::Copy`. Read copied text from the `FullOutput` of `ctx.run_ui(..)` BEFORE `.drop_without_applying_deltas()` (`platform_output` commands, `OutputCommand::CopyText`; accessor names to confirm with the compiler).

**Analog 3 - body-level rig** (`body.rs:3796-3814`): `frame_of(&ctx, raw, &wf, &mut list, classes) -> Vec<RowAction>` via `show_list`; with `list.expanded = Some(wf.rows()[0].id)` and an idle-frame assertion `a.is_empty()` (body.rs:3817-3827 `expanded_scalar_conditions_are_idle`). Reuse for "selecting emits no actions / document unchanged".

**Read-only test:** call the widget inside `ui.scope(|ui| { ui.visuals_mut().disabled_alpha = 0.6; ui.disable(); string_list(..) })` as `economy_body` does (rule_list.rs:1274-1276); include the spike (plain `Label` in disabled Ui copies nothing; helper copies the text).

**Existing helper names to reuse:** `headless_ctx()` (body.rs:3764; widgets.rs tests have their own), `click_at`, `key_input` (widgets.rs tests), `input`, `click_events`, `frame_of` (body.rs tests); other `ctx.run_ui(.. PointerButton ..)` examples: config_view.rs:2551-2566, about_view.rs:271-320, app.rs:10338.

## Shared Patterns

### Selection colour / I-beam
**Source:** `src/skin/widgets.rs:1944-1960` (`visuals.selection`, gold `rgba(200,162,90,70)`), applied globally; selectable `egui::Label` uses it automatically. No new colours, no new captions.
**Apply to:** both new selectable labels.

### Read-only signal
**Source:** `ui.is_enabled()` (widgets.rs:504). `BodyCtx.editable` is NOT the signal (true for economy blocks; `body_editable`, rules.rs:1463).
**Apply to:** `selectable_text` and the leftover-classes line.

### Ctrl+C / Ctrl+V
No overlay code. Selectable labels are not focusable, so `memory.focused()` stays `None` and the Ctrl+V picker gate (app.rs ~4490-4505) is unaffected. The only `Event::Copy` handling is capture mode (app.rs:3247) and `chord.rs` reservation lists. Add a test only.

## No Analog Found

| File / piece | Role | Data Flow | Reason |
|--------------|------|-----------|--------|
| fresh enabled child `Ui` inside a disabled parent (`egui::Ui::new` + `layer_id` + `set_clip_rect` + `set_opacity`) | widget helper | request-response | no `Ui::new(` or `UiBuilder::...layer_id` use in `src/`; use RESEARCH sketch with Wave 0 spike |
| copy-text capture in tests (`platform_output` `CopyText`) | test | event-driven | no existing test reads clipboard output; confirm accessor with the compiler |
| right-click "Copy" context menu | widget | - | not confirmed to exist in egui 0.36.1 label selection; Ctrl+C is the contract (RESEARCH open question 1) |

## Metadata

**Analog search scope:** `src/overlay/widgets.rs`, `body.rs`, `rule_list.rs`, repo-wide grep of `src/` for `Ui::new(`, `run_ui`, `PointerButton`, `Event::Copy`, `disabled_alpha`
**Pattern extraction date:** 2026-12-11
