---
phase: 52-item-parser-and-picker-core
plan: 03
subsystem: picker
tags: [rust, picker, chips, entry-table]
requires: [52-01]
provides:
  - "picker::entries: EntryId, Stage, Ctx, Entry, ENTRIES (9 rows), group_of, dedupe"
  - "picker::state: PickerState, Chip, RarityOp, rule_spec(), MAX_NAME_CHARS"
affects: [52-04, 52-05]
key-files:
  modified:
    - src/picker/entries.rs
    - src/picker/state.rs
key-decisions:
  - "CHIP-03 REQUIREMENTS wording (a Rarity ladder) is stale; CONTEXT governs: operator picker + value picker"
requirements-completed: [CHIP-01, CHIP-02, CHIP-03, CHIP-04, CHIP-05, CHIP-06]
duration: 20min
completed: 2026-12-06
---

# Phase 52 Plan 03: Chip table and picker state Summary

Data-driven chip model: one const row per entry (nine rows) with its strict-to-loose ladder, and a `PickerState` that walks the ladders, holds the Rarity pickers, style and name, and emits the `RuleSpec`.

## Tasks

1. Entry table and ladders (`src/picker/entries.rs`): commit 9c2af6f
2. Picker state, rarity pickers, rule_spec (`src/picker/state.rs`): commit d33b1d2

## Decisions Made

- **CHIP-03 supersession:** REQUIREMENTS / ROADMAP still describe a Rarity ladder (`== R -> >= R -> <= R -> off`). That wording is stale. 52-CONTEXT (author decision) governs and was implemented: an operator picker (`==`, `>=`, `<=`, off) plus a value picker (Normal/Magic/Rare/Unique), defaulting to `==` and the item's rarity, absent for Currency, Gem and Quest Items. `>= Normal` and `<= Unique` write no line.
- Base group stage comes from `ClassCatalog::groups()` (never `classGroups`); skipped when the class is in no group or the group has one member.
- Two class strings live in named consts: `WAYSTONES_CLASS` (hides Item level) and `QUEST_ITEMS_CLASS` (hides Rarity).
- Base / Defences coupling: with Defences on, advance/retreat on Base skip Off, and turning Defences on moves a Base at Off to its loosest real stage. Chips whose ladder is only Off are dropped.
- Item level `>= 0` rounding stage is dropped (ilvl below 5).
- `set_style` stores the name as given; validation belongs to the rule model / Phase 55.
- `set_name` strips control characters, trims, caps at 200 chars; empty restores the default `Picked: <base>`.

## Deviations from Plan

None. The test helpers (`item`, `catalog`) are duplicated in both test modules rather than shared, since `mod tests` is private.

## Verification

`cargo test --locked --lib picker` (77 passed), `cargo fmt --check` clean, no clippy findings in `src/picker/`. Source guard confirms no equipment class literals in `entries.rs` production code.

## Known Stubs

None. `session.rs` remains for 52-04.

## Self-Check: PASSED
