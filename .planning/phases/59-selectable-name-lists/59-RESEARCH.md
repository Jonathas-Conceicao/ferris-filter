# Phase 59: Selectable Name Lists - Research

**Researched:** 2026-12-11
**Domain:** egui 0.36.1 text selection inside the FerrisFilter overlay (Rust)
**Confidence:** HIGH on egui mechanics (read from source in the registry), MEDIUM on the re-enable workaround (needs a spike test)

<user_constraints>
## User Constraints (from CONTEXT.md)

### Locked Decisions
- Selectable: quoted-list entries and the leftover-classes line only. Row headers, summary lines, chips and other labels stay as they are.
- Drag to select; Ctrl+C or the egui context menu copies. One entry at a time (egui's default); selection across several entries only if egui provides it with no extra work.
- Economy rule bodies are drawn in a disabled `Ui` today, which also blocks selection. Result must be: list entries in a read-only rule are selectable / copyable, and every other control stays inert (no edit, no focus, no picker, no popup). Tests show that selecting never edits a rule or marks anything unapplied, in editable and read-only rules.
- I-beam cursor on hover and the selection colour the skin's text fields already use; no new captions, no tooltips added for this. Text colour/size unchanged.

### Claude's Discretion
- How to keep selection working inside the read-only body (selectable labels drawn outside the disabled scope, or a read-only mode that does not use `ui.disable()` for those labels).
- Interaction with the quoted list's per-entry remove button and the scroll area.
- Screenshot-mode verification approach.

### Deferred Ideas (OUT OF SCOPE)
None.
</user_constraints>

<phase_requirements>
## Phase Requirements

| ID | Description | Research Support |
|----|-------------|------------------|
| UI-01 | Names in quoted lists and the leftover-classes line are selectable/copyable, in editable and read-only (economy) rules | Findings 1-3 below (label selection mechanics, disabled-Ui behaviour, re-enable helper) |
</phase_requirements>

## Summary

egui 0.36.1 (Cargo.lock) has built-in label text selection (`LabelSelectionState`, a context plugin). `Style::interaction.selectable_labels` defaults to `true`, and nothing in the repo turns it off globally (grep of `src/` and `tests/` finds no `selectable_labels` at all; only one explicit `.selectable(false)` at `src/overlay/widgets.rs:138`). So `ui.label(...)` in an *enabled* Ui is already selectable. Consequences: the leftover-classes line (`class_picker`, body.rs ~2197, plain `ui.label(RichText..)`) is probably already selectable in editable rules. The real work is (a) `string_list` entries, which are raw painter galleys with `Sense::hover()` and so never selectable, and (b) the read-only economy body, which is drawn under `ui.disable()`.

Verified in egui source: a disabled Ui breaks selection. `hit_test.rs:130-137` strips `Sense::CLICK` and `Sense::DRAG` from every widget with `enabled == false`; `context.rs:1493-1514` sets `HOVERED`, `DRAGGED`, `DRAG_STARTED` only `if res.enabled()`; and `label_text_selection` only sets the I-beam cursor when `response.hovered()` and only starts a selection from `pointer_interaction` when `response.hovered() && any_pressed` (the `contains_pointer` gate passes, but `hovered()` is false). Drag-select additionally needs `self.is_dragging`, which comes from `is_pointer_button_down_on` (potential_drag_id, which can never be set for a stripped widget). Net: no cursor, no selection start, no drag. `Ui::disable()` cannot be undone ("once disabled, there is no way to re-enable the Ui", ui.rs:491-497), and `add_enabled_ui(true, ..)`/`UiBuilder` inherit `enabled = self.enabled && !disabled`.

**Primary recommendation:** Make `string_list` entries (and the leftover-class labels) real selectable `egui::Label`s built from the existing galley. In editable Ui this is a one-line swap. For read-only (`!ui.is_enabled()`), draw just that label in a freshly created enabled child `Ui` (`egui::Ui::new(ctx.clone(), id, UiBuilder::new().layer_id(ui.layer_id()).max_rect(text_rect))` plus `set_clip_rect(ui.clip_rect())` and `set_opacity(disabled_alpha)`), so only the text is live and every other control stays inside the disabled parent. Prove it with a spike test first (Wave 0).

## Architectural Responsibility Map

| Capability | Primary Tier | Secondary Tier | Rationale |
|------------|-------------|----------------|-----------|
| Selectable entry / class text | Overlay widget layer (`src/overlay/widgets.rs`, `body.rs`) | egui `LabelSelectionState` plugin | Pure view; selection lives in egui context memory |
| Read-only signal | Existing `ui.is_enabled()` | `BodyCtx.editable` (does NOT carry it, see below) | Economy bodies are drawn under `ui.disable()`; `string_list` already branches on `is_enabled()` |
| Copy to clipboard | egui (Ctrl+C -> `Event::Copy` -> `ctx.copy_text`) | egui-winit | No overlay code needed |
| Model / dirty state | `WorkingFilter` (untouched) | - | Selection never produces a `RowAction` |

## Standard Stack

No new packages. Everything is in egui 0.36.1 already in `Cargo.lock` (eframe 0.36). No Package Legitimacy Audit needed (nothing to install).

| Library | Version | Purpose |
|---------|---------|---------|
| egui | 0.36.1 `[VERIFIED: Cargo.lock; source read in ~/.cargo/registry/src/*/egui-0.36.1]` | `Label::selectable`, `LabelSelectionState`, `Context::run_ui` for tests |

egui_kittest is NOT a dependency (`[dev-dependencies]`: assert_cmd, predicates, insta). Do not add it; the repo's existing in-crate tests drive `ctx.run_ui(RawInput, ..)` directly (e.g. `run_frame` in `src/overlay/rule_list.rs` tests ~2156, `Event::PointerButton` helpers ~1905, ~2137).

## Findings by question

### 1. Making `string_list` entries selectable (widgets.rs 514-537)
- Current code: `allocate_exact_size(.., Sense::hover())` for the row, then `ui.painter().galley(..)`. Painter galleys have no response, so nothing can be selected.
- egui `Label::new(WidgetText::Galley(galley)).selectable(true)`: `Label::layout_in_ui` (label.rs ~137-175) accepts a ready galley (`WidgetText::Galley`) and allocates exactly `galley.size()` with `Sense::click_and_drag()` minus focusable (selectable adds it; `FOCUSABLE` is explicitly removed so labels never take Tab focus and never enter `memory.focused()`). On draw it calls `LabelSelectionState::label_text_selection` (label.rs ~308-321), which handles cursor, drag, double-click word, triple-click line, selection highlight painted from `visuals.selection` (the skin's gold `rgba(200,162,90,70)`, src/skin/widgets.rs:1953-1954), and Ctrl+C copy via `got_copy_event` -> `copy_text` (label_text_selection.rs ~564, ~679). `[VERIFIED: egui source]`
- Pattern to use for each row: keep the row `allocate_exact_size(.., Sense::hover())` (for the whole-row hover tooltip as today), compute the text rect (`rect.min.x + 8.0`, vertically centred, width = galley width, capped by `text_w`), then
  `ui.scope_builder(UiBuilder::new().max_rect(text_rect), |ui| ui.add(egui::Label::new(WidgetText::Galley(galley)).selectable(true)))`. The galley is the existing `layout_job` result (max_rows 1, break_anywhere, `text_w` wide), so the text rect ends at least 12pt before the remove X rect (`x_rect.min.x - 12`); the X's 24x24 rect never overlaps the label. Galley text colour `pal::VALUE` is explicit in the job so no fallback-colour change.
- Hover tooltip on a cut entry stays: call `.on_hover_text(item)` on the label response too (egui shows tooltips for non-interactive-looking labels fine) and keep `on_disabled_hover_text` on the row response for the read-only case. Check no double tooltip appears (label over row both hovered): attach the tooltip to only one, preferably the row response as today, since the row is hovered through label `contains_pointer`; verify in the spike.
- Selected text is exactly the galley's `text()`: the cut entry copies the full entry because the layout job's text is the full string; only the *display* is elided with `…` (egui copies from `galley.text()`, which includes the job's full text). `[ASSUMED]` that copying a visually cut entry yields the full name (job text is full; overflow char is a display feature). Verify in the test with a very long name; if the elided char leaks into the copy, document and accept (the hover tooltip shows the full name).

### 2. Leftover-classes line (`class_picker`, body.rs ~2224-2240)
- It is `ui.label(RichText::new(c).font(regular(15.0)).color(pal::MUTED))` inside `ui.horizontal_wrapped`. In an enabled Ui this is already selectable (default `selectable_labels: true`, style.rs:1488; not overridden anywhere in this repo). Make it explicit with `egui::Label::new(rich).selectable(true)` so a future global style change cannot silently regress it, and keep `.on_hover_text("Not in config.json's class list; kept as written.")`.
- Wrapped horizontal layout with `Label` is handled by egui (layout_in_ui "wrapping horizontal" branch), unchanged.
- Read-only: same disabled-Ui problem as entries; same helper (section 3).
- Note: the leftover line has a sibling `widgets::remove_x_button` per name. In a disabled Ui it is inert already. Keep.

### 3. Where read-only comes from and the signal
- Economy rows: `economy_body` (rule_list.rs ~1268-1296) runs in `ui.scope(|ui| { ui.visuals_mut().disabled_alpha = ECONOMY_BODY_ALPHA; ui.disable(); ... conditions_group(...); style_section(...) })`. `locked_body` (picker-owned rule) reuses `economy_body`, so the same applies there. The drag-ghost at ~768 also `ui.disable()`s.
- `body_editable(id)` (rules.rs:1463) is true for economy blocks (false only for invalid-disabled blocks). So `BodyCtx.editable` is **not** the read-only signal for economy bodies; economy bodies use the full editable cards inside a disabled Ui, which is why quoted lists already render there. The `!ctx.editable` branch of `conditions_group` (body.rs ~503) is the invalid-disabled raw view and uses plain `egui::Label`s (raw_row at ~285-292: these are `ui.add(Label...)` in whatever Ui they are given, so selectable in an enabled Ui; not in scope per CONTEXT).
- Signal: `ui.is_enabled()` is already used by `string_list` (widgets.rs:504). No threading is needed: `quoted_list` and `class_picker` receive the same Ui. Do not add a parameter.
- Selection when `!ui.is_enabled()` needs a Ui that is enabled. egui cannot re-enable (ui.rs:1587-1592 comments, `add_enabled_ui` doc: "from within an already disabled Ui, the result will always be disabled"; `UiBuilder::new()` enabled = parent && !disabled). Options verified against source:
  1. **Recommended: fresh child via `egui::Ui::new`** (pub, ui.rs:108: `Ui::new(ctx: Context, id: Id, ui_builder: UiBuilder)`; starts with `enabled: true`, ui.rs:157). Build with `UiBuilder::new().layer_id(ui.layer_id()).max_rect(text_rect).layout(Layout::left_to_right(Align::Center))`, then `child.set_clip_rect(ui.clip_rect())` (otherwise rows scrolled out of an outer scroll area would still hit-test) and `child.set_opacity(<disabled alpha>)` so the text keeps today's dimmed look (the parent's `disable()` multiplied opacity by `visuals.disabled_alpha()` = `ECONOMY_BODY_ALPHA`; the fresh Ui does not). Read alpha from `ui.visuals().disabled_alpha()` of the parent before creating the child. Then add the selectable `Label`. Widget rect registered with `enabled: true` in the same layer, so hit-test, hover, I-beam and drag work, while every sibling control remains `enabled: false`.
  2. Alternative: do not disable the economy body at all; wrap each interactive control in `add_enabled_ui(false)`. Touches ~every control in `conditions_group`/`style_section`: large, risky. Rejected.
  3. Alternative: paint the text, register `ctx.create_widget` directly: `create_widget` is `pub(crate)` (context.rs:1247). Not available. Rejected.
- Risks of option 1 to check in the spike: (a) `Ui::new` loses the parent's scoped `Style` (spacing/visuals overrides): the new Ui takes `ctx.style()`; the skin sets visuals globally so `visuals.selection` is the gold one, fine; (b) id uniqueness: use `ui.id().with(("ff-sel", index))`-style ids so label widgets do not collide across rows; (c) `set_clip_rect` inside a `ScrollArea` (read-only lists are not capped, no inner scroll; but they sit in the outer rules scroll area).
- Because the text can be selected in read-only rows, be sure the I-beam shows there too (label_text_selection sets it on `response.hovered()`; the child is enabled so it works).

### 4. Interactions
- **Remove X:** separate 24x24 rect placed by `scope_builder(max_rect(x_rect))` after the label; no overlap with the text rect. Keep drawing order (label first, X after) so the X wins any overlap. A click on the label only places/clears a selection.
- **Scroll area (ff_scroll_area, 7 rows):** drag on a `click_and_drag` label takes priority over scroll-area drag-to-scroll; mouse wheel scrolling still works. egui's selection state deselects when a selection's primary/secondary label is not reached in a frame (e.g. scrolled out of view; `on_end_pass`, label_text_selection.rs ~212-245), so scrolling a selected entry away clears it; acceptable and no code needed.
- **Drag-reorder of rules:** `draw_row` registers the row as `Sense::click()` and the reorder handle separately (`ff_drag_handle`, rule_list.rs ~1490+); a drag only starts from `handle.drag_started()`. Entries live in the expanded body below, in a different rect, so no conflict. `drag_reorder` consumes only Escape (`consume_key`, drag_reorder.rs:344).
- **Single-click on label inside a clickable parent:** the expanded body is not part of the row's `Sense::click()` rect, so no extra toggle. Verify in the test that the row stays expanded after click and drag-select.
- **Multi-entry selection:** `interaction.multi_widget_text_select` defaults true in egui, so drag across several rows selects several labels "for free" and Ctrl+C copies them joined by newline (is_in_same_column logic, label_text_selection.rs ~365+). CONTEXT allows this "only if free". It is free; do not disable it. If the spike shows odd cross-row behaviour with the row's `Sense::hover()` allocation, then set `ui.style_mut().interaction.multi_widget_text_select = false` locally in `string_list` (one entry at a time is the contract).

### 5. Global `selectable_labels`
No `selectable_labels` / `multi_widget_text_select` / `Interaction` style override anywhere under `src/` or `tests/` (grep). Defaults apply: selectable true. Tooltips (`Response::on_hover_text`) force `selectable_labels = false` inside tooltips (egui tooltip.rs:148), irrelevant here. The one explicit `.selectable(false)` is at widgets.rs:138 (a different widget). Still use explicit `.selectable(true)` on the two new labels.

### 6. Ctrl+C / Ctrl+V gating
- Ctrl+V picker (app.rs ~4490-4505): gated on `self.visibility != Hidden && !self.is_shot() && ctx.memory(|m| m.focused().is_none())`, then reads the first `Event::Paste`. Selectable labels never take keyboard focus (`Sense::FOCUSABLE` removed, label.rs ~158), so a selection does NOT make `focused()` `Some`. Ctrl+V therefore still opens the picker with a selection alive; unchanged behaviour. The spec requires "a selection alone must not count as a focused text field": satisfied by egui design; add a test asserting `memory.focused().is_none()` after selecting.
- Ctrl+C: egui-winit turns Ctrl+C into `Event::Copy`; the label state sees `got_copy_event` and calls `copy_text`, which becomes an `OutputCommand::CopyText` / `PlatformOutput` command. The only places in the repo that touch `Event::Copy` are the hotkey-capture mode (`app.rs:3247`, takes Key/Text/Copy/Cut/Paste/Ime events only while `self.capture.is_some()`, which is desired) and `chord.rs` (recognises Ctrl+C as a *reserved chord* for hotkey validation, 691-740/1232-1248). No `consume_key`/`consume_shortcut` of C or Copy anywhere (the only `consume_key` calls are Escape: config_view.rs:1043, drag_reorder.rs:344, rule_list.rs:588). So Ctrl+C is not swallowed outside capture mode. `[VERIFIED: grep]`
- While a text field has focus, Ctrl+C is handled by TextEdit (copies its own selection) and the label state is cleared by egui when the pointer pressed elsewhere; no change.
- Pick chord (`Ctrl+Shift+F`, global) sends its own Ctrl+C to the *game*, not to the overlay; unrelated.
- Escape: popups/picker handle Escape; label selection has no Escape handling, so no conflict.
- Check that context-menu Copy is "egui's context menu" per CONTEXT: egui 0.36 label selection has a context menu? `[ASSUMED]` There is a right-click menu in `LabelSelectionState` in recent egui (`on_label` ... "Copy" via `response.context_menu`)? I did not find it in the sections read. Treat the context menu as optional; Ctrl+C is the contract. If a right-click Copy is wanted and missing, do NOT hand-roll a menu: mark as not provided by egui and note it in the summary (open question 1).

### 7. Dirty / unapplied state
Selection state lives in the egui context plugin (`LabelSelectionState`, keyed by viewport id), not in `WorkingFilter` or `ListUi`. The label code path emits no `RowAction`, never touches `ListUi` (`draft`, `pending`, `expanded`) and never calls `ctx.request_repaint` beyond egui's own. `unapplied` is derived from the model diff, so selection cannot mark anything dirty. A selection change does request a repaint frame (harmless). Tests should assert the model text and `actions` are unchanged and `is_unapplied()` (whatever the existing predicate is called in `rules.rs`/`app.rs`) stays false.

### 8. Testing approach
- Harness: `egui::Context::run_ui(RawInput, |ui| ..)` per frame, as in rule_list.rs tests (`run_frame` ~2156; pointer event helpers ~1905, ~2137, ~2770). Pattern for a new test (in `src/overlay/widgets.rs` or `body.rs` `#[cfg(test)]`):
  1. Frame 1: lay out `string_list(ui, "t", &items, "hint", 7)` once to learn the entry rect (use the returned `Response`s or a known row y: first row at `ui` top + 8.0 x offset, `ROW_H = 28.0`).
  2. Frames: `Event::PointerMoved(p0)`, `PointerButton{pressed:true}`, `PointerMoved(p1)` across the text, `PointerButton{pressed:false}`; each as a separate `run_ui` frame (egui needs a frame between press and drag to start `is_dragging`).
  3. Final frame: `Event::Copy`; then read the copied text from the frame's `FullOutput`: `full_output.platform_output.commands` containing `OutputCommand::CopyText(s)` (egui 0.36: `PlatformOutput::commands`). In this repo's tests `run_ui(..)` returns a value with `.drop_without_applying_deltas()` (rule_list.rs:2169); capture `platform_output` before dropping, or use `ctx.run(...)` returning `FullOutput`. `[ASSUMED]` exact accessor; confirm with the local compiler.
  4. Assert: copied text equals the entry (or the dragged substring), `ctx.memory(|m| m.focused()).is_none()`, the returned `ChipListOutcome` has no `removed`/`added`, and for the body-level test that `actions` is empty and the document text is byte-identical.
- Read-only variant: wrap the same call in `ui.disable()` (as `economy_body` does) and assert the identical copy result; also assert a control probe stays inert (the remove X in the disabled Ui reports no click when pressed over it, the add field never gets focus: `ctx.memory(|m| m.focused().is_none())`).
- Spike test first: a failing-first test "disabled Ui, plain selectable Label -> no copy" documents the egui behaviour; then the helper makes the read-only variant pass. This pins the reason for the workaround against future egui upgrades.
- Regression test for CONTEXT's "never marks anything unapplied": use the existing `body.rs` render test rigs (e.g. around ~5866 `editable: true` BodyCtx construction) with an economy-style row and a user row.
- Screenshot mode: `cargo run --bin ff -- --screenshot out.png --tab rules --expand <n>` (user rule with a BaseType list) and `--expand-economy <n>` (read-only economy rule; flag exists, screenshot.rs:87, app.rs:1565) verify layout parity (text position, dimming, X placement unchanged). They render once with no pointer, so a *selection* highlight and I-beam cannot be shown. Adding a debug-only `--select-text` flag would need injected pointer events across two frames in the one-shot renderer; not worth it (screenshot code is `#[cfg(debug_assertions)]`, the doc table in CLAUDE.md would need another flag entry). Recommendation: no new flag; rely on the unit tests for behaviour and on the two existing flags for the unchanged-look check. Mark the live selection/I-beam check as a manual validation item (numbered list per the user's memory preference): (1) drag-select an entry in a user rule, Ctrl+C, paste into the Add field; (2) same in an economy rule; (3) Ctrl+V with a selection still opens the picker; (4) selecting leaves the "Unapplied changes" indicator off; (5) the remove X still works and the I-beam is not shown over it.

## Architecture Patterns

### Pattern: selectable text in a read-only Ui
```rust
// widgets.rs (sketch; confirm field/method names against the compiler)
/// Selectable, copyable text. In a disabled Ui (a read-only economy rule) only this text is
/// drawn in a fresh enabled Ui in the same layer, so selection works and nothing else does.
pub fn selectable_text(ui: &mut egui::Ui, id: egui::Id, rect: egui::Rect,
                       galley: std::sync::Arc<egui::Galley>) -> egui::Response {
    let label = egui::Label::new(egui::WidgetText::Galley(galley)).selectable(true);
    if ui.is_enabled() {
        return ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| ui.add(label)).inner;
    }
    let alpha = ui.visuals().disabled_alpha();
    let mut child = egui::Ui::new(
        ui.ctx().clone(),
        id,
        egui::UiBuilder::new().layer_id(ui.layer_id()).max_rect(rect),
    );
    child.set_clip_rect(ui.clip_rect());
    child.set_opacity(alpha);
    child.add(label)
}
```
Source for the semantics: egui-0.36.1 `src/widgets/label.rs`, `src/text_selection/label_text_selection.rs`, `src/hit_test.rs:130`, `src/ui.rs:108,491`.

### Anti-patterns
- Do not hand-roll selection (own galley cursor math, own clipboard calls): `LabelSelectionState` does it.
- Do not add `Sense::click_and_drag()` row widgets that overlap the remove X.
- Do not change `body_editable` or `BodyCtx` for this phase; the model stays untouched.
- Do not replace `ui.disable()` for economy bodies.

## Don't Hand-Roll

| Problem | Don't Build | Use Instead | Why |
|---------|-------------|-------------|-----|
| Text selection / copy | Custom hit-testing, cursor math, `ctx.copy_text` calls | `egui::Label::selectable(true)` | Handles drag, word/line select, highlight, Ctrl+C, deselect on scroll |
| Re-enabling inside a disabled Ui | Hacks mutating `Ui::enabled` | Fresh `egui::Ui::new` child for the label only | `enabled` is private; disable is one-way |
| Selection colour | Custom colours | Existing `visuals.selection` in the skin | Matches text fields |

## Common Pitfalls

### Pitfall 1: Selection silently dead in economy rows
**Goes wrong:** label drawn in the disabled Ui shows no I-beam and ignores drags.
**Why:** hit test strips CLICK/DRAG for disabled widgets; HOVERED only set when enabled.
**Avoid:** fresh enabled child for the label (above); test the disabled variant explicitly.

### Pitfall 2: Dimming changes
**Goes wrong:** the enabled child draws at full opacity, so economy names look brighter than the rest.
**Avoid:** `child.set_opacity(parent.visuals().disabled_alpha())`; compare `--expand-economy` screenshots before/after.

### Pitfall 3: Hover tooltip doubled or lost
**Goes wrong:** label and row both show tooltips, or the read-only tooltip (`on_disabled_hover_text`) is lost because the label under the row is enabled.
**Avoid:** one owner of the tooltip (the label response, `on_hover_text`, works in both enabled and fresh-enabled child); remove the row-level tooltips or keep them only for the part of the row not covered by the label. Check in the spike.

### Pitfall 4: Label rect overlapping the remove X
**Avoid:** label rect width = min(galley width, text_w) with text_w already ending 12pt before the X rect.

### Pitfall 5: Clipping
**Goes wrong:** the fresh Ui has the layer's full clip rect; entries scrolled out of the outer scroll area remain hit-testable.
**Avoid:** `set_clip_rect(ui.clip_rect())`.

### Pitfall 6: Widget id collisions
**Avoid:** per-entry ids from `id.with(("sel", index))` (and include the item text if the list can reorder).

### Pitfall 7: Selection in a rewritten galley
`label_text_selection` modifies the painted galley colours for the selected range; the layout job must stay stable between frames (same text, width) or the selection resets. Rebuild identically each frame (it already is).

## Runtime State Inventory
Not a rename/refactor phase. Omitted. No stored data, services, OS state, secrets or build artifacts are affected.

## Environment Availability
No external dependencies beyond the Rust toolchain (`rust-toolchain.toml`, nightly) already used by the project. `cargo test` is the harness. Windows-only features are not exercised by these tests.

## Validation Architecture

### Test Framework
| Property | Value |
|----------|-------|
| Framework | Rust built-in tests (`cargo test`), egui `Context::run_ui` with hand-built `RawInput` (no egui_kittest) |
| Config file | none (Cargo.toml) |
| Quick run command | `cargo test --lib widgets` / `cargo test --lib body` |
| Full suite command | `cargo test --locked` |

### Phase Requirements -> Test Map
| Req ID | Behavior | Test Type | Automated Command | File Exists? |
|--------|----------|-----------|-------------------|-------------|
| UI-01 | Drag-select + Ctrl+C on a `string_list` entry copies its text (editable Ui) | unit | `cargo test --lib string_list_selection` | Wave 0 (new test in widgets.rs) |
| UI-01 | Same in a disabled Ui (economy) | unit | `cargo test --lib string_list_selection_read_only` | Wave 0 |
| UI-01 | Leftover class label selectable, editable and read-only | unit | `cargo test --lib leftover_classes_selectable` | Wave 0 (body.rs) |
| UI-01 | Selecting changes no actions / document / unapplied state / focus | unit | `cargo test --lib selecting_does_not_edit` | Wave 0 |
| UI-01 | Remove X and add field still work (editable) and stay inert (read-only) | unit | `cargo test --lib string_list` | partially existing |
| UI-01 | Layout/dimming unchanged | manual screenshot | `cargo run --bin ff -- --screenshot <png> --expand-economy <n>` (temp `FERRISFILTER_HOME`/`GAME_DIR`) | existing flags |

### Sampling Rate
- Per task commit: `cargo test --lib widgets body rule_list`
- Per wave merge / phase gate: `cargo test --locked` plus `cargo clippy` / `cargo fmt --check` as the repo does.

### Wave 0 Gaps
- [ ] Spike test proving selection fails in a disabled Ui with a plain Label and works with the fresh-child helper.
- [ ] Pointer-drag + `Event::Copy` helper that returns copied text (`PlatformOutput` commands).

## Security Domain

| ASVS Category | Applies | Control |
|---------------|---------|---------|
| V5 Input Validation | No new input (read-only text) | none |
| Others | No | - |

Clipboard: copying only writes the user-selected on-screen text. Nothing is parsed or executed on copy. No threat patterns added. `security_enforcement` not changed by this phase.

## Assumptions Log

| # | Claim | Section | Risk if Wrong |
|---|-------|---------|---------------|
| A1 | Copying a visually elided entry yields the full text, not the `…` | 1 | Copy of a long name is truncated; fall back to documenting hover tooltip |
| A2 | egui 0.36.1 shows no built-in right-click "Copy" menu for label selection; CONTEXT mentions "egui context menu" | 6 | If it exists, nothing to do; if not, Ctrl+C is the only path (open question 1) |
| A3 | `PlatformOutput.commands` / `OutputCommand::CopyText` accessor names in 0.36.1 | 8 | Compile-time fix only |
| A4 | `Ui::new` fresh child in the same layer hit-tests correctly under the parent's scroll areas | 3 | Spike test fails -> fall back to showing the rule's names as text-only without selection (not acceptable) or restructure disable; escalate |
| A5 | Multi-entry drag selection works "for free" and copies newline-joined text | 4 | Disable via `multi_widget_text_select = false` locally |

## Open Questions

1. **Context-menu copy**
   - Known: Ctrl+C copy is built in. CONTEXT says "Ctrl+C or the egui context menu copies".
   - Unclear: whether egui 0.36.1's label selection offers a right-click menu (grep `context_menu` in `text_selection/`; I did not confirm).
   - Recommendation: planner adds a 2-minute check task; if absent, ship Ctrl+C only and say so in the summary (no hand-rolled menu, no new UI per UI-SPEC "no copy button").
2. **Tooltip owner** (Pitfall 3): decide in the spike.

## Sources

### Primary (HIGH)
- egui 0.36.1 source in `~/.cargo/registry/src/index.crates.io-*/egui-0.36.1/src`: `widgets/label.rs` (selectable, sense), `text_selection/label_text_selection.rs` (hover/cursor, drag, copy, deselect), `text_selection/text_cursor_state.rs` (pointer_interaction), `hit_test.rs:130-137`, `context.rs:1247-1560` (flags only when enabled), `ui.rs:108,157,228,470-499,1587-1625`, `style.rs:937,1488`, `containers/tooltip.rs:148`.
- Repo: `src/overlay/widgets.rs:490-556`, `src/overlay/body.rs` (quoted_list ~2117, class_picker ~2197, list_control ~2212, conditions_group ~463, add_enabled_ui 3146/3309/3323), `src/overlay/rule_list.rs` (economy_body ~1268, draw_row ~1490), `src/overlay/app.rs` (paste gate ~4490, capture ~3200-3260), `src/skin/widgets.rs:1944-1960` (selection visuals), `src/overlay/rules.rs:1463` (body_editable), grep for `selectable_labels|consume_key|Event::Copy`.

### Tertiary (LOW)
- Assumptions A1-A5 above (not yet exercised in code).

## Metadata

**Confidence breakdown:**
- Disabled-Ui breaks selection: HIGH (source-read, multiple points)
- Fresh enabled child workaround: MEDIUM (reasoned from source; needs spike)
- Keyboard gating (Ctrl+C / Ctrl+V): HIGH
- Test harness approach: MEDIUM (accessor names to confirm)

**Research date:** 2026-12-11
**Valid until:** until egui is upgraded from 0.36.1 (pin in Cargo.lock)

## Project Constraints (from CLAUDE.md)
- Overlay UI "not texty": no new captions or tooltips; keep PoE2 skin look.
- Economy rows stay read-only: no clicks, drags, focus, keys, pickers or popups on controls other than the selectable text.
- Agents add no CHANGELOG entries during a milestone; do not edit README.md / CHANGELOG.md; a bug introduced and fixed inside the milestone is never mentioned outside `.planning/`.
- Tests that spawn the overlay must pin `FERRISFILTER_HOME` / `FERRISFILTER_GAME_DIR` (isolation_guard); screenshot mode needs both under a temp folder; lib tests never resolve the real folder.
- Screenshot flags are debug-only; adding a flag requires updating the CLAUDE.md flag list (not recommended here).
- Hand manual checks over as a numbered list (user memory); docs wrapped at 70 chars (README/CHANGELOG only).
