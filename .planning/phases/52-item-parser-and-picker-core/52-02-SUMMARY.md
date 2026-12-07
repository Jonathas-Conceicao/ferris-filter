---
phase: 52-item-parser-and-picker-core
plan: 02
subsystem: picker
tags: [rust, parser, corpus-test]
requires: [52-01]
provides:
  - "picker::parse::parse_item(text, &dyn BaseDictionary) -> Result<Item, ParseError>"
  - "tests/picker_common: corpus helpers + corpus_dictionary() (reused by 52-05)"
affects: [52-03, 52-04, 52-05]
key-files:
  created:
    - tests/picker_common/mod.rs
    - tests/picker_corpus.rs
  modified:
    - src/picker/parse.rs
key-decisions:
  - "Hand-written parser, no regex or new dependency"
  - "Defences: dictionary facts (Base) first, else defence-line presence (Text); a line counts only when the value starts with a digit, so `Armour: +10 to Armour` mod lines never count; Currency and Gem skip defence lines"
requirements-completed: [PARSE-01, PARSE-02, PARSE-03]
duration: 20min
completed: 2026-12-06
---

# Phase 52 Plan 02: Item-text parser Summary

`parse_item` parses all 32 non-negative corpus samples to every non-null sidecar field and refuses the 4 negatives with the sidecar's reason substring; the test is data-driven from the sidecars.

## Tasks

1. Corpus harness and test-only corpus dictionary: commit 7c7022c (committed after the parser so no commit leaves the test target uncompilable)
2. parse_item implementation with 9 unit tests: commit eca3ad0

## Decisions Made

- Order of base recovery: Uncut class, Waystones class, Gem rarity, unidentified single name line, Rare/Unique second line, Normal/Currency single line (`Superior ` stripped), Magic via `longest_base_in`, else class only. A base refused by `quote_value` becomes class only (T-52-05).
- Waystone `base_line` is the second name line verbatim (`Waystone (Tier 14)`), tier read from it, `Waystone Tier:` line as fallback.
- Uncut gems keep `(Level N)` in the base and have no `base_line`.
- Header with a `Rarity:` line missing, or no name lines, is Truncated; an unknown English rarity word is NotItemText.

## Deviations from Plan

- The two tasks were committed parser first, then the test files, so every commit builds (the plan allowed this). No RED commit was made.
- A fmt/clippy collapsible-if fix was folded into the parser before commit.

No sidecar disagreed with the CONTEXT rules.

## ASSUMED items for HUMAN-UAT

- `Socketables` item class alias to `Augment` (from 52-01, reconstructed corpus samples).
- The `Waystone Tier:` property line (fallback only; the corpus uses the `(Tier N)` name line).
- Plain Ctrl+C shape (no advanced `{ ... }` lines) is covered by the `plain` flavour samples, which are reconstructed.

## Verification

`cargo test --locked --lib picker` (55 passed), `--test picker_corpus` (3 passed), `item_corpus` and `isolation_guard` green, `cargo fmt --check` clean, clippy clean for picker files.

## Known Stubs

None in this plan (`entries.rs`, `state.rs`, `session.rs` remain header-only for 52-03 and 52-04).

## Self-Check: PASSED
