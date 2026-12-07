---
status: complete
phase: 52-item-parser-and-picker-core
source: [52-VERIFICATION.md]
started: 2026-12-06T00:00:00Z
updated: 2026-12-07T00:00:00Z
---

## Current Test

[awaiting human testing]

## Tests

Items 1-4 need the game (most easily once Phase 53's capture and Phase 55's picker exist);
items 5-8 are author decisions made during the autonomous run.

### 1. Rune / soul core class strings
Copy a rune and a soul core in game (Ctrl+Alt+C) and parse the text.
expected: the item-text class (`Socketables`, if that is what the game prints) maps through the
alias table to a filter `Class` the game accepts (`Augment` assumed); a rule with that Class shows
the item.
result: pass (rune / soul core rules match in game)

### 2. Waystone base
Pick a waystone and put the generated `BaseType == "Waystone"` rule in a filter.
expected: the rule matches waystones in game (tier read from the `(Tier N)` name / tier line).
result: pass (waystone rule matches in game)

### 3. Plain Ctrl+C text shape
Capture a real item with plain Ctrl+C (not advanced) and parse it.
expected: it parses like the advanced-copy corpus samples (class, rarity, name, base, numbers).
result: pass

### 4. Tablet / Relics / Skill Gems class strings
Capture a tablet, a relic and a skill gem in game.
expected: each maps to a filter `Class` the game accepts.
result: pass (tablet, relic and gem rules match in game)

### 5. Defence counting includes augmented lines
Decision: the Defences type is derived from every defence line, `(augmented)` or not (ORCH-2;
review fix iteration 2 WR-03); CONTEXT says "non-augmented text values".
expected: author confirms the deviation, or rewords CONTEXT.
result: pass

### 6. ItemLevel / StackSize lower bound 2
Decision: no Item level / Stack size chip for a value of 1 (it would write a match-everything
`>= 1` condition).
expected: author confirms.
result: n/a (Item level line removed from the picker in 55-07)

### 7. Item level hidden for gems
Decision: the Item level chip is hidden for gems as well as currency, waystones and uniques.
expected: author confirms.
result: n/a (Item level line removed from the picker in 55-07)

### 8. Defences chip starts strictest
Decision: like every chip, Defences starts at the item's derived Simple Defences type.
expected: author confirms this default.
result: pass

## Summary

total: 8
passed: 6
issues: 0
pending: 0
skipped: 0
n/a: 2
blocked: 0

## Gaps
