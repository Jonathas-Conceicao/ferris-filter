---
phase: 52-item-parser-and-picker-core
plan: 04
subsystem: picker
tags: [rust, picker, session, rule-model]
requires: [52-01]
provides:
  - "picker::session: PickSession (start, sync, is_live, id, spec, cancel), SyncOutcome, CancelOutcome, gate(spec), SESSION_ENDED_REASON"
affects: [52-05, 55]
key-files:
  created:
    - src/picker/session.rs
    - tests/picker_session.rs
  modified:
    - src/filter/structure.rs
key-decisions:
  - "Session writes only through RowAction (AddRule, AddLine, SetName, ApplyStyle, SetDefenceSelection, Delete); liveness = id + content fingerprint (name, group_size, simple_mask, body text)"
requirements-completed: [CHIP-05, CHIP-06]
duration: 25min
completed: 2026-12-06
---

# Phase 52 Plan 04: Pick session Summary

Headless pick session over the real rule model: insert the `Picked:` rule at the top, rewrite it per spec change, detect when it is gone, and Cancel it byte-exactly.

## Tasks

1. Byte-exact Cancel across 13 document shapes plus group pick (tests/picker_session.rs) and the minimal structure fix: commit 2905b7a
2. `PickSession` and `gate` (src/picker/session.rs) with session tests: commit d2c2902

## src/filter/structure.rs

Changed (about 8 lines in `insert_rule_at_top`). Only the `Import "x.filter"` directly above the first block shape failed (an extra blank line stayed after Delete). The leading separator is now skipped when the line above is a non-comment line and a trailing separator will be pushed. No existing test expectation needed updating; `remove_block` untouched. All other shapes were already exact.

## Decisions Made

- `gate` renders a scratch document (one block per `group::cover` constraint) and requires `blocking_errors` empty; runs before any action.
- `sync` = gate, Delete old, rebuild; a failed rebuild restores the previous spec.
- A hand edit of the picked rule's name ends the session (fingerprint mismatch); nothing is deleted.

## Measured

filterblade fixture (about 500 rules), start + 3 syncs + cancel, debug build: 1.62 s, Cancel byte-exact, `is_dirty` back to false.

## Deviations from Plan

None. The RED state for the Import shape was observed locally and committed together with its fix (one commit) rather than as a separate failing commit.

## Known Stubs

None.

## Self-Check: PASSED
