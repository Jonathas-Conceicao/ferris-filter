---
phase: 52-item-parser-and-picker-core
plan: 01
subsystem: picker
tags: [rust, picker, parser-contracts, dictionary]
requires: []
provides:
  - "ferrisfilter::picker module with all eight submodules declared"
  - "Item / ItemRarity / BaseRecovery / DefenceBits / ParseError contracts"
  - "RuleSpec, quote_value, DEFAULT_STYLE, NO_CONDITIONS_REASON"
  - "CLASS_ALIASES + resolve_class"
  - "BaseDictionary trait, SeedDictionary, ChainDictionary, EmptyDictionary"
affects: [52-02, 52-03, 52-04]
key-files:
  created:
    - src/picker/mod.rs
    - src/picker/item.rs
    - src/picker/spec.rs
    - src/picker/aliases.rs
    - src/picker/dictionary.rs
    - src/picker/parse.rs
    - src/picker/entries.rs
    - src/picker/state.rs
    - src/picker/session.rs
  modified:
    - src/lib.rs
key-decisions:
  - "Socketables -> Augment alias kept as the ASSUMED row (author in-game check)"
  - "Seed dictionary built only from prices-fallback.json (ORCH-1); no third-party base data"
requirements-completed: [PARSE-02, PARSE-03]
duration: 15min
completed: 2026-12-06
---

# Phase 52 Plan 01: Picker module and contracts Summary

UI-free `ferrisfilter::picker` module with the item/spec contracts, a data-driven class alias table and a pluggable base dictionary (trait with only `lookup` required, seed from the embedded fallback prices, chain for Phase 54).

## Tasks

1. Module scaffold and item/spec contracts: commit 5c59ac3
2. Class alias table and base dictionary: commit b6823f0

## Decisions Made

- `longest_base_in` is bounded to the first 32 words and n-grams of at most 12 words; it stops scanning after 32 words, so a 10 000-word input is cheap.
- `SeedDictionary` keeps the first entry when a base name repeats.

## Deviations from Plan

None - plan executed as written. Both tasks were written together, then committed as two commits (file sets split per task).

## Verification

`cargo test --locked --lib picker` (46 passed, including other picker-named tests), `cargo fmt --check` clean, `isolation_guard` green, no `std::fs` / `egui` / `dirs::` under `src/picker/`.

## Known Stubs

`parse.rs`, `entries.rs`, `state.rs`, `session.rs` are header-only by design; plans 52-02, 52-03, 52-04 fill them.

## Self-Check: PASSED
