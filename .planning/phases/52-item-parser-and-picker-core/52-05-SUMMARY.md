---
phase: 52-item-parser-and-picker-core
plan: 05
subsystem: picker
tags: [rust, picker, pipeline, corpus-test]
requires: [52-02, 52-03, 52-04]
provides:
  - "tests/picker_pipeline.rs: corpus -> parse -> PickerState -> gate -> PickSession end to end"
  - "CLAUDE.md layout row for src/picker/"
key-files:
  created:
    - tests/picker_pipeline.rs
  modified:
    - CLAUDE.md
key-decisions:
  - "CHIP-03 supersession: CONTEXT's operator + value pickers replace the stale ladder wording in REQUIREMENTS / ROADMAP"
requirements-completed: [PARSE-01, PARSE-02, PARSE-03, CHIP-01, CHIP-02, CHIP-03, CHIP-04, CHIP-05, CHIP-06]
duration: 20min
completed: 2026-12-06
---

# Phase 52 Plan 05: Corpus-wide pipeline test Summary

End-to-end proof over the Phase 51 corpus (32 parsed samples): every stage of every chip passes the grammar gate, the pick session rewrites through a chip sweep with no blocking errors, and Cancel restores the document byte for byte.

## Tasks

1. `tests/picker_pipeline.rs`, five tests: commit ca32aa1 (clippy tidy folded into deeae10)
2. CLAUDE.md `src/picker/` row after the `src/skin/` row, full gates: commit deeae10

## Tests

- `defaults_for_every_sample`: chips start strictest, style `unchanged`, name `Picked: <base or class>`, Corrupted chip iff corrupted, no Item level on currency / gems / waystones, WaystoneTier and UnidentifiedTier chips where the sidecar has them, no Rarity pickers for Currency / Gem.
- `every_stage_passes_the_gate`: every chip stage, all strictest, all loosest non-off, every rarity op (plus off) x value. Failures are collected in one list.
- `advance_cycles_back_to_strictest`: len() steps (len()-1 for Base while Defences is on) return to index 0, visiting Off once (never for that Base).
- `session_sweep_and_cancel_per_sample`: styled working filter with two rules and a `# ff:section`; sync after each step; `wf.blocking()` empty and exactly one rule with the session name; Cancel gives `Deleted`, text equals the original, not dirty.
- `no_condition_state_is_never_written`: all chips Off and rarity off is unconfirmable; sync errs and leaves the previous rule.

## Decisions Made

- Expected default name is the sidecar `base_type`, else the filter class, else the item class.
- All five tests passed on first run; no defect was found in parse, entries, state or session, so no src/picker change was made.
- `WorkingFilter::set_styles` takes a `Result`, so the test maps the load error to `String` (plan interface note was slightly off).

## Deviations from Plan

None. A clippy suggestion (`saturating_sub`) in the new test was applied.

## Gates

- `cargo test --locked`: full suite green (lib 1979, plus all integration tests incl. isolation_guard, artifact_guard, item_corpus, picker_corpus, picker_session, picker_pipeline).
- `cargo fmt --check`: clean.
- `cargo clippy --locked --all-targets`: no warning mentioning picker files.
- README.md and CHANGELOG.md untouched.

## CHIP-03 supersession

REQUIREMENTS / ROADMAP describe a Rarity ladder (`== R -> >= R -> <= R -> off`). That wording is stale. 52-CONTEXT governs: an operator picker (`==`, `>=`, `<=`, off) plus a value picker, as implemented in 52-03 and exercised here.

## Deferred human checks

1. In game, copy a rune and a soul core with advanced copy; expect the item class text to be handled by the `Socketables` -> `Augment` alias (the class string the filter needs).
2. In game, check whether `BaseType == "Waystone"` matches waystones; expect it to match (else the Base chip for waystones needs another value).
3. Copy items with plain Ctrl+C (no advanced `{ ... }` lines) and paste into the parser; expect the same fields as advanced copy (only advanced-copy samples are verified; plain samples are reconstructed).
4. In game, confirm the class strings `Tablet`, `Relics` and `Skill Gems`; expect these exact spellings to match.
5. Decide whether a text-derived Defences type (no dictionary base facts) should start at its strictest stage, as implemented per ORCH-2; expect the picker to start with the defence types seen in the item text.
6. Update the CHIP-03 wording in REQUIREMENTS.md to the operator + value pickers (stale text, see above).

## Known Stubs

None.

## Self-Check: PASSED
