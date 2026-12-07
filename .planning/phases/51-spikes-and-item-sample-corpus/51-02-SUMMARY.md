---
phase: 51-spikes-and-item-sample-corpus
plan: 02
subsystem: testing
tags: [fixtures, corpus, item-text, tests]
requires: []
provides:
  - tests/fixtures/item-text corpus (36 CRLF samples + sidecar oracles + README)
  - tests/item_corpus.rs parser-free well-formedness test
affects: [52-item-parser-and-picker-core, 55]
tech-stack:
  added: []
  patterns: [byte-exact fixtures via .gitattributes -text, JSON sidecar oracles]
key-files:
  created:
    - tests/fixtures/item-text/*.txt
    - tests/fixtures/item-text/*.expected.json
    - tests/fixtures/item-text/README.md
    - tests/item_corpus.rs
  modified:
    - .gitattributes
key-decisions:
  - "All 21 planned EE2 exports were found and cut programmatically; no shortfall."
  - "EE2 licence is MIT, so verbatim samples are committed with credit in the README."
requirements-completed: [D-05, D-06, D-07, D-08, OD-4]
duration: 25min
completed: 2026-12-06
---

# Phase 51 Plan 02: Item sample corpus Summary

A byte-exact CRLF item-text corpus (21 verified Exiled Exchange 2 samples, 8 category
reconstructions, 3 plain-Ctrl+C reconstructions, 4 negatives) with JSON oracles, a README
and a parser-free guard test.

## Tasks

| Task | Commit |
|------|--------|
| 1 `.gitattributes` rule (first) | 30c62ed |
| 1 samples written by script | fbeea39 |
| 2 sidecars + README | f7f4828 |
| 3 `tests/item_corpus.rs` | 0a80008 |

## Details

- Source: Kvan7/Exiled-Exchange-2 `renderer/specs/Parser/items.ts`, commit
  `3a33b2b493945f5e5d0064d28631bf5d52f999e9`, licence MIT (Copyright (c) 2020 Alexander
  Drozdov). All 21 exports named in the plan were found; none skipped, none used `${}`.
- Exports are `new TestItem(\`...\`)` calls, not `export const X = \`...\``; the cutting
  script matched that shape. Scripts stayed in the scratchpad.
- Sidecar values for item_level, quality, rune_sockets, stack_size, corrupted, unidentified
  and tiers were derived by script from the sample text; names, base types, recovery kind
  and defences from a hand table. Magic base types (Silver Charm, Greater Life Flask,
  Sapphire Jewel) are unverified guesses from base naming; Phase 52 should confirm against
  its dictionary.
- Rune sockets: 0 on gear without a `Sockets:` line, null for non-gear.
- `negative-empty.txt` is zero bytes (`i/none`), the only exception to `i/crlf`.
- Not captured (author list in README): real currency, rune, soul core, flask, jewel,
  relic, quest item, skill gem (U+200B), ground label, plain-Ctrl+C real samples.

## Deviations from Plan

None in behaviour. One mechanical adaptation: the cutter regex targets
`new TestItem(\`` instead of the plan's `= \``-literal shape.

## Known Stubs

None (reconstructed samples are labelled as such, by design).

## Verification

`cargo test --locked --test item_corpus`: 7 passed. `git ls-files --eol` shows
`attr/-text` for all samples and `i/crlf` for all but the empty one. README.md and
CHANGELOG.md at the repo root untouched. Full `cargo test --locked` result recorded in
the completion message.

## Self-Check: PASSED
