---
phase: 53
slug: pick-hotkey-and-capture
status: approved
reviewed_at: 2026-12-06
shadcn_initialized: false
preset: none
created: 2026-12-06
---

# Phase 53 — UI Design Contract

> Native Rust egui overlay with the custom PoE2 skin (`src/skin/`). No CSS, no web component
> library. "px" below means egui points. Autonomous run: every open question was answered
> from CONTEXT.md, CLAUDE.md and the existing code; sources are noted.

Rule for this phase: the new row is a **clone** of the existing `Show / hide overlay` row.
Nothing visual is invented. Where this file and `config_view.rs::show_overlay` differ for the
existing row, the existing code wins.

---

## Design System

| Property | Value |
|----------|-------|
| Tool | none (not a web app; shadcn gate not applicable) |
| Preset | not applicable |
| Component library | none; in-house `src/skin/widgets.rs` `ff_*` widgets over egui |
| Icon library | none for this phase (game art in `assets/poe2/`; keybind art `keybind_border` / `keybind_plate`) |
| Font | Fontin SmallCaps / Regular (`src/skin/fonts.rs`) |

---

## Spacing Scale

No new tokens. Reuse the existing constants exactly:

| Token | Value | Usage here |
|-------|-------|-----------|
| Row frame inner margin | 8px (`Margin::same(8)`) | Frame around the Overlay rows, fill `pal::ROW_EVEN` |
| `FIELD_GAP` | 10px | Item spacing inside the control column (existing exception, kept) |
| `ROW_HEIGHT` | 34px | `ff_row` height |
| `KEYBIND_HEIGHT` | 30px | Keybind button height; width = whole control column |

Layout: the two rows sit in ONE `ROW_EVEN` frame, stacked, the second directly under the first
with the frame's normal vertical item spacing (same as the Filter section's `item_spacing.y`
of 4px). Both buttons share the same right edge and width, so the columns line up.
Exceptions: 10px FIELD_GAP and 30px keybind height are existing skin values, not new.

---

## Typography

No new roles. The row label uses the same `ff_row` label style as `Show / hide overlay`; the
button caption uses `ff_keybind_button`'s existing font (Fontin). The status line keeps its
single one-line `StatusKind` style (cut with an ellipsis, full text on hover only when cut).
Sizes and weights come from `skin::fonts`; this phase adds none.

---

## Color

Existing palette only (`pal::*`); the Dracula tier colours are not used here.

| Role | Value | Usage |
|------|-------|-------|
| Dominant | existing window / panel ground | Window |
| Secondary | `pal::ROW_EVEN` | Overlay rows frame |
| Accent | existing gold `pal::HEADING` | Keybind caption while capturing (`HotkeyCaption::Capturing`) only |
| Rest | `pal::VALUE` | Keybind caption at rest |
| Warning | `pal::WARN` | Refused caption (`HotkeyCaption::Rejected`); status warning kind |
| Destructive | none in this phase | No destructive action |

Accent reserved for: the capturing caption (`Press a key…`, `Ctrl+Shift+…`). Refusal captions
(`Add Ctrl, Shift or Alt`, `Windows key not allowed`, `Reserved chord`, `Key not supported`,
and the new `Same as Show / hide` / `Same as Pick item`) use `pal::WARN`, exactly as today.

---

## Component Inventory

Reused as-is, no new widget:

- `ff_row` with label, `ff_keybind_button` (fallback `small_button` when `ctx.skin` is None),
  `heading_reset_button` on the Overlay heading.
- `ConfigViewCtx` gets a second keybind view (same shape as `HotkeyView`: `chord_text`,
  `caption`, `caption_kind`, `capturing`); `ConfigAction` gets
  `StartPickCapture` / `CancelPickCapture` (mirror of `StartHotkeyCapture` /
  `CancelHotkeyCapture`). `ConfigUi` gets `pick_button_rect` beside `hotkey_button_rect`
  (for screenshot / tests).

---

## Interaction Contract

### Overlay section layout

1. Row 1: `Show / hide overlay` (unchanged).
2. Row 2 (new): label `Pick item`. Decision: short, two words, matches the project's
   verb-noun row labels. Accessible label: `Pick item: <chord>`.
3. Default chord shown: `Ctrl+Shift+F`.

### Keybind button (row 2) behaviour = row 1

- Click starts capture; caption `Press a key…`, then the held modifiers (`Ctrl+Shift+…`),
  via the existing `chord.rs` caption function; gold while capturing.
- Click again, Escape, click elsewhere, tab switch, hiding the window, losing focus or a popup
  cancel it with no edit.
- Only one of the two rows captures at a time; starting one cancels the other.
- While capturing, no other control sees a key; a press of EITHER live chord (show/hide or
  pick) is taken as the captured chord, never as a toggle or a pick.
- Accepted chord becomes a pending Config edit (Config tab ` *`, unapplied indicator,
  Revert, Unapplied-changes popup). Capturing the currently applied chord again drops the edit.
- Refusals keep capturing and show the caption in `pal::WARN`:
  `Add Ctrl, Shift or Alt`, `Windows key not allowed`, `Reserved chord`, `Key not supported`
  (all existing, same `RejectReason::caption`), plus new **`Same as Show / hide`** when the
  captured chord equals the other row's effective (pending or applied) chord. Row 1 gets the
  mirror refusal **`Same as Pick item`**. Rationale: the chords must differ (CONTEXT).
  Paste chords stay refused as `Reserved chord`.
- Caption width: the new captions are no longer than `Add Ctrl, Shift or Alt`; truncate with
  an ellipsis if the column is narrow, as today.

### Reset to defaults (Overlay heading, single button)

- One button, restores BOTH chords (`Ctrl+Shift+Z` and `Ctrl+Shift+F`) as ONE pending edit,
  no popup, one Revert undoes it.
- Greyed only when both shown chords are already default (and neither was a start-up
  fallback); tooltip when greyed: existing `Already at the defaults.`.
- Enabled tooltip: `Reset to Ctrl+Shift+Z and Ctrl+Shift+F` (replaces `HOTKEY_RESET_TIP`).

### Tooltips (explanations live here, not on screen)

| Control | Tooltip |
|---------|---------|
| Pick item button, at rest | `System-wide while FerrisFilter runs, so other apps lose this chord. Click, then press a new combination.` |
| Pick item button, capturing | existing `HOTKEY_CAPTURE_TIP`: `Hold Ctrl, Shift or Alt and press a key. F1-F24 work alone. Esc cancels.` |
| Show / hide button, at rest | unchanged |
| Row label / button | If the settings fell back at start-up, the existing warning flow shows on the status line (see below) |

### Apply

- One Apply, unchanged shared bottom bar. Both chords are registered first, all or none, with
  rollback; if the OS refuses either, nothing is written. Refusal outcome (status line,
  warning): `<new> is in use by another app. <old> still works; nothing was applied.` (existing
  wording, naming the chord that failed). Success appends ` Pick item is now <chord>.` after
  the existing ` Show / hide is now <chord>.` form, for whichever chord changed. An Apply that
  changed only chords does not reload in game (existing rule).
- Tray tooltip names both live chords.

### Settings fallbacks (status line, existing warning path)

`pick_hotkey` invalid, reserved, no modifier, equal to `hotkey`, or owned by another app falls
back to `Ctrl+Shift+F` with a `warning:` that names the key (`pick_hotkey`); an unusable
`ff-settings.json` refuses an Apply carrying a chord edit. Same as `hotkey`.

### Pick press (no new window or popup in this phase)

All outcomes are one-line status messages. No popup, no toast, no sound.

Refusal gate `can_start_pick()`: no key is sent and the press is dropped silently (no
message, to avoid flicker) while a popup, drag, keybind capture, Apply / in-game reload,
another pick or no loaded filter is active. Exception: no loaded filter shows
`Load a filter first` once.

---

## Copywriting Contract

Status-line messages: short, game-like, one line, no trailing explanation (details go in the
hover text only when the line is cut). Kind in brackets. Chord text `<chord>` is the live
pick chord, e.g. `Ctrl+Shift+F`.

| Situation | Message | Kind |
|-----------|---------|------|
| Pressed with game not in front (other app) | `Path of Exile 2 isn't in front` | warning |
| Pressed while overlay / picker is in front | `Hover an item in game, then press <chord>` | info |
| Pick keys still held after the wait | `Release the pick keys, then press again` | warning |
| Ctrl+C copied nothing (no item, chat open, elevated game) | `Nothing copied` | warning |
| Clipboard text is not an item (non-English client, other text) | `Not an item` | warning |
| Success (temporary until Phase 55) | `Copied <Item Class> item`, e.g. `Copied Body Armours item` | ok |
| Success, Phase 52 parser merged | same line; Phase 55 replaces it with the picker | ok |
| Game lost focus while waiting | `Path of Exile 2 isn't in front` | warning |
| Pressed with no filter loaded | `Load a filter first` | info |
| Same chord captured | button caption `Same as Show / hide` / `Same as Pick item` | caption warn |

Notes:
- Priority: a pick message is an EVENT message (shows until the next edit or the next event),
  below nothing standing except unusable FerrisFilter folder and damaged markers, consistent
  with the existing status-line order.
- Hover text for `Nothing copied`: `No item under the cursor, chat is open, or the game runs as administrator.`
- Hover text for `Not an item`: `The copied text is not an English item. Set the game language to English.`
- Hover text for `Release the pick keys, then press again`: `The pick keys were still down, so no key was sent.`
- No ellipsis characters other than the existing `Press a key…` caption.

| Element | Copy |
|---------|------|
| Primary CTA | none (no button added; the control is the keybind button) |
| Empty state | not applicable |
| Error state | the rows above, each with its fix in its own text |
| Destructive confirmation | none; Reset is non-destructive (one revertible edit) |

---

## Screenshot mode (debug-only, compiled out of release)

- `--pick-hotkey <chord>` saved into the temp home's `ff-settings.json` before start-up,
  beside `--hotkey` (an unusable value shows the start-up fallback and its warning).
- `--capture-hotkey` stays the show / hide capture; add `--capture-pick-hotkey` opening Config
  with the Pick item button capturing. Both on at once is not valid (only one captures).

---

## Registry Safety

| Registry | Blocks Used | Safety Gate |
|----------|-------------|-------------|
| shadcn official | none | not applicable |
| third-party | none | not applicable |

---

## Pre-populated From

| Source | Decisions |
|--------|-----------|
| 53-CONTEXT.md | second row, same button / refusals / reserved list, single Reset restores both, system-wide tooltip, `Same as Show / hide`, status messages, debug `--pick-hotkey` |
| CLAUDE.md | keybind row look, capture cancel rules, Apply all-or-none chord rule, status-line contract |
| `config_view.rs` | exact row structure, colours by `HotkeyCaption`, tooltips, constants |
| Author discretion (autonomous) | label `Pick item`, message wording, `--capture-pick-hotkey`, silent drop of presses during gate |

---

## Checker Sign-Off

- [x] Dimension 1 Copywriting: PASS
- [x] Dimension 2 Visuals: PASS
- [x] Dimension 3 Color: PASS
- [x] Dimension 4 Typography: PASS
- [x] Dimension 5 Spacing: PASS
- [x] Dimension 6 Registry Safety: PASS

**Approval:** approved 2026-12-06 (gsd-ui-checker; Copywriting and Spacing FLAGs non-blocking: 10 pt `FIELD_GAP` and 34 pt row height are inherited skin constants, keep them)
