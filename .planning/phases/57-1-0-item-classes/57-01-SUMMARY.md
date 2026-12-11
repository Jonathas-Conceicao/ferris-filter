---
phase: 57-1-0-item-classes
plan: 01
subsystem: class-catalog
tags: [config, classes, sync, picker]
requires: []
provides: [1.0 class catalog, 1.0 sync class mapping]
affects: [overlay class picker, item picker group step]
key-files:
  modified:
    - config.json
    - src/overlay/classes.rs
    - src/overlay/body.rs
    - src/sync/mapping.rs
    - CLAUDE.md
decisions:
  - No alias or migration for Shields; it shows on the leftover-classes line
  - RePoE PascalCase names for the new classes are guesses, to verify against client data
metrics:
  tasks: 2
  files: 5
completed: 2026-12-11
---

# Phase 57 Plan 01: 1.0 Item Classes Summary

The built-in class catalog, classGroups and sync's class mapping now know One Hand Swords, Two Hand Swords, Daggers, Traps, Tower Shields, Crest Shields and Targes, and no longer know Shields.

## Tasks

1. config.json `weaponClasses` / `armourClasses` / `classGroups` updated in the decided order (rules array untouched). New tests: `one_point_oh_classes_are_in_the_catalog` (classes.rs) and `pre_1_0_shields_class_loads_unchanged_and_is_listed_outside_the_groups` (body.rs). Commit f06c2aa.
2. `normalize_item_class` gets the seven 1.0 overrides, the `Shield` -> `Shields` override is gone, test `normalize_1_0_classes`; CLAUDE.md class bullet updated. Commit fd4005c.

## Verification

`cargo test --locked`: all green (2150 lib tests passed, 1 ignored; every integration test binary passed, including artifact_guard and generate_snapshot). Seed fixtures unchanged. Clippy was not run.

## Deviations from Plan

None. The brittle `grep -c 'One Hand Swords'` criterion was satisfied in intent (class is in weaponClasses and allGear; allArmour/allGear carry the armour classes).

## Known Stubs

None.

## Self-Check: PASSED
