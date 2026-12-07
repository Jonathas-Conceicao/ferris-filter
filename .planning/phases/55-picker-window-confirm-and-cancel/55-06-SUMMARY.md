---
phase: 55-picker-window-confirm-and-cancel
plan: 06
subsystem: overlay
tags: [picker, screenshots, docs, uat]
requires: [55-05]
provides:
  - "five picker screenshots, CLAUDE.md picker notes, 55-HUMAN-UAT.md (18 deferred live checks)"
affects: []
key-files:
  created:
    - .planning/phases/55-picker-window-confirm-and-cancel/55-HUMAN-UAT.md
    - .planning/phases/55-picker-window-confirm-and-cancel/55-pick-armour.png
    - .planning/phases/55-picker-window-confirm-and-cancel/55-pick-currency.png
    - .planning/phases/55-picker-window-confirm-and-cancel/55-pick-waystone.png
    - .planning/phases/55-picker-window-confirm-and-cancel/55-pick-unidentified.png
    - .planning/phases/55-picker-window-confirm-and-cancel/55-pick-fallback-icon.png
  modified:
    - CLAUDE.md
    - src/overlay/picker_view.rs
key-decisions:
  - "Picker size 520x680 (was 560 tall) and PAD 8: at 560 only about 3.5 chip rows fit; at 680 the six armour rows fit without scrolling. Size was author-discretion in UI-SPEC."
  - "Screenshots use a clean temp filter (no grammar-error rules) so Confirm shows enabled."
requirements-completed: [PWIN-01, PWIN-02, PWIN-03, PWIN-04, PWIN-05, PWIN-06]
completed: 2026-12-06
---

# Phase 55 Plan 06: Screenshots, docs, UAT Summary

Rendered the picker for five corpus kinds, grew the picker so the chips are useful, documented the picker in CLAUDE.md and queued every live check in 55-HUMAN-UAT.md.

## Screenshots (panel mode over RULES, Confirm enabled)

- `55-pick-armour.png`: Hate Pelt (rare Soldier Cuirass), real icon, six chip rows (Rarity, Base, Item level, Quality, Sockets, Defences) all visible, Style / Name / summary / Cancel / Confirm footer.
- `55-pick-currency.png`: Divine Orb, real icon, name in neutral colour, single Base chip, no Rarity row.
- `55-pick-waystone.png`: Desolate Route, real icon, Rarity, Base, Waystone tier chips.
- `55-pick-unidentified.png`: Sapphire Ring (magic), real icon, Item level and Unidentified tier chips.
- `55-pick-fallback-icon.png`: Ancient Relic, framed `?` fallback tile.

In panel mode the picker covers the first (expanded `Picked:`) RULES row, so that row is only partly visible; the real window sits beside the overlay.

## Layout fixes

- Picker was too short (about 3.5 chip rows): `PICKER_SIZE` 520x560 -> 520x680 and `PAD` 12 -> 8 in `src/overlay/picker_view.rs`; re-rendered and re-checked all five.
- The frame's outer margin: the ground is painted opaque under the frame art, so nothing from the list shows through the panel; the nested look is the art's own borders over the ground. Left as is.

## Deviations

None beyond the size change above (UI-SPEC lists size as author discretion). CLAUDE.md edits: pick-chord sentence, new `The item picker (Phase 55)` note, `--pick-*` flags in the `ff` row; the removed `--spike-picker` paragraph deleted. README.md and CHANGELOG.md untouched.

## Deferred

All live-game and desktop checks (18 items, including A1, A2, A4, A5 and the Pitfall 11 flash) are in `55-HUMAN-UAT.md`, status pending.

## Self-Check: PASSED (see final commit)
