---
status: complete
phase: 54-item-icon-pack-pipeline-and-shipping
source: [54-02-SUMMARY.md, 54-04-SUMMARY.md]
started: 2026-12-06T00:00:00Z
updated: 2026-12-07T00:00:00Z
---

## Current Test

[awaiting human testing - deferred to the end of the v0.8.0 run; none of these block the phase]

## Tests

### 1. Contact sheet quality
Open `.planning/phases/54-item-icon-pack-pipeline-and-shipping/54-contact-sheet.png` (and, if wanted, the full paged sheets in `%TEMP%\ff-art-items`).
expected: icons crisp, no dark halos at the edges; q85 artefacts acceptable. Otherwise say q90 or larger cells.
result: pass

### 2. Fallback look
Open `.planning/phases/54-item-icon-pack-pipeline-and-shipping/54-icon-gallery.png`.
expected: the frame with `?` reads as "no picture" and fits the skin. Say if 1x1 instead of 2x2 should be the unknown-base default (`FALLBACK_CELLS` in `src/skin/item_icon.rs`).
result: pass

### 3. Real and fallback side by side
In the same image, the "Side by side" row.
expected: the fallback and the real icon have the same size for the same footprint.
result: pass

### 4. Re-render command for later tweaks
PowerShell: `$env:FERRISFILTER_HOME=(New-Item -ItemType Directory "$env:TEMP\ff-gallery-home" -Force).FullName; $env:FERRISFILTER_GAME_DIR=(New-Item -ItemType Directory "$env:TEMP\ff-gallery-game" -Force).FullName; cargo run --bin ff -- --screenshot "$env:TEMP\ff-gallery.png" --icon-gallery`
expected: writes `ff-gallery.png` with real icons and the `Pack:` line; setting `FF_ITEM_ICONS` to an empty folder on that one command shows only fallbacks and `No pack:`.
result: n/a (dev command)

### 5. Notice wording and redistribution
Read `assets/poe2/items/ITEM-ICONS-NOTICE.txt` and decide on the GGG redistribution question (RESEARCH A4).
expected: you are comfortable shipping the pack; the README Credits line is drafted in Phase 56.
result: pass (author is comfortable shipping the pack; it ships as one WebP pack file plus index)

## Summary

total: 5
passed: 4
issues: 0
pending: 0
skipped: 0
n/a: 1
