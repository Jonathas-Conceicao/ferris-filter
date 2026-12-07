---
phase: 55
slug: picker-window-confirm-and-cancel
status: approved
reviewed_at: 2026-12-06
shadcn_initialized: false
preset: none
created: 2026-12-06
---

# Phase 55 — UI Design Contract

> Native Rust egui overlay with the custom PoE2 skin (`src/skin/`). No CSS, no web library.
> "pt" = egui points. Autonomous run: every open question was answered from CONTEXT.md,
> 51-SPIKE.md, CLAUDE.md and the code; each decision carries its source or rationale.
> Where this file and an existing skin constant differ, the existing code wins.

Requirements: PWIN-01..06. The picker view is one function written against `&mut Ui`
(host-agnostic: viewport per the GO spike, docked-panel fallback on NO-GO).

---

## Design System

| Property | Value |
|----------|-------|
| Tool | none (not a web app; shadcn gate not applicable) |
| Preset | not applicable |
| Component library | none; in-house `src/skin/` (`ff_*` widgets, `skin::popup`, `skin::editor`, `skin::item_icon`) |
| Icon library | Phase 54 item icons via `paint_item_icon(ui, rect, &ItemIcons, &mut IconCache, base, class)` (returns true when a real icon was drawn; else the built-in fallback tile). Game art in `assets/poe2/` for chrome |
| Font | Fontin SmallCaps (headings, buttons) / Fontin Regular (body) via `src/skin/fonts.rs` |

---

## Window

| Property | Value | Source / rationale |
|----------|-------|--------------------|
| Host | Immediate viewport, centred on the game's monitor work area (physical-pixel `SetWindowPos`, twice for WM_DPICHANGED), shown without activation (`SW_SHOWNOACTIVATE`), tool window (no taskbar, no Alt+Tab), topmost | 51-SPIKE GO |
| Fallback host | Centred panel inside the docked 660pt window, same contents, same size clamped to the window | 51-SPIKE NO-GO path |
| Size | **520 x 560 pt** (logical; converted to physical with the monitor scale). Fixed, not resizable, no OS frame; skin frame painted by `ff_frame` | Spike measured 520x420; 9 chips + header + footer need ~540 |
| Overflow | Body region scrolls (game scrollbar) when the chips exceed the body height; header and footer never scroll | |
| Root window | Stays shown and docked while the picker is open (a hidden root drops the picker to ~8 fps). A pick arriving while hidden reveals the root first | 51 addendum |
| Style re-apply | `WS_EX_TOOLWINDOW` set / `WS_EX_APPWINDOW` clear after EVERY show and on every new HWND; hide/show only with raw `SW_HIDE` / `SW_SHOWNOACTIVATE`, never egui `Visible` commands | 51 addendum |
| Show/hide chord | Hides root and picker together (raw `SW_HIDE`), keeps the pick; showing restores both. Only Cancel / Escape / close drop the pick | CONTEXT |
| Title (accessible name, no visible OS title) | `Pick item` | |

### Focus and activation

- The picker is shown non-activated, so the game keeps keyboard focus and the in-game
  reload keeps working. It takes focus only on a click inside it (needed for the name field).
- Escape / Enter act ONLY while the picker viewport has focus (`ctx.input` of the picker
  viewport; never a global key hook). With the game focused they reach the game.
- The picker never steals focus back after a click-away; clicking the game returns focus
  to it and the picker stays open on top.
- Window close (the skin close button, the OS close request) = Cancel.

---

## Layout (top to bottom, inside the 520 x 560 frame)

Outer padding 16pt from the frame's inner edge. Regions separated by a 16pt gap; 8pt gap
between rows inside a region.

| # | Region | Height | Contents |
|---|--------|--------|----------|
| 1 | Header | 72pt | Icon box 64 x 64 pt at the left (aspect-fit, `paint_item_icon`, fallback tile when the base is not in the pack or the pack is missing). 12pt gap. Right of it, two lines: item name (Fontin SmallCaps 20pt, rarity colour, one line, cut with an ellipsis, full text on hover); base type below (Fontin Regular 14pt, `pal::MUTED`, `item.display_base()`; omitted when equal to the name). Close button (`ff_close`) top right. |
| 2 | Body | flexible (scrolls) | One `ff_row`-style row per applicable chip, in `ENTRIES` order, in a `pal::ROW_EVEN` frame (inner margin 8pt). Row height 34pt (`ROW_HEIGHT`). Left: label (`LABEL_COL_W` 128pt, `pal::LABEL`). Right: the chip (see below). The Rarity row comes first when `rarity_available()`. |
| 3 | Footer | 160pt | In order: Style row, Name row, summary line, then buttons row (each 34pt, 8pt gaps). The inline `Not applied:` line, when shown, replaces the summary line in the same 34pt slot (no added height). |

### Rarity row

Operator dropdown (88pt wide: `==`, `>=`, `<=`, and a leading `Any` entry = no Rarity line,
shown for `set_rarity_op(None)`) then 12pt gap then rarity dropdown (the four
`ItemRarity::FILTER_RARITIES`, 140pt). Default `==` + the item's rarity. Picking a rarity
the item is not is allowed (`set_rarity_value` decides). Row is absent for classes without
Rarity pickers (Quest Items, `rarity_available() == false`). Dropdowns via `ff_dropdown`.

### Chip widget (one per `Chip`)

- A single button-like control filling the control column (`CONTROL_WIDTH` 252pt, height 30pt,
  the `KEYBIND_HEIGHT` plate look so it reads as "click to change"), caption = the current
  `Stage::label()`, centred, `Fontin Regular 14pt`.
- Caption colours: stage on = `pal::VALUE`; stage `Off` = `pal::DISABLED` with the caption
  `off`; hovered = plate hover art. The ladder position is also drawn as small pips under
  the caption: none (decision: not drawn, keeps it "not texty"; the caption is enough).
- **Left click = `advance` (one stage looser); right click = `retreat` (one stage stricter).**
  Middle click / drag do nothing. The pending rule updates in the same frame (live sync into
  the RULES row behind).
- Tooltip (all chips): `Click: looser. Right-click: stricter.` Chips whose stage is `Off`
  and chips at the strictest stage still show the same tooltip (no per-state text).
- Chip with a single-stage ladder (only `Off`/one stage) is drawn disabled (`pal::DISABLED`),
  no tooltip.
- Wrapping: long captions (Base lists) are cut with an ellipsis; full text on hover appended
  after the tooltip.
- Accessible label: `<Label>: <stage>`.

### Footer controls

| Row | Control | Spec |
|-----|---------|------|
| Style | Label `Style`; `ff_dropdown` listing every `styles.json` style in file order (pending Config styles, same set as the RULES style picker minus Custom), default `unchanged` (`DEFAULT_STYLE`). Each entry carries its minimap-icon chip like the RULES picker if that helper exists, else text only. | `set_style` |
| Name | Label `Name`; `ff_text_field_ex`, default `Picked: <base>` (`default_name`), max the filter's usual name length; empty = no `# ff:name` (allowed). Enter inside the field only commits the field (does NOT confirm). | `set_name` |
| Summary | One line, `pal::MUTED`, Fontin Regular 14pt, cut with an ellipsis, full text on hover. Text = `RuleSpec::summary()` (see Copywriting). | |
| Buttons | Right-aligned: `Cancel` then `Confirm` at the far right (game button 3-slice, `ff_button`, min width 120pt, 12pt gap). Confirm is the primary (focused for Enter). | |

---

## Spacing Scale

Declared values (multiples of 4): 4 (icon gap, row item spacing), 8 (row inner margin,
row gap), 12 (inline gaps between paired controls, an existing skin gap), 16 (window padding,
region gap), 24, 32, 48, 64 (icon box 64pt).

Exceptions, all inherited skin constants, not new: `ROW_HEIGHT` 34, `KEYBIND_HEIGHT` 30,
`CONTROL_WIDTH` 252, `LABEL_COL_W` 128, `FIELD_GAP` 10, `SCROLLBAR_WIDTH` 14.

---

## Typography

Existing Fontin roles only; four sizes, two weights (SmallCaps for display, Regular for body).

| Role | Size | Font | Line height |
|------|------|------|-------------|
| Item name | 20pt | Fontin SmallCaps | 1.2 |
| Heading / button caption | 16pt | Fontin SmallCaps (existing `ff_button` caption) | 1.2 |
| Body (labels, chips, summary, base type) | 14pt | Fontin Regular | 1.4 (egui row height) |
| Hint / status | 12pt | Fontin Regular | 1.4 (inline error line only) |

---

## Color

Existing palette only (`src/skin/palette.rs`), no tier (Dracula) colours here.

| Role | Value | Usage |
|------|-------|-------|
| Dominant | `pal::GROUND` / `pal::PANEL` frame ground | Window background |
| Secondary | `pal::ROW_EVEN` | Body row frame |
| Text | `pal::VALUE` (values), `pal::LABEL` (row labels), `pal::MUTED` (base line, summary), `pal::DISABLED` (off / disabled chips) |
| Accent | `pal::GOLD` / `pal::HEADING` | Focus ring on the Confirm button, hover ring on chips, the dropdown selection. Nothing else |
| Warning | `pal::WARN` | Inline refusal line (Apply refused, preflight reason), Confirm tooltip stays plain |
| Error | `pal::ERROR` | Inline line when the refusal is an error (file unreadable); Cancel is NOT red (it only removes the pending rule, no data lost) |
| Destructive | none | No destructive action (Cancel restores the document) |

Rarity colours of the item name are the game's native values. They are not in the palette
today, so this phase adds ONE small constant set `pal::RARITY_*` (justified: the header
must read like the game tooltip): Normal `200 200 200`, Magic `136 136 255`, Rare
`255 255 119`, Unique `175 96 37`, Currency `170 158 130`, Gem `27 162 155`. They are used
only for the item-name text.

Accent reserved for: Confirm focus ring, chip hover ring, dropdown selection highlight.

---

## Copywriting Contract

| Element | Copy |
|---------|------|
| Confirm button | `Confirm` |
| Confirm tooltip, enabled | `Adds the rule, applies the filter and reloads it in game.` With other pending edits, append on a second line: `Also applies N other changes` (`1 other change` when N = 1). With the reload setting off, the first sentence ends `...applies the filter.` |
| Confirm tooltip, disabled, no conditions | `The rule has no conditions: turn on at least one chip.` (`NO_CONDITIONS_REASON`) |
| Confirm tooltip, disabled, Apply would be refused | `Apply is blocked: <reason from preflight>` (the existing Apply refusal text, e.g. the grammar-gate or tier-cutoff message) |
| Cancel button | `Cancel` |
| Cancel tooltip | `Removes the picked rule. Everything else stays as it was.` |
| Close button tooltip | `Cancel` |
| Chip tooltip | `Click: looser. Right-click: stricter.` |
| Off stage caption | `off` |
| Rarity operator dropdown | `==`, `>=`, `<=`, `Any` |
| Name field hint (empty) | `Rule name` |
| Summary line | `RuleSpec::summary()` verbatim: conditions joined by `, ` (for example `Class == "Body Armours", ItemLevel >= 65, Defences: Full AR or AR/ES`), or `Matches every item` when empty. No lead-in word. Prefixed on screen by nothing (not texty) |
| Empty state (no item parsed / session lost) | Not shown: the picker only opens with a parsed item. If the session is lost while open (row deleted, Reload, Revert, filter switch, new filter) the picker closes silently and the status line says `Pick ended` (info) |
| Error state, Apply refused | Inline line above the buttons in `pal::WARN`, picker stays open: `Not applied: <reason>.` (e.g. `Not applied: the filter changed on disk.`). The File changed on disk popup opens ABOVE the picker, which stays under it |
| Error state, apply failed | Same inline line in `pal::ERROR`: `Not applied: <error>.` |
| Success | Picker closes; shared status line shows the normal Apply outcome (`Reloaded in game` etc.) |
| Primary CTA | `Confirm` (verb only: the noun is the rule shown above it) |
| Destructive confirmation | none (Cancel does not ask; it is undoable by picking again) |

No sentence longer than one line on screen; all explanations live in tooltips.

---

## Interaction Contract

### Open (PWIN-01)

1. Pick arrives (`poll_pick` success): reveal the root if hidden, select the RULES tab,
   scroll to top, create the pending `Picked:` rule via `PickSession::start`, expand it
   (all other rows collapsed, section folds as saved), open the picker viewport centred on
   the game's monitor, non-activated.
2. Preflight runs on open and after every change: `confirmable()` and the Apply preflight
   decide the Confirm state (disabled keeps a tooltip with the reason).
3. Phase 53's temporary status summary (`Copied <Class> item`) is replaced by the picker
   and not shown any more.

### RULES list while picking (CONTEXT)

- The pending rule is the first row, EXPANDED; every other rule collapsed. The pending rule's
  controls are read-only (drawn disabled in a disabled `Ui`, like the economy rows): the picker owns them.
- The rest of the list stays usable (scroll, expand other rows) except actions aimed at the
  pending rule; the previous tab, expansion and scroll position are restored by Cancel only.
- Deleting the pending row (if reachable), Revert, Reload, a filter switch end the session
  without deleting (no second delete).

### Chips (PWIN-02)

Left click advance, right click retreat; the pending rule's block text and its RULES row
update in the same frame (`PickSession::sync`). Rarity dropdowns, Style, Name sync the same way.

### Confirm (PWIN-03)

- Click, or Enter while the picker has focus and the Confirm button is enabled, runs the
  existing `run_apply` (all pending edits, all or none) then the in-game reload under the
  existing setting.
- On success: picker closes, tab stays on RULES, the picked rule stays collapsed in place.
- On refusal: picker stays open, inline `Not applied: ...` line, no document change beyond
  the pending rule; the File changed on disk popup sits above the picker (stacking: popup,
  then picker).
- Enter while Confirm is disabled does nothing (no message).
- Enter inside the Name field only commits the field.

### Cancel (PWIN-04)

- Button, Escape (picker focused), the close button, or window close request.
- Deletes only the picked rule (whole `# ff:group` run); the document is byte-identical to
  before the pick; other pending edits untouched; previous tab, expansion, scroll restored;
  the picker closes; the status line says nothing (no event message).
- Escape closes a open dropdown first (dropdown consumes it); a second Escape cancels.

### New pick while open (PWIN-05)

A new successful pick replaces the pending rule in one step (one document edit, one
undo-free swap), re-targets the picker contents to the new item in place (same window, no
flicker, chips reset to their defaults). The old rule's chips are lost.

### Show / hide chord

Hides root and picker together, keeps the pick; showing restores both at the same spot.

### Tray Quit / Unapplied changes

The pending rule counts as an unapplied change; the Quit popup text is unchanged.

---

## Screenshot mode (PWIN-06, debug-only, compiled out of release)

- `--pick-item <item-text-file>`: parses the file (CRLF ok) with the built-in dictionary
  chain, opens the picker over the RULES preview, saves the PNG, exits. **Deviation from
  CONTEXT: the flag is `--pick-item`, not `--picker`**, because `--picker` already is the
  colour-picker screenshot flag.
- Icon pack: `FF_ITEM_ICONS` (fixture pack) else the repo pack. An item whose base is
  not in the pack shows the fallback tile (the screenshot used for the fallback case).
- Optional flags, cheap ones only: `--pick-stage <ENTRY>=<n>` (set a chip ladder position,
  repeatable, entry names as `EntryId` variants lower-cased), `--pick-style <name>`,
  `--pick-name <text>`, `--pick-error <text>` (shows the inline refusal line).
- The picker renders inside the screenshot frame as the docked-panel fallback host
  (no second OS window in screenshots), with the RULES tab behind it showing the pending rule expanded first.
- The Phase 51 `--spike-picker` flag, `spike_picker.rs` and its dispatch are removed
  (reusable `win.rs` wrappers kept).

---

## Registry Safety

| Registry | Blocks Used | Safety Gate |
|----------|-------------|-------------|
| shadcn official | none | not applicable |
| third-party | none | not applicable |

---

## Pre-Populated From

| Source | Decisions |
|--------|-----------|
| 55-CONTEXT.md | host, layout order, chip click semantics, RULES expansion, Confirm / Cancel rules, interplay |
| 51-SPIKE.md | viewport, non-activation, tool style re-apply, raw SW_* hide/show, root stays shown, centring |
| 52 code | `PickerState`, `RuleSpec::summary/confirmable`, `NO_CONDITIONS_REASON`, `DEFAULT_STYLE`, `PickSession` |
| 53 spec | status-line style, `poll_pick`, temporary summary replaced |
| 54 code | `paint_item_icon` signature and fallback |
| Author discretion (autonomous) | 520x560 size, 20/16/14/12 type, chip look, `Any` operator entry, inline refusal line, rarity colours, `--pick-*` flags |

---

## Checker Sign-Off

- [ ] Dimension 1 Copywriting: PASS
- [ ] Dimension 2 Visuals: PASS
- [ ] Dimension 3 Color: PASS
- [ ] Dimension 4 Typography: PASS
- [ ] Dimension 5 Spacing: PASS
- [ ] Dimension 6 Registry Safety: PASS

**Approval:** pending
