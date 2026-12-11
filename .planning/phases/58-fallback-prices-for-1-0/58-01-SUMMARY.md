---
phase: 58-fallback-prices-for-1-0
plan: 01
subsystem: economy-fallback-data
tags: [prices-fallback, data, 1.0]
requires: []
provides:
  - "1.0 early-league fallback prices (prices-fallback.json)"
affects:
  - "Economy section under Fallback prices / generate --early-game"
tech-stack:
  added: []
  patterns: ["textual CRLF-preserving edits of prices-fallback.json (no JSON re-serialization)"]
key-files:
  created: []
  modified:
    - prices-fallback.json
decisions:
  - "Mark of Silas written as exalt literal `1` to match its neighbour Orb of Alchemy (the plan listed `1.0`; numerically equal)"
metrics:
  duration: "~25 min"
  completed: 2026-12-11
  tasks: 2
  files: 1
---

# Phase 58 Plan 01: Fallback Prices for 1.0 Summary

`prices-fallback.json` now matches the 1.0 item set: the three Chaotic
Ritual Omens that 1.0 removed are gone. The 22 new 1.0 economy items
are priced at their guessed tier floors, and the 3 anchor orbs are
still the first 3 entries. The item count went from 205 to 202 to 224.

## Tasks

| Task | Commit | What |
|------|--------|------|
| 1 (FALL-01) | 3dc0e9b | Removed Omen of Chaotic Monsters, Omen of Chaotic Quantity, Omen of Chaotic Rarity. The commit body lists them with 2026-12-11 and "1.0 Conquerors of Wraeclast" |
| 2 (FALL-02) | 8eb79d6 | Added 22 items: S Sevira's First/Second/Third Signet; A Soul Core of Vizoma; B Mark of Silas; C Sovereign Iron, Undying Hide, Eternal Gold, Bloodvial of Komaki/Eldra/Rithva/Sevira; D Sanguine Iron, Incurable Hide, Auric Gold, Raw Bloodstone; E Crimson Iron, Crimson Copper, Scarlet Hide, Crimson Leather, Vermilion Gold, Crimson Silver |

## Verification

- A scratchpad script checked every entry of the Removed Items list in
  ifc.txt (92 non-empty lines) against each `name` and `baseType`.
  Exactly the 3 Chaotic omens matched, as the planner expected.
- Every one of the 22 new names appears verbatim on the New Items list
  and was not in the file before.
- The diffs only delete lines (27 lines) or only add them (198 lines).
  All 2022 line endings are still CRLF, and the key order and shape of
  each entry are the standard ones.
- I ran `generate --early-game --styles tests/fixtures/seed-styles.json`
  with output to the scratchpad. The output contains Mark of Silas,
  Soul Core of Vizoma, Sevira's Third Signet and Crimson Iron, and has
  no Chaotic omen.
- `cargo test --locked` passed after each task: 2324 passed, 0 failed.
  CARGO_TARGET_DIR was set outside the repo.

## Deviations from Plan

- I wrote Mark of Silas as `"exalt": 1`, not `1.0`. Orb of Alchemy,
  the entry it sits under, uses `1`, and the value is the same.
- The commits also carry the `Claude-Session` attribution line that
  the session's system reminder requires.

Otherwise the plan ran as written. No test had to change, and
seed-prices.json, README.md, CHANGELOG.md and src/models/prices.rs are
unchanged.

## Known Stubs

None. The tiers are a deliberate guess, as recorded in CONTEXT, to be
revisited once the league shows real rarities.

## Self-Check: PASSED

- prices-fallback.json was modified. Commits 3dc0e9b and 8eb79d6 are
  present in `git log`.
