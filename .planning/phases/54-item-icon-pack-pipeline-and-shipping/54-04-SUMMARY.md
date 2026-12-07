---
phase: 54-item-icon-pack-pipeline-and-shipping
plan: 04
subsystem: skin, overlay
tags: [skin, overlay, item-icons, screenshot]
requires: ["54-01", "54-02"]
provides:
  - "skin::item_icon (IconCache, paint_item_icon, paint_item_fallback)"
  - "ff --screenshot <png> --icon-gallery (debug only)"
key-files:
  created:
    - src/skin/item_icon.rs
    - src/overlay/icon_gallery.rs
    - .planning/phases/54-item-icon-pack-pipeline-and-shipping/54-icon-gallery.png
    - .planning/phases/54-item-icon-pack-pipeline-and-shipping/54-HUMAN-UAT.md
  modified:
    - src/skin/mod.rs
    - src/overlay/{mod,screenshot,app}.rs
    - CLAUDE.md
requirements-completed: [ICON-03]
completed: 2026-12-06
---

# Phase 54 Plan 04: Item icon painting and gallery Summary

Pack icons are drawn as egui textures uploaded on first use and kept in a 64-entry LRU; a missing or corrupt pack or an unknown base draws a self-drawn frame with `?`. A debug `--icon-gallery` screenshot flag previews both.

## Loader / painter API for Phase 55
- Data: `ferrisfilter::item_icons::ItemIcons` (`from_env()`, `from_dirs`, `lookup(&str) -> Option<BaseInfo>`, `base_names()`, `contains_base`, `class_default_cells`, `rgba(u32)`, `take_warning()`, `source()`); `lookup` accepts the `Waystone` form (it finds `Waystone (Tier 1)`) and strips ` (Level N)`.
- Painting (`src/skin/item_icon.rs`): `IconCache::new()` and `texture(&mut self, ctx, &ItemIcons, icon_id) -> Option<TextureHandle>`; `paint_item_icon(ui, rect, &ItemIcons, &mut IconCache, base, class: Option<&str>) -> bool` (true = real icon, aspect-fit; false = fallback); `paint_item_fallback(painter, rect, cells)`; `item_icon_size(cells, cell_pt) -> Vec2`; `fallback_cells(icons, base, class)`; `LruOrder<K>`; consts `ICON_CACHE_CAP = 64`, `FALLBACK_CELLS = (2, 2)` (one-line change to 1x1).
- Files: pack at `assets/poe2/items/{item-icons.pack,item-icons.json}`; override with `FF_ITEM_ICONS`.
- Own one `ItemIcons` and one `IconCache` in the picker state; do not create them per frame.
- Flag name: `--picker` is already taken by the colour-picker screenshot flag. Phase 55 must name its item-text flag differently (e.g. `--pick-item <file>`).

## Gallery
Draws instead of the tab body (app.rs: one `ShotState` field, its construction, a `_ if drew_gallery => {}` match arm, +17 lines). Composition: real icons (Chaos, Divine, Exalted, Mirror, Withered Wand, Ornate Plate, Sapphire Ring, Waystone, Uncut Skill Gem (Level 3)), fallback 1x1..2x4, side-by-side, and the `Pack:` / `No pack:` line. All nine names resolve in `item-icons.json`; the real render has no `not in pack` caption. I viewed the PNG: icons crisp and sized to footprint, fallback sizes line up.
- Empty `FF_ITEM_ICONS` run: exit 0, warning `item icons unavailable: no item icon pack in <dir>`, every cell is the fallback with `not in pack`, line reads `No pack: no item icon pack in <dir>` (PNG kept in temp only).
- Every run used fresh temp `FERRISFILTER_HOME` / `FERRISFILTER_GAME_DIR`.
- `cargo build --release --bin ff` succeeds (gallery compiled out).

## Commits
- skin::item_icon: feat(54-04) first commit
- ab09e8f: --icon-gallery flag, panel, gallery PNG
- 229ee8e: CLAUDE.md rows (items dir, ff-art `items`, `--icon-gallery`, installer) and 54-HUMAN-UAT.md

## Deviations
- Tests needed `fonts::install` and `textures_delta.clear()` in headless runs and egui 0.36 uses `run_ui`; handled in tests only.
- Rows of the gallery were laid out without a scroll problem at 660pt; no scroll needed but a ScrollArea is kept.

## Verification
`cargo test --locked` (1967 lib tests plus integration) green, `cargo test -p ff-art` green, `cargo test --lib overlay::screenshot` and `skin::item_icon` green. `cargo fmt --check` reports only `tests/item_icons_pack.rs`, which is plan 03's file (not touched here).
`bash installer/release-check.test.sh` was not run: installer files are plan 03's, mid-edit in this tree.

## Known Stubs
None.

## Self-Check: PASSED
