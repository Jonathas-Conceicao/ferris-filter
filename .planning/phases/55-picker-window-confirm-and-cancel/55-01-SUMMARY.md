---
phase: 55-picker-window-confirm-and-cancel
plan: 01
subsystem: picker
tags: [item-icons, picker, palette]
requires: []
provides:
  - "item_icons::IconDictionary and pick_dictionary (icon index, then seed)"
  - "PickSession::others_touched"
  - "pal::RARITY_* colours"
affects: [55-03, 55-04]
tech-stack:
  added: []
  patterns: ["BaseDictionary adapter over Arc<ItemIcons>"]
key-files:
  created:
    - src/item_icons/base_dictionary.rs
    - tests/picker_icon_dictionary.rs
  modified:
    - src/item_icons/mod.rs
    - src/picker/session.rs
    - src/skin/palette.rs
    - tests/picker_session.rs
key-decisions:
  - "IconDictionary returns the queried name, not the pack's fuzzy-matched name"
  - "Adapter lives under item_icons so the picker core stays free of file IO"
requirements-completed: [PWIN-01, PWIN-03]
duration: ~25min
completed: 2026-12-06
---

# Phase 55 Plan 01: Picker foundations Summary

The item icon pack now works as the parser's first base dictionary (seed second), `PickSession::others_touched` exists, and the six native rarity colours are in the palette.

## Tasks

1. IconDictionary + pick_dictionary: commit 3cd82f7. Six integration tests against the real pack.
2. others_touched + RARITY_* palette constants: commit 61d1317.

## Assumption A1

The pack's class string for `Soldier Cuirass` is `Body Armours`, and it is accepted by `group_of` with the config catalog, so pack class names equal filter class names.

## Deviations from Plan

The `others_touched` test syncs with a changed spec (a rename). Syncing an identical spec returns `Unchanged` without refreshing the session's baseline, so it would leave `others_touched` true. No source change was needed.

## Known Stubs

None.

## Self-Check: PASSED

Full `cargo test --locked` passes (2086 lib tests plus all integration tests). Both commits exist and the created files are present.
