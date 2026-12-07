# Phase 55 — UI Review

**Audited:** 2026-12-06
**Baseline:** 55-UI-SPEC.md (approved contract)
**Screenshots:** existing phase PNGs reviewed (armour, currency, fallback-icon). Waystone and unidentified were not opened. No new renders. Code audit of `src/overlay/picker_view.rs`.

Known deliberate deviations, noted and not scored: window is 520x680 with 8pt padding (spec 520x560, 16pt); rarity dropdowns are 76/124pt (spec 88/140pt).

---

## Pillar Scores

| Pillar | Score | Key Finding |
|--------|-------|-------------|
| 1. Copywriting | 4/4 | Every contract string matches: Confirm, Cancel, tooltips, `Any`, `Rule name`, `off`, inline line |
| 2. Visuals | 3/4 | Clear hierarchy and game-skinned. Header text is not centred on the icon, the spec's Confirm focus ring is absent, and small items leave a large empty body |
| 3. Color | 3/4 | Rarity palette and WARN/ERROR routing are right. The summary uses the Info colour, not `pal::MUTED` |
| 4. Typography | 2/4 | Chip captions are Fontin SmallCaps 17pt. The spec says Regular 14pt, and the contract allows only 20/16/14/12 |
| 5. Spacing | 3/4 | Row and footer metrics are consistent. Several literals are off the declared scale (PAD 8, REGION_GAP 12, 6pt and 4pt header offsets, 12pt close inset), mostly covered by the known deviation |
| 6. Experience Design | 3/4 | Keys, focus, `Any` greying and the single-stage disabled chip are handled and tested. Gaps: no pips or pressed hint, summary cut with no visible hover proof, Confirm has no accent ring |

**Overall: 18/24**

---

## Top 3 Priority Fixes

1. **Chip caption font off-contract** (`picker_view.rs:408`, passed to `ff_keybind_button` with colour). The spec asks for Fontin Regular 14pt and the code uses SmallCaps 17pt. This is a fourth, undeclared size and the wrong weight for body text. Long Base captions are also cut earlier (`width - 24` is measured at 17pt). Fix: use `regular(14.0)` for both the measurement and the plate caption, or amend the spec to bless SmallCaps 17 for chips.
2. **Summary line colour** (`picker_view.rs:489`). `ff_status(.., StatusKind::Info)` is used where the spec calls for `pal::MUTED` Regular 14. In the armour screenshot the summary reads as an Info-coloured status, and it is cut at `ItemLevel >= …` with only the hover to recover the rest. Fix: add a muted status kind or paint the galley with `pal::MUTED` (the `one_line` helper already exists). Keep `Warn` and `Error` only for the inline refusal.
3. **Confirm is not visually primary** (`picker_view.rs:499`, `ff_button_ex(.., false)`). The spec reserves the gold focus ring for Confirm, since it is the Enter target. Confirm and Cancel look identical in every screenshot, so the Enter default is invisible. Fix: draw the gold ring on Confirm when it is enabled and the picker has focus.

---

## Detailed Findings

### Pillar 1: Copywriting (4/4)
- `picker_view.rs:499` and `:513`: `Confirm` and `Cancel` match the spec.
- `:514` Cancel tooltip, `:329` close tooltip `Cancel`, `:181` chip tooltip, `:125` `off`, `:48` `Any`/`==`/`>=`/`<=`, `:474` `Rule name`: all verbatim.
- Cut captions append the full text to the tooltip (`:180`), as specified.
- Summary text comes from `RuleSpec::summary()` with no lead-in word. The screenshot shows `Class == "Relics", Rarity == Magic, ItemLevel >= 65` and `BaseType == "Divine Orb"`.
- No generic labels, and nothing is texty. Confirm tooltip and `Not applied:` strings are produced in the host, which I did not diff.

### Pillar 2: Visuals (3/4)
- Header: icon, rarity-coloured name and muted base line read well (Hate Pelt in yellow over `Soldier Cuirass`). The fallback `?` tile renders for Relics.
- Divine Orb: with no base line, the name sits at `header.min.y + 6` (`:300`) and is not centred against the 64pt icon, so it floats near the top.
- Body: Ferris background shows through the empty body on short lists (currency, relic). This is a consequence of the fixed 680pt height. It is acceptable, but the picker looks sparse for single-chip items.
- Confirm and Cancel are indistinguishable (see fix 3).
- Icon-only close button has the tooltip `Cancel`. The chips are plain text plates, with no pip or state affordance beyond the caption, which is the spec's choice.
- The picker overlaps the RULES list behind it, which is expected in screenshot mode.

### Pillar 3: Color (3/4)
- Rarity colours are used only for the item name (`:109-119`). WARN/ERROR route via `StatusKind`. Cancel is not red, as specified. No hardcoded hex in the file.
- Deviation: the summary uses `StatusKind::Info` rather than `pal::MUTED` (fix 2).
- Accent: the spec reserves GOLD for the Confirm focus ring, chip hover and the dropdown selection. The Confirm ring is missing, and the screenshots show gold only on hover-capable plates.

### Pillar 4: Typography (2/4)
- Sizes in use: SmallCaps 20 (name), Regular 14 (base), SmallCaps 17 (chip captions, `:408`), plus the button and dropdown skin defaults. That makes 17 an undeclared size.
- The screenshots show chip captions in SmallCaps (`SOLDIER CUIRASS`, `>= 80`). The spec says Regular 14 for chips.
- Cut-detection (`width - 24.0`) is tied to the 17pt measure, so it will drift if the font is corrected.

### Pillar 5: Spacing (3/4)
- Footer: 4 x 34 + 3 x 8 gives 160, matching the spec's footer height.
- Row height and label column come from skin constants (`ff_field_row`), consistent across all five screenshots.
- Literals not on the declared 4/8/12/16 scale: header offsets `6.0` (`:300`) and close inset `12.0`/`24.0` (`:326`). `PAD` 8 and `REGION_GAP` 12 are known or acceptable deviations.
- Summary slot is inset 10pt (`:486`), which is `FIELD_GAP`. It does not align with the 8pt padding or the label column left edge, so the summary text sits slightly right of the `STYLE`/`NAME` labels in the screenshots.

### Pillar 6: Experience Design (3/4)
- Strong: Escape and Enter are gated on `keys_live` and on no open popup or name focus. The name field's own Escape leaves only the field. Enter in the name field does not confirm. Confirm is disabled with the reason as its tooltip. The single-stage chip is disabled. Rarity value is disabled when the operator is `Any`.
- Tests cover chips, keys, buttons, the name field and the dropdowns (headless frames).
- Gaps: no visible Enter-default cue, the Not-applied slot replaces the summary silently, and the long summary is cut without a visible affordance beyond the ellipsis. Loading states are not relevant. The spec's session-lost silent close is handled in the host, which was not audited here.

---

## Files Audited
- `src/overlay/picker_view.rs`
- `.planning/phases/55-picker-window-confirm-and-cancel/55-UI-SPEC.md`
- `55-pick-armour.png`, `55-pick-currency.png`, `55-pick-fallback-icon.png`
