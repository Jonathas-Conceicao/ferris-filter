---
phase: 56-release-review
plan: 02
subsystem: docs
tags: [release-review, screenshots, readme, claude-md, licensing]
requires: [56-01]
provides: [REL-02 docs, CLAUDE.md/README half of the REL-01 id sweep]
affects: [README.md, CLAUDE.md, assets/README.md, tests/fixtures/item-text/README.md, docs/screenshots]
tech-stack:
  added: []
  patterns: [debug --screenshot mode under a temp home]
key-files:
  created: [docs/screenshots/item-picker.png]
  modified:
    - docs/screenshots/rules.png
    - docs/screenshots/rule-style.png
    - docs/screenshots/rule-editing.png
    - docs/screenshots/config-style.png
    - CLAUDE.md
    - README.md
    - assets/README.md
    - tests/fixtures/item-text/README.md
decisions:
  - "Ground-label picking is documented as untested (51-HUMAN-UAT item 6 still pending)"
  - "README Item Picker section sits after Using it, with the screenshot centred below it (the 3x2 table is left balanced)"
  - "assets/README.md gains an item-icon row and a corrected distribution paragraph, since README's License paragraph points to it for asset owners"
metrics:
  duration: ~45min
  completed: 2026-12-07
---

# Phase 56 Plan 02: README, screenshots and CLAUDE.md for v0.8.0 Summary

Screenshots re-taken and a picker frame added; CLAUDE.md, README.md, assets/README.md and the
item-text fixture README brought in line with what v0.8.0 ships, with the full Exiled Exchange 2
MIT notice beside the samples.

## Task 1: Screenshots

Recipe: 42-02 (temp home `%TEMP%\ff56-shots-0gzG\home` with styles.json = styles-default.json +
v0.6 Recycle/kite, tiers-default.json, seed prices; game folder `...\game`, removed before each
render so screenshot mode owns it). As in 42-02, rendered from a temp copy of
`tests/ui/test_ff.filter` with case 5 restored to the valid "Socketed armour" (Sockets >= 3) so
the status line is the amber unknown-style line; `prices.json` mtime set 10 minutes back so
Last sync reads `10 min ago`. Cursor parked at the right screen edge.

| File | Result |
|------|--------|
| rules.png | replaced (scrollbar thumb pixels only, x 589-596) |
| rule-style.png | replaced (scrollbar thumb only) |
| rule-editing.png | replaced (scrollbar thumb only) |
| config-style.png | replaced (content 3px higher: the Overlay section's new Pick item row) |
| economy.png | unchanged (byte-identical render) |
| economy-rule.png | unchanged (byte-identical render) |
| item-picker.png | new: `rare-body-armour-sockets.txt` (Hate Pelt, Soldier Cuirass), real icon art, chips Rarity / Base / Item level / Quality / Sockets / Defences |

All seven are 660x1032; every render was viewed; no personal paths visible.

## Task 2: CLAUDE.md

- Pick chord paragraph: where picking works (inventory, stash, item tooltips; ground labels untested).
- `src/picker/` row: stale "comes in a later phase" replaced by `src/overlay/picker_view.rs` and `src/overlay/app/picker_*.rs`.
- `installer/` row: lists the three icon files beside `ff.exe` (missing one aborts ISCC); `package.sh` runs `verify-icons.sh` and puts them in zip + setup.exe.
- `.github/workflows/` row: release.yml checks the icon files.
- `tools/ff-art/` row: `items` needs the game install; fixed a literal form-feed byte that had replaced `\f` in `%TEMP%\ff-art-items`.
- Id sweep: removed "(v0.8.0, Phase 51)" and "(Phase 55)". Screenshot flags cross-checked against the parser (all documented).

## Task 3: README and fixture README

- README `## Item Picker` (6 prose lines + centred `item-picker.png`), two Credits bullets (GGG item icons; Exiled Exchange 2, MIT).
- Fixture README: full MIT text fetched from the upstream LICENSE (raw.githubusercontent.com), phase ids removed (3 hits).

## Deviations from Plan

**1. [Rule 2 - Accuracy] assets/README.md updated** — README's License paragraph points to it for
asset owners, but it did not list `poe2/items/` and said the installer ships no asset files.
Added a row and corrected the Distribution decision paragraph. Commit 29abac6.

**2. [Rule 1 - Bug] form-feed byte in CLAUDE.md** — `%TEMP%\ff-art-items` had been written with
`\f` as a control character. Fixed in 6bdd8e2.

## Verification

- `cargo test --locked`: 2294 passed, 0 failed. `cargo fmt --check`: clean.
- Plan verify commands for all three tasks pass.

## Commits

- bf07655 docs(56-02): re-take README screenshots and add the item picker
- 6bdd8e2 docs(56-02): CLAUDE.md for the item picker
- 29abac6 docs(56-02): README item picker section and credits

## Self-Check: PASSED
