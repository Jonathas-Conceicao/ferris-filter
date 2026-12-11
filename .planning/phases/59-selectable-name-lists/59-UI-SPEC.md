---
phase: 59
slug: selectable-name-lists
status: approved
reviewed_at: 2026-12-11
shadcn_initialized: false
preset: none
created: 2026-12-11
---

# Phase 59 — UI Design Contract

> Tiny-surface phase: two kinds of text become selectable. No new
> visuals. Sources: 59-CONTEXT.md (locked), src/overlay/widgets.rs,
> src/overlay/body.rs, src/skin/widgets.rs.

---

## Design System

| Property | Value |
|----------|-------|
| Tool | none (Rust egui overlay, PoE2 skin in `src/skin/`) |
| Preset | not applicable |
| Component library | egui 0.36 + `src/skin/` widgets |
| Icon library | game art in `assets/poe2/` (no new icons) |
| Font | Fontin Regular via `regular(15.0)` (unchanged) |

---

## Spacing Scale

Unchanged, existing skin tokens. Quoted-list rows keep `ROW_H = 28.0`,
text inset 8.0 from the row's left, remove X rect 24x24 centred 14.0 from
the right edge, `item_spacing.y = 0.0` (`string_list`, widgets.rs).
Leftover-classes line keeps `horizontal_wrapped` with
`item_spacing = (4.0, 4.0)` (body.rs `class_picker`).

Exceptions: none. The selectable area of an entry is its existing text
rect; it must not overlap the 24x24 remove X.

---

## Typography

Unchanged. Entry and leftover-class text keep `regular(15.0)`, one row
(entries: `wrap.max_rows = 1`, `break_anywhere`, cut to the text width).
No new sizes or weights.

---

## Color

Unchanged text colours: entries `pal::VALUE` (`EC EA E4`), leftover
classes `pal::MUTED` (`A9 A2 8C`).

Selection colour is the one the skin's text fields already use: the
skin `egui::Visuals` set in `src/skin/widgets.rs` (~1953):
`selection.bg_fill = rgba(200,162,90,70)` (translucent gold) and
`selection.stroke = 1.0 GOLD (pal::GOLD, C8 A2 5A)`. Selectable text
must use these visuals (egui `Label::selectable` / text selection
honours `visuals.selection`); no custom selection colour.

Accent reserved for: unchanged. This phase adds no accent use beyond the
existing selection highlight.

---

## Interaction Contract

| Aspect | Contract |
|--------|----------|
| Cursor | I-beam (`CursorIcon::Text`) while hovering an entry's text or a leftover class; arrow elsewhere, including over the remove X and the row's free space |
| Select | Drag selects within one entry or one class name; double click selects a word if egui does it with no extra work |
| Copy | Ctrl+C or egui's context menu Copy puts the selected text on the clipboard; no copy button |
| Multi-entry selection | Only if egui gives it free; one entry at a time is the contract |
| Editable rule | Selecting never edits the rule, never marks anything unapplied, never takes text-field focus; hover tooltip on a cut entry (full name) stays as is |
| Read-only economy rule | Entries and leftover classes selectable and copyable; every other control stays inert (no click, drag, focus, key, picker, popup, edit). Disabled-looking dimming of entry text is not added or removed: text colour as above |
| Remove X / Add field | Unchanged in editable rules; unchanged inert in read-only rules |
| Row click | A plain click on an entry does nothing besides placing/clearing a selection |
| Keyboard | Ctrl+C is not swallowed by the overlay while a selection exists; Ctrl+V (picker paste) stays gated on "no text field focused", and a selection alone must not count as a focused text field |
| Scroll | Entry list scroll area (7 rows) and drag-reorder are unaffected; a drag that starts on entry text selects, it does not scroll or reorder |
| Drag handle / row drag | Rule-row drag-reorder is unaffected (entries live in the expanded body, handle at the row edge) |

Implementation latitude (planner): selectable text may be drawn outside
the disabled scope for read-only rules, or via a read-only mode that does
not use `ui.disable()` for those labels only. Visual result must be
identical to today apart from the cursor and selection highlight.

---

## Copywriting Contract

No new copy, captions or tooltips.

| Element | Copy |
|---------|------|
| Primary CTA | none (no new action) |
| Empty state | unchanged |
| Error state | none new |
| Destructive confirmation | none new |

---

## Registry Safety

| Registry | Blocks Used | Safety Gate |
|----------|-------------|-------------|
| shadcn official | none | not applicable |
| third-party | none | not applicable |

---

## Checker Sign-Off

- [ ] Dimension 1 Copywriting: PASS
- [ ] Dimension 2 Visuals: PASS
- [ ] Dimension 3 Color: PASS
- [ ] Dimension 4 Typography: PASS
- [ ] Dimension 5 Spacing: PASS
- [ ] Dimension 6 Registry Safety: PASS

**Approval:** pending
