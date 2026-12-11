---
phase: 57-1-0-item-classes
plan: 02
subsystem: item-picker-tests
tags: [corpus, picker, tests, classes]
requires: [57-01]
provides: [1.0 class item-text samples, picker ladder test]
affects: [tests/fixtures/item-text, tests/picker_pipeline.rs]
key-files:
  created:
    - tests/fixtures/item-text/rare-one-hand-sword-sockets.txt
    - tests/fixtures/item-text/normal-two-hand-sword-superior.txt
    - tests/fixtures/item-text/magic-dagger.txt
    - tests/fixtures/item-text/rare-trap.txt
    - tests/fixtures/item-text/normal-tower-shield.txt
    - tests/fixtures/item-text/rare-crest-shield.txt
  modified:
    - tests/fixtures/item-text/normal-shield.txt
    - tests/fixtures/item-text/README.md
    - tests/item_corpus.rs
    - tests/picker_common/mod.rs
    - tests/picker_pipeline.rs
decisions:
  - Samples are reconstructions (marked so); real in-game captures stay on the README capture list
metrics:
  tasks: 2
  files: 19
completed: 2026-12-11
---

# Phase 57 Plan 02: 1.0 Class Corpus and Picker Test Summary

Seven reconstructed CRLF item-text samples (one per 1.0 class, with oracles and README rows) and a picker test proving each class steps base, class, WEAPONS/ARMOUR, Any and shows Quality and Sockets; no `src/` change.

## Tasks

1. Six new samples plus the rewritten `normal-shield.txt` (now Targes / Hardwood Targe), sidecars, README rows and capture-list item 15, seed dictionary entries for the seven 1.0 bases, and the corpus coverage check naming the seven classes instead of Shields. Written with a script, CRLF verified. Commit fd414ec.
2. `one_point_oh_classes_ladder_and_gear_lines` in `tests/picker_pipeline.rs`. Commit 80aa94c.

## Verification

`item_corpus` (7), `picker_corpus` (3) and `picker_pipeline` (9, new test included) pass. Full `cargo test --locked`: 2324 passed, 0 failed across 20 test binaries. `git diff --stat src/` is empty for this plan.

## Deviations from Plan

None. Oracle values from the plan matched the parser on the first run.

## Known Stubs

None.

## Self-Check: PASSED
