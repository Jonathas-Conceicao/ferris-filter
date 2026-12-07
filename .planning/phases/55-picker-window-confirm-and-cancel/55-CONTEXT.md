# Phase 55: Picker Window, Confirm and Cancel - Context

**Gathered:** 2026-12-06
**Status:** Ready for planning

<domain>
## Phase Boundary

The picker UI and the full flow: a pick reveals the overlay on RULES with the pending `Picked:` rule,
opens the picker (centred viewport, or the docked-window fallback per `51-SPIKE.md`), chips edit the
rule live, Confirm = the normal Apply + in-game reload, Cancel restores the document byte-exactly.
Wires Phase 52's model, Phase 53's capture and Phase 54's icons together. Screenshot-mode support.
Removes the Phase 51 spike flag.

</domain>

<decisions>
## Implementation Decisions

### Host
- Per `51-SPIKE.md`: GO → immediate viewport centred on the game (physical-pixel `SetWindowPos`),
  shown without activation, no taskbar entry, overlay revealed first; NO-GO → a centred panel inside
  the docked window. The view is written against `&mut Ui` either way.
- Escape / Enter act only while the picker has focus. The window's close = Cancel.

### Layout
- Header: the item icon (fallback icon when missing) at the left, then the item name in its rarity
  colour and the base below it.
- Body: one row per applicable entry, `Label   current stage`; left-click = one stage looser,
  right-click = one stage stricter (Phase 52 model). Rarity row = operator dropdown + rarity dropdown
  (default `==` + the item's rarity).
- Bottom: the style picker (all `styles.json` styles in file order, default `unchanged`), the editable
  name (`Picked: <base>`), a one-line plain-English summary of the rule, then Confirm and Cancel.
- Game skin throughout (`src/skin/`), no walls of text (standing explanations are tooltips).

### RULES list during a pick
- The overlay shows the RULES tab scrolled to the top; the picked rule is the first row and is
  EXPANDED (author), every other rule collapsed. While the picker is open the rule's controls are
  read-only (the picker owns them), like the economy rows' disabled body.
- Cancel restores the previous tab, expansion and scroll position.

### Confirm / Cancel / interplay
- Confirm closes the picker and runs the existing `run_apply` (all pending edits, all or none) + the
  in-game reload under the existing setting. Disabled with the reason (tooltip) for a rule with no
  conditions or when Apply would be refused (preflight on open and on each change). Its tooltip names
  other pending edits (`Also applies 3 other changes`). A refused Apply keeps the picker open with the
  reason; the File changed on disk popup sits above the picker.
- Cancel (button, Escape, close) deletes only the picked rule (whole `# ff:group` run); document
  byte-identical to before the pick; other pending edits untouched.
- Show / hide chord while picking hides both windows and keeps the pick; showing brings the picker
  back. Only Cancel / Escape / close drop it.
- A new pick while one is open replaces the pending rule in one step. Revert, Reload, a filter switch
  or deleting the row end the session (no delete). Tray Quit and the Unapplied changes popup count the
  pending rule.
- Phase 53's temporary status-line summary is replaced by the picker.

### Screenshot mode
- `--picker <item-text-file>` (with the fixture icon pack via `FF_ITEM_ICONS` or the repo pack) renders
  the picker (and the RULES preview behind it); flags to set chip stages if cheap. Used for tests and
  README screenshots, and to show the fallback icon (an item whose base is not in the pack).

### Claude's Discretion
- Exact sizes, spacing, chip widget form (consistent with existing skin widgets), summary wording.

</decisions>

<code_context>
## Existing Code Insights

Read `.planning/research/ARCHITECTURE.md`, `PITFALLS.md` (#10, 12, 13, 20, 22, 29), `SUMMARY.md`,
and the Phase 51 / 52 / 53 / 54 SUMMARY files.

### Reusable Assets
- `src/skin/` widgets (dropdown, button, chip, popup), `src/overlay/rule_list.rs` (expansion, scroll),
  `apply_all.rs` (`run_apply`), `folder_dialog::keep_visible` pattern, `win.rs`, `screenshot.rs`.

</code_context>

<specifics>
## Specific Ideas

- Author: "the current rule being created should be expanded, the rest, collapsed".

</specifics>

<deferred>
## Deferred Ideas

None.

</deferred>

## Addendum from Phase 51 (spike verdict GO, see 51-SPIKE.md)

- Re-apply the tool-window (no taskbar / no Alt+Tab) extended style after EVERY show of the picker
  viewport; an egui `Visible(false)` / `Visible(true)` cycle drops `WS_EX_TOOLWINDOW` and sets
  `WS_EX_APPWINDOW`. Prefer never hiding / showing the picker through egui commands.
- Keep the root (docked) window shown while the picker is open: with the root hidden the picker
  repaints at ~8 fps (vs ~61). A pick that arrives while the overlay is hidden reveals the root first.
- Remove the debug `--spike-picker` flag (or absorb its useful Win32 wrappers) in this phase.
